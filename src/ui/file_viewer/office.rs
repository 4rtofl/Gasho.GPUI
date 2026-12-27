// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What making a PDF of a file of Office takes, for the Viewer to show its pages ([`Reads::Pages`]), whichever of its
//! apps the file is of: the fonts to lay it out in, and how one with a password is told.
//!
//! [`Reads::Pages`]: super::formats::Reads::Pages

use std::env;
use std::path::PathBuf;

use docboss_cfb::CompoundFile;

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
/// The font of that name, as macOS and Office bring it.
const LAST_RESORT_FILES: [&str; 2] = ["Arial Unicode.ttf", "ARIALUNI.TTF"];

/// The app's own font under the name [`LAST_RESORT`], unless the machine has that one in one of `folders`: what draws
/// Japanese on a machine that has no font for it. The font of that name has more characters, as ☑ and those of Thai.
pub(super) fn last_resort(folders: &[PathBuf]) -> Vec<Vec<u8>> {
    let installed = |folder: &PathBuf| LAST_RESORT_FILES.iter().any(|file| folder.join(file).is_file());
    if folders.iter().any(installed) {
        Vec::new()
    } else {
        own_font(LAST_RESORT).into()
    }
}

/// The app's own font, regular and bold, under the name `family`.
pub(super) fn own_font(family: &str) -> [Vec<u8>; 2] {
    let [regular, _, semibold] = GEN_INTERFACE_JP_FILES;
    [renamed(regular, family, false), renamed(semibold, family, true)]
}

/// The TrueType font `font` as the regular or the bold one of `family`.
fn renamed(font: &[u8], family: &str, bold: bool) -> Vec<u8> {
    let mut font = font.to_vec();
    // The table of names, with this one alone: version 0, of 1 name, the text at 18; for Windows (3) in Unicode (1) and
    // English (0x409), the family (1), as long as it is, from the start of the text.
    let name: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let head: [u16; 9] = [0, 1, 18, 3, 1, 0x409, 1, name.len() as u16, 0];
    font.resize(font.len().next_multiple_of(4), 0);
    let at = font.len() as u32;
    font.extend(head.into_iter().flat_map(u16::to_be_bytes));
    font.extend_from_slice(&name);
    let names = record(&font, b"name");
    font[names + 8..names + 12].copy_from_slice(&at.to_be_bytes());
    font[names + 12..names + 16].copy_from_slice(&(18 + name.len() as u32).to_be_bytes());
    // `fsSelection` of the table OS/2: bold (bit 5) or regular (bit 6).
    let metrics = record(&font, b"OS/2") + 8;
    let metrics = u32::from_be_bytes([font[metrics], font[metrics + 1], font[metrics + 2], font[metrics + 3]]) as usize;
    let style: u16 = if bold { 1 << 5 } else { 1 << 6 };
    font[metrics + 62..metrics + 64].copy_from_slice(&style.to_be_bytes());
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
