//! `rstransform` 子模块：与 C++
//! `impeller/geometry/rstransform.h` 对应的类型。

use super::Scalar;

/// C++: impeller::RSTransform（rstransform.h:20-66），
/// display_list 中别名 DlRSTransform（dl_geometry_types.h:34）。
///
/// 字段名照抄头文件：scaled_cos / scaled_sin / translate_x / translate_y。
/// 用于 drawAtlas 的精灵变换。Make/GetQuad/GetBounds 依赖 Matrix，未移植。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RSTransform {
    pub(crate) scaled_cos: Scalar,
    pub(crate) scaled_sin: Scalar,
    pub(crate) translate_x: Scalar,
    pub(crate) translate_y: Scalar,
}

impl Default for RSTransform {
    /// C++ 默认构造：scaled_cos = 1，其余为 0（rstransform.h:21-25）。
    fn default() -> Self {
        Self {
            scaled_cos: 1.0,
            scaled_sin: 0.0,
            translate_x: 0.0,
            translate_y: 0.0,
        }
    }
}

impl RSTransform {
    /// C++: RSTransform(scaled_cos, scaled_sin, translate_x, translate_y)
    /// （rstransform.h:27-34）
    pub(crate) fn new(
        scaled_cos: Scalar,
        scaled_sin: Scalar,
        translate_x: Scalar,
        translate_y: Scalar,
    ) -> Self {
        Self {
            scaled_cos,
            scaled_sin,
            translate_x,
            translate_y,
        }
    }
}
