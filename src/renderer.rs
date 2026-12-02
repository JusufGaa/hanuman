//! Environment-independent wgpu rendering state.
//!
//! This module only contains pure wgpu types and operations; anything
//! coupled to the windowing stack (tao) lives under
//! `app::dependencies::tao_app`.
//!
//! The render target is split into a three-layer inheritance chain,
//! emulated with composition plus `Deref`/`DerefMut`:
//! `WindowTarget: TimingTarget: BaseTarget`.

// The wgpu facade: wgpu 30 with `default`/`dom`, wgpu 27 (Win7) with
// `default-win7`/`dom-win7`. Shadows the extern prelude name.
use crate::wgpu;
use std::ops::{Deref, DerefMut};
use std::time::{Duration, Instant};

/// The base wgpu rendering state: the GPU parts every kind of target
/// shares.
pub(crate) struct BaseTarget {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl BaseTarget {
    /// Creates a base target from its GPU parts.
    pub(crate) fn new(
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        device: wgpu::Device,
        queue: wgpu::Queue,
    ) -> Self {
        Self {
            surface,
            config,
            device,
            queue,
        }
    }

    /// Resizes the render target.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }
}

/// The assumed frame rate (60 Hz) until the display's actual
/// refresh rate is known.
const DEFAULT_FRAME_RATE: u16 = 60;

/// A base target that also tracks render timing, emulating the
/// `TimingTarget: BaseTarget` inheritance link.
pub(crate) struct TimingTarget {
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
    /// Wraps a base target; both times start at now.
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

impl Deref for TimingTarget {
    type Target = BaseTarget;

    fn deref(&self) -> &BaseTarget {
        &self.base
    }
}

impl DerefMut for TimingTarget {
    fn deref_mut(&mut self) -> &mut BaseTarget {
        &mut self.base
    }
}

/// A timing target bound to one window, holding the window's clear
/// color and emulating the `WindowTarget: TimingTarget` inheritance
/// link.
pub(crate) struct WindowTarget {
    timing: TimingTarget,
    /// The color every frame is cleared with, matching the window
    /// background color.
    clear_color: wgpu::Color,
}

impl Deref for WindowTarget {
    type Target = TimingTarget;

    fn deref(&self) -> &TimingTarget {
        &self.timing
    }
}

impl DerefMut for WindowTarget {
    fn deref_mut(&mut self) -> &mut TimingTarget {
        &mut self.timing
    }
}

impl WindowTarget {
    /// Creates a window render target from its GPU parts and clear
    /// color.
    pub(crate) fn new(
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        device: wgpu::Device,
        queue: wgpu::Queue,
        clear_color: wgpu::Color,
    ) -> Self {
        Self {
            timing: TimingTarget::new(BaseTarget::new(surface, config, device, queue)),
            clear_color,
        }
    }

    /// Renders one frame and records the render timing.
    pub(crate) fn render(&mut self) {
        self.record_call();

        // wgpu 27 (Win7 stack) returns a `Result`.
        #[cfg(any(feature = "default-win7", feature = "dom-win7"))]
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(e) => {
                eprintln!("failed to acquire the next swap chain texture: {e}");
                return;
            }
        };
        // wgpu 30 returns a dedicated enum instead of a `Result`.
        #[cfg(not(any(feature = "default-win7", feature = "dom-win7")))]
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            other => {
                eprintln!("failed to acquire the next swap chain texture: {other:?}");
                return;
            }
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    // The depth slice of a 3D view (unused here).
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                // wgpu 30: the multiview mask (unused here).
                #[cfg(not(any(feature = "default-win7", feature = "dom-win7")))]
                multiview_mask: None,
            });
            // Actual scene rendering goes here.
        }

        self.queue.submit([encoder.finish()]);
        // wgpu 30 moved presentation from `SurfaceTexture::present`
        // to `Queue::present`; wgpu 27 (Win7 stack) still uses the
        // texture method.
        #[cfg(not(any(feature = "default-win7", feature = "dom-win7")))]
        self.queue.present(frame);
        #[cfg(any(feature = "default-win7", feature = "dom-win7"))]
        frame.present();
    }
}
