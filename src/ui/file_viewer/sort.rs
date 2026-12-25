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
    /// With the text it is written as.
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
            (Key::Number(a, a_text), Key::Number(b, b_text)) => {
                a.total_cmp(b).then_with(|| whole(a_text, *a).cmp(&whole(b_text, *b)))
            }
            (Key::Number(..), Key::Text(_)) => Ordering::Less,
            (Key::Text(_), Key::Number(..)) => Ordering::Greater,
            (Key::Text(a), Key::Text(b)) => a.cmp(b),
        }
    }
}

/// The whole number `text` is, `number` as an f64, which tells them apart only up to 2^53: IDs have more digits. Below
/// that it is the same however the number is written.
fn whole(text: &str, number: f64) -> i128 {
    if number.abs() < 9_007_199_254_740_992. || text.contains(['.', 'e', 'E']) {
        return number as i128;
    }
    let digits = text.bytes().filter(u8::is_ascii_digit);
    let whole = digits.fold(0_i128, |whole, digit| {
        whole.saturating_mul(10).saturating_add((digit - b'0').into())
    });
    if number < 0. { -whole } else { whole }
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
    // Not the sort that keeps those alike in their places by itself: it takes half as much memory again.
    keyed.sort_unstable_by(|(a, a_row), (b, b_row)| {
        let order = a.compare(b);
        let order = if sort.descending { order.reverse() } else { order };
        order.then(a_row.cmp(b_row))
    });
    keyed.into_iter().map(|(_, row)| row).chain(empty).collect()
}

/// `text` without the sign before it, or the parentheses that make an amount negative, and whether it is.
fn unsigned(text: &str) -> (&str, bool) {
    let in_parentheses = || text.strip_prefix('(')?.strip_suffix(')');
    match text.strip_prefix(['-', '\u{2212}', '▲', '△']).or_else(in_parentheses) {
        Some(text) => (text.trim_start(), true),
        None => (text.strip_prefix('+').unwrap_or(text), false),
    }
}

/// The number `text` is, if it is one: with commas between its thousands or without, with a currency's sign before it
/// or a percent sign after it.
pub(super) fn number(text: &str) -> Option<f64> {
    let (text, before) = unsigned(text.trim());
    // `¥-5` and `$(5)` are Excel's too, as `▲ 5` is.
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
        if !(1..=3).contains(&first)
            || groups.any(|group| group.len() != 3)
            || whole.contains(['e', 'E'])
            || fraction.contains(',')
        {
            return None;
        }
        text.replace(',', "").parse().ok()?
    } else {
        text.parse().ok()?
    };
    // Not `-number`: there is one zero to a person, and an f64 has another below it.
    Some(if before || after { 0. - number } else { number })
}
