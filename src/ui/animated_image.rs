// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The images of several frames (a GIF, a WebP that moves) played, of the trial feature animated-images
//! (4rtofl/Gasho.Epic#1271, Gasho Canary's): those Claude sent, in the conversation; and with buttons that stop them
//! and go a frame at a time, and their keys, in the viewers and the file panel.
//!
//! An image asks for the next frame as it is drawn, at that frame's time and not at each of the window's: one that is
//! not drawn, as it is out of sight, asks for none. In the conversation, which is not drawn again for them, its layer
//! draws the frames ([`super::anim`]). gpui does not tell how many times a file says to play it: it is played on.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::image_view;
use gpui::{
    AnyElement, App, Bounds, Canvas, Context, Corners, EntityId, ImageId, Img, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, Point, RenderImage, Rgba, SharedString, Task, Window, canvas, div, point, prelude::*, px,
    rgba, size,
};
use web_time::Instant;

use super::anim::{HoverColorsExt, Motion, Slots, motion_reduced};
use super::detail::{self, picture_bounds};
use super::focus_ring::{self, FocusRingExt, watch_pointer};
use super::icons::icon;
use super::tab_stops::{BUTTON_KEYS, KeyedExt, Stop, act};
use super::theme::{RADIUS_LG, TwText, alpha, rgb};
use super::{Detail, Root, tooltip};

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// What a button or a key does to the image.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Press {
    /// Plays it, or stops it at its frame.
    Toggle,
    /// Stops it and goes by so many frames, from an end round to the other.
    Step(isize),
}

#[derive(Default)]
struct State {
    /// The image played: another starts from its first frame.
    image: Option<ImageId>,
    frames: usize,
    frame: usize,
    /// Whether the user had it play. Until they did or stopped it, it plays unless the OS asks for less motion.
    asked: Option<bool>,
    /// When `frame` came, while it plays.
    since: Option<Instant>,
    /// Draws the view again as the next frame comes: when, and which view.
    wake: Option<(Instant, EntityId, Task<()>)>,
}

/// Where an image is among its frames, kept with what shows it.
#[derive(Clone, Default)]
pub(super) struct Playback(Rc<RefCell<State>>);

/// Those of the images in the conversation, by their paths.
#[derive(Default)]
pub(super) struct Playbacks(RefCell<HashMap<String, Playback>>);

impl Playbacks {
    pub(super) fn of(&self, path: &str) -> Playback {
        self.0.borrow_mut().entry(path.to_owned()).or_default().clone()
    }
}

/// How long `frame` is shown. One of 10ms or less is for 100ms, as browsers show it: many files say no time at all.
fn shown_for(image: &RenderImage, frame: usize) -> Duration {
    let delay = Duration::from(image.delay(frame));
    if delay <= Duration::from_millis(10) {
        Duration::from_millis(100)
    } else {
        delay
    }
}

impl Playback {
    /// The frame of `image` to show at `now`.
    fn advance(&self, image: &RenderImage, now: Instant, reduced: bool) -> usize {
        let mut state = self.0.borrow_mut();
        let state = &mut *state;
        let frames = image.frame_count();
        if state.image != Some(image.id) {
            *state = State {
                image: Some(image.id),
                frames,
                ..State::default()
            };
        }
        if frames < 2 || !state.asked.unwrap_or(!reduced) {
            state.since = None;
            state.wake = None;
            return state.frame;
        }
        let since = *state.since.get_or_insert(now);
        // Not drawn for long, it is where it would have come to.
        let round: Duration = (0..frames).map(|frame| shown_for(image, frame)).sum();
        let mut passed =
            Duration::from_nanos((now.saturating_duration_since(since).as_nanos() % round.as_nanos()) as u64);
        while passed >= shown_for(image, state.frame) {
            passed -= shown_for(image, state.frame);
            state.frame = (state.frame + 1) % frames;
        }
        state.since = Some(now - passed);
        state.frame
    }

    /// Has the view that paints `image` in `bounds` drawn again as its next frame comes. Out of sight, it asks for none.
    fn ask_for_next(&self, image: &RenderImage, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        if !bounds.intersects(&window.content_mask().bounds) {
            return;
        }
        let mut state = self.0.borrow_mut();
        let Some(due) = state.since.map(|since| since + shown_for(image, state.frame)) else {
            return;
        };
        let view = window.current_view();
        if (state.wake.as_ref()).is_none_or(|(at, of, _)| (*at, *of) != (due, view)) {
            let wake = window.spawn(cx, async move |cx| {
                // A timer can fire early, and the frame would not have come.
                loop {
                    let wait = due.saturating_duration_since(cx.background_executor().now());
                    if wait.is_zero() {
                        break;
                    }
                    cx.background_executor().timer(wait).await;
                }
                cx.update(|_, cx| cx.notify(view)).ok();
            });
            state.wake = Some((due, view, wake));
        }
    }

    /// The frame of `image` it is at, as [`controls`] says it: found once for both.
    fn at(&self, image: &RenderImage) -> usize {
        let state = self.0.borrow();
        if state.image == Some(image.id) { state.frame } else { 0 }
    }

    fn plays(&self, reduced: bool) -> bool {
        self.0.borrow().asked.unwrap_or(!reduced)
    }

    /// Whether a button goes over it in the conversation: once it was pressed, whatever the OS asks for since.
    fn has_button(&self, cx: &App) -> bool {
        motion_reduced(cx) || self.0.borrow().asked.is_some()
    }

    /// Whether it is of an image of several frames.
    fn moves(&self) -> bool {
        self.0.borrow().frames > 1
    }

    fn press(&self, press: Press, cx: &App) {
        let play = press == Press::Toggle && !self.plays(motion_reduced(cx));
        let mut state = self.0.borrow_mut();
        state.asked = Some(play);
        state.since = play.then(|| cx.background_executor().now());
        state.wake = None;
        if let Press::Step(by) = press {
            state.frame = (state.frame as isize + by).rem_euclid(state.frames.max(1) as isize) as usize;
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    fn frame(&self) -> usize {
        self.0.borrow().frame
    }
}

/// `still`, the `img` of `image`, with the frame `playback` is at, which [`controls`] are drawn under.
pub(super) fn played(playback: &Playback, image: &Arc<RenderImage>, mut still: Img) -> AnyElement {
    if image.frame_count() < 2 {
        return still.into_any_element();
    }
    let (playback, asking) = (playback.clone(), playback.clone());
    let (of, image) = (image.clone(), image.clone());
    let mut frames: Canvas<usize> = canvas(
        move |_, _, _| playback.at(&of),
        move |bounds, frame, window, cx| {
            asking.ask_for_next(&image, bounds, window, cx);
            window
                .paint_image(bounds, bounds, Corners::default(), image, frame, false)
                .ok();
        },
    );
    *frames.style() = still.style().clone();
    frames.into_any_element()
}

/// How large the button over an image in the conversation is, and how far from the image's edges.
const BUTTON: f32 = 32.;
const BUTTON_GAP: f32 = 8.;

/// Where the button goes: in the corner of the `picture`, or beside one it would hide.
fn button_at(picture: Bounds<Pixels>, slot: Bounds<Pixels>) -> Point<Pixels> {
    let (button, gap) = (px(BUTTON), px(BUTTON_GAP));
    let small = picture.size.width.min(picture.size.height) < button * 2.;
    if small && picture.right() + gap + button <= slot.right() {
        let middle = picture.center().y - button / 2.;
        return point(picture.right() + gap, middle);
    }
    point(picture.right() - gap - button, picture.bottom() - gap - button)
}

/// An image Claude sent played in its slot of the conversation, over the slot's ground; none of one frame, which the
/// slot shows itself. Where the OS asks for less motion, it stands still until the button over it is pressed: the button
/// stays then, whatever the OS asks for since. The keys come to the button in the conversation, which its layer is not in.
pub(super) fn sent(
    detail: &Detail,
    id: &str,
    path: &str,
    image: &Arc<RenderImage>,
    cell: bool,
    layer: Option<&Slots>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if image.frame_count() < 2 {
        return None;
    }
    let natural = image.size(0);
    let natural = image_view::Size {
        width: natural.width.0 as f32,
        height: natural.height.0 as f32,
    };
    let playback = detail.playbacks.of(path);
    let image = image.clone();
    let key = SharedString::from(format!("play-{id}"));
    let stop = detail.stops.stop(key.clone(), cx);
    let pressed = playback.clone();
    let toggle: Toggle = Rc::new(act(cx, move |_, _, cx| {
        pressed.press(Press::Toggle, cx);
        cx.notify();
    }));
    // The terminal lets go of the keys, and the conversation of what was picked of it.
    let over = Rc::new(cx.listener(Root::press_over_conversation));
    let by_key = playback.has_button(cx).then(|| {
        let toggle = toggle.clone();
        stop.holder(BUTTON_KEYS, move |window, cx| toggle(window, cx))
    });
    let part = Motion::timing_itself(key.clone(), move |_| {
        let (key, stop, over, toggle) = (key.clone(), stop.clone(), over.clone(), toggle.clone());
        let (playback, asking) = (playback.clone(), playback.clone());
        let (of, image) = (image.clone(), image.clone());
        canvas(
            move |slot, window, cx| {
                let picture = picture_bounds(natural, slot, cell);
                let reduced = motion_reduced(cx);
                // First: another image sent under the same path is not asked to play, as the one before it was.
                let frame = playback.advance(&of, cx.background_executor().now(), reduced);
                let mut button =
                    (playback.has_button(cx)).then(|| play_button(key, playback.plays(reduced), &stop, over, toggle));
                if let Some(button) = &mut button {
                    button.layout_as_root(size(px(BUTTON), px(BUTTON)).into(), window, cx);
                    button.prepaint_at(button_at(picture, slot), window, cx);
                }
                (frame, picture, button)
            },
            move |_, (frame, picture, button), window, cx| {
                asking.ask_for_next(&image, picture, window, cx);
                // Within its border, as the slot shows an image of one frame.
                let inner = picture.inset(px(1.));
                window
                    .paint_image(inner, inner, Corners::all(px(RADIUS_LG - 1.)), image, frame, false)
                    .ok();
                if let Some(mut button) = button {
                    button.paint(window, cx);
                }
            },
        )
        .size_full()
        .into_any_element()
    });
    let part = div()
        .absolute()
        .inset_0()
        .child(detail::place(part, layer))
        .children(by_key);
    Some(part.into_any_element())
}

/// What the button over an image in the conversation does, pressed or by the keys.
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// The icon and the name of the button that plays an image, or stops it while it `plays`. The icon is of the button's
/// id: pressed, it is another button, and the name it had before does not come up over it.
fn toggle_face(plays: bool) -> (&'static str, SharedString) {
    if plays {
        ("pause", i18n::text("viewer-frames-stop").into())
    } else {
        ("play", i18n::text("viewer-frames-play").into())
    }
}

/// The button over an image that `plays` or not, ringed while the keys are at `stop`, which they press it by. `over`
/// stops a press on it ([`Root::press_over_conversation`]).
fn play_button(
    id: SharedString,
    plays: bool,
    stop: &Stop,
    over: Rc<impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>,
    toggle: Toggle,
) -> AnyElement {
    let (name, title) = toggle_face(plays);
    div()
        .id(SharedString::from(format!("{id}-{name}")))
        .debug_selector(move || format!("sent-{name}"))
        .tooltip(tooltip::text(title))
        .size(px(BUTTON))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgba(0x00000099))
        .cursor_pointer()
        // The image under it opens where it is pressed. It does not keep the mouse from what is under it, among which
        // gpui counts the message box, drawn over the conversation: it would be pressed through the box.
        .on_mouse_down(MouseButton::Left, move |event, window, cx| over(event, window, cx))
        .hover_now(|b| b.bg(rgba(0x000000cc)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            toggle(window, cx);
        })
        .child(icon(name, 16., rgb(0xffffff)))
        .focus_ring(Some(&stop.focus))
        .into_any_element()
}

/// The buttons under an image of several frames, in `color`: the frame before, play or stop, the frame after; and which
/// of its frames it is at, as 「3 / 24」. The keys come to each at the `stop` of its id, and it is then ringed in `ring`.
/// `on_viewer`: they are drawn on the Viewer, as those of an image opened from an archive ([`tooltip::said`]).
pub(super) fn controls(
    playback: &Playback,
    image: &Arc<RenderImage>,
    color: Rgba,
    ring: Rgba,
    on_viewer: bool,
    stop: impl Fn(&'static str) -> Stop,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let reduced = motion_reduced(cx);
    let frame = playback.advance(image, cx.background_executor().now(), reduced);
    let frames = image.frame_count();
    if frames < 2 {
        return None;
    }
    let button = |id: &'static str, (name, title): (&'static str, SharedString), press: Press| {
        let playback = playback.clone();
        let act = Rc::new(act(cx, move |_, _, cx| {
            playback.press(press, cx);
            cx.notify();
        }));
        let by_key = act.clone();
        // An image open over the window keeps what is pressed there from the window.
        watch_pointer(div())
            .id(SharedString::from(format!("{id}-{name}")))
            .debug_selector(move || id.into())
            .tooltip(tooltip::said(title, on_viewer))
            .size(px(36.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover_now(move |b| b.bg(alpha(color, 0x1a)))
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                act(window, cx);
            })
            .child(icon(name, 18., alpha(color, 0xd9)))
            .keyed(&stop(id), move |window, cx| by_key(window, cx))
            .ring_color(ring)
    };
    let said = format!("{} / {frames}", frame + 1);
    let selector = format!("frame {said}");
    let row = div()
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .child(button(
            "frame-previous",
            ("step-back", i18n::text("viewer-frame-previous").into()),
            Press::Step(-1),
        ))
        .child(button(
            "frame-toggle",
            toggle_face(playback.plays(reduced)),
            Press::Toggle,
        ))
        .child(button(
            "frame-next",
            ("step-forward", i18n::text("viewer-frame-next").into()),
            Press::Step(1),
        ))
        // As wide as the last frame's, for the buttons to keep their places.
        .child(
            div()
                .debug_selector(move || selector)
                .relative()
                .pl_1()
                .whitespace_nowrap()
                .tw_text_sm()
                .tabular_nums()
                .text_color(alpha(color, 0xb3))
                .child(div().invisible().child(format!("{frames} / {frames}")))
                .child(div().absolute().top_0().right_0().child(said)),
        );
    Some(row.into_any_element())
}

/// `draw`'s part of the conversation, which lies over its page: drawn by the layer after the images it plays there,
/// which would cover the part.
pub(super) fn over_the_images(
    draw: impl Fn() -> AnyElement + 'static,
    layer: Option<&Slots>,
    cx: &Context<Root>,
) -> AnyElement {
    match layer.filter(|layer| layer.any_timing_itself()) {
        Some(layer) => {
            let over = Rc::new(cx.listener(Root::press_over_conversation));
            let draw = move |_| {
                let over = over.clone();
                div()
                    // The layer gives it the width it was laid out in, rounded.
                    .flex_none()
                    .whitespace_nowrap()
                    // Pressed, it does not open the image under it. It keeps the mouse from nothing else, as
                    // [`play_button`] does not.
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| over(event, window, cx))
                    .child(draw())
                    .into_any_element()
            };
            Motion::timing_itself("over-the-images", draw)
                .over(layer)
                .into_any_element()
        }
        None => draw(),
    }
}

impl Root {
    /// The keys of the image shown over the window, or of the one with the focus in the file panel: Space plays or
    /// stops it, 「,」 and 「.」 go to the frame before and after. They are taken before the part with the focus: under the
    /// viewer, that is the picture pressed in the conversation, which Space would open again. Space is a button's, once
    /// Tab came to it: the first of the viewer's has the focus as it opens.
    pub(super) fn frame_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let press = match key.key.as_str() {
            "space" => Press::Toggle,
            "," => Press::Step(-1),
            "." => Press::Step(1),
            _ => return,
        };
        if key.modifiers.modified()
            || self.keys_owned(cx)
            || self.terminal_focused(window, cx)
            || self.composing_in_focus(window, cx)
        {
            return;
        }
        let viewed = self.detail_ref().and_then(|detail| {
            let viewer = detail.viewer.as_ref().map(|viewer| &viewer.playback);
            let playback = viewer.or(detail.attached.as_ref().map(|viewer| &viewer.playback))?;
            // 「保存」 is a link, which Space does not press.
            let at_button = (detail.viewer_stops.focused_id(window)).is_some_and(|id| &*id != "save");
            Some((playback.clone(), at_button && focus_ring::tabbed_to_focus(window, cx)))
        });
        let (playback, at_button) = match viewed {
            Some(viewed) => viewed,
            None if self.panel_image_focused(window, cx) => {
                let files = &self.dock.read(cx).files;
                (files.playback.clone(), files.stops.focused(window))
            }
            None => return,
        };
        if !playback.moves() || (press == Press::Toggle && at_button) {
            return;
        }
        // Held down, Space does not play and stop it in turn.
        let held = self.key_held_on(event, cx);
        if press != Press::Toggle || !held {
            playback.press(press, cx);
            cx.notify();
        }
        cx.stop_propagation();
    }
}
