//! IntelliJ IDEA / Android Studio-style expandable menu bar for the Ncode IDE.
//!
//! Hidden by default behind the 4-bar hamburger button in the unified top bar.
//! When expanded, provides a sleek 28 px strip at the top with Xcode-like menus
//! (Ncode  File  Edit  View  Find  Navigate  Editor  Product  Debug  Integrate  Window  Help).
//! Each menu opens a dark glass dropdown with icons, shortcuts, and hover-switching.

use crate::app::{ContextAction, MenuKind, Message, State};
use crate::assets;
use crate::theme;
use crate::views::ide::workspace::{
    hamburger_menu_btn, native_caption_btn, native_close_btn, CaptionAction, XCODE_BLUE_SELECT,
};
use iced::border;
use iced::widget::{button, column, container, mouse_area, row, space, svg, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Vector};

// ── Layout constants ──────────────────────────────────────────────────────────

pub const MENU_STRIP_H: f32 = 28.0;
pub const MENU_BAR_BG: Color =
    Color::from_rgba(24.0 / 255.0, 26.0 / 255.0, 31.0 / 255.0, 0.96);
const HAMBURGER_SLOT_W: f32 = 34.0;

/// Fixed pixel widths for each menu button (in MenuKind declaration order).
const BUTTON_WIDTHS: &[(MenuKind, f32)] = &[
    (MenuKind::App, 60.0),
    (MenuKind::File, 46.0),
    (MenuKind::Edit, 46.0),
    (MenuKind::View, 46.0),
    (MenuKind::Find, 46.0),
    (MenuKind::Navigate, 74.0),
    (MenuKind::Editor, 60.0),
    (MenuKind::Product, 68.0),
    (MenuKind::Debug, 54.0),
    (MenuKind::Integrate, 78.0),
    (MenuKind::Window, 64.0),
    (MenuKind::Help, 46.0),
];

fn menu_label(kind: MenuKind) -> &'static str {
    match kind {
        MenuKind::App => "Ncode",
        MenuKind::File => "File",
        MenuKind::Edit => "Edit",
        MenuKind::View => "View",
        MenuKind::Find => "Find",
        MenuKind::Navigate => "Navigate",
        MenuKind::Editor => "Editor",
        MenuKind::Product => "Product",
        MenuKind::Debug => "Debug",
        MenuKind::Integrate => "Integrate",
        MenuKind::Window => "Window",
        MenuKind::Help => "Help",
    }
}

fn menu_width(kind: MenuKind) -> f32 {
    BUTTON_WIDTHS
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, w)| *w)
        .unwrap_or(60.0)
}

/// Left offset (in px from window left edge) for a given menu kind.
fn menu_left_offset(kind: MenuKind) -> f32 {
    let mut offset = 10.0 + HAMBURGER_SLOT_W;
    for (k, w) in BUTTON_WIDTHS {
        if *k == kind {
            break;
        }
        offset += w;
    }
    offset
}

// ── Shortcut display ──────────────────────────────────────────────────────────

/// Convert a shortcut string for display.
/// On macOS, replaces Ctrl→⌘, Shift→⇧, Alt→⌥.
/// On other platforms, returns the string unchanged.
fn display_shortcut(s: &str) -> String {
    #[cfg(target_os = "macos")]
    {
        if s.is_empty() {
            return String::new();
        }
        let mut parts: Vec<&str> = s.split('+').collect();
        let key = parts.pop().unwrap_or("");
        let mut mods = String::new();
        let has_ctrl = parts.iter().any(|p| p.eq_ignore_ascii_case("ctrl"));
        let has_alt = parts.iter().any(|p| p.eq_ignore_ascii_case("alt"));
        let has_shift = parts.iter().any(|p| p.eq_ignore_ascii_case("shift"));
        if has_ctrl {
            mods.push('⌘');
        }
        if has_alt {
            mods.push_str("⌥");
        }
        if has_shift {
            mods.push_str("⇧");
        }
        format!("{mods}{key}")
    }
    #[cfg(not(target_os = "macos"))]
    {
        s.to_string()
    }
}

// ── Menu strip ────────────────────────────────────────────────────────────────

/// Renders the 26 px menu strip at the top of the IDE window.
pub fn view_menu_strip(state: &State) -> Element<'_, Message> {
    let open = state.ide.open_menu;

    let mut btn_row = row![].spacing(0).align_y(Alignment::Center);

    for (kind, _w) in BUTTON_WIDTHS {
        let kind = *kind;
        let w = menu_width(kind);
        let is_open = open == Some(kind);
        let label = menu_label(kind);

        let txt = if kind == MenuKind::App {
            text(label)
                .size(13)
                .font(theme::semibold_font())
                .color(if is_open {
                    Color::WHITE
                } else {
                    theme::TEXT_PRIMARY
                })
        } else {
            text(label)
                .size(13)
                .font(theme::system_ui_font())
                .color(if is_open {
                    Color::WHITE
                } else {
                    theme::TEXT_PRIMARY
                })
        };

        let btn = button(
            container(txt)
                .width(w)
                .height(22)
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center),
        )
        .padding(0)
        .style(move |_theme, status| {
            let bg = if is_open {
                Some(Background::Color(theme::ACCENT_BLUE))
            } else if matches!(status, button::Status::Hovered) {
                Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.09)))
            } else {
                None
            };
            button::Style {
                background: bg,
                text_color: theme::TEXT_PRIMARY,
                border: border::rounded(5),
                ..button::Style::default()
            }
        })
        .on_press(Message::IdeOpenMenu(kind));

        let btn_ma = mouse_area(btn).on_enter(Message::IdeHoverMenu(kind));

        btn_row = btn_row.push(btn_ma);
    }

    // Drag area fills remaining space; window buttons go in right corner
    let drag_fill = mouse_area(
        space()
            .width(Length::Fill)
            .height(MENU_STRIP_H),
    )
    .on_press(Message::DragWindow);

    let window_btns = row![
        native_caption_btn(CaptionAction::Minimize, Message::MinimizeWindow),
        native_caption_btn(CaptionAction::MaximizeRestore, Message::MaximizeWindow),
        native_close_btn(Message::CloseWindow),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    let inner = row![
        space().width(10),
        hamburger_menu_btn(true),
        space().width(6),
        btn_row,
        drag_fill,
        window_btns,
        space().width(10),
    ]
    .align_y(Alignment::Center)
    .height(MENU_STRIP_H);

    // Bottom separator line (1 px)
    let separator = container(space().width(Length::Fill).height(1.0)).style(|_| {
        container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
            ..container::Style::default()
        }
    });

    let strip = container(
        column![inner, separator]
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(MENU_BAR_BG)),
        border: Border {
            radius: border::top(theme::WINDOW_RADIUS),
            width: 1.0,
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
        },
        ..container::Style::default()
    });

    strip.into()
}

// ── Dropdown overlay ──────────────────────────────────────────────────────────

/// Renders the dropdown menu overlay for the currently open menu.
pub fn view_menu_dropdown(state: &State) -> Element<'_, Message> {
    let Some(kind) = state.ide.open_menu else {
        return space().into();
    };

    let left_raw = menu_left_offset(kind);
    let left = left_raw.min(state.ide.window_size.width - 250.0 - 8.0).max(4.0);
    let top = MENU_STRIP_H + 2.0;

    let items = build_menu_items(state, kind);

    let menu_card = container(
        column(items).spacing(2).padding(5),
    )
    .width(260)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            32.0 / 255.0,
            34.0 / 255.0,
            42.0 / 255.0,
            0.95,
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

    // Dismiss layer: covers the whole window below the strip.
    // Clicking anywhere outside the card closes the menu.
    let dismiss_area = mouse_area(
        container(positioned)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::IdeCloseMenu)
    .on_right_press(Message::IdeCloseMenu);

    // Outer column: strip-height transparent spacer (lets strip buttons fire through) + dismiss area
    column![
        space().height(MENU_STRIP_H),
        dismiss_area,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

// ── Menu item builder ─────────────────────────────────────────────────────────

fn build_menu_items<'a>(state: &State, kind: MenuKind) -> Vec<Element<'a, Message>> {
    match kind {
        MenuKind::App => vec![
            menu_item("About Ncode".into(), String::new(), None, None),
            menu_item(
                "Settings…".into(),
                display_shortcut("Ctrl+,"),
                Some(Message::IdeSelectProjectRoot),
                Some(assets::ICON_SETTINGS_SVG),
            ),
            divider(),
            menu_item("Quit Ncode".into(), String::new(), Some(Message::CloseWindow), None),
        ],

        MenuKind::File => {
            let close_tab_msg = state.ide.selected_path.clone().map(Message::IdeCloseTab);
            vec![
                menu_item("New File…".into(), String::new(), None, Some(assets::ICON_MENU_PLUS_SVG)),
                menu_item(
                    "Open Folder…".into(),
                    String::new(),
                    Some(Message::IdeSelectProjectRoot),
                    Some(assets::ICON_MENU_OPEN_FOLDER_SVG),
                ),
                menu_item(
                    "Open File…".into(),
                    display_shortcut("Ctrl+O"),
                    Some(Message::PickOpenFile),
                    None,
                ),
                divider(),
                menu_item(
                    "Close Tab".into(),
                    display_shortcut("Ctrl+W"),
                    close_tab_msg,
                    None,
                ),
                menu_item(
                    "Save".into(),
                    display_shortcut("Ctrl+S"),
                    Some(Message::IdeSaveCurrentFile),
                    Some(assets::ICON_MENU_SAVE_SVG),
                ),
                divider(),
                menu_item(
                    "Close Project".into(),
                    String::new(),
                    Some(Message::IdeBackToWelcome),
                    None,
                ),
            ]
        }

        MenuKind::Edit => {
            let has_selection = state.ide.active_content().selection().is_some();
            vec![
                menu_item("Undo".into(), display_shortcut("Ctrl+Z"), Some(Message::IdeUndo), None),
                menu_item("Redo".into(), display_shortcut("Ctrl+Shift+Z"), Some(Message::IdeRedo), None),
                divider(),
                menu_item(
                    "Cut".into(),
                    display_shortcut("Ctrl+X"),
                    if has_selection {
                        Some(Message::IdeContextAction(ContextAction::Cut))
                    } else {
                        None
                    },
                    None,
                ),
                menu_item(
                    "Copy".into(),
                    display_shortcut("Ctrl+C"),
                    if has_selection {
                        Some(Message::IdeContextAction(ContextAction::Copy))
                    } else {
                        None
                    },
                    None,
                ),
                menu_item(
                    "Paste".into(),
                    display_shortcut("Ctrl+V"),
                    Some(Message::IdeContextAction(ContextAction::Paste)),
                    None,
                ),
                menu_item(
                    "Select All".into(),
                    display_shortcut("Ctrl+A"),
                    Some(Message::IdeContextAction(ContextAction::SelectAll)),
                    None,
                ),
                divider(),
                menu_item(
                    "Duplicate Line/Selection".into(),
                    display_shortcut("Ctrl+D"),
                    Some(Message::IdeContextAction(ContextAction::DuplicateLine)),
                    None,
                ),
                menu_item(
                    "Toggle Comment".into(),
                    display_shortcut("Ctrl+/"),
                    Some(Message::IdeContextAction(ContextAction::ToggleComment)),
                    None,
                ),
            ]
        }

        MenuKind::View => {
            let nav_label = if state.ide.sidebar_visible {
                "Hide Navigator"
            } else {
                "Show Navigator"
            };
            let insp_label = if state.ide.inspector_visible {
                "Hide Inspector"
            } else {
                "Show Inspector"
            };
            let term_label = if state.ide.terminal_visible {
                "Hide Terminal"
            } else {
                "Show Terminal"
            };
            vec![
                menu_item(
                    nav_label.into(),
                    display_shortcut("Ctrl+B"),
                    Some(Message::IdeToggleSidebar),
                    Some(assets::ICON_SIDEBAR_TOGGLE_SVG),
                ),
                menu_item(
                    insp_label.into(),
                    String::new(),
                    Some(Message::IdeToggleInspector),
                    Some(assets::ICON_CANVAS_TOGGLE_SVG),
                ),
                menu_item(
                    term_label.into(),
                    display_shortcut("Ctrl+J"),
                    Some(Message::IdeToggleTerminal),
                    Some(assets::ICON_MENU_TERMINAL_SVG),
                ),
            ]
        }

        MenuKind::Find => vec![
            menu_item(
                "Find in File…".into(),
                display_shortcut("Ctrl+F"),
                Some(Message::IdeToggleInFileFind),
                Some(assets::ICON_NAV_SEARCH_SVG),
            ),
            menu_item(
                "Go to Line…".into(),
                display_shortcut("Ctrl+G"),
                Some(Message::IdeToggleGotoLine),
                None,
            ),
            menu_item(
                "Find in Project…".into(),
                String::new(),
                Some(Message::IdeNavigatorTab(3)),
                Some(assets::ICON_NAV_SEARCH_SVG),
            ),
        ],

        MenuKind::Navigate => vec![
            menu_item(
                "Open Quickly…".into(),
                display_shortcut("Ctrl+Shift+O"),
                Some(Message::IdeToggleOpenQuickly),
                Some(assets::ICON_NAV_SEARCH_SVG),
            ),
            menu_item("Jump to Definition".into(), String::new(), None, None),
        ],

        MenuKind::Editor => {
            let is_swift = state.ide.current_extension == "swift";
            vec![
                menu_item(
                    "Toggle Bookmark".into(),
                    String::new(),
                    Some(Message::IdeContextAction(ContextAction::ToggleBookmark)),
                    Some(assets::ICON_NAV_BOOKMARK_SVG),
                ),
                divider(),
                menu_item(
                    "Insert SwiftUI View".into(),
                    String::new(),
                    if is_swift {
                        Some(Message::IdeContextAction(ContextAction::InsertSwiftUIView))
                    } else {
                        None
                    },
                    None,
                ),
                menu_item(
                    "Insert #Preview".into(),
                    String::new(),
                    if is_swift {
                        Some(Message::IdeContextAction(ContextAction::InsertSwiftUIPreview))
                    } else {
                        None
                    },
                    None,
                ),
            ]
        }

        MenuKind::Product => vec![
            menu_item(
                "Run".into(),
                String::new(),
                if !state.ide.is_running {
                    Some(Message::IdeRunProject)
                } else {
                    None
                },
                Some(assets::ICON_PLAY_SVG),
            ),
            menu_item(
                "Stop".into(),
                String::new(),
                if state.ide.is_running {
                    Some(Message::IdeStopProject)
                } else {
                    None
                },
                Some(assets::ICON_STOP_SVG),
            ),
            divider(),
            menu_item("Build".into(), String::new(), None, None),
            menu_item("Clean Build Folder".into(), String::new(), None, None),
            menu_item("Test".into(), String::new(), None, Some(assets::ICON_NAV_TEST_SVG)),
        ],

        MenuKind::Debug => vec![
            menu_item("Pause".into(), String::new(), None, None),
            menu_item("Continue".into(), String::new(), None, None),
            divider(),
            menu_item("Step Over".into(), String::new(), None, None),
            menu_item("Step Into".into(), String::new(), None, None),
            menu_item("Step Out".into(), String::new(), None, None),
        ],

        MenuKind::Integrate => {
            let has_git = state.ide.git_branch.is_some();
            vec![
                menu_item(
                    "Initialize Git Repository".into(),
                    String::new(),
                    if !has_git {
                        Some(Message::IdeGitInit)
                    } else {
                        None
                    },
                    Some(assets::ICON_BRANCH_SVG),
                ),
                divider(),
                menu_item(
                    "Commit".into(),
                    String::new(),
                    if has_git {
                        Some(Message::IdeGitStageAndCommit)
                    } else {
                        None
                    },
                    None,
                ),
                menu_item(
                    "Push".into(),
                    String::new(),
                    if has_git {
                        Some(Message::IdeGitPush)
                    } else {
                        None
                    },
                    None,
                ),
            ]
        }

        MenuKind::Window => vec![
            menu_item(
                "Minimize".into(),
                String::new(),
                Some(Message::MinimizeWindow),
                None,
            ),
            menu_item(
                "Zoom".into(),
                String::new(),
                Some(Message::MaximizeWindow),
                None,
            ),
        ],

        MenuKind::Help => vec![menu_item("Ncode Help".into(), String::new(), None, None)],
    }
}

// ── Reusable menu item widget ─────────────────────────────────────────────────

fn menu_item<'a>(
    label: String,
    shortcut: String,
    action: Option<Message>,
    icon_bytes: Option<&'static [u8]>,
) -> Element<'a, Message> {
    let enabled = action.is_some();
    let text_color = if enabled {
        theme::TEXT_PRIMARY
    } else {
        Color::from_rgba(1.0, 1.0, 1.0, 0.30)
    };
    let icon_color = if enabled {
        theme::TEXT_MUTED
    } else {
        Color::from_rgba(1.0, 1.0, 1.0, 0.22)
    };

    let icon_slot: Element<'a, Message> = if let Some(bytes) = icon_bytes {
        container(
            svg(svg::Handle::from_memory(bytes))
                .width(13)
                .height(13)
                .style(move |_theme, _status| svg::Style {
                    color: Some(icon_color),
                }),
        )
        .width(18)
        .align_x(iced::alignment::Horizontal::Center)
        .into()
    } else {
        space().width(18).into()
    };

    let row_content = row![
        icon_slot,
        text(label).size(12).color(text_color),
        space().width(Length::Fill),
        text(shortcut).size(10.5).color(theme::TEXT_MUTED),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let btn = button(row_content)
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

    if let Some(msg) = action {
        btn.on_press(Message::IdeMenuPick(Box::new(msg))).into()
    } else {
        btn.into()
    }
}

fn divider<'a>() -> Element<'a, Message> {
    container(space().width(Length::Fill).height(1))
        .padding([2, 6])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.10))),
            ..container::Style::default()
        })
        .into()
}
