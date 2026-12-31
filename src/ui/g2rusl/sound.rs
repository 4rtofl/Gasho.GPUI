// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The button of a card's sound, which plays it and stops it. What plays it ([`super::player`]) is apart: a sound goes on
//! by the card's values, not by the drawing of its button.

use g2rusl::tree::{Sound, Tone};
use gasho_gpui::i18n;
use gpui::{AnyElement, div, prelude::*, px};

use super::parts::Ui;
use super::says::unplayed;
use super::{controls, player};

pub(super) fn sound(ui: &Ui, sound: &Sound) -> AnyElement {
    let on = player::plays(&ui.card.key, &sound.name);
    let name = sound.name.clone();
    let mark = if on { "circle-stop" } else { "volume-2" };
    let button = controls::turns(ui, &sound.name, &sound.label, mark, move |card, cx| {
        card.play(&name, !on, cx);
    });
    let unheard = (ui.card.unheard())
        .filter(|(name, _)| **name == *sound.name)
        .map(|(_, why)| {
            let why = i18n::text_with("g2rusl-unheard", [("why", unplayed(&why).into())]);
            ui.mark(ui.text(&why, 12., ui.colors.tone(Tone::Danger)), "g2-unheard")
        });
    let omitted = controls::omitted(ui, sound.omitted);
    if unheard.is_none() && omitted.is_none() {
        return button;
    }
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(button)
        .children(unheard)
        .children(omitted)
        .into_any_element()
}
