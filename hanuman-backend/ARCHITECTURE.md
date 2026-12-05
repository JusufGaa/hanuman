[English](ARCHITECTURE.md) | [简体中文](ARCHITECTURE_zh.md)

# hanuman-backend — Backend Summary

The wgpu rendering backend: geometry value types, the display list
interface, and the GPU context + render pass. The backend knows no
frame destinations — it accepts whatever wgpu surface target the
caller hands over, so it works standalone without any windowing
framework. See the workspace-level
[ARCHITECTURE.md](../ARCHITECTURE.md) for the full picture.

## The wgpu boundary (read first)

ALL wgpu API calls live here, including every wgpu 27 vs wgpu 30
divergence. The front crate (`hanuman`) only names wgpu types; it
must never call the API. Anything the front crate needs to *do* with
wgpu must be exposed as a backend function or method that
takes/returns wgpu types.

## Rendering stacks

Features `wgpu30` (also the crate default) and `wgpu27` (Windows 7);
exactly one must be enabled (compile-time `assert!` in `lib.rs`).
The front crate forwards exactly one per app flavor. Divergences
behind `#[cfg(feature = "wgpu27")]`:

| Point | wgpu 27 | wgpu 30 |
|---|---|---|
| `get_current_texture` | returns `Result` | returns `CurrentSurfaceTexture` enum |
| presentation | `frame.present()` | `queue.present(frame)` |
| `SurfaceConfiguration` | no `color_space` | `color_space` field |
| `RenderPassDescriptor` | no `multiview_mask` | `multiview_mask` field |

## renderer.rs

- `BaseTarget` (pub; deliberately not `Clone` — wgpu 30's `Surface`
  is not, so cross-thread delivery uses an
  `Arc<Mutex<Option<BaseTarget>>>` slot):
  - Fields `surface` / `device` / `queue` + private `config`;
    getset getters with the `get_` prefix (`get_surface`,
    `get_device`, `get_queue`, `get_format`), `config` exposed only
    via `get_format` (the front crate derives its clear color from
    it).
  - `new(surface, config, device, queue)`.
  - `resize(&mut self, width, height)` — max(1) + surface
    reconfigure.
  - `render(&self, clear_color: wgpu::Color)` — acquire → view →
    encoder → clear pass (`LoadOp::Clear`) → submit → present; the
    clear color comes from the caller's `Target` implementation.
    Actual scene rendering hooks into the marked spot inside the
    render pass.
- `Target` trait: `get_clear_color(&self) -> wgpu::Color`, default
  `BLACK`; `impl Target for BaseTarget {}` takes the default (base
  targets carry no explicit clear color). The front crate implements
  it for its `WindowTarget`.
- `Renderer`: only `instance: wgpu::Instance`.
  - `new()` applies the default engine restriction; `new_with_backends(backends)` selects arbitrary engines (`Backends::all()` = unrestricted). wgpu 27 takes the descriptor by reference, wgpu 30 by value.
  - On wgpu 30, Windows defaults to DX12 only — old Intel Vulkan
    drivers (`igvk64.dll` 27.20.100.9316) crash with
    `STATUS_ACCESS_VIOLATION` inside `request_device`;
    `WGPU_BACKEND` overrides via `Backends::from_env`. Other
    platforms keep all backends; wgpu 27 keeps `Instance::default()`.
  - `init_target(&self, surface_target, size) -> Result<BaseTarget,
    String>`: takes `&self`, so parallel initialization needs no
    lock. The caller supplies the wgpu surface target verbatim —
    windows and other destinations are not the backend's business.
    adapter → device (explicit minimal
    descriptor: no features, default limits, no experimental
    features — wgpu 30 has no `RequestDeviceOptions`,
    `DeviceDescriptor` IS the request) → surface config (Fifo,
    first format/alpha mode) → `BaseTarget`.
  - Knows nothing about colors — the clear color is the front
    crate's business.
- `wgpu_color(rgb, format)` (pub, exported): RGB888 → clear color
  per surface format; sRGB formats decode to linear on store, so the
  sRGB bytes are decoded first, otherwise the rendered background
  differs from the caller's background color and the first frames
  flicker.

## Other modules

- `display_list` — the drawing-ops interface (`OpReceiver` and
  companion types): how rendered content is described.
- `geometry` — value types; deliberately not re-exported (an
  implementation detail).

## Exports

```rust
pub use renderer::{BaseTarget, Renderer, Target, wgpu_color};
pub mod display_list;
```

## Verification

```console
cargo check -p hanuman-backend --all-targets
cargo check -p hanuman-backend --no-default-features --features wgpu27 --all-targets
cargo test -p hanuman-backend
```
