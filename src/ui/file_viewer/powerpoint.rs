// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A PowerPoint file made into a PDF of a page for each slide, which the Viewer shows ([`Reads::Pages`]). rpptx lays a
//! pptx out much as PowerPoint does, but for its pictures (`pictures.rs`) and for what it leaves out (`rewrites.rs` and
//! `texts.rs`). Nothing does that for a ppt, the format of PowerPoint 97 to 2003: the text of each of its slides alone is
//! laid out (`ppt.rs`), by what lays a Word file out.
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

mod backgrounds;
mod charts;
mod colors;
mod diagrams;
mod drawings;
mod equations;
mod letters;
mod metafiles;
mod numbers;
mod objects;
mod paints;
mod pictures;
mod rewrites;
mod shapes;
mod symbols;
mod tables;
#[cfg(test)]
mod tests;
mod texts;
mod xml;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;
use std::sync::Arc;

use oxml_layout::{LayoutResult, PositionedElement};
use roxmltree::{Document, Node};
use rpptx::{OpcPackage, Presentation};
use rpptx_layout::ResolvedSlide;

use self::paints::Paints;
use self::pictures::Pictures;
use self::texts::Texts;
use self::xml::{A, at, is};
use super::super::fonts::GEN_INTERFACE_JP_FILES;
use super::office::LAST_RESORT;
use super::pdf::LOCKED;
use super::{office, ppt, word};

pub(super) const BROKEN: &str = "ファイルを開けませんでした。PowerPoint のファイルとして読めません。壊れているか、別の形式のファイルの可能性があります。";
const EMPTY: &str = "スライドが 1 枚もありません。";

/// The scripts of East Asia other than the Japanese one: how the languages written in it begin, what a theme calls it,
/// and the fonts that draw it on a machine that does not have the theme's.
static SCRIPTS: [(&str, &str, &[&str]); 4] = [
    (
        "ko",
        "Hang",
        &["Malgun Gothic", "Apple SD Gothic Neo", "Noto Sans CJK KR"],
    ),
    ("zh-TW", "Hant", TRADITIONAL),
    ("zh-HK", "Hant", TRADITIONAL),
    (
        "zh",
        "Hans",
        &["Microsoft YaHei", "Hiragino Sans GB", "Noto Sans CJK SC"],
    ),
];
const NONE: &[&str] = &[];
const TRADITIONAL: &[&str] = &["Microsoft JhengHei", "Heiti TC", "Noto Sans CJK TC"];

/// The fonts of a machine that have the symbols of mathematics and the like: that of Windows, those of macOS, and the one
/// that most of Linux has.
const SYMBOLS: [&str; 4] = ["Segoe UI Symbol", "Apple Symbols", "Zapf Dingbats", "DejaVu Sans"];

/// The emoji in outlines, of Noto Emoji (docs/development.md): a machine may have them as pictures alone.
static EMOJI: (&str, &[u8]) = (
    "Noto Emoji",
    include_bytes!("../../../assets/fonts/NotoEmoji-Regular.ttf"),
);

/// The parts a pptx has for the comments of today's PowerPoint: the kind of each, and what the list in it is called.
const COMMENTS: [(&str, &str); 2] = [
    (
        "http://schemas.microsoft.com/office/2018/10/relationships/comments",
        "cmLst",
    ),
    (
        "http://schemas.microsoft.com/office/2018/10/relationships/authors",
        "authorLst",
    ),
];

/// The PDF of a pptx, or why it cannot be opened. The hidden slides are in it too.
pub(super) fn pdf_of_pptx(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    pdf_in(bytes, office::Fonts::of_machine)
}

/// The same, on a machine with the fonts of `machine`.
fn pdf_in(bytes: Vec<u8>, machine: impl FnOnce() -> office::Fonts) -> Result<Vec<u8>, String> {
    if office::is_locked(&bytes) {
        return Err(LOCKED.into());
    }
    let bytes = with_a_far_end(bytes);
    let mut package = OpcPackage::from_reader(Cursor::new(&bytes)).map_err(|_| BROKEN)?;
    // rpptx reads all that the file tells of itself, none of which is drawn, and opens none with a mistake in it.
    let relationships = &mut package.package_rels.items;
    relationships.retain(|its| its.rel_type.ends_with("/officeDocument"));
    empty_comments(&mut package);
    let texts = rewrites::rewrite(&mut package);
    let pictures = Pictures::taken_from(&mut package);
    let mut file = Cursor::new(Vec::new());
    let written = package.write_to_buffer(&mut file).is_ok();
    let changed = written.then(|| Presentation::from_bytes(&with_a_far_end(file.into_inner())));
    let deck = match changed {
        Some(Ok(deck)) => deck,
        // Not every file that can be read can be written: as it is.
        _ => Presentation::from_bytes(&bytes).map_err(|_| BROKEN)?,
    };
    if deck.slides().next().is_none() {
        return Err(EMPTY.into());
    }
    let fonts = fonts(&package.parts, &pictures, &machine());
    drawn(deck, &pictures, &texts, &fonts).map_err(|_| BROKEN.into())
}

/// `file`, a zip, with a comment that is as long as one can be. rpptx looks as far back from the end of a zip as one can go
/// for how many files are in it, and takes the most of what it finds: that of a workbook in it, if that has more.
fn with_a_far_end(mut file: Vec<u8>) -> Vec<u8> {
    /// How long the end of a zip is, with how long its comment is as the last of it.
    const END: usize = 22;
    let end = file.len().checked_sub(END).map(|at| &file[at..]);
    if end.is_some_and(|its| its.starts_with(b"PK\x05\x06") && its.ends_with(&[0; 2])) {
        let length = file.len();
        file[length - 2..].fill(0xFF);
        file.resize(length + usize::from(u16::MAX), 0);
    }
    file
}

/// Leaves nothing in the comments of `package`, which are not drawn. rpptx opens no file with one whose time is told
/// without how far it is from UTC, as PowerPoint tells it.
fn empty_comments(package: &mut OpcPackage) {
    let mut parts = Vec::new();
    for (from, relationships) in &package.part_rels {
        for its in &relationships.items {
            if let Some((_, list)) = COMMENTS.iter().find(|(kind, _)| its.rel_type == *kind) {
                parts.push((OpcPackage::resolve_rel_target(from, &its.target), list));
            }
        }
    }
    for (part, list) in parts {
        if package.contains_part(&part) {
            let empty =
                format!(r#"<p188:{list} xmlns:p188="http://schemas.microsoft.com/office/powerpoint/2018/8/main"/>"#);
            package.set_part(&part, empty.into_bytes());
        }
    }
}

/// The PDF of `deck` with `pictures` and `texts` in `fonts`, the last two of which are the app's own, and rpptx's stand-ins
/// for Office's: not in all those of the machine, which it would keep whole.
fn drawn(
    mut deck: Presentation,
    pictures: &Pictures,
    texts: &Texts,
    fonts: &[(String, Vec<u8>)],
) -> rpptx::Result<Vec<u8>> {
    let fonts: Vec<(&str, &[u8])> = fonts
        .iter()
        .map(|(name, font)| (name.as_str(), font.as_slice()))
        .collect();
    let drawn = |deck: &Presentation, fonts: &[(&str, &[u8])]| -> rpptx::Result<Vec<u8>> {
        let (input, mut layout) = deck.render_deterministic_with_fonts(fonts)?;
        pictures.put_back(&mut layout, fonts);
        put_right(&input.slides, &mut layout, texts);
        Ok(oxml_pdf::render_to_pdf_checked(&layout)?)
    };
    drawn(&deck, &fonts)
        .or_else(|_| {
            // One font kept in the file that cannot be read is enough for that to fail: without those.
            deck.set_embed_true_type_fonts(None)?;
            drawn(&deck, &fonts)
        })
        // So is one of the machine's: in the app's own alone.
        .or_else(|_| drawn(&deck, &fonts[fonts.len() - 2..]))
}

/// Does what rpptx does not for the shapes of `slides` once they are in `layout`.
fn put_right(slides: &[ResolvedSlide], layout: &mut LayoutResult, texts: &Texts) {
    let mut paints = Paints::default();
    for (page, slide) in layout.pages.iter_mut().zip(slides) {
        let page = Arc::make_mut(page);
        // Each shape is one of them, after what is behind the slide.
        let behind = page.elements.len().saturating_sub(slide.shapes.len());
        for (element, shape) in page.elements.iter_mut().skip(behind).zip(&slide.shapes) {
            if let PositionedElement::Group(group) = element {
                shapes::put_right(shape, &mut group.children);
                texts.put_right(shape, group);
                // The others tell what is of the shape by its paths.
                paints.put_right(shape, group);
            }
        }
        paints.put_right_behind(page);
    }
}

/// The PDF of the text of each slide of a ppt, or why it cannot be opened.
pub(super) fn pdf_of_ppt(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    // A pptx, by another name.
    if office::is_locked(&bytes) {
        return Err(LOCKED.into());
    }
    let deck = ppt::read(&bytes)?;
    if deck.slides.is_empty() {
        return Err(EMPTY.into());
    }
    pdf_of_deck(&deck)
}

/// A PDF with a page for each slide of `deck`.
pub(super) fn pdf_of_deck(deck: &ppt::Deck) -> Result<Vec<u8>, String> {
    // How much of its page the text of a slide takes is not known before it is there. One that went on to another page
    // would give the slides after it the wrong numbers: it is made smaller until it does not.
    let mut tenths = vec![10; deck.slides.len()];
    loop {
        let docx = deck.docx(&tenths).map_err(|_| BROKEN)?;
        let made = word::laid_out(&docx, Some(office::own_font(office::OWN))).map_err(|_| BROKEN)?;
        let too_long = made.bookmarks.iter().filter(|slide| slide.end_page > slide.page);
        let too_long = too_long.filter_map(|slide| slide.name.parse().ok());
        let too_long: Vec<usize> = too_long.filter(|at: &usize| tenths[*at] > 1).collect();
        if too_long.is_empty() {
            return Ok(made.pdf);
        }
        for at in too_long {
            tenths[at] -= 3;
        }
    }
}

/// The fonts to draw a pptx of `parts` and `pictures` in, each with a name it is asked for by: those of `machine` that it
/// names, those that have what the app's own does not, and the app's own, for the Japanese whose font the machine does not
/// have.
fn fonts(
    parts: &HashMap<String, Arc<Vec<u8>>>,
    pictures: &Pictures,
    machine: &office::Fonts,
) -> Vec<(String, Vec<u8>)> {
    let mut named = Named::by(parts);
    pictures.said(&mut named.fonts, &mut named.characters);

    // What the app's own font does not have is drawn in the one of this machine's for East Asia that has the most of it,
    // and what that does not have either in the one that has the most of that.
    let of_app = office::drawn_by(GEN_INTERFACE_JP_FILES[0], 0, &named.characters);
    let mut left = &named.characters - &of_app;
    let mut of_text = None;
    let east_asian = SCRIPTS
        .iter()
        .rev()
        .flat_map(|(_, script, fonts)| fonts.iter().map(move |font| (*script, *font)));
    while let Some((script, font, its)) = east_asian
        .clone()
        .map(|(script, font)| (script, font, machine.drawn_by(font, &left)))
        .min_by_key(|(.., its)| Reverse(its.len()))
        .filter(|(.., its)| !its.is_empty())
    {
        if its.iter().any(|character| character.is_alphabetic()) {
            of_text = of_text.or(Some(script));
        }
        named.fonts.insert(font.into());
        left = &left - &its;
    }
    let emoji = office::drawn_by(EMOJI.1, 0, &left);
    let mut left = &left - &emoji;
    left.retain(|its| ('\u{2100}'..='\u{2BFF}').contains(its));
    let symbols = SYMBOLS.into_iter().filter(|font| {
        let its = machine.drawn_by(font, &left);
        left = &left - &its;
        !its.is_empty() && !named.fonts.contains(*font)
    });
    // After the emoji, some of which such a font has too.
    let symbols: Vec<(String, Vec<u8>)> = symbols
        .flat_map(|font| {
            let files = machine.files(font).into_iter();
            files.filter_map(move |(file, index)| {
                Some((font.to_owned(), office::alone(std::fs::read(file).ok()?, index)))
            })
        })
        .collect();

    // Each file, with which of the fonts in it goes by the name if not all go by one of their own. One may go by more
    // names than one: a theme may have 「游ゴシック Light」 where a text has 「Yu Gothic Light」.
    let mut files = BTreeMap::new();
    for font in &named.fonts {
        let its = machine.files(font);
        let of_weight = its.is_empty().then(|| machine.files_of_weight(font));
        let its = its.into_iter().map(|(file, _)| (file, None));
        let of_weight = of_weight.into_iter().flatten();
        for file in its.chain(of_weight.map(|(file, index)| (file, Some((index, font))))) {
            files.entry(file).or_insert(font);
        }
    }

    // A theme most often names no font for the text of East Asia but one for each of its scripts, by the language of the
    // text. rpptx does not look at that, and asks for the font 「」.
    let written = |language: &str| named.languages.iter().any(|its| its.starts_with(language));
    let is_kana = |character: &char| ('\u{3040}'..='\u{30FF}').contains(character);
    let script = SCRIPTS
        .iter()
        .find(|(language, ..)| !written("ja") && written(language))
        // Not every text tells its language.
        .or_else(|| {
            let is_japanese = written("ja") || named.characters.iter().any(is_kana);
            SCRIPTS
                .iter()
                .find(|(_, script, _)| !is_japanese && of_text == Some(*script))
        });
    let (script, others) = script.map_or(("Jpan", NONE), |(_, script, others)| (*script, *others));
    let of_theme = named.of_scripts.get(script).map(String::as_str);
    let east_asian = of_theme
        .into_iter()
        .chain(others.iter().copied())
        .flat_map(|font| [machine.files(font), machine.files_of_weight(font)])
        .find(|files| !files.is_empty());
    let east_asian: Vec<Vec<u8>> = match east_asian {
        // Without the others in its file, as Meiryo UI in Meiryo's: 「」 would be the name of each of them.
        Some(files) => files
            .into_iter()
            .filter_map(|(file, index)| Some(office::alone(std::fs::read(file).ok()?, index)))
            .collect(),
        None => office::own_font(LAST_RESORT).into(),
    };

    files
        .into_iter()
        .filter_map(|((file, of_weight), font)| {
            let its = std::fs::read(file).ok()?;
            let its = match of_weight {
                Some((index, _)) => office::alone(its, index),
                None => its,
            };
            Some((font.clone(), its))
        })
        .chain(east_asian.into_iter().map(|font| (String::new(), font)))
        .chain((!emoji.is_empty()).then(|| (EMOJI.0.to_owned(), EMOJI.1.to_vec())))
        .chain(symbols)
        .chain(office::own_font(LAST_RESORT).map(|font| (LAST_RESORT.to_owned(), font)))
        .collect()
}

/// What the parts of a pptx name, and say.
#[derive(Default)]
struct Named {
    fonts: BTreeSet<String>,
    /// The font its theme has for each script.
    of_scripts: BTreeMap<String, String>,
    /// The languages of the text on its slides.
    languages: BTreeSet<String>,
    /// What that text, and that of what the slides have of other files and are made after, is written with.
    characters: BTreeSet<char>,
}

impl Named {
    fn by(parts: &HashMap<String, Arc<Vec<u8>>>) -> Self {
        let mut named = Self::default();
        // In their order: the first theme is that of the slides, before those of the notes and of the handouts.
        let parts: BTreeMap<_, _> = parts.iter().filter(|(part, _)| part.ends_with(".xml")).collect();
        for (part, xml) in parts {
            let xml = std::str::from_utf8(xml).ok();
            let Some(document) = xml.and_then(|xml| Document::parse(xml).ok()) else {
                continue;
            };
            // Of the two fonts a theme has for a script, the last one is kept, that of the body.
            let mut of_scripts = BTreeMap::new();
            let is_in = |folders: &[&str]| folders.iter().any(|its| part.contains(its));
            let is_on_slide = is_in(&["/slides/", "/charts/", "/diagrams/"]);
            let is_drawn = is_on_slide || is_in(&["/slideLayouts/", "/slideMasters/"]);
            for node in document.descendants().filter(Node::is_element) {
                if let Some(font) = node.attribute("typeface") {
                    if let Some(script) = node.attribute("script") {
                        of_scripts.insert(script.to_owned(), font.to_owned());
                    } else {
                        named.fonts.insert(font.into());
                    }
                }
                if part.contains("/slides/")
                    && let Some(language) = node.attribute("lang")
                {
                    named.languages.insert(language.into());
                }
                // A text may have its bullets from what the slide is made after.
                if is(node, "buChar")
                    && let Some(bullet) = node.attribute("char")
                {
                    named.characters.extend(bullet.chars());
                }
                // What is in the places of that is on no slide.
                let is_of_place = || {
                    let mut around = node.ancestors();
                    around.any(|its| at(its, &["nvSpPr", "nvPr", "ph"]).is_some())
                };
                // A run of a text, or what a chart has of its table.
                if is_drawn
                    && (is(node, "t") && node.tag_name().namespace() == Some(A) || is(node, "v"))
                    && (is_on_slide || !is_of_place())
                {
                    let is_seen = |character: &char| {
                        // The places where a line may end, too, and what joins the ones beside it.
                        let is_joint = matches!(character, '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{FEFF}');
                        let is_unseen = is_joint || character.is_control() || office::is_unseen(*character);
                        !character.is_whitespace() && !is_unseen
                    };
                    let said = node.text().unwrap_or_default();
                    named.characters.extend(said.chars().filter(is_seen));
                }
            }
            for (script, font) in of_scripts {
                named.of_scripts.entry(script).or_insert(font);
            }
        }
        named
    }
}
