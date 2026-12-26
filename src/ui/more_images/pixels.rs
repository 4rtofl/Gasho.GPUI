// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An image's pixels as gpui draws them: 8 bits each of blue, green, red and alpha, the colors not multiplied by it.

use super::image_size;

/// The longest side of an image drawn: a texture's on the GPU.
pub(super) const MAX_SIDE: usize = 16_384;
/// The most pixels of an image drawn, 4 bytes each: of as many as an image gpui reads itself may hold.
pub(super) const MAX_PIXELS: usize = (image_size::MOST / 4) as usize;

/// The longest side an image of `width` by `height` is drawn with where it is made smaller to fit in both.
#[cfg(target_os = "macos")]
pub(super) fn longest_side(width: usize, height: usize) -> usize {
    let (longest, pixels) = (width.max(height), width as f64 * height as f64);
    let shrunk = if pixels > MAX_PIXELS as f64 {
        // A little less than fits, for its other side to be rounded.
        (longest as f64 * (0.99 * MAX_PIXELS as f64 / pixels).sqrt()) as usize
    } else {
        longest
    };
    shrunk.clamp(1, MAX_SIDE)
}

#[derive(Debug)]
pub(super) struct Pixels {
    pub width: usize,
    pub height: usize,
    pub bgra: Vec<u8>,
}

impl Pixels {
    /// All of them black, and opaque.
    #[cfg(not(target_family = "wasm"))]
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        if width == 0 || height == 0 || width.max(height) > MAX_SIDE || width * height > MAX_PIXELS {
            return Err(format!("its size is {width} × {height}"));
        }
        let mut bgra = vec![0; width * height * 4];
        bgra.iter_mut().skip(3).step_by(4).for_each(|alpha| *alpha = 255);
        Ok(Self { width, height, bgra })
    }

    /// The colors as they were before they were multiplied by their alpha.
    pub fn unmultiply(&mut self) {
        for pixel in self.bgra.as_chunks_mut::<4>().0 {
            let alpha = u32::from(pixel[3]);
            if alpha != 0 && alpha != 255 {
                for color in &mut pixel[..3] {
                    *color = ((u32::from(*color) * 255 + alpha / 2) / alpha).min(255) as u8;
                }
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", target_family = "wasm")))]
impl Pixels {
    /// The `width` by `height` of them whose corner is at (`left`, `top`).
    pub fn cropped(self, (left, width): (usize, usize), (top, height): (usize, usize)) -> Self {
        self.moved(width, height, |x, y| (left + x, top + y))
    }

    /// Turned a quarter to the left, `turns` times.
    pub fn turned(self, turns: usize) -> Self {
        let (width, height) = (self.width, self.height);
        match turns % 4 {
            1 => self.moved(height, width, |x, y| (width - 1 - y, x)),
            2 => self.moved(width, height, |x, y| (width - 1 - x, height - 1 - y)),
            3 => self.moved(height, width, |x, y| (y, height - 1 - x)),
            _ => self,
        }
    }

    /// Its left at its right (`sideways`), or its top at its bottom.
    pub fn mirrored(self, sideways: bool) -> Self {
        let (width, height) = (self.width, self.height);
        self.moved(width, height, |x, y| {
            if sideways {
                (width - 1 - x, y)
            } else {
                (x, height - 1 - y)
            }
        })
    }

    /// `width` by `height`, each pixel (x, y) the one that was at `from(x, y)`.
    fn moved(self, width: usize, height: usize, from: impl Fn(usize, usize) -> (usize, usize)) -> Self {
        let mut bgra = Vec::with_capacity(self.bgra.len());
        for y in 0..height {
            for x in 0..width {
                let (x, y) = from(x, y);
                let at = (y * self.width + x) * 4;
                bgra.extend_from_slice(&self.bgra[at..at + 4]);
            }
        }
        Self { width, height, bgra }
    }
}
