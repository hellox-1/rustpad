use iced::widget::{
    button, column, container, horizontal_space, row, text, text_editor, vertical_space,
};
use iced::{Alignment, Border, Color, Element, Length, Padding};

use crate::message::Message;
use crate::updater::UpdateStatus;

const BG: Color = Color::from_rgb(0.055, 0.063, 0.078);
const PANEL: Color = Color::from_rgb(0.075, 0.086, 0.105);
const EDITOR_BG: Color = Color::from_rgb(0.090, 0.102, 0.125);
const BORDER: Color = Color::from_rgb(0.16, 0.18, 0.22);
const FG: Color = Color::from_rgb(0.86, 0.88, 0.91);
const MUTED: Color = Color::from_rgb(0.48, 0.52, 0.59);
const ACCENT: Color = Color::from_rgb(0.94, 0.48, 0.25);
const GREEN: Color = Color::from_rgb(0.45, 0.75, 0.57);

pub fn editor<'a>(
    content: &'a text_editor::Content,
    update_status: &UpdateStatus,
) -> Element<'a, Message> {
    let brand = row![
        text("◈").size(22).color(ACCENT),
        text("rustpad").size(19).color(FG),
        text("PREVIEW").size(10).color(MUTED),
    ]
    .spacing(9)
    .align_y(Alignment::Center);

    let menu = row![
        text("File").size(12).color(MUTED),
        text("Edit").size(12).color(MUTED),
        text("View").size(12).color(MUTED),
        text("Help").size(12).color(MUTED),
        horizontal_space(),
        text("●").size(9).color(GREEN),
        text("Workspace").size(11).color(MUTED),
        text("⌄").size(12).color(MUTED),
    ]
    .spacing(16)
    .align_y(Alignment::Center);

    let topbar = container(row![brand, horizontal_space(), menu])
        .padding(Padding::from([13, 20]))
        .width(Length::Fill)
        .style(|_| panel_style(PANEL, BORDER));

    let explorer_title = row![
        text("EXPLORER").size(10).color(MUTED),
        horizontal_space(),
        text("＋").size(16).color(MUTED),
    ]
    .align_y(Alignment::Center);

    let project = row![
        text("⌄").size(12).color(MUTED),
        text("RUSTPAD").size(11).color(FG),
    ]
    .spacing(7)
    .align_y(Alignment::Center);

    let files = column![
        file_item("▸", "src", false),
        file_item("  ◦", "main.rs", true),
        file_item("  ◦", "app.rs", false),
        file_item("  ◦", "message.rs", false),
        file_item("▸", "crates", false),
        file_item("▸", "assets", false),
        file_item("◇", "Cargo.toml", false),
        file_item("◇", "Cargo.lock", false),
        file_item("◇", "README.md", false),
    ]
    .spacing(3);

    let open_editors = column![
        text("OPEN EDITORS").size(10).color(MUTED),
        row![
            text("●").size(9).color(ACCENT),
            text("main.rs").size(12).color(FG),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(12);

    let sidebar = container(
        column![
            explorer_title,
            container(project).padding(Padding::ZERO.top(15.0).bottom(9.0)),
            files,
            vertical_space(),
            container(open_editors).padding(Padding::ZERO.top(12.0)),
        ]
        .spacing(8)
        .height(Length::Fill),
    )
    .padding(16)
    .width(Length::Fixed(218.0))
    .height(Length::Fill)
    .style(|_| panel_style(PANEL, BORDER));

    let tab = row![
        text("‹").size(17).color(MUTED),
        text("main.rs").size(12).color(FG),
        text("×").size(14).color(MUTED),
        horizontal_space(),
        text("⌘ S").size(10).color(MUTED),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let tabbar = container(tab)
        .padding(Padding::from([11, 18]))
        .width(Length::Fill)
        .style(|_| panel_style(EDITOR_BG, BORDER));

    let breadcrumb = row![
        text("src").size(11).color(MUTED),
        text("/").size(11).color(MUTED),
        text("main.rs").size(11).color(FG),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let editor_widget = text_editor(content)
        .on_action(Message::Edit)
        .height(Length::Fill)
        .padding(Padding::from([20, 22]))
        .font(iced::Font::MONOSPACE)
        .size(14);

    let editor_area = column![
        container(breadcrumb)
            .padding(Padding::from([10, 22]))
            .width(Length::Fill)
            .style(|_| panel_style(EDITOR_BG, BORDER)),
        editor_widget,
    ]
    .spacing(0)
    .height(Length::Fill);

    let center = column![tabbar, editor_area]
        .spacing(0)
        .height(Length::Fill)
        .width(Length::Fill);

    let workspace = row![sidebar, center]
        .spacing(0)
        .height(Length::Fill)
        .width(Length::Fill);

    let status = container(
        row![
            text("⎇ main").size(10).color(FG),
            text("✓").size(10).color(GREEN),
            text("Ready").size(10).color(MUTED),
            horizontal_space(),
            update_control(update_status),
            text("Rust").size(10).color(MUTED),
            text("UTF-8").size(10).color(MUTED),
            text("LF").size(10).color(MUTED),
            text("Ln 1, Col 1").size(10).color(MUTED),
            text("Spaces: 4").size(10).color(MUTED),
        ]
        .spacing(15)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([8, 15]))
    .width(Length::Fill)
    .style(|_| panel_style(PANEL, BORDER));

    container(column![topbar, workspace, status].spacing(0))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(BG.into()),
            ..Default::default()
        })
        .into()
}

fn update_control(status: &UpdateStatus) -> Element<'static, Message> {
    match status {
        UpdateStatus::Checking => text("Checking for updates…").size(10).color(MUTED).into(),
        UpdateStatus::UpToDate => button(text("Check for updates").size(10))
            .on_press(Message::CheckForUpdates)
            .style(button::text)
            .into(),
        UpdateStatus::Available(info) => row![
            text(format!("RustPad {} available", info.version))
                .size(10)
                .color(ACCENT),
            text(info.asset_name.clone()).size(9).color(MUTED),
            button(text("Download").size(10))
                .on_press(Message::DownloadUpdate(info.clone()))
                .style(button::text),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into(),
        UpdateStatus::Downloading => text("Downloading update…").size(10).color(ACCENT).into(),
        UpdateStatus::Ready { info, path } => {
            button(text(format!("Install {} & launch", info.version)).size(10))
                .on_press(Message::ApplyUpdate(path.clone()))
                .style(button::text)
                .into()
        }
        UpdateStatus::Installed(message) => text(message.clone()).size(10).color(GREEN).into(),
        UpdateStatus::Error(error) => row![
            text(error.clone()).size(10).color(ACCENT),
            button(text("Retry").size(10))
                .on_press(Message::CheckForUpdates)
                .style(button::text),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into(),
    }
}

fn file_item<'a>(icon: &'a str, name: &'a str, selected: bool) -> Element<'a, Message> {
    let icon_color = if selected { ACCENT } else { MUTED };
    let label_color = if selected { FG } else { MUTED };

    let content = row![
        text(icon).size(12).color(icon_color),
        text(name).size(12).color(label_color),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(content)
        .padding(Padding::from([7, 9]))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: if selected {
                Some(Color::from_rgb(0.14, 0.12, 0.12).into())
            } else {
                None
            },
            border: Border {
                color: if selected { ACCENT } else { Color::TRANSPARENT },
                width: if selected { 1.0 } else { 0.0 },
                radius: 5.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn panel_style(background: Color, border: Color) -> container::Style {
    container::Style {
        background: Some(background.into()),
        border: Border {
            color: border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}
