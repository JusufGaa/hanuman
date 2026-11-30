pub mod macros;

#[cfg(feature = "default")]
pub mod default_app;
#[cfg(feature = "dom")]
pub mod dom_app;
#[cfg(feature = "realtime-game")]
pub mod realtime_game_app;
