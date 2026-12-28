//! The window port: what a frontend process needs of an engine that shows a window, in contract types only.
//!
//! Pattern: Port (a trait with data-only types). The window is the engine's own; the event loop belongs to the engine (a Blinc window
//! app owns its loop, a Bevy app owns its own), so this module owns no loop: an engine crate brings its own `run(spec, host)` over the
//! [`WindowHost`] a frontend implements. No engine type and no component crate appears here.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::draw::DrawTarget;
use crate::names::DisplayText;
use crate::route::RawInput;

/// What a frontend wants of its window; the engine maps it to its own window settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowSpec {
    /// The title of the window.
    pub title: DisplayText,
    /// The width in logical pixels.
    pub width: u32,
    /// The height in logical pixels.
    pub height: u32,
    /// May the person resize the window?
    pub resizable: bool,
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
pub trait WindowHost: 'static {
    /// Opens the windows of the host (the first build; draws each window once, so its target is known to the engine).
    ///
    /// # Errors
    /// The words of the failure; the window then shows nothing.
    fn open(&mut self) -> Result<(), String>;

    /// Draws every window again and says whether the window stays.
    ///
    /// # Errors
    /// The words of the failure; the windows keep what they showed.
    fn redraw(&mut self) -> Result<Presenting, String>;

    /// One input for the window of `target` (positions are inside that window). True when the picture may have changed.
    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool;
}
