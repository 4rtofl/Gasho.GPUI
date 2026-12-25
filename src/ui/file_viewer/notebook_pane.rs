// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Jupyter Notebook drawn as its cells, in the Viewer and in the file panel: Markdown as the conversation draws it,
//! code in its box with the number of its run beside it, and its results under it.
//!
//! The source of a cell and each of its results are parts, of any height, and all are laid out once to know it. From then
//! on only those near what is seen are, with room left for the others, until the width changes; and, wherever they are,
//! those Tab goes on to and those the pick goes through.

use std::cell::RefCell;
use std::iter;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::attachment::image_dimensions;
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::markdown::{Block, Html, parse};
use gpui::{
    AnyElement, App, Context, CursorStyle, FocusHandle, FontStyle, FontWeight, HighlightStyle, Hsla, Image,
    ImageFormat, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Render, RenderImage, Rgba,
    SMOOTH_SVG_SCALE_FACTOR, ScrollEvent, ScrollHandle, SharedString, SvgRenderer, Task, UnderlineStyle, WeakEntity,
    Window, canvas, div, img, point, prelude::*, px,
};

use super::super::conversation_pick::TextPicks;
use super::super::detail::markdown_body_among;
use super::super::files_panel::{LINE_HEIGHT, Lines, TEXT_SIZE, follow_pick, sideways};
use super::super::focus_ring::focus_visible;
use super::super::fonts::is_cjk;
use super::super::lazy_rows::lazy_rows;
use super::super::pick_text::Pick;
use super::super::rich_text::{Inlines, Piece, rich_text};
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::tab_stops::reveal;
use super::super::theme::{
    AMBER, AMBER_200, AMBER_300, BLUE_300, BLUE_400, CYAN_200, CYAN_300, EMERALD_300, EMERALD_400, FOREGROUND, MONO,
    MUTED_FG, RADIUS_MD, RED_300, RED_400, RED_500, SURFACE, TwText, VIOLET_300, VIOLET_400, rgb, soft,
};
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, terminal};
use super::ansi::{Color, Mark, Style, Written};
use super::json_pane::Place;
use super::notebook::{Cell, CellKind, Notebook, Output, Picture, Tone};

/// How far around what is seen the parts are drawn, and their pictures kept decoded, in heights of the box.
const DRAWN: f32 = 1.;
const KEPT: f32 = 3.;
const PADDING: f32 = 12.;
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
/// The least contrast of a color of a text that is not of the theme with the ground: a notebook may be made on another.
const LEAST_CONTRAST: f32 = 4.5;
/// The box of a picture whose size is not known yet, and the height of what is said of one that is not drawn.
const UNKNOWN_SIZE: f32 = 120.;
const SAID: f32 = 20.;
/// The longest side of a picture that every graphics card draws.
const MAX_SIDE: u32 = 16_384;
const TOO_LARGE: &str = "画像が大きすぎるので、表示できません。";
const NOT_READ: &str = "画像を表示できませんでした。";

pub(super) struct NotebookPane {
    /// What draws the Markdown and the code, as it does those of the conversation.
    root: WeakEntity<Root>,
    this: WeakEntity<Self>,
    place: Place,
    /// What the ids of its text and of its controls begin with, after what names the button that copies code.
    key: String,
    parts: Vec<Part>,
    left_out: usize,
    /// The parts drawn last, in order and apart.
    drawn: Vec<Range<usize>>,
    /// The parts with a control Tab comes to.
    keyed: Vec<usize>,
    /// The control that had the keys as this was drawn last.
    had_keys: Option<SharedString>,
    /// Has the keys in the Viewer once the text is pressed, for Space to scroll it and press no button.
    focus: FocusHandle,
    /// What is picked of the Markdown and the code; and the part pressed last, when it is lines, which have their own.
    picks: TextPicks,
    picking: Option<usize>,
    /// All of the Markdown and the code is picked as it is drawn next.
    picking_all: bool,
    /// The file was read again since this was drawn.
    read_again: bool,
    scroll: ScrollHandle,
    laid: Rc<RefCell<Laid>>,
}

/// The source of a cell, or one of its results.
struct Part {
    /// Its cell and, of a result, which it is in it, from 1.
    cell: usize,
    output: Option<usize>,
    /// What the cell is and the number of its run, on its first part.
    first: Option<(&'static str, Option<SharedString>)>,
    last: bool,
    shown: Shown,
}

enum Shown {
    /// Of a cell with nothing in it.
    Nothing,
    /// Markdown, or code as a block of it.
    Blocks(Vec<Block>),
    Lines(Box<ShownLines>),
    Picture(Box<ShownPicture>),
    Said(SharedString),
}

struct ShownPicture {
    picture: Arc<Picture>,
    /// How large it is drawn, once it is known.
    size: Option<(f32, f32)>,
    state: State,
}

enum State {
    /// Far from what is seen.
    Away,
    Reading {
        _task: Task<()>,
    },
    Drawn(Arc<RenderImage>),
    Failed(&'static str),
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
    /// The width at which the heights of them all are known, if they are.
    width: Option<Pixels>,
    heights: Vec<f32>,
    /// The part at the top of what is seen, and how far down in it that is, to be there again in another width.
    at_top: Option<(usize, f32)>,
}

impl Laid {
    fn new(parts: usize) -> Self {
        Self {
            width: None,
            heights: vec![0.; parts],
            at_top: None,
        }
    }

    /// Where the part `i` starts, from the top of them all.
    fn top(&self, i: usize) -> f32 {
        PADDING + self.heights[..i].iter().sum::<f32>()
    }

    /// The part at `y` and how far down in it that is, below the top of the first.
    fn part_at(&self, y: f32) -> Option<(usize, f32)> {
        let mut down = y - PADDING;
        if down <= 0. {
            return None;
        }
        for (i, &height) in self.heights.iter().enumerate() {
            if down < height {
                return Some((i, down / height));
            }
            down -= height;
        }
        None
    }
}

impl NotebookPane {
    pub(super) fn new(notebook: Notebook, place: Place, root: WeakEntity<Root>, cx: &Context<Self>) -> Self {
        cx.on_release(|this, cx| {
            for part in this.parts.drain(..) {
                part.release(cx);
            }
            this.place.stops.forget(|id| part_of(&this.key, id).is_some());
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
            left_out,
            drawn: Vec::new(),
            keyed: Vec::new(),
            had_keys: None,
            focus: cx.focus_handle(),
            picks: TextPicks::default(),
            picking: None,
            picking_all: false,
            read_again: false,
            scroll: ScrollHandle::new(),
            laid: Rc::new(RefCell::new(Laid::new(parts.len()))),
            parts,
        }
    }

    /// Draws `notebook`, of the same file read again, from where the one before was scrolled to and with the pictures it
    /// still has.
    pub(super) fn read_again(&mut self, notebook: Notebook, cx: &mut Context<Self>) {
        self.let_go();
        self.left_out = notebook.left_out;
        let mut before = std::mem::replace(&mut self.parts, parts(notebook));
        for now in self.parts.iter_mut().filter_map(Part::picture) {
            let same = (before.iter_mut())
                .filter_map(Part::picture)
                .find(|before| before.picture == now.picture);
            if let Some(same) = same {
                now.size = same.size;
                if !matches!(same.state, State::Reading { .. }) {
                    now.state = std::mem::replace(&mut same.state, State::Away);
                }
            }
        }
        for part in before {
            part.release(cx);
        }
        *self.laid.borrow_mut() = Laid::new(self.parts.len());
        self.read_again = true;
        cx.notify();
    }

    pub(super) fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }

    pub(super) fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    /// Whether the control `id` is a link or code of it, and not a button.
    pub(super) fn is_text(&self, id: &str) -> bool {
        id.starts_with(&self.key)
    }

    /// What is picked of it, to be copied.
    pub(super) fn picked(&self) -> Option<String> {
        let lines = self.picking.and_then(|i| self.lines(i));
        lines
            .and_then(|lines| lines.pick.text(&lines.lines))
            .or_else(|| self.picks.text())
    }

    /// Picks all of what code wrote at once, where the text pressed last is that, or else all of the Markdown and the
    /// code.
    pub(super) fn pick_all(&mut self, cx: &mut Context<Self>) {
        match self.picking.and_then(|i| self.lines_mut(i)) {
            Some(ShownLines { pick, lines, .. }) => pick.all(lines),
            None => self.picking_all = true,
        }
        cx.notify();
    }

    /// Lets go of what is picked. Whether something was.
    fn let_go(&mut self) -> bool {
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

    /// The pick of the lines pressed, and what scrolls them, for a drag to go on.
    fn picked_lines(&mut self) -> Option<(&mut Pick, &ScrollHandle)> {
        match &mut self.parts.get_mut(self.picking?)?.shown {
            Shown::Lines(lines) => Some((&mut lines.pick, &self.scroll)),
            _ => None,
        }
    }

    /// A press in it starts picking its text: of one result's lines, or of the Markdown and the code.
    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let in_viewer = self.place.within.is_none();
        self.root
            .update(cx, |root, cx| {
                root.let_go_of_text(cx);
                if !in_viewer && root.terminal_focused(window) {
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
        match pressed.and_then(|i| self.lines_mut(i)) {
            Some(lines) => lines.pick.press(at, extend, clicks),
            None => {
                self.picks.press(at, extend, clicks);
            }
        }
        cx.notify();
    }

    /// Whether `at`, out of the text, is on the scrollbar beside it.
    fn on_scrollbar(&self, at: Point<Pixels>) -> bool {
        let frame = self.scroll.bounds();
        frame.contains(&at) && at.x >= frame.right() - px(THICKNESS)
    }

    /// The parts in what is seen and in `by` heights of the box above and under it, once their heights are known.
    fn around(&self, by: f32) -> Option<Range<usize>> {
        let laid = self.laid.borrow();
        laid.width?;
        let seen = f32::from(self.scroll.bounds().size.height);
        let end = laid.heights.iter().sum::<f32>();
        // Scrolled past the end, it is put back only as it is laid out.
        let top = (-f32::from(self.scroll.offset().y) - PADDING).clamp(0., (end - seen).max(0.));
        Some(parts_between(&laid.heights, top - by * seen, top + seen + by * seen))
    }

    /// The parts to draw, those `near` what is seen among them: Tab goes from the part `focused`, which has the keys, to
    /// the next with a control, and from out of the notebook to its first or its last; and the text picked is known only
    /// of what is drawn.
    fn to_draw(&self, near: Range<usize>, focused: Option<usize>) -> Vec<Range<usize>> {
        let before = focused.and_then(|at| self.keyed.iter().rfind(|&&i| i < at));
        let after = focused.and_then(|at| self.keyed.iter().find(|&&i| i > at));
        let ends = [self.keyed.first(), self.keyed.last(), before, after];
        let alone = ends.into_iter().flatten().copied().chain(focused).chain(self.picking);
        let held: Vec<_> = (self.picks.held().iter())
            .filter_map(|key| part_of(&self.key, key))
            .collect();
        let held = held
            .iter()
            .min()
            .zip(held.iter().max())
            .map(|(&from, &to)| from..to + 1);
        let ranges = iter::once(near).chain(alone.map(|i| i..i + 1)).chain(held);
        joined(ranges.collect(), self.parts.len())
    }

    /// Decodes the pictures near what is seen, away from the window, and lets go of the others.
    fn read_pictures(&mut self, cx: &mut Context<Self>) {
        let Some(near) = self.around(KEPT) else {
            return;
        };
        for (i, part) in self.parts.iter_mut().enumerate() {
            let Some(shown) = part.picture() else {
                continue;
            };
            let kept = matches!(shown.state, State::Reading { .. } | State::Drawn(_));
            if kept && !near.contains(&i) {
                let state = std::mem::replace(&mut shown.state, State::Away);
                cx.defer(|cx| state.release(cx));
            } else if near.contains(&i) && matches!(shown.state, State::Away) {
                let (picture, svg) = (shown.picture.clone(), cx.svg_renderer());
                let decoded = cx.background_executor().spawn(async move { decode(&picture, svg) });
                shown.state = State::Reading {
                    _task: cx.spawn(async move |this, cx| {
                        let decoded = decoded.await;
                        this.update(cx, |this, cx| this.picture_read(i, decoded, cx)).ok();
                    }),
                };
            }
        }
    }

    fn picture_read(&mut self, i: usize, decoded: Result<Arc<RenderImage>, &'static str>, cx: &mut Context<Self>) {
        let Some(shown) = self.parts.get_mut(i).and_then(Part::picture) else {
            return;
        };
        let mut laid = self.laid.borrow_mut();
        let room = laid.width.map(|width| f32::from(width) - NUMBERS - BESIDE);
        let before = room.map(|room| shown.height(room));
        if let Ok(image) = &decoded
            && shown.size.is_none()
        {
            let scale = if shown.picture.is_svg() {
                SMOOTH_SVG_SCALE_FACTOR
            } else {
                1.
            };
            let own = image.size(0);
            let own = (own.width.0 as f32 / scale, own.height.0 as f32 / scale);
            shown.size = Some(shown.picture.sized(own).unwrap_or(own));
        }
        shown.state = decoded.map_or_else(State::Failed, State::Drawn);
        if let Some((room, before)) = room.zip(before) {
            let grown = shown.height(room) - before;
            laid.heights[i] += grown;
            // What is seen under it stays where it is.
            let offset = self.scroll.offset();
            if laid.top(i) < -f32::from(offset.y) {
                self.scroll.set_offset(point(offset.x, offset.y - px(grown)));
            }
        }
        cx.notify();
    }

    fn render_part(&self, i: usize, detail: &Detail, cx: &Context<Root>) -> AnyElement {
        let part = &self.parts[i];
        let n = part.cell;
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
                let key = format!("{}-{i}", self.key);
                let body = markdown_body_among(&key, blocks, detail, &self.picks, &self.place.stops, cx);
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
                State::Failed(why) => said((*why).into()),
                state => {
                    let image = match state {
                        State::Drawn(image) => Some(img(image.clone()).size_full()),
                        _ => None,
                    };
                    let known = if image.is_some() { "picture" } else { "picture to come" };
                    let sheet = match shown.size {
                        Some((width, height)) => div().w_full().max_w(px(width)).aspect_ratio(width / height),
                        None => div().size(px(UNKNOWN_SIZE)),
                    };
                    // On paper, whatever the theme: a figure with no ground of its own has black axes.
                    let sheet = sheet.bg(rgb(0xffffff)).children(image);
                    (known.to_owned(), div().w_full().flex().child(sheet).into_any_element())
                }
            },
            Shown::Said(why) => said(why.clone()),
        };
        let cell = part.first.as_ref().map(|(kind, _)| format!("notebook-cell {n} {kind}"));
        let output = part
            .output
            .map(|output| format!("notebook-output {n}.{output} {known}"));
        let laid = self.laid.clone();
        div()
            .id(("notebook-part", i))
            .when_some(cell, |b, cell| b.debug_selector(move || cell))
            .relative()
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
            .child(
                canvas(
                    move |bounds, _, _| laid.borrow_mut().heights[i] = bounds.size.height.into(),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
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
        sideways("notebook-lines")
            .track_scroll(&lines.across)
            .relative()
            .py(px(6.))
            .rounded(px(RADIUS_MD))
            .map(|b| match lines.tone {
                Tone::Plain => b,
                Tone::Warning => b.bg(soft(AMBER)),
                Tone::Error => b.bg(soft(RED_500)).text_color(rgb(RED_300)),
            })
            .font_family(MONO)
            .text_size(px(TEXT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .whitespace_nowrap()
            .cursor(CursorStyle::IBeam)
            .child(lines.pick.frame(count))
            .child(lazy_rows(count, rows).width_from(move |window, _| longest.widest(window)))
            .into_any_element()
    }
}

impl Render for NotebookPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stops = self.place.stops.clone();
        let focused = stops.focused_id(window).filter(|id| part_of(&self.key, id).is_some());
        if std::mem::take(&mut self.read_again) {
            // Their code may be another's now, or no more.
            stops.forget(|id| part_of(&self.key, id).is_some() && focused.as_deref() != Some(id));
        }
        // Brought into view here, where the parts are measured, and not by what moved the keys to it.
        let had_keys = std::mem::replace(&mut self.had_keys, focused.clone());
        if let Some(id) = focused.clone().filter(|_| focused != had_keys) {
            let stop = stops.stop(id, cx);
            if focus_visible(&stop.focus, window, cx) {
                reveal(stop.bounds(), iter::once(&self.scroll).chain(&self.place.within));
            }
        }
        self.read_pictures(cx);
        self.picks.forget_drawn();
        let count = self.parts.len();
        let picking_all = std::mem::take(&mut self.picking_all);
        let near = self.around(DRAWN).filter(|_| !picking_all);
        let whole = near.is_none();
        self.drawn = match near {
            Some(near) => self.to_draw(near, focused.and_then(|id| part_of(&self.key, &id))),
            None => iter::once(0..count).filter(|all| !all.is_empty()).collect(),
        };
        let seen = self.scroll.bounds().size.height;
        {
            let mut laid = self.laid.borrow_mut();
            if laid.width.is_some() {
                laid.at_top = laid.part_at(-f32::from(self.scroll.offset().y));
            }
        }
        let room = |parts: Range<usize>| {
            let height = self.laid.borrow().heights[parts].iter().sum::<f32>();
            div().flex_none().h(px(height)).into_any_element()
        };
        let parts = self.root.update(cx, |root, cx| -> Vec<AnyElement> {
            let Some(detail) = root.detail_ref() else {
                return Vec::new();
            };
            let mut parts = Vec::new();
            let mut end = 0;
            for drawn in &self.drawn {
                parts.push(room(end..drawn.start));
                parts.extend(drawn.clone().map(|i| self.render_part(i, detail, cx)));
                end = drawn.end;
            }
            parts.push(room(end..count));
            parts
        });
        if whole {
            // Their controls have been made with them.
            let ids = stops.ids();
            self.keyed = ids.iter().filter_map(|id| part_of(&self.key, id)).collect();
            self.keyed.sort_unstable();
            self.keyed.dedup();
        }
        let left_out = match (count, self.left_out) {
            (0, 0) => Some("セルがありません。".to_owned()),
            (_, 0) => None,
            (_, count) => Some(format!("大きいので、残りの {count} 個のセルは表示していません。")),
        };
        let (pane, laid, scroll) = (self.this.clone(), self.laid.clone(), self.scroll.clone());
        let all = picking_all.then(|| self.picks.clone());
        // After the parts, whose heights and texts are then known.
        let measure = canvas(
            move |bounds, _, cx| {
                if let Some(picks) = all {
                    picks.all();
                }
                let mut laid = laid.borrow_mut();
                let width = bounds.size.width;
                // Higher than it was, the box has room for more of them.
                let mut again = scroll.bounds().size.height > seen;
                if laid.width != Some(width) {
                    laid.width = whole.then_some(width);
                    if whole && let Some((i, down)) = laid.at_top.take() {
                        let top = laid.top(i) + down * laid.heights[i];
                        scroll.set_offset(point(scroll.offset().x, px(-top)));
                    }
                    again = true;
                }
                if again {
                    cx.defer(move |cx| {
                        pane.update(cx, |_, cx| cx.notify()).ok();
                    });
                }
            },
            |_, _, _, _| {},
        );
        div()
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
                    // In a low window the panel scrolls too: not with the notebook, but once that is at its end. The
                    // notebook has been moved by this already, past its end where there is less left.
                    .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                        let by = event.delta.pixel_delta(px(LINE_HEIGHT)).y;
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
                            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                if event.button == MouseButton::Left
                                    && !this.on_scrollbar(event.position)
                                    && this.let_go()
                                {
                                    cx.notify();
                                }
                            }))
                            .children(parts.unwrap_or_default())
                            .children(left_out.map(|said| {
                                let selector = format!("notebook-said {said}");
                                div()
                                    .debug_selector(move || selector)
                                    .tw_text_sm()
                                    .text_color(MUTED_FG())
                                    .child(said)
                            }))
                            .child(measure.flex_none().w_full().h_0())
                            .child(self.picks.over(self.scroll.clone()))
                            .child(follow_pick(Self::picked_lines, cx)),
                    )
                    .scrollbars()
                    .handle(&self.scroll),
            )
    }
}

/// The part of the notebook, whose ids begin with `key`, that the control or the piece of text `id` is in.
fn part_of(key: &str, id: &str) -> Option<usize> {
    let id = id.strip_prefix("copy-").unwrap_or(id);
    let part = id.strip_prefix(key)?.strip_prefix('-')?.split('-').next()?;
    part.parse().ok()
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

fn parts(notebook: Notebook) -> Vec<Part> {
    let Notebook { language, cells, .. } = notebook;
    let cells = cells.into_iter().enumerate();
    cells.flat_map(|(i, cell)| parts_of(i + 1, cell, &language)).collect()
}

/// The parts of `cell`, the `n`th, whose code is in `language`.
fn parts_of(n: usize, cell: Cell, language: &str) -> Vec<Part> {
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
        cell: n,
        output,
        first: (i == 0).then(|| (kind, number.clone())),
        last: i == last,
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
                picture: Arc::new(picture),
                state: State::Away,
            })),
            Output::Said(said) => Self::Said(said.into()),
        }
    }
}

impl ShownPicture {
    /// How high it, or what is said in its place, is drawn in a `room` this wide.
    fn height(&self, room: f32) -> f32 {
        match (&self.state, self.size) {
            (State::Failed(_), _) => SAID,
            (_, Some((width, height))) => room.min(width) * height / width,
            (_, None) => UNKNOWN_SIZE,
        }
    }
}

impl State {
    fn release(self, cx: &mut App) {
        if let Self::Drawn(image) = self {
            cx.drop_image(image, None);
        }
    }
}

/// The image of `picture`, or why there is none.
fn decode(picture: &Picture, svg: SvgRenderer) -> Result<Arc<RenderImage>, &'static str> {
    let bytes = if picture.is_svg() {
        picture.data.clone().into_bytes()
    } else {
        decode_base64(&picture.data).ok_or(NOT_READ)?
    };
    let format = format_of(&bytes)
        .or_else(|| ImageFormat::from_mime_type(&picture.mime))
        .ok_or(NOT_READ)?;
    // Before it is decoded, which would take the memory for as large a picture as its first bytes say it is.
    if image_dimensions(Some(format.mime_type()), &bytes).is_some_and(|(width, height)| width.max(height) > MAX_SIDE) {
        return Err(TOO_LARGE);
    }
    let image = Image::from_bytes(format, bytes)
        .to_image_data(svg)
        .map_err(|_| NOT_READ)?;
    let size = image.size(0);
    if size.width.0.max(size.height.0).unsigned_abs() > MAX_SIDE {
        return Err(TOO_LARGE);
    }
    Ok(image)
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
                style: highlight(mark.style),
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

fn highlight(style: Style) -> HighlightStyle {
    let text = |color: Color| match color {
        Color::Indexed(0..=15) => Hsla::from(drawn_color(color)),
        _ => Hsla::from(readable(drawn_color(color), SURFACE())),
    };
    HighlightStyle {
        color: style.text.map(text),
        // Under a text of any of the colors.
        background_color: (style.ground).map(|color| Hsla::from(drawn_color(color)).opacity(0.25)),
        font_weight: style.bold.then_some(FontWeight::SEMIBOLD),
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: style.underline.then(|| UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// `color` mixed with white, or on a light ground with black, as far as it takes for a text in it to be read on `ground`.
fn readable(color: Rgba, ground: Rgba) -> Rgba {
    let (light, under) = (luminance(color), luminance(ground) + 0.05);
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
        // One that is read already stays as it is.
        let (drawn, asked) = (readable(rgb(0xffd700), rgb(0x121212)), rgb(0xffd700));
        assert!((drawn.r - asked.r).abs() + (drawn.g - asked.g).abs() + (drawn.b - asked.b).abs() < 0.01);
    }
}
