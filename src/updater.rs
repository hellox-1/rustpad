use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

const RELEASES_URL: &str = "https://api.github.com/repos/hellox-1/rustpad/releases/latest";
const MAX_APPIMAGE_SIZE: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub asset_name: String,
    download_url: String,
    checksum: String,
    size: u64,
}

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading,
    Ready { info: UpdateInfo, path: PathBuf },
    Installed(String),
    Error(String),
}

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

pub async fn check_for_update() -> Result<Option<UpdateInfo>, String> {
    let client = http_client(std::time::Duration::from_secs(30))?;
    let response = client
        .get(RELEASES_URL)
        .send()
        .await
        .map_err(|error| format!("Could not check GitHub Releases: {error}"))?;

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err("No published RustPad release was found.".to_owned());
    }

    let release: Release = response
        .error_for_status()
        .map_err(|error| format!("GitHub Releases returned an error: {error}"))?
        .json()
        .await
        .map_err(|error| format!("Could not read the latest release: {error}"))?;

    let latest_version = version_from_tag(&release.tag_name)?;
    let current_version = Version::parse(env!("CARGO_PKG_VERSION"))
        .map_err(|error| format!("RustPad has an invalid current version: {error}"))?;

    if latest_version <= current_version {
        return Ok(None);
    }

    let asset = find_appimage_asset(&release.assets)?;
    if asset.size == 0 || asset.size > MAX_APPIMAGE_SIZE {
        return Err(format!(
            "The release asset {} has an unsupported size.",
            asset.name
        ));
    }

    let checksum = if let Some(digest) = asset.digest.as_deref() {
        parse_github_digest(digest)?
    } else {
        let checksum_name = format!("{}.sha256", asset.name);
        let checksum_asset = release
            .assets
            .iter()
            .find(|candidate| candidate.name == checksum_name)
            .ok_or_else(|| {
                format!(
                    "The release is missing a SHA-256 digest for {}.",
                    asset.name
                )
            })?;
        fetch_checksum(&client, checksum_asset).await?
    };

    Ok(Some(UpdateInfo {
        version: latest_version.to_string(),
        asset_name: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        checksum,
        size: asset.size,
    }))
}

pub async fn download_update(info: UpdateInfo) -> Result<PathBuf, String> {
    let appimage = appimage_path()?;
    let parent = appimage
        .parent()
        .ok_or_else(|| "The AppImage has no parent directory.".to_owned())?;
    validate_github_url(&info.download_url)?;

    let client = http_client(std::time::Duration::from_secs(15 * 60))?;
    let mut response = client
        .get(&info.download_url)
        .send()
        .await
        .map_err(|error| format!("Could not download the update: {error}"))?
        .error_for_status()
        .map_err(|error| format!("The update download failed: {error}"))?;

    if response
        .content_length()
        .is_some_and(|length| length > MAX_APPIMAGE_SIZE)
    {
        return Err("The update download exceeds the allowed size.".to_owned());
    }

    let mut temporary = tempfile::Builder::new()
        .prefix(".rustpad-update-")
        .suffix(".AppImage")
        .tempfile_in(parent)
        .map_err(|error| format!("Could not create an update file: {error}"))?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0_u64;

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("The update download was interrupted: {error}"))?
    {
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        if downloaded > MAX_APPIMAGE_SIZE {
            return Err("The update download exceeds the allowed size.".to_owned());
        }

        temporary
            .write_all(&chunk)
            .map_err(|error| format!("Could not write the update file: {error}"))?;
        hasher.update(&chunk);
    }

    if downloaded != info.size {
        return Err(format!(
            "The downloaded update has an unexpected size (expected {}, received {downloaded}).",
            info.size
        ));
    }

    let actual_checksum = format!("{:x}", hasher.finalize());
    if actual_checksum != info.checksum {
        return Err("The update failed its SHA-256 checksum verification.".to_owned());
    }

    temporary
        .as_file_mut()
        .sync_all()
        .map_err(|error| format!("Could not finish writing the update: {error}"))?;
    let (_, path) = temporary
        .keep()
        .map_err(|error| format!("Could not keep the downloaded update: {error}"))?;

    Ok(path)
}

pub fn install_and_launch(staged_path: &Path, version: &str) -> Result<String, String> {
    let appimage = appimage_path()?;
    let staged_path = staged_path
        .canonicalize()
        .map_err(|error| format!("Could not locate the downloaded update: {error}"))?;
    let parent = appimage
        .parent()
        .ok_or_else(|| "The AppImage has no parent directory.".to_owned())?;

    if staged_path.parent() != Some(parent) {
        return Err("The update must be staged beside the installed AppImage.".to_owned());
    }

    let mut permissions = std::fs::metadata(&staged_path)
        .map_err(|error| format!("Could not read the update file: {error}"))?
        .permissions();
    set_executable(&mut permissions);
    std::fs::set_permissions(&staged_path, permissions)
        .map_err(|error| format!("Could not make the update executable: {error}"))?;

    let backup = backup_path(&appimage)?;
    std::fs::rename(&appimage, &backup).map_err(|error| {
        format!("Could not prepare the current AppImage for replacement: {error}")
    })?;

    if let Err(error) = std::fs::rename(&staged_path, &appimage) {
        let rollback = std::fs::rename(&backup, &appimage);
        return Err(match rollback {
            Ok(()) => format!("Could not install the update: {error}"),
            Err(rollback_error) => format!(
                "Could not install the update ({error}) or restore the previous AppImage ({rollback_error})."
            ),
        });
    }

    if let Err(error) = Command::new(&appimage).spawn() {
        let restore_update = std::fs::rename(&appimage, &staged_path);
        let restore_original = std::fs::rename(&backup, &appimage);
        return Err(format!(
            "The updated AppImage could not be launched: {error}. Restore results: update={restore_update:?}, previous version={restore_original:?}"
        ));
    }

    let cleanup_status = std::fs::remove_file(&backup)
        .err()
        .map(|error| format!(" The old-version backup could not be removed: {error}"))
        .unwrap_or_default();

    Ok(format!(
        "RustPad {version} launched. This window remains open so you can keep any unsaved work.{cleanup_status}"
    ))
}

fn http_client(timeout: std::time::Duration) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("RustPad/", env!("CARGO_PKG_VERSION")))
        .timeout(timeout)
        .build()
        .map_err(|error| format!("Could not initialize the update client: {error}"))
}

fn appimage_path() -> Result<PathBuf, String> {
    let appimage = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .ok_or_else(|| {
            "Updates can only be installed when RustPad is running from an AppImage.".to_owned()
        })?;

    appimage
        .canonicalize()
        .map_err(|error| format!("Could not locate the installed AppImage: {error}"))
}

fn version_from_tag(tag: &str) -> Result<Version, String> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag))
        .map_err(|error| format!("Release tag {tag:?} is not a valid semantic version: {error}"))
}

fn find_appimage_asset(assets: &[ReleaseAsset]) -> Result<&ReleaseAsset, String> {
    let appimages: Vec<_> = assets
        .iter()
        .filter(|asset| asset.name.to_ascii_lowercase().ends_with(".appimage"))
        .collect();
    let arch = std::env::consts::ARCH;
    let matching: Vec<_> = appimages
        .iter()
        .copied()
        .filter(|asset| asset_supports_architecture(&asset.name, arch))
        .collect();

    if matching.len() == 1 {
        return Ok(matching[0]);
    }

    if matching.len() > 1 {
        return Err(format!(
            "The latest release has multiple AppImages for {arch}; please publish a single matching asset."
        ));
    }

    if appimages.len() == 1 && !asset_name_has_architecture(&appimages[0].name) {
        return Ok(appimages[0]);
    }

    Err(format!(
        "The latest release does not contain a Linux AppImage for {arch}."
    ))
}

fn asset_name_has_architecture(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    ["x86_64", "x86-64", "amd64", "aarch64", "arm64", "armv7"]
        .iter()
        .any(|arch| name.contains(arch))
}

fn asset_supports_architecture(name: &str, arch: &str) -> bool {
    let name = name.to_ascii_lowercase();
    match arch {
        "x86_64" => ["x86_64", "x86-64", "amd64"]
            .iter()
            .any(|alias| name.contains(alias)),
        "aarch64" => ["aarch64", "arm64"]
            .iter()
            .any(|alias| name.contains(alias)),
        "arm" => name.contains("armv7"),
        _ => name.contains(arch),
    }
}

fn parse_github_digest(digest: &str) -> Result<String, String> {
    let (algorithm, checksum) = digest
        .split_once(':')
        .ok_or_else(|| "GitHub returned a malformed asset digest.".to_owned())?;

    if algorithm != "sha256" {
        return Err(format!("Unsupported update digest algorithm: {algorithm}."));
    }

    validate_checksum(checksum)
}

async fn fetch_checksum(client: &reqwest::Client, asset: &ReleaseAsset) -> Result<String, String> {
    if asset.size > 1024 {
        return Err("The release checksum file is unexpectedly large.".to_owned());
    }
    validate_github_url(&asset.browser_download_url)?;

    let response = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .map_err(|error| format!("Could not download the update checksum: {error}"))?
        .error_for_status()
        .map_err(|error| format!("The update checksum request failed: {error}"))?;
    let checksum_file = response
        .text()
        .await
        .map_err(|error| format!("Could not read the update checksum: {error}"))?;
    let checksum = checksum_file
        .split_whitespace()
        .next()
        .ok_or_else(|| "The update checksum file is empty.".to_owned())?;

    validate_checksum(checksum)
}

fn validate_github_url(value: &str) -> Result<(), String> {
    let url = reqwest::Url::parse(value)
        .map_err(|error| format!("The release contains an invalid download URL: {error}"))?;

    if url.scheme() != "https" || url.host_str() != Some("github.com") {
        return Err("Update assets must be downloaded from github.com over HTTPS.".to_owned());
    }

    Ok(())
}

fn validate_checksum(checksum: &str) -> Result<String, String> {
    if checksum.len() != 64 || !checksum.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("The release contains an invalid SHA-256 checksum.".to_owned());
    }

    Ok(checksum.to_ascii_lowercase())
}

fn backup_path(appimage: &Path) -> Result<PathBuf, String> {
    let parent = appimage
        .parent()
        .ok_or_else(|| "The AppImage has no parent directory.".to_owned())?;
    let file_name = appimage
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "The AppImage filename is not valid UTF-8.".to_owned())?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("System clock error: {error}"))?
        .as_nanos();

    Ok(parent.join(format!(
        ".{file_name}.backup-{}-{timestamp}",
        std::process::id()
    )))
}

#[cfg(unix)]
fn set_executable(permissions: &mut std::fs::Permissions) {
    use std::os::unix::fs::PermissionsExt;
    permissions.set_mode(0o755);
}

#[cfg(not(unix))]
fn set_executable(_permissions: &mut std::fs::Permissions) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_release_tags_with_or_without_v_prefix() {
        assert_eq!(version_from_tag("v1.2.3").unwrap(), Version::new(1, 2, 3));
        assert_eq!(version_from_tag("1.2.3").unwrap(), Version::new(1, 2, 3));
    }

    #[test]
    fn rejects_invalid_release_tags() {
        assert!(version_from_tag("release-latest").is_err());
    }

    #[test]
    fn validates_sha256_checksums() {
        let checksum = "a".repeat(64);
        assert_eq!(validate_checksum(&checksum).unwrap(), checksum);
        assert!(validate_checksum("not-a-checksum").is_err());
    }

    #[test]
    fn only_accepts_https_github_release_urls() {
        assert!(validate_github_url("https://github.com/releases/download/test").is_ok());
        assert!(validate_github_url("http://github.com/releases/download/test").is_err());
        assert!(validate_github_url("https://example.com/update.AppImage").is_err());
    }

    #[test]
    fn selects_appimage_assets_for_the_current_architecture() {
        let asset = ReleaseAsset {
            name: "rustpad-x86_64.AppImage".to_owned(),
            browser_download_url: String::new(),
            size: 1,
            digest: None,
        };
        assert_eq!(
            find_appimage_asset(&[asset]).unwrap().name,
            "rustpad-x86_64.AppImage"
        );
    }
}
