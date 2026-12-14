use iced::widget::text_editor;

use crate::message::Message;
use crate::updater::{self, UpdateStatus};

pub struct RustPad {
    content: text_editor::Content,
    update_status: UpdateStatus,
}

impl Default for RustPad {
    fn default() -> Self {
        Self {
            content: text_editor::Content::new(),
            update_status: UpdateStatus::Checking,
        }
    }
}

impl RustPad {
    pub fn new() -> (Self, iced::Task<Message>) {
        (
            Self::default(),
            iced::Task::perform(updater::check_for_update(), Message::UpdateCheckCompleted),
        )
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::Edit(action) => {
                self.content.perform(action);
                iced::Task::none()
            }
            Message::CheckForUpdates => {
                self.update_status = UpdateStatus::Checking;
                iced::Task::perform(updater::check_for_update(), Message::UpdateCheckCompleted)
            }
            Message::UpdateCheckCompleted(result) => {
                self.update_status = match result {
                    Ok(Some(info)) => UpdateStatus::Available(info),
                    Ok(None) => UpdateStatus::UpToDate,
                    Err(error) => UpdateStatus::Error(error),
                };
                iced::Task::none()
            }
            Message::DownloadUpdate(info) => {
                self.update_status = UpdateStatus::Downloading;
                iced::Task::perform(updater::download_update(info.clone()), move |result| {
                    Message::UpdateDownloadCompleted(info.clone(), result)
                })
            }
            Message::UpdateDownloadCompleted(info, result) => {
                self.update_status = match result {
                    Ok(path) => UpdateStatus::Ready { info, path },
                    Err(error) => UpdateStatus::Error(error),
                };
                iced::Task::none()
            }
            Message::ApplyUpdate(path) => {
                let version = match &self.update_status {
                    UpdateStatus::Ready { info, .. } => info.version.clone(),
                    _ => return iced::Task::none(),
                };
                self.update_status = match updater::install_and_launch(&path, &version) {
                    Ok(version) => UpdateStatus::Installed(version),
                    Err(error) => UpdateStatus::Error(error),
                };
                iced::Task::none()
            }
        }
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        crate::ui::editor(&self.content, &self.update_status)
    }
}
