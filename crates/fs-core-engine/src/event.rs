//! The events the engine hands back: a gesture on a node. A gesture carries only its own data, never a window, a record or an action:
//! what a gesture means is decided above the scene.
//!
//! Pattern: Value object (closed enum of gestures).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::edit::{Edited, Selected};
use crate::names::{DisplayText, KeyName};
use crate::node::{NodeId, TrustedNodeId};

/// A point in logical pixels, relative to the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    /// Horizontal position.
    pub x: i32,
    /// Vertical position.
    pub y: i32,
}

/// What happened to a node. The enum is `#[non_exhaustive]`: a later gesture is an addition, so a `match` needs a wildcard arm (a gesture
/// the reader does not know is not acted on).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Gesture {
    /// The pointer went down.
    Press(Point),
    /// The pointer went up.
    Release(Point),
    /// The pointer moved.
    Move(Point),
    /// The node was asked for its context menu (the secondary pointer button went down, a long press, or the menu key) at this point, where
    /// the menu opens. The engine maps its own input to this one gesture, so no button name of a toolkit enters the contract; a node that
    /// has no menu ignores it, the host decides what a menu holds (a table head: add column, hide column).
    ContextRequest(Point),
    /// The second press of a quick pair on the same spot (the engine counts the time and the distance with the settings of its system, the
    /// host only sees the result): a double click, for example on a column border for the best fit. It comes AFTER the `Press` and
    /// `Release` of that second press, so a host that ignores it sees the same events as before; it is positioned and routed like a press.
    DoubleClick(Point),
    /// A scroll step.
    Scroll {
        /// Horizontal steps.
        horizontal: i32,
        /// Vertical steps.
        vertical: i32,
    },
    /// A key went down. `repeat` is true for the automatic repeats of a held key (never for the first press): a destroying shortcut
    /// must act on the first press only, so a host that handles keys ignores the repeats.
    Key {
        /// The key.
        key: KeyName,
        /// True while the key is held and the system repeats it.
        repeat: bool,
    },
    /// Text was typed.
    TextInput(DisplayText),
    /// The text of an editable node changed (the engine keeps the editing, the host keeps the text; see [`Edited`]).
    Edited(Edited),
    /// The cursor or the selection of an editable node moved without a change of its text (see [`Selected`]). The engine sends it only for a
    /// move the person made (never as an echo of a text the host set), at most one per node per frame, and none in a frame that has an
    /// [`Edited`] (that one carries the cursor and selection). A masked field never sends it. A host may ignore it.
    Selected(Selected),
    /// The node got the focus.
    FocusIn,
    /// The node lost the focus.
    FocusOut,
}

/// One event of a window: the node and the gesture on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneEvent {
    /// The node the gesture happened on.
    pub node: NodeId,
    /// The gesture.
    pub gesture: Gesture,
}

/// One event of the trusted layer: the trusted node and the gesture on it. It travels on its own path and is answered only on the
/// connection of the compositor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedEvent {
    /// The trusted node the gesture happened on.
    pub node: TrustedNodeId,
    /// The gesture.
    pub gesture: Gesture,
}
