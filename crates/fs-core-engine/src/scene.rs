//! The scene of one window: the look, the client tree and the trusted layer, and the check the engine runs before it draws.
//!
//! Pattern: Aggregate with a validating check (stricter yes, weaker never: data bounds sit under code ceilings).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashSet;

use crate::names::LookName;
use crate::node::{Node, NodeId, SlotValue};
use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::trusted::{ConnectionAudience, TrustedLayer};

/// The ceiling of the tree depth in the code.
pub const DEPTH_CODE_CEILING: u32 = 64;
/// The ceiling of the node count in the code.
pub const NODES_CODE_CEILING: u32 = 16_384;
/// The ceiling of the children or slots of one node in the code.
pub const WIDTH_CODE_CEILING: u32 = 1024;
/// The prefix of block names only the trusted layer may draw.
pub const TRUSTED_BLOCK_PREFIX: &str = "trusted-";

/// The bounds a check enforces. Data may set them lower, never above the code ceilings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneBounds {
    depth: u32,
    nodes: u32,
    width: u32,
}

impl SceneBounds {
    /// Bounds from data.
    ///
    /// # Errors
    /// `bounds-bad` (with `field`, `value`, `ceiling`) when a bound is 0 or above its code ceiling.
    pub fn new(depth: u32, nodes: u32, width: u32) -> Result<Self, SceneRefusal> {
        for (field, value, ceiling) in [
            ("depth", depth, DEPTH_CODE_CEILING),
            ("nodes", nodes, NODES_CODE_CEILING),
            ("width", width, WIDTH_CODE_CEILING),
        ] {
            if value == 0 || value > ceiling {
                return Err(refuse(SceneCode::BoundsBad)
                    .with_text("field", field)
                    .with_number("value", u64::from(value))
                    .with_number("ceiling", u64::from(ceiling)));
            }
        }
        Ok(Self {
            depth,
            nodes,
            width,
        })
    }
}

impl Default for SceneBounds {
    fn default() -> Self {
        Self {
            depth: DEPTH_CODE_CEILING,
            nodes: NODES_CODE_CEILING,
            width: WIDTH_CODE_CEILING,
        }
    }
}

/// The whole scene of one window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    /// The look the scene is drawn with.
    pub look: LookName,
    /// The client tree, drawn first.
    pub root: Node,
    /// The trusted layer, drawn last.
    pub trusted: TrustedLayer,
}

struct Walk<'a> {
    bounds: &'a SceneBounds,
    seen: HashSet<NodeId>,
}

impl Walk<'_> {
    fn visit(&mut self, node: &Node, depth: u32) -> Result<(), SceneRefusal> {
        if depth > self.bounds.depth {
            return Err(refuse(SceneCode::SceneTooDeep)
                .with_number("depth", u64::from(depth))
                .with_number("ceiling", u64::from(self.bounds.depth)));
        }
        if node.id.in_trusted_range() {
            return Err(
                refuse(SceneCode::ClientNodeInTrustedRange).with_number("node", node.id.value())
            );
        }
        if node.block.as_str().starts_with(TRUSTED_BLOCK_PREFIX) {
            return Err(
                refuse(SceneCode::TrustedNodeInClientTree).with_text("block", node.block.as_str())
            );
        }
        if !self.seen.insert(node.id) || self.seen.len() as u64 > u64::from(self.bounds.nodes) {
            let code = if self.seen.len() as u64 > u64::from(self.bounds.nodes) {
                SceneCode::SceneTooLarge
            } else {
                SceneCode::NodeIdTwice
            };
            return Err(refuse(code)
                .with_number("node", node.id.value())
                .with_number("ceiling", u64::from(self.bounds.nodes)));
        }
        let width = node.children.len().max(node.slots.len()) as u64;
        if width > u64::from(self.bounds.width) {
            return Err(refuse(SceneCode::NodeTooWide)
                .with_number("count", width)
                .with_number("ceiling", u64::from(self.bounds.width)));
        }
        for slot in &node.slots {
            if let SlotValue::List(items) = &slot.value {
                for item in items {
                    self.visit(item, depth + 1)?;
                }
            }
        }
        for child in &node.children {
            self.visit(child, depth + 1)?;
        }
        Ok(())
    }
}

/// A scene that has passed `Scene::check_for` for one audience. Its fields are private and `Scene::check_for` is the only function that
/// returns one, so no engine can draw a scene without the check. A `CheckedScene` for an audience other than `Compositor` never
/// carries a non-empty trusted layer.
#[derive(Clone, Copy, Debug)]
pub struct CheckedScene<'a> {
    scene: &'a Scene,
    audience: ConnectionAudience,
}

impl<'a> CheckedScene<'a> {
    /// The checked scene.
    #[must_use]
    pub fn scene(&self) -> &'a Scene {
        self.scene
    }

    /// The audience the scene was checked for.
    #[must_use]
    pub fn audience(&self) -> ConnectionAudience {
        self.audience
    }
}

impl Scene {
    /// A scene.
    #[must_use]
    pub fn new(look: LookName, root: Node, trusted: TrustedLayer) -> Self {
        Self {
            look,
            root,
            trusted,
        }
    }

    /// The check every engine calls FIRST: `check()` and the audience rule. A non-empty trusted layer on a connection whose audience is
    /// not `Compositor` is refused. The only way to get a [`CheckedScene`], which is what `EngineDraw::draw` takes.
    ///
    /// # Errors
    /// `trusted-layer-needs-compositor-audience`, and every refusal of [`Scene::check`].
    pub fn check_for(
        &self,
        audience: ConnectionAudience,
    ) -> Result<CheckedScene<'_>, SceneRefusal> {
        if audience != ConnectionAudience::Compositor && !self.trusted.is_empty() {
            return Err(refuse(SceneCode::TrustedLayerNeedsCompositorAudience));
        }
        self.check()?;
        Ok(CheckedScene {
            scene: self,
            audience,
        })
    }

    /// Checks the scene with the code ceilings as bounds.
    ///
    /// # Errors
    /// See [`Scene::check_with`].
    pub fn check(&self) -> Result<(), SceneRefusal> {
        self.check_with(&SceneBounds::default())
    }

    /// Checks the scene: no client node in the trusted id range, no trusted block name in the client tree, no id twice, and the tree
    /// within the bounds.
    ///
    /// # Errors
    /// `client-node-in-trusted-range`, `trusted-node-in-client-tree`, `node-id-twice`, `scene-too-deep`, `scene-too-large`,
    /// `node-too-wide` or `parts-too-many`.
    pub fn check_with(&self, bounds: &SceneBounds) -> Result<(), SceneRefusal> {
        Walk {
            bounds,
            seen: HashSet::new(),
        }
        .visit(&self.root, 1)?;
        crate::parts::check_parts(&self.root)
    }
}
