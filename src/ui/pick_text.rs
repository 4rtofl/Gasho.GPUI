// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Text that is picked out with the mouse and copied, as a browser's text is (gasho-web's file panel shows its text in
//! plain `span`s): the lines of the file panel's text view. Each line is a piece; a pick runs from a place in one piece
//! to a place in another, and takes the line breaks between them.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, Point,
    SharedString, Styled, TextLayout, Window, fill, point, px, rgba, size,
};

use super::fonts::{MonoText, mono_text};

/// The ground of what is picked, as the text fields draw it (white at 20%).
pub(super) const PICKED: u32 = 0xffffff33;
/// How far a picked line break reaches past its line's end, as a browser marks it.
pub(super) const LINE_BREAK: f32 = 6.;

/// A place in the text: a byte of one piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Spot {
    pub(super) piece: usize,
    pub(super) at: usize,
}

/// The pieces drawn in the last frame, where they were laid out.
type Seen = Rc<RefCell<Vec<(usize, TextLayout)>>>;

/// What is picked of a text, and where its pieces were drawn, for the mouse to pick by.
#[derive(Default)]
pub(super) struct Pick {
    /// Where the pick started, and where it goes to.
    pub(super) ends: Option<(Spot, Spot)>,
    pub(super) dragging: bool,
    seen: Seen,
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
        let (piece, layout) = seen
            .iter()
            .min_by(|(_, a), (_, b)| distance(a.bounds(), position.y).total_cmp(&distance(b.bounds(), position.y)))?;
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

    /// Starts picking at `position`, or with `extend`, moves the pick's end there.
    pub(super) fn press(&mut self, position: Point<Pixels>, extend: bool) {
        let Some(spot) = self.spot_at(position) else {
            return;
        };
        self.ends = match self.ends {
            Some((start, _)) if extend => Some((start, spot)),
            _ => Some((spot, spot)),
        };
        self.dragging = true;
    }

    /// Moves the pick's end to `position` while the button is held. Whether the pick changed.
    pub(super) fn drag(&mut self, position: Point<Pixels>) -> bool {
        if !self.dragging {
            return false;
        }
        let Some(spot) = self.spot_at(position) else {
            return false;
        };
        match &mut self.ends {
            Some((_, end)) if *end != spot => {
                *end = spot;
                true
            }
            _ => false,
        }
    }

    /// Picks the whole of `pieces`.
    pub(super) fn all(&mut self, pieces: &[SharedString]) {
        if let Some(last) = pieces.len().checked_sub(1) {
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

    /// A canvas drawn before the pieces, which forgets where they were drawn in the frame before.
    pub(super) fn frame(&self) -> impl IntoElement + use<> {
        let seen = self.seen.clone();
        gpui::canvas(move |_, _, _| seen.borrow_mut().clear(), |_, _, _, _| {})
            .absolute()
            .size_0()
    }

    /// The piece `piece`, `text`, with what is picked of it on its ground.
    pub(super) fn piece(&self, piece: usize, text: SharedString) -> PickText {
        PickText {
            picked: self.in_piece(piece, text.len()),
            text: mono_text(text),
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

/// A piece of a text that is picked: [`mono_text`], with the ground of what is picked of it drawn under it.
pub(super) struct PickText {
    text: MonoText,
    piece: usize,
    picked: Option<(usize, usize, bool)>,
    seen: Seen,
}

impl PickText {
    /// See [`MonoText::colored`].
    #[cfg(feature = "canary")]
    pub(super) fn colored(self, colors: Vec<(std::ops::Range<usize>, gpui::Hsla)>) -> Self {
        Self {
            text: self.text.colored(colors),
            ..self
        }
    }
}

impl Element for PickText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
    ) -> (LayoutId, ()) {
        self.text.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.text.prepaint(id, inspector_id, bounds, state, window, cx);
        self.seen.borrow_mut().push((self.piece, self.text.layout().clone()));
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut (),
        prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some((from, to, line_break)) = self.picked {
            let layout = self.text.layout();
            for quad in picked_quads(layout, bounds, from, to, line_break) {
                window.paint_quad(fill(quad, rgba(PICKED)));
            }
        }
        self.text.paint(id, inspector_id, bounds, state, prepaint, window, cx);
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
