//! App shell: panels, routing and the eframe entry point.

pub mod dialog;
pub mod pages;
pub mod state;

use eframe::egui::{
    self, Frame, Margin, TopBottomPanel, UiBuilder,
};

pub use state::App;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx);
        self.handle_drops(ctx);

        let palette = self.palette.clone();

        TopBottomPanel::top("formatmos_top")
            .exact_height(64.0)
            .frame(
                Frame::NONE
                    .fill(palette.surface)
                    .inner_margin(Margin {
                        left: 16,
                        right: 12,
                        top: 6,
                        bottom: 6,
                    }),
            )
            .show(ctx, |ui| {
                pages::top_bar(self, ui);
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    ui.max_rect().bottom() + 6.0,
                    egui::Stroke::new(1.0_f32, palette.outline_variant),
                );
            });

        egui::SidePanel::left("formatmos_rail")
            .exact_width(232.0)
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(palette.surface)
                    .inner_margin(Margin {
                        left: 12,
                        right: 12,
                        top: 4,
                        bottom: 10,
                    }),
            )
            .show(ctx, |ui| {
                pages::rail(self, ui);
            });

        if let Some(kind) = self.page.kind() {
            TopBottomPanel::bottom("formatmos_actions")
                .exact_height(88.0)
                .frame(
                    Frame::NONE
                        .fill(palette.surface_container_low)
                        .inner_margin(Margin {
                            left: 24,
                            right: 24,
                            top: 14,
                            bottom: 14,
                        }),
                )
                .show(ctx, |ui| {
                    ui.painter().hline(
                        ui.max_rect().x_range(),
                        ui.max_rect().top() - 14.0,
                        egui::Stroke::new(1.0_f32, palette.outline_variant),
                    );
                    pages::action_bar(self, ui, kind);
                });
        }

        let page = self.page;
        // Full-page slides must land exactly on the target rect, so the
        // expressive overshoot is clipped away here.
        let t = self.page_spring.value.clamp(0.0, 1.0);
        let direction = self.page_direction;
        let previous = self.prev_page;

        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(palette.surface)
                    .inner_margin(Margin {
                        left: 28,
                        right: 28,
                        top: 18,
                        bottom: 24,
                    }),
            )
            .show(ctx, |ui| {
                let base = ui.max_rect();

                // The page being left behind keeps sliding up (or down) with a
                // fade; a transparent hit layer on top stops stray clicks.
                if let Some(previous) = previous {
                    let exit = t.clamp(0.0, 1.0);
                    if exit < 0.999 {
                        let rect = base.translate(egui::Vec2::new(
                            0.0,
                            -direction * base.height() * exit,
                        ));
                        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                            ui.set_clip_rect(base);
                            ui.multiply_opacity((1.0 - exit).clamp(0.0, 1.0));
                            ui.push_id(("outgoing", previous.rank()), |ui| {
                                page_body(self, ui, previous);
                            });
                        });
                        ui.interact(
                            base,
                            egui::Id::new("formatmos-page-transition-guard"),
                            egui::Sense::click_and_drag(),
                        );
                    }
                }

                let rect = base.translate(egui::Vec2::new(
                    0.0,
                    direction * base.height() * (1.0 - t),
                ));
                ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                    ui.set_clip_rect(base);
                    ui.push_id(("incoming", page.rank()), |ui| {
                        page_body(self, ui, page);
                    });
                });
            });

        pages::toast(self, ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.settings.save();
        self.engine.stop_all();
    }
}

/// Draws one page body into the given UI, whatever its vertical offset.
fn page_body(app: &mut App, ui: &mut egui::Ui, page: state::Page) {
    match page {
        state::Page::Video => pages::conversion_page(app, ui, crate::core::Kind::Video),
        state::Page::Audio => pages::conversion_page(app, ui, crate::core::Kind::Audio),
        state::Page::Image => pages::conversion_page(app, ui, crate::core::Kind::Image),
        state::Page::Queue => pages::queue_page(app, ui),
        state::Page::Settings => pages::settings_page(app, ui),
    }
}
