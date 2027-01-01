// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The formats whose contents the Viewer shows. To add one: its row in [`FORMATS`], with what reads its bytes; what
//! they are read into, in [`Contents`]; and what draws that, in the Viewer's `Stage`. One shown as pages needs only its
//! row, with what makes a PDF of it ([`Reads::Pages`]).

use std::io::Write;

use gasho_gpui::i18n;
use serde::{Deserialize, Serialize};

use super::archive::{self, Listing};
use super::font::{self, Font};
use super::mail::{self, Mail};
use super::model::{self, Model, read_glb, read_obj, read_stl};
use super::sqlite::DatabaseTable;
use super::table::Table;
use super::{
    MAX_BYTES, NOT_SHOWN, TOO_LARGE, audio, csv, epub, excel, json, mermaid, notebook, powerpoint, sqlite, word,
};

/// The largest text shown as one, as gasho-daemon reads one for the file panel.
pub(super) const MAX_TEXT: usize = 1024 * 1024;

/// What the bytes of a file are read into, by the process that reads them (`reader.rs`), for the window to draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Contents {
    Text(String),
    Font(Box<Font>),
    Book(epub::Book),
    /// A text of a format it breaks, as `why` says over it.
    OnlyText {
        text: String,
        why: Why,
    },
    /// A JSON, or a JSON on each line, to be drawn as a tree.
    Json(json::Document),
    /// A Mermaid's text that says a diagram.
    Mermaid(mermaid::Diagram),
    /// A Jupyter Notebook, to be drawn as its cells.
    Notebook(notebook::Notebook),
    /// A sound: its frames a second, all of them, and how loud it is all along, of 255 (`audio.rs`).
    Sound {
        rate: u32,
        frames: u64,
        peaks: Vec<u8>,
    },
    /// The part of a sound asked for, to be played: the left and the right of each frame.
    Samples(Vec<i16>),
    /// The files an archive holds.
    Archive(Listing),
    Mail(Mail),
    Model(Box<Model>),
    /// Why a 3D model cannot be read: it is broken, or has nothing to show.
    Declined(model::Why),
    /// The names of the sheets of a workbook, and the sheet asked for.
    Sheet {
        names: Vec<String>,
        table: Table,
    },
    /// The rows of a CSV, the first of them their heading.
    Table(Table),
    /// The tables of a database, and whether it is in WAL mode: what was written to it last may then be in another file,
    /// beside it.
    Tables {
        tables: Vec<DatabaseTable>,
        wal: bool,
    },
    /// The rows asked for of a table of a database, without a heading.
    Rows(Table),
    /// The file cannot be read, as it has a password, is broken, or is of a kind that is not shown: the id of what is
    /// said of it ([`i18n::text`]). The process that reads it does not know the language of the window.
    Refused(String),
    /// A JSON or a Jupyter Notebook that breaks its form, too large to be shown as a text.
    Broken(Why),
    /// The bytes are not of the format.
    Unknown,
}

/// Why a JSON is not shown as a tree, a Mermaid as a diagram, or a Jupyter Notebook as its cells. The window puts it in
/// words: the process that reads the file does not know the language picked in the settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Why {
    /// It breaks the grammar of JSON at this line, and is shown as a text.
    BrokenJson {
        line: usize,
    },
    /// As [`Why::BrokenJson`], and too large to be shown as a text.
    BrokenLargeJson {
        line: usize,
    },
    /// A Mermaid that does not say what kind of diagram it is.
    NoDiagramKind,
    /// A Mermaid of a kind that is not drawn, as it names it.
    OtherDiagram {
        kind: String,
    },
    /// A Mermaid with something that is not drawn yet.
    DiagramNotYet,
    /// It breaks the grammar of Mermaid, at this line where that is known.
    BrokenMermaid {
        line: Option<usize>,
    },
    DiagramTooLarge,
    DiagramTooLong,
    DiagramFailed,
    /// It is no Jupyter Notebook, and is shown as a text unless it is too `large` to be.
    NoNotebook {
        large: bool,
    },
    /// As [`Why::NoNotebook`], of a notebook from before nbformat 4.
    OldNotebook {
        large: bool,
    },
}

impl Why {
    pub(super) fn said(&self) -> String {
        let at = |id: &str, line: usize| i18n::text_with(id, [("line", i18n::plain(line))]);
        match self {
            Why::BrokenJson { line } => at("viewer-json-broken", *line),
            Why::BrokenLargeJson { line } => at("viewer-json-broken-large", *line),
            Why::NoDiagramKind => i18n::text("viewer-mermaid-no-kind").into_owned(),
            Why::OtherDiagram { kind } => {
                i18n::text_with("viewer-mermaid-other-kind", [("kind", kind.as_str().into())])
            }
            Why::DiagramNotYet => i18n::text("viewer-mermaid-not-yet").into_owned(),
            Why::BrokenMermaid { line: Some(line) } => at("viewer-mermaid-broken-at", *line),
            Why::BrokenMermaid { line: None } => i18n::text("viewer-mermaid-broken").into_owned(),
            Why::DiagramTooLarge => i18n::text("viewer-diagram-too-large").into_owned(),
            Why::DiagramTooLong => i18n::text("viewer-diagram-too-long").into_owned(),
            Why::DiagramFailed => i18n::text("viewer-diagram-failed").into_owned(),
            Why::NoNotebook { large: false } => i18n::text("viewer-notebook-not-one").into_owned(),
            Why::NoNotebook { large: true } => i18n::text("viewer-notebook-not-one-large").into_owned(),
            Why::OldNotebook { large: false } => i18n::text("viewer-notebook-old").into_owned(),
            Why::OldNotebook { large: true } => i18n::text("viewer-notebook-old-large").into_owned(),
        }
    }
}

/// How the bytes of a file are read.
#[derive(Clone, Copy)]
pub(super) enum Reads {
    /// At once, into what the Viewer shows: of a file shown a part at a time, as the sheets of a workbook, the part of
    /// this number, from 0.
    Whole(fn(Vec<u8>, usize) -> Contents),
    /// Into a PDF, whose pages are drawn as they come into view (`pages.rs`), or into the id of why it cannot be.
    Pages(fn(Vec<u8>) -> Result<Vec<u8>, String>),
    /// As it is played, whatever its size: by a process that asks for the parts it needs (`video/serve.rs`), and is not
    /// given the whole.
    Video,
}

pub(super) struct Format {
    /// What names it to the process that reads it.
    pub(super) id: &'static str,
    /// Whether it reads the file of this name, by its extension.
    pub(super) takes: fn(&str) -> bool,
    /// The largest file it reads, and the id of what is said of a larger one ([`i18n::text`]).
    pub(super) max_bytes: u64,
    pub(super) too_large: &'static str,
    pub(super) reads: Reads,
}

/// The largest JSON: what it is read into is within the answer taken from the process that reads it (`reader.rs`).
const MAX_JSON: u64 = 10 * 1024 * 1024;
/// The id of what is said of a larger one.
const JSON_TOO_LARGE: &str = "viewer-json-too-large";

/// The first that takes a file's name reads the file. A text goes by any name, and is told by its bytes: it is the last.
static FORMATS: &[Format] = &[
    Format {
        id: "stl",
        takes: |name| has_extension(name, &["stl"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(|bytes, _| read_stl(bytes)),
    },
    Format {
        id: "obj",
        takes: |name| has_extension(name, &["obj"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(|bytes, _| read_obj(bytes)),
    },
    Format {
        id: "glb",
        takes: |name| has_extension(name, &["glb"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(|bytes, _| read_glb(bytes)),
    },
    Format {
        id: "font",
        takes: |name| has_extension(name, &["ttf", "otf", "woff2"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(font::read),
    },
    Format {
        id: "epub",
        takes: |name| has_extension(name, &["epub"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(epub::read),
    },
    Format {
        id: "json",
        takes: |name| has_extension(name, &["json"]),
        max_bytes: MAX_JSON,
        too_large: JSON_TOO_LARGE,
        reads: Reads::Whole(|bytes, _| json::read(bytes)),
    },
    Format {
        id: "jsonl",
        takes: |name| has_extension(name, &["jsonl", "ndjson"]),
        max_bytes: MAX_JSON,
        too_large: JSON_TOO_LARGE,
        reads: Reads::Whole(|bytes, _| json::read_lines(bytes)),
    },
    Format {
        id: "archive",
        takes: |name| {
            has_extension(name, &["zip", "7z", "tgz"])
                || has_extension(name, &["gz"]) && has_extension(&name[..name.len() - 3], &["tar"])
        },
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(archive::read),
    },
    Format {
        id: "pdf",
        takes: |name| has_extension(name, &["pdf"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(Ok),
    },
    Format {
        id: "docx",
        takes: |name| has_extension(name, &["docx"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(word::pdf_of_docx),
    },
    Format {
        id: "doc",
        takes: |name| has_extension(name, &["doc"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(word::pdf_of_doc),
    },
    Format {
        id: "pptx",
        takes: |name| has_extension(name, &["pptx"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(powerpoint::pdf_of_pptx),
    },
    Format {
        id: "ppt",
        takes: |name| has_extension(name, &["ppt"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Pages(powerpoint::pdf_of_ppt),
    },
    Format {
        id: "audio",
        takes: |name| has_extension(name, &["mp3", "wav", "m4a", "flac"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(audio::read),
    },
    Format {
        id: "excel",
        takes: |name| has_extension(name, &["xlsx", "xls"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(excel::read),
    },
    Format {
        id: "video",
        takes: |name| has_extension(name, &["mp4", "mov", "webm"]),
        max_bytes: u64::MAX,
        too_large: TOO_LARGE,
        reads: Reads::Video,
    },
    Format {
        id: "csv",
        takes: |name| has_extension(name, &["csv"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(csv::read),
    },
    Format {
        id: "tsv",
        takes: |name| has_extension(name, &["tsv"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(csv::read_tabs),
    },
    Format {
        id: "sqlite",
        takes: |name| has_extension(name, &["db", "sqlite", "sqlite3"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(sqlite::read),
    },
    Format {
        id: "mail",
        takes: |name| has_extension(name, &["eml", "msg"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(mail::read),
    },
    // What it is read into is about as long as it is: most of a large one is its pictures, kept as they are.
    Format {
        id: "notebook",
        takes: |name| has_extension(name, &["ipynb"]),
        max_bytes: MAX_BYTES,
        too_large: TOO_LARGE,
        reads: Reads::Whole(|bytes, _| notebook::read(bytes)),
    },
    Format {
        id: mermaid::FORMAT,
        takes: |name| has_extension(name, &["mmd", "mermaid"]),
        max_bytes: MAX_TEXT as u64,
        too_large: "viewer-mermaid-too-large",
        reads: Reads::Whole(|bytes, _| mermaid::read(bytes)),
    },
    Format {
        id: "text",
        takes: |_| true,
        max_bytes: MAX_TEXT as u64,
        too_large: "viewer-not-shown-large",
        reads: Reads::Whole(|bytes, _| text(bytes)),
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

    /// Whether the Viewer opens the file of this name also when the file panel has it as a text: an eml is one as it was
    /// sent, often in no letters that can be read. A msg of Outlook's is none, and a text of that name is another file.
    /// A 3D model may be a text too, and shows nothing of its shape as one.
    pub(super) fn opens_over_text(name: &str) -> bool {
        has_extension(name, &["eml"]) || is_model(name)
    }

    /// Whether a file it takes, all of which is `text`, is of it and no mere text: a PDF says that it is one.
    pub(super) fn is_in(&self, text: &str) -> bool {
        self.id == "pdf" && text.contains("%PDF")
    }

    pub(super) fn by_id(id: &str) -> Option<&'static Format> {
        FORMATS.iter().find(|format| format.id == id)
    }

    /// Whether its files are played as they are read ([`Reads::Video`]).
    pub(super) fn is_video(&self) -> bool {
        matches!(self.reads, Reads::Video)
    }

    /// The id of what is said under the pages of a file that do not look as in the app that made it.
    pub(super) fn note(&self) -> Option<&'static str> {
        match self.id {
            "doc" => Some("viewer-word-doc-note"),
            "ppt" => Some("viewer-powerpoint-ppt-note"),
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

/// Whether `bytes` have a NUL at their start, as those of no text do.
pub(super) fn has_nul_at_start(bytes: &[u8]) -> bool {
    bytes[..bytes.len().min(SNIFFED)].contains(&0)
}

/// A text as gasho-daemon tells one for the file panel: UTF-8, with no NUL at its start.
pub(super) fn text(bytes: Vec<u8>) -> Contents {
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

/// Whether the file `name` is a 3D model, which is seen in the Viewer also when what is in it is a text.
pub(super) fn is_model(name: &str) -> bool {
    has_extension(name, &["stl", "obj", "glb"])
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
