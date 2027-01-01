// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A browser's slider (`<input type="range">`), as gasho-web's settings have it (`h-6 min-w-0 flex-1
//! accent-foreground`): a track whose part up to the thumb is in the accent color, and a round thumb, `min` on the left
//! and `max` on the right, by steps of 1. ←/↓ take it a step lower, →/↑ a step higher (← and → the other way round
//! where the screens are read from right to left), Page Down and Page Up a tenth of the way (a step at least), Home and
//! End to the ends; a press on it takes it to the step nearest, and so does a drag. The browser draws its own: this one
//! is a 4px track and a 16px thumb in its place.

use std::rc::Rc;

use gpui::{App, FocusHandle, KeyDownEvent, MouseButton, MouseMoveEvent, Window, div, prelude::*, px, relative};

use super::focus_ring::FocusRingExt;
use super::reading;
use super::theme::{FOREGROUND, overlay};

/// The thumb's size; its centre goes from half of it in from the left to half of it in from the right.
pub(super) const THUMB: f32 = 16.;
/// The track's height.
const TRACK: f32 = 4.;
/// The slider's height (`h-6`).
const HEIGHT: f32 = 24.;

/// What is done with the value it is moved to.
pub(super) type OnChange = Rc<dyn Fn(u16, &mut Window, &mut App)>;

/// Where `key` takes the slider from `value`, between `min` and `max`: none for a key it does not take.
fn stepped(key: &str, value: u16, min: u16, max: u16) -> Option<u16> {
    let page = ((max - min) / 10).max(1);
    Some(match reading::along(key) {
        "left" | "down" => value.saturating_sub(1).max(min),
        "right" | "up" => (value + 1).min(max),
        "pagedown" => value.saturating_sub(page).max(min),
        "pageup" => (value + page).min(max),
        "home" => min,
        "end" => max,
        _ => return None,
    })
}

/// The slider at `value`, the keys coming to it by `focus`, `change` moving it.
pub(super) fn range(
    id: &'static str,
    focus: &FocusHandle,
    value: u16,
    min: u16,
    max: u16,
    change: OnChange,
) -> impl IntoElement + use<> {
    let steps = max - min;
    let along = if steps == 0 {
        0.
    } else {
        f32::from(value - min) / f32::from(steps)
    };
    let lit = FOREGROUND();
    let to = {
        let change = change.clone();
        move |to: u16| {
            let change = change.clone();
            move |window: &mut Window, cx: &mut App| {
                if to != value {
                    change(to, window, cx);
                }
            }
        }
    };
    // A press takes it to the step nearest: each step has the part of the track nearest to it, the ends past the
    // thumb's centre those of the first and the last.
    let zone = |v: u16| {
        let pressed = to(v);
        let dragged = to(v);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| pressed(window, cx))
            .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    dragged(window, cx);
                }
            })
    };
    let zones = (min..=max).map(move |v| {
        let half = 0.5 / f32::from(steps.max(1));
        let at = f32::from(v - min) / f32::from(steps.max(1));
        let (from, until) = ((at - half).max(0.), (at + half).min(1.));
        zone(v).left(relative(from)).w(relative(until - from))
    });
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .track_focus(focus)
        .relative()
        .flex_1()
        .min_w_0()
        .h(px(HEIGHT))
        .rounded(px(4.))
        .cursor_pointer()
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            if let Some(to) = stepped(&event.keystroke.key, value, min, max) {
                cx.stop_propagation();
                if to != value {
                    change(to, window, cx);
                }
            }
        })
        // The track, lit from its left end to the thumb's centre.
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px((HEIGHT - TRACK) / 2.))
                .h(px(TRACK))
                .rounded_full()
                .bg(overlay(0x33)),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .w(px(THUMB / 2. + TRACK))
                .top(px((HEIGHT - TRACK) / 2.))
                .h(px(TRACK))
                .rounded_full()
                .bg(lit),
        )
        .child(zone(min).left_0().w(px(THUMB / 2.)))
        .child(zone(max).right_0().w(px(THUMB / 2.)))
        .child(
            div()
                .absolute()
                .left(px(THUMB / 2.))
                .right(px(THUMB / 2.))
                .top_0()
                .bottom_0()
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .w(relative(along))
                        .top(px((HEIGHT - TRACK) / 2.))
                        .h(px(TRACK))
                        .bg(lit),
                )
                .children(zones)
                .child(
                    div()
                        .absolute()
                        .left(relative(along))
                        .top(px((HEIGHT - THUMB) / 2.))
                        .child(
                            div()
                                .debug_selector(move || format!("{id}-thumb"))
                                .absolute()
                                .left(px(-THUMB / 2.))
                                .size(px(THUMB))
                                .rounded_full()
                                .bg(lit),
                        ),
                ),
        )
        .focus_ring(Some(focus))
}

#[cfg(test)]
mod tests {
    use gasho_gpui::i18n::{HEBREW, use_language_on_this_thread};

    use super::*;

    // A browser's range: a step with the arrows, a tenth of the way with Page Up and Page Down, the ends with Home and
    // End, never past them.
    #[test]
    fn the_keys_move_it_a_step_a_tenth_or_to_the_ends() {
        let at = |key, value| stepped(key, value, 12, 20);
        assert_eq!(
            [
                at("left", 14),
                at("down", 12),
                at("right", 14),
                at("up", 20),
                at("home", 14),
                at("end", 14)
            ],
            [Some(13), Some(12), Some(15), Some(20), Some(12), Some(20)]
        );
        assert_eq!([at("pageup", 14), at("pagedown", 12)], [Some(15), Some(12)]);
        assert_eq!(stepped("pageup", 0, 0, 100), Some(10));
        assert_eq!(at("tab", 14), None);
    }

    // 4rtofl/Gasho.Epic#1310: the least is on the right there.
    #[test]
    fn left_takes_it_a_step_higher_on_screens_read_from_right_to_left() {
        use_language_on_this_thread(&HEBREW);
        reading::read_from_right(true);
        let at = |key| stepped(key, 14, 12, 20);
        assert_eq!([at("left"), at("up")], [Some(15), Some(15)]);
        assert_eq!([at("right"), at("down")], [Some(13), Some(13)]);
    }
}
