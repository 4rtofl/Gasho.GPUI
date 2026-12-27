// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Word file made into a PDF, whose pages the Viewer shows ([`Reads::Pages`]). docxide-pdf lays a docx out much as
//! Word does. Nothing does that for a doc, the format of Word 97 to 2003: docboss-doc reads what is in it, and its text
//! and its tables alone are laid out, as a docx of them (`doc.rs`).
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use std::collections::HashSet;
use std::io::{Cursor, Read as _, Write as _};

use docboss_cfb::CompoundFile;
use docboss_doc::Error;
use docboss_model::Document;
use docxide_pdf::{Compression, Conversion, ConvertOptions};
use zip::result::ZipResult;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::pdf::LOCKED;
use super::{doc, office};

const BROKEN: &str =
    "ファイルを開けませんでした。Word のファイルとして読めません。壊れているか、別の形式のファイルの可能性があります。";
const NO_TEXT: &str =
    "ファイルを開けませんでした。文字を読み取れません。壊れているか、画像だけのファイルの可能性があります。";
const WORD_95: &str = "ファイルを開けませんでした。Word 95 で作られた日本語などのファイルは、文字を読み取れません。";

/// The PDF of a docx, or why it cannot be opened. What was deleted while its changes were tracked is left out, and so
/// are its comments.
pub(super) fn pdf_of_docx(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if office::is_locked(&bytes) {
        return Err(LOCKED.into());
    }
    let readied = readied(&bytes).ok().flatten();
    converted(&readied.unwrap_or(bytes), None)
}

/// The PDF of the text and the tables of a doc, or why it cannot be opened.
pub(super) fn pdf_of_doc(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    // A docx, by another name.
    if office::is_locked(&bytes) {
        return Err(LOCKED.into());
    }
    let file = CompoundFile::parse(&bytes).ok();
    let stream = file.as_ref().and_then(|file| file.open_stream("WordDocument").ok());
    // What tells of it (the FIB) is where its text is, or, before Word 6, where the file starts.
    let header: &[u8] = stream.as_deref().unwrap_or(&bytes);
    let number = |at: usize| Some(u16::from_le_bytes(*header.get(at..)?.first_chunk()?));
    let flags = number(10).unwrap_or_default();
    // docboss-doc tells of the password of the later ones alone (`fEncrypted`).
    if docboss_doc::is_word2(&bytes) && flags & 0x0100 != 0 {
        return Err(LOCKED.into());
    }
    // The version of the format, which is 0xC1 and up from Word 97 on.
    let before_97 = number(2).is_some_and(|version| version < 0xC0);
    // In Japanese, Chinese or Korean (`fExtChar`), it has two bytes for each character: docboss-doc takes each of them
    // for one.
    if stream.is_some() && before_97 && flags & 0x1000 != 0 {
        return Err(WORD_95.into());
    }
    let document = docboss_doc::read(&bytes).map_err(|error| match error {
        Error::Encrypted | Error::WrongPassword | Error::UnsupportedEncryption(_) => LOCKED,
        _ => BROKEN,
    })?;
    let language = number(6).filter(|_| before_97);
    let code_page = language.map(|language| code_page(language, &document));
    let docx = doc::docx(&body_of(&document, code_page)?, &doc::A4).map_err(|_| BROKEN)?;
    converted(&docx, Some(office::own_font(office::OWN)))
}

/// What docboss-doc has read the text of `document` in, which is of a Word before 97 and in `language` (an LCID): it takes
/// the same, and says so only where it guesses.
pub(super) fn code_page(language: u16, document: &Document) -> u32 {
    let guessed = |said: &str| said.contains("guessed from its bytes");
    match language & 0x03FF {
        0x11 => 932,
        // Of China, and of Taiwan and Hong Kong.
        0x04 if language == 0x0804 => 936,
        0x04 => 950,
        0x12 => 949,
        0x05 | 0x0E | 0x15 | 0x18 | 0x1A | 0x1B | 0x1C | 0x24 => 1250,
        0x02 | 0x19 | 0x22 | 0x23 | 0x2F => 1251,
        0x08 => 1253,
        0x1F => 1254,
        0x0D => 1255,
        0x01 | 0x20 | 0x29 => 1256,
        0x25..=0x27 => 1257,
        0x2A => 1258,
        0x1E => 874,
        // A text that is told to be in another language, and looks to be in Russian.
        _ if document.diagnostics.iter().any(|said| guessed(&said.message)) => 1251,
        _ => 1252,
    }
}

/// The body of the docx of what is in `document`, whose text is in `code_page` if it is of a Word before 97, or why it is
/// not shown.
pub(super) fn body_of(document: &Document, code_page: Option<u32>) -> Result<String, &'static str> {
    // Of a broken file docboss-doc reads what it can. Without what tells how the text is written, it takes each byte from
    // where the text starts (fcMin) for a character: right for English alone. So it does in a doc of Word 95 that is cut,
    // which it reads from the header it finds (the FIB) on.
    let guessed = |said: &str| said.contains("fcMin") || said.contains("the FIB at offset");
    if document.diagnostics.iter().any(|said| guessed(&said.message)) {
        return Err(BROKEN);
    }
    let body = doc::body(document, code_page);
    let empty = document.diagnostics.is_empty() && document.media.is_empty();
    if !empty && !body.contains(doc::TEXT) {
        return Err(NO_TEXT);
    }
    Ok(body)
}

/// The PDF of `docx`, laid out in the fonts of this machine, and in `own` before them.
fn converted(docx: &[u8], own: Option<[Vec<u8>; 2]>) -> Result<Vec<u8>, String> {
    laid_out(docx, own).map(|made| made.pdf)
}

/// The same, with where the bookmarks in it are.
pub(super) fn laid_out(docx: &[u8], own: Option<[Vec<u8>; 2]>) -> Result<Conversion, String> {
    let folders = office::font_folders();
    let last_resort = office::last_resort(&folders, &embedded(docx));
    let fonts = own.into_iter().flatten().chain(last_resort);
    let options = fonts
        .fold(ConvertOptions::new(), ConvertOptions::font)
        .font_dirs(folders)
        .system_fonts(false)
        // It would be written in the person's folder of caches.
        .font_cache(false)
        .compression(Compression::Fast);
    docxide_pdf::convert(docx, &options).map_err(|_| BROKEN.into())
}

/// The families of the fonts that are in `docx` itself, as a person can have Word save it.
pub(super) fn embedded(docx: &[u8]) -> Vec<String> {
    let table = || {
        let mut file = ZipArchive::new(Cursor::new(docx)).ok()?;
        let mut table = String::new();
        file.by_name("word/fontTable.xml")
            .ok()?
            .read_to_string(&mut table)
            .ok()?;
        Some(table)
    };
    let table = table().unwrap_or_default();
    let fonts = table.split("<w:font ").filter(|font| font.contains("<w:embed"));
    let names = fonts.filter_map(|font| font.split_once(r#"w:name=""#)?.1.split_once('"'));
    names.map(|(name, _)| name.to_owned()).collect()
}

/// `docx` as docxide-pdf lays it out right, or `None` if it does as it is. Its parts are under the names Word gives them:
/// Word on the web can save them with a number, as `word/document2.xml`. The characters that Word draws nothing for
/// ([`office::is_unseen`]) are left out.
pub(super) fn readied(docx: &[u8]) -> ZipResult<Option<Vec<u8>>> {
    let mut file = ZipArchive::new(Cursor::new(docx))?;
    let names = file.file_names().map(|name| name.map(|name| name.into_owned()));
    let names = names.collect::<ZipResult<Vec<String>>>()?;
    let mut taken: HashSet<String> = names.iter().cloned().collect();
    let own = names.iter().map(|name| {
        let own = without_number(name);
        // One can be there under both names.
        if taken.insert(own.clone()) { own } else { name.clone() }
    });
    let own: Vec<String> = own.collect();
    // Of each part, what is left of its text, if anything is left out of it.
    let texts = names.iter().enumerate().map(|(at, name)| {
        let mut text = String::new();
        let has_text = name.starts_with("word/") && name.ends_with(".xml");
        let is_read = has_text
            && file
                .by_index(at)
                .is_ok_and(|mut part| part.read_to_string(&mut text).is_ok());
        (is_read && text.contains(office::is_unseen)).then(|| text.replace(office::is_unseen, ""))
    });
    let texts: Vec<Option<String>> = texts.collect();
    if own == names && texts.iter().all(Option::is_none) {
        return Ok(None);
    }
    let mut readied = ZipWriter::new(Cursor::new(Vec::new()));
    // It is read at once, and goes nowhere.
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (at, (name, text)) in own.into_iter().zip(texts).enumerate() {
        if let Some(text) = text {
            readied.start_file(name, options)?;
            readied.write_all(text.as_bytes())?;
        } else {
            readied.raw_copy_file_rename(file.by_index_raw(at)?, name)?;
        }
    }
    Ok(Some(readied.finish()?.into_inner()))
}

/// `name` of a part of a docx, without the number of one that a docx has one of.
fn without_number(name: &str) -> String {
    let parts = [
        "document",
        "styles",
        "numbering",
        "settings",
        "fontTable",
        "footnotes",
        "endnotes",
        "comments",
    ];
    // `word/document2.xml`, and `word/_rels/document2.xml.rels` of what it refers to.
    let own = |folder: &str| {
        let (part, kind) = name.strip_prefix(folder)?.split_once('.')?;
        let part = part.trim_end_matches(|last: char| last.is_ascii_digit());
        parts.contains(&part).then(|| format!("{folder}{part}.{kind}"))
    };
    own("word/_rels/")
        .or_else(|| own("word/"))
        .unwrap_or_else(|| name.to_owned())
}
