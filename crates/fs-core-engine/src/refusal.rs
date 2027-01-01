//! The refusals of the scene contract: stable codes with typed parameters, never a sentence (ADR 0057). The program words them under
//! the key `core-engine-error-<code>`.
//!
//! Pattern: Value object + catalog (`ErrorCode` of fs-core-code).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{Coded, ErrorCode};

/// The stable codes of the scene contract. Variants are never renamed or reused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneCode {
    /// `{what}`: a name is empty, too long or not kebab case (`a-z`, `0-9`, single `-`).
    NameBad,
    /// `{length, ceiling}`: a displayed text is above its ceiling.
    TextTooLong,
    /// `{field, value, ceiling}`: a geometry value is above its code ceiling.
    GeometryBad,
    /// `{depth, ceiling}`: the tree is deeper than the bound.
    SceneTooDeep,
    /// `{nodes, ceiling}`: the tree has more nodes than the bound.
    SceneTooLarge,
    /// `{count, ceiling}`: one node has more children or more slots than the bound.
    NodeTooWide,
    /// `{node}`: a client node carries an id of the trusted range.
    ClientNodeInTrustedRange,
    /// `{block}`: a node of the client tree names a block that only the trusted layer may draw.
    TrustedNodeInClientTree,
    /// A non-empty trusted layer arrived on a connection whose audience is not the compositor.
    TrustedLayerNeedsCompositorAudience,
    /// The trusted events were asked for on a connection whose audience is not the compositor.
    TrustedEventsNeedCompositorAudience,
    /// `{node}`: two nodes of the tree have the same id.
    NodeIdTwice,
    /// `{field, value, ceiling}`: a bound given as data is 0 or above its code ceiling.
    BoundsBad,
    /// `{block}`: the engine cannot draw this block name.
    BlockUnsupported,
    /// `{look}`: the engine does not have this look (theme).
    LookUnsupported,
    /// The scene carries a trusted prompt (vault or door) and the engine cannot answer one yet (it has no input): refused before anything is
    /// drawn, so no confirmation is shown nowhere while the compositor thinks it is shown.
    PromptUnsupported,
    /// The data file of an engine profile is not readable: not TOML, or not of the shape `[capabilities]` and `[tokens] required`.
    ProfileUnreadable,
    /// `{capability}`: an engine profile names a capability that does not exist.
    CapabilityUnknown,
    /// `{capability}`: the value of a capability in an engine profile is not `yes` or `no`.
    CapabilityValueBad,
    /// `{token}`: a theme names a token that does not exist.
    TokenUnknown,
    /// `{token}`: a theme names a token twice (a theme says each token once).
    TokenDuplicate,
    /// `{token}`: the value of a token is not of the kind of the token (a colour is `#rrggbb` or `#rrggbbaa`, a length is `<n>px`).
    TokenValueBad,
    /// `{width, height}`: the engine cannot draw at this size.
    SizeUnsupported,
    /// `{failure}`: the engine could not draw this scene for a reason of its own (device lost, out of memory, driver error). The word
    /// is the closed [`EngineFailure`]; no free text, no path. Distinct from `size-unsupported` (the scene asks for more than the
    /// capabilities say) and from the scene refusals (the scene itself is bad).
    EngineFailed,
    /// The connection named a draw target that is not one of its own (opened by another connection or never opened). Answered by the
    /// engine host to `draw`; the event paths answer an empty list instead, so nothing leaks about other windows.
    TargetNotYours,
    /// The engine has no clipboard (the default of the port method): nothing was copied.
    ClipboardUnsupported,
    /// `{what}`: a copied text has a NUL character (`nul`) or is above its ceiling (`too-long`).
    ClipTextBad,
    /// `{count, ceiling}`: a node has more parts entries than its bound, or the scene has more than the scene bound.
    PartsTooMany,
    /// `{offset}`: the text of a shape path breaks the path grammar (or has too many commands) at this byte offset.
    PathBad,
}

impl ErrorCode for SceneCode {
    const PREFIX: &'static str = "core-engine-error-";
    const ALL: &'static [Self] = &[
        Self::NameBad,
        Self::TextTooLong,
        Self::GeometryBad,
        Self::SceneTooDeep,
        Self::SceneTooLarge,
        Self::NodeTooWide,
        Self::ClientNodeInTrustedRange,
        Self::TrustedNodeInClientTree,
        Self::TrustedLayerNeedsCompositorAudience,
        Self::TrustedEventsNeedCompositorAudience,
        Self::NodeIdTwice,
        Self::BoundsBad,
        Self::BlockUnsupported,
        Self::LookUnsupported,
        Self::PromptUnsupported,
        Self::ProfileUnreadable,
        Self::CapabilityUnknown,
        Self::CapabilityValueBad,
        Self::TokenUnknown,
        Self::TokenDuplicate,
        Self::TokenValueBad,
        Self::SizeUnsupported,
        Self::EngineFailed,
        Self::TargetNotYours,
        Self::ClipboardUnsupported,
        Self::ClipTextBad,
        Self::PartsTooMany,
        Self::PathBad,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::NameBad => "name-bad",
            Self::TextTooLong => "text-too-long",
            Self::GeometryBad => "geometry-bad",
            Self::SceneTooDeep => "scene-too-deep",
            Self::SceneTooLarge => "scene-too-large",
            Self::NodeTooWide => "node-too-wide",
            Self::ClientNodeInTrustedRange => "client-node-in-trusted-range",
            Self::TrustedNodeInClientTree => "trusted-node-in-client-tree",
            Self::TrustedLayerNeedsCompositorAudience => "trusted-layer-needs-compositor-audience",
            Self::TrustedEventsNeedCompositorAudience => "trusted-events-need-compositor-audience",
            Self::NodeIdTwice => "node-id-twice",
            Self::BoundsBad => "bounds-bad",
            Self::BlockUnsupported => "block-unsupported",
            Self::LookUnsupported => "look-unsupported",
            Self::PromptUnsupported => "prompt-unsupported",
            Self::ProfileUnreadable => "profile-unreadable",
            Self::CapabilityUnknown => "capability-unknown",
            Self::CapabilityValueBad => "capability-value-bad",
            Self::TokenUnknown => "token-unknown",
            Self::TokenDuplicate => "token-duplicate",
            Self::TokenValueBad => "token-value-bad",
            Self::SizeUnsupported => "size-unsupported",
            Self::EngineFailed => "engine-failed",
            Self::TargetNotYours => "target-not-yours",
            Self::ClipboardUnsupported => "clipboard-unsupported",
            Self::ClipTextBad => "clip-text-bad",
            Self::PartsTooMany => "parts-too-many",
            Self::PathBad => "path-bad",
        }
    }
}

/// A refusal of the scene contract: a code with typed parameters.
pub type SceneRefusal = Coded<SceneCode>;

/// A refusal without parameters.
#[must_use]
pub fn refuse(code: SceneCode) -> SceneRefusal {
    Coded::new(code)
}

/// Why an engine failed on its own. Closed: the one parameter word of `engine-failed`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineFailure {
    /// The graphics device was lost.
    DeviceLost,
    /// The engine ran out of memory.
    OutOfMemory,
    /// The driver reported an error.
    DriverError,
    /// Any other engine-side failure.
    Other,
}

impl EngineFailure {
    /// The kebab-case word of the failure.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DeviceLost => "device-lost",
            Self::OutOfMemory => "out-of-memory",
            Self::DriverError => "driver-error",
            Self::Other => "other",
        }
    }
}

/// The refusal `engine-failed` with its one parameter `failure`.
#[must_use]
pub fn engine_failed(failure: EngineFailure) -> SceneRefusal {
    refuse(SceneCode::EngineFailed).with_text("failure", failure.as_str())
}
