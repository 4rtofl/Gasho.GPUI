// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#746 on what reads a mail. `tests/fixtures/mail/` has the same mail in ISO-2022-JP
//! (`mail.eml`) and as Outlook saves one (`mail.msg`).

use std::io::{Cursor, Write};
use std::path::Path;

use cfb::CompoundFile;
use encoding_rs::SHIFT_JIS;

use super::super::formats::{Contents, Format};
use super::{BROKEN, MAX_BODY, Mail, NO_BODY, NO_CONTENTS, ONLY_RTF, here, read, take};

fn fixture(name: &str) -> Vec<u8> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    std::fs::read(folder.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn mail(name: &str, bytes: &[u8]) -> Mail {
    match read(bytes.to_vec(), 0) {
        Contents::Mail(mail) => mail,
        other => panic!("{name}: {other:?}"),
    }
}

fn taken(bytes: &[u8], part: usize) -> Result<Vec<u8>, &'static str> {
    let mut taken = Vec::new();
    take(bytes, part, &mut taken).map(|()| taken)
}

/// A msg that has `streams`, each by its property and its type (`1000001F`), and the numbers `longs`.
fn msg(streams: &[(&str, &[u8])], longs: &[(u32, u32)]) -> Vec<u8> {
    let mut file = CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    for (name, value) in streams {
        let mut stream = file.create_stream(format!("/__substg1.0_{name}")).unwrap();
        stream.write_all(value).unwrap();
    }
    let mut fixed = vec![0; 32];
    for (property, value) in longs {
        for part in [(property << 16) + 3, 0, *value, 0] {
            fixed.extend(part.to_le_bytes());
        }
    }
    let mut stream = file.create_stream("/__properties_version1.0").unwrap();
    stream.write_all(&fixed).unwrap();
    drop(stream);
    file.into_inner().into_inner()
}

fn utf_16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn shift_jis(text: &str) -> Vec<u8> {
    SHIFT_JIS.encode(text).0.into_owned()
}

// Conditions 1 and 2.
#[test]
fn a_mail_in_iso_2022_jp_and_the_same_from_outlook_are_read_alike() {
    for name in ["mail/mail.eml", "mail/mail.msg"] {
        assert_eq!(Format::of(name).map(|format| format.id), Some("mail"));
        let mail = mail(name, &fixture(name));
        assert_eq!(mail.subject, "打ち合わせの日程と、資料の表について（①と②）", "{name}");
        assert_eq!(mail.from, "山田 花子 <hanako@example.jp>", "{name}");
        assert_eq!(mail.to, "佐藤 太郎 <taro@example.jp>, team@example.jp", "{name}");
        assert_eq!(mail.cc, "鈴木 <suzuki@example.jp>", "{name}");
        // 15:07:05 in Japan.
        assert_eq!(mail.date, here(1_765_692_425), "{name}");
        assert_eq!(
            mail.body, "佐藤さん\n\n来週の打ち合わせの資料を送ります。\n表は Shift_JIS です。\n\n山田",
            "{name}"
        );
        assert_eq!(mail.note, None, "{name}");
    }
}

// Conditions 3 and 4: what is opened and what is saved are what `take` gives.
#[test]
fn an_attachment_is_given_as_it_was_attached() {
    for (name, old) in [
        ("mail/mail.eml", "前回の議事録.eml"),
        ("mail/mail.msg", "前回の議事録.msg"),
    ] {
        let bytes = fixture(name);
        let attachments = mail(name, &bytes).attachments;
        let names: Vec<&str> = attachments.iter().map(|file| &*file.name).collect();
        assert_eq!(names, ["shot.png", "表.txt", old]);
        assert_eq!(taken(&bytes, 0), Ok(fixture("archive/shot.png")), "{name}");
        assert_eq!(taken(&bytes, 1), Ok(shift_jis("ひょう\r\n")), "{name}");
        for (part, file) in attachments.iter().enumerate() {
            let size = taken(&bytes, part).map(|taken| taken.len() as u64);
            assert_eq!(size, Ok(file.size), "{name}: {}", file.name);
        }
        assert_eq!(taken(&bytes, 3), Err(NO_CONTENTS), "{name}");
    }
}

#[test]
fn a_mail_attached_to_another_is_a_mail_of_its_own() {
    for name in ["mail/mail.eml", "mail/mail.msg"] {
        let old = taken(&fixture(name), 2).unwrap();
        let mail = mail(name, &old);
        assert_eq!(mail.subject, "前回の議事録", "{name}");
        assert_eq!(mail.from, "山田 花子 <hanako@example.jp>", "{name}");
        assert_eq!(mail.date, here(1_765_069_200), "{name}");
        assert_eq!(mail.body, "前回の議事録です。", "{name}");
        assert_eq!(mail.attachments.len(), 1, "{name}");
        assert_eq!(taken(&old, 0), Ok(fixture("archive/shot.png")), "{name}");
    }
}

// Condition 5.
#[test]
fn a_mail_of_html_alone_is_read_as_its_text() {
    let eml = fixture("mail/html.eml");
    let text = "お知らせ & お願い\n1 < 2\nつぎの行\n月 火";
    assert_eq!(mail("html.eml", &eml).body, text);

    let start = eml.windows(4).position(|four| four == b"\r\n\r\n").unwrap() + 4;
    let iso_2022_jp = msg(&[("10130102", &eml[start..])], &[(0x3fde, 50220)]);
    assert_eq!(mail("a msg", &iso_2022_jp).body, text);

    // A mail program that writes the text of its HTML may leave it empty.
    let empty = concat!(
        "From: a@example.jp\r\nContent-Type: multipart/alternative; boundary=b\r\n\r\n",
        "--b\r\nContent-Type: text/plain\r\n\r\n\r\n",
        "--b\r\nContent-Type: text/html\r\n\r\n<p>hello</p>\r\n--b--\r\n"
    );
    let empty = mail("empty", empty.as_bytes());
    assert_eq!((&*empty.body, empty.attachments.len()), ("hello", 0));
}

#[test]
fn a_picture_shown_in_the_text_is_an_attachment_too_and_one_with_no_name_is_given_one() {
    let picture = concat!(
        "From: a@example.jp\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n",
        "--b\r\nContent-Type: text/plain\r\n\r\nhello\r\n",
        "--b\r\nContent-Type: image/jpeg\r\nContent-Disposition: inline\r\n\r\njpeg\r\n",
        "--b\r\nContent-Type: application/x-other\r\nContent-Disposition: attachment\r\n\r\nother\r\n--b--\r\n"
    );
    let mail = mail("picture", picture.as_bytes());
    let names: Vec<&str> = mail.attachments.iter().map(|file| &*file.name).collect();
    assert_eq!(names, ["添付 1.jpg", "添付 2"]);
    assert_eq!(mail.body, "hello");
    assert_eq!(taken(picture.as_bytes(), 0), Ok(b"jpeg".into()));
}

// Condition 2, of a msg that is not in Unicode: an older Outlook's, or one saved as 「Outlook メッセージ形式」.
#[test]
fn a_msg_in_the_code_page_of_windows_is_read_in_it() {
    let (subject, body) = (shift_jis("表の件"), shift_jis("ソフトの一覧です。"));
    let streams: &[(&str, &[u8])] = &[("0037001E", &subject), ("1000001E", &body)];
    // It says Shift_JIS, or only that it was sent in ISO-2022-JP, or nothing.
    for longs in [&[(0x3ffd, 932), (0x3fde, 50220)][..], &[(0x3fde, 50220)], &[]] {
        let mail = mail("shift_jis", &msg(streams, longs));
        assert_eq!(
            (&*mail.subject, &*mail.body),
            ("表の件", "ソフトの一覧です。"),
            "{longs:?}"
        );
    }
    let utf_8 = msg(&[("0037001E", "表の件".as_bytes())], &[(0x3fde, 65001)]);
    assert_eq!(mail("utf-8", &utf_8).subject, "表の件");
}

#[test]
fn a_mail_whose_text_is_not_shown_says_why() {
    let subject = utf_16("件名");
    let rtf = msg(&[("0037001F", &subject), ("10090102", b"LZFu")], &[]);
    let rtf = mail("rtf", &rtf);
    assert_eq!(
        (&*rtf.subject, &*rtf.body, rtf.note.as_deref()),
        ("件名", "", Some(ONLY_RTF))
    );

    for none in [msg(&[("0037001F", &subject)], &[]), b"Subject: a\r\n\r\n".to_vec()] {
        let none = mail("none", &none);
        assert_eq!((&*none.body, none.note.as_deref()), ("", Some(NO_BODY)));
    }

    let long = format!("Subject: a\r\n\r\n{}", "あ".repeat(MAX_BODY));
    let long = mail("long", long.as_bytes());
    assert!(long.body.len() <= MAX_BODY && long.body.len() > MAX_BODY - 4);
    assert!(long.note.is_some_and(|note| note.contains("1MB")));
}

// A line's end or a mark that turns the order of the letters would show another name than the file has.
#[test]
fn what_is_said_of_a_mail_is_one_line_and_not_endless() {
    let mail = mail(
        "names",
        &msg(
            &[
                ("0037001F", &utf_16("a\r\nb\u{202e}c")),
                ("0E04001F", &utf_16(&"x; ".repeat(5000))),
            ],
            &[],
        ),
    );
    assert!(!mail.subject.contains(['\r', '\n', '\u{202e}']), "{:?}", mail.subject);
    assert!(mail.to.chars().count() <= 1001 && mail.to.ends_with('…'));
}

// Condition 7.
#[test]
fn a_broken_mail_is_said_to_be() {
    let msg = fixture("mail/mail.msg");
    let zip = fixture("archive/folders.zip");
    for broken in [&msg[..600], &msg[..8], &zip[..], b"", b"\r\n\r\nhello", b"hello"] {
        assert_eq!(read(broken.to_vec(), 0), Contents::Refused(BROKEN.into()));
        assert!(taken(broken, 0).is_err());
    }
    // One that is another file made by Office is not a mail either.
    let mut other = CompoundFile::create(Cursor::new(Vec::new())).unwrap();
    other
        .create_stream("/WordDocument")
        .unwrap()
        .write_all(b"word")
        .unwrap();
    let other = other.into_inner().into_inner();
    assert_eq!(read(other, 0), Contents::Refused(BROKEN.into()));

    // Cut anywhere, it is refused or read as far as it goes, and nothing else comes of it.
    for bytes in [msg, fixture("mail/mail.eml")] {
        for end in (0..bytes.len()).step_by(97) {
            let cut = &bytes[..end];
            assert!(matches!(
                read(cut.to_vec(), 0),
                Contents::Mail(_) | Contents::Refused(_)
            ));
            for part in 0..3 {
                let _ = taken(cut, part);
            }
        }
    }
}
