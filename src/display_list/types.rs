//! OpReceiver 专属语义类型：枚举、SaveLayerOptions、Color、Paint、
//! 占位 trait 与常量。
//!
//! 几何值类型（Point/Rect/IRect/RoundRect/RoundSuperellipse/RSTransform/
//! Matrix 等）已迁至 crate 根的 [`crate::geometry`]，本模块不再定义或
//! 再导出几何类型；外部请使用 `crate::geometry::Rect` 等路径。

use std::rc::Rc;

use crate::geometry::{Rect, RSTransform, Scalar};

/// C++: DlColor。ARGB 打包进 `u32`（字节序为占位约定，未做验证）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(pub u32);

// ---------------------------------------------------------------------------
// 枚举占位：变体名 = C++ 枚举值去 k 前缀转 CamelCase。
// ---------------------------------------------------------------------------

/// C++: DlDrawStyle
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawStyle {
    /// C++: kFill
    Fill,
    /// C++: kStroke
    Stroke,
    /// C++: kStrokeAndFill
    StrokeAndFill,
}

/// C++: DlStrokeCap
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StrokeCap {
    /// C++: kButt
    Butt,
    /// C++: kRound
    Round,
    /// C++: kSquare
    Square,
}

/// C++: DlStrokeJoin
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StrokeJoin {
    /// C++: kMiter
    Miter,
    /// C++: kRound
    Round,
    /// C++: kBevel
    Bevel,
}

/// C++: DlBlendMode（Skia 全部 29 个混合模式）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlendMode {
    /// C++: kClear
    Clear,
    /// C++: kSrc
    Src,
    /// C++: kDst
    Dst,
    /// C++: kSrcOver
    SrcOver,
    /// C++: kDstOver
    DstOver,
    /// C++: kSrcIn
    SrcIn,
    /// C++: kDstIn
    DstIn,
    /// C++: kSrcOut
    SrcOut,
    /// C++: kDstOut
    DstOut,
    /// C++: kSrcATop
    SrcATop,
    /// C++: kDstATop
    DstATop,
    /// C++: kXor
    Xor,
    /// C++: kPlus
    Plus,
    /// C++: kModulate
    Modulate,
    /// C++: kScreen
    Screen,
    /// C++: kOverlay
    Overlay,
    /// C++: kDarken
    Darken,
    /// C++: kLighten
    Lighten,
    /// C++: kColorDodge
    ColorDodge,
    /// C++: kColorBurn
    ColorBurn,
    /// C++: kHardLight
    HardLight,
    /// C++: kSoftLight
    SoftLight,
    /// C++: kDifference
    Difference,
    /// C++: kExclusion
    Exclusion,
    /// C++: kMultiply
    Multiply,
    /// C++: kHue
    Hue,
    /// C++: kSaturation
    Saturation,
    /// C++: kColor
    Color,
    /// C++: kLuminosity
    Luminosity,
}

/// C++: DlClipOp
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClipOp {
    /// C++: kDifference
    Difference,
    /// C++: kIntersect
    Intersect,
}

/// C++: DlPointMode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PointMode {
    /// C++: kPoints
    Points,
    /// C++: kLines
    Lines,
    /// C++: kPolygon
    Polygon,
}

/// C++: DlImageSampling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageSampling {
    /// C++: kNearestNeighbor
    NearestNeighbor,
    /// C++: kLinear
    Linear,
    /// C++: kMipmapLinear
    MipmapLinear,
    /// C++: kCubic
    Cubic,
}

/// C++: DlSrcRectConstraint
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SrcRectConstraint {
    /// C++: kFast
    Fast,
    /// C++: kStrict
    Strict,
}

/// C++: DlFilterMode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterMode {
    /// C++: kNearest
    Nearest,
    /// C++: kLinear
    Linear,
}

// ---------------------------------------------------------------------------
// 占位 trait：对象持有者类型，接口待后续补充，当前为空方法集。
// ---------------------------------------------------------------------------

/// C++: DlColorSource（占位）
pub trait ColorSource {}

/// C++: DlColorFilter（占位）
pub trait ColorFilter {}

/// C++: DlMaskFilter（占位）
pub trait MaskFilter {}

/// C++: DlImageFilter（占位）
pub trait ImageFilter {}

/// C++: DlImage（占位）
pub trait Image {}

/// C++: DlVertices（占位）
pub trait Vertices {}

/// C++: DlText（占位）
pub trait Text {}

/// C++: DisplayList（占位）
pub trait DisplayList {}

/// C++: DlPath（占位）。display_list 自有类型，不是 Impeller 几何别名，
/// 故保留在本模块而非 geometry。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Path;

// ---------------------------------------------------------------------------
// 伴随类型
// ---------------------------------------------------------------------------

/// C++: SaveLayerOptions（占位）。用内部字段表达标志位；
/// `bounds_from_caller` 表示 bounds 是否由录制方显式给出。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SaveLayerOptions {
    bounds_from_caller: bool,
}

impl SaveLayerOptions {
    /// C++: SaveLayerOptions::with_bounds_from_caller()
    #[must_use]
    pub fn with_bounds_from_caller(mut self) -> Self {
        self.bounds_from_caller = true;
        self
    }

    /// C++: SaveLayerOptions::without_bounds_from_caller()
    #[must_use]
    pub fn without_bounds_from_caller(mut self) -> Self {
        self.bounds_from_caller = false;
        self
    }
}

/// C++: drawAtlas 的单个精灵条目。C++ 把 xform/tex/colors 三个数组 +
/// count 摊平传参，Rust 侧合并为切片元素。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasItem {
    pub xform: RSTransform,
    pub tex: Rect,
    /// C++ 的 colors 数组允许为 null，这里按元素表达为 `Option`。
    pub color: Option<Color>,
}

/// C++: DlPaint。`Default` 对应 `DlPaint::kDefault`；receiver 在每份
/// DisplayList 开始时的属性状态必须与之相等（builder 只记录与默认
/// 不同的属性）。
#[derive(Clone)]
pub struct Paint {
    pub anti_alias: bool,
    pub draw_style: DrawStyle,
    pub color: Color,
    pub stroke_width: Scalar,
    pub stroke_miter: Scalar,
    pub stroke_cap: StrokeCap,
    pub stroke_join: StrokeJoin,
    pub color_source: Option<Rc<dyn ColorSource>>,
    pub color_filter: Option<Rc<dyn ColorFilter>>,
    pub invert_colors: bool,
    pub blend_mode: BlendMode,
    pub mask_filter: Option<Rc<dyn MaskFilter>>,
    pub image_filter: Option<Rc<dyn ImageFilter>>,
}

impl std::fmt::Debug for Paint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Rc<dyn ...> 字段只打印是否存在（占位 trait 无 Debug）。
        f.debug_struct("Paint")
            .field("anti_alias", &self.anti_alias)
            .field("draw_style", &self.draw_style)
            .field("color", &self.color)
            .field("stroke_width", &self.stroke_width)
            .field("stroke_miter", &self.stroke_miter)
            .field("stroke_cap", &self.stroke_cap)
            .field("stroke_join", &self.stroke_join)
            .field("color_source", &self.color_source.is_some())
            .field("color_filter", &self.color_filter.is_some())
            .field("invert_colors", &self.invert_colors)
            .field("blend_mode", &self.blend_mode)
            .field("mask_filter", &self.mask_filter.is_some())
            .field("image_filter", &self.image_filter.is_some())
            .finish()
    }
}

impl Default for Paint {
    fn default() -> Self {
        Self {
            anti_alias: false,
            draw_style: DrawStyle::Fill,
            color: Color(0xFF00_0000),
            stroke_width: 0.0,
            stroke_miter: 4.0,
            stroke_cap: StrokeCap::Butt,
            stroke_join: StrokeJoin::Miter,
            color_source: None,
            color_filter: None,
            invert_colors: false,
            blend_mode: BlendMode::SrcOver,
            mask_filter: None,
            image_filter: None,
        }
    }
}

/// C++: DlOpReceiver::kMaxDrawPointsCount。
/// MaxDrawPointsCount * sizeof(DlPoint) 必须小于 1 << 32。
pub const MAX_DRAW_POINTS_COUNT: usize = (1 << 29) - 1;
