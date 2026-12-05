//! Shows a single window and runs the event loop until it is closed
//! (closing only hides it; the loop exits once every window is
//! hidden).
//!
//! Under the `perf` feature it registers the perf plugin: the frame
//! statistics are collected on every actual frame render, but only
//! the first frame (broken down into the time before the first
//! render call and the render duration itself) and the second frame
//! after process start are reported. Without the feature nothing is
//! collected and nothing is printed.
//!
//! Run with:
//!
//! ```console
//! $ cargo run -p hanuman --release --features perf --example one_window
//! $ cargo run -p hanuman --no-default-features --features default-win7,perf --example one_window
//! ```

use hanuman::app::{App, RunConfig};

fn main() {
    // The `app!` macro dispatches on features at the expansion site;
    // with the `default-win7` flavor it builds a `DefaultApp` on the
    // Windows 7 compatible stack (tao 0.35.3 + wgpu 27). The six app
    // flavors are mutually exclusive, so Win7 builds must pass
    // `--no-default-features`. Under the `perf` feature it also
    // anchors the process-start clock right here, at the top of
    // `main` — the anchor the perf plugin reports against.
    let mut app = hanuman::app!();
    #[cfg(feature = "perf")]
    app.r#use(Box::new(hanuman::perf::PerfPlugin::new()));
    app.run(RunConfig {
        background_color: (212, 208, 199),
        ..RunConfig::default()
    });
}
