// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Jupyter Notebook drawn as its cells, in the Viewer and in the file panel: Markdown as the conversation draws it,
//! code in its box with the number of its run beside it, and its results under it.
//!
//! The source of a cell and each of its results are parts, of any height, and all are laid out once to know it. From then
//! on only those near what is seen are, with room left for the others, until the width has changed; and, wherever they
//! are, those Tab goes on to and those the pick goes through.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::future::poll_fn;
use std::iter;
use std::ops::Range;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};

use gasho_gpui::attachment::{MAX_THUMBNAIL_PIXELS, decoded_pixels, first_gif_frame, image_dimensions};
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::i18n;
use gasho_gpui::markdown::{Block, Html, parse};
use gpui::{
    AnyElement, App, Bounds, Context, CursorStyle, Display, Element, ElementId, FlexDirection, FocusHandle, FontStyle,
    FontWeight, GlobalElementId, HighlightStyle, Hsla, Image, ImageFormat, InspectorElementId, KeyDownEvent, LayoutId,
    MouseButton, MouseDownEvent, Pixels, Point, Render, RenderImage, Rgba, SMOOTH_SVG_SCALE_FACTOR, ScrollEvent,
    ScrollHandle, SharedString, SvgRenderer, Task, UnderlineStyle, WeakEntity, Window, canvas, div, img, point,
    prelude::*, px, relative,
};

use super::super::conversation_pick::TextPicks;
use super::super::detail::markdown_body_among;
use super::super::files_panel::{LINE_HEIGHT, Lines, TEXT_SIZE, WithPick, follow_pick, sideways};
use super::super::focus_ring::watch_pointer;
use super::super::fonts::is_cjk;
use super::super::lazy_rows::lazy_rows;
use super::super::media::read_gif;
use super::super::pick_text::Pick;
use super::super::reading;
use super::super::rich_text::{Inlines, Piece, rich_text};
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::theme::{
    AMBER, AMBER_200, AMBER_300, BLUE_300, BLUE_400, CYAN_200, CYAN_300, EMERALD_300, EMERALD_400, FOREGROUND, MONO,
    MUTED_FG, RADIUS_MD, RED_300, RED_400, RED_500, SURFACE, TwText, VIOLET_300, VIOLET_400, rgb, soft,
};
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, terminal};
use super::ansi::{Color, Mark, Style, Written};
use super::diagram_fence::apart;
use super::json_pane::Place;
use super::notebook::{self, CellKind, Notebook, Output, Picture, Said, Tone};

/// How far around what is seen the parts are drawn, and their pictures kept decoded, in heights of the box.
const DRAWN: f32 = 1.;
const KEPT: f32 = 3.;
const PADDING: f32 = 12.;
/// How near to their end the parts are at it: it is a pixel of the screen or two further by the rounding alone
/// ([`Laid::measured`]).
const AT_END: f32 = 2.;
/// Under each part, and under the last of a cell.
const BETWEEN: f32 = 8.;
const GAP: f32 = 16.;
/// The column of the numbers, in which `[1234]` fits, and the room beside it.
const NUMBERS: f32 = 44.;
const BESIDE: f32 = 8.;
/// Left and right of the lines of a result, as of the code over it.
const LINE_PADDING: f32 = 14.;
/// How many of the lines that seem the widest are measured.
const MEASURED: usize = 8;
/// The least contrast of a color of a text with the ground: a notebook may be made on another, and on the grounds of an
/// error and a warning Light's own colors have less.
const LEAST_CONTRAST: f32 = 4.5;
/// The box of a picture whose size is not known yet, and the height of what is said of one that is not drawn.
const UNKNOWN_SIZE: f32 = 120.;
const SAID: f32 = 20.;
/// The most cells of a file as it was and as it is, one count by the other, that are looked through for the same ones.
const MAX_COMPARED: usize = 1_000_000;
/// The longest side of a picture that every graphics card draws.
const MAX_SIDE: u32 = 16_384;
/// The most pixels a picture is decoded into, a WebP that moves into those of all its frames at once; and all of those
/// kept decoded together.
const MAX_PIXELS: u64 = (MAX_SIDE as u64).pow(2);
/// The longest side gpui draws an SVG with, the pixels that may take, and the scale at which one much larger is drawn
/// whole.
const MAX_SVG_SIDE: f32 = 8192.;
const MAX_SVG_PIXELS: u64 = (MAX_SVG_SIDE as u64).pow(2);
const SMALL: f32 = 1. / 16.;
/// The ids of why a picture is not drawn ([`i18n::text`]).
const TOO_LARGE: &str = "viewer-notebook-picture-too-large";
const NOT_READ: &str = "viewer-notebook-picture-not-read";

pub(super) struct NotebookPane {
    /// What draws the Markdown and the code, as it does those of the conversation.
    root: WeakEntity<Root>,
    this: WeakEntity<Self>,
    place: Place,
    /// What the ids of its text and of its controls begin with, after what names the button that copies code.
    key: String,
    parts: Vec<Part>,
    /// Where each part is, by its id; and the next id.
    places: HashMap<usize, usize>,
    next: usize,
    left_out: usize,
    /// The parts drawn last, in order and apart.
    drawn: Vec<Range<usize>>,
    /// The parts with a control Tab comes to, and those with a text of the picks.
    keyed: Vec<usize>,
    texts: Vec<usize>,
    /// The control that had the keys as its part was read again, which may be there no more.
    kept: Option<SharedString>,
    /// Has the keys in the Viewer once the text is pressed, for Space to scroll it and press no button.
    focus: FocusHandle,
    /// What is picked of the Markdown and the code; and the part pressed last, when it is lines, which have their own.
    picks: TextPicks,
    picking: Option<usize>,
    /// All of the Markdown and the code is picked as it is drawn next; and, while it is, its text, for it not to be all
    /// drawn from then on.
    picking_all: bool,
    picked_all: Option<String>,
    /// The file was read again since this was drawn.
    read_again: bool,
    /// All of the parts were drawn last.
    drew_all: bool,
    scroll: ScrollHandle,
    /// How far it scrolled itself down since it was drawn, to leave what is seen where it is.
    moved: Rc<Cell<f32>>,
    laid: Rc<RefCell<Laid>>,
    /// What its pictures are decoded into.
    room: Arc<Mutex<Room>>,
}

/// The source of a cell, or one of its results.
struct Part {
    /// What the ids of its text and of its controls have it by, the same as the file is read again.
    id: usize,
    /// Its cell and, of a result, which it is in it, from 1.
    cell: usize,
    output: Option<usize>,
    /// What the cell is and the number of its run, on its first part.
    first: Option<(&'static str, Option<SharedString>)>,
    last: bool,
    /// It may have other controls than it was drawn with.
    changed: bool,
    shown: Shown,
}

enum Shown {
    /// Of a cell with nothing in it.
    Nothing,
    /// Markdown, or code as a block of it.
    Blocks(Vec<Block>),
    Lines(Box<ShownLines>),
    Picture(Box<ShownPicture>),
    Said(Said),
}

struct ShownPicture {
    picture: Arc<Picture>,
    /// How large it is drawn, once it is known; and how large the one was that was there before the file was read again.
    size: Option<(f32, f32)>,
    before: Option<(f32, f32)>,
    /// How many pixels it is decoded into, once that is known.
    pixels: Option<u64>,
    state: State,
}

enum State {
    /// Far from what is seen, or with no memory left for it by those nearer.
    Away,
    Reading {
        _task: Task<()>,
    },
    Drawn(Drawn),
    /// The id of why.
    Failed(&'static str),
}

struct Drawn {
    image: Arc<RenderImage>,
    taken: Taken,
}

/// How many pixels the pictures decoded have, and what waits for some of them to be let go of.
#[derive(Default)]
struct Room {
    taken: u64,
    waiting: Vec<Waker>,
}

/// The pixels of a picture, for as long as it is kept.
struct Taken {
    room: Arc<Mutex<Room>>,
    pixels: u64,
}

/// A text by its lines, never wrapped.
struct ShownLines {
    tone: Tone,
    lines: Vec<SharedString>,
    /// Where each starts in the text, which the marks are of.
    starts: Vec<usize>,
    marks: Vec<Mark>,
    longest: Rc<Longest>,
    pick: Pick,
    across: ScrollHandle,
}

/// The lines of a text that may be the widest, and which they are of it.
struct Longest {
    which: Vec<usize>,
    lines: Lines,
}

/// How the parts were laid out last.
struct Laid {
    heights: Vec<f32>,
    /// The pictures that came in since, and by how much each is higher than what was drawn for it.
    came_in: Vec<(usize, f32)>,
    /// Each has been laid out, if in another width.
    known: bool,
    /// The width they were all laid out in, while none has been in another since.
    width: Option<Pixels>,
    /// The width of the last frame.
    last: Option<Pixels>,
    /// The next frame is to lay them all out.
    again: bool,
    /// What stays at the top of the view as they are laid out at first: the file was read again.
    kept: Option<Top>,
}

/// What is at the top of the view: the part, how far down in it that is, and how high the part was.
#[derive(Clone, Copy)]
struct Top {
    part: usize,
    down: f32,
    height: f32,
}

impl Laid {
    fn new(parts: usize) -> Self {
        Self {
            heights: vec![0.; parts],
            came_in: Vec::new(),
            known: false,
            width: None,
            last: None,
            again: false,
            kept: None,
        }
    }

    /// Where the part `i` starts, from the top of them all.
    fn top(&self, i: usize) -> f32 {
        PADDING + together(&self.heights[..i])
    }

    /// Makes room for the pictures that came in. How far down the view is then, that was `down`, of `end` at most: what is
    /// seen under each picture stays where it is, and so does the end of them all.
    fn make_room(&mut self, down: f32, end: f32) -> f32 {
        let at_end = is_at_end(down, end);
        // The wheel scrolls it past its ends too, until it is laid out.
        let down = if at_end { end } else { down.clamp(0., end.max(0.)) };
        let came_in = std::mem::take(&mut self.came_in);
        let over = (came_in.iter()).filter(|&&(i, _)| at_end || self.top(i) < down);
        let grown: f32 = over.map(|&(_, grown)| grown).sum();
        for (i, grown) in came_in {
            self.heights[i] += grown;
        }
        (down + grown).max(0.)
    }

    /// The part `i` was laid out so `height`, with the `whole` of them or with those near the view: by how much it is
    /// higher than it was. The top and the end of each are put on the pixels of the screen, and a pixel more or less is
    /// only that what is drawn over it starts elsewhere.
    fn measured(&mut self, i: usize, height: f32, whole: bool) -> f32 {
        let grown = height - self.heights[i];
        if !whole && grown.abs() <= 1. {
            return 0.;
        }
        self.heights[i] = height;
        grown
    }

    /// What is at `y`, below the top of the first.
    fn at(&self, y: f32) -> Option<Top> {
        let mut down = f64::from(y) - f64::from(PADDING);
        if !self.known || down <= 0. {
            return None;
        }
        for (part, &height) in self.heights.iter().enumerate() {
            if down < f64::from(height) {
                let down = down as f32;
                return Some(Top { part, down, height });
            }
            down -= f64::from(height);
        }
        None
    }

    /// Where `top` is now, in this `width`: its text is wrapped again in another.
    fn place(&self, top: Top, width: Pixels) -> f32 {
        let height = self.heights[top.part];
        let down = if self.last == Some(width) {
            top.down.min(height)
        } else {
            top.down * height / top.height
        };
        self.top(top.part) + down
    }

    /// They were laid out in this `width`, the `whole` of them or those near the view. Whether they are to be drawn
    /// again: all of them, once the width no longer changes, and then those near the view alone.
    fn laid_out(&mut self, width: Pixels, whole: bool) -> bool {
        let same = self.last.replace(width) == Some(width);
        if whole {
            self.known = true;
            self.width = Some(width);
            self.again = false;
            self.kept = None;
            return true;
        }
        if self.width == Some(width) {
            return false;
        }
        self.width = None;
        self.again = same;
        true
    }
}

impl NotebookPane {
    pub(super) fn new(notebook: Notebook, place: Place, root: WeakEntity<Root>, cx: &Context<Self>) -> Self {
        cx.on_release(|this, cx| {
            for part in this.parts.drain(..) {
                part.release(cx);
            }
            // The one that has the keys is told by them to have had them, once it is no longer drawn ([`Root::focus_lost`]).
            let stops = &this.place.stops;
            let focused = (cx.windows().into_iter())
                .find_map(|window| window.update(cx, |_, window, _| stops.focused_id(window)).ok()?);
            stops.forget(|id| part_of(&this.key, id).is_some() && focused.as_deref() != Some(id));
        })
        .detach();
        let place_name = match place.within {
            Some(_) => "panel-file-notebook",
            None => "file-viewer-notebook",
        };
        let left_out = notebook.left_out;
        let parts = parts(notebook);
        Self {
            root,
            this: cx.weak_entity(),
            place,
            // Another notebook's code is scrolled and copied apart from this one's.
            key: format!("{place_name}-{}", cx.entity_id().as_u64()),
            places: (0..parts.len()).map(|i| (i, i)).collect(),
            next: parts.len(),
            left_out,
            drawn: Vec::new(),
            keyed: Vec::new(),
            texts: Vec::new(),
            kept: None,
            focus: cx.focus_handle(),
            picks: TextPicks::keeping_boxes(),
            picking: None,
            picking_all: false,
            picked_all: None,
            read_again: false,
            drew_all: false,
            scroll: ScrollHandle::new(),
            moved: Rc::default(),
            laid: Rc::new(RefCell::new(Laid::new(parts.len()))),
            room: Arc::default(),
            parts,
        }
    }

    /// Draws `notebook`, of the same file read again: what is seen stays where it is, and the parts that are still there
    /// are as far across as they were, with their pictures and with what is picked of them.
    pub(super) fn read_again(&mut self, notebook: Notebook, cx: &mut Context<Self>) {
        self.left_out = notebook.left_out;
        let picked = match self.picking {
            Some(i) => Some(i..i + 1),
            None if self.picked_all.is_some() => None,
            None => self.held().pop(),
        };
        let mut before = std::mem::replace(&mut self.parts, parts(notebook));
        let same = paired(&before, &self.parts);
        // It stays picked where all that it goes through is as it was.
        let picked = picked.and_then(|picked| {
            let first = same.iter().position(|&same| same == Some(picked.start))?;
            let mut parts = picked.zip(first..);
            let as_they_were = parts
                .all(|(was, now)| same.get(now) == Some(&Some(was)) && before[was].shown.is(&self.parts[now].shown));
            as_they_were.then_some(first)
        });
        if picked.is_none() {
            self.let_go();
        }
        self.picking = self.picking.and(picked);
        for (now, same) in self.parts.iter_mut().zip(&same) {
            if let Some(same) = *same {
                now.go_on_from(&mut before[same]);
            } else {
                now.id = self.next;
                self.next += 1;
            }
        }
        for part in before {
            part.release(cx);
        }
        self.places = self.parts.iter().enumerate().map(|(i, part)| (part.id, i)).collect();
        let laid = {
            let laid = self.laid.borrow();
            let at_top = laid.kept.or_else(|| laid.at(-f32::from(self.scroll.offset().y)));
            // The part itself, or the first after it that is still there.
            let kept = at_top.and_then(|top| {
                let mut same = same.iter().enumerate().filter_map(|(i, same)| Some((i, (*same)?)));
                let (part, was) = same.find(|&(_, was)| was >= top.part)?;
                let down = if was == top.part { top.down } else { 0. };
                Some(Top { part, down, ..top })
            });
            Laid {
                last: laid.last,
                kept,
                ..Laid::new(self.parts.len())
            }
        };
        *self.laid.borrow_mut() = laid;
        self.read_again = true;
        cx.notify();
    }

    /// Which part the control or the piece of text `id` is in.
    fn place_of(&self, id: &str) -> Option<usize> {
        self.places.get(&part_of(&self.key, id)?).copied()
    }

    pub(super) fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    pub(super) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// What is picked of it, to be copied.
    pub(super) fn picked(&self) -> Option<String> {
        let lines = self.picking.and_then(|i| self.lines(i));
        lines
            .and_then(|lines| lines.pick.text(&lines.lines))
            .or_else(|| self.picked_all.clone())
            .or_else(|| self.picks.text())
    }

    /// Picks all of what code wrote at once, where the text pressed last is that, or else all of the Markdown and the
    /// code.
    pub(super) fn pick_all(&mut self, cx: &mut Context<Self>) {
        match self.picking.and_then(|i| self.lines_mut(i)) {
            Some(ShownLines { pick, lines, .. }) => {
                // The pointer that was dragging would move its end.
                pick.release();
                pick.all(lines);
            }
            None => self.picking_all = true,
        }
        cx.notify();
    }

    /// Lets go of what is picked. Whether something was.
    pub(super) fn let_go(&mut self) -> bool {
        self.picked_all = None;
        let lines = self
            .picking
            .take()
            .and_then(|i| self.lines_mut(i))
            .is_some_and(|lines| {
                let picked = lines.pick.range().is_some();
                lines.pick.release();
                lines.pick.ends = None;
                picked
            });
        self.picks.clear() || lines
    }

    fn lines(&self, i: usize) -> Option<&ShownLines> {
        match &self.parts.get(i)?.shown {
            Shown::Lines(lines) => Some(lines),
            _ => None,
        }
    }

    fn lines_mut(&mut self, i: usize) -> Option<&mut ShownLines> {
        match &mut self.parts.get_mut(i)?.shown {
            Shown::Lines(lines) => Some(lines),
            _ => None,
        }
    }

    /// Does `with` to the pick of the lines pressed, and to what scrolls them, for a drag to go on.
    fn with_picked_lines(&mut self, _: &mut Context<Self>, with: WithPick<'_>) -> bool {
        match self
            .picking
            .and_then(|i| self.parts.get_mut(i))
            .map(|part| &mut part.shown)
        {
            Some(Shown::Lines(lines)) => with(&mut lines.pick, &self.scroll),
            _ => false,
        }
    }

    /// A press in it starts picking its text: of one result's lines, or of the Markdown and the code.
    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let in_viewer = self.place.within.is_none();
        self.root
            .update(cx, |root, cx| {
                root.let_go_of_text(cx);
                if !in_viewer && root.terminal_focused(window, cx) {
                    window.focus(&root.focus, cx);
                }
            })
            .ok();
        if in_viewer {
            window.focus(&self.focus, cx);
        }
        let (at, extend, clicks) = (event.position, event.modifiers.shift, event.click_count);
        let pressed = (self.drawn.iter().cloned().flatten())
            .find(|&i| self.lines(i).is_some_and(|lines| lines.across.bounds().contains(&at)));
        if pressed != self.picking {
            self.let_go();
            self.picking = pressed;
        }
        self.picked_all = None;
        match pressed.and_then(|i| self.lines_mut(i)) {
            Some(lines) => lines.pick.press(at, extend, clicks),
            None => {
                self.picks.press(at, extend, clicks);
            }
        }
        cx.notify();
    }

    /// A press out of it lets go of what is picked of it, but not one of its scrollbar.
    fn press_out(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == MouseButton::Left && !self.on_scrollbar(event.position) && self.let_go() {
            cx.notify();
        }
    }

    /// Whether `at`, out of the text, is on the scrollbar beside it.
    fn on_scrollbar(&self, at: Point<Pixels>) -> bool {
        let frame = self.scroll.bounds();
        frame.contains(&at) && at.x >= frame.right() - px(THICKNESS)
    }

    /// Where what is seen starts, below the top of the first part, and how high it is, once the heights of the parts are
    /// known.
    fn seen(&self) -> Option<(f32, f32)> {
        let laid = self.laid.borrow();
        if !laid.known {
            return None;
        }
        let seen = f32::from(self.scroll.bounds().size.height);
        let end = together(&laid.heights);
        // Scrolled past the end, it is put back only as it is laid out.
        let top = (-f32::from(self.scroll.offset().y) - PADDING).clamp(0., (end - seen).max(0.));
        Some((top, seen))
    }

    /// The parts in what is seen and in `by` heights of the box above and under it, once their heights are known.
    fn around(&self, by: f32) -> Option<Range<usize>> {
        let (top, seen) = self.seen()?;
        let laid = self.laid.borrow();
        Some(parts_between(&laid.heights, top - by * seen, top + seen + by * seen))
    }

    /// The parts to draw, those `near` what is seen among them: Tab goes from the part `focused`, which has the keys, to
    /// the next with a control, and from out of the notebook to its first or its last; and what is picked is known only of
    /// what is drawn, a paragraph up to the text after it.
    fn to_draw(&self, near: Range<usize>, focused: Option<usize>) -> Vec<Range<usize>> {
        let before = focused.and_then(|at| self.keyed.iter().rfind(|&&i| i < at));
        let after = focused.and_then(|at| self.keyed.iter().find(|&&i| i > at));
        let text = self.texts.iter().find(|&&i| i >= near.end);
        let ends = [self.keyed.first(), self.keyed.last(), before, after, text];
        let alone = ends.into_iter().flatten().copied().chain(focused).chain(self.picking);
        let ranges = iter::once(near).chain(alone.map(|i| i..i + 1)).chain(self.held());
        joined(ranges.collect(), self.parts.len())
    }

    /// The parts to draw for the pick of the Markdown and the code: those it goes through, or, of all with its text kept,
    /// those it starts and ends in.
    fn held(&self) -> Vec<Range<usize>> {
        let held: Vec<_> = (self.picks.held().iter())
            .filter_map(|key| self.place_of(key))
            .collect();
        match (held.iter().min(), held.iter().max()) {
            (Some(&first), Some(&last)) if self.picked_all.is_some() => vec![first..first + 1, last..last + 1],
            (Some(&first), Some(&last)) => iter::once(first..last + 1).collect(),
            _ => Vec::new(),
        }
    }

    /// Whether all of what is picked was drawn, as it is not once the pointer dragged it to what was scrolled far.
    fn draws_held(&self) -> bool {
        let is_drawn =
            |held: &Range<usize>| (self.drawn.iter()).any(|drawn| drawn.start <= held.start && held.end <= drawn.end);
        self.held().iter().all(is_drawn)
    }

    /// Decodes the pictures near what is seen, as many as there is memory for, away from the window, and lets go of the
    /// others.
    fn read_pictures(&mut self, cx: &mut Context<Self>) {
        let (Some(near), Some(seen)) = (self.around(KEPT), self.seen()) else {
            return;
        };
        let near = nearest(&self.laid.borrow().heights, near, seen);
        let kept = kept_together(near.into_iter().filter_map(|i| match &self.parts[i].shown {
            Shown::Picture(shown) if !matches!(shown.state, State::Failed(_)) => {
                Some((i, shown.pixels.unwrap_or_default()))
            }
            _ => None,
        }));
        for (i, part) in self.parts.iter_mut().enumerate() {
            let id = part.id;
            let Some(shown) = part.picture() else {
                continue;
            };
            let is_kept = kept.contains(&i);
            if !is_kept && matches!(shown.state, State::Reading { .. } | State::Drawn(_)) {
                let state = std::mem::replace(&mut shown.state, State::Away);
                cx.defer(|cx| state.release(cx));
            } else if is_kept && matches!(shown.state, State::Away) {
                let read = decode(
                    shown.picture.clone(),
                    cx.svg_renderer(),
                    self.room.clone(),
                    shown.pixels,
                );
                let read = cx.background_executor().spawn(read);
                shown.state = State::Reading {
                    _task: cx.spawn(async move |this, cx| {
                        let read = read.await;
                        this.update(cx, |this, cx| this.picture_read(id, read, cx)).ok();
                    }),
                };
            }
        }
    }

    /// The picture of the part `id` is `read`.
    fn picture_read(&mut self, id: usize, read: Result<Read, &'static str>, cx: &mut Context<Self>) {
        let Some(&i) = self.places.get(&id) else {
            return;
        };
        let Some(shown) = self.parts[i].picture() else {
            return;
        };
        let mut laid = self.laid.borrow_mut();
        let room = laid.last.map(|width| f32::from(width) - NUMBERS - BESIDE);
        let before = room.map(|room| shown.height(room));
        shown.state = match read {
            Ok(Read::Image(drawn, own)) => {
                shown.size = shown.size.or_else(|| shown.picture.sized(own)).or(Some(own));
                shown.pixels = Some(drawn.taken.pixels);
                State::Drawn(drawn)
            }
            Ok(Read::Pixels(pixels)) => {
                shown.pixels = Some(pixels);
                State::Away
            }
            Err(why) => State::Failed(why),
        };
        // Of a file read again, they are all laid out next.
        if let Some((room, before)) = room.zip(before).filter(|_| laid.known) {
            let grown = shown.height(room) - before;
            if grown != 0. {
                laid.came_in.push((i, grown));
            }
        }
        cx.notify();
    }

    /// Makes room for the pictures that came in since this was drawn, all at once: where it is scrolled to, and the end of
    /// that, are those of what was drawn. Whether it is at the end.
    fn make_room(&self) -> bool {
        let offset = self.scroll.offset();
        let (down, end) = (-f32::from(offset.y), f32::from(self.scroll.max_offset().y));
        let mut laid = self.laid.borrow_mut();
        if !laid.came_in.is_empty() {
            let now = laid.make_room(down, end);
            self.scroll.set_offset(point(offset.x, px(-now)));
            self.moved.set(self.moved.get() + now - down);
        }
        is_at_end(down, end)
    }

    fn render_part(&self, i: usize, detail: &Detail, cx: &Context<Root>) -> AnyElement {
        let part = &self.parts[i];
        let (id, n) = (part.id, part.cell);
        let number = part.first.as_ref().and_then(|(_, number)| number.clone());
        let number = number.map(|number| {
            let selector = format!("notebook-number {n} {number}");
            // On the line of the language over the code.
            div()
                .pt(px(9.))
                .child(div().debug_selector(move || selector).child(number))
        });
        let said = |why: SharedString| {
            let said = div()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(why.clone())
                .into_any_element();
            (format!("said: {why}"), said)
        };
        let (known, shown) = match &part.shown {
            Shown::Nothing => (String::new(), div().into_any_element()),
            Shown::Blocks(blocks) => {
                let key = format!("{}-{id}", self.key);
                let body = apart(detail, || {
                    markdown_body_among(&key, blocks, detail, &self.picks, &self.place.stops, cx)
                });
                ("markdown".to_owned(), body)
            }
            Shown::Lines(lines) => {
                let tone = match lines.tone {
                    Tone::Plain => "text",
                    Tone::Warning => "warning",
                    Tone::Error => "error",
                };
                let first = lines.lines.first().map_or("", |line| line.as_ref());
                (format!("{tone}: {first}"), self.render_lines(i, lines))
            }
            Shown::Picture(shown) => match &shown.state {
                State::Failed(why) => said(i18n::text(why).into()),
                state => {
                    let image = match state {
                        State::Drawn(drawn) => Some(img(drawn.image.clone()).size_full()),
                        _ => None,
                    };
                    let known = if image.is_some() { "picture" } else { "picture to come" };
                    let sheet = match shown.size.or(shown.before) {
                        Some((width, height)) => div().w_full().max_w(px(width)).aspect_ratio(width / height),
                        None => div().size(px(UNKNOWN_SIZE)),
                    };
                    // On paper, whatever the theme: a figure with no ground of its own has black axes.
                    let sheet = sheet.bg(rgb(0xffffff)).children(image);
                    (known.to_owned(), div().w_full().flex().child(sheet).into_any_element())
                }
            },
            Shown::Said(why) => said(why.said().into()),
        };
        let cell = part.first.as_ref().map(|(kind, _)| format!("notebook-cell {n} {kind}"));
        let output = part
            .output
            .map(|output| format!("notebook-output {n}.{output} {known}"));
        div()
            .id(("notebook-part", id))
            .when_some(cell, |b, cell| b.debug_selector(move || cell))
            .flex_none()
            .flex()
            .gap(px(BESIDE))
            .pb(px(if part.last { GAP } else { BETWEEN }))
            .child(
                div()
                    .flex_none()
                    .w(px(NUMBERS))
                    .text_right()
                    .whitespace_nowrap()
                    .font_family(MONO)
                    .text_size(px(11.))
                    .line_height(px(18.))
                    .text_color(MUTED_FG())
                    .children(number),
            )
            .child(
                div()
                    .when_some(output, |b, output| b.debug_selector(move || output))
                    .flex_1()
                    .min_w_0()
                    .child(shown),
            )
            .into_any_element()
    }

    /// The lines of a result, only those in view made: they scroll sideways, and up and down with the parts.
    fn render_lines(&self, i: usize, lines: &ShownLines) -> AnyElement {
        let (pane, longest, count) = (self.this.clone(), lines.longest.clone(), lines.lines.len());
        let rows = move |rows: Range<usize>, _: &mut Window, cx: &mut App| -> Vec<AnyElement> {
            let made = pane.read_with(cx, |pane, _| pane.lines(i).map(|lines| lines.rows(rows)));
            made.ok().flatten().unwrap_or_default()
        };
        let lines = sideways("notebook-lines")
            .track_scroll(&lines.across)
            .relative()
            .py(px(6.))
            .rounded(px(RADIUS_MD))
            .map(|b| match lines.tone {
                Tone::Plain => b,
                Tone::Warning => b.bg(soft(AMBER)),
                Tone::Error => b.bg(soft(RED_500)),
            })
            .text_color(text_color(lines.tone))
            .font_family(MONO)
            .text_size(px(TEXT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .whitespace_nowrap()
            .cursor(CursorStyle::IBeam)
            .child(lines.pick.frame(count))
            .child(lazy_rows(count, rows).width_from(move |window, _| longest.widest(window)));
        reading::left_to_right(lines)
    }
}

impl Render for NotebookPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stops = self.place.stops.clone();
        let has_keys = stops.focused_id(window);
        let focused = has_keys.as_deref().and_then(|id| self.place_of(id));
        // Once the keys are elsewhere, Tab does not look for it where it was: which parts have a control is seen anew.
        let left = self.kept.take_if(|kept| has_keys.as_ref() != Some(&*kept));
        if let Some(left) = &left {
            stops.forget(|id| id == left.as_str());
        }
        if std::mem::take(&mut self.read_again) {
            let part = |id: &str| part_of(&self.key, id).map(|part| self.places.get(&part).map(|&i| &self.parts[i]));
            self.picks.forget_boxes(|key| matches!(part(key), Some(None)));
            // Also of a part that is gone, the one that has the keys stays, as in [`Self::new`].
            let goes = |id: &str| part(id).is_some_and(|part| part.is_none_or(|part| part.changed));
            stops.forget(|id| goes(id) && has_keys.as_deref() != Some(id));
            if has_keys.as_deref().is_some_and(goes) {
                self.kept = has_keys.clone();
            }
            for part in &mut self.parts {
                part.changed = false;
            }
        }
        let at_end = self.make_room();
        self.read_pictures(cx);
        if std::mem::take(&mut self.drew_all) {
            let keys = self.picks.keys();
            self.texts = in_order(keys.iter().filter_map(|key| self.place_of(key)));
        }
        self.picks.forget_drawn();
        let count = self.parts.len();
        let picking_all = std::mem::take(&mut self.picking_all);
        let offset = self.scroll.offset().y;
        let (again, known, at_top) = {
            let laid = self.laid.borrow();
            let at_top = laid.kept.or_else(|| laid.at(-f32::from(offset)));
            (laid.again, laid.known, at_top)
        };
        let near = self.around(DRAWN).filter(|_| !picking_all && !again && left.is_none());
        self.drew_all = near.is_none();
        self.drawn = match near {
            Some(near) => self.to_draw(near, focused),
            None => iter::once(0..count).filter(|all| !all.is_empty()).collect(),
        };
        let room = |parts: Range<usize>| {
            let height = together(&self.laid.borrow().heights[parts]);
            (None, div().flex_none().h(px(height)).into_any_element())
        };
        let parts = self.root.update(cx, |root, cx| {
            let mut parts = Vec::new();
            let Some(detail) = root.detail_ref() else {
                return parts;
            };
            let mut end = 0;
            for drawn in &self.drawn {
                parts.push(room(end..drawn.start));
                parts.extend(drawn.clone().map(|i| (Some(i), self.render_part(i, detail, cx))));
                end = drawn.end;
            }
            parts.push(room(end..count));
            parts
        });
        // Their controls have been made with them, but those of a diagram, which are once it is read.
        let ids = (stops.ids().into_iter()).filter(|id| self.drew_all || id.starts_with("diagram-"));
        let keyed: Vec<_> = ids.filter_map(|id| Some((self.place_of(&id)?, id))).collect();
        if self.drew_all {
            self.keyed = in_order(keyed.iter().map(|&(i, _)| i));
        }
        // Tab brings the one it comes to into view.
        for (_, id) in keyed {
            match &self.place.within {
                Some(panel) => stops.stop_in_each(id, [&self.scroll, panel], cx),
                None => stops.stop_in(id, &self.scroll, cx),
            };
        }
        let column = Column {
            parts: parts.unwrap_or_default(),
            whole: self.drew_all,
            all: picking_all.then(|| self.picks.clone()),
            at_top,
            at_end: known && at_top.is_some() && at_end,
            offset,
            seen: self.scroll.bounds().size.height,
            laid: self.laid.clone(),
            scroll: self.scroll.clone(),
            moved: self.moved.clone(),
            pane: self.this.clone(),
        };
        let left_out = match (count, self.left_out) {
            (0, 0) => Some(i18n::text("viewer-notebook-empty").into_owned()),
            (_, 0) => None,
            (_, count) => Some(i18n::text_with(
                "viewer-notebook-more-cells",
                [("count", i18n::plain(count))],
            )),
        };
        let pane = self.this.clone();
        // After the pick is painted, its end moved to the pointer.
        let held = canvas(
            |_, _, _| {},
            move |_, (), _, cx| {
                if !pane.read_with(cx, |pane, _| pane.draws_held()).unwrap_or(true) {
                    draw_again(pane, cx);
                }
            },
        );
        // As gpui takes a wheel's lines.
        let line_height = window.line_height();
        // The panel over the conversation keeps the mouse from the window's own.
        watch_pointer(div())
            .debug_selector(|| "notebook".into())
            .flex_initial()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            // They do nothing here, nor in the conversation by the panel, which would go to another page.
            .on_key_down(|event: &KeyDownEvent, _, cx| {
                let keystroke = &event.keystroke;
                if !keystroke.modifiers.modified() && matches!(keystroke.key.as_str(), "left" | "right") {
                    cx.stop_propagation();
                }
            })
            .child(
                div()
                    .id("notebook-cells")
                    .flex_initial()
                    .min_h_0()
                    .scroll_down()
                    .restrict_scroll_to_axis()
                    .track_scroll(&self.scroll)
                    // The bounds of the parts go on, over and under the frame they are scrolled in.
                    .on_mouse_down_out(cx.listener(Self::press_out))
                    // In a low window the panel scrolls too: not with the notebook, but once that is at its end. The
                    // notebook has been moved by this already, past its end where there is less left.
                    .on_scroll(cx.listener(move |this, event: &ScrollEvent, _, cx| {
                        let by = event.delta.pixel_delta(line_height).y;
                        let before = this.scroll.offset().y - by;
                        let from_end = if by > px(0.) {
                            before > px(-0.5)
                        } else {
                            before < px(0.5) - this.scroll.max_offset().y
                        };
                        if !from_end {
                            cx.stop_propagation();
                        }
                    }))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .p(px(PADDING))
                            .when(self.place.within.is_none(), |b| b.track_focus(&self.focus))
                            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
                            .on_mouse_down_out(cx.listener(Self::press_out))
                            .child(column)
                            .children(left_out.map(|said| {
                                let selector = format!("notebook-said {said}");
                                div()
                                    .debug_selector(move || selector)
                                    .tw_text_sm()
                                    .text_color(MUTED_FG())
                                    .child(said)
                            }))
                            .child(self.picks.over(self.scroll.clone()))
                            .child(held.absolute())
                            .child(follow_pick(Self::with_picked_lines, cx)),
                    )
                    .scrollbars()
                    .handle(&self.scroll)
                    .moved_by(&self.moved),
            )
    }
}

/// The parts drawn, one under another, with the room of the others between them.
struct Column {
    /// Each with which part it is, if it is one.
    parts: Vec<(Option<usize>, AnyElement)>,
    whole: bool,
    /// What picks all of their text once they are drawn.
    all: Option<TextPicks>,
    at_top: Option<Top>,
    /// They were scrolled to their end.
    at_end: bool,
    /// Where they were scrolled to, and how high the box was, before they are laid out.
    offset: Pixels,
    seen: Pixels,
    laid: Rc<RefCell<Laid>>,
    scroll: ScrollHandle,
    moved: Rc<Cell<f32>>,
    pane: WeakEntity<NotebookPane>,
}

impl Element for Column {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = ();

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
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        let ids: Vec<_> = (self.parts.iter_mut())
            .map(|(_, part)| part.request_layout(window, cx))
            .collect();
        let mut style = gpui::Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.,
            ..Default::default()
        };
        style.size.width = relative(1.).into();
        (window.request_layout(style, ids.iter().copied(), cx), ids)
    }

    /// What is laid out higher or lower than it was over what is seen leaves that where it is, in this frame already:
    /// the box has put them at its offset before they come to say how high they are. At their end, it is that which stays.
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        ids: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let width = bounds.size.width;
        let mut again = self.scroll.bounds().size.height > self.seen;
        let before = self.scroll.offset();
        let mut now = before;
        {
            let mut laid = self.laid.borrow_mut();
            let mut grown = 0.;
            for ((part, _), &mut id) in self.parts.iter().zip(ids) {
                if let Some(i) = *part {
                    let height = f32::from(window.layout_bounds(id).size.height);
                    grown += laid.measured(i, height, self.whole);
                }
            }
            let end = -self.scroll.max_offset().y;
            let moved = if self.at_end && before.y <= self.offset.max(end) {
                // To the end itself, for what is rounded away not to add up.
                if grown.abs() >= 1. {
                    f32::from(before.y - end)
                } else {
                    0.
                }
            } else {
                // It was where they were scrolled to.
                (self.at_top).map_or(0., |top| laid.place(top, width) + f32::from(self.offset))
            };
            // Less is the rounding to the pixels of the screen.
            if moved.abs() >= 1. {
                // The box has brought it back to the end of what there is now.
                let from = if self.offset < end { self.offset } else { before.y };
                now.y = (from - px(moved)).clamp(end, px(0.));
                self.scroll.set_offset(now);
                self.moved.set(self.moved.get() + f32::from(before.y - now.y));
                // What is beside the parts in the box is put there too.
                again = true;
            }
            again |= laid.laid_out(width, self.whole);
        }
        window.with_element_offset(now - before, |window| {
            for (_, part) in &mut self.parts {
                part.prepaint(window, cx);
            }
        });
        if let Some(picks) = &self.all {
            picks.all();
            let (pane, text) = (self.pane.clone(), picks.text());
            cx.defer(move |cx| {
                pane.update(cx, |pane, _| pane.picked_all = text).ok();
            });
        }
        if again {
            draw_again(self.pane.clone(), cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<LayoutId>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for (_, part) in &mut self.parts {
            part.paint(window, cx);
        }
    }
}

/// Whether a view `down` in what it scrolls through, of `end` at most, is at the end of that.
fn is_at_end(down: f32, end: f32) -> bool {
    down > 0. && end > 0. && down >= end - AT_END
}

/// Draws `pane` in the next frame too.
fn draw_again(pane: WeakEntity<NotebookPane>, cx: &mut App) {
    cx.defer(move |cx| {
        pane.update(cx, |_, cx| cx.notify()).ok();
    });
}

fn in_order(parts: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut parts: Vec<_> = parts.collect();
    parts.sort_unstable();
    parts.dedup();
    parts
}

/// The id of the part, of the notebook whose ids begin with `key`, that the control or the piece of text `id` is in.
fn part_of(key: &str, id: &str) -> Option<usize> {
    // What names the button that copies code, and those of a diagram (`diagram_fence.rs`).
    let names = [
        "copy-",
        "diagram-source-true-",
        "diagram-source-false-",
        "diagram-large-",
        "diagram-save-",
    ];
    let id = names.iter().find_map(|name| id.strip_prefix(name)).unwrap_or(id);
    let part = id.strip_prefix(key)?.strip_prefix('-')?.split('-').next()?;
    part.parse().ok()
}

/// How high parts of these `heights` are, one under another. They are added up in f64: of a few thousand that are not
/// whole, what f32 rounds away comes to more than a pixel.
fn together(heights: &[f32]) -> f32 {
    heights.iter().copied().map(f64::from).sum::<f64>() as f32
}

/// The parts of `heights`, one under another, that are in part between `top` and `bottom`.
fn parts_between(heights: &[f32], top: f32, bottom: f32) -> Range<usize> {
    let mut end = 0_f32;
    let ends: Vec<f32> = heights
        .iter()
        .map(|height| {
            end += height;
            end
        })
        .collect();
    let first = ends.partition_point(|&end| end <= top);
    let last = ends.partition_point(|&end| end < bottom);
    first..(last + 1).clamp(first, heights.len())
}

/// The parts `near` what is `seen`, from its top as high as it is, those seen first, of parts `heights` high, one under
/// another. They are in the order of how near they are to a point that goes from the top of all the parts to their end as
/// they are scrolled through: each of them is the first somewhere.
fn nearest(heights: &[f32], near: Range<usize>, (top, seen): (f32, f32)) -> Vec<usize> {
    let end = together(heights);
    let at = if end > seen { top / (end - seen) * end } else { 0. };
    let mut under = together(&heights[..near.start]);
    let far = near.map(|i| {
        let from = under;
        under += heights[i];
        let unseen = under <= top || top + seen <= from;
        (unseen, (from - at).max(at - under).max(0.), i)
    });
    let mut parts: Vec<_> = far.collect();
    parts.sort_by(|(unseen, far, _), (other, by, _)| unseen.cmp(other).then(far.total_cmp(by)));
    parts.into_iter().map(|(.., i)| i).collect()
}

/// Those of `pictures`, each a part and its pixels, that are kept decoded together: the first of them first.
fn kept_together(pictures: impl Iterator<Item = (usize, u64)>) -> HashSet<usize> {
    let mut left = MAX_PIXELS;
    let mut kept = HashSet::new();
    for (i, pixels) in pictures {
        if pixels <= left {
            left -= pixels;
            kept.insert(i);
        }
    }
    kept
}

/// Those of `ranges` that are within `0..end`, in order and apart.
fn joined(mut ranges: Vec<Range<usize>>, end: usize) -> Vec<Range<usize>> {
    ranges.retain(|range| !range.is_empty() && range.end <= end);
    ranges.sort_unstable_by_key(|range| range.start);
    let mut joined: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        match joined.last_mut() {
            Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
            _ => joined.push(range),
        }
    }
    joined
}

/// The parts of `notebook`, each with its place for its id.
fn parts(notebook: Notebook) -> Vec<Part> {
    let Notebook { language, cells, .. } = notebook;
    let cells = cells.into_iter().enumerate();
    let parts = cells.flat_map(|(i, cell)| parts_of(i + 1, cell, &language));
    parts.enumerate().map(|(id, part)| Part { id, ..part }).collect()
}

/// Which of the parts `before` each of `now` is: of the cells, in their order, as many as there are with the same source,
/// and between two of those as many of the others as there were; and in a cell by their places.
fn paired(before: &[Part], now: &[Part]) -> Vec<Option<usize>> {
    let (old, new) = (cells(before), cells(now));
    let same = |was: usize, part: usize| before[was].shown.is(&now[part].shown);
    let unchanged = |(was, cell): &(&Range<usize>, &Range<usize>)| {
        was.len() == cell.len() && (*was).clone().zip((*cell).clone()).all(|(was, part)| same(was, part))
    };
    // What was added or changed is most often in one place.
    let start = old.iter().zip(&new).take_while(unchanged).count();
    let ends = old[start..].iter().rev().zip(new[start..].iter().rev());
    let end = ends.take_while(unchanged).count();
    let (left, right) = (old.len() - end, new.len() - end);
    let between = most_pairs(left - start, right - start, |was, cell| {
        same(old[start + was].start, new[start + cell].start)
    });
    let alike = (0..start)
        .map(|i| (i, i))
        .chain(between.into_iter().map(|(was, cell)| (start + was, start + cell)))
        .chain((left..old.len()).zip(right..))
        .chain(iter::once((old.len(), new.len())));
    let mut pairs = vec![None; now.len()];
    let mut next = (0, 0);
    for pair in alike {
        let cells = (next.0..pair.0).zip(next.1..pair.1).chain(iter::once(pair));
        for (was, cell) in cells {
            let (Some(was), Some(cell)) = (old.get(was), new.get(cell)) else {
                continue;
            };
            for (was, part) in was.clone().zip(cell.clone()) {
                pairs[part] = Some(was);
            }
        }
        next = (pair.0 + 1, pair.1 + 1);
    }
    pairs
}

/// Where the parts of each cell are.
fn cells(parts: &[Part]) -> Vec<Range<usize>> {
    let mut end = 0;
    let cells = parts.chunk_by(|a, b| a.cell == b.cell).map(|cell| {
        let start = end;
        end += cell.len();
        start..end
    });
    cells.collect()
}

/// As many pairs as there are of a row and a column that are the `same`, each after the one before in both; none where
/// there are too many to look through.
fn most_pairs(rows: usize, columns: usize, same: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    if rows * columns > MAX_COMPARED {
        return Vec::new();
    }
    let at = |row: usize, column: usize| row * (columns + 1) + column;
    // How many there are from each row and column on.
    let mut counts = vec![0_u32; (rows + 1) * (columns + 1)];
    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            counts[at(row, column)] = if same(row, column) {
                counts[at(row + 1, column + 1)] + 1
            } else {
                counts[at(row + 1, column)].max(counts[at(row, column + 1)])
            };
        }
    }
    let mut pairs = Vec::new();
    let (mut row, mut column) = (0, 0);
    while row < rows && column < columns {
        if same(row, column) {
            pairs.push((row, column));
            row += 1;
            column += 1;
        } else if counts[at(row + 1, column)] >= counts[at(row, column + 1)] {
            row += 1;
        } else {
            column += 1;
        }
    }
    pairs
}

/// The parts of `cell`, the `n`th, whose code is in `language`.
fn parts_of(n: usize, cell: notebook::Cell, language: &str) -> Vec<Part> {
    let (kind, number, blocks) = match cell.kind {
        CellKind::Markdown => ("markdown", None, parse(&cell.source, Html::Skip)),
        CellKind::Raw => ("raw", None, Vec::new()),
        CellKind::Code { number } => {
            let number = number.map_or_else(|| "[ ]".to_owned(), |number| format!("[{number}]"));
            let code = (!cell.source.is_empty()).then(|| Block::CodeBlock {
                lang: language.to_owned(),
                code: cell.source,
                open: None,
            });
            ("code", Some(SharedString::from(number)), code.into_iter().collect())
        }
    };
    let source = (!blocks.is_empty()).then_some((None, Shown::Blocks(blocks)));
    let outputs = cell.outputs.into_iter().enumerate();
    let outputs = outputs.map(|(i, output)| (Some(i + 1), Shown::new(output)));
    let mut shown: Vec<_> = source.into_iter().chain(outputs).collect();
    if shown.is_empty() {
        shown.push((None, Shown::Nothing));
    }
    let last = shown.len() - 1;
    let parts = shown.into_iter().enumerate().map(|(i, (output, shown))| Part {
        id: 0,
        cell: n,
        output,
        first: (i == 0).then(|| (kind, number.clone())),
        last: i == last,
        changed: false,
        shown,
    });
    parts.collect()
}

impl Part {
    fn picture(&mut self) -> Option<&mut ShownPicture> {
        match &mut self.shown {
            Shown::Picture(shown) => Some(shown),
            _ => None,
        }
    }

    /// It is the part `before` was, with what was drawn of that if it shows the same.
    fn go_on_from(&mut self, before: &mut Self) {
        self.id = before.id;
        if before.shown.is(&self.shown) {
            std::mem::swap(&mut self.shown, &mut before.shown);
            self.changed = before.changed;
            return;
        }
        match (&mut self.shown, &before.shown) {
            (Shown::Lines(now), Shown::Lines(before)) => now.across = before.across.clone(),
            // Most often it is the same figure, drawn anew.
            (Shown::Picture(now), Shown::Picture(before)) => now.before = before.size.or(before.before),
            _ => {}
        }
        // Code has its own two, whatever it is.
        self.changed = before.changed || !(self.shown.is_code() && before.shown.is_code());
    }

    fn release(self, cx: &mut App) {
        if let Shown::Picture(shown) = self.shown {
            shown.state.release(cx);
        }
    }
}

impl Shown {
    fn new(output: Output) -> Self {
        match output {
            Output::Text { tone, written } => Self::Lines(Box::new(ShownLines::new(tone, written))),
            Output::Markdown(text) => Self::Blocks(parse(&text, Html::Skip)),
            Output::Picture(picture) => Self::Picture(Box::new(ShownPicture {
                size: picture.size,
                before: None,
                pixels: None,
                picture: Arc::new(picture),
                state: State::Away,
            })),
            Output::Said(said) => Self::Said(said),
        }
    }

    /// Whether `other` shows the same.
    fn is(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Nothing, Self::Nothing) => true,
            (Self::Blocks(a), Self::Blocks(b)) => a == b,
            (Self::Lines(a), Self::Lines(b)) => a.tone == b.tone && a.lines == b.lines && a.marks == b.marks,
            (Self::Picture(a), Self::Picture(b)) => a.picture == b.picture,
            (Self::Said(a), Self::Said(b)) => a == b,
            _ => false,
        }
    }

    fn is_code(&self) -> bool {
        matches!(self, Self::Blocks(blocks) if matches!(blocks[..], [Block::CodeBlock { .. }]))
    }
}

impl ShownPicture {
    /// How high it, or what is said in its place, is drawn in a `room` this wide.
    fn height(&self, room: f32) -> f32 {
        match (&self.state, self.size.or(self.before)) {
            (State::Failed(_), _) => SAID,
            (_, Some((width, height))) => room.min(width) * height / width,
            (_, None) => UNKNOWN_SIZE,
        }
    }
}

impl State {
    fn release(self, cx: &mut App) {
        if let Self::Drawn(drawn) = self {
            cx.drop_image(drawn.image, None);
        }
    }
}

impl Room {
    /// Takes `pixels` of it, if as many are left. Whether they were.
    fn takes(&mut self, pixels: u64) -> bool {
        let fits = self.taken + pixels <= MAX_PIXELS;
        if fits {
            self.taken += pixels;
        }
        fits
    }
}

impl Taken {
    /// Takes `pixels` of `room`, if as many are left.
    fn of(room: Arc<Mutex<Room>>, pixels: u64) -> Option<Self> {
        let taken = locked(&room).takes(pixels);
        taken.then(|| Self { room, pixels })
    }

    /// Takes `pixels` of `room`, [`MAX_PIXELS`] at most, once as many are left.
    async fn once_left(room: Arc<Mutex<Room>>, pixels: u64) -> Self {
        poll_fn(|cx| {
            let mut inside = locked(&room);
            if inside.takes(pixels) {
                return Poll::Ready(());
            }
            inside.waiting.push(cx.waker().clone());
            Poll::Pending
        })
        .await;
        Self { room, pixels }
    }

    /// Lets go of all but `pixels`.
    fn keep(&mut self, pixels: u64) {
        let gone = self.pixels.saturating_sub(pixels);
        self.pixels -= gone;
        let waiting = {
            let mut room = locked(&self.room);
            room.taken -= gone;
            std::mem::take(&mut room.waiting)
        };
        waiting.into_iter().for_each(Waker::wake);
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        self.keep(0);
    }
}

fn locked(room: &Mutex<Room>) -> MutexGuard<'_, Room> {
    room.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An image and how large it is, or why there is none.
type Decoded = Result<(Arc<RenderImage>, (f32, f32)), &'static str>;

/// What came of reading a picture.
enum Read {
    /// Its image, and how large it is.
    Image(Drawn, (f32, f32)),
    /// How many pixels it has, which is more than there was memory left for.
    Pixels(u64),
}

/// Reads `picture`, if as much is left of `room` as it takes. One `known` to have so many pixels, and chosen by them,
/// waits for what was let go of and is still being decoded.
async fn decode(
    picture: Arc<Picture>,
    svg: SvgRenderer,
    room: Arc<Mutex<Room>>,
    known: Option<u64>,
) -> Result<Read, &'static str> {
    // An SVG is its text, but in base64 where it is attached to a cell.
    let bytes = if picture.is_svg() && picture.data.contains('<') {
        picture.data.clone().into_bytes()
    } else {
        decode_base64(&picture.data).ok_or(NOT_READ)?
    };
    let format = format_of(&bytes)
        .or_else(|| ImageFormat::from_mime_type(&picture.mime))
        .ok_or(NOT_READ)?;
    // Before it is decoded, which would take the memory for as large a picture as its first bytes say it is.
    let pixels = match image_dimensions(Some(format.mime_type()), &bytes) {
        Some((width, height)) if width.max(height) > MAX_SIDE => return Err(TOO_LARGE),
        // Of a GIF, its first frame alone is decoded, and none as large as this.
        Some((width, height)) if format == ImageFormat::Gif => {
            let pixels = u64::from(width) * u64::from(height);
            if pixels > MAX_THUMBNAIL_PIXELS {
                return Err(TOO_LARGE);
            }
            pixels
        }
        Some(_) => decoded_pixels(format.mime_type(), &bytes).ok_or(NOT_READ)?,
        // An SVG's is known once it is drawn.
        None => MAX_SVG_PIXELS,
    };
    if pixels > MAX_PIXELS {
        return Err(TOO_LARGE);
    }
    let taken = match known {
        Some(pixels) => Some(Taken::once_left(room, pixels).await),
        None => Taken::of(room, pixels),
    };
    let Some(mut taken) = taken else {
        return Ok(Read::Pixels(match format {
            ImageFormat::Svg => svg_pixels(&bytes, &svg)?,
            _ => pixels,
        }));
    };
    let (image, size) = match format {
        ImageFormat::Svg => decode_svg(&bytes, &svg)?,
        _ => decode_pixels(format, bytes, svg)?,
    };
    let drawn = image.size(0);
    let pixels = u64::from(drawn.width.0.unsigned_abs()) * u64::from(drawn.height.0.unsigned_abs());
    taken.keep(pixels * image.frame_count() as u64);
    Ok(Read::Image(Drawn { image, taken }, size))
}

fn decode_pixels(format: ImageFormat, bytes: Vec<u8>, svg: SvgRenderer) -> Decoded {
    let image = match format {
        // The first frame is the one drawn.
        ImageFormat::Gif => first_gif_frame(&bytes)
            .and_then(|frame| read_gif(frame).ok())
            .ok_or(NOT_READ)?,
        _ => (Image::from_bytes(format, bytes).to_image_data(svg)).map_err(|_| NOT_READ)?,
    };
    let size = image.size(0);
    if size.width.0.max(size.height.0).unsigned_abs() > MAX_SIDE {
        return Err(TOO_LARGE);
    }
    if size.width.0 == 0 || size.height.0 == 0 {
        return Err(NOT_READ);
    }
    Ok((image, (size.width.0 as f32, size.height.0 as f32)))
}

/// How many pixels an SVG has at most, by how large it is drawn small, where a part of a pixel is left out: as small as
/// tells it, or it would take the memory there is none of.
fn svg_pixels(bytes: &[u8], renderer: &SvgRenderer) -> Result<u64, &'static str> {
    let svg = renderer.parse_svg(bytes).map_err(|_| NOT_READ)?;
    for smaller in (0..=4).rev() {
        let scale = SMALL.powi(smaller);
        let size = renderer.render_parsed(&svg, scale).map(|image| image.size(0));
        if let Ok(size) = size
            && (smaller == 0 || size.width.0.min(size.height.0) >= 16)
        {
            let side = |small: i32| ((small + 1) as f32 / scale).min(MAX_SVG_SIDE) as u64;
            return Ok(side(size.width.0) * side(size.height.0));
        }
    }
    Err(NOT_READ)
}

fn decode_svg(bytes: &[u8], renderer: &SvgRenderer) -> Decoded {
    let svg = renderer.parse_svg(bytes).map_err(|_| NOT_READ)?;
    let sides = |image: &RenderImage| {
        let size = image.size(0);
        (size.width.0 as f32, size.height.0 as f32)
    };
    let image = renderer.render_parsed(&svg, 1_f32).map_err(|_| NOT_READ)?;
    let (width, height) = sides(&image);
    let long = width.max(height);
    let mut scale = 1. / SMOOTH_SVG_SCALE_FACTOR;
    // It may be larger than it was drawn, to the pixel under the longest side: how large, one drawn small tells.
    if long >= MAX_SVG_SIDE - 1.
        && let Ok(small) = renderer.render_parsed(&svg, SMALL)
    {
        let (width, height) = sides(&small);
        scale *= width.max(height) / SMALL / long;
    }
    Ok((image, (width * scale, height * scale)))
}

/// What the picture is by its first bytes, whatever the notebook calls it: some call any `image/png`.
fn format_of(bytes: &[u8]) -> Option<ImageFormat> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some(ImageFormat::Png),
        [0xff, 0xd8, 0xff, ..] => Some(ImageFormat::Jpeg),
        [b'G', b'I', b'F', b'8', ..] => Some(ImageFormat::Gif),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some(ImageFormat::Webp),
        [b'B', b'M', ..] => Some(ImageFormat::Bmp),
        _ => None,
    }
}

impl ShownLines {
    fn new(tone: Tone, written: Written) -> Self {
        let mut lines = Vec::new();
        let mut starts = Vec::new();
        let mut start = 0;
        for line in written.text.split_terminator('\n') {
            lines.push(SharedString::from(line.to_owned()));
            starts.push(start);
            start += line.len() + 1;
        }
        Self {
            tone,
            longest: Rc::new(Longest::of(&lines)),
            lines,
            starts,
            marks: written.marks,
            pick: Pick::default(),
            across: ScrollHandle::new(),
        }
    }

    fn line(&self, i: usize) -> Option<Inlines> {
        let (text, start) = (self.lines.get(i)?.clone(), *self.starts.get(i)?);
        let first = self.marks.partition_point(|mark| mark.end <= start);
        let pieces = (self.marks[first..].iter())
            .take_while(|mark| mark.start < start + text.len())
            .map(|mark| Piece {
                range: mark.start - start..mark.end - start,
                style: highlight(mark.style, self.tone),
                mono: false,
            })
            .collect();
        Some(Inlines {
            text,
            pieces,
            ..Default::default()
        })
    }

    fn rows(&self, rows: Range<usize>) -> Vec<AnyElement> {
        rows.filter_map(|i| {
            let line = self.line(i)?;
            let text = line.text.clone();
            let line = rich_text(("notebook-line", i), Rc::new(line));
            Some(
                div()
                    .h(px(LINE_HEIGHT))
                    .px(px(LINE_PADDING))
                    .child(self.pick.drawn_piece(i, text, line))
                    .into_any_element(),
            )
        })
        .collect()
    }
}

impl Longest {
    /// By about how wide the characters are: one that is neither of ASCII nor of CJK may be as wide as either.
    fn of(lines: &[SharedString]) -> Self {
        let mut which = Vec::new();
        for other in [3, 6] {
            let width = |line: &SharedString| -> usize {
                if line.is_ascii() {
                    return 3 * line.len();
                }
                let widths = line.chars().map(|c| match c {
                    c if c.is_ascii() => 3,
                    c if is_cjk(c) => 5,
                    _ => other,
                });
                widths.sum()
            };
            let mut widths: Vec<_> = lines.iter().map(width).zip(0..).collect();
            widths.sort_unstable();
            which.extend(widths.iter().rev().take(MEASURED).map(|&(_, i)| i));
        }
        which.sort_unstable();
        which.dedup();
        Self {
            lines: Lines::new(which.iter().map(|&i: &usize| lines[i].clone()).collect()),
            which,
        }
    }

    fn widest(&self, window: &mut Window) -> usize {
        self.which.get(self.lines.widest(window)).copied().unwrap_or_default()
    }
}

fn highlight(style: Style, tone: Tone) -> HighlightStyle {
    // On a ground of its own, the color of the text around it may be read no longer.
    let color = (style.text.map(drawn_color)).or_else(|| style.ground.map(|_| text_color(tone)));
    let under = under(style, tone);
    HighlightStyle {
        // One of a theme may let what is under it through.
        color: color.map(|color| Hsla::from(readable(under.blend(color), under))),
        background_color: style.ground.map(|color| Hsla::from(drawn_ground(color))),
        font_weight: style.bold.then_some(FontWeight::SEMIBOLD),
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: style.underline.then(|| UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The color of a text of a result of `tone` with none of its own.
fn text_color(tone: Tone) -> Rgba {
    match tone {
        Tone::Plain | Tone::Warning => FOREGROUND(),
        Tone::Error => rgb(RED_300),
    }
}

/// What a text in this `style` lies on, in a result of `tone`.
fn under(style: Style, tone: Tone) -> Rgba {
    let of_result = match tone {
        Tone::Plain => SURFACE(),
        Tone::Warning => SURFACE().blend(soft(AMBER)),
        Tone::Error => SURFACE().blend(soft(RED_500)),
    };
    (style.ground).map_or(of_result, |color| of_result.blend(drawn_ground(color)))
}

/// `color` as a ground, under a text of any of the colors.
fn drawn_ground(color: Color) -> Rgba {
    Rgba {
        a: 0.25,
        ..drawn_color(color)
    }
}

/// `color` as it is where a text in it is read on `ground`, or mixed with white, or on a light ground with black, as far
/// as that takes.
fn readable(color: Rgba, ground: Rgba) -> Rgba {
    let (light, under) = (luminance(color), luminance(ground) + 0.05);
    if (light + 0.05).max(under) >= (light + 0.05).min(under) * LEAST_CONTRAST {
        return color;
    }
    let lighter = under * LEAST_CONTRAST - 0.05;
    let mixed = if lighter < 1. {
        let by = ((lighter - light) / (1. - light)).max(0.);
        linear(color).map(|c| c + by * (1. - c))
    } else {
        let by = ((under / LEAST_CONTRAST - 0.05) / light).min(1.);
        linear(color).map(|c| c * by)
    };
    let [r, g, b] = mixed.map(|c| {
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1. / 2.4) - 0.055
        }
    });
    Rgba { r, g, b, a: color.a }
}

/// The channels of `color` as light adds up in them.
fn linear(color: Rgba) -> [f32; 3] {
    [color.r, color.g, color.b].map(|c| {
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

fn luminance(color: Rgba) -> f32 {
    let [r, g, b] = linear(color);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The first 16 colors are the theme's, as light as its texts are.
fn drawn_color(color: Color) -> Rgba {
    match color {
        Color::Indexed(0 | 8) => MUTED_FG(),
        Color::Indexed(1) => rgb(RED_400),
        Color::Indexed(2) => rgb(EMERALD_400),
        Color::Indexed(3) => rgb(AMBER_300),
        Color::Indexed(4) => rgb(BLUE_400),
        Color::Indexed(5) => rgb(VIOLET_400),
        Color::Indexed(6) => rgb(CYAN_300),
        Color::Indexed(7 | 15) => FOREGROUND(),
        Color::Indexed(9) => rgb(RED_300),
        Color::Indexed(10) => rgb(EMERALD_300),
        Color::Indexed(11) => rgb(AMBER_200),
        Color::Indexed(12) => rgb(BLUE_300),
        Color::Indexed(13) => rgb(VIOLET_300),
        Color::Indexed(14) => rgb(CYAN_200),
        Color::Indexed(n) => rgb(terminal::color(vt100::Color::Idx(n), 0)),
        Color::Rgb(r, g, b) => rgb(terminal::color(vt100::Color::Rgb(r, g, b), 0)),
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::task::{self, Wake};

    use gasho_gpui::attachment::base64_encode;
    use gasho_gpui::http::block_on;
    use serde_json::json;

    use super::super::super::theme::{self, builtin::BuiltinTheme};
    use super::super::formats::Contents;
    use super::*;

    #[test]
    fn the_parts_seen_in_part_are_those_between() {
        let heights = [10., 20., 30., 40.];
        assert_eq!(parts_between(&heights, -50., 5.), 0..1);
        assert_eq!(parts_between(&heights, 10., 30.), 1..2);
        assert_eq!(parts_between(&heights, 29., 61.), 1..4);
        assert_eq!(parts_between(&heights, 90., 500.), 3..4);
        assert_eq!(parts_between(&[], 0., 100.), 0..0);
    }

    #[test]
    fn a_control_of_a_diagram_is_in_the_part_that_has_it() {
        for id in [
            "copy-a-1-7-0",
            "diagram-source-true-a-1-7-0",
            "diagram-save-a-1-7-0",
            "a-1-7-0-code",
        ] {
            assert_eq!(part_of("a-1", id), Some(7), "{id}");
        }
        assert_eq!(part_of("a-1", "diagram-save-a-2-7-0"), None);
    }

    /// What the picture of `data` is decoded into: how many frames, and how large it is drawn.
    fn decoded(mime: &str, data: &str) -> Result<(usize, (f32, f32)), &'static str> {
        let output = json!({"output_type": "display_data", "data": {(mime): data}});
        let cell = json!({"cell_type": "code", "source": "", "outputs": [output]});
        let read = super::super::notebook::read(json!({"cells": [cell]}).to_string().into());
        let Contents::Notebook(notebook) = read else {
            panic!("{read:?}");
        };
        let mut parts = parts(notebook);
        let shown = parts.iter_mut().find_map(Part::picture).expect("a picture");
        let svg = SvgRenderer::new(Arc::new(()));
        match block_on(decode(shown.picture.clone(), svg, Arc::default(), None))? {
            Read::Image(drawn, size) => Ok((drawn.image.frame_count(), size)),
            Read::Pixels(pixels) => panic!("there is no memory for {pixels}"),
        }
    }

    struct Woken(AtomicBool);

    impl Wake for Woken {
        fn wake(self: Arc<Self>) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    // A small file may have many, each of which says it is as large as all of them together may be.
    #[test]
    fn a_picture_waits_for_as_much_memory_as_it_takes_to_be_let_go_of() {
        let room: Arc<Mutex<Room>> = Arc::default();
        let woken = Arc::new(Woken(AtomicBool::new(false)));
        let waker = Waker::from(woken.clone());
        let take = |pixels| {
            let taking = pin!(Taken::once_left(room.clone(), pixels));
            match taking.poll(&mut task::Context::from_waker(&waker)) {
                Poll::Ready(taken) => Some(taken),
                Poll::Pending => None,
            }
        };
        let mut first = take(MAX_PIXELS).expect("all of it is left");
        assert!(take(9).is_none());
        // How much it takes is known once it is decoded.
        first.keep(MAX_PIXELS - 9);
        assert!(woken.0.load(Ordering::Relaxed));
        let second = take(9).expect("as much is left");
        assert!(take(1).is_none());
        drop(first);
        assert!(take(MAX_PIXELS).is_none());
        drop(second);
        assert!(take(MAX_PIXELS).is_some());
        // None of what did not wait to the end is left taken.
        assert!(Taken::of(room, MAX_PIXELS).is_some());
    }

    // One far from the view that was decoded first would leave a white box in the middle of it, and one that is never the
    // first would be a white box wherever it is scrolled to.
    #[test]
    fn the_pictures_seen_are_kept_first_each_of_them_somewhere_and_as_many_others_as_there_is_memory_for() {
        let heights = [10., 20., 30., 40.];
        assert_eq!(nearest(&heights, 0..4, (0., 60.)), [0, 1, 2, 3], "at the top");
        assert_eq!(nearest(&heights, 1..4, (40., 60.)), [3, 2, 1], "at the end");
        assert_eq!(
            nearest(&heights, 0..4, (10., 55.)),
            [1, 2, 3, 0],
            "the first is not seen"
        );
        let half = MAX_PIXELS / 2;
        let kept = kept_together([(2, half), (1, MAX_PIXELS), (0, half), (3, 1)].into_iter());
        assert_eq!(kept, HashSet::from([2, 0]));
    }

    // One beside a large picture would else never be drawn: it may be as large as gpui draws any.
    #[test]
    fn a_small_svg_there_is_no_memory_for_says_how_little_it_takes() {
        let room_for = |svg: &str, left: u64, known: Option<u64>| {
            let picture = Arc::new(Picture {
                mime: "image/svg+xml".into(),
                data: svg.into(),
                size: None,
                asked: [None; 2],
            });
            let room: Arc<Mutex<Room>> = Arc::default();
            let _large = Taken::of(room.clone(), MAX_PIXELS - left);
            block_on(decode(picture, SvgRenderer::new(Arc::new(())), room, known))
        };
        // The second is too thin for gpui to draw it small.
        for (width, height, most) in [(300_u16, 200_u16, 608 * 416), (60, 4, 121 * 9)] {
            let size = format!(r#"width="{width}" height="{height}""#);
            let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}><rect width="9" height="9"/></svg>"#);
            let Ok(Read::Pixels(pixels)) = room_for(&svg, most, None) else {
                panic!("there is no memory for {svg}");
            };
            assert_eq!(pixels, most, "{svg}");
            let Ok(Read::Image(drawn, size)) = room_for(&svg, most, Some(pixels)) else {
                panic!("there is memory for {svg}");
            };
            assert_eq!(drawn.taken.pixels, u64::from(width) * u64::from(height) * 4, "{svg}");
            assert_eq!(size, (f32::from(width), f32::from(height)));
        }
        assert!(matches!(room_for("<svg", 0, None), Err(NOT_READ)));
    }

    // Each frame would take the memory of the whole picture, and gpui goes on for ever at the end of a file cut short.
    #[test]
    fn only_the_frame_drawn_of_a_gif_is_decoded() {
        let frame = b"\x2c\0\0\0\0\x01\0\x01\0\x80\0\0\0\xff\xff\xff\x02\x02\x4c\x01\0";
        let gif = [&b"GIF89a\x01\0\x01\0\0\0\0"[..], frame, frame].concat();
        assert_eq!(decoded("image/gif", &base64_encode(&gif)), Ok((1, (1., 1.))));
    }

    #[test]
    fn a_picture_of_no_size_is_said_not_to_be_shown() {
        let gif = b"GIF89a\0\0\0\0\x80\0\0\0\0\0\xff\xff\xff\x2c\0\0\0\0\x01\0\x01\0\0\x02\x02\x4c\x01\0\x3b";
        assert_eq!(decoded("image/gif", &base64_encode(gif)), Err(NOT_READ));
    }

    // gpui draws one no larger than 8,192px, at twice its size.
    #[test]
    fn a_long_svg_is_as_large_as_it_says() {
        let svg = |height: u32| {
            let size = format!(r#"width="600" height="{height}""#);
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}><rect width="9" height="9"/></svg>"#)
        };
        for height in [300, 10_000] {
            let (_, (width, high)) = decoded("image/svg+xml", &svg(height)).expect("it is drawn");
            assert!((width - 600.).abs() < 6., "{width} of {height}");
            assert!((high / height as f32 - 1.).abs() < 0.01, "{high} of {height}");
        }
    }

    // Condition 1.
    #[test]
    fn a_cell_of_markdown_is_its_blocks() {
        let cell = json!({"cell_type": "markdown", "source": "# 売上\n\n|a|\n|-|\n|1|"});
        let read = super::super::notebook::read(json!({"cells": [cell]}).to_string().into());
        let Contents::Notebook(notebook) = read else {
            panic!("{read:?}");
        };
        let parts = parts(notebook);
        let [
            Part {
                shown: Shown::Blocks(blocks),
                ..
            },
        ] = &parts[..]
        else {
            panic!("{} parts", parts.len());
        };
        assert!(
            matches!(blocks[..], [Block::Heading { level: 1, .. }, Block::Table(_)]),
            "{blocks:?}"
        );
    }

    #[test]
    fn the_parts_of_a_file_read_again_are_those_there_were() {
        // Each cell by its source and its results, a letter each.
        let said = |cells: &[&str]| -> Vec<Part> {
            let part = |(cell, text): (usize, char)| Part {
                id: 0,
                cell,
                output: None,
                first: None,
                last: false,
                changed: false,
                shown: Shown::Said(Said::NotShown {
                    of: notebook::Of::Result,
                    mime: text.into(),
                }),
            };
            (1..)
                .zip(cells)
                .flat_map(|(n, cell)| cell.chars().map(move |text| (n, text)))
                .map(part)
                .collect()
        };
        let paired = |before: &[&str], now: &[&str]| -> Vec<Option<usize>> { paired(&said(before), &said(now)) };
        let added = paired(&["a", "b", "c"], &["a", "x", "b", "c"]);
        assert_eq!(added, [Some(0), None, Some(1), Some(2)]);
        assert_eq!(paired(&["a", "b", "c", "d"], &["a", "d"]), [Some(0), Some(3)]);
        let edited = paired(&["a", "b", "c"], &["a", "x", "c"]);
        assert_eq!(edited, [Some(0), Some(1), Some(2)]);
        let run = paired(&["a1", "b1", "c1"], &["a1", "b23", "c1"]);
        assert_eq!(run, [Some(0), Some(1), Some(2), Some(3), None, Some(4), Some(5)]);
        // Of cells all alike, one more is at the end.
        let one_more = paired(&["a1", "a1"], &["a1", "a1", "a1"]);
        assert_eq!(one_more, [Some(0), Some(1), Some(2), Some(3), None, None]);
        // A cell added at the start as the last is run again: neither one like a later cell, nor a result like others,
        // takes them for what they are not.
        let empty = paired(&["a", "b", "c", "-", "d", "e1"], &["-", "a", "b", "c", "-", "d", "e2"]);
        assert_eq!(
            empty[1..],
            [Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6)]
        );
        assert_eq!(empty[0], None);
        let alike = paired(&["a1", "b1", "c1"], &["x1", "a1", "b1", "c2"]);
        assert_eq!(alike[..2], [None, None]);
        assert_eq!(alike[2..], [Some(0), Some(1), Some(2), Some(3), Some(4), Some(5)]);
        assert_eq!(paired(&[], &["a"]), [None]);
    }

    // Condition 3.
    #[test]
    fn the_colors_of_a_result_are_on_the_characters_they_are_of() {
        let written = super::super::ansi::read("ab\n\u{1b}[31mあc\u{1b}[0md\u{1b}[1me\nf\n");
        let lines = ShownLines::new(Tone::Plain, written);
        let pieces = |i: usize| -> Vec<_> {
            let line = lines.line(i).expect("the line is there");
            (line.pieces.into_iter())
                .map(|piece| (piece.range, piece.style.color, piece.style.font_weight))
                .collect()
        };
        assert!(pieces(0).is_empty());
        let (red, bold) = (Some(Hsla::from(rgb(RED_400))), Some(FontWeight::SEMIBOLD));
        assert_eq!(pieces(1), [(0..4, red, None), (5..6, None, bold)]);
        assert_eq!(pieces(2), [(0..1, None, bold)]);
    }

    // Two come in between two frames. By the end as it was drawn, what the first over the view moved down is at it.
    #[test]
    fn the_pictures_that_come_in_together_move_the_view_by_those_over_it_or_with_the_end() {
        let laid = || Laid {
            heights: vec![120., 1000., 120., 100.],
            came_in: vec![(0, 300.), (2, 280.)],
            ..Laid::new(4)
        };
        // 700px high, the view ends 100px over the end.
        let end = 1364. - 700.;
        let mut under = laid();
        assert_eq!(under.make_room(end - 100., end), end + 200.);
        assert_eq!(under.heights, [420., 1000., 400., 100.]);
        assert!(under.came_in.is_empty());
        assert_eq!(laid().make_room(end - 1., end), end + 580.);
        assert_eq!(laid().make_room(end + 30., end), end + 580., "the wheel went past it");
        assert_eq!(laid().make_room(0., end), 0., "it starts with the first");
        assert_eq!(laid().make_room(30., 0.), 0., "all of it was seen");
        let lower = Laid {
            came_in: vec![(1, -990.)],
            ..laid()
        }
        .make_room(200., end);
        assert_eq!(lower, 0.);
    }

    #[test]
    fn what_is_at_the_top_of_the_view_stays_there_as_the_parts_change_their_heights() {
        let mut laid = Laid::new(3);
        assert!(laid.at(100.).is_none(), "not laid out yet");
        laid.heights = vec![100., 200., 300.];
        assert!(laid.laid_out(px(500.), true));
        assert!(laid.at(PADDING).is_none(), "at the top");
        assert!(laid.at(1000.).is_none(), "past the end");
        let top = laid.at(PADDING + 150.).expect("the second is there");
        assert_eq!((top.part, top.down), (1, 50.));
        // In the same width it was laid out higher, as a picture came in the one over it.
        laid.heights[0] = 130.;
        assert_eq!(laid.place(top, px(500.)), PADDING + 180.);
        // In a narrower one its lines are wrapped again.
        laid.heights = vec![200., 400., 600.];
        assert_eq!(laid.place(top, px(250.)), PADDING + 300.);
    }

    // At 125%, as on Windows, the parts are of no whole height: what was rounded away of each came to more than a pixel over
    // so many, and the notebook went on scrolling by itself.
    #[test]
    fn what_is_at_the_top_of_a_long_notebook_stays_there_on_a_screen_of_any_scale() {
        let mut laid = Laid::new(4000);
        laid.heights = (0..4000).map(|i| (33 + i * i % 997) as f32 / 1.25).collect();
        assert!(laid.laid_out(px(500.), true));
        for y in (1..=8).map(|n| n as f32 * 200_000.) {
            let top = laid.at(y).expect("a part is there");
            let moved = laid.place(top, px(500.)) - y;
            assert!(moved.abs() < 0.5, "{y}: {moved}");
        }
    }

    // One with a picture 390.75px high is 390 or 391 by where what is drawn starts: the notebook went a pixel up and down,
    // drawn again and again.
    #[test]
    fn a_part_a_pixel_higher_by_the_rounding_alone_is_as_high_as_it_was() {
        let mut laid = Laid::new(1);
        assert_eq!(laid.measured(0, 391., true), 391.);
        assert_eq!(laid.measured(0, 390., false), 0.);
        assert_eq!(laid.heights, [391.]);
        assert_eq!(laid.measured(0, 420., false), 29.);
        assert_eq!(laid.measured(0, 419., true), -1.);
        assert_eq!(laid.heights, [419.]);
    }

    // All of a long notebook laid out at each step would hold up the drag of the window's edge.
    #[test]
    fn all_the_parts_are_laid_out_again_only_once_the_width_no_longer_changes() {
        let mut laid = Laid::new(1);
        assert!(
            laid.laid_out(px(500.), true),
            "all are drawn, and next those near the view"
        );
        assert!(!laid.laid_out(px(500.), false));
        for width in [490., 480.] {
            assert!(laid.laid_out(px(width), false));
            assert!(!laid.again, "{width}");
        }
        assert!(laid.laid_out(px(480.), false));
        assert!(laid.again);
        assert!(laid.laid_out(px(480.), true));
        assert!(!laid.laid_out(px(480.), false));
        // Back in the width all were laid out in, those near the view were in another since.
        laid.laid_out(px(500.), false);
        assert!(laid.laid_out(px(480.), false));
    }

    // A text made for a white ground, or for a black one, as by Rich and by the errors of IPython.
    #[test]
    fn any_color_of_a_text_is_read_on_a_dark_ground_and_on_a_light_one() {
        for ground in [0x000000, 0x121212, 0x303030, 0xe5e5e5, 0xffffff].map(rgb) {
            let colors = (16..=u8::MAX).map(Color::Indexed);
            for color in colors.chain([Color::Rgb(0, 0, 0), Color::Rgb(0, 0, 255), Color::Rgb(255, 255, 255)]) {
                let drawn = readable(drawn_color(color), ground);
                let (a, b) = (luminance(drawn) + 0.05, luminance(ground) + 0.05);
                let contrast = a.max(b) / a.min(b);
                assert!(contrast > LEAST_CONTRAST - 0.01, "{color:?} on {ground:?}: {contrast}");
            }
        }
        // On a ground of its own too: IPython marks what failed in an error, in the colors of its code.
        for theme in BuiltinTheme::ALL {
            theme::set(&theme.values());
            for tone in [Tone::Plain, Tone::Warning, Tone::Error] {
                for ground in [
                    None,
                    Some(Color::Indexed(3)),
                    Some(Color::Indexed(7)),
                    Some(Color::Rgb(0, 0, 255)),
                ] {
                    // With a ground alone too, as the names in what failed are.
                    let colors = (0..=15).chain([21, 28, 124, 241]).map(|n| Some(Color::Indexed(n)));
                    for text in colors.chain(ground.map(|_| None)) {
                        let style = Style {
                            text,
                            ground,
                            ..Style::default()
                        };
                        let drawn = highlight(style, tone).color.expect("it has a color");
                        let under = under(style, tone);
                        let (a, b) = (luminance(under.blend(drawn.into())) + 0.05, luminance(under) + 0.05);
                        let contrast = a.max(b) / a.min(b);
                        assert!(
                            contrast > LEAST_CONTRAST - 0.05,
                            "{style:?} of {tone:?} in {theme:?}: {contrast}"
                        );
                    }
                }
            }
        }
        // One that is read already stays as it is.
        let (drawn, asked) = (readable(rgb(0xffd700), rgb(0x121212)), rgb(0xffd700));
        assert!((drawn.r - asked.r).abs() + (drawn.g - asked.g).abs() + (drawn.b - asked.b).abs() < 0.01);
    }
}
