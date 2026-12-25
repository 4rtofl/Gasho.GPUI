// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The rows of a table put in order by one of its columns, as its heading is pressed (`grid.rs`), whatever file the
//! table is of.

#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use super::table::{Cell, Table};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Sort {
    pub(super) column: usize,
    pub(super) descending: bool,
}

impl Sort {
    /// What a press of the heading of `column` makes of `now`: from the least up, then from the greatest down, then as
    /// the rows are in the file.
    pub(super) fn pressed(now: Option<Sort>, column: usize) -> Option<Sort> {
        match now {
            Some(sort) if sort.column == column => (!sort.descending).then_some(Sort {
                descending: true,
                ..sort
            }),
            _ => Some(Sort {
                column,
                descending: false,
            }),
        }
    }
}

/// What a cell with a text is put in order by.
enum Key<'a> {
    Number(f64, &'a str),
    Text(&'a str),
}

impl<'a> Key<'a> {
    fn of(cell: Cell<'a>) -> Option<Self> {
        if cell.text.trim().is_empty() {
            return None;
        }
        let number = if cell.number { number(cell.text) } else { None };
        Some(number.map_or(Key::Text(cell.text), |number| Key::Number(number, cell.text)))
    }

    /// Numbers by how large they are, before the texts, as Excel has them.
    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Key::Number(a, a_text), Key::Number(b, b_text)) => a.total_cmp(b).then_with(|| {
                // IDs have more digits than an f64 tells apart.
                let digits = (a_text.len().cmp(&b_text.len())).then_with(|| a_text.cmp(b_text));
                if *a < 0. { digits.reverse() } else { digits }
            }),
            (Key::Number(..), Key::Text(_)) => Ordering::Less,
            (Key::Text(_), Key::Number(..)) => Ordering::Greater,
            (Key::Text(a), Key::Text(b)) => a.cmp(b),
        }
    }
}

/// The rows of `table` after its heading, in the order of `sort`: those with nothing in the column are last either way,
/// and those alike stay as they are in the file.
pub(super) fn order(table: &Table, sort: Sort) -> Vec<usize> {
    let mut keyed = Vec::new();
    let mut empty = Vec::new();
    for row in table.first_row()..table.row_count() {
        match Key::of(table.cell(row, sort.column)) {
            Some(key) => keyed.push((key, row)),
            None => empty.push(row),
        }
    }
    keyed.sort_by(|(a, _), (b, _)| {
        let order = a.compare(b);
        if sort.descending { order.reverse() } else { order }
    });
    keyed.into_iter().map(|(_, row)| row).chain(empty).collect()
}

/// `text` without the sign before it, or the parentheses that make an amount negative, and whether it is.
fn unsigned(text: &str) -> (&str, bool) {
    let in_parentheses = || text.strip_prefix('(')?.strip_suffix(')');
    match text.strip_prefix('-').or_else(in_parentheses) {
        Some(text) => (text, true),
        None => (text.strip_prefix('+').unwrap_or(text), false),
    }
}

/// The number `text` is, if it is one: with commas between its thousands or without, with a currency's sign before it
/// or a percent sign after it.
pub(super) fn number(text: &str) -> Option<f64> {
    let (text, before) = unsigned(text.trim());
    // `¥-5` and `$(5)` are Excel's too.
    let (text, after) = match text.strip_prefix(['¥', '￥', '$', '€', '£']) {
        Some(text) => unsigned(text.trim_start()),
        None => (text, false),
    };
    if before && after {
        return None;
    }
    let text = text.strip_suffix('%').unwrap_or(text);
    // f64 reads "inf" and "nan" too.
    if !text.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let number: f64 = if text.contains(',') {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let mut groups = whole.split(',');
        let first = groups.next()?.len();
        if !(1..=3).contains(&first) || groups.any(|group| group.len() != 3) || fraction.contains(',') {
            return None;
        }
        text.replace(',', "").parse().ok()?
    } else {
        text.parse().ok()?
    };
    Some(if before || after { -number } else { number })
}
