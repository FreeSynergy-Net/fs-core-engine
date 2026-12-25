//! The reference engine: the smallest engine that passes every row of the conformance suite. It draws no pixels (its frame bytes are a
//! digest of what was asked), so a flawed engine in a test is this one with one flaw added.
//!
//! Pattern: Fake (a deterministic stand-in behind the port).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine_contract::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, MaxSize, SceneCode, SceneEvent, SceneRefusal, TrustedEvent, refuse,
};

/// An engine that draws the blocks it was given, deterministically, and keeps an event queue per target.
#[derive(Debug)]
pub struct ReferenceEngine {
    blocks: Vec<BlockName>,
    queues: Mutex<HashMap<DrawTarget, Vec<SceneEvent>>>,
}

impl ReferenceEngine {
    /// An engine that draws these blocks.
    ///
    /// # Panics
    /// When a name is not a block name.
    #[must_use]
    pub fn drawing(blocks: &[&str]) -> Self {
        Self {
            blocks: blocks
                .iter()
                .map(|b| BlockName::parse(b).expect("a block name"))
                .collect(),
            queues: Mutex::new(HashMap::new()),
        }
    }
}

impl EngineDraw for ReferenceEngine {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: self.blocks.clone(),
            max_size: MaxSize {
                width: 4096,
                height: 4096,
            },
            formats: vec![FrameFormat::Png],
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let root = &scene.scene().root;
        if !self.blocks.contains(&root.block) {
            return Err(refuse(SceneCode::BlockUnsupported).with_text("block", root.block.as_str()));
        }
        self.queues
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(target)
            .or_default();
        let (width, height) = (root.geometry.width(), root.geometry.height());
        let mut bytes = root.block.as_str().as_bytes().to_vec();
        bytes.extend(width.to_le_bytes());
        bytes.extend(height.to_le_bytes());
        Ok(Frame {
            format: FrameFormat::Png,
            width,
            height,
            bytes,
        })
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.queues
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get_mut(&target)
            .map(std::mem::take)
            .unwrap_or_default()
    }

    fn deliver_trusted(
        &self,
        _target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if audience == ConnectionAudience::Compositor {
            Ok(Vec::new())
        } else {
            Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience))
        }
    }

    fn forget(&self, target: DrawTarget) {
        self.queues
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&target);
    }
}
