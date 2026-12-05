pub mod app;
pub mod macros;
pub mod plugin;
pub(crate) mod renderer;
#[cfg(feature = "perf")]
pub mod perf;
pub mod utils;

// Exactly one of the six app flavors must be enabled. Cargo features
// are additive and cannot express exclusivity, so this is enforced
// here at compile time.
const APP_FLAVORS: u32 = (cfg!(feature = "default") as u32)
    + (cfg!(feature = "dom") as u32)
    + (cfg!(feature = "default-win7") as u32)
    + (cfg!(feature = "dom-win7") as u32)
    + (cfg!(feature = "realtime-game") as u32)
    + (cfg!(feature = "realtime-game-with-webview") as u32);
const _: () = assert!(
    APP_FLAVORS == 1,
    "exactly one of the `default`, `dom`, `default-win7`, `dom-win7`, \
     `realtime-game` or `realtime-game-with-webview` features must be enabled"
);

// Crate-internal facades over the dependency stacks. All crate-internal
// code refers to the windowing and rendering stacks exclusively through
// `crate::tao`, `crate::winit` and `crate::wgpu`, never through the raw
// dependency names.
//
// The rendering stack (wgpu) matches the version forwarded to
// `hanuman-backend`, so the two crates' wgpu types unify.
//
// `default`/`dom` use tao 0.37.3; the Win7 flavors
// (`default-win7`/`dom-win7`) switch to the Windows 7 compatible
// stack (tao 0.35.3 + wgpu 27). `realtime-game-with-webview` uses
// winit 0.30 on Windows/macOS/iOS and tao 0.37.3 on Linux/Android.
// Each flavor activates only its own stack's dependencies, so only
// one stack is ever built.
#[cfg(any(
    feature = "default",
    feature = "dom",
    feature = "realtime-game",
    feature = "realtime-game-with-webview"
))]
pub(crate) use wgpu;
#[cfg(any(feature = "default-win7", feature = "dom-win7"))]
pub(crate) use wgpu_win7 as wgpu;

#[cfg(any(feature = "default", feature = "dom"))]
pub(crate) use tao;
#[cfg(any(feature = "default-win7", feature = "dom-win7"))]
pub(crate) use tao_win7 as tao;
#[cfg(all(
    feature = "realtime-game-with-webview",
    any(target_os = "linux", target_os = "android")
))]
pub(crate) use tao_webview as tao;

#[cfg(feature = "realtime-game")]
pub(crate) use winit;
#[cfg(all(
    feature = "realtime-game-with-webview",
    any(windows, target_os = "macos", target_os = "ios")
))]
pub(crate) use winit_webview as winit;
