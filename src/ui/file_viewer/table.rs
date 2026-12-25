// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A table of texts, as the process that reads a file (`reader.rs`) answers one and the window draws it (`grid.rs`): a
//! sheet of an Excel file, the rows of a CSV, and whatever other file is read into rows and columns.
//!
//! A row is one string of its cells, not a string a cell: a sheet has millions of them, which the window takes in and
//! lets go of at once.

use std::collections::BTreeMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};

/// What each cell of a row starts with, by what it has: characters no cell has, which JSON does not escape.
const TEXT: char = '\u{7f}';
const NUMBER: char = '\u{80}';
/// What is said in place of a value.
const SAID: char = '\u{81}';
const MARKS: [char; 3] = [TEXT, NUMBER, SAID];

/// How many rows are read at a time of a table that is read as its rows come into view (`grid/parts.rs`).
pub(super) const PART: usize = 1000;

/// The most of a table's rows, in bytes of JSON: with what is said beside them, the answer is within the 64 MiB
/// `reader.rs` takes.
const MAX_ROWS: usize = 56 * 1024 * 1024;
/// How many columns there is room beside the rows to tell the widths of: as many as a sheet of Excel has at most.
const COLUMNS: usize = 16_384;
/// The most merged cells of a table.
const MAX_MERGED: usize = 100_000;
/// The widest a column is told to be for its texts.
pub(super) const MAX_WIDTH: usize = 4000;
/// The room for a text in the narrowest column, and what a column has beside that room: 8px on each side, and the line
/// after it.
const NARROWEST: usize = 312;
const AROUND: usize = 136;
/// The widest text its column makes room for where it is the first of its row, with no text beside it. A longer one, as
/// a title or a note is, goes on over the empty columns after its own, as Excel draws it.
const MAX_FIRST: usize = 1200;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Table {
    /// Its first row is the heading of the others, which are put in order by it (`sort.rs`): such a table has no
    /// merged cells.
    #[serde(default)]
    headed: bool,
    /// Each with its cells up to the last that has a text.
    rows: Vec<String>,
    /// How wide the texts of each column are: in hundredths of the size of their letters.
    widths: Vec<usize>,
    merged: Vec<Merged>,
    /// It has more rows, which were too much to answer.
    cut: bool,
    /// So was the rest of the last row it has.
    #[serde(default)]
    cut_in_row: bool,
}

/// Cells drawn as one, the first of them: rows and columns from 0, the last ones in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Merged {
    pub(super) top: usize,
    pub(super) left: usize,
    pub(super) bottom: usize,
    pub(super) right: usize,
}

impl Merged {
    pub(super) fn has(&self, row: usize, column: usize) -> bool {
        (self.top..=self.bottom).contains(&row) && (self.left..=self.right).contains(&column)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Cell<'a> {
    pub(super) text: &'a str,
    /// Drawn at the right of its cell, as Excel draws a number.
    pub(super) number: bool,
    /// It is no value of the file, but says what is there: nothing, or bytes that are no text.
    pub(super) said: bool,
}

impl Cell<'_> {
    fn mark(&self) -> char {
        match self {
            Cell { said: true, .. } => SAID,
            Cell { number: true, .. } => NUMBER,
            _ => TEXT,
        }
    }
}

/// Where the text of a cell is in its row, and what it is, as a [`Cell`] says.
#[derive(Debug, Clone, Default)]
pub(super) struct Span {
    text: Range<usize>,
    pub(super) number: bool,
    said: bool,
}

impl Span {
    pub(super) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
}

impl Table {
    pub(super) fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub(super) fn is_headed(&self) -> bool {
        self.headed
    }

    /// The first of its rows, after the heading.
    pub(super) fn first_row(&self) -> usize {
        usize::from(self.headed)
    }

    pub(super) fn is_cut(&self) -> bool {
        self.cut
    }

    pub(super) fn is_cut_in_row(&self) -> bool {
        self.cut_in_row
    }

    pub(super) fn widths(&self) -> &[usize] {
        &self.widths
    }

    pub(super) fn merged(&self) -> &[Merged] {
        &self.merged
    }

    /// The cells merged with the one at `row` and `column`, or that one alone.
    pub(super) fn merged_with(&self, row: usize, column: usize) -> Merged {
        let merged = self.merged.iter().find(|merged| merged.has(row, column));
        merged.copied().unwrap_or(Merged {
            top: row,
            left: column,
            bottom: row,
            right: column,
        })
    }

    /// About how much memory it takes, in bytes.
    pub(super) fn size(&self) -> usize {
        self.rows.iter().map(|row| row.len() + size_of::<String>()).sum()
    }

    fn row(&self, row: usize) -> &str {
        self.rows.get(row).map_or("", String::as_str)
    }

    /// Where the cells of the row `row` are, from its first up to the last that has a text: finding one goes through all
    /// the texts before it, which may be long.
    pub(super) fn spans(&self, row: usize) -> Vec<Span> {
        spans(self.row(row)).collect()
    }

    /// The cell at `span` of the row `row`.
    pub(super) fn at(&self, row: usize, span: &Span) -> Cell<'_> {
        Cell {
            text: self.row(row).get(span.text.clone()).unwrap_or_default(),
            number: span.number,
            said: span.said,
        }
    }

    /// Where the cell at `row` and `column` is.
    pub(super) fn span(&self, row: usize, column: usize) -> Span {
        spans(self.row(row)).nth(column).unwrap_or_default()
    }

    pub(super) fn cell(&self, row: usize, column: usize) -> Cell<'_> {
        cells(self.row(row)).nth(column).unwrap_or_default()
    }

    /// Has `columns` columns at least: the last ones may have no names.
    pub(super) fn with_columns(mut self, columns: usize) -> Self {
        self.widths.resize(self.widths.len().max(columns), 0);
        self
    }

    /// Has `rows` rows at least: the last ones may have no text.
    pub(super) fn with_rows(mut self, rows: usize) -> Self {
        self.rows.resize(self.rows.len().max(rows), String::new());
        self
    }

    /// Puts the rows of `part`, which has neither a heading nor merged cells, after its own: which of its rows they are.
    pub(super) fn append(&mut self, part: Table) -> Range<usize> {
        if self.is_empty() {
            // A heading without a name has no row yet.
            self.rows.resize(self.first_row(), String::new());
        }
        let first = self.rows.len();
        self.rows.extend(part.rows);
        if self.widths.len() < part.widths.len() {
            self.widths.resize(part.widths.len(), 0);
        }
        for (width, other) in self.widths.iter_mut().zip(part.widths) {
            *width = (*width).max(other);
        }
        first..self.rows.len()
    }

    /// Lets go of the rows after its heading. Its columns stay as wide as they are.
    pub(super) fn keep_heading(&mut self) {
        self.rows.truncate(self.first_row());
    }
}

fn spans(row: &str) -> impl Iterator<Item = Span> {
    let marks = row.match_indices(MARKS);
    let ends = row.match_indices(MARKS).skip(1).map(|(at, _)| at);
    marks.zip(ends.chain([row.len()])).map(|((at, mark), end)| Span {
        text: at + mark.len()..end,
        number: mark.starts_with(NUMBER),
        said: mark.starts_with(SAID),
    })
}

fn cells(row: &str) -> impl Iterator<Item = Cell<'_>> {
    spans(row).map(move |span| Cell {
        text: &row[span.text],
        number: span.number,
        said: span.said,
    })
}

fn push(row: &mut String, text: &str, mark: char) {
    row.push(mark);
    row.extend(text.chars().filter(|c| !MARKS.contains(c)));
}

/// Makes a [`Table`] of its cells, given a row after another.
pub(super) struct TableBuilder {
    table: Table,
    /// Its columns have names, in its heading or in that of the table it is a part of: each text is under its own.
    named: bool,
    /// How many cells the last row has.
    columns: usize,
    /// How many columns there is room for the widths of.
    widest: usize,
    /// The bytes of the rows, as JSON, and the most there may be.
    size: usize,
    max_size: usize,
}

impl Default for TableBuilder {
    fn default() -> Self {
        Self::new([])
    }
}

impl TableBuilder {
    /// Of a table whose first row is its heading.
    pub(super) fn headed() -> Self {
        let mut made = Self::under_heading();
        made.table.headed = true;
        made
    }

    /// Of some of the rows of a table, without its heading ([`Table::append`]).
    pub(super) fn under_heading() -> Self {
        Self {
            named: true,
            ..Self::default()
        }
    }

    pub(super) fn new(merged: impl IntoIterator<Item = Merged>) -> Self {
        Self {
            table: Table {
                merged: merged.into_iter().take(MAX_MERGED).collect(),
                ..Table::default()
            },
            named: false,
            columns: 0,
            widest: COLUMNS,
            size: 0,
            max_size: MAX_ROWS,
        }
    }

    /// Puts `text` in a cell. False once the table is as large as one may be: no more is taken.
    pub(super) fn put(&mut self, row: usize, column: usize, text: &str, number: bool) -> bool {
        self.put_marked(row, column, text, if number { NUMBER } else { TEXT })
    }

    /// [`Self::put`] of what is said in place of a cell's value.
    pub(super) fn say(&mut self, row: usize, column: usize, said: &str) -> bool {
        self.put_marked(row, column, said, SAID)
    }

    fn put_marked(&mut self, row: usize, column: usize, text: &str, mark: char) -> bool {
        if self.table.cut {
            return false;
        }
        // Nothing is left of one of the marks alone ([`push`]).
        if text.chars().all(|c| MARKS.contains(&c)) {
            return true;
        }
        let first_row = self.table.first_row();
        let rows = &mut self.table.rows;
        let new_rows = (row + 1).saturating_sub(rows.len());
        let first = if new_rows > 0 { 0 } else { self.columns };
        // `"…",` around a row, and a mark before each cell, that of a text shorter than the others.
        let cells = (column + 1).saturating_sub(first) + mark.len_utf8() - 1 + json_len(text);
        // `4000,` of a column.
        let more = new_rows * 3 + cells + (column + 1).saturating_sub(self.widest) * 5;
        if self.size + more > self.max_size {
            self.table.cut = true;
            // The row that does not fit goes, unless it is the only one with a cell under the heading.
            if new_rows == 0 {
                if rows[..rows.len() - 1].iter().skip(first_row).any(|row| !row.is_empty()) {
                    self.drop_last_row();
                } else {
                    self.table.cut_in_row = true;
                }
            }
            return false;
        }
        self.size += more;
        self.widest = self.widest.max(column + 1);
        if new_rows > 0 {
            rows.resize(row + 1, String::new());
            self.columns = 0;
        }
        if row + 1 == rows.len() && column >= self.columns {
            let last = &mut rows[row];
            last.extend(std::iter::repeat_n(TEXT, column - self.columns));
            push(last, text, mark);
            self.columns = column + 1;
        } else {
            // Files seldom have their cells out of order.
            rows[row] = with_texts(&rows[row], [(column, text, mark)]);
        }
        true
    }

    fn drop_last_row(&mut self) {
        if let Some(row) = self.table.rows.pop() {
            self.size = self.size.saturating_sub(3 + json_len(&row));
        }
    }

    /// Whether the table was cut before the row `row`.
    pub(super) fn ends_before(&self, row: usize) -> bool {
        self.table.cut && row >= self.table.rows.len()
    }

    /// Puts `texts`, by their columns, in the cells of a row, in place of what they had, all at once, after every
    /// [`TableBuilder::put`]. Where the table is too large with them, its last rows go for those before to have theirs.
    pub(super) fn fill(&mut self, row: usize, texts: &BTreeMap<usize, String>) {
        if texts.is_empty() || self.ends_before(row) {
            return;
        }
        let made = {
            let texts = texts.iter().map(|(column, text)| (*column, text.as_str(), TEXT));
            with_texts(self.table.row(row), texts)
        };
        let new_rows = (row + 1).saturating_sub(self.table.rows.len());
        self.size += new_rows * 3 + json_len(&made).saturating_sub(json_len(self.table.row(row)));
        if new_rows > 0 {
            self.table.rows.resize(row + 1, String::new());
        }
        self.table.rows[row] = made;
        while self.size > self.max_size && !self.table.rows.is_empty() {
            self.table.cut = true;
            self.drop_last_row();
        }
    }

    pub(super) fn done(self) -> Table {
        let mut table = self.table;
        table.widths = widths(&table.rows, &table.merged, self.named);
        // The rows with a cell may all have been too large.
        if table.widths.is_empty() {
            table.rows.clear();
        }
        // A merged cell reaches no further than the columns there are, nor does one with none of them.
        let (rows, columns) = (table.rows.len(), table.widths.len());
        table.merged.retain(|m| m.top < rows && m.left < columns);
        for merged in &mut table.merged {
            merged.bottom = merged.bottom.min(rows - 1);
            merged.right = merged.right.min(columns - 1);
        }
        table
    }
}

/// How wide the texts of each column of `rows` are, and of as many empty columns after them as the texts drawn over more
/// columns than their own take: none where the columns have names (`named`), as each text is under its own.
fn widths(rows: &[String], merged: &[Merged], named: bool) -> Vec<usize> {
    let mut merged = merged.to_vec();
    merged.sort_by_key(|merged| merged.top);
    let mut merged = merged.into_iter().peekable();
    // Those that have begun, by their first columns.
    let mut begun = BTreeMap::new();
    let mut widths: Vec<usize> = Vec::new();
    // The widest text of those that go on over the columns after their own, up to the next that has a text.
    let mut over: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut over_merged = Vec::new();
    for (row, texts) in rows.iter().enumerate() {
        while let Some(merged) = merged.next_if(|merged| merged.top <= row) {
            begun.insert(merged.left, merged);
        }
        let mut texts = cells(texts)
            .enumerate()
            .filter(|(_, cell)| !cell.text.is_empty())
            .peekable();
        let mut first = true;
        while let Some((column, cell)) = texts.next() {
            if widths.len() <= column {
                widths.resize(column + 1, 0);
            }
            let width = text_width(cell.text);
            let next = texts.peek().map_or(usize::MAX, |(next, _)| *next);
            match merged_at(&mut begun, row, column) {
                // Only the first of the cells merged is drawn.
                Some(merged) if (merged.top, merged.left) != (row, column) => {}
                Some(merged) if merged.right > column => {
                    over_merged.push((column, merged.right, width, cell.number));
                }
                None if !named && first && next > column + 1 && !cell.number && width > MAX_FIRST => {
                    let widest = over.entry((column, next)).or_default();
                    *widest = (*widest).max(width);
                }
                _ => widths[column] = widths[column].max(width),
            }
            first = false;
        }
    }
    let texts = widths.len();
    // From the last column: how wide one is counts for the texts of those before it.
    for ((column, next), width) in over.into_iter().rev() {
        if next == usize::MAX && column + 1 < texts {
            make_room(&mut widths, column, usize::MAX, width);
        } else if room(&widths, column, next, width) < width + AROUND {
            widths[column] = widths[column].max(width);
        }
    }
    for (left, right, width, number) in over_merged {
        let room = make_room(&mut widths, left, right + 1, width);
        // Cut short, a number reads as another.
        if number && room < width + AROUND {
            let last = right.min(widths.len() - 1);
            widths[last] = widths[last].max(NARROWEST) + width + AROUND - room;
        }
    }
    widths
}

/// The cells merged with the one at `row` and `column`, of those `begun`, which loses the ones that end before the row.
fn merged_at(begun: &mut BTreeMap<usize, Merged>, row: usize, column: usize) -> Option<Merged> {
    while let Some((&left, merged)) = begun.range(..=column).next_back() {
        if merged.bottom >= row {
            return Some(*merged).filter(|merged| merged.has(row, column));
        }
        begun.remove(&left);
    }
    None
}

/// How wide the columns from `left` up to `end` are together, or as many of them as have room for a text `width` wide.
fn room(widths: &[usize], left: usize, end: usize, width: usize) -> usize {
    let mut room = 0;
    for column in &widths[left..end.min(widths.len())] {
        if room >= width + AROUND {
            break;
        }
        room += column_width(*column);
    }
    room
}

/// As [`room`], with as many empty columns more after the last as the text needs, up to `end`.
fn make_room(widths: &mut Vec<usize>, left: usize, end: usize, width: usize) -> usize {
    let mut room = room(widths, left, end, width);
    while room < width + AROUND && widths.len() < end {
        widths.push(0);
        room += column_width(0);
    }
    room
}

/// How wide a column is whose texts are `width` wide.
pub(super) fn column_width(width: usize) -> usize {
    around(width.max(NARROWEST))
}

/// How wide a text `width` wide is with what a column has beside it.
pub(super) fn around(width: usize) -> usize {
    width + AROUND
}

/// `row` with `texts`, each after its column and in their order, in place of what these cells had.
fn with_texts<'a>(row: &str, texts: impl IntoIterator<Item = (usize, &'a str, char)>) -> String {
    let mut made = String::with_capacity(row.len());
    let mut old = cells(row);
    let mut at = 0;
    for (column, text, mark) in texts {
        for _ in at..column {
            let cell = old.next().unwrap_or_default();
            push(&mut made, cell.text, cell.mark());
        }
        old.next();
        push(&mut made, text, mark);
        at = column + 1;
    }
    for cell in old {
        push(&mut made, cell.text, cell.mark());
    }
    made
}

/// How long `text` is in JSON.
fn json_len(text: &str) -> usize {
    text.bytes()
        .map(|b| match b {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' => 2,
            0..0x20 => 6,
            _ => 1,
        })
        .sum()
}

/// How wide `text` is on one line, in hundredths of the size of its letters, up to [`MAX_WIDTH`]: no less than it is
/// drawn, as a number cut short reads as another.
pub(super) fn text_width(text: &str) -> usize {
    width_up_to(text, MAX_WIDTH)
}

pub(super) fn width_up_to(text: &str, max: usize) -> usize {
    let mut width = 0;
    for c in text.chars() {
        width += char_width(c);
        if width >= max {
            return max;
        }
    }
    width
}

/// How wide Gen Interface JP draws each character from the space to `~`, its digits as wide as each other (`tnum`).
#[rustfmt::skip]
const ASCII: [u8; 95] = [
    27, 29, 47, 64, 65, 99, 65, 30, 40, 40, 65, 65, 27, 65, 27, 37, // space to /
    65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 27, 27, 65, 65, 65, 52, // 0 to ?
    97, 69, 66, 74, 73, 61, 60, 75, 75, 27, 58, 68, 57, 91, 76, 77, // @ to O
    64, 77, 65, 65, 65, 75, 69, 99, 69, 68, 63, 40, 37, 40, 48, 46, // P to _
    33, 57, 62, 58, 62, 59, 38, 62, 60, 25, 25, 55, 25, 88, 60, 60, // ` to o
    62, 62, 38, 53, 33, 60, 57, 82, 55, 57, 56, 40, 34, 40, 65,     // p to ~
];

fn char_width(c: char) -> usize {
    match c {
        ' '..='~' => usize::from(ASCII[c as usize - ' ' as usize]),
        // Drawn as a space.
        '\0'..' ' => 27,
        ..'\u{2000}' => 75,
        // Halfwidth Katakana.
        '\u{ff61}'..='\u{ffdc}' => 51,
        // The letters of Chinese, Japanese and Korean.
        '\u{2e80}'..='\u{fe0f}' | '\u{20000}'.. => 97,
        // Emoji, of a font of their own.
        '\u{1f000}'..'\u{20000}' => 130,
        // `▲`, `→`, `①`, `（`: some are wider than their letters are high.
        _ => 105,
    }
}

/// The name of the column `column`, from 0: A to Z, then AA…
pub(super) fn column_name(column: usize) -> String {
    let mut name = Vec::new();
    let mut left = column + 1;
    while left > 0 {
        name.push(b'A' + ((left - 1) % 26) as u8);
        left = (left - 1) / 26;
    }
    name.iter().rev().map(|&b| char::from(b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(table: &Table, row: usize) -> Vec<&str> {
        table.spans(row).iter().map(|span| table.at(row, span).text).collect()
    }

    #[test]
    fn a_table_has_each_text_in_its_cell_whatever_order_they_come_in() {
        let mut table = TableBuilder::default();
        for (row, column, text) in [
            (0, 1, "b1"),
            (2, 0, "a\n\"3\""),
            (2, 3, "d3"),
            // Out of order: in the last row, in one before it, and in one with no cell yet.
            (2, 1, "b3"),
            (0, 0, "a1"),
            (1, 2, "c2"),
            (0, 3, "d1"),
            // Without its marks, which would make cells of it.
            (3, 0, "a\u{7f}4\u{80}"),
            (3, 1, ""),
        ] {
            assert!(table.put(row, column, text, text == "b3"));
        }
        let table = table.done();
        let table: Table = serde_json::from_str(&serde_json::to_string(&table).unwrap()).unwrap();
        assert_eq!(table.row_count(), 4);
        assert_eq!(texts(&table, 0), ["a1", "b1", "", "d1"]);
        assert_eq!(texts(&table, 1), ["", "", "c2"]);
        assert_eq!(texts(&table, 2), ["a\n\"3\"", "b3", "", "d3"]);
        assert_eq!(texts(&table, 3), ["a4"]);
        assert!(table.cell(2, 1).number && !table.cell(2, 0).number);
        assert_eq!(table.cell(3, 5), Cell::default());
        assert!(!table.is_cut());
    }

    const TITLE: Merged = Merged {
        top: 0,
        left: 0,
        bottom: 0,
        right: 9,
    };

    #[test]
    fn a_merged_cell_widens_no_column_and_ends_where_its_text_does() {
        let away = Merged { top: 50, ..TITLE };
        let mut table = TableBuilder::new([TITLE, away]);
        table.put(0, 0, "表の題", false);
        table.put(1, 0, "日付", false);
        table.put(1, 1, "1234", true);
        let table = table.done();
        assert_eq!(table.widths(), [2 * 97, 4 * 65]);
        assert_eq!(table.merged(), [Merged { right: 1, ..TITLE }]);
    }

    // The total of an invoice, merged over columns with nothing else in them, was as wide as the first of these.
    #[test]
    fn the_text_of_a_merged_cell_has_room_past_the_columns_with_texts() {
        let total = Merged {
            top: 1,
            left: 1,
            bottom: 1,
            right: 3,
        };
        let mut table = TableBuilder::new([total]);
        table.put(0, 0, "品名", false);
        table.put(1, 1, "¥1,234,567,890", true);
        let table = table.done();
        assert_eq!(table.merged(), [Merged { right: 3, ..total }]);
        let room: usize = table.widths()[1..=3].iter().map(|width| column_width(*width)).sum();
        assert!(room >= text_width("¥1,234,567,890") + AROUND, "{room}");

        // Of two narrow columns, a number still has its room, and a text is cut.
        for (number, widths) in [(true, true), (false, false)] {
            let mut table = TableBuilder::new([Merged { right: 1, ..TITLE }]);
            let text = "123456789012345";
            table.put(0, 0, text, number);
            table.put(1, 0, "a", false);
            table.put(1, 1, "b", false);
            let table = table.done();
            let room: usize = table.widths().iter().map(|width| column_width(*width)).sum();
            assert_eq!(room >= text_width(text) + AROUND, widths, "{room}");
        }
    }

    // A title in the first cell had its column as wide as it is, and the table beside it out of view.
    #[test]
    fn a_long_text_first_in_its_row_goes_on_over_the_empty_columns_after_its_own() {
        let title = "2026年度 第3四半期 部門別の売上の実績（単位は千円）";
        let with = |cells: &[(usize, usize, &str)]| {
            let mut table = TableBuilder::default();
            table.put(0, 0, title, false);
            for (row, column, text) in cells {
                table.put(*row, *column, text, false);
            }
            table.done().widths().to_vec()
        };
        let room = |widths: &[usize]| widths.iter().map(|width| column_width(*width)).sum::<usize>();
        // Over as many empty columns as it needs…
        let widths = with(&[(1, 0, "No."), (1, 1, "部門")]);
        assert_eq!(widths[..2], [text_width("No."), 2 * 97]);
        assert!(room(&widths) >= text_width(title) + AROUND, "{widths:?}");
        // …up to the next text, where these have room for it.
        let day = "作成日";
        let widths = with(&[(0, 8, day), (1, 0, "No.")]);
        assert_eq!((widths[0], widths.len()), (text_width("No."), 9));
        assert_eq!(with(&[(0, 2, day), (1, 0, "No.")])[0], text_width(title));
        // With a text beside it, and in the last column that has one, its column is as wide as it is.
        assert_eq!(with(&[(0, 1, day)])[0], text_width(title));
        assert_eq!(with(&[]), [text_width(title)]);
    }

    // As Gen Interface JP draws them at 12.5px, read off the font: a column as wide as this many halfwidth characters
    // cut them.
    #[test]
    fn a_text_is_taken_to_be_as_wide_as_it_is_drawn() {
        for (text, drawn) in [
            ("▲12.3%", 52.6),
            ("1000%", 44.7),
            ("SUMMARY", 65.1),
            ("CUSTOMER_NAME", 113.5),
            ("★★★★☆", 65.3),
            ("①②③④⑤⑥", 71.4),
        ] {
            let width = text_width(text) as f64 * 12.5 / 100.;
            assert!((drawn..drawn * 1.12).contains(&width), "{text}: {width}");
        }
        // Not twice as wide as its letters.
        assert_eq!(text_width("りんご"), 3 * 97);
        assert_eq!(text_width(&"あ".repeat(100)), MAX_WIDTH);
    }

    #[test]
    fn a_row_left_without_texts_is_filled_at_once() {
        let mut table = TableBuilder::default();
        table.put(0, 1, "b1", false);
        table.put(1, 0, "a2", false);
        table.fill(0, &BTreeMap::from([(0, "=B1".into()), (3, "=A1".into())]));
        table.fill(3, &BTreeMap::from([(1, "=A2".into())]));
        let table = table.done();
        assert_eq!(texts(&table, 0), ["=B1", "b1", "", "=A1"]);
        assert_eq!(texts(&table, 1), ["a2"]);
        assert_eq!(texts(&table, 3), ["", "=A2"]);
    }

    #[test]
    fn a_table_too_large_with_the_texts_it_is_filled_with_has_fewer_rows_that_are_whole() {
        // Of five bytes a row: 20 rows, the last of which has no room left.
        let mut table = TableBuilder {
            max_size: 99,
            ..TableBuilder::default()
        };
        let rows = (0..).take_while(|&row| table.put(row, 0, "a", false)).count();
        assert_eq!(rows, 19);
        assert!(table.ends_before(19) && !table.ends_before(18));
        let formula = "=".repeat(24);
        table.fill(0, &BTreeMap::from([(1, formula.clone())]));
        table.fill(2, &BTreeMap::from([(1, formula.clone())]));
        // Past the rows left.
        assert!(table.ends_before(9));
        table.fill(9, &BTreeMap::from([(1, formula.clone())]));
        let table = table.done();
        assert!(table.is_cut());
        assert_eq!(table.row_count(), 9);
        for (row, cells) in [(0, vec!["a", &formula]), (1, vec!["a"]), (2, vec!["a", &formula])] {
            assert_eq!(texts(&table, row), cells);
        }
    }

    #[test]
    fn a_text_under_merged_cells_makes_no_column_wider() {
        let merged = |rows: Range<usize>, columns: Range<usize>| Merged {
            top: rows.start,
            left: columns.start,
            bottom: rows.end - 1,
            right: columns.end - 1,
        };
        let mut table = TableBuilder::new([merged(2..4, 0..4), merged(0..2, 1..3)]);
        let long = "a".repeat(30);
        for (row, column, text) in [
            (0, 1, "a"),
            (1, 2, long.as_str()),
            (2, 0, "b"),
            (3, 1, long.as_str()),
            (4, 3, "c"),
        ] {
            table.put(row, column, text, false);
        }
        assert_eq!(table.done().widths(), [0, 0, 0, text_width("c")]);
    }

    // The window draws a table that is not empty, which has a column then.
    #[test]
    fn a_table_cut_at_its_first_row_with_a_cell_has_what_fits_of_it_or_is_empty() {
        let small = || TableBuilder {
            max_size: 100,
            ..TableBuilder::default()
        };
        let mut table = small();
        let text = "a".repeat(60);
        assert!(table.put(1, 0, &text, false) && !table.put(1, 1, &text, false));
        let table = table.done();
        assert!(table.is_cut());
        assert!(table.is_cut_in_row());
        assert_eq!(table.row_count(), 2);
        assert_eq!(texts(&table, 1), [text]);

        let mut table = small();
        table.fill(1, &BTreeMap::from([(0, "=".repeat(200))]));
        assert!(table.done().is_empty());
    }

    #[test]
    fn a_text_of_the_marks_alone_makes_no_cell() {
        let mut table = TableBuilder::default();
        assert!(table.put(0, 0, "\u{7f}", false) && table.put(1, 2, "\u{80}\u{7f}", true));
        assert!(table.done().is_empty());
    }

    // An answer longer than the Viewer takes would show nothing at all.
    #[test]
    fn a_table_too_large_to_answer_is_cut_at_a_row() {
        const MAX: usize = 100_000;
        let mut table = TableBuilder {
            max_size: MAX,
            ..TableBuilder::default()
        };
        let quotes = "\"\n".repeat(500);
        let mut rows = 0;
        while table.put(rows, 0, "first", false) && table.put(rows, 1, &quotes, false) {
            rows += 1;
        }
        assert!(!table.put(rows, 0, "more", false));
        let table = table.done();
        assert!(table.is_cut() && !table.is_cut_in_row(), "the rows it has are whole");
        assert_eq!(table.row_count(), rows);
        assert_eq!(table.cell(rows - 1, 1).text, quotes);
        let answer = serde_json::to_vec(&table).unwrap().len();
        assert!((MAX / 10 * 9..MAX + 100).contains(&answer), "{answer}");
    }

    // Nor would one of a row of very many cells, how wide each is being said too.
    #[test]
    fn a_table_of_too_many_columns_to_answer_is_cut_at_one() {
        const MAX: usize = 200_000;
        let mut table = TableBuilder {
            max_size: MAX,
            ..TableBuilder::default()
        };
        let columns = (0..).take_while(|&column| table.put(0, column, "a", false)).count();
        let table = table.done();
        assert!(table.is_cut());
        assert_eq!((table.row_count(), table.widths().len()), (1, columns));
        let answer = serde_json::to_vec(&table).unwrap().len();
        assert!(answer < MAX + 100_000, "{answer}");

        // The one row under a heading is all there is to see too.
        let mut table = TableBuilder {
            max_size: 100,
            ..TableBuilder::headed()
        };
        table.put(0, 0, "n", false);
        let columns = (0..).take_while(|&column| table.put(1, column, "a", false)).count();
        assert!(columns > 10);
        let table = table.done();
        assert!(table.is_cut_in_row());
        assert_eq!((table.row_count(), table.widths().len()), (2, columns));
    }

    #[test]
    fn columns_are_named_as_excel_names_them() {
        for (column, name) in [
            (0, "A"),
            (25, "Z"),
            (26, "AA"),
            (701, "ZZ"),
            (702, "AAA"),
            (16383, "XFD"),
        ] {
            assert_eq!(column_name(column), name);
        }
    }
}
