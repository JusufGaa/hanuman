//! Shows a single window and runs the event loop until it is closed
//! (closing only hides it; the loop exits once every window is
//! hidden).
//!
//! Run with:
//!
//! ```console
//! $ cargo run --example one_window
//! $ cargo run --example one_window --no-default-features --features default-win7
//! ```

use hanuman::app::{App, RunConfig};

fn main() {
    // The `app!` macro dispatches on features at the expansion site;
    // with the `default-win7` flavor it builds a `DefaultApp` on the
    // Windows 7 compatible stack (tao 0.35.3 + wgpu 27). The five app
    // flavors are mutually exclusive, so Win7 builds must pass
    // `--no-default-features`.
    hanuman::app!().run(RunConfig {
        background_color: (212, 208, 199),
        ..RunConfig::default()
    });
}
