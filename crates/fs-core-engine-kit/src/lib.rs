//! The fakes of the engine draw contract: a recording draw engine (behind `EngineDraw`) and a fake engine host that binds targets to
//! connections, for tests. A product crate lists this crate only under `[dev-dependencies]`; it is never part of a shipped host.
//!
//! Pattern: Fake (a scripted answer behind a port).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

pub mod conformance;
pub mod fake_draw;
pub mod fake_engine_host;
mod look_row;
pub mod reference;
pub mod theme_css;
mod theme_values;

pub use conformance::{Outcome, Report, Row, run_engine, scene_of};
pub use fake_draw::{FAKE_FRAME_BYTES, FakeEngineDraw};
pub use fake_engine_host::{FakeEngineHost, FakeStamp, HostConnection};
pub use reference::ReferenceEngine;
pub use theme_css::{
    LeftOut, LeftOutWhy, MAX_DECLARATIONS, MAX_RULES, MAX_THEME_BYTES, PartRule, ThemeRead,
    ValueKind, read_theme_css,
};
