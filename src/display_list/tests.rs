//! `OpReceiver` 的 no-op 与计数测试实现，验证 trait 对象安全与默认体行为。

use crate::geometry::{IRect32, Point, Rect, RoundRect, RoundSuperellipse, Scalar};
use super::op_receiver::OpReceiver;
use super::types::{
    AtlasItem, BlendMode, ClipOp, Color, DisplayList, FilterMode, Image, ImageFilter,
    ImageSampling, Path, PointMode, SaveLayerOptions, SrcRectConstraint, Text, Vertices,
};

/// no-op 实现：必需方法全部空体；属性/裁剪/变换组直接继承
/// trait 的空默认体。
#[derive(Default)]
struct NoopReceiver;

impl OpReceiver for NoopReceiver {
    fn save(&mut self) {}

    fn save_layer(
        &mut self,
        _bounds: &Rect,
        _options: SaveLayerOptions,
        _backdrop: Option<&dyn ImageFilter>,
        _backdrop_id: Option<i64>,
    ) {
    }

    fn restore(&mut self) {}

    fn draw_color(&mut self, _color: Color, _mode: BlendMode) {}

    fn draw_paint(&mut self) {}

    fn draw_line(&mut self, _p0: Point, _p1: Point) {}

    fn draw_dashed_line(
        &mut self,
        _p0: Point,
        _p1: Point,
        _on_length: Scalar,
        _off_length: Scalar,
    ) {
    }

    fn draw_rect(&mut self, _rect: &Rect) {}

    fn draw_oval(&mut self, _bounds: &Rect) {}

    fn draw_circle(&mut self, _center: Point, _radius: Scalar) {}

    fn draw_round_rect(&mut self, _rrect: &RoundRect) {}

    fn draw_diff_round_rect(&mut self, _outer: &RoundRect, _inner: &RoundRect) {}

    fn draw_round_superellipse(&mut self, _rse: &RoundSuperellipse) {}

    fn draw_path(&mut self, _path: &Path) {}

    fn draw_arc(
        &mut self,
        _oval_bounds: &Rect,
        _start_degrees: Scalar,
        _sweep_degrees: Scalar,
        _use_center: bool,
    ) {
    }

    fn draw_points(&mut self, _mode: PointMode, _points: &[Point]) {}

    fn draw_vertices(&mut self, _vertices: &dyn Vertices, _mode: BlendMode) {}

    fn draw_image(
        &mut self,
        _image: &dyn Image,
        _point: Point,
        _sampling: ImageSampling,
        _render_with_attributes: bool,
    ) {
    }

    fn draw_image_rect(
        &mut self,
        _image: &dyn Image,
        _src: &Rect,
        _dst: &Rect,
        _sampling: ImageSampling,
        _render_with_attributes: bool,
        _constraint: SrcRectConstraint,
    ) {
    }

    fn draw_image_nine(
        &mut self,
        _image: &dyn Image,
        _center: &IRect32,
        _dst: &Rect,
        _filter: FilterMode,
        _render_with_attributes: bool,
    ) {
    }

    fn draw_atlas(
        &mut self,
        _atlas: &dyn Image,
        _items: &[AtlasItem],
        _mode: BlendMode,
        _sampling: ImageSampling,
        _cull_rect: Option<&Rect>,
        _render_with_attributes: bool,
    ) {
    }

    fn draw_display_list(&mut self, _display_list: &dyn DisplayList, _opacity: Scalar) {}

    fn draw_text(&mut self, _text: &dyn Text, _x: Scalar, _y: Scalar) {}

    fn draw_shadow(
        &mut self,
        _path: &Path,
        _color: Color,
        _elevation: Scalar,
        _transparent_occluder: bool,
        _dpr: Scalar,
    ) {
    }
}

/// 示例：只统计 draw_rect 和 save_layer 的次数。其余必需方法空实现；
/// 属性/裁剪/变换组直接继承 trait 的空默认体（等价 C++
/// IgnoreAttribute/Clip/Transform DispatchHelper 三件套）。
#[derive(Default)]
struct CountingReceiver {
    rect_count: usize,
    layer_count: usize,
}

impl OpReceiver for CountingReceiver {
    fn save(&mut self) {}

    fn save_layer(
        &mut self,
        _bounds: &Rect,
        _options: SaveLayerOptions,
        _backdrop: Option<&dyn ImageFilter>,
        _backdrop_id: Option<i64>,
    ) {
        self.layer_count += 1;
    }

    fn restore(&mut self) {}

    fn draw_color(&mut self, _color: Color, _mode: BlendMode) {}

    fn draw_paint(&mut self) {}

    fn draw_line(&mut self, _p0: Point, _p1: Point) {}

    fn draw_dashed_line(
        &mut self,
        _p0: Point,
        _p1: Point,
        _on_length: Scalar,
        _off_length: Scalar,
    ) {
    }

    fn draw_rect(&mut self, _rect: &Rect) {
        self.rect_count += 1;
    }

    fn draw_oval(&mut self, _bounds: &Rect) {}

    fn draw_circle(&mut self, _center: Point, _radius: Scalar) {}

    fn draw_round_rect(&mut self, _rrect: &RoundRect) {}

    fn draw_diff_round_rect(&mut self, _outer: &RoundRect, _inner: &RoundRect) {}

    fn draw_round_superellipse(&mut self, _rse: &RoundSuperellipse) {}

    fn draw_path(&mut self, _path: &Path) {}

    fn draw_arc(
        &mut self,
        _oval_bounds: &Rect,
        _start_degrees: Scalar,
        _sweep_degrees: Scalar,
        _use_center: bool,
    ) {
    }

    fn draw_points(&mut self, _mode: PointMode, _points: &[Point]) {}

    fn draw_vertices(&mut self, _vertices: &dyn Vertices, _mode: BlendMode) {}

    fn draw_image(
        &mut self,
        _image: &dyn Image,
        _point: Point,
        _sampling: ImageSampling,
        _render_with_attributes: bool,
    ) {
    }

    fn draw_image_rect(
        &mut self,
        _image: &dyn Image,
        _src: &Rect,
        _dst: &Rect,
        _sampling: ImageSampling,
        _render_with_attributes: bool,
        _constraint: SrcRectConstraint,
    ) {
    }

    fn draw_image_nine(
        &mut self,
        _image: &dyn Image,
        _center: &IRect32,
        _dst: &Rect,
        _filter: FilterMode,
        _render_with_attributes: bool,
    ) {
    }

    fn draw_atlas(
        &mut self,
        _atlas: &dyn Image,
        _items: &[AtlasItem],
        _mode: BlendMode,
        _sampling: ImageSampling,
        _cull_rect: Option<&Rect>,
        _render_with_attributes: bool,
    ) {
    }

    fn draw_display_list(&mut self, _display_list: &dyn DisplayList, _opacity: Scalar) {}

    fn draw_text(&mut self, _text: &dyn Text, _x: Scalar, _y: Scalar) {}

    fn draw_shadow(
        &mut self,
        _path: &Path,
        _color: Color,
        _elevation: Scalar,
        _transparent_occluder: bool,
        _dpr: Scalar,
    ) {
    }
}

fn unit_rect() -> Rect {
    Rect {
        left: 0.0,
        top: 0.0,
        right: 1.0,
        bottom: 1.0,
    }
}

#[test]
fn op_receiver_is_object_safe() {
    // Box<dyn OpReceiver> 能编译即证明对象安全。
    let mut receiver: Box<dyn OpReceiver> = Box::new(NoopReceiver);
    // 属性/裁剪/变换组走 trait 空默认体，无需实现。
    receiver.set_color(Color(0xFF00_FF00));
    receiver.set_invert_colors(true);
    receiver.clip_rect(&unit_rect(), ClipOp::Intersect, true);
    receiver.translate(1.0, 2.0);
    receiver.transform_2d_affine(1.0, 0.0, 0.0, 0.0, 1.0, 0.0);
    // 带默认体的 depth 变体转发到必需方法。
    receiver.save_with_depth(3);
    receiver.restore();
}

#[test]
fn dyn_receiver_uses_default_bodies() {
    let mut noop = NoopReceiver;
    let receiver: &mut dyn OpReceiver = &mut noop;
    receiver.set_anti_alias(true);
    receiver.clip_oval(&unit_rect(), ClipOp::Difference, false);
    receiver.scale(2.0, 2.0);
    receiver.save_layer_with_depth(
        &unit_rect(),
        SaveLayerOptions::default().with_bounds_from_caller(),
        BlendMode::SrcOver,
        None,
        None,
        1,
    );
    receiver.restore();
}

#[test]
fn counting_receiver_counts_rects_and_layers() {
    let mut receiver = CountingReceiver::default();
    let rect = unit_rect();
    receiver.save_layer(&rect, SaveLayerOptions::default(), None, None);
    receiver.draw_rect(&rect);
    receiver.draw_rect(&rect);
    receiver.restore();
    assert_eq!(receiver.rect_count, 2);
    assert_eq!(receiver.layer_count, 1);

    // 通过 trait 对象调用同样计数。
    let dyn_receiver: &mut dyn OpReceiver = &mut receiver;
    dyn_receiver.draw_rect(&rect);
    assert_eq!(receiver.rect_count, 3);
}
