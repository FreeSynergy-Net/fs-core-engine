//! The cursor word: which pointer shape the host asks an engine to show over a window. A set of seven words (more may follow: the enum is non-exhaustive), no image, no path: the
//! engine maps each word to the shape of its toolkit (or ignores it, a terminal has none).
//!
//! Pattern: Value object (non-exhaustive enum); the host decides from the `Move` gestures it got, the engine only shows.
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The pointer shape.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    /// The ordinary arrow.
    #[default]
    Default,
    /// Over something that can be pressed.
    Pointer,
    /// Over text that can be selected or edited.
    Text,
    /// Over a border that resizes left and right (a column border).
    ResizeHorizontal,
    /// Over a border that resizes up and down (a row border).
    ResizeVertical,
    /// Over something that can be picked up and moved (a draggable column head).
    Grab,
    /// While it is being dragged.
    Grabbing,
}
