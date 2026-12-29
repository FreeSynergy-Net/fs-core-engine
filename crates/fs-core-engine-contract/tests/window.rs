//! Tests: the window port is contract types only, and the engine's look check names the look it refuses.
//!
//! Pattern: Table of cases - each test builds one value and reads the answer.

mod common;

use common::scene;
use fs_core_engine_contract::{
    DisplayText, EngineCapabilities, FrameFormat, LookName, MaxSize, SceneCode, WINDOW_SIDE_MAX,
    WINDOW_SIDE_MIN, WindowSpec,
};

fn capabilities(looks: &[&str]) -> EngineCapabilities {
    EngineCapabilities {
        blocks: Vec::new(),
        max_size: MaxSize {
            width: 100,
            height: 100,
        },
        formats: vec![FrameFormat::Png],
        looks: looks
            .iter()
            .map(|l| LookName::parse(l).expect("a look name"))
            .collect(),
        profile: fs_core_engine_contract::EngineProfile::default(),
    }
}

#[test]
fn a_scene_of_a_look_the_engine_has_passes_the_look_check() {
    let drawn = scene(common::node(1, "panel"));
    assert!(capabilities(&["default"]).check_look(&drawn).is_ok());
}

#[test]
fn a_scene_of_a_look_the_engine_has_not_is_refused_with_the_look() {
    let drawn = scene(common::node(1, "panel"));
    let refused = capabilities(&["night"]).check_look(&drawn).unwrap_err();
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
}

#[test]
fn an_engine_with_no_look_has_none() {
    assert!(!capabilities(&[]).has_look(&LookName::parse("default").expect("a look name")));
}

fn title() -> DisplayText {
    DisplayText::new("Tasks").expect("text")
}

#[test]
fn a_window_spec_carries_a_displayed_title_and_a_size() {
    let spec = WindowSpec::new(title(), 640, 480, false).expect("a spec");
    assert_eq!((spec.width(), spec.height()), (640, 480));
    assert!(!spec.resizable());
    assert_eq!(spec.title().as_str(), "Tasks");
}

#[test]
fn a_window_side_outside_the_bounds_is_refused() {
    for (width, height) in [
        (WINDOW_SIDE_MIN - 1, 480),
        (640, WINDOW_SIDE_MIN - 1),
        (WINDOW_SIDE_MAX + 1, 480),
        (640, 0),
    ] {
        let refused = WindowSpec::new(title(), width, height, true).unwrap_err();
        assert_eq!(refused.code(), SceneCode::GeometryBad);
    }
    assert!(WindowSpec::new(title(), WINDOW_SIDE_MIN, WINDOW_SIDE_MAX, true).is_ok());
}
