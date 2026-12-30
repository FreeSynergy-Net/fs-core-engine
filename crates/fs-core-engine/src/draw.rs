//! The draw port: what an engine can draw, the one draw call and the order of drawing.
//!
//! Order rule (one definition, [`draw_order`]): the client tree first (pre-order: a node, then the nodes of its slot lists, then its
//! children), the trusted layer LAST. Client surface buffers (3D, video) are nodes of the client tree, so they are always below the
//! trusted layer.
//!
//! Pattern: Port (a trait with data-only types).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::clip::ClipText;
use crate::cursor::Cursor;
use crate::edit::SetText;
use crate::event::{SceneEvent, TrustedEvent};
use crate::geometry::Geometry;
use crate::names::{BlockName, LookName};
use crate::node::NodeId;
use crate::profile::EngineProfile;
use crate::refusal::{SceneCode, SceneRefusal, refuse};
use crate::scene::{CheckedScene, Scene};
use crate::trusted::ConnectionAudience;

/// The format of a drawn frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum FrameFormat {
    /// JPEG XL (the default).
    #[default]
    JpegXl,
    /// PNG (golden pictures).
    Png,
    /// A grid of character cells (a terminal engine): the bytes are the UTF-8 text of the rows, one row per line, no colour; the width and
    /// the height of the frame are counted in cells.
    Cells,
}

/// The largest size a frame may have, per side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaxSize {
    /// Largest width.
    pub width: u32,
    /// Largest height.
    pub height: u32,
}

/// What an engine can draw (answered once).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineCapabilities {
    /// The block names the engine can draw.
    pub blocks: Vec<BlockName>,
    /// The largest frame.
    pub max_size: MaxSize,
    /// The frame formats it can answer.
    pub formats: Vec<FrameFormat>,
    /// The look names the engine has (the themes it can draw a scene in); a scene of another look is refused as `look-unsupported`.
    pub looks: Vec<LookName>,
    /// What the engine shows of the capability words and which tokens it requires (its profile, data of the engine).
    pub profile: EngineProfile,
}

impl EngineCapabilities {
    /// Does the engine have the look `look`?
    #[must_use]
    pub fn has_look(&self, look: &LookName) -> bool {
        self.looks.contains(look)
    }

    /// The check an engine runs before it draws: the look of the scene is one of its looks.
    ///
    /// # Errors
    /// `look-unsupported` (with `look`) when the engine does not have the look of the scene.
    pub fn check_look(&self, scene: &Scene) -> Result<(), SceneRefusal> {
        if self.has_look(&scene.look) {
            Ok(())
        } else {
            Err(refuse(SceneCode::LookUnsupported).with_text("look", scene.look.as_str()))
        }
    }
}

/// The surface a scene is drawn for: opaque, handed out by the compositor; it is no window reference and names no record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DrawTarget(pub u64);

/// A drawn frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// The format of `bytes`.
    pub format: FrameFormat,
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The encoded picture.
    pub bytes: Vec<u8>,
}

/// One step of drawing, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawStep {
    /// The engine's duty: clip everything drawn after this step (the client tree) so that nothing is drawn inside the safe zone.
    ClipClientToOutside(Geometry),
    /// A client node.
    Node(NodeId),
    /// The frame with the program identity.
    TrustedFrame,
    /// The AI mark.
    TrustedAiMark,
    /// The safe zone.
    TrustedSafeZone,
    /// The vault or door prompt (only when one is open).
    TrustedPrompt,
}

/// The order an engine draws a scene in: first the clip of the client tree against the safe zone (when there is one), then the client
/// nodes, then the trusted layer (only the parts that are present).
#[must_use]
pub fn draw_order(scene: &Scene) -> Vec<DrawStep> {
    let trusted = &scene.trusted;
    let mut steps = Vec::new();
    if let Some(zone) = trusted.safe_zone() {
        steps.push(DrawStep::ClipClientToOutside(zone));
    }
    let mut nodes = Vec::new();
    scene.root.preorder(&mut nodes);
    steps.extend(nodes.iter().map(|node| DrawStep::Node(node.id)));
    if trusted.frame().is_some() {
        steps.push(DrawStep::TrustedFrame);
    }
    if trusted.ai_mark().is_some() {
        steps.push(DrawStep::TrustedAiMark);
    }
    if trusted.safe_zone().is_some() {
        steps.push(DrawStep::TrustedSafeZone);
    }
    if trusted.prompt().is_some() {
        steps.push(DrawStep::TrustedPrompt);
    }
    steps
}

/// The draw port of an engine.
///
/// A method added to this trait later (a provided one too) must also be forwarded in `shared.rs` (the impl for `Arc<E>`) and counted in the
/// row `tests/shared_engine.rs`, or a shared engine would silently use the default instead of the engine's own answer.
pub trait EngineDraw {
    /// What the engine can draw.
    fn capabilities(&self) -> EngineCapabilities;

    /// Draws a scene that passed `Scene::check_for(audience)` (the `audience` is set by the engine host from the verified stamp of the
    /// connection, never by the caller), in the order of [`draw_order`], and answers the frame. The engine host calls `check_for` first;
    /// the type [`CheckedScene`] makes it impossible to skip.
    ///
    /// # Errors
    /// `block-unsupported` for a block the engine cannot draw and `size-unsupported` (the scene asks for more than the capabilities say);
    /// `engine-failed` (with the closed `EngineFailure`) when the engine fails for a reason of its own (device lost, out of memory,
    /// driver error): never a scene refusal, because the scene itself is fine.
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal>;

    /// The gestures on client nodes of ONE target since the last call, in order; never an event of another target and never an event
    /// of the trusted layer. The engine keys its queues by [`DrawTarget`]. A target is only ever the caller's own: the engine host binds
    /// each connection to the targets it opened (the compositor passes the target of the window). An unknown target answers an EMPTY
    /// list (the same as a target without events, so the answer does not tell whether another window exists).
    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent>;

    /// The gestures on the trusted layer of ONE target since the last call, in order; answered only on the connection of the compositor
    /// and never for another target. An unknown target answers an empty list, after the audience check.
    ///
    /// # Errors
    /// `trusted-events-need-compositor-audience` when `audience` is not `Compositor` (nothing is taken from the queue).
    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal>;

    /// The host sets the text of an editable node of ONE target (a whole new text with its revision, see [`SetText`]); the engine shows it,
    /// moves the cursor to the one given and from then on reports edits against that revision. An unknown target or node is a no-op
    /// (no refusal, so the answer does not tell whether another window or node exists).
    ///
    /// # Errors
    /// `text-too-long` when the text is above `TEXT_MAX_BYTES_CEILING` (nothing is changed).
    fn set_text(&self, target: DrawTarget, node: NodeId, text: SetText)
    -> Result<(), SceneRefusal>;

    /// The host asks the engine to show this pointer shape over the window of ONE target, until it asks for another (the host decides from the
    /// `Move` gestures it got; the window starts with `Cursor::Default`). An engine without a pointer ignores it. An unknown target is a
    /// no-op (no refusal, so the answer does not tell whether another window exists).
    fn set_cursor(&self, target: DrawTarget, cursor: Cursor);

    /// The compositor, on a person's press (the copy of a grid cell), hands the engine a text for the clipboard of ONE target's window. An
    /// engine without a clipboard keeps the default and refuses; the engine host never calls it for anything a client sent. Only the
    /// copy direction exists: there is no read and no paste.
    ///
    /// # Errors
    /// `clipboard-unsupported` for an engine without a clipboard (the default); an engine may refuse for a reason of its own.
    fn set_clipboard(&self, _target: DrawTarget, _text: ClipText) -> Result<(), SceneRefusal> {
        Err(refuse(SceneCode::ClipboardUnsupported))
    }

    /// The width in logical pixels (padding and the separator of the column head included) of the widest cell of ONE column of the grid
    /// node `node`, as the engine drew it in the last scene of `target`; the host needs it for the best fit of a column, and only an engine
    /// can measure text. `None` when the engine cannot measure, or the target, the node or the column does not exist (one answer for all,
    /// so it does not tell which); the default is `None`, so an engine that does not measure stays as it is.
    fn fit_width(&self, _target: DrawTarget, _node: NodeId, _column: u32) -> Option<u32> {
        None
    }

    /// The engine drops the queues and the state of ONE target (the window is gone). Afterwards `deliver_client` and `deliver_trusted`
    /// answer an empty list for it, the same as for a target that never existed. Forgetting an unknown target is a no-op (no refusal,
    /// so the answer does not tell whether the target existed); forgetting one target never touches another.
    fn forget(&self, target: DrawTarget);
}
