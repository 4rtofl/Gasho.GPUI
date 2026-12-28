// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read of a font, on the fonts of `tests/fixtures/font`, made for these tests: their characters are boxes and
//! triangles that are told by their corners. How it is drawn is tried in `file_viewer/tests.rs`.

use super::super::formats::Contents;
use super::{BROKEN, BidiInfo, Font, Line, ONLY_IMAGES, Run, Segment, TOO_LONG, Wrap, read};

const TTF: &[u8] = include_bytes!("../../../../tests/fixtures/font/sample.ttf");
const OTF: &[u8] = include_bytes!("../../../../tests/fixtures/font/sample.otf");
const WOFF2: &[u8] = include_bytes!("../../../../tests/fixtures/font/sample.woff2");
/// Of the same name as the app's own font, of a weight that can be changed, with A and B alone.
const SAME_NAME: &[u8] = include_bytes!("../../../../tests/fixtures/font/same-name.ttf");
/// With two characters of the private use area alone.
const ICONS: &[u8] = include_bytes!("../../../../tests/fixtures/font/icons.ttf");
/// The same two, with small letters and digits that are there for the icons to be chosen by their names: a point alone, as
/// Material Icons has them, that takes no room, as those of Lucide.
const ICONS_BY_NAME: &[u8] = include_bytes!("../../../../tests/fixtures/font/icons-by-name.ttf");
/// With two kanji that are not of the specimen, as one of the parts Google Fonts gives a Japanese font in. Its name is
/// in Chinese alone, said for the Mac before it is for Windows.
const KANJI: &[u8] = include_bytes!("../../../../tests/fixtures/font/kanji.ttf");
/// With the digits and two symbols alone, as Noto Emoji.
const SYMBOLS: &[u8] = include_bytes!("../../../../tests/fixtures/font/symbols.ttf");
/// With A, B and three characters of the private use area, as Font Awesome, whose letters are drawn as such.
const LETTERED_ICONS: &[u8] = include_bytes!("../../../../tests/fixtures/font/lettered-icons.ttf");
/// With letters, and icons where a CJK font has more kanji (U+F900), as the second Nerd Fonts.
const NERD: &[u8] = include_bytes!("../../../../tests/fixtures/font/nerd.ttf");
/// With letters alone, which only a table for the old Mac (cmap 6) tells the glyphs of. It has one for the code 0 too,
/// which what is not in the Mac's characters is taken for as the text is set.
const OLD: &[u8] = include_bytes!("../../../../tests/fixtures/font/old.ttf");
/// With letters of Cyrillic, and an A and a zero of kanji alone of those a specimen has, as a part of a font split for
/// the web.
const CYRILLIC: &[u8] = include_bytes!("../../../../tests/fixtures/font/cyrillic.ttf");
/// With two letters of Hebrew, after a sign and two marks that go on a letter.
const MARKS: &[u8] = include_bytes!("../../../../tests/fixtures/font/marks.ttf");
/// With images of 8px as well: one of nothing for the space, one beside the outline of A, and one alone for B, which is
/// also what C, of no shape, and B are set as together.
const IMAGES: &[u8] = include_bytes!("../../../../tests/fixtures/font/images.ttf");
/// With A and an `=`, two of which are drawn as one as in the fonts for code: the first is set as a glyph of no shape, and
/// the second as one that is drawn over the place of the first as well.
const CODE: &[u8] = include_bytes!("../../../../tests/fixtures/font/code.ttf");
/// With an A of 1000 lines, B, and an f that has colors in an SVG as well.
const DECORATED: &[u8] = include_bytes!("../../../../tests/fixtures/font/decorated.ttf");

fn contents(file: &[u8], typed: &str) -> Contents {
    let mut bytes = file.to_vec();
    bytes.extend_from_slice(typed.as_bytes());
    read(bytes, typed.len())
}

fn font(file: &[u8], typed: &str) -> Font {
    match contents(file, typed) {
        Contents::Font(font) => *font,
        other => panic!("{other:?}"),
    }
}

/// The outline of the character `at` of the first line.
fn outline(font: &Font, at: usize) -> &[Segment] {
    let outline = font.specimen.lines[0].glyphs[at].outline.expect("the font has it");
    &font.specimen.outlines[outline]
}

/// The corners of an outline of lines, the first not said again where it closes.
fn corners(outline: &[Segment]) -> Vec<[f32; 2]> {
    let mut corners: Vec<[f32; 2]> = Vec::new();
    for segment in outline {
        if let Segment::Move(to) | Segment::Line(to) = *segment
            && corners.first() != Some(&to)
        {
            corners.push(to);
        }
    }
    corners
}

fn missing(line: &Line) -> usize {
    line.glyphs.iter().filter(|glyph| glyph.outline.is_none()).count()
}

// Condition 1.
#[test]
fn a_ttf_an_otf_and_a_woff2_are_read_into_what_they_say_of_themselves_and_their_outlines() {
    for (kind, file) in [("ttf", TTF), ("otf", OTF), ("woff2", WOFF2)] {
        let read = font(file, "AC");
        // Its name in Japanese is said twice, first for the Mac in Shift_JIS, which is not read.
        assert_eq!(read.name(), "ガショー見本 Bold（Gasho Sample Bold）", "{kind}");
        assert_eq!(read.weight(), "Bold（700）", "{kind}");
        assert_eq!(read.maker().as_deref(), Some("見本の作者・4rtofl"), "{kind}");
        assert_eq!(
            read.license.as_deref(),
            Some("Mozilla Public License 2.0 https://mozilla.org/MPL/2.0/"),
            "{kind}"
        );
        assert_eq!(read.specimen.units, 1000., "{kind}");
        let mut triangle = corners(outline(&read, 0));
        triangle.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(triangle, [[100., 0.], [300., 700.], [500., 0.]], "{kind}");
        assert!(
            outline(&read, 1)
                .iter()
                .any(|segment| matches!(segment, Segment::Quad(..) | Segment::Cubic(..))),
            "{kind}: its curves"
        );
    }
}

// Condition 1.
#[test]
fn the_specimen_is_the_fonts_name_letters_digits_hiragana_and_kanji() {
    let specimen = font(TTF, "").specimen;
    let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
    // The name it has the characters of, 「Gasho Sample Bold」, and no kanji.
    assert_eq!(counts, [17, 26, 26, 10, 46]);
    assert!(specimen.lines.iter().all(|line| missing(line) == 0));
    assert_eq!(specimen.absent, ["viewer-font-kanji"]);
    assert!(!specimen.colored);
}

#[test]
fn a_font_says_the_weights_it_can_be_given_and_nothing_of_what_it_does_not_say() {
    let read = font(SAME_NAME, "");
    assert_eq!(read.name(), "Gen Interface JP");
    assert_eq!(read.weight(), "100〜900（見本は 400）");
    assert_eq!((read.maker(), read.license), (None, None));
    // Its name is not in it, nor are most of the letters: the two it has are shown.
    let lines: Vec<(usize, usize)> = (read.specimen.lines.iter())
        .map(|line| (line.glyphs.len(), missing(line)))
        .collect();
    assert_eq!(lines, [(2, 0)]);
    assert_eq!(
        read.specimen.absent,
        ["viewer-font-digits", "viewer-font-hiragana", "viewer-font-kanji"]
    );
}

#[test]
fn the_weights_a_font_can_be_given_are_said_in_short() {
    let mut bytes = SAME_NAME.to_vec();
    let axis = bytes
        .windows(4)
        .position(|tag| tag == b"wght")
        .expect("its weight can be changed");
    // As the Skia of macOS has them: with 16 bits after the point, 0.48 is 0.47999573.
    for (at, weight) in [(4, 0.48_f32), (8, 1.), (12, 3.2)] {
        let fixed = ((weight * 65536.).round() as i32).to_be_bytes();
        bytes[axis + at..axis + at + 4].copy_from_slice(&fixed);
    }
    assert_eq!(font(&bytes, "").weight(), "0.48〜3.2（見本は 1）");
}

#[test]
fn a_name_that_cannot_be_read_gives_way_to_the_same_in_another_code() {
    assert_eq!(font(KANJI, "").name(), "样本字体");
}

#[test]
fn a_font_of_other_characters_shows_some_of_those() {
    let specimen = font(ICONS, "").specimen;
    assert_eq!(
        specimen.absent,
        [
            "viewer-font-letters",
            "viewer-font-digits",
            "viewer-font-hiragana",
            "viewer-font-kanji"
        ]
    );
    assert_eq!(specimen.lines.len(), 1);
    assert_eq!((specimen.lines[0].glyphs.len(), missing(&specimen.lines[0])), (2, 0));
}

#[test]
fn characters_of_no_shape_are_as_none() {
    let specimen = font(ICONS_BY_NAME, "").specimen;
    assert_eq!(
        specimen.absent,
        [
            "viewer-font-letters",
            "viewer-font-digits",
            "viewer-font-hiragana",
            "viewer-font-kanji"
        ]
    );
    assert_eq!(specimen.lines.len(), 1);
    assert_eq!((specimen.lines[0].glyphs.len(), missing(&specimen.lines[0])), (2, 0));
    let typed = font(ICONS_BY_NAME, "a1").specimen;
    assert_eq!(missing(&typed.lines[0]), 2, "they are no name of an icon");
}

#[test]
fn a_font_of_other_kanji_shows_those() {
    let specimen = font(KANJI, "").specimen;
    assert_eq!(
        specimen.absent,
        ["viewer-font-letters", "viewer-font-digits", "viewer-font-hiragana"]
    );
    let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
    assert_eq!(counts, [2, 1], "its kanji, then its sign");
    assert!(specimen.lines.iter().all(|line| missing(line) == 0));
}

#[test]
fn a_font_of_digits_and_symbols_shows_both() {
    let specimen = font(SYMBOLS, "").specimen;
    assert_eq!(
        specimen.absent,
        ["viewer-font-letters", "viewer-font-hiragana", "viewer-font-kanji"]
    );
    let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
    assert_eq!(counts, [10, 2]);
    assert!(specimen.lines.iter().all(|line| missing(line) == 0));
}

#[test]
fn a_font_of_icons_shows_some_whatever_letters_it_has() {
    let specimen = font(LETTERED_ICONS, "").specimen;
    assert_eq!(
        specimen.absent,
        ["viewer-font-digits", "viewer-font-hiragana", "viewer-font-kanji"]
    );
    let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
    assert_eq!(counts, [2, 3]);
}

#[test]
fn letters_alone_are_shown_of_a_font_that_has_no_other_kind() {
    for (kind, file) in [("icons in place of kanji", NERD), ("an old table", OLD)] {
        let specimen = font(file, "").specimen;
        assert_eq!(
            specimen.absent,
            ["viewer-font-digits", "viewer-font-hiragana", "viewer-font-kanji"],
            "{kind}"
        );
        let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
        assert_eq!(counts, [26, 26], "{kind}");
    }
}

#[test]
fn a_font_of_another_script_shows_it_beside_the_few_letters_it_has() {
    let specimen = font(CYRILLIC, "").specimen;
    assert_eq!(
        specimen.absent,
        ["viewer-font-digits", "viewer-font-hiragana", "viewer-font-kanji"],
        "a zero alone is no kanji"
    );
    let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
    assert_eq!(counts, [1, 6]);
}

#[test]
fn a_font_of_another_script_shows_its_letters_without_its_marks() {
    let specimen = font(MARKS, "").specimen;
    let counts: Vec<usize> = specimen.lines.iter().map(|line| line.glyphs.len()).collect();
    assert_eq!(counts, [2, 1], "its letters, then its sign");
    assert!(specimen.lines[0].glyphs.iter().all(|glyph| glyph.advance > 0));
}

#[test]
fn a_character_that_is_not_drawn_as_the_font_has_it_is_said_to_be_so() {
    for (kind, file, text, expected) in [
        ("colors in an SVG", DECORATED, "Bf", true),
        ("lines alone", DECORATED, "B", false),
        ("an image alone", IMAGES, "B", true),
        (
            "lines, an image of them, and one of nothing for a space",
            IMAGES,
            "A A",
            false,
        ),
    ] {
        assert_eq!(font(file, text).specimen.colored, expected, "{kind}");
    }
}

// Each is drawn as many times as it is in the text, whenever the window is.
#[test]
fn a_text_of_too_many_lines_is_refused_until_it_is_shorter() {
    assert_eq!(
        contents(DECORATED, &"A".repeat(500)),
        Contents::Refused(TOO_LONG.into())
    );
    assert_eq!(font(DECORATED, &"A".repeat(100)).specimen.lines[0].glyphs.len(), 100);
}

// Condition 2.
#[test]
fn a_text_typed_is_set_in_the_font() {
    for (kind, file) in [("ttf", TTF), ("otf", OTF), ("woff2", WOFF2)] {
        let read = font(file, "BA B");
        assert_eq!(read.name(), "ガショー見本 Bold（Gasho Sample Bold）", "{kind}");
        assert_eq!(read.specimen.lines.len(), 1, "{kind}");
        assert_eq!(read.specimen.absent, [""; 0], "{kind}");
        let line = &read.specimen.lines[0];
        let advances: Vec<i32> = line.glyphs.iter().map(|glyph| glyph.advance).collect();
        assert_eq!(advances, [400, 600, 300, 400], "{kind}");
        assert_eq!(line.glyphs[0].outline, line.glyphs[3].outline, "{kind}: B is sent once");
        assert!(outline(&read, 2).is_empty(), "{kind}: a space");
    }
}

#[test]
fn a_text_goes_to_the_next_row_between_its_words_or_else_between_its_characters() {
    let line = &font(TTF, "AB あい").specimen.lines[0];
    let wraps: Vec<Wrap> = line.glyphs.iter().skip(1).map(|glyph| glyph.wrap).collect();
    assert_eq!(wraps, [Wrap::Tight, Wrap::Tight, Wrap::Free, Wrap::Free]);
}

#[test]
fn what_is_drawn_as_one_character_is_never_parted() {
    // The font has no mark of a voiced sound, which goes on the character before it all the same.
    let line = &font(TTF, "あ\u{3099}い").specimen.lines[0];
    let wraps: Vec<Wrap> = line.glyphs.iter().skip(1).map(|glyph| glyph.wrap).collect();
    assert_eq!(wraps, [Wrap::Never, Wrap::Free]);
}

#[test]
fn signs_that_are_drawn_as_one_are_not_parted_and_take_no_more_room_than_theirs() {
    let specimen = font(CODE, "A==").specimen;
    let line = &specimen.lines[0];
    assert_eq!(missing(line), 0, "the first of them is no character the font lacks");
    let wraps: Vec<Wrap> = line.glyphs.iter().skip(1).map(|glyph| glyph.wrap).collect();
    assert_eq!(wraps, [Wrap::Tight, Wrap::Never]);
    assert_eq!(
        specimen.reach, [0.; 2],
        "a row can start with both, but not with the second"
    );
}

#[test]
fn a_text_is_set_script_by_script() {
    let text = "見本 हिन्दी AB 1 مرحبا 2";
    let runs = Run::of(text, &BidiInfo::new(text, None).levels);
    let runs: Vec<&str> = runs.iter().map(|run| &text[run.text.clone()]).collect();
    // The last digit is read from the left, as every number is.
    assert_eq!(runs, ["見本 ", "हिन्दी ", "AB 1 ", "مرحبا ", "2"]);
}

#[test]
fn a_text_read_from_right_to_left_is_kept_in_the_order_it_is_read() {
    let line = &font(TTF, "اب").specimen.lines[0];
    assert!(line.rtl);
    let advances: Vec<i32> = line.glyphs.iter().map(|glyph| glyph.advance).collect();
    assert_eq!(advances, [300, 700]);
    assert!(!font(TTF, "AB").specimen.lines[0].rtl);
}

// Condition 3.
#[test]
fn a_character_the_font_lacks_is_told_apart_and_is_no_glyph_of_the_font() {
    for (kind, file) in [("ttf", TTF), ("otf", OTF), ("woff2", WOFF2), ("an old table", OLD)] {
        let read = font(file, "B漢A");
        let line = &read.specimen.lines[0];
        let has: Vec<bool> = line.glyphs.iter().map(|glyph| glyph.outline.is_some()).collect();
        assert_eq!(has, [true, false, true], "{kind}");
        assert!(line.glyphs[1].advance > 0, "{kind}: there is room for its mark");
        assert_eq!(
            read.specimen.outlines.len(),
            2,
            "{kind}: B and A, not what the font draws for it"
        );
    }
}

// Its mark is written after the letter, as macOS writes the names of files.
#[test]
fn a_letter_with_a_mark_the_font_lacks_is_told_apart_whatever_table_the_font_has() {
    for (kind, file) in [("letters alone", NERD), ("an old table", OLD)] {
        let line = &font(file, "Aa\u{304}").specimen.lines[0];
        assert!(line.glyphs[0].outline.is_some(), "{kind}");
        assert_eq!(missing(line), 1, "{kind}");
    }
}

// As some fonts have the kanji and the signs they were not drawn for.
#[test]
fn a_character_the_font_has_of_no_shape_is_told_apart_unless_it_has_none_in_any_font() {
    for (text, expected) in [
        ("A C", &[true, true, false][..]),
        // Drawn as an image with the next, as the digits of the fonts of emoji are.
        ("CB", &[true][..]),
        // A joiner, and a mark of the direction.
        ("\u{200d}A\u{200e}", &[true; 3][..]),
        // What a picture leaves in a text it is copied from.
        ("A\u{fffc}", &[true; 2][..]),
        // An A and its accent, which are set as the one character they make: the font has that of no shape.
        ("A\u{300}", &[false][..]),
        // One the font lacks, and what says that it is drawn in color.
        ("☀\u{fe0f}", &[false, true][..]),
        // One of Thai, which is set as two.
        ("\u{e33}", &[false][..]),
    ] {
        let line = &font(IMAGES, text).specimen.lines[0];
        let drawn: Vec<bool> = line.glyphs.iter().map(|glyph| glyph.outline.is_some()).collect();
        assert_eq!(drawn, expected, "{text:?}");
        let mut lacked = line.glyphs.iter().filter(|glyph| glyph.outline.is_none());
        assert!(
            lacked.all(|glyph| glyph.advance > 0),
            "{text:?}: there is room for its mark"
        );
    }
}

// Condition 5.
#[test]
fn a_broken_font_is_refused() {
    for (kind, bytes) in [
        ("half a ttf", &TTF[..TTF.len() / 2]),
        ("half an otf", &OTF[..OTF.len() / 2]),
        ("half a woff2", &WOFF2[..WOFF2.len() / 2]),
        ("the start of a ttf", &TTF[..20]),
        ("nothing", &b""[..]),
        ("a text", &b"not a font"[..]),
        ("zeros", &[0; 64][..]),
    ] {
        assert_eq!(contents(bytes, ""), Contents::Refused(BROKEN.into()), "{kind}");
        assert_eq!(contents(bytes, "あ"), Contents::Refused(BROKEN.into()), "{kind}");
    }
}

#[test]
fn a_font_of_images_alone_is_said_to_be_one() {
    let mut bytes = TTF.to_vec();
    let table = bytes
        .windows(4)
        .position(|tag| tag == b"glyf")
        .expect("it has outlines");
    // `bdat` is Apple's own.
    for tag in [b"CBDT", b"bdat"] {
        bytes[table..table + 4].copy_from_slice(tag);
        assert_eq!(contents(&bytes, ""), Contents::Refused(ONLY_IMAGES.into()));
    }
}
