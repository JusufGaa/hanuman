//! The dependency-level apps: one per windowing dependency stack.
//!
//! They do not implement the `App` trait — composing them into a
//! feature-level app is the job of the `features` module.

/// Exists when a tao-based flavor is enabled (`default`, `dom`,
/// `default-win7`, `dom-win7`, or `realtime-game-with-webview` on
/// Linux/Android, where that flavor uses tao).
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
pub(crate) mod tao_app;
/// Exists for `realtime-game` and for `realtime-game-with-webview` on
/// Windows/macOS/iOS, where winit is the windowing stack.
#[cfg(any(
    feature = "realtime-game",
    all(
        feature = "realtime-game-with-webview",
        any(windows, target_os = "macos", target_os = "ios")
    )
))]
pub(crate) mod winit_app;
