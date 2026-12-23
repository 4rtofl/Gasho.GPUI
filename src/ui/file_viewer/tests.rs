// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it.

use merman::svg::TextStyle;

use super::formats::{Contents, Format, kind};
use super::local::{is_program, keep, local_name};
use super::{MAX_BYTES, TOO_LARGE, format_for, mermaid};

// Condition 3, whose list is the same on every OS.
#[test]
fn a_file_the_os_would_run_is_a_program_whatever_its_case_or_what_follows_its_name() {
    for name in [
        "setup.exe",
        "Setup.EXE",
        "Gasho.app",
        "install.sh",
        "run.command",
        "a.bat",
        "a.ps1",
        "a.vbs",
        "a.js",
        "a.jar",
        "a.desktop",
        "a.AppImage",
        "a.deb",
        "a.dmg",
        "a.pkg",
        "a.lnk",
        "a.msu",
        "a.diagcab",
        "a.pyzw",
        "a.ahk",
        "report.pdf.exe",
        // Windows drops what ends these names as it saves them.
        "a.exe.",
        "a.exe ",
        "a.exe. .",
    ] {
        assert!(is_program(&local_name(name)), "{name}");
    }
    for name in [
        "a.zip",
        "a.pdf",
        "a.docx",
        "a.html",
        "a.md",
        "exe",
        "sh",
        "a.exe.zip",
        "資料",
    ] {
        assert!(!is_program(&local_name(name)), "{name}");
    }
}

#[test]
fn a_name_is_saved_as_every_os_can_save_it() {
    for (name, saved) in [
        ("資料 1.zip", "資料 1.zip"),
        ("a:b|c?.zip", "a_b_c_.zip"),
        ("..\\..\\a.zip", ".._.._a.zip"),
        ("a\u{0}\n.zip", "a__.zip"),
        ("...", "file"),
        ("", "file"),
        ("nul.zip", "_nul.zip"),
        ("COM1", "_COM1"),
        ("com10.zip", "com10.zip"),
    ] {
        assert_eq!(local_name(name), saved, "{name:?}");
    }
}

#[test]
fn a_file_kept_for_another_app_has_its_name_and_only_this_person_reads_it() {
    let file = keep("資料.zip", |to| std::fs::write(to, b"PK").map(|()| 2)).unwrap();
    let again = keep("資料.zip", |to| std::fs::write(to, b"PK").map(|()| 2)).unwrap();
    assert_ne!(file, again, "the one another app may have open is not written over");
    assert_eq!(file.file_name().unwrap(), "資料.zip");
    assert_eq!(std::fs::read(&file).unwrap(), b"PK");
    assert!(std::fs::metadata(&file).unwrap().permissions().readonly());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::fs::metadata(file.parent().unwrap()).unwrap();
        assert_eq!(folder.permissions().mode() & 0o777, 0o700);
    }
    for file in [file, again] {
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }
}

// Condition 4.
#[test]
fn a_file_over_50_mb_is_read_by_no_format() {
    assert_eq!(format_for("a.zip", MAX_BYTES + 1).err(), Some(TOO_LARGE));
    assert_eq!(format_for("notes.md", MAX_BYTES + 1).err(), Some(TOO_LARGE));
    // One that no format reads is not too large to be opened elsewhere.
    assert!(format_for("a.zip", MAX_BYTES).err().is_some_and(|why| why != TOO_LARGE));
    assert!(format_for("notes.md", 1024 * 1024).is_ok());
    // Logs are often larger than a text shown.
    assert!(format_for("a.jsonl", 10 * 1024 * 1024).is_ok());
    let why = format_for("a.json", 10 * 1024 * 1024 + 1).err();
    assert!(why.is_some_and(|why| why.contains("10MB まで")), "{why:?}");
}

#[test]
fn a_text_is_told_by_its_bytes_and_any_other_file_is_not_read_as_one() {
    let read = |bytes: &[u8]| (Format::by_id("text").unwrap().read)(bytes.to_vec());
    assert_eq!(read("こんにちは\n".as_bytes()), Contents::Text("こんにちは\n".into()));
    assert_eq!(read(b"PK\x03\x04\x00\x00"), Contents::Unknown, "a NUL");
    assert_eq!(read(b"\x82\xb1\x82\xf1"), Contents::Unknown, "Shift_JIS");
    assert_eq!(kind("a.tar.gz"), "GZ ファイル");
    assert_eq!(kind("Makefile"), "ファイル");
    assert_eq!(kind("第 1 章. はじめに"), "ファイル");
}

// Condition 8 of 4rtofl/Gasho.GPUI#740: the frames of a diagram are laid out around its letters as they are measured,
// and the letters drawn are no wider.
#[test]
fn the_letters_of_a_diagram_take_the_room_they_are_measured_to() {
    for text in [
        "注文を受け付ける",
        "「確認」・（例）、終わり。",
        "Ready for review にする",
        "AVATAR To Wa.",
        "ｶﾅ １２３",
    ] {
        for weight in ["400", "500", "600", "bold"] {
            let style = TextStyle {
                font_size: 14.,
                font_weight: Some(weight.into()),
                ..TextStyle::default()
            };
            let measured = mermaid::width(text, &style);
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 40"><text y="20" font-size="14" font-family="sans-serif" font-weight="{weight}">{text}</text></svg>"#
            );
            let drawn = mermaid::shaped(&svg).unwrap().root().abs_bounding_box().width();
            let drawn = f64::from(drawn);
            assert!(drawn <= measured + 0.5, "{text} {weight}: {drawn} in {measured}");
            assert!(drawn >= measured * 0.9, "{text} {weight}: {drawn} in {measured}");
        }
    }
}

/// What reads a file apart from the app: conditions 5, 6 and 7. The app itself, started to read one, is tried in
/// `tests/file_viewer.rs`.
#[cfg(unix)]
mod reading {
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use super::super::formats::Contents;
    use super::super::reader::{Failure, WITHIN, read};

    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    fn read_by(command: Command, bytes: usize, within: Duration) -> Result<Contents, Failure> {
        read(command, vec![b'a'; bytes], within, &AtomicBool::new(false))
    }

    #[test]
    fn the_answer_of_the_process_is_what_the_file_is_read_into() {
        // More than a pipe holds, both ways.
        let echo = r#"printf '{"text":"'; cat; printf '"}'"#;
        assert_eq!(
            read_by(sh(echo), 1024 * 1024, WITHIN),
            Ok(Contents::Text("a".repeat(1024 * 1024)))
        );
        assert_eq!(
            read_by(sh(r#"cat > /dev/null; printf '"unknown"'"#), 1, WITHIN),
            Ok(Contents::Unknown)
        );
    }

    // Condition 5.
    #[test]
    fn a_process_that_crashes_or_answers_no_contents_is_a_failure_and_not_the_apps() {
        for script in [
            "exit 3",
            "kill -SEGV $$",
            "kill -ABRT $$",
            // It does not read the file, and answers something else.
            "exit 0",
            "printf 'oops'",
            // It crashes having answered.
            r#"printf '"unknown"'; exit 1"#,
        ] {
            assert_eq!(
                read_by(sh(script), 1024 * 1024, WITHIN),
                Err(Failure::Crashed),
                "{script}"
            );
        }
        assert_eq!(
            read_by(Command::new("/nonexistent/gasho"), 1, WITHIN),
            Err(Failure::Crashed)
        );
    }

    /// `sleep`, and not a shell that starts it: ending the process ends all of it.
    fn endless() -> Command {
        let mut command = Command::new("sleep");
        command.arg("60");
        command
    }

    // Condition 6.
    #[test]
    fn a_process_that_does_not_end_is_ended_in_30_seconds() {
        assert_eq!(WITHIN, Duration::from_secs(30));
        let started = Instant::now();
        assert_eq!(
            read_by(endless(), 1024 * 1024, Duration::from_millis(200)),
            Err(Failure::TimedOut)
        );
        assert!(started.elapsed() >= Duration::from_millis(200));
        assert!(started.elapsed() < Duration::from_secs(10), "it was ended");
    }

    // Condition 7.
    #[test]
    fn a_process_is_ended_once_the_viewer_closes() {
        let stop = Arc::new(AtomicBool::new(false));
        let closing = stop.clone();
        let closed = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            closing.store(true, Ordering::Relaxed);
        });
        let started = Instant::now();
        assert_eq!(read(endless(), vec![b'a'], WITHIN, &stop), Err(Failure::Stopped));
        assert!(started.elapsed() < Duration::from_secs(10), "it was ended");
        closed.join().unwrap();
    }
}

#[cfg(target_os = "linux")]
mod window {
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use gasho_gpui::state::{MachineInfo, TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{
        Entity, Focusable, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px, size,
    };
    use serde_json::json;

    use super::super::super::parts::window_for_test;
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::{Root, Screen, SidePanel};
    use super::super::formats::Contents;
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, Stage, field, json, mermaid};

    const ATTACHED: &str = "/home/me/gasho/attachments/s1/20261222T123456-1-";

    fn reply(status: u16, body: &str) -> Reply {
        Reply {
            status,
            headers: vec![("content-type".into(), "application/octet-stream".into())],
            body: body.into(),
        }
    }

    /// A gasho-hub whose `/media/` answers each path that ends as one of `files` with its contents, and refuses the
    /// others, as an older gasho-daemon does.
    fn hub(files: &'static [(&'static str, &'static str)]) -> Server {
        Server::start(move |request| {
            match files.iter().find(|(name, _)| {
                request.path.starts_with("/media/m1/s1?path=")
                    && request.path.trim_end_matches("&download=1").ends_with(name)
            }) {
                Some((_, body)) => reply(200, body),
                None => reply(
                    403,
                    "この会話で Claude が送ったファイルでも、添付したファイルでもありません。",
                ),
            }
        })
    }

    /// A process that reads any file as `answer` says.
    fn sh(answer: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", answer]);
        command
    }

    fn no_text() -> Command {
        sh(r#"cat > /dev/null; printf '"unknown"'"#)
    }

    /// The working server of the session s1 in /repo, which is `status`.
    fn machine(status: &str) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": status}]
        }))
        .expect("a machine")
    }

    /// A window on the session s1 in /repo, through `hub`, whose files are read by `reader`.
    fn window<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        READER.set(Some(reader));
        let url = hub.url.clone();
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = url;
            live.machines.list = vec![machine("idle")].into();
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            root.update(cx, |root, cx| {
                root.parts.conversation.update(cx, |_, cx| cx.notify());
                cx.notify();
            });
            cx.run_until_parked();
        }
    }

    fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        redraw(root, cx);
    }

    /// The conversation has `entry` alone.
    fn said(root: &Entity<Root>, cx: &mut VisualTestContext, entry: TranscriptEntry) {
        root.update(cx, |root, _| {
            let transcript = &mut root.detail_mut().expect("the session is open").transcript;
            transcript.entries = vec![entry];
            transcript.revision += 1;
        });
        redraw(root, cx);
    }

    /// The person sends the file called `name`.
    fn attached(root: &Entity<Root>, cx: &mut VisualTestContext, name: &str) {
        let entry = TranscriptEntry {
            uuid: "u".into(),
            role: TranscriptRole::User,
            blocks: [TranscriptBlock::Text {
                text: format!("見て\n@{ATTACHED}{name}"),
            }]
            .into(),
            ..TranscriptEntry::default()
        };
        said(root, cx, entry);
    }

    /// Claude sends the file at `path`.
    fn sent(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": [{"path": path, "kind": "file"}]}}
        ]});
        said(root, cx, serde_json::from_value(entry).expect("an entry"));
    }

    /// The file at `path` is opened from its folder in the file panel, and gasho-daemon answers that it is no text.
    fn pressed_in_panel(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
        let file = json!({"path": path, "size": 4, "mtime": 1, "binary": true, "writable": true});
        root.update(cx, |root, cx| {
            root.open_file(path.into(), cx);
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
        redraw(root, cx);
    }

    fn close(root: &Entity<Root>, cx: &mut VisualTestContext) {
        click(root, cx, "file-viewer-close");
        assert!(!drawn(cx, "file-viewer"));
        assert!(root.read_with(cx, |root, _| !root.detail_ref().unwrap().viewing()));
    }

    // Condition 1.
    #[test]
    fn a_zip_opens_from_the_panel_from_claude_and_from_the_person_with_its_kind_its_size_and_what_to_do_with_it() {
        let hub = hub(&[("a.zip", "PK\u{3}\u{4}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let shows = |cx: &mut VisualTestContext, from: &str| {
            for part in [
                "file-viewer",
                "file-viewer-facts ZIP ファイル · 4 B",
                "file-viewer-said この形式の中身は表示できません。",
                "file-viewer-save",
                "file-viewer-open-elsewhere",
            ] {
                assert!(drawn(cx, part), "{from}: {part}");
            }
        };

        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        shows(cx, "Claude");
        close(&root, cx);

        attached(&root, cx, "a.zip");
        click(&root, cx, "attachment-chip");
        shows(cx, "the person");
        close(&root, cx);

        pressed_in_panel(&root, cx, "out/a.zip");
        shows(cx, "the panel");
        close(&root, cx);
        // The panel says as before that it does not show the file, and has the way back.
        click(&root, cx, "panel-file-viewer");
        shows(cx, "the panel again");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "Esc closes it");

        let routes = hub.routes();
        for path in ["%2Frepo%2Fa.zip", "20261222T123456-1-a.zip", "%2Frepo%2Fout%2Fa.zip"] {
            assert!(routes.iter().any(|route| route.ends_with(path)), "{path}: {routes:?}");
        }
    }

    // Condition 2.
    #[test]
    fn the_app_of_the_os_opens_the_file_saved_here_by_its_name() {
        let hub = hub(&[("a.zip", "PK\u{3}\u{4}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        attached(&root, cx, "a.zip");
        click(&root, cx, "attachment-chip");
        assert_eq!(cx.opened_path(), None);
        click(&root, cx, "file-viewer-open-elsewhere");
        let file = cx.opened_path().expect("the OS is asked to open it");
        assert_eq!(file.file_name().unwrap(), "a.zip", "the name the person gave it");
        assert_eq!(std::fs::read(&file).unwrap(), b"PK\x03\x04");
        assert!(drawn(cx, "file-viewer-open-elsewhere"), "it can be opened again");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());

        // 「保存」 asks where to.
        assert!(!cx.did_prompt_for_new_path());
        click(&root, cx, "file-viewer-save");
        assert!(cx.did_prompt_for_new_path());
    }

    // Condition 3.
    #[test]
    fn a_program_is_only_saved() {
        let hub = hub(&[("setup.exe", "MZ"), ("install.sh", "#!/bin/sh"), ("Gasho.app", "x")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        for path in ["/repo/setup.exe", "/repo/install.sh", "/repo/Gasho.app"] {
            sent(&root, cx, path);
            click(&root, cx, "sent-file-chip");
            assert!(drawn(cx, "file-viewer-save"), "{path}");
            assert!(!drawn(cx, "file-viewer-open-elsewhere"), "{path}");
            close(&root, cx);
        }
    }

    // Condition 4.
    #[test]
    fn a_file_over_50_mb_is_not_read_and_says_so_with_the_way_to_save_it() {
        let hub = Server::start(|_| reply(200, "").header("content-length", &(MAX_BYTES + 1).to_string()));
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/big.zip");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-said 大きすぎるので、中身は表示しません。表示できるのは 50MB までです。"
        ));
        assert!(drawn(cx, "file-viewer-facts ZIP ファイル · 50 MB"));
        assert!(drawn(cx, "file-viewer-save"));
        assert!(!drawn(cx, "file-viewer-open-elsewhere"));
        assert_eq!(
            hub.routes(),
            ["HEAD /media/m1/s1?path=%2Frepo%2Fbig.zip"],
            "its size alone"
        );
    }

    // Conditions 5 and 6: what reads the file is tried above, and here what the window says of it.
    #[test]
    fn a_file_whose_reading_crashes_is_said_not_to_open_and_the_app_goes_on() {
        let hub = hub(&[("a.zip", "PK"), ("notes.txt", "hello")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || sh("kill -SEGV $$"));
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-said ファイルを開けませんでした。中身を読み取る処理が、途中で止まりました。"
        ));
        assert!(drawn(cx, "file-viewer-save"));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);

        READER.set(Some(|| sh(r#"cat > /dev/null; printf '{"text":"hello"}'"#)));
        sent(&root, cx, "/repo/notes.txt");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-text"), "the next file opens");
    }

    // Condition 7: what reads the file stops at this flag (`reading`, and `tests/hub.rs`).
    #[test]
    fn closing_the_viewer_stops_what_reads_the_file() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let stop = root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), None, cx);
            let viewer = root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap();
            assert!(matches!(viewer.stage, Stage::Reading));
            Arc::clone(&viewer.stop)
        });
        assert!(!stop.load(Ordering::Relaxed));
        root.update(cx, |root, cx| root.close_viewer(cx));
        assert!(stop.load(Ordering::Relaxed));
        redraw(&root, cx);
        assert_eq!(hub.routes(), Vec::<String>::new(), "it had not begun");
        assert!(!drawn(cx, "file-viewer"));
    }

    // Condition 8: a text and an image the panel shows stay in it, and an image of the conversation opens as it did. A
    // text of the conversation, which opened nothing, opens as the panel shows it.
    #[test]
    fn an_image_and_a_text_open_as_they_did() {
        let hub = hub(&[("notes.txt", "hello"), ("notes.md", "# hello"), ("shot.png", "PNG")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"text":"hello\\nworld"}'"#)
        });
        let viewing = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let detail = root.detail_ref().unwrap();
                (detail.attached.is_some(), detail.file_viewing.open.is_some())
            })
        };
        let in_panel = |root: &Entity<Root>, cx: &mut VisualTestContext, file: serde_json::Value| {
            root.update(cx, |root, cx| {
                root.open_file(file["path"].as_str().unwrap().into(), cx);
                root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                cx.notify();
            });
            redraw(root, cx);
        };

        in_panel(
            &root,
            cx,
            json!({"path": "notes.txt", "size": 5, "mtime": 1, "text": "hello", "writable": true}),
        );
        assert!(drawn(cx, "panel-file-text"));
        assert_eq!(viewing(&root, cx), (false, false), "the panel shows the text");
        in_panel(
            &root,
            cx,
            json!({"path": "shot.png", "size": 9, "mtime": 1, "tooLarge": true, "writable": true}),
        );
        assert_eq!(
            viewing(&root, cx),
            (false, false),
            "the panel says why it shows no image"
        );
        root.update(cx, |root, cx| root.close_panel(cx));
        redraw(&root, cx);

        for name in ["notes.txt", "notes.md"] {
            attached(&root, cx, name);
            click(&root, cx, "attachment-chip");
            assert!(drawn(cx, "file-viewer-text"), "{name}");
            assert!(drawn(cx, "file-viewer-open-elsewhere"), "{name}");
            close(&root, cx);
        }

        attached(&root, cx, "shot.png");
        let image = ["attachment-thumbnail", "attachment-chip"]
            .into_iter()
            .find(|&part| drawn(cx, part))
            .expect("the image is drawn");
        click(&root, cx, image);
        assert_eq!(viewing(&root, cx), (true, false));
    }

    // The text is copied as the panel's is. The window, drawn again, takes the keys back from what it does not know.
    #[test]
    fn the_text_pressed_keeps_the_keys_that_copy_it() {
        let hub = hub(&[("notes.txt", "hello")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"text":"hello\\nworld"}'"#)
        });
        attached(&root, cx, "notes.txt");
        click(&root, cx, "attachment-chip");
        click(&root, cx, "file-viewer-lines");
        cx.simulate_keystrokes("ctrl-a");
        redraw(&root, cx);
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("hello\nworld")
        );
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "Esc closes it all the same");
    }

    // Condition 9.
    #[test]
    fn a_file_an_older_gasho_daemon_refuses_leaves_the_panel_as_it_was() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        pressed_in_panel(&root, cx, "out/a.zip");
        assert_eq!(
            hub.routes(),
            ["HEAD /media/m1/s1?path=%2Frepo%2Fout%2Fa.zip"],
            "gasho-daemon is asked"
        );
        assert!(drawn(cx, "panel-content"));
        assert!(!drawn(cx, "file-viewer"));
        assert!(!drawn(cx, "panel-file-viewer"), "nor a button that would open nothing");
    }

    // A file the panel reads again, by its button or as the connection comes back, opens nothing over the window.
    #[test]
    fn only_a_file_just_opened_in_the_panel_opens_the_viewer() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        pressed_in_panel(&root, cx, "a.zip");
        assert!(drawn(cx, "file-viewer"));
        close(&root, cx);
        root.update(cx, |root, cx| {
            let file = json!({"path": "a.zip", "size": 4, "mtime": 1, "binary": true, "writable": true});
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        assert!(drawn(cx, "panel-file-viewer"));
    }

    // Pressed, the panel's button always opens the Viewer, which says why it cannot read the file.
    #[test]
    fn a_file_gone_since_the_panel_read_it_is_said_so_in_the_viewer() {
        let gone = Arc::new(AtomicBool::new(false));
        let now = gone.clone();
        let hub = Server::start(move |_| {
            if now.load(Ordering::Relaxed) {
                reply(404, "")
            } else {
                reply(200, "PK")
            }
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        pressed_in_panel(&root, cx, "a.zip");
        close(&root, cx);
        gone.store(true, Ordering::Relaxed);
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(
            cx,
            "file-viewer-said ファイルがありません（消されたか、移された）"
        ));
        close(&root, cx);
        assert!(drawn(cx, "panel-file-viewer"), "it can be tried again");
    }

    // The conditions of 4rtofl/Gasho.GPUI#730, whose values are tried in `json/tests.rs`.

    const JSON: &str = r#"{"items":[{"id":12345678901234567890,"name":"佐藤"},{"id":2,"tags":["a b"]}],"ok":true}"#;

    /// A process that answers what the app reads `text` into.
    fn reads(read: fn(Vec<u8>) -> Contents, text: &str) -> Command {
        let mut command = sh(r#"cat > /dev/null; printf %s "$0""#);
        command.arg(serde_json::to_string(&read(text.into())).unwrap());
        command
    }

    /// More rows than are open at first, and in the last of them what is searched for.
    fn long() -> String {
        format!(
            r#"{{"list":[{},{{"deep":{{"name":"needle"}}}}],"needles":0}}"#,
            [r#"{"id":1}"#; 200].join(",")
        )
    }

    /// The panel has read `text`, the text of the file at `path` opened in it.
    fn read_in_panel(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, text: &str) {
        let file = json!({"path": path, "size": text.len(), "mtime": 1, "text": text, "writable": true});
        root.update(cx, |root, cx| {
            root.open_file(path.into(), cx);
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
        redraw(root, cx);
    }

    fn point_at(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_mouse_move(at.center(), None, Modifiers::none());
        redraw(root, cx);
    }

    /// The keys go to the search of the tree shown, and stay there as the window is drawn again.
    fn search(root: &Entity<Root>, cx: &mut VisualTestContext) {
        let field = root.read_with(cx, |root, cx| {
            field(root).expect("a tree is shown").read(cx).focus_handle(cx)
        });
        cx.update(|window, cx| window.focus(&field, cx));
        redraw(root, cx);
        assert!(cx.update(|window, _| field.is_focused(window)));
    }

    fn copied(cx: &mut VisualTestContext) -> Option<String> {
        cx.read_from_clipboard().and_then(|item| item.text())
    }

    // Conditions 1 and 6.
    #[test]
    fn a_json_opens_as_a_tree_whose_rows_open_and_close_as_they_are_pressed() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "json-tree"));
        let id = "json-row items[0].id = 12345678901234567890";
        assert!(drawn(cx, id), "open at first, with all its digits");
        click(&root, cx, "json-row items[0] = {2}");
        assert!(!drawn(cx, id), "closed");
        assert!(drawn(cx, "json-row items[1].id = 2"), "and no other");
        click(&root, cx, "json-row items[0] = {2}");
        assert!(drawn(cx, id), "open again");
    }

    // Condition 2.
    #[test]
    fn a_jsonl_opens_as_its_lines_each_of_which_opens_as_it_is_pressed() {
        const LOG: &str = "{\"level\":\"info\",\"at\":{\"line\":3}}\n{\"level\":\"warn\"}\n{\"lev";
        let hub = hub(&[("a.jsonl", LOG)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read_lines, LOG));
        attached(&root, cx, "a.jsonl");
        click(&root, cx, "attachment-chip");
        for row in ["json-row 1: = {2}", "json-row 2: = {1}", "json-row 3: = {\"lev"] {
            assert!(drawn(cx, row), "{row}");
        }
        assert!(!drawn(cx, "json-row 1:level = \"info\""));
        click(&root, cx, "json-row 1: = {2}");
        assert!(drawn(cx, "json-row 1:level = \"info\""));
        assert!(drawn(cx, "json-row 1:at = {1}"));
        assert!(!drawn(cx, "json-row 2:level = \"warn\""));
        // The last, which is no JSON yet, does not open.
        click(&root, cx, "json-row 3: = {\"lev");
        assert!(drawn(cx, "json-row 3: = {\"lev"));
    }

    // Condition 3.
    #[test]
    fn what_is_searched_for_is_shown_from_inside_what_is_closed() {
        let hub = hub(&[("a.json", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read, &long()));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "json-row list = [201]"), "closed at first");
        assert!(!drawn(cx, "json-row list[0] = {1}"));

        search(&root, cx);
        cx.simulate_input("NEEDLE");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 1 / 2"));
        let row = cx
            .debug_bounds("json-row list[200].deep.name = \"needle\"")
            .expect("it is opened to");
        let stage = cx.debug_bounds("file-viewer-stage").unwrap();
        assert!(stage.contains(&row.center()), "and scrolled to: {row:?} in {stage:?}");
        cx.simulate_keystrokes("enter");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 2 / 2"));
        assert!(drawn(cx, "json-row needles = 0"));
        click(&root, cx, "json-next");
        assert!(drawn(cx, "json-found 1 / 2"), "around");
        click(&root, cx, "json-previous");
        assert!(drawn(cx, "json-found 2 / 2"));
        search(&root, cx);
        cx.simulate_input("x");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 見つかりません"));

        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(drawn(cx, "json-tree"), "Esc clears what was typed first");
        assert!(!drawn(cx, "json-found 見つかりません"));
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "and then closes the Viewer");
    }

    // Condition 4.
    #[test]
    fn the_row_under_the_pointer_has_what_copies_its_way_and_its_value() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        point_at(&root, cx, "file-viewer-close");
        assert!(!drawn(cx, "json-copy-path items[0].name"));
        point_at(&root, cx, "json-row items[0].name = \"佐藤\"");
        assert!(!drawn(cx, "json-copy-path items[0].id"), "the one row alone");
        click(&root, cx, "json-copy-path items[0].name");
        assert_eq!(copied(cx).as_deref(), Some("items[0].name"));
        click(&root, cx, "json-copy-value items[0].name");
        assert_eq!(copied(cx).as_deref(), Some("佐藤"));

        point_at(&root, cx, "json-row items[1] = {2}");
        click(&root, cx, "json-copy-value items[1]");
        assert_eq!(copied(cx).as_deref(), Some(r#"{"id":2,"tags":["a b"]}"#));
        assert!(drawn(cx, "json-row items[1].id = 2"), "the row is not pressed with it");
    }

    // Condition 5.
    #[test]
    fn a_json_that_breaks_the_grammar_is_shown_as_its_text_under_the_line_it_breaks_it_on() {
        const BROKEN: &str = "{\n  \"a\": 1,\n  \"b\":\n}\n";
        const WHY: &str = "file-only-text JSON の文法が間違っています（4 行目）。テキストで表示しています。";
        let hub = hub(&[("a.json", BROKEN)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read, BROKEN));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, WHY));
        assert!(drawn(cx, "file-viewer-text"));
        assert!(!drawn(cx, "json-tree"));
        assert!(!drawn(cx, "file-source-0"), "there is no other way to show it");
        close(&root, cx);

        assert!(!drawn(cx, WHY));
        read_in_panel(&root, cx, "a.json", BROKEN);
        assert!(drawn(cx, WHY), "in the panel too");
        assert!(drawn(cx, "panel-file-text"));
        assert!(!drawn(cx, "json-tree"));
        assert!(!drawn(cx, "file-source-0"));
    }

    // Condition 7.
    #[test]
    fn a_json_in_the_file_panel_is_a_tree_or_the_text_as_it_was() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
        read_in_panel(&root, cx, "a.json", JSON);
        assert!(drawn(cx, "json-tree"));
        assert!(!drawn(cx, "panel-file-text"));
        click(&root, cx, "json-row items = [2]");
        assert!(!drawn(cx, "json-row items[0] = {2}"));
        read_in_panel(&root, cx, "a.json", JSON);
        assert!(
            !drawn(cx, "json-row items[0] = {2}"),
            "read again as it was, it is left as it is open"
        );
        search(&root, cx);
        cx.simulate_input("tags");
        redraw(&root, cx);
        assert!(drawn(cx, "json-row items[1].tags = [1]"));

        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "panel-file-text"));
        assert!(!drawn(cx, "json-tree"));
        assert!(root.read_with(cx, |root, _| field(root).is_none() && root.panel_file_input().is_none()));
        // The same flag in the Viewer, whose text is there too.
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-text"));
        root.update(cx, |root, cx| {
            root.files.source = false;
            cx.notify();
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-text"));
        assert!(drawn(cx, "json-tree"));
        close(&root, cx);

        read_in_panel(&root, cx, "notes.txt", JSON);
        assert!(drawn(cx, "panel-file-text"), "a text of another name is no JSON");
        assert!(!drawn(cx, "json-tree"));
        assert!(!drawn(cx, "file-source-0"));
    }

    // Past what is shown as a text, a JSON is a tree alone.
    #[test]
    fn a_json_too_large_to_be_a_text_has_no_other_way_to_be_shown() {
        let hub = hub(&[("a.jsonl", "[1]")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            // Longer than an argument of a process may be.
            sh(
                r#"cat > /dev/null; printf '{"json":{"text":"[1]'; head -c 1048576 /dev/zero | tr '\0' ' '
                printf '","values":[[0,0,0,3],[0,0,1,2]],"broken":[],"lines":true}}'"#,
            )
        });
        root.update(cx, |root, _| root.files.source = true);
        attached(&root, cx, "a.jsonl");
        click(&root, cx, "attachment-chip");
        assert!(drawn(cx, "json-row 1: = [1]"));
        assert!(!drawn(cx, "file-source-0"));
    }

    // The conditions of 4rtofl/Gasho.GPUI#740. What a text is read into is tried in `tests/file_viewer.rs`.

    const FLOW: &str = "flowchart LR\n  A[a] --> B[b]\n";
    const PIE: &str = "pie\n  \"a\" : 1\n";
    const NO_PIE: &str =
        "file-only-text 図にできるのは、フローチャートとシーケンス図です。この図（pie）は、テキストで表示しています。";

    /// Claude says `text`.
    fn replied(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": text}]});
        said(root, cx, serde_json::from_value(entry).expect("an entry"));
    }

    /// Claude says `text` with a file it sends. While it works, what it says alone is on a line of what it does; this is
    /// drawn as a reply all along.
    fn replied_with_a_file(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [
            {"type": "text", "text": text},
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": [{"path": "/repo/a.txt", "kind": "file"}]}}
        ]});
        said(root, cx, serde_json::from_value(entry).expect("an entry"));
    }

    fn fenced(code: &str) -> String {
        format!("図です。\n\n```mermaid\n{code}```\n\n以上です。")
    }

    /// The person picks where the picture is saved: what is there then.
    fn saved(root: &Entity<Root>, cx: &mut VisualTestContext, button: &'static str) -> Vec<u8> {
        let folder = std::env::temp_dir().join(format!("gasho-diagram-{}-{button}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("a.png");
        click(root, cx, button);
        cx.simulate_new_path_selection(|_| Some(file.clone()));
        redraw(root, cx);
        let bytes = std::fs::read(&file).unwrap();
        let _ = std::fs::remove_dir_all(folder);
        bytes
    }

    // Conditions 1 and 5.
    #[test]
    fn a_mermaid_file_opens_as_its_diagram_which_is_zoomed_and_saved_as_a_picture() {
        let hub = hub(&[("a.mmd", FLOW)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        sent(&root, cx, "/repo/a.mmd");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "diagram-drawn"));
        assert!(!drawn(cx, "file-viewer-text"));
        assert!(drawn(cx, "diagram-scale 100%"), "as large as it is");

        let stage = cx.debug_bounds("diagram-stage").unwrap();
        cx.simulate_event(ScrollEvent {
            position: stage.center(),
            delta: ScrollDelta::Lines(point(0., 30.)),
            ..Default::default()
        });
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-scale 200%"));
        assert!(drawn(cx, "diagram-part"), "what is seen of it is painted as large");
        click(&root, cx, "diagram-fit");
        assert!(drawn(cx, "diagram-scale 100%"));

        let png = saved(&root, cx, "diagram-save");
        assert!(png.starts_with(b"\x89PNG\r\n"));
        assert!(drawn(cx, "diagram-saved"));

        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "file-viewer-text"));
        assert!(!drawn(cx, "diagram-stage"));
        click(&root, cx, "file-source-0");
        assert!(drawn(cx, "diagram-drawn"));
    }

    #[test]
    fn a_mermaid_in_the_file_panel_is_its_diagram_and_opens_over_the_window() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        read_in_panel(&root, cx, "a.mmd", FLOW);
        assert!(drawn(cx, "panel-file-view"));
        assert!(drawn(cx, "diagram-drawn"));
        assert!(!drawn(cx, "panel-file-text"));
        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "panel-file-text"));
        click(&root, cx, "file-source-0");

        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "file-viewer"));
        assert!(drawn(cx, "diagram-drawn"));
        assert_eq!(hub.routes(), Vec::<String>::new(), "it is not read again");
        close(&root, cx);
        assert!(drawn(cx, "panel-file-view"));
    }

    // The tools of a diagram say what they do where they can be seen: also over the Viewer, which hides the tooltips of
    // what lies under it.
    #[test]
    fn the_tools_of_a_diagram_in_the_viewer_say_what_they_do() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        let says = |cx: &mut VisualTestContext, part| tooltip::said_over(cx, part).map(|(said, _)| said);
        replied(&root, cx, &fenced(FLOW));
        assert_eq!(says(cx, "diagram-large").as_deref(), Some("ウィンドウ全体で見る"));

        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(says(cx, "diagram-fit").as_deref(), Some("図の全体が収まる大きさに戻す"));
        close(&root, cx);

        // Those of a diagram in a Markdown's file there too.
        READER.set(Some(|| reads(super::super::formats::text, &fenced(FLOW))));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-text"));
        assert_eq!(says(cx, "diagram-large").as_deref(), Some("ウィンドウ全体で見る"));
    }

    // Conditions 2 and 5.
    #[test]
    fn a_mermaid_block_of_the_conversation_is_its_diagram_or_its_text() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        assert!(drawn(cx, "diagram-picture"));
        assert!(!drawn(cx, "code-copy"));
        click(&root, cx, "diagram-source-1");
        assert!(drawn(cx, "code-copy"), "its text, as any block of code");
        assert!(!drawn(cx, "diagram-picture"));
        click(&root, cx, "diagram-source-0");
        assert!(drawn(cx, "diagram-picture"));

        let png = saved(&root, cx, "diagram-save");
        assert!(png.starts_with(b"\x89PNG\r\n"));
        root.read_with(cx, |root, _| {
            let detail = root.detail_ref().unwrap();
            let notice = detail.notice.as_deref().unwrap_or_default();
            assert!(notice.starts_with("保存しました: "), "{notice}");
        });

        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "file-viewer"));
        assert!(drawn(cx, "diagram-stage"));
        assert!(drawn(cx, "file-source-1"), "its text is there too");
        assert!(!drawn(cx, "file-viewer-save"), "it is no file");
        close(&root, cx);

        // A block of another language is as it was.
        replied(&root, cx, "```sh\nls\n```");
        assert!(drawn(cx, "code-copy"));
        assert!(!drawn(cx, "diagram-source-0"));
    }

    // Condition 3.
    #[test]
    fn a_diagram_that_cannot_be_drawn_is_its_text_under_why() {
        let hub = hub(&[("a.mmd", PIE)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, PIE));
        replied(&root, cx, &fenced(PIE));
        assert!(drawn(cx, NO_PIE));
        assert!(drawn(cx, "code-copy"));
        assert!(!drawn(cx, "diagram-source-0"), "there is no other way to show it");

        sent(&root, cx, "/repo/a.mmd");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, NO_PIE), "in the Viewer");
        assert!(drawn(cx, "file-viewer-text"));
        close(&root, cx);

        read_in_panel(&root, cx, "a.mmd", PIE);
        assert!(drawn(cx, NO_PIE), "in the panel");
        assert!(drawn(cx, "panel-file-text"));

        // Nor does one whose reading crashes take the text away.
        READER.set(Some(|| sh("kill -SEGV $$")));
        replied(&root, cx, &fenced("flowchart LR\n  C --> D\n"));
        assert!(drawn(
            cx,
            "file-only-text 図にできませんでした。テキストで表示しています。"
        ));
        assert!(drawn(cx, "code-copy"));
    }

    // Condition 4.
    #[test]
    fn a_mermaid_block_being_written_is_its_text_until_it_is_closed() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        let status = |root: &Entity<Root>, cx: &mut VisualTestContext, status: &str| {
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = vec![machine(status)].into();
            });
            redraw(root, cx);
        };
        let unread = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().file_viewing.fences.is_empty())
        };
        let written = "図です。\n\n```mermaid\nflowchart LR\n  A[a] --> ";
        status(&root, cx, "busy");
        replied(&root, cx, written);
        assert!(drawn(cx, "working-said"));
        assert!(!drawn(cx, "diagram-picture"));
        assert!(unread(&root, cx), "nothing is read of it yet");

        replied_with_a_file(&root, cx, written);
        assert!(drawn(cx, "code-copy"));
        assert!(!drawn(cx, "diagram-picture"));
        assert!(unread(&root, cx), "nor of one drawn as a block of code");

        replied_with_a_file(&root, cx, &fenced(FLOW));
        assert!(drawn(cx, "diagram-picture"), "though Claude goes on");
        assert!(!drawn(cx, "code-copy"));

        // One never closed is all there once Claude is done, as Markdown reads it.
        replied_with_a_file(&root, cx, "```mermaid\nflowchart LR\n  C --> D");
        assert!(drawn(cx, "code-copy"));
        status(&root, cx, "idle");
        assert!(drawn(cx, "diagram-picture"));
    }

    // Condition 6: a diagram is read by a process of its own and painted away from the window, which goes on meanwhile.
    #[test]
    fn the_window_goes_on_while_a_diagram_is_read() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        root.update(cx, |root, cx| {
            root.read_fence(FLOW.into(), cx);
            root.read_fence("flowchart LR\n  C --> D\n".into(), cx);
            let fences = &root.detail_ref().unwrap().file_viewing.fences;
            assert!(fences.is_reading(FLOW), "one at a time");
            assert!(fences.is_empty());
            // What the person does meanwhile is done at once.
            root.open_file("a.txt".into(), cx);
            assert!(matches!(&root.panel, SidePanel::File { path } if path == "a.txt"));
        });
        redraw(&root, cx);
        root.read_with(cx, |root, _| {
            let fences = &root.detail_ref().unwrap().file_viewing.fences;
            assert!(!fences.is_reading(FLOW) && !fences.is_empty());
        });
    }

    // A tooltip comes by where its part is, whatever lies over the part: the one of a file pressed before it came
    // (under 500 ms) is not drawn over the Viewer that the press opened.
    #[test]
    fn a_file_pressed_before_its_tooltip_comes_has_none_over_the_viewer() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        let chip = cx.debug_bounds("sent-file-chip").expect("the chip is drawn").center();
        cx.simulate_mouse_move(chip, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(100));
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer"));
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(!drawn(cx, "tooltip"), "the chip's, under the Viewer, says nothing");
        // The parts of the Viewer say theirs.
        assert_eq!(
            tooltip::said_over(cx, "file-viewer-close").map(|(said, _)| said),
            Some("閉じる（Esc）".to_owned())
        );
    }

    // The button that lists the messages sent comes over the conversation read to its end, and is not drawn over the
    // Viewer.
    #[test]
    fn the_button_of_the_messages_sent_is_not_drawn_over_the_viewer() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let entry = |value: serde_json::Value| -> TranscriptEntry { serde_json::from_value(value).expect("an entry") };
        let said = |i: usize| {
            entry(
                json!({"uuid": format!("a{i}"), "role": "assistant", "blocks": [{"type": "text", "text": format!("{i} 行目")}]}),
            )
        };
        let file = entry(json!({"uuid": "f", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": [{"path": "/repo/a.zip", "kind": "file"}]}}
        ]}));
        root.update(cx, |root, _| {
            let transcript = &mut root.detail_mut().expect("the session is open").transcript;
            transcript.entries = std::iter::once(entry(
                json!({"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": "直して"}]}),
            ))
            .chain((0..100).map(said))
            .chain(std::iter::once(file))
            .collect();
            transcript.revision += 1;
        });
        redraw(&root, cx);
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").scroll_to_bottom()
        });
        redraw(&root, cx);
        assert!(
            drawn(cx, "sent-prompts-pill"),
            "read at its end, the message sent is above"
        );
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer"));
        assert!(!drawn(cx, "sent-prompts-pill"));
    }
}
