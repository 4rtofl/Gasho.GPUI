// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! One terminal a built-in plugin opens: the login shell of a session's folder, which gasho-daemon keeps running and
//! gasho-hub relays to this connection only (`terminal.*`, Gasho.Hub's `docs/terminal.md`). As gasho-web's
//! `lib/terminals.ts`: opened at the size it is drawn at, keys typed while it opens sent once it is open, and opened
//! again after a new connection to gasho-hub, which draws the screen again (`reset`). The screen is kept by `vt100`.

use std::{cmp::Ordering, num::NonZeroU16, ops::Range};

use crate::i18n;
use crate::state::{ClientToHub, HubToClient};

/// What this app's `terminal.open` request IDs start with, to tell its answers from other ones.
pub const REQUEST_PREFIX: &str = "gpui-terminal-";
/// The lines kept above the screen, as many as gasho-web's terminal keeps (`scrollback: 5000`): gasho-daemon draws
/// them again on a reattach.
const SCROLLBACK: usize = 5000;
/// What gasho-hub takes for one `terminal.input`.
const INPUT_MAX_BYTES: usize = 64 * 1024;
/// What ends a word a double-click selects (xterm's `wordSeparator`); an empty cell does too.
const WORD_SEPARATORS: &str = " ()[]{}',\"`";

/// Whether a gasho-hub of the plugin API `api` ("1.22", "2.0") relays terminals: they came with 1.22.
pub fn relays_terminals(api: &str) -> bool {
    let mut numbers = api.split('.').map(|number| number.parse::<u32>().ok());
    match (numbers.next().flatten(), numbers.next().flatten()) {
        (Some(1), Some(minor)) => minor >= 22,
        (Some(major), _) => major > 1,
        _ => false,
    }
}

/// A terminal's size as gasho-hub takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    cols: u16,
    rows: u16,
}

impl Size {
    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols: cols.clamp(2, 500),
            rows: rows.clamp(1, 200),
        }
    }

    fn dimensions(self) -> (NonZeroU16, NonZeroU16) {
        (NonZeroU16::new(self.rows).unwrap(), NonZeroU16::new(self.cols).unwrap())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    /// To be opened once it can be: before it is drawn, or after the connection to gasho-hub went away.
    Waiting,
    Opening {
        request_id: String,
        size: Size,
    },
    /// Open: gasho-hub's ID of it.
    Open(String),
    /// Not opened, for people.
    Failed(String),
    /// The shell ended or the terminal was closed on the way, for people.
    Exited(String),
}

pub struct Terminal {
    pub status: Status,
    size: Size,
    parser: vt100::Parser<Trims>,
    /// Keys typed while it was opening: sent once it is open.
    queued: String,
    selection: Option<Selection>,
}

impl Default for Terminal {
    fn default() -> Self {
        let size = Size::new(80, 24);
        Self {
            status: Status::Waiting,
            size,
            parser: parser(size),
            queued: String::new(),
            selection: None,
        }
    }
}

fn parser(size: Size) -> vt100::Parser<Trims> {
    let (rows, cols) = size.dimensions();
    vt100::Parser::new_with_callbacks(rows, cols, SCROLLBACK, Trims::default())
}

/// The lines gone from the top of what the terminal keeps: the lines are counted from the first it had, for a selection
/// to stay on its text as xterm's does (`onTrim`).
#[derive(Default)]
struct Trims(usize);

impl vt100::Callbacks for Trims {
    fn on_scroll(&mut self, _: vt100::capture::RowContents<'_>, _: bool) {
        self.0 += 1;
    }
}

/// A place between two cells: on a line, counted from the first the terminal had, before the cell `col`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    line: usize,
    col: u16,
}

/// What a selection takes as the pointer moves: xterm's selection by a click, a double-click and a triple-click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Cell,
    Word,
    Line,
}

/// Text being selected, as xterm's `SelectionModel`.
#[derive(Clone, Copy, Debug)]
struct Selection {
    /// What was clicked: the place, or the word or the line there.
    anchor: (Place, Place),
    /// Where the pointer took it to, after.
    focus: Option<Place>,
    unit: Unit,
}

impl Selection {
    /// From where to where it is selected: from what was clicked to where the pointer is, or the other way.
    fn range(&self) -> (Place, Place) {
        let (start, end) = self.anchor;
        match self.focus {
            Some(focus) if focus < start => (focus, end),
            Some(focus) => (start, focus.max(end)),
            None => (start, end),
        }
    }
}

/// What a cell holds: `None` for the right half of a wide character.
type Cells = Vec<Option<String>>;

impl Terminal {
    pub fn open(&mut self, request_id: String, plugin: String, machine: String, session_id: String) -> ClientToHub {
        self.status = Status::Opening {
            request_id: request_id.clone(),
            size: self.size,
        };
        ClientToHub::TerminalOpen {
            request_id,
            plugin,
            machine,
            session_id,
            cols: self.size.cols,
            rows: self.size.rows,
        }
    }

    pub fn pending(&self, request: &str) -> bool {
        matches!(&self.status, Status::Opening { request_id, .. } if request_id == request)
    }

    /// It did not open, or it stopped: the keys waiting for it go.
    pub fn fail(&mut self, error: String) {
        self.status = Status::Failed(error);
        self.queued.clear();
    }

    /// The connection to gasho-hub went away, which closes its terminals: opened again on the next one, if it was open
    /// or opening.
    pub fn disconnected(&mut self) {
        if matches!(self.status, Status::Opening { .. } | Status::Open(_)) {
            self.status = Status::Waiting;
        }
        self.queued.clear();
    }

    /// "開き直す" after it failed or exited.
    pub fn retry(&mut self) {
        if matches!(self.status, Status::Failed(_) | Status::Exited(_)) {
            self.status = Status::Waiting;
        }
    }

    /// Takes gasho-hub's message for it; what to send back (the size it changed to while opening, the keys typed then).
    pub fn receive(&mut self, message: HubToClient) -> Vec<ClientToHub> {
        match message {
            HubToClient::TerminalOpened {
                request_id,
                terminal,
                error,
                ..
            } if self.pending(&request_id) => match (terminal, error) {
                (Some(terminal), None) => {
                    let resized = matches!(self.status, Status::Opening { size, .. } if size != self.size);
                    self.status = Status::Open(terminal);
                    let queued = std::mem::take(&mut self.queued);
                    return resized
                        .then(|| self.resize_message())
                        .flatten()
                        .into_iter()
                        .chain(self.input(&queued))
                        .collect();
                }
                (_, error) => self.fail(error.unwrap_or_else(|| i18n::text("files-terminal-not-opened").into())),
            },
            HubToClient::TerminalOutput { terminal, data, reset } if self.id() == Some(&terminal) => {
                if reset {
                    self.parser = parser(self.size);
                    self.selection = None;
                }
                let alternate = self.screen().alternate_screen();
                let lines = self.lines();
                self.parser.process(data.as_bytes());
                // The other screen, or a reset (`RIS`), which drops the lines above the screen.
                if self.screen().alternate_screen() != alternate || self.lines() < lines {
                    self.selection = None;
                }
            }
            HubToClient::TerminalExit { terminal, code, error } if self.id() == Some(&terminal) => {
                self.status = Status::Exited(match (error, code) {
                    (Some(error), _) => i18n::text_with("files-terminal-exited-error", [("error", error.into())]),
                    (None, Some(code)) => i18n::text_with("files-terminal-exited-code", [("code", i18n::plain(code))]),
                    (None, None) => i18n::text("files-terminal-exited").into(),
                });
            }
            _ => {}
        }
        Vec::new()
    }

    pub fn size(&self) -> Size {
        self.size
    }

    /// The size it is drawn at; what to send when it changed while open.
    pub fn resize(&mut self, size: Size) -> Option<ClientToHub> {
        if size == self.size {
            return None;
        }
        if size.rows != self.size.rows {
            self.selection = None;
        }
        self.size = size;
        let (rows, cols) = size.dimensions();
        self.parser.set_size(rows, cols);
        self.resize_message()
    }

    fn resize_message(&self) -> Option<ClientToHub> {
        Some(ClientToHub::TerminalResize {
            terminal: self.id()?.into(),
            cols: self.size.cols,
            rows: self.size.rows,
        })
    }

    pub fn id(&self) -> Option<&str> {
        match &self.status {
            Status::Open(id) => Some(id),
            _ => None,
        }
    }

    pub fn screen(&self) -> &vt100::Screen {
        self.parser.screen()
    }

    /// Scrolls back (positive) or forward (negative) through the lines above the screen.
    pub fn scroll(&mut self, rows: isize) {
        let screen = self.parser.screen_mut();
        screen.set_scrollback(screen.scrollback().saturating_add_signed(rows));
    }

    /// Keys typed (a paste too): the inputs to send, cut where gasho-hub takes them. Kept while it opens, dropped while
    /// it is neither open nor opening.
    pub fn type_keys(&mut self, data: &str) -> Vec<ClientToHub> {
        if self.selected().is_some() {
            self.selection = None;
        }
        if matches!(self.status, Status::Opening { .. }) {
            self.queued.push_str(data);
        }
        self.input(data)
    }

    fn input(&self, mut data: &str) -> Vec<ClientToHub> {
        let Some(terminal) = self.id() else {
            return Vec::new();
        };
        let mut inputs = Vec::new();
        while !data.is_empty() {
            let mut end = data.len().min(INPUT_MAX_BYTES);
            while !data.is_char_boundary(end) {
                end -= 1;
            }
            let (chunk, rest) = data.split_at(end);
            data = rest;
            inputs.push(ClientToHub::TerminalInput {
                terminal: terminal.into(),
                data: chunk.into(),
            });
        }
        inputs
    }

    /// Starts a selection at `col` (the edge between cells nearer the pointer) of `row` of the screen as it is drawn:
    /// clicked once, at that place; twice, the word there; three times, its line.
    pub fn select(&mut self, row: u16, col: u16, clicks: usize) {
        let place = self.place(row, col);
        let (anchor, unit) = match clicks {
            1 => {
                let place = self.past_wide(place);
                ((place, place), Unit::Cell)
            }
            2 => (
                self.word_at(place, true, true, true).unwrap_or((place, place)),
                Unit::Word,
            ),
            3 => (self.line_at(place.line), Unit::Line),
            _ => return,
        };
        self.selection = Some(Selection {
            anchor,
            focus: None,
            unit,
        });
    }

    /// Takes the selection to `col` of `row`, as a click with ⇧ does.
    pub fn extend_selection(&mut self, row: u16, col: u16) {
        let place = self.place(row, col);
        if let Some(selection) = &mut self.selection {
            selection.focus = Some(place);
        }
    }

    /// Takes the selection to where the pointer is dragged: to `col` of `row`, or (`beyond`) to the start of the
    /// screen's first row or the end of its last one while the pointer is past them. It takes whole words or lines as
    /// it started.
    pub fn drag_selection(&mut self, row: u16, col: u16, beyond: Ordering) {
        let Some(selection) = self.selection else { return };
        let place = self.place(row, col);
        let mut focus = match selection.unit {
            Unit::Cell => place,
            Unit::Word => match self.word_at(place, true, true, true) {
                Some((start, _)) if place < selection.anchor.0 => start,
                Some((_, end)) => end,
                None => place,
            },
            Unit::Line if place.line < selection.anchor.0.line => Place { col: 0, ..place },
            Unit::Line => Place {
                col: self.size.cols,
                ..place
            },
        };
        match beyond {
            Ordering::Less => focus.col = 0,
            Ordering::Greater => focus.col = self.size.cols,
            Ordering::Equal => {}
        }
        let focus = self.past_wide(focus);
        if let Some(selection) = &mut self.selection {
            selection.focus = Some(focus);
        }
    }

    /// While the pointer is dragged past the screen: scrolls `rows` toward the newest line (back, when negative), and
    /// takes the selection to the start of the screen's first line, or the end of the line under its last one.
    pub fn drag_scroll(&mut self, rows: isize) {
        if self.selection.is_none() || rows == 0 {
            return;
        }
        self.scroll(-rows);
        let first = self.first_line();
        let focus = if rows > 0 {
            Place {
                line: (first + usize::from(self.size.rows)).min(self.lines() - 1),
                col: self.size.cols,
            }
        } else {
            Place { line: first, col: 0 }
        };
        if let Some(selection) = &mut self.selection {
            selection.focus = Some(focus);
        }
    }

    /// Whether any text is selected.
    pub fn has_selection(&self) -> bool {
        self.selected().is_some()
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    /// The cells selected in `row` of the screen as it is drawn.
    pub fn selected_cols(&self, row: u16) -> Option<Range<u16>> {
        let (start, end) = self.selected()?;
        let line = self.first_line() + usize::from(row);
        if line < start.line || line > end.line {
            return None;
        }
        let from = if line == start.line { start.col } else { 0 };
        let to = if line == end.line { end.col } else { self.size.cols };
        (from < to).then_some(from..to)
    }

    /// The text selected, as xterm copies it: each line without the cells nothing was written in at its end, a line
    /// the screen wrapped joined to the next, a no-break space as a space, the lines apart as the system parts them.
    pub fn selected_text(&mut self) -> Option<String> {
        let (start, end) = self.selected()?;
        let offset = self.screen().scrollback();
        let mut text = String::new();
        let mut line = start.line;
        loop {
            let (row, first) = self.show(line);
            let screen = self.screen();
            let last = end.line.min(first + usize::from(self.size.rows) - 1);
            let bottom = (last - first) as u16;
            let from = if line == start.line { start.col } else { 0 };
            let to = if last == end.line { end.col } else { self.size.cols };
            text.push_str(&screen.contents_between(row, from, bottom, to));
            if last == end.line {
                break;
            }
            if !screen.row_wrapped(bottom) {
                text.push('\n');
            }
            line = last + 1;
        }
        self.parser.screen_mut().set_scrollback(offset);
        let text = text.replace('\u{a0}', " ");
        Some(if cfg!(windows) {
            text.replace('\n', "\r\n")
        } else {
            text
        })
    }

    /// From where to where it is selected, while anything is: in the lines it keeps.
    fn selected(&self) -> Option<(Place, Place)> {
        let (mut start, mut end) = self.selection?.range();
        let trims = self.parser.callbacks().0;
        let last = self.lines() - 1;
        if end.line < trims || start.line > last {
            return None;
        }
        start.line = start.line.max(trims);
        start.col = start.col.min(self.size.cols);
        end = end.min(Place {
            line: last,
            col: self.size.cols,
        });
        end.col = end.col.min(self.size.cols);
        (start < end).then_some((start, end))
    }

    /// The lines it has had: those gone from the top, those above the screen, and the screen's.
    fn lines(&self) -> usize {
        self.parser.callbacks().0 + self.screen().scrollback_len() + usize::from(self.size.rows)
    }

    /// The line in the screen's first row as it is drawn.
    fn first_line(&self) -> usize {
        let screen = self.screen();
        self.parser.callbacks().0 + screen.scrollback_len() - screen.scrollback()
    }

    fn place(&self, row: u16, col: u16) -> Place {
        Place {
            line: self.first_line() + usize::from(row.min(self.size.rows - 1)),
            col: col.min(self.size.cols),
        }
    }

    /// `place`, or past the wide character it would cut in two.
    fn past_wide(&mut self, place: Place) -> Place {
        let cut = place.col < self.size.cols
            && self
                .line(place.line)
                .is_some_and(|(cells, _)| cells.get(usize::from(place.col)).is_some_and(Option::is_none));
        Place {
            col: place.col + u16::from(cut),
            ..place
        }
    }

    /// Scrolls `line` into view, to the top if it goes there: its row, and the line at the top. The line has to be one
    /// the terminal keeps.
    fn show(&mut self, line: usize) -> (u16, usize) {
        let trims = self.parser.callbacks().0;
        let screen = self.parser.screen_mut();
        let kept = screen.scrollback_len();
        screen.set_scrollback((trims + kept).saturating_sub(line));
        let first = trims + kept - screen.scrollback();
        ((line - first) as u16, first)
    }

    /// What `line`'s cells hold, and whether it goes on in the next line; none for a line it does not keep.
    fn line(&mut self, line: usize) -> Option<(Cells, bool)> {
        if line < self.parser.callbacks().0 || line >= self.lines() {
            return None;
        }
        let offset = self.screen().scrollback();
        let (row, _) = self.show(line);
        let screen = self.screen();
        let cells = (0..self.size.cols)
            .map(|col| match screen.cell(row, col) {
                Some(cell) if cell.is_wide_continuation() => None,
                Some(cell) => Some(cell.contents().to_owned()),
                None => Some(String::new()),
            })
            .collect();
        let wraps = screen.row_wrapped(row);
        self.parser.screen_mut().set_scrollback(offset);
        Some((cells, wraps))
    }

    /// The word at `place`, as xterm's `_getWordAt` takes it: the characters between separators around the one there,
    /// or the spaces around a space (`spaces`, else none); followed into the line it wraps from (`above`) and to
    /// (`below`).
    fn word_at(&mut self, place: Place, spaces: bool, above: bool, below: bool) -> Option<(Place, Place)> {
        let cols = usize::from(self.size.cols);
        let col = usize::from(place.col);
        if col >= cols {
            return None;
        }
        let (cells, wraps) = self.line(place.line)?;
        let blank = |cell: &Option<String>| cell.as_deref().is_some_and(|text| text.is_empty() || text == " ");
        let separates = |cell: &Option<String>| cell.as_deref().is_some_and(|text| WORD_SEPARATORS.contains(text));
        let (mut start, mut end) = (col, col);
        if blank(&cells[col]) {
            while start > 0 && blank(&cells[start - 1]) {
                start -= 1;
            }
            while end + 1 < cols && blank(&cells[end + 1]) {
                end += 1;
            }
        } else {
            if cells[start].is_none() {
                start -= 1;
            }
            while start > 0 && !separates(&cells[start - 1]) {
                start -= 1;
            }
            while end + 1 < cols && !separates(&cells[end + 1]) {
                end += 1;
            }
        }
        let text: String = cells[start..=end].iter().flatten().map(String::as_str).collect();
        if !spaces && text.trim().is_empty() {
            return None;
        }
        let space = |cell: Option<&Option<String>>| cell.is_some_and(|cell| cell.as_deref() == Some(" "));
        let mut from = Place {
            line: place.line,
            col: start as u16,
        };
        let mut to = Place {
            line: place.line,
            col: (end + 1) as u16,
        };
        if above
            && start == 0
            && !space(cells.first())
            && let Some((previous, true)) = place.line.checked_sub(1).and_then(|line| self.line(line))
            && !space(previous.last())
            && let Some((word, _)) = self.word_at(
                Place {
                    line: place.line - 1,
                    col: self.size.cols - 1,
                },
                false,
                true,
                false,
            )
        {
            from = word;
        }
        if below
            && end + 1 == cols
            && wraps
            && !space(cells.last())
            && let Some((next, _)) = self.line(place.line + 1)
            && !space(next.first())
            && let Some((_, word)) = self.word_at(
                Place {
                    line: place.line + 1,
                    col: 0,
                },
                false,
                false,
                true,
            )
        {
            to = word;
        }
        Some((from, to))
    }

    /// The whole of `line`, with the lines it wraps from and to.
    fn line_at(&mut self, line: usize) -> (Place, Place) {
        let mut first = line;
        while first > 0 && self.line(first - 1).is_some_and(|(_, wraps)| wraps) {
            first -= 1;
        }
        let mut last = line;
        while self.line(last).is_some_and(|(_, wraps)| wraps) && self.line(last + 1).is_some() {
            last += 1;
        }
        (
            Place { line: first, col: 0 },
            Place {
                line: last,
                col: self.size.cols,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(request_id: &str, terminal: Option<&str>, error: Option<&str>) -> HubToClient {
        HubToClient::TerminalOpened {
            request_id: request_id.into(),
            machine: "m1".into(),
            terminal: terminal.map(Into::into),
            error: error.map(Into::into),
        }
    }

    fn open(terminal: &mut Terminal) {
        terminal.open("r1".into(), "p".into(), "m1".into(), "s1".into());
    }

    /// A terminal `cols` wide and `rows` high, open as t1, that the shell wrote `data` in.
    fn wrote(cols: u16, rows: u16, data: &str) -> Terminal {
        let mut terminal = Terminal::default();
        terminal.resize(Size::new(cols, rows));
        terminal.status = Status::Open("t1".into());
        write(&mut terminal, data);
        terminal
    }

    fn write(terminal: &mut Terminal, data: &str) {
        terminal.receive(HubToClient::TerminalOutput {
            terminal: "t1".into(),
            data: data.into(),
            reset: false,
        });
    }

    /// `lines` as they are copied: apart as the system parts lines.
    fn lines(lines: &[&str]) -> String {
        lines.join(if cfg!(windows) { "\r\n" } else { "\n" })
    }

    fn selected(terminal: &mut Terminal) -> Option<String> {
        terminal.selected_text()
    }

    // xterm's selection by a drag: from the edge between cells it started at to the one it is at, the other way too;
    // copied without the cells nothing was written in at a line's end, a line the screen wrapped joined to the next.
    #[test]
    fn a_drag_selects_from_where_it_started_to_where_it_is() {
        let mut terminal = wrote(10, 4, "ab  cd\r\nlonger than ten\r\n$ ");
        terminal.select(0, 1, 1);
        assert_eq!(selected(&mut terminal), None, "a click selects nothing");
        terminal.drag_selection(2, 3, Ordering::Equal);
        assert_eq!(selected(&mut terminal), Some(lines(&["b  cd", "longer than t"])));
        let cols: Vec<_> = (0..4).map(|row| terminal.selected_cols(row)).collect();
        assert_eq!(cols, [Some(1..10), Some(0..10), Some(0..3), None]);
        terminal.drag_selection(0, 0, Ordering::Equal);
        assert_eq!(selected(&mut terminal), Some("a".into()));
        // Past the screen's bottom, to the end of its last row.
        terminal.drag_selection(1, 4, Ordering::Greater);
        assert_eq!(selected(&mut terminal), Some(lines(&["b  cd", "longer tha"])));
        // With ⇧, a click takes it on from where it started.
        terminal.extend_selection(3, 1);
        assert_eq!(selected(&mut terminal), Some(lines(&["b  cd", "longer than ten", "$"])));
    }

    // A wide character is selected whole: a click on its right half is at its end.
    #[test]
    fn a_wide_character_is_selected_whole() {
        let mut terminal = wrote(10, 2, "a日本b");
        terminal.select(0, 2, 1);
        terminal.drag_selection(0, 4, Ordering::Equal);
        assert_eq!(selected(&mut terminal), Some("本".into()));
        terminal.select(0, 2, 2);
        assert_eq!(selected(&mut terminal), Some("a日本b".into()));
    }

    // xterm's double-click: the characters between its separators (` ()[]{}',"` and the backquote) around the one
    // clicked; the spaces around a space; on into the lines the screen wrapped it from and to. A drag from it takes
    // whole words.
    #[test]
    fn a_double_click_selects_the_word_there() {
        let mut terminal = wrote(20, 2, "echo (hello) world");
        terminal.select(0, 7, 2);
        assert_eq!(selected(&mut terminal), Some("hello".into()));
        terminal.drag_selection(0, 15, Ordering::Equal);
        assert_eq!(selected(&mut terminal), Some("hello) world".into()));
        terminal.drag_selection(0, 1, Ordering::Equal);
        assert_eq!(selected(&mut terminal), Some("echo (hello".into()));

        let mut terminal = wrote(20, 2, "a   b");
        terminal.select(0, 2, 2);
        assert_eq!(selected(&mut terminal), Some("   ".into()));

        let mut terminal = wrote(8, 3, "ls averylongname x");
        terminal.select(1, 2, 2);
        assert_eq!(selected(&mut terminal), Some("averylongname".into()));
    }

    // xterm's triple-click: the line, with the lines the screen wrapped it from and to.
    #[test]
    fn a_triple_click_selects_the_line_there() {
        let mut terminal = wrote(8, 4, "ls averylongname x\r\n$ ");
        terminal.select(1, 2, 3);
        assert_eq!(selected(&mut terminal), Some("ls averylongname x".into()));
        // A space written is copied; the cells after it, which nothing was written in, are not.
        terminal.drag_selection(3, 0, Ordering::Equal);
        assert_eq!(selected(&mut terminal), Some(lines(&["ls averylongname x", "$ "])));
    }

    // xterm's selection stays on its text as the screen scrolls and as the view scrolls back, and is copied whole when
    // it is out of view; it goes once its lines are gone from the top.
    #[test]
    fn a_selection_stays_on_its_text() {
        let mut terminal = wrote(10, 2, "one\r\ntwo");
        terminal.select(1, 0, 3);
        write(&mut terminal, "\r\nthree");
        assert_eq!(terminal.selected_cols(0), Some(0..10));
        assert_eq!(selected(&mut terminal), Some("two".into()));

        terminal.scroll(1);
        terminal.select(0, 0, 3);
        write(&mut terminal, "\r\nfour");
        assert_eq!(terminal.selected_cols(0), Some(0..10), "the view scrolled back stays");
        terminal.scroll(-2);
        assert_eq!(terminal.selected_cols(0), None);
        assert_eq!(selected(&mut terminal), Some("one".into()));
        assert_eq!(terminal.screen().scrollback(), 0, "the view stays where it is");

        write(&mut terminal, &"\r\n".repeat(SCROLLBACK + 2));
        assert_eq!(selected(&mut terminal), None);
    }

    // xterm's drag past the screen scrolls it, and takes the selection to the start of the first row, or the end of the
    // line under the last.
    #[test]
    fn a_drag_past_the_screen_scrolls_it() {
        let mut terminal = wrote(10, 2, "1\r\n2\r\n3\r\n4");
        terminal.scroll(2);
        terminal.select(0, 0, 1);
        terminal.drag_scroll(1);
        assert_eq!(terminal.screen().scrollback(), 1);
        assert_eq!(selected(&mut terminal), Some(lines(&["1", "2", "3", "4"])));
        terminal.drag_scroll(-1);
        assert_eq!(selected(&mut terminal), None);
    }

    // xterm clears the selection on keys typed, on a change of the rows, and on the other screen; not on one of the
    // width.
    #[test]
    fn typing_or_another_screen_clears_the_selection() {
        let select = |terminal: &mut Terminal| {
            terminal.select(0, 0, 1);
            terminal.drag_selection(0, 2, Ordering::Equal);
        };
        let mut terminal = wrote(10, 3, "abc");
        select(&mut terminal);
        terminal.resize(Size::new(12, 3));
        assert_eq!(selected(&mut terminal), Some("ab".into()));
        terminal.resize(Size::new(12, 4));
        assert_eq!(selected(&mut terminal), None);

        select(&mut terminal);
        terminal.type_keys("x");
        assert_eq!(selected(&mut terminal), None);

        select(&mut terminal);
        write(&mut terminal, "\x1b[?1049h");
        assert_eq!(selected(&mut terminal), None);

        let mut terminal = wrote(10, 2, "1\r\n2\r\n3");
        terminal.select(1, 0, 3);
        write(&mut terminal, "\x1bc");
        assert_eq!(selected(&mut terminal), None, "a reset clears it");
    }

    // 4rtofl/Gasho.GPUI#1290's 完了の条件 1.
    #[test]
    fn a_selection_is_told_of_and_cleared() {
        let mut terminal = wrote(20, 2, "hello world");
        assert!(!terminal.has_selection());
        terminal.select(0, 0, 1);
        assert!(!terminal.has_selection(), "a click selects nothing");
        terminal.select(0, 0, 2);
        assert!(terminal.has_selection());
        assert_eq!(selected(&mut terminal), Some("hello".into()));
        assert!(terminal.has_selection(), "it stays as it is copied");
        terminal.clear_selection();
        assert!(!terminal.has_selection());
        assert_eq!(selected(&mut terminal), None);
    }

    #[test]
    fn keys_typed_while_opening_follow_the_size_once_it_opens() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        assert!(terminal.type_keys("ls\r").is_empty());
        assert!(terminal.resize(Size::new(100, 30)).is_none());
        assert_eq!(
            terminal.receive(opened("r1", Some("t1"), None)),
            vec![
                ClientToHub::TerminalResize {
                    terminal: "t1".into(),
                    cols: 100,
                    rows: 30
                },
                ClientToHub::TerminalInput {
                    terminal: "t1".into(),
                    data: "ls\r".into()
                },
            ]
        );
        assert_eq!(terminal.type_keys("x").len(), 1);
    }

    #[test]
    fn a_refused_open_shows_why_and_drops_the_keys() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        terminal.type_keys("ls\r");
        assert!(terminal.receive(opened("r1", None, Some("上限です"))).is_empty());
        assert_eq!(terminal.status, Status::Failed("上限です".into()));
        terminal.retry();
        open(&mut terminal);
        assert_eq!(terminal.receive(opened("r1", Some("t1"), None)), vec![]);
    }

    #[test]
    fn a_long_paste_is_cut_between_characters() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        terminal.receive(opened("r1", Some("t1"), None));
        let paste = "あ".repeat(INPUT_MAX_BYTES / 3 + 1);
        let inputs = terminal.type_keys(&paste);
        let chunks: Vec<_> = inputs
            .iter()
            .map(|m| match m {
                ClientToHub::TerminalInput { data, .. } => data.as_str(),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].len() <= INPUT_MAX_BYTES);
        assert_eq!(chunks.concat(), paste);
    }

    /// 4rtofl/Gasho.GPUI#841: a gasho-hub of plugin API 2 relays terminals too.
    #[test]
    fn a_gasho_hub_relays_terminals_from_plugin_api_1_22_on() {
        assert_eq!(
            ["1.21", "1.22", "1.30", "2", "2.0", "", "x.30"].map(relays_terminals),
            [false, true, true, true, true, false, false]
        );
    }

    #[test]
    fn a_disconnect_opens_it_again_but_not_after_it_exited() {
        let mut terminal = Terminal::default();
        open(&mut terminal);
        terminal.receive(opened("r1", Some("t1"), None));
        terminal.disconnected();
        assert_eq!(terminal.status, Status::Waiting);
        open(&mut terminal);
        terminal.receive(opened("r1", Some("t2"), None));
        terminal.receive(HubToClient::TerminalExit {
            terminal: "t2".into(),
            code: Some(0),
            error: None,
        });
        terminal.disconnected();
        assert_eq!(
            terminal.status,
            Status::Exited("シェルが終了しました（終了コード 0）。".into())
        );
    }
}
