//! Xcode 15/16-inspired Clone Repository browser + Verifying/Cloning modal sheets.

use crate::app::{CloneStatus, Message, State};
use crate::assets;
use crate::theme;
use crate::views::components::window_controls_bar;
use iced::border;
use iced::padding;
use iced::widget::{
    button, center, column, container, progress_bar, row, scrollable, space, stack, svg, text,
    text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Vector};

const XCODE_BLUE: Color = Color::from_rgb(10.0 / 255.0, 108.0 / 255.0, 232.0 / 255.0);

pub fn view(state: &State) -> Element<'_, Message> {
    let is_busy = matches!(
        state.clone_form.status,
        CloneStatus::Verifying { .. }
            | CloneStatus::PickingFolder
            | CloneStatus::Cloning { .. }
    );

    // Top bar: Search / Repository URL pill + Window controls
    let search_input = text_input(
        "Search or enter repository URL",
        &state.clone_form.url,
    )
    .size(13)
    .padding([5, 6])
    .style(|_theme, _status| text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: theme::TEXT_MUTED,
        placeholder: Color::from_rgb(122.0 / 255.0, 126.0 / 255.0, 136.0 / 255.0),
        value: theme::TEXT_PRIMARY,
        selection: theme::ACCENT_BLUE,
    });

    let search_input = if is_busy {
        search_input
    } else {
        search_input.on_input(Message::CloneUrlChanged)
    };

    let mut search_pill_row = row![
        svg(svg::Handle::from_memory(assets::ICON_NAV_SEARCH_SVG))
            .width(13)
            .height(13)
            .style(|_theme, _status| svg::Style {
                color: Some(theme::TEXT_MUTED),
            }),
        search_input,
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if !state.clone_form.url.is_empty() && !is_busy {
        search_pill_row = search_pill_row.push(
            button(text("✕").size(11).color(theme::TEXT_MUTED))
                .padding([2, 6])
                .style(theme::action_row_style)
                .on_press(Message::CloneUrlChanged(String::new())),
        );
    }

    let search_bar_pill = container(search_pill_row)
        .width(440)
        .padding([2, 10])
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.10),
            },
            ..container::Style::default()
        });

    let top_header = container(
        row![
            space().width(90),
            space().width(Length::Fill),
            search_bar_pill,
            space().width(Length::Fill),
            window_controls_bar(),
        ]
        .align_y(Alignment::Center)
        .padding(padding::top(10).bottom(10).left(14).right(14)),
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(34.0 / 255.0, 35.0 / 255.0, 38.0 / 255.0))),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.07),
            ..Border::default()
        },
        ..container::Style::default()
    });

    // Column Headers: Name | Last Updated | Owner
    let table_header = container(
        row![
            row![
                text("Name")
                    .size(12)
                    .font(theme::semibold_font())
                    .color(theme::TEXT_PRIMARY),
                space().width(Length::Fill),
                text("⌵").size(11).color(theme::TEXT_MUTED),
            ]
            .width(Length::FillPortion(50))
            .padding(padding::right(12)),
            text("Last Updated")
                .size(12)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED)
                .width(Length::FillPortion(26)),
            text("Owner")
                .size(12)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED)
                .width(Length::FillPortion(24)),
        ]
        .align_y(Alignment::Center)
        .padding([6, 16]),
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.06),
            ..Border::default()
        },
        ..container::Style::default()
    });

    // GitHub Account Header + Connect Inline Bar
    let account_label = if state.clone_form.github_username.is_empty() {
        "GitHub Account (Not Connected)".to_string()
    } else {
        format!("{} (GitHub)", state.clone_form.github_username)
    };

    let connect_btn_label = if state.clone_form.github_username.is_empty() {
        "Connect GitHub..."
    } else {
        "Switch Account"
    };

    let account_row = row![
        text(account_label)
            .size(12.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_MUTED),
        space().width(Length::Fill),
        button(
            text(connect_btn_label)
                .size(11.5)
                .color(theme::ACCENT_BLUE),
        )
        .padding([3, 8])
        .style(theme::action_row_style)
        .on_press(Message::CloneToggleGitHubConnect),
    ]
    .align_y(Alignment::Center)
    .padding(padding::top(10).bottom(6).left(16).right(16));

    let mut list_col = column![account_row].spacing(2);

    if state.clone_form.show_github_connect || state.clone_form.github_repos.is_empty() {
        let gh_input = text_input("GitHub username (e.g. apple, swiftlang)", &state.clone_form.github_input)
            .size(12.5)
            .padding([6, 10])
            .style(theme::input_style)
            .on_input(Message::CloneGitHubUsernameChanged)
            .on_submit(Message::CloneFetchGitHubRepos);

        let load_btn = button(
            text(if state.clone_form.github_loading { "Loading..." } else { "Load Repositories" })
                .size(12)
                .font(theme::semibold_font())
                .color(Color::WHITE),
        )
        .padding([6, 14])
        .style(theme::primary_button_style)
        .on_press(Message::CloneFetchGitHubRepos);

        list_col = list_col.push(
            container(
                row![gh_input.width(Length::Fill), load_btn]
                    .spacing(8)
                    .align_y(Alignment::Center),
            )
            .padding([6, 16]),
        );
    }

    if let Some(ref err) = state.clone_form.github_error {
        list_col = list_col.push(
            container(text(err).size(12).color(theme::ERROR_RED)).padding([4, 16]),
        );
    }

    // Repo list filtered by search query (unless user typed a full URL)
    let filter_text = state.clone_form.url.trim().to_lowercase();
    let is_url_query = filter_text.contains("://") || filter_text.starts_with("git@");

    if state.clone_form.github_repos.is_empty() && !state.clone_form.github_loading {
        list_col = list_col.push(
            container(
                text("Connect a GitHub account above to browse your repositories, or paste any Git repository URL in the search bar.")
                    .size(12.5)
                    .color(theme::TEXT_MUTED),
            )
            .padding([18, 16]),
        );
    } else {
        for (idx, repo) in state.clone_form.github_repos.iter().enumerate() {
            if !is_url_query && !filter_text.is_empty() && !repo.name.to_lowercase().contains(&filter_text) {
                continue;
            }
            let is_selected = state.clone_form.selected_repo_idx == Some(idx);
            let row_btn = button(
                row![
                    row![
                        svg(svg::Handle::from_memory(assets::ICON_GENERIC_DOC_SVG))
                            .width(15)
                            .height(15),
                        text(&repo.name)
                            .size(12.5)
                            .color(if is_selected { Color::WHITE } else { theme::TEXT_PRIMARY }),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::FillPortion(50)),
                    text(&repo.updated_at)
                        .size(12)
                        .color(if is_selected { Color::WHITE } else { theme::TEXT_MUTED })
                        .width(Length::FillPortion(26)),
                    text(&repo.owner)
                        .size(12)
                        .color(if is_selected { Color::WHITE } else { theme::TEXT_MUTED })
                        .width(Length::FillPortion(24)),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 16])
            .style(move |_theme, status| {
                let bg = if is_selected {
                    Some(Background::Color(XCODE_BLUE))
                } else if matches!(status, button::Status::Hovered) {
                    Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.05)))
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
            .on_press(Message::CloneSelectRepo(idx));

            list_col = list_col.push(container(row_btn).padding(padding::left(6).right(6)));
        }
    }

    // Error banner if git clone failed
    let error_banner: Element<'_, Message> = match &state.clone_form.status {
        CloneStatus::Failed(err) => container(
            row![
                text(format!("Clone failed: {err}"))
                    .size(12)
                    .color(theme::ERROR_RED),
                space().width(Length::Fill),
                button(text("Dismiss").size(11.5).color(theme::TEXT_MUTED))
                    .padding([3, 8])
                    .style(theme::action_row_style)
                    .on_press(Message::CancelClone),
            ]
            .align_y(Alignment::Center),
        )
        .padding([8, 16])
        .width(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(235.0 / 255.0, 87.0 / 255.0, 87.0 / 255.0, 0.12))),
            ..container::Style::default()
        })
        .into(),
        _ => space().height(0).into(),
    };

    // Bottom Footer: Done & Clone
    let can_clone = state.clone_form.is_valid() && !is_busy;

    let done_btn = button(
        text("Done")
            .size(12.5)
            .font(theme::semibold_font())
            .color(theme::TEXT_PRIMARY),
    )
    .padding([6, 18])
    .style(theme::secondary_button_style)
    .on_press(Message::BackToWelcome);

    let clone_btn = button(
        text("Clone")
            .size(12.5)
            .font(theme::semibold_font())
            .color(if can_clone { Color::WHITE } else { theme::TEXT_MUTED }),
    )
    .padding([6, 20])
    .style(if can_clone {
        theme::primary_button_style
    } else {
        theme::secondary_button_style
    });
    let clone_btn = if can_clone {
        clone_btn.on_press(Message::StartClone)
    } else {
        clone_btn
    };

    let footer = container(
        row![
            space().width(Length::Fill),
            done_btn,
            clone_btn,
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .padding([10, 16]),
    )
    .width(Length::Fill)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(32.0 / 255.0, 33.0 / 255.0, 36.0 / 255.0))),
        border: Border {
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.07),
            ..Border::default()
        },
        ..container::Style::default()
    });

    let main_sheet = container(
        column![
            top_header,
            table_header,
            scrollable(list_col).height(Length::Fill),
            error_banner,
            footer,
        ]
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .clip(true)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgb(28.0 / 255.0, 29.0 / 255.0, 32.0 / 255.0))),
        border: Border {
            radius: border::radius(theme::WINDOW_RADIUS),
            width: 1.0,
            color: theme::BORDER_SUBTLE,
        },
        ..container::Style::default()
    });

    let mut root_stack = stack![main_sheet];

    match &state.clone_form.status {
        CloneStatus::Verifying { repo_name, phase } => {
            root_stack = root_stack.push(view_progress_modal(
                format!("Verifying \"{}\"", repo_name),
                "Preparing to clone...".into(),
                *phase,
                true,
            ));
        }
        CloneStatus::Cloning { repo_name, percent, stage } => {
            root_stack = root_stack.push(view_progress_modal(
                format!("Cloning \"{}\"", repo_name),
                stage.clone(),
                *percent,
                false,
            ));
        }
        _ => {}
    }

    root_stack.into()
}

fn view_progress_modal<'a>(
    title: String,
    subtitle: String,
    progress_val: f32,
    is_verifying: bool,
) -> Element<'a, Message> {
    // Animated sliding bar during Verifying, or real progress bar during Cloning
    let bar_widget: Element<'a, Message> = if is_verifying {
        let offset = ((progress_val / 100.0) * 240.0).min(240.0);
        container(
            row![
                space().width(offset),
                container(space().width(90).height(6)).style(|_theme| container::Style {
                    background: Some(Background::Color(theme::ACCENT_BLUE)),
                    border: border::rounded(3),
                    ..container::Style::default()
                }),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(6)
        .clip(true)
        .style(|_theme| container::Style {
            background: Some(Background::Color(theme::PROGRESS_TRACK)),
            border: border::rounded(3),
            ..container::Style::default()
        })
        .into()
    } else {
        progress_bar(0.0..=100.0, progress_val)
            .girth(6)
            .style(theme::macos_progress_bar_style)
            .into()
    };

    let modal_card = container(
        column![
            row![
                svg(svg::Handle::from_memory(assets::NCODE_LOGO_SVG))
                    .width(46)
                    .height(46),
                column![
                    text(title)
                        .size(13.5)
                        .font(theme::semibold_font())
                        .color(theme::TEXT_PRIMARY),
                    text(subtitle)
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                    space().height(4),
                    bar_widget,
                ]
                .spacing(4)
                .width(Length::Fill),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
            row![
                space().width(Length::Fill),
                button(
                    text("Cancel")
                        .size(12)
                        .font(theme::semibold_font())
                        .color(theme::TEXT_PRIMARY),
                )
                .padding([5, 16])
                .style(theme::secondary_button_style)
                .on_press(Message::CancelClone),
            ],
        ]
        .spacing(14)
        .padding([18, 20]),
    )
    .width(440)
    .style(|_theme| container::Style {
        background: Some(Background::Color(Color::from_rgba(36.0 / 255.0, 38.0 / 255.0, 44.0 / 255.0, 0.96))),
        border: Border {
            radius: 14.0.into(),
            width: 1.0,
            color: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.65),
            offset: Vector::new(0.0, 10.0),
            blur_radius: 28.0,
        },
        ..container::Style::default()
    });

    container(center(modal_card).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.45))),
            ..container::Style::default()
        })
        .into()
}
