//! Welcome screen view: Ncode header, primary actions, and recent/open sidebar.

use crate::app::{Message, RecentEntry, RecentKind, RightPanelMode, State};
use crate::assets;
use crate::theme;
use crate::views::components::{action_row, window_controls_bar};
use iced::border;
use iced::padding;
use iced::widget::{
    button, center, checkbox, column, container, row, scrollable, space, svg,
    text,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

pub fn view(state: &State) -> Element<'_, Message> {
    let logo = svg(svg::Handle::from_memory(assets::NCODE_LOGO_SVG))
        .width(104)
        .height(104);

    let title = text("Welcome to Ncode")
        .size(34)
        .color(theme::TEXT_PRIMARY);

    let version = text("Version 13.3.1 (13E500a)")
        .size(13)
        .color(theme::TEXT_MUTED);

    let header = column![logo, title, version]
        .align_x(Alignment::Center)
        .spacing(4);

    let actions = column![
        action_row(
            assets::ICON_NEW_PROJECT_SVG,
            "Create a new Ncode project",
            "Create an app for iPhone, iPad, Mac, Apple Watch, or Apple TV.",
            Message::CreateNewProject,
        ),
        action_row(
            assets::ICON_CLONE_PROJECT_SVG,
            "Clone an existing project",
            "Start working on something from a Git repository.",
            Message::OpenCloneView,
        ),
        action_row(
            assets::ICON_OPEN_PROJECT_SVG,
            "Open a project or file",
            "Open an existing project or file on your Mac.",
            Message::ShowOpenOptions,
        ),
    ]
    .spacing(8)
    .max_width(400);

    let footer_checkbox = checkbox(state.show_on_launch)
        .label("Show this window when Ncode launches")
        .size(15)
        .spacing(8)
        .text_size(12.5)
        .on_toggle(Message::ToggleShowOnLaunch)
        .style(theme::checkbox_style);

    let footer = container(footer_checkbox)
        .width(Length::Fill)
        .padding([12, 34]);

    let left_body = column![header, space().height(18), actions].align_x(Alignment::Center);

    let left_panel = container(
        column![
            window_controls_bar(),
            center(left_body).height(Length::Fill),
            footer,
        ]
        .height(Length::Fill),
    )
    .width(Length::FillPortion(61))
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(theme::LEFT_BG)),
        border: Border {
            radius: border::left(theme::WINDOW_RADIUS),
            ..Border::default()
        },
        ..container::Style::default()
    });

    let right_panel = container(view_right_panel(state))
        .width(Length::FillPortion(39))
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(theme::RIGHT_BG)),
            border: Border {
                radius: border::right(theme::WINDOW_RADIUS),
                ..Border::default()
            },
            ..container::Style::default()
        });

    row![left_panel, right_panel]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn view_right_panel(state: &State) -> Element<'_, Message> {
    match &state.right_panel {
        RightPanelMode::Empty if state.recent_entries.is_empty() => space().into(),
        RightPanelMode::OpenPicker => view_open_picker(state),
        RightPanelMode::Empty => view_recent_list(&state.recent_entries),
    }
}

fn view_open_picker(state: &State) -> Element<'_, Message> {
    let picker_card = container(
        column![
            text("Open Project or File")
                .size(15)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            text("Choose a folder workspace or an individual file.")
                .size(12)
                .color(theme::TEXT_MUTED),
            space().height(4),
            button(
                row![
                    svg(svg::Handle::from_memory(assets::ICON_OPEN_PROJECT_SVG))
                        .width(20)
                        .height(20),
                    text("Open Folder...")
                        .size(13)
                        .font(theme::semibold_font()),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(theme::primary_button_style)
            .on_press(Message::PickOpenFolder),
            button(
                row![
                    svg(svg::Handle::from_memory(assets::ICON_FILE_SVG))
                        .width(20)
                        .height(20),
                    text("Open File...")
                        .size(13)
                        .font(theme::semibold_font()),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(theme::secondary_button_style)
            .on_press(Message::PickOpenFile),
            button(text("Cancel").size(12))
                .padding([5, 12])
                .style(theme::secondary_button_style)
                .on_press(Message::DismissRightPanel),
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container_style);

    if state.recent_entries.is_empty() {
        center(picker_card).padding(20).into()
    } else {
        column![
            container(picker_card).padding(padding::top(20).left(20).right(20).bottom(8)),
            view_recent_list(&state.recent_entries),
        ]
        .height(Length::Fill)
        .into()
    }
}

fn view_recent_list(entries: &[RecentEntry]) -> Element<'_, Message> {
    let header = row![
        text("Recent")
            .size(12)
            .font(theme::semibold_font())
            .color(theme::TEXT_MUTED),
        space().width(Length::Fill),
        button(text("Clear").size(11).color(theme::TEXT_MUTED))
            .padding([2, 6])
            .style(theme::action_row_style)
            .on_press(Message::ClearRecent),
    ]
    .align_y(Alignment::Center)
    .padding(padding::top(14).left(18).right(18).bottom(6));

    let mut items = column![].spacing(4).padding(padding::top(0).left(10).right(10).bottom(14));

    for (index, entry) in entries.iter().enumerate() {
        let icon_bytes = match entry.kind {
            RecentKind::Folder => assets::ICON_OPEN_PROJECT_SVG,
            RecentKind::File => assets::ICON_FILE_SVG,
        };
        let path_str = entry.path.display().to_string();

        let item = button(
            row![
                svg(svg::Handle::from_memory(icon_bytes))
                    .width(22)
                    .height(22),
                column![
                    text(&entry.name)
                        .size(13)
                        .font(theme::semibold_font())
                        .color(theme::TEXT_PRIMARY),
                    text(path_str)
                        .size(11)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(1),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding([7, 10])
        .style(|_theme, status| {
            let bg = match status {
                button::Status::Hovered => {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.10)))
                }
                button::Status::Pressed => {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.16)))
                }
                _ => None,
            };
            button::Style {
                background: bg,
                text_color: theme::TEXT_PRIMARY,
                border: border::rounded(7),
                ..button::Style::default()
            }
        })
        .on_press(Message::SelectRecent(index));

        items = items.push(item);
    }

    column![header, scrollable(items).height(Length::Fill)]
        .height(Length::Fill)
        .into()
}
