//! The one list of the characters of object text that no engine may draw as they are: they can hide, reorder or smuggle text, or end a line
//! where the data did not. A terminal engine maps each to a visible mark; an engine with a shaper may keep some of them (see
//! [`is_unsafe_character`]). The list lives once, so that every engine and every check names the same characters.
//!
//! Pattern: Specification (one pure predicate over a character, closed list, no table of a Unicode crate).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// Is `character` one that an engine must not draw as it is?
///
/// The list: the control characters (C0, DEL, C1), the format characters (Unicode class Cf, the complete list of Unicode 16: the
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

/// The ranges of the Unicode general category `Cf`, as of Unicode 16, in order. This is the SINGLE call site of the list: a card moves the
/// list down into the lowest core crate (shared with `fs-lib-package-spec`, which keeps the same ranges today); then only the body of
/// [`is_format_character`] changes to a call of it.
const FORMAT_RANGES: [(u32, u32); 21] = [
    (0x00AD, 0x00AD),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

/// Whether `character` is in the category `Cf`.
fn is_format_character(character: char) -> bool {
    let code = u32::from(character);
    FORMAT_RANGES
        .iter()
        .any(|&(low, high)| (low..=high).contains(&code))
}

#[cfg(test)]
mod tests {
    use super::{FORMAT_RANGES, is_unsafe_character};

    #[test]
    fn every_range_is_unsafe_at_both_ends_and_inside() {
        assert_eq!(FORMAT_RANGES.len(), 21);
        for &(low, high) in &FORMAT_RANGES {
            for code in [low, high, low + (high - low) / 2] {
                let c = char::from_u32(code).expect("a character");
                assert!(is_unsafe_character(c), "U+{code:04X}");
            }
        }
    }

    #[test]
    fn a_character_next_to_a_range_is_safe_unless_another_range_or_a_control_holds_it() {
        for &(low, high) in &FORMAT_RANGES {
            for code in [low - 1, high + 1] {
                let listed = FORMAT_RANGES.iter().any(|&(l, h)| (l..=h).contains(&code));
                let c = char::from_u32(code).expect("a character");
                let special = c.is_control() || matches!(c, '\u{2028}' | '\u{2029}');
                assert_eq!(is_unsafe_character(c), listed || special, "U+{code:04X}");
            }
        }
    }
}
