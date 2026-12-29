// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of a PDF, drawn with hayro, in the process that reads the file (`pages.rs`).

use std::sync::{Arc, LazyLock};

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_interpret::font::{FallbackFontQuery, FontData, FontQuery};
use hayro::hayro_interpret::util::TransformExt;
use hayro::hayro_syntax::object::dict::keys::USER_UNIT;
use hayro::hayro_syntax::page::Page;
use hayro::hayro_syntax::{DecryptionError, LoadPdfError, Pdf, PdfData};
use hayro::kurbo::Affine;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::{Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit};
use hayro::{RenderCache, RenderSettings, render_into};

use super::super::fonts::GEN_INTERFACE_JP_FILES;
use super::pages::{MAX_SIDE, PageSize, Part};

/// The ids of why one cannot be opened.
const BROKEN: &str = "viewer-pdf-broken";
pub(super) const LOCKED: &str = "viewer-pdf-locked";
const UNKNOWN_LOCK: &str = "viewer-pdf-unknown-lock";

/// The longest side of a page, in points: one that is longer is shown smaller. Acrobat makes none over 14,400, but what
/// prints all of a web page on one does.
const MAX_POINTS: f32 = 100_000.;

/// The PDF `bytes` are, or the id of why it cannot be opened.
pub(super) fn open(bytes: impl Into<PdfData>) -> Result<Pdf, String> {
    let why = match Pdf::new(bytes) {
        Ok(pdf) if !pdf.pages().is_empty() => return Ok(pdf),
        Err(LoadPdfError::Decryption(DecryptionError::PasswordProtected)) => LOCKED,
        Err(LoadPdfError::Decryption(DecryptionError::UnsupportedAlgorithm)) => UNKNOWN_LOCK,
        Ok(_) | Err(LoadPdfError::Invalid | LoadPdfError::Decryption(DecryptionError::InvalidEncryption)) => BROKEN,
    };
    Err(why.to_owned())
}

/// How many points one of `page`'s units is shown as: more than one on a sheet of over 14,400 of them.
fn unit(page: &Page<'_>) -> f32 {
    let (width, height) = page.render_dimensions();
    let unit = page.raw().get::<f32>(USER_UNIT);
    unit.filter(|unit| unit.is_finite() && *unit > 0.)
        .unwrap_or(1.)
        .min(MAX_POINTS / width.max(height))
}

pub(super) fn sizes(pdf: &Pdf) -> Vec<PageSize> {
    // A broken page's can be no number, or none a page has.
    let side = |points: f32| {
        if points.is_finite() {
            points.clamp(1., MAX_POINTS)
        } else {
            1.
        }
    };
    pdf.pages()
        .iter()
        .map(|page| {
            let (width, height) = page.render_dimensions();
            PageSize {
                width: side(width * unit(page)),
                height: side(height * unit(page)),
            }
        })
        .collect()
}

/// Draws the pages of a PDF, keeping its fonts from one to the next.
pub(super) struct Drawing<'a> {
    pages: &'a [Page<'a>],
    cache: RenderCache<'a>,
    settings: InterpreterSettings,
}

impl<'a> Drawing<'a> {
    pub(super) fn new(pdf: &'a Pdf) -> Self {
        Self {
            pages: pdf.pages(),
            cache: RenderCache::new(),
            settings: InterpreterSettings {
                font_resolver: Arc::new(|query| {
                    Some(match query {
                        FontQuery::Standard(font) => font.get_font_data(),
                        FontQuery::Fallback(font) => stand_in(font),
                    })
                }),
                ..InterpreterSettings::default()
            },
        }
    }

    /// The pixels of `part` on white, each blue, green, red and opaque, as gpui takes a picture's.
    pub(super) fn draw(&self, part: &Part) -> Vec<u8> {
        let side = |pixels: u32| pixels.clamp(1, MAX_SIDE) as u16;
        let mut context = RenderContext::new(side(part.width), side(part.height));
        if let Some(page) = self.pages.get(part.page) {
            let transform = Affine::translate((-f64::from(part.x), -f64::from(part.y)))
                * Affine::scale(f64::from(part.scale * unit(page)))
                * page.initial_transform(true).to_kurbo();
            // A picture enlarged is smooth, as a page scanned at a low resolution is read.
            let settings = RenderSettings {
                force_image_interpolation: true,
                ..RenderSettings::default()
            };
            render_into(page, &self.cache, &self.settings, &settings, &mut context, transform);
            context.flush();
        }
        let mut pixels = Pixmap::new(context.width(), context.height());
        context.render_with(
            &mut pixels,
            &mut Resources::default(),
            RasterizerSettings {
                target_init: TargetInit::Clear(WHITE),
                ..RasterizerSettings::default()
            },
        );
        let mut bytes = pixels.data_as_u8_slice().to_vec();
        for pixel in bytes.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        bytes
    }
}

/// What a font that is not in the PDF is drawn with. A composite font, as Japanese is written in, is drawn in the app's
/// own ([`super::super::fonts`]), the same on every OS: a Mincho as a Gothic too, and a square for what it has not, as
/// Hangul. Any other is drawn in the closest of the 14 fonts every PDF reader has, which hayro brings.
fn stand_in(font: &FallbackFontQuery) -> (FontData, u32) {
    static REGULAR: LazyLock<FontData> = LazyLock::new(|| with_squares(GEN_INTERFACE_JP_FILES[0]));
    static SEMIBOLD: LazyLock<FontData> = LazyLock::new(|| with_squares(GEN_INTERFACE_JP_FILES[2]));
    if font.character_collection.is_none() {
        return font.pick_standard_font().get_font_data();
    }
    let data = if font.is_bold { &SEMIBOLD } else { &REGULAR };
    (FontData::clone(data), 0)
}

fn with_squares(font: &[u8]) -> FontData {
    Arc::new(map_every_character(font).unwrap_or_else(|| font.to_vec()))
}

/// The characters that are not seen: those that control or end a line, and those Unicode has ignored where they are not
/// known (`Default_Ignorable_Code_Point`), as the marks of where a text goes or is joined.
const UNSEEN: [(u32, u32); 17] = [
    (0, 0x9f),
    (0x34f, 0x34f),
    (0x61c, 0x61c),
    (0x115f, 0x1160),
    (0x17b4, 0x17b5),
    (0x180b, 0x180f),
    (0x200b, 0x200f),
    (0x2028, 0x202e),
    (0x2060, 0x206f),
    (0x3164, 0x3164),
    (0xfe00, 0xfe0f),
    (0xfeff, 0xfeff),
    (0xffa0, 0xffa0),
    (0xfff0, 0xfffb),
    (0x1bca0, 0x1bca3),
    (0x1d173, 0x1d17a),
    (0xe0000, 0xe0fff),
];

/// `font` with a square for each character it has not, but nothing for one of [`UNSEEN`]. For a character that maps to no
/// glyph, hayro draws the glyph whose number is the character's in the PDF: any other character's. It does so too where
/// the PDF does not tell which character it is, which this does not change.
///
/// The font's table of characters (`cmap`) is put after the rest of the font, and after it a subtable of the format 13,
/// ranges of characters that are each drawn as one glyph, in place of that of all of Unicode
/// (<https://learn.microsoft.com/typography/opentype/spec/cmap>).
fn map_every_character(font: &[u8]) -> Option<Vec<u8>> {
    let short = |at: usize| Some(u16::from_be_bytes(*font.get(at..)?.first_chunk()?));
    let long = |at: usize| Some(u32::from_be_bytes(*font.get(at..)?.first_chunk()?));
    let table = (12_usize..)
        .step_by(16)
        .take(short(4)?.into())
        .find(|at| long(*at) == Some(u32::from_be_bytes(*b"cmap")))?;
    let (cmap, length) = (long(table + 8)? as usize, long(table + 12)? as usize);
    // Of Windows (3), all of Unicode (10): of the format 12, ranges of characters whose glyphs follow each other.
    let record = (4_usize..)
        .step_by(8)
        .take(short(cmap + 2)?.into())
        .find(|at| long(cmap + at) == Some((3 << 16) | 10))?;
    let subtable = cmap + long(cmap + record + 4)? as usize;
    if short(subtable)? != 12 {
        return None;
    }
    let mut ranges = (subtable + 16..)
        .step_by(12)
        .take(long(subtable + 12)? as usize)
        .map(|at| Some([long(at)?, long(at + 4)?, long(at + 8)?]))
        .collect::<Option<Vec<_>>>()?;
    let glyph = |character: char| {
        let code = u32::from(character);
        let [first, _, glyph] = ranges
            .iter()
            .find(|[first, last, _]| (*first..=*last).contains(&code))?;
        Some(glyph + (code - first))
    };
    let (square, nothing) = (glyph('□')?, glyph('\u{200b}')?);
    // Japanese is written with ≒, which the app's font has not, for ≈.
    let about = glyph('≈').filter(|_| glyph('≒').is_none());
    ranges.extend(about.map(|glyph| [u32::from('≒'), u32::from('≒'), glyph]));
    ranges.sort_unstable();
    // From `from` to `to`, of which the font has none.
    let fill = |all: &mut Vec<[u32; 3]>, mut from: u32, to: u32| {
        while from <= to {
            let (end, glyph) = match UNSEEN.iter().find(|(_, last)| from <= *last) {
                Some((first, last)) if *first <= from => (*last, nothing),
                Some((first, _)) => (first - 1, square),
                None => (to, square),
            };
            let end = end.min(to);
            all.push([from, end, glyph]);
            from = end + 1;
        }
    };

    let mut all: Vec<[u32; 3]> = Vec::new();
    let mut next = 0;
    for &[first, last, glyph] in &ranges {
        if next < first {
            fill(&mut all, next, first - 1);
        }
        all.extend((first..=last).map(|code| [code, code, glyph + (code - first)]));
        next = last + 1;
    }
    fill(&mut all, next, char::MAX.into());

    let mut mapped = font.to_vec();
    mapped.resize(font.len().next_multiple_of(4), 0);
    let moved = mapped.len();
    mapped.extend_from_slice(font.get(cmap..cmap + length)?);
    let count = all.len() as u32;
    for number in [13 << 16, 16 + 12 * count, 0, count]
        .into_iter()
        .chain(all.into_iter().flatten())
    {
        mapped.extend(number.to_be_bytes());
    }
    let all_of_it = mapped.len() - moved;
    for (at, number) in [
        (table + 8, moved),
        (table + 12, all_of_it),
        (moved + record + 4, length),
    ] {
        mapped[at..at + 4].copy_from_slice(&(number as u32).to_be_bytes());
    }
    Some(mapped)
}
