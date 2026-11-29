//! Application state: unified Format Factory converter, queue, enriched settings,
//! async font warmup, and Vismos-style M3 launch splash state.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use eframe::egui::{Color32, Context, FontDefinitions};
use eframe::CreationContext;

use crate::core::{
    AudioSettings, ConflictPolicy, Engine, EngineEvent, ImageSettings, JobSpec, Kind, MediaMeta,
    MotionProfile, ProbeService, Settings, Tr, VideoSettings,
};
use crate::ui::{Palette, Scheme, Spring};

/// Curated Material You seed choices offered in settings.
pub const SEEDS: [(&str, u32); 6] = [
    ("紫罗兰", 0x8B5C_F8),
    ("青绿", 0x14B8_A6),
    ("玫红", 0xEC48_99),
    ("湖蓝", 0x3B82_F6),
    ("琥珀", 0xF59E_0B),
    ("森林绿", 0x22C5_5E),
];

/// The three top-level destinations (Format Factory unified architecture).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Unified media converter — auto-detects video / audio / image by input.
    Convert,
    /// Active and finished transcoding tasks.
    Queue,
    /// Enriched app, engine, naming, performance and appearance preferences.
    Settings,
}

impl Page {
    /// All pages in navigation order.
    pub const ALL: [Self; 3] = [Self::Convert, Self::Queue, Self::Settings];

    /// Short rail label.
    #[must_use]
    pub fn nav_label(self, tr: Tr) -> &'static str {
        match self {
            Self::Convert => tr.nav_convert(),
            Self::Queue => tr.nav_queue(),
            Self::Settings => tr.nav_settings(),
        }
    }

    /// Page title.
    #[must_use]
    pub fn title(self, tr: Tr) -> &'static str {
        self.nav_label(tr)
    }

    /// Subtitle string drawn under the page title.
    #[must_use]
    pub fn subtitle(self, tr: Tr) -> &'static str {
        match self {
            Self::Convert => tr.sub_convert(),
            Self::Queue => tr.sub_queue(),
            Self::Settings => tr.sub_settings(),
        }
    }

    /// Position in the rail, used to decide the transition direction.
    #[must_use]
    pub fn rank(self) -> u8 {
        match self {
            Self::Convert => 0,
            Self::Queue => 1,
            Self::Settings => 2,
        }
    }
}

/// A file waiting to be converted in the unified staging list.
pub struct StagedFile {
    /// Source path.
    pub path: PathBuf,
    /// Detected source media kind.
    pub source_kind: Kind,
    /// Output target kind (defaults to `source_kind`; Video can also target Audio to extract track).
    pub target_kind: Kind,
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

    /// One-line metadata: probe summary, else localized status.
    #[must_use]
    pub fn summary(&self, tr: Tr) -> String {
        if let Some(error) = &self.error {
            return tr.unreadable(error);
        }
        if let Some(meta) = &self.meta {
            let summary = meta.summary();
            if !summary.is_empty() {
                return summary;
            }
        }
        if self.probing {
            return tr.probing().to_owned();
        }
        String::new()
    }
}

/// Job state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Failed,
    Canceled,
}

impl JobStatus {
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
    pub spec: JobSpec,
    pub kind: Kind,
    pub status: JobStatus,
    pub percent: f32,
    pub speed: String,
    pub eta: Option<f64>,
    pub error: Option<String>,
}

impl JobEntry {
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
    pub text: String,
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
    /// Unified staging list of files waiting to convert.
    pub staged: Vec<StagedFile>,
    /// Which media kind's output settings panel is currently focused.
    pub active_kind: Kind,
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
    /// Async CJK font loading channel so frame 1 of splash renders instantly.
    fonts_rx: Option<Receiver<FontDefinitions>>,
    /// True once CJK fonts have been installed into egui.
    pub fonts_ready: bool,
    /// Launch splash animation state (mirrors Vismos 3-phase container transform).
    pub splash_done: bool,
    pub splash_frames: u32,
    pub splash_elapsed: f32,
    pub glyphs_warmed: bool,
    /// Last frame time.
    pub last_frame: Instant,
}

impl App {
    /// Builds the app, installs fallback fonts & Material style immediately,
    /// and loads CJK fonts + probes ffmpeg version asynchronously during splash.
    #[must_use]
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut settings = Settings::load();
        if !settings.ffmpeg_ready() {
            settings.detect();
        }

        // Install lightweight fallback immediately so splash frame 1 never blocks.
        crate::fonts::install_fallback(ctx);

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

        // Background CJK font loading
        let (fonts_tx, fonts_rx) = std::sync::mpsc::channel();
        let repaint_ctx = ctx.clone();
        std::thread::Builder::new()
            .name("formatmos-fonts".to_owned())
            .spawn(move || {
                let faces = crate::fonts::load_faces();
                let defs = crate::fonts::build_definitions(faces);
                let _ = fonts_tx.send(defs);
                repaint_ctx.request_repaint();
            })
            .ok();

        // Background ffmpeg version probe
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

        let skip_splash = !settings.show_splash || settings.motion == MotionProfile::Reduced;

        Self {
            page: Page::Convert,
            palette,
            scheme,
            settings,
            engine,
            probe,
            staged: Vec::new(),
            active_kind: Kind::Video,
            video: VideoSettings::default(),
            audio: AudioSettings::default(),
            image: ImageSettings::default(),
            jobs: Vec::new(),
            next_id: 1,
            page_spring: Spring::new(1.0, 320.0, 0.86),
            prev_page: None,
            page_direction: 1.0,
            image_width_text: "1920".to_owned(),
            image_height_text: "1080".to_owned(),
            reveal_custom: false,
            toast: None,
            ffmpeg_version: None,
            version_rx: Some(rx),
            fonts_rx: Some(fonts_rx),
            fonts_ready: false,
            splash_done: skip_splash,
            splash_frames: 0,
            splash_elapsed: 0.0,
            glyphs_warmed: false,
            last_frame: Instant::now(),
        }
    }

    /// Returns the active UI translator.
    #[must_use]
    pub fn tr(&self) -> Tr {
        Tr(self.settings.lang)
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

    /// Triggers a fresh ffmpeg version check after the user changes engine path.
    pub fn recheck_ffmpeg(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel();
        let ffmpeg = self.settings.ffmpeg.clone();
        self.version_rx = Some(rx);
        self.probe = ProbeService::new(PathBuf::from(&self.settings.ffprobe), 3);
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
        if self.settings.motion == MotionProfile::Reduced {
            self.page_spring.reset(1.0);
            self.prev_page = None;
        } else {
            self.page_spring.reset(0.0);
            self.page_spring.set_target(1.0);
        }
    }

    /// Shows a snackbar for three seconds.
    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            until: Instant::now() + Duration::from_secs(3),
        });
    }

    /// Total bytes across all staged files.
    #[must_use]
    pub fn total_staged_bytes(&self) -> u64 {
        self.staged.iter().map(|file| file.size).sum()
    }

    /// Counts staged files targeting a given `Kind`.
    #[must_use]
    pub fn count_target_kind(&self, kind: Kind) -> usize {
        self.staged
            .iter()
            .filter(|file| file.target_kind == kind)
            .count()
    }

    /// Returns distinct target kinds currently present in the staging list,
    /// in canonical order (`Video`, `Audio`, `Image`).
    #[must_use]
    pub fn present_kinds(&self) -> Vec<Kind> {
        Kind::ALL
            .into_iter()
            .filter(|k| self.count_target_kind(*k) > 0)
            .collect()
    }

    /// Adds any supported media files to the unified staging list.
    /// Automatically detects each file's media type (Video / Audio / Image)
    /// and focuses the corresponding output settings panel!
    pub fn add_files_auto(&mut self, paths: Vec<PathBuf>) {
        let mut added = 0;
        let mut skipped = 0;
        let mut last_kind: Option<Kind> = None;

        for path in paths {
            if !path.is_file() {
                skipped += 1;
                continue;
            }
            let Some(detected) = Kind::from_path(&path) else {
                skipped += 1;
                continue;
            };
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
                source_kind: detected,
                target_kind: detected,
                size,
                meta: None,
                error: None,
                probing: true,
            });
            last_kind = Some(detected);
            added += 1;
        }

        if let Some(kind) = last_kind {
            self.active_kind = kind;
            if self.page != Page::Convert {
                self.go(Page::Convert);
            }
        }

        if added > 0 && skipped > 0 {
            self.toast(format!("已添加 {added} 个文件，跳过 {skipped} 个不支持的文件"));
        } else if added > 0 {
            let label = last_kind.map(Kind::label).unwrap_or("媒体");
            self.toast(format!("已添加 {added} 个文件（自动识别为{label}）"));
        } else if skipped > 0 {
            self.toast(format!("{skipped} 个文件格式暂不支持"));
        } else {
            self.toast("所选文件已在待转换列表中");
        }
    }

    /// Removes a staged file by index and keeps `active_kind` synced with remaining files.
    pub fn remove_staged(&mut self, index: usize) {
        if index < self.staged.len() {
            self.staged.remove(index);
            let present = self.present_kinds();
            if !present.is_empty() && !present.contains(&self.active_kind) {
                self.active_kind = present[0];
            }
        }
    }

    /// Toggles a video staged file between Video transcoding and Audio extraction.
    pub fn toggle_video_extract_audio(&mut self, index: usize) {
        if let Some(file) = self.staged.get_mut(index)
            && file.source_kind == Kind::Video
        {
            file.target_kind = if file.target_kind == Kind::Video {
                Kind::Audio
            } else {
                Kind::Video
            };
            self.active_kind = file.target_kind;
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

    /// Submits ALL staged files to the conversion engine using each file's `target_kind`.
    pub fn start_all_staged(&mut self) {
        if self.staged.is_empty() {
            self.toast("请先添加要转换的文件");
            return;
        }
        if !self.settings.ffmpeg_ready() {
            self.toast("找不到 ffmpeg，请前往「设置」指定路径或自动检测");
            return;
        }

        let ffmpeg = PathBuf::from(&self.settings.ffmpeg);
        let extra_args = self.settings.parsed_extra_args();
        let files = std::mem::take(&mut self.staged);
        let mut started = 0;
        let mut skipped = 0;

        for file in files {
            let kind = file.target_kind;
            let ext = output_extension(kind, &self.video, &self.audio, &self.image);
            let dir = self.settings.destination_dir(&file.path);
            let stem = self.settings.format_stem(&stem_of(&file.path), &ext);

            let Some(output) = resolve_output(&dir, &stem, &ext, self.settings.conflict_policy)
            else {
                skipped += 1;
                continue;
            };

            let args = match kind {
                Kind::Video => self.video.args_with_options(
                    &file.path,
                    &output,
                    self.settings.hw_accel,
                    self.settings.preserve_metadata,
                    &extra_args,
                ),
                Kind::Audio => self.audio.args_with_options(
                    &file.path,
                    &output,
                    self.settings.preserve_metadata,
                    &extra_args,
                ),
                Kind::Image => self.image.args_with_options(
                    &file.path,
                    &output,
                    self.settings.preserve_metadata,
                    &extra_args,
                ),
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
                priority: self.settings.priority,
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
            if skipped > 0 {
                self.toast(format!("已开始 {started} 个任务，跳过 {skipped} 个已存在文件"));
            } else {
                self.toast(format!("已开始 {started} 个转换任务"));
            }
            if self.settings.auto_switch_queue {
                self.go(Page::Queue);
            }
        } else if skipped > 0 {
            self.toast(format!("全部 {skipped} 个目标文件已存在，已按策略跳过"));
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
                    let mut source_to_delete: Option<PathBuf> = None;
                    if let Some(job) = self.jobs.iter_mut().find(|job| job.spec.id == id) {
                        if ok {
                            job.status = JobStatus::Done;
                            job.percent = 1.0;
                            job.error = None;
                            revealed = Some(job.spec.output.clone());
                            if self.settings.delete_source_after
                                && job.spec.input != job.spec.output
                            {
                                source_to_delete = Some(job.spec.input.clone());
                            }
                        } else if error.as_deref() == Some("已取消") {
                            job.status = JobStatus::Canceled;
                            job.error = None;
                        } else {
                            job.status = JobStatus::Failed;
                            job.error = error;
                        }
                    }
                    if ok {
                        if let Some(src) = source_to_delete {
                            let _ = std::fs::remove_file(src);
                        }
                        self.toast("转换完成");
                        if self.settings.open_when_done
                            && let Some(path) = revealed
                        {
                            reveal(&path);
                        }
                        if self.settings.auto_clear_done {
                            self.jobs.retain(|j| j.status != JobStatus::Done);
                        }
                    }
                }
            }
        }
    }

    /// Called every frame before drawing. Returns clamped frame `dt`.
    pub fn tick(&mut self, ctx: &Context) -> f32 {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(1e-4, 0.05);
        self.last_frame = now;

        // Install CJK fonts as soon as background loader finishes.
        if let Some(rx) = &self.fonts_rx
            && let Ok(defs) = rx.try_recv()
        {
            ctx.set_fonts(defs);
            self.fonts_ready = true;
            self.fonts_rx = None;
            ctx.request_repaint();
        }

        self.page_spring.step(dt);
        if self.page_spring.is_settled() {
            self.prev_page = None;
        }

        let version = self.version_rx.as_ref().and_then(|rx| rx.try_recv().ok());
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

        if !self.splash_done {
            ctx.request_repaint();
        } else if !self.page_spring.is_settled()
            || self.engine.active() > 0
            || self.probe.pending() > 0
            || self.toast.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(60));
        }

        dt
    }

    /// Handles files dropped anywhere on the window.
    pub fn handle_drops(&mut self, ctx: &Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|file| file.path).collect();
        self.add_files_auto(paths);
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
        spec.priority = self.settings.priority;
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

fn resolve_output(
    dir: &Path,
    stem: &str,
    extension: &str,
    policy: ConflictPolicy,
) -> Option<PathBuf> {
    let first = dir.join(format!("{stem}.{extension}"));
    if !first.exists() {
        return Some(first);
    }
    match policy {
        ConflictPolicy::Overwrite => Some(first),
        ConflictPolicy::Skip => None,
        ConflictPolicy::Rename => {
            for index in 2..1000 {
                let candidate = dir.join(format!("{stem} ({index}).{extension}"));
                if !candidate.exists() {
                    return Some(candidate);
                }
            }
            Some(dir.join(format!("{stem} (copy).{extension}")))
        }
    }
}

/// Opens Explorer with the file selected.
pub fn reveal(path: &Path) {
    let _ = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
}

/// Opens a folder in Explorer.
pub fn open_folder(path: &Path) {
    let _ = std::process::Command::new("explorer").arg(path).spawn();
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
