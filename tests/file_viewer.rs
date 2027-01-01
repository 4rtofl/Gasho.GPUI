// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer (`src/ui/file_viewer/reader.rs`), to take one out of
//! it, or to draw the pages of one (`src/ui/file_viewer/pages.rs`): it reads its standard input and answers on its
//! standard output, and opens no window.

#![cfg(feature = "canary")]

use std::io::{BufRead, BufReader, Cursor, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::time::{Duration, Instant};

use gasho_gpui::i18n::JAPANESE;
use serde_json::{Value, json};

const GIB: &str = "1073741824";

fn read(args: &[&str], bytes: &[u8]) -> Output {
    read_in(Path::new("."), args, bytes)
}

/// [`read`], started in `folder`.
fn read_in(folder: &Path, args: &[&str], bytes: &[u8]) -> Output {
    run_in(folder, "--read-file", args, bytes)
}

fn run(asked: &str, args: &[&str], bytes: &[u8]) -> Output {
    run_in(Path::new("."), asked, args, bytes)
}

fn run_in(folder: &Path, asked: &str, args: &[&str], bytes: &[u8]) -> Output {
    let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .current_dir(folder)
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

/// The app, started to read `video` as the app that shows it does, a message at a time (`video/messages.rs`).
struct Player {
    app: Child,
    video: &'static [u8],
}

impl Player {
    fn start(video: &'static [u8]) -> Self {
        let app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
            .args(["--read-file", "video", GIB, &video.len().to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self { app, video }
    }

    fn ask(&mut self, message: &Value, bytes: &[u8]) {
        let json = message.to_string();
        let mut input = self.app.stdin.as_ref().unwrap();
        for length in [json.len(), bytes.len()] {
            input.write_all(&(length as u32).to_be_bytes()).unwrap();
        }
        input.write_all(json.as_bytes()).unwrap();
        input.write_all(bytes).unwrap();
    }

    /// Its next answer and the bytes that go with it, once it has those of the file it asks for before.
    fn answer(&mut self) -> (Value, Vec<u8>) {
        loop {
            let output = self.app.stdout.as_mut().unwrap();
            let [json, bytes] = [(); 2].map(|()| {
                let mut length = [0; 4];
                output.read_exact(&mut length).unwrap();
                vec![0; u32::from_be_bytes(length) as usize]
            });
            let [json, bytes] = [json, bytes].map(|mut part| {
                output.read_exact(&mut part).unwrap();
                part
            });
            let answer: Value = serde_json::from_slice(&json).unwrap();
            let Some(asked) = answer.get("read") else {
                return (answer, bytes);
            };
            let [from, length] = ["from", "length"].map(|key| asked[key].as_u64().unwrap() as usize);
            let part = &self.video[from..from + length];
            self.ask(&json!("bytes"), part);
        }
    }

    /// The Viewer closes: it ends by itself.
    fn close(mut self) {
        drop(self.app.stdin.take());
        assert!(self.app.wait().unwrap().success());
    }
}

// Conditions 1, 2 and 6 of 4rtofl/Gasho.GPUI#742; what is read is tried in `src/ui/file_viewer/video/tests.rs`.
#[test]
fn answers_the_pictures_and_the_sound_asked_for_of_a_video_and_that_a_broken_one_is_refused() {
    let webm = include_bytes!("fixtures/video/opus.webm");
    for video in [&webm[..], include_bytes!("fixtures/video/colors.mp4")] {
        let mut player = Player::start(video);
        let (facts, _) = player.answer();
        // Where nothing decodes H.264, which is then said.
        if video.len() != webm.len() && !cfg!(target_os = "macos") && facts.get("refused").is_some() {
            assert!(facts["refused"]["id"].as_str().unwrap().contains("h264"), "{facts}");
            player.close();
            continue;
        }
        assert_eq!(facts["facts"]["rate"], 48_000, "{facts}");
        for (go_to, at) in [(json!(1.5), 1.5), (json!(null), 1.6)] {
            player.ask(
                &json!({"picture": {"goTo": go_to, "late": 0., "within": [160, 120]}}),
                &[],
            );
            let (shown, planes) = player.answer();
            let told = shown["picture"]["at"].as_f64().unwrap();
            assert!((told - at).abs() < 0.01, "{shown}");
            assert_eq!(planes.len(), 160 * 120 * 3 / 2, "{shown}");
        }
        player.ask(&json!({"sound": 0}), &[]);
        let (answer, sound) = player.answer();
        assert_eq!(answer, "sound");
        assert_eq!(sound.len(), 65_536 * 4);
        assert!(sound.iter().any(|&byte| byte != 0));
        player.close();
    }

    let mut player = Player::start(&webm[..60]);
    let (answer, _) = player.answer();
    assert!(answer["refused"]["id"].is_string(), "{answer}");
    player.close();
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

/// What `text`, a Mermaid's, is read into: its text as it was, with the picture it says or with why there is none.
fn mermaid(text: &str) -> Value {
    let read = read(&["mermaid", GIB, "0"], text.as_bytes());
    assert!(read.status.success(), "{read:?}");
    let answer: Value = serde_json::from_slice(&read.stdout).unwrap();
    let kept = answer["mermaid"]["text"]
        .as_str()
        .or(answer["onlyText"]["text"].as_str());
    assert_eq!(kept, Some(text));
    answer
}

// The conditions of 4rtofl/Gasho.GPUI#740, tried in the window in `src/ui/file_viewer/tests.rs`. Condition 1.
#[test]
fn answers_the_picture_a_flowchart_and_a_sequence_diagram_say() {
    for text in [
        "flowchart TD\n  A[受け付ける] --> B{在庫はある？}\n  B -->|はい| C[送る]\n  B -->|いいえ| D[断る]\n",
        "graph LR; A-->B; B-->C",
        "sequenceDiagram\n  participant U as 利用者\n  U->>+S: 送る\n  Note over U,S: 待つ\n  S-->>-U: 返す\n",
        // As they are often written: with a theme, a title, groups, colors, links, lines broken and symbols.
        "%%{init: {\"theme\": \"forest\"}}%%\nflowchart LR\n  A --> B\n",
        "---\ntitle: 流れ\n---\nflowchart LR\n  subgraph G [組]\n    A(開始) -.-> B([終わり])\n  end\n  B ==> C[(DB)]\n",
        "flowchart TD\n  A[\"1 行目<br/>2 行目\"] --> B\n  style A fill:#f9f,stroke:#333\n  classDef x fill:#fff\n  class B x\n",
        "flowchart TD\n  A[\"完了 ✅\"] --> B\n  click B \"https://example.com\"\n",
        // Saved by an editor that begins a file with a byte order mark.
        "\u{feff}flowchart TD\n  A --> B\n",
        "\u{feff}sequenceDiagram\n  A->>B: 送る\n",
        // Laid out or drawn in a way there is none of here: as any other.
        "---\nconfig:\n  layout: dagre\n---\nflowchart TD\n  A --> B\n",
        "---\nconfig:\n  layout: elk\n  look: handDrawn\n---\nflowchart TD\n  A --> B\n",
        "%%{init: {\"look\": \"handDrawn\"}}%%\nsequenceDiagram\n  A->>B: 送る\n",
        "sequenceDiagram\n  autonumber\n  loop 毎分\n    A->>B: 見る\n  end\n  alt ある\n    B-->>A: 返す\n  else ない\n    B--xA: 断る\n  end\n",
    ] {
        let answer = mermaid(text);
        let drawn = &answer["mermaid"];
        let svg = drawn["svg"].as_str().unwrap_or_else(|| panic!("{text}: {answer}"));
        assert!(svg.starts_with("<svg") && svg.contains("<path"), "{text}");
        assert!(
            !svg.contains("<text"),
            "its letters are shapes, which need no font: {text}"
        );
        for side in ["width", "height"] {
            assert!(drawn[side].as_f64().is_some_and(|side| side > 10.), "{text}: {side}");
        }
    }
}

// The letters are light on every ground: a light one a sequence diagram asks for is made a tint of the dark.
#[test]
fn the_ground_of_some_messages_or_actors_leaves_what_is_over_it_readable() {
    for (color, painted, light) in [
        ("rgb(240, 248, 255)", "#f0f8ff", true),
        ("Aqua", "#00ffff", true),
        ("rgb(0, 40, 80)", "#002850", false),
    ] {
        for text in [
            format!("sequenceDiagram\n  rect {color}\n    A->>B: 送る\n  end\n"),
            format!("sequenceDiagram\n  box {color} 組\n    participant A\n  end\n  A->>B: 送る\n"),
        ] {
            let answer = mermaid(&text);
            let svg = answer["mermaid"]["svg"]
                .as_str()
                .unwrap_or_else(|| panic!("{text}: {answer}"));
            let ground = svg.split('<').find(|tag| tag.contains(painted));
            let ground = ground.unwrap_or_else(|| panic!("{text}: {svg}"));
            assert_eq!(ground.contains("fill-opacity='0.2'"), light, "{text}: {ground}");
        }
    }
}

// Several of those tints in one another are light all the same.
#[test]
fn the_letters_over_tints_in_one_another_are_dark() {
    let (open, close) = ("  rect rgb(255, 255, 255)\n".repeat(3), "  end\n".repeat(3));
    let answer = mermaid(&format!(
        "sequenceDiagram\n{open}    A->>B: 送る\n    B->>A: 返す\n{close}"
    ));
    let svg = answer["mermaid"]["svg"].as_str().unwrap_or_else(|| panic!("{answer}"));
    assert_eq!(svg.matches("#0f172a").count(), 2, "those of the messages: {svg}");
}

// So are those of a flowchart, but over a light ground, whichever part it is of.
#[test]
fn the_letters_over_a_light_part_of_a_flowchart_are_dark() {
    const LIGHT: &str = "#fafafa";
    const DARK: &str = "#0f172a";
    for (styles, dark) in [
        ("style A fill:#fff", true),
        ("style A fill:#ffffffcc", true),
        ("style A fill:#e1f5fe,fill-opacity:0.8", true),
        ("style A fill:#ffffff33", false),
        ("style A fill:#000000cc", false),
        ("style G fill:#e1f5fe\n  style A fill:none", true),
    ] {
        for label in ["受付", "**受付**と確認"] {
            let answer = mermaid(&format!(
                "flowchart TD\n  subgraph G [\" \"]\n    A[\"`{label}`\"]\n  end\n  {styles}\n"
            ));
            let svg = answer["mermaid"]["svg"]
                .as_str()
                .unwrap_or_else(|| panic!("{styles}: {answer}"));
            assert_eq!(svg.contains(DARK), dark, "{styles}: {label}: {svg}");
            assert_eq!(svg.contains(LIGHT), !dark, "{styles}: {label}: {svg}");
        }
    }
    // Those in a color of its own stay in it.
    let answer = mermaid("flowchart TD\n  A[受付]\n  style A fill:#ffffffcc,color:#c00000\n");
    let svg = answer["mermaid"]["svg"].as_str().unwrap_or_else(|| panic!("{answer}"));
    assert!(svg.contains("#c00000") && !svg.contains(DARK), "{svg}");
}

// Condition 3.
#[test]
fn answers_why_a_text_is_no_picture() {
    let edges: String = (0..5001).map(|i| format!("  A{i} --> A{}\n", i + 1)).collect();
    let edges = format!("flowchart TD\n{edges}");
    // 30000 × 30000 in some 70 bytes: the window would hold all of it to paint it.
    let picture = "iVBORw0KGgoAAAANSUhEUgAAdTAAAHUwCAAAAABDTKdmAAAACElEQVR4nAMAAAAAAUgGidIAAAAASUVORK5CYII=";
    let picture =
        format!("flowchart TD\n  A@{{ img: \"data:image/png;base64,{picture}\", label: \"a\", w: 60, h: 60 }}\n");
    for (text, why) in [
        (&*edges, json!("diagramTooLarge")),
        (&*picture, json!("diagramTooLarge")),
        (
            "erDiagram\n  A ||--o{ B : has\n",
            json!({"otherDiagram": {"kind": "erDiagram"}}),
        ),
        (
            "---\ntitle: 流れ\n---\n%%{init: {\n  \"theme\": \"dark\"\n}}%%\n%% 状態\nstateDiagram-v2\n  a --> b\n",
            json!({"otherDiagram": {"kind": "stateDiagram-v2"}}),
        ),
        (
            "pie\n  \"a\" : 1\n  \"b\" : 2\n",
            json!({"otherDiagram": {"kind": "pie"}}),
        ),
        (
            "flowchart TD\n  A --> B\n  B --> --> C\n  C --> D\n",
            json!({"brokenMermaid": {"line": 3}}),
        ),
        (
            "sequenceDiagram\n  A->>B: 送る\n  loop 毎分\n    B->>A: 返す\n",
            json!({"brokenMermaid": {"line": 3}}),
        ),
        ("買い物の一覧\n- 卵\n", json!("noDiagramKind")),
    ] {
        assert_eq!(mermaid(text)["onlyText"]["why"], why, "{text}");
    }
    for (bytes, answer) in [
        (&b""[..], r#"{"text":""}"#),
        ("\u{feff}\n".as_bytes(), "{\"text\":\"\u{feff}\\n\"}"),
        (&b"\x82\xb1"[..], r#""unknown""#),
    ] {
        let read = read(&["mermaid", GIB, "0"], bytes);
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

// Condition 6: whatever its size, the process ends before the app gives it up, in 30 seconds. It has the picture by then,
// or says that there is too much of it, or ends for the memory it takes, of which the app says so.
#[test]
fn a_very_large_diagram_is_answered_in_time() {
    // As many arrows as are read, each to somewhere else.
    let flow: String = (0..4900)
        .map(|i| format!("  N{}[項目 {i}] --> N{}\n", i % 1000, i * 7 % 997))
        .collect();
    let messages: String = (0..)
        .map(|i| format!("  A{}->>A{}: 確認 {i}\n", i % 20, i * 7 % 19))
        .take(20_000)
        .collect();
    for text in [format!("flowchart TD\n{flow}"), format!("sequenceDiagram\n{messages}")] {
        assert!(text.len() < 1024 * 1024, "a text of this size is read");
        let kind = text.lines().next().unwrap();
        let started = Instant::now();
        let read = read(&["mermaid", GIB, "0"], text.as_bytes());
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "{kind}: {:?}",
            started.elapsed()
        );
        if !read.status.success() {
            let said = String::from_utf8_lossy(&read.stderr);
            assert!(said.contains("memory allocation of"), "{kind}: {read:?}");
            continue;
        }
        let answer: Value = serde_json::from_slice(&read.stdout).unwrap();
        if let Some(why) = answer["onlyText"]["why"].as_str() {
            assert!(matches!(why, "diagramTooLarge" | "diagramTooLong"), "{kind}: {why}");
        } else {
            assert!(answer["mermaid"]["svg"].is_string(), "{kind}");
        }
    }
}

#[test]
fn answers_the_cells_of_a_notebook() {
    let text = r#"{"cells":[{"cell_type":"code","execution_count":3,"source":"1","outputs":[]}]}"#;
    let read = read(&["notebook", GIB, "0"], text.as_bytes());
    assert!(read.status.success(), "{read:?}");
    let answer: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
    assert_eq!(
        answer,
        serde_json::json!({"notebook": {
            "text": text,
            "language": "text",
            "cells": [{"kind": {"code": {"number": 3}}, "source": "1", "outputs": []}],
            "leftOut": 0,
        }})
    );
}

#[test]
fn answers_a_font_in_each_format_and_the_text_typed_after_it_and_why_another_is_refused() {
    for file in [
        &include_bytes!("fixtures/font/sample.ttf")[..],
        include_bytes!("fixtures/font/sample.otf"),
        include_bytes!("fixtures/font/sample.woff2"),
    ] {
        for (typed, lines) in [("", 5), ("B漢", 1)] {
            let read = read(
                &["font", GIB, &typed.len().to_string()],
                &[file, typed.as_bytes()].concat(),
            );
            assert!(read.status.success(), "{read:?}");
            let answer: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
            assert_eq!(answer["font"]["name"], "ガショー見本 Bold");
            assert_eq!(answer["font"]["english"], "Gasho Sample Bold");
            assert_eq!(answer["font"]["specimen"]["lines"].as_array().unwrap().len(), lines);
        }
        let read = read(&["font", GIB, "0"], &file[..file.len() / 2]);
        assert!(read.status.success(), "{read:?}");
        assert!(
            String::from_utf8(read.stdout)
                .unwrap()
                .starts_with(r#"{"refused":"viewer-font-"#)
        );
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

// 完了の条件 6 of 4rtofl/Gasho.GPUI#748, on a database an app left in WAL mode, beside which SQLite makes files of its
// own once it opens it by its path.
#[test]
fn answers_the_tables_of_a_database_and_leaves_it_and_its_folder_as_they_were() {
    let folder = std::env::temp_dir().join(format!("gasho-database-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("app.db");
    let db = rusqlite::Connection::open(&file).unwrap();
    db.execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE t (v TEXT); INSERT INTO t VALUES ('hello');")
        .unwrap();
    db.close().unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let modified = std::fs::metadata(&file).unwrap().modified().unwrap();

    for (part, answer) in [
        (
            "0",
            r#"{"tables":{"tables":[{"name":"t","rows":1,"broken":false,"columns":[{"name":"v","kind":"TEXT"}]}],"wal":true}}"#,
        ),
        (
            "1",
            "{\"rows\":{\"headed\":false,\"rows\":[\"\u{7f}hello\"],\"widths\":[229],\"merged\":[],\"cut\":false,\
             \"cutInRow\":false}}",
        ),
    ] {
        let read = read_in(&folder, &["sqlite", GIB, part], &bytes);
        assert!(read.status.success(), "{read:?}");
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }

    let files: Vec<_> = (std::fs::read_dir(&folder).unwrap())
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(files, ["app.db"], "no -wal, -shm nor -journal");
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), modified);
    std::fs::remove_dir_all(&folder).unwrap();
}

// 完了の条件 7 and 8 of 4rtofl/Gasho.GPUI#748.
#[test]
fn answers_why_a_database_is_refused() {
    let header = b"SQLite format 3\0";
    let mut broken = vec![0xff; 8192];
    broken[..header.len()].copy_from_slice(header);
    for bytes in [vec![0xa5; 8192], header.to_vec(), broken] {
        let read = read(&["sqlite", GIB, "0"], &bytes);
        assert!(read.status.success(), "{read:?}");
        assert!(String::from_utf8(read.stdout).unwrap().starts_with(r#"{"refused":""#));
    }
}

#[test]
fn a_file_that_takes_more_memory_than_it_may_ends_the_process() {
    let text = vec![b'a'; 8 * 1024 * 1024];
    let read = read(&["text", "4194304", "0"], &text);
    assert!(!read.status.success(), "{:?}", read.status);
    assert!(read.stdout.len() < text.len());
}

// 4rtofl/Gasho.GPUI#732, condition 5: the largest model there is to be, whose triangles have no corner in common.
#[test]
fn answers_a_model_of_a_million_triangles_within_the_memory_and_the_answer_it_may() {
    let mut stl = vec![0; 80];
    stl.extend(1_000_000u32.to_le_bytes());
    for at in 0..1_000_000 {
        let (x, y) = ((at % 1000) as f32, (at / 1000) as f32);
        let corners = [[x, y, 0.], [x + 0.5, y, 0.], [x, y + 0.5, 1.]];
        stl.extend([0; 12]);
        stl.extend(corners.iter().flatten().flat_map(|side| side.to_le_bytes()));
        stl.extend([0; 2]);
    }
    let read = read(&["stl", GIB, "0"], &stl);
    assert!(read.status.success(), "{:?}", read.status);
    let answer: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
    let model = &answer["model"];
    // Each of its 3,000,000 corners and of its triangles is 12 bytes, 16 as base64.
    for (list, count) in [("points", 3_000_000), ("triangles", 1_000_000)] {
        assert_eq!(model[list].as_str().map(str::len), Some(count * 16), "{list}");
    }
    // What is taken of it (`MAX_ANSWER`).
    assert!(read.stdout.len() <= 64 * 1024 * 1024, "{}", read.stdout.len());
}

// #732, condition 6.
#[test]
fn answers_why_a_broken_model_is_not_read() {
    for format in ["stl", "glb"] {
        let read = read(&[format, GIB, "0"], b"glTF");
        assert!(read.status.success(), "{read:?}");
        assert_eq!(String::from_utf8(read.stdout).unwrap(), r#"{"declined":"broken"}"#);
    }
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

/// The app, with a file open to have its pages drawn.
struct Drawer {
    app: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Drawer {
    /// The app given the PDF `file`, and what it answers of it.
    fn open(file: &[u8]) -> (Self, Value) {
        Self::open_as("pdf", file)
    }

    fn open_as(format: &str, file: &[u8]) -> (Self, Value) {
        let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
            .args(["--read-file", format, GIB])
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

// Condition 1 of 4rtofl/Gasho.GPUI#726.
#[test]
fn what_is_in_a_docx_is_drawn_on_pages_in_its_order() {
    let (mut drawer, opened) = Drawer::open_as("docx", include_bytes!("fixtures/word/report.docx"));
    let letter = json!({"width": 612., "height": 792.});
    assert_eq!(opened, json!({"Made": [letter, letter]}));
    let made = drawer.answer();
    let first = drawer.pixels(0, 2., [0, 0, 1224, 1584]);
    // Each is in a color of its own, given by its blue, green and red: the rows from the first it is on to the last.
    let rows = |what: &str, color: [u8; 3]| {
        let on = |row: &Vec<[u8; 4]>| {
            row.iter()
                .any(|pixel| pixel.iter().zip(color).all(|(is, its)| is.abs_diff(its) < 40))
        };
        let from = first.iter().position(on).unwrap_or_else(|| panic!("no {what}"));
        (what.to_owned(), from, first.iter().rposition(on).unwrap())
    };
    let drawn = [
        rows("heading", [0, 0, 255]),
        rows("list", [255, 0, 0]),
        rows("table", [0, 192, 0]),
        rows("picture", [255, 0, 255]),
    ];
    assert!(
        drawn.is_sorted_by(|above, below| above.2 < below.1),
        "one under the other: {drawn:?}"
    );
    let second = drawer.draw(1, 1., [0, 0, 612, 792]);
    assert!(second.concat().iter().any(|dark| *dark > 128), "the second page");
    drawer.close();
    // Another process is given what the first made of it.
    let (mut drawer, opened) = Drawer::open_as("docx", &made);
    assert_eq!(opened, json!({"Ok": [letter, letter]}));
    assert!(drawer.draw(1, 1., [0, 0, 612, 792]) == second, "the same page");
    drawer.close();
}

// As Word on the web can save one.
#[test]
fn a_docx_with_numbers_in_the_names_of_its_parts_is_the_same() {
    let file = include_bytes!("fixtures/word/report.docx");
    let with_numbers = |parts: &[&str]| {
        let mut file = zip::ZipArchive::new(Cursor::new(&file[..])).unwrap();
        let mut numbered = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for at in 0..file.len() {
            let part = file.by_index_raw(at).unwrap();
            let mut name = part.name().unwrap().into_owned();
            for own in parts {
                name = name.replace(own, &own.replace('.', "2."));
            }
            numbered.raw_copy_file_rename(part, name).unwrap();
        }
        // One that is there under both names.
        for name in ["word/comments.xml", "word/comments2.xml"] {
            numbered
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            let none = r#"<w:comments xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"/>"#;
            numbered.write_all(none.as_bytes()).unwrap();
        }
        numbered.finish().unwrap().into_inner()
    };
    let numbered = with_numbers(&["document.xml", "styles.xml", "numbering.xml", "settings.xml"]);
    let some = with_numbers(&["styles.xml", "numbering.xml"]);
    let [page, same, too] = [&file[..], &numbered, &some].map(|file| {
        let (mut drawer, opened) = Drawer::open_as("docx", file);
        assert_eq!(opened["Made"].as_array().map(Vec::len), Some(2), "{opened}");
        drawer.answer();
        let page = drawer.pixels(0, 1., [0, 0, 612, 792]);
        drawer.close();
        page
    });
    assert!(page == same);
    assert!(page == too);
}

// Conditions 2 and 6. On a machine that has no Japanese font, as Linux in CI, a docx is drawn in the app's own.
#[test]
fn japanese_and_a_table_are_drawn_of_a_docx_and_of_a_doc() {
    for (format, file) in [
        ("docx", &include_bytes!("fixtures/word/plain.docx")[..]),
        ("doc", &include_bytes!("fixtures/word/plain.doc")[..]),
    ] {
        let (mut drawer, opened) = Drawer::open_as(format, file);
        assert_eq!(opened["Made"].as_array().map(Vec::len), Some(1), "{format}: {opened}");
        drawer.answer();
        let page = drawer.draw(0, 2., [0, 0, 1190, 1584]);
        drawer.close();
        // 日, 本 and 中, each on a line of its own, then the table.
        let lines: Vec<&[Vec<u8>]> = page
            .split(|row| row.iter().all(|dark| *dark <= 64))
            .filter(|line| !line.is_empty())
            .collect();
        let [sun, book, middle, table, ..] = &lines[..] else {
            panic!("{format}: {} lines", lines.len());
        };
        // How dark each column of a line is. A box in place of each character would be as dark, column by column.
        let columns = |line: &[Vec<u8>]| -> Vec<u32> {
            (0..1190)
                .map(|x| line.iter().map(|row| u32::from(row[x])).sum())
                .collect()
        };
        let differ = |one: &[Vec<u8>], other: &[Vec<u8>]| {
            let (one, other) = (columns(one), columns(other));
            let apart: u32 = one.iter().zip(&other).map(|(a, b)| a.abs_diff(*b)).sum();
            apart * 5 > one.iter().sum::<u32>().max(other.iter().sum())
        };
        assert!(
            differ(sun, book) && differ(book, middle) && differ(middle, sun),
            "{format}: the same in place of each"
        );
        // The lines over, between and under the two rows of the table, 432 points wide.
        let across: Vec<bool> = table
            .iter()
            .map(|row| row.iter().filter(|dark| **dark > 64).count() > 800)
            .collect();
        let lines = across.chunk_by(|a, b| a == b).filter(|rows| rows[0]).count();
        assert_eq!(lines, 3, "{format}");
    }
}

// Linux has none of Word's fonts of symbols, and Windows not all of them without Office: a letter would be drawn for
// each. macOS has a Symbol of its own, in which docxide-pdf finds few of Word's.
#[test]
fn a_symbol_and_a_bullet_of_a_docx_are_drawn_on_every_machine() {
    let drawn = |[font, bullet]: [&str; 2], paragraph: &str| {
        let namespace = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;
        let body = format!("<w:document {namespace}><w:body><w:p>{paragraph}</w:p></w:body></w:document>");
        let list = format!(
            r#"<w:numbering {namespace}><w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/>
            <w:numFmt w:val="bullet"/><w:lvlText w:val="&#x{bullet};"/><w:rPr><w:rFonts w:ascii="{font}"
            w:hAnsi="{font}"/><w:sz w:val="80"/></w:rPr></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId
            w:val="0"/></w:num></w:numbering>"#
        );
        let mut file = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, part) in [("word/document.xml", body), ("word/numbering.xml", list)] {
            file.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            file.write_all(part.as_bytes()).unwrap();
        }
        let (mut drawer, opened) = Drawer::open_as("docx", &file.finish().unwrap().into_inner());
        assert_eq!(opened["Made"].as_array().map(Vec::len), Some(1), "{opened}");
        drawer.answer();
        let page = drawer.draw(0, 2., [0, 0, 1000, 1000]).concat();
        drawer.close();
        page
    };
    let run = |fonts: &str, said: &str| {
        drawn(
            ["Symbol", "F0B7"],
            &format!(r#"<w:r><w:rPr>{fonts}<w:sz w:val="80"/></w:rPr>{said}</w:r>"#),
        )
    };
    let symbol = |font: &str, place: &str| run("", &format!(r#"<w:sym w:font="{font}" w:char="{place}"/>"#));
    let letter = |letter: &str| {
        let none = r#"<w:rFonts w:ascii="No Such Font" w:hAnsi="No Such Font"/>"#;
        run(none, &format!("<w:t>{letter}</w:t>"))
    };
    // ●, ☑, ✓, α and →. The app's font has a square for what is at the place after each: a bell, a pair of scissors and a
    // part of a tall bracket.
    for (font, place, square, its_letter) in [
        ("Wingdings", "F06C", "F025", "l"),
        ("Wingdings 2", "F052", "F025", "R"),
        ("Wingdings", "F0FC", "F025", "ü"),
        ("Symbol", "F061", "F0E9", "a"),
        ("Symbol", "F0AE", "F0E9", "®"),
    ] {
        let drawn = symbol(font, place);
        assert!(dark(&drawn) > 200, "{} dark pixels for {place} of {font}", dark(&drawn));
        assert!(drawn != letter(its_letter), "{its_letter} for {place} of {font}");
        assert!(drawn != symbol(font, square), "a square for {place} of {font}");
    }
    let listed = |bullet: [&str; 2]| {
        drawn(
            bullet,
            r#"<w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>.</w:t></w:r>"#,
        )
    };
    // ● and •. An l has less than 500, 40 points large.
    for (font, place, square, least) in [("Wingdings", "F06C", "F025", 1200), ("Symbol", "F0B7", "F0E9", 200)] {
        let bullet = listed([font, place]);
        assert!(
            dark(&bullet) > least,
            "{} dark pixels for {place} of {font}",
            dark(&bullet)
        );
        assert!(bullet != listed([font, square]), "a square for {place} of {font}");
    }
}

// Conditions 3 and 4.
#[test]
fn a_word_file_that_does_not_open_is_told_why() {
    let broken = "ファイルを開けませんでした。Word のファイルとして読めません。壊れているか、別の形式のファイルの可能性があります。";
    let empty = "空のファイルです。";
    let locked = "パスワードが付いているので、開けません。";
    let word_95 = "ファイルを開けませんでした。Word 95 で作られた日本語などのファイルは、文字を読み取れません。";
    let docx = include_bytes!("fixtures/word/plain.docx");
    let doc = include_bytes!("fixtures/word/plain.doc");
    let locked_docx = include_bytes!("fixtures/word/locked.docx");
    let at = |part: &[u8]| doc.windows(part.len()).position(|bytes| bytes == part).unwrap();
    // What tells how the text is written is under a name Word does not look for.
    let mut without_table = doc.to_vec();
    without_table[at(b"1\0T\0a\0b\0l\0e\0")] = b'2';
    // The version of the format, after what tells that it is of Word.
    let mut of_word_95 = doc.to_vec();
    of_word_95[at(b"\xEC\xA5\x01\x01") + 2..][..2].copy_from_slice(&[0x68, 0]);
    // Of Word 2, with what tells that it has a password.
    let mut locked_of_word_2 = vec![b' '; 512];
    locked_of_word_2[..12].copy_from_slice(b"\xDB\xA5\x2D\0\0\0\x09\x04\0\0\0\x01");
    let files: [(&str, &[u8], &str); 16] = [
        ("docx", locked_docx, locked),
        ("doc", include_bytes!("fixtures/word/locked.doc"), locked),
        ("docx", b"", empty),
        ("docx", b"PK\x03\x04\x00\x00", broken),
        ("docx", &docx[..docx.len() / 2], broken),
        // The one named as the other.
        ("docx", doc, broken),
        ("doc", docx, broken),
        ("doc", b"", empty),
        ("doc", &doc[..1024], broken),
        ("doc", locked_docx, locked),
        // It ends after its text, and before what tells how that is written: a character would come out as two others.
        ("doc", &doc[..15_000], broken),
        ("doc", &doc[..18_000], broken),
        ("doc", &without_table, broken),
        ("doc", &of_word_95, word_95),
        ("doc", &of_word_95[..18_000], broken),
        ("doc", &locked_of_word_2, locked),
    ];
    for (format, file, why) in files {
        let (drawer, opened) = Drawer::open_as(format, file);
        let id = opened["Err"].as_str().unwrap_or_else(|| panic!("{opened}"));
        assert_eq!(JAPANESE.text(id), why, "{format} of {} bytes", file.len());
        drawer.close();
    }
}

// Conditions 1 and 7 of 4rtofl/Gasho.GPUI#747. On a machine that has no Japanese font, as Linux in CI, the text is drawn
// in the app's own.
#[test]
fn what_is_on_the_slides_of_a_pptx_is_drawn_where_it_is_on_them() {
    let (mut drawer, opened) = Drawer::open_as("pptx", include_bytes!("fixtures/slides/deck.pptx"));
    let size = json!({"width": 960., "height": 540.});
    assert_eq!(opened, json!({"Made": vec![size; 5]}));
    drawer.answer();
    let first = drawer.pixels(0, 2., [0, 0, 1920, 1080]);
    // Each is in a color of its own, given by its blue, green and red: its left, top, right and bottom, in points.
    let sides = |what: &str, color: [u8; 3]| -> [f32; 4] {
        let on = |pixel: &[u8; 4]| pixel.iter().zip(color).all(|(is, its)| is.abs_diff(its) < 40);
        let rows = |row: &Vec<[u8; 4]>| row.iter().any(on);
        let lefts = first.iter().filter_map(|row| row.iter().position(on));
        let rights = first.iter().filter_map(|row| row.iter().rposition(on));
        [
            lefts.min().unwrap_or_else(|| panic!("no {what}")),
            first.iter().position(rows).unwrap(),
            rights.max().unwrap() + 1,
            first.iter().rposition(rows).unwrap() + 1,
        ]
        .map(|pixels| pixels as f32 / 2.)
    };
    for (what, color, its) in [
        ("picture", [255, 0, 255], [60., 60., 300., 180.]),
        ("shape", [255, 0, 0], [480., 60., 600., 180.]),
        ("table", [0, 192, 0], [60., 300., 300., 420.]),
    ] {
        let drawn = sides(what, color);
        assert!(
            drawn
                .iter()
                .zip(its)
                .all(|(is, its): (&f32, f32)| (is - its).abs() <= 2.),
            "{what}: {drawn:?}"
        );
    }
    // Three characters of 40 points, from the top left corner of their box.
    let [left, top, right, bottom] = sides("text", [0, 0, 255]);
    assert!(
        (480. ..490.).contains(&left) && (570. ..602.).contains(&right) && top >= 300. && bottom <= 365.,
        "text: {left} {top} {right} {bottom}"
    );

    // 日, 本, 中 and 語, each on a slide at the same place: not the same box in place of each.
    let slides = [1, 2, 3, 4].map(|slide| drawer.draw(slide, 1., [0, 0, 960, 540]).concat());
    for (at, slide) in slides.iter().enumerate() {
        assert!(slide.iter().filter(|dark| **dark > 128).count() > 1000, "{at}");
        assert!(slides[..at].iter().all(|other| other != slide), "{at}");
    }
    drawer.close();
}

// Condition 2.
#[test]
fn the_text_of_each_slide_of_a_ppt_is_drawn_on_a_page_of_its_own() {
    let (mut drawer, opened) = Drawer::open_as("ppt", include_bytes!("fixtures/slides/plain.ppt"));
    let size = json!({"width": 720., "height": 540.});
    assert_eq!(opened, json!({"Made": vec![size; 5]}));
    drawer.answer();
    let slides = [0, 1, 2, 3, 4].map(|slide| drawer.draw(slide, 2., [0, 0, 1440, 1080]).concat());
    drawer.close();
    let dark = |slide: &Vec<u8>| slide.iter().filter(|dark| **dark > 128).count();
    // The third has no text; the last two are 日 and 本.
    assert_eq!(
        slides.each_ref().map(|slide| dark(slide) > 100),
        [true, true, false, true, true]
    );
    assert_eq!(dark(&slides[2]), 0);
    assert!(slides[3] != slides[4], "the same in place of each");
}

// Conditions 3 and 4.
#[test]
fn a_powerpoint_file_that_does_not_open_is_told_why() {
    let broken = "ファイルを開けませんでした。PowerPoint のファイルとして読めません。壊れているか、別の形式のファイルの可能性があります。";
    let empty = "空のファイルです。";
    let locked = "パスワードが付いているので、開けません。";
    let pptx = include_bytes!("fixtures/slides/deck.pptx");
    let ppt = include_bytes!("fixtures/slides/plain.ppt");
    // What tells one with a password, in its stream 「Current User」 (MS-PPT 2.3.2).
    let locked_ppt = {
        let token = |token: u32| token.to_le_bytes();
        let at = ppt.windows(4).position(|four| four == token(0xE391_C05F)).unwrap();
        let mut file = ppt.to_vec();
        file[at..at + 4].copy_from_slice(&token(0xF3D1_C4DF));
        file
    };
    let locked_pptx = include_bytes!("fixtures/slides/locked.pptx");
    let files: [(&str, &[u8], &str); 12] = [
        ("pptx", locked_pptx, locked),
        ("ppt", &locked_ppt, locked),
        ("ppt", locked_pptx, locked),
        ("pptx", b"", empty),
        ("pptx", b"PK\x03\x04\x00\x00", broken),
        ("pptx", &pptx[..pptx.len() / 2], broken),
        // The one named as the other, and those of Word.
        ("pptx", ppt, broken),
        ("ppt", pptx, broken),
        ("pptx", include_bytes!("fixtures/word/plain.docx"), broken),
        ("ppt", include_bytes!("fixtures/word/plain.doc"), broken),
        ("ppt", b"", empty),
        ("ppt", &ppt[..ppt.len() / 2], broken),
    ];
    for (format, file, why) in files {
        let (drawer, opened) = Drawer::open_as(format, file);
        let id = opened["Err"].as_str().unwrap_or_else(|| panic!("{opened}"));
        assert_eq!(JAPANESE.text(id), why, "{format} of {} bytes", file.len());
        drawer.close();
    }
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

// Conditions 1, 4 and 5 of 4rtofl/Gasho.GPUI#728, by the app and in the memory it gives itself.
#[test]
fn answers_a_chapter_of_a_book_at_a_time_and_why_one_does_not_open() {
    let answer = |bytes: &[u8], chapter: &str| {
        let read = read(&["epub", GIB, chapter], bytes);
        assert!(read.status.success(), "{read:?}");
        String::from_utf8(read.stdout).unwrap()
    };
    let book = include_bytes!("fixtures/epub/three-chapters.epub");
    let [first, second] = ["0", "1"].map(|chapter| answer(book, chapter));
    for chapter in [&first, &second] {
        assert!(
            chapter.contains("三つの章の本") && chapter.contains("第三章　夜"),
            "{chapter}"
        );
    }
    assert!(first.contains("朝（あさ）の光が") && !first.contains("窓の外を見た。"));
    assert!(second.contains("窓の外を見た。") && !second.contains("朝（あさ）の光が"));

    let locked = answer(include_bytes!("fixtures/epub/drm.epub"), "0");
    assert_eq!(locked, r#"{"refused":"viewer-book-drm"}"#);
    let broken = answer(&book[..book.len() / 2], "0");
    assert_eq!(broken, r#"{"refused":"viewer-book-broken"}"#);
}
