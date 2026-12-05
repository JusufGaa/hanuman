//! The builder for the tao app.

use std::ops::Deref;
use std::sync::{Arc, Mutex};

use crate::app::RunConfig;
use crate::plugin::Plugin;
use crate::tao::event_loop::{EventLoopBuilder, EventLoopWindowTarget};
use crate::wgpu;
use hanuman_backend::Renderer;

use super::{TaoApp, TaoEvent};

/// Builder for [`TaoApp`]: a named construction site with everything
/// defaulted (`TaoAppBuilder::default().build()` needs no arguments).
/// The tao version is fixed by the compiled flavor and the run
/// configuration enters through [`TaoApp::run`]; the wgpu backends
/// are the one settable option.
pub(crate) struct TaoAppBuilder {
    /// The wgpu backends the renderer may use; `None` keeps the
    /// per-stack defaults of [`Renderer::new`].
    wgpu_backends: Option<wgpu::Backends>,
}

/// The default wgpu backends per compiled flavor/platform: the
/// primary backend of the platform — DX12 on Windows, Metal on the
/// Apple platforms, Vulkan elsewhere. The Windows 7 flavors
/// (`default-win7`/`dom-win7`, the wgpu 27 stack) keep `None`: DX12
/// does not exist on Windows 7, so they use the unrestricted default.
fn default_wgpu_backends() -> Option<wgpu::Backends> {
    if cfg!(any(feature = "default-win7", feature = "dom-win7")) {
        None
    } else if cfg!(windows) {
        Some(wgpu::Backends::DX12)
    } else if cfg!(any(target_os = "macos", target_os = "ios")) {
        Some(wgpu::Backends::METAL)
    } else {
        Some(wgpu::Backends::VULKAN)
    }
}

/// The tao version the app is built against: a fixed value per
/// compiled flavor, not a settable option — (0, 35, 3) for the
/// Windows 7 flavors (`default-win7`/`dom-win7`, the tao-win7
/// 0.35.3 stack), (0, 37, 3) for every other flavor.
fn compiled_tao_version() -> (usize, usize, usize) {
    if cfg!(any(feature = "default-win7", feature = "dom-win7")) {
        (0, 35, 3)
    } else {
        (0, 37, 3)
    }
}

impl Default for TaoAppBuilder {
    fn default() -> Self {
        Self {
            wgpu_backends: default_wgpu_backends(),
        }
    }
}

impl TaoAppBuilder {
    /// Sets the wgpu backends the renderer may use. `Some` restricts
    /// the renderer to exactly these engines; `None` keeps the
    /// per-stack defaults of [`Renderer::new`] (every backend, with
    /// the `WGPU_BACKEND` environment override on the wgpu 30
    /// Windows stacks).
    pub(crate) fn wgpu_backends(mut self, wgpu_backends: Option<wgpu::Backends>) -> Self {
        self.wgpu_backends = wgpu_backends;
        self
    }

    /// Builds the app. The renderer is created with the backend
    /// defaults (a custom renderer would become another builder
    /// setter when a need shows up).
    pub(crate) fn build(self) -> TaoApp {
        // `EventLoop::new` only exists for `EventLoop<()>` in both
        // tao 0.35.3 and 0.37.3; a typed user event needs the builder.
        let event_loop = EventLoopBuilder::<TaoEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        // `EventLoopWindowTarget: Clone` (requires `T: Clone`), so it
        // can be cloned out of the event loop and shared via `Arc`,
        // exactly like tauri-runtime-wry does.
        let window_target = Arc::new(event_loop.deref().clone());
        TaoApp {
            tao_version: compiled_tao_version(),
            event_loop: Some(event_loop),
            proxy,
            window_target,
            window_pool: Arc::new(Mutex::new(Vec::new())),
            // Explicit backends when set; the per-stack defaults
            // otherwise (including the `WGPU_BACKEND` env override).
            renderer: Some(Arc::new(match self.wgpu_backends {
                Some(backends) => Renderer::new_with_backends(backends),
                None => Renderer::new(),
            })),
            // Placeholder until `run` applies the real configuration.
            config: RunConfig::default(),
            plugins: Arc::new(Mutex::new(Vec::new())),
        }
    }
}
