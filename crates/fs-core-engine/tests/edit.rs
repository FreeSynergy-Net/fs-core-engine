//! Rows of the live editing: the host refuses a stale, a bad or an oversized change and names why, takes a good one, a refused change makes
//! every later change of that revision stale, the engine side counts the steps and joins the typing of one frame in order, a text set by the
//! host resyncs, and nothing prints the text of a change.
//!
//! Pattern: Table of cases over the host value `HostText` and the queue `EditQueue`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    ByteRange, EditQueue, EditRefusal, Edited, HostText, INSERT_MAX_BYTES, Revision, SetText,
    TEXT_MAX_BYTES_CEILING, TextChange,
};

fn change(start: usize, end: usize, inserted: &str) -> TextChange {
    TextChange::new(ByteRange::new(start, end).expect("a range"), inserted).expect("a change")
}

fn edited(
    base: Revision,
    step: u32,
    start: usize,
    end: usize,
    inserted: &str,
    cursor: usize,
) -> Edited {
    Edited {
        base,
        step,
        change: change(start, end, inserted),
        cursor,
        selection: None,
    }
}

#[test]
fn a_good_change_is_applied_step_by_step() {
    let mut host = HostText::new("hello", 100);
    let r = host.revision();
    assert_eq!(host.apply(&edited(r, 0, 5, 5, " world", 11)), Ok(()));
    assert_eq!(host.text(), "hello world");
    // the next change is relative to the text after the first
    assert_eq!(host.apply(&edited(r, 1, 0, 5, "HELLO", 5)), Ok(()));
    assert_eq!(host.text(), "HELLO world");
}

#[test]
fn an_edit_based_on_an_older_text_or_at_the_wrong_step_is_stale() {
    let mut host = HostText::new("a", 100);
    let old = host.revision();
    host.replace("b", None).expect("a text");
    assert_eq!(
        host.apply(&edited(old, 0, 1, 1, "x", 2)),
        Err(EditRefusal::StaleBase)
    );
    let now = host.revision();
    assert_eq!(
        host.apply(&edited(now, 1, 1, 1, "x", 2)),
        Err(EditRefusal::StaleBase)
    );
    assert_eq!(host.text(), "b");
}

#[test]
fn a_refused_change_makes_every_later_change_of_that_revision_stale_until_a_text_is_set() {
    let mut host = HostText::new("abcd", 6);
    let r = host.revision();
    // change 0 is too large (4 + 5 > 6), changes 1 and 2 were made on a text the host never got
    assert_eq!(
        host.apply(&edited(r, 0, 4, 4, "xxxxx", 9)),
        Err(EditRefusal::TooLarge)
    );
    assert_eq!(
        host.apply(&edited(r, 1, 0, 0, "y", 1)),
        Err(EditRefusal::StaleBase)
    );
    assert_eq!(
        host.apply(&edited(r, 2, 0, 0, "z", 1)),
        Err(EditRefusal::StaleBase)
    );
    assert_eq!(host.text(), "abcd");
    // the host resyncs: a new revision, steps from 0
    let set = host.replace("abcd", Some(4)).expect("a text");
    assert_eq!(set.revision, host.revision());
    assert_eq!(host.apply(&edited(set.revision, 0, 4, 4, "e", 5)), Ok(()));
    assert_eq!(host.text(), "abcde");
}

#[test]
fn a_range_past_the_text_and_an_end_before_the_start_are_refused() {
    let mut host = HostText::new("abc", 100);
    let r = host.revision();
    assert_eq!(
        host.apply(&edited(r, 0, 2, 9, "", 2)),
        Err(EditRefusal::RangeBad)
    );
    assert_eq!(ByteRange::new(3, 1), Err(EditRefusal::RangeBad));
}

#[test]
fn an_offset_inside_a_character_is_refused() {
    let mut host = HostText::new("é", 100);
    let r = host.revision();
    // "é" is two bytes: byte 1 lies inside it
    assert_eq!(
        host.apply(&edited(r, 0, 1, 1, "x", 2)),
        Err(EditRefusal::NotCharBoundary)
    );
    let mut other = HostText::new("ab", 100);
    let r = other.revision();
    // a cursor inside a character of the text AFTER the change, and one past it
    assert_eq!(
        other.apply(&edited(r, 0, 0, 0, "é", 1)),
        Err(EditRefusal::NotCharBoundary)
    );
    assert_eq!(
        other.apply(&edited(r, 0, 2, 2, "c", 9)),
        Err(EditRefusal::CursorBad)
    );
}

#[test]
fn the_limit_of_the_field_and_the_bound_of_one_paste_hold_and_the_ceiling_caps_the_limit() {
    let mut host = HostText::new("abcd", 5);
    let r = host.revision();
    assert_eq!(
        host.apply(&edited(r, 0, 4, 4, "ef", 6)),
        Err(EditRefusal::TooLarge)
    );
    let mut host = HostText::new("abcd", 6);
    let r = host.revision();
    assert_eq!(host.apply(&edited(r, 0, 4, 4, "ef", 6)), Ok(()));
    let paste = "x".repeat(INSERT_MAX_BYTES + 1);
    assert_eq!(
        TextChange::new(ByteRange::at(0), &paste),
        Err(EditRefusal::InsertTooLarge)
    );
    // a change built by hand past the bound is refused by the host as well
    let mut host = HostText::new("", usize::MAX);
    let forged = Edited {
        base: host.revision(),
        step: 0,
        change: TextChange {
            range: ByteRange::at(0),
            inserted: paste,
        },
        cursor: 0,
        selection: None,
    };
    assert_eq!(host.apply(&forged), Err(EditRefusal::InsertTooLarge));
    // a limit above the ceiling is the ceiling
    let mut host = HostText::new(&"x".repeat(TEXT_MAX_BYTES_CEILING), usize::MAX);
    let r = host.revision();
    assert_eq!(
        host.apply(&edited(r, 0, 0, 0, "y", 1)),
        Err(EditRefusal::TooLarge)
    );
    assert_eq!(
        host.replace(&"x".repeat(TEXT_MAX_BYTES_CEILING + 1), None),
        Err(EditRefusal::TooLarge)
    );
}

#[test]
fn the_typing_of_one_frame_is_joined_counted_and_kept_in_order() {
    let mut host = HostText::new("012", 100);
    let mut queue = EditQueue::new(host.revision());
    queue.push(change(3, 3, "a"));
    queue.push(change(4, 4, "b"));
    queue.push(change(5, 5, "c"));
    // an insertion elsewhere is a change of its own, after the first
    queue.push(change(0, 0, "Z"));
    let taken = queue.take(1, None);
    assert_eq!(taken.len(), 2);
    assert_eq!(taken[0].change.inserted, "abc");
    assert_eq!((taken[0].step, taken[0].cursor), (0, 6));
    assert_eq!((taken[1].step, taken[1].cursor), (1, 1));
    for e in &taken {
        host.apply(e).expect("each change applies in order");
    }
    assert_eq!(host.text(), "Z012abc");
    // the next frame goes on counting
    queue.push(change(7, 7, "!"));
    let next = queue.take(8, None);
    assert_eq!(next[0].step, 2);
    host.apply(&next[0]).expect("the next step");
    assert_eq!(queue.take(0, None), Vec::new());
}

#[test]
fn a_text_set_by_the_host_drops_the_changes_waiting_and_restarts_the_steps() {
    let mut host = HostText::new("", 100);
    let mut queue = EditQueue::new(host.revision());
    queue.push(change(0, 0, "x"));
    let set = host.replace("fresh", None).expect("a text");
    queue.reset(set.revision);
    assert_eq!(queue.take(0, None), Vec::new());
    queue.push(change(5, 5, "y"));
    let taken = queue.take(6, None);
    assert_eq!((taken[0].base, taken[0].step), (set.revision, 0));
    host.apply(&taken[0]).expect("after the resync");
    assert_eq!(host.text(), "freshy");
}

#[test]
fn the_debug_of_a_change_a_set_text_and_the_host_value_shows_lengths_never_the_text() {
    let secret = "hunter2-secret";
    let e = edited(Revision::first(), 0, 0, 0, secret, secret.len());
    let set = SetText {
        revision: Revision::first(),
        text: secret.to_owned(),
        cursor: None,
    };
    let host = HostText::new(secret, 100);
    for shown in [
        format!("{e:?}"),
        format!("{set:?}"),
        format!("{:?}", e.change),
        format!("{host:?}"),
    ] {
        assert!(!shown.contains("hunter2"), "{shown}");
        assert!(shown.contains("bytes"), "{shown}");
    }
}
