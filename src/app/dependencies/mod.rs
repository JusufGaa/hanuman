//! The dependency-level apps: one per windowing dependency stack.
//!
//! They do not implement the `App` trait — composing them into a
//! feature-level app is the job of the `features` module.

/// Exists when a tao-based flavor is enabled (`default`, `dom`,
/// `default-win7` or `dom-win7`).
#[cfg(any(
    feature = "default",
    feature = "dom",
    feature = "default-win7",
    feature = "dom-win7"
))]
pub(crate) mod tao_app;
#[cfg(feature = "realtime-game")]
pub(crate) mod winit_app;
