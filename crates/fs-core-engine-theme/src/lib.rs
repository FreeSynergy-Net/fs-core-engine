//! `fs-core-engine-theme`: the one reader of the data file of an engine profile (`read_engine_profile`): the capabilities an engine shows (yes
//! or no per word) and the tokens it requires, once for every engine. The theme itself is a stylesheet object read by `fs-format-css` and
//! applied by `fs-operator-theme`; this crate no longer reads CSS. This crate is shipped: engines depend on it at run time (the kit holds only
//! conformance rows).
//!
//! Pattern: Adapter (the foreign `toml` reader behind one function) + Report (a coded refusal for a file of the wrong shape).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod profile_file;

pub use profile_file::read_engine_profile;
