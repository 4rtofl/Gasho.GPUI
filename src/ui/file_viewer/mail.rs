// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is in a mail, an eml (`mail/eml.rs`) or a msg of Outlook's (`mail/msg.rs`): who wrote it to whom and when, its
//! text, and the files attached to it, one of which is taken out. Only the process that reads a file (`reader.rs`) runs
//! this. A text in HTML is read as what it says alone, and nothing it points to is asked for.

use std::borrow::Cow;
use std::io::Write;

use gasho_gpui::local_time::{date_time, offset_seconds};
use mail_parser::{Charset, html_to_text};
use serde::{Deserialize, Serialize};

use super::formats::Contents;

mod eml;
mod msg;
#[cfg(test)]
mod tests;

const BROKEN: &str = "ファイルを開けませんでした。メールとして読めません。壊れている可能性があります。";
const BROKEN_FILE: &str = "メールから取り出せませんでした。壊れている可能性があります。";
const NO_CONTENTS: &str = "中身がメールに入っていません。";
const EMBEDDED: &str = "本文に埋め込まれた図や表なので、取り出せません。";
const NO_BODY: &str = "本文に文字はありません。";
const ONLY_RTF: &str = "本文は、対応していない形式（RTF）なので表示できません。";
const SEALED: &str = "本文は、暗号化か電子署名の形式（S/MIME・PGP）なので表示できません。";
const CUT: &str = "本文が長いので、1MB までを表示しています。";

/// The longest text shown, in bytes: that of a text file (`formats.rs`).
const MAX_BODY: usize = 1024 * 1024;
/// The longest subject or name shown, in characters.
const MAX_LINE: usize = 1000;
/// The longest list of those a mail is to, in characters: some hundreds of them.
const MAX_LIST: usize = 10_000;

/// A mail as it is shown. What it does not say is empty.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Mail {
    pub(super) subject: String,
    pub(super) from: String,
    pub(super) to: String,
    pub(super) cc: String,
    /// When it was sent: "2026/12/14 9:07:05".
    pub(super) date: String,
    /// [`take`] takes one out by its place among them.
    pub(super) attachments: Vec<Attachment>,
    pub(super) body: String,
    /// What is said after the text, or in its place.
    pub(super) note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Attachment {
    pub(super) name: String,
    pub(super) size: u64,
}

/// A mail is told by its first bytes: those of a msg are any file's that Office made before 2007.
fn is_msg(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1")
}

pub(super) fn read(bytes: Vec<u8>, _: usize) -> Contents {
    let mail = if is_msg(&bytes) {
        msg::read(&bytes)
    } else {
        eml::read(&bytes)
    };
    match mail {
        Ok(mail) => Contents::Mail(mail.shown()),
        Err(why) => refused(bytes, why),
    }
}

/// What is shown of `bytes`, which are no mail: another file of the same extension may be a text, as one that defines the
/// messages of a robot (`.msg`).
fn refused(bytes: Vec<u8>, why: &str) -> Contents {
    if bytes.len() <= MAX_BODY
        && let Contents::Text(text) = super::formats::text(bytes)
        && !text.trim().is_empty()
    {
        return Contents::Text(text);
    }
    Contents::Refused(why.to_owned())
}

/// Writes the attachment `part` to `to`, or says why it cannot be: something of it may then have been written.
pub(super) fn take(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    let file = if is_msg(bytes) {
        msg::take(bytes, part)
    } else {
        eml::take(bytes, part)
    };
    to.write_all(&file?).map_err(|_| BROKEN_FILE)
}

impl Mail {
    /// The mail as it was read, made fit to be shown.
    fn shown(mut self) -> Self {
        for (said, most) in [
            (&mut self.subject, MAX_LINE),
            (&mut self.from, MAX_LINE),
            (&mut self.to, MAX_LIST),
            (&mut self.cc, MAX_LIST),
        ] {
            *said = line(said, most);
        }
        let body = self.body.replace("\r\n", "\n").replace('\r', "\n").replace('\0', "");
        let body = body.trim_end().trim_start_matches('\n');
        self.body = body[..body.floor_char_boundary(MAX_BODY)].to_owned();
        if self.body.len() < body.len() {
            self.note = Some(CUT.into());
        } else if body.is_empty() && self.note.is_none() {
            // All of a mail in S/MIME, its text too, is this one file.
            let is_sealed = |file: &Attachment| file.name.to_lowercase().ends_with(".p7m");
            let sealed = self.attachments.iter().any(is_sealed);
            self.note = Some(if sealed { SEALED } else { NO_BODY }.into());
        }
        self
    }
}

impl Attachment {
    /// The attachment `at`, which its mail calls `name`: one with no name is called by its number, with `extension`
    /// (`.png`).
    fn new(at: usize, name: &str, extension: &str, size: usize) -> Self {
        let mut name = line(name, MAX_LINE);
        if name.is_empty() {
            name = format!("添付 {}{}", at + 1, line(extension, MAX_LINE));
        }
        Self {
            name,
            size: size as u64,
        }
    }

    /// The mail attached at `at`, whose name says that it is one: `extension` is `.eml` or `.msg`.
    fn mail(at: usize, name: &str, extension: &str, size: usize) -> Self {
        let mut mail = Self::new(at, name, extension, size);
        if !mail.name.to_lowercase().ends_with(extension) {
            mail.name.push_str(extension);
        }
        mail
    }
}

/// `text` in one line, as far as it is shown: `most` characters.
fn line(text: &str, most: usize) -> String {
    let text = text.trim_matches(|char: char| char.is_whitespace() || char.is_control());
    // The marks that turn the order of the letters after them would show `gpj.exe` as `exe.jpg`.
    let turns = |char: &char| matches!(char, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let mut chars = text.chars().filter(|char| !turns(char));
    let mut line: String = (chars.by_ref().take(most))
        .map(|char| if char.is_control() { ' ' } else { char })
        .collect();
    if chars.next().is_some() {
        line.push('…');
    }
    line
}

/// 「山田 花子 <hanako@example.jp>」, or the one of the two there is.
fn person(name: &str, address: &str) -> String {
    match (name.trim(), address.trim()) {
        (name, "") => name.to_owned(),
        ("", address) => address.to_owned(),
        (name, address) if name.eq_ignore_ascii_case(address) => address.to_owned(),
        (name, address) => format!("{name} <{address}>"),
    }
}

/// `bytes`, which do not say what they are in, in the encoding of those a mail in Japanese may be in, or one in a language
/// of western Europe, that they are the most like.
fn guessed(bytes: &[u8]) -> Cow<'_, str> {
    // ISO-2022-JP is all of ASCII's bytes.
    if bytes.windows(3).any(|three| matches!(three, b"\x1b$B" | b"\x1b$@")) {
        return Charset::Iso2022Jp.decode(bytes);
    }
    let unread = |text: &str| text.matches(char::REPLACEMENT_CHARACTER).count();
    let utf_8 = Charset::Utf8.decode(bytes);
    // The bytes of another encoding are hardly ever letters of UTF-8: what has more of them than not is broken UTF-8.
    let letters = utf_8.chars().filter(|char| !char.is_ascii()).count();
    if matches!(utf_8, Cow::Borrowed(_)) || letters > 2 * unread(&utf_8) {
        return utf_8;
    }
    if is_western(bytes) {
        return Charset::Windows1252.decode(bytes);
    }
    let (euc_jp, shift_jis) = (Charset::EucJp.decode(bytes), Charset::ShiftJis.decode(bytes));
    if unread(&euc_jp) <= unread(&shift_jis) {
        euc_jp
    } else {
        shift_jis
    }
}

/// Whether `bytes` are in the encoding of Windows for the languages of western Europe, and not in one of Japanese: the
/// letters outside ASCII are then one or two at a time, and in Japanese one after another. The bytes that many letters of
/// Shift_JIS begin with are signs seldom used there.
fn is_western(bytes: &[u8]) -> bool {
    if (bytes.iter()).any(|byte| matches!(byte, 0x81..=0x83 | 0x88..=0x8b | 0x8d..=0x90 | 0x98 | 0x9d)) {
        return false;
    }
    let (mut runs, mut letters, mut alone) = (0, 0, false);
    for run in bytes.split(u8::is_ascii).filter(|run| !run.is_empty()) {
        runs += 1;
        letters += run.len();
        alone |= run.len() == 1;
    }
    alone && letters <= 2 * runs
}

/// What `html` says. The end of its head may be left out: mail-parser would take all that follows for the head.
fn html_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    match lower.find("<body") {
        Some(body) if !lower[..body].contains("</head") => {
            html_to_text(&format!("{}</head>{}", &html[..body], &html[body..]))
        }
        _ => html_to_text(html),
    }
}

/// `at` (seconds since the epoch) as the time where the app runs.
fn here(at: i64) -> String {
    date_time(at as f64 * 1000., offset_seconds(at))
}
