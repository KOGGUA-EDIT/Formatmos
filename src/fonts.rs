//! System font registration: one regular and one medium/bold CJK face.
//!
//! Built off the UI thread so the first frame of the M3 launch splash renders
//! immediately without blocking on 30+ MB font disk I/O.

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontTweak};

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
    r"C:\Windows\Fonts\Dengb.ttf",
    r"C:\Windows\Fonts\simhei.ttf",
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

/// Reads the CJK faces. Runs off the UI thread during splash warmup.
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

/// Builds `FontDefinitions` off-thread with M3 optical vertical centering tweak.
#[must_use]
pub fn build_definitions(faces: Faces) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    let cjk_tweak = FontTweak {
        scale: 1.0,
        y_offset_factor: 0.03,
        ..Default::default()
    };

    if let Some(face) = faces.regular {
        log(&format!("[boot] cjk face {}", face.path));
        let mut data = FontData::from_owned(face.bytes);
        data.tweak = cjk_tweak;
        fonts.font_data.insert(REGULAR.to_owned(), Arc::new(data));
    }
    if let Some(face) = faces.bold {
        log(&format!("[boot] medium/bold face {}", face.path));
        let mut data = FontData::from_owned(face.bytes);
        data.tweak = cjk_tweak;
        fonts.font_data.insert(BOLD.to_owned(), Arc::new(data));
    }

    if fonts.font_data.contains_key(REGULAR) {
        if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
            list.insert(0, REGULAR.to_owned());
        }
        if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
            list.push(REGULAR.to_owned());
        }
    }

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

    fonts
}

/// Registers both faces immediately.
pub fn install(ctx: &egui::Context, faces: Faces) {
    ctx.set_fonts(build_definitions(faces));
}

/// Registers an empty placeholder bold family so frame-1 fallback never panics
/// before async CJK fonts arrive.
pub fn install_fallback(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let default_list = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fonts
        .families
        .insert(FontFamily::Name(BOLD_FAMILY.into()), default_list);
    ctx.set_fonts(fonts);
}

/// A medium/bold-family [`egui::FontId`], falling back to regular automatically.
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
