//! The conformance row E10: a text the host sets is no move of the person.
//!
//! Pattern: Template Method step (one row of `run_engine`, kept in its own file to keep the rows file short).
//!
//! The port has no way to inject a person's input, so the positive rows (a caret move gives one `Selected`, a masked field none, an
//! `Edited` in the same frame wins) are rows of each engine's own tests; the row here is the one every engine can be asked: `set_text`
//! never comes back as a `Selected`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    DisplayText, DrawTarget, EngineDraw, Gesture, NodeId, Revision, SetText, SlotName, SlotValue,
};

use crate::conformance::{Outcome, draw, scene_of};

/// E10: after the host set a text on a node that has a text slot and the scene was drawn again, the events of the target hold no
/// `Selected` (no echo of `SetText`, also none queued for the next frame). An engine that refuses `set_text` on the probe node is `NotRun`
/// with the code, never a pass.
pub(crate) fn e10(engine: &dyn EngineDraw, block: &str) -> Outcome {
    let target = 21;
    let mut scene = scene_of(block, 64, 32);
    scene.root = scene.root.with_slot(
        SlotName::parse("value").expect("a slot name"),
        SlotValue::Text(DisplayText::new("probe").expect("text")),
    );
    if let Err(refused) = draw(engine, target, &scene) {
        return Outcome::Failed(format!("the probe scene was refused: {:?}", refused.code()));
    }
    let set = SetText {
        revision: Revision::first().next(),
        text: "probe".to_owned(),
        cursor: Some(2),
    };
    if let Err(refused) = engine.set_text(DrawTarget(target), NodeId::new(1), set) {
        engine.forget(DrawTarget(target));
        return Outcome::NotRun(format!("set_text was refused: {:?}", refused.code()));
    }
    if let Err(refused) = draw(engine, target, &scene) {
        return Outcome::Failed(format!(
            "the scene was refused after set_text: {:?}",
            refused.code()
        ));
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
