//! Rows of the words of the blocks `canvas`, `shape` and `picture-view`: every word reads back to itself, an unknown word is a value
//! (placeholder, fit), never a refusal.
//!
//! Pattern: Round trip rows and boundary rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    CANVAS, PAN_MAX_PX, PICTURE_VIEW, PictureFit, SHAPE, ShapeKind, ZOOM_MAX_PERCENT,
    ZOOM_MIN_PERCENT, pan_px, zoom_percent,
};

#[test]
fn every_shape_word_reads_back_to_itself() {
    for word in [
        "rect", "ellipse", "diamond", "line", "path", "text", "group",
    ] {
        assert_eq!(ShapeKind::from_word(word).word(), Some(word));
    }
}

#[test]
fn an_unknown_shape_word_is_a_placeholder_not_a_refusal() {
    for word in ["", "Rect", "star", "rect ", "trusted-frame"] {
        assert_eq!(ShapeKind::from_word(word), ShapeKind::Unknown);
    }
    assert_eq!(ShapeKind::Unknown.word(), None);
}

#[test]
fn every_fit_word_reads_back_and_an_unknown_one_fits() {
    for word in ["fit", "fill", "actual"] {
        assert_eq!(PictureFit::from_word(word).word(), word);
    }
    assert_eq!(PictureFit::from_word("stretch"), PictureFit::Fit);
    assert_eq!(PictureFit::default(), PictureFit::Fit);
}

#[test]
fn the_block_names_are_one_spelling() {
    assert_eq!(
        (CANVAS, SHAPE, PICTURE_VIEW),
        ("canvas", "shape", "picture-view")
    );
}

#[test]
fn zoom_is_clamped_to_its_bounds_and_never_refused() {
    assert_eq!(zoom_percent(-5), ZOOM_MIN_PERCENT);
    assert_eq!(zoom_percent(0), ZOOM_MIN_PERCENT);
    assert_eq!(zoom_percent(100), 100);
    assert_eq!(zoom_percent(6400), ZOOM_MAX_PERCENT);
    assert_eq!(zoom_percent(6401), ZOOM_MAX_PERCENT);
    assert_eq!(zoom_percent(i64::MAX), ZOOM_MAX_PERCENT);
}

#[test]
fn pan_is_clamped_to_its_bound_in_both_directions() {
    let limit = i32::try_from(PAN_MAX_PX).unwrap();
    assert_eq!(pan_px(0), 0);
    assert_eq!(pan_px(-12), -12);
    assert_eq!(pan_px(i64::from(limit) + 1), limit);
    assert_eq!(pan_px(i64::MIN), -limit);
}
