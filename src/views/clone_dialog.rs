//! macOS / Xcode-inspired "Clone Git Repository" sheet with progress bar.

use crate::app::{CloneStatus, Message, State};
use crate::assets;
use crate::theme;
use crate::views::components::window_controls_bar;
use iced::border;
use iced::widget::{
    button, center, column, container, progress_bar, row, space, svg, text,
    text_input,
};
use iced::{Alignment, Background, Border, Element, Length};

pub fn view(state: &State) -> Element<'_, Message> {
    let is_cloning = matches!(state.clone_form.status, CloneStatus::Cloning { .. });

    let header = row![
        svg(svg::Handle::from_memory(assets::ICON_GIT_REPO_SVG))
            .width(44)
            .height(44),
        column![
            text("Clone a Git Repository")
                .size(19)
                .font(theme::semibold_font())
                .color(theme::TEXT_PRIMARY),
            text("Enter a GitHub repository URL and select or create a destination folder.")
                .size(12.5)
                .color(theme::TEXT_MUTED),
        ]
        .spacing(3),
    ]
    .spacing(14)
    .align_y(Alignment::Center);

    let url_input = text_input(
        "https://github.com/user/repository.git",
        &state.clone_form.url,
    )
    .padding([8, 10])
    .size(13)
    .style(theme::input_style);

    let url_input = if is_cloning {
        url_input
    } else {
        url_input.on_input(Message::CloneUrlChanged)
    };

    let url_field = column![
        text("Repository URL")
            .size(12)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        url_input,
    ]
    .spacing(6);

    let folder_name_input = text_input("repository-name", &state.clone_form.folder_name)
        .padding([8, 10])
        .size(13)
        .style(theme::input_style);

    let folder_name_input = if is_cloning {
        folder_name_input
    } else {
        folder_name_input.on_input(Message::CloneFolderNameChanged)
    };

    let parent_path_text = state.clone_form.parent_dir.display().to_string();
    let parent_input = text_input("Destination parent folder", &parent_path_text)
        .padding([8, 10])
        .size(13)
        .style(theme::input_style);

    let parent_input = if is_cloning {
        parent_input
    } else {
        parent_input.on_input(Message::CloneParentDirChanged)
    };

    let choose_btn = button(text("Choose...").size(12.5))
        .padding([8, 14])
        .style(theme::secondary_button_style);
    let choose_btn = if is_cloning {
        choose_btn
    } else {
        choose_btn.on_press(Message::PickCloneDestination)
    };

    let destination_field = column![
        text("Destination")
            .size(12)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
        row![parent_input.width(Length::Fill), choose_btn]
            .spacing(8)
            .align_y(Alignment::Center),
        text("Folder Name (created automatically if it does not exist)")
            .size(11.5)
            .color(theme::TEXT_MUTED),
        folder_name_input,
    ]
    .spacing(6);

    let target_preview = state.clone_form.target_path();
    let preview_row = text(format!("Clone into: {}", target_preview.display()))
        .size(11.5)
        .color(theme::TEXT_MUTED);

    let progress_section: Element<'_, Message> = match &state.clone_form.status {
        CloneStatus::Idle => space().height(0).into(),
        CloneStatus::Cloning { percent, stage } => {
            let pct_display = format!("{:.0}%", percent);
            container(
                column![
                    row![
                        text(stage)
                            .size(12)
                            .font(theme::semibold_font())
                            .color(theme::TEXT_PRIMARY),
                        space().width(Length::Fill),
                        text(pct_display).size(12).color(theme::TEXT_MUTED),
                    ]
                    .align_y(Alignment::Center),
                    progress_bar(0.0..=100.0, *percent)
                        .girth(7)
                        .style(theme::macos_progress_bar_style),
                ]
                .spacing(8),
            )
            .padding([12, 14])
            .width(Length::Fill)
            .style(theme::card_container_style)
            .into()
        }
        CloneStatus::Completed(path) => container(
            column![
                row![
                    text("Repository cloned successfully")
                        .size(12.5)
                        .font(theme::semibold_font())
                        .color(theme::SUCCESS_GREEN),
                    space().width(Length::Fill),
                    text("100%").size(12).color(theme::TEXT_MUTED),
                ],
                progress_bar(0.0..=100.0, 100.0)
                    .girth(7)
                    .style(theme::macos_progress_bar_style),
                text(format!("Saved to {}", path.display()))
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(7),
        )
        .padding([12, 14])
        .width(Length::Fill)
        .style(theme::card_container_style)
        .into(),
        CloneStatus::Failed(err) => container(
            column![
                text("Clone Failed")
                    .size(12.5)
                    .font(theme::semibold_font())
                    .color(theme::ERROR_RED),
                text(err).size(12).color(theme::TEXT_PRIMARY),
            ]
            .spacing(4),
        )
        .padding([12, 14])
        .width(Length::Fill)
        .style(theme::card_container_style)
        .into(),
    };

    let footer_buttons: Element<'_, Message> = match &state.clone_form.status {
        CloneStatus::Cloning { .. } => row![
            space().width(Length::Fill),
            button(text("Cancel").size(13))
                .padding([7, 18])
                .style(theme::secondary_button_style)
                .on_press(Message::CancelClone),
        ]
        .into(),
        CloneStatus::Completed(_) => row![
            space().width(Length::Fill),
            button(
                text("Done")
                    .size(13)
                    .font(theme::semibold_font()),
            )
            .padding([7, 22])
            .style(theme::primary_button_style)
            .on_press(Message::BackToWelcome),
        ]
        .into(),
        CloneStatus::Idle | CloneStatus::Failed(_) => {
            let can_clone = state.clone_form.is_valid();
            let clone_btn = button(
                text("Clone")
                    .size(13)
                    .font(theme::semibold_font()),
            )
            .padding([7, 22])
            .style(theme::primary_button_style);

            let clone_btn = if can_clone {
                clone_btn.on_press(Message::StartClone)
            } else {
                clone_btn
            };

            row![
                space().width(Length::Fill),
                button(text("Cancel").size(13))
                    .padding([7, 18])
                    .style(theme::secondary_button_style)
                    .on_press(Message::BackToWelcome),
                clone_btn,
            ]
            .spacing(10)
            .into()
        }
    };

    let sheet = container(
        column![
            header,
            url_field,
            destination_field,
            preview_row,
            progress_section,
            footer_buttons,
        ]
        .spacing(14),
    )
    .max_width(640)
    .width(Length::Fill)
    .padding(24);

    container(
        column![
            window_controls_bar(),
            center(sheet).height(Length::Fill),
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(theme::LEFT_BG)),
        border: Border {
            radius: border::radius(theme::WINDOW_RADIUS),
            width: 1.0,
            color: theme::BORDER_SUBTLE,
        },
        ..container::Style::default()
    })
    .into()
}
