mod app;
mod message;
mod ui;
mod updater;

use app::RustPad;

fn main() -> iced::Result {
    iced::application("RustPad", RustPad::update, RustPad::view)
        .theme(|_| iced::Theme::Dark)
        .run_with(RustPad::new)
}
