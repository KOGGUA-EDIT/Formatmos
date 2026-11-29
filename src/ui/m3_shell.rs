//! Material Design 3 Expressive shell & motion components:
//! - Frameless rounded M3 window shadow & custom title bar
//! - 7-shape morphing polygon loader (used in launch splash & short waits)
//! - Parent-managed shared spring sliding Navigation Rail & Bottom Bar
//! - Parent-managed shared spring sliding Connected Button Group
//! - Back-clipped reveal dropdown (`SpringSpec::DROPDOWN_REVEAL`)

use std::f32::consts::{PI, TAU};

use eframe::egui::{
    self, Align2, Area, Color32, CornerRadius, CursorIcon, FontId, Id, Mesh, Order, Pos2, Rect,
    Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::core::MotionProfile;
use crate::ui::motion::{SpringSpec, spring};
use crate::ui::widgets::{Icon, font_bold, paint_icon, shape, state_layer};
use crate::ui::Palette;

/// Actions emitted by the custom frameless M3 window title bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowChromeAction {
    None,
    ToggleTheme,
    Minimize,
    ToggleMaximize,
    Close,
}

/// Paints a silky two-layer Material Design 3 elevation drop shadow inside the
/// transparent outer gutter around `rect` (matches Vismos's frameless M3 shell).
pub fn paint_m3_window_shadow(
    painter: &egui::Painter,
    rect: Rect,
    radius: u8,
    is_dark: bool,
    opacity: f32,
) {
    let op = opacity.clamp(0.0, 1.0);
    if op <= 0.01 {
        return;
    }
    let cr = CornerRadius::same(radius);
    let ambient_a = ((if is_dark { 72.0 } else { 32.0 }) * op).round() as u8;
    let key_a = ((if is_dark { 96.0 } else { 42.0 }) * op).round() as u8;
    let ambient = egui::Shadow {
        offset: [0, 2],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(ambient_a),
    };
    let key = egui::Shadow {
        offset: [0, 5],
        blur: 10,
        spread: 0,
        color: Color32::from_black_alpha(key_a),
    };
    painter.add(ambient.as_shape(rect, cr));
    painter.add(key.as_shape(rect.shrink(1.0), cr));
}

/// Custom frameless M3 title bar (48 dp tall, zero stroke, pure tonal hierarchy).
pub fn window_title_bar(
    ui: &mut Ui,
    palette: &Palette,
    title: &str,
    subtitle: &str,
    is_dark: bool,
    is_maximized: bool,
) -> WindowChromeAction {
    let mut action = WindowChromeAction::None;
    let bar_h = 48.0;
    let (bar_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), bar_h), Sense::hover());

    // Reserve right side for 4 chrome buttons (theme + min + max + close)
    let btn_w = 40.0;
    let btn_h = 32.0;
    let btn_gap = 4.0;
    let right_pad = 10.0;
    let chrome_w = btn_w * 4.0 + btn_gap * 3.0 + right_pad + 8.0;
    let drag_rect = Rect::from_min_max(
        bar_rect.min,
        pos2((bar_rect.right() - chrome_w).max(bar_rect.left()), bar_rect.bottom()),
    );

    let drag_resp = ui.interact(drag_rect, Id::new("fm-titlebar-drag"), Sense::click_and_drag());
    if drag_resp.double_clicked() {
        action = WindowChromeAction::ToggleMaximize;
    } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }

    let painter = ui.painter();

    // App mark (28x28 rounded square with two arrows)
    let mark_rect = Rect::from_center_size(
        pos2(bar_rect.left() + 28.0, bar_rect.center().y),
        Vec2::splat(26.0),
    );
    painter.rect_filled(mark_rect, CornerRadius::same(8), palette.primary_container);
    paint_icon(
        painter,
        Icon::Compare,
        Rect::from_center_size(mark_rect.center(), Vec2::splat(16.0)),
        palette.on_primary_container,
    );

    // Title (Title Medium 16dp) + Subtitle (Label Medium 12dp)
    let title_pos = pos2(mark_rect.right() + 10.0, bar_rect.center().y);
    let title_galley = painter.layout_no_wrap(
        title.to_owned(),
        font_bold(16.0),
        palette.on_surface,
    );
    painter.galley(
        pos2(title_pos.x, title_pos.y - title_galley.size().y * 0.5),
        title_galley.clone(),
        palette.on_surface,
    );
    if !subtitle.is_empty() && drag_rect.width() > 260.0 {
        painter.text(
            pos2(title_pos.x + title_galley.size().x + 10.0, bar_rect.center().y),
            Align2::LEFT_CENTER,
            subtitle,
            crate::fonts::regular(12.0),
            palette.on_surface_variant,
        );
    }

    // Window chrome buttons on the right
    let cy = bar_rect.center().y;
    let mut x = bar_rect.right() - right_pad - btn_w;

    // Close
    let close_rect = Rect::from_center_size(pos2(x + btn_w * 0.5, cy), vec2(btn_w, btn_h));
    if chrome_button(ui, palette, Id::new("fm-win-close"), close_rect, true, |p, c, col| {
        let d = 4.5;
        let s = Stroke::new(1.6_f32, col);
        p.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], s);
        p.line_segment([pos2(c.x + d, c.y - d), pos2(c.x - d, c.y + d)], s);
    }) {
        action = WindowChromeAction::Close;
    }

    // Maximize / Restore
    x -= btn_w + btn_gap;
    let max_rect = Rect::from_center_size(pos2(x + btn_w * 0.5, cy), vec2(btn_w, btn_h));
    if chrome_button(ui, palette, Id::new("fm-win-max"), max_rect, false, |p, c, col| {
        let s = Stroke::new(1.5_f32, col);
        if is_maximized {
            let back = Rect::from_center_size(c + vec2(1.5, -1.5), vec2(7.5, 7.5));
            let front = Rect::from_center_size(c + vec2(-1.5, 1.5), vec2(7.5, 7.5));
            p.rect_stroke(back, CornerRadius::same(2), s, StrokeKind::Middle);
            p.rect_filled(front, CornerRadius::same(2), palette.surface_container_low);
            p.rect_stroke(front, CornerRadius::same(2), s, StrokeKind::Middle);
        } else {
            let box_r = Rect::from_center_size(c, vec2(9.0, 9.0));
            p.rect_stroke(box_r, CornerRadius::same(2), s, StrokeKind::Middle);
        }
    }) {
        action = WindowChromeAction::ToggleMaximize;
    }

    // Minimize
    x -= btn_w + btn_gap;
    let min_rect = Rect::from_center_size(pos2(x + btn_w * 0.5, cy), vec2(btn_w, btn_h));
    if chrome_button(ui, palette, Id::new("fm-win-min"), min_rect, false, |p, c, col| {
        p.line_segment([pos2(c.x - 5.0, c.y), pos2(c.x + 5.0, c.y)], Stroke::new(1.6_f32, col));
    }) {
        action = WindowChromeAction::Minimize;
    }

    // Theme toggle
    x -= btn_w + btn_gap;
    let theme_rect = Rect::from_center_size(pos2(x + btn_w * 0.5, cy), vec2(btn_w, btn_h));
    if chrome_button(ui, palette, Id::new("fm-win-theme"), theme_rect, false, |p, c, col| {
        let icon = if is_dark { Icon::Sun } else { Icon::Moon };
        paint_icon(p, icon, Rect::from_center_size(c, Vec2::splat(16.0)), col);
    }) {
        action = WindowChromeAction::ToggleTheme;
    }

    action
}

fn chrome_button(
    ui: &mut Ui,
    palette: &Palette,
    id: Id,
    rect: Rect,
    is_close: bool,
    draw: impl FnOnce(&egui::Painter, Pos2, Color32),
) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let alpha = spring(
        ui.ctx(),
        id.with("hov"),
        if resp.is_pointer_button_down_on() {
            state_layer::PRESSED
        } else if resp.hovered() {
            state_layer::HOVER
        } else {
            0.0
        },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    let painter = ui.painter();
    let radius = shape::pill();
    let fg = if is_close && (resp.hovered() || resp.is_pointer_button_down_on()) {
        painter.rect_filled(rect, radius, palette.error);
        palette.on_error
    } else {
        if alpha > 0.002 {
            painter.rect_filled(rect, radius, Palette::alpha(palette.on_surface, alpha));
        }
        palette.on_surface_variant
    };
    draw(painter, rect.center(), fg);
    resp.clicked()
}

/// Handles 8-way frameless window edge/corner resizing via egui's built-in
/// `ViewportCommand::BeginResize`.
pub fn handle_window_resize_edges(ctx: &egui::Context, win_rect: Rect, is_maximized: bool) {
    if is_maximized {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let margin = 6.0;
    let on_left = (pos.x - win_rect.left()).abs() <= margin && pos.y >= win_rect.top() - margin && pos.y <= win_rect.bottom() + margin;
    let on_right = (pos.x - win_rect.right()).abs() <= margin && pos.y >= win_rect.top() - margin && pos.y <= win_rect.bottom() + margin;
    let on_top = (pos.y - win_rect.top()).abs() <= margin && pos.x >= win_rect.left() - margin && pos.x <= win_rect.right() + margin;
    let on_bottom = (pos.y - win_rect.bottom()).abs() <= margin && pos.x >= win_rect.left() - margin && pos.x <= win_rect.right() + margin;

    let dir = match (on_left, on_right, on_top, on_bottom) {
        (true, _, true, _) => Some((egui::ResizeDirection::NorthWest, CursorIcon::ResizeNwSe)),
        (_, true, true, _) => Some((egui::ResizeDirection::NorthEast, CursorIcon::ResizeNeSw)),
        (true, _, _, true) => Some((egui::ResizeDirection::SouthWest, CursorIcon::ResizeNeSw)),
        (_, true, _, true) => Some((egui::ResizeDirection::SouthEast, CursorIcon::ResizeNwSe)),
        (true, _, _, _) => Some((egui::ResizeDirection::West, CursorIcon::ResizeHorizontal)),
        (_, true, _, _) => Some((egui::ResizeDirection::East, CursorIcon::ResizeHorizontal)),
        (_, _, true, _) => Some((egui::ResizeDirection::North, CursorIcon::ResizeVertical)),
        (_, _, _, true) => Some((egui::ResizeDirection::South, CursorIcon::ResizeVertical)),
        _ => None,
    };

    if let Some((resize_dir, cursor)) = dir {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(resize_dir));
        }
    }
}

/// M3 Expressive 7-shape morphing polygon loader (650ms beat + spring 90° overshoot).
/// Mirrors Vismos's launch splash centerpiece and `egui-implementation.md` §6.2.
pub fn draw_m3_morphing_polygon(
    ctx: &egui::Context,
    painter: &egui::Painter,
    id: Id,
    center: Pos2,
    base_r: f32,
    elapsed: f32,
    color: Color32,
) {
    let target_step = (elapsed / 0.65).floor();
    let step = spring(
        ctx,
        id,
        target_step,
        SpringSpec {
            damping: 0.6,
            stiffness: 200.0,
        },
    );
    let base_idx = step.floor();
    let local_t = (step - base_idx).clamp(-0.25, 1.25);
    let idx0 = (base_idx.rem_euclid(7.0) as usize) % 7;
    let idx1 = (idx0 + 1) % 7;

    let rot = elapsed * 0.45 + step * (PI * 0.5);
    let steps = 64;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for i in 0..steps {
        let theta = (i as f32 / steps as f32) * TAU;
        let r0 = preset_radius(idx0, theta);
        let r1 = preset_radius(idx1, theta);
        let r = base_r * (r0 + (r1 - r0) * local_t);
        let a = theta + rot;
        mesh.colored_vertex(pos2(center.x + a.cos() * r, center.y + a.sin() * r), color);
    }
    for i in 0..steps {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % steps) as u32);
    }
    painter.add(Shape::mesh(mesh));
}

fn preset_radius(idx: usize, theta: f32) -> f32 {
    match idx {
        0 => 0.96 + 0.16 * (theta * 10.0).cos(), // SoftBurst
        1 => 0.98 + 0.11 * (theta * 9.0).cos(),  // Cookie9
        2 => 0.96 + 0.10 * (theta * 5.0).cos(),  // Pentagon
        3 => 1.0 / (theta.cos().powi(2) / 1.39 + theta.sin().powi(2) / 0.52).sqrt().max(0.2), // Pill
        4 => 0.94 + 0.19 * (theta * 8.0).cos(),  // Sunny
        5 => 0.94 + 0.22 * (theta * 4.0).cos(),  // Cookie4
        _ => {
            let a = theta - 0.45;
            1.0 / (a.cos().powi(2) / 1.25 + a.sin().powi(2) / 0.67).sqrt().max(0.2) // Oval
        }
    }
}

/// Parent-managed Navigation Rail with a SINGLE shared spring sliding indicator
/// strictly painted in 4 layers (container -> unselected state layer -> shared pill -> icon & label).
pub fn nav_rail_list<T: Copy + PartialEq>(
    ui: &mut Ui,
    palette: &Palette,
    id: Id,
    items: &[(T, Icon, &str, Option<usize>)],
    active: &mut T,
    expanded: bool,
    motion: MotionProfile,
) -> bool {
    let ctx = ui.ctx().clone();
    let mut changed = false;
    let width = ui.available_width();
    let item_h = if expanded { 48.0 } else { 56.0 };
    let gap = 4.0;

    let mut rects = Vec::with_capacity(items.len());
    let mut responses = Vec::with_capacity(items.len());
    for (idx, (_, _, label, _)) in items.iter().enumerate() {
        if idx > 0 {
            ui.add_space(gap);
        }
        let (rect, resp) = ui.allocate_exact_size(vec2(width, item_h), Sense::click());
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *label));
        rects.push(rect);
        responses.push(resp);
    }

    let active_idx = items
        .iter()
        .position(|(t, _, _, _)| *t == *active)
        .unwrap_or(0);

    // Layer 2: Unselected hover/press state layer ONLY
    let painter = ui.painter();
    for (idx, (rect, resp)) in rects.iter().zip(responses.iter()).enumerate() {
        let is_sel = idx == active_idx;
        let pill_rect = if expanded {
            *rect
        } else {
            Rect::from_center_size(pos2(rect.center().x, rect.top() + 18.0), vec2(56.0, 32.0))
        };
        let hov_t = spring(
            &ctx,
            id.with(("hov", idx)),
            if !is_sel && resp.is_pointer_button_down_on() {
                state_layer::PRESSED
            } else if !is_sel && resp.hovered() {
                state_layer::HOVER
            } else {
                0.0
            },
            SpringSpec::EXPRESSIVE_FAST_EFFECTS,
        );
        if hov_t > 0.002 {
            painter.rect_filled(
                pill_rect,
                shape::pill(),
                Palette::alpha(palette.on_surface, hov_t),
            );
        }
    }

    // Layer 3: Single shared spring sliding pill
    if let Some(target_rect) = rects.get(active_idx) {
        let target_cy = if expanded {
            target_rect.center().y
        } else {
            target_rect.top() + 18.0
        };
        let spec = SpringSpec::EXPRESSIVE_SLIDE_PILL.for_profile(motion);
        let cur_cy = spring(&ctx, id.with("pill-cy"), target_cy, spec);
        let pill_rect = if expanded {
            Rect::from_center_size(pos2(target_rect.center().x, cur_cy), vec2(width, item_h))
        } else {
            Rect::from_center_size(pos2(target_rect.center().x, cur_cy), vec2(56.0, 32.0))
        };
        painter.rect_filled(pill_rect, shape::pill(), palette.secondary_container);
    }

    // Layer 4: Icons, labels, badges & keyboard focus ring
    for (idx, ((val, icon, label, badge), (rect, resp))) in
        items.iter().zip(rects.iter().zip(responses.iter())).enumerate()
    {
        let is_sel = idx == active_idx;
        let sel_t = spring(
            &ctx,
            id.with(("sel", idx)),
            if is_sel { 1.0 } else { 0.0 },
            SpringSpec::EXPRESSIVE_FAST_EFFECTS,
        );
        let fg = lerp_color(palette.on_surface_variant, palette.on_secondary_container, sel_t);

        if expanded {
            paint_icon(
                painter,
                *icon,
                Rect::from_center_size(pos2(rect.left() + 24.0, rect.center().y), Vec2::splat(20.0)),
                fg,
            );
            painter.text(
                pos2(rect.left() + 48.0, rect.center().y),
                Align2::LEFT_CENTER,
                *label,
                if is_sel { font_bold(14.0) } else { crate::fonts::regular(14.0) },
                fg,
            );
            if let Some(count) = badge.filter(|n| *n > 0) {
                let text = if count > 99 { "99+".to_owned() } else { count.to_string() };
                let galley = painter.layout_no_wrap(text.clone(), font_bold(11.0), palette.on_primary);
                let badge_w = (galley.size().x + 12.0).max(20.0);
                let badge_rect = Rect::from_center_size(
                    pos2(rect.right() - 16.0 - badge_w * 0.5, rect.center().y),
                    vec2(badge_w, 20.0),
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
        } else {
            let icon_center = pos2(rect.center().x, rect.top() + 18.0);
            paint_icon(
                painter,
                *icon,
                Rect::from_center_size(icon_center, Vec2::splat(20.0)),
                fg,
            );
            painter.text(
                pos2(rect.center().x, rect.bottom() - 8.0),
                Align2::CENTER_CENTER,
                *label,
                if is_sel { font_bold(12.0) } else { crate::fonts::regular(12.0) },
                if is_sel { palette.on_surface } else { palette.on_surface_variant },
            );
            if badge.is_some_and(|n| n > 0) {
                let dot_center = icon_center + vec2(12.0, -8.0);
                painter.circle_filled(dot_center, 4.0, palette.primary);
            }
        }

        if resp.has_focus() {
            painter.rect_stroke(
                rect.expand(1.0),
                shape::pill(),
                Stroke::new(2.0_f32, palette.primary),
                StrokeKind::Outside,
            );
        }

        if resp.clicked() && *active != *val {
            *active = *val;
            changed = true;
        }
    }

    changed
}

/// Parent-managed horizontal Navigation Bar for `WindowClass::Compact (<600dp)`
/// with a shared horizontal sliding pill.
pub fn nav_bottom_bar<T: Copy + PartialEq>(
    ui: &mut Ui,
    palette: &Palette,
    id: Id,
    items: &[(T, Icon, &str, Option<usize>)],
    active: &mut T,
    motion: MotionProfile,
) -> bool {
    let ctx = ui.ctx().clone();
    let mut changed = false;
    let total_w = ui.available_width();
    let item_w = (total_w / items.len().max(1) as f32).max(64.0);
    let item_h = 56.0;

    let (row_rect, _) = ui.allocate_exact_size(vec2(total_w, item_h), Sense::hover());
    let mut rects = Vec::with_capacity(items.len());
    let mut responses = Vec::with_capacity(items.len());
    for (idx, (_, _, label, _)) in items.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(row_rect.left() + item_w * idx as f32, row_rect.top()),
            vec2(item_w, item_h),
        );
        let resp = ui.interact(r, id.with(("item", idx)), Sense::click());
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *label));
        rects.push(r);
        responses.push(resp);
    }

    let active_idx = items.iter().position(|(t, _, _, _)| *t == *active).unwrap_or(0);
    let painter = ui.painter();

    // Shared horizontal sliding pill
    if let Some(target_rect) = rects.get(active_idx) {
        let spec = SpringSpec::EXPRESSIVE_SLIDE_PILL.for_profile(motion);
        let cur_cx = spring(&ctx, id.with("pill-cx"), target_rect.center().x, spec);
        let pill_rect = Rect::from_center_size(pos2(cur_cx, row_rect.top() + 18.0), vec2(56.0, 32.0));
        painter.rect_filled(pill_rect, shape::pill(), palette.secondary_container);
    }

    for (idx, ((val, icon, label, badge), (rect, resp))) in
        items.iter().zip(rects.iter().zip(responses.iter())).enumerate()
    {
        let is_sel = idx == active_idx;
        let fg = if is_sel { palette.on_secondary_container } else { palette.on_surface_variant };
        let icon_center = pos2(rect.center().x, rect.top() + 18.0);
        paint_icon(painter, *icon, Rect::from_center_size(icon_center, Vec2::splat(20.0)), fg);
        painter.text(
            pos2(rect.center().x, rect.bottom() - 8.0),
            Align2::CENTER_CENTER,
            *label,
            if is_sel { font_bold(12.0) } else { crate::fonts::regular(12.0) },
            if is_sel { palette.on_surface } else { palette.on_surface_variant },
        );
        if badge.is_some_and(|n| n > 0) {
            painter.circle_filled(icon_center + vec2(12.0, -8.0), 4.0, palette.primary);
        }
        if resp.clicked() && *active != *val {
            *active = *val;
            changed = true;
        }
    }

    changed
}

/// M3 Connected Button Group (replaces deprecated Segmented Button) with a
/// parent-managed shared sliding spring pill and 4-layer paint order.
pub fn connected_button_group(
    ui: &mut Ui,
    palette: &Palette,
    id: Id,
    labels: &[String],
    selected: &mut usize,
    motion: MotionProfile,
) -> bool {
    if labels.is_empty() {
        return false;
    }
    let ctx = ui.ctx().clone();
    let total_w = ui.available_width().max(120.0);
    let height = 38.0;
    let pad = 3.0;
    let (outer_rect, _) = ui.allocate_exact_size(vec2(total_w, height), Sense::hover());

    // Layer 1: Container tonal base (zero stroke)
    let painter = ui.painter();
    painter.rect_filled(outer_rect, shape::pill(), palette.surface_container_high);

    let inner = outer_rect.shrink(pad);
    let item_w = inner.width() / labels.len() as f32;
    let mut rects = Vec::with_capacity(labels.len());
    let mut responses = Vec::with_capacity(labels.len());
    for (idx, lbl) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(inner.left() + item_w * idx as f32, inner.top()),
            vec2(item_w, inner.height()),
        );
        let resp = ui.interact(r, id.with(("seg", idx)), Sense::click());
        if resp.hovered() {
            ctx.set_cursor_icon(CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::RadioButton, idx == *selected, lbl));
        rects.push(r);
        responses.push(resp);
    }

    let sel_idx = (*selected).min(labels.len() - 1);

    // Layer 2: Unselected hover/press state layer
    for (idx, (rect, resp)) in rects.iter().zip(responses.iter()).enumerate() {
        if idx == sel_idx {
            continue;
        }
        let hov = spring(
            &ctx,
            id.with(("hov", idx)),
            if resp.is_pointer_button_down_on() {
                state_layer::PRESSED
            } else if resp.hovered() {
                state_layer::HOVER
            } else {
                0.0
            },
            SpringSpec::EXPRESSIVE_FAST_EFFECTS,
        );
        if hov > 0.002 {
            painter.rect_filled(*rect, shape::pill(), Palette::alpha(palette.on_surface, hov));
        }
    }

    // Layer 3: Single shared sliding pill
    let target = rects[sel_idx];
    let spec = SpringSpec::EXPRESSIVE_SLIDE_PILL.for_profile(motion);
    let cur_cx = spring(&ctx, id.with("cx"), target.center().x, spec);
    let pill = Rect::from_center_size(pos2(cur_cx, target.center().y), target.size());
    painter.rect_filled(pill, shape::pill(), palette.secondary_container);

    // Layer 4: Labels & clicks
    let mut changed = false;
    for (idx, (lbl, (rect, resp))) in labels.iter().zip(rects.iter().zip(responses.iter())).enumerate() {
        let is_sel = idx == sel_idx;
        let sel_t = spring(
            &ctx,
            id.with(("fg", idx)),
            if is_sel { 1.0 } else { 0.0 },
            SpringSpec::EXPRESSIVE_FAST_EFFECTS,
        );
        let fg = lerp_color(palette.on_surface_variant, palette.on_secondary_container, sel_t);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            lbl,
            if is_sel { font_bold(12.0) } else { crate::fonts::regular(12.0) },
            fg,
        );
        if resp.clicked() && *selected != idx {
            *selected = idx;
            changed = true;
        }
    }

    changed
}

/// Back-clipped reveal dropdown (`SpringSpec::DROPDOWN_REVEAL`, zero border,
/// pill trigger) following `egui-implementation.md` §5.
pub fn reveal_dropdown(
    ui: &mut Ui,
    palette: &Palette,
    id: Id,
    options: &[&str],
    selected: usize,
) -> Option<usize> {
    let ctx = ui.ctx().clone();
    let mut open = ctx.data_mut(|d| d.get_temp::<bool>(id.with("open")).unwrap_or(false));
    let w = ui.available_width().max(140.0);
    let trigger_h = 38.0;

    let (trigger_rect, trigger_resp) = ui.allocate_exact_size(vec2(w, trigger_h), Sense::click());
    if trigger_resp.hovered() {
        ctx.set_cursor_icon(CursorIcon::PointingHand);
    }
    if trigger_resp.clicked() {
        open = !open;
    }

    let hov_a = spring(
        &ctx,
        id.with("hov"),
        if trigger_resp.is_pointer_button_down_on() {
            state_layer::PRESSED
        } else if trigger_resp.hovered() || open {
            state_layer::HOVER
        } else {
            0.0
        },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    let painter = ui.painter();
    painter.rect_filled(trigger_rect, shape::pill(), palette.surface_container_high);
    if hov_a > 0.002 {
        painter.rect_filled(
            trigger_rect,
            shape::pill(),
            Palette::alpha(palette.on_surface, hov_a),
        );
    }
    let current = options.get(selected).copied().unwrap_or("请选择");
    painter.text(
        trigger_rect.left_center() + vec2(16.0, 0.0),
        Align2::LEFT_CENTER,
        current,
        FontId::proportional(14.0),
        palette.on_surface,
    );

    // Chevron indicator rotating smoothly
    let open_t = spring(
        &ctx,
        id.with("t"),
        if open { 1.0 } else { 0.0 },
        SpringSpec::DROPDOWN_REVEAL,
    );
    let chev_c = pos2(trigger_rect.right() - 18.0, trigger_rect.center().y);
    let flip = 1.0 - 2.0 * open_t.clamp(0.0, 1.0);
    let stroke = Stroke::new(1.6_f32, palette.on_surface_variant);
    painter.line_segment(
        [chev_c + vec2(-4.5, -2.0 * flip), chev_c + vec2(0.0, 2.5 * flip)],
        stroke,
    );
    painter.line_segment(
        [chev_c + vec2(0.0, 2.5 * flip), chev_c + vec2(4.5, -2.0 * flip)],
        stroke,
    );

    let mut picked = None;
    if open_t > 0.005 {
        let item_h = 36.0;
        let pad = 6.0;
        let gap = 6.0;
        let panel_h = (options.len().max(1) as f32) * item_h + pad * 2.0;

        // Reference `下拉菜单.ecproj`: clip starts at trigger's vertical center so
        // the popup emerges smoothly from BEHIND the rounded pill trigger cap
        // (zero flat square cut edge!).
        let clip_top = trigger_rect.center().y;
        let clip_rect = Rect::from_min_max(
            pos2(trigger_rect.left() - 2.0, clip_top),
            pos2(trigger_rect.right() + 2.0, trigger_rect.bottom() + gap + panel_h + 12.0),
        );
        let start_y = trigger_rect.center().y - panel_h;
        let end_y = trigger_rect.bottom() + gap;
        let panel_y = start_y + (end_y - start_y) * open_t;
        let panel_rect = Rect::from_min_size(pos2(trigger_rect.left(), panel_y), vec2(w, panel_h));

        let area_resp = Area::new(id.with("popup"))
            .order(Order::Foreground)
            .constrain(false)
            .interactable(open && open_t > 0.5)
            .fixed_pos(panel_rect.min)
            .show(&ctx, |ui| {
                ui.set_clip_rect(clip_rect);
                ui.set_opacity(((open_t - 0.05) / 0.95).clamp(0.0, 1.0));
                ui.painter().rect_filled(
                    panel_rect,
                    CornerRadius::same(16),
                    palette.surface_container_highest,
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(panel_rect.shrink(pad)), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.set_clip_rect(clip_rect);
                    for (i, opt) in options.iter().enumerate() {
                        let is_sel = i == selected;
                        let (r, r_resp) =
                            ui.allocate_exact_size(vec2(ui.available_width(), item_h), Sense::click());
                        if r_resp.hovered() {
                            ctx.set_cursor_icon(CursorIcon::PointingHand);
                        }
                        let ih = spring(
                            &ctx,
                            id.with(("ih", i)),
                            if r_resp.hovered() && !is_sel { state_layer::HOVER } else { 0.0 },
                            SpringSpec::EXPRESSIVE_FAST_EFFECTS,
                        );
                        if is_sel {
                            ui.painter().rect_filled(r, CornerRadius::same(12), palette.secondary_container);
                        } else if ih > 0.002 {
                            ui.painter().rect_filled(
                                r,
                                CornerRadius::same(12),
                                Palette::alpha(palette.on_surface, ih),
                            );
                        }
                        let fg = if is_sel {
                            palette.on_secondary_container
                        } else {
                            palette.on_surface
                        };
                        ui.painter().text(
                            r.left_center() + vec2(12.0, 0.0),
                            Align2::LEFT_CENTER,
                            *opt,
                            if is_sel { font_bold(14.0) } else { FontId::proportional(14.0) },
                            fg,
                        );
                        if r_resp.clicked() {
                            picked = Some(i);
                            open = false;
                        }
                    }
                });
            });

        // Paint the opaque rounded pill trigger cap strictly ABOVE the sliding
        // popup (`Order::Tooltip`) so the popup is curved-masked behind the pill
        // just like `下拉菜单.ecproj`'s AlphaInverted pill matte.
        let cap_painter = ctx.layer_painter(egui::LayerId::new(Order::Tooltip, id.with("cap")));
        cap_painter.rect_filled(trigger_rect, shape::pill(), palette.surface_container_high);
        if hov_a > 0.002 {
            cap_painter.rect_filled(
                trigger_rect,
                shape::pill(),
                Palette::alpha(palette.on_surface, hov_a),
            );
        }
        cap_painter.text(
            trigger_rect.left_center() + vec2(16.0, 0.0),
            Align2::LEFT_CENTER,
            current,
            FontId::proportional(14.0),
            palette.on_surface,
        );
        cap_painter.line_segment(
            [chev_c + vec2(-4.5, -2.0 * flip), chev_c + vec2(0.0, 2.5 * flip)],
            stroke,
        );
        cap_painter.line_segment(
            [chev_c + vec2(0.0, 2.5 * flip), chev_c + vec2(4.5, -2.0 * flip)],
            stroke,
        );

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            open = false;
        } else if !trigger_resp.clicked()
            && ctx.input(|i| i.pointer.any_pressed())
            && let Some(ptr) = ctx.pointer_latest_pos()
            && !area_resp.response.rect.contains(ptr)
            && !trigger_rect.contains(ptr)
        {
            open = false;
        }
    }

    ctx.data_mut(|d| d.insert_temp(id.with("open"), open));
    picked
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |u: u8, v: u8| -> u8 { (f32::from(u) + (f32::from(v) - f32::from(u)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}
