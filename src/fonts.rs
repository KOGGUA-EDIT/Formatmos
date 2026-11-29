//! System font registration: one regular and one bold CJK face.
//!
//! egui's bundled fonts stop at Latin, so Chinese labels need a system face.
//! Both faces are read on the boot worker and installed once; the bytes are
//! moved into egui, never copied twice.
//!
//! The regular face is put *first* in the proportional family so Latin and
//! CJK share one design (Microsoft YaHei), instead of mixing Ubuntu's
//! thin Latin with a heavier Chinese face.

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

/// Family used for body text.
pub const REGULAR: &str = "fm-cjk";
/// Family used for titles, labels and buttons.
pub const BOLD: &str = "fm-bold-face";
/// Family name as exposed to widgets.
pub const BOLD_FAMILY: &str = "fm-bold";

const REGULAR_FACES: &[&str] = &[
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\msyhl.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\Deng.ttf",
    r"C:\Windows\Fonts\simsun.ttc",
];

const BOLD_FACES: &[&str] = &[
    r"C:\Windows\Fonts\msyhbd.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\Dengb.ttf",
];

/// A face read from the system font directory.
pub struct Face {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// Both faces, either of which may be missing.
#[derive(Default)]
pub struct Faces {
    pub regular: Option<Face>,
    pub bold: Option<Face>,
}

impl Faces {
    /// Rough size in megabytes, logged at boot.
    pub fn megabytes(&self) -> f32 {
        let bytes = self.regular.as_ref().map_or(0, |f| f.bytes.len())
            + self.bold.as_ref().map_or(0, |f| f.bytes.len());
        bytes as f32 / (1024.0 * 1024.0)
    }
}

/// Reads the CJK faces. Roughly 36 MB, so it runs off the UI thread.
pub fn load_faces() -> Faces {
    let regular = read_first("FORMATMOS_FONT", REGULAR_FACES);
    let bold = read_first("FORMATMOS_FONT_BOLD", BOLD_FACES);
    Faces { regular, bold }
}

fn read_first(env: &str, candidates: &[&str]) -> Option<Face> {
    if let Some(custom) = std::env::var_os(env) {
        let path = std::path::PathBuf::from(custom);
        if let Ok(bytes) = std::fs::read(&path) {
            return Some(Face {
                path: path.display().to_string(),
                bytes,
            });
        }
    }
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            return Some(Face {
                path: (*path).to_owned(),
                bytes,
            });
        }
    }
    None
}

/// Registers both faces. Call once, before installing the style.
pub fn install(ctx: &egui::Context, faces: Faces) {
    let mut fonts = FontDefinitions::default();

    if let Some(face) = faces.regular {
        log(&format!("[boot] cjk face {}", face.path));
        let data = FontData::from_owned(face.bytes);
        fonts.font_data.insert(REGULAR.to_owned(), Arc::new(data));
    }
    if let Some(face) = faces.bold {
        log(&format!("[boot] bold face {}", face.path));
        let data = FontData::from_owned(face.bytes);
        fonts.font_data.insert(BOLD.to_owned(), Arc::new(data));
    }

    // Regular first: YaHei's Latin is close enough to Segoe UI that the whole
    // UI reads as one typeface.
    if fonts.font_data.contains_key(REGULAR) {
        if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
            list.insert(0, REGULAR.to_owned());
        }
        if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
            list.push(REGULAR.to_owned());
        }
    }

    // The bold family must always resolve, even when neither face was found
    // (tests, or a machine without the CJK fonts): fall back to egui's own
    // proportional list instead of binding a missing key.
    let default_list = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let bold_list = if fonts.font_data.contains_key(BOLD) {
        let mut list = vec![BOLD.to_owned()];
        if fonts.font_data.contains_key(REGULAR) {
            list.push(REGULAR.to_owned());
        }
        list.extend(default_list);
        list
    } else if fonts.font_data.contains_key(REGULAR) {
        let mut list = vec![REGULAR.to_owned()];
        list.extend(default_list);
        list
    } else {
        default_list
    };
    if !bold_list.is_empty() {
        fonts
            .families
            .insert(FontFamily::Name(BOLD_FAMILY.into()), bold_list);
    }

    ctx.set_fonts(fonts);
}

/// A bold-family [`egui::FontId`], falling back to regular automatically.
#[must_use]
pub fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name(BOLD_FAMILY.into()))
}

/// A regular-family [`egui::FontId`].
#[must_use]
pub fn regular(size: f32) -> egui::FontId {
    egui::FontId::proportional(size)
}

fn log(message: &str) {
    if std::env::var_os("FORMATMOS_QUIET").is_none() {
        eprintln!("{message}");
    }
}
