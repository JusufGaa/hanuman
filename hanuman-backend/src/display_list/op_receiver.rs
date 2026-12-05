//! The `OpReceiver` trait, ported from Flutter's `flutter::DlOpReceiver`
//! (display_list/dl_op_receiver.h).
//!
//! 契约（对齐 C++ 头文件注释，不可丢失）：
//!
//! - 属性组（`set_*`）设置的值对 DisplayList 的剩余部分持续生效，直到
//!   被另一个修改同一属性的方法覆盖；**属性状态不受 save/restore 影响**。
//!   receiver 开始接收每份 DisplayList 时，属性状态必须等于
//!   [`super::types::Paint::default()`]（C++: DlPaint::kDefault）——
//!   builder 只记录与默认值不同的属性。
//! - 变换（translate/scale/...）与裁剪（clip_*）受 save/restore 管理，
//!   与属性组不同。
//! - `backdrop_id` 用于跨 saveLayer 共享 backdrop 输入；
//!   `max_content_blend_mode`（见 `save_layer_with_depth`）用于决定是否
//!   走高级混合（离屏 pass），不关心的实现可忽略。
//! - 绘制组（`draw_*`）不接收 paint 参数：绘制属性一律取自属性组的
//!   最后一次设置。
//!
//! C++ 中标 `final` 的 legacy 重载 `saveLayer(const DlRect* bounds, ...)`
//! 未翻译，按 flutter issue #144070 的清理方向移除。

use crate::geometry::{IRect32, Point, Rect, RoundRect, RoundSuperellipse, Scalar};
use super::types::{
    AtlasItem, BlendMode, ClipOp, Color, ColorFilter, ColorSource, DisplayList, DrawStyle,
    FilterMode, Image, ImageFilter, ImageSampling, MaskFilter, Path, PointMode, SaveLayerOptions,
    SrcRectConstraint, StrokeCap, StrokeJoin, Text, Vertices,
};

/// C++: flutter::DlOpReceiver 的 Rust 翻译。
pub trait OpReceiver {
    // ------------------------------------------------------------------
    // 属性组：设为全局持续值，不受 save/restore 影响。
    // 空默认体对齐 C++ 的 IgnoreAttributeDispatchHelper：不关心属性的
    // 后端可直接继承；需要属性的后端必须覆写。
    // ------------------------------------------------------------------

    /// C++: setAntiAlias(bool aa)
    fn set_anti_alias(&mut self, _aa: bool) {}

    /// C++: setDrawStyle(DlDrawStyle style)
    fn set_draw_style(&mut self, _style: DrawStyle) {}

    /// C++: setColor(DlColor color)
    fn set_color(&mut self, _color: Color) {}

    /// C++: setStrokeWidth(float width)
    fn set_stroke_width(&mut self, _width: Scalar) {}

    /// C++: setStrokeMiter(float limit)
    fn set_stroke_miter(&mut self, _limit: Scalar) {}

    /// C++: setStrokeCap(DlStrokeCap cap)
    fn set_stroke_cap(&mut self, _cap: StrokeCap) {}

    /// C++: setStrokeJoin(DlStrokeJoin join)
    fn set_stroke_join(&mut self, _join: StrokeJoin) {}

    /// C++: setColorSource(const DlColorSource* source)
    fn set_color_source(&mut self, _source: Option<&dyn ColorSource>) {}

    /// C++: setColorFilter(const DlColorFilter* filter)
    fn set_color_filter(&mut self, _filter: Option<&dyn ColorFilter>) {}

    /// C++: setInvertColors(bool invert)。
    /// 反转所有渲染颜色 RGB 的快捷方式；不被 `set_color_filter` 重置，
    /// 而是与其组合（颜色反转发生在 ColorFilter 之后）。
    fn set_invert_colors(&mut self, _invert: bool) {}

    /// C++: setBlendMode(DlBlendMode mode)
    fn set_blend_mode(&mut self, _mode: BlendMode) {}

    /// C++: setMaskFilter(const DlMaskFilter* filter)
    fn set_mask_filter(&mut self, _filter: Option<&dyn MaskFilter>) {}

    /// C++: setImageFilter(const DlImageFilter* filter)
    fn set_image_filter(&mut self, _filter: Option<&dyn ImageFilter>) {}

    // ------------------------------------------------------------------
    // save / restore：管理变换与裁剪栈（不含属性状态）。
    // ------------------------------------------------------------------

    /// C++: save()
    fn save(&mut self);

    /// C++: save(uint32_t total_content_depth)（默认体虚方法）。
    /// 传入直到下一次 restore 的渲染操作总深度；不关心深度的后端
    /// 无需实现，默认转发到 `save`。
    fn save_with_depth(&mut self, _total_content_depth: u32) {
        self.save();
    }

    /// C++: saveLayer(const DlRect& bounds, const SaveLayerOptions options,
    ///                 const DlImageFilter* backdrop = nullptr,
    ///                 std::optional<int64_t> backdrop_id = std::nullopt)
    ///
    /// `options` 指定回写图层时是否套用现有渲染属性、bounds 来自录制方
    /// 还是由 builder 计算；`backdrop` 非空时用于初始化新图层。
    fn save_layer(
        &mut self,
        bounds: &Rect,
        options: SaveLayerOptions,
        backdrop: Option<&dyn ImageFilter>,
        backdrop_id: Option<i64>,
    );

    /// C++: saveLayer(..., uint32_t total_content_depth,
    ///                 DlBlendMode max_content_blend_mode, ...)（默认体虚方法）。
    /// `total_content_depth` 为到下一次 restore 的渲染操作总深度；
    /// `max_content_blend_mode` 决定是否走高级混合（离屏 pass），
    /// 不关心的实现可忽略，默认转发到 `save_layer`。
    fn save_layer_with_depth(
        &mut self,
        bounds: &Rect,
        options: SaveLayerOptions,
        _max_content_blend_mode: BlendMode,
        backdrop: Option<&dyn ImageFilter>,
        backdrop_id: Option<i64>,
        _total_content_depth: u32,
    ) {
        self.save_layer(bounds, options, backdrop, backdrop_id);
    }

    /// C++: restore()
    fn restore(&mut self);

    // ------------------------------------------------------------------
    // 变换组：所有坐标恒为齐次形式 (x, y, 0, 1)。
    // 变换单个 2D 点只需要 3x3（x' = x*mxx + y*mxy + mxt，
    // y' = x*myx + y*myy + myt，无透视时 w' 恒为 1）；但矩阵级联
    // （4x4 * 4x4）必须保留完整 4x4 才能正确处理透视行，因此只提供
    // 2D 仿射与完整透视两种 dispatch，不提供 3x3 方法，避免调用方
    // 过早裁剪掉透视矩阵。
    // 空默认体对齐 C++ 的 IgnoreTransformDispatchHelper。
    // ------------------------------------------------------------------

    /// C++: translate(DlScalar tx, DlScalar ty)
    fn translate(&mut self, _tx: Scalar, _ty: Scalar) {}

    /// C++: scale(DlScalar sx, DlScalar sy)
    fn scale(&mut self, _sx: Scalar, _sy: Scalar) {}

    /// C++: rotate(DlScalar degrees)
    fn rotate(&mut self, _degrees: Scalar) {}

    /// C++: skew(DlScalar sx, DlScalar sy)
    fn skew(&mut self, _sx: Scalar, _sy: Scalar) {}

    /// C++: transform2DAffine(...)，等价于拼接行主序矩阵：
    /// [ mxx mxy  0  mxt ]
    /// [ myx myy  0  myt ]
    /// [  0   0   1   0  ]
    /// [  0   0   0   1  ]
    fn transform_2d_affine(
        &mut self,
        _mxx: Scalar,
        _mxy: Scalar,
        _mxt: Scalar,
        _myx: Scalar,
        _myy: Scalar,
        _myt: Scalar,
    ) {
    }

    /// C++: transformFullPerspective(...)，等价于拼接完整 4x4 行主序矩阵。
    #[allow(clippy::too_many_arguments)]
    fn transform_full_perspective(
        &mut self,
        _mxx: Scalar,
        _mxy: Scalar,
        _mxz: Scalar,
        _mxt: Scalar,
        _myx: Scalar,
        _myy: Scalar,
        _myz: Scalar,
        _myt: Scalar,
        _mzx: Scalar,
        _mzy: Scalar,
        _mzz: Scalar,
        _mzt: Scalar,
        _mwx: Scalar,
        _mwy: Scalar,
        _mwz: Scalar,
        _mwt: Scalar,
    ) {
    }

    /// C++: transformReset() —— 清空变换栈。
    fn transform_reset(&mut self) {}

    // ------------------------------------------------------------------
    // 裁剪组：受 save/restore 管理。
    // 空默认体对齐 C++ 的 IgnoreClipDispatchHelper。
    // ------------------------------------------------------------------

    /// C++: clipRect(const DlRect& rect, DlClipOp clip_op, bool is_aa)
    fn clip_rect(&mut self, _rect: &Rect, _clip_op: ClipOp, _is_aa: bool) {}

    /// C++: clipOval(const DlRect& bounds, DlClipOp clip_op, bool is_aa)
    fn clip_oval(&mut self, _bounds: &Rect, _clip_op: ClipOp, _is_aa: bool) {}

    /// C++: clipRoundRect(const DlRoundRect& rrect, DlClipOp clip_op, bool is_aa)
    fn clip_round_rect(&mut self, _rrect: &RoundRect, _clip_op: ClipOp, _is_aa: bool) {}

    /// C++: clipRoundSuperellipse(const DlRoundSuperellipse& rse,
    ///                             DlClipOp clip_op, bool is_aa)
    fn clip_round_superellipse(
        &mut self,
        _rse: &RoundSuperellipse,
        _clip_op: ClipOp,
        _is_aa: bool,
    ) {
    }

    /// C++: clipPath(const DlPath& path, DlClipOp clip_op, bool is_aa)
    fn clip_path(&mut self, _path: &Path, _clip_op: ClipOp, _is_aa: bool) {}

    // ------------------------------------------------------------------
    // 绘制组：绘制属性一律取自属性组的最后一次设置（不受 save/restore
    // 影响），方法本身不接收 paint 参数。全部为必需方法（无默认体）。
    // ------------------------------------------------------------------

    /// C++: drawColor(DlColor color, DlBlendMode mode)
    fn draw_color(&mut self, color: Color, mode: BlendMode);

    /// C++: drawPaint()
    fn draw_paint(&mut self);

    /// C++: drawLine(const DlPoint& p0, const DlPoint& p1)
    fn draw_line(&mut self, p0: Point, p1: Point);

    /// C++: drawDashedLine(const DlPoint& p0, const DlPoint& p1,
    ///                      DlScalar on_length, DlScalar off_length)
    fn draw_dashed_line(&mut self, p0: Point, p1: Point, on_length: Scalar, off_length: Scalar);

    /// C++: drawRect(const DlRect& rect)
    fn draw_rect(&mut self, rect: &Rect);

    /// C++: drawOval(const DlRect& bounds)
    fn draw_oval(&mut self, bounds: &Rect);

    /// C++: drawCircle(const DlPoint& center, DlScalar radius)
    fn draw_circle(&mut self, center: Point, radius: Scalar);

    /// C++: drawRoundRect(const DlRoundRect& rrect)
    fn draw_round_rect(&mut self, rrect: &RoundRect);

    /// C++: drawDiffRoundRect(const DlRoundRect& outer, const DlRoundRect& inner)
    fn draw_diff_round_rect(&mut self, outer: &RoundRect, inner: &RoundRect);

    /// C++: drawRoundSuperellipse(const DlRoundSuperellipse& rse)
    fn draw_round_superellipse(&mut self, rse: &RoundSuperellipse);

    /// C++: drawPath(const DlPath& path)
    fn draw_path(&mut self, path: &Path);

    /// C++: drawArc(const DlRect& oval_bounds, DlScalar start_degrees,
    ///               DlScalar sweep_degrees, bool use_center)
    fn draw_arc(
        &mut self,
        oval_bounds: &Rect,
        start_degrees: Scalar,
        sweep_degrees: Scalar,
        use_center: bool,
    );

    /// C++: drawPoints(DlPointMode mode, uint32_t count, const DlPoint points[])
    /// `count` 由切片携带，删除。
    fn draw_points(&mut self, mode: PointMode, points: &[Point]);

    /// C++: drawVertices(const std::shared_ptr<DlVertices>& vertices,
    ///                    DlBlendMode mode)
    fn draw_vertices(&mut self, vertices: &dyn Vertices, mode: BlendMode);

    /// C++: drawImage(const sk_sp<DlImage> image, const DlPoint& point,
    ///                 DlImageSampling sampling, bool render_with_attributes)
    fn draw_image(
        &mut self,
        image: &dyn Image,
        point: Point,
        sampling: ImageSampling,
        render_with_attributes: bool,
    );

    /// C++: drawImageRect(const sk_sp<DlImage> image, const DlRect& src,
    ///                     const DlRect& dst, DlImageSampling sampling,
    ///                     bool render_with_attributes,
    ///                     DlSrcRectConstraint constraint = kFast)
    /// C++ 的默认参数改为显式传参。
    fn draw_image_rect(
        &mut self,
        image: &dyn Image,
        src: &Rect,
        dst: &Rect,
        sampling: ImageSampling,
        render_with_attributes: bool,
        constraint: SrcRectConstraint,
    );

    /// C++: drawImageNine(const sk_sp<DlImage> image, const DlIRect& center,
    ///                     const DlRect& dst, DlFilterMode filter,
    ///                     bool render_with_attributes)
    /// DlIRect = impeller::IRect32（dl_geometry_types.h:28）。
    fn draw_image_nine(
        &mut self,
        image: &dyn Image,
        center: &IRect32,
        dst: &Rect,
        filter: FilterMode,
        render_with_attributes: bool,
    );

    /// C++: drawAtlas(const sk_sp<DlImage> atlas, const DlRSTransform xform[],
    ///                 const DlRect tex[], const DlColor colors[], int count,
    ///                 DlBlendMode mode, DlImageSampling sampling,
    ///                 const DlRect* cull_rect, bool render_with_attributes)
    /// xform/tex/colors 三个数组 + count 合并为 `items: &[AtlasItem]`；
    /// colors 可空表达为 `AtlasItem::color: Option<Color>`；cull_rect 可空
    /// 表达为 `Option<&Rect>`。
    fn draw_atlas(
        &mut self,
        atlas: &dyn Image,
        items: &[AtlasItem],
        mode: BlendMode,
        sampling: ImageSampling,
        cull_rect: Option<&Rect>,
        render_with_attributes: bool,
    );

    /// C++: drawDisplayList(const sk_sp<DisplayList> display_list,
    ///                       DlScalar opacity = SK_Scalar1)
    /// C++ 的默认参数（opacity = 1.0）改为显式传参。
    fn draw_display_list(&mut self, display_list: &dyn DisplayList, opacity: Scalar);

    /// C++: drawText(const std::shared_ptr<DlText>& text,
    ///                DlScalar x, DlScalar y)
    fn draw_text(&mut self, text: &dyn Text, x: Scalar, y: Scalar);

    /// C++: drawShadow(const DlPath& path, const DlColor color,
    ///                  const DlScalar elevation, bool transparent_occluder,
    ///                  DlScalar dpr)
    fn draw_shadow(
        &mut self,
        path: &Path,
        color: Color,
        elevation: Scalar,
        transparent_occluder: bool,
        dpr: Scalar,
    );
}
