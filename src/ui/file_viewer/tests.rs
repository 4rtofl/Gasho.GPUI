// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; and of 4rtofl/Gasho.GPUI#708, in the modules named `pages`.

use std::path::Path;

use super::formats::{Contents, Format, Reads, kind};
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
        reads: Reads::Whole(|_| Contents::Unknown),
    };
    for size in [json.max_bytes + 1, MAX_BYTES + 1] {
        assert_eq!(too_large(&json, "a.json", size), "10MB まで", "{size}");
    }
}

#[test]
fn a_text_is_told_by_its_bytes_and_any_other_file_is_not_read_as_one() {
    let Reads::Whole(read) = Format::by_id("text").unwrap().reads else {
        panic!("a text is read at once")
    };
    let read = |bytes: &[u8]| read(bytes.to_vec());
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

    use super::super::formats::{Contents, Format};
    use super::super::reader::{Failure, WITHIN, end_after, ends_within, read};

    #[cfg(unix)]
    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    fn read_by(command: Command, bytes: usize, within: Duration) -> Result<Contents, Failure> {
        read(command, vec![b'a'; bytes], within, &AtomicBool::new(false))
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
        assert_eq!(read(endless(), vec![b'a'], WITHIN, &stop), Err(Failure::Stopped));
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

    // It ends as the app closes the file or is gone (`tests/file_viewer.rs`), however long that is open.
    #[test]
    fn a_process_that_draws_pages_does_not_end_by_itself() {
        let ends = |id: &str| ends_within(&Format::by_id(id).unwrap().reads);
        assert_eq!(ends("pdf"), None);
        assert!(ends("text").is_some_and(|within| within > WITHIN));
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

/// What draws the pages of a file apart from the app. The app itself, started to draw them, is tried in
/// `tests/file_viewer.rs`, and the window that shows them in `window::pages`.
#[cfg(unix)]
mod pages {
    use std::process::Command;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    use std::time::{Duration, Instant};

    use super::super::pages::{PageSize, Pages, Part, open};
    use super::super::reader::{Failure, WITHIN};

    /// A process that reads the file, tells of three pages, and draws any but the second, which it meets with `second`.
    fn three_pages(second: &str) -> Command {
        let size = r#"{"width":1,"height":1}"#;
        let opened = format!(r#"{{"Ok":[{size},{size},{size}]}}"#);
        let script = format!(
            r#"read -r size; head -c "$size" > /dev/null; printf '%s\n%s' {} '{opened}'
            while read -r page rest; do [ "$page" = 1 ] && {second}; printf '4\nabcd'; done"#,
            opened.len()
        );
        let mut command = Command::new("sh");
        command.args(["-c", &script]);
        command
    }

    fn opened(second: &'static str) -> Pages {
        // More than a pipe holds.
        let file = vec![b'a'; 1024 * 1024];
        let (pages, sizes) = open(move || three_pages(second), file, WITHIN, Arc::default()).unwrap();
        let size = PageSize { width: 1., height: 1. };
        assert_eq!(sizes, [size; 3]);
        pages
    }

    /// One pixel of `page`, given `within`.
    fn draw(pages: &mut Pages, page: usize, within: Duration, unwanted: bool) -> Result<Vec<u8>, Failure> {
        let part = Part {
            page,
            scale: 1.,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        pages.draw(&part, within, &AtomicBool::new(unwanted))
    }

    // Condition 6.
    #[test]
    fn a_page_that_takes_30_seconds_is_given_up_and_the_others_are_drawn() {
        assert_eq!(WITHIN, Duration::from_secs(30));
        let mut pages = opened("exec sleep 60");
        assert_eq!(draw(&mut pages, 0, WITHIN, false), Ok(b"abcd".to_vec()));
        let started = Instant::now();
        assert_eq!(
            draw(&mut pages, 1, Duration::from_millis(200), false),
            Err(Failure::TimedOut)
        );
        assert!(started.elapsed() >= Duration::from_millis(200));
        assert!(started.elapsed() < Duration::from_secs(10), "its process was ended");
        assert_eq!(draw(&mut pages, 2, WITHIN, false), Ok(b"abcd".to_vec()));
    }

    #[test]
    fn a_page_that_crashes_the_process_is_given_up_and_the_others_are_drawn() {
        let mut pages = opened("kill -SEGV $$");
        assert_eq!(draw(&mut pages, 0, WITHIN, false), Ok(b"abcd".to_vec()));
        assert_eq!(draw(&mut pages, 1, WITHIN, false), Err(Failure::Crashed));
        assert_eq!(draw(&mut pages, 2, WITHIN, false), Ok(b"abcd".to_vec()));
    }

    // What the process kept of the pages it drew before can be what filled its memory.
    #[test]
    fn a_page_that_crashes_a_process_that_drew_others_is_drawn_by_one_of_its_own() {
        let crashed = std::env::temp_dir().join(format!("gasho-pages-{}-crashed", std::process::id()));
        let _ = std::fs::remove_file(&crashed);
        let once = format!("[ ! -e '{0}' ] && : > '{0}' && kill -SEGV $$", crashed.display());
        let mut pages = opened(once.leak());
        assert_eq!(draw(&mut pages, 0, WITHIN, false), Ok(b"abcd".to_vec()));
        assert_eq!(draw(&mut pages, 1, WITHIN, false), Ok(b"abcd".to_vec()));
        assert!(std::fs::remove_file(&crashed).is_ok(), "it crashed the first one");
    }

    // One that has drawn nothing yet crashes for the page itself, which can take long before it does.
    #[test]
    fn a_page_that_crashes_the_process_as_the_first_it_draws_is_not_tried_again() {
        let tries = std::env::temp_dir().join(format!("gasho-pages-{}-tries", std::process::id()));
        let _ = std::fs::remove_file(&tries);
        let each = format!("printf x >> '{}' && kill -SEGV $$", tries.display());
        let mut pages = opened(each.leak());
        assert_eq!(draw(&mut pages, 1, WITHIN, false), Err(Failure::Crashed));
        assert_eq!(std::fs::read_to_string(&tries).unwrap(), "x");
        std::fs::remove_file(&tries).unwrap();
        assert_eq!(draw(&mut pages, 0, WITHIN, false), Ok(b"abcd".to_vec()));
    }

    // The pages gone to do not wait for one that takes long.
    #[test]
    fn a_page_out_of_view_is_given_up_before_that() {
        let mut pages = opened("exec sleep 60");
        // Tried again where the machine is so busy that it takes long.
        let drawn = (0..9).find_map(|_| draw(&mut pages, 0, WITHIN, true).ok());
        assert_eq!(drawn, Some(b"abcd".to_vec()), "drawn at once");
        let started = Instant::now();
        assert_eq!(draw(&mut pages, 1, WITHIN, true), Err(Failure::Stopped));
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(
            draw(&mut pages, 1, Duration::from_millis(200), false),
            Err(Failure::TimedOut)
        );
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
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, Stage, TextPane, text_focused};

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
        let (root, cx) = window(app, &hub, || Command::new("cat"));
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
            let (root, cx) = window(&mut app, &hub, || Command::new("cat"));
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

    /// The conditions of 4rtofl/Gasho.GPUI#708, with a process that draws pages of nothing.
    mod pages {
        use std::path::PathBuf;

        use gpui::{Bounds, Context, PinchEvent, Pixels, ScrollDelta, ScrollEvent, point};

        use super::*;

        /// Where the process of the test `name` writes down the parts it is asked for.
        fn asked_file(name: &str) -> PathBuf {
            std::env::temp_dir().join(format!("gasho-pages-{}-{name}", std::process::id()))
        }

        /// A process that tells of `count` pages of 600 by 800 points and draws them black, but the page `broken` (from
        /// 1), which crashes it.
        fn drawer(name: &str, count: usize, broken: usize) -> Command {
            let sizes = vec![r#"{"width":600,"height":800}"#; count].join(",");
            let opened = format!(r#"{{"Ok":[{sizes}]}}"#);
            let mut command = sh(r#"read -r size; head -c "$size" > /dev/null
                printf '%s\n%s' "${#OPENED}" "$OPENED"
                while read -r page scale x y width height; do
                    echo "$page $scale" >> "$ASKED"
                    [ "$((page + 1))" = "$BROKEN" ] && exit 3
                    bytes=$((width * height * 4)); echo "$bytes"; head -c "$bytes" /dev/zero
                done"#);
            command
                .env("OPENED", opened)
                .env("ASKED", asked_file(name))
                .env("BROKEN", broken.to_string());
            command
        }

        /// The parts asked for since this was asked last: their pages (from 1), and at which scale.
        fn asked(name: &str) -> Vec<(usize, f32)> {
            let file = asked_file(name);
            let asked = std::fs::read_to_string(&file).unwrap_or_default();
            let _ = std::fs::remove_file(file);
            asked
                .lines()
                .map(|line| {
                    let (page, scale) = line.split_once(' ').expect("a part");
                    (page.parse::<usize>().unwrap() + 1, scale.parse().unwrap())
                })
                .collect()
        }

        fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
            sent(root, cx, "/repo/a.PDF");
            click(root, cx, "sent-file-chip");
        }

        fn scroll(root: &Entity<Root>, cx: &mut VisualTestContext, up: f32, modifiers: Modifiers) {
            scroll_by(root, cx, ScrollDelta::Pixels(point(px(0.), px(up))), modifiers);
        }

        fn scroll_by(root: &Entity<Root>, cx: &mut VisualTestContext, delta: ScrollDelta, modifiers: Modifiers) {
            let at = cx
                .debug_bounds("file-viewer-pages")
                .expect("the pages are drawn")
                .center();
            cx.simulate_event(ScrollEvent {
                position: at,
                delta,
                modifiers,
                ..ScrollEvent::default()
            });
            redraw(root, cx);
        }

        // Condition 1.
        #[test]
        fn a_pdf_of_three_pages_opens_at_the_first_and_scrolls_to_the_third() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("scrolled", 3, 0));
            open(&root, cx);
            assert!(drawn(cx, "file-viewer-facts PDF ファイル · 4 B"));
            assert!(drawn(cx, "file-viewer-place 1 / 3"));
            assert!(drawn(cx, "file-viewer-page 1"));
            assert_eq!(asked("scrolled").first().map(|(page, _)| *page), Some(1));
            scroll(&root, cx, -1300., Modifiers::none());
            assert!(drawn(cx, "file-viewer-place 2 / 3"));
            scroll(&root, cx, -9000., Modifiers::none());
            assert!(drawn(cx, "file-viewer-place 3 / 3"));
            assert!(asked("scrolled").iter().any(|(page, _)| *page == 3));
            assert!(drawn(cx, "file-viewer-save") && drawn(cx, "file-viewer-open-elsewhere"));
            close(&root, cx);
        }

        // Condition 2.
        #[test]
        fn the_page_in_view_is_drawn_again_as_large_as_it_is_zoomed() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("zoomed", 3, 0));
            open(&root, cx);
            assert!(drawn(cx, "file-viewer-zoom 100%"), "no larger than it is");
            let device = cx.update(|window, _| window.scale_factor());
            let scale = |zoom: f32| zoom * 96. / 72. * device;
            let only = |zoom: f32, asked: Vec<(usize, f32)>| {
                assert_eq!(asked.first().map(|(page, _)| *page), Some(1), "{zoom}");
                assert!(asked.iter().all(|(_, at)| (at - scale(zoom)).abs() < 0.01), "{asked:?}");
            };
            only(1., asked("zoomed"));

            click(&root, cx, "file-viewer-zoom-in");
            assert!(drawn(cx, "file-viewer-zoom 110%"));
            only(1.1, asked("zoomed"));
            click(&root, cx, "file-viewer-zoom-out");
            click(&root, cx, "file-viewer-zoom-out");
            assert!(drawn(cx, "file-viewer-zoom 90%"));
            asked("zoomed");

            click(&root, cx, "file-viewer-zoom-width");
            let (page, pages) = (
                cx.debug_bounds("file-viewer-page 1").unwrap(),
                cx.debug_bounds("file-viewer-pages").unwrap(),
            );
            assert!(pages.size.width - page.size.width < px(40.), "as wide as the box");
            only(f32::from(page.size.width) / 800., asked("zoomed"));

            // A wheel turned across, with Ctrl, zooms by nothing: they stay as wide as the box, also as it changes.
            scroll_by(&root, cx, ScrollDelta::Lines(point(3., 0.)), Modifiers::control());
            for width in [1100., 1400.] {
                cx.simulate_resize(size(px(width), px(900.)));
                redraw(&root, cx);
                let page = cx.debug_bounds("file-viewer-page 1").unwrap();
                let pages = cx.debug_bounds("file-viewer-pages").unwrap();
                let beside = pages.size.width - page.size.width;
                assert!(px(0.) < beside && beside < px(40.), "{width}: {beside:?}");
            }
            asked("zoomed");

            // A notch of a mouse's wheel.
            scroll_by(&root, cx, ScrollDelta::Lines(point(0., 3.)), Modifiers::control());
            let zoomed = cx.debug_bounds("file-viewer-page 1").unwrap();
            let grown = zoomed.size.width / page.size.width;
            assert!((1.1..1.2).contains(&grown), "Ctrl and the wheel: {grown}");
            only(f32::from(zoomed.size.width) / 800., asked("zoomed"));
            // Over the scrollbar too.
            cx.simulate_event(ScrollEvent {
                position: point(pages.right() - px(3.), pages.center().y),
                delta: ScrollDelta::Lines(point(0., 3.)),
                modifiers: Modifiers::control(),
                ..ScrollEvent::default()
            });
            redraw(&root, cx);
            let again = cx.debug_bounds("file-viewer-page 1").unwrap();
            assert!(again.size.width / zoomed.size.width > 1.1, "{again:?}");
            close(&root, cx);
            asked("zoomed");
        }

        // Pages that fit in the box, too, once it is narrower than they are.
        #[test]
        fn what_is_in_the_middle_of_the_box_stays_there_as_the_window_is_made_narrower_or_wider() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("resized", 1, 0));
            open(&root, cx);
            for _ in 0..2 {
                click(&root, cx, "file-viewer-zoom-in");
            }
            assert!(drawn(cx, "file-viewer-zoom 125%"));
            let off = |cx: &mut VisualTestContext| {
                let page = cx.debug_bounds("file-viewer-page 1").unwrap();
                f32::from(page.center().x - cx.debug_bounds("file-viewer-pages").unwrap().center().x)
            };
            let resize = |cx: &mut VisualTestContext, width: f32| {
                cx.simulate_resize(size(px(width), px(900.)));
                redraw(&root, cx);
            };
            for width in [800., 900., 1400., 800.] {
                resize(cx, width);
                assert!(off(cx).abs() < 1., "{width}: {}", off(cx));
            }
            let pages = cx.debug_bounds("file-viewer-pages").unwrap();
            assert!(pages.size.width < px(900.), "narrower than the page: {pages:?}");
            scroll_by(
                &root,
                cx,
                ScrollDelta::Pixels(point(px(-50.), px(0.))),
                Modifiers::none(),
            );
            assert!((off(cx) + 50.).abs() < 1., "{}", off(cx));
            resize(cx, 850.);
            assert!((off(cx) + 50.).abs() < 1., "{}", off(cx));
            // At the end of a page, its edge.
            scroll_by(
                &root,
                cx,
                ScrollDelta::Pixels(point(px(-900.), px(0.))),
                Modifiers::none(),
            );
            for width in [850., 900.] {
                resize(cx, width);
                let page = cx.debug_bounds("file-viewer-page 1").unwrap();
                let beside = cx.debug_bounds("file-viewer-pages").unwrap().right() - page.right();
                assert!((beside - px(12.)).abs() < px(1.), "{width}: {beside:?}");
            }
            close(&root, cx);
            asked("resized");
        }

        #[test]
        fn a_pdf_opened_by_a_key_is_zoomed_by_the_keys_alone() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            READER.set(Some(|| drawer("keys", 1, 0)));
            let text = format!("見て\n@{ATTACHED}a.PDF");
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
            assert!(drawn(cx, "file-viewer-zoom 100%"));
            assert_eq!(at(&root, cx), "viewer:close");
            for button in ["zoom-out", "zoom-in", "zoom-width", "open-elsewhere", "save", "close"] {
                tab(&root, cx, false);
                assert_eq!(at(&root, cx), format!("viewer:{button}"));
            }

            tab(&root, cx, false);
            press_and_let_go(&root, cx, "enter");
            assert!(drawn(cx, "file-viewer-zoom 90%"));
            for _ in 0..8 {
                press_and_let_go(&root, cx, "enter");
            }
            assert!(drawn(cx, "file-viewer-zoom 25%"), "the last step");
            assert_eq!(at(&root, cx), "viewer:zoom-out", "it keeps the keys");

            tab(&root, cx, false);
            press_and_let_go(&root, cx, "space");
            assert!(drawn(cx, "file-viewer-zoom 33%"));

            tab(&root, cx, false);
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            let (page, pages) = (
                cx.debug_bounds("file-viewer-page 1").unwrap(),
                cx.debug_bounds("file-viewer-pages").unwrap(),
            );
            assert!(pages.size.width - page.size.width < px(40.), "as wide as the box");
            assert_eq!(at(&root, cx), "viewer:zoom-width");

            // Nor does a pinch need the pointer moved after a key.
            cx.simulate_event(PinchEvent {
                position: pages.center(),
                delta: -0.5,
                ..PinchEvent::default()
            });
            redraw(&root, cx);
            let pinched = cx.debug_bounds("file-viewer-page 1").unwrap();
            assert!(
                (pinched.size.width * 2. - page.size.width).abs() < px(1.),
                "{pinched:?}"
            );
            // One over what is over the Viewer is not the Viewer's.
            cx.update(|window, cx| root.update(cx, |root, cx| root.toggle_palette(window, cx)));
            settle(&root, cx);
            assert!(drawn(cx, "palette-frame"));
            cx.simulate_event(PinchEvent {
                position: pages.center(),
                delta: 0.5,
                ..PinchEvent::default()
            });
            settle(&root, cx);
            assert_eq!(cx.debug_bounds("file-viewer-page 1"), Some(pinched));
            root.update(cx, |root, cx| root.close_palette(cx));
            settle(&root, cx);
            close(&root, cx);
            asked("keys");
        }

        // As those of a text: whatever of the Viewer has the focus, and Space once the pages were pressed.
        #[test]
        fn the_keys_scroll_the_pages() {
            /// Where the first page is once `keys` were pressed.
            fn press(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &str) -> (f32, f32) {
                cx.simulate_keystrokes(keys);
                redraw(root, cx);
                let page = cx.debug_bounds("file-viewer-page 1").expect("the first page is near");
                (page.left().into(), page.top().into())
            }
            let near = |(x, y): (f32, f32), (left, top): (f32, f32)| (x - left).abs() < 1. && (y - top).abs() < 1.;

            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("keyed", 3, 0));
            open(&root, cx);
            let start = press(&root, cx, "up");
            let line = press(&root, cx, "down");
            assert!(near(line, (start.0, start.1 - 40.)), "{start:?} {line:?}");
            let page = press(&root, cx, "pagedown");
            assert!(page.0 == line.0 && page.1 < line.1 - 200., "{page:?}");
            assert!(near(press(&root, cx, "pageup"), line));
            assert!(near(press(&root, cx, "up"), start));
            assert!(near(press(&root, cx, "right"), start), "it is as wide as the box");
            cx.simulate_keystrokes("end");
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-place 3 / 3"));
            assert!(near(press(&root, cx, "home"), start));

            click(&root, cx, "file-viewer-pages");
            assert!(near(press(&root, cx, "space"), (page.0, page.1 + 40.)), "a page");
            assert!(near(press(&root, cx, "shift-space"), start));

            for _ in 0..5 {
                click(&root, cx, "file-viewer-zoom-in");
            }
            assert!(drawn(cx, "file-viewer-zoom 200%"));
            let middle = press(&root, cx, "home");
            let right = press(&root, cx, "right");
            assert!(near(right, (middle.0 - 40., middle.1)), "{middle:?} {right:?}");
            assert!(near(press(&root, cx, "left"), middle));
            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer"));
            asked("keyed");
        }

        // The panel has the text of one that is all text to show, which is not what it is opened for.
        #[test]
        fn a_pdf_that_is_all_text_opens_in_the_viewer_from_the_panel_too() {
            fn read(root: &mut Root, cx: &mut Context<Root>) {
                let file = json!({"path": "a.PDF", "size": 4, "mtime": 1, "text": "%PDF", "writable": true});
                root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                cx.notify();
            }

            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("text", 3, 0));
            root.update(cx, |root, cx| {
                root.open_file("a.PDF".into(), cx);
                read(root, cx);
            });
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-place 1 / 3"));
            close(&root, cx);
            assert!(drawn(cx, "panel-file-text"), "the panel shows its text");
            root.update(cx, read);
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer"), "read again, it opens nothing");
            click(&root, cx, "panel-file-viewer");
            assert!(drawn(cx, "file-viewer-place 1 / 3"), "the panel has the way back to it");
            close(&root, cx);
            asked("text");

            // Not over its text being edited.
            root.update(cx, |root, cx| {
                root.open_file("a.PDF".into(), cx);
                read(root, cx);
                root.edit_panel_file(cx);
            });
            redraw(&root, cx);
            assert!(root.read_with(cx, |root, _| root.panel_file_input().is_some()));
            assert!(!drawn(cx, "file-viewer"));
        }

        // As what Git LFS leaves where it has not fetched the file, and an empty one.
        #[test]
        fn a_text_that_is_a_pdf_by_its_name_alone_stays_in_the_panel() {
            let hub = hub(&[("a.pdf", "")]);
            for text in ["version https://git-lfs.github.com/spec/v1\n", ""] {
                let mut app = TestAppContext::single();
                let (root, cx) = window(&mut app, &hub, no_text);
                let file = json!({"path": "a.pdf", "size": 4, "mtime": 1, "text": text, "writable": true});
                root.update(cx, |root, cx| {
                    root.open_file("a.pdf".into(), cx);
                    root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                    cx.notify();
                });
                redraw(&root, cx);
                assert!(drawn(cx, "panel-content"));
                assert!(!drawn(cx, "file-viewer"), "{text:?}");
                assert!(!drawn(cx, "panel-file-viewer"), "{text:?}");
            }
        }

        #[test]
        fn a_page_wider_than_the_box_is_moved_aslant_and_leaves_the_bars_their_room() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("wide", 1, 0));
            open(&root, cx);
            // Nothing is painted until it begins to fade in.
            cx.executor().advance_clock(Duration::from_secs(1));
            redraw(&root, cx);
            let pages = cx.debug_bounds("file-viewer-pages").unwrap();
            let near = |a: Pixels, b: Pixels| (a - b).abs() < px(1.);
            let painted = |cx: &mut VisualTestContext, at: Bounds<Pixels>| {
                painted_boxes(cx).iter().any(|painted| {
                    let painted = painted.bounds;
                    near(painted.left(), at.left())
                        && near(painted.top(), at.top())
                        && near(painted.right(), at.right())
                        && near(painted.bottom(), at.bottom())
                })
            };
            // What the scrollbars are on, at the edges of the box.
            let bar = px(6.);
            let right = Bounds::new(point(pages.right() - bar, pages.top()), size(bar, pages.size.height));
            let under = Bounds::new(point(pages.left(), pages.bottom() - bar), size(pages.size.width, bar));
            let sheet = cx.debug_bounds("file-viewer-page 1").unwrap();
            assert!(painted(cx, sheet), "the paper is painted");
            assert!(!painted(cx, right) && !painted(cx, under));
            for _ in 0..5 {
                click(&root, cx, "file-viewer-zoom-in");
            }
            assert!(drawn(cx, "file-viewer-zoom 200%"));
            let before = cx.debug_bounds("file-viewer-page 1").unwrap();
            assert!(before.size.width > pages.size.width);
            // The paper does not come out of the round corners of what they are in.
            let stage = cx.debug_bounds("file-viewer-stage").unwrap();
            let (left, bottom) = (pages.left() - stage.left(), stage.bottom() - pages.bottom());
            assert!(left > px(4.5) && bottom > px(4.5), "{stage:?} {pages:?}");
            let aslant = ScrollDelta::Pixels(point(px(-60.), px(-100.)));
            scroll_by(&root, cx, aslant, Modifiers::none());
            let moved = cx.debug_bounds("file-viewer-page 1").unwrap().origin - before.origin;
            assert!(
                (moved.x + px(60.)).abs() < px(1.) && (moved.y + px(100.)).abs() < px(1.),
                "{moved:?}"
            );
            // Wherever the pages are scrolled to.
            assert!(painted(cx, right) && painted(cx, under));
            close(&root, cx);
            asked("wide");
        }

        // Condition 3.
        #[test]
        fn of_500_pages_only_those_near_the_view_are_drawn() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("many", 500, 0));
            open(&root, cx);
            assert!(drawn(cx, "file-viewer-place 1 / 500"));
            let pages = |asked: Vec<(usize, f32)>| asked.into_iter().map(|(page, _)| page).collect::<Vec<_>>();
            assert_eq!(pages(asked("many")), [1]);
            // The top of the page 251, 800 px a hundred percent of its 600 points wide.
            scroll(&root, cx, -(250. * (800. * 96. / 72. + 12.)), Modifiers::none());
            let middle = pages(asked("many"));
            assert!(middle.contains(&251), "{middle:?}");
            assert!(middle.iter().all(|page| (250..=252).contains(page)), "{middle:?}");
            assert!(!drawn(cx, "file-viewer-page 1"));
            // Back at the first, which was let go of.
            scroll(&root, cx, 1_000_000., Modifiers::none());
            assert_eq!(pages(asked("many")), [1]);
            close(&root, cx);
        }

        // Conditions 4, 5 and 6: what the process answers is tried in `tests/file_viewer.rs`.
        #[test]
        fn why_a_pdf_or_one_of_its_pages_is_not_shown_is_said() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || {
                sh(r#"read -r size; printf '28\n{"Err":"開けないわけ"}'; cat > /dev/null"#)
            });
            open(&root, cx);
            assert!(drawn(cx, "file-viewer-said 開けないわけ"));
            assert!(drawn(cx, "file-viewer-save") && drawn(cx, "file-viewer-open-elsewhere"));
            close(&root, cx);

            READER.set(Some(|| drawer("broken", 3, 1)));
            open(&root, cx);
            assert!(drawn(
                cx,
                "file-viewer-page 1 このページは表示できません。描く処理が、途中で止まりました。"
            ));
            asked("broken");
            redraw(&root, cx);
            assert!(asked("broken").is_empty(), "it is not tried again and again");
            click(&root, cx, "file-viewer-zoom-in");
            assert_eq!(asked("broken").len(), 1, "it is tried for another zoom");
            click(&root, cx, "file-viewer-zoom-out");
            assert!(asked("broken").is_empty(), "nor back at the first");
            scroll(&root, cx, -9000., Modifiers::none());
            assert!(drawn(cx, "file-viewer-place 3 / 3"));
            assert!(
                asked("broken").iter().any(|(page, _)| *page == 3),
                "the others are drawn"
            );
            close(&root, cx);
        }
    }
}
