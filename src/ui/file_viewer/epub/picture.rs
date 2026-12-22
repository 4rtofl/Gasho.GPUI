// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A picture of a chapter, decoded where the book is read and sent on as a plain one, no larger than it is drawn: the
//! app decodes nothing of the book's own, and a chapter of many large pictures does not fill its memory.

use std::io::Cursor;
use std::sync::Arc;

use gasho_gpui::attachment::base64_encode;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbImage, RgbaImage};

use super::Image;

/// The largest picture decoded, in bytes once it is.
const MAX_DECODED: u64 = 256 * 1024 * 1024;
/// The longest side of a picture sent, in pixels: the text's width on a screen of twice the pixels.
const MAX_SIDE: u32 = 1600;
/// The most pixels of a chapter's pictures together, which take four bytes each once they are drawn.
const MAX_PIXELS: f64 = 48_000_000.;
const JPEG_QUALITY: u8 = 90;

/// The longest side of each of the `count` pictures of a chapter.
pub(super) fn longest_side(count: usize) -> u32 {
    let share = (MAX_PIXELS / count.max(1) as f64).sqrt() as u32;
    share.min(MAX_SIDE)
}

/// Whether `bytes` are a picture's, and not a page's.
pub(super) fn is_picture(bytes: &[u8]) -> bool {
    image::guess_format(bytes).is_ok()
}

/// The picture `bytes`, its longest side `side` at most. None when it cannot be read, or is too large to be.
pub(super) fn read(bytes: &[u8], side: u32) -> Option<Image> {
    let (picture, photo, scale) = if is_picture(bytes) {
        let (picture, photo) = decoded(bytes)?;
        (picture, photo, 1.)
    } else {
        // An SVG is drawn at twice its size, for a screen of twice the pixels.
        (drawn(bytes)?, false, gpui::SMOOTH_SVG_SCALE_FACTOR)
    };
    let [width, height] = [picture.width(), picture.height()].map(|side| (side as f32 / scale).round().max(1.) as u32);
    let picture = if picture.width().max(picture.height()) > side {
        picture.resize(side, side, FilterType::Triangle)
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

fn drawn(svg: &[u8]) -> Option<DynamicImage> {
    let drawn = gpui::SvgRenderer::new(Arc::new(())).render_single_frame(svg, 1.).ok()?;
    let size = drawn.size(0);
    let (width, height) = (u32::try_from(size.width.0).ok()?, u32::try_from(size.height.0).ok()?);
    let mut pixels = drawn.as_bytes(0)?.to_vec();
    // GPUI's are BGRA.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    RgbaImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgba8)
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
