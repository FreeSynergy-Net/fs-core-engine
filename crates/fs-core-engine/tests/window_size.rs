//! Tests: the extent of a resize is clamped into the bounds of its unit, a size of another unit is refused, and a drag of many size changes
//! gives one layout.
//!
//! Pattern: Table of cases (a size in, the clamped size out) and a drag row.

use fs_core_engine::{
    CELLS_SIDE_MAX, CELLS_SIDE_MIN, Extent, ResizeLatest, SceneCode, SizeUnit, WINDOW_SIDE_MAX,
    WINDOW_SIDE_MIN,
};

#[test]
fn a_size_inside_the_bounds_is_kept_and_not_marked() {
    let cells = Extent::new(SizeUnit::Cells, 80, 24);
    assert_eq!(
        (cells.width(), cells.height(), cells.was_clamped()),
        (80, 24, false)
    );
    let pixels = Extent::new(SizeUnit::LogicalPixels, 800, 600);
    assert_eq!(
        (pixels.width(), pixels.height(), pixels.was_clamped()),
        (800, 600, false)
    );
}

#[test]
fn a_size_outside_the_bounds_is_clamped_at_both_ends_in_each_unit() {
    let low = Extent::new(SizeUnit::Cells, 0, 0);
    assert_eq!(
        (low.width(), low.height(), low.was_clamped()),
        (CELLS_SIDE_MIN, CELLS_SIDE_MIN, true)
    );
    let high = Extent::new(SizeUnit::Cells, u32::MAX, 5000);
    assert_eq!(
        (high.width(), high.height()),
        (CELLS_SIDE_MAX, CELLS_SIDE_MAX)
    );
    let small = Extent::new(SizeUnit::LogicalPixels, 1, 63);
    assert_eq!(
        (small.width(), small.height()),
        (WINDOW_SIDE_MIN, WINDOW_SIDE_MIN)
    );
    let big = Extent::new(SizeUnit::LogicalPixels, 20_000, u32::MAX);
    assert_eq!(
        (big.width(), big.height()),
        (WINDOW_SIDE_MAX, WINDOW_SIDE_MAX)
    );
}

#[test]
fn an_extent_of_another_unit_than_the_engine_is_refused() {
    let mut latest = ResizeLatest::new(SizeUnit::Cells);
    let refused = latest
        .push(Extent::new(SizeUnit::LogicalPixels, 800, 600))
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::GeometryBad);
    assert!(latest.take().is_none(), "the wrong size was not kept");
}

#[test]
fn a_drag_of_a_hundred_size_changes_is_one_layout_with_the_last_size() {
    let mut latest = ResizeLatest::new(SizeUnit::Cells);
    for step in 0..100u32 {
        latest
            .push(Extent::new(SizeUnit::Cells, 40 + step, 20))
            .expect("a size");
    }
    let taken = latest.take().expect("one size");
    assert_eq!((taken.extent.width(), taken.extent.height()), (139, 20));
    assert!(
        latest.take().is_none(),
        "the next frame has nothing to lay out"
    );
}

#[test]
fn a_clamp_is_reported_once_not_once_per_frame() {
    let mut latest = ResizeLatest::new(SizeUnit::Cells);
    let mut firsts = Vec::new();
    for _ in 0..3 {
        latest
            .push(Extent::new(SizeUnit::Cells, 5000, 24))
            .expect("a size");
        let taken = latest.take().expect("a size");
        assert!(taken.extent.was_clamped());
        firsts.push(taken.first_clamp);
    }
    assert_eq!(firsts, [true, false, false]);
}
