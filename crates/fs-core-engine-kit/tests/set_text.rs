//! Rows of the port method `set_text` on the fake engine: a text is recorded for its target and node, a text over the ceiling is refused with
//! `text-too-long` and recorded nowhere.
//!
//! Pattern: Example-based rows with the real `FakeEngineDraw` behind the port.

use fs_core_engine::{
    DrawTarget, EngineDraw, NodeId, Revision, SceneCode, SetText, TEXT_MAX_BYTES_CEILING,
};
use fs_core_engine_kit::FakeEngineDraw;

fn text(body: &str) -> SetText {
    SetText {
        revision: Revision::first().next(),
        text: body.to_owned(),
        cursor: Some(0),
    }
}

#[test]
fn a_text_is_recorded_for_its_target_and_node() {
    let engine = FakeEngineDraw::new();
    engine
        .set_text(DrawTarget(7), NodeId::new(3), text("hello"))
        .expect("set");
    assert_eq!(
        engine.texts_set(),
        [(DrawTarget(7), NodeId::new(3), text("hello"))]
    );
}

#[test]
fn a_text_over_the_ceiling_is_refused_and_not_recorded() {
    let engine = FakeEngineDraw::new();
    let too_long = "x".repeat(TEXT_MAX_BYTES_CEILING + 1);
    let refusal = engine
        .set_text(DrawTarget(1), NodeId::new(1), text(&too_long))
        .expect_err("refused");
    assert_eq!(refusal.code(), SceneCode::TextTooLong);
    assert_eq!(engine.texts_set(), []);
}

#[test]
fn the_cursor_asked_for_is_kept_per_target_and_forgotten_with_it() {
    use fs_core_engine::Cursor;
    let engine = FakeEngineDraw::new();
    assert_eq!(engine.cursor_of(DrawTarget(1)), Cursor::Default);
    engine.set_cursor(DrawTarget(1), Cursor::ResizeHorizontal);
    engine.set_cursor(DrawTarget(2), Cursor::Text);
    assert_eq!(engine.cursor_of(DrawTarget(1)), Cursor::ResizeHorizontal);
    assert_eq!(engine.cursor_of(DrawTarget(2)), Cursor::Text);
    engine.forget(DrawTarget(1));
    assert_eq!(engine.cursor_of(DrawTarget(1)), Cursor::Default);
    assert_eq!(engine.cursor_of(DrawTarget(2)), Cursor::Text);
}
