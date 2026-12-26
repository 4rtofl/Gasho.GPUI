// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; and those of 4rtofl/Gasho.GPUI#728, on a book.

use std::path::Path;

use super::formats::{Contents, Format, kind};
use super::local::{downloads_of, is_program, keep, keep_in, local_name, place_among, sweep};
use super::{MAX_BYTES, TOO_LARGE, format_for, too_large};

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
        "a.au3",
        "a.rbw",
        "a.wsb",
        "a.deskthemepack",
        "a.ppkg",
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

// Linux and macOS take no name over 255 bytes, which are 85 of these letters, and Windows no path over 260 characters.
#[test]
fn a_name_longer_than_an_os_takes_is_saved_shortened_with_its_extension() {
    // Windows counts in UTF-16.
    let fits = |name: &str| {
        if cfg!(windows) {
            name.encode_utf16().count() <= 150
        } else {
            name.len() <= 255
        }
    };
    let long = "議".repeat(120);
    let file = keep(&format!("{long}.zip"), |to| std::fs::write(to, b"PK").map(|()| 2)).unwrap();
    let saved = file.file_name().unwrap().to_str().unwrap();
    assert!(saved.starts_with("議議") && saved.ends_with("議.zip"), "{saved}");
    assert!(fits(saved), "{saved}");
    assert!(!cfg!(windows) || file.to_str().unwrap().encode_utf16().count() < 260);
    let _ = std::fs::remove_dir_all(file.parent().unwrap());

    for name in [
        long.clone(),
        format!("{long}. {long}"),
        format!("{}.{long}", "a".repeat(300)),
        format!("a{}", ".b".repeat(300)),
    ] {
        let saved = local_name(&name);
        assert!(fits(&saved) && saved.starts_with(['議', 'a']), "{saved}");
        assert!(!saved.ends_with('.'), "{saved}");
    }
    // Shortened to a program's name, it is one.
    let hidden = format!("{}.exe{}", "a".repeat(100), " ".repeat(300));
    assert!(is_program(&local_name(&hidden)));
    assert!(is_program(&local_name(&format!("{long}.exe"))));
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

// An app installed as a snap has a `/tmp` of its own: it was told there was no such file.
#[test]
fn a_file_is_kept_where_an_app_installed_as_a_snap_finds_it() {
    let folder = std::env::temp_dir().join(format!("gasho-gpui-snaps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let place = || place_among(&folder.join("apps"), "/home/me/Downloads".into(), "/tmp".into());
    assert_eq!(place().to_str(), Some("/tmp"), "no snaps");
    std::fs::create_dir_all(folder.join("apps")).unwrap();
    assert_eq!(place().to_str(), Some("/tmp"), "none that opens files");
    std::fs::write(folder.join("apps/firefox_firefox.desktop"), "").unwrap();
    assert_eq!(place().to_str(), Some("/home/me/Downloads"));
    std::fs::remove_dir_all(&folder).unwrap();
}

// A desktop in Japanese has 「ダウンロード」 and no `Downloads`: the files were kept right in the home folder.
#[test]
fn the_folder_of_downloads_is_the_one_the_desktop_made() {
    let home = Path::new("/home/me");
    let found = |dirs: &str| downloads_of(dirs, home);
    let written = "# This file is written by xdg-user-dirs-update\n\
        XDG_DESKTOP_DIR=\"$HOME/デスクトップ\"\nXDG_DOWNLOAD_DIR=\"$HOME/ダウンロード\"\n";
    assert_eq!(found(written), Some(home.join("ダウンロード")));
    assert_eq!(
        found("XDG_DOWNLOAD_DIR=\"/data/a \\\"b\\\"\"\n"),
        Some("/data/a \"b\"".into())
    );
    for none in [
        "",
        "#XDG_DOWNLOAD_DIR=\"$HOME/a\"\n",
        "XDG_DOWNLOAD_DIR=\"a\"\n",
        "XDG_DOWNLOAD_DIR=\"$HOME\n",
    ] {
        assert_eq!(found(none), None, "{none}");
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

// An app unpacks a ZIP file beside it, and offers its folder first to save a document in under another name.
#[test]
fn what_is_put_beside_a_file_kept_for_another_app_or_in_its_place_stays() {
    use std::fs;
    use std::time::{Duration, SystemTime};

    let temp = std::env::temp_dir().join(format!("gasho-gpui-beside-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp);
    fs::create_dir(&temp).unwrap();
    let kept = |name: &str| keep_in(&temp, name, |to| fs::write(to, b"PK").map(|()| 2)).unwrap();

    let unpacked = kept("資料.zip");
    let draft = unpacked.with_file_name("資料").join("原稿.txt");
    fs::create_dir(draft.parent().unwrap()).unwrap();
    fs::write(&draft, b"x").unwrap();
    let another_name = kept("表.csv");
    let saved = another_name.with_file_name("表 2.csv");
    fs::write(&saved, b"x").unwrap();
    // Written anew by an app that takes away the one it cannot write to.
    let written_over = kept("報告.docx");
    fs::remove_file(&written_over).unwrap();
    fs::write(&written_over, b"x").unwrap();
    // A copy, with the times and all, is not told from the file itself.
    let copied = kept("写真.psd");
    let copy = copied.with_file_name("写真のコピー.psd");
    let same = fs::File::create(&copy).unwrap();
    same.set_modified(fs::metadata(&copied).unwrap().modified().unwrap())
        .unwrap();
    drop(same);
    // The app ended while it was saving: what had come of the file is no one's.
    let cut_off = kept("動画.mp4");
    fs::remove_file(&cut_off).unwrap();
    let cut_off = cut_off.with_file_name(".gasho-download-1-0.tmp");
    fs::write(&cut_off, b"x").unwrap();

    sweep(&temp, SystemTime::now() + Duration::from_secs(30 * 24 * 60 * 60));
    for stays in [&draft, &saved, &written_over, &copy] {
        assert!(stays.exists(), "{stays:?}");
    }
    for goes in [&unpacked, &another_name, &cut_off] {
        assert!(!goes.exists(), "{goes:?}");
    }
    assert!(!cut_off.parent().unwrap().exists(), "nor is its folder left");
    let _ = fs::remove_dir_all(&temp);
}

// Condition 4.
#[test]
fn a_file_over_50_mb_is_read_by_no_format() {
    assert_eq!(format_for("a.zip", MAX_BYTES + 1).err(), Some(TOO_LARGE));
    // One that no format reads is not too large to be opened elsewhere.
    assert!(format_for("a.zip", MAX_BYTES).err().is_some_and(|why| why != TOO_LARGE));
    assert!(format_for("notes.md", 1024 * 1024).is_ok());
}

// Of a file with the name of a text, its format is not the reason, nor is a text of 50 MB one that could be shown.
#[test]
fn a_text_too_large_is_said_to_be_and_how_large_one_is_shown() {
    let large = "大きすぎるので、中身は表示しません。テキストを表示できるのは 1MB までです。";
    for name in ["notes.txt", "server.LOG", "data.csv", "main.rs"] {
        for size in [1024 * 1024 + 1, MAX_BYTES + 1] {
            assert_eq!(format_for(name, size).err(), Some(large), "{name}: {size}");
        }
    }
    let other = format_for("a.zip", 2 * 1024 * 1024).err().expect("no format reads it");
    assert!(other.starts_with("この形式の中身は表示できません"), "{other}");
}

// 50 MB is no limit of a format that reads less.
#[test]
fn a_file_larger_than_its_format_reads_is_told_the_format_s_own_limit() {
    let json = Format {
        id: "json",
        takes: |_| true,
        max_bytes: 10 * 1024 * 1024,
        too_large: "10MB まで",
        read: |_, _| Contents::Unknown,
    };
    for size in [json.max_bytes + 1, MAX_BYTES + 1] {
        assert_eq!(too_large(&json, "a.json", size), "10MB まで", "{size}");
    }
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
    // 「1 ファイル」 would tell how many there are.
    assert_eq!(kind("server.log.1"), "ファイル");
    assert_eq!(kind("a.7z"), "7Z ファイル");
}

/// What reads a file apart from the app: conditions 5, 6 and 7. The app itself, started to read one, is tried in
/// `tests/file_viewer.rs`.
mod reading {
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use super::super::formats::Contents;
    use super::super::reader::{Failure, WITHIN, end_after, read};

    #[cfg(unix)]
    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    fn read_by(command: Command, bytes: usize, within: Duration) -> Result<Contents, Failure> {
        read(command, Arc::new(vec![b'a'; bytes]), within, &AtomicBool::new(false))
    }

    #[cfg(unix)]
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
    #[cfg(unix)]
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

    /// No shell that starts another: ending the process ends all of it.
    fn endless() -> Command {
        let (program, args) = if cfg!(windows) {
            ("ping", &["-n", "60", "127.0.0.1"][..])
        } else {
            ("sleep", &["60"][..])
        };
        let mut command = Command::new(program);
        command.args(args);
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

    const LEFT: &str = "GASHO_TEST_LEFT_BY_THE_APP";

    // The app, ended while a file is read, ends its process no more.
    #[test]
    fn a_process_left_by_the_app_ends_by_itself() {
        let (_, tests) = module_path!().split_once("::").unwrap();
        let started = Instant::now();
        let left = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{tests}::what_is_left_by_the_app")])
            .env(LEFT, "1")
            .output()
            .unwrap();
        assert_eq!(left.status.code(), Some(1), "{left:?}");
        assert!(started.elapsed() < Duration::from_secs(20), "{left:?}");
    }

    /// The process of [`a_process_left_by_the_app_ends_by_itself`], and nothing among the other tests.
    #[test]
    fn what_is_left_by_the_app() {
        if std::env::var_os(LEFT).is_some() {
            end_after(Duration::from_millis(200));
            std::thread::sleep(Duration::from_secs(60));
        }
    }
}

#[cfg(target_os = "linux")]
mod window {
    use std::cell::Cell;
    use std::process::Command;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use gasho_gpui::state::{MachineInfo, TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{
        Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, ScrollDelta, ScrollEvent, TestAppContext,
        VisualTestContext, Window, point, px, size,
    };
    use serde_json::json;

    use super::super::super::parts::{painted_boxes, window_for_test};
    use super::super::super::tab_stops::session_tests::{at, press_and_let_go, session, settle, tab, tab_until};
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::root_for_test;
    use super::super::super::tooltip;
    use super::super::super::window_controls;
    use super::super::super::{INPUT, PALETTE, Root, Screen, SidePanel};
    use super::super::book::MADE;
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, Stage, TextPane, epub, text_focused};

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

    /// The working server of the session s1 in /repo.
    fn machine(connected: bool) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": connected,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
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
            live.machines.list = vec![machine(true)].into();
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

    /// The Viewer open on the file the person sent, `name`, whose text is `text`, and the gasho-hub it is read from.
    fn text_open<'a>(
        app: &'a mut TestAppContext,
        name: &'static str,
        text: &str,
    ) -> (Server, Entity<Root>, &'a mut VisualTestContext) {
        // Its bytes are what they are to be read into, and `cat` answers them as they are.
        let contents: &'static str = json!({ "text": text }).to_string().leak();
        let hub = hub(vec![(name, contents)].leak());
        let (root, cx) = window(app, &hub, || sh("cat"));
        attached(&root, cx, name);
        click(&root, cx, "attachment-chip");
        assert!(drawn(cx, "file-viewer-text"), "{name}");
        (hub, root, cx)
    }

    /// `take` of the text open in the Viewer.
    fn pane<T>(root: &Entity<Root>, cx: &mut VisualTestContext, take: impl FnOnce(&TextPane) -> T) -> T {
        root.read_with(cx, |root, _| {
            match &root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap().stage {
                Stage::Text(pane) => take(pane),
                _ => panic!("a text is open"),
            }
        })
    }

    /// How far down the text open in the Viewer is scrolled.
    fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
        -pane(root, cx, |pane| pane.scroll.offset().y)
    }

    /// What Ctrl+C copies.
    fn copied(cx: &mut VisualTestContext) -> Option<String> {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(String::new()));
        cx.simulate_keystrokes("ctrl-c");
        // An item of an empty text has none.
        cx.read_from_clipboard().map(|item| item.text().unwrap_or_default())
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
        // The OS does not tell whether an app opened it: where it is is said, to open it by hand.
        let said = format!(
            "file-viewer-outcome 別のアプリに渡しました。開かないときは、保存したファイルを直接開いてください: {}",
            file.display()
        );
        assert!(drawn(cx, said.leak()));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());

        // 「保存」 asks where to.
        assert!(!cx.did_prompt_for_new_path());
        click(&root, cx, "file-viewer-save");
        assert!(cx.did_prompt_for_new_path());
    }

    // The conversation says what came of either, and the Viewer what came of its own file.
    #[test]
    fn what_came_of_another_file_is_not_said_under_the_one_open() {
        let hub = hub(&[("a.zip", "PK"), ("b.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-save");
        close(&root, cx);

        sent(&root, cx, "/repo/b.zip");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-open-elsewhere");
        let file = cx.opened_path().expect("the OS is asked to open it");
        let folder = file.parent().unwrap();
        let saved = folder.join("saved.zip");
        cx.simulate_new_path_selection(|_| Some(saved.clone()));
        redraw(&root, cx);
        let said = format!("保存しました: {}", saved.display());
        let notice = root.read_with(cx, |root, _| root.detail_ref().unwrap().notice.clone());
        assert_eq!(notice.as_deref(), Some(said.as_str()));
        let _ = std::fs::remove_dir_all(folder);
        assert!(drawn(cx, "file-viewer"));
        assert!(!drawn(cx, format!("file-viewer-outcome {said}").leak()));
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

    // What holds the box had no room for it and for what is under it, and scrolled along with the text.
    #[test]
    fn in_a_low_window_the_text_scrolls_alone_with_what_is_under_it_in_view() {
        let mut app = TestAppContext::single();
        let text: Vec<String> = (1..=300).map(|i| format!("{i} 行目")).collect();
        let (_hub, root, cx) = text_open(&mut app, "log.txt", &text.join("\n"));
        cx.simulate_resize(size(px(720.), px(260.)));
        redraw(&root, cx);
        let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn");
        let save = cx.debug_bounds("file-viewer-save").expect("the button is drawn");
        assert!(save.bottom() <= px(260.), "{save:?}");
        cx.simulate_event(ScrollEvent {
            position: stage.center(),
            delta: ScrollDelta::Lines(point(0., -3.)),
            ..Default::default()
        });
        redraw(&root, cx);
        assert!(scrolled(&root, cx) > px(0.), "the text scrolls");
        assert_eq!(cx.debug_bounds("file-viewer-stage"), Some(stage), "the box stays");
    }

    // The palette opens over the Viewer by its keys, and gives them back as it closes: to the control or the text that
    // had them, from which the Viewer's own go on.
    #[test]
    fn the_palette_closed_over_the_viewer_gives_it_the_keys_back() {
        let mut app = TestAppContext::single();
        let text: Vec<String> = (1..=300).map(|i| format!("{i} 行目")).collect();
        let (_hub, root, cx) = text_open(&mut app, "log.txt", &text.join("\n"));
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        let palette = |cx: &mut VisualTestContext| {
            cx.simulate_keystrokes("ctrl-k");
            settle(&root, cx);
            assert!(root.read_with(cx, |root, _| root.palette.is_some()));
            cx.simulate_keystrokes("ctrl-k");
            settle(&root, cx);
            assert!(root.read_with(cx, |root, _| root.palette.is_none()));
            assert!(drawn(cx, "file-viewer"));
        };
        palette(cx);
        assert_eq!(at(&root, cx), "viewer:close", "as it opened");
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:wrap");
        palette(cx);
        assert_eq!(at(&root, cx), "viewer:wrap");
        cx.simulate_keystrokes("down");
        redraw(&root, cx);
        assert!(scrolled(&root, cx) > px(0.), "the arrows scroll the text");

        click(&root, cx, "file-viewer-text");
        palette(cx);
        let focused = |root: &Root, window: &Window| text_focused(root.detail_ref().unwrap(), window);
        assert!(
            cx.update(|window, cx| focused(root.read(cx), window)),
            "the text pressed"
        );
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "Esc closes the Viewer");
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
            "file-viewer-said 50MB を超える大きなファイルなので、中身は表示しません。「保存」を押すと、この端末に保存できます。"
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

        // Set while the file is read, which a test's window does on this thread.
        READER.set(Some(|| {
            let mut endless = Command::new("sleep");
            endless.arg("60");
            endless
        }));
        let stop = root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), None, cx);
            let viewer = root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap();
            Arc::clone(&viewer.stop)
        });
        let closed = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(500));
            stop.store(true, Ordering::Relaxed);
        });
        let started = Instant::now();
        redraw(&root, cx);
        closed.join().unwrap();
        assert!(started.elapsed() < Duration::from_secs(10), "it was ended");
        assert!(drawn(cx, "file-viewer-said ファイルを読むのをやめました。"));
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

    // Gone back to, or once its session is opened again, the file is asked for by the panel alone.
    #[test]
    fn a_file_the_panel_comes_back_to_has_its_button_and_opens_nothing_by_itself() {
        let hub = hub(&[("a.zip", "PK"), ("b.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        for path in ["a.zip", "b.zip"] {
            pressed_in_panel(&root, cx, path);
            close(&root, cx);
        }
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::File { path: "a.zip".into() }, cx);
            let file = json!({"path": "a.zip", "size": 4, "mtime": 1, "binary": true, "writable": true});
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(cx, "file-viewer-said この形式の中身は表示できません。"));
    }

    // It is no refusal (condition 9): the connection was cut, or gasho-hub had no answer in time.
    #[test]
    fn a_file_whose_size_does_not_come_once_can_be_opened_from_the_panel() {
        let down = Arc::new(AtomicBool::new(true));
        let now = down.clone();
        let hub = Server::start(move |_| {
            if now.load(Ordering::Relaxed) {
                reply(504, "")
            } else {
                reply(200, "PK")
            }
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        pressed_in_panel(&root, cx, "a.zip");
        assert!(!drawn(cx, "file-viewer"));
        down.store(false, Ordering::Relaxed);
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(cx, "file-viewer-facts ZIP ファイル · 2 B"));
    }

    #[test]
    fn a_file_opened_while_its_working_server_is_offline_is_said_not_to_be_read() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        pressed_in_panel(&root, cx, "a.zip");
        close(&root, cx);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![machine(false)].into();
            cx.notify();
        });
        redraw(&root, cx);
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(
            cx,
            "file-viewer-said working server がオフラインなので、ファイルを読めません。つながってから、開き直してください。"
        ));
    }

    // One file is saved at a time. The one being saved is another: this one is not said to be.
    #[test]
    fn a_file_opened_while_another_is_saved_says_why_it_cannot_be_saved_yet() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        for (saving, said) in [
            (None, "この端末に保存する"),
            (Some("/repo/a.zip"), "この端末に保存する"),
            (
                Some("/repo/b.zip"),
                "ほかのファイルを保存しています。終わったら、保存できます。",
            ),
        ] {
            root.update(cx, |root, cx| {
                root.detail_mut().unwrap().saving_file = saving.map(|path| (1, path.into()));
                cx.notify();
            });
            redraw(&root, cx);
            assert_eq!(
                tooltip::said_over(cx, "file-viewer-save").map(|(said, _)| said),
                Some(said.to_owned()),
                "{saving:?}"
            );
            assert_eq!(
                drawn(cx, "file-viewer-saving"),
                saving == Some("/repo/a.zip"),
                "{saving:?}"
            );
        }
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

    // The Viewer opens by itself once the panel has read a file, wherever the pointer rests by then.
    #[test]
    fn a_tooltip_shown_as_the_viewer_opens_is_not_left_over_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        let chip = cx.debug_bounds("sent-file-chip").expect("the chip is drawn").center();
        cx.simulate_mouse_move(chip, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(drawn(cx, "tooltip"));
        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/b.zip".into(), "b.zip".into(), None, cx);
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert!(!drawn(cx, "tooltip"));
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

        // It is a part of the conversation, which is drawn again only as what it is drawn from changes.
        let told = Rc::new(Cell::new(false));
        let conversation = root.read_with(cx, |root, _| root.parts.conversation.clone());
        cx.update(|_, cx| {
            let told = told.clone();
            cx.observe(&conversation, move |_, _| told.set(true)).detach();
        });
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert!(!told.get());
        root.update(cx, |root, cx| root.close_viewer(cx));
        cx.run_until_parked();
        assert!(told.get(), "as the Viewer closes, for the button to come back");
    }

    // On Windows the window's own buttons lie at its top right, over everything: pressed where the Viewer's × was seen,
    // its 「閉じる」 ended the app.
    #[test]
    fn the_viewer_s_close_button_lies_beside_the_window_s_own_buttons() {
        window_controls::show_for_test(true);
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        for width in [1400., 500.] {
            cx.simulate_resize(size(px(width), px(900.)));
            redraw(&root, cx);
            let own = cx.debug_bounds("window-controls").expect("the window's own");
            let close = cx.debug_bounds("file-viewer-close").expect("the Viewer's");
            assert!(close.right() <= own.left(), "{width}: {close:?} beside {own:?}");
        }
        window_controls::show_for_test(false);
    }

    // Moved to what lies unseen under the Viewer, an arrow would choose an answer, and Enter send it.
    #[test]
    fn a_question_asked_under_the_viewer_takes_the_keys_once_it_is_closed() {
        let hub = hub(&[("a.zip", "PK")]);
        READER.set(Some(no_text));
        let entries = json!([{"uuid": "u", "role": "user", "blocks": [
            {"type": "text", "text": format!("見て\n@{ATTACHED}a.zip")}
        ]}]);
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, entries, json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
            // On its pages, a question's card over the message box takes the keys.
            live.detail.as_mut().unwrap().transcript.turns =
                serde_json::from_value(json!([{"index": 0, "uuid": "u", "prompt": "見て"}])).expect("a turn");
        });
        settle(&root, cx);
        click(&root, cx, "attachment-chip");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close");

        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "waiting", "managed": true,
                "permissionRequests": [{"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
                    {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
                ]}]}]}]))
            .expect("a machine");
            root.sync_forms(cx);
            cx.notify();
        });
        settle(&root, cx);
        assert!(root.read_with(cx, |root, _| root.card_keyed("p1")), "its card is there");
        assert_eq!(at(&root, cx), "viewer:close", "the Viewer keeps the keys");

        cx.simulate_keystrokes("escape");
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        let first = root.read_with(cx, |root, _| {
            let question = root.form("p1").unwrap().question.as_ref().unwrap();
            question.choice(0, 0).handle.clone()
        });
        assert!(
            cx.update(|window, _| first.is_focused(window)),
            "its first option has the keys"
        );
    }

    // As the panel's does (`files_panel/picked.rs`): the pointer out of the text goes on moving the pick's end.
    #[test]
    fn a_drag_past_the_foot_of_the_text_scrolls_it_and_picks_on() {
        let mut app = TestAppContext::single();
        let text: Vec<String> = (1..=300).map(|i| format!("{i} 行目")).collect();
        let (_hub, root, cx) = text_open(&mut app, "log.txt", &text.join("\n"));
        let from = pane(&root, cx, |pane| pane.picks[0].place_in(2, 0)).expect("the third line is drawn");
        let foot = pane(&root, cx, |pane| pane.scroll.bounds().bottom()) + px(30.);
        let foot = point(from.x, foot);
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(foot, Some(MouseButton::Left), Modifiers::none());
        redraw(&root, cx);
        let first = scrolled(&root, cx);
        assert!(first > px(0.), "down");
        redraw(&root, cx);
        assert!(scrolled(&root, cx) > first, "on at each frame");

        cx.simulate_mouse_up(foot, MouseButton::Left, Modifiers::none());
        let last = scrolled(&root, cx);
        redraw(&root, cx);
        assert_eq!(scrolled(&root, cx), last, "until the button is let go");
        let copied = copied(cx).expect("a text");
        assert!(copied.starts_with("3 行目\n4 行目\n"), "{copied}");
        assert!(copied.lines().count() > 30, "what was scrolled to as well: {copied}");
    }

    // The keys that scroll a page in a browser scroll the text, whatever of the Viewer has the focus: opened by the
    // keys, it is read by them.
    #[test]
    fn the_keys_scroll_the_text() {
        let text: Vec<String> = (1..=300).map(|i| format!("{i} 行目")).collect();
        for name in ["log.txt", "log.md"] {
            let mut app = TestAppContext::single();
            let (_hub, root, cx) = text_open(&mut app, name, &text.join("\n\n"));
            let end = pane(&root, cx, |pane| pane.scroll.max_offset().y);
            assert!(end > px(1000.), "{name}: {end:?}");
            let mut press = |keys: &str| {
                cx.simulate_keystrokes(keys);
                redraw(&root, cx);
                scrolled(&root, cx)
            };
            let line = press("down");
            assert!(line > px(0.), "{name}: a line");
            let page = press("pagedown");
            assert!(page > line + px(200.), "{name}: a page");
            assert_eq!(press("pageup"), line, "{name}: and back");
            assert_eq!(press("up"), px(0.), "{name}");
            assert_eq!(press("up"), px(0.), "{name}: no further than its top");
            assert_eq!(press("end"), end, "{name}");
            assert_eq!(press("down"), end, "{name}: no further than its end");
            assert_eq!(press("home"), px(0.), "{name}");
            // Space presses the button it is on, and scrolls once the text was pressed.
            click(&root, cx, "file-viewer-text");
            cx.simulate_keystrokes("space");
            redraw(&root, cx);
            assert!(scrolled(&root, cx) > px(200.), "{name}: Space");
            cx.simulate_keystrokes("shift-space");
            redraw(&root, cx);
            assert_eq!(scrolled(&root, cx), px(0.), "{name}: Shift+Space");
        }
    }

    #[test]
    fn the_whole_text_is_picked_by_the_keys_before_it_is_pressed() {
        for (name, text, whole) in [
            ("notes.txt", "hello\nworld", "hello\nworld"),
            ("notes.md", "# 見出し\n\n本文の段落。", "見出し\n本文の段落。"),
        ] {
            let mut app = TestAppContext::single();
            let (_hub, root, cx) = text_open(&mut app, name, text);
            cx.simulate_keystrokes("ctrl-a");
            redraw(&root, cx);
            assert_eq!(copied(cx).as_deref(), Some(whole), "{name}");
        }
    }

    // What is picked under the Viewer is not seen: what is copied is the Viewer's, and nothing when it has none picked.
    #[test]
    fn what_was_picked_of_the_conversation_is_not_copied_over_the_viewer() {
        let hub = hub(&[("notes.txt", "hello")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"text":"hello\\nworld"}'"#)
        });
        attached(&root, cx, "notes.txt");
        let word = root.read_with(cx, |root, _| {
            let picks = &root.detail_ref().unwrap().text_picks;
            let message = picks.pieces().into_iter().find(|piece| piece.starts_with("見て"));
            picks.place_in(&message.expect("the message is drawn"), 0)
        });
        let word = word.expect("its text is laid out");
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: word,
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_mouse_up(word, MouseButton::Left, Modifiers::none());
        assert!(root.read_with(cx, |root, _| root.picked_text()).is_some());

        root.update(cx, |root, cx| {
            root.open_file_viewer(format!("{ATTACHED}notes.txt"), "notes.txt".into(), None, cx);
        });
        redraw(&root, cx);
        assert_eq!(copied(cx).as_deref(), Some(""), "nothing is picked of the file");
        let line = pane(&root, cx, |pane| pane.picks[0].place_in(1, 0)).expect("the second line is drawn");
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: line,
            modifiers: Modifiers::none(),
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_mouse_up(line, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(copied(cx).as_deref(), Some("world"));
    }

    // As its other buttons: the ways the text is shown are come to by Tab, and pressed by Enter and Space.
    #[test]
    fn the_ways_a_text_is_shown_are_changed_by_the_keys_alone() {
        let mut app = TestAppContext::single();
        let (_hub, root, cx) = text_open(&mut app, "notes.md", "# 見出し");
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close");
        let ways = ["show-drawn", "show-text", "wrap", "open-elsewhere", "save", "close"];
        for button in ways {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:{button}"));
        }
        let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| (root.files.source, root.files.wrap))
        };
        let before = shown(&root, cx);
        assert!(!before.0, "its Markdown is drawn");
        for _ in 0..2 {
            tab(&root, cx, false);
        }
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer-lines"), "its lines");
        assert_eq!(at(&root, cx), "viewer:show-text", "it keeps the keys");
        tab(&root, cx, false);
        press_and_let_go(&root, cx, "space");
        settle(&root, cx);
        assert_eq!(shown(&root, cx), (true, !before.1));
        assert_eq!(at(&root, cx), "viewer:wrap");
    }

    // As in the panel and the conversation: Tab comes to the links and the code of a Markdown, and brings them into view.
    #[test]
    fn the_links_and_the_code_of_a_markdown_are_come_to_by_tab() {
        let mut app = TestAppContext::single();
        let text = format!(
            "[上](https://example.com/up)\n\n```\nlet a = 1;\n```\n\n{}[下](https://example.com/down)",
            "段落\n\n".repeat(100)
        );
        let (_hub, root, cx) = text_open(&mut app, "notes.md", &text);
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close");
        let mut next = || {
            tab(&root, cx, false);
            (at(&root, cx), scrolled(&root, cx))
        };
        let (link, _) = next();
        assert!(
            link.starts_with("viewer:file-viewer-") && link.contains("-link-"),
            "{link}"
        );
        let (copy, _) = next();
        assert!(copy.starts_with("viewer:copy-file-viewer-"), "{copy}");
        let (code, scrolled) = next();
        assert!(code.ends_with("-code"), "{code}");
        assert_eq!(scrolled, px(0.), "all of them are seen");
        let (link, scrolled) = next();
        assert!(link.contains("-link-"), "{link}");
        assert!(scrolled > px(1000.), "the last link comes into view: {scrolled:?}");
        assert_eq!(next().0, "viewer:show-drawn", "then the buttons");
    }

    // Opened from its top, a file has the lines of its code from their start, wherever those of the one before were.
    #[test]
    fn the_code_of_a_markdown_is_shown_from_its_start_each_time_one_is_opened() {
        let mut app = TestAppContext::single();
        let text = format!("```\n{}\n```", "とても長い行".repeat(100));
        let (_hub, root, cx) = text_open(&mut app, "notes.md", &text);
        let code = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let stops = &root.detail_ref().unwrap().viewer_stops;
                stops.stop("file-viewer-0-code", cx).scroll().clone()
            })
        };
        let lines = code(cx);
        assert!(lines.max_offset().x > px(200.), "it is wider than the window");
        lines.set_offset(point(px(-200.), px(0.)));
        redraw(&root, cx);
        assert_eq!(code(cx).offset().x, px(-200.));
        close(&root, cx);
        click(&root, cx, "attachment-chip");
        let lines = code(cx);
        assert!(lines.max_offset().x > px(200.), "it is drawn again");
        assert_eq!(lines.offset().x, px(0.));
    }

    // As in the conversation: a press beside the text lets go of what is picked, but not one that scrolls it.
    #[test]
    fn the_scrollbar_beside_a_markdown_leaves_what_is_picked() {
        let mut app = TestAppContext::single();
        let text: Vec<String> = (1..=300).map(|i| format!("{i} 行目")).collect();
        let (_hub, root, cx) = text_open(&mut app, "log.md", &text.join("\n\n"));
        cx.simulate_keystrokes("ctrl-a");
        redraw(&root, cx);
        let frame = pane(&root, cx, |pane| pane.scroll.bounds());
        let thumb = frame.top_right() + point(px(-3.), px(5.));
        let below = thumb + point(px(0.), px(200.));
        cx.simulate_mouse_down(thumb, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(below, Some(MouseButton::Left), Modifiers::none());
        cx.simulate_mouse_up(below, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert!(scrolled(&root, cx) > px(0.), "the bar scrolls it");
        let kept = copied(cx).expect("a text");
        assert!(kept.starts_with("1 行目\n"), "{kept}");

        let beside = point(frame.left() + px(20.), frame.top() - px(10.));
        cx.simulate_click(beside, Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(copied(cx).as_deref(), Some(""), "a press beside it");
    }

    // The panel says so of them too: a box with nothing in it said nothing.
    #[test]
    fn a_text_with_nothing_to_see_is_said_to_be_empty() {
        for (name, text) in [("a.txt", ""), ("mark.txt", "\u{feff}"), ("blank.md", "\n  \n")] {
            let contents: &'static str = json!({ "text": text }).to_string().leak();
            let hub = hub(vec![(name, contents)].leak());
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || sh("cat"));
            attached(&root, cx, name);
            click(&root, cx, "attachment-chip");
            assert!(drawn(cx, "file-viewer-said 空のファイルです。"), "{name}");
        }
    }

    // The Viewer takes the keys as it opens: what was typed on would be lost, and Enter would press its 「閉じる」.
    #[test]
    fn a_file_of_the_panel_does_not_open_over_what_the_person_went_on_to() {
        let hub = hub(&[("a.zip", "PK")]);
        for typed in [true, false] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            let file = json!({"path": "a.zip", "size": 4, "mtime": 1, "binary": true, "writable": true});
            root.update(cx, |root, cx| {
                root.open_file("a.zip".into(), cx);
                root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                if typed {
                    root.set_value(INPUT, "書きかけ", cx);
                } else {
                    root.sidebar.filter_open = true;
                }
                cx.notify();
            });
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer"), "typed: {typed}");
            assert!(
                drawn(cx, "panel-file-viewer"),
                "typed: {typed}: the panel has the way to it"
            );
        }
    }

    // What lies under the Viewer is not seen: the screen's keys do nothing to it.
    #[test]
    fn the_keys_of_the_screen_do_nothing_under_the_viewer() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [
                    {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"},
                    {"sessionId": "s2", "cwd": "/other", "managed": true, "status": "idle"}
                ]
            }]))
            .expect("a machine");
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        let collapsed = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.sidebar.collapsed);
        let before = collapsed(cx);
        // One at a time: down then up would come back to the worktree open.
        for key in ["ctrl-alt-down", "ctrl-alt-up", "ctrl-b"] {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer"), "{key}");
            assert_eq!(collapsed(cx), before, "{key}");
        }
        close(&root, cx);
        cx.simulate_keystrokes("ctrl-b");
        assert_ne!(collapsed(cx), before, "closed, they are the screen's again");
    }

    // Under the Viewer nothing says its tooltip, but the Viewer's own parts and what lies over it do.
    #[test]
    fn the_parts_of_the_viewer_and_the_palette_over_it_say_their_tooltips() {
        let mut app = TestAppContext::single();
        let (_hub, root, cx) = text_open(&mut app, "notes.txt", "hello");
        assert_eq!(
            tooltip::said_over(cx, "file-wrap").map(|(said, _)| said),
            Some("長い行を折り返す".to_owned())
        );
        let folder = format!("/home/me/{}", "とても長い名前のフォルダー".repeat(6));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                "sessions": [{"sessionId": "s1", "cwd": folder, "managed": true, "status": "idle", "name": "会話の名前"}]
            }]))
            .expect("a machine");
            root.palette = Some(0);
            root.set_value(PALETTE, "会話の名前", cx);
            cx.notify();
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer"), "it stays under the palette");
        let (said, _) = tooltip::said_over(cx, "palette-note-0").expect("its second line in full");
        assert!(said.contains("とても長い名前のフォルダー"), "{said}");
    }

    // Its format is not the reason: the panel says so of the character encoding as well.
    #[test]
    fn a_text_in_another_character_encoding_is_said_to_be() {
        let hub = hub(&[("data.csv", "\u{0}"), ("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        for (path, said) in [
            (
                "/repo/data.csv",
                "file-viewer-said UTF-8 のテキストとして読めないので、中身は表示できません。文字コードが違うか、テキストではありません。",
            ),
            ("/repo/a.zip", "file-viewer-said この形式の中身は表示できません。"),
        ] {
            sent(&root, cx, path);
            click(&root, cx, "sent-file-chip");
            assert!(drawn(cx, said), "{path}");
            close(&root, cx);
        }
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

    /// A book of the three chapters `chapters`, which lead to the files `others`. Its contents are `nav.xhtml` of them.
    fn book_of(chapters: [&str; 3], others: &[(&str, &[u8])]) -> Command {
        use std::io::Write as _;

        let container = r#"<container><rootfiles><rootfile full-path="book.opf"/></rootfiles></container>"#;
        let package = r#"<package><manifest><item id="a" href="a.xhtml"/><item id="b" href="b.xhtml"/>
            <item id="c" href="c.xhtml"/><item id="nav" href="nav.xhtml" properties="nav"/></manifest>
            <spine><itemref idref="a"/><itemref idref="b"/><itemref idref="c"/></spine></package>"#;
        let [a, b, c] = chapters.map(str::as_bytes);
        let mut files = vec![
            ("META-INF/container.xml", container.as_bytes()),
            ("book.opf", package.as_bytes()),
            ("a.xhtml", a),
            ("b.xhtml", b),
            ("c.xhtml", c),
        ];
        files.extend(others);
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes) in files {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        as_book(&zip.finish().unwrap().into_inner())
    }

    /// A book of three chapters: one of 1500 paragraphs, one with nothing in it, and one with a picture higher than wide,
    /// and a paragraph of 50 lines at its end.
    fn long_book() -> Command {
        let long: String = (0..1500).map(|i| format!("<p>段落 {i}</p>")).collect();
        let mut picture = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(400, 8000)
            .write_to(&mut picture, image::ImageFormat::Png)
            .unwrap();
        let after = "<p>後</p>".repeat(60);
        let lines: Vec<String> = (0..50).map(|i| format!("行 {i}")).collect();
        let lines = lines.join("<br/>");
        let tall = format!(r#"<p>前</p><img src="tall.png"/>{after}<p>{lines}</p>"#);
        book_of([&long, "<p></p>", &tall], &[("tall.png", picture.get_ref())])
    }

    /// A book whose first chapter begins with a link and a code, and has a link among paragraphs of many lengths, and
    /// one near its end.
    fn linked_book() -> Command {
        let link = |name: &str| format!(r#"<p><a href="https://example.com/{name}">{name}</a></p>"#);
        let text = |count: usize| -> String {
            (0..count)
                .map(|i| format!("<p>{}</p>", "段落".repeat(i % 7 * 10 + 1)))
                .collect()
        };
        let (first, middle, last) = (link("first"), link("middle"), link("last"));
        let chapter = format!(
            "{first}<pre>let a = 1;</pre>{}{middle}{}{last}{}",
            text(150),
            text(150),
            text(50)
        );
        book_of([&chapter, "<p>b</p>", "<p>c</p>"], &[])
    }

    /// The wheel turned over the chapter: `down`, how much further down it is then.
    fn wheel(root: &Entity<Root>, cx: &mut VisualTestContext, down: f32) {
        let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn");
        cx.simulate_event(gpui::ScrollEvent {
            position: stage.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-down))),
            ..Default::default()
        });
        redraw(root, cx);
    }

    /// The palette opened over the Viewer by its keys, and closed by them.
    fn palette_over(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for is_open in [true, false] {
            cx.simulate_keystrokes("ctrl-k");
            settle(root, cx);
            assert_eq!(root.read_with(cx, |root, _| root.palette.is_some()), is_open);
        }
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

    // As those of a Markdown (`the_links_and_the_code_of_a_markdown_are_come_to_by_tab`), of which all is drawn.
    #[test]
    fn the_links_and_the_code_of_a_chapter_are_come_to_by_tab_also_out_of_view() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, linked_book);
        // Where Tab goes, and whether that is in view.
        let go = |cx: &mut VisualTestContext, back: bool| {
            tab(&root, cx, back);
            redraw(&root, cx);
            let seen = cx.update(|window, cx| {
                let stops = &root.read(cx).detail_ref().unwrap().viewer_stops;
                let stop = stops.focused_stop(window).expect("one of the Viewer's has the keys");
                let view = (stop.within.as_ref()).map_or(stop.bounds(), |within| within.bounds());
                // It may be drawn on another pixel.
                view.top() <= stop.bounds().top() + px(1.) && stop.bounds().bottom() <= view.bottom() + px(1.)
            });
            (at(&root, cx), seen)
        };
        let is = |(at, seen): (String, bool), start: &str, end: &str| {
            assert!(at.starts_with(start) && at.ends_with(end), "{at}, not {start}…{end}");
            assert!(seen, "{at} is not in view");
        };
        let [first, code, middle, last] = [0, 1, 152, 303].map(|part| format!("file-viewer-book-0-{part}-"));
        let link =
            |cx: &mut VisualTestContext, back, part: &str| is(go(cx, back), &format!("viewer:{part}"), "-link-0");
        tab_until(&root, cx, |at| at == "viewer:book-entry-2");
        link(cx, false, &first);
        is(go(cx, false), &format!("viewer:copy-{code}"), "");
        press_and_let_go(&root, cx, "space");
        let text = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(text.as_deref(), Some("let a = 1;"), "Space presses its button");
        is(go(cx, false), &format!("viewer:{code}"), "-code");
        link(cx, false, &middle);
        link(cx, false, &last);
        is(go(cx, false), "viewer:book-previous", "");
        link(cx, true, &last);
        link(cx, true, &middle);

        // On a link Space scrolls the text; out of view, it keeps the keys, and Tab goes on from it.
        let place = |cx: &mut VisualTestContext| {
            let part = cx.debug_bounds("file-viewer-book-part 0 152").expect("it is drawn");
            part.top()
        };
        let before = place(cx);
        cx.simulate_keystrokes("space");
        redraw(&root, cx);
        assert!(before - place(cx) > px(200.), "Space scrolls");
        wheel(&root, cx, 5000.);
        assert!(at(&root, cx).starts_with(&format!("viewer:{middle}")));
        MADE.set(0);
        redraw(&root, cx);
        let made = MADE.get();
        assert!((1..300).contains(&made), "{made} for three frames");
        link(cx, false, &last);
        wheel(&root, cx, -10_000_000.);
        link(cx, true, &middle);
    }

    // As that of a Markdown: not from the contents beside it, however many they are.
    #[test]
    fn tab_goes_on_from_the_text_of_a_chapter_once_it_is_pressed() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, linked_book);
        click(&root, cx, "file-viewer-book-part 0 3");
        tab(&root, cx, false);
        assert!(at(&root, cx).starts_with("viewer:file-viewer-book-0-0-"));
        // From where it is read, and not from the start of the chapter.
        wheel(&root, cx, 3000.);
        click(&root, cx, "file-viewer-stage");
        tab(&root, cx, false);
        assert!(at(&root, cx).starts_with("viewer:file-viewer-book-0-152-"));
        wheel(&root, cx, 10_000_000.);
        click(&root, cx, "file-viewer-stage");
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:book-previous", "there is no more in the text");
        click(&root, cx, "file-viewer-stage");
        tab(&root, cx, true);
        let last = at(&root, cx);
        assert!(last.starts_with("viewer:file-viewer-book-0-303-"), "{last}");
        // A chapter without a link or a code.
        click(&root, cx, "file-viewer-book-entry 章 2");
        click(&root, cx, "file-viewer-book-part 1 0");
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:book-previous");
        click(&root, cx, "file-viewer-book-part 1 0");
        tab(&root, cx, true);
        assert_eq!(at(&root, cx), "viewer:book-entry-2");
    }

    // A paragraph may begin above the view, and a code be higher than that.
    #[test]
    fn tab_does_not_go_back_from_the_text_to_what_is_above_the_view() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let link = |name: &str| format!(r#"<a href="https://example.com/{name}">{name}</a>"#);
            let chapter = format!(
                "<p>{}{}{}</p><pre>{}</pre><p>{}</p>{}",
                link("above"),
                "段落".repeat(200),
                link("below"),
                "let a = 1;\n".repeat(200),
                link("after"),
                "<p>段落</p>".repeat(100)
            );
            book_of([&chapter, "<p>b</p>", "<p>c</p>"], &[])
        });
        for (down, part, link) in [(60., 0, 1), (600., 2, 0)] {
            wheel(&root, cx, down);
            click(&root, cx, "file-viewer-stage");
            tab(&root, cx, false);
            let (start, end) = (format!("viewer:file-viewer-book-0-{part}-"), format!("-link-{link}"));
            let at = at(&root, cx);
            assert!(at.starts_with(&start) && at.ends_with(&end), "{at}, not {start}…{end}");
        }
    }

    // As `the_palette_closed_over_the_viewer_gives_it_the_keys_back`, wherever the text is read meanwhile.
    #[test]
    fn the_palette_closed_over_a_book_gives_a_link_out_of_view_the_keys_back_and_leaves_the_text_there() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, linked_book);
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        let [first, middle] = [0, 152].map(|part| format!("viewer:file-viewer-book-0-{part}-"));
        let top = |cx: &mut VisualTestContext| {
            let part = cx.debug_bounds("file-viewer-book-part 0 8").expect("it is in view");
            f32::from(part.top())
        };
        tab_until(&root, cx, |at| at.starts_with(&first));
        wheel(&root, cx, 300.);
        let before = top(cx);
        palette_over(&root, cx);
        assert!(at(&root, cx).starts_with(&first));
        let after = top(cx);
        assert!((after - before).abs() <= 1., "{after}, not {before}");
        // One that nothing else has drawn.
        tab_until(&root, cx, |at| at.starts_with(&middle));
        wheel(&root, cx, 5000.);
        palette_over(&root, cx);
        assert!(at(&root, cx).starts_with(&middle));
    }

    #[test]
    fn the_palette_closed_over_a_book_gives_an_entry_out_of_view_the_keys_back() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let entries: String = (0..100)
                .map(|i| format!(r#"<li><a href="b.xhtml">項目 {i}</a></li>"#))
                .collect();
            let nav = format!("<nav><ol>{entries}</ol></nav>");
            book_of(["<p>a</p>", "<p>b</p>", "<p>c</p>"], &[("nav.xhtml", nav.as_bytes())])
        });
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        click(&root, cx, "file-viewer-book-entry 項目 5");
        assert_eq!(at(&root, cx), "viewer:book-entry-5");
        let contents = cx.debug_bounds("file-viewer-book-entry 項目 5").expect("it is in view");
        cx.simulate_event(gpui::ScrollEvent {
            position: contents.center(),
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-1500.))),
            ..Default::default()
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-book-entry 項目 50"));
        palette_over(&root, cx);
        assert_eq!(at(&root, cx), "viewer:book-entry-5");
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:book-entry-6");
    }

    #[test]
    fn the_whole_chapter_is_picked_by_the_keys() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        wheel(&root, cx, 3000.);
        cx.simulate_keystrokes("ctrl-a");
        MADE.set(0);
        redraw(&root, cx);
        let made = MADE.get();
        assert!((1..300).contains(&made), "{made} for three frames");
        let copied = copied(cx).expect("a text");
        let copied: Vec<&str> = copied.split("\n\n").collect();
        assert_eq!((copied.len(), copied[0], copied[1499]), (1500, "段落 0", "段落 1499"));
        // It is the text of that chapter alone.
        click(&root, cx, "file-viewer-book-entry 章 3");
        assert_eq!(self::copied(cx).as_deref(), Some(""));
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
        wheel(&root, cx, 60.);
        is_at(cx, "file-viewer-book-part 0 5", first - 60.);

        wheel(&root, cx, 10_000_000.);
        assert!(drawn(cx, "file-viewer-book-part 0 1499"));
        let near = top(cx, "file-viewer-book-part 0 1490");
        // Up again, among parts that were not drawn before.
        wheel(&root, cx, -120.);
        is_at(cx, "file-viewer-book-part 0 1490", near + 120.);
        wheel(&root, cx, -10_000_000.);
        is_at(cx, "file-viewer-book-part 0 5", first);
    }

    // As a text's (`the_keys_scroll_the_text`).
    #[test]
    fn the_keys_scroll_the_chapter_of_a_book_and_its_contents_in_their_place() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, long_book);
        let top = |cx: &mut VisualTestContext| {
            let part = cx.debug_bounds("file-viewer-book-part 0 5").expect("it is in view");
            f32::from(part.top())
        };
        // It may be drawn on another pixel.
        let is_at = |cx: &mut VisualTestContext, at: f32| assert!((top(cx) - at).abs() <= 1., "not at {at}");
        let press = |cx: &mut VisualTestContext, keys: &str| {
            cx.simulate_keystrokes(keys);
            redraw(&root, cx);
        };
        let first = top(cx);
        press(cx, "down");
        is_at(cx, first - 40.);
        press(cx, "up");
        is_at(cx, first);
        press(cx, "end");
        assert!(drawn(cx, "file-viewer-book-part 0 1499"));
        press(cx, "home");
        is_at(cx, first);
        press(cx, "pagedown");
        assert!(!drawn(cx, "file-viewer-book-part 0 0"));
        press(cx, "pageup");
        is_at(cx, first);
        // Space presses the button it is on, and scrolls once the text was pressed.
        click(&root, cx, "file-viewer-book-part 0 5");
        press(cx, "space");
        assert!(!drawn(cx, "file-viewer-book-part 0 0"));
        press(cx, "shift-space");
        is_at(cx, first);

        // A window too low for all the contents, and too narrow for them beside the chapter.
        cx.simulate_resize(size(px(420.), px(200.)));
        redraw(&root, cx);
        click(&root, cx, "file-viewer-book-contents");
        let entry = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-book-entry 章 1").map(|at| at.top());
        let before = entry(cx).expect("it is in view");
        press(cx, "down");
        assert!(entry(cx).is_none_or(|top| top < before), "{before:?}");
    }

    // As a browser has them: the heading may be as long as the rows under it, and a cell have lines of its own.
    #[test]
    fn the_columns_of_a_table_are_as_wide_as_their_lines_have_room() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let link = |label: &str| format!(r#"<a href="https://example.com/">{label}</a>"#);
            let table = |first: &str, second: &str| {
                let row = |cell: &str| format!("<tr><{cell}>{first}</{cell}><{cell}>{second}</{cell}></tr>");
                format!("<table>{}{}</table>", row("th"), row("td"))
            };
            let plain = "<table><tr><td>a</td><td>1</td></tr><tr><td>b</td><td>2</td></tr></table>";
            let long = format!("{}{}", "段落".repeat(100), link("端"));
            let (short, lines) = (link("短い言葉を並べる"), "ここは一つの行です<br/>".repeat(40));
            let wide = |count: usize| link(&format!("internationalization{}", " a".repeat(count)));
            let chapter = [
                plain.to_owned(),
                table("注意", &long),
                table(&short, &lines),
                table(&link("（HTTP）"), &wide(300)),
                table(&link("1200 1350"), &wide(3000)),
                table(&link("1939-1945"), &wide(300)),
            ]
            .concat();
            book_of([&chapter, "<p>b</p>", "<p>c</p>"], &[])
        });
        // One without a heading has none.
        let plain = (cx.debug_bounds("file-viewer-book-part 0 0")).expect("the table is drawn");
        assert!(plain.size.height < px(90.), "{plain:?} for two rows");
        let mut link = |part: usize| {
            let start = format!("viewer:file-viewer-book-0-{part}-");
            tab_until(&root, cx, |at| at.starts_with(&start));
            redraw(&root, cx);
            cx.update(|window, cx| {
                let stops = &root.read(cx).detail_ref().unwrap().viewer_stops;
                let stop = stops.focused_stop(window).expect("the link has the keys");
                (
                    stop.bounds(),
                    stop.within.as_ref().expect("the chapter scrolls").bounds(),
                )
            })
        };
        let (at_the_end, view) = link(1);
        assert!(at_the_end.right() <= view.right(), "{at_the_end:?} in {view:?}");
        let (short, _) = link(2);
        assert!(short.size.height < px(30.), "{short:?} is on a line");
        // Of a word in brackets, which stay beside it; and of two as wide as each other, a line each.
        let (bracketed, _) = link(3);
        assert!(bracketed.size.height < px(30.), "{bracketed:?} is on a line");
        let (two, _) = link(4);
        assert!(two.size.height < px(50.), "{two:?} is on two lines");
        // A column of a word that has just the room it needs, beside the only one that can be narrower.
        let (word, _) = link(5);
        assert!(word.size.height < px(30.), "{word:?} is on a line");
        let (beside, _) = link(5);
        let part = (cx.debug_bounds("file-viewer-book-part 0 5")).expect("the table is drawn");
        assert!(beside.right() <= part.right(), "{beside:?} in {part:?}");
    }

    // The keys come to the links of a table wider than the text too, which stays where they scrolled it.
    #[test]
    fn a_table_wider_than_the_text_is_scrolled_to_the_link_with_the_keys() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let link = |label: &str| format!(r#"<a href="https://example.com/">{label}</a>"#);
            let cells: String = (0..60).map(|i| format!("<td>{i}</td>")).collect();
            let chapter = format!(
                "<p>{}</p><table><tr>{cells}<td>{}</td></tr></table><p>{}</p>{}<p>{}</p>",
                link("a"),
                link("端"),
                link("b"),
                "<p>段落</p>".repeat(200),
                link("c")
            );
            book_of([&chapter, "<p>b</p>", "<p>c</p>"], &[])
        });
        let at_the_end = tab_until(&root, cx, |at| at.starts_with("viewer:file-viewer-book-0-1-"));
        redraw(&root, cx);
        let id = at_the_end.trim_start_matches("viewer:").to_owned();
        let is_in_view = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let stop = root.detail_ref().unwrap().viewer_stops.stop(id.clone(), cx);
                let view = stop.within.as_ref().expect("the chapter scrolls").bounds();
                view.left() <= stop.bounds().left() && stop.bounds().right() <= view.right()
            })
        };
        assert!(is_in_view(cx));
        tab_until(&root, cx, |at| at.starts_with("viewer:file-viewer-book-0-203-"));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-book-part 0 1"), "it is far above the view");
        wheel(&root, cx, -10_000_000.);
        assert!(drawn(cx, "file-viewer-book-part 0 1"));
        assert!(is_in_view(cx));
        // A chapter gone to is shown from its start, down and across.
        click(&root, cx, "file-viewer-book-entry 章 2");
        assert!(drawn(cx, "file-viewer-book-part 1 0"));
        click(&root, cx, "file-viewer-book-entry 章 1");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-book-part 0 1"));
        assert!(!is_in_view(cx), "the table is at its start");
    }

    // As in a browser: the keys go on from the link pressed.
    #[test]
    fn a_link_of_a_chapter_has_the_keys_once_it_is_pressed() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let chapter: String = (0..3)
                .map(|i| format!(r#"<p><a href="https://example.com/{i}">{i} 番目</a>の段落</p>"#))
                .collect();
            book_of([&chapter, "<p>b</p>", "<p>c</p>"], &[])
        });
        let second = tab_until(&root, cx, |at| at.starts_with("viewer:file-viewer-book-0-1-"));
        tab_until(&root, cx, |at| at == "viewer:book-previous");
        redraw(&root, cx);
        let link = root.read_with(cx, |root, cx| {
            let id = second.trim_start_matches("viewer:").to_owned();
            root.detail_ref().unwrap().viewer_stops.stop(id, cx).bounds()
        });
        cx.simulate_click(link.center(), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/1"));
        assert_eq!(at(&root, cx), second);
        tab(&root, cx, false);
        assert!(at(&root, cx).starts_with("viewer:file-viewer-book-0-2-"));
    }

    // Its headings turn out higher than told, and its end further down than the bar has it.
    #[test]
    fn the_end_of_a_chapter_little_higher_than_the_view_is_come_to_at_once() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let chapter = "<h1>見出し</h1><p>段落</p>".repeat(20);
            book_of([&chapter, "<p>b</p>", "<p>c</p>"], &[])
        });
        let mut end = || {
            cx.simulate_keystrokes("end");
            redraw(&root, cx);
            let last = cx.debug_bounds("file-viewer-book-part 0 39").expect("it is in view");
            f32::from(last.top())
        };
        let (once, twice) = (end(), end());
        assert!((once - twice).abs() <= 1., "{once}, then {twice}");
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
        wheel(&root, cx, 3000.);
        assert!(!drawn(cx, "file-viewer-book-part 0 1"));
        // Pages further down, the end of the pick.
        let named = |i: usize| -> &'static str { format!("file-viewer-book-part 0 {i}").leak() };
        let first = (2..1500).find(|i| drawn(cx, named(*i))).expect("parts are in view");
        let to = part(cx, named(first + 3));
        cx.simulate_click(gpui::point(to.right() - px(1.), to.center().y), Modifiers::shift());
        redraw(&root, cx);
        wheel(&root, cx, 3000.);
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
        wheel(&root, cx, 10_000_000.);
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
        wheel(&root, cx, 10_000_000.);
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
