//! The feature-level apps: each one composes a dependency-level app.
//!
//! - `default_app` and `dom_app` compose a tao app (each exists in a
//!   regular and a Windows 7 flavor).
//! - `realtime_game_app` composes a winit app.

#[cfg(any(feature = "default", feature = "default-win7"))]
pub mod default_app;
#[cfg(any(feature = "dom", feature = "dom-win7"))]
pub mod dom_app;
#[cfg(feature = "realtime-game")]
pub mod realtime_game_app;
