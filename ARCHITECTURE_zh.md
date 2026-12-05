[English](ARCHITECTURE.md) | [简体中文](ARCHITECTURE_zh.md)

# 架构总结

> 渲染目标组合链重构完成后的设计快照。改动 renderer 或 app 层之前请先读这份文档。

## Workspace

| Crate | 职责 |
|---|---|
| `hanuman` | 前置 crate：窗口栈、app 层、面向窗口的渲染目标、帧计时 |
| `hanuman-backend` | wgpu 后端：几何类型、display list、GPU 上下文与 wgpu 渲染通道 |

## 贯穿全局的一条规则

**前置 crate 只"描述" wgpu 类型——绝不调用 wgpu API。**

- `hanuman` 中允许：在字段和签名里出现 wgpu 类型（如 `wgpu::Color`）、传递这类值、调用接收/返回它们的 backend 函数。
- 不允许：任何 wgpu 函数或方法调用（`get_current_texture`、`begin_render_pass`、`present`、`format.is_srgb`……）。
- 所有 wgpu API 调用——以及全部 wgpu 27 与 wgpu 30 的 `#[cfg]` 分叉——都在 `hanuman-backend` 里。

## App flavor（严格互斥）

六个 flavor 必须恰好启用一个。Cargo feature 只能叠加、无法表达互斥，所以由 `hanuman/src/lib.rs` 里的编译期 `assert!` 强制：

| Flavor | 窗口栈 | 渲染栈 |
|---|---|---|
| `default`、`dom` | tao 0.37.3 | wgpu 30 |
| `default-win7`、`dom-win7` | tao 0.35.3（Windows 7） | wgpu 27 |
| `realtime-game` | winit 0.30 | wgpu 30 |
| `realtime-game-with-webview` | Windows/macOS/iOS 用 winit 0.30，Linux/Android 用 tao 0.37.3 | wgpu 30 |

每个 flavor 向 `hanuman-backend` 转发对应的栈 feature，并激活前置 crate 自己的可选依赖。两个 crate 都通过内部 facade（`crate::wgpu`、`crate::tao`、`crate::winit`）引用栈，绝不直接用原始依赖名，因此两边的 wgpu 版本始终统一。

## 渲染目标组合链

```text
BaseTarget            (backend)  surface + config + device + queue
  └─ TimingTarget     (front)    base + 帧网格
                                 (frame_interval / frame_deadline / record_call)
      └─ WindowTarget (front)    timing + clear_color: wgpu::Color
```

- `Target` trait（backend）提供 `get_clear_color(&self) -> wgpu::Color`，默认 `BLACK`。
  `BaseTarget` 直接采用默认（`impl Target for BaseTarget {}`）；`WindowTarget` 用自己的字段覆盖（孤儿规则：为本地类型实现外部 trait）。
- `BaseTarget::render(&self, clear_color)` 渲染一帧（获取 → view → encoder → 清屏 pass → submit → present）；清除色由调用方的 `Target` 实现提供。
- `wgpu_color(rgb, format)`（backend，已导出）：把 RGB888 背景色换算成该 surface format 的清除色——sRGB 格式在存储时会把（线性）值转回 sRGB，所以必须先把 sRGB 字节解码到线性，否则渲染背景与调用方设置的背景色不一致、首帧会闪烁。
- 前置 crate 的 `WindowTarget::render()` 只是透传：`timing.base.render(Target::get_clear_color(self))`。
- `resize`（max(1) + surface 重新 configure）是 `BaseTarget` 的方法；`config` 保持私有，仅供它使用。

## Renderer：无状态的 GPU 上下文

`Renderer` 只持有 wgpu `Instance`：

- wgpu 30 栈在 Windows 上默认只用 DX12——旧 Intel Vulkan 驱动会在 `request_device` 内以 `STATUS_ACCESS_VIOLATION` 崩溃；可用 `WGPU_BACKEND` 经 `Backends::from_env` 覆盖。其他平台保留全部后端；wgpu 27（Win7）栈维持 `Instance::default()`。
- `init_target(&self, surface_target, size) -> Result<BaseTarget, String>` 接收 `&self`，因此 GPU 初始化无需加锁，可在多个工作线程并行进行，与事件循环零争用。
- 调用方原样传入 wgpu surface target——backend 对窗口或其他帧去向一无所知；adapter → device（显式最小描述符）→ surface 配置（Fifo）→ `BaseTarget`。
- 它对颜色一无所知——清除色是前置 crate 的事。

## 节流是调用方的职责

- `TimingTarget`（front，纯 `std::time`）：帧网格按"已流逝时间内完整的帧数"重建；`frame_deadline()` 报告过早调用应何时返回；`set_frame_rate(0)` 保持当前间隔不变。
- 事件循环按所有目标 `frame_interval` 的最小值计算 `ControlFlow::WaitUntil`；realtime 模式改为持续 `Poll`。

## 窗口创建与 GPU 初始化并行（tao 栈）

- 窗口立即创建并显示；`spawn_gpu_init` 在工作线程上运行 `init_target`——事件循环永不被阻塞。
- 结果以
  `TaoEvent::GpuReady { window_id, base: Arc<Mutex<Option<BaseTarget>>> }`
  跨线程传回——用槽（slot）是因为 `BaseTarget` 不是 `Clone`（wgpu 30 的 `Surface` 不是；wgpu 27 的才是），而 `TaoEvent` 必须保持 `Clone`（`EventLoopWindowTarget::clone` 需要；tauri-runtime-wry 模式）。
- 收到 `GpuReady`：从槽中取出目标 → `WindowTarget::new(base, background_color)` → `set_frame_rate(24)` → 按当前窗口尺寸 resize → 请求重绘。

## 渲染路径（每帧，tao 栈）

```text
RedrawRequested → frame_deadline 未到？ ── 是 → WaitUntil(deadline)
                  └─ 否 → record_call() → pre_render() → render() → post_render()
```

钩子（`RunConfig::pre_render` / `post_render`，
`RenderHook = Arc<dyn Fn() + Send + Sync>`）只在真实渲染路径上触发；被节流跳过的调用不触发钩子。

## 关键决策与理由

- wgpu 30 没有 `RequestDeviceOptions`——两个栈上 `DeviceDescriptor` 本身就是请求选项；device 用显式最小描述符请求（无 feature、默认 limits）。
- 后端永不接触窗口对象：只收 raw handle，因此可以脱离任何窗口框架独立使用。
- Windows 7 支持：专用栈停在 Rust 放弃支持的版本之下（tao 0.35.3 + wgpu 27，rustc ≤ 1.77），因此保持 edition 2021。
- OS 侧的 `set_background_color` 与清除色换算相互匹配；Windows 上 alpha 被忽略（tao 自己重绘背景）。

## 示例

`examples/one_window.rs` 用 per-render 钩子测量进程启动 → 第一/第二帧的耗时；第一帧拆分为"渲染前"与"渲染中"两段（`FirstFrame` 状态由 `pre_render` 与 `post_render` 钩子共享）。

## 验证

```console
cargo check --workspace --all-targets
cargo check -p hanuman --no-default-features --features default-win7 --all-targets
cargo test --workspace
```
