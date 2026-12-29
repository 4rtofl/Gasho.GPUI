// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is in a mail, an eml (`mail/eml.rs`) or a msg of Outlook's (`mail/msg.rs`): who wrote it to whom and when, its
//! text, and the files attached to it, one of which is taken out. Only the process that reads a file (`reader.rs`) runs
//! this. A text in HTML is read as what it says alone, and nothing it points to is asked for.

use std::borrow::Cow;
use std::io::Write;

use gasho_gpui::file_text::normalize_newlines;
use gasho_gpui::local_time::{date_time, offset_seconds};
use mail_parser::{Charset, html_to_text};
use serde::{Deserialize, Serialize};

use super::formats::Contents;

mod eml;
mod msg;
#[cfg(test)]
mod tests;

/// The ids of why a mail, or a file attached to one, cannot be opened, and of what is said of its text, for the app to
/// say (`i18n::text`): this process does not know the language it is in.
const BROKEN: &str = "viewer-mail-broken";
const BROKEN_FILE: &str = "viewer-mail-broken-file";
const NO_CONTENTS: &str = "viewer-mail-no-contents";
const EMBEDDED: &str = "viewer-mail-embedded";
const NO_BODY: &str = "viewer-mail-no-body";
const ONLY_RTF: &str = "viewer-mail-only-rtf";
const SEALED: &str = "viewer-mail-sealed";
const CUT: &str = "viewer-mail-cut";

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
    /// The id of what is said after the text, or in its place.
    pub(super) note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Attachment {
    pub(super) name: String,
    /// The mail does not call it anything: its name is its extension alone (`.png`), or empty, and the app gives it one.
    #[serde(default)]
    pub(super) unnamed: bool,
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
/// messages of a robot (`.msg`), or be empty.
fn refused(bytes: Vec<u8>, why: &str) -> Contents {
    if bytes.len() <= MAX_BODY
        && let Contents::Text(text) = super::formats::text(bytes)
        && (text.is_empty() || !text.trim().is_empty())
    {
        return Contents::Text(text);
    }
    Contents::Refused(why.to_owned())
}

/// Writes the attachment `part` to `to`, or gives the id of why it cannot be: something of it may then have been
/// written.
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
        let body = normalize_newlines(&self.body).replace('\0', "");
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
    /// The attachment that its mail calls `name`, or of which it tells no more than the `extension` (`.png`).
    fn new(name: &str, extension: &str, size: usize) -> Self {
        let name = line(name, MAX_LINE);
        let unnamed = name.is_empty();
        Self {
            name: if unnamed { line(extension, MAX_LINE) } else { name },
            unnamed,
            size: size as u64,
        }
    }

    /// An attached mail, whose name says that it is one: `extension` is `.eml` or `.msg`.
    fn mail(name: &str, extension: &str, size: usize) -> Self {
        let mut mail = Self::new(name, extension, size);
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

/// `bytes` as a text, when they tell by themselves what they are in.
fn told(bytes: &[u8]) -> Option<Cow<'_, str>> {
    // ISO-2022-JP is all of ASCII's bytes.
    if bytes.windows(3).any(|three| matches!(three, b"\x1b$B" | b"\x1b$@")) {
        return Some(Charset::Iso2022Jp.decode(bytes));
    }
    std::str::from_utf8(bytes).ok().map(Cow::Borrowed)
}

/// `bytes`, which do not say what they are in: `untold` is what those of their mail that do not tell it are in.
fn read_in(bytes: &[u8], untold: Charset) -> Cow<'_, str> {
    told(bytes).unwrap_or_else(|| untold.decode(bytes))
}

/// The bytes of a mail that neither say nor tell what they are in. That is told by all of them together: a name or a
/// subject alone may be of two letters, which another encoding has too.
#[derive(Default)]
struct Untold(Vec<u8>);

impl Untold {
    fn add(&mut self, bytes: &[u8]) {
        let room = MAX_BODY.saturating_sub(self.0.len());
        if room > 0 && told(bytes).is_none() {
            self.0.extend(&bytes[..bytes.len().min(room)]);
            self.0.push(b'\n');
        }
    }

    /// The encoding, of those a mail in Japanese may be in and that of Windows for the languages of western Europe, that
    /// the bytes are the most like: another part of the mail may say that it is in Japanese.
    fn encoding(&self, is_japanese: bool) -> Charset {
        let bytes = &*self.0;
        let unread = |text: &str| text.matches(char::REPLACEMENT_CHARACTER).count();
        // The bytes of another encoding are hardly ever letters of UTF-8, and those are then none of Japanese: what has
        // more of them than not is UTF-8 with a broken letter.
        let utf_8 = Charset::Utf8.decode(bytes);
        let first = if is_japanese { '\u{2000}' } else { '\u{80}' };
        let is_letter = |char: &char| *char >= first && *char != char::REPLACEMENT_CHARACTER;
        let letters = utf_8.chars().filter(is_letter).count() + usize::from(is_japanese);
        if letters > unread(&utf_8) {
            return Charset::Utf8;
        }
        if !is_japanese && is_western(bytes) {
            return Charset::Windows1252;
        }
        let missed = |charset: Charset| unread(&charset.decode(bytes));
        if missed(Charset::EucJp) <= missed(Charset::ShiftJis) {
            Charset::EucJp
        } else {
            Charset::ShiftJis
        }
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
    let end = match lower.find("<body") {
        None if !lower.contains("</head>") => past_head(&lower),
        body => body.filter(|body| !lower[..*body].contains("</head>")),
    };
    match end {
        Some(end) => html_to_text(&format!("{}</head>{}", &html[..end], &html[end..])),
        None => html_to_text(html),
    }
}

/// Where `html`, in small letters, goes on past its head, whose end is left out: at the first words or the first tag that
/// are none of a head's.
fn past_head(html: &str) -> Option<usize> {
    let past_name = |char: char| !char.is_ascii_alphanumeric();
    let (mut at, _) =
        (html.match_indices("<head")).find(|(at, head)| html[at + head.len()..].starts_with(past_name))?;
    loop {
        let tag = &html[at..];
        let name = tag[1..].trim_start_matches('/');
        let name = &name[..name.find(past_name).unwrap_or(name.len())];
        at += match name {
            "" if tag.starts_with("<!--") => tag.find("-->")? + "-->".len(),
            // Up to its end, whatever is in it.
            "script" | "style" | "title" if !tag.starts_with("</") => {
                let end = tag.find(&format!("</{name}"))?;
                end + tag_length(&tag[end..])?
            }
            "" | "base" | "head" | "link" | "meta" | "noscript" | "script" | "style" | "title" => tag_length(tag)?,
            _ => return Some(at),
        };
        at = html.len() - html[at..].trim_start().len();
        if !html[at..].starts_with('<') {
            return (at < html.len()).then_some(at);
        }
    }
}

/// How long the tag that `html` begins with is, whose values may have a `>` in their quotes.
fn tag_length(html: &str) -> Option<usize> {
    let mut at = 0;
    loop {
        at += html[at..].find(['=', '>'])? + 1;
        if html[..at].ends_with('>') {
            return Some(at);
        }
        let value = html[at..].trim_start();
        if let Some(quote) = value.chars().next().filter(|char| matches!(char, '"' | '\'')) {
            at = html.len() - value.len() + 1;
            at += html[at..].find(quote)? + 1;
        }
    }
}

/// `at` (seconds since the epoch) as the time where the app runs.
fn here(at: i64) -> String {
    date_time(at as f64 * 1000., offset_seconds(at))
}
