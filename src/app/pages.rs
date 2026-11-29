//! Page bodies: Unified Format Factory converter, task queue, and enriched settings.
//!
//! Strictly adheres to Material Design 3 / M3 Expressive tokens:
//! - Zero decorative borders (pure tonal surface layering)
//! - M3 integer type scale ONLY: 24 / 16 / 14 / 12 / 11 dp
//! - 12 dp card radius, 8 dp chips, 4 dp outlined inputs, pill buttons & indicators
//! - Single Filled primary CTA per screen

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, ScrollArea, Sense, UiBuilder,
    Vec2, pos2, vec2,
};

use crate::app::state::{App, JobStatus, Page, SEEDS, open_folder, reveal, seed_swatch};
use crate::core::{
    AudioChannels, AudioFormat, AudioTrack, ConflictPolicy, Container, EncodePreset,
    FilenameTemplate, FrameRate, HwAccel, ImageFormat, ImageRotation, ImageSize, Kind,
    MotionProfile, ProcessPriority, Resolution, SampleRate, Settings, VideoCodec,
};
use crate::ui::{
    self, CardKind, Icon, Palette, StatusTone, WindowClass, body_small, card, check_fab,
    connected_button_group, draw_m3_morphing_polygon, drop_zone, expressive_slider, font_bold,
    icon_button, inset_divider, label, list_card, option_grid, paint_icon, path_field, plain_card,
    reveal_dropdown, shape, slider, status_pill, switch_row, text_field, title_small,
    wave_progress,
};

// ------------------------------------------------------------- scaffolding --

/// Page title block: Headline Small (24dp) + Body Small (12dp) supporting line.
fn page_header(ui: &mut egui::Ui, palette: &Palette, page: Page) {
    ui.label(
        egui::RichText::new(page.title())
            .font(crate::fonts::regular(24.0))
            .color(palette.on_surface),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(page.subtitle())
            .font(crate::fonts::regular(12.0))
            .color(palette.on_surface_variant),
    );
    ui.add_space(16.0);
}

fn split_columns(ui: &mut egui::Ui, right_width: f32) -> (Rect, Rect) {
    let avail = ui.available_rect_before_wrap();
    let gap = 20.0;
    let right_rect = Rect::from_min_size(
        pos2(avail.right() - right_width, avail.top()),
        Vec2::new(right_width, avail.height()),
    );
    let left_rect = Rect::from_min_max(avail.min, pos2(right_rect.left() - gap, avail.bottom()));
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

// ---------------------------------------------------------------- convert --

/// Unified Format Factory converter page: drop or pick ANY media file and the
/// workspace automatically detects Video / Audio / Image and adapts output settings.
pub fn convert_page(app: &mut App, ui: &mut egui::Ui, win_class: WindowClass) {
    let palette = app.palette.clone();
    page_header(ui, &palette, Page::Convert);

    let mut remove: Option<usize> = None;
    let mut toggle_extract: Option<usize> = None;
    let mut focus_kind: Option<Kind> = None;
    let mut pick = false;

    let two_column = !matches!(win_class, WindowClass::Compact | WindowClass::Medium)
        && ui.available_width() >= 760.0;

    if two_column {
        let right_width = 344.0_f32.min(ui.available_width() * 0.42).max(300.0);
        let (left_rect, right_rect) = split_columns(ui, right_width);
        let footer_rect = Rect::from_min_max(
            pos2(right_rect.left(), right_rect.bottom() - 44.0),
            right_rect.max,
        );
        let right_scroll = Rect::from_min_max(
            right_rect.min,
            pos2(right_rect.right(), footer_rect.top() - 12.0),
        );

        column_scope(ui, left_rect, "convert_left", |ui| {
            convert_left_column(
                app,
                ui,
                &palette,
                &mut pick,
                &mut remove,
                &mut toggle_extract,
                &mut focus_kind,
            );
        });

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(right_scroll)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.set_width(right_scroll.width());
                settings_panel(app, ui, &palette, right_scroll.height());
            },
        );

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(footer_rect)
                .layout(Layout::left_to_right(Align::Min)),
            |ui| {
                ui.set_width(footer_rect.width());
                output_footer(app, ui, &palette);
            },
        );
    } else {
        // Single-column responsive layout for Compact & Medium windows
        ScrollArea::vertical()
            .id_salt("convert_single_col")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                convert_left_column(
                    app,
                    ui,
                    &palette,
                    &mut pick,
                    &mut remove,
                    &mut toggle_extract,
                    &mut focus_kind,
                );
                ui.add_space(16.0);
                settings_panel(app, ui, &palette, 420.0);
                ui.add_space(12.0);
                output_footer(app, ui, &palette);
                ui.add_space(8.0);
            });
    }

    if let Some(kind) = focus_kind {
        app.active_kind = kind;
    }
    if let Some(index) = toggle_extract {
        app.toggle_video_extract_audio(index);
    }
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
        app.add_files_auto(paths);
    }
}

fn convert_left_column(
    app: &App,
    ui: &mut egui::Ui,
    palette: &Palette,
    pick: &mut bool,
    remove: &mut Option<usize>,
    toggle_extract: &mut Option<usize>,
    focus_kind: &mut Option<Kind>,
) {
    if drop_zone(
        ui,
        palette,
        Id::new("fm-unified-drop"),
        "把视频、音频或图片拖到这里",
        "自动识别媒体类型 · 支持混合批量拖入与点击选择",
    )
    .clicked()
    {
        *pick = true;
    }

    ui.add_space(16.0);

    let count = app.staged.len();
    list_card(ui, palette, |ui| {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new(format!("待转换  {count}"))
                    .font(font_bold(14.0))
                    .color(palette.on_surface),
            );
            if count > 0 {
                ui.add_space(8.0);
                for kind in Kind::ALL {
                    let n = app.count_target_kind(kind);
                    if n > 0 {
                        let tone = match kind {
                            Kind::Video => StatusTone::Primary,
                            Kind::Audio => StatusTone::Success,
                            Kind::Image => StatusTone::Neutral,
                        };
                        status_pill(ui, palette, &format!("{} {n}", kind.label()), tone);
                        ui.add_space(4.0);
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(16.0);
                if count > 0 {
                    ui.label(body_small(
                        palette,
                        ui::human_size(app.total_staged_bytes()),
                    ));
                }
            });
        });
        ui.add_space(8.0);

        if count == 0 {
            empty_state(ui, palette);
        } else {
            for index in 0..count {
                if index > 0 {
                    inset_divider(ui, palette);
                }
                let action = file_row(ui, palette, app, index);
                if action.removed {
                    *remove = Some(index);
                }
                if action.toggle_extract {
                    *toggle_extract = Some(index);
                }
                if action.focused {
                    *focus_kind = Some(app.staged[index].target_kind);
                }
            }
        }
        ui.add_space(6.0);
    });
}

fn empty_state(ui: &mut egui::Ui, palette: &Palette) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), 28.0, palette.surface_container_highest);
        paint_icon(
            painter,
            Icon::Compare,
            Rect::from_center_size(rect.center(), Vec2::splat(24.0)),
            palette.on_surface_variant,
        );
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("支持视频 / 音频 / 图片自动识别")
                .font(font_bold(14.0))
                .color(palette.on_surface),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("MP4 · MKV · MOV · WebM · GIF · MP3 · FLAC · WAV · JPG · PNG · WebP · AVIF")
                .font(crate::fonts::regular(12.0))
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

struct RowAction {
    removed: bool,
    toggle_extract: bool,
    focused: bool,
}

fn file_row(ui: &mut egui::Ui, palette: &Palette, app: &App, index: usize) -> RowAction {
    let file = &app.staged[index];
    let mut action = RowAction {
        removed: false,
        toggle_extract: false,
        focused: false,
    };

    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 72.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::ZERO,
            Palette::alpha(palette.on_surface, ui::state_layer::HOVER),
        );
    }
    if response.clicked() {
        action.focused = true;
    }

    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink2(Vec2::new(16.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );

    // Kind icon tile (color-coded by target_kind)
    let (tile_bg, tile_fg) = match file.target_kind {
        Kind::Video => (palette.secondary_container, palette.on_secondary_container),
        Kind::Audio => (palette.tertiary_container, palette.on_tertiary_container),
        Kind::Image => (palette.primary_container, palette.on_primary_container),
    };
    let (tile_rect, _) = child.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
    child
        .painter()
        .rect_filled(tile_rect, shape::radius(shape::MD), tile_bg);
    paint_icon(
        child.painter(),
        icon_for(file.target_kind),
        Rect::from_center_size(tile_rect.center(), Vec2::splat(20.0)),
        tile_fg,
    );

    child.add_space(12.0);
    let can_extract = file.source_kind == Kind::Video;
    let actions_width = if can_extract { 148.0 } else { 52.0 };
    let text_width = (child.available_width() - actions_width).max(120.0);

    let target_tag = match file.target_kind {
        Kind::Video => format!("→ {}", app.video.format.label()),
        Kind::Audio => format!("→ {}", app.audio.format.label()),
        Kind::Image => format!("→ {}", app.image.format.label()),
    };

    child.allocate_ui_with_layout(
        Vec2::new(text_width, 46.0),
        Layout::top_down(Align::Min),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(file.name())
                        .font(font_bold(14.0))
                        .color(palette.on_surface),
                )
                .truncate(),
            );
            ui.add_space(2.0);
            let meta = file.summary();
            let line = if meta.is_empty() {
                format!("{} · {}", ui::human_size(file.size), target_tag)
            } else {
                format!("{meta} · {target_tag}")
            };
            ui.add(egui::Label::new(body_small(palette, line)).truncate());
        },
    );

    child.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if icon_button(ui, palette, Icon::Close).clicked() {
            action.removed = true;
        }
        if can_extract {
            ui.add_space(6.0);
            let is_audio = file.target_kind == Kind::Audio;
            let chip_label = if is_audio { "提取音频" } else { "视频转码" };
            if mini_mode_chip(ui, palette, chip_label, is_audio).clicked() {
                action.toggle_extract = true;
            }
        }
    });

    action
}

fn mini_mode_chip(ui: &mut egui::Ui, palette: &Palette, text: &str, active: bool) -> egui::Response {
    let font = font_bold(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER);
    let w = (galley.size().x + 20.0).max(72.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let radius = shape::radius(shape::SM);
    let (fill, fg) = if active {
        (palette.tertiary_container, palette.on_tertiary_container)
    } else {
        (palette.surface_container_high, palette.on_surface_variant)
    };
    ui.painter().rect_filled(rect, radius, fill);
    ui::StateLayer::paint(ui, rect, radius, fg, &resp);
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    resp
}

fn settings_panel(app: &mut App, ui: &mut egui::Ui, palette: &Palette, max_height: f32) {
    let present = app.present_kinds();
    // Auto-sync active_kind when only one media type is staged
    if present.len() == 1 && app.active_kind != present[0] {
        app.active_kind = present[0];
    }

    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), max_height),
        Layout::top_down(Align::Min),
        |ui| {
            card(ui, palette, CardKind::Filled, |ui| {
                ui.set_width(ui.available_width());

                // Header + automatic/manual kind selector when empty or mixed
                ui.horizontal(|ui| {
                    ui.label(title_small(palette, app.active_kind.settings_title()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let badge_text = if present.is_empty() {
                            "预设预览".to_owned()
                        } else if present.len() == 1 {
                            format!("已自动匹配{}", present[0].label())
                        } else {
                            "混合批量".to_owned()
                        };
                        status_pill(ui, palette, &badge_text, StatusTone::Primary);
                    });
                });

                // Show Connected Button Group when empty (pre-configure) or mixed kinds
                if present.len() != 1 {
                    ui.add_space(10.0);
                    let kinds = if present.is_empty() {
                        Kind::ALL.to_vec()
                    } else {
                        present.clone()
                    };
                    let labels: Vec<String> = kinds
                        .iter()
                        .map(|k| {
                            let n = app.count_target_kind(*k);
                            if n > 0 {
                                format!("{} ({n})", k.label())
                            } else {
                                k.label().to_owned()
                            }
                        })
                        .collect();
                    let mut sel = kinds.iter().position(|k| *k == app.active_kind).unwrap_or(0);
                    if connected_button_group(
                        ui,
                        palette,
                        Id::new("fm-output-kind-tabs"),
                        &labels,
                        &mut sel,
                        app.settings.motion,
                    ) {
                        app.active_kind = kinds[sel];
                    }
                }

                ui.add_space(12.0);
                let body_h = ui.available_height().max(120.0);
                ScrollArea::vertical()
                    .id_salt(("settings_body", app.active_kind as u8))
                    .max_height(body_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| settings_body(app, ui, app.active_kind, palette));
            });
        },
    );
}

fn settings_body(app: &mut App, ui: &mut egui::Ui, kind: Kind, palette: &Palette) {
    ui.set_width(ui.available_width());
    match kind {
        Kind::Video => {
            section(ui, palette, "封装格式");
            let containers = Container::ALL;
            let labels: Vec<&str> = containers.iter().map(|v| v.label()).collect();
            let cur_c = containers
                .iter()
                .position(|c| *c == app.video.format.container)
                .unwrap_or(0);
            if let Some(index) = reveal_dropdown(ui, palette, Id::new("fm-vcontainer"), &labels, cur_c)
            {
                app.video.format.set_container(containers[index]);
            }

            if !matches!(app.video.format.container, Container::Gif) {
                ui.add_space(14.0);
                section(ui, palette, "视频编码");
                let codecs = VideoCodec::ALL;
                let labels: Vec<&str> = codecs.iter().map(|c| c.label()).collect();
                let cur_v = codecs
                    .iter()
                    .position(|c| *c == app.video.format.codec)
                    .unwrap_or(0);
                if let Some(index) = reveal_dropdown(ui, palette, Id::new("fm-vcodec"), &labels, cur_v)
                {
                    app.video.format.set_codec(codecs[index]);
                }
            }

            ui.add_space(8.0);
            ui.label(body_small(
                palette,
                format!(
                    "输出 {}，扩展名 .{}",
                    app.video.format.label(),
                    app.video.format.extension()
                ),
            ));

            if app.video.format.uses_preset() {
                ui.add_space(16.0);
                section(ui, palette, "编码速度预设");
                let mut preset_idx = EncodePreset::ALL
                    .iter()
                    .position(|p| *p == app.video.preset)
                    .unwrap_or(2);
                let labels: Vec<&str> = EncodePreset::ALL.iter().map(|p| p.label()).collect();
                if option_grid(ui, palette, "vpreset", &labels, &mut preset_idx, 4) {
                    app.video.preset = EncodePreset::ALL[preset_idx];
                }
            }

            if app.video.format.uses_quality() {
                ui.add_space(16.0);
                quality_slider(ui, palette, &mut app.video.quality, 16.0, 32.0, "画质 CRF");
            } else if matches!(app.video.format.codec, VideoCodec::Copy) {
                ui.add_space(12.0);
                ui.label(body_small(
                    palette,
                    "流复制直接重封装视频流，零画质损失且极速完成。",
                ));
            } else if matches!(app.video.format.container, Container::Gif) {
                ui.add_space(12.0);
                ui.label(body_small(
                    palette,
                    "自动生成自适应调色板（palettegen），画质清晰无噪点。",
                ));
            } else {
                ui.add_space(12.0);
                ui.label(body_small(
                    palette,
                    "ProRes 422 HQ 为固定高质量中间编码，无需质量参数。",
                ));
            }

            if !matches!(app.video.format.codec, VideoCodec::Copy) {
                ui.add_space(16.0);
                section(ui, palette, "分辨率");
                let mut resolution = Resolution::ALL
                    .iter()
                    .position(|v| *v == app.video.resolution)
                    .unwrap_or(0);
                let labels: Vec<&str> = Resolution::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, palette, "vres", &labels, &mut resolution, 3) {
                    app.video.resolution = Resolution::ALL[resolution];
                }

                ui.add_space(16.0);
                section(ui, palette, "帧率");
                let mut fps = FrameRate::ALL
                    .iter()
                    .position(|v| *v == app.video.fps)
                    .unwrap_or(0);
                let labels: Vec<&str> = FrameRate::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, palette, "vfps", &labels, &mut fps, 5) {
                    app.video.fps = FrameRate::ALL[fps];
                }
            }

            if !matches!(app.video.format.container, Container::Gif) {
                ui.add_space(16.0);
                section(ui, palette, "音轨处理");
                let mut track = AudioTrack::ALL
                    .iter()
                    .position(|v| *v == app.video.audio)
                    .unwrap_or(0);
                let labels: Vec<&str> = AudioTrack::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, palette, "vaudio", &labels, &mut track, 3) {
                    app.video.audio = AudioTrack::ALL[track];
                }
            }

            if app.video.format.supports_hardware() {
                ui.add_space(12.0);
                let mut hardware = app.video.hardware;
                let desc = format!("当前后端：{}（可在「设置」切换）", app.settings.hw_accel.label());
                if switch_row(ui, palette, "GPU 硬件加速", &desc, &mut hardware).changed() {
                    app.video.hardware = hardware;
                }
            }
        }
        Kind::Audio => {
            section(ui, palette, "输出格式");
            let mut selected = AudioFormat::ALL
                .iter()
                .position(|f| *f == app.audio.format)
                .unwrap_or(0);
            let labels: Vec<&str> = AudioFormat::ALL.iter().map(|f| f.label()).collect();
            if option_grid(ui, palette, "afmt", &labels, &mut selected, 3) {
                app.audio.format = AudioFormat::ALL[selected];
                if let Some(first) = app.audio.format.bitrates().first() {
                    app.audio.bitrate = *first;
                }
            }

            let bitrates = app.audio.format.bitrates();
            if !bitrates.is_empty() {
                ui.add_space(16.0);
                section(ui, palette, "码率");
                let mut selected = bitrates
                    .iter()
                    .position(|v| *v == app.audio.bitrate)
                    .unwrap_or(0);
                let labels: Vec<String> = bitrates.iter().map(|v| format!("{v}k")).collect();
                let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
                if option_grid(ui, palette, "abit", &refs, &mut selected, 4) {
                    app.audio.bitrate = bitrates[selected];
                }
            } else {
                ui.add_space(12.0);
                ui.label(body_small(palette, "无损/可变码率格式，由编码器自动决定码率。"));
            }

            ui.add_space(16.0);
            section(ui, palette, "采样率");
            let mut sr = SampleRate::ALL
                .iter()
                .position(|v| *v == app.audio.sample_rate)
                .unwrap_or(0);
            let labels: Vec<&str> = SampleRate::ALL.iter().map(|v| v.label()).collect();
            if option_grid(ui, palette, "asr", &labels, &mut sr, 4) {
                app.audio.sample_rate = SampleRate::ALL[sr];
            }

            ui.add_space(16.0);
            section(ui, palette, "声道布局");
            let mut ch = AudioChannels::ALL
                .iter()
                .position(|v| *v == app.audio.channels)
                .unwrap_or(1);
            let labels: Vec<&str> = AudioChannels::ALL.iter().map(|v| v.label()).collect();
            if option_grid(ui, palette, "ach", &labels, &mut ch, 3) {
                app.audio.channels = AudioChannels::ALL[ch];
            }

            ui.add_space(12.0);
            let mut norm = app.audio.normalize;
            if switch_row(
                ui,
                palette,
                "响度标准化",
                "应用 EBU R128 loudnorm，均衡音量起伏",
                &mut norm,
            )
            .changed()
            {
                app.audio.normalize = norm;
            }
        }
        Kind::Image => {
            section(ui, palette, "输出格式");
            let mut selected = ImageFormat::ALL
                .iter()
                .position(|f| *f == app.image.format)
                .unwrap_or(0);
            let labels: Vec<&str> = ImageFormat::ALL.iter().map(|f| f.label()).collect();
            if option_grid(ui, palette, "ifmt", &labels, &mut selected, 4) {
                app.image.format = ImageFormat::ALL[selected];
            }

            if app.image.format.uses_quality() {
                ui.add_space(16.0);
                quality_slider(ui, palette, &mut app.image.quality, 1.0, 100.0, "压缩质量");
            } else {
                ui.add_space(12.0);
                ui.label(body_small(palette, "当前格式为无损或固定编码，无需质量滑块。"));
            }

            if !matches!(app.image.format, ImageFormat::Ico) {
                ui.add_space(16.0);
                section(ui, palette, "输出尺寸");
                let mut size = ImageSize::ALL
                    .iter()
                    .position(|v| *v == app.image.size)
                    .unwrap_or(0);
                let labels: Vec<&str> = ImageSize::ALL.iter().map(|v| v.label()).collect();
                if option_grid(ui, palette, "isize", &labels, &mut size, 3) {
                    let picked = ImageSize::ALL[size];
                    if picked == ImageSize::Custom && app.image.size != ImageSize::Custom {
                        app.reveal_custom = true;
                    }
                    app.image.size = picked;
                }

                if app.image.size == ImageSize::Custom {
                    ui.add_space(12.0);
                    custom_size_fields(app, ui, palette);
                }
            }

            ui.add_space(16.0);
            section(ui, palette, "旋转方向");
            let mut rot = ImageRotation::ALL
                .iter()
                .position(|v| *v == app.image.rotation)
                .unwrap_or(0);
            let labels: Vec<&str> = ImageRotation::ALL.iter().map(|v| v.label()).collect();
            if option_grid(ui, palette, "irot", &labels, &mut rot, 2) {
                app.image.rotation = ImageRotation::ALL[rot];
            }

            ui.add_space(12.0);
            let mut strip = app.image.strip_metadata;
            if switch_row(
                ui,
                palette,
                "清除 EXIF 元数据",
                "移除拍摄设备与定位信息，保护隐私",
                &mut strip,
            )
            .changed()
            {
                app.image.strip_metadata = strip;
            }
        }
    }
    ui.add_space(8.0);
}

/// Pinned footer under the settings card: output folder quick picker.
fn output_footer(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
    let radius = shape::radius(shape::CARD);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, palette.surface_container_high);
    ui::StateLayer::paint(ui, rect, radius, palette.on_surface, &response);
    paint_icon(
        &painter,
        Icon::Folder,
        Rect::from_min_size(
            pos2(rect.left() + 14.0, rect.center().y - 9.0),
            Vec2::splat(18.0),
        ),
        palette.on_surface_variant,
    );

    let target = app.settings.output_dir.trim();
    let text = if target.is_empty() {
        "输出到：与源文件同目录".to_owned()
    } else {
        format!("输出到：{}", shorten_path(target, 28))
    };
    painter.text(
        pos2(rect.left() + 40.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        crate::fonts::regular(12.0),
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
    ui.add_space(6.0);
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
                    .font(font_bold(14.0))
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
        if name.contains("CRF") {
            "数值越小画质越高、体积越大（18–26 常用）"
        } else {
            "数值越高画质越好、体积越大"
        },
    ));
}

fn custom_size_fields(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let field_width = ((ui.available_width() - 8.0) / 2.0).max(110.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.vertical(|ui| {
            ui.label(body_small(palette, "宽度 px"));
            ui.add_space(4.0);
            let response = text_field(
                ui,
                palette,
                Id::new("image-custom-width"),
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
            ui.add_space(4.0);
            let response = text_field(
                ui,
                palette,
                Id::new("image-custom-height"),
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
        format!(
            "将缩放到 {} × {}（16–8192，自动对齐偶数）",
            app.image.custom_width, app.image.custom_height
        ),
    ));
}

// ------------------------------------------------------------------ queue --

/// The task queue page.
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
            format!("{} 进行中 · {} 已完成 · 共 {} 个", pending, done, app.jobs.len()),
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::text_button(ui, &palette, "清空已完成").clicked() {
                app.clear_finished();
            }
        });
    });
    ui.add_space(12.0);

    if app.jobs.is_empty() {
        list_card(ui, &palette, |ui| {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                ui.painter()
                    .circle_filled(rect.center(), 32.0, palette.surface_container_highest);
                paint_icon(
                    ui.painter(),
                    Icon::Queue,
                    Rect::from_center_size(rect.center(), Vec2::splat(28.0)),
                    palette.on_surface_variant,
                );
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("任务队列为空")
                        .font(font_bold(16.0))
                        .color(palette.on_surface),
                );
                ui.add_space(4.0);
                ui.label(body_small(&palette, "前往「格式转换」拖入任意媒体文件并点击开始转换。"));
                ui.add_space(12.0);
                if ui::tonal_button(ui, &palette, "去添加文件").clicked() {
                    app.go(Page::Convert);
                }
                ui.add_space(48.0);
            });
        });
        return;
    }

    let mut cancel: Option<usize> = None;
    let mut retry: Option<usize> = None;
    let mut remove: Option<usize> = None;
    let elapsed = ui.input(|i| i.time as f32);

    ScrollArea::vertical()
        .id_salt("fm-queue-scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            list_card(ui, &palette, |ui| {
                ui.add_space(6.0);
                for index in 0..app.jobs.len() {
                    if index > 0 {
                        inset_divider(ui, &palette);
                    }
                    let job = &app.jobs[index];
                    let width = ui.available_width();
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(width, 116.0), Sense::hover());
                    if response.hovered() {
                        ui.painter().rect_filled(
                            rect,
                            CornerRadius::ZERO,
                            Palette::alpha(palette.on_surface, ui::state_layer::HOVER),
                        );
                    }

                    let mut child = ui.new_child(
                        UiBuilder::new()
                            .max_rect(rect.shrink2(Vec2::new(16.0, 12.0)))
                            .layout(Layout::left_to_right(Align::Min)),
                    );

                    let (tile, _) = child.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    child.painter().rect_filled(
                        tile,
                        shape::radius(shape::MD),
                        palette.surface_container_high,
                    );
                    if job.status == JobStatus::Running {
                        draw_m3_morphing_polygon(
                            child.ctx(),
                            child.painter(),
                            Id::new(("fm-job-poly", job.spec.id)),
                            tile.center(),
                            13.0,
                            elapsed,
                            palette.primary,
                        );
                    } else {
                        paint_icon(
                            child.painter(),
                            icon_for(job.kind),
                            Rect::from_center_size(tile.center(), Vec2::splat(20.0)),
                            palette.on_surface_variant,
                        );
                    }

                    child.add_space(12.0);
                    let actions_width = 84.0;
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
                        JobStatus::Done => format!("已输出至 {}", job.spec.output.display()),
                        JobStatus::Failed => friendly_error(job.error.as_deref().unwrap_or("")),
                        JobStatus::Canceled => "任务已取消".to_owned(),
                        JobStatus::Queued => "等待空闲编码槽位".to_owned(),
                    };
                    let percent = job.percent;
                    let name = job.name();
                    let status = job.status;

                    child.allocate_ui_with_layout(
                        Vec2::new(text_width, 92.0),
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
                                    egui::Label::new(body_small(&palette, detail.clone())).truncate(),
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
        });

    if let Some(index) = cancel
        && let Some(job) = app.jobs.get(index)
    {
        app.engine.cancel(job.spec.id);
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

fn friendly_error(raw: &str) -> String {
    let text = raw.trim();
    if text.is_empty() {
        return "转换失败，请检查输入文件或编码参数".to_owned();
    }
    let lower = text.to_lowercase();
    let mapped = if lower.contains("invalid data found") {
        Some("文件无法识别，可能不是有效的媒体文件")
    } else if lower.contains("moov atom not found") {
        Some("视频文件不完整，缺少索引信息")
    } else if lower.contains("no such file or directory") {
        Some("找不到源文件，可能已被移动或删除")
    } else if lower.contains("permission denied") || lower.contains("access is denied") {
        Some("没有读写权限，请更换输出目录")
    } else if lower.contains("already exists") {
        Some("输出文件已存在，且未允许覆盖")
    } else if lower.contains("unknown encoder") {
        Some("当前 ffmpeg 不支持所选编码器")
    } else if lower.contains("conversion failed") {
        Some("编码失败，请尝试调整格式或关闭硬件加速")
    } else {
        None
    };
    if let Some(message) = mapped {
        return message.to_owned();
    }
    let last = text.lines().last().unwrap_or(text).trim();
    if last.chars().count() > 120 {
        let head: String = last.chars().take(117).collect();
        return format!("{head}…");
    }
    last.to_owned()
}

// --------------------------------------------------------------- settings --

/// Enriched Material Design 3 preferences page.
pub fn settings_page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    page_header(ui, &palette, Page::Settings);
    let ctx = ui.ctx().clone();
    let max_w = 780.0_f32.min(ui.available_width());

    ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(max_w);
            let mut dirty = false;
            let mut recheck = false;

            // 1. Engine -----------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "转码引擎"));
                ui.add_space(12.0);

                ui.horizontal_wrapped(|ui| {
                    let ff_ready = app.settings.ffmpeg_ready();
                    let fp_ready = app.settings.ffprobe_ready();
                    status_pill(
                        ui,
                        &palette,
                        if ff_ready { "ffmpeg 就绪" } else { "未找到 ffmpeg" },
                        if ff_ready { StatusTone::Success } else { StatusTone::Error },
                    );
                    ui.add_space(6.0);
                    status_pill(
                        ui,
                        &palette,
                        if fp_ready { "ffprobe 就绪" } else { "缺少 ffprobe" },
                        if fp_ready { StatusTone::Success } else { StatusTone::Neutral },
                    );
                    ui.add_space(8.0);
                    let version = app
                        .ffmpeg_version
                        .clone()
                        .unwrap_or_else(|| "正在检测版本…".to_owned());
                    ui.add(egui::Label::new(body_small(&palette, version)).truncate());
                });

                ui.add_space(14.0);
                ui.label(label(&palette, "ffmpeg 可执行文件路径"));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 104.0).max(160.0);
                    if text_field(
                        ui,
                        &palette,
                        Id::new("ffmpeg_path"),
                        &mut app.settings.ffmpeg,
                        r"D:\ruanjian\ffmpeg.exe",
                        w,
                    )
                    .changed()
                    {
                        dirty = true;
                        recheck = true;
                    }
                    if ui::tonal_button(ui, &palette, "自动检测").clicked() {
                        app.settings.detect();
                        dirty = true;
                        recheck = true;
                    }
                });

                ui.add_space(12.0);
                ui.label(label(&palette, "ffprobe 可执行文件路径"));
                ui.add_space(6.0);
                let fp_w = ui.available_width().max(160.0);
                if text_field(
                    ui,
                    &palette,
                    Id::new("ffprobe_path"),
                    &mut app.settings.ffprobe,
                    r"D:\ruanjian\ffprobe.exe",
                    fp_w,
                )
                .changed()
                {
                    dirty = true;
                    recheck = true;
                }

                ui.add_space(16.0);
                ui.label(label(&palette, "硬件编码后端偏好"));
                ui.add_space(6.0);
                let hw_labels: Vec<String> = HwAccel::ALL.iter().map(|h| h.label().to_owned()).collect();
                let mut hw_idx = HwAccel::ALL
                    .iter()
                    .position(|h| *h == app.settings.hw_accel)
                    .unwrap_or(0);
                if connected_button_group(
                    ui,
                    &palette,
                    Id::new("fm-hw-accel"),
                    &hw_labels,
                    &mut hw_idx,
                    app.settings.motion,
                ) {
                    app.settings.hw_accel = HwAccel::ALL[hw_idx];
                    dirty = true;
                }

                ui.add_space(14.0);
                ui.label(label(&palette, "自定义附加 FFmpeg 参数（可选）"));
                ui.add_space(6.0);
                let extra_w = ui.available_width().max(160.0);
                if text_field(
                    ui,
                    &palette,
                    Id::new("fm-extra-args"),
                    &mut app.settings.extra_args,
                    "例如：-threads 4 -loglevel warning",
                    extra_w,
                )
                .changed()
                {
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 2. Output & Naming --------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "输出与文件命名"));
                ui.add_space(12.0);

                ui.label(label(&palette, "默认输出目录"));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let has_dir = !app.settings.output_dir.trim().is_empty();
                    let btn_space = if has_dir { 132.0 } else { 48.0 };
                    let w = (ui.available_width() - btn_space).max(160.0);
                    if path_field(
                        ui,
                        &palette,
                        Id::new("default_output"),
                        &mut app.settings.output_dir,
                        "留空 = 与源文件同目录",
                        w,
                    )
                    .changed()
                    {
                        dirty = true;
                    }
                    if icon_button(ui, &palette, Icon::Folder).clicked()
                        && let Some(folder) =
                            crate::app::dialog::pick_folder(Some(&app.settings.output_dir))
                    {
                        app.settings.output_dir = folder.display().to_string();
                        dirty = true;
                    }
                    if has_dir && ui::text_button(ui, &palette, "恢复同目录").clicked() {
                        app.settings.output_dir.clear();
                        dirty = true;
                    }
                });

                ui.add_space(16.0);
                ui.label(label(&palette, "输出文件命名模板"));
                ui.add_space(6.0);
                let tpl_labels: Vec<String> = FilenameTemplate::ALL
                    .iter()
                    .map(|t| t.label().to_owned())
                    .collect();
                let mut tpl_idx = FilenameTemplate::ALL
                    .iter()
                    .position(|t| *t == app.settings.filename_template)
                    .unwrap_or(0);
                if connected_button_group(
                    ui,
                    &palette,
                    Id::new("fm-name-tpl"),
                    &tpl_labels,
                    &mut tpl_idx,
                    app.settings.motion,
                ) {
                    app.settings.filename_template = FilenameTemplate::ALL[tpl_idx];
                    dirty = true;
                }

                if app.settings.filename_template == FilenameTemplate::CustomSuffix {
                    ui.add_space(10.0);
                    let w = ui.available_width().min(280.0);
                    if text_field(
                        ui,
                        &palette,
                        Id::new("fm-custom-suffix"),
                        &mut app.settings.custom_suffix,
                        "_out",
                        w,
                    )
                    .changed()
                    {
                        dirty = true;
                    }
                }

                ui.add_space(16.0);
                ui.label(label(&palette, "同名文件冲突策略"));
                ui.add_space(6.0);
                let pol_labels: Vec<String> = ConflictPolicy::ALL
                    .iter()
                    .map(|p| p.label().to_owned())
                    .collect();
                let mut pol_idx = ConflictPolicy::ALL
                    .iter()
                    .position(|p| *p == app.settings.conflict_policy)
                    .unwrap_or(0);
                if connected_button_group(
                    ui,
                    &palette,
                    Id::new("fm-conflict-pol"),
                    &pol_labels,
                    &mut pol_idx,
                    app.settings.motion,
                ) {
                    app.settings.conflict_policy = ConflictPolicy::ALL[pol_idx];
                    app.settings.overwrite =
                        app.settings.conflict_policy == ConflictPolicy::Overwrite;
                    dirty = true;
                }

                ui.add_space(12.0);
                let mut preserve = app.settings.preserve_metadata;
                if switch_row(
                    ui,
                    &palette,
                    "保留原始元数据",
                    "保留媒体标题、封面与 EXIF 信息（图片页单独清除优先）",
                    &mut preserve,
                )
                .changed()
                {
                    app.settings.preserve_metadata = preserve;
                    dirty = true;
                }

                let mut open = app.settings.open_when_done;
                if switch_row(
                    ui,
                    &palette,
                    "完成后自动定位文件",
                    "任务成功完成后在资源管理器中选中输出文件",
                    &mut open,
                )
                .changed()
                {
                    app.settings.open_when_done = open;
                    dirty = true;
                }

                let mut del_src = app.settings.delete_source_after;
                if switch_row(
                    ui,
                    &palette,
                    "转换成功后删除源文件",
                    "谨慎开启：仅当输出文件成功生成且路径不同时生效",
                    &mut del_src,
                )
                .changed()
                {
                    app.settings.delete_source_after = del_src;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 3. Performance & Queue ----------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "性能与队列"));
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.label(label(&palette, "最大并发转码任务数"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(app.settings.concurrency.to_string())
                                .font(font_bold(14.0))
                                .color(palette.on_surface),
                        );
                    });
                });
                let mut value = app.settings.concurrency as f32;
                let width = ui.available_width();
                let previous = value;
                slider(ui, &palette, &mut value, 1.0..=8.0, width);
                app.settings.concurrency = value.round().clamp(1.0, 8.0) as usize;
                if (app.settings.concurrency as f32 - previous).abs() > 0.1 {
                    app.engine.set_concurrency(app.settings.concurrency);
                    dirty = true;
                }
                ui.add_space(4.0);
                ui.label(body_small(
                    &palette,
                    "图片批量与 GPU 硬编可适当调高；CPU 软编 x265 / AV1 建议 1–2 个。",
                ));

                ui.add_space(16.0);
                ui.label(label(&palette, "转码进程优先级"));
                ui.add_space(6.0);
                let prio_labels: Vec<String> = ProcessPriority::ALL
                    .iter()
                    .map(|p| p.label().to_owned())
                    .collect();
                let mut prio_idx = ProcessPriority::ALL
                    .iter()
                    .position(|p| *p == app.settings.priority)
                    .unwrap_or(1);
                if connected_button_group(
                    ui,
                    &palette,
                    Id::new("fm-prio"),
                    &prio_labels,
                    &mut prio_idx,
                    app.settings.motion,
                ) {
                    app.settings.priority = ProcessPriority::ALL[prio_idx];
                    dirty = true;
                }

                ui.add_space(12.0);
                let mut auto_q = app.settings.auto_switch_queue;
                if switch_row(
                    ui,
                    &palette,
                    "开始转换后自动跳转到队列页",
                    "方便实时查看转码进度与速度",
                    &mut auto_q,
                )
                .changed()
                {
                    app.settings.auto_switch_queue = auto_q;
                    dirty = true;
                }

                let mut auto_clr = app.settings.auto_clear_done;
                if switch_row(
                    ui,
                    &palette,
                    "自动清理已完成任务",
                    "任务成功完成后自动移出队列列表",
                    &mut auto_clr,
                )
                .changed()
                {
                    app.settings.auto_clear_done = auto_clr;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 4. Appearance & Motion ----------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "外观与动效"));
                ui.add_space(12.0);

                ui.label(label(&palette, "Material You 主题种子色"));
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

                ui.add_space(14.0);
                let mut dark = app.settings.dark;
                if switch_row(
                    ui,
                    &palette,
                    "深色模式",
                    "按 Material Design 3 深色语义角色完整映射",
                    &mut dark,
                )
                .changed()
                {
                    app.settings.dark = dark;
                    dirty = true;
                    app.refresh_palette(&ctx);
                }

                ui.add_space(14.0);
                ui.label(label(&palette, "弹簧动效方案"));
                ui.add_space(6.0);
                let mot_labels: Vec<String> = MotionProfile::ALL
                    .iter()
                    .map(|m| m.label().to_owned())
                    .collect();
                let mut mot_idx = MotionProfile::ALL
                    .iter()
                    .position(|m| *m == app.settings.motion)
                    .unwrap_or(0);
                if connected_button_group(
                    ui,
                    &palette,
                    Id::new("fm-motion-prof"),
                    &mot_labels,
                    &mut mot_idx,
                    app.settings.motion,
                ) {
                    app.settings.motion = MotionProfile::ALL[mot_idx];
                    app.settings.expressive = app.settings.motion == MotionProfile::Expressive;
                    dirty = true;
                }

                ui.add_space(12.0);
                let mut splash = app.settings.show_splash;
                if switch_row(
                    ui,
                    &palette,
                    "启动时播放开场动画",
                    "使用 M3 容器变换与多边形形变启动画面",
                    &mut splash,
                )
                .changed()
                {
                    app.settings.show_splash = splash;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 5. About & Config Actions -------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, "关于与配置"));
                ui.add_space(8.0);
                ui.label(body_small(
                    &palette,
                    "Formatmos 0.2.0 · Material Design 3 Expressive · Rust + egui/eframe · 本机 FFmpeg 引擎。",
                ));
                ui.add_space(4.0);
                ui.label(body_small(
                    &palette,
                    "所有媒体转码均在本地离线完成，不上传任何文件。",
                ));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui::tonal_button(ui, &palette, "打开配置目录").clicked()
                        && let Some(dir) = Settings::file().parent()
                    {
                        let _ = std::fs::create_dir_all(dir);
                        open_folder(dir);
                    }
                    ui.add_space(8.0);
                    if ui::text_button(ui, &palette, "恢复默认设置").clicked() {
                        let keep_ffmpeg = app.settings.ffmpeg.clone();
                        let keep_ffprobe = app.settings.ffprobe.clone();
                        app.settings = Settings {
                            ffmpeg: keep_ffmpeg,
                            ffprobe: keep_ffprobe,
                            ..Settings::default()
                        };
                        app.engine.set_concurrency(app.settings.concurrency);
                        app.refresh_palette(&ctx);
                        dirty = true;
                        app.toast("已恢复默认设置（保留引擎路径）");
                    }
                });
            });

            ui.add_space(20.0);

            if recheck {
                app.recheck_ffmpeg();
            }
            if dirty {
                app.settings.save();
            }
        });
}

/// Zero-border M3 seed chip: uses `secondary_container` + inner check dot when selected.
fn seed_chip(
    ui: &mut egui::Ui,
    palette: &Palette,
    name: &str,
    swatch: Color32,
    selected: bool,
) -> egui::Response {
    let font = if selected { font_bold(12.0) } else { crate::fonts::regular(12.0) };
    let galley = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font.clone(), Color32::PLACEHOLDER);
    let width = galley.size().x + 42.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let radius = shape::radius(shape::SM);
    let (fill, content) = if selected {
        (palette.secondary_container, palette.on_secondary_container)
    } else {
        (palette.surface_container_high, palette.on_surface_variant)
    };
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, fill);
    ui::StateLayer::paint(ui, rect, radius, content, &response);

    let dot_center = pos2(rect.left() + 16.0, rect.center().y);
    painter.circle_filled(dot_center, 7.0, swatch);
    if selected {
        painter.circle_filled(dot_center, 2.5, palette.on_primary);
    }
    painter.text(
        pos2(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        font,
        content,
    );
    response
}

// ------------------------------------------------------------------ shell --

/// Engine status pill at the bottom of the expanded navigation rail.
pub fn engine_footer(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let ready = app.settings.ffmpeg_ready();
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let radius = shape::pill();
    ui::StateLayer::paint(ui, rect, radius, palette.on_surface, &response);
    ui.painter().circle_filled(
        pos2(rect.left() + 18.0, rect.center().y),
        4.0,
        if ready { palette.tertiary } else { palette.error },
    );
    ui.painter().text(
        pos2(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        if ready { "FFmpeg 引擎就绪" } else { "未检测到 FFmpeg" },
        crate::fonts::regular(12.0),
        palette.on_surface_variant,
    );
    if response.clicked() {
        app.go(Page::Settings);
    }
}

/// Bottom action dock for the unified converter page:
/// status summary, universal add-file pill, and the single primary Filled FAB.
pub fn action_bar(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    let count = app.staged.len();
    let bytes = app.total_staged_bytes();
    let ready = app.settings.ffmpeg_ready();
    let mut pick = false;
    let mut start = false;
    let mut clear = false;

    ui.horizontal_centered(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(168.0, 48.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(if count == 0 {
                        "尚未添加文件".to_owned()
                    } else {
                        format!("共 {count} 个待转换")
                    })
                    .font(font_bold(14.0))
                    .color(palette.on_surface),
                );
                let detail = if count == 0 {
                    "拖入任意媒体自动识别".to_owned()
                } else {
                    format!("总大小 {}", ui::human_size(bytes))
                };
                ui.label(body_small(&palette, detail));
            },
        );

        if count > 0 && ui::text_button(ui, &palette, "清空").clicked() {
            clear = true;
        }

        let remaining = ui.available_width();
        let bar_width = (remaining - 84.0).clamp(180.0, 480.0);
        let lead = ((remaining - bar_width - 72.0) / 2.0).max(4.0);
        ui.add_space(lead);

        let (bar, response) = ui.allocate_exact_size(Vec2::new(bar_width, 48.0), Sense::click());
        let radius = shape::pill();
        let painter = ui.painter().clone();
        painter.rect_filled(bar, radius, palette.surface_container_high);
        ui::StateLayer::paint(ui, bar, radius, palette.on_surface, &response);

        let plus_center = pos2(bar.left() + 26.0, bar.center().y);
        painter.circle_filled(
            plus_center,
            15.0,
            if response.hovered() {
                palette.primary_container
            } else {
                palette.surface_container_highest
            },
        );
        paint_icon(
            &painter,
            Icon::Plus,
            Rect::from_center_size(plus_center, Vec2::splat(16.0)),
            palette.on_surface,
        );
        painter.text(
            pos2(bar.left() + 50.0, bar.center().y),
            Align2::LEFT_CENTER,
            "添加文件",
            font_bold(14.0),
            palette.on_surface,
        );
        if bar_width > 240.0 {
            painter.text(
                pos2(bar.left() + 118.0, bar.center().y),
                Align2::LEFT_CENTER,
                "视频 · 音频 · 图片通用",
                crate::fonts::regular(12.0),
                palette.on_surface_variant,
            );
        }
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
        app.add_files_auto(paths);
    }
    if start {
        app.start_all_staged();
    }
    if clear {
        app.staged.clear();
    }
}

/// Floating M3 snackbar above the bottom action dock.
pub fn toast(app: &mut App, ctx: &egui::Context) {
    let Some(toast) = &app.toast else { return };
    let palette = app.palette.clone();
    let text = toast.text.clone();

    let screen = ctx.content_rect();
    let width = 360.0_f32.min(screen.width() - 48.0);
    egui::Area::new(Id::new("toast"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -96.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(palette.inverse_surface)
                .corner_radius(shape::radius(shape::SM))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .shadow(egui::Shadow {
                    offset: [0, 4],
                    blur: 16,
                    spread: 0,
                    color: Palette::alpha(palette.shadow, 0.36),
                })
                .show(ui, |ui| {
                    ui.set_max_width(width);
                    ui.label(
                        egui::RichText::new(text)
                            .font(crate::fonts::regular(14.0))
                            .color(palette.inverse_on_surface),
                    );
                });
        });
}
