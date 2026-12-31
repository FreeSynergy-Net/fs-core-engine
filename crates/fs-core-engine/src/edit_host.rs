//! The host side and the engine side of live editing: the check a change passes before the host takes it ([`HostText`]) and the queue that joins
//! the typing of one frame ([`EditQueue`]). The values themselves (`Edited`, `SetText`, `TextChange`, `Revision`) are in `edit.rs`.
//!
//! Pattern: a host-side value that keeps the text, the revision and the next step, and a coalescer; both only through checked methods.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fmt;

use crate::edit::{
    ByteRange, EditRefusal, Edited, INSERT_MAX_BYTES, Revision, Selected, SetText,
    TEXT_MAX_BYTES_CEILING, TextChange,
};

fn offset_ok(text: &str, at: usize) -> Result<(), EditRefusal> {
    if at > text.len() {
        Err(EditRefusal::CursorBad)
    } else if text.is_char_boundary(at) {
        Ok(())
    } else {
        Err(EditRefusal::NotCharBoundary)
    }
}

/// The text after `edited` is applied to `text`, or why not. Nothing about revisions or steps here (see [`HostText`]).
fn applied(text: &str, max_bytes: usize, edited: &Edited) -> Result<String, EditRefusal> {
    let TextChange { range, inserted } = &edited.change;
    if inserted.len() > INSERT_MAX_BYTES {
        return Err(EditRefusal::InsertTooLarge);
    }
    if range.end() > text.len() {
        return Err(EditRefusal::RangeBad);
    }
    for at in [range.start(), range.end()] {
        if !text.is_char_boundary(at) {
            return Err(EditRefusal::NotCharBoundary);
        }
    }
    let after = text.len() - (range.end() - range.start()) + inserted.len();
    if after > max_bytes.min(TEXT_MAX_BYTES_CEILING) {
        return Err(EditRefusal::TooLarge);
    }
    let mut result = String::with_capacity(after);
    result.push_str(&text[..range.start()]);
    result.push_str(inserted);
    result.push_str(&text[range.end()..]);
    offset_ok(&result, edited.cursor)?;
    if let Some(selection) = edited.selection {
        offset_ok(&result, selection.start())?;
        offset_ok(&result, selection.end())?;
    }
    Ok(result)
}

/// The host side of an editable text: the text, its revision, the step it expects next and its limit. The host takes a change only
/// through [`HostText::apply`] and sets a text only through [`HostText::replace`], so neither the revision nor the step can be forgotten.
#[derive(Clone)]
pub struct HostText {
    text: String,
    revision: Revision,
    next_step: u32,
    max_bytes: usize,
}

impl HostText {
    /// The text `text` at the first revision with the limit `max_bytes` (at most the ceiling).
    #[must_use]
    pub fn new(text: &str, max_bytes: usize) -> Self {
        Self {
            text: text.to_owned(),
            revision: Revision::first(),
            next_step: 0,
            max_bytes: max_bytes.min(TEXT_MAX_BYTES_CEILING),
        }
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The revision.
    #[must_use]
    pub const fn revision(&self) -> Revision {
        self.revision
    }

    /// Takes the change when it is based on this revision, is the next step and applies; else the text stays as it was and the step does
    /// not advance, so every later change of this revision is stale until [`HostText::replace`].
    ///
    /// # Errors
    /// `StaleBase` for another revision or another step, then the refusals of the change itself.
    pub fn apply(&mut self, edited: &Edited) -> Result<(), EditRefusal> {
        if edited.base != self.revision || edited.step != self.next_step {
            return Err(EditRefusal::StaleBase);
        }
        let next = self
            .next_step
            .checked_add(1)
            .ok_or(EditRefusal::StaleBase)?;
        self.text = applied(&self.text, self.max_bytes, edited)?;
        self.next_step = next;
        Ok(())
    }

    /// Checks a moved cursor or selection: it must be about this revision and lie on character boundaries inside the text. Nothing is
    /// kept; the host decides what to do with a good one.
    ///
    /// # Errors
    /// `StaleBase` for another revision, `RangeBad` for an empty selection (it must be `None`), `CursorBad` or `NotCharBoundary` for an offset.
    pub fn check_selected(&self, selected: &Selected) -> Result<(), EditRefusal> {
        if selected.base != self.revision {
            return Err(EditRefusal::StaleBase);
        }
        offset_ok(&self.text, selected.cursor)?;
        if let Some(range) = selected.selection {
            if range.start() == range.end() {
                return Err(EditRefusal::RangeBad);
            }
            offset_ok(&self.text, range.start())?;
            offset_ok(&self.text, range.end())?;
        }
        Ok(())
    }

    /// Sets a new text (a load, an undo from the versions, a resync after a refusal): bumps the revision, starts the steps at 0 and answers
    /// the order for the engine. Refused when the text is over the limit.
    ///
    /// # Errors
    /// `TooLarge`.
    pub fn replace(&mut self, text: &str, cursor: Option<usize>) -> Result<SetText, EditRefusal> {
        if text.len() > self.max_bytes {
            return Err(EditRefusal::TooLarge);
        }
        if let Some(at) = cursor {
            offset_ok(text, at)?;
        }
        text.clone_into(&mut self.text);
        self.revision = self.revision.next();
        self.next_step = 0;
        Ok(SetText {
            revision: self.revision,
            text: self.text.clone(),
            cursor,
        })
    }
}

impl fmt::Debug for HostText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "HostText({} bytes, {:?}, next step {})",
            self.text.len(),
            self.revision,
            self.next_step
        )
    }
}

/// The engine side: the changes of one frame in order, counted by step from the last text the host set, typing that continues right after the last insertion joined into one change.
#[derive(Clone, Debug)]
pub struct EditQueue {
    base: Revision,
    next_step: u32,
    changes: Vec<TextChange>,
}

impl EditQueue {
    /// An empty queue over the text of revision `base`.
    #[must_use]
    pub const fn new(base: Revision) -> Self {
        Self {
            base,
            next_step: 0,
            changes: Vec::new(),
        }
    }

    /// The host set a new text: the changes waiting were made on the old one and are dropped, and the queue is based on `revision`.
    pub fn reset(&mut self, revision: Revision) {
        self.base = revision;
        self.next_step = 0;
        self.changes.clear();
    }

    /// Adds a change made after the ones waiting. An insertion that starts exactly where the last insertion ended joins it (while the joined
    /// text stays within [`INSERT_MAX_BYTES`]); anything else is kept in order.
    pub fn push(&mut self, change: TextChange) {
        if let Some(last) = self.changes.last_mut()
            && change.range.start() == change.range.end()
            && change.range.start() == last.range.start() + last.inserted.len()
            && last.inserted.len() + change.inserted.len() <= INSERT_MAX_BYTES
        {
            last.inserted.push_str(&change.inserted);
            return;
        }
        self.changes.push(change);
    }

    /// The report of a cursor or selection moved by the person in this frame, to call BEFORE [`EditQueue::take`]: `None` when the field is
    /// masked (a masked field reports no position), when a change waits (the `Edited` of that change carries the cursor and the selection,
    /// so `Edited` wins), and never for a text the host set (call it only for moves of the person's input).
    #[must_use]
    pub fn selected(
        &self,
        masked: bool,
        cursor: usize,
        selection: Option<ByteRange>,
    ) -> Option<Selected> {
        (!masked && self.changes.is_empty()).then(|| Selected::new(self.base, cursor, selection))
    }

    /// The gestures of the frame, in order, and the queue is empty again. Every change but the last has its cursor at the end of what it
    /// inserted; the last has the `cursor` and `selection` the engine reports.
    pub fn take(&mut self, cursor: usize, selection: Option<ByteRange>) -> Vec<Edited> {
        let count = self.changes.len();
        let (base, first_step) = (self.base, self.next_step);
        self.next_step += u32::try_from(count).unwrap_or(u32::MAX);
        self.changes
            .drain(..)
            .enumerate()
            .map(|(index, change)| {
                let last = index + 1 == count;
                Edited {
                    base,
                    step: first_step.saturating_add(u32::try_from(index).unwrap_or(u32::MAX)),
                    cursor: if last {
                        cursor
                    } else {
                        change.range.start() + change.inserted.len()
                    },
                    selection: if last { selection } else { None },
                    change,
                }
            })
            .collect()
    }
}
