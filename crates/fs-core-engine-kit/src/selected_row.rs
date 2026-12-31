//! The conformance row E10: a text the host sets is no move of the person.
//!
//! Pattern: Template Method step (one row of `run_engine`, kept in its own file to keep the rows file short).
//!
//! The port has no way to inject a person's input, so the positive rows (a caret move gives one `Selected`, a masked field none, an
//! `Edited` in the same frame wins) are rows of each engine's own tests; the row here is the one every engine can be asked: `set_text`
//! never comes back as a `Selected`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{DrawTarget, EngineDraw, Gesture, NodeId, Revision, SetText};

use crate::conformance::{Outcome, draw, scene_of};

/// E10: after the host set a text on a node of a drawn scene, the events of the target hold no `Selected` (no echo of `SetText`).
pub(crate) fn e10(engine: &dyn EngineDraw, block: &str) -> Outcome {
    let target = 21;
    if let Err(refused) = draw(engine, target, &scene_of(block, 64, 32)) {
        return Outcome::Failed(format!("the probe scene was refused: {:?}", refused.code()));
    }
    let set = SetText {
        revision: Revision::first().next(),
        text: "probe".to_owned(),
        cursor: Some(2),
    };
    if let Err(refused) = engine.set_text(DrawTarget(target), NodeId::new(1), set) {
        return Outcome::Failed(format!("set_text was refused: {:?}", refused.code()));
    }
    let echoed = engine
        .deliver_client(DrawTarget(target))
        .iter()
        .any(|event| matches!(event.gesture, Gesture::Selected(_)));
    engine.forget(DrawTarget(target));
    if echoed {
        Outcome::Failed("set_text came back as a Selected gesture (an echo)".into())
    } else {
        Outcome::Passed
    }
}
