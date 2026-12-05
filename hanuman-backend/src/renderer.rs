//! Environment-independent wgpu rendering state.
//!
//! This module only contains pure wgpu types and operations; the
//! backend knows nothing about windows — or about any other frame
//! destination: it accepts whatever wgpu surface target the caller
//! hands over, so the caller decides whether frames are presented to
//! a window, captured offscreen, written to a file, or anything else.
//! It works with any windowing framework (or without one at all).
//!
//! The render target split: the GPU state and the wgpu render pass
//! live here ([`BaseTarget`], created by [`Renderer::init_target`]),
//! while the frame timing and the clear color belong to the front
//! crate — throttling is a caller concern (it only needs a clock),
//! and the clear color comes from the caller's [`Target`]
//! implementation, passed into [`BaseTarget::render`]. The front
//! crate only describes wgpu types; the wgpu API calls all stay in
//! the backend.

use crate::perf;
use crate::wgpu;

/// The base wgpu rendering state: the GPU parts every kind of target
/// shares. Getters expose the fields the front crate's render target
/// reads on its render path (surface/device/queue) plus the surface
/// format, from which the front crate derives its clear color;
/// `config` stays private, used exclusively by [`BaseTarget::resize`].
///
/// Not `Clone`: wgpu 30's `Surface` is not `Clone` (wgpu 27's is).
/// Callers that need to move a freshly created target across threads
/// hand it over inside an `Arc<Mutex<Option<BaseTarget>>>` slot.
#[derive(getset::Getters)]
pub struct BaseTarget {
    #[getset(get = "pub with_prefix")]
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    #[getset(get = "pub with_prefix")]
    device: wgpu::Device,
    #[getset(get = "pub with_prefix")]
    queue: wgpu::Queue,
}

impl BaseTarget {
    /// Creates a base target from its GPU parts.
    pub fn new(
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

    /// The surface texture format. The front crate converts its
    /// background color into a clear color for this format (sRGB
    /// formats decode the color to linear on store).
    pub fn get_format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// Resizes the render target.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    /// Renders one frame, cleared with the given clear color. The
    /// caller supplies it from its [`Target`] implementation — the
    /// wgpu API calls stay in the backend, so the front crate only
    /// ever describes wgpu types.
    pub fn render(&self, clear_color: wgpu::Color) {
        // wgpu 27 (Win7 stack) returns a `Result`.
        #[cfg(feature = "wgpu27")]
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(e) => {
                eprintln!("failed to acquire the next swap chain texture: {e}");
                return;
            }
        };
        // wgpu 30 returns a dedicated enum instead of a `Result`.
        #[cfg(not(feature = "wgpu27"))]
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
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                // wgpu 30: the multiview mask (unused here).
                #[cfg(not(feature = "wgpu27"))]
                multiview_mask: None,
            });
            // Actual scene rendering goes here.
        }

        self.queue.submit([encoder.finish()]);
        // wgpu 30 moved presentation from `SurfaceTexture::present`
        // to `Queue::present`; wgpu 27 (Win7 stack) still uses the
        // texture method.
        #[cfg(not(feature = "wgpu27"))]
        self.queue.present(frame);
        #[cfg(feature = "wgpu27")]
        frame.present();
    }
}

/// Converts an RGB888 `(r, g, b)` tuple (sRGB) into the wgpu clear
/// color that reproduces exactly those 8-bit values in the given
/// surface format.
///
/// The clear value semantics differ by format: non-sRGB formats store
/// the raw normalized components, while `*_SRGB` formats convert the
/// (linear) clear value to sRGB on store — so the sRGB bytes must be
/// decoded to linear first, otherwise the rendered background differs
/// from the caller's background color and the first frames flicker.
///
/// Public because the front crate converts its window background
/// color with it (calling backend functions is fine; calling the
/// wgpu API directly is not).
#[inline]
pub fn wgpu_color(rgb: (u8, u8, u8), format: wgpu::TextureFormat) -> wgpu::Color {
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

/// A render target: something frames are rendered into. The clear
/// color decides the frame background; target kinds without an
/// explicit one render black.
pub trait Target {
    /// The color every frame is cleared with.
    fn get_clear_color(&self) -> wgpu::Color {
        wgpu::Color::BLACK
    }
}

/// Base targets carry no explicit clear color, so they take the
/// trait's black default.
impl Target for BaseTarget {}

/// The wgpu renderer: a GPU context for creating render targets. It
/// owns the wgpu `Instance` and turns caller-supplied surface targets
/// into initialized GPU targets ([`BaseTarget`]); it holds no
/// per-target state — targets are owned and timed by the caller,
/// which supplies the clear color when invoking [`BaseTarget::render`].
pub struct Renderer {
    instance: wgpu::Instance,
}

impl Renderer {
    /// Creates a renderer (an empty GPU context) with the default
    /// engine restriction: on Windows, wgpu 30 stacks are limited to
    /// DX12 only — `Instance::default()` enables every backend, and
    /// old Intel Vulkan drivers (e.g. `igvk64.dll` 27.20.100.9316)
    /// crash with STATUS_ACCESS_VIOLATION inside `request_device`,
    /// which surfaces as an `0xc0000005` process exit at startup.
    /// DX12 is the stable default there; `WGPU_BACKEND` can still
    /// override the choice via `Backends::from_env`. Other platforms
    /// keep all backends, and the Win7 stacks (wgpu 27) keep every
    /// backend. For a custom engine selection, use
    /// [`Renderer::new_with_backends`].
    pub fn new() -> Self {
        // The default engine restriction per stack.
        #[cfg(not(feature = "wgpu27"))]
        let backends = if cfg!(windows) {
            wgpu::Backends::from_env().unwrap_or(wgpu::Backends::DX12)
        } else {
            wgpu::Backends::all()
        };
        #[cfg(feature = "wgpu27")]
        let backends = wgpu::Backends::all();
        Self::new_with_backends(backends)
    }

    /// Creates a renderer (an empty GPU context) restricted to the
    /// given engines (wgpu backends); passing `wgpu::Backends::all()`
    /// is the unrestricted "every engine" counterpart of
    /// [`Renderer::new`].
    pub fn new_with_backends(backends: wgpu::Backends) -> Self {
        #[cfg(not(feature = "wgpu27"))]
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        // wgpu 27 takes the descriptor by reference.
        #[cfg(feature = "wgpu27")]
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends,
            ..Default::default()
        });
        Self { instance }
    }

    /// Creates the GPU resources for a render target and returns the
    /// ready-to-render target. The caller supplies the wgpu surface
    /// target verbatim — what backs it (a window, an offscreen
    /// surface, anything else) is entirely the caller's business, so
    /// the backend stays ignorant of frame destinations. The surface
    /// size `size` in physical pixels is supplied by the caller too
    /// (the backend cannot query it); the surface format comes back
    /// inside the target, so the caller can derive its clear color
    /// for it.
    ///
    /// Takes `&self`, so it can run on any thread — and on several
    /// threads in parallel — while the caller renders with the
    /// targets it already owns.
    pub async fn init_target(
        &self,
        // Passed verbatim to wgpu's `create_surface`; the
        // `Send + Sync + 'static` bounds are what the wgpu
        // `SurfaceTarget` conversion requires, so an owned wrapper
        // (e.g. an `Arc` of a window) keeps the surface `'static`.
        surface_target: impl Into<wgpu::SurfaceTarget<'static>> + Send + Sync + 'static,
        size: (u32, u32),
    ) -> Result<BaseTarget, String> {
        // With the `perf` feature, each stage reports its elapsed
        // duration to stderr on completion, attributing the
        // cold-start initialization cost; without it, all of this
        // compiles away.
        let _total = perf::Stage::new("init_target.total");
        let (width, height) = (size.0.max(1), size.1.max(1));

        let surface = self
            .instance
            .create_surface(surface_target)
            .map_err(|e| e.to_string())?;

        let adapter = {
            let _stage = perf::Stage::new("request_adapter");
            self.instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surface),
                    // wgpu 30 additionally has `apply_limit_buckets`;
                    // `..Default::default()` covers both stack versions.
                    ..Default::default()
                })
                .await
                .map_err(|e| e.to_string())?
        };

        // Request the device with the minimal option set, spelled out
        // explicitly instead of relying on `DeviceDescriptor::default()`:
        // - `required_features`: none at all — only a cleared surface is
        //   rendered, which needs no feature beyond the core.
        // - `required_limits`: the conservative all-backends defaults
        //   (guaranteed on every backend, well below adapter maximums).
        // - `experimental_features`: disabled.
        // wgpu 30 has no separate `RequestDeviceOptions` type —
        // `DeviceDescriptor` IS the request options, and it is the
        // single argument on both the wgpu 27 and wgpu 30 stacks.
        let (device, queue) = {
            let _stage = perf::Stage::new("request_device");
            let device_desc = wgpu::DeviceDescriptor {
                label: Some("hanuman-backend device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::default(),
                trace: wgpu::Trace::Off,
            };
            adapter
                .request_device(&device_desc)
                .await
                .map_err(|e| e.to_string())?
        };

        let _configure = perf::Stage::new("surface_configure");
        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .first()
            .copied()
            .ok_or("the surface has no supported formats")?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: capabilities.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            // wgpu 30 additionally has `color_space`; wgpu 27 does not.
            #[cfg(not(feature = "wgpu27"))]
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);
        drop(_configure);

        Ok(BaseTarget::new(surface, config, device, queue))
    }
}
