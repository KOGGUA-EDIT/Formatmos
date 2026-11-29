//! Page bodies: the three converters, the queue and settings.

use eframe::egui::{
    self, Align, Layout, Rect, ScrollArea, Sense, Stroke, StrokeKind, UiBuilder, Vec2,
};

use crate::app::state::{
    count_for, reveal, seed_swatch, App, JobStatus, Page, SEEDS,
};
use crate::core::{
    AudioFormat, AudioTrack, Container, FrameRate, ImageFormat, ImageSize, Kind, Resolution,
    VideoCodec,
};
use crate::ui::{
    self, body_small, card, check_fab, drawer_select, drop_zone, expressive_slider, font_bold,
    icon_button, inset_divider, label, list_card, nav_item, option_grid, paint_icon, path_field,
    plain_card, polygon_loader_at, slider, status_pill, switch_row, text_field, title_small,
    wave_progress, CardKind, Icon, Palette, StatusTone,
};

// ------------------------------------------------------------- scaffolding --

/// Page title block: headline + supporting line.
fn page_header(ui: &mut egui::Ui, palette: &Palette, page: Page) {
    ui.label(
        egui::RichText::new(page.title())
            .font(font_bold(30.0))
            .color(palette.on_surface),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(page.subtitle())
            .font(crate::fonts::regular(13.0))
            .color(palette.on_surface_variant),
    );
    ui.add_space(20.0);
}

fn split_columns(ui: &mut egui::Ui, right_width: f32) -> (Rect, Rect) {
    let avail = ui.available_rect_before_wrap();
    let gap = 24.0;
    let right_rect = Rect::from_min_size(
        egui::pos2(avail.right() - right_width, avail.top()),
        Vec2::new(right_width, avail.height()),
    );
    let left_rect = Rect::from_min_max(avail.min, egui::pos2(right_rect.left() - gap, avail.bottom()));
    (left_rect, right_rect)
}

fn column_scope(ui: &mut egui::Ui, rect: Rect, salt: &'static str, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_width(rect.width());
            ScrollArea::vertical()
                .id_salt(salt)
                .auto_shrink([false, false])
                .show(ui, add);
        },
    );
}


fn column_scope_fixed(
    ui: &mut egui::Ui,
    rect: Rect,
    clip: Rect,
    add: impl FnOnce(&mut egui::Ui),
) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.set_width(rect.width());
            ui.set_clip_rect(clip);
            add(ui);
        },
    );
}

// ---------------------------------------------------------------- convert --

/// The shared body of the three conversion pages.
pub fn conversion_page(app: &mut App, ui: &mut egui::Ui, kind: Kind) {
    let palette = app.palette.clone();
    let header_page = match kind {
        Kind::Video => Page::Video,
        Kind::Audio => Page::Audio,
        Kind::Image => Page::Image,
    };
    page_header(ui, &palette, header_page);

    let right_width = 336.0;
    let ctx = ui.ctx().clone();
    let mut remove: Option<usize> = None;
    let mut pick = false;

    let (left_rect, right_rect) = split_columns(ui, right_width);
    let footer_rect = Rect::from_min_max(
        egui::pos2(right_rect.left(), right_rect.bottom() - 44.0),
        right_rect.max,
    );
    let right_scroll = Rect::from_min_max(
        right_rect.min,
        egui::pos2(right_rect.right(), footer_rect.top() - 12.0),
    );

    // The settings panel slides in from the right edge on every page entry.
    let slide = app.panel_spring.value.clamp(0.0, 1.0);
    let shift = (1.0 - slide) * (right_width + 48.0);

    column_scope(ui, left_rect, "convert_left", |ui| {
            if drop_zone(
                ui,
                &palette,
                egui::Id::new(("drop", kind as u8)),
                &format!("把{}拖到这里", kind.label()),
                "或点击选择文件 · 支持批量",
            )
            .clicked()
            {
                pick = true;
            }

            ui.add_space(20.0);

            let indices = app.staged_for(kind);
            let count = indices.len();
            list_card(ui, &palette, |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        egui::RichText::new(format!("待转换  {count}"))
                            .font(font_bold(14.0))
                            .color(palette.on_surface),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(12.0);
                        if count > 0 {
                            ui.label(body_small(
                                &palette,
                                ui::human_size(app.staged_bytes(kind)),
                            ));
                        }
                    });
                });
                ui.add_space(6.0);

                if count == 0 {
                    empty_state(ui, &palette, kind);
                } else {
                    for (position, index) in indices.iter().enumerate() {
                        if position > 0 {
                            inset_divider(ui, &palette);
                        }
                        if file_row(ui, &palette, app, *index) {
                            remove = Some(*index);
                        }
                    }
                }
                ui.add_space(4.0);
            });
        });
    column_scope_fixed(
        ui,
        right_scroll.translate(egui::Vec2::new(shift, 0.0)),
        right_scroll,
        |ui| settings_panel(app, ui, kind, &ctx),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(footer_rect.translate(egui::Vec2::new(shift, 0.0)))
            .layout(Layout::left_to_right(Align::Min)),
        |ui| {
            ui.set_width(footer_rect.width());
            ui.set_clip_rect(footer_rect);
            output_footer(app, ui, &palette);
        },
    );

    if let Some(index) = remove {
        app.remove_staged(index);
    }
    if pick {
        let paths = crate::app::dialog::pick_media(Some(&app.settings.last_dir));
        if !paths.is_empty()
            && let Some(first) = paths.first().and_then(|path| path.parent())
        {
            app.settings.last_dir = first.display().to_string();
        }
        app.add_files(paths, kind);
    }
}

fn empty_state(ui: &mut egui::Ui, palette: &Palette, kind: Kind) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), 28.0, palette.surface_container_highest);
        paint_icon(
            painter,
            icon_for(kind),
            Rect::from_center_size(rect.center(), Vec2::splat(26.0)),
            palette.on_surface_variant,
        );
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(kind.empty_hint())
                .font(crate::fonts::regular(13.0))
                .color(palette.on_surface_variant),
        );
        ui.add_space(20.0);
    });
}

fn icon_for(kind: Kind) -> Icon {
    match kind {
        Kind::Video => Icon::Film,
        Kind::Audio => Icon::Music,
        Kind::Image => Icon::Image,
    }
}

/// One staged file row; returns true when the remove button was pressed.
fn file_row(ui: &mut egui::Ui, palette: &Palette, app: &App, index: usize) -> bool {
    let file = &app.staged[index];
    let mut removed = false;
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 76.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::ZERO,
            Palette::alpha(palette.on_surface, ui::state_layer::HOVER),
        );
    }

    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(16.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );

    let is_image = matches!(file.kind, Kind::Image);
    let (tile_rect, _) = child.allocate_exact_size(
        Vec2::splat(if is_image { 44.0 } else { 40.0 }),
        Sense::hover(),
    );
    let painter = child.painter().clone();
    painter.rect_filled(tile_rect, egui::CornerRadius::same(12), palette.secondary_container);
    paint_icon(
        &painter,
        icon_for(file.kind),
        Rect::from_center_size(tile_rect.center(), Vec2::splat(20.0)),
        palette.on_secondary_container,
    );

    child.add_space(14.0);
    let actions_width = 48.0;
    let text_width = (child.available_width() - actions_width).max(120.0);
    child.allocate_ui_with_layout(
        Vec2::new(text_width, 48.0),
        Layout::top_down(Align::Min),
        |ui| {
            let name = file.name();
            ui.add(
                egui::Label::new(
                    egui::RichText::new(name.clone())
                        .font(font_bold(14.0))
                        .color(palette.on_surface),
                )
                .truncate(),
            );
            let summary = file.summary();
            if !summary.is_empty() {
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(body_small(palette, summary.clone())).truncate(),
                );
            }
        },
    );

    let response = child
        .with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(4.0);
            if icon_button(ui, palette, Icon::Close).clicked() {
                removed = true;
            }
        })
        .response;

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    removed
}

fn settings_panel(app: &mut App, ui: &mut egui::Ui, kind: Kind, ctx: &egui::Context) {
    let palette = app.palette.clone();
    let height = ui.available_height();
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), height),
        Layout::top_down(Align::Min),
        |ui| {
            card(ui, &palette, CardKind::Filled, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "输出设置"));
                ui.add_space(12.0);
                let body = ui.available_height();
                let out = ScrollArea::vertical()
                    .id_salt("settings_body")
                    .max_height(body)
                    .auto_shrink([false, false])
                    .show(ui, |ui| settings_body(app, ui, kind, ctx, &palette));

                // Fade the content out under the pinned header instead of
                // letting rows get guillotined at the clip edge.
                if out.state.offset.y > 0.5 {
                    let top = out.inner_rect.top();
                    let width = out.inner_rect.width();
                    let left = out.inner_rect.left();
                    let fade = 54.0;
                    let solid = palette.surface_container;
                    let clear = egui::Color32::from_rgba_unmultiplied(
                        solid.r(),
                        solid.g(),
                        solid.b(),
                        0,
                    );
                    let mut mesh = egui::epaint::Mesh::default();
                    mesh.colored_vertex(egui::pos2(left, top), solid);
                    mesh.colored_vertex(egui::pos2(left + width, top), solid);
                    mesh.colored_vertex(egui::pos2(left + width, top + fade), clear);
                    mesh.colored_vertex(egui::pos2(left, top + fade), clear);
                    mesh.add_triangle(0, 1, 2);
                    mesh.add_triangle(0, 2, 3);
                    ui.painter().add(egui::Shape::mesh(mesh));
                }
                if out.content_size.y > out.inner_rect.height() + 1.0 {
                    let bottom = out.inner_rect.bottom();
                    let left = out.inner_rect.left();
                    let width = out.inner_rect.width();
                    let fade = 28.0;
                    let solid = palette.surface_container;
                    let clear = egui::Color32::from_rgba_unmultiplied(
                        solid.r(),
                        solid.g(),
                        solid.b(),
                        0,
                    );
                    let mut mesh = egui::epaint::Mesh::default();
                    mesh.colored_vertex(egui::pos2(left, bottom - fade), clear);
                    mesh.colored_vertex(egui::pos2(left + width, bottom - fade), clear);
                    mesh.colored_vertex(egui::pos2(left + width, bottom), solid);
                    mesh.colored_vertex(egui::pos2(left, bottom), solid);
                    mesh.add_triangle(0, 1, 2);
                    mesh.add_triangle(0, 2, 3);
                    ui.painter().add(egui::Shape::mesh(mesh));
                }
            });
        },
    );
}

fn settings_body(app: &mut App, ui: &mut egui::Ui, kind: Kind, ctx: &egui::Context, palette: &Palette) {
    ui.set_width(ui.available_width());
    match kind {
            Kind::Video => {
                section(ui, &palette, "编码");
                let codecs = VideoCodec::ALL;
                let labels: Vec<&str> = codecs.iter().map(|codec| codec.label()).collect();
                if let Some(index) = drawer_select(
                    ui,
                    &palette,
                    "vcodec",
                    "视频编码",
                    app.video.format.codec.label(),
                    &labels,
                ) {
                    app.video.format.set_codec(codecs[index]);
                }

                ui.add_space(16.0);
                section(ui, &palette, "封装");
                let containers = Container::ALL;
                let labels: Vec<&str> = containers.iter().map(|value| value.label()).collect();
                if let Some(index) = drawer_select(
                    ui,
                    &palette,
                    "vcontainer",
                    "文件封装",
                    app.video.format.container.label(),
                    &labels,
                ) {
                    app.video.format.set_container(containers[index]);
                }
                ui.add_space(10.0);
                ui.label(body_small(
                    &palette,
                    &format!(
                        "输出 {}，扩展名 .{}",
                        app.video.format.label(),
                        app.video.format.extension()
                    ),
                ));

                if app.video.format.uses_quality() {
                    ui.add_space(20.0);
                    quality_slider(ui, &palette, &mut app.video.quality, 16.0, 32.0, "CRF");
                } else {
                    ui.add_space(16.0);
                    ui.label(body_small(
                        &palette,
                        "ProRes 422 HQ 为固定高质量中间编码，无需质量参数。",
                    ));
                }

                ui.add_space(20.0);
                section(ui, &palette, "分辨率");
                let mut resolution = Resolution::ALL
                    .iter()
                    .position(|value| *value == app.video.resolution)
                    .unwrap_or(0);
                let labels: Vec<&str> = Resolution::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, &palette, "vres", &labels, &mut resolution, 3) {
                    app.video.resolution = Resolution::ALL[resolution];
                }

                ui.add_space(20.0);
                section(ui, &palette, "帧率");
                let mut fps = FrameRate::ALL
                    .iter()
                    .position(|value| *value == app.video.fps)
                    .unwrap_or(0);
                let labels: Vec<&str> = FrameRate::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, &palette, "vfps", &labels, &mut fps, 4) {
                    app.video.fps = FrameRate::ALL[fps];
                }

                ui.add_space(20.0);
                section(ui, &palette, "音轨");
                let mut track = AudioTrack::ALL
                    .iter()
                    .position(|value| *value == app.video.audio)
                    .unwrap_or(0);
                let labels: Vec<&str> = AudioTrack::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, &palette, "vaudio", &labels, &mut track, 4) {
                    app.video.audio = AudioTrack::ALL[track];
                }

                if app.video.format.supports_hardware() {
                    ui.add_space(12.0);
                    let mut hardware = app.video.hardware;
                    let response = switch_row(
                        ui,
                        &palette,
                        "硬件加速",
                        "NVIDIA NVENC，速度快但同画质体积略大",
                        &mut hardware,
                    );
                    if response.changed() {
                        app.video.hardware = hardware;
                    }
                }
            }
            Kind::Audio => {
                section(ui, &palette, "格式");
                let mut selected = AudioFormat::ALL
                    .iter()
                    .position(|format| *format == app.audio.format)
                    .unwrap_or(0);
                let labels: Vec<&str> = AudioFormat::ALL.iter().map(|f| f.label()).collect();
                if option_grid(ui, &palette, "afmt", &labels, &mut selected, 3) {
                    app.audio.format = AudioFormat::ALL[selected];
                    if let Some(first) = app.audio.format.bitrates().first() {
                        app.audio.bitrate = *first;
                    }
                }

                let bitrates = app.audio.format.bitrates();
                if !bitrates.is_empty() {
                    ui.add_space(20.0);
                    section(ui, &palette, "码率");
                    let mut selected = bitrates
                        .iter()
                        .position(|value| *value == app.audio.bitrate)
                        .unwrap_or(1);
                    let labels: Vec<String> =
                        bitrates.iter().map(|value| format!("{value}k")).collect();
                    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
                    if option_grid(ui, &palette, "abit", &labels, &mut selected, 4) {
                        app.audio.bitrate = bitrates[selected];
                    }
                } else {
                    ui.add_space(16.0);
                    ui.label(body_small(&palette, "该格式为无损，码率由内容决定。"));
                }

                ui.add_space(12.0);
                let mut stereo = app.audio.stereo;
                let response = switch_row(
                    ui,
                    &palette,
                    "立体声",
                    "关闭则保留原始声道布局",
                    &mut stereo,
                );
                if response.changed() {
                    app.audio.stereo = stereo;
                }
            }
            Kind::Image => {
                section(ui, &palette, "格式");
                let mut selected = ImageFormat::ALL
                    .iter()
                    .position(|format| *format == app.image.format)
                    .unwrap_or(0);
                let labels: Vec<&str> = ImageFormat::ALL.iter().map(|f| f.label()).collect();
                if option_grid(ui, &palette, "ifmt", &labels, &mut selected, 3) {
                    app.image.format = ImageFormat::ALL[selected];
                }

                if app.image.format.uses_quality() {
                    ui.add_space(20.0);
                    quality_slider(ui, &palette, &mut app.image.quality, 1.0, 100.0, "质量");
                } else {
                    ui.add_space(16.0);
                    ui.label(body_small(&palette, "该格式为无损，质量参数不生效。"));
                }

                ui.add_space(20.0);
                section(ui, &palette, "尺寸");
                let mut size = ImageSize::ALL
                    .iter()
                    .position(|value| *value == app.image.size)
                    .unwrap_or(0);
                let labels: Vec<&str> = ImageSize::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, &palette, "isize", &labels, &mut size, 3) {
                    let picked = ImageSize::ALL[size];
                    if picked == ImageSize::Custom && app.image.size != ImageSize::Custom {
                        app.reveal_custom = true;
                    }
                    app.image.size = picked;
                }

                if app.image.size == ImageSize::Custom {
                    ui.add_space(14.0);
                    let top = ui.cursor().top();
                    custom_size_fields(app, ui, &palette);
                    if app.reveal_custom {
                        let rect = ui.min_rect();
                        ui.scroll_to_rect(
                            egui::Rect::from_min_max(
                                egui::pos2(rect.left(), top),
                                egui::pos2(rect.right(), rect.bottom()),
                            )
                            .expand2(egui::vec2(0.0, 8.0)),
                            Some(egui::Align::BOTTOM),
                        );
                        app.reveal_custom = false;
                    }
                }
            }
        }
    ui.add_space(8.0);
    let _ = ctx;
}

/// Pinned footer under the settings card: the folder every file is written to.
fn output_footer(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    let radius = egui::CornerRadius::same(12);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, palette.surface_container_high);
    ui::StateLayer::paint(ui, rect, radius, palette.on_surface, &response);
    paint_icon(
        &painter,
        Icon::Folder,
        Rect::from_min_size(
            egui::pos2(rect.left() + 14.0, rect.center().y - 9.0),
            Vec2::splat(18.0),
        ),
        palette.on_surface_variant,
    );

    let target = app.settings.output_dir.trim();
    let text = if target.is_empty() {
        "输出到：与源文件同目录".to_owned()
    } else {
        format!("输出到：{}", shorten_path(target, 30))
    };
    painter.text(
        egui::pos2(rect.left() + 40.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        crate::fonts::regular(12.5),
        palette.on_surface,
    );

    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked()
        && let Some(folder) = crate::app::dialog::pick_folder(Some(&app.settings.output_dir))
    {
        app.settings.output_dir = folder.display().to_string();
        app.settings.save();
    }
}

/// Keeps the head of a path readable and elides the middle.
fn shorten_path(path: &str, budget: usize) -> String {
    let count = path.chars().count();
    if count <= budget {
        return path.to_owned();
    }
    let tail: String = path
        .chars()
        .rev()
        .take(budget.saturating_sub(6))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("…\\{tail}")
}

fn section(ui: &mut egui::Ui, palette: &Palette, title: &str) {
    ui.label(label(palette, title));
    ui.add_space(8.0);
}

fn quality_slider(
    ui: &mut egui::Ui,
    palette: &Palette,
    value: &mut u8,
    min: f32,
    max: f32,
    name: &str,
) {
    ui.horizontal(|ui| {
        ui.label(label(palette, name));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                egui::RichText::new(value.to_string())
                    .font(font_bold(13.0))
                    .color(palette.on_surface),
            );
        });
    });
    let mut as_float = f32::from(*value);
    let width = ui.available_width();
    expressive_slider(ui, palette, &mut as_float, min..=max, width);
    *value = as_float.round().clamp(min, max) as u8;
    ui.add_space(4.0);
    ui.label(body_small(
        palette,
        if name == "CRF" {
            "数值越小越清晰、体积越大（18–28 常用）"
        } else {
            "数值越高画质越好、体积越大"
        },
    ));
}

/// Width × height fields shown when the image size is "自定义".
fn custom_size_fields(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let field_width = ((ui.available_width() - 8.0) / 2.0).max(110.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.vertical(|ui| {
            ui.label(body_small(palette, "宽度 px"));
            ui.add_space(2.0);
            let response = text_field(
                ui,
                palette,
                egui::Id::new("image-custom-width"),
                &mut app.image_width_text,
                "1920",
                field_width,
            );
            if response.changed()
                && let Ok(value) = app.image_width_text.trim().parse::<u32>()
            {
                app.image.custom_width = value.clamp(16, 8192);
            }
        });
        ui.vertical(|ui| {
            ui.label(body_small(palette, "高度 px"));
            ui.add_space(2.0);
            let response = text_field(
                ui,
                palette,
                egui::Id::new("image-custom-height"),
                &mut app.image_height_text,
                "1080",
                field_width,
            );
            if response.changed()
                && let Ok(value) = app.image_height_text.trim().parse::<u32>()
            {
                app.image.custom_height = value.clamp(16, 8192);
            }
        });
    });
    ui.add_space(4.0);
    ui.label(body_small(
        palette,
        &format!(
            "将缩放到 {} × {}（16–8192，自动取偶数）",
            app.image.custom_width, app.image.custom_height
        ),
    ));
}

// ------------------------------------------------------------------ queue --

/// The task queue.
pub fn queue_page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    page_header(ui, &palette, Page::Queue);

    let pending = app.pending_jobs();
    let done = app
        .jobs
        .iter()
        .filter(|job| job.status == JobStatus::Done)
        .count();

    ui.horizontal(|ui| {
        ui.label(body_small(
            &palette,
            &format!("{} 进行中 · {} 已完成 · 共 {} 个", pending, done, app.jobs.len()),
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::text_button(ui, &palette, "清空已完成").clicked() {
                app.clear_finished();
            }
        });
    });
    ui.add_space(12.0);

    if app.jobs.is_empty() {
        let response = list_card(ui, &palette, |ui| {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 32.0, palette.surface_container_highest);
                paint_icon(
                    ui.painter(),
                    Icon::Queue,
                    Rect::from_center_size(rect.center(), Vec2::splat(28.0)),
                    palette.on_surface_variant,
                );
                ui.add_space(14.0);
                ui.label(
                    egui::RichText::new("队列还是空的")
                        .font(font_bold(16.0))
                        .color(palette.on_surface),
                );
                ui.add_space(4.0);
                ui.label(body_small(&palette, "回到转换页添加文件并按「开始转换」。"));
                ui.add_space(8.0);
                if ui::tonal_button(ui, &palette, "去添加文件").clicked() {
                    app.go(Page::Video);
                }
                ui.add_space(48.0);
            });
        });
        let _ = response;
        return;
    }

    let mut cancel: Option<usize> = None;
    let mut retry: Option<usize> = None;
    let mut remove: Option<usize> = None;

    list_card(ui, &palette, |ui| {
        ui.add_space(6.0);
        for index in 0..app.jobs.len() {
            if index > 0 {
                inset_divider(ui, &palette);
            }
            let job = &app.jobs[index];
            let width = ui.available_width();
            let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 124.0), Sense::hover());
            let painter = ui.painter().clone();
            if response.hovered() {
                painter.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    Palette::alpha(palette.on_surface, ui::state_layer::HOVER),
                );
            }

            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect.shrink2(Vec2::new(16.0, 12.0)))
                    .layout(Layout::left_to_right(Align::Min)),
            );

            let (tile, _) = child.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
            child.painter().rect_filled(tile, egui::CornerRadius::same(12), palette.surface_container_high);
            if job.status == JobStatus::Running {
                polygon_loader_at(&child, tile.center(), 13.0, palette.primary);
            } else {
                paint_icon(
                    &child.painter().clone(),
                    icon_for(job.kind),
                    Rect::from_center_size(tile.center(), Vec2::splat(20.0)),
                    palette.on_surface_variant,
                );
            }

            child.add_space(12.0);
            let actions_width = 44.0;
            let text_width =
                (rect.width() - 32.0 - 40.0 - 12.0 - actions_width).max(160.0);
            let tone = match job.status {
                JobStatus::Queued => StatusTone::Neutral,
                JobStatus::Running => StatusTone::Primary,
                JobStatus::Done => StatusTone::Success,
                JobStatus::Failed => StatusTone::Error,
                JobStatus::Canceled => StatusTone::Neutral,
            };
            let status_text = if job.status == JobStatus::Running {
                format!("转换中 {:.0}%", job.percent * 100.0)
            } else {
                job.status.label().to_owned()
            };
            let detail = match job.status {
                JobStatus::Running => {
                    let mut parts = Vec::new();
                    if !job.speed.is_empty() {
                        parts.push(format!("速度 {}", job.speed));
                    }
                    if let Some(eta) = job.eta {
                        parts.push(format!("剩余 {}", ui::human_duration(eta)));
                    }
                    parts.join(" · ")
                }
                JobStatus::Done => format!("已写入 {}", job.spec.output.display()),
                JobStatus::Failed => friendly_error(job.error.as_deref().unwrap_or("")),
                JobStatus::Canceled => "任务已取消".to_owned(),
                JobStatus::Queued => "等待空闲的编码槽位".to_owned(),
            };
            let percent = job.percent;
            let name = job.name();
            let status = job.status;

            child.allocate_ui_with_layout(
                Vec2::new(text_width, 96.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(name.clone())
                                .font(font_bold(14.0))
                                .color(palette.on_surface),
                        )
                        .truncate(),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        status_pill(ui, &palette, &status_text, tone);
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(body_small(&palette, detail.clone()))
                                .truncate(),
                        );
                    });
                    ui.add_space(10.0);
                    if matches!(status, JobStatus::Running | JobStatus::Done) {
                        wave_progress(ui, &palette, percent, text_width - 4.0);
                    }
                },
            );

            child.with_layout(Layout::right_to_left(Align::Min), |ui| {
                match job.status {
                    JobStatus::Queued | JobStatus::Running => {
                        if icon_button(ui, &palette, Icon::Close).clicked() {
                            cancel = Some(index);
                        }
                    }
                    JobStatus::Failed | JobStatus::Canceled => {
                        if icon_button(ui, &palette, Icon::Refresh).clicked() {
                            retry = Some(index);
                        }
                        if icon_button(ui, &palette, Icon::Trash).clicked() {
                            remove = Some(index);
                        }
                    }
                    JobStatus::Done => {
                        if icon_button(ui, &palette, Icon::Folder).clicked() {
                            reveal(&job.spec.output);
                        }
                        if icon_button(ui, &palette, Icon::Trash).clicked() {
                            remove = Some(index);
                        }
                    }
                }
            });
        }
        ui.add_space(6.0);
    });

    if let Some(index) = cancel {
        if let Some(job) = app.jobs.get(index) {
            app.engine.cancel(job.spec.id);
        }
    }
    if let Some(index) = retry {
        app.retry(index);
    }
    if let Some(index) = remove
        && index < app.jobs.len()
    {
        app.jobs.remove(index);
    }
}

/// Turns the last line of ffmpeg's stderr into something a person can act on.
fn friendly_error(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return "转换失败，请查看任务输出".to_owned();
    }
    let lower = text.to_lowercase();
    let mapped = if lower.contains("invalid data found") {
        Some("文件无法识别，可能不是有效的媒体文件")
    } else if lower.contains("moov atom not found") {
        Some("视频文件不完整，缺少索引信息")
    } else if lower.contains("no such file or directory") {
        Some("找不到源文件，可能已被移动或删除")
    } else if lower.contains("permission denied") || lower.contains("access is denied") {
        Some("没有读写权限，请换一个输出目录")
    } else if lower.contains("already exists") {
        Some("输出文件已存在，且未允许覆盖")
    } else if lower.contains("unknown encoder") {
        Some("当前 ffmpeg 缺少所选编码器")
    } else if lower.contains("conversion failed") {
        Some("编码失败，请尝试其他格式或参数")
    } else {
        None
    };
    if let Some(message) = mapped {
        return message.to_owned();
    }
    let last = text.lines().last().unwrap_or(text).trim();
    if last.chars().count() > 140 {
        let head: String = last.chars().take(137).collect();
        return format!("{head}…");
    }
    last.to_owned()
}

// --------------------------------------------------------------- settings --

/// Preferences.
pub fn settings_page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    page_header(ui, &palette, Page::Settings);
    let ctx = ui.ctx().clone();
    ui.set_max_width(760.0);

    ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(760.0);
            let mut dirty = false;

            // Engine --------------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "引擎"));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let ready = app.settings.ffmpeg_ready();
                    status_pill(
                        ui,
                        &palette,
                        if ready { "ffmpeg 就绪" } else { "未找到 ffmpeg" },
                        if ready { StatusTone::Success } else { StatusTone::Error },
                    );
                    ui.add_space(8.0);
                    let version = app
                        .ffmpeg_version
                        .clone()
                        .unwrap_or_else(|| "版本未知".to_owned());
                    ui.add(
                        egui::Label::new(body_small(&palette, version.clone())).truncate(),
                    );
                });
                ui.add_space(12.0);
                ui.label(label(&palette, "ffmpeg 路径"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 120.0).max(160.0);
                    text_field(
                        ui,
                        &palette,
                        egui::Id::new("ffmpeg_path"),
                        &mut app.settings.ffmpeg,
                        r"D:\ruanjian\ffmpeg.exe",
                        width,
                    );
                    if ui::text_button(ui, &palette, "自动检测").clicked() {
                        app.settings.detect();
                        dirty = true;
                    }
                });
                ui.add_space(8.0);
                ui.label(body_small(
                    &palette,
                    "ffprobe 需与 ffmpeg 位于同一目录；自动检测会同时写入两者。",
                ));
            });

            ui.add_space(16.0);

            // Output --------------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "输出"));
                ui.add_space(12.0);
                ui.label(label(&palette, "默认输出目录"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 44.0).max(160.0);
                    path_field(
                        ui,
                        &palette,
                        egui::Id::new("default_output"),
                        &mut app.settings.output_dir,
                        "留空 = 与源文件同目录",
                        width,
                    );
                    if icon_button(ui, &palette, Icon::Folder).clicked() {
                        if let Some(folder) = crate::app::dialog::pick_folder(Some(&app.settings.output_dir)) {
                            app.settings.output_dir = folder.display().to_string();
                            dirty = true;
                        }
                    }
                });
                ui.add_space(10.0);
                let mut open = app.settings.open_when_done;
                let response = switch_row(
                    ui,
                    &palette,
                    "完成后打开文件夹",
                    "只对成功完成的任务生效",
                    &mut open,
                );
                if response.changed() {
                    app.settings.open_when_done = open;
                    dirty = true;
                }
                let mut overwrite = app.settings.overwrite;
                let response = switch_row(
                    ui,
                    &palette,
                    "覆盖同名文件",
                    "关闭时自动改名为「原名 (2).扩展名」",
                    &mut overwrite,
                );
                if response.changed() {
                    app.settings.overwrite = overwrite;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // Performance ---------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "性能"));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(label(&palette, "同时转换的任务数"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(app.settings.concurrency.to_string())
                                .font(font_bold(13.0))
                                .color(palette.on_surface),
                        );
                    });
                });
                let mut value = app.settings.concurrency as f32;
                let width = ui.available_width();
                let previous = value;
                slider(ui, &palette, &mut value, 1.0..=4.0, width);
                app.settings.concurrency = value.round().clamp(1.0, 8.0) as usize;
                if (app.settings.concurrency as f32 - previous).abs() > 0.1 {
                    app.engine.set_concurrency(app.settings.concurrency);
                    dirty = true;
                }
                ui.add_space(4.0);
                ui.label(body_small(
                    &palette,
                    "NVENC 编码可开高一些；x265 / AV1 建议 1–2 个，否则互相抢 CPU。",
                ));
            });

            ui.add_space(16.0);

            // Appearance ----------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "外观"));
                ui.add_space(12.0);
                ui.label(label(&palette, "主题色"));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for (name, rgb) in SEEDS {
                        let selected = app.settings.seed == rgb;
                        if seed_chip(ui, &palette, name, seed_swatch(rgb), selected).clicked() {
                            app.settings.seed = rgb;
                            dirty = true;
                            app.refresh_palette(&ctx);
                        }
                    }
                });
                ui.add_space(12.0);
                let mut dark = app.settings.dark;
                let response = switch_row(ui, &palette, "深色模式", "按 Material Dark 角色映射", &mut dark);
                if response.changed() {
                    app.settings.dark = dark;
                    dirty = true;
                    app.refresh_palette(&ctx);
                }
                let mut expressive = app.settings.expressive;
                let response = switch_row(
                    ui,
                    &palette,
                    "Expressive 动效",
                    "弹簧回弹与更大的形状表达",
                    &mut expressive,
                );
                if response.changed() {
                    app.settings.expressive = expressive;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // About ---------------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "关于"));
                ui.add_space(8.0);
                ui.label(body_small(
                    &palette,
                    "Formatmos 0.1.0 · Material Design 3 Expressive · Rust + egui/eframe · 转码引擎 ffmpeg。",
                ));
                ui.add_space(4.0);
                ui.label(body_small(
                    &palette,
                    "所有转换在本机完成，不上传任何文件。",
                ));
            });

            ui.add_space(24.0);

            if dirty {
                app.settings.save();
            }
        });
}

fn seed_chip(
    ui: &mut egui::Ui,
    palette: &Palette,
    name: &str,
    swatch: egui::Color32,
    selected: bool,
) -> egui::Response {
    let font = font_bold(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font.clone(), egui::Color32::PLACEHOLDER);
    let width = galley.size().x + 44.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
    let radius = egui::CornerRadius::same(12);
    let fill = if selected {
        palette.secondary_container
    } else {
        palette.surface_container_high
    };
    let content = if selected {
        palette.on_secondary_container
    } else {
        palette.on_surface_variant
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, fill);
    ui::StateLayer::paint(ui, rect, radius, content, &response);
    painter.circle_filled(
        egui::pos2(rect.left() + 18.0, rect.center().y),
        7.0,
        swatch,
    );
    painter.text(
        egui::pos2(rect.left() + 32.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        font,
        content,
    );
    if selected {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(2.0_f32, palette.primary),
            StrokeKind::Inside,
        );
    }
    response
}

// ------------------------------------------------------------------ shell --

/// The left navigation rail.
pub fn rail(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    ui.add_space(8.0);

    section_label_padded(ui, &palette, "转换");
    for kind in Kind::ALL {
        let page = match kind {
            Kind::Video => Page::Video,
            Kind::Audio => Page::Audio,
            Kind::Image => Page::Image,
        };
        let count = count_for(app, kind);
        if nav_item(
            ui,
            &palette,
            icon_for(kind),
            &format!("{}转换", kind.label()),
            app.page == page,
            Some(count),
        )
        .clicked()
        {
            app.go(page);
        }
        ui.add_space(2.0);
    }

    section_label_padded(ui, &palette, "任务");
    let pending = app.pending_jobs();
    if nav_item(
        ui,
        &palette,
        Icon::Queue,
        "队列",
        app.page == Page::Queue,
        Some(pending),
    )
    .clicked()
    {
        app.go(Page::Queue);
    }

    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(8.0);
        engine_footer(app, ui, &palette);
        ui.add_space(8.0);
        if nav_item(ui, &palette, Icon::Settings, "设置", app.page == Page::Settings, None).clicked()
        {
            app.go(Page::Settings);
        }
    });
}

fn section_label_padded(ui: &mut egui::Ui, palette: &Palette, text: &str) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.label(label(palette, text));
    });
    ui.add_space(6.0);
}

fn engine_footer(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let ready = app.settings.ffmpeg_ready();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
    ui.painter().circle_filled(
        egui::pos2(rect.left() + 20.0, rect.center().y),
        4.0,
        if ready { palette.tertiary } else { palette.error },
    );
    ui.painter().text(
        egui::pos2(rect.left() + 32.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        if ready { "引擎就绪" } else { "缺少 ffmpeg" },
        crate::fonts::regular(11.0),
        palette.on_surface_variant,
    );
    if response.clicked() {
        app.go(Page::Settings);
    }
}

/// The top app bar.
pub fn top_bar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    ui.horizontal_centered(|ui| {
        ui.add_space(8.0);
        ui::app_mark(ui, &palette, 30.0);
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Formatmos")
                    .font(font_bold(20.0))
                    .color(palette.on_surface),
            );
            ui.label(
                egui::RichText::new("格式转换工作台")
                    .font(crate::fonts::regular(11.0))
                    .color(palette.on_surface_variant),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            if icon_button(ui, &palette, Icon::Settings).clicked() {
                app.go(Page::Settings);
            }
            ui.add_space(4.0);
            let icon = if app.settings.dark { Icon::Sun } else { Icon::Moon };
            if icon_button(ui, &palette, icon).clicked() {
                app.settings.dark = !app.settings.dark;
                app.settings.save();
                app.refresh_palette(&ui.ctx().clone());
            }
        });
    });
}

/// The bottom action bar for conversion pages: status, a floating add-file
/// capsule and the circular check button that starts the batch.
pub fn action_bar(app: &mut App, ui: &mut egui::Ui, kind: Kind) {
    let palette = app.palette.clone();
    let count = count_for(app, kind);
    let bytes = app.staged_bytes(kind);
    let ready = app.settings.ffmpeg_ready();
    let mut pick = false;
    let mut start = false;
    let mut clear = false;

    ui.horizontal_centered(|ui| {
        ui.add_space(4.0);
        ui.allocate_ui_with_layout(
            Vec2::new(184.0, 52.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(if count == 0 {
                        "尚未选择文件".to_owned()
                    } else {
                        format!("{count} 个文件")
                    })
                    .font(font_bold(14.0))
                    .color(palette.on_surface),
                );
                let detail = if count == 0 {
                    "拖入或点中间那条，支持批量".to_owned()
                } else {
                    format!("共 {}", ui::human_size(bytes))
                };
                ui.label(body_small(&palette, detail));
            },
        );

        if count > 0 && ui::text_button(ui, &palette, "清空").clicked() {
            clear = true;
        }

        let remaining = ui.available_width();
        let bar_width = (remaining - 80.0).clamp(240.0, 560.0);
        let lead = ((remaining - bar_width - 64.0) / 2.0).max(0.0);
        ui.add_space(lead);

        let (bar, response) = ui.allocate_exact_size(Vec2::new(bar_width, 56.0), Sense::click());
        let radius = egui::CornerRadius::same(28);
        let painter = ui.painter().clone();
        painter.rect_filled(bar, radius, palette.surface_container_high);
        ui::StateLayer::paint(ui, bar, radius, palette.on_surface, &response);

        let plus_center = egui::pos2(bar.left() + 30.0, bar.center().y);
        painter.circle_filled(
            plus_center,
            17.0,
            if response.hovered() {
                palette.primary_container
            } else {
                palette.surface_container_highest
            },
        );
        paint_icon(
            &painter,
            Icon::Plus,
            Rect::from_center_size(plus_center, Vec2::splat(18.0)),
            palette.on_surface,
        );
        painter.text(
            egui::pos2(bar.left() + 56.0, bar.center().y - 1.0),
            egui::Align2::LEFT_CENTER,
            "添加文件",
            font_bold(15.0),
            palette.on_surface,
        );
        painter.text(
            egui::pos2(bar.left() + 134.0, bar.center().y + 1.0),
            egui::Align2::LEFT_CENTER,
            "或把文件拖进窗口",
            crate::fonts::regular(11.5),
            palette.on_surface_variant,
        );
        if response.clicked() {
            pick = true;
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        ui.add_space(16.0);
        let can_start = count > 0 && ready;
        ui.add_enabled_ui(can_start, |ui| {
            if check_fab(ui, &palette, can_start).clicked() {
                start = true;
            }
        });
    });

    if pick {
        let paths = crate::app::dialog::pick_media(Some(&app.settings.last_dir));
        if let Some(first) = paths.first().and_then(|path| path.parent()) {
            app.settings.last_dir = first.display().to_string();
        }
        app.add_files(paths, kind);
    }
    if start {
        app.start_current();
    }
    if clear {
        app.staged.retain(|file| file.kind != kind);
    }
}

/// A floating snackbar above the action bar.
pub fn toast(app: &mut App, ctx: &egui::Context) {
    let Some(toast) = &app.toast else { return };
    let palette = app.palette.clone();
    let text = toast.text.clone();

    let screen = ctx.content_rect();
    let width = 360.0_f32.min(screen.width() - 48.0);
    egui::Area::new(egui::Id::new("toast"))
        .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -104.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(palette.inverse_surface)
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .shadow(egui::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Palette::alpha(palette.shadow, 0.4),
                })
                .show(ui, |ui| {
                    ui.set_max_width(width);
                    ui.label(
                        egui::RichText::new(text)
                            .font(crate::fonts::regular(13.0))
                            .color(palette.inverse_on_surface),
                    );
                });
        });
}

/// Shared helper used by the shell for the settings gear in the top bar.
pub fn nav_to(app: &mut App, page: Page) {
    app.go(page);
}

// Re-export a few widget names locally so the page code stays readable.

/// `ui::linear_progress` alias.
pub fn progress(ui: &mut egui::Ui, palette: &Palette, value: f32, width: f32) {
    ui::widgets::linear_progress(ui, palette, value, width);
}
