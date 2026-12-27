// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats whose contents the Viewer shows. To add one: its row in [`FORMATS`], with what reads its bytes; what
//! they are read into, in [`Contents`]; and what draws that, in the Viewer's `Stage`. One shown as pages needs only its
//! row, with what makes a PDF of it ([`Reads::Pages`]).

use serde::{Deserialize, Serialize};

use super::{MAX_BYTES, TOO_LARGE, powerpoint, word};

/// What the bytes of a file are read into, by the process that reads them (`reader.rs`), for the window to draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Contents {
    Text(String),
    /// The bytes are not of the format.
    Unknown,
}

/// How the bytes of a file are read.
#[derive(Clone, Copy)]
pub(super) enum Reads {
    /// At once, into what the Viewer shows.
    Whole(fn(Vec<u8>) -> Contents),
    /// Into a PDF, whose pages are drawn as they come into view (`pages.rs`), or into why it cannot be, as the Viewer
    /// says it.
    Pages(fn(Vec<u8>) -> Result<Vec<u8>, String>),
}

pub(super) struct Format {
    /// What names it to the process that reads it.
    pub(super) id: &'static str,
    /// Whether it reads the file of this name, by its extension.
    pub(super) takes: fn(&str) -> bool,
    /// The largest file it reads, and what is said of a larger one.
    pub(super) max_bytes: u64,
    pub(super) too_large: &'static str,
    pub(super) reads: Reads,
}

/// The first that takes a file's name reads the file. A text goes by any name, and is told by its bytes: it is the last.
static FORMATS: &[Format] = &[
    Format {
        id: "pdf",
        takes: |name| has_extension(name, "pdf"),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(Ok),
    },
    Format {
        id: "docx",
        takes: |name| has_extension(name, "docx"),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(word::pdf_of_docx),
    },
    Format {
        id: "doc",
        takes: |name| has_extension(name, "doc"),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(word::pdf_of_doc),
    },
    Format {
        id: "pptx",
        takes: |name| has_extension(name, "pptx"),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(powerpoint::pdf_of_pptx),
    },
    Format {
        id: "ppt",
        takes: |name| has_extension(name, "ppt"),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(powerpoint::pdf_of_ppt),
    },
    Format {
        id: "text",
        takes: |_| true,
        // As gasho-daemon reads one for the file panel.
        max_bytes: 1024 * 1024,
        too_large: "この形式の中身は表示できません（テキストのファイルなら、1MB まで表示できます）。",
        reads: Reads::Whole(text),
    },
];

/// What is said of a text larger than one is read.
pub(super) const LARGE_TEXT: &str = "大きすぎるので、中身は表示しません。テキストを表示できるのは 1MB までです。";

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

    /// Whether a file it takes, all of which is `text`, is of it and no mere text: a PDF says that it is one.
    pub(super) fn is_in(&self, text: &str) -> bool {
        matches!(self.reads, Reads::Pages(_)) && text.contains("%PDF")
    }

    pub(super) fn by_id(id: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| format.id == id)
    }

    /// What is said under the pages of a file that do not look as in the app that made it.
    pub(super) fn note(&self) -> Option<&'static str> {
        match self.id {
            "doc" => {
                Some("古い形式の Word ファイルなので、本文の文字と表だけを表示しています。元の見た目とは違います。")
            }
            "ppt" => Some(
                "古い形式の PowerPoint ファイルなので、スライドの文字だけを表示しています。元の見た目とは違います。",
            ),
            _ => None,
        }
    }

    /// Whether its pages are slides, which are shown one at a time.
    pub(super) fn has_slides(&self) -> bool {
        matches!(self.id, "pptx" | "ppt")
    }
}

/// How much of the start of a file is looked through for a NUL, as gasho-daemon does.
const SNIFFED: usize = 8000;

/// A text as gasho-daemon tells one for the file panel: UTF-8, with no NUL at its start.
fn text(bytes: Vec<u8>) -> Contents {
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

fn has_extension(name: &str, its: &str) -> bool {
    extension(name).is_some_and(|extension| extension.eq_ignore_ascii_case(its))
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
