// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The buttons of a card that send words as the person's own, and the one that puts its values back. The words are
//! shown before they are sent, and are sent as they are shown. What starts work is pulled to its end, not pressed.
//!
//! A card a message was sent from is done with: it says 「送りました」, and is worked no more, until the message is
//! known not to have been sent.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use egpui::{DragConfirmSize, DragToConfirm};
use g2rusl::tree::{Reset, Send, SendStyle};
use gpui::{AnyElement, App, Entity, FontWeight, SharedString, WeakEntity, Window, div, prelude::*, px, relative};

use super::card::Card;
use super::parts::Ui;
use super::player;
use super::themed::themed;
use crate::ui::Root;
use crate::ui::anim::{HoverColorsExt, mix_oklab};
use crate::ui::focus_ring::FocusRingExt;
use crate::ui::icons::icon;
use crate::ui::tab_stops::BUTTON_KEYS;
use crate::ui::theme::rgb;

const NOT_CONNECTED: &str = "接続していないため、送れませんでした。";
const SENT: &str = "送りました";
/// The widest a pull is.
const PULL: f32 = 384.;
/// The green of what was sent.
const DONE: u32 = 0x10b981;

/// Sends `text` to the session `card` is in, as a message written there.
fn send_words(root: &WeakEntity<Root>, card: &Card, text: &Arc<str>, cx: &mut App) {
    if card.is_sent() {
        return;
    }
    card.sending(text.clone());
    player::leave(card);
    let sender = card.key.sender();
    let sent = root.update(cx, |root, cx| {
        // The conversation open is the card's: it is drawn there alone.
        let open =
            (root.detail_ref()).is_some_and(|detail| detail.transcript.is_for(&card.key.machine, &card.key.session));
        if open {
            root.regenerate(&sender, text.to_string(), cx);
        }
        open && (root.resends.values()).any(|((machine, session), of)| {
            *of == sender && *machine == card.key.machine && *session == card.key.session
        })
    });
    if !sent.unwrap_or(false) {
        card.not_sent(NOT_CONNECTED);
    }
    card.redraw(cx);
}

/// What is pulled to send, kept as long as its card is.
pub(super) struct Pulled {
    track: Entity<DragToConfirm>,
    /// What it sends: the words shown now.
    text: Rc<RefCell<Arc<str>>>,
    /// How it was drawn last: sent from, and not to be pulled.
    was: (bool, bool),
}

#[derive(IntoElement)]
struct Pull {
    card: Rc<Card>,
    root: WeakEntity<Root>,
    id: SharedString,
    label: SharedString,
    text: Arc<str>,
    sent: bool,
    enabled: bool,
}

impl RenderOnce for Pull {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let is = (self.sent, !self.enabled);
        let kept = (self.card.pulled.borrow().get(&self.id)).map(|p| (p.track.clone(), p.text.clone(), p.was));
        // Whether it can be pulled is set as it is made: made anew for that, but not as it is let go at its end.
        if let Some((track, text, was)) = kept.filter(|(_, _, was)| was.1 == is.1) {
            text.replace(self.text);
            if was.0 != is.0 {
                track.update(cx, |track, cx| track.set_confirmed(is.0, cx));
                if let Some(pulled) = self.card.pulled.borrow_mut().get_mut(&self.id) {
                    pulled.was = is;
                }
            }
            return track;
        }
        let text = Rc::new(RefCell::new(self.text));
        let (card, root, words) = (Rc::downgrade(&self.card), self.root, text.clone());
        let label = self.label;
        let track = cx.new(|cx| {
            DragToConfirm::new(cx)
                .size(DragConfirmSize::Lg)
                .label(format!("引いて、{label}"))
                .confirmed_label(SENT)
                .auto_reset_delay(0)
                .is_confirmed(is.0)
                .disabled(is.1)
                .on_confirm(move |_, cx| {
                    let (card, root, text) = (card.clone(), root.clone(), words.borrow().clone());
                    // Once the track is done with what it was pulled by: this changes it.
                    cx.defer(move |cx| {
                        if let Some(card) = card.upgrade() {
                            send_words(&root, &card, &text, cx);
                        }
                    });
                })
        });
        let pulled = Pulled {
            track: track.clone(),
            text,
            was: is,
        };
        self.card.pulled.borrow_mut().insert(self.id, pulled);
        track
    }
}

pub(super) fn send(ui: &Ui, button: &Send) -> AnyElement {
    let colors = ui.colors;
    let enabled = button.enabled && !ui.sent;
    let first = ui.count("send") == 0;
    // Of several, the one that was pressed: the first where the app was started again since.
    let sent = ui.sent && ui.card.sent_words().map_or(first, |words| words == button.text);
    let words = enabled.then(|| {
        let text = format!("送る文：{}", button.text);
        ui.mark(ui.text(&text, 12., colors.soft), "g2-send-text")
            .line_height(relative(1.6))
    });
    let error = ui.card.error().filter(|_| first && !ui.sent).map(|error| {
        ui.mark(
            ui.text(&error, 12., colors.tone(g2rusl::tree::Tone::Danger)),
            "g2-error",
        )
    });
    let (id, selector) = ui.id("send");
    let control = if button.starts {
        let holder = ui.md.detail.figures.stop(id.clone(), ui.md.cx);
        let pull = Pull {
            card: ui.card.clone(),
            root: ui.md.cx.weak_entity(),
            id: id.clone(),
            label: button.label.to_string().into(),
            text: button.text.clone(),
            sent,
            enabled: enabled || sent,
        };
        let track = holder.around(div().id(id)).w_full().max_w(px(PULL));
        ui.mark(track, "g2-pull")
            .when(sent, |track| track.child(ui.mark(div(), "g2-sent").absolute().size_0()))
            .child(themed(colors.egpui(colors.ink), pull))
            .into_any_element()
    } else if sent {
        let green = rgb(DONE).into();
        ui.mark(div(), "g2-sent")
            .min_h(px(44.))
            .px(px(18.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(11.))
            .bg(mix_oklab(colors.ground, green, 0.15))
            .border_1()
            .border_color(mix_oklab(colors.ground, green, 0.3))
            .font_weight(FontWeight::MEDIUM)
            .child(icon("check", 16., colors.ink))
            .child(SENT)
            .into_any_element()
    } else {
        let (card, root, text) = (ui.card.clone(), ui.md.cx.weak_entity(), button.text.clone());
        let label = SharedString::from(button.label.to_string());
        let primary = button.style == SendStyle::Primary;
        pressed(ui, id, selector, enabled, Look::of(ui, primary), label, move |cx| {
            send_words(&root, &card, &text, cx);
        })
    };
    div()
        .min_w_0()
        .max_w_full()
        .when(button.starts, |part| part.w_full())
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .children(words)
        .child(control)
        .children(error)
        .into_any_element()
}

pub(super) fn reset(ui: &Ui, reset: &Reset) -> AnyElement {
    if ui.sent {
        return div().into_any_element();
    }
    let (id, selector) = ui.id("reset");
    let card = ui.card.clone();
    let look = Look {
        ground: ui.colors.fill.opacity(0.),
        lit: ui.colors.fill,
        edge: None,
        text: ui.colors.soft,
        sides: BARE,
    };
    let label = SharedString::from(reset.label.to_string());
    pressed(ui, id, selector, reset.enabled, look, label, move |cx| {
        card.change(cx, |state| {
            state.reset();
            Ok(())
        });
    })
}

struct Look {
    ground: gpui::Hsla,
    lit: gpui::Hsla,
    edge: Option<gpui::Hsla>,
    text: gpui::Hsla,
    /// The room at the left and the right of the words.
    sides: f32,
}

/// The sides of a button of words alone.
pub(super) const BARE: f32 = 12.;
/// The sides of the others.
const SIDES: f32 = 18.;

impl Look {
    fn of(ui: &Ui, primary: bool) -> Self {
        let colors = ui.colors;
        if primary {
            Self {
                ground: colors.ink,
                lit: mix_oklab(colors.ink, colors.ground, 0.12),
                edge: None,
                text: colors.ground,
                sides: SIDES,
            }
        } else {
            Self {
                ground: colors.fill.opacity(0.),
                lit: colors.fill,
                edge: Some(colors.edge),
                text: colors.ink,
                sides: SIDES,
            }
        }
    }
}

fn pressed(
    ui: &Ui,
    id: SharedString,
    selector: String,
    enabled: bool,
    look: Look,
    label: SharedString,
    act: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let stop = ui.md.detail.stops.stop(id.clone(), ui.md.cx);
    let button = ui.mark(div().id(id), selector);
    let button = if enabled {
        (stop.presses(button, BUTTON_KEYS, move |_, cx| act(cx))).cursor_pointer()
    } else {
        button.opacity(0.4)
    };
    button
        .min_h(px(44.))
        .max_w_full()
        .px(px(look.sides))
        .flex()
        .items_center()
        .rounded(px(11.))
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(look.text)
        .when_some(look.edge, |button, edge| button.border_1().border_color(edge))
        .hover_along(move |button, along| {
            let lit = if enabled { along } else { 0. };
            button
                .bg(mix_oklab(look.ground, look.lit, lit))
                .child(div().min_w_0().child(label))
        })
        .focus_ring(enabled.then_some(&stop.focus))
        .ring_color(ui.colors.accent)
        .into_any_element()
}
