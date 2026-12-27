// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What making a PDF of a file of Office takes, for the Viewer to show its pages ([`Reads::Pages`]), whichever of its
//! apps the file is of: the fonts to lay it out in, and how one with a password is told.
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use std::collections::BTreeSet;
use std::env;
use std::path::PathBuf;

use docboss_cfb::CompoundFile;
use fontdb::{Database, FaceInfo, Family, Query, Source, Style, Weight};
use ttf_parser::{Face, RawFace, Tag, name_id};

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

/// The fonts of this machine, by the names in them.
pub(super) struct Fonts(Database);

impl Fonts {
    pub(super) fn of_machine() -> Self {
        Self::of(font_folders())
    }

    /// Those in `folders`.
    pub(super) fn of(folders: Vec<PathBuf>) -> Self {
        let mut fonts = Database::new();
        for folder in folders {
            fonts.load_fonts_dir(folder);
        }
        Self(fonts)
    }

    /// The files of the font `name`, each with which of the fonts in it that is: its regular, its bold and their
    /// italics. None if the machine does not have it, or not as rpptx can put it in a PDF.
    pub(super) fn files(&self, name: &str) -> BTreeSet<(PathBuf, u32)> {
        [Weight::NORMAL, Weight::BOLD]
            .into_iter()
            .flat_map(|weight| [(weight, Style::Normal), (weight, Style::Italic)])
            .filter_map(|(weight, style)| self.face(name, weight, style))
            .filter_map(file_of)
            .collect()
    }

    /// The same, of the font that Office calls `name` and that is one of the weights of another for everything else:
    /// 「游ゴシック Light」 of 「游ゴシック」, say.
    pub(super) fn files_of_weight(&self, name: &str) -> BTreeSet<(PathBuf, u32)> {
        let is_called_so = |font: &[u8], index: u32| {
            Face::parse(font, index).is_ok_and(|face| {
                (face.names().into_iter())
                    .any(|its| its.name_id == name_id::FAMILY && its.to_string().is_some_and(|its| its == name))
            })
        };
        self.0
            .faces()
            .filter(|face| {
                face.families
                    .iter()
                    .any(|(family, _)| name.starts_with(family.as_str()))
            })
            .filter(|face| self.0.with_face_data(face.id, is_called_so) == Some(true))
            .filter(|face| self.fits_in_pdf(face))
            .filter_map(file_of)
            .collect()
    }

    /// Those of `characters` that the font `name` has: none if there are no [`Self::files`] of it.
    pub(super) fn drawn_by(&self, name: &str, characters: &BTreeSet<char>) -> BTreeSet<char> {
        self.face(name, Weight::NORMAL, Style::Normal)
            .and_then(|face| {
                self.0
                    .with_face_data(face.id, |font, index| drawn_by(font, index, characters))
            })
            .unwrap_or_default()
    }

    fn face(&self, name: &str, weight: Weight, style: Style) -> Option<&FaceInfo> {
        let face = self.0.query(&Query {
            families: &[Family::Name(name)],
            weight,
            style,
            ..Query::default()
        })?;
        self.0.face(face).filter(|face| self.fits_in_pdf(face))
    }

    /// Whether rpptx can put `face` in a PDF: not with its outlines in CFF2, as the Noto Sans CJK of Fedora, nor with
    /// pictures in place of outlines, as the emoji of macOS and those of Linux.
    fn fits_in_pdf(&self, face: &FaceInfo) -> bool {
        self.0.with_face_data(face.id, |font, index| {
            RawFace::parse(font, index).is_ok_and(|font| {
                [b"CFF2", b"CBDT", b"sbix"]
                    .iter()
                    .all(|table| font.table(Tag::from_bytes(table)).is_none())
            })
        }) == Some(true)
    }
}

fn file_of(face: &FaceInfo) -> Option<(PathBuf, u32)> {
    match &face.source {
        Source::File(file) => Some((file.clone(), face.index)),
        _ => None,
    }
}

/// Those of `characters` that `font`, the one at `index` of its file, has.
pub(super) fn drawn_by(font: &[u8], index: u32, characters: &BTreeSet<char>) -> BTreeSet<char> {
    let Ok(font) = Face::parse(font, index) else {
        return BTreeSet::new();
    };
    (characters.iter().copied())
        .filter(|character| font.glyph_index(*character).is_some())
        .collect()
}

/// The font at `index` of those in `file`, without the others: a file of more than one begins with 「ttcf」, and has how
/// many they are at 8 and where each is from 12 on, in 4 bytes each.
pub(super) fn alone(mut file: Vec<u8>, index: u32) -> Vec<u8> {
    let at = 12 + 4 * index as usize;
    if file.starts_with(b"ttcf") && file.len() >= at + 4 {
        file.copy_within(at..at + 4, 12);
        file[8..12].copy_from_slice(&1u32.to_be_bytes());
    }
    file
}

/// A family that docxide-pdf and rpptx look for after every other one, for Chinese, Japanese and Korean text whose font
/// the machine does not have.
pub(super) const LAST_RESORT: &str = "Arial Unicode MS";

/// The app's own font, regular and bold, under the name [`LAST_RESORT`]: what draws Japanese on a machine that has no
/// font for it.
pub(super) fn last_resort() -> [Vec<u8>; 2] {
    let [regular, _, semibold] = GEN_INTERFACE_JP_FILES;
    [
        renamed(regular, LAST_RESORT, false),
        renamed(semibold, LAST_RESORT, true),
    ]
}

/// The TrueType font `font` as the regular or the bold one of `family`.
pub(super) fn renamed(font: &[u8], family: &str, bold: bool) -> Vec<u8> {
    // The name for PostScript (6) too, without which fontdb takes no font.
    let style = if bold { "Bold" } else { "Regular" };
    let postscript = format!("{}-{style}", family.replace(' ', ""));
    let mut font = with_names(font, &[(1, family), (6, postscript.as_str())]);
    // `fsSelection` of the table OS/2: bold (bit 5) or regular (bit 6).
    let metrics = record(&font, b"OS/2") + 8;
    let metrics = u32::from_be_bytes([font[metrics], font[metrics + 1], font[metrics + 2], font[metrics + 3]]) as usize;
    let style: u16 = if bold { 1 << 5 } else { 1 << 6 };
    font[metrics + 62..metrics + 64].copy_from_slice(&style.to_be_bytes());
    font
}

/// The TrueType font `font` with `names` alone, each with what it is: its family (1), say.
pub(super) fn with_names(font: &[u8], names: &[(u16, &str)]) -> Vec<u8> {
    let mut font = font.to_vec();
    // The table of names, version 0, with their text after them, of 12 bytes each: for Windows (3) in Unicode (1) and
    // English (0x409).
    let count = names.len() as u16;
    let (mut head, mut text) = (vec![0, count, 6 + 12 * count], Vec::<u8>::new());
    for (id, name) in names {
        let from = text.len();
        text.extend(name.encode_utf16().flat_map(u16::to_be_bytes));
        head.extend([3, 1, 0x409, *id, (text.len() - from) as u16, from as u16]);
    }
    font.resize(font.len().next_multiple_of(4), 0);
    let at = font.len();
    font.extend(head.into_iter().flat_map(u16::to_be_bytes));
    font.extend(text);
    let long = font.len() - at;
    let table = record(&font, b"name");
    font[table + 8..table + 12].copy_from_slice(&(at as u32).to_be_bytes());
    font[table + 12..table + 16].copy_from_slice(&(long as u32).to_be_bytes());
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
