use iced::widget::text_editor;

use crate::message::Message;

pub struct RustPad {
    content: text_editor::Content,
}

impl Default for RustPad {
    fn default() -> Self {
        Self {
            content: text_editor::Content::new(),
        }
    }
}

impl RustPad {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Edit(action) => {
                self.content.perform(action);
            }
        }
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        crate::ui::editor(&self.content)
    }
}
