//! Row of the drawing order: the client tree first (surface buffers included), the trusted layer last. A fake engine records the
//! order of its draw calls.
//!
//! Pattern: Fake (a recording engine behind the port); mutant: put a trusted step before a client node -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::Mutex;

use common::{node, scene};
use fs_core_engine::{
    CheckedScene, ConnectionAudience, DrawStep, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, MaxSize, NodeId, Scene, SceneEvent, SceneRefusal, TrustedEvent, draw_order,
};

/// An engine that draws nothing and records the order it was told to draw in.
struct Recording {
    steps: Mutex<Vec<DrawStep>>,
}

impl EngineDraw for Recording {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: Vec::new(),
            max_size: MaxSize {
                width: 100,
                height: 100,
            },
            formats: vec![FrameFormat::Png],
            looks: Vec::new(),
            profile: fs_core_engine::EngineProfile::default(),
        }
    }
    fn draw(&self, _target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        self.steps.lock().unwrap().extend(draw_order(scene.scene()));
        Ok(Frame {
            format: FrameFormat::default(),
            width: 1,
            height: 1,
            bytes: Vec::new(),
        })
    }
    fn set_text(
        &self,
        _target: DrawTarget,
        _node: NodeId,
        _text: fs_core_engine::SetText,
    ) -> Result<(), SceneRefusal> {
        Ok(())
    }
    fn set_cursor(&self, _target: DrawTarget, _cursor: fs_core_engine::Cursor) {}
    fn deliver_client(&self, _target: DrawTarget) -> Vec<SceneEvent> {
        Vec::new()
    }
    fn deliver_trusted(
        &self,
        _target: DrawTarget,
        _audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        Ok(Vec::new())
    }
    fn forget(&self, _target: DrawTarget) {}
}

/// What an engine host does: check for the audience first, then draw.
fn submit(
    engine: &Recording,
    audience: ConnectionAudience,
    scene: &Scene,
) -> Result<Frame, SceneRefusal> {
    engine.draw(DrawTarget(7), scene.check_for(audience)?)
}

fn is_trusted(step: &DrawStep) -> bool {
    !matches!(step, DrawStep::Node(_) | DrawStep::ClipClientToOutside(_))
}

#[test]
fn the_trusted_layer_is_drawn_last_above_every_client_surface() {
    let root = node(1, "window")
        .with_child(node(2, "video-surface"))
        .with_child(node(3, "three-d-surface").with_child(node(4, "label")));
    let engine = Recording {
        steps: Mutex::new(Vec::new()),
    };
    submit(&engine, ConnectionAudience::Compositor, &scene(root)).unwrap();
    let steps = engine.steps.lock().unwrap().clone();
    let ids: Vec<DrawStep> = [1, 2, 3, 4]
        .map(|id| DrawStep::Node(NodeId::new(id)))
        .to_vec();
    assert!(matches!(steps[0], DrawStep::ClipClientToOutside(_)));
    assert_eq!(steps[1..5], ids[..]);
    assert_eq!(
        steps[5..],
        [
            DrawStep::TrustedFrame,
            DrawStep::TrustedAiMark,
            DrawStep::TrustedSafeZone
        ]
    );
    let first_trusted = steps.iter().position(is_trusted).unwrap();
    assert!(steps[first_trusted..].iter().all(is_trusted));
}

#[test]
fn a_refused_scene_is_not_drawn() {
    let engine = Recording {
        steps: Mutex::new(Vec::new()),
    };
    assert!(
        submit(
            &engine,
            ConnectionAudience::Compositor,
            &scene(node(1 << 63, "window"))
        )
        .is_err()
    );
    assert_eq!(engine.steps.lock().unwrap().len(), 0);
}

#[test]
fn the_clip_precedes_every_client_step_and_is_absent_only_without_a_safe_zone() {
    let steps = draw_order(&scene(node(1, "window").with_child(node(2, "label"))));
    let zone = common::trusted().safe_zone().unwrap();
    assert_eq!(steps[0], DrawStep::ClipClientToOutside(zone));
    let first_node = steps
        .iter()
        .position(|s| matches!(s, DrawStep::Node(_)))
        .unwrap();
    assert!(first_node > 0);
    let mut without_zone = scene(node(1, "window"));
    without_zone.trusted = fs_core_engine::TrustedLayer::empty();
    let steps = draw_order(&without_zone);
    assert_eq!(steps, [DrawStep::Node(NodeId::new(1))]);
}

#[test]
fn an_engine_that_does_not_measure_answers_none_for_the_fit_width_of_any_column() {
    let engine = Recording {
        steps: Mutex::new(Vec::new()),
    };
    for column in [0, 1, u32::MAX] {
        assert_eq!(
            engine.fit_width(DrawTarget(1), NodeId::new(1), column),
            None
        );
    }
}

#[test]
fn an_engine_without_a_clipboard_refuses_with_clipboard_unsupported() {
    let engine = Recording {
        steps: Mutex::new(Vec::new()),
    };
    let refused = engine
        .set_clipboard(DrawTarget(1), fs_core_engine::ClipText::new("x").unwrap())
        .unwrap_err();
    assert_eq!(
        refused.code(),
        fs_core_engine::SceneCode::ClipboardUnsupported
    );
}
