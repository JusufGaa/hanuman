//! `round_rect` 子模块：与 C++
//! `impeller/geometry/round_rect.h` 对应的类型。

use super::{Rect, RoundingRadii, Scalar, Size};

/// C++: impeller::RoundRect（round_rect.h:16-143），
/// display_list 中别名 DlRoundRect（dl_geometry_types.h:29）。
///
/// C++ 的构造函数是 private 且 `MakeRectRadii` 会做半径校验
/// （round_rect.cc，属几何算法）；Rust 侧以 pub(crate) 字段 + 工厂函数呈现，
/// 工厂暂不做校验。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct RoundRect {
    pub(crate) bounds: Rect,
    pub(crate) radii: RoundingRadii,
}

impl RoundRect {
    /// C++: RoundRect::MakeRect（round_rect.h:19-21）
    pub(crate) fn make_rect(rect: Rect) -> Self {
        Self::make_rect_radii(rect, RoundingRadii::default())
    }

    /// C++: RoundRect::MakeOval（round_rect.h:23-25）
    pub(crate) fn make_oval(rect: Rect) -> Self {
        Self::make_rect_radii(
            rect,
            RoundingRadii::make_radii(Size::new(
                rect.get_width() * 0.5,
                rect.get_height() * 0.5,
            )),
        )
    }

    /// C++: RoundRect::MakeRectRadius（round_rect.h:27-29）
    pub(crate) fn make_rect_radius(rect: Rect, radius: Scalar) -> Self {
        Self::make_rect_radii(rect, RoundingRadii::make_radius(radius))
    }

    /// C++: RoundRect::MakeNinePatch（round_rect.h:42-49）
    pub(crate) fn make_nine_patch(
        rect: Rect,
        left: Scalar,
        top: Scalar,
        right: Scalar,
        bottom: Scalar,
    ) -> Self {
        Self::make_rect_radii(rect, RoundingRadii::make_nine_patch(left, top, right, bottom))
    }

    /// C++: RoundRect::MakeRectRadii（round_rect.h:51）。
    /// C++ 实现会缩放/校验半径（round_rect.cc），此处为字段级直通，未移植。
    pub(crate) fn make_rect_radii(rect: Rect, radii: RoundingRadii) -> Self {
        Self { bounds: rect, radii }
    }

    /// C++: RoundRect::IsFinite（round_rect.h:57-63）
    pub(crate) fn is_finite(&self) -> bool {
        self.bounds.is_finite() && self.radii.is_finite()
    }

    /// C++: RoundRect::IsEmpty（round_rect.h:65）
    pub(crate) fn is_empty(&self) -> bool {
        self.bounds.is_empty()
    }

    /// C++: RoundRect::IsRect（round_rect.h:67-69）
    pub(crate) fn is_rect(&self) -> bool {
        !self.bounds.is_empty() && self.radii.are_all_corners_empty()
    }
}

/// 用元组参数模拟 C++ `MakeRectXY` 的两个重载（round_rect.h:31-40）：
/// - `make_rect_xy((rect, x_radius, y_radius))`
/// - `make_rect_xy((rect, corner_radii))`
pub(crate) trait MakeRectXy<Args> {
    fn make_rect_xy(args: Args) -> Self;
}

impl MakeRectXy<(Rect, Scalar, Scalar)> for RoundRect {
    /// C++: MakeRectXY(rect, x_radius, y_radius)（round_rect.h:31-36）
    fn make_rect_xy(args: (Rect, Scalar, Scalar)) -> Self {
        let (rect, x_radius, y_radius) = args;
        Self::make_rect_radii(rect, RoundingRadii::make_radii(Size::new(x_radius, y_radius)))
    }
}

impl MakeRectXy<(Rect, Size)> for RoundRect {
    /// C++: MakeRectXY(rect, corner_radii)（round_rect.h:38-40）
    fn make_rect_xy(args: (Rect, Size)) -> Self {
        let (rect, corner_radii) = args;
        Self::make_rect_radii(rect, RoundingRadii::make_radii(corner_radii))
    }
}
