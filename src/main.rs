mod app;
mod message;
mod ui;

use app::RustPad;

fn main() -> iced::Result {
    iced::application("RustPad", RustPad::update, RustPad::view)
        .theme(|_| iced::Theme::Dark)
        .run()
}
