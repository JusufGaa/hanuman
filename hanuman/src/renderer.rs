//! Window-side render targets and per-render hooks.
//!
//! The front crate owns the window-facing render targets as a
//! composition chain: [`TimingTarget`] wraps the backend's GPU state
//! ([`BaseTarget`]) with the frame timing (throttling is this layer's
//! concern — it only needs a clock), and [`WindowTarget`] adds the
//! surface's clear color on top. The backend's [`Target`] trait
//! abstracts over target kinds; its `get_clear_color` defaults to
//! black, and [`WindowTarget`] overrides it with its own (the orphan
//! rule allows implementing a foreign trait for this crate's local
//! type); the value feeds [`BaseTarget::render`]. The wgpu API calls
//! all live in the backend: this crate only describes wgpu types
//! (field and signature types like `wgpu::Color`), it never calls
//! into the API. The crate's wgpu facade (`crate::wgpu`) matches the
//! version forwarded to `hanuman-backend`, so the backend's wgpu
//! types unify with the ones used here.

use crate::wgpu;
use hanuman_backend::{BaseTarget, Target, wgpu_color};
use std::time::{Duration, Instant};

/// A per-render hook, invoked around each actual frame render with
/// no arguments. Shared in an `Arc` so hooks are cheap to store and
/// invoke on the render path.
pub type RenderHook = std::sync::Arc<dyn Fn() + Send + Sync + 'static>;

/// The assumed frame rate (60 Hz) until the display's actual
/// refresh rate is known.
const DEFAULT_FRAME_RATE: u16 = 60;

/// The window-facing half of a render target: the backend's GPU
/// parts plus the frame timing (throttling is this layer's concern —
/// it only needs a clock).
pub(crate) struct TimingTarget {
    /// The GPU parts every kind of target shares.
    base: BaseTarget,
    /// The instant the previous frame's render was invoked.
    last_call_time: Instant,
    /// The time of the frame being processed, reconstructed on the
    /// frame grid: a call can land between two frames, so only the
    /// last fully elapsed frame is counted.
    frame_time: Instant,
    /// The interval between two consecutive frames.
    frame_interval: Duration,
}

impl TimingTarget {
    /// Wraps a base target with fresh timing; both times start at now.
    pub(crate) fn new(base: BaseTarget) -> Self {
        let now = Instant::now();
        let mut target = Self {
            base,
            last_call_time: now,
            frame_time: now,
            frame_interval: Duration::ZERO,
        };
        target.set_frame_rate(DEFAULT_FRAME_RATE);
        target
    }

    /// The interval between two consecutive frames.
    pub(crate) fn frame_interval(&self) -> Duration {
        self.frame_interval
    }

    /// Sets the frame rate in Hz; `u8` and `u16` values are both
    /// accepted. The frame interval is derived as `1 / fps`, and a
    /// zero rate leaves the current interval unchanged.
    pub(crate) fn set_frame_rate(&mut self, fps: impl Into<u16>) {
        let fps = fps.into();
        if fps != 0 {
            self.frame_interval = Duration::from_secs_f64(1.0 / f64::from(fps));
        }
    }

    /// The instant the next frame becomes ready, if the current one
    /// is still too early.
    pub(crate) fn frame_deadline(&self) -> Option<Instant> {
        let due = self.frame_time + self.frame_interval;
        (due > Instant::now()).then_some(due)
    }

    /// Records a render invocation: `last_call_time` becomes `now`,
    /// while `frame_time` advances by the greatest whole number of
    /// frame intervals that fit between its previous value and now.
    pub(crate) fn record_call(&mut self) {
        let now = Instant::now();
        self.last_call_time = now;
        if self.frame_interval.is_zero() {
            self.frame_time = now;
            return;
        }
        let elapsed = now.saturating_duration_since(self.frame_time);
        let frames = elapsed.as_nanos() / self.frame_interval.as_nanos();
        self.frame_time += self.frame_interval * frames.min(u32::MAX as u128) as u32;
    }
}

/// A render target bound to one window surface: the backend's GPU
/// state and frame timing (via [`TimingTarget`]) plus the clear
/// color the frames are rendered with.
pub(crate) struct WindowTarget {
    timing: TimingTarget,
    /// The color every frame is cleared with, matching the window
    /// background color.
    clear_color: wgpu::Color,
}

impl Target for WindowTarget {
    fn get_clear_color(&self) -> wgpu::Color {
        self.clear_color
    }
}

impl WindowTarget {
    /// Wraps a freshly created GPU target with fresh timing and the
    /// window background color (RGB888) converted into the surface
    /// format's clear color.
    pub(crate) fn new(base: BaseTarget, background_color: (u8, u8, u8)) -> Self {
        let clear_color = wgpu_color(background_color, base.get_format());
        Self {
            timing: TimingTarget::new(base),
            clear_color,
        }
    }

    /// Sets the frame rate in Hz; a zero rate leaves the current
    /// interval unchanged.
    pub(crate) fn set_frame_rate(&mut self, fps: impl Into<u16>) {
        self.timing.set_frame_rate(fps);
    }

    /// The interval between two consecutive frames.
    pub(crate) fn frame_interval(&self) -> Duration {
        self.timing.frame_interval()
    }

    /// The instant the next frame becomes ready, if the current one
    /// is still too early.
    pub(crate) fn frame_deadline(&self) -> Option<Instant> {
        self.timing.frame_deadline()
    }

    /// Records a render invocation on the frame grid.
    pub(crate) fn record_call(&mut self) {
        self.timing.record_call();
    }

    /// Resizes the render target.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.timing.base.resize(width, height);
    }

    /// Renders one frame, cleared with this target's clear color.
    /// The wgpu API calls live in the backend's [`BaseTarget::render`];
    /// this pass-through only supplies the clear color from the
    /// [`Target`] implementation.
    pub(crate) fn render(&self) {
        self.timing.base.render(Target::get_clear_color(self));
    }
}
