//! The per-window renderer of the tao stack: keys the
//! environment-independent wgpu render targets
//! ([`crate::renderer::WindowTarget`]) by tao window id.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

// The tao and wgpu facades: tao 0.37.3 + wgpu 30 with `default`/`dom`,
// tao 0.35.3 + wgpu 27 (Win7) with `default-win7`/`dom-win7`. They
// shadow the extern prelude names.
use crate::renderer::WindowTarget;
use crate::wgpu;
use crate::tao::window::{Window, WindowId};

/// The wgpu renderer: owns the GPU resources for every attached
/// window, keyed by the tao window id.
pub(crate) struct Renderer {
    instance: wgpu::Instance,
    render_targets: HashMap<WindowId, WindowTarget>,
}

/// Returns the inner size of the window in physical pixels as
/// `(width, height)`.
fn window_size(window: &Window) -> (u32, u32) {
    let size = window.inner_size();
    (size.width, size.height)
}

/// Converts an RGB888 `(r, g, b)` tuple (sRGB) into the wgpu clear
/// color that reproduces exactly those 8-bit values in the given
/// surface format.
///
/// The clear value semantics differ by format: non-sRGB formats store
/// the raw normalized components, while `*_SRGB` formats convert the
/// (linear) clear value to sRGB on store — so the sRGB bytes must be
/// decoded to linear first, otherwise the rendered background differs
/// from the OS window background and the first frames flicker.
#[inline]
pub(crate) fn wgpu_color(rgb: (u8, u8, u8), format: wgpu::TextureFormat) -> wgpu::Color {
    // The standard sRGB transfer function (IEC 61966-2-1).
    let srgb_to_linear = |c: f64| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    if format.is_srgb() {
        wgpu::Color {
            r: srgb_to_linear(f64::from(rgb.0) / 255.0),
            g: srgb_to_linear(f64::from(rgb.1) / 255.0),
            b: srgb_to_linear(f64::from(rgb.2) / 255.0),
            a: 1.0,
        }
    } else {
        wgpu::Color {
            r: f64::from(rgb.0) / 255.0,
            g: f64::from(rgb.1) / 255.0,
            b: f64::from(rgb.2) / 255.0,
            a: 1.0,
        }
    }
}

impl Renderer {
    /// Creates a renderer with an empty set of render targets.
    pub(crate) fn new() -> Self {
        // wgpu 30 stacks (`default`/`dom`): on Windows, default to
        // DX12 only. `Instance::default()` enables every backend, and
        // old Intel Vulkan drivers (e.g. `igvk64.dll` 27.20.100.9316)
        // crash with STATUS_ACCESS_VIOLATION inside `request_device`,
        // which surfaces as an `0xc0000005` process exit at startup.
        // DX12 is the stable default there; `WGPU_BACKEND` can still
        // override the choice via `Backends::from_env`. Other
        // platforms keep all backends, and the Win7 stacks (wgpu 27)
        // keep the plain `Instance::default()` they work with.
        #[cfg(not(any(feature = "default-win7", feature = "dom-win7")))]
        let instance = {
            let backends = if cfg!(windows) {
                wgpu::Backends::from_env().unwrap_or(wgpu::Backends::DX12)
            } else {
                wgpu::Backends::all()
            };
            wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                ..wgpu::InstanceDescriptor::new_without_display_handle()
            })
        };
        #[cfg(any(feature = "default-win7", feature = "dom-win7"))]
        let instance = wgpu::Instance::default();
        Self {
            instance,
            render_targets: HashMap::new(),
        }
    }

    /// Creates the GPU resources for a window and attaches them under
    /// the window's id. Must be called after the window is created;
    /// `background_color` (RGB888) is the color every frame is
    /// cleared with.
    pub(crate) async fn attach_window(
        &mut self,
        window: &Arc<Window>,
        background_color: (u8, u8, u8),
    ) -> Result<(), String> {
        let (width, height) = window_size(window);

        // `tao::window::Window` implements the raw-window-handle
        // traits (via tao's `rwh_06` feature), so an `Arc<Window>` is
        // directly accepted as a surface target. The `Arc` keeps the
        // surface `'static`.
        let surface = self
            .instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;

        let adapter = self
            .instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                // wgpu 30 additionally has `apply_limit_buckets`;
                // `..Default::default()` covers both stack versions.
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;

        // Both wgpu 27 and wgpu 30 take a single argument here.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| e.to_string())?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .first()
            .copied()
            .ok_or("the surface has no supported formats")?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: width.max(1),
            height: height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: capabilities.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            // wgpu 30 additionally has `color_space`; wgpu 27 does not.
            #[cfg(not(any(feature = "default-win7", feature = "dom-win7")))]
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);

        // The clear value must match the surface format, so the
        // RGB888 background color is converted here, where the format
        // is known.
        let clear_color = wgpu_color(background_color, format);
        let mut target = WindowTarget::new(surface, config, device, queue, clear_color);
        // 24 Hz is enough for the tao stack's mostly-static windows
        // and keeps GPU power use low.
        target.set_frame_rate(24u8);
        self.render_targets.insert(window.id(), target);
        Ok(())
    }

    /// The shortest frame interval among the attached windows.
    pub(crate) fn frame_interval(&self) -> Option<Duration> {
        self.render_targets.values().map(|target| target.frame_interval()).min()
    }

    /// Renders one frame for the window with the given id. Returns
    /// the deadline to wait for when the frame interval has not
    /// elapsed yet, so the caller can retry the redraw later.
    pub(crate) fn render(&mut self, window_id: WindowId) -> Option<Instant> {
        let target = self.render_targets.get_mut(&window_id)?;
        if let Some(deadline) = target.frame_deadline() {
            return Some(deadline);
        }
        target.render();
        None
    }

    /// Resizes the render target of the window with the given id.
    pub(crate) fn resize(&mut self, window_id: WindowId, width: u32, height: u32) {
        if let Some(target) = self.render_targets.get_mut(&window_id) {
            target.resize(width, height);
        }
    }
}
