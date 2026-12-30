//! The fake draw engine: records the scenes it was asked to draw and answers one fixed frame.
//!
//! Pattern: Fake (a scripted answer behind a port).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_core_engine::{
    CheckedScene, ClipText, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities, EngineDraw,
    EngineFailure, Frame, FrameFormat, MaxSize, NodeId, RawInput, Routed, Scene, SceneCode,
    SceneEvent, SceneRefusal, SetText, TEXT_MAX_BYTES_CEILING, TrustedEvent, engine_failed, refuse,
    route_input,
};

/// The bytes of the fixed frame.
pub const FAKE_FRAME_BYTES: [u8; 4] = [0x46, 0x41, 0x4b, 0x45];

/// A draw engine that checks every scene with `check_for`, records it (or the refusal code) and answers a fixed frame; raw inputs are routed with `route_input` into a client queue and a trusted queue PER TARGET.
#[derive(Clone, Debug, Default)]
pub struct FakeEngineDraw {
    drawn: Arc<Mutex<Vec<Scene>>>,
    client: Arc<Mutex<HashMap<DrawTarget, Vec<SceneEvent>>>>,
    trusted: Arc<Mutex<HashMap<DrawTarget, Vec<TrustedEvent>>>>,
    refused: Arc<Mutex<Vec<SceneCode>>>,
    texts: Arc<Mutex<Vec<(DrawTarget, NodeId, SetText)>>>,
    cursors: Arc<Mutex<HashMap<DrawTarget, Cursor>>>,
    copies: Arc<Mutex<Vec<(DrawTarget, ClipText)>>>,
    failing: Option<EngineFailure>,
}

impl FakeEngineDraw {
    /// A fake with nothing drawn and no events.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The fake fails every `draw` with `engine-failed` and this failure (the scene is not recorded as drawn).
    #[must_use]
    pub fn failing_with(mut self, failure: EngineFailure) -> Self {
        self.failing = Some(failure);
        self
    }

    /// The scenes drawn so far, in order.
    ///
    /// # Panics
    /// When another thread panicked while holding the record.
    #[must_use]
    pub fn drawn(&self) -> Vec<Scene> {
        self.drawn.lock().expect("fake lock").clone()
    }

    /// The codes of the scenes refused so far, in order.
    ///
    /// # Panics
    /// When another thread panicked while holding the record.
    #[must_use]
    pub fn refused(&self) -> Vec<SceneCode> {
        self.refused.lock().expect("fake lock").clone()
    }

    /// The cursor the host asked for last for `target` (`Cursor::Default` before any ask).
    ///
    /// # Panics
    /// When another thread panicked while holding the record.
    #[must_use]
    pub fn cursor_of(&self, target: DrawTarget) -> Cursor {
        self.cursors
            .lock()
            .expect("fake lock")
            .get(&target)
            .copied()
            .unwrap_or_default()
    }

    /// The texts the host set so far, in order.
    ///
    /// # Panics
    /// When another thread panicked while holding the record.
    #[must_use]
    pub fn texts_set(&self) -> Vec<(DrawTarget, NodeId, SetText)> {
        self.texts.lock().expect("fake lock").clone()
    }

    /// The texts the compositor copied so far, in order (this fake has a clipboard).
    ///
    /// # Panics
    /// When another thread panicked while holding the record.
    #[must_use]
    pub fn copied(&self) -> Vec<(DrawTarget, ClipText)> {
        self.copies.lock().expect("fake lock").clone()
    }

    /// What an engine host does with a scene: `check_for(audience)` first (a refusal is recorded and returned), then `draw`.
    ///
    /// # Errors
    /// Every refusal of `Scene::check_for`.
    ///
    /// # Panics
    /// When another thread panicked while holding a record.
    pub fn submit(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
        scene: &Scene,
    ) -> Result<Frame, SceneRefusal> {
        match scene.check_for(audience) {
            Ok(checked) => self.draw(target, checked),
            Err(refusal) => {
                self.refused.lock().expect("fake lock").push(refusal.code());
                Err(refusal)
            }
        }
    }

    /// Routes one raw input with `route_input` against `scene` and queues the result for `target` on the client path or the trusted path
    /// (`Dropped` queues nothing).
    ///
    /// # Panics
    /// When another thread panicked while holding a queue.
    pub fn input(&self, target: DrawTarget, scene: &Scene, input: RawInput) {
        match route_input(scene, input) {
            Routed::Client(event) => self
                .client
                .lock()
                .expect("fake lock")
                .entry(target)
                .or_default()
                .push(event),
            Routed::Trusted(event) => self
                .trusted
                .lock()
                .expect("fake lock")
                .entry(target)
                .or_default()
                .push(event),
            Routed::Dropped => {}
        }
    }
}

impl EngineDraw for FakeEngineDraw {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: Vec::new(),
            max_size: MaxSize {
                width: 4096,
                height: 4096,
            },
            formats: vec![FrameFormat::JpegXl, FrameFormat::Png],
            looks: Vec::new(),
            profile: fs_core_engine::EngineProfile::default(),
        }
    }

    fn draw(&self, _target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        if let Some(failure) = self.failing {
            return Err(engine_failed(failure));
        }
        self.drawn
            .lock()
            .expect("fake lock")
            .push(scene.scene().clone());
        Ok(Frame {
            format: FrameFormat::default(),
            width: 1,
            height: 1,
            bytes: FAKE_FRAME_BYTES.to_vec(),
        })
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.client
            .lock()
            .expect("fake lock")
            .remove(&target)
            .unwrap_or_default()
    }

    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if audience != ConnectionAudience::Compositor {
            return Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience));
        }
        Ok(self
            .trusted
            .lock()
            .expect("fake lock")
            .remove(&target)
            .unwrap_or_default())
    }

    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        if text.text.len() > TEXT_MAX_BYTES_CEILING {
            return Err(refuse(SceneCode::TextTooLong));
        }
        self.texts
            .lock()
            .expect("fake lock")
            .push((target, node, text));
        Ok(())
    }

    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.cursors
            .lock()
            .expect("fake lock")
            .insert(target, cursor);
    }

    fn set_clipboard(&self, target: DrawTarget, text: ClipText) -> Result<(), SceneRefusal> {
        self.copies.lock().expect("fake lock").push((target, text));
        Ok(())
    }

    fn forget(&self, target: DrawTarget) {
        self.cursors.lock().expect("fake lock").remove(&target);
        self.client.lock().expect("fake lock").remove(&target);
        self.trusted.lock().expect("fake lock").remove(&target);
    }
}
