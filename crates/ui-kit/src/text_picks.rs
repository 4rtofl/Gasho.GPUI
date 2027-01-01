// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text of the conversation picked out with the mouse and copied, as a browser's page is: gasho-web's replies and
//! what was sent are the page's text. A pick runs from a place in one piece of text to a place in another, across
//! paragraphs, headings, lists, tables and code, and Ctrl+C (⌘C) copies it.
//!
//! Each piece (the text of a paragraph, a heading, an item or a table's cell, a code block's language, its button and
//! its code) says where it was drawn as the conversation draws it ([`Picked`]), and which blocks it is in ([`Path`]).
//! What is picked is drawn over the conversation by a view of its own (gasho-gpui's `Layer`), so that a drag does not draw the
//! conversation again: its ground is drawn over the text, where the browser draws it under it.
//!
//! As in Chromium, a double click picks a word and a triple click a paragraph, and a drag from them goes on by words
//! or paragraphs ([`Unit`]); a drag near or past the conversation's top or bottom edge scrolls it
//! ([`autoscroll_step`]). A box in it that scrolls on its own (a tool's result, a command's output) is scrolled first by
//! a drag from its text.
//!
//! The cards over the message box and a file's Markdown have picks of their own ([`TextPicks`]): one of a card does not
//! go on into the conversation. They draw what is picked themselves ([`TextPicks::over`]).
//!
//! What is copied is what Chromium copies (`FrameSelection::SelectedTextForClipboard`, which `TextIterator` writes):
//! a block's text is on lines of its own, a paragraph is followed by an empty line, a table's cells are apart by a tab,
//! and what is not drawn as text (a list's markers, a task's box, the room around inline code) is not copied.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ContentMask, CursorStyle, DispatchPhase, Element, ElementId, EntityId, GlobalElementId,
    Hitbox, HitboxBehavior, HorizontalMap, InspectorElementId, IntoElement, LayoutId, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollHandle, SharedString, Styled, StyledText, TextAlign, TextLayout, Window, canvas,
    fill, point, px, size,
};
use icu_segmenter::WordSegmenter;
use icu_segmenter::options::WordBreakInvariantOptions;

use super::fonts::{MonoText, mono_text};
use super::md_input::{CODE_OPEN, code_rooms};
use super::reading;
use super::rich_text::{Inlines, RichText, index_at, lines_of};
use super::scrollbar::RowBars;
use super::theme::overlay;

/// The ground of what is picked, as the text fields draw it (white at 20%).
pub const PICKED: u8 = 0x33;
/// How far a picked line break reaches past its line's end, as a browser marks it.
pub const LINE_BREAK: f32 = 6.;

/// How a box a piece of text is in sets it apart from the text around it, as Chromium's `TextIterator` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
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
pub struct Path(Vec<(SharedString, Kind)>);

impl Path {
    pub fn new(key: impl Into<SharedString>, kind: Kind) -> Self {
        Self(vec![(key.into(), kind)])
    }

    /// The box `key`, of `kind`, in the innermost of these.
    pub fn inside(&self, key: impl Into<SharedString>, kind: Kind) -> Self {
        let mut path = self.clone();
        path.0.push((key.into(), kind));
        path
    }

    /// How many of the outermost boxes these share with `other`'s.
    fn shared(&self, other: &Path) -> usize {
        (self.0.iter().zip(&other.0)).take_while(|(a, b)| a == b).count()
    }
}

/// What is copied of the text a piece draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Copied {
    /// What it draws.
    #[default]
    Drawn,
    /// What it draws but these stretches: the room around its inline code ([`code_rooms`]), drawn as spaces.
    Without(Rc<[Range<usize>]>),
    /// Code it draws with its tabs as spaces: this, as written.
    Code(SharedString),
}

impl Copied {
    /// What is copied of `inlines`: not the room around its inline code.
    pub fn of(inlines: &Inlines) -> Self {
        if inlines.grounds.is_empty() {
            return Self::Drawn;
        }
        let rooms = (inlines.grounds.iter())
            .flat_map(|ground| {
                let (open, close) = code_rooms(inlines.text[ground.clone()].starts_with(CODE_OPEN));
                [
                    ground.start..ground.start + open.len(),
                    ground.end - close.len()..ground.end,
                ]
            })
            .collect();
        Self::Without(rooms)
    }

    /// `code`, drawn with its tabs as spaces.
    pub fn code(code: &str) -> Self {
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
    /// their text, and with `text`, the text that starts it too (a task's space).
    fn between(&mut self, from: &Path, to: &Path, text: bool) {
        let shared = from.shared(to);
        for &(_, kind) in from.0[shared..].iter().rev() {
            self.leave(kind);
        }
        for &(_, kind) in &to.0[shared..] {
            self.enter(kind);
        }
        for &(_, kind) in &to.0[shared..] {
            self.pass_start(kind, text);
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

    /// `RepresentNodeOffsetZero`: a block starts a line, and a cell is a tab after the text on its line; before anything
    /// is written too, as what is picked started out of it, in the text before (`ShouldRepresentNodeOffsetZero`).
    fn enter(&mut self, kind: Kind) {
        let separator = if kind == Kind::Cell { '\t' } else { '\n' };
        if self.last != Some('\n') {
            self.write(separator.encode_utf8(&mut [0; 4]));
        }
    }

    /// What starts a box before its text: a task's box, and with `text`, the space after it, which is the text's; an
    /// icon, a block, whose end ends a line again (`HandleReplacedElement` forgets the last character).
    fn pass_start(&mut self, kind: Kind, text: bool) {
        match kind {
            Kind::TaskItem => {
                self.replaced();
                if text {
                    self.write(" ");
                }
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
pub struct Spot {
    key: SharedString,
    at: usize,
    /// At the start of its piece, out of the text that starts its boxes before it (a task's space): where a paragraph
    /// picked by a triple click starts, and where it ends, in the next.
    outside: bool,
}

impl Spot {
    fn new(key: &SharedString, at: usize) -> Self {
        Self {
            key: key.clone(),
            at,
            outside: false,
        }
    }

    /// The start of the piece of `key`, out of the text that starts its boxes.
    fn outside(key: &SharedString) -> Self {
        Self {
            outside: true,
            ..Self::new(key, 0)
        }
    }
}

/// What a press picks, by how many clicks it is (Chromium's `TextGranularity`), and a drag from it goes on by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    #[default]
    Character,
    Word,
    Paragraph,
}

impl Unit {
    /// What a press of `clicks` clicks picks.
    pub fn of(clicks: usize) -> Self {
        match clicks {
            0 | 1 => Self::Character,
            2 => Self::Word,
            _ => Self::Paragraph,
        }
    }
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
    /// The boxes it is in that scroll on their own ([`TextPicks::within`]).
    boxes: Rc<[ScrollHandle]>,
    /// A button's text, which a double or a triple click does not pick (Chromium's `HandleDoubleClick` on a button).
    in_button: bool,
    /// Where its places are in the window, and where the pointer's and the pick's grounds are: apart only for code and
    /// the like, from left to right on screens read from right to left ([`reading::left_to_right`]).
    maps: (HorizontalMap, HorizontalMap),
}

impl Drawn {
    /// What of it can be seen, where the pointer is.
    fn shown(&self) -> Bounds<Pixels> {
        let (own, outer) = self.maps;
        own.bounds_in(outer, self.layout.bounds().intersect(&self.clip))
    }

    /// The place in its text nearest to the pointer at `position`, and whether it ends a line that wraps.
    fn nearest(&self, position: Point<Pixels>) -> (usize, bool) {
        let (own, outer) = self.maps;
        let position = outer.point_in(own, position);
        index_at(&self.layout, self.align, self.layout.bounds(), position)
    }

    /// Where the line that its byte `at` is on ends, for the line break after it to be marked there.
    fn line_end(&self, at: usize) -> Option<Point<Pixels>> {
        let place = self.layout.position_for_index(at)?;
        if self.layout.is_left_to_right() {
            return Some(place);
        }
        let ends = (self.layout.bounds_for_range(0..self.text.len(), self.align).into_iter())
            .filter(|line| line.top() == place.y)
            .map(|line| line.right());
        Some(point(ends.fold(place.x, Pixels::max), place.y))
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
            Some(last) if from < to && self.layout.is_left_to_right() => Some(mark(last.top_right())),
            _ => self.line_end(to).map(mark),
        };
        let breaks = (self.text[from..to].match_indices('\n')).map(|(i, _)| from + i);
        grounds.extend(breaks.filter_map(|at| self.line_end(at).map(mark)));
        grounds.extend(end);
        let (own, outer) = self.maps;
        grounds.into_iter().map(|ground| own.bounds_in(outer, ground)).collect()
    }
}

/// The place `at` in `text`, or the start of the character it is in: a text written on may have changed before it
/// (a reply's Markdown, as it comes).
pub fn boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// Where the words of `text` start and end, as Chromium's ICU breaks them: by its dictionary in Chinese and Japanese,
/// and apart at a colon, or at a full stop not between digits (where ICU4X's rules keep `a:b` and `a.b` together).
fn words(text: &str) -> Vec<usize> {
    let mut bounds: Vec<usize> = (WordSegmenter::new_dictionary(WordBreakInvariantOptions::default()))
        .segment_str(text)
        .collect();
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let apart = (text.char_indices()).filter(|&(i, c)| match c {
        ':' => true,
        '.' => !(digit(text[..i].chars().next_back()) && digit(text[i + 1..].chars().next())),
        _ => false,
    });
    bounds.extend(apart.flat_map(|(i, _)| [i, i + 1]));
    bounds.sort_unstable();
    bounds.dedup();
    bounds
}

/// The word of `text` at `at`: the one after a place between two, but the one before at the end of a line that wraps
/// (`upstream`) or of the text. None in an empty one.
pub fn word_in(text: &str, at: usize, upstream: bool) -> Option<Range<usize>> {
    let bounds = words(text);
    let before = (upstream || at == text.len()) && at > 0;
    let k = if before {
        bounds.iter().rposition(|&b| b < at)?
    } else {
        bounds.iter().rposition(|&b| b <= at)?
    };
    Some(bounds[k]..bounds.get(k + 1).copied().unwrap_or(text.len()))
}

/// How far into a box from its edges a pick's end dragged scrolls it (`kAutoscrollBeltSize`).
const BELT: f32 = 20.;

/// How far Chromium scrolls a box at each frame while a pick's end is dragged at `y` (`AutoscrollController::Animate`
/// with `LayoutBox::CalculateAutoscrollDirection` and `Autoscroll`): as far as it takes to show a pixel at `y`, taken
/// [`BELT`] further out once within it of the box's `top` or `bottom`. Down while positive.
pub fn autoscroll_step(top: Pixels, bottom: Pixels, y: Pixels) -> Pixels {
    let y = y.round();
    if y > bottom - px(BELT) {
        y + px(BELT + 1.) - bottom
    } else if y < top + px(BELT) {
        y - px(BELT) - top
    } else {
        px(0.)
    }
}

/// Where `scroll` is scrolled to after a frame's step for a pick's end dragged at `pointer`, if it moves.
pub fn autoscrolled_to(scroll: &ScrollHandle, pointer: Point<Pixels>) -> Option<Pixels> {
    let bounds = scroll.bounds();
    let step = autoscroll_step(bounds.top(), bounds.bottom(), pointer.y);
    let y = scroll.offset().y;
    let to = (y - step).clamp(-scroll.max_offset().y, px(0.));
    (to != y).then_some(to)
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
    /// What a drag from the press goes on by, and the word or paragraph it picked first.
    unit: Unit,
    base: Option<(Spot, Spot)>,
    /// How many times one was begun, gone on with by a press, or let go of ([`TextPicks::turn`]).
    turn: u64,
    dragging: bool,
    /// Where the button went down on a control among the text (`TextPicks::hold`).
    #[cfg(feature = "canary")]
    held: Option<Point<Pixels>>,
    /// Where the pointer was last while it drags.
    pointer: Option<Point<Pixels>>,
    /// What the conversation scrolls in, and the view that draws it, as it was drawn last.
    scroller: Option<(ScrollHandle, EntityId)>,
    /// The boxes the press was in, of those that scroll on their own, the innermost first: a drag scrolls them before
    /// the conversation, as Chromium goes up from the box pressed (`LayoutBox::FindAutoscrollable`).
    pressed_in: Vec<ScrollHandle>,
    /// How far each box is scrolled, by its key, and whether it was drawn since the pieces were last forgotten.
    boxes: HashMap<SharedString, (ScrollHandle, bool)>,
    /// They stay so while they are not drawn.
    keeps_boxes: bool,
    /// The text is drawn by rows, of which those out of view may be left out ([`TextPicks::by_rows`]): the bars in them.
    row_bars: Option<RowBars>,
    /// It left some out as it was drawn last ([`TextPicks::forget_drawn_in_part`]).
    in_part: bool,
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

    /// Whether the pick starts, and whether it ends, out of the text that starts the boxes of their pieces
    /// ([`Spot::outside`]).
    fn outside(&self) -> (bool, bool) {
        let Some((a, b)) = self.ends.as_ref() else {
            return (false, false);
        };
        if self.place(a) <= self.place(b) {
            (a.outside, b.outside)
        } else {
            (b.outside, a.outside)
        }
    }

    /// The word at `spot`, as Chromium's `ExpandWithGranularity` takes it (`kWord`, `ChooseWordSide`): the one after a
    /// place between two, but the one before at the end of a line that wraps (`upstream`) or of the conversation's
    /// text; at the end of a paragraph, its break, to the start of the next. None in a button.
    fn word_at(&self, spot: &Spot, upstream: bool) -> Option<(Spot, Spot)> {
        let i = *self.places.get(&spot.key)?;
        let piece = &self.drawn[i];
        if piece.in_button {
            return None;
        }
        let text = &piece.text;
        let at = boundary(text, spot.at);
        let next = self.drawn.get(i + 1);
        if let Some(next) = next.filter(|_| at == text.len()) {
            return Some((Spot::new(&piece.key, at), Spot::outside(&next.key)));
        }
        let word = word_in(text, at, upstream)?;
        Some((Spot::new(&piece.key, word.start), Spot::new(&piece.key, word.end)))
    }

    /// The paragraph at `spot`, as Chromium's `ExpandWithGranularity` takes it (`kParagraph`): from after the line break
    /// before it, or before what starts its piece's boxes, to the start of the next (`NextPositionOf(EndOfParagraph)`),
    /// or the end of a table's cell. None in a button.
    fn paragraph_at(&self, spot: &Spot) -> Option<(Spot, Spot)> {
        let i = *self.places.get(&spot.key)?;
        let piece = &self.drawn[i];
        if piece.in_button {
            return None;
        }
        let text = &piece.text;
        let at = boundary(text, spot.at);
        let start = match text[..at].rfind('\n') {
            Some(n) => Spot::new(&piece.key, n + 1),
            None => Spot::outside(&piece.key),
        };
        let in_cell = piece.path.0.last().is_some_and(|&(_, kind)| kind == Kind::Cell);
        let end = match (text[at..].find('\n'), self.drawn.get(i + 1)) {
            (Some(n), _) => Spot::new(&piece.key, at + n + 1),
            (None, Some(next)) if !in_cell => Spot::outside(&next.key),
            (None, _) => Spot::new(&piece.key, text.len()),
        };
        Some((start, end))
    }

    /// What `unit` picks at `spot`: a place, or a word or a paragraph.
    fn unit_at(&self, unit: Unit, spot: &Spot, upstream: bool) -> Option<(Spot, Spot)> {
        match unit {
            Unit::Character => None,
            Unit::Word => self.word_at(spot, upstream),
            Unit::Paragraph => self.paragraph_at(spot),
        }
    }

    /// Moves the pick's end to `spot`, by the unit it was picked by (`ExtendSelectionAsDirectional`): from the start of
    /// the word or paragraph first picked to the end of the one at `spot`, or from its end to the start of that one.
    fn extend_to(&mut self, spot: Spot, upstream: bool) {
        let unit = self.unit_at(self.unit, &spot, upstream);
        self.ends = match (self.base.clone(), unit, self.ends.take()) {
            (Some((first, last)), Some((from, to)), _) => Some(if self.place(&spot) < self.place(&first) {
                (last, from)
            } else {
                (first, to)
            }),
            (_, _, Some((start, _))) => Some((start, spot)),
            (_, _, None) => Some((spot.clone(), spot)),
        };
    }

    fn forget_bars(&self) {
        if let Some(bars) = &self.row_bars {
            bars.forget_drawn();
        }
    }

    /// The bytes picked of piece `i`, which is in `range`, and whether the pick goes on past its end.
    fn in_piece(&self, ((first, from), (last, to)): Ends, i: usize) -> (usize, usize, bool) {
        let text = &self.drawn[i].text;
        let from = if i == first { boundary(text, from) } else { 0 };
        let to = if i == last { boundary(text, to) } else { text.len() };
        (from, to.max(from), i < last)
    }

    /// The place nearest to `position` in the pieces that can be seen, and whether it ends a line that wraps.
    fn spot_at(&self, position: Point<Pixels>) -> Option<(Spot, bool)> {
        let piece = (self.drawn.iter())
            .filter(|piece| {
                let shown = piece.shown();
                shown.size.width > px(0.) && shown.size.height > px(0.)
            })
            .min_by(|a, b| {
                let (a, b) = (distance(a.shown(), position), distance(b.shown(), position));
                a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
            })?;
        // Out of its box, the text beside the box's edge, and not the text scrolled out of it there.
        let position = if piece.boxes.is_empty() {
            position
        } else {
            let shown = piece.shown();
            point(position.x, position.y.min(shown.bottom() - px(1.)).max(shown.top()))
        };
        let (at, upstream) = piece.nearest(position);
        Some((Spot::new(&piece.key, at.min(piece.text.len())), upstream))
    }

    /// What the pointer dragging would scroll, and where to: the innermost box pressed in that can go on, or the
    /// conversation.
    fn to_scroll(&self) -> Option<(&ScrollHandle, Pixels)> {
        let pointer = self.pointer.filter(|_| self.dragging)?;
        let conversation = self.scroller.as_ref().map(|(scroll, _)| scroll);
        (self.pressed_in.iter().chain(conversation))
            .find_map(|scroll| Some((scroll, autoscrolled_to(scroll, pointer)?)))
    }
}

/// What is picked of a text (the conversation's, the cards' over the message box, or a file's Markdown), and where its
/// pieces were drawn, for the mouse to pick by.
#[derive(Clone, Default)]
pub struct TextPicks {
    state: Rc<RefCell<State>>,
    /// The boxes that scroll on their own that the pieces made with this are in, the innermost first.
    boxes: Rc<[ScrollHandle]>,
}

impl TextPicks {
    /// Those of what draws only what is near its view: a box in it is as far scrolled when it is drawn again.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn keeping_boxes() -> Self {
        let picks = Self::default();
        picks.state.borrow_mut().keeps_boxes = true;
        picks
    }

    /// Told as the text is drawn, whether it is `by_rows`, of which those out of view may be left out: a table in one is
    /// then as far scrolled when its row is drawn again, and lies as it did.
    pub fn by_rows(&self, by_rows: bool) {
        let mut state = self.state.borrow_mut();
        if by_rows != state.row_bars.is_some() {
            state.row_bars = by_rows.then(RowBars::default);
        }
    }

    /// The bars in the rows, where the text is drawn [`Self::by_rows`].
    pub fn row_bars(&self) -> Option<RowBars> {
        self.state.borrow().row_bars.clone()
    }

    /// As [`Self::forget_drawn`], as the conversation is drawn without its rows out of view: what is in those stays as far
    /// scrolled as it was.
    pub fn forget_drawn_in_part(&self) {
        let mut state = self.state.borrow_mut();
        state.drawn.clear();
        state.places.clear();
        state.forget_bars();
        state.in_part = true;
    }

    /// The view that drew the conversation last, where it left out rows: a pick that goes on from one row to another
    /// needs those between them, and has it drawn again.
    pub fn drawn_in_part(&self) -> Option<EntityId> {
        let state = self.state.borrow();
        let (_, view) = state.scroller.as_ref().filter(|_| state.in_part)?;
        Some(*view)
    }

    /// How many pieces were drawn since they were last forgotten.
    pub fn count(&self) -> usize {
        self.state.borrow().drawn.len()
    }

    /// Another once something else is picked, or nothing: a drag stays the same.
    pub fn turn(&self) -> u64 {
        self.state.borrow().turn
    }

    /// Whether something is picked, and not only pressed.
    pub fn picked(&self) -> bool {
        self.state.borrow().range().is_some()
    }

    /// How far down the window the pieces the pick goes by were drawn: those it starts and ends in, and those of the word
    /// or paragraph picked first. A press alone has them too, for Shift and a press to pick from there. And where the
    /// boxes in the rows are whose bars are held.
    pub fn held_at(&self) -> Vec<Pixels> {
        let state = self.state.borrow();
        (state.ends.iter().chain(&state.base))
            .flat_map(|(from, to)| [from, to])
            .filter_map(|spot| state.places.get(&spot.key))
            .map(|&piece| state.drawn[piece].layout.bounds().center().y)
            .chain(state.row_bars.iter().flat_map(RowBars::held_at))
            .collect()
    }

    /// How far down the window each piece was drawn.
    pub fn drawn_at(&self) -> Vec<Pixels> {
        let state = self.state.borrow();
        (state.drawn.iter())
            .map(|piece| piece.layout.bounds().center().y)
            .collect()
    }

    /// Forgets where the pieces were drawn: run as the conversation is drawn again, which draws those it still has.
    pub fn forget_drawn(&self) {
        let mut state = self.state.borrow_mut();
        state.drawn.clear();
        state.places.clear();
        state.forget_bars();
        state.in_part = false;
        // A box no longer drawn starts from its top when it is again, as gpui forgets an element's scrolling.
        if !state.keeps_boxes {
            state.boxes.retain(|_, (_, drawn)| std::mem::take(drawn));
        }
    }

    /// What the box `key` scrolls by, one that scrolls on its own: kept while it is drawn.
    pub fn scroll_of(&self, key: impl Into<SharedString>) -> ScrollHandle {
        let mut state = self.state.borrow_mut();
        let (scroll, drawn) = state.boxes.entry(key.into()).or_default();
        *drawn = true;
        scroll.clone()
    }

    /// What the box `key` scrolls by, one whose scrolling gpui keeps, where that would forget it.
    pub(crate) fn kept_scroll(&self, key: &str) -> Option<ScrollHandle> {
        let keeps = {
            let state = self.state.borrow();
            state.keeps_boxes || state.row_bars.is_some()
        };
        keeps.then(|| self.scroll_of(key.to_owned()))
    }

    /// These, for the pieces in the box that `scroll` scrolls.
    pub fn within(&self, scroll: &ScrollHandle) -> Self {
        Self {
            state: self.state.clone(),
            boxes: std::iter::once(scroll).chain(&*self.boxes).cloned().collect(),
        }
    }

    /// Whether the pieces made with these are in a box that scrolls on its own.
    pub fn is_in_box(&self) -> bool {
        !self.boxes.is_empty()
    }

    /// Which these are, apart from the others.
    pub fn place(&self) -> usize {
        Rc::as_ptr(&self.state).addr()
    }

    /// `element`, a piece of text of `mark`, to be picked from.
    pub fn piece<E: Laid>(&self, element: E, mark: Mark) -> Picked<E> {
        Picked {
            element,
            picks: self.clone(),
            mark,
        }
    }

    /// `text` in a box of its own, `key`, of `kind`.
    pub fn text_in(&self, kind: Kind, key: impl Into<SharedString>, text: impl Into<SharedString>) -> AnyElement {
        let text = text.into();
        let piece = self.piece(StyledText::new(text.clone()), Mark::of(kind, key, text.clone()));
        reading::as_it_reads(&text, piece)
    }

    /// `text` in the monospace font, in a block of its own, `key`, from left to right.
    pub fn mono_block(&self, key: impl Into<SharedString>, text: impl Into<SharedString>) -> AnyElement {
        let text = text.into();
        reading::left_to_right(self.piece(mono_text(text.clone()), Mark::of(Kind::Block, key, text)))
    }

    fn drawn(&self, piece: Drawn) {
        let mut state = self.state.borrow_mut();
        // Drawn again in the same frame (laid out once more), where it was drawn first in the text.
        if let Some(&i) = state.places.get(&piece.key) {
            state.drawn[i] = piece;
        } else {
            let i = state.drawn.len();
            state.places.insert(piece.key.clone(), i);
            state.drawn.push(piece);
        }
    }

    /// The button went down at `position` on a control among the text, which moves with it: [`TextPicks::press`], told
    /// next, picks nothing there, and lets go of what was picked.
    #[cfg(feature = "canary")]
    pub fn hold(&self, position: Point<Pixels>) {
        self.state.borrow_mut().held = Some(position);
    }

    /// Starts a pick at `position`: a place, or with two clicks a word, with three or more a paragraph; or with
    /// `extend`, moves the pick's end there. Whether what is picked changed.
    pub fn press(&self, position: Point<Pixels>, extend: bool, clicks: usize) -> bool {
        let mut state = self.state.borrow_mut();
        #[cfg(feature = "canary")]
        if state.held.take() == Some(position) {
            drop(state);
            return self.clear();
        }
        state.turn += 1;
        let before = state.range();
        match state.spot_at(position) {
            Some((spot, upstream)) if extend && state.ends.is_some() => state.extend_to(spot, upstream),
            Some((spot, upstream)) => {
                state.unit = Unit::of(clicks);
                state.base = state.unit_at(state.unit, &spot, upstream);
                state.ends = Some(state.base.clone().unwrap_or_else(|| (spot.clone(), spot)));
            }
            None => {
                state.ends = None;
                state.base = None;
            }
        }
        let pressed = |piece: &&Drawn| (piece.boxes.first()).is_some_and(|scroll| scroll.bounds().contains(&position));
        state.pressed_in = (state.drawn.iter().filter(pressed))
            .map(|piece| piece.boxes.to_vec())
            .max_by_key(Vec::len)
            .unwrap_or_default();
        state.dragging = state.ends.is_some();
        // Nothing scrolls for a press alone, near an edge as it may be: what was pressed would move from under it.
        state.pointer = None;
        state.range() != before
    }

    /// The keys of the pieces the pick goes by, which are to be drawn for it to be known: those it starts and ends in,
    /// and those of the word or paragraph picked first. None while there is no pick.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn held(&self) -> Vec<SharedString> {
        let state = self.state.borrow();
        (state.ends.iter().chain(&state.base))
            .flat_map(|(from, to)| [from.key.clone(), to.key.clone()])
            .collect()
    }

    /// Whether `position` is on a piece that can be seen.
    pub fn on_text(&self, position: Point<Pixels>) -> bool {
        (self.state.borrow().drawn.iter()).any(|piece| piece.shown().contains(&position))
    }

    /// Picks the whole of the text drawn.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn all(&self) {
        let mut state = self.state.borrow_mut();
        let ends = (state.drawn.first().zip(state.drawn.last()))
            .map(|(first, last)| (Spot::new(&first.key, 0), Spot::new(&last.key, last.text.len())));
        state.ends = ends;
        state.unit = Unit::Character;
        state.base = None;
        // The pointer that was dragging would move its end.
        state.dragging = false;
        state.pointer = None;
    }

    /// Forgets how far the boxes whose keys are `gone` were scrolled: a text that is no more had them.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn forget_boxes(&self, gone: impl Fn(&str) -> bool) {
        self.state.borrow_mut().boxes.retain(|key, _| !gone(key));
    }

    /// The keys of the pieces drawn.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn keys(&self) -> Vec<SharedString> {
        self.state.borrow().places.keys().cloned().collect()
    }

    /// Moves the pick's end to `position` while it is dragged. Whether what is picked changed.
    pub fn drag(&self, position: Point<Pixels>) -> bool {
        let mut state = self.state.borrow_mut();
        if !state.dragging {
            return false;
        }
        state.pointer = Some(position);
        let before = state.range();
        if let Some((spot, upstream)) = state.spot_at(position) {
            state.extend_to(spot, upstream);
        }
        state.range() != before
    }

    /// The pick is let go of: the pointer moves it no more.
    pub fn release(&self) {
        let mut state = self.state.borrow_mut();
        state.dragging = false;
        state.pointer = None;
    }

    pub fn dragging(&self) -> bool {
        self.state.borrow().dragging
    }

    /// Picks nothing. Whether something was picked.
    pub fn clear(&self) -> bool {
        let mut state = self.state.borrow_mut();
        let picked = state.range().is_some();
        state.turn += 1;
        state.ends = None;
        state.base = None;
        state.dragging = false;
        state.pointer = None;
        picked
    }

    /// Scrolls the conversation at each frame while a pick's end is dragged near or past its top or bottom edge, as
    /// Chromium's: drawn in the conversation before the box it scrolls (`scroll`), as its glide is.
    pub fn autoscroll_frames(&self, scroll: ScrollHandle) -> impl IntoElement + use<> {
        let picks = self.clone();
        canvas(
            move |_, window, _| {
                if picks.autoscroll(&scroll, window.current_view()) {
                    #[cfg(any(test, feature = "test-support"))]
                    AUTOSCROLLED.set(AUTOSCROLLED.get() + 1);
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
    }

    /// Scrolls by a frame's step under the pointer dragging: the boxes pressed in, or `scroll`, the box `view` draws.
    /// Whether it scrolled.
    fn autoscroll(&self, scroll: &ScrollHandle, view: EntityId) -> bool {
        let mut state = self.state.borrow_mut();
        state.scroller = Some((scroll.clone(), view));
        let Some((scroll, to)) = state.to_scroll() else {
            return false;
        };
        scroll.set_offset(point(scroll.offset().x, to));
        true
    }

    /// The view that draws the box the conversation scrolls in, while the pointer dragging would scroll it or a box in
    /// it.
    fn to_autoscroll(&self) -> Option<EntityId> {
        let state = self.state.borrow();
        state.to_scroll()?;
        state.scroller.as_ref().map(|&(_, view)| view)
    }

    /// Draws what is picked over the text it is drawn after, in the box `scroll` scrolls, and moves the pick's end as
    /// the pointer drags it: for a text drawn by one view with its picks, which the pick's changes draw again.
    pub fn over(&self, scroll: ScrollHandle) -> impl IntoElement + use<> {
        let (picks, over) = (self.clone(), self.clone());
        canvas(
            move |_, window, _| {
                if picks.autoscroll(&scroll, window.current_view()) {
                    window.request_animation_frame();
                }
            },
            move |_, (), window, _| {
                over.paint(window);
                over.listen(window);
            },
        )
        .absolute()
    }

    /// As [`Self::over`], in a conversation, whose box [`Self::autoscroll_frames`] scrolls already.
    #[cfg(feature = "canary")]
    pub fn over_conversation(&self) -> impl IntoElement + use<> {
        let picks = self.clone();
        canvas(
            |_, _, _| {},
            move |_, (), window, _| {
                picks.paint(window);
                picks.listen(window);
            },
        )
        .absolute()
    }

    /// The text picked, as Chromium copies it.
    pub fn text(&self) -> Option<String> {
        self.text_with_lines(|_| false)
    }

    /// [`Self::text`] of what has long paragraphs drawn in parts: a piece is the next line of the one before it where
    /// `is_line` says so of its key.
    pub fn text_with_lines(&self, is_line: impl Fn(&str) -> bool) -> Option<String> {
        let state = self.state.borrow();
        let range @ ((first, _), (last, _)) = state.range()?;
        let mut writer = Writer::default();
        let (starts_outside, ends_outside) = state.outside();
        if starts_outside {
            let path = &state.drawn[first].path;
            let shared = first.checked_sub(1).map_or(0, |i| path.shared(&state.drawn[i].path));
            for &(_, kind) in &path.0[shared..] {
                writer.pass_start(kind, true);
            }
        }
        for i in first..=last {
            let piece = &state.drawn[i];
            if i > first && is_line(&piece.key) {
                writer.write("\n");
            } else if i > first {
                writer.between(&state.drawn[i - 1].path, &piece.path, i < last || !ends_outside);
            }
            let (from, to, _) = state.in_piece(range, i);
            writer.write(&piece.copied.text(&piece.text, from, to));
        }
        Some(writer.text)
    }

    /// Draws the grounds of what is picked, each cut to what its piece is cut to; while it is dragged, its end moved
    /// first to the pointer in the text as the conversation was drawn (scrolled under it).
    pub fn paint(&self, window: &mut Window) {
        let pointer = self.state.borrow().pointer;
        if let Some(pointer) = pointer {
            self.drag(pointer);
        }
        let state = self.state.borrow();
        let Some(range @ ((first, _), (last, _))) = state.range() else {
            return;
        };
        #[cfg(any(test, feature = "test-support"))]
        let mut painted = Vec::new();
        for i in first..=last {
            let piece = &state.drawn[i];
            let (from, to, on) = state.in_piece(range, i);
            let grounds = piece.grounds(from, to, on);
            let clip = piece.maps.0.bounds_in(piece.maps.1, piece.clip);
            window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                for ground in &grounds {
                    window.paint_quad(fill(*ground, overlay(PICKED)));
                }
            });
            #[cfg(any(test, feature = "test-support"))]
            painted.extend(grounds);
        }
        #[cfg(any(test, feature = "test-support"))]
        PAINTED.set(painted);
    }

    /// Moves the pick's end as the pointer drags it, anywhere in the window, and lets it go with the button.
    pub fn listen(&self, window: &mut Window) {
        let view = window.current_view();
        window.on_mouse_event({
            let picks = self.clone();
            move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture || !picks.dragging() {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    picks.release();
                    return;
                }
                if picks.drag(event.position) {
                    cx.notify(view);
                    if let Some(conversation) = picks.drawn_in_part() {
                        cx.notify(conversation);
                    }
                }
                if let Some(conversation) = picks.to_autoscroll() {
                    cx.notify(conversation);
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

#[cfg(any(test, feature = "test-support"))]
impl TextPicks {
    /// The text of each piece drawn, in order.
    pub fn pieces(&self) -> Vec<SharedString> {
        let state = self.state.borrow();
        state.drawn.iter().map(|piece| piece.text.clone()).collect()
    }

    /// Where the byte `at` of the piece drawing `text` was drawn, halfway down its line.
    pub fn place_in(&self, text: &str, at: usize) -> Option<Point<Pixels>> {
        let state = self.state.borrow();
        let piece = state.drawn.iter().find(|piece| piece.text.as_ref() == text)?;
        let (start, place) = (
            piece.layout.position_for_index(0)?,
            piece.layout.position_for_index(at)?,
        );
        // GPUI's place is in a text at the left of its box, however it is aligned.
        let lines = lines_of(&piece.layout, text, 0..text.len(), piece.align, piece.layout.bounds());
        let shift = match lines.first() {
            Some(line) if piece.layout.is_left_to_right() => line.left - start.x,
            _ => px(0.),
        };
        let place = point(place.x + shift, place.y + piece.layout.line_height() / 2.);
        Some(piece.maps.0.point_in(HorizontalMap::default(), place))
    }
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The grounds the layer drew last.
    pub static PAINTED: std::cell::Cell<Vec<Bounds<Pixels>>> = const { std::cell::Cell::new(Vec::new()) };
    /// How many frames the conversation was scrolled under a pick's end dragged, asking for the next.
    pub static AUTOSCROLLED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// An element that lays out a text, which can be picked from.
pub trait Laid: Element {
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
pub struct Mark {
    key: SharedString,
    text: SharedString,
    path: Path,
    copied: Copied,
    /// Whether the text cursor shows over its lines.
    text_cursor: bool,
}

impl Mark {
    pub fn new(key: impl Into<SharedString>, text: SharedString, path: Path, copied: Copied) -> Self {
        Self {
            key: key.into(),
            text,
            path,
            copied,
            text_cursor: true,
        }
    }

    /// `text`, in a box of its own, `key`, of `kind`.
    fn of(kind: Kind, key: impl Into<SharedString>, text: SharedString) -> Self {
        let key = key.into();
        Self::new(key.clone(), text, Path::new(key, kind), Copied::Drawn)
    }

    /// A button's text: the pointer over it is the button's, as a browser's is, and not the text cursor.
    pub fn in_button(self) -> Self {
        Self {
            text_cursor: false,
            ..self
        }
    }
}

/// A piece of text that says where it was drawn, for the mouse to pick by, and shows the text cursor over its lines.
pub struct Picked<E> {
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
        let clip = window.content_mask().bounds;
        // As over a browser's text: over its lines, and not beside them. Those that can be seen alone: a long result is
        // mostly scrolled out of its box.
        let shown = layout.bounds().intersect(&clip);
        let lines = if self.mark.text_cursor && shown.size.height > px(0.) {
            let at = |place| index_at(&layout, align, layout.bounds(), place).0.min(text.len());
            let last = point(shown.right(), shown.bottom() - px(1.));
            lines_of(&layout, text, at(shown.origin)..at(last), align, layout.bounds())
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
            clip,
            boxes: self.picks.boxes.clone(),
            in_button: !self.mark.text_cursor,
            maps: (window.horizontal_map(), window.outer_horizontal_map()),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::md_input::{CODE_CLOSE, CODE_ROOM};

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
                writer.between(&pieces[i - 1].1, at, true);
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
    fn a_pick_from_the_end_of_a_paragraph_starts_with_the_line_break_into_what_follows() {
        let body = ("md", Block);
        // Not the paragraph's empty line, which ends what was written in it.
        assert_eq!(
            copied(&[
                ("", path(&[body, ("md-0", Paragraph)])),
                ("a", path(&[body, ("md-1", Block), ("md-1-0", Block)])),
            ]),
            "\na"
        );
        assert_eq!(
            copied(&[
                ("", path(&[body, ("md-0", Block), ("r0", Block), ("c00", Cell)])),
                ("値", path(&[body, ("md-0", Block), ("r0", Block), ("c01", Cell)])),
            ]),
            "\t値"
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
        let marked = format!("ا{CODE_OPEN}x{CODE_CLOSE}ب");
        let inlines = Inlines {
            text: marked.clone().into(),
            grounds: std::iter::once("ا".len()..marked.len() - "ب".len()).collect(),
            ..Inlines::default()
        };
        assert_eq!(Copied::of(&inlines).text(&marked, 0, marked.len()), "اxب");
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

    /// The words of `text`, apart by `|`.
    fn words_of(text: &str) -> String {
        let bounds = words(text);
        let words: Vec<&str> = bounds.windows(2).map(|w| &text[w[0]..w[1]]).collect();
        words.join("|")
    }

    // As a double click on each character of gasho-web's reply picks in Chromium on Linux.
    #[test]
    fn the_words_are_those_chromium_s_double_click_picks() {
        assert_eq!(
            words_of("Hello, world! foo_bar baz.qux 3.14 1,000 don't a:b a-b"),
            "Hello|,| |world|!| |foo_bar| |baz|.|qux| |3.14| |1,000| |don't| |a|:|b| |a|-|b"
        );
        assert_eq!(
            words_of("全角ＡＢＣ１２３と半角abc、ｶﾀｶﾅ。「かぎ」…終わり"),
            "全角|ＡＢＣ１２３|と|半角|abc|、|ｶﾀｶﾅ|。|「|かぎ|」|…|終|わり"
        );
        assert_eq!(words_of("一行め\n二行め"), "一行|め|\n|二|行|め");
        // But for runs of hiragana, which Chromium's dictionary (ICU4C's) breaks otherwise: ひ|ら|が|な, い|ます.
        assert_eq!(
            words_of("日本語の文章を選ぶ。カタカナとひらがなが混ざるテキストです。"),
            "日本語|の|文章|を|選ぶ|。|カタカナ|と|ひらが|な|が|混ざる|テキスト|です|。"
        );
        assert_eq!(
            words_of("GPUIで描くReactのコンポーネント（部品）を確かめる。東京都に住んでいます"),
            "GPUI|で|描く|React|の|コンポーネント|（|部品|）|を|確かめる|。|東京|都|に|住|んで|いま|す"
        );
    }

    /// Pieces drawn, each its key, its text and where it is; the keys in `buttons` a button's.
    fn drawn(pieces: &[(&'static str, &str, Path)], buttons: &[&str]) -> TextPicks {
        let picks = TextPicks::default();
        for (key, text, path) in pieces {
            picks.drawn(Drawn {
                key: SharedString::from(*key),
                path: path.clone(),
                text: SharedString::from(text.to_string()),
                copied: Copied::Drawn,
                layout: TextLayout::default(),
                align: TextAlign::Left,
                clip: Bounds::default(),
                boxes: Rc::default(),
                in_button: buttons.contains(key),
                maps: Default::default(),
            });
        }
        picks
    }

    /// What `unit` picks at the byte `at` of the piece of `key`, as copied; at the end of a line that wraps there, with
    /// `upstream`.
    fn picked(picks: &TextPicks, unit: Unit, (key, at): (&'static str, usize), upstream: bool) -> String {
        {
            let mut state = picks.state.borrow_mut();
            let ends = state.unit_at(unit, &Spot::new(&SharedString::from(key), at), upstream);
            state.ends = ends;
        }
        picks.text().unwrap_or_default()
    }

    #[test]
    fn a_double_click_picks_the_word_after_a_place_between_two_and_a_paragraph_s_line_break_at_its_end() {
        let body = ("md", Block);
        let picks = drawn(
            &[
                ("copy", "コピー", path(&[body, ("md-0", IconButton)])),
                ("p0", "Hello, world", path(&[body, ("md-1", Paragraph)])),
                ("p1", "後の段落。", path(&[body, ("md-2", Paragraph)])),
            ],
            &["copy"],
        );
        let word = |at, upstream| picked(&picks, Unit::Word, at, upstream);
        assert_eq!(word(("p0", 1), false), "Hello");
        assert_eq!(word(("p0", 5), false), ",");
        // At the end of a line that wraps, the one before it.
        assert_eq!(word(("p0", 5), true), "Hello");
        // At the end of a paragraph, its line break; at the end of the text, its last word.
        assert_eq!(word(("p0", 12), false), "\n");
        assert_eq!(word(("p1", "後の".len()), false), "段落");
        assert_eq!(word(("p1", "後の段落。".len()), false), "。");
        // Not a button's.
        assert_eq!(word(("copy", 3), false), "");
    }

    // As a triple click on each paragraph of gasho-web's replies picks in Chromium on Linux.
    #[test]
    fn a_triple_click_picks_a_paragraph_to_the_start_of_the_next_or_a_cell_s_end() {
        let body = ("md", Block);
        let list = ("md-2", Block);
        let (table, row) = (("md-3", Block), ("md-3-r0", Block));
        let (figure, caption) = (("md-4", Block), ("md-4-caption", Block));
        let picks = drawn(
            &[
                ("h", "見出し", path(&[body, ("md-0", Block)])),
                ("p", "本文の段落", path(&[body, ("md-1", Paragraph)])),
                ("i0", "一つめ", path(&[body, list, ("md-2-0", Block)])),
                ("i1", "二つめ", path(&[body, list, ("md-2-1", Block)])),
                ("c0", "名前", path(&[body, table, row, ("c0", Cell)])),
                ("c1", "値", path(&[body, table, row, ("c1", Cell)])),
                ("lang", "text", path(&[body, figure, caption, ("md-4-lang", Block)])),
                (
                    "copy",
                    "コピー",
                    path(&[body, figure, caption, ("md-4-copy", IconButton)]),
                ),
                (
                    "code",
                    "fn a() {}\nfn b() {}\n",
                    path(&[body, figure, ("md-4-pre", Block)]),
                ),
                ("q", "引用", path(&[body, ("md-5", Block), ("md-5-0", Paragraph)])),
                ("t", "箱", path(&[body, ("md-6", Block), ("md-6-0", TaskItem)])),
                ("o", "番号", path(&[body, ("md-7", Block), ("md-7-0", Block)])),
                ("z", "後", path(&[body, ("md-8", Paragraph)])),
            ],
            &["copy"],
        );
        let paragraph = |at| picked(&picks, Unit::Paragraph, at, false);
        assert_eq!(paragraph(("h", 3)), "見出し\n");
        assert_eq!(paragraph(("p", 0)), "本文の段落\n\n");
        assert_eq!(paragraph(("i0", 0)), "一つめ\n");
        assert_eq!(paragraph(("i1", 3)), "二つめ\n");
        assert_eq!(paragraph(("c0", 0)), "名前");
        assert_eq!(paragraph(("c1", 0)), "値");
        assert_eq!(paragraph(("lang", 0)), "text\n\n");
        assert_eq!(paragraph(("copy", 0)), "");
        assert_eq!(paragraph(("code", 0)), "fn a() {}\n");
        assert_eq!(paragraph(("code", "fn a() {}\nfn".len())), "fn b() {}\n");
        assert_eq!(paragraph(("q", 0)), "引用\n\n");
        // From before a task's box: the space after it, which is its text's, but not the next one's.
        assert_eq!(paragraph(("t", 0)), " 箱\n");
        assert_eq!(paragraph(("z", 0)), "後");
    }

    #[test]
    fn a_drag_from_a_word_or_a_paragraph_goes_on_by_words_or_paragraphs_from_it() {
        let body = ("md", Block);
        let text = "日本語の文章を選ぶ。";
        let picks = drawn(
            &[
                ("p0", text, path(&[body, ("md-0", Paragraph)])),
                ("t", "箱", path(&[body, ("md-1", Block), ("md-1-0", TaskItem)])),
            ],
            &[],
        );
        let drag = |unit, (key, at): (&'static str, usize), (to_key, to): (&'static str, usize)| {
            {
                let mut state = picks.state.borrow_mut();
                state.unit = unit;
                state.base = state.unit_at(unit, &Spot::new(&SharedString::from(key), at), false);
                state.ends = state.base.clone();
                state.extend_to(Spot::new(&SharedString::from(to_key), to), false);
            }
            picks.text().unwrap_or_default()
        };
        let p0 = |word: &str| ("p0", text.find(word).expect("in the paragraph"));
        // On from 文章 to the end of 選ぶ, and back to the start of 日本語.
        assert_eq!(drag(Unit::Word, p0("文"), p0("選")), "文章を選ぶ");
        assert_eq!(drag(Unit::Word, p0("章"), p0("本")), "日本語の文章");
        assert_eq!(drag(Unit::Word, p0("文"), p0("章")), "文章");
        // Each way, the paragraphs whole.
        assert_eq!(drag(Unit::Paragraph, p0("文"), ("t", 0)), "日本語の文章を選ぶ。\n\n 箱");
        assert_eq!(drag(Unit::Paragraph, ("t", 0), p0("文")), "日本語の文章を選ぶ。\n\n 箱");
    }

    #[test]
    fn a_drag_within_20px_of_an_edge_or_past_it_scrolls_as_far_as_shows_a_pixel_20px_further_out() {
        let (top, bottom) = (px(100.), px(500.));
        let step = |y: f32| autoscroll_step(top, bottom, px(y));
        assert_eq!(step(300.), px(0.));
        assert_eq!(step(480.), px(0.));
        assert_eq!(step(481.), px(2.));
        assert_eq!(step(600.), px(121.));
        assert_eq!(step(120.), px(0.));
        assert_eq!(step(119.), px(-1.));
        assert_eq!(step(40.), px(-80.));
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
