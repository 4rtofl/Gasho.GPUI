// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a chapter, one under another in a box that scrolls: only those in view are made, as a chapter may be a
//! whole book. How high the others are is told from how much is in them, for the bar to say how much of the chapter
//! there is; and where one turns out otherwise as it comes into view, what is in view stays where it is.
//!
//! Not `gpui::list`: it knows no height of what it has not laid out, so that its bar needs all of it laid out, by the
//! thread that draws the window, whenever the window's width changes.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::mem;
use std::ops::Range;
use std::rc::Rc;

use gasho_gpui::markdown::{Block, Inline};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    ScrollHandle, SharedString, Style, Window, point, px, relative, size,
};

use super::super::super::fonts::is_cjk;
use super::super::super::scrollbar::THICKNESS;
use super::super::super::tab_stops::{Stop, reveal};
use super::{SIDE, TEXT_WIDTH, picture_width};

/// The size of the text at a scale of 1, and how high a line is to it, as `markdown_view.rs` has them.
const TEXT: f32 = 14.;
const LINE: f32 = 1.625;
/// So many times as far as the view is high from the top, the parts above it are laid out too ([`Heights::laid`]): more
/// than a page of the bar goes.
const NEAR: f64 = 2.;
/// How many frames bring the control Tab came to into view at most: the parts between turn out higher or lower than told
/// as they come into view with it, and move it.
const REVEALS: u8 = 10;

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// How many parts were made.
    pub(in crate::ui::file_viewer) static MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What the height of a part goes by.
#[derive(Clone, Copy, Debug)]
struct Fit {
    /// How wide the column is.
    width: f32,
    /// How large the text is, to its size in a conversation.
    scale: f32,
    /// How high the window is.
    window: f32,
}

impl Fit {
    /// Whether the parts are about as high in `other`. Its width may be without the room of the bar, or with it: the box
    /// is laid out both ways to tell whether it has a bar, which would come and go by how high the parts are told in one.
    fn is(&self, other: &Fit) -> bool {
        (self.width - other.width).abs() <= THICKNESS + 1. && self.scale == other.scale && self.window == other.window
    }
}

/// How much there is of a part, to tell how high it is before it is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Extent {
    Text {
        /// The lines it has at least.
        lines: f32,
        /// How wide its text is on one line, to its size.
        ems: f32,
        /// Its margins, and what is around its text.
        room: f32,
    },
    /// A picture, and the size it has in the book.
    Picture { width: f32, height: f32 },
}

impl Extent {
    pub(super) fn of(block: &Block) -> Self {
        let (mut lines, mut ems, mut room) = (0., 0., 8.);
        measure(block, &mut lines, &mut ems, &mut room);
        Self::Text { lines, ems, room }
    }

    pub(super) fn has_text(&self) -> bool {
        matches!(self, Self::Text { lines, .. } if *lines > 0.)
    }

    fn height(&self, fit: &Fit) -> f32 {
        let width = (fit.width - 2. * SIDE).clamp(1., TEXT_WIDTH);
        match *self {
            Self::Text { lines, ems, room } => {
                let size = TEXT * fit.scale;
                // The last line of a paragraph is half full, as they go.
                room + LINE * size * lines.max(ems * size / width + lines / 2.)
            }
            Self::Picture { width: own, height } => {
                let shown = picture_width(own, height, fit.scale, fit.window).min(width);
                12. + shown * height / own
            }
        }
    }
}

/// Adds how much there is of `block` to `lines`, `ems` and `room`, as [`Extent::Text`] has them.
fn measure(block: &Block, lines: &mut f32, ems: &mut f32, room: &mut f32) {
    match block {
        Block::Paragraph(spans) | Block::Heading { spans, .. } => {
            *lines += 1.;
            measure_spans(spans, lines, ems);
        }
        // Its lines do not wrap.
        Block::CodeBlock { code, .. } => {
            *lines += code.lines().count() as f32;
            *room += 60.;
        }
        Block::List(list) => {
            for block in list.items.iter().flat_map(|item| &item.blocks) {
                measure(block, lines, ems, room);
                *room += 4.;
            }
        }
        Block::Quote(blocks) => {
            for block in blocks {
                measure(block, lines, ems, room);
                *room += 8.;
            }
        }
        Block::Table(table) => {
            // One without a heading has an empty one, which is not drawn.
            let head = Some(&table.head).filter(|head| head.iter().any(|cell| !cell.is_empty()));
            for row in head.into_iter().chain(&table.rows) {
                // As high as the longest of its cells, which share its width.
                let longest = (row.iter())
                    .map(|cell| {
                        let mut cells = (1., 0.);
                        measure_spans(cell, &mut cells.0, &mut cells.1);
                        cells
                    })
                    .fold((1f32, 0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)));
                *lines += longest.0;
                *ems += longest.1 * row.len() as f32;
                *room += 17.;
            }
        }
        Block::Rule => *room += 25.,
        Block::Html(text) => *ems += text.chars().count() as f32,
    }
}

fn measure_spans(spans: &[Inline], lines: &mut f32, ems: &mut f32) {
    for span in spans {
        match span {
            Inline::Text(text) | Inline::Code(text) => {
                *ems += text.chars().map(|c| if is_cjk(c) { 1. } else { 0.55 }).sum::<f32>();
            }
            Inline::Break => *lines += 1.,
            Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) => {
                measure_spans(spans, lines, ems);
            }
            Inline::Link { label, .. } => measure_spans(label, lines, ems),
            Inline::Image { alt, .. } => *ems += alt.chars().count() as f32,
        }
    }
}

/// How high the parts are: as each was laid out last, or as is told of it until it is.
pub(super) struct Heights {
    extents: Vec<Extent>,
    of: Vec<f32>,
    /// What they are the heights in.
    fit: Option<Fit>,
    /// How wide the column was as they were laid out last: as `fit` has it, but for the room of the bar.
    width: f32,
    /// So many of the first ones are as they were laid out, and none is as told.
    laid: usize,
    /// How far under the top of what scrolls the first part is: once those out of view above turn out higher or lower
    /// than was told, this is no longer 0, for what is in view not to move.
    top: f64,
    /// The part at the top of the view, and how much of it is above that.
    at: (usize, f32),
    /// The parts that were in view.
    shown: Range<usize>,
    /// How far down the box was left scrolled then.
    scrolled: f64,
    /// Whether the last part is to be at the bottom of the view as they are drawn next.
    ends: bool,
    /// The part and the id of the control that had the focus of the Viewer last, and for how many frames more it is
    /// brought into view.
    focused: Option<(usize, SharedString)>,
    reveals: u8,
}

/// The parts in view.
#[derive(Debug, PartialEq)]
struct Placed {
    shown: Range<usize>,
    /// Where the first of them is, from the view's top.
    top: f32,
    /// How far down the box is scrolled then.
    scrolled: f64,
    /// Whether it is to be put there. Not by less than it shows: the box goes as far as whole pixels of the screen do, a
    /// little past the parts, and is left there.
    moved: bool,
    /// Whether they are to be placed once more as the box rests.
    again: bool,
}

impl Heights {
    /// Those of parts as large as `extents`: one at least.
    pub(super) fn new(extents: Vec<Extent>) -> Self {
        Self {
            extents,
            of: Vec::new(),
            fit: None,
            width: 0.,
            laid: 0,
            top: 0.,
            at: (0, 0.),
            shown: 0..0,
            scrolled: 0.,
            ends: false,
            focused: None,
            reveals: 0,
        }
    }

    /// Has the part `part` at the top of the view as they are drawn next.
    pub(super) fn go_to(&mut self, part: usize) {
        self.at = (part.min(self.extents.len() - 1), 0.);
        self.fit = None;
        self.ends = false;
    }

    /// Has them scrolled to their end as they are drawn next, which may be further down than was told; or no longer
    /// (`ends`), once they are scrolled elsewhere.
    pub(super) fn go_to_end(&mut self, ends: bool) {
        self.ends = ends;
    }

    /// How high they are together in `fit`.
    fn total(&self, fit: &Fit) -> f64 {
        if self.fit.is_some_and(|own| own.is(fit)) {
            let count = self.of.len();
            let grown: f64 = (self.at.0..count).map(|part| f64::from(self.grown(part, fit))).sum();
            (self.top + self.sum(0..count) + grown).max(0.)
        } else {
            self.extents.iter().map(|extent| f64::from(extent.height(fit))).sum()
        }
    }

    /// How much higher than it was laid out last the part `part` is in `fit`, which is as wide but for the room of the
    /// bar: a picture, which is lower there. Were it told as high as it was, a chapter that fits with that room given up
    /// alone would be told to fit without, and its bar come and go with each frame.
    fn grown(&self, part: usize, fit: &Fit) -> f32 {
        let extent = &self.extents[part];
        if fit.width == self.width || !matches!(extent, Extent::Picture { .. }) {
            return 0.;
        }
        let own = Fit {
            width: self.width,
            ..*fit
        };
        extent.height(fit) - extent.height(&own)
    }

    fn sum(&self, parts: Range<usize>) -> f64 {
        self.of[parts].iter().copied().map(f64::from).sum()
    }

    /// The parts in a view `high` high of a box scrolled `scrolled` down. `measure` lays one out and tells how high it
    /// is: each in view, and those that `kept` has besides, given the ones in view.
    fn place<K: IntoIterator<Item = usize>>(
        &mut self,
        fit: Fit,
        scrolled: f64,
        high: f32,
        kept: impl FnOnce(&Range<usize>) -> K,
        mut measure: impl FnMut(usize) -> f32,
    ) -> Placed {
        let mut measured = |heights: &mut Self, part: usize| {
            heights.of[part] = measure(part);
            heights.of[part]
        };
        let anew = !self.fit.is_some_and(|own| own.is(&fit));
        if anew {
            self.of = self.extents.iter().map(|extent| extent.height(&fit)).collect();
            self.fit = Some(fit);
            self.top = 0.;
            self.laid = 0;
        } else if fit.width != self.width {
            for part in 0..self.of.len() {
                let grown = self.grown(part, &fit);
                self.of[part] += grown;
                if part < self.at.0 {
                    self.top -= f64::from(grown);
                }
            }
            self.laid = 0;
        }
        self.width = fit.width;
        let count = self.of.len();
        // As far as the bar goes, by a leap: that was told from parts not laid out yet, which a step does not pass over.
        let to_end = !anew
            && (mem::take(&mut self.ends)
                || (scrolled + f64::from(high) > self.total(&fit) - 1.
                    && !self.shown.contains(&self.under(scrolled).0)));
        // The part to go from, and where it is from the view's top.
        let (mut first, mut top) = if anew {
            let (part, above) = self.at;
            (part, -above * measured(self, part))
        } else if scrolled <= 0. {
            measured(self, 0);
            (0, 0.)
        } else if to_end {
            (count - 1, high - measured(self, count - 1))
        } else {
            let (part, top) = self.under(scrolled);
            let start = self.shown.start;
            let start_top = if part < start {
                top + self.sum(part..start) as f32
            } else {
                high
            };
            if start_top < high {
                // What was in view still is, further down: it stays there, however high those that come in above it are.
                measured(self, start);
                (start, start_top)
            } else {
                let told = self.of[part];
                let height = measured(self, part);
                let top = if top >= 0. {
                    top
                } else if part < self.shown.end {
                    // What is under it is where it was.
                    top + told - height
                } else {
                    // Come to from above it: no further into it than asked, nor past its end.
                    top.max(top * height / told)
                };
                (part, top)
            }
        };
        let mut end = first + 1;
        let mut bottom = top + self.of[first];
        while top > 0. && first > 0 {
            first -= 1;
            top -= measured(self, first);
        }
        if first == 0 && top > 0. {
            bottom -= top;
            top = 0.;
        }
        while bottom < high && end < count {
            bottom += measured(self, end);
            end += 1;
        }
        if bottom < high {
            // The last is at the view's bottom, unless they all have room in it.
            top += high - bottom;
            while top > 0. && first > 0 {
                first -= 1;
                top -= measured(self, first);
            }
            if first == 0 {
                top = top.min(0.);
            }
        }
        let shown = first..end;
        for part in kept(&shown) {
            if part < count && !shown.contains(&part) {
                measured(self, part);
            }
        }
        // Near the first, once nothing scrolls the box: a page of its bar, which stops where the box is put elsewhere on
        // its way, goes from there with nothing left to turn out higher or lower than told.
        let near = first > self.laid && scrolled < NEAR * f64::from(high);
        let rests = near && !anew && (scrolled - self.scrolled).abs() < 0.01;
        if rests {
            for part in self.laid..first {
                measured(self, part);
            }
            self.laid = first;
        }
        let before = self.sum(0..first);
        let was = scrolled;
        let scrolled = if anew || rests || first == 0 || scrolled < f64::from(high) {
            // Near the first, which is where the box starts.
            self.top = 0.;
            before - f64::from(top)
        } else if to_end {
            self.top + before - f64::from(top)
        } else {
            // Told as it is: what scrolls the box by itself, as its bar does, goes on from there.
            self.top = scrolled + f64::from(top) - before;
            scrolled
        };
        self.at = (first, -top / self.of[first].max(1.));
        self.shown = shown.clone();
        let moved = (scrolled - was).abs() > 0.5;
        self.scrolled = if moved { scrolled } else { was };
        Placed {
            shown,
            top,
            scrolled,
            moved,
            again: near && !rests,
        }
    }

    /// The part at the top of the view of a box scrolled `scrolled` down, and where it is from there.
    fn under(&self, scrolled: f64) -> (usize, f32) {
        let mut top = self.top - scrolled;
        for (part, height) in self.of.iter().enumerate() {
            let bottom = top + f64::from(*height);
            if bottom > 0. {
                return (part, top as f32);
            }
            top = bottom;
        }
        let last = self.of.len() - 1;
        (last, (top - f64::from(self.of[last])) as f32)
    }

    /// Where the part `part` is from the view's top.
    fn place_of(&self, part: usize, placed: &Placed) -> f32 {
        let first = placed.shown.start;
        if part < first {
            placed.top - self.sum(part..first) as f32
        } else {
            placed.top + self.sum(first..part) as f32
        }
    }
}

/// A part to be made.
#[derive(Clone, Copy)]
pub(super) struct Wanted {
    pub(super) part: usize,
    /// It is out of view, and made for Tab to come to it alone: the text around it is not what is above and under it.
    pub(super) apart: bool,
}

/// What has the focus.
pub(super) enum Focus {
    Control(Focused),
    /// The text around them, once it is pressed.
    Text,
    /// Something else of the Viewer.
    Beside,
    /// Nothing of the Viewer: a palette over it, say, which gives the focus back as it closes.
    Away,
}

/// A control in a part, which has the focus.
pub(super) struct Focused {
    pub(super) part: usize,
    pub(super) id: SharedString,
    pub(super) stop: Stop,
    /// Whether a key brought the focus to it.
    pub(super) by_key: bool,
}

type MakePart = dyn Fn(Wanted, &mut Window, &mut App) -> AnyElement;
type FindFocused = dyn Fn(&Window, &App) -> Focus;

/// The parts of `heights`, each made by `part`, in the box `scroll` scrolls. Their text is `scale` times as large as a
/// conversation's.
pub(super) fn column(
    heights: Rc<RefCell<Heights>>,
    scroll: &ScrollHandle,
    scale: f32,
    part: impl Fn(Wanted, &mut Window, &mut App) -> AnyElement + 'static,
) -> Column {
    Column {
        heights,
        scroll: scroll.clone(),
        scale,
        kept: BTreeSet::new(),
        controls: [].into(),
        focused: None,
        part: Box::new(part),
    }
}

pub(super) struct Column {
    heights: Rc<RefCell<Heights>>,
    scroll: ScrollHandle,
    scale: f32,
    kept: BTreeSet<usize>,
    /// The parts with controls Tab comes to, in their order.
    controls: Rc<[usize]>,
    focused: Option<Box<FindFocused>>,
    part: Box<MakePart>,
}

/// The parts made, which of them are in view, and which are drawn besides, for Tab to come to them.
pub(super) struct Made {
    parts: BTreeMap<usize, AnyElement>,
    shown: Range<usize>,
    reached: BTreeSet<usize>,
}

/// The parts of `controls`, which are in order, that Tab comes to from the part `focused`, that part among them, and from
/// what is around the parts: as `lazy_rows.rs` has them of rows.
fn reached(controls: &[usize], focused: Option<usize>) -> BTreeSet<usize> {
    let around = focused.into_iter().flat_map(|part| {
        let at = controls.partition_point(|control| *control < part);
        let after = at + usize::from(controls.get(at) == Some(&part));
        let before = at.checked_sub(1).and_then(|before| controls.get(before));
        [Some(&part), before, controls.get(after)]
            .into_iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>()
    });
    (controls.first().into_iter().chain(controls.last()).copied())
        .chain(around)
        .collect()
}

impl Column {
    /// Lays `parts` out also while they are out of view, for what is picked of them to be known; and with them the one
    /// after those in view, which a pick at their end goes to.
    pub(super) fn keeps(mut self, parts: BTreeSet<usize>) -> Self {
        self.kept = parts;
        self
    }

    /// Tab goes through the controls in the parts `controls`, `focused` telling whether one has the focus: those it goes
    /// on to are drawn out of view too, and the one a key brings the focus to comes into view.
    pub(super) fn focused_from(
        mut self,
        controls: Rc<[usize]>,
        focused: impl Fn(&Window, &App) -> Focus + 'static,
    ) -> Self {
        self.controls = controls;
        self.focused = Some(Box::new(focused));
        self
    }

    /// Brings the control with the focus into view once a key gave it that, however the parts around it turn out; but not
    /// as it is given back, for the text to stay where it is read. Whether it moved.
    fn reveal(&self, focus: &Focus, heights: &mut Heights) -> bool {
        let focused = match focus {
            Focus::Control(focused) => focused,
            Focus::Text | Focus::Beside => {
                heights.focused = None;
                return false;
            }
            Focus::Away => return false,
        };
        if (heights.focused.as_ref()).is_none_or(|(_, id)| *id != focused.id) {
            heights.focused = Some((focused.part, focused.id.clone()));
            heights.reveals = if focused.by_key { REVEALS } else { 0 };
        }
        if heights.reveals == 0 {
            return false;
        }
        let before = self.scroll.offset().y;
        reveal(focused.stop.bounds(), [&self.scroll]);
        let moved = (self.scroll.offset().y - before).abs() > px(0.5);
        heights.reveals = if moved { heights.reveals - 1 } else { 0 };
        moved
    }

    fn fit(&self, width: Pixels, window: &Window) -> Fit {
        Fit {
            width: width.into(),
            scale: self.scale,
            window: window.viewport_size().height.into(),
        }
    }
}

impl Element for Column {
    type RequestLayoutState = ();
    type PrepaintState = Made;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            flex_shrink: 0.,
            ..Style::default()
        };
        style.size.width = relative(1.).into();
        let (heights, fit) = (self.heights.clone(), self.fit(px(0.), window));
        let id = window.request_measured_layout(style, move |known, available, _, _| {
            let width = known.width.or(match available.width {
                AvailableSpace::Definite(width) => Some(width),
                AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
            });
            let Some(width) = width else {
                return size(px(0.), px(0.));
            };
            let fit = Fit {
                width: width.into(),
                ..fit
            };
            size(width, px(heights.borrow().total(&fit) as f32))
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Made {
        let (view, offset) = (self.scroll.bounds(), self.scroll.offset());
        let fit = self.fit(bounds.size.width, window);
        let space = size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MinContent);
        let focus = (self.focused.as_ref()).map_or(Focus::Away, |focused| focused(window, cx));
        let focused = match &focus {
            Focus::Control(focused) => Some(focused.part),
            Focus::Text | Focus::Beside => None,
            // The focus is given back to what is drawn alone.
            Focus::Away => self.heights.borrow().focused.as_ref().map(|(part, _)| *part),
        };
        // The parts Tab goes on to, and those of them that nothing else has made.
        let reached_apart = RefCell::new((BTreeSet::<usize>::new(), BTreeSet::<usize>::new()));
        let kept = |shown: &Range<usize>| {
            let mut kept = self.kept.clone();
            if !kept.is_empty() {
                kept.insert(shown.end);
            }
            let reached = if matches!(focus, Focus::Text) {
                // From where it is read, on and back: those of the part at the top may all be above the view, or none.
                let next = self.controls.partition_point(|control| *control < shown.start);
                let from = next.saturating_sub(1);
                self.controls[from..].iter().take(3).copied().collect()
            } else {
                reached(&self.controls, focused)
            };
            let is_apart = |part: &&usize| !shown.contains(*part) && !kept.contains(*part);
            let apart = reached.iter().filter(is_apart).copied().collect();
            kept.extend(&reached);
            *reached_apart.borrow_mut() = (reached, apart);
            kept
        };
        let mut parts = BTreeMap::new();
        let mut heights = self.heights.borrow_mut();
        let scrolled = -f64::from(f32::from(offset.y));
        let placed = heights.place(fit, scrolled, view.size.height.into(), kept, |part| {
            #[cfg(all(test, target_os = "linux"))]
            MADE.set(MADE.get() + 1);
            let apart = reached_apart.borrow().1.contains(&part);
            let mut element = (self.part)(Wanted { part, apart }, window, cx);
            let height = element.layout_as_root(space, window, cx).height;
            parts.insert(part, element);
            height.into()
        });
        // In their order, as what is picked goes by.
        let mut under = None;
        for (part, element) in &mut parts {
            let top = match under {
                Some((next, top)) if next == *part => top,
                _ => heights.place_of(*part, &placed),
            };
            element.prepaint_at(point(bounds.left(), view.top() + px(top)), window, cx);
            under = Some((part + 1, top + heights.of[*part]));
        }
        if placed.moved {
            (self.scroll).set_offset(point(offset.x, px(-placed.scrolled as f32)));
        }
        let revealed = self.reveal(&focus, &mut heights);
        if placed.moved
            || revealed
            || placed.again
            || (heights.total(&fit) - f64::from(f32::from(bounds.size.height))).abs() > 1.
        {
            // Laid out again, as high as the parts turned out.
            window.request_animation_frame();
        }
        Made {
            parts,
            shown: placed.shown,
            reached: reached_apart.into_inner().0,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        made: &mut Made,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (part, element) in &mut made.parts {
            if made.shown.contains(part) || made.reached.contains(part) {
                element.paint(window, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIGH: f32 = 100.;

    fn fit(width: f32) -> Fit {
        Fit {
            width,
            scale: 1.,
            window: 900.,
        }
    }

    /// 1000 parts told to be 30.75px high, a line each, and drawn from their top.
    fn heights() -> Heights {
        let extent = Extent::Text {
            lines: 1.,
            ems: 1.,
            room: 8.,
        };
        let mut heights = Heights::new(vec![extent; 1000]);
        at(&mut heights, 0., 0, 30.75);
        heights
    }

    fn none(shown: &Range<usize>) -> Range<usize> {
        shown.clone()
    }

    /// Where the part `part` is in a view of the box scrolled `scrolled` down, whose parts turn out `high` high each.
    fn at(heights: &mut Heights, scrolled: f64, part: usize, high: f32) -> (f32, f64) {
        let placed = heights.place(fit(500.), scrolled, HIGH, none, |_| high);
        assert!(placed.shown.contains(&part), "{part} in {placed:?}");
        (heights.place_of(part, &placed), placed.scrolled)
    }

    // At its end the box is scrolled as far as whole pixels go, which is a little past the parts: those above are told
    // anew as the window is made wider, and turn out higher by less than what moves the box.
    #[test]
    fn a_box_a_little_past_the_end_of_its_parts_comes_to_rest() {
        let line = heights().extents[0];
        let mut heights = Heights::new(vec![line; 5]);
        let mut rests = |width: f32, scrolled: f64| {
            let mut placed = (0..4).map(|_| heights.place(fit(width), scrolled, HIGH, none, |_| 31.));
            placed.any(|placed| !placed.again)
        };
        assert!(rests(500., 0.));
        // They are 155px high together.
        assert!(rests(500., 55.));
        assert!(rests(520., 55.));
    }

    #[test]
    fn the_controls_tab_goes_on_to_are_reached_out_of_view_too() {
        let reached = |focused| reached(&[3, 10, 20, 90], focused).into_iter().collect::<Vec<_>>();
        // None has the focus: the first and the last, which Tab comes to from around the parts.
        assert_eq!(reached(None), [3, 90]);
        // The one that has it, with those on either side of it.
        assert_eq!(reached(Some(10)), [3, 10, 20, 90]);
        assert_eq!(reached(Some(3)), [3, 10, 90]);
        assert_eq!(reached(Some(90)), [3, 20, 90]);
        assert!(super::reached(&[], None).is_empty());
    }

    #[test]
    fn only_the_parts_in_view_are_measured() {
        let mut heights = heights();
        heights.go_to(0);
        let mut measured = Vec::new();
        let placed = heights.place(fit(500.), 0., HIGH, none, |part| {
            measured.push(part);
            30.
        });
        assert_eq!((measured, placed.shown), (vec![0, 1, 2, 3], 0..4));
        assert_eq!((placed.top, placed.scrolled), (0., 0.));
        // And those kept.
        let mut measured = Vec::new();
        heights.place(
            fit(500.),
            3075.,
            HIGH,
            |shown| 1..shown.start,
            |part| {
                measured.push(part);
                30.
            },
        );
        measured.sort_unstable();
        measured.dedup();
        assert_eq!((measured[0], measured.len()), (1, measured[measured.len() - 1]));
    }

    #[test]
    fn what_is_in_view_stays_as_parts_above_it_turn_out_higher_or_lower_than_told() {
        // A step may be longer than the parts that come into view are high.
        for (high, step) in [(12., 3.), (90., 3.), (12., 45.), (90., 45.)] {
            let mut heights = heights();
            // Far from what was drawn, as by the bar.
            let (mut top, mut scrolled) = at(&mut heights, 15_000., 488, high);
            while top + step < HIGH - 1. {
                let (next, now) = at(&mut heights, scrolled - f64::from(step), 488, high);
                assert!((next - top - step).abs() < 0.1, "{high}: {top} to {next}");
                (top, scrolled) = (next, now);
            }
        }
    }

    // Further than the view is high in a step, as two pages before the next frame are.
    #[test]
    fn a_step_down_into_a_part_goes_no_further_than_asked_and_not_back_out_of_it() {
        for high in [3_000., 12_000.] {
            let line = Extent::Text {
                lines: 1.,
                ems: 1.,
                room: 8.,
            };
            // A table, say, told to be 6833px high.
            let table = Extent::Text {
                lines: 300.,
                ems: 1.,
                room: 8.,
            };
            let mut heights = Heights::new([vec![line; 10], vec![table], vec![line; 10]].concat());
            let mut place = |scrolled| {
                let placed = heights.place(
                    fit(500.),
                    scrolled,
                    HIGH,
                    none,
                    |part| {
                        if part == 10 { high } else { 30.75 }
                    },
                );
                heights.place_of(10, &placed)
            };
            place(0.);
            let top = place(400.);
            assert!((-92.6..0.).contains(&top), "{high}: {top}");
        }
    }

    #[test]
    fn both_ends_are_come_to_whatever_the_parts_between_turn_out() {
        for high in [12., 90.] {
            let mut heights = heights();
            at(&mut heights, 15_000., 488, high);
            let end = heights.total(&fit(500.)) - f64::from(HIGH);
            let (last, scrolled) = at(&mut heights, end, 999, high);
            assert!((last + high - HIGH).abs() < 0.1, "{last}");
            let end = heights.total(&fit(500.)) - f64::from(HIGH);
            assert!((scrolled - end).abs() < 0.1, "{scrolled} of {end}");
            // It stays there.
            assert!((at(&mut heights, scrolled, 999, high).0 - last).abs() < 0.1);
            assert_eq!(at(&mut heights, 0., 0, high), (0., 0.));
        }
    }

    // The end told is nearer than it turns out to be.
    #[test]
    fn the_end_asked_for_is_come_to_also_from_little_above_it() {
        let mut heights = heights();
        at(&mut heights, 30_600., 995, 90.);
        let end = heights.total(&fit(500.)) - f64::from(HIGH);
        heights.go_to_end(true);
        let (last, scrolled) = at(&mut heights, end, 999, 90.);
        assert!((last + 90. - HIGH).abs() < 0.1, "{last}");
        // Once: it is scrolled from there as from anywhere.
        let (now, _) = at(&mut heights, scrolled - 40., 999, 90.);
        assert!((now - last - 40.).abs() < 0.1, "{now}");
        // Nor once another place is asked for before they are drawn.
        heights.go_to_end(true);
        heights.go_to(5);
        let (_, scrolled) = at(&mut heights, scrolled, 5, 90.);
        assert_eq!(at(&mut heights, scrolled, 5, 90.).0, 0.);
    }

    #[test]
    fn no_part_is_passed_over_by_steps_to_the_end() {
        let mut heights = heights();
        // To shortly before the last ones, which turn out three times as high as told.
        let (_, mut scrolled) = at(&mut heights, 30_750. - 400., 987, 90.);
        let mut last = 988;
        for _ in 0..40 {
            let end = heights.total(&fit(500.)) - f64::from(HIGH);
            let placed = heights.place(fit(500.), (scrolled + 80.).min(end), HIGH, none, |_| 90.);
            assert!(placed.shown.start <= last, "{last} to {placed:?}");
            (last, scrolled) = (placed.shown.end, placed.scrolled);
        }
        assert_eq!(last, 1000);
    }

    // It would come and go with each frame, of a chapter about as high as the box.
    #[test]
    fn a_bar_does_not_change_how_high_the_parts_are_told() {
        let mut heights = heights();
        at(&mut heights, 0., 0, 60.);
        assert_eq!(heights.total(&fit(500.)), heights.total(&fit(500. - THICKNESS)));
        assert_ne!(heights.total(&fit(500.)), heights.total(&fit(300.)));
    }

    // A picture is lower without the room of the bar: a chapter that fits only then would have its bar come and go.
    #[test]
    fn a_picture_is_told_as_high_as_it_is_with_the_bar_and_without() {
        let picture = Extent::Picture {
            width: 1000.,
            height: 1000.,
        };
        let mut heights = Heights::new(vec![picture; 3]);
        let [with, without] = [fit(500. - THICKNESS), fit(500.)];
        let high = |fit: &Fit| picture.height(fit);
        for (laid, other) in [(without, with), (with, without), (without, with)] {
            heights.place(laid, 0., HIGH, none, |_| high(&laid));
            for fit in [laid, other] {
                let told = heights.total(&fit);
                assert!((told - 3. * f64::from(high(&fit))).abs() < 0.1, "{told} in {fit:?}");
            }
        }
    }

    // The bar's page would end where the way is found to be another length.
    #[test]
    fn a_page_up_to_the_first_part_is_as_long_as_it_was_told() {
        for high in [12., 90.] {
            let mut heights = heights();
            heights.go_to(6);
            let mut scrolled = 0.;
            for _ in 0..4 {
                scrolled = heights.place(fit(500.), scrolled, HIGH, none, |_| high).scrolled;
            }
            while scrolled > 5. {
                scrolled -= 5.;
                let placed = heights.place(fit(500.), scrolled, HIGH, none, |_| high);
                assert!(
                    (placed.scrolled - scrolled).abs() < 0.1,
                    "{placed:?}, not at {scrolled}"
                );
            }
        }
    }

    #[test]
    fn the_part_at_the_top_stays_there_in_another_width() {
        let mut heights = heights();
        let (top, scrolled) = at(&mut heights, 15_000., 488, 30.);
        let placed = heights.place(fit(300.), scrolled, HIGH, none, |_| 60.);
        let first = placed.shown.start;
        assert!(first == 487 || first == 488, "{placed:?}");
        assert!(top.abs() < 31. && placed.top.abs() < 60., "{top} {placed:?}");
        // One gone to is at the top.
        heights.go_to(700);
        let placed = heights.place(fit(300.), placed.scrolled, HIGH, none, |_| 60.);
        assert_eq!((placed.shown.start, placed.top), (700, 0.));
        // All of a short chapter is from its top.
        let mut heights = Heights::new(vec![
            Extent::Picture {
                width: 10.,
                height: 10.
            };
            2
        ]);
        heights.go_to(1);
        let placed = heights.place(fit(300.), 0., HIGH, none, |_| 20.);
        assert_eq!((placed.shown, placed.top, placed.scrolled), (0..2, 0., 0.));
    }

    #[test]
    fn a_part_is_told_as_high_as_its_lines() {
        let told = |block: &Block, width| Extent::of(block).height(&fit(width));
        let paragraph = |text: String| Block::Paragraph(vec![Inline::Text(text)]);
        let line = LINE * TEXT;
        assert_eq!(told(&paragraph("あ".into()), 500.), 8. + line);
        // 32 letters to a line of 460px: 10 lines of them.
        let long = told(&paragraph("あ".repeat(328)), 500.);
        assert!((long - 8. - 10.5 * line).abs() < line, "{long}");
        assert!(told(&paragraph("a".repeat(328)), 500.) < long);
        let wide = Extent::Picture {
            width: 1000.,
            height: 500.,
        };
        assert_eq!(wide.height(&fit(300.)), 12. + 130.);
    }
}
