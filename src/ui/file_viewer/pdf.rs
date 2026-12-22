// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of a PDF, drawn with hayro, in the process that reads the file (`pages.rs`).

use std::sync::Arc;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_interpret::font::{FallbackFontQuery, FontData, FontQuery};
use hayro::hayro_interpret::util::TransformExt;
use hayro::hayro_syntax::page::Page;
use hayro::hayro_syntax::{DecryptionError, LoadPdfError, Pdf};
use hayro::kurbo::Affine;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::vello_cpu::{Pixmap, RasterizerSettings, RenderContext, Resources, TargetInit};
use hayro::{RenderCache, RenderSettings, render_into};

use super::super::fonts::GEN_INTERFACE_JP_FILES;
use super::pages::{MAX_SIDE, PageSize, Part};

const BROKEN: &str = "ファイルを開けませんでした。PDF として読めません。壊れている可能性があります。";
pub(super) const LOCKED: &str = "パスワードが付いているので、開けません。";
const UNKNOWN_LOCK: &str = "この PDF の暗号化の方式には対応していないので、開けません。";

/// The longest side of a page, in points: 200 inches, the most Acrobat gives one.
const MAX_POINTS: f32 = 14_400.;

/// The PDF `bytes` are, or why it cannot be opened.
pub(super) fn open(bytes: Vec<u8>) -> Result<Pdf, String> {
    let why = match Pdf::new(bytes) {
        Ok(pdf) if !pdf.pages().is_empty() => return Ok(pdf),
        Ok(_) | Err(LoadPdfError::Invalid) => BROKEN,
        Err(LoadPdfError::Decryption(DecryptionError::PasswordProtected)) => LOCKED,
        Err(LoadPdfError::Decryption(_)) => UNKNOWN_LOCK,
    };
    Err(why.to_owned())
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
                width: side(width),
                height: side(height),
            }
        })
        .collect()
}

/// Draws the pages of a PDF, keeping its fonts and pictures from one to the next.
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
                * Affine::scale(f64::from(part.scale))
                * page.initial_transform(true).to_kurbo();
            let settings = RenderSettings::default();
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
/// own ([`super::super::fonts`]), the same on every OS: a Mincho as a Gothic too, and no Hangul. Any other is drawn in
/// the closest of the 14 fonts every PDF reader has, which hayro brings.
fn stand_in(font: &FallbackFontQuery) -> (FontData, u32) {
    if font.character_collection.is_none() {
        return font.pick_standard_font().get_font_data();
    }
    let [regular, _, semibold] = GEN_INTERFACE_JP_FILES;
    (Arc::new(if font.is_bold { semibold } else { regular }), 0)
}
