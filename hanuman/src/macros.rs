//! Provides the `app!` macro.
//!
//! The five app flavors are mutually exclusive and each provides its
//! own App. The `app!` macro dispatches on features at the expansion
//! site and calls the corresponding `App::default()` to build an App
//! instance:
//!
//! ```ignore
//! let app = hanuman::app!();
//! ```
//!
//! Under the additive `perf` feature the macro runs its share of the
//! instrumentation automatically: it anchors the process-start clock
//! (the macro is expected at the top of `main`) and times the app
//! construction itself. The backend stages (`request_adapter` /
//! `request_device` / `surface_configure`) report independently once
//! the feature is on.

/// Builds an instance of the App for the current feature (calls its
/// `default` method).
///
/// Mapping of the mutually exclusive features to the App types:
/// `default` → `DefaultApp`, `dom` → `DOMApp`, `default-win7` →
/// `DefaultApp` (Windows 7 stack), `dom-win7` → `DOMApp` (Windows 7
/// stack), `realtime-game` → `RealtimeGameApp`.
///
/// Features are evaluated at the expansion site (the caller's crate):
/// callers must define features with the same names and forward them,
/// e.g. `dom = ["hanuman/dom"]`,
/// `default-win7 = ["hanuman/default-win7"]`,
/// `perf = ["hanuman/perf"]`. Under `perf` the macro additionally
/// anchors the process-start clock and times the app construction.
#[macro_export]
macro_rules! app {
    () => {{
        // The `perf` share of the instrumentation, executed
        // automatically when the feature is on (and compiled away
        // otherwise): anchor the process-start clock at the top of
        // the expansion, before the app is built.
        #[cfg(feature = "perf")]
        $crate::perf::anchor_process_start();
        #[cfg(feature = "default")]
        {
            #[cfg(feature = "perf")]
            let _perf_stage = $crate::perf::Stage::new("app! construction");
            $crate::app::features::default_app::DefaultApp::default()
        }
        #[cfg(feature = "dom")]
        {
            #[cfg(feature = "perf")]
            let _perf_stage = $crate::perf::Stage::new("app! construction");
            $crate::app::features::dom_app::DOMApp::default()
        }
        #[cfg(feature = "default-win7")]
        {
            #[cfg(feature = "perf")]
            let _perf_stage = $crate::perf::Stage::new("app! construction");
            $crate::app::features::default_app::DefaultApp::default()
        }
        #[cfg(feature = "dom-win7")]
        {
            #[cfg(feature = "perf")]
            let _perf_stage = $crate::perf::Stage::new("app! construction");
            $crate::app::features::dom_app::DOMApp::default()
        }
        #[cfg(feature = "realtime-game")]
        {
            #[cfg(feature = "perf")]
            let _perf_stage = $crate::perf::Stage::new("app! construction");
            $crate::app::features::realtime_game_app::RealtimeGameApp::default()
        }
    }};
}
