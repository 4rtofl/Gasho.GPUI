// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a finger drags in a card, on the page of the iPhone: gpui makes a tap a press of the mouse, and a finger that
//! moves a scroll, unless what it was put on takes it. What takes it is small, for the rest of the card to scroll the
//! conversation.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, DispatchPhase, ElementId, HitboxBehavior, Pixels, SharedString, TouchDragEvent, TouchPhase, Window,
    canvas, prelude::*,
};

/// As small as what is to be touched goes (Apple's Human Interface Guidelines).
pub(super) const FINGER: f32 = 44.;

/// What `name` keeps for as long as it is drawn in each frame, run as it is laid out: anew once a frame went by without
/// it, whatever that was for.
pub(super) fn stay<T: Default + 'static>(name: impl Into<ElementId>, window: &mut Window) -> Rc<T> {
    window.with_global_id(name.into(), |id, window| {
        window.with_element_state(id, |before: Option<Rc<T>>, _| {
            let kept = before.unwrap_or_default();
            (kept.clone(), kept)
        })
    })
}

/// Takes the fingers put down on what it is drawn in, all of it: `on` tells whether it takes the one put down
/// (`Started`), and is then told how that moves and ends, wherever it is. Of one put down on something else, or before
/// it (`name`) went and came back, it is told nothing.
pub(super) fn touched(
    name: impl Into<SharedString>,
    on: impl Fn(&TouchDragEvent, Bounds<Pixels>, &mut App) -> bool + 'static,
) -> impl IntoElement {
    let name = name.into();
    canvas(
        move |bounds, window, _| {
            let holds: Rc<Cell<bool>> = stay(name, window);
            (window.insert_hitbox(bounds, HitboxBehavior::Normal), holds)
        },
        move |bounds, (hitbox, holds), window, _| {
            window.on_mouse_event(move |event: &TouchDragEvent, phase, window, cx| {
                let started = event.phase == TouchPhase::Started;
                let told = if started {
                    phase == DispatchPhase::Bubble && hitbox.is_hovered_at(event.position, window)
                } else {
                    phase == DispatchPhase::Capture && holds.get()
                };
                if !told {
                    return;
                }
                let takes = on(event, bounds, cx);
                holds.set(takes && !matches!(event.phase, TouchPhase::Ended | TouchPhase::Cancelled));
                if takes {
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
