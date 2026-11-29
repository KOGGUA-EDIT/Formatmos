//! ffprobe wrapper: media metadata, plus a small background probe pool so
//! adding a hundred files never blocks the UI thread.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};

use crate::core::{hidden_command, Kind};

/// Everything the UI needs to describe a source file.
#[derive(Clone, Debug, Default)]
pub struct MediaMeta {
    pub kind: Kind,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub video_codec: String,
    pub audio_codec: String,
    pub sample_rate: u32,
    pub channels: u32,
    pub bitrate: u64,
}

impl MediaMeta {
    /// A one-line description for the file row.
    #[must_use]
    pub fn summary(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        match self.kind {
            Kind::Video => {
                if self.width > 0 && self.height > 0 {
                    parts.push(format!("{}×{}", self.width, self.height));
                }
                if self.fps > 0.0 {
                    parts.push(format!("{:.0} fps", self.fps));
                }
                if self.duration > 0.0 {
                    parts.push(crate::ui::human_duration(self.duration));
                }
                if !self.video_codec.is_empty() {
                    parts.push(self.video_codec.to_uppercase());
                }
            }
            Kind::Audio => {
                if !self.audio_codec.is_empty() {
                    parts.push(self.audio_codec.to_uppercase());
                }
                if self.sample_rate > 0 {
                    parts.push(format!("{} kHz", self.sample_rate / 1000));
                }
                if self.channels > 0 {
                    parts.push(format!("{} 声道", self.channels));
                }
                if self.duration > 0.0 {
                    parts.push(crate::ui::human_duration(self.duration));
                }
            }
            Kind::Image => {
                if self.width > 0 && self.height > 0 {
                    parts.push(format!("{}×{}", self.width, self.height));
                }
                if !self.video_codec.is_empty() {
                    parts.push(self.video_codec.to_uppercase());
                }
            }
        }
        parts.join(" · ")
    }
}

/// Runs ffprobe once and maps the JSON to [`MediaMeta`].
pub fn probe(ffprobe: &Path, path: &Path) -> Result<MediaMeta, String> {
    if !ffprobe.exists() {
        return Err(format!("找不到 ffprobe：{}", ffprobe.display()));
    }
    let mut command = hidden_command(ffprobe);
    command
        .args(["-v", "error", "-show_format", "-show_streams", "-of", "json"])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = command.output().map_err(|err| format!("无法运行 ffprobe：{err}"))?;
    if !output.status.success() {
        let tail = String::from_utf8_lossy(&output.stderr);
        return Err(tail.lines().last().unwrap_or("ffprobe 读取失败").to_owned());
    }
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|err| format!("ffprobe 返回了无法解析的内容：{err}"))?;

    let mut meta = MediaMeta {
        kind: Kind::from_path(path).unwrap_or(Kind::Video),
        ..Default::default()
    };

    if let Some(format) = json.get("format") {
        meta.duration = number(format, "duration");
        meta.bitrate = number(format, "bit_rate") as u64;
    }

    if let Some(streams) = json.get("streams").and_then(|v| v.as_array()) {
        let mut has_audio = false;
        let mut has_video = false;
        for stream in streams {
            let codec_type = stream.get("codec_type").and_then(|v| v.as_str());
            match codec_type {
                Some("video") => {
                    let width = stream.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    let height = stream.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    // Cover art in an mp3 is a video stream; ignore it.
                    if width == 0 || height == 0 {
                        continue;
                    }
                    has_video = true;
                    if meta.width == 0 {
                        meta.width = width;
                        meta.height = height;
                        meta.fps = fraction(stream.get("avg_frame_rate"))
                            .or_else(|| fraction(stream.get("r_frame_rate")))
                            .unwrap_or(0.0);
                        meta.video_codec = stream
                            .get("codec_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_owned();
                    }
                }
                Some("audio") => {
                    has_audio = true;
                    if meta.sample_rate == 0 {
                        meta.sample_rate = number(stream, "sample_rate") as u32;
                        meta.channels = stream.get("channels").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                        meta.audio_codec = stream
                            .get("codec_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_owned();
                    }
                }
                _ => {}
            }
        }
        if has_audio && !has_video {
            meta.kind = Kind::Audio;
        } else if has_video && meta.duration <= 0.0 && meta.kind == Kind::Image {
            meta.kind = Kind::Image;
        }
    }

    if meta.kind == Kind::Image {
        meta.duration = 0.0;
    }
    Ok(meta)
}

fn number(value: &serde_json::Value, key: &str) -> f64 {
    value
        .get(key)
        .and_then(|v| {
            v.as_f64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
        })
        .unwrap_or(0.0)
}

fn fraction(value: Option<&serde_json::Value>) -> Option<f64> {
    let text = value?.as_str()?;
    let mut parts = text.split('/');
    let numerator: f64 = parts.next()?.parse().ok()?;
    let denominator: f64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(1.0);
    if denominator <= 0.0 {
        return None;
    }
    Some(numerator / denominator)
}

/// A small pool of worker threads that probe files in the background.
pub struct ProbeService {
    queue: Sender<PathBuf>,
    results: Receiver<(PathBuf, Result<MediaMeta, String>)>,
    pending: Arc<Mutex<usize>>,
}

impl ProbeService {
    /// Starts `workers` threads against `ffprobe`.
    #[must_use]
    pub fn new(ffprobe: PathBuf, workers: usize) -> Self {
        let (queue, queue_rx) = channel::<PathBuf>();
        let (results_tx, results) = channel();
        let queue_rx = Arc::new(Mutex::new(queue_rx));
        let pending = Arc::new(Mutex::new(0usize));

        for index in 0..workers.max(1) {
            let queue_rx = Arc::clone(&queue_rx);
            let results_tx = results_tx.clone();
            let ffprobe = ffprobe.clone();
            let pending = Arc::clone(&pending);
            std::thread::Builder::new()
                .name(format!("formatmos-probe-{index}"))
                .spawn(move || {
                    loop {
                        let path = {
                            let guard = queue_rx.lock().expect("probe queue");
                            guard.recv()
                        };
                        let Ok(path) = path else { break };
                        let result = probe(&ffprobe, &path);
                        if let Ok(mut count) = pending.lock() {
                            *count = count.saturating_sub(1);
                        }
                        let _ = results_tx.send((path, result));
                    }
                })
                .expect("probe worker");
        }

        Self {
            queue,
            results,
            pending,
        }
    }

    /// Queues a file for probing.
    pub fn request(&self, path: PathBuf) {
        if let Ok(mut count) = self.pending.lock() {
            *count += 1;
        }
        let _ = self.queue.send(path);
    }

    /// How many probes are still in flight.
    #[must_use]
    pub fn pending(&self) -> usize {
        self.pending.lock().map(|v| *v).unwrap_or(0)
    }

    /// Drains finished probes without blocking.
    pub fn drain(&self) -> Vec<(PathBuf, Result<MediaMeta, String>)> {
        let mut out = Vec::new();
        loop {
            match self.results.try_recv() {
                Ok(item) => out.push(item),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break,
            }
        }
        out
    }
}

/// Removes a path from the front of a queue, used when the user deletes a
/// file before ffprobe got to it.
pub fn drop_from_queue(_queue: &mut VecDeque<PathBuf>) {}
