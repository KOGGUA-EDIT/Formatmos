//! Output presets and their ffmpeg argument lists.
//!
//! Every preset is a closed enum so the UI can render it cleanly and
//! the engine can build arguments without stringly-typed mistakes. Arguments
//! are returned as plain `String`s; the first one is never the program name.

use std::path::Path;

use crate::core::HwAccel;

// ---------------------------------------------------------------- video ----

/// The file wrapper written by the muxer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Container {
    /// MP4 — the compatibility default.
    #[default]
    Mp4,
    /// Matroska — keeps multiple tracks and subtitles.
    Mkv,
    /// WebM — web delivery, VP9 / AV1 only.
    WebM,
    /// QuickTime — editing intermediates such as ProRes.
    Mov,
    /// Animated GIF.
    Gif,
}

impl Container {
    /// Dropdown order.
    pub const ALL: [Self; 5] = [Self::Mp4, Self::Mkv, Self::WebM, Self::Mov, Self::Gif];

    /// Dropdown label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::WebM => "WebM",
            Self::Mov => "MOV",
            Self::Gif => "GIF 动图",
        }
    }

    /// Output extension.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::WebM => "webm",
            Self::Mov => "mov",
            Self::Gif => "gif",
        }
    }

    fn fallback_codec(self) -> VideoCodec {
        match self {
            Self::Mp4 => VideoCodec::H264,
            Self::Mkv => VideoCodec::H265,
            Self::WebM => VideoCodec::Vp9,
            Self::Mov => VideoCodec::ProRes,
            Self::Gif => VideoCodec::H264,
        }
    }
}

/// The video codec inside the container.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum VideoCodec {
    /// H.264 / AVC.
    #[default]
    H264,
    /// H.265 / HEVC.
    H265,
    /// VP9.
    Vp9,
    /// AV1.
    Av1,
    /// Apple ProRes 422 HQ.
    ProRes,
    /// Lossless stream copy (remux only).
    Copy,
}

impl VideoCodec {
    /// Dropdown order.
    pub const ALL: [Self; 6] = [
        Self::H264,
        Self::H265,
        Self::Vp9,
        Self::Av1,
        Self::ProRes,
        Self::Copy,
    ];

    /// Dropdown label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::H264 => "H.264",
            Self::H265 => "H.265",
            Self::Vp9 => "VP9",
            Self::Av1 => "AV1",
            Self::ProRes => "ProRes",
            Self::Copy => "流复制（无损换封装）",
        }
    }

    /// Whether this codec can live in `container`.
    #[must_use]
    pub fn fits(self, container: Container) -> bool {
        if matches!(container, Container::Gif) {
            return true;
        }
        match self {
            Self::H264 | Self::H265 => {
                matches!(container, Container::Mp4 | Container::Mkv | Container::Mov)
            }
            Self::Vp9 => matches!(container, Container::WebM | Container::Mkv),
            Self::Av1 => {
                matches!(container, Container::Mp4 | Container::Mkv | Container::WebM)
            }
            Self::ProRes => matches!(container, Container::Mov | Container::Mkv),
            Self::Copy => matches!(container, Container::Mp4 | Container::Mkv | Container::Mov),
        }
    }

    /// Container picked when the user chooses this codec first.
    #[must_use]
    pub fn preferred_container(self) -> Container {
        match self {
            Self::H264 | Self::H265 | Self::Copy => Container::Mp4,
            Self::Vp9 | Self::Av1 => Container::WebM,
            Self::ProRes => Container::Mov,
        }
    }

    /// Whether the CRF slider matters.
    #[must_use]
    pub fn uses_quality(self) -> bool {
        !matches!(self, Self::ProRes | Self::Copy)
    }

    /// Whether speed preset applies.
    #[must_use]
    pub fn uses_preset(self) -> bool {
        matches!(self, Self::H264 | Self::H265)
    }

    /// Whether GPU hardware encoding can be used.
    #[must_use]
    pub fn supports_hardware(self) -> bool {
        matches!(self, Self::H264 | Self::H265)
    }
}

/// Encoding speed vs compression efficiency preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EncodePreset {
    Ultrafast,
    Fast,
    #[default]
    Medium,
    Slow,
}

impl EncodePreset {
    pub const ALL: [Self; 4] = [Self::Ultrafast, Self::Fast, Self::Medium, Self::Slow];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Ultrafast => "极快",
            Self::Fast => "快速",
            Self::Medium => "均衡",
            Self::Slow => "精细",
        }
    }

    #[must_use]
    fn x26x_name(self) -> &'static str {
        match self {
            Self::Ultrafast => "veryfast",
            Self::Fast => "fast",
            Self::Medium => "medium",
            Self::Slow => "slow",
        }
    }

    #[must_use]
    fn nvenc_name(self) -> &'static str {
        match self {
            Self::Ultrafast => "p2",
            Self::Fast => "p4",
            Self::Medium => "p5",
            Self::Slow => "p6",
        }
    }
}

/// Container + codec, always kept in a valid combination.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VideoFormat {
    /// Wrapper format.
    pub container: Container,
    /// Codec inside.
    pub codec: VideoCodec,
}

impl VideoFormat {
    /// A combination guaranteed to be legal.
    #[must_use]
    pub fn new(container: Container, codec: VideoCodec) -> Self {
        let mut format = Self::default();
        format.set_container(container);
        format.set_codec(codec);
        format
    }

    /// Changes the container, repairing the codec if it no longer fits.
    pub fn set_container(&mut self, container: Container) {
        self.container = container;
        if !self.codec.fits(container) {
            self.codec = container.fallback_codec();
        }
    }

    /// Changes the codec, repairing the container if it cannot hold it.
    pub fn set_codec(&mut self, codec: VideoCodec) {
        self.codec = codec;
        if matches!(self.container, Container::Gif) {
            self.container = codec.preferred_container();
        } else if !codec.fits(self.container) {
            self.container = codec.preferred_container();
        }
    }

    /// "MP4 · H.264" or "GIF 动图".
    #[must_use]
    pub fn label(self) -> String {
        if matches!(self.container, Container::Gif) {
            "GIF 动图".to_owned()
        } else {
            format!("{} · {}", self.container.label(), self.codec.label())
        }
    }

    /// Output extension, driven by the container.
    #[must_use]
    pub fn extension(self) -> &'static str {
        self.container.extension()
    }

    /// Whether quality is user-controlled.
    #[must_use]
    pub fn uses_quality(self) -> bool {
        !matches!(self.container, Container::Gif) && self.codec.uses_quality()
    }

    /// Whether speed preset is user-controlled.
    #[must_use]
    pub fn uses_preset(self) -> bool {
        !matches!(self.container, Container::Gif) && self.codec.uses_preset()
    }

    /// Whether GPU encoding can be used.
    #[must_use]
    pub fn supports_hardware(self) -> bool {
        !matches!(self.container, Container::Gif) && self.codec.supports_hardware()
    }
}

/// Output height, or the source height.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Resolution {
    /// Keep the source size.
    #[default]
    Source,
    /// 2160 p.
    Uhd,
    /// 1440 p.
    Qhd,
    /// 1080 p.
    FullHd,
    /// 720 p.
    Hd,
    /// 480 p.
    Sd,
}

impl Resolution {
    /// Chip order.
    pub const ALL: [Self; 6] = [
        Self::Source,
        Self::Uhd,
        Self::Qhd,
        Self::FullHd,
        Self::Hd,
        Self::Sd,
    ];

    /// Chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "原始",
            Self::Uhd => "2160p",
            Self::Qhd => "1440p",
            Self::FullHd => "1080p",
            Self::Hd => "720p",
            Self::Sd => "480p",
        }
    }

    /// Target height in pixels.
    #[must_use]
    pub fn height(self) -> Option<u32> {
        match self {
            Self::Source => None,
            Self::Uhd => Some(2160),
            Self::Qhd => Some(1440),
            Self::FullHd => Some(1080),
            Self::Hd => Some(720),
            Self::Sd => Some(480),
        }
    }
}

/// Output frame rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FrameRate {
    /// Keep the source rate.
    #[default]
    Source,
    /// 60 fps.
    Fps60,
    /// 30 fps.
    Fps30,
    /// 24 fps.
    Fps24,
    /// 15 fps (great for GIFs).
    Fps15,
}

impl FrameRate {
    /// Chip order.
    pub const ALL: [Self; 5] = [
        Self::Source,
        Self::Fps60,
        Self::Fps30,
        Self::Fps24,
        Self::Fps15,
    ];

    /// Chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "原始",
            Self::Fps60 => "60",
            Self::Fps30 => "30",
            Self::Fps24 => "24",
            Self::Fps15 => "15",
        }
    }

    /// Target rate.
    #[must_use]
    pub fn value(self) -> Option<u32> {
        match self {
            Self::Source => None,
            Self::Fps60 => Some(60),
            Self::Fps30 => Some(30),
            Self::Fps24 => Some(24),
            Self::Fps15 => Some(15),
        }
    }
}

/// What happens to the audio track in a video conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AudioTrack {
    /// Stream copy.
    #[default]
    Copy,
    /// Re-encode to AAC 256 kbps.
    Aac256,
    /// Re-encode to AAC 192 kbps.
    Aac192,
    /// Re-encode to AAC 128 kbps.
    Aac128,
    /// Drop audio.
    Mute,
}

impl AudioTrack {
    /// Chip order.
    pub const ALL: [Self; 5] = [
        Self::Copy,
        Self::Aac256,
        Self::Aac192,
        Self::Aac128,
        Self::Mute,
    ];

    /// Chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Copy => "原样",
            Self::Aac256 => "AAC 256",
            Self::Aac192 => "AAC 192",
            Self::Aac128 => "AAC 128",
            Self::Mute => "静音",
        }
    }
}

/// Video page settings.
#[derive(Clone, Debug)]
pub struct VideoSettings {
    /// Container + codec.
    pub format: VideoFormat,
    /// CRF / CQ value (lower is better).
    pub quality: u8,
    /// Speed / efficiency preset.
    pub preset: EncodePreset,
    /// Output size.
    pub resolution: Resolution,
    /// Output frame rate.
    pub fps: FrameRate,
    /// Audio handling.
    pub audio: AudioTrack,
    /// Use GPU hardware encoding when allowed.
    pub hardware: bool,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            format: VideoFormat::default(),
            quality: 23,
            preset: EncodePreset::Medium,
            resolution: Resolution::Source,
            fps: FrameRate::Source,
            audio: AudioTrack::Copy,
            hardware: false,
        }
    }
}

impl VideoSettings {
    /// The ffmpeg argument list for one conversion (using default global options).
    #[must_use]
    pub fn args(&self, input: &Path, output: &Path) -> Vec<String> {
        self.args_with_options(input, output, HwAccel::Auto, true, &[])
    }

    /// Builds ffmpeg arguments with global engine preferences applied.
    #[must_use]
    pub fn args_with_options(
        &self,
        input: &Path,
        output: &Path,
        hw_accel: HwAccel,
        preserve_metadata: bool,
        extra_args: &[String],
    ) -> Vec<String> {
        let mut args = base_args(input);

        // Animated GIF pipeline uses high-quality palettegen/paletteuse.
        if matches!(self.format.container, Container::Gif) {
            let fps = self.fps.value().unwrap_or(15);
            let scale = match self.resolution.height() {
                Some(h) => format!("scale=-2:{h}:flags=lanczos,"),
                None => String::new(),
            };
            let vf = format!(
                "fps={fps},{scale}split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer"
            );
            args.extend(["-vf".into(), vf, "-loop".into(), "0".into()]);
            args.extend(extra_args.iter().cloned());
            args.push(output.display().to_string());
            return args;
        }

        let quality = self.quality.to_string();
        let use_hw = self.hardware && !matches!(hw_accel, HwAccel::CpuOnly);

        match self.format.codec {
            VideoCodec::Copy => {
                args.extend(["-c:v", "copy"].map(str::to_owned));
            }
            VideoCodec::H264 => {
                if use_hw {
                    match hw_accel {
                        HwAccel::Qsv => args.extend(
                            ["-c:v", "h264_qsv", "-global_quality", &quality, "-pix_fmt", "nv12"]
                                .map(str::to_owned),
                        ),
                        HwAccel::Amf => args.extend(
                            ["-c:v", "h264_amf", "-qp_i", &quality, "-qp_p", &quality]
                                .map(str::to_owned),
                        ),
                        _ => args.extend(
                            [
                                "-c:v",
                                "h264_nvenc",
                                "-preset",
                                self.preset.nvenc_name(),
                                "-cq",
                                &quality,
                                "-pix_fmt",
                                "yuv420p",
                            ]
                            .map(str::to_owned),
                        ),
                    }
                } else {
                    args.extend(
                        [
                            "-c:v",
                            "libx264",
                            "-preset",
                            self.preset.x26x_name(),
                            "-crf",
                            &quality,
                            "-pix_fmt",
                            "yuv420p",
                        ]
                        .map(str::to_owned),
                    );
                }
            }
            VideoCodec::H265 => {
                if use_hw {
                    match hw_accel {
                        HwAccel::Qsv => args.extend(
                            ["-c:v", "hevc_qsv", "-global_quality", &quality, "-pix_fmt", "nv12"]
                                .map(str::to_owned),
                        ),
                        HwAccel::Amf => args.extend(
                            ["-c:v", "hevc_amf", "-qp_i", &quality, "-qp_p", &quality]
                                .map(str::to_owned),
                        ),
                        _ => args.extend(
                            [
                                "-c:v",
                                "hevc_nvenc",
                                "-preset",
                                self.preset.nvenc_name(),
                                "-cq",
                                &quality,
                                "-pix_fmt",
                                "yuv420p",
                            ]
                            .map(str::to_owned),
                        ),
                    }
                } else {
                    args.extend(
                        [
                            "-c:v",
                            "libx265",
                            "-preset",
                            self.preset.x26x_name(),
                            "-crf",
                            &quality,
                            "-pix_fmt",
                            "yuv420p",
                        ]
                        .map(str::to_owned),
                    );
                }
                if matches!(self.format.container, Container::Mp4 | Container::Mov) {
                    args.extend(["-tag:v", "hvc1"].map(str::to_owned));
                }
            }
            VideoCodec::Vp9 => {
                args.extend(
                    ["-c:v", "libvpx-vp9", "-crf", &quality, "-b:v", "0", "-row-mt", "1", "-cpu-used", "4"]
                        .map(str::to_owned),
                );
            }
            VideoCodec::Av1 => {
                args.extend(
                    ["-c:v", "libaom-av1", "-crf", &quality, "-b:v", "0", "-row-mt", "1", "-cpu-used", "6"]
                        .map(str::to_owned),
                );
            }
            VideoCodec::ProRes => {
                args.extend(
                    ["-c:v", "prores_ks", "-profile:v", "3", "-pix_fmt", "yuv422p10le"]
                        .map(str::to_owned),
                );
            }
        }

        if matches!(self.format.container, Container::Mp4) {
            args.extend(["-movflags", "+faststart"].map(str::to_owned));
        }

        if !matches!(self.format.codec, VideoCodec::Copy) {
            let mut filters: Vec<String> = Vec::new();
            if let Some(height) = self.resolution.height() {
                filters.push(format!("scale=-2:{height}"));
            }
            if !filters.is_empty() {
                args.push("-vf".into());
                args.push(filters.join(","));
            }
            if let Some(fps) = self.fps.value() {
                args.push("-r".into());
                args.push(fps.to_string());
            }
        }

        match self.audio {
            AudioTrack::Mute => args.push("-an".into()),
            AudioTrack::Copy => match self.format.container {
                Container::WebM => args.extend(["-c:a", "libopus", "-b:a", "128k"].map(str::to_owned)),
                Container::Mov => args.extend(["-c:a", "pcm_s16le"].map(str::to_owned)),
                _ => args.extend(["-c:a", "copy"].map(str::to_owned)),
            },
            AudioTrack::Aac256 | AudioTrack::Aac192 | AudioTrack::Aac128 => {
                if matches!(self.format.container, Container::WebM) {
                    args.extend(["-c:a", "libopus", "-b:a", "128k"].map(str::to_owned));
                } else {
                    let bitrate = match self.audio {
                        AudioTrack::Aac256 => "256k",
                        AudioTrack::Aac192 => "192k",
                        _ => "128k",
                    };
                    args.extend(["-c:a", "aac", "-b:a", bitrate].map(str::to_owned));
                }
            }
        }

        if !preserve_metadata {
            args.extend(["-map_metadata", "-1"].map(str::to_owned));
        }
        args.extend(extra_args.iter().cloned());
        args.push(output.display().to_string());
        args
    }
}

// ---------------------------------------------------------------- audio ----

/// Audio output formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AudioFormat {
    /// MP3.
    #[default]
    Mp3,
    /// AAC in an M4A container.
    M4a,
    /// FLAC, lossless.
    Flac,
    /// Uncompressed WAV.
    Wav,
    /// Opus.
    Opus,
    /// Ogg Vorbis.
    Ogg,
}

impl AudioFormat {
    /// Chip order.
    pub const ALL: [Self; 6] = [
        Self::Mp3,
        Self::M4a,
        Self::Flac,
        Self::Wav,
        Self::Opus,
        Self::Ogg,
    ];

    /// Chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Mp3 => "MP3",
            Self::M4a => "M4A · AAC",
            Self::Flac => "FLAC",
            Self::Wav => "WAV",
            Self::Opus => "Opus",
            Self::Ogg => "OGG",
        }
    }

    /// Output extension.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::M4a => "m4a",
            Self::Flac => "flac",
            Self::Wav => "wav",
            Self::Opus => "opus",
            Self::Ogg => "ogg",
        }
    }

    /// Bit rates offered for this format; empty for lossless.
    #[must_use]
    pub fn bitrates(self) -> &'static [u32] {
        match self {
            Self::Mp3 => &[320, 256, 192, 128, 96],
            Self::M4a => &[256, 192, 128],
            Self::Opus => &[160, 128, 96],
            Self::Flac | Self::Wav | Self::Ogg => &[],
        }
    }
}

/// Audio sample rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SampleRate {
    #[default]
    Source,
    Hz48000,
    Hz44100,
    Hz32000,
}

impl SampleRate {
    pub const ALL: [Self; 4] = [Self::Source, Self::Hz48000, Self::Hz44100, Self::Hz32000];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "原始",
            Self::Hz48000 => "48 kHz",
            Self::Hz44100 => "44.1 kHz",
            Self::Hz32000 => "32 kHz",
        }
    }

    #[must_use]
    pub fn value(self) -> Option<u32> {
        match self {
            Self::Source => None,
            Self::Hz48000 => Some(48_000),
            Self::Hz44100 => Some(44_100),
            Self::Hz32000 => Some(32_000),
        }
    }
}

/// Audio channel layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AudioChannels {
    #[default]
    Source,
    Stereo,
    Mono,
}

impl AudioChannels {
    pub const ALL: [Self; 3] = [Self::Source, Self::Stereo, Self::Mono];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "原始",
            Self::Stereo => "立体声",
            Self::Mono => "单声道",
        }
    }
}

/// Audio page settings.
#[derive(Clone, Debug)]
pub struct AudioSettings {
    /// Target format.
    pub format: AudioFormat,
    /// Target bit rate (lossy formats only).
    pub bitrate: u32,
    /// Sample rate.
    pub sample_rate: SampleRate,
    /// Channel layout.
    pub channels: AudioChannels,
    /// Apply EBU R128 loudness normalization.
    pub normalize: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            format: AudioFormat::Mp3,
            bitrate: 192,
            sample_rate: SampleRate::Source,
            channels: AudioChannels::Stereo,
            normalize: false,
        }
    }
}

impl AudioSettings {
    /// The ffmpeg argument list for one conversion.
    #[must_use]
    pub fn args(&self, input: &Path, output: &Path) -> Vec<String> {
        self.args_with_options(input, output, true, &[])
    }

    /// Builds ffmpeg arguments with global engine preferences applied.
    #[must_use]
    pub fn args_with_options(
        &self,
        input: &Path,
        output: &Path,
        preserve_metadata: bool,
        extra_args: &[String],
    ) -> Vec<String> {
        let mut args = base_args(input);
        args.push("-vn".into());
        match self.format {
            AudioFormat::Mp3 => {
                args.extend(["-c:a", "libmp3lame", "-b:a", &format!("{}k", self.bitrate)].map(str::to_owned));
            }
            AudioFormat::M4a => {
                args.extend(["-c:a", "aac", "-b:a", &format!("{}k", self.bitrate)].map(str::to_owned));
                args.push("-movflags".into());
                args.push("+faststart".into());
            }
            AudioFormat::Flac => {
                args.extend(["-c:a", "flac", "-compression_level", "8"].map(str::to_owned));
            }
            AudioFormat::Wav => {
                args.extend(["-c:a", "pcm_s16le"].map(str::to_owned));
            }
            AudioFormat::Opus => {
                args.extend(["-c:a", "libopus", "-b:a", &format!("{}k", self.bitrate)].map(str::to_owned));
            }
            AudioFormat::Ogg => {
                args.extend(["-c:a", "libvorbis", "-q:a", "5"].map(str::to_owned));
            }
        }
        if let Some(rate) = self.sample_rate.value() {
            args.extend(["-ar".into(), rate.to_string()]);
        }
        match self.channels {
            AudioChannels::Source => {}
            AudioChannels::Stereo => args.extend(["-ac", "2"].map(str::to_owned)),
            AudioChannels::Mono => args.extend(["-ac", "1"].map(str::to_owned)),
        }
        if self.normalize {
            args.extend(["-af", "loudnorm"].map(str::to_owned));
        }
        if !preserve_metadata {
            args.extend(["-map_metadata", "-1"].map(str::to_owned));
        }
        args.extend(extra_args.iter().cloned());
        args.push(output.display().to_string());
        args
    }
}

// ---------------------------------------------------------------- image ----

/// Still-image output formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ImageFormat {
    /// JPEG.
    #[default]
    Jpg,
    /// PNG.
    Png,
    /// WebP.
    Webp,
    /// AVIF.
    Avif,
    /// BMP.
    Bmp,
    /// TIFF.
    Tiff,
    /// Windows Icon.
    Ico,
}

impl ImageFormat {
    /// Chip order.
    pub const ALL: [Self; 7] = [
        Self::Jpg,
        Self::Png,
        Self::Webp,
        Self::Avif,
        Self::Bmp,
        Self::Tiff,
        Self::Ico,
    ];

    /// Chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Jpg => "JPG",
            Self::Png => "PNG",
            Self::Webp => "WebP",
            Self::Avif => "AVIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Ico => "ICO",
        }
    }

    /// Output extension.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
            Self::Bmp => "bmp",
            Self::Tiff => "tiff",
            Self::Ico => "ico",
        }
    }

    /// Whether the quality slider matters.
    #[must_use]
    pub fn uses_quality(self) -> bool {
        matches!(self, Self::Jpg | Self::Webp | Self::Avif)
    }
}

/// Output size for images.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ImageSize {
    /// Keep the source size.
    #[default]
    Source,
    /// Long edge 4096 px.
    Long4096,
    /// Long edge 2048 px.
    Long2048,
    /// Long edge 1080 px.
    Long1080,
    /// Half size.
    Half,
    /// Exact width × height typed by the user.
    Custom,
}

impl ImageSize {
    /// Chip order.
    pub const ALL: [Self; 6] = [
        Self::Source,
        Self::Long4096,
        Self::Long2048,
        Self::Long1080,
        Self::Half,
        Self::Custom,
    ];

    /// Chip label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Source => "原始",
            Self::Long4096 => "长边 4096",
            Self::Long2048 => "长边 2048",
            Self::Long1080 => "长边 1080",
            Self::Half => "50%",
            Self::Custom => "自定义",
        }
    }

    /// ffmpeg `scale` expression, if any.
    #[must_use]
    pub fn scale_expression(self, width: u32, height: u32) -> Option<String> {
        let even = |value: u32| (value.clamp(16, 8192) / 2) * 2;
        match self {
            Self::Source => None,
            Self::Long4096 => {
                Some("scale='if(gt(iw,ih),-2,4096)':'if(gt(iw,ih),4096,-2)'".to_owned())
            }
            Self::Long2048 => {
                Some("scale='if(gt(iw,ih),-2,2048)':'if(gt(iw,ih),2048,-2)'".to_owned())
            }
            Self::Long1080 => {
                Some("scale='if(gt(iw,ih),-2,1080)':'if(gt(iw,ih),1080,-2)'".to_owned())
            }
            Self::Half => Some("scale=iw*0.5:-2".to_owned()),
            Self::Custom => Some(format!("scale={}:{}", even(width), even(height))),
        }
    }
}

/// Image rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ImageRotation {
    #[default]
    None,
    Cw90,
    Deg180,
    Ccw90,
}

impl ImageRotation {
    pub const ALL: [Self; 4] = [Self::None, Self::Cw90, Self::Deg180, Self::Ccw90];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "不旋转",
            Self::Cw90 => "顺时针 90°",
            Self::Deg180 => "180°",
            Self::Ccw90 => "逆时针 90°",
        }
    }

    #[must_use]
    fn filter(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Cw90 => Some("transpose=1"),
            Self::Deg180 => Some("transpose=1,transpose=1"),
            Self::Ccw90 => Some("transpose=2"),
        }
    }
}

/// Image page settings.
#[derive(Clone, Debug)]
pub struct ImageSettings {
    /// Target format.
    pub format: ImageFormat,
    /// Quality 1–100 (higher is better).
    pub quality: u8,
    /// Output size.
    pub size: ImageSize,
    /// Custom width, used when [`ImageSize::Custom`] is selected.
    pub custom_width: u32,
    /// Custom height, used when [`ImageSize::Custom`] is selected.
    pub custom_height: u32,
    /// Rotation filter.
    pub rotation: ImageRotation,
    /// Strip EXIF and metadata tags.
    pub strip_metadata: bool,
}

impl Default for ImageSettings {
    fn default() -> Self {
        Self {
            format: ImageFormat::Jpg,
            quality: 90,
            size: ImageSize::Source,
            custom_width: 1920,
            custom_height: 1080,
            rotation: ImageRotation::None,
            strip_metadata: false,
        }
    }
}

impl ImageSettings {
    /// The ffmpeg argument list for one conversion.
    #[must_use]
    pub fn args(&self, input: &Path, output: &Path) -> Vec<String> {
        self.args_with_options(input, output, true, &[])
    }

    /// Builds ffmpeg arguments with global engine preferences applied.
    #[must_use]
    pub fn args_with_options(
        &self,
        input: &Path,
        output: &Path,
        preserve_metadata: bool,
        extra_args: &[String],
    ) -> Vec<String> {
        let mut args = base_args(input);
        let quality = self.quality.clamp(1, 100);
        let mut filters: Vec<String> = Vec::new();

        match self.format {
            ImageFormat::Jpg => {
                let qscale = (31.0 - (f32::from(quality) / 100.0) * 29.0).round().max(2.0);
                args.extend(
                    ["-c:v", "mjpeg", "-q:v", &format!("{qscale:.0}"), "-pix_fmt", "yuvj420p"]
                        .map(str::to_owned),
                );
            }
            ImageFormat::Png => {
                args.extend(["-c:v", "png", "-compression_level", "6"].map(str::to_owned));
            }
            ImageFormat::Webp => {
                args.extend(
                    ["-c:v", "libwebp", "-quality", &quality.to_string(), "-compression_level", "5"]
                        .map(str::to_owned),
                );
            }
            ImageFormat::Avif => {
                let crf = (63.0 - f32::from(quality) * 0.5).round().clamp(8.0, 55.0);
                args.extend(
                    ["-c:v", "libaom-av1", "-crf", &format!("{crf:.0}"), "-b:v", "0", "-cpu-used", "6"]
                        .map(str::to_owned),
                );
            }
            ImageFormat::Bmp => {
                args.extend(["-c:v", "bmp"].map(str::to_owned));
            }
            ImageFormat::Tiff => {
                args.extend(["-c:v", "tiff", "-compression_algo", "lzw"].map(str::to_owned));
            }
            ImageFormat::Ico => {
                // ICO requires <= 256x256
                filters.push("scale='min(256,iw)':'min(256,ih)':force_original_aspect_ratio=decrease".to_owned());
            }
        }
        if !matches!(self.format, ImageFormat::Ico)
            && let Some(filter) = self
                .size
                .scale_expression(self.custom_width, self.custom_height)
        {
            filters.push(filter);
        }
        if let Some(rot) = self.rotation.filter() {
            filters.push(rot.to_owned());
        }
        if !filters.is_empty() {
            args.push("-vf".into());
            args.push(filters.join(","));
        }
        if self.strip_metadata || !preserve_metadata {
            args.extend(["-map_metadata", "-1"].map(str::to_owned));
        }
        args.extend(["-frames:v", "1"].map(str::to_owned));
        args.extend(extra_args.iter().cloned());
        args.push(output.display().to_string());
        args
    }
}

/// Arguments shared by every preset: quiet, overwrite, progress on stdout.
fn base_args(input: &Path) -> Vec<String> {
    vec![
        "-hide_banner".into(),
        "-y".into(),
        "-progress".into(),
        "pipe:1".into(),
        "-nostats".into(),
        "-i".into(),
        input.display().to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn has(args: &[String], flag: &str, value: &str) -> bool {
        args.windows(2)
            .any(|pair| pair[0] == flag && pair[1] == value)
    }

    #[test]
    fn container_and_codec_repair_each_other() {
        let mut format = VideoFormat::default();
        format.set_container(Container::WebM);
        assert_eq!(format.codec, VideoCodec::Vp9);

        format.set_codec(VideoCodec::ProRes);
        assert_eq!(format.container, Container::Mov);

        format.set_container(Container::Mp4);
        assert_eq!(format.codec, VideoCodec::H264);
    }

    #[test]
    fn h265_mp4_gets_hvc1_tag_and_faststart() {
        let settings = VideoSettings {
            format: VideoFormat::new(Container::Mp4, VideoCodec::H265),
            ..VideoSettings::default()
        };
        let args = settings.args(
            &PathBuf::from("in.mp4"),
            &PathBuf::from("out.mp4"),
        );
        assert!(has(&args, "-c:v", "libx265"));
        assert!(has(&args, "-tag:v", "hvc1"));
        assert!(has(&args, "-movflags", "+faststart"));

        let mkv = VideoSettings {
            format: VideoFormat::new(Container::Mkv, VideoCodec::H265),
            ..VideoSettings::default()
        };
        let args = mkv.args(&PathBuf::from("in.mp4"), &PathBuf::from("out.mkv"));
        assert!(!has(&args, "-tag:v", "hvc1"));
        assert!(!has(&args, "-movflags", "+faststart"));
    }

    #[test]
    fn webm_audio_never_uses_aac() {
        let settings = VideoSettings {
            format: VideoFormat::new(Container::WebM, VideoCodec::Vp9),
            audio: AudioTrack::Aac192,
            ..VideoSettings::default()
        };
        let args = settings.args(
            &PathBuf::from("in.mp4"),
            &PathBuf::from("out.webm"),
        );
        assert!(has(&args, "-c:a", "libopus"));
        assert!(!has(&args, "-c:a", "aac"));
        assert!(has(&args, "-b:a", "128k"));
    }

    #[test]
    fn custom_size_is_even_and_clamped() {
        assert_eq!(
            ImageSize::Custom.scale_expression(1001, 599).as_deref(),
            Some("scale=1000:598")
        );
        assert_eq!(
            ImageSize::Custom.scale_expression(9000, 15).as_deref(),
            Some("scale=8192:16")
        );
        assert_eq!(ImageSize::Source.scale_expression(1, 1), None);
    }

    #[test]
    fn image_args_carry_custom_scale() {
        let settings = ImageSettings {
            format: ImageFormat::Webp,
            size: ImageSize::Custom,
            custom_width: 1280,
            custom_height: 720,
            ..ImageSettings::default()
        };
        let args = settings.args(&PathBuf::from("in.png"), &PathBuf::from("out.webp"));
        assert!(has(&args, "-vf", "scale=1280:720"));
        assert!(has(&args, "-c:v", "libwebp"));
        assert!(has(&args, "-frames:v", "1"));
    }
}
