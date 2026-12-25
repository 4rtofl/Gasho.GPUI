// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images gpui does not read (an AVIF, a HEIC), or reads otherwise than they are to be seen (the largest picture of
//! an ICO, how many pages a TIFF has): more-images, 4rtofl/Gasho.Epic#1272. A HEIC is read by macOS alone: what is in one
//! (HEVC) is patented, and Linux and Windows leave its license to each program. The web's app reads neither: the crate
//! that reads an AVIF does not build for it. A TIFF is of many kinds, which macOS reads more of than gpui.

#[cfg(not(any(target_os = "macos", target_family = "wasm")))]
mod avif;
mod ico;
#[cfg(target_os = "macos")]
mod image_io;
mod pixels;
#[cfg(test)]
mod tests;
mod tiff;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use gasho_gpui::config::Device;
use gasho_gpui::http::Agent;
use gasho_gpui::hub;
use gpui::{Image, ImageFormat, RenderImage, SvgRenderer};
use image::{Frame, RgbaImage};
#[cfg(not(target_os = "macos"))]
use pixels::MAX_SIDE;
use pixels::Pixels;

use super::MediaEntry;

const AVIF: &str = "image/avif";
const HEIC: &str = "image/heic";
const ICO: &str = "image/x-icon";
const TIFF: &str = "image/tiff";
/// In the place of the type of an image that is not read, as its file is too large.
const TOO_LARGE: &str = "too large";
/// The type of a file whose own is not known.
const UNTOLD: &str = "application/octet-stream";
/// How many bytes of a file are read to tell its format: more than the brands of any image in boxes take.
const START: usize = 256;

const BROKEN: &str = "画像を読めませんでした（壊れているか、対応していない画像です）";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Avif,
    Heic,
    Ico,
    Tiff,
    /// One gpui reads itself, in a file named as one of the others.
    Own(ImageFormat),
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
            // The last two are those of any image in boxes.
            if has(&[b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx"])
                || (mime != AVIF && has(&[b"mif1", b"msf1"]))
            {
                return Some(Self::Heic);
            }
        }
        // Those gpui reads by the type gasho-daemon tells are left to it.
        if matches!(
            ImageFormat::from_mime_type(mime),
            None | Some(ImageFormat::Ico | ImageFormat::Tiff)
        ) && let Some(format) = own_format(bytes)
        {
            return Some(Self::Own(format));
        }
        match mime {
            AVIF => Some(Self::Avif),
            HEIC | "image/heif" => Some(Self::Heic),
            ICO => Some(Self::Ico),
            TIFF => Some(Self::Tiff),
            _ => None,
        }
    }

    fn mime(self) -> &'static str {
        match self {
            Self::Avif => AVIF,
            Self::Heic => HEIC,
            Self::Ico => ICO,
            Self::Tiff => TIFF,
            Self::Own(format) => format.mime_type(),
        }
    }
}

/// Which of the formats gpui reads itself a file starts as.
fn own_format(bytes: &[u8]) -> Option<ImageFormat> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some(ImageFormat::Png),
        [0xff, 0xd8, 0xff, ..] => Some(ImageFormat::Jpeg),
        [b'G', b'I', b'F', b'8', ..] => Some(ImageFormat::Gif),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(ImageFormat::Webp),
        [b'B', b'M', ..] => Some(ImageFormat::Bmp),
        _ => None,
    }
}

/// The image `bytes`, read as `mime`, or that it is not drawn, which [`not_drawn`] says why: none for gpui to read it as it
/// reads the others.
pub(super) fn read(mime: &str, bytes: &[u8], svg: &SvgRenderer) -> Option<MediaEntry> {
    let kind = Kind::of(mime, bytes)?;
    // A broken file is not to take the app down where a decoder panics. rav1d's panics are not caught here: `avif` keeps
    // from it what it is known to panic at.
    let image = catch_unwind(AssertUnwindSafe(|| draw(kind, bytes, svg)))
        .unwrap_or_else(|_| Err("its decoder panicked".to_owned()));
    Some(match image {
        Ok(image) => MediaEntry::Loaded(image),
        Err(e) => {
            eprintln!("画像をデコードできませんでした（{kind:?}）: {e}");
            MediaEntry::Unsupported(kind.mime().to_owned())
        }
    })
}

fn draw(kind: Kind, bytes: &[u8], svg: &SvgRenderer) -> Result<Arc<RenderImage>, String> {
    let by_gpui = |format, bytes: Vec<u8>| {
        (Image::from_bytes(format, bytes).to_image_data(svg.clone())).map_err(|error| format!("{error:#}"))
    };
    match kind {
        Kind::Own(format) => by_gpui(format, bytes.to_vec()),
        Kind::Ico => match ico::largest(bytes).ok_or("it has no picture")? {
            ico::Picture::Ico(ico) => by_gpui(ImageFormat::Ico, ico),
            ico::Picture::Png(png) => by_gpui(ImageFormat::Png, png),
        },
        Kind::Tiff => {
            #[cfg(target_os = "macos")]
            let (image, full) = {
                let (pixels, full) = image_io::decode(bytes)?;
                (drawn(pixels)?, full)
            };
            #[cfg(not(target_os = "macos"))]
            let (image, full) = {
                let (width, height) = tiff::size(bytes).ok_or("it has no image")?;
                let samples = tiff::samples(bytes).ok_or("it has no image")?;
                // gpui makes room for all of it before it reads any, however large a broken file says it is, and then for
                // its pixels, of 4 bytes each.
                let room = width.saturating_mul(height).saturating_mul(samples.bytes.max(4));
                if width.max(height) > MAX_SIDE || room > pixels::MAX_PIXELS * 4 {
                    return Err(format!("its size is {width} × {height}"));
                }
                if samples.mixed {
                    return Err("gpui mixes up its samples".into());
                }
                let image = by_gpui(ImageFormat::Tiff, bytes.to_vec())?;
                let image = if samples.multiplied {
                    unmultiplied(&image)?
                } else {
                    image
                };
                (image, None)
            };
            keep_note(&image, tiff::pages(bytes), full);
            Ok(image)
        }
        #[cfg(target_os = "macos")]
        Kind::Avif | Kind::Heic => {
            let (pixels, full) = image_io::decode(bytes)?;
            let image = drawn(pixels)?;
            keep_note(&image, 1, full);
            Ok(image)
        }
        #[cfg(not(any(target_os = "macos", target_family = "wasm")))]
        Kind::Avif => drawn(avif::decode(bytes)?),
        #[cfg(target_family = "wasm")]
        Kind::Avif => Err("it is not read on the web".into()),
        #[cfg(not(target_os = "macos"))]
        Kind::Heic => Err("it is not read on this OS".into()),
    }
}

fn drawn(pixels: Pixels) -> Result<Arc<RenderImage>, String> {
    let image = RgbaImage::from_raw(pixels.width as u32, pixels.height as u32, pixels.bgra);
    let frame = Frame::new(image.ok_or("its size is not that of its pixels")?);
    Ok(Arc::new(RenderImage::new(vec![frame])))
}

/// `image`, whose colors gpui left multiplied by their alpha.
#[cfg(not(target_os = "macos"))]
fn unmultiplied(image: &RenderImage) -> Result<Arc<RenderImage>, String> {
    let size = image.size(0);
    let mut pixels = Pixels {
        width: size.width.0 as usize,
        height: size.height.0 as usize,
        bgra: image.as_bytes(0).ok_or("it has no pixels")?.to_vec(),
    };
    pixels.unmultiply();
    drawn(pixels)
}

/// Why an image of type `mime`, or one kept as [`TOO_LARGE`], is not drawn: none where no app of Gasho's reads the type.
pub(super) fn not_drawn(mime: &str) -> Option<&'static str> {
    match mime {
        TOO_LARGE => Some("大きすぎるので表示しません（表示できるのは 10MB まで）"),
        #[cfg(target_family = "wasm")]
        AVIF => Some("このアプリでは表示できません（AVIF はデスクトップ版だけ）"),
        #[cfg(target_family = "wasm")]
        HEIC => Some("このアプリでは表示できません（HEIC は macOS のデスクトップ版だけ）"),
        #[cfg(not(any(target_os = "macos", target_family = "wasm")))]
        HEIC => Some("この OS では表示できません（HEIC は macOS だけ）"),
        #[cfg(target_os = "macos")]
        AVIF if !image_io::reads_avif() => Some("この macOS では表示できません（AVIF は macOS 13 から）"),
        // An older gasho-daemon tells no type of the files that are shown as images by their names.
        UNTOLD => Some(BROKEN),
        _ if Kind::of(mime, b"").is_some() || ImageFormat::from_mime_type(mime).is_some() => Some(BROKEN),
        _ => None,
    }
}

/// The image at `path`, as [`hub::fetch_media`] reads it. Of one named as of a format this app draws none of, only its
/// start, unless that is of another: a photo made a JPEG on its way may keep its name.
pub(super) async fn fetch(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
) -> Result<hub::Media, hub::Error> {
    if let Some(MediaEntry::Unsupported(mime)) = never_drawn(path) {
        let bytes = hub::fetch_media_start(agent, server, device, machine, session_id, path, START).await?;
        if !is_drawn(&bytes) {
            return Ok(hub::Media { mime, bytes });
        }
    }
    hub::fetch_media(agent, server, device, machine, session_id, path).await
}

/// Whether a file that starts as `start` is of a format that is drawn where [`never_drawn`] says one is not.
fn is_drawn(start: &[u8]) -> bool {
    match Kind::of(UNTOLD, start) {
        None | Some(Kind::Heic) => false,
        Some(Kind::Avif) => cfg!(not(target_family = "wasm")),
        Some(Kind::Ico | Kind::Tiff | Kind::Own(_)) => true,
    }
}

/// What is to be said of the image at `path` until it is read, as this app draws none of the format it is named as.
pub(super) fn never_drawn(path: &str) -> Option<MediaEntry> {
    let (_, extension) = path.rsplit_once('.')?;
    let mime = match extension.to_ascii_lowercase().as_str() {
        "heic" | "heif" if cfg!(not(target_os = "macos")) => HEIC,
        "avif" if cfg!(target_family = "wasm") => AVIF,
        _ => return None,
    };
    Some(MediaEntry::Unsupported(mime.to_owned()))
}

/// What is kept in the place of an image that could not be read for `error`.
pub(super) fn not_read(error: &hub::Error) -> MediaEntry {
    match error {
        hub::Error::TooLarge(_) => MediaEntry::Unsupported(TOO_LARGE.to_owned()),
        _ => MediaEntry::Failed,
    }
}

/// What there is to say of the images beside their size, by each, while it is held.
static NOTES: Mutex<Vec<(Weak<RenderImage>, String)>> = Mutex::new(Vec::new());

/// Keeps that `image` is the first of `pages`, and how large it was in `full` before it was made smaller, where it was.
fn keep_note(image: &Arc<RenderImage>, pages: usize, full: Option<(usize, usize)>) {
    let pages = (pages > 1).then(|| format!("1 / {pages} ページ"));
    let full = full.map(|(width, height)| format!("縮めて表示（元は {width} × {height} px）"));
    let said: Vec<_> = pages.into_iter().chain(full).collect();
    if !said.is_empty() {
        let mut kept = NOTES.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|(image, _)| image.strong_count() > 0);
        kept.push((Arc::downgrade(image), said.join("・")));
    }
}

/// Which page `image` is of the TIFF it was read from, where that has others, and that it was made smaller, where it was.
pub(super) fn note(image: &Arc<RenderImage>) -> Option<String> {
    let kept = NOTES.lock().unwrap_or_else(PoisonError::into_inner);
    (kept.iter())
        .find(|(first, _)| std::ptr::eq(first.as_ptr(), Arc::as_ptr(image)))
        .map(|(_, note)| note.clone())
}
