[English](ARCHITECTURE.md) | [简体中文](ARCHITECTURE_zh.md)

# Architecture Summary

> Snapshot of the design after the render-target composition
> refactor. Read this before touching the renderer or the app layer.

## Workspace

| Crate | Role |
|---|---|
| `hanuman` | Front crate: windowing stacks, app layer, window-facing render targets, frame timing |
| `hanuman-backend` | wgpu backend: geometry types, display list, GPU context and the wgpu render pass |

## The one rule that shapes everything

**The front crate only *describes* wgpu types — it never calls the
wgpu API.**

- Allowed in `hanuman`: naming wgpu types in fields and signatures
  (e.g. `wgpu::Color`), passing such values around, and calling
  backend functions that take/return them.
- Not allowed: any wgpu function or method call
  (`get_current_texture`, `begin_render_pass`, `present`,
  `format.is_srgb`, …).
- All wgpu API calls — and every wgpu 27 vs wgpu 30 `#[cfg]`
  divergence — live in `hanuman-backend`.

## App flavors (strictly mutually exclusive)

Exactly one of six flavors must be enabled. Cargo features are
additive and cannot express exclusivity, so a compile-time `assert!`
in `hanuman/src/lib.rs` enforces it:

| Flavor | Windowing stack | Rendering stack |
|---|---|---|
| `default`, `dom` | tao 0.37.3 | wgpu 30 |
| `default-win7`, `dom-win7` | tao 0.35.3 (Windows 7) | wgpu 27 |
| `realtime-game` | winit 0.30 | wgpu 30 |
| `realtime-game-with-webview` | winit 0.30 on Windows/macOS/iOS, tao 0.37.3 on Linux/Android | wgpu 30 |

Each flavor forwards the matching stack feature to
`hanuman-backend` and activates the front crate's own optional
dependencies. Both crates refer to the stacks through internal
facades (`crate::wgpu`, `crate::tao`, `crate::winit`), never the raw
dependency names, so the two crates' wgpu versions always unify.

## Render target composition chain

```text
BaseTarget            (backend)  surface + config + device + queue
  └─ TimingTarget     (front)    base + frame grid
                                 (frame_interval / frame_deadline / record_call)
      └─ WindowTarget (front)    timing + clear_color: wgpu::Color
```

- The `Target` trait (backend) provides
  `get_clear_color(&self) -> wgpu::Color`, defaulting to `BLACK`.
  `BaseTarget` takes the default (`impl Target for BaseTarget {}`);
  `WindowTarget` overrides it with its own field (orphan rule: a
  foreign trait implemented for a local type).
- `BaseTarget::render(&self, clear_color)` runs one frame
  (acquire → view → encoder → clear pass → submit → present); the
  clear color is supplied by the caller's `Target` implementation.
- `wgpu_color(rgb, format)` (backend, exported): converts an RGB888
  background color into a clear color for the surface format — sRGB
  formats decode to linear on store, so the sRGB bytes are decoded
  first, otherwise the rendered background flickers.
- The front `WindowTarget::render()` is a pass-through:
  `timing.base.render(Target::get_clear_color(self))`.
- `resize` (max(1) + surface reconfigure) is a `BaseTarget` method;
  `config` stays private, used exclusively by it.

## Renderer: a stateless GPU context

`Renderer` owns only the wgpu `Instance`:

- wgpu 30 stacks default to DX12 only on Windows — old Intel Vulkan
  drivers crash with `STATUS_ACCESS_VIOLATION` inside
  `request_device`; `WGPU_BACKEND` can override via
  `Backends::from_env`. Other platforms keep all backends; the wgpu
  27 (Win7) stacks keep `Instance::default()`.
- `init_target(&self, surface_target, size) -> Result<BaseTarget,
  String>` takes `&self`, so GPU initialization needs no lock and
  can run on several worker threads in parallel, never contending
  with the event loop.
- The caller supplies the wgpu surface target verbatim — the backend
  knows nothing about windows or any other frame destination;
  adapter → device (minimal explicit
  descriptor) → surface configuration (Fifo) → `BaseTarget`.
- It knows nothing about colors — the clear color is the front
  crate's business.

## Throttling is the caller's concern

- `TimingTarget` (front, pure `std::time`): the frame grid is
  reconstructed from the greatest whole number of elapsed frame
  intervals; `frame_deadline()` reports when an early call must come
  back; `set_frame_rate(0)` keeps the current interval.
- The event loop computes `ControlFlow::WaitUntil` from the minimum
  `frame_interval` across all targets; realtime mode polls instead.

## Window/GPU init parallelism (tao stacks)

- The window is created and shown immediately; `spawn_gpu_init` runs
  `init_target` on a worker thread — the event loop is never blocked.
- The result crosses threads as
  `TaoEvent::GpuReady { window_id, base: Arc<Mutex<Option<BaseTarget>>> }`
  — a slot, because `BaseTarget` is not `Clone` (wgpu 30's `Surface`
  is not; wgpu 27's is) while `TaoEvent` must stay `Clone`
  (`EventLoopWindowTarget::clone` requires it; tauri-runtime-wry
  pattern).
- On `GpuReady`: take the target out of the slot →
  `WindowTarget::new(base, background_color)` → `set_frame_rate(24)`
  → resize to the current window size → request redraw.

## Render path (per frame, tao stacks)

```text
RedrawRequested → frame_deadline in the future? ── yes → WaitUntil(deadline)
                  └─ no → record_call() → pre_render() → render() → post_render()
```

Hooks (`RunConfig::pre_render` / `post_render`,
`RenderHook = Arc<dyn Fn() + Send + Sync>`) fire on the actual render
path only; throttle-skipped invocations invoke no hook.

## Key decisions and their reasons

- wgpu 30 has no `RequestDeviceOptions` — `DeviceDescriptor` IS the
  request options on both stacks; the device is requested with an
  explicit minimal descriptor (no features, default limits).
- The backend never sees window objects: raw handles only, so it
  works standalone without any windowing framework.
- Windows 7 support: dedicated stack below the versions Rust dropped
  (tao 0.35.3 + wgpu 27, rustc ≤ 1.77), hence edition 2021.
- `set_background_color` matches the clear color conversion on the
  OS side; alpha is ignored on Windows where tao repaints the
  background itself.

## Examples

`examples/one_window.rs` measures process start → first/second frame
using the per-render hooks; the first frame is split into
before-render and render duration (`FirstFrame` state shared between
the `pre_render` and `post_render` hooks).

## Verification

```console
cargo check --workspace --all-targets
cargo check -p hanuman --no-default-features --features default-win7 --all-targets
cargo test --workspace
```
