// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; of 4rtofl/Gasho.GPUI#708, of 4rtofl/Gasho.GPUI#726 and of 4rtofl/Gasho.GPUI#747,
//! in the modules named `pages`; those of #727 are on the files an archive holds, with `archive/tests.rs`; those of
//! 4rtofl/Gasho.GPUI#729, on a sound; those of 4rtofl/Gasho.GPUI#709, on a workbook; those of 4rtofl/Gasho.GPUI#731, on
//! a CSV and a TSV; those of 4rtofl/Gasho.GPUI#725, on a font, with `font/tests.rs`; those of #746, on a mail, with
//! `mail/tests.rs`; those of 4rtofl/Gasho.GPUI#748, on a database; those of
//! 4rtofl/Gasho.GPUI#728, on a book; and those of #732, on a 3D model, with `model/tests.rs`.

use std::path::Path;

use gasho_gpui::i18n;
use gasho_gpui::image_view::{Point, Size};
use merman::svg::TextStyle;
use resvg::tiny_skia::Pixmap;
use resvg::usvg::fontdb::Database;
use resvg::usvg::{Group, Node, Tree, WriteOptions};

use super::super::fonts::{DEJAVU_SANS_FILE, GEN_INTERFACE_JP_FILES};
use super::diagram::Drawing;
use super::formats::{Contents, Format, Reads, kind};
use super::local::{downloads_of, is_program, keep, keep_in, local_name, place_among, sweep};
use super::{MAX_BYTES, TOO_LARGE, format_for, mermaid, too_large};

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
        "a.flatpakrepo",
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
    // But for a video, which is played before it is all read (4rtofl/Gasho.GPUI#742).
    assert!(format_for("a.mp4", 200 * MAX_BYTES).is_ok());
    // One that no format reads is not too large to be opened elsewhere.
    assert!(format_for("a.bin", MAX_BYTES).err().is_some_and(|why| why != TOO_LARGE));
    assert!(format_for("notes.md", 1024 * 1024).is_ok());
    // Logs are often larger than a text shown.
    assert!(format_for("a.jsonl", 10 * 1024 * 1024).is_ok());
    let why = format_for("a.json", 10 * 1024 * 1024 + 1).err().map(i18n::text);
    assert!(why.as_ref().is_some_and(|why| why.contains("10MB まで")), "{why:?}");
    // A table may be longer than a text shown as one.
    assert!(format_for("a.csv", MAX_BYTES).is_ok());
    assert!(format_for("a.tsv", MAX_BYTES).is_ok());
}

// Of a file with the name of a text, its format is not the reason, nor is a text of 50 MB one that could be shown.
#[test]
fn a_text_too_large_is_said_to_be_and_how_large_one_is_shown() {
    let said = |name: &str, size: u64| format_for(name, size).err().map(i18n::text);
    let large = "大きすぎるので、中身は表示しません。テキストを表示できるのは 1MB までです。";
    for name in ["notes.txt", "server.LOG", "data.xml", "main.rs"] {
        for size in [1024 * 1024 + 1, MAX_BYTES + 1] {
            assert_eq!(said(name, size).as_deref(), Some(large), "{name}: {size}");
        }
    }
    let other = said("a.bin", 2 * 1024 * 1024).expect("no format reads it");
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
        reads: Reads::Whole(|_, _| Contents::Unknown),
    };
    for size in [json.max_bytes + 1, MAX_BYTES + 1] {
        assert_eq!(too_large(&json, "a.json", size), "10MB まで", "{size}");
    }
}

// The panel shows it, as it does a text of any other name.
#[test]
fn a_text_that_tells_of_pdfs_is_a_pdf_by_its_name_alone() {
    for (name, is_one) in [("a.pdf", true), ("a.doc", false), ("a.docx", false), ("a.txt", false)] {
        let format = Format::of(name).unwrap();
        assert_eq!(format.is_in("PDF は %PDF-1.7 で始まる"), is_one, "{name}");
    }
}

#[test]
fn a_sound_and_a_video_are_read_as_such_whatever_the_case_of_their_names() {
    for (name, id) in [
        ("a.mp3", "audio"),
        ("a.wav", "audio"),
        ("a.m4a", "audio"),
        ("録音.FLAC", "audio"),
        ("a.mp3.txt", "text"),
        ("a.mp4", "video"),
        ("画面.MOV", "video"),
        ("a.webm", "video"),
        ("mp3", "text"),
    ] {
        assert_eq!(Format::of(name).map(|format| format.id), Some(id), "{name}");
    }
}

#[test]
fn a_font_a_book_or_a_workbook_is_read_as_one_whatever_the_case_of_its_name() {
    for (name, id) in [
        ("a.ttf", "font"),
        ("見本.OTF", "font"),
        ("a.woff2", "font"),
        ("a.ttf.txt", "text"),
        ("ttf", "text"),
        ("a.epub", "epub"),
        ("三つの章.EPUB", "epub"),
        ("a.epub.txt", "text"),
        ("epub", "text"),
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
    let Reads::Whole(read) = Format::by_id("text").unwrap().reads else {
        panic!("a text is read at once")
    };
    let read = |bytes: &[u8]| read(bytes.to_vec(), 0);
    assert_eq!(read("こんにちは\n".as_bytes()), Contents::Text("こんにちは\n".into()));
    assert_eq!(read(b"PK\x03\x04\x00\x00"), Contents::Unknown, "a NUL");
    // gasho-daemon looks for one in the first 8,000 bytes: the panel shows a log cut off by NULs, as a computer that lost
    // its power leaves one.
    let cut_off = format!("{}\0\0", "a".repeat(8000));
    assert_eq!(read(cut_off.as_bytes()), Contents::Text(cut_off.clone()));
    assert_eq!(read(&cut_off.as_bytes()[1..]), Contents::Unknown);
    assert_eq!(read(b"\x82\xb1\x82\xf1"), Contents::Unknown, "Shift_JIS");
    assert_eq!(kind("a.tar.gz"), "GZ ファイル");
    assert_eq!(kind("Makefile"), "ファイル");
    assert_eq!(kind("第 1 章. はじめに"), "ファイル");
    // 「1 ファイル」 would tell how many there are.
    assert_eq!(kind("server.log.1"), "ファイル");
    assert_eq!(kind("server.log.2026-12-26"), "ファイル");
    assert_eq!(kind("a.7z"), "7Z ファイル");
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

/// `text` as `mermaid.rs` makes shapes of its letters, `family` being what the diagram names.
fn letters(text: &str, family: &str) -> String {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 40"><text y="20" font-size="14" font-family="{family}">{text}</text></svg>"#
    );
    mermaid::shaped(&svg).unwrap().to_string(&WriteOptions::default())
}

// Of an emoji of several characters beside other letters, no letter of its line was found in the font that has it: a box
// was drawn for each of its emoji.
#[test]
fn an_emoji_of_several_characters_in_a_diagram_is_drawn_as_the_first_of_them() {
    let style = TextStyle {
        font_size: 14.,
        ..TextStyle::default()
    };
    for (text, drawn) in [
        ("👨‍💻 ✅ 完了", "👨 ✅ 完了"),
        ("👩🏽‍🤝‍👨🏻 組", "👩 組"),
        ("👍🏽 可", "👍 可"),
        ("🇯🇵 日本", "JP 日本"),
        ("1️⃣ 手順", "1 手順"),
        ("⚙\u{fe0f} 設定", "⚙ 設定"),
        ("🏴\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f} 旗", "🏴 旗"),
    ] {
        assert_eq!(letters(text, "sans-serif"), letters(drawn, "sans-serif"), "{text}");
        assert_eq!(mermaid::width(text, &style), mermaid::width(drawn, &style), "{text}");
    }
}

/// `text` with the attributes `on` made shapes of where the OS has DejaVu Sans alone: it has `✔`, and no letter of
/// Japanese.
fn shaped_by_dejavu(text: &str, on: &str) -> Tree {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 40"><text y="20" font-size="14" {on}>{text}</text></svg>"#
    );
    let load = |fonts: &mut Database| fonts.load_font_data(DEJAVU_SANS_FILE.to_vec());
    mermaid::shaped_in(&svg, load).unwrap()
}

fn letters_by_dejavu(text: &str) -> String {
    shaped_by_dejavu(text, "").to_string(&WriteOptions::default())
}

// Condition 8: the line was drawn in the other font, wider than it was measured, where that has all of its letters, and
// with a box in place of the letter where the two make another number of shapes of it, as of an arrow.
#[test]
fn a_letter_of_another_font_leaves_those_beside_it_as_they_are() {
    let outline = |svg: &str| {
        let (_, path) = svg.split_once(r#" d=""#).expect("its letters are shapes");
        path.split_once('"').expect("the end of the shapes").0.to_owned()
    };
    let alone = letters_by_dejavu("abc");
    let beside = letters_by_dejavu("abc ✔");
    assert!(beside.contains(&outline(&alone)), "{beside}");
    assert_ne!(beside, letters_by_dejavu("abc \u{f8ff}"), "it is no box");

    for (text, drawn) in [
        ("a -> ✔", "a → ✔"),
        ("a => b ✔ c", "a ⇒ b ✔ c"),
        // A voiced sound mark written by itself, as the names of files on macOS have it.
        ("✔ か\u{3099}", "✔ が"),
        ("か\u{3099} ✔", "が ✔"),
        // What a letter that could not be read is.
        ("a -> ✔ \u{fffd}", "a → ✔ \u{fffd}"),
    ] {
        assert_eq!(letters_by_dejavu(text), letters_by_dejavu(drawn), "{text}");
    }
    // Whatever another line has.
    let outlines = |svg: &str| -> Vec<String> {
        let paths = svg.split(r#" d=""#).skip(1);
        paths
            .map(|path| path.split_once('"').expect("the end of the shapes").0.to_owned())
            .collect()
    };
    let alone = outlines(&letters_by_dejavu("a -> ✔"));
    let beside = outlines(&letters_by_dejavu("a -> ✔</text><text>नमस्ते ✔"));
    assert!(beside.len() > alone.len() && beside.starts_with(&alone), "{beside:?}");
    // Nor does one a mark is put on, or one no font has, take the diagram away.
    for text in ["✔\u{301} a", "✔\u{3099}✔ a", "한글 ✔", "✔✔ ☑", "नमस्ते ✔"] {
        assert!(letters_by_dejavu(text).contains("<path"), "{text}");
    }
}

// The middle of a line is elsewhere in each font.
#[test]
fn a_letter_of_another_font_stands_on_the_line_of_those_beside_it() {
    fn tops(group: &Group, found: &mut Vec<f32>) {
        for node in group.children() {
            match node {
                Node::Group(group) => tops(group, found),
                Node::Text(text) => tops(text.flattened(), found),
                Node::Path(path) => found.push(path.abs_bounding_box().top()),
                Node::Image(_) => {}
            }
        }
    }
    let above = |on: &str| {
        let mut found = Vec::new();
        tops(shaped_by_dejavu("a ✔", on).root(), &mut found);
        let [letter, other] = found[..] else {
            panic!("{on}: {found:?}")
        };
        letter - other
    };
    let plain = above("");
    for name in ["central", "middle"] {
        // As the messages and the actors of a sequence diagram have them.
        let on = format!(r#"dominant-baseline="{name}" alignment-baseline="{name}""#);
        assert!((above(&on) - plain).abs() < 0.01, "{name}: {} for {plain}", above(&on));
    }
}

// Condition 8, also where a letter of the diagram is in none but the OS's fonts, among which the one it names may be.
#[test]
fn the_letters_of_a_diagram_are_those_measured_whatever_font_it_names() {
    let text = "確認 abc ✅";
    let measured = letters(text, "sans-serif");
    for family in ["Courier New", "Courier", "Arial", "DejaVu Sans Mono", "monospace"] {
        assert_eq!(letters(text, family), measured, "{family}");
    }
}

// What the window draws of a diagram.
#[test]
fn a_part_of_a_diagram_is_painted_where_it_is_and_in_its_colors() {
    // Blue, green, red: as gpui has them.
    const RED: [u8; 4] = [0, 0, 0xff, 0xff];
    let [_, red, green, blue] = mermaid::GROUND.to_be_bytes();
    let ground = [blue, green, red, 0xff];
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect x="20" width="20" height="20" fill="#ff0000"/></svg>"##;
    let drawing = Drawing::new(mermaid::Diagram {
        text: String::new(),
        svg: svg.into(),
        width: 40.,
        height: 20.,
    });
    for (from, width, scale, reds) in [(0., 40., 2., 40), (10., 20., 1., 10), (20., 20., 3., 0)] {
        let size = Size { width, height: 20. };
        let picture = drawing
            .picture(Point { x: from, y: 0. }, size, scale)
            .expect("it is painted");
        let pixels = picture.as_bytes(0).expect("a picture").as_chunks::<4>().0;
        let across = (width * scale) as usize;
        assert_eq!(pixels.len(), across * (20. * scale) as usize);
        for row in pixels.chunks(across) {
            assert!(row[..reds].iter().all(|pixel| *pixel == ground), "from {from}");
            assert!(row[reds..].iter().all(|pixel| *pixel == RED), "from {from}");
        }
    }
}

// Its text comes from an agent or from a file: nothing of this device is read for it.
#[test]
fn a_picture_a_diagram_names_is_not_looked_for_on_this_device() {
    let file = std::env::temp_dir().join(format!("gasho-diagram-{}.png", std::process::id()));
    Pixmap::new(2, 2).unwrap().save_png(&file).unwrap();
    let svg = |href: &str| {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 40 40"><rect width="4" height="4"/><image width="20" height="20" xlink:href="{href}"/></svg>"#
        );
        mermaid::shaped(&svg).unwrap().to_string(&WriteOptions::default())
    };
    let named = svg(&file.to_string_lossy());
    let written = svg(
        "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
    );
    let _ = std::fs::remove_file(file);
    assert!(!named.contains("<image"), "{named}");
    assert!(
        written.contains("<image"),
        "one written in the text is drawn: {written}"
    );
}

/// The text of each paragraph of `body` that has any (`doc::body`).
fn said(body: &str) -> Vec<String> {
    body.split("</w:p>")
        .map(|paragraph| {
            let parts = paragraph.split('<').filter_map(|part| part.split_once('>'));
            parts.map(|(_, text)| text).collect()
        })
        .filter(|text: &String| !text.is_empty())
        .collect()
}

// Condition 2 of 4rtofl/Gasho.GPUI#726: how it is drawn is tried in `tests/file_viewer.rs`.
#[test]
fn the_text_and_the_tables_of_a_doc_are_kept_without_what_word_hides() {
    let document = docboss_doc::read(include_bytes!("../../../tests/fixtures/word/plain.doc")).unwrap();
    let body = super::doc::body(&document, None);
    assert_eq!(
        said(&body),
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
            vec![(false, "残る文字 <&> ABC"), (false, "品目 | 金額")],
            vec![],
            vec![(false, "日")],
            vec![(false, "本")],
        ]
    );
}

/// What a ppt is written of in its stream 「PowerPoint Document」: records, one after another and one in another.
mod written {
    pub fn record(head: u16, kind: u16, payload: &[u8]) -> Vec<u8> {
        let size = payload.len() as u32;
        [
            &head.to_le_bytes()[..],
            &kind.to_le_bytes(),
            &size.to_le_bytes(),
            payload,
        ]
        .concat()
    }

    pub fn container(kind: u16, records: &[Vec<u8>]) -> Vec<u8> {
        record(0xF, kind, &records.concat())
    }

    pub fn atom(kind: u16, its: &[u32]) -> Vec<u8> {
        let words: Vec<u8> = its.iter().flat_map(|word| word.to_le_bytes()).collect();
        record(0, kind, &words)
    }

    /// `text` in a record of `kind`, whose `instance` tells what it is.
    pub fn text(instance: u16, kind: u16, text: &str) -> Vec<u8> {
        let units: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        record(instance << 4, kind, &units)
    }

    pub fn chars(its: &str) -> Vec<u8> {
        text(0, 4000, its)
    }

    /// A slide: `records` of its own, then the text boxes on it.
    pub fn slide(records: &[Vec<u8>], boxes: &[Vec<u8>]) -> Vec<u8> {
        container(1006, &[records.concat(), container(1036, boxes)])
    }

    pub fn text_box(records: &[Vec<u8>]) -> Vec<u8> {
        container(0xF00D, records)
    }
}

/// PowerPoint, unlike the LibreOffice that made the file above, keeps the titles and the bodies apart from their slides,
/// and adds what is changed after what was there.
#[test]
fn a_ppt_as_powerpoint_saves_it_again_is_read_as_it_is_last() {
    use written::{atom, chars, container, record, slide, text_box};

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
    let before = put(slide(&[], &[text_box(&[atom(3999, &[4]), chars("前の版")])]));
    let directory = put(atom(6002, &[1 | (2 << 20), document, before]));
    let first = put(atom(4085, &[256, 0, 0, directory, 1, 3, 0]));
    let after = put(slide(
        &[],
        &[
            text_box(&[atom(3998, &[0])]),
            text_box(&[atom(3998, &[1])]),
            // The number of the slide.
            text_box(&[atom(3999, &[4]), record(0, 4008, b"*"), atom(4056, &[0])]),
        ],
    ));
    let directory = put(atom(6002, &[2 | (1 << 20), after]));
    let last = put(atom(4085, &[256, 0, first, directory, 1, 3, 0]));
    let user = atom(4086, &[20, 0xE391_C05F, last]);

    let deck = super::ppt::deck(&file, &user).unwrap();
    assert_eq!((deck.width, deck.height), (7680, 4320));
    assert_eq!(texts(&deck), [[(true, "Title"), (false, "本文")]]);
}

/// A 「*」 in a text stands for the number of the slide, or for the date. What is at the foot of a slide comes from its
/// master, with a text of the slide's own or that of them all.
#[test]
fn the_number_and_the_foot_of_a_slide_of_a_ppt_are_read_as_they_are_on_it() {
    use written::{atom, chars, container, record, slide, text, text_box};

    // A date (4) that is written out (1), and a footer (32), each where it is on the slide.
    let foot = |instance: u16, flags: u32, date: &str, footer: &str| {
        let its = [atom(4058, &[flags << 16]), text(0, 4026, date), text(2, 4026, footer)];
        record((instance << 4) | 0xF, 4057, &its.concat())
    };
    // What a slide is laid out as, 0 for one of titles, and whether it has what is on its master.
    let laid_out = |layout: u32, of_master: u32| atom(1007, &[layout, 0, 0, 0, 0, of_master]);
    let say = |its: &str| text_box(&[atom(3999, &[4]), chars(its)]);
    let slides = [
        slide(&[laid_out(0, 1)], &[say("表紙")]),
        slide(
            &[laid_out(1, 1)],
            &[text_box(&[
                atom(3999, &[4]),
                chars("ページ * / 作成 *"),
                atom(4056, &[4]),
                atom(4087, &[11, 0]),
            ])],
        ),
        slide(&[laid_out(1, 1), foot(0, 1 | 4 | 32, "2003 年", "この 1 枚")], &[]),
        slide(&[laid_out(1, 1), foot(0, 1 | 2, "2003 年", "出さない")], &[]),
        slide(&[laid_out(1, 0)], &[say("マスターなし")]),
    ];
    let mut file = Vec::new();
    let mut put = |record: Vec<u8>| {
        file.extend_from_slice(&record);
        (file.len() - record.len()) as u32
    };
    // The first is number 3, and those of titles have nothing at their foot.
    let document = put(container(
        1000,
        &[
            atom(1001, &[5760, 4320, 0, 0, 0, 0, 0, 0, 3, 1 << 8]),
            foot(3, 32, "", "社外秘"),
            foot(4, 32, "", "ノートのもの"),
            container(
                4080,
                &[2, 3, 4, 5, 6].map(|slide| atom(1011, &[slide, 0, 0, 256 + slide, 0])),
            ),
        ],
    ));
    let places = slides.map(&mut put);
    let directory = put(atom(6002, &[&[1 | (6 << 20), document][..], &places].concat()));
    let last = put(atom(4085, &[256, 0, 0, directory, 1, 7, 0]));
    let user = atom(4086, &[20, 0xE391_C05F, last]);

    let deck = super::ppt::deck(&file, &user).unwrap();
    assert_eq!(
        texts(&deck),
        [
            vec![(false, "表紙")],
            vec![(false, "ページ 4 / 作成 "), (false, "社外秘")],
            vec![(false, "2003 年"), (false, "この 1 枚")],
            vec![],
            vec![(false, "マスターなし")],
        ]
    );
}

/// What the Viewer tells the number of a slide by is the number of its page.
#[test]
fn a_slide_of_a_ppt_with_much_on_it_is_one_page_with_its_tables_in_rows() {
    use written::{atom, chars, container, record, slide, text_box};

    let say = |its: &str| text_box(&[atom(3999, &[4]), chars(its)]);
    // A table is a group of shapes, the first of which is the group itself, with what tells so among its properties.
    let is_table = [
        &0x0200_u16.to_le_bytes()[..],
        &1_u32.to_le_bytes(),
        &0x039F_u16.to_le_bytes(),
        &1_u32.to_le_bytes(),
    ]
    .concat();
    let mut shapes = vec![container(0xF004, &[record(0x23, 0xF122, &is_table)])];
    // Its cells are in no order.
    shapes.extend((0..50).rev().map(|cell: u32| {
        let (row, column) = (cell / 5, cell % 5);
        let place = atom(0xF00F, &[column * 100, row * 100, column * 100 + 100, row * 100 + 100]);
        let said = match cell {
            7 => say(""),
            // There is none where one above it goes on over two rows.
            10 => Vec::new(),
            _ => say(&format!("{row}\r{column}")),
        };
        container(0xF004, &[place, said])
    }));
    let slides = [
        slide(&[], &[container(0xF003, &shapes)]),
        slide(&[], &[say(&"長い文章。".repeat(1500))]),
        // Of which a line has fewer than its length tells: none of them goes on from one line to the next.
        slide(
            &[],
            &[say(&"https://example.com/documents/2026/report-of-may ".repeat(24))],
        ),
        // Nothing of it can be in a docx.
        slide(&[], &[say("\u{1}")]),
        slide(&[], &[say("最後")]),
    ];
    let mut file = Vec::new();
    let mut put = |record: Vec<u8>| {
        file.extend_from_slice(&record);
        (file.len() - record.len()) as u32
    };
    let listed = [2, 3, 4, 5, 6].map(|slide| atom(1011, &[slide, 0, 0, 256 + slide, 0]));
    let document = put(container(1000, &[atom(1001, &[5760, 4320]), container(4080, &listed)]));
    let places = slides.map(&mut put);
    let directory = put(atom(6002, &[&[1 | (6 << 20), document][..], &places].concat()));
    let last = put(atom(4085, &[256, 0, 0, directory, 1, 7, 0]));
    let user = atom(4086, &[20, 0xE391_C05F, last]);

    let mut deck = super::ppt::deck(&file, &user).unwrap();
    let rows: Vec<&str> = deck.slides[0].iter().flat_map(|text| text.said.split('\r')).collect();
    assert_eq!(rows.len(), 10);
    assert_eq!(
        rows[..3],
        [
            "0 0 | 0 1 | 0 2 | 0 3 | 0 4",
            "1 0 | 1 1 |  | 1 3 | 1 4",
            " | 2 1 | 2 2 | 2 3 | 2 4"
        ]
    );
    let made = |deck: &super::ppt::Deck| super::powerpoint::pdf_of_deck(deck).unwrap();
    let drawn = |pdf: Vec<u8>| {
        let part = super::pages::Part {
            page: 0,
            scale: 1.,
            x: 0,
            y: 0,
            width: 720,
            height: 540,
        };
        super::pdf::Drawing::new(&super::pdf::open(pdf).unwrap()).draw(&part)
    };
    let pdf = made(&deck);
    assert_eq!(super::pdf::sizes(&super::pdf::open(pdf.clone()).unwrap()).len(), 5);
    // What is on the others does not make the text of the first one smaller.
    deck.slides.truncate(1);
    assert!(drawn(pdf) == drawn(made(&deck)));
}

/// As PowerPoint 97 saves one for PowerPoint 95 too: the streams of its own are in a folder in the file.
#[test]
fn a_ppt_saved_for_powerpoint_95_too_is_read() {
    let mut file = include_bytes!("../../../tests/fixtures/slides/plain.ppt").to_vec();
    let expected = super::ppt::read(&file).unwrap();
    // Each stream has 128 bytes, from where the head of the file tells on: what it is at 66, and those beside it, before
    // and after it, and the first in it from 68 on.
    let first = 512 + 512 * u32::from_le_bytes([file[48], file[49], file[50], file[51]]) as usize;
    let mut join = |entry: usize, beside: [i32; 3]| {
        let at = first + 128 * entry + 68;
        file[at..at + 12].copy_from_slice(&beside.map(i32::to_le_bytes).concat());
    };
    // After the root: \u{1}CompObj, \u{1}Ole, Current User, Pictures and PowerPoint Document.
    join(1, [2, -1, -1]);
    join(2, [-1, -1, 5]);
    join(3, [-1, -1, -1]);
    join(5, [3, -1, -1]);
    let folder = first + 128 * 2;
    let name: Vec<u8> = "PP97_DUALSTORAGE\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    file[folder..folder + name.len()].copy_from_slice(&name);
    file[folder + 64] = name.len() as u8;
    file[folder + 66] = 1;
    file[folder + 116..folder + 128].fill(0);

    assert_eq!(texts(&super::ppt::read(&file).unwrap()), texts(&expected));
}

#[test]
fn a_doc_has_its_numbers_its_ruby_its_symbols_and_its_pages_as_word_shows_them() {
    let document = docboss_doc::read(include_bytes!("../../../tests/fixtures/word/japanese.doc")).unwrap();
    let body = super::doc::body(&document, None);
    assert_eq!(
        said(&body),
        [
            "①一つめ",
            "②二つめ",
            "(ア)一つめ",
            "(イ)二つめ",
            "イ.一つめ",
            "ロ.二つめ",
            "第九条一つめ",
            "第十条二つめ",
            "九、一つめ",
            "一〇、二つめ",
            "１．一つめ",
            "２．二つめ",
            // 가 and 나, which the app's font does not have.
            "1.一つめ",
            "2.二つめ",
            "イ-1その下",
            "漢字(かんじ)を読む",
            "済み✓",
            "105H2消した",
            "次のページ",
            "章",
            "次の節",
        ]
    );
    let said = |text: &str| format!("</w:rPr>{}{text}</w:t>", super::doc::TEXT);
    for part in [
        &format!(r#"<w:vertAlign w:val="superscript"/>{}"#, said("5")),
        &format!(r#"<w:vertAlign w:val="subscript"/>{}"#, said("2")),
    ] {
        assert_eq!(body.matches(part).count(), 1, "{part}");
    }
    let struck = body.split("<w:strike/>").nth(1).expect("消した is struck through");
    assert!(struck[..struck.find("</w:r>").unwrap()].ends_with(&said("消した")));
    for page in ["次のページ", "章", "次の節"] {
        let before = &body[..body.find(page).unwrap()];
        let paragraph = &before[before.rfind("<w:p>").unwrap()..];
        assert!(
            paragraph.contains("<w:pageBreakBefore/>"),
            "{page} is at the top of one"
        );
    }
    assert_eq!(body.matches("<w:pageBreakBefore/>").count(), 3);
}

/// What Word writes in a doc and LibreOffice, which wrote those of `tests/fixtures/word`, does not.
mod doc {
    use docboss_model::{
        AbstractNumbering, Block, Break, Document, Drawing, Field, GroupMember, Hyperlink, Inline, Level, Media,
        NumberFormat, NumberingInstance, NumberingRef, Paragraph, Revision, RevisionKind, Run, RunContent,
        RunProperties, Section, SectionBreak, Table, TableCell, TableRow, VerticalAlign, VerticalMerge,
    };

    use super::super::doc::body;
    use super::super::word;
    use super::said;

    fn run(content: RunContent) -> Inline {
        Inline::Run(Run {
            content: vec![content],
            ..Run::default()
        })
    }

    fn text(text: &str) -> Inline {
        run(RunContent::Text(text.into()))
    }

    fn paragraph(inlines: Vec<Inline>) -> Block {
        Block::Paragraph(Paragraph {
            inlines,
            ..Paragraph::default()
        })
    }

    /// The body of a doc of these sections, each on a page of its own.
    fn body_of(sections: Vec<Vec<Block>>) -> String {
        let mut document = Document::default();
        for blocks in sections {
            let mut section = Section::default();
            section.properties.start = SectionBreak::NextPage;
            section.blocks = blocks;
            document.sections.push(section);
        }
        body(&document, None)
    }

    /// The level `level` of a list, with `text` before each of its paragraphs: the number, in the format `format`, where
    /// it has `%1` for the first level.
    fn level(level: u8, format: NumberFormat, text: &str) -> Level {
        Level {
            level,
            format,
            text: text.into(),
            ..Level::default()
        }
    }

    /// The paragraph `said`, at the level `level` of the list as `num_id` has it.
    fn item(num_id: i64, level: u8, said: &str) -> Paragraph {
        let mut item = Paragraph {
            inlines: vec![text(said)],
            ..Paragraph::default()
        };
        item.properties.numbering = Some(NumberingRef { num_id, level });
        item
    }

    /// The list, as the paragraphs refer to it by `num_id`.
    fn instance(num_id: i64) -> NumberingInstance {
        NumberingInstance {
            num_id,
            abstract_id: 7,
            ..NumberingInstance::default()
        }
    }

    /// The body of a doc of `items`, with a list of these levels.
    fn listed(levels: Vec<Level>, instances: Vec<NumberingInstance>, items: Vec<Paragraph>) -> String {
        with_list(levels, instances, items.into_iter().map(Block::Paragraph).collect())
    }

    /// The body of a doc of `blocks`, with a list of these levels.
    fn with_list(levels: Vec<Level>, instances: Vec<NumberingInstance>, blocks: Vec<Block>) -> String {
        let mut document = Document::default();
        document.numbering.abstracts = vec![AbstractNumbering { id: 7, levels }];
        document.numbering.instances = instances;
        document.sections.push(Section {
            blocks,
            ..Section::default()
        });
        body(&document, None)
    }

    /// `said` in a run of these properties.
    fn text_of(properties: RunProperties, said: &str) -> Inline {
        Inline::Run(Run {
            properties,
            content: vec![RunContent::Text(said.into())],
        })
    }

    /// A table of these rows of cells, each as wide as told and with its text, on columns as wide as `grid`.
    fn table(grid: &[i32], rows: &[&[(i32, &str)]]) -> Block {
        let cell = |&(width, said): &(i32, &str)| {
            let mut cell = TableCell::default();
            cell.properties.width = Some(width);
            cell.blocks = vec![paragraph(vec![text(said)])];
            cell
        };
        let row = |cells: &&[(i32, &str)]| TableRow {
            cells: cells.iter().map(cell).collect(),
            ..TableRow::default()
        };
        Block::Table(Table {
            grid: grid.to_vec(),
            rows: rows.iter().map(row).collect(),
            ..Table::default()
        })
    }

    #[test]
    fn the_text_of_the_shapes_in_a_group_is_kept() {
        let shape = |said: &str| Drawing {
            text_box: vec![paragraph(vec![text(said)])],
            ..Drawing::default()
        };
        let group = |drawings: Vec<Drawing>| Drawing {
            members: drawings
                .into_iter()
                .map(|drawing| GroupMember { x: 0, y: 0, drawing })
                .collect(),
            ..Drawing::default()
        };
        let drawn = group(vec![shape("申請"), group(vec![shape("承認")]), shape("発注")]);
        let body = body_of(vec![vec![paragraph(vec![
            text("流れ"),
            run(RunContent::Drawing(drawn.into())),
        ])]]);
        assert_eq!(said(&body), ["流れ", "申請", "承認", "発注"]);
    }

    #[test]
    fn what_a_field_without_a_result_draws_is_kept() {
        for (instruction, drawn) in [
            (
                r#" EQ \* jc2 \* "Font:ＭＳ 明朝" \* hps10 \o\ad(\s\up 9(とう),東)"#,
                "東(とう)",
            ),
            (r"eq \o\ac(○,印)", "印"),
            (r"EQ \f(1,2)", "1/2"),
            (r"EQ \o\ac(□,\f(a\,b,c))", "a,b/c"),
            // Two rows of characters in one line.
            (r"EQ \o(\s\up 8(株式),\s\do 3(会社))", "株式会社"),
            (" MACROBUTTON NoMacro [ここをクリック] ", "[ここをクリック]"),
            ("GOTOBUTTON 図1 図 1 を見る", "図 1 を見る"),
            (r#" SYMBOL 183 \f "Symbol" \s 10 \h "#, "•"),
            (r"SYMBOL 0xFC \f Wingdings", "✓"),
            // None that is drawn.
            (" PAGE ", ""),
            ("EQUAL(1)", ""),
            (" MACROBUTTON NoMacro", ""),
            ("SYMBOL", ""),
            ("", ""),
            // Of a broken file.
            (r"EQ \o\ad(\s\up 9(とう", "とう"),
            (r"EQ \", ""),
        ] {
            let field = Inline::Field(Field {
                instruction: instruction.into(),
                result: Vec::new(),
            });
            let body = body_of(vec![vec![paragraph(vec![field, text("。")])]]);
            assert_eq!(said(&body), [format!("{drawn}。")], "{instruction}");
        }
        let nested = format!("EQ {}", r"\s(".repeat(100_000));
        let field = Inline::Field(Field {
            instruction: nested,
            result: Vec::new(),
        });
        body_of(vec![vec![paragraph(vec![field])]]);
    }

    #[test]
    fn a_list_starts_again_where_the_doc_starts_it() {
        let again = NumberingInstance {
            start_overrides: vec![(0, 1)],
            ..instance(2)
        };
        let mut own = level(0, NumberFormat::Decimal, "(%1)");
        own.start = 5;
        // With a level of its own, the start is in that.
        let changed = NumberingInstance {
            start_overrides: vec![(0, 1)],
            level_overrides: vec![own],
            ..instance(3)
        };
        let body = listed(
            vec![level(0, NumberFormat::Decimal, "%1.")],
            vec![instance(1), again, changed],
            vec![
                item(1, 0, "起票"),
                item(1, 0, "実装"),
                item(2, 0, "確認"),
                item(2, 0, "公開"),
                item(1, 0, "続き"),
                item(3, 0, "付録"),
                item(3, 0, "索引"),
            ],
        );
        assert_eq!(
            said(&body),
            ["1.起票", "2.実装", "1.確認", "2.公開", "3.続き", "(5)付録", "(6)索引"]
        );
    }

    // Word shows the first of the cells alone.
    #[test]
    fn a_number_in_a_cell_joined_to_the_one_over_it_is_not_counted() {
        let row = |merge: Option<VerticalMerge>| {
            let mut cell = TableCell::default();
            cell.properties.vertical_merge = merge;
            cell.blocks = vec![Block::Paragraph(item(1, 0, "。"))];
            TableRow {
                cells: vec![cell],
                ..TableRow::default()
            }
        };
        let (first, under) = (Some(VerticalMerge::Restart), Some(VerticalMerge::Continue));
        let table = Block::Table(Table {
            grid: vec![1000],
            rows: [None, first, under, None].map(row).into(),
            ..Table::default()
        });
        let levels = vec![level(0, NumberFormat::Decimal, "%1")];
        let body = with_list(levels, vec![instance(1)], vec![table]);
        assert_eq!(said(&body), ["1。", "2。", "3。"]);
        assert_eq!(body.matches("<w:vMerge/></w:tcPr><w:p/></w:tc>").count(), 1);
    }

    #[test]
    fn a_number_goes_on_under_the_next_heading_where_the_doc_has_it_go_on() {
        let mut article = level(1, NumberFormat::Decimal, "第%2条");
        article.restart_after = Some(0);
        // Not after an article, but after a chapter.
        let mut note = level(3, NumberFormat::Decimal, "注%4");
        note.restart_after = Some(1);
        let levels = vec![
            level(0, NumberFormat::Decimal, "第%1章"),
            article,
            level(2, NumberFormat::Decimal, "%3"),
            note,
        ];
        let items = [0, 1, 2, 2, 3, 1, 2, 3, 0, 1, 2, 3].map(|level| item(1, level, "。"));
        assert_eq!(
            said(&listed(levels, vec![instance(1)], items.into())),
            [
                "第1章。",
                "第1条。",
                "1。",
                "2。",
                "注1。",
                "第2条。",
                "1。",
                "注2。",
                "第2章。",
                "第3条。",
                "1。",
                "注1。"
            ]
        );
    }

    #[test]
    fn a_number_looks_as_the_text_after_it() {
        let mut small = level(1, NumberFormat::Decimal, "%2)");
        small.run.size = Some(18);
        let items = [0, 1].map(|level| {
            let mut heading = item(1, level, "概要");
            heading.mark.bold = Some(true);
            heading.mark.size = Some(32);
            heading
        });
        let body = listed(
            vec![level(0, NumberFormat::Decimal, "%1."), small],
            vec![instance(1)],
            items.into(),
        );
        for number in [
            r#"<w:rPr><w:b/><w:sz w:val="32"/></w:rPr><w:t xml:space="preserve">1.</w:t>"#,
            r#"<w:rPr><w:b/><w:sz w:val="18"/></w:rPr><w:t xml:space="preserve">1)</w:t>"#,
        ] {
            assert!(body.contains(number), "{number} in {body}");
        }
    }

    // Not every machine has the fonts of symbols.
    #[test]
    fn a_symbol_and_a_bullet_are_characters_that_other_fonts_have() {
        for (font, character, drawn) in [
            ("Wingdings", 0xF0FC, "✓"),
            ("Wingdings", 0xF0E0, "→"),
            ("Wingdings", 0xF083, "③"),
            ("Wingdings", 0xF080, "⓪"),
            ("Wingdings", 0xF078, "☒"),
            ("Wingdings", 0xF0F3, "↔"),
            ("Wingdings 2", 0xF0D1, "✗"),
            ("Symbol", 0xF061, "α"),
            ("Symbol", 0xF0A3, "≤"),
            ("Wingdings 2", 0xF052, "☑"),
            ("Webdings", 0xF061, "✓"),
        ] {
            let symbol = RunContent::Symbol {
                font: Some(font.into()),
                char: character,
            };
            let body = body_of(vec![vec![paragraph(vec![run(symbol)])]]);
            assert_eq!(said(&body), [drawn], "{character:X} of {font}");
        }
        // The upper part of a tall bracket, and a font whose symbols no other has.
        for (font, character) in [("Symbol", "F0E9"), ("Webdings", "F021")] {
            let symbol = RunContent::Symbol {
                font: Some(font.into()),
                char: u32::from_str_radix(character, 16).unwrap(),
            };
            let body = body_of(vec![vec![paragraph(vec![run(symbol)])]]);
            assert!(body.contains(&format!(r#"<w:sym w:font="{font}" w:char="{character}"/>"#)));
        }
        // As docboss-doc tells them: some it has made characters, whatever the font.
        for (font, bullet, drawn) in [
            ("Wingdings", "\u{F06C}", "●"),
            ("Wingdings", "\u{F06E}", "■"),
            ("Wingdings", "\u{F075}", "◆"),
            ("Wingdings", "◦", "□"),
            ("Wingdings", "▪", "□"),
            ("Wingdings", "•", "▪"),
            ("Wingdings", "➢", "➢"),
            ("Wingdings", "✓", "✓"),
            ("Symbol", "•", "•"),
            ("Symbol", "▪", "♦"),
            ("Wingdings 2", "▪", "▣"),
            ("Wingdings 3", "❖", "◁"),
            ("Arial", "▪", "▪"),
            ("Webdings", "\u{F061}", "✓"),
            ("ＭＳ 明朝", "\u{F021}", "•"),
            ("Wingdings", "\u{E021}", "•"),
            ("ＭＳ 明朝", "・", "・"),
            // As Word 95 has them.
            ("Wingdings", "§", "▪"),
            ("Wingdings", "l", "●"),
            ("Symbol", "·", "•"),
            ("ＭＳ 明朝", "§", "§"),
            // Its last two digits are those of ✗ in Wingdings.
            ("Wingdings", "・", "・"),
        ] {
            let mut level = level(0, NumberFormat::Bullet, bullet);
            level.run.fonts.ascii = Some(font.into());
            let body = listed(vec![level], vec![instance(1)], vec![item(1, 0, "")]);
            assert_eq!(said(&body), [drawn], "{bullet:?} of {font}");
        }
        // One that no other font has is that of the font itself, as in a text.
        for (font, bullet, place) in [
            ("Webdings", "\u{F021}", "F021"),
            ("Wingdings", "*", "F02A"),
            ("Webdings", "➢", "F0D8"),
        ] {
            let mut level = level(0, NumberFormat::Bullet, bullet);
            level.run.fonts.ascii = Some(font.into());
            let body = listed(vec![level], vec![instance(1)], vec![item(1, 0, "")]);
            let drawn = format!(r#"<w:sym w:font="{font}" w:char="{place}"/>"#);
            assert!(body.contains(&drawn), "{bullet:?} of {font}: {body}");
        }
        // Before Word 97 they were at the places of letters. Some of those are typed in Japanese, in the font for that.
        for (font, text, drawn) in [
            ("Symbol", "m", "μ"),
            ("Symbol", "a×b\u{A0}c", "α×β\u{A0}χ"),
            ("Symbol", "§¨´¶", "§¨´¶"),
            ("Wingdings", "§¨", "§¨"),
            ("Wingdings", "\u{FC}", "✓"),
            ("ＭＳ 明朝", "m", "m"),
        ] {
            let mut properties = RunProperties::default();
            properties.fonts.ascii = Some(font.into());
            let body = body_of(vec![vec![paragraph(vec![text_of(properties, text)])]]);
            assert_eq!(said(&body), [drawn], "{text} of {font}");
        }
        // Word 95 opens in other languages alone. docboss-doc has read each byte of it as one of a text in its language:
        // FE, which is ☑ in Wingdings, as ş in Turkish.
        for (font, code_page, text, drawn) in [
            ("Symbol", 1252, "3\u{A0}´\u{A0}5", "3\u{A0}×\u{A0}5"),
            ("Symbol", 1251, "ґ", "×"),
            ("Wingdings", 1252, "Ÿ", "•"),
            ("Wingdings", 1251, "€", "⑧"),
            ("Wingdings", 1254, "ş", "☑"),
            ("Wingdings", 1257, "Ų", "➢"),
            // One that the language has none for: which it was is lost.
            ("Wingdings", 1253, "\u{FFFD}", "\u{FFFD}"),
            ("Arial", 1251, "Ÿґ§", "Ÿґ§"),
        ] {
            let mut document = Document::default();
            let mut properties = RunProperties::default();
            properties.fonts.ascii = Some(font.into());
            document.sections.push(Section {
                blocks: vec![paragraph(vec![text_of(properties, text)])],
                ..Section::default()
            });
            assert_eq!(said(&body(&document, Some(code_page))), [drawn], "{text} of {font}");
        }
        // An envelope, which no other font has: Word has it from 97 on where the letter is not.
        for code_page in [Some(1252), None] {
            let mut document = Document::default();
            let mut properties = RunProperties::default();
            properties.fonts.ascii = Some("Wingdings".into());
            document.sections.push(Section {
                blocks: vec![paragraph(vec![text_of(properties, "l* l")])],
                ..Section::default()
            });
            let body = body(&document, code_page);
            assert!(body.contains(r#"<w:sym w:font="Wingdings" w:char="F02A"/>"#), "{body}");
            assert_eq!(said(&body), ["● ●"]);
        }
        // No number, but what is written in its place.
        let body = listed(
            vec![level(0, NumberFormat::None, "注）")],
            vec![instance(1)],
            vec![item(1, 0, "火気厳禁")],
        );
        assert_eq!(said(&body), ["注）火気厳禁"]);
    }

    #[test]
    fn a_word_with_its_ruby_does_not_look_as_a_note_before_it() {
        let note = RunProperties {
            bold: Some(true),
            size: Some(32),
            strike: Some(true),
            vertical_align: Some(VerticalAlign::Superscript),
            ..RunProperties::default()
        };
        let ruby = Inline::Field(Field {
            instruction: r"EQ \o\ad(\s\up 9(とう),東)".into(),
            result: Vec::new(),
        });
        let body = body_of(vec![vec![paragraph(vec![text_of(note, "注1"), ruby])]]);
        assert_eq!(said(&body), ["注1東(とう)"]);
        let word = r#"<w:r><w:rPr><w:b/><w:sz w:val="32"/></w:rPr><w:t xml:space="preserve">東(とう)</w:t></w:r>"#;
        assert!(body.contains(word), "{body}");
    }

    // docboss-doc does not tell of the one it has taken.
    #[test]
    fn the_code_page_of_a_doc_before_word_97_is_the_one_its_text_was_read_in() {
        let every = (1_u16..0x40).map(|language| 0x0400 | language).chain([0x0804]);
        for (language, letters) in every.flat_map(|language| [(language, 100), (language, 0)]) {
            let text: Vec<u8> = match language {
                // Chinese, Japanese and Korean, with another character for the same two bytes in each.
                0x0404 | 0x0804 | 0x0411 | 0x0412 => vec![0xB0, 0xA1],
                _ => [vec![b'a'; letters], (0xC0..=0xFF).collect()].concat(),
            };
            // As Word 2 has it: the version of the format, the language, and where the text starts and ends.
            let mut file = vec![0; 32];
            file[..4].copy_from_slice(b"\xDB\xA5\x2D\0");
            file[6..8].copy_from_slice(&language.to_le_bytes());
            file[24] = 32;
            file[28] = 32 + text.len() as u8;
            file.extend(&text);
            let document = docboss_doc::read(&file).unwrap();
            let (read, _) = docboss_cfb::codepage::decode(word::code_page(language, &document), &text);
            assert_eq!(said(&body(&document, None)), [read], "{language:X}");
        }
    }

    // docboss-doc has each byte of it for a character, whatever the language.
    #[test]
    fn what_is_around_a_number_and_a_bullet_before_word_97_are_in_the_language_of_the_doc() {
        let labelled = |code_page: u32, format: NumberFormat, font: Option<&str>, text: &str| {
            let mut level = level(0, format, text);
            level.run.fonts.ascii = font.map(Into::into);
            let mut document = Document::default();
            document.numbering.abstracts = vec![AbstractNumbering {
                id: 7,
                levels: vec![level],
            }];
            document.numbering.instances = vec![instance(1)];
            document.sections.push(Section {
                blocks: vec![Block::Paragraph(item(1, 0, ""))],
                ..Section::default()
            });
            body(&document, Some(code_page))
        };
        for (code_page, text, drawn) in [
            (1251, "Ãëàâà %1", "Глава 1"),
            (1251, "\u{B9} %1.", "№ 1."),
            (1252, "\u{96} %1", "– 1"),
            // Two bytes for each.
            (932, "\u{91}\u{E6}%1\u{8F}\u{CD}", "第1章"),
        ] {
            let body = labelled(code_page, NumberFormat::Decimal, None, text);
            assert_eq!(said(&body), [drawn]);
        }
        for (code_page, font, bullet, drawn) in [
            (1252, "Arial", "\u{95}", "•"),
            (1252, "Wingdings", "\u{9F}", "•"),
            (1257, "Wingdings", "\u{D8}", "➢"),
            (1251, "Symbol", "\u{B7}", "•"),
            (932, "Wingdings", "\u{A7}", "▪"),
            // As docboss-doc has one that the doc has no character of.
            (1252, "Wingdings", "•", "•"),
            (1252, "Symbol", "•", "•"),
            // Of two bytes, docboss-doc has the first alone.
            (932, "ＭＳ 明朝", "\u{81}", "•"),
        ] {
            let body = labelled(code_page, NumberFormat::Bullet, Some(font), bullet);
            assert_eq!(said(&body), [drawn], "{bullet:?} of {font}");
        }
        // One that no other font has, at the place of a letter that is at another in the languages of the Baltic.
        let body = labelled(1257, NumberFormat::Bullet, Some("Wingdings"), "\u{C6}");
        assert!(body.contains(r#"<w:sym w:font="Wingdings" w:char="F0C6"/>"#), "{body}");
    }

    // Word has the weight and the size of Thai where it has those of what goes from right to left.
    #[test]
    fn a_text_of_thai_is_as_large_as_in_word() {
        let thai = RunProperties {
            complex_script: Some(true),
            bold: Some(true),
            size: Some(24),
            size_complex: Some(32),
            ..RunProperties::default()
        };
        let body = body_of(vec![vec![paragraph(vec![text_of(thai, "ภาษาไทย")])]]);
        let drawn = r#"<w:rPr><w:cs/><w:szCs w:val="32"/></w:rPr><w:t xml:space="preserve">ภาษาไทย</w:t>"#;
        assert!(body.contains(drawn), "{body}");
    }

    #[test]
    fn what_word_draws_nothing_for_is_not_in_the_text_of_a_doc() {
        let hidden = "\u{202A}C:\\報告\u{202C}と葛\u{E0100}城\u{2060}";
        assert_eq!(
            said(&body_of(vec![vec![paragraph(vec![text(hidden)])]])),
            ["C:\\報告と葛城"]
        );
    }

    // docxide-pdf puts the words of a line, and the columns of a table, in the order this tells it.
    #[test]
    fn what_goes_from_right_to_left_is_said_to() {
        // Word has the weight and the size of such a text apart from those of any other.
        let hebrew = RunProperties {
            right_to_left: Some(true),
            bold_complex: Some(true),
            size: Some(20),
            size_complex: Some(28),
            ..RunProperties::default()
        };
        let latin = RunProperties {
            right_to_left: None,
            ..hebrew.clone()
        };
        let mut title = Paragraph {
            inlines: vec![text_of(hebrew, "דוח"), text_of(latin, "Gasho")],
            ..Paragraph::default()
        };
        title.properties.bidi = Some(true);
        let rows: [&[(i32, &str)]; 2] = [&[(1000, "א"), (2000, "ב"), (3000, "ג")], &[(1000, "ד"), (2000, "ה")]];
        let Block::Table(mut table) = table(&[1000, 2000, 3000], &rows) else {
            unreachable!()
        };
        table.properties.bidi_visual = true;
        let body = body_of(vec![vec![Block::Paragraph(title), Block::Table(table)]]);
        for part in [
            "<w:p><w:pPr><w:bidi/></w:pPr>",
            r#"<w:rPr><w:rtl/><w:bCs/><w:szCs w:val="28"/></w:rPr><w:t xml:space="preserve">דוח</w:t>"#,
            r#"<w:rPr><w:sz w:val="20"/></w:rPr><w:t xml:space="preserve">Gasho</w:t>"#,
            "<w:tbl><w:tblPr><w:bidiVisual/>",
        ] {
            assert!(body.contains(part), "{part} in {body}");
        }
        // It turns the cells around alone: how many columns are left of them is told as they are seen.
        let before = body.split(r#"<w:gridBefore w:val=""#).skip(1);
        assert_eq!(before.map(|row| &row[..1]).collect::<Vec<_>>(), ["0", "1"]);
    }

    // As docboss-doc has one of Word 2.
    #[test]
    fn a_tab_within_a_text_is_kept() {
        let body = body_of(vec![vec![paragraph(vec![text("品名\t金額")])]]);
        assert_eq!(said(&body), ["品名\t金額"]);
    }

    #[test]
    fn a_doc_of_pictures_alone_is_said_to_have_no_text() {
        let mut document = Document::default();
        document.sections.push(Section::default());
        assert!(word::body_of(&document, None).is_ok(), "nothing is in it, as in Word");
        document.media.push(Media {
            name: "media/image1.png".into(),
            content_type: "image/png".into(),
            data: Vec::new().into(),
        });
        assert_eq!(word::body_of(&document, None), Err("viewer-word-no-text"));
        document.sections[0].blocks = vec![paragraph(vec![text("図 1")])];
        assert!(word::body_of(&document, None).is_ok());
    }

    #[test]
    fn a_row_that_starts_more_to_the_right_is_under_its_own_columns() {
        let body = body_of(vec![vec![table(
            &[1000, 2000, 1500],
            &[
                &[(1000, "品目"), (2000, "金額"), (1500, "備考")],
                &[(2000, "合計"), (1500, "税込")],
                &[(1000, "以上")],
            ],
        )]]);
        let before: Vec<&str> = body
            .split(r#"<w:gridBefore w:val=""#)
            .skip(1)
            .map(|row| &row[..1])
            .collect();
        assert_eq!(before, ["0", "1", "0"]);
        assert!(body.contains(r#"<w:tcW w:w="2000" w:type="dxa"/><w:gridSpan w:val="1"/></w:tcPr>"#));
        let sum = &body[..body.find("合計").unwrap()];
        let wide = sum.rfind("<w:tcW").unwrap();
        assert!(sum[wide..].starts_with(r#"<w:tcW w:w="2000""#), "{}", &sum[wide..]);
    }

    #[test]
    fn a_paragraph_that_was_deleted_or_is_hidden_has_no_line_left() {
        let deleted = Inline::Revision(Revision {
            kind: RevisionKind::Deletion,
            author: None,
            date: None,
            inlines: vec![text("消した")],
        });
        let hidden = RunProperties {
            vanish: Some(true),
            ..RunProperties::default()
        };
        let hidden = Block::Paragraph(Paragraph {
            inlines: vec![Inline::Run(Run {
                properties: hidden.clone(),
                content: vec![RunContent::Text("隠した".into())],
            })],
            mark: hidden,
            ..Paragraph::default()
        });
        let body = body_of(vec![vec![
            paragraph(vec![text("前")]),
            paragraph(vec![deleted.clone()]),
            hidden.clone(),
            paragraph(Vec::new()),
            paragraph(vec![deleted.clone(), text("後")]),
        ]]);
        assert_eq!(body.matches("<w:p>").count(), 3, "with the empty one: {body}");
        assert_eq!(said(&body), ["前", "後"]);
        // As a line of a table of contents that was made again.
        let link = Inline::Hyperlink(Hyperlink {
            inlines: vec![deleted.clone()],
            ..Hyperlink::default()
        });
        let page = Inline::Field(Field {
            instruction: "PAGEREF _Toc1".into(),
            result: vec![deleted.clone()],
        });
        let mut line = item(1, 0, "");
        line.inlines = vec![link, page];
        let levels = vec![level(0, NumberFormat::Decimal, "%1.")];
        let body = listed(levels, vec![instance(1)], vec![line, item(1, 0, "残した")]);
        assert_eq!(said(&body), ["1.残した"]);
        assert_eq!(body.matches("<w:p>").count(), 1, "{body}");
        // A cell has one paragraph at least.
        let mut only = table(&[1000], &[&[(1000, "")]]);
        if let Block::Table(table) = &mut only {
            table.rows[0].cells[0].blocks = vec![hidden];
        }
        assert!(body_of(vec![vec![only]]).contains("</w:tcPr><w:p/></w:tc>"));
    }

    #[test]
    fn a_page_of_a_doc_ends_where_it_does_in_word() {
        let page = || run(RunContent::Break(Break::Page));
        let line = || run(RunContent::Break(Break::Line));
        let body = body_of(vec![
            vec![paragraph(vec![text("表紙"), line(), page(), text("目次")])],
            vec![table(&[1000], &[&[(1000, "表")]]), paragraph(vec![text("本文")])],
        ]);
        assert_eq!(body.matches(r#"<w:br w:type="page"/>"#).count(), 1);
        assert_eq!(body.matches("<w:br/>").count(), 1);
        assert!(body.contains("<w:p><w:pPr><w:pageBreakBefore/></w:pPr></w:p><w:tbl>"));
        assert_eq!(
            body.matches("<w:pageBreakBefore/>").count(),
            1,
            "本文 is under the table"
        );
        // docxide-pdf ends no page within a cell, and would have the two on one line.
        let mut only = table(&[1000], &[&[(1000, "")]]);
        if let Block::Table(table) = &mut only {
            table.rows[0].cells[0].blocks = vec![paragraph(vec![text("前"), page(), text("後")])];
        }
        let body = body_of(vec![vec![only, paragraph(vec![text("表紙"), page()])]]);
        let (cell, after) = body.split_once("</w:tbl>").unwrap();
        assert!(
            cell.contains("<w:br/>") && !cell.contains(r#"<w:br w:type="page"/>"#),
            "{cell}"
        );
        assert!(after.contains(r#"<w:br w:type="page"/>"#), "{after}");
    }
}

fn family_of(font: &[u8]) -> String {
    let face = ttf_parser::Face::parse(font, 0).unwrap();
    let mut names = face.names().into_iter();
    let family = names.find(|name| name.name_id == ttf_parser::name_id::FAMILY);
    family.unwrap().to_string().unwrap()
}

// The machine's own fonts of those names have characters the app's has not, as ☑: docxide-pdf takes the app's before
// them.
#[test]
fn the_app_s_font_takes_only_the_names_that_no_font_of_the_machine_has() {
    let folder = std::env::temp_dir().join(format!("gasho-last-resort-{}", std::process::id()));
    let within = folder.join("truetype");
    std::fs::create_dir_all(&within).unwrap();
    let folders = [folder.join("none"), folder.clone()];
    let families = |embedded: &[String]| -> Vec<String> {
        let fonts = super::office::last_resort(&folders, embedded);
        fonts.iter().map(|font| family_of(font)).collect()
    };
    let all = [
        // Regular and bold.
        "Arial Unicode MS",
        "Arial Unicode MS",
        // For ☐, ➢ and the like.
        "Noto Sans Symbols 2",
        "Symbol",
        "Wingdings",
        "Wingdings 2",
        "Wingdings 3",
        "Webdings",
    ];
    assert_eq!(families(&[]), all);
    let without = |taken: &[&str]| -> Vec<&str> { all.into_iter().filter(|family| !taken.contains(family)).collect() };
    for (file, taken) in [
        ("Arial Unicode.ttf", &["Arial Unicode MS"][..]),
        ("ARIALUNI.TTF", &["Arial Unicode MS"]),
        ("Symbol.ttf", &["Symbol"]),
        ("Wingdings.ttf", &["Wingdings"]),
        ("wingding.ttf", &["Wingdings"]),
        ("Wingdings 2.ttf", &["Wingdings 2"]),
        ("WINGDNG2.TTF", &["Wingdings 2"]),
        ("WINGDNG3.TTF", &["Wingdings 3"]),
        ("webdings.ttf", &["Webdings"]),
    ] {
        for folder in [&folder, &within] {
            std::fs::write(folder.join(file), "").unwrap();
            assert_eq!(families(&[]), without(taken), "{file}");
            std::fs::remove_file(folder.join(file)).unwrap();
        }
    }
    // Its symbols go under the name of one that the machine has not. Those that look as ones it has not itself are for a
    // machine without the two fonts that have them all.
    for (file, family, stands_in) in [
        ("Liberation.ttf", "Noto Sans Symbols 2", true),
        ("Arial Unicode.ttf", "Noto Sans Symbols 2", false),
        ("DejaVuSans.ttf", "Noto Sans Symbols 2", false),
        ("NotoSansSymbols2-Regular.ttf", "Segoe UI Emoji", true),
    ] {
        std::fs::write(within.join(file), "").unwrap();
        let fonts = super::office::last_resort(&folders, &[]);
        let font = fonts.iter().find(|font| family_of(font) == family).unwrap();
        let font = ttf_parser::Face::parse(font, 0).unwrap();
        for symbol in "ℑ℘ℜ⇑⇓∗∼≒⋅☐☑☒☹☺➢".chars() {
            assert_eq!(font.glyph_index(symbol).is_some(), stands_in, "{symbol} beside {file}");
        }
        // Few fonts of the machine have these.
        for symbol in "⚠⬆₿⓫".chars() {
            assert!(font.glyph_index(symbol).is_some(), "{symbol} beside {file}");
        }
        // Japanese is for the fonts of it.
        assert_eq!(font.glyph_index('葛'), None);
        std::fs::remove_file(within.join(file)).unwrap();
    }
    // Those that the file has in it, which docxide-pdf takes after them, and for a bold symbol only if it is bold: one of
    // the app's that is, it takes for no other.
    let bold = |embedded: &[String]| -> Vec<String> {
        let fonts = super::office::last_resort(&folders, embedded);
        let bold = fonts
            .iter()
            .filter(|font| ttf_parser::Face::parse(font, 0).unwrap().is_bold());
        bold.map(|font| family_of(font)).collect()
    };
    let noto = families(&["Noto Sans Symbols 2".to_owned()]);
    assert!(noto.iter().all(|family| family != "Noto Sans Symbols 2"), "{noto:?}");
    let embedded = ["Wingdings".to_owned(), "webdings".to_owned()];
    assert_eq!(families(&embedded), all);
    assert_eq!(bold(&embedded), ["Arial Unicode MS", "Wingdings", "Webdings"]);
    assert_eq!(bold(&[]), ["Arial Unicode MS"]);
    std::fs::remove_dir_all(&folder).unwrap();
    // Apple's own Symbol has none where Word looks for them, and docxide-pdf takes it before the one in the file.
    let fonts = super::office::last_resort(&["/System/Library/Fonts".into()], &["Symbol".to_owned()]);
    let symbol = fonts.iter().find(|font| family_of(font) == "Symbol").unwrap();
    assert!(!ttf_parser::Face::parse(symbol, 0).unwrap().is_bold());
}

#[test]
fn the_fonts_in_a_docx_are_told_by_their_names() {
    use std::io::{Cursor, Write as _};

    let docx = |fonts: &str| {
        let mut file = zip::ZipWriter::new(Cursor::new(Vec::new()));
        file.start_file("word/fontTable.xml", zip::write::SimpleFileOptions::default())
            .unwrap();
        write!(
            file,
            r#"<?xml version="1.0"?><w:fonts xmlns:w="a" xmlns:r="b">{fonts}</w:fonts>"#
        )
        .unwrap();
        file.finish().unwrap().into_inner()
    };
    let fonts = docx(
        r#"<w:font w:name="Arial"><w:family w:val="swiss"/></w:font><w:font w:name="Wingdings"><w:charset w:val="02"/>
        <w:embedRegular r:id="rId1" w:fontKey="{0}"/></w:font><w:font w:name="Symbol"/>"#,
    );
    assert_eq!(super::word::embedded(&fonts), ["Wingdings"]);
    assert!(super::word::embedded(&docx("")).is_empty());
    assert!(super::word::embedded(b"no zip").is_empty());
}

// Arial draws a line for some, as for the one before a path that Windows has copied, and few fonts have the others.
#[test]
fn what_word_draws_nothing_for_is_taken_out_of_a_docx() {
    use std::io::{Cursor, Read as _, Write as _};

    let docx = |parts: &[(&str, &str)]| {
        let mut file = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, part) in parts {
            file.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            file.write_all(part.as_bytes()).unwrap();
        }
        file.finish().unwrap().into_inner()
    };
    let text = "<w:t>\u{202A}C:\\報告\u{202C}と葛\u{E0100}城\u{2060}、⚠\u{FE0F}\u{2066}注意\u{2069}</w:t>";
    let image = "\u{202A}\u{FE0F}";
    let of_word_on_the_web = docx(&[("word/document2.xml", text), ("word/media/image1.png", image)]);
    let readied = super::word::readied(&of_word_on_the_web).unwrap().unwrap();
    let mut readied = zip::ZipArchive::new(Cursor::new(readied)).unwrap();
    for (name, holds) in [
        ("word/document.xml", "<w:t>C:\\報告と葛城、⚠注意</w:t>"),
        ("word/media/image1.png", image),
    ] {
        let mut part = String::new();
        readied.by_name(name).unwrap().read_to_string(&mut part).unwrap();
        assert_eq!(part, holds, "{name}");
    }
    // Most have none: they are read as they are.
    let plain = docx(&[
        ("word/document.xml", "<w:t>葛城</w:t>"),
        ("word/media/image1.png", image),
    ]);
    assert!(super::word::readied(&plain).unwrap().is_none());
}

// docxide-pdf would take the letter at the same place of another font.
#[test]
fn the_app_s_font_has_its_symbols_where_a_font_of_symbols_has_them() {
    let own = ttf_parser::Face::parse(GEN_INTERFACE_JP_FILES[0], 0).unwrap();
    let fonts = super::office::last_resort(&[], &[]);
    for (family, place, drawn) in [
        ("Symbol", '\u{F061}', 'α'),
        ("Symbol", 'a', 'α'),
        ("Symbol", '\u{F0B7}', '•'),
        ("Wingdings", '\u{F06C}', '●'),
        ("Wingdings", '§', '▪'),
        ("Wingdings", '\u{F0D8}', '►'),
        // The app's font has no ☑, and □ would be one that is not checked.
        ("Wingdings", '\u{F0FE}', '✓'),
        ("Wingdings 2", '\u{F052}', '✓'),
        // The boxes that go with an empty one, F06F and F0A3.
        ("Wingdings", '\u{F078}', '✗'),
        ("Wingdings 2", '\u{F0A8}', '▣'),
        ("Wingdings 2", '\u{F0A3}', '□'),
        // As they are typed, for a machine that has no font with them.
        ("Noto Sans Symbols 2", '☐', '□'),
        ("Noto Sans Symbols 2", '☑', '✓'),
        ("Noto Sans Symbols 2", '☒', '✗'),
        ("Noto Sans Symbols 2", '➢', '►'),
        ("Noto Sans Symbols 2", '⋅', '·'),
        ("Noto Sans Symbols 2", '≒', '≈'),
        ("Noto Sans Symbols 2", '⇑', '□'),
        ("Wingdings 3", '\u{F07D}', '▶'),
        ("Webdings", '\u{F061}', '✓'),
        // What Word writes for `:)`.
        ("Wingdings", '\u{F04A}', '㋡'),
        // A bell, a spider and ⇑, which it has not. What it draws of itself for one is as ☒.
        ("Wingdings", '\u{F025}', '□'),
        ("Wingdings", '%', '□'),
        ("Webdings", '\u{F021}', '□'),
        ("Symbol", '\u{F0DD}', '□'),
    ] {
        let font = fonts.iter().find(|font| family_of(font) == family).unwrap();
        let glyph = ttf_parser::Face::parse(font, 0).unwrap().glyph_index(place);
        assert!(glyph.is_some());
        assert_eq!(glyph, own.glyph_index(drawn), "{place:?} of {family}");
    }
    // Each that a doc has written in place of one of its own is drawn, whatever fonts the machine has.
    let others = fonts
        .iter()
        .find(|font| family_of(font) == "Noto Sans Symbols 2")
        .unwrap();
    let others = ttf_parser::Face::parse(others, 0).unwrap();
    for family in ["Symbol", "Wingdings", "Wingdings 2", "Wingdings 3", "Webdings"] {
        for known in (0xF020..=0xF0FF).filter_map(|place| super::office::in_unicode(family, place)) {
            let glyph = own.glyph_index(known).or_else(|| others.glyph_index(known));
            assert!(glyph.is_some(), "{known} of {family}");
        }
    }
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
    pub(super) fn sh(script: &str) -> Command {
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
        assert_eq!(
            Failure::TimedOut.said(),
            "ファイルを開けませんでした。30 秒たっても中身を読み終わらないので、止めました。"
        );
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

    // It ends as the app closes the file or is gone (`tests/file_viewer.rs`), however long that is open.
    #[test]
    fn a_process_that_draws_pages_or_reads_a_video_does_not_end_by_itself() {
        let ends = |id: &str| ends_within(&Format::by_id(id).unwrap().reads);
        assert_eq!(ends("pdf"), None);
        assert_eq!(ends("video"), None);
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

/// What takes a file out of the one that holds it, apart from the app: conditions 4 to 7 of #727.
#[cfg(unix)]
mod taking {
    use std::io::Read;
    use std::process::ChildStdout;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, mpsc};
    use std::time::{Duration, Instant};

    use gasho_gpui::i18n;

    use super::super::TOO_LARGE;
    use super::super::formats::Format;
    use super::super::inner::InnerFile;
    use super::super::reader::{Failure, READER, Untaken, WITHIN, drain_timeout, take_command, take_with_grace};
    use super::reading::sh;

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

    // What the process is told, in the order it reads it (`run_if_asked`), which no test above it goes by.
    #[test]
    fn the_app_asks_itself_for_a_file_held_by_another() {
        let command = take_command(inner().format, 3, Duration::from_secs(600));
        let told: Vec<_> = command.get_args().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(told, ["--take-file", "archive", "1073741824", "3", "600"]);
    }

    // Conditions 4 and 7 of #727: why a file is not taken out of the one that holds it.
    #[test]
    fn a_file_held_by_another_is_what_the_process_gives_or_why_it_does_not() {
        assert_eq!(opened("cat; printf ' and more'"), Ok(b"PK and more".to_vec()));
        assert_eq!(
            opened("printf half; printf viewer-archive-password >&2; exit 4"),
            Err("パスワードが付いているので、開けません。".into())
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
        assert_eq!(opened("exec cat /dev/zero"), Err(i18n::text(TOO_LARGE).into()));
        assert!(started.elapsed() < WITHIN, "it was not read to its end");
    }

    // On a slow disk of the network, a small file is still being written when the process that gave it is long gone.
    #[test]
    fn what_is_slow_to_be_kept_is_waited_for_once_the_process_has_ended() {
        let now = Instant::now();
        let grace = Duration::from_secs(5);
        assert_eq!(
            drain_timeout(now + Duration::from_secs(20), now, grace),
            Duration::from_secs(20)
        );
        assert_eq!(drain_timeout(now + Duration::from_secs(1), now, grace), grace);
        assert_eq!(drain_timeout(now, now + Duration::from_secs(1), grace), grace);

        // Past `grace` once the process exits, still waited for up to `within` (`deadline - now`).
        let kept_by_within = take_with_grace(
            sh("printf hello"),
            Arc::new(Vec::new()),
            move |mut file: ChildStdout| {
                std::thread::sleep(Duration::from_millis(120));
                let mut text = String::new();
                file.read_to_string(&mut text)
                    .map(|_| text)
                    .map_err(|error| error.to_string())
            },
            Duration::from_secs(2),
            Duration::from_millis(40),
            &AtomicBool::new(false),
        );
        assert_eq!(kept_by_within, Ok("hello".to_owned()));

        // Past `within` once the process exits, still waited for up to `grace`.
        let kept_by_grace = take_with_grace(
            sh("printf hello"),
            Arc::new(Vec::new()),
            move |mut file: ChildStdout| {
                std::thread::sleep(Duration::from_millis(600));
                let mut text = String::new();
                file.read_to_string(&mut text)
                    .map(|_| text)
                    .map_err(|error| error.to_string())
            },
            Duration::from_millis(450),
            Duration::from_millis(1200),
            &AtomicBool::new(false),
        );
        assert_eq!(kept_by_grace, Ok("hello".to_owned()));

        // Past both `within` and `grace`, it gives up rather than waiting forever.
        let (block_tx, block_rx) = mpsc::channel::<()>();
        let timed_out = take_with_grace(
            sh("printf hello"),
            Arc::new(Vec::new()),
            move |mut file: ChildStdout| {
                let _ = block_rx.recv();
                let mut text = String::new();
                file.read_to_string(&mut text)
                    .map(|_| text)
                    .map_err(|error| error.to_string())
            },
            Duration::from_millis(500),
            Duration::from_millis(100),
            &AtomicBool::new(false),
        );
        drop(block_tx);
        assert_eq!(timed_out, Err(Untaken::Failed(Failure::Crashed)));
    }

    // Condition 6 of #727: the name in the archive has no part in where the file goes. One over 50 MB is saved too.
    #[test]
    fn a_file_held_by_another_is_saved_whole_where_it_is_told_or_not_at_all() {
        let folder = std::env::temp_dir().join(format!("gasho-gpui-inner-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let there = || std::fs::read_dir(&folder).unwrap().count();
        let to = folder.join("a.bin");

        READER.set(Some(|| {
            sh("printf half; printf viewer-archive-broken-file >&2; exit 4")
        }));
        let refused = inner().saving()(&to).map_err(|error| error.to_string());
        assert_eq!(
            refused,
            Err("圧縮ファイルから取り出せませんでした。壊れている可能性があります。".into())
        );
        assert_eq!(there(), 0, "nothing is left of it");

        // It is told which file, to take it out, and that it has 10 minutes to.
        READER.set(Some(|| {
            sh(r#"[ "$0 $1 $2" = "7 take 600" ] && head -c 60000000 /dev/zero"#)
        }));
        assert_eq!(inner().saving()(&to).ok(), Some(60_000_000));
        assert_eq!(std::fs::metadata(&to).unwrap().len(), 60_000_000);
        assert_eq!(there(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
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

    // Making a PDF of a file again can take longer than a page gone past is waited for.
    #[test]
    fn a_process_started_after_the_first_is_given_what_that_made_of_the_file() {
        // Given anything but `made`, it answers that, and crashes at the second page.
        let script = r#"read -r size
            [ "$(head -c "$size")" = made ] && as=Ok || as=Made
            opened='{"'$as'":[{"width":1,"height":1}]}'
            printf '%s\n%s' ${#opened} "$opened"
            [ $as = Made ] && printf '4\nmade'
            while read -r page rest; do
                [ $as = Made ] && [ "$page" = 1 ] && kill -SEGV $$
                printf '4\nabcd'
            done"#;
        let command = move || {
            let mut command = Command::new("sh");
            command.args(["-c", script]);
            command
        };
        let (mut pages, sizes) = open(command, b"docx".to_vec(), WITHIN, Arc::default()).unwrap();
        assert_eq!(sizes.len(), 1);
        for page in [0, 1, 0] {
            assert_eq!(draw(&mut pages, page, WITHIN, false), Ok(b"abcd".to_vec()));
        }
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
pub(in crate::ui) mod window {
    use std::any::Any;
    use std::cell::{Cell, RefCell};
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::PathBuf;
    use std::process::Command;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use gasho_gpui::attachment::base64_encode;
    use gasho_gpui::i18n;
    use gasho_gpui::state::{MachineInfo, TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{
        Bounds, ClipboardItem, Entity, EntityInputHandler as _, ExternalPaths, FileDropEvent, Focusable, KeyDownEvent,
        KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PinchEvent, Pixels, PlatformInput,
        Point, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, TestDispatcher, TouchPhase, VisualTestContext,
        point, px, size,
    };
    use resvg::tiny_skia::Pixmap;
    use serde_json::json;

    use super::super::super::detail::layer_tests::Written;
    use super::super::super::files_panel::Shown;
    use super::super::super::focus_ring::{self, focus_visible};
    use super::super::super::media_tests::freed_since;
    use super::super::super::parts::{painted_boxes, run_until, window_for_test};
    use super::super::super::scrollbar::thumbs_on;
    use super::super::super::sound_output::tests::{Device, play_on};
    use super::super::super::sound_output::{DEVICE, Shared, Unplayed, lock};
    use super::super::super::tab_stops::session_tests::{
        self, at, press_and_let_go, round_from_the_box, session, tab, tab_to, tab_until,
    };
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::{bmp, hub_event, root_for_test};
    use super::super::super::theme::{self, builtin::BuiltinTheme};
    use super::super::super::tooltip;
    use super::super::super::window_controls;
    use super::super::super::{CLONE_QUERY, INPUT, PALETTE, Popover, Root, Screen, SidePanel};
    use super::super::book::MADE;
    use super::super::font::{self, Segment};
    use super::super::font_pane::{Ink, PAINTED};
    use super::super::formats::{Contents, Format, Reads};
    use super::super::model::draw::View;
    use super::super::model::read_obj;
    use super::super::model::tests::glb_sheets;
    use super::super::model_pane::ModelPane;
    use super::super::playback::Playback;
    use super::super::reader::READER;
    use super::super::sound::TICK;
    use super::super::{
        FileViewer, MAX_BYTES, PanelFileAt, Stage, TextPane, csv, epub, field, json, mermaid, notebook, text_focused,
    };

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
        hub_that_takes(Duration::ZERO, files)
    }

    /// [`hub`], each of whose answers comes well after the window has nothing left to do: what is read of the window
    /// before the answer came is seen to be.
    fn slow_hub(files: &'static [(&'static str, &'static str)]) -> Server {
        hub_that_takes(Duration::from_millis(100), files)
    }

    fn hub_that_takes(time: Duration, files: &'static [(&'static str, &'static str)]) -> Server {
        Server::start(move |request| {
            std::thread::sleep(time);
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

    pub(in crate::ui::file_viewer) fn no_text() -> Command {
        sh(r#"cat > /dev/null; printf '"unknown"'"#)
    }

    /// The working server of the session s1 in /repo.
    fn machine(connected: bool) -> MachineInfo {
        machine_with(connected, "idle")
    }

    /// The same, the session being `status`.
    fn machine_with(connected: bool, status: &str) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": connected,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": status}]
        }))
        .expect("a machine")
    }

    /// A window on the session s1 in /repo, through `hub`, whose files are read by `reader`.
    pub(in crate::ui::file_viewer) fn window<'a>(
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
            root.connection.move_for_test(url);
            live.machines.list = vec![machine(true)].into();
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        (root, cx)
    }

    pub(in crate::ui::file_viewer) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            draw_as_it_is(root, cx);
            hub_answered(root, cx);
        }
    }

    /// [`session_tests::settle`], with what gasho-hub is asked for answered: it answers on a thread of its own, which the
    /// window settling does not wait for.
    fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        session_tests::settle(root, cx);
        while root.read_with(cx, |root, _| asks_hub(root)) {
            hub_answered(root, cx);
            session_tests::settle(root, cx);
        }
    }

    /// [`redraw`], whatever gasho-hub is yet to answer.
    fn draw_as_it_is(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    pub(in crate::ui) fn hub_answered(root: &Entity<Root>, cx: &mut VisualTestContext) {
        run_until(cx, |cx| !root.read_with(cx, |root, _| asks_hub(root)));
    }

    /// The file being saved is told to go to `to`, and is there or is said not to be.
    fn save_to(root: &Entity<Root>, cx: &mut VisualTestContext, to: PathBuf) {
        cx.simulate_new_path_selection(move |_| Some(to));
        run_until(cx, |cx| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().saving_file.is_none())
        });
        redraw(root, cx);
    }

    /// Whether gasho-hub is yet to answer, on a thread of its own, what a file is asked of it for.
    fn asks_hub(root: &Root) -> bool {
        let Some(viewing) = root.detail_ref().map(|detail| &detail.file_viewing) else {
            return false;
        };
        let of_viewer = |viewer: &FileViewer| viewer.opening || matches!(viewer.stage, Stage::Reading);
        viewing.open.iter().chain(&viewing.under).any(of_viewer)
            || viewing.covers.is_reading()
            || (viewing.panel.as_ref()).is_some_and(|panel| matches!(panel.at, PanelFileAt::Checking { .. }))
    }

    pub(in crate::ui) fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    pub(in crate::ui::file_viewer) fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        redraw(root, cx);
    }

    const OPENED: &str = "別のアプリに渡しました。開かないときは、保存したファイルを直接開いてください: ";

    /// Where the Viewer says `said` of what was pressed under its file.
    fn outcome(said: String) -> &'static str {
        format!("file-viewer-outcome {said}").leak()
    }

    /// The conversation has `entry` alone.
    pub(in crate::ui::file_viewer) fn said(root: &Entity<Root>, cx: &mut VisualTestContext, entry: TranscriptEntry) {
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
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
                cards: Vec::new(),
            }]
            .into(),
            ..TranscriptEntry::default()
        };
        said(root, cx, entry);
    }

    /// Claude sends the file at `path`.
    pub(in crate::ui::file_viewer) fn sent(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": [{"path": path, "kind": "file"}]}}
        ]});
        said(root, cx, serde_json::from_value(entry).expect("an entry"));
    }

    /// The file at `path` is opened from its folder in the file panel, and gasho-daemon answers that it is no text.
    fn pressed_in_panel(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
        asked_in_panel(root, cx, path);
        redraw(root, cx);
    }

    /// As [`pressed_in_panel`], up to what gasho-hub is yet to tell of it.
    fn asked_in_panel(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
        let file = json!({"path": path, "size": 4, "mtime": 1, "binary": true, "writable": true});
        root.update(cx, |root, cx| {
            root.open_file(path.into(), cx);
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
    }

    /// The `click_count`th click at `position`, of those one after another there.
    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, position: Point<Pixels>, click_count: usize) {
        press_at(cx, position, click_count);
        redraw(root, cx);
    }

    fn press_at(cx: &mut VisualTestContext, position: Point<Pixels>, click_count: usize) {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count,
        });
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
                Stage::Mail(pane) => take(pane.text().expect("the mail has a text")),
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

    pub(in crate::ui::file_viewer) fn close(root: &Entity<Root>, cx: &mut VisualTestContext) {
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
        assert!(drawn(cx, outcome(format!("{OPENED}{}", file.display()))));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());

        // 「保存」 asks where to.
        assert!(!cx.did_prompt_for_new_path());
        click(&root, cx, "file-viewer-save");
        assert!(cx.did_prompt_for_new_path());
    }

    // 4rtofl/Gasho.Epic#1859: a gasho-hub that stands still holds none of the threads the app does all else on, neither as
    // it is asked how large a file is, nor as the file is read or saved.
    #[test]
    fn a_file_that_waits_for_gasho_hub_does_not_hold_the_app_s_executor() {
        let (let_go, go) = std::sync::mpsc::channel::<()>();
        let hub = Server::start(move |_| {
            // At most: an executor that is held is seen, and the test ends.
            go.recv_timeout(Duration::from_secs(3)).ok();
            reply(200, "PK")
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let answered = |cx: &mut VisualTestContext, requests: usize| {
            cx.run_until_parked();
            assert!(root.read_with(cx, |root, _| asks_hub(root)), "still asked");
            (0..requests).for_each(|_| let_go.send(()).unwrap());
            redraw(&root, cx);
        };
        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), None, cx);
        });
        answered(cx, 2);
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        root.update(cx, |root, cx| root.open_viewed_file_elsewhere(cx));
        answered(cx, 1);
        let file = cx.opened_path().expect("the OS is asked to open it");
        assert_eq!(std::fs::read(&file).unwrap(), b"PK");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    // The conversation says what came of either, and the Viewer what came of its own file.
    #[test]
    fn what_came_of_another_file_is_not_said_under_the_one_open() {
        let hub = slow_hub(&[("a.zip", "PK"), ("b.zip", "PK")]);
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
        let opened = outcome(format!("{OPENED}{}", file.display()));
        assert!(drawn(cx, opened));
        let folder = file.parent().unwrap();
        let saved = folder.join("saved.zip");
        save_to(&root, cx, saved.clone());
        let said = format!("保存しました: {}", saved.display());
        let notice = root.read_with(cx, |root, _| root.detail_ref().unwrap().notice.clone());
        assert_eq!(notice.as_deref(), Some(said.as_str()));
        let _ = std::fs::remove_dir_all(folder);
        assert!(drawn(cx, "file-viewer"));
        assert!(!drawn(cx, outcome(said)));
        assert!(drawn(cx, opened), "what came of its own stays");
        close(&root, cx);

        // Opened by another app only once the next file is in the Viewer.
        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(2), cx);
            root.open_viewed_file_elsewhere(cx);
            root.open_file_viewer("/repo/b.zip".into(), "b.zip".into(), Some(2), cx);
        });
        // The Viewer of a.zip, which `redraw` would wait for, is gone.
        run_until(cx, |cx| {
            cx.opened_path()
                .is_some_and(|file| file.file_name().unwrap() == "a.zip")
        });
        redraw(&root, cx);
        let file = cx.opened_path().expect("the OS is asked to open it");
        assert_eq!(file.file_name().unwrap(), "a.zip");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
        assert!(drawn(cx, "file-viewer"));
        assert!(!drawn(cx, outcome(format!("{OPENED}{}", file.display()))));
    }

    // One hid the other, and what the conversation says of anything else took their place.
    #[test]
    fn what_came_of_saving_a_file_and_of_opening_it_elsewhere_are_both_said_under_it() {
        let hub = slow_hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-save");
        let nowhere = std::env::temp_dir().join(format!("gasho-gpui-nowhere-{}", std::process::id()));
        save_to(&root, cx, nowhere.join("a.zip"));
        let error = root.read_with(cx, |root, _| root.detail_ref().unwrap().error.clone());
        let failed = outcome(error.expect("there is no such folder").to_string());
        assert!(drawn(cx, failed), "{failed}");
        click(&root, cx, "file-viewer-open-elsewhere");
        let file = cx.opened_path().expect("the OS is asked to open it");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
        let opened = outcome(format!("{OPENED}{}", file.display()));
        assert!(drawn(cx, failed) && drawn(cx, opened));

        root.update(cx, |root, cx| {
            let detail = root.detail_mut().unwrap();
            detail.notice = None;
            detail.error = Some("止められませんでした。".into());
            cx.notify();
        });
        redraw(&root, cx);
        assert!(drawn(cx, failed) && drawn(cx, opened));
        assert!(!drawn(cx, "file-viewer-outcome 止められませんでした。"));

        // Pressed again, it is of the last time.
        click(&root, cx, "file-viewer-save");
        assert!(!drawn(cx, failed) && drawn(cx, opened));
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
            root.connection.move_for_test(hub.url.clone());
        });
        let chip = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        // Kept down, it is told of on X11 as pressed again.
        for _ in 0..2 {
            cx.simulate_keystrokes("enter");
            settle(&root, cx);
            assert!(drawn(cx, "file-viewer"));
            assert_eq!(at(&root, cx), "viewer:close", "the first of its buttons");
        }
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        for button in ["viewer:open-elsewhere", "viewer:save", "viewer:close"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), button);
        }

        tab(&root, cx, false);
        press_and_let_go(&root, cx, "space");
        hub_answered(&root, cx);
        settle(&root, cx);
        let file = cx.opened_path().expect("the OS is asked to open it");
        assert_eq!(file.file_name().unwrap(), "a.zip");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
        assert_eq!(at(&root, cx), "viewer:open-elsewhere", "it keeps the keys");

        tab(&root, cx, false);
        for _ in 0..2 {
            cx.simulate_keystrokes("enter");
            settle(&root, cx);
            assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
            assert_eq!(at(&root, cx), "viewer:save", "it keeps the keys");
            // The OS's dialog, open by then, is told of the key as it is let go of, and this window is not.
            root.update(cx, |root, cx| root.window_activation_changed(false, cx));
            cx.simulate_new_path_selection(|_| None);
            settle(&root, cx);
        }

        tab(&root, cx, false);
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), chip);
    }

    // As from the command palette over it. The file pressed before, under the dialog, took what was typed in it.
    #[test]
    fn a_dialog_opened_over_a_file_has_the_keys_and_gives_them_back_where_they_were_before_the_file() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        attached(&root, cx, "a.zip");
        let chip = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));

        cx.update(|window, cx| root.update(cx, |root, cx| root.open_clone(window, cx)));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), format!("input {CLONE_QUERY}"));
        press_and_let_go(&root, cx, "escape");
        assert_eq!(at(&root, cx), chip);
    }

    // As 「リポジトリを登録・解除…」 of the command palette over it. The button of the file's that had the keys is gone with it.
    #[test]
    fn the_panel_of_the_repositories_opened_over_a_file_gives_the_keys_back_where_they_were_before_the_file() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        attached(&root, cx, "a.zip");
        let chip = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close");

        root.update(cx, |root, cx| root.show_add_repo(cx));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer") && drawn(cx, "repo-add-panel"));
        press_and_let_go(&root, cx, "escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "repo-add-panel"));
        assert_eq!(at(&root, cx), chip);
    }

    // The question a notification tells of stayed under the file, as did the session picked in the palette.
    #[test]
    fn going_to_the_session_a_file_is_open_over_closes_the_file() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            // The palette lists those Gasho started.
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
            }]))
            .expect("a machine");
        });
        sent(&root, cx, "/repo/a.zip");

        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer"));
        root.update_in(cx, |root, window, cx| {
            root.toggle_palette(window, cx);
            let row = root.palette_rows(cx, |entries, rows| {
                (rows.iter()).position(|row| entries[*row].item.group == "セッション")
            });
            root.run_palette_row(row.expect("the session is listed"), window, cx);
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "from the palette");

        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer"));
        root.update(cx, |root, cx| root.open_notification("n1", "m1", "s1", cx));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "from a notification");
    }

    // As the other commands of the palette do: under the sidebar, the file would have the keys, and Esc close it first.
    #[test]
    fn the_sidebar_opened_over_a_file_in_a_narrow_window_closes_the_file() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        attached(&root, cx, "a.zip");
        click(&root, cx, "attachment-chip");
        cx.simulate_resize(size(px(740.), px(600.)));
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        let viewing =
            |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().viewing_now.clone());
        let file = viewing(cx);

        root.update(cx, |root, cx| root.run_sidebar_command(cx));
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.sidebar.drawer));
        assert!(!drawn(cx, "file-viewer"));
        assert!(!Rc::ptr_eq(&file, &viewing(cx)), "what is opened next is another");
        press_and_let_go(&root, cx, "escape");
        assert!(!root.read_with(cx, |root, _| root.sidebar.drawer));
    }

    // The button of the file, which has the keys back as the sidebar closes it, opened it again under the sidebar.
    #[test]
    fn a_file_opened_under_the_sidebar_of_a_narrow_window_closes_the_sidebar() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        attached(&root, cx, "a.zip");
        cx.simulate_resize(size(px(740.), px(600.)));
        redraw(&root, cx);
        let chip = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));

        root.update(cx, |root, cx| root.run_sidebar_command(cx));
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), chip);
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert!(!root.read_with(cx, |root, _| root.sidebar.drawer));
    }

    // None of its buttons is ringed then: a key that pressed one, as Space closed it, would come as a surprise.
    #[test]
    fn a_file_opened_by_the_mouse_has_no_button_the_keys_press_until_tab_comes_to_one() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's");
        for key in ["space", "enter"] {
            press_and_let_go(&root, cx, key);
            assert!(drawn(cx, "file-viewer"), "{key}");
        }
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:close");
        tab(&root, cx, true);
        assert_eq!(at(&root, cx), "viewer:save");

        // The mouse takes the ring off it, wherever it is pressed.
        click(&root, cx, "file-viewer-stage");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's");
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer"));
    }

    // In a window too narrow for both, the panel is over the conversation, and keeps the mouse from the window's own.
    #[test]
    fn a_file_opened_by_the_mouse_from_the_panel_over_the_conversation_has_no_button_the_keys_press() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(900.), px(700.)));
        cx.update(|window, _| window.activate_window());
        pressed_in_panel(&root, cx, "a.zip");
        cx.simulate_keystrokes("escape");
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        click(&root, cx, "panel-file-viewer");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(at(&root, cx), "the window's");
    }

    // The Viewer keeps the mouse from the rest of the window, which did not hear it, and still took a key to be the last.
    #[test]
    fn a_button_of_the_viewer_pressed_by_the_mouse_after_a_key_has_no_ring() {
        let mut app = TestAppContext::single();
        let (_hub, root, cx) = text_open(&mut app, "notes.txt", "一行");
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        let ringed = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                let focus = window.focused(cx).expect("something has the focus");
                focus_visible(&focus, window, cx)
            })
        };
        tab(&root, cx, false);
        assert!(ringed(cx), "come to by Tab");
        click(&root, cx, "file-wrap");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:wrap");
        assert!(!ringed(cx), "pressed by the mouse");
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
            assert!(root.read_with(cx, |root, cx| root.palette_open(cx)));
            cx.simulate_keystrokes("ctrl-k");
            settle(&root, cx);
            assert!(root.read_with(cx, |root, cx| !root.palette_open(cx)));
            assert!(drawn(cx, "file-viewer"));
        };
        palette(cx);
        assert_eq!(at(&root, cx), "the window's", "as it opened");
        for button in ["viewer:close", "viewer:wrap"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), button);
        }
        palette(cx);
        assert_eq!(at(&root, cx), "viewer:wrap");
        cx.simulate_keystrokes("down");
        redraw(&root, cx);
        assert!(scrolled(&root, cx) > px(0.), "the arrows scroll the text");

        click(&root, cx, "file-viewer-text");
        palette(cx);
        assert!(
            cx.update(|window, cx| text_focused(root.read(cx), window, cx)),
            "the text pressed"
        );
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"), "Esc closes the Viewer");
    }

    // Space, to go on in the text, presses the button that has the focus back: it is seen to have it, as is a control of
    // the session with nothing open over it.
    #[test]
    fn the_palette_closed_by_the_mouse_over_the_viewer_gives_a_button_the_keys_back_with_its_ring() {
        let mut app = TestAppContext::single();
        let (_hub, root, cx) = text_open(&mut app, "notes.txt", "一行");
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        tab(&root, cx, false);
        cx.simulate_keystrokes("ctrl-k");
        settle(&root, cx);
        let palette = cx.debug_bounds("palette").expect("the palette is open");
        let beside = point(palette.left() - px(20.), palette.center().y);
        cx.simulate_click(beside, Modifiers::none());
        settle(&root, cx);
        assert!(root.read_with(cx, |root, cx| !root.palette_open(cx)));
        assert_eq!(at(&root, cx), "viewer:close");
        let ringed = cx.update(|window, cx| {
            let focus = window.focused(cx).expect("the button has the focus");
            focus_visible(&focus, window, cx)
        });
        assert!(ringed);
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

    // Condition 7: what reads the file stops at this flag (`reading`, and `crates/core/tests/suite/hub.rs`).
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

    // It may be back minutes later, by when the person has gone on.
    #[test]
    fn a_file_pressed_while_its_working_server_is_offline_does_not_open_as_it_comes_back() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![machine(false)].into();
            root.open_file("a.zip".into(), cx);
            let back = json!({"type": "machine", "machine": {
                "id": "m1", "name": "box", "connected": true,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
            }});
            root.ws_event(hub_event(back), cx);
            let file = json!({"path": "a.zip", "size": 4, "mtime": 1, "binary": true, "writable": true});
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        assert!(drawn(cx, "panel-file-viewer"));

        // Also under what is said where another encoding can be picked (`files_panel/encoding.rs`).
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = machine(true);
            machine.can_read_file_encodings = true;
            live.machines.list = vec![machine].into();
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-unshown"));
        assert!(drawn(cx, "panel-file-viewer"));
    }

    // Pressed twice, as in a file manager, it is still what the person asked for last.
    #[test]
    fn a_file_double_clicked_in_the_panel_opens() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        asked_in_panel(&root, cx, "a.zip");
        press(&root, cx, point(px(700.), px(450.)), 2);
        assert!(drawn(cx, "file-viewer"));
    }

    // The second click comes to the Viewer the first opened, whatever of it is under the pointer there, or to what was
    // under the one the first closed: the 「×」 of the file panel is under its own.
    #[test]
    fn the_second_click_of_a_double_click_that_opens_or_closes_the_viewer_presses_nothing() {
        let mut app = TestAppContext::single();
        let (_hub, root, cx) = text_open(&mut app, "notes.txt", "hello");
        root.update(cx, |root, cx| {
            root.open_panel(
                SidePanel::File {
                    path: "notes.txt".into(),
                },
                cx,
            )
        });
        redraw(&root, cx);
        let of_viewer = cx.debug_bounds("file-viewer-close").expect("it is drawn");
        let of_panel = cx.debug_bounds("panel-close").expect("it is drawn");
        let both = of_viewer.intersect(&of_panel);
        assert!(!both.is_empty(), "{of_viewer:?}, {of_panel:?}");
        press(&root, cx, both.center(), 2);
        assert!(drawn(cx, "file-viewer"));
        press(&root, cx, both.center(), 1);
        assert!(!drawn(cx, "file-viewer"));
        press(&root, cx, both.center(), 2);
        assert!(drawn(cx, "panel-close"));
        press(&root, cx, both.center(), 1);
        assert!(!drawn(cx, "panel-close"));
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

    // As the Viewer's own buttons are.
    #[test]
    fn the_panel_s_button_is_come_to_by_tab_and_pressed_by_the_keys() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        pressed_in_panel(&root, cx, "a.zip");
        close(&root, cx);
        let button = tab_until(&root, cx, |at| at == "files:panel-file-viewer");
        for key in ["enter", "space"] {
            press_and_let_go(&root, cx, key);
            settle(&root, cx);
            assert!(drawn(cx, "file-viewer"), "{key}");
            press_and_let_go(&root, cx, "escape");
            assert!(!drawn(cx, "file-viewer"), "{key}");
            assert_eq!(at(&root, cx), button, "{key}");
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

    // The conditions of 4rtofl/Gasho.GPUI#730, whose values are tried in `json/tests.rs`.

    const JSON: &str = r#"{"items":[{"id":12345678901234567890,"name":"佐藤"},{"id":2,"tags":["a b"]}],"ok":true}"#;

    /// A process that answers what the app reads `text` into: given it in parts, none longer than Linux takes (128KB).
    fn reads_text(read: fn(Vec<u8>) -> Contents, text: &str) -> Command {
        let answer = serde_json::to_string(&read(text.into())).unwrap();
        let parts = answer.as_bytes().chunks(100_000).map(OsStr::from_bytes);
        // These alone: the part of the file it is to read is given it after them.
        let given: String = (0..parts.len()).map(|i| format!(r#" "${{{i}}}""#)).collect();
        let mut command = sh(&format!("cat > /dev/null; printf %s{given}"));
        command.args(parts);
        command
    }

    /// More rows than are open at first, and in the last of them what is searched for.
    fn long() -> String {
        format!(
            r#"{{"list":[{},{{"deep":{{"name":"needle"}}}}],"needles":0}}"#,
            [r#"{"id":1}"#; 200].join(",")
        )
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
            field(root, cx).expect("a tree is shown").read(cx).focus_handle(cx)
        });
        cx.update(|window, cx| window.focus(&field, cx));
        redraw(root, cx);
        assert!(cx.update(|window, _| field.is_focused(window)));
    }

    /// What was copied last.
    fn on_clipboard(cx: &mut VisualTestContext) -> Option<String> {
        cx.read_from_clipboard().and_then(|item| item.text())
    }

    // Conditions 1 and 6.
    #[test]
    fn a_json_opens_as_a_tree_whose_rows_open_and_close_as_they_are_pressed() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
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
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read_lines, LOG));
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
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, &long()));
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
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        point_at(&root, cx, "file-viewer-close");
        assert!(!drawn(cx, "json-copy-path items[0].name"));
        point_at(&root, cx, "json-row items[0].name = \"佐藤\"");
        assert!(!drawn(cx, "json-copy-path items[0].id"), "the one row alone");
        click(&root, cx, "json-copy-path items[0].name");
        assert_eq!(on_clipboard(cx).as_deref(), Some("items[0].name"));
        click(&root, cx, "json-copy-value items[0].name");
        assert_eq!(on_clipboard(cx).as_deref(), Some("佐藤"));

        point_at(&root, cx, "json-row items[1] = {2}");
        click(&root, cx, "json-copy-value items[1]");
        assert_eq!(on_clipboard(cx).as_deref(), Some(r#"{"id":2,"tags":["a b"]}"#));
        assert!(drawn(cx, "json-row items[1].id = 2"), "the row is not pressed with it");
    }

    // Condition 5.
    #[test]
    fn a_json_that_breaks_the_grammar_is_shown_as_its_text_under_the_line_it_breaks_it_on() {
        const BROKEN: &str = "{\n  \"a\": 1,\n  \"b\":\n}\n";
        const WHY: &str = "file-only-text JSON の文法が間違っています（4 行目）。テキストで表示しています。";
        let hub = hub(&[("a.json", BROKEN)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, BROKEN));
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
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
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
        assert!(root.read_with(cx, |root, cx| field(root, cx).is_none()
            && root.panel_file_input(cx).is_none()));
        // The same flag in the Viewer, whose text is there too.
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-text"));
        root.update(cx, |root, cx| {
            root.dock.update(cx, |dock, _| dock.files.source = false);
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

    // The mouse presses what the last frame drew, and the file may be read again before the next.
    #[test]
    fn a_row_let_go_of_as_the_file_is_read_again_is_not_taken_for_another() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        for part in ["json-row 3: = {1}", "json-copy-value 3:"] {
            read_in_panel(&root, cx, "a.jsonl", "{\"a\":1}\n{\"a\":2}\n{\"a\":3}\n");
            point_at(&root, cx, "json-row 3: = {1}");
            let position = cx.debug_bounds(part).expect("it is drawn").center();
            cx.simulate_mouse_down(position, MouseButton::Left, Modifiers::none());
            let file = json!({"path": "a.jsonl", "size": 8, "mtime": 2, "text": "{\"a\":1}\n", "writable": true});
            cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                });
                let up = MouseUpEvent {
                    button: MouseButton::Left,
                    position,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                };
                window.dispatch_event(PlatformInput::MouseUp(up), cx);
            });
            redraw(&root, cx);
            assert!(drawn(cx, "json-row 1: = {1}"), "{part}");
            assert!(!drawn(cx, "json-row 1:a = 1"), "{part}");
        }
        assert_eq!(on_clipboard(cx), None);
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

    #[test]
    fn the_pointer_has_the_number_that_what_copies_a_row_is_over() {
        const DEEP: usize = 12;
        let list = format!("[{}\"needle\"]", "0,".repeat(100));
        let text = format!("{}{list}{}", r#"{"a":"#.repeat(DEEP), "}".repeat(DEEP));
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(900.), px(900.)));
        read_in_panel(&root, cx, "a.json", &text);
        search(&root, cx);
        cx.simulate_input("needle");
        redraw(&root, cx);
        let number: &'static str = format!("json-name {}[100]", ["a"; DEEP].join(".")).leak();
        let said = tooltip::said_over(cx, number).map(|(said, _)| said);
        assert_eq!(said.as_deref(), Some("100"));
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
        let hub = slow_hub(&[("a.json", JSON)]);
        READER.set(Some(|| reads_text(json::read, JSON)));
        let text = format!("見て\n@{ATTACHED}a.json");
        let entries = json!([{"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]}]);
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, entries, json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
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
            "show-drawn",
            "show-text",
            "wrap",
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
        assert_eq!(on_clipboard(cx).as_deref(), Some("items[0]"));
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
        assert_eq!(on_clipboard(cx).as_deref(), Some("12345678901234567890"));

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
            on_clipboard(cx).as_deref(),
            Some("items[1].tags"),
            "the row found has the keys"
        );
        press_and_let_go(&root, cx, "escape");
        settle(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
    }

    // As the text's: opened by the keys, a tree is read by them, whatever of the Viewer has the focus.
    #[test]
    fn the_keys_scroll_a_tree_wherever_the_focus_is_in_the_viewer() {
        let hub = hub(&[("a.json", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, &seven_rows()));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        let mut press = |key: &str| {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
            let row = cx.debug_bounds("json-row list = [90]").expect("the first row is drawn");
            f32::from(row.top()).round()
        };
        let top = press("up");
        let line = press("down");
        assert_eq!(line, top - 40.);
        let page = press("pagedown");
        assert!(page < line - 200., "{page} from {line}");
        assert_eq!(press("pageup"), line);
        let end = press("end");
        assert!(end < page, "{end} from {page}");
        assert_eq!(press("down"), end, "no further than its end");
        assert_eq!(press("home"), top);
        // Opened by the mouse, which pressed no button in it.
        assert_eq!(press("space"), page + 40., "a page from its top");
        assert_eq!(press("shift-space"), top);
    }

    // As in a page: the second of a double click would press another row.
    #[test]
    fn a_row_partly_in_view_stays_where_it_is_as_the_mouse_presses_it() {
        let hub = hub(&[("a.json", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, &seven_rows()));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        let row = row_cut_off(&root, cx, "file-viewer-stage");
        let place = cx.debug_bounds(row);
        for _ in 0..2 {
            click(&root, cx, row);
            assert_eq!(at(&root, cx), "viewer:json-row");
            assert_eq!(cx.debug_bounds(row), place);
        }
        press_and_let_go(&root, cx, "down");
        press_and_let_go(&root, cx, "up");
        let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn");
        let row = cx.debug_bounds(row).expect("the keys bring it into view");
        assert!(row.bottom() <= stage.bottom(), "{row:?} in {stage:?}");
    }

    // That panel keeps the mouse from the window's own, whose rings stay as a key left them.
    #[test]
    fn a_row_pressed_in_the_panel_over_the_conversation_after_a_key_is_the_mouse_s() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        READER.set(Some(no_text));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        cx.simulate_resize(size(px(900.), px(900.)));
        read_in_panel(&root, cx, "a.json", &seven_rows());
        let row = row_cut_off(&root, cx, "panel-file-view");
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        redraw(&root, cx);
        cx.simulate_input("a");
        redraw(&root, cx);
        assert_eq!(at(&root, cx), format!("input {INPUT}"));

        let place = cx.debug_bounds(row);
        click(&root, cx, row);
        assert_eq!(at(&root, cx), "files:json-row");
        let ringed = cx.update(|window, cx| {
            let focus = window.focused(cx).expect("the row has the focus");
            focus_visible(&focus, window, cx)
        });
        assert!(!ringed);
        assert_eq!(cx.debug_bounds(row), place, "it stays under the pointer");
        let copy: &str = row.replace("json-row", "json-copy-value").replace(" = 7", "").leak();
        assert!(copies_seen(cx, copy), "under the pointer, the row has what copies it");
        point_at(&root, cx, "file-source-1");
        assert!(!copies_seen(cx, copy), "which goes with the pointer");
    }

    // Space, to go on in the tree, copies the value then.
    #[test]
    fn what_copies_a_row_is_seen_as_the_palette_closed_by_the_mouse_gives_it_the_keys_back() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        settle(&root, cx);
        tab_to(&root, cx, "viewer:json-copy-value");
        cx.simulate_keystrokes("ctrl-k");
        settle(&root, cx);
        let palette = cx.debug_bounds("palette").expect("the palette is open");
        let beside = point(palette.left() - px(20.), palette.center().y);
        cx.simulate_click(beside, Modifiers::none());
        settle(&root, cx);
        assert!(root.read_with(cx, |root, cx| !root.palette_open(cx)));
        assert_eq!(at(&root, cx), "viewer:json-copy-value");
        point_at(&root, cx, "file-viewer-close");
        // Once the Viewer has faded in.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        assert!(copies_seen(cx, "json-copy-value items"));
    }

    // What is raised is as white in Light as the box the rows are in.
    #[test]
    fn in_light_the_row_under_the_pointer_is_told_from_the_others() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
        cx.update(|_, cx| theme::draw_with(&BuiltinTheme::Light.values(), cx));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        // Once it has faded in: nothing of it is painted before.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let row = "json-row items[1] = {2}";
        point_at(&root, cx, row);
        let row = cx.debug_bounds(row).expect("the row is drawn");
        let boxes = painted_boxes(cx);
        let ground = boxes.iter().find(|b| {
            (b.bounds.top() - row.top()).abs() < px(1.)
                && (b.bounds.size.height - row.size.height).abs() < px(1.)
                && (b.bounds.size.width - row.size.width).abs() < px(1.)
                && b.ground & 0xff != 0
        });
        let highlight = (theme::to_hex(theme::HIGHLIGHT()) << 8) | 0xff;
        assert_eq!(ground.map(|b| b.ground), Some(highlight), "{row:?} in {boxes:?}");
    }

    // A press in the Viewer leaves the keys to the window: what is pressed takes them itself.
    #[test]
    fn what_the_mouse_presses_in_a_tree_has_the_keys_next() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
        sent(&root, cx, "/repo/a.json");
        click(&root, cx, "sent-file-chip");
        // Once it has faded in: nothing of it is painted before.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let id = "json-row items[0].id = 12345678901234567890";
        point_at(&root, cx, "json-row items[0] = {2}");
        click(&root, cx, "json-row items[0] = {2}");
        assert!(!drawn(cx, id));
        assert_eq!(at(&root, cx), "viewer:json-row");
        let copies = |cx: &mut VisualTestContext| copies_seen(cx, "json-copy-value items[0]");
        assert!(copies(cx), "under the pointer, the row has what copies it");
        point_at(&root, cx, "file-viewer-close");
        assert!(!copies(cx), "which goes with the pointer");
        press_and_let_go(&root, cx, "enter");
        assert!(drawn(cx, id), "the row is pressed again");
        assert!(copies(cx), "the keys are on the row now");

        point_at(&root, cx, "json-row items[1] = {2}");
        click(&root, cx, "json-copy-value items[1]");
        assert_eq!(at(&root, cx), "viewer:json-copy-value");
        click(&root, cx, "json-row items[0] = {2}");
        assert_eq!(at(&root, cx), "viewer:json-row", "the row pressed after it");
        assert!(!drawn(cx, id));
        press_and_let_go(&root, cx, "enter");
        assert!(drawn(cx, id), "and not copied");

        search(&root, cx);
        cx.simulate_input("id");
        redraw(&root, cx);
        click(&root, cx, "json-next");
        assert_eq!(at(&root, cx), "viewer:json-search", "the search keeps them");
        click(&root, cx, "file-wrap");
        assert_eq!(at(&root, cx), "viewer:wrap");
        click(&root, cx, "json-next");
        assert_eq!(at(&root, cx), "viewer:json-next");
        assert!(drawn(cx, "json-found 1 / 2"));
        press_and_let_go(&root, cx, "enter");
        assert!(drawn(cx, "json-found 2 / 2"));
    }

    #[test]
    fn tab_goes_through_a_tree_of_the_panel_too_and_the_keys_bring_its_rows_into_view() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        READER.set(Some(no_text));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        read_in_panel(&root, cx, "a.json", &seven_rows());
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

        // A line has no way to it to be copied, which the value inside one has: gone as the file is read again, that
        // leaves the keys to its line.
        read_in_panel(&root, cx, "a.jsonl", "{\"a\":1}\n{\"a\":2}\n");
        click(&root, cx, "json-row 1: = {1}");
        click(&root, cx, "json-row 1:a = 1");
        tab_to(&root, cx, "files:json-copy-path");
        read_in_panel(&root, cx, "a.jsonl", "{\"b\":1}\n{\"a\":2}\n");
        assert!(drawn(cx, "json-row 1:b = 1"));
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
            root.connection.move_for_test(hub.url.clone());
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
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
        search(&root, cx);
        cx.simulate_input("name");
        redraw(&root, cx);
        tab_to(&root, cx, "files:json-next");
        press_and_let_go(&root, cx, "left");
        assert_eq!(page(cx), 1, "nor from what goes through those found");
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
            root.connection.move_for_test(hub.url.clone());
        });
        cx.simulate_resize(size(px(1400.), px(480.)));
        read_in_panel(&root, cx, "a.json", &seven_rows());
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
    fn seven_rows() -> String {
        format!(r#"{{"list":[{}]}}"#, ["7"; 90].join(","))
    }

    /// The row of [`seven_rows`] that the foot of the box `view` cuts off below its middle, once the wheel has brought one
    /// there.
    fn row_cut_off(root: &Entity<Root>, cx: &mut VisualTestContext, view: &'static str) -> &'static str {
        let view = cx.debug_bounds(view).expect("the box is drawn");
        for _ in 0..24 {
            let cut_off = (0..90)
                .map(|i| -> &'static str { format!("json-row list[{i}] = 7").leak() })
                .find(|&row| {
                    cx.debug_bounds(row)
                        .is_some_and(|row| row.bottom() > view.bottom() && row.center().y < view.bottom() - px(2.))
                });
            if let Some(row) = cut_off {
                return row;
            }
            cx.simulate_event(ScrollEvent {
                position: view.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(-1.))),
                ..Default::default()
            });
            redraw(root, cx);
        }
        panic!("the foot of the box cuts one off");
    }

    /// Whether `copy`, of what copies the row the keys are on, is painted: it is there for Tab when it is not.
    fn copies_seen(cx: &mut VisualTestContext, copy: &'static str) -> bool {
        let copy = cx.debug_bounds(copy).expect("Tab goes on to it");
        painted_boxes(cx).iter().any(|b| {
            (b.bounds.left() - copy.left()).abs() < px(1.)
                && (b.bounds.top() - copy.top()).abs() < px(1.)
                && (b.bounds.size.width - copy.size.width).abs() < px(1.)
                && b.ground & 0xff == 0xff
        })
    }

    // A low window has no room for the whole panel, which then scrolls too.
    #[test]
    fn the_wheel_moves_the_tree_of_the_panel_and_the_panel_only_from_its_end() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(1400.), px(480.)));
        read_in_panel(&root, cx, "a.json", &seven_rows());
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
        let [at, last] = tops(cx);
        assert_eq!(at, panel, "the tree alone, to its end");
        assert!(last < row - 100.);
        wheel(cx, -100.);
        let [at, last] = tops(cx);
        assert!(at < panel, "from its end on, the panel");
        wheel(cx, 100.);
        assert_eq!(tops(cx), [at, last + 100.], "the tree alone, from its end up too");
    }

    #[test]
    fn what_steps_through_what_is_found_says_so_wherever_the_tree_is() {
        let hub = hub(&[("a.json", JSON)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(json::read, JSON));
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
        root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.source = true));
        attached(&root, cx, "a.jsonl");
        click(&root, cx, "attachment-chip");
        assert!(drawn(cx, "json-row 1: = [1]"));
        assert!(!drawn(cx, "file-source-0"));
    }

    // The conditions of 4rtofl/Gasho.GPUI#741, whose cells and results are tried in `notebook/tests.rs`.

    /// A cell of code run as `number`, and what it put out.
    fn code(number: Option<u64>, source: &str, output: serde_json::Value) -> serde_json::Value {
        json!({
            "cell_type": "code", "metadata": {}, "execution_count": number, "source": source, "outputs": [output],
        })
    }

    /// A notebook with a cell of Markdown, and cells whose results are a text, a picture, an error and HTML.
    fn some_cells() -> String {
        let result = |data| json!({"output_type": "display_data", "metadata": {}, "data": data});
        let picture = base64_encode(&bmp(32, 16));
        let error = json!({
            "output_type": "error", "ename": "ZeroDivisionError", "evalue": "division by zero",
            "traceback": ["\u{1b}[0;31mZeroDivisionError\u{1b}[0m: division by zero"],
        });
        json!({
            "nbformat": 4, "nbformat_minor": 5, "metadata": {"language_info": {"name": "python"}},
            "cells": [
                {"cell_type": "markdown", "metadata": {}, "source": ["# 売上の集計\n", "\n", "月ごとに見る。"]},
                code(Some(3), "df", result(json!({"text/html": "<table></table>", "text/plain": "a  b\n1  2"}))),
                code(Some(4), "plot()", result(json!({"image/bmp": picture, "text/plain": "<Figure>"}))),
                code(Some(5), "1 / 0", error),
                code(None, "HTML('<b>1</b>')", result(json!({"text/html": "<b>1</b>"}))),
            ],
        })
        .to_string()
    }

    /// The parts of [`some_cells`], from the top.
    const CELLS: [&str; 9] = [
        "notebook-cell 1 markdown",
        "notebook-cell 2 code",
        "notebook-output 2.1 text: a  b",
        "notebook-cell 3 code",
        "notebook-output 3.1 picture",
        "notebook-cell 4 code",
        "notebook-output 4.1 error: ZeroDivisionError: division by zero",
        "notebook-cell 5 code",
        "notebook-output 5.1 said: この結果は HTML なので、ここでは表示できません。",
    ];

    // Conditions 1, 2, 3 and 4.
    #[test]
    fn a_notebook_opens_as_its_cells_in_their_order_each_with_its_number_and_results() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(notebook::read, &some_cells()));
        let shows = |cx: &mut VisualTestContext, at: &str| {
            let tops: Vec<_> = CELLS
                .into_iter()
                .map(|part| {
                    let bounds = cx.debug_bounds(part);
                    bounds.unwrap_or_else(|| panic!("{at}: {part} is drawn")).top()
                })
                .collect();
            assert!(tops.is_sorted(), "{at}: {tops:?}");
            for number in [
                "notebook-number 2 [3]",
                "notebook-number 3 [4]",
                "notebook-number 4 [5]",
                "notebook-number 5 [ ]",
            ] {
                assert!(drawn(cx, number), "{at}: {number}");
            }
        };
        sent(&root, cx, "/repo/a.ipynb");
        click(&root, cx, "sent-file-chip");
        shows(cx, "the Viewer");
        close(&root, cx);
        read_in_panel(&root, cx, "a.ipynb", &some_cells());
        shows(cx, "the panel");
    }

    #[test]
    fn the_code_of_a_cell_is_copied_by_its_button() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            let cell = code(
                Some(1),
                "x = 1\nx",
                json!({"output_type": "stream", "name": "stdout", "text": ""}),
            );
            reads_text(notebook::read, &json!({"cells": [cell]}).to_string())
        });
        sent(&root, cx, "/repo/a.ipynb");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "code-copy");
        assert_eq!(on_clipboard(cx).as_deref(), Some("x = 1\nx"));
    }

    // Condition 5.
    #[test]
    fn a_notebook_is_shown_and_edited_as_the_text_it_was() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(notebook::read, &some_cells()));
        let text = some_cells();
        read_in_panel(&root, cx, "a.ipynb", &text);
        assert!(drawn(cx, "notebook"));
        assert!(!drawn(cx, "panel-file-text"));
        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "panel-file-text"));
        assert!(!drawn(cx, "notebook"));
        // The Viewer follows the panel's 「テキスト」.
        sent(&root, cx, "/repo/a.ipynb");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-text"));
        assert!(!drawn(cx, "notebook"));
        close(&root, cx);

        root.update(cx, |root, cx| root.edit_panel_file(cx));
        redraw(&root, cx);
        let edited = root.read_with(cx, |root, cx| {
            let input = root.panel_file_input(cx).expect("the text is edited");
            input.read(cx).text().to_owned()
        });
        assert_eq!(edited, text);
    }

    // Condition 6.
    #[test]
    fn a_broken_notebook_is_shown_as_its_text_and_why() {
        const BROKEN: &str = "{\n \"cells\": [\n  {\"cell_type\": \"code\",\n  }\n ]\n}\n";
        const WHY: &str = "file-only-text JSON の文法が間違っています（4 行目）。テキストで表示しています。";
        let hub = hub(&[("a.ipynb", BROKEN)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(notebook::read, BROKEN));
        attached(&root, cx, "a.ipynb");
        click(&root, cx, "attachment-chip");
        assert!(drawn(cx, WHY));
        assert!(drawn(cx, "file-viewer-text"));
        assert!(!drawn(cx, "file-source-0"), "there is no other way to show it");
        close(&root, cx);
        read_in_panel(&root, cx, "a.ipynb", BROKEN);
        assert!(drawn(cx, WHY), "in the panel too");
        assert!(drawn(cx, "panel-file-text"));
        assert!(!drawn(cx, "notebook"));
    }

    // Laid out each frame, the cells of a long notebook would hold the window up.
    #[test]
    fn only_the_cells_of_a_long_notebook_near_the_view_are_drawn() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            let output = json!({"output_type": "stream", "name": "stdout", "text": "1\n2\n3\n"});
            let cells: Vec<_> = (1..=200).map(|n| code(Some(n), "x", output.clone())).collect();
            reads_text(notebook::read, &json!({"cells": cells}).to_string())
        });
        sent(&root, cx, "/repo/a.ipynb");
        click(&root, cx, "sent-file-chip");
        // The last is drawn too, for Tab to go to it.
        let [first, far, last] = [
            "notebook-cell 1 code",
            "notebook-cell 100 code",
            "notebook-cell 200 code",
        ];
        let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn");
        let mut scroll = |by: f32| {
            cx.simulate_event(ScrollEvent {
                position: stage.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            });
            redraw(&root, cx);
            assert!(!drawn(cx, far), "{by}");
            [first, last].map(|cell| cx.debug_bounds(cell).is_some_and(|cell| stage.intersects(&cell)))
        };
        assert_eq!(scroll(0.), [true, false]);
        assert_eq!(scroll(-1_000_000.), [false, true], "to the end");
        assert_eq!(scroll(1_000_000.), [true, false], "and back");
    }

    fn markdown(source: &str) -> serde_json::Value {
        json!({"cell_type": "markdown", "metadata": {}, "source": source})
    }

    fn printed(text: &str) -> serde_json::Value {
        json!({"output_type": "stream", "name": "stdout", "text": text})
    }

    fn cells_of(cells: &[serde_json::Value]) -> String {
        json!({"cells": cells}).to_string()
    }

    /// Cells of code, `count` of them, each of which wrote `lines` lines.
    fn runs(count: u64, lines: usize) -> String {
        let cells: Vec<_> = (1..=count)
            .map(|n| code(Some(n), "x", printed(&"1\n".repeat(lines))))
            .collect();
        cells_of(&cells)
    }

    /// The Viewer open on the notebook that `reader` reads, once it has faded in.
    fn notebook_open<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, reader);
        sent(&root, cx, "/repo/a.ipynb");
        click(&root, cx, "sent-file-chip");
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        (root, cx)
    }

    /// The session's window with a conversation of `entries`, for its keys and its scrolling to be tried.
    fn notebook_session<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        entries: serde_json::Value,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        READER.set(Some(no_text));
        let (root, cx) = session(app, true, entries, json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        (root, cx)
    }

    /// So many clicks there, one after another: two pick a word, and three a paragraph.
    fn clicks(root: &Entity<Root>, cx: &mut VisualTestContext, at: Point<Pixels>, count: usize) {
        for click in 1..=count {
            press(root, cx, at, click);
        }
    }

    fn wheel_over(root: &Entity<Root>, cx: &mut VisualTestContext, over: &'static str, by: f32) {
        let position = cx.debug_bounds(over).expect("it is drawn").center();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(by))),
            ..Default::default()
        });
        redraw(root, cx);
    }

    /// Where the `n`th cell is, of `kind`, while it is drawn.
    fn cell(cx: &mut VisualTestContext, n: usize, kind: &str) -> Option<Bounds<Pixels>> {
        cx.debug_bounds(format!("notebook-cell {n} {kind}").leak())
    }

    fn words() -> String {
        cells_of(&[
            markdown("alpha beta"),
            code(Some(1), "gamma + 1", printed("delta epsilon\nzeta\n")),
        ])
    }

    /// Where the first words of the Markdown, the code and the result of [`words`] are.
    fn first_words(cx: &mut VisualTestContext) -> [(Point<Pixels>, &'static str); 3] {
        let mut bounds = |part: &'static str| cx.debug_bounds(part).unwrap_or_else(|| panic!("{part} is drawn"));
        let (text, code) = (bounds("notebook-cell 1 markdown"), bounds("code-scroll"));
        let result = bounds("notebook-output 2.1 text: delta epsilon");
        [
            (point(text.left() + px(55.), text.top() + px(10.)), "alpha"),
            (point(code.left() + px(17.), code.center().y), "gamma"),
            (point(result.left() + px(17.), result.top() + px(15.)), "delta"),
        ]
    }

    // As the text of a Markdown is, in the conversation and in a file.
    #[test]
    fn the_text_of_a_notebook_is_picked_with_the_mouse_and_copied() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || reads_text(notebook::read, &words()));
        for place in ["the Viewer", "the panel"] {
            if place == "the panel" {
                close(&root, cx);
                read_in_panel(&root, cx, "a.ipynb", &words());
            }
            for (at, word) in first_words(cx) {
                clicks(&root, cx, at, 2);
                assert_eq!(copied(cx).as_deref(), Some(word), "{place}");
            }
            // Across the Markdown, the code and what is over it.
            let [(from, _), (to, _), _] = first_words(cx);
            cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
            redraw(&root, cx);
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
            redraw(&root, cx);
            let across = copied(cx).expect("a text");
            assert!(
                across.contains("beta") && !across.contains("delta"),
                "{place}: {across:?}"
            );
        }
    }

    // What is pressed is picked up to the text after it, which may be far under a long result.
    #[test]
    fn the_code_pressed_is_picked_without_that_of_the_cells_after_it() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || {
            let long = printed(&"1\n".repeat(200));
            let cells = ["gamma", "delta", "omega"].map(|source| code(Some(1), source, long.clone()));
            reads_text(notebook::read, &cells_of(&cells))
        });
        let [first, last] = [1, 3].map(|n| cell(cx, n, "code").expect("Tab goes to it from anywhere"));
        let code = cx.debug_bounds("code-scroll").expect("that of the last");
        let y = first.top() + (code.center().y - last.top());
        clicks(&root, cx, point(code.left() + px(17.), y), 3);
        assert_eq!(copied(cx).as_deref().map(str::trim), Some("gamma"));
        clicks(&root, cx, point(code.right() - px(20.), y), 2);
        let after = copied(cx).unwrap_or_default();
        assert!(!after.contains("delta") && !after.contains("omega"), "{after:?}");
    }

    // A wheel, or End, may go far at once: to a text drawn only then, with those between not drawn yet.
    #[test]
    fn all_that_a_drag_was_scrolled_over_is_copied() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (_root, cx) = notebook_open(&mut app, &hub, || {
            let cells: Vec<_> = (1..=100).map(|n| markdown(&format!("word{n}"))).collect();
            reads_text(notebook::read, &cells_of(&cells))
        });
        let first = cell(cx, 1, "markdown").expect("it is drawn");
        let from = point(first.left() + px(53.), first.top() + px(10.));
        let to = cx.debug_bounds("notebook").expect("the notebook is drawn").center();
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        cx.simulate_event(ScrollEvent {
            position: to,
            delta: ScrollDelta::Pixels(point(px(0.), px(-1_000_000.))),
            ..Default::default()
        });
        let picked = copied(cx).expect("a text");
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        let words: Vec<usize> = (picked.lines())
            .filter_map(|line| line.strip_prefix("word")?.parse().ok())
            .collect();
        assert!(words.len() > 60, "{picked:?}");
        assert!(words.iter().copied().eq(1..=words.len()), "{picked:?}");
    }

    // Only what is near the view is drawn, and gpui forgets how far a box is scrolled that is not.
    #[test]
    fn a_wide_table_scrolled_far_from_is_as_far_across_as_it_was() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let row: String = (10..90).map(|n| format!("| c{n} ")).collect();
        let mut cells = vec![markdown(&format!("{row}|\n{}|\n{row}|", "|---".repeat(80)))];
        cells.extend((1..=30).map(|n| code(Some(n), "x", printed("1\n2\n3\n"))));
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&cells));
        let table = cell(cx, 1, "markdown").expect("it is drawn");
        let at = point(table.left() + px(200.), table.top() + px(16.));
        let there = |cx: &mut VisualTestContext| {
            clicks(&root, cx, at, 3);
            copied(cx).expect("the text of a cell")
        };
        let first = there(cx);
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(-600.), px(0.))),
            ..Default::default()
        });
        redraw(&root, cx);
        let across = there(cx);
        assert_ne!(across, first);
        wheel_over(&root, cx, "panel-file-view", -1_000_000.);
        // What is picked is always drawn: nothing of the table is any more.
        click(&root, cx, "notebook-output 31.1 text: 1");
        assert_eq!(cell(cx, 1, "markdown"), None);
        wheel_over(&root, cx, "panel-file-view", 1_000_000.);
        assert_eq!(there(cx), across);
    }

    // Of what code wrote, all of that alone: it may be long, and what the person means to take from the notebook.
    #[test]
    fn the_keys_pick_all_of_a_notebook_or_of_the_result_pressed() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || reads_text(notebook::read, &words()));
        let all = |cx: &mut VisualTestContext| {
            cx.simulate_keystrokes("ctrl-a");
            redraw(&root, cx);
            copied(cx).expect("a text")
        };
        let whole = all(cx);
        assert!(whole.starts_with("alpha beta\n"), "{whole:?}");
        assert!(whole.ends_with("gamma + 1"), "{whole:?}");
        let [(text, _), _, (result, _)] = first_words(cx);
        cx.simulate_click(result, Modifiers::none());
        assert_eq!(all(cx), "delta epsilon\nzeta");
        cx.simulate_click(text, Modifiers::none());
        assert_eq!(all(cx), whole);
        // The pointer that was dragging as they were pressed moves the end of that no more.
        for (from, picked) in [(result, "delta epsilon\nzeta"), (text, whole.as_str())] {
            let to = from + point(px(20.), px(0.));
            cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
            redraw(&root, cx);
            assert_eq!(all(cx), picked);
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        }
    }

    // All of a long one is not laid out at each frame for that, as it is scrolled.
    #[test]
    fn all_of_a_long_notebook_is_picked_and_only_what_is_near_the_view_drawn() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || {
            let cells: Vec<_> = (1..=200).map(|n| markdown(&format!("word{n}"))).collect();
            reads_text(notebook::read, &cells_of(&cells))
        });
        cx.simulate_keystrokes("ctrl-a");
        redraw(&root, cx);
        let all: Vec<_> = (1..=200).map(|n| format!("word{n}")).collect();
        for by in [0., -300.] {
            wheel_over(&root, cx, "file-viewer-stage", by);
            assert_eq!(cell(cx, 100, "markdown"), None, "{by}");
            let picked = copied(cx).expect("a text");
            assert!(
                picked.split_whitespace().eq(all.iter().map(String::as_str)),
                "{picked:?}"
            );
        }
        let first = cx.debug_bounds("notebook").expect("the notebook is drawn").origin;
        cx.simulate_click(first + point(px(70.), px(100.)), Modifiers::none());
        assert_eq!(copied(cx).as_deref(), Some(""));
    }

    // As the text of a Markdown: the keys go on to the message box, or to the editor, and what is picked there is copied.
    #[test]
    fn what_was_picked_of_a_notebook_is_let_go_of_as_the_person_types_or_edits_it() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.ipynb", &words());
        for edits in [false, true] {
            let [_, (at, word), _] = first_words(cx);
            clicks(&root, cx, at, 2);
            assert_eq!(copied(cx).as_deref(), Some(word));
            root.update(cx, |root, cx| {
                if edits {
                    root.edit_panel_file(cx);
                } else {
                    root.back_in_box(cx);
                }
            });
            redraw(&root, cx);
            assert_eq!(copied(cx).as_deref(), Some(""), "edits: {edits}");
        }
    }

    // Claude writes the file while the person picks from it.
    #[test]
    fn what_is_picked_of_a_notebook_stays_so_as_another_cell_is_written() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let written = |result: &str| {
            cells_of(&[
                markdown("足したセル"),
                markdown("alpha beta"),
                code(Some(1), "gamma + 1", printed(result)),
            ])
        };
        for i in 0..3 {
            read_in_panel(&root, cx, "a.ipynb", &words());
            let (at, word) = first_words(cx)[i];
            clicks(&root, cx, at, 2);
            read_in_panel(&root, cx, "a.ipynb", &written("delta epsilon\nzeta\n"));
            assert_eq!(copied(cx).as_deref(), Some(word));
        }
        // The word picked last is of the result.
        read_in_panel(&root, cx, "a.ipynb", &written("delta\n"));
        assert_eq!(copied(cx).as_deref(), Some(""));
    }

    // A code wider than its box gives its scrollbar room only once it was drawn: it is higher than it was known to be.
    #[test]
    fn a_long_notebook_goes_all_the_way_to_its_end_and_a_page_back() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || {
            let wide = "a_long_name = 1; ".repeat(30);
            let cells: Vec<_> = (1..=60)
                .map(|n| json!({"cell_type": "code", "execution_count": n, "source": wide, "outputs": []}))
                .collect();
            reads_text(notebook::read, &cells_of(&cells))
        });
        press_and_let_go(&root, cx, "end");
        settle(&root, cx);
        let end = cell(cx, 60, "code").expect("it is drawn");
        wheel_over(&root, cx, "file-viewer-stage", -1000.);
        assert_eq!(cell(cx, 60, "code"), Some(end), "there is no more of it");
        let view = cx.debug_bounds("notebook").expect("the notebook is drawn");
        // A press on the scrollbar over its thumb.
        cx.simulate_click(point(view.right() - px(3.), view.top() + px(20.)), Modifiers::none());
        for _ in 0..20 {
            cx.executor().advance_clock(Duration::from_millis(20));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        let page = cell(cx, 60, "code").expect("it is near").top() - end.top();
        assert!(
            page > view.size.height * 0.85 && page < view.size.height * 0.9,
            "{page:?} of {view:?}"
        );
    }

    #[test]
    fn a_notebook_is_scrolled_by_the_keys_and_stays_open_once_it_is_pressed() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || reads_text(notebook::read, &runs(60, 3)));
        let press = |cx: &mut VisualTestContext, key: &'static str| {
            press_and_let_go(&root, cx, key);
            assert!(drawn(cx, "file-viewer"), "{key}");
            f32::from(cell(cx, 1, "code").expect("Tab goes to it from anywhere").top()).round()
        };
        let top = press(cx, "up");
        let line = press(cx, "down");
        assert_eq!(line, top - 40.);
        let page = press(cx, "pagedown");
        assert!(page < line - 200., "{page} from {line}");
        assert_eq!(press(cx, "pageup"), line);
        let end = press(cx, "end");
        assert!(end < page, "{end} from {page}");
        assert_eq!(press(cx, "down"), end, "no further than its end");
        assert_eq!(press(cx, "home"), top);

        click(&root, cx, "notebook-output 1.1 text: 1");
        assert!(press(cx, "space") < top - 200.);
        assert_eq!(press(cx, "shift-space"), top);
        assert_eq!(press(cx, "enter"), top);

        // On its code Space scrolls it too, also while it is kept down.
        tab_until(&root, cx, |at| at.starts_with("viewer:") && at.ends_with("-code"));
        for down in [200., 400.] {
            cx.simulate_keystrokes("space");
            redraw(&root, cx);
            let first = cell(cx, 1, "code").expect("it has the keys");
            assert!(f32::from(first.top()) < top - down, "{first:?} from {top}");
        }
    }

    // The bounds of its text go on over and under the frame it is scrolled in.
    #[test]
    fn a_press_under_a_long_notebook_lets_go_of_what_is_picked_and_one_of_its_scrollbar_does_not() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || reads_text(notebook::read, &runs(60, 3)));
        let result = cx.debug_bounds("notebook-output 1.1 text: 1").expect("it is drawn");
        clicks(&root, cx, result.origin + point(px(17.), px(15.)), 2);
        assert_eq!(copied(cx).as_deref(), Some("1"));
        let view = cx.debug_bounds("notebook").expect("the notebook is drawn");
        cx.simulate_click(view.top_right() + point(px(-3.), px(200.)), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(copied(cx).as_deref(), Some("1"), "the scrollbar");
        cx.simulate_click(view.bottom_left() + point(px(20.), px(5.)), Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(copied(cx).as_deref(), Some(""), "a press under it");
    }

    // Else they would go to the message box, where Esc interrupts what the agent does.
    #[test]
    fn the_keys_stay_in_the_panel_as_the_code_that_had_them_goes() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_session(&mut app, &hub, json!([]));
        read_in_panel(&root, cx, "a.ipynb", &runs(2, 3));
        for _ in 0..2 {
            tab_until(&root, cx, |at| at.ends_with("-code"));
        }
        read_in_panel(&root, cx, "a.ipynb", &runs(1, 3));
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the panel's", "its cell alone");
        tab_until(&root, cx, |at| at.ends_with("-code"));
        read_in_panel(&root, cx, "b.ipynb", &runs(2, 3));
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the panel's", "for another");
        tab_until(&root, cx, |at| at.starts_with("files:copy-"));
        root.update(cx, |root, cx| root.open_folder(String::new(), cx));
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the panel's", "for its folder");
    }

    // Tab looked for the link where it had been, and passed by the next code, too far to be drawn.
    #[test]
    fn tab_passes_by_no_code_once_the_link_that_had_the_keys_is_gone() {
        let hub = hub(&[]);
        let long: Vec<_> = (1..=200).map(|i| format!("{i} 行目")).collect();
        let long = markdown(&long.join("\n\n"));
        let run = |source| code(Some(1), source, printed("1\n"));
        let told = |what| cells_of(&[run("a"), markdown(what), long.clone(), run("b"), run("c")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_session(&mut app, &hub, json!([]));
        read_in_panel(&root, cx, "a.ipynb", &told("[売上](https://a.example)"));
        let codes = [(); 3].map(|()| tab_until(&root, cx, |at| at.ends_with("-code")));
        tab_until(&root, cx, |at| at.contains("-link-"));
        read_in_panel(&root, cx, "a.ipynb", &told("売上"));
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the panel's");
        let now = [(); 3].map(|()| tab_until(&root, cx, |at| at.ends_with("-code")));
        assert_eq!(now, codes);
    }

    // Only what is near the view is drawn, and Tab goes to what is drawn alone: a long result ended it.
    #[test]
    fn tab_goes_through_all_the_code_of_a_long_notebook_and_brings_it_into_view() {
        const CODES: usize = 6;
        let hub = hub(&[("a.ipynb", "{}")]);
        let said: Vec<_> = (1..=60).map(|i| format!("{i} 行目")).collect();
        let said = json!([{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": said.join("\n\n")}]}]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_session(&mut app, &hub, said);
        read_in_panel(&root, cx, "a.ipynb", &runs(CODES as u64, 200));
        for back in [false, true] {
            let gone = round_from_the_box(&root, cx, back);
            for kind in ["copy-panel-file-notebook-", "panel-file-notebook-"] {
                let of_it = gone.iter().filter_map(|at| at.strip_prefix("files:"));
                assert_eq!(
                    of_it.filter(|id| id.starts_with(kind)).count(),
                    CODES,
                    "{kind} in {gone:?}"
                );
            }
        }

        let conversation =
            |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.offset().y);
        tab_until(&root, cx, |at| at.starts_with("files:copy-"));
        let before = conversation(cx);
        for n in 1..=CODES {
            tab_until(&root, cx, |at| at.starts_with("files:") && at.ends_with("-code"));
            let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
            let code = cell(cx, n, "code").expect("the cell is drawn");
            assert!(
                code.bottom() > view.top() && code.bottom() <= view.bottom() + px(17.),
                "{n}: {code:?} in {view:?}"
            );
            assert_eq!(conversation(cx), before, "{n}");
        }

        // What has the keys keeps them, scrolled far from.
        let last = at(&root, cx);
        wheel_over(&root, cx, "panel-file-view", 1_000_000.);
        settle(&root, cx);
        assert_eq!(at(&root, cx), last);
        tab(&root, cx, true);
        tab(&root, cx, true);
        assert!(at(&root, cx).ends_with("-code"), "the one before it");
        assert_ne!(at(&root, cx), last);
    }

    // Only Tab brings the code into view and rings it. The panel over the conversation keeps the mouse from the window's
    // own, whose rings still go by the key before it: the code went away from under the pointer that was picking some of
    // it. And what closes by a key gives the keys back to the code: it went to its top.
    #[test]
    fn code_read_in_the_middle_stays_there_as_it_is_pressed_and_as_the_palette_over_it_closes() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(900.), px(700.)));
        cx.update(|window, _| window.activate_window());
        let long = json!({"cell_type": "code", "metadata": {}, "source": "x\n".repeat(200), "outputs": []});
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&[long]));
        wheel_over(&root, cx, "panel-file-view", -1000.);
        cx.simulate_keystrokes("down");
        settle(&root, cx);
        let before = cell(cx, 1, "code").expect("it is drawn");
        let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
        assert!(before.top() < view.top() - px(500.), "{before:?} in {view:?}");
        click(&root, cx, "panel-file-view");
        settle(&root, cx);
        let code = at(&root, cx);
        assert!(code.ends_with("-code"), "{code}");
        assert_eq!(cell(cx, 1, "code"), Some(before), "pressed");
        let ringed = cx.update(|window, cx| {
            let focus = window.focused(cx).expect("the code has the focus");
            focus_visible(&focus, window, cx)
        });
        assert!(!ringed);

        cx.simulate_keystrokes("ctrl-k");
        settle(&root, cx);
        assert_ne!(at(&root, cx), code, "the palette has the keys");
        cx.simulate_keystrokes("escape");
        settle(&root, cx);
        assert_eq!(at(&root, cx), code);
        assert_eq!(cell(cx, 1, "code"), Some(before), "the palette closed");
    }

    // ← and → go through the pages of the conversation by the panel.
    #[test]
    fn the_arrows_across_in_a_notebook_leave_the_conversation_where_it_is() {
        let hub = hub(&[]);
        let turn = |uuid: &str| json!({"uuid": uuid, "role": "user", "blocks": [{"type": "text", "text": uuid}]});
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_session(&mut app, &hub, json!([turn("u1"), turn("u2")]));
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "u1", "prompt": "u1"}, {"index": 1, "uuid": "u2", "prompt": "u2"}
            ]))
            .expect("the turns");
            transcript.revision += 1;
        });
        read_in_panel(&root, cx, "a.ipynb", &words());
        for part in ["-code", "copy-"] {
            tab_until(&root, cx, |at| {
                at.starts_with("files:") && at.contains("panel-file-notebook-") && at.contains(part)
            });
            press_and_let_go(&root, cx, "left");
            let page = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2));
            assert_eq!(page, 1, "from {part}");
        }
    }

    // A low window has no room for the whole panel, which then scrolls too.
    #[test]
    fn the_wheel_moves_the_notebook_of_the_panel_and_the_panel_only_from_its_end() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(1400.), px(480.)));
        read_in_panel(&root, cx, "a.ipynb", &runs(20, 3));
        let view = "panel-file-view";
        let tops = |cx: &mut VisualTestContext| {
            let panel = cx.debug_bounds(view).expect("the notebook is drawn");
            let first = cell(cx, 1, "code").expect("Tab goes to it from anywhere");
            [panel, first].map(|bounds| f32::from(bounds.top()).round())
        };
        let [panel, first] = tops(cx);
        wheel_over(&root, cx, view, -100.);
        assert_eq!(tops(cx), [panel, first - 100.], "the notebook alone");
        wheel_over(&root, cx, view, 100.);
        assert_eq!(tops(cx), [panel, first]);
        wheel_over(&root, cx, view, -100_000.);
        let [at, last] = tops(cx);
        assert_eq!(at, panel, "the notebook alone, to its end");
        assert!(last < first - 100.);
        // A mouse's turns by lines, which are as high as gpui takes them to be.
        wheel_over(&root, cx, view, 2.);
        let position = cx.debug_bounds(view).expect("the notebook is drawn").center();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(point(0., -3.)),
            ..Default::default()
        });
        redraw(&root, cx);
        assert_eq!(tops(cx), [panel, last], "the notebook alone, the last of it");
        wheel_over(&root, cx, view, -100.);
        let [at, last] = tops(cx);
        assert!(at < panel, "from its end on, the panel");
        wheel_over(&root, cx, view, 100.);
        assert_eq!(tops(cx), [at, last + 100.], "the notebook alone, from its end up too");
    }

    // Claude goes on writing the notebook read in the panel, or its working server connects again.
    #[test]
    fn a_notebook_read_again_is_where_it_was_scrolled_to() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.ipynb", &runs(30, 3));
        wheel_over(&root, cx, "panel-file-view", -1500.);
        let seen = |cx: &mut VisualTestContext| {
            let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
            (1..=30)
                .filter_map(|n| Some((n, cell(cx, n, "code")?)))
                .filter(|(_, cell)| view.intersects(cell))
                .collect::<Vec<_>>()
        };
        let before = seen(cx);
        assert!(before[0].0 > 5, "{before:?}");
        read_in_panel(&root, cx, "a.ipynb", &runs(31, 3));
        assert_eq!(seen(cx), before);
        root.update(cx, |root, cx| root.open_file("b.ipynb".into(), cx));
        read_in_panel(&root, cx, "b.ipynb", &runs(30, 3));
        assert_eq!(seen(cx)[0].0, 1, "another starts from its top");
    }

    // Claude runs it again: each figure is drawn anew, as large as it was. How large is known only once it is decoded.
    #[test]
    fn a_notebook_read_again_with_its_pictures_drawn_anew_is_where_it_was_scrolled_to() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let run = |width| {
            let data = json!({"image/bmp": base64_encode(&bmp(width, 420))});
            let picture = json!({"output_type": "display_data", "metadata": {}, "data": data});
            let mut cells = vec![code(None, "x", printed("1\n2\n3\n")); 60];
            cells.extend([1, 2].map(|_| code(None, "", picture.clone())));
            cells.push(json!({"cell_type": "code", "metadata": {}, "source": "x", "outputs": []}));
            cells_of(&cells)
        };
        // Its last code is drawn from anywhere, for Tab to come to it.
        let last = |cx: &mut VisualTestContext| f32::from(cell(cx, 63, "code").expect("it is drawn").top());
        read_in_panel(&root, cx, "a.ipynb", &run(20));
        for by in [-1_000_000., -1_000_000., 300.] {
            wheel_over(&root, cx, "panel-file-view", by);
            settle(&root, cx);
        }
        let before = last(cx);
        read_in_panel(&root, cx, "a.ipynb", &run(24));
        settle(&root, cx);
        assert!(drawn(cx, "notebook-output 62.1 picture"), "it is decoded");
        let now = last(cx);
        assert!((now - before).abs() < 1., "{now} from {before}");
    }

    // Claude adds a cell over what is read, and another writes more than it did.
    #[test]
    fn what_is_read_of_a_notebook_stays_as_it_is_as_the_file_is_read_again() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let wide: String = (100..200).map(|word| format!("w{word} ")).collect();
        let mut cells: Vec<_> = (1..=40)
            .map(|n| code(Some(n), &wide, printed(&format!("r{n}\n{wide}\n"))))
            .collect();
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&cells));
        wheel_over(&root, cx, "panel-file-view", -2000.);
        let result = |cx: &mut VisualTestContext, at: usize, n: usize| {
            cx.debug_bounds(format!("notebook-output {at}.1 text: r{n}").leak())
        };
        let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
        let n = (1..=40)
            .find(|&n| {
                result(cx, n, n).is_some_and(|result| {
                    result.top() > view.top() + px(80.) && result.bottom() < view.bottom() - px(20.)
                })
            })
            .expect("a result is seen");
        assert!(n > 5, "{n}");
        let before = result(cx, n, n).expect("it is seen");
        // On the code over the result, and on its second line.
        let lines = [-36., 36.].map(|down| point(before.left() + px(200.), before.top() + px(down)));
        let words = |cx: &mut VisualTestContext| {
            lines.map(|at| {
                // One of the two is not on a space.
                let word = [0., 10.].into_iter().find_map(|right| {
                    clicks(&root, cx, at + point(px(right), px(0.)), 2);
                    copied(cx).filter(|word| word.starts_with('w'))
                });
                word.expect("a word")
            })
        };
        let first = words(cx);
        for position in lines {
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(-600.), px(0.))),
                ..Default::default()
            });
            redraw(&root, cx);
        }
        let across = words(cx);
        for (word, first) in across.iter().zip(&first) {
            assert!(word > first, "{across:?} after {first}");
        }

        cells[2] = code(Some(3), &wide, printed(&"1\n".repeat(20)));
        cells.insert(0, markdown("足したセル"));
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&cells));
        let now = result(cx, n + 1, n).expect("it is seen still");
        assert!(
            (f32::from(now.top()) - f32::from(before.top())).abs() < 1.,
            "{now:?} from {before:?}"
        );
        assert_eq!(words(cx), across);
    }

    // The lines of each cell are wrapped again in the new width, over what is seen too.
    #[test]
    fn what_is_seen_of_a_notebook_stays_in_view_as_the_window_gets_narrower() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (root, cx) = notebook_open(&mut app, &hub, || {
            let cells: Vec<_> = (1..=40).map(|_| markdown(&"段落の文。".repeat(100))).collect();
            reads_text(notebook::read, &cells_of(&cells))
        });
        wheel_over(&root, cx, "file-viewer-stage", -2000.);
        let at_top = |cx: &mut VisualTestContext| {
            let top = cx.debug_bounds("notebook").expect("the notebook is drawn").top();
            (1..=40)
                .find(|&n| cell(cx, n, "markdown").is_some_and(|cell| cell.top() <= top && cell.bottom() > top))
                .expect("a cell is at the top")
        };
        let before = at_top(cx);
        assert!(before > 3, "{before}");
        for width in [700., 500., 1400.] {
            cx.simulate_resize(size(px(width), px(900.)));
            settle(&root, cx);
            assert_eq!(at_top(cx), before, "{width}");
        }
        // Higher, it has more of them.
        cx.simulate_resize(size(px(1400.), px(3000.)));
        settle(&root, cx);
        let notebook = cx.debug_bounds("notebook").expect("the notebook is drawn");
        let drawn: Vec<_> = (1..=40).filter_map(|n| cell(cx, n, "markdown")).collect();
        assert!(
            drawn
                .last()
                .is_some_and(|last| last.bottom() + px(20.) >= notebook.bottom()),
            "{drawn:?} in {notebook:?}"
        );
    }

    // Conditions 2 and 3.
    #[test]
    fn a_picture_is_drawn_by_what_it_is_as_large_as_is_asked_and_said_not_to_be_where_it_is_not() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let picture = |mime: &str, data: &str, metadata: serde_json::Value| {
            let data = json!({(mime): data});
            let output = json!({"output_type": "display_data", "metadata": {(mime): metadata}, "data": data});
            code(None, "", output)
        };
        let small = base64_encode(&bmp(80, 40));
        // Attached to a cell, it is in base64 whatever it is, which may be wrapped.
        let svg =
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="90" height="60"><rect width="9" height="9"/></svg>"#;
        let mut svg = base64_encode(svg);
        svg.insert(76, '\n');
        let attached = json!({
            "cell_type": "markdown", "metadata": {}, "source": "![a](attachment:a.svg)",
            "attachments": {"a.svg": {"image/svg+xml": svg}},
        });
        // All of its two frames are decoded at once, each 16,000px square whatever is drawn in it.
        let webp = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x02\0\0\0\x7f\x3e\0\x7f\x3e\0ANMF\0\0\0\0ANMF\0\0\0\0";
        let cells = cells_of(&[
            picture("image/png", &small, json!({})),
            picture("image/bmp", &small, json!({"width": 100})),
            picture("image/bmp", &base64_encode(&bmp(20_000, 1)), json!({})),
            picture("image/png", "AAAA", json!({})),
            attached,
            picture("image/webp", &base64_encode(webp), json!({})),
        ]);
        read_in_panel(&root, cx, "a.ipynb", &cells);
        for (part, height) in [
            ("notebook-output 1.1 picture", 40.),
            ("notebook-output 2.1 picture", 50.),
            ("notebook-output 5.1 picture", 60.),
        ] {
            let drawn = cx.debug_bounds(part).unwrap_or_else(|| panic!("{part} is drawn"));
            assert!((f32::from(drawn.size.height) - height).abs() < 1., "{part}: {drawn:?}");
        }
        for part in [
            "notebook-output 3.1 said: 画像が大きすぎるので、表示できません。",
            "notebook-output 6.1 said: 画像が大きすぎるので、表示できません。",
        ] {
            assert!(drawn(cx, part), "{part}");
        }
        assert!(drawn(cx, "notebook-output 4.1 said: 画像を表示できませんでした。"));
    }

    // How large it is may be known only once it is decoded, over what is read by then.
    #[test]
    fn a_picture_that_comes_over_what_is_seen_leaves_it_where_it_is() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let picture = json!({"image/bmp": base64_encode(&bmp(20, 900))});
        let picture = json!({"output_type": "display_data", "metadata": {}, "data": picture});
        let cells: Vec<_> = (1..=60)
            .map(|n| match n {
                52 => code(None, "", picture.clone()),
                _ => code(None, "x", printed("1\n2\n3\n")),
            })
            .collect();
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&cells));
        wheel_over(&root, cx, "panel-file-view", -1_000_000.);
        settle(&root, cx);
        let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
        let last = cx.debug_bounds("notebook-output 60.1 text: 1").expect("it is drawn");
        assert!(last.bottom() <= view.bottom(), "still at the end: {last:?} in {view:?}");
        wheel_over(&root, cx, "panel-file-view", 1000.);
        let shown = cx.debug_bounds("notebook-output 52.1 picture").expect("it is drawn");
        assert!((f32::from(shown.size.height) - 900.).abs() < 1., "{shown:?}");
    }

    #[test]
    fn a_picture_at_the_end_of_a_notebook_scrolled_to_is_seen_whole_once_it_is_decoded() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let picture = json!({"image/bmp": base64_encode(&bmp(20, 300))});
        let picture = json!({"output_type": "display_data", "metadata": {}, "data": picture});
        let mut cells = vec![code(None, "x", printed("1\n2\n3\n")); 60];
        cells.push(code(None, "", picture));
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&cells));
        wheel_over(&root, cx, "panel-file-view", -1_000_000.);
        settle(&root, cx);
        let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
        let shown = cx.debug_bounds("notebook-output 61.1 picture").expect("it is drawn");
        assert!((f32::from(shown.size.height) - 300.).abs() < 1., "{shown:?}");
        assert!(shown.bottom() <= view.bottom(), "{shown:?} in {view:?}");
    }

    // What is in it is put on the pixels of the screen, and its end is a little further by that alone. Of its pictures one
    // is lower than the room kept for it, and one is higher.
    #[test]
    fn a_notebook_scrolled_to_within_a_pixel_of_its_end_stays_at_it_as_its_pictures_come_in() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let picture = |height| {
            let data = json!({"image/bmp": base64_encode(&bmp(20, height))});
            json!({"output_type": "display_data", "metadata": {}, "data": data})
        };
        let mut cells = vec![code(None, "x", printed("1\n2\n3\n")); 60];
        cells.extend([code(None, "", picture(40)), code(None, "", picture(300))]);
        cells.push(json!({"cell_type": "code", "metadata": {}, "source": "x", "outputs": []}));
        // Its last code is drawn from anywhere, for Tab to come to it.
        let under = |cx: &mut VisualTestContext| {
            let view = cx.debug_bounds("panel-file-view").expect("the notebook is drawn");
            f32::from(cell(cx, 63, "code").expect("it is drawn").bottom() - view.bottom())
        };
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&cells));
        wheel_over(&root, cx, "panel-file-view", -1_000_000.);
        settle(&root, cx);
        wheel_over(&root, cx, "panel-file-view", -1_000_000.);
        let end = under(cx);
        read_in_panel(&root, cx, "b.ipynb", &cells_of(&cells));
        settle(&root, cx);
        let by = under(cx) - end;
        assert!(by > 3000., "too far for its pictures to be decoded: {by}");
        wheel_over(&root, cx, "panel-file-view", 0.5 - by);
        settle(&root, cx);
        let now = under(cx);
        assert!((now - end).abs() < 1., "{now} and not {end}");
    }

    // Condition 3.
    #[test]
    fn what_an_error_wrote_is_on_a_red_ground() {
        let hub = hub(&[("a.ipynb", "{}")]);
        let mut app = TestAppContext::single();
        let (_root, cx) = notebook_open(&mut app, &hub, || reads_text(notebook::read, &some_cells()));
        let mut ground = |part: &'static str| {
            let part = cx.debug_bounds(part).expect("it is drawn");
            let on = (painted_boxes(cx).into_iter()).find(|b| {
                (b.bounds.left() - part.left()).abs() < px(1.)
                    && (b.bounds.top() - part.top()).abs() < px(1.)
                    && (b.bounds.size.height - part.size.height).abs() < px(1.)
                    && b.ground & 0xff != 0
            });
            on.map(|on| on.ground)
        };
        assert_eq!(ground("notebook-output 2.1 text: a  b"), None);
        let red = ground("notebook-output 4.1 error: ZeroDivisionError: division by zero").expect("a ground");
        let [r, g, b, _] = red.to_be_bytes();
        assert!(r > 0xc0 && g < 0x80 && b < 0x80, "{red:08x}");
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

    // Conditions 1 and 5.
    #[test]
    fn a_mermaid_file_opens_as_its_diagram_which_is_zoomed_and_saved_as_a_picture() {
        let hub = hub(&[("a.mmd", FLOW)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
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

        click(&root, cx, "diagram-save");
        let said = picked(&root, cx);
        assert!(drawn(cx, format!("file-viewer-outcome {said}").leak()));

        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "file-viewer-text"));
        assert!(!drawn(cx, "diagram-stage"));
        click(&root, cx, "file-source-0");
        assert!(drawn(cx, "diagram-drawn"));
    }

    /// The person picks where the picture is saved that a button was pressed to save: what is to be said of it then.
    fn picked(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        // One for each: the tests go on beside each other.
        static PICKED: AtomicUsize = AtomicUsize::new(0);
        let number = PICKED.fetch_add(1, Ordering::Relaxed);
        let file = std::env::temp_dir().join(format!("gasho-diagram-{}-{number}.png", std::process::id()));
        cx.simulate_new_path_selection(|_| Some(file.clone()));
        redraw(root, cx);
        let bytes = std::fs::read(&file).expect("it is saved");
        let _ = std::fs::remove_file(&file);
        let picture = Pixmap::decode_png(&bytes).expect("a PNG");
        // The diagram's shapes are near both of its sides.
        let across = picture.width() as usize;
        let ground = picture.pixels()[0];
        for side in [0..across / 4, across * 3 / 4..across] {
            let mut rows = picture.pixels().chunks(across);
            assert!(rows.any(|row| row[side.clone()].iter().any(|pixel| *pixel != ground)));
        }
        format!("保存しました: {}", file.display())
    }

    #[test]
    fn a_mermaid_in_the_file_panel_is_its_diagram_and_opens_over_the_window() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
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

    #[test]
    fn a_mermaid_in_a_cell_of_a_notebook_is_its_diagram() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        read_in_panel(&root, cx, "a.ipynb", &cells_of(&[markdown(&fenced(FLOW))]));
        settle(&root, cx);
        assert!(drawn(cx, "notebook"));
        assert!(drawn(cx, "diagram-picture"));
    }

    // The tools of a diagram say what they do where they can be seen: also over the Viewer, which hides the tooltips of
    // what lies under it.
    #[test]
    fn the_tools_of_a_diagram_in_the_viewer_say_what_they_do() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        let says = |cx: &mut VisualTestContext, part| tooltip::said_over(cx, part).map(|(said, _)| said);
        replied(&root, cx, &fenced(FLOW));
        assert_eq!(says(cx, "diagram-large").as_deref(), Some("ウィンドウ全体で見る"));

        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(says(cx, "diagram-fit").as_deref(), Some("図の全体が収まる大きさに戻す"));
        close(&root, cx);

        // Those of a diagram in a Markdown's file there too.
        READER.set(Some(|| reads_text(super::super::formats::text, &fenced(FLOW))));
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
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        assert!(drawn(cx, "diagram-picture"));
        assert!(!drawn(cx, "code-copy"));
        click(&root, cx, "diagram-source-1");
        assert!(drawn(cx, "code-copy"), "its text, as any block of code");
        assert!(!drawn(cx, "diagram-picture"));
        click(&root, cx, "diagram-source-0");
        assert!(drawn(cx, "diagram-picture"));

        click(&root, cx, "diagram-save");
        let said = picked(&root, cx);
        assert_eq!(notice(&root, cx), Some(said));

        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "file-viewer"));
        assert!(drawn(cx, "diagram-stage"));
        assert!(drawn(cx, "file-source-1"), "its text is there too");
        assert!(!drawn(cx, "file-viewer-save"), "it is no file");
        click(&root, cx, "file-source-1");
        assert!(drawn(cx, "file-viewer-text"));
        assert!(
            !root.read_with(cx, |root, cx| root.dock.read(cx).files.source),
            "files are shown as they were"
        );
        close(&root, cx);
        root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.source = true));
        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "diagram-stage"), "it is the diagram that was pressed");
        assert!(root.read_with(cx, |root, cx| root.dock.read(cx).files.source));
        close(&root, cx);
        root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.source = false));

        // The same text elsewhere is shown as it was.
        let twice = format!("{}\n\n{}", fenced(FLOW), fenced(FLOW));
        replied(&root, cx, &twice);
        assert!(!drawn(cx, "code-copy"));
        click(&root, cx, "diagram-source-1");
        assert!(drawn(cx, "code-copy") && drawn(cx, "diagram-picture"));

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
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, PIE));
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
        sent(&root, cx, "/repo/a.mmd");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-only-text 図にできませんでした。テキストで表示しています。"
        ));
        assert!(drawn(cx, "file-viewer-text"), "in the Viewer too");
    }

    /// Higher than its text.
    const TALL: &str = "flowchart TD\n  A --> B --> C --> D --> E --> F --> G --> H\n";

    /// Claude says `text`, and the person `before` and `after` it, each on a line of its own.
    fn said_around(root: &Entity<Root>, cx: &mut VisualTestContext, before: usize, text: &str, after: usize) {
        let entry = |value: serde_json::Value| -> TranscriptEntry { serde_json::from_value(value).expect("an entry") };
        let said = |i: usize| {
            entry(
                json!({"uuid": format!("u{i}"), "role": "user", "blocks": [{"type": "text", "text": format!("{i} 行目")}]}),
            )
        };
        let reply = json!({"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": text}]});
        root.update(cx, |root, _| {
            let detail = root.detail_mut().expect("the session is open");
            let before = (0..before).map(said).chain(std::iter::once(entry(reply)));
            let mut transcript = detail.transcript_mut();
            transcript.entries = before.chain((100..100 + after).map(said)).collect();
            transcript.revision += 1;
        });
    }

    /// The conversation is drawn once, and what it asks for as it is drawn does not come yet.
    fn draw_once(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Root)) {
        root.update(cx, |root, cx| {
            change(root);
            root.redraw_conversation(cx);
            cx.notify();
        });
    }

    #[test]
    fn the_conversation_stays_at_its_end_as_a_diagram_in_it_is_drawn() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        said_around(&root, cx, 60, &fenced(TALL), 0);
        draw_once(&root, cx, |root| root.detail_mut().unwrap().scroll_to_bottom());
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-picture"));
        root.read_with(cx, |root, _| {
            let scroll = &root.detail_ref().unwrap().scroll;
            assert!(scroll.max_offset().y > px(500.));
            assert_eq!(-scroll.offset().y, scroll.max_offset().y);
        });
    }

    #[test]
    fn what_is_read_of_the_conversation_stays_in_place_as_a_diagram_above_it_is_drawn() {
        const ROW: usize = 30;
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        said_around(&root, cx, 0, &fenced(TALL), 60);
        redraw(&root, cx);
        let top = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let scroll = &root.detail_ref().unwrap().scroll;
                scroll.bounds_for_item(ROW).expect("a row").top() + scroll.offset().y
            })
        };
        draw_once(&root, cx, |root| {
            let detail = root.detail_mut().unwrap();
            let row = detail.scroll.bounds_for_item(ROW).expect("a row").top();
            let to = detail.scroll.bounds().top() - row;
            detail.scroll.set_offset(point(px(0.), to));
        });
        // Its text again, until it is read.
        draw_once(&root, cx, |root| {
            root.detail_mut().unwrap().file_viewing.fences.forget();
        });
        assert!(!drawn(cx, "diagram-picture"));
        let before = top(cx);
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-picture"));
        assert!((top(cx) - before).abs() < px(1.), "{:?} from {before:?}", top(cx));
    }

    /// How far what is seen of what `scroll` scrolls is from its end.
    fn from_end(scroll: &ScrollHandle) -> Pixels {
        scroll.max_offset().y + scroll.offset().y
    }

    // A reply is one row: what is under its diagram is read as what is in the rows after it. So it is in a Markdown.
    #[test]
    fn what_is_read_under_a_diagram_of_the_same_text_stays_in_place_as_it_is_drawn() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        let text = format!("{}{}", fenced(TALL), "\n\n続きです。".repeat(80));
        let conversation = |root: &Root| root.detail_ref().unwrap().scroll.clone();
        let viewer = |root: &Root| match &root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap().stage {
            Stage::Text(pane) => pane.scroll.clone(),
            _ => panic!("a text is open"),
        };
        let stays = |cx: &mut VisualTestContext, scroll: ScrollHandle| {
            redraw(&root, cx);
            assert!(drawn(cx, "diagram-picture"));
            draw_once(&root, cx, |_| {
                scroll.set_offset(point(px(0.), -scroll.max_offset().y + px(400.)))
            });
            // Its text again, until it is read.
            draw_once(&root, cx, |root| {
                root.detail_mut().unwrap().file_viewing.fences.forget();
            });
            assert!(!drawn(cx, "diagram-picture"));
            draw_once(&root, cx, |_| {
                scroll.set_offset(point(px(0.), -scroll.max_offset().y + px(400.)))
            });
            redraw(&root, cx);
            assert!(drawn(cx, "diagram-picture"));
            assert!((from_end(&scroll) - px(400.)).abs() < px(1.), "{:?}", from_end(&scroll));
        };
        said_around(&root, cx, 0, &text, 0);
        let scroll = root.read_with(cx, |root, _| conversation(root));
        stays(cx, scroll);

        said_around(&root, cx, 0, "図はありません。", 0);
        read_in_panel(&root, cx, "a.md", &text);
        let scroll = root.read_with(cx, |root, cx| root.dock.read(cx).files.scroll.clone());
        stays(cx, scroll);

        read_in_panel(&root, cx, "a.txt", "a");
        READER.set(Some(|| {
            let text = format!("{}{}", fenced(TALL), "\n\n続きです。".repeat(80));
            reads_text(super::super::formats::text, &text)
        }));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| reads_text(mermaid::read, TALL)));
        root.update(cx, |root, _| {
            root.detail_mut().unwrap().file_viewing.fences.forget();
        });
        let scroll = root.read_with(cx, |root, _| viewer(root));
        stays(cx, scroll);
    }

    /// The panel has read its file again, as each of `texts`, and is drawn as the last one.
    fn read_again(root: &Entity<Root>, cx: &mut VisualTestContext, texts: &[&str]) {
        root.update(cx, |root, cx| {
            for text in texts {
                let file = json!({"path": "a.md", "size": text.len(), "mtime": 2, "text": text, "writable": true});
                root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            }
            cx.notify();
        });
    }

    /// A Markdown with `text` in it, and enough above and under it to scroll.
    fn around(text: &str) -> String {
        let (above, under) = ("前置きです。\n\n".repeat(10), "\n\n続きです。".repeat(80));
        format!("{above}{text}{under}")
    }

    // The one before it is there until it is read, all of it above what is seen or not.
    #[test]
    fn what_is_read_in_the_panel_stays_in_place_as_a_diagram_above_it_is_written_again() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        const KEY: &str = "dock-file-a.md-0";
        let text = |code: &str| around(&fenced(code));
        for is_seen in [false, true] {
            READER.set(Some(|| reads_text(mermaid::read, TALL)));
            root.update(cx, |root, _| {
                root.detail_mut().unwrap().file_viewing.fences.forget();
            });
            read_in_panel(&root, cx, "a.md", &text(TALL));
            let scroll = root.read_with(cx, |root, cx| root.dock.read(cx).files.scroll.clone());
            draw_once(&root, cx, |_| scroll.set_offset(Point::default()));
            let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
            let to = if is_seen {
                scroll.bounds().top() + px(40.) - picture.bottom()
            } else {
                px(400.) - scroll.max_offset().y
            };
            draw_once(&root, cx, |_| scroll.set_offset(point(px(0.), to)));
            let at = from_end(&scroll);
            let stays = || (from_end(&scroll) - at).abs() < px(1.);

            READER.set(Some(|| reads_text(mermaid::read, FLOW)));
            read_again(&root, cx, &[&text(FLOW)]);
            let before = cx.debug_bounds("diagram-picture").expect("the one before it is drawn");
            assert_eq!(before.size, picture.size);
            assert!(stays(), "{is_seen}: {:?} from {at:?}", from_end(&scroll));
            // Its text may be asked for meanwhile.
            for source in [true, false] {
                draw_once(&root, cx, |root| {
                    let fences = &mut root.detail_mut().unwrap().file_viewing.fences;
                    fences.show_at(KEY, FLOW.trim_end(), source);
                });
                assert_ne!(drawn(cx, "diagram-picture"), source);
                assert!(stays(), "{is_seen}: {source}: {:?} from {at:?}", from_end(&scroll));
            }
            redraw(&root, cx);
            let after = cx.debug_bounds("diagram-picture").expect("it is drawn");
            assert!(after.size.height < picture.size.height / 2., "{after:?}");
            assert!(stays(), "{is_seen}: {:?} from {at:?}", from_end(&scroll));

            // Written twice before the window is drawn again, it is still the one drawn last.
            let [once, twice] = ["C", "D"].map(|to| text(&format!("flowchart LR\n  A --> {to}{is_seen}\n")));
            read_again(&root, cx, &[&once, &twice]);
            let before = cx.debug_bounds("diagram-picture").expect("the one before it is drawn");
            assert_eq!(before.size, after.size);
            assert!(stays(), "{is_seen}: {:?} from {at:?}", from_end(&scroll));

            // So it is as only its line breaks are, and with something more above it, which it is another block after.
            let more = format!("前書きです。\n\n{}", text("flowchart LR\n  A --> E\n"));
            for again in [twice.replace('\n', "\r\n"), more] {
                read_again(&root, cx, &[&again]);
                let before = cx.debug_bounds("diagram-picture").expect("the one before it is drawn");
                assert_eq!(before.size, after.size, "{again}");
            }
        }
    }

    #[test]
    fn a_diagram_written_again_in_the_panel_is_there_until_the_one_in_its_place_is_painted() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        read_in_panel(&root, cx, "a.md", &fenced(TALL));
        READER.set(Some(|| reads_text(mermaid::read, FLOW)));
        read_again(&root, cx, &[&fenced(FLOW)]);
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-painted"));
        // What it says is known by now.
        read_again(&root, cx, &[&fenced(TALL)]);
        assert!(drawn(cx, "diagram-painted-before"));
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-painted") && !drawn(cx, "diagram-painted-before"));
        // The same one is another block after something more.
        read_again(&root, cx, &[&format!("前書きです。\n\n{}", fenced(TALL))]);
        assert!(drawn(cx, "diagram-painted"));
    }

    #[test]
    fn a_diagram_shown_as_its_text_in_the_panel_stays_so_as_the_file_is_written_again() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        read_in_panel(&root, cx, "a.md", &fenced(FLOW));
        click(&root, cx, "diagram-source-1");
        let is_text = |cx: &mut VisualTestContext| drawn(cx, "diagram-source-0") && !drawn(cx, "diagram-picture");
        assert!(is_text(cx));
        let more = format!("前書きです。\n\n{}", fenced(FLOW));
        for text in [&more, &fenced("flowchart LR\n  A --> E\n")] {
            read_again(&root, cx, &[text]);
            assert!(is_text(cx), "{text}");
            redraw(&root, cx);
            assert!(is_text(cx), "{text}");
        }
        // One of the same text in another file is another.
        read_in_panel(&root, cx, "b.md", &fenced("flowchart LR\n  A --> E\n"));
        assert!(drawn(cx, "diagram-picture"));
    }

    // The end of the diagram was under what is seen, and that of the text is not.
    #[test]
    fn the_text_that_takes_the_place_of_a_diagram_in_the_panel_is_in_view() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        // Lower than the diagram.
        cx.simulate_resize(size(px(1400.), px(500.)));
        let text = |code: &str| around(&fenced(code));
        read_in_panel(&root, cx, "a.md", &text(TALL));
        let scroll = root.read_with(cx, |root, cx| root.dock.read(cx).files.scroll.clone());
        let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
        draw_once(&root, cx, |_| {
            scroll.set_offset(point(px(0.), scroll.bounds().top() - px(10.) - picture.top()))
        });
        let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
        let view = scroll.bounds();
        assert!(
            picture.top() < view.top() && picture.bottom() > view.bottom(),
            "{picture:?} in {view:?}"
        );
        // One as high is where it was.
        let at = scroll.offset().y;
        read_again(&root, cx, &[&text(&format!("{TALL}  %% 追記\n"))]);
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-picture"));
        assert!(
            (scroll.offset().y - at).abs() < px(1.),
            "{:?} from {at:?}",
            scroll.offset()
        );

        READER.set(Some(|| reads_text(mermaid::read, PIE)));
        read_again(&root, cx, &[&text(PIE)]);
        redraw(&root, cx);
        let why = cx.debug_bounds(NO_PIE).expect("it is its text");
        assert!(
            why.top() > view.top() - px(1.) && why.bottom() < view.bottom() - px(60.),
            "{why:?} in {view:?}"
        );
    }

    // Nothing of the Markdown is drawn meanwhile.
    #[test]
    fn what_is_read_in_the_viewer_stays_in_place_as_a_diagram_above_it_is_read_under_another() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            let text = format!("{}{}", fenced(TALL), "\n\n続きです。".repeat(80));
            reads_text(super::super::formats::text, &text)
        });
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| reads_text(mermaid::read, TALL)));
        root.update(cx, |root, _| root.detail_mut().unwrap().file_viewing.fences.forget());
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-picture"));
        let scroll = root.read_with(cx, |root, _| {
            match &root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap().stage {
                Stage::Text(pane) => pane.scroll.clone(),
                _ => panic!("a text is open"),
            }
        });
        // Its text again, until it is read.
        let mut drawing = None;
        draw_once(&root, cx, |root| {
            drawing = root
                .detail_mut()
                .unwrap()
                .file_viewing
                .fences
                .forget_one(TALL.trim_end());
        });
        assert!(!drawn(cx, "diagram-picture"));
        draw_once(&root, cx, |_| {
            scroll.set_offset(point(px(0.), -scroll.max_offset().y + px(400.)))
        });
        assert!((from_end(&scroll) - px(400.)).abs() < px(1.), "{:?}", from_end(&scroll));
        root.update(cx, |root, cx| {
            root.open_diagram(drawing.expect("it was read"), "図".into(), cx);
            cx.notify();
        });
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-drawn") && !drawn(cx, "diagram-picture"));
        click(&root, cx, "file-source-1");
        click(&root, cx, "file-source-0");
        click(&root, cx, "file-viewer-close");
        assert!(drawn(cx, "diagram-picture"));
        assert!((from_end(&scroll) - px(400.)).abs() < px(1.), "{:?}", from_end(&scroll));
    }

    // None is written again there, though each is where another was.
    #[test]
    fn the_panel_scrolls_by_no_diagram_as_what_is_written_before_them_moves_them() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        let text = [&*fenced(TALL), &fenced(FLOW), &"続きです。\n\n".repeat(80)].join("\n\n");
        read_in_panel(&root, cx, "a.md", &text);
        assert!(drawn(cx, "diagram-picture"));
        let scroll = root.read_with(cx, |root, cx| root.dock.read(cx).files.scroll.clone());
        draw_once(&root, cx, |_| {
            scroll.set_offset(point(px(0.), -scroll.max_offset().y + px(400.)))
        });
        let (at, end) = (scroll.offset(), scroll.max_offset().y);
        // The second is as many blocks after the first.
        let text = format!("# 題\n\n段落です。\n\n段落です。\n\n{text}");
        read_again(&root, cx, &[&text]);
        redraw(&root, cx);
        let longer = scroll.max_offset().y;
        assert!(longer > end);
        assert_eq!(scroll.offset(), at);

        // Nor is one not read yet drawn as the one that was there, which is as high as a diagram may be.
        let new = fenced("flowchart LR\n  A --> C\n");
        read_again(
            &root,
            cx,
            &[&format!("段落です。\n\n段落です。\n\n段落です。\n\n{new}\n\n{text}")],
        );
        let by = scroll.max_offset().y - longer;
        assert!(by > px(0.) && by < px(480.), "{by:?}");
    }

    // The message box is over the end of what is seen of the conversation, and over that, the note that the working server
    // is offline.
    #[test]
    fn a_diagram_whose_text_goes_on_above_and_under_what_is_seen_is_in_view() {
        fn long() -> String {
            format!("{TALL}{}", "  %% 注\n".repeat(200))
        }
        READER.set(Some(|| reads_text(mermaid::read, &long())));
        for is_offline in [false, true] {
            let mut app = TestAppContext::single();
            let text = around(&fenced(&long()));
            let reply = json!([{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": text}]}]);
            let (root, cx) = session(&mut app, true, reply, json!([]));
            // The diagram and its tools are lower than what is seen of the conversation over both.
            cx.simulate_resize(size(px(1400.), px(1100.)));
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = serde_json::from_value(json!([{
                    "id": "m1", "name": "box", "connected": !is_offline,
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}]
                }]))
                .expect("a machine");
            });
            redraw(&root, cx);
            assert_eq!(drawn(cx, "offline-note"), is_offline);
            let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
            // Its text again, until it is read.
            draw_once(&root, cx, |root| {
                root.detail_mut().unwrap().file_viewing.fences.forget();
            });
            draw_once(&root, cx, |_| scroll.set_offset(point(px(0.), px(-2000.))));
            let (view, over) = (scroll.bounds(), cx.debug_bounds("composer-column").unwrap().top());
            let code = cx.debug_bounds("code-scroll").expect("its text is drawn");
            assert!(
                code.top() < view.top() && code.bottom() > view.bottom(),
                "{code:?} in {view:?}"
            );
            if is_offline {
                // Its end is behind the note.
                let to = scroll.offset().y + over + px(20.) - code.bottom();
                draw_once(&root, cx, |_| scroll.set_offset(point(px(0.), to)));
            }
            redraw(&root, cx);
            let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
            let tools = cx.debug_bounds("diagram-source-0").expect("the tools are drawn");
            assert!(picture.top() > view.top(), "{picture:?} in {view:?}");
            assert!(
                tools.bottom() < over,
                "{tools:?} behind what is over it from {over:?} on, offline: {is_offline}"
            );
        }
    }

    // It goes on above and under what is seen.
    #[test]
    fn the_text_of_a_diagram_stays_in_place_as_it_turns_out_to_be_none() {
        fn long() -> String {
            format!("{PIE}{}", "  %% 注\n".repeat(200))
        }
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, &long()));
        said_around(&root, cx, 0, &fenced(&long()), 0);
        redraw(&root, cx);
        assert!(drawn(cx, NO_PIE));
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        // Its text alone again, until it is read.
        draw_once(&root, cx, |root| {
            root.detail_mut().unwrap().file_viewing.fences.forget();
        });
        assert!(!drawn(cx, NO_PIE));
        draw_once(&root, cx, |_| {
            scroll.set_offset(point(px(0.), -scroll.max_offset().y + px(2000.)))
        });
        redraw(&root, cx);
        assert!(drawn(cx, NO_PIE));
        assert!(
            (from_end(&scroll) - px(2000.)).abs() < px(1.),
            "{:?}",
            from_end(&scroll)
        );
    }

    // The conversation is by the panel, which has its own.
    #[test]
    fn the_conversation_stays_where_it_is_as_a_diagram_of_the_panel_is_drawn() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        said_around(&root, cx, 60, "図はありません。", 0);
        read_in_panel(&root, cx, "a.txt", "a");
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        draw_once(&root, cx, |_| {
            scroll.set_offset(point(px(0.), -scroll.max_offset().y + px(60.)))
        });
        redraw(&root, cx);
        assert_eq!(from_end(&scroll), px(60.));
        read_in_panel(&root, cx, "a.md", &fenced(FLOW));
        assert!(drawn(cx, "diagram-picture"));
        assert_eq!(from_end(&scroll), px(60.));
    }

    // Where it glides to is known as it begins to, before the diagram takes the place of its text.
    #[test]
    fn the_conversation_glides_to_what_was_asked_for_also_as_a_diagram_above_it_is_drawn() {
        const ROW: usize = 30;
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        said_around(&root, cx, 0, &fenced(TALL), 60);
        redraw(&root, cx);
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        for to_end in [false, true] {
            // Its text again, until it is read.
            draw_once(&root, cx, |root| {
                root.detail_mut().unwrap().file_viewing.fences.forget();
                scroll.set_offset(point(px(0.), px(0.)));
            });
            assert!(!drawn(cx, "diagram-picture"));
            let now = cx.executor().now();
            draw_once(&root, cx, |root| {
                let detail = root.detail_mut().unwrap();
                if to_end {
                    detail.glide_to_end(now, false);
                } else {
                    detail.scroll_to_sent(ROW, px(0.), now, false);
                }
            });
            cx.executor().advance_clock(Duration::from_millis(200));
            redraw(&root, cx);
            assert!(drawn(cx, "diagram-picture"));
            assert!(root.read_with(cx, |root, _| root.detail_ref().unwrap().glide.get().is_some()));
            for _ in 0..3 {
                cx.executor().advance_clock(Duration::from_millis(400));
                redraw(&root, cx);
            }
            let from = if to_end {
                from_end(&scroll)
            } else {
                let row = scroll.bounds_for_item(ROW).expect("a row").top() + scroll.offset().y;
                row - scroll.bounds().top() - px(16.)
            };
            assert!(from.abs() < px(1.), "to the end: {to_end}: {from:?} from it");
        }
    }

    /// One whose text is much higher than it is as it is drawn.
    fn many() -> String {
        let arrows: String = (0..60).map(|i| format!("  A --> B{i}\n")).collect();
        format!("flowchart LR\n{arrows}")
    }

    // The conversation gets shorter than where it was scrolled to.
    #[test]
    fn the_conversation_glides_on_as_a_diagram_lower_than_its_text_is_drawn_at_its_end() {
        const ROW: usize = 5;
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, &many()));
        // There is room to see where the text begins.
        cx.simulate_resize(size(px(1400.), px(1800.)));
        said_around(&root, cx, 60, &fenced(&many()), 0);
        redraw(&root, cx);
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        // Its text again, until it is read.
        for _ in 0..2 {
            draw_once(&root, cx, |root| {
                let detail = root.detail_mut().unwrap();
                detail.file_viewing.fences.forget();
                detail.scroll_to_bottom();
            });
        }
        assert!(!drawn(cx, "diagram-picture"));
        let high = scroll.max_offset().y;
        let now = cx.executor().now();
        draw_once(&root, cx, |root| {
            root.detail_mut().unwrap().scroll_to_sent(ROW, px(0.), now, false);
        });
        cx.executor().advance_clock(Duration::from_millis(50));
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-picture"));
        assert!(
            scroll.max_offset().y < high - px(300.),
            "{:?} of {high:?}",
            scroll.max_offset().y
        );
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_millis(400));
            redraw(&root, cx);
        }
        let row = scroll.bounds_for_item(ROW).expect("a row").top() + scroll.offset().y;
        let from = row - scroll.bounds().top() - px(16.);
        assert!(from.abs() < px(1.), "{from:?} from it");
    }

    // As the person sends a message meanwhile, which is at the end.
    #[test]
    fn the_conversation_stops_where_something_else_scrolled_it_also_as_a_diagram_in_it_is_drawn() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        said_around(&root, cx, 0, &fenced(TALL), 60);
        redraw(&root, cx);
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        draw_once(&root, cx, |_| scroll.set_offset(point(px(0.), px(0.))));
        let now = cx.executor().now();
        draw_once(&root, cx, |root| {
            root.detail_mut().unwrap().scroll_to_sent(30, px(0.), now, false);
        });
        cx.executor().advance_clock(Duration::from_millis(200));
        draw_once(&root, cx, |root| {
            let detail = root.detail_mut().unwrap();
            let to = detail.glide.get().expect("it glides").to();
            assert!(-to < detail.scroll.max_offset().y - px(100.), "{to:?}");
            // Its text again, until it is read.
            detail.file_viewing.fences.forget();
            detail.scroll_to_bottom();
        });
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_millis(400));
            redraw(&root, cx);
        }
        assert!(from_end(&scroll).abs() < px(1.), "{:?}", from_end(&scroll));
    }

    // Its text may be much higher than it is: the diagram asked for went out of view above.
    #[test]
    fn a_diagram_shown_again_from_under_its_text_is_in_view() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, &many()));
        said_around(&root, cx, 0, &fenced(&many()), 60);
        redraw(&root, cx);
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        draw_once(&root, cx, |_| scroll.set_offset(point(px(0.), px(0.))));
        click(&root, cx, "diagram-source-1");
        let tools = cx.debug_bounds("diagram-source-0").expect("the tools are drawn").top();
        let middle = scroll.bounds().center().y;
        draw_once(&root, cx, |_| {
            scroll.set_offset(scroll.offset() - point(px(0.), tools - middle))
        });
        redraw(&root, cx);
        let before = cx.debug_bounds("diagram-source-0").expect("the tools are drawn").top();
        assert!((before - middle).abs() < px(1.), "{before:?} at {middle:?}");
        click(&root, cx, "diagram-source-0");
        let after = cx.debug_bounds("diagram-source-0").expect("the tools are drawn").top();
        assert!((after - before).abs() < px(1.), "{after:?} from {before:?}");
        let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
        assert!(picture.bottom() > scroll.bounds().top(), "{picture:?}");
    }

    // As one in the conversation, those of a plan to approve and of a summary, which scroll in a box of their own.
    #[test]
    fn a_diagram_shown_again_in_a_box_of_its_own_is_in_view() {
        READER.set(Some(|| reads_text(mermaid::read, &many())));
        let lines: String = (0..60).map(|i| format!("\n\n{i} 行目")).collect();
        let text = fenced(&many()) + &lines;
        let plan = json!([{"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": text}]);
        let summary = json!([
            {"uuid": "s", "role": "user", "compaction": "summary", "blocks": [{"type": "text", "text": text}]}
        ]);
        for (entries, requests, selector) in [(json!([]), plan, "plan-0"), (summary, json!([]), "compaction-summary")] {
            let mut app = TestAppContext::single();
            let (root, cx) = session(&mut app, true, entries, requests);
            if selector == "compaction-summary" {
                click(&root, cx, "compaction");
            }
            settle(&root, cx);
            let shown = cx.debug_bounds(selector).expect("the box is drawn");
            let to_middle = |cx: &mut VisualTestContext, part: &'static str| {
                let part = cx.debug_bounds(part).expect("it is drawn").center().y;
                cx.simulate_event(ScrollEvent {
                    position: shown.center(),
                    delta: ScrollDelta::Pixels(point(px(0.), shown.center().y - part)),
                    ..Default::default()
                });
                redraw(&root, cx);
            };
            to_middle(cx, "diagram-source-1");
            click(&root, cx, "diagram-source-1");
            assert!(!drawn(cx, "diagram-picture"), "{selector}");
            to_middle(cx, "diagram-source-0");
            let before = cx.debug_bounds("diagram-source-0").expect("the tools are drawn");
            assert!(
                (before.center().y - shown.center().y).abs() < px(1.),
                "{selector}: {before:?} in {shown:?}"
            );
            click(&root, cx, "diagram-source-0");
            let after = cx.debug_bounds("diagram-source-0").expect("the tools are drawn");
            assert!(
                (after.top() - before.top()).abs() < px(1.),
                "{selector}: {after:?} from {before:?}"
            );
            let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
            assert!(picture.bottom() > shown.top(), "{selector}: {picture:?} in {shown:?}");
        }
    }

    // The code, and the button that copies it, are drawn no more then, and get no key.
    #[test]
    fn the_keys_of_a_code_go_to_the_message_box_as_its_diagram_is_drawn() {
        READER.set(Some(|| reads_text(mermaid::read, FLOW)));
        let mut app = TestAppContext::single();
        let reply = json!([{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": fenced(FLOW)}]}]);
        let (root, cx) = session(&mut app, true, reply, json!([]));
        for part in ["code-scroll", "code-copy"] {
            // Its text again, until it is read.
            draw_once(&root, cx, |root| {
                root.detail_mut().unwrap().file_viewing.fences.forget();
            });
            assert!(!drawn(cx, "diagram-picture"));
            click(&root, cx, part);
            settle(&root, cx);
            assert!(drawn(cx, "diagram-picture"));
            assert_eq!(at(&root, cx), format!("input {INPUT}"), "from {part}");
        }
    }

    // Nor are what a diagram was shown and opened by, once the panel's file is written again with none there.
    #[test]
    fn the_keys_of_a_diagram_go_to_the_message_box_as_its_text_is_drawn() {
        READER.set(Some(|| reads_text(mermaid::read, FLOW)));
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        read_in_panel(&root, cx, "a.md", &fenced(FLOW));
        click(&root, cx, "diagram-source-1");
        click(&root, cx, "diagram-source-0");
        let tool = at(&root, cx);
        assert!(tool.contains("diagram-source"), "{tool}");
        READER.set(Some(|| reads_text(mermaid::read, PIE)));
        read_again(&root, cx, &[&fenced(PIE)]);
        settle(&root, cx);
        assert!(drawn(cx, NO_PIE) && !drawn(cx, "diagram-source-0"));
        assert_eq!(at(&root, cx), format!("input {INPUT}"));
    }

    // What the person says is as wide as what is in it.
    #[test]
    fn a_diagram_the_person_says_is_as_large_as_there_is_room_for() {
        const WIDE: &str = "flowchart LR\n  A[注文を受け付ける] --> B[在庫を確かめる] --> C[倉庫へ送る] --> D[出荷する] --> E[知らせる]\n";
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, WIDE));
        let entry = json!({"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": fenced(WIDE)}]});
        said(&root, cx, serde_json::from_value(entry).expect("an entry"));
        for width in [1400., 760.] {
            cx.simulate_resize(size(px(width), px(900.)));
            redraw(&root, cx);
            let bubble = cx.debug_bounds("user-bubble").expect("the bubble is drawn");
            let picture = cx.debug_bounds("diagram-picture").expect("the diagram is drawn");
            let tools = cx.debug_bounds("diagram-source-0").expect("the tools are drawn");
            let row = cx.debug_bounds("user-row").expect("the row is drawn");
            // The row leaves 15 % free, and the bubble and the frame of the diagram have sides.
            assert!(
                picture.size.width > row.size.width * 0.85 - px(80.),
                "{picture:?} in {row:?}"
            );
            assert!(picture.left() >= bubble.left() && picture.right() <= bubble.right());
            assert!(picture.bottom() < tools.top() && tools.top() < picture.bottom() + px(40.));
            assert!(tools.bottom() < bubble.bottom());
        }
    }

    // There may be any number of them in a conversation, each some megabytes as it is painted.
    #[test]
    fn a_diagram_is_painted_only_while_it_is_near_what_is_seen() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, TALL));
        said_around(&root, cx, 0, &fenced(TALL), 100);
        redraw(&root, cx);
        let scrolled_to = |cx: &mut VisualTestContext, end: bool| {
            draw_once(&root, cx, |root| {
                let scroll = &root.detail_ref().unwrap().scroll;
                let to = if end { -scroll.max_offset().y } else { px(0.) };
                scroll.set_offset(point(px(0.), to));
            });
            redraw(&root, cx);
            assert!(drawn(cx, "diagram-picture"));
            drawn(cx, "diagram-painted")
        };
        assert!(scrolled_to(cx, false));
        assert!(!scrolled_to(cx, true));
        assert!(scrolled_to(cx, false), "again as it comes near");
    }

    #[test]
    fn what_is_picked_across_a_diagram_has_its_text() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads_text(super::super::formats::text, &fenced(FLOW))));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "diagram-picture"));
        cx.simulate_keystrokes("ctrl-a");
        redraw(&root, cx);
        let copied = copied(cx).expect("a text");
        assert!(
            copied.starts_with("図です。") && copied.ends_with("以上です。"),
            "{copied}"
        );
        assert!(copied.contains("flowchart LR\n  A[a] --> B[b]"), "{copied}");
    }

    // It is opened from what is read, which is gone back to as it closes.
    #[test]
    fn a_diagram_of_a_markdown_in_the_viewer_closes_to_it() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads_text(super::super::formats::text, &fenced(FLOW))));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        // By which a plugin's button tells that it was pressed over something else.
        let viewing =
            |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().viewing_now.clone());
        for _ in 0..2 {
            assert!(drawn(cx, "file-viewer-text"));
            let in_file = viewing(cx);
            click(&root, cx, "diagram-large");
            assert!(drawn(cx, "diagram-stage"));
            let in_diagram = viewing(cx);
            assert!(!Rc::ptr_eq(&in_file, &in_diagram));
            click(&root, cx, "file-viewer-close");
            assert!(!drawn(cx, "diagram-stage"));
            assert!(!Rc::ptr_eq(&in_diagram, &viewing(cx)));
            // As in a file the mouse opened: Space goes on in the text, where it would open the diagram again.
            settle(&root, cx);
            assert_eq!(at(&root, cx), "the window's");
            press_and_let_go(&root, cx, "space");
            settle(&root, cx);
            assert!(!drawn(cx, "diagram-stage"));
        }
        close(&root, cx);

        // What closes the Viewer for something else closes both.
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "diagram-large");
        root.update(cx, |root, _| root.detail_mut().unwrap().stop_viewing());
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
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
        pub(in crate::ui::file_viewer) static PLAYED: RefCell<Option<(Shared, Arc<AtomicBool>)>> =
            const { RefCell::new(None) };
    }

    pub(in crate::ui::file_viewer) fn device(playback: Shared, stop: Arc<AtomicBool>) -> Result<(), Unplayed> {
        PLAYED.set(Some((playback, stop)));
        Ok(())
    }

    /// The device, which holds 80ms of the sound, is given `seconds` more of it: how loud they are. The window then has
    /// the time to look at where it is.
    pub(in crate::ui::file_viewer) fn hear(root: &Entity<Root>, cx: &mut VisualTestContext, seconds: f32) -> f32 {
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

    pub(in crate::ui::file_viewer) fn stopped() -> bool {
        PLAYED.with_borrow(|played| {
            let (playback, stop) = played.as_ref().expect("the device was given a sound");
            let playback = lock(playback);
            let playback: &dyn Any = &*playback;
            let playback = playback.downcast_ref::<Playback>().expect("a sound of the Viewer");
            stop.load(Ordering::Relaxed) && !playback.playing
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

    // The mouse opened it, and pressed nothing in it: none of its controls has the keys.
    #[test]
    fn space_plays_a_sound_as_it_opens() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's");
        cx.simulate_keystrokes("right");
        redraw(&root, cx);
        assert!(drawn(cx, "player-time 0:05 / 0:10"));
        // Kept down, it is told of on X11 as pressed again.
        for _ in 0..3 {
            cx.simulate_keystrokes("space");
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer"), "it is not closed");
            assert_eq!(hear(&root, cx, 0.2), 0.25);
        }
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
        press_and_let_go(&root, cx, "space");
        assert_eq!(hear(&root, cx, 1.), 0.25);
        press_and_let_go(&root, cx, "space");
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
        for control in ["viewer:close", "viewer:play"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), control);
        }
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
        cx.simulate_keystrokes("left");
        redraw(&root, cx);
        assert!(
            drawn(cx, "player-time 0:01 / 0:10"),
            "what the keys are on does not take it"
        );

        click(&root, cx, "player-speed 1×");
        press_and_let_go(&root, cx, "space");
        assert!(stopped(), "Space pauses it after the mouse has pressed a speed");

        // The volume takes the keys as the mouse presses it, but Space is not one of its own.
        click(&root, cx, "player-volume");
        assert_eq!(at(&root, cx), "viewer:volume");
        press_and_let_go(&root, cx, "space");
        assert!(!stopped());
        close(&root, cx);
    }

    // What sets a button off in the other themes is as white in this one as what the button is on.
    #[test]
    fn the_speed_picked_is_set_off_from_the_others_in_the_light_theme() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        cx.update(|_, cx| theme::draw_with(&BuiltinTheme::Light.values(), cx));
        redraw(&root, cx);
        // It has faded in by then.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let boxes = painted_boxes(cx);
        let picked = cx.debug_bounds("player-speed 1×").expect("the speeds are drawn");
        let ground = boxes.iter().find(|b| {
            (b.bounds.left() - picked.left()).abs() < px(1.)
                && (b.bounds.size.width - picked.size.width).abs() < px(1.)
                && b.ground & 0xff == 0xff
        });
        let ground = ground
            .unwrap_or_else(|| panic!("{picked:?} has a ground in {boxes:?}"))
            .ground;
        assert_eq!(ground >> 8, theme::to_hex(theme::HIGHLIGHT()));
        close(&root, cx);
    }

    thread_local! {
        /// How many processes were started to read the sound of ten minutes.
        static READ: Cell<usize> = const { Cell::new(0) };
    }

    /// A process that reads a sound of ten minutes, each of whose parts is 22 seconds.
    fn ten_minutes() -> Command {
        READ.set(READ.get() + 1);
        sh(r#"cat > /dev/null
            if [ "$0" = 0 ]; then
                printf '{"sound":{"rate":48000,"frames":28800000,"peaks":[64]}}'
            else
                printf '{"samples":[0,0]}'
            fi"#)
    }

    // A key held down comes thirty times a second, and takes it five seconds on each time.
    #[test]
    fn a_sound_taken_along_by_a_key_held_down_is_read_where_the_key_is_let_go() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        DEVICE.set(Some(device));
        let (root, cx) = window(&mut app, &hub, ten_minutes);
        sent(&root, cx, "/repo/a.mp3");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "player-play");
        assert_eq!(READ.get(), 3, "how long it is, the part it is in and the next one");
        for _ in 0..60 {
            cx.simulate_keystrokes("right");
            cx.executor().advance_clock(Duration::from_millis(33));
            redraw(&root, cx);
        }
        assert!(drawn(cx, "player-time 5:00 / 10:00"));
        assert_eq!(READ.get(), 3, "none of those it passes");
        for _ in 0..5 {
            cx.executor().advance_clock(TICK);
            redraw(&root, cx);
        }
        assert_eq!(READ.get(), 5, "the part it is in and the next one");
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
        DEVICE.set(Some(|_, _| Err(Unplayed::NoDevice)));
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
        PLAYED.with_borrow(|played| lock(&played.as_ref().unwrap().0).fail(Unplayed::Failed("No such device".into())));
        hear(&root, cx, 1.);
        assert!(stopped());
        assert!(drawn(
            cx,
            "file-viewer-sound-said 再生できません。音を出す機器を使えませんでした（No such device）。"
        ));
        assert!(drawn(cx, "player-time 0:01 / 0:10"), "it stays where it was");
        close(&root, cx);
    }

    /// The frames of the sound of ten seconds that are written to a device of Linux at a time.
    const WRITTEN: i32 = 161;

    /// A device of Linux that takes what is written first, and then stands still.
    fn stands_still(playback: Shared, stop: Arc<AtomicBool>) -> Result<(), Unplayed> {
        play_on(Device::stands_still(WRITTEN, None), &playback, &stop).0
    }

    // Condition 4 of #1244.
    #[test]
    fn a_sound_paused_as_its_device_stands_still_waits_for_it_no_more() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        click(&root, cx, "player-play");
        let (playback, stop) = PLAYED.with_borrow(Clone::clone).expect("the device was given a sound");
        let (paused, mut pausing) = (root.clone(), cx.clone());
        let pause = move || click(&paused, &mut pausing, "player-play");
        let device = Device::stands_still(WRITTEN, Some(Box::new(pause)));
        let (played, device) = play_on(device, &playback, &stop);
        assert!(stopped());
        assert_eq!(played, Ok(()));
        assert_eq!(
            device.waits.len(),
            2,
            "one it had room at, and the one it was paused in"
        );
        assert_eq!(device.ended, ["drop", "close"]);
        redraw(&root, cx);
        assert!(drawn(cx, "player-time 0:00 / 0:10") && drawn(cx, "file-viewer-wave"));
        close(&root, cx);
    }

    // Condition 5 of #1244. How long it is waited for is tried in `sound_output/tests.rs`.
    #[test]
    fn a_sound_whose_device_stands_still_says_so() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &hub);
        DEVICE.set(Some(stands_still));
        click(&root, cx, "player-play");
        assert!(drawn(
            cx,
            "file-viewer-sound-said 再生できません。音を出す機器が応えません。"
        ));
        assert!(drawn(cx, "player-time 0:00 / 0:10"));

        // In the language picked since, too.
        i18n::use_language_on_this_thread(&i18n::ENGLISH);
        redraw(&root, cx);
        assert!(drawn(
            cx,
            "file-viewer-sound-said Can’t play the sound. The audio output device isn’t responding."
        ));
        i18n::use_language_on_this_thread(&i18n::JAPANESE);

        // Once it answers, it plays.
        DEVICE.set(Some(device));
        click(&root, cx, "player-play");
        assert_eq!(hear(&root, cx, 1.1), 0.25);
        close(&root, cx);
    }

    // Condition 5 of #729.
    #[test]
    fn a_broken_sound_says_so_and_the_app_goes_on() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"refused":"viewer-sound-broken"}'"#)
        });
        sent(&root, cx, "/repo/a.mp3");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-said この音声は再生できません。ファイルが壊れているか、対応していない形式です。"
        ));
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
            "file-viewer-sound-said 再生できません。音を読み取る処理が、途中で止まりました。"
        ));
        assert!(stopped());
        close(&root, cx);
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
              "take 2 "*) printf viewer-archive-password >&2; exit 4 ;;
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
                    detail.media.asked().len(),
                )
            })
        };
        click(&root, cx, "file-viewer-entry shot.png");
        assert_eq!(image(&root, cx), (Some("shot.png".into()), 1));
        assert!(drawn(cx, "attached-viewer-stage"));
        assert_eq!(freed_since(), []);
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert_eq!(image(&root, cx), (None, 0), "the image is not kept");
        assert_eq!(freed_since().len(), 1);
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
            "file-viewer-said 50MB を超える大きなファイルなので、中身は表示しません。「保存」を押すと、この端末に保存できます。"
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
        // Each says why it cannot be pressed: one file is saved at a time.
        assert!(drawn(cx, "file-viewer-entry-saving notes.txt"));
        assert!(!drawn(cx, "file-viewer-entry-saving big.bin"));
        for (button, said) in [
            ("file-viewer-entry-save notes.txt", "この端末に保存する"),
            (
                "file-viewer-entry-save big.bin",
                "ほかのファイルを保存しています。終わったら、保存できます。",
            ),
        ] {
            assert_eq!(
                tooltip::said_over(cx, button).map(|(said, _)| said).as_deref(),
                Some(said),
                "{button}"
            );
        }
        let to = picked.clone();
        cx.simulate_new_path_selection(move |_| Some(to));
        redraw(&root, cx);
        assert_eq!(std::fs::read(&picked).unwrap(), b"hello");
        for folder in [&folder, &folder.join("in")] {
            assert_eq!(std::fs::read_dir(folder).unwrap().count(), 1, "{folder:?}");
        }
        assert!(!drawn(cx, "file-viewer-entry-saving notes.txt"));
        let said = format!("file-viewer-outcome 保存しました: {}", picked.display());
        assert!(drawn(cx, said.leak()), "it is said under the list");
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
            root.connection.move_for_test(hub.url.clone());
        });
        click(&root, cx, "attachment-chip");
        assert_eq!(at(&root, cx), "the window's");
        let gone: Vec<String> = (0..14)
            .map(|_| {
                tab(&root, cx, false);
                at(&root, cx)
            })
            .collect();
        assert_eq!(
            gone,
            [
                "viewer:close",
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
            // Kept down, it is told of on X11 as pressed again.
            for _ in 0..2 {
                cx.simulate_keystrokes("enter");
                settle(&root, cx);
                assert!(drawn(cx, opened), "{row}");
                assert_eq!(at(&root, cx), "viewer:close", "the first of its buttons: {row}");
            }
            cx.simulate_event(KeyUpEvent {
                keystroke: Keystroke::parse("enter").unwrap(),
            });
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

    // Space goes on with what was pressed.
    #[test]
    fn what_is_pressed_in_the_list_by_the_mouse_has_the_keys_from_then() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, archive);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        assert_eq!(at(&root, cx), "the window's");
        click(&root, cx, "file-viewer-entry images");
        assert!(!drawn(cx, "file-viewer-entry shot.png"));
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer-entry shot.png"), "it is unfolded again");
        click(&root, cx, "file-viewer-entry-save notes.txt");
        assert!(cx.did_prompt_for_new_path());
        assert_eq!(at(&root, cx), "viewer:archive-save-1");
    }

    // As one opened from the conversation: Space, to go on in the text, would close it.
    #[test]
    fn a_file_in_an_archive_opened_by_the_mouse_has_no_button_the_keys_press() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        cx.update(|window, _| window.activate_window());
        click(&root, cx, "file-viewer-entry notes.txt");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's");
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer-text"));
    }

    // What is gone to would stay under the archive.
    #[test]
    fn going_to_the_session_a_file_in_an_archive_is_open_over_closes_its_archive_too() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        let viewing =
            |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().viewing_now.clone());
        let before = viewing(cx);
        click(&root, cx, "file-viewer-entry notes.txt");
        assert!(drawn(cx, "file-viewer-text"));
        assert!(
            !Rc::ptr_eq(&before, &viewing(cx)),
            "what a plugin was asked over the archive does not close it"
        );
        root.update(cx, |root, cx| root.open_notification("n1", "m1", "s1", cx));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
    }

    // As a file does.
    #[test]
    fn what_lies_over_the_conversation_closes_as_a_diagram_opens() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        root.update(cx, |root, _| {
            root.popover = Some(Popover::Usage);
            root.sidebar.drawer = true;
        });
        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(root.read_with(cx, |root, _| root.popover), None);
        assert!(!root.read_with(cx, |root, _| root.sidebar.drawer));
    }

    #[test]
    fn what_came_of_saving_a_file_is_said_under_it_once_the_diagram_over_it_closes() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads_text(super::super::formats::text, &fenced(FLOW))));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-save");
        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "diagram-stage"));
        let file = std::env::temp_dir().join(format!("gasho-under-a-diagram-{}.md", std::process::id()));
        save_to(&root, cx, file.clone());
        let _ = std::fs::remove_file(&file);
        let said = outcome(format!("保存しました: {}", file.display()));
        assert!(!drawn(cx, said), "the diagram is another");
        click(&root, cx, "file-viewer-close");
        assert!(drawn(cx, said));
    }

    #[test]
    fn a_diagram_is_saved_though_what_shows_it_is_closed_meanwhile() {
        let hub = hub(&[("a.mmd", FLOW)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        sent(&root, cx, "/repo/a.mmd");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "diagram-save");
        close(&root, cx);
        let said = picked(&root, cx);
        assert_eq!(notice(&root, cx), Some(said));
    }

    /// What the conversation says over the message box.
    fn notice(root: &Entity<Root>, cx: &VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| {
            let notice = root.detail_ref()?.notice.as_ref()?;
            Some(notice.to_string())
        })
    }

    // The message box, which says it, is not there.
    #[test]
    fn what_came_of_saving_a_diagram_of_a_session_that_ended_is_said_in_its_conversation() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let machine = json!({"id": "m1", "name": "box", "connected": true, "sessions": []});
            live.machines.list = vec![serde_json::from_value::<MachineInfo>(machine).expect("a machine")].into();
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "diagram-saved"));
        click(&root, cx, "diagram-save");
        picked(&root, cx);
        assert!(drawn(cx, "diagram-saved"));
        // It was closed, or gone as something else was done, before the session ended.
        root.update(cx, |root, _| root.detail_mut().unwrap().notice = None);
        redraw(&root, cx);
        assert!(!drawn(cx, "diagram-saved"));
    }

    /// What the conversation says went wrong.
    fn error(root: &Entity<Root>, cx: &VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| {
            let error = root.detail_ref()?.error.as_ref()?;
            Some(error.to_string())
        })
    }

    // What went wrong with the one before reads as of this one.
    #[test]
    fn a_diagram_saved_in_the_panel_leaves_nothing_said_of_the_one_before() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        click(&root, cx, "diagram-save");
        let nowhere = std::env::temp_dir().join(format!("gasho-diagram-{}-none/a.png", std::process::id()));
        cx.simulate_new_path_selection(|_| Some(nowhere.clone()));
        redraw(&root, cx);
        let failed = error(&root, cx).expect("it could not be saved");
        assert!(failed.starts_with("保存できませんでした: "), "{failed}");
        root.update(cx, |root, cx| root.saving_diagram(true, cx));
        assert_eq!(error(&root, cx), None);

        root.update(cx, |root, cx| {
            root.detail_mut().unwrap().error = Some("送れませんでした。".into());
            root.saving_diagram(true, cx);
        });
        assert_eq!(
            error(&root, cx).as_deref(),
            Some("送れませんでした。"),
            "it is of something else"
        );
    }

    // The conversation lies under the Viewer.
    #[test]
    fn what_came_of_saving_a_diagram_is_said_under_the_viewer_also_once_it_shows_something_else() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            reads_text(super::super::formats::text, &fenced(FLOW))
        });
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| reads_text(mermaid::read, FLOW)));
        root.update(cx, |root, _| {
            root.detail_mut().unwrap().file_viewing.fences.forget();
        });
        redraw(&root, cx);
        click(&root, cx, "diagram-large");
        for meanwhile in ["file-source-1", "file-source-0", "file-viewer-close"] {
            if drawn(cx, "file-viewer-text") {
                click(&root, cx, "file-source-0");
            }
            click(&root, cx, "diagram-save");
            click(&root, cx, meanwhile);
            let said = picked(&root, cx);
            let outcome: &str = format!("file-viewer-outcome {said}").leak();
            assert!(drawn(cx, outcome), "{meanwhile}");
            assert!(!drawn(cx, "diagram-saved"), "{meanwhile}: it is said once");
        }
        assert!(drawn(cx, "file-viewer-text"), "the Markdown it is in");
    }

    // The conversation is not there to say it where the panel takes its place.
    #[test]
    fn what_came_of_saving_a_diagram_in_the_panel_is_said_by_it_however_the_file_is_shown_by_then() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        for (name, text, again) in [
            ("a.mmd", FLOW.to_owned(), format!("{FLOW}  %% 追記\n")),
            ("a.md", fenced(FLOW), format!("追記\n\n{}", fenced(FLOW))),
        ] {
            read_in_panel(&root, cx, name, &text);
            assert!(!drawn(cx, "diagram-saved"), "{name}: of another file");
            click(&root, cx, "diagram-save");
            click(&root, cx, "diagram-save");
            click(&root, cx, "file-source-1");
            picked(&root, cx);
            assert!(!cx.did_prompt_for_new_path(), "{name}: it was asked for once");
            assert!(drawn(cx, "diagram-saved"), "{name}: as its text");
            click(&root, cx, "file-source-0");
            assert!(drawn(cx, "diagram-saved"), "{name}");

            click(&root, cx, "diagram-save");
            assert!(!drawn(cx, "diagram-saved"), "{name}: of the one before");
            read_in_panel(&root, cx, name, &again);
            picked(&root, cx);
            assert!(drawn(cx, "diagram-saved"), "{name}: written meanwhile");
            assert_eq!(notice(&root, cx), None, "{name}: it is said once");
        }
    }

    // That panel keeps the mouse from the window's own, whose rings stay as a key left them.
    #[test]
    fn a_button_of_a_diagram_pressed_in_the_panel_over_the_conversation_after_a_key_has_no_ring() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        READER.set(Some(|| reads_text(mermaid::read, FLOW)));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        cx.simulate_resize(size(px(900.), px(900.)));
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        for (name, text, button, takes) in [
            ("a.mmd", FLOW.to_owned(), "diagram-fit", "files:diagram-fit"),
            ("a.md", fenced(FLOW), "diagram-source-1", "session:diagram-source-"),
        ] {
            read_in_panel(&root, cx, name, &text);
            cx.update(|window, cx| window.focus(&message, cx));
            redraw(&root, cx);
            cx.simulate_input("a");
            redraw(&root, cx);
            assert_eq!(at(&root, cx), format!("input {INPUT}"));

            click(&root, cx, button);
            let focused = at(&root, cx);
            assert!(focused.starts_with(takes), "{name}: {focused}");
            let ringed = cx.update(|window, cx| {
                let focus = window.focused(cx).expect("the button has the focus");
                focus_visible(&focus, window, cx)
            });
            assert!(!ringed, "{name}: {focused}");
        }
    }

    #[test]
    fn a_diagram_in_the_panel_stays_as_large_as_its_file_is_written() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        read_in_panel(&root, cx, "a.mmd", FLOW);
        let stage = cx.debug_bounds("diagram-stage").unwrap();
        let view = cx.debug_bounds("panel-file-view").unwrap();
        assert!(
            stage.bottom() <= view.bottom(),
            "none of {stage:?} is cut off by {view:?}"
        );
        cx.simulate_event(ScrollEvent {
            position: stage.center(),
            delta: ScrollDelta::Lines(point(0., 30.)),
            ..Default::default()
        });
        redraw(&root, cx);
        assert!(drawn(cx, "diagram-scale 200%"));
        read_in_panel(&root, cx, "a.mmd", &format!("{FLOW}  %% 追記\n"));
        assert!(drawn(cx, "diagram-drawn"));
        assert!(drawn(cx, "diagram-scale 200%"));
        read_in_panel(&root, cx, "b.mmd", FLOW);
        assert!(!drawn(cx, "diagram-scale 200%"), "another file is shown whole");
    }

    #[test]
    fn a_diagram_is_zoomed_back_opened_and_saved_by_the_keys_alone() {
        let hub = hub(&[("a.md", "# a")]);
        let mut app = TestAppContext::single();
        READER.set(Some(|| reads_text(mermaid::read, FLOW)));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        read_in_panel(&root, cx, "a.mmd", FLOW);
        let gone = round_from_the_box(&root, cx, false);
        let tools: Vec<&str> = gone.iter().filter_map(|at| at.strip_prefix("files:diagram-")).collect();
        assert_eq!(tools, ["fit", "large", "save"], "{gone:?}");
        tab_to(&root, cx, "files:diagram-large");
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer"));
        for tool in ["viewer:diagram-fit", "viewer:diagram-save"] {
            tab_to(&root, cx, tool);
        }
        press_and_let_go(&root, cx, "space");
        assert!(cx.did_prompt_for_new_path());
        cx.simulate_new_path_selection(|_| None);
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:diagram-save");
        press_and_let_go(&root, cx, "escape");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "files:diagram-large");

        // Those of one in a Markdown: Space presses them, and does not scroll the text.
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads_text(super::super::formats::text, &fenced(FLOW))));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        settle(&root, cx);
        let large = tab_until(&root, cx, |at| at.starts_with("viewer:diagram-large"));
        press_and_let_go(&root, cx, "space");
        settle(&root, cx);
        assert!(drawn(cx, "diagram-stage"));
        press_and_let_go(&root, cx, "escape");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer-text"));
        assert_eq!(at(&root, cx), large, "the keys are where they were in the file");
    }

    // Condition 4.
    #[test]
    fn a_mermaid_block_being_written_is_its_text_until_it_is_closed() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        let status = |root: &Entity<Root>, cx: &mut VisualTestContext, status: &str| {
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = vec![machine_with(true, status)].into();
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
        let (root, cx) = window(&mut app, &hub, || reads_text(mermaid::read, FLOW));
        root.update(cx, |root, cx| {
            root.read_fence(FLOW.into(), cx);
            root.read_fence("flowchart LR\n  C --> D\n".into(), cx);
            let fences = &root.detail_ref().unwrap().file_viewing.fences;
            assert!(
                fences.is_reading(FLOW) && fences.is_reading("flowchart LR\n  C --> D\n"),
                "one does not wait for the other"
            );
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
    fn many_files() -> Command {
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
        let (root, cx) = window(&mut app, &hub, many_files);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        tab(&root, cx, false);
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
        let (root, cx) = window(&mut app, &hub, many_files);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        tab(&root, cx, false);
        // From 「閉じる」, 「保存」 and 「別のアプリで開く」, then the button and the row of each file, from the last on.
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
    fn a_folder_folded_by_the_mouse_takes_the_keys_from_the_row_that_had_them() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, archive);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        // Two of the file in it, which go with it, and one of a file after it.
        for control in ["viewer:archive-row-3", "viewer:archive-save-3", "viewer:archive-row-4"] {
            tab_to(&root, cx, control);
            click(&root, cx, "file-viewer-entry images");
            assert!(!drawn(cx, "file-viewer-entry shot.png"));
            assert_eq!(at(&root, cx), "viewer:archive-row-2", "from {control}");
            click(&root, cx, "file-viewer-entry images");
        }
    }

    /// [`press`] on `selector`.
    fn press_on(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str, click_count: usize) {
        let at = (cx.debug_bounds(selector)).unwrap_or_else(|| panic!("{selector} is drawn"));
        press(root, cx, at.center(), click_count);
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
        press_on(&root, cx, "file-viewer-entry inner.zip", 1);
        press_on(&root, cx, "file-viewer-entry inside", 2);
        assert!(drawn(cx, "file-viewer-entry a.txt"), "the folder is not folded");
        // One that begins on the list folds, and unfolds.
        press_on(&root, cx, "file-viewer-entry inside", 1);
        assert!(!drawn(cx, "file-viewer-entry a.txt"));
        press_on(&root, cx, "file-viewer-entry inside", 2);
        assert!(drawn(cx, "file-viewer-entry a.txt"));
        press_on(&root, cx, "file-viewer-entry a.txt", 1);
        assert!(drawn(cx, "file-viewer-text"));
    }

    // A row of its list is under the pointer by the second of the clicks.
    #[test]
    fn a_double_click_begun_before_an_archive_is_read_presses_nothing_of_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        let row = (cx.debug_bounds("file-viewer-entry notes.txt")).expect("the row is drawn");
        let show = |cx: &mut VisualTestContext, stage: Stage| {
            let before = root.update(cx, |root, _| {
                let viewer = root.detail_mut().unwrap().file_viewing.open.as_mut().unwrap();
                std::mem::replace(&mut viewer.stage, stage)
            });
            draw_as_it_is(&root, cx);
            before
        };
        let list = show(cx, Stage::Reading);
        assert!(!drawn(cx, "file-viewer-archive"));
        press_at(cx, row.center(), 1);
        show(cx, list);
        press(&root, cx, row.center(), 2);
        assert!(drawn(cx, "file-viewer-archive"));
        // One that begins on the list opens the file.
        press(&root, cx, row.center(), 1);
        assert!(drawn(cx, "file-viewer-text"));
    }

    // The text opened is under the pointer by then: a link there would open the browser.
    #[test]
    fn a_double_click_on_a_file_in_an_archive_presses_nothing_of_what_opens() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"bytes=$(cat)
                case "$1 $bytes" in
                  "take "*) printf hello ;;
                  *hello) printf '{"text":"hello"}' ;;
                  *) printf '%s' '{"archive":{"files":1,"size":5,"cut":false,"rows":[
                    {"name":"a.txt","depth":0,"modified":null,"file":{"part":0,"size":5}}]}}' ;;
                esac"#)
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        press_on(&root, cx, "file-viewer-entry a.txt", 1);
        let word = pane(&root, cx, |pane| pane.picks[0].place_in(0, 1)).expect("the text is drawn");
        press(&root, cx, word, 2);
        assert_eq!(copied(cx).as_deref(), Some(""), "the second of the clicks");
        // One that begins on the text picks its word.
        press(&root, cx, word, 1);
        press(&root, cx, word, 2);
        assert_eq!(copied(cx).as_deref(), Some("hello"));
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
        for (file, opened, close) in [
            ("file-viewer-entry notes.txt", "file-viewer-text", "file-viewer-close"),
            (
                "file-viewer-entry shot.png",
                "attached-viewer-stage",
                "attached-viewer-close",
            ),
        ] {
            for by_key in [false, true] {
                click(&root, cx, file);
                assert!(drawn(cx, opened));
                for again in [false, true] {
                    if by_key {
                        key(cx, again);
                    } else {
                        let close = if again { "file-viewer-close" } else { close };
                        press_on(&root, cx, close, 1 + usize::from(again));
                    }
                    assert!(
                        drawn(cx, "file-viewer-archive"),
                        "{file}, by a key: {by_key}, again: {again}"
                    );
                }
            }
        }
        press_on(&root, cx, "file-viewer-close", 1);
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
                  "take 0")
                    printf '\211PNG\r\n\032\n\000\000\000\rIHDR\000\000\234\100\000\000\234\100\010\000\000\000\000tgQ\331'
                    printf '\000\000\000\000IDAT5\257\006\036' ;;
                  "take 1")
                    printf '\211PNG\r\n\032\n\000\000\000\rIHDR\000\000\000\001\000\000\116\040\010\000\000\000\000\342\272C\342'
                    printf '\000\000\000\000IDAT5\257\006\036' ;;
                  *) printf '%s' '{"archive":{"files":2,"size":90,"cut":false,"rows":[
                    {"name":"huge.png","depth":0,"modified":null,"file":{"part":0,"size":45}},
                    {"name":"tall.png","depth":0,"modified":null,"file":{"part":1,"size":45}}]}}' ;;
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
            root.read_with(cx, |root, _| {
                assert_eq!(root.detail_ref().unwrap().media.asked().len(), 0)
            });
            click(&root, cx, "file-viewer-close");
        }
    }

    // A GIF whose last byte is missing is shown, as in a browser. One cut short in its picture is broken, and so is one
    // whose picture is larger than itself, 17 GB as it is decoded. An iPhone's photo that is called a JPEG is neither.
    #[test]
    fn an_image_is_shown_as_far_as_it_can_be_read_or_it_is_said_why_not() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                gif='GIF89a\001\000\001\000\200\000\000\377\000\000\000\000\377\054\000\000\000\000'
                case "$1 $0" in
                  "take 0") printf "$gif"'\001\000\001\000\000\002\002\104\001\000' ;;
                  "take 1") printf "$gif"'\001\000\001\000\000\002\002' ;;
                  "take 2") printf "$gif"'\377\377\377\377\000\002\002\104\001\000\073' ;;
                  "take 3") printf '\000\000\000\030ftypheic\000\000\000\000mif1heic' ;;
                  *) printf '%s' '{"archive":{"files":4,"size":120,"cut":false,"rows":[
                    {"name":"end.gif","depth":0,"modified":null,"file":{"part":0,"size":34}},
                    {"name":"half.gif","depth":0,"modified":null,"file":{"part":1,"size":31}},
                    {"name":"wide.gif","depth":0,"modified":null,"file":{"part":2,"size":35}},
                    {"name":"photo.jpg","depth":0,"modified":null,"file":{"part":3,"size":24}}]}}' ;;
                esac"#)
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        let broken = "file-viewer-said 画像を表示できませんでした。壊れている可能性があります。";
        for (file, seen) in [
            ("file-viewer-entry end.gif", "attached-viewer-stage"),
            ("file-viewer-entry half.gif", broken),
            ("file-viewer-entry wide.gif", broken),
            (
                "file-viewer-entry photo.jpg",
                "file-viewer-said この形式の中身は表示できません。",
            ),
        ] {
            click(&root, cx, file);
            assert!(drawn(cx, seen), "{file}");
            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
        }
    }

    // The Viewer covers the window until the image is closed, and what lies under it says nothing of itself.
    #[test]
    fn the_buttons_of_the_frames_of_a_gif_in_an_archive_say_what_they_do() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                picture='\054\000\000\000\000\001\000\001\000\000\002\002\104\001\000'
                case "$1 $0" in
                  "take 0") printf 'GIF89a\001\000\001\000\200\000\000\377\000\000\000\000\377'"$picture$picture"'\073' ;;
                  *) printf '%s' '{"archive":{"files":1,"size":50,"cut":false,"rows":[
                    {"name":"two.gif","depth":0,"modified":null,"file":{"part":0,"size":50}}]}}' ;;
                esac"#)
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-entry two.gif");
        assert_eq!(
            tooltip::said_over(cx, "frame-next").map(|(said, _)| said).as_deref(),
            Some("次のコマ")
        );
    }

    // A picture saved from a page often has the extension of another format.
    #[test]
    fn an_image_opens_as_what_it_is_whatever_its_extension() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(concat!(
                r#"cat > /dev/null
                case "$1 $0" in
                  "take 0") cat '"#,
                env!("CARGO_MANIFEST_DIR"),
                r#"/tests/fixtures/archive/shot.png' ;;
                  "take 1") # A BMP of one pixel.
                    printf 'BM\072\000\000\000\000\000\000\000\066\000\000\000\050\000\000\000'
                    printf '\001\000\000\000\001\000\000\000\001\000\030\000\000\000\000\000\004\000\000\000'
                    printf '\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\377\000' ;;
                  *) printf '%s' '{"archive":{"files":2,"size":156,"cut":false,"rows":[
                    {"name":"shot.jpg","depth":0,"modified":null,"file":{"part":0,"size":98}},
                    {"name":"dot.png","depth":0,"modified":null,"file":{"part":1,"size":58}}]}}' ;;
                esac"#
            ))
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        for image in ["file-viewer-entry shot.jpg", "file-viewer-entry dot.png"] {
            click(&root, cx, image);
            assert!(drawn(cx, "attached-viewer-stage"), "{image}");
            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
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
        let said: &'static str = format!("file-viewer-outcome 保存しました: {}", picked.display()).leak();
        for another in [false, true] {
            click(&root, cx, "file-viewer-entry big.bin");
            click(&root, cx, "file-viewer-save");
            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-archive"));
            if another {
                click(&root, cx, "file-viewer-entry notes.txt");
            }
            let to = picked.clone();
            cx.simulate_new_path_selection(move |_| Some(to));
            redraw(&root, cx);
            assert_eq!(std::fs::read(&picked).unwrap(), b"big");
            if another {
                assert!(drawn(cx, "file-viewer-text"));
                assert!(!drawn(cx, said), "it is not of the file open");
                cx.simulate_keystrokes("escape");
                redraw(&root, cx);
            }
            assert!(drawn(cx, said), "another opened since: {another}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// How far down the list or the mail open in the Viewer is scrolled, and how far it can be.
    fn list_scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
        root.read_with(cx, |root, _| {
            match &root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap().stage {
                Stage::Archive(pane) => (-pane.scroll.offset().y, pane.scroll.max_offset().y),
                Stage::Mail(pane) => (-pane.scroll.offset().y, pane.scroll.max_offset().y),
                _ => panic!("an archive or a mail is open"),
            }
        })
    }

    // As a text's: whatever of the Viewer has the focus.
    #[test]
    fn the_keys_scroll_the_list_of_an_archive() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, many_files);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        let (_, end) = list_scrolled(&root, cx);
        assert!(end > px(5000.), "{end:?}");
        let mut press = |keys: &str| {
            cx.simulate_keystrokes(keys);
            redraw(&root, cx);
            list_scrolled(&root, cx).0
        };
        let line = press("down");
        assert!(line > px(0.), "a line");
        assert!(press("pagedown") > line + px(200.), "a page");
        assert_eq!(press("pageup"), line, "and back");
        assert_eq!(press("up"), px(0.));
        assert_eq!(press("end"), end);
        assert_eq!(press("home"), px(0.));
    }

    #[test]
    fn the_keys_do_not_scroll_the_list_under_an_image_of_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = archive_open(&mut app, &hub);
        cx.simulate_resize(size(px(1400.), px(260.)));
        redraw(&root, cx);
        assert!(list_scrolled(&root, cx).1 > px(0.), "it is higher than its box");
        click(&root, cx, "file-viewer-entry shot.png");
        assert!(drawn(cx, "attached-viewer-stage"));
        let before = list_scrolled(&root, cx).0;
        cx.simulate_keystrokes("end");
        redraw(&root, cx);
        assert_eq!(list_scrolled(&root, cx).0, before);
    }

    // On Windows the window's own buttons are at its top right, over everything: the × of the image was under theirs,
    // and one pressed again where the first was ended the app.
    #[test]
    fn an_image_in_an_archive_is_closed_where_its_archive_is() {
        let hub = hub(&[("a.zip", "PK")]);
        for shown in [false, true] {
            window_controls::show_for_test(shown);
            let mut app = TestAppContext::single();
            let (root, cx) = archive_open(&mut app, &hub);
            let close = cx.debug_bounds("file-viewer-close").expect("the archive's");
            click(&root, cx, "file-viewer-entry shot.png");
            let image = cx.debug_bounds("attached-viewer-close").expect("the image's");
            assert_eq!(image, close, "beside the window's own: {shown}");
        }
        window_controls::show_for_test(false);
    }

    // As one opened from the conversation: from its top, with the lines of its code from their start.
    #[test]
    fn the_code_of_a_markdown_in_an_archive_is_shown_from_its_start_each_time_one_is_opened() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"bytes=$(cat)
                case "$1 $bytes" in
                  "take "*) printf code ;;
                  *code) printf '{"text":"```\\n%s\\n```"}' "$(printf '%0600d' 0)" ;;
                  *) printf '%s' '{"archive":{"files":1,"size":4,"cut":false,"rows":[
                    {"name":"notes.md","depth":0,"modified":null,"file":{"part":0,"size":4}}]}}' ;;
                esac"#)
        });
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        let code = |cx: &mut VisualTestContext| {
            click(&root, cx, "file-viewer-entry notes.md");
            root.read_with(cx, |root, cx| {
                let stops = &root.detail_ref().unwrap().viewer_stops;
                stops.stop("file-viewer-0-code", cx).scroll().clone()
            })
        };
        let lines = code(cx);
        assert!(lines.max_offset().x > px(200.), "it is wider than the window");
        lines.set_offset(point(px(-200.), px(0.)));
        redraw(&root, cx);
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-archive"));
        let lines = code(cx);
        assert!(lines.max_offset().x > px(200.), "it is drawn again");
        assert_eq!(lines.offset().x, px(0.));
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
        for width in [400., 640., 720.] {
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

    /// A process that reads a mail as one of the same, and takes out the files attached to it, as [`archive`] does. The
    /// mail attached to it is `old`.
    fn mail() -> Command {
        sh(concat!(
            r#"bytes=$(cat)
            case "$1 $0 $bytes" in
              "take 0 "*) cat '"#,
            env!("CARGO_MANIFEST_DIR"),
            r#"/tests/fixtures/archive/shot.png' ;;
              "take 1 "*) printf hello ;;
              "take 2 "*) printf old ;;
              *hello) printf '{"text":"hello"}' ;;
              *old) printf '%s' '{"mail":{"subject":"","from":"","to":"","cc":"","date":"","attachments":[
                {"name":".jpg","unnamed":true,"size":4}],"body":"","note":"viewer-mail-no-body"}}' ;;
              *) printf '%s' '{"mail":{"subject":"資料","from":"山田 花子 <hanako@example.jp>",
                "to":"佐藤 太郎 <taro@example.jp>","cc":"","date":"2025/12/14 15:07:05","attachments":[
                {"name":"shot.png","size":98},{"name":"notes.txt","size":5},{"name":"old.eml","size":3}],
                "body":"佐藤さん\n資料を送ります。","note":null}}' ;;
            esac"#
        ))
    }

    fn mail_open<'a>(app: &'a mut TestAppContext, hub: &Server) -> (Entity<Root>, &'a mut VisualTestContext) {
        mail_read_by(app, hub, mail)
    }

    fn mail_read_by<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, reader);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.eml");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-mail"));
        (root, cx)
    }

    // Conditions 1 and 6 of #746.
    #[test]
    fn a_mail_is_shown_with_who_wrote_it_to_whom_and_when_and_its_text_is_copied() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_open(&mut app, &hub);
        for shown in [
            "file-viewer-facts EML ファイル · 4 B · 添付 3 件",
            "file-viewer-mail-subject 資料",
            "file-viewer-mail-line 差出人 山田 花子 <hanako@example.jp>",
            "file-viewer-mail-line 宛先 佐藤 太郎 <taro@example.jp>",
            "file-viewer-mail-line 日時 2025/12/14 15:07:05",
        ] {
            assert!(drawn(cx, shown), "{shown}");
        }
        assert!(!drawn(cx, "file-viewer-mail-line Cc "), "it went to no one else");

        click(&root, cx, "file-viewer-lines");
        cx.simulate_keystrokes("ctrl-a");
        redraw(&root, cx);
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("佐藤さん\n資料を送ります。")
        );
        close(&root, cx);
        assert!(
            hub.routes().iter().all(|route| route.ends_with("a.eml")),
            "nothing else is asked for: {:?}",
            hub.routes()
        );
    }

    // What the panel has of it as a text is how it was sent, and not what it says.
    #[test]
    fn a_mail_that_is_a_text_opens_from_the_panel_too() {
        let hub = hub(&[("a.eml", "From"), ("a.msg", "From"), ("empty.eml", "")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, mail);
        let pressed = |root: &Entity<Root>, cx: &mut VisualTestContext, path: &str| {
            let text = if path == "empty.eml" { "" } else { "From" };
            let file = json!({"path": path, "size": text.len(), "mtime": 1, "text": text, "writable": true});
            root.update(cx, |root, cx| {
                root.open_file(path.into(), cx);
                root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                cx.notify();
            });
            redraw(root, cx);
        };
        // Outlook's is no text: this is another file of that name.
        pressed(&root, cx, "a.msg");
        assert!(drawn(cx, "panel-file-text"));
        assert!(!drawn(cx, "file-viewer") && !drawn(cx, "panel-file-viewer"));
        // The panel says that this one is empty.
        pressed(&root, cx, "empty.eml");
        assert!(!drawn(cx, "file-viewer") && !drawn(cx, "panel-file-viewer"));
        // Once a mail is written in it, as a save leaves it, it can be opened.
        root.update(cx, |root, cx| {
            root.dock.update(cx, |dock, _| {
                dock.files.file.as_mut().expect("a file").text = Some("From".into());
                dock.files.shown = Some(Shown::new("From"));
            });
            cx.notify();
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer") && drawn(cx, "panel-file-viewer"));

        pressed(&root, cx, "a.eml");
        assert!(drawn(cx, "file-viewer-mail-subject 資料"));
        close(&root, cx);
        assert!(drawn(cx, "panel-file-text"), "the panel shows it as before");
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(cx, "file-viewer-mail-subject 資料"));
        close(&root, cx);

        // What is written over it in the panel is not covered, nor are its keys taken.
        root.update(cx, |root, cx| root.edit_panel_file(cx));
        pressed(&root, cx, "a.eml");
        assert!(!drawn(cx, "file-viewer"));
    }

    // Condition 3 of #746.
    #[test]
    fn a_file_pressed_in_a_mail_opens_over_it_and_closing_it_goes_back_there() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_open(&mut app, &hub);
        let subject = "file-viewer-mail-subject 資料";

        click(&root, cx, "file-viewer-attachment shot.png");
        assert!(drawn(cx, "attached-viewer-stage"));
        assert_eq!(
            root.read_with(cx, |root, _| {
                let image = root.detail_ref().unwrap().attached.as_ref();
                image.map(|image| image.name.clone())
            }),
            Some("shot.png".into())
        );
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "attached-viewer-stage"));
        assert!(drawn(cx, subject), "the mail is back");

        click(&root, cx, "file-viewer-attachment notes.txt");
        assert!(drawn(cx, "file-viewer-text"));
        click(&root, cx, "file-viewer-close");
        assert!(drawn(cx, subject), "the mail is back");

        // A mail attached to it opens as it did itself.
        click(&root, cx, "file-viewer-attachment old.eml");
        assert!(drawn(cx, "file-viewer-mail-subject （件名なし）"));
        assert!(drawn(cx, "file-viewer-mail-note 本文に文字はありません。"));
        assert!(
            drawn(cx, "file-viewer-attachment 添付 1.jpg"),
            "one with no name is given one"
        );
        assert!(!drawn(cx, "file-viewer-lines"));
        click(&root, cx, "file-viewer-close");
        assert!(drawn(cx, subject), "the mail is back");
        close(&root, cx);
    }

    // Condition 4 of #746.
    #[test]
    fn a_file_attached_to_a_mail_is_saved_as_it_was_attached() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_open(&mut app, &hub);
        let folder = std::env::temp_dir().join(format!("gasho-gpui-mail-{}", std::process::id()));
        let picked = folder.join("picked.png");
        std::fs::create_dir_all(&folder).unwrap();

        let saving = |root: &Entity<Root>, cx: &mut VisualTestContext, file: Option<(u64, String)>| {
            root.update(cx, |root, _| root.detail_mut().unwrap().saving_file = file);
            redraw(root, cx);
        };
        saving(&root, cx, Some((0, "another".into())));
        click(&root, cx, "file-viewer-attachment-save shot.png");
        assert!(drawn(cx, "file-viewer-mail"), "it does not open while another is saved");
        assert!(!cx.did_prompt_for_new_path());
        saving(&root, cx, None);

        click(&root, cx, "file-viewer-attachment-save shot.png");
        assert!(drawn(cx, "file-viewer-mail"), "the button does not open the file");
        assert!(cx.did_prompt_for_new_path());
        for (part, said) in [
            ("file-viewer-attachment-name shot.png", "shot.png"),
            ("file-viewer-attachment-save shot.png", "この端末に保存する"),
            (
                "file-viewer-attachment-save old.eml",
                "ほかのファイルを保存しています。終わったら、保存できます。",
            ),
        ] {
            assert_eq!(
                tooltip::said_over(cx, part).map(|(said, _)| said).as_deref(),
                Some(said),
                "{part}"
            );
        }
        let to = picked.clone();
        cx.simulate_new_path_selection(move |_| Some(to));
        redraw(&root, cx);
        let shot = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/archive/shot.png");
        assert_eq!(std::fs::read(&picked).unwrap(), std::fs::read(shot).unwrap());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    // Each picture pasted into a mail is an `image.png` for some mail programs, and another may be called as we would
    // tell them apart.
    #[test]
    fn of_two_files_of_one_name_in_a_mail_only_the_one_being_saved_says_so() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_read_by(&mut app, &hub, || {
            sh(concat!(
                r#"cat > /dev/null; printf '%s' '{"mail":{"subject":"","from":"","to":"","cc":"","date":"","#,
                r#""attachments":[{"name":"image.png","size":98},{"name":"image.png","size":98},"#,
                r#"{"name":"image.png (2)","size":98}],"body":"","note":null}}'"#
            ))
        });
        // The one drawn last of the two.
        click(&root, cx, "file-viewer-attachment-save image.png");
        assert!(cx.did_prompt_for_new_path());
        assert!(drawn(cx, "file-viewer-attachment-saving 1"));
        assert!(!drawn(cx, "file-viewer-attachment-saving 0"));
        assert!(!drawn(cx, "file-viewer-attachment-saving 2"));
    }

    // As an archive's: Tab comes to each file and to its 「保存」, and a file closed gives the keys back to its row.
    #[test]
    fn a_mail_is_gone_through_opened_and_saved_by_the_keys_alone() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_open(&mut app, &hub);
        assert_eq!(at(&root, cx), "the window's");
        for control in [
            "close",
            "mail-row-0",
            "mail-save-0",
            "mail-row-1",
            "mail-save-1",
            "mail-row-2",
            "mail-save-2",
            "open-elsewhere",
            "save",
            "close",
        ] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:{control}"));
        }
        for (row, opened) in [
            ("viewer:mail-row-0", "attached-viewer-stage"),
            ("viewer:mail-row-1", "file-viewer-text"),
        ] {
            tab_to(&root, cx, row);
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            assert!(drawn(cx, opened), "{row}");
            assert_eq!(at(&root, cx), "viewer:close", "the first of its buttons: {row}");
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            assert!(drawn(cx, "file-viewer-mail"), "{row}");
            assert_eq!(at(&root, cx), row, "it has the keys again");
        }
        tab_to(&root, cx, "viewer:mail-save-1");
        press_and_let_go(&root, cx, "space");
        assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
        assert!(drawn(cx, "file-viewer-mail"), "the button does not open the file");
        assert_eq!(at(&root, cx), "viewer:mail-save-1", "it keeps the keys");
    }

    // Space goes on with the file, and does not close it by a button that is not seen to have the keys.
    #[test]
    fn what_is_pressed_in_a_mail_by_the_mouse_has_the_keys_from_then() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_open(&mut app, &hub);
        click(&root, cx, "file-viewer-attachment notes.txt");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's");
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer-text"), "it is not closed");
        click(&root, cx, "file-viewer-close");
        // Nor is a file closed opened again by its row.
        for (file, opened, close) in [
            (
                "file-viewer-attachment notes.txt",
                "file-viewer-text",
                "file-viewer-close",
            ),
            (
                "file-viewer-attachment shot.png",
                "attached-viewer-stage",
                "attached-viewer-close",
            ),
        ] {
            click(&root, cx, file);
            assert!(drawn(cx, opened));
            click(&root, cx, close);
            settle(&root, cx);
            assert_eq!(at(&root, cx), "the window's", "{file}");
            press_and_let_go(&root, cx, "space");
            settle(&root, cx);
            assert!(drawn(cx, "file-viewer-mail") && !drawn(cx, opened), "{file}");
        }
        click(&root, cx, "file-viewer-attachment-save shot.png");
        assert!(cx.did_prompt_for_new_path());
        assert_eq!(at(&root, cx), "viewer:mail-save-0");
    }

    // What the mail shows is under the pointer by the second of the clicks.
    #[test]
    fn a_double_click_on_a_mail_in_the_conversation_presses_nothing_of_it() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, mail);
        sent(&root, cx, "/repo/a.eml");
        press_on(&root, cx, "sent-file-chip", 1);
        press_on(&root, cx, "file-viewer-attachment notes.txt", 2);
        assert!(drawn(cx, "file-viewer-mail"), "its file is not opened");
        press_on(&root, cx, "file-viewer-attachment notes.txt", 1);
        assert!(drawn(cx, "file-viewer-text"));
    }

    /// A process that reads any mail as one with an image attached, whose text is of 300 lines.
    fn long_mail() -> Command {
        sh(concat!(
            "cat > /dev/null; [ \"$1\" = take ] && exec cat '",
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/archive/shot.png'",
            r#"
            printf '{"mail":{"subject":"","from":"","to":"","cc":"","date":"","note":null,'
            printf '"attachments":[{"name":"shot.png","size":98}],"body":"1 行目'
            i=2
            while [ $i -le 300 ]; do printf '\\n%s 行目' $i; i=$((i + 1)); done
            printf '"}}'"#
        ))
    }

    // As a text's, whichever way the text of the file panel is left: a mail's is always wrapped, and scrolls with what
    // is above it.
    #[test]
    fn the_keys_and_a_drag_go_through_a_mail_as_through_a_text() {
        let hub = hub(&[("a.eml", "From")]);
        for wrap in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx) = mail_read_by(&mut app, &hub, long_mail);
            root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.wrap = wrap));
            redraw(&root, cx);
            let (_, end) = list_scrolled(&root, cx);
            assert!(end > px(1000.), "{end:?}");
            let mut press = |keys: &str| {
                cx.simulate_keystrokes(keys);
                redraw(&root, cx);
                list_scrolled(&root, cx).0
            };
            let line = press("down");
            assert!(line > px(0.), "a line: {wrap}");
            assert!(press("pagedown") > line + px(200.), "a page: {wrap}");
            assert_eq!(press("end"), end, "{wrap}");
            assert_eq!(press("home"), px(0.), "{wrap}");
            press("ctrl-a");
            let whole = copied(cx).expect("a text");
            assert_eq!(whole.lines().count(), 300, "{wrap}: {whole}");

            let from = pane(&root, cx, |pane| pane.picks[1].place_in(2, 0)).expect("the third line is drawn");
            let mail = cx.debug_bounds("file-viewer-mail").expect("the mail is drawn");
            let foot = point(from.x, mail.bottom() + px(30.));
            cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(foot, Some(MouseButton::Left), Modifiers::none());
            redraw(&root, cx);
            redraw(&root, cx);
            cx.simulate_mouse_up(foot, MouseButton::Left, Modifiers::none());
            assert!(list_scrolled(&root, cx).0 > px(0.), "{wrap}");
            let picked = copied(cx).expect("a text");
            assert!(picked.starts_with("3 行目\n4 行目\n"), "{wrap}: {picked}");
        }
    }

    // Space goes on with the mail, and does not close it by the button that had the keys.
    #[test]
    fn what_is_said_above_the_text_of_a_mail_gives_it_the_keys_when_pressed() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_read_by(&mut app, &hub, long_mail);
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:close");
        click(&root, cx, "file-viewer-mail-subject （件名なし）");
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer-mail"), "it is not closed");
        assert!(list_scrolled(&root, cx).0 > px(100.));
    }

    // What is under the image is not seen.
    #[test]
    fn the_keys_do_nothing_to_a_mail_under_an_image_of_it() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_read_by(&mut app, &hub, long_mail);
        cx.simulate_keystrokes("ctrl-a");
        redraw(&root, cx);
        click(&root, cx, "file-viewer-attachment shot.png");
        assert!(drawn(cx, "attached-viewer-stage"));
        assert_eq!(copied(cx).as_deref(), Some(""));
        cx.simulate_keystrokes("end");
        redraw(&root, cx);
        assert_eq!(list_scrolled(&root, cx).0, px(0.));
    }

    #[test]
    fn a_mail_with_no_text_is_scrolled_by_the_keys_too() {
        let hub = hub(&[("a.eml", "From")]);
        let mut app = TestAppContext::single();
        let (root, cx) = mail_read_by(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                printf '{"mail":{"subject":"","from":"","to":"","cc":"","date":"","body":"","note":null,"attachments":['
                i=0
                while [ $i -lt 200 ]; do
                  [ $i = 0 ] || printf ,
                  printf '{"name":"%s.txt","size":1}' $i
                  i=$((i + 1))
                done
                printf ']}}'"#)
        });
        // Space too, with the keys on no button, as the mouse opened it.
        press_and_let_go(&root, cx, "space");
        assert!(drawn(cx, "file-viewer-mail"), "it is not closed");
        assert!(list_scrolled(&root, cx).0 > px(100.));
        cx.simulate_keystrokes("end");
        redraw(&root, cx);
        let (at_end, end) = list_scrolled(&root, cx);
        assert!(end > px(5000.) && at_end == end, "{at_end:?} of {end:?}");
    }

    /// A box of 40 × 12 × 30, as an obj has it.
    const BLOCK: &str = "v 0 0 0\nv 40 0 0\nv 0 12 0\nv 40 12 0\nv 0 0 30\nv 40 0 30\nv 0 12 30\nv 40 12 30\n\
        f 1 2 4 3\nf 5 6 8 7\nf 1 2 6 5\nf 3 4 8 7\nf 1 3 7 5\nf 2 4 8 6\n";

    /// A process that answers what a file of `format` with `bytes` is read into, whatever it is given.
    fn reads_model(format: &str, bytes: impl Into<Vec<u8>>) -> Command {
        let Reads::Whole(read) = Format::by_id(format).unwrap().reads else {
            panic!("{format} is read at once");
        };
        let contents = read(bytes.into(), 0);
        let mut command = sh(r#"cat > /dev/null; printf %s "$0""#);
        command.arg(serde_json::to_string(&contents).unwrap());
        command
    }

    fn model_pane(root: &Root) -> &ModelPane {
        match &root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap().stage {
            Stage::Model(pane) => pane,
            _ => panic!("the model is shown"),
        }
    }

    /// The way the model is looked at, and the way the picture that is there does.
    fn looked_at(root: &Entity<Root>, cx: &mut VisualTestContext) -> (View, Option<View>) {
        root.read_with(cx, |root, _| {
            let pane = model_pane(root);
            (pane.view(), pane.drawn_view())
        })
    }

    /// Whether the fine picture of the model as it is looked at is there, as large as its box.
    fn is_fine(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        root.read_with(cx, |root, _| model_pane(root).is_drawn_finely())
    }

    // #732, conditions 1, 2 and 3.
    #[test]
    fn a_model_is_drawn_and_measured_and_a_drag_turns_it_until_a_button_puts_it_back() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        for part in [
            "file-viewer-model-drawn",
            "file-viewer-size 縦 30 × 横 40 × 高さ 12",
            "file-viewer-count 三角形 12 個",
            "file-viewer-save",
        ] {
            assert!(drawn(cx, part), "{part}");
        }
        // Smaller, for the pictures to be drawn soon.
        cx.simulate_resize(size(px(900.), px(500.)));
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx), (View::FRONT, Some(View::FRONT)));
        assert!(is_fine(&root, cx));

        let at = cx.debug_bounds("file-viewer-model").unwrap().center();
        let at = at.map(|side| side.round());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        // The Viewer alone is drawn again for it, and not what is behind: a panel lays all lines of a file out anew.
        let (all, viewer) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let (of_all, of_viewer) = (all.clone(), viewer.clone());
        let telling = cx.update(|_, cx| {
            let overlays = root.read(cx).parts.overlays.clone();
            [
                cx.observe(&root, move |_, _| of_all.set(of_all.get() + 1)),
                cx.observe(&overlays, move |_, _| of_viewer.set(of_viewer.get() + 1)),
            ]
        });
        cx.simulate_mouse_move(at + point(px(60.), px(20.)), MouseButton::Left, Modifiers::none());
        let turned = View::FRONT.turned([60., 20.]);
        assert_eq!(looked_at(&root, cx), (turned, Some(turned)));
        assert_eq!(
            (all.get(), viewer.get()),
            (0, 2),
            "as it is turned, and as the picture is there"
        );
        // macOS tells where the pointer is again and again as a button is held: nothing is made anew for that.
        viewer.set(0);
        cx.simulate_mouse_move(at + point(px(60.), px(20.)), MouseButton::Left, Modifiers::none());
        assert_eq!((all.get(), viewer.get()), (0, 0));
        drop(telling);
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        cx.simulate_mouse_move(at, None, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx), (turned, Some(turned)), "it is let go of");
        assert!(is_fine(&root, cx));

        // Let go of outside the window, which is not told.
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        cx.simulate_mouse_move(at + point(px(10.), px(0.)), None, Modifiers::none());
        redraw(&root, cx);
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx), (turned, Some(turned)), "it is let go of");

        for (button, view) in [
            ("file-viewer-front", View::FRONT),
            ("file-viewer-top", View::TOP),
            ("file-viewer-side", View::SIDE),
        ] {
            click(&root, cx, button);
            assert_eq!(looked_at(&root, cx), (view, Some(view)), "{button}");
        }

        let turned = |lines: f32| ScrollEvent {
            position: at,
            delta: ScrollDelta::Lines(point(0., lines)),
            ..ScrollEvent::default()
        };
        cx.simulate_event(turned(3.));
        redraw(&root, cx);
        let (view, there) = looked_at(&root, cx);
        assert!(view != View::SIDE && there == Some(view), "the wheel zooms it");
        cx.simulate_event(turned(-9.));
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx).0, View::SIDE, "back to where it fits");
        let pinched = |delta: f32| PinchEvent {
            position: at,
            delta,
            modifiers: Modifiers::none(),
            phase: TouchPhase::Moved,
        };
        cx.simulate_event(pinched(0.5));
        redraw(&root, cx);
        let (view, there) = looked_at(&root, cx);
        assert!(view != View::SIDE && there == Some(view), "two fingers do too");
        cx.simulate_event(pinched(-0.5));
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx).0, View::SIDE);
    }

    // How near that is, the picture tells.
    #[test]
    fn a_model_is_turned_about_what_is_seen_where_it_is_pressed() {
        // A sheet, and a smaller one far in front of its lower left.
        const OPEN: &str =
            "v 0 0 0\nv 40 0 0\nv 40 12 0\nv 0 12 0\nv 0 0 30\nv 15 0 30\nv 0 12 30\nf 1 2 3 4\nf 5 6 7\n";
        let hub = hub(&[("open.obj", OPEN)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", OPEN));
        cx.simulate_resize(size(px(900.), px(500.)));
        sent(&root, cx, "/repo/open.obj");
        click(&root, cx, "sent-file-chip");
        let within = cx.debug_bounds("file-viewer-model").unwrap();
        // How long 1 of the file is once the model is twice as large as it fits.
        let one = within.size.width.min(within.size.height) * (0.95 * 2. / 40f32.hypot(12.).hypot(30.));
        let looked = [point(px(0.), px(0.)), point(one * -10., one * 5.)].map(|aside| {
            click(&root, cx, "file-viewer-front");
            cx.simulate_event(PinchEvent {
                position: within.center(),
                delta: 1.,
                modifiers: Modifiers::none(),
                phase: TouchPhase::Started,
            });
            redraw(&root, cx);
            let at = within.center() + aside;
            let to = at + point(px(60.), px(20.));
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
            redraw(&root, cx);
            looked_at(&root, cx).0
        });
        assert_ne!(looked[0], looked[1]);
    }

    // Stretched to the box, the model would be out of shape until it is drawn again.
    #[test]
    fn a_model_keeps_its_shape_as_the_window_is_made_wider() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        cx.simulate_resize(size(px(900.), px(500.)));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        let bounds = |cx: &mut VisualTestContext| {
            ["file-viewer-model-drawn", "file-viewer-model"].map(|part| cx.debug_bounds(part).unwrap())
        };
        let near = |a: Pixels, b: Pixels| (a - b).abs() < px(1.);
        let shape = |of: Bounds<Pixels>| of.size.width / of.size.height;
        for wide in [1200., 800.] {
            let [before, _] = bounds(cx);
            // The window has drawn itself, and no new picture is there.
            cx.simulate_resize(size(px(wide), px(500.)));
            let [picture, within] = bounds(cx);
            assert!((shape(within) - shape(before)).abs() > 0.1);
            assert!(
                (shape(picture) - shape(before)).abs() < 0.01,
                "{picture:?}, not as {before:?}"
            );
            assert!(
                near(picture.center().x, within.center().x) && near(picture.center().y, within.center().y),
                "{picture:?} in {within:?}"
            );
            redraw(&root, cx);
            let [picture, within] = bounds(cx);
            assert!(near(picture.size.width, within.size.width) && near(picture.size.height, within.size.height));
        }
    }

    // As a touchpad's tap, which is over before the window has drawn that the button went down.
    #[test]
    fn a_model_pressed_and_let_go_of_at_once_is_not_dragged() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        cx.simulate_resize(size(px(900.), px(500.)));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        let at = cx.debug_bounds("file-viewer-model").unwrap().center();
        let at = at.map(|side| side.round());
        cx.update(|window, cx| {
            let down = MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            };
            let up = MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::none(),
                click_count: 1,
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
        });
        redraw(&root, cx);
        cx.simulate_mouse_move(at + point(px(60.), px(20.)), MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx), (View::FRONT, Some(View::FRONT)));
    }

    // As the Viewer's other buttons.
    #[test]
    fn the_ways_to_look_at_a_model_are_come_to_and_pressed_by_the_keys() {
        let hub = hub(&[("block.obj", BLOCK)]);
        READER.set(Some(|| reads_model("obj", BLOCK)));
        let text = format!("見て\n@{ATTACHED}block.obj");
        let entries = json!([{"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]}]);
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, entries, json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        cx.simulate_resize(size(px(900.), px(500.)));
        tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
        press_and_let_go(&root, cx, "enter");
        hub_answered(&root, cx);
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer-model-drawn"));
        for button in [
            "front",
            "top",
            "side",
            "open-elsewhere",
            "save",
            "close",
            "front",
            "top",
        ] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:{button}"));
        }
        press_and_let_go(&root, cx, "space");
        settle(&root, cx);
        assert_eq!(looked_at(&root, cx), (View::TOP, Some(View::TOP)));
        assert_eq!(at(&root, cx), "viewer:top", "it keeps the keys");
        tab(&root, cx, true);
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        assert_eq!(looked_at(&root, cx), (View::FRONT, Some(View::FRONT)));

        // Nor does a pinch need the pointer moved after a key.
        let over = cx.debug_bounds("file-viewer-model").unwrap().center();
        cx.simulate_event(PinchEvent {
            position: over,
            delta: 1.,
            ..PinchEvent::default()
        });
        settle(&root, cx);
        let (view, there) = looked_at(&root, cx);
        assert!(view != View::FRONT && there == Some(view), "two fingers zoom it");
    }

    #[test]
    fn what_is_under_a_model_tells_more_of_itself_by_the_pointer() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        for (part, says) in [
            ("file-viewer-size 縦 30 × 横 40 × 高さ 12", "上の向きは y"),
            ("file-viewer-front", "正面"),
            ("file-viewer-top", "上から"),
            ("file-viewer-side", "右から"),
        ] {
            let said = tooltip::said_over(cx, part).map(|(said, _)| said);
            assert!(
                said.as_ref().is_some_and(|said| said.contains(says)),
                "{part}: {said:?}"
            );
        }
    }

    // #732, condition 1: of a floor, nothing is seen from the front.
    #[test]
    fn a_model_with_no_height_is_looked_at_first_from_above() {
        const FLOOR: &str = "v 0 0 0\nv 4 0 0\nv 4 0 3\nv 0 0 3\nf 1 2 3 4\n";
        let hub = hub(&[("floor.obj", FLOOR)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", FLOOR));
        sent(&root, cx, "/repo/floor.obj");
        click(&root, cx, "sent-file-chip");
        assert_eq!(looked_at(&root, cx), (View::TOP, Some(View::TOP)));
        for button in ["file-viewer-front", "file-viewer-side"] {
            click(&root, cx, button);
            assert_eq!(
                looked_at(&root, cx).0,
                View::TOP,
                "nothing would be there from {button}"
            );
        }
    }

    // #732, condition 5: however long the model takes to be drawn, the window is not what draws it. That one of a million
    // triangles is read apart from it too is tried in `tests/file_viewer.rs`.
    #[test]
    fn the_window_goes_on_while_a_model_is_drawn() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| pane.look_as(View::TOP));
            let pane = model_pane(root);
            assert!(pane.is_drawing());
            assert_eq!(
                pane.drawn_view(),
                Some(View::FRONT),
                "it has not waited for the picture"
            );
            root.close_viewer(cx);
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
    }

    // #732, condition 5: the picture that is given up is not the last one.
    #[test]
    fn a_model_turned_as_its_fine_picture_is_drawn_is_drawn_as_it_is_then() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| pane.look_as(View::TOP));
        });
        while !root.read_with(cx, |root, _| model_pane(root).is_drawing_finely()) {
            assert!(cx.executor().tick(), "the fine picture is drawn after the rough one");
        }
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| pane.look_as(View::SIDE));
        });
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx), (View::SIDE, Some(View::SIDE)));
        assert!(is_fine(&root, cx));
    }

    // As one of large triangles, thousands of them one over another. That long is not waited for here.
    #[test]
    fn a_model_that_takes_too_long_to_draw_stays_as_it_was_or_is_said_to() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        cx.simulate_resize(size(px(900.), px(500.)));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| pane.look_as(View::TOP));
            root.viewed_model_took_too_long(cx);
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-model-drawn"));
        assert_eq!(
            looked_at(&root, cx),
            (View::FRONT, Some(View::FRONT)),
            "it is turned from what is seen"
        );
        // Looked at another way by then, it is drawn that way.
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| pane.look_as(View::TOP));
            root.change_viewed_model(cx, |pane| pane.look_as(View::SIDE));
            root.viewed_model_took_too_long(cx);
        });
        redraw(&root, cx);
        assert_eq!(looked_at(&root, cx), (View::SIDE, Some(View::SIDE)));
        // Without the fine picture the rough one stays, and the other is not begun again as the model is pressed.
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| pane.look_as(View::TOP));
        });
        while !root.read_with(cx, |root, _| model_pane(root).is_drawing_finely()) {
            assert!(cx.executor().tick(), "the fine picture is drawn after the rough one");
        }
        root.update(cx, |root, cx| {
            root.viewed_model_took_too_long(cx);
            root.change_viewed_model(cx, |_| {});
            assert!(!model_pane(root).is_drawing());
        });
        assert_eq!(looked_at(&root, cx), (View::TOP, Some(View::TOP)));
        // Nor is it drawn for a larger box, but after it was looked at another way: what is seen would be that way still.
        cx.simulate_resize(size(px(1200.), px(500.)));
        root.update(cx, |root, cx| {
            root.viewed_model_took_too_long(cx);
            assert!(!model_pane(root).is_drawing());
        });
        for view in [View::SIDE, View::TOP] {
            root.update(cx, |root, cx| root.change_viewed_model(cx, |pane| pane.look_as(view)));
            redraw(&root, cx);
            assert_eq!(looked_at(&root, cx), (view, Some(view)));
        }
        // What is held stays where it is seen also when it was zoomed meanwhile, and is seen as before.
        let within = cx.debug_bounds("file-viewer-model").unwrap();
        let twice_as_large = PinchEvent {
            position: within.center(),
            delta: 1.,
            modifiers: Modifiers::none(),
            phase: TouchPhase::Started,
        };
        let turned = [false, true].map(|zoomed| {
            click(&root, cx, "file-viewer-front");
            cx.simulate_event(twice_as_large.clone());
            redraw(&root, cx);
            let at = within.center() + point(px(90.), px(30.));
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            if zoomed {
                let there = PinchEvent {
                    position: at,
                    ..twice_as_large.clone()
                };
                cx.update(|window, cx| {
                    window.dispatch_event(PlatformInput::Pinch(there), cx);
                });
                root.update(cx, |root, cx| root.viewed_model_took_too_long(cx));
            }
            let to = at + point(px(40.), px(0.));
            cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
            redraw(&root, cx);
            looked_at(&root, cx).0
        });
        assert_eq!(turned[0], turned[1]);

        let Contents::Model(model) = read_obj(BLOCK.into()) else {
            panic!("it is a model");
        };
        root.update(cx, |root, cx| {
            root.change_viewed_model(cx, |pane| *pane = ModelPane::new(*model));
        });
        assert!(
            drawn(cx, "file-viewer-said 読み込み中…"),
            "until the first picture is there"
        );
        root.update(cx, |root, cx| root.viewed_model_took_too_long(cx));
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-said 形が複雑すぎるので、表示できません。"));
    }

    // #732, conditions 3 and 4.
    #[test]
    fn what_a_glb_is_measured_in_is_told_and_that_a_picture_of_it_is_missing() {
        let hub = hub(&[("a.glb", "glTF")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("glb", glb_sheets(b"no picture")));
        sent(&root, cx, "/repo/a.glb");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-pictures-missing"));
        let said = tooltip::said_over(cx, "file-viewer-size 縦 1 × 横 2 × 高さ 1 m").map(|(said, _)| said);
        assert!(
            said.as_ref().is_some_and(|said| said.contains("m と読んで")),
            "{said:?}"
        );
    }

    // #732, condition 6.
    #[test]
    fn a_broken_model_is_said_to_be_so_and_the_next_one_opens() {
        let hub = hub(&[("a.glb", "glTF"), ("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("glb", "glTF"));
        sent(&root, cx, "/repo/a.glb");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-said ファイルが壊れているので、開けませんでした。"
        ));
        assert!(drawn(cx, "file-viewer-save"));
        close(&root, cx);

        READER.set(Some(|| reads_model("obj", BLOCK)));
        sent(&root, cx, "/repo/block.obj");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer-model-drawn"));
    }

    // #732, condition 1: also when what is in it is a text, which the panel has under the Viewer.
    #[test]
    fn a_model_in_text_opens_from_the_panel_which_keeps_the_text() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        let file = json!({"path": "block.obj", "size": BLOCK.len(), "mtime": 1, "text": BLOCK, "writable": true});
        root.update(cx, |root, cx| {
            root.open_file("block.obj".into(), cx);
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-model-drawn"));
        close(&root, cx);
        assert!(drawn(cx, "panel-file-text"));
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(cx, "file-viewer-model-drawn"));
        close(&root, cx);
        cx.update(|window, _| window.activate_window());
        tab_until(&root, cx, |at| at == "files:panel-file-viewer");
        press_and_let_go(&root, cx, "enter");
        hub_answered(&root, cx);
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer-model-drawn"), "the keys press it too");
    }

    // As the points of a scan, or what Git LFS keeps in the place of a file: the Viewer would lie over the text only to
    // say why nothing of it is seen.
    #[test]
    fn a_text_with_no_surface_in_it_stays_in_the_panel() {
        const POINTS: &str = "# a scan\nv 0 0 0\nv 1 0 0\nv 0 1 0\nl 1 2\n";
        const KEPT: &str = "version https://git-lfs.github.com/spec/v1\noid sha256:4d7a\nsize 12345\n";
        for (name, text) in [("scan.obj", POINTS), ("block.stl", KEPT), ("block.glb", KEPT)] {
            let hub = hub(vec![(name, text)].leak());
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || reads_model("obj", POINTS));
            let file = json!({"path": name, "size": text.len(), "mtime": 1, "text": text, "writable": true});
            root.update(cx, |root, cx| {
                root.open_file(name.into(), cx);
                root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
                cx.notify();
            });
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer"), "{name}");
            assert!(drawn(cx, "panel-file-text"), "{name}");
            click(&root, cx, "panel-file-viewer");
            assert!(
                drawn(cx, "file-viewer-said 3D の形（面）が入っていないので、表示できません。"),
                "{name}: pressed, it says why"
            );
        }
    }

    // What was being written in it before is there again as the panel comes back to it.
    #[test]
    fn a_model_in_text_does_not_open_over_its_editor() {
        let hub = hub(&[("block.obj", BLOCK)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_model("obj", BLOCK));
        let file = json!({"path": "block.obj", "size": BLOCK.len(), "mtime": 1, "text": BLOCK, "writable": true});
        root.update(cx, |root, cx| {
            root.open_file("block.obj".into(), cx);
            root.write_file_for_test("block.obj", "v 0 0 0", cx);
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            cx.notify();
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
        click(&root, cx, "panel-file-viewer");
        assert!(drawn(cx, "file-viewer-model-drawn"));
    }

    /// A process that reads a workbook of two sheets, as `excel.rs` answers one: a cell starts with DEL, or with
    /// U+0080 when it has a number.
    fn two_sheets() -> Command {
        sh(r#"cat > /dev/null
            names='"names":["売上","内訳"]'
            if [ "$0" = 0 ]; then
                printf '{"sheet":{%s,"table":{"rows":["\177題","\177日付\302\200¥1,980"],"widths":[194,362],' "$names"
                printf '"merged":[{"top":0,"left":0,"bottom":0,"right":1}],"cut":false}}}'
            else
                printf '{"sheet":{%s,"table":{"rows":["\177second"],"widths":[330,0],"merged":[],"cut":true}}}' "$names"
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

    #[test]
    fn a_sheet_starts_at_the_left_on_screens_read_from_the_right_too() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::ARABIC);
        let (_, cx) = opened(&mut app, &hub, two_sheets);
        let [row, a, b] = ["file-viewer-row 2", "file-viewer-column A", "file-viewer-column B"]
            .map(|name| cx.debug_bounds(name).unwrap().left());
        assert!(row < a && a < b, "{row:?} {a:?} {b:?}");
    }

    #[test]
    fn a_csv_starts_at_the_left_on_screens_read_from_the_right_too() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::ARABIC);
        let (root, cx) = window(&mut app, &hub, no_text);
        let (path, text) = fruit().into_iter().next().unwrap();
        read_in_panel(&root, cx, path, &text);
        let [name, count] = ["file-viewer-heading 品名", "file-viewer-heading 個数"]
            .map(|heading| cx.debug_bounds(heading).unwrap().left());
        assert!(name < count, "{name:?} {count:?}");
    }

    #[test]
    fn a_sound_goes_from_left_to_right_on_screens_read_from_the_right_too() {
        let hub = hub(&[("a.mp3", "ID3")]);
        let mut app = TestAppContext::single();
        gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::ARABIC);
        let (root, cx) = with_sound(&mut app, &hub);
        press_wave(&root, cx, 0.25);
        assert!(drawn(cx, "player-time 0:02 / 0:10"));
        let [play, volume] = ["player-play", "player-volume"].map(|name| cx.debug_bounds(name).unwrap().left());
        assert!(play < volume, "{play:?} {volume:?}");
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
                    printf "],\"widths\":[300],\"merged\":[],\"cut\":false}}}"
                }'"#)
        });
        assert!(drawn(cx, "file-viewer-cell A1 r1"));
        assert!(!drawn(cx, "file-viewer-cell A100 r100"));
        let heading = cx.debug_bounds("file-viewer-column A").unwrap();

        let table = cx.debug_bounds("file-viewer-table").unwrap();
        let scroll = |cx: &mut VisualTestContext, by: f32| {
            cx.simulate_event(ScrollEvent {
                position: table.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..ScrollEvent::default()
            });
        };
        scroll(cx, -24. * 50_000.);
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A50001 r50001"));
        assert!(drawn(cx, "file-viewer-row 50001"));
        assert!(!drawn(cx, "file-viewer-cell A1 r1"));
        assert!(!drawn(cx, "file-viewer-cell A50100 r50100"));
        assert_eq!(cx.debug_bounds("file-viewer-column A").unwrap(), heading);

        // So far down, f32 has no smaller step than 0.125: a slow scroll moves the table all the same.
        let down = |cx: &mut VisualTestContext| -cx.debug_bounds("file-viewer-cell A50001 r50001").unwrap().top();
        let before = down(cx);
        for _ in 0..40 {
            scroll(cx, -0.05);
        }
        assert_eq!(down(cx) - before, px(2.), "it is drawn there by itself");

        // The keys go on from the cell picked, and the table scrolls to the one they come to.
        cx.simulate_keystrokes("pagedown pagedown down");
        redraw(&root, cx);
        let row = 1 + root.read_with(cx, |root, cx| {
            root.viewed_table(cx).expect("the table is read").read(cx).place().0.0
        });
        assert!((20..200).contains(&row), "two pages down: {row}");
        for shown in ["cell", "picked"] {
            assert!(
                drawn(cx, format!("file-viewer-{shown} A{row} r{row}").leak()),
                "{shown} {row}"
            );
        }

        // With the palette over it, it stays where it is.
        scroll(cx, -24. * 50_000.);
        root.update(cx, |root, cx| root.overlay.as_mut(cx).open_palette());
        redraw(&root, cx);
        let place = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| root.viewed_table(cx).unwrap().read(cx).place().1)
        };
        let before = place(cx);
        assert!(before.y < px(-24. * 50_000.), "{before:?}");
        for _ in 0..40 {
            scroll(cx, -0.05);
        }
        assert_eq!(place(cx), before);
    }

    // Condition 7 of #709.
    #[test]
    fn the_cell_pressed_is_copied() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        click(&root, cx, "file-viewer-cell B2 ¥1,980");
        assert!(drawn(cx, "file-viewer-picked B2 ¥1,980"));
        assert_eq!(copied(cx).as_deref(), Some("¥1,980"));

        // Pressed at its end, over a column it has no text in, a merged cell is the one it starts in.
        let title = cx.debug_bounds("file-viewer-cell A1 題").unwrap();
        cx.simulate_click(point(title.right() - px(5.), title.center().y), Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-picked A1 題"));
        assert_eq!(copied(cx).as_deref(), Some("題"));
    }

    // The tab of the sheet shown takes the focus from a press itself, of any button: ← and → then went to other sheets.
    #[test]
    fn the_keys_go_from_cell_to_cell_after_the_tab_of_the_sheet_shown_is_pressed() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        for button in [MouseButton::Left, MouseButton::Right] {
            click(&root, cx, "file-viewer-cell A2 日付");
            let tabs = cx.debug_bounds("file-viewer-sheets").expect("the tabs are drawn");
            let first = point(tabs.left() + px(15.), tabs.center().y);
            cx.simulate_mouse_down(first, button, Modifiers::none());
            cx.simulate_mouse_up(first, button, Modifiers::none());
            redraw(&root, cx);
            press_and_let_go(&root, cx, "right");
            assert!(drawn(cx, "file-viewer-picked B2 ¥1,980"), "{button:?}");
        }
    }

    // Condition 7 of #709: Ctrl+C copies the cell picked with the focus on any part of the Viewer.
    #[test]
    fn the_keys_alone_go_from_cell_to_cell_and_from_sheet_to_sheet() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's", "as the mouse opened it");
        assert_eq!(copied(cx).as_deref(), Some("題"));
        for control in [
            "viewer:close",
            "viewer:table",
            "viewer:picked",
            "viewer:sheets",
            "viewer:open-elsewhere",
            "viewer:save",
            "viewer:close",
            "viewer:table",
        ] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), control);
        }
        press_and_let_go(&root, cx, "down");
        assert!(drawn(cx, "file-viewer-picked A2 日付"));
        let corners = focus_ring::drawn::last_corners().expect("the table is ringed");
        assert_eq!(
            [corners.top_left, corners.bottom_left],
            [px(theme::RADIUS_XL - 1.), px(0.)],
            "within the round corners of the box, which gpui does not cut it to"
        );
        press_and_let_go(&root, cx, "right");
        assert_eq!(copied(cx).as_deref(), Some("¥1,980"));

        tab(&root, cx, false);
        press_and_let_go(&root, cx, "up");
        assert_eq!(at(&root, cx), "viewer:table", "a text all in view scrolls for no key");
        assert!(drawn(cx, "file-viewer-picked A1 題"));
        press_and_let_go(&root, cx, "down");

        tab(&root, cx, false);
        tab(&root, cx, false);
        press_and_let_go(&root, cx, "right");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A1 second"));
        assert_eq!(at(&root, cx), "viewer:sheets", "it keeps the keys");
        assert_eq!(copied(cx).as_deref(), Some("second"));
        tab(&root, cx, true);
        press_and_let_go(&root, cx, "right");
        assert!(drawn(cx, "file-viewer-picked B1 "));
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into()));
        cx.simulate_keystrokes("ctrl-c");
        let kept = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(kept.as_deref(), Some("before"), "an empty cell copies nothing");
        tab(&root, cx, false);
        press_and_let_go(&root, cx, "left");
        assert!(
            drawn(cx, "file-viewer-picked B2 ¥1,980"),
            "the first sheet is as it was left"
        );
    }

    #[test]
    fn the_tab_of_the_sheet_shown_stays_in_view_as_the_window_is_made_narrower() {
        fn forty_one_sheets() -> Command {
            sh(r#"cat > /dev/null
                names=$(printf '"2026年の%s月",' $(seq 40))
                printf '{"sheet":{"names":[%s"計"],"table":{"rows":["\177題"],"widths":[194],' "$names"
                printf '"merged":[],"cut":false}}}'"#)
        }
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, forty_one_sheets);
        tab_until(&root, cx, |at| at == "viewer:sheets");
        press_and_let_go(&root, cx, "end");
        settle(&root, cx);
        for width in [1400., 800.] {
            cx.simulate_resize(size(px(width), px(900.)));
            redraw(&root, cx);
            let [stage, tabs] = ["file-viewer-stage", "file-viewer-sheets"].map(|name| cx.debug_bounds(name).unwrap());
            assert!(tabs.left() < stage.left(), "there is no room for them all: {width}");
            assert!(tabs.right() <= stage.right(), "the last is in view: {width}");
        }
    }

    // 「保存」 gives up the focus as the working server goes offline: the window has the keys then.
    #[test]
    fn the_keys_go_from_cell_to_cell_once_the_button_they_were_on_is_disabled() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        cx.update(|window, _| window.activate_window());
        click(&root, cx, "file-viewer-cell A2 日付");
        tab_until(&root, cx, |at| at == "viewer:save");
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![machine(false)].into();
            cx.notify();
        });
        settle(&root, cx);
        assert!(!at(&root, cx).starts_with("viewer:"), "{}", at(&root, cx));
        press_and_let_go(&root, cx, "right");
        assert!(drawn(cx, "file-viewer-picked B2 ¥1,980"));
        assert_eq!(at(&root, cx), "viewer:table");
    }

    // Excel has at most 32,767 characters in a cell. Another program may write more.
    #[test]
    fn the_start_of_a_text_longer_than_excel_has_is_shown_and_all_of_it_copied() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (_root, cx) = opened(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                awk 'BEGIN {
                    printf "{\"sheet\":{\"names\":[\"a\"],\"table\":{\"rows\":[\"\177"
                    for (i = 1; i <= 40000; i++) printf "a"
                    printf "\"],\"widths\":[4000],\"merged\":[],\"cut\":false}}}"
                }'"#)
        });
        let shown = format!("file-viewer-picked A1 {}…", "a".repeat(32_767));
        assert!(drawn(cx, shown.leak()));
        assert_eq!(copied(cx).map(|text| text.len()), Some(40_000));
    }

    #[test]
    fn the_keys_scroll_the_text_of_a_cell_with_more_lines_than_there_is_room_for() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                printf '{"sheet":{"names":["a"],"table":{"rows":["\1771\\n2\\n3\\n4\\n5\\n6","\177\177next"],'
                printf '"widths":[300,300],"merged":[{"top":0,"left":0,"bottom":0,"right":1}],"cut":false}}}'"#)
        });
        let top = |cx: &mut VisualTestContext| f32::from(cx.debug_bounds("file-viewer-picked-text").unwrap().top());
        let first = top(cx);
        let text = cx.debug_bounds("file-viewer-picked-text").unwrap();
        cx.simulate_event(ScrollEvent {
            position: text.origin + point(px(5.), px(5.)),
            delta: ScrollDelta::Pixels(point(px(-30.), px(0.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        assert_eq!(top(cx), first, "a move across does not scroll it down");
        tab_until(&root, cx, |at| at == "viewer:picked");
        // Six lines of 20px, two of them in view.
        for (key, scrolled) in [
            ("down", 20.),
            ("pagedown", 60.),
            ("pagedown", 80.),
            ("up", 60.),
            ("home", 0.),
            ("end", 80.),
        ] {
            press_and_let_go(&root, cx, key);
            assert_eq!((first - top(cx)).round(), scrolled, "{key}");
        }
        assert_eq!(at(&root, cx), "viewer:picked");

        tab(&root, cx, true);
        press_and_let_go(&root, cx, "right");
        assert_eq!(
            (first - top(cx)).round(),
            80.,
            "still in the cell merged over both columns"
        );
        press_and_let_go(&root, cx, "down");
        assert!(drawn(cx, "file-viewer-picked B2 next"));
        assert_eq!(top(cx), first, "another cell is read from its first line");
    }

    // A file opened by a key leaves what was picked of the conversation picked, under the Viewer.
    #[test]
    fn a_cell_is_copied_and_not_what_was_picked_of_the_conversation_before() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, two_sheets);
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": "前の段落。"}]});
        said(&root, cx, serde_json::from_value(entry).expect("an entry"));
        let picks = root.read_with(cx, |root, _| root.detail_ref().unwrap().text_picks.clone());
        let word = picks.place_in("前の段落。", 0).expect("the paragraph is drawn");
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: word,
            modifiers: Modifiers::none(),
            click_count: 3,
            first_mouse: false,
        });
        cx.simulate_mouse_up(word, MouseButton::Left, Modifiers::none());
        let before = root.read_with(cx, |root, cx| root.picked_text(cx));
        assert_eq!(before.as_deref(), Some("前の段落。"));

        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/book.xlsx".into(), "book.xlsx".into(), None, cx)
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-picked A1 題"));
        assert_eq!(copied(cx).as_deref(), Some("題"));
    }

    // Condition 8 of #709.
    #[test]
    fn a_workbook_that_is_refused_says_why_and_the_app_goes_on() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, || {
            sh(r#"cat > /dev/null; printf '{"refused":"viewer-excel-locked"}'"#)
        });
        assert!(drawn(
            cx,
            "file-viewer-said パスワードなどで保護されているので、開けません。"
        ));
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
        // The file is open: it is this sheet alone that is not.
        assert!(drawn(
            cx,
            "file-viewer-sheet-said このシートは読めませんでした。「別のアプリで開く」で開いてください。"
        ));
        click_tab(&root, cx, true);
        assert!(drawn(cx, "file-viewer-cell A1 題"));
        // Its tab reads it again, also pressed while it is the one shown.
        click_tab(&root, cx, false);
        assert!(!drawn(cx, "file-viewer-cell A1 second"));
        READER.set(Some(two_sheets));
        click_tab(&root, cx, false);
        assert!(drawn(cx, "file-viewer-cell A1 second"));
    }

    // The sheets read are let go of once they are large together.
    #[test]
    fn a_sheet_let_go_of_is_read_again_and_is_as_it_was_left() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        click(&root, cx, "file-viewer-cell B2 ¥1,980");
        click_tab(&root, cx, false);
        root.update(cx, |root, cx| root.viewed_sheets().unwrap().let_go(0, cx));
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A1 second"), "not the one shown");
        READER.set(Some(|| sh("kill -SEGV $$")));
        click_tab(&root, cx, true);
        assert!(!drawn(cx, "file-viewer-table"), "it is read again");
        READER.set(Some(two_sheets));
        click_tab(&root, cx, true);
        assert!(drawn(cx, "file-viewer-picked B2 ¥1,980"));
    }

    #[test]
    fn another_tab_pressed_stops_what_reads_the_sheet() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        root.update(cx, |root, cx| {
            root.show_viewed_sheet(1, cx);
            let stop = root.viewed_sheets().unwrap().reading().expect("it is read");
            assert!(!stop.load(Ordering::Relaxed));
            root.show_viewed_sheet(0, cx);
            assert!(stop.load(Ordering::Relaxed));
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A1 題"));
        click_tab(&root, cx, false);
        assert!(drawn(cx, "file-viewer-cell A1 second"), "it can be read again");
    }

    #[test]
    fn the_tab_the_keys_come_to_is_in_view_where_there_are_many() {
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                printf '{"sheet":{"names":["a"'
                for sheet in $(seq 2 40); do printf ',"%s 枚めのシート"' "$sheet"; done
                printf '],"table":{"rows":["\177%s"],"widths":[300],"merged":[],"cut":false}}}' "$0""#)
        });
        cx.update(|window, _| window.activate_window());
        let tabs = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-sheets").expect("the tabs are drawn");
        assert!(tabs(cx).right() > px(1400.), "past the window");
        tab_until(&root, cx, |at| at == "viewer:sheets");
        press_and_let_go(&root, cx, "end");
        settle(&root, cx);
        assert!(drawn(cx, "file-viewer-cell A1 39"));
        assert!(tabs(cx).right() <= px(1400.), "{:?}", tabs(cx));
        press_and_let_go(&root, cx, "home");
        settle(&root, cx);
        assert!(tabs(cx).left() >= px(0.), "{:?}", tabs(cx));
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

    /// A window with the message box, which the keys go back to from a part of the panel that does not keep them.
    fn beside_the_box<'a>(app: &'a mut TestAppContext, hub: &Server) -> (Entity<Root>, &'a mut VisualTestContext) {
        READER.set(Some(no_text));
        let (root, cx) = session(app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            root.connection.move_for_test(hub.url.clone());
        });
        (root, cx)
    }

    // In a window too narrow for both, the panel is over the conversation, and keeps the mouse from the window's own.
    #[test]
    fn a_cell_of_the_panel_over_the_conversation_pressed_after_a_key_has_the_table_not_ringed() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = beside_the_box(&mut app, &hub);
        cx.simulate_resize(size(px(900.), px(700.)));
        read_in_panel(&root, cx, "a.csv", FRUIT);
        let ringed = |cx: &mut VisualTestContext| {
            assert_eq!(at(&root, cx), "files:table");
            cx.update(|window, cx| {
                let focus = window.focused(cx).expect("the table has the focus");
                focus_visible(&focus, window, cx)
            })
        };
        click(&root, cx, "file-viewer-cell B2 10");
        press_and_let_go(&root, cx, "down");
        assert!(drawn(cx, "file-viewer-picked 3 行め · 個数 9"));
        assert!(ringed(cx), "moved in by a key");
        click(&root, cx, "file-viewer-cell B2 10");
        assert!(!ringed(cx), "pressed by the mouse");
    }

    // Condition 4, by the keys. Tab comes to one of the headings, that of the cell picked.
    #[test]
    fn a_heading_is_come_to_and_pressed_by_the_keys_alone() {
        let hub = hub(&[("a.csv", FRUIT)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(csv::read, FRUIT));
        sent(&root, cx, "/repo/a.csv");
        click(&root, cx, "sent-file-chip");
        for control in ["viewer:close", "viewer:table", "viewer:picked", "viewer:heading"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), control);
        }
        press_and_let_go(&root, cx, "right");
        assert_eq!(at(&root, cx), "viewer:heading", "the arrows go along the headings");
        assert!(drawn(cx, "file-viewer-picked 2 行め · 個数 10"));
        for (key, order) in [("enter", [3, 2, 5, 4]), ("space", [5, 2, 3, 4])] {
            press_and_let_go(&root, cx, key);
            settle(&root, cx);
            assert_eq!(rows_drawn(cx), order, "{key}");
        }
        press_and_let_go(&root, cx, "down");
        assert_eq!(at(&root, cx), "viewer:table", "the others go to the cells");
        assert!(drawn(cx, "file-viewer-picked 3 行め · 個数 9"));
        let corners = focus_ring::drawn::last_corners().expect("the table is ringed");
        assert_eq!(
            [corners.top_left, corners.bottom_left],
            [px(theme::RADIUS_XL - 1.); 2],
            "nothing is under it in its box, as the tabs are under a sheet"
        );
        tab(&root, cx, false);
        tab(&root, cx, false);
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:show-drawn");
    }

    // The window has the keys then, and no part of the Viewer.
    #[test]
    fn the_arrows_go_from_cell_to_cell_as_soon_as_the_mouse_opened_the_file() {
        let hub = hub(&[("a.csv", FRUIT)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(csv::read, FRUIT));
        sent(&root, cx, "/repo/a.csv");
        for (key, picked) in [
            ("right", "file-viewer-picked 2 行め · 個数 10"),
            ("down", "file-viewer-picked 3 行め · 品名 みかん"),
        ] {
            click(&root, cx, "sent-file-chip");
            assert_eq!(at(&root, cx), "the window's");
            press_and_let_go(&root, cx, key);
            assert!(drawn(cx, picked), "{key}");
            assert_eq!(at(&root, cx), "viewer:table", "{key}");
            close(&root, cx);
        }
    }

    // Its bar keeps the press from it, and the Viewer took the focus off it before.
    #[test]
    fn the_keys_scroll_the_text_of_the_cell_whose_scrollbar_was_pressed() {
        const LINES: &str = "品名,個数\n\"1\n2\n3\n4\n5\n6\",10\nみかん,9\n";
        let hub = hub(&[("a.csv", LINES)]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(csv::read, LINES));
        sent(&root, cx, "/repo/a.csv");
        click(&root, cx, "sent-file-chip");
        let top = |cx: &mut VisualTestContext| f32::from(cx.debug_bounds("file-viewer-picked-text").unwrap().top());
        let first = top(cx);
        for focused in ["viewer:picked", "viewer:table"] {
            tab_until(&root, cx, |at| at == focused);
            let thumb = thumbs_on("file-viewer-picked-text").expect("more lines than there is room for")[0];
            cx.simulate_click(thumb.center(), Modifiers::none());
            redraw(&root, cx);
            assert_eq!(at(&root, cx), "viewer:picked", "from {focused}");
            press_and_let_go(&root, cx, "end");
            assert_eq!((first - top(cx)).round(), 80., "from {focused}");
            press_and_let_go(&root, cx, "home");
            assert_eq!(top(cx), first, "from {focused}");
        }
    }

    // The column may have been scrolled away since its cell was picked.
    #[test]
    fn the_heading_the_keys_come_to_is_scrolled_into_view() {
        let row = |cell: &str| (0..60).map(|i| format!("{cell}{i}")).collect::<Vec<_>>().join(",");
        let text = format!("{}\n{}\n", row("列"), row("値"));
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = beside_the_box(&mut app, &hub);
        read_in_panel(&root, cx, "a.csv", &text);
        click(&root, cx, "file-viewer-cell A2 値0");
        let table = cx.debug_bounds("file-viewer-table").unwrap();
        cx.simulate_event(ScrollEvent {
            position: table.center(),
            delta: ScrollDelta::Pixels(point(px(-2000.), px(0.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-cell A2 値0"));
        tab(&root, cx, false);
        tab(&root, cx, false);
        redraw(&root, cx);
        assert_eq!(at(&root, cx), "files:heading");
        assert!(drawn(cx, "file-viewer-cell A2 値0"));
        let heading = cx.debug_bounds("file-viewer-heading 列0").unwrap();
        assert!(heading.left() >= table.left(), "{heading:?} in {table:?}");
    }

    // The cell picked goes with its row as the rows are put in order, away from those in view.
    #[test]
    fn going_along_the_headings_leaves_the_rows_in_view_where_they_are() {
        let rows: String = (1..=90).map(|i| format!("{i},{i}\n")).collect();
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = beside_the_box(&mut app, &hub);
        read_in_panel(&root, cx, "a.csv", &format!("a,b\n{rows}"));
        click(&root, cx, "file-viewer-cell A2 1");
        for control in ["files:picked", "files:heading"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), control);
        }
        press_and_let_go(&root, cx, "enter");
        press_and_let_go(&root, cx, "enter");
        settle(&root, cx);
        let first = cx
            .debug_bounds("file-viewer-cell B91 90")
            .expect("the largest is first");
        press_and_let_go(&root, cx, "right");
        assert!(drawn(cx, "file-viewer-picked 2 行め · b 1"));
        assert_eq!(cx.debug_bounds("file-viewer-cell B91 90"), Some(first));
        press_and_let_go(&root, cx, "up");
        assert!(
            drawn(cx, "file-viewer-cell B3 2"),
            "to the cells, the one picked is in view"
        );
    }

    // The rest of a file is in the value whose quote is not closed.
    #[test]
    fn a_very_long_value_is_shown_up_to_as_much_as_excel_has_in_a_cell_and_copied_whole() {
        let long = "x".repeat(40_000);
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.csv", &format!("a,b\n\"{long}"));
        let shown = format!("file-viewer-picked 2 行め · a {}…", &long[..32_767]);
        assert!(drawn(cx, shown.leak()));
        let cell = cx.debug_bounds("file-viewer-table").unwrap().origin + point(px(60.), px(36.));
        cx.simulate_click(cell, Modifiers::none());
        redraw(&root, cx);
        assert_eq!(copied(cx), Some(long));
    }

    // A question answered in a form is a heading of the CSV of its answers.
    #[test]
    fn a_name_too_long_for_its_column_is_said_whole_by_its_tooltip() {
        const QUESTION: &str = "今後取り上げてほしいことを、できるだけくわしく教えてください（いくつでも書けます）。";
        let hub = hub(&[("a.csv", "a")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            let long = "と".repeat(2000);
            reads(csv::read, &format!("{QUESTION},短い,{long}\n1,2\n"))
        });
        sent(&root, cx, "/repo/a.csv");
        click(&root, cx, "sent-file-chip");
        for (name, said) in [(QUESTION, Some(QUESTION)), ("短い", None)] {
            let heading = format!("file-viewer-heading {name}").leak();
            let tip = tooltip::said_over(cx, heading).map(|(said, _)| said);
            assert_eq!(tip.as_deref(), said, "{name}");
        }
        // As much of a very long one as there is room for in a window.
        let heading = format!("file-viewer-heading {}", "と".repeat(2000)).leak();
        let (tip, bounds) = tooltip::said_over(cx, heading).expect("it is cut in its column");
        assert_eq!(tip, "と".repeat(1000) + "…");
        assert!(bounds.size.height < px(480.), "{bounds:?}");
    }

    // The rest of the only row there is to see.
    #[test]
    fn a_csv_cut_in_a_row_says_that_the_row_has_more() {
        let hub = hub(&[("a.csv", "n")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                printf '{"table":{"headed":true,"rows":["\177n","\302\2001"],"widths":[390],"merged":[],'
                printf '"cut":true,"cutInRow":true}}'"#)
        });
        sent(&root, cx, "/repo/a.csv");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(
            cx,
            "file-viewer-cut 大きいので、2 行めの途中まで表示しています。"
        ));
    }

    #[test]
    fn the_cells_stay_where_they_are_as_one_under_a_name_of_many_lines_is_picked() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.csv", "a,\"質問\n複数可\n必須\n4\n5\"\n1,2\n");
        let top = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-table").unwrap().top();
        let before = top(cx);
        click(&root, cx, "file-viewer-cell B2 2");
        assert!(drawn(cx, "file-viewer-picked 2 行め · 質問 複数可 必須 4 5 2"));
        assert_eq!(top(cx), before);
    }

    // Tab leaves what was picked of the conversation picked, as a press in the table does not.
    #[test]
    fn a_cell_of_the_panel_is_copied_and_not_what_was_picked_of_the_conversation_before() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = beside_the_box(&mut app, &hub);
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": "前の段落。"}]});
        said(&root, cx, serde_json::from_value(entry).expect("an entry"));
        read_in_panel(&root, cx, "a.csv", FRUIT);
        let picks = root.read_with(cx, |root, _| root.detail_ref().unwrap().text_picks.clone());
        let word = picks.place_in("前の段落。", 0).expect("the paragraph is drawn");
        let pick = |cx: &mut VisualTestContext| {
            cx.simulate_event(MouseDownEvent {
                button: MouseButton::Left,
                position: word,
                modifiers: Modifiers::none(),
                click_count: 3,
                first_mouse: false,
            });
            cx.simulate_mouse_up(word, MouseButton::Left, Modifiers::none());
        };
        pick(cx);
        assert_eq!(copied(cx).as_deref(), Some("前の段落。"));
        tab_until(&root, cx, |at| at == "files:table");
        assert_eq!(copied(cx).as_deref(), Some("りんご"));
        // Pressed after the table, it is what is copied.
        pick(cx);
        assert_eq!(copied(cx).as_deref(), Some("前の段落。"));
    }

    /// A CSV of more rows than there is room for.
    fn numbers() -> String {
        let rows: String = (1..=90).map(|i| format!("{i}\n")).collect();
        format!("n\n{rows}")
    }

    // A low window has no room for the whole panel, which then scrolls too.
    #[test]
    fn the_wheel_moves_the_table_of_the_panel_and_the_panel_only_from_its_end() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(1400.), px(480.)));
        read_in_panel(&root, cx, "a.csv", &numbers());
        let tops = |cx: &mut VisualTestContext, row: &'static str| {
            ["panel-file-view", row]
                .map(|selector| f32::from(cx.debug_bounds(selector).expect("it is drawn").top()).round())
        };
        let wheel = |cx: &mut VisualTestContext, by: f32| {
            let position = cx.debug_bounds("file-viewer-table").expect("it is drawn").center();
            cx.simulate_event(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..ScrollEvent::default()
            });
            redraw(&root, cx);
        };
        let row = "file-viewer-row 6";
        let [panel, at] = tops(cx, row);
        wheel(cx, -48.);
        assert_eq!(tops(cx, row), [panel, at - 48.], "the table alone");
        wheel(cx, 48.);
        assert_eq!(tops(cx, row), [panel, at]);
        wheel(cx, -10_000.);
        // The last row is still under the window.
        assert_eq!(
            tops(cx, "file-viewer-row 85")[0],
            panel,
            "the table alone up to its end"
        );
        wheel(cx, -100.);
        assert!(tops(cx, "file-viewer-row 91")[0] < panel, "from its end on, the panel");
    }

    #[test]
    fn the_cell_the_keys_go_to_is_seen_in_a_low_window_too() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = beside_the_box(&mut app, &hub);
        read_in_panel(&root, cx, "a.csv", &numbers());
        click(&root, cx, "file-viewer-cell A2 1");
        cx.simulate_resize(size(px(1400.), px(400.)));
        for _ in 0..40 {
            press_and_let_go(&root, cx, "pagedown");
        }
        redraw(&root, cx);
        let panel = cx.debug_bounds("panel-content").expect("the panel is open");
        let row = cx.debug_bounds("file-viewer-row 91").expect("the last row is drawn");
        assert!(
            row.top() >= panel.top() && row.bottom() <= panel.bottom(),
            "{row:?} in {panel:?}"
        );
    }

    // A program goes on writing it, or it is edited, while it is read in the panel.
    #[test]
    fn a_csv_read_again_with_more_in_it_is_in_the_order_and_at_the_cell_it_was() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        read_in_panel(&root, cx, "a.csv", &numbers());
        click(&root, cx, "file-viewer-heading n");
        click(&root, cx, "file-viewer-heading n");
        click(&root, cx, "file-viewer-cell A89 88");
        let position = cx.debug_bounds("file-viewer-table").unwrap().center();
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-48.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        let top = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-table").unwrap().top() + px(24.);
        assert_eq!(cx.debug_bounds("file-viewer-cell A89 88").unwrap().top(), top(cx));

        read_in_panel(&root, cx, "a.csv", &(numbers() + "91\n"));
        assert!(drawn(cx, "file-viewer-picked 89 行め · n 88"));
        assert_eq!(
            cx.debug_bounds("file-viewer-cell A90 89").unwrap().top(),
            top(cx),
            "scrolled as far, with 91 and 90 above"
        );
        // Fewer rows and columns than before.
        read_in_panel(&root, cx, "a.csv", "n\n1\n2\n");
        assert!(drawn(cx, "file-viewer-picked 2 行め · n 1"), "the last one shown");

        // Another cell, as its row is gone, is read from its first line.
        let long = "\"1\n2\n3\n4\n5\n6\"\n";
        read_in_panel(&root, cx, "c.csv", &format!("n\n{long}{long}"));
        let second = cx.debug_bounds("file-viewer-table").unwrap().origin + point(px(60.), px(60.));
        cx.simulate_click(second, Modifiers::none());
        redraw(&root, cx);
        let text = |cx: &mut VisualTestContext| cx.debug_bounds("file-viewer-picked-text").unwrap().top();
        let first = text(cx);
        let position = point(
            cx.debug_bounds("file-viewer-table").unwrap().center().x,
            first + px(20.),
        );
        cx.simulate_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-40.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        assert_eq!(text(cx), first - px(40.));
        read_in_panel(&root, cx, "c.csv", &format!("n\n{long}"));
        assert_eq!(text(cx), first);

        // Another file is as it is in itself.
        read_in_panel(&root, cx, "b.csv", FRUIT);
        assert_eq!(rows_drawn(cx), [2, 3, 4, 5]);
        assert!(drawn(cx, "file-viewer-picked 2 行め · 品名 りんご"));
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
                    printf "],\"widths\":[390],\"merged\":[],\"cut\":false}}"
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
        root.update(cx, |root, cx| root.dock.update(cx, |dock, _| dock.files.source = true));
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

    #[test]
    fn a_sheet_without_a_cell_says_so_and_is_read_once() {
        const EMPTY: &str = "file-viewer-sheet-said このシートには、表示できるセルがありません。";
        let hub = hub(&[("book.xlsx", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened(&mut app, &hub, two_sheets);
        READER.set(Some(|| {
            sh(
                r#"cat > /dev/null; printf '{"sheet":{"names":[],"table":{"rows":[],"widths":[],"merged":[],"cut":false}}}'"#,
            )
        }));
        click_tab(&root, cx, false);
        assert!(drawn(cx, EMPTY));
        READER.set(Some(|| sh("kill -SEGV $$")));
        click_tab(&root, cx, true);
        click_tab(&root, cx, false);
        assert!(drawn(cx, EMPTY));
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

    // The keys alone open both, the pointer still on the file in the conversation.
    #[test]
    fn a_tooltip_under_an_archive_does_not_come_back_over_an_image_of_it() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, archive);
        cx.update(|window, _| window.activate_window());
        sent(&root, cx, "/repo/a.zip");
        let chip = cx.debug_bounds("sent-file-chip").expect("the chip is drawn").center();
        cx.simulate_mouse_move(chip, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        assert!(drawn(cx, "tooltip"));
        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), None, cx);
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "tooltip"), "over the list");
        tab_to(&root, cx, "viewer:archive-row-3");
        press_and_let_go(&root, cx, "enter");
        redraw(&root, cx);
        assert!(drawn(cx, "attached-viewer-stage"));
        assert!(!drawn(cx, "tooltip"), "over the image");
        assert_eq!(
            tooltip::said_over(cx, "attached-viewer-close").map(|(said, _)| said),
            Some("閉じる（Esc）".to_owned())
        );
    }

    // The card of a number comes over the window once the pointer has rested on it for 0.2 s, and stays while it does.
    #[test]
    fn the_card_of_a_number_is_not_drawn_over_the_viewer() {
        let hub = hub(&[("a.zip", "PK")]);
        for (rested, came) in [(100, false), (1000, true)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                let mut machine = machine(true);
                machine.can_read_github_refs = true;
                live.machines.list = vec![machine].into();
            });
            let text = "[#73](https://github.com/4rtofl/Gasho.Hub/issues/73) を見てください。";
            let reply = json!({"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": text}]});
            said(&root, cx, serde_json::from_value(reply).expect("an entry"));
            let number = root.read_with(cx, |root, _| {
                let picks = &root.detail_ref().unwrap().text_picks;
                picks.place_in("#73 を見てください。", 1)
            });
            cx.simulate_mouse_move(number.expect("the reply is drawn"), None, Modifiers::none());
            cx.executor().advance_clock(Duration::from_millis(rested));
            cx.run_until_parked();
            assert_eq!(drawn(cx, "ref-card"), came, "after {rested} ms");
            root.update(cx, |root, cx| {
                root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), None, cx);
            });
            redraw(&root, cx);
            cx.executor().advance_clock(Duration::from_secs(1));
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer"));
            assert!(!drawn(cx, "ref-card"), "after {rested} ms");
        }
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
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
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
        let (transcript, pages) = root.read_with(cx, |root, _| (root.transcript_view.clone(), root.pages_view.clone()));
        cx.update(|_, cx| {
            let told = told.clone();
            let told_pages = told.clone();
            cx.observe(&transcript, move |_, _| told.set(true)).detach();
            cx.observe(&pages, move |_, _| told_pages.set(true)).detach();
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

    // Light's text is nearly black, as what the Viewer lays over the window is in every theme.
    #[test]
    fn in_light_the_window_s_own_buttons_are_seen_under_the_pointer_over_a_file() {
        window_controls::show_for_test(true);
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|_, cx| theme::draw_with(&BuiltinTheme::Light.values(), cx));
        sent(&root, cx, "/repo/a.zip");
        // The red of the button's ground, which is the color of its icon, laid thinly.
        let red = |cx: &mut VisualTestContext| {
            let button = cx.debug_bounds("window-minimize").expect("the window's own");
            cx.simulate_mouse_move(button.center(), None, Modifiers::none());
            redraw(&root, cx);
            cx.executor().advance_clock(Duration::from_secs(1));
            redraw(&root, cx);
            let boxes = painted_boxes(cx);
            let ground = boxes.iter().find(|b| b.bounds == button && b.ground & 0xff != 0);
            ground
                .unwrap_or_else(|| panic!("{button:?} is lit up in {boxes:?}"))
                .ground
                >> 24
        };
        assert!(red(cx) < 0x40, "over the page, which is white");
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "file-viewer"));
        assert!(red(cx) > 0xc0, "over the Viewer");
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
            root.connection.move_for_test(hub.url.clone());
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            // On its pages, a question's card over the message box takes the keys.
            live.detail.as_mut().unwrap().transcript_mut().turns =
                serde_json::from_value(json!([{"index": 0, "uuid": "u", "prompt": "見て"}])).expect("a turn");
        });
        settle(&root, cx);
        click(&root, cx, "attachment-chip");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "the window's");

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
        assert_eq!(at(&root, cx), "the window's", "the card takes no keys");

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
            // Opened by the mouse, which pressed no button in it, and once the text was pressed.
            for pressed in [false, true] {
                if pressed {
                    click(&root, cx, "file-viewer-text");
                }
                cx.simulate_keystrokes("space");
                redraw(&root, cx);
                assert!(scrolled(&root, cx) > px(200.), "{name}, {pressed}: Space");
                cx.simulate_keystrokes("shift-space");
                redraw(&root, cx);
                assert_eq!(scrolled(&root, cx), px(0.), "{name}, {pressed}: Shift+Space");
            }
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
        assert!(root.read_with(cx, |root, cx| root.picked_text(cx)).is_some());

        root.update(cx, |root, cx| {
            root.open_file_viewer(format!("{ATTACHED}notes.txt"), "notes.txt".into(), None, cx);
        });
        redraw(&root, cx);
        assert_eq!(copied(cx).as_deref(), Some(""), "nothing is picked of the file");
        let line = pane(&root, cx, |pane| pane.picks[0].place_in(1, 0)).expect("the second line is drawn");
        for click in [1, 2] {
            press(&root, cx, line, click);
        }
        assert_eq!(copied(cx).as_deref(), Some("world"));
    }

    // As its other buttons: the ways the text is shown are come to by Tab, and pressed by Enter and Space.
    #[test]
    fn the_ways_a_text_is_shown_are_changed_by_the_keys_alone() {
        let mut app = TestAppContext::single();
        let (_hub, root, cx) = text_open(&mut app, "notes.md", "# 見出し");
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        let ways = [
            "close",
            "show-drawn",
            "show-text",
            "wrap",
            "open-elsewhere",
            "save",
            "close",
        ];
        for button in ways {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), format!("viewer:{button}"));
        }
        let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                (root.dock.read(cx).files.source, root.dock.read(cx).files.wrap)
            })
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
        // Kept down, it is told of on X11 as pressed again.
        for _ in 0..2 {
            cx.simulate_keystrokes("space");
            settle(&root, cx);
            assert_eq!(shown(&root, cx), (true, !before.1));
        }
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
        let mut next = || {
            tab(&root, cx, false);
            (at(&root, cx), scrolled(&root, cx))
        };
        assert_eq!(next().0, "viewer:close");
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

    // The Viewer takes the keys as it opens, and lies over all there is: what was typed on would be lost, what was
    // picked could not be copied, and what is dragged could not be let go of where it was to be.
    #[test]
    fn a_file_of_the_panel_does_not_open_over_what_the_person_went_on_to() {
        let hub = hub(&[("a.zip", "PK")]);
        let place = point(px(700.), px(450.));
        let over = || FileDropEvent::Entered {
            position: place,
            paths: ExternalPaths::default(),
        };
        for to in [
            "a key",
            "an IME",
            "the mouse",
            "files dropped",
            "files over the window",
            "the filter",
        ] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            if to == "files dropped" {
                cx.simulate_event(over());
            }
            asked_in_panel(&root, cx, "a.zip");
            match to {
                "a key" => cx.simulate_keystrokes("down"),
                // It changes what is in the field with no key told of.
                "an IME" => cx.update(|window, cx| {
                    let field = root.read(cx).message_box(cx);
                    field.update(cx, |field, cx| {
                        field.replace_text_in_range(None, "書きかけ", window, cx)
                    });
                }),
                "the mouse" => cx.simulate_mouse_down(place, MouseButton::Left, Modifiers::none()),
                "files dropped" => cx.simulate_event(FileDropEvent::Submit { position: place }),
                "files over the window" => cx.simulate_event(over()),
                _ => root.update(cx, |root, cx| root.sidebar_view.as_mut(cx).filter_open = true),
            }
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer"), "{to}");
            assert!(drawn(cx, "panel-file-viewer"), "{to}: the panel has the way to it");
        }
    }

    // X11 tells of a key kept down as pressed again and again.
    #[test]
    fn a_file_of_the_panel_opens_while_the_key_pressed_on_it_is_kept_down() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_keystrokes("down");
        asked_in_panel(&root, cx, "a.zip");
        cx.simulate_keystrokes("down");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer"));
    }

    /// The key `key`, said to be let go of, goes down again `ms` later.
    fn again_after(root: &Entity<Root>, cx: &mut VisualTestContext, ms: u64, key: &'static str) {
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.simulate_keystrokes(key);
        settle(root, cx);
    }

    // X11 tells of it over and over as let go of and pressed again, which gpui reads apart at times.
    #[test]
    fn the_key_that_opened_or_closed_a_file_does_no_more_while_it_is_told_of_as_let_go_of_for_a_moment() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        pressed_in_panel(&root, cx, "a.zip");
        close(&root, cx);
        let button = tab_until(&root, cx, |at| at == "files:panel-file-viewer");
        for (key, shown) in [("enter", true), ("escape", false)] {
            cx.simulate_keystrokes(key);
            settle(&root, cx);
            // It comes again only once it has been down for a while.
            cx.executor().advance_clock(Duration::from_millis(200));
            for _ in 0..3 {
                again_after(&root, cx, 10, key);
                assert_eq!(drawn(cx, "file-viewer"), shown, "{key}");
            }
        }
        assert_eq!(at(&root, cx), button);
        // Let go of, and pressed by the person.
        again_after(&root, cx, 30, "escape");
        assert!(root.read_with(cx, |root, _| root.panel == SidePanel::None));
    }

    // What the person did while a frame was drawn is told of all at once after it.
    #[test]
    fn a_key_pressed_twice_while_a_frame_is_drawn_is_no_key_kept_down() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.update(|window, _| window.activate_window());
        pressed_in_panel(&root, cx, "a.zip");
        close(&root, cx);
        tab_until(&root, cx, |at| at == "files:panel-file-viewer");
        cx.simulate_keystrokes("enter");
        settle(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close");
        again_after(&root, cx, 0, "enter");
        assert!(!drawn(cx, "file-viewer"));
    }

    // They only show, and Tab goes on under them, but nothing closed them as a key opened a file: they lay over it, and
    // what was picked of it was not copied.
    #[test]
    fn the_usage_details_close_as_the_viewer_opens() {
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, _| root.popover = Some(Popover::Usage));
        pressed_in_panel(&root, cx, "a.zip");
        assert!(drawn(cx, "file-viewer"));
        assert_eq!(root.read_with(cx, |root, _| root.popover), None);
    }

    // Two sessions may each have a file at the same place in its folder.
    #[test]
    fn what_is_told_of_a_file_of_the_session_before_opens_nothing_in_the_next() {
        let hub = hub(&[("%2Frepo%2Fa.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [
                    {"sessionId": "s1", "cwd": "/repo", "status": "idle"},
                    {"sessionId": "s2", "cwd": "/other", "status": "idle"}
                ]
            }]))
            .expect("a machine");
            let file = json!({"path": "a.zip", "size": 4, "mtime": 1, "binary": true, "writable": true});
            root.open_file("a.zip".into(), cx);
            root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
            root.open_session("m1", "s2", cx);
            root.open_file("a.zip".into(), cx);
            // Asked for too, and not told of yet.
            root.set_panel_file(Some(("a.zip", PanelFileAt::Checking { opens: true })));
        });
        run_until(cx, |_| !hub.routes().is_empty());
        assert_eq!(hub.routes(), ["HEAD /media/m1/s1?path=%2Frepo%2Fa.zip"]);
        // gasho-hub answers one at a time: what it was asked before this has its answer.
        gasho_gpui::http::block_on(gasho_gpui::hub::shuts_out(&gasho_gpui::hub::agent(), &hub.url));
        for _ in 0..3 {
            draw_as_it_is(&root, cx);
        }
        assert!(!drawn(cx, "file-viewer"));
        assert!(!drawn(cx, "panel-file-viewer"), "it is still asked for");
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
        // One at a time: down then up would come back to the worktree open. None is told to be let go of, as macOS does
        // not tell of one pressed with ⌘.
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
            root.overlay.as_mut(cx).open_palette();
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
        let hub = hub(&[("data.csv", "\u{0}"), ("a.ipynb", "\u{0}"), ("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        const ENCODING: &str = "file-viewer-said UTF-8 のテキストとして読めないので、中身は表示できません。文字コードが違うか、テキストではありません。";
        for (path, said) in [
            ("/repo/data.csv", ENCODING),
            // As PowerShell writes one.
            ("/repo/a.ipynb", ENCODING),
            ("/repo/a.zip", "file-viewer-said この形式の中身は表示できません。"),
        ] {
            sent(&root, cx, path);
            click(&root, cx, "sent-file-chip");
            assert!(drawn(cx, said), "{path}");
            close(&root, cx);
        }
    }

    // The conditions of 4rtofl/Gasho.GPUI#748. What is read of a database is tried in `sqlite/tests.rs`.

    /// A process that reads a database of two tables, as `sqlite.rs` answers one: `$0` is the part asked for, 1
    /// the first rows of the first table and 2 those of the second. A cell starts with DEL, with U+0080 when it has a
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
                printf '"widths":[65,291],"merged":[],"cut":false}}' ;;
            2)
                printf '{"rows":{"rows":["\302\201バイナリ 3 B"],"widths":[573],"merged":[],"cut":false}}' ;;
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

    // As the tabs of a workbook: Tab comes to the list of the tables once, and the arrows go along it.
    #[test]
    fn the_tables_are_come_to_and_picked_by_the_keys_alone() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, two_tables);
        for control in [
            "viewer:close",
            "viewer:tables",
            "viewer:table",
            "viewer:picked",
            "viewer:heading",
            "viewer:open-elsewhere",
        ] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), control);
        }
        // A press of a table brings the keys to the list.
        click(&root, cx, "file-viewer-database-table fruit 4 行");
        for (key, orders) in [
            ("down", true),
            ("down", true),
            ("up", false),
            ("end", true),
            ("home", false),
            ("pagedown", true),
            ("pageup", false),
            ("space", false),
        ] {
            press_and_let_go(&root, cx, key);
            settle(&root, cx);
            assert_eq!(at(&root, cx), "viewer:tables", "{key}: it keeps the keys");
            assert_eq!(drawn(cx, "file-viewer-heading code"), orders, "{key}");
            assert_eq!(drawn(cx, "file-viewer-cell B1 りんご"), !orders, "{key}");
        }
        // The rings are within the round corners of the box, which has the list at its left and the rows at its right.
        let ring = || {
            let corners = focus_ring::drawn::last_corners().expect("what the keys come to is ringed");
            [
                corners.top_left,
                corners.bottom_left,
                corners.top_right,
                corners.bottom_right,
            ]
        };
        let (round, square) = (px(theme::RADIUS_XL - 1.), px(0.));
        assert_eq!(ring(), [round, round, square, square]);
        tab(&root, cx, false);
        press_and_let_go(&root, cx, "down");
        assert!(drawn(cx, "file-viewer-picked 2 行め · id 2"), "in the rows, to a cell");
        assert_eq!(ring(), [square, square, round, round]);
    }

    /// How round what is drawn at `place` is at its left, at the top and at the bottom, in whole pixels: gpui rounds how
    /// far a list is scrolled.
    fn round_at_left(cx: &mut VisualTestContext, place: Bounds<Pixels>) -> [Pixels; 2] {
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
        let near = |one: Pixels, other: Pixels| (one - other).abs() < px(1.);
        let mut round = [px(0.); 2];
        // gpui paints it in pieces, and the one in the middle has no round corners.
        for quad in quads {
            let bounds = quad.bounds.map(|at| px(at.0 / scale));
            if near(bounds.top(), place.top())
                && near(bounds.left(), place.left())
                && near(bounds.size.width, place.size.width)
                && near(bounds.size.height, place.size.height)
            {
                let corners = [quad.corner_radii.top_left, quad.corner_radii.bottom_left];
                for (most, corner) in round.iter_mut().zip(corners) {
                    *most = (*most).max(px((corner.0 / scale).round()));
                }
            }
        }
        round
    }

    #[test]
    fn the_table_the_keys_go_to_is_scrolled_into_view() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                if [ "$0" = 0 ]; then
                    awk 'BEGIN {
                        printf "{\"tables\":{\"tables\":["
                        for (i = 1; i <= 100; i++)
                            printf "%s{\"name\":\"t%d\",\"rows\":0,\"columns\":[]}", (i > 1 ? "," : ""), i
                        printf "],\"wal\":false}}"
                    }'
                else
                    printf '{"rows":{"rows":[],"widths":[],"merged":[],"cut":false}}'
                fi"#)
        });
        assert!(drawn(cx, "file-viewer-database-table t1 0 行"));
        assert!(!drawn(cx, "file-viewer-database-table t100 0 行"));
        tab_until(&root, cx, |at| at == "viewer:tables");
        // The bar beside it keeps the press from it, and the Viewer took the focus off it before.
        let thumb = thumbs_on("file-viewer-database-tables").expect("more of them than there is room for")[0];
        cx.simulate_click(thumb.center(), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(at(&root, cx), "viewer:tables");
        press_and_let_go(&root, cx, "end");
        settle(&root, cx);
        let stage = cx.debug_bounds("file-viewer-stage").unwrap();
        let last = cx
            .debug_bounds("file-viewer-database-table t100 0 行")
            .expect("it is in view");
        assert!(last.bottom() <= stage.bottom(), "{last:?} in {stage:?}");
        // Once it has faded in: its ground is within the round corners of the box, which gpui does not cut it to.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let (round, square) = (px(theme::RADIUS_XL - 1.), px(0.));
        assert_eq!(round_at_left(cx, last), [square, round]);
        // So is that of any other at the top or at the bottom of what is in view.
        for (key, times, table, corners) in [
            ("up", 40, "file-viewer-database-table t60 0 行", [round, square]),
            ("down", 30, "file-viewer-database-table t90 0 行", [square, round]),
        ] {
            for _ in 0..times {
                press_and_let_go(&root, cx, key);
            }
            settle(&root, cx);
            let picked = cx.debug_bounds(table).expect("it is in view");
            assert_eq!(round_at_left(cx, picked), corners, "{table}");
        }
        cx.simulate_resize(size(px(1400.), px(600.)));
        settle(&root, cx);
        let lower = cx.debug_bounds("file-viewer-stage").unwrap();
        assert!(
            lower.bottom() < stage.bottom() - px(100.),
            "{lower:?} in place of {stage:?}"
        );
        let picked = cx.debug_bounds("file-viewer-database-table t90 0 行");
        let picked = picked.expect("it stays in view as the window is made lower");
        assert!(picked.bottom() <= lower.bottom(), "{picked:?} in {lower:?}");
        press_and_let_go(&root, cx, "home");
        settle(&root, cx);
        let first = cx
            .debug_bounds("file-viewer-database-table t1 0 行")
            .expect("it is in view");
        assert_eq!(round_at_left(cx, first), [round, square]);
        cx.simulate_event(ScrollEvent {
            position: first.center(),
            delta: ScrollDelta::Pixels(point(px(-30.), px(0.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        assert_eq!(
            cx.debug_bounds("file-viewer-database-table t1 0 行"),
            Some(first),
            "a move across does not scroll the list down"
        );
    }

    // `--surface-raised` is white in Light, and so nearly is the list.
    #[test]
    fn in_light_the_table_picked_is_set_off_from_the_others() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, two_tables);
        cx.update(|_, cx| theme::draw_with(&BuiltinTheme::Light.values(), cx));
        sent(&root, cx, "/repo/app.db");
        click(&root, cx, "sent-file-chip");
        // Once it has faded in.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let picked = cx.debug_bounds("file-viewer-database-table fruit 4 行").unwrap();
        let near = |one: Pixels, other: Pixels| (one - other).abs() < px(1.);
        let boxes = painted_boxes(cx);
        let ground = boxes.iter().find(|b| {
            near(b.bounds.top(), picked.top())
                && near(b.bounds.left(), picked.left())
                && near(b.bounds.size.width, picked.size.width)
                && near(b.bounds.size.height, picked.size.height)
                && b.ground & 0xff != 0
        });
        let ground = ground.unwrap_or_else(|| panic!("{picked:?} is in {boxes:?}")).ground;
        // The list is #fafafa.
        assert!(ground >> 24 < 0xf6, "{ground:08x}");
        assert_eq!(round_at_left(cx, picked), [px(theme::RADIUS_XL - 1.), px(0.)]);
    }

    /// A process that reads a table of one row and two columns: in the first, which order the rows are asked for in, as
    /// `sqlite.rs` takes its number (`Ask`).
    fn orders() -> Command {
        sh(r#"cat > /dev/null
            if [ "$0" = 0 ]; then
                printf '{"tables":{"tables":[{"name":"t","rows":1,'
                printf '"columns":[{"name":"a","kind":""},{"name":"b","kind":""}]}],"wal":false}}'
            else
                order=$((($0 - 1) / 65536 % 65536))
                printf '{"rows":{"rows":["\177order %d\177b"],"widths":[400,60],"merged":[],"cut":false}}' "$order"
            fi"#)
    }

    // The keys come to the heading of the cell picked: they went back to that of the first column.
    #[test]
    fn a_heading_pressed_by_the_keys_keeps_them_as_the_rows_are_read_in_its_order() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, orders);
        assert!(drawn(cx, "file-viewer-cell A1 order 0"));
        tab_until(&root, cx, |at| at == "viewer:heading");
        press_and_let_go(&root, cx, "right");
        // Up, down, and as they are in the file.
        for order in [
            "file-viewer-cell A1 order 3",
            "file-viewer-cell A1 order 4",
            "file-viewer-cell A1 order 0",
        ] {
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            assert!(drawn(cx, order), "{order}");
            assert!(drawn(cx, "file-viewer-picked 1 行め · b b"));
        }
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
                printf "],\"widths\":[455],\"merged\":[],\"cut\":false}}"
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
            sh(r#"cat > /dev/null; printf '{"refused":"viewer-database-broken"}'"#)
        });
        assert!(drawn(
            cx,
            "file-viewer-said ファイルを開けませんでした。壊れているので、読み取れません。"
        ));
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

        // Pressed again in the list, it has them read again, as a sheet of Excel has.
        READER.set(Some(million));
        click(&root, cx, "file-viewer-database-table log 1,000,000 行");
        assert!(!drawn(cx, "file-viewer-cut 読み取れなかった行があります。"));
        scroll(&root, cx, 5_000.);
        assert!(drawn(cx, "file-viewer-cell A5001 5001"));

        close(&root, cx);
        READER.set(Some(|| {
            sh(r#"cat > /dev/null
                printf '{"tables":{"tables":[{"name":"a","rows":null,"columns":[{"name":"v","kind":""}]},'
                printf '{"name":"b","rows":3,"columns":[]}],"wal":false}}'"#)
        }));
        click(&root, cx, "sent-file-chip");
        for table in ["file-viewer-database-table a ", "file-viewer-database-table b 3 行"] {
            click(&root, cx, table);
            press_and_let_go(&root, cx, "right");
            assert!(drawn(
                cx,
                "file-viewer-database-said この表の行は、読み取れませんでした。"
            ));
        }
    }

    #[test]
    fn it_is_said_that_some_of_the_rows_are_not_there_and_why() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                table() { printf '{"name":"%s","rows":2,"broken":%s,"columns":[{"name":"v","kind":""}]}' "$1" "$2"; }
                rows() { printf '{"rows":{"rows":[%s],"widths":[65],"merged":[],"cut":%s}}' "$1" "$2"; }
                case "$0" in
                0) printf '{"tables":{"tables":[%s,%s,%s,%s],"wal":false}}' \
                    "$(table all false)" "$(table large false)" "$(table fewer false)" "$(table broken true)" ;;
                1 | 4) rows '"a","b"' false ;;
                2) rows '"a"' true ;;
                3) rows '"a"' false ;;
                esac"#)
        });
        let large = "file-viewer-cut 大きい値があるので、表示していない行があります。";
        let unread = "file-viewer-cut 読み取れなかった行があります。";
        for (table, said) in [
            ("file-viewer-database-table all 2 行", None),
            ("file-viewer-database-table large 2 行", Some(large)),
            ("file-viewer-database-table fewer 2 行", Some(unread)),
            // There may be more after those that are read.
            ("file-viewer-database-table broken 2 行以上", Some(unread)),
        ] {
            click(&root, cx, table);
            for other in [large, unread] {
                assert_eq!(drawn(cx, other), said == Some(other), "{table}: {other}");
            }
        }
    }

    // What made the table may have been written over lines, and have a type as long as a sentence.
    #[test]
    fn the_names_and_the_types_are_on_one_line_and_said_whole_where_they_are_cut() {
        let hub = hub(&[("app.db", "SQLite")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_database(&mut app, &hub, || {
            sh(r#"cat > /dev/null
                if [ "$0" = 0 ]; then
                    printf '{"tables":{"tables":[{"name":"a\\nb","rows":0,"columns":['
                    printf '{"name":"c","kind":"VARCHAR(255) CHARACTER SET\\nutf8mb4 COLLATE utf8mb4_bin"}]},'
                    printf '{"name":"nameless","rows":3,"columns":[{"name":"","kind":"INTEGER"}]}],"wal":false}}'
                else
                    printf '{"rows":{"rows":[],"widths":[],"merged":[],"cut":false}}'
                fi"#)
        });
        for (part, whole) in [
            ("file-viewer-database-table a b 0 行", "a b"),
            (
                "file-viewer-heading c VARCHAR(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin",
                "c VARCHAR(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin",
            ),
        ] {
            let said = tooltip::said_over(cx, part).map(|(said, _)| said);
            assert_eq!(said.as_deref(), Some(whole));
        }
        // SQLite takes a name of no letters too: the app crashed as it drew the table.
        click(&root, cx, "file-viewer-database-table nameless 3 行");
        assert!(drawn(cx, "file-viewer-heading A INTEGER"));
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

    const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/font/sample.ttf");
    /// Of the same name as the app's own font, with A and B alone.
    const SAME_NAME: &[u8] = include_bytes!("../../../tests/fixtures/font/same-name.ttf");
    /// With an f drawn far past its own place, over and under its row too.
    const DECORATED: &[u8] = include_bytes!("../../../tests/fixtures/font/decorated.ttf");

    /// A process that answers what the app reads the font `file` into, for each of the texts `typed`: it is told how
    /// many of the last bytes it is given are the text. The file on the test's gasho-hub is not looked at.
    fn reads_font(file: &[u8], typed: &[&str]) -> Command {
        let answers: String = (typed.iter())
            .map(|typed| {
                let mut bytes = file.to_vec();
                bytes.extend_from_slice(typed.as_bytes());
                let answer = serde_json::to_string(&font::read(bytes, typed.len())).expect("it is told as JSON");
                format!("'{typed}') printf %s '{answer}' ;;\n")
            })
            .collect();
        sh(&format!(
            r#"sent=$(mktemp); cat > "$sent"; typed=$(tail -c "$0" "$sent"); rm "$sent"
            case "$typed" in
            {answers}
            esac"#
        ))
    }

    /// The font Claude sent is open in the Viewer.
    fn font_opened<'a>(
        app: &'a mut TestAppContext,
        hub: &Server,
        reader: fn() -> Command,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, hub, reader);
        sent(&root, cx, "/repo/a.ttf");
        click(&root, cx, "sent-file-chip");
        (root, cx)
    }

    /// `text` is typed in the field of the specimen, which has the keys.
    fn type_text(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
        cx.simulate_input(text);
        redraw(root, cx);
        PAINTED.take();
        redraw(root, cx);
    }

    /// The only row of what was typed, as it is drawn 48px high, and the corners it is drawn between, in px.
    fn largest_row() -> (Ink, [f32; 2]) {
        let mut rows = PAINTED.take();
        assert_eq!(
            rows.keys().copied().collect::<Vec<_>>(),
            [(14, 0), (20, 0), (32, 0), (48, 0)],
            "one row at each size"
        );
        let ink = rows.remove(&(48, 0)).expect("it is drawn");
        // A and B are made of lines alone.
        let points: Vec<[f32; 2]> = (ink.outlines.iter())
            .filter_map(|segment| match *segment {
                Segment::Move(to) | Segment::Line(to) => Some(to),
                _ => None,
            })
            .collect();
        let span = |axis: usize| {
            let along = || points.iter().map(|point| point[axis]);
            along().fold(f32::MIN, f32::max) - along().fold(f32::MAX, f32::min)
        };
        let drawn = [span(0), span(1)];
        (ink, drawn)
    }

    fn near(drawn: [f32; 2], expected: [f32; 2]) -> bool {
        drawn
            .iter()
            .zip(expected)
            .all(|(drawn, expected)| (drawn - expected).abs() < 0.01)
    }

    // Conditions 1, 2 and 3 of #725. What is read of an otf and a woff2 is tried in `font/tests.rs`.
    #[test]
    fn a_font_shows_what_it_says_of_itself_and_what_is_typed_in_its_own_characters() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &["", "A", "AB", "AB漢"]));
        for part in [
            "file-viewer-facts TTF ファイル · 4 B",
            "font-name ガショー見本 Bold（Gasho Sample Bold）",
            "font-fact 太さ Bold（700）",
            "font-fact 作った人 見本の作者・4rtofl",
            "font-fact ライセンス Mozilla Public License 2.0 https://mozilla.org/MPL/2.0/",
            "font-size 14",
            "font-size 48",
            "font-note 漢字は、このフォントに入っていません。",
        ] {
            assert!(drawn(cx, part), "{part}");
        }
        let rows = PAINTED.take();
        assert!(rows.contains_key(&(14, 4)), "its name, letters, digits and hiragana");
        assert!(rows.values().all(|ink| ink.missing.is_empty()));

        click(&root, cx, "font-field");
        type_text(&root, cx, "A");
        let (ink, drawn_at) = largest_row();
        assert!(near(drawn_at, [19.2, 33.6]), "the triangle of A: {drawn_at:?}");
        assert!(ink.missing.is_empty());
        // The field keeps the keys as the window is drawn again.
        type_text(&root, cx, "B");
        let (ink, drawn_at) = largest_row();
        assert!(near(drawn_at, [38.4, 33.6]), "from A to the end of B: {drawn_at:?}");
        assert!(ink.missing.is_empty());
        assert!(!drawn(cx, "font-note 漢字は、このフォントに入っていません。"));

        type_text(&root, cx, "漢");
        let (ink, drawn_at) = largest_row();
        assert!(
            near(drawn_at, [38.4, 33.6]),
            "nothing else is drawn as a character: {drawn_at:?}"
        );
        assert_eq!(ink.missing.len(), 1);
        assert!(drawn(cx, "font-note □ は、このフォントに無い文字です。"));
        assert_eq!(
            hub.routes().iter().filter(|route| route.starts_with("GET")).count(),
            1,
            "the file is fetched once"
        );

        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer"));
    }

    // Condition 4 of #725: gpui cannot take back a font it was given, and one of the same name as the app's own could
    // then be used for the app's text. None is given to it.
    #[test]
    fn a_font_of_the_same_name_as_the_apps_own_is_not_given_to_gpui() {
        let written = Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone());
        let hub = hub(&[("a.ttf", "font")]);
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAME_NAME, &["", "A"]));
        assert!(drawn(cx, "font-name Gen Interface JP"));
        assert!(drawn(cx, "font-fact 作った人 記載なし"));
        click(&root, cx, "font-field");
        type_text(&root, cx, "A");
        assert!(near(largest_row().1, [19.2, 33.6]));
        close(&root, cx);
        assert_eq!(written.fonts_added(), 0);
    }

    // Condition 5 of #725.
    #[test]
    fn a_broken_font_says_so_and_the_app_goes_on() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(&SAMPLE[..100], &[""]));
        assert!(drawn(
            cx,
            "file-viewer-said ファイルを開けませんでした。壊れているか、フォントのファイルではありません。"
        ));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);

        // One that crashes what reads it, once a text is typed.
        READER.set(Some(|| reads_font(SAMPLE, &["", "AB"])));
        click(&root, cx, "sent-file-chip");
        assert!(drawn(cx, "font-size 48"));
        click(&root, cx, "font-field");
        type_text(&root, cx, "A");
        assert!(drawn(
            cx,
            "font-said ファイルを開けませんでした。中身を読み取る処理が、途中で止まりました。"
        ));
        assert!(drawn(cx, "font-fact 太さ Bold（700）"));
        type_text(&root, cx, "B");
        assert!(drawn(cx, "font-size 48"), "the next text is read all the same");
        close(&root, cx);
    }

    #[test]
    fn tab_goes_to_the_field_of_a_font_which_comes_into_view() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &["", "A"]));
        tab_until(&root, cx, |at| at == "viewer:close");
        let pane = cx.debug_bounds("font-pane").expect("the font is drawn");
        let mut scroll = |x: f32, y: f32| {
            cx.simulate_event(ScrollEvent {
                position: pane.center(),
                delta: ScrollDelta::Pixels(point(px(x), px(y))),
                ..ScrollEvent::default()
            });
            redraw(&root, cx);
            font_scrolled(&root, cx)
        };
        assert_eq!(scroll(-1000., 0.), px(0.), "a move across is none down");
        assert!(scroll(0., -1000.) > px(0.));
        let field = |cx: &mut VisualTestContext| cx.debug_bounds("font-field").expect("the field is drawn");
        assert!(field(cx).bottom() < pane.top(), "it is scrolled out of view");

        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:field");
        redraw(&root, cx);
        assert!(field(cx).top() > pane.top() - px(1.) && field(cx).bottom() < pane.bottom());
        type_text(&root, cx, "A");
        assert!(near(largest_row().1, [19.2, 33.6]), "the keys are typed in it");

        for stop in ["viewer:open-elsewhere", "viewer:save", "viewer:close", "viewer:field"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), stop);
        }
        tab(&root, cx, true);
        assert_eq!(at(&root, cx), "viewer:close");
    }

    /// How far down the font open in the Viewer is scrolled.
    fn font_scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
        root.read_with(cx, |root, cx| {
            match &root.detail_ref().unwrap().file_viewing.open.as_ref().unwrap().stage {
                Stage::Font(pane, _) => -pane.read(cx).scroll.offset().y,
                _ => panic!("a font is open"),
            }
        })
    }

    #[test]
    fn the_keys_scroll_a_font_as_they_do_a_text() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &["", "a"]));
        cx.simulate_resize(size(px(1000.), px(400.)));
        redraw(&root, cx);
        let press = |cx: &mut VisualTestContext, keys: &str| {
            cx.simulate_keystrokes(keys);
            redraw(&root, cx);
            font_scrolled(&root, cx)
        };
        let line = press(cx, "down");
        assert!(line > px(0.), "a line");
        let page = press(cx, "pagedown");
        assert!(page > line + px(100.), "a page");
        assert_eq!(press(cx, "pageup"), line, "and back");
        assert!(press(cx, "end") > page);
        assert_eq!(press(cx, "home"), px(0.));

        // Space is typed in the field, and scrolls once the font was pressed.
        click(&root, cx, "font-field");
        assert_eq!(at(&root, cx), "viewer:field");
        click(&root, cx, "font-name ガショー見本 Bold（Gasho Sample Bold）");
        assert!(press(cx, "space") > px(100.));
        assert_eq!(press(cx, "shift-space"), px(0.));

        // The field has no use for Page Down, which scrolls what it is in, until it is typed in again.
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:field");
        assert!(press(cx, "pagedown") > px(100.));
        assert_eq!(press(cx, "pageup"), px(0.));
        // It comes back into view as it is typed in, and as its cursor is moved.
        for keys in ["a", "left"] {
            let out_of_view = press(cx, "pagedown");
            let place = |cx: &mut VisualTestContext, part| cx.debug_bounds(part).expect("it is drawn");
            assert!(place(cx, "font-field").bottom() < place(cx, "font-pane").top());
            assert!(press(cx, keys) < out_of_view, "{keys}");
            let (field, pane) = (place(cx, "font-field"), place(cx, "font-pane"));
            assert!(
                field.top() > pane.top() - px(3.) && field.bottom() < pane.bottom(),
                "{keys}: {field:?} in {pane:?}"
            );
        }
        // To pick all of it leaves in view what is looked at.
        let out_of_view = press(cx, "pagedown");
        for keys in ["ctrl-a", "ctrl-c"] {
            assert_eq!(press(cx, keys), out_of_view, "{keys}");
        }
        assert!(press(cx, "right") < out_of_view, "to its end");
    }

    #[test]
    fn the_palette_closed_over_a_font_gives_its_field_the_keys_back() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &["", "A", "AB", "ABB"]));
        cx.update(|window, _| window.activate_window());
        settle(&root, cx);
        click(&root, cx, "font-field");
        type_text(&root, cx, "A");
        for closes in ["ctrl-k", "escape"] {
            cx.simulate_keystrokes("ctrl-k");
            settle(&root, cx);
            assert!(root.read_with(cx, |root, cx| root.palette_open(cx)));
            cx.simulate_keystrokes(closes);
            settle(&root, cx);
            assert!(!root.read_with(cx, |root, cx| root.palette_open(cx)));
            assert_eq!(at(&root, cx), "viewer:field", "closed by {closes}");
            type_text(&root, cx, "B");
        }
        assert!(near(largest_row().1, [57.6, 33.6]), "what was typed goes on");
    }

    #[test]
    fn a_long_text_is_seen_to_its_end_as_it_is_typed_and_stays_where_it_is_pressed() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &["", &"あ".repeat(400)]));
        cx.simulate_resize(size(px(1000.), px(400.)));
        redraw(&root, cx);
        click(&root, cx, "font-field");
        let field = |cx: &mut VisualTestContext| cx.debug_bounds("font-field").expect("the field is drawn");
        let pane = |cx: &mut VisualTestContext| cx.debug_bounds("font-pane").expect("the font is drawn");
        let of_a_row = field(cx);
        cx.write_to_clipboard(ClipboardItem::new_string("あ".repeat(400)));
        cx.simulate_keystrokes("ctrl-v");
        type_text(&root, cx, "");
        let typed = field(cx);
        assert!(
            typed.size.height > of_a_row.size.height * 3.,
            "it goes on in more rows: {typed:?}"
        );
        assert!(typed.top() < of_a_row.top(), "it had gone on under the pane");
        assert!(
            typed.bottom() < pane(cx).bottom() + px(1.),
            "{typed:?} in {:?}",
            pane(cx)
        );

        tab(&root, cx, false);
        assert_eq!(at(&root, cx), "viewer:open-elsewhere");
        cx.simulate_event(ScrollEvent {
            position: typed.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-150.))),
            ..ScrollEvent::default()
        });
        redraw(&root, cx);
        let scrolled = field(cx);
        assert!(scrolled.top() < pane(cx).top(), "its first rows are out of view");
        cx.simulate_click(scrolled.bottom_left() + point(px(20.), px(-20.)), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(at(&root, cx), "viewer:field");
        assert_eq!(
            field(cx),
            scrolled,
            "what is pressed does not move from under the pointer"
        );
    }

    #[test]
    fn the_row_being_typed_is_seen_of_a_field_taller_than_the_pane() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        // What is typed is not read, which leaves the field as it is.
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &[""]));
        click(&root, cx, "font-field");
        cx.write_to_clipboard(ClipboardItem::new_string("あ".repeat(400)));
        cx.simulate_keystrokes("ctrl-v");
        type_text(&root, cx, "");
        cx.simulate_resize(size(px(1000.), px(230.)));
        redraw(&root, cx);
        type_text(&root, cx, "あ");
        let ends_in_view = |cx: &mut VisualTestContext| {
            let field = cx.debug_bounds("font-field").expect("the field is drawn");
            let pane = cx.debug_bounds("font-pane").expect("the font is drawn");
            assert!(field.size.height > pane.size.height, "{field:?} in {pane:?}");
            assert!(field.bottom() < pane.bottom() + px(1.), "{field:?} in {pane:?}");
        };
        ends_in_view(cx);
        // The keys come back to the row they left.
        tab(&root, cx, false);
        tab(&root, cx, true);
        assert_eq!(at(&root, cx), "viewer:field");
        ends_in_view(cx);
        // They go on to its start, and pick all of it on the way.
        cx.simulate_keystrokes("ctrl-shift-home");
        redraw(&root, cx);
        let field = cx.debug_bounds("font-field").expect("the field is drawn");
        let pane = cx.debug_bounds("font-pane").expect("the font is drawn");
        assert!(field.top() > pane.top() - px(3.), "{field:?} in {pane:?}");
    }

    // A file opened by the keys leaves what was picked of the conversation picked.
    #[test]
    fn what_is_picked_in_the_field_of_a_font_is_copied_before_what_is_of_the_conversation() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads_font(SAMPLE, &["", "A"]));
        attached(&root, cx, "a.ttf");
        let picks = root.read_with(cx, |root, _| root.detail_ref().unwrap().text_picks.clone());
        let place = |at: usize| picks.place_in("見て", at).expect("the message is drawn");
        let (from, to) = (place(0), place("見て".len()));
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        root.update(cx, |root, cx| {
            root.open_file_viewer(format!("{ATTACHED}a.ttf"), "a.ttf".into(), None, cx);
        });
        redraw(&root, cx);
        tab_until(&root, cx, |at| at == "viewer:field");
        assert_eq!(picks.text().as_deref(), Some("見て"));
        type_text(&root, cx, "A");
        cx.simulate_keystrokes("ctrl-a");
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("A")
        );
    }

    /// The left, the top, the right and the bottom of what is drawn as a row.
    fn extent(ink: &Ink) -> [f32; 4] {
        let points = ink.outlines.iter().filter_map(|segment| match *segment {
            Segment::Move(to) | Segment::Line(to) => Some(to),
            _ => None,
        });
        points.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |[l, t, r, b], [x, y]| {
            [l.min(x), t.min(y), r.max(x), b.max(y)]
        })
    }

    #[test]
    fn a_character_drawn_past_its_place_is_cut_nowhere_and_lies_over_no_other_row() {
        const TEXT: &str = concat!(
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
        );
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(DECORATED, &["", TEXT]));
        click(&root, cx, "font-field");
        cx.write_to_clipboard(ClipboardItem::new_string(TEXT.into()));
        cx.simulate_keystrokes("ctrl-v");
        type_text(&root, cx, "");
        assert!(drawn(cx, "font-note 色や画像で描く字は、正しく表示できません。"));
        let rows = PAINTED.take();
        let pane = cx.debug_bounds("font-pane").expect("the font is drawn");
        for (row, ink) in &rows {
            let [left, _, right, _] = extent(ink);
            assert!(
                left > f32::from(pane.left()) - 0.5 && right < f32::from(pane.right()) + 0.5,
                "{row:?} from {left} to {right} in {pane:?}"
            );
        }
        let [first, second] = [0, 1].map(|row| extent(&rows[&(48, row)]));
        // Each stands on the edge of a pixel.
        assert!(first[3] < second[1] + 0.5, "{first:?} over {second:?}");
        let heading = cx.debug_bounds("font-size 48").expect("the size is said");
        assert!(first[1] > f32::from(heading.bottom()), "{first:?} over {heading:?}");
    }

    // What is drawn as a shape is blurred where it ends inside a pixel. The window of the tests has 2 to a px.
    #[test]
    fn a_row_stands_on_the_edge_of_a_pixel() {
        let hub = hub(&[("a.ttf", "font")]);
        let mut app = TestAppContext::single();
        let (root, cx) = font_opened(&mut app, &hub, || reads_font(SAMPLE, &["", "A"]));
        click(&root, cx, "font-field");
        type_text(&root, cx, "A");
        for (row, ink) in PAINTED.take() {
            let bottom = extent(&ink)[3] * 2.;
            assert!((bottom - bottom.round()).abs() < 0.01, "{row:?} stands at {bottom}");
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
            let hub = slow_hub(&[("a.PDF", "%PDF")]);
            READER.set(Some(|| drawer("keys", 1, 0)));
            let text = format!("見て\n@{ATTACHED}a.PDF");
            let entries = json!([{"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]}]);
            let mut app = TestAppContext::single();
            let (root, cx) = session(&mut app, true, entries, json!([]));
            root.update(cx, |root, _| {
                root.connection.move_for_test(hub.url.clone());
            });
            tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
            press_and_let_go(&root, cx, "enter");
            hub_answered(&root, cx);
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

            let hub = slow_hub(&[("a.PDF", "%PDF")]);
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
            cx.update(|window, _| window.activate_window());
            tab_until(&root, cx, |at| at == "files:panel-file-viewer");
            press_and_let_go(&root, cx, "enter");
            hub_answered(&root, cx);
            settle(&root, cx);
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
            assert!(root.read_with(cx, |root, cx| root.panel_file_input(cx).is_some()));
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
                sh(r#"read -r size; printf '27\n{"Err":"viewer-pdf-locked"}'; cat > /dev/null"#)
            });
            open(&root, cx);
            assert!(drawn(cx, "file-viewer-said パスワードが付いているので、開けません。"));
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

        // As they go on through the text of a file.
        #[test]
        fn the_keys_that_scroll_go_on_to_the_next_slide_where_no_more_of_this_one_is_left() {
            let hub = hub(&[("a.pptx", "PPTX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("slide-keys", 5, 0));
            let press = |cx: &mut VisualTestContext, key: &str| {
                cx.simulate_keystrokes(key);
                redraw(&root, cx);
            };
            sent(&root, cx, "/repo/a.pptx");
            click(&root, cx, "sent-file-chip");
            for (key, place) in [
                ("pagedown", "file-viewer-place 2 / 5"),
                ("down", "file-viewer-place 3 / 5"),
                ("space", "file-viewer-place 4 / 5"),
                ("home", "file-viewer-place 1 / 5"),
                ("end", "file-viewer-place 5 / 5"),
                ("pagedown", "file-viewer-place 5 / 5"),
                ("pageup", "file-viewer-place 4 / 5"),
                ("up", "file-viewer-place 3 / 5"),
                ("shift-space", "file-viewer-place 2 / 5"),
            ] {
                press(cx, key);
                assert!(drawn(cx, place), "{key}: {place}");
            }

            // Of one higher than the box, all is seen first.
            for _ in 0..3 {
                click(&root, cx, "file-viewer-zoom-in");
            }
            let above = |cx: &mut VisualTestContext, slide: &'static str| {
                let slide = cx.debug_bounds(slide).expect("the slide is drawn");
                f32::from(slide.top() - cx.debug_bounds("file-viewer-pages").unwrap().top())
            };
            let middle = above(cx, "file-viewer-page 2");
            press(cx, "down");
            assert!((above(cx, "file-viewer-page 2") - (middle - 40.)).abs() < 1.);
            let mut last = above(cx, "file-viewer-page 2");
            for _ in 0..9 {
                press(cx, "pagedown");
                if drawn(cx, "file-viewer-place 3 / 5") {
                    break;
                }
                let now = above(cx, "file-viewer-page 2");
                assert!(now < last - 1., "{now} after {last}");
                last = now;
            }
            // The next one is shown from its top, by an arrow too, however far down this one was.
            assert!((above(cx, "file-viewer-page 3") - 12.).abs() < 1.);
            press(cx, "pagedown");
            press(cx, "right");
            assert!((above(cx, "file-viewer-page 4") - 12.).abs() < 1.);
            press(cx, "home");
            press(cx, "down");
            assert!(above(cx, "file-viewer-page 1") < 0.);
            press(cx, "home");
            assert!((above(cx, "file-viewer-page 1") - 12.).abs() < 1.);
            close(&root, cx);
            asked("slide-keys");
        }

        // The pointer stays on 「次のスライド」 as it is pressed again and again.
        #[test]
        fn the_buttons_to_the_slides_stay_where_they_are_as_the_number_of_the_slide_gets_longer() {
            let hub = hub(&[("a.pptx", "PPTX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("many-slides", 120, 0));
            sent(&root, cx, "/repo/a.pptx");
            click(&root, cx, "sent-file-chip");
            let buttons = |cx: &mut VisualTestContext| {
                ["file-viewer-previous", "file-viewer-next"].map(|button| cx.debug_bounds(button).expect("a button"))
            };
            assert!(drawn(cx, "file-viewer-place 1 / 120"));
            let first = buttons(cx);
            for _ in 0..9 {
                cx.simulate_keystrokes("right");
            }
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-place 10 / 120"));
            assert_eq!(buttons(cx), first);
            cx.simulate_keystrokes("end");
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-place 120 / 120"));
            assert_eq!(buttons(cx), first);
            close(&root, cx);
            asked("many-slides");
        }

        #[test]
        fn a_slide_stays_whole_as_the_window_is_resized() {
            let hub = hub(&[("a.pptx", "PPTX")]);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, || drawer("resized-slide", 2, 0));
            sent(&root, cx, "/repo/a.pptx");
            click(&root, cx, "sent-file-chip");
            for (width, height) in [(1400., 900.), (720., 480.), (900., 1200.)] {
                cx.simulate_resize(size(px(width), px(height)));
                redraw(&root, cx);
                let slide = cx.debug_bounds("file-viewer-page 1").unwrap();
                let pages = cx.debug_bounds("file-viewer-pages").unwrap();
                let [across, down] = [
                    pages.size.width - slide.size.width,
                    pages.size.height - slide.size.height,
                ];
                assert!(
                    across.min(down) >= px(23.) && across.min(down) <= px(25.),
                    "{slide:?} in {pages:?}"
                );
                assert!(
                    (slide.center().x - pages.center().x).abs() < px(1.),
                    "{slide:?} in {pages:?}"
                );
                assert!(
                    (slide.center().y - pages.center().y).abs() < px(1.),
                    "{slide:?} in {pages:?}"
                );
            }

            // What is in the middle of one zoomed in on stays there.
            cx.simulate_resize(size(px(1400.), px(900.)));
            redraw(&root, cx);
            for _ in 0..7 {
                click(&root, cx, "file-viewer-zoom-in");
            }
            assert!(drawn(cx, "file-viewer-zoom 125%"));
            for (width, height) in [(1400., 900.), (1000., 700.), (1400., 1000.)] {
                cx.simulate_resize(size(px(width), px(height)));
                redraw(&root, cx);
                let slide = cx.debug_bounds("file-viewer-page 1").unwrap();
                let pages = cx.debug_bounds("file-viewer-pages").unwrap();
                assert!(slide.size.height > pages.size.height);
                let off = slide.center() - pages.center();
                assert!(off.x.abs() < px(1.) && off.y.abs() < px(1.), "{slide:?} in {pages:?}");
            }
            close(&root, cx);
            asked("resized-slide");
        }

        #[test]
        fn a_pptx_opened_by_a_key_is_gone_through_by_its_buttons() {
            let hub = slow_hub(&[("a.pptx", "PPTX")]);
            READER.set(Some(|| drawer("slide-buttons", 3, 0)));
            let text = format!("見て\n@{ATTACHED}a.pptx");
            let entries = json!([{"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]}]);
            let mut app = TestAppContext::single();
            let (root, cx) = session(&mut app, true, entries, json!([]));
            root.update(cx, |root, _| {
                root.connection.move_for_test(hub.url.clone());
            });
            tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
            press_and_let_go(&root, cx, "enter");
            hub_answered(&root, cx);
            settle(&root, cx);
            assert!(drawn(cx, "file-viewer-place 1 / 3"));
            for button in [
                "slide-previous",
                "slide-next",
                "zoom-out",
                "zoom-in",
                "zoom-whole",
                "open-elsewhere",
                "save",
                "close",
                "slide-previous",
                "slide-next",
            ] {
                tab(&root, cx, false);
                assert_eq!(at(&root, cx), format!("viewer:{button}"));
            }
            for (key, place) in [
                ("enter", "file-viewer-place 2 / 3"),
                ("space", "file-viewer-place 3 / 3"),
                ("enter", "file-viewer-place 3 / 3"),
            ] {
                press_and_let_go(&root, cx, key);
                assert!(drawn(cx, place), "{place}");
                assert_eq!(at(&root, cx), "viewer:slide-next", "it keeps the keys");
            }
            tab(&root, cx, true);
            press_and_let_go(&root, cx, "enter");
            assert!(drawn(cx, "file-viewer-place 2 / 3"));
            close(&root, cx);
            asked("slide-buttons");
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

    /// A process that reads any file as the app reads `book`, each chapter of it when it is asked for.
    fn as_book(book: &[u8]) -> Command {
        // The part asked for comes last, after the three chapters.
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
            assert_eq!(root.read_with(cx, |root, cx| root.palette_open(cx)), is_open);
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
                let view = (stop.within.first()).map_or(stop.bounds(), |within| within.bounds());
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
            // Beside the text: a code that is pressed takes the focus itself.
            let stage = cx.debug_bounds("file-viewer-stage").expect("the box is drawn");
            let beside = gpui::point(stage.left() + px(260.), stage.center().y);
            cx.simulate_click(beside, Modifiers::none());
            redraw(&root, cx);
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

    // Light's raised surface is as white as what is under it, and its border is not the color of a quotation's line.
    #[test]
    fn in_light_the_entry_of_the_chapter_shown_is_set_off_and_a_quotation_drawn_in_parts_has_one_line() {
        let hub = hub(&[("book.epub", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = opened_book(&mut app, &hub, || {
            let quotation = format!("<blockquote>{}</blockquote>", "<p>引用</p>".repeat(60));
            book_of([&quotation, "<p>b</p>", "<p>c</p>"], &[])
        });
        cx.update(|_, cx| theme::draw_with(&BuiltinTheme::Light.values(), cx));
        // Once it has faded in.
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        let entry = cx.debug_bounds("file-viewer-book-entry 章 1").expect("it is in view");
        let boxes = painted_boxes(cx);
        // The last of them: the Viewer is over the rest of the window.
        let row = (boxes.iter())
            .rfind(|b| b.ground & 0xff != 0 && b.bounds.size.height < px(40.) && b.bounds.contains(&entry.center()));
        let ground = row.expect("the row has a ground").ground;
        assert!(ground >> 24 < 0xf8, "#{ground:08x} on #fafafa");

        wheel(&root, cx, 900.);
        let left = cx
            .debug_bounds("file-viewer-book-part 0 1")
            .expect("it is in view")
            .left();
        let lines: Vec<_> = cx.update(|window, _| {
            let scale = window.scale_factor();
            (window.painted_quads().into_iter())
                .filter_map(|quad| {
                    let seen = quad.bounds.intersect(&quad.content_mask.bounds);
                    let seen = seen.map(|at| px(at.0 / scale));
                    let is_line = seen.size.width == px(2.) && (seen.left() - left).abs() <= px(1.);
                    is_line.then(|| quad.background.as_solid())
                })
                .collect()
        });
        assert!(lines.len() > 2, "beside both parts and between them: {lines:?}");
        assert!(lines.iter().all(|line| *line == lines[0]), "{lines:?}");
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
                    stop.within.first().expect("the chapter scrolls").bounds(),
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
                let view = stop.within.first().expect("the chapter scrolls").bounds();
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
