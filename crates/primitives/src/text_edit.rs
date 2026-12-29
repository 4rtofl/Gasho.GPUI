// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text of an input field and what editing does to it, apart from drawing: what `gpui::EntityInputHandler`
//! needs of a field, in the UTF-16 offsets the platform's IME speaks.

use std::borrow::Cow;
use std::ops::Range;
use std::time::Duration;

use icu_segmenter::GraphemeClusterSegmenter;
use web_time::Instant;

/// The text of a field, its selection and the IME's text not committed yet.
///
/// Offsets inside are UTF-8 bytes, always on a character boundary; those from and to the IME are UTF-16 units.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextBuffer {
    text: String,
    utf16_len: usize,
    /// Changes each time the text does, and only then: a field's text is redrawn from what it was shaped into until
    /// it changes.
    version: u64,
    selected_range: Range<usize>,
    /// Whether the cursor is at the start of the selection.
    selection_reversed: bool,
    /// The IME's text still being composed.
    marked_range: Option<Range<usize>>,
    multiline: bool,
    keep_controls: bool,
    /// How many characters the text may have (HTML's `maxLength`): what is typed or pasted past them is left out.
    max_chars: Option<usize>,
    /// What is typed or pasted is put in in capitals, as gasho-web's code fields (`toUpperCase` as it is typed).
    upper: bool,
    /// What Ctrl+Z takes back and Ctrl+Shift+Z puts again.
    history: History,
    /// The changes of the edit being made, recorded once it is done.
    pending: Vec<Change>,
    /// The most UTF-16 units what is typed or pasted may make it (a browser's `maxLength`): what goes past is left out.
    max_len: Option<usize>,
}

/// How long typing may pause and stay one step of the history (CodeMirror's `newGroupDelay`).
const JOIN_WITHIN: Duration = Duration::from_millis(500);
/// How many steps the history keeps (CodeMirror's `minDepth`).
const HISTORY_DEPTH: usize = 100;

/// What an edit was, for whether it joins the step before it: typing joins typing and a deletion one of the same
/// way, as CodeMirror's `history()` joins `input.type` and `delete.*`; a paste, a line break or a word put in by a
/// list stays a step of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Type,
    DeleteBackward,
    DeleteForward,
    Other,
}

/// One piece of text put in place of another, at a UTF-8 offset of the text as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    at: usize,
    removed: String,
    inserted: String,
}

type Selection = (Range<usize>, bool);

/// What one Ctrl+Z takes back: the changes in the order made, and the selection before and after them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    changes: Vec<Change>,
    before: Selection,
    after: Selection,
    kind: Kind,
    at: Instant,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct History {
    done: Vec<Step>,
    undone: Vec<Step>,
}

/// What a character is to the moves by word: CodeMirror's `CharCategory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Word,
    Space,
    Other,
}

/// CodeMirror's `charCategorizer` with no word characters of the language's own: letters, digits and "_" are a word,
/// and so are Japanese, Chinese and Korean (`nonASCIISingleCaseWordChar`).
fn category(c: char) -> Category {
    if c.is_whitespace() {
        return Category::Space;
    }
    let single_case_word = matches!(c,
        '\u{df}' | '\u{587}' | '\u{590}'..='\u{5f4}' | '\u{600}'..='\u{6ff}' | '\u{3040}'..='\u{309f}' |
        '\u{30a0}'..='\u{30ff}' | '\u{3400}'..='\u{4db5}' | '\u{4e00}'..='\u{9fcc}' | '\u{ac00}'..='\u{d7af}');
    let cased = c as u32 > 0x80 && (c.to_uppercase().ne(c.to_lowercase()));
    if c.is_ascii_alphanumeric() || c == '_' || cased || single_case_word {
        Category::Word
    } else {
        Category::Other
    }
}

fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

impl TextBuffer {
    /// An empty buffer. A multiline one keeps the line breaks and tabs it is given; another drops them.
    pub fn new(multiline: bool) -> Self {
        Self {
            multiline,
            ..Self::default()
        }
    }

    /// Typing and pasting make it no longer than `max` UTF-16 units, as an input's `maxLength` keeps it.
    pub fn set_max_len(&mut self, max: Option<usize>) {
        self.max_len = max;
    }

    /// `text` cut to what fits in place of `range` under [`Self::set_max_len`].
    fn fit<'a>(&self, range: &Range<usize>, text: Cow<'a, str>) -> Cow<'a, str> {
        let Some(max) = self.max_len else {
            return text;
        };
        let kept = self.utf16_len - self.text[range.clone()].encode_utf16().count();
        let mut room = max.saturating_sub(kept);
        let end = text
            .char_indices()
            .find(|(_, c)| {
                let over = c.len_utf16() > room;
                room = room.saturating_sub(c.len_utf16());
                over
            })
            .map_or(text.len(), |(at, _)| at);
        match text {
            Cow::Borrowed(t) => Cow::Borrowed(&t[..end]),
            Cow::Owned(mut t) => {
                t.truncate(end);
                Cow::Owned(t)
            }
        }
    }

    pub fn file() -> Self {
        Self {
            multiline: true,
            keep_controls: true,
            ..Self::default()
        }
    }

    /// At most `max` characters are typed or pasted in (HTML's `maxLength`).
    pub fn set_max_chars(&mut self, max: usize) {
        self.max_chars = Some(max);
    }

    /// What is typed or pasted in is put in capitals.
    pub fn set_upper(&mut self, upper: bool) {
        self.upper = upper;
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// The same as before while the text is the same: it does not change when the text is written over with itself.
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn is_multiline(&self) -> bool {
        self.multiline
    }

    pub fn selected_range(&self) -> Range<usize> {
        self.selected_range.clone()
    }

    pub fn selection_reversed(&self) -> bool {
        self.selection_reversed
    }

    pub fn marked_range(&self) -> Option<Range<usize>> {
        self.marked_range.clone()
    }

    /// Whether the IME is composing: Enter then belongs to it.
    pub fn is_composing(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Where the cursor is: the end of the selection it moves.
    pub fn cursor(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    /// Whether the cursor sits on the first logical line (no `\n` before it).
    pub fn is_on_first_line(&self) -> bool {
        !self.text[..self.cursor()].contains('\n')
    }

    /// Whether the cursor sits on the last logical line (no `\n` after it).
    pub fn is_on_last_line(&self) -> bool {
        !self.text[self.cursor()..].contains('\n')
    }

    /// Replaces the text and places the collapsed cursor at `cursor` (clamped to a valid UTF-8 boundary).
    /// Not typed, it starts the history again (gasho-web's `putText`).
    pub fn set_text_at(&mut self, text: &str, cursor: usize) {
        let text = self.clean(text);
        self.splice(0..self.text.len(), &text);
        self.forget_history();
        self.marked_range = None;
        let mut at = cursor.min(self.text.len());
        while at > 0 && !self.text.is_char_boundary(at) {
            at -= 1;
        }
        self.collapse(at);
    }

    /// The UTF-8 offset of a UTF-16 one: back to the start of the character it falls in, and to the end past it.
    pub fn offset_from_utf16(&self, offset: usize) -> usize {
        if offset >= self.utf16_len {
            return self.text.len();
        }
        if self.utf16_len == self.text.len() {
            return offset;
        }
        if offset > self.utf16_len / 2 {
            let mut at = self.utf16_len;
            for (i, c) in self.text.char_indices().rev() {
                at -= c.len_utf16();
                if at <= offset {
                    return i;
                }
            }
            return 0;
        }
        let mut at = 0;
        for (i, c) in self.text.char_indices() {
            at += c.len_utf16();
            if at > offset {
                return i;
            }
        }
        self.text.len()
    }

    /// The UTF-16 offset of a UTF-8 one: back to the start of the character it falls in, and to the end past it.
    #[inline]
    pub fn offset_to_utf16(&self, offset: usize) -> usize {
        if offset >= self.text.len() {
            return self.utf16_len;
        }
        if self.utf16_len == self.text.len() {
            return offset;
        }
        let offset = self.text.floor_char_boundary(offset);
        if offset > self.text.len() / 2 {
            self.utf16_len - utf16_len(&self.text[offset..])
        } else {
            utf16_len(&self.text[..offset])
        }
    }

    pub fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        let start = self.offset_from_utf16(range.start);
        if range.start == range.end {
            return start..start;
        }
        let end = self.offset_from_utf16(range.end);
        start.min(end)..start.max(end)
    }

    #[inline]
    pub fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        let start = self.offset_to_utf16(range.start);
        if range.start == range.end {
            return start..start;
        }
        let end = self.offset_to_utf16(range.end);
        start.min(end)..start.max(end)
    }

    /// The text in a UTF-16 range, with the range it took once on character boundaries.
    pub fn text_for_range(&self, range_utf16: &Range<usize>) -> (String, Range<usize>) {
        let range = self.range_from_utf16(range_utf16);
        let actual = self.range_to_utf16(&range);
        (self.text[range].to_owned(), actual)
    }

    /// Puts `new_text` in place of the UTF-16 range, or of the text being composed, or of the selection, and ends
    /// the composition: what the IME commits and what is typed.
    pub fn replace_text_in_range(&mut self, range_utf16: Option<Range<usize>>, new_text: &str) {
        self.recorded(Kind::Type, |b| {
            let range = b.target(range_utf16);
            let new_text = b.admitted(b.clean(new_text), &range);
            let new_text = b.fit(&range, new_text);
            b.replace(range.clone(), &new_text);
            let cursor = range.start + new_text.len();
            b.collapse(cursor);
            b.marked_range = None;
        });
    }

    /// Puts the IME's text being composed in place of the UTF-16 range, or of the text composed so far, or of the
    /// selection. `new_selected_range_utf16` is the selection in `new_text`; without it the cursor goes after it.
    pub fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
    ) {
        self.recorded(Kind::Type, |b| {
            b.mark_text(range_utf16, new_text, new_selected_range_utf16)
        });
    }

    fn mark_text(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
    ) {
        let range = self.target(range_utf16);
        let new_text = self.clean(new_text);
        self.replace(range.clone(), &new_text);
        let start = range.start;
        self.marked_range = (!new_text.is_empty()).then(|| start..start + new_text.len());
        let within = |offset: usize| {
            let mut utf16 = 0;
            for (at, c) in new_text.char_indices() {
                if utf16 + c.len_utf16() > offset {
                    return start + at;
                }
                utf16 += c.len_utf16();
            }
            start + new_text.len()
        };
        match new_selected_range_utf16 {
            Some(selected) => {
                let (a, b) = (within(selected.start), within(selected.end));
                self.selected_range = a.min(b)..a.max(b);
                self.selection_reversed = false;
            }
            None => self.collapse(start + new_text.len()),
        }
    }

    /// Commits the text being composed as it is.
    pub fn unmark_text(&mut self) {
        self.marked_range = None;
    }

    /// One character left, or to the start of the selection; with `extend`, the selection's moving end.
    pub fn move_left(&mut self, extend: bool) {
        if !extend && !self.selected_range.is_empty() {
            self.collapse(self.selected_range.start);
        } else {
            self.go(self.previous_boundary(self.cursor()), extend);
        }
    }

    /// One character right, or to the end of the selection; with `extend`, the selection's moving end.
    pub fn move_right(&mut self, extend: bool) {
        if !extend && !self.selected_range.is_empty() {
            self.collapse(self.selected_range.end);
        } else {
            self.go(self.next_boundary(self.cursor()), extend);
        }
    }

    /// To the start of the cursor's line.
    pub fn move_home(&mut self, extend: bool) {
        let cursor = self.cursor();
        let start = self.text[..cursor].rfind('\n').map_or(0, |at| at + 1);
        self.go(start, extend);
    }

    /// To the end of the cursor's line.
    pub fn move_end(&mut self, extend: bool) {
        let cursor = self.cursor();
        let end = self.text[cursor..].find('\n').map_or(self.text.len(), |at| cursor + at);
        self.go(end, extend);
    }

    /// To the start of the line, up to the line break before it, of the selection's start; with `extend`, the
    /// selection grows to it, keeping its end (NSTextView's `moveToBeginningOfParagraph:`, Ctrl+A on macOS, and
    /// `moveToBeginningOfParagraphAndModifySelection:` with Shift).
    pub fn move_to_paragraph_start(&mut self, extend: bool) {
        let (start, _) = self.line_at(self.selected_range.start);
        if extend {
            self.select(start..self.selected_range.end, true);
        } else {
            self.collapse(start);
        }
    }

    /// To the end of the line, up to the line break after it, of the selection's end; with `extend`, the selection
    /// grows to it, keeping its start (NSTextView's `moveToEndOfParagraph:`, Ctrl+E on macOS).
    pub fn move_to_paragraph_end(&mut self, extend: bool) {
        let (_, end) = self.line_at(self.selected_range.end);
        if extend {
            self.select(self.selected_range.start..end, false);
        } else {
            self.collapse(end);
        }
    }

    /// To a UTF-8 offset, such as where the mouse points: back to the start of the character it falls in.
    pub fn move_to(&mut self, offset: usize, extend: bool) {
        let mut offset = offset.min(self.text.len());
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        self.go(offset, extend);
    }

    pub fn select_all(&mut self) {
        self.selected_range = 0..self.text.len();
        self.selection_reversed = false;
    }

    /// Deletes the selection, or the character before the cursor.
    pub fn backspace(&mut self) {
        self.recorded(Kind::DeleteBackward, |b| {
            if b.selected_range.is_empty() {
                b.go(b.previous_boundary(b.cursor()), true);
            }
            b.put("");
        });
    }

    /// Deletes the selection, or the character after the cursor.
    pub fn delete(&mut self) {
        self.recorded(Kind::DeleteForward, |b| {
            if b.selected_range.is_empty() {
                b.go(b.next_boundary(b.cursor()), true);
            }
            b.put("");
        });
    }

    /// Deletes the selection, or the word before the cursor (CodeMirror's `deleteGroupBackward`, Ctrl+Backspace): a
    /// space just before it goes with the word, and at the start of a line the line break goes alone.
    pub fn delete_word_backward(&mut self) {
        self.recorded(Kind::DeleteBackward, |b| {
            if b.selected_range.is_empty() {
                let head = b.cursor();
                let line_start = b.text[..head].rfind('\n').map_or(0, |at| at + 1);
                let mut at = head;
                let mut cat = None;
                if at == line_start {
                    at = b.previous_boundary(at);
                } else {
                    for (i, c) in b.text[line_start..head].char_indices().rev() {
                        let next = category(c);
                        if cat.is_some_and(|cat| cat != next) {
                            break;
                        }
                        if c != ' ' || at != head {
                            cat = Some(next);
                        }
                        at = line_start + i;
                    }
                }
                b.go(at, true);
            }
            b.put("");
        });
    }

    /// Deletes the selection, or the word after the cursor (CodeMirror's `deleteGroupForward`, Ctrl+Delete).
    pub fn delete_word_forward(&mut self) {
        self.recorded(Kind::DeleteForward, |b| {
            if b.selected_range.is_empty() {
                let head = b.cursor();
                let line_end = b.text[head..].find('\n').map_or(b.text.len(), |at| head + at);
                let mut at = head;
                let mut cat = None;
                if at == line_end {
                    at = b.next_boundary(at);
                } else {
                    for c in b.text[head..line_end].chars() {
                        let next = category(c);
                        if cat.is_some_and(|cat| cat != next) {
                            break;
                        }
                        if c != ' ' || at != head {
                            cat = Some(next);
                        }
                        at += c.len_utf8();
                    }
                }
                b.go(at, true);
            }
            b.put("");
        });
    }

    /// Deletes the selection, or from the cursor to the UTF-8 `offset`.
    pub fn delete_to(&mut self, offset: usize) {
        let kind = if offset < self.cursor() {
            Kind::DeleteBackward
        } else {
            Kind::DeleteForward
        };
        self.recorded(kind, |b| {
            if b.selected_range.is_empty() {
                b.move_to(offset, true);
            }
            b.put("");
        });
    }

    /// Deletes the selection, or from the cursor to the end of its line, or there the line break (NSTextView's
    /// `deleteToEndOfParagraph:`, Ctrl+K on macOS), giving back what it deleted.
    pub fn delete_to_paragraph_end(&mut self) -> Option<String> {
        let range = if self.selected_range.is_empty() {
            let cursor = self.cursor();
            let (_, end) = self.line_at(cursor);
            let end = if end == cursor { self.next_boundary(cursor) } else { end };
            cursor..end
        } else {
            self.selected_range.clone()
        };
        if range.is_empty() {
            return None;
        }
        let deleted = self.text[range.clone()].to_owned();
        self.recorded(Kind::DeleteForward, |b| {
            b.select(range, false);
            b.put("");
        });
        Some(deleted)
    }

    /// Swaps the characters before and after the cursor and goes past them, or at the end of a line the two before it
    /// (NSTextView's `transpose:`, Ctrl+T on macOS): nothing while a selection is made.
    pub fn transpose(&mut self) {
        if !self.selected_range.is_empty() {
            return;
        }
        let cursor = self.cursor();
        let (start, mid, end) = if self.line_at(cursor).1 == cursor {
            let mid = self.previous_boundary(cursor);
            (self.previous_boundary(mid), mid, cursor)
        } else {
            (self.previous_boundary(cursor), cursor, self.next_boundary(cursor))
        };
        if start == mid || mid == end {
            return;
        }
        let swapped = [&self.text[mid..end], &self.text[start..mid]].concat();
        self.recorded(Kind::Other, |b| {
            b.select(start..end, false);
            b.put(&swapped);
        });
    }

    /// Puts a line break in place of the selection, the cursor staying before it (NSTextView's
    /// `insertNewlineIgnoringFieldEditor:` then `moveBackward:`, Ctrl+O on macOS).
    pub fn open_line(&mut self) {
        self.recorded(Kind::Other, |b| {
            let start = b.selected_range.start;
            b.put("\n");
            b.collapse(start);
        });
    }

    /// To the start of the word before the cursor (CodeMirror's `cursorGroupLeft`, Ctrl+←): spaces and line breaks
    /// before it are passed over.
    pub fn move_word_left(&mut self, extend: bool) {
        if !extend && !self.selected_range.is_empty() {
            self.collapse(self.selected_range.start);
            return;
        }
        let head = self.cursor();
        let mut at = head;
        let mut cat = None;
        for (i, c) in self.text[..head].char_indices().rev() {
            let next = category(c);
            match cat {
                None | Some(Category::Space) => cat = Some(next),
                Some(cat) if cat != next => break,
                Some(_) => {}
            }
            at = i;
        }
        self.go(at, extend);
    }

    /// To the end of the word after the cursor (CodeMirror's `cursorGroupRight`, Ctrl+→).
    pub fn move_word_right(&mut self, extend: bool) {
        if !extend && !self.selected_range.is_empty() {
            self.collapse(self.selected_range.end);
            return;
        }
        let head = self.cursor();
        let mut at = head;
        let mut cat = None;
        for c in self.text[head..].chars() {
            let next = category(c);
            match cat {
                None | Some(Category::Space) => cat = Some(next),
                Some(cat) if cat != next => break,
                Some(_) => {}
            }
            at += c.len_utf8();
        }
        self.go(at, extend);
    }

    /// The word at a UTF-8 offset, as a double click selects it (CodeMirror's `groupAt`): the characters of the
    /// same kind as the one after it (before it at the end of a line), within its line.
    pub fn word_at(&self, offset: usize) -> Range<usize> {
        let offset = self.text.floor_char_boundary(offset.min(self.text.len()));
        let (start, end) = self.line_at(offset);
        if start == end {
            return offset..offset;
        }
        let line = &self.text[start..end];
        let local = offset - start;
        let c = if local == line.len() {
            line[..local].chars().next_back()
        } else {
            line[local..].chars().next()
        };
        let Some(cat) = c.map(category) else {
            return offset..offset;
        };
        let from = line[..local]
            .char_indices()
            .rev()
            .take_while(|&(_, c)| category(c) == cat)
            .last()
            .map_or(local, |(at, _)| at);
        let to = line[local..]
            .char_indices()
            .find(|&(_, c)| category(c) != cat)
            .map_or(line.len(), |(at, _)| local + at);
        start + from..start + to
    }

    /// The line at a UTF-8 offset with the line break after it, as a triple click selects it.
    pub fn line_with_break_at(&self, offset: usize) -> Range<usize> {
        let (start, end) = self.line_at(offset.min(self.text.len()));
        start..(end + 1).min(self.text.len())
    }

    /// Selects `range`, the cursor at its start with `reversed`.
    pub fn select(&mut self, range: Range<usize>, reversed: bool) {
        let fit = |at: usize| self.text.floor_char_boundary(at.min(self.text.len()));
        let (start, end) = (fit(range.start), fit(range.end));
        self.selected_range = start.min(end)..start.max(end);
        self.selection_reversed = reversed && start != end;
    }

    /// Where the line the UTF-8 offset is on starts and ends, without its line break.
    fn line_at(&self, offset: usize) -> (usize, usize) {
        let start = self.text[..offset].rfind('\n').map_or(0, |at| at + 1);
        let end = self.text[offset..].find('\n').map_or(self.text.len(), |at| offset + at);
        (start, end)
    }

    /// Takes back the last step of the history: its text and the selection before it. Whether there was one.
    pub fn undo(&mut self) -> bool {
        let Some(step) = self.history.done.pop() else {
            return false;
        };
        for change in step.changes.iter().rev() {
            self.splice(change.at..change.at + change.inserted.len(), &change.removed);
        }
        self.marked_range = None;
        self.restore(&step.before);
        self.history.undone.push(step);
        true
    }

    /// Puts again the last step taken back. Whether there was one.
    pub fn redo(&mut self) -> bool {
        let Some(step) = self.history.undone.pop() else {
            return false;
        };
        for change in &step.changes {
            self.splice(change.at..change.at + change.removed.len(), &change.inserted);
        }
        self.marked_range = None;
        self.restore(&step.after);
        self.history.done.push(step);
        true
    }

    /// Replaces the whole text with `text`, the cursor at `cursor`, as an edit Ctrl+Z takes back: a word that a list
    /// puts in place of what was typed (gasho-web's `input.complete`).
    pub fn edit_text_at(&mut self, text: &str, cursor: usize) {
        self.recorded(Kind::Other, |b| {
            let text = b.clean(text);
            let prefix = b
                .text
                .char_indices()
                .zip(text.chars())
                .find(|((_, old), new)| old != new)
                .map_or(b.text.len().min(text.len()), |((at, _), _)| at);
            let suffix = b.text[prefix..]
                .chars()
                .rev()
                .zip(text[prefix..].chars().rev())
                .take_while(|(old, new)| old == new)
                .map(|(a, _)| a.len_utf8())
                .sum::<usize>();
            let end = b.text.len() - suffix;
            b.replace(prefix..end, &text[prefix..text.len() - suffix]);
            b.marked_range = None;
            let mut at = cursor.min(b.text.len());
            while !b.text.is_char_boundary(at) {
                at -= 1;
            }
            b.collapse(at);
        });
    }

    /// The selection's text, if anything is selected.
    pub fn selected_text(&self) -> Option<&str> {
        (!self.selected_range.is_empty()).then(|| &self.text[self.selected_range.clone()])
    }

    /// Deletes the selection, giving back its text.
    pub fn cut(&mut self) -> Option<String> {
        let text = self.selected_text()?.to_owned();
        self.insert("");
        Some(text)
    }

    pub fn paste(&mut self, text: &str) {
        self.insert(text);
    }

    /// Puts `text` in place of the selection, the cursor after it. Line breaks and tabs stay only in a multiline
    /// buffer.
    pub fn insert(&mut self, text: &str) {
        self.recorded(Kind::Other, |b| b.put(text));
    }

    fn put(&mut self, text: &str) {
        let range = self.selected_range.clone();
        let text = self.admitted(self.clean(text), &range);
        let text = self.fit(&range, text);
        self.replace(range.clone(), &text);
        self.collapse(range.start + text.len());
        self.marked_range = None;
    }

    /// Replaces the whole text, the cursor at its end. Not typed, it starts the history again.
    pub fn set_text(&mut self, text: &str) {
        let text = self.clean(text);
        self.splice(0..self.text.len(), &text);
        self.forget_history();
        self.collapse(self.text.len());
        self.marked_range = None;
    }

    pub fn clear(&mut self) {
        self.set_text("");
    }

    /// What editing replaces: the UTF-16 range given, else the text being composed, else the selection.
    fn target(&self, range_utf16: Option<Range<usize>>) -> Range<usize> {
        match range_utf16 {
            Some(range) => self.range_from_utf16(&range),
            None => self.marked_range.clone().unwrap_or_else(|| self.selected_range.clone()),
        }
    }

    /// `text`, to be put in place of `range`, as the field takes it: in capitals, and cut to the characters left.
    fn admitted<'a>(&self, text: Cow<'a, str>, range: &Range<usize>) -> Cow<'a, str> {
        let mut text = text;
        if self.upper && text.chars().any(char::is_lowercase) {
            text = Cow::Owned(text.to_uppercase());
        }
        if let Some(max) = self.max_chars {
            let kept = self.text.chars().count() - self.text[range.clone()].chars().count();
            let room = max.saturating_sub(kept);
            if let Some((cut, _)) = text.char_indices().nth(room) {
                text.to_mut().truncate(cut);
            }
        }
        text
    }

    fn clean<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if let Some(c) = text.chars().next()
            && c.len_utf8() == text.len()
            && !c.is_control()
        {
            return Cow::Borrowed(text);
        }
        let mut text = if self.multiline || self.keep_controls {
            normalize_newlines(text)
        } else {
            Cow::Borrowed(text)
        };
        let keep = |c: char| !c.is_control() || (self.multiline && matches!(c, '\n' | '\t'));
        if !self.keep_controls && text.chars().any(|c| !keep(c)) {
            text.to_mut().retain(keep);
        }
        text
    }

    /// Puts `text` in place of `range`, recording the change for the history.
    fn replace(&mut self, range: Range<usize>, text: &str) {
        if self.text[range.clone()] == *text {
            return;
        }
        self.pending.push(Change {
            at: range.start,
            removed: self.text[range.clone()].to_owned(),
            inserted: text.to_owned(),
        });
        self.splice(range, text);
    }

    /// Runs an edit, and records what it changed as a step of the history, or as a part of the step before it when
    /// it joins it: the IME's text while it is composed, or typing (or deleting the same way) next to it within
    /// [`JOIN_WITHIN`].
    fn recorded(&mut self, kind: Kind, edit: impl FnOnce(&mut Self)) {
        let before = (self.selected_range.clone(), self.selection_reversed);
        let composing = self.marked_range.is_some();
        self.pending.clear();
        edit(self);
        if self.pending.is_empty() {
            return;
        }
        let changes = std::mem::take(&mut self.pending);
        let after = (self.selected_range.clone(), self.selection_reversed);
        let now = Instant::now();
        self.history.undone.clear();
        if let Some(last) = self.history.done.last_mut() {
            let next = &changes[0];
            let touches = last.changes.last().is_some_and(|prev| {
                let (from, to) = (prev.at, prev.at + prev.inserted.len());
                next.at <= to && next.at + next.removed.len() >= from
            });
            let joins = composing
                || (kind != Kind::Other && last.kind == kind && now.duration_since(last.at) < JOIN_WITHIN && touches);
            if joins {
                last.changes.extend(changes);
                last.after = after;
                last.at = now;
                return;
            }
        }
        if self.history.done.len() == HISTORY_DEPTH {
            self.history.done.remove(0);
        }
        self.history.done.push(Step {
            changes,
            before,
            after,
            kind,
            at: now,
        });
    }

    fn forget_history(&mut self) {
        self.history = History::default();
        self.pending.clear();
    }

    fn restore(&mut self, (range, reversed): &Selection) {
        let end = self.text.len();
        self.selected_range = range.start.min(end)..range.end.min(end);
        self.selection_reversed = *reversed;
    }

    /// Puts `text` in place of `range`, as it is.
    fn splice(&mut self, range: Range<usize>, text: &str) {
        if self.text[range.clone()] == *text {
            return;
        }
        if range.start == self.text.len() {
            self.text.push_str(text);
        } else {
            if range.len() == self.text.len() {
                self.utf16_len = 0;
            } else {
                self.utf16_len -= utf16_len(&self.text[range.clone()]);
            }
            self.text.replace_range(range, text);
            if self.text.capacity() > 64 * 1024 && self.text.len() < self.text.capacity() / 4 {
                self.text.shrink_to_fit();
            }
        }
        self.utf16_len += utf16_len(text);
        self.version += 1;
    }

    fn collapse(&mut self, offset: usize) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
    }

    /// Moves the cursor to `offset`, keeping the other end of the selection with `extend`.
    fn go(&mut self, offset: usize, extend: bool) {
        if !extend {
            self.collapse(offset);
            return;
        }
        let anchor = if self.selection_reversed {
            self.selected_range.end
        } else {
            self.selected_range.start
        };
        self.selection_reversed = offset < anchor;
        self.selected_range = anchor.min(offset)..anchor.max(offset);
    }

    /// Where the character before `offset` starts, or the line break at the start of a line. A character is one as it
    /// is seen (a grapheme cluster): an emoji or a letter with its marks may be several `char`s. Where one starts can
    /// hang on all that is before it (a row of flags), but never on another line: a long text is not gone through.
    fn previous_boundary(&self, offset: usize) -> usize {
        let (start, _) = self.line_at(offset);
        if offset == start {
            return start.saturating_sub(1);
        }
        GraphemeClusterSegmenter::new()
            .segment_str(&self.text[start..offset])
            .map(|at| start + at)
            .take_while(|&at| at < offset)
            .last()
            .unwrap_or(start)
    }

    /// Where the character after `offset` ends, as [`Self::previous_boundary`] tells characters.
    fn next_boundary(&self, offset: usize) -> usize {
        let (start, end) = self.line_at(offset);
        if offset == end {
            return (end + 1).min(self.text.len());
        }
        GraphemeClusterSegmenter::new()
            .segment_str(&self.text[start..end])
            .map(|at| start + at)
            .find(|&at| at > offset)
            .unwrap_or(end)
    }
}

/// `text` with its lines ended by `\n` alone. Not gasho-gpui-core's of the same name (`file_text`), which this crate is
/// below.
fn normalize_newlines(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

#[test]
fn replacing_a_large_paste_releases_the_unused_space() {
    let mut buffer = TextBuffer::new(true);
    buffer.set_text(&"あ".repeat(100_000));
    buffer.set_text("続き");
    assert_eq!(buffer.text(), "続き");
    assert!(buffer.text.capacity() < 64 * 1024);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(buffer: &mut TextBuffer, text: &str) {
        for c in text.chars() {
            buffer.replace_text_in_range(None, c.encode_utf8(&mut [0; 4]));
        }
    }

    fn at(text: &str, cursor: usize) -> TextBuffer {
        let mut buffer = TextBuffer::new(true);
        buffer.set_text_at(text, cursor);
        buffer
    }

    // CodeMirror's `history()`: what is typed in a row is one step, a paste another, and Ctrl+Shift+Z puts it again.
    #[test]
    fn undo_takes_back_what_was_typed_in_a_row_then_redo_puts_it_again() {
        let mut buffer = TextBuffer::new(true);
        typed(&mut buffer, "hello");
        buffer.paste(" world");
        typed(&mut buffer, "!");
        assert!(buffer.undo());
        assert_eq!(buffer.text(), "hello world");
        assert!(buffer.undo());
        assert_eq!(buffer.text(), "hello");
        assert!(buffer.undo());
        assert_eq!(buffer.text(), "");
        assert!(!buffer.undo());
        assert!(buffer.redo());
        assert!(buffer.redo());
        assert_eq!(buffer.text(), "hello world");
        assert_eq!(buffer.selected_range(), 11..11);
        assert!(buffer.redo());
        assert!(!buffer.redo());
        assert_eq!(buffer.text(), "hello world!");
    }

    #[test]
    fn undo_puts_the_selection_back_as_it_was() {
        let mut buffer = at("hello world", 0);
        buffer.select(6..11, false);
        typed(&mut buffer, "x");
        assert_eq!(buffer.text(), "hello x");
        buffer.undo();
        assert_eq!(buffer.text(), "hello world");
        assert_eq!(buffer.selected_range(), 6..11);
    }

    #[test]
    fn typing_elsewhere_or_deleting_is_a_step_of_its_own() {
        let mut buffer = TextBuffer::new(true);
        typed(&mut buffer, "ab");
        buffer.backspace();
        buffer.backspace();
        typed(&mut buffer, "cd");
        buffer.move_to(0, false);
        typed(&mut buffer, "e");
        assert_eq!(buffer.text(), "ecd");
        buffer.undo();
        assert_eq!(buffer.text(), "cd");
        buffer.undo();
        assert_eq!(buffer.text(), "");
        buffer.undo();
        assert_eq!(buffer.text(), "ab");
        buffer.undo();
        assert_eq!(buffer.text(), "");
    }

    #[test]
    fn a_new_edit_drops_what_was_taken_back() {
        let mut buffer = TextBuffer::new(true);
        typed(&mut buffer, "a");
        buffer.insert("\n");
        buffer.undo();
        typed(&mut buffer, "b");
        assert!(!buffer.redo());
        assert_eq!(buffer.text(), "ab");
    }

    // What the IME composed is taken back with what it was typed after, not one conversion at a time.
    #[test]
    fn the_text_the_ime_composed_is_one_step() {
        let mut buffer = TextBuffer::new(true);
        buffer.replace_and_mark_text_in_range(None, "に", None);
        buffer.replace_and_mark_text_in_range(None, "にほん", None);
        buffer.replace_text_in_range(None, "日本");
        assert_eq!(buffer.text(), "日本");
        buffer.undo();
        assert_eq!(buffer.text(), "");
        assert_eq!(buffer.marked_range(), None);
    }

    // gasho-web's `putText`: a text put in from elsewhere (a sent text called back, the box emptied) is not undone.
    #[test]
    fn a_text_set_from_elsewhere_starts_the_history_again() {
        let mut buffer = TextBuffer::new(true);
        typed(&mut buffer, "sent");
        buffer.set_text("");
        assert!(!buffer.undo());
        buffer.set_text_at("recalled", 0);
        assert!(!buffer.undo());
        assert_eq!(buffer.text(), "recalled");
    }

    #[test]
    fn an_emoji_put_in_for_its_name_is_taken_back_to_the_name() {
        let mut buffer = TextBuffer::new(true);
        typed(&mut buffer, "見て :tada");
        buffer.edit_text_at("見て 🎉", "見て 🎉".len());
        assert_eq!(buffer.text(), "見て 🎉");
        buffer.undo();
        assert_eq!(buffer.text(), "見て :tada");
        assert_eq!(buffer.cursor(), "見て :tada".len());
    }

    // CodeMirror's `cursorGroupLeft`/`Right`: spaces before a word go with it, a word ends where its kind of character
    // does, and a line break is passed over as a space.
    #[test]
    fn ctrl_arrows_move_a_word_at_a_time() {
        let text = "foo bar.baz  qux\nnext";
        let mut buffer = at(text, 0);
        let mut stops = Vec::new();
        for _ in 0..8 {
            buffer.move_word_right(false);
            stops.push(buffer.cursor());
        }
        assert_eq!(stops, [3, 7, 8, 11, 16, 21, 21, 21]);
        let mut stops = Vec::new();
        for _ in 0..8 {
            buffer.move_word_left(false);
            stops.push(buffer.cursor());
        }
        assert_eq!(stops, [17, 13, 8, 7, 4, 0, 0, 0]);
        buffer.move_word_right(true);
        assert_eq!(buffer.selected_text(), Some("foo"));
    }

    #[test]
    fn japanese_is_one_word_up_to_a_space_or_a_mark() {
        let mut buffer = at("日本語のテキスト、次", 0);
        buffer.move_word_right(false);
        assert_eq!(&buffer.text()[..buffer.cursor()], "日本語のテキスト");
    }

    // CodeMirror's `deleteGroupBackward`/`Forward`: one space next to the cursor goes with the word; at a line's end
    // only the line break goes.
    #[test]
    fn ctrl_backspace_and_ctrl_delete_delete_a_word() {
        let mut buffer = at("one two three", 13);
        buffer.delete_word_backward();
        assert_eq!(buffer.text(), "one two ");
        buffer.delete_word_backward();
        assert_eq!(buffer.text(), "one ");
        let mut buffer = at("one  two", 5);
        buffer.delete_word_backward();
        assert_eq!(buffer.text(), "onetwo", "the spaces, not the word before them");
        let mut buffer = at("a\nb", 2);
        buffer.delete_word_backward();
        assert_eq!(buffer.text(), "ab");
        let mut buffer = at("one two three", 0);
        buffer.delete_word_forward();
        assert_eq!(buffer.text(), " two three");
        buffer.delete_word_forward();
        assert_eq!(buffer.text(), " three");
        let mut buffer = at("a\nb", 1);
        buffer.delete_word_forward();
        assert_eq!(buffer.text(), "ab");
        buffer.undo();
        assert_eq!(buffer.text(), "a\nb");
    }

    #[test]
    fn a_double_click_selects_a_word_and_a_triple_click_its_line() {
        let buffer = at("say hello.world\nnext", 0);
        assert_eq!(buffer.word_at(5), 4..9);
        assert_eq!(buffer.word_at(9), 9..10);
        assert_eq!(buffer.word_at(3), 3..4);
        assert_eq!(buffer.word_at(15), 10..15, "at the end of a line, the word before it");
        assert_eq!(buffer.line_with_break_at(5), 0..16);
        assert_eq!(buffer.line_with_break_at(17), 16..20);
        assert_eq!(at("a\n\nb", 0).word_at(2), 2..2);
    }

    #[test]
    fn a_field_with_a_limit_takes_no_more_and_a_code_field_capitals() {
        let mut buffer = TextBuffer::new(false);
        buffer.set_max_chars(5);
        buffer.paste("あいうえおか");
        assert_eq!(buffer.text(), "あいうえお");
        buffer.replace_text_in_range(None, "x");
        assert_eq!(buffer.text(), "あいうえお", "nothing past the limit is typed");
        buffer.select_all();
        buffer.replace_text_in_range(None, "abc");
        assert_eq!(buffer.text(), "abc", "what is replaced makes room");

        let mut code = TextBuffer::new(false);
        code.set_upper(true);
        code.replace_text_in_range(None, "ab");
        code.paste("cd-2");
        assert_eq!(code.text(), "ABCD-2");
    }
}
