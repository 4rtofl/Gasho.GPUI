// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How high the message may be on a device used by touch (4rtofl/Gasho.GPUI#829): as high as elsewhere, but no higher
//! than what the keyboard leaves of the conversation, less all that is over and under it. What is over it (the files
//! attached, what waits to be sent, the work in the background) scrolls in its place there ([`share`]).

use std::cell::Cell;

use gpui::{AnyElement, App, Bounds, Entity, Pixels, ScrollHandle, Window, canvas, div, prelude::*, px};

use super::super::input::TextInput;

/// A line of the message, with the room over and under it.
const LEAST: Pixels = px(40.);
/// What the cards of what is asked over the message box are left of it, which take the rest while there is any.
const CARDS: Pixels = px(120.);
/// The way to the latest over the message box, and the room under it.
const SAID: Pixels = px(56.);

thread_local! {
    /// Where the conversation is, the message box in it.
    static AREA: Cell<Bounds<Pixels>> = Cell::new(Bounds::default());
    /// The top of the message box and what is over it.
    static TOP: Cell<Pixels> = const { Cell::new(Pixels::ZERO) };
    /// How high the message is drawn.
    static TEXT: Cell<Pixels> = const { Cell::new(Pixels::ZERO) };
    /// Next to nothing is seen of the conversation over the message box ([`fills`]).
    static FILLS: Cell<bool> = const { Cell::new(false) };
    /// How many lists are over the message.
    static LISTS: Cell<usize> = const { Cell::new(0) };
}

/// Where what is seen of the conversation ends, as it was last drawn: at the way to the latest, or, with no room for
/// that, at the top of the message box and what is over it.
fn top() -> Pixels {
    if FILLS.get() { TOP.get() } else { TOP.get() - SAID }
}

/// Which of the lists over the message are shown as it is drawn next: they share the room there is for them ([`share`]).
pub(in crate::ui) fn set_lists<const N: usize>(shown: [bool; N]) {
    LISTS.set(shown.into_iter().filter(|shown| *shown).count());
}

/// How high one of the lists over the message may be: `most`, but on a device used by touch no higher than its share
/// of what is seen of the window.
pub(in crate::ui) fn share(most: Option<f32>) -> Option<Pixels> {
    let most = most.map(px);
    if !super::on() {
        return most;
    }
    let share = super::seen_height() * 0.25 / LISTS.get().max(1) as f32;
    Some(most.map_or(share, |most| most.min(share)))
}

/// Drawn first in the conversation, over all of it.
pub(in crate::ui) fn area() -> Option<AnyElement> {
    super::on().then(|| {
        canvas(|bounds, _, _| AREA.set(bounds), |_, (), _, _| {})
            .absolute()
            .inset_0()
            .into_any_element()
    })
}

/// Whether the message box, with what is over it, leaves the conversation no room for what is said over it: the
/// instruction being read, and the way to the latest.
pub(in crate::ui) fn fills() -> bool {
    super::on() && FILLS.get()
}

/// Drawn first in what holds the message box and what is over it, over all of that.
pub(in crate::ui) fn column() -> Option<AnyElement> {
    super::on().then(|| {
        let measured = |bounds: Bounds<Pixels>, _: &mut Window, cx: &mut App| {
            TOP.set(bounds.top());
            let fills = bounds.top() - AREA.get().top() < SAID;
            let changed = FILLS.replace(fills) != fills;
            super::conversation_ends(top());
            if changed {
                // Those were drawn before it.
                cx.defer(|cx| cx.refresh_windows());
            }
        };
        canvas(measured, |_, (), _, _| {})
            .absolute()
            .inset_0()
            .into_any_element()
    })
}

/// `field`, the message.
pub(in crate::ui) fn text(field: AnyElement) -> AnyElement {
    if !super::on() {
        return field;
    }
    let field = div().relative().child(field).child(
        canvas(|bounds, _, _| TEXT.set(bounds.size.height), |_, (), _, _| {})
            .absolute()
            .inset_0(),
    );
    super::placed(field, super::Spot::Box)
}

/// Drawn last under the message box, `beneath` over the end of the conversation: tells the message `input` how high it
/// may be. `cards`: what scrolls the cards over the box, where there are any.
pub(in crate::ui) fn foot(input: &Entity<TextInput>, cards: Option<&ScrollHandle>, beneath: f32) -> Option<AnyElement> {
    if !super::on() {
        return None;
    }
    let (input, cards) = (input.clone(), cards.cloned());
    let foot = canvas(
        move |bounds, _, cx| {
            let mut others = bounds.top() - TOP.get() + px(beneath) - TEXT.get();
            if let Some(cards) = cards {
                let shown = cards.bounds().size.height;
                others += (shown + cards.max_offset().y).min(CARDS) - shown;
            }
            let room = (AREA.get().size.height - others).floor().max(LEAST);
            if input.read(cx).room() != Some(room) {
                cx.defer(move |cx| input.update(cx, |input, cx| input.set_room(room, cx)));
            }
        },
        |_, (), _, _| {},
    );
    Some(foot.flex_none().w_full().h(px(0.)).into_any_element())
}
