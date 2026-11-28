//! Xcode-like IDE workspace:
//! - Top toolbar with Run/Stop, Scheme/Device selector, Status pill, and standard top-right `⚙️ − 🗗 ×` window controls.
//! - Left Navigator sidebar (Project root and files).
//! - Center:
//!     * If project root is clicked -> Project Settings (General tab, Supported Destinations, Minimum Deployments, Identity, etc.)
//!     * If code file (ContentView.swift, etc.) is clicked -> Professional Code Editor with gutter, line numbers, active cursor indicator, syntax highlighting + Live iPhone 15 Pro simulator preview.

use crate::app::{ContextAction, FileNode, IdeItem, IdeTab, Message, SplitterKind, State};
use crate::assets;
use crate::services::highlighter;
use crate::theme;
use iced::border;
use iced::font::Font;
use iced::mouse::Interaction;
use iced::padding;
use iced::widget::{
    button, center, checkbox, column, container, mouse_area, row, scrollable, space, stack, svg,
    text, text_editor, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Vector};
use std::path::PathBuf;

const TOP_BAR_BG: Color = Color::from_rgba(34.0 / 255.0, 36.0 / 255.0, 40.0 / 255.0, 0.94);
const SIDEBAR_TRANSLUCENT_BG: Color = Color::from_rgba(22.0 / 255.0, 26.0 / 255.0, 36.0 / 255.0, 0.78);
const EDITOR_BG: Color = Color::from_rgb(28.0 / 255.0, 28.0 / 255.0, 31.0 / 255.0);
const GUTTER_BG: Color = Color::from_rgb(31.0 / 255.0, 31.0 / 255.0, 34.0 / 255.0);
const CANVAS_BG: Color = Color::from_rgb(52.0 / 255.0, 55.0 / 255.0, 60.0 / 255.0);
const STATUS_PILL_BG: Color = Color::from_rgba(52.0 / 255.0, 54.0 / 255.0, 60.0 / 255.0, 0.9);
const SETTINGS_BG: Color = Color::from_rgb(28.0 / 255.0, 28.0 / 255.0, 30.0 / 255.0);
const XCODE_BLUE_SELECT: Color = Color::from_rgb(10.0 / 255.0, 108.0 / 255.0, 232.0 / 255.0);

pub fn view(state: &State) -> Element<'_, Message> {
    let top_toolbar = view_top_toolbar(state);

    let mut workspace_row = row![].height(Length::Fill).width(Length::Fill);
    if state.ide.sidebar_visible {
        workspace_row = workspace_row
            .push(view_navigator_sidebar(state))
            .push(vertical_splitter(SplitterKind::Sidebar));
    }
    workspace_row = workspace_row.push(view_center_content(state));

    let content = column![top_toolbar, workspace_row].height(Length::Fill);

    let base = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(|_theme| container::Style {
            background: None,
            border: Border {
                radius: border::radius(theme::WINDOW_RADIUS),
                width: 1.0,
                color: theme::BORDER_SUBTLE,
            },
            ..container::Style::default()
        });

    if let Some(menu_pos) = state.ide.context_menu {
        stack![base, view_context_menu_overlay(state, menu_pos)].into()
    } else {
        base.into()
    }
}

fn vertical_splitter<'a>(kind: SplitterKind) -> Element<'a, Message> {
    let line = container(space().width(1).height(Length::Fill))
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
            ..container::Style::default()
        });

    mouse_area(
        container(center(line).width(4).height(Length::Fill))
            .width(4)
            .height(Length::Fill),
    )
    .interaction(Interaction::ResizingHorizontally)
    .on_press(Message::IdeStartDragSplitter(kind))
    .into()
}

fn view_top_toolbar(state: &State) -> Element<'_, Message> {
    // 1. Sidebar toggle + Back + Stop/Run
    let sidebar_toggle_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_SIDEBAR_TOGGLE_SVG))
                .width(16)
                .height(14)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if state.ide.sidebar_visible {
                        theme::TEXT_PRIMARY
                    } else {
                        theme::TEXT_MUTED
                    }),
                }),
        )
        .width(26)
        .height(22),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleSidebar);

    let back_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_CHEVRON_LEFT_SVG))
                .width(12)
                .height(12)
                .style(|_theme, _status| svg::Style {
                    color: Some(theme::TEXT_MUTED),
                }),
        )
        .width(20)
        .height(22),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeBackToWelcome);

    let stop_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_STOP_SVG))
                .width(10)
                .height(10)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if state.ide.is_running {
                        Color::from_rgb(235.0 / 255.0, 87.0 / 255.0, 87.0 / 255.0)
                    } else {
                        Color::from_rgb(130.0 / 255.0, 134.0 / 255.0, 142.0 / 255.0)
                    }),
                }),
        )
        .width(22)
        .height(22),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeStopProject);

    let run_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_PLAY_SVG))
                .width(12)
                .height(12)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if state.ide.is_running {
                        Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)
                    } else {
                        Color::from_rgb(175.0 / 255.0, 180.0 / 255.0, 190.0 / 255.0)
                    }),
                }),
        )
        .width(22)
        .height(22),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeRunProject);

    let left_controls = row![sidebar_toggle_btn, back_btn, stop_btn, run_btn]
        .spacing(4)
        .align_y(Alignment::Center);

    // Subtle vertical divider between sidebar zone and scheme/status zone
    let divider = container(space().width(1).height(20)).style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
        ..container::Style::default()
    });

    // 2. Git branch + Project Name block (only show branch if .git is initialized)
    let branch_block = if let Some(ref branch) = state.ide.git_branch {
        row![
            svg(svg::Handle::from_memory(assets::ICON_BRANCH_SVG))
                .width(13)
                .height(13)
                .style(|_theme, _status| svg::Style {
                    color: Some(theme::TEXT_MUTED),
                }),
            column![
                text(&state.ide.project_name)
                    .size(11.5)
                    .font(theme::semibold_font())
                    .color(theme::TEXT_PRIMARY),
                text(branch)
                    .size(10)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(0),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
    } else {
        row![
            svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG))
                .width(14)
                .height(14),
            column![
                text(&state.ide.project_name)
                    .size(11.5)
                    .font(theme::semibold_font())
                    .color(theme::TEXT_PRIMARY),
                text("Local Project")
                    .size(10)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(0),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
    };

    // 3. Scheme & Destination Selector Pill
    let scheme_pill = container(
        row![
            svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG))
                .width(13)
                .height(13),
            text(&state.ide.project_name)
                .size(11.5)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            text("›").size(11).color(theme::TEXT_MUTED),
            svg(svg::Handle::from_memory(assets::ICON_IPHONE_BLUE_SVG))
                .width(10)
                .height(14),
            text("iPhone 15 Pro")
                .size(11.5)
                .color(theme::TEXT_PRIMARY),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([3, 10])
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
        },
        ..container::Style::default()
    });

    // 4. Center-right Status / Indexing Pill
    let status_badge = container(
        center(
            text(if state.ide.is_running { "▶" } else { "2" })
                .size(9.5)
                .font(theme::semibold_font())
                .color(Color::WHITE),
        )
        .width(16)
        .height(16),
    )
    .style(move |_theme| container::Style {
        background: Some(Background::Color(if state.ide.is_running {
            Color::from_rgb(52.0 / 255.0, 199.0 / 255.0, 89.0 / 255.0)
        } else {
            theme::ACCENT_BLUE
        })),
        border: border::rounded(8),
        ..container::Style::default()
    });

    let status_pill = container(
        row![
            text(format!("{} | {}", state.ide.project_name, state.ide.build_status))
                .size(11)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            status_badge,
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([3, 10])
    .style(|_theme| container::Style {
        background: Some(Background::Color(STATUS_PILL_BG)),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.09),
        },
        ..container::Style::default()
    });

    let add_btn = button(
        center(text("+").size(15).color(theme::TEXT_MUTED))
            .width(22)
            .height(22),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeRefreshTree);

    // Xcode Toolbar occupies left to ~3/4 width, leaving right corner for native caption buttons
    let xcode_toolbar_section = row![
        left_controls,
        divider,
        branch_block,
        space().width(8),
        scheme_pill,
        space().width(Length::Fill),
        status_pill,
        add_btn,
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .width(Length::FillPortion(3));

    // Right group: Untouched standard clean window options (⚙ Settings, − Minimize, 🗗 Maximize/Restore, ✕ Close)
    let right_window_controls = row![
        settings_icon_btn(Message::IdeSelectProjectRoot),
        native_caption_btn(CaptionAction::Minimize, Message::MinimizeWindow),
        native_caption_btn(CaptionAction::MaximizeRestore, Message::MaximizeWindow),
        native_close_btn(Message::CloseWindow),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    container(
        row![
            xcode_toolbar_section,
            space().width(Length::FillPortion(1)),
            right_window_controls,
        ]
        .align_y(Alignment::Center)
        .padding(padding::left(10).right(12).top(5).bottom(5)),
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(TOP_BAR_BG)),
        border: Border {
            radius: border::top(theme::WINDOW_RADIUS),
            width: 1.0,
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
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
    // 1. Xcode Top Navigator Tab Bar (Folder, Bookmark, Search, Issue, Test, Report)
    let nav_icons: [(&[u8], usize); 6] = [
        (assets::ICON_NAV_FOLDER_SVG, 0),
        (assets::ICON_NAV_BOOKMARK_SVG, 1),
        (assets::ICON_NAV_SEARCH_SVG, 2),
        (assets::ICON_NAV_ISSUE_SVG, 3),
        (assets::ICON_NAV_TEST_SVG, 4),
        (assets::ICON_NAV_REPORT_SVG, 5),
    ];

    let mut nav_tab_row = row![].spacing(2).align_y(Alignment::Center);
    for (icon_bytes, idx) in nav_icons {
        let is_active = state.ide.active_navigator_tab == idx;
        let btn = button(
            center(
                svg(svg::Handle::from_memory(icon_bytes))
                    .width(13)
                    .height(13)
                    .style(move |_theme, _status| svg::Style {
                        color: Some(if is_active {
                            theme::ACCENT_BLUE
                        } else {
                            theme::TEXT_MUTED
                        }),
                    }),
            )
            .width(30)
            .height(24),
        )
        .padding(0)
        .style(move |_theme, status| {
            let bg = match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
                _ => None,
            };
            button::Style {
                background: bg,
                border: border::rounded(4),
                ..button::Style::default()
            }
        })
        .on_press(Message::IdeNavigatorTab(idx));
        nav_tab_row = nav_tab_row.push(btn);
    }

    let nav_header = container(nav_tab_row)
        .width(Length::Fill)
        .height(28)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .padding(padding::left(6).right(6))
        .style(|_theme| container::Style {
            border: Border {
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
                ..Border::default()
            },
            ..container::Style::default()
        });

    // 2. Project Root Header Item
    let is_root_selected = state.ide.show_project_settings;
    let root_item = button(
        row![
            text("⌵").size(10).color(theme::TEXT_MUTED),
            svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG))
                .width(15)
                .height(15),
            text(&state.ide.project_name)
                .size(12.5)
                .font(theme::semibold_font())
                .color(if is_root_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([4, 8])
    .style(move |_theme, status| sidebar_item_style(is_root_selected, status))
    .on_press(Message::IdeSelectProjectRoot);

    // 3. Real Filesystem Tree (or Fallback if no path on disk)
    let mut file_tree_col = column![root_item].spacing(1).padding(padding::left(6).right(6).top(4));
    let filter_query = state.ide.sidebar_filter.trim();

    if !state.ide.file_tree.is_empty() {
        let mut nodes_added = 0usize;
        for node in &state.ide.file_tree {
            if node.matches_filter(filter_query) {
                file_tree_col = push_file_node(
                    file_tree_col,
                    node,
                    1,
                    filter_query,
                    state.ide.selected_path.as_ref(),
                    state.ide.show_project_settings,
                );
                nodes_added += 1;
            }
        }
        if nodes_added == 0 && !filter_query.is_empty() {
            file_tree_col = file_tree_col.push(
                container(
                    text(format!("No matches for \"{}\"", filter_query))
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                )
                .padding([12, 10]),
            );
        }
    } else {
        // Fallback demo items when opened without a real disk folder
        let q = filter_query.to_lowercase();
        let app_name = format!("{}App.swift", state.ide.project_name);
        if q.is_empty() || app_name.to_lowercase().contains(&q) {
            let is_app_selected = !is_root_selected && state.ide.selected_item == IdeItem::AppSwift;
            file_tree_col = file_tree_col.push(
                button(
                    row![
                        space().width(14),
                        svg(svg::Handle::from_memory(assets::ICON_SWIFT_BIRD_SVG)).width(15).height(15),
                        text(app_name).size(12).color(if is_app_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([4, 8])
                .style(move |_theme, status| sidebar_item_style(is_app_selected, status))
                .on_press(Message::IdeSelectItem(IdeItem::AppSwift)),
            );
        }
        if q.is_empty() || "contentview.swift".contains(&q) {
            let is_cv_selected = !is_root_selected && state.ide.selected_item == IdeItem::ContentViewSwift;
            file_tree_col = file_tree_col.push(
                button(
                    row![
                        space().width(14),
                        svg(svg::Handle::from_memory(assets::ICON_SWIFT_BIRD_SVG)).width(15).height(15),
                        text("ContentView.swift").size(12).color(if is_cv_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([4, 8])
                .style(move |_theme, status| sidebar_item_style(is_cv_selected, status))
                .on_press(Message::IdeSelectItem(IdeItem::ContentViewSwift)),
            );
        }
        if state.ide.has_item_swift && (q.is_empty() || "item.swift".contains(&q)) {
            let is_item_selected = !is_root_selected && state.ide.selected_item == IdeItem::ItemSwift;
            file_tree_col = file_tree_col.push(
                button(
                    row![
                        space().width(14),
                        svg(svg::Handle::from_memory(assets::ICON_SWIFT_BIRD_SVG)).width(15).height(15),
                        text("Item.swift").size(12).color(if is_item_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .width(Length::Fill)
                .padding([4, 8])
                .style(move |_theme, status| sidebar_item_style(is_item_selected, status))
                .on_press(Message::IdeSelectItem(IdeItem::ItemSwift)),
            );
        }
    }

    // 4. Bottom Filter Bar (+, Search Filter pill, Clear button)
    let refresh_btn = button(
        center(text("+").size(14).color(theme::TEXT_MUTED))
            .width(20)
            .height(22),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeRefreshTree);

    let filter_input = text_input("Filter", &state.ide.sidebar_filter)
        .size(11.5)
        .padding([3, 6])
        .style(|_theme, _status| text_input::Style {
            background: Background::Color(Color::TRANSPARENT),
            border: Border::default(),
            icon: theme::TEXT_MUTED,
            placeholder: Color::from_rgb(120.0 / 255.0, 125.0 / 255.0, 138.0 / 255.0),
            value: theme::TEXT_PRIMARY,
            selection: theme::ACCENT_BLUE,
        })
        .on_input(Message::IdeFilterChanged);

    let mut filter_pill_row = row![
        svg(svg::Handle::from_memory(assets::ICON_NAV_SEARCH_SVG))
            .width(11)
            .height(11)
            .style(|_theme, _status| svg::Style {
                color: Some(theme::TEXT_MUTED),
            }),
        filter_input,
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    if !state.ide.sidebar_filter.is_empty() {
        filter_pill_row = filter_pill_row.push(
            button(text("✕").size(10).color(theme::TEXT_MUTED))
                .padding([1, 4])
                .style(theme::action_row_style)
                .on_press(Message::IdeFilterChanged(String::new())),
        );
    }

    let filter_pill = container(filter_pill_row)
        .padding([1, 8])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
            border: Border {
                radius: 6.0.into(),
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            },
            ..container::Style::default()
        });

    let filter_bar = container(
        row![refresh_btn, filter_pill]
            .spacing(6)
            .align_y(Alignment::Center),
    )
    .padding([6, 8])
    .style(|_theme| container::Style {
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Border::default()
        },
        ..container::Style::default()
    });

    let sidebar_w = state.ide.sidebar_width;

    let sidebar_body: Element<'_, Message> = if state.ide.active_navigator_tab == 2 {
        view_find_replace_panel(state)
    } else {
        column![
            scrollable(file_tree_col).height(Length::Fill),
            filter_bar,
        ]
        .height(Length::Fill)
        .into()
    };

    container(
        column![
            nav_header,
            sidebar_body,
        ]
        .height(Length::Fill),
    )
    .width(sidebar_w)
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(SIDEBAR_TRANSLUCENT_BG)),
        border: Border {
            radius: border::bottom_left(theme::WINDOW_RADIUS),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..container::Style::default()
    })
    .into()
}

fn view_find_replace_panel(state: &State) -> Element<'_, Message> {
    let toggle_replace_btn = button(
        text(if state.ide.search_show_replace { "⌵" } else { "›" })
            .size(11)
            .color(theme::TEXT_MUTED),
    )
    .padding([3, 5])
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleShowReplace);

    let search_input = text_input("Search in workspace...", &state.ide.search_query)
        .size(11.5)
        .padding([4, 8])
        .style(theme::input_style)
        .on_input(Message::IdeSearchQueryChanged);

    let case_btn = button(
        text("Aa")
            .size(10.5)
            .font(theme::semibold_font())
            .color(if state.ide.search_case_sensitive {
                Color::WHITE
            } else {
                theme::TEXT_MUTED
            }),
    )
    .padding([3, 6])
    .style(move |_theme, status| {
        let bg = if state.ide.search_case_sensitive {
            Some(Background::Color(theme::ACCENT_BLUE))
        } else if matches!(status, button::Status::Hovered) {
            Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
        } else {
            None
        };
        button::Style {
            background: bg,
            border: border::rounded(4),
            ..button::Style::default()
        }
    })
    .on_press(Message::IdeToggleCaseSensitive);

    let mut header_col = column![
        row![toggle_replace_btn, search_input, case_btn]
            .spacing(4)
            .align_y(Alignment::Center),
    ]
    .spacing(6)
    .padding(padding::top(8).bottom(6).left(8).right(8));

    if state.ide.search_show_replace {
        let replace_input = text_input("Replace with...", &state.ide.replace_query)
            .size(11.5)
            .padding([4, 8])
            .style(theme::input_style)
            .on_input(Message::IdeReplaceQueryChanged);

        let replace_all_btn = button(
            text("All")
                .size(10.5)
                .font(theme::semibold_font())
                .color(Color::WHITE),
        )
        .padding([4, 8])
        .style(theme::primary_button_style)
        .on_press(Message::IdeReplaceAll);

        header_col = header_col.push(
            row![space().width(18), replace_input, replace_all_btn]
                .spacing(4)
                .align_y(Alignment::Center),
        );
    }

    let summary_text = if state.ide.search_query.trim().is_empty() {
        "Type to search across files".to_string()
    } else {
        format!("{} result(s)", state.ide.search_results.len())
    };

    let mut results_col = column![
        container(text(summary_text).size(10.5).color(theme::TEXT_MUTED))
            .padding(padding::left(10).right(10).bottom(4)),
    ]
    .spacing(2);

    for m in &state.ide.search_results {
        let item_btn = button(
            column![
                row![
                    text(&m.rel_path)
                        .size(11)
                        .font(theme::semibold_font())
                        .color(theme::ACCENT_BLUE),
                    space().width(Length::Fill),
                    text(format!(":{}", m.line_num))
                        .size(10)
                        .color(theme::TEXT_MUTED),
                ]
                .align_y(Alignment::Center),
                text(&m.line_preview)
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(theme::TEXT_PRIMARY),
            ]
            .spacing(2),
        )
        .width(Length::Fill)
        .padding([5, 8])
        .style(|_theme, status| sidebar_item_style(false, status))
        .on_press(Message::IdeSelectFile(m.path.clone()));

        results_col = results_col.push(item_btn);
    }

    column![
        header_col,
        scrollable(results_col).height(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

fn push_file_node<'a>(
    mut col: iced::widget::Column<'a, Message>,
    node: &'a FileNode,
    depth: usize,
    filter_query: &str,
    selected_path: Option<&PathBuf>,
    showing_settings: bool,
) -> iced::widget::Column<'a, Message> {
    let is_selected = !showing_settings && selected_path == Some(&node.path);
    let indent = (depth as f32) * 13.0;
    let expanded = node.is_expanded || !filter_query.is_empty();

    let icon_bytes = if node.is_xcodeproj {
        assets::TEMPLATE_APP_SVG
    } else if node.is_xcassets {
        assets::ICON_XCASSETS_SVG
    } else if node.is_dir {
        assets::ICON_FOLDER_BLUE_SVG
    } else if node.name.ends_with(".swift") {
        if is_selected {
            assets::ICON_SWIFT_BIRD_WHITE_SVG
        } else {
            assets::ICON_SWIFT_BIRD_SVG
        }
    } else if node.name.ends_with(".md") || node.name.eq_ignore_ascii_case("README") || node.name.eq_ignore_ascii_case("LICENSE") {
        assets::ICON_MARKDOWN_SVG
    } else {
        assets::ICON_GENERIC_DOC_SVG
    };

    let mut row_content = row![space().width(indent)].spacing(5).align_y(Alignment::Center).width(Length::Fill);

    if node.is_dir && !node.is_xcassets {
        let chevron = if expanded { "⌵" } else { "›" };
        row_content = row_content.push(
            text(chevron)
                .size(10.5)
                .color(if is_selected { Color::WHITE } else { theme::TEXT_MUTED }),
        );
    } else {
        row_content = row_content.push(space().width(10));
    }

    row_content = row_content
        .push(svg(svg::Handle::from_memory(icon_bytes)).width(15).height(15))
        .push(
            text(&node.name)
                .size(12)
                .color(if is_selected {
                    Color::WHITE
                } else {
                    theme::TEXT_PRIMARY
                }),
        );

    let msg = if node.is_xcodeproj {
        Message::IdeSelectProjectRoot
    } else if node.is_dir && !node.is_xcassets {
        Message::IdeToggleFolder(node.path.clone())
    } else {
        Message::IdeSelectFile(node.path.clone())
    };

    let item_btn = button(row_content)
        .width(Length::Fill)
        .padding([3, 6])
        .style(move |_theme, status| sidebar_item_style(is_selected, status))
        .on_press(msg);

    col = col.push(item_btn);

    if node.is_dir && !node.is_xcassets && expanded {
        for child in &node.children {
            if child.matches_filter(filter_query) {
                col = push_file_node(col, child, depth + 1, filter_query, selected_path, showing_settings);
            }
        }
    }

    col
}

fn sidebar_item_style(is_selected: bool, status: button::Status) -> button::Style {
    let bg = if is_selected {
        Some(Background::Color(XCODE_BLUE_SELECT))
    } else {
        match status {
            button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.07))),
            button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.12))),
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
    if state.ide.show_project_settings {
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
        destination_row(assets::ICON_IPHONE_BLUE_SVG, "iPhone", "iOS"),
        destination_row(assets::ICON_IPHONE_BLUE_SVG, "iPad", "iOS"),
        destination_row(assets::ICON_MAC_SVG, "Mac (Designed for iPad)", "iOS"),
        destination_row(assets::ICON_VISION_SVG, "Apple Vision (Designed for iPad)", "iOS"),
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
            border: Border {
                radius: border::bottom_right(theme::WINDOW_RADIUS),
                width: 0.0,
                color: Color::TRANSPARENT,
            },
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

fn destination_row<'a>(icon: &'static [u8], name: &'static str, sdk: &'static str) -> Element<'a, Message> {
    row![
        row![
            svg(svg::Handle::from_memory(icon)).width(14).height(14),
            text(name).size(12).color(theme::TEXT_PRIMARY),
        ]
        .spacing(7)
        .align_y(Alignment::Center)
        .width(210),
        text(sdk).size(12).color(theme::TEXT_MUTED).width(100),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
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
    let current_file_name = &state.ide.current_file_name;

    let language_badge = match state.ide.current_extension.as_str() {
        "swift" => "Swift",
        "rs" => "Rust",
        "json" => "JSON",
        "md" | "markdown" => "Markdown",
        "toml" => "TOML",
        "py" => "Python",
        "js" => "JavaScript",
        "ts" => "TypeScript",
        "html" => "HTML",
        "css" => "CSS",
        "xml" | "plist" => "XML",
        "yaml" | "yml" => "YAML",
        "sh" => "Shell",
        "c" | "h" => "C",
        "cpp" | "hpp" => "C++",
        _ => "Plain Text",
    };

    let cursor = state.ide.editor_content.cursor();
    let current_line_idx = cursor.position.line;
    let current_col_idx = cursor.position.column;
    let total_lines = state.ide.editor_content.line_count().max(1);

    // Open File Tabs Bar (Xcode 15/16 style)
    let mut tabs_row = row![].spacing(2).align_y(Alignment::Center);
    for tab_path in &state.ide.open_tabs {
        let fname = tab_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "File".into());
        let is_active = state.ide.selected_path.as_ref() == Some(tab_path);
        let icon = if fname.ends_with(".swift") {
            assets::ICON_SWIFT_BIRD_SVG
        } else if fname.ends_with(".md") {
            assets::ICON_MARKDOWN_SVG
        } else {
            assets::ICON_GENERIC_DOC_SVG
        };

        let select_msg = Message::IdeSelectFile(tab_path.clone());
        let close_msg = Message::IdeCloseTab(tab_path.clone());

        let tab_pill = container(
            row![
                button(
                    row![
                        svg(svg::Handle::from_memory(icon)).width(13).height(13),
                        text(fname)
                            .size(11.5)
                            .font(if is_active { theme::semibold_font() } else { theme::system_ui_font() })
                            .color(if is_active { theme::TEXT_PRIMARY } else { theme::TEXT_MUTED }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([4, 8])
                .style(|_theme, _status| button::Style {
                    background: None,
                    ..button::Style::default()
                })
                .on_press(select_msg),
                button(text("×").size(12).color(theme::TEXT_MUTED))
                    .padding([2, 5])
                    .style(theme::action_row_style)
                    .on_press(close_msg),
            ]
            .align_y(Alignment::Center),
        )
        .style(move |_theme| container::Style {
            background: Some(Background::Color(if is_active {
                Color::from_rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                Color::TRANSPARENT
            })),
            border: Border {
                radius: 4.0.into(),
                width: 1.0,
                color: if is_active {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.08)
                } else {
                    Color::TRANSPARENT
                },
            },
            ..container::Style::default()
        });

        tabs_row = tabs_row.push(tab_pill);
    }

    let tabs_bar = if state.ide.open_tabs.is_empty() {
        None
    } else {
        Some(
            container(tabs_row)
                .width(Length::Fill)
                .padding(padding::left(10).right(10).top(4).bottom(4))
                .style(|_theme| container::Style {
                    background: Some(Background::Color(Color::from_rgb(28.0 / 255.0, 29.0 / 255.0, 32.0 / 255.0))),
                    border: Border {
                        width: 1.0,
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
        )
    };

    // Breadcrumbs bar: Project > File > Save (if dirty) > Language Badge
    let mut breadcrumb_row = row![
        svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG)).width(13).height(13),
        text(format!("{} › {}", state.ide.project_name, current_file_name))
            .size(11.5)
            .color(theme::TEXT_MUTED),
        space().width(Length::Fill),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if state.ide.has_unsaved_changes {
        breadcrumb_row = breadcrumb_row.push(
            button(
                text("Save")
                    .size(10.5)
                    .font(theme::semibold_font())
                    .color(Color::WHITE),
            )
            .padding([2, 8])
            .style(theme::primary_button_style)
            .on_press(Message::IdeSaveCurrentFile),
        );
    }

    breadcrumb_row = breadcrumb_row
        .push(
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
        )
        .push(
            button(
                center(
                    svg(svg::Handle::from_memory(assets::ICON_CANVAS_TOGGLE_SVG))
                        .width(15)
                        .height(13)
                        .style(move |_theme, _status| svg::Style {
                            color: Some(if state.ide.canvas_visible {
                                theme::ACCENT_BLUE
                            } else {
                                theme::TEXT_MUTED
                            }),
                        }),
                )
                .width(24)
                .height(20),
            )
            .padding(0)
            .style(theme::action_row_style)
            .on_press(Message::IdeToggleCanvas),
        );

    let breadcrumb_bar = breadcrumb_row.padding(padding::left(14).right(14).top(6).bottom(6));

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
        .height(Length::Fill)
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

    // Native text_editor with dedicated Xcode Dark Swift Highlighter
    let editor_widget = text_editor(&state.ide.editor_content)
        .font(Font::MONOSPACE)
        .size(13)
        .padding(12)
        .height(Length::Fill)
        .highlight_with::<highlighter::NcodeHighlighter>(
            highlighter::Settings {
                extension: state.ide.current_extension.clone(),
            },
            highlighter::to_format,
        )
        .style(theme::ide_editor_style)
        .on_action(Message::IdeEditorAction);

    let editor_area = mouse_area(
        row![gutter_container, editor_widget]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_right_press(Message::IdeOpenContextMenu);

    let mut editor_col_inner = column![].height(Length::Fill);
    if let Some(tbar) = tabs_bar {
        editor_col_inner = editor_col_inner.push(tbar);
    }
    editor_col_inner = editor_col_inner.push(breadcrumb_bar).push(editor_area);

    if state.ide.canvas_visible {
        let editor_portion = ((state.ide.editor_ratio * 100.0).round() as u16).clamp(25, 82);
        let canvas_portion = 100u16.saturating_sub(editor_portion).max(18);

        let editor_column = container(editor_col_inner)
            .width(Length::FillPortion(editor_portion))
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(EDITOR_BG)),
                ..container::Style::default()
            });

        let canvas_preview = view_canvas_simulator(
            state,
            current_line_idx + 1,
            current_col_idx + 1,
            canvas_portion,
        );

        row![
            editor_column,
            vertical_splitter(SplitterKind::EditorCanvas),
            canvas_preview,
        ]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
    } else {
        container(editor_col_inner)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(EDITOR_BG)),
                border: Border {
                    radius: border::bottom_right(theme::WINDOW_RADIUS),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                ..container::Style::default()
            })
            .into()
    }
}

fn view_canvas_simulator(
    state: &State,
    line: usize,
    col: usize,
    portion: u16,
) -> Element<'_, Message> {
    let preview_title = state
        .ide
        .current_file_name
        .strip_suffix(".swift")
        .unwrap_or(&state.ide.current_file_name);

    let canvas_top_bar = row![
        svg(svg::Handle::from_memory(assets::ICON_PIN_SVG))
            .width(12)
            .height(12)
            .style(|_theme, _status| svg::Style {
                color: Some(theme::TEXT_MUTED),
            }),
        text(preview_title)
            .size(11.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        space().width(Length::Fill),
        text("iPhone 15 Pro").size(11).color(theme::TEXT_MUTED),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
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
        row![
            svg(svg::Handle::from_memory(assets::ICON_PLAY_SVG))
                .width(10)
                .height(10)
                .style(|_theme, _status| svg::Style {
                    color: Some(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)),
                }),
            text("Live")
                .size(11)
                .color(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
        space().width(Length::Fill),
        text(format!("Line: {} Col: {}", line, col)).size(10.5).color(theme::TEXT_MUTED),
    ]
    .align_y(Alignment::Center)
    .padding(padding::left(12).right(12).top(4).bottom(6));

    container(
        column![
            canvas_top_bar,
            center(phone_chassis).height(Length::Fill),
            bottom_controls,
        ]
        .height(Length::Fill),
    )
    .width(Length::FillPortion(portion))
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(CANVAS_BG)),
        border: Border {
            radius: border::bottom_right(theme::WINDOW_RADIUS),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..container::Style::default()
    })
    .into()
}

fn view_context_menu_overlay(state: &State, pos: iced::Point) -> Element<'_, Message> {
    let menu_w = 215.0;
    let menu_h = 225.0;
    let max_x = (state.ide.window_size.width - menu_w - 12.0).max(10.0);
    let max_y = (state.ide.window_size.height - menu_h - 12.0).max(40.0);
    let left = pos.x.clamp(10.0, max_x);
    let top = pos.y.clamp(38.0, max_y);

    let has_selection = state.ide.editor_content.selection().is_some();

    let menu_card = container(
        column![
            context_menu_item("Cut", "Ctrl+X", has_selection, ContextAction::Cut),
            context_menu_item("Copy", "Ctrl+C", has_selection, ContextAction::Copy),
            context_menu_item("Paste", "Ctrl+V", true, ContextAction::Paste),
            context_menu_item("Select All", "Ctrl+A", true, ContextAction::SelectAll),
            context_menu_divider(),
            context_menu_item("Duplicate Line", "Ctrl+D", true, ContextAction::DuplicateLine),
            context_menu_item("Toggle Comment", "Ctrl+/", true, ContextAction::ToggleComment),
            context_menu_divider(),
            context_menu_item("Save File", "Ctrl+S", true, ContextAction::SaveFile),
        ]
        .spacing(2)
        .padding(5),
    )
    .width(menu_w)
    .style(|_theme| container::Style {
        // Acrylic frosted-glass dark translucency with crisp specular border
        background: Some(Background::Color(Color::from_rgba(30.0 / 255.0, 34.0 / 255.0, 46.0 / 255.0, 0.84))),
        border: Border {
            radius: 10.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.16),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.55),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 22.0,
        },
        ..container::Style::default()
    });

    let positioned = container(
        column![
            space().height(top),
            row![space().width(left), menu_card],
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill);

    mouse_area(positioned)
        .on_press(Message::IdeDismissContextMenu)
        .on_right_press(Message::IdeDismissContextMenu)
        .into()
}

fn context_menu_item<'a>(
    label: &'static str,
    shortcut: &'static str,
    enabled: bool,
    action: ContextAction,
) -> Element<'a, Message> {
    let text_color = if enabled {
        theme::TEXT_PRIMARY
    } else {
        Color::from_rgba(1.0, 1.0, 1.0, 0.30)
    };

    let btn = button(
        row![
            text(label).size(12).color(text_color),
            space().width(Length::Fill),
            text(shortcut).size(10.5).color(theme::TEXT_MUTED),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([5, 10])
    .style(move |_theme, status| {
        let bg = if enabled && matches!(status, button::Status::Hovered) {
            Some(Background::Color(XCODE_BLUE_SELECT))
        } else {
            None
        };
        button::Style {
            background: bg,
            text_color,
            border: border::rounded(6),
            ..button::Style::default()
        }
    });

    if enabled {
        btn.on_press(Message::IdeContextAction(action)).into()
    } else {
        btn.into()
    }
}

fn context_menu_divider<'a>() -> Element<'a, Message> {
    container(space().width(Length::Fill).height(1))
        .padding([2, 6])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.10))),
            ..container::Style::default()
        })
        .into()
}
