// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#661, tried on Gasho Canary's window through a gasho-hub of the test's own
//! (Linux), and on the parts under it; and those of 4rtofl/Gasho.GPUI#709, on a workbook.

use std::path::Path;

use gasho_gpui::i18n;
use gasho_gpui::image_view::{Point, Size};
use merman::svg::TextStyle;
use resvg::tiny_skia::Pixmap;
use resvg::usvg::fontdb::Database;
use resvg::usvg::{Group, Node, Tree, WriteOptions};

use super::super::fonts::DEJAVU_SANS_FILE;
use super::diagram::Drawing;
use super::formats::{Contents, Format, kind};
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
    // One that no format reads is not too large to be opened elsewhere.
    assert!(format_for("a.zip", MAX_BYTES).err().is_some_and(|why| why != TOO_LARGE));
    assert!(format_for("notes.md", 1024 * 1024).is_ok());
    // Logs are often larger than a text shown.
    assert!(format_for("a.jsonl", 10 * 1024 * 1024).is_ok());
    let why = format_for("a.json", 10 * 1024 * 1024 + 1).err().map(i18n::text);
    assert!(why.as_ref().is_some_and(|why| why.contains("10MB まで")), "{why:?}");
}

// Of a file with the name of a text, its format is not the reason, nor is a text of 50 MB one that could be shown.
#[test]
fn a_text_too_large_is_said_to_be_and_how_large_one_is_shown() {
    let said = |name: &str, size: u64| format_for(name, size).err().map(i18n::text);
    let large = "大きすぎるので、中身は表示しません。テキストを表示できるのは 1MB までです。";
    for name in ["notes.txt", "server.LOG", "data.csv", "main.rs"] {
        for size in [1024 * 1024 + 1, MAX_BYTES + 1] {
            assert_eq!(said(name, size).as_deref(), Some(large), "{name}: {size}");
        }
    }
    let other = said("a.zip", 2 * 1024 * 1024).expect("no format reads it");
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
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    use std::process::Command;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use gasho_gpui::state::{MachineInfo, TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gpui::{
        Entity, EntityInputHandler as _, ExternalPaths, FileDropEvent, Focusable, KeyUpEvent, Keystroke, Modifiers,
        MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Point, ScrollDelta, ScrollEvent,
        ScrollHandle, TestAppContext, VisualTestContext, point, px, size,
    };
    use resvg::tiny_skia::Pixmap;
    use serde_json::json;

    use super::super::super::focus_ring::{self, focus_visible};
    use super::super::super::parts::{painted_boxes, window_for_test};
    use super::super::super::tab_stops::session_tests::{
        at, press_and_let_go, round_from_the_box, session, settle, tab, tab_to, tab_until,
    };
    use super::super::super::test_hub::{Reply, Server};
    use super::super::super::tests::{hub_event, root_for_test};
    use super::super::super::theme::{self, builtin::BuiltinTheme};
    use super::super::super::tooltip;
    use super::super::super::window_controls;
    use super::super::super::{CLONE_QUERY, INPUT, PALETTE, Popover, Root, Screen, SidePanel};
    use super::super::formats::Contents;
    use super::super::reader::READER;
    use super::super::{MAX_BYTES, PanelFileAt, Stage, TextPane, field, json, mermaid, text_focused};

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

    const OPENED: &str = "別のアプリに渡しました。開かないときは、保存したファイルを直接開いてください: ";

    /// Where the Viewer says `said` of what was pressed under its file.
    fn outcome(said: String) -> &'static str {
        format!("file-viewer-outcome {said}").leak()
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
        assert!(drawn(cx, outcome(format!("{OPENED}{}", file.display()))));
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
        let opened = outcome(format!("{OPENED}{}", file.display()));
        assert!(drawn(cx, opened));
        let folder = file.parent().unwrap();
        let saved = folder.join("saved.zip");
        cx.simulate_new_path_selection(|_| Some(saved.clone()));
        redraw(&root, cx);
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
        let hub = hub(&[("a.zip", "PK")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        sent(&root, cx, "/repo/a.zip");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-save");
        let nowhere = std::env::temp_dir().join(format!("gasho-gpui-nowhere-{}", std::process::id()));
        cx.simulate_new_path_selection(|_| Some(nowhere.join("a.zip")));
        redraw(&root, cx);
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
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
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
            assert!(root.read_with(cx, |root, _| root.palette.is_some()));
            cx.simulate_keystrokes("ctrl-k");
            settle(&root, cx);
            assert!(root.read_with(cx, |root, _| root.palette.is_none()));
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
            cx.update(|window, cx| text_focused(root.read(cx), window)),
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
        assert!(root.read_with(cx, |root, _| root.palette.is_none()));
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
    fn reads(read: fn(Vec<u8>) -> Contents, text: &str) -> Command {
        let mut command = sh(r#"cat > /dev/null; printf %s "$0" "$@""#);
        let answer = serde_json::to_string(&read(text.into())).unwrap();
        command.args(answer.as_bytes().chunks(100_000).map(OsStr::from_bytes));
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

    /// What was copied last.
    fn on_clipboard(cx: &mut VisualTestContext) -> Option<String> {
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
        let (root, cx) = window(&mut app, &hub, || reads(json::read, &numbers()));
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
        let (root, cx) = window(&mut app, &hub, || reads(json::read, &numbers()));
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
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
        });
        cx.simulate_resize(size(px(900.), px(900.)));
        read_in_panel(&root, cx, "a.json", &numbers());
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
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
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
        assert!(root.read_with(cx, |root, _| root.palette.is_none()));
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
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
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
        let (root, cx) = window(&mut app, &hub, || reads(json::read, JSON));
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

    /// The row of [`numbers`] that the foot of the box `view` cuts off below its middle, once the wheel has brought one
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
            !root.read_with(cx, |root, _| root.files.source),
            "files are shown as they were"
        );
        close(&root, cx);
        root.update(cx, |root, _| root.files.source = true);
        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "diagram-stage"), "it is the diagram that was pressed");
        assert!(root.read_with(cx, |root, _| root.files.source));
        close(&root, cx);
        root.update(cx, |root, _| root.files.source = false);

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
            detail.transcript.entries = before.chain((100..100 + after).map(said)).collect();
            detail.transcript.revision += 1;
        });
    }

    /// The conversation is drawn once, and what it asks for as it is drawn does not come yet.
    fn draw_once(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Root)) {
        root.update(cx, |root, cx| {
            change(root);
            root.parts.conversation.update(cx, |_, cx| cx.notify());
            cx.notify();
        });
    }

    #[test]
    fn the_conversation_stays_at_its_end_as_a_diagram_in_it_is_drawn() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
        let text = format!("{}{}", fenced(TALL), "\n\n続きです。".repeat(80));
        let conversation = |root: &Root| root.detail_ref().unwrap().scroll.clone();
        let panel = |root: &Root| root.files.scroll.clone();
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
        let scroll = root.read_with(cx, |root, _| panel(root));
        stays(cx, scroll);

        read_in_panel(&root, cx, "a.txt", "a");
        READER.set(Some(|| {
            let text = format!("{}{}", fenced(TALL), "\n\n続きです。".repeat(80));
            reads(super::super::formats::text, &text)
        }));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| reads(mermaid::read, TALL)));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
        const KEY: &str = "dock-file-a.md-0";
        let text = |code: &str| around(&fenced(code));
        for is_seen in [false, true] {
            READER.set(Some(|| reads(mermaid::read, TALL)));
            root.update(cx, |root, _| {
                root.detail_mut().unwrap().file_viewing.fences.forget();
            });
            read_in_panel(&root, cx, "a.md", &text(TALL));
            let scroll = root.read_with(cx, |root, _| root.files.scroll.clone());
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

            READER.set(Some(|| reads(mermaid::read, FLOW)));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
        read_in_panel(&root, cx, "a.md", &fenced(TALL));
        READER.set(Some(|| reads(mermaid::read, FLOW)));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
        // Lower than the diagram.
        cx.simulate_resize(size(px(1400.), px(500.)));
        let text = |code: &str| around(&fenced(code));
        read_in_panel(&root, cx, "a.md", &text(TALL));
        let scroll = root.read_with(cx, |root, _| root.files.scroll.clone());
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

        READER.set(Some(|| reads(mermaid::read, PIE)));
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
            reads(super::super::formats::text, &text)
        });
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| reads(mermaid::read, TALL)));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
        let text = [&*fenced(TALL), &fenced(FLOW), &"続きです。\n\n".repeat(80)].join("\n\n");
        read_in_panel(&root, cx, "a.md", &text);
        assert!(drawn(cx, "diagram-picture"));
        let scroll = root.read_with(cx, |root, _| root.files.scroll.clone());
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
        READER.set(Some(|| reads(mermaid::read, &long())));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, &long()));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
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
                    detail.scroll_to_sent(ROW, now, false);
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, &many()));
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
            root.detail_mut().unwrap().scroll_to_sent(ROW, now, false);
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
        said_around(&root, cx, 0, &fenced(TALL), 60);
        redraw(&root, cx);
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.clone());
        draw_once(&root, cx, |_| scroll.set_offset(point(px(0.), px(0.))));
        let now = cx.executor().now();
        draw_once(&root, cx, |root| {
            root.detail_mut().unwrap().scroll_to_sent(30, now, false);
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, &many()));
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
        READER.set(Some(|| reads(mermaid::read, &many())));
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
        READER.set(Some(|| reads(mermaid::read, FLOW)));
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
        READER.set(Some(|| reads(mermaid::read, FLOW)));
        let mut app = TestAppContext::single();
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        read_in_panel(&root, cx, "a.md", &fenced(FLOW));
        click(&root, cx, "diagram-source-1");
        click(&root, cx, "diagram-source-0");
        let tool = at(&root, cx);
        assert!(tool.contains("diagram-source"), "{tool}");
        READER.set(Some(|| reads(mermaid::read, PIE)));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, WIDE));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, TALL));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads(super::super::formats::text, &fenced(FLOW))));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads(super::super::formats::text, &fenced(FLOW))));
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

    // As a file does.
    #[test]
    fn what_lies_over_the_conversation_closes_as_a_diagram_opens() {
        let hub = hub(&[]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
        replied(&root, cx, &fenced(FLOW));
        READER.set(Some(|| reads(super::super::formats::text, &fenced(FLOW))));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "file-viewer-save");
        click(&root, cx, "diagram-large");
        assert!(drawn(cx, "diagram-stage"));
        let file = std::env::temp_dir().join(format!("gasho-under-a-diagram-{}.md", std::process::id()));
        cx.simulate_new_path_selection(|_| Some(file.clone()));
        redraw(&root, cx);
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(super::super::formats::text, &fenced(FLOW)));
        sent(&root, cx, "/repo/a.md");
        click(&root, cx, "sent-file-chip");
        READER.set(Some(|| reads(mermaid::read, FLOW)));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        READER.set(Some(|| reads(mermaid::read, FLOW)));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        READER.set(Some(|| reads(mermaid::read, FLOW)));
        let (root, cx) = session(&mut app, true, json!([]), json!([]));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.connected.server = hub.url.clone();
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
        READER.set(Some(|| reads(super::super::formats::text, &fenced(FLOW))));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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
        let (root, cx) = window(&mut app, &hub, || reads(mermaid::read, FLOW));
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

    /// A process that reads a workbook of two sheets, as `excel.rs` answers one: a cell starts with DEL, or with
    /// U+0080 when it has a number.
    fn two_sheets() -> Command {
        sh(r#"cat > /dev/null
            names='"names":["売上","内訳"]'
            if [ "$PART" = 0 ]; then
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
        let row = 1 + root.update(cx, |root, _| {
            root.viewed_table().expect("the table is read").place().0.0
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
        root.update(cx, |root, _| root.palette = Some(0));
        redraw(&root, cx);
        let place = |cx: &mut VisualTestContext| root.update(cx, |root, _| root.viewed_table().unwrap().place().1);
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
            sh(r#"cat > /dev/null; printf '{"refused":{"id":"viewer-excel-locked"}}'"#)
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
        root.update(cx, |root, _| root.viewed_sheets().unwrap().let_go(0));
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
                printf '],"table":{"rows":["\177%s"],"widths":[300],"merged":[],"cut":false}}}' "$PART""#)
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
            let (root, cx) = window(&mut app, &hub, || Command::new("cat"));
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
                    let field = root.read(cx).inputs[INPUT].clone();
                    field.update(cx, |field, cx| {
                        field.replace_text_in_range(None, "書きかけ", window, cx)
                    });
                }),
                "the mouse" => cx.simulate_mouse_down(place, MouseButton::Left, Modifiers::none()),
                "files dropped" => cx.simulate_event(FileDropEvent::Submit { position: place }),
                "files over the window" => cx.simulate_event(over()),
                _ => root.update(cx, |root, _| root.sidebar.filter_open = true),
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
        redraw(&root, cx);
        assert_eq!(hub.routes(), ["HEAD /media/m1/s1?path=%2Frepo%2Fa.zip"]);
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
}
