[English](ARCHITECTURE.md) | [简体中文](ARCHITECTURE_zh.md)

# hanuman — 前置 crate 总结

前置 crate 拥有所有面向窗口的部分：窗口栈、app 层、每窗口的渲染目标与帧计时。
全局视角见 [ARCHITECTURE.md](../ARCHITECTURE.md)。

## wgpu 边界（先读这段）

`hanuman` 对 wgpu 的依赖**仅限于类型词汇**：字段和签名里可以出现 `wgpu::Color` 等，但本 crate 任何地方都不得调用 wgpu 的函数或方法。所有 wgpu API 调用——以及全部 wgpu 27 与 wgpu 30 的分叉——都在 `hanuman-backend` 里。backend 的函数可以随便调（`BaseTarget::render`、`wgpu_color`、`BaseTarget::get_format`……）；wgpu 的函数不行。

`src/lib.rs` 里的 facade（`pub(crate) use wgpu;` / `pub(crate) use wgpu_win7 as wgpu;`）按当前 flavor 选出匹配的栈，使类型与 backend 统一。每个 flavor 在转发 backend feature 的同时激活 `dep:wgpu`（wgpu 30）或 `dep:wgpu-win7`（wgpu 27，仅 Windows 别名）。

## 模块地图

- `src/renderer.rs` — 面向窗口的渲染目标与钩子：
  - `TimingTarget { base: BaseTarget, .. }` — backend 的 GPU 状态 + 帧网格：`frame_interval()`、`frame_deadline()`（过早调用应返回的时刻）、`record_call()`（按完整流逝的帧数推进）、`set_frame_rate`（0 保持当前间隔；默认 60 Hz）。
  - `WindowTarget { timing, clear_color: wgpu::Color }` — 实现 backend 的 `Target` trait：`get_clear_color` 覆盖默认黑色（为本地类型实现外部 trait，孤儿规则允许）。`new(base, background_color)` 经 backend 的 `wgpu_color(base.get_format())` 换算 RGB888 背景色。`render()` 是透传：`timing.base.render(Target::get_clear_color(self))`——这里没有任何 wgpu API 调用。
  - `RenderHook = Arc<dyn Fn() + Send + Sync>` — per-render 钩子。
- `src/app/` — app 层：
  - `RunConfig { realtime, background_color, pre_render, post_render }`。
  - `app!()` 宏按 feature 展开到六个严格互斥的 flavor 之一（`lib.rs` 里的编译期 `assert!` 强制）。
  - `dependencies/tao_app/` — tao 栈（`default`、`dom`、`default-win7`、`dom-win7`）。
  - `dependencies/winit_app/` — `realtime-game`；不接触 renderer。

## tao_app 事件循环

- `TaoEvent`（必须保持 `Clone`——`EventLoopWindowTarget::clone` 需要）：`CreateWindow`、`HideWindow(WindowId)`、`GpuReady { window_id, base: Arc<Mutex<Option<BaseTarget>>> }`（槽：wgpu 30 上 `BaseTarget` 不是 `Clone`）、`Exit`。
- 窗口池：`Arc<Mutex<Vec<Arc<Window>>>>`（tauri 模式）；共享的 `EventLoopWindowTarget` 克隆让窗口可以在运行中途构建而不持有事件循环本身。
- GPU 初始化在工作线程上进行（`spawn_gpu_init`，`Renderer::init_target` 接收 `&self`——无需加锁）；事件循环永不被阻塞。
- 每窗口状态：一张表 `HashMap<WindowId, WindowTarget>`。
- 控制流：realtime → `Poll`；否则 `WaitUntil(所有目标 frame_interval 的最小值)`。
- `RedrawRequested` 上的渲染路径：`frame_deadline` 闸门 → `record_call()` → `pre_render()` → `render()` → `post_render()`。被节流跳过的调用不触发钩子。
- `GpuReady`：从槽中取出目标 → `WindowTarget::new(base, background_color)` → `set_frame_rate(24)` → 按当前尺寸 resize → 请求重绘。
- 关闭窗口只是隐藏；所有窗口都隐藏后循环才退出。

## 示例

`examples/one_window.rs` 用 per-render 钩子测量进程启动 → 第一/第二帧的耗时；第一帧拆分为"渲染前"与"渲染中"两段（`FirstFrame` 状态由 `pre_render` 与 `post_render` 钩子共享）。

## 验证

```console
cargo check -p hanuman --all-targets
cargo check -p hanuman --no-default-features --features default-win7 --all-targets
cargo test -p hanuman
```
