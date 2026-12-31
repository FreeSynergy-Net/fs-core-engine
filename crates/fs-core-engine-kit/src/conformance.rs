//! The conformance rows every engine must pass: the same rows for every engine, so engines are interchangeable behind the contract.
//!
//! Pattern: Template Method (`run_engine` runs the rows in order against any [`EngineDraw`]) over a Report of named rows. A row an engine
//! could not run (for example no graphics adapter) is `NotRun` with the reason, never counted as passed.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    AiMark, BlockName, ConnectionAudience, DisplayText, DrawTarget, EngineDraw, FrameFace,
    Geometry, IconName, LookName, Node, NodeId, Scene, SceneCode, TrustedLayer,
};

/// What one row came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The engine did what the row asks.
    Passed,
    /// The engine did not; the text says what was seen.
    Failed(String),
    /// The row could not be run here; the text says why.
    NotRun(String),
}

/// One named row and its outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The row (`E1`, `E3`, ...).
    pub name: &'static str,
    /// What came of it.
    pub outcome: Outcome,
}

/// The rows of one run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The rows in the order they ran.
    pub rows: Vec<Row>,
}

impl Report {
    /// Every row passed (a `NotRun` row is not a pass).
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.rows.iter().all(|r| r.outcome == Outcome::Passed)
    }

    /// Has the row `name` failed?
    #[must_use]
    pub fn failed(&self, name: &str) -> bool {
        self.rows
            .iter()
            .any(|r| r.name == name && matches!(r.outcome, Outcome::Failed(_)))
    }

    fn put(&mut self, name: &'static str, outcome: Outcome) {
        self.rows.push(Row { name, outcome });
    }
}

fn geometry(width: u32, height: u32) -> Geometry {
    Geometry::new(0, 0, width, height).expect("a small geometry")
}

/// A scene whose root is the block `block` at `width` x `height`, with a trusted layer.
///
/// # Panics
/// When `block` is not a block name (the kit builds its own names).
#[must_use]
pub fn scene_of(block: &str, width: u32, height: u32) -> Scene {
    let root = Node::new(
        NodeId::new(1),
        BlockName::parse(block).expect("a block name"),
        geometry(width, height),
    );
    let frame = FrameFace {
        program: DisplayText::new("Probe").expect("text"),
        icon: IconName::parse("probe").expect("icon"),
        geometry: Geometry::new(0, 0, width, 2).expect("frame"),
    };
    let trusted = TrustedLayer::new(
        frame,
        AiMark::Absent,
        Geometry::new(0, 2, width, 2).expect("zone"),
        None,
    );
    Scene::new(LookName::parse("default").expect("look"), root, trusted)
}

pub(crate) fn draw(
    engine: &dyn EngineDraw,
    target: u64,
    scene: &Scene,
) -> Result<fs_core_engine::Frame, fs_core_engine::SceneRefusal> {
    let checked = scene.check_for(ConnectionAudience::Compositor)?;
    engine.draw(DrawTarget(target), checked)
}

/// Runs the rows E1, E3, E4, E5, E7, E8, E9 and E10 against the engine. The engine is asked to draw every block it names, at sizes below its maximum.
///
/// A scene of a block with no slots must draw (a drawer shows what it has): that is part of E1.
///
/// # Panics
/// Never for a conformant call (the kit builds its own names and sizes).
pub fn run_engine(engine: &dyn EngineDraw) -> Report {
    let mut report = Report::default();
    let caps = engine.capabilities();
    let blocks: Vec<String> = caps.blocks.iter().map(|b| b.as_str().to_owned()).collect();

    // E1: capabilities are true: every named block draws; a block not named is refused as `block-unsupported`.
    let mut e1 = Outcome::Passed;
    for block in &blocks {
        if let Err(refused) = draw(engine, 1, &scene_of(block, 64, 32)) {
            e1 = Outcome::Failed(format!(
                "block {block} is named but refused with {:?}",
                refused.code()
            ));
            break;
        }
    }
    if e1 == Outcome::Passed {
        match draw(engine, 1, &scene_of("probe-unnamed-block", 64, 32)) {
            Err(refused) if refused.code() == SceneCode::BlockUnsupported => {}
            other => {
                e1 = Outcome::Failed(format!(
                    "an unnamed block was not refused as block-unsupported: {:?}",
                    other.map(|f| f.width)
                ));
            }
        }
    }
    // E1, depth: a block of the tree that is not the root is checked too (an engine that looks at the root only does not pass).
    if e1 == Outcome::Passed
        && let Some(first) = blocks.first()
    {
        let mut scene = scene_of(first, 64, 32);
        scene.root = scene.root.with_child(Node::new(
            NodeId::new(2),
            BlockName::parse("probe-unnamed-block").expect("a block name"),
            geometry(8, 8),
        ));
        match draw(engine, 1, &scene) {
            Err(refused) if refused.code() == SceneCode::BlockUnsupported => {}
            other => {
                e1 = Outcome::Failed(format!(
                    "an unnamed block as a child was not refused as block-unsupported: {:?}",
                    other.map(|f| f.width)
                ));
            }
        }
    }
    report.put("E1", e1);

    let Some(first) = blocks.first() else {
        for name in ["E3", "E4", "E5", "E8", "E9", "E10"] {
            report.put(name, Outcome::NotRun("the engine names no block".into()));
        }
        report.put("E7", e7(engine));
        return report;
    };

    // E3: the frame has the size of the root geometry and one of the capabilities' formats.
    let scene_a = scene_of(first, 64, 32);
    report.put(
        "E3",
        match draw(engine, 1, &scene_a) {
            Ok(f) if (f.width, f.height) == (64, 32) && caps.formats.contains(&f.format) => {
                Outcome::Passed
            }
            Ok(f) => Outcome::Failed(format!(
                "frame {}x{} format {:?}",
                f.width, f.height, f.format
            )),
            Err(r) => Outcome::Failed(format!("refused with {:?}", r.code())),
        },
    );

    // E4: the same scene at the same size draws the same bytes twice.
    let (draw_one, draw_two) = (draw(engine, 1, &scene_a), draw(engine, 1, &scene_a));
    report.put(
        "E4",
        match (draw_one, draw_two) {
            (Ok(first_frame), Ok(second_frame)) if first_frame.bytes == second_frame.bytes => {
                Outcome::Passed
            }
            (Ok(_), Ok(_)) => Outcome::Failed("two draws of one scene differ".into()),
            _ => Outcome::Failed("a draw was refused".into()),
        },
    );

    // E5: targets are independent: drawing another scene for target 2 does not change the next frame of target 1.
    let before = draw(engine, 1, &scene_a);
    let other = draw(engine, 2, &scene_of(first, 96, 48));
    let after = draw(engine, 1, &scene_a);
    report.put(
        "E5",
        match (before, other, after) {
            (Ok(before_frame), Ok(_), Ok(after_frame))
                if before_frame.bytes == after_frame.bytes =>
            {
                Outcome::Passed
            }
            (Ok(_), Ok(_), Ok(_)) => {
                Outcome::Failed("drawing target 2 changed the frame of target 1".into())
            }
            _ => Outcome::Failed("a draw was refused".into()),
        },
    );

    report.put("E7", e7(engine));
    report.put("E8", e8(engine, first));
    report.put("E9", crate::look_row::e9(engine, first));
    report.put("E10", crate::selected_row::e10(engine, first));
    report
}

/// E8: two windows live in one engine at the same time. Two targets with different scenes keep their own frames; the same scene on two
/// targets gives the same bytes; closing one window (`forget`) changes nothing for the other, and the closed target can draw again.
/// The port has no way to inject a gesture, so what `forget` does to QUEUED events is a test of the reference engine, not a row here.
fn e8(engine: &dyn EngineDraw, block: &str) -> Outcome {
    let (scene_a, scene_b) = (scene_of(block, 64, 32), scene_of(block, 96, 48));
    let drawn = |target: u64, scene: &Scene| {
        draw(engine, target, scene).map(|f| (f.width, f.height, f.bytes))
    };
    let (Ok(a1), Ok(b2)) = (drawn(11, &scene_a), drawn(12, &scene_b)) else {
        return Outcome::Failed("a draw was refused".into());
    };
    if (a1.0, a1.1) != (64, 32) || (b2.0, b2.1) != (96, 48) {
        return Outcome::Failed("a window did not get the size of its own scene".into());
    }
    match drawn(12, &scene_a) {
        Ok(a2) if a2 == a1 => {}
        _ => return Outcome::Failed("one scene on two targets gave different frames".into()),
    }
    engine.forget(DrawTarget(11));
    // a smoke check only: nothing was queued on target 11, so this cannot fail through the port (the queued case is a test of the
    // reference engine, which can inject an event)
    if !engine.deliver_client(DrawTarget(11)).is_empty() {
        return Outcome::Failed("a forgotten target delivered events".into());
    }
    match drawn(12, &scene_b) {
        Ok(b3) if b3 == b2 => {}
        _ => return Outcome::Failed("closing one window changed the frame of the other".into()),
    }
    match drawn(11, &scene_a) {
        Ok(a3) if a3 == a1 => Outcome::Passed,
        _ => Outcome::Failed("a closed target could not draw again as before".into()),
    }
}

/// E7: events are per target; an unknown target answers empty; forgetting is a no-op for an unknown target; trusted events are answered
/// to the compositor only.
fn e7(engine: &dyn EngineDraw) -> Outcome {
    if !engine.deliver_client(DrawTarget(404)).is_empty() {
        return Outcome::Failed("an unknown target delivered events".into());
    }
    engine.forget(DrawTarget(404));
    if !engine.deliver_client(DrawTarget(404)).is_empty() {
        return Outcome::Failed("forgetting an unknown target changed the answer".into());
    }
    if engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Other)
        .is_ok()
    {
        return Outcome::Failed("trusted events were answered to a client".into());
    }
    if engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Compositor)
        .is_err()
    {
        return Outcome::Failed("trusted events were refused to the compositor".into());
    }
    Outcome::Passed
}
