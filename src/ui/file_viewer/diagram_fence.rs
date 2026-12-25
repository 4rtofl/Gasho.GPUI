// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The blocks of code in Mermaid of the conversation, and of a Markdown's file, drawn as the diagrams they say, with
//! the ways to see the text, to see the diagram over the whole window and to save it. One that says none is its text,
//! under why. Each is read once, as it is first drawn, a few at a time, and is its text until then. It is painted while
//! it is near what is seen. None is as high as its text: what is read under one stays where it is as one takes the place
//! of the other ([`hold`]).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::image_view::{Point, Size, fit_scale};
use gasho_gpui::markdown::is_mermaid;
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Context, Div, Element, ElementId, EntityId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, RenderImage, ScrollHandle, SharedString, Stateful, Style, Task,
    Window, canvas, div, img, prelude::*, px, size,
};

use super::super::anim::Hovered;
use super::super::conversation_pick::{Copied, Kind, Mark, Path};
use super::super::detail::{AnchorElement, VisualTurn};
use super::super::dock_panel::panel_button;
use super::super::files_panel::view_toggle;
use super::super::focus_ring::Ringed;
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::markdown_view::{Md, expand_tabs};
use super::super::tab_stops::act;
use super::super::theme::{FOREGROUND, MUTED_FG, RADIUS_XL, SURFACE_RAISED, TwText, border, rgb};
use super::super::tooltip;
use super::super::{Detail, Root, SidePanel};
use super::diagram::{self, Drawing, Reading, Saved, read_apart};
use super::diagram_pane::outcome;
use super::mermaid::GROUND;
use super::views::{View, only_text};

/// What a diagram that is no file is called.
const NAME: &str = "Mermaid の図";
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
    read: HashMap<SharedString, Result<Arc<Drawing>, SharedString>>,
    reading: Vec<(SharedString, Reading)>,
    /// Those shown as their text.
    sources: HashSet<Fence>,
    saving: bool,
    /// What came of saving one in the file panel, which may be all there is to see.
    saved: Option<(Fence, Saved)>,
    /// Those drawn since [`hold`] was last asked for.
    laid: RefCell<HashMap<Fence, Laid>>,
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

/// A block as it is drawn, with what it is laid out as once it is.
type Laid = (Shown, Rc<Cell<Option<LayoutId>>>);

/// Where a block is in what scrolls it, as if that were not scrolled.
struct Place {
    shown: Shown,
    top: Pixels,
    bottom: Pixels,
}

/// A block of code: where it is, and its text. The same text may be in several places.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Fence {
    key: SharedString,
    code: SharedString,
}

#[cfg(all(test, target_os = "linux"))]
impl Fences {
    pub(super) fn is_empty(&self) -> bool {
        self.read.is_empty()
    }

    pub(super) fn is_reading(&self, code: &str) -> bool {
        self.reading.iter().any(|(text, _)| **text == *code)
    }
}

/// A diagram in a text: narrower than it is, the text draws it smaller.
#[derive(IntoElement)]
struct Picture {
    /// The block it is drawn in.
    key: SharedString,
    drawing: Arc<Drawing>,
}

/// What is painted of a [`Picture`], for as long as it is drawn.
#[derive(Default)]
struct Painted {
    /// It is near what is seen: one is not painted before, nor kept after, there being any number of them in a text.
    near: bool,
    image: Option<Arc<RenderImage>>,
    painting: Option<Task<()>>,
}

impl Painted {
    fn new(cx: &mut Context<Self>) -> Self {
        cx.on_release(|this, cx| this.let_go(cx)).detach();
        Self::default()
    }

    fn drawn(&mut self, near: bool, drawing: &Arc<Drawing>, scale: f32, cx: &mut Context<Self>) {
        if near == self.near {
            return;
        }
        self.near = near;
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
                this.image = painted;
                cx.notify();
            })
            .ok();
        }));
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

impl IntoElement for Room {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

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
        let Self { key, drawing } = self;
        let scale = fit_scale(drawing.size, ROOM);
        // One whose text changed, as a file read again, is another.
        let id = SharedString::from(format!("{key}-picture-{:p}", Arc::as_ptr(&drawing)));
        let painted = window.use_keyed_state(id, cx, |_, cx| Painted::new(cx));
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
                    .debug_selector(|| "diagram-painted".into())
                    .absolute()
                    .inset_0()
                    .size_full()
            }))
    }
}

/// The block of code `code` in `lang` as the diagram it says; none where it is drawn as any other.
pub(in crate::ui) fn render(
    key: &str,
    lang: &str,
    code: &str,
    open: Option<bool>,
    md: &Md,
    path: &Path,
) -> Option<AnyElement> {
    // While the agent writes, one whose fence is not closed is not all there.
    let being_written = open == Some(true) && md.visual_turn == VisualTurn::Streaming;
    if !is_mermaid(lang) || being_written || code.trim().is_empty() {
        return None;
    }
    let text = || md.code_block(key, lang, code, path).into_any_element();
    let fences = &md.detail.file_viewing.fences;
    let fence = Fence {
        key: key.to_owned().into(),
        code: code.to_owned().into(),
    };
    let column = || div().min_w_0().flex().flex_col().gap_2();
    let (shown, block) = match fences.read.get(code) {
        None => {
            let asked = div().relative().min_w_0().child(text());
            (Shown::Asked, asked.child(ask(fence.code.clone(), md.cx)))
        }
        Some(Err(why)) => (Shown::Failed, column().child(only_text(why)).child(text())),
        Some(Ok(drawing)) => {
            let source = fences.sources.contains(&fence);
            let (body, tools) = drawn(&fence, source, drawing, text, md, path);
            let shown = if source { Shown::Text } else { Shown::Diagram };
            (shown, column().child(body).child(tools))
        }
    };
    // What is in a box that scrolls by itself moves nothing out of it.
    if md.picks.is_in_box() {
        return Some(block.into_any_element());
    }
    let layout = Rc::new(Cell::new(None));
    fences.laid.borrow_mut().insert(fence, (shown, layout.clone()));
    let block = AnchorElement {
        child: block.into_any_element(),
        layout,
        restore: None,
    };
    Some(block.into_any_element())
}

/// The block `fence` that says `drawing`, as that or as its text (`source`), and what is under it.
fn drawn(
    fence: &Fence,
    source: bool,
    drawing: &Arc<Drawing>,
    text: impl FnOnce() -> AnyElement,
    md: &Md,
    path: &Path,
) -> (AnyElement, Div) {
    let fences = &md.detail.file_viewing.fences;
    let body = if source {
        text()
    } else {
        div()
            .relative()
            .min_w_0()
            .p_3()
            .flex()
            .justify_center()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(rgb(GROUND))
            .child(Picture {
                key: fence.key.clone(),
                drawing: drawing.clone(),
            })
            .child(unseen(&fence.key, &fence.code, md, path))
            .into_any_element()
    };
    let saved = fences.saved.as_ref().filter(|(of, _)| of == fence);
    let saved = saved.map(|(_, saved)| outcome(saved));
    let tools = tools(fence, source, drawing, !fences.saving, md).children(saved);
    (body, tools)
}

/// Keeps what is read of a text where it is as a block above it, or one it is in, is shown another way: drawn before
/// what `scroll` scrolls, which the blocks of `detail` drawn last are in, for it to be placed there in the same frame.
/// One read while the text is scrolled to its end (`at_end`) leaves it there.
pub(in crate::ui) fn hold(detail: &Detail, scroll: &ScrollHandle, at_end: bool) -> AnyElement {
    let laid = detail.file_viewing.fences.laid.take();
    let is_gliding = detail.glide.get().is_some();
    let scroll = scroll.clone();
    canvas(
        move |_, window, _| {
            let places: HashMap<Fence, Place> = laid
                .into_iter()
                .filter_map(|(fence, (shown, layout))| {
                    let bounds = window.layout_bounds(layout.get()?);
                    let (top, bottom) = (bounds.top(), bounds.bottom());
                    Some((fence, Place { shown, top, bottom }))
                })
                .collect();
            window.with_global_id("diagrams".into(), |id, window| {
                window.with_element_state(id, |last: Option<HashMap<Fence, Place>>, _| {
                    if let Some(last) = last {
                        keep_in_place(&last, &places, &scroll, at_end, is_gliding);
                    }
                    ((), places)
                });
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
    .into_any_element()
}

fn keep_in_place(
    last: &HashMap<Fence, Place>,
    now: &HashMap<Fence, Place>,
    scroll: &ScrollHandle,
    at_end: bool,
    is_gliding: bool,
) {
    let changed: Vec<(&Place, &Place)> = last
        .iter()
        .filter_map(|(fence, last)| Some((last, now.get(fence)?)))
        .filter(|(last, now)| last.shown != now.shown)
        .collect();
    if at_end && changed.iter().any(|(last, _)| last.shown == Shown::Asked) {
        scroll.scroll_to_bottom();
        return;
    }
    if is_gliding {
        return;
    }
    let (view, mut offset) = (scroll.bounds(), scroll.offset());
    // The lowest one that begins above what is seen: what is under it is where it was if its end is.
    let above = changed
        .into_iter()
        .filter(|(last, _)| last.top + offset.y < view.top())
        .max_by_key(|(last, _)| last.bottom);
    if let Some((last, now)) = above {
        // Of one that went on under what is seen, its end is seen instead.
        offset.y = (last.bottom + offset.y).min(view.bottom()) - now.bottom;
        scroll.set_offset(offset);
    }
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
    let root = cx.entity().downgrade();
    canvas(
        move |_, _, cx| {
            cx.defer(move |cx| {
                root.update(cx, |root, cx| root.read_fence(code, cx)).ok();
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// Under the diagram: how it is shown, and what can be done with it. One waiting for where another is saved
/// (`can_save`) does nothing more and keeps the keys.
fn tools(fence: &Fence, source: bool, drawing: &Arc<Drawing>, can_save: bool, md: &Md) -> Div {
    let key = &fence.key;
    let inks = [FOREGROUND(), MUTED_FG(), SURFACE_RAISED()];
    let toggle = view_toggle(
        &format!("{key}-diagram"),
        "diagram-source",
        source,
        inks,
        |half, source| {
            let fence = fence.clone();
            let id = format!("diagram-source-{source}-{key}");
            pressed(half, id, md, move |root, cx| root.show_fence(&fence, source, cx))
                // Their box cuts what is drawn out of it.
                .inset()
                .into_any_element()
        },
    );
    let on_viewer = md.on_viewer.is_some();
    let button = |name: &'static str, tip: &'static str, mark: &'static str, label: &'static str, enabled: bool| {
        panel_button(SharedString::from(format!("{name}-{key}")), enabled)
            .debug_selector(move || name.into())
            .tooltip(tooltip::said(tip.into(), on_viewer))
            .child(icon(mark, 14., MUTED_FG()))
            .child(label)
    };
    let large = button("diagram-large", "ウィンドウ全体で見る", "maximize", "大きく見る", true);
    let save = button(
        "diagram-save",
        "図を PNG の画像で、この端末に保存する",
        "download",
        "画像で保存",
        can_save,
    );
    let (opened, saved, of) = (drawing.clone(), drawing.clone(), fence.clone());
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(6.))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(toggle)
        .child(
            pressed(large, format!("diagram-large-{key}"), md, move |root, cx| {
                root.open_diagram(opened.clone(), NAME.into(), cx);
            })
            .button_outline(),
        )
        .child(
            pressed(save, format!("diagram-save-{key}"), md, move |root, cx| {
                root.save_fence(of.clone(), saved.clone(), on_viewer, cx);
            })
            .button_outline(),
        )
}

/// `button`, which the keys come to as to the others of the text (`id`), doing `f`.
fn pressed(
    button: Hovered<Stateful<Div>>,
    id: String,
    md: &Md,
    f: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> Ringed<Hovered<Stateful<Div>>> {
    md.stop(id)
        .button(button, Some(act(md.cx, move |root, _, cx| f(root, cx))))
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
        let reading = read_apart(code.clone(), cx, move |root, read, cx| root.fence_read(of, read, cx));
        fences.reading.push((code, reading));
    }

    fn fence_read(&mut self, code: SharedString, read: Result<Arc<Drawing>, SharedString>, cx: &mut Context<Self>) {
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
        let sources = &mut detail.file_viewing.fences.sources;
        if source {
            sources.insert(fence.clone());
        } else {
            sources.remove(fence);
        }
        self.fences_changed(cx);
    }

    /// The conversation is drawn again by itself only as what `parts.rs` keeps of it changes.
    fn fences_changed(&self, cx: &mut Context<Self>) {
        self.parts.conversation.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    /// Asks where to save the diagram of `fence`, and does. What came of it is said by it in the file panel, under the
    /// Viewer where it is there (`on_viewer`), and by the message box of the conversation, or once those are closed or
    /// show the text it is in as it is written.
    fn save_fence(&mut self, fence: Fence, drawing: Arc<Drawing>, on_viewer: bool, cx: &mut Context<Self>) {
        let panel = match &self.panel {
            SidePanel::File { path } if fence.key.starts_with(IN_PANEL) => Some(path.clone()),
            _ => None,
        };
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if detail.file_viewing.fences.saving {
            return;
        }
        detail.file_viewing.fences.saving = true;
        detail.file_viewing.fences.saved = None;
        detail.error = None;
        detail.notice = None;
        if let Some(viewer) = detail.file_viewing.open.as_mut().filter(|_| on_viewer) {
            viewer.pressed = true;
        }
        let session = detail.id;
        self.fences_changed(cx);
        let saving = diagram::save(drawing, NAME, cx);
        cx.spawn(async move |this, cx| {
            let saved = saving.await;
            this.update(cx, |this, cx| {
                let in_panel = matches!(&this.panel, SidePanel::File { path } if Some(path) == panel.as_ref());
                let Some(detail) = this.detail_mut().filter(|detail| detail.id == session) else {
                    return;
                };
                detail.file_viewing.fences.saving = false;
                if let Some(saved) = saved {
                    if in_panel {
                        detail.file_viewing.fences.saved = Some((fence, saved.clone()));
                    }
                    if !in_panel || !this.panel_draws_text() {
                        this.say_diagram_saved(session, saved, cx);
                    }
                }
                this.fences_changed(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Has what came of saving the diagram `pane` shows said in its place, unless that is seen and says it.
    pub(super) fn diagram_saved(&mut self, pane: EntityId, session: u64, saved: Saved, cx: &mut Context<Self>) {
        let shows = |view: Option<&View>| view.is_some_and(|view| view.is(pane));
        if shows(self.files.view.view()) && self.panel_draws_text() {
            return;
        }
        let source = self.files.source;
        let viewer = self.detail_mut().and_then(|detail| detail.file_viewing.open.as_mut());
        if let Some(viewer) = viewer {
            if shows(viewer.stage.view(viewer.source.unwrap_or(source))) {
                return;
            }
            // Shown as its text there.
            viewer.pressed |= shows(viewer.stage.view(false));
        }
        self.say_diagram_saved(session, saved, cx);
    }

    /// Has the conversation of `session` say what came of saving a diagram, if it is still open.
    pub(super) fn say_diagram_saved(&mut self, session: u64, saved: Saved, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut().filter(|detail| detail.id == session) else {
            return;
        };
        (detail.notice, detail.error) = match saved {
            Ok(said) => (Some(said), None),
            Err(said) => (None, Some(said)),
        };
        cx.notify();
    }
}
