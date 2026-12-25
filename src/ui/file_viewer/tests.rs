// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; and those of 4rtofl/Gasho.GPUI#729, on a sound.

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
fn a_sound_is_read_as_one_whatever_the_case_of_its_name() {
    for (name, id) in [
        ("a.mp3", "audio"),
        ("a.wav", "audio"),
        ("a.m4a", "audio"),
        ("録音.FLAC", "audio"),
        ("a.mp3.txt", "text"),
        ("mp3", "text"),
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
    use std::cell::RefCell;
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use gasho_gpui::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};
    use serde_json::json;

    use super::super::super::parts::{painted_boxes, window_for_test};
    use super::super::super::tab_stops::session_tests::{at, press_and_let_go, session, settle, tab, tab_until};
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::{Root, Screen};
    use super::super::output::DEVICE;
    use super::super::playback::{Shared, lock};
    use super::super::reader::READER;
    use super::super::sound::TICK;
    use super::super::{MAX_BYTES, Stage};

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

    /// A process that reads a sound of ten seconds, as `audio.rs` answers one: 8,000 frames a second, all at a quarter
    /// of the loudest.
    fn ten_seconds() -> Command {
        sh(r#"cat > /dev/null
            if [ "$0" = 0 ]; then
                printf '{"sound":{"rate":8000,"frames":80000,"peaks":[64,64,64,64]}}'
            else
                awk 'BEGIN {
                    printf "{\"samples\":[8192"
                    for (i = 1; i < 160000; i++) printf ",8192"
                    printf "]}"
                }'
            fi"#)
    }

    thread_local! {
        /// The sound given to the device of a test, and what tells it to stop.
        static PLAYED: RefCell<Option<(Shared, Arc<AtomicBool>)>> = const { RefCell::new(None) };
    }

    fn device(playback: Shared, stop: Arc<AtomicBool>) -> Result<(), String> {
        PLAYED.set(Some((playback, stop)));
        Ok(())
    }

    /// The device, which holds 80ms of the sound, is given `seconds` more of it: how loud they are. The window then has
    /// the time to look at where it is.
    fn hear(root: &Entity<Root>, cx: &mut VisualTestContext, seconds: f32) -> f32 {
        let mut out = vec![0.; (seconds * 8000.) as usize * 2];
        PLAYED.with_borrow(|played| {
            let (playback, _) = played.as_ref().expect("the device was given a sound");
            lock(playback).fill(&mut out, 2, 8000, 640);
        });
        for _ in 0..2 {
            cx.executor().advance_clock(TICK);
            redraw(root, cx);
        }
        out.iter().fold(0_f32, |loudest, side| loudest.max(side.abs()))
    }

    fn stopped() -> bool {
        PLAYED.with_borrow(|played| {
            let (playback, stop) = played.as_ref().expect("the device was given a sound");
            stop.load(Ordering::Relaxed) && !lock(playback).playing
        })
    }

    /// The window with the sound of ten seconds open in the Viewer.
    fn with_sound<'a>(app: &'a mut TestAppContext, hub: &Server) -> (Entity<Root>, &'a mut VisualTestContext) {
        DEVICE.set(Some(device));
        let (root, cx) = window(app, hub, ten_seconds);
        sent(&root, cx, "/repo/a.mp3");
        click(&root, cx, "sent-file-chip");
        (root, cx)
    }

    /// Presses the waveform `along` of the way.
    fn press_wave(root: &Entity<Root>, cx: &mut VisualTestContext, along: f32) {
        let wave = cx.debug_bounds("file-viewer-wave").expect("the waveform is drawn");
        let at = point(wave.left() + wave.size.width * along, wave.center().y);
        cx.simulate_click(at, Modifiers::none());
        redraw(root, cx);
    }

    // Conditions 1 and 2 of #729. What is read of each format is tried in `audio/tests.rs`, and what a device plays in
    // `playback/tests.rs`.
    #[test]
    fn a_sound_shows_its_length_and_its_waveform_and_plays_pauses_and_goes_where_it_is_pressed() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        assert!(drawn(cx, "file-viewer-facts MP3 ファイル · 3 B"));
        assert!(drawn(cx, "file-viewer-wave"));
        assert!(drawn(cx, "player-time 0:00 / 0:10"));

        click(&root, cx, "player-play");
        assert_eq!(hear(&root, cx, 2.1), 0.25);
        assert!(drawn(cx, "player-time 0:02 / 0:10"));

        click(&root, cx, "player-play");
        assert!(stopped());
        assert_eq!(hear(&root, cx, 2.), 0., "paused");
        assert!(drawn(cx, "player-time 0:02 / 0:10"));

        press_wave(&root, cx, 0.55);
        assert!(drawn(cx, "player-time 0:05 / 0:10"));
        assert_eq!(hear(&root, cx, 1.), 0., "still paused");
        click(&root, cx, "player-play");
        assert_eq!(hear(&root, cx, 1.1), 0.25);
        assert!(drawn(cx, "player-time 0:06 / 0:10"), "from where it was pressed");

        assert_eq!(hear(&root, cx, 10.), 0.25);
        assert!(drawn(cx, "player-time 0:10 / 0:10"));
        assert!(!stopped(), "the device is still to play the end of it");
        assert_eq!(hear(&root, cx, 0.02), 0.);
        assert!(stopped(), "it ends");
        assert_eq!(
            hub.routes().iter().filter(|route| route.starts_with("GET")).count(),
            1,
            "the file is fetched once"
        );
    }

    #[test]
    fn a_sound_plays_as_fast_and_as_loud_as_is_picked() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        click(&root, cx, "player-play");
        click(&root, cx, "player-speed 2×");
        hear(&root, cx, 2.1);
        assert!(drawn(cx, "player-time 0:04 / 0:10"));

        let volume = cx.debug_bounds("player-volume").expect("the volume is drawn");
        cx.simulate_click(point(volume.left() + px(2.), volume.center().y), Modifiers::none());
        redraw(&root, cx);
        // What was made ready at the volume before is not in it.
        assert_eq!(hear(&root, cx, 1.), 0.);
        assert!(drawn(cx, "player-time 0:06 / 0:10"));
    }

    // The pointer goes past the ends of the waveform, and over the volume under it.
    #[test]
    fn a_waveform_dragged_along_is_followed_outside_it_and_nothing_else_is_moved() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        let wave = cx.debug_bounds("file-viewer-wave").expect("the waveform is drawn");
        let volume = cx.debug_bounds("player-volume").expect("the volume is drawn");
        let thumb = cx.debug_bounds("player-volume-thumb").expect("the volume is drawn");
        let left = Some(MouseButton::Left);
        cx.simulate_mouse_down(wave.center(), MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        for (to, time) in [
            (point(wave.left() - px(10.), wave.center().y), "player-time 0:00 / 0:10"),
            (point(wave.center().x, wave.top() - px(40.)), "player-time 0:05 / 0:10"),
            (
                point(wave.right() + px(10.), wave.center().y),
                "player-time 0:10 / 0:10",
            ),
        ] {
            cx.simulate_mouse_move(to, left, Modifiers::none());
            redraw(&root, cx);
            assert!(drawn(cx, time), "{time}");
        }
        cx.simulate_mouse_move(volume.center(), left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(cx.debug_bounds("player-volume-thumb"), Some(thumb), "the volume stays");

        // Let go of outside it, it is followed no more, not even by a press that began elsewhere.
        let middle = point(wave.center().x, wave.top() - px(40.));
        cx.simulate_mouse_move(middle, left, Modifiers::none());
        cx.simulate_mouse_up(middle, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(wave.origin, left, Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "player-time 0:05 / 0:10"));

        // Nor does one move the volume.
        cx.simulate_mouse_move(volume.center(), left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(cx.debug_bounds("player-volume-thumb"), Some(thumb), "the volume stays");
    }

    #[test]
    fn a_sound_dragged_along_as_it_plays_goes_on_where_it_is_let_go() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        click(&root, cx, "player-play");
        assert_eq!(hear(&root, cx, 1.), 0.25);
        let wave = cx.debug_bounds("file-viewer-wave").expect("the waveform is drawn");
        let left = Some(MouseButton::Left);
        cx.simulate_mouse_down(wave.center(), MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        // Held where it is, or past its end, it does not stop, nor go on.
        for (to, time) in [
            (wave.center(), "player-time 0:05 / 0:10"),
            (
                wave.center() + point(wave.size.width, px(0.)),
                "player-time 0:10 / 0:10",
            ),
            (wave.center(), "player-time 0:05 / 0:10"),
        ] {
            cx.simulate_mouse_move(to, left, Modifiers::none());
            assert_eq!(hear(&root, cx, 1.), 0.);
            assert!(drawn(cx, time), "{time}");
        }
        cx.simulate_mouse_up(wave.center(), MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(hear(&root, cx, 1.1), 0.25);
        assert!(drawn(cx, "player-time 0:06 / 0:10"));

        // Let go of where the window is not told, it goes on once the pointer is back.
        cx.simulate_mouse_down(wave.center(), MouseButton::Left, Modifiers::none());
        assert_eq!(hear(&root, cx, 0.5), 0.);
        cx.simulate_mouse_move(wave.center(), None, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(hear(&root, cx, 0.5), 0.25);

        // The volume is followed past its ends too, and the sound plays all along.
        let volume = cx.debug_bounds("player-volume").expect("the volume is drawn");
        cx.simulate_mouse_down(volume.center(), MouseButton::Left, Modifiers::none());
        for (away, loud) in [(-200., 0.), (200., 0.25)] {
            cx.simulate_mouse_move(volume.center() + point(px(away), px(0.)), left, Modifiers::none());
            redraw(&root, cx);
            assert_eq!(hear(&root, cx, 0.5), loud, "{away}");
        }
        close(&root, cx);
    }

    // The mouse opened it, and pressed nothing in it.
    #[test]
    fn space_plays_a_sound_as_it_opens() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        cx.simulate_keystrokes("right");
        redraw(&root, cx);
        assert!(drawn(cx, "player-time 0:05 / 0:10"));
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer"), "it is not closed");
        assert_eq!(hear(&root, cx, 1.), 0.25);
        close(&root, cx);
    }

    #[test]
    fn the_keys_play_and_move_a_sound_once_it_is_pressed() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        press_wave(&root, cx, 0.25);
        for (key, time) in [
            ("right", "player-time 0:07 / 0:10"),
            ("right", "player-time 0:10 / 0:10"),
            ("left", "player-time 0:05 / 0:10"),
        ] {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
            assert!(drawn(cx, time), "{time}");
        }
        cx.simulate_keystrokes("space");
        redraw(&root, cx);
        assert_eq!(hear(&root, cx, 1.), 0.25);
        cx.simulate_keystrokes("space");
        redraw(&root, cx);
        assert!(stopped());
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "Esc closes it all the same");
    }

    // As the Viewer's own buttons: Tab comes to each control of the sound, in the order they are drawn, and the keys press
    // what it comes to. The mouse leaves the keys to the sound.
    #[test]
    fn tab_comes_to_the_controls_of_a_sound_and_the_keys_press_them() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        assert_eq!(
            tooltip::said_over(cx, "player-play").map(|(said, _)| said),
            Some("再生".to_owned())
        );
        assert_eq!(
            at(&root, cx),
            "viewer:play",
            "not what closes it, which Space would press"
        );
        press_and_let_go(&root, cx, "enter");
        assert_eq!(hear(&root, cx, 1.), 0.25);
        assert_eq!(at(&root, cx), "viewer:play", "it keeps the keys");
        press_and_let_go(&root, cx, "space");
        assert!(stopped(), "Space presses it once");

        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:volume");
        press_and_let_go(&root, cx, "home");
        press_and_let_go(&root, cx, "space");
        // What the device had yet to play as it was paused is played again.
        assert_eq!(hear(&root, cx, 1.2), 0.);
        assert!(drawn(cx, "player-time 0:02 / 0:10"), "it plays, with no volume");

        for speed in ["0.5×", "0.75×", "1×", "1.25×", "1.5×", "2×"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:speed {speed}"));
        }
        press_and_let_go(&root, cx, "enter");
        hear(&root, cx, 2.1);
        assert!(drawn(cx, "player-time 0:06 / 0:10"), "twice as fast");
        for button in ["viewer:open-elsewhere", "viewer:save", "viewer:close"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), button);
        }

        click(&root, cx, "player-speed 1×");
        press_and_let_go(&root, cx, "space");
        assert!(stopped(), "Space pauses it after the mouse has pressed a speed");
        close(&root, cx);
    }

    // Condition 3 of #729.
    #[test]
    fn closing_the_viewer_stops_the_sound() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        click(&root, cx, "player-play");
        assert_eq!(hear(&root, cx, 1.), 0.25);
        assert!(!stopped());
        close(&root, cx);
        assert!(stopped());
        assert_eq!(hear(&root, cx, 1.), 0.);
    }

    // Condition 4 of #729.
    #[test]
    fn a_sound_no_device_plays_says_why_and_the_app_goes_on() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        DEVICE.set(Some(|_, _| Err("音を出す機器が見つかりません。".into())));
        click(&root, cx, "player-play");
        let said = "file-viewer-sound-said 再生できません。音を出す機器が見つかりません。";
        assert!(drawn(cx, said));
        assert!(drawn(cx, "file-viewer-wave") && drawn(cx, "player-time 0:00 / 0:10"));

        // Once there is one, it plays.
        DEVICE.set(Some(device));
        click(&root, cx, "player-play");
        assert!(!drawn(cx, said));
        assert_eq!(hear(&root, cx, 1.1), 0.25);

        // The device is taken away.
        PLAYED.with_borrow(|played| lock(&played.as_ref().unwrap().0).fail("外れました。".into()));
        hear(&root, cx, 1.);
        assert!(stopped());
        assert!(drawn(cx, "file-viewer-sound-said 再生できません。外れました。"));
        assert!(drawn(cx, "player-time 0:01 / 0:10"), "it stays where it was");
        close(&root, cx);
    }

    // Condition 5 of #729.
    #[test]
    fn a_broken_sound_says_so_and_the_app_goes_on() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"refused":"壊れています。"}'"#)
        });
        sent(&root, cx, "/repo/a.mp3");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-said 壊れています。"));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);

        // One whose first part is read, and whose next one is not.
        READER.set(Some(ten_seconds));
        DEVICE.set(Some(device));
        sent(&root, cx, "/repo/a.mp3");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| sh("kill -SEGV $$")));
        click(&root, cx, "player-play");
        assert!(drawn(
            cx,
            "file-viewer-sound-said 再生できません。ファイルを開けませんでした。中身を読み取る処理が、途中で止まりました。"
        ));
        assert!(stopped());
        close(&root, cx);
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
