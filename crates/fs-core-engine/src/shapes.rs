//! The blocks `canvas`, `shape` and `picture-view`: one spelling of their names and of the closed words of their text slots, for the
//! compositor that composes them and the engine that draws them. No new slot value exists: the blocks use Text, Number, Flag and Picture
//! only. The host resolves units and the zoom and pan of a `canvas` into pixels, so the node geometry of a `canvas` is its viewport and
//! each child node is one shape already placed inside it; an engine knows no zoom and no pan of a canvas. A `picture-view` is different:
//! the engine scales and shifts the picture itself, with the bounds [`ZOOM_MIN_PERCENT`], [`ZOOM_MAX_PERCENT`] and [`PAN_MAX_PX`]. [`PAN_MAX_PX`] is only the bound of the input: the engine also clamps the pan to the scaled picture.
//!
//! Slots of `shape`: `kind` (a [`ShapeKind`] word), `label` (Text, for kind `text`), `path` (Text, the grammar of [`crate::parse_path`], at
//! most [`crate::TEXT_MAX`] bytes), `fill` and `stroke` (Text, the NAME of a look token, never a colour value), `selected` (Flag). A token
//! name the look does not have draws the default look, never a refusal; `selected` is drawn as a mark (an outline or handles), never by a
//! colour alone. Slots of `picture-view`: `picture` (Picture), `fit` (a [`PictureFit`] word), `zoom` (Number, whole percent) and `pan-x`,
//! `pan-y` (Number, whole pixels).
//!
//! An unknown word is never a refusal: a `kind` the engine does not know reads as [`ShapeKind::Unknown`] (a placeholder tile) and a `fit`
//! it does not know reads as [`PictureFit::Fit`].
//!
//! Pattern: Closed word set with a total reader (the unknown case is a value, not an error).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The block name of a drawing area; its child nodes are the shapes.
pub const CANVAS: &str = "canvas";

/// The block name of one shape inside a `canvas`.
pub const SHAPE: &str = "shape";

/// The block name of a picture shown with a fit mode, a zoom and a pan.
pub const PICTURE_VIEW: &str = "picture-view";

/// The smallest zoom of a `picture-view`, in whole percent.
pub const ZOOM_MIN_PERCENT: u32 = 1;

/// The largest zoom of a `picture-view`, in whole percent.
pub const ZOOM_MAX_PERCENT: u32 = 6400;

/// The largest pan of a `picture-view` in either direction, in whole pixels.
pub const PAN_MAX_PX: u32 = 65_536;

/// Reads the slot `zoom` of a `picture-view`: the number clamped into `ZOOM_MIN_PERCENT..=ZOOM_MAX_PERCENT` (never a refusal).
#[must_use]
pub fn zoom_percent(value: i64) -> u32 {
    let clamped = value.clamp(i64::from(ZOOM_MIN_PERCENT), i64::from(ZOOM_MAX_PERCENT));
    u32::try_from(clamped).unwrap_or(ZOOM_MIN_PERCENT)
}

/// Reads the slot `pan-x` or `pan-y` of a `picture-view`: the pixels clamped to `-PAN_MAX_PX..=PAN_MAX_PX` (never a refusal).
#[must_use]
pub fn pan_px(value: i64) -> i32 {
    let limit = i64::from(PAN_MAX_PX);
    i32::try_from(value.clamp(-limit, limit)).unwrap_or(0)
}

/// The kind of a shape: the closed words of the slot `kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ShapeKind {
    /// A rectangle.
    Rect,
    /// An ellipse.
    Ellipse,
    /// A diamond.
    Diamond,
    /// A straight line.
    Line,
    /// A path given by the slot `path`.
    Path,
    /// A text given by the slot `label`.
    Text,
    /// A group of shapes drawn together.
    Group,
    /// A word this contract does not know: the engine draws a placeholder tile.
    Unknown,
}

impl ShapeKind {
    /// Reads the word of the slot `kind`; total, an unknown word is [`ShapeKind::Unknown`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word {
            "rect" => Self::Rect,
            "ellipse" => Self::Ellipse,
            "diamond" => Self::Diamond,
            "line" => Self::Line,
            "path" => Self::Path,
            "text" => Self::Text,
            "group" => Self::Group,
            _ => Self::Unknown,
        }
    }

    /// The word of the kind as a host writes it; `None` for [`ShapeKind::Unknown`] (it has no word).
    #[must_use]
    pub const fn word(self) -> Option<&'static str> {
        match self {
            Self::Rect => Some("rect"),
            Self::Ellipse => Some("ellipse"),
            Self::Diamond => Some("diamond"),
            Self::Line => Some("line"),
            Self::Path => Some("path"),
            Self::Text => Some("text"),
            Self::Group => Some("group"),
            Self::Unknown => None,
        }
    }
}

/// How a `picture-view` fits its picture: the closed words of the slot `fit`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PictureFit {
    /// The whole picture is visible inside the node (the default).
    #[default]
    Fit,
    /// The picture covers the node.
    Fill,
    /// The picture at its own size.
    Actual,
}

impl PictureFit {
    /// Reads the word of the slot `fit`; total, an unknown word is [`PictureFit::Fit`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word {
            "fill" => Self::Fill,
            "actual" => Self::Actual,
            _ => Self::Fit,
        }
    }

    /// The word of the fit as a host writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Fit => "fit",
            Self::Fill => "fill",
            Self::Actual => "actual",
        }
    }
}
