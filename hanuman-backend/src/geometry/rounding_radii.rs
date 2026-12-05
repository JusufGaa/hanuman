//! `rounding_radii` 子模块：与 C++
//! `impeller/geometry/rounding_radii.h` 对应的类型。

use super::{Scalar, Size};

/// C++: impeller::RoundingRadii（rounding_radii.h:14-94），
/// display_list 中别名 DlRoundingRadii（dl_geometry_types.h:31）。
///
/// 四角半径按头文件的之字形排布：top_left → top_right →
/// bottom_left → bottom_right，每角用 Size 存 x/y 两个半径。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct RoundingRadii {
    pub(crate) top_left: Size,
    pub(crate) top_right: Size,
    pub(crate) bottom_left: Size,
    pub(crate) bottom_right: Size,
}

impl RoundingRadii {
    /// C++: RoundingRadii::MakeRadius（rounding_radii.h:20-22）
    pub(crate) fn make_radius(radius: Scalar) -> Self {
        let r = Size::new(radius, radius);
        Self {
            top_left: r,
            top_right: r,
            bottom_left: r,
            bottom_right: r,
        }
    }

    /// C++: RoundingRadii::MakeRadii（rounding_radii.h:24-26）
    pub(crate) fn make_radii(radii: Size) -> Self {
        Self {
            top_left: radii,
            top_right: radii,
            bottom_left: radii,
            bottom_right: radii,
        }
    }

    /// C++: RoundingRadii::MakeNinePatch（rounding_radii.h:28-38）
    pub(crate) fn make_nine_patch(left: Scalar, top: Scalar, right: Scalar, bottom: Scalar) -> Self {
        Self {
            top_left: Size::new(left, top),
            top_right: Size::new(right, top),
            bottom_left: Size::new(left, bottom),
            bottom_right: Size::new(right, bottom),
        }
    }

    /// C++: RoundingRadii::IsFinite（rounding_radii.h:40-45）
    pub(crate) fn is_finite(&self) -> bool {
        self.top_left.is_finite()
            && self.top_right.is_finite()
            && self.bottom_left.is_finite()
            && self.bottom_right.is_finite()
    }

    /// C++: RoundingRadii::AreAllCornersEmpty（rounding_radii.h:47-52）
    pub(crate) fn are_all_corners_empty(&self) -> bool {
        self.top_left.is_empty()
            && self.top_right.is_empty()
            && self.bottom_left.is_empty()
            && self.bottom_right.is_empty()
    }
}
