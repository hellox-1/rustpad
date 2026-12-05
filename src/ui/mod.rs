use iced::widget::{column, container, text, text_editor};
use iced::{Element, Length};

use crate::message::Message;

pub fn editor(content: &text_editor::Content) -> Element<'_, Message> {
    let editor = text_editor(content)
        .on_action(Message::Edit)
        .height(Length::Fill);

    container(column![text("rustpad").size(18), editor,])
        .padding(12)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
