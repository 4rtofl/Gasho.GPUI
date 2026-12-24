// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; those of 4rtofl/Gasho.GPUI#709, on a workbook; those of 4rtofl/Gasho.GPUI#731,
//! on a CSV and a TSV; and those of 4rtofl/Gasho.GPUI#748, on a database.

use super::formats::{Contents, Format, kind};
use super::local::{is_program, keep, local_name};
use super::{MAX_BYTES, TOO_LARGE, format_for};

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
    // A table may be longer than a text shown as one.
    assert!(format_for("a.csv", MAX_BYTES).is_ok());
    assert!(format_for("a.tsv", MAX_BYTES).is_ok());
}

#[test]
fn a_workbook_is_read_as_one_whatever_the_case_of_its_name() {
    for (name, id) in [
        ("a.xlsx", "excel"),
        ("売上.XLS", "excel"),
        ("a.xlsx.txt", "text"),
        ("xlsx", "text"),
    ] {
        assert_eq!(Format::of(name).map(|format| format.id), Some(id), "{name}");
    }
}

#[test]
fn a_text_is_told_by_its_bytes_and_any_other_file_is_not_read_as_one() {
    let read = |bytes: &[u8]| (Format::by_id("text").unwrap().read)(bytes.to_vec(), 0);
    assert_eq!(read("こんにちは\n".as_bytes()), Contents::Text("こんにちは\n".into()));
    assert_eq!(read(b"PK\x03\x04\x00\x00"), Contents::Unknown, "a NUL");
    assert_eq!(read(b"\x82\xb1\x82\xf1"), Contents::Unknown, "Shift_JIS");
    assert_eq!(kind("a.tar.gz"), "GZ ファイル");
    assert_eq!(kind("Makefile"), "ファイル");
    assert_eq!(kind("第 1 章. はじめに"), "ファイル");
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
        read(command, Arc::new(vec![b'a'; bytes]), within, &AtomicBool::new(false))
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
        assert_eq!(
            read(endless(), Arc::new(vec![b'a']), WITHIN, &stop),
            Err(Failure::Stopped)
        );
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

    use gasho_gpui::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{Entity, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px, size};
    use serde_json::json;

    use super::super::super::parts::window_for_test;
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::{Root, Screen};
    use super::super::formats::Contents;
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, Stage, csv};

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
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true,
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
                }))
                .expect("a machine"),
            ]
            .into();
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

    /// A process that reads a workbook of two sheets, as `excel.rs` answers one: a cell starts with DEL, or with
    /// U+0080 when it has a number.
    fn two_sheets() -> Command {
        sh(r#"cat > /dev/null
            names='"names":["売上","内訳"]'
            if [ "$0" = 0 ]; then
                printf '{"sheet":{%s,"table":{"rows":["\177題","\177日付\302\200¥1,980"],"widths":[10,6],' "$names"
                printf '"merged":[{"top":0,"left":0,"bottom":0,"right":1}],"cut":false}}}'
            else
                printf '{"sheet":{%s,"table":{"rows":["\177second"],"widths":[6],"merged":[],"cut":true}}}' "$names"
            fi"#)
    }

    fn opened<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, reader);
        sent(&root, cx, "/repo/book.xlsx");
        click(&root, cx, "sent-file-chip");
        (root, cx)
    }

    fn click_tab(root: &Entity<Root>, cx: &mut VisualTestContext, first: bool) {
        let tabs = cx.debug_bounds("file-viewer-sheets").expect("the tabs are drawn");
        let x = if first {
            tabs.left() + px(15.)
        } else {
            tabs.right() - px(15.)
        };
        cx.simulate_click(point(x, tabs.center().y), Modifiers::none());
        redraw(root, cx);
    }

    // Conditions 1 and 5 of #709. What is read of an xlsx and an xls is tried in `excel/tests.rs`.
    #[test]
    fn a_workbook_shows_its_first_sheet_and_the_one_whose_tab_is_pressed() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        let first = [
            "file-viewer-cell A1 題",
            "file-viewer-cell A2 日付",
            "file-viewer-cell B2 ¥1,980",
        ];
        for cell in first {
            assert!(drawn(cx, cell), "{cell}");
        }
        assert!(drawn(cx, "file-viewer-column B") && drawn(cx, "file-viewer-row 2"));
        let title = cx.debug_bounds(first[0]).unwrap();
        let columns = ["file-viewer-column A", "file-viewer-column B"].map(|name| cx.debug_bounds(name).unwrap());
        assert_eq!(
            (title.left(), title.right()),
            (columns[0].left(), columns[1].right()),
            "one cell over both columns"
        );

        click_tab(&root, cx, false);
        assert!(drawn(cx, "file-viewer-cell A1 second"));
        assert!(!drawn(cx, first[1]));
        assert!(drawn(cx, "file-viewer-cut 大きいので、1 行めまで表示しています。"));

        click_tab(&root, cx, true);
        assert!(drawn(cx, first[1]));
        assert_eq!(
            hub.routes().iter().filter(|route| route.starts_with("GET")).count(),
            1,
            "the file is fetched once"
        );
    }

    // Condition 6 of #709.
    #[test]
    fn only_the_rows_near_those_in_view_are_drawn_and_the_headings_stay() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                awk 'BEGIN {
                    printf "{\"sheet\":{\"names\":[\"a\"],\"table\":{\"rows\":["
                    for (i = 1; i <= 100000; i++) printf "%s\"\177r%d\"", (i > 1 ? "," : ""), i
                    printf "],\"widths\":[7],\"merged\":[],\"cut\":false}}}"
                }'"#)
        });
        assert!(drawn(cx, "file-viewer-cell A1 r1"));
        assert!(!drawn(cx, "file-viewer-cell A100 r100"));
        let heading = cx.debug_bounds("file-viewer-column A").unwrap();

        let table = cx.debug_bounds("file-viewer-table").unwrap();
        cx.simulate_event(ScrollEvent {
            position: table.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-24. * 50_000.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A50001 r50001"));
        assert!(drawn(cx, "file-viewer-row 50001"));
        assert!(!drawn(cx, "file-viewer-cell A1 r1"));
        assert!(!drawn(cx, "file-viewer-cell A50100 r50100"));
        assert_eq!(cx.debug_bounds("file-viewer-column A").unwrap(), heading);
    }

    // Condition 7 of #709.
    #[test]
    fn the_cell_pressed_is_copied() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        click(&root, cx, "file-viewer-cell B2 ¥1,980");
        assert!(drawn(cx, "file-viewer-picked B2 ¥1,980"));
        cx.simulate_keystrokes("ctrl-c");
        let copied = |cx: &mut VisualTestContext| cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied(cx).as_deref(), Some("¥1,980"));

        // Pressed at its end, over a column it has no text in, a merged cell is the one it starts in.
        let title = cx.debug_bounds("file-viewer-cell A1 題").unwrap();
        cx.simulate_click(point(title.right() - px(5.), title.center().y), Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-picked A1 題"));
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(copied(cx).as_deref(), Some("題"));
    }

    // Condition 8 of #709.
    #[test]
    fn a_workbook_that_is_refused_says_why_and_the_app_goes_on() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"refused":"パスワードが付いているので、開けません。"}'"#)
        });
        assert!(drawn(cx, "file-viewer-said パスワードが付いているので、開けません。"));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);
    }

    #[test]
    fn a_sheet_that_cannot_be_read_leaves_the_others_as_they_were() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        READER.set(Some(|| sh("kill -SEGV $$")));
        click_tab(&root, cx, false);
        assert!(drawn(
            cx,
            "file-viewer-sheet-said ファイルを開けませんでした。中身を読み取る処理が、途中で止まりました。"
        ));
        click_tab(&root, cx, true);
        assert!(drawn(cx, "file-viewer-cell A1 題"));
        // Its tab reads it again.
        READER.set(Some(two_sheets));
        click_tab(&root, cx, false);
        assert!(drawn(cx, "file-viewer-cell A1 second"));
    }

    // The conditions of 4rtofl/Gasho.GPUI#731, whose values are tried in `csv/tests.rs` and `sort/tests.rs`.

    const FRUIT: &str = "品名,個数\nりんご,10\nみかん,9\nなし,\nぶどう,1200\n";

    /// [`FRUIT`] as a CSV and as a TSV.
    fn fruit() -> [(&'static str, String); 2] {
        [("a.csv", FRUIT.to_owned()), ("a.tsv", FRUIT.replace(',', "\t"))]
    }

    /// A process that answers what the app reads `text` into.
    fn reads(read: fn(Vec<u8>, usize) -> Contents, text: &str) -> Command {
        let mut command = sh(r#"cat > /dev/null; printf %s "$0""#);
        command.arg(serde_json::to_string(&read(text.into(), 0)).unwrap());
        command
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

    /// The numbers of the rows of [`FRUIT`] drawn, from the top one down.
    fn rows_drawn(cx: &mut VisualTestContext) -> Vec<usize> {
        let mut rows = Vec::new();
        for (row, selector) in [
            (1, "file-viewer-row 1"),
            (2, "file-viewer-row 2"),
            (3, "file-viewer-row 3"),
            (4, "file-viewer-row 4"),
            (5, "file-viewer-row 5"),
        ] {
            if let Some(at) = cx.debug_bounds(selector) {
                rows.push((f32::from(at.top()), row));
            }
        }
        rows.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        rows.into_iter().map(|(_, row)| row).collect()
    }

    // Conditions 1 and 7. The text edited in the panel is tried in `files_panel.rs`.
    #[test]
    fn a_csv_in_the_file_panel_is_a_table_or_the_text_as_it_was() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        for (path, text) in fruit() {
            read_in_panel(&root, cx, path, &text);
            for part in [
                "panel-file-view",
                "file-viewer-heading 品名",
                "file-viewer-heading 個数",
                "file-viewer-cell B2 10",
            ] {
                assert!(drawn(cx, part), "{path}: {part}");
            }
            assert!(!drawn(cx, "panel-file-text"), "{path}");
            click(&root, cx, "file-source-1");
            assert!(drawn(cx, "panel-file-text"), "{path}");
            assert!(!drawn(cx, "file-viewer-table"), "{path}");
            click(&root, cx, "file-source-0");
            assert!(drawn(cx, "file-viewer-table"), "{path}");
        }
        read_in_panel(&root, cx, "notes.txt", FRUIT);
        assert!(drawn(cx, "panel-file-text"), "a text of another name is no CSV");
        assert!(!drawn(cx, "file-source-0"));
        assert_eq!(hub.routes(), Vec::<String>::new(), "the panel has the text already");
    }

    // Condition 1, of a file of the conversation.
    #[test]
    fn a_csv_of_the_conversation_opens_as_a_table_or_its_text() {
        let hub = hub(&[("a.csv", FRUIT)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(csv::read, FRUIT));
        attached(&root, cx, "a.csv");
        click(&root, cx, "attachment-chip");
        assert!(drawn(cx, "file-viewer-heading 個数"));
        assert!(drawn(cx, "file-viewer-cell B5 1200"));
        assert!(!drawn(cx, "file-viewer-text"));
        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "file-viewer-text"));
        assert!(!drawn(cx, "file-viewer-table"));
        click(&root, cx, "file-source-0");
        assert!(drawn(cx, "file-viewer-table"));
        close(&root, cx);
    }

    // Conditions 3, 4 and 7.
    #[test]
    fn a_heading_pressed_puts_the_rows_in_the_order_of_its_column() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        for (path, text) in fruit() {
            read_in_panel(&root, cx, path, &text);
            assert_eq!(rows_drawn(cx), [2, 3, 4, 5], "{path}: the first is the heading");
            click(&root, cx, "file-viewer-cell B2 10");
            for order in [[3, 2, 5, 4], [5, 2, 3, 4], [2, 3, 4, 5]] {
                click(&root, cx, "file-viewer-heading 個数");
                assert_eq!(rows_drawn(cx), order, "{path}");
                // The cell picked goes with its row.
                assert!(drawn(cx, "file-viewer-picked 2 行め · 個数 10"), "{path}: {order:?}");
            }
            click(&root, cx, "file-viewer-heading 個数");
            click(&root, cx, "file-viewer-cell A5 ぶどう");
            assert!(drawn(cx, "file-viewer-picked 5 行め · 品名 ぶどう"), "{path}");
            cx.simulate_keystrokes("ctrl-c");
            assert_eq!(
                cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
                Some("ぶどう"),
                "{path}"
            );
            // Read again as it was, it is left in the order it is in.
            read_in_panel(&root, cx, path, &text);
            assert_eq!(rows_drawn(cx), [3, 2, 5, 4], "{path}");
        }
    }

    // Conditions 3 and 5.
    #[test]
    fn of_a_long_csv_only_the_rows_near_those_in_view_are_drawn_under_its_heading() {
        let hub = hub(&[("a.csv", "n")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                awk 'BEGIN {
                    printf "{\"table\":{\"headed\":true,\"rows\":[\"\177n\""
                    for (i = 1; i <= 100000; i++) printf ",\"\302\200%d\"", i
                    printf "],\"widths\":[6],\"merged\":[],\"cut\":false}}"
                }'"#)
        });
        sent(&root, cx, "/repo/a.csv");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-cell A2 1"));
        assert!(!drawn(cx, "file-viewer-cell A101 100"));
        let heading = cx.debug_bounds("file-viewer-heading n").unwrap();

        let table = cx.debug_bounds("file-viewer-table").unwrap();
        cx.simulate_event(ScrollEvent {
            position: table.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-24. * 50_000.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A50002 50001"));
        assert!(!drawn(cx, "file-viewer-cell A2 1"));
        assert!(!drawn(cx, "file-viewer-cell A50102 50101"));
        assert_eq!(cx.debug_bounds("file-viewer-heading n").unwrap(), heading, "it stays");

        // From the largest, which are shown at once wherever the table was scrolled to.
        click(&root, cx, "file-viewer-heading n");
        click(&root, cx, "file-viewer-heading n");
        let largest = cx.debug_bounds("file-viewer-cell A100001 100000").expect("it is first");
        assert_eq!(largest.top(), heading.bottom());
        assert!(!drawn(cx, "file-viewer-cell A99901 99900"));
    }

    // Past what is shown as a text, a CSV is a table alone, whatever was picked before.
    #[test]
    fn a_csv_too_large_to_be_a_text_has_no_other_way_to_be_shown() {
        let hub = Server::start(|_| reply(200, &"a,b\n".repeat(300_000)));
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(csv::read, FRUIT));
        root.update(cx, |root, _| root.files.source = true);
        sent(&root, cx, "/repo/a.csv");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-table"));
        assert!(!drawn(cx, "file-source-0"));
    }

    #[test]
    fn a_csv_of_a_heading_alone_shows_it_and_picks_nothing() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.csv", "品名,個数\n");
        click(&root, cx, "file-viewer-heading 個数");
        assert!(drawn(cx, "file-viewer-heading 品名"));
        assert_eq!(rows_drawn(cx), Vec::<usize>::new());
        assert!(!drawn(cx, "file-viewer-picked 2 行め · 品名 "));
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

    // The conditions of 4rtofl/Gasho.GPUI#748. What is read of a database is tried in `sqlite/tests.rs`.

    /// A process that reads a database of two tables, as `sqlite.rs` answers one: `$0` is the part asked for, 1 the
    /// first rows of the first table and 2 those of the second. A cell starts with DEL, with U+0080 when it has a
    /// number, and with U+0081 when it says what is there in place of a value.
    fn two_tables() -> Command {
        sh(r#"cat > /dev/null
            case "$0" in
            0)
                printf '{"tables":{"tables":['
                printf '{"name":"fruit","rows":4,"columns":[{"name":"id","kind":"INTEGER"},{"name":"name","kind":"TEXT"}]},'
                printf '{"name":"orders","rows":1,"columns":[{"name":"code","kind":""}]}],"wal":true}}' ;;
            1)
                printf '{"rows":{"rows":["\302\2001\177りんご","\302\2002\302\201NULL","\302\2003\177NULL","\302\2004"],'
                printf '"widths":[1,6],"merged":[],"cut":false}}' ;;
            2)
                printf '{"rows":{"rows":["\302\201バイナリ 3 B"],"widths":[12],"merged":[],"cut":false}}' ;;
            *) exit 1 ;;
            esac"#)
    }

    fn opened_database<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, reader);
        sent(&root, cx, "/repo/app.db");
        click(&root, cx, "sent-file-chip");
        (root, cx)
    }

    // Conditions 1, 4 and 5.
    #[test]
    fn a_database_shows_its_tables_and_the_rows_of_the_one_pressed() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, two_tables);
        for part in [
            "file-viewer-database-table fruit 4 行",
            "file-viewer-database-table orders 1 行",
            "file-viewer-database-wal",
            "file-viewer-heading id INTEGER",
            "file-viewer-heading name TEXT",
            "file-viewer-cell A1 1",
            "file-viewer-cell B1 りんご",
            // Nothing, a text of the same letters, and an empty one.
            "file-viewer-cell-said B2 NULL",
            "file-viewer-cell B3 NULL",
            "file-viewer-row 4",
        ] {
            assert!(drawn(cx, part), "{part}");
        }
        let column = cx.debug_bounds("file-viewer-heading name TEXT").unwrap();
        let row = cx.debug_bounds("file-viewer-row 4").unwrap();
        cx.simulate_click(point(column.center().x, row.center().y), Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-picked 4 行め · name "));
        click(&root, cx, "file-viewer-cell B1 りんご");
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("りんご")
        );

        click(&root, cx, "file-viewer-database-table orders 1 行");
        assert!(drawn(cx, "file-viewer-heading code"));
        assert!(drawn(cx, "file-viewer-cell-said A1 バイナリ 3 B"));
        assert!(!drawn(cx, "file-viewer-cell B1 りんご"));
        click(&root, cx, "file-viewer-database-table fruit 4 行");
        assert!(
            drawn(cx, "file-viewer-picked 1 行め · name りんご"),
            "it is as it was left"
        );
        assert_eq!(
            hub.routes().iter().filter(|route| route.starts_with("GET")).count(),
            1,
            "the file is fetched once"
        );
        assert_eq!(
            tooltip::said_over(cx, "file-viewer-database-table fruit 4 行").map(|(said, _)| said),
            Some("fruit".to_owned()),
            "a name cut short is said whole, over the Viewer"
        );
        close(&root, cx);
    }

    /// A process that reads a table of a million numbers, from 1 up: those of the part asked for alone, as `sqlite.rs`
    /// takes its number (`Ask`).
    fn million() -> Command {
        sh(r#"cat > /dev/null
            if [ "$0" = 0 ]; then
                printf '{"tables":{"tables":[{"name":"log","rows":1000000,'
                printf '"columns":[{"name":"n","kind":"INTEGER"}]}],"wal":false}}'
                exit
            fi
            awk -v asked="$0" 'BEGIN {
                part = int((asked - 1) / 4294967296)
                sort = int((asked - 1) / 65536) % 65536
                printf "{\"rows\":{\"rows\":["
                for (i = 1; i <= 1000; i++) {
                    n = part * 1000 + i
                    printf "%s\"\302\200%d\"", (i > 1 ? "," : ""), (sort == 2 ? 1000001 - n : n)
                }
                printf "],\"widths\":[7],\"merged\":[],\"cut\":false}}"
            }'"#)
    }

    fn scroll(root: &Entity<Root>, cx: &mut VisualTestContext, rows: f32) {
        let table = cx.debug_bounds("file-viewer-table").unwrap();
        cx.simulate_event(ScrollEvent {
            position: table.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-24. * rows))),
            ..ScrollEvent::default()
        });
        redraw(root, cx);
    }

    // Condition 2.
    #[test]
    fn of_a_table_of_a_million_rows_the_first_are_drawn_and_the_others_as_they_are_scrolled_to() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, million);
        assert!(drawn(cx, "file-viewer-database-table log 1,000,000 行"));
        assert!(drawn(cx, "file-viewer-cell A1 1"));
        assert!(!drawn(cx, "file-viewer-cell A1001 1001"));
        let heading = cx.debug_bounds("file-viewer-heading n INTEGER").unwrap();

        scroll(&root, cx, 990.);
        assert!(drawn(cx, "file-viewer-cell A991 991"));
        assert!(drawn(cx, "file-viewer-cell A1001 1001"), "the part after the first");
        scroll(&root, cx, 500_000.);
        assert!(drawn(cx, "file-viewer-cell A500991 500991"));
        assert!(!drawn(cx, "file-viewer-cell A991 991"));
        assert_eq!(cx.debug_bounds("file-viewer-heading n INTEGER").unwrap(), heading);
    }

    // Condition 3: the largest number is in the last part, which was not read.
    #[test]
    fn a_heading_pressed_puts_the_rows_of_a_database_in_order_with_those_not_read_yet() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, million);
        scroll(&root, cx, 5_000.);
        click(&root, cx, "file-viewer-heading n INTEGER");
        assert!(drawn(cx, "file-viewer-cell A1 1"), "from the first of them");
        click(&root, cx, "file-viewer-heading n INTEGER");
        assert!(drawn(cx, "file-viewer-cell A1 1000000"));
        assert!(drawn(cx, "file-viewer-cell A2 999999"));
        assert!(!drawn(cx, "file-viewer-cell A1 1"));
        scroll(&root, cx, 5_000.);
        assert!(drawn(cx, "file-viewer-cell A5001 995000"));
        click(&root, cx, "file-viewer-heading n INTEGER");
        assert!(drawn(cx, "file-viewer-cell A1 1"), "as they are in the file");
    }

    // Conditions 7 and 8.
    #[test]
    fn a_database_that_is_refused_says_why_and_the_app_goes_on() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"refused":"壊れています。"}'"#)
        });
        assert!(drawn(cx, "file-viewer-said 壊れています。"));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);
        READER.set(Some(two_tables));
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-cell B1 りんご"), "the next one opens");
    }

    // Condition 8, of a database broken in one of its tables.
    #[test]
    fn rows_that_cannot_be_read_are_said_so_and_the_others_are_shown() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, million);
        READER.set(Some(|| sh("kill -SEGV $$")));
        scroll(&root, cx, 5_000.);
        assert!(drawn(cx, "file-viewer-cut 読み取れなかった行があります。"));
        assert!(drawn(cx, "file-viewer-row 5001"));
        scroll(&root, cx, -5_000.);
        assert!(drawn(cx, "file-viewer-cell A1 1"));

        close(&root, cx);
        READER.set(Some(|| {
            sh(r#"cat > /dev/null; printf '{"tables":{"tables":[{"name":"a","rows":null,"columns":[]}],"wal":false}}'"#)
        }));
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-database-said この表の行は、読み取れませんでした。"
        ));
    }

    #[test]
    fn a_database_without_tables_says_so() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (_, cx) = opened_database(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"tables":{"tables":[],"wal":true}}'"#)
        });
        assert!(drawn(cx, "file-viewer-database-said 表がありません。"));
        assert!(drawn(cx, "file-viewer-database-wal"));
    }
}
