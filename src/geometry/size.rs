//! `size` 子模块：与 C++ `impeller/geometry/size.h` 对应的 `TSize<T>`。

use super::{GeometryScalar, Scalar};

/// C++: impeller::TSize\<T\>（size.h:24-145, 159）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct TSize<T> {
    pub(crate) width: T,
    pub(crate) height: T,
}

impl<T: GeometryScalar> TSize<T> {
    /// C++: TSize(width, height) / MakeWH（size.h:33, 43）
    pub(crate) fn new(width: T, height: T) -> Self {
        Self { width, height }
    }

    /// C++: TSize::IsEmpty —— 宽或高为 0、负数或 NaN（size.h:123）
    pub(crate) fn is_empty(&self) -> bool {
        let zero = T::zero();
        !(self.width > zero && self.height > zero)
    }

    /// C++: TSize::IsSquare（size.h:128）
    pub(crate) fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// C++: TSize::Area（size.h:120）。整数用 wrapping 乘避免 panic。
    pub(crate) fn area(&self) -> T {
        self.width.wrapping_mul(self.height)
    }
}

impl TSize<Scalar> {
    /// C++: TSize::IsFinite —— float 特化（size.h:125-126）
    pub(crate) fn is_finite(&self) -> bool {
        self.width.is_finite() && self.height.is_finite()
    }
}

/// C++: using Size = TSize\<Scalar\>（size.h:159）
pub(crate) type Size = TSize<Scalar>;
/// C++: using ISize32 = TSize\<int32_t\>（size.h:160）
pub(crate) type ISize32 = TSize<i32>;
