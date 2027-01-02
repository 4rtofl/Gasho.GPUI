// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The session screen, as gasho-web's `views/session.tsx` lays it out: the tabs and the header, the transcript in a
//! column in the middle, the message box floating under it, and the footer.

use crate::ui::theme::{AMBER_400, HIGHLIGHT, Shade, alpha, overlay, rgb, shadow, well};
use crate::ui::touch::ScrollsDown as _;
use gasho_gpui::attachment::{MessagePart, message_parts, sent_attachment};
use gasho_gpui::emoji;
use gasho_gpui::i18n;
use gasho_gpui::image_view::{self, is_attached_image};
use gasho_gpui::markdown::{self, Block, Html};
use gasho_gpui::media_controller::{Media, Outcome};
use gasho_gpui::motion::{CubicBezier, Tween, ease};
use gasho_gpui::reply_turns::{self, Segment};
use gasho_gpui::reply_visual;
use gasho_gpui::session_ui_state::{self, InPlace, TopRow, TranscriptInput, TranscriptTop};
pub(super) use gasho_gpui::session_ui_state::{UnsentView, offline_said};
use gasho_gpui::state::{
    MachineInfo, SentFile, SentFileKind, SentFiles, SentImage as _, SessionInfo, SessionStatus, SkillInfo, Transcript,
    TranscriptBlock, TranscriptEntry, TranscriptRole,
};
use gasho_gpui::store::conversation::Page;
use gasho_gpui::transcript_group::{self, Call, CallState, Item, Part, ShellOutput};
use gasho_gpui::turns;
use gasho_gpui::usage::parse_iso;
use gasho_gpui::working::Working;
use gpui::{
    Animation, AnyElement, App, AvailableSpace, BorderStyle, Bounds, ContentMask, Context, Corners, Div, Element,
    ElementId, Entity, FontWeight, GlobalElementId, HighlightStyle, HoverListenerMode, Hsla, InspectorElementId,
    KeyDownEvent, LayoutId, MouseButton, ObjectFit, Pixels, Rgba, ScrollHandle, SharedString, StyledText, TextRun,
    Window, canvas, checkerboard, div, fill, img, outline, point, prelude::*, px, quad, relative, rgba, size,
};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use web_time::Instant;

pub(super) use super::anim::place;
use super::anim::{self, GroupHoverExt, GroupLit, HoverColors, HoverColorsExt, Motion, Slots, TransitionExt, Turn};
use super::clock::Clock;
use super::conversation_pick::{Kind, TextPicks};
use super::enter;
use super::focus_ring::{FocusRingExt, focus_visible, watch_pointer};
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::markdown_view::{self, COPIED_FOR, CopyCode, Fence, FindPicture, Look, Md, Pictures, ReadPicture, Reply};
use super::media::ImageState;
use super::parts::{BoxLayers, under_tabs};
use super::reading;
use super::scrollbar::{Scrollbars, ScrollbarsExt, THICKNESS};
use super::tab_stops::{BUTTON_KEYS, LINK_KEYS, Stop, Stops, act};
use super::theme::*;
use super::tooltip;
use super::trial::{OpenFile, hold_under_videos, opens_file, sent_video};
use rows_in_view::LeftOut;

use super::{
    Detail, Live, OutsideBanner, Pending, Popover, Root, SidePanel, Viewer, composer, footer, reply_card,
    session_pages, session_tabs, trial,
};

pub(super) mod rows_in_view;
pub(super) mod view;

/// The width of the transcript's column and of the message box (`max-w-3xl`).
pub const COLUMN: f32 = 768.;

/// How far the pages go on under the top of the message box below them: as far as its top corners round, for the
/// page to show outside them rather than the ground of the screen.
pub(super) const PAGE_UNDER_COMPOSER: f32 = RADIUS_COMPOSER;

/// How the conversation shows the files in it: whether the session's working server is connected, and whether an image
/// the user sent is a small picture of it in its message (none in a sample of the settings). And whether the
/// session is at its work there, so that a tool call still without its result runs.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Files {
    pub(super) online: bool,
    pub(super) thumbnails: bool,
    pub(super) at_work: bool,
    /// The window is narrower than a computer's screen (gasho-web's `md:`): the images sent take smaller slots. Set
    /// where the conversation is drawn: which images are read does not depend on it.
    pub(super) narrow: bool,
    /// The window is at least 640px wide (Tailwind's `sm:`): a figure's tile has more room (`sm:p-5`). Set where the
    /// conversation is drawn, as `narrow`.
    pub(super) wide: bool,
    /// The images of Claude's replies are pictures (none in a sample of the settings).
    pub(super) pictures: bool,
    /// The window's height, of which a picture of Claude's is at most 70 % high. Set where the conversation is drawn,
    /// as `narrow`.
    pub(super) window_height: Pixels,
    /// What is drawn is in a card of Claude's reply (`InCard`): its own tool calls are in the card's activity, and its
    /// texts are read by the card's parser.
    pub(super) in_card: bool,
    /// A skill's call shows its arguments, not its input (gasho-web's `SkillCalls`): on the pages.
    pub(super) skills: bool,
    /// A reply's `data-table` is a figure (the trial feature `reply-data-table`).
    pub(super) data_table: bool,
    /// A reply's numbers of issues and pull requests are links with their cards (the trial feature `github-ref-cards`,
    /// on a working server that reads GitHub).
    pub(super) github_refs: bool,
    pub(super) visual_turn: VisualTurn,
    /// The page it is on is still coming in to its place, and fades in: a layer over it would not.
    pub(super) turning: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum VisualTurn {
    #[default]
    Past,
    Streaming,
    Seen,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum VisualScope {
    Rows,
    Card(u64),
    Page(usize),
}

impl Files {
    pub(super) fn of(live: &Live) -> Self {
        Self::of_session(live, live.open_session())
    }

    /// As [`Files::of`], of a conversation of `session`.
    fn of_session(live: &Live, session: Option<(&MachineInfo, &SessionInfo)>) -> Self {
        let github_refs = session.is_some_and(|(machine, session)| {
            gasho_gpui::github_refs::cards_for(&live.machines, &machine.id, &session.session_id).is_some()
        });
        let session = session.filter(|(m, _)| m.connected);
        let in_panel = trial::Conversation::now().in_panel();
        Self {
            online: session.is_some(),
            // The panel only reads: what is opened over the window is of the open session.
            thumbnails: !in_panel,
            at_work: session.is_some_and(|(_, s)| matches!(s.status, SessionStatus::Busy | SessionStatus::Waiting)),
            narrow: false,
            wide: false,
            pictures: true,
            window_height: Pixels::ZERO,
            in_card: false,
            skills: false,
            data_table: gasho_gpui::trial::DATA_TABLES,
            github_refs: github_refs && !in_panel,
            visual_turn: VisualTurn::Past,
            turning: false,
        }
    }
}

/// What the conversation keeps from one frame to the next: the window is drawn again for a hover, a key or a tick, and
/// the entries that did not change are not parsed nor grouped again.
#[derive(Default)]
pub(super) struct TranscriptCache {
    markdown: RefCell<MarkdownCache>,
    /// The items of the whole transcript, the rows they are drawn in and the instructions sent among them, as they were
    /// laid out.
    rows: RefCell<Option<(Version, Layout, Rc<Rows>)>>,
    /// How the rows were last laid out, as they were drawn.
    laid_out: Cell<Layout>,
    /// The items of the entries of the page shown, while the conversation shows a turn at a time.
    page: RefCell<Option<PageItems>>,
    #[cfg(feature = "canary")]
    pub(super) code_colors: Rc<super::highlight::BlockColors>,
}

/// The entries as they were grouped: [`Transcript::revision`] goes up with each page taken and each entry added. And
/// the language they were in, by its tag: an image among the messages sent is in words.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Version {
    revision: u64,
    start: u64,
    len: usize,
    language: &'static str,
}

impl Version {
    fn of(transcript: &Transcript) -> Self {
        Self {
            revision: transcript.revision,
            start: transcript.start,
            len: transcript.entries.len(),
            language: i18n::in_use().tag,
        }
    }
}

/// The items of a page's entries, by their index among those.
struct PageItems {
    of: Version,
    range: Range<usize>,
    items: Rc<[Item]>,
}

/// The items of the transcript, the rows they are drawn in, and the instructions the person sent among them.
struct Rows {
    items: Vec<Item>,
    rows: Vec<Row>,
    sent: Rc<[SentPrompt]>,
}

/// Whether the conversation ends with the latest turn shown (in its card, or what the agent does in it), as laid out
/// `layout`: the work in the background shows there.
pub(super) fn latest_turn_shown(detail: &Detail, layout: Layout) -> bool {
    layout.cards
        && detail.transcript().loaded
        && matches!(
            detail.transcript_cache.rows(detail.transcript(), layout).rows.last(),
            Some(Row::Card { latest: true, .. })
        )
}

/// How the conversation's rows are laid out: whether Claude's replies are in cards, and whether the session is at its work, which a turn with nothing in it yet shows as a card only
/// while it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Layout {
    pub(super) cards: bool,
    pub(super) at_work: bool,
}

impl Layout {
    pub(super) fn of(live: &Live) -> Self {
        Self {
            cards: reply_card::cards_of(live).is_some(),
            at_work: Files::of(live).at_work,
        }
    }
}

/// A row of the conversation's scroll box, after its first: an item on a row of its own, or a turn in its card
/// (`TurnRows`).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Row {
    Item(usize),
    Card {
        /// The entry of the message the turn answers, if it is loaded.
        prompt: Option<usize>,
        /// Its items.
        items: Range<usize>,
        /// It is the conversation's latest turn.
        latest: bool,
    },
}

/// The rows the items are drawn in: one each, or with Claude's replies in their turns' cards. A turn with nothing in it
/// yet has its card only while the session works on it.
fn rows_of(items: &[Item], entries: &[TranscriptEntry], layout: Layout) -> Vec<Row> {
    if !layout.cards {
        return (0..items.len()).map(Row::Item).collect();
    }
    let segments = reply_turns::segments(items, entries);
    let last = segments.len().saturating_sub(1);
    segments
        .into_iter()
        .enumerate()
        .filter_map(|(i, segment)| match segment {
            Segment::Row(item) => Some(Row::Item(item)),
            Segment::Turn { prompt, items } => {
                (!items.is_empty() || (i == last && layout.at_work)).then_some(Row::Card {
                    prompt,
                    items,
                    latest: i == last,
                })
            }
        })
        .collect()
}

/// What a row is known by from one page to the next, by an entry among those it was drawn from: an item by the entry it
/// starts at, and what it is; a card by its last item's entry, which an older page does not change (its first item's
/// can join a tool call that comes with it), or by its message's while it has no item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowId {
    Item(usize, std::mem::Discriminant<Item>),
    Card(usize),
}

impl RowId {
    fn after(self, added: usize) -> Self {
        match self {
            Self::Item(entry, kind) => Self::Item(entry + added, kind),
            Self::Card(entry) => Self::Card(entry + added),
        }
    }
}

/// What the rows of `entries`, as they are laid out, are known by.
pub(super) fn row_ids(entries: &[TranscriptEntry], layout: Layout) -> Vec<RowId> {
    let items = transcript_group::group(entries);
    rows_of(&items, entries, layout)
        .iter()
        .map(|row| match row {
            Row::Item(i) => RowId::Item(items[*i].entry(), std::mem::discriminant(&items[*i])),
            Row::Card {
                prompt, items: range, ..
            } => RowId::Card(
                range
                    .clone()
                    .last()
                    .map_or(prompt.unwrap_or(0), |last| items[last].entry()),
            ),
        })
        .collect()
}

/// Parsed Markdown by its text, so that the same text keeps the same blocks wherever it is drawn, even in the entries
/// with no `uuid`, and a text that grew is parsed again.
#[derive(Default)]
struct MarkdownCache {
    hasher: RandomState,
    /// By how it was read, the text's length and its hash.
    parsed: HashMap<(Reading, usize, u64), Parsed>,
    /// The frames swept, counted.
    frame: u64,
    /// The frame the conversation was last drawn in: what it drew then is drawn again from GPUI's cache while it is
    /// not drawn anew.
    held: u64,
    /// The `gasho-ui` blocks of the replies read, by the language they were read in (what is wrong with one is said in
    /// it), whether a `data-table` is read, the code's length and its hash.
    visuals: HashMap<(&'static str, bool, usize, u64), ReadVisual>,
    // Like Web's useSeenGenerating, remember a turn only while its card, page or list stays mounted.
    seen: HashMap<VisualScope, u64>,
    #[cfg(feature = "canary")]
    delegated_tasks: HashMap<(usize, u64), CachedSubtasks<gasho_gpui::trial::orchestration::subtasks::Task>>,
    #[cfg(feature = "canary")]
    collected_subtasks: HashMap<(usize, u64), CachedSubtasks<gasho_gpui::trial::orchestration::subtasks::Collected>>,
}

#[cfg(feature = "canary")]
struct CachedSubtasks<T> {
    source: Box<str>,
    items: Rc<[T]>,
    drawn: u64,
}

/// How a text was read: as Markdown, with what becomes of its HTML, or by a card's parser.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Reading {
    Markdown(Html),
    Card,
}

/// A `gasho-ui` block read, and the frame it was last drawn in.
type ReadVisual = (Rc<reply_visual::Read>, u64);

struct Parsed {
    blocks: Rc<[Block]>,
    /// The frame it was last drawn in.
    drawn: u64,
}

impl TranscriptCache {
    /// `text` as Claude's Markdown, a plan's or a file's (`MarkdownText`).
    pub(super) fn markdown(&self, text: &str) -> Rc<[Block]> {
        self.parsed(text, Reading::Markdown(Html::Skip))
    }

    /// `text` as what the user typed (`UserMarkdown`).
    pub(super) fn user_markdown(&self, text: &str) -> Rc<[Block]> {
        self.parsed(text, Reading::Markdown(Html::Text))
    }

    /// `text` as Claude's in a card of its reply (`MarkdownBlocks`), read by the card's parser.
    pub(super) fn card_markdown(&self, text: &str) -> Rc<[Block]> {
        self.parsed(text, Reading::Card)
    }

    fn parsed(&self, text: &str, reading: Reading) -> Rc<[Block]> {
        let mut cache = self.markdown.borrow_mut();
        let key = (reading, text.len(), cache.hasher.hash_one(text));
        let frame = cache.frame;
        let parsed = cache.parsed.entry(key).or_insert_with(|| Parsed {
            blocks: match reading {
                Reading::Markdown(html) => markdown::parse(text, html),
                Reading::Card => markdown::card::parse(text),
            }
            .into(),
            drawn: frame,
        });
        parsed.drawn = frame;
        parsed.blocks.clone()
    }

    /// The `gasho-ui` block `code` of a reply, read as gasho-web's `ReplyVisual` reads it; a `data-table` is a part
    /// only with `data_table` (the trial feature `reply-data-table`).
    pub(super) fn visual(&self, code: &str, data_table: bool) -> Rc<reply_visual::Read> {
        let mut cache = self.markdown.borrow_mut();
        let key = (i18n::in_use().tag, data_table, code.len(), cache.hasher.hash_one(code));
        let frame = cache.frame;
        let (read, drawn) = cache
            .visuals
            .entry(key)
            .or_insert_with(|| (Rc::new(reply_visual::read_block(code, data_table)), frame));
        *drawn = frame;
        read.clone()
    }

    pub(super) fn visual_turn(&self, scope: VisualScope, streaming: bool) -> VisualTurn {
        let mut cache = self.markdown.borrow_mut();
        let frame = cache.frame;
        if streaming {
            cache.seen.insert(scope, frame);
            VisualTurn::Streaming
        } else if let Some(drawn) = cache.seen.get_mut(&scope) {
            *drawn = frame;
            VisualTurn::Seen
        } else {
            VisualTurn::Past
        }
    }

    /// Cached parse of an `orchestration_delegate` tool result, swept alongside Markdown cache frames.
    #[cfg(feature = "canary")]
    pub(super) fn delegated_tasks(&self, result: &str) -> Rc<[gasho_gpui::trial::orchestration::subtasks::Task]> {
        let mut cache = self.markdown.borrow_mut();
        let key = (result.len(), cache.hasher.hash_one(result));
        let frame = cache.frame;
        if let Some(entry) = cache.delegated_tasks.get_mut(&key) {
            if entry.source.as_ref() == result {
                entry.drawn = frame;
                return entry.items.clone();
            }
            return gasho_gpui::trial::orchestration::subtasks::tasks(result).into();
        }
        let items: Rc<[gasho_gpui::trial::orchestration::subtasks::Task]> =
            gasho_gpui::trial::orchestration::subtasks::tasks(result).into();
        cache.delegated_tasks.insert(
            key,
            CachedSubtasks {
                source: result.into(),
                items: items.clone(),
                drawn: frame,
            },
        );
        items
    }

    /// Cached parse of an `orchestration_collect` tool result, swept alongside Markdown cache frames.
    #[cfg(feature = "canary")]
    pub(super) fn collected_subtasks(
        &self,
        result: &str,
    ) -> Rc<[gasho_gpui::trial::orchestration::subtasks::Collected]> {
        let mut cache = self.markdown.borrow_mut();
        let key = (result.len(), cache.hasher.hash_one(result));
        let frame = cache.frame;
        if let Some(entry) = cache.collected_subtasks.get_mut(&key) {
            if entry.source.as_ref() == result {
                entry.drawn = frame;
                return entry.items.clone();
            }
            return gasho_gpui::trial::orchestration::subtasks::collected(result).into();
        }
        let items: Rc<[gasho_gpui::trial::orchestration::subtasks::Collected]> =
            gasho_gpui::trial::orchestration::subtasks::collected(result).into();
        cache.collected_subtasks.insert(
            key,
            CachedSubtasks {
                source: result.into(),
                items: items.clone(),
                drawn: frame,
            },
        );
        items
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
        cache.seen.retain(|_, drawn| conversation && *drawn >= kept_from);
        #[cfg(feature = "canary")]
        {
            cache.delegated_tasks.retain(|_, entry| entry.drawn >= kept_from);
            cache.collected_subtasks.retain(|_, entry| entry.drawn >= kept_from);
        }
        #[cfg(feature = "canary")]
        self.code_colors.sweep(cache.frame - kept_from);
        cache.frame += 1;
    }

    /// The conversation is drawn anew in this frame.
    pub(super) fn hold(&self) {
        let mut cache = self.markdown.borrow_mut();
        cache.held = cache.frame;
    }

    /// The rows as they were last drawn.
    fn drawn_rows(&self, transcript: &Transcript) -> Rc<Rows> {
        self.rows(transcript, self.laid_out.get())
    }

    fn rows(&self, transcript: &Transcript, layout: Layout) -> Rc<Rows> {
        self.laid_out.set(layout);
        let version = Version::of(transcript);
        let mut rows = self.rows.borrow_mut();
        let items = match &*rows {
            Some((of, laid_out, kept)) if *of == version && *laid_out == layout => return kept.clone(),
            // Laid out anew: grouped as they were.
            Some((of, _, kept)) if *of == version => kept.items.clone(),
            _ => transcript_group::group(&transcript.entries),
        };
        let kept = Rc::new(Rows::of(items, &transcript.entries, layout));
        *rows = Some((version, layout, kept.clone()));
        kept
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

impl Rows {
    fn of(items: Vec<Item>, entries: &[TranscriptEntry], layout: Layout) -> Self {
        let rows = rows_of(&items, entries, layout);
        let sent = sent_prompts(&items, &rows, entries).into();
        Self { items, rows, sent }
    }
}

/// What the "/" list shows (gasho-web's `matches` and `commandsNote`): the skills the name typed could be, each with
/// where in its name the typed text is, or what is said in their place while there are none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlashView {
    pub found: Vec<(SkillInfo, usize)>,
    /// How long the name typed is, to underline it in theirs.
    pub typed: usize,
    pub note: Option<SharedString>,
}

/// What the header of the session's screen shows that the open session's state does not hold.
pub struct View<'a> {
    pub header_open: bool,
    /// The row of the tabs is at the window's top right, where the window's buttons are ([`super::window_controls`]): the
    /// window is wide.
    pub controls_room: bool,
    /// The panel beside the conversation, or over it, where it is under the row of the tabs, which then goes on over it:
    /// where the window has its buttons at its top right. Elsewhere [`super::Root`] lays it out beside all of this.
    pub under_tabs: Option<AnyElement>,
    /// The window is narrower than a computer's screen: the top bar has the session's name, its state and the
    /// header's toggle (gasho-web's `md:hidden` top bar).
    pub narrow: bool,
    pub popover: Option<Popover>,
    pub outside_banner: Option<OutsideBanner>,
    /// The layer the parts of the header that go on moving are laid out over.
    pub(super) layer: &'a Slots,
    /// The panel beside the session (the header lights what opens it).
    pub(super) panel: &'a SidePanel,
    /// The window's height (`100vh`).
    pub tall: Pixels,
    /// As [`footer::FooterView::device`].
    pub device: &'a str,
    /// The row lit of the list of a group of panels, and how far that list is scrolled ([`BoxView::list_active`]).
    #[cfg(feature = "canary")]
    pub(super) list_active: Option<usize>,
    #[cfg(feature = "canary")]
    pub(super) list_scroll: &'a ScrollHandle,
    /// Where the header goes as an island, while it is one (header-island).
    #[cfg(feature = "canary")]
    pub(super) island: Option<&'a super::parts::Spot>,
    /// The controls of the tabs, which the header's are among.
    pub(super) stops: &'a Stops,
}

/// What the message box, and what is over it, show that the open session's state does not hold.
pub struct BoxView<'a> {
    /// As [`View::narrow`].
    pub narrow: bool,
    pub popover: Option<Popover>,
    /// What the "/" list shows, while it shows.
    pub slash: Option<SlashView>,
    /// The emoji the ":" list shows, while it shows, and how long the name typed is (to underline it in theirs).
    pub emoji: Option<(Vec<emoji::Match>, usize)>,
    pub pending: &'a [Pending],
    /// The inputs of the open session that may not have been sent ([`super::Unsent`]).
    pub unsent: Option<UnsentView>,
    /// The field of the list of the turns: the conversation shows a turn at a time where it has its turns (the session
    /// screen only).
    pub page_query: Option<Entity<TextInput>>,
    /// The layers the parts that go on moving are laid out over.
    pub(super) layers: BoxLayers<'a>,
    /// The window is at least 640px wide (Tailwind's `sm:`).
    pub wide: bool,
    /// The window's height (`100vh`).
    pub tall: Pixels,
    /// The buttons of the toolbar that take the focus.
    pub(super) toolbar: &'a super::toolbar_keys::ToolbarFocus,
    /// The row of the open model list or effort menu that is lit.
    pub(super) list_active: Option<usize>,
    /// How far that list is scrolled.
    pub(super) list_scroll: &'a ScrollHandle,
    /// The items other features add to the "＋" menu ([`super::Root::plus_items`]).
    pub(super) plus: Vec<super::plus_menu::PlusItem>,
    /// The focus is within the message box (`focus-within`): its ring is lit.
    pub focus_within: bool,
}

/// Where the transcript last laid out the work going on, which is drawn over it as a view of its own: its clock does
/// not draw the transcript again.
pub(super) type WorkingSlot = Rc<Cell<Option<Bounds<Pixels>>>>;

/// What the transcript shows that the open session's state does not hold.
pub struct TranscriptLook<'a> {
    pub popover: Option<Popover>,
    pub chat_text_size: u16,
    pub pending: &'a [Pending],
    pub working: Option<(&'a Working, WorkingSlot)>,
    /// It shows a turn at a time where it has its turns.
    pub pages: bool,
    /// The window is narrower than a computer's screen (gasho-web's `DESKTOP`).
    pub narrow: bool,
    /// As [`Files::window_height`].
    pub window_height: Pixels,
    /// The layer that draws the parts of the transcript that go on moving, where the transcript is drawn in a cached
    /// view: without one, they move where they are.
    pub(super) layer: Option<&'a Slots>,
    /// What the cards of Claude's replies say of the session, while they are shown.
    pub(super) cards: Option<reply_card::CardsOf>,
    /// The window is at least 640px wide (Tailwind's `sm:`).
    pub(super) wide: bool,
    /// A panel lies over the transcript, which has nothing over the panel.
    pub(super) under_panel: bool,
    /// What the plugins put at the end of the latest reply's card and of the conversation.
    pub(super) ends: super::trial::ConversationEnds,
    /// How much of its top is under the header, in px: what it holds starts under that.
    pub(super) covered: f32,
    /// The rows left out of the transcript, while it is drawn in part.
    pub(super) in_part: Option<rows_in_view::InPart>,
    /// Whether it is ever drawn so.
    pub(super) by_rows: bool,
}

/// framer-motion's `{ duration: 0.16 }`, by which the pill of the instructions sent and the way to the latest come and
/// go (`transcript.tsx`): the opacity by easeOut, as framer-motion hands it to the browser.
pub(super) const FADE: Tween = Tween::new(160, ease::FRAMER_EASE_OUT);
/// The same `{ duration: 0.16 }` for a move or a scale, by easeInOut, as framer-motion makes them itself.
pub(super) const RISE: Tween = Tween::new(160, ease::FRAMER_EASE_IN_OUT);

/// The borders and grounds of the folds of tool calls.
fn fold_border() -> gpui::Rgba {
    border_60()
}

fn fold_ground() -> gpui::Rgba {
    alpha(SURFACE(), 0x99)
}

/// `bg-primary/10`: the ground of what the person sent.
pub(super) fn bubble_ground() -> gpui::Rgba {
    alpha(PRIMARY(), 0x1a)
}

/// `tabs`: where the tabs go ([`session_tabs::view::SessionTabsView`]). `conversation`: where the conversation and the
/// message box go ([`super::composer::view::ComposerView`]).
pub fn render(
    live: &Live,
    detail: &Detail,
    mut view: View<'_>,
    tabs: AnyElement,
    conversation: AnyElement,
    footer_room: footer::Room,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let open = live.open_session();
    let panel = view.under_tabs.take();
    let column = || div().flex_1().min_w_0().h_full().flex().flex_col();
    let tabs = column()
        .when_some(view.outside_banner.clone(), |b, banner| {
            b.child(session_tabs::render_outside_banner(banner, view.controls_room, cx))
        })
        .child(tabs);
    let under = |b: Div| {
        b.when(view.header_open, |b| {
            b.child(under_tabs(super::trial::session_header(
                live,
                detail,
                &view,
                footer_room.width,
                cx,
            )))
        })
        .children(open.and_then(|(machine, session)| super::trial::rerouted(machine, session, view.narrow, view.tall)))
        .child(conversation)
        .when_some(open, |b, (machine, session)| {
            let footer = footer::FooterView {
                popover: view.popover,
                phone: view.narrow,
                room: footer_room,
                device: view.device,
            };
            b.child(under_tabs(footer::render(live, machine, session, &footer, cx)))
        })
    };
    match panel {
        None => under(tabs),
        Some(panel) => tabs.child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .flex()
                .child(under(column()))
                .child(panel),
        ),
    }
}

/// The transcript, with the message box over its end; the pages, over it, as gasho-web puts them. `transcript`:
/// [`render_transcript_area`], or where the view that draws it goes.
pub(super) fn render_conversation(
    live: &Live,
    detail: &Detail,
    input: Entity<TextInput>,
    view: &BoxView<'_>,
    transcript: AnyElement,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let composer = composer::render(live, detail, input, view, cx);
    let paged = view.page_query.is_some() && live.shown_turns().is_some();
    let conversation = div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        // As the conversation ([`super::parts`]): the box's own group in it comes after ([`Root::tab_session`]).
        .tab_group()
        // A click in the conversation, as its rows or its pages draw it, leaves the message box, as it takes a page's
        // focus from gasho-web's. Caught on the way in, as the box's own click is (see `composer`): that one comes
        // after, the box being inside, and takes it back.
        .capture_any_mouse_down(cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
            if event.button == gpui::MouseButton::Left {
                this.leave_box(cx);
            }
        }))
        .map(|b| {
            if !paged {
                return b.child(transcript);
            }
            // The pages go on under the message box's top corners, which is drawn over them.
            b.child(
                div()
                    .debug_selector(|| "pages-room".into())
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .mb(px(-under_composer(live)))
                    .child(transcript),
            )
        });
    if paged {
        return match super::touch::prompt::area() {
            Some(area) => conversation.relative().child(area).child(composer),
            None => conversation.child(composer),
        };
    }
    let known = (detail.composer_height, detail.composer_online);
    let online = offline(live).is_none();
    let offline_room = detail.offline_room.clone();
    let root = cx.entity().downgrade();
    // gasho-web's footer, sticking to the bottom of the conversation, which scrolls on behind it: at most as tall as
    // the conversation. The pointer goes through it to nothing behind it, but the wheel scrolls the conversation.
    let footer = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .max_h_full()
        .flex()
        .flex_col()
        // All of it but over the conversation's scrollbar.
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right(px(THICKNESS))
                .bottom_0()
                .block_mouse_except_scroll()
                .on_mouse_down(MouseButton::Left, cx.listener(Root::press_over_conversation))
                .child(Root::touch_over_conversation()),
        )
        .child(behind_composer())
        .child(composer)
        .child(
            gpui::canvas(
                move |bounds, _, cx| {
                    // The conversation makes room for the note over the box by itself ([`offline_space`]).
                    let height = bounds.size.height - offline_room.get();
                    if (height, online) != known {
                        let root = root.clone();
                        cx.defer(move |cx| {
                            let _ = root.update(cx, |this, cx| this.composer_resized(height, online, cx));
                        });
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        );
    conversation
        .relative()
        .children(super::touch::prompt::area())
        .child(footer)
}

/// How far the conversation goes on under the message box's top: [`PAGE_UNDER_COMPOSER`] while it is shown in pages
/// and the box is the first under it ([`composer::box_on_top`]); where something without a ground is over the box, the
/// page would show through it.
pub(super) fn under_composer(live: &Live) -> f32 {
    if live.shown_turns().is_some() && composer::box_on_top(live) {
        PAGE_UNDER_COMPOSER
    } else {
        0.
    }
}

/// `child` drawn whole, but taking the pointer only above its last `under` pixels, where the message box is drawn
/// over it: the pointer is the box's there, not the page's (a swipe sideways would turn it, a press would pick its
/// text). gpui finds a hitbox only within the mask it was laid out in, and finds the conversation before what [`Root`]
/// draws over it ([`super::parts`]). Laid out as `child` is.
pub(super) fn hit_above(child: AnyElement, under: f32) -> AnyElement {
    if under <= 0. {
        return child;
    }
    HitAbove {
        child,
        under: px(under),
    }
    .into_any_element()
}

struct HitAbove {
    child: AnyElement,
    under: Pixels,
}

impl Element for HitAbove {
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
        (self.child.request_layout(window, cx), ())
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
        let mask = window.content_mask().bounds;
        let bottom = (bounds.bottom() - self.under).clamp(mask.top(), mask.bottom().max(mask.top()));
        let above = Bounds::from_corners(mask.origin, point(mask.right(), bottom));
        window.with_content_mask(Some(ContentMask { bounds: above }), |window| {
            self.child.prepaint(window, cx)
        });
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

/// How far up from the message box the conversation behind it fades (`-top-10`), and how far down the fade comes in
/// (`BLUR_MASK`: from transparent to black over 3.5rem).
const BEHIND_ABOVE: f32 = 40.;
const BEHIND_MASK: f32 = 56.;

/// How dark the conversation behind the message box is, `y` down from where it starts to fade, of `height`: gasho-web's
/// `bg-linear-to-b from-transparent to-background/85` under its `BLUR_MASK`.
fn behind_alpha(y: f32, height: f32) -> f32 {
    0.85 * (y / height) * (y / BEHIND_MASK).min(1.)
}

/// The conversation behind the message box, darkening from 40px above it. gpui draws nothing from what is drawn behind
/// it, so it does not blur it as gasho-web's `backdrop-blur-md` does. It leaves the conversation's scrollbar as it is.
fn behind_composer() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        |bounds, (), window, _| {
            let height = f32::from(bounds.size.height);
            let color = |y: f32| {
                let mut color: Hsla = BACKGROUND().into();
                color.a = behind_alpha(y, height);
                color
            };
            // The fade comes in by a curve over its first 56px, drawn by 8px; it is straight below.
            let mut edges: Vec<f32> = (0..7).map(|i| i as f32 * 8.).filter(|&y| y < height).collect();
            edges.push(height);
            for edge in edges.windows(2) {
                let (top, bottom) = (edge[0], edge[1]);
                window.paint_quad(gpui::fill(
                    Bounds::new(
                        point(bounds.left(), bounds.top() + px(top)),
                        size(bounds.size.width, px(bottom - top)),
                    ),
                    gpui::linear_gradient(
                        180.,
                        gpui::linear_color_stop(color(top), 0.),
                        gpui::linear_color_stop(color(bottom), 1.),
                    ),
                ));
            }
        },
    )
    .absolute()
    .left_0()
    .right(px(THICKNESS))
    .top(px(-BEHIND_ABOVE))
    .bottom_0()
}

/// How the files in the conversation `detail` are shown where it is drawn as `view`.
fn files_drawn(live: &Live, detail: &Detail, view: &TranscriptLook<'_>) -> Files {
    let Transcript {
        machine, session_id, ..
    } = detail.transcript();
    Files {
        narrow: view.narrow,
        wide: view.wide,
        window_height: view.window_height,
        ..Files::of_session(live, live.machines.session(machine, session_id))
    }
}

/// The transcript, or the page of its turns where it has them.
pub(super) fn render_transcript_area(
    live: &Live,
    detail: &Detail,
    view: &TranscriptLook<'_>,
    clock: &Clock,
    cx: &Context<Root>,
) -> AnyElement {
    detail.text_picks.by_rows(view.by_rows);
    let files = files_drawn(live, detail, view);
    let scale = chat_scale(view.chat_text_size);
    match live.pages().filter(|_| view.pages) {
        Some(pages) => {
            let cards = view.cards.as_ref();
            session_pages::render(
                live,
                detail,
                &pages,
                files,
                cards,
                view.wide,
                view.layer,
                &view.ends,
                view.covered,
                scale,
                clock,
                cx,
            )
            .into_any_element()
        }
        None => render_transcript(detail, view, files, offline(live), scale, clock, cx).into_any_element(),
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

    /// The same, as what is above parts of the transcript takes more room or less: it is now `put`, and what was at an
    /// offset is at that `moved` tells.
    #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
    pub(super) fn moved(self, put: Pixels, moved: impl Fn(Pixels) -> Pixels) -> Self {
        let to = moved(self.to);
        // From where it would have come here by now.
        let left = self.to - self.put;
        let from = if left == px(0.) {
            put
        } else {
            to - (to - put) * ((self.to - self.from) / left)
        };
        Self { from, to, put, ..self }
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

#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
impl Glide {
    pub(super) fn to(&self) -> Pixels {
        self.to
    }

    pub(super) fn put(&self) -> Pixels {
        self.put
    }

    /// What is above where it goes to got another height: it goes on from `at`, where the transcript is put at `now`, `to`
    /// where that is by then, in the time it has left.
    pub(super) fn go_on(self, at: Pixels, to: Pixels, now: Instant) -> Self {
        let elapsed = now.saturating_duration_since(self.start).min(self.duration);
        let along = GLIDE_EASE.at(elapsed.as_secs_f32() / self.duration.as_secs_f32());
        Self {
            // As if it had come from there all along.
            from: to + (at - to) / (1. - along).max(1e-3),
            to,
            put: at,
            ..self
        }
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
pub(super) fn glide_frames(glide: Rc<Cell<Option<Glide>>>, scroll: ScrollHandle) -> impl IntoElement {
    gpui::canvas(
        move |_, window, cx| {
            if glide_on(&glide, &scroll, cx.background_executor().now()) {
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
}

/// What the top of the conversation is worked out from. `pending`: an input sent is shown, not in it yet.
fn transcript_input(detail: &Detail, online: bool, pending: bool) -> TranscriptInput<'_> {
    TranscriptInput {
        transcript: detail.transcript(),
        loading: detail.awaited().map(|page| match page {
            Page::Latest => session_ui_state::Loading::Last,
            Page::Older => session_ui_state::Loading::Older,
        }),
        older_error: detail.not_read(Page::Older),
        error: detail.not_read(Page::Latest),
        online,
        pending,
    }
}

/// The name of the open session's working server while that is offline.
pub(super) fn offline(live: &Live) -> Option<&str> {
    let (machine, _) = live.open_session().filter(|(machine, _)| !machine.connected)?;
    Some(&machine.name)
}

/// The room between [`offline_note`] and what is under it: the message box, or what is over that.
const OFFLINE_GAP: f32 = 8.;

/// [`offline_said`] at the bottom of the conversation, shown whole or a turn at a time, in the message box's column over
/// all else there: the one place of the session's screen that says it (4rtofl/Gasho.Epic#1751), in sight wherever the
/// conversation is scrolled (4rtofl/Gasho.Epic#1807). It tells `detail` how much room it takes.
pub(super) fn offline_over_box(live: &Live, detail: &Detail) -> Option<gpui::Div> {
    let room = detail.offline_room.clone();
    room.set(px(0.));
    let name = offline(live)?;
    Some(
        div()
            .relative()
            .flex_none()
            .pb(px(OFFLINE_GAP))
            .child(offline_note(name))
            .child(
                gpui::canvas(move |bounds, _, _| room.set(bounds.size.height), |_, (), _, _| {})
                    .absolute()
                    .inset_0(),
            ),
    )
}

/// The room of [`offline_over_box`] under the end of the conversation shown whole, which goes on behind it: laid out
/// as it is, not drawn. The conversation has it in the frame the note comes in, and stays where it is read.
fn offline_space(name: &str) -> gpui::Div {
    column(offline_note(name)).pb(px(OFFLINE_GAP)).invisible()
}

fn offline_note(name: &str) -> gpui::Div {
    div()
        .debug_selector(|| "offline-note".into())
        .flex()
        .items_start()
        .gap(px(10.))
        .px(px(14.))
        .py(px(10.))
        .rounded(px(14.))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(MUTED_FG())
        .child(
            div()
                .flex_none()
                .mt(px(2.))
                .child(icon("circle-alert", 16., MUTED_FG())),
        )
        .child(div().min_w_0().child(offline_said(name)))
}

pub(super) fn prepend_anchor(
    scroll: &ScrollHandle,
    previous: &[RowId],
    rows: &[RowId],
    added: usize,
) -> Option<(usize, Pixels)> {
    // The rows are the scroll view's children after its first one, the row above them.
    let first = scroll.top_item().saturating_sub(1);
    anchor_after_prepend(first, previous, rows, added, |index| {
        let bounds = scroll.bounds_for_item(index + 1)?;
        Some(bounds.top() + scroll.offset().y - scroll.bounds().top())
    })
}

/// The first row from `first` on that is still there once `added` older entries came, at its index among `rows`,
/// with how far below the top of the view it was (`top_of`).
fn anchor_after_prepend(
    first: usize,
    previous: &[RowId],
    rows: &[RowId],
    added: usize,
    top_of: impl Fn(usize) -> Option<Pixels>,
) -> Option<(usize, Pixels)> {
    // A row at the page boundary can disappear when its tool call or shell command arrives with the older page.
    previous.iter().enumerate().skip(first).find_map(|(index, old)| {
        let top = top_of(index)?;
        let new_index = rows.iter().position(|row| *row == old.after(added))?;
        Some((new_index, top))
    })
}

/// What the rows of the conversation are made with, whichever of them are.
struct RowLook {
    rows: Rc<Rows>,
    files: Files,
    /// The items from this one on are of the latest turn, whose figures are as `live_turn` says.
    live_from: usize,
    live_turn: VisualTurn,
    cards: Option<reply_card::CardsOf>,
    layer: Option<Slots>,
    wide: bool,
    scale: f32,
    /// The time the conversation was drawn at, for the rows made after it.
    clock: Clock,
}

/// The turn of the card of `items`, which answers the entry `prompt`.
fn card_turn<'a>(
    detail: &'a Detail,
    look: &RowLook,
    prompt: Option<usize>,
    items: &'a [Item],
    latest: bool,
) -> reply_card::Turn<'a> {
    let transcript = detail.transcript();
    let first = prompt.or_else(|| items.first().map(Item::entry)).unwrap_or(0);
    reply_card::Turn {
        key: (transcript.start + first as u64).to_string(),
        of: reply_card::Of::Items(items),
        entries: &transcript.entries,
        start: transcript.start,
        prompt: prompt.map(|p| &transcript.entries[p]),
        latest,
        at_work: look.files.at_work,
        label: None,
        timestamp: None,
        title: None,
        carried: None,
        waiting: None,
    }
}

/// The row `index` of the conversation, in its column. `ends`: what the plugins put at the end of the latest reply's
/// card, for that.
fn make_row(
    detail: &Detail,
    look: &RowLook,
    ends: Option<&super::trial::ConversationEnds>,
    clock: &Clock,
    index: usize,
    cx: &Context<Root>,
) -> gpui::Div {
    #[cfg(all(test, target_os = "linux"))]
    rows_in_view::MADE.set(rows_in_view::MADE.get() + 1);
    let transcript = detail.transcript();
    let entries = &transcript.entries;
    let (rows, items) = (&look.rows.rows, &look.rows.items);
    let (files, scale) = (look.files, look.scale);
    let item_row = |item: &Item, files: Files| {
        render_item(
            item,
            transcript.start + item.entry() as u64,
            entries,
            transcript.start,
            clock,
            detail,
            files,
            look.layer.as_ref(),
            scale,
            cx,
        )
    };
    column(match (&rows[index], &look.cards) {
        (
            Row::Card {
                prompt,
                items: range,
                latest,
            },
            Some(cards),
        ) => {
            let turn_items = &items[range.clone()];
            let first = prompt.or_else(|| turn_items.first().map(Item::entry)).unwrap_or(0);
            let start = transcript.start + first as u64;
            let files = Files {
                visual_turn: detail
                    .transcript_cache
                    .visual_turn(VisualScope::Card(start), *latest && files.at_work),
                ..files
            };
            let mut turn = card_turn(detail, look, *prompt, turn_items, *latest);
            // The latest turn goes on with the steps of the turns before it (`useCarried`): those of the
            // last of them, as far as they are loaded.
            if index + 1 == rows.len() && turn.shows_working(cards) {
                let before: Vec<&Range<usize>> = (rows[..index].iter().rev())
                    .filter_map(|row| match row {
                        Row::Card { items, .. } => Some(items),
                        Row::Item(_) => None,
                    })
                    .take(reply_card::CARRIED)
                    .collect();
                turn.carried = reply_card::carried(
                    (before.into_iter().rev()).map(|range| {
                        (
                            reply_turns::reply_steps(&items[range.clone()], entries, true),
                            &entries[..],
                        )
                    }),
                    &[&entries[..]],
                );
            }
            // While the agent works on it, the rows that are not steps, as rows of the conversation
            // (`WorkingTurn`); in its card, those under its activity (`InCard`).
            let (body, files) = if turn.shows_working(cards) {
                (reply_turns::working_body(turn_items, entries), files)
            } else {
                (
                    reply_turns::activity_body(turn_items, entries),
                    Files { in_card: true, ..files },
                )
            };
            let body = body.into_iter().map(|i| item_row(&turn_items[i], files)).collect();
            let drawn = reply_card::Drawn {
                cards,
                state: &detail.reply_cards,
                wide: look.wide,
                layer: look.layer.as_ref(),
                scale,
                clock,
                detail,
                files,
                pages: None,
                ends,
            };
            reply_card::render(&turn, body, &drawn, cx)
        }
        (Row::Item(i), _) => item_row(
            &items[*i],
            Files {
                visual_turn: if *i >= look.live_from {
                    look.live_turn
                } else {
                    VisualTurn::Past
                },
                ..files
            },
        ),
        // Not laid out in cards without them.
        (Row::Card { .. }, None) => div().into_any_element(),
    })
}

fn render_transcript(
    detail: &Detail,
    view: &TranscriptLook<'_>,
    files: Files,
    offline: Option<&str>,
    scale: f32,
    clock: &Clock,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let pending = view.pending;
    let transcript = detail.transcript();
    detail.forget_cut_short(files.online);
    let anchor = detail
        .prepend_anchor
        .take()
        .map(|(index, top)| (index, top, Rc::new(Cell::new(None))));
    // `text-center text-sm text-muted-foreground`.
    let note = |text: Cow<'static, str>| {
        div()
            .text_center()
            .tw_text_sm_by(scale)
            .text_color(MUTED_FG())
            .child(text)
    };
    // Always the first child, so that the items keep their index for scrolling when it changes.
    let top = match TranscriptTop::new(&transcript_input(detail, files.online, !pending.is_empty())) {
        TranscriptTop::Row(row) => {
            // Always the same height, so that what is on screen does not move when it changes.
            let line = div()
                .flex()
                .flex_none()
                .h_6()
                .justify_center()
                .items_center()
                .gap_2()
                .tw_text_xs_by(scale)
                .text_color(MUTED_FG());
            match row {
                TopRow::Failed { said, again } => line
                    .child(div().min_w_0().truncate().text_color(DESTRUCTIVE()).child(said))
                    .when(again, |row| {
                        row.child(pill_button(
                            ("retry-older", i18n::text("common-retry")),
                            scale,
                            detail,
                            cx,
                            |this, _, cx| this.retry_older(cx),
                        ))
                    }),
                TopRow::Reading => line
                    .child(place(
                        // `animate-spin` without `motion-reduce:animate-none`: it turns all the same.
                        anim::spinner("older-loading", "loader-circle", 14., MUTED_FG()),
                        view.layer,
                    ))
                    .child(i18n::text("conversation-loading-older")),
                TopRow::Blank => line,
            }
        }
        // The latest page is asked for once, as the session opens or its working server connects.
        TranscriptTop::InPlace(InPlace::Failed(said)) => div()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap_2()
            .tw_text_sm_by(scale)
            .text_color(DESTRUCTIVE())
            .child(said)
            .child(pill_button(
                ("reload", i18n::text("common-retry")),
                scale,
                detail,
                cx,
                |this, _, cx| this.reload(cx),
            )),
        TranscriptTop::InPlace(InPlace::Note(said)) => note(said),
        TranscriptTop::InPlace(InPlace::Offline) | TranscriptTop::Nothing => div(),
    };
    let entries = &transcript.entries;
    let layout = Layout {
        cards: view.cards.is_some(),
        at_work: files.at_work,
    };
    let grouped = detail.transcript_cache.rows(transcript, layout);
    let items = &grouped.items;
    let look = RowLook {
        // Where the latest turn starts, after the last instruction sent (gasho-web's `latestTurnFrom`): its replies may
        // still be being written while the agent works.
        live_from: items
            .iter()
            .rposition(|item| sent_entry(item, entries))
            .map_or(0, |i| i + 1),
        live_turn: detail.transcript_cache.visual_turn(VisualScope::Rows, files.at_work),
        rows: grouped.clone(),
        files,
        cards: view.cards.clone(),
        layer: view.layer.cloned(),
        wide: view.wide,
        scale,
        clock: Clock::new(clock.now),
    };
    let measured = (detail.row_heights.measures()).then(|| rows_in_view::told_apart(detail, &look));
    let makes = Rc::new(rows_in_view::Makes {
        root: cx.weak_entity(),
        look,
        text_after: Cell::new(false),
    });
    let prefetches = detail.can_load_older() && detail.not_read(Page::Older).is_none();
    let rows = div()
        .when(prefetches, |view| {
            let root = cx.entity().downgrade();
            let scroll = detail.scroll.clone();
            let at = trial::Conversation::now();
            view.on_children_prepainted(move |_, _, cx| {
                if near_transcript_top(scroll.offset().y, scroll.bounds().size.height) {
                    let root = root.clone();
                    cx.defer(move |cx| {
                        root.update(cx, |root, cx| at.on(root, |root| root.prefetch_older(cx)))
                            .ok();
                    });
                }
            })
        })
        .id("transcript")
        .track_scroll(&detail.scroll)
        .flex_1()
        .min_h_0()
        .scroll_down()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        // Its space at the top and the bottom is in its rows: on the scroll box itself, it would keep it from shrinking
        // under the permission requests.
        .child(column(div().pt(px(16. + view.covered)).child(top)))
        .children((0..grouped.rows.len()).map(|index| {
            if let Some((height, text)) = view.in_part.as_ref().and_then(|part| part.left_out(index)) {
                return LeftOut {
                    row: index,
                    height,
                    text,
                    makes: makes.clone(),
                }
                .into_any_element();
            }
            let row = make_row(detail, &makes.look, Some(&view.ends), clock, index, cx);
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
        .children(pending.iter().map(|p| {
            column(render_pending(
                &format!("pending-{}", p.request_id),
                p,
                detail,
                scale,
                cx,
            ))
        }))
        .when_some(view.working.clone(), |b, (work, slot)| {
            b.child(column(working_slot(work, clock.now, scale, slot)).flex_none())
        })
        .children(super::trial::conversation_end(&view.ends, |end| end, cx).map(|end| column(end).flex_none()))
        // `pb-12` under the rows, and the message box over the end of the conversation, with the note over it.
        .child(
            div()
                .flex_none()
                .w_full()
                .children(offline.map(offline_space))
                .child(div().h(END_GAP + detail.composer_height)),
        )
        .scrollbars()
        .handle(&detail.scroll)
        // The column stays over the message box's, which has no bar.
        .beside_content()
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
    // What is over the end of the conversation has room under its last row.
    let last = detail.scroll.children_count().checked_sub(1);
    let room = last.and_then(|last| detail.scroll.bounds_for_item(last));
    let under = room.map_or(px(0.), |room| room.size.height - END_GAP);
    let hold = super::trial::hold_text(detail, "conversation", None, under);
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        // Before the transcript: its prepaint scrolls the transcript before the transcript is placed in the frame.
        .child(glide_frames(detail.glide.clone(), detail.scroll.clone()))
        .child(detail.text_picks.autoscroll_frames(detail.scroll.clone()))
        .children(hold)
        .children(hold_under_videos(detail, None, &detail.scroll))
        .child(rows)
        .child((detail.row_heights).placed(detail.scroll.clone(), detail.text_picks.clone(), measured))
        .when(!view.under_panel, |b| {
            b.child(render_sent_prompts(
                grouped.sent.clone(),
                clock,
                detail,
                view.popover == Some(Popover::SentPrompts),
                view.covered,
                scale,
                cx,
            ))
        })
}

/// The room between the end of the conversation shown whole and what is over it.
const END_GAP: Pixels = px(32.);
const READING_LINE: Pixels = px(120.);
const SENT_GAP: Pixels = px(16.);
/// The border the list of the messages sent keeps its place by, under its face's.
const MENU_EDGE: Pixels = px(1.);

struct SentPrompt {
    row: usize,
    label: SharedString,
    /// When it was recorded.
    at: Option<f64>,
}

/// Whether `item` is an instruction the person sent (gasho-web's `sentEntry`).
fn sent_entry(item: &Item, entries: &[TranscriptEntry]) -> bool {
    let Item::Entry { entry, .. } = item else {
        return false;
    };
    let entry = &entries[*entry];
    !entry.unreadable && !entry.interrupted && entry.sent_by_person()
}

fn sent_prompts(items: &[Item], rows: &[Row], entries: &[TranscriptEntry]) -> Vec<SentPrompt> {
    let image = i18n::text("conversation-image");
    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let Row::Item(item) = row else {
                return None;
            };
            if !sent_entry(&items[*item], entries) {
                return None;
            }
            let Item::Entry { entry, .. } = &items[*item] else {
                return None;
            };
            let entry = &entries[*entry];
            let label = entry
                .blocks
                .iter()
                .flat_map(|block| match block {
                    TranscriptBlock::Text { text, .. } => text.lines(),
                    TranscriptBlock::Image => image.lines(),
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
    covered: f32,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    // The list says when each was sent, as it is laid out after this.
    let times: Vec<Option<String>> = sent
        .iter()
        .map(|item| item.at.map(|at| clock.time_of_day(at)))
        .collect();
    let transcript = detail.scroll.clone();
    let list = detail.sent_prompts_scroll.clone();
    let highlight = detail.sent_highlight;
    let center = detail.sent_center.clone();
    let root = cx.entity().downgrade();
    let stop = detail.over.stop("sent-prompts", cx);
    // The pill is drawn over what the page draws, the Viewer of a file too: it is not drawn while the Viewer is open, nor
    // in a panel, whose list would open over the open session's conversation.
    let hidden = trial::viewing_file(detail) || trial::Conversation::now().in_panel();
    let viewing = detail.viewing();
    // The scroll handle has the current frame's row bounds only after the scroll box's prepaint.
    gpui::canvas(
        move |bounds, window, cx| {
            if hidden {
                return;
            }
            let viewport = transcript.bounds();
            let reading = reading_prompt(&sent, -transcript.offset().y, open, |row| {
                let row = transcript
                    .bounds_for_item(row)
                    .expect("sent prompt is a transcript row");
                (row.top() - viewport.top(), row.bottom() - viewport.top())
            })
            .filter(|_| !super::touch::prompt::fills());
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
            // Deferred, it would be drawn over the image open over the window. What it says is kept meanwhile, for it
            // to be back at once as the image closes.
            if viewing {
                return;
            }
            // Shown only once it has come in.
            let active = reading.filter(|_| shown);

            let width = (bounds.size.width - px(24.)).clamp(px(0.), px(COLUMN));
            let pill_height = chat_px(20., scale);
            let toggle_root = root.clone();
            let key_root = root.clone();
            // `border-border`, `hover:border-border-hover` and `data-[state=open]:border-border-hover`.
            let rest = if open { border_hover() } else { border() };
            // Drawn while it is hidden as well, for it to come in from there: it takes no pointer then.
            let pill = div()
                .id("sent-prompts-pill")
                .debug_selector(|| "sent-prompts-pill".into())
                .flex()
                .max_w_full()
                .h(pill_height)
                .items_center()
                .gap_1p5()
                .pl(px(10.))
                .pr_2()
                .rounded_full()
                .border_1()
                .border_color(rest)
                .bg(alpha(SURFACE(), 0xf2))
                // `shadow-[0_10px_30px_rgba(0,0,0,0.6)]` under `ring-1 ring-white/5`.
                .shadow(with_ring(
                    vec![css_shadow(0., 10., 30., 0., shadow(alpha(0x000000, 0x99)))],
                    1.,
                    overlay(0x0d),
                ))
                .text_size(chat_px(12., scale))
                .text_color(FOREGROUND())
                .when(active.is_some(), |pill| {
                    // Radix opens it as the button goes down.
                    pill.block_mouse_except_scroll()
                        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                            if event.modifiers.control {
                                return;
                            }
                            // The list has the keys, not the pill: a press gives it no focus.
                            window.prevent_default();
                            let _ = toggle_root.update(cx, |this, cx| this.toggle_sent_prompts(window, cx));
                        })
                        .track_focus(&stop.focus)
                        .on_key_down(move |event: &KeyDownEvent, _, cx| {
                            // Open, the list takes the keys (`Root::sent_prompts_key`).
                            let key = &event.keystroke;
                            let opens = matches!(key.key.as_str(), "enter" | "space" | "down");
                            if open || !opens || event.is_held || key.modifiers.modified() {
                                return;
                            }
                            cx.stop_propagation();
                            let _ = key_root.update(cx, |this, cx| this.open_sent_prompts_by_key(cx));
                        })
                })
                .hover_colors(HoverColors::default().border(rest, if active.is_some() { border_hover() } else { rest }))
                .child(icon("message-square", 12., MUTED_FG()).flex_none())
                .child(div().min_w_0().truncate().child(said))
                .child(div().flex_none().child(anim::chevron(
                    "sent-prompts-chevron",
                    Turn::Half,
                    open,
                    12.,
                    MUTED_FG(),
                    Tween::TRANSITION,
                )))
                .focus_ring(Some(&stop.focus))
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
            let mut overlay = div()
                .w(width)
                .flex()
                .flex_col()
                .items_center()
                .child(pill)
                .into_any_element();
            overlay.layout_as_root(
                size(AvailableSpace::Definite(width), AvailableSpace::MaxContent),
                window,
                cx,
            );
            let pill_top = bounds.top() + px(covered + 6.);
            window.defer_draw(
                overlay,
                point(bounds.left() + (bounds.size.width - width) / 2., pill_top),
                // On a device used by touch, what opens over the message box reaches it once the keyboard is up, and is
                // drawn over it.
                if super::touch::on() { 0 } else { 1 },
                None,
            );

            let Some(active) = active.filter(|_| open) else {
                return;
            };
            // Radix's menu, `sideOffset={6}` under the pill and `align="center"` on it, kept 12px inside the window
            // (`collisionPadding={12}`): `w-[min(36rem,calc(100vw-24px))]`,
            // `max-h-[min(24rem,var(--radix-dropdown-menu-content-available-height))]`.
            let seen = super::touch::visible(window);
            let menu_width = px(576.).min(seen.size.width - px(24.)).max(px(0.));
            let menu_top = pill_top + pill_height + px(6.);
            let max_height = px(384.).min(seen.bottom() - menu_top - px(12.)).max(px(0.));
            let menu_left = (bounds.left() + (bounds.size.width - menu_width) / 2.)
                .min(seen.right() - px(12.) - menu_width)
                .max(seen.left() + px(12.));
            let current = sent.len() - 1 - active;
            let dismiss_root = root.clone();
            let face = div()
                .rounded(px(RADIUS_2XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .shadow(TwShadow::Xl.layers());
            let centered_list = list.clone();
            let ink = MUTED_ON_GRAY();
            // `animate-in fade-in-0 zoom-in-95`, as a menu of gasho-web comes in.
            let mut menu = enter::panel(
                "sent-prompts-menu-enter",
                div().w(menu_width).flex().flex_col(),
                face,
                div()
                    .on_children_prepainted(move |_, window, _| {
                        if center.replace(false)
                            && let Some(item) = centered_list.bounds_for_item(current + 1)
                        {
                            let (top, client) = in_menu(&centered_list, item);
                            centered_list.set_offset(point(px(0.), -centered(top, item.size.height, client)));
                            window.request_animation_frame();
                        }
                    })
                    .id("sent-prompts-menu")
                    .debug_selector(|| "sent-prompts-menu".into())
                    .flex()
                    .flex_col()
                    .max_h(max_height)
                    .scroll_down()
                    .track_scroll(&list)
                    .p_1p5()
                    // The face draws the border: this keeps its place.
                    .border_1()
                    .border_color(gpui::transparent_black())
                    // Out of the conversation's text (a portal): `text-xs` at its own size.
                    .tw_text_xs()
                    .text_color(FOREGROUND())
                    .occlude()
                    .on_mouse_down_out(move |_, _, cx| {
                        let _ = dismiss_root.update(cx, |this, cx| this.dismiss_popover(cx));
                    })
                    // It opens at the message being read, in its middle, once its items are laid out.
                    .child(
                        div()
                            .px(px(10.))
                            .pt_1()
                            .pb_1p5()
                            .text_color(MUTED_FG())
                            .child(i18n::text("conversation-sent")),
                    )
                    .children(sent.iter().enumerate().rev().enumerate().map(|(shown, (index, item))| {
                        let root = root.clone();
                        let hover_root = root.clone();
                        let leave_root = root.clone();
                        let row = item.row;
                        let current = index == active;
                        div()
                            .id(("sent-prompt", row))
                            .debug_selector(move || format!("sent-prompt-{shown}"))
                            .flex()
                            .items_start()
                            .gap_3()
                            .px(px(10.))
                            .py_1p5()
                            .rounded(px(RADIUS_XL))
                            .border_1()
                            .border_color(if current {
                                border()
                            } else {
                                gpui::transparent_black().into()
                            })
                            .when(current, |b| {
                                b.bg(selected_bg(HIGHLIGHT())).text_color(selected_fg(FOREGROUND()))
                            })
                            .when(highlight == Some(shown), |b| {
                                b.bg(if current {
                                    selected_bg(SURFACE_HOVER())
                                } else {
                                    row_hover_bg(SURFACE_HOVER())
                                })
                            })
                            // Radix's item takes the highlight as the pointer moves on it, and gives it up as it leaves.
                            .on_mouse_move(move |_, _, cx| {
                                let _ = hover_root.update(cx, |this, cx| this.highlight_sent(Some(shown), cx));
                            })
                            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                            .on_hover(move |hovered, _, cx| {
                                if !hovered {
                                    let _ = leave_root.update(cx, |this, cx| this.unhighlight_sent(shown, cx));
                                }
                            })
                            .on_click(move |_, _, cx| {
                                let _ = root.update(cx, |this, cx| this.pick_sent_prompt(row, cx));
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .line_clamp(2)
                                    .text_ellipsis()
                                    .child(item.label.clone()),
                            )
                            .children(
                                times[index]
                                    .clone()
                                    .map(|time| div().flex_none().tabular_nums().text_color(ink).child(time)),
                            )
                    }))
                    .scrollbars()
                    .handle(&list),
            )
            .into_any_element();
            menu.layout_as_root(
                size(AvailableSpace::Definite(menu_width), AvailableSpace::MaxContent),
                window,
                cx,
            );
            window.defer_draw(menu, point(menu_left, menu_top), 1, None);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

/// Where `item` of the list of the messages sent is, from the top of what it scrolls, and how tall the list shows.
fn in_menu(list: &ScrollHandle, item: Bounds<Pixels>) -> (Pixels, Pixels) {
    let shown = list.bounds();
    (item.top() - shown.top() - MENU_EDGE, shown.size.height - MENU_EDGE * 2.)
}

/// Where a list is scrolled, from its top, for an item at `top`, `height` tall, to be in its middle, `client` tall: as
/// the list of the messages sent opens at the one being read (gasho-web's `openAtActive`).
fn centered(top: Pixels, height: Pixels, client: Pixels) -> Pixels {
    top - (client - height) / 2.
}

/// Where a list scrolled at `scrolled` is scrolled for an item at `top`, `height` tall, to be seen, as Chromium scrolls
/// to what takes the focus (`CenterIfNeeded`): not, when it is seen whole; to its nearest edge, when in part; to the
/// middle, when not at all.
fn revealed(top: Pixels, height: Pixels, scrolled: Pixels, client: Pixels) -> Option<Pixels> {
    let bottom = top + height;
    let seen = bottom.min(scrolled + client) - top.max(scrolled);
    if seen >= height || seen >= client {
        None
    } else if seen > px(0.) {
        let below = bottom > scrolled + client && height < client;
        let above_and_taller = bottom < scrolled + client && height > client;
        Some(if below || above_and_taller {
            bottom - client
        } else {
            top
        })
    } else {
        Some(centered(top, height, client))
    }
}

/// The item of the list of the messages sent, of `len`, that `key` moves the highlight to from `from`, as Radix's menu
/// moves it: from none, ↓ PageUp Home to the first and ↑ PageDown End to the last; from an item, ↑↓ to the one before
/// or after it without going round, Home PageUp to the first and End PageDown to the last.
fn sent_step(from: Option<usize>, key: &str, len: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(match (from.map(|at| at.min(last)), key) {
        (None, "down" | "pageup" | "home") | (Some(_), "home" | "pageup") => 0,
        (None, "up" | "pagedown" | "end") | (Some(_), "end" | "pagedown") => last,
        (Some(at), "down") => (at + 1).min(last),
        (Some(at), "up") => at.saturating_sub(1),
        _ => return None,
    })
}

/// Moves the highlight of the open list of the messages sent as `key` moves it, and scrolls the list to it: whether
/// the key moves it.
pub(super) fn step_sent_highlight(detail: &mut Detail, key: &str) -> bool {
    let len = detail.transcript_cache.drawn_rows(detail.transcript()).sent.len();
    let Some(to) = sent_step(detail.sent_highlight, key, len) else {
        return false;
    };
    detail.sent_highlight = Some(to);
    let list = &detail.sent_prompts_scroll;
    if let Some(item) = list.bounds_for_item(to + 1) {
        let (top, client) = in_menu(list, item);
        if let Some(scrolled) = revealed(top, item.size.height, -list.offset().y, client) {
            list.set_offset(point(px(0.), -scrolled));
        }
    }
    true
}

/// The row of the transcript of the message sent highlighted in the list of them.
pub(super) fn highlighted_sent_row(detail: &Detail) -> Option<usize> {
    let rows = detail.transcript_cache.drawn_rows(detail.transcript());
    let at = rows.sent.len().checked_sub(detail.sent_highlight? + 1)?;
    Some(rows.sent[at].row)
}

/// Where the transcript is scrolled, as gpui has it, to show the row at `top` (from the top of what it scrolls)
/// [`SENT_GAP`] under its top: gasho-web's `scrollToSent`.
pub(super) fn sent_offset(top: Pixels, max: Pixels) -> Pixels {
    -(top - SENT_GAP).clamp(px(0.), max)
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
                .tw_text_sm_by(scale)
                .child(pondering_star(shown))
                .child(pondering_word(format!("{}…", work.phrase.text).into(), shown))
                .when_some(work.meta(now), |b, meta| {
                    b.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .tw_text_xs_by(scale)
                            .tabular_nums()
                            .text_color(MUTED_FG())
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
                    .tw_text_xs_by(scale)
                    .text_color(MUTED_FG())
                    .child("⎿")
                    .child(div().min_w_0().truncate().font_family(MONO).child(tool)),
            )
        })
}

/// Claude's orange, of the star and the word (`.dark .pondering`), and the lighter orange of the light over the word;
/// in Light, `.pondering`'s.
const PONDERING_INK: Shade = Shade::new(0xd77757, 0xb5502f);
const PONDERING_SHINE: Shade = Shade::new(0xf6cbb7, 0xf0a383);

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
            // Android draws ✳ with its emoji, U+FE0E or not, unless a font that has it is asked for (`fonts::load`).
            .when(cfg!(target_os = "android"), |star| star.font_family("DejaVu Sans"))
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
                line.paint(bounds.origin, line_height, gpui::TextAlign::Left, None, window, cx)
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
pub(super) struct AnchorElement {
    pub(super) child: AnyElement,
    pub(super) layout: Rc<Cell<Option<LayoutId>>>,
    pub(super) restore: Option<(ScrollHandle, Pixels)>,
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
        if self.restore.is_none() {
            // It is of this frame alone.
            self.layout.set(None);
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

/// A row of the transcript's column: as wide as the pane less its sides, at most [`COLUMN`], as the message box is.
// Wrapping in a full-width centered row lets Taffy clamp the inner column to `COLUMN` before measuring its height.
pub(super) fn column(content: impl IntoElement) -> gpui::Div {
    centered_column(column_content().child(content))
}

fn column_content() -> gpui::Div {
    div().flex_1().min_w_0().max_w(px(COLUMN))
}

/// The sides are out of the column, as the message box has them out of its `max_w(COLUMN)`: their edges are the same.
fn centered_column(content: gpui::Div) -> gpui::Div {
    div().w_full().flex().justify_center().px_6().child(content)
}

/// A small round button of words, for loading the transcript.
/// A `button` of the conversation (`rounded-full border px-2.5 py-0.5`), which the keys come to, with the browser's
/// ring.
fn pill_button(
    (id, label): (&'static str, Cow<'static, str>),
    scale: f32,
    detail: &Detail,
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> AnyElement {
    let stop = detail.stops.stop(id, cx);
    stop.presses(div().id(id), BUTTON_KEYS, act(cx, f))
        .flex_none()
        .whitespace_nowrap()
        .px(px(10.))
        .py(px(2.))
        .rounded_full()
        .border_1()
        .border_color(border())
        .tw_text_xs_by(scale)
        .text_color(MUTED_FG())
        .cursor_pointer()
        .hover_now(|b| b.text_color(FOREGROUND()))
        .child(label)
        .focus_ring(Some(&stop.focus))
        .button_outline()
        .into_any_element()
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
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    match item {
        Item::Entry { entry, parts } => render_entry(
            &entries[*entry],
            parts,
            number,
            entries,
            clock,
            detail,
            files,
            layer,
            scale,
            cx,
        ),
        Item::ToolRun {
            calls,
            error_count,
            is_sidechain,
        } => div()
            .flex()
            .flex_col()
            .gap_2()
            .tw_text_sm_by(scale)
            .when(*is_sidechain, |b| b.child(sidechain_label(scale)))
            .child(tools_fold(
                calls,
                *error_count,
                entries,
                start,
                detail,
                files,
                layer,
                scale,
                cx,
            ))
            .into_any_element(),
        Item::Shell { entry, command, output } => shell_card(
            &format!("shell-output-{number}"),
            command.as_deref(),
            output.as_ref(),
            time_of(&entries[*entry], clock),
            &detail.text_picks,
            scale,
        )
        .into_any_element(),
        // Known by the summary, which is after its mark: the mark may come later, with an older page.
        Item::Compaction { entry, summary } => render_compaction(
            number + u64::from(summary.is_some() && entries[*entry].compaction.as_deref() == Some("mark")),
            summary.as_deref(),
            time_of(&entries[*entry], clock),
            detail,
            scale,
            cx,
        ),
    }
}

/// What Claude told a subagent, and what the subagent did, are marked so.
fn sidechain_label(scale: f32) -> impl IntoElement {
    div()
        .text_size(chat_px(10., scale))
        .text_color(MUTED_FG())
        .child(i18n::text("conversation-subagent"))
}

/// The time of day an entry was recorded (gasho-web's `clockTime`).
pub(super) fn time_of(entry: &TranscriptEntry, clock: &Clock) -> Option<String> {
    entry.ts.as_deref().and_then(parse_iso).map(|at| clock.time_of_day(at))
}

/// An entry, as gasho-web's `EntryView` draws it: what the person sent in a bubble on the right, Claude Code's notes
/// small and slanted, the rest on the left. One that cannot be read, or that marks an interruption, says so.
#[allow(clippy::too_many_arguments)]
fn render_entry(
    entry: &TranscriptEntry,
    parts: &[Part],
    number: u64,
    entries: &[TranscriptEntry],
    clock: &Clock,
    detail: &Detail,
    files: Files,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let line = |color: gpui::Rgba, name: &'static str| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .tw_text_xs_by(scale)
            .text_color(rgb(color))
            .child(icon(name, 14., rgb(color)))
    };
    if entry.unreadable {
        return line(DESTRUCTIVE(), "circle-alert")
            .child(i18n::text("conversation-unreadable"))
            .into_any_element();
    }
    if entry.interrupted {
        return line(rgb(AMBER_400), "triangle-alert")
            .child(i18n::text("conversation-interrupted"))
            .children(time_of(entry, clock).map(|t| div().text_color(MUTED_FG()).child(t)))
            .into_any_element();
    }
    let key = format!("md-{number}");
    let system = entry.role == TranscriptRole::System;
    // In a card, Claude's own tool calls are in its activity.
    let own_calls_shown = !files.in_card || entry.is_sidechain;
    let shown = parts
        .iter()
        .filter(|part| own_calls_shown || !matches!(part, Part::Call(_)))
        .map(|part| match *part {
            Part::Said(b) => match &entry.blocks[b] {
                TranscriptBlock::Text { text, .. } if entry.role == TranscriptRole::Assistant && files.in_card => {
                    reply_body(
                        &format!("{key}-{b}"),
                        &detail.transcript_cache.card_markdown(text),
                        Look::Card,
                        detail,
                        files,
                        layer,
                        scale,
                        cx,
                    )
                }
                TranscriptBlock::Text { text, .. } if entry.role == TranscriptRole::Assistant => reply_body(
                    &format!("{key}-{b}"),
                    &detail.transcript_cache.markdown(text),
                    Look::Text,
                    detail,
                    files,
                    layer,
                    scale,
                    cx,
                ),
                // The files sent from Gasho are in the user's text, which no one else's has. Claude Code's notes are as
                // written.
                TranscriptBlock::Text { text, .. } => {
                    user_text(&format!("{key}-{b}"), text, !system, detail, files, px(8.), scale, cx)
                }
                _ => image_mark(scale).into_any_element(),
            },
            Part::Call(call) => tool_fold(
                &call,
                &fold_key(number, call.at.block),
                entries,
                detail,
                files,
                scale,
                cx,
            )
            .into_any_element(),
            Part::Sent { block, error } => match &entry.blocks[block] {
                TranscriptBlock::ToolUse { sent: Some(sent), .. } => {
                    let error = error.and_then(|at| match &entries[at.entry].blocks[at.block] {
                        TranscriptBlock::ToolResult { content, .. } if content.is_empty() => {
                            Some(i18n::text("conversation-no-reason"))
                        }
                        TranscriptBlock::ToolResult { content, .. } => Some(content.as_str().into()),
                        _ => None,
                    });
                    let key = fold_key(number, block);
                    render_sent(&key, sent, error.as_deref(), detail, files, layer, scale, cx).into_any_element()
                }
                _ => div().into_any_element(),
            },
            Part::Result(b) => match &entry.blocks[b] {
                TranscriptBlock::ToolResult { content, is_error, .. } => {
                    orphan_result(&fold_key(number, b), content, *is_error, detail, scale, cx).into_any_element()
                }
                _ => div().into_any_element(),
            },
        });
    if entry.sent_by_person() {
        return div()
            // Left padding of 15% fixes the column container's inner width to 85% on every pass, so height
            // measurement and final paint wrap at the same width while short bubbles shrink to content on the right.
            .debug_selector(|| "user-row".into())
            .w_full()
            .pl(relative(0.15))
            .flex()
            .flex_col()
            .items_end()
            .child(
                div()
                    .debug_selector(|| "user-bubble".into())
                    .max_w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(16.))
                    .rounded_br(px(6.))
                    .bg(bubble_ground())
                    .tw_text_sm_by(scale)
                    .children(shown)
                    .children(time_of(entry, clock).map(|t| {
                        div()
                            .debug_selector(|| "user-time".into())
                            .flex()
                            .justify_end()
                            .text_size(chat_px(10., scale))
                            .text_color(MUTED_ON_GRAY())
                            .child(div().whitespace_nowrap().child(t))
                    })),
            )
            .into_any_element();
    }
    if system {
        return div()
            .flex()
            .flex_col()
            .tw_text_xs_by(scale)
            .italic()
            .text_color(MUTED_FG())
            .children(shown)
            .into_any_element();
    }
    let only_results = entry
        .blocks
        .iter()
        .all(|b| matches!(b, TranscriptBlock::ToolResult { .. }));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .tw_text_sm_by(scale)
        .when(only_results, |b| b.pl_5())
        .when(entry.is_sidechain, |b| b.child(sidechain_label(scale)))
        .children(shown)
        .into_any_element()
}

/// What the user typed, as Markdown, with the files sent from Gasho as chips in their places, as gasho-web's
/// `UserText`: an image as a small picture of it. Its parts are `gap`
/// apart, as what they are drawn in spaces them (`space-y-2` in a bubble, nothing on a page), but the files: the 4px
/// below them (their `mb-1`) takes the place of the gap after them.
#[allow(clippy::too_many_arguments)]
pub(super) fn user_text(
    key: &str,
    text: &str,
    markdown: bool,
    detail: &Detail,
    files: Files,
    gap: Pixels,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(gap)
        .children(message_parts(text).into_iter().enumerate().map(|(i, part)| {
            // The first part keeps the key the whole text had, and the code blocks in it what was copied.
            let key = if i == 0 { key.to_owned() } else { format!("{key}-{i}") };
            match part {
                MessagePart::Text(typed) if markdown => trial::comments_sent(&key, &typed, &detail.text_picks, scale)
                    .unwrap_or_else(|| {
                        div()
                            .debug_selector(|| "user-said".into())
                            .flex()
                            .flex_col()
                            .child(markdown_body(
                                &key,
                                &detail.transcript_cache.user_markdown(&typed),
                                detail,
                                scale,
                                &detail.text_picks,
                                cx,
                            ))
                            .into_any_element()
                    }),
                // A system entry's text, as written (`whitespace-pre-wrap`).
                MessagePart::Text(typed) => div()
                    .leading_relaxed()
                    .child((detail.text_picks).text_in(Kind::Paragraph, key, typed.trim_matches('\n').to_owned()))
                    .into_any_element(),
                MessagePart::Files(sent) => div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_x(px(6.))
                    .gap_y(px(4.))
                    .mb(px(4.) - gap)
                    .children(sent.into_iter().enumerate().map(|(j, file)| {
                        let id = format!("attachment-{key}-{j}");
                        let stop = detail.stops.stop(id.clone(), cx);
                        let never = never_said(file.path, detail);
                        let shown = match never {
                            Some(_) => AttachmentShown::Chip,
                            None => attachment_shown(file.name, detail.media.get(file.path), files),
                        };
                        match shown {
                            AttachmentShown::Chip => {
                                attachment_chip((&id, &stop), file.path, file.name, never, files.online, scale, cx)
                                    .into_any_element()
                            }
                            shown => attachment_thumbnail((&id, &stop), file.path, file.name, shown, cx),
                        }
                    }))
                    .into_any_element(),
            }
        }))
        .into_any_element()
}

/// How a file the user sent is shown in its message.
enum AttachmentShown {
    /// By its name.
    Chip,
    /// An empty box of the picture's size, while the image is read: the conversation does not move when it comes.
    Reading,
    Picture(Arc<gpui::RenderImage>),
}

/// An image as a small picture while the conversation shows them and the working server is connected:
/// read, or being read or about to be. Its chip again while the server is away or when it could not be read or shown,
/// as gasho-web's `AttachmentChip` falls back to it; the chip still opens what was read.
fn attachment_shown(name: &str, entry: Option<&ImageState>, files: Files) -> AttachmentShown {
    if !files.thumbnails || !files.online || !is_attached_image(name) {
        return AttachmentShown::Chip;
    }
    match entry {
        Some(Media::Done(Outcome::Loaded(image))) => AttachmentShown::Picture(image.clone()),
        None | Some(Media::Reading(_)) => AttachmentShown::Reading,
        Some(Media::Done(Outcome::Failed | Outcome::Unsupported(_))) => AttachmentShown::Chip,
    }
}

/// An image the user sent as a small picture (gasho-web's `h-24 w-32`), cut to its box. It opens over the whole window,
/// to be zoomed, as its chip does.
fn attachment_thumbnail(
    (id, stop): (&str, &Stop),
    path: &str,
    name: &str,
    shown: AttachmentShown,
    cx: &Context<Root>,
) -> AnyElement {
    let open = open_attachment(path, name);
    let note = match &shown {
        AttachmentShown::Picture(image) => trial::image_note(image),
        _ => None,
    };
    let tip = match note {
        Some(note) => i18n::text_with("images-attached-tip", [("file", path.into()), ("note", note.into())]),
        None => press_to("conversation-press-to-show", path),
    };
    stop.presses(
        div().id(SharedString::from(id.to_owned())),
        BUTTON_KEYS,
        act(cx, move |this, _, cx| open(this, cx)),
    )
    .debug_selector(|| "attachment-thumbnail".into())
    .tooltip(tooltip::text(tip))
    // A flex box, for the picture to be as high as it: in a block, gpui sizes an image by its own shape.
    .flex()
    .flex_none()
    .w(px(128.))
    .h(px(96.))
    .overflow_hidden()
    .rounded(px(RADIUS_LG))
    .border_1()
    .border_color(fold_border())
    .bg(overlay(0x0f))
    .cursor_pointer()
    .hover_now(|b| b.border_color(border()))
    .when_some(
        match shown {
            AttachmentShown::Picture(image) => Some(image),
            _ => None,
        },
        |b, image| {
            b.child(
                img(image)
                    .debug_selector(|| "attachment-thumbnail-image".into())
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
        },
    )
    // `focus-visible:ring-2 focus-visible:ring-ring/50`.
    .focus_ring(Some(&stop.focus))
    .into_any_element()
}

/// The file `name`, and what pressing it does: `id`, one of the texts `conversation-press-to-…`.
fn press_to(id: &str, name: &str) -> String {
    i18n::text_with(id, [("name", name.into())])
}

/// What a click on an image the user sent does, from its picture or its chip: it opens over the whole window. Apart
/// from the click, which needs a window, so that a test can do what a click does.
fn open_attachment(path: &str, name: &str) -> impl Fn(&mut Root, &mut Context<Root>) + 'static {
    let (path, name) = (path.to_owned(), name.to_owned());
    move |root, cx| root.open_attached_image(path.clone(), name.clone(), cx)
}

/// A file the user sent, by its name (gasho-web's `AttachmentChip`). An image opens over the whole window, to be zoomed,
/// while the working server is connected (`online`); the other files do nothing, but where a trial feature opens them
/// ([`super::trial::opens_file`]). `never` is why this app draws no image of its format.
fn attachment_chip(
    (id, stop): (&str, &Stop),
    path: &str,
    name: &str,
    never: Option<String>,
    online: bool,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let open: Option<OpenFile> = if !online || trial::Conversation::now().in_panel() {
        None
    } else if is_attached_image(name) {
        Some(Box::new(open_attachment(path, name)))
    } else {
        opens_file(path, name)
    };
    let opens = open.is_some();
    let said = match never {
        _ if !opens => path.to_owned(),
        Some(why) => i18n::text_with("images-named-why", [("name", path.into()), ("why", why.into())]),
        None => press_to("conversation-press-to-show", path),
    };
    // A `<button>` while it opens the file: the keys come to it.
    div()
        .id(SharedString::from(id.to_owned()))
        .when_some(open, |b, open| {
            stop.presses(b, BUTTON_KEYS, act(cx, move |this, _, cx| open(this, cx)))
                .cursor_pointer()
        })
        .debug_selector(|| "attachment-chip".into())
        .tooltip(tooltip::text(said))
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .gap(px(6.))
        .px_2()
        .py_1()
        .rounded(px(RADIUS_LG))
        .bg(overlay(0x0f))
        .tw_text_xs_by(scale)
        .child(icon("paperclip", 14., FOREGROUND()))
        .child(div().min_w_0().truncate().child(name.to_owned()))
        .hover_now(move |b| if opens { b.bg(overlay(0x1a)) } else { b })
        .focus_ring(opens.then_some(&stop.focus))
}

/// How far an input sent has got, under it (gasho-web's `PendingView`).
fn pending_state(pending: &Pending, shell: bool) -> Cow<'static, str> {
    pending.state.said(pending.while_working, shell)
}

/// An input sent and not in the transcript yet, in the place and look of what the person sent.
fn render_pending(key: &str, pending: &Pending, detail: &Detail, scale: f32, cx: &Context<Root>) -> AnyElement {
    let shell = transcript_group::is_shell_input(&pending.text);
    let state = pending_state(pending, shell);
    if shell {
        let text = pending.text.trim_start();
        let command = text.strip_prefix('!').unwrap_or(text);
        return shell_card(key, Some(command), None, Some(state.into()), &detail.text_picks, scale).into_any_element();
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
                .tw_text_sm_by(scale)
                .when(!pending.text.is_empty(), |b| {
                    let comments = trial::comments_sent(key, &pending.text, &detail.text_picks, scale);
                    b.child(comments.unwrap_or_else(|| {
                        markdown_body(
                            key,
                            &detail.transcript_cache.user_markdown(&pending.text),
                            detail,
                            scale,
                            &detail.text_picks,
                            cx,
                        )
                        .into_any_element()
                    }))
                })
                .when(!pending.files.is_empty(), |b| {
                    // `FileChip`s, side by side (`mr-1.5 mb-1`).
                    b.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x(px(6.))
                            .gap_y_1()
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
                                    .bg(overlay(0x0f))
                                    .tw_text_xs_by(scale)
                                    .child(icon("paperclip", 14., FOREGROUND()))
                                    .child(div().min_w_0().truncate().child(name.clone()))
                            })),
                    )
                })
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .text_size(chat_px(10., scale))
                        .text_color(MUTED_ON_GRAY())
                        .child(div().min_w_0().text_right().child(state)),
                ),
        )
        .into_any_element()
}

/// A command run in Claude Code's shell mode ("!") on the person's side, and what it printed under it.
/// `key` tells the card's output from that of the others, so that each keeps its own scroll.
fn shell_card(
    key: &str,
    command: Option<&str>,
    output: Option<&ShellOutput>,
    footer: Option<String>,
    picks: &TextPicks,
    scale: f32,
) -> impl IntoElement + use<> {
    let has_command = command.is_some();
    let command = command.map(|command| picks.mono_block(format!("{key}-command"), command.to_owned()));
    // What it printed, as a terminal leaves it: without the line ends after it.
    let output = output.map(|output| {
        (
            output.stdout.trim_end_matches('\n').to_owned(),
            output.stderr.trim_end_matches('\n').to_owned(),
        )
    });
    div().w_full().pl(relative(0.15)).flex().flex_col().items_end().child(
        div()
            .w_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(16.))
            .rounded_br(px(6.))
            .bg(bubble_ground())
            .tw_text_sm_by(scale)
            .when_some(command, |b, command| {
                b.child(reading::left_to_right(
                    div()
                        .flex()
                        .items_start()
                        .gap_2()
                        .px(px(14.))
                        .py(px(10.))
                        .font_family(MONO)
                        .text_size(chat_px(13., scale))
                        .leading_relaxed()
                        .child(
                            div()
                                .flex_none()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(AMBER_400))
                                .child("!"),
                        )
                        .child(div().flex_1().min_w_0().child(command)),
                ))
            })
            .when_some(output, |b, (stdout, stderr)| {
                let scroll = picks.scroll_of(key.to_owned());
                let picks = picks.within(&scroll);
                b.child(
                    div()
                        .id(SharedString::from(key.to_owned()))
                        .max_h(px(320.))
                        .scroll_down()
                        .track_scroll(&scroll)
                        .px(px(14.))
                        .py(px(10.))
                        // `border-white/[0.06]`, whatever the theme's border is.
                        .when(has_command, |b| b.border_t_1().border_color(overlay(0x0f)))
                        .bg(well(0x40))
                        .font_family(MONO)
                        .tw_text_xs_by(scale)
                        .leading_relaxed()
                        .when(stdout.is_empty() && stderr.is_empty(), |b| {
                            b.child(
                                div()
                                    .text_color(MUTED_ON_GRAY())
                                    .child(i18n::text("conversation-tool-no-output")),
                            )
                        })
                        .when(!stdout.is_empty(), |b| {
                            b.child(div().child(picks.mono_block(format!("{key}-stdout"), stdout)))
                        })
                        .when(!stderr.is_empty(), |b| {
                            let stderr = picks.mono_block(format!("{key}-stderr"), stderr);
                            b.child(div().text_color(rgb(RED_300)).child(stderr))
                        })
                        .scrollbars()
                        .handle(&scroll),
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
                        .text_color(MUTED_ON_GRAY())
                        .child(footer),
                )
            }),
    )
}

/// Where Claude Code summarized the conversation: a line with its words, which opens on the summary.
fn render_compaction(
    number: u64,
    summary: Option<&str>,
    time: Option<String>,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let key = format!("compaction-{number}");
    let open = detail.toggled.contains(&key);
    let line = || div().h(px(1.)).flex_1().bg(fold_border());
    let toggle = key.clone();
    let summary = summary.filter(|s| !s.trim().is_empty());
    let folds = summary.is_some();
    // A `<summary>` while it folds: the keys come to it.
    let stop = folds.then(|| detail.stops.stop(key.clone(), cx));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .id(SharedString::from(key.clone()))
                .debug_selector(|| "compaction".into())
                .flex()
                .items_center()
                .gap_3()
                .py_1()
                .tw_text_xs_by(scale)
                .text_color(MUTED_FG())
                .hover_now(move |b| if folds { b.text_color(FOREGROUND()) } else { b })
                .when_some(stop.clone(), |b, stop| {
                    stop.presses(
                        b,
                        BUTTON_KEYS,
                        act(cx, move |this, _, cx| this.toggle_fold(&toggle, cx)),
                    )
                    .hover_group(FOLD_LINE)
                    .cursor_pointer()
                })
                .focus_ring(stop.as_ref().map(|stop| &stop.focus))
                .button_outline()
                .child(line())
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(line_icon("fold-vertical", MUTED_FG()))
                        .child(i18n::text("conversation-summarized"))
                        .children(time.map(|time| div().tabular_nums().child(time)))
                        .when(summary.is_some(), |b| b.child(fold_chevron(open))),
                )
                .child(line()),
        )
        .when_some(summary.filter(|_| open), |b, summary| {
            let scroll = detail.text_picks.scroll_of(format!("{key}-body"));
            let summary = markdown_body(
                &format!("{key}-md"),
                &detail.transcript_cache.markdown(summary),
                detail,
                scale,
                &detail.text_picks.within(&scroll),
                cx,
            );
            b.children(super::trial::hold_box(detail, &key, &scroll)).child(
                div()
                    .id(SharedString::from(format!("{key}-body")))
                    .debug_selector(|| "compaction-summary".into())
                    .max_h(px(384.))
                    .scroll_down()
                    .track_scroll(&scroll)
                    .px(px(14.))
                    .py(px(10.))
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(fold_border())
                    .bg(fold_ground())
                    .tw_text_xs_by(scale)
                    .text_color(alpha(FOREGROUND(), 0xcc))
                    .child(summary)
                    .scrollbars()
                    .handle(&scroll)
                    .inside_corners(RADIUS_MD, RADIUS_MD, 1.),
            )
        })
        .into_any_element()
}

/// What a call worked on, when the working server did not say: the first of these in its input that is there, when it
/// is text, or else the input as it is (gasho-web's `toolSummary`).
pub(super) fn tool_summary(input: &str) -> Cow<'_, str> {
    const KEYS: [&str; 8] = [
        "command",
        "file_path",
        "path",
        "pattern",
        "url",
        "query",
        "description",
        "prompt",
    ];
    // An input longer than gasho-daemon's limit is cut and no longer reads.
    let Ok(serde_json::Value::Object(mut read)) = serde_json::from_str::<serde_json::Value>(input) else {
        return input.into();
    };
    match KEYS.iter().find_map(|key| read.remove(*key).filter(|v| !v.is_null())) {
        Some(serde_json::Value::String(picked)) => picked.into(),
        _ => input.into(),
    }
}

/// A call's input as JSON laid out two spaces deep, or as it is when it does not read (`JSON.stringify(…, null, 2)`).
pub(super) fn pretty(input: &str) -> String {
    serde_json::from_str::<serde_json::Value>(input)
        .ok()
        .and_then(|read| serde_json::to_string_pretty(&read).ok())
        .unwrap_or_else(|| input.to_owned())
}

/// What a result says about itself in a fold: "結果（1,234 文字）" or "エラー（…）", counting as JavaScript's `length`.
pub(super) fn result_label(content: &str, is_error: bool) -> String {
    let count = [("count", content.encode_utf16().count().into())];
    if is_error {
        i18n::text_with("conversation-tool-error", count)
    } else {
        i18n::text_with("conversation-tool-result", count)
    }
}

/// How many calls the line they are folded into stands for: "ツール 1234 回", its digits not grouped as a result's length is.
fn calls_label(count: usize) -> String {
    i18n::text_with("conversation-tools", [("count", i18n::plain(count))])
}

/// A labelled part of a fold: a call's input, or its result.
pub(super) struct FoldPart<'a> {
    pub(super) label: String,
    pub(super) text: Cow<'a, str>,
    pub(super) error: bool,
}

impl<'a> FoldPart<'a> {
    pub(super) fn result(content: &'a str, is_error: bool) -> Self {
        Self {
            label: result_label(content, is_error),
            text: if content.is_empty() {
                i18n::text("conversation-tool-no-output")
            } else {
                content.into()
            },
            error: is_error,
        }
    }
}

/// A call's tool and what it worked on, on one line of a fold. A long name (an MCP tool's) is cut with "…" too: what it
/// worked on first, as it takes only the room the name leaves, then the name, once nothing of the other is left. What
/// is said in place of a tool's name ([`turns::plan_line`]) is in the conversation's letters.
pub(super) fn tool_label(name: &str, summary: &str) -> [gpui::Div; 2] {
    [
        div()
            .min_w_0()
            .truncate()
            .when(name.is_ascii(), |b| b.font_family(MONO))
            .font_weight(FontWeight::MEDIUM)
            .text_color(alpha(FOREGROUND(), 0xe6))
            .child(name.to_owned()),
        // A very long input would take long to lay out; the start of it fills the line.
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .font_family(MONO)
            .child(mono_text(clip(summary, 200))),
    ]
}

/// The call at `call`, and its result once it has come.
pub(super) struct CallShown<'a> {
    pub(super) name: Cow<'a, str>,
    pub(super) summary: Cow<'a, str>,
    input: &'a str,
    /// The arguments of a skill's, where they are shown in place of the input.
    args: Option<String>,
    result: Option<(&'a str, bool)>,
}

impl<'a> CallShown<'a> {
    /// `skills`: [`Files::skills`].
    pub(super) fn of(call: &Call, entries: &'a [TranscriptEntry], skills: bool) -> Self {
        let result = call.result.and_then(|at| match &entries[at.entry].blocks[at.block] {
            TranscriptBlock::ToolResult { content, is_error, .. } => Some((content.as_str(), *is_error)),
            _ => None,
        });
        match &entries[call.at.entry].blocks[call.at.block] {
            TranscriptBlock::ToolUse {
                name, input, summary, ..
            } => Self {
                name: turns::plan_line(name).unwrap_or(Cow::Borrowed(name)),
                summary: match skills.then(|| turns::skill_line(name, input)).flatten() {
                    Some(line) => line.into(),
                    None if turns::plan_line(name).is_some() => "".into(),
                    None => summary.as_deref().map_or_else(|| tool_summary(input), Cow::Borrowed),
                },
                input,
                args: (skills && name == turns::SKILL_TOOL)
                    .then(|| turns::skill_call(input))
                    .flatten()
                    .map(|(_, args)| args),
                result,
            },
            _ => Self {
                name: "".into(),
                summary: "".into(),
                input: "",
                args: None,
                result,
            },
        }
    }

    /// What its fold shows: its input, and its result once it has come; a skill's arguments, and that it began.
    pub(super) fn parts(&self) -> [FoldPart<'a>; 2] {
        [
            match &self.args {
                Some(args) => FoldPart {
                    label: i18n::text("turns-step-args").into(),
                    text: if args.is_empty() {
                        i18n::text("turns-step-no-args")
                    } else {
                        args.clone().into()
                    },
                    error: false,
                },
                None => FoldPart {
                    label: i18n::text("conversation-tool-input").into_owned(),
                    text: pretty(self.input).into(),
                    error: false,
                },
            },
            match self.result {
                Some((content, false)) if self.args.is_some() => FoldPart {
                    label: i18n::text("conversation-tool-result-label").into(),
                    text: match turns::skill_result_text(content) {
                        said if said.is_empty() => i18n::text("conversation-tool-no-output"),
                        said => said,
                    },
                    error: false,
                },
                Some((content, is_error)) => FoldPart::result(content, is_error),
                None => FoldPart {
                    label: i18n::text("conversation-tool-result-label").into(),
                    text: i18n::text("conversation-tool-no-result"),
                    error: false,
                },
            },
        ]
    }

    pub(super) fn is_error(&self) -> bool {
        self.result.is_some_and(|(_, is_error)| is_error)
    }
}

/// A tool call and, once it has come, its result, in one fold.
fn tool_fold(
    call: &Call,
    key: &str,
    entries: &[TranscriptEntry],
    detail: &Detail,
    files: Files,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let shown = CallShown::of(call, entries, files.skills);
    let error = shown.is_error();
    let title = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_2()
        .child(line_icon("wrench", if error { DESTRUCTIVE() } else { MUTED_FG() }))
        .children(tool_label(&shown.name, &shown.summary))
        .when(error, |b| {
            b.child(
                div()
                    .ml_auto()
                    .flex_none()
                    .text_color(DESTRUCTIVE())
                    .child(i18n::text("conversation-tool-failed")),
            )
        });
    fold_box(
        key,
        detail.toggled.contains(key),
        title,
        shown.parts().into(),
        (detail, scale),
        cx,
    )
}

/// A result whose call is not loaded (on an older page), or that names none, in the same kind of fold as a call.
fn orphan_result(
    key: &str,
    content: &str,
    is_error: bool,
    detail: &Detail,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let part = FoldPart::result(content, is_error);
    let title = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_2()
        .child(line_icon("wrench", if is_error { DESTRUCTIVE() } else { MUTED_FG() }))
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(is_error, |b| b.text_color(DESTRUCTIVE()))
                .child(part.label.clone()),
        );
    fold_box(
        key,
        detail.toggled.contains(key),
        title,
        vec![part],
        (detail, scale),
        cx,
    )
}

/// The key of the fold of the tool calls from the block `block` of the entry `first` on.
fn tools_key(first: u64, block: usize) -> String {
    format!("tools-{first}-{block}")
}

/// Tool calls in a row: how many, with the latest while it is closed, opening on a timeline of them.
#[allow(clippy::too_many_arguments)]
fn tools_fold(
    calls: &[Call],
    errors: usize,
    entries: &[TranscriptEntry],
    start: u64,
    detail: &Detail,
    files: Files,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let first = calls.first().map_or(0, |c| start + c.at.entry as u64);
    let key = tools_key(first, calls.first().map_or(0, |c| c.at.block));
    let open = detail.toggled.contains(&key);
    let latest = calls.last().map(|c| CallShown::of(c, entries, files.skills));
    let toggle = key.clone();
    let stop = detail.stops.stop(key.clone(), cx);
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(fold_border())
        .bg(fold_ground())
        .tw_text_xs_by(scale)
        .child(
            div()
                .debug_selector(|| "tools-line".into())
                .id(SharedString::from(key.clone()))
                .map(|b| {
                    stop.presses(
                        b,
                        BUTTON_KEYS,
                        act(cx, move |this, _, cx| this.toggle_fold(&toggle, cx)),
                    )
                })
                .hover_group(FOLD_LINE)
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .py(px(6.))
                .text_color(MUTED_FG())
                .cursor_pointer()
                .hover_now(|b| b.text_color(FOREGROUND()))
                .focus_ring(Some(&stop.focus))
                .button_outline()
                .child(fold_chevron(open))
                .child(line_icon("wrench", if errors > 0 { DESTRUCTIVE() } else { MUTED_FG() }))
                .child(
                    div()
                        .debug_selector(|| "tools-count".into())
                        .flex_none()
                        .tabular_nums()
                        .child(calls_label(calls.len())),
                )
                .when_some(latest.filter(|_| !open), |b, latest| {
                    b.child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .children(tool_label(&latest.name, &latest.summary)),
                    )
                })
                .when(errors > 0, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "tools-errors".into())
                            .ml_auto()
                            .flex_none()
                            .text_color(DESTRUCTIVE())
                            .child(i18n::text_with(
                                "conversation-tools-failed",
                                [("count", i18n::plain(errors))],
                            )),
                    )
                }),
        )
        .when(open, |b| {
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .py_1()
                    .border_t_1()
                    .border_color(fold_border())
                    .children(calls.iter().enumerate().map(|(i, call)| {
                        let place = (i > 0, i + 1 < calls.len());
                        let key = fold_key(start + call.at.entry as u64, call.at.block);
                        let state = call.state(files.at_work);
                        timeline_step(call, &key, place, state, entries, detail, files, layer, scale, cx)
                    })),
            )
        })
}

/// The line that joins the steps of a timeline, through the middle of their icons (10px in, then half of 18).
fn timeline_line() -> gpui::Div {
    div().absolute().left(px(18.5)).w(px(1.)).bg(border())
}

/// A call's state as an icon on its line of a timeline (gasho-web's `StatusIcon` of `AgentActivity`): opaque, it hides
/// the line behind it.
fn status_icon(state: CallState, key: &str, layer: Option<&Slots>) -> impl IntoElement + use<> {
    let mark = div()
        .relative()
        .flex()
        .flex_none()
        .size(px(18.))
        .items_center()
        .justify_center()
        .rounded_full();
    let mark = match state {
        CallState::Running => mark
            .border_1()
            .border_color(border())
            // `ring-2`: a line outside it, that takes no room.
            .child(
                div()
                    .absolute()
                    .top(px(-3.))
                    .left(px(-3.))
                    .right(px(-3.))
                    .bottom(px(-3.))
                    .rounded_full()
                    .border_2()
                    .border_color(alpha(EMERALD, 0x33)),
            )
            // `motion-reduce:animate-none`.
            .child(place(
                anim::spinner(
                    SharedString::from(format!("step-running-{key}")),
                    "rotate-cw",
                    12.,
                    FOREGROUND(),
                )
                .reduced_to(0.),
                layer,
            )),
        CallState::Success => mark
            .bg(alpha(EMERALD, 0x26))
            .child(icon("check-thick", 12., rgb(EMERALD_400))),
        CallState::Error => mark
            .bg(alpha(RED_500, 0x33))
            .child(icon("circle-alert", 14., DESTRUCTIVE())),
        CallState::Stopped => mark
            .border_1()
            .border_color(overlay(0x14))
            .child(icon("pause", 12., MUTED_FG())),
    };
    div().flex_none().rounded_full().bg(SURFACE()).child(mark)
}

/// A call on a timeline: its state and what it worked on, on a line that opens on its input and its result. `place`:
/// whether steps come before it and after it, which the line joins it to.
#[allow(clippy::too_many_arguments)]
fn timeline_step(
    call: &Call,
    key: &str,
    (after, before): (bool, bool),
    state: CallState,
    entries: &[TranscriptEntry],
    detail: &Detail,
    files: Files,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let shown = CallShown::of(call, entries, files.skills);
    let open = detail.toggled.contains(key);
    let toggle = key.to_owned();
    let stop = detail.stops.stop(format!("step-{key}"), cx);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .id(SharedString::from(format!("step-{key}")))
                .map(|b| {
                    stop.presses(
                        b,
                        BUTTON_KEYS,
                        act(cx, move |this, _, cx| this.toggle_fold(&toggle, cx)),
                    )
                })
                .hover_group(FOLD_LINE)
                .relative()
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .py(px(6.))
                .text_color(MUTED_FG())
                .cursor_pointer()
                .hover_now(|b| b.text_color(FOREGROUND()))
                .focus_ring(Some(&stop.focus))
                .button_outline()
                .when(after, |b| b.child(timeline_line().top_0().bottom(relative(0.5))))
                .when(before, |b| b.child(timeline_line().top(relative(0.5)).bottom_0()))
                .child(status_icon(state, key, layer))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .gap_2()
                        .when(state == CallState::Running, |b| b.text_color(FOREGROUND()))
                        .children(tool_label(&shown.name, &shown.summary)),
                )
                .child(anim::chevron(
                    "step-chevron",
                    Turn::Half,
                    open,
                    14.,
                    alpha(MUTED_FG(), 0x99),
                    // `motion-reduce:transition-none`.
                    if anim::motion_reduced(cx) {
                        Tween::TRANSITION.lasting(0)
                    } else {
                        Tween::TRANSITION
                    },
                )),
        )
        .when(open, |b| {
            b.child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pr(px(10.))
                    .pb_2()
                    .pl_9()
                    .when(before, |b| b.child(timeline_line().top_0().bottom_0()))
                    .children(shown.parts().into_iter().enumerate().map(|(i, part)| {
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(chat_px(10.5, scale))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(if part.error { DESTRUCTIVE() } else { MUTED_FG() }))
                                    .child(part.label),
                            )
                            .child(
                                fold_text(format!("step-body-{key}-{i}"), &part.text, &detail.text_picks, scale)
                                    .p(px(10.))
                                    .rounded(px(RADIUS_MD))
                                    .border_1()
                                    .border_color(overlay(0x0a))
                                    .bg(alpha(HIGHLIGHT(), 0x80)),
                            )
                    })),
            )
        })
}

/// The text of a part of a fold, scrolled on its own past 320px (`max-h-80 overflow-auto whitespace-pre-wrap
/// break-all font-mono leading-relaxed text-foreground/80`), and picked from.
pub(super) fn fold_text(id: String, text: &str, picks: &TextPicks, scale: f32) -> Scrollbars {
    let id = SharedString::from(id);
    let scroll = picks.scroll_of(id.clone());
    let text = picks
        .within(&scroll)
        // A very long output would take long to lay out; the start of it says what it was.
        .mono_block(id.clone(), clip(text, 20_000));
    div()
        .id(id)
        .max_h(px(320.))
        .scroll_down()
        .track_scroll(&scroll)
        .font_family(MONO)
        .text_size(chat_px(11., scale))
        .leading_relaxed()
        .text_color(alpha(FOREGROUND(), 0xcc))
        .child(text)
        .scrollbars()
        .handle(&scroll)
}

/// The group of a fold's line, whose icons are drawn in its text's color as it is hovered.
const FOLD_LINE: &str = "fold-line";

/// An icon on a fold's line, lit with its text as the line is hovered.
fn line_icon(name: &'static str, color: impl Tint) -> GroupLit<gpui::Svg> {
    icon(name, 14., color.tint()).group_hover_now(FOLD_LINE, move |icon| {
        if color.tint() == MUTED_FG() {
            icon.text_color(FOREGROUND())
        } else {
            icon
        }
    })
}

/// The chevron on a fold's line, turning a quarter as it opens (`transition-transform group-open:rotate-90`). It is
/// drawn in the line, which has the fold's id: its own id need not tell the folds apart.
fn fold_chevron(open: bool) -> impl IntoElement {
    anim::chevron_lit(
        "fold-chevron",
        Turn::Quarter,
        open,
        14.,
        MUTED_FG(),
        FOLD_LINE,
        Tween::TRANSITION,
    )
}

/// A fold, closed until it is opened: its line, and when open, its labelled parts, each scrolled on its own.
fn fold_box(
    key: &str,
    open: bool,
    title: gpui::Div,
    parts: Vec<FoldPart<'_>>,
    (detail, scale): (&Detail, f32),
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let toggle = key.to_owned();
    let stop = detail.stops.stop(format!("fold-{key}"), cx);
    let key = key.to_owned();
    div()
        .flex()
        .flex_col()
        .tw_text_xs_by(scale)
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(fold_border())
        .bg(fold_ground())
        .child(
            div()
                .id(SharedString::from(format!("fold-{key}")))
                .debug_selector({
                    let key = key.clone();
                    move || format!("fold-{key}")
                })
                .map(|b| {
                    stop.presses(
                        b,
                        BUTTON_KEYS,
                        act(cx, move |this, _, cx| this.toggle_fold(&toggle, cx)),
                    )
                })
                .hover_group(FOLD_LINE)
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .py(px(6.))
                .text_color(MUTED_FG())
                .cursor_pointer()
                .hover_now(|b| b.text_color(FOREGROUND()))
                .focus_ring(Some(&stop.focus))
                .button_outline()
                .child(fold_chevron(open))
                .child(title),
        )
        .when(open, |b| {
            b.children(parts.into_iter().enumerate().map(|(i, part)| {
                div()
                    .border_t_1()
                    .border_color(fold_border())
                    .child(
                        div()
                            .debug_selector({
                                let label = part.label.clone();
                                move || format!("fold-part-{label}")
                            })
                            .px_3()
                            .pt_2()
                            .text_size(chat_px(10.5, scale))
                            .text_color(rgb(if part.error { DESTRUCTIVE() } else { MUTED_FG() }))
                            .child(part.label),
                    )
                    .child(
                        fold_text(format!("fold-body-{key}-{i}"), &part.text, &detail.text_picks, scale)
                            .px_3()
                            .pt_1()
                            .pb_2(),
                    )
            }))
        })
}

/// A plan's Markdown (`MarkdownText`).
pub(super) fn render_markdown(
    key: &str,
    text: &str,
    detail: &Detail,
    picks: &TextPicks,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    markdown_body(key, &detail.transcript_cache.markdown(text), detail, 1., picks, cx)
}

/// Copies a code block of the open session's, which says it copied for a while.
fn copies_code(cx: &Context<Root>) -> CopyCode {
    let root = cx.weak_entity();
    let at = trial::Conversation::now();
    Rc::new(move |key: &str, code: &str, cx: &mut App| {
        root.update(cx, |root, cx| {
            at.on(root, |root| root.copy_code(key, code, COPIED_FOR, cx))
        })
        .ok();
    })
}

/// Markdown as gasho-web's `MarkdownText` draws it, its text picked out with the mouse (`picks`).
pub(super) fn markdown_body(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    scale: f32,
    picks: &TextPicks,
    cx: &Context<Root>,
) -> AnyElement {
    markdown_in(key, blocks, detail, scale, picks, (&detail.stops, None), false, cx)
}

/// As [`markdown_body`], in the Viewer, where `within` scrolls it.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub(super) fn markdown_body_on_viewer(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    picks: &TextPicks,
    within: &ScrollHandle,
    cx: &Context<Root>,
) -> AnyElement {
    markdown_in(
        key,
        blocks,
        detail,
        1.,
        picks,
        (&detail.viewer_stops, Some(within)),
        false,
        cx,
    )
}

/// As [`markdown_body`], its links and its code among `stops`, which what draws it brings into view.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub(super) fn markdown_body_among(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    picks: &TextPicks,
    stops: &Stops,
    cx: &Context<Root>,
) -> AnyElement {
    markdown_in(key, blocks, detail, 1., picks, (stops, None), false, cx)
}

/// What a book has, drawn as [`markdown_body_on_viewer`] draws Markdown, its text `scale` times as large.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub(super) fn book_body_on_viewer(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    scale: f32,
    picks: &TextPicks,
    within: &ScrollHandle,
    cx: &Context<Root>,
) -> AnyElement {
    markdown_in(
        key,
        blocks,
        detail,
        scale,
        picks,
        (&detail.viewer_stops, Some(within)),
        true,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
fn markdown_in(
    key: &str,
    blocks: &[Block],
    detail: &Detail,
    scale: f32,
    picks: &TextPicks,
    (stops, within): (&Stops, Option<&ScrollHandle>),
    of_book: bool,
    cx: &Context<Root>,
) -> AnyElement {
    let code = |lang: &str, text: SharedString| super::trial::code_text(detail, lang, text, cx);
    let fence = |fence: &Fence, md: &Md| trial::diagram((detail, cx), fence, false, md);
    markdown_view::body(
        key,
        &markdown_view::shown(blocks, None, None),
        &Md {
            scale,
            look: Look::Text,
            stops,
            copied: detail.copied.as_deref(),
            copy_code: copies_code(cx),
            code: &code,
            fence: Some(&fence),
            paragraph: None,
            peeks: None,
            pictures: None,
            layer: None,
            picks,
            on_viewer: within,
            of_book,
            plugin: None,
            cx,
        },
    )
}

/// An agent's reply: its `gasho-ui` blocks are figures, and its images pictures (`files.pictures`).
#[allow(clippy::too_many_arguments)]
pub(super) fn reply_body(
    key: &str,
    blocks: &[Block],
    look: Look,
    detail: &Detail,
    files: Files,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let code = |lang: &str, text: SharedString| super::trial::code_text(detail, lang, text, cx);
    let find: FindPicture = &|src: &str| markdown_view::reply_picture(detail, src, files.online);
    let root = cx.weak_entity();
    let at = trial::Conversation::now();
    let read: ReadPicture = Rc::new(move |src: &str, cx: &mut App| {
        root.update(cx, |root, cx| at.on(root, |root| root.read_reply_image(src, cx)))
            .ok();
    });
    let reply = Reply {
        detail,
        data_table: files.data_table,
        github_refs: files.github_refs,
        visual_turn: files.visual_turn,
        wide: files.wide,
        cx,
    };
    let writing = files.visual_turn == VisualTurn::Streaming;
    let fence =
        |fence: &Fence, md: &Md| (reply.figure(fence, md)).or_else(|| trial::diagram((detail, cx), fence, writing, md));
    markdown_view::body(
        key,
        &markdown_view::shown(blocks, reply.reading(), files.pictures.then_some(find)),
        &Md {
            scale,
            look,
            stops: &detail.stops,
            copied: detail.copied.as_deref(),
            copy_code: copies_code(cx),
            code: &code,
            fence: Some(&fence),
            paragraph: Some(&|paragraph, md| trial::reply_cards(md, &reply, paragraph)),
            peeks: Some(reply.peeks()),
            pictures: files.pictures.then_some(Pictures {
                read: &read,
                window_height: files.window_height,
            }),
            layer,
            picks: &detail.text_picks,
            on_viewer: None,
            of_book: false,
            plugin: None,
            cx,
        },
    )
}

/// How the files of a SendUserFile call are shown (gasho-web's `sentFilesLayout`): `shown`, the images drawn as they are
/// (none when Claude offered them as files, `attach`); `listed`, the others by their names; `viewable`, the images the
/// viewer goes through, in the order Claude sent them. A video is listed, to save, where gasho-web plays it in the
/// conversation and in the viewer; [`sent_video`] shows it where a trial feature plays it.
fn sent_layout(sent: &SentFiles) -> (Vec<&SentFile>, Vec<&SentFile>, Vec<String>) {
    let images = sent.files.iter().filter(|f| f.is_image());
    let shown: Vec<_> = if sent.attach { vec![] } else { images.clone().collect() };
    let listed = sent
        .files
        .iter()
        .filter(|f| !shown.iter().any(|s| std::ptr::eq(*s, *f)))
        .collect();
    (shown, listed, images.map(|f| f.path.clone()).collect())
}

/// Why the files of a call are neither shown nor saved while the working server is offline (gasho-web's `notReadable`):
/// `media`, there are images or videos to show; `files`, other files to save.
fn not_readable(media: bool, files: bool) -> Cow<'static, str> {
    i18n::text(match (media, files) {
        (true, true) => "conversation-media-files-offline",
        (true, false) => "conversation-media-offline",
        _ => "conversation-files-offline",
    })
}

/// What of `sent` cannot be done while the working server is offline: its images are shown but for `never`, which are of
/// formats this app does not draw.
fn lost_offline(sent: &SentFiles, never: &[&SentFile]) -> Option<Cow<'static, str>> {
    // An image gasho-daemon lists as a file is one to save where it is offered as that.
    let to_save = |f: &SentFile| {
        (f.kind == SentFileKind::File && (sent.attach || !f.is_image())) || never.iter().any(|n| std::ptr::eq(*n, f))
    };
    let media = !sent.attach && sent.files.iter().any(|f| !to_save(f));
    let files = sent.files.iter().any(to_save);
    (media || files).then(|| not_readable(media, files))
}

/// An image the person sent, which the conversation does not show: said so (gasho-web's `image` block).
pub(super) fn image_mark(scale: f32) -> Div {
    div()
        .debug_selector(|| "image-mark".into())
        .flex()
        .items_center()
        .gap_1()
        .tw_text_xs_by(scale)
        .text_color(MUTED_FG())
        .child(icon("image", 14., MUTED_FG()))
        .child(i18n::text("conversation-image"))
}

/// The files Claude sent with SendUserFile, as gasho-web's `SentFiles` (`sent-files.tsx`): its images (one alone large,
/// several a grid), then the other files by name, Claude's caption, and why the call failed when it did. While the
/// working server is offline, none is shown: they are all listed, and none can be pressed.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_sent(
    key: &str,
    sent: &SentFiles,
    error: Option<&str>,
    detail: &Detail,
    files: Files,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let layer = layer.filter(|_| !files.turning);
    let online = files.online;
    let (shown, listed, viewable) = sent_layout(sent);
    let entry = |f: &SentFile| detail.media.get(f.path.as_str());
    // Those of a format this app does not draw are listed to be saved, under why.
    let (never, shown): (Vec<_>, Vec<_>) = (shown.into_iter()).partition(|f| never_said(&f.path, detail).is_some());
    let said = if online {
        all_never_said(&never, detail)
    } else {
        lost_offline(sent, &never).into_iter().map(Cow::into_owned).collect()
    };
    let unread = |f: &SentFile| {
        let failed = matches!(entry(f), Some(Media::Done(Outcome::Failed | Outcome::Unsupported(_))));
        trial::saved_unread(f) && (failed || never_said(&f.path, detail).is_some())
    };
    // By its place among the files sent: one may come among those shown, or listed, only once it was read.
    let place = |file: &SentFile| {
        sent.files
            .iter()
            .position(|f| std::ptr::eq(f, file))
            .unwrap_or_default()
    };
    let opens = !trial::Conversation::now().in_panel();
    let open = |path: &str| {
        let at = viewable.iter().position(|v| v == path).filter(|_| opens);
        at.map(|i| (viewable.clone(), i))
    };
    let picture = |file: &SentFile, cell: bool| {
        let id = format!("{key}-{}", place(file));
        sent_picture(
            (&id, &detail.stops.stop(format!("picture-{id}"), cx)),
            &file.path,
            detail,
            cell,
            files.narrow,
            open(&file.path),
            layer,
            scale,
            cx,
        )
    };
    let mut chips: Vec<&SentFile> = if online {
        listed
            .into_iter()
            .chain(never)
            .chain(shown.iter().copied().filter(|f| unread(f)))
            .collect()
    } else {
        sent.files.iter().collect()
    };
    // By its place among them all: a video that turns out not to be played goes from its picture to the names, and takes
    // the keys there from no other.
    let id = |file: &SentFile| format!("{key}-file-{}", place(file));
    let chip = |file: &SentFile| {
        let save = || ChipPress::Save {
            saving: detail
                .saving_file
                .as_ref()
                .map(|(_, p)| p.as_str() == file.path.as_str()),
        };
        let press = if !online || !opens {
            None
        } else if file.is_image() && !unread(file) {
            open(&file.path).map(ChipPress::Open)
        } else if file.is_image() {
            Some(save())
        } else {
            Some(match opens_file(&file.path, file_name(&file.path)) {
                Some(open) => ChipPress::File(open),
                None => save(),
            })
        };
        let id = id(file);
        let stop = detail.stops.stop(id.clone(), cx);
        file_chip((&id, &stop), file, press, scale, cx)
    };
    let chip_row = || div().flex().flex_wrap().gap(px(6.));
    let mut videos = Vec::new();
    // Where nothing opens, a video is only named, as the other files.
    if !sent.attach && opens {
        chips.retain(|file| {
            let video = (file.kind == SentFileKind::Video)
                .then(|| {
                    let height = online.then(|| slot_height(false, files.narrow));
                    let named = || chip_row().child(chip(file)).into_any_element();
                    sent_video(detail, &id(file), &file.path, height, scale, named, cx)
                })
                .flatten();
            let listed = video.is_none();
            videos.extend(video);
            listed
        });
    }
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(said.into_iter().map(|said| {
            div()
                .debug_selector(|| "sent-said".into())
                .flex()
                .items_center()
                .gap(px(6.))
                .tw_text_xs_by(scale)
                .text_color(MUTED_FG())
                .child(icon("image-off", 14., MUTED_FG()))
                .child(trial::on_lines(div()).child(said))
        }))
        .when(online && shown.len() == 1, |b| b.child(picture(shown[0], false)))
        .when(online && shown.len() > 1, |b| {
            b.child(
                div()
                    .debug_selector(|| "sent-grid".into())
                    .grid()
                    .grid_cols(if files.narrow { 2 } else { 3 })
                    .gap_2()
                    .children(shown.iter().map(|f| picture(f, true))),
            )
        })
        .children(videos)
        .when(!chips.is_empty(), |b| {
            b.child(chip_row().children(chips.iter().map(|file| chip(file))))
        })
        .when_some(sent.caption.clone().filter(|c| !c.trim().is_empty()), |b, caption| {
            b.child(
                div()
                    .text_size(chat_px(13., scale))
                    .leading_relaxed()
                    .text_color(alpha(FOREGROUND(), 0xcc))
                    .child((detail.text_picks).text_in(Kind::Paragraph, format!("{key}-caption"), caption)),
            )
        })
        // Why the call failed, as its result says.
        .when_some(error, |b, error| {
            b.child(
                div()
                    .tw_text_xs_by(scale)
                    .text_color(DESTRUCTIVE())
                    .child((detail.text_picks).text_in(
                        Kind::Paragraph,
                        format!("{key}-error"),
                        i18n::text_with("conversation-files-not-sent", [("error", error.into())]),
                    )),
            )
        })
}

fn file_name(path: &str) -> &str {
    gasho_gpui::attachment::remote_file_name(path)
}

/// What pressing a file's chip does: open the image in the viewer (the images to go through, and which), open the file
/// where a trial feature does, or save the file, unless one is being saved already (`saving`: whether it is this one).
enum ChipPress {
    Open((Vec<String>, usize)),
    File(OpenFile),
    Save { saving: Option<bool> },
}

/// A file Claude sent, by its name (gasho-web's `FileChip`). It is pressed only while the working server is online.
fn file_chip(
    (id, stop): (&str, &Stop),
    file: &SentFile,
    press: Option<ChipPress>,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let kind_icon = match file.kind {
        SentFileKind::Video => "film",
        _ if file.is_image() => "image",
        _ => "file-text",
    };
    let saving = matches!(press, Some(ChipPress::Save { saving: Some(true) }));
    let pressed = matches!(
        press,
        Some(ChipPress::Open(_) | ChipPress::File(_) | ChipPress::Save { saving: None })
    );
    let target = file.path.clone();
    div()
        .id(SharedString::from(id.to_owned()))
        .debug_selector(|| "sent-file-chip".into())
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .gap(px(6.))
        .px_2()
        .py_1()
        .rounded(px(RADIUS_LG))
        .bg(overlay(0x0f))
        .tw_text_xs_by(scale)
        .hover_now(move |b| if pressed { b.bg(overlay(0x1a)) } else { b })
        // A `<button>` that opens it, or an `<a download>` that saves it: the keys come to it (Enter alone, to a link).
        .map(|b| match press {
            Some(ChipPress::Open((paths, index))) => stop
                .presses(
                    b,
                    BUTTON_KEYS,
                    act(cx, move |this, _, cx| this.open_viewer(paths.clone(), index, cx)),
                )
                .tooltip(tooltip::text(press_to("conversation-press-to-show", &file.path)))
                .cursor_pointer(),
            Some(ChipPress::File(open)) => stop
                .presses(b, BUTTON_KEYS, act(cx, move |this, _, cx| open(this, cx)))
                .tooltip(tooltip::text(press_to("conversation-press-to-show", &file.path)))
                .cursor_pointer(),
            Some(ChipPress::Save { saving: None }) => stop
                .presses(
                    b,
                    LINK_KEYS,
                    act(cx, move |this, _, cx| this.save_sent_file(target.clone(), cx)),
                )
                .tooltip(tooltip::text(press_to("conversation-press-to-save", &file.path)))
                .cursor_pointer(),
            Some(ChipPress::Save { .. }) | None => b.tooltip(tooltip::text(file.path.clone())),
        })
        .when(saving, |b| b.opacity(0.6))
        .child(icon(kind_icon, 14., FOREGROUND()))
        .child(div().min_w_0().truncate().child(file_name(&file.path).to_owned()))
        // `pressable`'s `focus-visible:ring-2 focus-visible:ring-ring/50`.
        .focus_ring(pressed.then_some(&stop.focus))
        .when(saving, |b| {
            b.child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .text_size(chat_px(11., scale))
                    .text_color(MUTED_ON_GRAY())
                    .child(i18n::text("common-saving")),
            )
        })
}

/// The height of an image's slot (gasho-web's `SLOT` and `CELL`): one alone takes a large slot, several a grid of
/// cells, smaller where the window is narrow.
fn slot_height(cell: bool, narrow: bool) -> f32 {
    match (cell, narrow) {
        (false, false) => 320.,
        (false, true) => 240.,
        (true, false) => 160.,
        (true, true) => 128.,
    }
}

/// Where an image goes in its slot (gasho-web's `MEDIA`): as large as it is, or as the slot holds it with its border of
/// 1px, at the slot's left, or in the middle of a cell. The bounds are those of its border.
pub(super) fn picture_bounds(natural: image_view::Size, slot: Bounds<Pixels>, cell: bool) -> Bounds<Pixels> {
    let room = image_view::Size {
        width: f32::from(slot.size.width) - 2.,
        height: f32::from(slot.size.height) - 2.,
    };
    let scale = image_view::fit_scale(natural, room).max(0.);
    let outer = size(px(natural.width * scale + 2.), px(natural.height * scale + 2.));
    let left = if cell {
        slot.left() + (slot.size.width - outer.width) / 2.
    } else {
        slot.left()
    };
    Bounds::new(point(left, slot.top() + (slot.size.height - outer.height) / 2.), outer)
}

/// An image Claude sent, in its slot (gasho-web's `Picture`), which opens it in the viewer when pressed. Before it has
/// come, the slot is as high, and empty. When it cannot be shown, the slot says so instead (gasho-web's `Unavailable`).
#[allow(clippy::too_many_arguments)]
fn sent_picture(
    (id, stop): (&str, &Stop),
    path: &str,
    detail: &Detail,
    cell: bool,
    narrow: bool,
    open: Option<(Vec<String>, usize)>,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let slot = div()
        .debug_selector(|| "sent-slot".into())
        .h(px(slot_height(cell, narrow)))
        .w_full()
        .when(cell, |b| b.rounded(px(RADIUS_LG)).bg(overlay(0x08)));
    match detail.media.get(path) {
        None | Some(Media::Reading(_)) => slot.into_any_element(),
        Some(Media::Done(Outcome::Loaded(image))) => {
            let played = trial::sent_frames(detail, id, path, image, cell, layer, cx);
            let still = played.is_none();
            let image = image.clone();
            // The slot is a `<button>`, ringed at its picture (`[&:focus-visible>img]:ring-2 ring-ring/60`).
            let ringed = open.is_some().then(|| stop.focus.clone());
            slot.id(SharedString::from(format!("picture-{id}")))
                .map(|b| match open {
                    Some((paths, index)) => stop
                        .presses(
                            b,
                            BUTTON_KEYS,
                            act(cx, move |this, _, cx| this.open_viewer(paths.clone(), index, cx)),
                        )
                        .tooltip(tooltip::text(sent_tip(path, &image)))
                        .cursor_pointer(),
                    None => b.tooltip(tooltip::text(file_name(path).to_owned())),
                })
                .child(
                    canvas(
                        |_, _, _| {},
                        move |slot, _, window, cx| {
                            let natural = image.size(0);
                            let natural = image_view::Size {
                                width: natural.width.0 as f32,
                                height: natural.height.0 as f32,
                            };
                            if natural.width <= 0. || natural.height <= 0. {
                                return;
                            }
                            let frame = picture_bounds(natural, slot, cell);
                            let inner = Bounds::new(
                                point(frame.left() + px(1.), frame.top() + px(1.)),
                                size(frame.size.width - px(2.), frame.size.height - px(2.)),
                            );
                            // Squares where it is transparent: 8px each, as gasho-web's `CHECKERS`.
                            window.paint_quad(
                                fill(frame, checkerboard(rgba(0x88888811), 8. * window.scale_factor()))
                                    .corner_radii(px(RADIUS_LG)),
                            );
                            if still {
                                window
                                    .paint_image(
                                        inner,
                                        inner,
                                        Corners::all(px(RADIUS_LG - 1.)),
                                        image.clone(),
                                        0,
                                        false,
                                    )
                                    .ok();
                            }
                            window.paint_quad(
                                outline(frame, fold_border(), BorderStyle::Solid).corner_radii(px(RADIUS_LG)),
                            );
                            if ringed.as_ref().is_some_and(|focus| focus_visible(focus, window, cx)) {
                                window.paint_quad(quad(
                                    frame.dilate(px(2.)),
                                    Corners::all(px(RADIUS_LG + 2.)),
                                    gpui::transparent_black(),
                                    px(2.),
                                    alpha(RING(), 0x99),
                                    BorderStyle::Solid,
                                ));
                            }
                        },
                    )
                    .size_full(),
                )
                .when_some(played, |b, played| b.relative().child(played))
                .into_any_element()
        }
        Some(Media::Done(Outcome::Unsupported(mime))) => {
            let said = match trial::not_drawn(mime) {
                Some(why) => i18n::around("images-named-why", "name", [("why", why.into())]),
                None => i18n::around(
                    "conversation-image-unsupported",
                    "name",
                    [("type", type_said(mime).into())],
                ),
            };
            unavailable(id, path, said, cell, narrow, scale)
        }
        Some(Media::Done(Outcome::Failed)) => {
            let said = i18n::around("conversation-image-missing", "name", []);
            unavailable(id, path, said, cell, narrow, scale)
        }
    }
}

/// The tooltip of `image`, the one at `path` that Claude sent: what there is to say of it ([`trial::image_note`]), and
/// what a press of it does.
fn sent_tip(path: &str, image: &Arc<gpui::RenderImage>) -> String {
    let name = file_name(path);
    match trial::image_note(image) {
        Some(note) => i18n::text_with("images-sent-tip", [("file", name.into()), ("note", note.into())]),
        None => press_to("conversation-press-to-enlarge", name),
    }
}

/// Why this app draws no image of the format the file at `path` is named as, unless it was read to be of another.
fn never_said(path: &str, detail: &Detail) -> Option<String> {
    match trial::never_drawn(path).filter(|_| !detail.misnamed.contains(path))? {
        Outcome::Unsupported(mime) => Some(not_drawn(&mime)),
        _ => None,
    }
}

/// Why none of `files` is drawn: once for those of the same format.
fn all_never_said(files: &[&SentFile], detail: &Detail) -> Vec<String> {
    let said = files.iter().filter_map(|f| never_said(&f.path, detail));
    let mut said: Vec<_> = said.collect();
    said.sort();
    said.dedup();
    let sentence = |why: String| i18n::text_with("images-why", [("why", why.into())]);
    said.into_iter().map(sentence).collect()
}

/// Says that an image of type `mime` is not drawn.
pub(super) fn not_drawn(mime: &str) -> String {
    trial::not_drawn(mime).map_or_else(
        || i18n::text_with("conversation-viewer-unsupported", [("type", type_said(mime).into())]),
        Cow::into_owned,
    )
}

/// An image's type in words, when the working server did not say it.
fn type_said(mime: &str) -> Cow<'_, str> {
    if mime.is_empty() {
        i18n::text("conversation-type-unknown")
    } else {
        mime.into()
    }
}

/// Says that an image could not be shown (gasho-web's `Unavailable`), in what comes before its name and after it: on a
/// line, or in its cell of a grid.
fn unavailable(
    id: &str,
    path: &str,
    (before, after): (String, String),
    cell: bool,
    narrow: bool,
    scale: f32,
) -> AnyElement {
    let name = file_name(path);
    let at = before.len()..before.len() + name.len();
    let text = format!("{before}{name}{after}");
    let named = HighlightStyle {
        color: Some(alpha(FOREGROUND(), 0xcc).into()),
        font_weight: Some(FontWeight::MEDIUM),
        ..HighlightStyle::default()
    };
    div()
        .id(SharedString::from(format!("unavailable-{id}")))
        .debug_selector(|| format!("sent-unavailable:{text}"))
        .tooltip(tooltip::text(path.to_owned()))
        .flex()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(fold_border())
        .tw_text_xs_by(scale)
        .text_color(MUTED_ON_GRAY())
        .map(|b| {
            if cell {
                b.h(px(slot_height(true, narrow)))
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .text_center()
                    .bg(overlay(0x08))
            } else {
                b.items_center()
            }
        })
        .child(div().flex_none().child(icon("image-off", 16., MUTED_FG())))
        .child(
            div()
                .min_w_0()
                .child(StyledText::new(text).with_highlights([(at, named)])),
        )
        .into_any_element()
}

/// The hover group of each button of the viewers of images.
pub(super) const VIEWER_BUTTON: &str = "viewer-button";

/// The icon of a viewer's button, white under the pointer (gasho-web's `VIEWER_BUTTON`: `text-white/85
/// hover:text-white`).
pub(super) fn viewer_icon(name: &'static str, size: f32) -> impl IntoElement {
    icon(name, size, rgba(0xffffffd9)).group_hover_now(VIEWER_BUTTON, |icon| icon.text_color(rgba(0xffffffff)))
}

/// How high the row of the buttons under an image of several frames is, with its margins.
const FRAME_CONTROLS: f32 = 48.;

/// The images of a SendUserFile call over the whole window, as gasho-web's `Viewer` (`sent-files.tsx`): an image fits the
/// window; pressed, it is shown at its own size, to scroll around in, and pressed again it fits again. A press beside it
/// closes, as Esc does; ←→ (or the buttons at the sides) go to the others. Its backdrop and what it shows each fade in.
pub fn render_viewer(detail: &Detail, viewer: &Viewer, online: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let path = viewer.paths.get(viewer.index).cloned().unwrap_or_default();
    let several = viewer.paths.len() > 1;
    let round = |id: &'static str, name: &'static str, size_px: f32, title: Cow<'static, str>| {
        // Not the whole layer: a press beside the image closes it, and leaves the ring a key had the picture have.
        watch_pointer(div())
            .id(id)
            .tooltip(tooltip::text(title))
            .size(px(36.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover_now(|b| b.bg(rgba(0xffffff1a)))
            .hover_group(VIEWER_BUTTON)
            .child(viewer_icon(name, size_px))
    };
    // `focus-visible:ring-white/60`.
    let ring = rgba(0xffffff99);
    let controls = match detail.media.get(&path) {
        Some(Media::Done(Outcome::Loaded(image))) => {
            let stop = |id: &'static str| detail.viewer_stops.stop(id, cx);
            trial::frame_controls(&viewer.playback, image, rgb(0xffffff), ring, false, stop, cx)
        }
        _ => None,
    };
    let under = if controls.is_some() { FRAME_CONTROLS } else { 0. };
    let root = cx.entity().downgrade();
    let stage = div()
        .id("viewer-stage")
        .relative()
        .flex_1()
        .min_h_0()
        .on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx)))
        .child(
            canvas(
                move |mut bounds, _, cx| {
                    // With the buttons, which the next image may have or not: its first frame is drawn before it is
                    // measured.
                    bounds.size.height += px(under);
                    cx.defer(move |cx| {
                        let _ = root.update(cx, |this, cx| this.measure_viewer_stage(bounds, cx));
                    });
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        );
    let picture = |image: Arc<gpui::RenderImage>, width: f32, height: f32| {
        div()
            .id("viewer-picture")
            .debug_selector(|| "viewer-picture".into())
            .flex_none()
            .p_2()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_viewer_size(cx);
            }))
            .child(trial::played(
                &viewer.playback,
                &image,
                img(image.clone())
                    .w(px(width))
                    .h(px(height))
                    .object_fit(ObjectFit::Fill),
            ))
    };
    let said = |text: String| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .text_center()
            .tw_text_sm()
            .text_color(rgba(0xffffffb3))
            .child(trial::on_lines(div()).child(text))
    };
    let stage = match (detail.media.get(&path), viewer.stage) {
        (Some(Media::Done(Outcome::Loaded(image))), Some(bounds)) => {
            let natural = image.size(0);
            let natural = image_view::Size {
                width: natural.width.0 as f32,
                height: natural.height.0 as f32,
            };
            let room = image_view::Size {
                width: f32::from(bounds.size.width),
                height: f32::from(bounds.size.height) - under,
            };
            if viewer.actual {
                // As large as the image with its margin, and at least as the stage, so that it scrolls to each edge.
                let shown = stage.overflow_scroll().child(
                    div()
                        .w(px(room.width.max(natural.width + 16.)))
                        .h(px(room.height.max(natural.height + 16.)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(picture(image.clone(), natural.width, natural.height)),
                );
                shown.scrollbars().into_any_element()
            } else {
                let fit = image_view::fit_scale(
                    natural,
                    image_view::Size {
                        width: room.width - 16.,
                        height: room.height - 16.,
                    },
                )
                .max(0.);
                let fitted = div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(picture(image.clone(), natural.width * fit, natural.height * fit));
                stage.child(fitted).into_any_element()
            }
        }
        (Some(Media::Done(Outcome::Failed)), _) => stage
            .child(said(i18n::text("conversation-viewer-missing").into()))
            .into_any_element(),
        (Some(Media::Done(Outcome::Unsupported(mime))), _) => stage.child(said(not_drawn(mime))).into_any_element(),
        _ => stage.into_any_element(),
    };
    let note = match detail.media.get(&path) {
        Some(Media::Done(Outcome::Loaded(image))) => trial::image_note(image),
        _ => None,
    };
    // In the middle of the window, over the image whether it fits or scrolls (gasho-web's `fixed top-1/2`).
    let side = |id: &'static str, stop: &'static str, name: &'static str, by: isize, title: Cow<'static, str>| {
        let button = round(id, name, 20., title)
            .debug_selector(move || id.into())
            .bg(rgba(0x00000066));
        let step = act(cx, move |this, _, cx| {
            cx.stop_propagation();
            this.step_viewer(by, cx);
        });
        let stop = detail.viewer_stops.stop(stop, cx);
        (div().absolute().top_0().bottom_0().flex().items_center())
            .child(stop.button(button, Some(step)).ring_color(ring))
    };
    let shown = div()
        .relative()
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
                        .id("viewer-title")
                        .tooltip(tooltip::text(path.clone()))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .px_1()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(file_name(&path).to_owned()),
                )
                .when(several, |b| {
                    b.child(
                        div()
                            .flex_none()
                            .px_1()
                            .tw_text_xs()
                            .tabular_nums()
                            .text_color(rgba(0xffffff99))
                            .child(format!("{} / {}", viewer.index + 1, viewer.paths.len())),
                    )
                })
                .when_some(note, |b, note| {
                    b.child(
                        div()
                            .debug_selector(|| "viewer-pages".into())
                            .flex_none()
                            .px_1()
                            .tw_text_xs()
                            .tabular_nums()
                            .text_color(rgba(0xffffff99))
                            .child(note),
                    )
                })
                .when(!path.is_empty() && online, |b| {
                    let save_path = path.clone();
                    let saving = detail.saving_file.is_some();
                    let stop = detail.viewer_stops.stop("save", cx);
                    let button = round("viewer-download", "download", 18., i18n::text("common-save"))
                        .when(saving, |b| b.opacity(0.5));
                    // gasho-web's is a link, which can always be pressed: it keeps the focus while the image is saved.
                    let save = act(cx, move |this, _, cx| {
                        if !saving {
                            this.save_sent_file(save_path.clone(), cx);
                        }
                    });
                    b.child(
                        stop.presses(button, LINK_KEYS, save)
                            .focus_ring(Some(&stop.focus))
                            .ring_color(ring),
                    )
                })
                .child(
                    detail
                        .viewer_stops
                        .stop("close", cx)
                        .button(
                            round("viewer-close", "x", 20., i18n::text("common-close-esc")),
                            Some(act(cx, |this, _, cx| this.close_viewer(cx))),
                        )
                        .ring_color(ring),
                ),
        )
        .child(stage)
        .children(controls.map(|controls| div().flex_none().h(px(FRAME_CONTROLS)).py(px(6.)).child(controls)))
        .when(several, |b| {
            let previous = i18n::text("conversation-viewer-previous");
            let next = i18n::text("conversation-viewer-next");
            b.child(side("viewer-previous", "previous", "chevron-left", -1, previous).left_2())
                .child(side("viewer-next", "next", "chevron-right", 1, next).right_2())
        });
    enter::backdrop(
        "viewer-backdrop",
        super::touch::to_edges(
            div()
                .id("viewer")
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .flex_col()
                .text_color(rgb(0xffffff))
                .child(enter::fade_in("viewer-enter", shown)),
            px(0.),
        ),
        rgba(0x000000e6),
    )
}

#[cfg(test)]
mod sent_tests {
    use super::*;

    fn sent(attach: bool) -> SentFiles {
        serde_json::from_value(serde_json::json!({
            "files": [
                {"path": "/a.png", "kind": "image"},
                {"path": "/b.mp4", "kind": "video"},
                {"path": "/c.txt", "kind": "file"},
                {"path": "/d.png", "kind": "image"}
            ],
            "attach": attach
        }))
        .expect("files sent")
    }

    fn paths(files: &[&SentFile]) -> Vec<String> {
        files.iter().map(|f| f.path.clone()).collect()
    }

    // As gasho-web's `sentFilesLayout`, but for a video, which is listed with the files.
    #[test]
    fn the_images_are_shown_and_the_rest_listed_unless_they_are_offered_as_files() {
        let shown = sent(false);
        let (images, listed, viewable) = sent_layout(&shown);
        assert_eq!(paths(&images), ["/a.png", "/d.png"]);
        assert_eq!(paths(&listed), ["/b.mp4", "/c.txt"]);
        assert_eq!(viewable, ["/a.png", "/d.png"]);
        let offered = sent(true);
        let (images, listed, viewable) = sent_layout(&offered);
        assert!(images.is_empty());
        assert_eq!(paths(&listed), ["/a.png", "/b.mp4", "/c.txt", "/d.png"]);
        assert_eq!(viewable, ["/a.png", "/d.png"], "the viewer still goes through them");
    }

    #[test]
    fn what_cannot_be_done_offline_is_said_as_gasho_web_says_it() {
        assert_eq!(
            not_readable(true, true),
            "working server がオフラインのため、画像と動画の表示とファイルの保存ができません。"
        );
        assert_eq!(
            not_readable(true, false),
            "working server がオフラインのため、画像と動画を表示できません。"
        );
        assert_eq!(
            not_readable(false, true),
            "working server がオフラインのため、ファイルを保存できません。"
        );
    }

    /// A TIFF, which gasho-daemon lists as a file, is one to save where Claude offers it as that; and in Gasho.
    #[test]
    fn a_tiff_offered_as_a_file_is_said_not_to_be_saved_offline() {
        let said = |kind: &str, attach: bool| {
            let files = serde_json::json!({"files": [{"path": "/a.tiff", "kind": kind}], "attach": attach});
            lost_offline(&serde_json::from_value(files).expect("files sent"), &[])
        };
        assert_eq!(said("file", true), Some(not_readable(false, true)));
        assert_eq!(said("image", true), None);
        let shown = cfg!(feature = "canary");
        assert_eq!(said("file", false), Some(not_readable(shown, !shown)));
        // One this app draws none of is saved, whatever gasho-daemon lists it as.
        let sent =
            serde_json::json!({"files": [{"path": "/a.avif", "kind": "image"}, {"path": "/b.png", "kind": "image"}]});
        let sent: SentFiles = serde_json::from_value(sent).expect("files sent");
        let never = [&sent.files[0], &sent.files[1]];
        assert_eq!(lost_offline(&sent, &never), Some(not_readable(false, true)));
        assert_eq!(lost_offline(&sent, &never[..1]), Some(not_readable(true, true)));
        assert_eq!(lost_offline(&sent, &[]), Some(not_readable(true, false)));
    }

    // As gasho-web's `max-h-full max-w-full` with a border of 1px: never enlarged, shrunk to fit with its proportions.
    #[test]
    fn an_image_keeps_its_size_or_fits_its_slot_at_the_left_or_in_the_middle_of_a_cell() {
        let slot = Bounds::new(point(px(10.), px(20.)), size(px(600.), px(320.)));
        let image = |width, height| image_view::Size { width, height };
        let small = picture_bounds(image(40., 30.), slot, false);
        assert_eq!(small, Bounds::new(point(px(10.), px(164.)), size(px(42.), px(32.))));
        let wide = picture_bounds(image(1196., 100.), slot, false);
        assert_eq!(wide, Bounds::new(point(px(10.), px(154.)), size(px(600.), px(52.))));
        let tall = picture_bounds(image(318., 636.), slot, true);
        assert_eq!(tall, Bounds::new(point(px(229.5), px(20.)), size(px(161.), px(320.))));
    }
}

#[cfg(test)]
mod history_tests {
    use gasho_gpui::session_ui_state::{self, PendingState};
    use gasho_gpui::state::result_lost;
    use gasho_gpui::store::conversation::Input;

    use super::*;

    fn in_place_of_entries(detail: &Detail, online: bool, pending: bool) -> Option<InPlace> {
        session_ui_state::in_place_of_entries(&transcript_input(detail, online, pending))
    }

    fn failed_message(detail: &Detail) -> Option<String> {
        session_ui_state::failed_message(&transcript_input(detail, true, false))
    }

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
            blocks: blocks.into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
        }
    }

    fn text(role: TranscriptRole, text: &str) -> TranscriptEntry {
        entry(
            role,
            vec![TranscriptBlock::Text {
                text: text.into(),
                cards: Vec::new(),
            }],
        )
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
        let previous = row_ids(&tail, Layout::default());
        let all: Vec<TranscriptEntry> = older.iter().chain(&tail).cloned().collect();
        let rows = row_ids(&all, Layout::default());
        let top_of = |index: usize| Some(px(index as f32 * 100. - 30.));

        // "done", 70 px below the top of the view, is the third row once the older page came.
        assert_eq!(
            anchor_after_prepend(1, &previous, &rows, older.len(), top_of),
            Some((2, px(70.)))
        );
        // The result at the top joined its call above: the row after it keeps its place.
        assert_eq!(
            anchor_after_prepend(0, &previous, &rows, older.len(), top_of),
            Some((2, px(70.)))
        );
        assert_eq!(anchor_after_prepend(0, &previous, &rows, older.len(), |_| None), None);

        // In cards, the turn of "done" is a card, which keeps its place once its message came with the older page.
        let cards = Layout {
            cards: true,
            at_work: false,
        };
        let previous = row_ids(&tail, cards);
        let rows = row_ids(&all, cards);
        // The message after "done" has nothing after it yet: no card while the session does not work.
        assert_eq!(previous.len(), 2);
        assert_eq!(previous[0], RowId::Card(1));
        assert_eq!(
            anchor_after_prepend(0, &previous, &rows, older.len(), top_of),
            Some((1, px(-30.)))
        );
    }

    #[test]
    fn a_page_that_could_not_be_read_is_said_above_the_entries_until_it_is_asked_for_again() {
        let mut detail = Detail::new("m1", "s1", false);
        detail.transcript_mut().loaded = true;
        detail.transcript_mut().start = 50;
        detail.transcript_mut().entries = vec![TranscriptEntry {
            uuid: "u1".into(),
            ..TranscriptEntry::default()
        }];
        assert_eq!(failed_message(&detail), None);

        detail.set_not_read(Page::Older, "履歴の取得がタイムアウトしました");
        assert_eq!(
            failed_message(&detail).as_deref(),
            Some("会話を読み込めませんでした：履歴の取得がタイムアウトしました")
        );
        // The latest page read again too; with no entries, it is said in their place instead.
        detail.set_not_read(Page::Latest, "見つかりません");
        assert_eq!(
            failed_message(&detail).as_deref(),
            Some("会話を読み込めませんでした：見つかりません")
        );
        detail.transcript_mut().entries.clear();
        assert_eq!(failed_message(&detail), None);
    }

    #[test]
    fn the_conversation_darkens_behind_the_message_box_as_gasho_web_s_fade_under_its_mask() {
        // 40px above a message box 120px tall: from nothing, darkening by a curve over 56px, then straight to 85%.
        assert_eq!(behind_alpha(0., 160.), 0.);
        assert!((behind_alpha(28., 160.) - 0.85 * 28. / 160. * 0.5).abs() < 1e-6);
        assert!((behind_alpha(56., 160.) - 0.85 * 56. / 160.).abs() < 1e-6);
        assert!((behind_alpha(160., 160.) - 0.85).abs() < 1e-6);
    }

    #[test]
    fn the_keys_move_through_the_list_of_the_messages_sent_as_radix_s_menu() {
        // From none, as the list opens: ↓ PageUp Home to the first, ↑ PageDown End to the last.
        for key in ["down", "pageup", "home"] {
            assert_eq!(sent_step(None, key, 5), Some(0), "{key}");
        }
        for key in ["up", "pagedown", "end"] {
            assert_eq!(sent_step(None, key, 5), Some(4), "{key}");
        }
        // Not round the ends.
        assert_eq!(sent_step(Some(2), "down", 5), Some(3));
        assert_eq!(sent_step(Some(4), "down", 5), Some(4));
        assert_eq!(sent_step(Some(2), "up", 5), Some(1));
        assert_eq!(sent_step(Some(0), "up", 5), Some(0));
        assert_eq!(sent_step(Some(2), "pageup", 5), Some(0));
        assert_eq!(sent_step(Some(2), "end", 5), Some(4));
        assert_eq!(sent_step(Some(2), "left", 5), None);
        assert_eq!(sent_step(None, "down", 0), None);
    }

    #[test]
    fn an_item_the_keys_go_to_is_scrolled_into_the_list_as_chromium_scrolls_to_the_focus() {
        let at = |top: f32, height: f32, scrolled: f32| revealed(px(top), px(height), px(scrolled), px(100.));
        // Seen whole: it stays.
        assert_eq!(at(10., 30., 0.), None);
        // Seen in part: to its nearest edge.
        assert_eq!(at(90., 30., 0.), Some(px(20.)));
        assert_eq!(at(40., 30., 50.), Some(px(40.)));
        // Not seen: to the middle.
        assert_eq!(at(300., 30., 0.), Some(px(265.)));
        assert_eq!(centered(px(300.), px(30.), px(100.)), px(265.));
    }

    #[test]
    fn a_message_sent_is_scrolled_to_16px_under_the_top_within_what_scrolls() {
        assert_eq!(sent_offset(px(500.), px(1000.)), px(-484.));
        assert_eq!(sent_offset(px(10.), px(1000.)), px(0.));
        assert_eq!(sent_offset(px(1500.), px(1000.)), px(-1000.));
    }

    #[test]
    fn an_input_sent_says_how_far_it_has_got_as_gasho_web_s() {
        let mut pending = Pending {
            text: "直して".into(),
            files: vec![],
            state: PendingState::Sending,
            request_id: String::new(),
            after: 0,
            while_working: true,
            sent_at: None,
            page: false,
            at: 0.,
        };
        assert_eq!(
            pending_state(&pending, false),
            "送信待ち（今の手順が終わったら届きます）"
        );
        pending.while_working = false;
        assert_eq!(pending_state(&pending, false), "送信中…");
        pending.state = PendingState::Sent;
        assert_eq!(pending_state(&pending, false), "送信中…");
        assert_eq!(pending_state(&pending, true), "実行中…");
        pending.state = PendingState::Queued;
        pending.while_working = true;
        assert_eq!(pending_state(&pending, false), "送信待ち（作業が終わったら送ります）");
        assert_eq!(pending_state(&pending, true), "送信待ち（作業が終わったら実行します）");
        pending.state = PendingState::Sending;
        assert_eq!(pending_state(&pending, true), "送信中…");
    }

    #[test]
    fn without_entries_the_conversation_says_why_in_their_place() {
        let mut detail = Detail::new("m1", "s1", false);
        let said = |detail: &Detail, online, pending| in_place_of_entries(detail, online, pending);
        let note = |text: &'static str| Some(InPlace::Note(text.into()));
        assert_eq!(
            said(&detail, false, false),
            Some(InPlace::Offline),
            "the note at the end of the conversation says it"
        );
        assert_eq!(
            offline_said("作業機"),
            "working server「作業機」がオフラインです。つながったら、続きを読み込みます。"
        );
        assert_eq!(said(&detail, true, false), note("読み込み中…"));
        detail.set_awaited(Page::Latest);
        assert_eq!(said(&detail, false, false), note("読み込み中…"));

        detail.set_not_read(Page::Latest, "セッションが見つかりません");
        assert_eq!(
            said(&detail, true, false),
            Some(InPlace::Failed(
                "会話を読み込めませんでした：セッションが見つかりません".into()
            ))
        );

        detail.set_idle();
        detail.transcript_mut().loaded = true;
        assert_eq!(said(&detail, true, false), note("まだ会話がありません"));
        // A message sent is shown instead.
        assert_eq!(said(&detail, true, true), None);
        detail.transcript_mut().entries = vec![TranscriptEntry::default()];
        assert_eq!(said(&detail, false, false), None);
    }

    #[test]
    fn losing_the_connection_while_loading_older_history_shows_only_the_top_error() {
        let mut detail = Detail::new("m1", "s1", false);
        detail.transcript_mut().loaded = true;
        detail.transcript_mut().start = 50;
        detail.transcript_mut().entries = vec![TranscriptEntry::default()];
        detail.set_awaited(Page::Older);

        detail.connection_lost();
        detail.take_in(Input::ConnectionLost);

        assert!(detail.awaited().is_none());
        assert_eq!(detail.not_read(Page::Older), Some(&*result_lost()));
        assert_eq!(
            failed_message(&detail).as_deref(),
            Some(format!("会話を読み込めませんでした：{}", result_lost()).as_str())
        );
        assert!(detail.error.is_none());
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

    // A diagram takes the place of its text on its way (4rtofl/Gasho.Epic#1278).
    #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
    #[test]
    fn a_glide_goes_on_from_where_the_transcript_is_put_and_is_there_in_time() {
        let start = Instant::now();
        let glide = Glide::new(px(0.), px(-5000.), start);
        for part in [0.1, 0.5, 0.9] {
            let now = start + glide.duration.mul_f32(part);
            let at = glide.at(now).0 + px(30.);
            let on = glide.go_on(at, px(-5520.), now);
            assert!(
                (on.at(now).0 - at).abs() < px(0.1),
                "{part}: {:?} for {at:?}",
                on.at(now)
            );
            let soon = on.at(now + 5 * MS).0;
            assert!(px(-5520.) < soon && soon < at, "{part}: {soon:?} from {at:?}");
            assert_eq!(on.at(start + glide.duration), (px(-5520.), false));
        }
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

    #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
    #[test]
    fn a_glide_goes_on_from_where_it_is_as_what_is_on_its_way_takes_less_room() {
        let scroll = ScrollHandle::new();
        scroll.set_offset(point(px(0.), px(-100.)));
        let start = Instant::now();
        let glide = Cell::new(Some(Glide::new(px(-100.), px(-500.), start)));
        assert!(glide_on(&glide, &scroll, start + 160 * MS));
        let y = scroll.offset().y;
        assert!(px(-400.) < y && y < px(-200.), "{y:?}");
        glide.set(glide.get().map(|glide| {
            // 50px less, 400px down.
            glide.moved(y, |y| if y < px(-400.) { y + px(50.) } else { y })
        }));
        assert!(glide_on(&glide, &scroll, start + 160 * MS));
        assert!(
            (scroll.offset().y - y).abs() < px(0.1),
            "{:?}, not {y:?}",
            scroll.offset().y
        );
        assert!(!glide_on(&glide, &scroll, start + 400 * MS));
        assert_eq!(scroll.offset().y, px(-450.));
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
pub(super) mod layer_tests {
    pub(in crate::ui) use gasho_gpui_ui_kit::written::Written;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};

    use super::super::file_reads::Reader;
    use super::super::media::Came;
    use super::super::parts::{painted_boxes, painted_lines, window_for_test};
    use super::super::tests::root_for_test;
    use super::super::{INPUT, Screen};
    use super::*;
    use gasho_gpui::file_router::{FileKey, FileSource};
    use gasho_gpui::reply_image::reply_image;

    /// How many moving parts the conversation laid out for the layer over it.
    fn laid_out(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
        root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).laid_out())
    }

    /// The open session, of a working server connected (`online`), with a SendUserFile call of `files` in its
    /// conversation, and `media` read.
    fn sending(root: &mut Root, online: bool, files: &[(&str, &str)], media: Vec<(&str, Came)>) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![
            serde_json::from_value(serde_json::json!({
                "id": "m1", "name": "box", "connected": online,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle"}]
            }))
            .expect("a machine"),
        ]
        .into();
        let files: Vec<_> = files
            .iter()
            .map(|(path, kind)| serde_json::json!({"path": path, "kind": kind}))
            .collect();
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().loaded = true;
        detail.transcript_mut().entries = vec![
            serde_json::from_value(serde_json::json!({
                "uuid": "a", "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": files}}
                ]
            }))
            .expect("an entry"),
        ];
        detail.transcript_mut().revision += 1;
        for (path, came) in media {
            detail.media.put(path, came);
        }
    }

    fn picture(width: u32, height: u32, cx: &mut VisualTestContext) -> Came {
        let bytes = super::super::tests::bmp(width, height);
        Outcome::Loaded(cx.update(|_, cx| {
            gpui::Image::from_bytes(gpui::ImageFormat::Bmp, bytes)
                .to_image_data(cx.svg_renderer())
                .expect("a picture")
        }))
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    // gasho-web's `compaction:${summary.uuid}`: the mark before it comes with the page read after it was opened.
    #[test]
    fn a_summary_opened_stays_open_as_its_mark_is_read_before_it() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let entry = |value: serde_json::Value| -> TranscriptEntry { serde_json::from_value(value).expect("an entry") };
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![]);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.start = 10;
            transcript.entries = vec![entry(serde_json::json!({
                "uuid": "s", "role": "user", "compaction": "summary", "blocks": [{"type": "text", "text": "ここまで"}]
            }))];
        });
        redraw(&root, cx);
        let line = cx.debug_bounds("compaction").expect("its line").center();
        cx.simulate_click(line, Modifiers::none());
        redraw(&root, cx);
        assert!(cx.debug_bounds("compaction-summary").is_some(), "opened");
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.start = 9;
            let mark = serde_json::json!({"uuid": "m", "role": "system", "compaction": "mark", "blocks": []});
            transcript.entries.insert(0, entry(mark));
            transcript.revision += 1;
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("compaction-summary").is_some(), "still open");
    }

    // As gasho-web's `SLOT` and `CELL`: one image alone in a slot 320px high (240px in a narrow window), several in cells
    // 160px high, three a row (128px, two a row).
    #[test]
    fn the_images_claude_sent_take_gasho_web_s_slots_one_alone_large_several_in_cells() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let one = picture(40, 30, cx);
        root.update(cx, |root, _| {
            sending(root, true, &[("/repo/a.bmp", "image")], vec![("/repo/a.bmp", one)])
        });
        redraw(&root, cx);
        let slot = cx.debug_bounds("sent-slot").expect("the slot is drawn");
        assert_eq!(slot.size.height, px(320.));
        cx.simulate_resize(size(px(700.), px(900.)));
        redraw(&root, cx);
        assert_eq!(
            cx.debug_bounds("sent-slot").expect("the slot is drawn").size.height,
            px(240.)
        );

        let three = [
            ("/repo/a.bmp", "image"),
            ("/repo/b.bmp", "image"),
            ("/repo/c.bmp", "image"),
        ];
        root.update(cx, |root, _| sending(root, true, &three, vec![]));
        redraw(&root, cx);
        let grid = cx.debug_bounds("sent-grid").expect("the grid is drawn");
        let cell = cx.debug_bounds("sent-slot").expect("a cell is drawn");
        // Laid out to the half pixel.
        let width = (grid.size.width - px(8.)) / 2.;
        assert!((cell.size.width - width).abs() <= px(0.5), "{cell:?} in {grid:?}");
        assert_eq!(cell.size.height, px(128.));
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        let grid = cx.debug_bounds("sent-grid").expect("the grid is drawn");
        let cell = cx.debug_bounds("sent-slot").expect("a cell is drawn");
        // Laid out to the half pixel.
        let width = (grid.size.width - px(16.)) / 3.;
        assert!((cell.size.width - width).abs() <= px(0.5), "{cell:?} in {grid:?}");
        assert_eq!(cell.size.height, px(160.));
    }

    // As gasho-web's `Viewer`: the image fits the window; pressed, it is at its own size, and pressed again it fits. A
    // press beside it closes the viewer; the buttons at its sides go to the others.
    #[test]
    fn the_viewer_shows_an_image_at_its_own_size_when_pressed_and_closes_when_pressed_beside() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let large = picture(2000, 1000, cx);
        let small = picture(40, 30, cx);
        root.update(cx, |root, cx| {
            let files = [("/repo/a.bmp", "image"), ("/repo/b.bmp", "image")];
            sending(root, true, &files, vec![("/repo/a.bmp", large), ("/repo/b.bmp", small)]);
            root.open_viewer(vec!["/repo/a.bmp".into(), "/repo/b.bmp".into()], 0, cx);
        });
        redraw(&root, cx);
        let viewer = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                root.detail_ref().unwrap().viewer.as_ref().map(|v| (v.index, v.actual))
            })
        };
        // Fit within the window, with its margin of 8px.
        let fit = cx.debug_bounds("viewer-picture").expect("the image is drawn");
        assert_eq!(fit.size.width, px(1400.), "as wide as the window");
        assert!(
            ((fit.size.width - px(16.)) / (fit.size.height - px(16.)) - 2.).abs() < 0.01,
            "{fit:?}"
        );

        cx.simulate_click(fit.center(), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(viewer(&root, cx), Some((0, true)));
        let own = cx.debug_bounds("viewer-picture").expect("the image is drawn");
        assert_eq!(own.size, size(px(2016.), px(1016.)));
        cx.simulate_click(point(px(700.), px(450.)), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(viewer(&root, cx), Some((0, false)), "pressed again, it fits");

        let next = cx.debug_bounds("viewer-next").expect("the button is drawn");
        cx.simulate_click(next.center(), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(viewer(&root, cx), Some((1, false)));
        let picture = cx.debug_bounds("viewer-picture").expect("the image is drawn");
        assert_eq!(picture.size, size(px(56.), px(46.)), "a small one is not enlarged");
        cx.simulate_click(point(picture.right() + px(40.), picture.center().y), Modifiers::none());
        redraw(&root, cx);
        assert_eq!(viewer(&root, cx), None, "pressed beside it, it closes");
    }

    /// 完了の条件 1, 3 and 7 of 4rtofl/Gasho.GPUI#695, for the files Claude sends and the user attaches: gasho-daemon
    /// lists a TIFF and a HEIC as files.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_shows_a_tiff_claude_sent_as_an_image_and_one_not_drawn_as_a_file_to_save_too() {
        const TIFF: &[u8] = include_bytes!("../../tests/fixtures/images/two-pages.tiff");
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        // As an older gasho-daemon tells its type.
        let entry = cx.update(|_, cx| trial::read_image("application/octet-stream", TIFF, &cx.svg_renderer()));
        let entry = entry.expect("a TIFF");
        root.update(cx, |root, _| {
            sending(root, true, &[("/repo/a.tiff", "file")], vec![("/repo/a.tiff", entry)]);
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("sent-slot").is_some());
        assert!(cx.debug_bounds("sent-file-chip").is_none());
        root.update(cx, |root, cx| root.open_viewer(vec!["/repo/a.tiff".into()], 0, cx));
        redraw(&root, cx);
        assert!(cx.debug_bounds("viewer-pages").is_some());
        root.update(cx, |root, cx| {
            root.close_viewer(cx);
            root.open_attached_image("/repo/a.tiff".into(), "a.tiff".into(), cx);
        });
        for _ in 0..2 {
            redraw(&root, cx);
        }
        assert!(cx.debug_bounds("attached-viewer-pages").is_some());

        root.update(cx, |root, cx| {
            root.close_viewer(cx);
            let heic = Outcome::Unsupported("image/heic".into());
            sending(root, true, &[("/repo/b.heic", "file")], vec![("/repo/b.heic", heic)]);
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("sent-slot").is_none());
        assert!(cx.debug_bounds("sent-file-chip").is_some(), "it is still saved");
        assert!(cx.debug_bounds("sent-said").is_some(), "why it is not shown is said");
        // Of several, why is said once, and not in a cell for each.
        let paths = ["/repo/b.heic", "/repo/c.HEIF", "/repo/d.heic"];
        root.update(cx, |root, _| {
            sending(root, true, &paths.map(|path| (path, "file")), vec![])
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("sent-grid").is_none());
        let heics = paths.map(|path| serde_json::from_value(serde_json::json!({"path": path, "kind": "file"})));
        let heics: [SentFile; 3] = heics.map(|heic| heic.expect("a file sent"));
        let said = root.read_with(cx, |root, _| {
            all_never_said(&heics.each_ref(), root.detail_ref().unwrap()).len()
        });
        assert_eq!(said, 1);
        assert!(not_drawn("image/heic").contains("この OS では表示できません"));
        // So is an AVIF, which gasho-daemon lists as an image.
        root.update(cx, |root, _| {
            let avif = Outcome::Unsupported("image/avif".into());
            sending(root, true, &[("/repo/c.avif", "image")], vec![("/repo/c.avif", avif)]);
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("sent-file-chip").is_some(), "it can be saved");
        assert_eq!(not_drawn("image/jxl"), "この形式は表示できません（image/jxl）");
    }

    /// 完了の条件 3 of 4rtofl/Gasho.GPUI#695, for a picture in the conversation.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_says_which_page_a_picture_in_the_conversation_is() {
        const TIFF: &[u8] = include_bytes!("../../tests/fixtures/images/two-pages.tiff");
        let mut cx = TestAppContext::single();
        let (_, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        let entry = cx.update(|_, cx| trial::read_image("image/tiff", TIFF, &cx.svg_renderer()));
        let (Some(Outcome::Loaded(pages)), Outcome::Loaded(one)) = (entry, picture(4, 3, cx)) else {
            panic!("not read")
        };
        assert_eq!(
            sent_tip("/repo/a.tiff", &pages),
            "a.tiff（1 / 2 ページ。押すと大きく表示）"
        );
        assert_eq!(sent_tip("/repo/b.png", &one), "b.png（押すと大きく表示）");
    }

    /// 完了の条件 7 of 4rtofl/Gasho.GPUI#695, on this OS (Linux): why a HEIC is not drawn is said before it is read, so that
    /// nothing moves as the answer comes, and one offered as a file is saved as it is pressed.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_says_at_once_that_it_draws_no_heic_here_and_saves_one_as_it_is_pressed() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        for reading in [false, true] {
            root.update(cx, |root, _| {
                sending(root, true, &[("/repo/b.heic", "file")], vec![]);
                if reading {
                    let read = root.detail_mut().unwrap().media.want_opened("/repo/b.heic");
                    assert!(read.is_some());
                }
            });
            redraw(&root, cx);
            assert!(cx.debug_bounds("sent-slot").is_none());
            assert!(cx.debug_bounds("sent-file-chip").is_some() && cx.debug_bounds("sent-said").is_some());
        }
        root.update(cx, |root, _| {
            root.detail_mut().unwrap().media.forget("/repo/b.heic");
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            for block in transcript.entries.iter_mut().flat_map(|entry| &mut entry.blocks) {
                if let TranscriptBlock::ToolUse { sent: Some(sent), .. } = block {
                    sent.attach = true;
                }
            }
            transcript.revision += 1;
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("sent-slot").is_none());
        let chip = cx.debug_bounds("sent-file-chip").expect("the chip is drawn");
        cx.simulate_click(chip.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
    }

    /// A photo made a JPEG on its way that keeps the name of a HEIC: once it is read, it is a picture as any other, also as
    /// it is read again, and what is said of one that is broken is not that it is a HEIC.
    #[cfg(feature = "canary")]
    #[test]
    fn gasho_canary_draws_a_jpeg_named_as_a_heic() {
        const PATH: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-a.heic";
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        let files = [(PATH, "file"), ("/repo/b.png", "image")];
        let media = vec![("/repo/b.png", picture(4, 3, cx))];
        root.update(cx, |root, _| {
            sending(root, true, &files, media);
            // The user sent it too.
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.entries.push(TranscriptEntry {
                uuid: "u".into(),
                role: TranscriptRole::User,
                blocks: [TranscriptBlock::Text {
                    text: format!("見て\n@{PATH}"),
                    cards: Vec::new(),
                }]
                .into(),
                ..TranscriptEntry::default()
            });
            transcript.revision += 1;
        });
        // Whether it is a picture, or its place, beside the other one; else it is a file to save.
        let read = |entry, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                let media = &mut root.detail_mut().unwrap().media;
                media.forget(PATH);
                let asked = media.want_opened(PATH).expect("to be read");
                if let Some(entry) = entry {
                    root.media_came(&asked, entry, cx);
                }
            });
            redraw(&root, cx);
            let (grid, said) = (cx.debug_bounds("sent-grid"), cx.debug_bounds("sent-said"));
            assert_ne!(grid.is_some(), said.is_some());
            let failed = root.read_with(cx, |root, _| {
                let entry = root.detail_ref().unwrap().media.get(PATH);
                matches!(entry, Some(Media::Done(Outcome::Failed | Outcome::Unsupported(_))))
            });
            let chip = cx.debug_bounds("attachment-chip").is_some();
            assert_eq!(chip, failed || said.is_some());
            grid.is_some()
        };
        assert!(!read(None, cx) && !read(Some(Outcome::Failed), cx));
        let drawn = picture(4, 3, cx);
        assert!(read(Some(drawn), cx) && read(None, cx) && read(Some(Outcome::Failed), cx));
        // One sent in its place that is a HEIC.
        assert!(!read(Some(Outcome::Unsupported("image/heic".into())), cx) && !read(None, cx));
        assert!(read(Some(Outcome::Unsupported("image/jpeg".into())), cx));
    }

    /// 完了の条件 8 of 4rtofl/Gasho.GPUI#695.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn gasho_lists_a_tiff_claude_sent_as_a_file_to_save() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, _| sending(root, true, &[("/repo/a.tiff", "file")], vec![]));
        redraw(&root, cx);
        assert!(cx.debug_bounds("sent-slot").is_none());
        assert!(cx.debug_bounds("sent-file-chip").is_some());
    }

    // As gasho-web's `sentFilesLayout`: an image Claude offered as a file is read once the viewer shows it.
    #[test]
    fn an_image_offered_as_a_file_is_read_as_the_viewer_opens_it() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            sending(root, true, &[("/repo/a.bmp", "image")], vec![]);
            root.open_viewer(vec!["/repo/a.bmp".into()], 0, cx);
            let media = &root.detail_ref().unwrap().media;
            assert!(matches!(media.get("/repo/a.bmp"), Some(Media::Reading(_))));
        });
    }

    /// The open session, of a message sent, a reply longer than the window and `last`, read to its end, with `media`
    /// read.
    fn read_to_its_end(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        last: serde_json::Value,
        media: Vec<(&str, Came)>,
    ) {
        let reply: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
        root.update(cx, |root, _| {
            sending(root, true, &[], media);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.entries = serde_json::from_value(serde_json::json!([
                {"uuid": "u0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
                {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": reply.join("\n\n")}]},
                last
            ]))
            .expect("the entries");
            transcript.revision += 1;
        });
        redraw(root, cx);
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").scroll_to_bottom();
        });
        // The pill comes in from the frame after the one it is first read in, over `FADE` and `RISE`.
        redraw(root, cx);
        redraw(root, cx);
        cx.executor().advance_clock(Duration::from_millis(200));
        redraw(root, cx);
    }

    /// Where the pill of the messages sent shows. It is laid out while it is hidden too: its ground tells.
    fn pill(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
        let pill = cx.debug_bounds("sent-prompts-pill")?;
        let shows = painted_boxes(cx)
            .iter()
            .any(|b| b.ground & 0xff == 0xf2 && pill.contains(&b.bounds.center()));
        shows.then_some(pill)
    }

    /// Presses `image`, at the end of the conversation, then closes it by Esc: the pill is drawn but while it is open.
    /// Without [`redraw`], which draws the conversation again whether or not it hears of the image.
    fn the_pill_goes_while_open(root: &Entity<Root>, cx: &mut VisualTestContext, image: &'static str) {
        let viewing = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().viewing())
        };
        let shown = pill(cx).expect("the message sent is above: the pill says it");
        let image = cx.debug_bounds(image).expect("the image is drawn");
        cx.simulate_click(image.center(), Modifiers::none());
        cx.run_until_parked();
        assert!(viewing(root, cx), "the image opens");
        assert_eq!(cx.debug_bounds("sent-prompts-pill"), None, "not over the image");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!viewing(root, cx), "Esc closes it");
        assert_eq!(pill(cx), Some(shown), "back where it was");
    }

    // 4rtofl/Gasho.Epic#1684: deferred, the pill is drawn over the image open over the whole window.
    #[test]
    fn the_pill_of_the_messages_sent_is_not_drawn_over_an_image_of_claude_s_and_is_back_as_it_closes() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let image = picture(40, 30, cx);
        let sent = serde_json::json!({"uuid": "a1", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": [{"path": "/repo/a.bmp", "kind": "image"}]}}
        ]});
        read_to_its_end(&root, cx, sent, vec![("/repo/a.bmp", image)]);
        the_pill_goes_while_open(&root, cx, "sent-slot");
    }

    #[test]
    fn the_pill_of_the_messages_sent_is_not_drawn_over_an_image_of_the_person_s_and_is_back_as_it_closes() {
        const SHOT: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let image = picture(40, 30, cx);
        let sent = serde_json::json!({"uuid": "u1", "role": "user", "blocks": [
            {"type": "text", "text": format!("見て\n@{SHOT}")}
        ]});
        read_to_its_end(&root, cx, sent, vec![(SHOT, image)]);
        the_pill_goes_while_open(&root, cx, "attachment-thumbnail");
    }

    // As gasho-web's `AttachmentChip`: an image the person sent opens only while its file can be read, over the whole
    // window in a box 70 % of it high (`AttachedImage`).
    #[test]
    fn an_image_sent_opens_from_its_chip_only_online_in_a_box_of_seven_tenths_of_the_window() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let said = |root: &mut Root, online: bool| {
            sending(root, online, &[], vec![]);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.entries = vec![TranscriptEntry {
                uuid: "u".into(),
                role: TranscriptRole::User,
                blocks: [TranscriptBlock::Text {
                    text: "見て\n@/home/me/gasho/attachments/s1/20261210T123456-1-shot.png".into(),
                    cards: Vec::new(),
                }]
                .into(),
                ..TranscriptEntry::default()
            }];
            transcript.revision += 1;
        };
        let attached = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().attached.is_some())
        };
        root.update(cx, |root, _| said(root, false));
        redraw(&root, cx);
        let chip = cx.debug_bounds("attachment-chip").expect("the chip is drawn");
        cx.simulate_click(chip.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(!attached(&root, cx), "offline, it cannot be read");

        root.update(cx, |root, _| said(root, true));
        redraw(&root, cx);
        cx.simulate_click(chip.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(attached(&root, cx));
        let stage = cx.debug_bounds("attached-viewer-stage").expect("the box is drawn");
        assert_eq!(stage.size.height, px(630.));
        // Once read, its size and zoom below it, with 「全体を表示」 as gasho-web's `PANEL_BUTTON`: a line of `text-xs` and
        // `py-1` in its border.
        let read = picture(40, 30, cx);
        root.update(cx, |root, _| {
            let media = &mut root.detail_mut().expect("the session is open").media;
            media.put("/home/me/gasho/attachments/s1/20261210T123456-1-shot.png", read);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        let fit = cx.debug_bounds("attached-viewer-fit").expect("「全体を表示」 is drawn");
        assert_eq!(fit.size.height, px(26.));
    }

    // 4rtofl/Gasho.Epic#486: a file the person sent that is not an image opens nothing as its chip is pressed, while the
    // working server is connected too (Gasho Canary's Viewer opens it: `file_viewer/tests.rs`); an image sent, opened as
    // it is pressed, closes with Esc.
    #[test]
    fn a_chip_of_a_file_that_is_no_image_opens_nothing_and_esc_closes_an_image_sent() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let said = |root: &mut Root, file: &str| {
            sending(root, true, &[], vec![]);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.entries = vec![TranscriptEntry {
                uuid: "u".into(),
                role: TranscriptRole::User,
                blocks: [TranscriptBlock::Text {
                    text: format!("見て\n@/home/me/gasho/attachments/s1/20261210T123456-1-{file}"),
                    cards: Vec::new(),
                }]
                .into(),
                ..TranscriptEntry::default()
            }];
            transcript.revision += 1;
        };
        let attached = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().attached.is_some())
        };

        root.update(cx, |root, _| said(root, "notes.txt"));
        redraw(&root, cx);
        assert!(
            cx.debug_bounds("attachment-thumbnail").is_none(),
            "no picture of a text"
        );
        #[cfg(not(feature = "canary"))]
        {
            let chip = cx.debug_bounds("attachment-chip").expect("the chip is drawn");
            cx.simulate_click(chip.center(), Modifiers::none());
            redraw(&root, cx);
            assert!(!attached(&root, cx), "a text opens nothing");
            assert!(root.read_with(cx, |root, _| !root.detail_ref().unwrap().viewing()));
        }

        root.update(cx, |root, _| said(root, "shot.png"));
        redraw(&root, cx);
        let image = cx
            .debug_bounds("attachment-thumbnail")
            .or_else(|| cx.debug_bounds("attachment-chip"))
            .expect("the image is drawn");
        cx.simulate_click(image.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(attached(&root, cx), "the image opens");
        let collapsed = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.sidebar.collapsed);
        let before = collapsed(cx);
        cx.simulate_keystrokes("ctrl-b");
        assert_ne!(collapsed(cx), before, "the screen's keys go on as they did");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!attached(&root, cx), "Esc closes it");
        assert!(root.read_with(cx, |root, _| !root.detail_ref().unwrap().viewing()));
    }

    // As gasho-web's `THUMBNAIL` (`h-24 w-32`, `object-cover`) and the margins around it: an image the person sent is
    // cut to its box about its middle. Below it, 4px (its `mb-1`) to what comes next, which takes the place of the
    // bubble's 8px (`space-y-2`) after the text; on a page, it is right under the text, which nothing spaces there.
    #[test]
    fn an_image_sent_is_cut_about_its_middle_4px_above_what_comes_next_and_on_a_page_right_under_the_text() {
        const SHOT: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let square = picture(40, 40, cx);
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![(SHOT, square)]);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.entries = vec![
                serde_json::from_value(serde_json::json!({
                    "uuid": "u", "role": "user", "ts": "2026-12-10T12:34:56Z",
                    "blocks": [{"type": "text", "text": format!("見て\n@{SHOT}")}]
                }))
                .expect("an entry"),
            ];
            transcript.revision += 1;
        });
        redraw(&root, cx);
        let thumbnail = cx
            .debug_bounds("attachment-thumbnail")
            .expect("the picture's box is drawn");
        let image = cx
            .debug_bounds("attachment-thumbnail-image")
            .expect("the picture is drawn");
        // The picture fills its box inside its 1px border, whatever its shape, for the square to be cut about the box's
        // middle.
        assert_eq!(
            image,
            Bounds::new(thumbnail.origin + point(px(1.), px(1.)), size(px(126.), px(94.)))
        );
        let said = cx.debug_bounds("user-said").expect("the text is drawn");
        assert_eq!(thumbnail.origin.y - said.bottom(), px(8.));
        let time = cx.debug_bounds("user-time").expect("the time is drawn");
        assert_eq!(time.origin.y - thumbnail.bottom(), px(4.));

        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").transcript_mut().turns =
                serde_json::from_value(serde_json::json!([{"index": 0, "uuid": "u", "prompt": "見て"}]))
                    .expect("the turns");
        });
        redraw(&root, cx);
        let thumbnail = cx
            .debug_bounds("attachment-thumbnail")
            .expect("the picture's box is drawn");
        let said = cx.debug_bounds("user-said").expect("the text is drawn");
        assert_eq!(thumbnail.origin.y, said.bottom());
    }

    // gasho-web's `title`s: an image Claude sent, and one the person sent, say what they are and what pressing them does
    // once the pointer has rested on them.
    #[test]
    fn the_images_sent_say_what_pressing_them_does_once_the_pointer_rests_on_them() {
        const SHOT: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let rest_on = |cx: &mut VisualTestContext, selector: &'static str| {
            let part = cx.debug_bounds(selector).expect("the part is drawn");
            cx.simulate_mouse_move(part.center(), None, Modifiers::none());
            cx.executor().advance_clock(std::time::Duration::from_millis(600));
            cx.run_until_parked();
            cx.debug_bounds("tooltip").is_some()
        };
        let (sent, attached) = (picture(40, 30, cx), picture(40, 40, cx));
        root.update(cx, |root, _| {
            sending(root, true, &[("/repo/a.bmp", "image")], vec![("/repo/a.bmp", sent)]);
        });
        redraw(&root, cx);
        assert!(rest_on(cx, "sent-slot"));

        root.update(cx, |root, _| {
            sending(root, true, &[], vec![(SHOT, attached)]);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.entries = vec![
                serde_json::from_value(serde_json::json!({
                    "uuid": "u", "role": "user", "blocks": [{"type": "text", "text": format!("見て\n@{SHOT}")}]
                }))
                .expect("an entry"),
            ];
            transcript.revision += 1;
        });
        redraw(&root, cx);
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("tooltip").is_none(), "gone once the pointer leaves");
        assert!(rest_on(cx, "attachment-thumbnail"));
    }

    /// The session's folder, from the list of sessions [`sending`] set.
    fn follow(root: &mut Root) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.follow_open_session();
    }

    /// Claude's reply, `text`, as the conversation.
    fn replied(root: &mut Root, text: &str) {
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().entries = vec![
            serde_json::from_value(serde_json::json!({
                "uuid": "r", "role": "assistant", "blocks": [{"type": "text", "text": text}]
            }))
            .expect("an entry"),
        ];
        detail.transcript_mut().revision += 1;
    }

    // As gasho-web's `ReplyImage` (`IMG`): an image of Claude's is a picture as large as it is, at most as wide as the
    // text and 70 % of the window high. Once it cannot be read, and while the working server it is on is away, it is its
    // link.
    #[test]
    fn claude_s_images_are_pictures_as_large_as_they_are_within_the_text_and_seven_tenths_of_the_window() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let said = |root: &mut Root, online: bool, media: Vec<(&str, Came)>| {
            sending(root, online, &[], media);
            replied(
                root,
                "縦長：\n![縦](https://example.test/tall.png)\n\n![横](https://example.test/wide.png) ![小](/tmp/small.png)\n\n![消えた](docs/gone.png)",
            );
        };
        let (tall, wide, small) = (picture(200, 2000, cx), picture(4000, 300, cx), picture(40, 30, cx));
        root.update(cx, |root, _| {
            said(
                root,
                true,
                vec![
                    ("https://example.test/tall.png", tall),
                    ("https://example.test/wide.png", wide),
                    ("/tmp/small.png", small),
                    ("/repo/docs/gone.png", Outcome::Failed),
                ],
            );
            follow(root);
        });
        redraw(&root, cx);
        let tall = cx
            .debug_bounds("reply-image:https://example.test/tall.png")
            .expect("a picture");
        assert_eq!(tall.size, size(px(63.), px(630.)), "70 % of the window high");
        let row = cx
            .debug_bounds("reply-picture:https://example.test/wide.png")
            .expect("a picture");
        let wide = cx
            .debug_bounds("reply-image:https://example.test/wide.png")
            .expect("a picture");
        assert!(wide.size.width < px(768.));
        assert_eq!(wide.size.width, row.size.width, "as wide as the text");
        assert!((wide.size.height - wide.size.width * 0.075).abs() < px(0.5));
        let small = cx.debug_bounds("reply-image:/tmp/small.png").expect("a picture");
        assert_eq!(small.size, size(px(40.), px(30.)), "as large as it is");
        assert!(small.top() >= wide.bottom(), "on the next line");
        assert!(cx.debug_bounds("reply-picture:docs/gone.png").is_none(), "its link");

        // The images of the working server are not read while it is away; those on the web are.
        root.update(cx, |root, _| said(root, false, vec![]));
        redraw(&root, cx);
        assert!(cx.debug_bounds("reply-image:https://example.test/tall.png").is_some());
        assert!(cx.debug_bounds("reply-picture:/tmp/small.png").is_none());
    }

    // As gasho-web's `FolderImage`: an image in the session's folder is read as the files panel reads its files, with a
    // pulsing box as large as a small picture standing for it meanwhile.
    #[test]
    fn an_image_in_the_session_s_folder_is_read_with_file_get_and_a_box_stands_for_it_meanwhile() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![]);
            replied(root, "![図](./docs/a.png)");
            follow(root);
            let image = reply_image("docs/a.png", Some("/repo")).expect("an image");
            let read = root.detail_mut().unwrap().media.want(image).expect("not read yet");
            let source = FileSource::File(FileKey {
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "docs/a.png".into(),
            });
            assert!(root.file_reads.ask(source, Reader::Reply(read)).is_some());
        });
        redraw(&root, cx);
        let reading = cx.debug_bounds("reply-picture:./docs/a.png").expect("a box");
        assert_eq!(reading.size.height, px(96.));

        let answer = |path: &str| {
            gasho_gpui::state::HubToClient::File {
            machine: "m1".into(),
            session_id: "s1".into(),
            path: path.into(),
            file: Some(
                serde_json::from_value(serde_json::json!({
                    "path": path, "size": 1, "mtime": 0, "writable": false,
                    "image": {"mime": "image/bmp", "data": gasho_gpui::attachment::base64_encode(&super::super::tests::bmp(40, 30))}
                }))
                .unwrap(),
            ),
            error: None,
        }
        };
        root.update(cx, |root, cx| {
            root.file_answered(answer("docs/other.png"), cx);
            root.file_answered(answer("docs/a.png"), cx);
        });
        cx.run_until_parked();
        redraw(&root, cx);
        let read = cx.debug_bounds("reply-image:./docs/a.png").expect("a picture");
        assert_eq!(read.size, size(px(40.), px(30.)));
    }

    // The name has a character across its 7th byte, as long as "file://" is (4rtofl/Gasho.Epic#1347).
    #[test]
    fn an_image_with_a_japanese_name_is_a_picture() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let shot = picture(40, 30, cx);
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![("/repo/スクショ.png", shot)]);
            replied(root, "![図](スクショ.png)");
            follow(root);
        });
        redraw(&root, cx);
        let shown = cx.debug_bounds("reply-image:スクショ.png").expect("a picture");
        assert_eq!(shown.size, size(px(40.), px(30.)));
    }

    // As gasho-web's `VisualError`: a reply's gasho-ui block that cannot be drawn says why on amber (`p-3.5`), with a
    // table of what of it can be read, and 「元のブロックを見る」 (`mt-2`, a line of 11.5px) opens the block as code.
    #[test]
    fn a_gasho_ui_block_that_cannot_be_drawn_says_why_and_opens_the_block_itself() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let block = r#"{"component": "bar-chart", "title": "週", "data": [{"label": "月", "a": "x"}]}"#;
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![]);
            replied(
                root,
                &format!("まとめです。\n\n```gasho-ui\n{block}\n```\n\n以上です。"),
            );
            follow(root);
        });
        redraw(&root, cx);
        let error = cx
            .debug_bounds("visual-not-drawn")
            .expect("a block that cannot be drawn");
        let table = cx.debug_bounds("figure-table").expect("what of it can be read");
        // Its line (`border`) and `p-3.5`.
        assert_eq!(table.left() - error.left(), px(1. + 14.));
        let summary = cx.debug_bounds("visual-source").expect("「元のブロックを見る」");
        // A line of 11.5px (`leading-relaxed`), its edges laid out to the window's pixels (half of one here).
        assert!((summary.size.height - px(11.5 * 1.625)).abs() <= px(0.5));
        assert_eq!(summary.top() - table.bottom(), px(8.));
        assert_eq!(error.bottom() - summary.bottom(), px(14. + 1.));
        assert!(cx.debug_bounds("code-scroll").is_none(), "closed");

        cx.simulate_click(summary.center(), Modifiers::none());
        redraw(&root, cx);
        let code = cx.debug_bounds("code-scroll").expect("the block, open");
        assert!(code.top() > summary.bottom() + px(8.) - px(0.01));
        cx.simulate_click(summary.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(cx.debug_bounds("code-scroll").is_none(), "closed again");
    }

    // As gasho-web's `VisualFrame`: a part with no surface of its own on a tile (`p-4 sm:p-5`), its title over it
    // (`mb-4`) and the part under it; under that (`mt-1.5`), where its numbers come from and the buttons (`h-7`). 「表で見る」 opens the table (`mt-2`) and closes it; 「JSON をコピー」
    // copies the JSON its check tidied, and says so for 1.6s.
    #[test]
    fn a_gasho_ui_block_is_a_figure_whose_table_opens_and_whose_json_is_copied() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let block = r#"{"component": "bar-chart", "title": "週", "source": "集計",
            "series": [{"key": "a", "label": "A"}], "data": [{"label": "月", "a": 1}, {"label": "火", "a": 2}]}"#;
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![]);
            replied(
                root,
                &format!("まとめです。\n\n```gasho-ui\n{block}\n```\n\n以上です。"),
            );
            follow(root);
        });
        redraw(&root, cx);
        // Laid out to the window's pixels, half of one here.
        let near = |got: Pixels, want: f32| assert!((got - px(want)).abs() <= px(0.5), "{got:?}, not {want}");
        let tile = cx.debug_bounds("figure-tile").expect("a tile");
        let title = cx.debug_bounds("figure-title").expect("its title");
        assert_eq!(title.left() - tile.left(), px(20.), "`sm:p-5`");
        near(title.top() - tile.top(), 20.);
        let header = cx.debug_bounds("figure-header").expect("its heading");
        let part = cx.debug_bounds("figure-bar-chart").expect("its part");
        near(part.top() - header.bottom(), 16.);
        near(tile.bottom() - part.bottom(), 20.);
        let under = cx.debug_bounds("figure-under").expect("what is under it");
        near(under.top() - tile.bottom(), 6.);
        let source = cx.debug_bounds("figure-source").expect("where its numbers come from");
        assert_eq!(source.left() - tile.left(), px(4.), "`px-1`");
        let show = cx.debug_bounds("figure-show-table").expect("「表で見る」");
        assert_eq!(show.size.height, px(28.));
        assert!(cx.debug_bounds("figure-shown-table").is_none(), "closed");

        cx.simulate_click(show.center(), Modifiers::none());
        redraw(&root, cx);
        let shown = cx.debug_bounds("figure-shown-table").expect("the table, open");
        near(shown.top() - under.bottom(), 8.);
        assert_eq!(shown.left(), tile.left());
        cx.simulate_click(show.center(), Modifiers::none());
        redraw(&root, cx);
        assert!(cx.debug_bounds("figure-shown-table").is_none(), "closed again");

        let copy = cx.debug_bounds("figure-copy-json").expect("「JSON をコピー」");
        cx.simulate_click(copy.center(), Modifiers::none());
        cx.run_until_parked();
        let json = reply_visual::read_block(block, false).visual.expect("a figure").json;
        assert_eq!(cx.read_from_clipboard().and_then(|item| item.text()), Some(json));
        let copied = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().and_then(|detail| detail.copied.clone()))
        };
        assert!(copied(&root, cx).is_some(), "it says it copied");
        cx.executor().advance_clock(Duration::from_millis(1599));
        cx.run_until_parked();
        assert!(copied(&root, cx).is_some(), "for 1.6s");
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        assert!(copied(&root, cx).is_none(), "and no longer");
    }

    // 4rtofl/Gasho.Epic#1310: its words and its numbers as they are read, and Gasho's own under it as the screens are.
    #[test]
    fn a_figure_in_english_starts_at_the_left_over_what_is_in_arabic() {
        i18n::use_language_on_this_thread(&i18n::ARABIC);
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let mut drawn = |title: &str| {
            let block = format!(
                r#"{{"component": "bar-chart", "title": "{title}", "source": "log",
                "series": [{{"key": "a", "label": "A"}}], "data": [{{"label": "1", "a": 1}}, {{"label": "2", "a": 2}}]}}"#
            );
            root.update(cx, |root, _| {
                sending(root, true, &[], vec![]);
                replied(root, &format!("```gasho-ui\n{block}\n```"));
                follow(root);
            });
            redraw(&root, cx);
            let mut at = |name| cx.debug_bounds(name).expect(name);
            let (tile, title) = (at("figure-tile"), at("figure-title"));
            let (source, copy) = (at("figure-source"), at("figure-copy-json"));
            assert!(copy.right() < source.left(), "{copy:?} {source:?}");
            assert!(source.right() > tile.right() - px(5.), "{source:?} {tile:?}");
            (title.left() - tile.left(), tile.right() - title.right())
        };
        assert_eq!(drawn("Requests").0, px(20.));
        assert_eq!(drawn("الطلبات").1, px(20.));
    }

    #[test]
    fn the_figures_replace_their_tables_in_a_reply() {
        for (selector, fields) in [
            (
                "figure-stat-card",
                r#""stats":[{"label":"件数","value":9,"previous":6,"trend":[4,9]}]"#,
            ),
            (
                "figure-donut-chart",
                r#""data":[{"label":"A","value":3},{"label":"B","value":1}]"#,
            ),
            (
                "figure-activity-heatmap",
                r#""days":[{"date":"2026-11-12","value":1},{"date":"2026-12-12","value":8}]"#,
            ),
            (
                "figure-bar-chart",
                r#""series":[{"key":"a","label":"A"}],"data":[{"label":"1月","a":3},{"label":"2月","a":5}]"#,
            ),
            (
                "figure-funnel-chart",
                r#""stages":[{"label":"訪問","value":100},{"label":"登録","value":40}]"#,
            ),
            (
                "figure-interactive-area-chart",
                r#""ranges":{"7日":[{"date":"2026-12-01","value":3},{"date":"2026-12-02","value":5}]}"#,
            ),
            (
                "figure-earnings",
                r#""periods":[{"id":"m","label":"月","trend":[1,2],"sources":[{"id":"a","label":"A","amount":3}]}]"#,
            ),
            (
                "figure-candlestick-chart",
                r#""symbol":"X","bars":[{"time":"2026-12-01","open":1,"high":2,"low":0.5,"close":1.5},{"time":"2026-12-02","open":1.5,"high":2,"low":1,"close":1.8}]"#,
            ),
            (
                "figure-traffic-card",
                r#""channels":[{"id":"web","label":"Web"}],"ranges":[{"id":"d","label":"日","points":[{"label":"1日","values":{"web":3}},{"label":"2日","values":{"web":5}}]}]"#,
            ),
        ] {
            let component = selector.strip_prefix("figure-").unwrap();
            let mut cx = TestAppContext::single();
            let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
            cx.simulate_resize(size(px(1400.), px(900.)));
            root.update(cx, |root, _| {
                sending(root, true, &[], vec![]);
                let code = format!(r#"{{"component":"{component}","title":"見本",{fields}}}"#);
                replied(root, &format!("```gasho-ui\n{code}\n```"));
                follow(root);
            });
            redraw(&root, cx);
            let part = cx.debug_bounds(selector).expect(component);
            assert!(part.size.height > px(0.));
            assert!(cx.debug_bounds("figure-table").is_none());
            let show = cx.debug_bounds("figure-show-table").expect("表で見る");
            cx.simulate_click(show.center(), Modifiers::none());
            redraw(&root, cx);
            assert!(cx.debug_bounds("figure-shown-table").is_some(), "{component}");
        }
    }

    // 4rtofl/Gasho.Epic#1073: a candlestick chart names the company and the exchange its block writes, and no others
    // (gasho-web's `{name && …}` and `{exchange && …}`): not egpui's 「NVIDIA Corporation」 and 「NASDAQ」.
    #[test]
    fn a_candlestick_chart_names_only_the_company_and_the_exchange_its_block_writes() {
        let bars = r#""bars":[{"time":"2026-12-01","open":1,"high":2,"low":0.5,"close":1.5},{"time":"2026-12-02","open":1.5,"high":2,"low":1,"close":1.8}]"#;
        for (names, shown) in [
            ("", [].as_slice()),
            (r#""name":"見本商事","exchange":"TSE","#, ["見本商事", "TSE"].as_slice()),
        ] {
            let written = std::sync::Arc::new(Written::default());
            let mut cx = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
            let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
            cx.simulate_resize(size(px(1400.), px(900.)));
            root.update(cx, |root, _| {
                sending(root, true, &[], vec![]);
                let code = format!(r#"{{"component":"candlestick-chart","symbol":"XMPL",{names}{bars}}}"#);
                replied(root, &format!("```gasho-ui\n{code}\n```"));
                follow(root);
            });
            redraw(&root, cx);
            assert!(
                cx.debug_bounds("figure-candlestick-chart").is_some(),
                "the chart is drawn"
            );
            let lines = written.lines();
            assert!(lines.iter().any(|(line, _)| line == "XMPL"), "the symbol: {lines:?}");
            for name in shown {
                assert!(lines.iter().any(|(line, _)| line == name), "{name}: {lines:?}");
            }
            for name in ["NVIDIA Corporation", "NASDAQ"] {
                assert!(!lines.iter().any(|(line, _)| line.contains(name)), "{name}: {lines:?}");
            }
        }
    }

    // 4rtofl/Gasho.Epic#1055: the rows of the conversation have the message box's edges, 768px in the middle of a wide
    // window and the same space on either side in one narrower than that.
    #[test]
    fn the_rows_have_the_edges_of_the_message_box() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.loaded = true;
            transcript.entries = vec![TranscriptEntry {
                uuid: "u".into(),
                role: TranscriptRole::User,
                blocks: [TranscriptBlock::Text {
                    text: "はい".into(),
                    cards: Vec::new(),
                }]
                .into(),
                ..TranscriptEntry::default()
            }];
            transcript.revision += 1;
        });
        for (width, wide) in [(1400., true), (600., false)] {
            cx.simulate_resize(size(px(width), px(900.)));
            redraw(&root, cx);
            let row = cx.debug_bounds("user-row").expect("the row is drawn");
            let input = cx.debug_bounds("composer-column").expect("the message box");
            assert_eq!((row.left(), row.right()), (input.left(), input.right()), "{width}");
            if wide {
                assert_eq!(row.size.width, px(COLUMN));
            } else {
                assert!(row.size.width < px(COLUMN), "{row:?}");
            }
        }
    }

    // In Gasho Canary (reply-data-table), a `data-table` is a table of its own, with no 「表で見る」; Gasho draws none.
    #[test]
    fn a_data_table_is_a_table_of_its_own_in_gasho_canary_only() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, _| {
            sending(root, true, &[], vec![]);
            let code = r#"{"component":"data-table","title":"見本","columns":[{"key":"a","label":"A","type":"text"},
                {"key":"n","label":"N","type":"number"},{"key":"d","label":"D","type":"delta"},
                {"key":"s","label":"S","type":"sparkline"}],"rows":[{"a":"x","n":3,"d":1.5,"s":[1,2]},{"a":"y"}]}"#;
            replied(root, &format!("```gasho-ui\n{code}\n```"));
            follow(root);
        });
        redraw(&root, cx);
        if cfg!(feature = "canary") {
            let part = cx.debug_bounds("figure-data-table").expect("the table");
            assert!(part.size.height > px(0.));
            assert!(cx.debug_bounds("figure-table").is_none());
            assert!(cx.debug_bounds("figure-show-table").is_none(), "no 「表で見る」");
        } else {
            assert!(cx.debug_bounds("figure-data-table").is_none());
        }
    }

    // As gasho-web's `max-w-[85%]`: a bubble as wide as what it says, and no wider than 85% of the column, where a long
    // message wraps.
    #[test]
    fn a_bubble_of_the_person_is_as_wide_as_its_text_up_to_85_percent_of_the_column() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        let width = |text: &str, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
                transcript.loaded = true;
                transcript.entries = vec![TranscriptEntry {
                    uuid: "u".into(),
                    role: TranscriptRole::User,
                    blocks: [TranscriptBlock::Text {
                        text: text.into(),
                        cards: Vec::new(),
                    }]
                    .into(),
                    ..TranscriptEntry::default()
                }];
                transcript.revision += 1;
                drop(transcript);
                root.redraw_conversation(cx);
            });
            cx.run_until_parked();
            let column = cx.debug_bounds("user-row").expect("the row is drawn");
            let bubble = cx.debug_bounds("user-bubble").expect("the bubble is drawn");
            (bubble.size.width, column.size.width)
        };
        let (long, column) = width(&"前置きも後書きも付けないでください。".repeat(8), cx);
        // 85% of 768px is laid out to the whole pixel.
        assert!(
            (long - column * 0.85).abs() < px(0.5),
            "a long message wraps in 85% of the column: {long:?} of {column:?}"
        );
        let (short, column) = width("はい", cx);
        assert!(short < column * 0.85, "a short one is as wide as it says: {short:?}");
    }

    #[test]
    fn the_spinner_of_the_older_conversation_moves_over_the_conversation_and_not_in_it() {
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        assert_eq!(laid_out(&root, cx), 0);

        root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            detail.transcript_mut().loaded = true;
            detail.transcript_mut().start = 50;
            detail.set_awaited(Page::Older);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(laid_out(&root, cx), 1, "the spinner is laid out for the layer to draw");

        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").set_idle();
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(laid_out(&root, cx), 0, "read, the conversation has nothing moving");
    }

    #[test]
    fn the_line_of_the_tools_folded_is_as_tall_as_gasho_web_s_and_its_errors_end_it_open_or_shut() {
        let entry = |role, blocks: Vec<TranscriptBlock>| TranscriptEntry {
            uuid: String::new(),
            ts: None,
            role,
            blocks: blocks.into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
        };
        let call = |id: &str| TranscriptBlock::ToolUse {
            id: Some(id.into()),
            name: "Read".into(),
            input: "{}".into(),
            summary: Some("sample.md".into()),
            sent: None,
        };
        let result = |id: &str, is_error| TranscriptBlock::ToolResult {
            tool_use_id: Some(id.into()),
            content: "out".into(),
            is_error,
        };
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.loaded = true;
            transcript.entries = vec![
                entry(TranscriptRole::Assistant, vec![call("t1"), call("t2")]),
                entry(TranscriptRole::User, vec![result("t1", false), result("t2", true)]),
            ];
            transcript.revision += 1;
            cx.notify();
        });
        let line = |cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| root.redraw_conversation(cx));
            cx.run_until_parked();
            ["tools-line", "tools-count", "tools-errors"].map(|name| cx.debug_bounds(name).expect(name))
        };
        // `px-2.5`, the chevron and the wrench (`size-3.5`) and the `gap-2` after each.
        let count_left = 10. + 14. + 8. + 14. + 8.;
        let [shut, count, errors] = line(cx);
        // `py-1.5` around a line of `text-xs`, 16px.
        assert_eq!(shut.size.height, px(6. + 16. + 6.));
        assert_eq!(count.left() - shut.left(), px(count_left), "shut");
        assert_eq!(shut.right() - errors.right(), px(10.), "shut");

        root.update(cx, |root, cx| root.toggle_fold("tools-0-0", cx));
        let [open, count, errors] = line(cx);
        assert_eq!(count.left() - open.left(), px(count_left), "open");
        assert_eq!(open.right() - errors.right(), px(10.), "open");
    }

    // 4rtofl/Gasho.Epic#1239 (2-17, 8-13): gasho-web's `border-border/60` and `bg-border/60` are 60% of a theme's
    // `--border`. What a shell command printed keeps its own line (`border-white/[0.06]`).
    #[test]
    fn the_thin_lines_of_the_conversation_are_60_percent_of_the_theme_s_border() {
        const THEME_60: u32 = 0x33669999;
        super::super::theme::set(&[("border".to_owned(), "#336699".to_owned())].into());
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        cx.simulate_resize(size(px(1400.), px(900.)));
        let mut shown = |entries: serde_json::Value, open: Option<&str>| {
            root.update(cx, |root, cx| {
                let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
                transcript.loaded = true;
                transcript.entries = serde_json::from_value(entries).expect("the entries");
                transcript.revision += 1;
                if let Some(key) = open {
                    drop(transcript);
                    root.toggle_fold(key, cx);
                }
            });
            redraw(&root, cx);
            let across: Vec<_> = (painted_lines(cx).into_iter())
                .filter(|(line, _)| line.size.height == px(1.))
                .collect();
            (across, painted_boxes(cx))
        };

        // The tools folded, open: the box and the line over its calls.
        let call = |id: &str| serde_json::json!({"type": "tool_use", "id": id, "name": "Read", "input": "{}", "summary": "a.md"});
        let result = |id: &str| serde_json::json!({"type": "tool_result", "toolUseId": id, "content": "out"});
        let (lines, boxes) = shown(
            serde_json::json!([
                {"uuid": "a", "role": "assistant", "blocks": [call("t1"), call("t2")]},
                {"uuid": "r", "role": "user", "blocks": [result("t1"), result("t2")]}
            ]),
            Some("tools-0-0"),
        );
        let fold = boxes.iter().find(|b| b.sides == [true; 4] && b.border == THEME_60);
        let fold = fold.unwrap_or_else(|| panic!("the fold: {boxes:?}")).bounds;
        let mut lines = lines.iter().filter(|(line, _)| fold.contains(&line.center()));
        assert!(lines.any(|(_, color)| *color == THEME_60), "over its calls");

        // A table's rows: a line under each cell.
        let (lines, _) = shown(
            serde_json::json!([
                {"uuid": "q", "role": "user", "blocks": [{"type": "text", "text": "表で"}]},
                {"uuid": "t", "role": "assistant", "blocks": [
                    {"type": "text", "text": "| 名前 | 数 |\n| --- | --- |\n| a | 1 |\n| b | 2 |"}
                ]}
            ]),
            None,
        );
        let cells: Vec<_> = lines.iter().filter(|(_, color)| *color == THEME_60).collect();
        let beside = |a: &gpui::Bounds<Pixels>, b: &gpui::Bounds<Pixels>| a.top() == b.top() && a.right() == b.left();
        assert!(
            cells.iter().any(|(a, _)| cells.iter().any(|(b, _)| beside(a, b))),
            "under a row: {lines:?}"
        );

        // The line where the conversation was summed up, on both sides of its words.
        let (lines, _) = shown(
            serde_json::json!([
                {"uuid": "s", "role": "user", "compaction": "summary", "blocks": [{"type": "text", "text": "ここまで"}]}
            ]),
            None,
        );
        let sides = lines.iter().filter(|(_, color)| *color == THEME_60).count();
        assert_eq!(sides, 2, "{lines:?}");

        let (lines, _) = shown(
            serde_json::json!([
                {"uuid": "c", "role": "user", "blocks": [{"type": "text", "text": "<bash-input>ls</bash-input>"}]},
                {"uuid": "o", "role": "user", "blocks": [
                    {"type": "text", "text": "<bash-stdout>a.md</bash-stdout><bash-stderr></bash-stderr>"}
                ]}
            ]),
            None,
        );
        let of = |wanted: u32| lines.iter().filter(|(_, color)| *color == wanted).count();
        assert!(
            of(0xffffff0f) > 0 && of(THEME_60) == 0,
            "over what it printed: {lines:?}"
        );
    }

    // 4rtofl/Gasho.Epic#1239 (V2), as the browser's `line-clamp-2` of an item in gasho-web's `ScrollProgressNav`. The
    // line breaks of a message are spaces there.
    #[test]
    fn a_message_of_the_list_of_those_sent_past_two_lines_is_cut_with_an_ellipsis() {
        const SHORT: &str = "直して";
        let long = "ログインの画面を直し、試験を足してください。".repeat(12);
        let written = std::sync::Arc::new(Written::default());
        let mut cx = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            sending(root, true, &[], vec![]);
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            let said = |i: usize| serde_json::json!({"uuid": format!("a{i}"), "role": "assistant", "blocks": [{"type": "text", "text": format!("{i} 行目")}]});
            let sent = |id: &str, text: &str| serde_json::json!({"uuid": id, "role": "user", "blocks": [{"type": "text", "text": text}]});
            let entries: Vec<_> = [sent("u0", &long), sent("u1", SHORT)]
                .into_iter()
                .chain((0..100).map(said))
                .collect();
            transcript.entries = serde_json::from_value(entries.into()).expect("the entries");
            transcript.revision += 1;
            cx.notify();
        });
        cx.run_until_parked();
        // Read at its end, the messages sent are above, and the pill is there.
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").scroll_to_bottom();
            root.redraw_conversation(cx);
        });
        cx.run_until_parked();
        // The pill says the last message sent, the short one.
        written.clear();
        root.update_in(cx, |root, window, cx| root.toggle_sent_prompts(window, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("sent-prompt-1").is_some(), "both are listed");
        assert!(written.cut(&long));
        assert!(!written.cut(SHORT), "it fits");
    }

    // As Radix's menu takes the focus from the field that had it.
    #[test]
    fn the_list_of_the_messages_sent_opened_from_its_pill_takes_the_keys_from_the_message_box() {
        let entry = |role, text: &str| TranscriptEntry {
            uuid: String::new(),
            ts: None,
            role,
            blocks: vec![TranscriptBlock::Text {
                text: text.into(),
                cards: Vec::new(),
            }]
            .into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
        };
        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            // A session gasho-daemon runs: the message box is drawn under the conversation.
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(serde_json::json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
                }))
                .expect("a machine"),
            ]
            .into();
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.loaded = true;
            transcript.entries = std::iter::once(entry(TranscriptRole::User, "直して"))
                .chain((0..100).map(|i| entry(TranscriptRole::Assistant, &format!("{i} 行目"))))
                .collect();
            transcript.revision += 1;
            cx.notify();
        });
        cx.run_until_parked();
        // Read at its end, the message sent is above: the pill says it.
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").scroll_to_bottom();
            root.redraw_conversation(cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
        root.update_in(cx, |root, window, cx| root.toggle_sent_prompts(window, cx));
        cx.run_until_parked();
        let state = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                (
                    root.popover,
                    root.detail_ref().expect("the session is open").sent_highlight,
                    root.message_box(cx).read(cx).text().to_owned(),
                )
            })
        };
        assert_eq!(state(cx), (Some(Popover::SentPrompts), None, String::new()));

        // The pointer on a message, a key that is none of the list's leaves it highlighted, as Radix's item keeps it
        // until the pointer leaves (gpui's `on_hover` let it go from a key's press).
        let sent = cx
            .debug_bounds("sent-prompt-0")
            .expect("the latest message sent is listed first");
        cx.simulate_mouse_move(sent.center(), None, gpui::Modifiers::none());
        assert_eq!(state(cx).1, Some(0));
        cx.simulate_keystrokes("left");
        cx.run_until_parked();
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert_eq!(
            state(cx),
            (Some(Popover::SentPrompts), Some(0), String::new()),
            "a key leaves it"
        );

        cx.simulate_keystrokes("down");
        assert_eq!(state(cx), (Some(Popover::SentPrompts), Some(0), String::new()));
        cx.simulate_keystrokes("enter");
        let (popover, _, written) = state(cx);
        assert_eq!((popover, written), (None, String::new()), "picked, and nothing written");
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
            {"uuid": "interrupted", "role": "user", "interrupted": true, "blocks": [
                {"type": "text", "text": "[Request interrupted by user]"}
            ]},
            {"uuid": "result", "role": "user", "blocks": [{"type": "tool_result", "content": "結果"}]},
            {"uuid": "shell", "role": "user", "blocks": [
                {"type": "text", "text": "<bash-input>pwd</bash-input>"}
            ]},
            {"uuid": "last", "role": "user", "blocks": [{"type": "text", "text": "最後の指示"}]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        let sent = sent_prompts(&items, &rows_of(&items, &entries, Layout::default()), &entries);
        assert_eq!(
            sent.iter()
                .rev()
                .map(|item| (item.row, item.label.as_ref()))
                .collect::<Vec<_>>(),
            [(7, "最後の指示"), (1, "最初の指示 二行目 notes.txt 画像")]
        );
    }

    // gasho-web's `replySegments` and `TurnRows`: a message on its row, what came after it in its turn's card; a shell
    // command and a compaction on rows of their own. A message with nothing after it has a card only while the session
    // works on it. The messages sent are found by their rows among the cards.
    #[test]
    fn in_cards_a_turn_is_a_row_after_its_message_and_the_messages_sent_keep_their_rows() {
        let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
            {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": "前のページの答え"}]},
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "質問"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "答え"}]},
            {"uuid": "s1", "role": "user", "blocks": [{"type": "text", "text": "<bash-input>pwd</bash-input>"}]},
            {"uuid": "u2", "role": "user", "blocks": [{"type": "text", "text": "次"}]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        assert_eq!(items.len(), 5);
        let layout = |at_work| Layout { cards: true, at_work };
        let card = |prompt, items, latest| Row::Card { prompt, items, latest };
        let done = rows_of(&items, &entries, layout(false));
        assert_eq!(
            done,
            [
                card(None, 0..1, false),
                Row::Item(1),
                card(Some(1), 2..3, false),
                Row::Item(3),
                Row::Item(4),
            ]
        );
        let working = rows_of(&items, &entries, layout(true));
        assert_eq!(working.last(), Some(&card(Some(4), 5..5, true)));
        assert_eq!(
            rows_of(&items, &entries, Layout::default()),
            (0..5).map(Row::Item).collect::<Vec<_>>()
        );
        let sent: Vec<_> = sent_prompts(&items, &done, &entries)
            .iter()
            .map(|sent| (sent.row, sent.label.to_string()))
            .collect();
        // The loading row is the first child of the scroll box.
        assert_eq!(sent, [(2, "質問".to_owned()), (5, "次".to_owned())]);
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
    fn a_tool_call_s_fold_shows_its_input_laid_out_and_its_result_counted_as_javascript_does() {
        let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t1", "name": "Read", "input": "{\"path\":\"/repo/README.md\",\"a\":[1,2]}"},
                {"type": "tool_use", "id": "t2", "name": "Bash", "input": "{\"command\":\"ls\"}"},
                {"type": "tool_use", "id": "t3", "name": "Bash", "input": "{\"command\":\"true\"}", "summary": "true"},
                {"type": "tool_use", "id": "t4", "name": "Bash", "input": "{\"command\":\"cut"}
            ]},
            {"uuid": "u1", "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": "t1", "content": "# README😀"},
                {"type": "tool_result", "toolUseId": "t2", "content": "x".repeat(1234)},
                {"type": "tool_result", "toolUseId": "t3", "content": "", "isError": true}
            ]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        let [Item::ToolRun { calls, .. }] = items.as_slice() else {
            panic!("expected one run of calls: {items:?}");
        };
        let parts = |i: usize| {
            CallShown::of(&calls[i], &entries, false)
                .parts()
                .map(|p| (p.label, p.text.into_owned(), p.error))
        };

        // Its keys in their order, two spaces deep (`JSON.stringify(…, null, 2)`); a result's length in UTF-16 units.
        assert_eq!(
            parts(0),
            [
                (
                    "入力".into(),
                    "{\n  \"path\": \"/repo/README.md\",\n  \"a\": [\n    1,\n    2\n  ]\n}".into(),
                    false
                ),
                ("結果（10 文字）".into(), "# README😀".into(), false),
            ]
        );
        assert_eq!(parts(1)[1].0, "結果（1,234 文字）");
        assert_eq!(calls_label(1234), "ツール 1234 回");
        assert_eq!(parts(2)[1], ("エラー（0 文字）".into(), "（出力なし）".into(), true));
        // An input cut short is shown as it is, and a call without its result says so.
        assert_eq!(
            parts(3),
            [
                ("入力".into(), "{\"command\":\"cut".into(), false),
                ("結果".into(), "（まだありません）".into(), false),
            ]
        );
        // The result is shown from its entry, not copied.
        let shown = CallShown::of(&calls[0], &entries, false);
        let TranscriptBlock::ToolResult { content, .. } = &entries[1].blocks[0] else {
            unreachable!();
        };
        assert!(std::ptr::eq(shown.result.unwrap().0, content.as_str()));
    }

    // 4rtofl/Gasho.Epic#1751, 完了の条件 5: in the conversation shown whole too.
    #[test]
    fn a_plan_s_fold_says_that_it_was_put_forward_and_not_its_input() {
        let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t0", "name": "Bash", "input": "{\"command\":\"ls\"}"},
                {"type": "tool_use", "id": "t1", "name": "ExitPlanMode", "input": "{\"plan\":\"# 計画\"}"}
            ]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        let [Item::ToolRun { calls, .. }] = items.as_slice() else {
            panic!("expected one run of calls: {items:?}");
        };
        for skills in [true, false] {
            let shown = CallShown::of(&calls[1], &entries, skills);
            assert_eq!((&*shown.name, &*shown.summary), ("計画を出した", ""));
        }
    }

    // gasho-web's `callParts` and `skillLine`, on the pages.
    #[test]
    fn a_skill_s_fold_shows_its_arguments_and_that_it_began_on_the_pages() {
        let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t1", "name": "Skill", "input": "{\"skill\":\"pdf\",\"args\":\"a.pdf\"}"},
                {"type": "tool_use", "id": "t2", "name": "Skill", "input": "{\"skill\":\"pdf\"}"},
                {"type": "tool_use", "id": "t3", "name": "Bash", "input": "{\"command\":\"ls\"}"}
            ]},
            {"uuid": "u1", "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": "t1", "content": "Launching skill: pdf"},
                {"type": "tool_result", "toolUseId": "t2", "content": "ありません", "isError": true}
            ]}
        ]))
        .unwrap();
        let items = transcript_group::group(&entries);
        let [Item::ToolRun { calls, .. }] = items.as_slice() else {
            panic!("expected one run of calls: {items:?}");
        };
        let shown = |i: usize, skills| {
            let shown = CallShown::of(&calls[i], &entries, skills);
            let parts = shown.parts().map(|p| (p.label, p.text.into_owned()));
            (shown.summary.into_owned(), parts)
        };
        let part = |label: &str, text: &str| (label.to_owned(), text.to_owned());
        assert_eq!(
            shown(0, true),
            (
                "pdf a.pdf".into(),
                [part("引数", "a.pdf"), part("結果", "pdf を始めました")]
            )
        );
        assert_eq!(
            shown(1, true),
            (
                "pdf".into(),
                [part("引数", "（なし）"), part("エラー（5 文字）", "ありません")]
            )
        );
        assert_eq!(shown(2, true), shown(2, false), "no skill");
        assert_eq!(shown(0, false).1[0].0, "入力", "in the conversation");
    }

    #[test]
    fn a_call_says_what_it_worked_on_from_its_input_when_the_working_server_did_not() {
        assert_eq!(tool_summary(r#"{"description":"d","command":"ls"}"#), "ls");
        assert_eq!(tool_summary(r#"{"command":null,"file_path":"/a"}"#), "/a");
        assert_eq!(tool_summary(r#"{"prompt":"p","query":"q","url":"u"}"#), "u");
        assert_eq!(tool_summary(r#"{"command":"a\"b"}"#), "a\"b");
        // Not text, nothing of these, or not JSON: the input as it is.
        assert_eq!(tool_summary(r#"{"command":3}"#), r#"{"command":3}"#);
        assert_eq!(tool_summary(r#"{"other":"x"}"#), r#"{"other":"x"}"#);
        assert_eq!(tool_summary(r#"{"command":"cut"#), r#"{"command":"cut"#);
        assert_eq!(tool_summary("[1]"), "[1]");
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;

    #[test]
    fn only_a_turn_that_stayed_mounted_remembers_being_at_work() {
        let cache = TranscriptCache::default();
        let frame = || {
            cache.sweep(true);
            cache.hold();
        };
        let page = VisualScope::Page(2);
        frame();
        assert_eq!(cache.visual_turn(page, false), VisualTurn::Past);
        frame();
        assert_eq!(cache.visual_turn(page, true), VisualTurn::Streaming);
        cache.sweep(true);
        cache.sweep(true);
        frame();
        assert_eq!(cache.visual_turn(page, false), VisualTurn::Seen);
        frame();
        assert_eq!(cache.visual_turn(VisualScope::Page(1), false), VisualTurn::Past);
        frame();
        assert_eq!(cache.visual_turn(page, false), VisualTurn::Past);
        let card = VisualScope::Card(10);
        assert_eq!(cache.visual_turn(card, true), VisualTurn::Streaming);
        frame();
        assert_eq!(cache.visual_turn(card, false), VisualTurn::Seen);
        assert_eq!(cache.visual_turn(VisualScope::Card(12), false), VisualTurn::Past);
        assert_eq!(cache.visual_turn(VisualScope::Rows, false), VisualTurn::Past);
        cache.sweep(false);
        frame();
        assert_eq!(cache.visual_turn(card, false), VisualTurn::Past);
    }

    fn said(uuid: &str, role: TranscriptRole, text: &str) -> TranscriptEntry {
        TranscriptEntry {
            uuid: uuid.into(),
            ts: None,
            role,
            blocks: vec![TranscriptBlock::Text {
                text: text.into(),
                cards: Vec::new(),
            }]
            .into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
        }
    }

    fn text_of(entry: &TranscriptEntry) -> &str {
        match &entry.blocks[0] {
            TranscriptBlock::Text { text, .. } => text,
            _ => panic!("expected a text block"),
        }
    }

    fn sent(rows: &Rows) -> Vec<(usize, &str)> {
        rows.sent.iter().map(|s| (s.row, s.label.as_ref())).collect()
    }

    #[test]
    fn a_reply_s_gasho_ui_block_is_read_once_while_it_is_drawn() {
        let cache = TranscriptCache::default();
        let block = r#"{"component": "donut-chart", "title": "内訳", "data": [{"label": "a", "value": 1}]}"#;
        let read = cache.visual(block, false);
        assert_eq!(read.visual.as_ref().unwrap().title.as_deref(), Some("内訳"));
        assert!(Rc::ptr_eq(&read, &cache.visual(block, false)));
        // A block not JSON, a component a reply cannot use: not drawn, and why.
        let cut = cache.visual(r#"{"component": "donut-chart", "data": ["#, false);
        assert!(!cut.check.ok && cut.visual.is_none());
        assert_eq!(cut.named, Some("Donut Chart"));
        let other = cache.visual(r#"{"component": "live-line-chart", "points": []}"#, false);
        assert_eq!(other.check.component.as_deref(), Some("live-line-chart"));
        assert_eq!(other.named, None);

        // A `data-table` only with the trial feature reply-data-table: read again when it is turned on.
        let table = r#"{"component": "data-table", "columns": [{"key": "a", "label": "A", "type": "text"}], "rows": [{"a": "x"}]}"#;
        assert!(!cache.visual(table, false).check.ok);
        assert_eq!(
            cache.visual(table, true).visual.as_ref().unwrap().component,
            "data-table"
        );
        assert!(cache.visual(block, true).check.ok);

        // Forgotten once not drawn.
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
        assert_eq!(*grown, *markdown::parse("途中まで**書いた**", Html::Skip));
        assert_ne!(*grown, *first);

        // Texts are told apart by themselves, not by their entry's uuid (some have none), and the user's text is parsed
        // apart from the same text of Claude's, whose HTML is left out.
        let html = "前 <b>太字</b>";
        assert_ne!(*cache.markdown("一つめ"), *cache.markdown("二つめ"));
        assert_eq!(*cache.markdown(html), *markdown::parse(html, Html::Skip));
        assert_eq!(*cache.user_markdown(html), *markdown::parse(html, Html::Text));
        assert_ne!(*cache.markdown(html), *cache.user_markdown(html));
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
        let rows = cache.rows(&t, Layout::default());
        assert_eq!(rows.items, transcript_group::group(&t.entries));
        assert_eq!(sent(&rows), [(1, "最初")]);
        assert!(Rc::ptr_eq(&rows, &cache.rows(&t, Layout::default())));

        // Entries seen already add nothing: the rows stay.
        t.apply_append("m1", "s1", vec![said("a1", TranscriptRole::Assistant, "答え")]);
        assert!(Rc::ptr_eq(&rows, &cache.rows(&t, Layout::default())));

        t.apply_append("m1", "s1", vec![said("u2", TranscriptRole::User, "次")]);
        let added = cache.rows(&t, Layout::default());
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
        let older = cache.rows(&t, Layout::default());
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
        assert_eq!(
            sent(&cache.rows(&t, Layout::default())),
            [(1, "前"), (2, "最初"), (4, "次の指示")]
        );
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

    use super::super::media::Images;
    use super::super::{
        Screen,
        tests::{bmp, root_for_test},
    };
    use super::*;

    const IMAGE: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
    const NOTES: &str = "/home/me/gasho/attachments/s1/20261210T123456-2-notes.txt";

    fn shown(files: Files, entry: Option<&ImageState>) -> &'static str {
        match attachment_shown("shot.png", entry, files) {
            AttachmentShown::Chip => "chip",
            AttachmentShown::Reading => "reading",
            AttachmentShown::Picture(_) => "picture",
        }
    }

    #[test]
    fn an_image_is_a_picture_where_thumbnails_are_shown_and_its_chip_when_it_cannot_be_read() {
        gpui_platform::headless().run(|cx| {
            let image = Image::from_bytes(ImageFormat::Bmp, bmp(4, 3))
                .to_image_data(cx.svg_renderer())
                .unwrap();
            let loaded = Media::Done(Outcome::Loaded(image));
            let on = Files {
                online: true,
                thumbnails: true,
                at_work: false,
                narrow: false,
                wide: false,
                pictures: false,
                window_height: Pixels::ZERO,
                in_card: false,
                skills: false,
                data_table: false,
                github_refs: false,
                visual_turn: VisualTurn::Past,
                turning: false,
            };
            let off = Files {
                thumbnails: false,
                ..on
            };
            let away = Files { online: false, ..on };

            // Where thumbnails are not shown (the settings' sample), its chip, even once it was read for the viewer.
            assert_eq!(shown(off, Some(&loaded)), "chip");
            assert_eq!(shown(off, None), "chip");
            // Where they are, a picture once read, and its box while it is read.
            assert_eq!(shown(on, Some(&loaded)), "picture");
            let mut images = Images::of("m1", "s1");
            assert!(images.want_opened(IMAGE).is_some());
            assert_eq!(shown(on, images.get(IMAGE)), "reading");
            assert_eq!(shown(on, None), "reading");
            // While the working server is away, its chip, as gasho-web: the chip opens what was read.
            assert_eq!(shown(away, Some(&loaded)), "chip");
            assert_eq!(shown(away, None), "chip");
            // Not read, or not in a form shown: its chip.
            let failed = Media::Done(Outcome::Failed);
            assert_eq!(shown(on, Some(&failed)), "chip");
            let unsupported = Media::Done(Outcome::Unsupported("image/x-icon".into()));
            assert_eq!(shown(on, Some(&unsupported)), "chip");
            // A file that is not an image is its chip whatever is known of its path.
            assert!(matches!(
                attachment_shown("notes.txt", Some(&loaded), on),
                AttachmentShown::Chip
            ));
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_images_sent_are_read_only_while_the_server_is_connected() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let set = |root: &mut Root, connected: bool| {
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
                    let detail = live.detail.as_mut().unwrap();
                    detail.media = Images::of("m1", "s1");
                    detail.transcript_mut().entries = serde_json::from_value(serde_json::json!([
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
                    let asked = root.detail_ref().unwrap().media.asked();
                    asked.into_iter().map(str::to_owned).collect::<Vec<_>>()
                };

                set(root, true);
                root.fetch_media(cx);
                assert_eq!(asked(root), [IMAGE]);

                set(root, false);
                root.fetch_media(cx);
                assert!(asked(root).is_empty(), "nothing is asked of a server away");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_click_on_a_picture_sent_opens_that_image_by_its_path_and_name() {
        const DIAGRAM: &str = "/home/me/gasho/attachments/s1/20261210T123456-3-diagram.png";
        gpui_platform::headless().run(|cx| {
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
                    at_work: false,
                    narrow: false,
                    wide: false,
                    pictures: false,
                    window_height: Pixels::ZERO,
                    in_card: false,
                    skills: false,
                    data_table: false,
                    github_refs: false,
                    visual_turn: VisualTurn::Past,
                    turning: false,
                };
                let image = Image::from_bytes(ImageFormat::Bmp, bmp(4, 3))
                    .to_image_data(cx.svg_renderer())
                    .unwrap();
                live.detail.as_mut().unwrap().media.put(IMAGE, Outcome::Loaded(image));

                let text = format!("見て\n@{IMAGE}\n@{DIAGRAM}");
                let parts = message_parts(&text);
                let [_, MessagePart::Files(sent)] = parts.as_slice() else {
                    panic!("expected the text and then the files: {parts:?}");
                };
                let [shot, diagram] = [&sent[0], &sent[1]];
                let media = |root: &Root, path: &str| match root.detail_ref().unwrap().media.get(path) {
                    Some(Media::Done(Outcome::Loaded(_))) => "loaded",
                    Some(Media::Reading(_)) => "loading",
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
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod view_tests;
