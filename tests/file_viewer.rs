// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer (`src/ui/file_viewer/reader.rs`): it reads its
//! standard input and answers on its standard output, and opens no window.

#![cfg(feature = "canary")]

use std::io::{Read, Write};
use std::process::{Child, Command, Output, Stdio};

use serde_json::{Value, json};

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
