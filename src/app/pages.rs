//! Page bodies: Unified Format Factory converter, task queue, and enriched settings.
//! Fully localized in 5 UN official languages (简体中文, English, Français, Español, Русский).

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, ScrollArea, Sense, UiBuilder,
    Vec2, pos2, vec2,
};

use crate::app::state::{App, JobStatus, Page, SEEDS, open_folder, reveal, seed_swatch};
use crate::core::{
    AudioChannels, AudioFormat, AudioTrack, ConflictPolicy, Container, EncodePreset,
    FilenameTemplate, FrameRate, HwAccel, ImageFormat, ImageRotation, ImageSize, Kind, Lang,
    MotionProfile, ProcessPriority, Resolution, SampleRate, Settings, Tr, VideoCodec,
};
use crate::ui::{
    self, CardKind, Icon, Palette, StatusTone, WindowClass, body_small, card,
    connected_button_group, draw_m3_morphing_polygon, drop_zone, expressive_slider, font_bold,
    icon_button, inset_divider, label, list_card, option_grid, paint_icon, path_field, plain_card,
    reveal_dropdown, shape, status_pill, switch_row, text_field, title_small, wave_progress,
};

// ------------------------------------------------------------- scaffolding --

fn page_header(ui: &mut egui::Ui, palette: &Palette, page: Page, tr: Tr) {
    ui.label(
        egui::RichText::new(page.title(tr))
            .font(crate::fonts::regular(24.0))
            .color(palette.on_surface),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(page.subtitle(tr))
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

pub fn convert_page(app: &mut App, ui: &mut egui::Ui, win_class: WindowClass) {
    let palette = app.palette.clone();
    let tr = app.tr();
    page_header(ui, &palette, Page::Convert, tr);

    let mut remove: Option<usize> = None;
    let mut toggle_extract: Option<usize> = None;
    let mut focus_kind: Option<Kind> = None;
    let mut pick = false;
    let mut clear_all = false;
    let mut start_all = false;

    let two_column = !matches!(win_class, WindowClass::Compact | WindowClass::Medium)
        && ui.available_width() >= 760.0;

    if two_column {
        let right_width = 344.0_f32.min(ui.available_width() * 0.42).max(300.0);
        let (left_rect, right_rect) = split_columns(ui, right_width);
        let cta_rect = Rect::from_min_max(
            pos2(right_rect.left(), right_rect.bottom() - 44.0),
            right_rect.max,
        );
        let footer_rect = Rect::from_min_max(
            pos2(right_rect.left(), cta_rect.top() - 10.0 - 44.0),
            pos2(right_rect.right(), cta_rect.top() - 10.0),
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
                tr,
                &mut pick,
                &mut remove,
                &mut toggle_extract,
                &mut focus_kind,
                &mut clear_all,
            );
        });

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(right_scroll)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.set_width(right_scroll.width());
                settings_panel(app, ui, &palette, tr, right_scroll.height());
            },
        );

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(footer_rect)
                .layout(Layout::left_to_right(Align::Min)),
            |ui| {
                ui.set_width(footer_rect.width());
                output_footer(app, ui, &palette, tr);
            },
        );

        ui.scope_builder(
            UiBuilder::new()
                .max_rect(cta_rect)
                .layout(Layout::left_to_right(Align::Min)),
            |ui| {
                ui.set_width(cta_rect.width());
                if start_convert_cta(app, ui, &palette, tr) {
                    start_all = true;
                }
            },
        );
    } else {
        ScrollArea::vertical()
            .id_salt("convert_single_col")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                convert_left_column(
                    app,
                    ui,
                    &palette,
                    tr,
                    &mut pick,
                    &mut remove,
                    &mut toggle_extract,
                    &mut focus_kind,
                    &mut clear_all,
                );
                ui.add_space(16.0);
                settings_panel(app, ui, &palette, tr, 420.0);
                ui.add_space(12.0);
                output_footer(app, ui, &palette, tr);
                ui.add_space(10.0);
                if start_convert_cta(app, ui, &palette, tr) {
                    start_all = true;
                }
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
    if clear_all {
        app.staged.clear();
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
    if start_all {
        app.start_all_staged();
    }
}

fn start_convert_cta(app: &App, ui: &mut egui::Ui, palette: &Palette, tr: Tr) -> bool {
    let count = app.staged.len();
    let enabled = count > 0 && app.settings.ffmpeg_ready();
    let label = tr.start_convert(count);
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ui.available_width(), 44.0),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let radius = shape::pill();
    let (fill, fg) = if enabled {
        (palette.primary, palette.on_primary)
    } else {
        (
            Palette::alpha(palette.on_surface, 0.12),
            Palette::alpha(palette.on_surface, 0.38),
        )
    };
    ui.painter().rect_filled(rect, radius, fill);
    if enabled {
        ui::StateLayer::paint(ui, rect, radius, fg, &resp);
    }
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, label, font_bold(14.0), fg);
    enabled && resp.clicked()
}

#[allow(clippy::too_many_arguments)]
fn convert_left_column(
    app: &App,
    ui: &mut egui::Ui,
    palette: &Palette,
    tr: Tr,
    pick: &mut bool,
    remove: &mut Option<usize>,
    toggle_extract: &mut Option<usize>,
    focus_kind: &mut Option<Kind>,
    clear_all: &mut bool,
) {
    if drop_zone(
        ui,
        palette,
        Id::new("fm-unified-drop"),
        tr.drop_title(),
        tr.drop_subtitle(),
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
                egui::RichText::new(tr.staged_header(count))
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
                        status_pill(ui, palette, &format!("{} {n}", tr.kind_label(kind)), tone);
                        ui.add_space(4.0);
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(12.0);
                if count > 0 {
                    if ui::text_button(ui, palette, tr.clear()).clicked() {
                        *clear_all = true;
                    }
                    ui.add_space(4.0);
                    ui.label(body_small(
                        palette,
                        ui::human_size(app.total_staged_bytes()),
                    ));
                }
            });
        });
        ui.add_space(8.0);

        if count == 0 {
            empty_state(ui, palette, tr);
        } else {
            for index in 0..count {
                if index > 0 {
                    inset_divider(ui, palette);
                }
                let action = file_row(ui, palette, app, index, tr);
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

fn empty_state(ui: &mut egui::Ui, palette: &Palette, tr: Tr) {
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
            egui::RichText::new(tr.empty_title())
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

fn file_row(ui: &mut egui::Ui, palette: &Palette, app: &App, index: usize, tr: Tr) -> RowAction {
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
    let actions_width = if can_extract { 164.0 } else { 52.0 };
    let text_width = (child.available_width() - actions_width).max(110.0);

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
            let meta = file.summary(tr);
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
            let chip_label = if is_audio {
                tr.extract_audio()
            } else {
                tr.transcode_video()
            };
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

fn settings_panel(app: &mut App, ui: &mut egui::Ui, palette: &Palette, tr: Tr, max_height: f32) {
    let present = app.present_kinds();
    if present.len() == 1 && app.active_kind != present[0] {
        app.active_kind = present[0];
    }

    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), max_height),
        Layout::top_down(Align::Min),
        |ui| {
            card(ui, palette, CardKind::Filled, |ui| {
                ui.set_width(ui.available_width());

                ui.horizontal(|ui| {
                    ui.label(title_small(palette, tr.kind_settings_title(app.active_kind)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let badge_text = if present.is_empty() {
                            tr.badge_preview().to_owned()
                        } else if present.len() == 1 {
                            tr.badge_matched(present[0])
                        } else {
                            tr.badge_mixed().to_owned()
                        };
                        status_pill(ui, palette, &badge_text, StatusTone::Primary);
                    });
                });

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
                                format!("{} ({n})", tr.kind_label(*k))
                            } else {
                                tr.kind_label(*k).to_owned()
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
                    .show(ui, |ui| settings_body(app, ui, app.active_kind, palette, tr));
            });
        },
    );
}

fn settings_body(app: &mut App, ui: &mut egui::Ui, kind: Kind, palette: &Palette, tr: Tr) {
    ui.set_width(ui.available_width());
    match kind {
        Kind::Video => {
            section(ui, palette, tr.sec_container());
            let containers = Container::ALL;
            let labels: Vec<&str> = containers.iter().map(|v| tr.container(*v)).collect();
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
                section(ui, palette, tr.sec_vcodec());
                let codecs = VideoCodec::ALL;
                let labels: Vec<&str> = codecs.iter().map(|c| tr.vcodec(*c)).collect();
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
                tr.output_summary(&app.video.format.label(), app.video.format.extension()),
            ));

            if app.video.format.uses_preset() {
                ui.add_space(16.0);
                section(ui, palette, tr.sec_preset());
                let mut preset_idx = EncodePreset::ALL
                    .iter()
                    .position(|p| *p == app.video.preset)
                    .unwrap_or(2);
                let labels: Vec<&str> = EncodePreset::ALL.iter().map(|p| tr.encode_preset(*p)).collect();
                if option_grid(ui, palette, "vpreset", &labels, &mut preset_idx, 4) {
                    app.video.preset = EncodePreset::ALL[preset_idx];
                }
            }

            if app.video.format.uses_quality() {
                ui.add_space(16.0);
                quality_slider(ui, palette, &mut app.video.quality, 16.0, 32.0, tr.sec_crf(), tr.crf_hint());
            } else if matches!(app.video.format.codec, VideoCodec::Copy) {
                ui.add_space(12.0);
                ui.label(body_small(palette, tr.copy_hint()));
            } else if matches!(app.video.format.container, Container::Gif) {
                ui.add_space(12.0);
                ui.label(body_small(palette, tr.gif_hint()));
            } else {
                ui.add_space(12.0);
                ui.label(body_small(palette, tr.prores_hint()));
            }

            if !matches!(app.video.format.codec, VideoCodec::Copy) {
                ui.add_space(16.0);
                section(ui, palette, tr.sec_resolution());
                let mut resolution = Resolution::ALL
                    .iter()
                    .position(|v| *v == app.video.resolution)
                    .unwrap_or(0);
                let labels: Vec<&str> = Resolution::ALL.iter().map(|v| tr.resolution(*v)).collect();
                if option_grid(ui, palette, "vres", &labels, &mut resolution, 3) {
                    app.video.resolution = Resolution::ALL[resolution];
                }

                ui.add_space(16.0);
                section(ui, palette, tr.sec_fps());
                let mut fps = FrameRate::ALL
                    .iter()
                    .position(|v| *v == app.video.fps)
                    .unwrap_or(0);
                let labels: Vec<&str> = FrameRate::ALL.iter().map(|v| tr.fps(*v)).collect();
                if option_grid(ui, palette, "vfps", &labels, &mut fps, 5) {
                    app.video.fps = FrameRate::ALL[fps];
                }
            }

            if !matches!(app.video.format.container, Container::Gif) {
                ui.add_space(16.0);
                section(ui, palette, tr.sec_audio_track());
                let mut track = AudioTrack::ALL
                    .iter()
                    .position(|v| *v == app.video.audio)
                    .unwrap_or(0);
                let labels: Vec<&str> = AudioTrack::ALL.iter().map(|v| tr.audio_track(*v)).collect();
                if option_grid(ui, palette, "vaudio", &labels, &mut track, 3) {
                    app.video.audio = AudioTrack::ALL[track];
                }
            }

            if app.video.format.supports_hardware() {
                ui.add_space(12.0);
                let mut hardware = app.video.hardware;
                let desc = tr.gpu_accel_desc(app.settings.hw_accel);
                if switch_row(ui, palette, tr.gpu_accel(), &desc, &mut hardware).changed() {
                    app.video.hardware = hardware;
                }
            }
        }
        Kind::Audio => {
            section(ui, palette, tr.sec_format());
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
                section(ui, palette, tr.sec_bitrate());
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
                ui.label(body_small(palette, tr.lossless_audio_hint()));
            }

            ui.add_space(16.0);
            section(ui, palette, tr.sec_sample_rate());
            let mut sr = SampleRate::ALL
                .iter()
                .position(|v| *v == app.audio.sample_rate)
                .unwrap_or(0);
            let labels: Vec<&str> = SampleRate::ALL.iter().map(|v| tr.sample_rate(*v)).collect();
            if option_grid(ui, palette, "asr", &labels, &mut sr, 4) {
                app.audio.sample_rate = SampleRate::ALL[sr];
            }

            ui.add_space(16.0);
            section(ui, palette, tr.sec_channels());
            let mut ch = AudioChannels::ALL
                .iter()
                .position(|v| *v == app.audio.channels)
                .unwrap_or(1);
            let labels: Vec<&str> = AudioChannels::ALL.iter().map(|v| tr.audio_channels(*v)).collect();
            if option_grid(ui, palette, "ach", &labels, &mut ch, 3) {
                app.audio.channels = AudioChannels::ALL[ch];
            }

            ui.add_space(12.0);
            let mut norm = app.audio.normalize;
            if switch_row(ui, palette, tr.loudnorm_title(), tr.loudnorm_desc(), &mut norm).changed() {
                app.audio.normalize = norm;
            }
        }
        Kind::Image => {
            section(ui, palette, tr.sec_format());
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
                quality_slider(ui, palette, &mut app.image.quality, 1.0, 100.0, tr.sec_img_quality(), tr.quality_hint());
            } else {
                ui.add_space(12.0);
                ui.label(body_small(palette, tr.lossless_img_hint()));
            }

            if !matches!(app.image.format, ImageFormat::Ico) {
                ui.add_space(16.0);
                section(ui, palette, tr.sec_img_size());
                let mut size = ImageSize::ALL
                    .iter()
                    .position(|v| *v == app.image.size)
                    .unwrap_or(0);
                let labels: Vec<&str> = ImageSize::ALL.iter().map(|v| tr.img_size(*v)).collect();
                if option_grid(ui, palette, "isize", &labels, &mut size, 3) {
                    let picked = ImageSize::ALL[size];
                    if picked == ImageSize::Custom && app.image.size != ImageSize::Custom {
                        app.reveal_custom = true;
                    }
                    app.image.size = picked;
                }

                if app.image.size == ImageSize::Custom {
                    ui.add_space(12.0);
                    custom_size_fields(app, ui, palette, tr);
                }
            }

            ui.add_space(16.0);
            section(ui, palette, tr.sec_rotation());
            let mut rot = ImageRotation::ALL
                .iter()
                .position(|v| *v == app.image.rotation)
                .unwrap_or(0);
            let labels: Vec<&str> = ImageRotation::ALL.iter().map(|v| tr.img_rotation(*v)).collect();
            if option_grid(ui, palette, "irot", &labels, &mut rot, 2) {
                app.image.rotation = ImageRotation::ALL[rot];
            }

            ui.add_space(12.0);
            let mut strip = app.image.strip_metadata;
            if switch_row(ui, palette, tr.strip_exif_title(), tr.strip_exif_desc(), &mut strip).changed() {
                app.image.strip_metadata = strip;
            }
        }
    }
    ui.add_space(8.0);
}

fn output_footer(app: &mut App, ui: &mut egui::Ui, palette: &Palette, tr: Tr) {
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
        tr.output_to_source().to_owned()
    } else {
        tr.output_to_dir(&shorten_path(target, 28))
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
    hint: &str,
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
    ui.label(body_small(palette, hint));
}

fn custom_size_fields(app: &mut App, ui: &mut egui::Ui, palette: &Palette, tr: Tr) {
    let field_width = ((ui.available_width() - 8.0) / 2.0).max(110.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.vertical(|ui| {
            ui.label(body_small(palette, tr.width_px()));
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
            ui.label(body_small(palette, tr.height_px()));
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
        tr.custom_scale_hint(app.image.custom_width, app.image.custom_height),
    ));
}

// ------------------------------------------------------------------ queue --

pub fn queue_page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    let tr = app.tr();
    page_header(ui, &palette, Page::Queue, tr);

    let pending = app.pending_jobs();
    let done = app
        .jobs
        .iter()
        .filter(|job| job.status == JobStatus::Done)
        .count();

    ui.horizontal(|ui| {
        ui.label(body_small(&palette, tr.queue_summary(pending, done, app.jobs.len())));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui::text_button(ui, &palette, tr.clear_finished()).clicked() {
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
                    egui::RichText::new(tr.queue_empty_title())
                        .font(font_bold(16.0))
                        .color(palette.on_surface),
                );
                ui.add_space(4.0);
                ui.label(body_small(&palette, tr.queue_empty_desc()));
                ui.add_space(12.0);
                if ui::tonal_button(ui, &palette, tr.go_add_files()).clicked() {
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
                    let status_text = match job.status {
                        JobStatus::Queued => tr.status_queued().to_owned(),
                        JobStatus::Running => tr.status_running_pct(job.percent),
                        JobStatus::Done => tr.status_done().to_owned(),
                        JobStatus::Failed => tr.status_failed().to_owned(),
                        JobStatus::Canceled => tr.status_canceled().to_owned(),
                    };
                    let eta_str = job.eta.map(ui::human_duration);
                    let detail = match job.status {
                        JobStatus::Running => tr.detail_speed_eta(&job.speed, eta_str.as_deref()),
                        JobStatus::Done => tr.detail_done(&job.spec.output.display().to_string()),
                        JobStatus::Failed => friendly_error(job.error.as_deref().unwrap_or("")),
                        JobStatus::Canceled => tr.detail_canceled().to_owned(),
                        JobStatus::Queued => tr.detail_queued().to_owned(),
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
        return "FFmpeg conversion failed".to_owned();
    }
    let last = text.lines().last().unwrap_or(text).trim();
    if last.chars().count() > 120 {
        let head: String = last.chars().take(117).collect();
        return format!("{head}…");
    }
    last.to_owned()
}

// --------------------------------------------------------------- settings --

pub fn settings_page(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette.clone();
    let tr = app.tr();
    page_header(ui, &palette, Page::Settings, tr);
    let ctx = ui.ctx().clone();
    let max_w = 780.0_f32.min(ui.available_width());

    ScrollArea::vertical()
        .id_salt("settings_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(max_w);
            let mut dirty = false;
            let mut recheck = false;

            // 1. Appearance & Language (top for quick 5-UN-language switching!)
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, tr.card_appearance()));
                ui.add_space(12.0);

                ui.label(label(&palette, tr.language_lbl()));
                ui.add_space(6.0);
                let lang_labels: Vec<String> = Lang::ALL.iter().map(|l| l.label().to_owned()).collect();
                let mut lang_idx = Lang::ALL
                    .iter()
                    .position(|l| *l == app.settings.lang)
                    .unwrap_or(0);
                if connected_button_group(
                    ui,
                    &palette,
                    Id::new("fm-lang-group"),
                    &lang_labels,
                    &mut lang_idx,
                    app.settings.motion,
                ) {
                    app.settings.lang = Lang::ALL[lang_idx];
                    dirty = true;
                }

                ui.add_space(14.0);
                ui.label(label(&palette, tr.seed_lbl()));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for (idx, (_, rgb)) in SEEDS.iter().enumerate() {
                        let selected = app.settings.seed == *rgb;
                        if seed_chip(ui, &palette, tr.seed_name(idx), seed_swatch(*rgb), selected)
                            .clicked()
                        {
                            app.settings.seed = *rgb;
                            dirty = true;
                            app.refresh_palette(&ctx);
                        }
                    }
                });

                ui.add_space(14.0);
                let mut dark = app.settings.dark;
                if switch_row(ui, &palette, tr.dark_mode_title(), tr.dark_mode_desc(), &mut dark)
                    .changed()
                {
                    app.settings.dark = dark;
                    dirty = true;
                    app.refresh_palette(&ctx);
                }

                ui.add_space(14.0);
                ui.label(label(&palette, tr.motion_lbl()));
                ui.add_space(6.0);
                let mot_labels: Vec<String> =
                    MotionProfile::ALL.iter().map(|m| tr.motion(*m).to_owned()).collect();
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
                if switch_row(ui, &palette, tr.splash_title(), tr.splash_desc(), &mut splash)
                    .changed()
                {
                    app.settings.show_splash = splash;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 2. Engine -----------------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, tr.card_engine()));
                ui.add_space(12.0);

                ui.horizontal_wrapped(|ui| {
                    let ff_ready = app.settings.ffmpeg_ready();
                    let fp_ready = app.settings.ffprobe_ready();
                    status_pill(
                        ui,
                        &palette,
                        if ff_ready { tr.ffmpeg_ok() } else { tr.ffmpeg_err() },
                        if ff_ready { StatusTone::Success } else { StatusTone::Error },
                    );
                    ui.add_space(6.0);
                    status_pill(
                        ui,
                        &palette,
                        if fp_ready { tr.ffprobe_ok() } else { tr.ffprobe_err() },
                        if fp_ready { StatusTone::Success } else { StatusTone::Neutral },
                    );
                    ui.add_space(8.0);
                    let version = app
                        .ffmpeg_version
                        .clone()
                        .unwrap_or_else(|| tr.version_probing().to_owned());
                    ui.add(egui::Label::new(body_small(&palette, version)).truncate());
                });

                ui.add_space(14.0);
                ui.label(label(&palette, tr.ffmpeg_path_lbl()));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 120.0).max(160.0);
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
                    if ui::tonal_button(ui, &palette, tr.auto_detect()).clicked() {
                        app.settings.detect();
                        dirty = true;
                        recheck = true;
                    }
                });

                ui.add_space(12.0);
                ui.label(label(&palette, tr.ffprobe_path_lbl()));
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
                ui.label(label(&palette, tr.hw_pref_lbl()));
                ui.add_space(6.0);
                let hw_labels: Vec<String> =
                    HwAccel::ALL.iter().map(|h| tr.hw_accel(*h).to_owned()).collect();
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
                ui.label(label(&palette, tr.extra_args_lbl()));
                ui.add_space(6.0);
                let extra_w = ui.available_width().max(160.0);
                if text_field(
                    ui,
                    &palette,
                    Id::new("fm-extra-args"),
                    &mut app.settings.extra_args,
                    "-threads 4 -loglevel warning",
                    extra_w,
                )
                .changed()
                {
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 3. Output & Naming --------------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, tr.card_output()));
                ui.add_space(12.0);

                ui.label(label(&palette, tr.default_out_lbl()));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let has_dir = !app.settings.output_dir.trim().is_empty();
                    let btn_space = if has_dir { 148.0 } else { 48.0 };
                    let w = (ui.available_width() - btn_space).max(160.0);
                    if path_field(
                        ui,
                        &palette,
                        Id::new("default_output"),
                        &mut app.settings.output_dir,
                        tr.default_out_hint(),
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
                    if has_dir && ui::text_button(ui, &palette, tr.reset_same_dir()).clicked() {
                        app.settings.output_dir.clear();
                        dirty = true;
                    }
                });

                ui.add_space(16.0);
                ui.label(label(&palette, tr.name_tpl_lbl()));
                ui.add_space(6.0);
                let tpl_labels: Vec<String> = FilenameTemplate::ALL
                    .iter()
                    .map(|t| tr.filename_template(*t).to_owned())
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
                ui.label(label(&palette, tr.conflict_lbl()));
                ui.add_space(6.0);
                let pol_labels: Vec<String> = ConflictPolicy::ALL
                    .iter()
                    .map(|p| tr.conflict_policy(*p).to_owned())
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
                    tr.preserve_meta_title(),
                    tr.preserve_meta_desc(),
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
                    tr.reveal_done_title(),
                    tr.reveal_done_desc(),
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
                    tr.del_src_title(),
                    tr.del_src_desc(),
                    &mut del_src,
                )
                .changed()
                {
                    app.settings.delete_source_after = del_src;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 4. Performance & Queue ----------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, tr.card_perf()));
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.label(label(&palette, tr.concurrency_lbl()));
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
                expressive_slider(ui, &palette, &mut value, 1.0..=8.0, width);
                app.settings.concurrency = value.round().clamp(1.0, 8.0) as usize;
                if (app.settings.concurrency as f32 - previous).abs() > 0.1 {
                    app.engine.set_concurrency(app.settings.concurrency);
                    dirty = true;
                }
                ui.add_space(4.0);
                ui.label(body_small(&palette, tr.concurrency_hint()));

                ui.add_space(16.0);
                ui.label(label(&palette, tr.priority_lbl()));
                ui.add_space(6.0);
                let prio_labels: Vec<String> = ProcessPriority::ALL
                    .iter()
                    .map(|p| tr.priority(*p).to_owned())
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
                    tr.auto_queue_title(),
                    tr.auto_queue_desc(),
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
                    tr.auto_clear_title(),
                    tr.auto_clear_desc(),
                    &mut auto_clr,
                )
                .changed()
                {
                    app.settings.auto_clear_done = auto_clr;
                    dirty = true;
                }
            });

            ui.add_space(16.0);

            // 5. About & Config Actions -------------------------------------
            plain_card(ui, &palette, |ui| {
                ui.set_width(ui.available_width());
                ui.label(title_small(&palette, tr.card_about()));
                ui.add_space(8.0);
                ui.label(body_small(&palette, tr.about_line1()));
                ui.add_space(4.0);
                ui.label(body_small(&palette, tr.about_line2()));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui::tonal_button(ui, &palette, tr.open_config_dir()).clicked()
                        && let Some(dir) = Settings::file().parent()
                    {
                        let _ = std::fs::create_dir_all(dir);
                        open_folder(dir);
                    }
                    ui.add_space(8.0);
                    if ui::text_button(ui, &palette, tr.reset_defaults()).clicked() {
                        let keep_ffmpeg = app.settings.ffmpeg.clone();
                        let keep_ffprobe = app.settings.ffprobe.clone();
                        let keep_lang = app.settings.lang;
                        app.settings = Settings {
                            ffmpeg: keep_ffmpeg,
                            ffprobe: keep_ffprobe,
                            lang: keep_lang,
                            ..Settings::default()
                        };
                        app.engine.set_concurrency(app.settings.concurrency);
                        app.refresh_palette(&ctx);
                        dirty = true;
                        app.toast(tr.toast_reset_done());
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

pub fn engine_footer(app: &mut App, ui: &mut egui::Ui, palette: &Palette) {
    let tr = app.tr();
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
        if ready { tr.engine_ready() } else { tr.engine_missing() },
        crate::fonts::regular(12.0),
        palette.on_surface_variant,
    );
    if response.clicked() {
        app.go(Page::Settings);
    }
}

pub fn toast(app: &mut App, ctx: &egui::Context) {
    let Some(toast) = &app.toast else { return };
    let palette = app.palette.clone();
    let text = toast.text.clone();

    let screen = ctx.content_rect();
    let width = 360.0_f32.min(screen.width() - 48.0);
    egui::Area::new(Id::new("toast"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -32.0))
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
