//! Rows of the shared engine: `Arc<E>` is an engine and forwards every method, the provided one (`fit_width`) included.
//!
//! Pattern: Example-based rows over a recording engine behind an `Arc`, also as a trait object.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::{Arc, Mutex};

use common::{node, scene};
use fs_core_engine::{
    CheckedScene, ClipText, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities, EngineDraw,
    Frame, FrameFormat, MaxSize, NodeId, Revision, SceneEvent, SceneRefusal, SetText, TrustedEvent,
};

/// An engine that writes the name of every method it gets into a list; it measures, so `fit_width` is not the default.
struct Noting(Mutex<Vec<&'static str>>);

impl Noting {
    fn note(&self, name: &'static str) {
        self.0.lock().unwrap().push(name);
    }
}

impl EngineDraw for Noting {
    fn capabilities(&self) -> EngineCapabilities {
        self.note("capabilities");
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
    fn draw(&self, _target: DrawTarget, _scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        self.note("draw");
        Ok(Frame {
            format: FrameFormat::default(),
            width: 1,
            height: 1,
            bytes: Vec::new(),
        })
    }
    fn deliver_client(&self, _target: DrawTarget) -> Vec<SceneEvent> {
        self.note("deliver_client");
        Vec::new()
    }
    fn deliver_trusted(
        &self,
        _target: DrawTarget,
        _audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.note("deliver_trusted");
        Ok(Vec::new())
    }
    fn set_text(
        &self,
        _target: DrawTarget,
        _node: NodeId,
        _text: SetText,
    ) -> Result<(), SceneRefusal> {
        self.note("set_text");
        Ok(())
    }
    fn set_cursor(&self, _target: DrawTarget, _cursor: Cursor) {
        self.note("set_cursor");
    }
    fn set_clipboard(&self, _target: DrawTarget, _text: ClipText) -> Result<(), SceneRefusal> {
        self.note("set_clipboard");
        Ok(())
    }
    fn fit_width(&self, _target: DrawTarget, _node: NodeId, column: u32) -> Option<u32> {
        self.note("fit_width");
        Some(100 + column)
    }
    fn forget(&self, _target: DrawTarget) {
        self.note("forget");
    }
}

fn use_every_method(engine: &impl EngineDraw) {
    let target = DrawTarget(3);
    let _ = engine.capabilities();
    let window = scene(node(1, "window"));
    let _ = engine.draw(
        target,
        window
            .check_for(ConnectionAudience::Compositor)
            .expect("a scene"),
    );
    let _ = engine.deliver_client(target);
    let _ = engine.deliver_trusted(target, ConnectionAudience::Compositor);
    let _ = engine.set_text(
        target,
        NodeId::new(1),
        SetText {
            revision: Revision::first(),
            text: String::new(),
            cursor: None,
        },
    );
    engine.set_cursor(target, Cursor::Text);
    let _ = engine.set_clipboard(target, ClipText::new("x").unwrap());
    assert_eq!(engine.fit_width(target, NodeId::new(1), 4), Some(104));
    engine.forget(target);
}

/// Every method of `EngineDraw`: a method added to the trait is added here and to `use_every_method`.
const ALL: [&str; 9] = [
    "capabilities",
    "draw",
    "deliver_client",
    "deliver_trusted",
    "set_text",
    "set_cursor",
    "set_clipboard",
    "fit_width",
    "forget",
];

#[test]
fn a_shared_engine_forwards_every_method_including_the_provided_one() {
    let inner = Arc::new(Noting(Mutex::new(Vec::new())));
    use_every_method(&Arc::clone(&inner));
    assert_eq!(*inner.0.lock().unwrap(), ALL);
}

#[test]
fn a_shared_trait_object_forwards_every_method_too() {
    let inner = Arc::new(Noting(Mutex::new(Vec::new())));
    let shared: Arc<dyn EngineDraw> = Arc::clone(&inner) as Arc<dyn EngineDraw>;
    use_every_method(&shared);
    assert_eq!(*inner.0.lock().unwrap(), ALL);
}
