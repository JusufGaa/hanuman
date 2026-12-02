//! The app module: provides the common `App` trait, the
//! dependency-level apps (`dependencies`) and the feature-level apps
//! (`features`).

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
#[derive(Clone, Copy, Debug)]
pub struct RunConfig {
    /// Realtime mode: the event loop never sleeps, so the scene can
    /// be rendered continuously (games, animations). Off by default,
    /// which pauses the loop whenever no events are available.
    pub realtime: bool,
    /// The background color as an RGB888 `(r, g, b)` tuple. Used both
    /// as the OS window background (alpha is ignored on Windows) and
    /// as the wgpu clear color. Defaults to white.
    pub background_color: (u8, u8, u8),
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            realtime: false,
            background_color: (255, 255, 255),
        }
    }
}

pub trait App: AppInternal + Default {
    /// Runs the app with the given [`RunConfig`].
    fn run(&mut self, config: RunConfig);

    /// Uses the app.
    fn r#use(&mut self);
}

// The dependency-level apps are crate-internal building blocks; only
// the feature-level apps are part of the public interface.
pub(crate) mod dependencies;
pub mod features;
