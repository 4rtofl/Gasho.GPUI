// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats whose contents the Viewer shows. To add one: its row in [`FORMATS`], with what reads its bytes; what
//! they are read into, in [`Contents`]; and what draws that, in the Viewer's `Stage`.

use serde::{Deserialize, Serialize};

use super::{MAX_BYTES, TOO_LARGE, json, notebook};

/// The largest text shown as one, as gasho-daemon reads one for the file panel.
pub(super) const MAX_TEXT: usize = 1024 * 1024;

/// What the bytes of a file are read into, by the process that reads them (`reader.rs`), for the window to draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Contents {
    Text(String),
    /// A text of a format it breaks, as `why` says over it.
    OnlyText {
        text: String,
        why: String,
    },
    /// A JSON, or a JSON on each line, to be drawn as a tree.
    Json(json::Document),
    /// A Jupyter Notebook, to be drawn as its cells.
    Notebook(notebook::Notebook),
    /// Why the file cannot be read: it has a password, or is broken.
    Refused(String),
    /// The bytes are not of the format.
    Unknown,
}

pub(super) struct Format {
    /// What names it to the process that reads it.
    pub(super) id: &'static str,
    /// Whether it reads the file of this name, by its extension.
    pub(super) takes: fn(&str) -> bool,
    /// The largest file it reads, and what is said of a larger one.
    pub(super) max_bytes: u64,
    pub(super) too_large: &'static str,
    pub(super) read: fn(Vec<u8>) -> Contents,
}

/// The largest JSON: what it is read into is within the answer taken from the process that reads it (`reader.rs`).
const MAX_JSON: u64 = 10 * 1024 * 1024;
const JSON_TOO_LARGE: &str = "大きすぎるので、中身は表示しません。JSON を表示できるのは、10MB までです。";

/// The first that takes a file's name reads the file. A text goes by any name, and is told by its bytes: it is the last.
static FORMATS: &[Format] = &[
    Format {
        id: "json",
        takes: |name| has_extension(name, &["json"]),
        max_bytes: MAX_JSON,
        too_large: JSON_TOO_LARGE,
        read: json::read,
    },
    Format {
        id: "jsonl",
        takes: |name| has_extension(name, &["jsonl", "ndjson"]),
        max_bytes: MAX_JSON,
        too_large: JSON_TOO_LARGE,
        read: json::read_lines,
    },
    // What it is read into is about as long as it is: most of a large one is its pictures, kept as they are.
    Format {
        id: "notebook",
        takes: |name| has_extension(name, &["ipynb"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        read: notebook::read,
    },
    Format {
        id: "text",
        takes: |_| true,
        max_bytes: MAX_TEXT as u64,
        too_large: "この形式の中身は表示できません（テキストのファイルなら、1MB まで表示できます）。",
        read: text,
    },
];

/// What is said of a text larger than one is read.
pub(super) const LARGE_TEXT: &str = "大きすぎるので、中身は表示しません。テキストを表示できるのは 1MB までです。";

/// The extensions of texts, for what is said of one that is not shown.
const TEXTS: &[&str] = &[
    "txt", "text", "log", "md", "markdown", "rst", "tex", "csv", "tsv", "json", "jsonl", "ndjson", "ipynb", "xml",
    "html", "htm", "css", "scss", "js", "mjs", "cjs", "jsx", "ts", "tsx", "rs", "go", "py", "rb", "php", "java", "kt",
    "swift", "c", "h", "cc", "cpp", "hpp", "cs", "lua", "pl", "sh", "bash", "zsh", "ps1", "bat", "sql", "yml", "yaml",
    "toml", "ini", "conf", "cfg", "env", "lock", "diff", "patch", "srt", "vtt",
];

/// Whether the file `name` is a text by its extension. Of another name it may be one too, which its bytes tell.
pub(super) fn is_text_name(name: &str) -> bool {
    extension(name).is_some_and(|extension| TEXTS.iter().any(|text| extension.eq_ignore_ascii_case(text)))
}

impl Format {
    pub(super) fn of(name: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| (format.takes)(name))
    }

    pub(super) fn by_id(id: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| format.id == id)
    }
}

/// How much of the start of a file is looked through for a NUL, as gasho-daemon does.
const SNIFFED: usize = 8000;

/// Whether `bytes` have a NUL at their start, as those of no text do.
pub(super) fn has_nul_at_start(bytes: &[u8]) -> bool {
    bytes[..bytes.len().min(SNIFFED)].contains(&0)
}

/// A text as gasho-daemon tells one for the file panel: UTF-8, with no NUL at its start.
fn text(bytes: Vec<u8>) -> Contents {
    if has_nul_at_start(&bytes) {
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
            format!("{} ファイル", extension.to_uppercase())
        }
        _ => "ファイル".into(),
    }
}
