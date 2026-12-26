// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The buttons of a card that send words as the person's own, and the one that puts its values back. The words are
//! shown before they are sent, and are sent as they are shown. What starts work is pulled to its end, not pressed.
//!
//! A card a message was sent from is done with: it says 「送りました」, and is worked no more, until the message is
//! known not to have been sent. The button that was pressed says it, or what is under the card where that is not drawn.

use std::rc::Rc;
use std::sync::Arc;

use g2rusl::tree::{NodeId, Reset, Send, SendStyle};
use gpui::{AnyElement, App, FontWeight, SharedString, WeakEntity, div, prelude::*, px, relative};

use super::card::Card;
use super::parts::Ui;
use super::pull::{Pull, WIDEST};
use crate::ui::Root;
use crate::ui::anim::{HoverColorsExt, mix_oklab};
use crate::ui::focus_ring::FocusRingExt;
use crate::ui::icons::icon;
use crate::ui::reply_card::{CONNECTION_LOST, NO_ANSWER};
use crate::ui::tab_stops::{BUTTON_KEYS, on_keys};
use crate::ui::theme::rgb;

const NOT_CONNECTED: &str = "接続していないため、送れませんでした。";
/// The message may have come to the session: the card can be sent from again, once the conversation was looked at.
const MAYBE: &str = "届いたかどうか分かりません。会話に出ていなければ、もう一度送ってください。";
/// What is said where a message was sent and no answer came: here, and by gasho-hub of its working server.
const UNANSWERED: [&str; 4] = [
    CONNECTION_LOST,
    NO_ANSWER,
    "working server から応答がありません。",
    "working server との接続が切れました。",
];
pub(super) const SENT: &str = "送りました";
/// The green of what was sent.
pub(super) const DONE: u32 = 0x10b981;

/// What a card says of its message not known to have been sent, for `error`.
pub(super) fn why(error: &str) -> &str {
    if UNANSWERED.contains(&error) { MAYBE } else { error }
}

/// Sends `text` to the session `card` is in, as a message written there: the words of the button `from`.
fn send_words(root: &WeakEntity<Root>, card: &Card, from: NodeId, text: &Arc<str>, cx: &mut App) {
    if card.is_sent() {
        return;
    }
    // What the person wrote may be in it, which no check of the card's text knows of.
    if let Some(why) = g2rusl::refused_send(text) {
        card.not_sent(why, cx);
        card.redraw(cx);
        return;
    }
    card.sending(from);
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
        card.not_sent(NOT_CONNECTED, cx);
    }
    card.redraw(cx);
}

pub(super) fn send(ui: &Ui, node: NodeId, button: &Send) -> AnyElement {
    let colors = ui.colors;
    let enabled = button.enabled && !ui.sent;
    let order = ui.count("send");
    let first = order == 0;
    let sent = ui.card.sent_from() == Some(node);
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
    if sent || error.is_some() {
        ui.answered.set(true);
    }
    // Of two, one is not the primary one: by that, one that comes in the place of another is not taken for it.
    let (id, _) = ui.id(match button.style {
        SendStyle::Primary => "send",
        SendStyle::Secondary => "send-secondary",
    });
    let selector = if first {
        "g2-send".to_owned()
    } else {
        format!("g2-send-again-{order}")
    };
    let control = if button.starts {
        let holder = ui.reply.detail.figures.stop(id.clone(), ui.md.cx);
        let root = ui.reply.cx.weak_entity();
        let pull = Pull {
            card: ui.card.clone(),
            id: id.clone(),
            label: button.label.to_string().into(),
            sends: (node, button.text.clone()),
            sent,
            enabled: enabled || sent,
            colors,
            act: move |card: &Card, node: NodeId, text: &Arc<str>, cx: &mut App| {
                send_words(&root, card, node, text, cx)
            },
        };
        let track = holder.around(div().id(id)).w_full().max_w(px(WIDEST));
        ui.held(ui.mark(track, "g2-pull"))
            .when(sent, |track| track.child(ui.mark(div(), "g2-sent").absolute().size_0()))
            .child(pull)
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
        let (card, root, text) = (ui.card.clone(), ui.reply.cx.weak_entity(), button.text.clone());
        let label = SharedString::from(button.label.to_string());
        let primary = button.style == SendStyle::Primary;
        let (aims, aimed) = (card.clone(), text.clone());
        let act = move |by: By, cx: &mut App| {
            // What it was pressed to send may have changed since.
            if by == By::Mouse && card.aimed.take().as_ref() != Some(&text) {
                return;
            }
            send_words(&root, &card, node, &text, cx);
        };
        let button = pressed(ui, id, selector, enabled, Look::of(ui, primary), label, act);
        div()
            .min_w_0()
            .max_w_full()
            .capture_any_mouse_down(move |_, _, _| {
                aims.aimed.replace(Some(aimed.clone()));
            })
            .child(button)
            .into_any_element()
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
    pressed(ui, id, selector, reset.enabled, look, label, move |_, cx| {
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

/// What a button is pressed by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    Mouse,
    Keys,
}

fn pressed(
    ui: &Ui,
    id: SharedString,
    selector: String,
    enabled: bool,
    look: Look,
    label: SharedString,
    act: impl Fn(By, &mut App) + 'static,
) -> AnyElement {
    let stop = ui.md.stops.stop(id.clone(), ui.md.cx);
    let button = ui.held(ui.mark(div().id(id), selector));
    let button = if enabled {
        let act = Rc::new(act);
        let by_mouse = act.clone();
        // The key acts as it goes down: the click gpui makes of it is left alone.
        let button = stop
            .drawn(button)
            .track_focus(&stop.focus)
            .on_click(move |event, _, cx| {
                if !event.is_keyboard() {
                    by_mouse(By::Mouse, cx);
                }
            });
        on_keys(button, BUTTON_KEYS, move |_, cx| act(By::Keys, cx)).cursor_pointer()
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
