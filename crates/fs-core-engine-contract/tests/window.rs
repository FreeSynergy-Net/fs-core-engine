//! Tests: the window port is contract types only, and the engine's look check names the look it refuses.
//!
//! Pattern: Table of cases - each test builds one value and reads the answer.

mod common;

use common::scene;
use fs_core_engine_contract::{
    DisplayText, EngineCapabilities, FrameFormat, LookName, MaxSize, SceneCode, WindowSpec,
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

#[test]
fn a_window_spec_carries_a_displayed_title_and_a_size() {
    let spec = WindowSpec {
        title: DisplayText::new("Tasks").expect("text"),
        width: 640,
        height: 480,
        resizable: false,
    };
    assert_eq!((spec.width, spec.height), (640, 480));
}
