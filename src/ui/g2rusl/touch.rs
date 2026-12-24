// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a finger drags in a card, on the page of the iPhone: gpui makes a tap a press of the mouse, and a finger that
//! moves a scroll, unless what it was put on takes it. What takes it is small, for the rest of the card to scroll the
//! conversation.

use gpui::{App, Bounds, DispatchPhase, HitboxBehavior, Pixels, TouchDragEvent, TouchPhase, canvas, prelude::*};

/// As small as what is to be touched goes (Apple's Human Interface Guidelines).
pub(super) const FINGER: f32 = 44.;

/// Takes the fingers put down on what it is drawn in, all of it: `on` tells whether it takes the one put down
/// (`Started`), and is then told how that moves and ends, wherever it is.
pub(super) fn touched(on: impl Fn(&TouchDragEvent, Bounds<Pixels>, &mut App) -> bool + 'static) -> impl IntoElement {
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                let started = event.phase == TouchPhase::Started;
                let told = if started {
                    phase == DispatchPhase::Bubble && hitbox.is_hovered_at(event.position, window)
                } else {
                    phase == DispatchPhase::Capture
                };
                if told && on(event, bounds, cx) {
                    if started {
                        window.prevent_default();
                    }
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .inset_0()
}
