//! Performance instrumentation helpers, compiled only under the
//! additive `perf` feature (off by default, composable with any app
//! flavor).
//!
//! The cold-start anchoring clock lives here: [`process_start_instant`]
//! reports the instant the command line launched the process — on
//! Windows via `GetProcessTimes`, which predates entering `main` by
//! the runtime startup — so benchmarks attribute the full TTFD to the
//! process, not to `main`. The `app!` macro anchors it automatically
//! ([`anchor_process_start`]).
//!
//! The *active* instrumentation — timing the renderer initialization
//! stages (`request_adapter` / `request_device` / `surface_configure`)
//! — lives in the backend ([`hanuman_backend`]) behind the same
//! `perf` feature.

use std::sync::OnceLock;
use std::time::{Duration, Instant, SystemTime};

use crate::plugin::Plugin;

/// The anchored process-start instant, set once by
/// [`anchor_process_start`].
static PROCESS_START: OnceLock<SystemTime> = OnceLock::new();

/// Anchors the instrumentation session at the process start: stores
/// [`process_start_instant`] once (repeated calls are no-ops). The
/// `app!` macro runs this automatically under the `perf` feature;
/// without the macro, call it at the top of `main`.
pub fn anchor_process_start() {
    let _ = PROCESS_START.set(process_start_instant());
}

/// The anchored process-start instant, if [`anchor_process_start`]
/// has run (the `app!` macro runs it under the `perf` feature);
/// `None` before that.
pub fn process_start_anchor() -> Option<SystemTime> {
    PROCESS_START.get().copied()
}

/// Times one named stage, reporting the elapsed duration to stderr
/// when the value is dropped. Without the `perf` feature this is an
/// empty struct with an inlined no-op constructor, so instrumented
/// call sites compile to (almost) nothing.
pub struct Stage;

impl Stage {
    /// Starts timing a stage with the given name.
    #[cfg(feature = "perf")]
    #[inline]
    pub fn new(name: &'static str) -> StageGuard {
        StageGuard {
            name,
            start: std::time::Instant::now(),
        }
    }

    /// Starts timing a stage with the given name (no-op).
    #[cfg(not(feature = "perf"))]
    #[inline]
    pub fn new(_name: &'static str) -> Stage {
        Stage
    }
}

/// The live stage timing; reports to stderr on drop.
#[cfg(feature = "perf")]
pub struct StageGuard {
    name: &'static str,
    start: std::time::Instant,
}

#[cfg(feature = "perf")]
impl Drop for StageGuard {
    fn drop(&mut self) {
        eprintln!("[perf] {:<24} {:?}", self.name, self.start.elapsed());
    }
}

/// The instant the command line launched the process: on Windows the
/// process creation time reported by the OS (`GetProcessTimes`), which
/// predates entering `main` by the runtime startup; on other platforms
/// a plain `main`-entry timestamp (the runtime startup is not
/// measurable portably there).
#[cfg(windows)]
pub fn process_start_instant() -> SystemTime {
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetProcessTimes(
            process: isize,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }

    let (mut creation, mut exit, mut kernel, mut user) = (
        FileTime { low: 0, high: 0 },
        FileTime { low: 0, high: 0 },
        FileTime { low: 0, high: 0 },
        FileTime { low: 0, high: 0 },
    );
    // `-1` is the `GetCurrentProcess` pseudo handle.
    let ok = unsafe { GetProcessTimes(-1, &mut creation, &mut exit, &mut kernel, &mut user) };
    if ok == 0 {
        return SystemTime::now();
    }
    // 100 ns ticks since 1601-01-01 UTC; convert to the UNIX epoch by
    // subtracting the 1601 → 1970 offset.
    let ticks = ((creation.high as u64) << 32) | creation.low as u64;
    let unix_secs = ticks / 10_000_000 - 11_644_473_600;
    let nanos = (ticks % 10_000_000) as u32 * 100;
    SystemTime::UNIX_EPOCH + Duration::new(unix_secs, nanos)
}

/// The `main`-entry fallback for platforms without a supported
/// process-creation-time API.
#[cfg(not(windows))]
pub fn process_start_instant() -> SystemTime {
    SystemTime::now()
}

/// Elapsed time since `start`, zero if the system clock moved
/// backwards in between.
pub fn since(start: SystemTime) -> Duration {
    start.elapsed().unwrap_or_default()
}

/// The frame-performance plugin: collects the frame statistics on
/// every actual frame render, but stays silent on all but the first
/// (reported with the pre-render split and the render duration) and
/// second frame after process start. The whole type only exists
/// under the `perf` feature, so without the feature nothing is
/// collected.
pub struct PerfPlugin {
    /// T0 of the reported durations: the process-start anchor set by
    /// the `app!` macro, or plugin creation if it never ran.
    start: SystemTime,
    /// The number of completed frame renders so far. `u64`: the app
    /// must survive soak tests of three weeks of continuous uptime
    /// (the key project deployment may run longer still), and the
    /// frame rate is whatever the app is configured for — 24 Hz idle
    /// windows, 60 Hz interactive ones, or unbounded in realtime
    /// mode — so the counter must never wrap.
    frames: u64,
    /// The monotonic instant the first render call began, for the
    /// render-duration split of the first-frame report.
    render_start: Option<Instant>,
    /// How long after process start the first render call began.
    before: Option<Duration>,
}

impl Default for PerfPlugin {
    fn default() -> Self {
        Self {
            start: process_start_anchor().unwrap_or_else(SystemTime::now),
            frames: 0,
            render_start: None,
            before: None,
        }
    }
}

impl PerfPlugin {
    /// Creates the frame-performance plugin.
    pub fn new() -> Self {
        Self::default()
    }
}

impl Plugin for PerfPlugin {
    fn name(&self) -> &str {
        "perf"
    }

    fn pre_render(&mut self) {
        // Record only the very first render call: how long after
        // process start it began, plus a monotonic marker for the
        // render duration measured on the matching post hook.
        if self.frames == 0 {
            self.before = Some(self.start.elapsed().unwrap_or_default());
            self.render_start = Some(Instant::now());
        }
    }

    fn post_render(&mut self) {
        // Count every frame; report only the first (with the
        // pre-render split) and the second one.
        self.frames += 1;
        match self.frames {
            1 => {
                let before = self.before.unwrap_or_default();
                let rendering = self
                    .render_start
                    .map(|t| t.elapsed())
                    .unwrap_or_default();
                println!(
                    "1st frame rendered in {:?} after process start \
                     ({:?} before render + {:?} rendering)",
                    self.start.elapsed().unwrap_or_default(),
                    before,
                    rendering
                );
            }
            2 => println!(
                "2nd frame rendered in {:?} after process start",
                self.start.elapsed().unwrap_or_default()
            ),
            _ => {}
        }
    }
}
