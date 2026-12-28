//! The spelling of key names in key gestures: modifiers in the order ctrl, alt, shift, meta, then the key, joined by `-`. The contract
//! accepts every kebab name; the spelling rule itself (modifier order) is owned by `is_spelled` of `fs-core-door-keys`. These rows pin spellings the contract guarantees: kebab names are valid; upper case, `+`, `_` and empty names are refused.
//!
//! Pattern: Conformance row.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::KeyName;

#[test]
fn the_documented_key_spellings_parse() {
    for text in [
        "enter",
        "ctrl-s",
        "ctrl-shift-s",
        "alt-f4",
        "arrow-left",
        "f5",
        "space",
        "ctrl-alt-shift-meta-x",
    ] {
        assert_eq!(KeyName::parse(text).unwrap().as_str(), text);
    }
}

#[test]
fn other_spellings_are_refused() {
    for text in ["Ctrl-S", "ctrl+s", "ctrl_s", "", "-s", "ctrl--s", "ctrl-s-"] {
        assert!(KeyName::parse(text).is_err(), "{text} must be refused");
    }
}
