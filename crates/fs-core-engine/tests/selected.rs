//! Rows of the moved cursor and selection: a move without a change is one `Selected`, an empty selection is none, a masked field reports
//! nothing, a frame with a change reports the `Edited` alone, the host refuses a stale or a bad report, and the print shows offsets only.
//!
//! Pattern: Table of cases over `EditQueue::selected`, `HostText::check_selected` and the new gesture.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{
    ByteRange, EditQueue, EditRefusal, Gesture, HostText, Revision, Selected, TextChange,
};

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange::new(start, end).expect("a range")
}

#[test]
fn a_move_without_a_change_is_one_report_with_the_base_of_the_queue() {
    let queue = EditQueue::new(Revision::first());
    let got = queue.selected(false, 3, Some(range(1, 3)));
    assert_eq!(
        got,
        Some(Selected {
            base: Revision::first(),
            cursor: 3,
            selection: Some(range(1, 3)),
        })
    );
}

#[test]
fn an_empty_selection_is_none() {
    let queue = EditQueue::new(Revision::first());
    let got = queue
        .selected(false, 2, Some(ByteRange::at(2)))
        .expect("a report");
    assert_eq!(got.selection, None);
}

#[test]
fn a_masked_field_reports_nothing() {
    let queue = EditQueue::new(Revision::first());
    assert_eq!(queue.selected(true, 2, Some(range(0, 2))), None);
}

#[test]
fn a_frame_with_a_change_reports_the_edited_alone() {
    let mut queue = EditQueue::new(Revision::first());
    queue.push(TextChange::new(ByteRange::at(0), "a").expect("a change"));
    assert_eq!(queue.selected(false, 1, None), None);
    assert_eq!(queue.take(1, None).len(), 1);
    assert!(queue.selected(false, 1, None).is_some());
}

#[test]
fn a_set_text_makes_the_next_report_about_the_new_revision() {
    let mut host = HostText::new("hello", 100);
    let mut queue = EditQueue::new(host.revision());
    let set = host.replace("fresh", Some(5)).expect("a text");
    queue.reset(set.revision);
    let got = queue.selected(false, 5, None).expect("a report");
    assert_eq!(got.base, set.revision);
    assert_eq!(host.check_selected(&got), Ok(()));
}

#[test]
fn the_host_refuses_a_stale_or_a_bad_report() {
    let mut host = HostText::new("h\u{e9}llo", 100);
    let old = host.revision();
    assert_eq!(host.check_selected(&Selected::new(old, 1, None)), Ok(()));
    assert_eq!(
        host.check_selected(&Selected::new(old, 2, None)),
        Err(EditRefusal::NotCharBoundary)
    );
    assert_eq!(
        host.check_selected(&Selected::new(old, 99, None)),
        Err(EditRefusal::CursorBad)
    );
    assert_eq!(
        host.check_selected(&Selected::new(old, 0, Some(range(0, 99)))),
        Err(EditRefusal::CursorBad)
    );
    let empty = Selected {
        base: old,
        cursor: 1,
        selection: Some(ByteRange::at(1)),
    };
    assert_eq!(host.check_selected(&empty), Err(EditRefusal::RangeBad));
    host.replace("new", None).expect("a text");
    assert_eq!(
        host.check_selected(&Selected::new(old, 0, None)),
        Err(EditRefusal::StaleBase)
    );
}

#[test]
fn the_gesture_travels_and_its_print_shows_offsets_only() {
    let selected = Selected::new(Revision::first(), 4, Some(range(1, 4)));
    let gesture = Gesture::Selected(selected);
    assert_eq!(gesture.clone(), gesture);
    let shown = format!("{gesture:?}");
    assert!(shown.contains("cursor 4"), "{shown}");
}
