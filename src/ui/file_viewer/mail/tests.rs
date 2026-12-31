// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#746 on what reads a mail. `tests/fixtures/mail/` has the same mail in ISO-2022-JP
//! (`mail.eml`) and as Outlook saves one (`mail.msg`).

use std::io::{Cursor, Write};
use std::path::Path;

use cfb::CompoundFile;
use encoding_rs::{EUC_JP, ISO_2022_JP, KOI8_R, SHIFT_JIS, UTF_8, WINDOWS_1252};

use super::super::formats::{Contents, Format};
use super::{BROKEN, CUT, EMBEDDED, MAX_BODY, Mail, NO_BODY, NO_CONTENTS, ONLY_RTF, SEALED, here, read, take};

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

// Condition 1, of what older mail programs and scripts write: as it is, in an encoding that is not said, or by a name that
// mail-parser does not know.
#[test]
fn a_mail_that_does_not_say_its_encoding_is_read_in_it() {
    for encoding in [ISO_2022_JP, SHIFT_JIS, EUC_JP, UTF_8] {
        for kind in ["", "; charset=us-ascii", "; charset=cp932"] {
            let eml = format!(
                "From: \"表 花子\" <hanako@example.jp>\r\nTo: 中村 太郎 <taro@example.jp>\r\nSubject: 表の件\r\n\
                 Content-Type: multipart/mixed; boundary=b\r\n\r\n\
                 --b\r\nContent-Type: text/plain{kind}\r\n\r\nソフトの表です。\r\n\
                 --b\r\nContent-Type: text/csv; name=\"表計算.csv\"\r\nContent-Disposition: attachment\r\n\r\na,b\r\n\
                 --b\r\nContent-Type: message/rfc822\r\n\r\nSubject: 前の件\r\n\r\na\r\n--b--\r\n"
            );
            let name = format!("{}{kind}", encoding.name());
            let mail = mail(&name, &encoding.encode(&eml).0);
            assert_eq!(mail.from, "表 花子 <hanako@example.jp>", "{name}");
            assert_eq!(mail.to, "中村 太郎 <taro@example.jp>", "{name}");
            assert_eq!((&*mail.subject, &*mail.body), ("表の件", "ソフトの表です。"), "{name}");
            let names: Vec<&str> = mail.attachments.iter().map(|file| &*file.name).collect();
            assert_eq!(names, ["表計算.csv", "前の件.eml"], "{name}");
        }
    }
    // As Python writes them.
    let cp932 = concat!(
        "Subject: =?cp932?b?ie+LY4LMjI8=?=\r\nContent-Type: application/x-other\r\n",
        "Content-Disposition: attachment; filename*=cp932''%95%5C.csv\r\n\r\na"
    );
    let cp932 = mail("cp932", cp932.as_bytes());
    assert_eq!((&*cp932.subject, &*cp932.attachments[0].name), ("会議の件", "表.csv"));

    for (name, subject) in [
        ("iso-2022-jp-2", "=?iso-2022-jp-2?B?GyRCMnE1RCRON28bKEI=?="),
        ("eucJP-win", "=?eucJP-win?B?svG1xKTOt+8=?="),
    ] {
        let eml = format!("Subject: {subject}\r\n\r\na");
        assert_eq!(mail(name, eml.as_bytes()).subject, "会議の件", "{name}");
    }
}

// The bytes of a name or a subject may be too few to tell by them alone: those of these are letters of Windows' too.
#[test]
fn a_short_name_that_does_not_say_its_encoding_is_read_in_that_of_the_mail() {
    for kind in ["", "; charset=Shift_JIS"] {
        let eml = format!(
            "From: 田中 <taro@example.jp>\r\nSubject: 予定表\r\nContent-Type: text/plain{kind}\r\n\r\n資料を送ります。"
        );
        let mail = mail(kind, &shift_jis(&eml));
        assert_eq!(
            (&*mail.from, &*mail.subject, &*mail.body),
            ("田中 <taro@example.jp>", "予定表", "資料を送ります。"),
            "{kind}"
        );
    }
    // Also when it is said by a name that mail-parser does not know, as Python writes it.
    let few = "Subject: a\r\nContent-Type: text/plain; charset=\"cp932\"\r\n\r\n担当: 田中";
    assert_eq!(mail("cp932", &shift_jis(few)).body, "担当: 田中");
    let greeting = "Subject: Привет\r\nContent-Type: text/plain; charset=koi8-r\r\n\r\na";
    assert_eq!(mail("koi8-r", &KOI8_R.encode(greeting).0).subject, "Привет");

    // The text says its own, in which the name of the file is not.
    for (encoding, body) in [(ISO_2022_JP, "資料"), (UTF_8, "資料を送ります。")] {
        let text = format!(
            "Subject: a\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n\
             --b\r\nContent-Type: text/plain; charset={}\r\n\r\n{body}\r\n--b\r\n",
            encoding.name()
        );
        for name in ["予定表.xls", "在庫表.xls"] {
            let file = format!("Content-Disposition: attachment; filename=\"{name}\"\r\n\r\na\r\n--b--\r\n");
            let mut eml = encoding.encode(&text).0.into_owned();
            eml.extend(shift_jis(&file));
            let mail = mail(name, &eml);
            assert_eq!(
                (&*mail.body, &*mail.attachments[0].name),
                (body, name),
                "{}",
                encoding.name()
            );
        }
    }

    let (from, subject, body) = (shift_jis("田中"), shift_jis("契約"), shift_jis("資料を送ります。"));
    let streams: &[(&str, &[u8])] = &[("0042001E", &from), ("0037001E", &subject), ("1000001E", &body)];
    let msg = mail("msg", &msg(streams, &[]));
    assert_eq!(
        (&*msg.from, &*msg.subject, &*msg.body),
        ("田中", "契約", "資料を送ります。")
    );
}

// The letters with accents, and the quotes and dashes of Windows, are not Japanese, also when two are side by side.
#[test]
fn a_mail_in_a_language_of_europe_that_does_not_say_its_encoding_is_read_in_that_of_windows() {
    let body = "Viele Grüße\r\nMüller\r\nI don’t know – La réunion créée hier est annulée.";
    for kind in ["", "; charset=us-ascii"] {
        let eml =
            format!("From: Müller <m@example.jp>\r\nSubject: réunion\r\nContent-Type: text/plain{kind}\r\n\r\n{body}");
        let mail = mail(kind, &WINDOWS_1252.encode(&eml).0);
        assert_eq!(
            (&*mail.from, &*mail.subject, mail.body),
            ("Müller <m@example.jp>", "réunion", body.replace("\r\n", "\n")),
            "{kind}"
        );
    }
    // Every other byte of these is one of ASCII's.
    let test = shift_jis("Subject: a\r\nContent-Type: text/plain; charset=us-ascii\r\n\r\nテスト");
    assert_eq!(mail("test", &test).body, "テスト");
}

// A program that cuts a line by its bytes leaves a part of a letter.
#[test]
fn a_mail_in_utf_8_with_a_broken_letter_is_still_read_in_it() {
    let said = "会議の件".as_bytes();
    let broken = &said[..said.len() - 1];
    let eml = [&b"Subject: "[..], broken, b"\r\n\r\n", broken, b"\r\nab"].concat();
    let mail = mail("broken", &eml);
    assert_eq!((&*mail.subject, &*mail.body), ("会議の\u{fffd}", "会議の\u{fffd}\nab"));
}

#[test]
fn who_a_mail_is_to_and_when_it_was_sent_are_read_as_some_programs_say_them() {
    let eml = concat!(
        "\u{feff}From: a@example.jp\r\nDate: Fri, 12 Sep 1997 10:11:12 JST\r\n",
        "To: undisclosed-recipients:;\r\nTo: b@example.jp\r\nCc: 営業: c@example.jp, d@example.jp;\r\n\r\na"
    );
    // A mark of the encoding or an empty line may be before the first of its lines.
    for eml in [eml, &format!("\r\n{}", eml.trim_start_matches('\u{feff}'))] {
        let mail = mail("eml", eml.as_bytes());
        assert_eq!(mail.from, "a@example.jp");
        assert_eq!(mail.to, "undisclosed-recipients, b@example.jp");
        assert_eq!(mail.cc, "c@example.jp, d@example.jp");
        // 01:11:12 in UTC.
        assert_eq!(mail.date, here(874_026_672));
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

    // What a mailing list adds is not all there is.
    let footer = concat!(
        "From: a@example.jp\r\nContent-Type: multipart/mixed; boundary=a\r\n\r\n",
        "--a\r\nContent-Type: multipart/alternative; boundary=b\r\n\r\n",
        "--b\r\nContent-Type: text/plain\r\n\r\n\r\n",
        "--b\r\nContent-Type: text/html\r\n\r\n<p>hello</p>\r\n--b--\r\n",
        "--a\r\nContent-Type: text/plain\r\n\r\nthe list\r\n--a--\r\n"
    );
    let words = mail("footer", footer.as_bytes()).body;
    assert_eq!(words.split_whitespace().collect::<Vec<_>>(), ["hello", "the", "list"]);

    // The end of the head is left out, as HTML allows.
    let html = concat!(
        "<html><head><meta charset=utf-8><title>題</title>",
        "<BODY class=a><header>お知らせ</header><p>本文</p></BODY></html>"
    );
    let eml = format!("From: a@example.jp\r\nContent-Type: text/html\r\n\r\n{html}");
    let msg = msg(&[("10130102", html.as_bytes())], &[(0x3fde, 65001)]);
    for bytes in [eml.as_bytes(), &msg] {
        let words = mail("no end of the head", bytes).body;
        assert_eq!(words.split_whitespace().collect::<Vec<_>>(), ["お知らせ", "本文"]);
    }
    // And the beginning of the body too, whose first words may be in no tag.
    for (html, text) in [
        (
            concat!(
                "<head>\n<!-- <p> --><meta charset=utf-8><title>題</title>",
                "<style>p { color: red }</style>\n<p>本文</p>"
            ),
            "本文",
        ),
        (
            "<head><meta charset=utf-8><title>通知</title>\n止まりました。<br>確かめてください。",
            "止まりました。\n確かめてください。",
        ),
        (
            "<head><title>1 <br> 2</title><meta name=a content = '1 > 0'>止まりました。",
            "止まりました。",
        ),
    ] {
        let eml = format!("From: a@example.jp\r\nContent-Type: text/html\r\n\r\n<html>{html}</html>");
        assert_eq!(mail("no body", eml.as_bytes()).body.trim(), text, "{html}");
    }
}

// RFC 2045, 5.2: as an old mail program or a script writes one.
#[test]
fn a_mail_whose_type_cannot_be_read_is_a_text() {
    for kind in ["text", "multipart/mixed; boundary=b", "multipart/mixed"] {
        let eml = format!("Subject: a\r\nContent-Type: {kind}\r\n\r\n本文です。");
        let mail = mail(kind, eml.as_bytes());
        assert_eq!((&*mail.body, mail.note), ("本文です。", None), "{kind}");
        assert!(mail.attachments.is_empty(), "{kind}");
        assert_eq!(taken(eml.as_bytes(), 0), Err(NO_CONTENTS), "{kind}");
    }
    let file = "Subject: a\r\nContent-Type: text; name=a.log\r\n\r\na";
    assert_eq!(mail("file", file.as_bytes()).attachments[0].name, "a.log");
}

// RFC 3676: a line that ends in a space goes on in the next, as Thunderbird and Apple Mail send a long one.
#[test]
fn a_line_folded_to_be_sent_is_one_again() {
    let flowed = |kind: &str, text: &str| {
        let eml = format!("From: a@example.jp\r\nContent-Type: text/plain; {kind}\r\n\r\n{text}");
        mail(kind, eml.as_bytes()).body
    };
    let text = "one \r\ntwo\r\n\r\n> three \r\n> four \r\nfive\r\n >six\r\n-- \r\nme";
    assert_eq!(
        flowed("format=flowed", text),
        "one two\n\n> three four \nfive\n>six\n-- \nme"
    );
    assert_eq!(
        flowed("format=flowed; delsp=yes", "https://example.jp/ \r\na/b"),
        "https://example.jp/a/b"
    );
    assert_eq!(flowed("charset=utf-8", "one \r\ntwo"), "one \ntwo");
}

#[test]
fn a_picture_shown_in_the_text_is_an_attachment_too_and_one_with_no_name_is_told_to_have_none() {
    let picture = concat!(
        "From: a@example.jp\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n",
        "--b\r\nContent-Type: text/plain\r\n\r\nhello\r\n",
        "--b\r\nContent-Type: image/jpeg\r\nContent-Disposition: inline\r\n\r\njpeg\r\n",
        "--b\r\nContent-Type: application/x-other\r\nContent-Disposition: attachment\r\n\r\nother\r\n--b--\r\n"
    );
    let mail = mail("picture", picture.as_bytes());
    let names: Vec<_> = (mail.attachments.iter())
        .map(|file| (&*file.name, file.unnamed))
        .collect();
    assert_eq!(names, [(".jpg", true), ("", true)]);
    assert_eq!(mail.body, "hello");
    assert_eq!(taken(picture.as_bytes(), 0), Ok(b"jpeg".into()));
}

// Gmail's own form of the text beside its HTML (AMP) is no file that was attached.
#[test]
fn a_text_in_a_form_for_gmail_alone_is_not_an_attachment() {
    let amp = concat!(
        "From: a@example.jp\r\nContent-Type: multipart/alternative; boundary=b\r\n\r\n",
        "--b\r\nContent-Type: text/plain\r\n\r\nhello\r\n",
        "--b\r\nContent-Type: text/x-amp-html\r\n\r\n<html amp4email></html>\r\n",
        "--b\r\nContent-Type: text/calendar\r\n\r\nBEGIN:VCALENDAR\r\n--b--\r\n"
    );
    let mail = mail("amp", amp.as_bytes());
    let names: Vec<_> = (mail.attachments.iter())
        .map(|file| (&*file.name, file.unnamed))
        .collect();
    assert_eq!(names, [(".ics", true)]);
    assert_eq!(taken(amp.as_bytes(), 0), Ok(b"BEGIN:VCALENDAR".into()));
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

    // ISO-2022-JP may turn back to Roman letters and at once to Japanese.
    let twice = msg(&[("10130102", b"\x1b$BI=\x1b(B\x1b$B7o\x1b(B")], &[(0x3fde, 50220)]);
    assert_eq!(mail("twice", &twice).body, "表件");
}

// A picture or a table that Outlook keeps as an object is in the mail, unlike a file shared by its link.
#[test]
fn an_object_put_in_the_text_of_a_msg_is_said_to_be_one() {
    let mut file = CompoundFile::open(Cursor::new(msg(&[("0037001F", &utf_16("件名"))], &[]))).unwrap();
    let object = "/__attach_version1.0_#00000000/__substg1.0_3701000D";
    file.create_storage_all(object).unwrap();
    let mut stream = file.create_stream(format!("{object}/CONTENTS")).unwrap();
    stream.write_all(b"picture").unwrap();
    drop(stream);
    file.create_storage("/__attach_version1.0_#00000001").unwrap();
    // One it is to that says nothing of them leaves the rest of the mail to be read.
    file.create_storage("/__recip_version1.0_#00000000").unwrap();
    let bytes = file.into_inner().into_inner();
    let mail = mail("object", &bytes);
    let sizes: Vec<u64> = mail.attachments.iter().map(|file| file.size).collect();
    assert_eq!((&*mail.subject, sizes), ("件名", vec![7, 0]));
    assert_eq!(taken(&bytes, 0), Err(EMBEDDED));
    assert_eq!(taken(&bytes, 1), Err(NO_CONTENTS));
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

    // Outlook keeps the text in RTF too, also when nothing was written.
    let nothing = msg(&[("1000001F", &utf_16(" \r\n")), ("10090102", b"LZFu")], &[]);
    for none in [
        msg(&[("0037001F", &subject)], &[]),
        nothing,
        b"Subject: a\r\n\r\n".to_vec(),
    ] {
        let none = mail("none", &none);
        assert_eq!((&*none.body, none.note.as_deref()), ("", Some(NO_BODY)));
    }

    // It has a text, which is encrypted.
    for sealed in [
        "Content-Type: application/pkcs7-mime; smime-type=enveloped-data; name=smime.p7m\r\n\r\na",
        "Content-Type: application/x-pkcs7-mime\r\n\r\na",
        concat!(
            "Content-Type: multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=b\r\n\r\n",
            "--b\r\nContent-Type: application/pgp-encrypted\r\n\r\nVersion: 1\r\n",
            "--b\r\nContent-Type: application/octet-stream\r\n\r\na\r\n--b--\r\n"
        ),
    ] {
        let mail = mail(sealed, format!("Subject: a\r\n{sealed}").as_bytes());
        assert_eq!((&*mail.body, mail.note.as_deref()), ("", Some(SEALED)), "{sealed}");
    }

    let long = format!("Subject: a\r\n\r\n{}", "あ".repeat(MAX_BODY));
    let long = mail("long", long.as_bytes());
    assert!(long.body.len() <= MAX_BODY && long.body.len() > MAX_BODY - 4);
    assert_eq!(long.note.as_deref(), Some(CUT));
}

// A line's end or a mark that turns the order of the letters would show another name than the file has.
#[test]
fn what_is_said_of_a_mail_is_one_line_and_not_endless() {
    let mail = mail(
        "names",
        &msg(
            &[
                ("0037001F", &utf_16("a\r\nb\u{202e}c")),
                ("0E04001F", &utf_16(&"x; ".repeat(50_000))),
            ],
            &[],
        ),
    );
    assert!(!mail.subject.contains(['\r', '\n', '\u{202e}']), "{:?}", mail.subject);
    assert!(mail.to.chars().count() <= 10_001 && mail.to.ends_with('…'));
}

// A mail to a whole department says all it is to.
#[test]
fn a_mail_to_many_says_each_of_them() {
    let to: Vec<String> = (0..150)
        .map(|at| format!("山田 花子 {at} <hanako.{at}@example.jp>"))
        .collect();
    let eml = format!("Subject: a\r\nTo: {}\r\n\r\na", to.join(",\r\n "));
    assert_eq!(mail("many", eml.as_bytes()).to, to.join(", "));
}

// Condition 7.
#[test]
fn a_broken_mail_is_said_to_be() {
    let msg = fixture("mail/mail.msg");
    let zip = fixture("archive/folders.zip");
    for broken in [&msg[..600], &msg[..8], &zip[..], b"\r\n\r\n"] {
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
                Contents::Mail(_) | Contents::Text(_) | Contents::Refused(_)
            ));
            for part in 0..3 {
                let _ = taken(cut, part);
            }
        }
    }
}

// Other files are called `.msg` too: what defines the messages of a robot, or translates those of a program.
#[test]
fn a_text_that_is_no_mail_is_shown_as_a_text() {
    let text = "# 位置\nfloat32 x\nstring frame_id\n";
    assert_eq!(read(text.into(), 0), Contents::Text(text.into()));
    assert!(taken(text.as_bytes(), 0).is_err());
    // An empty one is not broken: the Viewer says that it is empty.
    assert_eq!(read(Vec::new(), 0), Contents::Text(String::new()));
    assert!(taken(b"", 0).is_err());
}

#[test]
fn every_line_break_of_a_text_is_read_as_one() {
    let body = utf_16("a\r\nb\rc\n\r\nd\0e\r\r\nf");
    assert_eq!(
        mail("msg", &msg(&[("1000001F", &body)], &[])).body,
        "a\nb\nc\n\nde\n\nf"
    );
}
