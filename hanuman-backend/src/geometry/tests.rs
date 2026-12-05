use super::{IRect32, Rect, TPoint, TSize};

#[test]
fn make_ltrb_uses_edges_directly() {
    let rect = IRect32::make_ltrb(1, 2, 3, 4);
    assert_eq!(rect.get_ltrb(), [1, 2, 3, 4]);
}

#[test]
fn make_xywh_computes_right_and_bottom() {
    let rect = IRect32::make_xywh(1, 2, 10, 20);
    assert_eq!(rect.get_ltrb(), [1, 2, 11, 22]);
    assert_eq!(rect.get_xywh(), [1, 2, 10, 20]);
}

#[test]
fn make_xywh_saturates_edges() {
    let rect = IRect32::make_xywh(i32::MAX - 1, i32::MAX - 1, 10, 10);
    assert_eq!(
        rect.get_ltrb(),
        [i32::MAX - 1, i32::MAX - 1, i32::MAX, i32::MAX]
    );
}

#[test]
fn make_wh_matches_zero_origin_ltrb_and_xywh() {
    let width = 10;
    let height = 20;

    let wh = IRect32::make_wh(width, height);
    let ltrb = IRect32::make_ltrb(0, 0, width, height);
    let xywh = IRect32::make_xywh(0, 0, width, height);

    assert_eq!(wh, ltrb);
    assert_eq!(wh, xywh);
    assert_eq!(wh.get_ltrb(), [0, 0, width, height]);
    assert_eq!(wh.get_xywh(), [0, 0, width, height]);
}

#[test]
fn make_size_matches_make_wh() {
    let size: TSize<i32> = TSize::new(10, 20);

    assert_eq!(IRect32::make_size(size), IRect32::make_wh(size.width, size.height));
}

#[test]
fn make_origin_size_matches_make_xywh() {
    let origin: TPoint<i32> = TPoint::make_xy(5, 7);
    let size: TSize<i32> = TSize::new(10, 20);

    let rect = IRect32::make_origin_size(origin, size);

    assert_eq!(
        rect,
        IRect32::make_xywh(origin.x, origin.y, size.width, size.height)
    );
    assert_eq!(rect.get_ltrb(), [5, 7, 15, 27]);
}

#[test]
fn scalar_factories_match_integer_shape() {
    let wh = Rect::make_wh(10.0, 20.0);

    assert_eq!(wh, Rect::make_ltrb(0.0, 0.0, 10.0, 20.0));
    assert_eq!(wh, Rect::make_xywh(0.0, 0.0, 10.0, 20.0));
    assert_eq!(wh.get_ltrb(), [0.0, 0.0, 10.0, 20.0]);
}

#[test]
fn contains_point_half_open_and_inclusive() {
    let rect = IRect32::make_ltrb(10, 20, 30, 40);

    assert!(rect.contains_point(TPoint::make_xy(10, 20)));
    assert!(!rect.contains_point(TPoint::make_xy(30, 40)));
    assert!(rect.contains_inclusive(TPoint::make_xy(30, 40)));
    assert!(!rect.contains_point(TPoint::make_xy(9, 20)));
    assert!(!IRect32::make_wh(0, 10).contains_point(TPoint::make_xy(0, 0)));
}

#[test]
fn contains_rect_handles_empty_rects() {
    let rect = IRect32::make_ltrb(10, 20, 30, 40);
    let inner = IRect32::make_ltrb(15, 25, 20, 35);
    let outer = IRect32::make_ltrb(0, 0, 100, 100);
    let empty = IRect32::default();

    assert!(rect.contains_rect(inner));
    assert!(!rect.contains_rect(outer));
    assert!(rect.contains_rect(empty));
    assert!(!empty.contains_rect(empty));
}

#[test]
fn intersection_uses_half_open_edges() {
    let a = IRect32::make_ltrb(0, 0, 10, 10);
    let b = IRect32::make_ltrb(5, 5, 15, 15);
    let touching = IRect32::make_ltrb(10, 0, 20, 10);
    let empty = IRect32::default();

    assert!(a.intersects_with_rect(b));
    assert_eq!(a.intersection(b), Some(IRect32::make_ltrb(5, 5, 10, 10)));
    assert_eq!(a.intersection_or_empty(b), IRect32::make_ltrb(5, 5, 10, 10));
    assert!(!a.intersects_with_rect(touching));
    assert_eq!(a.intersection(touching), None);
    assert_eq!(a.intersection(empty), None);
    assert_eq!(a.intersection_or_empty(touching), empty);
}

#[test]
fn union_ignores_empty_rects() {
    let a = IRect32::make_ltrb(0, 0, 10, 10);
    let b = IRect32::make_ltrb(5, 5, 15, 20);
    let empty = IRect32::default();

    assert_eq!(a.r#union(b), IRect32::make_ltrb(0, 0, 15, 20));
    assert_eq!(a.r#union(empty), a);
    assert_eq!(empty.r#union(a), a);
}

#[test]
fn cutout_handles_edges_and_full_cut() {
    let a = IRect32::make_ltrb(0, 0, 10, 10);
    let empty = IRect32::default();

    assert_eq!(a.cutout(IRect32::make_ltrb(-1, -1, 11, 11)), None);
    assert_eq!(
        a.cutout(IRect32::make_ltrb(-1, -1, 11, 5)),
        Some(IRect32::make_ltrb(0, 5, 10, 10))
    );
    assert_eq!(
        a.cutout(IRect32::make_ltrb(-1, 5, 11, 11)),
        Some(IRect32::make_ltrb(0, 0, 10, 5))
    );
    assert_eq!(
        a.cutout(IRect32::make_ltrb(-1, -1, 5, 11)),
        Some(IRect32::make_ltrb(5, 0, 10, 10))
    );
    assert_eq!(
        a.cutout(IRect32::make_ltrb(5, -1, 11, 11)),
        Some(IRect32::make_ltrb(0, 0, 5, 10))
    );
    assert_eq!(a.cutout(IRect32::make_ltrb(20, 20, 30, 30)), Some(a));
    assert_eq!(a.cutout(empty), Some(a));
    assert_eq!(a.cutout_or_empty(IRect32::make_ltrb(-1, -1, 11, 11)), empty);
}
