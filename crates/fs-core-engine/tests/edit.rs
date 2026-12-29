//! Rows of the live editing: the host refuses a stale, a bad or an oversized change and names why, takes a good one, the engine side joins the
//! typing of one frame in order, a text set by the host drops the changes waiting, and nothing prints the text of a change.
//!
//! Pattern: Table of cases over the pure host check `apply_edited` and the queue `EditQueue`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    ByteRange, EditQueue, EditRefusal, Edited, INSERT_MAX_BYTES, Revision, SetText,
    TEXT_MAX_BYTES_CEILING, TextChange, apply_edited,
};

fn edited(base: Revision, start: usize, end: usize, inserted: &str, cursor: usize) -> Edited {
    Edited {
        base,
        change: TextChange::new(ByteRange::new(start, end).expect("a range"), inserted)
            .expect("a change"),
        cursor,
        selection: None,
    }
}

#[test]
fn a_good_change_is_applied_and_the_revision_stays_the_hosts_to_bump() {
    let r = Revision::first();
    assert_eq!(
        apply_edited("hello", r, 100, &edited(r, 5, 5, " world", 11)),
        Ok("hello world".to_owned())
    );
    assert_eq!(
        apply_edited("hello", r, 100, &edited(r, 1, 3, "", 1)),
        Ok("hlo".to_owned())
    );
}

#[test]
fn an_edit_based_on_an_older_text_is_stale() {
    let first = Revision::first();
    let set = first.next();
    assert_eq!(
        apply_edited("a", set, 100, &edited(first, 1, 1, "b", 2)),
        Err(EditRefusal::StaleBase)
    );
}

#[test]
fn a_range_past_the_text_and_an_end_before_the_start_are_refused() {
    let r = Revision::first();
    assert_eq!(
        apply_edited("abc", r, 100, &edited(r, 2, 9, "", 2)),
        Err(EditRefusal::RangeBad)
    );
    assert_eq!(ByteRange::new(3, 1), Err(EditRefusal::RangeBad));
}

#[test]
fn an_offset_inside_a_character_is_refused() {
    let r = Revision::first();
    // "é" is two bytes: byte 1 lies inside it
    assert_eq!(
        apply_edited("é", r, 100, &edited(r, 1, 1, "x", 2)),
        Err(EditRefusal::NotCharBoundary)
    );
    // a cursor inside a character of the text AFTER the change
    assert_eq!(
        apply_edited("ab", r, 100, &edited(r, 0, 0, "é", 1)),
        Err(EditRefusal::NotCharBoundary)
    );
    assert_eq!(
        apply_edited("ab", r, 100, &edited(r, 2, 2, "c", 9)),
        Err(EditRefusal::CursorBad)
    );
}

#[test]
fn the_limit_of_the_field_and_the_bound_of_one_paste_hold_and_the_ceiling_caps_the_limit() {
    let r = Revision::first();
    assert_eq!(
        apply_edited("abcd", r, 5, &edited(r, 4, 4, "ef", 6)),
        Err(EditRefusal::TooLarge)
    );
    assert_eq!(
        apply_edited("abcd", r, 6, &edited(r, 4, 4, "ef", 6)),
        Ok("abcdef".to_owned())
    );
    let paste = "x".repeat(INSERT_MAX_BYTES + 1);
    assert_eq!(
        TextChange::new(ByteRange::at(0), &paste),
        Err(EditRefusal::InsertTooLarge)
    );
    // a change built by hand past the bound is refused by the host check as well
    let forged = Edited {
        base: r,
        change: TextChange {
            range: ByteRange::at(0),
            inserted: paste,
        },
        cursor: 0,
        selection: None,
    };
    assert_eq!(
        apply_edited("", r, usize::MAX, &forged),
        Err(EditRefusal::InsertTooLarge)
    );
    // a limit above the ceiling is the ceiling
    let at_ceiling = "x".repeat(TEXT_MAX_BYTES_CEILING);
    assert_eq!(
        apply_edited(&at_ceiling, r, usize::MAX, &edited(r, 0, 0, "y", 1)),
        Err(EditRefusal::TooLarge)
    );
}

#[test]
fn the_typing_of_one_frame_is_joined_in_order_and_other_changes_keep_their_order() {
    let r = Revision::first();
    let change =
        |start, inserted: &str| TextChange::new(ByteRange::at(start), inserted).expect("a change");
    let mut queue = EditQueue::new(r);
    queue.push(change(3, "a"));
    queue.push(change(4, "b"));
    queue.push(change(5, "c"));
    // an insertion elsewhere is a change of its own, after the first
    queue.push(change(0, "Z"));
    let taken = queue.take(1, None);
    assert_eq!(taken.len(), 2);
    assert_eq!(taken[0].change.inserted, "abc");
    assert_eq!(taken[0].cursor, 6);
    assert_eq!(taken[1].change.inserted, "Z");
    assert_eq!(taken[1].cursor, 1);
    assert!(taken.iter().all(|e| e.base == r));
    // applied in order the host gets the text the person typed
    let mut text = "012".to_owned();
    for e in &taken {
        text = apply_edited(&text, r, 100, e).expect("each change applies");
    }
    assert_eq!(text, "Z012abc");
    assert!(queue.take(0, None).is_empty());
}

#[test]
fn a_text_set_by_the_host_drops_the_changes_waiting_and_moves_the_base() {
    let r = Revision::first();
    let mut queue = EditQueue::new(r);
    queue.push(TextChange::new(ByteRange::at(0), "x").expect("a change"));
    queue.reset(r.next());
    assert!(queue.take(0, None).is_empty());
    queue.push(TextChange::new(ByteRange::at(0), "y").expect("a change"));
    assert_eq!(queue.take(1, None)[0].base, r.next());
}

#[test]
fn the_debug_of_a_change_and_of_a_set_text_shows_lengths_never_the_text() {
    let secret = "hunter2-secret";
    let e = edited(Revision::first(), 0, 0, secret, secret.len());
    let set = SetText {
        revision: Revision::first(),
        text: secret.to_owned(),
        cursor: None,
    };
    for shown in [
        format!("{e:?}"),
        format!("{set:?}"),
        format!("{:?}", e.change),
    ] {
        assert!(!shown.contains("hunter2"), "{shown}");
        assert!(shown.contains("bytes"), "{shown}");
    }
}
