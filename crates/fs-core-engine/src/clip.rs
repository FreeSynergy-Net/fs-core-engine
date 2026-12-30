//! The text a person copied: a checked value the compositor hands to an engine's clipboard on a person's press. UTF-8 (a `str`), no NUL, at
//! most one MiB; a longer or NUL-carrying text is refused as `clip-text-bad`. There is no read or paste in this contract.
//!
//! Pattern: Value object (validating constructor; the debug print names the length, never the text, which can be anything a person copied).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fmt;

use crate::refusal::{SceneCode, SceneRefusal, refuse};

/// The largest copied text in bytes (one MiB).
pub const CLIP_TEXT_MAX_BYTES: usize = 1_048_576;

/// A copied text.
#[derive(Clone, PartialEq, Eq)]
pub struct ClipText(String);

impl ClipText {
    /// Checks and keeps the text.
    ///
    /// # Errors
    /// `clip-text-bad` (with `what` = `nul` or `too-long`) for a text with a NUL character or above [`CLIP_TEXT_MAX_BYTES`].
    pub fn new(text: &str) -> Result<Self, SceneRefusal> {
        if text.len() > CLIP_TEXT_MAX_BYTES {
            return Err(refuse(SceneCode::ClipTextBad).with_text("what", "too-long"));
        }
        if text.contains('\0') {
            return Err(refuse(SceneCode::ClipTextBad).with_text("what", "nul"));
        }
        Ok(Self(text.to_owned()))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ClipText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ClipText({} bytes)", self.0.len())
    }
}
