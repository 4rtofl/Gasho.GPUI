// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Word file made into a PDF, whose pages the Viewer shows ([`Reads::Pages`]). docxide-pdf lays a docx out much as
//! Word does. Nothing does that for a doc, the format of Word 97 to 2003: docboss-doc reads what is in it, and its text
//! and its tables alone are laid out, as a docx of them (`doc.rs`).
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use docboss_doc::Error;
use docxide_pdf::{Compression, Conversion, ConvertOptions};

use super::pdf::LOCKED;
use super::{doc, office};

const BROKEN: &str = "ファイルを開けませんでした。Word のファイルとして読めません。壊れている可能性があります。";

/// The PDF of a docx, or why it cannot be opened. What was deleted while its changes were tracked is left out, and so
/// are its comments.
pub(super) fn pdf_of_docx(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if office::is_locked(&bytes) {
        return Err(LOCKED.into());
    }
    laid_out(&bytes).map(|made| made.pdf)
}

/// What docxide-pdf makes of a docx, with where the bookmarks in it are.
pub(super) fn laid_out(bytes: &[u8]) -> Result<Conversion, String> {
    let [regular, bold] = office::last_resort();
    let options = ConvertOptions::new()
        .font(regular)
        .font(bold)
        .font_dirs(office::font_folders())
        .system_fonts(false)
        // It would be written in the person's folder of caches.
        .font_cache(false)
        .compression(Compression::Fast);
    docxide_pdf::convert(bytes, &options).map_err(|_| BROKEN.into())
}

/// The PDF of the text and the tables of a doc, or why it cannot be opened.
pub(super) fn pdf_of_doc(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let document = docboss_doc::read(&bytes).map_err(|error| match error {
        Error::Encrypted | Error::WrongPassword | Error::UnsupportedEncryption(_) => LOCKED,
        _ => BROKEN,
    })?;
    let body = doc::body(&document);
    // Of a broken file it reads what it can, and says what it could not: that can be all of it.
    if !document.diagnostics.is_empty() && !body.contains(doc::TEXT) {
        return Err(BROKEN.into());
    }
    pdf_of_docx(doc::docx(&body, &doc::A4).map_err(|_| BROKEN)?)
}
