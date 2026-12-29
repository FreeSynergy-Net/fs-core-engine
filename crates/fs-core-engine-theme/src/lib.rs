//! `fs-core-engine-theme`: the one reader of a theme written as CSS. A theme is CSS: a required `:root` block with every `--fs-` token and
//! rules of ONE class `.fs-<block>-<part>` with a fixed list of properties and kinds of value (data, `ALLOWED_PROPERTIES`). A CSS engine takes
//! the CSS as it is; an engine with no CSS (a terminal, Bevy) takes the tokens and the part rules, and shows one partial notice for the
//! left-out list. This crate is shipped: engines depend on it at run time (the kit holds only conformance rows).
//!
//! Pattern: Adapter (the foreign `cssparser` behind one function) + Report (a left-out list instead of a guess).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod theme_css;
mod theme_values;

pub use theme_css::{
    LeftOut, LeftOutWhy, MAX_DECLARATIONS, MAX_RULES, MAX_THEME_BYTES, PartRule, ThemeRead,
    read_theme_css,
};
pub use theme_values::{ALLOWED_PROPERTIES, ValueKind};
