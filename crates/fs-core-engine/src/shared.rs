//! A shared engine is an engine: `Arc<E>` forwards every method of [`EngineDraw`], the provided ones included, so a connection can
//! hold an engine that other parts of the host share, without a hand-written wrapper that silently misses a method added later.
//!
//! Pattern: Delegation (a blanket impl; every method is forwarded by name, no default is used on the `Arc`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::Arc;

use crate::clip::ClipText;
use crate::cursor::Cursor;
use crate::draw::{DrawTarget, EngineCapabilities, EngineDraw, Frame};
use crate::edit::SetText;
use crate::event::{SceneEvent, TrustedEvent};
use crate::node::NodeId;
use crate::refusal::SceneRefusal;
use crate::scene::CheckedScene;
use crate::trusted::ConnectionAudience;

impl<E: EngineDraw + ?Sized> EngineDraw for Arc<E> {
    fn capabilities(&self) -> EngineCapabilities {
        (**self).capabilities()
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        (**self).draw(target, scene)
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        (**self).deliver_client(target)
    }

    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        (**self).deliver_trusted(target, audience)
    }

    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        (**self).set_text(target, node, text)
    }

    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        (**self).set_cursor(target, cursor);
    }

    fn set_clipboard(&self, target: DrawTarget, text: ClipText) -> Result<(), SceneRefusal> {
        (**self).set_clipboard(target, text)
    }

    fn fit_width(&self, target: DrawTarget, node: NodeId, column: u32) -> Option<u32> {
        (**self).fit_width(target, node, column)
    }

    fn forget(&self, target: DrawTarget) {
        (**self).forget(target);
    }
}
