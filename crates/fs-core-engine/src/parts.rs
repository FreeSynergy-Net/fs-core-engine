//! The parts of a block, shown over its picture (outline mode, a developer and designer view): the optional slot value
//! [`SlotValue::Parts`] on a node. Each entry names one part of the node's block, gives the rectangle of the part INSIDE the node (the
//! origin is the top-left corner of the node, so the parts move, scroll and clip with their node) and the one-line effect as plain
//! displayed text, which the compositor resolved from the text object of the part. The engine only draws them (an outline, the name,
//! the effect as a hover tooltip), takes no input for them and sends no event back. An engine that does not know the slot does not draw it
//! (the wildcard arm of its reader): it is no node, so [`crate::draw_order`] never walks it.
//!
//! Bounds (checked by `Scene::check`): at most [`PARTS_PER_NODE_MAX`] entries on a node and [`PARTS_PER_SCENE_MAX`] in a scene. A rect is
//! clamped to the node box when it is read; an entry that does not touch the box at all is dropped.
//!
//! Pattern: Value object (a typed list entry) with a pure reader and a pure bound check.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::geometry::Geometry;
use crate::names::{BlockName, DisplayText};
use crate::node::{Node, SlotValue};
use crate::refusal::{SceneCode, SceneRefusal, refuse};

/// The most entries on one node.
pub const PARTS_PER_NODE_MAX: usize = 64;
/// The most entries in one scene.
pub const PARTS_PER_SCENE_MAX: usize = 1024;

/// One part of a block as the outline mode shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartOutline {
    /// The name of the part: the identifier the block description gives, shown as it is.
    pub name: BlockName,
    /// The rectangle of the part inside the node; the origin is the top-left corner of the node.
    pub rect: Geometry,
    /// What the part does, one line of plain displayed text (the compositor resolved the text object; a missing translation is the key).
    pub effect: DisplayText,
}

/// The entries of a node as the engine draws them: each rect clamped to the node box, an entry outside the box dropped. A node without the
/// slot has none.
#[must_use]
pub fn parts_of(node: &Node) -> Vec<(BlockName, Geometry, DisplayText)> {
    let Some(SlotValue::Parts(entries)) = node.slots.iter().find_map(|s| match &s.value {
        value @ SlotValue::Parts(_) => Some(value),
        _ => None,
    }) else {
        return Vec::new();
    };
    let (box_width, box_height) = (
        i64::from(node.geometry.width()),
        i64::from(node.geometry.height()),
    );
    entries
        .iter()
        .take(PARTS_PER_NODE_MAX)
        .filter_map(|entry| {
            let (x, y) = (i64::from(entry.rect.x()), i64::from(entry.rect.y()));
            let (right, bottom) = (
                x + i64::from(entry.rect.width()),
                y + i64::from(entry.rect.height()),
            );
            let (left, top) = (x.max(0), y.max(0));
            let (right, bottom) = (right.min(box_width), bottom.min(box_height));
            if right <= left || bottom <= top {
                return None;
            }
            let clamped = Geometry::new(
                i32::try_from(left).ok()?,
                i32::try_from(top).ok()?,
                u32::try_from(right - left).ok()?,
                u32::try_from(bottom - top).ok()?,
            )
            .ok()?;
            Some((entry.name.clone(), clamped, entry.effect.clone()))
        })
        .collect()
}

/// The bound check of a whole tree.
///
/// # Errors
/// `parts-too-many` (with `count`, `ceiling`) for a node with more than [`PARTS_PER_NODE_MAX`] entries, a node with a second `Parts` slot
/// (ceiling 1: only the first is read, so a second would escape the bound), or a scene with more than [`PARTS_PER_SCENE_MAX`].
pub(crate) fn check_parts(root: &Node) -> Result<(), SceneRefusal> {
    let mut total = 0usize;
    count(root, &mut total)
}

fn count(node: &Node, total: &mut usize) -> Result<(), SceneRefusal> {
    let mut slots = 0usize;
    for slot in &node.slots {
        match &slot.value {
            SlotValue::Parts(entries) => {
                slots += 1;
                if slots > 1 {
                    return Err(too_many(slots, 1));
                }
                if entries.len() > PARTS_PER_NODE_MAX {
                    return Err(too_many(entries.len(), PARTS_PER_NODE_MAX));
                }
                *total += entries.len();
                if *total > PARTS_PER_SCENE_MAX {
                    return Err(too_many(*total, PARTS_PER_SCENE_MAX));
                }
            }
            SlotValue::List(items) => {
                for item in items {
                    count(item, total)?;
                }
            }
            _ => {}
        }
    }
    for child in &node.children {
        count(child, total)?;
    }
    Ok(())
}

fn too_many(count: usize, ceiling: usize) -> SceneRefusal {
    refuse(SceneCode::PartsTooMany)
        .with_number("count", u64::try_from(count).unwrap_or(u64::MAX))
        .with_number("ceiling", u64::try_from(ceiling).unwrap_or(u64::MAX))
}
