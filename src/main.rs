//! Ncode entry point and window configuration.

mod app;
mod assets;
mod services;
mod templates;
mod theme;
mod views;

use iced::{window, Color, Size, Theme};

fn main() -> iced::Result {
    // On Linux (especially VMs or X11 without DRI3 / float16 shader support), wgpu can
    // panic during shader module validation (`SHADER_FLOAT16_IN_FLOAT32`). Default to
    // iced's CPU `tiny-skia` backend unless the user explicitly overrides `ICED_BACKEND`.
    #[cfg(target_os = "linux")]
    if std::env::var_os("ICED_BACKEND").is_none() {
        // SAFETY: called at process startup before spawning threads or initializing iced.
        unsafe {
            std::env::set_var("ICED_BACKEND", "tiny-skia");
        }
    }

    #[cfg_attr(not(target_os = "windows"), allow(unused_mut))]
    let mut window_settings = window::Settings {
        size: Size::new(960.0, 600.0),
        min_size: Some(Size::new(800.0, 480.0)),
        position: window::Position::Centered,
        resizable: true,
        decorations: false,
        transparent: true,
        icon: assets::ncode_window_icon(),
        ..window::Settings::default()
    };

    #[cfg(target_os = "windows")]
    {
        window_settings.platform_specific.corner_preference =
            window::settings::platform::CornerPreference::Round;
        window_settings.platform_specific.undecorated_shadow = true;
    }

    iced::application(app::boot, app::update, app::view)
        .title(app::title)
        .subscription(app::subscription)
        .default_font(theme::system_ui_font())
        .window(window_settings)
        .theme(Theme::Dark)
        .style(|_state, _theme| iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: theme::TEXT_PRIMARY,
        })
        .run()
}
