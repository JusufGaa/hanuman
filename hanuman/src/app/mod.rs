//! The app module: provides the common `App` trait, the
//! dependency-level apps (`dependencies`) and the feature-level apps
//! (`features`).

use crate::plugin::Plugin;
use crate::renderer::RenderHook;

// Each windowing type only exists when its stack is built. The
// placeholders keep the trait's getter signatures well-formed in
// every flavor; implementors override the getter for their stack.
#[cfg(any(
    feature = "default",
    feature = "dom",
    feature = "default-win7",
    feature = "dom-win7",
    all(
        feature = "realtime-game-with-webview",
        any(target_os = "linux", target_os = "android")
    )
))]
use dependencies::tao_app::TaoApp;
#[cfg(not(any(
    feature = "default",
    feature = "dom",
    feature = "default-win7",
    feature = "dom-win7",
    all(
        feature = "realtime-game-with-webview",
        any(target_os = "linux", target_os = "android")
    )
)))]
type TaoApp = ();

#[cfg(any(
    feature = "realtime-game",
    all(
        feature = "realtime-game-with-webview",
        any(windows, target_os = "macos", target_os = "ios")
    )
))]
use dependencies::winit_app::WinitApp;
#[cfg(not(any(
    feature = "realtime-game",
    all(
        feature = "realtime-game-with-webview",
        any(windows, target_os = "macos", target_os = "ios")
    )
)))]
type WinitApp = ();

/// The internal `AppInternal` trait, only visible inside the crate.
///
/// `App` inherits it, so every feature-specific App also implements
/// it. It carries the crate-internal API that must not leak into the
/// crate's public interface.
pub(crate) trait AppInternal {
    /// Whether this app is backed by the winit windowing stack.
    fn is_winit(&self) -> bool;

    /// Whether this app is backed by the tao windowing stack.
    fn is_tao(&self) -> bool;

    /// Borrows the tao app when this app is backed by tao.
    #[inline]
    fn try_get_tao_app(&self) -> Option<&TaoApp> {
        None
    }

    /// Borrows the winit app when this app is backed by winit.
    #[inline]
    fn try_get_winit_app(&self) -> Option<&WinitApp> {
        None
    }
}

/// The common `App` trait implemented by every feature-level App.
///
/// It inherits the `Default` trait (so an App is built with
/// `App::default()` rather than an inherent `new`), the crate-internal
/// `AppInternal` trait, and additionally requires a `run` method and a
/// `use` method.
/// The run configuration for an [`App`].
///
/// Built with `RunConfig::default()` (event-driven, CPU friendly) or
/// a struct literal for custom settings.
#[derive(Clone)]
pub struct RunConfig {
    /// Realtime mode: the event loop never sleeps, so the scene can
    /// be rendered continuously (games, animations). Off by default,
    /// which pauses the loop whenever no events are available.
    pub realtime: bool,
    /// The background color as an RGB888 `(r, g, b)` tuple. Used both
    /// as the OS window background (alpha is ignored on Windows) and
    /// as the wgpu clear color. Defaults to white.
    pub background_color: (u8, u8, u8),
    /// Invoked right before each actual frame render. Render
    /// invocations skipped by the frame-interval throttle invoke no
    /// hook. Currently honored by the tao stacks (`default`, `dom`
    /// and their Windows 7 flavors).
    pub pre_render: Option<RenderHook>,
    /// Invoked right after each actual frame render completed, under
    /// the same conditions as [`RunConfig::pre_render`].
    pub post_render: Option<RenderHook>,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            realtime: false,
            background_color: (255, 255, 255),
            pre_render: None,
            post_render: None,
        }
    }
}

pub trait App: AppInternal + Default {
    /// Runs the app with the given [`RunConfig`].
    fn run(&mut self, config: RunConfig);

    /// Takes ownership of a plugin: its [`Plugin::setup`] fires once
    /// at registration (before the run), its per-frame hooks fire
    /// around every actual frame render while the app runs.
    fn r#use(&mut self, plugin: Box<dyn Plugin>);
}

// The dependency-level apps are crate-internal building blocks; only
// the feature-level apps are part of the public interface.
pub(crate) mod dependencies;
pub mod features;
