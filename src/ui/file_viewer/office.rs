// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What making a PDF of a file of Office takes, for the Viewer to show its pages ([`Reads::Pages`]), whichever of its
//! apps the file is of: the fonts to lay it out in, and how one with a password is told.
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::{env, fs};

use docboss_cfb::CompoundFile;
use docboss_font::{Font, symbol_to_unicode};

use super::super::fonts::GEN_INTERFACE_JP_FILES;

/// Whether `bytes` are a file of Office 2007 or later with a password: a compound file, with the zip in it encrypted.
pub(super) fn is_locked(bytes: &[u8]) -> bool {
    CompoundFile::parse(bytes).is_ok_and(|file| file.find("EncryptedPackage").is_some())
}

/// The folders of this machine's fonts: a font in more than one is taken from the first. They are given to the
/// converter, whose own list has a folder of Office's other apps on macOS, which would ask the person to let Gasho in.
pub(super) fn font_folders() -> Vec<PathBuf> {
    let under = |variable: &str, folder: &str| Some(PathBuf::from(env::var_os(variable)?).join(folder));
    let folders = if cfg!(target_os = "macos") {
        vec![
            under("HOME", "Library/Fonts"),
            Some("/System/Library/Fonts/Supplemental".into()),
            Some("/System/Library/Fonts".into()),
            Some("/Library/Fonts".into()),
            // Calibri, Cambria and the others Word brings.
            Some("/Applications/Microsoft Word.app/Contents/Resources/DFonts".into()),
        ]
    } else if cfg!(target_os = "windows") {
        vec![
            under("LOCALAPPDATA", r"Microsoft\Windows\Fonts"),
            under("WINDIR", "Fonts"),
            under("LOCALAPPDATA", r"Microsoft\FontCache"),
        ]
    } else {
        vec![
            under("HOME", ".local/share/fonts"),
            Some("/usr/local/share/fonts".into()),
            Some("/usr/share/fonts".into()),
        ]
    };
    folders.into_iter().flatten().collect()
}

/// The family of the app's own font.
pub(super) const OWN: &str = "Gen Interface JP";

/// The family that docxide-pdf looks for after every other one, for a character that the font of its text does not have,
/// or text whose font the machine does not have.
const LAST_RESORT: &str = "Arial Unicode MS";
/// The font of that name, as macOS and Office bring it, in small letters.
const LAST_RESORT_FILES: &[&str] = &["arial unicode.ttf", "arialuni.ttf"];

/// The fonts of symbols that Word brings, in which it writes ● of a list or a ✓, and the names of their files in small
/// letters. Linux has none of them, and Windows not all of them without Office.
const SYMBOLS: [(&str, &[&str]); 5] = [
    ("Symbol", &["symbol.ttf"]),
    ("Wingdings", &["wingdings.ttf", "wingding.ttf"]),
    ("Wingdings 2", &["wingdings 2.ttf", "wingdng2.ttf"]),
    ("Wingdings 3", &["wingdings 3.ttf", "wingdng3.ttf"]),
    ("Webdings", &["webdings.ttf"]),
];

/// The families that docxide-pdf looks for a symbol in, where the font of the text has none, and that few machines have,
/// with the names of their files in small letters. It looks in the first after those that macOS, Windows and Word bring.
const OTHERS: [(&str, &[&str]); 2] = [
    (
        "Noto Sans Symbols 2",
        &["notosanssymbols2-regular.ttf", "notosanssymbols2-regular.otf"],
    ),
    ("Segoe UI Emoji", &["seguiemj.ttf"]),
];
/// The file of DejaVu Sans, which it looks in after all of those. It has all of [`LACKED`], as [`LAST_RESORT`] has.
const DEJAVU_FILES: &[&str] = &["dejavusans.ttf"];

/// What the app's own font has not of those that [`in_unicode`] tells, and ≒, which is typed in Japanese.
const LACKED: &str = "ℑ℘ℜ⇑⇓∗∼≒⋅☐☑☒☹☺➢";

/// The font of that name that macOS brings has its symbols at their places in Unicode alone, and docxide-pdf looks for
/// them where Word's has them: it finds few, and some are other ones.
const APPLES_SYMBOL: &str = "/System/Library/Fonts/Symbol.ttf";

/// The app's own font under the names of those that docxide-pdf looks for and the machine does not have in `folders`.
/// It is taken before the machine's own, which have more characters, as ☑ and those of Thai, and before `embedded`,
/// those in the file itself. As [`LAST_RESORT`] it draws Japanese where there is no other font for it; as one of
/// [`OTHERS`], the symbols that no other font has, in whose place there would be a box; as one of [`SYMBOLS`], what
/// docxide-pdf would draw a letter for.
pub(super) fn last_resort(folders: &[PathBuf], embedded: &[String]) -> Vec<Vec<u8>> {
    let files = files_in(folders);
    let lacks = |names: &[&str]| !names.iter().any(|name| files.contains(*name));
    let mut fonts = Vec::new();
    if lacks(LAST_RESORT_FILES) {
        fonts.extend(own_font(LAST_RESORT));
    }
    let embeds = |family: &str| embedded.iter().any(|its| its.eq_ignore_ascii_case(family));
    if let Some((family, _)) = OTHERS.iter().find(|(family, files)| lacks(files) && !embeds(family)) {
        fonts.push(others(family, lacks(LAST_RESORT_FILES) && lacks(DEJAVU_FILES)));
    }
    // The one in the file is taken for what is as bold and as slanted alone, and it is mostly a regular one: the app's is
    // then for the others. Apple's Symbol would be taken before it.
    let apples = folders
        .iter()
        .any(|folder| Path::new(APPLES_SYMBOL).starts_with(folder));
    let within = |family: &str| embeds(family) && !(apples && family == "Symbol");
    let lacking = SYMBOLS.iter().filter(|(_, files)| lacks(files));
    fonts.extend(lacking.map(|(family, _)| symbols(family, within(family))));
    fonts
}

/// The names of the files in `folders` but [`APPLES_SYMBOL`], and in the folders within them, in small letters.
fn files_in(folders: &[PathBuf]) -> HashSet<String> {
    let mut folders = folders.to_vec();
    let mut files = HashSet::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                folders.push(entry.path());
            } else if entry.path() != Path::new(APPLES_SYMBOL) {
                files.insert(entry.file_name().to_string_lossy().to_lowercase());
            }
        }
    }
    files
}

/// The app's own font as `family`, one of [`OTHERS`]: with its symbols alone, and those that look as [`LACKED`] if there
/// is no font that has these (`lacked`).
fn others(family: &str, lacked: bool) -> Vec<u8> {
    let own = Font::parse(GEN_INTERFACE_JP_FILES[0], 0).expect("the app's font is read");
    let symbols = ('\u{2010}'..='\u{2BFF}')
        .filter(|its| own.glyph_index(*its).is_some() || lacked && LACKED.contains(*its))
        .map(|its| (u32::from(its), its));
    with_characters(family, false, symbols)
}

/// Whether `character` is one that Word draws nothing for, but docxide-pdf a box, or the line that Arial has for it: those
/// that tell which way a text goes, or what it is joined to, and those that tell the form of the one before them.
pub(super) fn is_unseen(character: char) -> bool {
    matches!(
        character,
        '\u{61C}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{E0000}'..='\u{E0FFF}'
    )
}

/// The app's own font as `family`, one of [`SYMBOLS`], for all of its text or as the `bold` one: with what looks as each
/// of its symbols, or a square, and no letters.
fn symbols(family: &str, bold: bool) -> Vec<u8> {
    // A text can have them at the places of letters too, but for the space that ends no line.
    let places = (0x20..=0xFF).filter(|place| *place != 0xA0).chain(0xF020..=0xF0FF);
    with_characters(
        family,
        bold,
        places.map(|place| (place, in_unicode(family, place).unwrap_or('□'))),
    )
}

/// The app's own font as the regular or the bold one of `family`, with `characters` alone, in their order: where each
/// is, and which it looks as.
fn with_characters(family: &str, bold: bool, characters: impl IntoIterator<Item = (u32, char)>) -> Vec<u8> {
    let own = GEN_INTERFACE_JP_FILES[0];
    let font = Font::parse(own, 0).expect("the app's font is read");
    let glyph = |known: char| {
        // For those the font has not. A □ would be a ☑ that is not checked.
        let nearest = match known {
            '☐' => '□',
            '☑' => '✓',
            '☒' => '✗',
            '☺' => '\u{32e1}', // ㋡
            '➢' => '►',
            '∗' => '*',
            '⋅' => '·',
            '∼' => '~',
            '≒' => '≈',
            _ => known,
        };
        // What it draws of itself for one it has not is as ☒.
        [known, nearest, '□'].into_iter().find_map(|its| font.glyph_index(its))
    };
    let characters = characters.into_iter();
    let groups = characters.filter_map(|(place, known)| Some([place, place, glyph(known)?.into()]));
    let groups: Vec<u32> = groups.flatten().collect();
    // The table of characters: version 0, of 1 table, for Windows (3) in all of Unicode (10), at 12. That one is of the
    // format 12, as long as it is, for no language, of so many groups: from a character, to one, and what draws the first.
    let count = groups.len() as u32 / 3;
    let head: [u16; 6] = [0, 1, 3, 10, 0, 12];
    let table = [12 << 16, 16 + 12 * count, 0, count];
    let numbers = table.into_iter().chain(groups).flat_map(u32::to_be_bytes);
    let characters: Vec<u8> = head.into_iter().flat_map(u16::to_be_bytes).chain(numbers).collect();
    with_table(renamed(own, family, bold), b"cmap", &characters)
}

/// Whether `font` is one of [`SYMBOLS`].
pub(super) fn is_of_symbols(font: &str) -> bool {
    SYMBOLS.iter().any(|(family, _)| family.eq_ignore_ascii_case(font))
}

/// The character of any font which looks as what `font`, one of [`SYMBOLS`], has at `character`, if there is one. Of
/// those but Symbol, the ones of lists, of check boxes and of numbers, the arrows, and what Word writes for `:)`.
pub(super) fn in_unicode(font: &str, character: u32) -> Option<char> {
    let (family, _) = SYMBOLS.iter().find(|(family, _)| family.eq_ignore_ascii_case(font))?;
    // Where Word has them from 97 on, and before.
    let place = match character {
        0xF020..=0xF0FF => character - 0xF000,
        _ => character,
    };
    let nth = |first: char, from: u32| char::from_u32(u32::from(first) + place - from);
    Some(match (*family, place) {
        (_, 0x20) => ' ',
        // Few other fonts have the parts that a tall bracket is made of.
        ("Symbol", _) => symbol_to_unicode("Symbol", char::from_u32(place)?)
            .filter(|known| !('\u{2300}'..='\u{23FF}').contains(known))?,
        ("Wingdings", 0x28) => '☎',
        ("Wingdings", 0x46) => '☞',
        ("Wingdings", 0x4A) => '☺',
        ("Wingdings", 0x4C) => '☹',
        ("Wingdings", 0x6C) => '●',
        ("Wingdings", 0x6E) => '■',
        ("Wingdings", 0x6F..=0x72 | 0xA8) => '□',
        ("Wingdings", 0x73..=0x75 | 0x77) => '◆',
        ("Wingdings", 0x76) => '❖',
        ("Wingdings", 0x78 | 0xFD) => '☒',
        ("Wingdings", 0x80) => '⓪',
        ("Wingdings", 0x81..=0x8A) => nth('①', 0x81)?,
        ("Wingdings", 0x8B) => '⓿',
        ("Wingdings", 0x8C..=0x95) => nth('❶', 0x8C)?,
        ("Wingdings", 0x9F) => '•',
        ("Wingdings", 0xA1..=0xA3) => '○',
        ("Wingdings", 0xA4) => '◉',
        ("Wingdings", 0xA5) => '◎',
        ("Wingdings", 0xA7) => '▪',
        ("Wingdings", 0xAB) => '★',
        ("Wingdings", 0xD8) => '➢',
        ("Wingdings", 0xDF | 0xE7) => '←',
        ("Wingdings", 0xE0 | 0xE8) => '→',
        ("Wingdings", 0xE1 | 0xE9) => '↑',
        ("Wingdings", 0xE2 | 0xEA) => '↓',
        ("Wingdings", 0xE3 | 0xEB) => '↖',
        ("Wingdings", 0xE4 | 0xEC) => '↗',
        ("Wingdings", 0xE5 | 0xED) => '↙',
        ("Wingdings", 0xE6 | 0xEE) => '↘',
        ("Wingdings", 0xEF) => '⇦',
        ("Wingdings", 0xF0) => '⇨',
        ("Wingdings", 0xF1) => '⇧',
        ("Wingdings", 0xF2) => '⇩',
        ("Wingdings", 0xF3) => '↔',
        ("Wingdings", 0xF4) => '↕',
        ("Wingdings", 0xFB) => '✗',
        ("Wingdings", 0xFC) => '✓',
        ("Wingdings", 0xFE) => '☑',
        ("Wingdings 2", 0x4F) => '✗',
        ("Wingdings 2", 0x50) => '✓',
        ("Wingdings 2", 0x51 | 0x53 | 0x54) => '☒',
        ("Wingdings 2", 0x52) => '☑',
        ("Wingdings 2", 0x55 | 0x56) => '⊗',
        ("Wingdings 2", 0x69) => '⓪',
        ("Wingdings 2", 0x6A..=0x73) => nth('①', 0x6A)?,
        ("Wingdings 2", 0x74) => '⓿',
        ("Wingdings 2", 0x75..=0x7E) => nth('❶', 0x75)?,
        ("Wingdings 2", 0x95 | 0x96) => '•',
        ("Wingdings 2", 0x97 | 0x98) => '●',
        ("Wingdings 2", 0x99..=0x9C) => '○',
        ("Wingdings 2", 0x9D | 0x9E) => '◉',
        ("Wingdings 2", 0x9F) => '▪',
        ("Wingdings 2", 0xA1 | 0xA2) => '■',
        ("Wingdings 2", 0xA3..=0xA6) => '□',
        ("Wingdings 2", 0xA7..=0xAA) => '▣',
        ("Wingdings 2", 0xAB..=0xAE) => '◆',
        ("Wingdings 2", 0xAF) => '◇',
        ("Wingdings 2", 0xCD..=0xD3) => '✗',
        ("Wingdings 2", 0xE9 | 0xEA) => '★',
        ("Wingdings 3", 0x21 | 0x66) => '←',
        ("Wingdings 3", 0x22 | 0x67) => '→',
        ("Wingdings 3", 0x23 | 0x68) => '↑',
        ("Wingdings 3", 0x24 | 0x69) => '↓',
        ("Wingdings 3", 0x25 | 0x6A) => '↖',
        ("Wingdings 3", 0x26 | 0x6B) => '↗',
        ("Wingdings 3", 0x27 | 0x6C) => '↙',
        ("Wingdings 3", 0x28 | 0x6D) => '↘',
        ("Wingdings 3", 0x31) => '↔',
        ("Wingdings 3", 0x32) => '↕',
        ("Wingdings 3", 0x70 | 0x7E | 0x81) => '▲',
        ("Wingdings 3", 0x71 | 0x80 | 0x82) => '▼',
        ("Wingdings 3", 0x72) => '△',
        ("Wingdings 3", 0x73) => '▽',
        ("Wingdings 3", 0x74 | 0x7C | 0x83) => '◀',
        ("Wingdings 3", 0x75 | 0x7D | 0x84) => '▶',
        ("Wingdings 3", 0x76) => '◁',
        ("Wingdings 3", 0x77) => '▷',
        ("Webdings", 0x33) => '◀',
        ("Webdings", 0x34) => '▶',
        ("Webdings", 0x35) => '▲',
        ("Webdings", 0x36) => '▼',
        ("Webdings", 0x59) => '♥',
        ("Webdings", 0x61) => '✓',
        ("Webdings", 0x63) => '□',
        ("Webdings", 0x67) => '■',
        ("Webdings", 0x6E) => '●',
        ("Webdings", 0x72) => '✗',
        _ => return None,
    })
}

/// The app's own font, regular and bold, under the name `family`.
pub(super) fn own_font(family: &str) -> [Vec<u8>; 2] {
    let [regular, _, semibold] = GEN_INTERFACE_JP_FILES;
    [renamed(regular, family, false), renamed(semibold, family, true)]
}

/// The TrueType font `font` as the regular or the bold one of `family`.
fn renamed(font: &[u8], family: &str, bold: bool) -> Vec<u8> {
    // The table of names, with this one alone: version 0, of 1 name, the text at 18; for Windows (3) in Unicode (1) and
    // English (0x409), the family (1), as long as it is, from the start of the text.
    let name: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let head: [u16; 9] = [0, 1, 18, 3, 1, 0x409, 1, name.len() as u16, 0];
    let names: Vec<u8> = head.into_iter().flat_map(u16::to_be_bytes).chain(name).collect();
    let mut font = with_table(font.to_vec(), b"name", &names);
    // `fsSelection` of the table OS/2: bold (bit 5) or regular (bit 6).
    let metrics = record(&font, b"OS/2") + 8;
    let metrics = u32::from_be_bytes([font[metrics], font[metrics + 1], font[metrics + 2], font[metrics + 3]]) as usize;
    let style: u16 = if bold { 1 << 5 } else { 1 << 6 };
    font[metrics + 62..metrics + 64].copy_from_slice(&style.to_be_bytes());
    font
}

/// `font` with `table` in place of its table `tag`.
fn with_table(mut font: Vec<u8>, tag: &[u8; 4], table: &[u8]) -> Vec<u8> {
    font.resize(font.len().next_multiple_of(4), 0);
    let at = font.len() as u32;
    font.extend_from_slice(table);
    let record = record(&font, tag);
    font[record + 8..record + 12].copy_from_slice(&at.to_be_bytes());
    font[record + 12..record + 16].copy_from_slice(&(table.len() as u32).to_be_bytes());
    font
}

/// Where `font` tells of its table `tag`: the tag, a checksum, where the table is and how long, of 4 bytes each.
fn record(font: &[u8], tag: &[u8; 4]) -> usize {
    let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
    (0..tables)
        .map(|table| 12 + 16 * table)
        .find(|at| font[*at..].starts_with(tag))
        .expect("the app's font has the table")
}
