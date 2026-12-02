//! `rect` 子模块：与 C++ `impeller/geometry/rect.h` 对应的 `TRect<T>`。

use super::{GeometryScalar, Point, Scalar, TPoint, TSize};

/// C++: impeller::TRect\<T\>（rect.h:121-855）。
/// 存储形态与 rect.h 一致：LTRB 四条边。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct TRect<T> {
    pub(crate) left: T,
    pub(crate) top: T,
    pub(crate) right: T,
    pub(crate) bottom: T,
}

impl<T: GeometryScalar> TRect<T> {
    /// C++: TRect::MakeLTRB（rect.h:129-134）
    pub(crate) fn make_ltrb(left: T, top: T, right: T, bottom: T) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// C++: TRect::MakeXYWH（rect.h:136-138），C++ 用 saturated::Add
    pub(crate) fn make_xywh(x: T, y: T, width: T, height: T) -> Self {
        Self {
            left: x,
            top: y,
            right: x.saturating_add(width),
            bottom: y.saturating_add(height),
        }
    }

    /// C++: TRect::MakeWH（rect.h:140-142）
    pub(crate) fn make_wh(width: T, height: T) -> Self {
        let zero = T::zero();
        Self::make_ltrb(zero, zero, width, height)
    }

    /// C++: TRect::MakeOriginSize（rect.h:144-147）
    pub(crate) fn make_origin_size(origin: TPoint<T>, size: TSize<T>) -> Self {
        Self::make_xywh(origin.x, origin.y, size.width, size.height)
    }

    /// C++: TRect::MakeSize（rect.h:149-152）
    pub(crate) fn make_size(size: TSize<T>) -> Self {
        let zero = T::zero();
        Self::make_ltrb(zero, zero, size.width, size.height)
    }

    /// C++: TRect::MakeCircleBounds（rect.h:156-160）
    pub(crate) fn make_circle_bounds(center: TPoint<T>, radius: T) -> Self {
        Self::make_ltrb(
            center.x.saturating_sub(radius),
            center.y.saturating_sub(radius),
            center.x.saturating_add(radius),
            center.y.saturating_add(radius),
        )
    }

    /// C++: TRect::MakeMaximum（rect.h:212-217）
    pub(crate) fn make_maximum() -> Self {
        Self::make_ltrb(
            T::min_value(),
            T::min_value(),
            T::max_value(),
            T::max_value(),
        )
    }

    /// C++: TRect::GetX（rect.h:367）
    pub(crate) fn get_x(&self) -> T {
        self.left
    }

    /// C++: TRect::GetY（rect.h:371）
    pub(crate) fn get_y(&self) -> T {
        self.top
    }

    /// C++: TRect::GetWidth（rect.h:375-377），C++ 用 saturated::Sub
    pub(crate) fn get_width(&self) -> T {
        self.right.saturating_sub(self.left)
    }

    /// C++: TRect::GetHeight（rect.h:381-383）
    pub(crate) fn get_height(&self) -> T {
        self.bottom.saturating_sub(self.top)
    }

    /// C++: TRect::GetOrigin（rect.h:354-356）
    pub(crate) fn get_origin(&self) -> TPoint<T> {
        TPoint::make_xy(self.left, self.top)
    }

    /// C++: TRect::GetSize（rect.h:361-363）
    pub(crate) fn get_size(&self) -> TSize<T> {
        TSize::new(self.get_width(), self.get_height())
    }

    /// C++: TRect::GetLTRB（rect.h:421-423）
    pub(crate) fn get_ltrb(&self) -> [T; 4] {
        [self.left, self.top, self.right, self.bottom]
    }

    /// C++: TRect::GetXYWH（rect.h:427-429）
    pub(crate) fn get_xywh(&self) -> [T; 4] {
        [self.left, self.top, self.get_width(), self.get_height()]
    }

    /// C++: TRect::GetLeftTop（rect.h:393-395）
    pub(crate) fn get_left_top(&self) -> TPoint<T> {
        TPoint::make_xy(self.left, self.top)
    }

    /// C++: TRect::GetRightTop（rect.h:397-399）
    pub(crate) fn get_right_top(&self) -> TPoint<T> {
        TPoint::make_xy(self.right, self.top)
    }

    /// C++: TRect::GetLeftBottom（rect.h:401-403）
    pub(crate) fn get_left_bottom(&self) -> TPoint<T> {
        TPoint::make_xy(self.left, self.bottom)
    }

    /// C++: TRect::GetRightBottom（rect.h:405-407）
    pub(crate) fn get_right_bottom(&self) -> TPoint<T> {
        TPoint::make_xy(self.right, self.bottom)
    }

    /// C++: TRect::GetPositive（rect.h:432-442）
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

    /// C++: TRect::IsEmpty（rect.h:331-335）
    pub(crate) fn is_empty(&self) -> bool {
        !(self.left < self.right && self.top < self.bottom)
    }

    /// C++: TRect::IsSquare（rect.h:338-346）
    pub(crate) fn is_square(&self) -> bool {
        !self.is_empty() && self.get_width() == self.get_height()
    }

    /// C++: TRect::IsMaximum（rect.h:348-350）
    pub(crate) fn is_maximum(&self) -> bool {
        *self == Self::make_maximum()
    }
}

impl TRect<Scalar> {
    /// C++: TRect::GetCenter（rect.h:416-419）
    pub(crate) fn get_center(&self) -> Point {
        Point::make_xy(
            (self.left + self.right) * 0.5,
            (self.top + self.bottom) * 0.5,
        )
    }

    /// C++: TRect::GetPoints —— 空矩形返回全 0 点组（rect.h:448-458）
    pub(crate) fn get_points(&self) -> [Point; 4] {
        if self.is_empty() {
            return [Point::default(); 4];
        }
        [
            self.get_left_top(),
            self.get_right_top(),
            self.get_left_bottom(),
            self.get_right_bottom(),
        ]
    }

    /// C++: TRect::IsFinite —— float 特化（rect.h:321-327）
    pub(crate) fn is_finite(&self) -> bool {
        self.left.is_finite()
            && self.top.is_finite()
            && self.right.is_finite()
            && self.bottom.is_finite()
    }
}

/// C++: using Rect = TRect\<Scalar\>（rect.h:857）
pub(crate) type Rect = TRect<Scalar>;
/// C++: using IRect32 = TRect\<int32_t\>（rect.h:858）
pub(crate) type IRect32 = TRect<i32>;

/// 用元组参数模拟 C++ `MakeEllipseBounds` 的两个重载（rect.h:164-176）：
/// - `make_ellipse_bounds((center, radii: TSize))`
/// - `make_ellipse_bounds((center, radii: TPoint))`
pub(crate) trait MakeEllipseBounds<Args> {
    fn make_ellipse_bounds(args: Args) -> Self;
}

impl<T: GeometryScalar> MakeEllipseBounds<(TPoint<T>, TSize<T>)> for TRect<T> {
    /// C++: MakeEllipseBounds(center, radii)（rect.h:164-168）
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
    /// C++: MakeEllipseBounds(center, radii)（rect.h:172-176）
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
