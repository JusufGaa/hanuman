use super::{GeometryScalar, Scalar};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct TPoint<T> {
    pub(crate) x: T,
    pub(crate) y: T,
}

impl<T: GeometryScalar> TPoint<T> {
    pub(crate) fn make_xy(x: T, y: T) -> Self {
        Self { x, y }
    }

    /// Returns true if both coordinates are zero.
    #[inline]
    pub(crate) fn is_zero(&self) -> bool {
        self.x == T::ZERO && self.y == T::ZERO
    }
}

impl TPoint<Scalar> {
    /// Returns true if both coordinates are finite.
    #[inline]
    pub(crate) fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

pub(crate) type Point = TPoint<Scalar>;
pub(crate) type IPoint = TPoint<i64>;
pub(crate) type IPoint32 = TPoint<i32>;
pub(crate) type UintPoint32 = TPoint<u32>;
pub(crate) type Vector2 = Point;
pub(crate) type Quad = [Point; 4];
