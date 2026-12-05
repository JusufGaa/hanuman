//! Optional cold-start instrumentation, enabled by the `perf`
//! feature: an additive feature, composable with any rendering stack
//! (`wgpu30` / `wgpu27`), off by default. Each timed stage reports
//! its elapsed duration to stderr when it ends, e.g.:
//!
//! ```text
//! [perf] request_adapter            12.34ms
//! ```
//!
//! The stage guards live here; the instrumented call sites stay in
//! place (`Renderer::init_target`), untouched without the feature.

/// Times one named stage, reporting the elapsed duration when the
/// value is dropped. Without the `perf` feature this is an empty
/// struct with an inlined no-op constructor, so the instrumented call
/// sites compile to (almost) nothing.
pub struct Stage;

impl Stage {
    /// Starts timing a stage with the given name.
    #[cfg(feature = "perf")]
    #[inline]
    pub fn new(name: &'static str) -> StageGuard {
        StageGuard {
            name,
            start: std::time::Instant::now(),
        }
    }

    /// Starts timing a stage with the given name (no-op).
    #[cfg(not(feature = "perf"))]
    #[inline]
    pub fn new(_name: &'static str) -> Stage {
        Stage
    }
}

/// The live stage timing; reports to stderr on drop.
#[cfg(feature = "perf")]
pub struct StageGuard {
    name: &'static str,
    start: std::time::Instant,
}

#[cfg(feature = "perf")]
impl Drop for StageGuard {
    fn drop(&mut self) {
        eprintln!("[perf] {:<24} {:?}", self.name, self.start.elapsed());
    }
}
