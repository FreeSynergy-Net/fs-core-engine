//! The path grammar of the slot `path` of a `shape` of kind `path`: a subset of the SVG path data (`d`), read by ONE parser so every
//! engine draws the same outline and refuses the same text.
//!
//! Grammar: commands are absolute and upper case only, `M x y`, `L x y`, `H x`, `V y`, `C x1 y1 x2 y2 x y`, `Q x1 y1 x y` and `Z`. A
//! number is a whole number of pixels (an optional `-`, then digits), relative to the top-left corner of the shape node, with an
//! absolute value of at most [`crate::POSITION_CODE_CEILING`]. Numbers and commands are separated by white space or a comma (a comma
//! needs no space around it); a command letter needs no separator before it. The path starts with `M`, repeats no implicit arguments (every
//! segment names its command) and has at most [`PATH_COMMANDS_MAX`] commands. Relative commands (lower case), arcs, a fraction, an exponent
//! or any other character are refused.
//!
//! Refusal: `path-bad` with `offset`, the byte offset in the text of the first byte that broke the grammar (for the command-count bound,
//! the offset of the first command past the bound; for a path that ends early, the text length).
//!
//! Pattern: Parser (pure function over a bounded text) producing a closed list of commands.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::geometry::POSITION_CODE_CEILING;
use crate::refusal::{SceneCode, SceneRefusal, refuse};

/// The most commands in one path.
pub const PATH_COMMANDS_MAX: usize = 512;

/// One command of a path, the coordinates in whole pixels relative to the shape node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PathCommand {
    /// Move to a point (starts a sub path).
    MoveTo(i32, i32),
    /// A line to a point.
    LineTo(i32, i32),
    /// A horizontal line to an x.
    Horizontal(i32),
    /// A vertical line to a y.
    Vertical(i32),
    /// A cubic curve: two control points, then the end point.
    Cubic([i32; 6]),
    /// A quadratic curve: the control point, then the end point.
    Quadratic([i32; 4]),
    /// Close the sub path.
    Close,
}

fn bad(offset: usize) -> SceneRefusal {
    refuse(SceneCode::PathBad).with_number("offset", u64::try_from(offset).unwrap_or(u64::MAX))
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn skip_separators(&mut self) {
        while let Some(b) = self.text.as_bytes().get(self.at) {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b',') {
                self.at += 1;
            } else {
                break;
            }
        }
    }

    fn number(&mut self) -> Result<i32, SceneRefusal> {
        self.skip_separators();
        let start = self.at;
        let bytes = self.text.as_bytes();
        if bytes.get(self.at) == Some(&b'-') {
            self.at += 1;
        }
        let digits = self.at;
        while bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        if self.at == digits {
            return Err(bad(if self.at < bytes.len() {
                self.at
            } else {
                bytes.len()
            }));
        }
        let value: i64 = self.text[start..self.at].parse().map_err(|_| bad(start))?;
        if value.unsigned_abs() > u64::from(POSITION_CODE_CEILING.unsigned_abs()) {
            return Err(bad(start));
        }
        i32::try_from(value).map_err(|_| bad(start))
    }

    fn numbers<const N: usize>(&mut self) -> Result<[i32; N], SceneRefusal> {
        let mut out = [0; N];
        for slot in &mut out {
            *slot = self.number()?;
        }
        Ok(out)
    }
}

/// Reads the text of a `path` slot.
///
/// # Errors
/// `path-bad` (with `offset`) when the text breaks the grammar above or has more than [`PATH_COMMANDS_MAX`] commands.
pub fn parse_path(text: &str) -> Result<Vec<PathCommand>, SceneRefusal> {
    let mut reader = Reader { text, at: 0 };
    let mut out = Vec::new();
    loop {
        reader.skip_separators();
        let Some(&letter) = text.as_bytes().get(reader.at) else {
            break;
        };
        if out.len() == PATH_COMMANDS_MAX {
            return Err(bad(reader.at));
        }
        if out.is_empty() && letter != b'M' {
            return Err(bad(reader.at));
        }
        let letter_at = reader.at;
        reader.at += 1;
        out.push(match letter {
            b'M' => {
                let [x, y] = reader.numbers()?;
                PathCommand::MoveTo(x, y)
            }
            b'L' => {
                let [x, y] = reader.numbers()?;
                PathCommand::LineTo(x, y)
            }
            b'H' => PathCommand::Horizontal(reader.number()?),
            b'V' => PathCommand::Vertical(reader.number()?),
            b'C' => PathCommand::Cubic(reader.numbers()?),
            b'Q' => PathCommand::Quadratic(reader.numbers()?),
            b'Z' => PathCommand::Close,
            _ => return Err(bad(letter_at)),
        });
    }
    if out.is_empty() {
        return Err(bad(text.len()));
    }
    Ok(out)
}
