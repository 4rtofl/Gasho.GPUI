// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Text that is picked out with the mouse and copied, as a browser's text is (gasho-web's file panel shows its text in
//! plain `span`s): the lines of the file panel's text view. Each line is a piece; a pick runs from a place in one piece
//! to a place in another, and takes the line breaks between them. Only the lines that show are drawn, so that it is not
//! picked from as the conversation is ([`TextPicks`](super::conversation_pick::TextPicks)); two clicks pick a word and
//! three a line, and a drag past the panel's edge scrolls it, as there.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Point,
    ScrollHandle, SharedString, Styled, TextAlign, TextLayout, Window, fill, point, px, size,
};

use super::conversation_pick::{LINE_BREAK, Laid, PICKED, Unit, autoscrolled_to, boundary, word_in};
use super::fonts::{MonoText, mono_text};
use super::theme::overlay;

/// A place in the text: a byte of one piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Spot {
    pub(super) piece: usize,
    pub(super) at: usize,
}

/// The pieces drawn in the last frame, their text and where they were laid out, of so many in the text.
#[derive(Default)]
struct Seen {
    drawn: Vec<(usize, SharedString, TextLayout)>,
    pieces: usize,
}

/// What is picked of a text, and where its pieces were drawn, for the mouse to pick by.
#[derive(Default)]
pub(super) struct Pick {
    /// Where the pick started, and where it goes to.
    pub(super) ends: Option<(Spot, Spot)>,
    /// What a drag from the press goes on by, and the word or the line it picked first.
    unit: Unit,
    base: Option<(Spot, Spot)>,
    /// The button is held since the press.
    dragging: bool,
    /// Where the pointer was last dragged to since: nothing scrolls for the press alone.
    pointer: Option<Point<Pixels>>,
    seen: Rc<RefCell<Seen>>,
}

impl Pick {
    /// The pick from its start to its end, in the order of the text; none while nothing is picked.
    pub(super) fn range(&self) -> Option<(Spot, Spot)> {
        let (a, b) = self.ends?;
        (a != b).then(|| if a <= b { (a, b) } else { (b, a) })
    }

    /// What is picked of the piece `piece`, `len` bytes long: its bytes, and whether its line break is.
    pub(super) fn in_piece(&self, piece: usize, len: usize) -> Option<(usize, usize, bool)> {
        let (start, end) = self.range()?;
        if piece < start.piece || piece > end.piece {
            return None;
        }
        let from = if piece == start.piece { start.at.min(len) } else { 0 };
        let to = if piece == end.piece { end.at.min(len) } else { len };
        Some((from, to, piece < end.piece))
    }

    /// The place under `position`, in the window, among the pieces drawn: the nearest of them, above or below them.
    pub(super) fn spot_at(&self, position: Point<Pixels>) -> Option<Spot> {
        let seen = self.seen.borrow();
        let (piece, _, layout) = (seen.drawn.iter()).min_by(|(_, _, a), (_, _, b)| {
            distance(a.bounds(), position.y).total_cmp(&distance(b.bounds(), position.y))
        })?;
        let bounds = layout.bounds();
        // Above or below the line, as on its first or last row.
        let y = position
            .y
            .clamp(bounds.top(), (bounds.bottom() - px(1.)).max(bounds.top()));
        let at = match layout.index_for_position(point(position.x, y)) {
            Ok(at) | Err(at) => at,
        };
        Some(Spot {
            piece: *piece,
            at: at.min(layout.len()),
        })
    }

    /// What the unit of the pick takes at `spot`: nothing by characters, else the word there, or the line with its
    /// line break; at a line's end, its line break is the word.
    fn unit_at(&self, spot: Spot) -> Option<(Spot, Spot)> {
        let seen = self.seen.borrow();
        let (_, text, _) = seen.drawn.iter().find(|(piece, ..)| *piece == spot.piece)?;
        let at = boundary(text, spot.at);
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
        let here = |at| Spot { piece: spot.piece, at };
        let next = if end < text.len() {
            Some(here(end + 1))
        } else {
            (spot.piece + 1 < seen.pieces).then_some(Spot {
                piece: spot.piece + 1,
                at: 0,
            })
        };
        match (self.unit, next) {
            (Unit::Character, _) => None,
            (Unit::Word, Some(next)) if at == end => Some((here(at), next)),
            (Unit::Word, _) => {
                let word = word_in(&text[start..end], at - start, false)?;
                Some((here(start + word.start), here(start + word.end)))
            }
            (Unit::Paragraph, next) => Some((here(start), next.unwrap_or(here(end)))),
        }
    }

    /// Moves the pick's end to `spot`, by the unit it was picked by, as the conversation's.
    fn extend_to(&mut self, spot: Spot) {
        self.ends = match (self.base, self.unit_at(spot), self.ends) {
            (Some((first, last)), Some((from, to)), _) => Some(if spot < first { (last, from) } else { (first, to) }),
            (_, _, Some((start, _))) => Some((start, spot)),
            (_, _, None) => Some((spot, spot)),
        };
    }

    /// Starts picking at `position`: a place, or with two clicks a word, with three or more a line; or with `extend`,
    /// moves the pick's end there.
    pub(super) fn press(&mut self, position: Point<Pixels>, extend: bool, clicks: usize) {
        let Some(spot) = self.spot_at(position) else {
            return;
        };
        if extend && self.ends.is_some() {
            self.extend_to(spot);
        } else {
            self.unit = Unit::of(clicks);
            self.base = self.unit_at(spot);
            self.ends = Some(self.base.unwrap_or((spot, spot)));
        }
        self.dragging = true;
        self.pointer = None;
    }

    /// Moves the pick's end to `position` while the button is held. Whether the pick changed.
    pub(super) fn drag(&mut self, position: Point<Pixels>) -> bool {
        if !self.dragging {
            return false;
        }
        self.pointer = Some(position);
        let before = self.ends;
        if let Some(spot) = self.spot_at(position) {
            self.extend_to(spot);
        }
        self.ends != before
    }

    /// The button is let go of: the pointer moves the pick's end no more.
    pub(super) fn release(&mut self) {
        self.dragging = false;
        self.pointer = None;
    }

    /// Where the pointer dragging would scroll the text to in `scroll`, a frame's step away.
    pub(super) fn to_scroll(&self, scroll: &ScrollHandle) -> Option<Pixels> {
        autoscrolled_to(scroll, self.pointer?)
    }

    /// Moves the pick's end to the pointer dragging in the text as it is drawn now, and scrolls the text by a frame's
    /// step under it. Whether the next frame shows more of either.
    pub(super) fn follow(&mut self, scroll: &ScrollHandle) -> bool {
        let Some(pointer) = self.pointer else {
            return false;
        };
        let moved = self.drag(pointer);
        let to = self.to_scroll(scroll);
        if let Some(to) = to {
            scroll.set_offset(point(scroll.offset().x, to));
        }
        moved || to.is_some()
    }

    /// Where the byte `at` of the piece `piece` was drawn, halfway down its line.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn place_in(&self, piece: usize, at: usize) -> Option<Point<Pixels>> {
        let seen = self.seen.borrow();
        let (_, _, layout) = seen.drawn.iter().find(|(drawn, ..)| *drawn == piece)?;
        let place = layout.position_for_index(at)?;
        Some(point(place.x, place.y + layout.line_height() / 2.))
    }

    /// Picks the whole of `pieces`.
    pub(super) fn all(&mut self, pieces: &[SharedString]) {
        if let Some(last) = pieces.len().checked_sub(1) {
            self.unit = Unit::Character;
            self.base = None;
            self.ends = Some((
                Spot::default(),
                Spot {
                    piece: last,
                    at: pieces[last].len(),
                },
            ));
        }
    }

    /// The text picked of `pieces`, its line breaks as `\n`.
    pub(super) fn text(&self, pieces: &[SharedString]) -> Option<String> {
        let (start, end) = self.range()?;
        let mut text = String::new();
        let last = end.piece.min(pieces.len().checked_sub(1)?);
        for (piece, line) in pieces.iter().enumerate().take(last + 1).skip(start.piece) {
            let line = line.as_ref();
            let (from, to, line_break) = self.in_piece(piece, line.len())?;
            text.push_str(line.get(from..to).unwrap_or_default());
            if line_break {
                text.push('\n');
            }
        }
        Some(text)
    }

    /// A canvas drawn before the pieces, `pieces` in all, which forgets where they were drawn in the frame before.
    pub(super) fn frame(&self, pieces: usize) -> impl IntoElement + use<> {
        let seen = self.seen.clone();
        let forget = move |_, _: &mut Window, _: &mut App| {
            let mut seen = seen.borrow_mut();
            seen.drawn.clear();
            seen.pieces = pieces;
        };
        gpui::canvas(forget, |_, _, _, _| {}).absolute().size_0()
    }

    /// The piece `piece`, `text`, with what is picked of it on its ground.
    pub(super) fn piece(&self, piece: usize, text: SharedString) -> PickText {
        self.drawn_piece(piece, text.clone(), mono_text(text))
    }

    /// As [`Pick::piece`], `text` being drawn by `drawn`.
    pub(super) fn drawn_piece<E: Laid>(&self, piece: usize, text: SharedString, drawn: E) -> PickText<E> {
        PickText {
            picked: self.in_piece(piece, text.len()),
            drawn,
            text,
            piece,
            seen: self.seen.clone(),
        }
    }
}

fn distance(bounds: Bounds<Pixels>, y: Pixels) -> f32 {
    if y < bounds.top() {
        f32::from(bounds.top() - y)
    } else if y >= bounds.bottom() {
        f32::from(y - bounds.bottom()) + 0.5
    } else {
        0.
    }
}

/// A piece of a text that is picked, with the ground of what is picked of it drawn under it.
pub(super) struct PickText<E = MonoText> {
    text: SharedString,
    drawn: E,
    piece: usize,
    picked: Option<(usize, usize, bool)>,
    seen: Rc<RefCell<Seen>>,
}

impl PickText {
    /// See [`MonoText::colored`].
    #[cfg(feature = "canary")]
    pub(super) fn colored(self, colors: super::fonts::LineColors) -> Self {
        Self {
            drawn: self.drawn.colored(colors),
            ..self
        }
    }
}

impl<E: Laid> Element for PickText<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.drawn.id()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, E::RequestLayoutState) {
        self.drawn.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut E::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> E::PrepaintState {
        let prepainted = self.drawn.prepaint(id, inspector_id, bounds, state, window, cx);
        let drawn = (self.piece, self.text.clone(), self.drawn.laid().clone());
        self.seen.borrow_mut().drawn.push(drawn);
        prepainted
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut E::RequestLayoutState,
        prepaint: &mut E::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some((from, to, line_break)) = self.picked {
            let layout = self.drawn.laid();
            for quad in picked_quads(layout, bounds, from, to, line_break) {
                window.paint_quad(fill(quad, overlay(PICKED)));
            }
        }
        (self.drawn).paint(id, inspector_id, bounds, state, prepaint, window, cx);
    }
}

/// The grounds of the bytes `from` to `to` of a laid out text, one a row it is wrapped into, and of its line break.
fn picked_quads(
    layout: &TextLayout,
    bounds: Bounds<Pixels>,
    from: usize,
    to: usize,
    line_break: bool,
) -> Vec<Bounds<Pixels>> {
    let height = layout.line_height();
    let (Some(start), Some(end)) = (layout.position_for_index(from), layout.position_for_index(to)) else {
        return Vec::new();
    };
    if !layout.is_left_to_right() {
        let mut quads = layout.bounds_for_range(from..to, TextAlign::Left);
        if line_break {
            // After the last row, whichever way its words go.
            let row = (layout.bounds_for_range(0..layout.len(), TextAlign::Left).into_iter())
                .filter(|place| place.top() == end.y);
            let right = row.map(|place| place.right()).fold(end.x, Pixels::max);
            quads.push(Bounds::new(point(right, end.y), size(px(LINE_BREAK), height)));
        }
        return quads;
    }
    let tail = if line_break { px(LINE_BREAK) } else { px(0.) };
    let mut quads = Vec::new();
    if start.y == end.y {
        let width = end.x - start.x + tail;
        if width > px(0.) {
            quads.push(Bounds::new(start, size(width, height)));
        }
        return quads;
    }
    // Wrapped: the first row to its right edge, the rows between whole, and the last row to the end.
    quads.push(Bounds::new(start, size(bounds.right() - start.x, height)));
    let mut y = start.y + height;
    while y < end.y {
        quads.push(Bounds::new(point(bounds.left(), y), size(bounds.size.width, height)));
        y += height;
    }
    let width = end.x - bounds.left() + tail;
    if width > px(0.) {
        quads.push(Bounds::new(point(bounds.left(), end.y), size(width, height)));
    }
    quads
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(piece: usize, at: usize) -> Spot {
        Spot { piece, at }
    }

    fn pieces(lines: &[&str]) -> Vec<SharedString> {
        lines.iter().map(|line| SharedString::from(line.to_string())).collect()
    }

    #[test]
    fn a_pick_takes_the_line_breaks_between_its_ends_in_either_direction() {
        let lines = pieces(&["fn main() {", "    run();", "}"]);
        let mut pick = Pick {
            ends: Some((spot(0, 3), spot(2, 1))),
            ..Pick::default()
        };
        assert_eq!(pick.text(&lines).as_deref(), Some("main() {\n    run();\n}"));
        // Dragged upwards, the same.
        pick.ends = Some((spot(2, 1), spot(0, 3)));
        assert_eq!(pick.text(&lines).as_deref(), Some("main() {\n    run();\n}"));
        assert_eq!(pick.in_piece(0, 11), Some((3, 11, true)));
        assert_eq!(pick.in_piece(1, 10), Some((0, 10, true)));
        assert_eq!(pick.in_piece(2, 1), Some((0, 1, false)));
        assert_eq!(pick.in_piece(3, 1), None);
    }

    #[test]
    fn a_pick_within_a_line_and_one_to_a_line_s_end() {
        let lines = pieces(&["日本語 abc", ""]);
        let mut pick = Pick {
            ends: Some((spot(0, 0), spot(0, 9))),
            ..Pick::default()
        };
        assert_eq!(pick.text(&lines).as_deref(), Some("日本語"));
        // To the empty line after: the line break is taken.
        pick.ends = Some((spot(0, 10), spot(1, 0)));
        assert_eq!(pick.text(&lines).as_deref(), Some("abc\n"));
    }

    #[test]
    fn nothing_is_picked_by_a_click_and_all_by_picking_all() {
        let lines = pieces(&["a", "bc"]);
        let mut pick = Pick {
            ends: Some((spot(1, 1), spot(1, 1))),
            ..Pick::default()
        };
        assert_eq!(pick.range(), None);
        assert_eq!(pick.text(&lines), None);
        pick.all(&lines);
        assert_eq!(pick.text(&lines).as_deref(), Some("a\nbc"));
        pick.all(&[]);
        assert_eq!(
            pick.text(&lines).as_deref(),
            Some("a\nbc"),
            "nothing to pick changes nothing"
        );
    }

    #[test]
    fn the_nearest_piece_drawn_is_picked_from() {
        assert_eq!(
            distance(Bounds::new(point(px(0.), px(20.)), size(px(10.), px(20.))), px(25.)),
            0.
        );
        assert_eq!(
            distance(Bounds::new(point(px(0.), px(20.)), size(px(10.), px(20.))), px(10.)),
            10.
        );
        assert_eq!(
            distance(Bounds::new(point(px(0.), px(20.)), size(px(10.), px(20.))), px(40.)),
            0.5
        );
    }
}
