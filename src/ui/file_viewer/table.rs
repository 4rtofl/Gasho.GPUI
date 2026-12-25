// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A table of texts, as the process that reads a file (`reader.rs`) answers one and the window draws it (`grid.rs`): a
//! sheet of an Excel file, and whatever other file is read into rows and columns.
//!
//! A row is one string of its cells, not a string a cell: a sheet has millions of them, which the window takes in and
//! lets go of at once.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// What each cell of a row starts with, by whether it is a number: characters no cell has, which JSON does not escape.
const TEXT: char = '\u{7f}';
const NUMBER: char = '\u{80}';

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
}

impl Table {
    pub(super) fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty()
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
}

fn cells(row: &str) -> impl Iterator<Item = Cell<'_>> {
    let marks = row.match_indices([TEXT, NUMBER]);
    let ends = row.match_indices([TEXT, NUMBER]).skip(1).map(|(at, _)| at);
    marks.zip(ends.chain([row.len()])).map(|((at, mark), end)| Cell {
        text: &row[at + mark.len()..end],
        number: mark.starts_with(NUMBER),
    })
}

fn push(row: &mut String, text: &str, number: bool) {
    row.push(if number { NUMBER } else { TEXT });
    row.extend(text.chars().filter(|c| ![TEXT, NUMBER].contains(c)));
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
            push(last, text, number);
            self.columns = column + 1;
        } else {
            replace(&mut rows[row], column, text, number);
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
fn replace(row: &mut String, column: usize, text: &str, number: bool) {
    let mut made = String::with_capacity(row.len() + text.len() + 2);
    let mut old = cells(row);
    for _ in 0..column {
        let cell = old.next().unwrap_or_default();
        push(&mut made, cell.text, cell.number);
    }
    old.next();
    push(&mut made, text, number);
    for cell in old {
        push(&mut made, cell.text, cell.number);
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
fn text_width(text: &str) -> usize {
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
        assert!(table.fill(0, &BTreeMap::from([(0, "=B1".into()), (3, "=A1".into())])));
        assert!(table.fill(3, &BTreeMap::from([(1, "=A2".into())])));
        let table = table.done();
        assert_eq!(texts(&table, 0), ["=B1", "b1", "", "=A1"]);
        assert_eq!(texts(&table, 1), ["a2"]);
        assert_eq!(texts(&table, 3), ["", "=A2"]);

        // Too large, it ends before the row that was not filled.
        let mut table = TableBuilder {
            max_size: 100,
            ..TableBuilder::default()
        };
        for row in 0..5 {
            table.put(row, 0, "a", false);
        }
        assert!(table.fill(1, &BTreeMap::from([(1, "=".repeat(20))])));
        assert!(!table.fill(3, &BTreeMap::from([(1, "=".repeat(60))])));
        assert!(!table.fill(4, &BTreeMap::from([(1, "=".into())])));
        let table = table.done();
        assert!(table.is_cut());
        assert_eq!(table.row_count(), 3);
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
