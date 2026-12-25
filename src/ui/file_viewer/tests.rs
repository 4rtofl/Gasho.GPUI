// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; and those of 4rtofl/Gasho.GPUI#728, on a book.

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
}

#[test]
fn a_book_is_read_as_one_whatever_the_case_of_its_name() {
    for (name, id) in [
        ("a.epub", "epub"),
        ("三つの章.EPUB", "epub"),
        ("a.epub.txt", "text"),
        ("epub", "text"),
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
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
    use serde_json::json;

    use super::super::super::parts::{painted_boxes, window_for_test};
    use super::super::super::tab_stops::session_tests::{at, press_and_let_go, session, settle, tab, tab_until};
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::{Root, Screen};
    use super::super::book::MADE;
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, Stage, epub};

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

    /// A process that reads any file as the app reads `book`, each chapter of it when it is asked for.
    fn as_book(book: &[u8]) -> Command {
        let mut command = sh(r#"cat > /dev/null; shift "$4"; printf %s "$1""#);
        command.arg("sh");
        for chapter in 0..3 {
            command.arg(serde_json::to_string(&epub::read(book.to_vec(), chapter)).unwrap());
        }
        command
    }

    fn three_chapters() -> Command {
        as_book(include_bytes!("../../../tests/fixtures/epub/three-chapters.epub"))
    }

    /// A book of three chapters: one of 1500 paragraphs, one with nothing in it, and one with a picture higher than wide,
    /// and a paragraph of 50 lines at its end.
    fn long_book() -> Command {
        use std::io::Write as _;

        let long: String = (0..1500).map(|i| format!("<p>段落 {i}</p>")).collect();
        let mut picture = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(400, 8000)
            .write_to(&mut picture, image::ImageFormat::Png)
            .unwrap();
        let after = "<p>後</p>".repeat(60);
        let lines: Vec<String> = (0..50).map(|i| format!("行 {i}")).collect();
        let lines = lines.join("<br/>");
        let tall = format!(r#"<p>前</p><img src="tall.png"/>{after}<p>{lines}</p>"#);
        let container = r#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
        let package = r#"<package><manifest><item id="a" href="a.xhtml"/><item id="b" href="b.xhtml"/>
            <item id="c" href="c.xhtml"/></manifest>
            <spine><itemref idref="a"/><itemref idref="b"/><itemref idref="c"/></spine></package>"#;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes) in [
            ("META-INF/container.xml", container.as_bytes()),
            ("book.opf", package.as_bytes()),
            ("a.xhtml", long.as_bytes()),
            ("b.xhtml", "<p></p>".as_bytes()),
            ("c.xhtml", tall.as_bytes()),
            ("tall.png", picture.get_ref().as_slice()),
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        as_book(&zip.finish().unwrap().into_inner())
    }

    /// The wheel turned over the chapter: `down`, how much further down it is then.
    fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext, down: f32) {
        let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn");
        cx.simulate_event(gpui::ScrollEvent {
            position: stage.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-down))),
            ..Default::default()
        });
        redraw(root, cx);
    }

    fn opened_book<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, reader);
        sent(&root, cx, "/repo/book.epub");
        click(&root, cx, "sent-file-chip");
        (root, cx)
    }

    // Condition 1 of #728. What is read of a chapter is tried in `epub/tests.rs`.
    #[test]
    fn a_book_shows_its_title_its_contents_and_the_chapter_pressed_in_them() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, three_chapters);
        for part in [
            "file-viewer-book-title 三つの章の本",
            "file-viewer-book-entry 第一章　朝",
            "file-viewer-book-entry 第二章　昼",
            "file-viewer-book-entry 午後",
            "file-viewer-book-entry 第三章　夜",
            "file-viewer-book-place 1 / 3",
            "file-viewer-book-part 0 0",
            "file-viewer-book-part 0 2",
        ] {
            assert!(drawn(cx, part), "{part}");
        }

        click(&root, cx, "file-viewer-book-entry 第二章　昼");
        assert!(drawn(cx, "file-viewer-book-place 2 / 3"));
        assert!(drawn(cx, "file-viewer-book-part 1 0"));
        assert!(!drawn(cx, "file-viewer-book-part 0 0"));

        // An entry within a chapter goes to its place in it, and the next chapter starts from its top.
        assert!(!drawn(cx, "file-viewer-book-part 1 44"));
        click(&root, cx, "file-viewer-book-entry 午後");
        assert!(drawn(cx, "file-viewer-book-part 1 44"));
        assert!(!drawn(cx, "file-viewer-book-part 1 0"));
        click(&root, cx, "file-viewer-book-next");
        assert!(drawn(cx, "file-viewer-book-place 3 / 3"));
        assert!(drawn(cx, "file-viewer-book-part 2 0"));
        // There is none after the last.
        click(&root, cx, "file-viewer-book-next");
        assert!(drawn(cx, "file-viewer-book-place 3 / 3"));
        click(&root, cx, "file-viewer-book-previous");
        assert!(drawn(cx, "file-viewer-book-part 1 0"));

        assert_eq!(
            hub.routes().iter().filter(|route| route.starts_with("GET")).count(),
            1,
            "the file is fetched once"
        );
        close(&root, cx);
    }

    // Condition 2 of #728.
    #[test]
    fn a_picture_of_a_book_is_drawn_between_the_paragraphs_it_is_between() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, three_chapters);
        click(&root, cx, "file-viewer-book-entry 第二章　昼");
        let [before, picture, after] = [
            "file-viewer-book-part 1 1",
            "file-viewer-book-picture 1 2",
            "file-viewer-book-part 1 3",
        ]
        .map(|part| cx.debug_bounds(part).unwrap_or_else(|| panic!("{part} is drawn")));
        assert_eq!(picture.size, size(px(320.), px(200.)));
        assert!(before.bottom() <= picture.top(), "{before:?} {picture:?}");
        assert!(picture.bottom() <= after.top(), "{picture:?} {after:?}");
    }

    // Condition 3 of #728.
    #[test]
    fn the_text_of_a_book_is_made_larger_and_smaller() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, three_chapters);
        let line = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-book-part 0 1").unwrap().size.height;
        let first = line(cx);
        click(&root, cx, "file-viewer-book-larger");
        let larger = line(cx);
        assert!(larger > first, "{first} to {larger}");
        click(&root, cx, "file-viewer-book-smaller");
        assert_eq!(line(cx), first);
        // The size stays as the chapter changes.
        click(&root, cx, "file-viewer-book-larger");
        click(&root, cx, "file-viewer-book-next");
        click(&root, cx, "file-viewer-book-previous");
        assert_eq!(line(cx), larger);
    }

    // Conditions 4 and 5 of #728.
    #[test]
    fn a_book_with_drm_and_a_broken_one_say_why_they_do_not_open_and_the_next_one_does() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            as_book(include_bytes!("../../../tests/fixtures/epub/drm.epub"))
        });
        assert!(drawn(
            cx,
            "file-viewer-said この電子書籍には DRM が付いているので、開けません。DRM は、コピーを防ぐ仕組みです。"
        ));
        assert!(drawn(cx, "file-viewer-save") && drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);

        READER.set(Some(|| as_book(b"PK\x03\x04")));
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-said ファイルを開けませんでした。壊れているか、EPUB のファイルではありません。"
        ));
        close(&root, cx);

        READER.set(Some(three_chapters));
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-book-part 0 0"));
        // A chapter whose reading crashes leaves the others to be read.
        READER.set(Some(|| sh("kill -SEGV $$")));
        click(&root, cx, "file-viewer-book-next");
        assert!(drawn(
            cx,
            "file-viewer-book-said ファイルを開けませんでした。中身を読み取る処理が、途中で止まりました。"
        ));
        READER.set(Some(three_chapters));
        click(&root, cx, "file-viewer-book-next");
        assert!(drawn(cx, "file-viewer-book-part 2 0"));
    }

    // In a narrow window the contents take the place of the chapter, until one of them is pressed.
    #[test]
    fn the_contents_of_a_book_open_over_its_chapter_in_a_narrow_window() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, three_chapters);
        assert!(!drawn(cx, "file-viewer-book-contents"));
        cx.simulate_resize(size(px(420.), px(800.)));
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-book-part 0 0"));
        assert!(!drawn(cx, "file-viewer-book-entry 第三章　夜"));
        click(&root, cx, "file-viewer-book-contents");
        assert!(!drawn(cx, "file-viewer-book-part 0 0"));
        click(&root, cx, "file-viewer-book-entry 第三章　夜");
        assert!(drawn(cx, "file-viewer-book-part 2 0"));
        assert!(!drawn(cx, "file-viewer-book-entry 第三章　夜"));
    }

    // As a file's buttons (`a_file_opened_by_a_key_…`): the entries of the contents and what is under the chapter are among
    // them.
    #[test]
    fn tab_goes_through_the_contents_and_the_buttons_of_a_book_which_the_keys_press() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, three_chapters);
        tab_until(&root, cx, |at| at == "viewer:close");
        for stop in [
            "viewer:book-entry-0",
            "viewer:book-entry-1",
            "viewer:book-entry-2",
            "viewer:book-entry-3",
            "viewer:book-previous",
            "viewer:book-next",
            "viewer:book-smaller",
            "viewer:book-larger",
            "viewer:open-elsewhere",
            "viewer:save",
            "viewer:close",
        ] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), stop);
        }

        tab_until(&root, cx, |at| at == "viewer:book-entry-1");
        press_and_let_go(&root, cx, "enter");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-book-place 2 / 3"));
        tab_until(&root, cx, |at| at == "viewer:book-next");
        for _ in 0..2 {
            press_and_let_go(&root, cx, "space");
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-book-place 3 / 3"));
            assert_eq!(
                at(&root, cx),
                "viewer:book-next",
                "it keeps the keys at the last chapter"
            );
        }
    }

    // What had the keys is gone with the chapter it was in: gpui gives those of nothing drawn to nobody.
    #[test]
    fn esc_closes_a_book_whose_text_was_pressed_whatever_its_chapter_has() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        click(&root, cx, "file-viewer-book-part 0 1");
        // Not by a button, which would take the keys.
        root.update(cx, |root, cx| root.show_viewed_chapter(1, None, cx));
        redraw(&root, cx);
        assert!(drawn(
            cx,
            "file-viewer-book-said この章には、表示できる本文がありません。"
        ));
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
    }

    // The window's thread lays out what it draws: a chapter may be a whole book.
    #[test]
    fn only_the_parts_of_a_chapter_in_view_are_made() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        MADE.set(0);
        redraw(&root, cx);
        let made = MADE.get();
        assert!((1..300).contains(&made), "{made} for three frames");
        // Nor as the window's width changes.
        MADE.set(0);
        cx.simulate_resize(size(px(1100.), px(900.)));
        redraw(&root, cx);
        let made = MADE.get();
        assert!((1..400).contains(&made), "{made} for another width");
        assert!(drawn(cx, "file-viewer-book-part 0 0"));
    }

    #[test]
    fn a_long_chapter_scrolls_to_its_end_and_back_without_a_jump() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        let is_at = |cx: &mut VisualTestContext, part, top: f32| {
            let part = cx.debug_bounds(part).expect("the part is in view");
            // It may be drawn on another pixel.
            assert!((f32::from(part.top()) - top).abs() <= 1., "{part:?}, not at {top}");
        };
        let top = |cx: &mut VisualTestContext, part| f32::from(cx.debug_bounds(part).expect("it is in view").top());
        let first = top(cx, "file-viewer-book-part 0 5");
        scrolled(&root, cx, 60.);
        is_at(cx, "file-viewer-book-part 0 5", first - 60.);

        scrolled(&root, cx, 10_000_000.);
        assert!(drawn(cx, "file-viewer-book-part 0 1499"));
        let near = top(cx, "file-viewer-book-part 0 1490");
        // Up again, among parts that were not drawn before.
        scrolled(&root, cx, -120.);
        is_at(cx, "file-viewer-book-part 0 1490", near + 120.);
        scrolled(&root, cx, -10_000_000.);
        is_at(cx, "file-viewer-book-part 0 5", first);
    }

    #[test]
    fn the_text_picked_in_a_book_is_copied_also_once_it_is_scrolled_out_of_view() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        let part = |cx: &mut VisualTestContext, part| cx.debug_bounds(part).expect("it is in view");
        let from = part(cx, "file-viewer-book-part 0 1");
        cx.simulate_click(gpui::point(from.left() + px(1.), from.center().y), Modifiers::none());
        redraw(&root, cx);
        scrolled(&root, cx, 3000.);
        assert!(!drawn(cx, "file-viewer-book-part 0 1"));
        // Pages further down, the end of the pick.
        let named = |i: usize| -> &'static str { format!("file-viewer-book-part 0 {i}").leak() };
        let first = (2..1500).find(|i| drawn(cx, named(*i))).expect("parts are in view");
        let to = part(cx, named(first + 3));
        cx.simulate_click(gpui::point(to.right() - px(1.), to.center().y), Modifiers::shift());
        redraw(&root, cx);
        scrolled(&root, cx, 3000.);
        cx.simulate_keystrokes("ctrl-c");
        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("it is copied");
        let copied: Vec<&str> = copied.split("\n\n").collect();
        let picked: Vec<String> = (1..=first + 3).map(|i| format!("段落 {i}")).collect();
        assert_eq!(copied, picked);
    }

    #[test]
    fn a_pick_over_a_long_chapter_does_not_have_all_of_it_made_with_each_frame() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        let from = cx.debug_bounds("file-viewer-book-part 0 1").expect("it is in view");
        cx.simulate_click(gpui::point(from.left() + px(1.), from.center().y), Modifiers::none());
        redraw(&root, cx);
        scrolled(&root, cx, 10_000_000.);
        let to = cx.debug_bounds("file-viewer-book-part 0 1490").expect("it is in view");
        cx.simulate_click(gpui::point(to.right() - px(1.), to.center().y), Modifiers::shift());
        MADE.set(0);
        redraw(&root, cx);
        let made = MADE.get();
        assert!((1..300).contains(&made), "{made} for three frames");
        cx.simulate_keystrokes("ctrl-c");
        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .expect("it is copied");
        let copied: Vec<&str> = copied.split("\n\n").collect();
        assert_eq!((copied.len(), copied[1], copied[1489]), (1490, "段落 2", "段落 1490"));
    }

    // It is drawn in parts of 40 lines, each as a paragraph of its own.
    #[test]
    fn the_lines_of_a_long_paragraph_are_copied_as_they_are() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        click(&root, cx, "file-viewer-book-entry 章 3");
        scrolled(&root, cx, 10_000_000.);
        let [before, after] = ["file-viewer-book-part 2 62", "file-viewer-book-part 2 63"]
            .map(|part| cx.debug_bounds(part).expect("it is in view"));
        let from = gpui::point(before.left() + px(1.), before.bottom() - px(5.));
        cx.simulate_click(from, Modifiers::none());
        let to = gpui::point(after.right() - px(1.), after.top() + px(5.));
        cx.simulate_click(to, Modifiers::shift());
        redraw(&root, cx);
        cx.simulate_keystrokes("ctrl-c");
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("行 39\n行 40"));
    }

    #[test]
    fn a_picture_much_higher_than_wide_is_wide_enough_to_be_read() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        click(&root, cx, "file-viewer-book-entry 章 3");
        let picture = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-book-picture 2 1").map(|at| at.size);
        assert_eq!(picture(cx), Some(size(px(400.), px(8000.))));
    }

    // What reads a chapter stops as another is gone to, and as the Viewer closes.
    #[test]
    fn a_chapter_gone_from_is_read_no_more() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, three_chapters);
        let reading = |root: &mut Root, chapter, cx: &mut gpui::Context<Root>| {
            root.show_viewed_chapter(chapter, None, cx);
            root.viewed_chapter_reading().expect("the chapter is read")
        };
        let [second, third] = [1, 2].map(|chapter| root.update(cx, |root, cx| reading(root, chapter, cx)));
        assert!(second.load(Ordering::Relaxed) && !third.load(Ordering::Relaxed));
        root.update(cx, |root, cx| root.close_viewer(cx));
        assert!(third.load(Ordering::Relaxed));
    }
}
