// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer, or to take one out of it
//! (`src/ui/file_viewer/reader.rs`): it reads its standard input and answers on its standard output, and opens no
//! window.

#![cfg(feature = "canary")]

use std::io::{Read, Write};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

const GIB: &str = "1073741824";

fn read(args: &[&str], bytes: &[u8]) -> Output {
    run("--read-file", args, bytes)
}

fn run(asked: &str, args: &[&str], bytes: &[u8]) -> Output {
    let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .arg(asked)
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

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("fixtures/archive/", $name))
    };
}

const MAILS: [&[u8]; 2] = [
    include_bytes!("fixtures/mail/mail.eml"),
    include_bytes!("fixtures/mail/mail.msg"),
];

/// What an archive is read into, and the number of the file `name` in it.
fn archive(bytes: &[u8], name: &str) -> (Value, String) {
    let read = read(&["archive", GIB, "0"], bytes);
    assert!(read.status.success(), "{read:?}");
    let contents: Value = serde_json::from_slice(&read.stdout).unwrap();
    let rows = contents["archive"]["rows"].as_array().expect("an archive");
    let row = rows.iter().find(|row| row["name"] == name).expect("the file is listed");
    let part = row["file"]["part"].to_string();
    (contents, part)
}

// Conditions 1 and 4 of 4rtofl/Gasho.GPUI#727.
#[test]
fn lists_an_archive_and_gives_a_file_of_it_as_it_is_or_says_why_not() {
    for bytes in [
        &fixture!("folders.zip")[..],
        &fixture!("folders.tar.gz")[..],
        &fixture!("folders.7z")[..],
    ] {
        let (contents, part) = archive(bytes, "shot.png");
        assert_eq!(contents["archive"]["files"], 4);
        assert_eq!(contents["archive"]["size"], 125);
        let taken = run("--take-file", &["archive", GIB, &part, "30"], bytes);
        assert_eq!(taken.status.code(), Some(0), "{taken:?}");
        assert_eq!(taken.stdout, fixture!("shot.png"));
    }

    let bytes = fixture!("password.zip");
    let (_, part) = archive(bytes, "aes.txt");
    let taken = run("--take-file", &["archive", GIB, &part, "30"], bytes);
    assert_eq!(taken.status.code(), Some(4), "{taken:?}");
    assert!(taken.stdout.is_empty());
    assert_eq!(
        String::from_utf8(taken.stderr).unwrap(),
        "パスワードが付いているので、開けません。"
    );
}

// Condition 5 of #727: to be saved, a file is given as it is read, however large it is.
#[test]
fn gives_a_file_larger_than_the_memory_it_may_hold() {
    const SIZE: usize = 60 * 1024 * 1024;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let deflated = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("zeros.bin", deflated).unwrap();
    std::io::copy(&mut std::io::repeat(0).take(SIZE as u64), &mut zip).unwrap();
    let zip = zip.finish().unwrap().into_inner();

    let mut header = tar::Header::new_gnu();
    header.set_size(SIZE as u64);
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut tar = tar::Builder::new(gz);
    tar.append_data(&mut header, "zeros.bin", std::io::repeat(0).take(SIZE as u64))
        .unwrap();
    let tar = tar.into_inner().unwrap().finish().unwrap();

    for bytes in [zip, tar] {
        let (_, part) = archive(&bytes, "zeros.bin");
        let taken = run("--take-file", &["archive", "16777216", &part, "30"], &bytes);
        assert_eq!(taken.status.code(), Some(0), "{:?}", String::from_utf8(taken.stderr));
        assert_eq!(taken.stdout.len(), SIZE);
    }
}

// Condition 7 of #727.
#[test]
fn a_broken_archive_is_said_to_be_and_its_reading_ends_as_any_other() {
    for bytes in [
        &fixture!("folders.zip")[..600],
        &fixture!("folders.tar.gz")[..300],
        &fixture!("folders.7z")[..200],
        b"PK\x03\x04",
        b"",
    ] {
        let read = read(&["archive", GIB, "0"], bytes);
        assert_eq!(read.status.code(), Some(0), "{read:?}");
        let contents: Value = serde_json::from_slice(&read.stdout).unwrap();
        assert!(contents["refused"].is_string(), "{contents}");
        let taken = run("--take-file", &["archive", GIB, "0", "30"], bytes);
        assert_eq!(taken.status.code(), Some(4), "{taken:?}");
    }
}

fn mail(bytes: &[u8]) -> Value {
    let read = read(&["mail", GIB, "0"], bytes);
    assert_eq!(read.status.code(), Some(0), "{read:?}");
    serde_json::from_slice(&read.stdout).unwrap()
}

// Conditions 1 to 4 of 4rtofl/Gasho.GPUI#746.
#[test]
fn reads_a_mail_and_gives_a_file_attached_to_it_as_it_is() {
    for bytes in MAILS {
        let contents = mail(bytes);
        let mail = &contents["mail"];
        assert_eq!(mail["subject"], "打ち合わせの日程と、資料の表について（①と②）");
        assert_eq!(mail["from"], "山田 花子 <hanako@example.jp>");
        assert_eq!(mail["attachments"][0]["name"], "shot.png");
        let taken = run("--take-file", &["mail", GIB, "0", "30"], bytes);
        assert_eq!(taken.status.code(), Some(0), "{taken:?}");
        assert_eq!(taken.stdout, fixture!("shot.png"));
    }
}

// Condition 6 of #746: nothing its HTML points to is asked for.
#[test]
fn a_mail_that_points_elsewhere_is_read_without_asking_anyone() {
    let elsewhere = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    elsewhere.set_nonblocking(true).unwrap();
    let url = format!("http://{}", elsewhere.local_addr().unwrap());
    let html = format!(
        "From: a@example.jp\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
         <link rel=\"stylesheet\" href=\"{url}/a.css\"><script src=\"{url}/a.js\"></script>\
         <p style=\"background: url({url}/a.png)\">本文<img src=\"{url}/b.png\"></p>\
         <iframe src=\"{url}/c\"></iframe>"
    );
    assert_eq!(mail(html.as_bytes())["mail"]["body"], "本文");
    let asked = elsewhere.accept().map(|(_, from)| from);
    assert_eq!(asked.unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
}

// Condition 7 of #746.
#[test]
fn a_broken_mail_is_said_to_be_and_its_reading_ends_as_any_other() {
    for bytes in [
        &MAILS[1][..600],
        b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1",
        b"PK\x03\x04\x00\x00",
        b"",
    ] {
        let contents = mail(bytes);
        assert!(contents["refused"].is_string(), "{contents}");
        let taken = run("--take-file", &["mail", GIB, "0", "30"], bytes);
        assert_eq!(taken.status.code(), Some(4), "{taken:?}");
    }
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
        for asked in ["--read-file", "--take-file"] {
            let read = run(asked, args, b"a");
            assert_eq!(read.status.code(), Some(1), "{asked} {args:?}");
            assert!(read.stdout.is_empty(), "{asked} {args:?}");
        }
    }
    // How long it has to take a file out is told as well.
    for args in [&["archive", GIB, "0"][..], &["archive", GIB, "0", "long"]] {
        let taken = run("--take-file", args, fixture!("folders.zip"));
        assert_eq!(taken.status.code(), Some(1), "{args:?}");
        assert!(taken.stdout.is_empty(), "{args:?}");
    }
}

// The app, which ends it once its time is over, may be gone by then.
#[test]
fn it_ends_by_itself_soon_after_the_time_it_has_to_take_a_file_out() {
    let started = Instant::now();
    let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .args(["--take-file", "archive", GIB, "0", "1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    // Its archive never comes to its end.
    let input = app.stdin.take();
    assert_eq!(app.wait().unwrap().code(), Some(1));
    drop(input);
    let took = started.elapsed();
    assert!(
        took >= Duration::from_secs(1) && took < Duration::from_secs(25),
        "{took:?}"
    );
}
