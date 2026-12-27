// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A PowerPoint file made into a PDF of a page for each slide, which the Viewer shows ([`Reads::Pages`]). rpptx lays a
//! pptx out much as PowerPoint does. Nothing does that for a ppt, the format of PowerPoint 97 to 2003: the text of each
//! of its slides alone is laid out (`ppt.rs`), by what lays a Word file out.
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;
use std::sync::Arc;

use rpptx::{OpcPackage, Presentation};

use super::office::LAST_RESORT;
use super::pdf::LOCKED;
use super::{office, ppt, word};

pub(super) const BROKEN: &str =
    "ファイルを開けませんでした。PowerPoint のファイルとして読めません。壊れている可能性があります。";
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

/// The PDF of a pptx, or why it cannot be opened. The hidden slides are in it too.
pub(super) fn pdf_of_pptx(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    if office::is_locked(&bytes) {
        return Err(LOCKED.into());
    }
    let deck = Presentation::from_bytes(&bytes).map_err(|_| BROKEN)?;
    if deck.slides().next().is_none() {
        return Err(EMPTY.into());
    }
    let package = OpcPackage::from_reader(Cursor::new(&bytes)).map_err(|_| BROKEN)?;
    drawn(deck, &fonts(&package.parts)).map_err(|_| BROKEN.into())
}

/// The PDF of `deck` in `fonts`, the last two of which are the app's own, and rpptx's stand-ins for Office's: not in all
/// those of the machine, which it would keep whole.
fn drawn(mut deck: Presentation, fonts: &[(String, Vec<u8>)]) -> rpptx::Result<Vec<u8>> {
    let fonts: Vec<(&str, &[u8])> = fonts
        .iter()
        .map(|(name, font)| (name.as_str(), font.as_slice()))
        .collect();
    deck.to_pdf_deterministic_with_fonts(&fonts)
        .or_else(|_| {
            // One font kept in the file that cannot be read is enough for that to fail: without those.
            deck.set_embed_true_type_fonts(None)?;
            deck.to_pdf_deterministic_with_fonts(&fonts)
        })
        // So is one of the machine's that cannot be put in a PDF, as the Noto Sans CJK of Fedora, whose outlines are in
        // CFF2: in the app's own alone.
        .or_else(|_| deck.to_pdf_deterministic_with_fonts(&fonts[fonts.len() - 2..]))
}

/// The PDF of the text of each slide of a ppt, or why it cannot be opened.
pub(super) fn pdf_of_ppt(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let deck = ppt::read(&bytes)?;
    if deck.slides.is_empty() {
        return Err(EMPTY.into());
    }
    word::pdf_of_docx(deck.docx().map_err(|_| BROKEN)?).map_err(|_| BROKEN.into())
}

/// The fonts to draw a pptx of `parts` in, each with a name it is asked for by: this machine's that it names, and the
/// app's own for the Japanese whose font the machine does not have.
fn fonts(parts: &HashMap<String, Arc<Vec<u8>>>) -> Vec<(String, Vec<u8>)> {
    let named = Named::by(parts);
    let machine = office::Fonts::of_machine();
    let mut files = BTreeMap::new();
    for font in &named.fonts {
        for (file, _) in machine.files(font) {
            files.entry(file).or_insert(font);
        }
    }

    // A theme most often names no font for the text of East Asia but one for each of its scripts, by the language of the
    // text. rpptx does not look at that, and asks for the font 「」.
    let written = |language: &str| named.languages.iter().any(|its| its.starts_with(language));
    let script = SCRIPTS
        .iter()
        .find(|(language, ..)| !written("ja") && written(language));
    let (script, others) = script.map_or(("Jpan", NONE), |(_, script, others)| (*script, *others));
    let of_theme = named.of_scripts.get(script).map(String::as_str);
    let east_asian = of_theme
        .into_iter()
        .chain(others.iter().copied())
        .map(|font| machine.files(font))
        .find(|files| !files.is_empty());
    let east_asian: Vec<Vec<u8>> = match east_asian {
        // Without the others in its file, as Meiryo UI in Meiryo's: 「」 would be the name of each of them.
        Some(files) => files
            .into_iter()
            .filter_map(|(file, index)| Some(office::alone(std::fs::read(file).ok()?, index)))
            .collect(),
        None => office::last_resort().into(),
    };

    files
        .into_iter()
        .filter_map(|(file, font)| Some((font.clone(), std::fs::read(file).ok()?)))
        .chain(east_asian.into_iter().map(|font| (String::new(), font)))
        .chain(office::last_resort().map(|font| (LAST_RESORT.to_owned(), font)))
        .collect()
}

/// What the parts of a pptx name.
#[derive(Default)]
struct Named {
    fonts: BTreeSet<String>,
    /// The font its theme has for each script.
    of_scripts: BTreeMap<String, String>,
    /// The languages of the text on its slides.
    languages: BTreeSet<String>,
}

impl Named {
    fn by(parts: &HashMap<String, Arc<Vec<u8>>>) -> Self {
        let mut named = Self::default();
        // In their order: the first theme is that of the slides, before those of the notes and of the handouts.
        let parts: BTreeMap<_, _> = parts.iter().filter(|(part, _)| part.ends_with(".xml")).collect();
        for (part, xml) in parts {
            // Of the two fonts a theme has for a script, the last one is kept, that of the body.
            let mut of_scripts = BTreeMap::new();
            for tag in String::from_utf8_lossy(xml).split('<') {
                if let Some(font) = attribute(tag, " typeface=\"") {
                    if let Some(script) = attribute(tag, " script=\"") {
                        of_scripts.insert(script.to_owned(), font.to_owned());
                    } else {
                        named.fonts.insert(font.into());
                    }
                }
                if part.contains("/slides/")
                    && let Some(language) = attribute(tag, " lang=\"")
                {
                    named.languages.insert(language.into());
                }
            }
            for (script, font) in of_scripts {
                named.of_scripts.entry(script).or_insert(font);
            }
        }
        named
    }
}

/// What follows `start`, the name of an attribute as far as its quote, in `tag`.
fn attribute<'a>(tag: &'a str, start: &str) -> Option<&'a str> {
    tag.split_once(start)?.1.split('"').next()
}

#[cfg(test)]
mod tests {
    use super::*;

    // As python-pptx leaves a deck of today's Office it adds notes to: these have a theme of their own.
    #[test]
    fn the_font_of_a_script_is_that_of_the_body_of_the_slides_and_not_of_the_notes() {
        let theme = |title: &str, body: &str| {
            let fonts =
                [title, body].map(|font| format!(r#"<a:ea typeface=""/><a:font script="Jpan" typeface="{font}"/>"#));
            Arc::new(fonts.concat().into_bytes())
        };
        let parts = HashMap::from([
            (
                "/ppt/theme/theme1.xml".to_owned(),
                theme("游ゴシック Light", "游ゴシック"),
            ),
            (
                "/ppt/theme/theme2.xml".to_owned(),
                theme("ＭＳ Ｐゴシック", "ＭＳ Ｐゴシック"),
            ),
        ]);
        assert_eq!(Named::by(&parts).of_scripts["Jpan"], "游ゴシック");
    }

    #[test]
    fn a_font_that_cannot_be_put_in_a_pdf_does_not_keep_a_pptx_from_being_shown() {
        // A font without its outlines, whose table is still in the order of the others under this name.
        let [mut spoiled, _] = office::last_resort();
        let outlines = spoiled.windows(4).position(|tag| tag == b"glyf").unwrap();
        spoiled[outlines..outlines + 4].copy_from_slice(b"glyx");
        let deck = || Presentation::from_bytes(include_bytes!("../../../tests/fixtures/slides/deck.pptx")).unwrap();
        // 「」 is what the theme of this file asks for its Japanese.
        assert!(
            deck()
                .to_pdf_deterministic_with_fonts(&[("", spoiled.as_slice())])
                .is_err()
        );
        let own = office::last_resort().map(|font| (LAST_RESORT.to_owned(), font));
        let fonts: Vec<_> = [(String::new(), spoiled)].into_iter().chain(own).collect();
        assert!(drawn(deck(), &fonts).unwrap().starts_with(b"%PDF"));
    }

    /// `font` with an axis for its weight, on which what is drawn in it is at `its`, from `least` to `most`.
    fn of_weights(font: &[u8], [least, its, most]: [u32; 3]) -> Vec<u8> {
        // The table comes after the others, which are 16 further on for one more in the list of them.
        let at = (font.len() + 16).next_multiple_of(4);
        let mut axis = [1u16, 0, 16, 2, 1, 20, 0, 8].map(u16::to_be_bytes).concat();
        axis.extend(b"wght");
        axis.extend([least, its, most].map(|weight| (weight << 16).to_be_bytes()).concat());
        axis.extend([0, 0, 1, 0]);
        let tables = &font[12..12 + 16 * usize::from(font[5])];
        let mut list: Vec<Vec<u8>> = (tables.chunks(16))
            .map(|table| {
                let place = u32::from_be_bytes([table[8], table[9], table[10], table[11]]) + 16;
                [&table[..8], &place.to_be_bytes(), &table[12..]].concat()
            })
            .collect();
        let place = [at, axis.len()].map(|number| (number as u32).to_be_bytes()).concat();
        list.push([&b"fvar"[..], &[0; 4], &place].concat());
        // By their names, as they are looked for.
        list.sort();
        let mut of_weights = [&font[..12], &list.concat(), &font[12 + tables.len()..]].concat();
        of_weights[5] += 1;
        of_weights.resize(at, 0);
        of_weights.extend(axis);
        of_weights
    }

    // The Noto Sans JP of Windows 11 and of Google Fonts is the thinnest where no weight is asked for.
    #[test]
    fn text_that_is_not_bold_is_drawn_in_the_regular_of_a_font_of_many_weights() {
        let [font, _] = office::last_resort();
        let names = |weights: [u32; 3]| -> BTreeSet<String> {
            let font = of_weights(&font, weights);
            let deck = Presentation::from_bytes(include_bytes!("../../../tests/fixtures/slides/deck.pptx")).unwrap();
            // 「」 is what the theme of this file asks for its Japanese.
            let pdf = deck.to_pdf_deterministic_with_fonts(&[("", font.as_slice())]).unwrap();
            let in_name = |character: char| character.is_ascii_alphanumeric() || character == '-';
            (String::from_utf8_lossy(&pdf).split("/BaseFont /").skip(1))
                .map(|name| name.chars().take_while(|character| in_name(*character)).collect())
                .collect()
        };
        // The name of a font in the PDF ends with its weight, where that is not the font's own.
        let (own, regular) = ("ArialUnicodeMS", "ArialUnicodeMS-wght400");
        let thin = names([100, 100, 900]);
        assert!(thin.contains(regular) && !thin.contains(own), "{thin:?}");
        // The last is on a scale of its own, as the Skia of macOS, whose regular is 1.
        for weights in [[100, 400, 900], [1, 2, 3]] {
            let names = names(weights);
            assert!(names.contains(own), "{weights:?}: {names:?}");
        }
    }

    #[test]
    fn a_font_is_taken_without_the_others_in_its_file() {
        let mut file = [&b"ttcf"[..], &[0, 1, 0, 0], &[0, 0, 0, 2], &[0; 8]].concat();
        for (index, mut font) in office::last_resort().into_iter().enumerate() {
            let from = file.len() as u32;
            file[12 + 4 * index..][..4].copy_from_slice(&from.to_be_bytes());
            // Where each of its tables is, is told from the start of the file.
            for table in 0..usize::from(font[5]) {
                let place = &mut font[20 + 16 * table..][..4];
                let at = from + u32::from_be_bytes([place[0], place[1], place[2], place[3]]);
                place.copy_from_slice(&at.to_be_bytes());
            }
            file.extend(font);
        }
        let weights = |file: Vec<u8>| {
            let mut fonts = fontdb::Database::new();
            fonts.load_font_data(file);
            fonts.faces().map(|face| face.weight).collect::<Vec<_>>()
        };
        let both = weights(file.clone());
        assert_eq!(both.len(), 2);
        assert_ne!(both[0], both[1]);
        for index in [0, 1] {
            assert_eq!(weights(office::alone(file.clone(), index as u32)), [both[index]]);
        }
    }
}
