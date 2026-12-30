//! Tests: the conformance suite passes the fake engine and names the rows a flawed engine fails.

use fs_core_engine::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, LookName, MaxSize, SceneEvent, SceneRefusal, TrustedEvent,
};
use fs_core_engine_kit::{FakeEngineDraw, ReferenceEngine, run_engine, scene_of};

#[test]
fn the_reference_engine_passes_every_row() {
    let report = run_engine(&ReferenceEngine::drawing(&["probe-block"]));
    assert!(report.is_complete(), "{report:?}");
}

#[test]
fn the_recording_fake_is_no_conformant_engine_and_the_suite_says_so() {
    // it names no block and draws anything: E1 fails, E3..E5 cannot run
    let report = run_engine(&FakeEngineDraw::new());
    assert!(report.failed("E1"));
    assert!(!report.is_complete());
}

/// An engine that draws different bytes every time (it counts).
struct Counting(std::sync::atomic::AtomicU8);

impl EngineDraw for Counting {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: vec![BlockName::parse("probe-block").expect("name")],
            max_size: MaxSize {
                width: 512,
                height: 512,
            },
            formats: vec![FrameFormat::Png],
            looks: vec![LookName::parse("default").expect("name")],
            profile: fs_core_engine::EngineProfile::default(),
        }
    }
    fn draw(&self, _target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let root = &scene.scene().root;
        if root.block.as_str() != "probe-block" || !root.children.is_empty() {
            return Err(fs_core_engine::refuse(
                fs_core_engine::SceneCode::BlockUnsupported,
            ));
        }
        let n = self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let g = scene.scene().root.geometry;
        Ok(Frame {
            format: FrameFormat::Png,
            width: g.width(),
            height: g.height(),
            bytes: vec![n],
        })
    }
    fn set_cursor(&self, _t: DrawTarget, _c: fs_core_engine::Cursor) {}

    fn set_text(
        &self,
        _t: DrawTarget,
        _n: fs_core_engine::NodeId,
        _text: fs_core_engine::SetText,
    ) -> Result<(), SceneRefusal> {
        Ok(())
    }
    fn deliver_client(&self, _t: DrawTarget) -> Vec<SceneEvent> {
        Vec::new()
    }
    fn deliver_trusted(
        &self,
        _t: DrawTarget,
        a: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if a == ConnectionAudience::Compositor {
            Ok(Vec::new())
        } else {
            Err(fs_core_engine::refuse(
                fs_core_engine::SceneCode::TrustedEventsNeedCompositorAudience,
            ))
        }
    }
    fn forget(&self, _t: DrawTarget) {}
}

#[test]
fn an_engine_that_does_not_draw_the_same_bytes_twice_fails_e4_and_e5_by_name() {
    let report = run_engine(&Counting(std::sync::atomic::AtomicU8::new(0)));
    assert!(report.failed("E4"));
    assert!(report.failed("E5"));
    assert!(!report.failed("E1"));
    let _ = scene_of("probe-block", 8, 8);
}

/// An engine that looks at the root block only (the flaw of row E1, depth).
struct RootOnly(fs_core_engine_kit::ReferenceEngine);

impl EngineDraw for RootOnly {
    fn capabilities(&self) -> EngineCapabilities {
        self.0.capabilities()
    }
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let g = scene.scene().root.geometry;
        if self
            .0
            .capabilities()
            .blocks
            .contains(&scene.scene().root.block)
        {
            Ok(Frame {
                format: FrameFormat::Png,
                width: g.width(),
                height: g.height(),
                bytes: scene.scene().root.block.as_str().as_bytes().to_vec(),
            })
        } else {
            self.0.draw(target, scene)
        }
    }
    fn set_cursor(&self, _t: DrawTarget, _c: fs_core_engine::Cursor) {}

    fn set_text(
        &self,
        _t: DrawTarget,
        _n: fs_core_engine::NodeId,
        _text: fs_core_engine::SetText,
    ) -> Result<(), SceneRefusal> {
        Ok(())
    }
    fn deliver_client(&self, t: DrawTarget) -> Vec<SceneEvent> {
        self.0.deliver_client(t)
    }
    fn deliver_trusted(
        &self,
        t: DrawTarget,
        a: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.0.deliver_trusted(t, a)
    }
    fn forget(&self, t: DrawTarget) {
        self.0.forget(t);
    }
}

#[test]
fn an_engine_that_checks_the_root_block_only_fails_e1() {
    let report = run_engine(&RootOnly(ReferenceEngine::drawing(&["probe-block"])));
    assert!(report.failed("E1"), "{report:?}");
}

#[test]
fn the_reference_engine_refuses_an_unnamed_block_inside_a_list_slot() {
    use fs_core_engine::{
        ConnectionAudience, DrawTarget, Geometry, Node, NodeId, SceneCode, SlotName, SlotValue,
    };
    let engine = ReferenceEngine::drawing(&["probe-block"]);
    let geometry = Geometry::new(0, 0, 8, 8).expect("geometry");
    let item = Node::new(
        NodeId::new(3),
        BlockName::parse("probe-unnamed-block").expect("name"),
        geometry,
    );
    let mut scene = scene_of("probe-block", 64, 32);
    scene.root = scene.root.with_slot(
        SlotName::parse("items").expect("slot name"),
        SlotValue::List(vec![item]),
    );
    let checked = scene
        .check_for(ConnectionAudience::Compositor)
        .expect("a valid scene");
    let refused = engine.draw(DrawTarget(1), checked).expect_err("refused");
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
}

/// An engine whose frames depend on how many windows were closed so far (a state shared by all windows: the flaw of row E8).
struct SharedAcrossWindows {
    inner: ReferenceEngine,
    closed: std::sync::atomic::AtomicU8,
}

impl EngineDraw for SharedAcrossWindows {
    fn capabilities(&self) -> EngineCapabilities {
        self.inner.capabilities()
    }
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let mut frame = self.inner.draw(target, scene)?;
        frame
            .bytes
            .push(self.closed.load(std::sync::atomic::Ordering::SeqCst));
        Ok(frame)
    }
    fn set_cursor(&self, _t: DrawTarget, _c: fs_core_engine::Cursor) {}

    fn set_text(
        &self,
        _t: DrawTarget,
        _n: fs_core_engine::NodeId,
        _text: fs_core_engine::SetText,
    ) -> Result<(), SceneRefusal> {
        Ok(())
    }
    fn deliver_client(&self, t: DrawTarget) -> Vec<SceneEvent> {
        self.inner.deliver_client(t)
    }
    fn deliver_trusted(
        &self,
        t: DrawTarget,
        a: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.inner.deliver_trusted(t, a)
    }
    fn forget(&self, t: DrawTarget) {
        self.closed
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.inner.forget(t);
    }
}

#[test]
fn an_engine_that_shares_state_across_windows_fails_e8_by_name() {
    let report = run_engine(&SharedAcrossWindows {
        inner: ReferenceEngine::drawing(&["probe-block"]),
        closed: std::sync::atomic::AtomicU8::new(0),
    });
    assert!(report.failed("E8"), "{report:?}");
    assert!(!report.failed("E4") && !report.failed("E5"));
}

#[test]
fn the_reference_engine_passes_the_two_window_row() {
    let report = run_engine(&ReferenceEngine::drawing(&["probe-block"]));
    assert!(report.rows.iter().any(|r| r.name == "E8"));
    assert!(report.is_complete(), "{report:?}");
}

#[test]
fn closing_a_window_drops_its_queued_events_and_leaves_the_other_window_its_own() {
    use fs_core_engine::{Gesture, NodeId};
    let engine = ReferenceEngine::drawing(&["probe-block"]);
    let scroll = |node| SceneEvent {
        node: NodeId::new(node),
        gesture: Gesture::Scroll {
            horizontal: 0,
            vertical: 1,
        },
    };
    engine.queue_event(DrawTarget(11), scroll(1));
    engine.queue_event(DrawTarget(12), scroll(2));
    engine.forget(DrawTarget(11));
    assert_eq!(
        engine.deliver_client(DrawTarget(11)),
        Vec::<SceneEvent>::new()
    );
    assert_eq!(engine.deliver_client(DrawTarget(12)), vec![scroll(2)]);
    assert_eq!(
        engine.deliver_client(DrawTarget(12)),
        Vec::<SceneEvent>::new()
    );
}

#[test]
fn an_engine_that_draws_any_look_fails_e9_by_name() {
    let report = run_engine(&Counting(std::sync::atomic::AtomicU8::new(0)));
    assert!(report.failed("E9"));
}
