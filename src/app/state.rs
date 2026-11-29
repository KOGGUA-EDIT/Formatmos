//! Application state: pages, staged files, jobs and preferences.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Context};
use eframe::CreationContext;

use crate::core::{
    AudioSettings, Engine, EngineEvent, ImageSettings, JobSpec, Kind, MediaMeta, ProbeService,
    Settings, VideoSettings,
};
use crate::ui::{Palette, Scheme, Spring};

/// Seed choices offered in settings.
pub const SEEDS: [(&str, u32); 4] = [
    ("紫罗兰", 0x8B5C_F8),
    ("青绿", 0x14B8_A6),
    ("玫红", 0xEC48_99),
    ("湖蓝", 0x3B82_F6),
];

/// The five destinations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Video,
    Audio,
    Image,
    Queue,
    Settings,
}

impl Page {
    /// All conversion pages.
    pub const CONVERT: [Self; 3] = [Self::Video, Self::Audio, Self::Image];

    /// The file kind this page converts.
    #[must_use]
    pub fn kind(self) -> Option<Kind> {
        match self {
            Self::Video => Some(Kind::Video),
            Self::Audio => Some(Kind::Audio),
            Self::Image => Some(Kind::Image),
            _ => None,
        }
    }

    /// Page title.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Video => "视频转换",
            Self::Audio => "音频转换",
            Self::Image => "图片转换",
            Self::Queue => "任务队列",
            Self::Settings => "设置",
        }
    }

    /// Subtitle string drawn under the page title.
    #[must_use]
    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Video => "换封装或重编码：MP4 / MKV / WebM / MOV，H.264 / H.265 / VP9 / AV1 / ProRes。",
            Self::Audio => "提取音轨或转换格式，MP3 / M4A / FLAC / WAV / Opus / OGG。",
            Self::Image => "批量转换与压缩，JPG / PNG / WebP / AVIF 一行参数搞定。",
            Self::Queue => "正在运行与已完成的任务都在这里。",
            Self::Settings => "引擎路径、并发、输出位置与外观。",
        }
    }

    /// Position in the rail, used to decide the transition direction.
    #[must_use]
    pub fn rank(self) -> u8 {
        match self {
            Self::Video => 0,
            Self::Audio => 1,
            Self::Image => 2,
            Self::Queue => 3,
            Self::Settings => 4,
        }
    }
}

/// A file waiting to be converted.
pub struct StagedFile {
    /// Source path.
    pub path: PathBuf,
    /// Which page owns it (a video dropped on the audio page becomes audio).
    pub kind: Kind,
    /// File size in bytes.
    pub size: u64,
    /// ffprobe result, once available.
    pub meta: Option<MediaMeta>,
    /// ffprobe error, if the file is unreadable.
    pub error: Option<String>,
    /// Probe still in flight.
    pub probing: bool,
}

impl StagedFile {
    /// Display name.
    #[must_use]
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.path.display().to_string())
    }

    /// One-line metadata: probe summary, else size.
    #[must_use]
    pub fn summary(&self) -> String {
        if let Some(error) = &self.error {
            return format!("无法读取：{error}");
        }
        if let Some(meta) = &self.meta {
            let summary = meta.summary();
            if !summary.is_empty() {
                return summary;
            }
        }
        if self.probing {
            return "读取中…".to_owned();
        }
        String::new()
    }
}

/// Job state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobStatus {
    /// Waiting for a worker.
    Queued,
    /// Encoding now.
    Running,
    /// Finished successfully.
    Done,
    /// ffmpeg failed.
    Failed,
    /// Cancelled by the user.
    Canceled,
}

impl JobStatus {
    /// Chinese label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Queued => "排队中",
            Self::Running => "转换中",
            Self::Done => "已完成",
            Self::Failed => "失败",
            Self::Canceled => "已取消",
        }
    }
}

/// One queued / finished task.
pub struct JobEntry {
    /// Spec used to (re)submit.
    pub spec: JobSpec,
    /// Page kind.
    pub kind: Kind,
    /// Current status.
    pub status: JobStatus,
    /// 0–1.
    pub percent: f32,
    /// ffmpeg speed string.
    pub speed: String,
    /// Remaining seconds.
    pub eta: Option<f64>,
    /// Error tail.
    pub error: Option<String>,
}

impl JobEntry {
    /// Display name.
    #[must_use]
    pub fn name(&self) -> String {
        self.spec
            .input
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.spec.input.display().to_string())
    }
}

/// A transient snackbar message.
pub struct Toast {
    /// Text.
    pub text: String,
    /// When it should disappear.
    pub until: Instant,
}

/// The whole app.
pub struct App {
    /// Current page.
    pub page: Page,
    /// Material colour roles.
    pub palette: Palette,
    /// Current scheme.
    pub scheme: Scheme,
    /// Preferences.
    pub settings: Settings,
    /// Job engine.
    pub engine: Engine,
    /// Background prober.
    pub probe: ProbeService,
    /// Files waiting to convert.
    pub staged: Vec<StagedFile>,
    /// Video options.
    pub video: VideoSettings,
    /// Audio options.
    pub audio: AudioSettings,
    /// Image options.
    pub image: ImageSettings,
    /// Queue.
    pub jobs: Vec<JobEntry>,
    /// Next job id.
    pub next_id: u64,
    /// Page transition spring (0 → 1).
    pub page_spring: Spring,
    /// Page that is sliding out during a transition.
    pub prev_page: Option<Page>,
    /// +1 when navigating downward through the rail, -1 upward.
    pub page_direction: f32,
    /// Right settings panel spring (0 → 1) on every conversion page entry.
    pub panel_spring: Spring,
    /// Custom image width, kept as text so the field stays editable.
    pub image_width_text: String,
    /// Custom image height.
    pub image_height_text: String,
    /// Scroll the size section into view the next time the fields are drawn.
    pub reveal_custom: bool,
    /// Toast.
    pub toast: Option<Toast>,
    /// ffmpeg version line.
    pub ffmpeg_version: Option<String>,
    /// Version probe channel.
    version_rx: Option<Receiver<Option<String>>>,
    /// Last frame time.
    pub last_frame: Instant,
    /// Settings dialog open.
    pub show_about: bool,
}

impl App {
    /// Builds the app, installs fonts and the Material style.
    #[must_use]
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut settings = Settings::load();
        if !settings.ffmpeg_ready() {
            settings.detect();
        }

        let faces = crate::fonts::load_faces();
        crate::fonts::install(ctx, faces);

        let seed = settings.seed_color();
        let scheme = if settings.dark {
            Scheme::Dark
        } else {
            Scheme::Light
        };
        let palette = Palette::from_seed(seed, scheme);
        crate::ui::install_style(ctx, &palette);

        let engine = Engine::new(settings.concurrency);
        let probe = ProbeService::new(PathBuf::from(&settings.ffprobe), 3);

        let (tx, rx) = std::sync::mpsc::channel();
        let ffmpeg = settings.ffmpeg.clone();
        std::thread::Builder::new()
            .name("formatmos-version".to_owned())
            .spawn(move || {
                let mut command = crate::core::hidden_command(Path::new(&ffmpeg));
                let value = command
                    .arg("-version")
                    .output()
                    .ok()
                    .filter(|output| output.status.success())
                    .and_then(|output| {
                        String::from_utf8_lossy(&output.stdout)
                            .lines()
                            .next()
                            .map(|line| line.trim().to_owned())
                    });
                let _ = tx.send(value);
            })
            .ok();

        Self {
            page: Page::Video,
            palette,
            scheme,
            settings,
            engine,
            probe,
            staged: Vec::new(),
            video: VideoSettings::default(),
            audio: AudioSettings::default(),
            image: ImageSettings::default(),
            jobs: Vec::new(),
            next_id: 1,
            page_spring: Spring::new(1.0, 300.0, 0.82),
            prev_page: None,
            page_direction: 1.0,
            panel_spring: Spring::new(1.0, 380.0, 0.8),
            image_width_text: "1920".to_owned(),
            image_height_text: "1080".to_owned(),
            reveal_custom: false,
            toast: None,
            ffmpeg_version: None,
            version_rx: Some(rx),
            last_frame: Instant::now(),
            show_about: false,
        }
    }

    /// Rebuilds the palette from the settings and reinstalls the style.
    pub fn refresh_palette(&mut self, ctx: &Context) {
        self.scheme = if self.settings.dark {
            Scheme::Dark
        } else {
            Scheme::Light
        };
        self.palette = Palette::from_seed(self.settings.seed_color(), self.scheme);
        crate::ui::install_style(ctx, &self.palette);
        ctx.request_repaint();
    }

    /// Switches page and restarts the content spring.
    pub fn go(&mut self, page: Page) {
        if self.page == page {
            return;
        }
        self.prev_page = Some(self.page);
        self.page_direction = if page.rank() >= self.page.rank() {
            1.0
        } else {
            -1.0
        };
        self.page = page;
        self.page_spring.reset(0.0);
        self.page_spring.set_target(1.0);
        self.panel_spring.reset(0.0);
        self.panel_spring.set_target(1.0);
    }

    /// Shows a snackbar for three seconds.
    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            until: Instant::now() + Duration::from_secs(3),
        });
    }

    /// Files staged for the current kind.
    #[must_use]
    pub fn staged_for(&self, kind: Kind) -> Vec<usize> {
        self.staged
            .iter()
            .enumerate()
            .filter(|(_, file)| file.kind == kind)
            .map(|(index, _)| index)
            .collect()
    }

    /// Total bytes staged for a kind.
    #[must_use]
    pub fn staged_bytes(&self, kind: Kind) -> u64 {
        self.staged
            .iter()
            .filter(|file| file.kind == kind)
            .map(|file| file.size)
            .sum()
    }

    /// Adds files to the staging list for `target`.
    pub fn add_files(&mut self, paths: Vec<PathBuf>, target: Kind) {
        let mut added = 0;
        let mut skipped = 0;
        for path in paths {
            if !path.is_file() {
                skipped += 1;
                continue;
            }
            let Some(actual) = Kind::from_path(&path) else {
                skipped += 1;
                continue;
            };
            if !accepts(target, actual) {
                skipped += 1;
                continue;
            }
            if self
                .staged
                .iter()
                .any(|file| file.path.as_os_str() == path.as_os_str())
            {
                continue;
            }
            let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            self.probe.request(path.clone());
            self.staged.push(StagedFile {
                path,
                kind: target,
                size,
                meta: None,
                error: None,
                probing: true,
            });
            added += 1;
        }
        if added > 0 {
            self.toast(format!("已添加 {added} 个文件"));
        }
        if skipped > 0 {
            self.toast(format!("{added} 个已添加，{skipped} 个类型不匹配"));
        }
        if added == 0 && skipped == 0 {
            self.toast("文件已在列表中");
        }
    }

    /// Removes a staged file by index.
    pub fn remove_staged(&mut self, index: usize) {
        if index < self.staged.len() {
            self.staged.remove(index);
        }
    }

    /// Fills in probe results.
    pub fn drain_probe(&mut self) {
        for (path, result) in self.probe.drain() {
            if let Some(file) = self
                .staged
                .iter_mut()
                .find(|file| file.path.as_os_str() == path.as_os_str())
            {
                file.probing = false;
                match result {
                    Ok(meta) => {
                        file.meta = Some(meta);
                        file.error = None;
                    }
                    Err(err) => file.error = Some(err),
                }
            }
        }
    }

    /// Starts conversions for the current page.
    pub fn start_current(&mut self) {
        let Some(kind) = self.page.kind() else {
            return;
        };
        let indices = self.staged_for(kind);
        if indices.is_empty() {
            self.toast("先添加文件");
            return;
        }
        if !self.settings.ffmpeg_ready() {
            self.toast("找不到 ffmpeg，请到设置里指定路径");
            return;
        }

        let ffmpeg = PathBuf::from(&self.settings.ffmpeg);
        let mut started = 0;
        for index in indices.into_iter().rev() {
            let file = self.staged.remove(index);
            let output = unique_output(
                &self.settings.destination_dir(&file.path),
                &stem_of(&file.path),
                output_extension(kind, &self.video, &self.audio, &self.image),
                self.settings.overwrite,
            );
            let args = match kind {
                Kind::Video => self.video.args(&file.path, &output),
                Kind::Audio => self.audio.args(&file.path, &output),
                Kind::Image => self.image.args(&file.path, &output),
            };
            let duration = file.meta.as_ref().map_or(0.0, |meta| meta.duration);
            let id = self.next_id;
            self.next_id += 1;
            let spec = JobSpec {
                id,
                ffmpeg: ffmpeg.clone(),
                input: file.path,
                output,
                args,
                duration,
            };
            self.engine.submit(spec.clone());
            self.jobs.push(JobEntry {
                spec,
                kind,
                status: JobStatus::Queued,
                percent: 0.0,
                speed: String::new(),
                eta: None,
                error: None,
            });
            started += 1;
        }
        if started > 0 {
            self.toast(format!("已开始 {started} 个任务"));
            self.go(Page::Queue);
        }
    }

    /// Drains engine events.
    pub fn drain_engine(&mut self) {
        for event in self.engine.poll() {
            match event {
                EngineEvent::Started { id } => {
                    if let Some(job) = self.jobs.iter_mut().find(|job| job.spec.id == id) {
                        job.status = JobStatus::Running;
                    }
                }
                EngineEvent::Progress {
                    id,
                    percent,
                    speed,
                    eta,
                } => {
                    if let Some(job) = self.jobs.iter_mut().find(|job| job.spec.id == id) {
                        job.percent = percent;
                        job.speed = speed;
                        job.eta = eta;
                    }
                }
                EngineEvent::Finished { id, ok, error } => {
                    let mut revealed: Option<PathBuf> = None;
                    if let Some(job) = self.jobs.iter_mut().find(|job| job.spec.id == id) {
                        if ok {
                            job.status = JobStatus::Done;
                            job.percent = 1.0;
                            job.error = None;
                            revealed = Some(job.spec.output.clone());
                        } else if error.as_deref() == Some("已取消") {
                            job.status = JobStatus::Canceled;
                            job.error = None;
                        } else {
                            job.status = JobStatus::Failed;
                            job.error = error;
                        }
                    }
                    if ok {
                        self.toast("转换完成");
                        if self.settings.open_when_done
                            && let Some(path) = revealed
                        {
                            reveal(&path);
                        }
                    }
                }
            }
        }
    }

    /// Called every frame before drawing.
    pub fn tick(&mut self, ctx: &Context) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        self.page_spring.step(dt);
        self.panel_spring.step(dt);
        if self.page_spring.is_settled() {
            self.prev_page = None;
        }

        let version = self
            .version_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some(version) = version {
            self.ffmpeg_version = version;
            self.version_rx = None;
        }

        self.drain_probe();
        self.drain_engine();

        let expired = self
            .toast
            .as_ref()
            .is_some_and(|toast| Instant::now() > toast.until);
        if expired {
            self.toast = None;
        }

        if !self.page_spring.is_settled()
            || !self.panel_spring.is_settled()
            || self.engine.active() > 0
            || self.probe.pending() > 0
            || self.toast.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }

    /// Handles files dropped anywhere on the window.
    pub fn handle_drops(&mut self, ctx: &Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|file| file.path).collect();
        let target = self.page.kind().unwrap_or(Kind::Video);
        self.add_files(paths, target);
    }

    /// Count of unfinished jobs.
    #[must_use]
    pub fn pending_jobs(&self) -> usize {
        self.jobs
            .iter()
            .filter(|job| matches!(job.status, JobStatus::Queued | JobStatus::Running))
            .count()
    }

    /// Retries a failed or cancelled job.
    pub fn retry(&mut self, index: usize) {
        let Some(job) = self.jobs.get(index) else {
            return;
        };
        let mut spec = job.spec.clone();
        spec.id = self.next_id;
        self.next_id += 1;
        self.engine.submit(spec.clone());
        if let Some(job) = self.jobs.get_mut(index) {
            job.spec = spec;
            job.status = JobStatus::Queued;
            job.percent = 0.0;
            job.speed.clear();
            job.eta = None;
            job.error = None;
        }
    }

    /// Removes all finished jobs.
    pub fn clear_finished(&mut self) {
        self.jobs.retain(|job| {
            !matches!(
                job.status,
                JobStatus::Done | JobStatus::Failed | JobStatus::Canceled
            )
        });
    }
}

fn accepts(target: Kind, actual: Kind) -> bool {
    match target {
        Kind::Video => actual == Kind::Video,
        Kind::Audio => matches!(actual, Kind::Audio | Kind::Video),
        Kind::Image => actual == Kind::Image,
    }
}

fn stem_of(path: &Path) -> String {
    path.file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".to_owned())
}

fn output_extension(
    kind: Kind,
    video: &VideoSettings,
    audio: &AudioSettings,
    image: &ImageSettings,
) -> String {
    match kind {
        Kind::Video => video.format.extension().to_owned(),
        Kind::Audio => audio.format.extension().to_owned(),
        Kind::Image => image.format.extension().to_owned(),
    }
}

fn unique_output(dir: &Path, stem: &str, extension: String, overwrite: bool) -> PathBuf {
    let first = dir.join(format!("{stem}.{extension}"));
    if overwrite || !first.exists() {
        return first;
    }
    for index in 2..1000 {
        let candidate = dir.join(format!("{stem} ({index}).{extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem} (copy).{extension}"))
}

/// Opens Explorer with the file selected.
pub fn reveal(path: &Path) {
    let _ = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
}

/// A colour swatch for a seed.
#[must_use]
pub fn seed_swatch(rgb: u32) -> Color32 {
    Color32::from_rgb(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
}

/// Small helper for pages: the selected page's staged count.
#[must_use]
pub fn count_for(app: &App, kind: Kind) -> usize {
    app.staged.iter().filter(|file| file.kind == kind).count()
}

/// Trigger a repaint.
pub fn repaint(ctx: &Context) {
    ctx.request_repaint();
}

/// The egui context is needed to reinstall fonts after a style change.
pub fn ctx_of(ui: &egui::Ui) -> Context {
    ui.ctx().clone()
}
