//! Xcode-like "Choose a template" & "Choose options for your new project" wizard views.

use crate::app::{Message, State, WizardStep};
use crate::templates::{PlatformTab, TemplateCategory, TemplateItem, TEMPLATES};
use crate::theme;
use crate::views::components::window_controls_bar;
use iced::border;
use iced::padding;
use iced::widget::{
    button, center, checkbox, column, container, pick_list, row, scrollable,
    space, svg, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length};

pub fn view(state: &State) -> Element<'_, Message> {
    let content = match state.wizard.step {
        WizardStep::SelectTemplate => view_select_template(state),
        WizardStep::ConfigureOptions => view_configure_options(state),
    };

    container(
        column![
            window_controls_bar(),
            center(content).height(Length::Fill),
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

fn view_select_template(state: &State) -> Element<'_, Message> {
    let top_title = text("Choose a template for your new project:")
        .size(13.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let mut tabs_row = row![].spacing(2).align_y(Alignment::Center);

    for tab in PlatformTab::ALL {
        let is_selected = state.wizard.selected_platform == tab;
        let tab_btn = button(
            text(tab.label())
                .size(12)
                .font(if is_selected {
                    theme::semibold_font()
                } else {
                    theme::system_ui_font()
                }),
        )
        .padding([4, 10])
        .style(move |_theme, status| {
            let bg = if is_selected {
                Some(Background::Color(theme::ACCENT_BLUE))
            } else {
                match status {
                    button::Status::Hovered => {
                        Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.08)))
                    }
                    _ => None,
                }
            };
            button::Style {
                background: bg,
                text_color: if is_selected {
                    Color::WHITE
                } else {
                    theme::TEXT_MUTED
                },
                border: border::rounded(6),
                ..button::Style::default()
            }
        })
        .on_press(Message::WizardPlatformTab(tab));

        tabs_row = tabs_row.push(tab_btn);
    }

    let filter_input = text_input("Filter", &state.wizard.template_filter)
        .padding([3, 8])
        .size(12)
        .width(130)
        .on_input(Message::WizardFilterChanged)
        .style(theme::input_style);

    let tabs_header = row![tabs_row, space().width(Length::Fill), filter_input]
        .align_y(Alignment::Center)
        .width(Length::Fill);

    let filtered: Vec<&TemplateItem> = TEMPLATES
        .iter()
        .filter(|item| {
            let matches_platform = item.platforms.contains(&state.wizard.selected_platform);
            let query = state.wizard.template_filter.trim().to_lowercase();
            let matches_query = query.is_empty()
                || item.name.to_lowercase().contains(&query)
                || item.id.to_lowercase().contains(&query);
            matches_platform && matches_query
        })
        .collect();

    let mut body_sections = column![].spacing(16);

    for category in [
        TemplateCategory::Application,
        TemplateCategory::FrameworkAndLibrary,
        TemplateCategory::Other,
    ] {
        let items_in_cat: Vec<&&TemplateItem> = filtered
            .iter()
            .filter(|i| i.category == category)
            .collect();

        if !items_in_cat.is_empty() {
            let section_title = text(category.title())
                .size(12)
                .font(theme::semibold_font())
                .color(theme::TEXT_MUTED);

            let mut grid_row = row![].spacing(16);

            for item in items_in_cat {
                let is_selected = state.wizard.selected_template_id == item.id;
                let item_card = view_template_card(item, is_selected);
                grid_row = grid_row.push(item_card);
            }

            let section_box = column![section_title, grid_row.wrap()].spacing(10);
            body_sections = body_sections.push(section_box);
        }
    }

    let scrollable_content = scrollable(body_sections.padding(padding::top(8).bottom(16).left(4).right(8)))
        .height(Length::Fill)
        .width(Length::Fill);

    let bottom_bar = row![
        button(text("Cancel").size(12.5))
            .padding([6, 16])
            .style(theme::secondary_button_style)
            .on_press(Message::WizardCancel),
        space().width(Length::Fill),
        button(
            text("Next")
                .size(12.5)
                .font(theme::semibold_font()),
        )
        .padding([6, 20])
        .style(theme::primary_button_style)
        .on_press(Message::WizardNext),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    column![
        top_title,
        tabs_header,
        scrollable_content,
        bottom_bar,
    ]
    .spacing(12)
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(20)
    .into()
}

fn view_template_card<'a>(item: &TemplateItem, is_selected: bool) -> Element<'a, Message> {
    let icon = svg(svg::Handle::from_memory(item.icon_bytes))
        .width(36)
        .height(36)
        .style(move |_theme, _status| svg::Style {
            // On blue background (selected) render icon white; at rest keep natural color.
            color: if is_selected { Some(Color::WHITE) } else { None },
        });

    let name = text(item.name)
        .size(11.5)
        .align_x(iced::alignment::Horizontal::Center)
        .color(if is_selected {
            Color::WHITE
        } else {
            theme::TEXT_PRIMARY
        });

    let card_content = column![icon, name]
        .spacing(8)
        .align_x(Alignment::Center)
        .width(96);

    button(card_content)
        .padding([10, 6])
        .style(move |_theme, status| {
            let bg = if is_selected {
                Some(Background::Color(theme::ACCENT_BLUE))
            } else {
                match status {
                    button::Status::Hovered => {
                        Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.07)))
                    }
                    _ => None,
                }
            };
            button::Style {
                background: bg,
                text_color: theme::TEXT_PRIMARY,
                border: Border {
                    radius: 8.0.into(),
                    width: if is_selected { 1.5 } else { 0.0 },
                    color: theme::ACCENT_BLUE_HOVER,
                },
                ..button::Style::default()
            }
        })
        .on_press(Message::WizardSelectTemplate(item.id))
        .into()
}

fn view_configure_options(state: &State) -> Element<'_, Message> {
    let top_title = text("Choose options for your new project:")
        .size(13.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY);

    let product_name_input = text_input("MyApp", &state.wizard.product_name)
        .padding([6, 8])
        .size(12.5)
        .width(320)
        .on_input(Message::WizardProductNameChanged)
        .style(theme::input_style);

    let team_picker = pick_list(
        &["None", "Personal Team", "Developer Account"][..],
        Some(state.wizard.team.as_str()),
        |val| Message::WizardTeamChanged(val.to_string()),
    )
    .padding([6, 8])
    .text_size(12.5)
    .width(320)
    .style(theme::pick_list_style)
    .menu_style(theme::pick_list_menu_style);

    let org_id_input = text_input("com.example", &state.wizard.organization_id)
        .padding([6, 8])
        .size(12.5)
        .width(320)
        .on_input(Message::WizardOrgIdChanged)
        .style(theme::input_style);

    let bundle_id = format!(
        "{}.{}",
        state.wizard.organization_id.trim(),
        if state.wizard.product_name.trim().is_empty() {
            "Product"
        } else {
            state.wizard.product_name.trim()
        }
    );
    let bundle_id_display = text(bundle_id)
        .size(12)
        .color(theme::TEXT_MUTED);

    let interface_picker = pick_list(
        &["SwiftUI", "Storyboard"][..],
        Some(state.wizard.interface.as_str()),
        |val| Message::WizardInterfaceChanged(val.to_string()),
    )
    .padding([6, 8])
    .text_size(12.5)
    .width(320)
    .style(theme::pick_list_style)
    .menu_style(theme::pick_list_menu_style);

    let language_picker = pick_list(
        &["Swift", "Objective-C"][..],
        Some(state.wizard.language.as_str()),
        |val| Message::WizardLanguageChanged(val.to_string()),
    )
    .padding([6, 8])
    .text_size(12.5)
    .width(320)
    .style(theme::pick_list_style)
    .menu_style(theme::pick_list_menu_style);

    let storage_picker = pick_list(
        &["None", "SwiftData", "Core Data"][..],
        Some(state.wizard.storage.as_str()),
        |val| Message::WizardStorageChanged(val.to_string()),
    )
    .padding([6, 8])
    .text_size(12.5)
    .width(320)
    .style(theme::pick_list_style)
    .menu_style(theme::pick_list_menu_style);

    let host_cloudkit = checkbox(state.wizard.host_in_cloudkit)
        .label("Host in CloudKit")
        .size(14)
        .text_size(12)
        .on_toggle(Message::WizardToggleCloudKit)
        .style(theme::checkbox_style);

    let include_tests = checkbox(state.wizard.include_tests)
        .label("Include Tests")
        .size(14)
        .text_size(12)
        .on_toggle(Message::WizardToggleTests)
        .style(theme::checkbox_style);

    let form_grid = column![
        form_row("Product Name:", product_name_input.into()),
        form_row("Team:", team_picker.into()),
        form_row("Organization Identifier:", org_id_input.into()),
        form_row("Bundle Identifier:", bundle_id_display.into()),
        form_row("Interface:", interface_picker.into()),
        form_row("Language:", language_picker.into()),
        form_row("Storage:", storage_picker.into()),
        form_row("", column![host_cloudkit, include_tests].spacing(6).into()),
    ]
    .spacing(12)
    .align_x(Alignment::Center);

    let bottom_bar = row![
        button(text("Cancel").size(12.5))
            .padding([6, 16])
            .style(theme::secondary_button_style)
            .on_press(Message::WizardCancel),
        space().width(Length::Fill),
        button(text("Previous").size(12.5))
            .padding([6, 16])
            .style(theme::secondary_button_style)
            .on_press(Message::WizardPrevious),
        button(
            text("Next")
                .size(12.5)
                .font(theme::semibold_font()),
        )
        .padding([6, 20])
        .style(theme::primary_button_style)
        .on_press(Message::WizardFinish),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    column![
        top_title,
        center(form_grid).height(Length::Fill),
        bottom_bar,
    ]
    .spacing(12)
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(20)
    .into()
}

fn form_row<'a>(label: &'static str, field: Element<'a, Message>) -> Element<'a, Message> {
    let lbl = text(label)
        .size(12.5)
        .font(theme::semibold_font())
        .color(theme::TEXT_PRIMARY)
        .width(180)
        .align_x(iced::alignment::Horizontal::Right);

    row![lbl, field]
        .spacing(14)
        .align_y(Alignment::Center)
        .into()
}
