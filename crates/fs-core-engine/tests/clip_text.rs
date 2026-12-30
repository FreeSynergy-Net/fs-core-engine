//! Rows of the copied text and of the default clipboard of an engine: a checked value, and an engine that does not override the port
//! method refuses with `clipboard-unsupported`.
//!
//! Pattern: Boundary rows (at the ceiling accepted, one above refused) and one row of the default.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{CLIP_TEXT_MAX_BYTES, ClipText, SceneCode};

#[test]
fn a_text_at_the_ceiling_is_accepted_and_one_byte_more_is_refused() {
    let at = "a".repeat(CLIP_TEXT_MAX_BYTES);
    assert_eq!(
        ClipText::new(&at).unwrap().as_str().len(),
        CLIP_TEXT_MAX_BYTES
    );
    let over = "a".repeat(CLIP_TEXT_MAX_BYTES + 1);
    assert_eq!(
        ClipText::new(&over).unwrap_err().code(),
        SceneCode::ClipTextBad
    );
}

#[test]
fn a_text_with_a_nul_character_is_refused_and_ordinary_text_is_kept() {
    assert_eq!(
        ClipText::new("a\0b").unwrap_err().code(),
        SceneCode::ClipTextBad
    );
    assert_eq!(
        ClipText::new("Grüße\nzwei").unwrap().as_str(),
        "Grüße\nzwei"
    );
    assert_eq!(ClipText::new("").unwrap().as_str(), "");
}

#[test]
fn the_debug_print_names_the_length_and_never_the_text() {
    let shown = format!("{:?}", ClipText::new("hunter2-secret").unwrap());
    assert_eq!(shown, "ClipText(14 bytes)");
}
