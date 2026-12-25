// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A sound in the Viewer: its waveform, which takes it where it is pressed, over the controls of what is played
//! (`player_controls.rs`). It is played (`output.rs`) from the parts of the file (`audio.rs`) near where it is, each read
//! by a process of its own as the first one was with the file.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, Context, FocusHandle, Keystroke, SharedString, Task, Window, canvas, div, fill, point,
    prelude::*, px, size,
};

use super::super::Root;
use super::super::tab_stops::Stops;
use super::super::theme::{FOREGROUND, MUTED_FG, RED_400, TwText, alpha, rgb};
use super::Stage;
use super::formats::{Contents, Format};
use super::output::Output;
use super::playback::{Playback, Shared, lock};
use super::player_controls::{OnPress, Played, Press, controls, keys, seeks, skips};
use super::reader::{self, Failure};

/// How often, while it plays, it is shown where it is and looked at whether the next part is to be read.
pub(super) const TICK: Duration = Duration::from_millis(50);
/// How wide a bar of the waveform is, and how far from the next.
const BAR: f32 = 2.;
const BAR_STEP: f32 = 3.;
/// How long it is silent while its next part is read before that is told.
const WAITED: Duration = Duration::from_millis(500);
/// How long after a key took it elsewhere the part it is in is read: longer than until the next one of a key held down.
const LET_GO: Duration = Duration::from_millis(150);

pub(super) struct SoundPane {
    format: &'static Format,
    /// The file, to read its parts from.
    bytes: Arc<Vec<u8>>,
    /// How loud it is all along, of 255.
    peaks: Rc<[u8]>,
    playback: Shared,
    /// While it plays.
    output: Option<Output>,
    ticking: Option<Task<()>>,
    reading: Option<Reading>,
    /// When a key took it elsewhere, since it plays.
    skipped: Option<Instant>,
    /// Since when it has waited for its next part.
    waits_since: Option<Instant>,
    /// Why it does not play.
    said: Option<SharedString>,
    focus: FocusHandle,
    /// The keys have not come to it yet since it opened.
    opened: bool,
    /// Its waveform, or its volume, is being dragged along.
    held: Rc<Cell<bool>>,
    volume_held: Rc<Cell<bool>>,
}

/// What reads a part, which stops as this is dropped.
struct Reading {
    part: u64,
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for SoundPane {
    fn drop(&mut self) {
        lock(&self.playback).pause();
    }
}

impl SoundPane {
    /// The sound of the file `bytes`, read by `format`: `frames` in all, `rate` a second, as loud as `peaks` tell.
    pub(super) fn new(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        rate: u32,
        frames: u64,
        peaks: Vec<u8>,
        cx: &App,
    ) -> Self {
        Self {
            format,
            bytes,
            peaks: peaks.into(),
            playback: Arc::new(Mutex::new(Playback::new(rate, frames))),
            output: None,
            ticking: None,
            reading: None,
            skipped: None,
            waits_since: None,
            said: None,
            focus: cx.focus_handle(),
            opened: true,
            held: Rc::default(),
            volume_held: Rc::default(),
        }
    }

    /// Whether it has the keys, once it is pressed.
    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// The keys come to its controls by `stops`.
    pub(super) fn render(&self, stops: &Stops, cx: &Context<Root>) -> impl IntoElement + use<> {
        let played = {
            let playback = lock(&self.playback);
            Played {
                playing: playback.playing,
                at: playback.at(),
                length: playback.length(),
                volume: playback.volume,
                speed: playback.speed,
                full: None,
                hidden: false,
            }
        };
        let now = cx.background_executor().now();
        let waited = self.waits_since.is_some_and(|since| now - since >= WAITED);
        let me = cx.weak_entity();
        let press: OnPress = Rc::new(move |press, _, cx| {
            me.update(cx, |this, cx| this.press_viewed_sound(press, cx)).ok();
        });
        let share = if played.length > 0. {
            (played.at / played.length) as f32
        } else {
            0.
        };
        let wave = div()
            .id("file-viewer-wave")
            .debug_selector(|| "file-viewer-wave".into())
            .relative()
            .size_full()
            .child(waveform(self.peaks.clone(), share));
        div()
            .id("file-viewer-sound")
            .track_focus(&self.focus)
            .on_key_down(keys(&press))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .px_4()
                    .py_6()
                    .child(seeks(wave, &self.held, &press))
                    // In the room under the waveform, which stays as high.
                    .when(waited, |b| {
                        b.child(
                            div()
                                .absolute()
                                .left_4()
                                .bottom_1()
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child("読み込み中…"),
                        )
                    }),
            )
            .children(self.said.clone().map(said))
            .child(controls(&played, &self.volume_held, stops, &press, cx))
    }
}

/// Why it does not play.
fn said(why: SharedString) -> AnyElement {
    let said = format!("再生できません。{why}");
    let selector = format!("file-viewer-sound-said {said}");
    div()
        .debug_selector(move || selector)
        .flex_none()
        .px_4()
        .pb_3()
        .tw_text_sm()
        .text_color(rgb(RED_400))
        .child(said)
        .into_any_element()
}

/// The bars of `peaks` side by side, the `played` share of them lit.
fn waveform(peaks: Rc<[u8]>, played: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let bars = (f32::from(bounds.size.width) / BAR_STEP) as usize;
            let height = f32::from(bounds.size.height);
            let (lit, unlit) = (FOREGROUND(), alpha(FOREGROUND(), 0x4d));
            for bar in 0..bars {
                let from = bar * peaks.len() / bars;
                let until = ((bar + 1) * peaks.len() / bars).max(from + 1);
                let loudest = peaks.get(from..until).and_then(|peaks| peaks.iter().max());
                let tall = (f32::from(loudest.copied().unwrap_or(0)) / 255. * height).max(BAR);
                let origin = bounds.origin + point(px(bar as f32 * BAR_STEP), px((height - tall) / 2.));
                let color = if (bar as f32) < played * bars as f32 {
                    lit
                } else {
                    unlit
                };
                window.paint_quad(fill(Bounds::new(origin, size(px(BAR), px(tall))), color));
            }
        },
    )
    .size_full()
}

impl Root {
    /// Gives the keys to what plays the sound, or the video, as it opens: the Viewer opened with them on what closes it,
    /// which Space would press. They stay where the keys themselves have taken them, which is shown.
    pub(in crate::ui) fn sync_viewed_sound_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let opened = match detail.file_viewing.open.as_mut().map(|viewer| &mut viewer.stage) {
            Some(Stage::Sound(pane)) => &mut pane.opened,
            Some(Stage::Video(pane)) => &mut pane.opened,
            _ => return,
        };
        if *opened && let Some(focused) = detail.viewer_stops.focused_id(window) {
            *opened = false;
            if focused == "close" && !window.last_input_was_keyboard() {
                window.focus(&detail.viewer_stops.get("play", cx), cx);
            }
        }
    }

    /// ← and → take the sound back and on, whatever of the Viewer has the keys: whether `keystroke` was one of them.
    pub(in crate::ui) fn viewed_sound_key(&mut self, keystroke: &Keystroke, cx: &mut Context<Self>) -> bool {
        let Some(press) = skips(keystroke).filter(|_| self.viewed_sound().is_some()) else {
            return false;
        };
        self.press_viewed_sound(press, cx);
        true
    }

    fn press_viewed_sound(&mut self, press: Press, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_sound() else {
            return;
        };
        if matches!(press, Press::Skip(_)) {
            pane.skipped = Some(cx.background_executor().now());
        }
        let mut playback = lock(&pane.playback);
        let plays = matches!(press, Press::PlayOrPause) && !playback.playing;
        match press {
            Press::PlayOrPause if plays => playback.play(),
            Press::PlayOrPause => playback.pause(),
            Press::Seek(share) => {
                let to = share * playback.length();
                playback.drag(to);
            }
            Press::LetGo => playback.let_go(),
            Press::Skip(by) => {
                let to = playback.at() + by;
                playback.seek(to);
            }
            Press::Volume(volume) => playback.volume = volume,
            Press::Speed(speed) => playback.speed = speed,
            Press::FullScreen => {}
        }
        drop(playback);
        if plays {
            pane.said = None;
            pane.skipped = None;
            pane.output = Some(Output::open(pane.playback.clone()));
            pane.ticking = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    if !this
                        .update(cx, |this, cx| this.go_on_with_viewed_sound(cx))
                        .unwrap_or(false)
                    {
                        break;
                    }
                }
            }));
        }
        self.go_on_with_viewed_sound(cx);
    }

    /// Shows where the sound is, and reads the part it needs next while it plays: false once it does not.
    fn go_on_with_viewed_sound(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(pane) = self.viewed_sound() else {
            return false;
        };
        let (playing, failed, wanted, waits) = {
            let mut playback = lock(&pane.playback);
            let failed = playback.failed.take();
            (playback.playing, failed, playback.wanted(), playback.waits())
        };
        let now = cx.background_executor().now();
        pane.waits_since = waits.then(|| pane.waits_since.unwrap_or(now));
        if let Some(why) = failed {
            pane.said = Some(why.into());
        }
        if !playing {
            pane.output = None;
            pane.reading = None;
        } else if let Some(part) = wanted
            // Taken along by a key held down, it is not read at each place it passes.
            && pane.skipped.is_none_or(|at| now - at >= LET_GO)
            && pane.reading.as_ref().is_none_or(|reading| reading.part != part)
        {
            pane.read(part, cx);
        }
        self.redraw_overlays(cx);
        playing
    }

    fn viewed_sound_read(&mut self, stop: &Arc<AtomicBool>, read: Result<Contents, Failure>, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_sound() else {
            return;
        };
        let Some(reading) = (pane.reading).take_if(|reading| Arc::ptr_eq(&reading.stop, stop)) else {
            return;
        };
        let mut playback = lock(&pane.playback);
        match read {
            Ok(Contents::Samples(samples)) => playback.keep(reading.part, samples),
            Ok(Contents::Refused(why)) => playback.fail(why),
            Ok(_) => playback.fail(super::NOT_SHOWN.into()),
            // What the failure says is of a file that could not be opened.
            Err(Failure::TimedOut) => playback.fail("30 秒たっても音を読み終わらないので、止めました。".into()),
            Err(_) => playback.fail("音を読み取る処理が、途中で止まりました。".into()),
        }
        drop(playback);
        self.go_on_with_viewed_sound(cx);
    }
}

impl SoundPane {
    /// Reads the part `part`, in place of the one being read.
    fn read(&mut self, part: u64, cx: &mut Context<Root>) {
        let stop = Arc::new(AtomicBool::new(false));
        // The part 0 of the file is how long the sound is (`audio.rs`).
        let command = reader::command(self.format, part as usize + 1);
        let (bytes, stopped, reading) = (self.bytes.clone(), stop.clone(), stop.clone());
        let read =
            (cx.background_executor()).spawn(async move { reader::read(command, bytes, reader::WITHIN, &stopped) });
        let task = cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| this.viewed_sound_read(&reading, read, cx))
                .ok();
        });
        self.reading = Some(Reading {
            part,
            stop,
            _task: task,
        });
    }
}
