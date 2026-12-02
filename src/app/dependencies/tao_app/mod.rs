//! The app based on the tao stack.

pub(crate) mod renderer;

use std::{
    ops::Deref,
    sync::{Arc, Mutex},
    time::Instant,
};

// The tao facade: tao 0.37.3 with `default`/`dom`, tao 0.35.3 (Win7)
// with `default-win7`/`dom-win7`. Shadows the extern prelude name.
use crate::tao;
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{
        ControlFlow, EventLoop, EventLoopProxy, EventLoopBuilder, EventLoopWindowTarget,
    },
    window::{WindowBuilder, WindowId},
};

use crate::app::RunConfig;

use renderer::Renderer;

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
    /// Windows are wrapped in `Arc` so the renderer can attach a
    /// `'static` wgpu surface to them. Shared with the event handler
    /// closure via `Arc<Mutex>`, so it stays owned by `self` even
    /// after `run` hands over the loop.
    window_pool: Arc<Mutex<Vec<Arc<tao::window::Window>>>>,
    /// The wgpu renderer backing every window in the pool. `Option`
    /// because, like the event loop, it is moved into the `run`
    /// closure and never put back (`run` diverges).
    renderer: Option<Renderer>,
    /// The run configuration: the background color is applied when
    /// windows are created (`create_window` and the mid-run creation
    /// event), the realtime flag drives the event loop control flow.
    config: RunConfig,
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

impl TaoApp {
    /// Creates a tao app instance. The three values describe the tao
    /// version the app is built against (major, minor, patch).
    pub(crate) fn new(major: usize, minor: usize, patch: usize) -> Self {
        // `EventLoop::new` only exists for `EventLoop<()>` in both
        // tao 0.35.3 and 0.37.3; a typed user event needs the builder.
        let event_loop = EventLoopBuilder::<TaoEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();
        // `EventLoopWindowTarget: Clone` (requires `T: Clone`), so it
        // can be cloned out of the event loop and shared via `Arc`,
        // exactly like tauri-runtime-wry does.
        let window_target = Arc::new(event_loop.deref().clone());
        Self {
            tao_version: (major, minor, patch),
            event_loop: Some(event_loop),
            proxy,
            window_target,
            window_pool: Arc::new(Mutex::new(Vec::new())),
            renderer: Some(Renderer::new()),
            config: RunConfig::default(),
        }
    }

    /// Sets the run configuration, read by `create_window` (the
    /// background color) and `run` (the realtime flag). Must be
    /// called before the windows are created to affect their
    /// background color.
    pub(crate) fn set_config(&mut self, config: RunConfig) {
        self.config = config;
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
        // Match the renderer clear color (`renderer.rs`). Alpha is
        // ignored on Windows, where tao repaints the background itself.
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

    /// Runs the tao event loop.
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
    pub(crate) fn run(&mut self) {
        let window_pool = self.window_pool.clone();
        // `RunConfig` is `Copy`, so it can be cloned into the event
        // handler closure; the rest of `self` stays usable.
        let config = self.config;
        // `EventLoop::run` takes the loop by value, so it is moved out
        // of the `Option` here. The rest of `self` (proxy, window
        // target, window pool) stays usable.
        let event_loop = self
            .event_loop
            .take()
            .expect("the tao event loop is already running");
        // Like the event loop, the renderer is moved into the closure
        // and never put back (`run` diverges).
        let mut renderer = self
            .renderer
            .take()
            .expect("the renderer is already running");
        // Attach render targets for windows created before the loop
        // started (e.g. via `create_window`).
        for window in window_pool.lock().unwrap().iter() {
            if let Err(e) =
                pollster::block_on(renderer.attach_window(window, config.background_color))
            {
                eprintln!("failed to attach the renderer to a window: {e}");
            }
        }
        event_loop.run(
            move |event, target: &EventLoopWindowTarget<TaoEvent>, control_flow| {
                // Realtime mode keeps polling; otherwise wake up at
                // the next frame boundary of the attached windows.
                *control_flow = if config.realtime {
                    ControlFlow::Poll
                } else if let Some(interval) = renderer.frame_interval() {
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
                            renderer.resize(window_id, size.width, size.height);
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
                        if let Some(deadline) = renderer.render(window_id) {
                            *control_flow = ControlFlow::WaitUntil(deadline);
                        }
                    }
                    Event::UserEvent(TaoEvent::CreateWindow) => {
                        // The event loop target is exactly what
                        // `WindowBuilder::build` needs, so windows can
                        // be created mid-run on this thread.
                        let window = Arc::new(WindowBuilder::new().build(target).unwrap());
                        // Match the renderer clear color (`renderer.rs`).
                        let (r, g, b) = config.background_color;
                        window.set_background_color(Some((r, g, b, 255)));
                        if let Err(e) = pollster::block_on(
                            renderer.attach_window(&window, config.background_color),
                        ) {
                            eprintln!("failed to attach the renderer to a window: {e}");
                        }
                        window_pool.lock().unwrap().push(window);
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
