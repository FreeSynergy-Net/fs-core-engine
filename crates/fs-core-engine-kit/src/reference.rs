//! The reference engine: the smallest engine that passes every row of the conformance suite. It draws no pixels (its frame bytes are a
//! digest of what was asked), so a flawed engine in a test is this one with one flaw added.
//!
//! Pattern: Fake (a deterministic stand-in behind the port).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, LookName, MaxSize, Node, SceneCode, SceneEvent, SceneRefusal, SlotValue,
    TrustedEvent, refuse,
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

impl ReferenceEngine {
    /// Puts an event on the queue of a target, as a gesture of the window would (the engine of a test has no pointer). The event is
    /// delivered by `deliver_client` and dropped by `forget`.
    pub fn queue_event(&self, target: DrawTarget, event: SceneEvent) {
        self.queues
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(target)
            .or_default()
            .push(event);
    }

    /// The first block of the tree (the node, then its children in order) this engine does not draw.
    fn first_unsupported<'a>(&self, node: &'a Node) -> Option<&'a BlockName> {
        if !self.blocks.contains(&node.block) {
            return Some(&node.block);
        }
        let in_lists = node.slots.iter().filter_map(|slot| match &slot.value {
            SlotValue::List(items) => Some(items),
            _ => None,
        });
        node.children
            .iter()
            .chain(in_lists.flatten())
            .find_map(|child| self.first_unsupported(child))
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
            looks: vec![LookName::parse("default").expect("a look name")],
            profile: fs_core_engine::EngineProfile::default(),
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        self.capabilities().check_look(scene.scene())?;
        let root = &scene.scene().root;
        if let Some(unsupported) = self.first_unsupported(root) {
            return Err(
                refuse(SceneCode::BlockUnsupported).with_text("block", unsupported.as_str())
            );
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

    fn set_text(
        &self,
        _target: DrawTarget,
        _node: fs_core_engine::NodeId,
        text: fs_core_engine::SetText,
    ) -> Result<(), SceneRefusal> {
        // the reference engine keeps no text: it only holds the ceiling of the contract
        if text.text.len() > fs_core_engine::TEXT_MAX_BYTES_CEILING {
            return Err(refuse(SceneCode::TextTooLong));
        }
        Ok(())
    }

    fn set_cursor(&self, _target: DrawTarget, _cursor: fs_core_engine::Cursor) {}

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
