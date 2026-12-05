//! The plugin interface.

/// A plugin: a unit of behavior the App takes ownership of through
/// `App::use`. `setup` fires once at registration, before the run;
/// the per-frame hooks fire around every actual frame render — the
/// same conditions as the `RunConfig` render hooks (invocations
/// skipped by the frame-interval throttle count for nothing).
pub trait Plugin {
    /// The plugin's name, for diagnostics.
    fn name(&self) -> &str;

    /// Called once when the plugin is registered on the app
    /// (`App::use`), before the app runs.
    fn setup(&mut self) {}

    /// Invoked right before each actual frame render.
    fn pre_render(&mut self) {}

    /// Invoked right after each actual frame render completed.
    fn post_render(&mut self) {}
}
