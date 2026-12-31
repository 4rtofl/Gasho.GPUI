// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A video Claude sent, in the conversation: its first picture and how long it is, which open it in the Viewer. Nothing
//! of it is played there. The videos are read one at a time, each no further than its first picture; one that cannot be
//! stays the file it was.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::attachment::remote_file_name;
use gasho_gpui::i18n;
use gasho_gpui::state::{SentFileKind, TranscriptBlock};
use gpui::{AnyElement, Canvas, Context, ObjectFit, ScrollHandle, SharedString, Task, div, img, prelude::*, px, rgba};

use super::super::super::detail::Glide;
use super::super::super::focus_ring::FocusRingExt;
use super::super::super::icons::icon;
use super::super::super::tab_stops::{BUTTON_KEYS, act};
use super::super::super::theme::{RADIUS_LG, TwText, border};
use super::super::super::{Detail, Root, Screen, tooltip, trial};
use super::super::formats::Format;
use super::super::player_controls::told;
use super::Opening;
use super::place::Places;
use super::reading::{Picture, Why};

/// The box the pictures are made for: a little less than the largest they are drawn in on a screen of two pixels to one,
/// for one of 1080 lines not to be drawn from all of them on a screen of one to one, where its writing would be rough.
const WITHIN: (u32, u32) = (960, 540);
/// The width over the height of a video not read yet.
const WIDE: f32 = 16. / 9.;
/// The room what is drawn over a picture takes: its sign and how long it is.
const ROOM: f32 = 72.;

/// The videos of the open session's conversation, by where they are on the working server.
#[derive(Default)]
pub(in crate::ui) struct Covers {
    covers: HashMap<String, Cover>,
    /// Those to be read, the last first: the conversation is at its end.
    waiting: Vec<String>,
    /// The one being read, and whether it is to be read once more where that fails: there is another connection since.
    reading: Option<(String, Task<()>)>,
    again: bool,
    /// Set as the session closes, and as the one being read is sent again, to stop what reads it; it also tells what
    /// was read for these from what was for another session's.
    pub(super) stop: Arc<AtomicBool>,
    places: Places,
}

enum Cover {
    Reading,
    Read {
        picture: Picture,
        /// In seconds.
        length: f64,
    },
    /// It cannot be played here.
    Refused,
    /// gasho-hub did not tell its size, or did not give its bytes: it may be read later.
    Failed,
}

impl Drop for Covers {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Covers {
    /// Whether one is being read.
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::ui) fn is_reading(&self) -> bool {
        self.reading.is_some()
    }

    /// Those that could not be read because gasho-hub or the working server was away are read again, once asked for.
    pub(in crate::ui) fn forget_failed(&mut self) {
        self.covers.retain(|_, cover| !matches!(cover, Cover::Failed));
        self.again = self.reading.is_some();
    }

    /// Goes before the box `scroll` scrolls `page` of the conversation in, or all of it, told to go to its end `to_end`
    /// times, or gliding to the row `to_message`: what is read there stays where it is as a video over it takes more room
    /// or less.
    pub(in crate::ui) fn hold(
        &self,
        scroll: &ScrollHandle,
        page: Option<String>,
        to_end: u64,
        glide: &Rc<Cell<Option<Glide>>>,
        to_message: Option<usize>,
    ) -> Canvas<()> {
        self.places.hold(scroll, page, to_end, glide, to_message)
    }

    /// Those asked for already of the videos `block` sends.
    pub(in crate::ui) fn asked_for<'a>(&'a self, block: &'a TranscriptBlock) -> impl Iterator<Item = &'a str> {
        shown_videos(block).filter(move |path| self.covers.contains_key(*path))
    }

    /// The video at `path` was sent again, perhaps changed: it is to be read as it is now.
    pub(in crate::ui) fn forget(&mut self, path: &str) {
        self.covers.remove(path);
        self.waiting.retain(|waiting| waiting != path);
        if (self.reading.as_ref()).is_some_and(|(reading, _)| reading == path) {
            // Without its task, the thread that reads it would go on to its first picture.
            self.stop.store(true, Ordering::Relaxed);
            self.stop = Arc::default();
            self.reading = None;
        }
    }
}

/// The paths of the videos a SendUserFile call sent to be shown, not offered as files.
fn shown_videos(block: &TranscriptBlock) -> impl Iterator<Item = &str> {
    let files = match block {
        TranscriptBlock::ToolUse { sent: Some(sent), .. } if !sent.attach => sent.files.as_slice(),
        _ => &[],
    };
    (files.iter())
        .filter(|file| file.kind == SentFileKind::Video)
        .map(|file| file.path.as_str())
}

/// The format that plays the file at `path`.
fn format_of(path: &str) -> Option<&'static Format> {
    Format::of(remote_file_name(path)).filter(|format| format.is_video())
}

impl Root {
    /// Reads the first pictures of the videos of the open transcript not asked for yet, while its working server is
    /// connected; none of the conversation in the panel, where a video is only named.
    pub(in crate::ui) fn read_covers(&mut self, cx: &mut Context<Self>) {
        if trial::Conversation::now().in_panel() {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        let covers = &mut detail.file_viewing.covers;
        let before = covers.covers.len();
        for entry in &detail.conversation.transcript().entries {
            for path in entry.blocks.iter().flat_map(shown_videos) {
                if !covers.covers.contains_key(path) && format_of(path).is_some() {
                    covers.covers.insert(path.to_owned(), Cover::Reading);
                    covers.waiting.push(path.to_owned());
                }
            }
        }
        let more = covers.covers.len() > before;
        if covers.reading.is_none() && !covers.waiting.is_empty() {
            self.read_next_cover(cx);
        }
        if more {
            self.videos_changed(cx);
        }
    }

    fn read_next_cover(&mut self, cx: &mut Context<Self>) {
        let Some(covers) = self.covers() else {
            return;
        };
        covers.reading = None;
        let Some(path) = covers.waiting.pop() else {
            return;
        };
        let stop = covers.stop.clone();
        let Some((remote, format)) = self.remote(&path).map(Arc::new).zip(format_of(&path)) else {
            self.cover_read(&stop, &path, Cover::Failed, cx);
            return;
        };
        let read = path.clone();
        let reading = cx.spawn(async move |this, cx| {
            let asked = remote.clone();
            let size = (cx.background_executor())
                .spawn(async move { asked.size().await })
                .await;
            let cover = match size {
                Ok(size) => {
                    let opening = Opening::new(remote, size, format, stop.clone());
                    let opened = cx.background_executor().spawn(async move {
                        // What reads it ends here.
                        opening
                            .first(WITHIN)
                            .map(|opened| (opened.first.clone(), opened.facts.length))
                    });
                    match opened.await {
                        Ok((picture, length)) => Cover::Read { picture, length },
                        Err(Why::Away(_)) => Cover::Failed,
                        Err(_) => Cover::Refused,
                    }
                }
                Err(_) => Cover::Failed,
            };
            this.update(cx, |this, cx| this.cover_read(&stop, &path, cover, cx))
                .ok();
        });
        if let Some(covers) = self.covers() {
            covers.reading = Some((read, reading));
        }
    }

    fn covers(&mut self) -> Option<&mut Covers> {
        Some(&mut self.detail_mut()?.file_viewing.covers)
    }

    /// Keeps what the video at `path` was read into, unless the session was closed since, and reads the next.
    fn cover_read(&mut self, stop: &Arc<AtomicBool>, path: &str, cover: Cover, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let covers = &mut detail.file_viewing.covers;
        if !Arc::ptr_eq(&covers.stop, stop) {
            return;
        }
        if std::mem::take(&mut covers.again) && matches!(cover, Cover::Failed) {
            covers.waiting.push(path.to_owned());
            return self.read_next_cover(cx);
        }
        covers.covers.insert(path.to_owned(), cover);
        self.videos_changed(cx);
        self.read_next_cover(cx);
    }

    /// Has the conversation drawn again, which does not hear of the videos; the Chat page draws its own.
    fn videos_changed(&self, cx: &mut Context<Self>) {
        self.redraw_conversation(cx);
        cx.notify();
    }
}

/// The video at `path`, which Claude sent, `height` high, or `named` where it is not played here, or while the working
/// server is away, with no `height`: what is read under it stays where it is as it goes from one to the other. None of a
/// file that is no video of the Viewer's. `id` is its own in the conversation.
pub(in crate::ui) fn sent(
    detail: &Detail,
    id: &str,
    path: &str,
    height: Option<f32>,
    scale: f32,
    named: impl FnOnce() -> AnyElement,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    format_of(path)?;
    let card = height.and_then(|height| card(detail, id, path, height, scale, cx));
    let places = &detail.file_viewing.covers.places;
    Some(places.place(id, card.unwrap_or_else(named)).into_any_element())
}

/// [`sent`], as it is played: none of one that is not.
fn card(detail: &Detail, id: &str, path: &str, height: f32, scale: f32, cx: &Context<Root>) -> Option<AnyElement> {
    let read = match detail.file_viewing.covers.covers.get(path)? {
        Cover::Reading => None,
        Cover::Read { picture, length } => Some((picture.image.clone(), told(*length, *length))),
        Cover::Refused | Cover::Failed => return None,
    };
    let wide = read.as_ref().map_or(WIDE, |(image, _)| {
        let size = image.size(0);
        size.width.0 as f32 / (size.height.0 as f32).max(1.)
    });
    let selector = match &read {
        Some((_, length)) => format!("sent-video {length}"),
        None => "sent-video".into(),
    };
    let name = remote_file_name(path).to_owned();
    let stop = detail.stops.stop(id.to_owned(), cx);
    let opened = path.to_owned();
    let card = div()
        .id(SharedString::from(format!("video-{id}")))
        .debug_selector(move || selector)
        .tooltip(tooltip::text(i18n::text_with(
            "viewer-video-press",
            [("name", name.into())],
        )))
        .relative()
        .h(px(height))
        .w(px((height * wide).max(ROOM)))
        .max_w_full()
        .rounded(px(RADIUS_LG))
        .overflow_hidden()
        .border_1()
        .border_color(border())
        .bg(rgba(0x000000ff))
        .cursor_pointer();
    let card = stop.presses(
        card,
        BUTTON_KEYS,
        act(cx, move |this, _, cx| {
            this.open_file_viewer(opened.clone(), remote_file_name(&opened).to_owned(), None, cx);
        }),
    );
    let sign = div().absolute().inset_0().flex().items_center().justify_center().child(
        div()
            .size(px(48.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgba(0x000000a6))
            .child(icon("play", 20., rgba(0xffffffff))),
    );
    let card = match read {
        Some((image, length)) => card
            .child(
                img(image)
                    .absolute()
                    .inset_0()
                    .size_full()
                    // Within the border: gpui clips what is in it to a rectangle, not to its round corners.
                    .rounded(px(RADIUS_LG - 1.))
                    .object_fit(ObjectFit::Contain),
            )
            .child(sign)
            .child(
                div()
                    .absolute()
                    .right(px(8.))
                    .bottom(px(8.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .bg(rgba(0x000000b3))
                    .tw_text_xs_by(scale)
                    .tabular_nums()
                    .text_color(rgba(0xffffffff))
                    .child(length),
            ),
        None => card.child(sign),
    };
    Some(card.focus_ring(Some(&stop.focus)).into_any_element())
}
