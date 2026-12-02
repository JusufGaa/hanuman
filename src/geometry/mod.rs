//! Geometry value types, ported 1:1 from Impeller's `impeller/geometry`
//! headers: field layout, factories and accessors only — no geometric
//! algorithms (intersection/containment tests, matrix math, etc. are
//! deliberately not ported).
//!
//! 对应 C++ 分层事实：`display_list/geometry/dl_geometry_types.h` 里
//! DlRect / DlPoint 等只是 `impeller::Rect` 等的 using 别名，因此几何值
//! 类型放在 crate 根的直接模块，上层（display_list）直接引用
//! `crate::geometry::*`。
//!
//! 子模块划分：每个子模块对应一个 C++ 头文件
//! （matrix.h / point.h / rect.h / round_rect.h / round_superellipse.h /
//! rounding_radii.h / rstransform.h / scalar.h / size.h）；本文件只有
//! 模块声明与 re-export。

pub(crate) mod matrix;
pub(crate) mod point;
pub(crate) mod rect;
pub(crate) mod round_rect;
pub(crate) mod round_superellipse;
pub(crate) mod rounding_radii;
pub(crate) mod rstransform;
pub(crate) mod scalar;
pub(crate) mod size;

// re-export：外部继续使用 `crate::geometry::Point` 等路径，与
// display_list 的 DlPoint/DlRect 别名对应。
pub(crate) use matrix::Matrix;
pub(crate) use point::{IPoint32, Point, Quad, TPoint};
pub(crate) use rect::{IRect32, MakeEllipseBounds, Rect, TRect};
// 两个同名 trait 用匿名 re-export，避免 mod 层名字冲突
pub(crate) use round_rect::{MakeRectXy as _, RoundRect};
pub(crate) use round_superellipse::{MakeRectXy as _, RoundSuperellipse};
pub(crate) use rounding_radii::RoundingRadii;
pub(crate) use rstransform::RSTransform;
pub(crate) use scalar::{GeometryScalar, Scalar};
pub(crate) use size::{ISize32, Size, TSize};

