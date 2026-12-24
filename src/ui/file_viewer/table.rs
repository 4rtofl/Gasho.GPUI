// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A table of texts, as the process that reads a file (`reader.rs`) answers one and the window draws it (`grid.rs`): a
//! sheet of an Excel file, the rows of a CSV, and whatever other file is read into rows and columns.
//!
//! A row is one string of its cells, not a string a cell: a sheet has millions of them, which the window takes in and
//! lets go of at once.

use std::collections::HashSet;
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
/// The most merged cells of a table.
const MAX_MERGED: usize = 100_000;
/// The widest a column is told to be. The window draws none wider.
const MAX_WIDTH: usize = 60;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Table {
    /// Its first row is the heading of the others, which are put in order by it (`sort.rs`): such a table has no
    /// merged cells.
    #[serde(default)]
    headed: bool,
    /// Each with its cells up to the last that has a text.
    rows: Vec<String>,
    /// How wide the texts of each column are: in halfwidth characters, up to [`MAX_WIDTH`].
    widths: Vec<usize>,
    merged: Vec<Merged>,
    /// It has more rows, which were too much to answer.
    cut: bool,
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

    pub(super) fn widths(&self) -> &[usize] {
        &self.widths
    }

    pub(super) fn merged(&self) -> &[Merged] {
        &self.merged
    }

    /// About how much memory it takes, in bytes.
    pub(super) fn size(&self) -> usize {
        self.rows.iter().map(|row| row.len() + size_of::<String>()).sum()
    }

    /// The cells of the row `row` from its first, up to the last that has a text.
    pub(super) fn cells(&self, row: usize) -> impl Iterator<Item = Cell<'_>> {
        cells(self.rows.get(row).map_or("", String::as_str))
    }

    pub(super) fn cell(&self, row: usize, column: usize) -> Cell<'_> {
        self.cells(row).nth(column).unwrap_or_default()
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

fn cells(row: &str) -> impl Iterator<Item = Cell<'_>> {
    let marks = row.match_indices(MARKS);
    let ends = row.match_indices(MARKS).skip(1).map(|(at, _)| at);
    marks.zip(ends.chain([row.len()])).map(|((at, mark), end)| Cell {
        text: &row[at + mark.len()..end],
        number: mark.starts_with(NUMBER),
        said: mark.starts_with(SAID),
    })
}

fn push(row: &mut String, text: &str, mark: char) {
    row.push(mark);
    row.extend(text.chars().filter(|c| !MARKS.contains(c)));
}

/// Makes a [`Table`] of its cells, given a row after another.
pub(super) struct TableBuilder {
    table: Table,
    /// The merged cells of more columns than one, whose text widens none of them.
    wide: HashSet<(usize, usize)>,
    /// How many cells the last row has.
    columns: usize,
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
        let mut made = Self::default();
        made.table.headed = true;
        made
    }

    pub(super) fn new(merged: impl IntoIterator<Item = Merged>) -> Self {
        let merged: Vec<Merged> = merged.into_iter().take(MAX_MERGED).collect();
        let wide = merged.iter().filter(|m| m.right > m.left).map(|m| (m.top, m.left));
        Self {
            wide: wide.collect(),
            table: Table {
                merged,
                ..Table::default()
            },
            columns: 0,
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
        if text.is_empty() {
            return true;
        }
        let rows = &mut self.table.rows;
        let new_rows = (row + 1).saturating_sub(rows.len());
        let first = if new_rows > 0 { 0 } else { self.columns };
        // `"…",` around a row, and a mark before each cell without a text.
        self.size += new_rows * 3 + (column + 1).saturating_sub(first) + 1 + json_len(text);
        if self.size > self.max_size {
            self.table.cut = true;
            // The row that does not fit, unless it is the only one.
            if new_rows == 0 && rows.len() > 1 {
                rows.pop();
            }
            return false;
        }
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
            replace(&mut rows[row], column, text, mark);
        }
        if self.table.widths.len() <= column {
            self.table.widths.resize(column + 1, 0);
        }
        if !self.wide.contains(&(row, column)) {
            let width = &mut self.table.widths[column];
            *width = (*width).max(text_width(text));
        }
        true
    }

    pub(super) fn done(mut self) -> Table {
        // A merged cell reaches no further than the texts do, nor does one with none of them.
        let (rows, columns) = (self.table.rows.len(), self.table.widths.len());
        self.table.merged.retain(|m| m.top < rows && m.left < columns);
        for merged in &mut self.table.merged {
            merged.bottom = merged.bottom.min(rows - 1);
            merged.right = merged.right.min(columns - 1);
        }
        self.table
    }
}

/// Puts `text` in a cell of a row that has cells after it: files seldom have their cells out of order.
fn replace(row: &mut String, column: usize, text: &str, mark: char) {
    let mut made = String::with_capacity(row.len() + text.len() + 2);
    let mut old = cells(row);
    for _ in 0..column {
        let cell = old.next().unwrap_or_default();
        push(&mut made, cell.text, cell.mark());
    }
    old.next();
    push(&mut made, text, mark);
    for cell in old {
        push(&mut made, cell.text, cell.mark());
    }
    *row = made;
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

/// How wide `text` is on one line, in halfwidth characters, up to [`MAX_WIDTH`].
pub(super) fn text_width(text: &str) -> usize {
    let mut width = 0;
    for c in text.chars() {
        width += if is_fullwidth(c) { 2 } else { 1 };
        if width >= MAX_WIDTH {
            return MAX_WIDTH;
        }
    }
    width
}

/// Whether `c` is drawn about as wide as it is high: the letters of Chinese, Japanese and Korean, and emoji.
fn is_fullwidth(c: char) -> bool {
    c >= '\u{1100}' && !('\u{1200}'..'\u{2e80}').contains(&c) && !('\u{ff61}'..'\u{ffe0}').contains(&c)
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
        table.cells(row).map(|cell| cell.text).collect()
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

    #[test]
    fn a_merged_cell_widens_no_column_and_ends_where_the_texts_do() {
        let title = Merged {
            top: 0,
            left: 0,
            bottom: 0,
            right: 9,
        };
        let away = Merged { top: 50, ..title };
        let mut table = TableBuilder::new([title, away]);
        table.put(0, 0, "とても長い、表の題", false);
        table.put(1, 0, "日付", false);
        table.put(1, 1, "1234", true);
        let table = table.done();
        assert_eq!(table.widths(), [4, 4]);
        assert_eq!(table.merged(), [Merged { right: 1, ..title }]);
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
        assert!(table.is_cut());
        assert_eq!(table.row_count(), rows);
        assert_eq!(table.cell(rows - 1, 1).text, quotes);
        let answer = serde_json::to_vec(&table).unwrap().len();
        assert!((MAX / 10 * 9..MAX + 100).contains(&answer), "{answer}");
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
