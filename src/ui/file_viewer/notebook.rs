// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Jupyter Notebook (nbformat 4) read into its cells and, of the forms each result is kept in, the one that is drawn
//! (`notebook_pane.rs`). A notebook is a JSON: one that breaks its grammar, or is of another shape, is shown as its
//! text.

use std::collections::BTreeMap;
use std::fmt;
use std::iter;
use std::ops::RangeInclusive;

use gasho_gpui::file_text::decode_base64;
use gasho_gpui::i18n;
use gasho_gpui::markdown::{Block, Html, Inline, parse};
use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ansi::{self, Written};
use super::formats::{Contents, MAX_TEXT, Why, has_nul_at_start};

#[cfg(test)]
mod tests;

/// The most lines of what a cell wrote at once, and the most results of a cell, that are drawn.
const MAX_LINES: usize = 10_000;
const MAX_OUTPUTS: usize = 200;
/// The most cells and results that are drawn. Of what is laid out whole, the code and the Markdown, as much is drawn as
/// a text may have ([`MAX_TEXT`]).
const MAX_PARTS: usize = 5_000;
/// The most bytes the cells may take of the answer of the process that reads them (`reader.rs`): what is written with
/// many tabs or colors is longer in it than in the file.
const MAX_BYTES: usize = 56 * 1024 * 1024;
/// How much of either a cell may take of a notebook that has too much: one with more is left out alone, for the others to
/// be drawn.
const PART_OF_ALL: usize = 4;

/// How long a side of a picture may be said to be: another size is no picture's.
const SIDES: RangeInclusive<f32> = 1. ..=100_000.;
const SVG: &str = "image/svg+xml";
/// The pictures that are drawn, the first one there is.
const PICTURES: [&str; 6] = ["image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp", SVG];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Notebook {
    /// The file's, without its BOM, unless it is too long to be shown as a text.
    text: Option<String>,
    /// What its code is written in.
    pub(super) language: String,
    pub(super) cells: Vec<Cell>,
    /// How many cells after these are not drawn.
    pub(super) left_out: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Cell {
    pub(super) kind: CellKind,
    /// The Markdown or the code. A raw cell has none, and is its text among the outputs.
    pub(super) source: String,
    /// What is under the source: the results of code, or the pictures attached to Markdown.
    pub(super) outputs: Vec<Output>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum CellKind {
    Markdown,
    Code {
        /// Which run it was of the code of the notebook, if it was run.
        number: Option<u64>,
    },
    Raw,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Output {
    Text {
        tone: Tone,
        written: Written,
    },
    Markdown(String),
    Picture(Picture),
    /// Why a result is not drawn.
    Said(Said),
}

/// Why a cell or a result is not drawn, or not all of it. The window puts it in words, as it does [`Why`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Said {
    LargeCell,
    /// So many results, or lines of one, are left out.
    MoreResults(usize),
    MoreLines(usize),
    /// The Markdown of a cell is HTML alone, of which the `pictures` are drawn, if it has any.
    HtmlCell {
        pictures: bool,
    },
    Html {
        of: Of,
        pictures: bool,
    },
    /// Of a type that is not drawn.
    NotShown {
        of: Of,
        mime: String,
    },
}

/// What is not drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Of {
    /// What is attached to a cell of Markdown.
    Attachment,
    Result,
}

impl Said {
    pub(super) fn said(&self) -> String {
        let more = |id: &str, count: usize| i18n::text_with(id, [("count", i18n::plain(count))]);
        let not_shown = |id: &str, mime: &str| i18n::text_with(id, [("type", mime.to_owned().into())]);
        let text = |id: &str| i18n::text(id).into_owned();
        match self {
            Said::LargeCell => text("viewer-notebook-large-cell"),
            Said::MoreResults(count) => more("viewer-notebook-more-results", *count),
            Said::MoreLines(count) => more("viewer-notebook-more-lines", *count),
            Said::HtmlCell { pictures: false } => text("viewer-notebook-html-cell"),
            Said::HtmlCell { pictures: true } => text("viewer-notebook-html-cell-pictures"),
            Said::Html { of, pictures } => text(match (of, pictures) {
                (Of::Attachment, false) => "viewer-notebook-html-attachment",
                (Of::Attachment, true) => "viewer-notebook-html-attachment-pictures",
                (Of::Result, false) => "viewer-notebook-html-result",
                (Of::Result, true) => "viewer-notebook-html-result-pictures",
            }),
            Said::NotShown { of, mime } => match of {
                Of::Attachment => not_shown("viewer-notebook-attachment-not-shown", mime),
                Of::Result => not_shown("viewer-notebook-result-not-shown", mime),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Tone {
    Plain,
    /// Written to the standard error, as warnings and logs are.
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Picture {
    pub(super) mime: String,
    /// In base64, but for an SVG, which is its text.
    pub(super) data: String,
    /// How large it is drawn, once it is known without decoding it.
    pub(super) size: Option<(f32, f32)>,
    /// The width and the height the notebook asks for, or one of them alone.
    pub(super) asked: [Option<f32>; 2],
}

pub(super) fn read(bytes: Vec<u8>) -> Contents {
    if has_nul_at_start(&bytes) {
        return Contents::Unknown;
    }
    let Ok(text) = String::from_utf8(bytes) else {
        return Contents::Unknown;
    };
    let text = match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(),
        None => text,
    };
    if text.trim().is_empty() && text.len() <= MAX_TEXT {
        return Contents::Text(text);
    }
    let large = text.len() > MAX_TEXT;
    let why = match raw(&text) {
        Ok(RawNotebook {
            cells: Some(cells),
            metadata,
            ..
        }) => return Contents::Notebook(Notebook::new(cells, metadata, text)),
        Ok(RawNotebook {
            worksheets: Some(_), ..
        }) => Why::OldNotebook { large },
        Ok(_) => Why::NoNotebook { large },
        Err(error) if error.is_data() => Why::NoNotebook { large },
        Err(error) => {
            // The end of the text is on the last line with something on it.
            let line = error.line().min(text.trim_end().lines().count().max(1));
            if large {
                Why::BrokenLargeJson { line }
            } else {
                Why::BrokenJson { line }
            }
        }
    };
    if large {
        Contents::Refused(why)
    } else {
        Contents::OnlyText { text, why }
    }
}

/// The notebook `text` is the JSON of. Two things that Jupyter reads and serde_json refuses are read here too: a key
/// written twice, as a merge may leave one, as the last of them, and a half of a character that was cut in two as U+FFFD.
fn raw(text: &str) -> serde_json::Result<RawNotebook> {
    match serde_json::from_str(text) {
        Err(error) if error.is_data() => serde_json::from_str::<Value>(&mended(text))
            .and_then(serde_json::from_value)
            .map_err(|_| error),
        Err(error) if text.contains("\\u") => {
            let mended = mended(text);
            if mended == text {
                return Err(error);
            }
            raw(&mended)
        }
        read => read,
    }
}

/// `text`, a JSON, with U+FFFD for each half of a character (a surrogate) that is without the other.
fn mended(text: &str) -> String {
    let half = |escape: &str| {
        let code = u16::from_str_radix(escape.strip_prefix("\\u")?.get(..4)?, 16).ok()?;
        (0xd800..=0xdfff).contains(&code).then_some(code)
    };
    let mut mended = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        let (before, escape) = rest.split_at(at);
        mended.push_str(before);
        let taken = match half(escape) {
            Some(..0xdc00) if half(&escape[6..]).is_some_and(|low| low >= 0xdc00) => 12,
            Some(_) => {
                mended.push_str("\\ufffd");
                rest = &escape[6..];
                continue;
            }
            // The character after the backslash with it: it may be another one.
            None => 1 + escape[1..].chars().next().map_or(0, char::len_utf8),
        };
        mended.push_str(&escape[..taken]);
        rest = &escape[taken..];
    }
    mended + rest
}

impl Notebook {
    fn new(raw: Vec<RawCell>, metadata: Option<RawMetadata>, text: String) -> Self {
        let language = metadata
            .and_then(RawMetadata::language)
            .unwrap_or_else(|| "text".into());
        let all: Vec<_> = raw.into_iter().map(|cell| Cell::new(cell, &language)).collect();
        let sum = |of: fn(&Cell) -> usize| all.iter().map(of).sum::<usize>();
        let (too_long, too_large) = (sum(Cell::laid_out) > MAX_TEXT, sum(Cell::bytes) > MAX_BYTES);
        let mut cells = Vec::new();
        let (mut laid_out, mut bytes, mut parts, mut left_out) = (0, 0, 0, 0);
        for mut cell in all {
            if (too_long && cell.laid_out() > MAX_TEXT / PART_OF_ALL)
                || (too_large && cell.bytes() > MAX_BYTES / PART_OF_ALL)
            {
                cell.source = String::new();
                cell.outputs = vec![Output::Said(Said::LargeCell)];
            }
            laid_out += cell.laid_out();
            bytes += cell.bytes();
            parts += 1 + cell.outputs.len();
            if laid_out > MAX_TEXT || bytes > MAX_BYTES || parts > MAX_PARTS {
                left_out += 1;
            } else {
                cells.push(cell);
            }
        }
        Self {
            language,
            cells,
            left_out,
            text: (text.len() <= MAX_TEXT).then_some(text),
        }
    }

    pub(super) fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }
}

impl Cell {
    fn new(raw: RawCell, language: &str) -> Self {
        let source = raw.source.and_then(|source| source.0).unwrap_or_default();
        let (kind, source, outputs) = match raw.cell_type.as_str() {
            "markdown" => {
                let (source, pictures) = without_pictures(&source, raw.attachments.unwrap_or_default());
                if is_html(&source, &pictures) {
                    let mut said = vec![Output::Said(Said::HtmlCell {
                        pictures: has_picture(&pictures),
                    })];
                    write(Tone::Plain, &source, &mut said);
                    said.extend(pictures);
                    (CellKind::Markdown, String::new(), said)
                } else {
                    (CellKind::Markdown, source, pictures)
                }
            }
            "code" => {
                let number = raw.execution_count.and_then(|number| number.as_u64());
                (
                    CellKind::Code { number },
                    source,
                    results(raw.outputs.unwrap_or_default(), language),
                )
            }
            _ => {
                let mut text = Vec::new();
                write(Tone::Plain, &source, &mut text);
                (CellKind::Raw, String::new(), text)
            }
        };
        Self { kind, source, outputs }
    }

    /// The length of what is laid out whole, and not only as far as it is seen.
    fn laid_out(&self) -> usize {
        let outputs = self.outputs.iter().map(|output| match output {
            Output::Markdown(text) => text.len(),
            _ => 0,
        });
        self.source.len() + outputs.sum::<usize>()
    }

    /// About how long it is as the answer has it.
    fn bytes(&self) -> usize {
        let byte = |b: u8| match b {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' => 2,
            ..b' ' => 6,
            _ => 1,
        };
        let text = |text: &str| text.bytes().map(byte).sum::<usize>();
        let outputs = self.outputs.iter().map(|output| match output {
            Output::Text { written, .. } => text(&written.text) + written.marks.len() * 160,
            Output::Markdown(markdown) => text(markdown),
            Output::Picture(picture) => text(&picture.data),
            Output::Said(_) => 0,
        });
        text(&self.source) + outputs.sum::<usize>()
    }
}

/// The Markdown `source` without the pictures written in it whole (`data:image/png;base64,…`), as Google Colab keeps
/// those pasted, and those pictures with the ones of `attachments` it shows, in its order.
fn without_pictures(source: &str, attachments: BTreeMap<String, Data>) -> (String, Vec<Output>) {
    let mut pictures = Vec::new();
    for (i, (name, data)) in attachments.into_iter().enumerate() {
        let encoded = |b: u8| match b {
            b if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) => char::from(b).to_string(),
            b => format!("%{b:02X}"),
        };
        let find = || {
            source
                .find(&format!("attachment:{name}"))
                .or_else(|| source.find(&format!("attachment:{}", name.bytes().map(encoded).collect::<String>())))
        };
        // Each is looked for in all of the source: of a great many, the others come after it.
        let at = (i < MAX_OUTPUTS).then(find).flatten();
        let mut shown = Vec::new();
        show(Of::Attachment, data, None, false, &mut shown);
        pictures.extend(shown.into_iter().map(|picture| (at.unwrap_or(source.len()), picture)));
    }
    let mut rest = source;
    let mut without = String::new();
    while let Some(at) = rest.find("data:image/") {
        let start = source.len() - rest.len() + at;
        let (before, from) = rest.split_at(at);
        without.push_str(before);
        let shown = BEFORE_A_PICTURE.iter().any(|mark| before.ends_with(mark));
        let in_quotes = before.ends_with(['"', '\'']);
        let Some((mime, data, after)) = shown.then(|| data_url(from, in_quotes)).flatten() else {
            without.push_str("data:");
            rest = &from["data:".len()..];
            continue;
        };
        // What says that it is a picture stays.
        without.push_str(&from[..from.len() - after.len() - data.len()]);
        pictures.push((start, Output::Picture(Picture::new(mime, data.to_owned(), None))));
        rest = after;
    }
    pictures.sort_by_key(|(at, _)| *at);
    (
        without + rest,
        pictures.into_iter().map(|(_, picture)| picture).collect(),
    )
}

/// What is before the address of a picture in Markdown, also in the HTML in it.
const BEFORE_A_PICTURE: [&str; 6] = ["](", "](<", "]: ", "]: <", "src=\"", "src='"];

/// The type and the data in base64 of the picture that `text` starts with the `data:` address of, and what follows it.
/// An SVG, which is a text, is left, and so is what is too short for any picture. `in_quotes`, it may be in lines.
fn data_url(text: &str, in_quotes: bool) -> Option<(&str, &str, &str)> {
    let text = text.strip_prefix("data:")?;
    let is_type = |c: char| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '.' | '+');
    let (mime, data) = text.split_at(text.find(|c: char| !is_type(c))?);
    let data = data.strip_prefix(";base64,").filter(|_| mime != SVG)?;
    let is_data =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=') || (in_quotes && c.is_ascii_whitespace());
    let (data, after) = data.split_at(data.find(|c: char| !is_data(c)).unwrap_or(data.len()));
    (data.len() >= 40).then_some((mime, data, after))
}

/// Whether the Markdown `source` is HTML alone, of which nothing is drawn, where a browser shows a text, or a picture
/// other than `pictures`, which are drawn under it.
fn is_html(source: &str, pictures: &[Output]) -> bool {
    // What a browser draws with no text in it.
    const SHOWN: [&str; 11] = [
        "img", "svg", "iframe", "video", "audio", "object", "embed", "canvas", "input", "meter", "progress",
    ];
    // What is left of the address of each of `pictures` ([`without_pictures`]).
    const UNDER: [&str; 3] = ["attachment:", ";base64,\"", ";base64,'"];
    // One too long to be drawn is not read: the time a table takes grows with the square of its cells.
    if source.len() > MAX_TEXT || !source.contains('<') || !are_blank(&parse(source, Html::Skip)) {
        return false;
    }
    let html = html_in(&parse(source, Html::Text));
    let html = without_unseen(&html.to_ascii_lowercase());
    let mut parts = html.split('<');
    let before = parts.next().unwrap_or_default();
    !is_space(before)
        || parts.any(|part| {
            let (tag, text) = part.split_once('>').unwrap_or(("", part));
            let is_under = !pictures.is_empty() && UNDER.iter().any(|at| tag.contains(at));
            let is_shown = SHOWN.iter().any(|name| tag.starts_with(name));
            !is_space(text) || (is_shown && !is_under)
        })
}

fn has_picture(outputs: &[Output]) -> bool {
    outputs.iter().any(|output| matches!(output, Output::Picture(_)))
}

/// Whether `text`, of an HTML in lower case, has spaces alone, written as they are or as `&nbsp;` and `&#160;` are.
fn is_space(text: &str) -> bool {
    const NAMES: [&str; 5] = ["nbsp", "ensp", "emsp", "thinsp", "hairsp"];
    let mut rest = text.trim_start_matches(is_unseen);
    while let Some((name, after)) = rest.strip_prefix('&').and_then(|rest| rest.split_once(';')) {
        let number = name
            .strip_prefix('#')
            .and_then(|number| match number.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => number.parse().ok(),
            });
        if !NAMES.contains(&name) && !number.and_then(char::from_u32).is_some_and(is_unseen) {
            return false;
        }
        rest = after.trim_start_matches(is_unseen);
    }
    rest.is_empty()
}

/// Whether nothing is seen of `c`: a space, or what only says how the text around it is laid out.
fn is_unseen(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}')
}

/// The HTML in `blocks`, which were read with it as it is typed and in which nothing else is written.
fn html_in(blocks: &[Block]) -> String {
    fn in_line(spans: &[Inline]) -> String {
        let html = spans.iter().map(|span| match span {
            Inline::Text(text) => text.clone(),
            Inline::Strong(spans)
            | Inline::Emphasis(spans)
            | Inline::Strike(spans)
            | Inline::Link { label: spans, .. } => in_line(spans),
            Inline::Break | Inline::Code(_) | Inline::Image { .. } => " ".to_owned(),
        });
        html.collect()
    }
    let html = blocks.iter().map(|block| match block {
        Block::Html(html) => html.clone(),
        Block::Heading { spans, .. } | Block::Paragraph(spans) => in_line(spans),
        Block::List(list) => list.items.iter().map(|item| html_in(&item.blocks)).collect(),
        Block::Quote(blocks) => html_in(blocks),
        Block::Table(table) => (iter::once(&table.head).chain(&table.rows))
            .flatten()
            .map(|cell| in_line(cell))
            .collect(),
        Block::CodeBlock { .. } | Block::Rule => String::new(),
    });
    html.collect()
}

/// Whether nothing is written in `blocks`: what is left of a Markdown whose HTML is left out may be its line breaks, a
/// line under it, or a table of empty cells.
fn are_blank(blocks: &[Block]) -> bool {
    blocks.iter().all(|block| match block {
        Block::Heading { spans, .. } | Block::Paragraph(spans) => spans.iter().all(is_blank),
        Block::List(list) => list.items.iter().all(|item| are_blank(&item.blocks)),
        Block::Quote(blocks) => are_blank(blocks),
        Block::Table(table) => (iter::once(&table.head).chain(&table.rows))
            .flatten()
            .flatten()
            .all(is_blank),
        Block::Rule => true,
        Block::CodeBlock { .. } | Block::Html(_) => false,
    })
}

fn is_blank(span: &Inline) -> bool {
    match span {
        Inline::Text(text) => text.chars().all(is_unseen),
        Inline::Break => true,
        Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) | Inline::Link { label: spans, .. } => {
            spans.iter().all(is_blank)
        }
        Inline::Code(_) | Inline::Image { .. } => false,
    }
}

/// `html`, in lower case, without the parts of it of whose text a browser shows nothing.
fn without_unseen(html: &str) -> String {
    const UNSEEN: [(&str, &str); 3] = [("<!--", "-->"), ("<style", "</style>"), ("<script", "</script>")];
    let mut seen = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        seen.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some((_, end)) = UNSEEN.iter().find(|(start, _)| rest.starts_with(start)) {
            rest = rest.split_once(end).map_or("", |(_, after)| after);
        } else {
            seen.push('<');
            rest = &rest[1..];
        }
    }
    seen + rest
}

/// The results of a cell, as many of them as are drawn.
#[derive(Default)]
struct Results {
    outputs: Vec<Output>,
    count: usize,
}

impl Results {
    /// Adds what `add` does, one result, which may be a text and what is said over it.
    fn add(&mut self, add: impl FnOnce(&mut Vec<Output>)) {
        let mut added = Vec::new();
        add(&mut added);
        if added.is_empty() {
            return;
        }
        self.count += 1;
        if self.count <= MAX_OUTPUTS {
            self.outputs.append(&mut added);
        }
    }

    fn take(mut self) -> Vec<Output> {
        let more = self.count.saturating_sub(MAX_OUTPUTS);
        if more > 0 {
            self.outputs.push(Output::Said(Said::MoreResults(more)));
        }
        self.outputs
    }
}

fn results(raw: Vec<RawOutput>, language: &str) -> Vec<Output> {
    // R's kernel has a Markdown of every value, which runs the numbers of a vector into the names after them: its text
    // has them in columns.
    let text_first = language.eq_ignore_ascii_case("r");
    let mut results = Results::default();
    // What the code wrote in turns is one text, whose later parts may be written over the line before.
    let mut stream: Option<(Tone, String)> = None;
    for output in raw {
        if output.output_type == "stream" {
            let tone = match output.name.as_deref() {
                Some("stderr") => Tone::Warning,
                _ => Tone::Plain,
            };
            let text = output.text.and_then(|text| text.0).unwrap_or_default();
            match &mut stream {
                Some((of, written)) if *of == tone => written.push_str(&text),
                _ => {
                    if let Some((tone, text)) = stream.replace((tone, text)) {
                        results.add(|outputs| write(tone, &text, outputs));
                    }
                }
            }
            continue;
        }
        if let Some((tone, text)) = stream.take() {
            results.add(|outputs| write(tone, &text, outputs));
        }
        results.add(|outputs| {
            if output.output_type == "error" {
                write(Tone::Error, &output.error(), outputs);
            } else {
                let data = output.data.unwrap_or_default();
                show(Of::Result, data, output.metadata.as_ref(), text_first, outputs);
            }
        });
    }
    if let Some((tone, text)) = stream {
        results.add(|outputs| write(tone, &text, outputs));
    }
    results.take()
}

fn write(tone: Tone, text: &str, outputs: &mut Vec<Output>) {
    let (text, more) = match text.match_indices('\n').nth(MAX_LINES - 1) {
        Some((end, _)) => (&text[..=end], text[end + 1..].lines().count()),
        None => (text, 0),
    };
    let written = ansi::read(text);
    if !written.text.is_empty() {
        outputs.push(Output::Text { tone, written });
    }
    if more > 0 {
        outputs.push(Output::Said(Said::MoreLines(more)));
    }
}

/// Adds the one of the forms of a result, `data` by their MIME types, that shows the most of it here: its text before its
/// Markdown when `text_first`. What it is `of` is said of one that is not drawn.
fn show(of: Of, mut data: Data, metadata: Option<&Value>, text_first: bool, outputs: &mut Vec<Output>) {
    let mut take = |mime: &str| {
        let text = data.remove(mime)?.0?;
        (!text.trim().is_empty()).then_some(text)
    };
    if let Some((mime, text)) = PICTURES.into_iter().find_map(|mime| Some((mime, take(mime)?))) {
        outputs.push(Output::Picture(Picture::new(mime, text, metadata)));
        return;
    }
    let text = take("text/plain");
    let told = text.as_ref().is_some_and(|text| !is_name(text));
    let (mut html, mut under) = (None, Vec::new());
    if !(text_first && told)
        && let Some(markdown) = take("text/markdown")
    {
        let (markdown, pictures) = without_pictures(&markdown, BTreeMap::new());
        if !is_html(&markdown, &pictures) {
            outputs.push(Output::Markdown(markdown));
            outputs.extend(pictures);
            return;
        }
        (html, under) = (Some(markdown), pictures);
    }
    if !told {
        let why = if html.is_some() || data.contains_key("text/html") {
            Some(Said::Html {
                of,
                pictures: has_picture(&under),
            })
        } else {
            let mime = data.keys().next().cloned();
            mime.map(|mime| Said::NotShown { of, mime })
        };
        outputs.extend(why.map(Output::Said));
    }
    if let Some(text) = html.filter(|_| !told).or(text) {
        write(Tone::Plain, &text, outputs);
    }
    outputs.extend(under);
}

/// Whether the text of a result is what Python calls one that has no text, `<IPython.core.display.HTML object>` or
/// `<folium.folium.Map at 0x7f…>`, which says nothing of what is in it.
fn is_name(text: &str) -> bool {
    let text = text.trim();
    text.starts_with('<') && text.ends_with('>') && !text.contains('\n')
}

impl Picture {
    fn new(mime: &str, mut data: String, metadata: Option<&Value>) -> Self {
        // An SVG is its text, but in base64 where it is attached to a cell.
        if mime != SVG || !data.contains('<') {
            data.retain(|c| !c.is_ascii_whitespace());
        }
        // A figure drawn finer than it is shown says how large it is shown.
        let side = |name: &str| {
            let side = metadata?.get(mime)?.get(name)?.as_f64()? as f32;
            SIDES.contains(&side).then_some(side)
        };
        let asked = [side("width"), side("height")];
        let own = png_size(&data);
        let mut picture = Self {
            mime: mime.to_owned(),
            data,
            size: None,
            asked,
        };
        picture.size = match asked {
            [Some(width), Some(height)] => Some((width, height)),
            _ => own.and_then(|own| picture.sized(own)),
        };
        picture
    }

    /// How large it is drawn, `own` being its own size: a side that is not asked for goes with the other.
    pub(super) fn sized(&self, own: (f32, f32)) -> Option<(f32, f32)> {
        let (width, height) = own;
        let (width, height) = match self.asked {
            [Some(asked), None] => (asked, asked * height / width),
            [None, Some(asked)] => (asked * width / height, asked),
            [Some(width), Some(height)] => (width, height),
            [None, None] => own,
        };
        (SIDES.contains(&width) && SIDES.contains(&height)).then_some((width, height))
    }

    pub(super) fn is_svg(&self) -> bool {
        self.mime == SVG
    }
}

/// The size of the PNG that `data` is in base64, from its first bytes.
fn png_size(data: &str) -> Option<(f32, f32)> {
    let start = decode_base64(data.get(..32)?)?;
    let sizes = start.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR")?;
    let (width, height) = sizes.split_first_chunk::<4>()?;
    let height = height.first_chunk::<4>()?;
    let [width, height] = [width, height].map(|side| u32::from_be_bytes(*side));
    Some((width as f32, height as f32))
}

#[derive(Deserialize)]
struct RawNotebook {
    cells: Option<Vec<RawCell>>,
    metadata: Option<RawMetadata>,
    /// What the cells were in before nbformat 4.
    worksheets: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct RawMetadata {
    language_info: Option<RawLanguage>,
    kernelspec: Option<RawKernel>,
}

#[derive(Deserialize)]
struct RawLanguage {
    name: Option<String>,
}

#[derive(Deserialize)]
struct RawKernel {
    name: Option<String>,
    language: Option<String>,
}

impl RawMetadata {
    fn language(self) -> Option<String> {
        let said = |language: Option<String>| language.filter(|language| !language.is_empty());
        said(self.language_info.and_then(|language| language.name)).or_else(|| {
            let kernel = self.kernelspec?;
            // Google Colab's may say no more than its name, `python3`.
            let python = kernel.name.is_some_and(|name| name.starts_with("python"));
            said(kernel.language).or_else(|| python.then(|| "python".into()))
        })
    }
}

#[derive(Deserialize)]
struct RawCell {
    cell_type: String,
    source: Option<Text>,
    execution_count: Option<Value>,
    outputs: Option<Vec<RawOutput>>,
    /// By their names in the Markdown.
    attachments: Option<BTreeMap<String, Data>>,
}

#[derive(Deserialize)]
struct RawOutput {
    output_type: String,
    /// Which stream a text was written to.
    name: Option<String>,
    text: Option<Text>,
    data: Option<Data>,
    metadata: Option<Value>,
    ename: Option<String>,
    evalue: Option<String>,
    traceback: Option<Vec<String>>,
}

impl RawOutput {
    /// An error as its traceback, which ends with what it is; or what it is alone.
    fn error(&self) -> String {
        let traceback = self.traceback.as_deref().unwrap_or_default().join("\n");
        if !traceback.trim().is_empty() {
            return traceback;
        }
        let said = [&self.ename, &self.evalue].into_iter().flatten();
        let said: Vec<_> = said.map(String::as_str).filter(|said| !said.is_empty()).collect();
        said.join(": ")
    }
}

/// The forms of a result, by their MIME types.
type Data = BTreeMap<String, Text>;

/// A text of a notebook, kept whole or cut into a list of its lines. What is neither, as the JSON a chart is drawn from,
/// is read past.
struct Text(Option<String>);

impl<'de> Deserialize<'de> for Text {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TextVisitor).map(Self)
    }
}

struct TextVisitor;

impl<'de> Visitor<'de> for TextVisitor {
    type Value = Option<String>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a text")
    }

    fn visit_str<E>(self, text: &str) -> Result<Self::Value, E> {
        Ok(Some(text.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut lines: A) -> Result<Self::Value, A::Error> {
        let mut text = Some(String::new());
        while let Some(Text(line)) = lines.next_element()? {
            text = text.zip(line).map(|(text, line)| text + &line);
        }
        Ok(text)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(None)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(None)
    }
}
