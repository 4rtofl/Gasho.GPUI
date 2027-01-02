// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A book in the Viewer (`epub.rs`): its title, its table of contents beside the chapter picked in it, and under them
//! the ways to the chapters around it and the size of its text. A chapter is read as it is gone to, by a process of its
//! own as the first one was with the file.

mod column;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::mem;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::config::CHAT_TEXT_MIN;
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::i18n;
use gasho_gpui::markdown::{Block, Inline};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Entity, FocusHandle, FontWeight, ImageFormat, KeyDownEvent, Keystroke,
    Modifiers, MouseButton, MouseDownEvent, Pixels, RenderImage, ScrollHandle, SharedString, SvgRenderer, Task, Window,
    canvas, div, img, point, prelude::*, px,
};

use super::super::anim::HoverColorsExt;
use super::super::conversation_pick::TextPicks;
use super::super::detail::{book_body_on_viewer, chat_scale};
use super::super::dock_panel::panel_button;
use super::super::focus_ring::focus_visible;
use super::super::lazy_rows::lazy_rows;
use super::super::markdown_view::line;
use super::super::scrollbar::ScrollbarsExt;
use super::super::tab_stops::act;
use super::super::theme::{
    FOREGROUND, HIGHLIGHT, MUTED_FG, MUTED_ON_GRAY, TwText, border, row_hover_bg, selected_bg, selected_fg,
};
use super::super::touch::ScrollsDown as _;
use super::super::{Detail, Root, icons::icon, tooltip};
use super::epub::{Book, Chapter, Part, TocEntry};
use super::formats::{Contents, Format};
use super::reader;
use super::text::scroll_by_keystroke;
use super::{FileViewer, NOT_SHOWN, Stage, WIDE};
#[cfg(all(test, target_os = "linux"))]
pub(super) use column::MADE;
use column::{Extent, Focus, Focused, Heights, Wanted, column};

/// The id of what is said of a chapter with nothing in it.
const EMPTY: &str = "viewer-book-empty-chapter";
/// The widest the text is, so that its lines can be read.
const TEXT_WIDTH: f32 = 720.;
/// The room on each side of it (`px_5`).
const SIDE: f32 = 20.;
/// The largest size of the text, further than a conversation's goes: also from there, a book's can be made larger.
const LARGEST_TEXT: u16 = 28;
/// How wide a picture is at least, unless it is smaller itself: one much higher than wide, or a page of a comic, would be
/// too small to be read as low as the box is.
const PICTURE_WIDTH: f32 = 480.;
const CONTENTS_WIDTH: f32 = 240.;
/// How high an entry of the table of contents is.
const ENTRY: f32 = 32.;
/// The entries deeper than this are drawn as deep as this.
const MAX_DEPTH: usize = 5;
/// What the id of an entry's stop begins with, before its number.
const ENTRY_STOP: &str = "book-entry-";
/// What the ids of the text of a chapter begin with, those of its links and its code among them.
const TEXT: &str = "file-viewer-book-";

pub(super) struct BookPane {
    format: &'static Format,
    /// The file, to read its other chapters from.
    bytes: Arc<Vec<u8>>,
    title: SharedString,
    toc: Vec<TocEntry>,
    chapters: usize,
    /// The chapter shown.
    at: usize,
    /// The entry of the table of contents it was picked by.
    picked: Option<usize>,
    chapter: Shown,
    /// The size of the text, which starts as the conversation's.
    text_size: u16,
    toc_scroll: ScrollHandle,
    /// The entry that had the focus of the Viewer last: a palette over it gives the focus back as it closes.
    focused_entry: Cell<Option<usize>>,
    /// In a narrow window, the table of contents is shown in place of the chapter.
    toc_open: bool,
    /// What is picked of the text, to be copied.
    picks: TextPicks,
    /// It is copied as the chapter is drawn next: with all of its parts laid out, which are not otherwise.
    copying: Cell<bool>,
    /// All of the chapter's text is picked as it is drawn next, with the first and the last of it laid out.
    picking_all: Cell<bool>,
    /// Takes the keys once the text is pressed.
    focus: FocusHandle,
}

enum Shown {
    Reading(Reading),
    Read(ChapterPane),
    /// Why there is nothing to read.
    Said(SharedString),
}

/// What reads a chapter, which stops as this is dropped.
struct Reading {
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Reading {
    /// Has `read` read a chapter off the window's thread, which is then shown from its place `anchor`.
    fn start(
        anchor: Option<String>,
        read: impl FnOnce(&AtomicBool) -> Result<Chapter, String> + Send + 'static,
        cx: &mut Context<Root>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let (stopped, svg) = (stop.clone(), cx.svg_renderer());
        let read =
            (cx.background_executor()).spawn(async move { read(&stopped).map(|chapter| Decoded::of(chapter, &svg)) });
        let reading = stop.clone();
        let task = cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                this.viewed_chapter_read(&reading, read, anchor.as_deref(), cx)
            })
            .ok();
        });
        Self { stop, _task: task }
    }
}

/// A picture as it is drawn, and the size it has in the book.
struct Picture {
    image: Arc<RenderImage>,
    width: f32,
    height: f32,
}

/// The pictures of a chapter, by their numbers; none for one that cannot be drawn. As an entity, they are let go of
/// where the app is at hand to free what the windows keep of them.
struct Pictures(Vec<Option<Picture>>);

/// A chapter with its pictures decoded, how much there is of each of its parts, and which have controls.
struct Decoded {
    chapter: Chapter,
    pictures: Pictures,
    extents: Vec<Extent>,
    controls: Vec<usize>,
}

impl Decoded {
    fn of(mut chapter: Chapter, svg: &SvgRenderer) -> Self {
        let pictures: Vec<Option<Picture>> = (mem::take(&mut chapter.images).into_iter())
            .map(|image| {
                let format = if image.jpeg {
                    ImageFormat::Jpeg
                } else {
                    ImageFormat::Png
                };
                let bytes = decode_base64(&image.data)?;
                Some(Picture {
                    image: (gpui::Image::from_bytes(format, bytes).to_image_data(svg.clone())).ok()?,
                    width: image.width.max(1) as f32,
                    height: image.height.max(1) as f32,
                })
            })
            .collect();
        let line = Extent::of(&Block::Paragraph(Vec::new()));
        let extents = (chapter.parts.iter())
            .map(|part| match part {
                Part::Text(block) | Part::Rest(block) => Extent::of(block),
                Part::Picture { image, .. } => match image.and_then(|image| pictures.get(image)?.as_ref()) {
                    Some(picture) => Extent::Picture {
                        width: picture.width,
                        height: picture.height,
                    },
                    None => line,
                },
            })
            .chain(chapter.note.is_some().then_some(line))
            .collect();
        let controls = (chapter.parts.iter().enumerate())
            .filter(|(_, part)| matches!(part, Part::Text(block) | Part::Rest(block) if has_controls(block)))
            .map(|(i, _)| i)
            .collect();
        Self {
            chapter,
            pictures: Pictures(pictures),
            extents,
            controls,
        }
    }
}

/// Whether Tab comes to something in `block`: a link, or a code, which has a button.
fn has_controls(block: &Block) -> bool {
    match block {
        Block::Paragraph(spans) | Block::Heading { spans, .. } => has_link(spans),
        Block::CodeBlock { .. } => true,
        Block::List(list) => list.items.iter().flat_map(|item| &item.blocks).any(has_controls),
        Block::Quote(blocks) => blocks.iter().any(has_controls),
        Block::Table(table) => std::iter::once(&table.head)
            .chain(&table.rows)
            .flatten()
            .any(|cell| has_link(cell)),
        Block::Rule | Block::Html(_) => false,
    }
}

fn has_link(spans: &[Inline]) -> bool {
    spans.iter().any(|span| match span {
        Inline::Link { .. } => true,
        Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) => has_link(spans),
        Inline::Text(_) | Inline::Code(_) | Inline::Break | Inline::Image { .. } => false,
    })
}

/// A chapter that was read.
struct ChapterPane {
    chapter: Chapter,
    pictures: Entity<Pictures>,
    /// How high its parts are, and its note after them.
    heights: Rc<RefCell<Heights>>,
    /// Which parts have controls Tab comes to, in their order.
    controls: Rc<[usize]>,
    scroll: ScrollHandle,
}

impl ChapterPane {
    fn new(read: Decoded, cx: &mut Context<Root>) -> Self {
        let pictures = cx.new(|cx| {
            cx.on_release(|pictures: &mut Pictures, cx: &mut App| {
                for picture in pictures.0.drain(..).flatten() {
                    cx.defer(move |cx| cx.drop_image(picture.image, None));
                }
            })
            .detach();
            read.pictures
        });
        Self {
            chapter: read.chapter,
            pictures,
            heights: Rc::new(RefCell::new(Heights::new(read.extents))),
            controls: read.controls.into(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Goes to the place `anchor`, or to the top. One that is not in what was read of the chapter is after it.
    fn go_to(&self, anchor: Option<&str>) {
        let (parts, anchors) = (&self.chapter.parts, &self.chapter.anchors);
        let part = anchor.and_then(|anchor| {
            let place = anchors.iter().find(|(name, _)| name == anchor);
            (place.map(|(_, part)| *part)).or_else(|| self.chapter.note.as_ref().map(|_| parts.len()))
        });
        self.heights.borrow_mut().go_to(part.unwrap_or(0));
    }

    /// The first and the last part with a text.
    fn ends(&self) -> Option<(usize, usize)> {
        let is_text = |part: &Part| match part {
            Part::Text(block) | Part::Rest(block) => Extent::of(block).has_text(),
            Part::Picture { .. } => false,
        };
        let parts = &self.chapter.parts;
        Some((parts.iter().position(is_text)?, parts.iter().rposition(is_text)?))
    }
}

/// The part whose text has the key `key`, among those of a chapter whose keys begin with `chapter` ([`BookPane::key`]).
fn part_of(key: &str, chapter: &str) -> Option<usize> {
    let part = key.strip_prefix(chapter)?.strip_prefix('-')?;
    part.split('-').next()?.parse().ok()
}

/// The part of the chapter `chapter` that the control `id` of the Viewer is in.
fn part_with(id: &str, chapter: &str) -> Option<usize> {
    part_of(id.strip_prefix("copy-").unwrap_or(id), chapter)
}

/// The room over and under a part, as a conversation's Markdown has it (`markdown_view.rs`).
fn margins(part: &Part) -> (f32, f32) {
    match part {
        Part::Text(Block::Heading { level: 1 | 2, .. }) => (20., 8.),
        Part::Text(Block::Heading { level: 3, .. }) => (16., 6.),
        Part::Text(Block::Heading { .. }) => (12., 4.),
        Part::Text(Block::CodeBlock { .. } | Block::Rule) => (16., 16.),
        Part::Text(Block::Table(_)) | Part::Picture { .. } => (12., 12.),
        Part::Text(_) | Part::Rest(_) => (8., 8.),
    }
}

/// How wide a picture of `width` and `height` is at most in a window `window` high, its text `scale` times as large as a
/// conversation's: no wider than it is, as high as most of the box the Viewer has, and wide enough to be read.
fn picture_width(width: f32, height: f32, scale: f32, window: f32) -> f32 {
    (window * 0.55 * width / height).max(PICTURE_WIDTH * scale).min(width)
}

impl BookPane {
    /// The book `bytes`, read by `format` with its first chapter into `book`.
    pub(super) fn new(
        format: &'static Format,
        bytes: Arc<Vec<u8>>,
        book: Book,
        text_size: u16,
        cx: &mut Context<Root>,
    ) -> Self {
        let first = book.chapter;
        Self {
            format,
            bytes,
            title: book.title.into(),
            toc: book.toc,
            chapters: book.chapters,
            at: 0,
            picked: None,
            chapter: Shown::Reading(Reading::start(None, move |_| Ok(first), cx)),
            text_size,
            toc_scroll: ScrollHandle::new(),
            focused_entry: Cell::new(None),
            toc_open: false,
            picks: TextPicks::default(),
            copying: Cell::new(false),
            picking_all: Cell::new(false),
            focus: cx.focus_handle(),
        }
    }

    /// Whether the text pressed has the keys.
    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// The entry of the table of contents the chapter shown is under.
    fn current(&self) -> Option<usize> {
        let of = |entry: &TocEntry| entry.chapter == self.at;
        self.picked
            .or_else(|| self.toc.iter().position(of))
            .or_else(|| self.toc.iter().rposition(|entry| entry.chapter < self.at))
    }

    /// Scrolls the table of contents to the entry of the chapter shown, unless it is in view.
    fn reveal_current(&self) {
        let Some(entry) = self.current() else {
            return;
        };
        let top = px(ENTRY) * entry as f32;
        let view = self.toc_scroll.bounds().size.height;
        let scrolled = (-self.toc_scroll.offset().y).max(top + px(ENTRY) - view).min(top);
        self.toc_scroll.set_offset(point(px(0.), -scrolled));
    }

    /// The parts of the chapter that what is picked goes by.
    fn held_parts(&self) -> BTreeSet<usize> {
        let chapter = self.key();
        (self.picks.held().iter())
            .filter_map(|key| part_of(key, &chapter))
            .collect()
    }

    /// What the keys of the chapter's text begin with, before the number of the part.
    fn key(&self) -> String {
        format!("{TEXT}{}", self.at)
    }

    /// `wide`: there is room for the table of contents beside the chapter.
    pub(super) fn render(&self, wide: bool, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
        self.picks.forget_drawn();
        let selector = format!("file-viewer-book-title {}", self.title);
        let title = (!self.title.is_empty()).then(|| {
            div()
                .id("file-viewer-book-title")
                .debug_selector(move || selector)
                .tooltip(tooltip::text_on_viewer(self.title.clone()))
                .flex_none()
                .px_4()
                .py_2()
                .border_b_1()
                .border_color(border())
                .truncate()
                .tw_text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(self.title.clone())
        });
        let shown = if wide {
            div()
                .flex()
                .child(
                    div()
                        .flex_none()
                        .w(px(CONTENTS_WIDTH))
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .border_r_1()
                        .border_color(border())
                        .child(self.render_contents(cx)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(self.render_chapter(cx)),
                )
        } else {
            div().flex().flex_col().child(if self.toc_open {
                self.render_contents(cx)
            } else {
                self.render_chapter(cx)
            })
        };
        // Nor later, when what is picked was not drawn.
        self.copying.set(false);
        self.picking_all.set(false);
        let has_text = matches!(self.chapter, Shown::Read(_)) && (wide || !self.toc_open);
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            // A chapter whose text was pressed may go, and the keys of what is not drawn go nowhere.
            .when(!has_text, |b| b.track_focus(&self.focus))
            .children(title)
            .child(shown.flex_1().min_h_0())
            .child(self.render_ways(wide, detail, cx))
    }

    fn render_contents(&self, cx: &Context<Root>) -> AnyElement {
        let view = cx.entity();
        div()
            .id("file-viewer-book-toc")
            .flex_1()
            .min_h_0()
            .scroll_down()
            .restrict_scroll_to_axis()
            .track_scroll(&self.toc_scroll)
            .child(
                lazy_rows(
                    self.toc.len(),
                    cx.processor(|root: &mut Root, rows: Range<usize>, _, cx| {
                        let Some((detail, pane)) = root.shown_book() else {
                            return Vec::new();
                        };
                        pane.entries(rows, detail, cx)
                    }),
                )
                .focused_from(move |window, cx| {
                    let (detail, pane) = view.read(cx).shown_book()?;
                    let stop = detail.viewer_stops.focused_id(window);
                    if stop.is_some() || pane.is_focused(window) {
                        let entry = stop.and_then(|stop| stop.strip_prefix(ENTRY_STOP)?.parse().ok());
                        pane.focused_entry.set(entry);
                    }
                    pane.focused_entry.get()
                }),
            )
            .scrollbars()
            .handle(&self.toc_scroll)
            .into_any_element()
    }

    /// The entries `rows` of the table of contents.
    fn entries(&self, rows: Range<usize>, detail: &Detail, cx: &Context<Root>) -> Vec<AnyElement> {
        let current = self.current();
        rows.filter_map(|i| {
            let entry = self.toc.get(i)?;
            let (label, chapter) = (entry_name(entry), entry.chapter);
            let selector = format!("file-viewer-book-entry {label}");
            let is_current = current == Some(i);
            let row = div()
                .id(("file-viewer-book-entry", i))
                .debug_selector(move || selector)
                .tooltip(tooltip::text_on_viewer(label.clone()))
                .w_full()
                .h(px(ENTRY))
                .pl(px(16. + 14. * entry.depth.min(MAX_DEPTH) as f32))
                .pr_3()
                .flex()
                .items_center()
                .cursor_pointer()
                .tw_text_sm()
                .text_color(if is_current {
                    selected_fg(FOREGROUND())
                } else {
                    MUTED_ON_GRAY()
                })
                .when(is_current, |b| {
                    b.bg(selected_bg(HIGHLIGHT())).font_weight(FontWeight::MEDIUM)
                })
                .child(div().min_w_0().truncate().child(label))
                .hover_now(|b| if is_current { b } else { b.bg(row_hover_bg(HIGHLIGHT())) });
            let press = act(cx, move |this, _, cx| this.show_viewed_chapter(chapter, Some(i), cx));
            Some(
                (detail.viewer_stops)
                    .stop_in(format!("{ENTRY_STOP}{i}"), &self.toc_scroll, cx)
                    .button(row, Some(press))
                    .inset()
                    .into_any_element(),
            )
        })
        .collect()
    }

    fn render_chapter(&self, cx: &Context<Root>) -> AnyElement {
        let said = match &self.chapter {
            Shown::Read(chapter) => return self.render_text(chapter, cx),
            Shown::Said(said) => said.clone(),
            Shown::Reading(_) => i18n::text("viewer-loading").into(),
        };
        let selector = format!("file-viewer-book-said {said}");
        div()
            .debug_selector(move || selector)
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .px_6()
            .text_center()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(said)
            .into_any_element()
    }

    fn render_text(&self, chapter: &ChapterPane, cx: &Context<Root>) -> AnyElement {
        let make = cx.processor(|root: &mut Root, wanted: Wanted, window, cx| {
            root.viewed_chapter_part(wanted, window.viewport_size().height, cx)
                .unwrap_or_else(|| div().into_any_element())
        });
        let (copying, picking_all) = (self.copying.take(), self.picking_all.take());
        let mut kept = self.held_parts();
        if picking_all && let Some((first, last)) = chapter.ends() {
            kept.extend([first, last]);
        }
        if copying && let (Some(first), Some(last)) = (kept.first().copied(), kept.last().copied()) {
            kept.extend(first..last);
        }
        let (view, key) = (cx.entity(), self.key());
        let focused = move |window: &Window, cx: &App| {
            let Some((detail, pane)) = view.read(cx).shown_book() else {
                return Focus::Away;
            };
            let stops = &detail.viewer_stops;
            let Some((id, stop)) = stops.focused_id(window).zip(stops.focused_stop(window)) else {
                return if pane.is_focused(window) {
                    Focus::Text
                } else {
                    Focus::Away
                };
            };
            match part_with(&id, &key) {
                Some(part) => {
                    let by_key = focus_visible(&stop.focus, window, cx);
                    Focus::Control(Focused { part, id, stop, by_key })
                }
                None => Focus::Beside,
            }
        };
        let parts = column(
            chapter.heights.clone(),
            &chapter.scroll,
            chat_scale(self.text_size),
            make,
        )
        .keeps(kept)
        .focused_from(chapter.controls.clone(), focused);
        let pick_all = picking_all.then(|| {
            let picks = self.picks.clone();
            canvas(move |_, _, _| picks.all(), |_, (), _, _| {}).absolute()
        });
        let copy = copying.then(|| {
            let (picks, key) = (self.picks.clone(), self.key());
            let lines: BTreeSet<usize> = (chapter.chapter.parts.iter().enumerate())
                .filter(|(_, part)| matches!(part, Part::Rest(Block::Paragraph(_))))
                .map(|(i, _)| i)
                .collect();
            let copy = move |_, _: &mut Window, cx: &mut App| {
                let is_line = |piece: &str| part_of(piece, &key).is_some_and(|part| lines.contains(&part));
                if let Some(text) = picks.text_with_lines(is_line) {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            };
            canvas(copy, |_, (), _, _| {}).absolute()
        });
        div()
            .flex_1()
            .min_h_0()
            .relative()
            .flex()
            .flex_col()
            // It has the keys once it is pressed, but for its links and codes, which take them: Tab goes on from there.
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let Keystroke { key, modifiers, .. } = &event.keystroke;
                if key == "tab" && (!modifiers.modified() || *modifiers == Modifiers::shift()) {
                    this.tab_from_viewed_text(modifiers.shift, window, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.let_go_of_text(cx);
                    if let Some(pane) = this.viewed_book() {
                        pane.picks
                            .press(event.position, event.modifiers.shift, event.click_count);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                if event.button == MouseButton::Left && this.viewed_book().is_some_and(|pane| pane.picks.clear()) {
                    cx.notify();
                }
            }))
            .child(
                div()
                    .id("file-viewer-book-text")
                    .flex_1()
                    .min_h_0()
                    .scroll_down()
                    // A table that is swept sideways does not take the text along.
                    .restrict_scroll_to_axis()
                    .track_scroll(&chapter.scroll)
                    .child(parts)
                    .scrollbars()
                    .handle(&chapter.scroll),
            )
            .child(self.picks.over(chapter.scroll.clone()))
            .children(pick_all)
            .children(copy)
            .into_any_element()
    }

    /// Under the chapter: the ways to the others, where it is among them, and the size of its text. A button that leads
    /// nowhere from here does nothing, and keeps the keys.
    fn render_ways(&self, wide: bool, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
        let place = format!("{} / {}", self.at + 1, self.chapters);
        let selector = format!("file-viewer-book-place {place}");
        let stop = |id: &'static str| detail.viewer_stops.stop(id, cx);
        let contents = (!wide).then(|| {
            let button = panel_button("file-viewer-book-contents", true)
                .debug_selector(|| "file-viewer-book-contents".into())
                .child(icon("list", 14., MUTED_FG()))
                .child(SharedString::from(if self.toc_open {
                    i18n::text("viewer-book-text")
                } else {
                    i18n::text("viewer-book-contents")
                }));
            let press = act(cx, |this, _, cx| {
                if let Some(pane) = this.viewed_book() {
                    pane.toc_open = !pane.toc_open;
                    cx.notify();
                }
            });
            stop("book-contents").button(button, Some(press)).button_outline()
        });
        let way = |id: &'static str, label: SharedString, to: Option<usize>| {
            panel_button(id, to.is_some())
                .debug_selector(move || id.into())
                .when(!wide, |b| b.tooltip(tooltip::text_on_viewer(label)))
        };
        let go = |to: Option<usize>| {
            act(cx, move |this, _, cx| {
                if let Some(to) = to {
                    this.show_viewed_chapter(to, None, cx);
                }
            })
        };
        let to = self.at.checked_sub(1);
        let label = SharedString::from(i18n::text("viewer-book-previous"));
        let button = way("file-viewer-book-previous", label.clone(), to)
            .child(icon("chevron-left", 14., MUTED_FG()))
            .when(wide, |b| b.child(label));
        let previous = stop("book-previous").button(button, Some(go(to))).button_outline();
        let to = Some(self.at + 1).filter(|next| *next < self.chapters);
        let label = SharedString::from(i18n::text("viewer-book-next"));
        let button = way("file-viewer-book-next", label.clone(), to)
            .when(wide, |b| b.child(label))
            .child(icon("chevron-right", 14., MUTED_FG()));
        let next = stop("book-next").button(button, Some(go(to))).button_outline();
        let size = |id: &'static str, label: Cow<'static, str>, glyph: f32, to: Option<u16>| {
            panel_button(id, to.is_some())
                .debug_selector(move || id.into())
                .tooltip(tooltip::text_on_viewer(label))
                .child(
                    div()
                        .text_size(px(glyph))
                        .line_height(px(16.))
                        .font_weight(FontWeight::MEDIUM)
                        .child("A"),
                )
        };
        let set = |to: Option<u16>| {
            act(cx, move |this, _, cx| {
                if let (Some(to), Some(pane)) = (to, this.viewed_book()) {
                    pane.text_size = to;
                    cx.notify();
                }
            })
        };
        let to = Some(self.text_size - 1).filter(|size| *size >= CHAT_TEXT_MIN);
        let button = size("file-viewer-book-smaller", i18n::text("viewer-book-smaller"), 11., to);
        let smaller = stop("book-smaller").button(button, Some(set(to))).button_outline();
        let to = Some(self.text_size + 1).filter(|size| *size <= LARGEST_TEXT);
        let button = size("file-viewer-book-larger", i18n::text("viewer-book-larger"), 15., to);
        let larger = stop("book-larger").button(button, Some(set(to))).button_outline();
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.))
            .px_3()
            .py_2()
            .border_t_1()
            .border_color(border())
            .tw_text_xs()
            .children(contents)
            .child(previous)
            .child(
                div()
                    .debug_selector(move || selector)
                    .px_1()
                    .tabular_nums()
                    .text_color(MUTED_FG())
                    .child(place),
            )
            .child(next)
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(smaller)
                    .child(larger),
            )
    }
}

/// What `entry` of a table of contents is called.
fn entry_name(entry: &TocEntry) -> SharedString {
    if entry.label.is_empty() {
        i18n::text_with("viewer-book-chapter", [("number", i18n::plain(entry.chapter + 1))]).into()
    } else {
        SharedString::from(&entry.label)
    }
}

/// `picture` as wide as there is room for, up to [`picture_width`].
fn render_picture(picture: &Picture, selector: String, scale: f32, window: Pixels) -> AnyElement {
    let widest = picture_width(picture.width, picture.height, scale, window.into());
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .debug_selector(move || selector)
                .w_full()
                .max_w(px(widest))
                .aspect_ratio(picture.width / picture.height)
                .child(img(picture.image.clone()).size_full()),
        )
        .into_any_element()
}

fn render_no_picture(alt: &str) -> AnyElement {
    let said = if alt.is_empty() {
        i18n::text("viewer-book-no-picture")
    } else {
        i18n::text_with("viewer-book-no-picture-named", [("name", alt.into())]).into()
    };
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(icon("image-off", 14., MUTED_FG()))
        .child(div().min_w_0().child(SharedString::from(said)))
        .into_any_element()
}

impl Root {
    fn viewed_book(&mut self) -> Option<&mut BookPane> {
        match &mut self.detail_mut()?.file_viewing.open.as_mut()?.stage {
            Stage::Book(pane) => Some(pane.as_mut()),
            _ => None,
        }
    }

    /// The session with the book open in the Viewer, and the book.
    fn shown_book(&self) -> Option<(&Detail, &BookPane)> {
        let detail = self.detail_ref()?;
        match &detail.file_viewing.open {
            Some(FileViewer {
                stage: Stage::Book(pane),
                ..
            }) => Some((detail, pane)),
            _ => None,
        }
    }

    /// The part `wanted` of the chapter shown, or what is said under them, in a window `window` high.
    fn viewed_chapter_part(&self, wanted: Wanted, window: Pixels, cx: &Context<Self>) -> Option<AnyElement> {
        let Wanted { part: item, apart } = wanted;
        let (detail, pane) = self.shown_book()?;
        let Shown::Read(ChapterPane {
            chapter,
            pictures,
            scroll,
            ..
        }) = &pane.chapter
        else {
            return None;
        };
        let (parts, at) = (&chapter.parts, pane.at);
        let scale = chat_scale(pane.text_size);
        let nowhere = TextPicks::default();
        let drawn = match parts.get(item) {
            Some(Part::Text(block) | Part::Rest(block)) => book_body_on_viewer(
                &format!("{}-{item}", pane.key()),
                std::slice::from_ref(block),
                detail,
                scale,
                // Nothing is picked up to a part that is not the next one.
                if apart { &nowhere } else { &pane.picks },
                scroll,
                cx,
            ),
            Some(Part::Picture { alt, image }) => {
                match image.and_then(|image| pictures.read(cx).0.get(image)?.as_ref()) {
                    Some(picture) => {
                        let selector = format!("file-viewer-book-picture {at} {item}");
                        render_picture(picture, selector, scale, window)
                    }
                    None => render_no_picture(alt),
                }
            }
            None => div()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .children(chapter.note.as_deref().map(|note| SharedString::from(i18n::text(note))))
                .into_any_element(),
        };
        let (above, _) = parts.get(item).map_or((16., 0.), margins);
        let before = item.checked_sub(1).and_then(|before| parts.get(before));
        let above = match (parts.get(item), before) {
            // As far as an item is from the one before it, or a line from a line.
            (Some(Part::Rest(Block::List(_))), _) => 4.,
            (Some(Part::Rest(Block::Paragraph(_) | Block::Quote(_))), _) => 0.,
            (_, Some(before)) => margins(before).1.max(above),
            (_, None) => 24.,
        };
        // The line beside a quotation goes on between its parts.
        let between = matches!(parts.get(item), Some(Part::Rest(Block::Quote(_))))
            .then(|| div().h(px(8.)).border_l_2().border_color(line()));
        let last = item + 1 == parts.len() + usize::from(chapter.note.is_some());
        let selector = format!("file-viewer-book-part {at} {item}");
        // The room is the parts', so that it scrolls with them.
        Some(
            div()
                .w_full()
                .px(px(SIDE))
                .pt(px(above))
                .when(last, |b| b.pb_8())
                .child(
                    div()
                        .debug_selector(move || selector)
                        .w_full()
                        .max_w(px(TEXT_WIDTH))
                        .mx_auto()
                        .children(between)
                        .child(drawn),
                )
                .into_any_element(),
        )
    }

    /// Shows the chapter `chapter` of the book in the Viewer: from its top, or from where the entry `entry` of the
    /// table of contents, which was pressed, leads to.
    pub(super) fn show_viewed_chapter(&mut self, chapter: usize, entry: Option<usize>, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_book() else {
            return;
        };
        let anchor = entry.and_then(|entry| pane.toc.get(entry)?.anchor.clone());
        pane.picked = entry;
        pane.toc_open = false;
        if chapter == pane.at
            && let Shown::Read(shown) = &pane.chapter
        {
            shown.go_to(anchor.as_deref());
        } else {
            pane.at = chapter;
            pane.picks.clear();
            let (command, bytes) = (reader::command(pane.format, chapter)(), pane.bytes.clone());
            let read = move |stop: &AtomicBool| match reader::read(command, bytes, reader::WITHIN, stop) {
                Ok(Contents::Book(book)) => Ok(book.chapter),
                Ok(Contents::Refused(why)) => Err(i18n::text(&why).into_owned()),
                Ok(_) => Err(i18n::text(NOT_SHOWN).into_owned()),
                Err(failure) => Err(failure.said().into_owned()),
            };
            pane.chapter = Shown::Reading(Reading::start(anchor, read, cx));
            // Its tables and codes are shown from their start again as well.
            if let Some(detail) = self.detail_ref() {
                detail.viewer_stops.to_start(TEXT);
            }
        }
        if let Some(pane) = self.viewed_book() {
            pane.reveal_current();
        }
        cx.notify();
    }

    /// Shows the chapter that was read (`read`), or why it was not, unless another was gone to meanwhile (`stop`).
    fn viewed_chapter_read(
        &mut self,
        stop: &Arc<AtomicBool>,
        read: Result<Decoded, String>,
        anchor: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let Some(pane) = self.viewed_book() else {
            return;
        };
        if !matches!(&pane.chapter, Shown::Reading(reading) if Arc::ptr_eq(&reading.stop, stop)) {
            return;
        }
        pane.chapter = match read {
            Ok(Decoded { chapter, .. }) if chapter.parts.is_empty() => {
                Shown::Said(i18n::text(chapter.note.as_deref().unwrap_or(EMPTY)).into())
            }
            Ok(read) => {
                let shown = ChapterPane::new(read, cx);
                shown.go_to(anchor);
                Shown::Read(shown)
            }
            Err(why) => Shown::Said(why.into()),
        };
        cx.notify();
    }

    /// The keys that scroll a page in a browser scroll the chapter, or the contents shown in its place, Ctrl+A (⌘A) picks
    /// all of the chapter's text, and Ctrl+C (⌘C) copies what is picked of it, whatever of the Viewer has the focus:
    /// whether `keystroke` was one of them. Space presses the button it is on, and no link or code.
    pub(in crate::ui) fn viewed_book_key(
        &mut self,
        keystroke: &Keystroke,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // The text itself has the keys once it is pressed.
        let on_button = (self.detail_ref())
            .and_then(|detail| detail.viewer_stops.focused_id(window))
            .is_some_and(|id| !id.starts_with(TEXT));
        let narrow = window.viewport_size().width < px(WIDE);
        let Some(pane) = self.viewed_book() else {
            return false;
        };
        let modifiers = keystroke.modifiers;
        let command = modifiers.secondary(cx) && !modifiers.alt && !modifiers.shift;
        let taken = if command && matches!(keystroke.key.as_str(), "a" | "c") {
            let asked = if keystroke.key == "a" {
                &pane.picking_all
            } else {
                &pane.copying
            };
            asked.set(true);
            true
        } else if narrow && pane.toc_open {
            scroll_by_keystroke(&pane.toc_scroll, keystroke, on_button)
        } else if let Shown::Read(chapter) = &pane.chapter {
            let taken = scroll_by_keystroke(&chapter.scroll, keystroke, on_button);
            if taken {
                chapter.heights.borrow_mut().go_to_end(keystroke.key == "end");
            }
            taken
        } else {
            false
        };
        if taken {
            cx.notify();
        }
        taken
    }

    /// Has Tab, which goes on from what has the focus once this is done (`tab_held`), go on from the text pressed to what
    /// is read there: not back to what the part at the top of the view has above it. Shift+Tab (`back`) goes to the last
    /// of what is above the view.
    fn tab_from_viewed_text(&self, back: bool, window: &mut Window, cx: &mut App) {
        let Some((detail, pane)) = self.shown_book() else {
            return;
        };
        let Shown::Read(chapter) = &pane.chapter else {
            return;
        };
        if !pane.is_focused(window) {
            return;
        }
        let (stops, key, top) = (&detail.viewer_stops, pane.key(), chapter.scroll.bounds().top());
        let mut from = pane.focus.clone();
        loop {
            window.focus_next(cx);
            let is_in_text = stops
                .focused_id(window)
                .is_some_and(|id| part_with(&id, &key).is_some());
            match stops.focused_stop(window) {
                Some(stop) if is_in_text && stop.bounds().top() < top => from = stop.focus,
                _ => break,
            }
        }
        // Back from the one after them, which has the focus now.
        if !back || from == pane.focus {
            window.focus(&from, cx);
        }
    }

    /// What stops the reading of the chapter gone to, while it is read.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn viewed_chapter_reading(&mut self) -> Option<Arc<AtomicBool>> {
        match &self.viewed_book()?.chapter {
            Shown::Reading(reading) => Some(reading.stop.clone()),
            _ => None,
        }
    }
}
