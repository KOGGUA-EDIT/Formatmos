//! Formatmos-specific Material 3 components.
//!
//! These build on [`crate::ui::widgets`] (buttons, chips, cards, progress) and
//! add the pieces the converter shell needs: an expanded navigation rail item,
//! filled text fields, option grids, setting rows, the drop zone, status
//! pills and the app mark.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Rect, Response, RichText, Sense,
    Stroke, StrokeKind, UiBuilder, Vec2,
};

use crate::fonts;
use crate::ui::widgets::{self, card, font_bold, paint_icon, shape, space, state_layer, Icon};
use crate::ui::Palette;

/// A pill-shaped navigation destination for the expanded rail.
///
/// 48 dp tall, icon at 16 dp, label at 52 dp; the selected item owns a
/// `secondary_container` pill and an optional count badge.
pub fn nav_item(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    label: &str,
    selected: bool,
    badge: Option<usize>,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 48.0), Sense::click());
    let radius = shape::pill();
    let (fill, content, label_color) = if selected {
        (
            palette.secondary_container,
            palette.on_secondary_container,
            palette.on_secondary_container,
        )
    } else {
        (
            Color32::TRANSPARENT,
            palette.on_surface_variant,
            palette.on_surface_variant,
        )
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, fill);
    widgets::StateLayer::paint(ui, rect, radius, content, &response);

    paint_icon(
        &painter,
        icon,
        Rect::from_center_size(
            egui::pos2(rect.left() + 26.0, rect.center().y),
            Vec2::splat(20.0),
        ),
        content,
    );
    painter.text(
        egui::pos2(rect.left() + 52.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font_bold(14.0),
        label_color,
    );

    if let Some(count) = badge.filter(|n| *n > 0) {
        let text = if count > 99 {
            "99+".to_owned()
        } else {
            count.to_string()
        };
        let galley = painter.layout_no_wrap(text.clone(), font_bold(11.0), palette.on_primary);
        let badge_w = (galley.size().x + 12.0).max(20.0);
        let badge_rect = Rect::from_center_size(
            egui::pos2(rect.right() - 20.0 - badge_w / 2.0, rect.center().y),
            Vec2::new(badge_w, 20.0),
        );
        painter.rect_filled(badge_rect, shape::pill(), palette.primary);
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            text,
            font_bold(11.0),
            palette.on_primary,
        );
    }

    if response.has_focus() {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(2.0_f32, palette.primary),
            StrokeKind::Inside,
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

/// A section caption inside the rail or a settings page.
pub fn section_label(ui: &mut egui::Ui, palette: &Palette, text: &str) {
    ui.add_space(space::MD);
    ui.label(
        RichText::new(text)
            .font(font_bold(11.0))
            .color(palette.on_surface_variant),
    );
    ui.add_space(space::XS);
}

/// An M3 outlined text field: 40 dp desktop height, 4 dp radius, 1 dp outline / 2 dp primary focus.
pub fn text_field(
    ui: &mut egui::Ui,
    palette: &Palette,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let fill = if focused {
        palette.surface_container_highest
    } else {
        palette.surface_container_high
    };
    let radius = shape::radius(shape::XS);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, fill);
    let stroke = if focused {
        Stroke::new(2.0_f32, palette.primary)
    } else {
        Stroke::new(1.0_f32, palette.outline)
    };
    painter.rect_stroke(rect, radius, stroke, StrokeKind::Inside);

    let inner = rect.shrink2(Vec2::new(12.0, 0.0));
    let response = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.add(
                    egui::TextEdit::singleline(text)
                        .id(id)
                        .frame(false)
                        .hint_text(hint)
                        .font(egui::TextStyle::Body)
                        .desired_width(inner.width()),
                )
            },
        )
        .inner;
    response
}

/// A single-line outlined field with a leading icon, used for paths.
pub fn path_field(
    ui: &mut egui::Ui,
    palette: &Palette,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let painter = ui.painter().clone();
    let fill = if focused {
        palette.surface_container_highest
    } else {
        palette.surface_container_high
    };
    let radius = shape::radius(shape::XS);
    painter.rect_filled(rect, radius, fill);
    let stroke = if focused {
        Stroke::new(2.0_f32, palette.primary)
    } else {
        Stroke::new(1.0_f32, palette.outline)
    };
    painter.rect_stroke(rect, radius, stroke, StrokeKind::Inside);
    paint_icon(
        &painter,
        Icon::Folder,
        Rect::from_center_size(
            egui::pos2(rect.left() + 20.0, rect.center().y),
            Vec2::splat(18.0),
        ),
        palette.on_surface_variant,
    );

    let inner = Rect::from_min_max(
        egui::pos2(rect.left() + 38.0, rect.top()),
        egui::pos2(rect.right() - 12.0, rect.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.add(
                egui::TextEdit::singleline(text)
                    .id(id)
                    .frame(false)
                    .hint_text(hint)
                    .font(egui::TextStyle::Body)
                    .desired_width(inner.width()),
            )
        },
    )
    .inner
}

/// A grid of selectable pills, the Expressive replacement for segmented
/// controls with more than four options.
///
/// Returns `true` when the selection changed.
pub fn option_grid(
    ui: &mut egui::Ui,
    palette: &Palette,
    id_salt: impl std::hash::Hash + Copy,
    options: &[&str],
    selected: &mut usize,
    columns: usize,
) -> bool {
    let columns = columns.max(1);
    let gap = 8.0;
    let total = ui.available_width();
    let cell_w = ((total - gap * (columns as f32 - 1.0)) / columns as f32).floor();
    let mut changed = false;

    let rows = options.len().div_ceil(columns);
    for row in 0..rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for col in 0..columns {
                let index = row * columns + col;
                let Some(label) = options.get(index) else {
                    break;
                };
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(cell_w, 40.0), Sense::click());
                let is_selected = *selected == index;
                let radius = shape::radius(12);
                let fill = if is_selected {
                    palette.secondary_container
                } else {
                    palette.surface_container_high
                };
                let content = if is_selected {
                    palette.on_secondary_container
                } else {
                    palette.on_surface_variant
                };
                let painter = ui.painter().clone();
                painter.rect_filled(rect, radius, fill);
                widgets::StateLayer::paint(ui, rect, radius, content, &response);
                if response.has_focus() {
                    painter.rect_stroke(
                        rect,
                        radius,
                        Stroke::new(2.0_f32, palette.primary),
                        StrokeKind::Inside,
                    );
                }
                if is_selected {
                    paint_icon(
                        &painter,
                        Icon::Check,
                        Rect::from_center_size(
                            egui::pos2(rect.left() + 16.0, rect.center().y),
                            Vec2::splat(16.0),
                        ),
                        content,
                    );
                    painter.text(
                        egui::pos2(rect.left() + 30.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        *label,
                        font_bold(12.0),
                        content,
                    );
                } else {
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        *label,
                        font_bold(12.0),
                        content,
                    );
                }
                if response.clicked() && !is_selected {
                    eprintln!("[click] {label} rect={rect:?}");
                    *selected = index;
                    changed = true;
                    ui.ctx().request_repaint();
                }
                if response.clicked() && !is_selected {
                    *selected = index;
                    changed = true;
                    ui.ctx().request_repaint();
                }
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::RadioButton,
                        true,
                        is_selected,
                        *label,
                    )
                });
            }
        });
        let _ = id_salt;
        if row + 1 < rows {
            ui.add_space(8.0);
        }
    }
    changed
}

/// A settings row: title + supporting line on the left, a switch on the
/// right. Clicking the whole row toggles it.
pub fn switch_row(
    ui: &mut egui::Ui,
    palette: &Palette,
    title: &str,
    subtitle: &str,
    value: &mut bool,
) -> Response {
    let width = ui.available_width();
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(width, 56.0), Sense::click());
    let painter = ui.painter().clone();
    if response.hovered() {
        painter.rect_filled(
            rect,
            shape::radius(12),
            Palette::alpha(palette.on_surface, state_layer::HOVER),
        );
    }
    painter.text(
        egui::pos2(rect.left() + 4.0, rect.top() + 12.0),
        Align2::LEFT_TOP,
        title,
        fonts::regular(14.0),
        palette.on_surface,
    );
    painter.text(
        egui::pos2(rect.left() + 4.0, rect.top() + 32.0),
        Align2::LEFT_TOP,
        subtitle,
        fonts::regular(12.0),
        palette.on_surface_variant,
    );

    let switch_rect = Rect::from_center_size(
        egui::pos2(rect.right() - 30.0, rect.center().y),
        Vec2::new(52.0, 32.0),
    );
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("on"), *value, 0.16);
    let track = switch_rect.shrink(2.0);
    let track_color = lerp_color(palette.surface_container_highest, palette.primary, t);
    painter.rect_filled(track, shape::pill(), track_color);
    if t < 0.999 {
        painter.rect_stroke(
            track,
            shape::pill(),
            Stroke::new(2.0_f32, Palette::alpha(palette.outline, 1.0 - t)),
            StrokeKind::Inside,
        );
    }
    let handle_x = lerp(switch_rect.left() + 12.0, switch_rect.right() - 16.0, t);
    painter.circle_filled(
        egui::pos2(handle_x, switch_rect.center().y),
        lerp(8.0, 12.0, t),
        lerp_color(palette.outline, palette.on_primary, t),
    );

    if response.clicked() {
        *value = !*value;
        response.mark_changed();
        ui.ctx().request_repaint();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *value, title));
    response
}

/// A 44 dp circular `primary_container` tile with a centred icon.
pub fn icon_tile(
    ui: &mut egui::Ui,
    palette: &Palette,
    icon: Icon,
    size: f32,
    accent: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let (fill, content) = if accent {
        (palette.primary_container, palette.on_primary_container)
    } else {
        (palette.secondary_container, palette.on_secondary_container)
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, shape::radius((size / 3.2).round() as u8), fill);
    paint_icon(
        &painter,
        icon,
        Rect::from_center_size(rect.center(), Vec2::splat(size * 0.46)),
        content,
    );
    response
}

/// A small status pill, 24 dp tall.
pub fn status_pill(ui: &mut egui::Ui, palette: &Palette, text: &str, tone: StatusTone) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font_bold(11.0), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new((galley.size().x + 20.0).max(40.0), 24.0),
        Sense::hover(),
    );
    let (fill, content) = match tone {
        StatusTone::Neutral => (palette.surface_container_highest, palette.on_surface_variant),
        StatusTone::Primary => (palette.primary_container, palette.on_primary_container),
        StatusTone::Success => {
            if palette.is_dark() {
                (
                    egui::Color32::from_rgb(0x18, 0x38, 0x28),
                    egui::Color32::from_rgb(0x8C, 0xEF, 0xB2),
                )
            } else {
                (
                    egui::Color32::from_rgb(0xDD, 0xF6, 0xE3),
                    egui::Color32::from_rgb(0x0F, 0x53, 0x2E),
                )
            }
        }
        StatusTone::Error => (palette.error_container, palette.on_error_container),
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, shape::pill(), fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font_bold(11.0),
        content,
    );
    response
}

/// The tone of a [`status_pill`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTone {
    Neutral,
    Primary,
    Success,
    Error,
}

/// The big drag-and-drop target: dashed rounded border, icon, title and
/// supporting line.
pub fn drop_zone(
    ui: &mut egui::Ui,
    palette: &Palette,
    id: egui::Id,
    title: &str,
    subtitle: &str,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 148.0), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), response.hovered(), 0.14);
    let painter = ui.painter().clone();

    let fill = if hover > 0.01 {
        lerp_color(
            palette.surface_container_low,
            Palette::alpha(palette.primary_container, 0.22),
            hover,
        )
    } else {
        palette.surface_container_low
    };
    painter.rect_filled(rect, shape::radius(24), fill);
    dashed_round_rect(
        &painter,
        rect.shrink(0.5),
        24.0,
        Stroke::new(1.5_f32, lerp_color(palette.outline_variant, palette.primary, hover)),
        6.0,
        5.0,
    );

    let circle_center = egui::pos2(rect.center().x, rect.top() + 50.0);
    let radius = 22.0 + hover * 2.0;
    painter.circle_filled(
        circle_center,
        radius,
        lerp_color(palette.surface_container_highest, palette.primary_container, hover),
    );
    paint_icon(
        &painter,
        Icon::Plus,
        Rect::from_center_size(circle_center, Vec2::splat(22.0)),
        lerp_color(palette.on_surface_variant, palette.on_primary_container, hover),
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 82.0),
        Align2::CENTER_TOP,
        title,
        font_bold(16.0),
        palette.on_surface,
    );
    painter.text(
        egui::pos2(rect.center().x, rect.top() + 108.0),
        Align2::CENTER_TOP,
        subtitle,
        fonts::regular(12.0),
        palette.on_surface_variant,
    );

    if response.has_focus() {
        painter.rect_stroke(
            rect,
            shape::radius(24),
            Stroke::new(2.0_f32, palette.primary),
            StrokeKind::Inside,
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    response
}

/// Draws a dashed border that follows a rounded rectangle.
pub fn dashed_round_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stroke: Stroke,
    dash: f32,
    gap: f32,
) {
    let path = rounded_rect_points(rect, radius);
    let mut phase = 0.0;
    let mut drawing = true;
    let mut segment: Vec<egui::Pos2> = vec![path[0]];

    for window in path.windows(2) {
        let [a, b] = [window[0], window[1]];
        let length = a.distance(b);
        let mut travelled = 0.0;
        while travelled < length {
            let remaining = if drawing { dash - phase } else { gap - phase };
            let step = remaining.min(length - travelled);
            travelled += step;
            phase += step;
            let t = travelled / length;
            let point = a + (b - a) * t;
            segment.push(point);
            let limit = if drawing { dash } else { gap };
            if phase >= limit - f32::EPSILON {
                if drawing {
                    painter.add(egui::Shape::line(segment.clone(), stroke));
                }
                segment.clear();
                segment.push(point);
                drawing = !drawing;
                phase = 0.0;
            }
        }
    }
    if drawing && segment.len() > 1 {
        painter.add(egui::Shape::line(segment, stroke));
    }
}

fn rounded_rect_points(rect: Rect, radius: f32) -> Vec<egui::Pos2> {
    let r = radius
        .min(rect.width() / 2.0)
        .min(rect.height() / 2.0)
        .max(0.0);
    let mut points = Vec::new();
    points.push(egui::pos2(rect.left() + r, rect.top()));
    points.push(egui::pos2(rect.right() - r, rect.top()));

    // Clockwise, starting at the top-right corner: every arc starts where the
    // previous edge ended, so the outline closes instead of jumping across the
    // rectangle (which used to draw a stray line over the top-left corner).
    let arcs = [
        (egui::pos2(rect.right() - r, rect.top() + r), 270.0_f32, 360.0),
        (egui::pos2(rect.right() - r, rect.bottom() - r), 0.0, 90.0),
        (egui::pos2(rect.left() + r, rect.bottom() - r), 90.0, 180.0),
        (egui::pos2(rect.left() + r, rect.top() + r), 180.0, 270.0),
    ];
    for (center, from, to) in arcs {
        for step in 0..=12 {
            let angle = (from + (to - from) * (step as f32 / 12.0)).to_radians();
            points.push(egui::pos2(
                center.x + r * angle.cos(),
                center.y + r * angle.sin(),
            ));
        }
    }
    points
}

/// Material 3 Expressive slider: split track, 4 dp bar handle, spring grow on
/// press. Ported from Vismos's `m3_slider`.
pub fn expressive_slider(
    ui: &mut egui::Ui,
    palette: &Palette,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
) -> Response {
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(1e-6);
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click_and_drag());

    let track_left = rect.left() + 6.0;
    let track_right = rect.right() - 6.0;
    let track_width = (track_right - track_left).max(1.0);

    if response.dragged() || response.is_pointer_button_down_on() {
        if let Some(pos) = response
            .interact_pointer_pos()
            .or_else(|| ui.ctx().pointer_latest_pos())
        {
            let t = ((pos.x - track_left) / track_width).clamp(0.0, 1.0);
            let next = min + t * span;
            if (next - *value).abs() > 1e-6 {
                *value = next;
                response.mark_changed();
            }
        }
    }

    let active_t = ui.ctx().animate_bool_with_time(
        response.id.with("sl_act"),
        response.dragged() || response.is_pointer_button_down_on(),
        0.13,
    );
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("sl_hov"), response.hovered(), 0.16);

    let frac = ((*value - min) / span).clamp(0.0, 1.0);
    let handle_x = track_left + track_width * frac;
    let center_y = rect.center().y;
    let painter = ui.painter();

    let track_h = 14.0;
    let top = center_y - track_h * 0.5;
    let bottom = center_y + track_h * 0.5;
    let gap = 5.0;

    let active_end = (handle_x - gap).max(track_left);
    if active_end - track_left > 2.0 {
        let active = Rect::from_min_max(egui::pos2(track_left, top), egui::pos2(active_end, bottom));
        painter.rect_filled(
            active,
            CornerRadius { nw: 7, sw: 7, ne: 2, se: 2 },
            palette.primary,
        );
    }

    let inactive_start = (handle_x + gap).min(track_right);
    if track_right - inactive_start > 2.0 {
        let inactive =
            Rect::from_min_max(egui::pos2(inactive_start, top), egui::pos2(track_right, bottom));
        painter.rect_filled(
            inactive,
            CornerRadius { nw: 2, sw: 2, ne: 7, se: 7 },
            palette.surface_container_low,
        );
        painter.circle_filled(
            egui::pos2(track_right - 6.0, center_y),
            2.0,
            Palette::alpha(palette.primary, 0.7),
        );
    }

    let handle_h = 26.0 + 3.0 * active_t;
    let handle_w = 4.2 - 1.6 * active_t;
    let handle = Rect::from_center_size(egui::pos2(handle_x, center_y), Vec2::new(handle_w, handle_h));
    painter.rect_filled(handle, CornerRadius::same(3), palette.primary);

    if hover_t > 0.01 || active_t > 0.01 {
        painter.circle_filled(
            egui::pos2(handle_x, center_y),
            2.5 + 1.5 * hover_t,
            Palette::alpha(palette.primary, 0.35),
        );
    }

    response
}

/// Expressive wavy progress indicator: the track itself is a sine wave, the
/// completed span is filled with `primary`, the rest with the low container.
pub fn wave_progress(ui: &mut egui::Ui, palette: &Palette, value: f32, width: f32) {
    let height = 18.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let progress = value.clamp(0.0, 1.0);
    let phase = ui.input(|input| input.time as f32) * 2.6;
    let amplitude = 3.2;
    let mid = rect.center().y;
    let steps = ((width / 5.0).ceil() as usize).max(8);
    let stroke = 5.0_f32;

    let mut points = Vec::with_capacity(steps + 1);
    for index in 0..=steps {
        let x = rect.left() + width * (index as f32 / steps as f32);
        let y = mid + amplitude * ((x * 0.075) - phase).sin();
        points.push(egui::pos2(x, y));
    }

    let cut = (width * progress) as usize;
    if cut > 0 {
        let slice: Vec<egui::Pos2> =
            points.iter().take((cut + 2).min(points.len())).copied().collect();
        if slice.len() > 1 {
            ui.painter()
                .add(egui::Shape::line(slice, Stroke::new(stroke, palette.primary)));
        }
    }
    if cut < points.len().saturating_sub(1) {
        let slice: Vec<egui::Pos2> = points.iter().skip(cut).copied().collect();
        if slice.len() > 1 {
            ui.painter().add(egui::Shape::line(
                slice,
                Stroke::new(stroke, palette.surface_container_highest),
            ));
        }
    }

    if let Some(point) = points.get(cut) {
        ui.painter().circle_filled(*point, 3.4, palette.primary);
        ui.painter().circle_filled(
            *point,
            6.4,
            Palette::alpha(palette.primary, if progress >= 0.99 { 0.0 } else { 0.22 }),
        );
    }
}

/// The Google Play style seven-shape polygon loader used by Vismos.
pub fn polygon_loader(ui: &mut egui::Ui, palette: &Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    polygon_loader_at(ui, rect.center(), size * 0.5, palette.primary);
}

/// Same loader, centred at an arbitrary point (for list rows and tiles).
pub fn polygon_loader_at(ui: &egui::Ui, center: egui::Pos2, radius: f32, color: Color32) {
    let elapsed = ui.input(|input| input.time as f32);
    draw_morphing_polygon(ui.ctx(), ui.painter(), center, radius, elapsed, color);
    ui.ctx().request_repaint();
}

fn draw_morphing_polygon(
    ctx: &egui::Context,
    painter: &egui::Painter,
    center: egui::Pos2,
    base_radius: f32,
    elapsed: f32,
    color: Color32,
) {
    let target_step = (elapsed / 0.65).floor();
    let spring_id = egui::Id::new(("fmt-polygon-step", center.x as i32, center.y as i32));
    let spring_step = {
        let dt = ctx.input(|input| input.stable_dt).clamp(1.0 / 240.0, 1.0 / 30.0);
        let mut spring: crate::ui::Spring = ctx
            .data_mut(|data| data.get_temp(spring_id))
            .unwrap_or_else(|| crate::ui::Spring::new(target_step, 200.0, 0.6));
        spring.set_target(target_step);
        spring.step(dt);
        let value = spring.value;
        ctx.data_mut(|data| data.insert_temp(spring_id, spring));
        value
    };

    let base_idx = spring_step.floor();
    let local = (spring_step - base_idx).clamp(-0.25, 1.25);
    let idx0 = (base_idx.rem_euclid(7.0) as usize) % 7;
    let idx1 = (idx0 + 1) % 7;
    let rotation = elapsed * 0.45 + spring_step * (std::f32::consts::PI * 0.5);

    let steps = 64;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    for index in 0..steps {
        let theta = (index as f32 / steps as f32) * std::f32::consts::TAU;
        let radius = base_radius
            * (polygon_radius(idx0, theta) + (polygon_radius(idx1, theta) - polygon_radius(idx0, theta)) * local);
        let angle = theta + rotation;
        mesh.colored_vertex(
            egui::pos2(center.x + angle.cos() * radius, center.y + angle.sin() * radius),
            color,
        );
    }
    for index in 0..steps {
        let a = 1 + index as u32;
        let b = 1 + ((index + 1) % steps) as u32;
        mesh.add_triangle(0, a, b);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn polygon_radius(shape: usize, theta: f32) -> f32 {
    match shape {
        0 => 0.96 + 0.16 * (theta * 10.0).cos(),
        1 => 0.98 + 0.11 * (theta * 9.0).cos(),
        2 => 0.96 + 0.10 * (theta * 5.0).cos(),
        3 => {
            let (c, s) = (theta.cos(), theta.sin());
            let denom = (c * c / (1.18 * 1.18) + s * s / (0.72 * 0.72)).sqrt();
            1.0 / denom.max(0.2)
        }
        4 => 0.94 + 0.19 * (theta * 8.0).cos(),
        5 => 0.94 + 0.22 * (theta * 4.0).cos(),
        _ => {
            let angle = theta - 0.45;
            let (c, s) = (angle.cos(), angle.sin());
            let denom = (c * c / (1.12 * 1.12) + s * s / (0.82 * 0.82)).sqrt();
            1.0 / denom.max(0.2)
        }
    }
}

/// A drawer-style select: the field expands into an option list with a spring
/// height, one open at a time. Returns the picked index.
pub fn drawer_select(
    ui: &mut egui::Ui,
    palette: &Palette,
    salt: &'static str,
    label: &str,
    value: &str,
    options: &[&str],
) -> Option<usize> {
    let width = ui.available_width();
    let id = egui::Id::new(("drawer", salt));
    let open_key = egui::Id::new("formatmos-open-drawer");
    let open = ui
        .ctx()
        .data(|data| data.get_temp::<egui::Id>(open_key))
        .is_some_and(|open_id| open_id == id);
    let t = ui
        .ctx()
        .animate_bool_with_time(id.with("open"), open, 0.26);

    let (field, response) = ui.allocate_exact_size(Vec2::new(width, 56.0), Sense::click());
    let radius = shape::radius(14);
    let painter = ui.painter().clone();
    painter.rect_filled(field, radius, palette.surface_container_high);
    widgets::StateLayer::paint(ui, field, radius, palette.on_surface, &response);
    if open || t > 0.05 {
        painter.rect_stroke(
            field,
            radius,
            Stroke::new(1.5_f32, palette.primary),
            StrokeKind::Inside,
        );
    }

    painter.text(
        egui::pos2(field.left() + 16.0, field.top() + 12.0),
        Align2::LEFT_TOP,
        label,
        fonts::regular(11.0),
        palette.on_surface_variant,
    );
    painter.text(
        egui::pos2(field.left() + 16.0, field.top() + 28.0),
        Align2::LEFT_TOP,
        value,
        font_bold(15.0),
        palette.on_surface,
    );

    // Chevron flips 180° as the drawer opens.
    let chevron_center = egui::pos2(field.right() - 22.0, field.center().y);
    let angle = t * std::f32::consts::PI;
    let (sin, cos) = angle.sin_cos();
    let arm = 6.0;
    let rotate = |dx: f32, dy: f32| {
        egui::pos2(
            chevron_center.x + dx * cos - dy * sin,
            chevron_center.y + dx * sin + dy * cos,
        )
    };
    let color = palette.on_surface_variant;
    painter.line_segment(
        [rotate(-arm, -arm * 0.6), rotate(0.0, arm * 0.6)],
        Stroke::new(1.6_f32, color),
    );
    painter.line_segment(
        [rotate(0.0, arm * 0.6), rotate(arm, -arm * 0.6)],
        Stroke::new(1.6_f32, color),
    );

    if response.clicked() {
        let next = if open { None } else { Some(id) };
        ui.ctx().data_mut(|data| match next {
            Some(id) => {
                data.insert_temp(open_key, id);
            }
            None => {
                data.remove::<egui::Id>(open_key);
            }
        });
    } else if open && ui.input(|input| input.pointer.any_click()) {
        // A click anywhere else dismisses the drawer.
        ui.ctx().data_mut(|data| data.remove::<egui::Id>(open_key));
    }

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if t <= 0.001 {
        return None;
    }

    let row_h = 44.0;
    let pad = 5.0;
    let full = options.len() as f32 * row_h + pad * 2.0;
    let reveal = full * t;
    let (area, _) = ui.allocate_exact_size(Vec2::new(width, reveal), Sense::hover());
    let clip = area.intersect(ui.clip_rect());
    let painter = ui.painter().clone().with_clip_rect(clip);
    painter.rect_filled(
        Rect::from_min_size(area.min, Vec2::new(width, reveal + 12.0)),
        CornerRadius::same(14),
        palette.surface_container_highest,
    );

    let mut picked = None;
    let slide = (1.0 - t) * 10.0;
    for (index, option) in options.iter().enumerate() {
        let center_y = area.top() + pad + row_h * index as f32 + row_h * 0.5 - slide;
        let row = Rect::from_center_size(
            egui::pos2(area.center().x, center_y),
            Vec2::new(width - 12.0, row_h - 4.0),
        );
        if !clip.intersects(row) {
            continue;
        }
        let row_response = ui.interact(row, id.with(("row", index)), Sense::click());
        let row_radius = shape::radius(10);
        if row_response.hovered() {
            painter.rect_filled(
                row,
                row_radius,
                Palette::alpha(palette.primary, 0.12),
            );
        }
        if *option == value {
            painter.rect_filled(row, row_radius, palette.secondary_container);
        }
        let text_color = if *option == value {
            palette.on_secondary_container
        } else {
            palette.on_surface
        };
        painter.text(
            egui::pos2(row.left() + 14.0, row.center().y),
            Align2::LEFT_CENTER,
            *option,
            fonts::regular(14.0),
            text_color,
        );
        if row_response.clicked() {
            picked = Some(index);
            ui.ctx().data_mut(|data| data.remove::<egui::Id>(open_key));
        }
    }
    picked
}

/// A 56 dp circular filled button with a check mark, for "start converting".
pub fn check_fab(ui: &mut egui::Ui, palette: &Palette, enabled: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::click());
    let radius = rect.width() / 2.0;
    let painter = ui.painter().clone();
    let fill = if enabled {
        palette.primary
    } else {
        palette.surface_container_high
    };
    let content = if enabled {
        palette.on_primary
    } else {
        Palette::alpha(palette.on_surface, 0.45)
    };
    if enabled {
        painter.add(
            egui::Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: Palette::alpha(palette.shadow, 0.35),
            }
            .as_shape(rect, CornerRadius::same(28)),
        );
    }
    painter.circle_filled(rect.center(), radius, fill);
    if enabled {
        widgets::StateLayer::paint(ui, rect, CornerRadius::same(28), content, &response);
    }
    paint_icon(
        &painter,
        Icon::Check,
        Rect::from_center_size(rect.center(), Vec2::splat(26.0)),
        content,
    );
    if response.has_focus() {
        painter.circle_stroke(rect.center(), radius - 2.0, Stroke::new(2.0_f32, palette.on_primary));
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, "开始转换")
    });
    response
}

/// The Formatmos mark: rounded violet square with two crossing arrows.
pub fn app_mark(ui: &mut egui::Ui, palette: &Palette, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, shape::radius((size * 0.3) as u8), palette.primary);
    let scale = size / 32.0;
    let center = rect.center();
    let stroke = Stroke::new(2.0 * scale, palette.on_primary);
    // Upper arrow to the right, lower arrow to the left.
    painter.add(egui::Shape::line(
        vec![
            center + Vec2::new(-8.0 * scale, -4.0 * scale),
            center + Vec2::new(7.0 * scale, -4.0 * scale),
        ],
        stroke,
    ));
    painter.add(egui::Shape::line(
        vec![
            center + Vec2::new(3.5 * scale, -7.0 * scale),
            center + Vec2::new(7.0 * scale, -4.0 * scale),
            center + Vec2::new(3.5 * scale, -1.0 * scale),
        ],
        stroke,
    ));
    painter.add(egui::Shape::line(
        vec![
            center + Vec2::new(8.0 * scale, 5.0 * scale),
            center + Vec2::new(-7.0 * scale, 5.0 * scale),
        ],
        stroke,
    ));
    painter.add(egui::Shape::line(
        vec![
            center + Vec2::new(-3.5 * scale, 2.0 * scale),
            center + Vec2::new(-7.0 * scale, 5.0 * scale),
            center + Vec2::new(-3.5 * scale, 8.0 * scale),
        ],
        stroke,
    ));
    response
}

/// A filled card header row: title + optional trailing caption.
pub fn card_header(ui: &mut egui::Ui, palette: &Palette, title: &str, trailing: Option<&str>) {
    ui.horizontal(|ui| {
        ui.label(widgets::title_small(palette, title));
        if let Some(trailing) = trailing {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(widgets::body_small(palette, trailing));
            });
        }
    });
}

/// An inset 1 px divider (16 dp margins), used between list rows.
pub fn inset_divider(ui: &mut egui::Ui, palette: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().hline(
        (rect.left() + 16.0)..=(rect.right() - 16.0),
        rect.center().y,
        Stroke::new(1.0_f32, palette.outline_variant),
    );
}

/// Formats a byte count the way Explorer does (1.4 MB).
#[must_use]
pub fn human_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB)
    } else if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.0} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

/// Formats seconds as `mm:ss` or `h:mm:ss`.
#[must_use]
pub fn human_duration(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

/// A quiet label line with an icon, for metadata rows.
pub fn meta_line(ui: &mut egui::Ui, palette: &Palette, text: &str) {
    ui.label(widgets::body_small(palette, text));
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        lerp(f32::from(a.r()), f32::from(b.r()), t).round() as u8,
        lerp(f32::from(a.g()), f32::from(b.g()), t).round() as u8,
        lerp(f32::from(a.b()), f32::from(b.b()), t).round() as u8,
    )
}

/// Convenience: a `FontId` for the given size in the bold family.
#[must_use]
pub fn bold_font(size: f32) -> FontId {
    fonts::bold(size)
}

/// Convenience: a `FontId` for the given size in the regular family.
#[must_use]
pub fn regular_font(size: f32) -> FontId {
    fonts::regular(size)
}

/// A card filled with `surface_container_low` and 12 dp M3 card radius,
/// the default container for list sections.
pub fn list_card<R>(
    ui: &mut egui::Ui,
    palette: &Palette,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let frame = egui::Frame::NONE
        .inner_margin(egui::Margin::same(0))
        .corner_radius(shape::radius(shape::CARD))
        .fill(palette.surface_container_low);
    frame.show(ui, add_contents)
}

/// Thin helper so pages can use `card` without importing widgets twice.
pub fn plain_card<R>(
    ui: &mut egui::Ui,
    palette: &Palette,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    card(ui, palette, widgets::CardKind::Filled, add_contents)
}

/// A hover-highlighted list row scaffold; the closure receives the row Ui.
pub fn hover_row<R>(
    ui: &mut egui::Ui,
    palette: &Palette,
    height: f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::ZERO,
            Palette::alpha(palette.on_surface, state_layer::HOVER),
        );
    }
    let mut inner = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(16.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    add_contents(&mut inner)
}
