//! The one routing function every engine uses for input: it decides, from the scene alone, whether a gesture belongs to the trusted
//! layer or to a client node, so a client can never receive (or steal) what is meant for a trusted surface.
//!
//! Rules, in this order:
//! 1. FOCUS GRAB: while a prompt is open, every `Key` and `TextInput` gesture and every gesture without a position goes to the prompt.
//!    A positioned press OUTSIDE an open prompt (and outside the other trusted regions) still reaches the client: only keys and text
//!    stay grabbed by the prompt.
//! 2. FIRST PICK: a positioned gesture inside the prompt, the safe zone or the frame (in this order) goes to the trusted layer, even
//!    when a client node lies below. The client hit test runs only after the trusted regions missed.
//! 3. Otherwise the client: a positioned gesture goes to the TOPMOST client node whose geometry contains the point (the one drawn
//!    last in `draw_order`); a gesture without a position goes to the focused node (the last one drawn with the focus flag). Nothing
//!    hit means `Dropped`.
//!
//! Pattern: Pure function (scene and raw input in, one routed event out).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::cursor::Cursor;
use crate::event::{Gesture, Point, SceneEvent, TrustedEvent};
use crate::geometry::Geometry;
use crate::node::{StateFlag, TrustedNodeId};
use crate::scene::Scene;

/// An input as the engine host sees it, before routing: a gesture and, for pointer gestures, where it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawInput {
    /// The position, if the gesture has one (pointer gestures).
    pub position: Option<Point>,
    /// The gesture.
    pub gesture: Gesture,
}

/// Where an input goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Routed {
    /// To the trusted layer (the trusted path only).
    Trusted(TrustedEvent),
    /// To a client node.
    Client(SceneEvent),
    /// To nobody.
    Dropped,
}

fn contains(geometry: Geometry, point: Point) -> bool {
    let (x, y) = (i64::from(point.x), i64::from(point.y));
    let (left, top) = (i64::from(geometry.x()), i64::from(geometry.y()));
    x >= left
        && y >= top
        && x < left + i64::from(geometry.width())
        && y < top + i64::from(geometry.height())
}

fn is_text(gesture: &Gesture) -> bool {
    matches!(
        gesture,
        Gesture::Key { .. } | Gesture::TextInput(_) | Gesture::Edited(_) | Gesture::Selected(_)
    )
}

/// Routes one input (rules in the module docs).
#[must_use]
pub fn route_input(scene: &Scene, input: RawInput) -> Routed {
    let trusted = &scene.trusted;
    let RawInput { position, gesture } = input;
    let to_trusted =
        |node: TrustedNodeId, gesture: Gesture| Routed::Trusted(TrustedEvent { node, gesture });
    if let Some(prompt) = trusted.prompt() {
        if position.is_none() || is_text(&gesture) {
            return to_trusted(TrustedNodeId::PROMPT, gesture);
        }
        if position.is_some_and(|point| contains(prompt.geometry, point)) {
            return to_trusted(TrustedNodeId::PROMPT, gesture);
        }
    }
    if let Some(point) = position {
        let zone = trusted.safe_zone().filter(|zone| contains(*zone, point));
        if zone.is_some() {
            return to_trusted(TrustedNodeId::SAFE_ZONE, gesture);
        }
        if trusted
            .frame()
            .is_some_and(|frame| contains(frame.geometry, point))
        {
            return to_trusted(TrustedNodeId::FRAME, gesture);
        }
    }
    let mut nodes = Vec::new();
    scene.root.preorder(&mut nodes);
    let hit = match position {
        Some(point) => nodes
            .iter()
            .rev()
            .find(|node| contains(node.geometry, point)),
        None => nodes
            .iter()
            .rev()
            .find(|node| node.state.has(StateFlag::Focused)),
    };
    hit.map_or(Routed::Dropped, |node| {
        Routed::Client(SceneEvent {
            node: node.id,
            gesture,
        })
    })
}

/// The pointer shape to show at `point` when the client asked for `wanted`: over the prompt, the safe zone and the frame (the trusted
/// regions, the same ones `route_input` picks first) it is always the default arrow, whatever the client asked; elsewhere it is `wanted`.
/// A client can never dress a trusted surface as something else with a pointer shape.
#[must_use]
pub fn cursor_at(scene: &Scene, point: Point, wanted: Cursor) -> Cursor {
    let trusted = &scene.trusted;
    let over_trusted = trusted
        .prompt()
        .is_some_and(|prompt| contains(prompt.geometry, point))
        || trusted
            .safe_zone()
            .is_some_and(|zone| contains(zone, point))
        || trusted
            .frame()
            .is_some_and(|frame| contains(frame.geometry, point));
    if over_trusted {
        Cursor::Default
    } else {
        wanted
    }
}
