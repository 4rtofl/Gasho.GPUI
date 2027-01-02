// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The image of an element that goes with a comment: cut out of the page as it is drawn, with a little of what is
//! around it.

use super::Rect;

/// How much of what is around the element is in its image, in CSS px.
const MARGIN: f32 = 48.;
/// The longest side of an image, in its pixels.
const LONGEST: usize = 1600;

/// The PNG of what is around `rect` of a page of `css`, drawn in `image`, whose pixels (BGRA) are `size` across and
/// down. `None` where the element is out of what is seen.
pub fn around(image: &[u8], size: (usize, usize), css: (f32, f32), rect: Rect) -> Option<Vec<u8>> {
    let (width, height) = size;
    if image.len() != width.checked_mul(height)?.checked_mul(4)? || !(css.0 > 0. && css.1 > 0.) {
        return None;
    }
    let (left, right) = span(rect.x, rect.width, css.0, width)?;
    let (top, bottom) = span(rect.y, rect.height, css.1, height)?;
    // Made smaller by a whole number, each pixel the mean of those it is of.
    let by = (right - left).max(bottom - top).div_ceil(LONGEST);
    let (across, down) = ((right - left).div_ceil(by), (bottom - top).div_ceil(by));
    let mut data = Vec::with_capacity(across * down * 3);
    for y in 0..down {
        for x in 0..across {
            let (mut sum, mut count) = ([0u32; 3], 0);
            for row in (top + y * by)..(top + (y + 1) * by).min(bottom) {
                for column in (left + x * by)..(left + (x + 1) * by).min(right) {
                    let pixel = &image[(row * width + column) * 4..][..3];
                    for (sum, value) in sum.iter_mut().zip(pixel) {
                        *sum += u32::from(*value);
                    }
                    count += 1;
                }
            }
            data.extend(sum.iter().rev().map(|sum| (sum / count) as u8));
        }
    }
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, across as u32, down as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&data).ok()?;
    writer.finish().ok()?;
    Some(file)
}

/// The pixels, of `pixels` along a side `css` long, from [`MARGIN`] before `from` to as much after it ends.
fn span(from: f32, length: f32, css: f32, pixels: usize) -> Option<(usize, usize)> {
    if from >= css || from + length <= 0. {
        return None;
    }
    let of = |at: f32| at.clamp(0., css) / css * pixels as f32;
    let start = of(from - MARGIN).floor() as usize;
    let end = (of(from + length + MARGIN).ceil() as usize).min(pixels);
    (start < end).then_some((start, end))
}
