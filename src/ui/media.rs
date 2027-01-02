// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images of a conversation, those sent in it and those of its replies: what reads them, and what frees the pictures
//! no longer drawn. Which are to be read, and whether an answer is still waited for, is the [`MediaController`]'s alone
//! to say; each conversation on the screen has its own.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use gasho_gpui::attachment;
use gasho_gpui::file_router::{FileKey, FileSource};
use gasho_gpui::file_text::{decode_base64, is_svg};
use gasho_gpui::hub;
use gasho_gpui::media_controller::{Conversation, Media, MediaController, Outcome, Read};
use gasho_gpui::reply_image::{ReplyImage, reply_image};
use gasho_gpui::state::HubToClient;
use gpui::{Context, RenderImage};

use super::file_reads::Reader;
use super::{Root, Screen, attached_images, detail, image_size, shown_images, theme, trial};

/// An image that was asked for.
pub(super) type ImageState = Media<Arc<RenderImage>>;

/// What came of an image that was read.
pub(super) type Came = Outcome<Arc<RenderImage>>;

/// The images of one conversation.
pub(super) struct Images {
    controller: MediaController<Arc<RenderImage>>,
    /// The keys of those asked for, which the controller does not list.
    asked: BTreeSet<String>,
    version: u64,
}

impl Images {
    pub(super) fn of(machine: &str, session_id: &str) -> Self {
        let mut controller = MediaController::default();
        let before = controller.open(Conversation {
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
        });
        debug_assert!(before.is_empty(), "none was open");
        Self {
            controller,
            asked: BTreeSet::new(),
            version: 0,
        }
    }

    /// Another each time what is drawn of them may have changed.
    pub(super) fn version(&self) -> u64 {
        self.version
    }

    /// The image kept as `key` ([`ReplyImage::key`]), once asked for.
    pub(super) fn get(&self, key: &str) -> Option<&ImageState> {
        self.controller.media(key)
    }

    /// The pictures read, for [`Root::release_images`] to keep.
    pub(super) fn pictures(&self) -> impl Iterator<Item = &Arc<RenderImage>> {
        self.asked.iter().filter_map(|key| match self.get(key) {
            Some(Media::Done(Outcome::Loaded(picture))) => Some(picture),
            _ => None,
        })
    }

    /// `image` is shown in the conversation: what to read, unless it was asked for already.
    #[must_use = "the image is to be read"]
    pub(super) fn want(&mut self, image: ReplyImage) -> Option<Read> {
        let read = self.controller.want(image);
        self.began(read)
    }

    /// The user opens the image at `path` by itself: what to read, also when it failed before.
    #[must_use = "the image is to be read"]
    pub(super) fn want_opened(&mut self, path: &str) -> Option<Read> {
        let read = self.controller.want_opened(at_path(path));
        self.began(read)
    }

    fn began(&mut self, read: Option<Read>) -> Option<Read> {
        if let Some(read) = &read {
            self.asked.insert(read.image().key().to_owned());
            self.version += 1;
        }
        read
    }

    /// Whether the answer to `read` is still waited for.
    pub(super) fn awaits(&self, read: &Read) -> bool {
        matches!(self.get(read.image().key()), Some(Media::Reading(current)) if current == read)
    }

    /// Keeps what came of `read`, unless it is no longer waited for: whether it was kept.
    fn finish(&mut self, read: &Read, outcome: Came) -> bool {
        let kept = self.controller.finish(read, outcome);
        if kept {
            self.version += 1;
        }
        kept
    }

    /// The image kept as `key` was sent again, or is shown no longer: it is read again as it is wanted next.
    pub(super) fn forget(&mut self, key: &str) {
        // Held no longer, the picture is freed by `Root::release_images`, which alone tells GPUI.
        drop(self.controller.sent_again(key));
        self.asked.remove(key);
        self.version += 1;
    }

    /// gasho-hub or the working server is connected again: those that failed, and those whose answer may have been lost
    /// with the connection, are read again as they are wanted next.
    fn connected_again(&mut self) {
        let before = self.asked.len();
        self.controller.connected_again();
        self.asked.retain(|key| self.controller.media(key).is_some());
        if self.asked.len() != before {
            self.version += 1;
        }
    }

    /// Keeps `outcome` as `key`, of an image read by other means: out of a file that holds it.
    #[cfg(any(
        all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))),
        all(test, target_os = "linux")
    ))]
    pub(super) fn put(&mut self, key: &str, outcome: Came) {
        self.forget(key);
        if let Some(read) = self.want(at_path(key)) {
            self.finish(&read, outcome);
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn asked(&self) -> Vec<&str> {
        self.asked.iter().map(String::as_str).collect()
    }
}

/// The image at `path` on the working server, sent in the conversation: read through gasho-hub's `/media/`.
fn at_path(path: &str) -> ReplyImage {
    ReplyImage::Local {
        abs: path.to_owned(),
        rel: None,
    }
}

/// An image's data as `file.get` gives it: an image in base64, an SVG as its text.
enum Data {
    Base64(String),
    Text(String),
}

/// The image `key` of type `mime` decoded, or that it cannot be shown. Why is written to the standard error, as a
/// browser writes it to its console: the screen says only that it cannot be shown (gasho-web's `Unavailable`).
pub(super) fn decoded(key: &str, mime: &str, bytes: Vec<u8>, svg_renderer: gpui::SvgRenderer) -> Came {
    if let Some(came) = trial::read_image(mime, &bytes, &svg_renderer) {
        return came;
    }
    let Some(format) = gpui::ImageFormat::from_mime_type(mime) else {
        return Outcome::Unsupported(mime.to_owned());
    };
    let image = image_size::to_decode(format, bytes)
        .ok_or_else(|| gasho_gpui::not_shown!("大きすぎるか、大きさを読めません").to_owned())
        .and_then(|bytes| read_image(format, bytes, svg_renderer));
    match image {
        Ok(image) => Outcome::Loaded(image),
        Err(e) => {
            eprintln!("画像をデコードできませんでした（{key}）: {e}");
            Outcome::Failed
        }
    }
}

impl Root {
    /// Reads the images of the open transcript not asked for yet, each once, while the working server is connected: those
    /// Claude sent, and those the user sent while they are small pictures.
    pub(super) fn fetch_media(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let files = detail::Files::of(live);
        let Some(detail) = &mut live.detail else {
            return;
        };
        if !files.online {
            return;
        }
        let mut reads = Vec::new();
        for entry in &detail.conversation.transcript().entries {
            let attached = files.thumbnails.then(|| attached_images(entry)).into_iter().flatten();
            for path in entry.blocks.iter().flat_map(shown_images).chain(attached) {
                if detail.media.get(path).is_none() {
                    reads.extend(detail.media.want(at_path(path)));
                }
            }
        }
        for read in reads {
            self.read_image(read, cx);
        }
        trial::read_covers(self, cx);
    }

    /// Reads again the images that could not be read, once gasho-hub or the working server is connected again: they may
    /// have failed only because it was away (gasho-web reads its pictures again as it connects).
    /// The images of Claude's replies asked for with `file.get` are asked for again too, as they are drawn: the answer may
    /// not come over the lost connection.
    pub(super) fn read_failed_media_again(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.images_come_back();
            detail.media.connected_again();
            trial::forget_failed_covers(detail);
        }
        self.fetch_media(cx);
    }

    /// Reads the image `src` of a reply of Claude's, drawn as a picture, unless it was asked for already.
    pub(super) fn read_reply_image(&mut self, src: &str, cx: &mut Context<Self>) {
        let read = self.detail_mut().and_then(|detail| {
            let at = reply_image(src, detail.cwd.as_deref())?;
            detail.media.want(at)
        });
        if let Some(read) = read {
            self.read_image(read, cx);
        }
    }

    /// Reads the image at `path` of the open session, which the viewer shows, unless it was asked for already.
    pub(super) fn read_shown_image(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Some(read) = self.detail_mut().and_then(|detail| detail.media.want(at_path(path))) {
            self.read_image(read, cx);
        }
    }

    /// Does `read`, of the open conversation: from the web; from the session's folder with `file.get`, as the files panel
    /// reads its files; else by its absolute path, through gasho-hub's `/media/`.
    pub(super) fn read_image(&mut self, read: Read, cx: &mut Context<Self>) {
        let agent = self.agent.clone();
        match read.image().clone() {
            ReplyImage::Web(url) => {
                self.fetch_image(read, async move { hub::fetch_web_image(&agent, &url).await }, cx);
            }
            ReplyImage::Local { rel: Some(rel), .. } => self.ask_reply_file(read, rel, cx),
            ReplyImage::Local { abs, rel: None } => {
                let Some(connected) = self.connection.connected() else {
                    self.media_done(&read, Outcome::Failed, cx);
                    return;
                };
                let (server, device) = (connected.server.clone(), connected.device.clone());
                let Conversation { machine, session_id } = read.conversation().clone();
                let fetch =
                    async move { trial::fetch_media(&agent, &server, &device, &machine, &session_id, &abs).await };
                self.fetch_image(read, fetch, cx);
            }
        }
    }

    /// Asks gasho-hub for the file `rel` of the open session's folder, an image of Claude's reply.
    fn ask_reply_file(&mut self, read: Read, rel: String, cx: &mut Context<Self>) {
        let Conversation { machine, session_id } = read.conversation().clone();
        let key = FileKey {
            machine,
            session_id,
            path: rel,
        };
        let encoding = trial::reply_file_encoding(self, &key, cx);
        let source = FileSource::File(key);
        let asked = self.read_source(source, encoding.as_deref(), Reader::Reply(read.clone()));
        if asked.is_err() {
            self.media_done(&read, Outcome::Failed, cx);
        }
        cx.notify();
    }

    /// Takes the file that `read` asked for: its picture, decoded off the window's thread, or that it cannot be shown,
    /// which shows its link.
    pub(super) fn reply_file_received(&mut self, read: Read, message: &HubToClient, cx: &mut Context<Self>) {
        let HubToClient::File { path, file, .. } = message else {
            return;
        };
        if self.reads_media(&read).is_none() {
            return;
        }
        let data = file.as_ref().and_then(|file| match &file.image {
            Some(image) => Some((image.mime.clone(), Data::Base64(image.data.clone()))),
            None => file
                .text
                .as_deref()
                .filter(|_| is_svg(path))
                .map(|text| ("image/svg+xml".to_owned(), Data::Text(text.to_owned()))),
        });
        let Some((mime, data)) = data else {
            self.media_came(&read, Outcome::Failed, cx);
            return;
        };
        let svg_renderer = cx.svg_renderer();
        let key = read.image().key().to_owned();
        self.decode_image(
            read,
            async move {
                let bytes = match data {
                    Data::Base64(data) => decode_base64(&data),
                    Data::Text(text) => Some(text.strip_prefix('\u{feff}').unwrap_or(&text).as_bytes().to_vec()),
                };
                bytes.map_or(Outcome::Failed, |bytes| decoded(&key, &mime, bytes, svg_renderer))
            },
            cx,
        );
    }

    /// Does `read` with `fetch`. The answer is decoded off the window's thread, so that a broken image is said as one.
    fn fetch_image(
        &mut self,
        read: Read,
        fetch: impl Future<Output = Result<hub::Media, hub::Error>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let svg_renderer = cx.svg_renderer();
        let key = read.image().key().to_owned();
        self.decode_image(
            read,
            async move {
                match fetch.await {
                    Ok(media) => decoded(&key, &media.mime, media.bytes, svg_renderer),
                    Err(e) => {
                        eprintln!("画像を読めませんでした（{key}）: {e}");
                        trial::not_read(&e)
                    }
                }
            },
            cx,
        );
    }

    fn decode_image(&mut self, read: Read, work: impl Future<Output = Came> + Send + 'static, cx: &mut Context<Self>) {
        let work = cx.background_executor().spawn(work);
        cx.spawn(async move |this, cx| {
            let outcome = work.await;
            this.update(cx, |this, cx| this.media_came(&read, outcome, cx)).ok();
        })
        .detach();
    }

    /// The conversation on the screen that waits for the answer to `read`: none once it is gone, or the image was asked
    /// for again.
    fn reads_media(&self, read: &Read) -> Option<trial::Conversation> {
        trial::Conversation::find(self, |detail| detail.media.awaits(read))
    }

    /// Keeps what came of `read` in the conversation that waits for it, if any does. A picture not kept was never drawn,
    /// and goes with its last `Arc`.
    pub(super) fn media_came(&mut self, read: &Read, outcome: Came, cx: &mut Context<Self>) {
        if let Some(at) = self.reads_media(read) {
            at.on(self, |root| root.media_done(read, outcome, cx));
        }
    }

    /// Keeps what came of `read` in the open conversation. A 401 is said on the image, not by leaving the screen: the
    /// connection, which would hear it too, is what sends back to pairing.
    fn media_done(&mut self, read: &Read, outcome: Came, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let loaded = match &outcome {
            Outcome::Loaded(image) => Some(image.clone()),
            _ => None,
        };
        // Whether it is of another format than the one of its name, where this app draws none of that: none where what
        // came does not say.
        let path = read.image().key();
        let misnamed = match (trial::never_drawn(path), &outcome) {
            (Some(Outcome::Unsupported(named)), Outcome::Unsupported(mime)) => Some(*mime != named),
            (Some(Outcome::Unsupported(_)), Outcome::Loaded(_)) => Some(true),
            _ => None,
        };
        if !detail.media.finish(read, outcome) {
            return;
        }
        match misnamed {
            Some(true) => {
                detail.misnamed.insert(path.to_owned());
            }
            Some(false) => {
                detail.misnamed.remove(path);
            }
            None => {}
        }
        // The image pushes what is below it down: the latest entries stay in view when they were. An image the user
        // sent is shown over the conversation, which it leaves where it was.
        if loaded.is_some() && detail.near_end() && detail.attached.as_ref().is_none_or(|a| a.path != path) {
            detail.scroll_to_bottom();
        }
        self.images.extend(loaded);
        cx.notify();
    }

    /// Frees, in every window, the images no longer held by the conversations on the screen (closed, switched, logged
    /// out of, read again or sent again): GPUI keeps an image drawn from its own bytes until it is told to drop it.
    pub(super) fn release_images(&mut self, cx: &mut Context<Self>) {
        if self.images.is_empty() {
            return;
        }
        let mut held: HashSet<*const RenderImage> = (self.details())
            .flat_map(|d| d.media.pictures().chain(d.attachment_thumbs.values()))
            .map(Arc::as_ptr)
            .collect();
        held.extend(
            self.composer
                .read(cx)
                .drafts
                .values()
                .flat_map(|d| d.thumbs.values().map(Arc::as_ptr)),
        );
        self.images.retain(|image| {
            let kept = held.contains(&Arc::as_ptr(image));
            if !kept {
                let image = image.clone();
                #[cfg(all(test, target_os = "linux"))]
                super::media_tests::freed(&image);
                // Deferred, so that the window being updated now is among those it is dropped from.
                cx.defer(move |cx| cx.drop_image(image, None));
            }
            kept
        });
    }
}

/// The image of the file `bytes`, or why there is none.
pub(super) fn read_image(
    format: gpui::ImageFormat,
    bytes: Vec<u8>,
    svg_renderer: gpui::SvgRenderer,
) -> Result<Arc<gpui::RenderImage>, String> {
    match format {
        gpui::ImageFormat::Gif => read_gif(bytes),
        _ => (gpui::Image::from_bytes(format, bytes).to_image_data(svg_renderer)).map_err(|error| error.to_string()),
    }
}

/// How many errors in a row a GIF is read past. The next frame may be read after one (its data was not of its size), but
/// where the file is cut short, or is no longer a GIF, the same error comes back for ever.
const GIF_ERRORS: usize = 64;

/// The frames of the GIF `bytes` that can be read, as gpui reads them; but gpui reads past every error, and so never
/// comes to the end of a GIF gone wrong, and takes as much memory as a file says its picture is large.
pub(super) fn read_gif(bytes: Vec<u8>) -> Result<Arc<gpui::RenderImage>, String> {
    use image::{AnimationDecoder as _, ImageDecoder as _};

    let read = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes));
    let mut gif = read.map_err(|error| error.to_string())?;
    let (width, height) = gif.dimensions();
    if width == 0 || height == 0 {
        return Err("GIF has no size".into());
    }
    let mut limits = image::Limits::no_limits();
    // Three pictures of 4 bytes a pixel: the frame, what it is drawn over, and the two together.
    limits.max_alloc = Some(3 * 4 * attachment::MAX_THUMBNAIL_PIXELS);
    gif.set_limits(limits).map_err(|error| error.to_string())?;
    let mut frames = Vec::new();
    let mut errors = 0;
    for frame in gif.into_frames() {
        match frame {
            Ok(mut frame) => {
                // gpui draws BGRA.
                for pixel in frame.buffer_mut().as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
                frames.push(frame);
                errors = 0;
            }
            Err(_) if errors == GIF_ERRORS => break,
            Err(_) => errors += 1,
        }
    }
    if frames.is_empty() {
        return Err("GIF could not be decoded: all frames failed".into());
    }
    Ok(Arc::new(gpui::RenderImage::new(frames)))
}

pub(super) fn decode_thumbnail(
    mime: Option<&str>,
    bytes: &mut Vec<u8>,
    renderer: &gpui::SvgRenderer,
) -> Option<Arc<gpui::RenderImage>> {
    if !attachment::should_decode_thumbnail(mime, bytes) {
        return None;
    }
    let format = mime.and_then(gpui::ImageFormat::from_mime_type)?;
    let decode = |bytes: Vec<u8>| {
        let image = gpui::Image::from_bytes(format, bytes);
        (image.to_image_data(renderer.clone()).ok(), image.bytes)
    };
    let full = match format {
        gpui::ImageFormat::Svg => {
            let edge = gpui::DevicePixels(attachment::THUMBNAIL_EDGE_PX as i32);
            let svg = renderer.parse_svg(bytes).ok()?;
            let as_wide = gpui::SvgSize::Size(gpui::size(edge, edge));
            renderer.render_parsed(&svg, as_wide).ok()?
        }
        gpui::ImageFormat::Gif => read_gif(attachment::first_gif_frame(bytes)?).ok()?,
        _ => {
            let (decoded, file) = decode(std::mem::take(bytes));
            *bytes = file;
            decoded?
        }
    };
    let size = full.size(0);
    let (w, h) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
    if w <= attachment::THUMBNAIL_EDGE_PX && h <= attachment::THUMBNAIL_EDGE_PX {
        return Some(full);
    }
    let raw = full.as_bytes(0)?;
    let bmp = attachment::downsample_bgra_to_bmp(
        raw,
        w,
        h,
        attachment::THUMBNAIL_EDGE_PX,
        theme::to_hex(theme::SURFACE_RAISED()),
    )?;
    drop(full);
    gpui::Image::from_bytes(gpui::ImageFormat::Bmp, bmp)
        .to_image_data(renderer.clone())
        .ok()
}

pub(super) fn image_extension(format: gpui::ImageFormat) -> &'static str {
    match format {
        gpui::ImageFormat::Png => "png",
        gpui::ImageFormat::Jpeg => "jpg",
        gpui::ImageFormat::Webp => "webp",
        gpui::ImageFormat::Gif => "gif",
        gpui::ImageFormat::Svg => "svg",
        gpui::ImageFormat::Bmp => "bmp",
        gpui::ImageFormat::Tiff => "tif",
        gpui::ImageFormat::Ico => "ico",
        gpui::ImageFormat::Pnm => "pnm",
    }
}
