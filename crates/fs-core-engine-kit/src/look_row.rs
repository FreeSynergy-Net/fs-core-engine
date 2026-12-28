//! The conformance row E9: the looks an engine names are true.
//!
//! Pattern: Template Method step (one row of `run_engine`, kept in its own file to keep the rows file short).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{EngineDraw, LookName, SceneCode};

use crate::conformance::{Outcome, draw, scene_of};

/// E9: the looks are true: every look the engine names draws a scene, `default` is one of them (the kit's scenes use it), and a look it
/// does not name is refused as `look-unsupported`.
pub(crate) fn e9(engine: &dyn EngineDraw, block: &str) -> Outcome {
    let caps = engine.capabilities();
    let default = LookName::parse("default").expect("look");
    if !caps.looks.contains(&default) {
        return Outcome::Failed("the engine does not name the look `default`".into());
    }
    for look in &caps.looks {
        let mut scene = scene_of(block, 64, 32);
        scene.look = look.clone();
        if let Err(refused) = draw(engine, 1, &scene) {
            return Outcome::Failed(format!(
                "look {} is named but refused with {:?}",
                look.as_str(),
                refused.code()
            ));
        }
    }
    let mut scene = scene_of(block, 64, 32);
    scene.look = LookName::parse("probe-unnamed-look").expect("look");
    match draw(engine, 1, &scene) {
        Err(refused) if refused.code() == SceneCode::LookUnsupported => Outcome::Passed,
        other => Outcome::Failed(format!(
            "an unnamed look was not refused as look-unsupported: {:?}",
            other.map(|f| f.width)
        )),
    }
}
