//! The cursor word: which pointer shape the host asks an engine to show over a window. A closed set of five words, no image, no path: the
//! engine maps each word to the shape of its toolkit (or ignores it, a terminal has none).
//!
//! Pattern: Value object (closed enum); the host decides from the `Move` gestures it got, the engine only shows.
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The pointer shape.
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
}
