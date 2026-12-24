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
    takes: fn(&str) -> bool,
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

impl Format {
    pub(super) fn of(name: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| (format.takes)(name))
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

/// A text as gasho-daemon tells one for the file panel: UTF-8, with no NUL.
fn text(bytes: Vec<u8>) -> Contents {
    match String::from_utf8(bytes) {
        Ok(text) if !text.contains('\0') => Contents::Text(text),
        _ => Contents::Unknown,
    }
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
        // What follows the last dot of a sentence is no extension.
        Some(extension) if extension.chars().count() <= 12 && !extension.contains(' ') => {
            format!("{} ファイル", extension.to_uppercase())
        }
        _ => "ファイル".into(),
    }
}
