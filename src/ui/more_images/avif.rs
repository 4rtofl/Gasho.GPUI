// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An AVIF where the OS does not read it for every person (Linux, Windows): its boxes by zenavif-parse, and what is in
//! them (AV1) by rav1d. Its colors are drawn as sRGB, as gpui draws those of the images it reads itself.

use re_rav1d::dav1d::pixel::YUVRange;
use re_rav1d::dav1d::{Decoder, Picture, PixelLayout, PlanarImageComponent, Plane, Settings};
use zenavif_parse::{AvifParser, CleanAperture, ColorInformation};

use super::pixels::{MAX_PIXELS, Pixels};

/// The matrices the colors are made with (ITU-T H.273): none said, and those that are read otherwise than by their shares.
const UNSAID: u16 = 2;
const IDENTITY: u16 = 0;
const YCGCO: u16 = 8;

/// The most frames read of a picture: it has one for each of its layers, which are four at most, and may have others that
/// are not seen.
const MAX_FRAMES: usize = 8;

pub(super) fn decode(bytes: &[u8]) -> Result<Pixels, String> {
    let said = |error| format!("{error:?}");
    // The parser takes a file whose main brand is AVIF's: it may be that of any image in boxes, with AVIF's after it.
    let mut bytes = bytes.to_vec();
    if let Some(brand) = bytes.get_mut(8..12)
        && *brand != *b"avis"
    {
        brand.copy_from_slice(b"avif");
    }
    if overlong(&bytes) {
        return Err("one of its items is said to be longer than the file".into());
    }
    let file = AvifParser::from_bytes(&bytes).map_err(said)?;
    // The file's word on its colors goes before the picture's own.
    let coding = match file.nclx_color_info() {
        Some(ColorInformation::Nclx {
            matrix_coefficients,
            full_range,
            ..
        }) => Some((*matrix_coefficients, *full_range)),
        _ => None,
    };
    let mut pixels = if let Some(grid) = file.grid_config() {
        // A picture in tiles, row by row, as phones write a large one. The last ones may reach past its edges.
        let (columns, rows) = (usize::from(grid.columns), usize::from(grid.rows));
        if file.grid_tile_count() < columns * rows {
            return Err(format!("it has {} of {columns} × {rows} tiles", file.grid_tile_count()));
        }
        let first = Frame::decode(&file.tile_data(0).map_err(said)?)?;
        let (width, height) = (first.width, first.height);
        let whole = |size: u32, tile: usize, tiles: usize| if size == 0 { tile * tiles } else { size as usize };
        let mut pixels = Pixels::new(
            whole(grid.output_width, width, columns),
            whole(grid.output_height, height, rows),
        )?;
        // Each is read in whole, however little of it is in the picture.
        let covered = pixels.width.next_multiple_of(width) * pixels.height.next_multiple_of(height);
        if covered > MAX_PIXELS * 2 {
            return Err("its tiles are far larger than it is".into());
        }
        first.paint(coding, &mut pixels, (0, 0))?;
        for tile in 1..columns * rows {
            let at = (tile % columns * width, tile / columns * height);
            // A broken file may have any number of them out of the picture.
            if at.0 >= pixels.width || at.1 >= pixels.height {
                continue;
            }
            let frame = Frame::decode(&file.tile_data(tile).map_err(said)?)?;
            if (frame.width, frame.height) != (width, height) {
                return Err("its tiles are not all of one size".into());
            }
            frame.paint(coding, &mut pixels, at)?;
        }
        pixels
    } else {
        let frame = Frame::decode(&file.primary_data().map_err(said)?)?;
        let mut pixels = Pixels::new(frame.width, frame.height)?;
        frame.paint(coding, &mut pixels, (0, 0))?;
        pixels
    };
    if let Some(alpha) = file.alpha_data() {
        match Frame::decode(&alpha.map_err(said)?) {
            Ok(alpha) => {
                alpha.paint_alpha(&mut pixels);
                if file.premultiplied_alpha() {
                    pixels.unmultiply();
                }
            }
            // That of a picture in tiles is in tiles too, which the parser does not give: it is drawn opaque.
            Err(_) if file.grid_config().is_some() => {}
            Err(error) => return Err(error),
        }
    }
    if let Some(clean) = file.clean_aperture()
        && let Some((across, down)) = kept(clean, &pixels)
    {
        pixels = pixels.cropped(across, down);
    }
    if let Some(rotation) = file.rotation() {
        pixels = pixels.turned(usize::from(rotation.angle / 90));
    }
    if let Some(mirror) = file.mirror() {
        pixels = pixels.mirrored(mirror.axis == 1);
    }
    Ok(pixels)
}

/// Whether an item of `file` is said to be longer than all of it. An item may be in thousands of parts, each of them nearly
/// the whole file, which the parser puts together however much memory they take.
pub(super) fn overlong(file: &[u8]) -> bool {
    boxes(file, b"meta")
        .flat_map(|meta| boxes(meta.get(4..).unwrap_or_default(), b"iloc"))
        .filter_map(longest)
        .any(|length| length > file.len() as u64)
}

/// What is in each box of `rest` that is named `name`.
fn boxes<'a>(mut rest: &'a [u8], name: &'static [u8; 4]) -> impl Iterator<Item = &'a [u8]> {
    let next = move || {
        let (size, head) = match joined(rest.get(..4)?) {
            // As far as there is any.
            0 => (u64::MAX, 8),
            1 => (joined(rest.get(8..16)?), 16),
            size => (size, 8),
        };
        let (this, others) = rest.split_at(size.min(rest.len() as u64) as usize);
        rest = others;
        Some((this.get(4..8)?, this.get(head..)?))
    };
    std::iter::from_fn(next).filter_map(move |(named, content)| (named == name).then_some(content))
}

fn joined(digits: &[u8]) -> u64 {
    digits.iter().fold(0, |number, digit| (number << 8) | u64::from(*digit))
}

/// How long the longest item is by `places` (what is in an `iloc` box), which says where the parts of each are. None where
/// it breaks, as the parser finds too.
fn longest(places: &[u8]) -> Option<u64> {
    let mut rest = places;
    let mut number = |size: usize| {
        let (digits, others) = rest.split_at_checked(size)?;
        rest = others;
        Some(joined(digits))
    };
    let version = number(4)? >> 24;
    let sizes = number(2)?;
    let size = |at: u32| ((sizes >> at) & 0xf) as usize;
    let (offset, length, base) = (size(12), size(8), size(4));
    // From the second version on, it is also said what the parts are of.
    let (kind, index) = if version == 0 { (0, 0) } else { (2, size(0)) };
    let id = if version < 2 { 2 } else { 4 };
    let mut longest = 0;
    for _ in 0..number(id)? {
        number(id + kind + 2 + base)?;
        let parts = number(2)?;
        let mut item = 0u64;
        for _ in 0..parts {
            number(index + offset)?;
            item = match number(length)? {
                // As far as what it is in goes.
                0 if parts > 1 => return Some(u64::MAX),
                part => item.saturating_add(part),
            };
        }
        longest = longest.max(item);
    }
    Some(longest)
}

/// What `clean` keeps of `pixels`: where it starts and how far it goes, across and down. It says how large that is, and how
/// far its middle is from theirs. None where it is not within them.
fn kept(clean: &CleanAperture, pixels: &Pixels) -> Option<((usize, usize), (usize, usize))> {
    let along = |whole: usize, length: f64, off: f64| {
        let start = (whole as f64 - length) / 2. + off;
        let within = length >= 1. && start >= 0. && start + length <= whole as f64;
        within.then_some((start as usize, length as usize))
    };
    let across = along(
        pixels.width,
        f64::from(clean.width_n) / f64::from(clean.width_d),
        f64::from(clean.horiz_off_n) / f64::from(clean.horiz_off_d),
    )?;
    let down = along(
        pixels.height,
        f64::from(clean.height_n) / f64::from(clean.height_d),
        f64::from(clean.vert_off_n) / f64::from(clean.vert_off_d),
    )?;
    Some((across, down))
}

/// The parts (OBUs) of `av1` that a picture is made of, up to where they break or are of more than [`MAX_FRAMES`]. The
/// others, which say more of it, are left out: rav1d panics at a word of metadata with nothing in it (ITU-T T.35), and a
/// panic of its does not come out of the C functions it is called by, but stops the app.
pub(super) fn pictured(av1: &[u8]) -> Vec<u8> {
    let mut pictured = Vec::with_capacity(av1.len());
    let (mut rest, mut frames) = (av1, 0);
    while let Some(length) = part_length(rest) {
        let (part, others) = rest.split_at(length);
        let kind = (part[0] >> 3) & 0xf;
        frames += usize::from(matches!(kind, 3 | 6));
        if frames > MAX_FRAMES {
            break;
        }
        // The headers of the sequence and of the frame, the mark between two pictures, and the frame and its tiles.
        if matches!(kind, 1..=4 | 6 | 7) {
            pictured.extend_from_slice(part);
        }
        rest = others;
    }
    pictured
}

/// How long the first part of `av1` is, with its head: none where it is not all there.
fn part_length(av1: &[u8]) -> Option<usize> {
    let head = *av1.first()?;
    let (extended, sized) = (head & 4 != 0, head & 2 != 0);
    let mut at = 1 + usize::from(extended);
    if !sized {
        return (at <= av1.len()).then_some(av1.len());
    }
    // 7 bits in each byte, the lowest first, up to one whose highest bit is 0.
    let (mut size, mut shift) = (0, 0);
    loop {
        let byte = *av1.get(at)?;
        at += 1;
        size |= usize::from(byte & 0x7f).checked_shl(shift)?;
        if byte & 0x80 == 0 {
            break;
        }
        shift += 7;
    }
    at.checked_add(size).filter(|&length| length <= av1.len())
}

/// A picture decoded: its brightness, and its two colors unless it is gray.
struct Frame {
    width: usize,
    height: usize,
    /// Each with how many bytes its lines are apart.
    planes: Vec<(Plane, usize)>,
    /// How many samples across, and down, share a color, as a power of two.
    shared: (usize, usize),
    depth: usize,
    /// Its own word on its colors: their matrix, and whether they go from end to end of what a sample holds.
    coding: (u16, bool),
}

/// The samples of a color that is black and one that is full, and of a color in the middle of its two ends.
struct Range {
    black: f32,
    light: f32,
    middle: f32,
    color: f32,
}

impl Frame {
    fn decode(av1: &[u8]) -> Result<Self, String> {
        let mut settings = Settings::new();
        // On this thread, which is not the window's.
        settings.set_n_threads(1);
        settings.set_max_frame_delay(1);
        settings.set_all_layers(false);
        settings.set_frame_size_limit(MAX_PIXELS as u32);
        let av1 = pictured(av1);
        if av1.is_empty() {
            return Err("it has no picture".into());
        }
        let picture = Self::picture(&settings, av1).map_err(|error| error.to_string())?;
        let shared = match picture.pixel_layout() {
            PixelLayout::I400 => None,
            PixelLayout::I420 => Some((1, 1)),
            PixelLayout::I422 => Some((1, 0)),
            PixelLayout::I444 => Some((0, 0)),
        };
        let planes = [
            PlanarImageComponent::Y,
            PlanarImageComponent::U,
            PlanarImageComponent::V,
        ];
        Ok(Self {
            width: picture.width() as usize,
            height: picture.height() as usize,
            planes: (planes.into_iter().take(if shared.is_some() { 3 } else { 1 }))
                .map(|plane| (picture.plane(plane), picture.stride(plane) as usize))
                .collect(),
            shared: shared.unwrap_or_default(),
            depth: picture.bits_per_component().map_or(8, |bits| bits.0),
            coding: (
                picture.matrix_coefficients() as u16,
                picture.color_range() == YUVRange::Full,
            ),
        })
    }

    fn picture(settings: &Settings, av1: Vec<u8>) -> Result<Picture, re_rav1d::dav1d::Error> {
        let mut decoder = Decoder::with_settings(settings)?;
        match decoder.send_data(av1, None, None, None) {
            Err(error) if !error.is_again() => Err(error),
            _ => decoder.get_picture(),
        }
    }

    /// The sample at (x, y) of `plane`: a byte at 8 bits, and two over them.
    fn sample(&self, plane: usize, x: usize, y: usize) -> f32 {
        let (samples, stride) = &self.planes[plane];
        let line = &samples[y * stride..];
        if self.depth == 8 {
            f32::from(line[x])
        } else {
            f32::from(u16::from_ne_bytes([line[x * 2], line[x * 2 + 1]]))
        }
    }

    fn range(&self, full: bool) -> Range {
        let step = (1u32 << (self.depth - 8)) as f32;
        let most = ((1u32 << self.depth) - 1) as f32;
        let (black, light, color) = if full {
            (0., most, most)
        } else {
            (16. * step, 219. * step, 224. * step)
        };
        Range {
            black,
            light,
            middle: 128. * step,
            color,
        }
    }

    /// Draws it into `pixels`, its corner at `at`, as far as it reaches there.
    fn paint(&self, coding: Option<(u16, bool)>, pixels: &mut Pixels, at: (usize, usize)) -> Result<(), String> {
        let (matrix, full) = coding.unwrap_or(self.coding);
        let range = self.range(full);
        // The shares of red and of blue in the brightness: BT.709, FCC, SMPTE 240M and BT.2020; and BT.601, also where none
        // is said, and where they do not matter.
        let (red, blue) = match matrix {
            1 => (0.2126, 0.0722),
            4 => (0.3, 0.11),
            7 => (0.212, 0.087),
            9 => (0.2627, 0.0593),
            UNSAID | 5 | 6 | IDENTITY | YCGCO => (0.299, 0.114),
            _ if self.planes.len() == 1 => (0.299, 0.114),
            _ => return Err(format!("its colors are made with the matrix {matrix}")),
        };
        let green = 1. - red - blue;
        let byte = |color: f32| (color * 255.).round().clamp(0., 255.) as u8;
        let width = self.width.min(pixels.width.saturating_sub(at.0));
        let height = self.height.min(pixels.height.saturating_sub(at.1));
        for y in 0..height {
            let start = ((at.1 + y) * pixels.width + at.0) * 4;
            let line = &mut pixels.bgra[start..start + width * 4];
            for (x, pixel) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let light = |sample: f32| (sample - range.black) / range.light;
                let bright = light(self.sample(0, x, y));
                let (r, g, b) = if self.planes.len() == 1 {
                    (bright, bright, bright)
                } else {
                    let (x, y) = (x >> self.shared.0, y >> self.shared.1);
                    let (u, v) = (self.sample(1, x, y), self.sample(2, x, y));
                    let color = |sample: f32| (sample - range.middle) / range.color;
                    match matrix {
                        IDENTITY => (light(v), bright, light(u)),
                        YCGCO => {
                            let (u, v) = (color(u), color(v));
                            (bright - u + v, bright + u, bright - u - v)
                        }
                        _ => {
                            let r = bright + 2. * (1. - red) * color(v);
                            let b = bright + 2. * (1. - blue) * color(u);
                            (r, (bright - red * r - blue * b) / green, b)
                        }
                    }
                };
                pixel[..3].copy_from_slice(&[byte(b), byte(g), byte(r)]);
            }
        }
        Ok(())
    }

    /// Sets how opaque `pixels` are to its brightness, stretched over them.
    fn paint_alpha(&self, pixels: &mut Pixels) {
        let range = self.range(self.coding.1);
        let (width, height) = (pixels.width, pixels.height);
        for (i, pixel) in pixels.bgra.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % width * self.width / width, i / width * self.height / height);
            let light = (self.sample(0, x, y) - range.black) / range.light;
            pixel[3] = (light * 255.).round().clamp(0., 255.) as u8;
        }
    }
}
