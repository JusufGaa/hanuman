//! `round_superellipse` 子模块：与 C++
//! `impeller/geometry/round_superellipse.h` 对应的类型。

use super::{Rect, RoundingRadii, Scalar, Size};

/// C++: impeller::RoundSuperellipse（round_superellipse.h:18-140），
/// display_list 中别名 DlRoundSuperellipse（dl_geometry_types.h:30）。
/// 字段与工厂同 RoundRect，均不做半径校验。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct RoundSuperellipse {
    pub(crate) bounds: Rect,
    pub(crate) radii: RoundingRadii,
}

impl RoundSuperellipse {
    /// C++: RoundSuperellipse::MakeRect（round_superellipse.h:21-23）
    pub(crate) fn make_rect(rect: Rect) -> Self {
        Self::make_rect_radii(rect, RoundingRadii::default())
    }

    /// C++: RoundSuperellipse::MakeOval（round_superellipse.h:25-27）
    pub(crate) fn make_oval(rect: Rect) -> Self {
        Self::make_rect_radii(
            rect,
            RoundingRadii::make_radii(Size::new(
                rect.get_width() * 0.5,
                rect.get_height() * 0.5,
            )),
        )
    }

    /// C++: RoundSuperellipse::MakeRectRadius（round_superellipse.h:29-32）
    pub(crate) fn make_rect_radius(rect: Rect, radius: Scalar) -> Self {
        Self::make_rect_radii(rect, RoundingRadii::make_radius(radius))
    }

    /// C++: RoundSuperellipse::MakeRectRadii（round_superellipse.h:46-47）。
    /// 校验逻辑在 round_superellipse.cc，未移植。
    pub(crate) fn make_rect_radii(rect: Rect, radii: RoundingRadii) -> Self {
        Self { bounds: rect, radii }
    }

    /// C++: RoundSuperellipse::IsFinite（round_superellipse.h:52-58）
    pub(crate) fn is_finite(&self) -> bool {
        self.bounds.is_finite() && self.radii.is_finite()
    }

    /// C++: RoundSuperellipse::IsEmpty（round_superellipse.h:60）
    pub(crate) fn is_empty(&self) -> bool {
        self.bounds.is_empty()
    }

    /// C++: RoundSuperellipse::IsRect（round_superellipse.h:62-64）
    pub(crate) fn is_rect(&self) -> bool {
        !self.bounds.is_empty() && self.radii.are_all_corners_empty()
    }
}

/// 用元组参数模拟 C++ 的 `MakeRectXY` 两个重载
/// （round_superellipse.h:34-44）：
/// - `make_rect_xy((rect, x_radius, y_radius))`
/// - `make_rect_xy((rect, corner_radii))`
pub(crate) trait MakeRectXy<Args> {
    fn make_rect_xy(args: Args) -> Self;
}

impl MakeRectXy<(Rect, Scalar, Scalar)> for RoundSuperellipse {
    /// C++: MakeRectXY(rect, x_radius, y_radius)（round_superellipse.h:34-39）
    fn make_rect_xy(args: (Rect, Scalar, Scalar)) -> Self {
        let (rect, x_radius, y_radius) = args;
        Self::make_rect_radii(rect, RoundingRadii::make_radii(Size::new(x_radius, y_radius)))
    }
}

impl MakeRectXy<(Rect, Size)> for RoundSuperellipse {
    /// C++: MakeRectXY(rect, corner_radii)（round_superellipse.h:41-44）
    fn make_rect_xy(args: (Rect, Size)) -> Self {
        let (rect, corner_radii) = args;
        Self::make_rect_radii(rect, RoundingRadii::make_radii(corner_radii))
    }
}
