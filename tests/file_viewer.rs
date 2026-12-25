// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer (`src/ui/file_viewer/reader.rs`): it reads its
//! standard input and answers on its standard output, and opens no window.

#![cfg(feature = "canary")]

use std::io::Write;
use std::process::{Command, Output, Stdio};

const GIB: &str = "1073741824";

fn read(args: &[&str], bytes: &[u8]) -> Output {
    let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .arg("--read-file")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // One that ends before it has read all of it closes the pipe.
    let _ = app.stdin.take().unwrap().write_all(bytes);
    app.wait_with_output().unwrap()
}

#[test]
fn answers_a_text_and_that_another_file_is_none() {
    for (bytes, answer) in [
        ("こんにちは \"1\"\n".as_bytes(), r#"{"text":"こんにちは \"1\"\n"}"#),
        (&b"PK\x03\x04\x00\x00"[..], r#""unknown""#),
        (&b""[..], r#"{"text":""}"#),
    ] {
        let read = read(&["text", GIB, "0"], bytes);
        assert!(read.status.success(), "{read:?}");
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

#[test]
fn answers_the_sheet_asked_for_of_a_workbook_and_why_another_is_refused() {
    for book in [
        &include_bytes!("fixtures/excel/book.xlsx")[..],
        include_bytes!("fixtures/excel/book.xls"),
    ] {
        for (sheet, text) in [("0", "¥1,234,567"), ("1", "2 つめのシート")] {
            let read = read(&["excel", GIB, sheet], book);
            assert!(read.status.success(), "{read:?}");
            let answer = String::from_utf8(read.stdout).unwrap();
            assert!(answer.starts_with(r#"{"sheet":{"names":["売上","内訳""#), "{answer}");
            assert!(answer.contains(text), "{answer}");
        }
    }
    let read = read(&["excel", GIB, "0"], include_bytes!("fixtures/excel/locked.xlsx"));
    assert!(read.status.success(), "{read:?}");
    assert!(String::from_utf8(read.stdout).unwrap().starts_with(r#"{"refused":""#));
}

#[test]
fn answers_the_rows_of_a_csv_and_of_a_tsv_as_a_table() {
    for (format, text) in [("csv", "a,b\n1,\"x\ny\"\n"), ("tsv", "a\tb\n1\t\"x\ny\"\n")] {
        let read = read(&[format, GIB, "0"], text.as_bytes());
        assert!(read.status.success(), "{read:?}");
        assert_eq!(
            String::from_utf8(read.stdout).unwrap(),
            "{\"table\":{\"headed\":true,\"rows\":[\"\u{7f}a\u{7f}b\",\"\u{80}1\u{7f}x\\ny\"],\
             \"widths\":[65,139],\"merged\":[],\"cut\":false,\"cutInRow\":false}}",
            "{format}"
        );
    }
}

#[test]
fn a_file_that_takes_more_memory_than_it_may_ends_the_process() {
    let text = vec![b'a'; 8 * 1024 * 1024];
    let read = read(&["text", "4194304", "0"], &text);
    assert!(!read.status.success(), "{:?}", read.status);
    assert!(read.stdout.len() < text.len());
}

#[test]
fn a_format_it_does_not_have_is_an_error_and_opens_no_window() {
    for args in [
        &["nothing", GIB, "0"][..],
        &["text"],
        &["text", GIB],
        &["text", "much", "0"],
        &["text", GIB, "first"],
        &[],
    ] {
        let read = read(args, b"a");
        assert_eq!(read.status.code(), Some(1), "{args:?}");
        assert!(read.stdout.is_empty(), "{args:?}");
    }
}
