//! Shared UI building blocks (window controls, action rows).

use crate::app::Message;
use crate::theme;
use iced::widget::{button, center, column, container, row, svg, text};
use iced::{Alignment, Element, Length};

pub fn window_controls_bar<'a>() -> Element<'a, Message> {
    container(
        row![
            window_control_button("×", Message::CloseWindow),
            window_control_button("−", Message::MinimizeWindow),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .into()
}

fn window_control_button<'a>(
    label: &'static str,
    on_press: Message,
) -> Element<'a, Message> {
    button(center(text(label).size(13)).width(20).height(20))
        .padding(0)
        .style(theme::window_control_style)
        .on_press(on_press)
        .into()
}

pub fn action_row<'a>(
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
            .size(13.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        text(subtitle).size(11.5).color(theme::TEXT_MUTED),
    ]
    .spacing(2);

    let content = row![icon, labels]
        .spacing(14)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    button(content)
        .width(Length::Fill)
        .padding([6, 10])
        .style(theme::action_row_style)
        .on_press(on_press)
        .into()
}
