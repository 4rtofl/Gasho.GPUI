// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A CSV or a TSV, read into a table whose first row is the heading of the others. A value in quotes may have in it what
//! parts the values, line breaks, and quotes written twice. No file is refused for how it is written: a row may have
//! more values than another, or fewer, and a quote that is not closed ends with the file, as Excel reads them.

#[cfg(test)]
mod tests;

use super::formats::{self, Contents, LARGE_TEXT, MAX_TEXT};
use super::sort::number;
use super::table::TableBuilder;

pub(super) fn read(bytes: Vec<u8>, _part: usize) -> Contents {
    read_parted(bytes, ',')
}

pub(super) fn read_tabs(bytes: Vec<u8>, _part: usize) -> Contents {
    read_parted(bytes, '\t')
}

fn read_parted(bytes: Vec<u8>, delimiter: char) -> Contents {
    let text = match formats::text(bytes) {
        Contents::Text(text) => text,
        other => return other,
    };
    let mut table = TableBuilder::headed();
    values(&text, delimiter, |row, column, value| {
        table.put(row, column, value, number(value).is_some())
    });
    let table = table.done();
    if !table.is_empty() {
        Contents::Table(table)
    } else if text.len() <= MAX_TEXT {
        Contents::Text(text)
    } else {
        Contents::Refused(LARGE_TEXT.into())
    }
}

/// Gives `each` the values of `text` with their row and their column, in their order, until it takes no more.
fn values(text: &str, delimiter: char, mut each: impl FnMut(usize, usize, &str) -> bool) {
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (mut row, mut column) = (0, 0);
    let mut in_quotes = String::new();
    while !rest.is_empty() {
        let opened = rest.strip_prefix('"');
        if let Some(quoted) = opened {
            in_quotes.clear();
            rest = quoted;
            loop {
                let (part, after) = rest.split_once('"').unwrap_or((rest, ""));
                in_quotes.push_str(part);
                rest = after;
                // Another right after it is a quote of the value, and any other thing ends the quotes.
                let Some(after) = rest.strip_prefix('"') else {
                    break;
                };
                in_quotes.push('"');
                rest = after;
            }
        }
        let end = rest.find([delimiter, '\n', '\r']).unwrap_or(rest.len());
        let (value, after) = rest.split_at(end);
        let taken = if opened.is_some() {
            in_quotes.push_str(value);
            each(row, column, &in_quotes)
        } else {
            each(row, column, value)
        };
        if !taken {
            return;
        }
        if let Some(after) = after.strip_prefix(delimiter) {
            rest = after;
            column += 1;
        } else {
            let line = after.strip_prefix("\r\n").or_else(|| after.strip_prefix(['\n', '\r']));
            rest = line.unwrap_or_default();
            row += 1;
            column = 0;
        }
    }
}
