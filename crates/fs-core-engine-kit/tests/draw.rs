//! Rows of the fake draw engine: it records a checked scene, answers its fixed frame, refuses an unchecked scene and delivers queued
//! gestures once.
//!
//! Pattern: Fake behind a port.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{
    AiMark, BlockName, ConnectionAudience, DisplayText, DrawTarget, EngineDraw, FrameFace,
    Geometry, Gesture, IconName, LookName, Node, NodeId, Point, RawInput, Scene, SceneCode,
    TrustedLayer,
};
use fs_core_engine_kit::{FAKE_FRAME_BYTES, FakeEngineDraw};

fn scene(root_id: u64) -> Scene {
    let geometry = Geometry::new(0, 0, 10, 10).unwrap();
    let frame = FrameFace {
        program: DisplayText::new("Tasks").unwrap(),
        icon: IconName::parse("tasks").unwrap(),
        geometry,
    };
    let trusted = TrustedLayer::new(frame, AiMark::Present, geometry, None);
    let root = Node::new(
        NodeId::new(root_id),
        BlockName::parse("window").unwrap(),
        geometry,
    );
    Scene::new(LookName::parse("default").unwrap(), root, trusted)
}

#[test]
fn a_checked_scene_is_recorded_and_answered_with_the_fixed_frame() {
    let engine = FakeEngineDraw::new();
    let frame = engine
        .submit(DrawTarget(1), ConnectionAudience::Compositor, &scene(1))
        .unwrap();
    assert_eq!(frame.bytes, FAKE_FRAME_BYTES);
    assert_eq!(engine.drawn(), [scene(1)]);
}

#[test]
fn an_unchecked_scene_is_refused_and_not_recorded() {
    let engine = FakeEngineDraw::new();
    let refused = engine
        .submit(
            DrawTarget(1),
            ConnectionAudience::Compositor,
            &scene(1 << 63),
        )
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::ClientNodeInTrustedRange);
    assert_eq!(engine.drawn().len(), 0);
}

#[test]
fn inputs_are_routed_to_two_paths_and_the_trusted_path_needs_the_compositor() {
    let engine = FakeEngineDraw::new();
    let scene = scene(1);
    let text = Gesture::TextInput(DisplayText::new("x").unwrap());
    // The test scene has no prompt: a press on the node goes to the client path, a press on the frame to the trusted path.
    let press = |x| RawInput {
        position: Some(Point { x, y: 0 }),
        gesture: Gesture::Press(Point { x, y: 0 }),
    };
    engine.input(DrawTarget(1), &scene, press(5));
    engine.input(
        DrawTarget(1),
        &scene,
        RawInput {
            position: None,
            gesture: text,
        },
    );
    assert!(
        engine.deliver_client(DrawTarget(1)).is_empty(),
        "the frame covers the node: the press is trusted, the text has no focus"
    );
    let refused = engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Other)
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedEventsNeedCompositorAudience
    );
    let trusted = engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Compositor)
        .unwrap();
    assert_eq!(trusted.len(), 1);
    assert_eq!(
        engine
            .deliver_trusted(DrawTarget(1), ConnectionAudience::Compositor)
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn a_trusted_layer_from_another_audience_is_refused_and_the_refusal_recorded() {
    let engine = FakeEngineDraw::new();
    let refused = engine
        .submit(DrawTarget(1), ConnectionAudience::Other, &scene(1))
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedLayerNeedsCompositorAudience
    );
    assert_eq!(
        engine.refused(),
        [SceneCode::TrustedLayerNeedsCompositorAudience]
    );
    assert_eq!(engine.drawn().len(), 0);
}

/// A scene whose client node `1` is not covered by the trusted layer (empty layer), so a press on it is a client event.
fn client_only_scene() -> Scene {
    let mut scene = scene(1);
    scene.trusted = TrustedLayer::empty();
    scene
}

fn press_at(x: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y: 0 }),
        gesture: Gesture::Press(Point { x, y: 0 }),
    }
}

#[test]
fn client_events_of_one_target_never_appear_for_another() {
    let engine = FakeEngineDraw::new();
    let (a, b) = (DrawTarget(1), DrawTarget(2));
    engine.input(a, &client_only_scene(), press_at(5));
    assert_eq!(engine.deliver_client(b).len(), 0);
    let own = engine.deliver_client(a);
    assert_eq!(own.len(), 1);
    assert_eq!(engine.deliver_client(a).len(), 0);
}

#[test]
fn trusted_events_of_one_target_never_appear_for_another() {
    let engine = FakeEngineDraw::new();
    let (a, b) = (DrawTarget(1), DrawTarget(2));
    engine.input(a, &scene(1), press_at(5));
    assert_eq!(
        engine
            .deliver_trusted(b, ConnectionAudience::Compositor)
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        engine
            .deliver_trusted(a, ConnectionAudience::Compositor)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn an_unknown_target_answers_an_empty_list_and_the_audience_check_still_comes_first() {
    let engine = FakeEngineDraw::new();
    let unknown = DrawTarget(99);
    assert_eq!(engine.deliver_client(unknown).len(), 0);
    assert_eq!(
        engine
            .deliver_trusted(unknown, ConnectionAudience::Compositor)
            .unwrap()
            .len(),
        0
    );
    let refused = engine
        .deliver_trusted(unknown, ConnectionAudience::Other)
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedEventsNeedCompositorAudience
    );
}

#[test]
fn a_failing_fake_answers_engine_failed_and_records_no_scene() {
    use fs_core_engine_contract::{EngineFailure, engine_failed};
    let engine = FakeEngineDraw::new().failing_with(EngineFailure::DeviceLost);
    let refused = engine
        .submit(DrawTarget(1), ConnectionAudience::Compositor, &scene(1))
        .unwrap_err();
    assert_eq!(refused, engine_failed(EngineFailure::DeviceLost));
    assert_eq!(refused.code(), SceneCode::EngineFailed);
    assert_eq!(engine.drawn().len(), 0);
}

#[test]
fn a_forgotten_target_delivers_nothing_on_both_paths() {
    let engine = FakeEngineDraw::new();
    let target = DrawTarget(1);
    engine.input(target, &scene(1), press_at(5));
    engine.input(target, &client_only_scene(), press_at(5));
    engine.forget(target);
    assert_eq!(engine.deliver_client(target).len(), 0);
    assert_eq!(
        engine
            .deliver_trusted(target, ConnectionAudience::Compositor)
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn forgetting_an_unknown_target_is_a_no_op() {
    let engine = FakeEngineDraw::new();
    let known = DrawTarget(1);
    engine.input(known, &client_only_scene(), press_at(5));
    engine.forget(DrawTarget(99));
    assert_eq!(engine.deliver_client(known).len(), 1);
}

#[test]
fn forgetting_one_target_does_not_touch_another() {
    let engine = FakeEngineDraw::new();
    let (a, b) = (DrawTarget(1), DrawTarget(2));
    engine.input(a, &client_only_scene(), press_at(5));
    engine.input(b, &client_only_scene(), press_at(5));
    engine.input(b, &scene(1), press_at(5));
    engine.forget(a);
    assert_eq!(engine.deliver_client(a).len(), 0);
    assert_eq!(engine.deliver_client(b).len(), 1);
    assert_eq!(
        engine
            .deliver_trusted(b, ConnectionAudience::Compositor)
            .unwrap()
            .len(),
        1
    );
}
