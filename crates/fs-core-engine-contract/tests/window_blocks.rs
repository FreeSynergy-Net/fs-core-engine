//! The three block names of the program window: each is a valid block name, and they are three different names (one spelling for the
//! compositor and the engines).
//!
//! Pattern: Conformance row.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{BlockName, MENU_BAR, MENU_ENTRY, STATUS_LINE};

#[test]
fn the_window_block_names_parse_and_differ() {
    let names = [STATUS_LINE, MENU_BAR, MENU_ENTRY];
    for name in names {
        assert_eq!(BlockName::parse(name).unwrap().as_str(), name);
    }
    assert_ne!(STATUS_LINE, MENU_BAR);
    assert_ne!(MENU_BAR, MENU_ENTRY);
    assert_ne!(STATUS_LINE, MENU_ENTRY);
}
