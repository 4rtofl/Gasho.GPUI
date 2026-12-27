// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A PowerPoint file made into a PDF of a page for each slide, which the Viewer shows ([`Reads::Pages`]). rpptx lays a
//! pptx out much as PowerPoint does, but for its pictures (`pictures.rs`). Nothing does that for a ppt, the format of
//! PowerPoint 97 to 2003: the text of each of its slides alone is laid out (`ppt.rs`), by what lays a Word file out.
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;
use std::sync::Arc;

use rpptx::{OpcPackage, Presentation};

use super::super::fonts::GEN_INTERFACE_JP_FILES;
use super::office::LAST_RESORT;
use super::pdf::LOCKED;
use super::pictures::Pictures;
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
    let mut package = OpcPackage::from_reader(Cursor::new(&bytes)).map_err(|_| BROKEN)?;
    empty_comments(&mut package);
    let pictures = Pictures::taken_from(&mut package);
    let mut file = Cursor::new(Vec::new());
    let written = package.write_to_buffer(&mut file).is_ok();
    let changed = written.then(|| Presentation::from_bytes(file.get_ref()));
    let deck = match changed {
        Some(Ok(deck)) => deck,
        // Not every file that can be read can be written: as it is.
        _ => Presentation::from_bytes(&bytes).map_err(|_| BROKEN)?,
    };
    if deck.slides().next().is_none() {
        return Err(EMPTY.into());
    }
    drawn(deck, &pictures, &fonts(&package.parts, &machine())).map_err(|_| BROKEN.into())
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

/// The PDF of `deck` with `pictures` in `fonts`, the last two of which are the app's own, and rpptx's stand-ins for
/// Office's: not in all those of the machine, which it would keep whole.
fn drawn(mut deck: Presentation, pictures: &Pictures, fonts: &[(String, Vec<u8>)]) -> rpptx::Result<Vec<u8>> {
    let fonts: Vec<(&str, &[u8])> = fonts
        .iter()
        .map(|(name, font)| (name.as_str(), font.as_slice()))
        .collect();
    let drawn = |deck: &Presentation, fonts: &[(&str, &[u8])]| -> rpptx::Result<Vec<u8>> {
        let (_, mut layout) = deck.render_deterministic_with_fonts(fonts)?;
        pictures.put_back(&mut layout);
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

/// The PDF of the text of each slide of a ppt, or why it cannot be opened.
pub(super) fn pdf_of_ppt(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let deck = ppt::read(&bytes)?;
    if deck.slides.is_empty() {
        return Err(EMPTY.into());
    }
    word::pdf_of_docx(deck.docx().map_err(|_| BROKEN)?).map_err(|_| BROKEN.into())
}

/// The fonts to draw a pptx of `parts` in, each with a name it is asked for by: those of `machine` that it names, those
/// that have what the app's own does not, and the app's own, for the Japanese whose font the machine does not have.
fn fonts(parts: &HashMap<String, Arc<Vec<u8>>>, machine: &office::Fonts) -> Vec<(String, Vec<u8>)> {
    let mut named = Named::by(parts);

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
    let has_emoji = !office::drawn_by(EMOJI.1, 0, &left).is_empty();

    // Each file, with which of the fonts in it goes by the name if not all go by one of their own.
    let mut files = BTreeMap::new();
    for font in &named.fonts {
        let its = machine.files(font);
        let of_weight = its.is_empty().then(|| machine.files_of_weight(font));
        let its = its.into_iter().map(|(file, _)| (file, None));
        let of_weight = of_weight.into_iter().flatten();
        for file in its.chain(of_weight.map(|(file, index)| (file, Some(index)))) {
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
        None => office::last_resort().into(),
    };

    files
        .into_iter()
        .filter_map(|((file, index), font)| {
            let its = std::fs::read(file).ok()?;
            let its = match index {
                Some(index) => office::alone(its, index),
                None => its,
            };
            Some((font.clone(), its))
        })
        .chain(east_asian.into_iter().map(|font| (String::new(), font)))
        .chain(has_emoji.then(|| (EMOJI.0.to_owned(), EMOJI.1.to_vec())))
        .chain(office::last_resort().map(|font| (LAST_RESORT.to_owned(), font)))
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
    /// What that text, and that of what the slides have of other files, is written with.
    characters: BTreeSet<char>,
}

impl Named {
    fn by(parts: &HashMap<String, Arc<Vec<u8>>>) -> Self {
        let mut named = Self::default();
        // In their order: the first theme is that of the slides, before those of the notes and of the handouts.
        let parts: BTreeMap<_, _> = parts.iter().filter(|(part, _)| part.ends_with(".xml")).collect();
        for (part, xml) in parts {
            // Of the two fonts a theme has for a script, the last one is kept, that of the body.
            let mut of_scripts = BTreeMap::new();
            let is_drawn = ["/slides/", "/charts/", "/diagrams/"]
                .iter()
                .any(|its| part.contains(its));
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
                // A run of a text, or what a chart has of its table.
                if is_drawn
                    && (tag.starts_with("a:t>") || tag.starts_with("c:v>"))
                    && let Some((_, said)) = tag.split_once('>')
                {
                    let is_seen = |character: &char| !character.is_whitespace() && !character.is_control();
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

/// What follows `start`, the name of an attribute as far as its quote, in `tag`.
fn attribute<'a>(tag: &'a str, start: &str) -> Option<&'a str> {
    tag.split_once(start)?.1.split('"').next()
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use image::{DynamicImage, GrayImage, ImageFormat, Luma, Rgb, RgbImage};

    use super::super::pages::Part;
    use super::super::pdf;
    use super::*;

    /// `deck.pptx` after `change`.
    fn deck_after(change: impl FnOnce(&mut OpcPackage)) -> Vec<u8> {
        let deck = include_bytes!("../../../tests/fixtures/slides/deck.pptx");
        let mut package = OpcPackage::from_reader(Cursor::new(&deck[..])).unwrap();
        change(&mut package);
        let mut file = Cursor::new(Vec::new());
        package.write_to_buffer(&mut file).unwrap();
        file.into_inner()
    }

    /// Writes `to` in place of `from` in `part` of `package`.
    fn put(package: &mut OpcPackage, part: &str, from: &str, to: &str) {
        let xml = String::from_utf8(package.get_part(part).unwrap().to_vec()).unwrap();
        assert!(xml.contains(from), "{part}: {from}");
        package.set_part(part, xml.replace(from, to).into_bytes());
    }

    /// What `made` gives on a machine that has `fonts` alone.
    fn on_machine<T>(fonts: &[Vec<u8>], made: impl FnOnce(office::Fonts) -> T) -> T {
        static MACHINES: AtomicUsize = AtomicUsize::new(0);
        let machine = MACHINES.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("gasho-gpui-fonts-{}-{machine}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for (at, font) in fonts.iter().enumerate() {
            std::fs::write(folder.join(format!("{at}.ttf")), font).unwrap();
        }
        let made = made(office::Fonts::of(vec![folder.clone()]));
        let _ = std::fs::remove_dir_all(folder);
        made
    }

    /// The PDF of the pptx `bytes` on such a machine.
    fn pdf_on_machine(fonts: &[Vec<u8>], bytes: Vec<u8>) -> Vec<u8> {
        on_machine(fonts, |machine| pdf_in(bytes, || machine)).unwrap()
    }

    /// The names of the fonts in `pdf`, each with its weight at its end where that is not the font's own.
    fn fonts_of(pdf: &[u8]) -> BTreeSet<String> {
        let in_name = |character: char| character.is_ascii_alphanumeric() || character == '-';
        (String::from_utf8_lossy(pdf).split("/BaseFont /").skip(1))
            .map(|name| name.chars().take_while(|character| in_name(*character)).collect())
            .collect()
    }

    /// The pixels of the slide `page` of `pdf`, which is of 960 by 540 points, one for each: blue, green, red and opaque.
    fn pixels(pdf: Vec<u8>, page: usize) -> Vec<[u8; 4]> {
        let pdf = pdf::open(pdf).unwrap();
        let part = Part {
            page,
            scale: 1.,
            x: 0,
            y: 0,
            width: 960,
            height: 540,
        };
        pdf::Drawing::new(&pdf).draw(&part).as_chunks::<4>().0.to_vec()
    }

    fn written(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
        let mut file = Cursor::new(Vec::new());
        picture.write_to(&mut file, format).unwrap();
        file.into_inner()
    }

    // PowerPoint tells when a comment was written without how far from UTC that is.
    #[test]
    fn a_pptx_with_comments_is_opened() {
        const OF_COMMENTS: &str = "http://schemas.microsoft.com/office/powerpoint/2018/8/main";
        let deck = deck_after(|package| {
            for (from, kind, target, content_type, xml) in [
                (
                    "/ppt/slides/slide1.xml",
                    "comments",
                    "../comments/modernComment_100_0.xml",
                    "application/vnd.ms-powerpoint.comments+xml",
                    format!(
                        r#"<p188:cmLst xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p188="{OF_COMMENTS}"><p188:cm id="{{6B2D0FF4-9A5E-4A4C-8D53-0A3C2E0B7F11}}" authorId="{{0F8C7F35-5C7E-4E0B-9B56-5E6B0A5D2C11}}" created="2026-12-01T09:30:00.123"><pc:sldMkLst xmlns:pc="http://schemas.microsoft.com/office/powerpoint/2013/main/command"><pc:docMk/><pc:sldMk cId="0" sldId="256"/></pc:sldMkLst><p188:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="ja-JP"/><a:t>確認</a:t></a:r></a:p></p188:txBody></p188:cm></p188:cmLst>"#
                    ),
                ),
                (
                    "/ppt/presentation.xml",
                    "authors",
                    "authors.xml",
                    "application/vnd.ms-powerpoint.authors+xml",
                    format!(
                        r#"<p188:authorLst xmlns:p188="{OF_COMMENTS}"><p188:author id="{{0F8C7F35-5C7E-4E0B-9B56-5E6B0A5D2C11}}" name="A" initials="A" userId="A" providerId="None"/></p188:authorLst>"#
                    ),
                ),
            ] {
                let part = OpcPackage::resolve_rel_target(from, target);
                package.set_part(&part, xml.into_bytes());
                package.content_types.add_override(&part, content_type);
                let kind = format!("http://schemas.microsoft.com/office/2018/10/relationships/{kind}");
                let id = package.get_or_create_part_rels(from).add(&kind, target);
                if from.contains("/slides/") {
                    let its = format!(
                        r#"<p:extLst><p:ext uri="{{6950BFC3-D8DA-4A85-94F7-54DA5524770B}}"><p188:commentRel xmlns:p188="{OF_COMMENTS}" r:id="{id}"/></p:ext></p:extLst></p:sld>"#
                    );
                    put(package, from, "</p:sld>", &its);
                }
            }
        });
        let pdf = on_machine(&[], |machine| pdf_in(deck, || machine));
        assert!(pdf.is_ok_and(|pdf| pdf.starts_with(b"%PDF")));
    }

    /// What is in the middle of the picture on the first slide with `file` in its place: blue, green and red.
    fn drawn_of_picture(file: Vec<u8>) -> [u8; 3] {
        let deck = deck_after(|package| package.set_part("/ppt/media/image1.png", file));
        let [blue, green, red, _] = pixels(pdf_on_machine(&[], deck), 0)[120 * 960 + 180];
        [blue, green, red]
    }

    #[test]
    fn a_picture_is_drawn_whatever_it_is_kept_as() {
        let pink = DynamicImage::from(RgbImage::from_pixel(40, 20, Rgb([255, 0, 255])));
        let deep = DynamicImage::from(pink.to_rgb16());
        let grey = DynamicImage::from(GrayImage::from_pixel(40, 20, Luma([128])));
        for (picture, format, its) in [
            (&pink, ImageFormat::Png, [255, 0, 255]),
            (&pink, ImageFormat::Gif, [255, 0, 255]),
            (&pink, ImageFormat::Bmp, [255, 0, 255]),
            (&pink, ImageFormat::WebP, [255, 0, 255]),
            (&pink, ImageFormat::Tiff, [255, 0, 255]),
            (&deep, ImageFormat::Png, [255, 0, 255]),
            (&grey, ImageFormat::Jpeg, [128, 128, 128]),
        ] {
            let drawn = drawn_of_picture(written(picture, format));
            assert!(
                drawn.iter().zip(its).all(|(is, its): (&u8, u8)| is.abs_diff(its) <= 3),
                "{format:?}: {drawn:?}"
            );
        }
    }

    // As a WMF, whose first 4 bytes these are.
    #[test]
    fn a_picture_that_nothing_here_reads_does_not_go_without_a_mark() {
        let wmf = [&[0xD7, 0xCD, 0xC6, 0x9A][..], &[0; 60]].concat();
        assert_ne!(drawn_of_picture(wmf), [255; 3]);
    }

    #[test]
    fn a_picture_laid_side_by_side_is_of_its_own_size() {
        // 72 points across, red on its left and blue on its right.
        let halves = RgbImage::from_fn(96, 96, |x, _| Rgb(if x < 48 { [255, 0, 0] } else { [0, 0, 255] }));
        let deck = deck_after(|package| {
            // The first slide has it too, whole.
            package.set_part("/ppt/media/image1.png", written(&halves.into(), ImageFormat::Png));
            let slide = "/ppt/slides/slide3.xml";
            let id = package.get_or_create_part_rels(slide).add(
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image",
                "../media/image1.png",
            );
            let behind = format!(
                r#"<p:cSld><p:bg><p:bgPr><a:blipFill><a:blip r:embed="{id}"/><a:srcRect/><a:tile tx="0" ty="0" sx="100000" sy="100000" flip="none" algn="tl"/></a:blipFill><a:effectLst/></p:bgPr></p:bg>"#
            );
            put(package, slide, "<p:cSld>", &behind);
        });
        let pixels = pixels(pdf_on_machine(&[], deck), 2);
        let along = [18, 54, 90, 126].map(|x| pixels[10 * 960 + x][0] > 128);
        assert_eq!(along, [false, true, false, true], "blue or not");
    }

    // No font of a machine need have these as outlines: macOS has theirs as pictures alone.
    #[test]
    fn an_emoji_is_drawn_in_outlines_on_any_machine() {
        let drawn = |emoji: &str| {
            let deck = deck_after(|package| put(package, "/ppt/slides/slide2.xml", "日", emoji));
            let pdf = pdf_on_machine(&[], deck);
            assert!(fonts_of(&pdf).contains("NotoEmoji"), "{emoji}: {:?}", fonts_of(&pdf));
            pixels(pdf, 1)
        };
        assert!(drawn("🚀") != drawn("📊"), "the same box in place of each");
    }

    // python-pptx leaves a text without its language, and an Office in Japanese has Japanese for that of any text.
    #[test]
    fn a_text_is_drawn_in_a_font_that_has_it_whatever_language_it_is_said_to_be_in() {
        let mut korean = Vec::new();
        let packed = include_bytes!("../../../vendor/oxml-layout/fonts/NotoSansKR-F266a-subset.ttf.zlib");
        flate2::read::ZlibDecoder::new(&packed[..])
            .read_to_end(&mut korean)
            .unwrap();
        let korean = [office::renamed(&korean, "Malgun Gothic", false)];
        let has_korean = |language: &str, text: &str| {
            let slide = format!("<a:r><a:rPr{language}/><a:t>{text}</a:t></a:r>");
            let parts = HashMap::from([("/ppt/slides/slide1.xml".to_owned(), Arc::new(slide.into_bytes()))]);
            on_machine(&korean, |machine| {
                fonts(&parts, &machine).iter().any(|(name, _)| name == "Malgun Gothic")
            })
        };
        for language in ["", r#" lang="ja-JP""#] {
            assert!(has_korean(language, "안녕하세요"), "{language}");
            assert!(!has_korean(language, "こんにちは、世界 Hello"), "{language}");
        }
    }

    // 「游ゴシック Light」 is a font of its own for Office, and one of 「游ゴシック」 for what knows of more weights than two.
    #[test]
    fn a_font_is_found_by_the_name_office_has_for_it() {
        let [font, _] = office::last_resort();
        let names = [(1, "Test Light"), (6, "Test-Light"), (16, "Test"), (17, "Light")];
        let light = office::with_names(&font, &names);
        let deck = deck_after(|package| {
            put(
                package,
                "/ppt/slides/slide2.xml",
                r#"<a:rPr sz="20000"/>"#,
                r#"<a:rPr sz="20000"><a:ea typeface="Test Light"/></a:rPr>"#,
            );
        });
        let fonts = fonts_of(&pdf_on_machine(&[light], deck));
        assert!(fonts.contains("Test"), "{fonts:?}");
    }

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
        assert!(
            drawn(deck(), &Pictures::default(), &fonts)
                .unwrap()
                .starts_with(b"%PDF")
        );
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
            fonts_of(&deck.to_pdf_deterministic_with_fonts(&[("", font.as_slice())]).unwrap())
        };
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
