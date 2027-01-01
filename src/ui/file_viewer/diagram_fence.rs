// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The blocks of code in Mermaid of the conversation, and of a Markdown's file, drawn as the diagrams they say, with
//! the ways to see the text, to see the diagram over the whole window and to save it. One that says none is its text,
//! under why. Each is read once, as it is first drawn, a few at a time, and is its text until then, or, written again in
//! the panel's file, the diagram it was. It is painted while it is near what is seen. None is as high as its text: what is
//! read under one stays where it is as one takes the place of the other ([`hold`]).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gasho_gpui::i18n;
use gasho_gpui::image_view::{Point, Size, fit_scale};
use gasho_gpui::markdown::{Block, is_mermaid};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Context, Div, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, RenderImage, ScrollHandle, SharedString, Stateful, Style, Task, Window, canvas, div,
    img, prelude::*, px, size,
};

use super::super::anim::Hovered;
use super::super::conversation_pick::{Copied, Kind, Mark, Path};
use super::super::detail::{AnchorElement, Glide};
use super::super::dock_panel::panel_button;
use super::super::files_panel::view_toggle;
use super::super::focus_ring::{Ringed, watch_pointer};
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::markdown_view::{Fence as CodeBlock, Md, Session, expand_tabs, line, quiet};
use super::super::tab_stops::act;
use super::super::theme::{FOREGROUND, HIGHLIGHT, RADIUS_XL, TwText, rgb};
use super::super::tooltip;
use super::super::{Detail, Root, SidePanel, trial};
use super::diagram::{self, Drawing, Reading, Saved, read_apart};
use super::formats::Why;
use super::mermaid::GROUND;
use super::views::{only_text, outcome};

/// The id of what a diagram that is no file is called ([`i18n::text`]).
const NAME: &str = "viewer-diagram-name";
/// The most room one takes in a text.
const ROOM: Size = Size {
    width: 800.,
    height: 480.,
};
/// The pixels painted for each of its own there: those of a screen of twice the density.
const PIXELS: f32 = 2.;
/// How many are read at once, for one that takes long not to hold up those after it.
const AT_ONCE: usize = 3;
/// What the parts of the Markdown in the file panel are known by.
const IN_PANEL: &str = "dock-file";

/// The diagrams of the open session's texts.
#[derive(Default)]
pub(super) struct Fences {
    /// What those read say, by their text, or why one is shown as its text alone.
    read: HashMap<SharedString, Result<Arc<Drawing>, Why>>,
    reading: Vec<(SharedString, Reading)>,
    /// Those shown as their text.
    sources: RefCell<HashSet<Fence>>,
    saving: bool,
    /// What the conversation says came of saving a diagram.
    said: Option<Saved>,
    /// Those drawn since [`hold`] was last asked for.
    laid: RefCell<HashMap<Fence, Laid>>,
    /// Those drawn in a box that scrolls by itself since [`hold_box`] was.
    boxed: RefCell<HashMap<Fence, Laid>>,
    /// The keys of the blocks that were drawn as what was read of a text.
    known: RefCell<HashSet<SharedString>>,
    panel: RefCell<PanelText>,
    /// Where the blocks were as each of the texts [`held`], by its name, was drawn last: one may not be for a while, as
    /// something is over it, and go on from there.
    placed: Rc<RefCell<HashMap<SharedString, Placed>>>,
}

/// The Markdown the panel drew last.
#[derive(Default)]
struct PanelText {
    path: String,
    /// As it was read: the line breaks of a block's text are those of the file.
    text: String,
    /// The diagrams in it, in their order.
    diagrams: Vec<InPanel>,
    /// How many of them are drawn by now, as it is drawn once more.
    drawn: usize,
    /// How many there were in it so far, which each is named by.
    named: usize,
}

/// A diagram of the panel's Markdown: as that is written again, the same one, be it in another block or of another text.
struct InPanel {
    /// What it is known by, as one of elsewhere is by its block.
    key: SharedString,
    code: SharedString,
    /// The text it was drawn as what was read of. That is there until its own is read, rather than its text, as high as
    /// it may be, between the two.
    drawn_as: Option<SharedString>,
}

impl PanelText {
    /// It says `blocks` now: the diagrams whose texts are there no more gave way to those whose texts were not, in their
    /// order, which are shown as their text if they were (`sources`).
    fn written(&mut self, blocks: &[Block], sources: &mut HashSet<Fence>) {
        let mut now = Vec::new();
        texts(blocks, &mut now);
        let before = std::mem::take(&mut self.diagrams);
        let mut of_text: HashMap<SharedString, VecDeque<usize>> = HashMap::new();
        for (i, diagram) in before.iter().enumerate() {
            of_text.entry(diagram.code.clone()).or_default().push_back(i);
        }
        let mut before: Vec<Option<InPanel>> = before.into_iter().map(Some).collect();
        let still: Vec<Option<InPanel>> = (now.iter())
            .map(|code| before[of_text.get_mut(*code)?.pop_front()?].take())
            .collect();
        let mut gone = before.into_iter().flatten();
        for (code, still) in now.into_iter().zip(still) {
            let diagram = still.unwrap_or_else(|| {
                let code = SharedString::from(code.to_owned());
                let Some(InPanel {
                    key,
                    code: before,
                    drawn_as,
                }) = gone.next()
                else {
                    let key = format!("{IN_PANEL}-{}-{}", self.path, self.named).into();
                    self.named += 1;
                    return InPanel {
                        key,
                        code,
                        drawn_as: None,
                    };
                };
                let was = Fence {
                    key: key.clone(),
                    code: before,
                };
                if sources.remove(&was) {
                    sources.insert(Fence {
                        code: code.clone(),
                        ..was
                    });
                }
                InPanel { key, code, drawn_as }
            });
            self.diagrams.push(diagram);
        }
    }

    /// The one that is drawn after those drawn by now.
    fn next_drawn(&mut self) -> Option<&mut InPanel> {
        let diagram = self.diagrams.get_mut(self.drawn)?;
        self.drawn += 1;
        Some(diagram)
    }
}

/// How a block is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// As its text, while it is read.
    Asked,
    /// As its text under why it is no diagram.
    Failed,
    Text,
    Diagram,
}

/// A block as it is drawn, and as what was read of which text, with what it is laid out as once it is.
type Laid = (Shown, Option<SharedString>, Rc<Cell<Option<LayoutId>>>);

/// Where a block is under where [`held`] is drawn, as if what scrolls it were not scrolled.
struct Place {
    shown: (Shown, Option<SharedString>),
    top: Pixels,
    bottom: Pixels,
}

/// The top of what is [`held`] in the window, and where the blocks in it are under that.
type Placed = (Pixels, HashMap<Fence, Place>);

/// What the conversation glides by, and whether that is to a message at its top, or else (`false`) to its end.
type Gliding<'a> = (&'a Cell<Option<Glide>>, bool);

/// A block of code: where it is, or which it is of those in the panel, and its text. The same text may be in several
/// places.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Fence {
    key: SharedString,
    code: SharedString,
}

impl Fence {
    fn is_in_panel(&self) -> bool {
        self.key.starts_with(IN_PANEL)
    }
}

#[cfg(all(test, target_os = "linux"))]
impl Fences {
    pub(super) fn is_empty(&self) -> bool {
        self.read.is_empty()
    }

    pub(super) fn is_reading(&self, code: &str) -> bool {
        self.reading.iter().any(|(text, _)| **text == *code)
    }

    /// As if nothing was read yet.
    pub(super) fn forget(&mut self) {
        *self = Self {
            placed: self.placed.clone(),
            ..Self::default()
        };
    }

    /// As if the diagram `code` says was not, which it was.
    pub(super) fn forget_one(&mut self, code: &str) -> Option<Arc<Drawing>> {
        self.read.remove(code)?.ok()
    }

    /// The block at `key`, `code`, is shown as its text (`source`), or as what it says.
    pub(super) fn show_at(&mut self, key: &str, code: &str, source: bool) {
        let fence = Fence {
            key: key.to_owned().into(),
            code: code.to_owned().into(),
        };
        self.show(&fence, source);
    }
}

impl Fences {
    /// `fence` is shown as its text (`source`), or as the diagram.
    fn show(&mut self, fence: &Fence, source: bool) {
        let sources = self.sources.get_mut();
        if source {
            sources.insert(fence.clone());
        } else {
            sources.remove(fence);
        }
    }
}

/// A diagram in a text: narrower than it is, the text draws it smaller.
#[derive(IntoElement)]
struct Picture {
    /// What it is known by. What was painted of another drawing known by the same stays until this one is painted.
    id: SharedString,
    drawing: Arc<Drawing>,
}

/// What is painted of a [`Picture`], for as long as it is drawn.
#[derive(Default)]
struct Painted {
    /// What it is painted of while it is near what is seen: one is not painted before, nor kept after, there being any
    /// number of them in a text.
    of: Option<Arc<Drawing>>,
    /// Until that is painted, what was of the one before.
    image: Option<Arc<RenderImage>>,
    painting: Option<Task<()>>,
}

impl Painted {
    fn new(cx: &mut Context<Self>) -> Self {
        cx.on_release(|this, cx| this.let_go(cx)).detach();
        Self::default()
    }

    fn drawn(&mut self, near: bool, drawing: &Arc<Drawing>, scale: f32, cx: &mut Context<Self>) {
        let of = near.then_some(drawing);
        if of.map(Arc::as_ptr) == self.of.as_ref().map(Arc::as_ptr) {
            return;
        }
        self.of = of.cloned();
        if !near {
            self.let_go(cx);
            return;
        }
        let drawing = drawing.clone();
        let painted = cx
            .background_executor()
            .spawn(async move { drawing.picture(Point::default(), drawing.size, scale) });
        self.painting = Some(cx.spawn(async move |this, cx| {
            let painted = painted.await;
            this.update(cx, |this, cx| {
                this.let_go(cx);
                this.image = painted;
                cx.notify();
            })
            .ok();
        }));
    }

    /// Whether what is painted is of `drawing`.
    fn is_of(&self, drawing: &Arc<Drawing>) -> bool {
        self.painting.is_none() && self.of.as_ref().is_some_and(|of| Arc::ptr_eq(of, drawing))
    }

    fn let_go(&mut self, cx: &mut App) {
        self.painting = None;
        if let Some(image) = self.image.take() {
            cx.defer(move |cx| cx.drop_image(image, None));
        }
    }
}

/// The room a [`Picture`] takes: `Size`, or less where there is less, as high for its width. What is as wide as what is in
/// it, as the bubble of what the person says is, asks it how wide that is.
struct Room(Size);

impl Element for Room {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
        _: &mut App,
    ) -> (LayoutId, ()) {
        let Size { width, height } = self.0;
        let layout = window.request_measured_layout(Style::default(), move |known, available, _, _| {
            let wide = known.width.unwrap_or(match available.width {
                AvailableSpace::Definite(room) => px(width).min(room),
                AvailableSpace::MinContent => px(0.),
                AvailableSpace::MaxContent => px(width),
            });
            size(wide, known.height.unwrap_or(wide * (height / width)))
        });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

impl RenderOnce for Picture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, drawing } = self;
        let scale = fit_scale(drawing.size, ROOM);
        let painted = window.use_keyed_state(id, cx, |_, cx| Painted::new(cx));
        let is_painted = painted.read(cx).is_of(&drawing);
        let image = painted.read(cx).image.clone();
        div()
            .debug_selector(|| "diagram-picture".into())
            .relative()
            .child(Room(Size {
                width: drawing.size.width * scale,
                height: drawing.size.height * scale,
            }))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let near = window.content_mask().bounds.dilate(window.viewport_size().height);
                        let near = near.intersects(&bounds);
                        painted.update(cx, |painted, cx| painted.drawn(near, &drawing, scale * PIXELS, cx));
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .children(image.map(|image| {
                img(image)
                    .debug_selector(move || {
                        let name = if is_painted {
                            "diagram-painted"
                        } else {
                            "diagram-painted-before"
                        };
                        name.into()
                    })
                    .absolute()
                    .inset_0()
                    .size_full()
            }))
    }
}

/// The block of code `block` as the diagram it says; none where it is drawn as any other. `writing`: the agent still
/// writes the text it is in.
pub(in crate::ui) fn render(session: Session, block: &CodeBlock, writing: bool, md: &Md) -> Option<AnyElement> {
    let &CodeBlock {
        key,
        lang,
        code,
        open,
        path,
    } = block;
    // While the agent writes, one whose fence is not closed is not all there.
    let being_written = open == Some(true) && writing;
    if !is_mermaid(lang) || being_written || code.trim().is_empty() {
        return None;
    }
    let (detail, cx) = session;
    let fences = &detail.file_viewing.fences;
    let mut panel = fences.panel.borrow_mut();
    let in_panel = if key.starts_with(IN_PANEL) {
        panel.next_drawn()
    } else {
        None
    };
    let fence = Fence {
        key: (in_panel.as_ref()).map_or_else(|| key.to_owned().into(), |diagram| diagram.key.clone()),
        code: code.to_owned().into(),
    };
    let text = || md.code_block(&fence.key, lang, code, path).into_any_element();
    let column = || div().min_w_0().flex().flex_col().gap_2();
    let before = in_panel.as_ref().and_then(|diagram| diagram.drawn_as.clone());
    let read = (fences.read.get_key_value(code)).or_else(|| fences.read.get_key_value(before.as_ref()?));
    let (shown, block) = match read {
        None => (Shown::Asked, div().min_w_0().child(text())),
        Some((_, Err(why))) => (
            Shown::Failed,
            column().child(only_text(&why.said().into())).child(text()),
        ),
        Some((_, Ok(drawing))) => {
            let source = fences.sources.borrow().contains(&fence);
            let (body, tools) = drawn(session, &fence, source, drawing, text, md, path);
            let shown = if source { Shown::Text } else { Shown::Diagram };
            (shown, column().child(body).child(tools))
        }
    };
    let drawn_as = read.map(|(code, _)| code.clone());
    if drawn_as.is_some() {
        fences.known.borrow_mut().insert(fence.key.clone());
    }
    if let Some(diagram) = in_panel {
        diagram.drawn_as.clone_from(&drawn_as);
    }
    let block = if fences.read.contains_key(code) {
        block
    } else {
        block.relative().child(ask(fence.code.clone(), cx))
    };
    // What is in a box that scrolls by itself moves nothing out of it.
    let laid = if md.picks.is_in_box() {
        &fences.boxed
    } else {
        &fences.laid
    };
    let layout = Rc::new(Cell::new(None));
    laid.borrow_mut().insert(fence, (shown, drawn_as, layout.clone()));
    let block = AnchorElement {
        child: block.into_any_element(),
        layout,
        restore: None,
    };
    Some(block.into_any_element())
}

/// What `make` makes, a text that keeps what is read of it where it is by itself (`notebook_pane.rs`): the text that is
/// held next ([`hold`]) is not moved by the diagrams in it.
pub(super) fn apart<T>(detail: &Detail, make: impl FnOnce() -> T) -> T {
    let laid = &detail.file_viewing.fences.laid;
    let others = laid.take();
    let made = make();
    laid.replace(others);
    made
}

/// The panel is about to draw `blocks`, which `text` of the file at `path` says.
pub(in crate::ui) fn panel_drawn(detail: &Detail, path: &str, text: &str, blocks: &[Block]) {
    let fences = &detail.file_viewing.fences;
    let mut panel = fences.panel.borrow_mut();
    if panel.path != path {
        *panel = PanelText {
            path: path.to_owned(),
            ..PanelText::default()
        };
    }
    panel.drawn = 0;
    if panel.text != text {
        text.clone_into(&mut panel.text);
        panel.written(blocks, &mut fences.sources.borrow_mut());
    }
}

/// The texts of the diagrams in `blocks`, those [`render`] draws, in their order.
fn texts<'a>(blocks: &'a [Block], into: &mut Vec<&'a str>) {
    for block in blocks {
        match block {
            Block::CodeBlock { lang, code, .. } if is_mermaid(lang) && !code.trim().is_empty() => into.push(code),
            Block::Quote(blocks) => texts(blocks, into),
            Block::List(list) => list.items.iter().for_each(|item| texts(&item.blocks, into)),
            _ => {}
        }
    }
}

/// The block `fence` that says `drawing`, as that or as its text (`source`), and what is under it.
fn drawn(
    (detail, cx): Session,
    fence: &Fence,
    source: bool,
    drawing: &Arc<Drawing>,
    text: impl FnOnce() -> AnyElement,
    md: &Md,
    path: &Path,
) -> (AnyElement, Div) {
    let fences = &detail.file_viewing.fences;
    // Nothing is done with the one before it.
    let can_open = fences.read.contains_key(&fence.code);
    let can = [can_open, can_open && !fences.saving];
    let body = if source {
        text()
    } else {
        // One of the panel gives way to the one written in its place; elsewhere, another is of another text.
        let id = if fence.is_in_panel() {
            format!("{}-picture", fence.key)
        } else {
            format!("{}-picture-{:p}", fence.key, Arc::as_ptr(drawing))
        };
        div()
            .relative()
            .min_w_0()
            .p_3()
            .flex()
            .justify_center()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(line())
            .bg(rgb(GROUND))
            .child(Picture {
                id: id.into(),
                drawing: drawing.clone(),
            })
            .child(unseen(&fence.key, &fence.code, md, path))
            .into_any_element()
    };
    (body, tools(fence, source, drawing, can, md, cx))
}

/// What the conversation of `detail` says came of saving a diagram, until that is closed or gives way to something else.
pub(in crate::ui) fn saved(detail: &Detail) -> Option<AnyElement> {
    let saved = detail.file_viewing.fences.said.as_ref()?;
    let is_said = match saved {
        Ok(said) => detail.notice.as_ref() == Some(said),
        Err(why) => detail.error.as_ref() == Some(why),
    };
    is_said.then(|| outcome(saved).into_any_element())
}

/// Whether the keys were in a part of a block of `detail`, of its text or of its diagram, now that what had them is gone:
/// one takes the place of the other.
pub(in crate::ui) fn had_keys(detail: &Detail, window: &Window) -> bool {
    let Some(id) = detail.stops.focused_id(window) else {
        return false;
    };
    // As `Md::code_block` and [`tools`] name them.
    let parts = [
        "copy-",
        "diagram-source-true-",
        "diagram-source-false-",
        "diagram-large-",
        "diagram-save-",
    ];
    let key = (parts.iter().find_map(|part| id.strip_prefix(part))).or_else(|| id.strip_suffix("-code"));
    key.is_some_and(|key| detail.file_viewing.fences.known.borrow().contains(key))
}

/// Keeps what is read of a text where it is as a block above it, or one it is in, is shown another way: drawn before
/// what `within` scrolls, which the blocks of `detail` drawn last are in, for it to be placed there in the same frame.
/// Without that, it is the whole conversation, which is also left at its end as one is read, and gets where it glides to.
/// `name` is that of the text among those of `detail`, and `under` how much of the end of what is seen of it something
/// else is over.
pub(in crate::ui) fn hold(
    detail: &Detail,
    name: &'static str,
    within: Option<&ScrollHandle>,
    under: Pixels,
) -> AnyElement {
    let laid = detail.file_viewing.fences.laid.take();
    let whole = within.is_none();
    let at_end = whole && detail.near_end();
    let glide = whole.then(|| (detail.glide.clone(), detail.jumping.is_some()));
    let scroll = within.unwrap_or(&detail.scroll);
    held(detail, name.into(), laid, (scroll, under), at_end, glide)
}

/// As [`hold`], what is read in a box that scrolls by itself, `key`: drawn right before that, once what is in it is made.
pub(in crate::ui) fn hold_box(detail: &Detail, key: &str, within: &ScrollHandle) -> AnyElement {
    let laid = detail.file_viewing.fences.boxed.take();
    held(detail, key.to_owned().into(), laid, (within, px(0.)), false, None)
}

fn held(
    detail: &Detail,
    name: SharedString,
    laid: HashMap<Fence, Laid>,
    (scroll, under): (&ScrollHandle, Pixels),
    at_end: bool,
    glide: Option<(Rc<Cell<Option<Glide>>>, bool)>,
) -> AnyElement {
    let (scroll, glided) = (scroll.clone(), scroll.clone());
    let gliding = glide.as_ref().map(|(glide, _)| glide.clone());
    let placed = detail.file_viewing.fences.placed.clone();
    canvas(
        move |bounds, window, cx| {
            let time = cx.background_executor().now();
            // What a box is in may be scrolled too, and it goes with that.
            let origin = bounds.top();
            let places: HashMap<Fence, Place> = laid
                .into_iter()
                .filter_map(|(fence, (shown, drawn_as, layout))| {
                    let bounds = window.layout_bounds(layout.get()?);
                    let (top, bottom) = (bounds.top() - origin, bounds.bottom() - origin);
                    let shown = (shown, drawn_as);
                    Some((fence, Place { shown, top, bottom }))
                })
                .collect();
            let mut placed = placed.borrow_mut();
            // What scrolls it may be another, not drawn yet.
            let last = placed.get(&name).filter(|_| !scroll.bounds().is_empty());
            let is_going_on = last.is_some_and(|(origin, last)| {
                let glide = glide.as_ref().map(|(glide, jumping)| (&**glide, *jumping));
                // Where it was drawn last, as they were.
                let view = scroll.bounds();
                let view = (view.top() - *origin, view.bottom() - under - *origin);
                keep_in_place(last, &places, &scroll, view, at_end, glide, time)
            });
            placed.insert(name, (origin, places));
            is_going_on
        },
        move |_, is_going_on, _, cx| {
            // The text placed since may end before where it was put: it is at its end then, which is no reason to stop, as
            // it is that something else scrolled it.
            let at = glided.offset().y;
            if is_going_on
                && let Some(gliding) = gliding
                && let Some(glide) = gliding.get()
                && at == glide.put().clamp(-glided.max_offset().y, px(0.))
            {
                let time = cx.background_executor().now();
                gliding.set(Some(glide.go_on(at, glide.to(), time)));
            }
        },
    )
    .absolute()
    .size_0()
    .into_any_element()
}

/// `view` is from where to where `scroll` showed it, and `glide` what the text glides by at `time`. Whether it goes on to
/// another place.
fn keep_in_place(
    last: &HashMap<Fence, Place>,
    now: &HashMap<Fence, Place>,
    scroll: &ScrollHandle,
    (view_top, view_bottom): (Pixels, Pixels),
    at_end: bool,
    glide: Option<Gliding>,
    time: Instant,
) -> bool {
    let changed: Vec<(&Place, &Place)> = last
        .iter()
        .filter_map(|(fence, last)| Some((last, now.get(fence)?)))
        .filter(|(last, now)| last.shown != now.shown)
        .collect();
    if at_end && changed.iter().any(|(last, _)| last.shown.0 == Shown::Asked) {
        scroll.scroll_to_bottom();
        return false;
    }
    let mut offset = scroll.offset();
    // The lowest one that begins above `y` of the text: what is under it went as far as its end did.
    let above = |y: Pixels| {
        let above = changed.iter().filter(|(last, _)| last.top < y);
        above.max_by_key(|(last, _)| last.bottom)
    };
    if let Some((last, now)) = above(view_top - offset.y) {
        let end = last.bottom + offset.y;
        // Nothing under one that goes on under what is seen is seen: what is above it does not come to be either.
        let end = if end > view_bottom {
            end.min(view_top + (now.bottom - now.top))
        } else {
            end
        };
        offset.y = end - now.bottom;
        scroll.set_offset(offset);
    }
    if !changed.is_empty()
        && let Some((glide, jumping)) = glide
        && let Some(gliding) = glide.get()
    {
        let edge = if jumping { view_top } else { view_bottom };
        let by = above(edge - gliding.to()).map_or(px(0.), |(last, now)| now.bottom - last.bottom);
        glide.set(Some(gliding.go_on(offset.y, gliding.to() - by, time)));
        return true;
    }
    false
}

/// The text a diagram is drawn from, for what is picked across the diagram to have it when it is copied.
fn unseen(key: &str, code: &str, md: &Md, path: &Path) -> Div {
    let drawn = SharedString::from(expand_tabs(code));
    let mark = Mark::new(
        format!("{key}-code-text"),
        drawn.clone(),
        path.inside(key.to_owned(), Kind::Block),
        Copied::code(code),
    );
    div()
        .absolute()
        .size_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(md.piece(mono_text(drawn), mark))
}

/// Has the diagram `code` says read, once it is drawn.
fn ask(code: SharedString, cx: &Context<Root>) -> impl IntoElement + use<> {
    let root = cx.weak_entity();
    let at = trial::Conversation::now();
    canvas(
        move |_, _, cx| {
            cx.defer(move |cx| {
                root.update(cx, |root, cx| at.on(root, |root| root.read_fence(code, cx)))
                    .ok();
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// Under the diagram: how it is shown, and what can be done with it. One it cannot be opened or saved by for now (`can`),
/// as while another is saved, does nothing more and keeps the keys.
fn tools(
    fence: &Fence,
    source: bool,
    drawing: &Arc<Drawing>,
    [can_open, can_save]: [bool; 2],
    md: &Md,
    cx: &Context<Root>,
) -> Div {
    let key = &fence.key;
    let colors = [FOREGROUND(), quiet(), HIGHLIGHT(), line()];
    let toggle = view_toggle(
        &format!("{key}-diagram"),
        "diagram-source",
        source,
        colors,
        |half, source| {
            let fence = fence.clone();
            let id = format!("diagram-source-{source}-{key}");
            pressed(half, id, md, cx, move |root, cx| root.show_fence(&fence, source, cx))
                // Their box cuts what is drawn out of it.
                .inset()
                .into_any_element()
        },
    );
    let on_viewer = md.on_viewer.is_some();
    let button = |name: &'static str, tip: &'static str, mark: &'static str, label: &'static str, enabled: bool| {
        panel_button(SharedString::from(format!("{name}-{key}")), enabled)
            .debug_selector(move || name.into())
            .border_color(line())
            .tooltip(tooltip::said(i18n::text(tip).into(), on_viewer))
            .child(icon(mark, 14., quiet()))
            .child(SharedString::from(i18n::text(label)))
    };
    let large = button(
        "diagram-large",
        "viewer-diagram-large-tip",
        "maximize",
        "viewer-diagram-large",
        can_open,
    );
    let save = button(
        "diagram-save",
        "viewer-diagram-save-tip",
        "download",
        "viewer-diagram-save",
        can_save,
    );
    // The Viewer is over the open conversation, which a subtask's is beside.
    let opens = !trial::Conversation::now().in_panel();
    let (opened, saved, of) = (drawing.clone(), drawing.clone(), fence.clone());
    // The panel over the conversation keeps the mouse from the window's own.
    watch_pointer(div())
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(6.))
        .tw_text_xs()
        .text_color(quiet())
        .child(toggle)
        .children(opens.then(|| {
            pressed(large, format!("diagram-large-{key}"), md, cx, move |root, cx| {
                if can_open {
                    root.open_diagram(opened.clone(), i18n::text(NAME).into(), cx);
                }
            })
            .button_outline()
        }))
        .child(
            pressed(save, format!("diagram-save-{key}"), md, cx, move |root, cx| {
                if can_save {
                    root.save_fence(&of, saved.clone(), cx);
                }
            })
            .button_outline(),
        )
}

/// `button`, which the keys come to as to the others of the text (`id`), doing `f`.
fn pressed(
    button: Hovered<Stateful<Div>>,
    id: String,
    md: &Md,
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> Ringed<Hovered<Stateful<Div>>> {
    md.stop(id)
        .button(button, Some(act(cx, move |root, _, cx| f(root, cx))))
}

impl Root {
    /// Reads the diagram `code` says, unless it was, or as many as may be are being read: it is asked for again as it is
    /// drawn.
    pub(super) fn read_fence(&mut self, code: SharedString, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let fences = &mut detail.file_viewing.fences;
        let is_reading = fences.reading.iter().any(|(text, _)| *text == code);
        if is_reading || fences.reading.len() >= AT_ONCE || fences.read.contains_key(&code) {
            return;
        }
        let of = code.clone();
        let at = trial::Conversation::now();
        let reading = read_apart(code.clone(), cx, move |root: &mut Root, read, cx| {
            at.on(root, |root| root.fence_read(of, read, cx));
        });
        fences.reading.push((code, reading));
    }

    fn fence_read(&mut self, code: SharedString, read: Result<Arc<Drawing>, Why>, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let fences = &mut detail.file_viewing.fences;
        fences.reading.retain(|(text, _)| *text != code);
        fences.read.insert(code, read);
        self.fences_changed(cx);
    }

    fn show_fence(&mut self, fence: &Fence, source: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.file_viewing.fences.show(fence, source);
        self.fences_changed(cx);
    }

    /// The conversation is drawn again by itself only as what `parts.rs` keeps of it changes.
    fn fences_changed(&self, cx: &mut Context<Self>) {
        self.redraw_conversation(cx);
        cx.notify();
    }

    /// Asks where to save the diagram of `fence`, and does.
    fn save_fence(&mut self, fence: &Fence, drawing: Arc<Drawing>, cx: &mut Context<Self>) {
        let detail = self.detail_mut().filter(|detail| !detail.file_viewing.fences.saving);
        let Some(detail) = detail else {
            return;
        };
        detail.file_viewing.fences.saving = true;
        let session = detail.id;
        let in_panel = fence.is_in_panel();
        let at = trial::Conversation::now();
        if !at.in_panel() {
            self.saving_diagram(in_panel, cx);
        }
        self.fences_changed(cx);
        let saving = diagram::save(drawing, &i18n::text(NAME), cx);
        cx.spawn(async move |this, cx| {
            // The conversation of a subtask has nowhere to say it: the open one, which is not at hand until now, does.
            if at.in_panel() {
                this.update(cx, |this, cx| this.saving_diagram(in_panel, cx)).ok();
            }
            let saved = saving.await;
            this.update(cx, |this, cx| {
                at.on(this, |this| {
                    if let Some(detail) = this.detail_mut().filter(|detail| detail.id == session) {
                        detail.file_viewing.fences.saving = false;
                    }
                });
                if let Some(saved) = saved {
                    this.saved_diagram(in_panel, saved, cx);
                }
                this.fences_changed(cx);
            })
            .ok();
        })
        .detach();
    }

    /// A diagram of the file panel (`in_panel`), or of elsewhere, is about to be saved: what came of saving the one
    /// before is said no more.
    pub(super) fn saving_diagram(&mut self, in_panel: bool, cx: &mut Context<Self>) {
        self.dock.update(cx, |dock, cx| {
            dock.files.view.saved = None;
            cx.notify();
        });
        if let Some(detail) = self.detail_mut() {
            if let Some(viewer) = &mut detail.file_viewing.open {
                viewer.saved = None;
            }
            let before = detail.file_viewing.fences.said.take();
            let before = before.map(|said| said.unwrap_or_else(|why| why));
            for said in [&mut detail.error, &mut detail.notice] {
                // What is said of something else stays by the panel, which says what comes of this one.
                if !in_panel || *said == before {
                    *said = None;
                }
            }
        }
        cx.notify();
    }

    /// Says what came of saving a diagram in the one place where it is seen by then, however the diagram is shown, if it
    /// still is: under the Viewer; else under the file of the panel, where that had it or takes the conversation's place;
    /// else by the message box.
    pub(super) fn saved_diagram(&mut self, in_panel: bool, saved: Saved, cx: &mut Context<Self>) {
        let panel = match &self.panel {
            SidePanel::File { path } if in_panel || self.panel_alone() => Some(path.clone()),
            _ => None,
        };
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let viewer = detail.file_viewing.open.as_mut();
        if let Some(path) = panel.filter(|_| viewer.is_none()) {
            self.dock.update(cx, |dock, cx| {
                dock.files.view.saved = Some((path, saved));
                cx.notify();
            });
        } else {
            if let Some(viewer) = viewer {
                viewer.saved = Some(saved.clone());
            }
            detail.file_viewing.fences.said = Some(saved.clone());
            (detail.notice, detail.error) = match saved {
                Ok(said) => (Some(said), None),
                Err(said) => (None, Some(said)),
            };
        }
        cx.notify();
    }
}
