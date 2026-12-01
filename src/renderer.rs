//! Environment-independent wgpu rendering state.
//!
//! This module only contains pure wgpu types and operations; anything
//! coupled to the windowing stack (tao) lives under
//! `app::dependencies::tao_app`.

// The wgpu facade: wgpu 30 with `default`/`dom`, wgpu 27 (Win7) with
// `default-win7`/`dom-win7`. Shadows the extern prelude name.
use crate::wgpu;

/// The wgpu rendering state for a single window.
pub(crate) struct RenderTarget {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// The color every frame is cleared with, matching the window
    /// background color.
    clear_color: wgpu::Color,
}

impl RenderTarget {
    /// Creates a render target from its GPU parts.
    pub(crate) fn new(
        surface: wgpu::Surface<'static>,
        config: wgpu::SurfaceConfiguration,
        device: wgpu::Device,
        queue: wgpu::Queue,
        clear_color: wgpu::Color,
    ) -> Self {
        Self {
            surface,
            config,
            device,
            queue,
            clear_color,
        }
    }

    /// Renders one frame.
    pub(crate) fn render(&mut self) {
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

    /// Resizes the render target.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.device, &self.config);
    }
}
