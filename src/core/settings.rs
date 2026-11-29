//! Persisted preferences.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// App settings, stored as JSON under the user's config directory.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// ffmpeg executable.
    pub ffmpeg: String,
    /// ffprobe executable.
    pub ffprobe: String,
    /// Parallel encoders.
    pub concurrency: usize,
    /// Seed colour packed as `0xRRGGBB`.
    pub seed: u32,
    /// Dark scheme.
    pub dark: bool,
    /// Expressive springs instead of the standard profile.
    pub expressive: bool,
    /// Output directory; empty means "next to the source".
    pub output_dir: String,
    /// Open Explorer when a job finishes.
    pub open_when_done: bool,
    /// Replace the destination instead of picking a new name.
    pub overwrite: bool,
    /// Last directory used by the file picker.
    pub last_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ffmpeg: String::new(),
            ffprobe: String::new(),
            concurrency: 2,
            seed: 0x8B5C_F8,
            dark: true,
            expressive: true,
            output_dir: String::new(),
            open_when_done: false,
            overwrite: false,
            last_dir: String::new(),
        }
    }
}

impl Settings {
    /// `%APPDATA%\Formatmos\settings.json`.
    #[must_use]
    pub fn file() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Formatmos")
            .join("settings.json")
    }

    /// Reads the file, falling back to defaults on any error.
    #[must_use]
    pub fn load() -> Self {
        let mut settings: Self = std::fs::read_to_string(Self::file())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        settings.sanitize();
        if settings.ffmpeg.is_empty() || !Path::new(&settings.ffmpeg).exists() {
            settings.detect();
        }
        settings
    }

    /// Writes the file, ignoring errors (preferences are best-effort).
    pub fn save(&self) {
        let path = Self::file();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }

    fn sanitize(&mut self) {
        self.concurrency = self.concurrency.clamp(1, 8);
        if self.ffprobe.is_empty() {
            self.ffprobe = String::new();
        }
    }

    /// Finds an ffmpeg binary and derives ffprobe from the same folder.
    pub fn detect(&mut self) {
        let candidates = [
            PathBuf::from(r"D:\ruanjian\ffmpeg.exe"),
            PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"),
            PathBuf::from(r"C:\Program Files\ffmpeg\bin\ffmpeg.exe"),
        ];
        let mut found: Option<PathBuf> = None;
        for candidate in candidates {
            if candidate.exists() {
                found = Some(candidate);
                break;
            }
        }
        if found.is_none() {
            // `where ffmpeg` works even when only PATH has it.
            let output = crate::core::hidden_command(Path::new("where"))
                .arg("ffmpeg")
                .output();
            if let Ok(output) = output
                && output.status.success()
            {
                let text = String::from_utf8_lossy(&output.stdout);
                if let Some(line) = text.lines().next() {
                    let path = PathBuf::from(line.trim());
                    if path.exists() {
                        found = Some(path);
                    }
                }
            }
        }

        if let Some(ffmpeg) = found {
            self.ffmpeg = ffmpeg.display().to_string();
            let ffprobe = ffmpeg.with_file_name("ffprobe.exe");
            if ffprobe.exists() {
                self.ffprobe = ffprobe.display().to_string();
            }
        }
    }

    /// ffmpeg exists and is executable.
    #[must_use]
    pub fn ffmpeg_ready(&self) -> bool {
        !self.ffmpeg.is_empty() && Path::new(&self.ffmpeg).exists()
    }

    /// The directory a source file should be written to.
    #[must_use]
    pub fn destination_dir(&self, source: &Path) -> PathBuf {
        if self.output_dir.trim().is_empty() {
            source
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        } else {
            PathBuf::from(self.output_dir.trim())
        }
    }

    /// `0xRRGGBB` to egui colour.
    #[must_use]
    pub fn seed_color(&self) -> eframe::egui::Color32 {
        eframe::egui::Color32::from_rgb(
            ((self.seed >> 16) & 0xFF) as u8,
            ((self.seed >> 8) & 0xFF) as u8,
            (self.seed & 0xFF) as u8,
        )
    }
}
