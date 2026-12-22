// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Reads a font (ttf, otf, woff2) into what it says of itself and a specimen: its characters as outlines, which the
//! window draws as shapes (`font_pane.rs`). The font itself is not given to gpui, which cannot take one back: one of
//! the same name as a font of the app would then be used for the app's own text.

use std::collections::{HashMap, HashSet};

use harfrust::{Direction, ShapeOptions, Shaper, ShaperData, UnicodeBuffer};
use icu_segmenter::LineSegmenter;
use icu_segmenter::options::LineBreakOptions;
use serde::{Deserialize, Serialize};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::string::StringId;
use skrifa::{FontRef, GlyphId, MetadataProvider, OutlineGlyphCollection, Tag};

use super::super::theme::clip;
use super::formats::Contents;

#[cfg(test)]
mod tests;

const BROKEN: &str = "ファイルを開けませんでした。壊れているか、フォントのファイルではありません。";
const ONLY_IMAGES: &str = "字の形が画像で入っているフォントは、表示できません。";
const TOO_DETAILED: &str = "字の形が細かすぎるので、表示できません。";

/// The most lines and curves of a specimen, which are drawn each time the window is.
const MAX_SEGMENTS: usize = 200_000;
/// The longest that is shown of what a font says of itself: its license can be the whole text of one.
const MAX_SAID: usize = 300;

/// The characters of the specimen, by kind: a font that has none of a kind is said to have none.
const KINDS: [(&str, &[&str]); 4] = [
    ("英字", &["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz"]),
    ("数字", &["0123456789"]),
    (
        "ひらがな",
        &["あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん"],
    ),
    ("漢字", &["春夏秋冬東西南北永国愛書体鷹鬱"]),
];
/// How many of its own characters a font shows that has none of any kind, as one of icons.
const OTHERS: usize = 60;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Font {
    pub(super) name: String,
    pub(super) weight: String,
    /// `None` when the font does not say.
    pub(super) maker: Option<String>,
    pub(super) license: Option<String>,
    pub(super) specimen: Specimen,
}

/// Lines of text set in the font, in its own units: `units` to the size it is drawn at, up from the baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Specimen {
    pub(super) units: f32,
    pub(super) ascent: f32,
    pub(super) descent: f32,
    /// The outline of each glyph, once.
    pub(super) outlines: Vec<Vec<Segment>>,
    pub(super) lines: Vec<Line>,
    /// The kinds of characters it has none of.
    pub(super) absent: Vec<String>,
    /// Whether some of its characters have colors or are images, which are not drawn.
    pub(super) colored: bool,
}

/// A line of text, its glyphs in the order they are read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Line {
    /// Whether it is read from right to left.
    pub(super) rtl: bool,
    pub(super) glyphs: Vec<Glyph>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Glyph {
    /// Which of [`Specimen::outlines`] it is; `None` for a character the font lacks.
    pub(super) outline: Option<usize>,
    pub(super) advance: i32,
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) wrap: Wrap,
}

/// Whether a line may go on in the next row before a glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Wrap {
    /// It is drawn with the glyph before it as one character.
    Never,
    /// Only when the row has no better place.
    Tight,
    /// Between two words, or two characters of a script written without spaces.
    Free,
}

/// A part of an outline: to where it goes, after the points that bend it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) enum Segment {
    Move([f32; 2]),
    Line([f32; 2]),
    Quad([f32; 2], [f32; 2]),
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

/// Reads the font in `bytes`, whose last `typed` bytes are the text typed for its specimen, if there is one.
pub(super) fn read(mut bytes: Vec<u8>, typed: usize) -> Contents {
    let typed = bytes.split_off(bytes.len().saturating_sub(typed));
    if bytes.starts_with(b"wOF2") {
        bytes = match wuff::decompress_woff2(&bytes) {
            Ok(font) => font,
            Err(_) => return Contents::Refused(BROKEN.into()),
        };
    }
    match font(&bytes, &String::from_utf8_lossy(&typed)) {
        Ok(font) => Contents::Font(Box::new(font)),
        Err(why) => Contents::Refused(why.into()),
    }
}

fn font(bytes: &[u8], typed: &str) -> Result<Font, &'static str> {
    let font = FontRef::from_index(bytes, 0).map_err(|_| BROKEN)?;
    if font.outline_glyphs().format().is_none() {
        let images = [b"CBDT", b"EBDT", b"SVG ", b"sbix"]
            .iter()
            .any(|tag| font.table_data(Tag::new(tag)).is_some());
        return Err(if images { ONLY_IMAGES } else { BROKEN });
    }
    let names = [full_name(&font, in_japanese), full_name(&font, in_english)];
    let name = match &names {
        [Some(name), Some(english)] if name != english => format!("{name}（{english}）"),
        [Some(name), _] | [None, Some(name)] => name.clone(),
        [None, None] => "名前の記載なし".into(),
    };
    let mut makers: Vec<String> = [StringId::DESIGNER, StringId::MANUFACTURER]
        .into_iter()
        .filter_map(|id| says(&font, id))
        .collect();
    makers.dedup();
    let maker = if makers.is_empty() {
        says(&font, StringId::COPYRIGHT_NOTICE)
    } else {
        Some(makers.join("・"))
    };
    let license = match (
        says(&font, StringId::LICENSE_DESCRIPTION),
        says(&font, StringId::LICENSE_URL),
    ) {
        (Some(license), Some(url)) if !license.contains(url.as_str()) => Some(format!("{license} {url}")),
        (license, url) => license.or(url),
    };
    Ok(Font {
        name,
        weight: weight(&font),
        maker,
        license,
        specimen: specimen(&font, &names, typed)?,
    })
}

type Says = fn(&FontRef<'_>, StringId) -> Option<String>;

fn in_japanese(font: &FontRef<'_>, id: StringId) -> Option<String> {
    font.localized_strings(id)
        .filter(|text| {
            text.language()
                .is_some_and(|language| language == "ja" || language.starts_with("ja-"))
        })
        // The first may be one for the Mac, in Shift_JIS, which skrifa reads as nothing.
        .find_map(|text| tidy(&text.to_string()))
}

/// In English, or in what it says it in.
fn in_english(font: &FontRef<'_>, id: StringId) -> Option<String> {
    font.localized_strings(id)
        .english_or_first()
        .and_then(|text| tidy(&text.to_string()))
}

fn says(font: &FontRef<'_>, id: StringId) -> Option<String> {
    in_japanese(font, id).or_else(|| in_english(font, id))
}

fn full_name(font: &FontRef<'_>, says: Says) -> Option<String> {
    says(font, StringId::FULL_NAME).or_else(|| says(font, StringId::FAMILY_NAME))
}

/// `text` on one line, as much of it as is shown.
fn tidy(text: &str) -> Option<String> {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    (!words.is_empty()).then(|| clip(&words.join(" "), MAX_SAID))
}

fn weight(font: &FontRef<'_>) -> String {
    if let Some(axis) = font.axes().get_by_tag(Tag::new(b"wght")) {
        let (min, max, shown) = (axis.min_value(), axis.max_value(), axis.default_value());
        return format!("{min}〜{max}（見本は {shown}）");
    }
    let weight = font.attributes().weight.value();
    let style = says(font, StringId::TYPOGRAPHIC_SUBFAMILY_NAME).or_else(|| says(font, StringId::SUBFAMILY_NAME));
    match style {
        Some(style) => format!("{style}（{weight}）"),
        None => weight.to_string(),
    }
}

/// `typed` in the font; without it, the first of `names` that the font has the characters of, and those of [`KINDS`].
fn specimen(font: &FontRef<'_>, names: &[Option<String>], typed: &str) -> Result<Specimen, &'static str> {
    let metrics = font.metrics(Size::unscaled(), LocationRef::default());
    if metrics.units_per_em == 0 {
        return Err(BROKEN);
    }
    let units = f32::from(metrics.units_per_em);
    let data = ShaperData::new(font);
    let mut setter = Setter {
        font,
        glyphs: font.outline_glyphs(),
        shaper: data.shaper(font).build(),
        units: i32::from(metrics.units_per_em),
        outlines: Vec::new(),
        known: HashMap::new(),
        segments: 0,
        colored: false,
    };
    let mut lines = Vec::new();
    let mut absent = Vec::new();
    if typed.is_empty() {
        for name in names.iter().flatten() {
            let line = setter.line(name)?;
            if line.glyphs.iter().all(|glyph| glyph.outline.is_some()) {
                lines.push(line);
                break;
            }
        }
        for (kind, texts) in KINDS {
            let of_kind = (texts.iter())
                .map(|text| setter.line(text))
                .collect::<Result<Vec<Line>, _>>()?;
            if of_kind
                .iter()
                .flat_map(|line| &line.glyphs)
                .all(|glyph| glyph.outline.is_none())
            {
                absent.push(kind.to_owned());
            } else {
                lines.extend(of_kind);
            }
        }
        if absent.len() == KINDS.len() {
            let others: String = (font.charmap().mappings())
                .filter_map(|(code, _)| char::from_u32(code))
                .filter(|c| !c.is_control() && !c.is_whitespace())
                .take(OTHERS)
                .collect();
            if !others.is_empty() {
                lines.push(setter.line(&others)?);
            }
        }
    } else {
        lines.push(setter.line(typed)?);
    }
    Ok(Specimen {
        units,
        // Kept to what a font is likely to have, for one that says nothing or something else.
        ascent: metrics.ascent.clamp(units * 0.8, units * 1.5),
        descent: (-metrics.descent).clamp(units * 0.2, units),
        outlines: setter.outlines,
        lines,
        absent,
        colored: setter.colored,
    })
}

/// Sets text in a font.
struct Setter<'a> {
    font: &'a FontRef<'a>,
    glyphs: OutlineGlyphCollection<'a>,
    shaper: Shaper<'a>,
    units: i32,
    outlines: Vec<Vec<Segment>>,
    /// Where in `outlines` a glyph is.
    known: HashMap<u32, usize>,
    segments: usize,
    colored: bool,
}

impl Setter<'_> {
    fn line(&mut self, text: &str) -> Result<Line, &'static str> {
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        let rtl = buffer.direction() == Direction::RightToLeft;
        let set = self.shaper.shape(buffer, ShapeOptions::new());
        let breaks: HashSet<usize> = LineSegmenter::new_dictionary(LineBreakOptions::default())
            .segment_str(text)
            .collect();
        let mut glyphs = Vec::with_capacity(set.len());
        let mut before = None;
        for i in 0..set.len() {
            // They are set from left to right, whichever way they are read.
            let i = if rtl { set.len() - 1 - i } else { i };
            let (info, position) = (set.glyph_infos()[i], set.glyph_positions()[i]);
            let cluster = info.cluster as usize;
            let wrap = if before.replace(cluster) == Some(cluster) {
                Wrap::Never
            } else if breaks.contains(&cluster) {
                Wrap::Free
            } else {
                Wrap::Tight
            };
            // The glyph 0 stands for every character the font lacks, and can be drawn as anything, or nothing.
            let (outline, advance) = match info.glyph_id {
                0 => (None, position.x_advance.max(self.units / 2)),
                glyph => (Some(self.outline(glyph)?), position.x_advance),
            };
            glyphs.push(Glyph {
                outline,
                advance,
                x: position.x_offset,
                y: position.y_offset,
                wrap,
            });
        }
        Ok(Line { rtl, glyphs })
    }

    /// Where in `outlines` the outline of `glyph` is.
    fn outline(&mut self, glyph: u32) -> Result<usize, &'static str> {
        if let Some(&known) = self.known.get(&glyph) {
            return Ok(known);
        }
        let id = GlyphId::new(glyph);
        let mut pen = Pen::default();
        self.glyphs
            .get(id)
            .ok_or(BROKEN)?
            .draw(
                DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                &mut pen,
            )
            .map_err(|_| BROKEN)?;
        self.segments += pen.0.len();
        if self.segments > MAX_SEGMENTS {
            return Err(TOO_DETAILED);
        }
        let is_image = || {
            self.font
                .bitmap_strikes()
                .glyph_for_size(Size::unscaled(), id)
                .is_some()
        };
        self.colored |= self.font.color_glyphs().get(id).is_some() || (pen.0.is_empty() && is_image());
        self.outlines.push(pen.0);
        self.known.insert(glyph, self.outlines.len() - 1);
        Ok(self.outlines.len() - 1)
    }
}

#[derive(Default)]
struct Pen(Vec<Segment>);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push(Segment::Move([x, y]));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.push(Segment::Line([x, y]));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.push(Segment::Quad([cx0, cy0], [x, y]));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.push(Segment::Cubic([cx0, cy0], [cx1, cy1], [x, y]));
    }

    fn close(&mut self) {
        self.0.push(Segment::Close);
    }
}
