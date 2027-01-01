// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A file that the file open in the Viewer holds, as an archive holds its files: opened over the one that holds it, to
//! which closing it goes back, or saved. It is taken out by a process of its own (`reader.rs`).
//!
//! For a format whose files hold others: its line in `formats::take`, and [`Root::open_inner_file`] and
//! [`Root::save_inner_file`] where they are pressed.

use std::io::{self, Cursor, Read};
use std::path::Path;
use std::process::{ChildStdout, Command};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use gasho_gpui::attachment::{decoded_pixels, guess_mime};
use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::media_controller::Outcome;
use gpui::{Context, ImageFormat, RenderImage, SvgRenderer, Task};
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, ImageDecoder, ImageReader, Limits};

use super::super::attached_image::AttachedViewer;
use super::super::tab_stops::Stops;
use super::super::{Detail, Root};
use super::formats::Format;
use super::local::local_name;
use super::reader::{self, Failure, Untaken};
use super::{FileViewer, MAX_BYTES, NOT_SHOWN, Stage, TOO_LARGE, format_for, saved_again};

/// How long a file is written to where it is saved before it is given up. One of any size is saved, unlike one shown.
const SAVED_WITHIN: Duration = Duration::from_secs(10 * 60);
/// The ids of why an image is not shown.
const NO_IMAGE: &str = "viewer-image-broken";
const LARGE_IMAGE: &str = "viewer-image-too-large";
/// The most pixels of an image that is shown, in all its frames: 1 GiB as they are decoded, as much as the process that
/// reads a file of another format may hold. An image is decoded by this one, and a file of few bytes can tell of more.
const MAX_PIXELS: u64 = 256 * 1024 * 1024;
/// The longest side of an image that is shown: gpui draws nothing of a longer one (`MAX_ATLAS_SIZE`), and says nothing.
const MAX_SIDE: u32 = 16_384;

/// Where a file held by another is.
#[derive(Clone)]
pub(super) struct InnerFile {
    /// The format of the file that holds it, and its bytes.
    pub(super) format: &'static Format,
    pub(super) bytes: Arc<Vec<u8>>,
    /// Which of its files it is, as `formats::take` is told.
    pub(super) part: usize,
}

impl InnerFile {
    /// The file, taken out by `command`, unless it is larger than the Viewer opens.
    pub(super) fn take(&self, command: Command, stop: &AtomicBool) -> Result<Vec<u8>, String> {
        let keep = |file: ChildStdout| {
            let mut bytes = Vec::new();
            // One larger than its archive says is given up here.
            match file.take(MAX_BYTES + 1).read_to_end(&mut bytes) {
                Ok(_) if bytes.len() as u64 > MAX_BYTES => Err(i18n::text(TOO_LARGE).into_owned()),
                Ok(_) => Ok(bytes),
                Err(error) => Err(error.to_string()),
            }
        };
        reader::take(command, self.bytes.clone(), keep, reader::WITHIN, stop).map_err(|untaken| match untaken {
            Untaken::Refused(why) => why,
            Untaken::Failed(failure) => failure.said().into_owned(),
        })
    }

    /// What saves the file where it is told, as it is taken out: it is never held whole, however large it is.
    pub(super) fn saving(&self) -> impl FnOnce(&Path) -> Result<u64, hub::Error> + Send + use<> {
        let command = reader::take_command(self.format, self.part, SAVED_WITHIN);
        let bytes = self.bytes.clone();
        move |to: &Path| {
            hub::write_whole(to, |file| {
                let mut file = file.try_clone().map_err(|error| hub::Error::Other(error.to_string()))?;
                let keep =
                    move |mut taken: ChildStdout| io::copy(&mut taken, &mut file).map_err(|error| error.to_string());
                // It goes on once the Viewer is closed, as what is saved from gasho-hub does.
                reader::take(command, bytes, keep, SAVED_WITHIN, &AtomicBool::new(false)).map_err(|untaken| {
                    hub::Error::Other(match untaken {
                        Untaken::Refused(why) => why,
                        Untaken::Failed(Failure::TimedOut) => i18n::text("viewer-inner-save-timed-out").into_owned(),
                        Untaken::Failed(_) => i18n::text("viewer-inner-save-stopped").into_owned(),
                    })
                })
            })
        }
    }
}

/// The type of the image `name`, when it is one that opens as the images of the conversation do.
fn image_type(name: &str) -> Option<&'static str> {
    guess_mime(name).filter(|mime| ImageFormat::from_mime_type(mime).is_some())
}

/// The image `bytes`, whose name is of the type `named`, or the id of why it is not shown.
fn read_image(
    key: &str,
    named: &'static str,
    bytes: Vec<u8>,
    svg_renderer: SvgRenderer,
) -> Result<Arc<RenderImage>, &'static str> {
    let mime = own_type(named, &bytes);
    if is_large_image(mime, &bytes) {
        return Err(LARGE_IMAGE);
    }
    if mime == "image/gif" {
        return gif(&bytes).ok_or(NO_IMAGE);
    }
    // Not as the images of the conversation are (`decoded`), which nobody asked for one by one: a photo of 100 million
    // pixels is too large there, and would be said to be broken here.
    let format = ImageFormat::from_mime_type(mime).ok_or(NOT_SHOWN)?;
    let image = gpui::Image::from_bytes(format, bytes).to_image_data(svg_renderer);
    image.map_err(|error| {
        eprintln!("画像をデコードできませんでした（{key}）: {error}");
        NO_IMAGE
    })
}

/// The type of an image by how it begins, or `named`: one saved from a page, or by a phone, often has the extension of
/// another, which gpui does not read it as.
fn own_type(named: &'static str, bytes: &[u8]) -> &'static str {
    match bytes {
        // AVIF and HEIC, neither of which gpui reads.
        [_, _, _, _, b'f', b't', b'y', b'p', ..] => "image/heif",
        _ => image::guess_format(bytes).map_or(named, |format| format.to_mime_type()),
    }
}

/// Whether an image is larger than is shown, as what gpui decodes it with reads its header. An SVG, which gpui draws no
/// larger than it can, tells no size.
fn is_large_image(mime: &str, bytes: &[u8]) -> bool {
    // One this fails on, gpui fails on too, before it makes room for the pixels.
    let decoder = image::ImageFormat::from_mime_type(mime)
        .and_then(|format| ImageReader::with_format(Cursor::new(bytes), format).into_decoder().ok());
    let Some(decoder) = decoder else {
        return false;
    };
    let (width, height) = decoder.dimensions();
    let pixels = u64::from(width) * u64::from(height);
    // A CMYK image takes more as it is read than the RGB one made of it.
    let bits = (decoder.color_type().bits_per_pixel()).max(decoder.original_color_type().bits_per_pixel());
    // A TIFF alone is decoded within the limits that are set unless others are.
    let most = Limits::default().max_alloc.filter(|_| mime == "image/tiff");
    width.max(height) > MAX_SIDE
        || pixels > MAX_PIXELS
        || decoded_pixels(mime, bytes).is_some_and(|pixels| pixels > MAX_PIXELS)
        || most.is_some_and(|most| pixels * u64::from(bits) / 8 > most)
}

/// The frames of a GIF up to where it cannot be read. gpui asks one that is cut short for its next frame for ever.
fn gif(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut decoder = GifDecoder::new(Cursor::new(bytes)).ok()?;
    // The picture so far and the frame that comes, which can say it is larger than the picture.
    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(2 * 4 * MAX_PIXELS);
    decoder.set_limits(limits).ok()?;
    let frames: Vec<_> = decoder
        .into_frames()
        .map_while(Result::ok)
        .map(|mut frame| {
            // In the order gpui has the colors of a pixel.
            for pixel in frame.buffer_mut().pixels_mut() {
                pixel.0.swap(0, 2);
            }
            frame
        })
        .collect();
    (!frames.is_empty()).then(|| Arc::new(RenderImage::new(frames)))
}

/// Closes what is open over the file that holds it, or whose text it is a diagram of, and nothing else: false when
/// nothing is.
pub(in crate::ui) fn close_inner(detail: &mut Detail) -> bool {
    let image = close_image(detail);
    let viewing = &mut detail.file_viewing;
    if !image {
        let Some(holder) = viewing.under.pop() else {
            return false;
        };
        let over = (viewing.open.replace(holder)).and_then(|mut diagram| diagram.over.take());
        if let Some(over) = over {
            viewing.back_to = std::mem::replace(&mut detail.viewer_opener, over.opener);
            detail.viewer_stops = over.stops;
            detail.viewing_now = Rc::default();
            return true;
        }
    }
    viewing.to_focus = match viewing.open.as_ref().map(|viewer| &viewer.stage) {
        Some(Stage::Archive(pane)) => pane.opener(),
        Some(Stage::Mail(pane)) => pane.opener(),
        _ => None,
    };
    true
}

/// Closes the image opened from the file that holds it, which is then kept no longer: false when there is none.
pub(super) fn close_image(detail: &mut Detail) -> bool {
    let Some(key) = detail.file_viewing.image.take() else {
        return false;
    };
    detail.media.forget(&key);
    detail.attached.take_if(|image| image.path == key).is_some()
}

impl Root {
    /// Opens `file`, `size` bytes called `name`, over the file in the Viewer that holds it, as a file of its format opens
    /// from the conversation. `path` says where it is, that file's path first, and is no other's.
    pub(super) fn open_inner_file(
        &mut self,
        file: InnerFile,
        path: String,
        name: String,
        size: u64,
        cx: &mut Context<Self>,
    ) {
        let stop = Arc::new(AtomicBool::new(false));
        let image = image_type(&name).filter(|_| size <= MAX_BYTES);
        let (stage, reading) = match (image, format_for(&name, size)) {
            (Some(mime), _) => (
                Stage::Reading,
                Self::read_inner_image(file.clone(), path.clone(), mime, stop.clone(), cx),
            ),
            // It is played from the parts of it a server gives, and is on none by itself.
            (None, Ok(format)) if format.is_video() => (Stage::Said(i18n::text(NOT_SHOWN).into()), Task::ready(())),
            (None, Ok(format)) => (
                Stage::Reading,
                Self::read_inner_file(file.clone(), format, stop.clone(), cx),
            ),
            (None, Err(why)) => (Stage::Said(i18n::text(why).into()), Task::ready(())),
        };
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let viewing = &mut detail.file_viewing;
        // Closed meanwhile, the file that holds it leaves it nothing to go back to.
        let Some(holder) = viewing.open.take() else {
            return;
        };
        // As when one opens from the conversation: where the code of the Markdown before it was scrolled to is not its,
        // and what a plugin was asked over the file that holds it does not close it.
        detail.viewer_stops = Stops::default();
        detail.viewing_now = Rc::default();
        viewing.under.push(holder);
        viewing.open = Some(FileViewer {
            path: Some(path),
            name,
            inner: Some(file),
            size: Some(size),
            stage,
            stop,
            opening: false,
            opened: None,
            saved: None,
            source: None,
            over: None,
            _reading: reading,
        });
        cx.notify();
    }

    fn read_inner_file(
        file: InnerFile,
        format: &'static Format,
        stop: Arc<AtomicBool>,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let take = reader::take_command(file.format, file.part, reader::WITHIN);
        let read = reader::command(format, 0);
        let stopped = stop.clone();
        let read = cx.background_executor().spawn(async move {
            let bytes = file.take(take, &stopped)?;
            super::read_file(format, read, bytes, stopped)
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.viewed_file_read(&stop, format, read, cx))
                .ok();
        })
    }

    fn read_inner_image(
        file: InnerFile,
        key: String,
        mime: &'static str,
        stop: Arc<AtomicBool>,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let take = reader::take_command(file.format, file.part, reader::WITHIN);
        let svg_renderer = cx.svg_renderer();
        let stopped = stop.clone();
        let read = cx.background_executor().spawn(async move {
            let bytes = file.take(take, &stopped)?;
            match read_image(&key, mime, bytes, svg_renderer) {
                Ok(image) => Ok((key, image)),
                Err(why) => Err(i18n::text(why).into_owned()),
            }
        });
        cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.inner_image_read(&stop, read, cx)).ok();
        })
    }

    /// Shows the image, over the file that holds it, as the images of the conversation are shown over the window.
    fn inner_image_read(
        &mut self,
        stop: &Arc<AtomicBool>,
        read: Result<(String, Arc<RenderImage>), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(viewer) = self.file_viewer_of(stop) else {
            return;
        };
        cx.notify();
        let (key, image) = match read {
            Ok(read) => read,
            Err(why) => {
                viewer.stage = Stage::Said(why.into());
                return;
            }
        };
        let name = viewer.name.clone();
        self.images.push(image.clone());
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let viewing = &mut detail.file_viewing;
        viewing.open = viewing.under.pop();
        viewing.image = Some(key.clone());
        // The other buttons go with what was said while it was read.
        viewing.to_focus = Some("close".into());
        detail.media.put(&key, Outcome::Loaded(image));
        detail.attached = Some(AttachedViewer::new(key, name, true));
    }

    /// Asks where to save `file`, first called by `name` alone: where it was in the file that holds it, as `../../a`,
    /// does not say where it goes. `path` is as [`Self::open_inner_file`] is told it.
    pub(super) fn save_inner_file(&mut self, file: &InnerFile, path: String, name: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            saved_again(detail, &path);
        }
        self.save_as(path, local_name(name), file.saving(), cx);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui::SvgRenderer;

    use super::{gif, is_large_image, read_image};

    /// A picture of one pixel, of the first of the colors, in a GIF.
    const PICTURE: &[u8] = b"\x2c\0\0\0\0\x01\0\x01\0\0\x02\x02\x44\x01\0";

    /// A GIF of `side` pixels square with `frames` of [`PICTURE`], red.
    fn red(side: u16, frames: usize) -> Vec<u8> {
        let [low, high] = side.to_le_bytes();
        let mut gif = b"GIF89a".to_vec();
        gif.extend([low, high, low, high, 0x80, 0, 0]);
        gif.extend(b"\xff\0\0\0\0\xff");
        gif.extend(PICTURE.repeat(frames));
        gif.push(0x3b);
        gif
    }

    /// A TIFF of `side` pixels square, of `samples` bytes each (RGB, or CMYK of 4), as far as its size is told. A `big`
    /// one, a BigTIFF, tells everything in more bytes.
    fn tiff(side: u32, samples: u32, big: bool) -> Vec<u8> {
        let entries = [
            (256, side),
            (257, side),
            (258, 8),
            (262, if samples == 4 { 5 } else { 2 }),
            (273, 8),
            (277, samples),
            (279, samples),
        ];
        let long = |number: usize| {
            let bytes = (number as u64).to_le_bytes();
            bytes[..if big { 8 } else { 4 }].to_vec()
        };
        let mut tiff = if big {
            b"II\x2b\0\x08\0\0\0".to_vec()
        } else {
            b"II\x2a\0".to_vec()
        };
        // Its directory comes next.
        tiff.extend(long(if big { 16 } else { 8 }));
        tiff.extend(&(entries.len() as u64).to_le_bytes()[..if big { 8 } else { 2 }]);
        for (tag, value) in entries {
            tiff.extend(u16::to_le_bytes(tag));
            tiff.extend(4u16.to_le_bytes());
            tiff.extend(long(1));
            tiff.extend(long(value as usize));
        }
        tiff.extend(long(0));
        tiff
    }

    // The app would end as it makes room for the first, 1 TB. What decodes a TIFF gives up over 512 MB, which would be
    // said of a broken one.
    #[test]
    fn a_tiff_is_too_large_by_what_it_takes_to_decode() {
        for (side, samples, big, large) in [
            (600_000, 3, true, true),
            (13_000, 3, true, false),
            (13_000, 3, false, false),
            (14_000, 3, false, true),
            (13_000, 4, false, true),
        ] {
            assert_eq!(
                is_large_image("image/tiff", &tiff(side, samples, big)),
                large,
                "{side} {samples} {big}"
            );
        }
    }

    // The images of the conversation leave it out, as they do one of more than 256 MiB, which is shown here too.
    #[test]
    fn a_big_tiff_is_shown() {
        let image = read_image(
            "a.zip/scan.tif",
            "image/tiff",
            tiff(1, 3, true),
            SvgRenderer::new(Arc::new(())),
        );
        // Its one pixel is what is 8 bytes into it: where its directory is.
        assert_eq!(
            image.expect("it is read").as_bytes(0),
            Some(&[0, 0, 16, 255][..]),
            "blue comes first in gpui"
        );
    }

    // Each frame is kept as large as the whole picture: 100 of 2000 x 2000 are 1.6 GB, of a file of 2 KB.
    #[test]
    fn a_moving_image_is_too_large_by_all_its_frames() {
        assert!(is_large_image("image/gif", &red(2000, 100)));
        assert!(!is_large_image("image/gif", &red(2000, 60)));
    }

    #[test]
    fn a_gif_keeps_its_colors() {
        let image = gif(&red(1, 2)).expect("it is read");
        assert_eq!(image.frame_count(), 2);
        assert_eq!(
            image.as_bytes(0),
            Some(&[0, 0, 255, 255][..]),
            "blue comes first in gpui"
        );
    }
}
