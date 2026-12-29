// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Composer file attachments: validation, MIME/kind classification, byte formatting and base64 encoding,
//! matching gasho-web's `ui/prompt-input.tsx` and `views/session.tsx`.

use std::borrow::Cow;
use std::collections::HashSet;
use std::fs::{File, Metadata};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use crate::i18n;
use crate::model;
use crate::state::{InputFile, MachineInfo, SessionInfo, SessionProfile};
use crate::transcript_group::is_shell_input;

/// Maximum number of files that can be attached to a single message (`maxFiles` on gasho-web).
pub const MAX_FILES: usize = 5;

/// Maximum size of a single attached file in bytes (`maxFileSizeMB = 10` on gasho-web).
pub const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;

/// Maximum total size of all files attached to a single message (`MAX_FILES_BYTES` on gasho-web).
pub const MAX_TOTAL_BYTES: usize = 10 * 1024 * 1024;

/// Maximum total pixel count (`width * height`) allowed before decoding a preview thumbnail: 400 MB as it is decoded,
/// off the UI thread, of which only the thumbnail is kept. A photo of [`MAX_FILE_BYTES`] has fewer; a file of few bytes
/// can tell of more.
pub const MAX_THUMBNAIL_PIXELS: u64 = 100_000_000;

/// Maximum encoded size and pixel count of an animated WebP decoded for a preview thumbnail: gpui decodes all its
/// frames, each as large as the picture.
const MAX_ANIMATED_THUMBNAIL: (usize, u64) = (4 * 1024 * 1024, 16_777_216);

/// Maximum edge length (in pixels) of a GPU preview thumbnail stored for the 36px attachment chip.
pub const THUMBNAIL_EDGE_PX: u32 = 96;

/// File category used to choose an icon on attachment preview chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Image,
    Pdf,
    Code,
    Data,
    Archive,
    File,
}

impl FileKind {
    /// Icon asset name in `ui::icons`.
    pub fn icon_name(self) -> &'static str {
        match self {
            FileKind::Image => "image",
            FileKind::Pdf => "file-text",
            FileKind::Code => "file-code",
            FileKind::Data => "table",
            FileKind::Archive => "file-archive",
            FileKind::File => "file-text",
        }
    }
}

/// Key used to skip re-attaching the exact same file from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DedupKey {
    pub name: String,
    pub size: usize,
    pub modified_ms: Option<u128>,
}

/// A file queued in the composer before being sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedFile {
    pub id: u64,
    pub name: String,
    pub size: usize,
    pub mime: Option<String>,
    pub dedup: Option<DedupKey>,
    pub bytes: Arc<Vec<u8>>,
}

/// Raw file read from disk or clipboard before validation and insertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingFile {
    pub name: String,
    pub mime: Option<String>,
    pub dedup: Option<DedupKey>,
    pub bytes: Vec<u8>,
}

/// Result of validating and adding one or more files to a queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddOutcome {
    pub added_ids: Vec<u64>,
    pub error: Option<String>,
}

/// Attachment list held by the composer (and preserved across session switches in drafts).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttachmentQueue {
    items: Vec<QueuedFile>,
    next_id: u64,
}

impl AttachmentQueue {
    pub fn items(&self) -> &[QueuedFile] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn total_bytes(&self) -> usize {
        self.items.iter().map(|f| f.size).sum()
    }

    pub fn ids(&self) -> Vec<u64> {
        self.items.iter().map(|f| f.id).collect()
    }

    pub fn names(&self) -> Vec<String> {
        self.items.iter().map(|f| f.name.clone()).collect()
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|f| f.id != id);
        self.items.len() != before
    }

    /// Removes the items whose ids match `ids` (used once a send succeeds without touching newly added files).
    pub fn remove_ids(&mut self, ids: &[u64]) {
        self.items.retain(|f| !ids.contains(&f.id));
    }

    /// Generates a non-colliding filename for a pasted clipboard image (`image.png`, `image-2.png`, ...).
    pub fn next_clipboard_name(&self, ext: &str) -> String {
        let base = format!("image.{ext}");
        if !self.items.iter().any(|f| f.name == base) {
            return base;
        }
        let mut n = 2usize;
        loop {
            let candidate = format!("image-{n}.{ext}");
            if !self.items.iter().any(|f| f.name == candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Validates and appends incoming files, returning inserted ids and an optional combined error notice.
    /// Already-queued errors from disk reading (`pre_errors`) are merged into the same summary.
    pub fn add_incoming(
        &mut self,
        incoming: Vec<IncomingFile>,
        pre_errors: Vec<String>,
        shell_mode: bool,
    ) -> AddOutcome {
        if shell_mode {
            return AddOutcome {
                added_ids: Vec::new(),
                error: Some(i18n::text("composer-attach-shell").into()),
            };
        }

        let mut problems = pre_errors;
        let mut added_ids = Vec::new();

        for file in incoming {
            let size = file.bytes.len();
            if size > MAX_FILE_BYTES {
                problems.push(too_large(&file.name));
                continue;
            }
            if let Some(ref key) = file.dedup
                && self.items.iter().any(|existing| existing.dedup.as_ref() == Some(key))
            {
                continue;
            }
            if self.items.len() >= MAX_FILES {
                problems.push(too_many_files());
                continue;
            }
            if self.total_bytes().saturating_add(size) > MAX_TOTAL_BYTES {
                problems.push(too_large_together());
                continue;
            }
            self.next_id += 1;
            let id = self.next_id;
            self.items.push(QueuedFile {
                id,
                name: file.name,
                size,
                mime: file.mime,
                dedup: file.dedup,
                bytes: Arc::new(file.bytes),
            });
            added_ids.push(id);
        }

        AddOutcome {
            added_ids,
            error: summarize_problems(&problems),
        }
    }

    /// Takes the files of `from` that fit beside those here, and leaves it the others: the ids those taken had, and
    /// have now. One that is here already is not left either.
    pub fn take_fitting(&mut self, from: &mut Self) -> Vec<(u64, u64)> {
        let mut taken = Vec::new();
        for mut file in std::mem::take(&mut from.items) {
            if file.dedup.is_some() && self.items.iter().any(|f| f.dedup == file.dedup) {
                continue;
            }
            if self.items.len() >= MAX_FILES || self.total_bytes().saturating_add(file.size) > MAX_TOTAL_BYTES {
                from.items.push(file);
                continue;
            }
            self.next_id += 1;
            taken.push((file.id, self.next_id));
            file.id = self.next_id;
            self.items.push(file);
        }
        taken
    }

    /// Encodes all queued files into protocol `InputFile` payloads.
    pub fn to_input_files(&self) -> Vec<InputFile> {
        self.items
            .iter()
            .map(|f| InputFile {
                name: f.name.clone(),
                data: base64_encode(&f.bytes),
            })
            .collect()
    }
}

/// Why another file is not attached: there are [`MAX_FILES`] already.
pub fn too_many_files() -> String {
    i18n::text_with("composer-attach-too-many", [("count", i18n::plain(MAX_FILES))])
}

/// Why the file `name` is not attached: it is over [`MAX_FILE_BYTES`].
pub fn too_large(name: &str) -> String {
    i18n::text_with(
        "composer-attach-too-large",
        [("name", name.into()), ("size", i18n::plain(megabytes(MAX_FILE_BYTES)))],
    )
}

/// Why another file is not attached: the files would be over [`MAX_TOTAL_BYTES`] together.
pub fn too_large_together() -> String {
    i18n::text_with(
        "composer-attach-too-large-together",
        [("size", i18n::plain(megabytes(MAX_TOTAL_BYTES)))],
    )
}

fn megabytes(bytes: usize) -> usize {
    bytes / (1024 * 1024)
}

fn unreadable(name: &str, error: &io::Error) -> String {
    i18n::text_with(
        "composer-attach-unreadable",
        [("name", name.into()), ("error", error.to_string().into())],
    )
}

/// Why what `meta` tells of, named `name`, cannot be attached: it is not a file, or too large a one.
fn refused(name: &str, meta: &Metadata) -> Option<String> {
    if meta.is_dir() {
        Some(i18n::text_with("composer-attach-folder", [("name", name.into())]))
    } else if !meta.is_file() {
        Some(i18n::text_with("composer-attach-not-a-file", [("name", name.into())]))
    } else {
        (meta.len() > MAX_FILE_BYTES as u64).then(|| too_large(name))
    }
}

/// Deduplicates error messages in insertion order and summarizes extra count as gasho-web does.
pub fn summarize_problems(problems: &[String]) -> Option<String> {
    let mut seen = HashSet::new();
    let mut uniq = Vec::new();
    for p in problems {
        if seen.insert(p.as_str()) {
            uniq.push(p.as_str());
        }
    }
    let first = uniq.first()?;
    if uniq.len() > 1 {
        Some(i18n::text_with(
            "composer-attach-problems",
            [("first", (*first).into()), ("count", i18n::plain(uniq.len() - 1))],
        ))
    } else {
        Some((*first).to_owned())
    }
}

/// Reads a local regular file from disk for attachment, capping bytes read to `MAX_FILE_BYTES + 1`.
pub fn read_local_file(path: &Path) -> Result<IncomingFile, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "file".to_owned());
    let meta = std::fs::metadata(path).map_err(|e| unreadable(&name, &e))?;
    if let Some(why) = refused(&name, &meta) {
        return Err(why);
    }
    let file = File::open(path).map_err(|e| unreadable(&name, &e))?;
    let mut bytes = Vec::with_capacity(meta.len().min(MAX_FILE_BYTES as u64) as usize);
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| unreadable(&name, &e))?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(too_large(&name));
    }
    let modified_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis());
    let mime = guess_mime(&name).map(str::to_owned);
    let dedup = Some(DedupKey {
        name: name.clone(),
        size: bytes.len(),
        modified_ms,
    });
    Ok(IncomingFile {
        name,
        mime,
        dedup,
        bytes,
    })
}

/// Reads local files up to the remaining count and total byte budgets so oversize batches never buffer excess bytes.
pub fn read_local_batch(
    paths: &[PathBuf],
    existing_count: usize,
    existing_bytes: usize,
    existing_dedup: &[DedupKey],
) -> (Vec<IncomingFile>, Vec<String>) {
    let mut accepted = Vec::new();
    let mut errors = Vec::new();
    let mut seen_dedup: Vec<DedupKey> = existing_dedup.to_vec();
    let mut count = existing_count;
    let mut total_bytes = existing_bytes;

    for path in paths {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "file".to_owned());
        let meta = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                errors.push(unreadable(&name, &e));
                continue;
            }
        };
        if let Some(why) = refused(&name, &meta) {
            errors.push(why);
            continue;
        }
        let modified_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis());
        let pre_dedup = DedupKey {
            name: name.clone(),
            size: meta.len() as usize,
            modified_ms,
        };
        if seen_dedup.iter().any(|k| k == &pre_dedup) {
            continue;
        }
        if count >= MAX_FILES {
            errors.push(too_many_files());
            continue;
        }
        if total_bytes.saturating_add(meta.len() as usize) > MAX_TOTAL_BYTES {
            errors.push(too_large_together());
            continue;
        }
        match read_local_file(path) {
            Ok(file) => {
                if total_bytes.saturating_add(file.bytes.len()) > MAX_TOTAL_BYTES {
                    errors.push(too_large_together());
                    continue;
                }
                if let Some(ref key) = file.dedup {
                    if seen_dedup.iter().any(|k| k == key) {
                        continue;
                    }
                    seen_dedup.push(key.clone());
                }
                count += 1;
                total_bytes += file.bytes.len();
                accepted.push(file);
            }
            Err(e) => errors.push(e),
        }
    }

    (accepted, errors)
}

/// Whether `session` on `machine` accepts file attachments (`files` feature + agent support): a chat's in Gasho Canary
/// only (the trial feature chat-attachments, [`crate::trial::CHAT_ATTACHMENTS`]).
pub fn allows_attachments(machine: &MachineInfo, session: &SessionInfo) -> bool {
    (session.profile != Some(SessionProfile::Chat) || crate::trial::CHAT_ATTACHMENTS)
        && machine.can_do(session.agent(), "files")
        && model::supports(&machine.features, "files")
}

/// Parses image pixel dimensions `(width, height)` from a PNG, JPEG, WebP, GIF, BMP, or TIFF header without decoding
/// pixel data.
pub fn image_dimensions(mime: Option<&str>, bytes: &[u8]) -> Option<(u32, u32)> {
    match mime.unwrap_or("").to_ascii_lowercase().as_str() {
        "image/png" => png_dimensions(bytes),
        "image/jpeg" | "image/jpg" => jpeg_dimensions(bytes),
        "image/webp" => webp_dimensions(bytes),
        "image/bmp" => bmp_dimensions(bytes),
        "image/gif" => gif_dimensions(bytes),
        "image/tiff" => tiff_dimensions(bytes),
        _ => None,
    }
}

fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != SIG || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}

fn bmp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 26 || &bytes[..2] != b"BM" {
        return None;
    }
    let header_size = u32::from_le_bytes(bytes[14..18].try_into().ok()?);
    if header_size >= 40 {
        let w = i32::from_le_bytes(bytes[18..22].try_into().ok()?).unsigned_abs();
        let h = i32::from_le_bytes(bytes[22..26].try_into().ok()?).unsigned_abs();
        Some((w, h))
    } else if header_size == 12 {
        let w = u16::from_le_bytes(bytes[18..20].try_into().ok()?) as u32;
        let h = u16::from_le_bytes(bytes[20..22].try_into().ok()?) as u32;
        Some((w, h))
    } else {
        None
    }
}

fn gif_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let sides = bytes
        .strip_prefix(b"GIF87a")
        .or_else(|| bytes.strip_prefix(b"GIF89a"))?;
    let side = |at: usize| Some(u32::from(u16::from_le_bytes(sides.get(at..at + 2)?.try_into().ok()?)));
    Some((side(0)?, side(2)?))
}

fn tiff_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let little = match bytes.get(..4)? {
        b"II*\0" => true,
        b"MM\0*" => false,
        _ => return None,
    };
    let short = |at: usize| {
        let of = bytes.get(at..)?.first_chunk()?;
        Some(if little {
            u16::from_le_bytes(*of)
        } else {
            u16::from_be_bytes(*of)
        })
    };
    let long = |at: usize| {
        let of = bytes.get(at..)?.first_chunk()?;
        Some(if little {
            u32::from_le_bytes(*of)
        } else {
            u32::from_be_bytes(*of)
        })
    };
    // The first directory: how many entries it has, then each in 12 bytes, its tag, type, count and value.
    let directory = long(4)? as usize;
    let entries = short(directory)?;
    let side = |tag: u16| {
        let entry = (0..usize::from(entries))
            .map(|i| directory + 2 + i * 12)
            .find(|&entry| short(entry) == Some(tag))?;
        match short(entry + 2)? {
            3 => short(entry + 8).map(u32::from),
            4 => long(entry + 8),
            _ => None,
        }
    };
    Some((side(256)?, side(257)?))
}

/// What a picture of a GIF begins with.
const GIF_PICTURE: u8 = 0x2c;

/// Where each block of a GIF after its header begins, as far as it can be read: its pictures and its extensions.
fn gif_blocks(bytes: &[u8]) -> impl Iterator<Item = usize> {
    // How long the colour table is that a field of flags tells of.
    let colours = |flags: u8| {
        if flags & 0x80 == 0 {
            0
        } else {
            3usize << ((flags & 7) + 1)
        }
    };
    // Where the blocks of data at `at` end: each its length and as many bytes, an empty one last.
    let after_data = move |mut at: usize| {
        loop {
            let length = usize::from(*bytes.get(at)?);
            at += 1 + length;
            if length == 0 {
                return Some(at);
            }
        }
    };
    let first = bytes.get(10).map(|&flags| 13 + colours(flags));
    std::iter::successors(first, move |&at| match *bytes.get(at)? {
        // An extension: its label, then its data.
        0x21 => after_data(at + 2),
        // The picture: where it goes, its colours, how its codes are written, then its data.
        GIF_PICTURE => after_data(at + 10 + colours(*bytes.get(at + 9)?) + 1),
        _ => None,
    })
}

/// The first frame of a GIF, as a GIF of its own; `None` of one cut short or with no frame.
pub fn first_gif_frame(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut blocks = gif_blocks(bytes);
    blocks.find(|&at| bytes.get(at) == Some(&GIF_PICTURE))?;
    let mut frame = bytes.get(..blocks.next()?)?.to_vec();
    frame.push(0x3b);
    Some(frame)
}

/// How many pixels an image has as gpui decodes it: those of all its frames, each as large as the picture. `None` when
/// its header does not tell.
pub fn decoded_pixels(mime: &str, bytes: &[u8]) -> Option<u64> {
    let (width, height) = image_dimensions(Some(mime), bytes)?;
    let frames = match mime {
        "image/gif" => gif_blocks(bytes)
            .filter(|&at| bytes.get(at) == Some(&GIF_PICTURE))
            .count(),
        "image/webp" if is_animated_webp(bytes) => webp_frames(bytes),
        _ => 1,
    };
    Some((u64::from(width) * u64::from(height)).saturating_mul(frames as u64))
}

/// How many frames an animated WebP has, as far as it can be read.
fn webp_frames(bytes: &[u8]) -> usize {
    // Each chunk: its name, how long it is, and as many bytes, one more after an odd number.
    std::iter::successors(Some(12_usize), |&at| {
        let length = u32::from_le_bytes(*bytes.get(at + 4..)?.first_chunk()?) as usize;
        at.checked_add(8)?.checked_add(length.checked_next_multiple_of(2)?)
    })
    .filter(|&at| bytes.get(at..).is_some_and(|chunk| chunk.starts_with(b"ANMF")))
    .count()
}

/// Whether a WebP tells of more than one frame.
fn is_animated_webp(bytes: &[u8]) -> bool {
    bytes.get(12..16) == Some(&b"VP8X"[..]) && bytes.get(20).is_some_and(|flags| flags & 0x02 != 0)
}

fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 30 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return None;
    }
    match &bytes[12..16] {
        b"VP8 " => {
            if bytes[23..26] != [0x9d, 0x01, 0x2a] {
                return None;
            }
            let w = (u16::from_le_bytes(bytes[26..28].try_into().ok()?) & 0x3fff) as u32;
            let h = (u16::from_le_bytes(bytes[28..30].try_into().ok()?) & 0x3fff) as u32;
            Some((w, h))
        }
        b"VP8L" => {
            if bytes[20] != 0x2f {
                return None;
            }
            let bits = u32::from_le_bytes(bytes[21..25].try_into().ok()?);
            let w = (bits & 0x3fff) + 1;
            let h = ((bits >> 14) & 0x3fff) + 1;
            Some((w, h))
        }
        b"VP8X" => {
            let w = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
            let h = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
            Some((w, h))
        }
        _ => None,
    }
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xff || bytes[1] != 0xd8 {
        return None;
    }
    let mut i = 2usize;
    while i + 1 < bytes.len() {
        while i < bytes.len() && bytes[i] != 0xff {
            i += 1;
        }
        while i < bytes.len() && bytes[i] == 0xff {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xd9 || marker == 0xda {
            break;
        }
        if marker == 0x01 || (0xd0..=0xd8).contains(&marker) {
            continue;
        }
        if i + 2 > bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            break;
        }
        let is_sof = matches!(
            marker,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf
        );
        if is_sof && seg_len >= 7 {
            let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
            let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            return Some((w, h));
        }
        i += seg_len;
    }
    None
}

/// Whether an attached image should be decoded for a preview thumbnail (bounds pixel count and format): an SVG always,
/// which is drawn only as large as the thumbnail.
pub fn should_decode_thumbnail(mime: Option<&str>, bytes: &[u8]) -> bool {
    if mime == Some("image/svg+xml") {
        return !bytes.is_empty();
    }
    let Some((w, h)) = image_dimensions(mime, bytes) else {
        return false;
    };
    let (max_bytes, max_pixels) = if is_animated_webp(bytes) {
        MAX_ANIMATED_THUMBNAIL
    } else {
        (MAX_FILE_BYTES, MAX_THUMBNAIL_PIXELS)
    };
    let pixels = u64::from(w) * u64::from(h);
    bytes.len() <= max_bytes && (1..=max_pixels).contains(&pixels)
}

/// Downsamples a GPUI BGRA8 frame to fit inside `max_edge × max_edge` and encodes it as a 24-bit BMP composited onto
/// `bg_rgb` (e.g. `0x222222`) so GPU preview textures stay tiny.
pub fn downsample_bgra_to_bmp(bgra: &[u8], width: u32, height: u32, max_edge: u32, bg_rgb: u32) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || max_edge == 0 {
        return None;
    }
    let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if bgra.len() < expected {
        return None;
    }
    let (dst_w, dst_h) = if width <= max_edge && height <= max_edge {
        (width, height)
    } else if width >= height {
        let h = ((height as u64 * max_edge as u64) / width as u64).max(1) as u32;
        (max_edge, h)
    } else {
        let w = ((width as u64 * max_edge as u64) / height as u64).max(1) as u32;
        (w, max_edge)
    };

    let bg_r = ((bg_rgb >> 16) & 0xff) as u64;
    let bg_g = ((bg_rgb >> 8) & 0xff) as u64;
    let bg_b = (bg_rgb & 0xff) as u64;

    let row_bytes = (dst_w as usize) * 3;
    let stride = (row_bytes + 3) & !3;
    let image_size = stride.checked_mul(dst_h as usize)?;
    let file_size = 54usize.checked_add(image_size)?;
    let mut out = vec![0u8; file_size];

    // BITMAPFILEHEADER (14 bytes)
    out[0..2].copy_from_slice(b"BM");
    out[2..6].copy_from_slice(&(file_size as u32).to_le_bytes());
    out[10..14].copy_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes)
    out[14..18].copy_from_slice(&40u32.to_le_bytes());
    out[18..22].copy_from_slice(&(dst_w as i32).to_le_bytes());
    out[22..26].copy_from_slice(&(dst_h as i32).to_le_bytes());
    out[26..28].copy_from_slice(&1u16.to_le_bytes());
    out[28..30].copy_from_slice(&24u16.to_le_bytes());
    out[34..38].copy_from_slice(&(image_size as u32).to_le_bytes());

    let src_w = width as u64;
    let src_h = height as u64;
    let dw = dst_w as u64;
    let dh = dst_h as u64;
    for dy in 0..dst_h {
        let y0 = ((dy as u64 * src_h) / dh) as usize;
        let y1 = ((((dy as u64 + 1) * src_h) / dh) as usize)
            .max(y0 + 1)
            .min(height as usize);
        // BMP rows are stored bottom-up.
        let dst_row = 54 + ((dst_h - 1 - dy) as usize) * stride;
        for dx in 0..dst_w {
            let x0 = ((dx as u64 * src_w) / dw) as usize;
            let x1 = ((((dx as u64 + 1) * src_w) / dw) as usize)
                .max(x0 + 1)
                .min(width as usize);
            let mut sum_b = 0u64;
            let mut sum_g = 0u64;
            let mut sum_r = 0u64;
            let mut count = 0u64;
            for sy in y0..y1 {
                let row_off = sy * (width as usize) * 4;
                for sx in x0..x1 {
                    let off = row_off + sx * 4;
                    let b = bgra[off] as u64;
                    let g = bgra[off + 1] as u64;
                    let r = bgra[off + 2] as u64;
                    let a = bgra[off + 3] as u64;
                    let inv = 255 - a;
                    sum_b += (b * a + bg_b * inv + 127) / 255;
                    sum_g += (g * a + bg_g * inv + 127) / 255;
                    sum_r += (r * a + bg_r * inv + 127) / 255;
                    count += 1;
                }
            }
            let p = dst_row + (dx as usize) * 3;
            out[p] = (sum_b / count) as u8;
            out[p + 1] = (sum_g / count) as u8;
            out[p + 2] = (sum_r / count) as u8;
        }
    }

    Some(out)
}

/// Why a shell command with files is not sent.
pub fn shell_takes_no_files() -> Cow<'static, str> {
    i18n::text("composer-attach-shell-remove")
}

/// Whether `text` is a shell input (`!`) with nothing after `!`.
pub fn empty_shell_input(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed.strip_prefix('!').is_some_and(|rest| rest.trim().is_empty())
}

/// Whether the send button should act as "Stop" instead of "Send" (gasho-web `prompt-input.tsx`).
pub fn is_stop_shown(busy: bool, managed: bool, text: &str, attachments_len: usize) -> bool {
    busy && managed && text.trim().is_empty() && attachments_len == 0
}

/// Validates whether a message with `text` and `attachments` can be sent now.
pub fn validate_send(text: &str, attachments: &AttachmentQueue, over_limit: bool) -> Result<(), Cow<'static, str>> {
    if over_limit {
        return Err(i18n::text("composer-too-long"));
    }
    let shell = is_shell_input(text);
    if shell {
        if empty_shell_input(text) {
            return Err("".into());
        }
        if !attachments.is_empty() {
            return Err(shell_takes_no_files());
        }
        return Ok(());
    }
    if text.trim().is_empty() && attachments.is_empty() {
        return Err("".into());
    }
    if attachments.total_bytes() > MAX_TOTAL_BYTES {
        let size = [("size", i18n::plain(megabytes(MAX_TOTAL_BYTES)))];
        return Err(i18n::text_with("composer-attach-too-large-to-send", size).into());
    }
    Ok(())
}

/// Whether the send button can be pressed (gasho-web `PromptInput` `sendable`): pressed on a shell command with files,
/// it says why it does not send them ([`validate_send`]).
pub fn can_send(text: &str, attachments_len: usize, over_limit: bool) -> bool {
    if over_limit {
        return false;
    }
    if is_shell_input(text) {
        !empty_shell_input(text)
    } else {
        !text.trim().is_empty() || attachments_len > 0
    }
}

/// Classifies a file into a preview kind, matching gasho-web's `kindOf`.
pub fn kind_of(name: &str, mime: Option<&str>) -> FileKind {
    let lower_mime = mime.unwrap_or("").to_ascii_lowercase();
    if lower_mime.starts_with("image/") {
        return FileKind::Image;
    }
    if lower_mime == "application/pdf" {
        return FileKind::Pdf;
    }
    let ext = extension_lower(name);
    match ext.as_deref() {
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "tif" | "tiff") => FileKind::Image,
        Some("pdf") => FileKind::Pdf,
        Some("zip" | "tar" | "gz" | "rar" | "7z") => FileKind::Archive,
        Some("csv" | "xls" | "xlsx" | "json" | "tsv") => FileKind::Data,
        Some(
            "ts" | "tsx" | "js" | "jsx" | "py" | "rb" | "go" | "rs" | "java" | "c" | "cpp" | "cs" | "php" | "sh"
            | "html" | "css" | "md" | "txt" | "yml" | "yaml" | "sql",
        ) => FileKind::Code,
        _ if lower_mime.starts_with("text/") => FileKind::Code,
        _ => FileKind::File,
    }
}

/// Guesses a MIME type from a filename extension (for image preview decoding and classification).
pub fn guess_mime(name: &str) -> Option<&'static str> {
    match extension_lower(name).as_deref()? {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "svg" => Some("image/svg+xml"),
        "bmp" => Some("image/bmp"),
        "tif" | "tiff" => Some("image/tiff"),
        "pdf" => Some("application/pdf"),
        "txt" | "md" | "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "sh" | "css" | "html" | "yml" | "yaml"
        | "sql" | "csv" | "tsv" => Some("text/plain"),
        "json" => Some("application/json"),
        _ => None,
    }
}

fn extension_lower(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let (_, ext) = base.rsplit_once('.')?;
    (!ext.is_empty()).then(|| ext.to_ascii_lowercase())
}

/// Formats a byte count for attachment chips, matching gasho-web's `formatBytes`.
pub fn format_bytes(n: usize) -> String {
    if n < 1024 {
        return i18n::bytes("number-bytes", &n.to_string());
    }
    if n < 1024 * 1024 {
        let kb = n as f64 / 1024.0;
        let kb = if n < 10240 {
            format!("{kb:.1}")
        } else {
            format!("{kb:.0}")
        };
        return i18n::bytes("number-kilobytes", &kb);
    }
    i18n::bytes("number-megabytes", &format!("{:.1}", n as f64 / 1024.0 / 1024.0))
}

/// Encodes `bytes` in standard Base64 (RFC 4648 with `=` padding).
pub fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

/// Returns the filename component of a slash- or backslash-separated remote path.
pub fn remote_file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).find(|n| !n.is_empty()).unwrap_or(path)
}

/// A file the user sent from Gasho: gasho-daemon saved it on the working server and mentioned it in the message, on a
/// line of its own, as `@path`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentAttachment<'a> {
    /// Where gasho-daemon saved it on the working server.
    pub path: &'a str,
    /// Its name as it was attached, without what gasho-daemon put before it to keep the names apart.
    pub name: &'a str,
}

/// The file a line of a message mentions, when the line is one of gasho-daemon's `@…/gasho/attachments/…`.
pub fn sent_attachment(line: &str) -> Option<SentAttachment<'_>> {
    let path = line.trim().strip_prefix('@')?;
    let slashed = path.replace('\\', "/");
    if path.contains(char::is_whitespace)
        || !(slashed.contains("/gasho/attachments/") || slashed.contains("/.gasho/attachments/"))
    {
        return None;
    }
    let file = remote_file_name(path);
    Some(SentAttachment {
        path,
        name: saved_name_tail(file).unwrap_or(file),
    })
}

/// The name in `20261210T123456-1-name`, as gasho-daemon saves a file.
fn saved_name_tail(file: &str) -> Option<&str> {
    let (stamp, rest) = file.split_once('-')?;
    let (sequence, name) = rest.split_once('-')?;
    let stamp_ok = stamp.len() == 15
        && stamp.as_bytes()[8] == b'T'
        && stamp[..8].bytes().chain(stamp[9..].bytes()).all(|b| b.is_ascii_digit());
    let sequence_ok = !sequence.is_empty() && sequence.bytes().all(|b| b.is_ascii_digit());
    (stamp_ok && sequence_ok && !name.is_empty()).then_some(name)
}

/// A piece of a message's text: what was typed, or the files sent with it, one after another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessagePart<'a> {
    Text(String),
    Files(Vec<SentAttachment<'a>>),
}

/// The text of a message, with the files sent from Gasho taken out of it in their places. Blank text between them is
/// dropped, so that files sent together stay together.
pub fn message_parts(text: &str) -> Vec<MessagePart<'_>> {
    let mut parts: Vec<MessagePart<'_>> = Vec::new();
    for line in text.split('\n') {
        match (sent_attachment(line), parts.last_mut()) {
            (Some(file), Some(MessagePart::Files(files))) => files.push(file),
            (Some(file), _) => parts.push(MessagePart::Files(vec![file])),
            (None, Some(MessagePart::Text(typed))) => {
                typed.push('\n');
                typed.push_str(line);
            }
            (None, _) => parts.push(MessagePart::Text(line.to_owned())),
        }
    }
    parts.retain(|part| !matches!(part, MessagePart::Text(typed) if typed.trim().is_empty()));
    let mut merged: Vec<MessagePart<'_>> = Vec::with_capacity(parts.len());
    for part in parts {
        match (part, merged.last_mut()) {
            (MessagePart::Files(more), Some(MessagePart::Files(files))) => files.extend(more),
            (part, _) => merged.push(part),
        }
    }
    merged
}
