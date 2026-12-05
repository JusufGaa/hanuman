//! Display-list 接口层：`OpReceiver` trait 与伴随语义类型。
//!
//! 几何值类型不在本模块：`crate::geometry` 是 crate 根的直接模块，
//! 对应 C++ 中 `impeller/geometry` 为底层库、display_list 只是通过
//! `dl_geometry_types.h` 重新导出别名的事实。

mod op_receiver;
mod types;

pub use op_receiver::*;
pub use types::*;

#[cfg(test)]
mod tests;
