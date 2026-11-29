//! Core (non-UI) services: file kinds, presets, probing, jobs and settings.

pub mod i18n;
pub mod job;
pub mod preset;
pub mod probe;
pub mod settings;

pub use i18n::{Lang, Tr};
pub use job::{Engine, EngineEvent, JobSpec};
pub use preset::{
    AudioChannels, AudioFormat, AudioSettings, AudioTrack, Container, EncodePreset, FrameRate,
    ImageFormat, ImageRotation, ImageSettings, ImageSize, Resolution, SampleRate, VideoCodec,
    VideoSettings,
};
pub use probe::{MediaMeta, ProbeService};
pub use settings::{
    ConflictPolicy, FilenameTemplate, HwAccel, MotionProfile, ProcessPriority, Settings,
};

use std::path::Path;
use std::process::Command;

/// Media category detected from input or chosen as output target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Kind {
    /// Moving pictures and sound.
    #[default]
    Video,
    /// Sound only.
    Audio,
    /// A single still image.
    Image,
}

impl Kind {
    /// All kinds, in canonical order.
    pub const ALL: [Self; 3] = [Self::Video, Self::Audio, Self::Image];

    /// Classifies a path by extension.
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.to_ascii_lowercase())?;
        Some(match ext.as_str() {
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "mpg" | "mpeg" | "ts" | "m2ts"
            | "flv" | "wmv" | "ogv" | "rmvb" | "mts" | "3gp" | "mxf" | "vob" | "asf" | "f4v"
            | "gif" => Self::Video,
            "mp3" | "wav" | "flac" | "aac" | "m4a" | "ogg" | "opus" | "wma" | "aiff" | "aif"
            | "ape" | "amr" | "mka" => Self::Audio,
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "tif" | "tiff" | "avif" | "heic" | "jfif"
            | "ico" => Self::Image,
            _ => return None,
        })
    }

    /// Chinese label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Video => "视频",
            Self::Audio => "音频",
            Self::Image => "图片",
        }
    }

    /// Description used in output settings header.
    #[must_use]
    pub fn settings_title(self) -> &'static str {
        match self {
            Self::Video => "视频输出设置",
            Self::Audio => "音频输出设置",
            Self::Image => "图片输出设置",
        }
    }
}

/// Builds a `Command` that never flashes a console window.
#[must_use]
pub fn hidden_command(program: &Path) -> Command {
    hidden_command_with_priority(program, ProcessPriority::Normal)
}

/// Builds a hidden `Command` with the requested Windows process priority.
#[must_use]
pub fn hidden_command_with_priority(program: &Path, priority: ProcessPriority) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW | priority.win32_flag());
    }
    #[cfg(not(windows))]
    let _ = priority;
    command
}
