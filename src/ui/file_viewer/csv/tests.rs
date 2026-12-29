// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of a CSV and of a TSV: conditions 2, 3, 6 and 7 of 4rtofl/Gasho.GPUI#731.

use super::super::formats::{Contents, Format, LARGE_TEXT, MAX_TEXT, Reads};
use super::super::sort::{Sort, order};
use super::super::table::Table;

fn read(name: &str, bytes: &[u8]) -> Contents {
    let format = Format::of(name).expect("a format reads it");
    let Reads::Whole(read) = format.reads else {
        panic!("a CSV is read at once");
    };
    read(bytes.to_vec(), 0)
}

/// What a CSV and a TSV are read into, written as `text` with `|` for what parts their values.
#[track_caller]
fn tables(text: &str) -> [(&'static str, Table); 2] {
    [("a.csv", ","), ("売上.TSV", "\t")].map(|(name, delimiter)| {
        match read(name, text.replace('|', delimiter).as_bytes()) {
            Contents::Table(table) => (delimiter, table),
            other => panic!("{name}: {other:?}"),
        }
    })
}

fn row(table: &Table, row: usize) -> Vec<&str> {
    table.spans(row).iter().map(|span| table.at(row, span).text).collect()
}

// Conditions 2 and 7.
#[test]
fn a_value_in_quotes_may_have_what_parts_values_line_breaks_and_quotes_in_it() {
    let text =
        "名前|メモ|金額\r\n\"山田| 太郎\"|\"1 行め\r\n2 行め\n\"|\"1,980\"\r\n\"\"\"本\"\"\"|a\"b|\"x\"y\n\"\"|z|";
    for (delimiter, table) in tables(text) {
        assert_eq!(table.row_count(), 4, "{delimiter:?}");
        assert_eq!(row(&table, 0), ["名前", "メモ", "金額"], "{delimiter:?}");
        let name = format!("山田{delimiter} 太郎");
        assert_eq!(
            row(&table, 1),
            [name.as_str(), "1 行め\r\n2 行め\n", "1,980"],
            "{delimiter:?}"
        );
        // A quote inside a value that does not start with one is a letter of it.
        assert_eq!(row(&table, 2), ["\"本\"", "a\"b", "xy"], "{delimiter:?}");
        assert_eq!(row(&table, 3), ["", "z"], "{delimiter:?}");
    }
}

// Condition 3.
#[test]
fn the_first_row_is_the_heading_and_the_others_keep_their_places() {
    for (delimiter, table) in tables("\u{feff}品名|個数\r\nりんご|10\n\nみかん|1.5\rなし|2026-12-22") {
        assert!(table.is_headed());
        assert_eq!(row(&table, 0), ["品名", "個数"], "{delimiter:?}");
        assert_eq!(row(&table, 1), ["りんご", "10"], "{delimiter:?}");
        assert!(row(&table, 2).is_empty(), "a line with nothing on it");
        assert_eq!(row(&table, 3), ["みかん", "1.5"], "{delimiter:?}");
        let numbers: Vec<bool> = (0..5).map(|row| table.cell(row, 1).number).collect();
        assert_eq!(numbers, [false, true, false, true, false], "{delimiter:?}");
    }
}

// Condition 6.
#[test]
fn rows_of_more_or_fewer_values_than_the_heading_are_read() {
    for (delimiter, table) in tables("a|b\n1\n1|2|3|4\n|\n|5\n") {
        assert_eq!(table.row_count(), 5, "{delimiter:?}");
        assert_eq!(table.widths().len(), 4, "{delimiter:?}");
        assert_eq!(row(&table, 1), ["1"], "{delimiter:?}");
        assert_eq!(row(&table, 2), ["1", "2", "3", "4"], "{delimiter:?}");
        assert!(row(&table, 3).is_empty(), "{delimiter:?}");
        assert_eq!(row(&table, 4), ["", "5"], "{delimiter:?}");
    }
}

#[test]
fn a_file_with_no_value_is_its_text_and_one_that_is_no_text_is_not_read() {
    for name in ["a.csv", "a.tsv"] {
        assert_eq!(read(name, b""), Contents::Text(String::new()), "{name}");
        assert_eq!(read(name, b"\n\n"), Contents::Text("\n\n".into()), "{name}");
        assert_eq!(
            read(name, b"\x82\xb1\x82\xf1,1\n"),
            Contents::Unknown,
            "{name}: Shift_JIS"
        );
        assert_eq!(read(name, b"PK\x03\x04\x00\x00"), Contents::Unknown, "{name}: a NUL");
    }
}

// Condition 5, and that nothing waits long for a file as large: how long it takes grows with the file alone.
#[test]
fn a_csv_of_100_000_rows_is_read_and_put_in_order_at_once() {
    let rows: String = (1..=100_000).map(|i| format!("{i},名前 {i},\"{i}\n\"\n")).collect();
    let started = std::time::Instant::now();
    let Contents::Table(table) = read("a.csv", format!("id,名前,メモ\n{rows}").as_bytes()) else {
        panic!("it is a table");
    };
    assert_eq!(table.row_count(), 100_001);
    assert_eq!(row(&table, 100_000), ["100000", "名前 100000", "100000\n"]);
    let sort = Sort {
        column: 0,
        descending: true,
    };
    assert_eq!(order(&table, sort)[..2], [100_000, 99_999]);
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}

// With no value it is no table, and it is no text to be shown either.
#[test]
fn a_file_of_delimiters_alone_is_no_text_larger_than_one_is_shown() {
    let lines = ",\n".repeat(MAX_TEXT / 2);
    assert_eq!(read("a.csv", lines.as_bytes()), Contents::Text(lines.clone()));
    assert_eq!(
        read("a.csv", (lines + "\n").as_bytes()),
        Contents::Refused(LARGE_TEXT.into())
    );
}

// As Excel reads one: all that follows is in the value.
#[test]
fn a_quote_that_is_not_closed_ends_with_the_file() {
    for (delimiter, table) in tables("a|b\n1|\"2\n3|4\n") {
        assert_eq!(table.row_count(), 2);
        assert_eq!(table.cell(1, 1).text, format!("2\n3{delimiter}4\n"));
    }
}
