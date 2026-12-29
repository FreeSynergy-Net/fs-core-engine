//! The one list of the characters of object text that no engine may draw as they are: they can hide, reorder or smuggle text, or end a line
//! where the data did not. A terminal engine maps each to a visible mark; an engine with a shaper may keep some of them (see
//! [`is_unsafe_character`]). The list lives once, so that every engine and every check names the same characters.
//!
//! Pattern: Specification (one pure predicate over a character, closed list, no table of a Unicode crate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_value::is_format_character;

/// Is `character` one that an engine must not draw as it is?
///
/// The list: the control characters (C0, DEL, C1), the format characters (Unicode class Cf, the complete list of Unicode 16 of `fs_core_value::is_format_character`: the
/// direction marks and overrides, the zero-width characters, the soft hyphen, the byte order mark, the tag characters) and the line
/// separator U+2028 and paragraph separator U+2029.
///
/// The zero-width non-joiner U+200C and the zero-width joiner U+200D are part of normal Persian, Indic and emoji text. They are in the list
/// on purpose: a terminal cannot shape them and a hostile text could use them to hide a difference. An engine with a text shaper may keep
/// them in the text it shapes; it then says so in its own documentation and does not call this function for those two characters.
#[must_use]
pub fn is_unsafe_character(character: char) -> bool {
    character.is_control()
        || is_format_character(character)
        || matches!(character, '\u{2028}' | '\u{2029}')
}

#[cfg(test)]
mod tests {
    use super::is_unsafe_character;

    /// The first character of every range of the class `Cf` (the list itself is `fs_core_value::is_format_character`).
    const FIRST_OF_EACH_RANGE: [u32; 21] = [
        0x00AD, 0x0600, 0x061C, 0x06DD, 0x070F, 0x0890, 0x08E2, 0x180E, 0x200B, 0x202A, 0x2060,
        0x2066, 0xFEFF, 0xFFF9, 0x110BD, 0x110CD, 0x13430, 0x1BCA0, 0x1D173, 0xE0001, 0xE0020,
    ];

    #[test]
    fn every_range_of_the_format_class_is_unsafe() {
        for code in FIRST_OF_EACH_RANGE {
            let c = char::from_u32(code).expect("a character");
            assert!(is_unsafe_character(c), "U+{code:04X}");
        }
    }

    #[test]
    fn the_separators_are_unsafe_though_they_are_no_format_characters() {
        assert!(is_unsafe_character('\u{2028}') && is_unsafe_character('\u{2029}'));
    }
}
