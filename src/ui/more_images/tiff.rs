// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a TIFF says of its images: how many of them are pages, and, for gpui, whether it reads the first, which is the one
//! drawn, as it is.

use std::collections::HashSet;
use std::ops::Range;

#[cfg(not(target_os = "macos"))]
use super::pixels::{MAX_PIXELS, MAX_SIDE};

/// `NewSubfileType`: what an image of the file is.
const KIND: usize = 254;
/// Of its bits, a smaller copy of another image (1), and a mask of another (4): neither is a page.
const NO_PAGE: usize = 1 | 4;
#[cfg(not(target_os = "macos"))]
const WIDTH: usize = 256;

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

    /// How many numbers the tag `name` has, of the image whose tags are at `tags`, and the first of them. Of a tag that is
    /// there more than once, the last that is of numbers, as gpui takes it.
    fn tag(&self, tags: &Range<usize>, name: usize) -> Option<(usize, usize)> {
        let named = |tag: usize| {
            let size = match self.number(tag + 2, 2)? {
                1 | 7 => 1,
                3 => 2,
                4 | 13 => 4,
                16 | 18 => 8,
                _ => return None,
            };
            (self.number(tag, 2)? == name).then_some((tag, size))
        };
        let (tag, size) = (tags.clone().step_by(self.entry()).take(MAX_TAGS))
            .rev()
            .find_map(named)?;
        let value = if self.big { 12 } else { 8 };
        let count = self.number(tag + 4, value - 4)?;
        // They are in the tag, or it says where they are when they do not fit in it.
        let room = self.entry() - value;
        let at = if count.checked_mul(size).is_some_and(|all| all <= room) {
            tag + value
        } else {
            self.number(tag + value, room)?
        };
        Some((count, self.number(at, size)?))
    }
}

pub(super) fn pages(bytes: &[u8]) -> usize {
    let count = |tiff: Tiff| {
        let page = |tags: &Range<usize>| tiff.tag(tags, KIND).is_none_or(|(_, kind)| kind & NO_PAGE == 0);
        tiff.images().filter(page).count()
    };
    Tiff::of(bytes).map_or(0, count).max(1)
}

/// Whether gpui reads the first image as it is, and leaves its colors multiplied by their alpha; or why it does not.
#[cfg(not(target_os = "macos"))]
pub(super) fn left_multiplied(bytes: &[u8]) -> Result<bool, String> {
    const HEIGHT: usize = 257;
    const BITS: usize = 258;
    const COMPRESSION: usize = 259;
    const JPEG: usize = 7;
    const PHOTOMETRIC: usize = 262;
    const WHITE_IS_ZERO: usize = 0;
    /// `FillOrder`: 2 where the bits of each byte are the other way round, but in a JPEG.
    const FILL_ORDER: usize = 266;
    const SAMPLES: usize = 277;
    /// `PlanarConfiguration`: whether the samples of each kind are together (2), apart from the others.
    const PLANAR: usize = 284;
    /// 1 where each is written as it is.
    const PREDICTOR: usize = 317;
    const TILE_WIDTH: usize = 322;
    const TILE_HEIGHT: usize = 323;
    /// `ExtraSamples`: of each sample that is no color, whether it is an alpha that the colors are multiplied by (1), one
    /// they are not (2), or anything else (0).
    const EXTRA: usize = 338;

    let tiff = Tiff::of(bytes).ok_or("it is no TIFF")?;
    let tags = tiff.images().next().ok_or("it has no image")?;
    if tags.len() > MAX_TAGS * tiff.entry() {
        return Err("it has too many tags".into());
    }
    let number = |name| tiff.tag(&tags, name).map(|(_, first)| first);
    let one = |name| number(name).unwrap_or(1);
    let (width, height) = number(WIDTH).zip(number(HEIGHT)).ok_or("it does not say its size")?;
    let tile = (number(TILE_WIDTH).unwrap_or(0), number(TILE_HEIGHT).unwrap_or(0));
    let samples = one(SAMPLES);

    // gpui makes room for all of it before it reads any, however large a broken file says it is, and then for its pixels,
    // of 4 bytes each. So it does for a line of a tile, which may be wider than the image.
    let line = width.max(tile.0);
    let pixel = samples.saturating_mul(one(BITS).div_ceil(8)).max(4);
    if line.max(height) > MAX_SIDE || line.saturating_mul(height).saturating_mul(pixel) > MAX_PIXELS * 4 {
        return Err(format!("its size is {width} × {height}, its tiles' width {}", tile.0));
    }
    if one(FILL_ORDER) == 2 && one(COMPRESSION) != JPEG {
        return Err("gpui takes its bits the wrong way round".into());
    }
    let together = one(PLANAR) == 2 && samples > 1;
    // It takes only the lowest tiles of the first kind to end with the image, and panics at those of the last.
    if together && tile.1 != 0 && !height.is_multiple_of(tile.1) {
        return Err("gpui does not find where its tiles end".into());
    }
    // It mixes up the pixels where they have samples that it leaves out, and each is written as how it differs from the one
    // before, which it then does not find. So it does where they are in tiles side by side: it writes what of a tile is past
    // the image over the start of the next line, and turns the bytes and the lights of that start with those of the tile.
    let (extra, alpha) = tiff.tag(&tags, EXTRA).unwrap_or_default();
    let left_out = !together && extra > usize::from(matches!(alpha, 1 | 2));
    let side_by_side = tile.0 != 0 && tile.0 < width;
    let turned = one(PHOTOMETRIC) == WHITE_IS_ZERO || (one(BITS) > 8 && tiff.little != cfg!(target_endian = "little"));
    let mixed = side_by_side && (!width.is_multiple_of(tile.0) || turned);
    if left_out && (mixed || one(PREDICTOR) != 1) {
        return Err("gpui mixes up its samples".into());
    }
    Ok(alpha == 1)
}
