//! `scalar` 子模块：C++ `impeller/geometry/scalar.h` 对应的 `Scalar`
//! 以及各几何类型共用的最小数值能力。

/// C++: `using Scalar = float;`（scalar.h:19）
pub(crate) type Scalar = f32;

/// 三个几何值类型（`TSize`/`TPoint`/`TRect`）共用的最小能力，
/// 集中在这里实现一次，避免各子模块重复写 `zero` 等。
pub(crate) trait GeometryScalar: Copy + PartialEq + PartialOrd {
    fn zero() -> Self;
    fn wrapping_mul(self, rhs: Self) -> Self;
    fn saturating_add(self, rhs: Self) -> Self;
    fn saturating_sub(self, rhs: Self) -> Self;
    fn min_value() -> Self;
    fn max_value() -> Self;
    fn min(self, rhs: Self) -> Self;
    fn max(self, rhs: Self) -> Self;
}

impl GeometryScalar for Scalar {
    #[inline]
    fn zero() -> Self {
        0.0
    }
    #[inline]
    fn wrapping_mul(self, rhs: Self) -> Self {
        self * rhs
    }
    #[inline]
    fn saturating_add(self, rhs: Self) -> Self {
        self + rhs
    }
    #[inline]
    fn saturating_sub(self, rhs: Self) -> Self {
        self - rhs
    }
    #[inline]
    fn min_value() -> Self {
        Scalar::MIN
    }
    #[inline]
    fn max_value() -> Self {
        Scalar::MAX
    }
    #[inline]
    fn min(self, rhs: Self) -> Self {
        Scalar::min(self, rhs)
    }
    #[inline]
    fn max(self, rhs: Self) -> Self {
        Scalar::max(self, rhs)
    }
}

impl GeometryScalar for i32 {
    #[inline]
    fn zero() -> Self {
        0
    }
    #[inline]
    fn wrapping_mul(self, rhs: Self) -> Self {
        self.wrapping_mul(rhs)
    }
    #[inline]
    fn saturating_add(self, rhs: Self) -> Self {
        self.saturating_add(rhs)
    }
    #[inline]
    fn saturating_sub(self, rhs: Self) -> Self {
        self.saturating_sub(rhs)
    }
    #[inline]
    fn min_value() -> Self {
        i32::MIN
    }
    #[inline]
    fn max_value() -> Self {
        i32::MAX
    }
    #[inline]
    fn min(self, rhs: Self) -> Self {
        std::cmp::min(self, rhs)
    }
    #[inline]
    fn max(self, rhs: Self) -> Self {
        std::cmp::max(self, rhs)
    }
}
