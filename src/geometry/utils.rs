macro_rules! impl_rect_trivial {
    () => {};

    (get $name:ident $(; $($rest:tt)*)?) => {
        impl<T: GeometryScalar> TRect<T> {
            paste::paste! {
                #[inline]
                pub(crate) fn [<get_ $name>](&self) -> T {
                    self.$name
                }
            }
        }
        $(impl_rect_trivial!($($rest)*);)?
    };

    (get x@$x:ident, y@$y:ident $(; $($rest:tt)*)?) => {
        impl<T: GeometryScalar> TRect<T> {
            paste::paste! {
                #[inline]
                pub(crate) fn [<get_ $x _ $y>](&self) -> TPoint<T> {
                    TPoint::make_xy(self.$x, self.$y)
                }
            }
        }
        $(impl_rect_trivial!($($rest)*);)?
    };

    (make $name:ident $params:tt =>
        left@$left:expr, top@$top:expr, right@$right:expr, bottom@$bottom:expr
        $(; $($rest:tt)*)?) => {
        impl<T: GeometryScalar> TRect<T> {
            paste::paste! {
                pub(crate) fn [<make_ $name>]$params -> Self {
                    Self::make_ltrb($left, $top, $right, $bottom)
                }
            }
        }
        $(impl_rect_trivial!($($rest)*);)?
    };

    (make $name:ident $params:tt =>
        left@$left:expr, top@$top:expr, width@$width:expr, height@$height:expr
        $(; $($rest:tt)*)?) => {
        impl<T: GeometryScalar> TRect<T> {
            paste::paste! {
                pub(crate) fn [<make_ $name>]$params -> Self {
                    Self::make_xywh($left, $top, $width, $height)
                }
            }
        }
        $(impl_rect_trivial!($($rest)*);)?
    };
}

pub(crate) use impl_rect_trivial;
