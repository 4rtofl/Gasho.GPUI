// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of the files in `tests/fixtures/excel/`: `book.xlsx`, `book.xls` made of it, and `locked.xlsx`, which
//! has a password. Each book has the sheets 売上, 内訳, 作業用 (hidden), グラフ (a chart) and 未計算.

use super::super::formats::Contents;
use super::super::table::{Merged, Table};
use super::*;

const XLSX: &[u8] = include_bytes!("../../../../tests/fixtures/excel/book.xlsx");
const XLS: &[u8] = include_bytes!("../../../../tests/fixtures/excel/book.xls");
const WITH_PASSWORD: &[u8] = include_bytes!("../../../../tests/fixtures/excel/locked.xlsx");
const BOOKS: [(&str, &[u8]); 2] = [("xlsx", XLSX), ("xls", XLS)];

#[track_caller]
fn sheet(bytes: &[u8], sheet: usize) -> (Vec<String>, Table) {
    match read(bytes.to_vec(), sheet) {
        Contents::Sheet { names, table } => (names, table),
        other => panic!("{other:?}"),
    }
}

fn row(table: &Table, row: usize) -> Vec<&str> {
    table.cells(row).map(|cell| cell.text).collect()
}

// Conditions 1 and 2.
#[test]
fn each_sheet_excel_shows_is_read_as_a_table() {
    for (kind, book) in BOOKS {
        let (names, first) = sheet(book, 0);
        assert_eq!(names[..2], ["売上", "内訳"], "{kind}");
        assert!(!names.iter().any(|name| name == "作業用"), "{kind}: {names:?}");
        assert_eq!(row(&first, 1), ["日付", "達成率", "金額", "税込", "メモ"], "{kind}");
        assert_eq!(first.cell(3, 4).text, "1 行め\n2 行め", "{kind}");

        let (_, second) = sheet(book, 1);
        assert!(row(&second, 0).is_empty(), "{kind}");
        assert_eq!(row(&second, 1), ["", "2 つめのシート"], "{kind}");
        assert_eq!(row(&second, 2), ["", "", "3.14"], "{kind}");
        assert!(second.cell(2, 2).number && !second.cell(1, 1).number, "{kind}");
    }
}

// Condition 3.
#[test]
fn a_date_a_percentage_and_money_are_read_as_their_cells_show_them() {
    for (kind, book) in BOOKS {
        let (_, table) = sheet(book, 0);
        assert_eq!(row(&table, 2)[..3], ["2026/12/21", "12.5%", "¥1,234,567"], "{kind}");
        assert_eq!(row(&table, 3)[..3], ["令和8年12月22日", "105.0%", "¥-980"], "{kind}");
        assert!(table.cell(2, 0).number, "{kind}");
    }
}

// Condition 4.
#[test]
fn a_formula_is_read_as_its_result() {
    for (kind, book) in BOOKS {
        let (_, table) = sheet(book, 0);
        assert_eq!(table.cell(2, 3).text, "1,358,024", "{kind}");
        assert_eq!(
            [2, 4].map(|column| table.cell(4, column).text),
            ["¥1,233,587", "TRUE"],
            "{kind}"
        );
        assert_eq!(table.cell(5, 4).text, "#DIV/0!", "{kind}");
    }
    // LibreOffice, which made the xls, writes 0 for a result that is a text.
    assert_eq!(sheet(XLSX, 0).1.cell(4, 3).text, "黒字");
}

// openpyxl writes a formula without its result, which Excel works out when it opens the file.
#[test]
fn a_formula_without_a_result_is_read_as_it_is_written() {
    let (names, _) = sheet(XLSX, 0);
    let place = names.iter().position(|name| name == "未計算").unwrap();
    let (_, table) = sheet(XLSX, place);
    assert_eq!([table.cell(0, 0).text, table.cell(1, 0).text], ["2", "=A1*3"]);
}

// Condition 5.
#[test]
fn merged_cells_are_read_as_one() {
    let title = Merged {
        top: 0,
        left: 0,
        bottom: 0,
        right: 4,
    };
    let total = Merged {
        top: 4,
        left: 0,
        bottom: 5,
        right: 0,
    };
    for (kind, book) in BOOKS {
        let (_, table) = sheet(book, 0);
        assert_eq!(row(&table, 0), ["2026年度 売上"], "{kind}");
        assert_eq!(table.cell(4, 0).text, "合計", "{kind}");
        let mut merged = table.merged().to_vec();
        merged.sort_by_key(|merged| merged.top);
        assert_eq!(merged, [title, total], "{kind}");
    }
}

// Condition 8.
#[test]
fn a_file_that_is_broken_or_has_a_password_is_refused() {
    // The record after the first says how the rest is locked, in an xls that has a password.
    let mut locked_xls = XLS.to_vec();
    let first = [0x09, 0x08, 0x10, 0x00, 0x00, 0x06, 0x05, 0x00];
    let at = XLS.windows(8).position(|bytes| bytes == first).unwrap() + 4 + 0x10;
    locked_xls[at..at + 2].copy_from_slice(&[0x2F, 0x00]);
    for locked in [WITH_PASSWORD, &locked_xls] {
        assert_eq!(read(locked.to_vec(), 0), Contents::Refused(LOCKED.into()));
    }

    let refused = Contents::Refused(BROKEN.into());
    assert_eq!(read(Vec::new(), 0), refused);
    assert_eq!(read(b"name,price\n".to_vec(), 0), refused);
    for (kind, book) in BOOKS {
        assert_eq!(read(book[..book.len() / 3].to_vec(), 0), refused, "{kind}");
        // No sheet of that number.
        assert_eq!(read(book.to_vec(), 9), refused, "{kind}");
    }
}

#[test]
fn a_sheet_that_is_a_chart_has_no_cell() {
    let (names, _) = sheet(XLSX, 0);
    let place = names.iter().position(|name| name == "グラフ").unwrap();
    assert!(sheet(XLSX, place).1.is_empty());
}
