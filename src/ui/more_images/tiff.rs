// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a TIFF says of its images: how many of them are pages, and, for gpui, whether it reads the first, which is the one
//! drawn, as it is.

use std::collections::HashSet;
use std::ops::Range;

#[cfg(not(target_os = "macos"))]
use super::image_size;
#[cfg(not(target_os = "macos"))]
use super::pixels::{MAX_PIXELS, MAX_SIDE};

/// `NewSubfileType`: what an image of the file is.
const KIND: usize = 254;
/// Of its bits, a smaller copy of another image (1), and a mask of another (4): neither is a page.
const NO_PAGE: usize = 1 | 4;

/// The most tags looked at of an image, and the most images of a file: a broken one may say there are any number, over
/// the same bytes.
const MAX_TAGS: usize = 256;
const MAX_IMAGES: usize = 10_000;

struct Tiff<'a> {
    bytes: &'a [u8],
    little: bool,
    /// Whether it is a BigTIFF, whose numbers are longer.
    big: bool,
}

impl<'a> Tiff<'a> {
    fn of(bytes: &'a [u8]) -> Option<Self> {
        let little = match bytes.get(..2)? {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        let mut tiff = Self {
            bytes,
            little,
            big: false,
        };
        tiff.big = tiff.number(2, 2)? == 43;
        Some(tiff)
    }

    fn number(&self, at: usize, size: usize) -> Option<usize> {
        let digits = self.bytes.get(at..at.checked_add(size)?)?;
        let join = |n: u64, digit: &u8| (n << 8) | u64::from(*digit);
        let number = if self.little {
            digits.iter().rev().fold(0, join)
        } else {
            digits.iter().fold(0, join)
        };
        usize::try_from(number).ok()
    }

    /// How long a tag is.
    fn entry(&self) -> usize {
        if self.big { 20 } else { 12 }
    }

    /// Where the tags of each image are, along the chain from each to the next, up to where it ends or breaks.
    fn images(&self) -> impl Iterator<Item = Range<usize>> {
        let (first, offset, tags) = if self.big { (8, 8, 8) } else { (4, 4, 2) };
        let mut at = self.number(first, offset).unwrap_or(0);
        let mut seen = HashSet::new();
        std::iter::from_fn(move || {
            if at == 0 || !seen.insert(at) {
                return None;
            }
            let start = at.checked_add(tags)?;
            let end = self.number(at, tags)?.checked_mul(self.entry())?.checked_add(start)?;
            at = self.number(end, offset)?;
            Some(start..end)
        })
        .take(MAX_IMAGES)
    }

    /// The first number of the tag `name`, of the image whose tags are at `tags`.
    fn tag(&self, tags: &Range<usize>, name: usize) -> Option<usize> {
        let tag = (tags.clone().step_by(self.entry()).take(MAX_TAGS)).find(|&tag| self.number(tag, 2) == Some(name))?;
        let size = match self.number(tag + 2, 2)? {
            1 => 1,
            3 => 2,
            4 => 4,
            16 => 8,
            _ => return None,
        };
        let value = if self.big { 12 } else { 8 };
        let count = self.number(tag + 4, value - 4)?;
        // They are in the tag, or it says where they are when they do not fit in it.
        let room = self.entry() - value;
        let at = if count.checked_mul(size).is_some_and(|all| all <= room) {
            tag + value
        } else {
            self.number(tag + value, room)?
        };
        self.number(at, size)
    }
}

pub(super) fn pages(bytes: &[u8]) -> usize {
    let count = |tiff: Tiff| {
        let page = |tags: &Range<usize>| tiff.tag(tags, KIND).is_none_or(|kind| kind & NO_PAGE == 0);
        tiff.images().filter(page).count()
    };
    Tiff::of(bytes).map_or(0, count).max(1)
}

/// Whether gpui reads the first image as it is, and leaves its colors multiplied by their alpha; or why it does not. The
/// tags are read by the crate gpui reads it with: a broken file may have others for one that reads them otherwise.
#[cfg(not(target_os = "macos"))]
pub(super) fn left_multiplied(bytes: &[u8]) -> Result<bool, String> {
    use ::tiff::TiffError;
    use ::tiff::decoder::{ChunkType, Decoder};
    use ::tiff::tags::{ByteOrder, Tag};

    const JPEG: u16 = 7;

    let why = |error: TiffError| error.to_string();
    let mut tiff = Decoder::new(std::io::Cursor::new(bytes)).map_err(why)?;
    let (width, height) = tiff.dimensions().map_err(why)?;
    let color = tiff.colortype().map_err(why)?;
    let tile = (tiff.get_chunk_type() == ChunkType::Tile).then(|| tiff.chunk_dimensions());
    let little = tiff.byte_order() == ByteOrder::LittleEndian;
    let mut first = |tag| tiff.find_tag_unsigned_vec::<u16>(tag).ok()??.first().copied();
    let samples = first(Tag::SamplesPerPixel).unwrap_or(1);

    // gpui makes room for all of it, here of up to 8 bytes a pixel, before it reads any, however large a broken file says it
    // is. So it does for a line of a tile, which may be wider than the image.
    let line = tile.map_or(width, |(tile, _)| tile.max(width)) as usize;
    let pixel = usize::from(samples) * usize::from(color.bit_depth()).div_ceil(8);
    let (side, pixels) = (line.max(height as usize), line.saturating_mul(height as usize));
    if side > MAX_SIDE || pixels > MAX_PIXELS || pixels.saturating_mul(pixel) > MAX_PIXELS * 8 {
        return Err(format!("its size is {width} × {height}, its tiles' {tile:?}"));
    }
    // 2 where the bits of each byte are the other way round, but in a JPEG.
    let of_jpegs = first(Tag::Compression) == Some(JPEG);
    if first(Tag::FillOrder) == Some(2) && !of_jpegs {
        return Err("gpui takes its bits the wrong way round".into());
    }
    // 2 where the samples of each kind are together, apart from the others.
    let together = first(Tag::PlanarConfiguration) == Some(2) && samples > 1;
    // It takes only the lowest tiles of the first kind to end with the image, and panics at those of the last.
    if together && tile.is_some_and(|(_, tile)| !height.is_multiple_of(tile)) {
        return Err("gpui does not find where its tiles end".into());
    }
    // It mixes up the pixels where they have samples that it leaves out, and each is written as how it differs from the one
    // before, which it then does not find. So it does where they are in tiles side by side: it writes what of a tile is past
    // the image over the start of the next line, and turns the bytes of that start with those of the tile.
    let left_out = !together && samples > color.num_samples();
    let differing = first(Tag::Predictor).is_some_and(|predictor| predictor != 1);
    let turned = color.bit_depth() > 8 && little != cfg!(target_endian = "little");
    let mixed = tile.is_some_and(|(tile, _)| tile < width && (turned || !width.is_multiple_of(tile)));
    if left_out && (differing || mixed) {
        return Err("gpui mixes up its samples".into());
    }
    // Whether the first sample that is no color is an alpha that the colors are multiplied by.
    let multiplied = first(Tag::ExtraSamples) == Some(1);

    // It reads all of the JPEG of each tile, or strip, however much larger than that it is, and as often as one is there.
    if of_jpegs {
        let (starts, lengths) = match tile {
            Some(_) => (Tag::TileOffsets, Tag::TileByteCounts),
            None => (Tag::StripOffsets, Tag::StripByteCounts),
        };
        let mut all = |tag| tiff.find_tag_unsigned_vec::<usize>(tag).map_err(why);
        let (starts, lengths) = (all(starts)?.unwrap_or_default(), all(lengths)?.unwrap_or_default());
        // What they have in common goes before each, without its end, and in the place of the start of each.
        let tables = tiff.get_tag_u8_vec(Tag::JPEGTables).unwrap_or_default();
        let start = if tables.is_empty() { 0 } else { 2 };
        let common = &tables[..tables.len().saturating_sub(2)];

        let read = (lengths.iter()).fold(0, |read: usize, &length| {
            read.saturating_add(length).saturating_add(common.len())
        });
        let (width, height) = tiff.chunk_dimensions();
        let fits = |(&at, &length): (&usize, &usize)| {
            let jpeg = bytes.get(at..).unwrap_or_default();
            let jpeg = jpeg[..length.min(jpeg.len())].get(start..).unwrap_or_default();
            image_size::jpeg(&[common, jpeg].concat()).is_some_and(|(across, down)| {
                across <= u64::from(width) && down <= u64::from(height) && across * down <= MAX_PIXELS as u64
            })
        };
        if read > MAX_PIXELS * 4 || !starts.iter().zip(&lengths).all(fits) {
            return Err("its JPEGs are larger than what they are of".into());
        }
    }
    Ok(multiplied)
}
