// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a window draws in words, for the tests.

use gpui::{Bounds, Pixels};

/// The test platform's text system, which writes down each line it is asked to lay out, and in which size: what the
/// window draws. It also counts the times it is given fonts.
#[derive(Default)]
pub struct Written(std::sync::Mutex<Vec<(String, Pixels)>>, std::sync::atomic::AtomicUsize);

impl Written {
    /// Each line laid out so far, and its size.
    pub fn lines(&self) -> Vec<(String, Pixels)> {
        self.0.lock().expect("not poisoned").clone()
    }

    /// Whether a line of `text` was drawn cut short, with 「…」 at its end.
    pub fn cut(&self, text: &str) -> bool {
        let lines = self.0.lock().expect("not poisoned");
        lines
            .iter()
            .filter_map(|(line, _)| line.strip_suffix('…'))
            .any(|kept| !kept.is_empty() && text.contains(kept))
    }

    /// Whether `text` was drawn, as a line or as lines cut where it wraps.
    pub fn drew(&self, text: &str) -> bool {
        (self.0.lock().expect("not poisoned").iter()).any(|(line, _)| line == text)
    }

    /// The sizes the line `text` was drawn in, in px.
    pub fn sizes(&self, text: &str) -> Vec<f32> {
        let lines = self.0.lock().expect("not poisoned");
        let drawn = lines.iter().filter(|(line, _)| line == text);
        let mut sizes: Vec<f32> = drawn.map(|(_, size)| f32::from(*size)).collect();
        sizes.dedup();
        sizes
    }

    /// Whether a line with `part` in it was drawn.
    pub fn says(&self, part: &str) -> bool {
        (self.0.lock().expect("not poisoned").iter()).any(|(line, _)| line.contains(part))
    }

    /// How many times it was given fonts.
    pub fn fonts_added(&self) -> usize {
        self.1.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Forgets what was drawn so far.
    pub fn clear(&self) {
        self.0.lock().expect("not poisoned").clear();
    }
}

impl gpui::PlatformTextSystem for Written {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui::Result<()> {
        self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        gpui::NoopTextSystem.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        gpui::NoopTextSystem.all_font_names()
    }

    fn font_id(&self, descriptor: &gpui::Font) -> gpui::Result<gpui::FontId> {
        gpui::NoopTextSystem.font_id(descriptor)
    }

    fn font_metrics(&self, font_id: gpui::FontId) -> gpui::FontMetrics {
        gpui::NoopTextSystem.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: gpui::FontId, glyph_id: gpui::GlyphId) -> gpui::Result<Bounds<f32>> {
        gpui::NoopTextSystem.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: gpui::FontId, glyph_id: gpui::GlyphId) -> gpui::Result<gpui::Size<f32>> {
        gpui::NoopTextSystem.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: gpui::FontId, ch: char) -> Option<gpui::GlyphId> {
        gpui::NoopTextSystem.glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(&self, params: &gpui::RenderGlyphParams) -> gpui::Result<Bounds<gpui::DevicePixels>> {
        gpui::NoopTextSystem.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &gpui::RenderGlyphParams,
        raster_bounds: Bounds<gpui::DevicePixels>,
    ) -> gpui::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        gpui::NoopTextSystem.rasterize_glyph(params, raster_bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[gpui::FontRun]) -> gpui::LineLayout {
        (self.0.lock().expect("not poisoned")).push((text.to_owned(), font_size));
        as_shown(text, gpui::NoopTextSystem.layout_line(text, font_size, runs))
    }

    fn recommended_rendering_mode(&self, font_id: gpui::FontId, font_size: Pixels) -> gpui::TextRenderingMode {
        gpui::NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }
}

/// `layout`, the letters of `text` in its order, in the order a platform shows them: those read from right to left
/// that way, and the pieces of the line from the side its first letter is read from.
fn as_shown(text: &str, mut layout: gpui::LineLayout) -> gpui::LineLayout {
    use gpui::LayoutDirection::{self, LeftToRight, RightToLeft};
    let line = LayoutDirection::of_text(text).unwrap_or_default();
    let read = |c: char| match LayoutDirection::of_text(c.encode_utf8(&mut [0; 4])) {
        None if c.is_ascii_digit() => LeftToRight,
        read => read.unwrap_or(line),
    };
    let runs = layout
        .runs
        .iter_mut()
        .filter(|_| text.chars().any(|c| read(c) == RightToLeft));
    for run in runs {
        let mut at = Pixels::ZERO;
        let glyphs = std::mem::take(&mut run.glyphs).into_vec();
        let ends = glyphs
            .iter()
            .skip(1)
            .map(|glyph| glyph.position.x)
            .chain([layout.width]);
        let widths: Vec<_> = glyphs
            .iter()
            .zip(ends)
            .map(|(glyph, end)| end - glyph.position.x)
            .collect();
        let mut letters: Vec<_> = glyphs.into_iter().zip(widths).collect();
        let direction =
            |(glyph, _): &(gpui::ShapedGlyph, Pixels)| read(text[glyph.index..].chars().next().expect("a letter"));
        if line == RightToLeft {
            letters.reverse();
        }
        // The pieces read the other way than the line.
        for piece in letters.chunk_by_mut(|a, b| direction(a) == direction(b)) {
            if direction(&piece[0]) != line {
                piece.reverse();
            }
        }
        run.glyphs = letters
            .into_iter()
            .map(|(mut glyph, width)| {
                glyph.position.x = at;
                at += width;
                glyph
            })
            .collect();
    }
    layout
}
