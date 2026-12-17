// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text of the conversation picked out with the mouse and copied, as a browser's page is: gasho-web's replies and
//! what was sent are the page's text. A pick runs from a place in one piece of text to a place in another, across
//! paragraphs, headings, lists, tables and code, and Ctrl+C (⌘C) copies it.
//!
//! Each piece (the text of a paragraph, a heading, an item or a table's cell, a code block's language, its button and
//! its code) says where it was drawn as the conversation draws it ([`Picked`]), and which blocks it is in ([`Path`]).
//! What is picked is drawn over the conversation by a view of its own ([`Layer`]), so that a drag does not draw the
//! conversation again: its ground is drawn over the text, where the browser draws it under it.
//!
//! What is copied is what Chromium copies (`FrameSelection::SelectedTextForClipboard`, which `TextIterator` writes):
//! a block's text is on lines of its own, a paragraph is followed by an empty line, a table's cells are apart by a tab,
//! and what is not drawn as text (a list's markers, a task's box, the room around inline code) is not copied.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    App, Bounds, ContentMask, Context, CursorStyle, DispatchPhase, Element, ElementId, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, IntoElement, LayoutId, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, Render, SharedString, Styled, StyledText, TextAlign, TextLayout, WeakEntity, Window, canvas, fill, point,
    px, rgba, size,
};

use super::Root;
use super::fonts::MonoText;
use super::pick_text::{LINE_BREAK, PICKED};
use super::rich_text::{CODE_ROOM, Inlines, RichText, index_at, lines_of};

/// How a box a piece of text is in sets it apart from the text around it, as Chromium's `TextIterator` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A block (`div`, `h1`, `ul`, `li`, `blockquote`, `pre`, `figure`, `tr`, a flex item): its text is on lines of its
    /// own (`ShouldEmitNewlinesBeforeAndAfterNode`).
    Block,
    /// A paragraph (`p`): a block, followed by an empty line (`ShouldEmitExtraNewlineForNode`).
    Paragraph,
    /// A table's cell (`th`, `td`): a tab before it, unless it starts a line (`ShouldEmitTabBeforeNode`).
    Cell,
    /// A task's item (`li`), a block whose text starts after its box (`input`, a replaced element) and a space.
    TaskItem,
    /// A block that an icon starts (`svg`, a block of its own and a replaced element) before its text: the copy button
    /// of a code block.
    IconButton,
}

/// The boxes a piece of text is in, the outermost first, each by a key of its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Path(Vec<(SharedString, Kind)>);

impl Path {
    pub(super) fn new(key: impl Into<SharedString>, kind: Kind) -> Self {
        Self(vec![(key.into(), kind)])
    }

    /// The box `key`, of `kind`, in the innermost of these.
    pub(super) fn inside(&self, key: impl Into<SharedString>, kind: Kind) -> Self {
        let mut path = self.clone();
        path.0.push((key.into(), kind));
        path
    }
}

/// What is copied of the text a piece draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum Copied {
    /// What it draws.
    #[default]
    Drawn,
    /// What it draws but these stretches: the room around its inline code ([`CODE_ROOM`]), drawn as spaces.
    Without(Rc<[Range<usize>]>),
    /// Code it draws with its tabs as spaces: this, as written.
    Code(SharedString),
}

impl Copied {
    /// What is copied of `inlines`: not the room around its inline code.
    pub(super) fn of(inlines: &Inlines) -> Self {
        if inlines.grounds.is_empty() {
            return Self::Drawn;
        }
        let room = CODE_ROOM.len();
        let rooms = (inlines.grounds.iter())
            .flat_map(|ground| [ground.start..ground.start + room, ground.end - room..ground.end])
            .collect();
        Self::Without(rooms)
    }

    /// `code`, drawn with its tabs as spaces.
    pub(super) fn code(code: &str) -> Self {
        if code.contains('\t') {
            Self::Code(SharedString::from(code.to_owned()))
        } else {
            Self::Drawn
        }
    }

    /// What is copied of `drawn[from..to]`.
    fn text(&self, drawn: &str, from: usize, to: usize) -> String {
        match self {
            Self::Drawn => drawn[from..to].to_owned(),
            Self::Without(rooms) => (drawn[from..to].char_indices())
                .filter(|(i, _)| !rooms.iter().any(|room| room.contains(&(from + i))))
                .map(|(_, c)| c)
                .collect(),
            Self::Code(code) => code[written_at(code, from)..written_at(code, to)].to_owned(),
        }
    }
}

/// Where the place `drawn` bytes into `code`, drawn with its tabs as spaces to the next column of four, is in `code`:
/// a place in a tab's spaces is after the tab.
fn written_at(code: &str, drawn: usize) -> usize {
    let (mut at, mut column) = (0, 0);
    for (i, c) in code.char_indices() {
        if at >= drawn {
            return i;
        }
        let (bytes, next) = match c {
            '\t' => (4 - column % 4, column + 4 - column % 4),
            '\n' => (1, 0),
            _ => (c.len_utf8(), column + 1),
        };
        at += bytes;
        column = next;
    }
    code.len()
}

/// The text copied, written as Chromium's `TextIterator` writes it between the pieces.
#[derive(Default)]
struct Writer {
    text: String,
    /// Whether anything was written, a replaced element too (`has_emitted_`).
    emitted: bool,
    /// The last character written; none after a replaced element (`last_character_`).
    last: Option<char>,
}

impl Writer {
    fn write(&mut self, text: &str) {
        if let Some(last) = text.chars().next_back() {
            self.text.push_str(text);
            self.emitted = true;
            self.last = Some(last);
        }
    }

    /// Out of the boxes `from` is in and `to` is not, then into those `to` is in, and past what starts them before
    /// their text.
    fn between(&mut self, from: &Path, to: &Path) {
        let shared = (from.0.iter().zip(&to.0)).take_while(|(a, b)| a == b).count();
        for &(_, kind) in from.0[shared..].iter().rev() {
            self.leave(kind);
        }
        for &(_, kind) in &to.0[shared..] {
            self.enter(kind);
        }
        for &(_, kind) in &to.0[shared..] {
            self.pass_start(kind);
        }
    }

    /// `ExitNode`: a block ends its line, and a paragraph leaves an empty one; not before anything is written.
    fn leave(&mut self, kind: Kind) {
        if !self.emitted {
            return;
        }
        match kind {
            Kind::Cell => {}
            Kind::Block | Kind::TaskItem | Kind::IconButton => self.end_line('\n'),
            Kind::Paragraph => {
                self.end_line('\n');
                self.write("\n");
            }
        }
    }

    /// `RepresentNodeOffsetZero`: a block starts a line, and a cell is a tab after the text on its line.
    fn enter(&mut self, kind: Kind) {
        self.end_line(if kind == Kind::Cell { '\t' } else { '\n' });
    }

    /// What starts a box before its text: a task's box, which leaves the space after it; an icon, a block, whose end
    /// ends a line again (`HandleReplacedElement` forgets the last character).
    fn pass_start(&mut self, kind: Kind) {
        match kind {
            Kind::TaskItem => {
                self.replaced();
                self.write(" ");
            }
            Kind::IconButton => {
                self.replaced();
                self.end_line('\n');
            }
            Kind::Block | Kind::Paragraph | Kind::Cell => {}
        }
    }

    /// `UpdateForReplacedElement`: a replaced element is written as nothing, and forgets the last character.
    fn replaced(&mut self) {
        self.emitted = true;
        self.last = None;
    }

    /// `separator`, unless nothing is written yet or a line was just ended.
    fn end_line(&mut self, separator: char) {
        if self.emitted && self.last != Some('\n') {
            self.write(separator.encode_utf8(&mut [0; 4]));
        }
    }
}

/// A place in the text: a byte of the piece of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    key: SharedString,
    at: usize,
}

/// A piece of text where the conversation drew it.
struct Drawn {
    key: SharedString,
    path: Path,
    text: SharedString,
    copied: Copied,
    layout: TextLayout,
    align: TextAlign,
    /// What it is cut to: what it is in scrolls.
    clip: Bounds<Pixels>,
}

impl Drawn {
    /// What of it can be seen.
    fn shown(&self) -> Bounds<Pixels> {
        self.layout.bounds().intersect(&self.clip)
    }

    /// The grounds of its bytes `from` to `to`, one a line, and of the line breaks picked with them: each of its own
    /// in it, and its end, when the pick goes on past it (`on`), unless a line break of its own ends it.
    fn grounds(&self, from: usize, to: usize, on: bool) -> Vec<Bounds<Pixels>> {
        let bounds = self.layout.bounds();
        let height = self.layout.line_height();
        let mut grounds: Vec<Bounds<Pixels>> = lines_of(&self.layout, &self.text, from..to, self.align, bounds)
            .into_iter()
            .map(|line| Bounds::new(point(line.left, line.top), size(line.right - line.left, height)))
            .collect();
        let mark = |place: Point<Pixels>| Bounds::new(place, size(px(LINE_BREAK), height));
        let end = match grounds.last() {
            _ if !on || (from < to && self.text.ends_with('\n')) => None,
            // Where an aligned line ends.
            Some(last) if from < to => Some(mark(last.top_right())),
            _ => self.layout.position_for_index(to).map(mark),
        };
        let breaks = (self.text[from..to].match_indices('\n')).map(|(i, _)| from + i);
        grounds.extend(breaks.filter_map(|at| self.layout.position_for_index(at).map(mark)));
        grounds.extend(end);
        grounds
    }
}

/// The place `at` in `text`, or the start of the character it is in: a text written on may have changed before it
/// (a reply's Markdown, as it comes).
fn boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// How far `bounds` is from `position`: down, then across.
fn distance(bounds: Bounds<Pixels>, position: Point<Pixels>) -> (f32, f32) {
    let apart = |at: Pixels, from: Pixels, to: Pixels| {
        if at < from {
            f32::from(from - at)
        } else if at >= to {
            // Of two as far, the one above.
            f32::from(at - to) + 0.5
        } else {
            0.
        }
    };
    (
        apart(position.y, bounds.top(), bounds.bottom()),
        apart(position.x, bounds.left(), bounds.right()),
    )
}

#[derive(Default)]
struct State {
    /// The pieces the conversation drew last, in the order of the text.
    drawn: Vec<Drawn>,
    /// Where each of them is in [`State::drawn`], by its key.
    places: HashMap<SharedString, usize>,
    /// Where the pick started, and where it goes to.
    ends: Option<(Spot, Spot)>,
    dragging: bool,
}

/// The ends of a pick in the pieces drawn, in the order of the text: a piece and a byte of it.
type Ends = ((usize, usize), (usize, usize));

impl State {
    fn place(&self, spot: &Spot) -> Option<(usize, usize)> {
        Some((*self.places.get(&spot.key)?, spot.at))
    }

    /// What is picked of the pieces drawn; none while nothing is, or a piece it is in is not drawn.
    fn range(&self) -> Option<Ends> {
        let (a, b) = self.ends.as_ref()?;
        let (a, b) = (self.place(a)?, self.place(b)?);
        let (start, end) = if a <= b { (a, b) } else { (b, a) };
        (start != end).then_some((start, end))
    }

    /// The bytes picked of piece `i`, which is in `range`, and whether the pick goes on past its end.
    fn in_piece(&self, ((first, from), (last, to)): Ends, i: usize) -> (usize, usize, bool) {
        let text = &self.drawn[i].text;
        let from = if i == first { boundary(text, from) } else { 0 };
        let to = if i == last { boundary(text, to) } else { text.len() };
        (from, to.max(from), i < last)
    }

    /// The place nearest to `position` in the pieces that can be seen.
    fn spot_at(&self, position: Point<Pixels>) -> Option<Spot> {
        let piece = (self.drawn.iter())
            .filter(|piece| {
                let shown = piece.shown();
                shown.size.width > px(0.) && shown.size.height > px(0.)
            })
            .min_by(|a, b| {
                let (a, b) = (distance(a.shown(), position), distance(b.shown(), position));
                a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
            })?;
        let at = index_at(&piece.layout, piece.align, piece.layout.bounds(), position);
        Some(Spot {
            key: piece.key.clone(),
            at: at.min(piece.text.len()),
        })
    }
}

/// What is picked of the conversation's text, and where its pieces were drawn, for the mouse to pick by.
#[derive(Clone, Default)]
pub(super) struct TextPicks(Rc<RefCell<State>>);

impl TextPicks {
    /// Forgets where the pieces were drawn: run as the conversation is drawn again, which draws those it still has.
    pub(super) fn forget_drawn(&self) {
        let mut state = self.0.borrow_mut();
        state.drawn.clear();
        state.places.clear();
    }

    /// `element`, a piece of text of `mark`, to be picked from.
    pub(super) fn piece<E: Laid>(&self, element: E, mark: Mark) -> Picked<E> {
        Picked {
            element,
            picks: self.clone(),
            mark,
        }
    }

    fn drawn(&self, piece: Drawn) {
        let mut state = self.0.borrow_mut();
        // Drawn again in the same frame (laid out once more), where it was drawn first in the text.
        if let Some(&i) = state.places.get(&piece.key) {
            state.drawn[i] = piece;
        } else {
            let i = state.drawn.len();
            state.places.insert(piece.key.clone(), i);
            state.drawn.push(piece);
        }
    }

    /// Starts a pick at `position`, or with `extend`, moves the pick's end there. Whether what is picked changed.
    pub(super) fn press(&self, position: Point<Pixels>, extend: bool) -> bool {
        let mut state = self.0.borrow_mut();
        let before = state.range();
        let spot = state.spot_at(position);
        state.ends = match (spot, state.ends.take()) {
            (Some(spot), Some((start, _))) if extend => Some((start, spot)),
            (Some(spot), _) => Some((spot.clone(), spot)),
            (None, _) => None,
        };
        state.dragging = state.ends.is_some();
        state.range() != before
    }

    /// Moves the pick's end to `position` while it is dragged. Whether what is picked changed.
    pub(super) fn drag(&self, position: Point<Pixels>) -> bool {
        let mut state = self.0.borrow_mut();
        if !state.dragging {
            return false;
        }
        let before = state.range();
        let spot = state.spot_at(position);
        if let (Some(spot), Some((_, end))) = (spot, state.ends.as_mut()) {
            *end = spot;
        }
        state.range() != before
    }

    /// The pick is let go of: the pointer moves it no more.
    pub(super) fn release(&self) {
        self.0.borrow_mut().dragging = false;
    }

    pub(super) fn dragging(&self) -> bool {
        self.0.borrow().dragging
    }

    /// TextPicks nothing. Whether something was picked.
    pub(super) fn clear(&self) -> bool {
        let mut state = self.0.borrow_mut();
        let picked = state.range().is_some();
        state.ends = None;
        state.dragging = false;
        picked
    }

    /// The text picked, as Chromium copies it.
    pub(super) fn text(&self) -> Option<String> {
        let state = self.0.borrow();
        let range @ ((first, _), (last, _)) = state.range()?;
        let mut writer = Writer::default();
        for i in first..=last {
            let piece = &state.drawn[i];
            if i > first {
                writer.between(&state.drawn[i - 1].path, &piece.path);
            }
            let (from, to, _) = state.in_piece(range, i);
            writer.write(&piece.copied.text(&piece.text, from, to));
        }
        Some(writer.text)
    }

    /// Draws the grounds of what is picked, each cut to what its piece is cut to.
    fn paint(&self, window: &mut Window) {
        let state = self.0.borrow();
        let Some(range @ ((first, _), (last, _))) = state.range() else {
            return;
        };
        #[cfg(all(test, target_os = "linux"))]
        let mut painted = Vec::new();
        for i in first..=last {
            let piece = &state.drawn[i];
            let (from, to, on) = state.in_piece(range, i);
            let grounds = piece.grounds(from, to, on);
            window.with_content_mask(Some(ContentMask { bounds: piece.clip }), |window| {
                for ground in &grounds {
                    window.paint_quad(fill(*ground, rgba(PICKED)));
                }
            });
            #[cfg(all(test, target_os = "linux"))]
            painted.extend(grounds);
        }
        #[cfg(all(test, target_os = "linux"))]
        PAINTED.set(painted);
    }

    /// Moves the pick's end as the pointer drags it, anywhere in the window, and lets it go with the button.
    fn listen(&self, window: &mut Window) {
        let view = window.current_view();
        window.on_mouse_event({
            let picks = self.clone();
            move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture || !picks.dragging() {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    picks.release();
                } else if picks.drag(event.position) {
                    cx.notify(view);
                }
            }
        });
        window.on_mouse_event({
            let picks = self.clone();
            move |event: &MouseUpEvent, phase, _, _| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    picks.release();
                }
            }
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
impl TextPicks {
    /// Where the byte `at` of the piece drawing `text` was drawn, halfway down its line.
    pub(super) fn place_in(&self, text: &str, at: usize) -> Option<Point<Pixels>> {
        let state = self.0.borrow();
        let piece = state.drawn.iter().find(|piece| piece.text.as_ref() == text)?;
        let place = piece.layout.position_for_index(at)?;
        Some(point(place.x, place.y + piece.layout.line_height() / 2.))
    }
}

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// The grounds the layer drew last.
    pub(super) static PAINTED: std::cell::Cell<Vec<Bounds<Pixels>>> = const { std::cell::Cell::new(Vec::new()) };
}

/// An element that lays out a text, which can be picked from.
pub(super) trait Laid: Element {
    fn laid(&self) -> &TextLayout;
}

impl Laid for RichText {
    fn laid(&self) -> &TextLayout {
        self.layout()
    }
}

impl Laid for MonoText {
    fn laid(&self) -> &TextLayout {
        self.layout()
    }
}

impl Laid for StyledText {
    fn laid(&self) -> &TextLayout {
        self.layout()
    }
}

/// What a piece of text is: its key, the text it draws, where it is among the blocks, and what is copied of it.
pub(super) struct Mark {
    key: SharedString,
    text: SharedString,
    path: Path,
    copied: Copied,
    /// Whether the text cursor shows over its lines.
    text_cursor: bool,
}

impl Mark {
    pub(super) fn new(key: impl Into<SharedString>, text: SharedString, path: Path, copied: Copied) -> Self {
        Self {
            key: key.into(),
            text,
            path,
            copied,
            text_cursor: true,
        }
    }

    /// A button's text: the pointer over it is the button's, as a browser's is, and not the text cursor.
    pub(super) fn in_button(self) -> Self {
        Self {
            text_cursor: false,
            ..self
        }
    }
}

/// A piece of text that says where it was drawn, for the mouse to pick by, and shows the text cursor over its lines.
pub(super) struct Picked<E> {
    element: E,
    picks: TextPicks,
    mark: Mark,
}

impl<E: Laid> Element for Picked<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = (E::PrepaintState, Vec<Hitbox>);

    fn id(&self) -> Option<ElementId> {
        self.element.id()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        self.element.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, E::RequestLayoutState) {
        self.element.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut E::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let prepainted = self.element.prepaint(id, inspector_id, bounds, state, window, cx);
        let layout = self.element.laid().clone();
        let align = window.text_style().text_align;
        let text = &self.mark.text;
        // As over a browser's text: over its lines, and not beside them.
        let lines = if self.mark.text_cursor {
            lines_of(&layout, text, 0..text.len(), align, layout.bounds())
        } else {
            Vec::new()
        };
        let height = layout.line_height();
        let hitboxes = (lines.into_iter())
            .map(|line| {
                let line = Bounds::new(point(line.left, line.top), size(line.right - line.left, height));
                window.insert_hitbox(line, HitboxBehavior::Normal)
            })
            .collect();
        self.picks.drawn(Drawn {
            key: self.mark.key.clone(),
            path: self.mark.path.clone(),
            text: text.clone(),
            copied: self.mark.copied.clone(),
            layout,
            align,
            clip: window.content_mask().bounds,
        });
        (prepainted, hitboxes)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut E::RequestLayoutState,
        (prepainted, hitboxes): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Before the element's own: a link's pointer is set over it.
        for hitbox in hitboxes.iter() {
            window.set_cursor_style(CursorStyle::IBeam, hitbox);
        }
        self.element
            .paint(id, inspector_id, bounds, state, prepainted, window, cx);
    }
}

/// Draws what is picked of the conversation over it, and moves the pick's end as the pointer drags it: a view of its
/// own, which the pick's changes draw again, and not the conversation.
pub(super) struct Layer {
    root: WeakEntity<Root>,
}

impl Layer {
    pub(super) fn new(root: WeakEntity<Root>) -> Self {
        Self { root }
    }
}

impl Render for Layer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::parts::drawn::count(cx.entity_id());
        let picks =
            (self.root.upgrade()).and_then(|root| root.read(cx).detail_ref().map(|detail| detail.text_picks.clone()));
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                if let Some(picks) = picks {
                    picks.paint(window);
                    picks.listen(window);
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(nodes: &[(&'static str, Kind)]) -> Path {
        Path(
            nodes
                .iter()
                .map(|&(key, kind)| (SharedString::from(key), kind))
                .collect(),
        )
    }

    /// The text copied of pieces, each its text and where it is.
    fn copied(pieces: &[(&str, Path)]) -> String {
        let mut writer = Writer::default();
        for (i, (text, at)) in pieces.iter().enumerate() {
            if i > 0 {
                writer.between(&pieces[i - 1].1, at);
            }
            writer.write(text);
        }
        writer.text
    }

    use Kind::{Block, Cell, IconButton, Paragraph, TaskItem};

    #[test]
    fn a_paragraph_leaves_an_empty_line_and_a_heading_or_an_item_a_line_break() {
        let body = ("md", Block);
        assert_eq!(
            copied(&[
                ("見出し", path(&[body, ("md-0", Block)])),
                ("一つめ", path(&[body, ("md-1", Paragraph)])),
                ("二つめ", path(&[body, ("md-2", Paragraph)])),
                ("a", path(&[body, ("md-3", Block), ("md-3-0", Block)])),
                ("b", path(&[body, ("md-3", Block), ("md-3-1", Block)])),
                ("後", path(&[body, ("md-4", Paragraph)])),
            ]),
            "見出し\n一つめ\n\n二つめ\n\na\nb\n後"
        );
    }

    #[test]
    fn an_item_s_paragraphs_leave_empty_lines_and_a_list_in_an_item_starts_a_line() {
        let (body, list) = (("md", Block), ("md-0", Block));
        assert_eq!(
            copied(&[
                ("a", path(&[body, list, ("md-0-0", Block), ("md-0-0-0", Paragraph)])),
                ("b", path(&[body, list, ("md-0-1", Block), ("md-0-1-0", Paragraph)])),
                (
                    "c",
                    path(&[
                        body,
                        list,
                        ("md-0-1", Block),
                        ("md-0-1-1", Block),
                        ("md-0-1-1-0", Block)
                    ])
                ),
                ("前", path(&[body, ("md-1", Paragraph)])),
            ]),
            "a\n\nb\n\nc\n前"
        );
    }

    #[test]
    fn a_table_s_cells_are_apart_by_tabs_and_its_rows_by_line_breaks() {
        let (body, table) = (("md", Block), ("md-0", Block));
        let cell = |row: &'static str, cell: &'static str| path(&[body, table, (row, Block), (cell, Cell)]);
        assert_eq!(
            copied(&[
                ("前", path(&[body, ("md-p", Paragraph)])),
                ("名前", cell("r0", "c00")),
                ("", cell("r0", "c01")),
                ("値", cell("r0", "c02")),
                ("a", cell("r1", "c10")),
                ("b", cell("r1", "c11")),
                ("後", path(&[body, ("md-1", Paragraph)])),
            ]),
            "前\n\n名前\t\t値\na\tb\n後"
        );
    }

    #[test]
    fn a_code_block_gives_its_language_its_button_s_word_after_an_empty_line_and_its_code_each_a_line() {
        let (body, code) = (("md", Block), ("md-1", Block));
        let caption = ("md-1-caption", Block);
        let button = path(&[body, code, caption, ("md-1-copy", IconButton)]);
        assert_eq!(
            copied(&[
                ("前", path(&[body, ("md-0", Paragraph)])),
                ("rust", path(&[body, code, caption, ("md-1-lang", Block)])),
                ("コピー", button.clone()),
                ("fn main() {}\n", path(&[body, code, ("md-1-pre", Block)])),
                ("後", path(&[body, ("md-2", Paragraph)])),
            ]),
            "前\n\nrust\n\nコピー\nfn main() {}\n後"
        );
        // Picked from its word: no icon before it.
        assert_eq!(
            copied(&[("ー", button), ("fn", path(&[body, code, ("md-1-pre", Block)]))]),
            "ー\nfn"
        );
    }

    #[test]
    fn a_task_s_text_reached_from_before_starts_with_the_space_after_its_box() {
        let (body, list) = (("md", Block), ("md-0", Block));
        assert_eq!(
            copied(&[
                ("前", path(&[("md-p", Paragraph)])),
                ("やること", path(&[body, list, ("md-0-0", TaskItem)])),
                ("済み", path(&[body, list, ("md-0-1", TaskItem)])),
                ("後", path(&[body, ("md-1", Paragraph)])),
            ]),
            "前\n\n やること\n 済み\n後"
        );
        // Picked from its text: not the space before it.
        assert_eq!(
            copied(&[
                ("やること", path(&[body, list, ("md-0-0", TaskItem)])),
                ("済み", path(&[body, list, ("md-0-1", TaskItem)])),
            ]),
            "やること\n 済み"
        );
    }

    #[test]
    fn nothing_is_written_before_the_text_picked_starts() {
        let body = ("md", Block);
        // Picked from the end of the paragraph: no line break before what follows.
        assert_eq!(
            copied(&[
                ("", path(&[body, ("md-0", Paragraph)])),
                ("a", path(&[body, ("md-1", Block), ("md-1-0", Block)])),
            ]),
            "a"
        );
        // Two bodies, one after the other.
        assert_eq!(
            copied(&[
                ("問い", path(&[("md-1", Block), ("md-1-0", Paragraph)])),
                ("答え", path(&[("md-2", Block), ("md-2-0", Paragraph)])),
            ]),
            "問い\n\n答え"
        );
    }

    #[test]
    fn the_room_around_inline_code_and_the_spaces_of_tabs_are_not_copied() {
        let drawn = format!("a{CODE_ROOM}x{CODE_ROOM}b");
        let inlines = Inlines {
            text: drawn.clone().into(),
            grounds: std::iter::once(1..drawn.len() - 1).collect(),
            ..Inlines::default()
        };
        let copied = Copied::of(&inlines);
        assert_eq!(copied.text(&drawn, 0, drawn.len()), "axb");
        // From inside the room: what is after it.
        assert_eq!(copied.text(&drawn, 4, drawn.len() - 1), "x");
        assert_eq!(Copied::of(&Inlines::default()), Copied::Drawn);

        let code = "if a {\n\tb\n}";
        let drawn = "if a {\n    b\n}";
        let copied = Copied::code(code);
        assert_eq!(copied.text(drawn, 0, drawn.len()), code);
        // From the tab's start, from within its spaces, and from after them.
        assert_eq!(copied.text(drawn, 7, 13), "\tb\n");
        assert_eq!(copied.text(drawn, 9, 13), "b\n");
        assert_eq!(copied.text(drawn, 11, 13), "b\n");
        assert_eq!(Copied::code("a\nb"), Copied::Drawn);
    }

    #[test]
    fn a_place_is_written_where_the_spaces_of_a_tab_are_drawn() {
        // `\t` at column 2 takes 2 spaces, at column 0 four.
        assert_eq!(written_at("ab\tc", 2), 2);
        assert_eq!(written_at("ab\tc", 3), 3);
        assert_eq!(written_at("ab\tc", 4), 3);
        assert_eq!(written_at("ab\tc", 5), 4);
        assert_eq!(written_at("\tx", 4), 1);
        assert_eq!(written_at("日\tx", 3 + 3), 4);
        assert_eq!(written_at("日\tx", 99), 5);
    }

    #[test]
    fn a_place_in_a_text_written_on_since_is_at_the_start_of_its_character() {
        assert_eq!(boundary("日本", 4), 3);
        assert_eq!(boundary("日本", 3), 3);
        assert_eq!(boundary("日本", 9), 6);
    }

    #[test]
    fn the_nearest_piece_is_the_one_at_the_height_then_the_nearest_across() {
        let cell = |x: f32| Bounds::new(point(px(x), px(20.)), size(px(100.), px(20.)));
        let at = point(px(150.), px(30.));
        assert_eq!(distance(cell(0.), at), (0., 50.5));
        assert_eq!(distance(cell(100.), at), (0., 0.));
        assert_eq!(distance(cell(200.), at), (0., 50.));
        let below = Bounds::new(point(px(0.), px(50.)), size(px(300.), px(20.)));
        assert_eq!(distance(below, at), (20., 0.));
    }
}
