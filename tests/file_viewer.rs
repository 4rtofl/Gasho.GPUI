// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer (`src/ui/file_viewer/reader.rs`), to take one out of
//! it, or to draw the pages of one (`src/ui/file_viewer/pages.rs`): it reads its standard input and answers on its
//! standard output, and opens no window.

#![cfg(feature = "canary")]

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::time::{Duration, Instant};

use gasho_gpui::i18n::JAPANESE;
use serde_json::{Value, json};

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
    assert_eq!(String::from_utf8(taken.stderr).unwrap(), "viewer-archive-password");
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

// Conditions 1 and 5 of 4rtofl/Gasho.GPUI#729; what is read is tried in `src/ui/file_viewer/audio/tests.rs`.
#[test]
fn answers_the_part_asked_for_of_a_sound_and_that_a_broken_one_is_refused() {
    for tone in [
        &include_bytes!("fixtures/audio/tone.mp3")[..],
        include_bytes!("fixtures/audio/tone.wav"),
        include_bytes!("fixtures/audio/tone.m4a"),
        include_bytes!("fixtures/audio/tone.flac"),
    ] {
        for (part, bytes, answer) in [
            ("0", tone, r#"{"sound":{"rate":"#),
            ("1", tone, r#"{"samples":["#),
            ("0", &tone[..40], r#"{"refused":"viewer-sound-broken"}"#),
        ] {
            let read = read(&["audio", GIB, part], bytes);
            assert!(read.status.success(), "{read:?}");
            let said = String::from_utf8(read.stdout).unwrap();
            assert!(
                said.starts_with(answer),
                "{}",
                said.chars().take(80).collect::<String>()
            );
        }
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

/// A PDF of pages of these sizes (in points) and contents, with the font `F1`, which is not in it, as the objects `font`
/// (from the third on) give it.
fn pdf_with(font: &[String], pages: &[(u32, u32, String)]) -> Vec<u8> {
    let first = 3 + font.len();
    let kids: Vec<String> = (0..pages.len()).map(|k| format!("{} 0 R", first + 2 * k)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Count {} /Kids [{}] >>", pages.len(), kids.join(" ")),
    ];
    objects.extend_from_slice(font);
    for (k, (width, height, contents)) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Contents {} 0 R \
             /Resources << /Font << /F1 3 0 R >> >> >>",
            first + 2 * k + 1
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{contents}\nendstream",
            contents.len()
        ));
    }
    let mut file = "%PDF-1.7\n".to_owned();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (k, object) in objects.iter().enumerate() {
        table += &format!("{:010} 00000 n \n", file.len());
        file += &format!("{} 0 obj\n{object}\nendobj\n", k + 1);
    }
    let start = file.len();
    file += &format!(
        "{table}trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n",
        objects.len() + 1
    );
    file.into_bytes()
}

fn pdf(pages: &[(u32, u32, String)]) -> Vec<u8> {
    pdf_with(
        &["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into()],
        pages,
    )
}

/// A PDF of one page, whose dictionary has `entry` too.
fn pdf_that_says(entry: &str, width: u32, height: u32, contents: &str) -> Vec<u8> {
    let file = String::from_utf8(pdf(&[(width, height, contents.into())])).unwrap();
    // As long as what it takes the place of, for the rest of the file to be where its table says.
    let resources = "/Resources << /Font << /F1 3 0 R >> >>";
    assert!(entry.len() <= resources.len(), "{entry}");
    let entry = format!("{entry:0$}", resources.len());
    file.replace(resources, &entry).into_bytes()
}

/// The app, with a PDF open to have its pages drawn.
struct Drawer {
    app: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Drawer {
    /// The app given the PDF `file`, and what it answers of it.
    fn open(file: &[u8]) -> (Self, Value) {
        let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
            .args(["--read-file", "pdf", GIB])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = app.stdin.take().unwrap();
        writeln!(input, "{}", file.len()).unwrap();
        input.write_all(file).unwrap();
        let output = BufReader::new(app.stdout.take().unwrap());
        let mut drawer = Self {
            app,
            input: Some(input),
            output,
        };
        let opened = serde_json::from_slice(&drawer.answer()).unwrap();
        (drawer, opened)
    }

    fn answer(&mut self) -> Vec<u8> {
        let mut size = String::new();
        self.output.read_line(&mut size).unwrap();
        let mut answer = vec![0; size.trim_end().parse().unwrap()];
        self.output.read_exact(&mut answer).unwrap();
        answer
    }

    /// The part at `x` and `y` of the page `page` (from 0), `width` by `height`, at `scale`: the rows of its pixels.
    fn pixels(&mut self, page: usize, scale: f32, [x, y, width, height]: [u32; 4]) -> Vec<Vec<[u8; 4]>> {
        writeln!(self.input.as_mut().unwrap(), "{page} {scale} {x} {y} {width} {height}").unwrap();
        let pixels = self.answer();
        assert_eq!(pixels.len(), (width * height * 4) as usize);
        let pixels = pixels.as_chunks::<4>().0;
        assert!(pixels.iter().all(|pixel| pixel[3] == 255), "on white");
        pixels.chunks(width as usize).map(<[_]>::to_vec).collect()
    }

    /// How dark each of them is.
    fn draw(&mut self, page: usize, scale: f32, part: [u32; 4]) -> Vec<Vec<u8>> {
        self.pixels(page, scale, part)
            .iter()
            .map(|row| row.iter().map(|pixel| 255 - pixel[1]).collect())
            .collect()
    }

    /// Closes the file, which ends the app.
    fn close(mut self) {
        drop(self.input.take());
        assert!(self.app.wait().unwrap().success());
    }
}

// Conditions 1 and 2 of 4rtofl/Gasho.GPUI#708.
#[test]
fn the_pages_of_a_pdf_are_told_by_their_size_and_drawn_as_large_as_asked() {
    // A square of 10 points on each, its left edge at 10, 20 and 30 points and its top at 20 from the page's.
    let square = |k: u32| format!("0 g {} 170 10 10 re f", 10 * k);
    let file = pdf(&[(100, 200, square(1)), (300, 200, square(2)), (100, 200, square(3))]);
    let (mut drawer, opened) = Drawer::open(&file);
    let size = |width: f32| json!({"width": width, "height": 200.});
    assert_eq!(opened, json!({"Ok": [size(100.), size(300.), size(100.)]}));
    for (page, left) in [(2, 30), (0, 10), (1, 20)] {
        for scale in [1, 3] {
            let drawn = drawer.draw(page, scale as f32, [0, 0, 100 * scale, 200 * scale]);
            for (y, row) in drawn.iter().enumerate() {
                for (x, dark) in row.iter().enumerate() {
                    let on = |at: usize, from: u32| (from * scale..(from + 10) * scale).contains(&(at as u32));
                    let black = on(x, left) && on(y, 20);
                    assert!(
                        if black { *dark > 250 } else { *dark < 5 },
                        "{page} at {scale}: {x}, {y}: {dark}"
                    );
                }
            }
        }
    }
    // A part of a page alone.
    let part = drawer.draw(0, 3., [30, 60, 40, 2]);
    assert!(part.iter().all(|row| row[..30].iter().all(|dark| *dark > 250)));
    assert!(part.iter().all(|row| row[30..].iter().all(|dark| *dark < 5)));
    drawer.close();
}

#[test]
fn a_page_longer_than_14400_points_is_drawn_to_its_end() {
    let (mut drawer, opened) = Drawer::open(&pdf(&[(100, 20_000, "0 g 10 10 10 10 re f".into())]));
    assert_eq!(opened, json!({"Ok": [{"width": 100., "height": 20_000.}]}));
    let end = drawer.draw(0, 1., [0, 19_900, 100, 100]);
    assert!(end[85][15] > 250 && end[75][15] < 5 && end[95][15] < 5);
    drawer.close();
}

#[test]
fn a_page_whose_unit_is_more_than_a_point_is_as_large_as_it_says() {
    let of_unit = |unit: &str, height: u32| {
        let square = "0 g 10 10 10 10 re f";
        Drawer::open(&pdf_that_says(&format!("/UserUnit {unit}"), 100, height, square))
    };
    let (mut drawer, opened) = of_unit("2.5", 200);
    assert_eq!(opened, json!({"Ok": [{"width": 250., "height": 500.}]}));
    let drawn = drawer.draw(0, 1., [0, 0, 250, 500]);
    assert!(drawn[460][40] > 250 && drawn[440][40] < 5 && drawn[460][60] < 5);
    drawer.close();
    // None a page has.
    for none in ["0", "-1"] {
        let (drawer, opened) = of_unit(none, 200);
        assert_eq!(opened, json!({"Ok": [{"width": 100., "height": 200.}]}), "{none}");
        drawer.close();
    }
    // One of 288,000 points is all there, smaller: 100,000, and so the square 69 from its end.
    let (mut drawer, opened) = of_unit("20", 14_400);
    let side = |side: &str| opened["Ok"][0][side].as_f64().unwrap().round();
    assert_eq!((side("width"), side("height")), (694., 100_000.));
    let end = drawer.draw(0, 1., [0, 99_800, 200, 200]);
    assert!(end[100][100] > 250 && end[100][30] < 5 && end[30][100] < 5 && end[180][100] < 5);
    drawer.close();
}

#[test]
fn a_page_that_is_cropped_and_turned_is_drawn_so() {
    // 60 by 100 points are left of the page, with a square of 10 at 10 from their left and 25 from their top.
    for (turned, [width, height], [left, top]) in [
        (0, [60, 100], [10, 25]),
        (90, [100, 60], [65, 10]),
        (180, [60, 100], [40, 65]),
        (270, [100, 60], [25, 40]),
    ] {
        let entry = format!("/CropBox [20 30 80 130] /Rotate {turned}");
        let (mut drawer, opened) = Drawer::open(&pdf_that_says(&entry, 100, 200, "0 g 30 95 10 10 re f"));
        let size = json!({"width": width as f32, "height": height as f32});
        assert_eq!(opened, json!({"Ok": [size]}), "{turned}");
        let drawn = drawer.draw(0, 1., [0, 0, width, height]);
        for (y, row) in drawn.iter().enumerate() {
            for (x, dark) in row.iter().enumerate() {
                let black = (left..left + 10).contains(&x) && (top..top + 10).contains(&y);
                assert!(
                    if black { *dark > 250 } else { *dark < 5 },
                    "{turned}: {x}, {y}: {dark}"
                );
            }
        }
        drawer.close();
    }
}

#[test]
fn colors_and_pictures_are_drawn_as_the_window_takes_them() {
    let red = "1 0 0 rg 0 0 100 100 re f".to_owned();
    // Black and white, each 50 points wide.
    let picture = "100 0 0 100 0 0 cm BI /W 2 /H 1 /CS /G /BPC 8 /F /AHx ID 00FF> EI".to_owned();
    let (mut drawer, _) = Drawer::open(&pdf(&[(100, 100, red), (100, 100, picture)]));
    let blue_green_red = [0, 0, 255, 255];
    assert_eq!(drawer.pixels(0, 1., [0, 0, 100, 100])[50][50], blue_green_red);
    // What is scanned at a low resolution is no squares once enlarged.
    let row = &drawer.draw(1, 1., [0, 0, 100, 100])[50];
    assert!(row[5] > 250 && row[95] < 5, "{row:?}");
    let between = row.iter().filter(|dark| (30..225).contains(*dark)).count();
    assert!(between > 20, "{row:?}");
    drawer.close();
}

// Condition 3.
#[test]
fn a_page_of_a_pdf_of_500_is_drawn_without_the_others() {
    let pages: Vec<_> = (0..500)
        .map(|k| (100, 100, format!("0 g {} 0 1 100 re f", k % 100)))
        .collect();
    let (mut drawer, opened) = Drawer::open(&pdf(&pages));
    assert_eq!(opened["Ok"].as_array().unwrap().len(), 500);
    let last = drawer.draw(499, 1., [0, 0, 100, 100]);
    assert_eq!(last[50].iter().position(|dark| *dark > 250), Some(99));
    drawer.close();
}

// Conditions 4 and 5.
#[test]
fn a_pdf_that_does_not_open_is_told_why() {
    let broken = "ファイルを開けませんでした。PDF として読めません。壊れている可能性があります。";
    let locked = "パスワードが付いているので、開けません。";
    let unknown_lock = "この PDF の暗号化の方式には対応していないので、開けません。";
    let encrypted = |by: &str| {
        let file = String::from_utf8(pdf(&[(100, 100, String::new())])).unwrap();
        file.replace("/Root 1 0 R", &format!("/Root 1 0 R /Encrypt << /Filter /{by} >>"))
    };
    for (file, why) in [
        (&b""[..], "空のファイルです。"),
        (&b"%PDF-1.7\n%%EOF\n"[..], broken),
        (&b"PK\x03\x04\x00\x00"[..], broken),
        (&pdf(&[(100, 100, String::new())])[..150], broken),
        (&include_bytes!("fixtures/locked.pdf")[..], locked),
        (encrypted("Other").as_bytes(), unknown_lock),
        // Without what the encryption is.
        (encrypted("Standard").as_bytes(), broken),
    ] {
        let (drawer, opened) = Drawer::open(file);
        // Its id: the app knows the language of the screens.
        let id = opened["Err"].as_str().unwrap_or_else(|| panic!("{opened}"));
        assert_eq!(JAPANESE.text(id), why);
        drawer.close();
    }
}

/// Each of `texts`, encoded by `encoding`, on a page of its own in a font of the characters `ordering` that is not in the
/// PDF: how dark each pixel is.
fn drawn_without_font(ordering: &str, encoding: &str, texts: [&str; 3]) -> [Vec<u8>; 3] {
    drawn_as(ordering, encoding, "", texts)
}

/// The same, where the PDF tells which characters `texts` are: as many pairs of a code and a character as `characters`.
fn drawn_as(ordering: &str, encoding: &str, characters: &str, texts: [&str; 3]) -> [Vec<u8>; 3] {
    let count = characters.split_whitespace().count() / 2;
    let characters = format!(
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /Told def /CMapType 2 def\n\
         1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
         {count} beginbfchar {characters} endbfchar endcmap end end"
    );
    let told = if count > 0 { "/ToUnicode 6 0 R" } else { "" };
    let font = [
        format!(
            "<< /Type /Font /Subtype /Type0 /BaseFont /MS-Mincho /Encoding /{encoding} {told} \
             /DescendantFonts [4 0 R] >>"
        ),
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /MS-Mincho /DW 1000 /FontDescriptor 5 0 R \
             /CIDSystemInfo << /Registry (Adobe) /Ordering ({ordering}) /Supplement 2 >> >>"
        ),
        "<< /Type /FontDescriptor /FontName /MS-Mincho /Flags 4 /FontBBox [0 -137 1000 859] /ItalicAngle 0 \
         /Ascent 859 /Descent -137 /CapHeight 709 /StemV 80 >>"
            .to_owned(),
        format!("<< /Length {} >>\nstream\n{characters}\nendstream", characters.len()),
    ];
    let pages = texts.map(|text| (50, 50, format!("BT /F1 40 Tf 5 10 Td <{text}> Tj ET")));
    let (mut drawer, _) = Drawer::open(&pdf_with(&font, &pages));
    let drawn = [0, 1, 2].map(|page| drawer.draw(page, 2., [0, 0, 100, 100]).concat());
    drawer.close();
    drawn
}

/// How many of the pixels are dark.
fn dark(drawn: &[u8]) -> usize {
    drawn.iter().filter(|dark| **dark > 128).count()
}

// Condition 8: the font is not one the machine has, but the app's own.
#[test]
fn japanese_whose_font_is_not_in_the_pdf_is_drawn() {
    // 日, 本 and 語.
    let [sun, book, word] = drawn_without_font("Japan1", "90ms-RKSJ-H", ["93FA", "967B", "8CEA"]);
    for ink in [&sun, &book, &word] {
        assert!((300..5000).contains(&dark(ink)), "{} dark pixels of 10000", dark(ink));
    }
    // Not the same box in place of each.
    assert!(sun != book && book != word && word != sun);
    assert!(
        drawn_without_font("Japan1", "UniJIS-UTF16-H", ["65E5", "672C", "8A9E"]) == [sun, book, word],
        "whatever its encoding"
    );
}

// Rather than another character in place of each, as if the text had it.
#[test]
fn a_character_the_font_of_the_app_has_not_is_a_square() {
    // 한, 글 and □.
    let [first, second, square] = drawn_without_font("Korea1", "UniKS-UTF16-H", ["D55C", "AE00", "25A1"]);
    assert!(dark(&square) > 100, "{} dark pixels of 10000", dark(&square));
    assert!(first == square && second == square);
    // But ≒, which Japanese is written with, is as ≈. Then □ and a space.
    let [about, square, space] = drawn_without_font("Japan1", "90ms-RKSJ-H", ["81E0", "81A0", "8140"]);
    assert!(dark(&about) > 100 && dark(&square) > 100 && dark(&space) == 0);
    assert!(about != square);
}

#[test]
fn a_mark_that_is_not_seen_is_no_square() {
    // What tells that the text goes to the right and what joins two words; what fills the place of a letter of Hangul
    // and what tells that Arabic follows. Then 日.
    for [first, second] in [["200E", "2060"], ["3164", "061C"]] {
        let characters = format!("<0001> <{first}> <0002> <{second}> <0003> <65E5>");
        let [first, second, sun] = drawn_as("Identity", "Identity-H", &characters, ["0001", "0002", "0003"]);
        assert_eq!((dark(&first), dark(&second)), (0, 0), "{characters}");
        assert!(dark(&sun) > 300, "{} dark pixels of 10000", dark(&sun));
    }
}
