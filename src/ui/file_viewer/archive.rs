// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is in a zip, a tar.gz or a 7z: the list of its files in their folders, and one of its files taken out. Only the
//! process that reads a file (`reader.rs`) runs this, and it writes nothing to the disk: a name in an archive, which may
//! be `../../a`, is only ever shown.

use std::io::{self, Cursor, Read, Write};

use encoding_rs::SHIFT_JIS;
use flate2::read::MultiGzDecoder;
use gasho_gpui::local_time::{date_time, offset_seconds};
use serde::{Deserialize, Serialize};
use sevenz_rust2::{BlockDecoder, EncoderMethod, Password};
use zip::result::ZipError;
use zip::{SUPPORTED_COMPRESSION_METHODS, ZipArchive};

use super::formats::Contents;

#[cfg(test)]
mod tests;

const PASSWORD: &str = "パスワードが付いているので、開けません。";
const BROKEN: &str = "ファイルを開けませんでした。圧縮ファイルとして読めません。壊れている可能性があります。";
const BROKEN_FILE: &str = "圧縮ファイルから取り出せませんでした。壊れている可能性があります。";
const NO_FILE: &str = "リンクなど、中身を持たないものなので、開けません。";
const UNSUPPORTED: &str = "対応していない方式で圧縮されているので、開けません。";
const TOO_MUCH_MEMORY: &str = "開くのに使うメモリーが多すぎるので、開けません。";

/// The most memory a 7z may ask for its dictionary, in KiB: half of what the process may hold (`reader.rs`).
const MAX_DICTIONARY: usize = 512 * 1024;
/// The longest list of an archive, as JSON: under the longest answer of the process (`reader.rs`).
const MAX_LIST: usize = 56 * 1024 * 1024;

/// The files of an archive in their folders: the folders before the files, each by name, as the file panel lists them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Listing {
    pub(super) rows: Vec<Row>,
    /// How many files it holds, and how large they are once taken out.
    pub(super) files: usize,
    pub(super) size: u64,
    /// There are more than `rows`.
    pub(super) cut: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Row {
    pub(super) name: String,
    /// How many folders it is in.
    pub(super) depth: usize,
    /// When it was last changed: "2026/12/14 9:07:05".
    pub(super) modified: Option<String>,
    /// None of a folder.
    pub(super) file: Option<RowFile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) struct RowFile {
    /// The number [`take`] takes it out by.
    pub(super) part: usize,
    pub(super) size: u64,
}

/// A file or a folder as its archive has it.
struct Entry {
    /// Its name after those of its folders, in the archive's encoding: UTF-8 for sure, or not (`utf8`).
    name: Vec<u8>,
    utf8: bool,
    /// What is between the names.
    separators: &'static [char],
    folder: bool,
    size: u64,
    modified: Option<String>,
    part: usize,
}

enum Kind {
    Zip,
    TarGz,
    SevenZ,
}

/// An archive is told by its first bytes, as other apps tell one of another's extension.
fn kind(bytes: &[u8]) -> Kind {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        Kind::TarGz
    } else if bytes.starts_with(b"7z\xbc\xaf\x27\x1c") {
        Kind::SevenZ
    } else {
        Kind::Zip
    }
}

/// The list of the files of an archive.
pub(super) fn read(bytes: Vec<u8>, _: usize) -> Contents {
    let entries = match kind(&bytes) {
        Kind::Zip => zip_entries(&bytes),
        Kind::TarGz => tar_entries(&bytes),
        Kind::SevenZ => seven_z_entries(&bytes),
    };
    match entries {
        Ok(entries) => Contents::Archive(listing(&entries)),
        Err(why) => Contents::Refused(why.to_owned()),
    }
}

/// Writes the file of the number `part` ([`RowFile`]) to `to`, or says why it cannot be: something of it may then have
/// been written.
pub(super) fn take(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    match kind(bytes) {
        Kind::Zip => take_from_zip(bytes, part, to),
        Kind::TarGz => take_from_tar(bytes, part, to),
        Kind::SevenZ => take_from_seven_z(bytes, part, to),
    }
}

fn copy(from: &mut dyn Read, size: u64, to: &mut dyn Write) -> Result<(), &'static str> {
    match io::copy(from, to) {
        Ok(copied) if copied == size => Ok(()),
        _ => Err(BROKEN_FILE),
    }
}

fn zip_archive(bytes: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>, &'static str> {
    ZipArchive::new(Cursor::new(bytes)).map_err(|error| zip_refusal(&error, BROKEN))
}

fn zip_refusal(error: &ZipError, broken: &'static str) -> &'static str {
    match error {
        ZipError::CompressionMethodNotSupported(_) | ZipError::UnsupportedArchive(_) => UNSUPPORTED,
        _ => broken,
    }
}

fn zip_entries(bytes: &[u8]) -> Result<Vec<Entry>, &'static str> {
    /// The mark of a name in UTF-8, among the flags of a file.
    const UTF8: u16 = 1 << 11;
    let archive = zip_archive(bytes)?;
    (0..archive.len())
        .map(|part| {
            let file = archive
                .by_index_data(part)
                .map_err(|error| zip_refusal(&error, BROKEN))?;
            Ok(Entry {
                name: file.name_raw().to_vec(),
                utf8: file.flags().as_u16() & UTF8 != 0,
                // Some of those made on Windows have its own.
                separators: &['/', '\\'],
                // Its name says so, once it is known in which encoding it is: `表` ends as `\` does in Shift_JIS.
                folder: false,
                size: file.size(),
                // As the clock of the computer it was made on showed it.
                modified: file.last_modified().filter(|at| at.is_valid()).map(|at| {
                    format!(
                        "{}/{}/{} {}:{:02}:{:02}",
                        at.year(),
                        at.month(),
                        at.day(),
                        at.hour(),
                        at.minute(),
                        at.second()
                    )
                }),
                part,
            })
        })
        .collect()
}

fn take_from_zip(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    let mut archive = zip_archive(bytes)?;
    {
        let file = archive
            .by_index_data(part)
            .map_err(|error| zip_refusal(&error, BROKEN_FILE))?;
        if file.encrypted() {
            return Err(PASSWORD);
        }
        if file.is_symlink() {
            return Err(NO_FILE);
        }
        // The crate tells this only as it reads the file, by an error that a broken one gives too.
        if !SUPPORTED_COMPRESSION_METHODS.contains(&file.compression()) {
            return Err(UNSUPPORTED);
        }
    }
    let mut file = archive
        .by_index(part)
        .map_err(|error| zip_refusal(&error, BROKEN_FILE))?;
    let size = file.size();
    copy(&mut file, size, to)
}

fn tar_entries(bytes: &[u8]) -> Result<Vec<Entry>, &'static str> {
    let mut archive = tar::Archive::new(MultiGzDecoder::new(bytes));
    let mut entries = Vec::new();
    for (part, entry) in archive.entries().map_err(|_| BROKEN)?.enumerate() {
        let entry = entry.map_err(|_| BROKEN)?;
        let header = entry.header();
        // What `git archive` says of the whole archive.
        if header.entry_type().is_pax_global_extensions() {
            continue;
        }
        entries.push(Entry {
            name: entry.path_bytes().into_owned(),
            utf8: false,
            separators: &['/'],
            folder: header.entry_type().is_dir(),
            size: entry.size(),
            modified: header.mtime().ok().and_then(|at| i64::try_from(at).ok()).and_then(here),
            part,
        });
    }
    Ok(entries)
}

fn take_from_tar(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    let mut archive = tar::Archive::new(MultiGzDecoder::new(bytes));
    let mut entries = archive.entries().map_err(|_| BROKEN_FILE)?;
    let mut entry = entries.nth(part).and_then(Result::ok).ok_or(BROKEN_FILE)?;
    let kind = entry.header().entry_type();
    if !(kind.is_file() || kind.is_contiguous() || kind.is_gnu_sparse()) {
        return Err(NO_FILE);
    }
    let size = entry.size();
    copy(&mut entry, size, to)
}

fn seven_z(bytes: &[u8]) -> Result<sevenz_rust2::Archive, &'static str> {
    sevenz_rust2::Archive::read_with_memory_limit(&mut Cursor::new(bytes), &Password::empty(), MAX_DICTIONARY)
        .map_err(|error| seven_z_refusal(&error, BROKEN))
}

fn seven_z_refusal(error: &sevenz_rust2::Error, broken: &'static str) -> &'static str {
    use sevenz_rust2::Error;
    match error {
        Error::PasswordRequired | Error::MaybeBadPassword(_) => PASSWORD,
        // What it says of the cipher built without it: the names of the files are under the password too.
        Error::UnsupportedCompressionMethod(method) if method == EncoderMethod::AES256_SHA256.name() => PASSWORD,
        Error::UnsupportedCompressionMethod(_)
        | Error::UnsupportedVersion { .. }
        | Error::ExternalUnsupported
        | Error::Unsupported(_) => UNSUPPORTED,
        Error::MaxMemLimited { .. } => TOO_MUCH_MEMORY,
        _ => broken,
    }
}

fn seven_z_entries(bytes: &[u8]) -> Result<Vec<Entry>, &'static str> {
    /// The seconds from 1601, which a 7z counts tenths of microseconds from, to 1970.
    const TO_1970: i64 = 11_644_473_600;
    let files = seven_z(bytes)?.files;
    Ok(files
        .into_iter()
        .enumerate()
        // Not one that tells which file an update takes away.
        .filter(|(_, file)| !file.is_anti_item)
        .map(|(part, file)| Entry {
            utf8: true,
            separators: &['/'],
            folder: file.is_directory,
            size: file.size,
            modified: file
                .has_last_modified_date
                .then(|| (u64::from(file.last_modified_date) / 10_000_000) as i64 - TO_1970)
                .and_then(here),
            part,
            name: file.name.into_bytes(),
        })
        .collect())
}

fn take_from_seven_z(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    let archive = seven_z(bytes)?;
    let wanted = archive.files.get(part).ok_or(BROKEN_FILE)?;
    if archive.is_file_encrypted(part) {
        return Err(PASSWORD);
    }
    // 7-Zip keeps what kind of file it is on Unix above the attributes Windows has.
    let unix = wanted.windows_attributes >> 16;
    if wanted.has_windows_attributes && wanted.windows_attributes & 0x8000 != 0 && unix & 0o170_000 == 0o120_000 {
        return Err(NO_FILE);
    }
    if !wanted.has_stream {
        // An empty file has nothing to take out.
        return Ok(());
    }
    let block = archive
        .stream_map
        .file_block_index
        .get(part)
        .copied()
        .flatten()
        .ok_or(BROKEN_FILE)?;
    let mut taken = Err(BROKEN_FILE);
    BlockDecoder::new(1, block, &archive, &Password::empty(), &mut Cursor::new(bytes))
        .for_each_entries(&mut |entry, from| {
            // Those before it are compressed with it, and are read past.
            if !std::ptr::eq(entry, wanted) {
                return Ok(true);
            }
            taken = copy(from, entry.size, to);
            Ok(false)
        })
        .map_err(|error| seven_z_refusal(&error, BROKEN_FILE))?;
    taken
}

/// `at` (seconds since the epoch) as the clock of this computer shows it; none of an archive that keeps no times.
fn here(at: i64) -> Option<String> {
    (at > 0).then(|| date_time(at as f64 * 1000., offset_seconds(at)))
}

/// The names of `entries`. A zip may not say which encoding they are in, that of the computer it was made on: they are
/// then in UTF-8 if all of them can be, and in Shift_JIS, that of Windows in Japanese, if all of them can be in it.
fn names(entries: &[Entry]) -> Vec<String> {
    let unmarked = || entries.iter().filter(|entry| !entry.utf8).map(|entry| &entry.name[..]);
    let shift_jis = unmarked().any(|name| std::str::from_utf8(name).is_err())
        && unmarked().all(|name| {
            SHIFT_JIS
                .decode_without_bom_handling_and_without_replacement(name)
                .is_some()
        });
    entries
        .iter()
        .map(|entry| {
            let name = if shift_jis && !entry.utf8 {
                SHIFT_JIS.decode_without_bom_handling(&entry.name).0
            } else {
                String::from_utf8_lossy(&entry.name)
            };
            // A line's end would take the row's height.
            name.replace(char::is_control, "\u{fffd}")
        })
        .collect()
}

/// Where a file or a folder is: each of its folders and itself, as they are put in order, whether it is a file first.
type Place<'a> = Vec<(bool, String, &'a str)>;

/// `entries` in their folders. A folder that is only in the names of what it holds has its row too.
fn listing(entries: &[Entry]) -> Listing {
    let names = names(entries);
    let (mut files, mut size) = (0, 0_u64);
    let mut placed: Vec<(Place, &Entry)> = Vec::with_capacity(entries.len());
    for (entry, name) in entries.iter().zip(&names) {
        let parts: Vec<&str> = name
            .split(entry.separators)
            .filter(|part| !part.is_empty() && *part != ".")
            .collect();
        // `./`, the folder it was made in.
        let Some(last) = parts.len().checked_sub(1) else {
            continue;
        };
        let folder = entry.folder || name.ends_with(entry.separators);
        if !folder {
            files += 1;
            size = size.saturating_add(entry.size);
        }
        let place = (parts.iter().enumerate())
            .map(|(at, part)| (at == last && !folder, part.to_lowercase(), *part))
            .collect();
        placed.push((place, entry));
    }
    // A folder comes before what it holds.
    placed.sort_by(|(a, _), (b, _)| a.cmp(b));

    let mut rows = Rows {
        rows: Vec::new(),
        left: MAX_LIST,
        cut: false,
    };
    // The folders the last row is in, or is.
    let mut within: Vec<&str> = Vec::new();
    for (place, entry) in &placed {
        let file = place.last().is_some_and(|(file, ..)| *file);
        let folders = &place[..place.len() - usize::from(file)];
        let same = (within.iter().zip(folders))
            .take_while(|(name, folder)| **name == folder.2)
            .count();
        within.truncate(same);
        for (at, &(_, _, name)) in folders.iter().enumerate().skip(same) {
            let own = !file && at + 1 == folders.len();
            rows.add(name, within.len(), entry.modified.as_ref().filter(|_| own), None);
            within.push(name);
        }
        if let Some(&(true, _, name)) = place.last() {
            let file = RowFile {
                part: entry.part,
                size: entry.size,
            };
            rows.add(name, within.len(), entry.modified.as_ref(), Some(file));
        }
        if rows.cut {
            break;
        }
    }
    Listing {
        rows: rows.rows,
        files,
        size,
        cut: rows.cut,
    }
}

struct Rows {
    rows: Vec<Row>,
    /// How much longer the list may be as JSON.
    left: usize,
    cut: bool,
}

impl Rows {
    fn add(&mut self, name: &str, depth: usize, modified: Option<&String>, file: Option<RowFile>) {
        // What is around a name is shorter than this, and a `"` in it takes two bytes.
        let length = 160 + 2 * name.len();
        if self.cut || length > self.left {
            self.cut = true;
            return;
        }
        self.left -= length;
        self.rows.push(Row {
            name: name.to_owned(),
            depth,
            modified: modified.cloned(),
            file,
        });
    }
}
