//! App shell: frameless rounded M3 window, Vismos-style 3-phase Container-Transform
//! launch splash animation, 5-step responsive navigation, and page routing.

pub mod dialog;
pub mod pages;
pub mod state;

use eframe::egui::{
    self, Color32, CornerRadius, Frame, Id, LayerId, Margin, Order, Stroke, StrokeKind,
    TopBottomPanel, UiBuilder,
};

use crate::ui::{
    Icon, SpringSpec, WindowChromeAction, WindowClass, draw_m3_morphing_polygon,
    handle_window_resize_edges, nav_bottom_bar, nav_rail_list, paint_m3_window_shadow, spring,
    spring_reset, window_title_bar,
};

pub use state::App;

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Transparent swapchain so our custom rounded M3 window shell and
        // expanding Material splash card composite cleanly over the Windows desktop.
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = self.tick(ctx);
        self.handle_drops(ctx);

        let palette = self.palette.clone();
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let screen_rect = ctx.content_rect();
        let shadow_pad = if is_maximized { 0.0 } else { 14.0 };
        let win_rect = screen_rect.shrink(shadow_pad);
        let win_radius: u8 = if is_maximized { 0 } else { 16 };
        let win_class = WindowClass::from_width(win_rect.width());

        // --- Unified Material Design 3 Container-Transform Launch (~1.05s total) ---
        // Mirrors Vismos's exact 3-phase launch choreography:
        // Phase 1 (0.00s -> 0.45s): Compact 216x216 M3 squircle (r=44dp) pops in with
        //                           7-shape morphing polygon loader while CJK fonts load.
        // Phase 2 (0.45s -> ~0.78s): Single unified `active_rect` expands smoothly toward
        //                            `win_rect` (r=16dp). App mounts strictly inside once >= 0.96.
        // Phase 3 (~0.75s -> ~1.08s): Splash veil fades from 1.0 -> 0.0 on the exact same rect.
        let mut splash_expand_t = 1.0_f32;
        let mut splash_veil_alpha = 0.0_f32;
        let mut splash_enter_alpha = 1.0_f32;
        let mut splash_pop_t = 1.0_f32;

        if !self.splash_done {
            self.splash_frames = self.splash_frames.saturating_add(1);
            if self.splash_frames <= 3 {
                spring_reset(ctx, Id::new("m3-splash-pop"), 0.0, 2.4);
                spring_reset(ctx, Id::new("m3-splash-enter"), 0.0, 0.0);
                spring_reset(ctx, Id::new("m3-splash-expand"), 0.0, 0.0);
                spring_reset(ctx, Id::new("m3-splash-fade"), 1.0, 0.0);
                splash_enter_alpha = 0.0;
                splash_pop_t = 0.0;
                splash_expand_t = 0.0;
                splash_veil_alpha = 1.0;
            } else {
                self.splash_elapsed += dt.min(0.033);
                let start_expand = self.splash_elapsed >= 0.45 && self.fonts_ready;
                splash_pop_t = spring(
                    ctx,
                    Id::new("m3-splash-pop"),
                    1.0,
                    SpringSpec::EXPRESSIVE_FAST_SPATIAL,
                );
                splash_enter_alpha = spring(
                    ctx,
                    Id::new("m3-splash-enter"),
                    1.0,
                    SpringSpec {
                        damping: 1.0,
                        stiffness: 520.0,
                    },
                )
                .clamp(0.0, 1.0);
                splash_expand_t = spring(
                    ctx,
                    Id::new("m3-splash-expand"),
                    if start_expand { 1.0 } else { 0.0 },
                    SpringSpec {
                        damping: 0.94,
                        stiffness: 360.0,
                    },
                );
                let start_fade = start_expand && splash_expand_t >= 0.97;
                splash_veil_alpha = spring(
                    ctx,
                    Id::new("m3-splash-fade"),
                    if start_fade { 0.0 } else { 1.0 },
                    SpringSpec {
                        damping: 1.0,
                        stiffness: 340.0,
                    },
                );
                if start_fade && splash_expand_t >= 0.995 && splash_veil_alpha <= 0.008 {
                    self.splash_done = true;
                }
            }
        }

        let (active_rect, active_radius, expand_frac) = if self.splash_done {
            (win_rect, win_radius, 1.0_f32)
        } else {
            let pop = 0.84 + 0.16 * splash_pop_t.clamp(0.0, 1.15);
            let card_side = 216.0 * pop;
            let ex = splash_expand_t.clamp(0.0, 1.0);
            let cur_w = card_side + (win_rect.width() - card_side) * ex;
            let cur_h = card_side + (win_rect.height() - card_side) * ex;
            let r = (44.0 + (f32::from(win_radius) - 44.0) * ex)
                .clamp(0.0, 52.0)
                .round() as u8;
            (
                egui::Rect::from_center_size(win_rect.center(), egui::vec2(cur_w, cur_h)),
                r,
                ex,
            )
        };

        let reveal_app = self.splash_done || expand_frac >= 0.96;

        if !reveal_app {
            // Keep outside of the expanding splash card 100% transparent desktop,
            // and silently warm up common CJK glyphs behind the opaque splash card.
            egui::CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| {
                    if self.fonts_ready && !self.glyphs_warmed {
                        let _ = ui.painter().layout_no_wrap(
                            "格式转换任务队列设置视频音频图片输出编码封装质量分辨率帧率音轨硬件加速引擎路径命名策略外观深色模式开始转换"
                                .into(),
                            egui::FontId::proportional(14.0),
                            Color32::TRANSPARENT,
                        );
                        self.glyphs_warmed = true;
                    }
                });
        } else {
            if self.splash_done {
                handle_window_resize_edges(ctx, win_rect, is_maximized);
            }

            // Root transparent viewport container: paints ONE unified M3 drop shadow +
            // rounded surface base on `active_rect`, then renders every panel inside!
            egui::CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| {
                    if !is_maximized {
                        paint_m3_window_shadow(
                            ui.painter(),
                            active_rect,
                            active_radius,
                            self.settings.dark,
                            1.0,
                        );
                    }
                    ui.painter().rect_filled(
                        active_rect,
                        CornerRadius::same(active_radius),
                        palette.surface_container_low,
                    );

                    ui.scope_builder(UiBuilder::new().max_rect(active_rect), |ui| {
                        ui.set_clip_rect(active_rect);

                        // 1. Custom frameless M3 Title Bar (rounded top corners, zero stroke)
                        TopBottomPanel::top("formatmos_titlebar")
                            .exact_height(48.0)
                            .show_separator_line(false)
                            .frame(
                                Frame::NONE
                                    .fill(palette.surface_container_low)
                                    .corner_radius(CornerRadius {
                                        nw: active_radius,
                                        ne: active_radius,
                                        sw: 0,
                                        se: 0,
                                    }),
                            )
                            .show_inside(ui, |ui| {
                                match window_title_bar(
                                    ui,
                                    &palette,
                                    "Formatmos",
                                    "智能格式转换工作台",
                                    self.settings.dark,
                                    is_maximized,
                                ) {
                                    WindowChromeAction::ToggleTheme => {
                                        self.settings.dark = !self.settings.dark;
                                        self.settings.save();
                                        self.refresh_palette(ctx);
                                    }
                                    WindowChromeAction::Minimize => {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                                    }
                                    WindowChromeAction::ToggleMaximize => {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(
                                            !is_maximized,
                                        ));
                                    }
                                    WindowChromeAction::Close => {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                    WindowChromeAction::None => {}
                                }
                            });

                        // 2. Responsive Navigation (Bottom Bar / Collapsed Rail / Expanded Rail)
                        let staged_count = self.staged.len();
                        let pending_jobs = self.pending_jobs();
                        let nav_items = [
                            (
                                state::Page::Convert,
                                Icon::Compare,
                                state::Page::Convert.nav_label(),
                                Some(staged_count),
                            ),
                            (
                                state::Page::Queue,
                                Icon::Queue,
                                state::Page::Queue.nav_label(),
                                Some(pending_jobs),
                            ),
                            (
                                state::Page::Settings,
                                Icon::Settings,
                                state::Page::Settings.nav_label(),
                                None,
                            ),
                        ];

                        match win_class {
                            WindowClass::Compact => {
                                TopBottomPanel::bottom("formatmos_bottom_nav")
                                    .exact_height(64.0)
                                    .show_separator_line(false)
                                    .frame(
                                        Frame::NONE
                                            .fill(palette.surface_container)
                                            .corner_radius(CornerRadius {
                                                nw: 0,
                                                ne: 0,
                                                sw: active_radius,
                                                se: active_radius,
                                            })
                                            .inner_margin(Margin::symmetric(8, 4)),
                                    )
                                    .show_inside(ui, |ui| {
                                        let mut target = self.page;
                                        if nav_bottom_bar(
                                            ui,
                                            &palette,
                                            Id::new("fm-bottom-nav"),
                                            &nav_items,
                                            &mut target,
                                            self.settings.motion,
                                        ) {
                                            self.go(target);
                                        }
                                    });
                            }
                            WindowClass::Medium => {
                                egui::SidePanel::left("formatmos_rail_collapsed")
                                    .exact_width(80.0)
                                    .resizable(false)
                                    .show_separator_line(false)
                                    .frame(
                                        Frame::NONE
                                            .fill(palette.surface_container_low)
                                            .corner_radius(CornerRadius {
                                                nw: 0,
                                                ne: 0,
                                                sw: active_radius,
                                                se: 0,
                                            })
                                            .inner_margin(Margin::symmetric(8, 12)),
                                    )
                                    .show_inside(ui, |ui| {
                                        let mut target = self.page;
                                        if nav_rail_list(
                                            ui,
                                            &palette,
                                            Id::new("fm-nav-rail"),
                                            &nav_items,
                                            &mut target,
                                            false,
                                            self.settings.motion,
                                        ) {
                                            self.go(target);
                                        }
                                    });
                            }
                            WindowClass::Expanded | WindowClass::Large | WindowClass::ExtraLarge => {
                                egui::SidePanel::left("formatmos_rail_expanded")
                                    .exact_width(220.0)
                                    .resizable(false)
                                    .show_separator_line(false)
                                    .frame(
                                        Frame::NONE
                                            .fill(palette.surface_container_low)
                                            .corner_radius(CornerRadius {
                                                nw: 0,
                                                ne: 0,
                                                sw: active_radius,
                                                se: 0,
                                            })
                                            .inner_margin(Margin {
                                                left: 12,
                                                right: 12,
                                                top: 8,
                                                bottom: 12,
                                            }),
                                    )
                                    .show_inside(ui, |ui| {
                                        let mut target = self.page;
                                        if nav_rail_list(
                                            ui,
                                            &palette,
                                            Id::new("fm-nav-rail"),
                                            &nav_items,
                                            &mut target,
                                            true,
                                            self.settings.motion,
                                        ) {
                                            self.go(target);
                                        }
                                        ui.with_layout(
                                            egui::Layout::bottom_up(egui::Align::Min),
                                            |ui| {
                                                pages::engine_footer(self, ui, &palette);
                                            },
                                        );
                                    });
                            }
                        }

                        // 3. Bottom Action Dock on Convert page (pure tonal layer, zero border)
                        if self.page == state::Page::Convert {
                            let bottom_r = if matches!(win_class, WindowClass::Compact) {
                                0
                            } else {
                                active_radius
                            };
                            TopBottomPanel::bottom("formatmos_actions")
                                .exact_height(76.0)
                                .show_separator_line(false)
                                .frame(
                                    Frame::NONE
                                        .fill(palette.surface_container)
                                        .corner_radius(CornerRadius {
                                            nw: 0,
                                            ne: 0,
                                            sw: 0,
                                            se: bottom_r,
                                        })
                                        .inner_margin(Margin::symmetric(20, 12)),
                                )
                                .show_inside(ui, |ui| {
                                    pages::action_bar(self, ui);
                                });
                        }

                        // 4. Main Content Stage (rounded inner top-left corner on desktop)
                        let stage_margin = if matches!(win_class, WindowClass::Compact) {
                            16
                        } else {
                            24
                        };
                        let stage_br = if self.page == state::Page::Convert
                            || matches!(win_class, WindowClass::Compact)
                        {
                            0
                        } else {
                            active_radius
                        };
                        let page = self.page;
                        let t = self.page_spring.value.clamp(0.0, 1.0);
                        let direction = self.page_direction;
                        let previous = self.prev_page;

                        egui::CentralPanel::default()
                            .frame(
                                Frame::NONE
                                    .fill(palette.surface)
                                    .corner_radius(CornerRadius {
                                        nw: if matches!(win_class, WindowClass::Compact) { 0 } else { 16 },
                                        ne: 0,
                                        sw: 0,
                                        se: stage_br,
                                    })
                                    .inner_margin(Margin {
                                        left: stage_margin,
                                        right: stage_margin,
                                        top: 20,
                                        bottom: 20,
                                    }),
                            )
                            .show_inside(ui, |ui| {
                                let base = ui.max_rect();

                                if let Some(previous) = previous {
                                    let exit = t.clamp(0.0, 1.0);
                                    if exit < 0.999 {
                                        let rect = base.translate(egui::Vec2::new(
                                            0.0,
                                            -direction * base.height() * 0.12 * exit,
                                        ));
                                        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                                            ui.set_clip_rect(base);
                                            ui.multiply_opacity((1.0 - exit).clamp(0.0, 1.0));
                                            ui.push_id(("outgoing", previous.rank()), |ui| {
                                                page_body(self, ui, previous, win_class);
                                            });
                                        });
                                    }
                                }

                                let rect = base.translate(egui::Vec2::new(
                                    0.0,
                                    direction * base.height() * 0.12 * (1.0 - t),
                                ));
                                ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                                    ui.set_clip_rect(base);
                                    ui.push_id(("incoming", page.rank()), |ui| {
                                        page_body(self, ui, page, win_class);
                                    });
                                });
                            });
                    });
                });
        }

        // --- Render Vismos-style M3 Launch Splash Overlay on EXACT SAME `active_rect` ---
        let effective_veil = (splash_enter_alpha * splash_veil_alpha).clamp(0.0, 1.0);
        if !self.splash_done && effective_veil > 0.004 {
            let veil_a = (effective_veil * 255.0).round() as u8;
            let content_a = (effective_veil.powf(1.4) * 255.0).round() as u8;

            let splash_painter = ctx.layer_painter(LayerId::new(
                Order::Tooltip,
                Id::new("m3-launch-splash"),
            ));

            if !reveal_app {
                paint_m3_window_shadow(
                    &splash_painter,
                    active_rect,
                    active_radius,
                    self.settings.dark,
                    effective_veil,
                );
            }

            let bg_col = Color32::from_rgba_unmultiplied(
                palette.surface_container.r(),
                palette.surface_container.g(),
                palette.surface_container.b(),
                veil_a,
            );
            splash_painter.rect_filled(active_rect, CornerRadius::same(active_radius), bg_col);

            if !reveal_app {
                let border_col = Color32::from_rgba_unmultiplied(
                    palette.outline_variant.r(),
                    palette.outline_variant.g(),
                    palette.outline_variant.b(),
                    veil_a,
                );
                splash_painter.rect_stroke(
                    active_rect.shrink(0.5),
                    CornerRadius::same(active_radius),
                    Stroke::new(1.0_f32, border_col),
                    StrokeKind::Inside,
                );
            }

            if content_a > 4 {
                let poly_center = active_rect.center() - egui::vec2(0.0, 14.0);
                let halo_col = Color32::from_rgba_unmultiplied(
                    palette.primary_container.r(),
                    palette.primary_container.g(),
                    palette.primary_container.b(),
                    content_a,
                );
                let poly_col = Color32::from_rgba_unmultiplied(
                    palette.primary.r(),
                    palette.primary.g(),
                    palette.primary.b(),
                    content_a,
                );
                let text_col = Color32::from_rgba_unmultiplied(
                    palette.on_surface.r(),
                    palette.on_surface.g(),
                    palette.on_surface.b(),
                    content_a,
                );

                let badge_scale = 1.0 + expand_frac * 0.14;
                splash_painter.circle_filled(poly_center, 44.0 * badge_scale, halo_col);
                draw_m3_morphing_polygon(
                    ctx,
                    &splash_painter,
                    Id::new("m3-splash-poly-step"),
                    poly_center,
                    29.0 * badge_scale,
                    self.splash_elapsed,
                    poly_col,
                );
                splash_painter.text(
                    poly_center + egui::vec2(0.0, 68.0 * badge_scale),
                    egui::Align2::CENTER_CENTER,
                    "Formatmos",
                    crate::fonts::bold(16.0),
                    text_col,
                );
            }
        }

        if self.splash_done {
            pages::toast(self, ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.settings.save();
        self.engine.stop_all();
    }
}

/// Draws one page body into the given UI.
fn page_body(app: &mut App, ui: &mut egui::Ui, page: state::Page, win_class: WindowClass) {
    match page {
        state::Page::Convert => pages::convert_page(app, ui, win_class),
        state::Page::Queue => pages::queue_page(app, ui),
        state::Page::Settings => pages::settings_page(app, ui),
    }
}
