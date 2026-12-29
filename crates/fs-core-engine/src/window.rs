//! The window port: what a frontend process needs of an engine that shows a window, in contract types only.
//!
//! Pattern: Port (a trait with data-only types). The window is the engine's own; the event loop belongs to the engine (a Blinc window
//! app owns its loop, a Bevy app owns its own), so this module owns no loop: an engine crate brings its own `run(spec, host)` over the
//! [`WindowHost`] a frontend implements. No engine type and no component crate appears here.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::draw::DrawTarget;
use crate::names::DisplayText;
use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::route::RawInput;
use crate::window_size::Extent;

/// The smallest side of a window, in logical pixels.
pub const WINDOW_SIDE_MIN: u32 = 64;
/// The largest side of a window, in logical pixels.
pub const WINDOW_SIDE_MAX: u32 = 16_384;

/// What a frontend wants of its window; the engine maps it to its own window settings. Made only by [`WindowSpec::new`], so a size is
/// always inside the bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowSpec {
    title: DisplayText,
    width: u32,
    height: u32,
    resizable: bool,
}

impl WindowSpec {
    /// A window of a title and a size.
    ///
    /// # Errors
    /// `geometry-bad` (with `width`, `height`) when a side is below [`WINDOW_SIDE_MIN`] or above [`WINDOW_SIDE_MAX`].
    pub fn new(
        title: DisplayText,
        width: u32,
        height: u32,
        resizable: bool,
    ) -> Result<Self, SceneRefusal> {
        let ok = |side: u32| (WINDOW_SIDE_MIN..=WINDOW_SIDE_MAX).contains(&side);
        if !ok(width) || !ok(height) {
            return Err(refuse(SceneCode::GeometryBad)
                .with_number("width", u64::from(width))
                .with_number("height", u64::from(height)));
        }
        Ok(Self {
            title,
            width,
            height,
            resizable,
        })
    }

    /// The title of the window.
    #[must_use]
    pub const fn title(&self) -> &DisplayText {
        &self.title
    }

    /// The width in logical pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// The height in logical pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// May the person resize the window?
    #[must_use]
    pub const fn resizable(&self) -> bool {
        self.resizable
    }
}

/// What the host wants after a draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presenting {
    /// Keep the window.
    Keep,
    /// End the loop: the window closes.
    Close,
}

/// The host of a window: the compositor and what it needs, called on the thread of the engine's event loop only.
///
/// An engine's `run(spec, host)` returns when the PERSON closes the window (or the host answers [`Presenting::Close`]): that is the
/// frontend's detach from the program, never the end of the program (the program host keeps running).
pub trait WindowHost: 'static {
    /// Opens the windows of the host (the first build; draws each window once, so its target is known to the engine).
    ///
    /// # Errors
    /// A coded refusal (for a failure of the engine itself `engine-failed`); the window then shows nothing.
    fn open(&mut self) -> Result<(), SceneRefusal>;

    /// Draws every window again and says whether the window stays.
    ///
    /// # Errors
    /// A coded refusal; the windows keep what they showed.
    fn redraw(&mut self) -> Result<Presenting, SceneRefusal>;

    /// One input for the window of `target` (positions are inside that window). True when the picture may have changed.
    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool;

    /// The window of `target` has a new size (after a resize; never a scene event: a client program does not see it, it only gets the
    /// compositor's new layout). The extent is in the unit of the engine and already clamped. True when the picture may have changed. A host
    /// that lays out nothing again keeps its scene (the default).
    fn resized(&mut self, target: DrawTarget, extent: Extent) -> bool {
        let _ = (target, extent);
        false
    }
}
