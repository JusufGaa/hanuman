//! `matrix` 子模块：与 C++ `impeller/geometry/matrix.h` 对应的类型。
//! 占位：不实现任何矩阵运算。

use super::Scalar;

/// C++: impeller::Matrix（matrix.h:37-42）。
///
/// C++ 用 `union { Scalar m[16]; Scalar e[4][4]; Vector4 vec[4]; }` 做
/// **列主序** 4x4 存储。Rust 侧统一为一维数组：`m[4*col + row]` 是
/// 第 col 列第 row 行。占位：不实现任何矩阵运算，仅提供单位矩阵。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Matrix {
    pub(crate) m: [Scalar; 16],
}

impl Matrix {
    /// C++: Matrix() 默认构造为单位矩阵（matrix.h:47-53）
    pub(crate) const IDENTITY: Matrix = Matrix {
        m: [
            1.0, 0.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 0.0, 1.0,
        ],
    };
}

impl Default for Matrix {
    fn default() -> Self {
        Self::IDENTITY
    }
}
