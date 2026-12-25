//! Tests: the conformance suite passes the fake engine and names the rows a flawed engine fails.

use fs_core_engine_contract::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, MaxSize, SceneEvent, SceneRefusal, TrustedEvent,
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
        }
    }
    fn draw(&self, _target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        if scene.scene().root.block.as_str() != "probe-block" {
            return Err(fs_core_engine_contract::refuse(
                fs_core_engine_contract::SceneCode::BlockUnsupported,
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
            Err(fs_core_engine_contract::refuse(
                fs_core_engine_contract::SceneCode::TrustedEventsNeedCompositorAudience,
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
