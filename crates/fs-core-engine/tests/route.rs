//! Rows of the input routing: the trusted layer gets what is meant for it (focus grab, first pick), a client gets the rest, and
//! the trusted event path is answered only to the compositor.
//!
//! Pattern: Example-based rows over the pure function `route_input`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, scene, trusted_with_prompt};
use fs_core_engine::{
    DisplayText, Geometry, Gesture, KeyName, Node, NodeId, NodeState, Point, PromptKind, RawInput,
    Routed, Scene, SceneEvent, StateFlag, TrustedEvent, TrustedNodeId, route_input,
};

/// A window with one client node `2` at (10, 10, 80, 60), which lies below the prompt and the safe zone points used here.
fn client_scene() -> Scene {
    let child = Node::new(
        NodeId::new(2),
        fs_core_engine::BlockName::parse("button").unwrap(),
        Geometry::new(10, 10, 80, 60).unwrap(),
    );
    scene(node(1, "window").with_child(child))
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

fn trusted_event(node: TrustedNodeId, gesture: Gesture) -> Routed {
    Routed::Trusted(TrustedEvent { node, gesture })
}

#[test]
fn text_into_an_open_vault_prompt_goes_to_the_prompt_never_to_a_client() {
    let mut scene = client_scene();
    scene.trusted = trusted_with_prompt(PromptKind::Vault);
    let text = Gesture::TextInput(DisplayText::new("secret").unwrap());
    for gesture in [
        text.clone(),
        Gesture::Key {
            key: KeyName::parse("enter").unwrap(),
            repeat: false,
        },
    ] {
        let routed = route_input(
            &scene,
            RawInput {
                position: None,
                gesture: gesture.clone(),
            },
        );
        assert_eq!(routed, trusted_event(TrustedNodeId::PROMPT, gesture));
    }
    let positioned = RawInput {
        position: Some(Point { x: 50, y: 50 }),
        gesture: text.clone(),
    };
    assert_eq!(
        route_input(&scene, positioned),
        trusted_event(TrustedNodeId::PROMPT, text)
    );
}

#[test]
fn a_press_on_the_door_prompt_over_a_client_node_goes_to_the_trusted_layer() {
    let mut scene = client_scene();
    scene.trusted = trusted_with_prompt(PromptKind::Door);
    let routed = route_input(&scene, press(50, 30));
    assert!(
        matches!(routed, Routed::Trusted(TrustedEvent { node, .. }) if node == TrustedNodeId::PROMPT)
    );
}

#[test]
fn without_a_prompt_a_press_on_a_client_node_goes_to_the_client() {
    let scene = client_scene();
    let routed = route_input(&scene, press(50, 30));
    assert_eq!(
        routed,
        Routed::Client(SceneEvent {
            node: NodeId::new(2),
            gesture: Gesture::Press(Point { x: 50, y: 30 })
        })
    );
    assert_eq!(route_input(&scene, press(5, 90)), Routed::Dropped);
}

#[test]
fn a_press_inside_the_safe_zone_or_the_frame_over_a_client_node_goes_to_the_trusted_layer() {
    let mut scene = client_scene();
    // Safe zone (0, 4, 100, 4): the client node 1 covers it too (0, 0, 100, 40).
    let zone = route_input(&scene, press(50, 5));
    assert!(
        matches!(zone, Routed::Trusted(TrustedEvent { node, .. }) if node == TrustedNodeId::SAFE_ZONE)
    );
    let frame = route_input(&scene, press(50, 1));
    assert!(
        matches!(frame, Routed::Trusted(TrustedEvent { node, .. }) if node == TrustedNodeId::FRAME)
    );
    scene.trusted = fs_core_engine::TrustedLayer::empty();
    assert!(matches!(
        route_input(&scene, press(50, 5)),
        Routed::Client(_)
    ));
}

#[test]
fn the_topmost_client_node_wins_and_a_miss_is_dropped() {
    let scene = client_scene();
    let hit = route_input(&scene, press(50, 30));
    assert!(matches!(hit, Routed::Client(SceneEvent { node, .. }) if node == NodeId::new(2)));
    assert_eq!(route_input(&scene, press(500, 500)), Routed::Dropped);
}

#[test]
fn a_key_without_a_prompt_goes_to_the_focused_node_or_is_dropped() {
    let focused = Node::new(
        NodeId::new(3),
        fs_core_engine::BlockName::parse("field").unwrap(),
        Geometry::new(0, 0, 10, 10).unwrap(),
    )
    .with_state(NodeState::default().with(StateFlag::Focused));
    let scene = scene(node(1, "window").with_child(focused));
    let key = Gesture::Key {
        key: KeyName::parse("a").unwrap(),
        repeat: false,
    };
    let routed = route_input(
        &scene,
        RawInput {
            position: None,
            gesture: key.clone(),
        },
    );
    assert_eq!(
        routed,
        Routed::Client(SceneEvent {
            node: NodeId::new(3),
            gesture: key.clone()
        })
    );
    let none = client_scene();
    assert_eq!(
        route_input(
            &none,
            RawInput {
                position: None,
                gesture: key
            }
        ),
        Routed::Dropped
    );
}

#[test]
fn the_repeat_marker_of_a_key_reaches_the_node_unchanged() {
    let focused = Node::new(
        NodeId::new(3),
        fs_core_engine::BlockName::parse("field").unwrap(),
        Geometry::new(0, 0, 10, 10).unwrap(),
    )
    .with_state(NodeState::default().with(StateFlag::Focused));
    let scene = scene(node(1, "window").with_child(focused));
    for repeat in [false, true] {
        let key = Gesture::Key {
            key: KeyName::parse("ctrl-w").unwrap(),
            repeat,
        };
        let routed = route_input(
            &scene,
            RawInput {
                position: None,
                gesture: key.clone(),
            },
        );
        assert_eq!(
            routed,
            Routed::Client(SceneEvent {
                node: NodeId::new(3),
                gesture: key
            })
        );
    }
}

#[test]
fn an_edited_text_is_grabbed_by_an_open_prompt_like_typed_text() {
    let mut scene = client_scene();
    scene.trusted = trusted_with_prompt(PromptKind::Vault);
    let edited = Gesture::Edited(fs_core_engine::Edited {
        base: fs_core_engine::Revision::first(),
        step: 0,
        change: fs_core_engine::TextChange::new(fs_core_engine::ByteRange::at(0), "x").unwrap(),
        cursor: 1,
        selection: None,
    });
    let routed = route_input(
        &scene,
        RawInput {
            position: None,
            gesture: edited.clone(),
        },
    );
    assert_eq!(routed, trusted_event(TrustedNodeId::PROMPT, edited));
}

#[test]
fn a_context_request_routes_like_a_press_by_its_position_and_never_into_the_trusted_layer_over_a_client()
 {
    let scene = client_scene();
    let at = Point { x: 50, y: 30 };
    let request = RawInput {
        position: Some(at),
        gesture: Gesture::ContextRequest(at),
    };
    assert_eq!(
        route_input(&scene, request),
        Routed::Client(SceneEvent {
            node: NodeId::new(2),
            gesture: Gesture::ContextRequest(at)
        })
    );
    // inside the safe zone the trusted layer keeps it, exactly like a press
    let zone = Point { x: 50, y: 5 };
    let on_zone = RawInput {
        position: Some(zone),
        gesture: Gesture::ContextRequest(zone),
    };
    assert!(matches!(
        route_input(&scene, on_zone),
        Routed::Trusted(TrustedEvent { node, .. }) if node == TrustedNodeId::SAFE_ZONE
    ));
}

#[test]
fn a_double_click_routes_like_a_press_by_its_position() {
    let scene = client_scene();
    let at = Point { x: 50, y: 30 };
    let click = RawInput {
        position: Some(at),
        gesture: Gesture::DoubleClick(at),
    };
    assert_eq!(
        route_input(&scene, click),
        Routed::Client(SceneEvent {
            node: NodeId::new(2),
            gesture: Gesture::DoubleClick(at)
        })
    );
    let zone = Point { x: 50, y: 5 };
    let on_zone = RawInput {
        position: Some(zone),
        gesture: Gesture::DoubleClick(zone),
    };
    assert!(matches!(
        route_input(&scene, on_zone),
        Routed::Trusted(TrustedEvent { node, .. }) if node == TrustedNodeId::SAFE_ZONE
    ));
}
