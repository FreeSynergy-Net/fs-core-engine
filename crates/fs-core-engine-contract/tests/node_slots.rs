//! Tests: the typed readers of a node's slots answer only for the right kind of value, and a missing slot is empty, never a guess.
//!
//! Pattern: Table of cases - each test builds one node and reads its slots.

mod common;

use common::node;
use fs_core_engine_contract::{DisplayText, PictureName, SlotName, SlotValue};

fn name(word: &str) -> SlotName {
    SlotName::parse(word).expect("slot name")
}

#[test]
fn each_reader_answers_for_its_own_kind_only() {
    let page = node(1, "panel")
        .with_slot(
            name("title"),
            SlotValue::Text(DisplayText::new("Tasks").expect("text")),
        )
        .with_slot(name("count"), SlotValue::Number(3))
        .with_slot(name("done"), SlotValue::Flag(true))
        .with_slot(
            name("face"),
            SlotValue::Picture(PictureName::parse("shot-1").expect("name")),
        )
        .with_slot(name("secret"), SlotValue::Masked)
        .with_slot(name("items"), SlotValue::List(vec![node(2, "item")]));
    assert_eq!(page.text_slot("title"), Some("Tasks"));
    assert_eq!(page.number_slot("count"), Some(3));
    assert!(page.flag_slot("done"));
    assert_eq!(page.picture_slot("face"), Some("shot-1"));
    assert!(page.is_masked("secret"));
    assert_eq!(page.list_slot("items").len(), 1);
    // another kind of value is no answer
    assert_eq!(page.text_slot("count"), None);
    assert_eq!(page.picture_slot("title"), None);
    assert_eq!(page.text_slot("secret"), None);
    assert_eq!(page.number_slot("title"), None);
    assert!(!page.flag_slot("count"));
}

#[test]
fn a_missing_slot_is_empty() {
    let page = node(1, "panel");
    assert_eq!(page.text_slot("title"), None);
    assert_eq!(page.list_slot("items").len(), 0);
    assert!(!page.flag_slot("done"));
    assert!(!page.is_masked("secret"));
}
