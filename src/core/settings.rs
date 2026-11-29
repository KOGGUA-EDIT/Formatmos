//! Persisted preferences.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::Lang;

/// What to do when the destination file already exists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictPolicy {
    /// Pick `name (2).ext`, `name (3).ext`, ...
    #[default]
    Rename,
    /// Overwrite existing file.
    Overwrite,
    /// Skip submitting the job if destination exists.
    Skip,
}

impl ConflictPolicy {
    pub const ALL: [Self; 3] = [Self::Rename, Self::Overwrite, Self::Skip];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Rename => "自动重命名",
            Self::Overwrite => "覆盖同名",
            Self::Skip => "跳过已存在",
        }
    }
}

/// Output file naming rule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilenameTemplate {
    /// Keep original stem.
    #[default]
    Original,
    /// Append `_converted`.
    ConvertedSuffix,
    /// Append `_<ext>`.
    FormatSuffix,
    /// Append user-defined suffix.
    CustomSuffix,
}

impl FilenameTemplate {
    pub const ALL: [Self; 4] = [
        Self::Original,
        Self::ConvertedSuffix,
        Self::FormatSuffix,
        Self::CustomSuffix,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "保持原名",
            Self::ConvertedSuffix => "原名_converted",
            Self::FormatSuffix => "原名_格式",
            Self::CustomSuffix => "自定义后缀",
        }
    }
}

/// Hardware encoder preference for video transcoding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HwAccel {
    /// Use GPU when hardware switch is enabled (NVENC default).
    #[default]
    Auto,
    /// NVIDIA NVENC.
    Nvenc,
    /// Intel Quick Sync Video.
    Qsv,
    /// AMD AMF.
    Amf,
    /// Force CPU software encoders.
    CpuOnly,
}

impl HwAccel {
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::Nvenc,
        Self::Qsv,
        Self::Amf,
        Self::CpuOnly,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动",
            Self::Nvenc => "NVENC",
            Self::Qsv => "QSV",
            Self::Amf => "AMF",
            Self::CpuOnly => "仅 CPU",
        }
    }
}

/// OS process priority for spawned ffmpeg workers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProcessPriority {
    /// Keep desktop responsive during heavy encodes.
    BelowNormal,
    /// Standard OS scheduling.
    #[default]
    Normal,
    /// Prioritize encoding throughput.
    AboveNormal,
}

impl ProcessPriority {
    pub const ALL: [Self; 3] = [Self::BelowNormal, Self::Normal, Self::AboveNormal];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::BelowNormal => "低（后台）",
            Self::Normal => "正常",
            Self::AboveNormal => "高",
        }
    }

    #[cfg(windows)]
    #[must_use]
    pub fn win32_flag(self) -> u32 {
        match self {
            Self::BelowNormal => 0x0000_4000, // BELOW_NORMAL_PRIORITY_CLASS
            Self::Normal => 0x0000_0020,      // NORMAL_PRIORITY_CLASS
            Self::AboveNormal => 0x0000_8000, // ABOVE_NORMAL_PRIORITY_CLASS
        }
    }
}

/// Material Design 3 motion profile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MotionProfile {
    /// M3 Expressive: lively spatial springs with subtle overshoot.
    #[default]
    Expressive,
    /// M3 Standard: restrained critically-damped motion.
    Standard,
    /// Reduced motion accessibility mode.
    Reduced,
}

impl MotionProfile {
    pub const ALL: [Self; 3] = [Self::Expressive, Self::Standard, Self::Reduced];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Expressive => "Expressive 灵动",
            Self::Standard => "Standard 克制",
            Self::Reduced => "减少动效",
        }
    }
}

/// App settings, stored as JSON under the user's config directory.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// ffmpeg executable.
    pub ffmpeg: String,
    /// ffprobe executable.
    pub ffprobe: String,
    /// Parallel encoders (1..=8).
    pub concurrency: usize,
    /// Seed colour packed as `0xRRGGBB`.
    pub seed: u32,
    /// UI language (5 UN official languages).
    pub lang: Lang,
    /// Dark scheme.
    pub dark: bool,
    /// Legacy flag kept for config backwards compatibility.
    pub expressive: bool,
    /// M3 motion profile.
    pub motion: MotionProfile,
    /// Output directory; empty means "next to the source".
    pub output_dir: String,
    /// Open Explorer when a job finishes.
    pub open_when_done: bool,
    /// Legacy overwrite flag (synced with `conflict_policy`).
    pub overwrite: bool,
    /// What to do when destination file exists.
    pub conflict_policy: ConflictPolicy,
    /// Output naming pattern.
    pub filename_template: FilenameTemplate,
    /// Custom suffix used when `filename_template == CustomSuffix`.
    pub custom_suffix: String,
    /// Preferred hardware encoder backend.
    pub hw_accel: HwAccel,
    /// Worker process priority.
    pub priority: ProcessPriority,
    /// Keep container/EXIF metadata during transcoding.
    pub preserve_metadata: bool,
    /// Delete source file after successful conversion.
    pub delete_source_after: bool,
    /// Automatically navigate to Queue when starting conversion.
    pub auto_switch_queue: bool,
    /// Automatically remove completed jobs from queue list.
    pub auto_clear_done: bool,
    /// Play the M3 container-transform splash animation on launch.
    pub show_splash: bool,
    /// Extra whitespace-separated ffmpeg arguments appended before output.
    pub extra_args: String,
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
            lang: Lang::Zh,
            dark: true,
            expressive: true,
            motion: MotionProfile::Expressive,
            output_dir: String::new(),
            open_when_done: false,
            overwrite: false,
            conflict_policy: ConflictPolicy::Rename,
            filename_template: FilenameTemplate::Original,
            custom_suffix: "_out".to_owned(),
            hw_accel: HwAccel::Auto,
            priority: ProcessPriority::Normal,
            preserve_metadata: true,
            delete_source_after: false,
            auto_switch_queue: true,
            auto_clear_done: false,
            show_splash: true,
            extra_args: String::new(),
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
        if self.overwrite && self.conflict_policy == ConflictPolicy::Rename {
            self.conflict_policy = ConflictPolicy::Overwrite;
        }
        if !self.expressive && self.motion == MotionProfile::Expressive {
            self.motion = MotionProfile::Standard;
        }
        if self.ffprobe.is_empty() && !self.ffmpeg.is_empty() {
            let candidate = Path::new(&self.ffmpeg).with_file_name("ffprobe.exe");
            if candidate.exists() {
                self.ffprobe = candidate.display().to_string();
            }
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

    /// ffprobe exists and is executable.
    #[must_use]
    pub fn ffprobe_ready(&self) -> bool {
        !self.ffprobe.is_empty() && Path::new(&self.ffprobe).exists()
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

    /// Applies the configured naming template to a source file stem.
    #[must_use]
    pub fn format_stem(&self, stem: &str, extension: &str) -> String {
        match self.filename_template {
            FilenameTemplate::Original => stem.to_owned(),
            FilenameTemplate::ConvertedSuffix => format!("{stem}_converted"),
            FilenameTemplate::FormatSuffix => format!("{stem}_{extension}"),
            FilenameTemplate::CustomSuffix => {
                let suffix = self.custom_suffix.trim();
                if suffix.is_empty() {
                    stem.to_owned()
                } else {
                    format!("{stem}{suffix}")
                }
            }
        }
    }

    /// Splits user extra args by whitespace.
    #[must_use]
    pub fn parsed_extra_args(&self) -> Vec<String> {
        self.extra_args
            .split_whitespace()
            .map(str::to_owned)
            .collect()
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
