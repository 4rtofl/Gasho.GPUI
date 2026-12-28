// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats whose contents the Viewer shows. To add one: its row in [`FORMATS`], with what reads its bytes; what
//! they are read into, in [`Contents`]; and what draws that, in the Viewer's `Stage`.

use std::io::Write;

use gasho_gpui::i18n;
use serde::{Deserialize, Serialize};

use super::archive::{self, Listing};
use super::mail::{self, Mail};
use super::{MAX_BYTES, NOT_SHOWN, TOO_LARGE};

/// What the bytes of a file are read into, by the process that reads them (`reader.rs`), for the window to draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Contents {
    Text(String),
    /// The files an archive holds.
    Archive(Listing),
    Mail(Mail),
    /// The id of why the file cannot be read: it has a password, or is broken.
    Refused(String),
    /// The bytes are not of the format.
    Unknown,
}

pub(super) struct Format {
    /// What names it to the process that reads it.
    pub(super) id: &'static str,
    /// Whether it reads the file of this name, by its extension.
    pub(super) takes: fn(&str) -> bool,
    /// The largest file it reads, and the id of what is said of a larger one ([`i18n::text`]).
    pub(super) max_bytes: u64,
    pub(super) too_large: &'static str,
    /// Reads the bytes: of a file shown a part at a time, as the sheets of a workbook, the part of this number, from 0.
    pub(super) read: fn(Vec<u8>, usize) -> Contents,
}

/// The first that takes a file's name reads the file. A text goes by any name, and is told by its bytes: it is the last.
static FORMATS: &[Format] = &[
    Format {
        id: "archive",
        takes: |name| {
            has_extension(name, &["zip", "7z", "tgz"])
                || has_extension(name, &["gz"]) && has_extension(&name[..name.len() - 3], &["tar"])
        },
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        read: archive::read,
    },
    Format {
        id: "mail",
        takes: |name| has_extension(name, &["eml", "msg"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        read: mail::read,
    },
    Format {
        id: "text",
        takes: |_| true,
        // As gasho-daemon reads one for the file panel.
        max_bytes: 1024 * 1024,
        too_large: "viewer-not-shown-large",
        read: |bytes, _| text(bytes),
    },
];

/// Writes to `to` the file that a file of `format` holds under the number `part`, or gives the id of why it cannot
/// be. A format whose files hold others has its line here.
pub(super) fn take(format: &Format, bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    match format.id {
        "archive" => archive::take(bytes, part, to),
        "mail" => mail::take(bytes, part, to),
        _ => Err(NOT_SHOWN),
    }
}

/// The id of what is said of a text larger than one is read.
pub(super) const LARGE_TEXT: &str = "viewer-text-too-large";

/// The extensions of texts, for what is said of one that is not shown.
const TEXTS: &[&str] = &[
    "txt", "text", "log", "md", "markdown", "rst", "tex", "csv", "tsv", "json", "jsonl", "ndjson", "xml", "html",
    "htm", "css", "scss", "js", "mjs", "cjs", "jsx", "ts", "tsx", "rs", "go", "py", "rb", "php", "java", "kt", "swift",
    "c", "h", "cc", "cpp", "hpp", "cs", "lua", "pl", "sh", "bash", "zsh", "ps1", "bat", "sql", "yml", "yaml", "toml",
    "ini", "conf", "cfg", "env", "lock", "diff", "patch", "srt", "vtt",
];

/// Whether the file `name` is a text by its extension. Of another name it may be one too, which its bytes tell.
pub(super) fn is_text_name(name: &str) -> bool {
    extension(name).is_some_and(|extension| TEXTS.iter().any(|text| extension.eq_ignore_ascii_case(text)))
}

impl Format {
    pub(super) fn of(name: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| (format.takes)(name))
    }

    /// Whether the Viewer opens the file of this name also when the file panel has it as a text: an eml is one as it was
    /// sent, often in no letters that can be read. A msg of Outlook's is none, and a text of that name is another file.
    pub(super) fn opens_over_text(name: &str) -> bool {
        has_extension(name, &["eml"])
    }

    pub(super) fn by_id(id: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| format.id == id)
    }
}

/// How much of the start of a file is looked through for a NUL, as gasho-daemon does.
const SNIFFED: usize = 8000;

/// A text as gasho-daemon tells one for the file panel: UTF-8, with no NUL at its start.
pub(super) fn text(bytes: Vec<u8>) -> Contents {
    if bytes[..bytes.len().min(SNIFFED)].contains(&0) {
        return Contents::Unknown;
    }
    String::from_utf8(bytes).map_or(Contents::Unknown, Contents::Text)
}

/// The extension of the file `name`, if it has one.
pub(super) fn extension(name: &str) -> Option<&str> {
    name.rsplit_once('.')
        .map(|(_, extension)| extension)
        .filter(|extension| !extension.is_empty())
}

/// Whether the extension of the file `name` is one of `extensions`, whatever its case.
fn has_extension(name: &str, extensions: &[&str]) -> bool {
    extension(name).is_some_and(|extension| extensions.iter().any(|other| extension.eq_ignore_ascii_case(other)))
}

/// What kind of file `name` is, by its extension: 「ZIP ファイル」.
pub(super) fn kind(name: &str) -> String {
    match extension(name) {
        // What follows the last dot of a sentence is no extension, nor is a number or a date, as of a log kept from
        // before: 「1 ファイル」 would tell how many files there are.
        Some(extension)
            if extension.chars().count() <= 12
                && !extension.contains(' ')
                && extension.chars().any(char::is_alphabetic) =>
        {
            i18n::text_with("viewer-kind", [("extension", extension.to_uppercase().into())])
        }
        _ => i18n::text("viewer-kind-unknown").into_owned(),
    }
}
