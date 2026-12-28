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
fn answers_where_the_values_of_a_json_and_of_each_line_of_a_jsonl_are() {
    for (format, text, answer) in [
        (
            "json",
            r#"{"a":[1]}"#,
            r#"{"json":{"text":"{\"a\":[1]}","values":[[0,0,0,9],[0,1,5,8],[1,0,6,7]],"broken":[],"lines":false}}"#,
        ),
        (
            "jsonl",
            "[1]\n{\n",
            r#"{"json":{"text":"[1]\n{\n","values":[[0,0,0,3],[0,0,1,2],[2,0,4,5]],"broken":[2],"lines":true}}"#,
        ),
        (
            "json",
            "[1",
            r#"{"onlyText":{"text":"[1","why":{"brokenJson":{"line":1}}}}"#,
        ),
    ] {
        let read = read(&[format, GIB, "0"], text.as_bytes());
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
    assert!(
        String::from_utf8(read.stdout)
            .unwrap()
            .starts_with(r#"{"refused":{"id":""#)
    );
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
