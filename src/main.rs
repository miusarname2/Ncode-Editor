//! Ncode entry point and window configuration.

mod app;
mod assets;
mod services;
mod templates;
mod theme;
mod views;

use iced::{window, Color, Size, Theme};

fn main() -> iced::Result {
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

    iced::application(app::State::default, app::update, app::view)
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
