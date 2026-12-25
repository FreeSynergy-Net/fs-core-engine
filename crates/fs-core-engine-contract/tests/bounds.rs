//! Rows of the bounds: the tree, the names, the texts and the geometry are refused above their ceilings, and data bounds sit under
//! the code ceilings.
//!
//! Pattern: Boundary rows (at the ceiling accepted, one above refused).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, scene};
use fs_core_engine_contract::{
    BlockName, DEPTH_CODE_CEILING, DisplayText, EXTENT_CODE_CEILING, Geometry, NAME_MAX, Node,
    SceneBounds, SceneCode, TEXT_MAX, WIDTH_CODE_CEILING,
};

fn chain(depth: u64) -> Node {
    let mut current = node(depth, "box");
    for id in (1..depth).rev() {
        current = node(id, "box").with_child(current);
    }
    current
}

#[test]
fn a_tree_at_the_depth_ceiling_is_accepted_and_one_deeper_is_refused() {
    assert!(scene(chain(u64::from(DEPTH_CODE_CEILING))).check().is_ok());
    let refused = scene(chain(u64::from(DEPTH_CODE_CEILING) + 1))
        .check()
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::SceneTooDeep);
}

#[test]
fn a_tree_above_the_node_bound_is_refused() {
    let bounds = SceneBounds::new(8, 3, 8).unwrap();
    let ok = node(1, "box")
        .with_child(node(2, "box"))
        .with_child(node(3, "box"));
    assert!(scene(ok).check_with(&bounds).is_ok());
    let big = node(1, "box")
        .with_child(node(2, "box"))
        .with_child(node(3, "box"))
        .with_child(node(4, "box"));
    assert_eq!(
        scene(big).check_with(&bounds).unwrap_err().code(),
        SceneCode::SceneTooLarge
    );
}

#[test]
fn a_node_with_too_many_children_is_refused() {
    let bounds = SceneBounds::new(8, 100, 2).unwrap();
    let wide = node(1, "box")
        .with_child(node(2, "box"))
        .with_child(node(3, "box"))
        .with_child(node(4, "box"));
    assert_eq!(
        scene(wide).check_with(&bounds).unwrap_err().code(),
        SceneCode::NodeTooWide
    );
}

#[test]
fn data_bounds_above_the_code_ceilings_or_zero_are_refused() {
    assert!(SceneBounds::new(DEPTH_CODE_CEILING, 1, WIDTH_CODE_CEILING).is_ok());
    for bounds in [
        SceneBounds::new(0, 1, 1),
        SceneBounds::new(DEPTH_CODE_CEILING + 1, 1, 1),
        SceneBounds::new(1, 0, 1),
        SceneBounds::new(1, 1, WIDTH_CODE_CEILING + 1),
    ] {
        assert_eq!(bounds.unwrap_err().code(), SceneCode::BoundsBad);
    }
}

#[test]
fn names_and_texts_are_bounded_and_parsed() {
    assert!(BlockName::parse(&"a".repeat(NAME_MAX)).is_ok());
    for bad in [
        "",
        "Button",
        "a--b",
        "-a",
        "a-",
        "a b",
        &"a".repeat(NAME_MAX + 1),
    ] {
        assert_eq!(
            BlockName::parse(bad).unwrap_err().code(),
            SceneCode::NameBad
        );
    }
    assert!(DisplayText::new(&"x".repeat(TEXT_MAX)).is_ok());
    assert_eq!(
        DisplayText::new(&"x".repeat(TEXT_MAX + 1))
            .unwrap_err()
            .code(),
        SceneCode::TextTooLong
    );
}

#[test]
fn a_geometry_above_the_ceilings_is_refused() {
    assert!(Geometry::new(-65_536, 65_536, EXTENT_CODE_CEILING, EXTENT_CODE_CEILING).is_ok());
    for bad in [
        Geometry::new(65_537, 0, 1, 1),
        Geometry::new(0, -65_537, 1, 1),
        Geometry::new(0, 0, EXTENT_CODE_CEILING + 1, 1),
        Geometry::new(0, 0, 1, EXTENT_CODE_CEILING + 1),
    ] {
        assert_eq!(bad.unwrap_err().code(), SceneCode::GeometryBad);
    }
}
