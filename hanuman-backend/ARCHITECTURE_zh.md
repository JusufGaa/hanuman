[English](ARCHITECTURE.md) | [简体中文](ARCHITECTURE_zh.md)

# hanuman-backend — 后端总结

wgpu 渲染后端：几何值类型、display list 接口、GPU 上下文与渲染通道。backend 不知道任何帧去向——调用方传什么 wgpu surface target 它就用什么，因此可以脱离任何窗口框架独立使用。全局视角见 [ARCHITECTURE.md](../ARCHITECTURE.md)。

## wgpu 边界（先读这段）

所有 wgpu API 调用都在这里，包括全部 wgpu 27 与 wgpu 30 的分叉。前置 crate（`hanuman`）只出现 wgpu 类型名；它绝不能直接调用 API。前置 crate 需要对 wgpu 做的任何"动作"，都必须以接收/返回 wgpu 类型的 backend 函数或方法的形式暴露出来。

## 渲染栈

feature `wgpu30`（同时也是 crate 默认）与 `wgpu27`（Windows 7）；必须恰好启用一个（`lib.rs` 里的编译期 `assert!`）。前置 crate 按每个 app flavor 转发恰好一个。`#[cfg(feature = "wgpu27")]` 背后的分叉点：

| 位置 | wgpu 27 | wgpu 30 |
|---|---|---|
| `get_current_texture` | 返回 `Result` | 返回 `CurrentSurfaceTexture` 枚举 |
| 呈现 | `frame.present()` | `queue.present(frame)` |
| `SurfaceConfiguration` | 无 `color_space` | 有 `color_space` 字段 |
| `RenderPassDescriptor` | 无 `multiview_mask` | 有 `multiview_mask` 字段 |

## renderer.rs

- `BaseTarget`（pub；刻意不实现 `Clone`——wgpu 30 的 `Surface` 不是，跨线程传递用 `Arc<Mutex<Option<BaseTarget>>>` 槽）：
  - 字段 `surface` / `device` / `queue` + 私有 `config`；getset getter 带 `get_` 前缀（`get_surface`、`get_device`、`get_queue`、`get_format`），`config` 只经 `get_format` 暴露（前置 crate 由它换算清除色）。
  - `new(surface, config, device, queue)`。
  - `resize(&mut self, width, height)`——max(1) + surface 重新 configure。
  - `render(&self, clear_color: wgpu::Color)`——获取 → view → encoder → 清屏 pass（`LoadOp::Clear`）→ submit → present；清除色由调用方的 `Target` 实现提供。真实场景渲染挂在 render pass 内标注的位置。
- `Target` trait：`get_clear_color(&self) -> wgpu::Color`，默认 `BLACK`；`impl Target for BaseTarget {}` 直接采用默认（base 目标没有显式清除色）。前置 crate 为它的 `WindowTarget` 实现。
- `Renderer`：只持有 `instance: wgpu::Instance`。
  - `new()` 应用默认引擎限制；`new_with_backends(backends)` 随意选引擎（`Backends::all()` = 全开）。wgpu 27 的 `Instance::new` 收引用，wgpu 30 收值。
  - wgpu 30 上 Windows 默认只用 DX12——旧 Intel Vulkan 驱动（`igvk64.dll` 27.20.100.9316）会在 `request_device` 内以 `STATUS_ACCESS_VIOLATION` 崩溃；可用 `WGPU_BACKEND` 经 `Backends::from_env` 覆盖。其他平台保留全部后端；wgpu 27 维持 `Instance::default()`。
  - `init_target(&self, surface_target, size) -> Result<BaseTarget, String>`：接收 `&self`，因此并行初始化无需加锁。调用方原样传入 wgpu surface target——窗口或其他去向都不是 backend 的事。adapter → device（显式最小描述符：无 feature、默认 limits、关闭 experimental——wgpu 30 没有 `RequestDeviceOptions`，`DeviceDescriptor` 本身就是请求选项）→ surface 配置（Fifo，取第一个 format/alpha mode）→ `BaseTarget`。
  - 对颜色一无所知——清除色是前置 crate 的事。
- `wgpu_color(rgb, format)`（pub，已导出）：RGB888 → 该 surface format 的清除色；sRGB 格式在存储时解码到线性，所以先把 sRGB 字节解码，否则渲染背景与调用方设置的背景色不一致、首帧会闪烁。

## 其他模块

- `display_list` — 绘制操作接口（`OpReceiver` 及伴生类型）：渲染内容如何被描述。
- `geometry` — 值类型；刻意不重新导出（实现细节）。

## 导出

```rust
pub use renderer::{BaseTarget, Renderer, Target, wgpu_color};
pub mod display_list;
```

## 验证

```console
cargo check -p hanuman-backend --all-targets
cargo check -p hanuman-backend --no-default-features --features wgpu27 --all-targets
cargo test -p hanuman-backend
```
