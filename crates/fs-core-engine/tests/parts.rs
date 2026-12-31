//! Rows of the parts slot of the outline mode: a valid list is read with each rect clamped to the node box, an entry outside the box is
//! dropped, the bounds per node and per scene are refused by the scene check, and the parts are no nodes (the draw order never walks them).
//!
//! Pattern: Boundary rows (at the bound accepted, one above refused) and example rows over the reader.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, scene};
use fs_core_engine::{
    BlockName, DisplayText, Geometry, Node, PARTS_PER_NODE_MAX, PARTS_PER_SCENE_MAX, PartOutline,
    SceneCode, SlotName, SlotValue, draw_order, parts_of,
};

fn part(name: &str, rect: (i32, i32, u32, u32)) -> PartOutline {
    PartOutline {
        name: BlockName::parse(name).unwrap(),
        rect: Geometry::new(rect.0, rect.1, rect.2, rect.3).unwrap(),
        effect: DisplayText::new("press sorts").unwrap(),
    }
}

fn with_parts(base: Node, entries: Vec<PartOutline>) -> Node {
    base.with_slot(SlotName::parse("parts").unwrap(), SlotValue::Parts(entries))
}

fn many(count: usize) -> Vec<PartOutline> {
    (0..count).map(|_| part("head", (0, 0, 10, 10))).collect()
}

#[test]
fn a_node_at_the_bound_is_accepted_and_one_more_is_refused() {
    let at = scene(with_parts(node(1, "grid"), many(PARTS_PER_NODE_MAX)));
    assert!(at.check().is_ok());
    let over = scene(with_parts(node(1, "grid"), many(PARTS_PER_NODE_MAX + 1)));
    assert_eq!(over.check().unwrap_err().code(), SceneCode::PartsTooMany);
}

#[test]
fn a_scene_over_the_scene_bound_is_refused_even_when_no_node_is_over_its_own() {
    // 17 nodes of 64 entries = 1088 > 1024; 16 nodes of 64 = 1024 is accepted
    let build = |nodes: u64| {
        let children =
            (0..nodes).map(|n| with_parts(node(10 + n, "grid"), many(PARTS_PER_NODE_MAX)));
        scene(children.fold(node(1, "window"), Node::with_child))
    };
    assert_eq!(PARTS_PER_SCENE_MAX, 16 * PARTS_PER_NODE_MAX);
    assert!(build(16).check().is_ok());
    assert_eq!(
        build(17).check().unwrap_err().code(),
        SceneCode::PartsTooMany
    );
}

#[test]
fn a_child_node_over_its_own_bound_is_refused_at_any_depth() {
    let deep = |entries: usize| {
        let leaf = with_parts(node(3, "grid"), many(entries));
        scene(node(1, "window").with_child(node(2, "panel").with_child(leaf)))
    };
    assert!(deep(PARTS_PER_NODE_MAX).check().is_ok());
    assert_eq!(
        deep(PARTS_PER_NODE_MAX + 1).check().unwrap_err().code(),
        SceneCode::PartsTooMany
    );
}

#[test]
fn parts_on_nested_children_count_toward_the_scene_bound() {
    // 17 panels of 64 entries each, one level below a wrapper: 1088 > 1024
    let build = |panels: u64| {
        let wrapper = (0..panels)
            .map(|n| with_parts(node(20 + n, "grid"), many(PARTS_PER_NODE_MAX)))
            .fold(node(2, "wrapper"), Node::with_child);
        scene(node(1, "window").with_child(wrapper))
    };
    assert!(build(16).check().is_ok());
    assert_eq!(
        build(17).check().unwrap_err().code(),
        SceneCode::PartsTooMany
    );
}

#[test]
fn a_second_parts_slot_on_one_node_is_refused() {
    let one = with_parts(node(1, "grid"), many(2));
    assert!(scene(one.clone()).check().is_ok());
    let two = with_parts(one, many(2));
    assert_eq!(
        scene(two).check().unwrap_err().code(),
        SceneCode::PartsTooMany
    );
}

#[test]
fn a_rect_is_clamped_to_the_node_box_and_an_entry_outside_is_dropped() {
    // the node box is 100 x 40
    let grid = with_parts(
        node(1, "grid"),
        vec![
            part("inside", (10, 5, 20, 10)),
            part("sticks-out", (90, 30, 50, 50)),
            part("left-of", (-20, 0, 10, 10)),
            part("below", (0, 40, 10, 10)),
            part("starts-before", (-10, -10, 30, 30)),
        ],
    );
    let read = parts_of(&grid);
    let names: Vec<&str> = read.iter().map(|(name, _, _)| name.as_str()).collect();
    assert_eq!(names, ["inside", "sticks-out", "starts-before"]);
    let rect = |at: usize| {
        let g = read[at].1;
        (g.x(), g.y(), g.width(), g.height())
    };
    assert_eq!(rect(0), (10, 5, 20, 10));
    assert_eq!(rect(1), (90, 30, 10, 10));
    assert_eq!(rect(2), (0, 0, 20, 20));
}

#[test]
fn the_parts_are_no_nodes_the_draw_order_never_walks_them() {
    let with = scene(with_parts(node(1, "grid"), many(3)));
    let without = scene(node(1, "grid"));
    assert_eq!(draw_order(&with), draw_order(&without));
}

#[test]
fn a_node_without_the_slot_has_no_parts() {
    assert_eq!(parts_of(&node(1, "grid")).len(), 0);
}
