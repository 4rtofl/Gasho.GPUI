// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The rows of the conversation shown whole, made only where they are in view (4rtofl/Gasho.Epic#2147): a long one is
//! scrolled as lightly as a short one.
//!
//! The conversation is drawn whole, as ever, each time something its rows are as high by changes, and while what is done
//! in it goes by all of its rows. It is measured then, and drawn in part from then on, as it is scrolled: a row is left
//! out for a [`LeftOut`] as high, a child of the scroll box as the row is, which makes the row where it comes into view.
//! It does so as it is placed in the frame, after all that scrolls the box, so that no row is ever missing from the view.

use std::collections::BTreeSet;
use std::time::Duration;

use gasho_gpui::github_refs;
use gpui::{RenderImage, Size, Style, WeakEntity};

use super::view::Kept;
use super::*;

/// How long after a change the rows are taken to be as high as they stay: what opens and closes in them moves for less.
const SETTLES: Duration = Duration::from_secs(1);

/// How far out of view a row is made: what is drawn around it (a card's ring, a control's) shows there.
const AROUND: Pixels = px(24.);

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// How many rows were made, in view or not.
    pub(in crate::ui) static MADE: Cell<usize> = const { Cell::new(0) };
}

/// What the rows are as high by.
#[derive(PartialEq)]
pub(in crate::ui) struct HighBy {
    pub(super) version: Version,
    pub(super) layout: Layout,
    pub(super) toggled: u64,
    pub(super) media: u64,
    pub(super) reply_cards: u64,
    pub(super) copied: Option<String>,
    pub(super) chat_text_size: u16,
    pub(super) files: Files,
    pub(super) reading: github_refs::Reading,
    pub(super) cwd: Option<String>,
    pub(super) github_refs: Kept<github_refs::RefCache>,
    pub(super) ref_avatars: Kept<HashMap<String, Arc<RenderImage>>>,
    /// What the headers of the cards say: the model, who answers, and with which mark.
    pub(super) cards: Option<(Option<SharedString>, SharedString, SharedString)>,
    /// The room the conversation has, and the window's.
    pub(super) room: Size<Pixels>,
    pub(super) window: Size<Pixels>,
    pub(super) rem: Pixels,
    pub(super) scale_factor: f32,
}

/// What is known of the rows from one drawing of the conversation to the next.
#[derive(Clone, Default)]
pub(in crate::ui) struct RowHeights(Rc<RefCell<State>>);

#[derive(Default)]
struct State {
    by: Option<HighBy>,
    /// When that changed.
    since: Option<Instant>,
    /// It was drawn whole before, and nothing changed since: all of its rows are at least in their second frame, in which
    /// what gives up a scrollbar's room has.
    whole: bool,
    /// The drawing going on measures it.
    measures: bool,
    measured: Option<Rc<Measured>>,
    /// The rows that turned out otherwise than they were measured: they are not left out.
    restless: BTreeSet<usize>,
    /// How far the box was scrolled as the rows were placed last.
    scrolled: Pixels,
}

struct Measured {
    heights: Vec<Pixels>,
    /// Whether each is the same whenever it is made ([`still`]).
    still: Vec<bool>,
    /// Whether text to be picked is drawn in each, as of a line across alone it is not.
    texts: Vec<bool>,
    /// Those with a card, in order: Tab comes to each of these, whatever is in it.
    cards: Vec<usize>,
}

/// The rows left out of a drawing of the conversation.
pub(in crate::ui) struct InPart {
    measured: Rc<Measured>,
    out: Vec<bool>,
}

impl InPart {
    /// How high the row is that is left out in its place, if it is, and whether it has text.
    pub(super) fn left_out(&self, row: usize) -> Option<(Pixels, bool)> {
        (self.out.get(row) == Some(&true)).then(|| (self.measured.heights[row], self.measured.texts[row]))
    }
}

impl RowHeights {
    /// How the conversation is drawn now, at `now`: in part, but for the rows that are not to be left out, among them those
    /// something of which is `held` that far down the window (it has the focus, a pick starts there, or its bar is held); or whole (none),
    /// where it is to be (`whole`) or was not measured since what its rows are as high by changed.
    pub(super) fn drawing(
        &self,
        by: HighBy,
        whole: bool,
        held: &[Pixels],
        scroll: &ScrollHandle,
        now: Instant,
    ) -> Option<InPart> {
        let mut state = self.0.borrow_mut();
        if state.by.as_ref() != Some(&by) {
            *state = State {
                by: Some(by),
                since: Some(now),
                scrolled: state.scrolled,
                ..State::default()
            };
        }
        let Some(measured) = state.measured.clone().filter(|_| !whole) else {
            let settled = (state.since).is_some_and(|since| now.saturating_duration_since(since) >= SETTLES);
            state.measures = state.measured.is_none() && state.whole && settled;
            state.whole = true;
            return None;
        };
        state.measures = false;
        state.whole = false;
        let cards = &measured.cards;
        let (Some(&first), Some(&last)) = (cards.first(), cards.last()) else {
            return None;
        };
        let mut out: Vec<bool> = (measured.still.iter().enumerate())
            .map(|(row, still)| *still && row > first && row < last && !state.restless.contains(&row))
            .collect();
        for &at in held {
            let Some(row) = row_at(scroll, at - state.scrolled, out.len()) else {
                continue;
            };
            // With those Tab goes on to from it, back and forth.
            let before = cards.partition_point(|card| *card < row);
            let after = cards.partition_point(|card| *card <= row);
            let from = before.checked_sub(1).map_or(0, |before| cards[before]);
            let to = cards.get(after).copied().unwrap_or(out.len() - 1);
            out[from..=to].fill(false);
        }
        Some(InPart { measured, out })
    }

    /// Forgets the rows, as the conversation is drawn otherwise: what they keep out of view is forgotten too.
    pub(super) fn forget(&self) {
        self.0.take();
    }

    /// Whether the drawing going on measures the rows.
    pub(super) fn measures(&self) -> bool {
        self.0.borrow().measures
    }

    /// Drawn after the box `scroll` scrolls: keeps where its rows were placed, and how high they are where `rows` has
    /// whether each is [`still`], and those with a card; `picks` has where their text was drawn.
    pub(super) fn placed(
        &self,
        scroll: ScrollHandle,
        picks: TextPicks,
        rows: Option<(Vec<bool>, Vec<usize>)>,
    ) -> impl IntoElement + use<> {
        let heights = self.0.clone();
        canvas(
            move |_, window, _| {
                let mut state = heights.borrow_mut();
                state.scrolled = scroll.offset().y;
                state.measured = match rows {
                    Some((still, cards)) => {
                        let gap = window.rem_size();
                        let texts = with_text(&scroll, still.len(), &picks.drawn_at());
                        measure(&scroll, still.len(), gap).map(|heights| {
                            Rc::new(Measured {
                                heights,
                                still,
                                texts,
                                cards,
                            })
                        })
                    }
                    None => state.measured.take(),
                };
            },
            |_, (), _, _| {},
        )
        .absolute()
    }

    /// The row turned out otherwise than it was measured.
    fn turned_out(&self, row: usize) {
        self.0.borrow_mut().restless.insert(row);
    }
}

/// How high each of the `rows` rows in `scroll`'s box is, by where the next begins, `gap` under it: so many rounded
/// heights would add up to another place than theirs. The rows are after the first child of the box, and others after
/// them.
fn measure(scroll: &ScrollHandle, rows: usize, gap: Pixels) -> Option<Vec<Pixels>> {
    let top = |child: usize| scroll.bounds_for_item(child).map(|bounds| bounds.top());
    (1..=rows)
        .map(|child| Some((top(child + 1)? - top(child)? - gap).max(px(0.))))
        .collect()
}

/// Which of the `rows` rows in `scroll`'s box have one of the pieces of text drawn `at` down the window: one that is not in
/// a row counts for that under it.
fn with_text(scroll: &ScrollHandle, rows: usize, at: &[Pixels]) -> Vec<bool> {
    let scrolled = scroll.offset().y;
    let ends: Vec<Pixels> = (1..=rows)
        .map(|child| (scroll.bounds_for_item(child)).map_or(px(0.), |bounds| bounds.bottom()))
        .collect();
    let mut with = vec![false; rows];
    for at in at {
        if let Some(row) = with.get_mut(ends.partition_point(|end| *end <= *at - scrolled)) {
            *row = true;
        }
    }
    with
}

/// The one of the `rows` rows in `scroll`'s box that is `at` down the window, with the box not scrolled.
fn row_at(scroll: &ScrollHandle, at: Pixels, rows: usize) -> Option<usize> {
    (0..rows)
        .find(|row| (scroll.bounds_for_item(row + 1)).is_some_and(|bounds| bounds.top() <= at && at < bounds.bottom()))
}

/// Whether each of the rows is still, and which of them have a card.
pub(super) fn told_apart(detail: &Detail, look: &RowLook) -> (Vec<bool>, Vec<usize>) {
    let rows = &look.rows.rows;
    let still = rows.iter().map(|row| still(row, detail, look)).collect();
    let cards = (rows.iter().enumerate())
        .filter(|(_, row)| matches!(row, Row::Card { .. }))
        .map(|(index, _)| index)
        .collect();
    (still, cards)
}

/// Whether `row` is the same whenever it is made, whatever happened while it was not: nothing in it moves, is read as it
/// is drawn, or keeps something of its own that a while out of the drawing would lose. Only what is known to be is.
fn still(row: &Row, detail: &Detail, look: &RowLook) -> bool {
    let entries = &detail.transcript().entries;
    let items = &look.rows.items;
    match (row, &look.cards) {
        (Row::Item(item), _) => still_item(&items[*item], false, entries, detail),
        (
            Row::Card {
                prompt,
                items: range,
                latest: false,
            },
            Some(cards),
        ) => {
            let turn = card_turn(detail, look, *prompt, &items[range.clone()], false);
            !turn.shows_working(cards)
                && detail.reply_cards.untouched(&turn.key)
                && !trial::lists_delegated(&turn, cards)
                && items[range.clone()]
                    .iter()
                    .all(|item| still_item(item, true, entries, detail))
        }
        _ => false,
    }
}

/// As [`still`], an item on a row of its own or `in_card`.
fn still_item(item: &Item, in_card: bool, entries: &[TranscriptEntry], detail: &Detail) -> bool {
    let closed = |key: &str| !detail.toggled.contains(key);
    let start = detail.transcript().start;
    match item {
        Item::Entry { entry: at, parts } => {
            let entry = &entries[*at];
            let number = start + *at as u64;
            entry.unreadable
                || entry.interrupted
                || parts.iter().all(|part| match part {
                    Part::Said(block) => match &entry.blocks[*block] {
                        TranscriptBlock::Text { text, cards } if entry.role == TranscriptRole::Assistant => {
                            let read = if in_card {
                                detail.transcript_cache.card_markdown(text)
                            } else {
                                detail.transcript_cache.markdown(text)
                            };
                            cards.is_empty() && !text.contains("[g2:") && still_blocks(&read)
                        }
                        TranscriptBlock::Text { text, .. } => (message_parts(text).iter()).all(|part| match part {
                            MessagePart::Text(text) => still_blocks(&detail.transcript_cache.user_markdown(text)),
                            MessagePart::Files(_) => false,
                        }),
                        _ => true,
                    },
                    Part::Call(call) => closed(&fold_key(number, call.at.block)),
                    Part::Result(block) => closed(&fold_key(number, *block)),
                    Part::Sent { .. } => false,
                })
        }
        Item::ToolRun { calls, .. } => calls.first().is_some_and(|call| {
            let first = start + call.at.entry as u64;
            closed(&tools_key(first, call.at.block))
        }),
        // What it printed is in a box that scrolls on its own.
        Item::Shell { output, .. } => output.is_none(),
        Item::Compaction { .. } => false,
    }
}

/// Whether nothing among `blocks` is a figure, a diagram or a picture.
fn still_blocks(blocks: &[Block]) -> bool {
    blocks.iter().all(|block| match block {
        Block::Heading { spans, .. } | Block::Paragraph(spans) => still_spans(spans),
        Block::CodeBlock { lang, .. } => lang != reply_visual::LANG && !markdown::is_mermaid(lang),
        Block::List(list) => list.items.iter().all(|item| still_blocks(&item.blocks)),
        Block::Quote(blocks) => still_blocks(blocks),
        Block::Table(table) => (table.head.iter().chain(table.rows.iter().flatten())).all(|cell| still_spans(cell)),
        Block::Rule | Block::Html(_) => true,
    })
}

fn still_spans(spans: &[markdown::Inline]) -> bool {
    use markdown::Inline;
    spans.iter().all(|span| match span {
        Inline::Text(_) | Inline::Break | Inline::Code(_) => true,
        Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) => still_spans(spans),
        Inline::Link { label, .. } => still_spans(label),
        Inline::Image { .. } => false,
    })
}

/// What the rows left out are made with, once they come into view.
pub(super) struct Makes {
    pub(super) root: WeakEntity<Root>,
    pub(super) look: RowLook,
    /// The text that comes after what is in view is drawn: a paragraph picked by a triple click goes on to its start.
    pub(super) text_after: Cell<bool>,
}

/// A row left out in its place, `height` high: it is made where it is in view.
pub(super) struct LeftOut {
    pub(super) row: usize,
    pub(super) height: Pixels,
    /// Whether text is drawn in it.
    pub(super) text: bool,
    pub(super) makes: Rc<Makes>,
}

impl LeftOut {
    /// The row, with what is known of the heights of the conversation's, and where its text is drawn.
    fn make(&self, cx: &mut App) -> Option<(AnyElement, RowHeights, TextPicks)> {
        let Makes { root, look, .. } = &*self.makes;
        root.update(cx, |root, cx| {
            let detail = root.detail_ref()?;
            let row = make_row(detail, look, None, &look.clock, self.row, cx);
            Some((
                row.into_any_element(),
                detail.row_heights.clone(),
                detail.text_picks.clone(),
            ))
        })
        .ok()
        .flatten()
    }
}

impl Element for LeftOut {
    type RequestLayoutState = ();
    type PrepaintState = Option<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            flex_shrink: 0.,
            ..Style::default()
        };
        style.size.width = relative(1.).into();
        style.size.height = self.height.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let view = window.content_mask().bounds;
        let after = bounds.top() - AROUND >= view.bottom();
        if bounds.bottom() + AROUND <= view.top() || (after && (!self.text || self.makes.text_after.get())) {
            return None;
        }
        // Laid out once the conversation's state is no longer being updated, as what is in a row may update it.
        let (mut row, heights, picks) = self.make(cx)?;
        let drawn = picks.count();
        let space = size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MinContent);
        let height = row.layout_as_root(space, window, cx).height;
        row.prepaint_at(bounds.origin, window, cx);
        if after && picks.count() > drawn {
            self.makes.text_after.set(true);
        }
        // Both are rounded to the pixels of the screen, on their own.
        if (height - self.height).abs() >= px(1.6 / window.scale_factor()) {
            heights.turned_out(self.row);
            window.request_animation_frame();
        }
        Some(row)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        row: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(row) = row {
            row.paint(window, cx);
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
