// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Jupyter Notebook (nbformat 4) read into its cells and, of the forms each result is kept in, the one that is drawn
//! (`notebook_pane.rs`). A notebook is a JSON: one that breaks its grammar, or is of another shape, is shown as its
//! text.

use std::collections::BTreeMap;
use std::fmt;
use std::ops::RangeInclusive;

use gasho_gpui::file_text::decode_base64;
use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ansi::{self, Written};
use super::formats::{Contents, MAX_TEXT};

#[cfg(test)]
mod tests;

/// The most lines of what a cell wrote at once, and the most results of a cell, that are drawn.
const MAX_LINES: usize = 10_000;
const MAX_OUTPUTS: usize = 200;
/// The most cells and results that are drawn. Of what is laid out whole, the code and the Markdown, as much is drawn as
/// a text may have ([`MAX_TEXT`]).
const MAX_PARTS: usize = 5_000;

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
    Said(String),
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
}

pub(super) fn read(bytes: Vec<u8>) -> Contents {
    let Some(text) = String::from_utf8(bytes).ok().filter(|text| !text.contains('\0')) else {
        return Contents::Unknown;
    };
    let text = match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_owned(),
        None => text,
    };
    if text.trim().is_empty() && text.len() <= MAX_TEXT {
        return Contents::Text(text);
    }
    const ANOTHER_SHAPE: &str = "Jupyter Notebook の形になっていません。";
    let why = match serde_json::from_str::<RawNotebook>(&text) {
        Ok(RawNotebook {
            cells: Some(cells),
            metadata,
            ..
        }) => return Contents::Notebook(Notebook::new(cells, metadata, text)),
        Ok(RawNotebook {
            worksheets: Some(_), ..
        }) => "古い形式（nbformat 3 以前）の Jupyter Notebook なので、セルに分けて表示できません。".to_owned(),
        Ok(_) => ANOTHER_SHAPE.to_owned(),
        Err(error) if error.is_data() => ANOTHER_SHAPE.to_owned(),
        Err(error) => {
            // The end of the text is on the last line with something on it.
            let line = error.line().min(text.trim_end().lines().count());
            format!("JSON の文法が間違っています（{line} 行目）。")
        }
    };
    if text.len() <= MAX_TEXT {
        Contents::OnlyText {
            text,
            why: format!("{why}テキストで表示しています。"),
        }
    } else {
        Contents::Refused(format!("{why}テキストで表示できるのは、1MB までです。"))
    }
}

impl Notebook {
    fn new(raw: Vec<RawCell>, metadata: Option<RawMetadata>, text: String) -> Self {
        let mut cells = Vec::new();
        let (mut laid_out, mut parts, mut left_out) = (0, 0, 0);
        for cell in raw.into_iter().map(Cell::new) {
            laid_out += cell.laid_out();
            parts += 1 + cell.outputs.len();
            if laid_out > MAX_TEXT || parts > MAX_PARTS {
                left_out += 1;
            } else {
                cells.push(cell);
            }
        }
        Self {
            language: metadata
                .and_then(RawMetadata::language)
                .unwrap_or_else(|| "text".into()),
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
    fn new(raw: RawCell) -> Self {
        let source = raw.source.and_then(|source| source.0).unwrap_or_default();
        let (kind, source, mut outputs) = match raw.cell_type.as_str() {
            "markdown" => {
                let mut attached = Vec::new();
                for data in raw.attachments.unwrap_or_default().into_values() {
                    show(data, None, &mut attached);
                }
                (CellKind::Markdown, source, attached)
            }
            "code" => {
                let number = raw.execution_count.and_then(|number| number.as_u64());
                (
                    CellKind::Code { number },
                    source,
                    results(raw.outputs.unwrap_or_default()),
                )
            }
            _ => {
                let mut text = Vec::new();
                write(Tone::Plain, &source, &mut text);
                (CellKind::Raw, String::new(), text)
            }
        };
        let more = outputs.len().saturating_sub(MAX_OUTPUTS);
        if more > 0 {
            outputs.truncate(MAX_OUTPUTS);
            outputs.push(Output::Said(format!(
                "多いので、残りの {more} 個の結果は表示していません。"
            )));
        }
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
}

fn results(raw: Vec<RawOutput>) -> Vec<Output> {
    let mut outputs = Vec::new();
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
                        write(tone, &text, &mut outputs);
                    }
                }
            }
            continue;
        }
        if let Some((tone, text)) = stream.take() {
            write(tone, &text, &mut outputs);
        }
        if output.output_type == "error" {
            write(Tone::Error, &output.error(), &mut outputs);
        } else {
            show(output.data.unwrap_or_default(), output.metadata.as_ref(), &mut outputs);
        }
    }
    if let Some((tone, text)) = stream {
        write(tone, &text, &mut outputs);
    }
    outputs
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
        outputs.push(Output::Said(format!("長いので、残りの {more} 行は表示していません。")));
    }
}

/// Adds the one of the forms of a result, `data` by their MIME types, that shows the most of it here.
fn show(mut data: Data, metadata: Option<&Value>, outputs: &mut Vec<Output>) {
    let mut take = |mime: &str| {
        let text = data.remove(mime)?.0?;
        (!text.trim().is_empty()).then_some(text)
    };
    if let Some((mime, text)) = PICTURES.into_iter().find_map(|mime| Some((mime, take(mime)?))) {
        outputs.push(Output::Picture(Picture::new(mime, text, metadata)));
        return;
    }
    if let Some(text) = take("text/markdown") {
        outputs.push(Output::Markdown(text));
        return;
    }
    let text = take("text/plain");
    // What IPython writes for what has no text (`<IPython.core.display.HTML object>`) says nothing of what is in it.
    if text
        .as_ref()
        .is_none_or(|text| text.starts_with("<IPython.core.display."))
    {
        let why = if data.contains_key("text/html") {
            Some("この結果は HTML なので、ここでは表示できません。".to_owned())
        } else {
            data.keys()
                .next()
                .map(|mime| format!("この結果（{mime}）は、ここでは表示できません。"))
        };
        outputs.extend(why.map(Output::Said));
    }
    if let Some(text) = text {
        write(Tone::Plain, &text, outputs);
    }
}

impl Picture {
    fn new(mime: &str, mut data: String, metadata: Option<&Value>) -> Self {
        if mime != SVG {
            data.retain(|c| !c.is_ascii_whitespace());
        }
        // A figure drawn finer than it is shown says how large it is shown.
        let side = |name: &str| Some(metadata?.get(mime)?.get(name)?.as_f64()? as f32);
        let size = side("width").zip(side("height"));
        let size = size.or_else(|| png_size(&data).filter(|_| mime == "image/png"));
        Self {
            mime: mime.to_owned(),
            size: size.filter(|(width, height)| SIDES.contains(width) && SIDES.contains(height)),
            data,
        }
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
    language: Option<String>,
}

impl RawMetadata {
    fn language(self) -> Option<String> {
        let said = self.language_info.and_then(|language| language.name);
        said.or_else(|| self.kernelspec?.language)
            .filter(|language| !language.is_empty())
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
