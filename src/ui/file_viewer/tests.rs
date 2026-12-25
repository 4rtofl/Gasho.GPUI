// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it.

use super::formats::{Contents, Format, kind};
use super::local::{is_program, keep, keep_in, local_name, sweep};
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

#[test]
fn a_file_kept_for_another_app_goes_after_a_week_unused_and_nothing_else_goes_with_it() {
    use std::fs;
    use std::io::Write as _;
    use std::time::{Duration, SystemTime};

    let day = Duration::from_secs(24 * 60 * 60);
    let now = SystemTime::now();
    let temp = std::env::temp_dir().join(format!("gasho-gpui-kept-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir(&temp).unwrap();

    assert!(keep_in(&temp, "a.zip", |_| Err::<u64, _>("gone")).is_err());
    assert_eq!(
        fs::read_dir(&temp).unwrap().count(),
        0,
        "one not saved leaves no folder"
    );

    let unused = keep_in(&temp, "資料.zip", |to| fs::write(to, b"PK").map(|()| 2)).unwrap();
    let read_later = keep_in(&temp, "a.pdf", |to| {
        let mut file = fs::File::create(to)?;
        file.write_all(b"%PDF")?;
        file.set_times(fs::FileTimes::new().set_accessed(now + 5 * day))?;
        Ok::<u64, std::io::Error>(4)
    })
    .unwrap();
    // Folders of others, some by a name close to those of the files kept, and what is no folder by such a name.
    let folders = [
        "gasho-gpui-1",
        "gasho-opened-notes",
        "gasho-opened-1-x-1",
        "gasho-opened-1-1-1-1",
    ];
    for name in folders {
        fs::create_dir(temp.join(name)).unwrap();
        fs::write(temp.join(name).join("a.txt"), b"x").unwrap();
    }
    fs::write(temp.join("gasho-opened-1-1-1"), b"x").unwrap();
    let link = temp.join("gasho-opened-2-2-2");
    #[cfg(unix)]
    std::os::unix::fs::symlink(temp.join("gasho-gpui-1"), &link).unwrap();

    for (days, unused_stays, read_later_stays) in [(6u32, true, true), (8, false, true), (13, false, false)] {
        sweep(&temp, now + days * day);
        for (file, stays) in [(&unused, unused_stays), (&read_later, read_later_stays)] {
            assert_eq!(file.exists(), stays, "{file:?} after {days} days");
            assert_eq!(
                file.parent().unwrap().exists(),
                stays,
                "the folder of {file:?} after {days} days"
            );
        }
        for name in folders {
            assert!(temp.join(name).join("a.txt").exists(), "{name} after {days} days");
        }
        assert!(temp.join("gasho-opened-1-1-1").exists(), "after {days} days");
        assert_eq!(link.is_symlink(), cfg!(unix), "after {days} days");
    }
    let _ = fs::remove_dir_all(&temp);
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

    use gasho_gpui::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{
        Entity, Focusable, Modifiers, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px, size,
    };
    use serde_json::json;

    use super::super::super::INPUT;
    use super::super::super::focus_ring;
    use super::super::super::parts::{painted_boxes, window_for_test};
    use super::super::super::tab_stops::session_tests::{
        at, press_and_let_go, round_from_the_box, session, settle, tab, tab_to, tab_until,
    };
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::{Root, Screen};
    use super::super::formats::Contents;
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, Stage, field, json};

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

    // As an image's (`tab_stops/conversation_tests.rs`): the Viewer takes the keys as it opens, Tab goes round its buttons
    // alone, and as it closes the file it was opened from has the keys again.
    #[test]
    fn a_file_opened_by_a_key_is_opened_elsewhere_saved_and_closed_by_the_keys_alone() {
        let hub = hub(&[("a.zip", "PK\u{3}\u{4}")]);
        READER.set(Some(no_text));
        let text = format!("見て\n@{ATTACHED}a.zip");
        let entries = json!([{"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]}]);
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, entries, json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
        });
        let chip = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), "viewer:close", "the first of its buttons");
        for button in ["viewer:open-elsewhere", "viewer:save", "viewer:close"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), button);
        }

        tab(&root, cx, false);
        press_and_let_go(&root, cx, "space");
        settle(&root, cx);
        let file = cx.opened_path().expect("the OS is asked to open it");
        assert_eq!(file.file_name().unwrap(), "a.zip");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
        assert_eq!(at(&root, cx), "viewer:open-elsewhere", "it keeps the keys");

        tab(&root, cx, false);
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
        assert_eq!(at(&root, cx), "viewer:save", "it keeps the keys");

        tab(&root, cx, false);
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), chip);
    }

    // The conversation is seen, dimmed, through the ground of the window, which had it run into these words.
    #[test]
    fn what_is_said_in_place_of_the_contents_is_on_a_ground_of_its_own() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-said この形式の中身は表示できません。"));
        // Once it has faded in.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn").size;
        let boxes = painted_boxes(cx);
        let opaque = boxes.iter().any(|b| {
            (b.bounds.size.width - stage.width).abs() < px(1.)
                && (b.bounds.size.height - stage.height).abs() < px(1.)
                && b.ground & 0xff == 0xff
        });
        assert!(opaque, "{stage:?} in {boxes:?}");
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

    // Condition 7: a file opened after another is not drawn as that one while it is read.
    #[test]
    fn the_tree_of_a_file_goes_with_it_and_comes_back_with_it() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.json", JSON);
        assert!(drawn(cx, "json-row ok = true"));
        root.update(cx, |root, cx| root.open_file("b.json".into(), cx));
        redraw(&root, cx);
        assert!(!drawn(cx, "json-tree"), "b.json is being read");
        root.update(cx, |root, cx| root.open_file("a.json".into(), cx));
        redraw(&root, cx);
        assert!(drawn(cx, "json-row ok = true"), "as it was read before");
    }

    // A log is written on, and its working server connects again, while it is read in the panel.
    #[test]
    fn a_file_read_again_with_more_in_it_stays_open_and_searched_as_it_was() {
        let line = |level: &str| format!("{{\"level\":\"{level}\",\"at\":{{\"line\":3}}}}\n");
        let log = line("info") + &line("warn") + &line("info");
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.jsonl", &log);
        assert!(drawn(cx, "json-row 2: = {2}"), "each line is a row in the panel too");
        click(&root, cx, "json-row 2: = {2}");
        click(&root, cx, "json-row 2:at = {1}");
        search(&root, cx);
        cx.simulate_input("info");
        redraw(&root, cx);
        cx.simulate_keystrokes("enter");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 2 / 2"));

        read_in_panel(&root, cx, "a.jsonl", &(log + &line("info")));
        assert!(drawn(cx, "json-row 4: = {2}"), "the line written since");
        assert!(drawn(cx, "json-row 2:at.line = 3"), "what was opened stays open");
        assert!(drawn(cx, "json-row 3:level = \"info\""), "and so does what was found");
        assert!(drawn(cx, "json-found 2 / 3"));
        cx.simulate_input("x");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 見つかりません"), "the search keeps the keys");
    }

    // It may be written in parts, or saved with a mistake in it.
    #[test]
    fn a_tree_is_as_it_was_once_what_broke_its_grammar_is_mended() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.json", r#"{"a":{"b":{"c":1}},"n":"needle"}"#);
        click(&root, cx, "json-row a = {1}");
        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        read_in_panel(&root, cx, "a.json", r#"{"a":{"b":"#);
        assert!(!drawn(cx, "json-tree"));
        read_in_panel(&root, cx, "a.json", r#"{"a":{"b":{"c":2}},"n":"needle"}"#);
        assert!(drawn(cx, "json-row a = {1}"));
        assert!(!drawn(cx, "json-row a.b = {1}"), "it was closed");
        assert!(drawn(cx, "json-found 1 / 1"));
    }

    #[test]
    fn what_was_opened_to_show_what_was_found_for_less_closes_as_more_is_typed() {
        const LOG: &str = "{\"level\":\"info\"}\n{\"level\":\"warn\"}\n{\"level\":\"error\"}\n";
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.jsonl", LOG);
        click(&root, cx, "json-row 2: = {1}");
        search(&root, cx);
        cx.simulate_input("e");
        redraw(&root, cx);
        assert!(drawn(cx, "json-row 1:level = \"info\""));
        cx.simulate_input("rr");
        redraw(&root, cx);
        assert!(drawn(cx, "json-row 3:level = \"error\""));
        assert!(!drawn(cx, "json-row 1:level = \"info\""));
        assert!(drawn(cx, "json-row 2:level = \"warn\""), "the person opened this one");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(
            drawn(cx, "json-row 3:level = \"error\""),
            "what was found is there to be read"
        );
    }

    // Condition 3, of what a row has no room for.
    #[test]
    fn what_is_found_far_in_a_long_value_is_seen_and_the_pointer_has_the_rest_of_it() {
        let value = format!("{}needle{}", "x".repeat(700), "y".repeat(50));
        let text = format!(r#"{{"message":"{value}","short":"needle"}}"#);
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.json", &text);
        let row: &'static str = format!("json-row message = \"{}…\"", "x".repeat(600)).leak();
        let said = tooltip::said_over(cx, row).map(|(said, _)| said);
        assert_eq!(said, Some(format!("\"{value}\"")), "all of what is cut");
        cx.simulate_resize(size(px(13_000.), px(900.)));
        redraw(&root, cx);
        assert!(
            tooltip::said_over(cx, row).is_some(),
            "with room left for more than a row has"
        );
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        assert_eq!(tooltip::said_over(cx, "json-row short = \"needle\""), None);
        let covered = "z".repeat(44);
        read_in_panel(&root, cx, "b.json", &format!(r#"{{"a":"{covered}"}}"#));
        let row: &'static str = format!("json-row a = \"{covered}\"").leak();
        assert_eq!(
            tooltip::said_over(cx, row).map(|(said, _)| said),
            Some(format!("\"{covered}\"")),
            "what copies the row is over the end of it"
        );
        read_in_panel(&root, cx, "a.json", &text);

        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 1 / 2"));
        let seen: &'static str = format!("json-shown …{}needle{}\"", "x".repeat(8), "y".repeat(50)).leak();
        assert!(drawn(cx, seen));
        cx.simulate_keystrokes("enter");
        redraw(&root, cx);
        assert!(!drawn(cx, seen), "the other is shown now");
        assert!(!drawn(cx, "json-shown …needle\""), "and is seen as it is");

        // As long as a picture written in a JSON, which is looked through away from the window.
        let picture = format!(r#"{{"picture":"{}needle"}}"#, "x".repeat(300_000));
        read_in_panel(&root, cx, "c.json", &picture);
        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        let seen: &'static str = format!("json-shown …{}needle\"", "x".repeat(8)).leak();
        assert!(drawn(cx, seen));
    }

    // The tree is as high as its rows until there are more than it has room for.
    #[test]
    fn what_is_found_is_seen_in_a_low_window_as_the_tree_gets_higher_for_it() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(1400.), px(320.)));
        let text = format!("{{\"a\":1}}\n{{\"list\":[{}\"needle\"]}}\n", "7,".repeat(30));
        read_in_panel(&root, cx, "a.jsonl", &text);
        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(&root, cx);
        let panel = cx.debug_bounds("panel-content").expect("the panel is open");
        let row = cx
            .debug_bounds("json-row 2:list[30] = \"needle\"")
            .expect("it is opened to");
        assert!(
            row.top() >= panel.top() && row.bottom() <= panel.bottom(),
            "{row:?} in {panel:?}"
        );
    }

    // The panel is 560px wide in this window, and 380px in the narrower one.
    #[test]
    fn what_is_found_is_seen_however_it_is_written_and_however_narrow_its_row_is() {
        let far = "x".repeat(80);
        let text = json!({
            "quotes": format!("{}needle", "\"".repeat(40)),
            "apart": format!("{far}か\u{3099}"),
            "break": format!("{far}\n"),
            "one": format!("{far}㈱"),
            "terminationMessagePath": format!("{}narrow", "あ".repeat(60)),
        });
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.json", &text.to_string());
        let shown = |cx: &mut VisualTestContext, said: String| drawn(cx, format!("json-shown {said}\"").leak());
        let x = "x".repeat(8);
        for (query, said) in [
            ("needle", format!("…{}needle", r#"\""#.repeat(8))),
            ("が", format!("…{x}か\u{3099}")),
            (r"x\n", format!(r"…{x}x\n")),
            ("株", format!("…{x}㈱")),
        ] {
            search(&root, cx);
            cx.simulate_input(query);
            redraw(&root, cx);
            assert!(drawn(cx, "json-found 1 / 1"), "{query}");
            assert!(shown(cx, said), "{query}");
            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
        }

        cx.simulate_resize(size(px(900.), px(900.)));
        search(&root, cx);
        cx.simulate_input("narrow");
        redraw(&root, cx);
        let before = (0..=8).find(|&before| shown(cx, format!("…{}narrow", "あ".repeat(before))));
        assert!(before.is_some_and(|before| before < 8), "as many as leave room for it");
    }

    #[test]
    fn what_is_found_stays_in_view_as_the_panel_gets_narrower() {
        let text = format!(r#"{{"url":"{}needle{}"}}"#, "x".repeat(40), "y".repeat(20));
        let moved: &'static str = format!("json-shown …{}needle{}\"", "x".repeat(8), "y".repeat(20)).leak();
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.json", &text);
        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        assert!(!drawn(cx, moved), "there is room for it from the start");
        cx.simulate_resize(size(px(900.), px(900.)));
        redraw(&root, cx);
        assert!(drawn(cx, moved));
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        assert!(!drawn(cx, moved), "as it was");
    }

    #[test]
    fn the_value_shown_of_those_found_stays_so_as_the_file_is_read_again() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.json", r#"{"a":{"y":1},"b":{"x":1}}"#);
        click(&root, cx, "json-row a = {1}");
        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 見つかりません"));
        read_in_panel(&root, cx, "a.json", r#"{"a":{"y":1},"b":{"x":"needle"}}"#);
        assert!(drawn(cx, "json-found 1 / 1"));
        read_in_panel(&root, cx, "a.json", r#"{"a":{"y":"needle"},"b":{"x":"needle"}}"#);
        assert!(drawn(cx, "json-found 2 / 2"), "the same one, with another before it");
        assert!(!drawn(cx, "json-row a.y = \"needle\""), "which is closed");
        read_in_panel(&root, cx, "a.json", r#"{"a":{"y":"needle"},"b":{"x":1}}"#);
        assert!(drawn(cx, "json-found 1 / 1"));
        assert!(
            drawn(cx, "json-row a.y = \"needle\""),
            "opened, the one shown being gone"
        );
    }

    // As the buttons of the Viewer: Tab comes to each part of a tree, but of its rows, which may be many, to one.
    #[test]
    fn a_tree_is_opened_copied_and_searched_by_the_keys_alone() {
        let hub = hub(&[("a.json", JSON)]);
        READER.set(Some(|| reads(json::read, JSON)));
        let text = format!("見て\n@{ATTACHED}a.json");
        let entries = json!([{"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]}]);
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, entries, json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
        });
        tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "json-tree"));
        assert_eq!(at(&root, cx), "viewer:close");
        for stop in [
            "json-search",
            "json-row",
            "json-copy-path",
            "json-copy-value",
            "open-elsewhere",
            "save",
            "close",
        ] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:{stop}"));
        }

        tab_to(&root, cx, "viewer:json-row");
        let rings = focus_ring::drawn::times();
        redraw(&root, cx);
        assert!(focus_ring::drawn::times() > rings, "the row is seen to have the keys");
        let id = "json-row items[0].id = 12345678901234567890";
        press_and_let_go(&root, cx, "enter");
        assert!(!drawn(cx, "json-row items[0] = {2}"), "the first row is closed");
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, id), "and open again");

        press_and_let_go(&root, cx, "down");
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:json-copy-path");
        press_and_let_go(&root, cx, "enter");
        assert_eq!(copied(cx).as_deref(), Some("items[0]"));
        assert!(drawn(cx, id), "the row is not pressed with it");
        press_and_let_go(&root, cx, "down");
        assert_eq!(
            at(&root, cx),
            "viewer:json-row",
            "from what copies a row to the next row"
        );
        tab(&root, cx, false);
        tab(&root, cx, false);
        press_and_let_go(&root, cx, "space");
        assert_eq!(copied(cx).as_deref(), Some("12345678901234567890"));

        tab_to(&root, cx, "viewer:json-search");
        cx.simulate_input("tags");
        redraw(&root, cx);
        assert!(drawn(cx, "json-found 1 / 1"));
        tab_to(&root, cx, "viewer:json-next");
        press_and_let_go(&root, cx, "enter");
        press_and_let_go(&root, cx, "escape");
        settle(&root, cx);
        assert!(!drawn(cx, "json-found 1 / 1"));
        assert_eq!(
            at(&root, cx),
            "viewer:json-search",
            "what goes through those found is gone"
        );
        cx.simulate_input("tags");
        redraw(&root, cx);
        for stop in ["json-previous", "json-next", "json-row", "json-copy-path"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:{stop}"));
        }
        press_and_let_go(&root, cx, "enter");
        assert_eq!(
            copied(cx).as_deref(),
            Some("items[1].tags"),
            "the row found has the keys"
        );
        press_and_let_go(&root, cx, "escape");
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
    }

    #[test]
    fn tab_goes_through_a_tree_of_the_panel_too_and_the_keys_bring_its_rows_into_view() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        READER.set(Some(no_text));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
        });
        read_in_panel(&root, cx, "a.json", &numbers());
        let gone = round_from_the_box(&root, cx, false);
        let tree: Vec<&str> = gone.iter().filter_map(|at| at.strip_prefix("files:json-")).collect();
        assert_eq!(tree, ["search", "row", "copy-path", "copy-value"], "{gone:?}");

        let last = "json-row list[89] = 7";
        let in_view = |cx: &mut VisualTestContext, row: &'static str| {
            let view = cx.debug_bounds("panel-file-view").expect("the tree is drawn");
            let row = cx.debug_bounds(row).expect("the row is drawn");
            row.top() >= view.top() && row.bottom() <= view.bottom()
        };
        tab_to(&root, cx, "files:json-row");
        assert!(in_view(cx, "json-row list = [90]"));
        press_and_let_go(&root, cx, "end");
        assert!(in_view(cx, last));
        assert_eq!(at(&root, cx), "files:json-row");
        press_and_let_go(&root, cx, "home");
        assert!(in_view(cx, "json-row list = [90]"));
        press_and_let_go(&root, cx, "pagedown");
        press_and_let_go(&root, cx, "pagedown");
        assert!(!in_view(cx, "json-row list = [90]"));
        assert!(!in_view(cx, last));

        // The mouse leaves the keys where they are in the tree, which the panel would take.
        search(&root, cx);
        cx.simulate_input("7");
        redraw(&root, cx);
        click(&root, cx, "json-next");
        assert!(drawn(cx, "json-found 2 / 90"));
        assert_eq!(at(&root, cx), "files:json-search");
        press_and_let_go(&root, cx, "enter");
        assert!(drawn(cx, "json-found 3 / 90"));
        press_and_let_go(&root, cx, "escape");
        assert!(!drawn(cx, "json-found 3 / 90"));
        assert!(drawn(cx, "json-tree"), "the panel stays open");

        // A line has no way to it to be copied, which the value inside one has.
        read_in_panel(&root, cx, "a.jsonl", "{\"a\":1}\n{\"a\":2}\n");
        click(&root, cx, "json-row 1: = {1}");
        click(&root, cx, "json-row 1:a = 1");
        tab_to(&root, cx, "files:json-copy-path");
        click(&root, cx, "json-row 2: = {1}");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "files:json-row");
    }

    // ← and → go through the pages of the conversation by the panel.
    #[test]
    fn the_arrows_across_in_a_tree_leave_the_conversation_where_it_is() {
        let hub = hub(&[]);
        let turn = |uuid: &str| json!({"uuid": uuid, "role": "user", "blocks": [{"type": "text", "text": uuid}]});
        let mut app = TestAppContext::single();
        READER.set(Some(no_text));
        let (root, cx) = session(&mut app, true, json!([turn("u1"), turn("u2")]), json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
            let transcript = &mut live.detail.as_mut().expect("the session is open").transcript;
            transcript.turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "u1", "prompt": "u1"}, {"index": 1, "uuid": "u2", "prompt": "u2"}
            ]))
            .expect("the turns");
            transcript.revision += 1;
        });
        let page = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                root.detail_ref().expect("the session is open").paging.current(2)
            })
        };
        read_in_panel(&root, cx, "a.json", JSON);
        tab_to(&root, cx, "files:json-row");
        press_and_let_go(&root, cx, "left");
        assert_eq!(page(cx), 1);
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        redraw(&root, cx);
        press_and_let_go(&root, cx, "left");
        assert_eq!(page(cx), 0, "it has a page before");
    }

    // In a low window the panel scrolls too, for the end of the tree to be seen.
    #[test]
    fn the_row_the_keys_go_to_is_seen_in_a_low_window_too() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        READER.set(Some(no_text));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
        });
        cx.simulate_resize(size(px(1400.), px(480.)));
        read_in_panel(&root, cx, "a.json", &numbers());
        tab_to(&root, cx, "files:json-row");
        for (key, row) in [("end", "json-row list[89] = 7"), ("home", "json-row list = [90]")] {
            press_and_let_go(&root, cx, key);
            let panel = cx.debug_bounds("panel-content").expect("the panel is open");
            let row = cx.debug_bounds(row).expect("the row is drawn");
            assert!(
                row.top() >= panel.top() && row.bottom() <= panel.bottom(),
                "{key}: {row:?} in {panel:?}"
            );
        }
    }

    /// A JSON all of whose rows are open at first, and are more than there is room for.
    fn numbers() -> String {
        format!(r#"{{"list":[{}]}}"#, ["7"; 90].join(","))
    }

    // A low window has no room for the whole panel, which then scrolls too.
    #[test]
    fn the_wheel_moves_the_tree_of_the_panel_and_the_panel_only_from_its_end() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(1400.), px(480.)));
        read_in_panel(&root, cx, "a.json", &numbers());
        let first = "json-row list = [90]";
        let tops = |cx: &mut VisualTestContext| {
            ["panel-file-view", first]
                .map(|selector| f32::from(cx.debug_bounds(selector).expect("it is drawn").top()).round())
        };
        let wheel = |cx: &mut VisualTestContext, by: f32| {
            let position = cx.debug_bounds("panel-file-view").expect("the tree is drawn").center();
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            });
            redraw(&root, cx);
        };
        let [panel, row] = tops(cx);
        wheel(cx, -100.);
        assert_eq!(tops(cx), [panel, row - 100.], "the tree alone");
        wheel(cx, 100.);
        assert_eq!(tops(cx), [panel, row]);
        wheel(cx, -10_000.);
        wheel(cx, -100.);
        assert!(tops(cx)[0] < panel, "from its end on, the panel");
    }

    #[test]
    fn what_steps_through_what_is_found_says_so_wherever_the_tree_is() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
        let said = |cx: &mut VisualTestContext| {
            ["json-previous", "json-next"].map(|button| tooltip::said_over(cx, button).map(|(said, _)| said))
        };
        let labels = ["前へ", "次へ"].map(|label| Some(label.to_owned()));
        read_in_panel(&root, cx, "a.json", JSON);
        assert_eq!(said(cx), labels);
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        assert_eq!(said(cx), labels, "over the Viewer");
    }

    // What copies a row covers the end of it as the pointer is over it, but not what opens it.
    #[test]
    fn a_row_deep_in_a_narrow_panel_can_still_be_opened_by_its_mark() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(900.), px(900.)));
        read_in_panel(&root, cx, "a.json", &format!("{}1{}", "[".repeat(14), "]".repeat(14)));
        let deepest = format!("json-row {} = [1]", "[0]".repeat(12));
        point_at(&root, cx, deepest.leak());
        let copies = format!("json-copy-path {}", "[0]".repeat(12));
        let copies = cx.debug_bounds(copies.leak()).expect("the row is under the pointer");
        let mark = format!("json-mark {}", "[0]".repeat(12));
        let mark = cx.debug_bounds(mark.leak()).expect("it can be opened");
        assert!(mark.right() <= copies.left(), "{mark:?} under {copies:?}");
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
