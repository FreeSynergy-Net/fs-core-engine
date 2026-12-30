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
fn a_target_or_node_that_does_not_exist_answers_ok_on_the_reference_engine() {
    // the answer must not tell whether another window or node exists: no refusal for an unknown target or node
    let engine = fs_core_engine_kit::ReferenceEngine::drawing(&[]);
    assert!(
        engine
            .set_text(DrawTarget(404), NodeId::new(404), text("x"))
            .is_ok()
    );
}
