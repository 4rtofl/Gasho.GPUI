// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A book in the Viewer (`epub.rs`): its title, its table of contents beside the chapter picked in it, and under them
//! the ways to the chapters around it and the size of its text. A chapter is read as it is gone to, by a process of its
//! own as the first one was with the file.

use std::mem;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::config::{CHAT_TEXT_MAX, CHAT_TEXT_MIN};
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::markdown::Block;
use gpui::{
    AnyElement, App, ClipboardItem, Context, Entity, FocusHandle, FontWeight, ImageFormat, KeyDownEvent, ListAlignment,
    ListOffset, ListState, MouseButton, MouseDownEvent, Pixels, RenderImage, ScrollHandle, SharedString, SvgRenderer,
    Task, Window, div, img, point, prelude::*, px,
};

use super::super::anim::HoverColorsExt;
use super::super::conversation_pick::TextPicks;
use super::super::detail::{chat_scale, markdown_body};
use super::super::dock_panel::panel_button;
use super::super::lazy_rows::lazy_rows;
use super::super::scrollbar::{ListScroll, ScrollbarsExt, list_scrollbars};
use super::super::theme::{FOREGROUND, MUTED_FG, SURFACE_RAISED, TwText, border};
use super::super::touch::ScrollsDown as _;
use super::super::{Root, icons::icon, tooltip};
use super::epub::{Book, Chapter, Part, TocEntry};
use super::formats::{Contents, Format};
use super::reader;
use super::{FileViewer, NOT_SHOWN, Stage};

const EMPTY: &str = "この章には、表示できる本文がありません。";
/// The widest the text is, so that its lines can be read.
const TEXT_WIDTH: f32 = 720.;
const CONTENTS_WIDTH: f32 = 240.;
/// How high an entry of the table of contents is.
const ENTRY: f32 = 32.;
/// The entries deeper than this are drawn as deep as this.
const MAX_DEPTH: usize = 5;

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
    /// In a narrow window, the table of contents is shown in place of the chapter.
    toc_open: bool,
    /// What is picked of the text, to be copied.
    picks: TextPicks,
    /// Takes Ctrl+C once the text is pressed.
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
            (cx.background_executor()).spawn(async move { read(&stopped).map(|chapter| decoded(chapter, &svg)) });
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

/// `chapter` with its pictures decoded.
fn decoded(mut chapter: Chapter, svg: &SvgRenderer) -> (Chapter, Pictures) {
    let pictures = (mem::take(&mut chapter.images).into_iter())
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
    (chapter, Pictures(pictures))
}

/// A chapter that was read.
struct ChapterPane {
    chapter: Chapter,
    pictures: Entity<Pictures>,
    /// Its parts, and its note after them.
    list: ListState,
}

impl ChapterPane {
    fn new(chapter: Chapter, pictures: Pictures, cx: &mut Context<Root>) -> Self {
        let pictures = cx.new(|cx| {
            cx.on_release(|pictures: &mut Pictures, cx: &mut App| {
                for picture in pictures.0.drain(..).flatten() {
                    cx.defer(move |cx| cx.drop_image(picture.image, None));
                }
            })
            .detach();
            pictures
        });
        let items = chapter.parts.len() + usize::from(chapter.note.is_some());
        Self {
            chapter,
            pictures,
            // All of it is measured, for the bar to say how much of it there is.
            list: ListState::new(items, ListAlignment::Top, px(200.)).measure_all(),
        }
    }

    /// Scrolls to the place `anchor`, or to the top.
    fn go_to(&self, anchor: Option<&str>) {
        let place = anchor.and_then(|anchor| self.chapter.anchors.iter().find(|(name, _)| name == anchor));
        self.list.scroll_to(ListOffset {
            item_ix: place.map_or(0, |(_, part)| *part),
            offset_in_item: px(0.),
        });
    }
}

/// The room over and under a part, as a conversation's Markdown has it (`markdown_view.rs`).
fn margins(part: &Part) -> (f32, f32) {
    match part {
        Part::Text(Block::Heading { level: 1 | 2, .. }) => (20., 8.),
        Part::Text(Block::Heading { level: 3, .. }) => (16., 6.),
        Part::Text(Block::Heading { .. }) => (12., 4.),
        Part::Text(Block::CodeBlock { .. } | Block::Rule) => (16., 16.),
        Part::Text(Block::Table(_)) | Part::Picture { .. } => (12., 12.),
        Part::Text(_) => (8., 8.),
    }
}

/// The parts of a chapter, as their bar scrolls them.
struct Scrolled(ListState);

impl ListScroll for Scrolled {
    fn height(&self) -> f32 {
        f32::from(self.0.max_offset_for_scrollbar().y + self.0.viewport_bounds().size.height)
    }

    fn scrolled(&self) -> f32 {
        -f32::from(self.0.scroll_px_offset_for_scrollbar().y)
    }

    fn scroll_to(&self, to: f32) {
        self.0.set_offset_from_scrollbar(point(px(0.), px(-to)));
    }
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
            toc_open: false,
            picks: TextPicks::default(),
            focus: cx.focus_handle(),
        }
    }

    /// Whether the text pressed has the keys, which copy what is picked of it.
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

    /// `wide`: there is room for the table of contents beside the chapter.
    pub(super) fn render(&self, wide: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
        self.picks.forget_drawn();
        let selector = format!("file-viewer-book-title {}", self.title);
        let title = (!self.title.is_empty()).then(|| {
            div()
                .debug_selector(move || selector)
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
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .text_color(FOREGROUND())
            .children(title)
            .child(shown.flex_1().min_h_0())
            .child(self.render_ways(wide, cx))
    }

    fn render_contents(&self, cx: &Context<Root>) -> AnyElement {
        div()
            .id("file-viewer-book-toc")
            .flex_1()
            .min_h_0()
            .scroll_down()
            .restrict_scroll_to_axis()
            .track_scroll(&self.toc_scroll)
            .child(lazy_rows(
                self.toc.len(),
                cx.processor(|root: &mut Root, rows: Range<usize>, _, cx| {
                    root.viewed_book()
                        .map(|pane| pane.entries(rows, cx))
                        .unwrap_or_default()
                }),
            ))
            .scrollbars()
            .handle(&self.toc_scroll)
            .into_any_element()
    }

    /// The entries `rows` of the table of contents.
    fn entries(&self, rows: Range<usize>, cx: &Context<Root>) -> Vec<AnyElement> {
        let current = self.current();
        rows.filter_map(|i| {
            let entry = self.toc.get(i)?;
            let selector = format!("file-viewer-book-entry {}", entry.label);
            let (label, chapter) = (SharedString::from(&entry.label), entry.chapter);
            let is_current = current == Some(i);
            Some(
                div()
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
                    .text_color(if is_current { FOREGROUND() } else { MUTED_FG() })
                    .when(is_current, |b| b.bg(SURFACE_RAISED()).font_weight(FontWeight::MEDIUM))
                    .child(div().min_w_0().truncate().child(label))
                    .hover_now(|b| b.bg(SURFACE_RAISED()))
                    .on_click(cx.listener(move |this, _, _, cx| this.show_viewed_chapter(chapter, Some(i), cx)))
                    .into_any_element(),
            )
        })
        .collect()
    }

    fn render_chapter(&self, cx: &Context<Root>) -> AnyElement {
        let said = match &self.chapter {
            Shown::Read(chapter) => return self.render_text(chapter, cx),
            Shown::Said(said) => said.clone(),
            Shown::Reading(_) => "読み込み中…".into(),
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
        let list = gpui::list(
            chapter.list.clone(),
            cx.processor(|root: &mut Root, item: usize, window, cx| {
                root.viewed_chapter_item(item, window.viewport_size().height, cx)
                    .unwrap_or_else(|| div().into_any_element())
            }),
        )
        .flex_1()
        .min_h_0()
        .w_full();
        let frame = div()
            .flex_1()
            .min_h_0()
            .relative()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.let_go_of_text(cx);
                    if let Some(pane) = this.viewed_book() {
                        window.focus(&pane.focus, cx);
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
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| this.viewed_book_key(event, cx)))
            .child(list)
            // Not the list's scroll, which is no `ScrollHandle`: a pick dragged past an edge does not scroll it.
            .child(self.picks.over(ScrollHandle::new()));
        list_scrollbars("file-viewer-book-scrollbar", frame, Scrolled(chapter.list.clone())).into_any_element()
    }

    /// Under the chapter: the ways to the others, where it is among them, and the size of its text.
    fn render_ways(&self, wide: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
        let place = format!("{} / {}", self.at + 1, self.chapters);
        let selector = format!("file-viewer-book-place {place}");
        let contents = (!wide).then(|| {
            panel_button("file-viewer-book-contents", true)
                .debug_selector(|| "file-viewer-book-contents".into())
                .child(icon("list", 14., MUTED_FG()))
                .child(if self.toc_open { "本文" } else { "目次" })
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(pane) = this.viewed_book() {
                        pane.toc_open = !pane.toc_open;
                        cx.notify();
                    }
                }))
        });
        let way = |id: &'static str, label: &'static str, to: Option<usize>| {
            panel_button(id, to.is_some())
                .debug_selector(move || id.into())
                .when(!wide, |b| b.tooltip(tooltip::text_on_viewer(label)))
                .when_some(to, |b, to| {
                    b.on_click(cx.listener(move |this, _, _, cx| this.show_viewed_chapter(to, None, cx)))
                })
        };
        let previous = way("file-viewer-book-previous", "前の章", self.at.checked_sub(1))
            .child(icon("chevron-left", 14., MUTED_FG()))
            .when(wide, |b| b.child("前の章"));
        let next = Some(self.at + 1).filter(|next| *next < self.chapters);
        let next = way("file-viewer-book-next", "次の章", next)
            .when(wide, |b| b.child("次の章"))
            .child(icon("chevron-right", 14., MUTED_FG()));
        let size = |id: &'static str, label: &'static str, glyph: f32, to: Option<u16>| {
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
                .when_some(to, |b, to| {
                    b.on_click(cx.listener(move |this, _, _, cx| this.set_viewed_book_text_size(to, cx)))
                })
        };
        let smaller = Some(self.text_size - 1).filter(|size| *size >= CHAT_TEXT_MIN);
        let larger = Some(self.text_size + 1).filter(|size| *size <= CHAT_TEXT_MAX);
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
                    .child(size("file-viewer-book-smaller", "文字を小さくする", 11., smaller))
                    .child(size("file-viewer-book-larger", "文字を大きくする", 15., larger)),
            )
    }
}

/// `picture` at its own size, or as large as there is room for: the text's width, and most of the box the Viewer has in
/// a window `window` high.
fn render_picture(picture: &Picture, selector: String, window: Pixels) -> AnyElement {
    let ratio = picture.width / picture.height;
    let widest = picture.width.min(f32::from(window) * 0.55 * ratio);
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(
            div()
                .debug_selector(move || selector)
                .w_full()
                .max_w(px(widest))
                .aspect_ratio(ratio)
                .child(img(picture.image.clone()).size_full()),
        )
        .into_any_element()
}

fn render_no_picture(alt: &str) -> AnyElement {
    let said = if alt.is_empty() {
        "表示できない画像".to_owned()
    } else {
        format!("表示できない画像：{alt}")
    };
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(6.))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(icon("image-off", 14., MUTED_FG()))
        .child(div().min_w_0().child(said))
        .into_any_element()
}

impl Root {
    fn viewed_book(&mut self) -> Option<&mut BookPane> {
        match &mut self.detail_mut()?.file_viewing.open.as_mut()?.stage {
            Stage::Book(pane) => Some(pane.as_mut()),
            _ => None,
        }
    }

    /// The part `item` of the chapter shown, or what is said under them, in a window `window` high.
    fn viewed_chapter_item(&self, item: usize, window: Pixels, cx: &Context<Self>) -> Option<AnyElement> {
        let detail = self.detail_ref()?;
        let Some(FileViewer {
            stage: Stage::Book(pane),
            ..
        }) = &detail.file_viewing.open
        else {
            return None;
        };
        let Shown::Read(ChapterPane { chapter, pictures, .. }) = &pane.chapter else {
            return None;
        };
        let (parts, at) = (&chapter.parts, pane.at);
        let drawn = match parts.get(item) {
            Some(Part::Text(block)) => markdown_body(
                &format!("file-viewer-book-{at}-{item}"),
                std::slice::from_ref(block),
                detail,
                chat_scale(pane.text_size),
                &pane.picks,
                cx,
            ),
            Some(Part::Picture { alt, image }) => {
                match image.and_then(|image| pictures.read(cx).0.get(image)?.as_ref()) {
                    Some(picture) => render_picture(picture, format!("file-viewer-book-picture {at} {item}"), window),
                    None => render_no_picture(alt),
                }
            }
            None => div()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .children(chapter.note.clone())
                .into_any_element(),
        };
        let (above, _) = parts.get(item).map_or((16., 0.), margins);
        let before = item.checked_sub(1).and_then(|before| parts.get(before));
        let above = before.map_or(24., |before| margins(before).1.max(above));
        let last = item + 1 == parts.len() + usize::from(chapter.note.is_some());
        let selector = format!("file-viewer-book-part {at} {item}");
        // The room is the items', so that it scrolls with them. A flex row right in a list would be only as wide as its
        // contents.
        Some(
            div()
                .w_full()
                .px_5()
                .pt(px(above))
                .when(last, |b| b.pb_8())
                .child(
                    div()
                        .debug_selector(move || selector)
                        .w_full()
                        .max_w(px(TEXT_WIDTH))
                        .mx_auto()
                        .child(drawn),
                )
                .into_any_element(),
        )
    }

    /// Shows the chapter `chapter` of the book in the Viewer: from its top, or from where the entry `entry` of the
    /// table of contents, which was pressed, leads to.
    fn show_viewed_chapter(&mut self, chapter: usize, entry: Option<usize>, cx: &mut Context<Self>) {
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
            let (command, bytes) = (reader::command(pane.format, chapter), pane.bytes.clone());
            let read = move |stop: &AtomicBool| match reader::read(command, bytes, reader::WITHIN, stop) {
                Ok(Contents::Book(book)) => Ok(book.chapter),
                Ok(Contents::Refused(why)) => Err(why),
                Ok(_) => Err(NOT_SHOWN.to_owned()),
                Err(failure) => Err(failure.said().to_owned()),
            };
            pane.chapter = Shown::Reading(Reading::start(anchor, read, cx));
        }
        pane.reveal_current();
        cx.notify();
    }

    /// Shows the chapter that was read (`read`), or why it was not, unless another was gone to meanwhile (`stop`).
    fn viewed_chapter_read(
        &mut self,
        stop: &Arc<AtomicBool>,
        read: Result<(Chapter, Pictures), String>,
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
            Ok((chapter, _)) if chapter.parts.is_empty() => {
                Shown::Said(chapter.note.map_or(EMPTY.into(), SharedString::from))
            }
            Ok((chapter, pictures)) => {
                let shown = ChapterPane::new(chapter, pictures, cx);
                shown.go_to(anchor);
                Shown::Read(shown)
            }
            Err(why) => Shown::Said(why.into()),
        };
        cx.notify();
    }

    fn set_viewed_book_text_size(&mut self, size: u16, cx: &mut Context<Self>) {
        let Some(pane) = self.viewed_book() else {
            return;
        };
        pane.text_size = size;
        if let Shown::Read(chapter) = &pane.chapter {
            chapter.list.remeasure();
        }
        cx.notify();
    }

    /// Ctrl+C (⌘C) copies what is picked of the chapter.
    fn viewed_book_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key != "c" || !modifiers.secondary(cx) || modifiers.alt || modifiers.shift {
            return;
        }
        let Some(pane) = self.viewed_book() else {
            return;
        };
        if let Some(text) = pane.picks.text() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
        cx.stop_propagation();
    }
}
