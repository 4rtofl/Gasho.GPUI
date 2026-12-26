// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The boards of a view: columns of cards, scrolled sideways, whose cards are carried to a place of any column, dragged
//! or by the keys (Space or Enter lifts the card with the focus, the arrows carry it, Space or Enter puts it down, and
//! Esc has it back). While one is carried it is drawn where it would be put; once it is, its part is told
//! ([`gasho_gpui::plugin_tree::ViewState::move_event`]), and the board is its tree's again as the part answers.

use std::rc::Rc;

use gasho_gpui::plugin_tree::{BoardColumn, NodeId, Tree, drawn};
use gpui::{
    AnyElement, App, CursorStyle, DragMoveEvent, FontWeight, KeyDownEvent, SharedString, Window, div, prelude::*, px,
};

use super::super::focus_ring::FocusRingExt;
use super::super::markdown_view::sideways_only;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::touch::ScrollsAcross as _;
use super::entries::Dragged;
use super::{Act, Drawing};

/// How wide a column is (gasho-web's `w-64`).
const COLUMN: f32 = 256.;

/// What a card is carried by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ui) enum By {
    Pointer,
    Keys,
    /// It was put down, and its part has not answered.
    Done,
}

/// The card carried in a view.
#[derive(Clone, PartialEq, Debug)]
pub(in crate::ui) struct Carried {
    /// The node of its board, by its key, and its own key.
    pub(in crate::ui) board: String,
    pub(in crate::ui) card: String,
    /// The column it is over, and its place there among the others.
    pub(in crate::ui) to: (usize, usize),
    pub(in crate::ui) by: By,
}

/// A card as it is dragged.
struct Card {
    /// The view it is in, by its key, and its board.
    view: SharedString,
    board: String,
    card: String,
}

/// Which way an arrow carries a card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::ui) enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// The place a card at `to` of the board `id` goes to with an arrow: in the column beside, as far down as it was, or
/// one up or down.
pub(in crate::ui) fn carried_on(tree: &Tree, id: NodeId, card: &str, to: (usize, usize), way: Way) -> (usize, usize) {
    let others: Vec<usize> = (tree.cards_with(id, card, to).iter().enumerate())
        .map(|(column, cards)| cards.len() - usize::from(column == to.0))
        .collect();
    let last = others.len().saturating_sub(1);
    let column = match way {
        Way::Left => to.0.saturating_sub(1),
        Way::Right => (to.0 + 1).min(last),
        Way::Up | Way::Down => to.0,
    };
    let index = match way {
        Way::Up => to.1.saturating_sub(1),
        Way::Down => to.1 + 1,
        Way::Left | Way::Right => to.1,
    };
    (column, index.min(others.get(column).copied().unwrap_or(0)))
}

impl Drawing {
    pub(super) fn board(self: &Rc<Self>, id: NodeId, columns: &[BoardColumn], moves: bool, cx: &App) -> AnyElement {
        let key = self.tree.state_key(id);
        let carried = self.kept.carried.borrow().clone().filter(|carried| {
            carried.board == key
                && match carried.by {
                    By::Pointer => cx.has_active_drag(),
                    // The card is let go of as the keys leave it.
                    By::Keys => (self.focused).is_some_and(|at| self.card_key(at) == Some(&carried.card)),
                    By::Done => true,
                }
        });
        let cards = match &carried {
            Some(Carried { card, to, .. }) => self.tree.cards_with(id, card, *to),
            None => columns.iter().map(|column| column.cards.clone()).collect(),
        };
        let scroll = self.kept.scroll_of(key, 0);
        let lifted = carried.as_ref().is_some_and(|carried| carried.by == By::Keys);
        let columns = (columns.iter().zip(&cards).enumerate())
            .map(|(at, (column, cards))| self.board_column(id, at, column, cards, carried.as_ref(), moves, cx));
        let board = div()
            .id(self.id("board", id))
            .min_w_0()
            .w_full()
            .flex()
            .gap(px(12.))
            .scroll_across()
            .track_scroll(&scroll)
            .map(sideways_only)
            .children(columns)
            .scrollbars()
            .handle(&scroll);
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(board)
            .when(lifted, |b| {
                b.child(
                    div()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child("矢印キーで動かし、Enter で置きます。Esc で戻します。"),
                )
            })
            .into_any_element()
    }

    fn card_key(&self, id: NodeId) -> Option<&String> {
        self.tree.nodes.get(id)?.key.as_ref()
    }

    /// The first text the node `id` shows.
    fn first_text(&self, id: NodeId) -> Option<String> {
        drawn(&self.tree, &self.state, &|_, _| String::new())
            .into_iter()
            .filter(|part| part.id == id || self.tree.holding(part.id).any(|at| at == id))
            .find_map(|part| part.texts.into_iter().find(|text| !text.is_empty()))
    }

    #[allow(clippy::too_many_arguments)]
    fn board_column(
        self: &Rc<Self>,
        id: NodeId,
        at: usize,
        column: &BoardColumn,
        cards: &[NodeId],
        carried: Option<&Carried>,
        moves: bool,
        cx: &App,
    ) -> AnyElement {
        let over = carried.is_some_and(|carried| carried.to.0 == at);
        let shown: Vec<_> = (cards.iter())
            .map(|&card| self.board_card(id, card, carried, moves, cx))
            .collect();
        let selector = format!("board-column-{}", column.id);
        div()
            .debug_selector(move || selector)
            .flex_none()
            .w(px(COLUMN))
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(8.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(if over { PRIMARY() } else { border() })
            .bg(alpha(SURFACE_RAISED(), if over { 0xb3 } else { 0x66 }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(4.))
                    .tw_text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(MUTED_FG())
                    .child(div().min_w_0().truncate().child(column.title.clone()))
                    .child(div().flex_none().child(cards.len().to_string())),
            )
            .children(shown)
            .when(moves && !self.busy, |b| {
                let places: Vec<_> = (cards.iter())
                    .filter_map(|&card| Some((self.card_key(card)?.clone(), self.stop("card", card, cx))))
                    .collect();
                let (view, board) = (self.key.clone(), self.tree.state_key(id).to_owned());
                let ours = move |card: &Card| card.view == view && card.board == board;
                let (mine, act) = (ours.clone(), self.act.clone());
                b.on_drag_move::<Card>(move |event: &DragMoveEvent<Card>, _, cx| {
                    let card = event.drag(cx);
                    if !mine(card) {
                        return;
                    }
                    let card = card.card.clone();
                    let y = event.event.position.y;
                    let index = event.bounds.contains(&event.event.position).then(|| {
                        (places.iter())
                            .filter(|(key, stop)| *key != card && stop.bounds().center().y < y)
                            .count()
                    });
                    act(
                        Act::CardOver {
                            board: id,
                            card,
                            column: at,
                            index,
                        },
                        cx,
                    );
                })
                .on_drop::<Card>({
                    let act = self.act.clone();
                    move |card: &Card, _, cx| {
                        if ours(card) {
                            act(Act::PutCard(id), cx);
                        }
                    }
                })
            })
            .into_any_element()
    }

    fn board_card(
        self: &Rc<Self>,
        board: NodeId,
        id: NodeId,
        carried: Option<&Carried>,
        moves: bool,
        cx: &App,
    ) -> AnyElement {
        let key = self.card_key(id).cloned();
        let here = carried.filter(|carried| Some(&carried.card) == key.as_ref());
        let look = div()
            .id(self.id("card", id))
            .min_w_0()
            .w_full()
            .p(px(8.))
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(if here.is_some() { PRIMARY() } else { border() })
            .bg(SURFACE())
            .when(here.is_some(), |b| b.opacity(0.7))
            .child(self.node(id, cx));
        let stop = self.stop("card", id, cx);
        // Only a card with a key can be told of.
        let Some(key) = key.filter(|_| moves) else {
            return stop.drawn(look).into_any_element();
        };
        let lifted = here.is_some_and(|carried| carried.by == By::Keys);
        let card = Card {
            view: self.key.clone(),
            board: self.tree.state_key(board).to_owned(),
            card: key.clone(),
        };
        let (of, act, focus) = (self.clone(), self.act.clone(), stop.focus.clone());
        stop.drawn(look)
            .track_focus(&stop.focus)
            // None is carried while the one before it is not answered.
            .when(!self.busy, |look| {
                look.cursor(CursorStyle::OpenHand)
                    .on_drag(card, move |card: &Card, _, _, cx| {
                        let name = of.first_text(id).unwrap_or_else(|| card.card.clone());
                        cx.new(|_| Dragged(name.into()))
                    })
                    .on_key_down(move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                        // The keys of a button in the card are its own.
                        if !focus.is_focused(window) || event.keystroke.modifiers.modified() {
                            return;
                        }
                        let does = match event.keystroke.key.as_str() {
                            "enter" | "space" if event.is_held => None,
                            "enter" | "space" if lifted => Some(Act::PutCard(board)),
                            "enter" | "space" => Some(Act::LiftCard(board, key.clone())),
                            "left" if lifted => Some(Act::CarryCard(board, Way::Left)),
                            "right" if lifted => Some(Act::CarryCard(board, Way::Right)),
                            "up" if lifted => Some(Act::CarryCard(board, Way::Up)),
                            "down" if lifted => Some(Act::CarryCard(board, Way::Down)),
                            _ => return,
                        };
                        if let Some(does) = does {
                            act(does, cx);
                        }
                        cx.stop_propagation();
                    })
            })
            .focus_ring(Some(&stop.focus))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn the_arrows_carry_a_card_within_the_board() {
        let card = |key: &str| -> Value { json!({"key": key, "part": {"tag": "divider"}}) };
        let columns = json!([{"id": "x", "title": "x", "cards": [0, 1]}, {"id": "y", "title": "y", "cards": []}]);
        let tree = Tree::from_json(&json!({"nodes": [card("a"), card("b"),
            {"key": "bd", "part": {"tag": "board", "val": {"columns": columns, "onMove": "m"}}}]}))
        .unwrap();
        let on = |to, way| carried_on(&tree, 2, "a", to, way);
        assert_eq!(on((0, 0), Way::Down), (0, 1));
        assert_eq!(on((0, 1), Way::Down), (0, 1), "one other is there");
        assert_eq!(on((0, 1), Way::Right), (1, 0), "none is there");
        assert_eq!(on((1, 0), Way::Right), (1, 0));
        assert_eq!(on((1, 0), Way::Left), (0, 0));
        assert_eq!(on((0, 0), Way::Up), (0, 0));
    }
}
