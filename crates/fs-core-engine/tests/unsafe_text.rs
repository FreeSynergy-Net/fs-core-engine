//! Tests: the one list of characters an engine must not draw as they are.
//!
//! Pattern: Table of cases (a character and its answer).

use fs_core_engine::is_unsafe_character;

#[test]
fn the_control_characters_are_unsafe() {
    for c in [
        '\u{0000}', '\u{001B}', '\u{0007}', '\u{007F}', '\u{0085}', '\u{009B}',
    ] {
        assert!(is_unsafe_character(c), "{c:?}");
    }
}

#[test]
fn the_format_characters_that_hide_text_are_unsafe() {
    for c in [
        '\u{00AD}',
        '\u{0600}',
        '\u{061C}',
        '\u{200B}',
        '\u{200C}',
        '\u{200D}',
        '\u{200E}',
        '\u{200F}',
        '\u{2028}',
        '\u{2029}',
        '\u{202A}',
        '\u{202E}',
        '\u{2060}',
        '\u{2064}',
        '\u{2066}',
        '\u{2069}',
        '\u{206F}',
        '\u{FEFF}',
        '\u{FFF9}',
        '\u{E0001}',
        '\u{E0041}',
        '\u{E007F}',
    ] {
        assert!(is_unsafe_character(c), "U+{:04X}", c as u32);
    }
}

#[test]
fn the_text_around_them_is_safe() {
    for c in [
        'a',
        'Z',
        ' ',
        '\u{00A0}',
        '\u{00E9}',
        '\u{2010}',
        '\u{2065}',
        '\u{2070}',
        '\u{4E2D}',
        '\u{FE0F}',
        '\u{FFFD}',
        '\u{1F600}',
    ] {
        assert!(!is_unsafe_character(c), "U+{:04X}", c as u32);
    }
}
