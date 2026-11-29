//! Formatmos — a Material 3 Expressive media converter for Windows.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod app;
mod core;
mod fonts;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    // On Windows, bind directly to Vulkan so transparent frameless windows
    // composite cleanly with zero black border (matching Vismos).
    let mut wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default();
    #[cfg(windows)]
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut setup) = wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends = eframe::wgpu::Backends::VULKAN;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Formatmos")
            .with_inner_size([1240.0, 840.0])
            .with_min_inner_size([560.0, 520.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_icon(std::sync::Arc::new(app_icon())),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Formatmos",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

/// The window icon, drawn procedurally: a violet rounded square with two
/// white arrows pointing at each other.
fn app_icon() -> egui::IconData {
    const SIZE: usize = 64;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];
    let radius = 16.0_f32;

    let put = |rgba: &mut Vec<u8>, x: usize, y: usize, color: [u8; 4]| {
        let index = (y * SIZE + x) * 4;
        rgba[index..index + 4].copy_from_slice(&color);
    };

    for y in 0..SIZE {
        for x in 0..SIZE {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if inside_round_rect(px, py, SIZE as f32, radius) {
                let mix = py / SIZE as f32;
                let r = (155.0 + (109.0 - 155.0) * mix).round() as u8;
                let g = (114.0 + (59.0 - 114.0) * mix).round() as u8;
                let b = (255.0 + (224.0 - 255.0) * mix).round() as u8;
                put(&mut rgba, x, y, [r, g, b, 255]);
            }
        }
    }

    for x in 16..46 {
        for y in 24..28 {
            put(&mut rgba, x, y, [255, 255, 255, 255]);
        }
    }
    for step in 0..10 {
        for y in (24 - step)..(28 + step) {
            for x in (46 + step)..(48 + step) {
                put(&mut rgba, x, y, [255, 255, 255, 255]);
            }
        }
    }
    for x in 18..48 {
        for y in 38..42 {
            put(&mut rgba, x, y, [255, 255, 255, 255]);
        }
    }
    for step in 0..10 {
        for y in (34 - step)..(46 + step) {
            for x in (16 - step)..(18 - step) {
                if x < SIZE && y < SIZE {
                    put(&mut rgba, x, y, [255, 255, 255, 255]);
                }
            }
        }
    }

    egui::IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

fn inside_round_rect(x: f32, y: f32, size: f32, radius: f32) -> bool {
    let (left, top, right, bottom) = (radius, radius, size - radius, size - radius);
    if x >= left && x <= right || y >= top && y <= bottom {
        return true;
    }
    let cx = if x < left {
        left
    } else if x > right {
        right
    } else {
        x
    };
    let cy = if y < top {
        top
    } else if y > bottom {
        bottom
    } else {
        y
    };
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= radius * radius
}
