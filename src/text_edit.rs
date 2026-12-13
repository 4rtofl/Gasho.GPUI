//! The text of an input field and what editing does to it, apart from drawing: what `gpui::EntityInputHandler`
//! needs of a field, in the UTF-16 offsets the platform's IME speaks.

use std::borrow::Cow;
use std::ops::Range;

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
}

fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

impl TextBuffer {
    /// An empty buffer. A multiline one keeps the line breaks it is given; another drops them.
    pub fn new(multiline: bool) -> Self {
        Self {
            multiline,
            ..Self::default()
        }
    }

    pub fn file() -> Self {
        Self {
            multiline: true,
            keep_controls: true,
            ..Self::default()
        }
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
    pub fn set_text_at(&mut self, text: &str, cursor: usize) {
        let text = self.clean(text);
        self.replace(0..self.text.len(), &text);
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
        let range = self.target(range_utf16);
        let new_text = self.clean(new_text);
        self.replace(range.clone(), &new_text);
        let cursor = range.start + new_text.len();
        self.collapse(cursor);
        self.marked_range = None;
    }

    /// Puts the IME's text being composed in place of the UTF-16 range, or of the text composed so far, or of the
    /// selection. `new_selected_range_utf16` is the selection in `new_text`; without it the cursor goes after it.
    pub fn replace_and_mark_text_in_range(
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
        if self.selected_range.is_empty() {
            self.go(self.previous_boundary(self.cursor()), true);
        }
        self.insert("");
    }

    /// Deletes the selection, or the character after the cursor.
    pub fn delete(&mut self) {
        if self.selected_range.is_empty() {
            self.go(self.next_boundary(self.cursor()), true);
        }
        self.insert("");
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

    /// Puts `text` in place of the selection, the cursor after it. A line break stays only in a multiline buffer.
    pub fn insert(&mut self, text: &str) {
        let text = self.clean(text);
        let range = self.selected_range.clone();
        self.replace(range.clone(), &text);
        self.collapse(range.start + text.len());
        self.marked_range = None;
    }

    /// Replaces the whole text, the cursor at its end.
    pub fn set_text(&mut self, text: &str) {
        let text = self.clean(text);
        self.replace(0..self.text.len(), &text);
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

    fn clean<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if let Some(c) = text.chars().next()
            && c.len_utf8() == text.len()
            && !c.is_control()
        {
            return Cow::Borrowed(text);
        }
        let mut text = if self.multiline || self.keep_controls {
            crate::file_text::normalize_newlines(text)
        } else {
            Cow::Borrowed(text)
        };
        let keep = |c: char| !c.is_control() || (self.multiline && c == '\n');
        if !self.keep_controls && text.chars().any(|c| !keep(c)) {
            text.to_mut().retain(keep);
        }
        text
    }

    fn replace(&mut self, range: Range<usize>, text: &str) {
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

    fn previous_boundary(&self, offset: usize) -> usize {
        self.text[..offset].char_indices().next_back().map_or(0, |(at, _)| at)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.text[offset..]
            .chars()
            .next()
            .map_or(self.text.len(), |c| offset + c.len_utf8())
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
