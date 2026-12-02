//! Xcode-like IDE workspace:
//! - Top toolbar with Run/Stop, Scheme/Device selector, Status pill, and standard top-right `⚙️ − 🗗 ×` window controls.
//! - Left Navigator sidebar (Project root and files).
//! - Center:
//!     * If project root is clicked -> Project Settings (General tab, Supported Destinations, Minimum Deployments, Identity, etc.)
//!     * If code file (ContentView.swift, etc.) is clicked -> Professional Code Editor with gutter, line numbers, active cursor indicator, syntax highlighting + Live iPhone 15 Pro simulator preview.

use crate::app::{
    ContextAction, FileNode, IdeItem, IdeTab, Message, ProjectScope, ProjectTab, SplitterKind,
    State,
};
use crate::assets;
use crate::services::{highlighter, terminal};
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
const SETTINGS_BG: Color = Color::from_rgb(28.0 / 255.0, 28.0 / 255.0, 30.0 / 255.0);
pub(super) const XCODE_BLUE_SELECT: Color = Color::from_rgb(10.0 / 255.0, 108.0 / 255.0, 232.0 / 255.0);

pub fn view(state: &State) -> Element<'_, Message> {
    let top_toolbar = view_top_toolbar(state);

    let mut workspace_row = row![].height(Length::Fill).width(Length::Fill);
    if state.ide.sidebar_visible {
        workspace_row = workspace_row
            .push(view_navigator_sidebar(state))
            .push(vertical_splitter(SplitterKind::Sidebar));
    }
    workspace_row = workspace_row.push(view_center_content(state));

    let mut content_col = column![];
    if state.ide.menu_bar_expanded {
        content_col = content_col.push(crate::views::ide::menu_bar::view_menu_strip(state));
    }
    let content = content_col
        .push(top_toolbar)
        .push(workspace_row)
        .height(Length::Fill);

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

    let mut root_stack = stack![base];
    if state.ide.menu_bar_expanded && state.ide.open_menu.is_some() {
        root_stack = root_stack.push(crate::views::ide::menu_bar::view_menu_dropdown(state));
    }
    if state.ide.device_picker_open {
        root_stack = root_stack.push(view_device_picker_overlay(state));
    }
    if let Some(menu_pos) = state.ide.context_menu {
        root_stack = root_stack.push(view_context_menu_overlay(state, menu_pos));
    }
    if state.ide.open_quickly_open {
        root_stack = root_stack.push(view_open_quickly_overlay(state));
    }
    if state.ide.pending_close_tab.is_some() || state.ide.pending_close_window {
        root_stack = root_stack.push(view_unsaved_confirm_modal(state));
    }
    if matches!(
        state.swift_status.as_ref(),
        Some(crate::services::swift_env::SwiftStatus::Missing)
    ) && !state.swift_modal_dismissed
    {
        root_stack = root_stack.push(view_swift_missing_modal());
    }
    root_stack.into()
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

/// 4-bar hamburger menu toggle (IntelliJ IDEA / Android Studio New UI style).
pub(super) fn hamburger_menu_btn(expanded: bool) -> Element<'static, Message> {
    button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_HAMBURGER_4_SVG))
                .width(14)
                .height(14)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if expanded {
                        Color::WHITE
                    } else {
                        theme::TEXT_PRIMARY
                    }),
                }),
        )
        .width(28)
        .height(24),
    )
    .padding(0)
    .style(move |_theme, status| {
        let bg = if expanded {
            Some(Background::Color(Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.24)))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
                button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.14))),
                _ => None,
            }
        };
        let border_color = if expanded {
            Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.45)
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: bg,
            text_color: theme::TEXT_PRIMARY,
            border: Border {
                radius: 6.0.into(),
                width: if expanded { 1.0 } else { 0.0 },
                color: border_color,
            },
            ..button::Style::default()
        }
    })
    .on_press(Message::IdeToggleMenuBar)
    .into()
}

fn view_top_toolbar(state: &State) -> Element<'_, Message> {
    let menu_expanded = state.ide.menu_bar_expanded;

    // ── Left group: [Hamburger] [Sidebar] [Back] ───────────────────────────
    let sidebar_toggle_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_SIDEBAR_TOGGLE_SVG))
                .width(15)
                .height(13)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if state.ide.sidebar_visible {
                        theme::TEXT_PRIMARY
                    } else {
                        theme::TEXT_MUTED
                    }),
                }),
        )
        .width(26)
        .height(24),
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
        .width(22)
        .height(24),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeBackToWelcome);

    let mut left_controls = row![].spacing(3).align_y(Alignment::Center);
    if !menu_expanded {
        left_controls = left_controls.push(hamburger_menu_btn(false));
    }
    left_controls = left_controls.push(sidebar_toggle_btn).push(back_btn);

    let divider = || {
        container(space().width(1).height(18)).style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08))),
            ..container::Style::default()
        })
    };

    // ── Project & Git Branch selector pill (JetBrains New UI + Xcode Scheme) ─
    let kind_label: &str = state
        .ide
        .project_kind
        .as_ref()
        .map(|d| d.primary.label())
        .unwrap_or("Local folder");

    let mut project_pill_row = row![
        svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG))
            .width(15)
            .height(15)
            .style(|_theme, _status| svg::Style { color: None }),
        text(&state.ide.project_name)
            .size(12)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if let Some(ref branch) = state.ide.git_branch {
        project_pill_row = project_pill_row
            .push(text("·").size(11).color(theme::TEXT_MUTED))
            .push(
                svg(svg::Handle::from_memory(assets::ICON_BRANCH_SVG))
                    .width(11)
                    .height(11)
                    .style(|_theme, _status| svg::Style {
                        color: Some(theme::TEXT_MUTED),
                    }),
            )
            .push(text(branch.as_str()).size(11).color(theme::TEXT_MUTED));
    } else {
        project_pill_row = project_pill_row
            .push(text("·").size(11).color(theme::TEXT_MUTED))
            .push(text(kind_label).size(11).color(theme::TEXT_MUTED));
    }

    project_pill_row = project_pill_row.push(text("▾").size(9.5).color(theme::TEXT_MUTED));

    let scheme_block = button(project_pill_row)
        .padding([4, 10])
        .style(|_theme, status| {
            let bg = match status {
                button::Status::Hovered => Color::from_rgba(1.0, 1.0, 1.0, 0.09),
                button::Status::Pressed => Color::from_rgba(1.0, 1.0, 1.0, 0.13),
                _ => Color::from_rgba(1.0, 1.0, 1.0, 0.045),
            };
            button::Style {
                background: Some(Background::Color(bg)),
                border: Border {
                    radius: 7.0.into(),
                    width: 1.0,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
                },
                ..button::Style::default()
            }
        })
        .on_press(Message::IdeSelectProjectRoot);

    // ── Target / Run Configuration Pill + Run / Stop (Android Studio / IntelliJ New UI) ─
    let is_swift = state
        .ide
        .project_kind
        .as_ref()
        .map(|d| d.primary.is_swift())
        .unwrap_or(false)
        || state.ide.current_extension == "swift";

    let selected_profile = crate::services::devices::PROFILES
        .get(state.ide.selected_device_idx)
        .unwrap_or_else(crate::services::devices::default_profile);

    let detected_cmd = if is_swift || state.ide.project_kind.is_none() {
        None
    } else {
        let root = state
            .ide
            .project_path
            .as_deref()
            .unwrap_or_else(|| std::path::Path::new("."));
        let kind_ref = state.ide.project_kind.as_ref().map(|d| &d.primary);
        let cmd = crate::services::terminal::detect_run_command(
            root,
            state.ide.selected_path.as_ref(),
            kind_ref,
        );
        if cmd.starts_with("Write-Output") {
            None
        } else {
            Some(cmd)
        }
    };

    let show_device_target = detected_cmd.is_none();
    let target_label: String = match detected_cmd {
        Some(cmd) => {
            if cmd.chars().count() > 26 {
                let short: String = cmd.chars().take(25).collect();
                format!("{short}…")
            } else {
                cmd
            }
        }
        None => selected_profile.name.into(),
    };

    let target_icon = if show_device_target {
        svg(svg::Handle::from_memory(assets::ICON_IPHONE_BLUE_SVG))
            .width(10)
            .height(14)
    } else {
        svg(svg::Handle::from_memory(assets::ICON_MAT_SHELL_SVG))
            .width(13)
            .height(13)
    };

    let target_press_msg = if show_device_target {
        Message::IdeToggleDevicePicker
    } else {
        Message::IdeRunProject
    };

    let target_btn = button(
        row![
            target_icon,
            text(target_label)
                .size(11.5)
                .color(theme::TEXT_PRIMARY),
            text("▾").size(9.5).color(theme::TEXT_MUTED),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([4, 10])
    .style(|_theme, status| {
        let bg = match status {
            button::Status::Hovered => Color::from_rgba(1.0, 1.0, 1.0, 0.09),
            button::Status::Pressed => Color::from_rgba(1.0, 1.0, 1.0, 0.13),
            _ => Color::from_rgba(1.0, 1.0, 1.0, 0.045),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                radius: 7.0.into(),
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            },
            ..button::Style::default()
        }
    })
    .on_press(target_press_msg);

    let is_running = state.ide.is_running;
    let run_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_PLAY_SVG))
                .width(12)
                .height(12)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if is_running {
                        theme::SUCCESS_GREEN
                    } else {
                        Color::from_rgb(92.0 / 255.0, 214.0 / 255.0, 122.0 / 255.0)
                    }),
                }),
        )
        .width(26)
        .height(24),
    )
    .padding(0)
    .style(move |_theme, status| {
        let bg = if is_running {
            Some(Background::Color(Color::from_rgba(48.0 / 255.0, 209.0 / 255.0, 88.0 / 255.0, 0.16)))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.09))),
                button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.14))),
                _ => None,
            }
        };
        button::Style {
            background: bg,
            border: border::rounded(6),
            ..button::Style::default()
        }
    })
    .on_press(Message::IdeRunProject);

    let stop_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_STOP_SVG))
                .width(10)
                .height(10)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if is_running {
                        theme::ERROR_RED
                    } else {
                        Color::from_rgb(122.0 / 255.0, 126.0 / 255.0, 134.0 / 255.0)
                    }),
                }),
        )
        .width(24)
        .height(24),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeStopProject);

    let run_cluster = row![target_btn, run_btn, stop_btn]
        .spacing(4)
        .align_y(Alignment::Center);

    // ── Central activity pill (Xcode-inspired, compact) ────────────────────
    let show_status_pill = state.ide.window_size.width >= 900.0;

    let status_text: String = {
        use crate::services::swift_env::SwiftStatus;
        if matches!(state.swift_status.as_ref(), Some(SwiftStatus::Missing)) {
            "Swift not found".into()
        } else if state.ide.is_running {
            format!("Running {}", state.ide.project_name)
        } else {
            match state.ide.build_status.as_str() {
                "Succeeded" => "Build Succeeded".into(),
                s if s.starts_with("Exited") => "Build Failed".into(),
                s => s.to_string(),
            }
        }
    };

    let status_color = {
        use crate::services::swift_env::SwiftStatus;
        if matches!(state.swift_status.as_ref(), Some(SwiftStatus::Missing)) {
            Color::from_rgb(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0)
        } else if state.ide.build_status.starts_with("Exited") {
            theme::ERROR_RED
        } else if state.ide.build_status == "Succeeded" || state.ide.is_running {
            theme::SUCCESS_GREEN
        } else {
            theme::TEXT_MUTED
        }
    };

    let status_dot = container(space().width(6).height(6)).style(move |_theme| container::Style {
        background: Some(Background::Color(status_color)),
        border: border::rounded(3),
        ..container::Style::default()
    });

    let status_pill = container(
        row![
            status_dot,
            text(status_text).size(11).color(theme::TEXT_PRIMARY),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([4, 11])
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.045))),
        border: Border {
            radius: 12.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.07),
        },
        ..container::Style::default()
    });

    // ── Right utility cluster (Search/Open Quickly, Terminal, Inspector) ───
    let open_quickly_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_NAV_SEARCH_SVG))
                .width(13)
                .height(13)
                .style(|_theme, _status| svg::Style {
                    color: Some(theme::TEXT_MUTED),
                }),
        )
        .width(26)
        .height(24),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleOpenQuickly);

    let terminal_btn = button(
        center(
            svg(svg::Handle::from_memory(assets::ICON_MAT_SHELL_SVG))
                .width(14)
                .height(14)
                .style(move |_theme, _status| svg::Style {
                    color: Some(if state.ide.terminal_visible {
                        theme::ACCENT_BLUE
                    } else {
                        theme::TEXT_MUTED
                    }),
                }),
        )
        .width(26)
        .height(24),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleTerminal);

    let preview_btn = button(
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
        .width(26)
        .height(24),
    )
    .padding(0)
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleCanvas);

    // ── Right window controls ──────────────────────────────────────────────
    let mut right_window_controls = row![settings_icon_btn(Message::IdeSelectProjectRoot)]
        .spacing(2)
        .align_y(Alignment::Center);

    if !menu_expanded {
        right_window_controls = right_window_controls
            .push(native_caption_btn(CaptionAction::Minimize, Message::MinimizeWindow))
            .push(native_caption_btn(
                CaptionAction::MaximizeRestore,
                Message::MaximizeWindow,
            ))
            .push(native_close_btn(Message::CloseWindow));
    }

    // ── Assemble unified IntelliJ/Android Studio-style top bar ─────────────
    let mut toolbar_row = row![
        left_controls,
        divider(),
        scheme_block,
        run_cluster,
        mouse_area(space().width(Length::Fill).height(26))
            .on_press(Message::DragWindow),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if show_status_pill {
        toolbar_row = toolbar_row
            .push(status_pill)
            .push(mouse_area(space().width(Length::Fill).height(26))
                .on_press(Message::DragWindow));
    }

    toolbar_row = toolbar_row
        .push(open_quickly_btn)
        .push(terminal_btn)
        .push(preview_btn)
        .push(divider());

    container(
        row![toolbar_row.width(Length::Fill), right_window_controls]
            .spacing(6)
            .align_y(Alignment::Center)
            .padding(padding::left(10).right(10).top(6).bottom(6)),
    )
    .width(Length::Fill)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(TOP_BAR_BG)),
        border: Border {
            radius: if menu_expanded {
                0.0.into()
            } else {
                border::top(theme::WINDOW_RADIUS)
            },
            width: 1.0,
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
        },
        ..container::Style::default()
    })
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CaptionAction {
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

pub(super) fn native_caption_btn<'a>(action: CaptionAction, on_press: Message) -> Element<'a, Message> {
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

pub(super) fn native_close_btn<'a>(on_press: Message) -> Element<'a, Message> {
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
    // 1. Xcode Top Navigator Tab Bar (Project, Source Control, Bookmarks, Search, Issue, Test, Reports)
    let nav_icons: [(&[u8], usize); 7] = [
        (assets::ICON_NAV_FOLDER_SVG, 0),
        (assets::ICON_BRANCH_SVG, 1),
        (assets::ICON_NAV_BOOKMARK_SVG, 2),
        (assets::ICON_NAV_SEARCH_SVG, 3),
        (assets::ICON_NAV_ISSUE_SVG, 4),
        (assets::ICON_NAV_TEST_SVG, 5),
        (assets::ICON_NAV_REPORT_SVG, 6),
    ];

    let mut nav_tab_row = row![].spacing(1).align_y(Alignment::Center);
    for (icon_bytes, idx) in nav_icons {
        let is_active = state.ide.active_navigator_tab == idx;
        let btn = button(
            center(
                svg(svg::Handle::from_memory(icon_bytes))
                    .width(12.5)
                    .height(12.5)
                    .style(move |_theme, _status| svg::Style {
                        color: Some(if is_active {
                            theme::ACCENT_BLUE
                        } else {
                            theme::TEXT_MUTED
                        }),
                    }),
            )
            .width(28)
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
            text("⌵").size(10).color(theme::icon_color(is_root_selected, theme::TEXT_MUTED)),
            svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG))
                .width(15)
                .height(15)
                .style(move |_theme, _status| svg::Style {
                    color: if is_root_selected { Some(Color::WHITE) } else { None },
                }),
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
                    &state.ide.git_status_map,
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
                        svg(svg::Handle::from_memory(if is_app_selected { assets::ICON_SWIFT_BIRD_WHITE_SVG } else { assets::ICON_SWIFT_BIRD_SVG })).width(15).height(15),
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
                        svg(svg::Handle::from_memory(if is_cv_selected { assets::ICON_SWIFT_BIRD_WHITE_SVG } else { assets::ICON_SWIFT_BIRD_SVG })).width(15).height(15),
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
                        svg(svg::Handle::from_memory(if is_item_selected { assets::ICON_SWIFT_BIRD_WHITE_SVG } else { assets::ICON_SWIFT_BIRD_SVG })).width(15).height(15),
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

    let sidebar_body: Element<'_, Message> = match state.ide.active_navigator_tab {
        1 => view_git_source_control_panel(state),
        2 => view_bookmarks_panel(state),
        3 => view_find_replace_panel(state),
        4 => view_issues_panel(state),
        6 => view_reports_commit_panel(state),
        _ => column![
            scrollable(file_tree_col).height(Length::Fill),
            filter_bar,
        ]
        .height(Length::Fill)
        .into(),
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

fn view_git_source_control_panel(state: &State) -> Element<'_, Message> {
    if state.ide.git_branch.is_none() {
        // 1.3: Xcode-style "No Repository" empty state
        let icon = svg(svg::Handle::from_memory(assets::ICON_BRANCH_SVG))
            .width(32)
            .height(32)
            .style(|_theme, _status| svg::Style {
                color: Some(theme::TEXT_MUTED),
            });

        let init_btn = button(
            text("Create Git Repository…")
                .size(11.5)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
        )
        .padding([4, 12])
        .height(22)
        .style(theme::secondary_button_style)
        .on_press(Message::IdeGitInit);

        return container(
            center(
                column![
                    icon,
                    text("No Repository")
                        .size(13)
                        .font(theme::semibold_font())
                        .color(theme::TEXT_PRIMARY),
                    text("This workspace does not currently have a Git repository.")
                        .size(11.5)
                        .color(theme::TEXT_MUTED)
                        .align_x(iced::alignment::Horizontal::Center)
                        .width(220),
                    init_btn,
                ]
                .spacing(10)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .height(Length::Fill)
        .into();
    }

    let branch_label = state
        .ide
        .git_branch
        .as_deref()
        .unwrap_or("main");

    let sc_tabs = container(
        row![
            tab_button("Changes", state.ide.source_control_tab == 0, Message::IdeSourceControlTab(0)),
            tab_button("Repositories", state.ide.source_control_tab == 1, Message::IdeSourceControlTab(1)),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([6, 8]);

    if state.ide.source_control_tab == 1 {
        let repo_path = state
            .ide
            .project_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Local".into());
        return column![
            sc_tabs,
            container(
                column![
                    row![
                        svg(svg::Handle::from_memory(assets::ICON_BRANCH_SVG))
                            .width(13)
                            .height(13)
                            .style(|_theme, _status| svg::Style { color: Some(theme::ACCENT_BLUE) }),
                        text(&state.ide.project_name)
                            .size(12)
                            .font(theme::semibold_font())
                            .color(theme::TEXT_PRIMARY),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    text(format!("Branch: {branch_label}")).size(11.5).color(theme::TEXT_MUTED),
                    text(repo_path).size(10.5).color(theme::TEXT_MUTED),
                ]
                .spacing(6)
                .padding([12, 12]),
            ),
        ]
        .height(Length::Fill)
        .into();
    }

    let header = container(
        row![
            svg(svg::Handle::from_memory(assets::ICON_BRANCH_SVG))
                .width(13)
                .height(13)
                .style(|_theme, _status| svg::Style {
                    color: Some(theme::ACCENT_BLUE),
                }),
            text(branch_label)
                .size(12)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            space().width(Length::Fill),
            button(text("↻").size(12).color(theme::TEXT_MUTED))
                .padding([2, 6])
                .style(theme::action_row_style)
                .on_press(Message::IdeRefreshTree),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 10]);

    let commit_input = text_input("Commit message...", &state.ide.git_commit_msg)
        .size(11.5)
        .padding([5, 8])
        .style(theme::input_style)
        .on_input(Message::IdeGitCommitMsgChanged)
        .on_submit(Message::IdeGitStageAndCommit);

    let commit_btn = button(
        text("Commit")
            .size(11.5)
            .font(theme::semibold_font())
            .color(Color::WHITE),
    )
    .padding([5, 10])
    .style(theme::primary_button_style)
    .on_press(Message::IdeGitStageAndCommit);

    let push_btn = button(
        text("Push")
            .size(11.5)
            .color(theme::TEXT_PRIMARY),
    )
    .padding([5, 10])
    .style(theme::secondary_button_style)
    .on_press(Message::IdeGitPush);

    let actions = column![
        commit_input,
        row![commit_btn, push_btn].spacing(6),
    ]
    .spacing(6)
    .padding(padding::left(10).right(10).bottom(8));

    let mut changes_col = column![].spacing(2).padding(padding::left(6).right(6));
    if state.ide.git_status_map.is_empty() {
        return column![
            sc_tabs,
            center(text("No Changes").size(14).color(theme::TEXT_MUTED))
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .height(Length::Fill)
        .into();
    } else {
        let mut sorted: Vec<(&PathBuf, &char)> = state.ide.git_status_map.iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(b.0));
        for (path, ch) in sorted {
            let fname = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.display().to_string());
            let badge_color = match ch {
                'M' => Color::from_rgb(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0),
                'U' | 'A' => Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 110.0 / 255.0),
                _ => theme::ERROR_RED,
            };
            let btn = button(
                row![
                    svg(svg::Handle::from_memory(icon_for_file(&fname, false, false, false, false)))
                        .width(14)
                        .height(14),
                    text(fname).size(11.5).color(theme::TEXT_PRIMARY),
                    space().width(Length::Fill),
                    text(ch.to_string())
                        .size(11)
                        .font(theme::semibold_font())
                        .color(badge_color),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([4, 8])
            .style(|_theme, status| sidebar_item_style(false, status))
            .on_press(Message::IdeSelectFile(path.clone()));
            changes_col = changes_col.push(btn);
        }
    }

    column![
        sc_tabs,
        header,
        actions,
        scrollable(changes_col).height(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

fn view_bookmarks_panel(state: &State) -> Element<'_, Message> {
    let add_bar = container(
        row![
            text("BOOKMARKS")
                .size(10.5)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED),
            space().width(Length::Fill),
            button(text("+ Add").size(11).color(theme::ACCENT_BLUE))
                .padding([2, 8])
                .style(theme::action_row_style)
                .on_press(Message::IdeToggleBookmark),
        ]
        .align_y(Alignment::Center),
    )
    .padding([8, 10]);

    if state.ide.bookmarks.is_empty() {
        return column![
            add_bar,
            crate::views::components::empty_state(
                assets::ICON_NAV_BOOKMARK_SVG,
                "No Bookmarks",
                "Right-click in the editor or press the shortcut to add a bookmark.",
                None,
            ),
        ]
        .height(Length::Fill)
        .into();
    }

    let mut list_col = column![].spacing(3).padding(padding::left(6).right(6));
    for (idx, bm) in state.ide.bookmarks.iter().enumerate() {
        let item_row = row![
            button(
                column![
                    row![
                        svg(svg::Handle::from_memory(assets::ICON_NAV_BOOKMARK_SVG))
                            .width(12)
                            .height(12)
                            .style(|_theme, _status| svg::Style { color: Some(theme::ACCENT_BLUE) }),
                        text(&bm.rel_path)
                            .size(11.5)
                            .font(theme::semibold_font())
                            .color(theme::TEXT_PRIMARY),
                        space().width(Length::Fill),
                        text(format!(":{}", bm.line)).size(10).color(theme::TEXT_MUTED),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    text(&bm.preview)
                        .size(10.5)
                        .font(Font::MONOSPACE)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(2),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(|_theme, status| sidebar_item_style(false, status))
            .on_press(Message::IdeJumpToIssue(bm.path.clone(), bm.line)),
            button(text("×").size(11.5).color(theme::TEXT_MUTED))
                .padding([4, 6])
                .style(theme::action_row_style)
                .on_press(Message::IdeRemoveBookmark(idx)),
        ]
        .align_y(Alignment::Center);
        list_col = list_col.push(item_row);
    }

    column![add_bar, scrollable(list_col).height(Length::Fill)]
        .height(Length::Fill)
        .into()
}

fn view_reports_commit_panel(state: &State) -> Element<'_, Message> {
    // 1.4: Segmented control at top (not center) — macOS style, height 22
    let tabs = container(
        row![
            tab_button("Local", state.ide.reports_tab == 0, Message::IdeReportsTab(0)),
            tab_button("Cloud", state.ide.reports_tab == 1, Message::IdeReportsTab(1)),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([6, 8]);

    if state.ide.reports_tab == 1 {
        return column![
            tabs,
            crate::views::components::empty_state(
                assets::ICON_NAV_REPORT_SVG,
                "No Commits",
                "No cloud reports found in this workspace.",
                None,
            ),
        ]
        .height(Length::Fill)
        .into();
    }

    let mut list_col = column![].spacing(4).padding(padding::left(8).right(8).top(4));
    if state.ide.git_commits.is_empty() {
        return column![
            tabs,
            crate::views::components::empty_state(
                assets::ICON_NAV_REPORT_SVG,
                "No Commits",
                "No commits found in this workspace.",
                None,
            ),
        ]
        .height(Length::Fill)
        .into();
    } else {
        for c in &state.ide.git_commits {
            list_col = list_col.push(
                container(
                    column![
                        row![
                            text(&c.hash)
                                .size(10.5)
                                .font(Font::MONOSPACE)
                                .color(theme::ACCENT_BLUE),
                            space().width(Length::Fill),
                            text(&c.time).size(10).color(theme::TEXT_MUTED),
                        ]
                        .align_y(Alignment::Center),
                        text(&c.message)
                            .size(11.5)
                            .font(theme::semibold_font())
                            .color(theme::TEXT_PRIMARY),
                        text(&c.author).size(10).color(theme::TEXT_MUTED),
                    ]
                    .spacing(2),
                )
                .padding([6, 8])
                .width(Length::Fill)
                .style(|_theme| container::Style {
                    border: Border {
                        width: 1.0,
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.05),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            );
        }
    }

    column![tabs, scrollable(list_col).height(Length::Fill)]
        .height(Length::Fill)
        .into()
}

fn view_issues_panel(state: &State) -> Element<'_, Message> {
    let errors_count = state
        .ide
        .build_issues
        .iter()
        .filter(|i| i.severity == terminal::IssueSeverity::Error)
        .count();
    let warnings_count = state.ide.build_issues.len().saturating_sub(errors_count);

    let header = container(
        row![
            text("ISSUES")
                .size(11)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED),
            space().width(Length::Fill),
            text(format!("{errors_count} E  {warnings_count} W"))
                .size(10.5)
                .color(theme::TEXT_MUTED),
        ]
        .align_y(Alignment::Center),
    )
    .padding([8, 12]);

    let mut list_col = column![].spacing(3).padding(padding::left(6).right(6));
    if state.ide.build_issues.is_empty() {
        return column![
            header,
            crate::views::components::empty_state(
                assets::ICON_NAV_ISSUE_SVG,
                "No Issues",
                "No build errors or warnings. Run a build to see diagnostics.",
                None,
            ),
        ]
        .height(Length::Fill)
        .into();
    } else {
        for issue in &state.ide.build_issues {
            let is_err = issue.severity == terminal::IssueSeverity::Error;
            let badge_color = if is_err {
                theme::ERROR_RED
            } else {
                Color::from_rgb(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0)
            };
            let btn = button(
                column![
                    row![
                        text(if is_err { "●" } else { "▲" })
                            .size(10)
                            .color(badge_color),
                        text(&issue.rel_file)
                            .size(11)
                            .font(theme::semibold_font())
                            .color(theme::TEXT_PRIMARY),
                        space().width(Length::Fill),
                        text(format!("{}:{}", issue.line, issue.col))
                            .size(10)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                    text(&issue.message)
                        .size(11)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(2),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(|_theme, status| sidebar_item_style(false, status))
            .on_press(Message::IdeJumpToIssue(issue.file.clone(), issue.line));
            list_col = list_col.push(btn);
        }
    }

    column![
        header,
        scrollable(list_col).height(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

pub fn icon_for_file(
    name: &str,
    is_dir: bool,
    is_xcodeproj: bool,
    is_xcassets: bool,
    is_selected: bool,
) -> &'static [u8] {
    if is_xcodeproj {
        return assets::TEMPLATE_APP_SVG;
    }
    if is_xcassets {
        return assets::ICON_XCASSETS_SVG;
    }
    if is_dir {
        return assets::ICON_FOLDER_BLUE_SVG;
    }
    let lower = name.to_lowercase();
    if lower.ends_with(".swift") {
        if is_selected {
            assets::ICON_SWIFT_BIRD_WHITE_SVG
        } else {
            assets::ICON_SWIFT_BIRD_SVG
        }
    } else if lower.ends_with(".rs") {
        assets::ICON_MAT_RUST_SVG
    } else if lower.ends_with(".js") || lower.ends_with(".mjs") || lower.ends_with(".cjs") {
        assets::ICON_MAT_JS_SVG
    } else if lower.ends_with(".ts") || lower.ends_with(".tsx") {
        assets::ICON_MAT_TS_SVG
    } else if lower.ends_with(".py") {
        assets::ICON_MAT_PYTHON_SVG
    } else if lower.ends_with(".json") {
        assets::ICON_MAT_JSON_SVG
    } else if lower.ends_with(".yml") || lower.ends_with(".yaml") {
        assets::ICON_MAT_YAML_SVG
    } else if lower.ends_with(".toml") {
        assets::ICON_MAT_TOML_SVG
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        assets::ICON_MAT_HTML_SVG
    } else if lower.ends_with(".css") || lower.ends_with(".scss") {
        assets::ICON_MAT_CSS_SVG
    } else if lower == ".gitignore" || lower == ".gitattributes" || lower == ".gitmodules" {
        assets::ICON_MAT_GIT_SVG
    } else if lower.ends_with(".sh") || lower.ends_with(".bash") || lower.ends_with(".zsh") {
        assets::ICON_MAT_SHELL_SVG
    } else if lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".svg")
        || lower.ends_with(".webp")
    {
        assets::ICON_MAT_IMAGE_SVG
    } else if lower.ends_with(".md") || lower == "readme" || lower == "license" {
        assets::ICON_MARKDOWN_SVG
    } else {
        assets::ICON_GENERIC_DOC_SVG
    }
}

fn push_file_node<'a>(
    mut col: iced::widget::Column<'a, Message>,
    node: &'a FileNode,
    depth: usize,
    filter_query: &str,
    selected_path: Option<&PathBuf>,
    showing_settings: bool,
    git_status_map: &std::collections::HashMap<PathBuf, char>,
) -> iced::widget::Column<'a, Message> {
    let is_selected = !showing_settings && selected_path == Some(&node.path);
    let indent = (depth as f32) * 13.0;
    let expanded = node.is_expanded || !filter_query.is_empty();

    let icon_bytes = icon_for_file(
        &node.name,
        node.is_dir,
        node.is_xcodeproj,
        node.is_xcassets,
        is_selected,
    );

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
        .push(
            svg(svg::Handle::from_memory(icon_bytes))
                .width(15)
                .height(15)
                .style(move |_theme, _status| svg::Style {
                    // Only override color for icons that use currentColor (most nav icons).
                    // Bitmap-style colored icons (Swift bird, folder blue) already handle
                    // selection via icon_for_file returning the white variant.
                    color: if is_selected { Some(Color::WHITE) } else { None },
                }),
        )
        .push(
            text(&node.name)
                .size(12)
                .color(if is_selected {
                    Color::WHITE
                } else {
                    theme::TEXT_PRIMARY
                }),
        );

    if let Some(git_ch) = git_status_map.get(&node.path) {
        let badge_color = if is_selected {
            Color::WHITE
        } else {
            match git_ch {
                'M' => Color::from_rgb(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0),
                'U' | 'A' => Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 110.0 / 255.0),
                _ => theme::ERROR_RED,
            }
        };
        row_content = row_content
            .push(space().width(Length::Fill))
            .push(
                text(git_ch.to_string())
                    .size(10.5)
                    .font(theme::semibold_font())
                    .color(badge_color),
            );
    }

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
                col = push_file_node(
                    col,
                    child,
                    depth + 1,
                    filter_query,
                    selected_path,
                    showing_settings,
                    git_status_map,
                );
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
    } else if state.ide.selected_path.is_none() && state.ide.open_tabs.is_empty() {
        view_no_editor(state)
    } else {
        view_code_editor_and_canvas(state)
    }
}

fn view_no_editor(state: &State) -> Element<'_, Message> {
    let top_bar = container(
        row![
            text("No Selection").size(11.5).color(theme::TEXT_MUTED),
            space().width(Length::Fill),
        ]
        .padding([7, 14]),
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(31.0 / 255.0, 32.0 / 255.0, 35.0 / 255.0))),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Border::default()
        },
        ..container::Style::default()
    });

    let mut col = column![
        top_bar,
        container(
            center(
                text("No Editor")
                    .size(16)
                    .font(theme::semibold_font())
                    .color(Color::from_rgb(100.0 / 255.0, 104.0 / 255.0, 114.0 / 255.0)),
            )
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .height(Length::Fill);

    if state.ide.terminal_visible {
        col = col.push(view_terminal_drawer(state));
    }

    container(col)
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

// =========================================================================
// PROJECT & TARGETS SETTINGS VIEW (IMAGES 2, 4, 5, 6, 7, 8, 9)
// =========================================================================
fn view_project_settings(state: &State) -> Element<'_, Message> {
    let is_proj = state.ide.project_scope == ProjectScope::Project;
    let is_tgt = state.ide.project_scope == ProjectScope::Target;

    let scope_sidebar = container(
        column![
            text("PROJECT")
                .size(10)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED),
            button(
                row![
                    svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG)).width(14).height(14),
                    text(&state.ide.project_name)
                        .size(12)
                        .color(if is_proj { Color::WHITE } else { theme::TEXT_PRIMARY }),
                ]
                .spacing(7)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(move |_theme, status| sidebar_item_style(is_proj, status))
            .on_press(Message::IdeProjectScope(ProjectScope::Project)),
            space().height(10),
            text("TARGETS")
                .size(10)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED),
            button(
                row![
                    svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG)).width(14).height(14),
                    text(&state.ide.project_name)
                        .size(12)
                        .color(if is_tgt { Color::WHITE } else { theme::TEXT_PRIMARY }),
                ]
                .spacing(7)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(move |_theme, status| sidebar_item_style(is_tgt, status))
            .on_press(Message::IdeProjectScope(ProjectScope::Target)),
        ]
        .spacing(4)
        .padding([12, 10]),
    )
    .width(175)
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(25.0 / 255.0, 26.0 / 255.0, 28.0 / 255.0))),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Border::default()
        },
        ..container::Style::default()
    });

    if is_proj {
        let proj_tabs = row![
            tab_button("Info", state.ide.project_tab == ProjectTab::Info, Message::IdeProjectTab(ProjectTab::Info)),
            tab_button("Build Settings", state.ide.project_tab == ProjectTab::BuildSettings, Message::IdeProjectTab(ProjectTab::BuildSettings)),
            tab_button("Package Dependencies", state.ide.project_tab == ProjectTab::PackageDependencies, Message::IdeProjectTab(ProjectTab::PackageDependencies)),
        ]
        .spacing(6)
        .padding(padding::left(16).top(10).bottom(8));

        let proj_body: Element<'_, Message> = match state.ide.project_tab {
            ProjectTab::Info => {
                let deploy_val = state
                    .ide
                    .pbx_settings
                    .as_ref()
                    .map(|p| p.deployment_target.as_str())
                    .unwrap_or("17.4");
                scrollable(
                    column![
                        text("⌵ Deployment Target").size(12.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
                        row![
                            text("iOS Deployment Target").size(12).color(theme::TEXT_MUTED).width(170),
                            text_input("", deploy_val)
                                .size(12)
                                .padding([3, 8])
                                .width(100)
                                .style(theme::input_style)
                                .on_input(Message::IdePbxDeploymentTargetChanged),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center),
                        text("⌵ Configurations").size(12.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
                        destination_row(assets::ICON_GENERIC_DOC_SVG, "Debug", "No Configurations Set"),
                        destination_row(assets::ICON_GENERIC_DOC_SVG, "Release", "No Configurations Set"),
                        text("⌵ Localizations").size(12.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
                        destination_row(assets::ICON_GENERIC_DOC_SVG, "Base", "0 Files Localized"),
                        destination_row(assets::ICON_GENERIC_DOC_SVG, "English", "0 Files Localized"),
                    ]
                    .spacing(14)
                    .padding([16, 24]),
                )
                .height(Length::Fill)
                .into()
            }
            ProjectTab::BuildSettings => view_build_settings_panel(state),
            ProjectTab::PackageDependencies => scrollable(
                column![
                    text("⌵ Packages (0 items)").size(12.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
                    row![
                        text("Name").size(11).font(theme::semibold_font()).color(theme::TEXT_MUTED).width(160),
                        text("Location").size(11).font(theme::semibold_font()).color(theme::TEXT_MUTED).width(220),
                        text("Dependency Rule").size(11).font(theme::semibold_font()).color(theme::TEXT_MUTED).width(140),
                    ]
                    .spacing(12),
                    container(
                        center(text("Add packages here").size(12).color(theme::TEXT_MUTED))
                            .width(Length::Fill)
                            .height(100),
                    )
                    .width(Length::Fill)
                    .style(|_theme| container::Style {
                        border: Border {
                            width: 1.0,
                            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                ]
                .spacing(12)
                .padding([16, 24]),
            )
            .height(Length::Fill)
            .into(),
        };

        return container(
            row![
                scope_sidebar,
                column![center(proj_tabs).height(Length::Shrink), proj_body].height(Length::Fill),
            ]
            .height(Length::Fill),
        )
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
        .into();
    }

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

    let deploy_val = state
        .ide
        .pbx_settings
        .as_ref()
        .map(|p| p.deployment_target.as_str())
        .unwrap_or("17.4");

    let deployments_row = row![
        text("iOS").size(12).color(theme::TEXT_MUTED).width(80),
        text_input("", deploy_val)
            .size(12)
            .padding([3, 8])
            .width(100)
            .style(theme::input_style)
            .on_input(Message::IdePbxDeploymentTargetChanged),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let section_deployments = column![deployments_title, deployments_row].spacing(8);

    // Section 3: Identity (wired to real project.pbxproj if present)
    let identity_title = row![
        text("⌵ Identity")
            .size(12.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        space().width(Length::Fill),
    ]
    .align_y(Alignment::Center);

    let default_bundle = format!("com.example.{}", state.ide.project_name);
    let (bundle_id, version_val, build_val) = if let Some(ref pbx) = state.ide.pbx_settings {
        (
            pbx.bundle_id.as_str(),
            pbx.marketing_version.as_str(),
            pbx.build_number.as_str(),
        )
    } else {
        (default_bundle.as_str(), "1.0", "1")
    };

    let identity_form = column![
        settings_input_row("App Category", "None", None),
        settings_input_row("Display Name", &state.ide.project_name, None),
        settings_input_row("Bundle Identifier", bundle_id, Some(Message::IdePbxBundleIdChanged)),
        settings_input_row("Version", version_val, Some(Message::IdePbxVersionChanged)),
        settings_input_row("Build", build_val, Some(Message::IdePbxBuildChanged)),
    ]
    .spacing(8);

    let mut section_identity = column![identity_title, identity_form].spacing(8);
    if state.ide.pbx_settings.is_some() {
        section_identity = section_identity.push(
            row![
                space().width(154),
                button(
                    text("Save to project.pbxproj")
                        .size(11.5)
                        .font(theme::semibold_font())
                        .color(Color::WHITE),
                )
                .padding([5, 12])
                .style(theme::primary_button_style)
                .on_press(Message::IdePbxSave),
            ],
        );
    }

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

    let body_scroll: Element<'_, Message> = if state.ide.settings_tab == IdeTab::BuildSettings {
        view_build_settings_panel(state)
    } else {
        scrollable(
            column![
                section_destinations,
                section_deployments,
                section_identity,
                section_deploy_info,
            ]
            .spacing(24)
            .padding(padding::left(24).right(24).top(14).bottom(24)),
        )
        .height(Length::Fill)
        .into()
    };

    container(
        row![
            scope_sidebar,
            column![tabs_header, body_scroll].height(Length::Fill),
        ]
        .height(Length::Fill),
    )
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

fn view_build_settings_panel(state: &State) -> Element<'_, Message> {
    let scope_bar = row![
        tab_button("Basic", state.ide.build_settings_scope == 0, Message::IdeBuildSettingsScope(0)),
        tab_button("Customized", state.ide.build_settings_scope == 1, Message::IdeBuildSettingsScope(1)),
        tab_button("All", state.ide.build_settings_scope == 2, Message::IdeBuildSettingsScope(2)),
        tab_button("Combined", state.ide.build_settings_scope == 3, Message::IdeBuildSettingsScope(3)),
        tab_button("Levels", state.ide.build_settings_scope == 4, Message::IdeBuildSettingsScope(4)),
        space().width(Length::Fill),
        text_input("Filter", &state.ide.build_settings_filter)
            .size(11.5)
            .padding([3, 8])
            .width(180)
            .style(theme::input_style)
            .on_input(Message::IdeBuildSettingsFilterChanged),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .padding(padding::left(20).right(20).top(6).bottom(10));

    let deploy = state
        .ide
        .pbx_settings
        .as_ref()
        .map(|p| format!("iOS {}", p.deployment_target))
        .unwrap_or_else(|| "iOS 17.4".into());

    let bundle = state
        .ide
        .pbx_settings
        .as_ref()
        .map(|p| p.bundle_id.clone())
        .unwrap_or_else(|| format!("com.example.{}", state.ide.project_name));

    let rows_data: Vec<(&str, &str, String)> = vec![
        ("Architectures", "Base SDK", "iOS".into()),
        ("Build Options", "Debug Information Format", "DWARF with dSYM File".into()),
        ("Build Options", "Enable Testability", "Yes (Debug) / No (Release)".into()),
        ("Deployment", "iOS Deployment Target", deploy),
        ("Deployment", "Targeted Device Families", "iPhone, iPad".into()),
        ("Packaging", "Product Bundle Identifier", bundle),
        ("Packaging", "Generate Info.plist File", "Yes".into()),
        ("Apple Clang - Language", "C Language Dialect", "GNU17 [-std=gnu17]".into()),
        ("Apple Clang - Language - C++", "C++ Language Dialect", "GNU++20 [-std=gnu++20]".into()),
        ("Apple Clang - Language - Modules", "Enable Modules (C and Objective-C)", "Yes".into()),
    ];

    let q = state.ide.build_settings_filter.trim().to_lowercase();
    let mut list_col = column![].spacing(6).padding([6, 20]);
    for (cat, key, val) in rows_data {
        if !q.is_empty() && !cat.to_lowercase().contains(&q) && !key.to_lowercase().contains(&q) {
            continue;
        }
        list_col = list_col.push(
            container(
                row![
                    text(cat).size(11).color(theme::TEXT_MUTED).width(175),
                    text(key).size(11.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY).width(220),
                    text(val).size(11.5).color(theme::TEXT_MUTED),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([5, 8])
            .width(Length::Fill)
            .style(|_theme| container::Style {
                border: Border {
                    width: 1.0,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.04),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        );
    }

    column![scope_bar, scrollable(list_col).height(Length::Fill)]
        .height(Length::Fill)
        .into()
}

fn tab_button<'a>(label: &'static str, is_active: bool, on_press: Message) -> Element<'a, Message> {
    button(
        text(label)
            .size(11.5)
            .font(if is_active { theme::semibold_font() } else { theme::system_ui_font() })
            .color(if is_active { Color::WHITE } else { theme::TEXT_MUTED }),
    )
    // Fixed vertical padding keeps the button at ~22 px tall; never Length::Fill.
    .padding([3, 10])
    .height(22)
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

fn settings_input_row<'a>(
    label: &'static str,
    val: &str,
    on_input: Option<fn(String) -> Message>,
) -> Element<'a, Message> {
    let input = text_input("", val)
        .size(12)
        .padding([3, 8])
        .width(280)
        .style(theme::input_style);
    let input = if let Some(cb) = on_input {
        input.on_input(cb)
    } else {
        input
    };
    row![
        text(label)
            .size(12)
            .color(theme::TEXT_MUTED)
            .width(140)
            .align_x(iced::alignment::Horizontal::Right),
        input,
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
    let active_content = state.ide.active_content();
    let cursor = active_content.cursor();
    let current_line_idx = cursor.position.line;
    let current_col_idx = cursor.position.column;
    let total_lines = active_content.line_count().max(1);

    // Open File Tabs Bar (Xcode 15/16 style with Material Icons & dirty dot)
    let mut tabs_row = row![].spacing(2).align_y(Alignment::Center);
    for tab_path in &state.ide.open_tabs {
        let fname = tab_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "File".into());
        let is_active = state.ide.selected_path.as_ref() == Some(tab_path);
        let is_dirty = state.ide.is_tab_dirty(tab_path);
        let icon = icon_for_file(&fname, false, false, false, false);

        let select_msg = Message::IdeSelectFile(tab_path.clone());
        let close_msg = Message::IdeCloseTab(tab_path.clone());

        let mut tab_label_row = row![
            svg(svg::Handle::from_memory(icon)).width(13).height(13),
            text(fname)
                .size(11.5)
                .font(if is_active { theme::semibold_font() } else { theme::system_ui_font() })
                .color(if is_active { theme::TEXT_PRIMARY } else { theme::TEXT_MUTED }),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if is_dirty {
            tab_label_row = tab_label_row.push(text("●").size(8).color(theme::ACCENT_BLUE));
        }

        let tab_pill = container(
            row![
                button(tab_label_row)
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

    let breadcrumb_bar = breadcrumb_row.padding(padding::left(14).right(14).top(6).bottom(6));

    // Single-widget fast Gutter using pre-cached text (zero allocation per frame)
    let gutter_widget = if let Some(cached) = state.ide.active_gutter_text() {
        text(cached)
    } else {
        let fallback = (1..=total_lines)
            .map(|n| format!("{n:>4}"))
            .collect::<Vec<_>>()
            .join("\n");
        text(fallback)
    }
    .size(13)
    .font(Font::MONOSPACE)
    .color(Color::from_rgb(95.0 / 255.0, 95.0 / 255.0, 105.0 / 255.0));

    let gutter_container = container(gutter_widget)
    .padding(padding::top(12).bottom(12).left(8).right(10))
    .style(|_theme| container::Style {
        background: Some(Background::Color(GUTTER_BG)),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.05),
            ..Border::default()
        },
        ..container::Style::default()
    });

    // Native text_editor with dedicated Xcode Dark Swift Highlighter (Shrink height so shared scrollable syncs gutter 1:1)
    let editor_widget = text_editor(active_content)
        .font(Font::MONOSPACE)
        .size(13)
        .padding(12)
        .height(Length::Shrink)
        .highlight_with::<highlighter::NcodeHighlighter>(
            highlighter::Settings {
                extension: state.ide.current_extension.clone(),
            },
            highlighter::to_format,
        )
        .style(theme::ide_editor_style)
        .on_action(Message::IdeEditorAction);

    let synced_scroll = scrollable(
        row![gutter_container, editor_widget]
            .width(Length::Fill)
            .align_y(Alignment::Start),
    )
    .height(Length::Fill)
    .width(Length::Fill);

    let editor_area = mouse_area(
        container(synced_scroll)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(EDITOR_BG)),
                ..container::Style::default()
            }),
    )
    .on_right_press(Message::IdeOpenContextMenu);

    let mut editor_col_inner = column![].height(Length::Fill);
    if let Some(tbar) = tabs_bar {
        editor_col_inner = editor_col_inner.push(tbar);
    }
    editor_col_inner = editor_col_inner.push(breadcrumb_bar);

    if let Some(ref err) = state.ide.last_error {
        editor_col_inner = editor_col_inner.push(
            container(
                row![
                    text(err).size(11.5).color(theme::ERROR_RED),
                    space().width(Length::Fill),
                    button(text("✕").size(11).color(theme::TEXT_MUTED))
                        .padding([1, 5])
                        .style(theme::action_row_style)
                        .on_press(Message::IdeDismissError),
                ]
                .align_y(Alignment::Center),
            )
            .padding([5, 12])
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(235.0 / 255.0, 87.0 / 255.0, 87.0 / 255.0, 0.14))),
                ..container::Style::default()
            }),
        );
    }

    if let Some(reason) = state.ide.active_readonly_reason() {
        editor_col_inner = editor_col_inner.push(
            container(
                text(format!("Read-Only: {reason}"))
                    .size(11)
                    .color(Color::from_rgb(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0)),
            )
            .padding([4, 12])
            .width(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0, 0.10))),
                ..container::Style::default()
            }),
        );
    }

    if state.ide.in_file_find_open {
        editor_col_inner = editor_col_inner.push(view_in_file_find_bar(state));
    } else if state.ide.goto_line_open {
        editor_col_inner = editor_col_inner.push(view_goto_line_bar(state));
    }

    editor_col_inner = editor_col_inner.push(editor_area);

    if state.ide.terminal_visible {
        editor_col_inner = editor_col_inner.push(view_terminal_drawer(state));
    }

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
    use crate::services::devices::{self, Notch};

    let profile = devices::PROFILES
        .get(state.ide.selected_device_idx)
        .unwrap_or_else(devices::default_profile);

    let preview_title = state
        .ide
        .current_file_name
        .strip_suffix(".swift")
        .unwrap_or(&state.ide.current_file_name);

    let device_badge = button(
        row![
            text(profile.name).size(11).color(theme::TEXT_MUTED),
            text("▾").size(9).color(theme::TEXT_MUTED),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([2, 6])
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleDevicePicker);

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
        device_badge,
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .padding(padding::left(14).right(14).top(6).bottom(6));

    // Estimate available canvas space to scale the device profile proportionally.
    let left_offset = if state.ide.sidebar_visible {
        state.ide.sidebar_width + 4.0
    } else {
        0.0
    };
    let right_offset = 0.0;
    let center_w = (state.ide.window_size.width - left_offset - right_offset).max(260.0);
    let canvas_w = (center_w * (portion as f32 / 100.0) - 36.0).max(160.0);
    let top_chrome = if state.ide.menu_bar_expanded { 68.0 } else { 40.0 };
    let canvas_h = (state.ide.window_size.height - top_chrome - 96.0).max(260.0);

    let scale = profile.scale(canvas_w, canvas_h);
    let screen_w = (profile.logical_width * scale).max(120.0);
    let screen_h = (profile.logical_height * scale).max(200.0);
    let screen_radius = (profile.corner_radius * scale).max(6.0);
    let bezel_pad = (profile.bezel * scale * 0.45).max(3.0);

    // Status bar text color (white for dark mode, black for light mode)
    let status_text_color = if state.ide.canvas_dark_mode { Color::WHITE } else { Color::BLACK };

    let signal_bars = row![
        container(space().width((2.0 * scale).max(1.5)).height((4.0 * scale).max(2.5))).style(move |_| container::Style {
            background: Some(Background::Color(status_text_color)),
            border: border::rounded(1),
            ..container::Style::default()
        }),
        container(space().width((2.0 * scale).max(1.5)).height((6.0 * scale).max(3.5))).style(move |_| container::Style {
            background: Some(Background::Color(status_text_color)),
            border: border::rounded(1),
            ..container::Style::default()
        }),
        container(space().width((2.0 * scale).max(1.5)).height((8.0 * scale).max(4.5))).style(move |_| container::Style {
            background: Some(Background::Color(status_text_color)),
            border: border::rounded(1),
            ..container::Style::default()
        }),
        container(space().width((2.0 * scale).max(1.5)).height((10.0 * scale).max(5.5))).style(move |_| container::Style {
            background: Some(Background::Color(status_text_color)),
            border: border::rounded(1),
            ..container::Style::default()
        }),
    ]
    .spacing((1.5 * scale).max(1.0))
    .align_y(Alignment::End);

    let battery_icon = row![
        container(
            container(space().width((14.0 * scale).max(8.0)).height(Length::Fill)).style(
                move |_theme| container::Style {
                    background: Some(Background::Color(status_text_color)),
                    border: border::rounded((1.5 * scale).max(1.0)),
                    ..container::Style::default()
                },
            ),
        )
        .width((21.0 * scale).max(14.0))
        .height((10.5 * scale).max(6.5))
        .padding(1.5)
        .style(move |_theme| container::Style {
            border: Border {
                width: 1.0,
                radius: (3.0 * scale).max(1.5).into(),
                color: Color { a: 0.65, ..status_text_color },
            },
            ..container::Style::default()
        }),
        container(space().width((1.5 * scale).max(1.0)).height((4.0 * scale).max(2.5))).style(
            move |_theme| container::Style {
                background: Some(Background::Color(Color { a: 0.65, ..status_text_color })),
                border: border::rounded(1),
                ..container::Style::default()
            },
        ),
    ]
    .spacing(1)
    .align_y(Alignment::Center);

    let center_hardware_pill: Element<'_, Message> = match profile.notch {
        Notch::DynamicIsland => {
            let iw = (112.0 * scale).max(44.0);
            let ih = (31.0 * scale).max(13.0);
            let lens_sz = (9.0 * scale).max(4.0);
            container(
                row![
                    space().width(Length::Fill),
                    container(space().width(lens_sz).height(lens_sz)).style(move |_theme| {
                        container::Style {
                            background: Some(Background::Color(Color::from_rgb(0.08, 0.09, 0.14))),
                            border: border::rounded(lens_sz / 2.0),
                            ..container::Style::default()
                        }
                    }),
                ]
                .align_y(Alignment::Center)
                .padding([0, (8.0 * scale).max(4.0) as u16]),
            )
            .width(iw)
            .height(ih)
            .align_y(iced::alignment::Vertical::Center)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(Color::BLACK)),
                border: Border {
                    radius: (ih / 2.0).into(),
                    width: 1.0,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.16),
                },
                ..container::Style::default()
            })
            .into()
        }
        Notch::Notch => {
            let nw = (124.0 * scale).max(48.0);
            let nh = (22.0 * scale).max(10.0);
            container(space().width(nw).height(nh))
                .style(move |_theme| container::Style {
                    background: Some(Background::Color(Color::BLACK)),
                    border: Border {
                        radius: border::bottom(nh / 2.0),
                        width: 1.0,
                        color: Color::from_rgba(1.0, 1.0, 1.0, 0.10),
                    },
                    ..container::Style::default()
                })
                .into()
        }
        Notch::HomeButton | Notch::None => space().width(0).height(0).into(),
    };

    // iOS Status Bar (inside safe_top area, well clear of curved screen corners)
    let h_inset = match profile.notch {
        Notch::DynamicIsland | Notch::Notch => (24.0 * scale).max(14.0),
        _ => (14.0 * scale).max(8.0),
    };
    let top_pad = match profile.notch {
        Notch::DynamicIsland => (6.0 * scale).max(3.0),
        _ => 0.0,
    };
    let top_chrome_el: Element<'_, Message> = container(
        row![
            container(
                text("9:41")
                    .size((12.0 * scale).max(8.5))
                    .font(theme::semibold_font())
                    .color(status_text_color),
            )
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Left),
            center_hardware_pill,
            container(
                row![
                    signal_bars,
                    space().width((4.0 * scale).max(2.0)),
                    text("5G")
                        .size((9.5 * scale).max(7.0))
                        .font(theme::semibold_font())
                        .color(status_text_color),
                    space().width((4.0 * scale).max(2.0)),
                    battery_icon,
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right),
        ]
        .align_y(Alignment::Center)
        .padding(padding::top(top_pad).left(h_inset).right(h_inset)),
    )
    .height((profile.safe_top * scale).max(22.0))
    .width(Length::Fill)
    .align_y(iced::alignment::Vertical::Center)
    .into();

    // Live SwiftUI AST rendering (full-bleed inside safe area, interactive controls)
    let rendered_body: Element<'_, Message> = if let Some(ref parsed) = state.ide.swiftui_preview {
        container(crate::services::swiftui::render::render(
            parsed,
            scale,
            state.ide.canvas_dark_mode,
            &state.ide.preview_state,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .into()
    } else {
        center(
            column![
                svg(svg::Handle::from_memory(assets::TEMPLATE_APP_SVG))
                    .width(28)
                    .height(28),
                text("Open a SwiftUI view to preview")
                    .size(12)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };

    let bottom_chrome_el: Element<'_, Message> = match profile.notch {
        Notch::HomeButton => {
            let btn_sz = (28.0 * scale).max(14.0);
            let chin_h = (profile.bezel * scale * 1.6).max(24.0);
            container(
                container(space().width(btn_sz).height(btn_sz)).style(move |_theme| {
                    container::Style {
                        border: Border {
                            radius: (btn_sz / 2.0).into(),
                            width: 1.5,
                            color: Color::from_rgba(1.0, 1.0, 1.0, 0.25),
                        },
                        ..container::Style::default()
                    }
                }),
            )
            .width(Length::Fill)
            .height(chin_h)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgb(
                    18.0 / 255.0,
                    19.0 / 255.0,
                    22.0 / 255.0,
                ))),
                ..container::Style::default()
            })
            .into()
        }
        _ => {
            let ind_w = (120.0 * scale).max(48.0);
            let ind_h = (profile.safe_bottom * scale).max(14.0);
            let ind_color = if state.ide.canvas_dark_mode {
                Color::from_rgba(1.0, 1.0, 1.0, 0.35)
            } else {
                Color::from_rgba(0.0, 0.0, 0.0, 0.28)
            };
            container(
                container(space().width(ind_w).height(3.0)).style(move |_theme| container::Style {
                    background: Some(Background::Color(ind_color)),
                    border: border::rounded(2),
                    ..container::Style::default()
                }),
            )
            .width(Length::Fill)
            .height(ind_h)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .into()
        }
    };

    let phone_screen_content = column![top_chrome_el, rendered_body, bottom_chrome_el]
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .height(Length::Fill);

    // iOS-accurate screen background: OLED black for dark, systemGroupedBackground for light
    let screen_bg = if state.ide.canvas_dark_mode {
        Color::BLACK
    } else {
        Color::from_rgb(242.0 / 255.0, 242.0 / 255.0, 247.0 / 255.0)
    };

    let phone_screen = container(phone_screen_content)
        .width(screen_w)
        .height(screen_h)
        .clip(true)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(screen_bg)),
            border: border::rounded(screen_radius),
            ..container::Style::default()
        });

    let chassis_radius = screen_radius + bezel_pad;
    let phone_chassis = container(phone_screen)
        .padding(bezel_pad)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(
                18.0 / 255.0,
                19.0 / 255.0,
                22.0 / 255.0,
            ))),
            border: Border {
                radius: chassis_radius.into(),
                width: 1.5,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.16),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.50),
                offset: Vector::new(0.0, 8.0),
                blur_radius: 22.0,
            },
            ..container::Style::default()
        });

    let diag_count = state
        .ide
        .swiftui_preview
        .as_ref()
        .map(|p| p.diagnostics.len())
        .unwrap_or(0);
    let status_label = if diag_count > 0 {
        format!("Approx ({diag_count} note)")
    } else {
        "Live".to_string()
    };

    let appearance_btn = button(
        text(if state.ide.canvas_dark_mode { "Dark" } else { "Light" })
            .size(10.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
    )
    .padding([2, 8])
    .style(theme::action_row_style)
    .on_press(Message::IdeToggleCanvasAppearance);

    let mut bottom_row = row![
        row![
            svg(svg::Handle::from_memory(assets::ICON_PLAY_SVG))
                .width(10)
                .height(10)
                .style(|_theme, _status| svg::Style {
                    color: Some(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)),
                }),
            text(status_label)
                .size(11)
                .color(Color::from_rgb(70.0 / 255.0, 200.0 / 255.0, 100.0 / 255.0)),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    ]
    .align_y(Alignment::Center);

    if let Some(ref tapped) = state.ide.preview_state.last_tap {
        bottom_row = bottom_row
            .push(space().width(8))
            .push(
                container(
                    text(format!("Tapped: {tapped}"))
                        .size(10)
                        .color(theme::ACCENT_BLUE),
                )
                .padding([1, 6])
                .style(|_theme| container::Style {
                    background: Some(Background::Color(Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.14))),
                    border: border::rounded(4),
                    ..container::Style::default()
                }),
            );
    }

    let bottom_controls = bottom_row
        .push(space().width(Length::Fill))
        .push(appearance_btn)
        .push(space().width(12))
        .push(text(format!("Line: {} Col: {}", line, col)).size(10.5).color(theme::TEXT_MUTED))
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

fn view_device_picker_overlay(state: &State) -> Element<'_, Message> {
    use crate::services::devices;

    let mut items = column![
        container(
            text("Run Destination")
                .size(11)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED),
        )
        .padding([4, 10]),
    ]
    .spacing(2);

    for (idx, profile) in devices::PROFILES.iter().enumerate() {
        let is_selected = idx == state.ide.selected_device_idx;
        let dim = format!(
            "{}×{}",
            profile.logical_width as u32, profile.logical_height as u32
        );
        let check = if is_selected { "✓" } else { "" };

        let row_el = button(
            row![
                container(text(check).size(11).color(Color::WHITE))
                    .width(14)
                    .align_x(iced::alignment::Horizontal::Center),
                text(profile.name)
                    .size(12)
                    .color(if is_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
                space().width(Length::Fill),
                text(dim).size(10.5).color(if is_selected {
                    Color::from_rgba(1.0, 1.0, 1.0, 0.8)
                } else {
                    theme::TEXT_MUTED
                }),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding([5, 10])
        .style(move |_theme, status| {
            let bg = if is_selected {
                Some(Background::Color(XCODE_BLUE_SELECT))
            } else if matches!(status, button::Status::Hovered) {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.09)))
            } else {
                None
            };
            button::Style {
                background: bg,
                border: border::rounded(6),
                ..button::Style::default()
            }
        })
        .on_press(Message::IdeSelectDevice(idx));

        items = items.push(row_el);
    }

    let card = container(items.padding(5))
        .width(248)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(
                32.0 / 255.0,
                34.0 / 255.0,
                42.0 / 255.0,
                0.96,
            ))),
            border: Border {
                radius: 10.0.into(),
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.58),
                offset: Vector::new(0.0, 10.0),
                blur_radius: 26.0,
            },
            ..container::Style::default()
        });

    let top_offset = if state.ide.menu_bar_expanded { 68.0 } else { 40.0 };
    let left_offset = 270.0f32.min(state.ide.window_size.width - 260.0).max(16.0);

    let positioned = container(
        column![
            space().height(top_offset),
            row![space().width(left_offset), card],
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill);

    mouse_area(positioned)
        .on_press(Message::IdeCloseDevicePicker)
        .on_right_press(Message::IdeCloseDevicePicker)
        .into()
}

fn view_in_file_find_bar(state: &State) -> Element<'_, Message> {
    let match_label = if state.ide.in_file_find_query.is_empty() {
        "0 results".to_string()
    } else if state.ide.in_file_matches.is_empty() {
        "No results".to_string()
    } else {
        format!(
            "{} of {}",
            state.ide.in_file_match_idx + 1,
            state.ide.in_file_matches.len()
        )
    };

    let find_input = text_input("Find in file...", &state.ide.in_file_find_query)
        .size(11.5)
        .padding([4, 8])
        .width(180)
        .style(theme::input_style)
        .on_input(Message::IdeInFileFindChanged)
        .on_submit(Message::IdeInFileFindNext);

    let replace_input = text_input("Replace...", &state.ide.in_file_replace_query)
        .size(11.5)
        .padding([4, 8])
        .width(140)
        .style(theme::input_style)
        .on_input(Message::IdeInFileReplaceChanged);

    container(
        row![
            find_input,
            text(match_label).size(11).color(theme::TEXT_MUTED),
            button(text("↑").size(11).color(theme::TEXT_PRIMARY))
                .padding([3, 7])
                .style(theme::action_row_style)
                .on_press(Message::IdeInFileFindPrev),
            button(text("↓").size(11).color(theme::TEXT_PRIMARY))
                .padding([3, 7])
                .style(theme::action_row_style)
                .on_press(Message::IdeInFileFindNext),
            replace_input,
            button(text("Replace").size(11).color(theme::TEXT_PRIMARY))
                .padding([3, 8])
                .style(theme::secondary_button_style)
                .on_press(Message::IdeInFileReplaceOne),
            button(text("All").size(11).color(Color::WHITE))
                .padding([3, 8])
                .style(theme::primary_button_style)
                .on_press(Message::IdeInFileReplaceAll),
            space().width(Length::Fill),
            button(text("✕").size(11).color(theme::TEXT_MUTED))
                .padding([3, 6])
                .style(theme::action_row_style)
                .on_press(Message::IdeToggleInFileFind),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([6, 12])
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(34.0 / 255.0, 36.0 / 255.0, 42.0 / 255.0))),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn view_goto_line_bar(state: &State) -> Element<'_, Message> {
    container(
        row![
            text("Go to Line:").size(11.5).color(theme::TEXT_MUTED),
            text_input("Line number...", &state.ide.goto_line_input)
                .size(11.5)
                .padding([4, 8])
                .width(120)
                .style(theme::input_style)
                .on_input(Message::IdeGotoLineChanged)
                .on_submit(Message::IdeGotoLineSubmit),
            button(text("Go").size(11).color(Color::WHITE))
                .padding([4, 10])
                .style(theme::primary_button_style)
                .on_press(Message::IdeGotoLineSubmit),
            space().width(Length::Fill),
            button(text("✕").size(11).color(theme::TEXT_MUTED))
                .padding([3, 6])
                .style(theme::action_row_style)
                .on_press(Message::IdeToggleGotoLine),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([6, 12])
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(34.0 / 255.0, 36.0 / 255.0, 42.0 / 255.0))),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.08),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

fn view_terminal_drawer(state: &State) -> Element<'_, Message> {
    let issues_count = state.ide.build_issues.len();
    let problems_label = if issues_count > 0 {
        format!("Problems ({issues_count})")
    } else {
        "Problems".to_string()
    };

    let tab_btn = |label: String, idx: usize| {
        let is_active = state.ide.terminal_tab == idx;
        button(
            text(label)
                .size(11.5)
                .font(if is_active { theme::semibold_font() } else { theme::system_ui_font() })
                .color(if is_active { theme::TEXT_PRIMARY } else { theme::TEXT_MUTED }),
        )
        .padding([4, 10])
        .style(move |_theme, status| {
            let bg = if is_active {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
            } else if matches!(status, button::Status::Hovered) {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.04)))
            } else {
                None
            };
            button::Style {
                background: bg,
                border: border::rounded(4),
                ..button::Style::default()
            }
        })
        .on_press(Message::IdeTerminalTab(idx))
    };

    let shell_name = if cfg!(target_os = "windows") { "pwsh" } else { "bash" };

    let mut header_row = row![
        tab_btn(problems_label, 0),
        tab_btn("Output".into(), 1),
        tab_btn("Debug Console".into(), 2),
        tab_btn("Terminal".into(), 3),
        space().width(Length::Fill),
        row![
            svg(svg::Handle::from_memory(assets::ICON_MAT_SHELL_SVG)).width(12).height(12),
            text(shell_name).size(11).color(theme::TEXT_MUTED),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    if state.ide.terminal_running {
        header_row = header_row.push(
            button(text("◼ Stop").size(10.5).color(theme::ERROR_RED))
                .padding([3, 8])
                .style(theme::action_row_style)
                .on_press(Message::IdeStopProject),
        );
    }

    header_row = header_row
        .push(
            button(text("+").size(13).color(theme::TEXT_MUTED))
                .padding([2, 6])
                .style(theme::action_row_style)
                .on_press(Message::IdeTerminalClear),
        )
        .push(
            button(text("Clear").size(10.5).color(theme::TEXT_MUTED))
                .padding([3, 7])
                .style(theme::action_row_style)
                .on_press(Message::IdeTerminalClear),
        )
        .push(
            button(
                text(if state.ide.terminal_maximized { "⌄" } else { "⌃" })
                    .size(12)
                    .color(theme::TEXT_MUTED),
            )
            .padding([2, 6])
            .style(theme::action_row_style)
            .on_press(Message::IdeToggleTerminalMaximize),
        )
        .push(
            button(text("✕").size(11).color(theme::TEXT_MUTED))
                .padding([2, 6])
                .style(theme::action_row_style)
                .on_press(Message::IdeToggleTerminal),
        );

    let header = container(header_row)
        .width(Length::Fill)
        .padding([4, 10])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(24.0 / 255.0, 24.0 / 255.0, 26.0 / 255.0))),
            border: Border {
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
                ..Border::default()
            },
            ..container::Style::default()
        });

    let body: Element<'_, Message> = match state.ide.terminal_tab {
        0 => {
            // Problems tab
            let mut pcol = column![].spacing(3).padding([8, 12]);
            if state.ide.build_issues.is_empty() {
                pcol = pcol.push(
                    text("No problems have been detected in the workspace.")
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                );
            } else {
                for issue in &state.ide.build_issues {
                    let is_err = issue.severity == terminal::IssueSeverity::Error;
                    let color = if is_err {
                        theme::ERROR_RED
                    } else {
                        Color::from_rgb(245.0 / 255.0, 180.0 / 255.0, 60.0 / 255.0)
                    };
                    pcol = pcol.push(
                        button(
                            row![
                                text(if is_err { "●" } else { "▲" }).size(10).color(color),
                                text(&issue.rel_file).size(11.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
                                text(format!("[{}, {}]", issue.line, issue.col)).size(11).color(theme::TEXT_MUTED),
                                text(&issue.message).size(11.5).color(theme::TEXT_MUTED),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .padding([4, 6])
                        .style(|_theme, status| sidebar_item_style(false, status))
                        .on_press(Message::IdeJumpToIssue(issue.file.clone(), issue.line)),
                    );
                }
            }
            scrollable(pcol).height(Length::Fill).into()
        }
        1 | 2 => {
            // Output / Debug Console
            scrollable(
                container(
                    text(&state.ide.terminal_output)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(theme::TEXT_MUTED),
                )
                .padding([10, 14])
                .width(Length::Fill),
            )
            .height(Length::Fill)
            .into()
        }
        _ => {
            // Terminal tab: seamless VS Code-style dark console with inline prompt
            let cwd_display = state
                .ide
                .project_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "~".into());
            let prompt_prefix = if cfg!(target_os = "windows") {
                format!("PS {cwd_display}>")
            } else {
                format!("{cwd_display} $")
            };

            let output_scroll = scrollable(
                container(
                    text(&state.ide.terminal_output)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(Color::from_rgb(204.0 / 255.0, 204.0 / 255.0, 204.0 / 255.0)),
                )
                .padding(padding::top(8).left(14).right(14).bottom(2))
                .width(Length::Fill),
            )
            .height(Length::Fill);

            let inline_prompt = container(
                row![
                    text(prompt_prefix)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(Color::from_rgb(130.0 / 255.0, 185.0 / 255.0, 1.0)),
                    text_input("", &state.ide.terminal_command)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .padding([2, 6])
                        .style(|_theme, _status| text_input::Style {
                            background: Background::Color(Color::TRANSPARENT),
                            border: Border::default(),
                            icon: theme::TEXT_MUTED,
                            placeholder: Color::from_rgb(100.0 / 255.0, 104.0 / 255.0, 114.0 / 255.0),
                            value: Color::from_rgb(230.0 / 255.0, 230.0 / 255.0, 235.0 / 255.0),
                            selection: theme::ACCENT_BLUE,
                        })
                        .on_input(Message::IdeTerminalCommandChanged)
                        .on_submit(Message::IdeTerminalRunCommand),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding(padding::top(2).bottom(8).left(14).right(14));

            column![output_scroll, inline_prompt].height(Length::Fill).into()
        }
    };

    let height = if state.ide.terminal_maximized { 330 } else { 195 };

    container(column![header, body].height(Length::Fill))
        .width(Length::Fill)
        .height(height)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(22.0 / 255.0, 22.0 / 255.0, 24.0 / 255.0))),
            border: Border {
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.07),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn view_unsaved_confirm_modal(state: &State) -> Element<'_, Message> {
    let (title, confirm_msg, cancel_msg) = if state.ide.pending_close_window {
        (
            "You have unsaved changes. Quit anyway?",
            Message::IdeConfirmCloseWindow,
            Message::IdeCancelCloseWindow,
        )
    } else {
        (
            "This file has unsaved changes. Discard changes?",
            Message::IdeConfirmDiscardTab,
            Message::IdeCancelDiscardTab,
        )
    };

    let card = container(
        column![
            text("Unsaved Changes")
                .size(14.5)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            text(title).size(12.5).color(theme::TEXT_MUTED),
            row![
                space().width(Length::Fill),
                button(text("Cancel").size(12).color(theme::TEXT_PRIMARY))
                    .padding([6, 14])
                    .style(theme::secondary_button_style)
                    .on_press(cancel_msg),
                button(text("Discard").size(12).font(theme::semibold_font()).color(Color::WHITE))
                    .padding([6, 14])
                    .style(theme::primary_button_style)
                    .on_press(confirm_msg),
            ]
            .spacing(8),
        ]
        .spacing(12)
        .padding([18, 20]),
    )
    .width(380)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(34.0 / 255.0, 36.0 / 255.0, 44.0 / 255.0, 0.96))),
        border: Border {
            radius: 12.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.6),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    });

    container(center(card).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.45))),
            ..container::Style::default()
        })
        .into()
}

fn view_swift_missing_modal<'a>() -> Element<'a, Message> {
    let logo = svg(svg::Handle::from_memory(crate::assets::NCODE_LOGO_SVG))
        .width(28)
        .height(28);

    let card = container(
        column![
            row![
                logo,
                column![
                    text("Swift Not Found")
                        .size(13)
                        .font(theme::semibold_font())
                        .color(theme::TEXT_PRIMARY),
                    text("Required to build and run Swift apps. Editing still works.")
                        .size(11)
                        .color(theme::TEXT_MUTED),
                ]
                .spacing(2),
                space().width(Length::Fill),
                button(text("×").size(14).color(theme::TEXT_MUTED))
                    .padding([0, 6])
                    .style(theme::action_row_style)
                    .on_press(Message::SwiftInstallDismissed),
            ]
            .align_y(Alignment::Center)
            .spacing(8),
            row![
                space().width(Length::Fill),
                button(text("Not Now").size(11.5).color(theme::TEXT_PRIMARY))
                    .padding([4, 11])
                    .style(theme::secondary_button_style)
                    .on_press(Message::SwiftInstallDismissed),
                button(
                    text("Install Swift…")
                        .size(11.5)
                        .font(theme::semibold_font())
                        .color(Color::WHITE)
                )
                .padding([4, 11])
                .style(theme::primary_button_style)
                .on_press(Message::SwiftInstallOpenWebsite),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .padding([14, 16]),
    )
    .width(310)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            28.0 / 255.0,
            30.0 / 255.0,
            38.0 / 255.0,
            0.96,
        ))),
        border: Border {
            radius: 10.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.6),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..container::Style::default()
    });

    container(center(card).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.38))),
            ..container::Style::default()
        })
        .into()
}

fn view_context_menu_overlay(state: &State, pos: iced::Point) -> Element<'_, Message> {
    let menu_w = 230.0;
    let menu_h = 285.0;
    let max_x = (state.ide.window_size.width - menu_w - 12.0).max(10.0);
    let max_y = (state.ide.window_size.height - menu_h - 12.0).max(40.0);
    let left = pos.x.clamp(10.0, max_x);
    let top = pos.y.clamp(38.0, max_y);

    let has_selection = state.ide.active_content().selection().is_some();

    let mut menu_col = column![
        context_menu_item("Cut", "Ctrl+X", has_selection, ContextAction::Cut),
        context_menu_item("Copy", "Ctrl+C", has_selection, ContextAction::Copy),
        context_menu_item("Paste", "Ctrl+V", true, ContextAction::Paste),
        context_menu_item("Select All", "Ctrl+A", true, ContextAction::SelectAll),
        context_menu_divider(),
        context_menu_item("Duplicate Line/Sel", "Ctrl+D", true, ContextAction::DuplicateLine),
        context_menu_item("Toggle Comment", "Ctrl+/", true, ContextAction::ToggleComment),
        context_menu_item("Toggle Bookmark", "", true, ContextAction::ToggleBookmark),
    ]
    .spacing(2)
    .padding(5);

    if state.ide.current_extension == "swift" {
        menu_col = menu_col
            .push(context_menu_divider())
            .push(context_menu_item("Insert SwiftUI View", "", true, ContextAction::InsertSwiftUIView))
            .push(context_menu_item("Insert #Preview", "", true, ContextAction::InsertSwiftUIPreview));
    }

    menu_col = menu_col
        .push(context_menu_divider())
        .push(context_menu_item("Save File", "Ctrl+S", true, ContextAction::SaveFile));

    let menu_card = container(menu_col)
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

fn view_open_quickly_overlay(state: &State) -> Element<'_, Message> {
    let mut results_col = column![].spacing(3);
    for path in &state.ide.open_quickly_results {
        let fname = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "File".into());
        let rel = state
            .ide
            .project_path
            .as_ref()
            .and_then(|root| path.strip_prefix(root).ok())
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());

        let btn = button(
            row![
                svg(svg::Handle::from_memory(icon_for_file(&fname, false, false, false, false)))
                    .width(15)
                    .height(15),
                text(fname).size(12.5).font(theme::semibold_font()).color(theme::TEXT_PRIMARY),
                space().width(Length::Fill),
                text(rel).size(11).color(theme::TEXT_MUTED),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([6, 10])
        .style(|_theme, status| sidebar_item_style(false, status))
        .on_press(Message::IdeSelectFile(path.clone()));

        results_col = results_col.push(btn);
    }

    let modal_card = container(
        column![
            text_input("Open Quickly (type file name)...", &state.ide.open_quickly_query)
                .size(14)
                .padding([8, 12])
                .style(theme::input_style)
                .on_input(Message::IdeOpenQuicklyChanged)
                .on_submit(Message::IdeOpenQuicklySubmit),
            scrollable(results_col).height(260),
        ]
        .spacing(8)
        .padding(12),
    )
    .width(500)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(30.0 / 255.0, 34.0 / 255.0, 44.0 / 255.0, 0.94))),
        border: Border {
            radius: 12.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.16),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.65),
            offset: Vector::new(0.0, 12.0),
            blur_radius: 28.0,
        },
        ..container::Style::default()
    });

    let positioned = container(
        column![
            space().height(72),
            row![space().width(Length::Fill), modal_card, space().width(Length::Fill)],
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill);

    mouse_area(positioned)
        .on_press(Message::IdeToggleOpenQuickly)
        .into()
}
