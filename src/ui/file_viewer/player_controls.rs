// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The controls of what is played in the Viewer, whatever it is: the button that plays and pauses it, where it is, how
//! loud and how fast it is, and what takes it elsewhere as it is pressed. They are given what it is at, and tell what is
//! pressed.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Div, HitboxBehavior, KeyDownEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, SharedString, Stateful, Window, canvas, div, prelude::*, px,
};

use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::range::{THUMB, range};
use super::super::tab_stops::{KeyedExt, Stops};
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, SURFACE_RAISED, TwText, border,
};
use super::super::tooltip;

const SPEEDS: [f64; 6] = [0.5, 0.75, 1., 1.25, 1.5, 2.];
/// How far ← and → take it, in seconds.
const SKIP: f64 = 5.;

pub(super) enum Press {
    PlayOrPause,
    /// To this share of its length, of 1, as it is pressed or dragged there: until it is let go.
    Seek(f64),
    LetGo,
    /// By so many seconds, back when negative.
    Skip(f64),
    /// Of 100.
    Volume(u16),
    Speed(f64),
    /// Over the whole screen, or back from it.
    FullScreen,
}

pub(super) type OnPress = Rc<dyn Fn(Press, &mut Window, &mut App)>;

/// What is played, as it is shown: where it is and its length are in seconds.
pub(super) struct Played {
    pub(super) playing: bool,
    pub(super) at: f64,
    pub(super) length: f64,
    pub(super) volume: u16,
    pub(super) speed: f64,
    /// Whether it is over the whole screen; none of what is not shown there.
    pub(super) full: Option<bool>,
    /// Its controls are out of sight, under what is played: they say nothing of themselves.
    pub(super) hidden: bool,
}

/// 「1:05」, and 「1:02:05」 from an hour on.
pub(super) fn clock(seconds: f64) -> String {
    let seconds = seconds as u64;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Where what is played is, and how long it is: one of less than a second in tenths of it, of which it has one at least.
fn time(at: f64, length: f64) -> String {
    let told = |seconds: f64| {
        if length < 1. {
            let least = u64::from(seconds >= length);
            format!("0:00.{}", ((seconds * 10.) as u64).max(least))
        } else {
            clock(seconds)
        }
    };
    format!("{} / {}", told(at), told(length))
}

/// The row of the controls, each of which the keys come to by `stops`. A press of the mouse on a button leaves the keys
/// to what is played ([`keys`]). `volume_held` keeps, between two frames, that the volume is being dragged along.
pub(super) fn controls(
    played: &Played,
    volume_held: &Rc<Cell<bool>>,
    stops: &Stops,
    press: &OnPress,
    cx: &App,
) -> impl IntoElement + use<> {
    let (name, tip) = if played.playing {
        ("pause", "一時停止")
    } else {
        ("play", "再生")
    };
    let time = time(played.at, played.length);
    let selector = format!("player-time {time}");
    let (play, play_by_key, volume, volume_dragged) = (press.clone(), press.clone(), press.clone(), press.clone());
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_2()
        .px_4()
        .py_3()
        .border_t_1()
        .border_color(border())
        .tw_text_xs()
        .tabular_nums()
        .child(
            div()
                .id("player-play")
                .debug_selector(|| "player-play".into())
                .when(!played.hidden, |b| b.tooltip(tooltip::text_on_viewer(tip)))
                .size(px(36.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(PRIMARY())
                .cursor_pointer()
                .child(icon(name, 16., PRIMARY_FG()))
                .on_click(move |_, window, cx| play(Press::PlayOrPause, window, cx))
                .keyed(&stops.stop("play", cx), move |window, cx| {
                    play_by_key(Press::PlayOrPause, window, cx)
                }),
        )
        .child(div().debug_selector(move || selector).child(time))
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap_2()
                .child(icon("volume-2", 16., MUTED_FG()))
                .child(
                    div()
                        .relative()
                        .w(px(120.))
                        .flex()
                        .child(range(
                            "player-volume",
                            &stops.get("volume", cx),
                            played.volume,
                            0,
                            100,
                            Rc::new(move |to, window, cx| volume(Press::Volume(to), window, cx)),
                        ))
                        .child(dragged(
                            volume_held,
                            move |x, bounds, window, cx| {
                                let along = share(x - px(THUMB / 2.), bounds.left(), bounds.size.width - px(THUMB));
                                volume_dragged(Press::Volume((along * 100.).round() as u16), window, cx);
                            },
                            |_, _| {},
                        )),
                ),
        )
        .child(speeds(played.speed, stops, press, cx))
        .children((played.full).map(|full| full_screen(full, played.hidden, stops, press, cx)))
}

/// The button that has it take the whole screen, or puts it back.
fn full_screen(full: bool, hidden: bool, stops: &Stops, press: &OnPress, cx: &App) -> impl IntoElement + use<> {
    let (name, tip) = if full {
        ("minimize", "全画面をやめる")
    } else {
        ("maximize", "全画面")
    };
    let (press, by_key) = (press.clone(), press.clone());
    div()
        .id("player-full-screen")
        .debug_selector(|| "player-full-screen".into())
        .when(!hidden, |b| b.tooltip(tooltip::text_on_viewer(tip)))
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .hover_now(|b| b.bg(HIGHLIGHT()))
        .child(icon(name, 16., MUTED_FG()))
        .on_click(move |_, window, cx| press(Press::FullScreen, window, cx))
        .keyed(&stops.stop("full-screen", cx), move |window, cx| {
            by_key(Press::FullScreen, window, cx)
        })
}

/// The speeds, side by side.
fn speeds(speed: f64, stops: &Stops, press: &OnPress, cx: &App) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_none()
        .overflow_hidden()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .children(SPEEDS.into_iter().enumerate().map(|(i, each)| {
            let on = each == speed;
            let label = SharedString::from(format!("{each}×"));
            let selector = format!("player-speed {label}");
            let stop = stops.stop(format!("speed {label}"), cx);
            let (press, by_key) = (press.clone(), press.clone());
            div()
                .id(("player-speed", i))
                .debug_selector(move || selector)
                .px_2()
                .py_1()
                .when(i > 0, |b| b.border_l_1().border_color(border()))
                // Within the row's border: gpui clips what is in it to a rectangle, not to its round corners.
                .when(i == 0, |b| b.rounded_l(px(RADIUS_LG - 1.)))
                .when(i + 1 == SPEEDS.len(), |b| b.rounded_r(px(RADIUS_LG - 1.)))
                .text_color(if on { FOREGROUND() } else { MUTED_FG() })
                .when(on, |b| b.bg(SURFACE_RAISED()))
                .cursor_pointer()
                .hover_now(|b| b.text_color(FOREGROUND()))
                .child(label)
                .on_click(move |_, window, cx| press(Press::Speed(each), window, cx))
                .keyed(&stop, move |window, cx| by_key(Press::Speed(each), window, cx))
                // The row cuts off what is outside it.
                .inset()
        }))
}

/// How far `x` is of the way along `width` from `left`, of 1: at the nearest end when it is past it.
fn share(x: Pixels, left: Pixels, width: Pixels) -> f64 {
    if width > px(0.) {
        f64::from((x - left) / width).clamp(0., 1.)
    } else {
        0.
    }
}

/// Lies over what is pressed and dragged along, and tells `to` where the pointer is from the press on until it is let go,
/// also outside it, and what it lies over. What else the pointer goes over meanwhile is not moved. `held` keeps, between
/// two frames, that it is the one pressed. `let_go` is told as it is let go.
fn dragged<To, LetGo>(held: &Rc<Cell<bool>>, to: To, let_go: LetGo) -> impl IntoElement + use<To, LetGo>
where
    To: Fn(Pixels, Bounds<Pixels>, &mut Window, &mut App) + 'static,
    LetGo: Fn(&mut Window, &mut App) + 'static,
{
    let [pressed, moved, released] = std::array::from_fn(|_| held.clone());
    let (to, let_go) = (Rc::new(to), Rc::new(let_go));
    let (pressed_to, moved_let_go) = (to.clone(), let_go.clone());
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            let under = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase.bubble() && event.button == MouseButton::Left && hitbox.is_hovered(window) {
                    pressed.set(true);
                    pressed_to(event.position.x, bounds, window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !moved.get() {
                    // One pressed elsewhere does not move what this lies over.
                    if phase.bubble() && event.pressed_button.is_some() && under.is_hovered(window) {
                        cx.stop_propagation();
                    }
                    return;
                }
                if !phase.capture() {
                    return;
                }
                if event.pressed_button == Some(MouseButton::Left) {
                    cx.stop_propagation();
                    to(event.position.x, bounds, window, cx);
                } else {
                    // It was let go where the window is not told.
                    moved.set(false);
                    moved_let_go(window, cx);
                }
            });
            // Whatever the button: macOS tells the left one let go with Ctrl held down as the right one.
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if phase.capture() && released.replace(false) {
                    let_go(window, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

/// `surface`, along which what is played goes from its left end to its right one, taking it where it is pressed and
/// dragged to. `held` keeps, between two frames, that it is the one pressed.
pub(super) fn seeks(surface: Stateful<Div>, held: &Rc<Cell<bool>>, press: &OnPress) -> Stateful<Div> {
    let (press, let_go) = (press.clone(), press.clone());
    surface.cursor_pointer().child(dragged(
        held,
        move |x, bounds, window, cx| {
            press(Press::Seek(share(x, bounds.left(), bounds.size.width)), window, cx);
        },
        move |window, cx| let_go(Press::LetGo, window, cx),
    ))
}

/// What the keys do where what is played has them: Space plays and pauses it.
pub(super) fn keys(press: &OnPress) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static + use<> {
    let press = press.clone();
    move |event, window, cx| {
        let keystroke = &event.keystroke;
        if keystroke.key == "space" && !keystroke.modifiers.modified() && !event.is_held {
            cx.stop_propagation();
            press(Press::PlayOrPause, window, cx);
        }
    }
}

/// What `keystroke` does whatever has the keys: ← and → take what is played back and on.
pub(super) fn skips(keystroke: &Keystroke) -> Option<Press> {
    match keystroke.key.as_str() {
        _ if keystroke.modifiers.modified() => None,
        "left" => Some(Press::Skip(-SKIP)),
        "right" => Some(Press::Skip(SKIP)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{clock, time};

    #[test]
    fn a_time_is_told_in_minutes_and_from_an_hour_on_in_hours() {
        for (seconds, told) in [(0., "0:00"), (65.9, "1:05"), (600., "10:00"), (3725., "1:02:05")] {
            assert_eq!(clock(seconds), told);
        }
    }

    // As the sound of a notification is.
    #[test]
    fn what_is_shorter_than_a_second_is_told_in_tenths_of_one() {
        assert_eq!(time(0., 0.52), "0:00.0 / 0:00.5");
        assert_eq!(time(0.52, 0.52), "0:00.5 / 0:00.5");
        assert_eq!(time(0.97, 0.97), "0:00.9 / 0:00.9");
        assert_eq!(time(0., 0.05), "0:00.0 / 0:00.1", "it has a length");
        assert_eq!(time(0.05, 0.05), "0:00.1 / 0:00.1", "it is at its end");
        assert_eq!(time(0.5, 1.), "0:00 / 0:01");
    }
}
