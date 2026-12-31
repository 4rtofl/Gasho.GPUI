// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A picture of a chapter, decoded where the book is read and sent on as a plain one, no larger than it is drawn: the
//! app decodes nothing of the book's own, and a chapter of many large pictures does not fill its memory.

use std::io::Cursor;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use gasho_gpui::attachment::base64_encode;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbImage, RgbaImage};

use super::Image;

/// The largest picture decoded, in bytes once it is.
const MAX_DECODED: u64 = 256 * 1024 * 1024;
/// How wide a picture is sent at most, in pixels: as the text is on a screen of twice the pixels.
const MAX_WIDTH: u32 = 1600;
/// How high, which is as high as what draws it takes everywhere.
const MAX_HEIGHT: u32 = 8192;
/// The most pixels of a chapter's pictures together, which take four bytes each once they are drawn.
const MAX_PIXELS: f64 = 48_000_000.;
/// So many pictures are sent in full, however large they are.
pub(super) const ALWAYS_IN_FULL: usize = (MAX_PIXELS / (MAX_WIDTH * MAX_HEIGHT) as f64) as usize;
/// A drawing is drawn at first at so much of its size, which only tells how large it is.
const GLIMPSE: f32 = 1. / 64.;
/// How high a picture is that may stand for a letter of the text it is in, in pixels.
const LETTER: u32 = 40;
const JPEG_QUALITY: u8 = 90;
/// The stack of the thread a picture is read on: as large as that of the process's first thread, which reads the rest of
/// the book, on Linux and macOS.
const STACK: usize = 8 * 1024 * 1024;

/// How wide the pictures of a chapter, which are of `sizes`, are sent at most, for all of them to fit: the small ones
/// among them leave their room to the large ones. None is a picture whose size is not known.
pub(super) fn widest(sizes: &[Option<(u32, u32)>]) -> u32 {
    const STEP: u32 = 50;
    let pixels = |widest: u32| -> f64 {
        (sizes.iter())
            .map(|size| {
                let (width, height) = size.unwrap_or((MAX_WIDTH, MAX_WIDTH));
                let [width, height] = [width, height].map(|side| f64::from(side.max(1)));
                let scale = (f64::from(widest) / width).min(f64::from(MAX_HEIGHT) / height).min(1.);
                width * height * scale * scale
            })
            .sum()
    };
    (1..=MAX_WIDTH / STEP)
        .rev()
        .map(|steps| steps * STEP)
        .find(|widest| pixels(*widest) <= MAX_PIXELS)
        .unwrap_or(STEP)
}

/// How wide and high the picture `bytes` is, told from its start.
pub(super) fn size(bytes: &[u8]) -> Option<(u32, u32)> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.into_dimensions().ok()
}

/// Whether the picture `bytes` can be decoded within [`MAX_DECODED`], where nothing else keeps it from more.
pub(super) fn has_room(bytes: &[u8]) -> bool {
    size(bytes).is_none_or(|(width, height)| u64::from(width) * u64::from(height) * 4 <= MAX_DECODED)
}

/// Whether the picture `bytes` is as small as a letter.
pub(super) fn is_letter(bytes: &[u8]) -> bool {
    size(bytes).is_some_and(|(width, height)| height <= LETTER && width <= 2 * LETTER)
}

/// Whether `bytes` are a picture's, and not a page's.
pub(super) fn is_picture(bytes: &[u8]) -> bool {
    image::guess_format(bytes).is_ok()
}

/// What `work` gives, unless it takes longer than `within`, or panics. It is on a thread of its own, which nothing can
/// stop: one that takes longer goes on until the process that reads the book ends.
pub(super) fn in_time<T: Send + 'static>(
    within: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, RecvTimeoutError> {
    let (done, given) = mpsc::channel();
    // One that cannot be started drops `done`.
    let _ = (std::thread::Builder::new().stack_size(STACK)).spawn(move || {
        let _ = done.send(work());
    });
    given.recv_timeout(within)
}

/// The picture `bytes`, or the SVG, which leads to no file (`drawing.rs`), `widest` wide at most. None when it cannot be
/// read, or is too large to be.
pub(super) fn read(bytes: &[u8], widest: u32) -> Option<Image> {
    let (picture, photo, scale) = if is_picture(bytes) {
        let (picture, photo) = decoded(bytes)?;
        (picture, photo, 1.)
    } else {
        let (picture, scale) = drawn(bytes)?;
        (picture, false, scale)
    };
    let [width, height] = [picture.width(), picture.height()].map(|side| (side as f32 / scale).round().max(1.) as u32);
    let picture = if picture.width() > widest || picture.height() > MAX_HEIGHT {
        picture.resize(widest, MAX_HEIGHT, FilterType::Triangle)
    } else {
        picture
    };
    let (jpeg, bytes) = encoded(on_paper(picture), photo)?;
    Some(Image {
        jpeg,
        data: base64_encode(&bytes),
        width,
        height,
    })
}

/// The picture `bytes`, the way up it is to be seen, and whether it is a JPEG.
fn decoded(bytes: &[u8]) -> Option<(DynamicImage, bool)> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let photo = reader.format() == Some(ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder().ok()?;
    if decoder.total_bytes() > MAX_DECODED {
        return None;
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(orientation);
    Some((picture, photo))
}

/// The SVG, and how many times its size it is drawn at: twice, for a screen of twice the pixels; but no larger than it is
/// sent, as each of its layers takes as many pixels again.
fn drawn(svg: &[u8]) -> Option<(DynamicImage, f32)> {
    let renderer = gpui::SvgRenderer::new(Arc::new(()));
    let svg = renderer.parse_svg(svg).ok()?;
    // Nothing is drawn of a small one.
    let scale = renderer.render_parsed(&svg, GLIMPSE).map_or(1., |glimpse| {
        let size = glimpse.size(0);
        let [width, height] = [size.width.0, size.height.0].map(|side| side as f32 / GLIMPSE);
        (MAX_WIDTH as f32 / width).min(MAX_HEIGHT as f32 / height).min(1.)
    });
    let drawn = renderer.render_parsed(&svg, scale).ok()?;
    let size = drawn.size(0);
    let (width, height) = (u32::try_from(size.width.0).ok()?, u32::try_from(size.height.0).ok()?);
    let mut pixels = drawn.as_bytes(0)?.to_vec();
    // GPUI's are BGRA.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let picture = RgbaImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgba8)?;
    Some((picture, scale * gpui::SMOOTH_SVG_SCALE_FACTOR))
}

/// `picture` on white where it can be seen through, as on a book's page: black lines on nothing would be lost on the
/// app's dark ground.
fn on_paper(picture: DynamicImage) -> RgbImage {
    if !picture.color().has_alpha() {
        return picture.into_rgb8();
    }
    let picture = picture.into_rgba8();
    RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
        let [red, green, blue, alpha] = picture.get_pixel(x, y).0;
        let over = |color: u8| {
            let (color, alpha) = (u32::from(color), u32::from(alpha));
            ((color * alpha + 255 * (255 - alpha)) / 255) as u8
        };
        image::Rgb([over(red), over(green), over(blue)])
    })
}

/// `picture` as a JPEG, or as a PNG where that is the smaller one of a picture that was no JPEG (`photo`); and whether
/// it is the JPEG.
fn encoded(picture: RgbImage, photo: bool) -> Option<(bool, Vec<u8>)> {
    let mut jpeg = Vec::new();
    picture
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY))
        .ok()?;
    if photo {
        return Some((true, jpeg));
    }
    let mut png = Cursor::new(Vec::new());
    picture.write_to(&mut png, ImageFormat::Png).ok()?;
    let png = png.into_inner();
    Some(if png.len() <= jpeg.len() {
        (false, png)
    } else {
        (true, jpeg)
    })
}
