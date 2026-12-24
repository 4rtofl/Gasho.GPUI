// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The controls of what is played in the Viewer, whatever it is: the button that plays and pauses it, where it is, how
//! loud and how fast it is, and what takes it elsewhere as it is pressed. They are given what it is at, and tell what is
//! pressed.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Div, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, SharedString,
    Stateful, Window, canvas, div, prelude::*, px,
};

use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::range::range;
use super::super::theme::{FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, SURFACE_RAISED, TwText, border};
use super::super::tooltip;

const SPEEDS: [f64; 6] = [0.5, 0.75, 1., 1.25, 1.5, 2.];
/// How far ← and → take it, in seconds.
const SKIP: f64 = 5.;

pub(super) enum Press {
    PlayOrPause,
    /// To this share of its length, of 1.
    Seek(f64),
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

/// The row of the controls. The keys come to the volume by `volume_focus`.
pub(super) fn controls(played: &Played, volume_focus: &FocusHandle, press: &OnPress) -> impl IntoElement + use<> {
    let (name, tip) = if played.playing {
        ("pause", "一時停止")
    } else {
        ("play", "再生")
    };
    let time = format!("{} / {}", clock(played.at), clock(played.length));
    let selector = format!("player-time {time}");
    let (play, volume) = (press.clone(), press.clone());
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
                .tooltip(tooltip::text(tip))
                .size(px(36.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(PRIMARY())
                .cursor_pointer()
                .child(icon(name, 16., PRIMARY_FG()))
                .on_click(move |_, window, cx| play(Press::PlayOrPause, window, cx)),
        )
        .child(div().debug_selector(move || selector).child(time))
        .child(
            div()
                .ml_auto()
                .flex()
                .items_center()
                .gap_2()
                .child(icon("volume-2", 16., MUTED_FG()))
                .child(div().w(px(120.)).flex().child(range(
                    "player-volume",
                    volume_focus,
                    played.volume,
                    0,
                    100,
                    Rc::new(move |to, window, cx| volume(Press::Volume(to), window, cx)),
                ))),
        )
        .child(speeds(played.speed, press))
        .children(played.full.map(|full| full_screen(full, press)))
}

/// The button that has it take the whole screen, or puts it back.
fn full_screen(full: bool, press: &OnPress) -> impl IntoElement + use<> {
    let (name, tip) = if full {
        ("minimize", "全画面をやめる")
    } else {
        ("maximize", "全画面")
    };
    let press = press.clone();
    div()
        .id("player-full-screen")
        .debug_selector(|| "player-full-screen".into())
        .tooltip(tooltip::text(tip))
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .hover_now(|b| b.bg(SURFACE_RAISED()))
        .child(icon(name, 16., MUTED_FG()))
        .on_click(move |_, window, cx| press(Press::FullScreen, window, cx))
}

/// The speeds, side by side.
fn speeds(speed: f64, press: &OnPress) -> impl IntoElement + use<> {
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
            let press = press.clone();
            div()
                .id(("player-speed", i))
                .debug_selector(move || selector)
                .px_2()
                .py_1()
                .when(i > 0, |b| b.border_l_1().border_color(border()))
                .text_color(if on { FOREGROUND() } else { MUTED_FG() })
                .when(on, |b| b.bg(SURFACE_RAISED()))
                .cursor_pointer()
                .hover_now(|b| b.text_color(FOREGROUND()))
                .child(label)
                .on_click(move |_, window, cx| press(Press::Speed(each), window, cx))
        }))
}

/// `surface`, along which what is played goes from its left end to its right one, taking it where it is pressed and
/// dragged to. `held` keeps, between two frames, that it is the one pressed.
pub(super) fn seeks(surface: Stateful<Div>, held: &Rc<Cell<bool>>, press: &OnPress) -> Stateful<Div> {
    let bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let drawn = bounds.clone();
    let press = press.clone();
    let seek = move |x: Pixels, window: &mut Window, cx: &mut App| {
        if let Some(bounds) = bounds.get().filter(|bounds| bounds.size.width > px(0.)) {
            let share = f64::from((x - bounds.left()) / bounds.size.width).clamp(0., 1.);
            press(Press::Seek(share), window, cx);
        }
    };
    let dragged = seek.clone();
    let [pressed, moved, released, released_out] = std::array::from_fn(|_| held.clone());
    surface
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
            pressed.set(true);
            seek(event.position.x, window, cx);
        })
        .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
            if moved.get() && event.pressed_button == Some(MouseButton::Left) {
                dragged(event.position.x, window, cx);
            }
        })
        .on_mouse_up(MouseButton::Left, move |_, _, _| released.set(false))
        .on_mouse_up_out(MouseButton::Left, move |_, _, _| released_out.set(false))
        .child(
            canvas(move |bounds, _, _| drawn.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .inset_0()
                .size_full(),
        )
}

/// What the keys do where what is played has them: Space plays and pauses it, ← and → take it back and on.
pub(super) fn keys(press: &OnPress) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static + use<> {
    let press = press.clone();
    move |event, window, cx| {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let pressed = match event.keystroke.key.as_str() {
            "space" if event.is_held => return,
            "space" => Press::PlayOrPause,
            "left" => Press::Skip(-SKIP),
            "right" => Press::Skip(SKIP),
            _ => return,
        };
        cx.stop_propagation();
        press(pressed, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn a_time_is_told_in_minutes_and_from_an_hour_on_in_hours() {
        for (seconds, told) in [(0., "0:00"), (65.9, "1:05"), (600., "10:00"), (3725., "1:02:05")] {
            assert_eq!(clock(seconds), told);
        }
    }
}
