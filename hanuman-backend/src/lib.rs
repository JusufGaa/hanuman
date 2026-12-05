//! The rendering backend: geometry value types, the display list
//! interface and the wgpu renderer.
//!
//! The backend knows nothing about windows or any other frame
//! destination: it accepts whatever wgpu surface target the caller
//! hands over, so it can be used standalone without any windowing
//! framework. Window creation, event loops and everything
//! desktop-related live in the front crate (`hanuman`).
//!
//! Public interface:
//! - [`display_list`]: the drawing-ops interface (`OpReceiver` and
//!   its companion types) — the way rendered content is described.
//! - [`Renderer`]: the GPU context that turns caller-supplied wgpu
//!   surface targets into initialized render targets
//!   ([`BaseTarget`]), which the caller owns, times and renders.
//!
//! The geometry value types are an implementation detail of the
//! backend and are deliberately not re-exported.

pub mod display_list;
mod geometry;
pub(crate) mod perf;
mod renderer;

pub use renderer::{BaseTarget, Renderer, Target, wgpu_color};

// The wgpu facade: wgpu 30 with `wgpu30`, wgpu 27 with `wgpu27`.
// All crate-internal code refers to the rendering stack exclusively
// through `crate::wgpu`, never through the raw dependency names.
#[cfg(not(feature = "wgpu27"))]
pub(crate) use wgpu;
#[cfg(feature = "wgpu27")]
pub(crate) use wgpu_win7 as wgpu;

// Exactly one of the two rendering stacks must be enabled. Cargo
// features are additive and cannot express exclusivity, so this is
// enforced here at compile time.
const RENDER_STACKS: u32 =
    (cfg!(feature = "wgpu30") as u32) + (cfg!(feature = "wgpu27") as u32);
const _: () = assert!(
    RENDER_STACKS == 1,
    "exactly one of the `wgpu30` or `wgpu27` features must be enabled"
);
