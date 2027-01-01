// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of an agent's reply (g2rusl, 4rtofl/Gasho.Epic#1460), Gasho Canary's: in place of a line that is the
//! ticket of a card (`[g2:6tqf2d]`), the card its text in G2RUSL makes, which is worked right there. A slider moved or
//! an option picked changes it at once, with nothing asked of gasho-daemon; its button sends the words it shows as a
//! message.
//!
//! - this: which lines are cards, the card's frame, its sides, and what is under it.
//! - [`card`]: a card with its values. A value is changed by [`card::Card::change`]; a clock goes on in
//!   [`card::Card::frame`].
//! - [`parts`]: each part of its tree, drawn by [`parts::Ui::node`].
//! - [`controls`]: those that set a value; [`send`]: the buttons that send.
//! - [`says`]: why a card could not send or go on, in words.
//! - [`picture`]: drawings and plots, drawn over the conversation so that their frames do not draw it again.
//! - [`sound`]: the button of a sound, and [`player`] what plays it.
//! - [`scene`]: solids, turned by hand and drawn apart from the window.
//! - [`live`]: what a card shows of now.

mod aside;
pub(in crate::ui) mod card;
mod controls;
mod live;
mod parts;
mod picture;
mod player;
mod pull;
mod says;
mod scene;
mod send;
mod sound;
mod themed;
mod touch;
#[cfg(all(test, target_os = "linux"))]
mod window_tests;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use egpui::SpotlightCard;
use g2rusl::tree::{NodeId, Part};
use gasho_gpui::i18n;
use gasho_gpui::reply_visual::cards::layout::{self, Kind as Group};
use gasho_gpui::reply_visual::cards::{self, Cut, Written};
use gasho_gpui::state::{ReplyCard, TranscriptBlock, TranscriptEntry};
use gpui::{
    Animation, AnyElement, Context, FontWeight, LayoutDirection, SharedString, canvas, div, prelude::*, px, relative,
};

use self::aside::Aside;
use self::card::{Card, Key};
use self::parts::{Palette, Ui, Way};
use super::anim::Motion;
use super::conversation_pick::{Kind, Path};
use super::detail::place;
use super::icons::icon;
use super::markdown_view::{Inline, Md, Paragraph, Reply, spans_read_from};
use super::reading;
use super::reply_card::NotSent;
use super::reply_visuals::{JSON_COPIED_FOR, action, said};
use super::theme::*;
use super::{Detail, Root};

pub(super) use live::answered;

/// The room around what a card holds, narrower in a narrow one.
const ROOM: f32 = 20.;
const NARROW_ROOM: f32 = 18.;
const NARROW: f32 = 480.;
/// The room between the groups of a card, and in one.
const GROUPS: f32 = 20.;
const IN_GROUP: f32 = 18.;
const BESIDE_PICTURE: f32 = 14.;

/// `spans` cut at the tickets of the cards of `entry` ([`cards::cut`]).
fn cut<'a, 'b>(spans: &'a [Inline<'b>], entry: &TranscriptEntry) -> Option<Vec<Cut<'a, Inline<'b>>>> {
    fn written<'a>(span: &'a Inline) -> Written<'a> {
        match span {
            Inline::Break => Written::Break,
            Inline::Text(text) => Written::Text(text),
            _ => Written::Other,
        }
    }
    cards::cut(spans, written, |ticket| card_of(entry, ticket).is_some())
}

/// A `paragraph` of a reply with the cards its tickets are the places of: none where it has none, and it is drawn as any
/// other. The lines around a card are drawn as they were.
pub(super) fn reply_cards(md: &Md, reply: &Reply, paragraph: &Paragraph) -> Option<AnyElement> {
    let &Paragraph { key, spans, path } = paragraph;
    let ticketed = |span: &Inline| matches!(span, Inline::Text(text) if text.contains("[g2:"));
    if !spans.iter().any(ticketed) {
        return None;
    }
    let entry = entry_of(reply.detail, key, spans)?;
    let cuts = cut(spans, entry)?;
    let transcript = reply.detail.transcript();
    let mut taken = Vec::new();
    let drawn = cuts.iter().enumerate().map(|(i, cut)| {
        let ticket = match cut {
            Cut::Card(ticket) if !taken.contains(&ticket) => ticket,
            // The same card twice in a reply is drawn once: its line stays the second time.
            Cut::Card(ticket) => {
                let line = format!("[g2:{ticket}]");
                return line_of(md, &format!("{key}-line-{i}"), &[Inline::Text(&line)], path);
            }
            Cut::Lines(lines) => return line_of(md, &format!("{key}-line-{i}"), lines, path),
        };
        taken.push(ticket);
        let of = card_of(entry, ticket).expect("cut only at the tickets of cards");
        let at = Key {
            machine: transcript.machine.clone(),
            session: transcript.session_id.clone(),
            uuid: entry.uuid.clone(),
            ticket: ticket.clone(),
        };
        let key = format!("{key}-{ticket}");
        match card::card(&at, &of.source) {
            Some(card) => frame(md, reply, &key, &card, path),
            None => words_only(md, &key, of, path),
        }
    });
    let drawn: Vec<AnyElement> = drawn.collect();
    Some(
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.))
            .children(drawn)
            .into_any_element(),
    )
}

/// The `lines` beside a card, from the side they are read from, as a paragraph.
fn line_of(md: &Md, key: &str, lines: &[Inline], path: &Path) -> AnyElement {
    let drawn = md.text(key, lines, &path.inside(key.to_owned(), Kind::Paragraph));
    match spans_read_from(lines) {
        Some(LayoutDirection::LeftToRight) => reading::left_to_right(drawn),
        _ => drawn,
    }
}

fn card_of<'a>(entry: &'a TranscriptEntry, ticket: &str) -> Option<&'a ReplyCard> {
    entry.blocks.iter().find_map(|block| match block {
        TranscriptBlock::Text { cards, .. } => cards.iter().find(|card| card.ticket == ticket),
        _ => None,
    })
}

/// The entry whose text the paragraph `key` is of. The key has the entry's number in it, but for what draws a text
/// elsewhere: the latest entry with a card of a ticket in `spans`, then.
fn entry_of<'a>(detail: &'a Detail, key: &str, spans: &[Inline]) -> Option<&'a TranscriptEntry> {
    let has = |entry: &&TranscriptEntry| cut(spans, entry).is_some();
    let transcript = detail.transcript();
    let number = key.split('-').find_map(|part| part.parse::<u64>().ok());
    number
        .and_then(|number| number.checked_sub(transcript.start))
        .and_then(|at| transcript.entries.get(at as usize))
        .filter(has)
        .or_else(|| transcript.entries.iter().rev().find(has))
}

/// A card whose text cannot be read here, as gasho-daemon said it in words; its ticket where it said nothing.
fn words_only(md: &Md, key: &str, card: &ReplyCard, path: &Path) -> AnyElement {
    if card.words.trim().is_empty() {
        let line = format!("[g2:{}]", card.ticket);
        return line_of(md, key, &[Inline::Text(&line)], path);
    }
    let path = path.inside(key.to_owned(), Kind::Block);
    div()
        .debug_selector(|| "g2-words-only".into())
        .min_w_0()
        .p(px(16.))
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .shadow(super::reply_visuals::tile_shadow())
        .child(Way::of(&card.words).drawn(lines(md, key, &card.words, &path)))
        .into_any_element()
}

/// The lines of `words`, each to be picked from, at the depth it is written at.
fn lines(md: &Md, key: &str, words: &str, path: &Path) -> AnyElement {
    let lines = words.lines().enumerate().map(|(i, line)| {
        let text = line.trim_start();
        let depth = (line.len() - text.len()) as f32 / 2.;
        div().min_w_0().pl(px(12. * depth.min(8.))).child(said(
            md,
            path,
            Kind::Block,
            format!("{key}-words-{i}"),
            text.to_owned(),
        ))
    });
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_size(px(12.5))
        .line_height(relative(1.6))
        .children(lines)
        .into_any_element()
}

/// The colors of a card: its theme's, which one with something drawn or played alone has (the ink its text was checked
/// on, where it names none), and the screen's for the others.
fn palette(root: &g2rusl::tree::Card) -> Palette {
    root.theme.map_or_else(Palette::of_the_screen, Palette::of)
}

/// A card in its frame, with what is under it.
fn frame(md: &Md, reply: &Reply, key: &str, card: &Rc<Card>, path: &Path) -> AnyElement {
    let tree = card.draw();
    let Some(root) = layout::card(&tree) else {
        return div().into_any_element();
    };
    #[cfg(all(test, target_os = "linux"))]
    card.selectors.borrow_mut().clear();
    let path = path.inside(key.to_owned(), Kind::Block);
    let width = card.width(key);
    let pad = if width <= NARROW { NARROW_ROOM } else { ROOM };
    let room = (width - 2. - 2. * pad).max(0.);
    let groups = layout::groups(&tree);
    let wide = width >= layout::WIDE;
    let beside = wide && groups.iter().any(|group| group.kind == Group::Picture);
    let sides = if beside { layout::beside(room) } else { (room, room) };
    let sent = card.is_sent();
    let ui = Ui {
        card,
        md,
        reply,
        key,
        path: &path,
        colors: palette(root),
        tree: tree.clone(),
        room: Cell::new(sides.1),
        pad: if beside { 0. } else { pad },
        beside,
        edge: pad,
        columns: wide && !beside,
        narrow: width <= 400.,
        sent,
        way: Way::of(&card.source()),
        answered: Cell::default(),
        ids: RefCell::default(),
        counts: RefCell::default(),
    };

    // First, so that the clocks are on before what they move is drawn.
    let clock = clock(&ui);
    let title = div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            ui.mark(div(), "g2-title")
                .min_w_0()
                .text_size(px(18.))
                .line_height(relative(1.4))
                .font_weight(FontWeight::BOLD)
                .child(ui.said(Kind::Paragraph, "title", root.title.to_string())),
        )
        .children(root.caption.as_ref().map(|caption| {
            div().text_size(px(13.)).text_color(ui.colors.soft).child(ui.said(
                Kind::Paragraph,
                "caption",
                caption.to_string(),
            ))
        }));
    ui.room.set(sides.0);
    let pictures: Vec<AnyElement> = (groups.iter())
        .filter(|group| group.kind == Group::Picture)
        .flat_map(|group| group.nodes.iter().map(|&id| ui.node(id)))
        .collect();
    ui.room.set(sides.1);
    let gap = if beside { BESIDE_PICTURE } else { GROUPS };
    let rest: Vec<AnyElement> = (groups.iter())
        .filter(|group| group.kind != Group::Picture)
        .map(|group| group_of(&ui, group.kind, &group.nodes))
        .collect();
    let has_rest = !rest.is_empty();
    let rest = |ui: &Ui, with: Option<AnyElement>| {
        ui.mark(div(), "g2-rest")
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(gap))
            .children(with)
            .children(rest)
    };
    let picture = |ui: &Ui| {
        ui.mark(div(), "g2-picture")
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(gap))
            .when(sent, |picture| picture.opacity(0.5))
            .children(pictures)
    };
    let flow = if beside {
        div()
            .flex()
            .items_center()
            .gap(px(layout::BESIDE))
            .child(Aside {
                picture: picture(&ui).flex_none().w(px(sides.0)).into_any_element(),
                edge: pad,
            })
            .child(rest(&ui, Some(title.into_any_element())).flex_1())
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(gap))
            .child(title)
            .when(groups.iter().any(|group| group.kind == Group::Picture), |flow| {
                flow.child(picture(&ui))
            })
            .when(has_rest, |flow| flow.child(rest(&ui, None)))
    };

    let colors = ui.colors;
    let shell = SpotlightCard::new(SharedString::from(format!("{key}-g2-shell")))
        .light_on_border(true)
        .spotlight_color(gpui::transparent_black())
        .metrics(|m| {
            m.radius = px(RADIUS_2XL);
            m.face_radius = px(RADIUS_2XL - 1.);
            m.border_light_size = 260.;
            m.fade = 0.7;
        })
        .colors(move |c| {
            c.background = colors.ground;
            c.border = colors.line;
            c.border_light = colors.accent.opacity(0.85);
        })
        .p(px(pad))
        .text_size(px(14.))
        .line_height(relative(1.55))
        .text_color(colors.ink)
        .child(flow);
    let shell = ui.mark(div(), "g2-card").relative().min_w_0().child(shell).child(clock);
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .child(ui.way.drawn(shell))
        .child(under(&ui, root))
        .when(reply.detail.toggled.contains(&words_key(key)), |card| {
            card.child(
                div()
                    .debug_selector(|| "g2-shown-words".into())
                    .mt(px(8.))
                    .p(px(16.))
                    .rounded(px(RADIUS_XL))
                    .bg(BACKGROUND())
                    .child(ui.way.drawn(lines(md, key, &ui.card.words(), &path))),
            )
        })
        .into_any_element()
}

/// What goes on over a card while it is seen, which draws nothing: its clocks, and what it shows of now. It also tells
/// how wide the card is.
fn clock(ui: &Ui) -> AnyElement {
    let (card, root) = (ui.card.clone(), ui.reply.cx.weak_entity());
    card.root.replace(Some(root.clone()));
    let id = SharedString::from(format!("{}-g2-clock", ui.key));
    let shown_at = SharedString::from(format!("{}-g2-shown", ui.key));
    let over = Motion::new(id, Animation::new(STILL), move |_| {
        let (card, root, shown_at) = (card.clone(), root.clone(), shown_at.clone());
        canvas(
            move |_, window, cx| {
                card.show(shown_at, window, cx);
                card.frame(window, cx);
                live::look(&card, &root, cx);
            },
            |_, (), _, _| {},
        )
        .size_full()
        .into_any_element()
    })
    .reduced_to(1.);
    let (card, at) = (ui.card.clone(), SharedString::from(ui.key.to_owned()));
    div()
        .absolute()
        .inset_0()
        .child(
            // In the conversation, whose frames are its view's.
            canvas(
                move |bounds, window, cx| {
                    card.view.set(Some(window.current_view()));
                    card.drawn_at(&at, bounds.size.width.into(), cx);
                },
                |_, (), _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(place(over, ui.md.layer))
        .into_any_element()
}

/// How long what is drawn over the conversation moves on its own: it asks for the frames it needs itself.
const STILL: std::time::Duration = std::time::Duration::from_millis(1);

/// The parts `nodes` of a card, which are of a `kind`.
fn group_of(ui: &Ui, kind: Group, nodes: &[NodeId]) -> AnyElement {
    let gap = if ui.beside { BESIDE_PICTURE } else { IN_GROUP };
    let columns = kind == Group::Sliders && ui.columns && nodes.len() > 1;
    let room = ui.room.get();
    if columns {
        ui.room.set((room - layout::COLUMNS) / 2.);
    }
    let parts: Vec<AnyElement> = nodes.iter().map(|&id| ui.node(id)).collect();
    let column = ui.room.replace(room);
    let group = div().min_w_0().flex();
    let group = if columns {
        let parts = parts.into_iter().map(move |part| div().w(px(column)).child(part));
        group
            .flex_wrap()
            .gap_x(px(layout::COLUMNS))
            .gap_y(px(gap))
            .children(parts)
    } else if kind == Group::Actions {
        // A reset has no edge: its words begin where the parts over it do.
        let first = nodes.first().and_then(|&id| ui.tree.node(id)).map(|node| &node.part);
        let bare = matches!(first, Some(Part::Reset(_))) && !ui.sent;
        group
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .when(bare, |group| group.ml(px(-send::BARE)))
            .children(parts)
    } else {
        group.flex_col().gap(px(gap)).children(parts)
    };
    group
        .when(ui.sent && kind != Group::Actions, |group| group.opacity(0.5))
        .into_any_element()
}

/// The key under which a card keeps its words shown.
fn words_key(key: &str) -> String {
    format!("{key}-g2-words-open")
}

/// Under a card, as under a figure: what became of its message where no button of it says so, why it stands, why a pull
/// request is not read, where its numbers come from, 「文で見る」 and 「G2RUSL をコピー」.
fn under(ui: &Ui, root: &g2rusl::tree::Card) -> AnyElement {
    let (md, reply, key) = (ui.md, ui.reply, ui.key);
    let open = reply.detail.toggled.contains(&words_key(key));
    let copied = md.copied == Some(key);
    let trouble = (ui.card.trouble()).map(|why| {
        let why = says::stopped(&why);
        ("g2-trouble", i18n::text_with("g2rusl-stopped", [("why", why.into())]))
    });
    let live = (ui.card.live.trouble.get()).map(|why| ("g2-live", why.text()));
    let unsaid = !ui.answered.get();
    let sent = (unsaid && ui.sent).then(|| {
        ui.mark(div(), "g2-sent")
            .w_full()
            .flex()
            .items_center()
            .gap(px(4.))
            .text_color(rgb(EMERALD_TEXT))
            .child(icon("check", 14., rgb(EMERALD)))
            .child(send::sent())
    });
    let error = (ui.card.error())
        .filter(|_| unsaid && !ui.sent)
        .map(|why| ("g2-error", why.text().to_string()));
    let troubles = (error.into_iter().chain(trouble).chain(live)).map(|(selector, why)| {
        div()
            .debug_selector(move || selector.into())
            .w_full()
            .min_w_0()
            .text_color(rgb(AMBER_TEXT))
            .child(said(md, ui.path, Kind::Block, format!("{key}-{selector}"), why))
    });
    div()
        .mt(px(6.))
        .px(px(4.))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .text_size(px(11.5))
        .text_color(MUTED_FG())
        .children(sent)
        .children(troubles)
        .children(root.source.as_ref().map(|source| {
            let source = format!("{}{source}", i18n::text("visuals-source"));
            div()
                .min_w_0()
                .child(said(md, ui.path, Kind::Block, format!("{key}-source"), source))
        }))
        .child(
            ui.held(div())
                .ml_auto()
                .flex()
                .items_center()
                .child({
                    let toggle = words_key(key);
                    action(
                        (format!("{key}-g2-show-words"), "g2-show-words"),
                        ("file-text", None),
                        if open {
                            i18n::text("g2rusl-hide-words")
                        } else {
                            i18n::text("g2rusl-show-words")
                        }
                        .into(),
                        reply,
                        move |root, _, cx| root.toggle_fold(&toggle, cx),
                    )
                })
                .child({
                    let (copy_key, card) = (key.to_owned(), ui.card.clone());
                    let mark = if copied {
                        ("check", Some(rgb(EMERALD).into()))
                    } else {
                        ("copy", None)
                    };
                    action(
                        (format!("{key}-g2-copy"), "g2-copy"),
                        mark,
                        if copied {
                            i18n::text("visuals-json-copied")
                        } else {
                            i18n::text("g2rusl-copy")
                        }
                        .into(),
                        reply,
                        move |root, _, cx| root.copy_code(&copy_key, &card.source(), JSON_COPIED_FOR, cx),
                    )
                }),
        )
        .into_any_element()
}

/// The cards a message was sent from before, as the settings keep them.
pub(super) fn remember(sent: &[String]) {
    card::remember(sent);
}

/// What became of the message the card `sender` of `session` sent, where it is one of these: `error`, why it was not
/// sent. Once it was, the settings keep that it was.
pub(super) fn sent(
    root: &mut Root,
    session: &(String, String),
    sender: &str,
    error: Option<&NotSent>,
    cx: &mut Context<Root>,
) {
    let Some(answered) = card::answered(session, sender, error.map(says::Unsent::from), cx) else {
        return;
    };
    if let Some(card) = answered.sent
        && let Err(e) = root.save_config(|config| card::note_sent(&mut config.sent_cards, card))
    {
        eprintln!("カードから送った印を設定に書けませんでした。アプリを起動し直すと、送る前に戻って見えます: {e}");
    }
    if let Some(card) = answered.card {
        card.redraw(cx);
    }
}
