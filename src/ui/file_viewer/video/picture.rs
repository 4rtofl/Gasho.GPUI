// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A picture of a video, from what a decoder makes of it to what the window draws: the process that reads the video
//! makes it no larger than it is shown and turns it upright, as three planes with half as many colors each way (I420),
//! and the app makes those the blue, green, red and alpha GPUI draws.

use super::messages::Shown;

/// Where the bytes of a plane are: a pixel at `from + y * stride + x * step` of the buffer `buffer`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Plane {
    pub(super) buffer: usize,
    pub(super) from: usize,
    pub(super) step: usize,
    pub(super) stride: usize,
}

/// A picture as it was decoded, 8 bits a sample.
pub(super) struct Decoded {
    /// When it is shown, in seconds.
    pub(super) at: f64,
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) buffers: Vec<Vec<u8>>,
    /// Its luma, and its two chromas.
    pub(super) planes: [Plane; 3],
    /// How many times fewer chromas than lumas it has across and down, as a power of two.
    pub(super) fewer: (u32, u32),
    /// Its colors are those of BT.709, or else of BT.601, where that is told.
    pub(super) hd: Option<bool>,
    /// They take all of a byte.
    pub(super) full: bool,
}

/// How far a picture is turned clockwise to be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Turn {
    None,
    Right,
    Half,
    Left,
}

impl Turn {
    /// The turn of an mp4's track, by the first two rows of its matrix: where its `x` and its `y` go. A mirrored one is
    /// shown as it is.
    pub(super) fn of([a, b, c, d]: [i32; 4]) -> Self {
        match [a.signum(), b.signum(), c.signum(), d.signum()] {
            [0, 1, -1, 0] => Turn::Right,
            [-1, 0, 0, -1] => Turn::Half,
            [0, -1, 1, 0] => Turn::Left,
            _ => Turn::None,
        }
    }

    fn sideways(self) -> bool {
        matches!(self, Turn::Right | Turn::Left)
    }
}

/// How many chromas there are across `lumas` of them, or down.
fn halved(lumas: usize) -> usize {
    lumas.div_ceil(2)
}

/// How many times wider than high each pixel is of a video coded in `coded` of them across and down, and to be shown in
/// `shown`: once where that is not told, or cannot be.
pub(super) fn pixel(shown: (f64, f64), coded: (f64, f64)) -> f64 {
    let pixel = shown.0 * coded.1 / (shown.1 * coded.0);
    if (0.25..=4.).contains(&pixel) && (pixel - 1.).abs() > 0.01 {
        pixel
    } else {
        1.
    }
}

/// How many whole times smaller a picture of `whole` is made, to still fill the box `within`.
pub(super) fn times(whole: (u32, u32), within: (u32, u32)) -> u32 {
    (whole.0 / within.0.max(1)).max(whole.1 / within.1.max(1)).max(1)
}

/// `decoded`, whose pixels are `pixel` times wider than high, turned by `turn` and made as many [`times`] smaller as
/// still fills the box `within`: what is told of it, and its planes one after the other.
pub(super) fn fitted(decoded: &Decoded, turn: Turn, pixel: f64, within: (u32, u32)) -> (Shown, Vec<u8>) {
    let upright = |width: usize, height: usize| {
        let (width, height) = (width as u32, height as u32);
        if turn.sideways() {
            (height, width)
        } else {
            (width, height)
        }
    };
    let whole = (decoded.width as f64 * pixel).round() as usize;
    let whole_upright = upright(whole, decoded.height);
    let times_smaller = times(whole_upright, within);
    let times = times_smaller as usize;
    let [width, height] = [decoded.width, decoded.height].map(|side| (side / times).max(1));
    // As it is coded, and as it is shown.
    let wide = if pixel == 1. { width } else { (whole / times).max(1) };
    let mut planes = Vec::with_capacity(wide * height + 2 * halved(wide) * halved(height));
    for (i, plane) in decoded.planes.iter().enumerate() {
        let bytes = &decoded.buffers[plane.buffer];
        let fewer = if i == 0 { (0, 0) } else { decoded.fewer };
        let has = (
            decoded.width.div_ceil(1 << fewer.0),
            decoded.height.div_ceil(1 << fewer.1),
        );
        let (size, wide, block) = if i == 0 {
            ((width, height), wide, (times, times))
        } else {
            let block = |fewer: u32| ((2 * times) >> fewer).max(1);
            (
                (halved(width), halved(height)),
                halved(wide),
                (block(decoded.fewer.0), block(decoded.fewer.1)),
            )
        };
        let mut small = averaged(bytes, *plane, has, size, block);
        if wide != size.0 {
            small = widened(&small, size.0, wide);
        }
        turned(&small, (wide, size.1), turn, &mut planes);
    }
    let (width, height) = upright(wide, height);
    let shown = Shown {
        at: decoded.at,
        width,
        height,
        whole: whole_upright,
        times: times_smaller,
        // Of a video that does not tell, what players take it for by its size.
        hd: (decoded.hd).unwrap_or(decoded.width.min(decoded.height) >= 720),
        full: decoded.full,
    };
    (shown, planes)
}

/// `plane`, `from` wide, made `to` wide: each of a line is between the two nearest to it.
fn widened(plane: &[u8], from: usize, to: usize) -> Vec<u8> {
    // Each after which, and how far after it, in 1/256ths.
    let places: Vec<(usize, u32)> = (0..to)
        .map(|x| {
            let at = (x as f64 + 0.5) * from as f64 / to as f64 - 0.5;
            let at = at.clamp(0., (from - 1) as f64);
            (at as usize, (at.fract() * 256.) as u32)
        })
        .collect();
    (plane.chunks_exact(from))
        .flat_map(|line| {
            places.iter().map(move |&(at, along)| {
                let [one, next] = [at, (at + 1).min(from - 1)].map(|at| u32::from(line[at]));
                ((one * (256 - along) + next * along) >> 8) as u8
            })
        })
        .collect()
}

/// The plane `plane` of `bytes`, which has `columns` by `lines`, in `width` by `height`: each is the average of a block of
/// `across` by `down`.
fn averaged(
    bytes: &[u8],
    plane: Plane,
    (columns, lines): (usize, usize),
    (width, height): (usize, usize),
    (across, down): (usize, usize),
) -> Vec<u8> {
    let mut averages = vec![0; width * height];
    for (y, row) in averages.chunks_exact_mut(width).enumerate() {
        let from = plane.from + y * down * plane.stride;
        if (across, down, plane.step) == (1, 1, 1) {
            if let Some(whole) = bytes.get(from..from + width) {
                row.copy_from_slice(whole);
            }
            continue;
        }
        for (x, average) in row.iter_mut().enumerate() {
            let (mut sum, mut count) = (0, 0);
            // A picture of an odd size has no chroma after its last.
            for line in 0..down.min(lines.saturating_sub(y * down)) {
                for column in x * across..(x * across + across).min(columns) {
                    let at = from + line * plane.stride + column * plane.step;
                    if let Some(&sample) = bytes.get(at) {
                        sum += u32::from(sample);
                        count += 1;
                    }
                }
            }
            *average = (sum / count.max(1)) as u8;
        }
    }
    averages
}

/// Adds `plane`, `width` by `height`, to `planes`, turned by `turn`.
fn turned(plane: &[u8], (width, height): (usize, usize), turn: Turn, planes: &mut Vec<u8>) {
    let at = |x: usize, y: usize| plane[y * width + x];
    match turn {
        Turn::None => planes.extend_from_slice(plane),
        Turn::Half => planes.extend(plane.iter().rev()),
        Turn::Right => planes.extend((0..width).flat_map(|x| (0..height).rev().map(move |y| at(x, y)))),
        Turn::Left => planes.extend((0..width).rev().flat_map(|x| (0..height).map(move |y| at(x, y)))),
    }
}

/// The blue, green, red and alpha of each pixel of the picture `shown`, whose planes are `planes`; none when they are
/// not as long as it is large.
pub(super) fn bgra(shown: &Shown, planes: &[u8]) -> Option<Vec<u8>> {
    let (width, height) = (shown.width as usize, shown.height as usize);
    let (across, down) = (halved(width), halved(height));
    let (luma, chroma) = planes.split_at_checked(width.checked_mul(height)?)?;
    let (blue, red) = chroma.split_at_checked(across * down)?;
    if width == 0 || height == 0 || red.len() != across * down {
        return None;
    }
    // In 1/65,536ths: how much of the luma, and how far from it the red, the greens and the blue are.
    let color = |share: f64| (share * 65_536.).round() as i32;
    let (red_luma, blue_luma) = if shown.hd { (0.2126, 0.0722) } else { (0.299, 0.114) };
    let green_luma = 1. - red_luma - blue_luma;
    let (lumas, chromas, black) = if shown.full {
        (1., 1., 0)
    } else {
        (255. / 219., 255. / 224., 16)
    };
    let light = color(lumas);
    let to_red = color(chromas * 2. * (1. - red_luma));
    let to_blue = color(chromas * 2. * (1. - blue_luma));
    let red_to_green = color(chromas * 2. * (1. - red_luma) * red_luma / green_luma);
    let blue_to_green = color(chromas * 2. * (1. - blue_luma) * blue_luma / green_luma);
    let mut pixels = vec![255; width * height * 4];
    for (y, (row, lumas)) in (pixels.chunks_exact_mut(width * 4))
        .zip(luma.chunks_exact(width))
        .enumerate()
    {
        let line = y / 2 * across..(y / 2 + 1) * across;
        let chromas = blue[line.clone()].iter().zip(&red[line]);
        for ((two, lumas), (&blue, &red)) in row.chunks_mut(8).zip(lumas.chunks(2)).zip(chromas) {
            let (blue, red) = (i32::from(blue) - 128, i32::from(red) - 128);
            let blues = to_blue * blue + 32_768;
            let greens = 32_768 - blue_to_green * blue - red_to_green * red;
            let reds = to_red * red + 32_768;
            for (pixel, &luma) in two.as_chunks_mut::<4>().0.iter_mut().zip(lumas) {
                let light = light * (i32::from(luma) - black);
                pixel[0] = ((light + blues) >> 16).clamp(0, 255) as u8;
                pixel[1] = ((light + greens) >> 16).clamp(0, 255) as u8;
                pixel[2] = ((light + reds) >> 16).clamp(0, 255) as u8;
            }
        }
    }
    Some(pixels)
}
