mod app;
mod message;
mod ui;

use app::RustPad;

fn main() -> iced::Result {
    iced::run("RustPad", RustPad::update, RustPad::view)
}
