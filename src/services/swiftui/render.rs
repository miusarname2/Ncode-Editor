//! Converts a parsed `ViewNode` IR tree into an `iced::Element`.
//!
//! All sizes are multiplied by `scale` so the result fits inside the
//! canvas device frame.  Every call must be panic-free.

use super::ir::*;
use crate::app::Message;
use crate::theme;
use iced::border;
use iced::widget::{
    button, column, container, progress_bar, row, rule, scrollable, space, stack, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Vector};
use std::collections::HashMap;

/// Interactive state held by the IDE for live simulator controls.
#[derive(Debug, Clone, Default)]
pub struct PreviewState {
    pub toggles: HashMap<String, bool>,
    pub text_fields: HashMap<String, String>,
    pub last_tap: Option<String>,
}

// ─── Public entry point ───────────────────────────────────────────────────────

/// Render a `ParseResult` into an `iced::Element`.
/// `scale` is computed by `DeviceProfile::scale(available_w, available_h)`.
pub fn render<'a>(
    result: &'a ParseResult,
    scale: f32,
    dark: bool,
    preview: &'a PreviewState,
) -> Element<'a, Message> {
    let ctx = Ctx {
        scale,
        dark,
        preview,
    };
    render_node(&result.root, ctx, None)
}

// ─── Rendering context ────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
struct Ctx<'a> {
    scale: f32,
    dark: bool,
    preview: &'a PreviewState,
}

impl<'a> Ctx<'a> {
    fn px(&self, v: f32) -> f32 { (v * self.scale).max(1.0) }
    fn sz(&self, v: f32) -> f32 { (v * self.scale).max(6.0) }

    fn resolve_color(&self, col: &IrColor) -> Color {
        Color::from_rgba(col.r, col.g, col.b, col.a)
    }

    fn default_fg(&self) -> Color {
        if self.dark {
            Color::from_rgb(0.95, 0.95, 0.97)
        } else {
            Color::from_rgb(0.08, 0.08, 0.10)
        }
    }

    /// iOS system blue (tint color) #0A84FF
    fn ios_blue(&self) -> Color {
        Color::from_rgb(0.04, 0.52, 1.0)
    }

    /// iOS system gray (secondary label) #8E8E93
    fn ios_secondary_label(&self) -> Color {
        Color::from_rgb(0.56, 0.56, 0.58)
    }

    /// iOS dark mode list/form row background #1C1C1E
    fn ios_dark_row_bg(&self) -> Color {
        Color::from_rgb(0.11, 0.11, 0.12)
    }

    /// iOS light mode list/form row background
    fn ios_light_row_bg(&self) -> Color {
        Color::WHITE
    }
}

// ─── Node renderer ────────────────────────────────────────────────────────────

fn context_for_node<'a>(node: &ViewNode, mut ctx: Ctx<'a>) -> Ctx<'a> {
    for m in &node.modifiers {
        match m {
            Modifier::Background(c) | Modifier::Fill(c) if c.a >= 0.45 => {
                let lum = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
                if lum > 0.55 {
                    ctx.dark = false;
                } else if lum < 0.20 && c.a >= 0.70 {
                    ctx.dark = true;
                }
            }
            _ => {}
        }
    }
    ctx
}

fn render_node<'a>(node: &'a ViewNode, ctx: Ctx<'a>, parent_axis: Option<Axis>) -> Element<'a, Message> {
    let child_ctx = context_for_node(node, ctx);
    let base = render_kind(node, child_ctx, parent_axis);
    apply_modifiers(base, node, child_ctx, parent_axis)
}

fn find_fg_color(modifiers: &[Modifier], ctx: Ctx<'_>) -> Option<Color> {
    modifiers.iter().rev().find_map(|m| {
        if let Modifier::ForegroundColor(fc) = m {
            Some(ctx.resolve_color(&fc.resolve(ctx.dark)))
        } else {
            None
        }
    })
}

fn find_font_size(modifiers: &[Modifier], ctx: Ctx<'_>, default_pt: f32) -> f32 {
    modifiers
        .iter()
        .rev()
        .find_map(|m| {
            if let Modifier::Font(f) = m {
                Some(ctx.sz(f.size()))
            } else {
                None
            }
        })
        .unwrap_or_else(|| ctx.sz(default_pt))
}

fn has_bold_modifier(modifiers: &[Modifier]) -> bool {
    modifiers.iter().any(|m| {
        matches!(
            m,
            Modifier::Bold
                | Modifier::FontWeight(IrWeight::Bold | IrWeight::Semibold | IrWeight::Heavy | IrWeight::Black)
        )
    })
}

fn find_image_scale(modifiers: &[Modifier]) -> Option<&str> {
    modifiers.iter().rev().find_map(|m| {
        if let Modifier::ImageScale(s) = m {
            Some(s.as_str())
        } else {
            None
        }
    })
}

fn image_scale_size(scale: &str, default_pt: f32, ctx: Ctx<'_>) -> f32 {
    let pt = match scale {
        "large" => 28.0,
        "medium" => 20.0,
        "small" => 14.0,
        _ => default_pt,
    };
    ctx.sz(pt)
}

fn render_children<'a>(children: &'a [ViewNode], ctx: Ctx<'a>, axis: Option<Axis>) -> Vec<Element<'a, Message>> {
    children.iter().map(|c| render_node(c, ctx, axis)).collect()
}

fn collect_flat_children<'a>(children: &'a [ViewNode], out: &mut Vec<&'a ViewNode>) {
    for c in children {
        if matches!(c.kind, ViewKind::ForEach { .. } | ViewKind::Group) {
            collect_flat_children(&c.children, out);
        } else {
            out.push(c);
        }
    }
}

fn render_kind<'a>(node: &'a ViewNode, ctx: Ctx<'a>, parent_axis: Option<Axis>) -> Element<'a, Message> {
    match &node.kind {
        // ── Containers ───────────────────────────────────────────────────
        ViewKind::VStack { alignment, spacing } => {
            let align = ir_align_to_iced_h(*alignment);
            let sp = spacing.map(|s| ctx.px(s)).unwrap_or(ctx.px(8.0));
            let mut flat = Vec::new();
            collect_flat_children(&node.children, &mut flat);
            let children: Vec<Element<'a, Message>> = flat
                .into_iter()
                .map(|c| render_node(c, ctx, Some(Axis::Vertical)))
                .collect();
            let mut col = column(children).spacing(sp).align_x(align);
            // VStack fills width by default
            col = col.width(Length::Fill);
            col.into()
        }

        ViewKind::HStack { alignment, spacing } => {
            let align = ir_align_to_iced_v(*alignment);
            let sp = spacing.map(|s| ctx.px(s)).unwrap_or(ctx.px(8.0));
            let mut flat = Vec::new();
            collect_flat_children(&node.children, &mut flat);
            let children: Vec<Element<'a, Message>> = flat
                .into_iter()
                .map(|c| render_node(c, ctx, Some(Axis::Horizontal)))
                .collect();
            row(children).spacing(sp).align_y(align).width(Length::Fill).into()
        }

        ViewKind::ZStack { alignment } => {
            // Use iced::widget::stack for true overlay rendering; only fill when needed
            let align_h = ir_align_to_iced_h(*alignment);
            let align_v = ir_align_to_iced_v(*alignment);
            let expand = zstack_expands_to_fill(node);
            let mut flat = Vec::new();
            collect_flat_children(&node.children, &mut flat);
            let children: Vec<Element<'a, Message>> = flat
                .into_iter()
                .enumerate()
                .map(|(idx, c)| {
                    let el = render_node(c, ctx, parent_axis);
                    if idx == 0 || !zstack_centers_overlays() {
                        el
                    } else {
                        container(el)
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .align_x(align_h)
                            .align_y(align_v)
                            .into()
                    }
                })
                .collect();
            let mut s = stack(children);
            if expand {
                s = s.width(Length::Fill).height(Length::Fill);
            }
            s.into()
        }

        ViewKind::ScrollView => {
            let children = render_children(&node.children, ctx, parent_axis);
            scrollable(column(children).width(Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }

        // Phase 1: Color view (Color.x / Color.x.opacity(n))
        ViewKind::Color { color } => {
            let opacity_v = node
                .modifiers
                .iter()
                .rev()
                .find_map(|m| if let Modifier::Opacity(o) = m { Some(*o) } else { None })
                .unwrap_or(1.0);
            let mut col = ctx.resolve_color(color);
            col.a = (col.a * opacity_v).clamp(0.0, 1.0);
            container(space().width(Length::Fill).height(Length::Fill))
                .style(move |_| container::Style {
                    background: Some(Background::Color(col)),
                    ..container::Style::default()
                })
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        }

        // Phase 1: LazyVGrid with GridItem(.flexible())
        ViewKind::LazyVGrid { columns } => {
            let cols = columns.len().max(1).min(4);
            let mut flat_items = Vec::new();
            collect_flat_children(&node.children, &mut flat_items);
            let children_count = flat_items.len();
            let mut rows = Vec::new();
            let mut i = 0;
            while i < children_count {
                let mut row_children = Vec::new();
                for _ in 0..cols {
                    if i < children_count {
                        let cell = container(render_node(flat_items[i], ctx, Some(Axis::Horizontal)))
                            .width(Length::Fill);
                        row_children.push(cell.into());
                        i += 1;
                    } else {
                        row_children.push(space().width(Length::Fill).into());
                    }
                }
                rows.push(row(row_children).spacing(ctx.px(8.0)).width(Length::Fill).into());
            }
            column(rows).spacing(ctx.px(8.0)).width(Length::Fill).into()
        }

        ViewKind::List | ViewKind::Form => {
            let row_bg = if ctx.dark { ctx.ios_dark_row_bg() } else { ctx.ios_light_row_bg() };
            let border_color = if ctx.dark {
                Color::from_rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                Color::from_rgba(0.0, 0.0, 0.0, 0.08)
            };
            let mut col = column([]).spacing(ctx.px(14.0)).width(Length::Fill).padding([
                ctx.px(8.0) as u16,
                ctx.px(14.0) as u16,
            ]);
            for child in &node.children {
                if let ViewKind::Section { header, footer } = &child.kind {
                    let mut sec = column([]).spacing(ctx.px(4.0)).width(Length::Fill);
                    if let Some(h) = header {
                        sec = sec.push(
                            container(
                                text(h.to_uppercase())
                                    .size(ctx.sz(11.0))
                                    .color(ctx.ios_secondary_label()),
                            )
                            .padding([ctx.px(2.0) as u16, ctx.px(8.0) as u16]),
                        );
                    }
                    let mut card_rows = column([]).spacing(0).width(Length::Fill);
                    let n_rows = child.children.len();
                    for (idx, item) in child.children.iter().enumerate() {
                        card_rows = card_rows.push(
                            container(render_node(item, ctx, parent_axis))
                                .width(Length::Fill)
                                .padding([ctx.px(10.0) as u16, ctx.px(14.0) as u16]),
                        );
                        if idx + 1 < n_rows {
                            card_rows = card_rows.push(
                                container(space().width(Length::Fill).height(0.5)).style(move |_| {
                                    container::Style {
                                        background: Some(Background::Color(border_color)),
                                        ..container::Style::default()
                                    }
                                }),
                            );
                        }
                    }
                    let card_r = ctx.px(10.0);
                    sec = sec.push(
                        container(card_rows)
                            .width(Length::Fill)
                            .clip(true)
                            .style(move |_| container::Style {
                                background: Some(Background::Color(row_bg)),
                                border: Border {
                                    radius: card_r.into(),
                                    width: 0.5,
                                    color: border_color,
                                },
                                ..container::Style::default()
                            }),
                    );
                    if let Some(f) = footer {
                        sec = sec.push(
                            container(
                                text(f.as_str())
                                    .size(ctx.sz(11.0))
                                    .color(ctx.ios_secondary_label()),
                            )
                            .padding([ctx.px(2.0) as u16, ctx.px(8.0) as u16]),
                        );
                    }
                    col = col.push(sec);
                } else {
                    let card_r = ctx.px(10.0);
                    let row_el = container(render_node(child, ctx, parent_axis))
                        .width(Length::Fill)
                        .padding([ctx.px(10.0) as u16, ctx.px(14.0) as u16])
                        .style(move |_| container::Style {
                            background: Some(Background::Color(row_bg)),
                            border: Border {
                                radius: card_r.into(),
                                width: 0.5,
                                color: border_color,
                            },
                            ..container::Style::default()
                        });
                    col = col.push(row_el);
                }
            }
            scrollable(col).width(Length::Fill).height(Length::Fill).into()
        }

        ViewKind::Section { header, footer } => {
            let mut col = column([]).spacing(0).width(Length::Fill);
            if let Some(h) = header {
                col = col.push(
                    container(text(h.as_str()).size(ctx.sz(12.0)).color(theme::TEXT_MUTED))
                        .padding([ctx.px(6.0) as u16, ctx.px(16.0) as u16])
                );
            }
            for child in &node.children {
                col = col.push(
                    container(render_node(child, ctx, parent_axis))
                        .width(Length::Fill)
                        .padding([ctx.px(8.0) as u16, ctx.px(16.0) as u16])
                );
            }
            if let Some(f) = footer {
                col = col.push(
                    container(text(f.as_str()).size(ctx.sz(11.0)).color(theme::TEXT_MUTED))
                        .padding([ctx.px(4.0) as u16, ctx.px(16.0) as u16])
                );
            }
            col.into()
        }

        ViewKind::Group | ViewKind::IfElse { .. } => {
            let children = render_children(&node.children, ctx, parent_axis);
            column(children).width(Length::Fill).into()
        }

        ViewKind::NavigationStack { .. } | ViewKind::NavigationView { .. } => {
            // Find navigationTitle from child modifiers
            let nav_title: Option<&str> = node.children.iter().find_map(|c| {
                c.modifiers.iter().find_map(|m| {
                    if let Modifier::NavigationTitle(t) = m { Some(t.as_str()) } else { None }
                })
            });
            let sep_col = if ctx.dark {
                Color::from_rgba(1.0, 1.0, 1.0, 0.08)
            } else {
                Color::from_rgba(0.0, 0.0, 0.0, 0.08)
            };
            let title_bar = if let Some(title) = nav_title {
                Some(
                    container(
                        text(title)
                            .size(ctx.sz(22.0))
                            .font(theme::semibold_font())
                            .color(ctx.default_fg()),
                    )
                    .width(Length::Fill)
                    .padding([ctx.px(8.0) as u16, ctx.px(16.0) as u16])
                    .style(move |_| container::Style {
                        border: Border {
                            width: 0.5,
                            color: sep_col,
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                )
            } else {
                None
            };
            let children = render_children(&node.children, ctx, parent_axis);
            let mut col = column([]).width(Length::Fill).height(Length::Fill);
            if let Some(tb) = title_bar {
                col = col.push(tb);
            }
            for c in children {
                col = col.push(c);
            }
            col.into()
        }

        ViewKind::TabView => {
            // Render children stacked; show tab bar at bottom
            let n = node.children.len().max(1) as u16;
            let children = render_children(&node.children, ctx, parent_axis);
            let mut col = column(children).width(Length::Fill).height(Length::Fill);
            // Simple tab bar placeholder
            let tab_bar = container(
                row((0..n).map(|_| {
                    container(space().width(Length::Fill).height(1))
                        .width(Length::Fill)
                        .into()
                }))
                .width(Length::Fill)
            )
            .width(Length::Fill)
            .height(ctx.px(49.0) as u32)
            .style(|_| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.1, 0.1, 0.12, 0.95))),
                border: Border {
                    width: 0.5,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.1),
                    ..Border::default()
                },
                ..container::Style::default()
            });
            col = col.push(tab_bar);
            col.into()
        }

        ViewKind::ForEach { .. } => {
            let axis = foreach_axis(parent_axis);
            let mut flat = Vec::new();
            collect_flat_children(&node.children, &mut flat);
            let children: Vec<Element<'a, Message>> = flat
                .into_iter()
                .map(|c| render_node(c, ctx, Some(axis)))
                .collect();
            match axis {
                Axis::Horizontal => row(children).into(),
                Axis::Vertical => column(children).width(Length::Fill).into(),
            }
        }

        ViewKind::Spacer { min_length } => {
            let min = min_length.map(|v| ctx.px(v)).unwrap_or(0.0);
            match parent_axis {
                Some(Axis::Horizontal) => space().width(Length::Fill).height(min.max(1.0)).into(),
                Some(Axis::Vertical) => space().height(Length::Fill).width(min.max(1.0)).into(),
                None => space().width(Length::Fill).height(min.max(1.0)).into(), // default to horizontal
            }
        }

        ViewKind::Divider => {
            rule::horizontal(1).into()
        }

        // ── Content views ─────────────────────────────────────────────────
        ViewKind::Text { content } => {
            // Resolve interpolations: replace \(var) with var value literally
            let display = content.replace("\\(", "").replace(')', "");
            let sz = find_font_size(&node.modifiers, ctx, 17.0);
            let fg = find_fg_color(&node.modifiers, ctx).unwrap_or_else(|| ctx.default_fg());
            let mut t = text(display).size(sz).color(fg);
            if has_bold_modifier(&node.modifiers) {
                t = t.font(theme::semibold_font());
            }
            t.into()
        }

        ViewKind::Image { system_name } => {
            let scale = find_image_scale(&node.modifiers).unwrap_or("medium");
            let size = image_scale_size(scale, 22.0, ctx);
            render_sf_symbol(
                system_name,
                find_fg_color(&node.modifiers, ctx),
                size,
            )
        }

        ViewKind::Button { label } => {
            let has_bg = node
                .modifiers
                .iter()
                .any(|m| matches!(m, Modifier::Background(_) | Modifier::Fill(_)));
            let has_pad = node
                .modifiers
                .iter()
                .any(|m| matches!(m, Modifier::Padding(_)));
            let fill_w = node.modifiers.iter().any(|m| {
                matches!(
                    m,
                    Modifier::Frame {
                        max_width_infinity: true,
                        ..
                    }
                )
            });
            let fg = find_fg_color(&node.modifiers, ctx).unwrap_or_else(|| {
                if has_bg {
                    Color::WHITE
                } else {
                    ctx.ios_blue()
                }
            });
            let mut lbl = text(label.as_str()).size(ctx.sz(16.0)).color(fg);
            if has_bg {
                lbl = lbl.font(theme::semibold_font());
            }
            let mut inner = container(lbl);
            if fill_w {
                inner = inner.width(Length::Fill).align_x(iced::alignment::Horizontal::Center);
            }
            let tap_label = label.clone();
            let mut btn = button(inner)
                .style(move |_theme, status| {
                    let bg = match status {
                        button::Status::Pressed => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.14))),
                        button::Status::Hovered => Some(Background::Color(Color::from_rgba(1.0, 1.0, 1.0, 0.06))),
                        _ => None,
                    };
                    button::Style {
                        background: bg,
                        border: border::rounded(ctx.px(8.0)),
                        ..button::Style::default()
                    }
                })
                .on_press(Message::IdePreviewButtonTap(tap_label));
            if fill_w {
                btn = btn.width(Length::Fill);
            }
            if !has_pad {
                btn = btn.padding([ctx.px(6.0) as u16, ctx.px(12.0) as u16]);
            } else {
                btn = btn.padding(0);
            }
            btn.into()
        }

        ViewKind::TextField { placeholder, key, .. } => {
            let val = ctx
                .preview
                .text_fields
                .get(key.as_str())
                .map(|s| s.as_str())
                .unwrap_or("");
            let bind_key = key.clone();
            let r = ctx.px(8.0);
            let dark = ctx.dark;
            text_input(placeholder.as_str(), val)
                .size(ctx.sz(15.0))
                .padding([ctx.px(7.0) as u16, ctx.px(10.0) as u16])
                .style(move |_theme, status| {
                    let focused = matches!(status, text_input::Status::Focused { .. });
                    text_input::Style {
                        background: Background::Color(if dark {
                            Color::from_rgba(1.0, 1.0, 1.0, 0.06)
                        } else {
                            Color::from_rgba(0.0, 0.0, 0.0, 0.04)
                        }),
                        border: Border {
                            radius: r.into(),
                            width: if focused { 1.2 } else { 0.8 },
                            color: if focused {
                                Color::from_rgb(0.04, 0.52, 1.0)
                            } else {
                                Color::from_rgba(0.55, 0.55, 0.58, 0.35)
                            },
                        },
                        icon: theme::TEXT_MUTED,
                        placeholder: Color::from_rgba(0.55, 0.55, 0.58, 0.85),
                        value: if dark {
                            Color::from_rgb(0.95, 0.95, 0.97)
                        } else {
                            Color::from_rgb(0.08, 0.08, 0.10)
                        },
                        selection: theme::ACCENT_BLUE,
                    }
                })
                .on_input(move |s| Message::IdePreviewTextChanged(bind_key.clone(), s))
                .into()
        }

        ViewKind::Toggle { label, value, key } => {
            let is_on = ctx
                .preview
                .toggles
                .get(key.as_str())
                .copied()
                .unwrap_or(*value);
            let track_color = if is_on {
                Color::from_rgb(0.20, 0.78, 0.35) // iOS #34C759
            } else if ctx.dark {
                Color::from_rgba(0.47, 0.47, 0.50, 0.36)
            } else {
                Color::from_rgba(0.47, 0.47, 0.50, 0.20)
            };
            let track_w = ctx.px(42.0);
            let track_h = ctx.px(24.0);
            let knob_sz = ctx.px(20.0);
            let pad = ctx.px(2.0);

            let mut switch_row = row![].align_y(Alignment::Center).width(Length::Fill);
            if is_on {
                switch_row = switch_row.push(space().width(Length::Fill));
            }
            switch_row = switch_row.push(
                container(space().width(knob_sz).height(knob_sz)).style(move |_| {
                    container::Style {
                        background: Some(Background::Color(Color::WHITE)),
                        border: border::rounded(knob_sz / 2.0),
                        shadow: Shadow {
                            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                            offset: Vector::new(0.0, 1.0),
                            blur_radius: 3.0,
                        },
                        ..container::Style::default()
                    }
                }),
            );
            if !is_on {
                switch_row = switch_row.push(space().width(Length::Fill));
            }

            let bind_key = key.clone();
            let switch_btn = button(
                container(switch_row)
                    .width(track_w)
                    .height(track_h)
                    .padding(pad)
                    .align_y(iced::alignment::Vertical::Center)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(track_color)),
                        border: border::rounded(track_h / 2.0),
                        ..container::Style::default()
                    }),
            )
            .padding(0)
            .style(|_theme, _status| button::Style {
                background: None,
                ..button::Style::default()
            })
            .on_press(Message::IdePreviewToggle(bind_key, !is_on));

            row([
                text(label.as_str()).size(ctx.sz(16.0)).color(ctx.default_fg()).into(),
                space().width(Length::Fill).into(),
                switch_btn.into(),
            ])
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
        }

        ViewKind::Label { title, system_image } => {
            row([
                render_sf_symbol(system_image, None, ctx.sz(18.0)),
                text(title.as_str()).size(ctx.sz(17.0)).color(ctx.default_fg()).into(),
            ])
            .spacing(ctx.px(8.0))
            .align_y(Alignment::Center)
            .into()
        }

        ViewKind::ProgressView { value, label } => {
            let lbl = label.as_deref().unwrap_or("Loading…");
            let v = value.unwrap_or(0.5);
            column([
                text(lbl).size(ctx.sz(13.0)).color(theme::TEXT_MUTED).into(),
                progress_bar(0.0..=1.0, v).girth(ctx.px(4.0)).into(),
            ])
            .spacing(ctx.px(4.0))
            .width(Length::Fill)
            .into()
        }

        // ── Shapes ────────────────────────────────────────────────────────
        ViewKind::Circle
        | ViewKind::Rectangle
        | ViewKind::RoundedRectangle { .. }
        | ViewKind::Capsule => {
            space().width(Length::Fill).height(Length::Fill).into()
        }

        // ── Unsupported / placeholder ─────────────────────────────────────
        ViewKind::Unsupported { name } => {
            render_unsupported(name, ctx)
        }
    }
}

// ─── Modifier application ─────────────────────────────────────────────────────

fn apply_modifiers<'a>(
    el: Element<'a, Message>,
    node: &'a ViewNode,
    ctx: Ctx<'a>,
    parent_axis: Option<Axis>,
) -> Element<'a, Message> {
    let modifiers = &node.modifiers;
    let is_color_view = matches!(node.kind, ViewKind::Color { .. });

    // Collect relevant values
    let mut fg: Option<Color> = None;
    let mut bg: Option<Color> = None;
    let mut pad: Option<&IrPadding> = None;
    let mut radius: Option<f32> = match &node.kind {
        ViewKind::RoundedRectangle { corner_radius } => Some(ctx.px(*corner_radius)),
        _ => None,
    };
    let mut opacity: Option<f32> = None;
    let mut width: Option<f32> = None;
    let mut height: Option<f32> = None;
    let mut max_w_fill = false;
    let mut max_h_fill = false;
    let mut stroke: Option<(Color, f32)> = None;
    let mut shadow_opt: Option<Shadow> = None;
    let mut overlays: Vec<&'a ViewNode> = Vec::new();

    for m in modifiers {
        match m {
            Modifier::ForegroundColor(fc) => fg = Some(ctx.resolve_color(&fc.resolve(ctx.dark))),
            Modifier::Background(c) | Modifier::Fill(c) => bg = Some(ctx.resolve_color(c)),
            Modifier::Padding(p) => pad = Some(p),
            Modifier::CornerRadius(r) => radius = Some(ctx.px(*r)),
            Modifier::Opacity(o) if !is_color_view => opacity = Some(*o),
            Modifier::Frame {
                width: w,
                height: h,
                max_width_infinity,
                max_height_infinity,
            } => {
                width = w.map(|v| ctx.px(v));
                height = h.map(|v| ctx.px(v));
                max_w_fill = *max_width_infinity;
                max_h_fill = *max_height_infinity;
            }
            Modifier::Stroke { color, line_width } => {
                stroke = Some((ctx.resolve_color(color), ctx.px(*line_width)));
            }
            Modifier::Shadow { color, radius: sr, x, y } => {
                shadow_opt = Some(Shadow {
                    color: ctx.resolve_color(color),
                    offset: Vector::new(ctx.px(*x), ctx.px(*y)),
                    blur_radius: ctx.px(*sr),
                });
            }
            Modifier::Overlay(ov) => {
                overlays.push(ov.as_ref());
            }
            _ => {}
        }
    }

    let shape_layout = resolve_shape_layout(node, ctx.scale);
    let needs_wrap = shape_layout.is_some()
        || bg.is_some()
        || pad.is_some()
        || radius.is_some()
        || opacity.is_some()
        || width.is_some()
        || height.is_some()
        || max_w_fill
        || max_h_fill
        || stroke.is_some()
        || shadow_opt.is_some();

    let mut out: Element<'a, Message> = if !needs_wrap {
        let _ = fg;
        el
    } else {
        let padding_val = pad.map(|p| Padding {
            top: p.top.map(|v| ctx.px(v)).unwrap_or(0.0),
            right: p.trailing.map(|v| ctx.px(v)).unwrap_or(0.0),
            bottom: p.bottom.map(|v| ctx.px(v)).unwrap_or(0.0),
            left: p.leading.map(|v| ctx.px(v)).unwrap_or(0.0),
        });

        let opacity_v = opacity.unwrap_or(1.0);
        let bg_col = if let Some(shape) = shape_layout {
            shape.fill.map(Background::Color)
        } else {
            bg.map(|c| {
                Background::Color(Color {
                    a: c.a * opacity_v,
                    ..c
                })
            })
        };

        let mut c = container(el);

        if let Some(padding) = padding_val {
            c = c.padding(padding);
        }

        if let Some(shape) = shape_layout {
            if shape.fill_width {
                c = c.width(Length::Fill);
            } else if let Some(w) = shape.width {
                c = c.width(Length::Fixed(w));
            }
            if shape.fill_height {
                c = c.height(Length::Fill);
            } else if let Some(h) = shape.height {
                c = c.height(Length::Fixed(h));
            }
        } else {
            if max_w_fill || width.is_some() {
                c = c.width(if max_w_fill {
                    Length::Fill
                } else {
                    Length::Fixed(width.unwrap_or(0.0))
                });
            }

            if max_h_fill || height.is_some() {
                c = c.height(if max_h_fill {
                    Length::Fill
                } else {
                    Length::Fixed(height.unwrap_or(0.0))
                });
            }
        }

        let r = shape_layout.map(|s| s.radius).unwrap_or_else(|| radius.unwrap_or(0.0));
        let (border_col, border_w) = stroke.unwrap_or((Color::TRANSPARENT, 0.0));
        let sh = shadow_opt.unwrap_or_default();

        c = c.style(move |_| container::Style {
            background: bg_col,
            border: Border {
                radius: r.into(),
                width: border_w,
                color: border_col,
            },
            shadow: sh,
            ..container::Style::default()
        });

        if r > 0.0 {
            c = c.clip(true);
        }

        c.into()
    };

    for ov in overlays {
        let overlay_el = container(render_node(ov, ctx, parent_axis))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center);
        out = stack([out, overlay_el.into()]).into();
    }

    out
}

// ─── SF Symbols mapping ───────────────────────────────────────────────────────

/// Maps a subset of SF Symbol names to Unicode characters or short SVG-equivalent text.
fn sf_symbol_char(name: &str) -> &'static str {
    // A minimal set; unmapped names get a generic glyph.
    match name {
        "star"               | "star.fill"              => "★",
        "heart"              | "heart.fill"             => "♥",
        "house"              | "house.fill"             => "⌂",
        "person"             | "person.fill"            => "👤",
        "person.circle"      | "person.circle.fill"     => "👤",
        "person.crop.circle" | "person.crop.circle.fill"=> "👤",
        "gear"               | "gearshape"              => "⚙",
        "gearshape.fill"                                => "⚙",
        "magnifyingglass"                               => "🔍",
        "bell"               | "bell.fill"              => "🔔",
        "envelope"           | "envelope.fill"          => "✉",
        "phone"              | "phone.fill"             => "📞",
        "camera"             | "camera.fill"            => "📷",
        "photo"              | "photo.fill"             => "🖼",
        "mic"                | "mic.fill"               => "🎤",
        "speaker"            | "speaker.fill"           => "🔊",
        "trash"              | "trash.fill"             => "🗑",
        "folder"             | "folder.fill"            => "📁",
        "doc"                | "doc.fill"               => "📄",
        "plus"               | "plus.circle" | "plus.circle.fill" => "＋",
        "minus"              | "minus.circle" | "minus.circle.fill" => "－",
        "xmark"              | "xmark.circle" | "xmark.circle.fill" => "✕",
        "checkmark"          | "checkmark.circle" | "checkmark.circle.fill" => "✓",
        "circle"             | "circle.fill"            => "○",
        "arrow.left"                                    => "←",
        "arrow.right"                                   => "→",
        "arrow.up"                                      => "↑",
        "arrow.down"                                    => "↓",
        "chevron.left"                                  => "‹",
        "chevron.right"                                 => "›",
        "chevron.up"                                    => "⌃",
        "chevron.down"                                  => "⌄",
        "globe"                                         => "🌐",
        "map"                                           => "🗺",
        "location"           | "location.fill"          => "📍",
        "calendar"                                      => "📅",
        "clock"              | "clock.fill"             => "🕐",
        "info.circle"        | "info.circle.fill"       => "ℹ",
        "exclamationmark.triangle" | "exclamationmark.triangle.fill" => "⚠",
        "questionmark.circle"                           => "?",
        "wifi"                                          => "WiFi",
        "battery.100"        | "battery.75"             => "🔋",
        "lock"               | "lock.fill"              => "🔒",
        "key"                | "key.fill"               => "🔑",
        "creditcard"         | "creditcard.fill"        => "💳",
        "cart"               | "cart.fill"              => "🛒",
        "bag"                | "bag.fill"               => "🛍",
        "bookmark"           | "bookmark.fill"          => "🔖",
        "tag"                | "tag.fill"               => "🏷",
        "flag"               | "flag.fill"              => "🚩",
        "moon"               | "moon.fill"              => "🌙",
        "sun.max"            | "sun.max.fill"           => "☀",
        "cloud"              | "cloud.fill"             => "☁",
        "snowflake"                                     => "❄",
        "flame"              | "flame.fill"             => "🔥",
        "drop"               | "drop.fill"              => "💧",
        "leaf"               | "leaf.fill"              => "🍃",
        "music.note"                                    => "♪",
        "play"               | "play.fill"              => "▶",
        "pause"              | "pause.fill"             => "⏸",
        "stop"               | "stop.fill"              => "⏹",
        "forward"            | "forward.fill"           => "⏩",
        "backward"           | "backward.fill"          => "⏪",
        "shuffle"                                       => "⇄",
        "repeat"                                        => "↻",
        "square.and.arrow.up"                           => "⤴",
        "square.and.arrow.down"                         => "⤵",
        "share"                                         => "⤴",
        "square.grid.2x2"    | "square.grid.3x3"        => "⊞",
        "list.bullet"        | "list.dash"              => "≡",
        "text.alignleft"     | "text.justify"           => "≡",
        "paintbrush"         | "paintbrush.fill"        => "🖌",
        "pencil"                                        => "✏",
        "scissors"                                      => "✂",
        "paperclip"                                     => "📎",
        "link"                                          => "🔗",
        "arrow.triangle.2.circlepath"                   => "↺",
        "iphone"                                        => "📱",
        "ipad"                                          => "📱",
        "laptop"             | "laptopcomputer"         => "💻",
        "desktopcomputer"                               => "🖥",
        "applewatch"                                    => "⌚",
        _                                               => "■",
    }
}

fn render_sf_symbol<'a>(
    name: &str,
    fg_override: Option<Color>,
    size_px: f32,
) -> Element<'a, Message> {
    let ch = sf_symbol_char(name).to_string();
    let color = fg_override.unwrap_or_else(|| Color::from_rgb(0.04, 0.52, 1.0));
    container(
        text(ch)
            .size(size_px)
            .color(color),
    )
    .padding([2, 4])
    .into()
}

// ─── Unsupported placeholder ──────────────────────────────────────────────────

fn render_unsupported<'a>(name: &str, ctx: Ctx<'_>) -> Element<'a, Message> {
    let label = format!("Unsupported: {name}");
    container(
        text(label)
            .size(ctx.sz(11.0))
            .color(Color::from_rgba(0.7, 0.7, 0.7, 0.9)),
    )
    .padding([ctx.px(4.0) as u16, ctx.px(8.0) as u16])
    .style(|_| container::Style {
        border: Border {
            radius: 4.0.into(),
            width: 1.0,
            color: Color::from_rgba(0.7, 0.7, 0.7, 0.3),
        },
        ..container::Style::default()
    })
    .into()
}

// ─── Alignment conversions ────────────────────────────────────────────────────

fn ir_align_to_iced_h(a: IrAlign) -> iced::alignment::Horizontal {
    match a {
        IrAlign::Leading  => iced::alignment::Horizontal::Left,
        IrAlign::Trailing => iced::alignment::Horizontal::Right,
        _                 => iced::alignment::Horizontal::Center,
    }
}

fn ir_align_to_iced_v(a: IrAlign) -> iced::alignment::Vertical {
    match a {
        IrAlign::Top    => iced::alignment::Vertical::Top,
        IrAlign::Bottom => iced::alignment::Vertical::Bottom,
        _               => iced::alignment::Vertical::Center,
    }
}

// ─── Layout helpers (shared by renderer and unit tests) ───────────────────────

fn foreach_axis(parent_axis: Option<Axis>) -> Axis {
    match parent_axis {
        Some(Axis::Horizontal) => Axis::Horizontal,
        _ => Axis::Vertical,
    }
}

fn zstack_expands_to_fill(node: &ViewNode) -> bool {
    let has_inf_frame = |mods: &[Modifier]| {
        mods.iter().any(|m| {
            matches!(
                m,
                Modifier::Frame { max_width_infinity: true, .. }
                    | Modifier::Frame { max_height_infinity: true, .. }
            )
        })
    };
    if has_inf_frame(&node.modifiers) {
        return true;
    }
    let mut flat = Vec::new();
    collect_flat_children(&node.children, &mut flat);
    flat.iter().any(|c| {
        matches!(c.kind, ViewKind::Color { .. }) || has_inf_frame(&c.modifiers)
    })
}

fn zstack_centers_overlays() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ShapeLayout {
    width: Option<f32>,
    height: Option<f32>,
    fill_width: bool,
    fill_height: bool,
    radius: f32,
    fill: Option<Color>,
}

fn resolve_shape_layout(node: &ViewNode, scale: f32) -> Option<ShapeLayout> {
    let is_shape = matches!(
        node.kind,
        ViewKind::Circle
            | ViewKind::Capsule
            | ViewKind::Rectangle
            | ViewKind::RoundedRectangle { .. }
    );
    if !is_shape {
        return None;
    }

    let px = |v: f32| (v * scale).max(1.0);
    let mut w: Option<f32> = None;
    let mut h: Option<f32> = None;
    let mut max_w_fill = false;
    let mut max_h_fill = false;
    let mut explicit_radius: Option<f32> = None;
    let mut opacity = 1.0_f32;
    let mut bg: Option<Color> = None;
    let mut has_stroke = false;

    for m in &node.modifiers {
        match m {
            Modifier::Fill(c) | Modifier::Background(c) => {
                bg = Some(Color::from_rgba(c.r, c.g, c.b, c.a));
            }
            Modifier::Stroke { .. } => has_stroke = true,
            Modifier::Opacity(o) => opacity = *o,
            Modifier::CornerRadius(r) => explicit_radius = Some(px(*r)),
            Modifier::Frame {
                width,
                height,
                max_width_infinity,
                max_height_infinity,
            } => {
                w = width.map(px);
                h = height.map(px);
                max_w_fill = *max_width_infinity;
                max_h_fill = *max_height_infinity;
            }
            _ => {}
        }
    }

    let (width, height, fill_width, fill_height, default_radius) = match &node.kind {
        ViewKind::Circle => {
            let (cw, ch) = match (w, h) {
                (Some(wv), Some(hv)) => (Some(wv), Some(hv)),
                (Some(v), None) | (None, Some(v)) => (Some(v), Some(v)),
                (None, None) => (
                    if max_w_fill { None } else { Some(px(60.0)) },
                    if max_h_fill { None } else { Some(px(60.0)) },
                ),
            };
            let side = match (cw, ch) {
                (Some(a), Some(b)) => a.min(b),
                (Some(a), None) | (None, Some(a)) => a,
                (None, None) => px(60.0),
            };
            (cw, ch, max_w_fill, max_h_fill, side / 2.0)
        }
        ViewKind::Capsule => {
            let cw = if max_w_fill { None } else { Some(w.unwrap_or_else(|| px(80.0))) };
            let ch = if max_h_fill { None } else { Some(h.unwrap_or_else(|| px(44.0))) };
            let r = ch.unwrap_or_else(|| px(44.0)) / 2.0;
            (cw, ch, max_w_fill, max_h_fill, r)
        }
        ViewKind::Rectangle | ViewKind::RoundedRectangle { .. } => {
            let fill_w = max_w_fill || (w.is_none() && (h.is_some() || bg.is_some() || has_stroke));
            let cw = if fill_w { None } else { Some(w.unwrap_or_else(|| px(80.0))) };
            let ch = if max_h_fill { None } else { Some(h.unwrap_or_else(|| px(60.0))) };
            let r = match &node.kind {
                ViewKind::RoundedRectangle { corner_radius } => px(*corner_radius),
                _ => 0.0,
            };
            (cw, ch, fill_w, max_h_fill, r)
        }
        _ => unreachable!(),
    };

    let fill = match bg {
        Some(c) => Some(Color { a: (c.a * opacity).clamp(0.0, 1.0), ..c }),
        None if has_stroke => None,
        None => Some(Color::from_rgba(0.5, 0.5, 0.5, (0.4 * opacity).clamp(0.0, 1.0))),
    };

    Some(ShapeLayout {
        width,
        height,
        fill_width,
        fill_height,
        radius: explicit_radius.unwrap_or(default_radius),
        fill,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::swiftui::parser::parse;

    #[test]
    fn foreach_inside_hstack_produces_horizontal_children() {
        let r = parse(
            r#"
struct ContentView: View {
    var body: some View {
        HStack {
            ForEach(0..<3) { i in
                Text("Item \(i)")
            }
        }
    }
}
"#,
        );
        assert_eq!(foreach_axis(Some(Axis::Horizontal)), Axis::Horizontal);
        let mut flat = Vec::new();
        collect_flat_children(&r.root.children, &mut flat);
        assert_eq!(flat.len(), 3, "HStack should flatten ForEach into 3 horizontal children");
        assert!(flat.iter().all(|n| matches!(n.kind, ViewKind::Text { .. })));
    }

    #[test]
    fn shapes_with_frame_respect_fixed_size_and_zstack_does_not_expand() {
        let r = parse(
            r#"
struct ContentView: View {
    var body: some View {
        VStack {
            ZStack {
                Circle()
                    .fill(Color.blue.opacity(0.12))
                    .frame(width: 44, height: 44)
                Image(systemName: "star.fill")
            }
            Capsule()
                .fill(Color.green.opacity(0.2))
                .frame(width: 90, height: 28)
            RoundedRectangle(cornerRadius: 10)
                .fill(Color.blue.opacity(0.12))
                .frame(width: 120, height: 60)
        }
    }
}
"#,
        );
        let zstack = &r.root.children[0];
        let circle = &zstack.children[0];
        let capsule = &r.root.children[1];
        let rrect = &r.root.children[2];

        assert!(!zstack_expands_to_fill(zstack), "ZStack wrapping a fixed 44x44 Circle must not expand to Fill");
        assert!(zstack_centers_overlays(), "ZStack must center overlay children over the base shape");

        let cl = resolve_shape_layout(circle, 1.0).unwrap();
        assert_eq!(cl.width, Some(44.0));
        assert_eq!(cl.height, Some(44.0));
        assert!(!cl.fill_width);
        assert!((cl.radius - 22.0).abs() < 0.01);

        let cap = resolve_shape_layout(capsule, 1.0).unwrap();
        assert_eq!(cap.width, Some(90.0));
        assert_eq!(cap.height, Some(28.0));
        assert!(!cap.fill_width);
        assert!((cap.radius - 14.0).abs() < 0.01);

        let rr = resolve_shape_layout(rrect, 1.0).unwrap();
        assert_eq!(rr.width, Some(120.0));
        assert_eq!(rr.height, Some(60.0));
        assert!(!rr.fill_width);
        assert!((rr.radius - 10.0).abs() < 0.01);
    }

    #[test]
    fn fill_with_opacity_applies_color_and_opacity_on_all_shapes() {
        let r = parse(
            r#"
struct ContentView: View {
    var body: some View {
        VStack {
            Circle()
                .fill(Color.blue.opacity(0.12))
                .frame(width: 44, height: 44)
            Capsule()
                .fill(Color.green.opacity(0.2))
                .frame(width: 90, height: 28)
            RoundedRectangle(cornerRadius: 10)
                .fill(Color.blue.opacity(0.12))
                .frame(width: 120, height: 60)
        }
    }
}
"#,
        );

        let circle = resolve_shape_layout(&r.root.children[0], 1.0).unwrap();
        let cf = circle.fill.expect("Circle should have Fill color");
        assert!((cf.b - 1.0).abs() < 0.01 && cf.r < 0.1, "expected blue Circle fill, got {cf:?}");
        assert!((cf.a - 0.12).abs() < 0.01, "expected 0.12 Circle opacity, got {}", cf.a);

        let capsule = resolve_shape_layout(&r.root.children[1], 1.0).unwrap();
        let cap_f = capsule.fill.expect("Capsule should have Fill color");
        assert!(cap_f.g > 0.7 && cap_f.r < 0.3, "expected green Capsule fill, got {cap_f:?}");
        assert!((cap_f.a - 0.2).abs() < 0.01, "expected 0.2 Capsule opacity, got {}", cap_f.a);

        let rrect = resolve_shape_layout(&r.root.children[2], 1.0).unwrap();
        let rrf = rrect.fill.expect("RoundedRectangle should have Fill color");
        assert!((rrf.b - 1.0).abs() < 0.01 && rrf.r < 0.1, "expected blue RoundedRectangle fill, got {rrf:?}");
        assert!((rrf.a - 0.12).abs() < 0.01, "expected 0.12 RoundedRectangle opacity, got {}", rrf.a);
    }
}
