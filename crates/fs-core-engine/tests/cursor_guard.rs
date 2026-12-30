//! Rows of the pointer shape over the trusted regions: a client cannot choose it there.
//!
//! Pattern: Example-based rows over the pure function `cursor_at`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, scene, trusted_with_prompt};
use fs_core_engine::{Cursor, Point, PromptKind, cursor_at};

const SHAPES: [Cursor; 7] = [
    Cursor::Default,
    Cursor::Pointer,
    Cursor::Text,
    Cursor::ResizeHorizontal,
    Cursor::ResizeVertical,
    Cursor::Grab,
    Cursor::Grabbing,
];

#[test]
fn over_the_prompt_the_safe_zone_and_the_frame_the_cursor_is_the_default_arrow() {
    let mut window = scene(node(1, "window"));
    window.trusted = trusted_with_prompt(PromptKind::Vault);
    // frame (0,0,100,4), safe zone (0,4,100,4), prompt (20,20,60,20)
    for point in [
        Point { x: 5, y: 1 },
        Point { x: 5, y: 5 },
        Point { x: 50, y: 30 },
    ] {
        for wanted in SHAPES {
            assert_eq!(
                cursor_at(&window, point, wanted),
                Cursor::Default,
                "{point:?} {wanted:?}"
            );
        }
    }
}

#[test]
fn elsewhere_the_client_gets_the_cursor_it_asked_for() {
    let mut window = scene(node(1, "window"));
    window.trusted = trusted_with_prompt(PromptKind::Vault);
    let outside = Point { x: 5, y: 30 };
    for wanted in SHAPES {
        assert_eq!(cursor_at(&window, outside, wanted), wanted);
    }
}

#[test]
fn a_closed_prompt_leaves_its_old_place_to_the_client() {
    let window = scene(node(1, "window"));
    let inside_old_prompt = Point { x: 50, y: 30 };
    assert_eq!(
        cursor_at(&window, inside_old_prompt, Cursor::Text),
        Cursor::Text
    );
}
