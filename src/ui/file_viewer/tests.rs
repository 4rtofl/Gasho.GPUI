// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; and of 4rtofl/Gasho.GPUI#708, of 4rtofl/Gasho.GPUI#726 and of
//! 4rtofl/Gasho.GPUI#747, in the modules named `pages`.

use super::formats::{Contents, Format, Reads, kind};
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
}

// Condition 2 of 4rtofl/Gasho.GPUI#726: how it is drawn is tried in `tests/file_viewer.rs`.
#[test]
fn the_text_and_the_tables_of_a_doc_are_kept_without_what_word_hides() {
    let document = docboss_doc::read(include_bytes!("../../../tests/fixtures/word/plain.doc")).unwrap();
    let body = super::doc::body(&document);
    let said: Vec<String> = body
        .split("</w:p>")
        .map(|paragraph| {
            let parts = paragraph.split('<').filter_map(|part| part.split_once('>'));
            parts.map(|(_, text)| text).collect()
        })
        .filter(|text: &String| !text.is_empty())
        .collect();
    assert_eq!(
        said,
        [
            "日",
            "本",
            "中",
            "品目",
            "金額",
            "りんご",
            "赤",
            "120 円",
            "見出し",
            "1.一つめ",
            "2.二つめ",
            "残る文字 &lt;&amp;&gt; ",
        ]
    );
    assert_eq!(body.matches("<w:tr>").count(), 2);
    assert_eq!(
        body.matches(r#"<w:gridSpan w:val="2"/>"#).count(),
        1,
        "品目 is over two columns"
    );
}

/// The texts of each slide of `deck`, and which are titles.
fn texts(deck: &super::ppt::Deck) -> Vec<Vec<(bool, &str)>> {
    deck.slides
        .iter()
        .map(|slide| slide.iter().map(|text| (text.title, text.said.as_str())).collect())
        .collect()
}

// Condition 2 of 4rtofl/Gasho.GPUI#747: how it is drawn is tried in `tests/file_viewer.rs`.
#[test]
fn the_text_of_each_slide_of_a_ppt_is_read_without_the_notes() {
    let deck = super::ppt::read(include_bytes!("../../../tests/fixtures/slides/plain.ppt")).unwrap();
    assert_eq!((deck.width, deck.height), (5760, 4320));
    assert_eq!(
        texts(&deck),
        [
            vec![(true, "売上の見通し"), (false, "国内\r海外\rシンガポール")],
            vec![(false, "残る文字 <&> ABC"), (false, "品目"), (false, "金額")],
            vec![],
            vec![(false, "日")],
            vec![(false, "本")],
        ]
    );
}

/// PowerPoint, unlike the LibreOffice that made the file above, keeps the titles and the bodies apart from their slides,
/// and adds what is changed after what was there.
#[test]
fn a_ppt_as_powerpoint_saves_it_again_is_read_as_it_is_last() {
    fn record(head: u16, kind: u16, payload: &[u8]) -> Vec<u8> {
        let size = payload.len() as u32;
        [
            &head.to_le_bytes()[..],
            &kind.to_le_bytes(),
            &size.to_le_bytes(),
            payload,
        ]
        .concat()
    }
    let container = |kind: u16, records: &[Vec<u8>]| record(0xF, kind, &records.concat());
    let words = |words: &[u32]| words.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>();
    let atom = |kind: u16, its: &[u32]| record(0, kind, &words(its));
    let chars = |text: &str| {
        record(
            0,
            4000,
            &text.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>(),
        )
    };
    let slide = |boxes: &[Vec<u8>]| container(1006, &[container(1036, boxes)]);
    let text_box = |records: &[Vec<u8>]| container(0xF00D, records);

    let slides = container(
        4080,
        &[
            atom(1011, &[2, 0, 2, 256, 0]),
            atom(3999, &[1]),
            chars("本文"),
            atom(3999, &[0]),
            record(0, 4008, b"Title"),
        ],
    );
    let notes = record(0x2F, 4080, &atom(1011, &[9, 0, 0, 256, 0]));
    let mut file = Vec::new();
    let mut put = |record: Vec<u8>| {
        file.extend_from_slice(&record);
        (file.len() - record.len()) as u32
    };
    let document = put(container(1000, &[atom(1001, &[7680, 4320]), slides, notes]));
    let before = put(slide(&[text_box(&[atom(3999, &[4]), chars("前の版")])]));
    let directory = put(atom(6002, &[1 | (2 << 20), document, before]));
    let first = put(atom(4085, &[256, 0, 0, directory, 1, 3, 0]));
    let after = put(slide(&[
        text_box(&[atom(3998, &[0])]),
        text_box(&[atom(3998, &[1])]),
        // The number of the slide.
        text_box(&[atom(3999, &[4]), record(0, 4008, b"*"), atom(4056, &[0])]),
    ]));
    let directory = put(atom(6002, &[2 | (1 << 20), after]));
    let last = put(atom(4085, &[256, 0, first, directory, 1, 3, 0]));
    let user = atom(4086, &[20, 0xE391_C05F, last]);

    let deck = super::ppt::deck(&file, &user).unwrap();
    assert_eq!((deck.width, deck.height), (7680, 4320));
    assert_eq!(texts(&deck), [[(true, "Title"), (false, "本文")]]);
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

    // The pages gone to do not wait for one that takes long.
    #[test]
    fn a_page_out_of_view_is_given_up_before_that() {
        let mut pages = opened("exec sleep 60");
        assert_eq!(draw(&mut pages, 0, WITHIN, true), Ok(b"abcd".to_vec()), "drawn at once");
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

    /// The conditions of 4rtofl/Gasho.GPUI#708, with a process that draws pages of nothing.
    mod pages {
        use std::path::PathBuf;

        use gpui::{Bounds, PinchEvent, Pixels, ScrollDelta, ScrollEvent, point};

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

        #[test]
        fn a_page_wider_than_the_box_is_moved_aslant_and_leaves_the_bars_their_room() {
            let hub = hub(&[("a.PDF", "%PDF")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("wide", 1, 0));
            open(&root, cx);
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
            scroll(&root, cx, -9000., Modifiers::none());
            assert!(drawn(cx, "file-viewer-place 3 / 3"));
            assert!(
                asked("broken").iter().any(|(page, _)| *page == 3),
                "the others are drawn"
            );
            close(&root, cx);
        }

        // Condition 2 of 4rtofl/Gasho.GPUI#726.
        #[test]
        fn only_a_doc_is_said_not_to_look_as_it_does_in_word() {
            let hub = hub(&[("a.doc", "DOC"), ("a.docx", "DOCX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("word", 1, 0));
            let note = "file-viewer-note 古い形式の Word ファイルなので、本文の文字と表だけを表示しています。元の見た目とは違います。";
            for (file, said) in [("/repo/a.doc", true), ("/repo/a.docx", false)] {
                sent(&root, cx, file);
                click(&root, cx, "sent-file-chip");
                assert!(drawn(cx, "file-viewer-page 1"), "{file}");
                assert_eq!(drawn(cx, note), said, "{file}");
                close(&root, cx);
            }
            asked("word");
        }

        // Condition 1 of 4rtofl/Gasho.GPUI#747.
        #[test]
        fn a_pptx_of_five_slides_is_shown_one_at_a_time_and_the_arrows_go_to_the_others() {
            let hub = hub(&[("a.pptx", "PPTX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("slides", 5, 0));
            let press = |cx: &mut VisualTestContext, key: &str| {
                cx.simulate_keystrokes(key);
                redraw(&root, cx);
            };
            let whole = |cx: &mut VisualTestContext, slide: &'static str| {
                let (slide, pages) = (
                    cx.debug_bounds(slide).expect("the slide is drawn"),
                    cx.debug_bounds("file-viewer-pages").unwrap(),
                );
                slide.top() >= pages.top() && slide.bottom() <= pages.bottom()
            };
            let pages = |asked: Vec<(usize, f32)>| asked.into_iter().map(|(page, _)| page).collect::<Vec<_>>();
            sent(&root, cx, "/repo/a.pptx");
            click(&root, cx, "sent-file-chip");
            assert!(drawn(cx, "file-viewer-place 1 / 5"));
            assert!(whole(cx, "file-viewer-page 1"));
            assert!(!drawn(cx, "file-viewer-page 2"));
            assert_eq!(pages(asked("slides")), [1, 2], "the next one ahead");

            press(cx, "right");
            assert!(drawn(cx, "file-viewer-place 2 / 5"));
            assert!(whole(cx, "file-viewer-page 2"));
            assert!(!drawn(cx, "file-viewer-page 1"));
            assert_eq!(pages(asked("slides")), [3]);
            press(cx, "left");
            assert!(drawn(cx, "file-viewer-place 1 / 5"));
            press(cx, "left");
            assert!(drawn(cx, "file-viewer-place 1 / 5"), "there is none before it");

            for place in [
                "file-viewer-place 2 / 5",
                "file-viewer-place 3 / 5",
                "file-viewer-place 4 / 5",
                "file-viewer-place 5 / 5",
                "file-viewer-place 5 / 5",
            ] {
                click(&root, cx, "file-viewer-next");
                assert!(drawn(cx, place), "{place}");
            }
            click(&root, cx, "file-viewer-previous");
            assert!(drawn(cx, "file-viewer-place 4 / 5"));

            for _ in 0..3 {
                click(&root, cx, "file-viewer-zoom-in");
            }
            assert!(!whole(cx, "file-viewer-page 4"));
            click(&root, cx, "file-viewer-zoom-whole");
            assert!(whole(cx, "file-viewer-page 4"));
            asked("slides");
            close(&root, cx);
        }

        // Condition 2 of 4rtofl/Gasho.GPUI#747.
        #[test]
        fn only_a_ppt_is_said_not_to_look_as_it_does_in_powerpoint() {
            let hub = hub(&[("a.ppt", "PPT"), ("a.pptx", "PPTX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("powerpoint", 2, 0));
            let note = "file-viewer-note 古い形式の PowerPoint ファイルなので、スライドの文字だけを表示しています。元の見た目とは違います。";
            for (file, said) in [("/repo/a.ppt", true), ("/repo/a.pptx", false)] {
                sent(&root, cx, file);
                click(&root, cx, "sent-file-chip");
                assert!(drawn(cx, "file-viewer-place 1 / 2"), "{file}");
                assert!(!drawn(cx, "file-viewer-page 2"), "{file}");
                assert_eq!(drawn(cx, note), said, "{file}");
                close(&root, cx);
            }
            asked("powerpoint");
        }

        // Condition 5 of 4rtofl/Gasho.GPUI#747, with the tests of the PDF and of Word above.
        #[test]
        fn the_arrows_leave_a_pdf_and_a_word_file_where_they_are_scrolled() {
            let hub = hub(&[("a.PDF", "%PDF"), ("a.docx", "DOCX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("still", 3, 0));
            for file in ["/repo/a.PDF", "/repo/a.docx"] {
                sent(&root, cx, file);
                click(&root, cx, "sent-file-chip");
                scroll(&root, cx, -1300., Modifiers::none());
                let page = cx.debug_bounds("file-viewer-page 2");
                assert!(page.is_some(), "{file}");
                for key in ["right", "left", "left"] {
                    cx.simulate_keystrokes(key);
                    redraw(&root, cx);
                    assert!(drawn(cx, "file-viewer-place 2 / 3"), "{file}: {key}");
                    assert_eq!(cx.debug_bounds("file-viewer-page 2"), page, "{file}: {key}");
                }
                assert!(
                    drawn(cx, "file-viewer-page 1") || drawn(cx, "file-viewer-page 3"),
                    "{file}"
                );
                assert!(
                    !drawn(cx, "file-viewer-next") && !drawn(cx, "file-viewer-previous"),
                    "{file}"
                );
                assert!(drawn(cx, "file-viewer-zoom-width"), "{file}");
                close(&root, cx);
            }
            asked("still");
        }
    }
}
