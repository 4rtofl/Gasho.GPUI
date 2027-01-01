// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The boards of a view: columns of cards, scrolled sideways, whose cards are carried to a place of any column, dragged
//! or by the keys (Space or Enter lifts the card with the focus, the arrows carry it, Space or Enter puts it down, and
//! Esc has it back), or moved by one place at once with Alt and an arrow. While one is carried it is drawn where it
//! would be put; once it is, its part is told ([`gasho_gpui::plugin_tree::ViewState::move_event`]), and the board is its
//! tree's again as the part answers. The edge of a column is dragged, or moved by the arrows, to change its width, which
//! this device keeps ([`gasho_gpui::plugin_drafts::Widths`]).

use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::plugin_drafts::{Columns, column_width};
use gasho_gpui::plugin_tree::{BoardColumn, NodeId, Part, Tree, drawn};
use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, DragMoveEvent, FontWeight, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Window, canvas, div, fill, prelude::*, px,
};

use super::super::anim::{GroupHoverExt, HoverColorsExt};
use super::super::focus_ring::{FocusRingExt, focus_visible};
use super::super::markdown_view::sideways_only;
use super::super::reading;
use super::super::scrollbar::ScrollbarsExt;
use super::super::theme::*;
use super::super::tooltip;
use super::super::touch::{ScrollsAcross as _, ScrollsDown as _};
use super::entries::Dragged;
use super::layout::filling;
use super::{Act, Drawing};

/// How wide a column is (gasho-web's `w-64`).
const COLUMN: u32 = 256;
/// How far an arrow moves the edge of a column; with Shift, that many times as far.
const STEP: f32 = 16.;
const FAR: f32 = 4.;
/// How wide the line along the edge of a column is.
const EDGE_LINE: f32 = 2.;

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

/// What is done to the edge of a column.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::ui) enum Pull {
    /// It was pressed there, for the time of that number in a row: the second takes the column back to its own width.
    Press(Pixels, usize),
    /// The pointer that dragged it is there now.
    To(Pixels),
    LetGo,
    /// A key moved it that far.
    By(f32),
}

/// The edge of a column as it is dragged.
#[derive(Clone, PartialEq, Debug)]
pub(in crate::ui) struct Pulled {
    /// The node of its board, by its key, and the column.
    pub(in crate::ui) board: String,
    pub(in crate::ui) column: String,
    /// Where it was pressed.
    pub(in crate::ui) x: Pixels,
    /// How wide the column was then, and is now.
    pub(in crate::ui) from: u32,
    pub(in crate::ui) to: u32,
}

/// How wide `column` is where nobody drags its edge: as the person made it (`own`, those of its board), or its plugin
/// says, or else as all are.
pub(in crate::ui) fn wide(column: &BoardColumn, own: Option<&Columns>) -> u32 {
    let own = own.and_then(|own| own.get(&column.id)).copied();
    (own.or(column.width)).map_or(COLUMN, |width| column_width(width as f32))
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

impl Way {
    /// That of the arrow `key`.
    fn of(key: &str) -> Option<Self> {
        Some(match reading::along(key) {
            "left" => Self::Left,
            "right" => Self::Right,
            "up" => Self::Up,
            "down" => Self::Down,
            _ => return None,
        })
    }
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
        let (scroll, tall) = (self.kept.scroll_of(key, 0), self.tall(id));
        let lifted = carried.as_ref().is_some_and(|carried| carried.by == By::Keys);
        let columns = (columns.iter().zip(&cards).enumerate())
            .map(|(at, (column, cards))| self.board_column(id, at, column, cards, carried.as_ref(), moves, cx));
        let board = filling(div().id(self.id("board", id)), tall)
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
        filling(div(), tall)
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
                        .child(i18n::text("plugins-view-board-keys")),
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
        let (key, tall) = (self.tree.state_key(id), self.tall(id));
        let pulled = (self.kept.pulled.borrow().as_ref())
            .filter(|pulled| pulled.board == key && pulled.column == column.id)
            .map(|pulled| pulled.to);
        let width = pulled.unwrap_or_else(|| wide(column, self.columns.get(&id)));
        let shown = if tall {
            let scroll = self.kept.column_scroll(key, &column.id);
            // The ring of a card is outside it: it has some room.
            let cards = div()
                .flex_none()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .px(px(4.))
                .py(px(2.))
                .children(shown);
            let cards = div()
                .id(self.id(&format!("cards{at}"), id))
                .flex_1()
                .min_h_0()
                .mx(px(-4.))
                .flex()
                .flex_col()
                .scroll_down()
                .track_scroll(&scroll)
                .child(cards)
                .scrollbars()
                .handle(&scroll);
            vec![cards.into_any_element()]
        } else {
            shown
        };
        let head = div()
            .id(self.id(&format!("head{at}"), id))
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(4.))
            .tw_text_xs_by(self.scale)
            .font_weight(FontWeight::MEDIUM)
            .text_color(MUTED_FG())
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .children(column.icon.as_ref().and_then(|icon| self.tone_icon(id, icon, 14.)))
                    .child(div().min_w_0().truncate().child(column.title.clone())),
            )
            .child(
                div().flex_none().child(
                    column
                        .count
                        .map_or_else(|| cards.len().to_string(), |count| count.to_string()),
                ),
            )
            .when_some(column.hint.clone(), |head, hint| head.tooltip(tooltip::text(hint)));
        div()
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .w(px(width as f32))
            .when(tall, |b| b.min_h_0().max_h_full())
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
                    .flex_none()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(head)
                    .when(!column.trailing.is_empty(), |line| {
                        line.child(self.at_the_end(&column.trailing, cx))
                    }),
            )
            .children(shown)
            .child(self.column_edge(id, at, pulled.is_some(), cx))
            .when(moves && !self.waits(id), |b| {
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

    /// The edge of the column `at` of the board `id`, on its right, being dragged or not.
    fn column_edge(&self, id: NodeId, at: usize, pulled: bool, cx: &App) -> AnyElement {
        let what = format!("edge{at}");
        let stop = self.stop(&what, id, cx);
        let group = self.id(&what, id);
        let (focus, own) = (stop.focus.clone(), stop.focus.clone());
        let (press, keys, drag) = (self.act.clone(), self.act.clone(), self.act.clone());
        let over = canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                if focus_visible(&own, window, cx) {
                    let mut line = bounds;
                    line.origin.x += (bounds.size.width - px(EDGE_LINE)) / 2.;
                    line.size.width = px(EDGE_LINE);
                    window.paint_quad(fill(line, RING()));
                }
                if !pulled {
                    return;
                }
                // Wherever the pointer goes meanwhile.
                let to = drag.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let held = event.pressed_button == Some(MouseButton::Left);
                        let pull = if held { Pull::To(event.position.x) } else { Pull::LetGo };
                        to(Act::Pull(id, at, pull), cx);
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        drag(Act::Pull(id, at, Pull::LetGo), cx);
                    }
                });
            },
        );
        stop.drawn(div().id(group.clone()))
            .absolute()
            .top(px(8.))
            .bottom(px(8.))
            .right(px(-8.))
            .w(px(10.))
            .flex()
            .justify_center()
            .track_focus(&stop.focus)
            .cursor(CursorStyle::ResizeLeftRight)
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                window.focus(&focus, cx);
                press(Act::Pull(id, at, Pull::Press(event.position.x, event.click_count)), cx);
                cx.stop_propagation();
            })
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                let m = event.keystroke.modifiers;
                let towards = match reading::along(&event.keystroke.key) {
                    "left" => -STEP,
                    "right" => STEP,
                    _ => return,
                };
                if m.alt || m.control || m.platform {
                    return;
                }
                let by = if m.shift { towards * FAR } else { towards };
                keys(Act::Pull(id, at, Pull::By(by)), cx);
                cx.stop_propagation();
            })
            .child(
                div()
                    .h_full()
                    .w(px(EDGE_LINE))
                    .rounded_full()
                    .when(pulled, |line| line.bg(border_hover()))
                    .group_hover_now(group.clone(), |line| line.bg(border_hover())),
            )
            .child(over.absolute().inset_0())
            .hover_group(group)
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
        // A card of the tree's has a frame of its own; one that is pressed has the focus itself.
        let (framed, pressed) = match &self.tree.nodes[id].part {
            Part::Card { press, menu, .. } => (true, press.is_some() || menu.is_some()),
            _ => (false, false),
        };
        let look = div()
            .id(self.id("card", id))
            .min_w_0()
            .w_full()
            .map(|look| {
                if framed {
                    return look.rounded(px(RADIUS_XL));
                }
                look.p(px(8.))
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(if here.is_some() { PRIMARY() } else { border() })
                    .bg(SURFACE())
            })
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
        let (shifts, shifted) = (self.act.clone(), key.clone());
        let look = stop
            .drawn(look)
            .when(!pressed, |look| look.track_focus(&stop.focus))
            // From what has the focus in it too.
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                let m = event.keystroke.modifiers;
                let Some(way) = Way::of(&event.keystroke.key).filter(|_| m.alt && m.number_of_modifiers() == 1) else {
                    return;
                };
                shifts(Act::ShiftCard(board, shifted.clone(), way), cx);
                cx.stop_propagation();
            })
            // None is carried while the one before it is not answered.
            .when(!self.waits(board), |look| {
                look.cursor(CursorStyle::OpenHand)
                    .on_drag(card, move |card: &Card, _, _, cx| {
                        let name = of.first_text(id).unwrap_or_else(|| card.card.clone());
                        cx.new(|_| Dragged(name.into()))
                    })
                    .on_key_down(move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                        // The keys of a button in the card are its own.
                        if pressed || !focus.is_focused(window) || event.keystroke.modifiers.modified() {
                            return;
                        }
                        let does = match (event.keystroke.key.as_str(), Way::of(&event.keystroke.key)) {
                            ("enter" | "space", _) if event.is_held => None,
                            ("enter" | "space", _) if lifted => Some(Act::PutCard(board)),
                            ("enter" | "space", _) => Some(Act::LiftCard(board, key.clone())),
                            (_, Some(way)) if lifted => Some(Act::CarryCard(board, way)),
                            _ => return,
                        };
                        if let Some(does) = does {
                            act(does, cx);
                        }
                        cx.stop_propagation();
                    })
            });
        if pressed {
            return look.into_any_element();
        }
        look.focus_ring(Some(&stop.focus)).into_any_element()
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
