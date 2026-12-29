//! Live editing of a text: the change the engine reports, the text the host sets, and the checks the host makes before it takes a change.
//!
//! The engine keeps one editing state per node (the editing of the toolkit is wrapped, never rebuilt), the host and its record keep the TRUTH
//! of the text. A change names the revision it is based on; every text the host sets bumps the revision, so an edit based on an older text
//! is dropped, not applied. Offsets are UTF-8 BYTE offsets on character boundaries. Texts are bounded: the field's `max-bytes` (a number slot of
//! the node, at most [`TEXT_MAX_BYTES_CEILING`]) and [`INSERT_MAX_BYTES`] for one change (a paste). The `Debug` of a change or of a text shows
//! only lengths, so a secret field never reaches a log through a derived print.
//!
//! Every change names the revision AND its step: the changes of one base are counted from 0, each range is relative to the text after the
//! change before it, and the host takes only the next step ([`HostText::apply`]). A change the host refuses does not advance the step, so
//! every later change of that base is stale too (it was made on a text the host never got) until the host sets a new text.
//!
//! Pattern: Value objects with checked constructors, a host-side value ([`HostText`]) that keeps the text, the revision and the next step,
//! and a coalescer ([`EditQueue`]) that joins the typing of one frame in order.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fmt;

/// The most bytes one change may insert (a paste is bounded per gesture; the host checks again).
pub const INSERT_MAX_BYTES: usize = 65_536;
/// The most bytes any editable text may have, whatever a node says.
pub const TEXT_MAX_BYTES_CEILING: usize = 16_777_216;
/// The number slot of a node that carries the limit of its text in bytes.
pub const MAX_BYTES_SLOT: &str = "max-bytes";

/// The revision of a text: bumped by every text the host sets. A change names the one it is based on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(u64);

impl Revision {
    /// The first revision of a text.
    #[must_use]
    pub const fn first() -> Self {
        Self(1)
    }

    /// The revision after this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Why a change or a text was refused. The host names it in its log and answers with a new text of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditRefusal {
    /// The change is based on another revision than the text has now (an edit that crossed a set text).
    StaleBase,
    /// A range runs past the text or ends before it starts.
    RangeBad,
    /// An offset is inside a character.
    NotCharBoundary,
    /// The text after the change would be longer than its limit.
    TooLarge,
    /// The inserted text is longer than one change may insert.
    InsertTooLarge,
    /// The cursor or the selection lies outside the text after the change.
    CursorBad,
}

/// A range of bytes of a text: `start <= end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByteRange {
    start: usize,
    end: usize,
}

impl ByteRange {
    /// The range `start..end`.
    ///
    /// # Errors
    /// `RangeBad` when `end` is before `start`.
    pub const fn new(start: usize, end: usize) -> Result<Self, EditRefusal> {
        if end < start {
            return Err(EditRefusal::RangeBad);
        }
        Ok(Self { start, end })
    }

    /// The empty range at `at` (an insertion).
    #[must_use]
    pub const fn at(at: usize) -> Self {
        Self { start: at, end: at }
    }

    /// The first byte.
    #[must_use]
    pub const fn start(self) -> usize {
        self.start
    }

    /// The byte after the last.
    #[must_use]
    pub const fn end(self) -> usize {
        self.end
    }
}

/// One change of a text: the bytes of `range` become `inserted`.
#[derive(Clone, PartialEq, Eq)]
pub struct TextChange {
    /// The bytes that go.
    pub range: ByteRange,
    /// The bytes that come.
    pub inserted: String,
}

impl TextChange {
    /// The change, refused when it inserts more than [`INSERT_MAX_BYTES`].
    ///
    /// # Errors
    /// `InsertTooLarge`.
    pub fn new(range: ByteRange, inserted: &str) -> Result<Self, EditRefusal> {
        if inserted.len() > INSERT_MAX_BYTES {
            return Err(EditRefusal::InsertTooLarge);
        }
        Ok(Self {
            range,
            inserted: inserted.to_owned(),
        })
    }
}

impl fmt::Debug for TextChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "TextChange({:?}, {} bytes)",
            self.range,
            self.inserted.len()
        )
    }
}

/// The gesture of an edited text: the change, the revision it is based on, and where the cursor and the selection are after it.
#[derive(Clone, PartialEq, Eq)]
pub struct Edited {
    /// The revision of the text the change was made on.
    pub base: Revision,
    /// The place of the change among those of that revision: 0 for the first, then 1, 2 ... (the host takes only the next one).
    pub step: u32,
    /// The change.
    pub change: TextChange,
    /// The cursor after the change (a byte offset).
    pub cursor: usize,
    /// The selection after the change, when there is one.
    pub selection: Option<ByteRange>,
}

impl fmt::Debug for Edited {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Edited({:?}, step {}, {:?})",
            self.base, self.step, self.change
        )
    }
}

/// What the host sets: a whole new text, with the revision it has now and, when it knows it, the cursor.
#[derive(Clone, PartialEq, Eq)]
pub struct SetText {
    /// The revision of the new text (the host bumped it).
    pub revision: Revision,
    /// The text.
    pub text: String,
    /// The cursor, when the host sets one.
    pub cursor: Option<usize>,
}

impl fmt::Debug for SetText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SetText({:?}, {} bytes)", self.revision, self.text.len())
    }
}

/// The limit of a text in bytes: what the node says, at most the ceiling; no limit given is the ceiling.
#[must_use]
pub fn max_bytes_of(node: &crate::Node) -> usize {
    node.number_slot(MAX_BYTES_SLOT)
        .and_then(|n| usize::try_from(n).ok())
        .map_or(TEXT_MAX_BYTES_CEILING, |n| n.min(TEXT_MAX_BYTES_CEILING))
}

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
