//! Rows of the fake engine host: the audience comes only from the stamp, a connection is bound to its own targets, and a foreign
//! target gets nothing on all three paths.
//!
//! Pattern: Example-based rows with the real `FakeEngineDraw` behind the host; scan rows with mutants.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

use fs_core_engine_contract::{
    AiMark, BlockName, ConnectionAudience, DisplayText, FrameFace, Geometry, Gesture, IconName,
    LookName, Node, NodeId, Point, RawInput, Scene, SceneCode, TrustedLayer,
};
use fs_core_engine_kit::{FakeEngineDraw, FakeEngineHost, FakeStamp};

fn geometry() -> Geometry {
    Geometry::new(0, 0, 10, 10).unwrap()
}

fn scene(trusted: bool) -> Scene {
    let frame = FrameFace {
        program: DisplayText::new("Tasks").unwrap(),
        icon: IconName::parse("tasks").unwrap(),
        geometry: geometry(),
    };
    let layer = if trusted {
        TrustedLayer::new(frame, AiMark::Absent, geometry(), None)
    } else {
        TrustedLayer::empty()
    };
    let root = Node::new(
        NodeId::new(1),
        BlockName::parse("window").unwrap(),
        geometry(),
    );
    Scene::new(LookName::parse("default").unwrap(), root, layer)
}

fn host() -> FakeEngineHost<FakeEngineDraw> {
    FakeEngineHost::new(FakeEngineDraw::new())
}

fn press() -> RawInput {
    RawInput {
        position: Some(Point { x: 5, y: 0 }),
        gesture: Gesture::Press(Point { x: 5, y: 0 }),
    }
}

#[test]
fn only_the_compositor_stamp_yields_the_compositor_audience() {
    let host = host();
    assert_eq!(
        host.connect(FakeStamp::compositor()).audience(),
        ConnectionAudience::Compositor
    );
    assert_eq!(
        host.connect(FakeStamp::client()).audience(),
        ConnectionAudience::Other
    );
}

#[test]
fn a_client_connection_cannot_draw_a_trusted_layer_but_the_compositor_can() {
    let host = host();
    let (mut client, mut compositor) = (
        host.connect(FakeStamp::client()),
        host.connect(FakeStamp::compositor()),
    );
    let (own_client, own_compositor) = (
        host.open_target(&mut client),
        host.open_target(&mut compositor),
    );
    let refused = host.draw(&client, own_client, &scene(true)).unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedLayerNeedsCompositorAudience
    );
    assert!(host.draw(&client, own_client, &scene(false)).is_ok());
    assert!(host.draw(&compositor, own_compositor, &scene(true)).is_ok());
}

#[test]
fn a_foreign_target_gets_nothing_on_all_three_paths() {
    let host = host();
    let (mut a, mut b) = (
        host.connect(FakeStamp::compositor()),
        host.connect(FakeStamp::compositor()),
    );
    let target_a = host.open_target(&mut a);
    let _target_b = host.open_target(&mut b);
    host.engine().input(target_a, &scene(false), press());
    host.engine().input(target_a, &scene(true), press());
    // B names the target of A.
    assert_eq!(
        host.draw(&b, target_a, &scene(false)).unwrap_err().code(),
        SceneCode::TargetNotYours
    );
    assert_eq!(host.deliver_client(&b, target_a).len(), 0);
    assert_eq!(host.deliver_trusted(&b, target_a).unwrap().len(), 0);
    // A still gets its own events; they were not taken by B.
    assert_eq!(host.deliver_client(&a, target_a).len(), 1);
    assert_eq!(host.deliver_trusted(&a, target_a).unwrap().len(), 1);
}

#[test]
fn trusted_events_need_the_compositor_connection_before_the_target_is_looked_at() {
    let host = host();
    let (mut client, other) = (
        host.connect(FakeStamp::client()),
        host.connect(FakeStamp::client()),
    );
    let own = host.open_target(&mut client);
    for target in [own, fs_core_engine_contract::DrawTarget(999)] {
        let refused = host.deliver_trusted(&client, target).unwrap_err();
        assert_eq!(
            refused.code(),
            SceneCode::TrustedEventsNeedCompositorAudience
        );
    }
    assert!(host.deliver_trusted(&other, own).is_err());
    assert_eq!(
        host.draw(&other, own, &scene(false)).unwrap_err().code(),
        SceneCode::TargetNotYours
    );
}

/// The code lines (no comments) of the host source.
fn code_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("//"))
        .collect()
}

/// Problems with the audience source: the stamp must have exactly one field, a `bool`, and `ConnectionAudience::Compositor` may be
/// written once, inside `connect`.
fn audience_problems(text: &str) -> Vec<String> {
    // a Windows checkout may hold CRLF line ends: the scan reads the text with LF only
    let text = text.replace('\r', "");
    let text = text.as_str();
    let mut problems = Vec::new();
    let start = text.find("pub struct FakeStamp {").expect("the stamp");
    let fields: Vec<&str> = text[start..]
        .lines()
        .skip(1)
        .take_while(|l| !l.starts_with('}'))
        .map(str::trim)
        .collect();
    if fields != ["subject_is_compositor: bool,"] {
        problems.push(format!("stamp fields: {fields:?}"));
    }
    let lines = code_lines(text);
    if lines
        .iter()
        .filter(|l| l.contains("ConnectionAudience::Compositor"))
        .count()
        != 1
    {
        problems.push("Compositor must be built exactly once".to_owned());
    }
    let connect = text
        .find("pub fn connect(")
        .and_then(|s| text[s..].find("\n    }\n").map(|e| &text[s..s + e]));
    if !connect.is_some_and(|body| body.contains("ConnectionAudience::Compositor")) {
        problems.push("Compositor must be built in connect".to_owned());
    }
    problems
}

#[test]
fn the_audience_is_built_only_in_connect_from_one_bool() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/fake_engine_host.rs"
    ))
    .unwrap();
    assert_eq!(audience_problems(&text), Vec::<String>::new());
}

#[test]
fn the_audience_scan_sees_a_second_source() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/fake_engine_host.rs"
    ))
    .unwrap();
    let two_fields = text.replace(
        "subject_is_compositor: bool,",
        "subject_is_compositor: bool,\n    name: String,",
    );
    assert_eq!(audience_problems(&two_fields).len(), 1);
    let second_build = text.replace(
        "fn owns(",
        "fn leak() -> ConnectionAudience { ConnectionAudience::Compositor }\n    fn owns(",
    );
    assert_eq!(audience_problems(&second_build).len(), 1);
}

#[test]
fn the_audience_scan_reads_a_source_with_crlf_line_ends() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/fake_engine_host.rs"
    ))
    .unwrap();
    let crlf = text.replace('\r', "").replace('\n', "\r\n");
    assert_eq!(audience_problems(&crlf), Vec::<String>::new());
}
