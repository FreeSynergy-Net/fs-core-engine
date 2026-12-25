//! The trusted layer: the surfaces only the compositor draws (frame with the program identity, the AI mark, the safe zone, the vault
//! and door prompt). The layer is plain data. The ONLY guard is on the engine side: the engine host verifies the stamp of the
//! connection and knows its [`ConnectionAudience`]; `Scene::check_for` refuses a non-empty trusted layer on any other audience. A type
//! cannot stop a client from sending a scene, so no type here pretends to.
//!
//! Pattern: Value object; the rule sits in the engine-side check, not in a token.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::geometry::Geometry;
use crate::names::{DisplayText, IconName};

/// The audience of the connection a scene arrives on. It is data set by the ENGINE host from the verified stamp of the connection;
/// the compositor never makes it up and a client never sends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionAudience {
    /// The connection of the compositor: it may send a trusted layer.
    Compositor,
    /// Any other connection (a client): it may not.
    Other,
}

/// The program identity shown in the frame: its displayed name and its icon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameFace {
    /// The displayed program name.
    pub program: DisplayText,
    /// The icon of the program.
    pub icon: IconName,
    /// Where the frame sits (input there goes to the trusted layer).
    pub geometry: Geometry,
}

/// Whether the AI mark is shown (an AI acts in this window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiMark {
    /// No AI mark.
    Absent,
    /// The AI mark is drawn.
    Present,
}

/// The kind of a trusted prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptKind {
    /// The vault asks for its passphrase.
    Vault,
    /// The door asks for a confirmation.
    Door,
}

/// A trusted prompt (vault or door), drawn by the compositor above everything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromptFace {
    /// Which prompt.
    pub kind: PromptKind,
    /// The displayed title.
    pub title: DisplayText,
    /// Where the prompt sits (input there goes to the trusted layer).
    pub geometry: Geometry,
}

/// The surfaces only the compositor draws; drawn LAST, above every client node and client surface buffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrustedLayer {
    frame: Option<FrameFace>,
    ai_mark: Option<AiMark>,
    safe_zone: Option<Geometry>,
    prompt: Option<PromptFace>,
}

impl TrustedLayer {
    /// The empty layer: nothing trusted is drawn. A client may send it.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// A full trusted layer. Only a connection with the audience `Compositor` may send it (see `Scene::check_for`).
    #[must_use]
    pub fn new(
        frame: FrameFace,
        ai_mark: AiMark,
        safe_zone: Geometry,
        prompt: Option<PromptFace>,
    ) -> Self {
        Self {
            frame: Some(frame),
            ai_mark: Some(ai_mark),
            safe_zone: Some(safe_zone),
            prompt,
        }
    }

    /// Whether nothing trusted is in the layer.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The frame, if any.
    #[must_use]
    pub fn frame(&self) -> Option<&FrameFace> {
        self.frame.as_ref()
    }

    /// The AI mark, if the layer carries one.
    #[must_use]
    pub fn ai_mark(&self) -> Option<AiMark> {
        self.ai_mark
    }

    /// The safe zone: the area the client tree may not cover.
    #[must_use]
    pub fn safe_zone(&self) -> Option<Geometry> {
        self.safe_zone
    }

    /// The prompt, if one is open.
    #[must_use]
    pub fn prompt(&self) -> Option<&PromptFace> {
        self.prompt.as_ref()
    }
}
