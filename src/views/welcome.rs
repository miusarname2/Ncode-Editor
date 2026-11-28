//! Welcome screen — Xcode-inspired two-panel layout.
//!
//! Left panel : app logo, title, version, three primary actions (Create / Clone / Open).
//! Right panel: list of recent projects; empty state when none exist.

use crate::app::{Message, RecentEntry, RecentKind, State};
use crate::assets;
use crate::services::project_kind::ProjectKind;
use crate::theme;
use crate::views::components::window_controls_bar;
use iced::border;
use iced::padding;
use iced::widget::{
    button, center, column, container, row, scrollable, space, svg, text,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

pub fn view(state: &State) -> Element<'_, Message> {
    let left_panel = view_left_panel(state);
    let right_panel = view_right_panel(state);

    row![
        container(left_panel)
            .width(Length::FillPortion(58))
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(theme::LEFT_BG)),
                border: Border {
                    radius: border::left(theme::WINDOW_RADIUS),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        container(right_panel)
            .width(Length::FillPortion(42))
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(theme::RIGHT_BG)),
                border: Border {
                    radius: border::right(theme::WINDOW_RADIUS),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

// ─── Left panel ──────────────────────────────────────────────────────────────

fn view_left_panel(_state: &State) -> Element<'static, Message> {
    let logo = svg(svg::Handle::from_memory(assets::NCODE_LOGO_SVG))
        .width(84)
        .height(84);

    let title = text("Welcome to Ncode")
        .size(26)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let version = text("Version 0.1.0 beta")
        .size(12)
        .color(theme::TEXT_MUTED);

    let header = column![logo, title, version]
        .align_x(Alignment::Center)
        .spacing(5);

    // Three primary action rows (Xcode style: icon + title + subtitle)
    let actions = column![
        welcome_action_row(
            assets::ICON_NEW_PROJECT_SVG,
            "Create New Project…",
            "Create an app for iPhone, iPad, Mac, Apple Watch, or Apple TV.",
            Message::CreateNewProject,
        ),
        welcome_action_row(
            assets::ICON_CLONE_PROJECT_SVG,
            "Clone Git Repository…",
            "Start working on something from a Git repository.",
            Message::OpenCloneView,
        ),
        welcome_action_row(
            assets::ICON_OPEN_PROJECT_SVG,
            "Open Existing Project…",
            "Open an existing project folder, Package.swift, .xcodeproj, or any file.",
            Message::PickOpenFolder,
        ),
    ]
    .spacing(4)
    .width(380);

    let body = column![header, space().height(22), actions].align_x(Alignment::Center);

    column![
        window_controls_bar(),
        center(body).height(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

/// Xcode-style action row: left-aligned icon (26 px), bold title 13 px, muted subtitle 11.5 px.
fn welcome_action_row<'a>(
    icon_bytes: &'static [u8],
    title: &'static str,
    subtitle: &'static str,
    on_press: Message,
) -> Element<'a, Message> {
    let icon = svg(svg::Handle::from_memory(icon_bytes))
        .width(26)
        .height(26);

    let labels = column![
        text(title)
            .size(13)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        text(subtitle)
            .size(11.5)
            .color(theme::TEXT_MUTED),
    ]
    .spacing(2);

    let content = row![icon, labels]
        .spacing(14)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    button(content)
        .width(Length::Fill)
        .padding([7, 10])
        .style(theme::action_row_style)
        .on_press(on_press)
        .into()
}

// ─── Right panel ─────────────────────────────────────────────────────────────

fn view_right_panel(state: &State) -> Element<'_, Message> {
    if state.recent_entries.is_empty() {
        // Empty state — centred in the right panel
        return center(
            column![
                svg(svg::Handle::from_memory(assets::ICON_OPEN_PROJECT_SVG))
                    .width(36)
                    .height(36)
                    .style(|_theme, _status| iced::widget::svg::Style {
                        color: Some(theme::TEXT_MUTED),
                    }),
                text("No Recent Projects")
                    .size(13)
                    .font(theme::semibold_font())
                    .color(theme::TEXT_PRIMARY),
                text("Projects you open will appear here.")
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    }

    let header = row![
        text("Recents")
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

    let mut items = column![].spacing(2).padding(padding::left(10).right(10).bottom(14));

    for (index, entry) in state.recent_entries.iter().enumerate() {
        items = items.push(recent_entry_row(index, entry));
    }

    column![header, scrollable(items).height(Length::Fill)]
        .height(Length::Fill)
        .into()
}

fn recent_entry_row<'a>(index: usize, entry: &'a RecentEntry) -> Element<'a, Message> {
    // Pick an icon based on detected project kind or fallback to folder/file
    let icon_bytes: &'static [u8] = match entry.kind {
        RecentKind::Folder => assets::ICON_OPEN_PROJECT_SVG,
        RecentKind::File => assets::ICON_FILE_SVG,
    };

    // Abbreviate the path: show at most 3 path components from the end
    let path_str = entry.path.display().to_string();
    let abbreviated = abbreviate_path(&path_str, 3);

    let item = button(
        row![
            svg(svg::Handle::from_memory(icon_bytes))
                .width(24)
                .height(24)
                .style(|_theme, _status| iced::widget::svg::Style { color: None }),
            column![
                text(&entry.name)
                    .size(13)
                    .font(theme::semibold_font())
                    .color(theme::TEXT_PRIMARY),
                text(abbreviated)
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
    .padding([6, 10])
    .style(|_theme, status| {
        let bg = match status {
            button::Status::Hovered => {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.09)))
            }
            button::Status::Pressed => {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.15)))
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

    item.into()
}

/// Returns an icon for a given `ProjectKind` for use in the recent list.
/// Currently we display the same folder icon; this is the hook for Phase-6 enrichment.
#[allow(dead_code)]
fn icon_for_kind(_kind: &ProjectKind) -> &'static [u8] {
    assets::ICON_OPEN_PROJECT_SVG
}

/// Abbreviates a path string to its last `max_parts` components, prefixing with `…/` if trimmed.
fn abbreviate_path(path: &str, max_parts: usize) -> String {
    // Normalise separators so this works on all platforms
    let normalised = path.replace('\\', "/");
    let parts: Vec<&str> = normalised.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() <= max_parts {
        return path.to_string();
    }
    let tail = parts[parts.len() - max_parts..].join("/");
    format!("…/{tail}")
}
