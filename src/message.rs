use iced::widget::text_editor;
use std::path::PathBuf;

use crate::updater::UpdateInfo;

#[derive(Debug, Clone)]
pub enum Message {
    Edit(text_editor::Action),
    CheckForUpdates,
    UpdateCheckCompleted(Result<Option<UpdateInfo>, String>),
    DownloadUpdate(UpdateInfo),
    UpdateDownloadCompleted(UpdateInfo, Result<PathBuf, String>),
    ApplyUpdate(PathBuf),
}
