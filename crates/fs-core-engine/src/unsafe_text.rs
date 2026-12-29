//! The one list of the characters of object text that no engine may draw as they are: they can hide, reorder or smuggle text, or end a line
//! where the data did not. A terminal engine maps each to a visible mark; an engine with a shaper may do the same. The list lives here so that
//! every engine and every check names the same characters (no list of its own).
//!
//! Pattern: Specification (one pure predicate over a character, closed list, no table of a Unicode crate).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// Is `character` one that an engine must not draw as it is?
///
/// The list: the control characters (C0, DEL, C1); the format characters (class Cf) a text can hide behind: the soft hyphen U+00AD, the Arabic
/// number signs U+0600..U+0605, U+061C, U+06DD, U+070F, U+08E2, U+180E, the zero-width characters and the direction marks U+200B..U+200F, the
/// embeddings and overrides U+202A..U+202E, the word joiner and invisible operators U+2060..U+2064, the isolates and the deprecated format
/// characters U+2066..U+206F, the byte order mark U+FEFF, the interlinear annotations U+FFF9..U+FFFB and the tag characters U+E0001,
/// U+E0020..U+E007F; and the line separator U+2028 and the paragraph separator U+2029.
#[must_use]
pub fn is_unsafe_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{00AD}'
                | '\u{0600}'..='\u{0605}'
                | '\u{061C}'
                | '\u{06DD}'
                | '\u{070F}'
                | '\u{08E2}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0001}'
                | '\u{E0020}'..='\u{E007F}'
        )
}
