//! Tests of the row E10: the reference engine passes it, and an engine that answers a text the host set with a `Selected` gesture fails it.
//!
//! Pattern: Wrapper over the reference engine that adds one flaw.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    ByteRange, CheckedScene, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities,
    EngineDraw, Frame, Gesture, NodeId, SceneEvent, SceneRefusal, Selected, SetText, TrustedEvent,
};
use fs_core_engine_kit::{ReferenceEngine, run_engine};

#[test]
fn the_reference_engine_passes_e10() {
    let report = run_engine(&ReferenceEngine::drawing(&["probe-block"]));
    assert!(!report.failed("E10"), "{report:?}");
    assert!(report.rows.iter().any(|r| r.name == "E10"), "{report:?}");
}

/// An engine that answers `set_text` with a `Selected` (the echo the contract forbids).
struct Echo(ReferenceEngine);

impl EngineDraw for Echo {
    fn capabilities(&self) -> EngineCapabilities {
        self.0.capabilities()
    }
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        self.0.draw(target, scene)
    }
    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.0.set_cursor(target, cursor);
    }
    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        let cursor = text.cursor.unwrap_or(0);
        let selected = Selected::new(text.revision, cursor, Some(ByteRange::at(cursor)));
        self.0.queue_event(
            target,
            SceneEvent {
                node,
                gesture: Gesture::Selected(selected),
            },
        );
        Ok(())
    }
    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.0.deliver_client(target)
    }
    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.0.deliver_trusted(target, audience)
    }
    fn forget(&self, target: DrawTarget) {
        self.0.forget(target);
    }
}

#[test]
fn an_engine_that_echoes_set_text_as_selected_fails_e10() {
    let report = run_engine(&Echo(ReferenceEngine::drawing(&["probe-block"])));
    assert!(report.failed("E10"), "{report:?}");
}
