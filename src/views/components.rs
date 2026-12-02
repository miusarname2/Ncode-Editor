//! Shared UI building blocks (window controls, action rows, empty states).

use crate::app::Message;
use crate::theme;
use iced::widget::{button, center, column, container, mouse_area, row, space, svg, text};
use iced::{Alignment, Element, Length};

pub fn window_controls_bar<'a>() -> Element<'a, Message> {
    container(
        row![
            mouse_area(space().width(Length::Fill).height(20))
                .on_press(Message::DragWindow),
            window_control_button("−", Message::MinimizeWindow),
            window_control_button("×", Message::CloseWindow),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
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

/// Reusable empty-state widget: icon (muted), bold title 13 px, muted subtitle 11.5 px,
/// and an optional compact action button (secondary style, height 22).
///
/// Pass `None` for `action` when no button is needed.
pub fn empty_state<'a>(
    icon_bytes: &'static [u8],
    title: &'static str,
    subtitle: &'static str,
    action: Option<(&'static str, Message)>,
) -> Element<'a, Message> {
    let icon = svg(svg::Handle::from_memory(icon_bytes))
        .width(28)
        .height(28)
        .style(|_theme, _status| iced::widget::svg::Style {
            color: Some(theme::TEXT_MUTED),
        });

    let mut col = column![
        icon,
        text(title)
            .size(13)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        text(subtitle)
            .size(11.5)
            .color(theme::TEXT_MUTED)
            .align_x(iced::alignment::Horizontal::Center)
            .width(220),
    ]
    .spacing(8)
    .align_x(Alignment::Center);

    if let Some((btn_label, msg)) = action {
        col = col.push(
            button(
                text(btn_label)
                    .size(11.5)
                    .font(theme::semibold_font())
                    .color(theme::TEXT_PRIMARY),
            )
            .padding([4, 12])
            .height(22)
            .style(theme::secondary_button_style)
            .on_press(msg),
        );
    }

    center(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
