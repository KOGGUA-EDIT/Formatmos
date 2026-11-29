//! Job queue: runs ffmpeg conversions on worker threads, reports progress and
//! supports cancellation.
//!
//! One [`Engine`] owns a manager thread. The manager keeps a bounded set of
//! running jobs (`concurrency`), spawns workers for queued specs and handles
//! cancel requests. Workers talk to the UI through an `mpsc` channel; nothing
//! blocks the frame loop.

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::core::{hidden_command_with_priority, ProcessPriority};

/// One conversion, ready to run.
#[derive(Clone, Debug)]
pub struct JobSpec {
    /// Stable id assigned by the app.
    pub id: u64,
    /// ffmpeg binary to run.
    pub ffmpeg: PathBuf,
    /// Source file.
    pub input: PathBuf,
    /// Destination file.
    pub output: PathBuf,
    /// Full argument list (without the program name).
    pub args: Vec<String>,
    /// Source duration in seconds, used for the progress bar.
    pub duration: f64,
    /// OS process priority for this worker.
    pub priority: ProcessPriority,
}

/// What the engine reports to the UI.
#[derive(Clone, Debug)]
pub enum EngineEvent {
    /// The process started.
    Started {
        /// Job id.
        id: u64,
    },
    /// Progress update.
    Progress {
        /// Job id.
        id: u64,
        /// 0.0–1.0.
        percent: f32,
        /// Speed as ffmpeg reports it, e.g. `2.4x`.
        speed: String,
        /// Remaining seconds, if known.
        eta: Option<f64>,
    },
    /// The process exited.
    Finished {
        /// Job id.
        id: u64,
        /// True when ffmpeg exited 0 and the output exists.
        ok: bool,
        /// Error tail or `已取消`.
        error: Option<String>,
    },
}

enum Command {
    Submit(JobSpec),
    Cancel(u64),
    SetConcurrency(usize),
    Shutdown,
}

struct Running {
    slot: Arc<Mutex<Option<Child>>>,
    cancelled: Arc<AtomicBool>,
}

/// The job engine handle owned by the app.
pub struct Engine {
    commands: Sender<Command>,
    events: Receiver<EngineEvent>,
    running: Arc<Mutex<HashMap<u64, Running>>>,
    active: Arc<AtomicUsize>,
    pending: Arc<AtomicUsize>,
}

impl Engine {
    /// Starts the manager thread.
    #[must_use]
    pub fn new(concurrency: usize) -> Self {
        let (commands_tx, commands_rx) = channel::<Command>();
        let (events_tx, events_rx) = channel::<EngineEvent>();
        let (done_tx, done_rx) = channel::<u64>();

        let running: Arc<Mutex<HashMap<u64, Running>>> = Arc::new(Mutex::new(HashMap::new()));
        let active = Arc::new(AtomicUsize::new(0));
        let pending_count = Arc::new(AtomicUsize::new(0));

        let manager_running = Arc::clone(&running);
        let manager_active = Arc::clone(&active);
        let manager_pending = Arc::clone(&pending_count);

        thread::Builder::new()
            .name("formatmos-engine".to_owned())
            .spawn(move || {
                manager_loop(
                    commands_rx,
                    events_tx,
                    done_tx,
                    done_rx,
                    manager_running,
                    manager_active,
                    manager_pending,
                    concurrency,
                );
            })
            .expect("engine thread");

        Self {
            commands: commands_tx,
            events: events_rx,
            running,
            active,
            pending: pending_count,
        }
    }

    /// Queues a job.
    pub fn submit(&self, spec: JobSpec) {
        let _ = self.commands.send(Command::Submit(spec));
    }

    /// Cancels a queued or running job.
    pub fn cancel(&self, id: u64) {
        let _ = self.commands.send(Command::Cancel(id));
    }

    /// Changes the parallel job limit.
    pub fn set_concurrency(&self, concurrency: usize) {
        let _ = self.commands.send(Command::SetConcurrency(concurrency.max(1)));
    }

    /// Number of jobs currently encoding.
    #[must_use]
    pub fn active(&self) -> usize {
        self.active.load(Ordering::Relaxed)
    }

    /// Number of jobs waiting for a slot.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.pending.load(Ordering::Relaxed)
    }

    /// Drains pending events without blocking.
    #[must_use]
    pub fn poll(&self) -> Vec<EngineEvent> {
        let mut events = Vec::new();
        loop {
            match self.events.try_recv() {
                Ok(event) => events.push(event),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break,
            }
        }
        events
    }

    /// Kills every running child, used on window close.
    pub fn stop_all(&self) {
        if let Ok(map) = self.running.lock() {
            for job in map.values() {
                job.cancelled.store(true, Ordering::Relaxed);
                if let Ok(mut slot) = job.slot.lock()
                    && let Some(child) = slot.as_mut()
                {
                    let _ = child.kill();
                }
            }
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Shutdown);
    }
}

#[allow(clippy::too_many_arguments)]
fn manager_loop(
    commands: Receiver<Command>,
    events: Sender<EngineEvent>,
    done_tx: Sender<u64>,
    done_rx: Receiver<u64>,
    running: Arc<Mutex<HashMap<u64, Running>>>,
    active: Arc<AtomicUsize>,
    pending: Arc<AtomicUsize>,
    mut concurrency: usize,
) {
    let mut queue: VecDeque<JobSpec> = VecDeque::new();

    loop {
        while let Ok(command) = commands.try_recv() {
            match command {
                Command::Submit(spec) => queue.push_back(spec),
                Command::Cancel(id) => {
                    let mut found = false;
                    if let Some(index) = queue.iter().position(|spec| spec.id == id) {
                        queue.remove(index);
                        found = true;
                    }
                    if !found && let Ok(map) = running.lock()
                        && let Some(job) = map.get(&id)
                    {
                        job.cancelled.store(true, Ordering::Relaxed);
                        if let Ok(mut slot) = job.slot.lock()
                            && let Some(child) = slot.as_mut()
                        {
                            let _ = child.kill();
                        }
                    }
                    pending.store(queue.len(), Ordering::Relaxed);
                }
                Command::SetConcurrency(value) => concurrency = value.max(1),
                Command::Shutdown => {
                    if let Ok(map) = running.lock() {
                        for job in map.values() {
                            job.cancelled.store(true, Ordering::Relaxed);
                            if let Ok(mut slot) = job.slot.lock()
                                && let Some(child) = slot.as_mut()
                            {
                                let _ = child.kill();
                            }
                        }
                    }
                    return;
                }
            }
        }

        while let Ok(id) = done_rx.try_recv() {
            if let Ok(mut map) = running.lock() {
                map.remove(&id);
            }
            active.store(active.load(Ordering::Relaxed).saturating_sub(1), Ordering::Relaxed);
        }

        while active.load(Ordering::Relaxed) < concurrency {
            let Some(spec) = queue.pop_front() else { break };
            pending.store(queue.len(), Ordering::Relaxed);

            let slot: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
            let cancelled = Arc::new(AtomicBool::new(false));
            if let Ok(mut map) = running.lock() {
                map.insert(
                    spec.id,
                    Running {
                        slot: Arc::clone(&slot),
                        cancelled: Arc::clone(&cancelled),
                    },
                );
            }
            active.fetch_add(1, Ordering::Relaxed);

            let events = events.clone();
            let done = done_tx.clone();
            thread::Builder::new()
                .name(format!("formatmos-job-{}", spec.id))
                .spawn(move || run_job(spec, slot, cancelled, events, done))
                .expect("job thread");
        }

        thread::sleep(Duration::from_millis(40));
    }
}

fn run_job(
    spec: JobSpec,
    slot: Arc<Mutex<Option<Child>>>,
    cancelled: Arc<AtomicBool>,
    events: Sender<EngineEvent>,
    done: Sender<u64>,
) {
    let _ = events.send(EngineEvent::Started { id: spec.id });

    let mut command = hidden_command_with_priority(&spec.ffmpeg, spec.priority);
    command
        .args(&spec.args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());

    let spawn = command.spawn();
    let mut child = match spawn {
        Ok(child) => child,
        Err(err) => {
            let _ = events.send(EngineEvent::Finished {
                id: spec.id,
                ok: false,
                error: Some(format!("无法启动 ffmpeg：{err}")),
            });
            let _ = done.send(spec.id);
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(child);
    }

    let progress = stdout
        .map(|stdout| {
            let events = events.clone();
            let id = spec.id;
            let duration = spec.duration;
            thread::Builder::new()
                .name(format!("formatmos-progress-{id}"))
                .spawn(move || read_progress(stdout, events, id, duration))
                .ok()
        })
        .flatten();

    let stderr_handle = stderr
        .map(|stderr| {
            thread::Builder::new()
                .name(format!("formatmos-stderr-{}", spec.id))
                .spawn(move || read_tail(stderr))
                .ok()
        })
        .flatten();

    let mut exit_status: Option<std::process::ExitStatus> = None;
    let mut wait_error: Option<String> = None;
    loop {
        let state = {
            let mut guard = slot.lock().expect("child slot");
            match guard.as_mut() {
                Some(child) => child.try_wait(),
                None => {
                    wait_error = Some("子进程意外丢失".to_owned());
                    break;
                }
            }
        };
        match state {
            Ok(Some(status)) => {
                exit_status = Some(status);
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(60)),
            Err(err) => {
                wait_error = Some(err.to_string());
                break;
            }
        }
    }

    if let Some(handle) = progress {
        let _ = handle.join();
    }
    let tail = stderr_handle
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();

    let was_cancelled = cancelled.load(Ordering::Relaxed);
    let ok = exit_status.as_ref().is_some_and(|status| status.success()) && spec.output.exists();

    if !ok && spec.output.exists() && was_cancelled {
        let _ = std::fs::remove_file(&spec.output);
    }

    let error = if ok {
        None
    } else if was_cancelled {
        Some("已取消".to_owned())
    } else {
        let lines: Vec<&str> = tail
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with("frame="))
            .collect();
        let last = lines
            .iter()
            .rev()
            .find(|line| line.contains("Error") || line.contains("error") || line.contains("Invalid"))
            .or_else(|| lines.last())
            .map(|line| (*line).to_owned());
        Some(wait_error.or(last).unwrap_or_else(|| "ffmpeg 未输出错误信息".to_owned()))
    };

    let _ = events.send(EngineEvent::Finished {
        id: spec.id,
        ok,
        error,
    });
    let _ = done.send(spec.id);
}

fn read_progress(
    stdout: impl std::io::Read,
    events: Sender<EngineEvent>,
    id: u64,
    duration: f64,
) {
    let reader = BufReader::new(stdout);
    let mut out_time: f64 = 0.0;
    let mut speed = String::new();
    for line in reader.lines() {
        let Ok(line) = line else { break };
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "out_time_us" => {
                if let Ok(micros) = value.trim().parse::<f64>() {
                    out_time = micros / 1_000_000.0;
                }
            }
            "out_time_ms" => {
                // ffmpeg reports milliseconds in a field named `out_time_ms`
                // that actually carries microseconds; `out_time_us` above is
                // authoritative. Only use this if it is not absurd.
                if out_time <= 0.0
                    && let Ok(micros) = value.trim().parse::<f64>()
                {
                    out_time = micros / 1_000_000.0;
                }
            }
            "speed" => speed = value.trim().to_owned(),
            "progress" => {
                if value.trim() == "end" {
                    let _ = events.send(EngineEvent::Progress {
                        id,
                        percent: 1.0,
                        speed: speed.clone(),
                        eta: Some(0.0),
                    });
                }
            }
            _ => {}
        }

        if duration > 0.0 && out_time > 0.0 {
            let percent = (out_time / duration).clamp(0.0, 0.999) as f32;
            let speed_value = speed
                .trim_end_matches('x')
                .parse::<f64>()
                .unwrap_or(0.0)
                .max(0.0);
            let eta = if speed_value > 0.0 {
                Some((duration - out_time).max(0.0) / speed_value)
            } else {
                None
            };
            let _ = events.send(EngineEvent::Progress {
                id,
                percent,
                speed: speed.clone(),
                eta,
            });
        }
    }
}

fn read_tail(stderr: impl std::io::Read) -> String {
    let reader = BufReader::new(stderr);
    let mut tail: VecDeque<String> = VecDeque::new();
    for line in reader.lines() {
        let Ok(line) = line else { break };
        tail.push_back(line);
        if tail.len() > 24 {
            tail.pop_front();
        }
    }
    tail.into_iter().collect::<Vec<_>>().join("\n")
}
