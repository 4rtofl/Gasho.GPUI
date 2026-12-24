// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text of each slide of a ppt, the format of PowerPoint 97 to 2003 ([MS-PPT]), and the docx of a page for each that
//! is laid out in its place (`powerpoint.rs`): the title first, then the other texts in the order they are drawn. The
//! notes, and what the slides take from their master, are left out.

use std::collections::{HashMap, HashSet};

use docboss_cfb::CompoundFile;
use zip::result::ZipResult;

use super::doc::{self, Page, TEXT, escaped};
use super::pdf::LOCKED;
use super::powerpoint::BROKEN;

/// The records read here, by their type.
const DOCUMENT: u16 = 0x03E8;
const DOCUMENT_ATOM: u16 = 0x03E9;
const SLIDE: u16 = 0x03EE;
const SLIDE_PERSIST_ATOM: u16 = 0x03F3;
const SLIDE_LIST_WITH_TEXT: u16 = 0x0FF0;
const OUTLINE_TEXT_REF_ATOM: u16 = 0x0F9E;
const TEXT_HEADER_ATOM: u16 = 0x0F9F;
const TEXT_CHARS_ATOM: u16 = 0x0FA0;
const TEXT_BYTES_ATOM: u16 = 0x0FA8;
const USER_EDIT_ATOM: u16 = 0x0FF5;
const PERSIST_DIRECTORY_ATOM: u16 = 0x1772;
const CLIENT_TEXTBOX: u16 = 0xF00D;
/// What puts the number of the slide, the date, the header or the footer in place of a 「*」 of the text.
const FIELDS: [u16; 6] = [0x0FD8, 0x0FF7, 0x0FF8, 0x0FF9, 0x0FFA, 0x1015];

/// The `headerToken` of a file with a password.
const ENCRYPTED: u32 = 0xF3D1_C4DF;
/// How deep the groups of a slide are looked into: a broken file may have no end of them.
const DEEPEST: usize = 64;

/// How many of the units of a slide's size an inch is; a slide is from 1 inch to 56 on each side.
const INCH: u32 = 576;
/// How many twentieths of a point such a unit is, in halves.
const UNIT: u32 = 5;

pub(super) struct Deck {
    /// The size of each slide, in 1/576 inch.
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) slides: Vec<Vec<Text>>,
}

/// What a box of a slide says: its paragraphs end with 「\r」, and its lines within one with 「\u{B}」.
#[derive(Clone)]
pub(super) struct Text {
    pub(super) title: bool,
    pub(super) said: String,
}

/// The slides of the ppt `bytes`, or why it cannot be opened.
pub(super) fn read(bytes: &[u8]) -> Result<Deck, &'static str> {
    let file = CompoundFile::parse(bytes).map_err(|_| BROKEN)?;
    let stream = |name: &str| file.open_stream(name).map_err(|_| BROKEN);
    deck(&stream("PowerPoint Document")?, &stream("Current User")?)
}

/// The slides in the stream 「PowerPoint Document」 of a ppt, whose stream 「Current User」 is `user`.
pub(super) fn deck(stream: &[u8], user: &[u8]) -> Result<Deck, &'static str> {
    if word(user, 12) == Some(ENCRYPTED) {
        return Err(LOCKED);
    }
    // Each time the file was saved, what had changed may have been put after what was there: from the last time to the
    // first, where the records are, by their ids.
    let mut edit = word(user, 16).ok_or(BROKEN)?;
    let mut document = None;
    let mut places = HashMap::new();
    let mut edits = HashSet::new();
    while edit != 0 && edits.insert(edit) {
        let last = record_at(stream, edit, USER_EDIT_ATOM).ok_or(BROKEN)?.payload;
        // It has where the key is.
        if last.len() >= 32 {
            return Err(LOCKED);
        }
        document = document.or(word(last, 16));
        let directory = word(last, 12)
            .and_then(|at| record_at(stream, at, PERSIST_DIRECTORY_ATOM))
            .ok_or(BROKEN)?;
        let mut words = directory
            .payload
            .as_chunks::<4>()
            .0
            .iter()
            .map(|word| u32::from_le_bytes(*word));
        while let Some(head) = words.next() {
            let (first, count) = (head & 0xF_FFFF, head >> 20);
            for (id, place) in (first..).zip(words.by_ref().take(count as usize)) {
                places.entry(id).or_insert(place);
            }
        }
        edit = word(last, 8).ok_or(BROKEN)?;
    }
    let placed = |id: u32, kind: u16| record_at(stream, *places.get(&id)?, kind);

    let document = document.and_then(|id| placed(id, DOCUMENT)).ok_or(BROKEN)?;
    let mut deck = Deck {
        width: 10 * INCH,
        height: 15 * INCH / 2,
        slides: Vec::new(),
    };
    // The id of each slide, and the texts kept apart from it.
    let mut listed: Vec<(u32, Vec<Text>)> = Vec::new();
    for record in records(document.payload) {
        match record.kind {
            DOCUMENT_ATOM => {
                let side = |at: usize| word(record.payload, at).map(|side| side.clamp(INCH, 56 * INCH));
                deck.width = side(0).unwrap_or(deck.width);
                deck.height = side(4).unwrap_or(deck.height);
            }
            // The other two are of the masters and of the notes.
            SLIDE_LIST_WITH_TEXT if record.instance == 0 => {
                for record in records(record.payload) {
                    if record.kind == SLIDE_PERSIST_ATOM {
                        listed.push((word(record.payload, 0).ok_or(BROKEN)?, Vec::new()));
                    } else if let Some((_, texts)) = listed.last_mut() {
                        add_text(texts, &record);
                    }
                }
            }
            _ => {}
        }
    }
    for (id, outline) in listed {
        let slide = placed(id, SLIDE).ok_or(BROKEN)?;
        let mut texts = Vec::new();
        add_boxes(&mut texts, slide.payload, &outline, 0);
        texts.sort_by_key(|text| !text.title);
        deck.slides.push(texts);
    }
    Ok(deck)
}

/// What a file is made of, one after another and one in another.
struct Record<'a> {
    instance: u16,
    kind: u16,
    /// Whether what is in it is records.
    container: bool,
    payload: &'a [u8],
}

/// The record at the start of `bytes`, as far as they go.
fn record(bytes: &[u8]) -> Option<Record<'_>> {
    let (head, size) = (word(bytes, 0)?, word(bytes, 4)? as usize);
    let payload = &bytes[8..];
    Some(Record {
        instance: head as u16 >> 4,
        kind: (head >> 16) as u16,
        container: head & 0xF == 0xF,
        payload: &payload[..size.min(payload.len())],
    })
}

/// The record at `at` in `stream`, if it is of `kind`.
fn record_at(stream: &[u8], at: u32, kind: u16) -> Option<Record<'_>> {
    record(stream.get(at as usize..)?).filter(|record| record.kind == kind)
}

fn records(mut bytes: &[u8]) -> impl Iterator<Item = Record<'_>> {
    std::iter::from_fn(move || {
        let next = record(bytes)?;
        bytes = &bytes[8 + next.payload.len()..];
        Some(next)
    })
}

/// The 4 bytes at `at`, as a number.
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    bytes
        .get(at..)?
        .first_chunk()
        .map(|word: &[u8; 4]| u32::from_le_bytes(*word))
}

/// Adds the text `record` starts to `texts`, or what it says to the last of them.
fn add_text(texts: &mut Vec<Text>, record: &Record) {
    if record.kind == TEXT_HEADER_ATOM {
        texts.push(Text {
            // The title of a slide, or that of a slide of titles.
            title: matches!(word(record.payload, 0), Some(0 | 6)),
            said: String::new(),
        });
        return;
    }
    let Some(text) = texts.last_mut() else {
        return;
    };
    match record.kind {
        TEXT_CHARS_ATOM => {
            let units: Vec<u16> = record
                .payload
                .as_chunks::<2>()
                .0
                .iter()
                .map(|unit| u16::from_le_bytes(*unit))
                .collect();
            text.said += &String::from_utf16_lossy(&units);
        }
        TEXT_BYTES_ATOM => text.said.extend(record.payload.iter().map(|byte| char::from(*byte))),
        _ => {}
    }
}

/// Adds the texts of the boxes in `container`, `depth` deep in a slide, to `texts`. Those of `outline` are kept apart
/// from the slide.
fn add_boxes(texts: &mut Vec<Text>, container: &[u8], outline: &[Text], depth: usize) {
    if depth == DEEPEST {
        return;
    }
    for record in records(container) {
        if record.kind == CLIENT_TEXTBOX {
            let (mut its, mut has_field) = (Vec::new(), false);
            for record in records(record.payload) {
                if record.kind == OUTLINE_TEXT_REF_ATOM {
                    let kept = word(record.payload, 0).and_then(|at| outline.get(at as usize));
                    its.extend(kept.cloned());
                }
                has_field |= FIELDS.contains(&record.kind);
                add_text(&mut its, &record);
            }
            its.retain(|text| !(has_field && text.said.trim() == "*"));
            texts.append(&mut its);
        } else if record.container {
            add_boxes(texts, record.payload, outline, depth + 1);
        }
    }
}

impl Deck {
    /// A docx of a page for each slide, as large as the slide.
    pub(super) fn docx(&self) -> ZipResult<Vec<u8>> {
        let [width, height] = [self.width, self.height].map(|side| (side * UNIT / 2) as i32);
        let page = Page {
            width,
            height,
            margin: width.min(height) / 12,
        };
        let mut body = String::new();
        for (at, slide) in self.slides.iter().enumerate() {
            add_page(&mut body, slide, &page, at > 0);
        }
        doc::docx(&body, &page)
    }
}

/// The smallest text, in halves of a point: what does not fit in the page in it goes on to another.
const SMALLEST: i32 = 12;

/// Adds the page of a slide of `texts` to `body`, after another page or not. Its text is as large as leaves it on that
/// page.
fn add_page(body: &mut String, texts: &[Text], page: &Page, after: bool) {
    let paragraphs: Vec<(bool, bool, &str)> = texts
        .iter()
        .map(|text| (text.title, text.said.trim_end()))
        .filter(|(_, said)| !said.is_empty())
        .flat_map(|(title, said)| {
            said.split('\r')
                .enumerate()
                .map(move |(at, paragraph)| (title, at == 0, paragraph))
        })
        .collect();
    let (across, down) = (page.width - 2 * page.margin, page.height - 2 * page.margin);
    let largest = (page.height / 220).max(SMALLEST);
    let size = (SMALLEST..=largest)
        .rev()
        .find(|size| {
            let high = |(title, first, said): &(bool, bool, &str)| {
                let size = size_of(*title, *size);
                let lines: i64 = said.split('\u{B}').map(|line| lines(line, size, across)).sum();
                lines * i64::from(line_height(size)) + if *first { i64::from(space(size)) } else { 0 }
            };
            paragraphs.iter().map(high).sum::<i64>() <= i64::from(down)
        })
        .unwrap_or(SMALLEST);

    let mut breaks = if after { "<w:pageBreakBefore/>" } else { "" };
    for (title, first, said) in &paragraphs {
        let size = size_of(*title, size);
        let (line, before) = (line_height(size), if *first { space(size) } else { 0 });
        let bold = if *title { "<w:b/>" } else { "" };
        *body += &format!(
            r#"<w:p><w:pPr>{breaks}<w:spacing w:before="{before}" w:line="{line}" w:lineRule="exact"/></w:pPr><w:r><w:rPr>{bold}<w:sz w:val="{size}"/></w:rPr>"#
        );
        for (at, line) in said.split('\u{B}').enumerate() {
            if at > 0 {
                *body += "<w:br/>";
            }
            *body += &format!("{TEXT}{}</w:t>", escaped(&line.replace('\t', "    ")));
        }
        *body += "</w:r></w:p>";
        breaks = "";
    }
    if paragraphs.is_empty() {
        // A page of nothing at all is not made.
        *body += &format!("<w:p><w:pPr>{breaks}</w:pPr><w:r>{TEXT}\u{A0}</w:t></w:r></w:p>");
    }
}

/// How large a title is, or another text, where the others are of `size`: in halves of a point, as every size here.
fn size_of(title: bool, size: i32) -> i32 {
    if title { size * 3 / 2 } else { size }
}

/// How high a line of `size` is, in twentieths of a point: one and a half times its text.
fn line_height(size: i32) -> i32 {
    size * 15
}

/// What is left before what another box says.
fn space(size: i32) -> i32 {
    size * 5
}

/// How many lines of `across` twentieths of a point `line` takes in `size`, or one more.
fn lines(line: &str, size: i32, across: i32) -> i64 {
    // In tenths of the size: a character of Latin takes a little more than half of it, and the others all of it.
    let wide: i64 = line
        .chars()
        .map(|character| if character < '\u{1100}' { 6 } else { 10 })
        .sum();
    // A line ends before a word that does not fit in it.
    let room = i64::from(across) * 9 / 10;
    wide * i64::from(size) / room + 1
}
