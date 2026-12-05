use iced::widget::text_editor;

#[derive(Debug, Clone)]
pub enum Message {
    Edit(text_editor::Action),
}
