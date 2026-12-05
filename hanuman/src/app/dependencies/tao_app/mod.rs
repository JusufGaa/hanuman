//! The app based on the tao stack.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Instant,
};

// The tao facade: tao 0.37.3 with `default`/`dom`, tao 0.35.3 (Win7)
// with `default-win7`/`dom-win7`. Shadows the extern prelude name.
use crate::tao;
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopProxy, EventLoopWindowTarget},
    window::{WindowBuilder, WindowId},
};

use crate::app::RunConfig;
use crate::plugin::Plugin;
use crate::renderer::WindowTarget;
use hanuman_backend::{BaseTarget, Renderer};

/// The user events driving the tao event loop.
///
/// Everything that is not a plain OS event is expressed as one of
/// these messages and handled serially inside the event handler, so
/// the window pool needs no locks on the event loop thread itself.
#[derive(Clone)]
pub(crate) enum TaoEvent {
    /// Create a window and push it into the window pool.
    CreateWindow,
    /// Hide the window with the given id.
    HideWindow(WindowId),
    /// The GPU initialization for the window with the given id has
    /// finished on its worker thread; the slot holds the
    /// ready-to-render GPU target for the event loop to take (a slot
    /// because `BaseTarget` is not `Clone`, while `TaoEvent` must be
    /// — the cloned event loop window target requires it).
    GpuReady {
        window_id: WindowId,
        base: Arc<Mutex<Option<BaseTarget>>>,
    },
    /// Exit the event loop.
    Exit,
}

pub(crate) struct TaoApp {
    /// The tao version the app is built against, as (major, minor, patch).
    tao_version: (usize, usize, usize),
    /// The tao event loop. `Option` because `EventLoop::run`
    /// consumes it, while the public `App::run` trait method only
    /// receives `&mut self`; the loop is taken out at run time and,
    /// since `run` diverges, never put back.
    event_loop: Option<EventLoop<TaoEvent>>,
    /// The proxy used to send [`TaoEvent`]s into the event loop. It is
    /// `Send + Clone`, so clones can be shared with other threads.
    proxy: EventLoopProxy<TaoEvent>,
    /// A shared clone of the event loop window target, mirroring
    /// tauri-runtime-wry (`Arc::new(event_loop.deref().clone())`).
    /// It is what `WindowBuilder::build` needs, so windows can be
    /// created without holding the event loop itself. It is `!Send`,
    /// hence this must stay on the event loop (main) thread.
    window_target: Arc<EventLoopWindowTarget<TaoEvent>>,
    /// The pool of windows created by this app. Named `window_pool`
    /// rather than `windows` to avoid confusion with the Windows OS.
    /// Windows are wrapped in `Arc` so the GPU context can attach a
    /// `'static` surface to them via their raw window handles. Shared
    /// with the event handler closure via `Arc<Mutex>`, so it stays
    /// owned by `self` even after `run` hands over the loop.
    window_pool: Arc<Mutex<Vec<Arc<tao::window::Window>>>>,
    /// The backend GPU context creating every window's render target.
    /// Shared in `Arc` (no lock needed: `init_target` takes `&self`,
    /// so GPU initialization can run on several worker threads in
    /// parallel). `Option` because, like the event loop, it is moved
    /// into the `run` closure and never put back (`run` diverges).
    renderer: Option<Arc<Renderer>>,
    /// The run configuration: the background color is applied when
    /// windows are created (`create_window` and the mid-run creation
    /// event), the realtime flag drives the event loop control flow.
    config: RunConfig,
    /// The registered plugins, shared with the event handler closure
    /// via `Arc<Mutex>` like the window pool: their per-frame hooks
    /// fire from the event handler around every actual frame render.
    plugins: Arc<Mutex<Vec<Box<dyn Plugin>>>>,
}

/// Hides the window with the given id and exits the loop once every
/// window in the pool is hidden.
fn hide_and_maybe_exit(
    window_pool: &Mutex<Vec<Arc<tao::window::Window>>>,
    window_id: WindowId,
    control_flow: &mut ControlFlow,
) {
    let mut window_pool = window_pool.lock().unwrap();
    // Closing a window only hides it, never exits.
    if let Some(window) = window_pool
        .iter_mut()
        .find(|window| window.id() == window_id)
    {
        window.set_visible(false);
    }
    // Exit only when every window is hidden.
    if window_pool.iter().all(|window| !window.is_visible()) {
        *control_flow = ControlFlow::Exit;
    }
}

/// Starts the GPU initialization for a window on a worker thread so
/// it runs in parallel with the event loop and with the other windows'
/// initializations: the window is created and shown immediately, and
/// the backend GPU context (`init_target` takes `&self`, so no lock
/// is needed) builds the adapter/device/surface off-thread. The
/// result comes back as a [`TaoEvent::GpuReady`].
fn spawn_gpu_init(
    renderer: &Arc<Renderer>,
    proxy: &EventLoopProxy<TaoEvent>,
    window: Arc<tao::window::Window>,
) {
    let renderer = renderer.clone();
    let proxy = proxy.clone();
    std::thread::spawn(move || {
        let size = window.inner_size();
        let result =
            pollster::block_on(renderer.init_target(window.clone(), (size.width, size.height)));
        match result {
            Ok(base) => {
                let slot = Arc::new(Mutex::new(Some(base)));
                proxy
                    .send_event(TaoEvent::GpuReady {
                        window_id: window.id(),
                        base: slot,
                    })
                    .ok();
            }
            Err(e) => eprintln!("failed to attach the renderer to a window: {e}"),
        }
    });
}

mod builder;

pub(crate) use builder::TaoAppBuilder;

impl TaoApp {
    /// Returns a builder for the app.
    pub(crate) fn builder() -> TaoAppBuilder {
        TaoAppBuilder::default()
    }

    /// Creates a window and pushes it into the window pool. Must be
    /// called on the event loop (main) thread; to create windows from
    /// other threads while the loop is running, use
    /// [`TaoApp::request_window`] instead.
    pub(crate) fn create_window(&self) {
        let window = Arc::new(
            WindowBuilder::new()
                .with_title("Hanuman")
                .build(&self.window_target)
                .unwrap(),
        );
        // Match the renderer clear color (the backend's
        // `wgpu_color`). Alpha is ignored on Windows, where tao
        // repaints the background itself.
        let (r, g, b) = self.config.background_color;
        window.set_background_color(Some((r, g, b, 255)));
        self.window_pool.lock().unwrap().push(window);
    }

    /// Requests the creation of a window while the event loop is
    /// running by sending a [`TaoEvent`]. Safe to call from any
    /// thread; the window is built inside the event handler, on the
    /// event loop thread, and pushed into the window pool.
    pub(crate) fn request_window(&self) {
        self.proxy.send_event(TaoEvent::CreateWindow).ok();
    }

    /// Hides the window with the given id by sending a [`TaoEvent`]
    /// into the event loop. Safe to call from any thread.
    pub(crate) fn hide_window(&self, window_id: WindowId) {
        self.proxy.send_event(TaoEvent::HideWindow(window_id)).ok();
    }

    /// Exits the event loop by sending a [`TaoEvent`]. Safe to call
    /// from any thread.
    pub(crate) fn exit(&self) {
        self.proxy.send_event(TaoEvent::Exit).ok();
    }

    /// Returns a clone of the proxy, to be shared with other threads.
    pub(crate) fn proxy(&self) -> EventLoopProxy<TaoEvent> {
        self.proxy.clone()
    }

    /// Returns a clone of the shared window pool.
    pub(crate) fn window_pool(&self) -> Arc<Mutex<Vec<Arc<tao::window::Window>>>> {
        self.window_pool.clone()
    }

    /// Takes ownership of a plugin: invokes its `setup` once and
    /// stores it. Its per-frame hooks then fire from the event
    /// handler around every actual frame render. Must be called
    /// before `run`.
    pub(crate) fn use_plugin(&mut self, mut plugin: Box<dyn Plugin>) {
        plugin.setup();
        self.plugins.lock().unwrap().push(plugin);
    }

    /// Applies the run configuration, shows one window and runs the
    /// tao event loop. The configuration is fixed from here on: a
    /// running app takes no config changes.
    ///
    /// Hijacks the calling thread and never returns. The window pool
    /// stays owned by `self` and is shared with the event handler
    /// closure via `Arc<Mutex>` (tauri's design), so `self` remains
    /// usable as a window handle throughout.
    ///
    /// Deliberately uses `run` (diverging, no exit code) instead of
    /// `run_return`: the latter is unavailable on macOS, and this app
    /// must stay cross-platform — Windows 7 compatibility is handled
    /// separately via the `default-win7`/`dom-win7` flavors, not by
    /// dropping macOS.
    pub(crate) fn run(&mut self, config: RunConfig) {
        // The configuration is fixed before the first window is
        // created (its background color reads it).
        self.config = config;
        // Show one window, then enter the event loop.
        self.create_window();
        let window_pool = self.window_pool.clone();
        // `RunConfig` is `Clone`, so a clone goes into the event
        // handler closure; the rest of `self` stays usable.
        let config = self.config.clone();
        // The plugins are shared with the closure the same way as the
        // window pool: their per-frame hooks fire from the event
        // handler.
        let plugins = self.plugins.clone();
        // A proxy clone goes into the closure so mid-run window
        // creation can spawn GPU initialization from the event loop.
        let proxy = self.proxy.clone();
        // `EventLoop::run` takes the loop by value, so it is moved out
        // of the `Option` here. The rest of `self` (proxy, window
        // target, window pool) stays usable.
        let event_loop = self
            .event_loop
            .take()
            .expect("the tao event loop is already running");
        // Like the event loop, the renderer is moved into the closure
        // and never put back (`run` diverges).
        let renderer = self
            .renderer
            .take()
            .expect("the renderer is already running");
        // The window render targets live here, keyed by tao window id
        // (target id indirection is gone: the front crate owns its
        // targets). Filled by `GpuReady` as each window's GPU
        // initialization completes.
        let mut window_targets: HashMap<WindowId, WindowTarget> = HashMap::new();
        // Start the GPU initialization for the windows created before
        // the loop started (e.g. via `create_window`) on worker
        // threads — the loop starts immediately and each window
        // starts rendering as soon as its `GpuReady` arrives.
        for window in window_pool.lock().unwrap().iter().cloned() {
            spawn_gpu_init(&renderer, &self.proxy, window);
        }
        event_loop.run(
            move |event, target: &EventLoopWindowTarget<TaoEvent>, control_flow| {
                // Realtime mode keeps polling; otherwise wake up at
                // the next frame boundary of the attached targets.
                *control_flow = if config.realtime {
                    ControlFlow::Poll
                } else if let Some(interval) = window_targets
                    .values()
                    .map(WindowTarget::frame_interval)
                    .min()
                {
                    ControlFlow::WaitUntil(Instant::now() + interval)
                } else {
                    ControlFlow::Wait
                };
                match event {
                    Event::WindowEvent { window_id, event, .. } => match event {
                        WindowEvent::CloseRequested => {
                            hide_and_maybe_exit(&window_pool, window_id, control_flow)
                        }
                        // Recreate the wgpu surface configuration so the
                        // swap chain matches the new window size.
                        WindowEvent::Resized(size) => {
                            if let Some(window_target) = window_targets.get_mut(&window_id) {
                                window_target.resize(size.width, size.height);
                            }
                            // Redraw immediately with the resized
                            // surface instead of waiting for the
                            // next frame boundary.
                            if let Some(window) = window_pool
                                .lock()
                                .unwrap()
                                .iter()
                                .find(|window| window.id() == window_id)
                            {
                                window.request_redraw();
                            }
                        }
                        _ => {}
                    },
                    Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                        for window in window_pool.lock().unwrap().iter() {
                            window.request_redraw();
                        }
                    }
                    // In tao the redraw event is top-level (winit 0.30
                    // style `WindowEvent::RedrawRequested` does not
                    // exist in either supported tao version).
                    Event::RedrawRequested(window_id) => {
                        if let Some(window_target) = window_targets.get_mut(&window_id) {
                            if let Some(deadline) = window_target.frame_deadline() {
                                // Not due yet: come back on the
                                // frame grid instead of rendering.
                                *control_flow = ControlFlow::WaitUntil(deadline);
                            } else {
                                // The per-render hooks fire on the
                                // actual render path only (skipped
                                // throttle invocations don't count).
                                window_target.record_call();
                                if let Some(pre) = &config.pre_render {
                                    pre();
                                }
                                // The plugin hooks fire under the
                                // same conditions as the `RunConfig`
                                // render hooks.
                                for plugin in plugins.lock().unwrap().iter_mut() {
                                    plugin.pre_render();
                                }
                                window_target.render();
                                if let Some(post) = &config.post_render {
                                    post();
                                }
                                for plugin in plugins.lock().unwrap().iter_mut() {
                                    plugin.post_render();
                                }
                            }
                        }
                    }
                    Event::UserEvent(TaoEvent::CreateWindow) => {
                        // The event loop target is exactly what
                        // `WindowBuilder::build` needs, so windows can
                        // be created mid-run on this thread.
                        let window = Arc::new(WindowBuilder::new().build(target).unwrap());
                        // Match the renderer clear color (the backend's
                        // `wgpu_color`).
                        let (r, g, b) = config.background_color;
                        window.set_background_color(Some((r, g, b, 255)));
                        // GPU initialization runs on a worker thread —
                        // the event loop is not blocked.
                        spawn_gpu_init(&renderer, &proxy, window.clone());
                        window_pool.lock().unwrap().push(window);
                    }
                    Event::UserEvent(TaoEvent::GpuReady { window_id, base }) => {
                        // Take the target out of the slot: `GpuReady`
                        // fires exactly once per window.
                        let base = base.lock().unwrap().take().expect(
                            "the GpuReady event must not be delivered twice",
                        );
                        // 24 Hz is enough for mostly-static windows
                        // and keeps GPU power use low. The window
                        // background color becomes the surface's
                        // clear color (converted per surface format).
                        let mut window_target =
                            WindowTarget::new(base, config.background_color);
                        window_target.set_frame_rate(24u8);
                        // The window may have been resized while the
                        // GPU was initializing: size the surface to
                        // the current size, then start rendering.
                        if let Some(window) = window_pool
                            .lock()
                            .unwrap()
                            .iter()
                            .find(|window| window.id() == window_id)
                        {
                            let size = window.inner_size();
                            window_target.resize(size.width, size.height);
                            window_targets.insert(window_id, window_target);
                            window.request_redraw();
                        }
                    }
                    Event::UserEvent(TaoEvent::HideWindow(window_id)) => {
                        hide_and_maybe_exit(&window_pool, window_id, control_flow)
                    }
                    Event::UserEvent(TaoEvent::Exit) => {
                        *control_flow = ControlFlow::Exit;
                    }
                    _ => {}
                }
            },
        );
    }
}
