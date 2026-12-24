// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images gpui does not read (an AVIF, a HEIC), or reads otherwise than they are to be seen (the largest picture of
//! an ICO, how many pages a TIFF has): more-images, 4rtofl/Gasho.Epic#1272. A HEIC is read by macOS alone: what is in one
//! (HEVC) is patented, and Linux and Windows leave its license to each program. The web's app reads neither: the crate
//! that reads an AVIF does not build for it.

#[cfg(not(any(target_os = "macos", target_family = "wasm")))]
mod avif;
mod ico;
#[cfg(target_os = "macos")]
mod image_io;
#[cfg(not(target_family = "wasm"))]
mod pixels;
#[cfg(test)]
mod tests;
mod tiff;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use gpui::{Image, ImageFormat, RenderImage, SvgRenderer};
#[cfg(not(target_family = "wasm"))]
use image::{Frame, RgbaImage};
#[cfg(not(target_family = "wasm"))]
use pixels::Pixels;

use super::MediaEntry;

const AVIF: &str = "image/avif";
const HEIC: &str = "image/heic";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Avif,
    Heic,
    Ico,
    Tiff,
}

impl Kind {
    /// By the file's first bytes: a gasho-daemon from before 4rtofl/Gasho.Daemon#377 gives a file Claude sent no type of
    /// its own. By the type `mime` it was read as where they say nothing, as a broken file's.
    fn of(mime: &str, bytes: &[u8]) -> Option<Self> {
        match bytes {
            [b'I', b'I', 42 | 43, 0, ..] | [b'M', b'M', 0, 42 | 43, ..] => return Some(Self::Tiff),
            [0, 0, 1, 0, ..] => return Some(Self::Ico),
            _ => {}
        }
        // The brands of what is in boxes: the main one, its version, and the others it goes by.
        if bytes.get(4..8) == Some(b"ftyp") {
            let size = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
            let brands = bytes.get(8..size.min(bytes.len())).unwrap_or_default();
            let has = |names: &[&[u8; 4]]| brands.as_chunks::<4>().0.iter().any(|brand| names.contains(&brand));
            if has(&[b"avif", b"avis"]) {
                return Some(Self::Avif);
            }
            if has(&[b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx", b"mif1", b"msf1"]) {
                return Some(Self::Heic);
            }
        }
        match mime {
            AVIF => Some(Self::Avif),
            HEIC | "image/heif" => Some(Self::Heic),
            "image/x-icon" => Some(Self::Ico),
            "image/tiff" => Some(Self::Tiff),
            _ => None,
        }
    }
}

/// The image `bytes`, read as `mime`: none for gpui to read it as it reads the others.
pub(super) fn read(mime: &str, bytes: &[u8], svg: &SvgRenderer) -> Option<MediaEntry> {
    let kind = Kind::of(mime, bytes)?;
    let unsupported = match kind {
        Kind::Heic if not_drawn(HEIC).is_some() => Some(HEIC),
        #[cfg(target_os = "macos")]
        Kind::Avif if !image_io::reads_avif() => Some(AVIF),
        #[cfg(target_family = "wasm")]
        Kind::Avif => Some(AVIF),
        _ => None,
    };
    if let Some(mime) = unsupported {
        return Some(MediaEntry::Unsupported(mime.to_owned()));
    }
    // A broken file is not to take the app down, whatever a decoder does with it.
    let image = catch_unwind(AssertUnwindSafe(|| draw(kind, bytes, svg)))
        .unwrap_or_else(|_| Err("its decoder panicked".to_owned()));
    Some(match image {
        Ok(image) => MediaEntry::Loaded(image),
        Err(e) => {
            eprintln!("画像をデコードできませんでした（{kind:?}）: {e}");
            MediaEntry::Failed
        }
    })
}

fn draw(kind: Kind, bytes: &[u8], svg: &SvgRenderer) -> Result<Arc<RenderImage>, String> {
    let by_gpui = |format, bytes: Vec<u8>| {
        (Image::from_bytes(format, bytes).to_image_data(svg.clone())).map_err(|error| format!("{error:#}"))
    };
    match kind {
        Kind::Ico => match ico::largest(bytes).ok_or("it has no picture")? {
            ico::Picture::Ico(ico) => by_gpui(ImageFormat::Ico, ico),
            ico::Picture::Png(png) => by_gpui(ImageFormat::Png, png),
        },
        Kind::Tiff => {
            let image = by_gpui(ImageFormat::Tiff, bytes.to_vec())?;
            keep_pages(&image, tiff::pages(bytes));
            Ok(image)
        }
        #[cfg(target_os = "macos")]
        Kind::Avif | Kind::Heic => drawn(image_io::decode(bytes)?),
        #[cfg(not(any(target_os = "macos", target_family = "wasm")))]
        Kind::Avif => drawn(avif::decode(bytes)?),
        #[cfg(target_family = "wasm")]
        Kind::Avif => Err("it is not read on the web".into()),
        #[cfg(not(target_os = "macos"))]
        Kind::Heic => Err("it is not read on this OS".into()),
    }
}

#[cfg(not(target_family = "wasm"))]
fn drawn(pixels: Pixels) -> Result<Arc<RenderImage>, String> {
    let image = RgbaImage::from_raw(pixels.width as u32, pixels.height as u32, pixels.bgra);
    let frame = Frame::new(image.ok_or("its size is not that of its pixels")?);
    Ok(Arc::new(RenderImage::new(vec![frame])))
}

/// Why an image of type `mime` is not drawn on this OS, or on the web, where another draws it.
pub(super) fn not_drawn(mime: &str) -> Option<&'static str> {
    match mime {
        #[cfg(not(target_os = "macos"))]
        HEIC => Some("HEIC の画像は、この OS では表示できません。macOS では表示できます。"),
        #[cfg(target_os = "macos")]
        AVIF => Some("AVIF の画像を表示できるのは、macOS 13 からです。"),
        #[cfg(target_family = "wasm")]
        AVIF => Some("AVIF の画像は、このアプリでは表示できません。デスクトップ版では表示できます。"),
        _ => None,
    }
}

/// How many pages the TIFFs of more than one have, by the image of their first, while it is held.
static PAGES: Mutex<Vec<(Weak<RenderImage>, usize)>> = Mutex::new(Vec::new());

fn keep_pages(image: &Arc<RenderImage>, pages: usize) {
    if pages > 1 {
        let mut kept = PAGES.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|(image, _)| image.strong_count() > 0);
        kept.push((Arc::downgrade(image), pages));
    }
}

/// How many pages the TIFF whose first is `image` has, where it has more than that one.
pub(super) fn pages(image: &Arc<RenderImage>) -> Option<usize> {
    let kept = PAGES.lock().unwrap_or_else(PoisonError::into_inner);
    (kept.iter())
        .find(|(first, _)| std::ptr::eq(first.as_ptr(), Arc::as_ptr(image)))
        .map(|(_, pages)| *pages)
}
