//! Provides the `app!` macro.
//!
//! The three features are mutually exclusive and each provides its own
//! `App`. The `app!` macro dispatches on features at the expansion site
//! and calls the corresponding `App::new()` to build an App instance:
//!
//! ```ignore
//! let app = hanuman::app!();
//! ```

/// Builds an instance of the `App` for the current feature (calls its
/// `new` method).
///
/// Defaults to `default_app::App`; with the `dom` feature enabled, uses
/// `dom_app::App`; with `realtime-game` enabled, uses
/// `realtime_game_app::App`.
///
/// Features are evaluated at the expansion site (the caller's crate):
/// callers must define features with the same names and forward them,
/// e.g. `dom = ["hanuman/dom"]`.
#[macro_export]
macro_rules! app {
    () => {{
        #[cfg(not(any(feature = "dom", feature = "realtime-game")))]
        {
            $crate::default_app::App::new()
        }
        // Only when the `dom` feature is enabled does the DOM app get compiled.
        #[cfg(all(feature = "dom", not(feature = "realtime-game")))]
        {
            $crate::dom_app::App::new()
        }
        // Only when the `realtime-game` feature is enabled does the
        // realtime game app get compiled.
        #[cfg(all(feature = "realtime-game", not(feature = "dom")))]
        {
            $crate::realtime_game_app::App::new()
        }
    }};
}
