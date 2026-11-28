//! Design tokens, cross-platform font stack, and reusable widget styles.

use iced::border;
use iced::font::{Font, Weight};
use iced::widget::{button, checkbox, container, progress_bar, text_input};
use iced::{Background, Border, Color, Theme};

pub const LEFT_BG: Color = Color::from_rgb(43.0 / 255.0, 43.0 / 255.0, 44.0 / 255.0);
pub const RIGHT_BG: Color = Color::from_rgb(82.0 / 255.0, 82.0 / 255.0, 84.0 / 255.0);
pub const SURFACE_CARD: Color = Color::from_rgb(56.0 / 255.0, 56.0 / 255.0, 58.0 / 255.0);
pub const INPUT_BG: Color = Color::from_rgb(32.0 / 255.0, 32.0 / 255.0, 34.0 / 255.0);
pub const TEXT_PRIMARY: Color = Color::from_rgb(235.0 / 255.0, 235.0 / 255.0, 238.0 / 255.0);
pub const TEXT_MUTED: Color = Color::from_rgb(168.0 / 255.0, 168.0 / 255.0, 173.0 / 255.0);
pub const ACCENT_BLUE: Color = Color::from_rgb(26.0 / 255.0, 132.0 / 255.0, 1.0);
pub const ACCENT_BLUE_HOVER: Color = Color::from_rgb(52.0 / 255.0, 148.0 / 255.0, 1.0);
pub const PROGRESS_TRACK: Color = Color::from_rgb(66.0 / 255.0, 66.0 / 255.0, 70.0 / 255.0);
pub const BORDER_SUBTLE: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.12);
pub const ERROR_RED: Color = Color::from_rgb(1.0, 105.0 / 255.0, 97.0 / 255.0);
pub const SUCCESS_GREEN: Color = Color::from_rgb(48.0 / 255.0, 209.0 / 255.0, 88.0 / 255.0);
pub const WINDOW_RADIUS: f32 = 12.0;

/// Returns `Color::WHITE` when the containing row is selected (blue background),
/// otherwise returns the provided `normal` color.
/// Use this for all SVG icons inside selectable rows so they remain legible.
pub fn icon_color(selected: bool, normal: Color) -> Color {
    if selected { Color::WHITE } else { normal }
}

/// Equivalent to a CSS `system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI",
/// Roboto, Oxygen, Ubuntu, Cantarell, "Fira Sans", "Droid Sans", "Helvetica Neue", sans-serif`
/// font stack across desktop platforms.
pub const fn system_ui_font() -> Font {
    #[cfg(target_os = "windows")]
    {
        Font::with_name("Segoe UI")
    }
    #[cfg(target_os = "macos")]
    {
        Font::with_name("Helvetica Neue")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Font::DEFAULT
    }
}

pub const fn semibold_font() -> Font {
    Font {
        weight: Weight::Semibold,
        ..system_ui_font()
    }
}

/// Native window caption symbols according to the running OS.
/// On Windows, Segoe MDL2 Assets / Segoe Fluent Icons provide the native window control glyphs:
/// - Minimize: '\u{E921}' (or '−')
/// - Maximize / Restore: '\u{E922}' / '\u{E923}' (or '🗖' / '🗗')
/// - Close: '\u{E8BB}' (or '✕')
pub const fn window_control_font() -> Font {
    #[cfg(target_os = "windows")]
    {
        Font::with_name("Segoe Fluent Icons")
    }
    #[cfg(not(target_os = "windows"))]
    {
        system_ui_font()
    }
}


pub fn window_control_style(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, color) = match status {
        button::Status::Hovered => (
            Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.12))),
            TEXT_PRIMARY,
        ),
        button::Status::Pressed => (
            Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.18))),
            TEXT_PRIMARY,
        ),
        _ => (None, TEXT_MUTED),
    };

    button::Style {
        background: bg,
        text_color: color,
        border: border::rounded(10),
        ..button::Style::default()
    }
}

pub fn action_row_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
        button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.11))),
        _ => None,
    };

    button::Style {
        background: bg,
        text_color: TEXT_PRIMARY,
        border: border::rounded(8),
        ..button::Style::default()
    }
}

pub fn checkbox_style(_theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let is_checked = matches!(
        status,
        checkbox::Status::Active { is_checked: true }
            | checkbox::Status::Hovered { is_checked: true }
            | checkbox::Status::Disabled { is_checked: true }
    );
    let is_hovered = matches!(status, checkbox::Status::Hovered { .. });

    checkbox::Style {
        background: Background::Color(if is_checked {
            ACCENT_BLUE
        } else if is_hovered {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            Color::from_rgb8(62, 62, 65)
        }),
        icon_color: Color::WHITE,
        border: Border {
            radius: 3.5.into(),
            width: if is_checked { 0.0 } else { 1.0 },
            color: Color::from_rgb8(110, 110, 115),
        },
        text_color: Some(TEXT_PRIMARY),
    }
}

pub fn primary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, text_color) = match status {
        button::Status::Disabled => (Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.35), TEXT_MUTED),
        button::Status::Hovered => (ACCENT_BLUE_HOVER, Color::WHITE),
        button::Status::Pressed => (Color::from_rgb(16.0 / 255.0, 108.0 / 255.0, 224.0 / 255.0), Color::WHITE),
        button::Status::Active => (ACCENT_BLUE, Color::WHITE),
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color,
        border: border::rounded(6),
        ..button::Style::default()
    }
}

pub fn secondary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => Color::from_rgba(1.0, 1.0, 1.0, 0.16),
        button::Status::Pressed => Color::from_rgba(1.0, 1.0, 1.0, 0.22),
        button::Status::Disabled => Color::from_rgba(1.0, 1.0, 1.0, 0.05),
        button::Status::Active => Color::from_rgba(1.0, 1.0, 1.0, 0.11),
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: if matches!(status, button::Status::Disabled) {
            TEXT_MUTED
        } else {
            TEXT_PRIMARY
        },
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: BORDER_SUBTLE,
        },
        ..button::Style::default()
    }
}

pub fn input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => ACCENT_BLUE,
        text_input::Status::Hovered => Color::from_rgba(1.0, 1.0, 1.0, 0.24),
        _ => BORDER_SUBTLE,
    };

    text_input::Style {
        background: Background::Color(INPUT_BG),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: border_color,
        },
        icon: TEXT_MUTED,
        placeholder: Color::from_rgb8(112, 112, 118),
        value: TEXT_PRIMARY,
        selection: Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.35),
    }
}

pub fn macos_progress_bar_style(_theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: Background::Color(PROGRESS_TRACK),
        bar: Background::Color(ACCENT_BLUE),
        border: border::rounded(999),
    }
}

pub fn card_container_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SURFACE_CARD)),
        border: Border {
            radius: 10.0.into(),
            width: 1.0,
            color: BORDER_SUBTLE,
        },
        ..container::Style::default()
    }
}

pub fn ide_editor_style(_theme: &Theme, _status: iced::widget::text_editor::Status) -> iced::widget::text_editor::Style {
    iced::widget::text_editor::Style {
        background: Background::Color(Color::from_rgb(28.0 / 255.0, 28.0 / 255.0, 31.0 / 255.0)),
        border: Border::default(),
        placeholder: TEXT_MUTED,
        value: TEXT_PRIMARY,
        selection: Color::from_rgba(26.0 / 255.0, 132.0 / 255.0, 1.0, 0.35),
    }
}


pub fn pick_list_style(_theme: &Theme, status: iced::widget::pick_list::Status) -> iced::widget::pick_list::Style {
    use iced::widget::pick_list::Status;

    let border_color = match status {
        Status::Hovered | Status::Opened { .. } => ACCENT_BLUE,
        Status::Active => BORDER_SUBTLE,
    };

    iced::widget::pick_list::Style {
        text_color: TEXT_PRIMARY,
        placeholder_color: TEXT_MUTED,
        handle_color: ACCENT_BLUE,
        background: Background::Color(INPUT_BG),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: border_color,
        },
    }
}

pub fn pick_list_menu_style(_theme: &Theme) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: Background::Color(Color::from_rgb(38.0 / 255.0, 38.0 / 255.0, 40.0 / 255.0)),
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: BORDER_SUBTLE,
        },
        text_color: TEXT_PRIMARY,
        selected_text_color: Color::WHITE,
        selected_background: Background::Color(ACCENT_BLUE),
        shadow: iced::Shadow::default(),
    }
}

