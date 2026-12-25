// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a TIFF says of its images: how many of them are pages, and, for gpui, how large the first is, which is the one
//! drawn, and what its pixels are of.

use std::collections::HashSet;
use std::ops::Range;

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

    /// How many numbers the tag `name` has, of the image whose tags are at `tags`, and the first of them.
    fn tag(&self, tags: &Range<usize>, name: usize) -> Option<(usize, usize)> {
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

/// How wide and how high the first image is.
#[cfg(not(target_os = "macos"))]
pub(super) fn size(bytes: &[u8]) -> Option<(usize, usize)> {
    const HEIGHT: usize = 257;

    let tiff = Tiff::of(bytes)?;
    let tags = tiff.images().next()?;
    Some((tiff.tag(&tags, WIDTH)?.1, tiff.tag(&tags, HEIGHT)?.1))
}

/// What a pixel of the first image is of, as far as gpui does not mind it.
#[cfg(not(target_os = "macos"))]
pub(super) struct Samples {
    /// How many bytes they take.
    pub bytes: usize,
    /// Whether the colors are multiplied by their alpha.
    pub multiplied: bool,
    /// Whether gpui mixes up the pixels: they have samples that it leaves out, and either each is written as how it
    /// differs from the one before, which gpui then does not find, or they are in tiles side by side, which gpui then
    /// writes over each other.
    pub mixed: bool,
}

#[cfg(not(target_os = "macos"))]
pub(super) fn samples(bytes: &[u8]) -> Option<Samples> {
    const BITS: usize = 258;
    const SAMPLES: usize = 277;
    /// `PlanarConfiguration`: whether the samples of each kind are together (2), apart from the others.
    const PLANAR: usize = 284;
    const TILE_WIDTH: usize = 322;
    /// 1 where each is written as it is.
    const PREDICTOR: usize = 317;
    /// `ExtraSamples`: of each sample that is no color, whether it is an alpha that the colors are multiplied by (1), one
    /// they are not (2), or anything else (0).
    const EXTRA: usize = 338;

    let tiff = Tiff::of(bytes)?;
    let tags = tiff.images().next()?;
    let one = |name| tiff.tag(&tags, name).map_or(1, |(_, first)| first);
    let (extra, alpha) = tiff.tag(&tags, EXTRA).unwrap_or_default();
    let tiled = (tiff.tag(&tags, TILE_WIDTH)).is_some_and(|(_, tile)| tile < one(WIDTH));
    let left_out = one(PLANAR) != 2 && extra > usize::from(matches!(alpha, 1 | 2));
    Some(Samples {
        bytes: one(SAMPLES).saturating_mul(one(BITS).div_ceil(8)),
        multiplied: alpha == 1,
        mixed: left_out && (tiled || one(PREDICTOR) != 1),
    })
}
