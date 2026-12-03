use super::{GeometryScalar, Point, Scalar, TPoint, TSize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct TRect<T> {
    left: T,
    top: T,
    right: T,
    bottom: T,
}

macro_rules! impl_trivial {
    () => {};

    (get $name:ident $(; $($rest:tt)*)?) => {
        paste::paste! {
            #[inline]
            pub(crate) fn [<get_ $name>](&self) -> T {
                self.$name
            }
        }
        $(impl_trivial!($($rest)*);)?
    };
    (get x@$x:ident, y@$y:ident $(; $($rest:tt)*)?) => {
        paste::paste! {
            #[inline]
            pub(crate) fn [<get_ $x _ $y>](&self) -> TPoint<T> {
                TPoint::make_xy(self.$x, self.$y)
            }
        }
        $(impl_trivial!($($rest)*);)?
    };
    (make $name:ident $params:tt =>
        left@$left:expr, top@$top:expr, right@$right:expr, bottom@$bottom:expr
        $(; $($rest:tt)*)?) => {
        paste::paste! {
            pub(crate) fn [<make_ $name>]$params -> Self {
                Self::make_ltrb($left, $top, $right, $bottom)
            }
        }
        $(impl_trivial!($($rest)*);)?
    };
    (make $name:ident $params:tt =>
        left@$left:expr, top@$top:expr, width@$width:expr, height@$height:expr
        $(; $($rest:tt)*)?) => {
        paste::paste! {
            pub(crate) fn [<make_ $name>]$params -> Self {
                Self::make_xywh($left, $top, $width, $height)
            }
        }
        $(impl_trivial!($($rest)*);)?
    };
}

impl<T: GeometryScalar> TRect<T> {
    #[inline]
    pub(crate) fn make_ltrb(left: T, top: T, right: T, bottom: T) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    #[inline]
    pub(crate) fn make_xywh(x: T, y: T, width: T, height: T) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(width),
            bottom: y.saturating_add(height),
        }
    }

    impl_trivial!(
        make wh(width: T, height: T) =>
            left@T::ZERO, top@T::ZERO, width@width, height@height;
        make size(size: TSize<T>) =>
            left@T::ZERO, top@T::ZERO, width@size.width, height@size.height;
        make maximum() =>
            left@T::MIN, top@T::MIN, right@T::MAX, bottom@T::MAX;
        make circle_bounds(center: TPoint<T>, radius: T) =>
            left@center.x.saturating_sub(radius), top@center.y.saturating_sub(radius),
            right@center.x.saturating_add(radius), bottom@center.y.saturating_add(radius);
        make origin_size(origin: TPoint<T>, size: TSize<T>) =>
            left@origin.x, top@origin.y, width@size.width, height@size.height;

        get left;
        get top;
        get right;
        get bottom;

        get x@left, y@top;
        get x@right, y@top;
        get x@left, y@bottom;
        get x@right, y@bottom;
    );

    /// Returns the width, clamped to zero if the right edge precedes the left edge.
    #[inline]
    pub(crate) fn get_width(&self) -> T {
        self.right.saturating_sub(self.left)
    }

    /// Returns the height, clamped to zero if the bottom edge precedes the top edge.
    #[inline]
    pub(crate) fn get_height(&self) -> T {
        self.bottom.saturating_sub(self.top)
    }

    #[inline]
    pub(crate) fn get_size(&self) -> TSize<T> {
        TSize::new(self.get_width(), self.get_height())
    }

    /// Alias for `get_left`.
    #[inline]
    pub(crate) fn get_x(&self) -> T {
        self.get_left()
    }

    /// Alias for `get_top`.
    #[inline]
    pub(crate) fn get_y(&self) -> T {
        self.get_top()
    }

    /// Alias for `get_left_top`.
    #[inline]
    pub(crate) fn get_origin(&self) -> TPoint<T> {
        self.get_left_top()
    }

    #[inline]
    pub(crate) fn get_ltrb(&self) -> [T; 4] {
        [self.left, self.top, self.right, self.bottom]
    }

    #[inline]
    pub(crate) fn get_xywh(&self) -> [T; 4] {
        [self.left, self.top, self.get_width(), self.get_height()]
    }

    /// Returns the rectangle with edges swapped so its size is non-negative.
    pub(crate) fn get_positive(&self) -> Self {
        if !self.is_empty() {
            return *self;
        }
        Self::make_ltrb(
            self.left.min(self.right),
            self.top.min(self.bottom),
            self.left.max(self.right),
            self.top.max(self.bottom),
        )
    }

    /// Returns true unless both the width and height are positive.  
    /// A zero, negative, or NaN edge counts as empty.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        !(self.left < self.right && self.top < self.bottom)
    }

    /// Returns true if the rectangle is not empty and its width and height are equal.
    #[inline]
    pub(crate) fn is_square(&self) -> bool {
        !self.is_empty() && self.get_width() == self.get_height()
    }

    #[inline]
    pub(crate) fn is_maximum(&self) -> bool {
        *self == Self::make_maximum()
    }

    /// Returns true iff `p` is in the half-open interior of this rectangle:
    /// the left/top edges are included, the right/bottom edges are not.
    #[inline]
    pub(crate) fn contains_point(&self, p: TPoint<T>) -> bool {
        !self.is_empty()
            && p.x >= self.left
            && p.y >= self.top
            && p.x < self.right
            && p.y < self.bottom
    }

    /// Returns true iff `p` is in the closed interior of this rectangle.
    #[inline]
    pub(crate) fn contains_inclusive(&self, p: TPoint<T>) -> bool {
        !self.is_empty()
            && p.x >= self.left
            && p.y >= self.top
            && p.x <= self.right
            && p.y <= self.bottom
    }

    /// An empty rectangle is contained by any non-empty rectangle, but
    /// contains no other rectangle, not even another empty rectangle.
    #[inline]
    pub(crate) fn contains_rect(&self, o: Self) -> bool {
        !self.is_empty()
            && (o.is_empty()
                || (o.left >= self.left
                    && o.top >= self.top
                    && o.right <= self.right
                    && o.bottom <= self.bottom))
    }

    #[inline]
    pub(crate) fn intersects_with_rect(&self, o: Self) -> bool {
        !self.is_empty()
            && !o.is_empty()
            && self.left < o.right
            && self.top < o.bottom
            && self.right > o.left
            && self.bottom > o.top
    }

    #[inline]
    pub(crate) fn intersection(&self, o: Self) -> Option<Self> {
        if !self.intersects_with_rect(o) {
            return None;
        }
        Some(Self::make_ltrb(
            T::max(self.left, o.left),
            T::max(self.top, o.top),
            T::min(self.right, o.right),
            T::min(self.bottom, o.bottom),
        ))
    }

    #[inline]
    pub(crate) fn intersection_or_empty(&self, o: Self) -> Self {
        self.intersection(o)
            .unwrap_or_else(|| Self::make_ltrb(T::ZERO, T::ZERO, T::ZERO, T::ZERO))
    }

    /// Union ignores empty rectangles.
    #[inline]
    pub(crate) fn r#union(&self, o: Self) -> Self {
        if self.is_empty() {
            return o;
        }
        if o.is_empty() {
            return *self;
        }
        Self::make_ltrb(
            T::min(self.left, o.left),
            T::min(self.top, o.top),
            T::max(self.right, o.right),
            T::max(self.bottom, o.bottom),
        )
    }

    #[inline]
    pub(crate) fn cutout(&self, o: Self) -> Option<Self> {
        if self.is_empty() {
            return None;
        }

        let [a_left, a_top, a_right, a_bottom] = self.get_ltrb();
        let [b_left, b_top, b_right, b_bottom] = o.get_ltrb();

        if b_left <= a_left && b_right >= a_right {
            if b_top <= a_top && b_bottom >= a_bottom {
                return None;
            }
            if b_top <= a_top && b_bottom > a_top {
                return Some(Self::make_ltrb(a_left, b_bottom, a_right, a_bottom));
            }
            if b_bottom >= a_bottom && b_top < a_bottom {
                return Some(Self::make_ltrb(a_left, a_top, a_right, b_top));
            }
        }
        if b_top <= a_top && b_bottom >= a_bottom {
            if b_left <= a_left && b_right > a_left {
                return Some(Self::make_ltrb(b_right, a_top, a_right, a_bottom));
            }
            if b_right >= a_right && b_left < a_right {
                return Some(Self::make_ltrb(a_left, a_top, b_left, a_bottom));
            }
        }

        Some(*self)
    }

    #[inline]
    pub(crate) fn cutout_or_empty(&self, o: Self) -> Self {
        self.cutout(o)
            .unwrap_or_else(|| Self::make_ltrb(T::ZERO, T::ZERO, T::ZERO, T::ZERO))
    }
}

impl TRect<Scalar> {
    pub(crate) fn get_center(&self) -> Point {
        Point::make_xy(
            (self.left + self.right) * 0.5,
            (self.top + self.bottom) * 0.5,
        )
    }

    /// Returns the four corners in triangle-strip order: top left, top right,  
    /// bottom left, bottom right. An empty rectangle returns four zero points.
    pub(crate) fn get_points(&self) -> [Point; 4] {
        if self.is_empty() {
            [Point::default(); 4]
        } else {
            [
                self.get_left_top(),
                self.get_right_top(),
                self.get_left_bottom(),
                self.get_right_bottom(),
            ]
        }
    }

    /// Returns true if all four edges are finite.
    pub(crate) fn is_finite(&self) -> bool {
        self.left.is_finite()
            && self.top.is_finite()
            && self.right.is_finite()
            && self.bottom.is_finite()
    }
}

pub(crate) type Rect = TRect<Scalar>;
pub(crate) type IRect32 = TRect<i32>;
pub(crate) type IRect64 = TRect<i64>;
pub(crate) type IRect = IRect64;

pub(crate) trait MakeEllipseBounds<Args> {
    fn make_ellipse_bounds(args: Args) -> Self;
}

impl<T: GeometryScalar> MakeEllipseBounds<(TPoint<T>, TSize<T>)> for TRect<T> {
    fn make_ellipse_bounds(args: (TPoint<T>, TSize<T>)) -> Self {
        let (center, radii) = args;
        Self::make_ltrb(
            center.x.saturating_sub(radii.width),
            center.y.saturating_sub(radii.height),
            center.x.saturating_add(radii.width),
            center.y.saturating_add(radii.height),
        )
    }
}

impl<T: GeometryScalar> MakeEllipseBounds<(TPoint<T>, TPoint<T>)> for TRect<T> {
    fn make_ellipse_bounds(args: (TPoint<T>, TPoint<T>)) -> Self {
        let (center, radii) = args;
        Self::make_ltrb(
            center.x.saturating_sub(radii.x),
            center.y.saturating_sub(radii.y),
            center.x.saturating_add(radii.x),
            center.y.saturating_add(radii.y),
        )
    }
}
