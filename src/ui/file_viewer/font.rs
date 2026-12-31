// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Reads a font (ttf, otf, woff2) into what it says of itself and a specimen: its characters as outlines, which the
//! window draws as shapes (`font_pane.rs`). The font itself is not given to gpui, which cannot take one back: one of
//! the same name as a font of the app would then be used for the app's own text.

use std::collections::{HashMap, HashSet};
use std::mem;
use std::ops::Range;

use gasho_gpui::i18n;
use harfrust::{Direction, Script, ShapeOptions, Shaper, ShaperData, UnicodeBuffer, script};
use icu_segmenter::LineSegmenter;
use icu_segmenter::options::LineBreakOptions;
use serde::{Deserialize, Serialize};
use skrifa::bitmap::{BitmapData, BitmapGlyph};
use skrifa::charmap::Charmap;
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::string::{LocalizedString, StringId};
use skrifa::{FontRef, GlyphId, MetadataProvider, OutlineGlyphCollection, Tag};
use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};

use super::super::theme::clip;
use super::formats::Contents;

#[cfg(test)]
mod tests;

/// The ids of why a font is not shown.
const BROKEN: &str = "viewer-font-broken";
const ONLY_IMAGES: &str = "viewer-font-only-images";
const TOO_DETAILED: &str = "viewer-font-too-detailed";
const TOO_LONG: &str = "viewer-font-text-too-long";

/// The most lines and curves of a specimen, those of each character as many times as it is in it: they are drawn each
/// time the window is.
const MAX_SEGMENTS: usize = 200_000;
/// The farthest a character is given room for past its place, to the size: a broken font can draw it anywhere.
const MAX_REACH: f32 = 3.;
/// The longest that is shown of what a font says of itself: its license can be the whole text of one.
const MAX_SAID: usize = 300;

/// Characters of the specimen.
struct Kind {
    /// The id of what it is called.
    name: &'static str,
    /// Those shown of a font that has half of them.
    sample: &'static [&'static str],
    /// Whether a character is of the kind: the first of these that another font has are shown, as of one of the parts a
    /// font of the web comes in. A font that has none is said to have none.
    holds: fn(char) -> bool,
}

const DIGITS: &str = "viewer-font-digits";
const KINDS: [Kind; 4] = [
    Kind {
        name: "viewer-font-letters",
        sample: &["ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz"],
        holds: |c| c.is_ascii_alphabetic(),
    },
    Kind {
        name: DIGITS,
        sample: &["0123456789"],
        holds: |c| c.is_ascii_digit(),
    },
    Kind {
        name: "viewer-font-hiragana",
        // あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん
        sample: &[
            "\u{3042}\u{3044}\u{3046}\u{3048}\u{304a}\u{304b}\u{304d}\u{304f}\u{3051}\
              \u{3053}\u{3055}\u{3057}\u{3059}\u{305b}\u{305d}\u{305f}\u{3061}\u{3064}\
              \u{3066}\u{3068}\u{306a}\u{306b}\u{306c}\u{306d}\u{306e}\u{306f}\u{3072}\
              \u{3075}\u{3078}\u{307b}\u{307e}\u{307f}\u{3080}\u{3081}\u{3082}\u{3084}\
              \u{3086}\u{3088}\u{3089}\u{308a}\u{308b}\u{308c}\u{308d}\u{308f}\u{3092}\
              \u{3093}",
        ],
        holds: |c| matches!(c, '\u{3041}'..='\u{3096}'),
    },
    Kind {
        name: "viewer-font-kanji",
        // 春夏秋冬東西南北永国愛書体鷹鬱
        sample: &[
            "\u{6625}\u{590f}\u{79cb}\u{51ac}\u{6771}\u{897f}\u{5357}\u{5317}\u{6c38}\
              \u{56fd}\u{611b}\u{66f8}\u{4f53}\u{9df9}\u{9b31}",
        ],
        // Not U+F900 on, which other fonts have icons at, nor 々 and 〇, which fonts of kana alone have.
        holds: |c| matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{20000}'..='\u{3FFFF}'),
    },
];
/// How many characters of a kind a font shows that has few of its sample.
const OF_KIND: usize = 30;
/// Fewer characters of a kind than these are not what the font is for: a part of one split for the web has an A of its
/// own beside those of another script.
const FEW: usize = 10;
/// How many others a font shows that has few letters of every kind, or that is one of icons.
const OTHERS: usize = 60;
/// How many characters of a font are looked at for either: it can have every one there is, all of no shape.
const LOOKED_AT: usize = 5_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Font {
    /// In Japanese or, of a font that has none, in English.
    name: Option<String>,
    /// In English, when `name` is another.
    english: Option<String>,
    weight: Weight,
    /// Who made it, at most two: none when the font does not say.
    makers: Vec<String>,
    pub(super) license: Option<String>,
    pub(super) specimen: Specimen,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Weight {
    /// It can be given any between two, and is shown in the third.
    Between([f32; 3]),
    /// What the font calls it, and the number.
    Of(Option<String>, f32),
}

/// What the window says of a font, in the language it is in.
impl Font {
    pub(super) fn name(&self) -> String {
        match (&self.name, &self.english) {
            (Some(name), Some(english)) => i18n::text_with(
                "viewer-font-name",
                [("name", name.as_str().into()), ("english", english.as_str().into())],
            ),
            (Some(name), None) => name.clone(),
            (None, _) => i18n::text("viewer-font-no-name").into_owned(),
        }
    }

    pub(super) fn weight(&self) -> String {
        match &self.weight {
            Weight::Between(weights) => {
                let [min, max, shown] = weights.map(|weight| weight.to_string().into());
                i18n::text_with("viewer-font-weights", [("min", min), ("max", max), ("shown", shown)])
            }
            Weight::Of(Some(style), weight) => i18n::text_with(
                "viewer-font-style",
                [("style", style.as_str().into()), ("weight", weight.to_string().into())],
            ),
            Weight::Of(None, weight) => weight.to_string(),
        }
    }

    /// `None` when the font does not say.
    pub(super) fn maker(&self) -> Option<String> {
        match self.makers.as_slice() {
            [designer, manufacturer] => Some(i18n::text_with(
                "viewer-font-makers",
                [
                    ("designer", designer.as_str().into()),
                    ("manufacturer", manufacturer.as_str().into()),
                ],
            )),
            makers => makers.first().cloned(),
        }
    }
}

/// Lines of text set in the font, in its own units: `units` to the size it is drawn at, up from the baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Specimen {
    pub(super) units: f32,
    pub(super) ascent: f32,
    pub(super) descent: f32,
    /// How far its characters are drawn before their places, and past the ends of those.
    pub(super) reach: [f32; 2],
    /// The outline of each glyph, once: nothing of a glyph of no shape, as a space.
    pub(super) outlines: Vec<Vec<Segment>>,
    pub(super) lines: Vec<Line>,
    /// The ids of the kinds of characters it has none of.
    pub(super) absent: Vec<String>,
    /// Whether some of its characters have colors or are images, which are not drawn.
    pub(super) colored: bool,
}

/// A line of text, its glyphs in the order they are read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Line {
    /// Whether it starts at the right, as what is read from right to left does.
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
    /// How deep it is in parts read the other way (UAX #9): even from left to right, odd from right to left.
    pub(super) level: u8,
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
        let images = [b"CBDT", b"EBDT", b"SVG ", b"bdat", b"sbix"]
            .iter()
            .any(|tag| font.table_data(Tag::new(tag)).is_some());
        return Err(if images { ONLY_IMAGES } else { BROKEN });
    }
    let names = [full_name(&font, in_japanese), full_name(&font, in_english)];
    let (name, english) = match names.clone() {
        [Some(name), english] => {
            let english = english.filter(|english| *english != name);
            (Some(name), english)
        }
        [None, english] => (english, None),
    };
    let mut makers: Vec<String> = [StringId::DESIGNER, StringId::MANUFACTURER]
        .into_iter()
        .filter_map(|id| says(&font, id))
        .collect();
    makers.dedup();
    if makers.is_empty() {
        makers.extend(says(&font, StringId::COPYRIGHT_NOTICE));
    }
    let license = match (
        says(&font, StringId::LICENSE_DESCRIPTION),
        says(&font, StringId::LICENSE_URL),
    ) {
        (Some(license), Some(url)) if !license.contains(url.as_str()) => Some(format!("{license} {url}")),
        (license, url) => license.or(url),
    };
    Ok(Font {
        name,
        english,
        weight: weight(&font),
        makers,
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

/// In English, or in what it says it in that can be read.
fn in_english(font: &FontRef<'_>, id: StringId) -> Option<String> {
    let read = |text: LocalizedString<'_>| tidy(&text.to_string());
    (font.localized_strings(id).english_or_first())
        .and_then(read)
        .or_else(|| font.localized_strings(id).find_map(read))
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

fn weight(font: &FontRef<'_>) -> Weight {
    if let Some(axis) = font.axes().get_by_tag(Tag::new(b"wght")) {
        let weights = [axis.min_value(), axis.max_value(), axis.default_value()];
        return Weight::Between(weights.map(|weight| (weight * 100.).round() / 100.));
    }
    let weight = font.attributes().weight.value();
    let style = says(font, StringId::TYPOGRAPHIC_SUBFAMILY_NAME).or_else(|| says(font, StringId::SUBFAMILY_NAME));
    Weight::Of(style, weight)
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
        charmap: font.charmap(),
        shaper: data.shaper(font).build(),
        stray: GlyphId::NOTDEF,
        units: i32::from(metrics.units_per_em),
        outlines: Vec::new(),
        known: HashMap::new(),
        segments: 0,
        colored: false,
    };
    if !setter.charmap.has_map() {
        setter.stray = setter.alone(char::MAX);
    }
    let mut lines = Vec::new();
    let mut absent: Vec<String> = Vec::new();
    if typed.is_empty() {
        for name in names.iter().flatten() {
            let line = setter.line(name)?;
            let drawn = name.chars().any(|c| setter.has(c));
            if drawn && line.glyphs.iter().all(|glyph| glyph.outline.is_some()) {
                lines.push(line);
                break;
            }
        }
        let mut has_few = true;
        for kind in &KINDS {
            let sample = || kind.sample.iter().flat_map(|text| text.chars());
            let has = sample().filter(|&c| setter.has(c)).count();
            let of_kind = if has * 2 < sample().count() {
                setter.some(OF_KIND, kind.holds)
            } else {
                String::new()
            };
            has_few &= kind.name == DIGITS || has.max(of_kind.chars().count()) < FEW;
            if !of_kind.is_empty() {
                lines.push(setter.line(&of_kind)?);
            } else if has > 0 {
                for text in kind.sample {
                    lines.push(setter.line(text)?);
                }
            } else {
                absent.push(kind.name.into());
            }
        }
        let icons = (setter.charmap.mappings()).filter(|&(code, _)| is_private(code));
        let others = if icons.count() * 2 > setter.charmap.mappings().count() {
            [setter.some(OTHERS, |c| is_private(c.into())), String::new()]
        } else if has_few {
            // Those that go on another character are drawn over each other without one.
            let is_other = |c: char| {
                !(c.is_control()
                    || c.is_whitespace()
                    || bidi_class(c) == BidiClass::NSM
                    || KINDS.iter().any(|kind| (kind.holds)(c)))
            };
            let letters = setter.some(OTHERS, |c| c.is_alphabetic() && is_other(c));
            let signs = setter.some(OTHERS - letters.chars().count(), |c| !c.is_alphabetic() && is_other(c));
            [letters, signs]
        } else {
            [String::new(), String::new()]
        };
        for others in others.iter().filter(|others| !others.is_empty()) {
            lines.push(setter.line(others)?);
        }
    } else {
        let line = setter.line(typed);
        lines.push(line.map_err(|why| if why == TOO_DETAILED { TOO_LONG } else { why })?);
    }
    let reach = Reach::of(&setter.outlines, &lines);
    let room = |reach: f32| reach.min(units * MAX_REACH);
    Ok(Specimen {
        units,
        // Kept to what a font is likely to have, for one that says nothing or something else, and to what is drawn.
        ascent: metrics.ascent.clamp(units * 0.8, units * 1.5).max(room(reach.up)),
        descent: (-metrics.descent).clamp(units * 0.2, units).max(room(reach.down)),
        reach: [room(reach.before), room(reach.after)],
        outlines: setter.outlines,
        lines,
        absent,
        colored: setter.colored,
    })
}

/// Whether the character `code` is of a private use area, where a font has its icons.
fn is_private(code: u32) -> bool {
    matches!(code, 0xE000..=0xF8FF | 0xF0000..=0x10FFFF)
}

/// Whether an image shows anything: a font can have one of nothing for a space.
fn is_seen(image: &BitmapGlyph<'_>) -> bool {
    let blank = matches!(&image.data, BitmapData::Mask(mask) if mask.data.iter().all(|&dots| dots == 0));
    !blank && image.width > 0 && image.height > 0
}

/// How far characters are drawn over and under the baseline, before their places and past the ends of those.
#[derive(Default)]
struct Reach {
    up: f32,
    down: f32,
    before: f32,
    after: f32,
}

impl Reach {
    fn of(outlines: &[Vec<Segment>], lines: &[Line]) -> Self {
        // The left, the bottom, the right and the top of each outline.
        let boxes: Vec<Option<[f32; 4]>> = (outlines.iter())
            .map(|outline| {
                let points = outline.iter().flat_map(|segment| match *segment {
                    Segment::Move(to) | Segment::Line(to) => [Some(to), None, None],
                    Segment::Quad(by, to) => [Some(by), Some(to), None],
                    Segment::Cubic(a, b, to) => [Some(a), Some(b), Some(to)],
                    Segment::Close => [None; 3],
                });
                points.flatten().fold(None, |drawn, [x, y]| {
                    let [left, bottom, right, top] = drawn.unwrap_or([x, y, x, y]);
                    Some([left.min(x), bottom.min(y), right.max(x), top.max(y)])
                })
            })
            .collect();
        let mut reach = Self::default();
        let characters = (lines.iter()).flat_map(|line| line.glyphs.chunk_by(|_, next| next.wrap == Wrap::Never));
        for character in characters {
            let mut glyphs: Vec<&Glyph> = character.iter().collect();
            if glyphs[0].level % 2 == 1 {
                glyphs.reverse();
            }
            let end: f32 = glyphs.iter().map(|glyph| glyph.advance as f32).sum();
            let mut at = 0.;
            for glyph in glyphs {
                if let Some([left, bottom, right, top]) = glyph.outline.and_then(|outline| boxes[outline]) {
                    let (x, y) = (at + glyph.x as f32, glyph.y as f32);
                    reach.up = reach.up.max(y + top);
                    reach.down = reach.down.max(-(y + bottom));
                    reach.before = reach.before.max(-(x + left));
                    reach.after = reach.after.max(x + right - end);
                }
                at += glyph.advance as f32;
            }
        }
        reach
    }
}

/// A part of a text that is set by itself: all of it is read the same way and is of one script.
struct Run {
    text: Range<usize>,
    level: Level,
    /// `None` when it is all of characters that every script has, as digits and spaces.
    script: Option<Script>,
}

impl Run {
    /// The runs of `text`, whose bytes are of `levels`.
    fn of(text: &str, levels: &[Level]) -> Vec<Self> {
        let mut runs: Vec<Self> = Vec::new();
        for (at, c) in text.char_indices() {
            let (level, script, end) = (levels[at], script_of(c), at + c.len_utf8());
            match runs.last_mut() {
                Some(run)
                    if run.level == level && (script.is_none() || run.script.is_none() || run.script == script) =>
                {
                    run.text.end = end;
                    run.script = run.script.or(script);
                }
                _ => runs.push(Self {
                    text: at..end,
                    level,
                    script,
                }),
            }
        }
        runs
    }
}

fn script_of(c: char) -> Option<Script> {
    let mut buffer = UnicodeBuffer::new();
    buffer.add(c, 0);
    buffer.guess_segment_properties();
    Some(buffer.script()).filter(|&of| of != script::UNKNOWN)
}

/// Whether `c` is of no shape in any font: a space, a mark that only says how what is beside it is set or read, or what
/// fills the place of a letter of Hangul or of Braille, or of a picture.
fn is_blank(c: char) -> bool {
    use BidiClass::{BN, FSI, LRE, LRI, LRO, NSM, PDF, PDI, RLE, RLI, RLO};
    c.is_whitespace()
        || matches!(
            bidi_class(c),
            BN | NSM | LRE | RLE | LRO | RLO | PDF | LRI | RLI | FSI | PDI
        )
        || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}')
        || matches!(
            c,
            '\u{115f}' | '\u{1160}' | '\u{2800}' | '\u{3164}' | '\u{ffa0}' | '\u{fff9}'..='\u{fffc}'
        )
}

/// Sets text in a font.
struct Setter<'a> {
    font: &'a FontRef<'a>,
    glyphs: OutlineGlyphCollection<'a>,
    charmap: Charmap<'a>,
    shaper: Shaper<'a>,
    /// What a character that is not in ASCII is set as when the font lacks it, beside the glyph 0: one of its own, where
    /// only a table for the old Mac tells its glyphs, as harfrust takes the character for the code 0 there.
    stray: GlyphId,
    units: i32,
    outlines: Vec<Vec<Segment>>,
    /// Where in `outlines` a glyph is.
    known: HashMap<u32, usize>,
    segments: usize,
    colored: bool,
}

impl Setter<'_> {
    /// Whether the font has something to draw `c` as. Its letters can be of no shape, there to choose an icon by its name.
    fn has(&self, c: char) -> bool {
        // skrifa does not read every table that the text is set by.
        let glyph = if self.charmap.has_map() {
            self.charmap.map(c).unwrap_or(GlyphId::NOTDEF)
        } else {
            self.alone(c)
        };
        !self.lacks(c.encode_utf8(&mut [0; 4]), glyph) && self.shows(glyph)
    }

    /// Whether `glyph` is of any shape or color. One that is broken is told as the line is set.
    fn shows(&self, glyph: GlyphId) -> bool {
        (self.draw(glyph)).map_or(true, |(outline, colored)| !outline.is_empty() || colored)
    }

    /// What `c` is set as with nothing beside it.
    fn alone(&self, c: char) -> GlyphId {
        let mut buffer = UnicodeBuffer::new();
        buffer.add(c, 0);
        buffer.guess_segment_properties();
        let set = self.shaper.shape(buffer, ShapeOptions::new());
        (set.glyph_infos().first()).map_or(GlyphId::NOTDEF, |info| GlyphId::new(info.glyph_id))
    }

    /// Whether `glyph`, which `text` is set as, a character with the marks on it, stands for what the font lacks.
    fn lacks(&self, text: &str, glyph: GlyphId) -> bool {
        glyph == GlyphId::NOTDEF || (glyph == self.stray && !text.is_ascii())
    }

    /// The first characters, `most` of them, that `held` holds and that the font has.
    fn some(&self, most: usize, held: impl Fn(char) -> bool) -> String {
        (self.charmap.mappings())
            .filter_map(|(code, _)| char::from_u32(code))
            .filter(|&c| held(c))
            .take(LOOKED_AT)
            .filter(|&c| self.has(c))
            .take(most)
            .collect()
    }

    fn line(&mut self, text: &str) -> Result<Line, &'static str> {
        let read = BidiInfo::new(text, None);
        let breaks: HashSet<usize> = LineSegmenter::new_dictionary(LineBreakOptions::default())
            .segment_str(text)
            .collect();
        let mut glyphs = Vec::with_capacity(text.len());
        for run in Run::of(text, &read.levels) {
            let mut buffer = UnicodeBuffer::new();
            for (at, c) in text[run.text.clone()].char_indices() {
                buffer.add(c, (run.text.start + at) as u32);
            }
            let rtl = run.level.is_rtl();
            buffer.set_direction(if rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            if let Some(script) = run.script {
                buffer.set_script(script);
            }
            let set = self.shaper.shape(buffer, ShapeOptions::new());
            let (infos, positions) = (set.glyph_infos(), set.glyph_positions());
            // They are set from left to right, whichever way they are read.
            let mut order: Vec<usize> = (0..set.len()).collect();
            if rtl {
                order.reverse();
            }
            // The glyphs of one character with the marks on it, or of more that are drawn as one, are of one cluster.
            let mut clusters = order.chunk_by(|&a, &b| infos[a].cluster == infos[b].cluster).peekable();
            // Fonts for code draw signs such as `==` as one: the first are of no shape, the last is drawn over them.
            let mut goes_on = false;
            while let Some(cluster) = clusters.next() {
                let start = infos[cluster[0]].cluster as usize;
                let end = clusters
                    .peek()
                    .map_or(run.text.end, |next| infos[next[0]].cluster as usize);
                let of = text.get(start..end).unwrap_or_default();
                let ids: Vec<GlyphId> = cluster.iter().map(|&i| GlyphId::new(infos[i].glyph_id)).collect();
                let outlines = self.character(of, &ids)?;
                let is_parted = !mem::replace(&mut goes_on, self.is_unseen(of, &outlines, &ids));
                // One character can be set as two glyphs, both of which the font then lacks.
                let mut lacked = 0..of.chars().count();
                for (at, (&i, outline)) in cluster.iter().zip(outlines).enumerate() {
                    if outline.is_none() && lacked.next().is_none() {
                        continue;
                    }
                    let position = positions[i];
                    glyphs.push(Glyph {
                        outline,
                        advance: if outline.is_some() {
                            position.x_advance
                        } else {
                            position.x_advance.max(self.units / 2)
                        },
                        x: position.x_offset,
                        y: position.y_offset,
                        level: run.level.number(),
                        wrap: if at > 0 || !is_parted {
                            Wrap::Never
                        } else if breaks.contains(&start) {
                            Wrap::Free
                        } else {
                            Wrap::Tight
                        },
                    });
                }
            }
        }
        Ok(Line {
            rtl: read.paragraphs.first().is_some_and(|text| text.level.is_rtl()),
            glyphs,
        })
    }

    /// Where in `outlines` each of `glyphs` is, which `text` is set as: a character with the marks on it, or more that are
    /// drawn as one. `None` for what the font lacks.
    fn character(&mut self, text: &str, glyphs: &[GlyphId]) -> Result<Vec<Option<usize>>, &'static str> {
        let mut outlines = Vec::with_capacity(glyphs.len());
        for &glyph in glyphs {
            // What stands for the characters the font lacks can be drawn as anything, or nothing.
            outlines.push(if self.lacks(text, glyph) {
                None
            } else {
                Some(self.outline(glyph.to_u32())?)
            });
        }
        // Some fonts have those they lack as glyphs of no shape. A sign that is drawn with the next can be one too, and
        // has a shape by itself. A character with its marks on can have none where it has.
        if self.is_unseen(text, &outlines, glyphs) && (text.chars().count() > 1 || !text.chars().any(|c| self.has(c))) {
            outlines[0] = None;
        }
        Ok(outlines)
    }

    /// Whether `glyphs`, whose outlines are `outlines`, show nothing of `text`, which is not of spaces and the like.
    fn is_unseen(&self, text: &str, outlines: &[Option<usize>], glyphs: &[GlyphId]) -> bool {
        text.chars().next().is_some_and(|c| !is_blank(c))
            && (outlines.iter()).all(|outline| outline.is_some_and(|at| self.outlines[at].is_empty()))
            && !glyphs.iter().any(|&glyph| self.shows(glyph))
    }

    /// Where in `outlines` the outline of `glyph` is.
    fn outline(&mut self, glyph: u32) -> Result<usize, &'static str> {
        let at = match self.known.get(&glyph) {
            Some(&known) => known,
            None => {
                let (outline, colored) = self.draw(GlyphId::new(glyph))?;
                self.colored |= colored;
                self.outlines.push(outline);
                self.known.insert(glyph, self.outlines.len() - 1);
                self.outlines.len() - 1
            }
        };
        self.segments += self.outlines[at].len();
        if self.segments > MAX_SEGMENTS {
            return Err(TOO_DETAILED);
        }
        Ok(at)
    }

    /// The outline of `glyph`, and whether it has colors or is an image, which its outline does not show.
    fn draw(&self, glyph: GlyphId) -> Result<(Vec<Segment>, bool), &'static str> {
        let mut pen = Pen::default();
        self.glyphs
            .get(glyph)
            .ok_or(BROKEN)?
            .draw(
                DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                &mut pen,
            )
            .map_err(|_| BROKEN)?;
        let mut outline = pen.0;
        // Points alone draw nothing.
        if (outline.iter()).all(|segment| matches!(segment, Segment::Move(_) | Segment::Close)) {
            outline.clear();
        }
        let is_image = || {
            self.font
                .bitmap_strikes()
                .glyph_for_size(Size::unscaled(), glyph)
                .is_some_and(|image| is_seen(&image))
        };
        let in_svg = || {
            let svg = self.font.svg().and_then(|svg| svg.glyph_data(glyph));
            svg.is_ok_and(|drawn| drawn.is_some())
        };
        let colored = self.font.color_glyphs().get(glyph).is_some() || in_svg() || (outline.is_empty() && is_image());
        Ok((outline, colored))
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
