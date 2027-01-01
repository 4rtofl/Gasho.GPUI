// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A video in the Viewer: its pictures over the controls of what is played (`player_controls.rs`), or both over the
//! whole screen. A process of its own reads it (`serve.rs`), asked for one thing at a time: the picture where it is gone
//! to, the next ones a little ahead, and the parts of its sound. They go by the time of the sound (`playback.rs`), which
//! waits for them. In the conversation, its first picture alone is read (`cover.rs`).

mod cover;
mod file;
mod h264;
mod messages;
mod movie;
mod mp4;
mod picture;
mod place;
mod reading;
mod serve;
mod source;
#[cfg(test)]
mod tests;
mod voice;
mod vp9;
mod webm;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;
use gpui::{
    AnyElement, AnyWindowHandle, App, AsyncApp, Context, Div, ImageId, Keystroke, MouseMoveEvent, ObjectFit, Pixels,
    SharedString, Size, Stateful, Task, WeakEntity, Window, canvas, div, img, prelude::*, px, relative, rgba,
};

use self::messages::Facts;
use self::movie::SAME;
use self::reading::{By, Picture, Reading, Why};
use self::source::Source;
use super::super::Root;
use super::super::focus_ring::{kept_down, watch_pointer};
use super::super::tab_stops::Stops;
use super::super::theme::{FOREGROUND, MUTED_FG, PRIMARY, RADIUS_XL, RED_400, SURFACE, TwText, alpha, rgb};
use super::formats::Format;
use super::playback::{Failed, Playback, Shared};
use super::player_controls::{OnPress, Played, Press, controls, pressed_by, seeks};
use super::reader::Failure;
use super::{FileViewer, Remote, Stage};
use crate::ui::sound_output::{Output, lock};

pub(in crate::ui) use self::cover::{Covers, sent};
pub(super) use self::serve::serve;
pub(super) use self::source::Parts;

/// The frames of a part of its sound: 1.4 seconds of one of 48,000 a second.
const SOUND_PART: u64 = 1 << 16;
/// How often, while it plays, it is looked at whether the next picture is to be shown.
const TICK: Duration = Duration::from_millis(8);
/// The pictures it starts with, and the most kept ahead: so many, and no more than so many bytes of them.
const START_WITH: usize = 3;
const AHEAD: usize = 8;
const AHEAD_BYTES: usize = 64 * 1024 * 1024;
/// How far behind the sound the pictures may be, in seconds, before it waits for them.
const BEHIND: f64 = 0.5;
/// How long it waits before it says so.
const SLOW: Duration = Duration::from_millis(500);
/// How long its controls are shown over the whole screen once the mouse is still.
const STILL: Duration = Duration::from_secs(3);
/// How long after the button of the full screen is pressed the mouse may press again and mean the same press: twice, as
/// people do. The button is somewhere else by then, and so is what is under the mouse in the window, which some OSes tell
/// a double click by.
const TWICE: Duration = Duration::from_millis(500);
/// How often it is looked at whether the window is as large as it is asked to be, and how many looks after it was asked
/// it is not waited for any more.
const LOOK: Duration = Duration::from_millis(50);
const LOOKS: usize = 100;
/// How many looks macOS moves a window for, most times, and how many times one that does not move is asked to.
const MOVES: usize = 20;
const TRIES: usize = 5;
/// The box its first picture is made for, before the one it is shown in is laid out.
const WITHIN: (u32, u32) = (1920, 1080);
/// The round corners of the box it is shown in, within its border: gpui clips what is in it to a rectangle, not to them.
const CORNER: f32 = RADIUS_XL - 1.;

pub(super) struct VideoPane {
    remote: Arc<Remote>,
    size: u64,
    format: &'static Format,
    /// The Viewer's: what reads the video ends once it is set.
    stop: Arc<AtomicBool>,
    facts: Facts,
    playback: Shared,
    /// While it plays.
    output: Option<Output>,
    ticking: Option<Task<()>>,
    /// What reads it, but while it is at work ([`Work`]); none once it failed, until it is started again.
    reading: Option<Reading>,
    working: Option<Task<()>>,
    /// Where it is to be gone to, in seconds, until the picture there is read.
    go_to: Option<f64>,
    /// Counts the times it was gone somewhere: the pictures read after another place are not those that come next.
    gone: u64,
    shown: Option<Picture>,
    /// The next ones, read ahead.
    ready: VecDeque<Picture>,
    /// There are no more after them.
    ended: bool,
    /// Since when it waits for its pictures, or for its sound.
    waits: Option<Instant>,
    /// Why it cannot be read any more, and why it plays without its sound.
    failed: Option<SharedString>,
    mute: Option<Failed>,
    /// It is being dragged along.
    dragged: bool,
    /// The size its pictures are shown at, in the screen's pixels, and how many of them one of the window's is.
    within: Rc<Cell<(u32, u32)>>,
    scale: Rc<Cell<f32>>,
    full: Option<FullScreen>,
    /// When its button was last pressed.
    turned: Option<Instant>,
    /// When the mouse, or a key, last asked something of it.
    touched: Instant,
    drawn: Option<Look>,
    /// Where it is, or its volume, is being dragged along.
    held: Rc<Cell<bool>>,
    volume_held: Rc<Cell<bool>>,
}

/// It is shown over the whole screen, until this is dropped. [`keep_full`] has the window follow.
struct FullScreen(Rc<Cell<bool>>);

thread_local! {
    /// Whether the window is to be the whole screen, as long as [`keep_full`] has it follow: it still does as another
    /// video, or the same, takes it again.
    static WANTED: RefCell<Weak<Cell<bool>>> = const { RefCell::new(Weak::new()) };
}

/// Whether a video has the window be the whole screen, or it is on its way there or back.
pub(in crate::ui) fn has_window() -> bool {
    WANTED.with_borrow(|wanted| wanted.strong_count() > 0)
}

impl FullScreen {
    fn new(window: &Window, cx: &Context<Root>) -> Self {
        if let Some(wanted) = WANTED.with_borrow(Weak::upgrade) {
            wanted.set(true);
            return Self(wanted);
        }
        let wanted = Rc::new(Cell::new(true));
        WANTED.set(Rc::downgrade(&wanted));
        let already = window.is_fullscreen();
        if !already {
            window.toggle_fullscreen();
        }
        let size = (!already).then(|| window.viewport_size());
        let (followed, window) = (wanted.clone(), window.window_handle());
        cx.spawn(async move |root, cx| keep_full(followed, Way::new(already), size, window, root, cx).await)
            .detach();
        Self(wanted)
    }
}

impl Drop for FullScreen {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

/// Has `window` be the whole screen as long as that is `wanted`, and puts it back then, `size` large: none, where it was
/// the whole screen. Once the person puts it back, or has something else open over the Viewer, the video goes back in the
/// Viewer.
async fn keep_full(
    wanted: Rc<Cell<bool>>,
    mut way: Way,
    size: Option<Size<Pixels>>,
    window: AnyWindowHandle,
    root: WeakEntity<Root>,
    cx: &mut AsyncApp,
) {
    let mut left = MOVES;
    loop {
        cx.background_executor().timer(LOOK).await;
        root.update(cx, |root, cx| {
            if !root.viewer_shown(cx) {
                root.leave_viewed_full_screen(cx);
            }
        })
        .ok();
        let Ok((step, as_it_was)) = window.update(cx, |_, window, _| {
            let step = way.next(window.is_fullscreen(), wanted.get());
            if step == Step::Turn {
                window.toggle_fullscreen();
            }
            (step, size.is_none_or(|size| window.viewport_size() == size))
        }) else {
            return;
        };
        match step {
            Step::Wait | Step::Turn => left = MOVES,
            Step::PutBack => {
                root.update(cx, |root, cx| root.viewed_video_put_back(cx)).ok();
            }
            Step::End if as_it_was || left == 0 => break,
            // It may be as large as it was only after.
            Step::End => left -= 1,
        }
    }
    // What is behind the video is laid out in the window again.
    drop(wanted);
    root.update(cx, |_, cx| cx.notify()).ok();
}

/// How far the window is on its way to the whole screen, or back.
struct Way {
    /// It was the whole screen before the video was: it stays so, unless the person puts it back.
    already: bool,
    /// It moves for a while, as macOS has it: it is the whole screen from when it starts to go there until it is back, and
    /// takes no notice of what it is asked meanwhile.
    slow: bool,
    /// Whether it was asked last to be the whole screen, and how many times in a row it was; whether it has been as it was
    /// asked since, and how many looks ago that was.
    asked: bool,
    tries: usize,
    done: bool,
    looks: usize,
}

/// What is to be done about a window that is looked at.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Wait,
    /// It is asked to be the whole screen, or not to be any more.
    Turn,
    /// The person had the OS put it back.
    PutBack,
    End,
}

impl Way {
    fn new(already: bool) -> Self {
        Self {
            already,
            slow: cfg!(target_os = "macos"),
            asked: true,
            tries: 1,
            done: already,
            looks: 0,
        }
    }

    /// The window is the whole screen, or is not (`full`), and is `wanted` to be.
    fn next(&mut self, full: bool, wanted: bool) -> Step {
        self.looks = self.looks.saturating_add(1);
        if full == self.asked {
            self.done = true;
            return match (full, wanted) {
                (true, true) => Step::Wait,
                (false, false) => Step::End,
                (true, false) if self.already => Step::End,
                // It may still be on its way there.
                (true, false) if self.slow && self.looks < MOVES => Step::Wait,
                _ => self.turn(wanted),
            };
        }
        if self.done {
            if !wanted {
                return Step::End;
            }
            (self.already, self.asked) = (false, false);
            return Step::PutBack;
        }
        if wanted == self.asked {
            if self.slow && self.looks >= MOVES && self.tries < TRIES {
                return self.turn(wanted);
            }
        } else if wanted && self.looks >= 2 * MOVES {
            // It took no notice of being asked to go back, which is not wanted any more.
            (self.asked, self.done) = (true, true);
        }
        if !wanted && self.looks >= LOOKS {
            // It does not go where it was asked to.
            return Step::End;
        }
        Step::Wait
    }

    fn turn(&mut self, to: bool) -> Step {
        self.tries = if to == self.asked { self.tries + 1 } else { 1 };
        (self.asked, self.done, self.looks) = (to, false, 0);
        Step::Turn
    }
}

/// What of it changes on the screen as it goes on.
#[derive(PartialEq)]
struct Look {
    picture: Option<ImageId>,
    /// Where it is, in tenths of a second.
    at: u64,
    playing: bool,
    slow: bool,
    still: bool,
    failed: bool,
    mute: bool,
    /// The picture comes to the corners of the box it is shown in, or nearly.
    corners: bool,
}

/// What its process is asked for.
enum Work {
    At(f64),
    Next,
    Sound(u64),
}

/// What came of [`Work`].
enum Done {
    At(Option<Picture>),
    Next(Option<Picture>),
    Sound(u64, Vec<i16>),
}

/// What is to start the process that reads a video, off the window's thread.
struct Opening {
    by: By,
    source: Source,
    stop: Arc<AtomicBool>,
}

impl Opening {
    /// The video `remote` of `size` bytes, by `format`, read until `stop` is set.
    fn new(remote: Arc<Remote>, size: u64, format: &'static Format, stop: Arc<AtomicBool>) -> Self {
        Self {
            by: By::of(format, size),
            source: Source::new(remote.parts(), size, stop.clone()),
            stop,
        }
    }

    fn start(self) -> Result<(Reading, Facts), Why> {
        Reading::start(self.by, self.source, self.stop)
    }

    /// What is told of the video, and its first picture, made for the box `within`.
    fn first(self, within: (u32, u32)) -> Result<Opened, Why> {
        let (mut reading, facts) = self.start()?;
        let first = reading.picture(Some(0.), 0., within)?;
        Ok(Opened {
            reading,
            facts,
            first: first.ok_or(Failure::Crashed)?,
        })
    }
}

struct Opened {
    reading: Reading,
    facts: Facts,
    first: Picture,
}

impl Drop for VideoPane {
    fn drop(&mut self) {
        lock(&self.playback).pause();
    }
}

impl VideoPane {
    fn new(
        remote: Arc<Remote>,
        size: u64,
        format: &'static Format,
        stop: Arc<AtomicBool>,
        opened: Opened,
        cx: &App,
    ) -> Self {
        let Opened { reading, facts, first } = opened;
        let playback = match facts.rate {
            Some(rate) => Playback::in_parts(rate, (facts.length * f64::from(rate)).ceil() as u64, SOUND_PART),
            None => Playback::silent(facts.length),
        };
        Self {
            remote,
            size,
            format,
            stop,
            facts,
            playback: Arc::new(Mutex::new(playback)),
            output: None,
            ticking: None,
            reading: Some(reading),
            working: None,
            go_to: None,
            gone: 0,
            shown: Some(first),
            ready: VecDeque::new(),
            ended: false,
            waits: None,
            failed: None,
            mute: None,
            dragged: false,
            within: Rc::new(Cell::new(WITHIN)),
            scale: Rc::new(Cell::new(1.)),
            full: None,
            turned: None,
            touched: cx.background_executor().now(),
            drawn: None,
            held: Rc::default(),
            volume_held: Rc::default(),
        }
    }

    /// Whether it takes the whole screen, in place of the Viewer.
    pub(super) fn is_full(&self) -> bool {
        self.full.is_some()
    }

    fn play(&mut self) {
        let again = {
            let mut playback = lock(&self.playback);
            let at = playback.at();
            playback.play();
            playback.stands = !self.ended && self.ready.len() < START_WITH;
            at > 0. && playback.at() == 0.
        };
        if again {
            self.look_there();
        }
        self.failed = None;
        self.mute = None;
        self.output = Some(if self.facts.rate.is_some() {
            Output::open(self.playback.clone())
        } else {
            Output::silent(self.playback.clone())
        });
    }

    /// Goes to `seconds` from its start, or to its nearest end.
    fn seek(&mut self, seconds: f64) {
        lock(&self.playback).seek(seconds);
        self.look_there();
    }

    /// Has the picture where it was gone to read, and those after it.
    fn look_there(&mut self) {
        let mut playback = lock(&self.playback);
        // Until it is, also where the device asks for more before it is looked at.
        playback.stands = true;
        self.go_to = Some(playback.at());
        self.gone += 1;
        self.ready.clear();
        self.ended = false;
    }

    /// Has the picture it is paused at made again, where it was for less room than there is now: whether it was.
    fn look_closer(&mut self) -> bool {
        let coarse = (self.shown.as_ref()).is_some_and(|shown| shown.is_coarse(self.within.get()));
        let closer = coarse && self.go_to.is_none() && self.failed.is_none() && !lock(&self.playback).playing;
        if closer {
            self.look_there();
        }
        closer
    }

    /// Shows the picture there is to show at `now`, or has the sound wait for it: whether it looks another way.
    fn go_on(&mut self, now: Instant) -> bool {
        let mut playback = lock(&self.playback);
        // Only the device says that it failed: the pictures go on without it.
        if let Some(why) = playback.failed.take() {
            self.mute = Some(why);
            // From what was heard last: the device had yet to play the rest of what it was given.
            let at = playback.at();
            playback.seek(at);
            playback.playing = at < playback.length();
            drop(playback);
            self.output = Some(Output::silent(self.playback.clone()));
            playback = lock(&self.playback);
        }
        let at = playback.at();
        while (self.ready.front()).is_some_and(|next| next.at <= at + SAME) {
            self.shown = self.ready.pop_front();
        }
        let behind = (self.shown.as_ref()).is_none_or(|shown| shown.at + BEHIND < at);
        if self.go_to.is_some() || (self.ready.is_empty() && !self.ended && behind) {
            playback.stands = true;
        } else if self.ended || self.ready.len() >= START_WITH {
            playback.stands = false;
        }
        let playing = playback.playing;
        let waits = if playing {
            playback.stands || playback.waits()
        } else {
            self.go_to.is_some() && self.failed.is_none()
        };
        self.waits = waits.then(|| self.waits.unwrap_or(now));
        drop(playback);
        if !playing {
            self.output = None;
        }
        let look = Look {
            picture: self.shown.as_ref().map(|shown| shown.image.id),
            at: (at * 10.) as u64,
            playing,
            slow: self.waits.is_some_and(|since| now.duration_since(since) >= SLOW),
            still: playing && !self.held.get() && !self.volume_held.get() && now.duration_since(self.touched) >= STILL,
            failed: self.failed.is_some(),
            mute: self.mute.is_some(),
            corners: self.comes_to_corners(),
        };
        let changed = self.drawn.as_ref() != Some(&look);
        self.drawn = Some(look);
        changed
    }

    /// Whether its picture comes to the corners of the box it is shown in, or nearly.
    fn comes_to_corners(&self) -> bool {
        let Some(shown) = &self.shown else {
            return false;
        };
        let (across, down) = self.within.get();
        let [across, down] = [across, down].map(|side| side as f32);
        let size = shown.image.size(0);
        let [width, height] = [size.width.0, size.height.0].map(|side| side as f32);
        let times = (across / width).min(down / height);
        let beside = (across - width * times).max(down - height * times) / 2.;
        beside < CORNER * self.scale.get()
    }

    /// What its process is to do next, the most urgent first.
    fn work(&self) -> Option<Work> {
        if self.working.is_some() || self.failed.is_some() {
            return None;
        }
        if let Some(at) = self.go_to {
            return Some(Work::At(at));
        }
        let (playing, sound, here) = {
            let playback = lock(&self.playback);
            (playback.playing, playback.wanted(), playback.part())
        };
        let sound = sound.filter(|_| playing);
        if sound == Some(here) {
            return Some(Work::Sound(here));
        }
        let bytes: usize = self.ready.iter().map(|picture| picture.bytes).sum();
        let room = self.ready.len() < START_WITH || (self.ready.len() < AHEAD && bytes < AHEAD_BYTES);
        if !self.ended && room {
            return Some(Work::Next);
        }
        sound.map(Work::Sound)
    }

    /// Has its process do what is next, once it has done the last.
    fn start_work(&mut self, cx: &mut Context<Root>) {
        let Some(work) = self.work() else {
            return;
        };
        let reading = self.reading.take();
        // Not held on to: it is started again where it failed.
        let opening =
            (reading.is_none()).then(|| Opening::new(self.remote.clone(), self.size, self.format, self.stop.clone()));
        let late = lock(&self.playback).at();
        let (within, gone, stop) = (self.within.get(), self.gone, self.stop.clone());
        let done = cx.background_executor().spawn(async move {
            let mut reading = match (reading, opening) {
                (Some(reading), _) => reading,
                (None, Some(opening)) => opening.start()?.0,
                (None, None) => return Err(Why::from(Failure::Crashed)),
            };
            let done = match work {
                Work::At(at) => Done::At(reading.picture(Some(at), late, within)?),
                Work::Next => Done::Next(reading.picture(None, late, within)?),
                Work::Sound(part) => Done::Sound(part, reading.sound(part)?),
            };
            Ok((reading, done))
        });
        self.working = Some(cx.spawn(async move |this, cx| {
            let done = done.await.map_err(Why::going_on);
            this.update(cx, |this, cx| this.viewed_video_worked(&stop, gone, done, cx))
                .ok();
        }));
    }

    /// Keeps what its process did, asked for after it was gone somewhere `gone` times.
    fn keep(&mut self, gone: u64, done: Done) {
        match done {
            Done::At(picture) => {
                // Dragged along, it is shown on the way too.
                self.shown = picture.or(self.shown.take());
                self.waits = None;
                if gone == self.gone {
                    self.go_to = None;
                }
            }
            Done::Next(_) if gone != self.gone => {}
            Done::Next(Some(picture)) => self.ready.push_back(picture),
            Done::Next(None) => self.ended = true,
            Done::Sound(part, samples) => lock(&self.playback).keep(part, samples),
        }
    }

    /// It cannot be read, for now: where it is, it is read again once it is to play.
    fn fail(&mut self, why: String) {
        lock(&self.playback).pause();
        let at = lock(&self.playback).at();
        self.seek(at);
        self.failed = Some(why.into());
    }

    /// Has it take the whole screen, or puts it back in the Viewer.
    fn turn_full_screen(&mut self, window: &Window, cx: &Context<Root>) {
        self.full = match self.full.take() {
            Some(_) => None,
            None => Some(FullScreen::new(window, cx)),
        };
    }

    /// The keys come to its controls by `stops`.
    pub(super) fn render(&self, stops: &Stops, cx: &Context<Root>) -> AnyElement {
        let look = self.drawn.as_ref();
        let slow = look.is_some_and(|look| look.slow);
        let still = look.is_some_and(|look| look.still);
        let played = {
            let playback = lock(&self.playback);
            Played {
                playing: playback.playing,
                at: playback.at(),
                length: playback.length(),
                volume: playback.volume,
                speed: playback.speed,
                full: Some(self.is_full()),
                hidden: self.is_full() && still,
            }
        };
        let me = cx.weak_entity();
        let press: OnPress = Rc::new(move |press, window, cx| {
            me.update(cx, |this, cx| this.press_viewed_video(press, window, cx))
                .ok();
        });
        let mute = (self.mute.as_ref())
            .map(|why| i18n::text_with("viewer-video-silent", [("why", why.text().into())]).into())
            .or_else(|| self.facts.mute.as_ref().map(|why| why.text().into()));
        let under = div()
            .flex_none()
            .children(self.failed.clone().map(|why| said(why, true)))
            .children(mute.map(|why| said(why, false)))
            .child(div().px_4().pt_2().child(seeks(progress(&played), &self.held, &press)))
            .child(controls(&played, &self.volume_held, stops, &press, cx));
        let pictures = self.pictures(slow, &press, cx);
        let touched = || cx.listener(|this, _: &MouseMoveEvent, _, cx| this.viewed_video_touched(cx));
        let player = div().flex().flex_col().text_color(FOREGROUND());
        if self.is_full() {
            player
                .debug_selector(|| "file-viewer-full".into())
                .relative()
                .size_full()
                .map(|b| {
                    let pictures = watch_pointer(pictures).occlude().on_mouse_move(touched());
                    let under = watch_pointer(under)
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .occlude()
                        .on_mouse_move(touched())
                        .bg(SURFACE());
                    // Its controls lie over it, so that it stays as large as they go. Pressed, they are, and it is not.
                    // They go under it, where the keys still come to them.
                    if played.hidden {
                        b.child(under).child(pictures)
                    } else {
                        b.child(pictures)
                            .child(under.debug_selector(|| "file-viewer-full-controls".into()))
                    }
                })
                .into_any_element()
        } else {
            player
                .flex_1()
                .min_h_0()
                .child(pictures)
                .child(under)
                .into_any_element()
        }
    }

    /// The picture it is at, as large as there is room for it, on black: pressed, it plays and pauses.
    fn pictures(&self, slow: bool, press: &OnPress, cx: &Context<Root>) -> Stateful<Div> {
        let press = press.clone();
        let (within, scale) = (self.within.clone(), self.scale.clone());
        let me = cx.weak_entity();
        let corners = !self.is_full() && self.drawn.as_ref().is_some_and(|look| look.corners);
        div()
            .id("file-viewer-video")
            .debug_selector(|| "file-viewer-video".into())
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .bg(rgba(0x000000ff))
            .when(!self.is_full(), |b| b.rounded_t(px(CORNER)))
            .cursor_pointer()
            .on_click(move |_, window, cx| press(Press::PlayOrPause, window, cx))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let [width, height] = [bounds.size.width, bounds.size.height]
                            .map(|side| (f32::from(side) * window.scale_factor()).ceil() as u32);
                        let size = (width.max(1), height.max(1));
                        scale.set(window.scale_factor());
                        if within.replace(size) != size {
                            cx.defer(move |cx| {
                                me.update(cx, |this, cx| this.go_on_with_viewed_video(cx)).ok();
                            });
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .children(self.shown.as_ref().map(|shown| {
                img(shown.image.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain)
                    .when(corners, |picture| picture.rounded_t(px(CORNER)))
            }))
            .when(slow, |b| {
                b.child(
                    div()
                        .debug_selector(|| "file-viewer-video-waits".into())
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .px_3()
                                .py(px(6.))
                                .rounded_full()
                                .bg(rgba(0x000000b3))
                                .tw_text_xs()
                                .text_color(rgba(0xffffffff))
                                .child(SharedString::from(i18n::text("viewer-loading"))),
                        ),
                )
            })
    }
}

/// Why it does not play (`red`), or plays without its sound.
fn said(why: SharedString, red: bool) -> Div {
    let selector = format!("file-viewer-video-said {why}");
    div()
        .debug_selector(move || selector)
        .px_4()
        .pt_3()
        .tw_text_sm()
        .text_color(if red { rgb(RED_400) } else { MUTED_FG() })
        .child(why)
}

/// How far it is, of all of it.
fn progress(played: &Played) -> Stateful<Div> {
    let share = if played.length > 0. {
        (played.at / played.length).clamp(0., 1.) as f32
    } else {
        0.
    };
    div()
        .id("file-viewer-progress")
        .debug_selector(|| "file-viewer-progress".into())
        .relative()
        .w_full()
        .h(px(20.))
        .flex()
        .items_center()
        .child(
            div()
                .w_full()
                .h(px(4.))
                .rounded_full()
                .overflow_hidden()
                .bg(alpha(FOREGROUND(), 0x33))
                .child(div().h_full().w(relative(share)).bg(PRIMARY())),
        )
}

impl Root {
    /// Reads what is told of the video `remote` of `size` bytes and its first picture, and has the Viewer play it.
    pub(super) async fn open_viewed_video(
        this: WeakEntity<Self>,
        remote: Arc<Remote>,
        size: u64,
        format: &'static Format,
        stop: Arc<AtomicBool>,
        cx: &mut AsyncApp,
    ) {
        let opening = Opening::new(remote.clone(), size, format, stop.clone());
        let opened = (cx.background_executor())
            .spawn(async move { opening.first(WITHIN) })
            .await;
        this.update(cx, |this, cx| {
            let seen = this.viewer_shown(cx);
            let Some(viewer) = this.file_viewer_of(&stop) else {
                return;
            };
            viewer.stage = match opened {
                Ok(opened) => {
                    let mut pane = VideoPane::new(remote, size, format, stop, opened, cx);
                    // Under the settings, opened meanwhile, nothing could stop it.
                    if seen {
                        pane.play();
                        pane.ticking = Some(tick(cx));
                    }
                    Stage::Video(Box::new(pane))
                }
                Err(why) => Stage::Said(why.opening().into()),
            };
            this.go_on_with_viewed_video(cx);
            cx.notify();
        })
        .ok();
    }

    fn viewed_video(&mut self) -> Option<&mut VideoPane> {
        video_of(self.detail_mut()?.file_viewing.open.as_mut()?)
    }

    fn press_viewed_video(&mut self, press: Press, window: &Window, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_video() else {
            return;
        };
        let now = cx.background_executor().now();
        pane.touched = now;
        let (playing, at, length) = {
            let playback = lock(&pane.playback);
            (playback.playing, playback.at(), playback.length())
        };
        match press {
            Press::PlayOrPause if playing => lock(&pane.playback).pause(),
            Press::PlayOrPause => {
                pane.play();
                pane.ticking = Some(tick(cx));
            }
            Press::Seek(share) => {
                // One that could not be read is read again, once for all the way it is dragged.
                if !pane.dragged {
                    pane.failed = None;
                }
                pane.dragged = true;
                lock(&pane.playback).drag(share * length);
                pane.look_there();
                pane.ticking = Some(tick(cx));
            }
            Press::LetGo => {
                pane.dragged = false;
                lock(&pane.playback).let_go();
            }
            Press::Skip(by) => {
                pane.failed = None;
                pane.seek(at + by);
                pane.ticking = Some(tick(cx));
            }
            Press::Volume(volume) => lock(&pane.playback).volume = volume,
            Press::Speed(speed) => lock(&pane.playback).speed = speed,
            Press::FullScreen => {
                pane.turned = Some(now);
                pane.turn_full_screen(window, cx);
            }
        }
        self.go_on_with_viewed_video(cx);
        self.redraw_overlays(cx);
    }

    /// The mouse is pressed in the window, before anything takes it: the presses that go on from one on the button of the
    /// full screen, as the second of a double click, do nothing to what came where the button was ([`TWICE`]).
    pub(super) fn button_around_viewed_video(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let turned = self.viewed_video().and_then(|pane| pane.turned.as_mut());
        if let Some(turned) = turned.filter(|turned| now.duration_since(**turned) < TWICE) {
            *turned = now;
            cx.stop_propagation();
        }
    }

    /// A key goes down in the window, or is still kept down (`again`), before anything takes it: the controls of a video
    /// over the whole screen are shown again.
    pub(super) fn key_around_viewed_video(&mut self, key: &str, again: bool, cx: &mut Context<Self>) {
        if self.viewed_video().is_none() {
            return;
        }
        self.viewed_video_touched(cx);
        // Once it has put the video back in the Viewer, Esc would go on to close that.
        if again && key == "escape" {
            cx.stop_propagation();
        }
    }

    /// Space plays the video and pauses it, and ← and → take it back and on, whatever of the Viewer has the keys: whether
    /// `keystroke` was one of them. A button that has them takes Space itself.
    pub(in crate::ui) fn viewed_video_key(
        &mut self,
        keystroke: &Keystroke,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(press) = pressed_by(keystroke).filter(|_| self.viewed_video().is_some()) else {
            return false;
        };
        // Kept down, Space would play it and pause it by turns.
        if !(matches!(press, Press::PlayOrPause) && kept_down(cx)) {
            self.press_viewed_video(press, window, cx);
        }
        true
    }

    /// Goes on with the video, and draws it again where it changed: false once it neither plays nor waits for its picture.
    fn go_on_with_viewed_video(&mut self, cx: &mut Context<Self>) -> bool {
        let now = cx.background_executor().now();
        let Some(pane) = self.viewed_video() else {
            return false;
        };
        if pane.look_closer() {
            pane.ticking = Some(tick(cx));
        }
        let changed = pane.go_on(now);
        pane.start_work(cx);
        // As it was drawn: the device may have ended since, which is to be drawn too.
        let goes_on = pane.drawn.as_ref().is_some_and(|look| look.playing) || pane.waits.is_some();
        if changed {
            self.redraw_overlays(cx);
        }
        goes_on
    }

    fn viewed_video_worked(
        &mut self,
        stop: &Arc<AtomicBool>,
        gone: u64,
        done: Result<(Reading, Done), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.file_viewer_of(stop).and_then(video_of) else {
            return;
        };
        pane.working = None;
        match done {
            Ok((reading, done)) => {
                pane.reading = Some(reading);
                pane.keep(gone, done);
            }
            Err(why) => pane.fail(why),
        }
        self.go_on_with_viewed_video(cx);
    }

    /// The mouse moved over the video: its controls are shown again.
    fn viewed_video_touched(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(pane) = self.viewed_video() {
            pane.touched = now;
        }
        self.go_on_with_viewed_video(cx);
    }

    /// The person had the OS put the window back from the whole screen: the video goes back in the Viewer.
    fn viewed_video_put_back(&mut self, cx: &mut Context<Self>) {
        if let Some(pane) = self.viewed_video() {
            pane.full = None;
        }
        self.redraw_overlays(cx);
    }

    /// Puts the video back in the Viewer from the whole screen: whether it was over it.
    pub(in crate::ui) fn leave_viewed_full_screen(&mut self, cx: &mut Context<Self>) -> bool {
        let full = (self.viewed_video()).and_then(|pane| pane.full.take()).is_some();
        if full {
            self.redraw_overlays(cx);
        }
        full
    }
}

fn video_of(viewer: &mut FileViewer) -> Option<&mut VideoPane> {
    match &mut viewer.stage {
        Stage::Video(pane) => Some(pane.as_mut()),
        _ => None,
    }
}

/// Goes on with the video of the Viewer as long as it plays, or waits for its picture.
fn tick(cx: &mut Context<Root>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            if !this
                .update(cx, |this, cx| this.go_on_with_viewed_video(cx))
                .unwrap_or(false)
            {
                break;
            }
        }
    })
}
