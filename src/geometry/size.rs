use super::{GeometryScalar, Scalar};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct TSize<T> {
    pub(crate) width: T,
    pub(crate) height: T,
}

impl<T: GeometryScalar> TSize<T> {
    pub(crate) fn new(width: T, height: T) -> Self {
        Self { width, height }
    }

    /// Returns true unless both dimensions are positive.  
    /// A zero, negative, or NaN dimension counts as empty.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        !(self.width > T::ZERO && self.height > T::ZERO)
    }

    /// Returns true if the width and height are equal.
    #[inline]
    pub(crate) fn is_square(&self) -> bool {
        self.width == self.height
    }

    /// Returns the area of this size (width * height).  
    /// Integer multiplication wraps on overflow rather than panicking.
    #[inline]
    pub(crate) fn area(&self) -> T {
        self.width.wrapping_mul(self.height)
    }
}

impl TSize<Scalar> {
    /// Returns true if both dimensions are finite.
    #[inline]
    pub(crate) fn is_finite(&self) -> bool {
        self.width.is_finite() && self.height.is_finite()
    }
}

pub(crate) type Size = TSize<Scalar>;
pub(crate) type ISize32 = TSize<i32>;
pub(crate) type ISize64 = TSize<i64>;
pub(crate) type ISize = ISize64;
