//! Rows of the clipboard port method on the kit fake: a copied text is recorded per target, in order, as the compositor handed it over.
//!
//! Pattern: Example-based rows over `FakeEngineDraw`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{ClipText, DrawTarget, EngineDraw};
use fs_core_engine_kit::FakeEngineDraw;

#[test]
fn the_fake_records_every_copied_text_with_its_target_in_order() {
    let engine = FakeEngineDraw::new();
    engine
        .set_clipboard(DrawTarget(1), ClipText::new("first").unwrap())
        .unwrap();
    engine
        .set_clipboard(DrawTarget(2), ClipText::new("second").unwrap())
        .unwrap();
    let copied = engine.copied();
    assert_eq!(copied.len(), 2);
    assert_eq!(
        (copied[0].0, copied[0].1.as_str()),
        (DrawTarget(1), "first")
    );
    assert_eq!(
        (copied[1].0, copied[1].1.as_str()),
        (DrawTarget(2), "second")
    );
}
