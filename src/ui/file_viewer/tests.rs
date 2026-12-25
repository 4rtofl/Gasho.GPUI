// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it. Those of #727 are on the files an archive holds, with `archive/tests.rs`.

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
    assert!(format_for("a.bin", MAX_BYTES).err().is_some_and(|why| why != TOO_LARGE));
    assert!(format_for("notes.md", 1024 * 1024).is_ok());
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
    use std::io::Read;
    use std::process::{ChildStdout, Command};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use super::super::TOO_LARGE;
    use super::super::formats::{Contents, Format};
    use super::super::inner::InnerFile;
    use super::super::reader::{Failure, READER, WITHIN, read, take};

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

    fn inner() -> InnerFile {
        InnerFile {
            format: Format::by_id("archive").unwrap(),
            bytes: Arc::new(b"PK".to_vec()),
            part: 7,
        }
    }

    fn opened(script: &str) -> Result<Vec<u8>, String> {
        inner().take(sh(script), &AtomicBool::new(false))
    }

    // Conditions 4 and 7 of #727: why a file is not taken out of the one that holds it.
    #[test]
    fn a_file_held_by_another_is_what_the_process_gives_or_why_it_does_not() {
        assert_eq!(opened("cat; printf ' and more'"), Ok(b"PK and more".to_vec()));
        assert_eq!(
            opened("printf half; printf 'パスワード' >&2; exit 4"),
            Err("パスワード".into())
        );
        for script in ["printf half; kill -SEGV $$", "printf half; exit 1"] {
            assert_eq!(opened(script), Err(Failure::Crashed.said().into()), "{script}");
        }
    }

    // Condition 5 of #727. An archive may say its file is smaller than it is.
    #[test]
    fn a_file_held_by_another_is_read_to_50_mb_and_no_further() {
        let largest = opened("head -c 52428800 /dev/zero").map(|bytes| bytes.len());
        assert_eq!(largest, Ok(50 * 1024 * 1024));
        let started = Instant::now();
        assert_eq!(opened("exec cat /dev/zero"), Err(TOO_LARGE.into()));
        assert!(started.elapsed() < WITHIN, "it was not read to its end");
    }

    // On a slow disk of the network, a small file is still being written when the process that gave it is long gone.
    #[test]
    fn what_is_slow_to_be_kept_is_waited_for_once_the_process_has_ended() {
        let slow = |mut file: ChildStdout| {
            std::thread::sleep(Duration::from_secs(6));
            let mut text = String::new();
            file.read_to_string(&mut text)
                .map(|_| text)
                .map_err(|error| error.to_string())
        };
        let kept = take(
            sh("printf hello"),
            Arc::new(Vec::new()),
            slow,
            WITHIN,
            &AtomicBool::new(false),
        );
        assert_eq!(kept, Ok("hello".to_owned()));
    }

    // Condition 6 of #727: the name in the archive has no part in where the file goes. One over 50 MB is saved too.
    #[test]
    fn a_file_held_by_another_is_saved_whole_where_it_is_told_or_not_at_all() {
        let folder = std::env::temp_dir().join(format!("gasho-gpui-inner-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let there = || std::fs::read_dir(&folder).unwrap().count();
        let to = folder.join("a.bin");

        READER.set(Some(|| sh("printf half; printf 'だめ' >&2; exit 4")));
        let refused = inner().saving()(&to).map_err(|error| error.to_string());
        assert_eq!(refused, Err("だめ".into()));
        assert_eq!(there(), 0, "nothing is left of it");

        // It is told which file, and to take it out.
        READER.set(Some(|| sh(r#"[ "$0 $1" = "7 take" ] && head -c 60000000 /dev/zero"#)));
        assert_eq!(inner().saving()(&to).ok(), Some(60_000_000));
        assert_eq!(std::fs::metadata(&to).unwrap().len(), 60_000_000);
        assert_eq!(there(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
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
        Entity, KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext,
        VisualTestContext, px, size,
    };
    use serde_json::json;

    use super::super::super::parts::{painted_boxes, window_for_test};
    use super::super::super::tab_stops::session_tests::{
        at, press_and_let_go, session, settle, tab, tab_to, tab_until,
    };
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::{Root, Screen};
    use super::super::reader::READER;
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

    /// A process that reads any archive as one of the same files, and takes them out: `$1` is then `take`, and `$0` is
    /// always the number of the file. What `cat` reads is the file itself, `hello` when it is the text of the archive.
    fn archive() -> Command {
        sh(concat!(
            r#"bytes=$(cat)
            case "$1 $0 $bytes" in
              "take 0 "*) cat '"#,
            env!("CARGO_MANIFEST_DIR"),
            r#"/tests/fixtures/archive/shot.png' ;;
              "take 1 "*) printf hello ;;
              "take 2 "*) printf 'パスワードが付いているので、開けません。' >&2; exit 4 ;;
              "take 3 "*) printf big ;;
              *hello) printf '{"text":"hello"}' ;;
              *) printf '%s' '{"archive":{"files":4,"size":2048,"cut":false,"rows":[
                {"name":"..","depth":0,"modified":null,"file":null},
                {"name":"notes.txt","depth":1,"modified":null,"file":{"part":1,"size":5}},
                {"name":"images","depth":0,"modified":null,"file":null},
                {"name":"shot.png","depth":1,"modified":"2025/12/14 15:07:06","file":{"part":0,"size":98}},
                {"name":"big.bin","depth":0,"modified":null,"file":{"part":3,"size":52428801}},
                {"name":"secret.txt","depth":0,"modified":null,"file":{"part":2,"size":7}}
              ]}}' ;;
            esac"#
        ))
    }

    fn archive_open<'a>(app: &'a mut TestAppContext, hub: &Server) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, archive);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-archive"));
        (root, cx)
    }

    // Conditions 1 and 2 of #727.
    #[test]
    fn a_file_pressed_in_an_archive_opens_over_its_list_and_closing_it_goes_back_there() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        assert!(drawn(
            cx,
            "file-viewer-facts ZIP ファイル · 2 B · ファイル 4 件 · 展開すると 2.0 KB"
        ));

        // A folder pressed hides what it holds, and shows it again.
        click(&root, cx, "file-viewer-entry images");
        assert!(!drawn(cx, "file-viewer-entry shot.png"));
        assert!(drawn(cx, "file-viewer-entry notes.txt"));
        click(&root, cx, "file-viewer-entry images");

        let image = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let detail = root.detail_ref().unwrap();
                (
                    detail.attached.as_ref().map(|image| image.name.clone()),
                    detail.media.len(),
                )
            })
        };
        click(&root, cx, "file-viewer-entry shot.png");
        assert_eq!(image(&root, cx), (Some("shot.png".into()), 1));
        assert!(drawn(cx, "attached-viewer-stage"));
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert_eq!(image(&root, cx), (None, 0), "the image is not kept");
        assert!(drawn(cx, "file-viewer-archive"), "the list is back");

        click(&root, cx, "file-viewer-entry notes.txt");
        assert!(drawn(cx, "file-viewer-text"));
        click(&root, cx, "file-viewer-close");
        assert!(drawn(cx, "file-viewer-archive"), "the list is back");
        close(&root, cx);
        assert!(
            hub.routes().iter().all(|route| route.ends_with("a.zip")),
            "the files in it are asked of no one: {:?}",
            hub.routes()
        );
    }

    // Conditions 4 and 5 of #727.
    #[test]
    fn a_file_in_an_archive_that_does_not_open_says_why_with_the_way_to_save_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        click(&root, cx, "file-viewer-entry secret.txt");
        assert!(drawn(cx, "file-viewer-said パスワードが付いているので、開けません。"));
        assert!(drawn(cx, "file-viewer-save"));
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);

        click(&root, cx, "file-viewer-entry big.bin");
        assert!(drawn(
            cx,
            "file-viewer-said 大きすぎるので、中身は表示しません。表示できるのは 50MB までです。"
        ));
        assert!(drawn(cx, "file-viewer-save"));
        assert!(!drawn(cx, "file-viewer-open-elsewhere"));
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-archive"));
    }

    // Condition 6 of #727: `notes.txt` is in `..` there.
    #[test]
    fn a_file_in_an_archive_is_saved_where_the_person_picks_and_nowhere_else() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        let folder = std::env::temp_dir().join(format!("gasho-gpui-archive-{}", std::process::id()));
        let picked = folder.join("in/picked.txt");
        std::fs::create_dir_all(folder.join("in")).unwrap();

        let saving = |root: &Entity<Root>, cx: &mut VisualTestContext, file: Option<(u64, String)>| {
            root.update(cx, |root, _| root.detail_mut().unwrap().saving_file = file);
            redraw(root, cx);
        };
        saving(&root, cx, Some((0, "another".into())));
        click(&root, cx, "file-viewer-entry-save notes.txt");
        assert!(drawn(cx, "file-viewer-archive"), "nor does it while another is saved");
        assert!(!cx.did_prompt_for_new_path());
        saving(&root, cx, None);

        click(&root, cx, "file-viewer-entry-save notes.txt");
        assert!(drawn(cx, "file-viewer-archive"), "the button does not open the file");
        assert!(cx.did_prompt_for_new_path());
        let to = picked.clone();
        cx.simulate_new_path_selection(move |_| Some(to));
        redraw(&root, cx);
        assert_eq!(std::fs::read(&picked).unwrap(), b"hello");
        for folder in [&folder, &folder.join("in")] {
            assert_eq!(std::fs::read_dir(folder).unwrap().count(), 1, "{folder:?}");
        }
        let notice = root.read_with(cx, |root, _| root.detail_ref().unwrap().notice.clone());
        assert_eq!(notice.as_deref(), Some(&*format!("保存しました: {}", picked.display())));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    // As the list of a folder in the file panel, and the buttons under the Viewer: Tab comes to each row and to its
    // 「保存」, and a file closed gives the keys back to its row.
    #[test]
    fn an_archive_is_gone_through_opened_and_saved_by_the_keys_alone() {
        let hub = hub(&[("a.zip", "PK")]);
        READER.set(Some(archive));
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
        click(&root, cx, "attachment-chip");
        assert_eq!(at(&root, cx), "viewer:close");
        let gone: Vec<String> = (0..13)
            .map(|_| {
                tab(&root, cx, false);
                at(&root, cx)
            })
            .collect();
        assert_eq!(
            gone,
            [
                "viewer:archive-row-0",
                "viewer:archive-row-1",
                "viewer:archive-save-1",
                "viewer:archive-row-2",
                "viewer:archive-row-3",
                "viewer:archive-save-3",
                "viewer:archive-row-4",
                "viewer:archive-save-4",
                "viewer:archive-row-5",
                "viewer:archive-save-5",
                "viewer:open-elsewhere",
                "viewer:save",
                "viewer:close",
            ]
        );

        // A folder is folded, and unfolded, where the keys are.
        tab_to(&root, cx, "viewer:archive-row-0");
        press_and_let_go(&root, cx, "enter");
        assert!(!drawn(cx, "file-viewer-entry notes.txt"));
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer-entry notes.txt"));
        assert_eq!(at(&root, cx), "viewer:archive-row-0");

        for (row, opened) in [
            ("viewer:archive-row-1", "file-viewer-text"),
            ("viewer:archive-row-3", "attached-viewer-stage"),
        ] {
            tab_to(&root, cx, row);
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            assert!(drawn(cx, opened), "{row}");
            assert_eq!(at(&root, cx), "viewer:close", "the first of its buttons: {row}");
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            assert!(drawn(cx, "file-viewer-archive"), "{row}");
            assert_eq!(at(&root, cx), row, "it has the keys again");
        }

        tab_to(&root, cx, "viewer:archive-save-1");
        press_and_let_go(&root, cx, "space");
        assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
        assert!(drawn(cx, "file-viewer-archive"), "the button does not open the file");
        assert_eq!(at(&root, cx), "viewer:archive-save-1", "it keeps the keys");
    }

    // Tab goes on while an image is read. The buttons under what is said meanwhile go as the image comes.
    #[test]
    fn an_image_that_comes_takes_the_keys_from_a_button_that_goes() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, archive);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        tab_to(&root, cx, "viewer:archive-row-3");
        cx.update(|window, cx| {
            window.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
            let detail = root.read(cx).detail_ref().expect("the session is open");
            assert!(detail.attached.is_none(), "it is still read");
            let save = detail.viewer_stops.get("save", cx);
            window.focus(&save, cx);
        });
        redraw(&root, cx);
        assert!(drawn(cx, "attached-viewer-stage"));
        assert_eq!(at(&root, cx), "viewer:close");
    }

    /// A process that reads any archive as one of 200 files.
    fn many() -> Command {
        sh(
            r#"cat > /dev/null; printf '{"archive":{"files":200,"size":200,"cut":false,"rows":['
            i=0
            while [ $i -lt 200 ]; do
              [ $i = 0 ] || printf ,
              printf '{"name":"%s.txt","depth":0,"modified":null,"file":{"part":%s,"size":1}}' $i $i
              i=$((i + 1))
            done
            printf ']}}'"#,
        )
    }

    #[test]
    fn a_row_out_of_view_is_brought_into_it_as_the_keys_come_to_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, many);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        assert_eq!(at(&root, cx), "viewer:close");
        assert!(
            !drawn(cx, "file-viewer-entry 100.txt"),
            "only the rows in view are made"
        );
        for back in ["viewer:save", "viewer:open-elsewhere", "viewer:archive-save-199"] {
            tab(&root, cx, true);
            assert_eq!(at(&root, cx), back);
        }
        let list = cx.debug_bounds("file-viewer-archive").expect("the list is drawn");
        let save = cx
            .debug_bounds("file-viewer-entry-save 199.txt")
            .expect("the button is drawn");
        assert!(
            save.top() >= list.top() && save.bottom() <= list.bottom(),
            "{save:?} in {list:?}"
        );
        for _ in 0..4 {
            tab(&root, cx, false);
        }
        assert_eq!(at(&root, cx), "viewer:archive-row-0");
        let row = cx.debug_bounds("file-viewer-entry 0.txt").expect("the row is drawn");
        assert!(
            row.top() >= list.top() && row.bottom() <= list.bottom(),
            "{row:?} in {list:?}"
        );
    }

    // The rows go under the edge of the list as it is scrolled: a button is seen with the row it is of.
    #[test]
    fn the_keys_gone_back_to_a_button_bring_its_whole_row_into_view() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, many);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        // 「保存」 and 「別のアプリで開く」, then the button and the row of each file, from the last on.
        for _ in 0..71 {
            tab(&root, cx, true);
        }
        assert_eq!(at(&root, cx), "viewer:archive-save-165");
        let list = cx.debug_bounds("file-viewer-archive").expect("the list is drawn");
        let row = cx.debug_bounds("file-viewer-entry 165.txt").expect("the row is drawn");
        assert!(row.top() >= list.top(), "{row:?} in {list:?}");
    }

    // As with the mouse alone: Tab goes on from the folder, not from the first button of the Viewer.
    #[test]
    fn a_folder_folded_by_the_mouse_takes_the_keys_from_a_file_in_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, archive);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        for (control, after) in [
            ("viewer:archive-row-3", "viewer:archive-row-2"),
            ("viewer:archive-save-3", "viewer:archive-row-2"),
            ("viewer:archive-row-4", "viewer:archive-row-4"),
        ] {
            tab_to(&root, cx, control);
            click(&root, cx, "file-viewer-entry images");
            assert!(!drawn(cx, "file-viewer-entry shot.png"));
            assert_eq!(at(&root, cx), after, "from {control}");
            click(&root, cx, "file-viewer-entry images");
        }
    }

    /// Presses `selector` for the `click_count`th time in a row.
    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str, click_count: usize) {
        let position = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
            .center();
        cx.simulate_event(MouseDownEvent {
            position,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            position,
            modifiers: Modifiers::none(),
            button: MouseButton::Left,
            click_count,
        });
        redraw(root, cx);
    }

    // The list of the archive opened is under the pointer by the second of the clicks.
    #[test]
    fn a_double_click_on_an_archive_in_an_archive_opens_nothing_of_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"bytes=$(cat)
                row() { printf '{"archive":{"files":1,"size":5,"cut":false,"rows":[%s]}}' "$1"; }
                case "$1 $0 $bytes" in
                  "take 0 "*) printf inner ;;
                  "take 1 "*) printf hello ;;
                  *inner) row '{"name":"inside","depth":0,"modified":null,"file":null},
                    {"name":"a.txt","depth":1,"modified":null,"file":{"part":1,"size":5}}' ;;
                  *hello) printf '{"text":"hello"}' ;;
                  *) row '{"name":"inner.zip","depth":0,"modified":null,"file":{"part":0,"size":5}}' ;;
                esac"#)
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        press(&root, cx, "file-viewer-entry inner.zip", 1);
        press(&root, cx, "file-viewer-entry inside", 2);
        assert!(drawn(cx, "file-viewer-entry a.txt"), "the folder is not folded");
        // One that begins on the list folds, and unfolds.
        press(&root, cx, "file-viewer-entry inside", 1);
        assert!(!drawn(cx, "file-viewer-entry a.txt"));
        press(&root, cx, "file-viewer-entry inside", 2);
        assert!(drawn(cx, "file-viewer-entry a.txt"));
        press(&root, cx, "file-viewer-entry a.txt", 1);
        assert!(drawn(cx, "file-viewer-text"));
    }

    // The archive under the file has its 「閉じる」 where the file's was.
    #[test]
    fn closing_a_file_twice_at_a_stroke_leaves_its_archive_open() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        let key = |cx: &mut VisualTestContext, is_held: bool| {
            cx.simulate_event(KeyDownEvent {
                keystroke: Keystroke::parse("escape").unwrap(),
                is_held,
                prefer_character_input: false,
            });
            redraw(&root, cx);
        };
        for by_key in [false, true] {
            click(&root, cx, "file-viewer-entry notes.txt");
            assert!(drawn(cx, "file-viewer-text"));
            for again in [false, true] {
                if by_key {
                    key(cx, again);
                } else {
                    press(&root, cx, "file-viewer-close", 1 + usize::from(again));
                }
                assert!(drawn(cx, "file-viewer-archive"), "by a key: {by_key}, again: {again}");
            }
        }
        press(&root, cx, "file-viewer-close", 1);
        assert!(!drawn(cx, "file-viewer"));
    }

    // The header alone tells of 40000 × 40000 pixels, 6 GB as they are decoded, which this process would hold; and of
    // one 20000 pixels high, which the GPU takes nowhere and nothing would be seen of.
    #[test]
    fn an_image_too_large_to_be_shown_is_not_decoded() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                case "$1 $0" in
                  "take 0") printf '\211PNG\r\n\032\n\000\000\000\rIHDR\000\000\234\100\000\000\234\100\010\000\000\000\000' ;;
                  "take 1") printf '\211PNG\r\n\032\n\000\000\000\rIHDR\000\000\000\001\000\000\116\040\010\000\000\000\000' ;;
                  *) printf '%s' '{"archive":{"files":2,"size":66,"cut":false,"rows":[
                    {"name":"huge.png","depth":0,"modified":null,"file":{"part":0,"size":33}},
                    {"name":"tall.png","depth":0,"modified":null,"file":{"part":1,"size":33}}]}}' ;;
                esac"#)
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        for image in ["file-viewer-entry huge.png", "file-viewer-entry tall.png"] {
            click(&root, cx, image);
            assert!(
                drawn(cx, "file-viewer-said 画像が大きすぎるので、表示しません。"),
                "{image}"
            );
            assert!(drawn(cx, "file-viewer-save"), "it can be saved: {image}");
            root.read_with(cx, |root, _| assert_eq!(root.detail_ref().unwrap().media.len(), 0));
            click(&root, cx, "file-viewer-close");
        }
    }

    // The window's dark ground, which fades in as the Viewer opens over the conversation, stays as the image takes the
    // list's place and as the list comes back: the conversation would flash between them.
    #[test]
    fn the_conversation_is_not_seen_between_an_archive_and_an_image_of_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        let dark = |cx: &mut VisualTestContext| {
            painted_boxes(cx)
                .iter()
                .any(|b| b.bounds.size == size(px(1400.), px(900.)) && b.ground == 0x0000_00e6)
        };
        assert!(!dark(cx), "it fades in");
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        assert!(dark(cx));
        click(&root, cx, "file-viewer-entry shot.png");
        assert!(drawn(cx, "attached-viewer-stage"));
        assert!(dark(cx), "the image over the list");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-archive"));
        assert!(dark(cx), "the list again");
    }

    // The file is saved as its archive, gone back to, is on the screen.
    #[test]
    fn what_came_of_saving_a_file_closed_since_is_said_over_its_archive() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        let folder = std::env::temp_dir().join(format!("gasho-gpui-closed-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let picked = folder.join("big.bin");
        click(&root, cx, "file-viewer-entry big.bin");
        click(&root, cx, "file-viewer-save");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-archive"));
        let to = picked.clone();
        cx.simulate_new_path_selection(move |_| Some(to));
        redraw(&root, cx);
        assert_eq!(std::fs::read(&picked).unwrap(), b"big");
        let said = format!("file-viewer-outcome 保存しました: {}", picked.display());
        assert!(drawn(cx, said.leak()));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_name_cut_short_is_said_whole_and_one_in_deep_folders_has_room_in_a_narrow_window() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(concat!(
                r#"cat > /dev/null; printf '%s' '{"archive":{"files":1,"size":5,"cut":false,"rows":["#,
                r#"{"name":"ApplicationConfiguration.java","depth":12,"modified":"2025/12/14 15:07:06","file":{"part":0,"size":5}}"#,
                r#"]}}'"#
            ))
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        const NAME: &str = "file-viewer-entry-name ApplicationConfiguration.java";
        for width in [400., 720.] {
            cx.simulate_resize(size(px(width), px(900.)));
            redraw(&root, cx);
            let name = cx.debug_bounds(NAME).expect("the name is drawn").size.width;
            assert!(name >= px(100.), "{name:?} in a window {width} wide");
            assert_eq!(
                tooltip::said_over(cx, NAME).map(|(said, _)| said).as_deref(),
                Some("ApplicationConfiguration.java")
            );
        }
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
