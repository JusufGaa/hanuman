pub(crate) type Scalar = f32;

pub(crate) trait GeometryScalar: Copy + PartialEq + PartialOrd {
    const ZERO: Self;
    const MIN: Self;
    const MAX: Self;
    fn wrapping_mul(self, rhs: Self) -> Self;
    fn saturating_add(self, rhs: Self) -> Self;
    fn saturating_sub(self, rhs: Self) -> Self;
    fn min(self, rhs: Self) -> Self;
    fn max(self, rhs: Self) -> Self;
}

impl GeometryScalar for Scalar {
    const ZERO: Self = 0.0;
    const MIN: Self = Scalar::MIN;
    const MAX: Self = Scalar::MAX;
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
    fn min(self, rhs: Self) -> Self {
        Scalar::min(self, rhs)
    }
    #[inline]
    fn max(self, rhs: Self) -> Self {
        Scalar::max(self, rhs)
    }
}

macro_rules! impl_geometry_scalar_for_int {
    ($($t:ty),+ $(,)?) => {
        $(
            impl GeometryScalar for $t {
                const ZERO: Self = 0;
                const MIN: Self = <$t>::MIN;
                const MAX: Self = <$t>::MAX;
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
                fn min(self, rhs: Self) -> Self {
                    std::cmp::min(self, rhs)
                }
                #[inline]
                fn max(self, rhs: Self) -> Self {
                    std::cmp::max(self, rhs)
                }
            }
        )+
    };
}

impl_geometry_scalar_for_int!(i32, i64, u32);
