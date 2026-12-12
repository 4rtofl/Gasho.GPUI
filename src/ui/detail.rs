//! The session screen, as gasho-web's `views/session.tsx` lays it out: the tabs and the header, the transcript in a
//! column in the middle, the message box floating under it, and the footer.

use gasho_gpui::attachment::{MessagePart, message_parts, sent_attachment};
use gasho_gpui::emoji;
use gasho_gpui::image_view::is_attached_image;
use gasho_gpui::markdown::{self, Alignment, Block, Inline};
use gasho_gpui::motion::{CubicBezier, Tween, ease};
use gasho_gpui::reply_visual::{self, Visual};
use gasho_gpui::state::{
    ATTACHMENT_THUMBNAILS, SentFileKind, SentFiles, SkillInfo, Transcript, TranscriptBlock, TranscriptEntry,
    TranscriptRole,
};
use gasho_gpui::transcript_group::{self, Call, Item, ShellOutput};
use gasho_gpui::usage::{parse_iso, relative_time, relative_time_changes};
use gasho_gpui::working::Working;
use gpui::{
    Animation, AnyElement, App, AvailableSpace, Bounds, ContentMask, Context, Element, ElementId, Entity,
    ExternalPaths, FontStyle, FontWeight, GlobalElementId, HighlightStyle, Hsla, InspectorElementId, InteractiveText,
    LayoutId, MouseButton, ObjectFit, Pixels, Rgba, ScrollHandle, SharedString, StrikethroughStyle, StyledText,
    TextAlign, TextRun, UnderlineStyle, Window, div, img, point, prelude::*, px, relative, rgb, rgba, size,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::anim::{self, Motion, Slots, TransitionExt, Turn};
use super::clock::Clock;
use super::enter;
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::parts::RootLayers;
use super::theme::*;
use super::{
    Detail, INPUT, Live, Loading, MediaEntry, OutsideBanner, Pending, PendingState, Popover, RENAME, Root, Viewer,
    composer, footer, session_pages, session_tabs,
};

/// The width of the transcript's column and of the message box (`max-w-3xl`).
pub const COLUMN: f32 = 768.;

/// How the conversation shows the files in it: whether the session's working server is connected, and whether an image
/// the user sent is a small picture of it in its message (the Beta feature attachment-thumbnails).
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Files {
    pub(super) online: bool,
    pub(super) thumbnails: bool,
}

impl Files {
    pub(super) fn of(live: &Live) -> Self {
        Self {
            online: live.open_session().is_some_and(|(m, _)| m.connected),
            thumbnails: live.machines.beta_enabled(ATTACHMENT_THUMBNAILS),
        }
    }
}

/// What the conversation keeps from one frame to the next: the window is drawn again for a hover, a key or a tick, and
/// the entries that did not change are not parsed nor grouped again.
#[derive(Default)]
pub(super) struct TranscriptCache {
    markdown: RefCell<MarkdownCache>,
    /// The items of the whole transcript, with the instructions sent among them.
    rows: RefCell<Option<(Version, Rc<Rows>)>>,
    /// The items of the entries of the page shown, while the conversation shows a turn at a time.
    page: RefCell<Option<PageItems>>,
}

/// The entries as they were grouped: [`Transcript::revision`] goes up with each page taken and each entry added.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Version {
    revision: u64,
    start: u64,
    len: usize,
}

impl Version {
    fn of(transcript: &Transcript) -> Self {
        Self {
            revision: transcript.revision,
            start: transcript.start,
            len: transcript.entries.len(),
        }
    }
}

/// The items of a page's entries, by their index among those.
struct PageItems {
    of: Version,
    range: Range<usize>,
    items: Rc<[Item]>,
}

/// The items of the transcript, and the instructions the person sent among them.
struct Rows {
    items: Vec<Item>,
    sent: Rc<[SentPrompt]>,
}

/// Parsed Markdown by its text, so that the same text keeps the same blocks wherever it is drawn, even in the entries
/// with no `uuid`, and a text that grew is parsed again.
#[derive(Default)]
struct MarkdownCache {
    hasher: RandomState,
    /// By whether it was read as GFM, the text's length and its hash.
    parsed: HashMap<(bool, usize, u64), Parsed>,
    /// The frames swept, counted.
    frame: u64,
    /// The frame the conversation was last drawn in: what it drew then is drawn again from GPUI's cache while it is
    /// not drawn anew.
    held: u64,
    /// The `gasho-ui` blocks of the replies read, by the code's length and its hash: none for one not read.
    visuals: HashMap<(usize, u64), ReadVisual>,
    /// Whether the replies' `gasho-ui` blocks are tables (the Beta feature reply-visuals).
    reply_visuals: bool,
}

/// A `gasho-ui` block read (none when it does not read), and the frame it was last drawn in.
type ReadVisual = (Option<Rc<Visual>>, u64);

struct Parsed {
    blocks: Rc<[Block]>,
    /// The frame it was last drawn in.
    drawn: u64,
}

impl TranscriptCache {
    /// `text` as the conversation's Markdown.
    pub(super) fn markdown(&self, text: &str) -> Rc<[Block]> {
        self.parsed(text, true)
    }

    /// `text` as [`markdown::parse_basic`] reads it.
    fn basic_markdown(&self, text: &str) -> Rc<[Block]> {
        self.parsed(text, false)
    }

    fn parsed(&self, text: &str, gfm: bool) -> Rc<[Block]> {
        let mut cache = self.markdown.borrow_mut();
        let key = (gfm, text.len(), cache.hasher.hash_one(text));
        let frame = cache.frame;
        let parsed = cache.parsed.entry(key).or_insert_with(|| Parsed {
            blocks: if gfm {
                markdown::parse(text)
            } else {
                markdown::parse_basic(text)
            }
            .into(),
            drawn: frame,
        });
        parsed.drawn = frame;
        parsed.blocks.clone()
    }

    /// The `gasho-ui` block `code` of a reply as a title and a table, when the Beta feature reply-visuals is on and it
    /// reads.
    fn visual(&self, lang: Option<&str>, code: &str) -> Option<Rc<Visual>> {
        if lang != Some(reply_visual::LANG) {
            return None;
        }
        let mut cache = self.markdown.borrow_mut();
        if !cache.reply_visuals {
            return None;
        }
        let key = (code.len(), cache.hasher.hash_one(code));
        let frame = cache.frame;
        let (visual, drawn) = cache
            .visuals
            .entry(key)
            .or_insert_with(|| (reply_visual::read(code).map(Rc::new), frame));
        *drawn = frame;
        visual.clone()
    }

    /// Whether the replies' `gasho-ui` blocks are drawn as tables: once a frame, before anything is drawn in it.
    pub(super) fn set_reply_visuals(&self, on: bool) {
        self.markdown.borrow_mut().reply_visuals = on;
    }

    /// Forgets the Markdown not drawn in the last frame, nor, while `conversation` is shown, in its last drawing: a text
    /// that grew, an entry no longer shown. Once a frame, before anything is drawn in it.
    pub(super) fn sweep(&self, conversation: bool) {
        let mut cache = self.markdown.borrow_mut();
        let kept_from = if conversation {
            cache.held.min(cache.frame)
        } else {
            cache.frame
        };
        cache.parsed.retain(|_, parsed| parsed.drawn >= kept_from);
        cache.visuals.retain(|_, (_, drawn)| *drawn >= kept_from);
        cache.frame += 1;
    }

    /// The conversation is drawn anew in this frame.
    pub(super) fn hold(&self) {
        let mut cache = self.markdown.borrow_mut();
        cache.held = cache.frame;
    }

    fn rows(&self, transcript: &Transcript) -> Rc<Rows> {
        let version = Version::of(transcript);
        let mut rows = self.rows.borrow_mut();
        match &*rows {
            Some((of, kept)) if *of == version => kept.clone(),
            _ => {
                let items = transcript_group::group(&transcript.entries);
                let sent = sent_prompts(&items, &transcript.entries).into();
                let kept = Rc::new(Rows { items, sent });
                *rows = Some((version, kept.clone()));
                kept
            }
        }
    }

    /// The items of the entries in `range` (a page's), by their index among those.
    pub(super) fn page_items(&self, transcript: &Transcript, range: Range<usize>) -> Rc<[Item]> {
        let version = Version::of(transcript);
        let mut page = self.page.borrow_mut();
        match &*page {
            Some(kept) if kept.of == version && kept.range == range => kept.items.clone(),
            _ => {
                let items: Rc<[Item]> = transcript_group::group(&transcript.entries[range.clone()]).into();
                *page = Some(PageItems {
                    of: version,
                    range,
                    items: items.clone(),
                });
                items
            }
        }
    }
}

/// What the screen shows that the open session's state does not hold.
pub struct View<'a> {
    pub header_open: bool,
    pub popover: Option<Popover>,
    /// The skills the "/" list shows, while it shows.
    pub slash: Option<Vec<SkillInfo>>,
    /// The emoji the ":" list shows, while it shows, and how long the name typed is (to underline it in theirs).
    pub emoji: Option<(Vec<emoji::Match>, usize)>,
    pub pending: &'a [Pending],
    pub sending: bool,
    pub outside_banner: Option<OutsideBanner>,
    /// The field of the list of the turns: the conversation shows a turn at a time where the Beta feature
    /// session-paging has it (the session screen only).
    pub page_query: Option<Entity<TextInput>>,
    /// The layers the parts of the tabs and the header that go on moving are laid out over.
    pub(super) layers: RootLayers<'a>,
}

/// Where the transcript last laid out the work going on, which is drawn over it as a view of its own: its clock does
/// not draw the transcript again.
pub(super) type WorkingSlot = Rc<Cell<Option<Bounds<Pixels>>>>;

/// What the transcript shows that the open session's state does not hold.
pub struct TranscriptView<'a> {
    pub popover: Option<Popover>,
    pub chat_text_size: u16,
    pub pending: &'a [Pending],
    pub working: Option<(&'a Working, WorkingSlot)>,
    /// As [`View::page_query`].
    pub page_query: Option<Entity<TextInput>>,
    /// The window is narrower than a computer's screen (gasho-web's `DESKTOP`).
    pub narrow: bool,
    /// The layer that draws the parts of the transcript that go on moving, where the transcript is drawn in a cached
    /// view: without one, they move where they are.
    pub(super) layer: Option<&'a Slots>,
}

/// A part of the transcript that goes on moving, where it is laid out.
pub(super) fn place(motion: Motion, layer: Option<&Slots>) -> AnyElement {
    match layer {
        Some(layer) => motion.over(layer).into_any_element(),
        None => motion.into_any_element(),
    }
}

/// framer-motion's `{ duration: 0.16 }`, by which the pill of the instructions sent and the way to the latest come and
/// go (`transcript.tsx`): the opacity by easeOut, as framer-motion hands it to the browser.
pub(super) const FADE: Tween = Tween::new(160, ease::FRAMER_EASE_OUT);
/// The same `{ duration: 0.16 }` for a move or a scale, by easeInOut, as framer-motion makes them itself.
pub(super) const RISE: Tween = Tween::new(160, ease::FRAMER_EASE_IN_OUT);

/// The borders and grounds of the folds of tool calls.
fn fold_border() -> gpui::Rgba {
    rgba(0xffffff0f)
}

fn fold_ground() -> gpui::Rgba {
    rgba(0x12121299)
}

/// `bg-primary/10`: the ground of what the person sent.
fn bubble_ground() -> gpui::Rgba {
    rgba(0xe5e5e51a)
}

/// `transcript`: [`render_transcript_area`], or the view that draws it.
pub fn render(
    live: &Live,
    detail: &Detail,
    inputs: &[Entity<TextInput>],
    view: View<'_>,
    transcript: AnyElement,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let open = live.open_session();
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
            this.drop_paths(paths.paths().to_vec(), cx);
        }))
        .when_some(view.outside_banner.clone(), |b, banner| {
            b.child(session_tabs::render_outside_banner(banner, cx))
        })
        .child(session_tabs::render_tabs(
            live,
            detail,
            view.header_open,
            view.popover,
            view.layers,
            cx,
        ))
        .when(view.header_open, |b| {
            b.child(session_tabs::render_header(
                live,
                detail,
                inputs[RENAME].clone(),
                view.layers.root,
                cx,
            ))
        })
        .child(render_conversation(
            live,
            detail,
            inputs[INPUT].clone(),
            &view,
            transcript,
            cx,
        ))
        .when_some(open, |b, (machine, session)| {
            b.child(footer::render(live, machine, session, view.popover, cx))
        })
}

/// The transcript over the message box.
pub(super) fn render_conversation(
    live: &Live,
    detail: &Detail,
    input: Entity<TextInput>,
    view: &View<'_>,
    transcript: AnyElement,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(transcript)
        .child(composer::render(live, detail, input, view, cx))
}

/// The transcript, or the page of its turns where the Beta feature session-paging has them.
pub(super) fn render_transcript_area(
    live: &Live,
    detail: &Detail,
    view: &TranscriptView<'_>,
    clock: &Clock,
    cx: &Context<Root>,
) -> AnyElement {
    let files = Files::of(live);
    let scale = chat_scale(view.chat_text_size);
    match view.page_query.clone().zip(live.shown_turns()) {
        Some((query, turns)) => {
            session_pages::render(live, detail, turns, query, view.narrow, view.layer, scale, clock, cx)
                .into_any_element()
        }
        None => render_transcript(detail, view, files, scale, clock, cx).into_any_element(),
    }
}

pub(super) fn chat_scale(chat_text_size: u16) -> f32 {
    f32::from(chat_text_size) / f32::from(gasho_gpui::config::CHAT_TEXT_DEFAULT)
}

pub(super) fn chat_px(size: f32, scale: f32) -> gpui::Pixels {
    px(size * scale)
}

pub(super) fn near_transcript_top(offset: Pixels, viewport_height: Pixels) -> bool {
    viewport_height > px(0.) && -offset <= viewport_height * 2.
}

/// Chromium's `ease-in-out`, by which it scrolls smoothly from code (`scrollTo({ behavior: "smooth" })`).
const GLIDE_EASE: CubicBezier = CubicBezier::new(0.42, 0., 0.58, 1.);
/// Chromium's longest smooth scroll from code, in 60ths of a second (`kDeltaBasedMaxDuration`): 0.7 seconds.
const GLIDE_MAX_FRAMES: f32 = 42.;

/// The transcript scrolling smoothly, as Chromium scrolls by `scrollTo({ behavior: "smooth" })`: by ease-in-out, over
/// as many 60ths of a second as the square root of the pixels it goes, at most 0.7 seconds. Scrolled by anything else
/// meanwhile (the wheel), it stops, as a browser's does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Glide {
    /// Where it is scrolled, as gpui has it: 0 at the top, below it less than 0.
    from: Pixels,
    to: Pixels,
    start: Instant,
    duration: Duration,
    /// Where it last put the transcript.
    put: Pixels,
}

impl Glide {
    pub(super) fn new(from: Pixels, to: Pixels, start: Instant) -> Self {
        let frames = f32::from((to - from).abs()).sqrt().min(GLIDE_MAX_FRAMES);
        Self {
            from,
            to,
            start,
            duration: Duration::from_secs_f32(frames / 60.),
            put: from,
        }
    }

    /// Where it has the transcript at `now`, and whether it goes on after.
    fn at(&self, now: Instant) -> (Pixels, bool) {
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed >= self.duration {
            return (self.to, false);
        }
        let along = GLIDE_EASE.at(elapsed.as_secs_f32() / self.duration.as_secs_f32());
        (self.from + (self.to - self.from) * along, true)
    }
}

/// Scrolls the transcript on along its glide, if it glides. `true` while it goes on.
fn glide_on(glide: &Cell<Option<Glide>>, scroll: &ScrollHandle, now: Instant) -> bool {
    let Some(mut gliding) = glide.get() else {
        return false;
    };
    let offset = scroll.offset();
    if offset.y != gliding.put {
        glide.set(None);
        return false;
    }
    let (y, on) = gliding.at(now);
    scroll.set_offset(point(offset.x, y));
    gliding.put = y;
    glide.set(on.then_some(gliding));
    on
}

/// Moves the transcript along its glide at each frame while it glides, before the transcript is placed in the frame.
fn glide_frames(glide: Rc<Cell<Option<Glide>>>, scroll: ScrollHandle) -> impl IntoElement {
    gpui::canvas(
        move |_, window, _| {
            if glide_on(&glide, &scroll, Instant::now()) {
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
}

fn older_error_message(detail: &Detail) -> Option<String> {
    detail
        .older_error
        .as_ref()
        .filter(|_| detail.can_load_older())
        .map(|error| format!("会話を読み込めませんでした：{error}"))
}

pub(super) fn prepend_anchor(
    scroll: &ScrollHandle,
    previous: &[Item],
    items: &[Item],
    added: usize,
) -> Option<(usize, Pixels)> {
    // The rows are the scroll view's children after its first one, the row above them.
    let first = scroll.top_item().saturating_sub(1);
    anchor_after_prepend(first, previous, items, added, |index| {
        let bounds = scroll.bounds_for_item(index + 1)?;
        Some(bounds.top() + scroll.offset().y - scroll.bounds().top())
    })
}

/// The first row from `first` on that is still there once `added` older entries came, at its index among `items`,
/// with how far below the top of the view it was (`top_of`).
fn anchor_after_prepend(
    first: usize,
    previous: &[Item],
    items: &[Item],
    added: usize,
    top_of: impl Fn(usize) -> Option<Pixels>,
) -> Option<(usize, Pixels)> {
    // A row at the page boundary can disappear when its tool call or shell command arrives with the older page.
    previous.iter().enumerate().skip(first).find_map(|(index, old)| {
        let top = top_of(index)?;
        let new_index = items.iter().position(|item| {
            item.entry() == old.entry() + added
                && std::mem::discriminant(item) == std::mem::discriminant(old)
                && first_block(item) == first_block(old)
        })?;
        Some((new_index, top))
    })
}

fn first_block(item: &Item) -> Option<usize> {
    match item {
        Item::Message { blocks, .. } => blocks.first().copied(),
        Item::SingleTool(call) => Some(call.at.block),
        Item::ToolRun { calls, .. } => calls.first().map(|call| call.at.block),
        Item::SentFiles(at) | Item::OrphanResult(at) => Some(at.block),
        Item::Shell { .. } | Item::Compaction { .. } => None,
    }
}

fn render_transcript(
    detail: &Detail,
    view: &TranscriptView<'_>,
    files: Files,
    scale: f32,
    clock: &Clock,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let pending = view.pending;
    let transcript = &detail.transcript;
    let anchor = detail
        .prepend_anchor
        .take()
        .map(|(index, top)| (index, top, Rc::new(Cell::new(None))));
    let note = |text: &'static str| {
        div()
            .flex()
            .justify_center()
            .text_size(chat_px(12., scale))
            .text_color(rgb(MUTED_FG))
            .child(text)
    };
    // Always the first child, so that the items keep their index for scrolling when it changes.
    let top = if !transcript.loaded && detail.loading.is_some() {
        note("読み込み中…")
    } else if !transcript.loaded {
        // The first ask failed, or the connection was lost before its answer.
        div()
            .flex()
            .justify_center()
            .items_center()
            .gap_3()
            .text_size(chat_px(12., scale))
            .text_color(rgb(MUTED_FG))
            .child("会話を読み込めていません")
            .child(pill_button("reload", "再読み込み", scale).on_click(cx.listener(|this, _, _, cx| this.reload(cx))))
    } else if transcript.start > 0 {
        let row = div()
            .flex()
            .flex_none()
            .h(chat_px(26., scale))
            .justify_center()
            .items_center()
            .gap_2();
        if detail.loading == Some(Loading::Older) {
            row.child(place(
                anim::spinner("older-loading", "loader-circle", 14., rgb(MUTED_FG)),
                view.layer,
            ))
            .child(note("前の会話を読み込んでいます…"))
        } else if let Some(message) = older_error_message(detail) {
            row.child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(chat_px(12., scale))
                    .text_color(rgb(DESTRUCTIVE))
                    .child(message),
            )
            .child(
                pill_button("retry-older", "もう一度", scale)
                    .on_click(cx.listener(|this, _, _, cx| this.retry_older(cx))),
            )
        } else {
            row
        }
    } else if transcript.entries.is_empty() && pending.is_empty() {
        note("まだ会話がありません")
    } else {
        div()
    };
    let entries = &transcript.entries;
    let grouped = detail.transcript_cache.rows(transcript);
    let items = &grouped.items;
    let rows = div()
        .when(detail.can_load_older() && detail.older_error.is_none(), |view| {
            let root = cx.entity().downgrade();
            let scroll = detail.scroll.clone();
            view.on_children_prepainted(move |_, _, cx| {
                if near_transcript_top(scroll.offset().y, scroll.bounds().size.height) {
                    let root = root.clone();
                    cx.defer(move |cx| {
                        root.update(cx, |root, cx| root.prefetch_older(cx)).ok();
                    });
                }
            })
        })
        .id("transcript")
        .track_scroll(&detail.scroll)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        // Its space at the top and the bottom is in its rows: on the scroll box itself, it would keep it from shrinking
        // under the permission requests.
        .child(column(div().pt_4().child(top)))
        .children(items.iter().enumerate().map(|(index, item)| {
            let entry = &entries[item.entry()];
            let number = transcript.start + item.entry() as u64;
            let sidechain = entry.is_sidechain || matches!(item, Item::ToolRun { is_sidechain: true, .. });
            let row = column(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .when(sidechain, |b| {
                        b.child(
                            div()
                                .text_size(chat_px(10., scale))
                                .text_color(rgb(MUTED_FG))
                                .child("サブエージェント"),
                        )
                    })
                    .child(render_item(
                        item,
                        number,
                        entries,
                        transcript.start,
                        clock,
                        detail,
                        files,
                        scale,
                        cx,
                    )),
            );
            if let Some((anchor_index, _, layout)) = &anchor
                && index == *anchor_index
            {
                AnchorElement {
                    child: row.into_any_element(),
                    layout: layout.clone(),
                    restore: None,
                }
                .into_any_element()
            } else {
                row.into_any_element()
            }
        }))
        .children(pending.iter().map(|p| column(render_pending(p, scale))))
        .when_some(view.working.clone(), |b, (work, slot)| {
            b.child(column(working_slot(work, clock.now, scale, slot)).flex_none())
        })
        .child(div().flex_none().h(px(32.)))
        .into_any_element();
    let rows = if let Some((_, top, layout)) = anchor {
        AnchorElement {
            child: rows,
            layout,
            restore: Some((detail.scroll.clone(), top)),
        }
        .into_any_element()
    } else {
        rows
    };
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        // Before the transcript: its prepaint scrolls the transcript before the transcript is placed in the frame.
        .child(glide_frames(detail.glide.clone(), detail.scroll.clone()))
        .child(rows)
        .child(render_sent_prompts(
            grouped.sent.clone(),
            clock,
            detail,
            view.popover == Some(Popover::SentPrompts),
            scale,
            cx,
        ))
}

const READING_LINE: Pixels = px(120.);
const SENT_GAP: Pixels = px(16.);

struct SentPrompt {
    row: usize,
    label: SharedString,
    /// When it was recorded.
    at: Option<f64>,
}

fn sent_prompts(items: &[Item], entries: &[TranscriptEntry]) -> Vec<SentPrompt> {
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let Item::Message { entry, blocks } = item else {
                return None;
            };
            let entry = &entries[*entry];
            if entry.role != TranscriptRole::User || entry.is_sidechain || entry.interrupted {
                return None;
            }
            let label = blocks
                .iter()
                .flat_map(|&index| match &entry.blocks[index] {
                    TranscriptBlock::Text { text } => text.lines(),
                    TranscriptBlock::Image => "画像".lines(),
                    _ => "".lines(),
                })
                .flat_map(|line| match sent_attachment(line) {
                    Some(file) => file.name.split_whitespace(),
                    None => line.split_whitespace(),
                })
                .collect::<Vec<_>>()
                .join(" ");
            (!label.is_empty()).then(|| SentPrompt {
                row: index + 1, // The loading row is the first child of the scroll box.
                label: label.into(),
                at: entry.ts.as_deref().and_then(parse_iso),
            })
        })
        .collect()
}

fn reading_prompt(
    sent: &[SentPrompt],
    scroll_top: Pixels,
    open: bool,
    row_edges: impl Fn(usize) -> (Pixels, Pixels),
) -> Option<usize> {
    if scroll_top <= px(0.) {
        return None;
    }
    let index = sent
        .partition_point(|item| row_edges(item.row).0 <= scroll_top + READING_LINE)
        .checked_sub(1)?;
    (open || row_edges(sent[index].row).1 < scroll_top).then_some(index)
}

fn render_sent_prompts(
    sent: Rc<[SentPrompt]>,
    clock: &Clock,
    detail: &Detail,
    open: bool,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    // The list says how long ago each was sent, as it is laid out after this.
    let now = clock.now;
    if open {
        for at in sent.iter().filter_map(|item| item.at) {
            clock.changes_at(relative_time_changes(at, now));
        }
    }
    let transcript = detail.scroll.clone();
    let list = detail.sent_prompts_scroll.clone();
    let root = cx.entity().downgrade();
    // The scroll handle has the current frame's row bounds only after the scroll box's prepaint.
    gpui::canvas(
        move |bounds, window, cx| {
            let viewport = transcript.bounds();
            let reading = reading_prompt(&sent, -transcript.offset().y, open, |row| {
                let row = transcript
                    .bounds_for_item(row)
                    .expect("sent prompt is a transcript row");
                (row.top() - viewport.top(), row.bottom() - viewport.top())
            });
            if reading.is_none() && open {
                let root = root.clone();
                cx.defer(move |cx| {
                    let _ = root.update(cx, |this, cx| {
                        if this.popover == Some(Popover::SentPrompts) {
                            this.close_popover(cx);
                        }
                    });
                });
            }
            let (said, shown) = pill_said(reading.map(|i| sent[i].label.clone()), window);
            // Shown only once it has come in.
            let active = reading.filter(|_| shown);

            let width = (bounds.size.width - px(24.)).clamp(px(0.), px(COLUMN - 48.));
            let row_height = (chat_px(32., scale) + px(12.)).max(px(44.));
            let list_height = (bounds.size.height - chat_px(20., scale) - px(54.)).clamp(px(0.), px(344.));
            let toggle_root = root.clone();
            let toggle_list = list.clone();
            // Drawn while it is hidden as well, for it to come in from there: it takes no pointer then.
            let pill = div()
                .id("sent-prompts-pill")
                .flex()
                .max_w_full()
                .h(chat_px(20., scale))
                .items_center()
                .gap_1p5()
                .px_2()
                .rounded_full()
                .border_1()
                .border_color(border())
                .bg(rgb(SURFACE))
                .shadow_lg()
                .text_size(chat_px(12., scale))
                .text_color(rgb(FOREGROUND))
                .when_some(active, |pill, active| {
                    let list_index = sent.len() - 1 - active;
                    pill.cursor_pointer()
                        .block_mouse_except_scroll()
                        .hover(|b| b.bg(rgb(SURFACE_HOVER)))
                        .on_click(move |_, _, cx| {
                            let _ = toggle_root.update(cx, |this, cx| {
                                this.toggle_popover(Popover::SentPrompts, cx);
                                if this.popover == Some(Popover::SentPrompts) {
                                    let centered = row_height * (list_index as f32 + 0.5) - list_height / 2.;
                                    toggle_list.set_offset(point(px(0.), -centered.max(px(0.))));
                                }
                            });
                        })
                })
                .child(icon("message-square", 12., rgb(MUTED_FG)).flex_none())
                .child(div().min_w_0().truncate().child(said))
                .child(div().flex_none().child(anim::chevron(
                    "sent-prompts-chevron",
                    Turn::Half,
                    open,
                    12.,
                    rgb(MUTED_FG),
                    Tween::TRANSITION,
                )))
                .with_transition(
                    "sent-prompts-fade",
                    if shown { 1. } else { 0. },
                    FADE,
                    |pill, opacity| pill.opacity(opacity),
                );
            let pill = div().flex().flex_col().max_w_full().child(pill).with_transition(
                "sent-prompts-rise",
                if shown { 0. } else { -4. },
                RISE,
                |pill, y| pill.relative().top(px(y)),
            );

            let mut overlay = div().w(width).flex().flex_col().items_center().gap_1p5().child(pill);
            if let Some(active) = active.filter(|_| open) {
                let dismiss_root = root.clone();
                // `animate-in fade-in-0 zoom-in-95`, as a menu of gasho-web comes in.
                let face = div()
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .bg(rgb(SURFACE))
                    .shadow_lg();
                overlay = overlay.child(enter::panel(
                    "sent-prompts-menu-enter",
                    div().w(width.min(px(576.))).flex().flex_col(),
                    face,
                    div()
                        .id("sent-prompts-menu")
                        .flex()
                        .flex_col()
                        .p_1p5()
                        // The face draws the border: this keeps its place.
                        .border_1()
                        .border_color(gpui::transparent_black())
                        .text_size(chat_px(12., scale))
                        .occlude()
                        .on_mouse_down_out(move |_, _, cx| {
                            let _ = dismiss_root.update(cx, |this, cx| this.dismiss_popover(cx));
                        })
                        .child(div().px_2().py_1().text_color(rgb(MUTED_FG)).child("送った文"))
                        .child(
                            div()
                                .id("sent-prompts-list")
                                .max_h(list_height)
                                .overflow_y_scroll()
                                .track_scroll(&list)
                                .children(sent.iter().enumerate().rev().map(|(index, item)| {
                                    let root = root.clone();
                                    let transcript = transcript.clone();
                                    let row = item.row;
                                    div()
                                        .id(("sent-prompt", row))
                                        .h(row_height)
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .px_2()
                                        .rounded(px(RADIUS_LG))
                                        .cursor_pointer()
                                        .when(index == active, |b| b.bg(rgb(SURFACE_RAISED)))
                                        .hover(|b| b.bg(rgb(SURFACE_HOVER)))
                                        .on_click(move |_, _, cx| {
                                            if let Some(row) = transcript.bounds_for_item(row) {
                                                let offset = transcript.bounds().top() + SENT_GAP - row.top();
                                                transcript.set_offset(point(px(0.), offset));
                                            }
                                            let _ = root.update(cx, |this, cx| this.close_popover(cx));
                                        })
                                        .child(div().flex_1().min_w_0().line_clamp(2).child(item.label.clone()))
                                        .children(item.at.map(|at| {
                                            div()
                                                .flex_none()
                                                .tabular_nums()
                                                .text_color(rgb(MUTED_FG))
                                                .child(relative_time(at, now))
                                        }))
                                })),
                        ),
                ));
            }
            let mut overlay = overlay.into_any_element();
            overlay.layout_as_root(
                size(AvailableSpace::Definite(width), AvailableSpace::MaxContent),
                window,
                cx,
            );
            let origin = point(bounds.left() + (bounds.size.width - width) / 2., bounds.top() + px(6.));
            window.defer_draw(overlay, origin, 1);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// What the pill over the conversation says, and whether it shows ([`pill_shown`]). It asks for the frame in which
/// it comes in.
fn pill_said(reading: Option<SharedString>, window: &mut Window) -> (SharedString, bool) {
    window.with_global_id("sent-prompts-said".into(), |id, window| {
        window.with_element_state(id, |said: Option<SharedString>, window| {
            let first = said.is_none();
            let (said, shown) = pill_shown(said, reading);
            if first && said.is_some() {
                window.request_animation_frame();
            }
            ((said.clone().unwrap_or_default(), shown), said.unwrap_or_default())
        })
    })
}

/// What the pill says, and whether it shows, from what it said in the last frame (`None` in the conversation's
/// first): the instruction `reading` is, or while the pill goes, the one it said last. gasho-web finds what is read
/// once the conversation is on screen, and its pill comes in then: here it is hidden in the conversation's first frame,
/// and the instruction it is to say (`Some`) comes in in the next.
fn pill_shown(said: Option<SharedString>, reading: Option<SharedString>) -> (Option<SharedString>, bool) {
    match (said, reading) {
        (None, reading) => (reading, false),
        (Some(_), Some(reading)) => (Some(reading), true),
        (Some(said), None) => (Some(said), false),
    }
}

/// The work going on, laid out and not drawn: what is drawn over it takes the bounds it is laid out at.
fn working_slot(work: &Working, now: f64, scale: f32, slot: WorkingSlot) -> impl IntoElement {
    div()
        .relative()
        .child(render_working(work, now, scale, Shown::Still).invisible())
        .child(
            gpui::canvas(move |bounds, _, _| slot.set(Some(bounds)), |_, (), _, _| {})
                .absolute()
                .inset_0(),
        )
}

/// Whether the work going on is drawn moving, or still, for the transcript to lay it out by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shown {
    Still,
    Moving,
}

/// The work going on, as gasho-web's Pondering draws it: a twinkling star, a word for it with light running over it,
/// how long it has gone on and the tokens it wrote, and the tool running now.
pub(super) fn render_working(work: &Working, now: f64, scale: f32, shown: Shown) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(
            div()
                .flex()
                .min_w_0()
                .items_baseline()
                .gap_2()
                .text_size(chat_px(14., scale))
                .child(pondering_star(shown))
                .child(pondering_word(format!("{}…", work.phrase.text).into(), shown))
                .when_some(work.meta(now), |b, meta| {
                    b.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(chat_px(12., scale))
                            .tabular_nums()
                            .text_color(rgb(MUTED_FG))
                            .child(format!("({meta})")),
                    )
                }),
        )
        .when_some(work.tool.clone(), |b, tool| {
            b.child(
                div()
                    .flex()
                    .min_w_0()
                    .gap_2()
                    .pl_7()
                    .text_size(chat_px(12., scale))
                    .text_color(rgb(MUTED_FG))
                    .child("⎿")
                    .child(div().min_w_0().truncate().font_family(MONO).child(tool)),
            )
        })
}

/// Claude's orange, of the star and the word (`.dark .pondering`), and the lighter orange of the light over the word.
const PONDERING_INK: u32 = 0xd77757;
const PONDERING_SHINE: u32 = 0xf6cbb7;

/// Claude Code's star, there and back (`.pondering-glyph`). ✳ asks for its text form (U+FE0E), not to be an emoji.
const STAR: [&str; 10] = ["·", "✢", "✳\u{fe0e}", "✶", "✻", "✽", "✻", "✶", "✳\u{fe0e}", "✢"];
/// The star stands still as ✻, as gasho-web draws it without motion.
const STILL_STAR: usize = 4;
/// A round of the star's frames (`pondering-frame 1.2s linear infinite`, each frame 120ms after the last).
const STAR_ROUND: Duration = Duration::from_millis(1200);

/// The frame of the star `delta` of the way through its round: each shows for a tenth of it.
fn star_frame(delta: f32) -> usize {
    ((delta * STAR.len() as f32) as usize).min(STAR.len() - 1)
}

/// The star, as wide whichever frame it shows (`w-[1.25rem]`).
fn pondering_star(shown: Shown) -> AnyElement {
    let star = |frame: usize| {
        div()
            .flex_none()
            .w(px(20.))
            .flex()
            .justify_center()
            .text_color(rgb(PONDERING_INK))
            .child(STAR[frame])
            .into_any_element()
    };
    match shown {
        Shown::Still => star(STILL_STAR),
        Shown::Moving => Motion::new("pondering-star", Animation::new(STAR_ROUND).repeat(), move |delta| {
            star(star_frame(delta))
        })
        .into_any_element(),
    }
}

/// A round of the light over the word (`pondering-shine 2.2s linear infinite`).
const SHINE_ROUND: Duration = Duration::from_millis(2200);
/// How far either side of its middle the light reaches, of the word's width.
const SHINE_REACH: f32 = 0.25;

/// How lit the word is `x` of the way across it, `phase` of the way through a round of the light: 0 in ink, 1 at the
/// light's middle. gasho-web fills the word with a gradient 2.5 times its width, ink to 40%, light at 50% and ink from
/// 60%, which slides from its right end at the word's right to its left end at the word's left
/// (`background-position` 100% → 0%): the light's middle goes from a quarter of the width before the word to a quarter
/// after it, and lights a quarter of the width on either side.
fn shine_at(phase: f32, x: f32) -> f32 {
    (1. - (x - shine_middle(phase)).abs() / SHINE_REACH).max(0.)
}

/// Where the light's middle is, of the word's width from its left, `phase` of the way through a round.
fn shine_middle(phase: f32) -> f32 {
    -SHINE_REACH + (1. + 2. * SHINE_REACH) * phase
}

/// The word's color where it is `lit`, between the gradient's stops as CSS takes it: straight across sRGB.
fn shine_color(lit: f32) -> Hsla {
    let (ink, shine) = (rgb(PONDERING_INK), rgb(PONDERING_SHINE));
    Rgba {
        r: ink.r + (shine.r - ink.r) * lit,
        g: ink.g + (shine.g - ink.g) * lit,
        b: ink.b + (shine.b - ink.b) * lit,
        a: 1.,
    }
    .into()
}

/// The word for the work, with the light running over it from left to right (`.pondering-phrase`).
fn pondering_word(word: SharedString, shown: Shown) -> AnyElement {
    match shown {
        Shown::Still => div()
            .flex_none()
            .text_color(rgb(PONDERING_INK))
            .child(word)
            .into_any_element(),
        Shown::Moving => Motion::new("pondering-shine", Animation::new(SHINE_ROUND).repeat(), move |phase| {
            let painted = word.clone();
            div()
                .relative()
                .flex_none()
                .child(div().invisible().child(word.clone()))
                .child(
                    gpui::canvas(
                        |_, _, _| {},
                        move |bounds, (), window, cx| paint_shine(&painted, bounds, phase, window, cx),
                    )
                    .absolute()
                    .inset_0(),
                )
                .into_any_element()
        })
        .into_any_element(),
    }
}

/// Paints `word`, laid out at `bounds`, `phase` of the way through a round of the light. CSS fills the text with the
/// gradient; gpui paints a run of text in one color, so the light is painted a pixel wide strip at a time, each cut to
/// its strip and in its color, and the ink on either side of it in one strip each.
fn paint_shine(word: &SharedString, bounds: Bounds<Pixels>, phase: f32, window: &mut Window, cx: &mut App) {
    let style = window.text_style();
    let rem = window.rem_size();
    let font_size = style.font_size.to_pixels(rem);
    let line_height = style.line_height_in_pixels(rem);
    let clip = window.content_mask().bounds;
    let paint = |from: Pixels, to: Pixels, color: Hsla, window: &mut Window, cx: &mut App| {
        if to <= from {
            return;
        }
        let run = TextRun {
            color,
            ..style.to_run(word.len())
        };
        let line = window.text_system().shape_line(word.clone(), font_size, &[run], None);
        let strip = Bounds::from_corners(point(from, clip.top()), point(to, clip.bottom()));
        window
            .with_content_mask(Some(ContentMask { bounds: strip }), |window| {
                line.paint(bounds.origin, line_height, window, cx)
            })
            .ok();
    };
    let width = f32::from(bounds.size.width);
    let middle = shine_middle(phase);
    let across = |x: f32| bounds.left() + px(width * x.clamp(0., 1.));
    let (lit_from, lit_to) = (across(middle - SHINE_REACH), across(middle + SHINE_REACH));
    let ink = shine_color(0.);
    paint(clip.left(), lit_from, ink, window, cx);
    paint(lit_to, clip.right(), ink, window, cx);
    let mut x = lit_from;
    while x < lit_to {
        let next = (x + px(1.)).min(lit_to);
        let lit = shine_at(phase, f32::from((x + next) / 2. - bounds.left()) / width);
        paint(x, next, shine_color(lit), window, cx);
        x = next;
    }
}

// The new row bounds must be available before the scroll view prepaints its children and hitboxes.
struct AnchorElement {
    child: AnyElement,
    layout: Rc<Cell<Option<LayoutId>>>,
    restore: Option<(ScrollHandle, Pixels)>,
}

impl IntoElement for AnchorElement {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for AnchorElement {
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
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = self.child.request_layout(window, cx);
        if self.restore.is_none() {
            self.layout.set(Some(id));
        }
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
    ) {
        if let Some((scroll, top)) = &self.restore
            && let Some(id) = self.layout.get()
        {
            let mut offset = scroll.offset();
            offset.y = bounds.top() + *top - window.layout_bounds(id).top();
            scroll.set_offset(offset);
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// A row of the transcript's column: as wide as the pane, at most [`COLUMN`].
// Wrapping in a full-width centered row lets Taffy clamp the inner column to `COLUMN` before measuring its height.
pub(super) fn column(content: impl IntoElement) -> gpui::Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .child(div().flex_1().min_w_0().max_w(px(COLUMN)).px_6().child(content))
}

/// A small round button of words, for loading the transcript.
fn pill_button(id: &'static str, label: &'static str, scale: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .whitespace_nowrap()
        .px(px(10.))
        .py(px(2.))
        .rounded_full()
        .border_1()
        .border_color(border())
        .text_size(chat_px(12., scale))
        .text_color(rgb(MUTED_FG))
        .cursor_pointer()
        .hover(|b| b.text_color(rgb(FOREGROUND)))
        .child(label)
}

/// What a block is known by among the folds the user opened or closed: its place in the whole transcript, which
/// tells apart even the entries with no `uuid` and the results with no `toolUseId`.
pub(super) fn fold_key(number: u64, index: usize) -> String {
    format!("{number}-{index}")
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_item(
    item: &Item,
    number: u64,
    entries: &[TranscriptEntry],
    start: u64,
    clock: &Clock,
    detail: &Detail,
    files: Files,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let key_of = |call: &Call| fold_key(start + call.at.entry as u64, call.at.block);
    match item {
        Item::Message { entry, blocks } => {
            render_message(&entries[*entry], blocks, number, clock, detail, files, scale, cx)
        }
        Item::SingleTool(call) => tool_fold(call, &key_of(call), entries, false, detail, scale, cx).into_any_element(),
        Item::ToolRun { calls, error_count, .. } => {
            tools_fold(calls, *error_count, entries, start, detail, scale, cx).into_any_element()
        }
        Item::SentFiles(at) => match &entries[at.entry].blocks[at.block] {
            TranscriptBlock::ToolUse { sent: Some(sent), .. } => {
                render_sent(&fold_key(number, at.block), sent, detail, files.online, scale, cx).into_any_element()
            }
            _ => div().into_any_element(),
        },
        Item::OrphanResult(at) => match &entries[at.entry].blocks[at.block] {
            TranscriptBlock::ToolResult { content, is_error, .. } => {
                let key = fold_key(number, at.block);
                let open = *is_error != detail.toggled.contains(&key);
                fold_box(
                    &key,
                    open,
                    false,
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_2()
                        .child(icon("wrench", 14., rgb(if *is_error { DESTRUCTIVE } else { MUTED_FG })))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .when(*is_error, |b| b.text_color(rgb(DESTRUCTIVE)))
                                .child(if *is_error { "エラー" } else { "ツールの結果" }),
                        ),
                    vec![(if *is_error { "エラー" } else { "結果" }, content.as_str(), *is_error)],
                    scale,
                    cx,
                )
                .into_any_element()
            }
            _ => div().into_any_element(),
        },
        Item::Shell { entry, command, output } => shell_card(
            format!("shell-output-{number}").into(),
            command.as_deref(),
            output.as_ref(),
            time_of(&entries[*entry], clock),
            scale,
        )
        .into_any_element(),
        Item::Compaction { summary, .. } => render_compaction(number, summary.as_deref(), detail, scale, cx),
    }
}

/// How long ago an entry was recorded.
pub(super) fn time_of(entry: &TranscriptEntry, clock: &Clock) -> Option<String> {
    entry.ts.as_deref().and_then(parse_iso).map(|at| clock.relative(at))
}

#[allow(clippy::too_many_arguments)]
fn render_message(
    entry: &TranscriptEntry,
    blocks: &[usize],
    number: u64,
    clock: &Clock,
    detail: &Detail,
    files: Files,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let shown = blocks.iter().map(|&b| (b, &entry.blocks[b]));
    let body = |key: String| {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(shown.clone().filter_map(move |(b, block)| {
                match block {
                    // The files sent from Gasho are in the user's text, which no one else's has.
                    TranscriptBlock::Text { text } if entry.role != TranscriptRole::Assistant => {
                        Some(user_text(&format!("{key}-{b}"), text, detail, files, scale, cx))
                    }
                    TranscriptBlock::Text { text } => Some(
                        reply_body(
                            &format!("{key}-{b}"),
                            &detail.transcript_cache.markdown(text),
                            detail,
                            scale,
                            cx,
                        )
                        .into_any_element(),
                    ),
                    TranscriptBlock::Image => Some(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_size(chat_px(12., scale))
                            .text_color(rgb(MUTED_FG))
                            .child(icon("image", 14., rgb(MUTED_FG)))
                            .child("画像")
                            .into_any_element(),
                    ),
                    _ => None,
                }
            }))
    };
    let interrupted = entry.interrupted.then(|| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .text_size(chat_px(12., scale))
            .text_color(rgb(AMBER_400))
            .child(icon("triangle-alert", 14., rgb(AMBER_400)))
            .child("割り込まれました")
            .children(time_of(entry, clock).map(|t| div().text_color(rgb(MUTED_FG)).child(t)))
    });
    let key = format!("md-{number}");
    match entry.role {
        TranscriptRole::User if !blocks.is_empty() => div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                // Left padding of 15% fixes the column container's inner width to 85% on every pass, so height
                // measurement and final paint wrap at the same width while short bubbles shrink to content on the right.
                div().w_full().pl(relative(0.15)).flex().flex_col().items_end().child(
                    div()
                        .max_w_full()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .px(px(14.))
                        .py(px(10.))
                        .rounded(px(16.))
                        .rounded_br(px(6.))
                        .bg(bubble_ground())
                        .text_size(chat_px(14., scale))
                        .child(body(key))
                        .children(time_of(entry, clock).map(|t| {
                            div()
                                .flex()
                                .justify_end()
                                .text_size(chat_px(10., scale))
                                .text_color(rgb(MUTED_FG))
                                .child(div().whitespace_nowrap().child(t))
                        })),
                ),
            )
            .children(interrupted)
            .into_any_element(),
        TranscriptRole::System | TranscriptRole::Unknown => div()
            .flex()
            .flex_col()
            .gap_2()
            .text_size(chat_px(12., scale))
            .italic()
            .text_color(rgb(MUTED_FG))
            .child(body(key))
            .children(interrupted)
            .into_any_element(),
        _ => div()
            .flex()
            .flex_col()
            .gap_2()
            .text_size(chat_px(14., scale))
            .child(body(key))
            .children(interrupted)
            .into_any_element(),
    }
}

/// What the user typed, as Markdown, with the files sent from Gasho as chips in their places, as gasho-web's
/// `UserText`: with the Beta feature attachment-thumbnails, an image as a small picture of it.
pub(super) fn user_text(
    key: &str,
    text: &str,
    detail: &Detail,
    files: Files,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(message_parts(text).into_iter().enumerate().map(|(i, part)| {
            // The first part keeps the key the whole text had, and the code blocks in it what was copied.
            let key = if i == 0 { key.to_owned() } else { format!("{key}-{i}") };
            match part {
                MessagePart::Text(typed) => {
                    markdown_body(&key, &detail.transcript_cache.markdown(&typed), detail, scale, cx).into_any_element()
                }
                MessagePart::Files(sent) => div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(6.))
                    .children(sent.into_iter().enumerate().map(|(j, file)| {
                        let id = format!("attachment-{key}-{j}");
                        match attachment_shown(file.name, detail.media.get(file.path), files) {
                            AttachmentShown::Chip => {
                                attachment_chip(&id, file.path, file.name, scale, cx).into_any_element()
                            }
                            shown => attachment_thumbnail(&id, file.path, file.name, shown, scale, cx),
                        }
                    }))
                    .into_any_element(),
            }
        }))
        .into_any_element()
}

/// How a file the user sent is shown in its message.
enum AttachmentShown {
    /// By its name, as without the Beta feature attachment-thumbnails.
    Chip,
    /// An empty box of the picture's size, while the image is read: the conversation does not move when it comes.
    Reading,
    Picture(Arc<gpui::RenderImage>),
}

/// An image as a small picture while the Beta feature attachment-thumbnails is on and the working server is connected:
/// read, or being read or about to be. Its chip again while the server is away or when it could not be read or shown,
/// as gasho-web's `AttachmentChip` falls back to it; the chip still opens what was read.
fn attachment_shown(name: &str, entry: Option<&MediaEntry>, files: Files) -> AttachmentShown {
    if !files.thumbnails || !files.online || !is_attached_image(name) {
        return AttachmentShown::Chip;
    }
    match entry {
        Some(MediaEntry::Loaded(image)) => AttachmentShown::Picture(image.clone()),
        None | Some(MediaEntry::Loading(_)) => AttachmentShown::Reading,
        Some(MediaEntry::Failed(_) | MediaEntry::Unsupported(_)) => AttachmentShown::Chip,
    }
}

/// An image the user sent as a small picture (gasho-web's `h-24 w-32`), cut to its box. It opens over the whole window,
/// to be zoomed, as its chip does.
fn attachment_thumbnail(
    id: &str,
    path: &str,
    name: &str,
    shown: AttachmentShown,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let open = open_attachment(path, name);
    div()
        .id(SharedString::from(id.to_owned()))
        .flex_none()
        .w(chat_px(128., scale))
        .h(chat_px(96., scale))
        .overflow_hidden()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(rgba(0xffffff18))
        .bg(rgba(0xffffff0f))
        .cursor_pointer()
        .hover(|b| b.border_color(rgba(0xffffff33)))
        .when_some(
            match shown {
                AttachmentShown::Picture(image) => Some(image),
                _ => None,
            },
            |b, image| b.child(img(image).size_full().object_fit(ObjectFit::Cover)),
        )
        .on_click(cx.listener(move |this, _, _, cx| open(this, cx)))
        .into_any_element()
}

/// What a click on an image the user sent does, from its picture or its chip: it opens over the whole window. Apart
/// from the click, which needs a window, so that a test can do what a click does.
fn open_attachment(path: &str, name: &str) -> impl Fn(&mut Root, &mut Context<Root>) + 'static {
    let (path, name) = (path.to_owned(), name.to_owned());
    move |root, cx| root.open_attached_image(path.clone(), name.clone(), cx)
}

/// A file the user sent, by its name. An image opens over the whole window, to be zoomed; the other files do nothing.
fn attachment_chip(id: &str, path: &str, name: &str, scale: f32, cx: &Context<Root>) -> impl IntoElement + use<> {
    let image = is_attached_image(name);
    let open = open_attachment(path, name);
    div()
        .id(SharedString::from(id.to_owned()))
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .gap(px(6.))
        .px_2()
        .py_1()
        .rounded(px(RADIUS_MD))
        .bg(rgba(0xffffff0f))
        .text_size(chat_px(12., scale))
        .child(icon("paperclip", 14., rgb(FOREGROUND)))
        .child(div().min_w_0().truncate().child(name.to_owned()))
        .when(image, |b| {
            b.cursor_pointer()
                .hover(|b| b.bg(rgba(0xffffff1a)))
                .on_click(cx.listener(move |this, _, _, cx| open(this, cx)))
        })
}

/// An input sent and not in the transcript yet.
fn render_pending(pending: &Pending, scale: f32) -> AnyElement {
    let shell = transcript_group::is_shell_input(&pending.text);
    let state = match (pending.state, shell) {
        (PendingState::Queued, true) => "送信待ち（作業が終わったら実行します）",
        (PendingState::Queued, false) => "送信待ち（作業が終わったら送ります）",
        (PendingState::Sent, true) => "実行中…",
        (PendingState::Sent, false) if pending.while_working => "送信待ち（今の手順が終わったら届きます）",
        _ => "送信中…",
    };
    if shell {
        let command = pending.text.trim_start().trim_start_matches('!').trim_start();
        return shell_card(
            "shell-pending".into(),
            Some(command),
            None,
            Some(state.to_owned()),
            scale,
        )
        .into_any_element();
    }
    div()
        .w_full()
        .pl(relative(0.15))
        .flex()
        .flex_col()
        .items_end()
        .child(
            div()
                .max_w_full()
                .flex()
                .flex_col()
                .gap_2()
                .px(px(14.))
                .py(px(10.))
                .rounded(px(16.))
                .rounded_br(px(6.))
                .bg(bubble_ground())
                .text_size(chat_px(14., scale))
                .when(!pending.text.is_empty(), |b| {
                    b.child(div().min_w_0().child(pending.text.clone()))
                })
                .when(!pending.files.is_empty(), |b| {
                    b.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.))
                            .children(pending.files.iter().map(|name| {
                                div()
                                    .flex()
                                    .flex_none()
                                    .max_w_full()
                                    .items_center()
                                    .gap(px(6.))
                                    .px_2()
                                    .py_1()
                                    .rounded(px(RADIUS_MD))
                                    .border_1()
                                    .border_color(fold_border())
                                    .bg(rgba(0xffffff0f))
                                    .text_size(chat_px(12., scale))
                                    .child(icon("file-text", 14., rgb(FOREGROUND)))
                                    .child(div().min_w_0().truncate().child(name.clone()))
                            })),
                    )
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .text_size(chat_px(10., scale))
                        .text_color(rgb(MUTED_FG))
                        .child(div().min_w_0().text_right().child(state)),
                ),
        )
        .into_any_element()
}

/// A command run in Claude Code's shell mode ("!") on the person's side, and what it printed under it.
/// `key` tells the card's output from that of the others, so that each keeps its own scroll.
fn shell_card(
    key: SharedString,
    command: Option<&str>,
    output: Option<&ShellOutput>,
    footer: Option<String>,
    scale: f32,
) -> impl IntoElement + use<> {
    let command = command.map(str::to_owned);
    let output = output.cloned();
    div().w_full().pl(relative(0.15)).flex().flex_col().items_end().child(
        div()
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .rounded_br(px(6.))
            .border_1()
            .border_color(alpha(AMBER_400, 0x66))
            .bg(bubble_ground())
            .text_size(chat_px(14., scale))
            .when_some(command, |b, command| {
                b.child(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .px(px(14.))
                        .py(px(10.))
                        .font_family(MONO)
                        .text_size(chat_px(13., scale))
                        .child(
                            div()
                                .flex_none()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(AMBER_400))
                                .child("!"),
                        )
                        .child(div().flex_1().min_w_0().child(mono_text(command))),
                )
            })
            .when_some(output, |b, output| {
                b.child(
                    div()
                        .id(key)
                        .max_h(px(320.))
                        .overflow_y_scroll()
                        .px(px(14.))
                        .py_2()
                        .border_t_1()
                        .border_color(fold_border())
                        .bg(rgba(0x0000004d))
                        .font_family(MONO)
                        .text_size(chat_px(12., scale))
                        .text_color(rgba(0xfafafacc))
                        .when(!output.stdout.is_empty(), |b| {
                            b.child(div().child(mono_text(output.stdout.clone())))
                        })
                        .when(!output.stderr.is_empty(), |b| {
                            b.child(div().text_color(rgb(RED_300)).child(mono_text(output.stderr.clone())))
                        })
                        .when(output.stdout.is_empty() && output.stderr.is_empty(), |b| {
                            b.child(div().text_color(rgb(MUTED_FG)).child("（出力なし）"))
                        }),
                )
            })
            .when_some(footer, |b, footer| {
                b.child(
                    div()
                        .flex()
                        .justify_end()
                        .px(px(14.))
                        .pt_1()
                        .pb_2()
                        .text_size(chat_px(10., scale))
                        .text_color(rgb(MUTED_FG))
                        .child(footer),
                )
            }),
    )
}

/// Where Claude Code summarized the conversation: a line with its words, which opens on the summary.
fn render_compaction(
    number: u64,
    summary: Option<&str>,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let key = format!("compaction-{number}");
    let open = detail.toggled.contains(&key);
    let line = || div().h(px(1.)).flex_1().bg(fold_border());
    let toggle = key.clone();
    let summary = summary.filter(|s| !s.trim().is_empty());
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .id(SharedString::from(key.clone()))
                .flex()
                .items_center()
                .gap_3()
                .py_1()
                .text_size(chat_px(12., scale))
                .text_color(rgb(MUTED_FG))
                .when(summary.is_some(), |b| {
                    b.cursor_pointer()
                        .hover(|b| b.text_color(rgb(FOREGROUND)))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&toggle, cx)))
                })
                .child(line())
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(icon("fold-vertical", 14., rgb(MUTED_FG)))
                        .child("会話を要約しました")
                        .when(summary.is_some(), |b| b.child(fold_chevron(open))),
                )
                .child(line()),
        )
        .when_some(summary.filter(|_| open), |b, summary| {
            b.child(
                div()
                    .id(SharedString::from(format!("{key}-body")))
                    .max_h(px(384.))
                    .overflow_y_scroll()
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(fold_border())
                    .bg(fold_ground())
                    .text_size(chat_px(12., scale))
                    .text_color(rgba(0xfafafacc))
                    .child(markdown_body(
                        &format!("{key}-md"),
                        &detail.transcript_cache.markdown(summary),
                        detail,
                        scale,
                        cx,
                    )),
            )
        })
        .into_any_element()
}

/// The name and the summary of a tool call, in monospace.
fn tool_label(name: &str, summary: Option<&str>) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_2()
        .font_family(MONO)
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(0xfafafae6))
                .child(name.to_owned()),
        )
        .when_some(summary.map(|s| clip(s, 200)), |b, summary| {
            b.child(div().flex_1().min_w_0().truncate().child(mono_text(summary)))
        })
}

fn call_parts<'a>(call: &Call, entries: &'a [TranscriptEntry]) -> Option<(&'a str, Option<&'a str>, &'a str)> {
    match &entries[call.at.entry].blocks[call.at.block] {
        TranscriptBlock::ToolUse {
            name, input, summary, ..
        } => Some((name, summary.as_deref(), input)),
        _ => None,
    }
}

fn result_of<'a>(call: &Call, entries: &'a [TranscriptEntry]) -> Option<&'a str> {
    let at = call.result?;
    match &entries[at.entry].blocks[at.block] {
        TranscriptBlock::ToolResult { content, .. } => Some(content),
        _ => None,
    }
}

/// The labelled parts a tool call opens on: its input and its result.
fn call_body<'a>(call: &Call, input: &'a str, entries: &'a [TranscriptEntry]) -> Vec<(&'static str, &'a str, bool)> {
    let mut parts = vec![("入力", input, false)];
    if let Some(content) = result_of(call, entries) {
        parts.push((if call.is_error { "エラー" } else { "結果" }, content, call.is_error));
    }
    parts
}

/// A tool call alone, in one line that a click opens on its input and its result.
fn tool_fold(
    call: &Call,
    key: &str,
    entries: &[TranscriptEntry],
    nested: bool,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let (name, summary, input) = call_parts(call, entries).unwrap_or(("", None, ""));
    let open = detail.toggled.contains(key);
    let title = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_2()
        .when(!nested, |b| {
            b.child(icon(
                "wrench",
                14.,
                rgb(if call.is_error { DESTRUCTIVE } else { MUTED_FG }),
            ))
        })
        .child(tool_label(name, summary))
        .when(call.is_error, |b| {
            b.child(div().ml_auto().flex_none().text_color(rgb(DESTRUCTIVE)).child("エラー"))
        });
    fold_box(key, open, nested, title, call_body(call, input, entries), scale, cx)
}

/// Tool calls in a row: how many, with the latest while it is closed, opening on each of them.
fn tools_fold(
    calls: &[Call],
    errors: usize,
    entries: &[TranscriptEntry],
    start: u64,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let first = calls.first().map_or(0, |c| start + c.at.entry as u64);
    let key = format!("tools-{first}-{}", calls.first().map_or(0, |c| c.at.block));
    let open = detail.toggled.contains(&key);
    let latest = calls.last().and_then(|c| call_parts(c, entries));
    let toggle = key.clone();
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(fold_border())
        .bg(fold_ground())
        .text_size(chat_px(12., scale))
        .child(
            div()
                .id(SharedString::from(key.clone()))
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .py(px(6.))
                .text_color(rgb(MUTED_FG))
                .cursor_pointer()
                .hover(|b| b.text_color(rgb(FOREGROUND)))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&toggle, cx)))
                .child(fold_chevron(open))
                .child(icon(
                    "wrench",
                    14.,
                    rgb(if errors > 0 { DESTRUCTIVE } else { MUTED_FG }),
                ))
                .child(
                    div()
                        .flex_none()
                        .tabular_nums()
                        .child(format!("ツール {} 回", calls.len())),
                )
                .when_some(latest.filter(|_| !open), |b, (name, summary, _)| {
                    b.child(div().min_w_0().flex_1().child(tool_label(name, summary)))
                })
                .when(errors > 0, |b| {
                    b.child(
                        div()
                            .ml_auto()
                            .flex_none()
                            .text_color(rgb(DESTRUCTIVE))
                            .child(format!("エラー {errors} 回")),
                    )
                }),
        )
        .when(open, |b| {
            b.children(calls.iter().map(|call| {
                let key = fold_key(start + call.at.entry as u64, call.at.block);
                tool_fold(call, &key, entries, true, detail, scale, cx)
            }))
        })
}

/// The chevron on a fold's line, turning a quarter as it opens (`transition-transform group-open:rotate-90`). It is
/// drawn in the line, which has the fold's id: its own id need not tell the folds apart.
fn fold_chevron(open: bool) -> impl IntoElement {
    anim::chevron(
        "fold-chevron",
        Turn::Quarter,
        open,
        14.,
        rgb(MUTED_FG),
        Tween::TRANSITION,
    )
}

/// A fold: its line, and when open, its labelled parts, each scrolled on its own.
fn fold_box(
    key: &str,
    open: bool,
    nested: bool,
    title: gpui::Div,
    parts: Vec<(&'static str, &str, bool)>,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let toggle = key.to_owned();
    let key = key.to_owned();
    div()
        .flex()
        .flex_col()
        .text_size(chat_px(12., scale))
        .when(nested, |b| b.border_t_1().border_color(fold_border()))
        .when(!nested, |b| {
            b.rounded(px(RADIUS_MD))
                .border_1()
                .border_color(fold_border())
                .bg(fold_ground())
        })
        .child(
            div()
                .id(SharedString::from(format!("fold-{key}")))
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .py(px(6.))
                .when(nested, |b| b.pl(px(32.)))
                .text_color(rgb(MUTED_FG))
                .cursor_pointer()
                .hover(|b| b.text_color(rgb(FOREGROUND)))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&toggle, cx)))
                .child(fold_chevron(open))
                .child(title),
        )
        .when(open, |b| {
            b.children(parts.into_iter().enumerate().map(|(i, (label, text, error))| {
                div()
                    .border_t_1()
                    .border_color(fold_border())
                    .when(nested, |b| b.ml(px(32.)))
                    .child(
                        div()
                            .px_3()
                            .pt_2()
                            .text_size(chat_px(10.5, scale))
                            .text_color(rgb(if error { DESTRUCTIVE } else { MUTED_FG }))
                            .child(label),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("fold-body-{key}-{i}")))
                            .max_h(px(320.))
                            .overflow_y_scroll()
                            .px_3()
                            .pt_1()
                            .pb_2()
                            .font_family(MONO)
                            .text_size(chat_px(11., scale))
                            .text_color(if error { rgb(DESTRUCTIVE) } else { rgba(0xfafafacc) })
                            // A very long output would take long to lay out; the start of it says what it was.
                            .child(mono_text(clip(text, 20_000))),
                    )
            }))
        })
}

pub(super) fn render_markdown(key: &str, text: &str, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    markdown_body(key, &detail.transcript_cache.basic_markdown(text), detail, 1., cx)
}

pub(super) fn markdown_body(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    md_body(key, blocks, false, detail, scale, cx)
}

/// An agent's reply: its `gasho-ui` blocks are titles and tables while the Beta feature reply-visuals is on.
pub(super) fn reply_body(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    md_body(key, blocks, true, detail, scale, cx)
}

fn md_body(
    key: &str,
    blocks: &[Block],
    reply: bool,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    div().min_w_0().flex().flex_col().gap_3().children(
        blocks
            .iter()
            .enumerate()
            .map(|(i, block)| render_md_block(&format!("{key}-{i}"), block, reply, detail, scale, cx)),
    )
}

fn render_md_block(
    key: &str,
    block: &Block,
    reply: bool,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    match block {
        Block::Paragraph(spans) => div()
            .min_w_0()
            .line_height(px(22. * scale))
            .child(styled(key, spans))
            .into_any_element(),
        Block::Heading { level, spans } => div()
            .min_w_0()
            .font_weight(FontWeight::SEMIBOLD)
            .map(|b| match level {
                1 => b.text_size(px(20. * scale)),
                2 => b.text_size(px(18. * scale)),
                _ => b.text_size(px(16. * scale)),
            })
            .child(styled(key, spans))
            .into_any_element(),
        Block::CodeBlock { lang, code } => {
            if reply && let Some(visual) = detail.transcript_cache.visual(lang.as_deref(), code) {
                return render_visual(key, &visual, code, detail, scale, cx);
            }
            let copied = detail.copied.as_deref() == Some(key);
            let (copy_key, copy_code) = (key.to_owned(), code.clone());
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .rounded(px(12.))
                .border_1()
                .border_color(border())
                .bg(rgb(CARD))
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_3()
                        .py_1()
                        .border_b_1()
                        .border_color(border())
                        .bg(rgb(SURFACE_RAISED))
                        .text_size(px(12. * scale))
                        .text_color(rgb(MUTED_FG))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(lang.clone().unwrap_or_else(|| "text".into())),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("copy-{key}")))
                                .flex_none()
                                .whitespace_nowrap()
                                .flex()
                                .items_center()
                                .gap_1()
                                .px_2()
                                .py(px(2.))
                                .rounded(px(RADIUS_SM))
                                .cursor_pointer()
                                .hover(|b| b.bg(rgb(SURFACE_HOVER)).text_color(rgb(FOREGROUND)))
                                .on_click(cx.listener(move |this, _, _, cx| this.copy_code(&copy_key, &copy_code, cx)))
                                .child(icon(if copied { "check" } else { "copy" }, 12., rgb(MUTED_FG)))
                                .child(if copied { "コピーしました" } else { "コピー" }),
                        ),
                )
                // Long lines wrap: the pane may be narrow.
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .font_family(MONO)
                        .text_size(px(12. * scale))
                        .line_height(px(18. * scale))
                        .text_color(rgb(FOREGROUND))
                        .child(mono_text(code.clone())),
                )
                .into_any_element()
        }
        Block::List { ordered, items } => div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .children(items.iter().enumerate().map(|(i, item)| {
                let mark = match (ordered, item.number) {
                    (true, Some(n)) => format!("{n}."),
                    _ => "•".to_owned(),
                };
                let (marker, spans) = match item.spans.split_first() {
                    Some((Inline::TaskMarker(true), rest)) => ("☑".to_owned(), rest),
                    Some((Inline::TaskMarker(false), rest)) => ("☐".to_owned(), rest),
                    _ => (mark, item.spans.as_slice()),
                };
                div()
                    .flex()
                    .gap_2()
                    .pl(px(16. * item.depth.min(6) as f32))
                    .child(div().flex_none().min_w(px(16.)).text_color(rgb(MUTED_FG)).child(marker))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(styled(&format!("{key}-item-{i}"), spans)),
                    )
            }))
            .into_any_element(),
        Block::Table { alignments, rows } => div()
            .id(SharedString::from(format!("{key}-table")))
            .min_w_0()
            .overflow_x_scroll()
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(border())
            .child(
                div()
                    .min_w(px(120. * scale * alignments.len() as f32))
                    .flex()
                    .flex_col()
                    .text_size(px(13. * scale))
                    .children(rows.iter().enumerate().map(|(row, cells)| {
                        div()
                            .flex()
                            .when(row == 0, |b| {
                                b.bg(rgb(SURFACE_RAISED)).font_weight(FontWeight::SEMIBOLD)
                            })
                            .when(row + 1 < rows.len(), |b| b.border_b_1().border_color(border()))
                            .children(cells.iter().zip(alignments).enumerate().map(|(col, (spans, align))| {
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .px_2()
                                    .py_1()
                                    .when(col + 1 < alignments.len(), |b| b.border_r_1().border_color(border()))
                                    .text_align(match align {
                                        Alignment::Left => TextAlign::Left,
                                        Alignment::Center => TextAlign::Center,
                                        Alignment::Right => TextAlign::Right,
                                    })
                                    .child(styled(&format!("{key}-cell-{row}-{col}"), spans))
                            }))
                    })),
            )
            .into_any_element(),
        Block::Quote(blocks) => div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .pl_3()
            .border_l_2()
            .border_color(border_hover())
            .text_color(rgb(MUTED_FG))
            .children(
                blocks
                    .iter()
                    .enumerate()
                    .map(|(i, b)| render_md_block(&format!("{key}-{i}"), b, reply, detail, scale, cx)),
            )
            .into_any_element(),
    }
}

/// A `gasho-ui` block as its title, caption and table, where it came from, and that the Web screen draws the chart.
fn render_visual(
    key: &str,
    visual: &Visual,
    code: &str,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let copied = detail.copied.as_deref() == Some(key);
    let (copy_key, copy_code) = (key.to_owned(), code.to_owned());
    let table = &visual.table;
    let columns = table.head.len().max(1);
    let row = |cells: &[String], head: bool, last: bool| {
        div()
            .flex()
            .when(head, |b| b.bg(rgb(SURFACE_RAISED)).font_weight(FontWeight::SEMIBOLD))
            .when(!last, |b| b.border_b_1().border_color(border()))
            .children(cells.iter().enumerate().map(|(col, cell)| {
                div()
                    .flex_1()
                    .min_w_0()
                    .px_2()
                    .py_1()
                    .when(col + 1 < columns, |b| b.border_r_1().border_color(border()))
                    .when(table.numeric.get(col) == Some(&true), |b| {
                        b.text_align(TextAlign::Right).when(!head, |b| b.tabular_nums())
                    })
                    .child(cell.clone())
            }))
    };
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(12.))
        .border_1()
        .border_color(border())
        .bg(rgb(CARD))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .px_3()
                .py_2()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14. * scale))
                        .text_color(rgb(FOREGROUND))
                        .child(visual.title.clone()),
                )
                .when_some(visual.caption.clone(), |b, caption| {
                    b.child(
                        div()
                            .text_size(px(12. * scale))
                            .text_color(rgb(MUTED_FG))
                            .child(caption),
                    )
                }),
        )
        .child(
            div()
                .id(SharedString::from(format!("{key}-visual")))
                .min_w_0()
                .overflow_x_scroll()
                .border_t_1()
                .border_color(border())
                .child(
                    div()
                        .min_w(px(96. * scale * columns as f32))
                        .flex()
                        .flex_col()
                        .text_size(px(13. * scale))
                        .text_color(rgb(FOREGROUND))
                        .child(row(&table.head, true, table.rows.is_empty()))
                        .children(
                            table
                                .rows
                                .iter()
                                .enumerate()
                                .map(|(i, cells)| row(cells, false, i + 1 == table.rows.len())),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .px_3()
                .py_2()
                .border_t_1()
                .border_color(border())
                .bg(rgb(SURFACE_RAISED))
                .text_size(px(12. * scale))
                .text_color(rgb(MUTED_FG))
                .when_some(table.note.clone(), |b, note| b.child(note))
                .when_some(visual.source.clone(), |b, source| {
                    b.child(format!("出どころ：{source}"))
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(reply_visual::WEB_NOTICE))
                        .child(
                            div()
                                .id(SharedString::from(format!("copy-{key}")))
                                .flex_none()
                                .whitespace_nowrap()
                                .flex()
                                .items_center()
                                .gap_1()
                                .px_2()
                                .py(px(2.))
                                .rounded(px(RADIUS_SM))
                                .cursor_pointer()
                                .hover(|b| b.bg(rgb(SURFACE_HOVER)).text_color(rgb(FOREGROUND)))
                                .on_click(cx.listener(move |this, _, _, cx| this.copy_code(&copy_key, &copy_code, cx)))
                                .child(icon(if copied { "check" } else { "copy" }, 12., rgb(MUTED_FG)))
                                .child(if copied {
                                    "コピーしました"
                                } else {
                                    "JSON をコピー"
                                }),
                        ),
                ),
        )
        .into_any_element()
}

/// GPUI wraps the whole line and uses the same byte ranges to draw marks and hit-test links.
fn styled(key: &str, spans: &[Inline]) -> AnyElement {
    let mut runs = InlineRuns::default();
    runs.append(spans, HighlightStyle::default());
    let text = StyledText::new(runs.text).with_highlights(runs.highlights);
    if runs.links.is_empty() {
        return text.into_any_element();
    }
    let (ranges, urls): (Vec<_>, Vec<_>) = runs.links.into_iter().unzip();
    InteractiveText::new(SharedString::from(format!("{key}-links")), text)
        .on_click(ranges, move |i, _, cx| cx.open_url(&urls[i]))
        .into_any_element()
}

#[derive(Default)]
struct InlineRuns {
    text: String,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    links: Vec<(Range<usize>, String)>,
}

impl InlineRuns {
    fn append(&mut self, spans: &[Inline], inherited: HighlightStyle) {
        for span in spans {
            let start = self.text.len();
            let mut style = inherited;
            let text = match span {
                Inline::Text(text) => text,
                Inline::Code(text) => {
                    style.color = Some(rgb(FOREGROUND).into());
                    style.background_color = Some(rgba(0xffffff14).into());
                    text
                }
                Inline::Bold(text) => {
                    style.font_weight = Some(FontWeight::SEMIBOLD);
                    text
                }
                Inline::Strong(children) => {
                    style.font_weight = Some(FontWeight::SEMIBOLD);
                    self.append(children, style);
                    continue;
                }
                Inline::Italic(children) => {
                    style.font_style = Some(FontStyle::Italic);
                    self.append(children, style);
                    continue;
                }
                Inline::Strike(children) => {
                    style.strikethrough = Some(StrikethroughStyle {
                        thickness: px(1.),
                        color: None,
                    });
                    style.color = Some(rgb(MUTED_FG).into());
                    self.append(children, style);
                    continue;
                }
                Inline::Link { label, url } => {
                    style.underline = Some(UnderlineStyle {
                        thickness: px(1.),
                        ..UnderlineStyle::default()
                    });
                    self.append(label, style);
                    if start < self.text.len() && conversation_url(url) {
                        self.links.push((start..self.text.len(), url.clone()));
                    }
                    continue;
                }
                Inline::TaskMarker(_) => continue,
            };
            self.text.push_str(text);
            if start < self.text.len() && style != HighlightStyle::default() {
                self.highlights.push((start..self.text.len(), style));
            }
        }
    }
}

fn conversation_url(url: &str) -> bool {
    // Transcript text can provide a URL to the OS, but only for the protocols allowed by the Web conversation.
    let Some((scheme, destination)) = url.split_once(':') else {
        return false;
    };
    !url.contains(|c: char| c.is_control() || c.is_whitespace())
        && (scheme.eq_ignore_ascii_case("mailto") && !destination.is_empty()
            || (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
                && destination.strip_prefix("//").is_some_and(|host| !host.is_empty()))
}

/// The files Claude sent with SendUserFile: one image large, several in a grid, the rest as chips.
fn render_sent(
    key: &str,
    sent: &SentFiles,
    detail: &Detail,
    online: bool,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let images: Vec<&str> = sent
        .files
        .iter()
        .filter(|f| f.kind == SentFileKind::Image && !sent.attach)
        .map(|f| f.path.as_str())
        .collect();
    let shown_images: Vec<&str> = images
        .iter()
        .copied()
        .filter(|p| online || matches!(detail.media.get(*p), Some(MediaEntry::Loaded(_))))
        .collect();
    let unshown_images: Vec<_> = sent
        .files
        .iter()
        .filter(|f| {
            f.kind == SentFileKind::Image
                && !sent.attach
                && !online
                && !matches!(detail.media.get(f.path.as_str()), Some(MediaEntry::Loaded(_)))
        })
        .collect();
    let others: Vec<_> = sent
        .files
        .iter()
        .filter(|f| f.kind != SentFileKind::Image || sent.attach)
        .collect();
    // What the viewer goes through: the images already read (accessible even if the working server disconnects later).
    let viewable: Vec<String> = shown_images
        .iter()
        .filter(|p| matches!(detail.media.get(**p), Some(MediaEntry::Loaded(_))))
        .map(|p| (*p).to_owned())
        .collect();
    let picture = |i: usize, path: &str, cell: bool| {
        let index = viewable.iter().position(|v| v == path);
        render_image(
            &format!("{key}-{i}"),
            path,
            detail.media.get(path),
            cell,
            viewable.clone(),
            index,
            scale,
            cx,
        )
    };
    let has_saveable = !others.is_empty();
    let has_unloaded_images = !unshown_images.is_empty();
    let mut chips: Vec<_> = others;
    chips.extend(unshown_images);
    let offline_note = match (has_unloaded_images, has_saveable) {
        (true, true) => Some("working server がオフラインのため、画像の表示とファイルの保存ができません。"),
        (true, false) => Some("working server がオフラインのため、画像を表示できません。"),
        (false, true) => Some("working server がオフラインのため、ファイルを保存できません。"),
        (false, false) => None,
    };
    div()
        .flex()
        .flex_col()
        .gap_2()
        .when(!online, |b| {
            b.when_some(offline_note, |b, msg| {
                b.child(
                    div()
                        .text_size(chat_px(12., scale))
                        .text_color(rgb(MUTED_FG))
                        .child(msg),
                )
            })
        })
        .when(shown_images.len() == 1, |b| b.child(picture(0, shown_images[0], false)))
        .when(shown_images.len() > 1, |b| {
            b.child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap_2()
                    .children(shown_images.iter().enumerate().map(|(i, p)| picture(i, p, true))),
            )
        })
        .when(!chips.is_empty(), |b| {
            b.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.))
                    .children(chips.iter().enumerate().map(|(i, file)| {
                        let kind_icon = match file.kind {
                            SentFileKind::Image => "image",
                            SentFileKind::Video => "film",
                            SentFileKind::File => "file-text",
                        };
                        let saving = detail
                            .saving_file
                            .as_ref()
                            .is_some_and(|(_, p)| p.as_str() == file.path.as_str());
                        let can_save = online && detail.saving_file.is_none();
                        file_chip(
                            &format!("{key}-file-{i}"),
                            kind_icon,
                            &file.path,
                            can_save,
                            saving,
                            scale,
                            cx,
                        )
                    })),
            )
        })
        .when_some(sent.caption.clone().filter(|c| !c.trim().is_empty()), |b, caption| {
            b.child(
                div()
                    .text_size(chat_px(13., scale))
                    .line_height(chat_px(22., scale))
                    .text_color(rgba(0xfafafacc))
                    .child(caption),
            )
        })
}

fn file_name(path: &str) -> &str {
    gasho_gpui::attachment::remote_file_name(path)
}

/// A file Claude sent, by its name. Clicking it while the working server is online opens a save dialog.
fn file_chip(
    id: &str,
    kind_icon: &'static str,
    path: &str,
    can_save: bool,
    saving: bool,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let target = path.to_owned();
    div()
        .id(SharedString::from(id.to_owned()))
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .gap(px(6.))
        .px_2()
        .py_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(fold_border())
        .bg(rgba(0xffffff0f))
        .text_size(chat_px(12., scale))
        .when(can_save, |b| {
            b.cursor_pointer()
                .hover(|b| b.bg(rgba(0xffffff1a)).border_color(border_hover()))
                .on_click(cx.listener(move |this, _, _, cx| this.save_sent_file(target.clone(), cx)))
        })
        .when(saving, |b| b.opacity(0.6))
        .child(icon(kind_icon, 14., rgb(FOREGROUND)))
        .child(div().min_w_0().truncate().child(file_name(path).to_owned()))
        .when(saving, |b| {
            b.child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(chat_px(11., scale))
                    .text_color(rgb(MUTED_FG))
                    .child("保存中…"),
            )
        })
        .when(can_save && !saving, |b| b.child(icon("download", 13., rgb(MUTED_FG))))
}

#[allow(clippy::too_many_arguments)]
fn render_image(
    id: &str,
    path: &str,
    entry: Option<&MediaEntry>,
    cell: bool,
    viewable: Vec<String>,
    index: Option<usize>,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let height = if cell { 128. } else { 240. };
    match entry {
        None | Some(MediaEntry::Loading(_)) => div()
            .h(px(height))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_MD))
            .bg(rgba(0xffffff08))
            .text_size(chat_px(12., scale))
            .text_color(rgb(MUTED_FG))
            .child("画像を読み込み中…")
            .into_any_element(),
        Some(MediaEntry::Loaded(image)) => div()
            .id(SharedString::from(format!("picture-{id}")))
            .h(px(height))
            .flex()
            .items_center()
            .when(cell, |b| b.justify_center().rounded(px(RADIUS_MD)).bg(rgba(0xffffff08)))
            .cursor_pointer()
            .when_some(index, |b, index| {
                b.on_click(cx.listener(move |this, _, _, cx| this.open_viewer(viewable.clone(), index, cx)))
            })
            .child(
                img(image.clone())
                    .max_w_full()
                    .max_h_full()
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(rgba(0xffffff18))
                    .object_fit(ObjectFit::Contain),
            )
            .into_any_element(),
        Some(MediaEntry::Unsupported(mime)) => {
            let mime = if mime.is_empty() { "種類不明" } else { mime.as_str() };
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .px_3()
                .py_2()
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(fold_border())
                .text_size(chat_px(12., scale))
                .text_color(rgb(MUTED_FG))
                .child(icon("image", 16., rgb(MUTED_FG)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(format!("{}（この形式は表示できません: {mime}）", file_name(path))),
                )
                .into_any_element()
        }
        Some(MediaEntry::Failed(error)) => {
            let retry = path.to_owned();
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py_2()
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(fold_border())
                .text_size(chat_px(12., scale))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(rgb(DESTRUCTIVE))
                        .child(format!("{}: 画像を読み込めませんでした: {error}", file_name(path))),
                )
                .child(
                    quiet_button(SharedString::from(format!("media-retry-{id}")), "再読み込み", true)
                        .on_click(cx.listener(move |this, _, _, cx| this.retry_media(&retry, cx))),
                )
                .into_any_element()
        }
    }
}

/// The images of a SendUserFile call over the whole window: ←→ go through them, Esc or a press beside closes. It comes
/// in as gasho-web's (`sent-files.tsx`): its backdrop and what it shows each fade in.
pub fn render_viewer(detail: &Detail, viewer: &Viewer, online: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let path = viewer.paths.get(viewer.index).cloned().unwrap_or_default();
    let image = match detail.media.get(&path) {
        Some(MediaEntry::Loaded(image)) => Some(image.clone()),
        _ => None,
    };
    let several = viewer.paths.len() > 1;
    let round = |id: &'static str, name: &'static str| {
        div()
            .id(id)
            .size(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(|b| b.bg(rgba(0xffffff1a)))
            .child(icon(name, 20., rgba(0xffffffd9)))
    };
    let shown = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .px_3()
                .py(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .px_1()
                        .tw_text_sm()
                        .child(file_name(&path).to_owned()),
                )
                .when(several, |b| {
                    b.child(
                        div()
                            .px_1()
                            .tw_text_xs()
                            .tabular_nums()
                            .text_color(rgba(0xffffff99))
                            .child(format!("{} / {}", viewer.index + 1, viewer.paths.len())),
                    )
                })
                .when(!path.is_empty() && online, |b| {
                    let save_path = path.clone();
                    let saving = detail.saving_file.is_some();
                    b.child(
                        round("viewer-download", "download")
                            .when(saving, |b| b.opacity(0.5))
                            .when(!saving, |b| {
                                b.on_click(
                                    cx.listener(move |this, _, _, cx| this.save_sent_file(save_path.clone(), cx)),
                                )
                            }),
                    )
                })
                .child(round("viewer-close", "x").on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx)))),
        )
        .child(
            div()
                .id("viewer-stage")
                .relative()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .p_2()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_viewer(cx)))
                .children(image.map(|image| img(image).max_w_full().max_h_full().object_fit(ObjectFit::Contain)))
                .when(several, |b| {
                    b.child(
                        div()
                            .absolute()
                            .left_2()
                            .top_0()
                            .bottom_0()
                            .flex()
                            .items_center()
                            .child(
                                round("viewer-previous", "chevron-left")
                                    .bg(rgba(0x00000066))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                    .on_click(cx.listener(|this, _, _, cx| this.step_viewer(-1, cx))),
                            ),
                    )
                    .child(
                        div()
                            .absolute()
                            .right_2()
                            .top_0()
                            .bottom_0()
                            .flex()
                            .items_center()
                            .child(
                                round("viewer-next", "chevron-right")
                                    .bg(rgba(0x00000066))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                    .on_click(cx.listener(|this, _, _, cx| this.step_viewer(1, cx))),
                            ),
                    )
                }),
        );
    enter::backdrop(
        "viewer-backdrop",
        div()
            .id("viewer")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .flex_col()
            .text_color(rgb(0xffffff))
            .child(enter::fade_in("viewer-enter", shown)),
        rgba(0x000000e6),
    )
}

#[cfg(test)]
mod history_tests {
    use super::*;

    #[test]
    fn older_pages_are_prefetched_within_two_viewport_heights() {
        assert!(!near_transcript_top(px(0.), px(0.)));
        assert!(!near_transcript_top(px(-601.), px(300.)));
        assert!(near_transcript_top(px(-600.), px(300.)));
        assert!(near_transcript_top(px(0.), px(300.)));
    }

    fn entry(role: TranscriptRole, blocks: Vec<TranscriptBlock>) -> TranscriptEntry {
        TranscriptEntry {
            uuid: String::new(),
            ts: None,
            role,
            blocks,
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
        }
    }

    fn text(role: TranscriptRole, text: &str) -> TranscriptEntry {
        entry(role, vec![TranscriptBlock::Text { text: text.into() }])
    }

    #[test]
    fn the_row_on_screen_keeps_its_place_when_older_entries_come() {
        let tail = [
            entry(
                TranscriptRole::User,
                vec![TranscriptBlock::ToolResult {
                    tool_use_id: Some("t1".into()),
                    content: "out".into(),
                    is_error: false,
                }],
            ),
            text(TranscriptRole::Assistant, "done"),
            text(TranscriptRole::User, "next"),
        ];
        let older = [
            text(TranscriptRole::User, "ls please"),
            entry(
                TranscriptRole::Assistant,
                vec![TranscriptBlock::ToolUse {
                    id: Some("t1".into()),
                    name: "Bash".into(),
                    input: "{}".into(),
                    summary: None,
                    sent: None,
                }],
            ),
        ];
        let previous = transcript_group::group(&tail);
        let all: Vec<TranscriptEntry> = older.iter().chain(&tail).cloned().collect();
        let items = transcript_group::group(&all);
        let top_of = |index: usize| Some(px(index as f32 * 100. - 30.));

        // "done", 70 px below the top of the view, is the third row once the older page came.
        assert_eq!(
            anchor_after_prepend(1, &previous, &items, older.len(), top_of),
            Some((2, px(70.)))
        );
        // The result at the top joined its call above: the row after it keeps its place.
        assert_eq!(
            anchor_after_prepend(0, &previous, &items, older.len(), top_of),
            Some((2, px(70.)))
        );
        assert_eq!(anchor_after_prepend(0, &previous, &items, older.len(), |_| None), None);
    }

    #[test]
    fn older_history_error_row_shows_the_reason_when_retry_is_available() {
        let mut detail = Detail::new("m1", "s1", false);
        detail.transcript.loaded = true;
        detail.transcript.start = 50;
        assert_eq!(older_error_message(&detail), None);

        detail.older_error = Some("履歴の取得がタイムアウトしました".into());
        assert_eq!(
            older_error_message(&detail).as_deref(),
            Some("会話を読み込めませんでした：履歴の取得がタイムアウトしました")
        );

        detail.loading = Some(Loading::Older);
        assert_eq!(older_error_message(&detail), None);
        detail.loading = None;
        detail.transcript.start = 0;
        assert_eq!(older_error_message(&detail), None);
    }

    #[test]
    fn losing_the_connection_while_loading_older_history_shows_only_the_top_error() {
        let mut detail = Detail::new("m1", "s1", false);
        detail.transcript.loaded = true;
        detail.transcript.start = 50;
        detail.loading = Some(Loading::Older);

        detail.connection_lost(false);

        assert!(detail.loading.is_none());
        assert_eq!(
            detail.older_error.as_ref().map(SharedString::as_str),
            Some("gasho-hub との接続が切れました")
        );
        assert_eq!(
            older_error_message(&detail).as_deref(),
            Some("会話を読み込めませんでした：gasho-hub との接続が切れました")
        );
        assert!(detail.error.is_none());
    }
}

#[cfg(test)]
mod markdown_tests {
    use super::*;

    #[test]
    fn link_click_ranges_follow_utf8_labels_and_allowed_protocols() {
        let mut runs = InlineRuns::default();
        runs.append(
            &markdown::inlines("前 [*参照*](https://example.com) [禁止](file:///tmp/a) https://example.org"),
            HighlightStyle::default(),
        );

        assert_eq!(runs.text, "前 参照 禁止 https://example.org");
        assert_eq!(
            runs.links
                .iter()
                .map(|(range, url)| (&runs.text[range.clone()], url.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("参照", "https://example.com"),
                ("https://example.org", "https://example.org")
            ]
        );
        let (range, style) = &runs.highlights[0];
        assert_eq!(&runs.text[range.clone()], "参照");
        assert_eq!(style.font_style, Some(FontStyle::Italic));
        assert!(style.underline.is_some());
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn a_glide_takes_a_60th_of_a_second_a_root_pixel_by_ease_in_out_and_at_most_0_7_seconds() {
        let start = Instant::now();
        // 400px: √400 = 20 sixtieths of a second.
        let glide = Glide::new(px(-100.), px(-500.), start);
        assert_eq!(glide.duration, Duration::from_secs_f32(20. / 60.));
        assert_eq!(glide.at(start), (px(-100.), true));
        for part in [0.25, 0.5, 0.75] {
            let (y, on) = glide.at(start + glide.duration.mul_f32(part));
            let want = -100. - 400. * GLIDE_EASE.at(part);
            assert!(on && (f32::from(y) - want).abs() < 1e-3, "{part}: {y:?}");
        }
        assert_eq!(glide.at(start + glide.duration), (px(-500.), false));
        // 10 000px would take √10 000 = 100 sixtieths.
        let longest = Glide::new(px(0.), px(-10_000.), start).duration;
        assert!((longest.as_secs_f32() - 0.7).abs() < 1e-6, "{longest:?}");
        assert_eq!(Glide::new(px(-5.), px(-5.), start).at(start), (px(-5.), false));
    }

    #[test]
    fn a_glide_scrolls_the_transcript_frame_by_frame_until_it_is_there_or_scrolled_elsewhere() {
        let scroll = ScrollHandle::new();
        let start = Instant::now();
        let glide = Cell::new(Some(Glide::new(px(0.), px(-400.), start)));
        assert!(glide_on(&glide, &scroll, start + 100 * MS));
        let y = scroll.offset().y;
        assert!(px(-400.) < y && y < px(0.), "{y:?}");
        assert!(!glide_on(&glide, &scroll, start + 400 * MS));
        assert_eq!(scroll.offset().y, px(-400.));
        assert_eq!(glide.get(), None);
        assert!(!glide_on(&glide, &scroll, start + 450 * MS));

        // The wheel scrolled it meanwhile: it stops where the wheel put it.
        let glide = Cell::new(Some(Glide::new(px(-400.), px(-800.), start)));
        assert!(glide_on(&glide, &scroll, start + 50 * MS));
        scroll.set_offset(point(px(0.), px(-300.)));
        assert!(!glide_on(&glide, &scroll, start + 100 * MS));
        assert_eq!(scroll.offset().y, px(-300.));
        assert_eq!(glide.get(), None);
    }

    #[test]
    fn the_pill_comes_in_once_the_conversation_is_on_screen_and_goes_saying_what_it_said() {
        let said = |text: &str| Some(SharedString::from(text.to_owned()));
        // The conversation's first frame: hidden, for the pill to come in in the next.
        assert_eq!(pill_shown(None, said("一つ目")), (said("一つ目"), false));
        assert_eq!(pill_shown(None, None), (None, false));
        assert_eq!(pill_shown(said("一つ目"), said("一つ目")), (said("一つ目"), true));
        assert_eq!(pill_shown(said("一つ目"), said("二つ目")), (said("二つ目"), true));
        // Read no more: it goes, saying what it said.
        assert_eq!(pill_shown(said("二つ目"), None), (said("二つ目"), false));
        // It comes and goes over 160ms: its opacity by easeOut, its move by easeInOut.
        assert_eq!((FADE.duration, FADE.ease), (160 * MS, ease::FRAMER_EASE_OUT));
        assert_eq!((RISE.duration, RISE.ease), (160 * MS, ease::FRAMER_EASE_IN_OUT));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod layer_tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    /// How many moving parts the conversation laid out for the layer over it.
    fn laid_out(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
        root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).laid_out())
    }

    #[test]
    fn the_spinner_of_the_older_conversation_moves_over_the_conversation_and_not_in_it() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        assert_eq!(laid_out(&root, cx), 0);

        root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            detail.transcript.loaded = true;
            detail.transcript.start = 50;
            detail.loading = Some(Loading::Older);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(laid_out(&root, cx), 1, "the spinner is laid out for the layer to draw");

        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").loading = None;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(laid_out(&root, cx), 0, "read, the conversation has nothing moving");
    }
}

#[cfg(test)]
mod pondering_tests {
    use super::*;

    #[test]
    fn the_star_shows_each_frame_for_120ms_in_turn() {
        let at = |ms: u64| STAR[star_frame(ms as f32 / STAR_ROUND.as_millis() as f32)];
        assert_eq!(at(0), "·");
        assert_eq!(at(119), "·");
        assert_eq!(at(120), "✢");
        assert_eq!(at(599), "✻");
        assert_eq!(at(600), "✽");
        assert_eq!(at(1199), "✢");
        assert_eq!(at(1200), "✢", "a delta of 1 is the round's last frame");
        assert_eq!(STAR[STILL_STAR], "✻");
        assert!(STAR[1..].iter().eq(STAR[1..].iter().rev()), "there and back");
    }

    #[test]
    fn the_light_runs_over_the_word_from_a_quarter_before_it_to_a_quarter_after_it() {
        // The round starts and ends with the word in ink.
        for x in [0., 0.5, 1.] {
            assert_eq!(shine_at(0., x), 0., "{x}");
            assert_eq!(shine_at(1., x), 0., "{x}");
        }
        assert_eq!(shine_at(0., -0.25), 1.);
        assert_eq!(shine_at(1., 1.25), 1.);
        // Halfway through, the light is at the word's middle and fades out a quarter of the width either side.
        assert_eq!(shine_at(0.5, 0.5), 1.);
        assert!((shine_at(0.5, 0.375) - 0.5).abs() < 1e-6);
        assert!((shine_at(0.5, 0.625) - 0.5).abs() < 1e-6);
        assert_eq!(shine_at(0.5, 0.25), 0.);
        assert_eq!(shine_at(0.5, 0.8), 0.);
        // It goes at an even pace (linear).
        let middle = |phase: f32| shine_middle(phase);
        assert!((middle(0.2) - middle(0.1) - (middle(0.9) - middle(0.8))).abs() < 1e-6);
    }

    #[test]
    fn the_word_is_ink_out_of_the_light_and_lighter_in_it() {
        let (ink, shine) = (rgb(PONDERING_INK), rgb(PONDERING_SHINE));
        let near = |lit: f32, want: Rgba| {
            let got = Rgba::from(shine_color(lit));
            let off = [got.r - want.r, got.g - want.g, got.b - want.b, got.a - want.a];
            assert!(off.iter().all(|d| d.abs() < 1e-3), "{lit}: {got:?} for {want:?}");
        };
        near(0., ink);
        near(1., shine);
        let halfway = |a: f32, b: f32| f32::midpoint(a, b);
        near(
            0.5,
            Rgba {
                r: halfway(ink.r, shine.r),
                g: halfway(ink.g, shine.g),
                b: halfway(ink.b, shine.b),
                a: 1.,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sent_prompts_use_the_rendered_user_rows() {
        let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
            {"uuid": "one", "role": "user", "blocks": [
                {"type": "text", "text": "最初の指示\n 二行目"},
                {"type": "text", "text": "@/home/me/gasho/attachments/session/20261210T123456-1-notes.txt"},
                {"type": "image"}
            ]},
            {"uuid": "answer", "role": "assistant", "blocks": [{"type": "text", "text": "回答"}]},
            {"uuid": "side", "role": "user", "isSidechain": true, "blocks": [{"type": "text", "text": "別の会話"}]},
            {"uuid": "interrupted", "role": "user", "interrupted": true},
            {"uuid": "result", "role": "user", "blocks": [{"type": "tool_result", "content": "結果"}]},
            {"uuid": "shell", "role": "user", "blocks": [
                {"type": "text", "text": "<bash-input>pwd</bash-input>"}
            ]},
            {"uuid": "last", "role": "user", "blocks": [{"type": "text", "text": "最後の指示"}]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        let sent = sent_prompts(&items, &entries);
        assert_eq!(
            sent.iter()
                .rev()
                .map(|item| (item.row, item.label.as_ref()))
                .collect::<Vec<_>>(),
            [(7, "最後の指示"), (1, "最初の指示 二行目 notes.txt 画像")]
        );
    }

    #[test]
    fn reading_prompt_changes_after_each_user_row_leaves_view() {
        let sent = [1, 4].map(|row| SentPrompt {
            row,
            label: "".into(),
            at: None,
        });
        let edges = |row| match row {
            1 => (px(150.), px(200.)),
            4 => (px(500.), px(560.)),
            _ => unreachable!(),
        };

        assert_eq!(reading_prompt(&[], px(600.), false, edges), None);
        assert_eq!(reading_prompt(&sent, px(0.), true, edges), None);
        assert_eq!(reading_prompt(&sent, px(20.), false, edges), None);
        assert_eq!(reading_prompt(&sent, px(200.), false, edges), None);
        assert_eq!(reading_prompt(&sent, px(201.), false, edges), Some(0));
        assert_eq!(reading_prompt(&sent, px(450.), false, edges), None);
        assert_eq!(reading_prompt(&sent, px(450.), true, edges), Some(1));
        assert_eq!(reading_prompt(&sent, px(561.), false, edges), Some(1));
    }

    #[test]
    fn a_tool_call_s_parts_are_the_text_of_its_entries_not_copies() {
        let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t1", "name": "Read", "input": "{\"path\":\"/repo/README.md\"}"}
            ]},
            {"uuid": "u1", "role": "user", "blocks": [{"type": "tool_result", "toolUseId": "t1", "content": "# README"}]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        let [Item::SingleTool(call)] = items.as_slice() else {
            panic!("expected one tool call: {items:?}");
        };
        let (_, _, input) = call_parts(call, &entries).unwrap();
        let parts = call_body(call, input, &entries);

        assert_eq!(
            parts,
            [
                ("入力", "{\"path\":\"/repo/README.md\"}", false),
                ("結果", "# README", false)
            ]
        );
        let (TranscriptBlock::ToolUse { input, .. }, TranscriptBlock::ToolResult { content, .. }) =
            (&entries[0].blocks[0], &entries[1].blocks[0])
        else {
            unreachable!();
        };
        assert!(std::ptr::eq(parts[0].1, input.as_str()));
        assert!(std::ptr::eq(parts[1].1, content.as_str()));
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    fn said(uuid: &str, role: TranscriptRole, text: &str) -> TranscriptEntry {
        TranscriptEntry {
            uuid: uuid.into(),
            ts: None,
            role,
            blocks: vec![TranscriptBlock::Text { text: text.into() }],
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
        }
    }

    fn text_of(entry: &TranscriptEntry) -> &str {
        match &entry.blocks[0] {
            TranscriptBlock::Text { text } => text,
            _ => panic!("expected a text block"),
        }
    }

    fn sent(rows: &Rows) -> Vec<(usize, &str)> {
        rows.sent.iter().map(|s| (s.row, s.label.as_ref())).collect()
    }

    #[test]
    fn a_reply_s_gasho_ui_block_is_a_table_only_while_reply_visuals_is_on_and_it_reads() {
        let cache = TranscriptCache::default();
        let block = r#"{"component": "donut-chart", "title": "内訳", "data": [{"label": "a", "value": 1}]}"#;
        // Off: the code block it was.
        assert!(cache.visual(Some("gasho-ui"), block).is_none());

        cache.set_reply_visuals(true);
        let visual = cache.visual(Some("gasho-ui"), block).unwrap();
        assert_eq!(visual.title, "内訳");
        // Read once while it is drawn.
        assert!(Rc::ptr_eq(&visual, &cache.visual(Some("gasho-ui"), block).unwrap()));
        // Another language, a block not JSON, a component a reply cannot use: the code block they were.
        assert!(cache.visual(Some("json"), block).is_none());
        assert!(cache.visual(None, block).is_none());
        assert!(
            cache
                .visual(Some("gasho-ui"), r#"{"component": "donut-chart", "data": ["#)
                .is_none()
        );
        assert!(
            cache
                .visual(Some("gasho-ui"), r#"{"component": "live-line-chart", "points": []}"#)
                .is_none()
        );

        cache.set_reply_visuals(false);
        assert!(cache.visual(Some("gasho-ui"), block).is_none());

        // Forgotten once not drawn.
        cache.set_reply_visuals(true);
        cache.sweep(false);
        cache.sweep(false);
        assert!(cache.markdown.borrow().visuals.is_empty());
    }

    #[test]
    fn markdown_drawn_again_is_not_parsed_again_and_a_text_that_grew_is() {
        let cache = TranscriptCache::default();
        let mut t = Transcript::new("m1", "s1");
        t.apply_page(
            "m1",
            "s1",
            vec![said("a", TranscriptRole::Assistant, "途中まで")],
            0,
            1,
            None,
            false,
        );
        let first = cache.markdown(text_of(&t.entries[0]));
        assert!(Rc::ptr_eq(&first, &cache.markdown(text_of(&t.entries[0]))));

        // The latest page read again while Claude was still writing it: the same entry, its text longer.
        t.apply_page(
            "m1",
            "s1",
            vec![said("a", TranscriptRole::Assistant, "途中まで**書いた**")],
            0,
            1,
            None,
            false,
        );
        let grown = cache.markdown(text_of(&t.entries[0]));
        assert_eq!(*grown, *markdown::parse("途中まで**書いた**"));
        assert_ne!(*grown, *first);

        // Texts are told apart by themselves, not by their entry's uuid (some have none), and a text read without GFM
        // is parsed apart from the same text read with it.
        let table = "| a |\n|---|\n| 1 |";
        assert_ne!(*cache.markdown("一つめ"), *cache.markdown("二つめ"));
        assert!(matches!(*cache.markdown(table), [Block::Table { .. }]));
        assert!(matches!(*cache.basic_markdown(table), [Block::Paragraph(_)]));
    }

    #[test]
    fn markdown_not_drawn_in_the_last_frame_goes_unless_the_conversation_drawn_from_gpui_s_cache_shows_it() {
        let cache = TranscriptCache::default();
        let kept = |cache: &TranscriptCache| cache.markdown.borrow().parsed.len();
        // While the conversation is not shown, a frame keeps only what the frame before it drew.
        cache.sweep(false);
        cache.markdown("前のフレーム");
        cache.sweep(false);
        let drawn = cache.markdown("今のフレーム");
        assert_eq!(kept(&cache), 2);
        cache.sweep(false);
        assert_eq!(kept(&cache), 1);
        assert!(Rc::ptr_eq(&drawn, &cache.markdown("今のフレーム")));
        cache.sweep(false);
        cache.sweep(false);
        assert_eq!(kept(&cache), 0);

        // What the conversation drew last stays while GPUI draws it from its cache, beside what the message box
        // draws at each frame.
        cache.sweep(true);
        cache.hold();
        cache.markdown("会話");
        for _ in 0..3 {
            cache.sweep(true);
            cache.markdown("計画");
        }
        assert_eq!(kept(&cache), 2);
        // Drawn anew without it, it goes.
        cache.sweep(true);
        cache.hold();
        cache.markdown("次の会話");
        cache.markdown("計画");
        cache.sweep(true);
        assert_eq!(kept(&cache), 2);
        // And all of it, once the conversation is not shown.
        cache.sweep(false);
        assert_eq!(kept(&cache), 0);
    }

    #[test]
    fn the_items_and_the_instructions_sent_are_made_again_only_when_the_entries_change() {
        let cache = TranscriptCache::default();
        let mut t = Transcript::new("m1", "s1");
        t.apply_page(
            "m1",
            "s1",
            vec![
                said("u1", TranscriptRole::User, "最初"),
                said("a1", TranscriptRole::Assistant, "答え"),
            ],
            1,
            3,
            None,
            false,
        );
        let rows = cache.rows(&t);
        assert_eq!(rows.items, transcript_group::group(&t.entries));
        assert_eq!(sent(&rows), [(1, "最初")]);
        assert!(Rc::ptr_eq(&rows, &cache.rows(&t)));

        // Entries seen already add nothing: the rows stay.
        t.apply_append("m1", "s1", vec![said("a1", TranscriptRole::Assistant, "答え")]);
        assert!(Rc::ptr_eq(&rows, &cache.rows(&t)));

        t.apply_append("m1", "s1", vec![said("u2", TranscriptRole::User, "次")]);
        let added = cache.rows(&t);
        assert!(!Rc::ptr_eq(&rows, &added));
        assert_eq!(added.items, transcript_group::group(&t.entries));
        assert_eq!(sent(&added), [(1, "最初"), (3, "次")]);

        // An older page before them: in order, the rows after it moved down.
        t.apply_page(
            "m1",
            "s1",
            vec![said("u0", TranscriptRole::User, "前")],
            0,
            4,
            None,
            true,
        );
        let older = cache.rows(&t);
        assert_eq!(older.items, transcript_group::group(&t.entries));
        assert_eq!(sent(&older), [(1, "前"), (2, "最初"), (4, "次")]);

        // The latest page read again, as long as it was, with an instruction written differently.
        t.apply_page(
            "m1",
            "s1",
            vec![
                said("u1", TranscriptRole::User, "最初"),
                said("a1", TranscriptRole::Assistant, "答え"),
                said("u2", TranscriptRole::User, "次の指示"),
            ],
            1,
            4,
            None,
            false,
        );
        assert_eq!(t.entries.len(), 4);
        assert_eq!(sent(&cache.rows(&t)), [(1, "前"), (2, "最初"), (4, "次の指示")]);
    }

    #[test]
    fn a_page_s_items_are_grouped_again_for_another_page_or_when_the_entries_change() {
        let cache = TranscriptCache::default();
        let mut t = Transcript::new("m1", "s1");
        t.apply_page(
            "m1",
            "s1",
            vec![
                said("u1", TranscriptRole::User, "一つめ"),
                said("a1", TranscriptRole::Assistant, "答え"),
                said("u2", TranscriptRole::User, "二つめ"),
                said("a2", TranscriptRole::Assistant, "答え"),
            ],
            0,
            4,
            None,
            false,
        );
        let first = cache.page_items(&t, 0..2);
        assert_eq!(*first, *transcript_group::group(&t.entries[0..2]));
        assert!(Rc::ptr_eq(&first, &cache.page_items(&t, 0..2)));

        let second = cache.page_items(&t, 2..4);
        assert_eq!(*second, *transcript_group::group(&t.entries[2..4]));

        t.apply_append("m1", "s1", vec![said("a3", TranscriptRole::Assistant, "続き")]);
        let grown = cache.page_items(&t, 2..5);
        assert_eq!(*grown, *transcript_group::group(&t.entries[2..5]));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod attachment_tests {
    use gasho_gpui::attachment::SentAttachment;
    use gpui::{Image, ImageFormat};

    use super::super::{
        Screen,
        tests::{bmp, root_for_test},
    };
    use super::*;

    const IMAGE: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
    const NOTES: &str = "/home/me/gasho/attachments/s1/20261210T123456-2-notes.txt";

    fn shown(files: Files, entry: Option<&MediaEntry>) -> &'static str {
        match attachment_shown("shot.png", entry, files) {
            AttachmentShown::Chip => "chip",
            AttachmentShown::Reading => "reading",
            AttachmentShown::Picture(_) => "picture",
        }
    }

    #[test]
    fn an_image_is_a_picture_only_with_the_beta_feature_and_its_chip_when_it_cannot_be_read() {
        gpui::Application::headless().run(|cx| {
            let image = Image::from_bytes(ImageFormat::Bmp, bmp(4, 3))
                .to_image_data(cx.svg_renderer())
                .unwrap();
            let loaded = MediaEntry::Loaded(image);
            let on = Files {
                online: true,
                thumbnails: true,
            };
            let off = Files {
                thumbnails: false,
                ..on
            };
            let away = Files { online: false, ..on };

            // Without the Beta feature, its chip, as before, even once it was read for the viewer.
            assert_eq!(shown(off, Some(&loaded)), "chip");
            assert_eq!(shown(off, None), "chip");
            // With it, a picture once read, and its box while it is read.
            assert_eq!(shown(on, Some(&loaded)), "picture");
            assert_eq!(shown(on, Some(&MediaEntry::Loading(1))), "reading");
            assert_eq!(shown(on, None), "reading");
            // While the working server is away, its chip, as gasho-web: the chip opens what was read.
            assert_eq!(shown(away, Some(&loaded)), "chip");
            assert_eq!(shown(away, None), "chip");
            // Not read, or not in a form shown: its chip.
            let failed = MediaEntry::Failed("ファイルを読めませんでした（404）: not found".into());
            assert_eq!(shown(on, Some(&failed)), "chip");
            assert_eq!(shown(on, Some(&MediaEntry::Unsupported("image/x-icon".into()))), "chip");
            // A file that is not an image is its chip whatever is known of its path.
            assert!(matches!(
                attachment_shown("notes.txt", Some(&loaded), on),
                AttachmentShown::Chip
            ));
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn the_images_sent_are_read_only_with_the_beta_feature_while_the_server_is_connected() {
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let set = |root: &mut Root, connected: bool, channel: &str, on: bool| {
                    let Screen::Connected(live) = &mut root.screen else {
                        panic!("expected connected screen");
                    };
                    live.machines.list = vec![
                        serde_json::from_value(serde_json::json!({
                            "id": "m1", "name": "box", "connected": connected,
                            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
                        }))
                        .unwrap(),
                    ]
                    .into();
                    live.machines.beta = Some(
                        serde_json::from_value(serde_json::json!({
                            "channel": channel,
                            "features": [{
                                "id": ATTACHMENT_THUMBNAILS, "name": "添付の縮小表示", "description": "",
                                "epic": "4rtofl/Gasho.Epic#328", "status": "trial", "default": true,
                                "on": on, "chosen": false, "enabled": on
                            }]
                        }))
                        .unwrap(),
                    );
                    let detail = live.detail.as_mut().unwrap();
                    detail.media.make_mut().clear();
                    detail.transcript.entries = serde_json::from_value(serde_json::json!([
                        {"uuid": "u1", "role": "user", "blocks": [
                            {"type": "text", "text": format!("見て\n@{IMAGE}\n@{NOTES}")}
                        ]},
                        {"uuid": "a1", "role": "assistant", "blocks": [
                            {"type": "text", "text": "@/home/me/gasho/attachments/s1/20261210T123456-3-other.png"}
                        ]}
                    ]))
                    .unwrap();
                };
                let asked = |root: &Root| {
                    let mut asked: Vec<_> = root.detail_ref().unwrap().media.keys().cloned().collect();
                    asked.sort();
                    asked
                };

                set(root, true, "beta", true);
                root.fetch_media(cx);
                assert_eq!(asked(root), [IMAGE]);

                set(root, true, "beta", false);
                root.fetch_media(cx);
                assert!(asked(root).is_empty(), "off, the chips stay and nothing is read");

                set(root, true, "stable", true);
                root.fetch_media(cx);
                assert!(asked(root).is_empty(), "the Stable channel has no Beta feature");

                set(root, false, "beta", true);
                root.fetch_media(cx);
                assert!(asked(root).is_empty(), "nothing is asked of a server away");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }

    #[test]
    fn a_click_on_a_picture_sent_opens_that_image_by_its_path_and_name() {
        const DIAGRAM: &str = "/home/me/gasho/attachments/s1/20261210T123456-3-diagram.png";
        gpui::Application::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = vec![
                    serde_json::from_value(serde_json::json!({
                        "id": "m1", "name": "box", "connected": true,
                        "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
                    }))
                    .unwrap(),
                ]
                .into();
                let files = Files {
                    online: true,
                    thumbnails: true,
                };
                let image = Image::from_bytes(ImageFormat::Bmp, bmp(4, 3))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                live.detail
                    .as_mut()
                    .unwrap()
                    .media
                    .make_mut()
                    .insert(IMAGE.into(), MediaEntry::Loaded(image));

                let text = format!("見て\n@{IMAGE}\n@{DIAGRAM}");
                let parts = message_parts(&text);
                let [_, MessagePart::Files(sent)] = parts.as_slice() else {
                    panic!("expected the text and then the files: {parts:?}");
                };
                let [shot, diagram] = [&sent[0], &sent[1]];
                let media = |root: &Root, path: &str| match root.detail_ref().unwrap().media.get(path) {
                    Some(MediaEntry::Loaded(_)) => "loaded",
                    Some(MediaEntry::Loading(_)) => "loading",
                    Some(_) => "failed",
                    None => "none",
                };
                let shown = |root: &Root, file: &SentAttachment| match attachment_shown(
                    file.name,
                    root.detail_ref().unwrap().media.get(file.path),
                    files,
                ) {
                    AttachmentShown::Chip => "chip",
                    AttachmentShown::Reading => "reading",
                    AttachmentShown::Picture(_) => "picture",
                };
                let opened = |root: &Root| {
                    root.detail_ref()
                        .unwrap()
                        .attached
                        .as_ref()
                        .map(|v| (v.path.clone(), v.name.clone()))
                };

                // The image read is its picture, and a click on it opens it without reading it again.
                assert_eq!(shown(root, shot), "picture");
                open_attachment(shot.path, shot.name)(root, cx);
                assert_eq!(opened(root), Some((IMAGE.into(), "shot.png".into())));
                assert_eq!(media(root, IMAGE), "loaded");
                root.close_viewer(cx);

                // The one after it, not read yet, is the box of its picture; a click opens that one and reads it.
                assert_eq!(shown(root, diagram), "reading");
                open_attachment(diagram.path, diagram.name)(root, cx);
                assert_eq!(opened(root), Some((DIAGRAM.into(), "diagram.png".into())));
                assert_eq!(media(root, DIAGRAM), "loading");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit()).unwrap()).detach();
        });
    }
}
