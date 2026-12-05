[English](ARCHITECTURE.md) | [简体中文](ARCHITECTURE_zh.md)

# hanuman — Front Crate Summary

The front crate owns everything window-facing: the windowing stacks,
the app layer, the per-window render targets and the frame timing.
See the workspace-level [ARCHITECTURE.md](../ARCHITECTURE.md) for the
full picture.

## The wgpu boundary (read first)

`hanuman` depends on wgpu **only as a type vocabulary**: fields and
signatures may name `wgpu::Color` etc., but no wgpu function or
method may be called anywhere in this crate. Every wgpu API call —
and every wgpu 27 vs wgpu 30 divergence — lives in
`hanuman-backend`. Backend functions may be called freely
(`BaseTarget::render`, `wgpu_color`, `BaseTarget::get_format`, …);
wgpu functions may not.

The facade in `src/lib.rs` (`pub(crate) use wgpu;` /
`pub(crate) use wgpu_win7 as wgpu;`) selects the stack matching the
active flavor, so the types unify with the backend's. Each flavor
activates `dep:wgpu` (wgpu 30) or `dep:wgpu-win7` (wgpu 27,
Windows-only alias) alongside the matching backend feature.

## Module map

- `src/renderer.rs` — window-facing targets and hooks:
  - `TimingTarget { base: BaseTarget, .. }` — the backend's GPU
    state plus the frame grid: `frame_interval()`,
    `frame_deadline()` (when an early call must come back),
    `record_call()` (advances by whole elapsed frames),
    `set_frame_rate` (0 keeps the current interval; default 60 Hz).
  - `WindowTarget { timing, clear_color: wgpu::Color }` — implements
    the backend's `Target` trait: `get_clear_color` overrides the
    black default (foreign trait + local type is orphan-rule-legal).
    `new(base, background_color)` converts the RGB888 background via
    the backend's `wgpu_color(base.get_format())`. `render()` is a
    pass-through: `timing.base.render(Target::get_clear_color(self))`
    — no wgpu API calls here.
  - `RenderHook = Arc<dyn Fn() + Send + Sync>` — per-render hooks.
- `src/app/` — the app layer:
  - `RunConfig { realtime, background_color, pre_render, post_render }`.
  - The `app!()` macro dispatches on features to one of six mutually
    exclusive flavors (compile-time `assert!` in `lib.rs`).
  - `dependencies/tao_app/` — tao stacks (`default`, `dom`,
    `default-win7`, `dom-win7`).
  - `dependencies/winit_app/` — `realtime-game`; does not touch the
    renderer.

## tao_app event loop

- `TaoEvent` (must stay `Clone` — `EventLoopWindowTarget::clone`
  requires it): `CreateWindow`, `HideWindow(WindowId)`,
  `GpuReady { window_id, base: Arc<Mutex<Option<BaseTarget>>> }`
  (a slot: `BaseTarget` is not `Clone` on wgpu 30), `Exit`.
- Window pool: `Arc<Mutex<Vec<Arc<Window>>>>` (tauri pattern); a
  shared clone of the `EventLoopWindowTarget` lets windows be built
  mid-run without holding the loop.
- GPU initialization runs on worker threads (`spawn_gpu_init`,
  `Renderer::init_target` takes `&self` — no lock); the event loop is
  never blocked.
- Per-window state: one map `HashMap<WindowId, WindowTarget>`.
- Control flow: realtime → `Poll`; otherwise
  `WaitUntil(min frame_interval across targets)`.
- Render path on `RedrawRequested`: `frame_deadline` gate →
  `record_call()` → `pre_render()` → `render()` → `post_render()`.
  Skipped (throttled) invocations invoke no hook.
- `GpuReady`: take the target out of the slot →
  `WindowTarget::new(base, background_color)` → `set_frame_rate(24)`
  → resize to the current size → request redraw.
- Windows are only hidden on close; the loop exits once every window
  is hidden.

## Examples

`examples/one_window.rs` measures process start → first/second frame
with the per-render hooks; the first frame is split into
before-render and render duration (`FirstFrame` state shared between
the `pre_render` and `post_render` hooks).

## Verification

```console
cargo check -p hanuman --all-targets
cargo check -p hanuman --no-default-features --features default-win7 --all-targets
cargo test -p hanuman
```
