//! `point` 子模块：与 C++ `impeller/geometry/point.h` 对应的 `TPoint<T>`。

use super::{GeometryScalar, Scalar};

/// C++: impeller::TPoint\<T\>（point.h:27-343, 426/428）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct TPoint<T> {
    pub(crate) x: T,
    pub(crate) y: T,
}

impl<T: GeometryScalar> TPoint<T> {
    /// C++: TPoint::MakeXY（point.h:47）
    pub(crate) fn make_xy(x: T, y: T) -> Self {
        Self { x, y }
    }

    /// C++: TPoint::IsZero（point.h:339）
    pub(crate) fn is_zero(&self) -> bool {
        let zero = T::zero();
        self.x == zero && self.y == zero
    }
}

impl TPoint<Scalar> {
    /// C++: TPoint::IsFinite —— float 特化（point.h:341-342）
    pub(crate) fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// C++: using Point = TPoint\<Scalar\>（point.h:426）
pub(crate) type Point = TPoint<Scalar>;
/// C++: using IPoint32 = TPoint\<int32_t\>（point.h:428）
pub(crate) type IPoint32 = TPoint<i32>;
/// C++: `using Quad = std::array<Point, 4>;`（point.h:431）
pub(crate) type Quad = [Point; 4];
