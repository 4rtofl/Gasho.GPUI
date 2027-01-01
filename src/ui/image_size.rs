// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How much an image holds once it is decoded, told from its headers alone. gpui decodes an image to four bytes a pixel,
//! and all the frames of a moving one at once, however large its headers say it is: one of a few bytes from a page or a
//! comment can ask for all the memory there is. One of more than [`MOST`] is not decoded in Gasho Canary.

use gasho_gpui::markdown;
use gpui::ImageFormat;

/// The most an image may hold decoded, its frames together: 256 MiB.
pub(super) const MOST: u64 = 256 << 20;

/// `bytes`, an image of `format`, to be decoded: [`bounded`] in Gasho Canary, and in Gasho as they are.
pub(super) fn to_decode(format: ImageFormat, bytes: Vec<u8>) -> Option<Vec<u8>> {
    if markdown::BOUNDED {
        bounded(format, bytes)
    } else {
        Some(bytes)
    }
}

/// `bytes`, an image of `format`, as it may be decoded: a GIF that moves for too long as its first frame alone. None
/// where it holds too much, or nothing, or does not say how large it is. An SVG is left to its renderer, which bounds
/// what it draws.
fn bounded(format: ImageFormat, mut bytes: Vec<u8>) -> Option<Vec<u8>> {
    let size = match format {
        ImageFormat::Png => png(&bytes),
        ImageFormat::Jpeg => jpeg(&bytes),
        ImageFormat::Webp => webp(&bytes),
        ImageFormat::Bmp => bmp(&bytes),
        ImageFormat::Tiff => tiff(&bytes),
        ImageFormat::Ico => ico(&bytes),
        ImageFormat::Pnm => pnm(&bytes),
        ImageFormat::Gif => {
            let gif = gif(&bytes)?;
            if !fits(gif.all) {
                bytes.truncate(gif.first_ends.filter(|_| fits(gif.first))?);
                // The end of a GIF.
                bytes.push(0x3b);
            }
            Some((gif.first, 1))
        }
        ImageFormat::Svg => return Some(bytes),
    }?;
    fits(size.0.saturating_mul(size.1)).then_some(bytes)
}

/// Whether so many pixels are some, and not too many.
fn fits(pixels: u64) -> bool {
    pixels > 0 && pixels.saturating_mul(4) <= MOST
}

fn part(bytes: &[u8], at: usize, count: usize) -> Option<&[u8]> {
    bytes.get(at..)?.get(..count)
}

/// The number of `count` bytes at `at`, the least first.
fn le(bytes: &[u8], at: usize, count: usize) -> Option<u64> {
    let bytes = part(bytes, at, count)?;
    Some(bytes.iter().rev().fold(0, |all, &byte| (all << 8) | u64::from(byte)))
}

/// The number of `count` bytes at `at`, the greatest first.
fn be(bytes: &[u8], at: usize, count: usize) -> Option<u64> {
    let bytes = part(bytes, at, count)?;
    Some(bytes.iter().fold(0, |all, &byte| (all << 8) | u64::from(byte)))
}

fn larger(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    (a.0.max(b.0), a.1.max(b.1))
}

fn png(bytes: &[u8]) -> Option<(u64, u64)> {
    (part(bytes, 0, 8)? == b"\x89PNG\r\n\x1a\n").then_some(())?;
    Some((be(bytes, 16, 4)?, be(bytes, 20, 4)?))
}

pub(super) fn jpeg(bytes: &[u8]) -> Option<(u64, u64)> {
    (part(bytes, 0, 2)? == [0xff, 0xd8]).then_some(())?;
    let mut size = None;
    let mut at = 2;
    // Its segments, up to its first scan: `ff`, what it is, and how long it is.
    while let Some(&byte) = bytes.get(at) {
        at += 1;
        if byte != 0xff {
            continue;
        }
        while bytes.get(at) == Some(&0xff) {
            at += 1;
        }
        let Some(&marker) = bytes.get(at) else { break };
        at += 1;
        match marker {
            0xda => break,
            0x00 | 0x01 | 0xd0..=0xd9 => continue,
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                let said = (be(bytes, at + 5, 2)?, be(bytes, at + 3, 2)?);
                size = Some(larger(size.unwrap_or_default(), said));
            }
            _ => {}
        }
        at += be(bytes, at, 2)? as usize;
    }
    size
}

struct Gif {
    /// The pixels of its first frame, and of all of them together.
    first: u64,
    all: u64,
    /// Where its first frame ends.
    first_ends: Option<usize>,
}

fn gif(bytes: &[u8]) -> Option<Gif> {
    (part(bytes, 0, 3)? == b"GIF").then_some(())?;
    let screen = le(bytes, 6, 2)? * le(bytes, 8, 2)?;
    let table = |flags: u8| -> usize { if flags & 0x80 != 0 { 3 << ((flags & 7) + 1) } else { 0 } };
    // The blocks of data, each after its length, up to an empty one.
    let blocks = |mut at: usize| -> Option<usize> {
        loop {
            let length = usize::from(*bytes.get(at)?);
            at += 1 + length;
            if length == 0 {
                return Some(at);
            }
        }
    };
    let mut gif = Gif {
        first: 0,
        all: 0,
        first_ends: None,
    };
    let mut at = Some(13 + table(*bytes.get(10)?));
    while let Some(start) = at {
        at = match bytes.get(start) {
            Some(0x21) => blocks(start + 2),
            Some(0x2c) => {
                // Each frame is as large as the screen, and read into one as large as it says it is.
                let own = le(bytes, start + 5, 2)? * le(bytes, start + 7, 2)?;
                let pixels = if screen == 0 { 0 } else { screen.max(own) };
                let ends = blocks(start + 11 + table(*bytes.get(start + 9)?));
                if gif.all == 0 {
                    (gif.first, gif.first_ends) = (pixels, ends);
                }
                gif.all += pixels;
                ends
            }
            _ => None,
        };
    }
    Some(gif)
}

/// The pixels of a frame of it, and how many it has.
fn webp(bytes: &[u8]) -> Option<(u64, u64)> {
    (part(bytes, 0, 4)? == b"RIFF" && part(bytes, 8, 4)? == b"WEBP").then_some(())?;
    let (mut size, mut frames) = ((0, 0), 0);
    let mut at = 12;
    while let (Some(name), Some(length)) = (part(bytes, at, 4), le(bytes, at + 4, 4)) {
        let data = at + 8;
        let less_one = |at: usize| -> Option<(u64, u64)> { Some((le(bytes, at, 3)? + 1, le(bytes, at + 3, 3)? + 1)) };
        let said = match name {
            b"VP8X" => less_one(data + 4),
            b"VP8 " => (le(bytes, data + 6, 2).zip(le(bytes, data + 8, 2))).map(|(w, h)| (w & 0x3fff, h & 0x3fff)),
            b"VP8L" => le(bytes, data + 1, 4).map(|bits| ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)),
            b"ANMF" => {
                frames += 1;
                less_one(data + 6)
            }
            _ => None,
        };
        size = larger(size, said.unwrap_or_default());
        let Some(next) = (usize::try_from(length + (length & 1)).ok()).and_then(|length| data.checked_add(length))
        else {
            break;
        };
        at = next;
    }
    Some((size.0 * size.1, frames.max(1)))
}

/// A side as a BMP says it: under 0, counted from the other end.
fn side(said: u64) -> u64 {
    u64::from((said as u32 as i32).unsigned_abs())
}

fn bmp(bytes: &[u8]) -> Option<(u64, u64)> {
    match le(bytes, 14, 4)? {
        12 => Some((le(bytes, 18, 2)?, le(bytes, 20, 2)?)),
        _ => Some((side(le(bytes, 18, 4)?), side(le(bytes, 22, 4)?))),
    }
}

/// The largest of its images: each a PNG, or a BMP without the start of its file.
fn ico(bytes: &[u8]) -> Option<(u64, u64)> {
    let mut size = None;
    for n in 0..le(bytes, 4, 2)? as usize {
        let at = usize::try_from(le(bytes, 6 + 16 * n + 12, 4)?).ok()?;
        let image = bytes.get(at..)?;
        let said = match png(image) {
            Some(said) => said,
            None => (side(le(image, 4, 4)?), side(le(image, 8, 4)?)),
        };
        size = Some(larger(size.unwrap_or_default(), said));
    }
    size
}

/// What the tags of its first image say.
fn tiff(bytes: &[u8]) -> Option<(u64, u64)> {
    let read = match part(bytes, 0, 4)? {
        b"II*\0" => le,
        b"MM\0*" => be,
        _ => return None,
    };
    let at = usize::try_from(read(bytes, 4, 4)?).ok()?;
    let tags = bytes.get(at..)?;
    let mut size = (0, 0);
    for n in 0..read(tags, 0, 2)? as usize {
        let at = 2 + 12 * n;
        let value = match read(tags, at + 2, 2)? {
            3 => read(tags, at + 8, 2)?,
            _ => read(tags, at + 8, 4)?,
        };
        match read(tags, at, 2)? {
            256 => size.0 = value.max(size.0),
            257 => size.1 = value.max(size.1),
            _ => {}
        }
    }
    Some(size)
}

/// `P6 <width> <height>`, or `P7 WIDTH <width> HEIGHT <height>`, with comments (`# …`) between.
fn pnm(bytes: &[u8]) -> Option<(u64, u64)> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    let mut words = head
        .lines()
        .flat_map(|line| line.split('#').next().unwrap_or_default().split_ascii_whitespace());
    let number = |word: Option<&str>| word?.parse::<u64>().ok();
    if words.next()? != "P7" {
        return Some((number(words.next())?, number(words.next())?));
    }
    let mut size = (0, 0);
    while let Some(word) = words.next().filter(|word| *word != "ENDHDR") {
        match word {
            "WIDTH" => size.0 = number(words.next())?,
            "HEIGHT" => size.1 = number(words.next())?,
            _ => {}
        }
    }
    Some(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A GIF of `frames` frames on a screen of `width` by `height`, each of one pixel.
    fn gif(width: u16, height: u16, frames: usize) -> Vec<u8> {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend([width.to_le_bytes(), height.to_le_bytes()].concat());
        // A table of two colors.
        bytes.extend([0x80, 0, 0, 0, 0, 0, 255, 255, 255]);
        for _ in 0..frames {
            bytes.extend([0x21, 0xf9, 4, 0, 1, 0, 0, 0]);
            bytes.extend([0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0]);
            bytes.extend([2, 2, 0x44, 1, 0]);
        }
        bytes.push(0x3b);
        bytes
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend([width.to_be_bytes(), height.to_be_bytes()].concat());
        bytes
    }

    fn fits(format: ImageFormat, bytes: Vec<u8>) -> bool {
        bounded(format, bytes.clone()).is_some_and(|kept| kept == bytes)
    }

    /// 4rtofl/Gasho.GPUI#840: Gasho Canary alone leaves out what holds too much; Gasho decodes an image as it did.
    #[test]
    fn gasho_decodes_an_image_however_large_it_says_it_is() {
        for (format, bytes) in [
            (ImageFormat::Png, png(8192, 8193)),
            (ImageFormat::Png, b"not one".to_vec()),
            (ImageFormat::Gif, gif(1000, 1000, 70)),
        ] {
            let decoded = to_decode(format, bytes.clone());
            if cfg!(feature = "canary") {
                assert_eq!(decoded, bounded(format, bytes));
            } else {
                assert_eq!(decoded, Some(bytes));
            }
        }
    }

    /// 4rtofl/Gasho.GPUI#840: one from a page or a comment that says it is huge is not decoded.
    #[test]
    fn an_image_that_says_it_is_huge_or_nothing_is_not_decoded() {
        assert!(fits(ImageFormat::Gif, gif(100, 80, 3)));
        assert_eq!(bounded(ImageFormat::Gif, gif(65_535, 65_535, 1)), None);
        assert_eq!(bounded(ImageFormat::Gif, gif(0, 80, 1)), None);

        // 256 MiB of four bytes a pixel, and one row more.
        assert!(fits(ImageFormat::Png, png(8192, 8192)));
        assert_eq!(bounded(ImageFormat::Png, png(8192, 8193)), None);
        assert_eq!(bounded(ImageFormat::Png, png(0, 0)), None);
        assert_eq!(bounded(ImageFormat::Png, png(u32::MAX, u32::MAX)), None);
        assert_eq!(bounded(ImageFormat::Png, b"not one".to_vec()), None);

        let jpeg = |side: u16| {
            let mut bytes = vec![0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc0, 0, 11, 8];
            bytes.extend([side.to_be_bytes(), side.to_be_bytes()].concat());
            bytes.extend([1, 1, 0x11, 0, 0xff, 0xda]);
            bytes
        };
        assert!(fits(ImageFormat::Jpeg, jpeg(4000)));
        assert_eq!(bounded(ImageFormat::Jpeg, jpeg(65_535)), None);

        let webp = |side: u32, frames: usize| {
            let less_one = (side - 1).to_le_bytes();
            let mut bytes = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x02\0\0\0".to_vec();
            bytes.extend([&less_one[..3], &less_one[..3]].concat());
            for _ in 0..frames {
                bytes.extend(b"ANMF\x10\0\0\0");
                bytes.extend([0; 16]);
            }
            bytes
        };
        assert!(fits(ImageFormat::Webp, webp(1000, 60)));
        assert_eq!(bounded(ImageFormat::Webp, webp(1000, 70)), None);
        assert_eq!(bounded(ImageFormat::Webp, webp(16_383, 0)), None);

        let mut bmp = vec![0; 14];
        bmp.extend(
            [
                40_u32.to_le_bytes(),
                30_000_u32.to_le_bytes(),
                (-30_000_i32).to_le_bytes(),
            ]
            .concat(),
        );
        assert_eq!(bounded(ImageFormat::Bmp, bmp), None);
        let tiff =
            b"II*\0\x08\0\0\0\x02\0\0\x01\x04\0\x01\0\0\0\xff\xff\0\0\x01\x01\x04\0\x01\0\0\0\xff\xff\0\0".to_vec();
        assert_eq!(bounded(ImageFormat::Tiff, tiff), None);
        assert_eq!(bounded(ImageFormat::Pnm, b"P6\n# a\n65535 65535\n255\n".to_vec()), None);
        assert!(fits(ImageFormat::Pnm, b"P6 2 2 255\n".to_vec()));
        // Its renderer bounds it.
        assert!(fits(ImageFormat::Svg, b"<svg/>".to_vec()));
    }

    #[test]
    fn a_gif_that_moves_for_too_long_is_its_first_frame() {
        // Each frame holds 4 MB.
        assert!(fits(ImageFormat::Gif, gif(1000, 1000, 60)));
        assert_eq!(bounded(ImageFormat::Gif, gif(1000, 1000, 70)), Some(gif(1000, 1000, 1)));
    }
}
