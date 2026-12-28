// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is in a zip, a tar.gz or a 7z: the list of its files in their folders, and one of its files taken out. Only the
//! process that reads a file (`reader.rs`) runs this, and it writes nothing to the disk: a name in an archive, which may
//! be `../../a`, is only ever shown.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Cursor, Read, Write};

use encoding_rs::SHIFT_JIS;
use flate2::bufread::GzDecoder;
use gasho_gpui::local_time::{date_time, offset_seconds};
use serde::{Deserialize, Serialize};
use sevenz_rust2::{BlockDecoder, EncoderMethod, Password};
use zip::result::ZipError;
use zip::{ExtraField, SUPPORTED_COMPRESSION_METHODS, ZipArchive};

use super::formats::Contents;

#[cfg(test)]
mod tests;

/// The ids of why an archive, or a file in one, cannot be opened, for the app to say (`i18n::text`): this process does
/// not know the language it is in.
const PASSWORD: &str = "viewer-archive-password";
const BROKEN: &str = "viewer-archive-broken";
const BROKEN_FILE: &str = "viewer-archive-broken-file";
const NO_FILE: &str = "viewer-archive-no-file";
const UNSUPPORTED: &str = "viewer-archive-unsupported";
const SPLIT: &str = "viewer-archive-split";
const TOO_MUCH_MEMORY: &str = "viewer-archive-too-much-memory";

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
    /// The name as it is in the code page of Windows in the West, when it is not in UTF-8.
    western: Option<String>,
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

const GZIP: &[u8] = &[0x1f, 0x8b];

/// An archive is told by its first bytes, as other apps tell one of another's extension.
fn kind(bytes: &[u8]) -> Kind {
    if bytes.starts_with(GZIP) {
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

/// Writes the file of the number `part` ([`RowFile`]) to `to`, or gives the id of why it cannot be: something of it may
/// then have been written.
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

/// The number of `length` bytes at `at` in `bytes`, as a zip writes one.
fn number(bytes: &[u8], at: usize, length: usize) -> Option<usize> {
    let bytes = bytes.get(at..)?.get(..length)?;
    Some(
        bytes
            .iter()
            .rev()
            .fold(0_usize, |number, byte| (number << 8) | usize::from(*byte)),
    )
}

/// Where the record is that ends a zip: which part of a split one it is (at 4), how many files there are (at 8 and 10),
/// how long the list of them is (at 12) and where (at 16).
fn zip_end(bytes: &[u8]) -> Option<usize> {
    let last = bytes.len().checked_sub(22)?;
    // A comment may follow it.
    let first = last.saturating_sub(usize::from(u16::MAX));
    (first..=last).rev().find(|&at| bytes[at..].starts_with(b"PK\x05\x06"))
}

/// The zip `bytes` with how many files it has in the record of 64 bits, when it has more than its end can say and has no
/// such record: the Finder and `ditto` of macOS keep the last 16 bits of the number, and the crate reads that many.
fn counted(bytes: &[u8]) -> Option<Vec<u8>> {
    let end = zip_end(bytes)?;
    let (length, start) = (number(bytes, end + 12, 4)?, number(bytes, end + 16, 4)?);
    // Nothing is between the list and the end.
    let mut list = bytes.get(start..end).filter(|list| list.len() == length)?;
    let mut files = 0;
    while list.starts_with(b"PK\x01\x02") {
        let (name, extra, comment) = (number(list, 28, 2)?, number(list, 30, 2)?, number(list, 32, 2)?);
        list = list.get(46 + name + extra + comment..)?;
        files += 1;
    }
    if files <= usize::from(u16::MAX) {
        return None;
    }
    let mut counted = Vec::with_capacity(bytes.len() + 76);
    counted.extend_from_slice(&bytes[..end]);
    // The record, and the one that says where it is (4.3.14 and 4.3.15 of PKWARE's APPNOTE.TXT).
    counted.extend_from_slice(b"PK\x06\x06");
    counted.extend_from_slice(&44_u64.to_le_bytes());
    counted.extend_from_slice(&[45, 0, 45, 0]);
    counted.extend_from_slice(&[0; 8]);
    for number in [files, files, length, start] {
        counted.extend_from_slice(&(number as u64).to_le_bytes());
    }
    counted.extend_from_slice(b"PK\x06\x07");
    counted.extend_from_slice(&[0; 4]);
    counted.extend_from_slice(&(end as u64).to_le_bytes());
    counted.extend_from_slice(&1_u32.to_le_bytes());
    // The end then sends to them.
    let count = counted.len() + 8;
    counted.extend_from_slice(&bytes[end..]);
    counted[count..count + 4].fill(0xff);
    Some(counted)
}

fn zip_archive(bytes: &[u8]) -> Result<ZipArchive<Cursor<Cow<'_, [u8]>>>, &'static str> {
    let whole = counted(bytes).map_or(Cow::Borrowed(bytes), Cow::Owned);
    ZipArchive::new(Cursor::new(whole)).map_err(|error| {
        let part = zip_end(bytes).and_then(|end| number(bytes, end + 4, 2));
        // The largest number says that it is in the record of 64 bits.
        match part {
            Some(1..0xffff) => SPLIT,
            _ => zip_refusal(&error, BROKEN),
        }
    })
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
    let mut archive = zip_archive(bytes)?;
    (0..archive.len())
        .map(|part| {
            let changed = archive
                .by_index_raw(part)
                .ok()
                .and_then(|file| changed(file.extra_data_fields()));
            let file = archive
                .by_index_data(part)
                .map_err(|error| zip_refusal(&error, BROKEN))?;
            let name = file.name_raw().to_vec();
            Ok(Entry {
                utf8: file.flags().as_u16() & UTF8 != 0,
                western: std::str::from_utf8(&name)
                    .is_err()
                    .then(|| file.name().ok().map(Cow::into_owned))
                    .flatten(),
                name,
                // Some of those made on Windows have its own.
                separators: &['/', '\\'],
                // Its name says so, once it is known in which encoding it is: `表` ends as `\` does in Shift_JIS.
                folder: false,
                size: file.size(),
                modified: changed.and_then(here).or_else(|| {
                    // As the clock of the computer it was made on showed it.
                    let at = file.last_modified().filter(|at| at.is_valid())?;
                    Some(format!(
                        "{}/{}/{} {}:{:02}:{:02}",
                        at.year(),
                        at.month(),
                        at.day(),
                        at.hour(),
                        at.minute(),
                        at.second()
                    ))
                }),
                part,
            })
        })
        .collect()
}

/// When a file of a zip was changed, in seconds since the epoch, when the zip keeps it so.
fn changed<'a>(mut fields: impl Iterator<Item = &'a ExtraField>) -> Option<i64> {
    fields.find_map(|field| match field {
        ExtraField::ExtendedTimestamp(times) => times.mod_time().map(i64::from),
        ExtraField::Ntfs(times) => Some(from_1601(times.mtime())),
        // The older one of Info-ZIP, which the Finder and `ditto` of macOS write: when it was read, then changed.
        ExtraField::Custom(times) if times.header_id == 0x5855 => {
            number(&times.data, 4, 4).and_then(|at| i64::try_from(at).ok())
        }
        _ => None,
    })
}

/// `at`, in tenths of microseconds since 1601 as Windows counts, in seconds since the epoch.
fn from_1601(at: u64) -> i64 {
    (at / 10_000_000) as i64 - 11_644_473_600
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

/// What is in a gzip, which may be packed in parts one after another. What follows them is not read, as `gzip` does not.
struct Unpacked<'a>(GzDecoder<&'a [u8]>);

impl<'a> Unpacked<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self(GzDecoder::new(bytes))
    }
}

impl Read for Unpacked<'_> {
    fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
        loop {
            let read = self.0.read(to)?;
            let rest = *self.0.get_ref();
            if read > 0 || to.is_empty() || !rest.starts_with(GZIP) {
                return Ok(read);
            }
            self.0 = GzDecoder::new(rest);
        }
    }
}

/// The name and the size of a file with holes, as GNU tar and the `tar` of macOS keep one: the crate gives it another
/// name, and the size of what is kept. And whether where its holes are goes before its data (GNU.sparse 1.0), as
/// [`copy_with_holes`] reads it: GNU tar can still write the older ways.
fn with_holes<R: Read>(entry: &mut tar::Entry<'_, R>) -> Option<(Vec<u8>, u64, bool)> {
    let (mut first, mut name, mut size) = (false, None, None);
    for extension in entry.pax_extensions().ok()??.flatten() {
        match extension.key_bytes() {
            b"GNU.sparse.major" => first = extension.value_bytes() == b"1",
            b"GNU.sparse.name" => name = Some(extension.value_bytes().to_vec()),
            b"GNU.sparse.realsize" | b"GNU.sparse.size" => {
                size = extension.value().ok().and_then(|size| size.parse().ok());
            }
            _ => {}
        }
    }
    let size = size?;
    Some((name.unwrap_or_else(|| entry.path_bytes().into_owned()), size, first))
}

/// When the file was changed, in seconds since the epoch, by its extended header: the Python of macOS, 3.9, says it there
/// alone.
fn changed_by_pax<R: Read>(entry: &mut tar::Entry<'_, R>) -> Option<i64> {
    let at = (entry.pax_extensions().ok()??.flatten()).find(|extension| extension.key_bytes() == b"mtime")?;
    // With a fraction of a second.
    at.value().ok()?.split('.').next()?.parse().ok()
}

fn is_file(kind: tar::EntryType) -> bool {
    kind.is_file() || kind.is_contiguous() || kind.is_gnu_sparse()
}

/// Which entry of a tar.gz the file `name` is: the last of that name before the entry `end`.
fn file_named(bytes: &[u8], name: &[u8], end: usize) -> Option<usize> {
    let mut archive = tar::Archive::new(Unpacked::new(bytes));
    let mut found = None;
    for (part, entry) in archive.entries().ok()?.take(end).enumerate() {
        let mut entry = entry.ok()?;
        let named = match with_holes(&mut entry) {
            Some((of, ..)) => of == name,
            None => *entry.path_bytes() == *name,
        };
        if named && is_file(entry.header().entry_type()) {
            found = Some(part);
        }
    }
    found
}

/// Writes out such a file of `size` bytes from what is kept of it: how many runs of data it has, and where each is and
/// how long, a number to a line, in blocks of 512 bytes; then the data. Zeros are between them.
fn copy_with_holes(from: &mut dyn Read, size: u64, to: &mut dyn Write) -> Option<()> {
    let mut from = BufReader::new(from);
    let mut length = 0;
    let mut number = || {
        let mut line = String::new();
        length += Read::by_ref(&mut from).take(32).read_line(&mut line).ok()?;
        line.strip_suffix('\n')?.parse::<u64>().ok()
    };
    let count = number()?;
    let runs: Vec<(u64, u64)> = (0..count)
        .map(|_| Some((number()?, number()?)))
        .collect::<Option<_>>()?;
    let left = length.next_multiple_of(512) - length;
    io::copy(&mut Read::by_ref(&mut from).take(left as u64), &mut io::sink()).ok()?;

    let mut written = 0;
    // A hole may end the file.
    for (at, length) in runs.into_iter().chain([(size, 0)]) {
        io::copy(&mut io::repeat(0).take(at.checked_sub(written)?), to).ok()?;
        let copied = io::copy(&mut Read::by_ref(&mut from).take(length), to).ok()?;
        if copied != length {
            return None;
        }
        written = at.checked_add(length)?;
    }
    Some(())
}

fn tar_entries(bytes: &[u8]) -> Result<Vec<Entry>, &'static str> {
    let mut archive = tar::Archive::new(Unpacked::new(bytes));
    let mut entries = Vec::new();
    // Of the files so far. Another name of one of them, a hard link, says only which it is.
    let mut sizes: HashMap<Vec<u8>, u64> = HashMap::new();
    for (part, entry) in archive.entries().map_err(|_| BROKEN)?.enumerate() {
        let mut entry = entry.map_err(|_| BROKEN)?;
        // What `git archive` says of the whole archive.
        if entry.header().entry_type().is_pax_global_extensions() {
            continue;
        }
        let (name, mut size) = match with_holes(&mut entry) {
            Some((name, size, _)) => (name, size),
            None => (entry.path_bytes().into_owned(), entry.size()),
        };
        let changed = changed_by_pax(&mut entry);
        let header = entry.header();
        if is_file(header.entry_type()) {
            sizes.insert(name.clone(), size);
        } else if header.entry_type().is_hard_link() && size == 0 {
            size = (entry.link_name_bytes())
                .and_then(|of| sizes.get(&*of).copied())
                .unwrap_or(0);
        }
        entries.push(Entry {
            name,
            utf8: false,
            western: None,
            separators: &['/'],
            folder: header.entry_type().is_dir(),
            size,
            modified: changed
                .or_else(|| i64::try_from(header.mtime().ok()?).ok())
                .and_then(here),
            part,
        });
    }
    // The end of a gzip tells whether what is in it is as it was.
    io::copy(&mut archive.into_inner(), &mut io::sink()).map_err(|_| BROKEN)?;
    Ok(entries)
}

fn take_from_tar(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    let mut archive = tar::Archive::new(Unpacked::new(bytes));
    let mut entries = archive.entries().map_err(|_| BROKEN_FILE)?;
    let mut entry = entries.nth(part).and_then(Result::ok).ok_or(BROKEN_FILE)?;
    let kind = entry.header().entry_type();
    if kind.is_hard_link() && entry.size() == 0 {
        let of = entry.link_name_bytes().ok_or(NO_FILE)?;
        return take_from_tar(bytes, file_named(bytes, &of, part).ok_or(NO_FILE)?, to);
    }
    // A hard link may also be kept with the content of its file.
    if !is_file(kind) && !kind.is_hard_link() {
        return Err(NO_FILE);
    }
    match with_holes(&mut entry) {
        Some((_, size, true)) => return copy_with_holes(&mut entry, size, to).ok_or(BROKEN_FILE),
        Some(_) => return Err(UNSUPPORTED),
        None => {}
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
    let files = seven_z(bytes)?.files;
    Ok(files
        .into_iter()
        .enumerate()
        // Not one that tells which file an update takes away.
        .filter(|(_, file)| !file.is_anti_item)
        .map(|(part, file)| Entry {
            utf8: true,
            western: None,
            separators: &['/'],
            folder: file.is_directory,
            size: file.size,
            modified: file
                .has_last_modified_date
                .then(|| from_1601(file.last_modified_date.into()))
                .and_then(here),
            part,
            name: file.name.into_bytes(),
        })
        .collect())
}

fn take_from_seven_z(bytes: &[u8], part: usize, to: &mut dyn Write) -> Result<(), &'static str> {
    let archive = seven_z(bytes)?;
    let wanted = archive.files.get(part).ok_or(BROKEN_FILE)?;
    // An empty file has nothing to take out, nor under a password. py7zr keeps one as it keeps the others, with a size
    // of 0.
    if !wanted.has_stream || wanted.size == 0 {
        return Ok(());
    }
    if archive.is_file_encrypted(part) {
        return Err(PASSWORD);
    }
    // 7-Zip keeps what kind of file it is on Unix above the attributes Windows has.
    let unix = wanted.windows_attributes >> 16;
    if wanted.has_windows_attributes && wanted.windows_attributes & 0x8000 != 0 && unix & 0o170_000 == 0o120_000 {
        return Err(NO_FILE);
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
/// then in UTF-8 if all of them can be, in Shift_JIS, that of Windows in Japanese, if all of them can be in it, and
/// otherwise each as it can be read.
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
            } else if let Some(name) = entry.western.as_deref().filter(|_| !entry.utf8) {
                Cow::Borrowed(name)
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

/// Whether what is at `parts` is only what macOS keeps of another file of the archive, all of whose are `all`: `._a.txt`
/// beside `a.txt` as its `tar` makes it, and in a folder `__MACOSX` as its Finder does. Neither lists them.
fn of_macos(parts: &[&str], folder: bool, all: &HashSet<&[&str]>) -> bool {
    let apart = parts.first() == Some(&"__MACOSX");
    if folder {
        return apart;
    }
    let Some((name, folders)) = parts[usize::from(apart)..].split_last() else {
        return false;
    };
    match name.strip_prefix("._") {
        // Of `./`, the folder it was made in.
        Some(".") => all.contains(folders),
        Some(name) => all.contains(&[folders, &[name]].concat()[..]),
        None => false,
    }
}

/// `entries` in their folders. A folder that is only in the names of what it holds has its row too.
fn listing(entries: &[Entry]) -> Listing {
    let names = names(entries);
    let (mut files, mut size) = (0, 0_u64);
    let mut placed: Vec<(Place, &Entry)> = Vec::with_capacity(entries.len());
    let parts: Vec<Vec<&str>> = (entries.iter().zip(&names))
        .map(|(entry, name)| {
            name.split(entry.separators)
                .filter(|part| !part.is_empty() && *part != ".")
                .collect()
        })
        .collect();
    let all: HashSet<&[&str]> = parts.iter().map(Vec::as_slice).collect();
    for ((entry, name), parts) in entries.iter().zip(&names).zip(&parts) {
        // `./`, the folder it was made in.
        let Some(last) = parts.len().checked_sub(1) else {
            continue;
        };
        let folder = entry.folder || name.ends_with(entry.separators);
        if of_macos(parts, folder, &all) {
            continue;
        }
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
