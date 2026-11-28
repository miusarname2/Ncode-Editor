//! Xcode-like IDE workspace:
//! - Top toolbar with Run/Stop, Scheme/Device selector, Status pill, and standard top-right `⚙️ − 🗗 ×` window controls.
//! - Left Navigator sidebar (Project root and files).
//! - Center:
//!     * If project root is clicked -> Project Settings (General tab, Supported Destinations, Minimum Deployments, Identity, etc.)
//!     * If code file (ContentView.swift, etc.) is clicked -> Professional Code Editor with gutter, line numbers, active cursor indicator, syntax highlighting + Live iPhone 15 Pro simulator preview.

use crate::app::{IdeItem, IdeTab, Message, State};
use crate::assets;
use crate::theme;
use iced::border;
use iced::font::Font;
use iced::padding;
use iced::widget::{
    button, center, checkbox, column, container, row, scrollable, space, svg,
    text, text_editor, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

const TOP_BAR_BG: Color = Color::from_rgb(37.0 / 255.0, 37.0 / 255.0, 38.0 / 255.0);
const SIDEBAR_BG: Color = Color::from_rgb(30.0 / 255.0, 30.0 / 255.0, 32.0 / 255.0);
const EDITOR_BG: Color = Color::from_rgb(26.0 / 255.0, 26.0 / 255.0, 28.0 / 255.0);
const GUTTER_BG: Color = Color::from_rgb(31.0 / 255.0, 31.0 / 255.0, 34.0 / 255.0);
const CANVAS_BG: Color = Color::from_rgb(52.0 / 255.0, 55.0 / 255.0, 60.0 / 255.0);
const STATUS_PILL_BG: Color = Color::from_rgb(48.0 / 255.0, 48.0 / 255.0, 50.0 / 255.0);
const SETTINGS_BG: Color = Color::from_rgb(28.0 / 255.0, 28.0 / 255.0, 30.0 / 255.0);

pub fn view(state: &State) -> Element<'_, Message> {
    let top_toolbar = view_top_toolbar(state);
    let main_workspace = row![
        view_navigator_sidebar(state),
        view_center_content(state),
    ]
    .height(Length::Fill)
    .width(Length::Fill);

    let content = column![top_toolbar, main_workspace].height(Length::Fill);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(EDITOR_BG)),
            border: Border {
                radius: border::radius(theme::WINDOW_RADIUS),
                width: 1.0,
                color: theme::BORDER_SUBTLE,
            },
            ..container::Style::default()
        })
        .into()
}

fn view_top_toolbar(state: &State) -> Element<'_, Message> {
    // Left controls: Back to Welcome, Run button, Scheme/Device selector
    let back_btn = button(
        row![
            text("❮").size(11).color(theme::TEXT_MUTED),
            text("Welcome").size(11.5).color(theme::TEXT_MUTED),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([3, 8])
    .style(theme::action_row_style)
    .on_press(Message::IdeBackToWelcome);

    let run_btn = button(center(text("▶").size(12).color(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0))).width(22).height(22))
        .padding(0)
        .style(theme::action_row_style)
        .on_press(Message::IdeRunProject);

    let stop_btn = button(center(text("◼").size(10).color(theme::TEXT_MUTED)).width(22).height(22))
        .padding(0)
        .style(theme::action_row_style)
        .on_press(Message::IdeStopProject);

    let scheme_selector = container(
        row![
            svg(svg::Handle::from_memory(assets::ICON_OPEN_PROJECT_SVG)).width(14).height(14),
            text(&state.ide.project_name)
                .size(11.5)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            text("›").size(11).color(theme::TEXT_MUTED),
            text("iPhone 15 Pro").size(11.5).color(theme::TEXT_MUTED),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([3, 10])
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
        border: Border {
            radius: 5.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
        },
        ..container::Style::default()
    });

    let left_group = row![back_btn, run_btn, stop_btn, scheme_selector]
        .spacing(8)
        .align_y(Alignment::Center);

    // Center pill: Status report
    let center_status = container(
        row![
            text("✓")
                .size(11)
                .color(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)),
            text(format!("{}: Ready | Build Succeeded", state.ide.project_name))
                .size(11.5)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([3, 14])
    .style(|_theme| container::Style {
        background: Some(Background::Color(STATUS_PILL_BG)),
        border: Border {
            radius: 12.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
        },
        ..container::Style::default()
    });

    // Right group: Standard clean window options (⚙ Settings, − Minimize, 🗖/🗗 Maximize/Restore, ✕ Close)
    let right_window_controls = row![
        settings_icon_btn(Message::IdeSelectItem(IdeItem::ProjectRoot)),
        native_caption_btn(CaptionAction::Minimize, Message::MinimizeWindow),
        native_caption_btn(CaptionAction::MaximizeRestore, Message::MaximizeWindow),
        native_close_btn(Message::CloseWindow),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    container(
        row![
            left_group,
            space().width(Length::Fill),
            center_status,
            space().width(Length::Fill),
            right_window_controls,
        ]
        .align_y(Alignment::Center)
        .padding(padding::left(10).right(12).top(6).bottom(6)),
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(TOP_BAR_BG)),
        border: Border {
            radius: border::top(theme::WINDOW_RADIUS),
            width: 1.0,
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.4),
        },
        ..container::Style::default()
    })
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaptionAction {
    Minimize,
    MaximizeRestore,
}

fn settings_icon_btn<'a>(on_press: Message) -> Element<'a, Message> {
    button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_SETTINGS_SVG))
                .width(13)
                .height(13)
                .style(|_theme, _status| svg::Style {
                    color: Some(theme::TEXT_MUTED),
                }),
        )
        .width(28)
        .height(24),
    )
    .padding(0)
    .style(|_theme, status| {
        let bg = match status {
            button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.09))),
            button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.16))),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: theme::TEXT_PRIMARY,
            border: border::rounded(4),
            ..button::Style::default()
        }
    })
    .on_press(on_press)
    .into()
}

fn native_caption_btn<'a>(action: CaptionAction, on_press: Message) -> Element<'a, Message> {
    let glyph = match action {
        CaptionAction::Minimize => {
            #[cfg(target_os = "windows")]
            { "\u{E921}" }
            #[cfg(not(target_os = "windows"))]
            { "−" }
        }
        CaptionAction::MaximizeRestore => {
            #[cfg(target_os = "windows")]
            { "\u{E923}" }
            #[cfg(not(target_os = "windows"))]
            { "🗗" }
        }
    };

    button(
        center(
            text(glyph)
                .size(10)
                .font(theme::window_control_font())
                .color(theme::TEXT_MUTED),
        )
        .width(30)
        .height(24),
    )
    .padding(0)
    .style(|_theme, status| {
        let bg = match status {
            button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.09))),
            button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.16))),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: theme::TEXT_PRIMARY,
            border: border::rounded(4),
            ..button::Style::default()
        }
    })
    .on_press(on_press)
    .into()
}

fn native_close_btn<'a>(on_press: Message) -> Element<'a, Message> {
    let glyph = {
        #[cfg(target_os = "windows")]
        { "\u{E8BB}" }
        #[cfg(not(target_os = "windows"))]
        { "✕" }
    };

    button(
        center(
            text(glyph)
                .size(10)
                .font(theme::window_control_font())
                .color(theme::TEXT_MUTED),
        )
        .width(30)
        .height(24),
    )
    .padding(0)
    .style(|_theme, status| {
        let (bg, icon_color) = match status {
            button::Status::Hovered => (
                Some(Background::Color(Color::from_rgb(232.0 / 255.0, 17.0 / 255.0, 35.0 / 255.0))),
                Color::WHITE,
            ),
            button::Status::Pressed => (
                Some(Background::Color(Color::from_rgb(180.0 / 255.0, 10.0 / 255.0, 25.0 / 255.0))),
                Color::WHITE,
            ),
            _ => (None, theme::TEXT_MUTED),
        };
        button::Style {
            background: bg,
            text_color: icon_color,
            border: border::rounded(4),
            ..button::Style::default()
        }
    })
    .on_press(on_press)
    .into()
}

fn view_navigator_sidebar(state: &State) -> Element<'_, Message> {
    let sidebar_title = row![
        text("NAVIGATOR")
            .size(10.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_MUTED),
        space().width(Length::Fill),
        text("⌥ ⌘ 1").size(10).color(theme::TEXT_MUTED),
    ]
    .padding(padding::left(12).right(12).top(10).bottom(6));

    let is_root_selected = state.ide.selected_item == IdeItem::ProjectRoot;
    let is_file_selected = state.ide.selected_item == IdeItem::ContentViewSwift;
    let is_app_selected = state.ide.selected_item == IdeItem::AppSwift;
    let is_item_selected = state.ide.selected_item == IdeItem::ItemSwift;

    let root_item = button(
        row![
            text("⌵").size(11).color(theme::TEXT_MUTED),
            svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG)).width(15).height(15),
            text(&state.ide.project_name)
                .size(12.5)
                .font(theme::semibold_font())
                .color(if is_root_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([5, 8])
    .style(move |_theme, status| sidebar_item_style(is_root_selected, status))
    .on_press(Message::IdeSelectItem(IdeItem::ProjectRoot));

    let folder_item = row![
        space().width(12),
        text("⌵").size(11).color(theme::TEXT_MUTED),
        svg(svg::Handle::from_memory(assets::ICON_OPEN_PROJECT_SVG)).width(15).height(15),
        text(&state.ide.project_name).size(12).color(theme::TEXT_MUTED),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .padding([4, 8]);

    let app_item = button(
        row![
            space().width(24),
            svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG)).width(15).height(15),
            text(format!("{}App.swift", state.ide.project_name))
                .size(12)
                .color(if is_app_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([4, 8])
    .style(move |_theme, status| sidebar_item_style(is_app_selected, status))
    .on_press(Message::IdeSelectItem(IdeItem::AppSwift));

    let content_view_item = button(
        row![
            space().width(24),
            svg(svg::Handle::from_memory(assets::ICON_FILE_SVG)).width(15).height(15),
            text("ContentView.swift")
                .size(12)
                .color(if is_file_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([4, 8])
    .style(move |_theme, status| sidebar_item_style(is_file_selected, status))
    .on_press(Message::IdeSelectItem(IdeItem::ContentViewSwift));

    let item_swift_item = if state.ide.has_item_swift {
        let btn = button(
            row![
                space().width(24),
                svg(svg::Handle::from_memory(assets::ICON_FILE_SVG)).width(15).height(15),
                text("Item.swift")
                    .size(12)
                    .color(if is_item_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
            ]
            .spacing(7)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding([4, 8])
        .style(move |_theme, status| sidebar_item_style(is_item_selected, status))
        .on_press(Message::IdeSelectItem(IdeItem::ItemSwift));

        Some(btn)
    } else {
        None
    };

    let assets_item = row![
        space().width(24),
        svg(svg::Handle::from_memory(assets::TEMPLATE_STICKER_SVG)).width(15).height(15),
        text("Assets.xcassets").size(12).color(theme::TEXT_MUTED),
    ]
    .spacing(7)
    .align_y(Alignment::Center)
    .padding([4, 8]);

    let tests_folder = row![
        space().width(12),
        text("⌵").size(11).color(theme::TEXT_MUTED),
        svg(svg::Handle::from_memory(assets::ICON_OPEN_PROJECT_SVG)).width(15).height(15),
        text(format!("{}Tests", state.ide.project_name)).size(12).color(theme::TEXT_MUTED),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .padding([4, 8]);

    let mut file_tree = column![
        root_item,
        folder_item,
        app_item,
        content_view_item,
    ];

    if let Some(item_btn) = item_swift_item {
        file_tree = file_tree.push(item_btn);
    }

    file_tree = file_tree
        .push(assets_item)
        .push(tests_folder)
        .spacing(2)
        .padding(padding::left(6).right(6));

    let filter_bar = row![
        text("+").size(14).color(theme::TEXT_MUTED),
        space().width(6),
        text_input("Filter", "")
            .size(11)
            .padding([2, 6])
            .style(theme::input_style),
    ]
    .align_y(Alignment::Center)
    .padding([8, 10]);

    container(
        column![
            sidebar_title,
            scrollable(file_tree).height(Length::Fill),
            filter_bar,
        ]
        .height(Length::Fill),
    )
    .width(230)
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(SIDEBAR_BG)),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn sidebar_item_style(is_selected: bool, status: button::Status) -> button::Style {
    let bg = if is_selected {
        Some(Background::Color(theme::ACCENT_BLUE))
    } else {
        match status {
            button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
            button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.10))),
            _ => None,
        }
    };

    button::Style {
        background: bg,
        text_color: theme::TEXT_PRIMARY,
        border: border::rounded(5),
        ..button::Style::default()
    }
}

fn view_center_content(state: &State) -> Element<'_, Message> {
    if state.ide.selected_item == IdeItem::ProjectRoot {
        view_project_settings(state)
    } else {
        view_code_editor_and_canvas(state)
    }
}

// =========================================================================
// PROJECT SETTINGS VIEW (IMAGE 3)
// =========================================================================
fn view_project_settings(state: &State) -> Element<'_, Message> {
    let tabs_header = row![
        tab_button("General", state.ide.settings_tab == IdeTab::General, Message::IdeSettingsTab(IdeTab::General)),
        tab_button("Signing & Capabilities", state.ide.settings_tab == IdeTab::Signing, Message::IdeSettingsTab(IdeTab::Signing)),
        tab_button("Resource Tags", state.ide.settings_tab == IdeTab::ResourceTags, Message::IdeSettingsTab(IdeTab::ResourceTags)),
        tab_button("Info", state.ide.settings_tab == IdeTab::Info, Message::IdeSettingsTab(IdeTab::Info)),
        tab_button("Build Settings", state.ide.settings_tab == IdeTab::BuildSettings, Message::IdeSettingsTab(IdeTab::BuildSettings)),
        tab_button("Build Phases", state.ide.settings_tab == IdeTab::BuildPhases, Message::IdeSettingsTab(IdeTab::BuildPhases)),
        tab_button("Build Rules", state.ide.settings_tab == IdeTab::BuildRules, Message::IdeSettingsTab(IdeTab::BuildRules)),
    ]
    .spacing(4)
    .padding(padding::left(16).top(10).bottom(8));

    // Section 1: Supported Destinations
    let destinations_title = text("⌵ Supported Destinations")
        .size(12.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let dest_table = column![
        row![
            text("Destination").size(11).font(theme::semibold_font()).color(theme::TEXT_MUTED).width(180),
            text("SDK").size(11).font(theme::semibold_font()).color(theme::TEXT_MUTED).width(100),
        ]
        .spacing(12),
        destination_row("📱 iPhone", "iOS"),
        destination_row("📱 iPad", "iOS"),
        destination_row("💻 Mac (Designed for iPad)", "iOS"),
        destination_row("👓 Apple Vision (Designed for iPad)", "iOS"),
    ]
    .spacing(6);

    let section_destinations = column![destinations_title, dest_table].spacing(8);

    // Section 2: Minimum Deployments
    let deployments_title = text("⌵ Minimum Deployments")
        .size(12.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let deployments_row = row![
        text("iOS").size(12).color(theme::TEXT_MUTED).width(80),
        text_input("", "17.4")
            .size(12)
            .padding([3, 8])
            .width(100)
            .style(theme::input_style),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let section_deployments = column![deployments_title, deployments_row].spacing(8);

    // Section 3: Identity
    let identity_title = text("⌵ Identity")
        .size(12.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let bundle_id = format!("com.example.{}", state.ide.project_name);
    let identity_form = column![
        settings_input_row("App Category", "None"),
        settings_input_row("Display Name", &state.ide.project_name),
        settings_input_row("Bundle Identifier", &bundle_id),
        settings_input_row("Version", "1.0"),
        settings_input_row("Build", "1"),
    ]
    .spacing(8);

    let section_identity = column![identity_title, identity_form].spacing(8);

    // Section 4: Deployment Info
    let deploy_info_title = text("⌵ Deployment Info")
        .size(12.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let deploy_info_boxes = column![
        checkbox(true).label("iPhone: Portrait").size(13).text_size(11.5).style(theme::checkbox_style),
        checkbox(true).label("iPhone: Landscape Left").size(13).text_size(11.5).style(theme::checkbox_style),
        checkbox(true).label("iPhone: Landscape Right").size(13).text_size(11.5).style(theme::checkbox_style),
        checkbox(true).label("iPad: Multitasking & Split View").size(13).text_size(11.5).style(theme::checkbox_style),
    ]
    .spacing(6);

    let section_deploy_info = column![deploy_info_title, deploy_info_boxes].spacing(8);

    let body_scroll = scrollable(
        column![
            section_destinations,
            section_deployments,
            section_identity,
            section_deploy_info,
        ]
        .spacing(24)
        .padding(padding::left(24).right(24).top(14).bottom(24)),
    )
    .height(Length::Fill);

    container(column![tabs_header, body_scroll].height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(SETTINGS_BG)),
            ..container::Style::default()
        })
        .into()
}

fn tab_button<'a>(label: &'static str, is_active: bool, on_press: Message) -> Element<'a, Message> {
    button(
        text(label)
            .size(11.5)
            .font(if is_active { theme::semibold_font() } else { theme::system_ui_font() })
            .color(if is_active { Color::WHITE } else { theme::TEXT_MUTED }),
    )
    .padding([4, 10])
    .style(move |_theme, status| {
        let bg = if is_active {
            Some(Background::Color(theme::ACCENT_BLUE))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
                _ => None,
            }
        };
        button::Style {
            background: bg,
            text_color: theme::TEXT_PRIMARY,
            border: border::rounded(5),
            ..button::Style::default()
        }
    })
    .on_press(on_press)
    .into()
}

fn destination_row<'a>(name: &'static str, sdk: &'static str) -> Element<'a, Message> {
    row![
        text(name).size(12).color(theme::TEXT_PRIMARY).width(180),
        text(sdk).size(12).color(theme::TEXT_MUTED).width(100),
    ]
    .spacing(12)
    .into()
}

fn settings_input_row<'a>(label: &'static str, val: &str) -> Element<'a, Message> {
    row![
        text(label)
            .size(12)
            .color(theme::TEXT_MUTED)
            .width(140)
            .align_x(iced::alignment::Horizontal::Right),
        text_input("", val)
            .size(12)
            .padding([3, 8])
            .width(280)
            .style(theme::input_style),
    ]
    .spacing(14)
    .align_y(Alignment::Center)
    .into()
}

// =========================================================================
// CODE EDITOR + LIVE CANVAS SIMULATOR (IMAGE 1)
// =========================================================================
fn view_code_editor_and_canvas(state: &State) -> Element<'_, Message> {
    let current_file_name = match state.ide.selected_item {
        IdeItem::ProjectRoot => "Project",
        IdeItem::AppSwift => "App.swift",
        IdeItem::ContentViewSwift => "ContentView.swift",
        IdeItem::ItemSwift => "Item.swift",
    };

    let language_badge = match state.ide.current_extension.as_str() {
        "swift" => "Swift",
        "rs" => "Rust",
        "json" => "JSON",
        _ => "Plain Text",
    };

    let cursor = state.ide.editor_content.cursor();
    let current_line_idx = cursor.position.line;
    let current_col_idx = cursor.position.column;
    let total_lines = state.ide.editor_content.line_count().max(1);

    // Breadcrumbs bar: Ncode > Project > File > Language Badge
    let breadcrumb_bar = row![
        text(format!("{} › {} › {}", state.ide.project_name, state.ide.project_name, current_file_name))
            .size(11)
            .color(theme::TEXT_MUTED),
        space().width(Length::Fill),
        container(
            text(format!("{} ▾", language_badge))
                .size(10.5)
                .font(theme::semibold_font())
                .color(theme::ACCENT_BLUE),
        )
        .padding([2, 8])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.12))),
            border: Border {
                radius: 4.0.into(),
                width: 1.0,
                color: Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.25),
            },
            ..container::Style::default()
        }),
    ]
    .align_y(Alignment::Center)
    .padding(padding::left(16).right(16).top(6).bottom(6));

    let syntax_token = match state.ide.current_extension.as_str() {
        "swift" => "swift",
        "rs" => "rs",
        "json" => "json",
        _ => "txt",
    };

    // Professional Code Editor Gutter (Xcode-like Line Numbers)
    let mut gutter_column = column![].spacing(0);
    for idx in 0..total_lines {
        let is_current = idx == current_line_idx;
        let line_num = text(format!("{:>3}", idx + 1))
            .size(12)
            .font(Font::MONOSPACE)
            .color(if is_current {
                theme::TEXT_PRIMARY
            } else {
                Color::from_rgb(95.0 / 255.0, 95.0 / 255.0, 105.0 / 255.0)
            });

        gutter_column = gutter_column.push(line_num);
    }

    let gutter_container = container(gutter_column)
        .padding(padding::top(12).bottom(12).left(10).right(8))
        .style(|_theme| container::Style {
            background: Some(Background::Color(GUTTER_BG)),
            border: Border {
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                ..Border::default()
            },
            ..container::Style::default()
        });

    // Native text_editor with active syntax highlighting (syntect)
    let editor_widget = text_editor(&state.ide.editor_content)
        .font(Font::MONOSPACE)
        .size(13)
        .padding(12)
        .highlight(syntax_token, iced::highlighter::Theme::SolarizedDark)
        .style(theme::ide_editor_style)
        .on_action(Message::IdeEditorAction);

    let editor_area = row![gutter_container, editor_widget].height(Length::Fill);

    let editor_column = container(
        column![breadcrumb_bar, editor_area].height(Length::Fill),
    )
    .width(Length::FillPortion(54))
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(EDITOR_BG)),
        ..container::Style::default()
    });

    let canvas_preview = view_canvas_simulator(state, current_line_idx + 1, current_col_idx + 1);

    row![editor_column, canvas_preview]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn view_canvas_simulator(_state: &State, line: usize, col: usize) -> Element<'_, Message> {
    let canvas_top_bar = row![
        text("📌 ContentView").size(11.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
        space().width(Length::Fill),
        text("iPhone 15 Pro").size(11).color(theme::TEXT_MUTED),
    ]
    .padding(padding::left(14).right(14).top(6).bottom(6));

    // Realistic iPhone 15 Pro mockup
    let phone_screen_content = column![
        space().height(16),
        // Dynamic Island
        container(space().width(64).height(18))
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::BLACK)),
                border: border::rounded(9),
                ..container::Style::default()
            }),
        space().height(Length::Fill),
        // Live SwiftUI view rendered inside device:
        svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG)).width(28).height(28),
        text("Hello, world!")
            .size(15)
            .font(theme::semibold_font())
            .color(Color::from_rgb(20.0 / 255.0, 20.0 / 255.0, 22.0 / 255.0)),
        space().height(Length::Fill),
        // Home indicator line
        container(space().width(72).height(3))
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgb(180.0 / 255.0, 180.0 / 255.0, 180.0 / 255.0))),
                border: border::rounded(2),
                ..container::Style::default()
            }),
        space().height(8),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fill)
    .height(Length::Fill);

    let phone_screen = container(phone_screen_content)
        .width(180)
        .height(340)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::WHITE)),
            border: border::rounded(32),
            ..container::Style::default()
        });

    let phone_chassis = container(phone_screen)
        .padding(4)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(24.0 / 255.0, 24.0 / 255.0, 26.0 / 255.0))),
            border: Border {
                radius: 36.0.into(),
                width: 2.0,
                color: Color::from_rgb(60.0 / 255.0, 60.0 / 255.0, 65.0 / 255.0),
            },
            ..container::Style::default()
        });

    let bottom_controls = row![
        text("▶ Live").size(11).color(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)),
        space().width(Length::Fill),
        text(format!("Line: {} Col: {}", line, col)).size(10.5).color(theme::TEXT_MUTED),
    ]
    .padding(padding::left(12).right(12).top(4).bottom(6));

    container(
        column![
            canvas_top_bar,
            center(phone_chassis).height(Length::Fill),
            bottom_controls,
        ]
        .height(Length::Fill),
    )
    .width(Length::FillPortion(46))
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(CANVAS_BG)),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}
