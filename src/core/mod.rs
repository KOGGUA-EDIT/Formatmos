//! Core (non-UI) services: file kinds, presets, probing, jobs and settings.

pub mod job;
pub mod preset;
pub mod probe;
pub mod settings;

pub use job::{Engine, EngineEvent, JobSpec};
pub use preset::{
    AudioFormat, AudioSettings, AudioTrack, Container, FrameRate, ImageFormat, ImageSettings,
    ImageSize, Resolution, VideoCodec, VideoSettings,
};
pub use probe::{MediaMeta, ProbeService};
pub use settings::Settings;

use std::path::Path;
use std::process::Command;

/// Which converter page a file belongs to.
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
    /// All kinds, in navigation order.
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
            | "flv" | "wmv" | "ogv" | "rmvb" | "mts" | "3gp" | "mxf" | "vob" | "asf" | "f4v" => {
                Self::Video
            }
            "mp3" | "wav" | "flac" | "aac" | "m4a" | "ogg" | "opus" | "wma" | "aiff" | "aif"
            | "ape" | "amr" | "mka" => Self::Audio,
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "tif" | "tiff" | "avif" | "heic" | "jfif"
            | "ico" => Self::Image,
            _ => return None,
        })
    }

    /// Chinese label for the rail and page titles.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Video => "视频",
            Self::Audio => "音频",
            Self::Image => "图片",
        }
    }

    /// Longest name used in empty states.
    #[must_use]
    pub fn empty_hint(self) -> &'static str {
        match self {
            Self::Video => "拖入视频文件开始，支持 MP4 / MKV / MOV / WebM 等 20 多种格式",
            Self::Audio => "拖入音频文件，或把视频拖进音频页直接提取音轨",
            Self::Image => "拖入图片批量转换与压缩，支持 JPG / PNG / WebP / AVIF",
        }
    }
}

/// Builds a `Command` that never flashes a console window.
#[must_use]
pub fn hidden_command(program: &Path) -> Command {
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}
