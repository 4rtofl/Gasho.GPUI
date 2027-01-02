// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The session screen (4rtofl/Gasho.Epic#312, #402), as gasho-web's
//! `components/session-pages.tsx` lays it out: the conversation of Claude Code, Codex and Antigravity alike, a turn at a
//! time (4rtofl/Gasho.Epic#1090). A page is one instruction of the person's and the agent's last answer to it; what came
//! between is folded, counted. A row of ticks over the message box flips through the turns (the newest on the right),
//! and a list looks one up. While the window is narrow, a thin bar of the turns' states stands for the ticks, and ‹ ›
//! and the list stay. The skills used in a turn show as tags of their names on its page, as gasho-web's
//! `components/skill-tags.tsx` shows them (4rtofl/Gasho.Epic#322, #405).

use crate::ui::theme::{AMBER_400, Shade, alpha, overlay, rgb, shadow};
use crate::ui::touch::ScrollsDown as _;
use gasho_gpui::automation::{Automation, AutomationRun, event_text, month_day_time};
use gasho_gpui::i18n;
use gasho_gpui::motion::{Spring, SpringRun, Tween};
use gasho_gpui::reply_turns;
use gasho_gpui::senju;
use gasho_gpui::session_ui_state::{page_placeholder, queued_next};
use gasho_gpui::state::{
    CODEX, MachineHookEvent, MachineInfo, PermissionDecision, PermissionRequestInfo, SessionProfile, SessionStatus,
    SkillInfo, TitleState, TranscriptBlock, TranscriptEntry, TranscriptRole, TranscriptTurn, TurnTitle,
};
use gasho_gpui::store::conversation::Page;
use gasho_gpui::transcript_group::is_shell_input;
use gasho_gpui::turns::{self, PageParts, SkillBy, SkillUse, TurnState};
use gasho_gpui::usage::{iso_time, now_ms, parse_iso};
use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, App, Bounds, Context, Div, ElementId, Entity, FontWeight,
    HoverListenerMode, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    ScrollEvent, ScrollHandle, SharedString, Stateful, StyleRefinement, TouchPhase, Window, anchored, deferred, div,
    point, prelude::*, px, rgba,
};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use web_time::Instant;

use super::anim::{self, Course, GroupHoverExt, HoverColorsExt, Slots, Timing};
use super::clock::Clock;
use super::composer::{CHAT_PLACEHOLDER, PROMPT_PLACEHOLDER, PermissionCard, permission_card};
use super::conversation_pick::Kind;
use super::detail::{self, COLUMN, chat_px, column};
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::markdown_view::{self, Look};
use super::reactions;
use super::reading;
use super::reply_card::{self, CardsOf};
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{Stop, act};
use super::theme::*;
use super::trial::{self, ConversationEnds};
use super::{Detail, INPUT, Live, PAGE_QUERY, Pending, PendingState, Root, Route, Screen};
use reply_end::{Covered, ReplyEnd};

/// The most entries read at once to reach a page far back, as gasho-web reads them.
const MAX_PAGE: u64 = 500;

/// Esc this soon after it moved to the latest page stops nothing: the person pressed it to move (gasho-web's
/// `MOVED_MS`).
const MOVED: Duration = Duration::from_millis(500);

/// How far a swipe goes sideways to flip a page (gasho-web's `SWIPE_PX`, a finger's on a phone), more than twice as far
/// as it goes up or down.
const SWIPE_PX: f32 = 60.;
/// The trackpad's scrolls this close one after the other are one swipe unless a new gesture explicitly starts
/// (`TouchPhase::Started`): X11 and web only send `Moved`, and touch momentum goes on with the swipe after `Ended`.
const SWIPE_GAP: Duration = Duration::from_millis(200);

/// What the trackpad has scrolled over the page in a swipe: a page flipped, the rest of it flips no more.
#[derive(Clone, Copy, Debug)]
struct Swipe {
    x: f32,
    y: f32,
    last: Instant,
    flipped: bool,
    /// Between `TouchPhase::Started` and `Ended`/`Cancelled`: pausing without lifting fingers stays in the same swipe.
    active: bool,
}

/// Where the pages of the open conversation are.
#[derive(Default)]
pub(super) struct Paging {
    /// The page shown: `None` follows the latest turn.
    at: Option<usize>,
    pub(super) list_open: bool,
    steps_open: bool,
    /// The latest turn and its state when the person left it for an earlier page: the pill says when it has ended
    /// since.
    away: Option<(String, TurnState)>,
    /// The tick under the pointer, until the pointer leaves the ticks.
    hover: Option<usize>,
    /// Where the row of the ticks laid out what it holds, as it was last drawn: the preview of a tick's turn is drawn
    /// above its tick.
    ticks_drawn: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    /// Which way the pages were last turned (gasho-web's `dir`): none until they are.
    turned: Option<PageTurn>,
    /// The place of the page drawn last, and when it was first drawn there.
    drawn: RefCell<Option<(usize, Instant)>>,
    /// The page's scroll: where Tab brings the control of the conversation it comes to into view.
    pub(super) scroll: ScrollHandle,
    /// Where the reply of the page shown ends, and the page's way there.
    pub(super) reply_end: ReplyEnd,
    list_scroll: ScrollHandle,
    /// When it last moved to the latest page.
    moved_at: Option<Instant>,
    /// The request whose card took the keys as it showed, or left them to what was being written.
    keyed: Option<String>,
    /// The request over which the message box had the keys last: they go back to the box, not to the card, once what
    /// had them meanwhile (a menu of the box) is gone.
    keys_in_box: Option<String>,
    /// The page of an instruction just sent, until its turn comes ([`Root::sync_sent_page`]).
    sent: Option<SentPage>,
    /// The request whose page was shown last as it came (gasho-web's `shownSent`).
    shown_sent: Option<String>,
    /// The skill used whose details are open, under the page at its place: the place and the skill's place among those
    /// used (gasho-web's `UsedSkills`' `open`, which the page's own).
    skill_open: Option<(usize, usize)>,
    /// The list as a sheet over a narrow window.
    sheet: Sheet,
    /// How far the trackpad has gone over the page since it began to ([`Swipe`]).
    swipe: Option<Swipe>,
}

/// framer-motion's spring back to where a drag holds what stretches past it (`dragElastic`): `bounceStiffness: 200,
/// bounceDamping: 40` (motion-dom 14.12.0 `VisualElementDragControls.startAnimation`).
const DRAG_BACK: Spring = Spring::new(200., 40., 1.);
/// How much of the way the pointer goes down the sheet follows (`dragElastic={{ top: 0, bottom: 0.6 }}`): up, none.
const SHEET_ELASTIC: f32 = 0.6;
/// The pointer let go further down than this from where it pressed closes the sheet (`info.offset.y > 80`).
const SHEET_CLOSE: f32 = 80.;
/// How far the pointer goes before it drags (motion-dom's `PanSession` `distanceThreshold`).
const DRAG_THRESHOLD: f32 = 3.;

/// The list of the turns over a narrow window, as a sheet up from its bottom (gasho-web's `PhoneSheet`): where it is,
/// and where the pointer drags it.
#[derive(Debug)]
struct Sheet {
    /// Whether it shows, as the last frame drew it.
    open: bool,
    /// How far down from its place it is drawn, in its own heights (`y`): 1 below the window, 0 in its place.
    down: Course,
    /// The backdrop, of its whole (`opacity`).
    shade: Course,
    /// How far down past its place it is dragged (px).
    pulled: Course,
    /// Where the pointer pressed it, and whether it has gone far enough since to drag it.
    grab: Option<(Point<Pixels>, bool)>,
    /// How tall it was laid out last, which `down` is of.
    tall: Rc<Cell<Option<Pixels>>>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            open: false,
            down: Course::at(1.),
            shade: Course::at(0.),
            pulled: Course::at(0.),
            grab: None,
            tall: Rc::default(),
        }
    }
}

impl Sheet {
    /// It comes up as it is to show and goes down as it no longer is, from where it is (`AnimatePresence`).
    fn show(&mut self, open: bool, now: Instant) {
        if open == self.open {
            return;
        }
        self.open = open;
        let (down, shade) = if open { (0., 1.) } else { (1., 0.) };
        self.down.set(down, Timing::Spring(Spring::PAGE_SHEET), now);
        // framer-motion's own transition for an opacity: `ease`, 0.3s.
        self.shade.set(shade, Timing::Tween(Tween::FRAMER_DEFAULT), now);
        // Let go dragged, it goes on down from there by its spring: what it was dragged by goes by the same.
        self.pulled.set(0., Timing::Spring(Spring::PAGE_SHEET), now);
        self.grab = None;
    }

    fn moving(&self, now: Instant) -> bool {
        self.down.moving(now) || self.shade.moving(now) || self.pulled.moving(now)
    }

    /// The pointer that pressed it is at `at`: `true` where that drags it.
    fn drag(&mut self, at: Point<Pixels>) -> bool {
        let Some((from, dragging)) = &mut self.grab else {
            return false;
        };
        let by = at - *from;
        *dragging = *dragging || f32::from(by.x).hypot(f32::from(by.y)) >= DRAG_THRESHOLD;
        if *dragging {
            self.pulled = Course::at(f32::from(by.y).max(0.) * SHEET_ELASTIC);
        }
        *dragging
    }

    /// The pointer that dragged it let go at `at`: whether that was far enough down to close it. Where it was not, the
    /// sheet goes back up.
    fn let_go(&mut self, at: Point<Pixels>, now: Instant) -> Option<bool> {
        let (from, _) = self.grab.take().filter(|(_, dragging)| *dragging)?;
        let close = f32::from(at.y - from.y) > SHEET_CLOSE;
        if !close {
            self.pulled.set(0., Timing::Spring(DRAG_BACK), now);
        }
        Some(close)
    }
}

mod reply_end;
pub(super) mod view;

/// The page of an instruction just sent from the pages while Claude was stopped: the newest page, until the turn it
/// begins comes and takes its place (gasho-web's `SentPage`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SentPage {
    /// The turn it begins, as the ticks and the list show it (gasho-web's `sentTurn`).
    turn: TranscriptTurn,
    text: String,
    files: Vec<String>,
    /// The working server has not answered yet.
    sending: bool,
}

/// The page of the instruction just sent among `pending` that begins a turn not among `turns` yet (gasho-web's
/// `sentPage`): one waiting on the working server begins none yet.
fn sent_page(pending: &[Pending], turns: &[TranscriptTurn]) -> Option<SentPage> {
    let p = pending
        .iter()
        .find(|p| p.page && p.state != PendingState::Queued && !turns.iter().any(|t| t.index >= p.after))?;
    Some(SentPage {
        turn: TranscriptTurn {
            index: p.after,
            uuid: p.request_id.clone(),
            ts: Some(iso_time(p.at)),
            prompt: if p.text.is_empty() {
                i18n::listed(&p.files)
            } else {
                p.text.clone()
            },
            end_ts: None,
            answer: None,
            title: None,
        },
        text: p.text.clone(),
        files: p.files.clone(),
        sending: p.state == PendingState::Sending,
    })
}

/// The turns the pages show: those gasho-daemon listed, then the page of an instruction just sent. In a Reaction's
/// conversation (4rtofl/Gasho.Epic#823), its posts are pages among them, in the order of time.
pub(super) struct Pages<'a> {
    pub(super) turns: Cow<'a, [TranscriptTurn]>,
    sent: Option<&'a SentPage>,
    /// The run each page posts, by its place: none for a turn's; none at all out of a Reaction's conversation.
    posts: Vec<Option<&'a AutomationRun>>,
    /// The Reaction whose conversation it is, with its working server.
    reaction: Option<(&'a MachineInfo, &'a Automation)>,
}

impl<'a> Pages<'a> {
    /// The turns' states, while the session is `status`: an instruction just sent is at work from the start; a post is
    /// one, at work while the session it started is.
    fn states(&self, status: SessionStatus) -> Vec<TurnState> {
        let last = self.latest_turn();
        self.turns
            .iter()
            .enumerate()
            .map(|(i, turn)| match (self.post(i), self.sent) {
                (Some(run), _) if run.working() => TurnState::Posting,
                (Some(_), _) => TurnState::Post,
                (None, Some(_)) if Some(i) == last => TurnState::Work,
                _ => turns::turn_state(turn, Some(i) == last, status),
            })
            .collect()
    }

    /// The run page `i` posts.
    pub(super) fn post(&self, i: usize) -> Option<&'a AutomationRun> {
        self.posts.get(i).copied().flatten()
    }

    /// The place of the latest page that is a turn's, not a post's.
    fn latest_turn(&self) -> Option<usize> {
        (0..self.turns.len()).rev().find(|&i| self.post(i).is_none())
    }

    /// The place of the post of `run`.
    pub(super) fn post_place(&self, run: &str) -> Option<usize> {
        self.posts.iter().position(|p| p.is_some_and(|p| p.id == run))
    }

    /// The Reaction whose conversation it is.
    pub(super) fn reaction(&self) -> Option<&'a Automation> {
        self.reaction.map(|(_, a)| a)
    }
}

/// What a post's page is called among the turns, before its run's id (gasho-web's `POST_UUID`).
const POST_UUID: &str = "post:";

/// Whether a page is a post's.
fn is_post(turn: &TranscriptTurn) -> bool {
    turn.uuid.starts_with(POST_UUID)
}

/// The page of the turn before page `i`, past the posts between them (gasho-web's `pageOfTurn` of the turn before).
fn turn_before(turns: &[TranscriptTurn], i: usize) -> Option<usize> {
    (0..i).rev().find(|&j| !is_post(&turns[j]))
}

/// The page of the turn after page `i`, past the posts between them.
fn turn_after(turns: &[TranscriptTurn], i: usize) -> Option<usize> {
    (i + 1..turns.len()).find(|&j| !is_post(&turns[j]))
}

/// A post as the pages take it: a turn that begins where the next turn does (`index`), so that the turn before it
/// ends there; its time, and what its tick and its row in the list say: 「{name} が動いた」 of the Reaction `name`, over
/// 「出来事：…」 (gasho-web's `PagePost`).
fn post_turn(run: &AutomationRun, name: &str, index: u64, offset: i64) -> TranscriptTurn {
    TranscriptTurn {
        index,
        uuid: format!("{POST_UUID}{}", run.id),
        ts: Some(iso_time(run.at)),
        prompt: i18n::text_with("turns-post-event", [("event", event_text(&run.event, offset).into())]),
        end_ts: run.finished_at.map(iso_time),
        answer: run.summary.clone(),
        title: Some(TurnTitle {
            text: i18n::text_with("turns-post-ran", [("name", name.into())]),
            state: TitleState::Done,
            by: "haiku".into(),
        }),
    }
}

impl Paging {
    /// The page shown, among `count` turns.
    pub(super) fn current(&self, count: usize) -> usize {
        let last = count.saturating_sub(1);
        self.at.map_or(last, |at| at.min(last))
    }

    /// The page of an instruction just sent, or none: as it comes, it is shown from its top as the next page is.
    fn take_sent(&mut self, sent: Option<SentPage>) {
        if let Some(page) = &sent
            && self.shown_sent.as_deref() != Some(page.turn.uuid.as_str())
        {
            self.shown_sent = Some(page.turn.uuid.clone());
            self.at = None;
            self.turned = Some(PageTurn::Forward);
            self.steps_open = false;
            self.skill_open = None;
            self.list_open = false;
            self.moved_at = Some(Instant::now());
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.sent = sent;
    }

    pub(super) fn just_moved(&self) -> bool {
        self.moved_at.is_some_and(|at| at.elapsed() < MOVED)
    }

    /// The trackpad went `by` over the page at `now`: the way to flip the pages, once a swipe goes far enough sideways.
    fn swiped(&mut self, by: Point<Pixels>, phase: TouchPhase, now: Instant) -> Option<isize> {
        if phase == TouchPhase::Cancelled {
            self.swipe = None;
            return None;
        }
        let mut swipe = (self.swipe)
            .filter(|swipe| {
                phase != TouchPhase::Started && (swipe.active || now.saturating_duration_since(swipe.last) < SWIPE_GAP)
            })
            .unwrap_or(Swipe {
                x: 0.,
                y: 0.,
                last: now,
                flipped: false,
                active: false,
            });
        if phase == TouchPhase::Started {
            swipe.active = true;
        }
        swipe.x += f32::from(by.x);
        swipe.y += f32::from(by.y);
        swipe.last = now;
        let step = (!swipe.flipped && swipe.x.abs() >= SWIPE_PX && swipe.x.abs() > 2. * swipe.y.abs())
            // Moved to the right, as a finger on gasho-web's page: the page before.
            .then_some(if swipe.x > 0. { -1 } else { 1 });
        swipe.flipped |= step.is_some();
        if phase == TouchPhase::Ended {
            swipe.active = false;
        }
        self.swipe = Some(swipe);
        step
    }

    /// When the page at `place` was first drawn: `now`, unless it was the page drawn last.
    fn drawn_since(&self, place: usize, now: Instant) -> Instant {
        let mut drawn = self.drawn.borrow_mut();
        match *drawn {
            Some((last, since)) if last == place => since,
            _ => {
                *drawn = Some((place, now));
                now
            }
        }
    }
}

/// Which way a page was turned to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageTurn {
    /// To an earlier turn's page, which comes in from the left.
    Back,
    /// To a later turn's page, which comes in from the right.
    Forward,
}

impl PageTurn {
    /// How far to the side a page turned to comes in from (gasho-web's `x: dir * 24`).
    fn side_x(self) -> f32 {
        match self {
            Self::Back => -24.,
            Self::Forward => 24.,
        }
    }
}

/// What the message box shows for the pages (gasho-web's `Paging` that `Composer` takes).
#[derive(Clone, Copy)]
pub(super) struct ComposerPages<'a> {
    /// The first request asked over the message box, whose card takes the keys.
    pub card: Option<&'a PermissionRequestInfo>,
    /// The number of the latest turn's page, while another page than it is shown: put before the cards' headings.
    pub prefix: Option<usize>,
    /// The number the next instruction of its own gets.
    pub next_number: usize,
}

impl Live {
    /// The turns of the open conversation while the screen shows it a turn at a time, whatever agent's session it is.
    /// Before they are read, there are none, and the pages say why ([`no_page`]); a conversation read with them asked
    /// for that came without (a gasho-daemon or Gasho server that lists none: one of before the pages, and for Codex and
    /// Antigravity, a gasho-daemon of before 4rtofl/Gasho.Daemon#264) is shown as a whole (gasho-web's `fallback`).
    pub(super) fn shown_turns(&self) -> Option<&[TranscriptTurn]> {
        // A Reaction's conversation is too, on the Reactions screen (4rtofl/Gasho.Epic#823).
        let reaction = self.route == Route::Automations && reactions::shown(self);
        if !matches!(self.route, Route::Session { .. }) && !reaction {
            return None;
        }
        // A session no longer listed has no screen to show them on.
        self.open_session()?;
        let detail = self.detail.as_ref()?;
        match detail.transcript().turns.as_deref() {
            Some(turns) => Some(turns),
            None if asked(detail) && detail.awaited().is_none() && detail.transcript().asked_turns => None,
            None => Some(&[]),
        }
    }

    /// The turns the pages show, with the page of an instruction just sent until its turn comes, and in a Reaction's
    /// conversation, its posts among them.
    pub(super) fn pages(&self) -> Option<Pages<'_>> {
        let turns = self.shown_turns()?;
        let sent = self.sent_page(turns);
        let reaction = self.open_reaction();
        let posts = reaction.map_or_else(Vec::new, |(m, a)| self.reaction_records.posts(&m.id, &a.id));
        if posts.is_empty() {
            return Some(Pages {
                turns: match sent {
                    Some(sent) => turns.iter().chain([&sent.turn]).cloned().collect(),
                    None => Cow::Borrowed(turns),
                },
                sent,
                posts: Vec::new(),
                reaction,
            });
        }
        let at: Vec<Option<f64>> = turns.iter().map(|t| t.ts.as_deref().and_then(parse_iso)).collect();
        let order = reactions::interleave(&at, &posts.iter().map(|r| r.at).collect::<Vec<_>>());
        let offset = gasho_gpui::local_time::offset_seconds((now_ms() / 1000.) as i64);
        let name = reaction.map_or("", |(_, a)| a.name.as_str());
        let mut pages = Vec::with_capacity(order.len() + 1);
        let mut places = Vec::with_capacity(order.len() + 1);
        for (k, item) in order.iter().enumerate() {
            match *item {
                reactions::Item::Turn(i) => {
                    pages.push(turns[i].clone());
                    places.push(None);
                }
                reactions::Item::Post(p) => {
                    let next = order[k + 1..].iter().find_map(|item| match *item {
                        reactions::Item::Turn(j) => Some(turns[j].index),
                        reactions::Item::Post(_) => None,
                    });
                    pages.push(post_turn(posts[p], name, next.unwrap_or(u64::MAX), offset));
                    places.push(Some(posts[p]));
                }
            }
        }
        if let Some(sent) = sent {
            pages.push(sent.turn.clone());
            places.push(None);
        }
        Some(Pages {
            turns: Cow::Owned(pages),
            sent,
            posts: places,
            reaction,
        })
    }

    /// The Reaction whose conversation is open, on the Reactions screen.
    pub(super) fn open_reaction(&self) -> Option<(&MachineInfo, &Automation)> {
        if self.route != Route::Automations || !reactions::shown(self) {
            return None;
        }
        let detail = self.detail.as_ref()?;
        let machine = self
            .machines
            .list
            .iter()
            .find(|m| m.id == detail.transcript().machine)?;
        let a = (machine.automations.iter().flatten())
            .find(|a| a.chat_session_id.as_deref() == Some(detail.transcript().session_id.as_str()))?;
        Some((machine, a))
    }

    /// The page of an instruction just sent among `turns`, the turns shown: none once its turn is among them, as it
    /// comes, before it is drawn again.
    fn sent_page(&self, turns: &[TranscriptTurn]) -> Option<&SentPage> {
        let sent = self.detail.as_ref()?.paging.sent.as_ref()?;
        (!turns.iter().any(|t| t.index >= sent.turn.index)).then_some(sent)
    }

    /// Whether the page shown is the latest turn's, its answer in a card (or what Claude does on it) where the trial
    /// feature ai-response-cards has them: not a slash or shell command's, its entries loaded.
    pub(super) fn latest_page_in_card(&self) -> bool {
        let (Some(pages), Some(detail)) = (self.pages(), self.detail.as_ref()) else {
            return false;
        };
        // The page of an instruction just sent is the latest, as it is (gasho-web's `SentPage`); a post is not a turn.
        if pages.sent.is_some() {
            return false;
        }
        let turns = &*pages.turns;
        let Some(i) = turns
            .len()
            .checked_sub(1)
            .filter(|&i| detail.paging.current(turns.len()) == i && pages.post(i).is_none())
        else {
            return false;
        };
        let transcript = detail.transcript();
        let Some(range) = turns::turn_range(turns, i, transcript.start, transcript.entries.len()) else {
            return false;
        };
        let entries = &transcript.entries[range];
        let skills = detail.skills.as_deref();
        let typed = skills.and_then(|skills| typed_of(&turns[i], entries, skills));
        turns::page_parts(entries, &turns[i].uuid, typed.is_some())
            .prompt
            .is_some()
    }

    /// Whether the page shown is one before the latest: the way back to that ([`latest_pill`]) is over its end.
    pub(super) fn before_latest_page(&self) -> bool {
        let (Some(pages), Some(detail)) = (self.pages(), self.detail.as_ref()) else {
            return false;
        };
        let count = pages.turns.len();
        detail.paging.current(count) + 1 < count
    }

    /// What the message box shows for the pages: on the pages of a session started from Gasho.
    pub(super) fn composer_pages(&self) -> Option<ComposerPages<'_>> {
        let pages = self.pages()?;
        let total = pages.turns.len();
        // gasho-web's `liveTurnPage`, while the page shown is not the latest turn's (`latestTurn`).
        let live_turn = pages.latest_turn();
        let (_, session) = self.open_session()?;
        let detail = self.detail.as_ref()?;
        if !session.managed {
            return None;
        }
        let cur = detail.paging.current(total);
        Some(ComposerPages {
            card: session.permission_requests.first(),
            prefix: live_turn.filter(|&i| i != cur).map(|i| i + 1),
            next_number: total + 1,
        })
    }

    /// What the message box says while it is empty: on the pages, what sending does on the page shown (gasho-web's
    /// `placeholder`).
    pub(super) fn prompt_placeholder(&self) -> SharedString {
        let session = self.open_session().map(|(_, s)| s);
        // Just Chat's box, gasho-web's MessageInput, asks for a message.
        if session.is_some_and(|s| s.profile == Some(SessionProfile::Chat)) {
            return i18n::text(CHAT_PLACEHOLDER).into();
        }
        let (Some(pages), Some(detail)) = (self.pages(), &self.detail) else {
            return i18n::text(PROMPT_PLACEHOLDER).into();
        };
        let total = pages.turns.len();
        // A Reaction not decided yet, its conversation not begun: what to write in it (the prototype's).
        if total == 0 && pages.reaction().is_some_and(|a| a.draft) {
            return i18n::text("turns-placeholder-reaction").into();
        }
        let latest = total == 0 || detail.paging.current(total) == total - 1;
        // Claude Code and Antigravity take what is sent while they work into that work; Codex keeps it until the work is
        // done, and sends it then as the next turn (gasho-web's `afterWork`).
        let after_work = session.filter(|s| s.agent() == CODEX).map(queued_next);
        let live_turn = pages.latest_turn().map_or(total, |i| i + 1);
        page_placeholder(total, live_turn, latest, self.latest_works(&pages), after_work).into()
    }

    /// Whether the latest turn works or waits (gasho-web's `working`): a message sent then goes to it.
    fn latest_works(&self, pages: &Pages<'_>) -> bool {
        let states = pages.states(self.open_status());
        matches!(
            pages.latest_turn().map(|i| states[i]),
            Some(TurnState::Work | TurnState::Wait)
        )
    }

    /// Whether a message sent now begins a turn shown as the newest page at once (gasho-web's `newPage`): on the pages,
    /// while the latest turn neither works nor waits.
    pub(super) fn sends_new_page(&self) -> bool {
        self.detail.as_ref().is_some_and(|d| d.transcript().turns.is_some())
            && self.pages().is_some_and(|pages| !self.latest_works(&pages))
    }

    /// The request whose card, over the pages' message box, takes the keys that no field has.
    pub(super) fn keyed_card(&self) -> Option<&PermissionRequestInfo> {
        self.composer_pages()?.card
    }

    fn open_status(&self) -> SessionStatus {
        self.open_session().map_or(SessionStatus::Unknown, |(_, s)| s.status)
    }

    /// Reads back to the page shown when its entries are not loaded yet, unless they could not be read: they are asked
    /// for again only as the person does ([`Self::load_page_shown`]).
    pub(super) fn load_for_page(&mut self) {
        if (self.detail.as_ref()).is_some_and(|detail| detail.not_read(Page::Older).is_none()) {
            self.load_page_shown();
        }
    }

    /// Reads back to the page shown when its entries are not loaded yet.
    fn load_page_shown(&mut self) {
        let Some(Pages { turns, .. }) = self.pages() else {
            return;
        };
        let Some(detail) = &self.detail else {
            return;
        };
        let Some(turn) = turns.get(detail.paging.current(turns.len())) else {
            return;
        };
        let start = detail.transcript().start;
        if turn.index >= start || !detail.can_load_older() {
            return;
        }
        let limit = (start - turn.index).clamp(super::PAGE, MAX_PAGE);
        self.load_older(limit);
    }
}

/// What the page shown is drawn from, besides what the whole conversation is ([`detail::view::ConversationKey`]).
#[derive(PartialEq)]
pub(super) struct PageKey {
    page: usize,
    count: usize,
    /// Its turn, those before and after it that ask it or answer it, and the latest, which the pill says the state of.
    turns: Vec<TranscriptTurn>,
    status: SessionStatus,
    sent: Option<SentPage>,
    away: Option<(String, TurnState)>,
    steps_open: bool,
    skill_open: Option<(usize, usize)>,
    /// When the session's skills were read, and how many there are.
    skills: (Option<Instant>, Option<usize>),
    answered: Vec<(f64, String)>,
    under: f32,
}

impl Live {
    /// `None` where the conversation is not shown a turn at a time.
    pub(super) fn page_key(&self) -> Option<PageKey> {
        let pages = self.pages()?;
        let detail = self.detail.as_ref()?;
        let (turns, paging, transcript) = (&*pages.turns, &detail.paging, detail.transcript());
        let page = paging.current(turns.len());
        let next = turn_after(turns, page);
        let at = |i: usize| turns.get(i).and_then(|t| t.ts.as_deref()).and_then(parse_iso);
        let shown = [turn_before(turns, page), Some(page), next, turns.len().checked_sub(1)];
        Some(PageKey {
            page,
            count: turns.len(),
            turns: (shown.into_iter().flatten().filter_map(|i| turns.get(i)))
                .cloned()
                .collect(),
            status: self.open_status(),
            sent: pages.sent.cloned(),
            away: paging.away.clone(),
            steps_open: paging.steps_open,
            skill_open: paging.skill_open,
            skills: (detail.skills_at, detail.skills.as_ref().map(Vec::len)),
            answered: turns::answered_lines(
                &self.machines.operations,
                &transcript.machine,
                &transcript.session_id,
                at(page),
                next.and_then(at),
            ),
            under: detail::under_composer(self),
        })
    }
}

impl Root {
    fn live_pages(&mut self) -> Option<(&mut Live, usize, Vec<TurnState>)> {
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        let pages = live.pages()?;
        let count = pages.turns.len();
        let states = pages.states(live.open_status());
        drop(pages);
        (count > 0).then_some((live, count, states))
    }

    /// Shows the page of turn `i` (past the last: the latest).
    pub(super) fn go_page(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some((live, count, states)) = self.live_pages() else {
            return;
        };
        let last = count - 1;
        let latest_uuid = live.pages().and_then(|p| p.turns.last().map(|t| t.uuid.clone()));
        let Some(detail) = &mut live.detail else {
            return;
        };
        let paging = &mut detail.paging;
        let cur = paging.current(count);
        let to = i.min(last);
        let listed = std::mem::replace(&mut paging.list_open, false);
        if to != cur {
            paging.turned = Some(if to < cur { PageTurn::Back } else { PageTurn::Forward });
            if cur == last
                && let Some(uuid) = latest_uuid
            {
                paging.away = Some((uuid, states[last]));
            }
            paging.at = (to != last).then_some(to);
            if to == last {
                paging.moved_at = Some(Instant::now());
            }
            paging.steps_open = false;
            paging.skill_open = None;
            paging.scroll.set_offset(point(px(0.), px(0.)));
        }
        live.load_for_page();
        self.reactions.show_run = None;
        if listed || !matches!(&self.screen, Screen::Connected(live) if matches!(live.route, Route::Session { .. })) {
            // The keys go back to the message box as the window's state is drawn.
            cx.notify();
        } else {
            self.sync_placeholder(cx);
            self.conversation_changed(cx);
            self.composer_shows(cx);
        }
    }

    /// The list of the turns alone changed: over the message box, or as a sheet over a narrow window.
    pub(super) fn turn_list_shows(&self, cx: &mut Context<Self>) {
        self.composer_shows(cx);
        self.parts.redraw_turn_sheet(cx);
    }

    fn toggle_turn_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.paging.list_open = !detail.paging.list_open;
        if detail.paging.list_open {
            detail.paging.list_scroll.set_offset(point(px(0.), px(0.)));
            self.set_value(PAGE_QUERY, "", cx);
            // On a phone's screen, the keyboard would come up over the list (gasho-web's `useFocusOnOpen`).
            if !self.sidebar.narrow {
                window.focus(&self.focus(PAGE_QUERY, cx), cx);
            }
        } else {
            window.focus(&self.focus(INPUT, cx), cx);
        }
        cx.notify();
    }

    fn close_turn_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.turn_list_open() {
            self.toggle_turn_list(window, cx);
        }
    }

    /// The list of the turns shows as a sheet while it is open in a narrow window (gasho-web's `listOpen && !desktop`).
    pub(super) fn sync_turn_sheet(&mut self, now: Instant) {
        let open = self.sidebar.narrow && self.turn_list_open();
        if let Some(detail) = self.detail_mut() {
            detail.paging.sheet.show(open, now);
        }
    }

    fn drag_turn_sheet(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Let go outside the window.
        if event.pressed_button != Some(MouseButton::Left) {
            self.let_go_turn_sheet(event.position, window, cx);
        } else if let Some(detail) = self.detail_mut()
            && detail.paging.sheet.drag(event.position)
        {
            cx.notify();
        }
    }

    fn let_go_turn_sheet(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        match detail.paging.sheet.let_go(at, now) {
            Some(true) => self.close_turn_list(window, cx),
            Some(false) => cx.notify(),
            None => {}
        }
    }

    /// 前の N 件: the list opens, and stays open if it is (gasho-web's `onList(true)`).
    fn open_turn_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.turn_list_open() {
            self.toggle_turn_list(window, cx);
        }
    }

    /// Takes the page of an instruction just sent among the open session's messages, until its turn comes.
    pub(super) fn sync_sent_page(&mut self) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        let key = (
            detail.transcript().machine.clone(),
            detail.transcript().session_id.clone(),
        );
        let pending = self.pending_inputs.get(&key).map_or(&[][..], Vec::as_slice);
        let sent = detail
            .transcript()
            .turns
            .as_deref()
            .and_then(|turns| sent_page(pending, turns));
        detail.paging.take_sent(sent);
    }

    /// The message box says what sending does on the page shown.
    pub(super) fn sync_placeholder(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &self.screen {
            let placeholder = live.prompt_placeholder();
            self.message_box(cx)
                .update(cx, |input, cx| input.set_placeholder(placeholder, cx));
        }
    }

    fn toggle_steps(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.paging.steps_open = !detail.paging.steps_open;
            self.conversation_shows(cx);
        }
    }

    /// Opens the details of skill `k` among those used under the page at `place`, or closes them when they are open.
    fn toggle_skill(&mut self, place: usize, k: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            let open = &mut detail.paging.skill_open;
            *open = (*open != Some((place, k))).then_some((place, k));
            self.conversation_shows(cx);
        }
    }

    /// The pointer came onto a tick, or left the ticks: between two of them, it is still on the last one, as on
    /// gasho-web, and its preview stays up.
    fn hover_tick(&mut self, hover: Option<usize>, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && detail.paging.hover != hover
        {
            detail.paging.hover = hover;
            self.composer_shows(cx);
        }
    }

    /// Whether the list of the turns is open, for its field to be among those shown.
    pub(super) fn turn_list_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.shown_turns().is_some()
            && live.detail.as_ref().is_some_and(|d| d.paging.list_open))
    }

    /// Enter in the list's field: the first turn listed. `false` when none is, the list staying open.
    pub(super) fn pick_listed(&mut self, cx: &mut Context<Self>) -> bool {
        let query = self.pages_view.read(cx).query.read(cx).text().to_owned();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let Some(first) = live
            .pages()
            .and_then(|p| turns::listed(&p.turns, &query).first().copied())
        else {
            return false;
        };
        self.go_page(first, cx);
        true
    }

    /// Esc closes the list, then goes to the latest page; only then does it stop Claude. `true` when it did either.
    pub(super) fn paging_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((live, count, _)) = self.live_pages() else {
            return false;
        };
        let Some(detail) = &mut live.detail else {
            return false;
        };
        if detail.paging.list_open {
            detail.paging.list_open = false;
            window.focus(&self.focus(INPUT, cx), cx);
            cx.notify();
            true
        } else if detail.paging.current(count) != count - 1 {
            self.go_page(usize::MAX, cx);
            true
        } else {
            // Pressed to move to the latest page, again: what Claude does or asks stays.
            detail.paging.just_moved()
        }
    }

    /// Whether nothing is written in the message box, nor being converted by the IME.
    fn nothing_written(&self, cx: &gpui::App) -> bool {
        let input = self.message_box(cx).read(cx);
        input.text().is_empty() && !input.is_composing()
    }

    /// Whether the window keeps the keys for the card over the pages' message box, and does not give them to the box:
    /// while nothing is written there, and the person did not go to write there.
    pub(super) fn card_takes_keys(&self, cx: &gpui::App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let (Some(request), Some(detail)) = (live.keyed_card(), &live.detail) else {
            return false;
        };
        detail.paging.keys_in_box.as_deref() != Some(request.id.as_str()) && self.nothing_written(cx)
    }

    /// Whether `permission_id`'s card takes the keys: it is the first over the pages' message box.
    pub(super) fn card_keyed(&self, permission_id: &str) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.keyed_card().is_some_and(|r| r.id == permission_id))
    }

    /// The keys of the card over the pages' message box, as gasho-web's `useCardKeys`: a permission's 1, 2
    /// and 3 allow, allow from now on and refuse it, and Esc refuses it (a question: stops without answering; a plan:
    /// stops, unless what to change is being written). Not while a field has the keys. `true` when the key was the
    /// card's.
    pub(super) fn card_key(&mut self, key: &str, window: &Window, cx: &mut Context<Self>) -> bool {
        self.field_in_focus(window, cx).is_none() && self.answer_card_key(key, cx)
    }

    /// What [`Root::card_key`] does with a key that is the card's.
    pub(super) fn answer_card_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let Some(request) = live.keyed_card() else {
            return false;
        };
        let id = request.id.clone();
        let decision = match permission_card(request, gasho_gpui::trial::SENJU) {
            PermissionCard::Terminal(_) => return false,
            // Not while what to tell the agent is being written.
            PermissionCard::Screen(_) | PermissionCard::Browser(_) if self.revising(&id) => return false,
            PermissionCard::Browser(_) => match senju::answer_key(true, key) {
                Some(PermissionDecision::Always) if request.always.is_none() => return false,
                Some(decision) => decision,
                None => return false,
            },
            PermissionCard::Screen(ask) => match senju::screen_key(ask, key) {
                Some(decision) => decision,
                None => return false,
            },
            PermissionCard::Permission => {
                // A question or a plan from a gasho-daemon that cannot pass the answer on: "allow" would spend it.
                let unanswerable = matches!(request.tool_name.as_str(), "AskUserQuestion" | "ExitPlanMode");
                match key {
                    "1" if !unanswerable => PermissionDecision::Allow,
                    "2" if !unanswerable && request.always.is_some() => PermissionDecision::Always,
                    "3" | "escape" => PermissionDecision::Deny,
                    _ => return false,
                }
            }
            PermissionCard::Plan(_) if key == "escape" && !self.revising(&id) => PermissionDecision::Deny,
            PermissionCard::Questions(_) if key == "escape" => PermissionDecision::Deny,
            PermissionCard::Plan(_) | PermissionCard::Questions(_) => return false,
        };
        self.answer(&id, decision, cx);
        true
    }

    fn revising(&self, permission_id: &str) -> bool {
        self.detail_ref()
            .is_some_and(|d| d.toggled.contains(&format!("revise-{permission_id}")))
    }

    /// A card over the pages' message box takes the keys as it shows, unless something is being written there, or the
    /// person types in a plugin's view: a question's first option has the focus, for ↑↓ to move among the options and
    /// Enter to answer; for the others, the window has them in place of the box. Not behind the dialog of a plugin's
    /// view: once that closes.
    pub(super) fn focus_keyed_card(&mut self, window: &mut Window, cx: &mut gpui::App) {
        if super::trial::plugin_dialog_open(self) {
            return;
        }
        let empty = self.nothing_written(cx) && self.detail_ref().is_none_or(|detail| detail.attachments.is_empty());
        let in_box = self.focus(INPUT, cx).is_focused(window);
        let in_view = super::trial::plugin_views_typed_in(self, window, cx);
        let own = self.focus.clone();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((id, question)) = live.keyed_card().map(|r| {
            (
                r.id.clone(),
                matches!(permission_card(r, false), PermissionCard::Questions(_)),
            )
        }) else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        // Under a file open over the window it is not seen, and takes the keys once that is closed.
        if trial::viewing_file(detail) {
            return;
        }
        if detail.paging.keyed.as_deref() == Some(id.as_str()) {
            if in_box {
                detail.paging.keys_in_box = Some(id);
            }
            return;
        }
        let form = detail.forms.iter().find(|f| f.permission_id == id);
        if question && form.is_none() {
            // Its form is made with the session's update.
            return;
        }
        let first = form
            .and_then(|f| f.question.as_ref())
            .and_then(|q| q.options.first().and_then(|o| o.first()))
            .map(|o| o.handle.clone());
        detail.paging.keyed = Some(id);
        if !empty || in_view {
            return;
        }
        if let Some(first) = first {
            window.focus(&first, cx);
        } else if in_box {
            window.focus(&own, cx);
        }
    }

    /// ←→ flip the pages (gasho-web's): in the message box while it is empty and has nothing attached, before it
    /// moves its cursor ([`Self::flip_from_box`]); out of the fields, whatever is attached (a field takes them, to move
    /// its cursor). `true` when they did.
    /// The trackpad scrolled over the page: a swipe sideways flips the pages (gasho-web's, a finger's). X11 and Windows
    /// send it by lines. Not with a modifier held (shift and the wheel scroll what is wide sideways), nor over a box that
    /// scrolls sideways, which takes it.
    fn swipe_pages(&mut self, event: &ScrollEvent, window: &Window, cx: &mut Context<Self>) {
        if markdown_view::swipe_taken(event, cx) || event.modifiers.modified() {
            return;
        }
        let by = event.delta.pixel_delta(window.line_height());
        let now = cx.background_executor().now();
        let Some((live, count, _)) = self.live_pages() else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        let Some(step) = detail.paging.swiped(by, event.touch_phase, now) else {
            return;
        };
        if let Some(to) = detail.paging.current(count).checked_add_signed(step) {
            self.go_page(to, cx);
        }
    }

    pub(super) fn flip_page(&mut self, step: isize, window: &Window, cx: &mut Context<Self>) -> bool {
        let in_box = self.focus(INPUT, cx).is_focused(window);
        if in_box && !self.message_box(cx).read(cx).text().is_empty() {
            return false;
        }
        let Some((live, count, _)) = self.live_pages() else {
            return false;
        };
        let Some(detail) = &live.detail else {
            return false;
        };
        if in_box && !detail.attachments.is_empty() {
            return false;
        }
        let cur = detail.paging.current(count);
        if let Some(to) = cur.checked_add_signed(step) {
            self.go_page(to, cx);
        }
        true
    }
}

/// Whether the conversation was asked for (gasho-web's `state`): read, being read, or failed to be.
fn asked(detail: &Detail) -> bool {
    detail.transcript().loaded || detail.awaited().is_some() || detail.not_read(Page::Latest).is_some()
}

/// Why the pages have no page to show (gasho-web's `SessionPages`).
#[derive(Debug, PartialEq)]
enum NoPage {
    /// Not asked for while the working server is offline, which the note over the message box says
    /// ([`detail::offline_over_box`]): it is read once that connects.
    Offline,
    Loading,
    /// Why the latest page, with its turns, could not be read.
    Failed(SharedString),
    /// gasho-daemon listed no turn.
    Empty,
}

impl NoPage {
    fn text(&self) -> SharedString {
        match self {
            Self::Offline => "".into(),
            Self::Loading => i18n::text("common-loading").into(),
            Self::Failed(error) => {
                i18n::text_with("conversation-not-loaded", [("error", error.as_str().into())]).into()
            }
            Self::Empty => i18n::text("conversation-empty").into(),
        }
    }
}

/// Why `detail` has no page to show, the working server `online` or not.
fn no_page(detail: &Detail, online: bool) -> NoPage {
    if detail.transcript().turns.is_some() {
        return NoPage::Empty;
    }
    match detail.not_read(Page::Latest) {
        Some(error) => NoPage::Failed(error.to_owned().into()),
        _ if !asked(detail) && !online => NoPage::Offline,
        _ => NoPage::Loading,
    }
}

/// The page ←→ (no modifier) step to (gasho-web's `onKey`).
fn page_key(event: &KeyDownEvent) -> Option<isize> {
    match event.keystroke.key.as_str() {
        _ if event.keystroke.modifiers.modified() => None,
        key @ ("left" | "right") => Some(reading::step(key)),
        _ => None,
    }
}

impl Root {
    /// ←→ pressed in the message box: they flip the pages while it is empty, before the box moves its cursor.
    pub(super) fn flip_from_box(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(step) = page_key(event)
            && self.flip_page(step, window, cx)
        {
            cx.stop_propagation();
        }
    }
}

/// The room below the end of a page (`pb-8`).
const PAGE_END: f32 = 32.;
/// The pill back to the latest page (`min-h-9`), and its room above the message box (`mb-2`).
const PILL_HEIGHT: f32 = 36.;
pub(super) const PILL_GAP: f32 = 8.;
pub(super) const PILL_ROOM: f32 = PILL_HEIGHT + PILL_GAP;

/// The conversation a turn at a time, with the ticks, the list and the pill over the message box. `cards`: the answers
/// are in cards of Claude's replies. `wide`: the window is at least 640px wide
/// (`sm:`).
#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    live: &Live,
    detail: &Detail,
    pages: &Pages<'_>,
    files: detail::Files,
    cards: Option<&CardsOf>,
    wide: bool,
    layer: Option<&Slots>,
    ends: &ConversationEnds,
    covered: f32,
    scale: f32,
    clock: &Clock,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let turns = &*pages.turns;
    let states = pages.states(live.open_status());
    let paging = &detail.paging;
    let cur = paging.current(turns.len());
    let last = turns.len().saturating_sub(1);
    let latest = cur == last;
    let note = |text: SharedString| {
        div()
            .debug_selector(|| "no-page".into())
            .text_center()
            .tw_text_sm_by(scale)
            .text_color(MUTED_FG())
            .child(text)
    };
    // The skills' tags show once the session's skills are read.
    let skills = detail.skills.as_deref();
    let body = if turns.is_empty() {
        let none = no_page(detail, files.online);
        match pages.reaction() {
            // A Reaction's conversation not begun: what to write in it.
            Some(a) if none == NoPage::Empty => reactions::intro(a),
            _ if none == NoPage::Offline => div().into_any_element(),
            _ => note(none.text())
                .when(matches!(none, NoPage::Failed(_)), |b| b.text_color(DESTRUCTIVE()))
                .into_any_element(),
        }
    } else {
        let now = cx.background_executor().now();
        let reduced = anim::motion_reduced(cx);
        let shown = Shown {
            files: detail::Files {
                turning: !reduced && turning(paging, cur, now).is_some(),
                ..files
            },
            operations: &live.machines.operations,
            cards,
            wide,
            layer,
            scale,
            clock,
            under: detail::under_composer(live),
            ends,
        };
        let page = match (pages.sent.filter(|_| latest), pages.post(cur).zip(pages.reaction)) {
            (Some(sent), _) => sent_page_view(cur + 1, sent, layer, scale, clock),
            (None, Some((run, (machine, a)))) => {
                let at = month_day_time(run.at, clock.offset());
                let post = reactions::Post {
                    run,
                    machine,
                    head: i18n::text_with(
                        "turns-heading-post",
                        [
                            ("turn", i18n::plain(cur + 1)),
                            ("name", a.name.as_str().into()),
                            ("time", at.into()),
                        ],
                    ),
                    replied: end_time(&turns[cur], clock),
                    offset: clock.offset(),
                };
                let at_work = run
                    .working()
                    .then(|| post_at_work(live, machine, run, detail, &shown, cx));
                reactions::post_page(&post, at_work.flatten(), detail, scale, layer, cx)
            }
            (None, None) => page_view(detail, turns, cur, &states, skills, &shown, cx),
        };
        page_turn(page, paging, cur, now, reduced)
    };
    let end = (latest.then(|| trial::conversation_end(ends, |end| end.mt_4(), cx))).flatten();
    let pill = (!latest && !turns.is_empty()).then(|| turns::pill_label(turns, states[last], paging.away.as_ref()));
    // The pages go on under the message box's top corners ([`detail::under_composer`]), and under the pill while it
    // shows: their end has the room of both below it, to stop where it stops above the box.
    let under_box = detail::under_composer(live);
    let under_pill = if pill.is_some() { PILL_ROOM } else { 0. };
    let under = under_box + under_pill;
    let hold = trial::hold_text(detail, "page", Some(&paging.scroll), px(under_box));
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        // Before the page: their prepaint scrolls the page before the page is placed in the frame.
        .child(detail::glide_frames(
            paging.reply_end.glide.clone(),
            paging.scroll.clone(),
        ))
        .child(detail.text_picks.autoscroll_frames(paging.scroll.clone()))
        .children(hold)
        .children(super::trial::hold_under_videos(
            detail,
            Some(turns.get(cur).map_or_else(String::new, |turn| turn.uuid.clone())),
            &paging.scroll,
        ))
        .child(
            div()
                .id("session-page")
                .debug_selector(|| "session-page".into())
                .track_scroll(&paging.scroll)
                .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| this.swipe_pages(event, window, cx)))
                .flex_1()
                .min_h_0()
                .scroll_down()
                // A swipe sideways does not scroll it down, as a browser's.
                .restrict_scroll_to_axis()
                .child(column(
                    div()
                        .debug_selector(|| "page-body".into())
                        .w_full()
                        .pt(px(24. + covered))
                        .pb(px(PAGE_END + under))
                        .child(body)
                        .child(paging.reply_end.mark())
                        .children(end),
                ))
                .scrollbars()
                .handle(&paging.scroll)
                .beside_content(),
        )
        // After the page, which is laid out by then.
        .child(paging.reply_end.measure(
            cur,
            &paging.scroll,
            Covered {
                top: covered,
                bottom: under_box,
                pill: under_pill,
            },
            cx,
        ))
        .children(super::trial::follow_page_ends(
            ends,
            turns.last().filter(|_| latest).map(|turn| turn.uuid.clone()),
            &paging.scroll,
        ))
        // Over the message box, which has the ticks at its top: over the end of the page.
        .when_some(pill, |b, pill| {
            let stop = detail.over.stop("page-latest", cx);
            let go = Rc::new(act(cx, |this, _, cx| this.go_page(usize::MAX, cx)));
            b.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(under_box))
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .child(
                        div().w_full().max_w(px(COLUMN)).flex().flex_col().child(
                            div()
                                .flex()
                                .justify_center()
                                .mb(px(PILL_GAP))
                                .child(trial::over_the_images(
                                    move || {
                                        let go = go.clone();
                                        stop.button(
                                            latest_pill(&pill),
                                            Some(move |window: &mut Window, cx: &mut App| go(window, cx)),
                                        )
                                        .button_outline()
                                        .into_any_element()
                                    },
                                    layer,
                                    cx,
                                )),
                        ),
                    ),
            )
        })
}

/// The way to the latest page, which says `said` of its turn; its tab stop adds the press.
fn latest_pill(said: &str) -> egpui::hover::Hovered<Stateful<Div>> {
    div()
        .id("page-latest")
        .debug_selector(|| "page-latest".into())
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(PILL_HEIGHT))
        .px(px(14.))
        .rounded_full()
        .border_1()
        .border_color(border())
        .bg(HIGHLIGHT())
        // `shadow-lg`, as gasho-web's: it is over the page.
        .shadow(TwShadow::Lg.layers())
        .text_size(px(13.))
        .text_color(alpha(FOREGROUND(), 0xd9))
        .cursor_pointer()
        .hover_now(|b| b.text_color(FOREGROUND()))
        .child(said.to_owned())
        .child(icon("chevron-right", 14., MUTED_FG()))
}

/// The pages' row at the top of the message box (gasho-web's `PageControls`), with the list over it while it is open:
/// none while the conversation has no turns. Its moving parts are laid out for `layer`.
pub(super) fn page_controls(
    live: &Live,
    detail: &Detail,
    query: Entity<TextInput>,
    narrow: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let pages = live.pages().filter(|pages| !pages.turns.is_empty())?;
    let states = pages.states(live.open_status());
    let queued_next = live.open_session().map_or(0, |(_, s)| queued_next(s));
    // The list shows the times of day only, which a later time does not change.
    let clock = Clock::new(now_ms());
    let shown = Ticked {
        turns: &pages.turns,
        states: &states,
        queued_next,
    };
    Some(controls(&shown, detail, query, narrow, Some(layer), &clock, cx).into_any_element())
}

/// The page at `place`, coming in from the side it was turned to as it is first drawn ([`turning`]); where the OS
/// asks for less motion (`reduced`), in its place at once (gasho-web's `initial={reduce || ... ? false : ...}`).
fn page_turn(page: AnyElement, paging: &Paging, place: usize, now: Instant, reduced: bool) -> AnyElement {
    // The same id with or without the animation, for the page's own elements to keep theirs.
    let id = ElementId::from(("page", place));
    let column = div()
        .debug_selector(|| "page-turn".into())
        .flex()
        .flex_col()
        .child(page);
    match turning(paging, place, now).filter(|_| !reduced) {
        Some(turned) => {
            let from = turned.side_x();
            column
                .with_animation(id, Tween::PAGE_TURN.animation(), move |page, delta| {
                    let (x, opacity) = page_turned(from, delta);
                    page.relative().left(px(x)).opacity(opacity)
                })
                .into_any_element()
        }
        None => column.id(id).into_any_element(),
    }
}

/// Which way the page at `place` comes in, drawn at `now`: gasho-web's page is keyed by its place, and comes in each
/// time that changes (a page turned to, or a turn that came while the latest page shows) from the way the pages were
/// last turned, if they were; the page of an instruction just sent turns into its turn's where it is. Drawn again
/// later, after the session was left, it stays where it is.
fn turning(paging: &Paging, place: usize, now: Instant) -> Option<PageTurn> {
    let since = paging.drawn_since(place, now);
    paging.turned.filter(|_| now - since < Tween::PAGE_TURN.duration)
}

/// Where a page turned to is, coming in from `from` pixels to the side, `delta` of the way through
/// [`Tween::PAGE_TURN`] (eased): how far to the side, and how opaque.
fn page_turned(from: f32, delta: f32) -> (f32, f32) {
    (from * (1. - delta), delta)
}

/// Over what the person sent: the number of its page, and `at`, when it was sent.
fn person_heading(n: usize, at: Option<String>) -> String {
    let turn = ("turn", i18n::plain(n));
    match at {
        Some(at) => i18n::text_with("turns-heading-at", [turn, ("time", at.into())]),
        None => i18n::text_with("turns-heading", [turn]),
    }
}

/// The page of an instruction just sent, the `n`th (gasho-web's `SentPage`): what was sent, and how far it is.
fn sent_page_view(n: usize, sent: &SentPage, layer: Option<&Slots>, scale: f32, clock: &Clock) -> AnyElement {
    div()
        .debug_selector(|| "sent-page".into())
        .flex()
        .flex_col()
        .text_size(chat_px(16., scale))
        .line_height(gpui::relative(1.8))
        .text_color(alpha(FOREGROUND(), 0xe6))
        .child(
            div()
                .mb_1()
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(person_heading(n, timestamp(sent.turn.ts.as_deref(), clock))),
        )
        .child(
            div()
                .mb_6()
                .flex()
                .flex_col()
                .text_size(px(15.))
                .text_color(alpha(FOREGROUND(), 0xb3))
                .when(!sent.text.is_empty(), |b| b.child(sent.text.clone()))
                .when(!sent.files.is_empty(), |b| {
                    b.child(
                        div()
                            .text_size(px(13.))
                            .text_color(MUTED_FG())
                            .child(i18n::listed(&sent.files)),
                    )
                }),
        )
        .child(
            div()
                .debug_selector(|| "sent-page-status".into())
                .flex()
                .items_center()
                .gap_2()
                .tw_text_sm_by(scale)
                .text_color(MUTED_FG())
                .child(detail::place(
                    anim::spinner("sent-page-spinner", "loader-circle", 16., MUTED_FG()).reduced_to(0.),
                    layer,
                ))
                .child(sent.status()),
        )
        .into_any_element()
}

impl SentPage {
    /// How far it is, under it.
    fn status(&self) -> Cow<'static, str> {
        i18n::text(if self.sending {
            "turns-sent-sending"
        } else if is_shell_input(&self.text) {
            "conversation-pending-running"
        } else {
            "turns-sent-starting"
        })
    }
}

/// The time of day of `ts` (gasho-web's `clockTime`).
fn timestamp(ts: Option<&str>, clock: &Clock) -> Option<String> {
    ts.and_then(parse_iso).map(|at| clock.time_of_day(at))
}

/// The color of a turn's state ([`TurnState::color`]), and in Light a deeper one of its hue, which has 4.5:1 on its own
/// wash over a row picked too.
pub(super) fn turn_color(state: TurnState) -> Shade {
    let light = match state {
        TurnState::Done => 0x116329,
        TurnState::Ask | TurnState::Wait | TurnState::Post => 0x0550ae,
        TurnState::Work | TurnState::Progress | TurnState::Posting => 0x7d4e00,
        TurnState::None => 0x57606a,
    };
    Shade::washing(state.color(), light)
}

fn state_badge(state: TurnState, label: Cow<'static, str>) -> impl IntoElement {
    div()
        .flex_none()
        .px(px(10.))
        .py(px(2.))
        .rounded_full()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(turn_color(state)))
        .bg(alpha(turn_color(state), 0x1f))
        .child(label)
}

/// The texts of an entry, as its answer.
fn texts(entry: &TranscriptEntry) -> String {
    entry
        .blocks
        .iter()
        .filter_map(|b| match b {
            TranscriptBlock::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// One turn's page. `skills`: the session's skills, while the pages show the skills used as tags.
#[allow(clippy::too_many_arguments)]
/// How a page is drawn besides its turn.
struct Shown<'a> {
    files: detail::Files,
    /// What was done from Gasho, by which the page says what was answered to its permission requests.
    operations: &'a [MachineHookEvent],
    /// When the session's first permission request came, which it waits on the person for.
    cards: Option<&'a CardsOf>,
    wide: bool,
    layer: Option<&'a Slots>,
    scale: f32,
    clock: &'a Clock,
    /// How far the pages' box goes on under the message box ([`detail::under_composer`]).
    under: f32,
    /// What the plugins put at the end of the latest reply's card and of the conversation.
    ends: &'a ConversationEnds,
}

/// What the session a post is at work in does now (gasho-web's `RunWorking`): the card of its latest page, as the latest
/// page of a session shows it, once its working server lists it and its latest turn is read whole.
fn post_at_work(
    live: &Live,
    machine: &MachineInfo,
    run: &AutomationRun,
    detail: &Detail,
    shown: &Shown<'_>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let session_id = run.session_id.as_deref()?;
    let session = (machine.sessions.iter()).find(|s| s.session_id == session_id && s.managed)?;
    let transcript = live.at_work.transcript(&machine.id, session_id)?;
    let turns = transcript.turns.as_deref()?;
    let range = turns::turn_range(
        turns,
        turns.len().checked_sub(1)?,
        transcript.start,
        transcript.entries.len(),
    )?;
    let cards = reply_card::cards_of_post(machine, session, detail);
    let card = reply_card::Turn {
        key: format!("post-{}", run.id),
        of: reply_card::Of::Page { answers: &[] },
        entries: &transcript.entries[range.clone()],
        start: transcript.start + range.start as u64,
        prompt: None,
        latest: true,
        at_work: true,
        label: None,
        timestamp: None,
        title: None,
        carried: None,
        waiting: None,
    };
    let drawn = reply_card::Drawn {
        cards: &cards,
        state: &detail.reply_cards,
        wide: shown.wide,
        layer: shown.layer,
        scale: shown.scale,
        clock: shown.clock,
        detail,
        files: shown.files,
        pages: None,
        ends: None,
    };
    Some(reply_card::render(&card, Vec::new(), &drawn, cx))
}

fn page_view(
    detail: &Detail,
    turns: &[TranscriptTurn],
    i: usize,
    states: &[TurnState],
    skills: Option<&[SkillInfo]>,
    shown: &Shown<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    // The page of a turn the agent is at (gasho-web's `VisualTurnOf`): its replies may still be being written.
    let shown = &Shown {
        files: detail::Files {
            visual_turn: detail.transcript_cache.visual_turn(
                detail::VisualScope::Page(i),
                matches!(states[i], TurnState::Work | TurnState::Wait),
            ),
            ..shown.files
        },
        ..*shown
    };
    let Shown {
        files,
        layer,
        scale,
        clock,
        ..
    } = *shown;
    let transcript = detail.transcript();
    let turn = &turns[i];
    let next = turn_after(turns, i);
    let state = states[i];
    let range = turns::turn_range(turns, i, transcript.start, transcript.entries.len());
    let entries = range.clone().map(|r| &transcript.entries[r]);
    let first = transcript.start + range.as_ref().map_or(0, |r| r.start as u64);
    // A skill typed after "/" is the page's instruction; a command not listed as a skill ("/model") shows as it is.
    let typed = skills
        .zip(entries)
        .and_then(|(skills, entries)| typed_of(turn, entries, skills));
    let parts = entries.map(|e| turns::page_parts(e, &turn.uuid, typed.is_some()));
    let uses = skills
        .zip(entries)
        .map_or_else(Vec::new, |(skills, entries)| turns::skill_uses(entries, skills));
    // A slash or shell command shows its entries as they are.
    let as_is = parts.as_ref().is_some_and(|p| p.prompt.is_none());
    // What the turn before asked, which this one answers (gasho-web's `before`).
    let asked = turn_before(turns, i)
        .filter(|&j| turns::turn_state(&turns[j], false, SessionStatus::Unknown) == TurnState::Ask);
    let header = div()
        .debug_selector(|| "page-header".into())
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.))
        .mb_1()
        .child(
            div()
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(person_heading(i + 1, timestamp(turn.ts.as_deref(), clock))),
        )
        .when_some(asked, |b, asked| {
            let link = div()
                .id("page-asked")
                .debug_selector(|| "page-asked".into())
                .flex()
                .items_center()
                .min_h(px(28.))
                .text_size(px(13.))
                .text_color(rgb(SKY_300))
                .cursor_pointer()
                .hover_now(|b| b.underline())
                .child(i18n::text_with("turns-answers-ask", [("turn", i18n::plain(asked + 1))]));
            // Of this page alone: the one it goes to may have its own.
            let stop = detail.stops.stop(format!("page-asked-{i}"), cx);
            let go = act(cx, move |this, _, cx| this.go_page(asked, cx));
            b.child(stop.button(link, Some(go)).button_outline())
        });
    // The sizes given in px are as they are; those of Tailwind's scale are multiplied (gasho-web's `.chat-text`).
    let mut page = div()
        .flex()
        .flex_col()
        .text_size(chat_px(16., scale))
        .line_height(gpui::relative(1.8))
        .text_color(alpha(FOREGROUND(), 0xe6))
        .child(header);
    let answered = turns::answered_lines(
        shown.operations,
        &transcript.machine,
        &transcript.session_id,
        turn.ts.as_deref().and_then(parse_iso),
        next.and_then(|j| turns[j].ts.as_deref()).and_then(parse_iso),
    );
    // The answers sent from Gasho while it went on, under the instruction.
    let answered = (!answered.is_empty()).then(|| {
        div()
            .debug_selector(|| "page-answered".into())
            .mt(px(-12.))
            .mb_6()
            .flex()
            .flex_col()
            .gap(px(2.))
            .tw_text_xs_by(scale)
            .text_color(MUTED_FG())
            .children(answered.into_iter().enumerate().map(|(i, (at, text))| {
                let said = format!("{} {text}", clock.time_of_day(at));
                div().child((detail.text_picks).text_in(
                    Kind::Paragraph,
                    format!("page-answered-{}-{i}", turn.uuid),
                    said,
                ))
            }))
    });
    let (Some(entries), Some(parts), Some(range)) = (entries, parts, range) else {
        // Its entries are older than those loaded: they are read.
        let not_read = detail.not_read(Page::Older).filter(|_| detail.can_load_older());
        let retry_stop = detail.stops.stop(format!("page-retry-{i}"), cx);
        let retry = act(cx, |this, _, cx| {
            if let Screen::Connected(live) = &mut this.screen {
                live.load_page_shown();
            }
            cx.notify();
        });
        return page
            .child(
                div()
                    .mb_6()
                    .text_size(px(15.))
                    .text_color(alpha(FOREGROUND(), 0xb3))
                    .child(turn.prompt.clone()),
            )
            .children(answered)
            .child(match not_read {
                Some(error) => div()
                    .debug_selector(|| "page-failed".into())
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .text_size(px(13.))
                    .child(
                        div()
                            .debug_selector(|| "page-error".into())
                            .min_w_0()
                            .max_w_full()
                            .text_color(DESTRUCTIVE())
                            .child(NoPage::Failed(error.to_owned().into()).text()),
                    )
                    .child(
                        retry_stop
                            .button(
                                div()
                                    .id("page-retry")
                                    .debug_selector(|| "page-retry".into())
                                    .flex_none()
                                    .rounded_full()
                                    .border_1()
                                    .border_color(border())
                                    .px(px(10.))
                                    .py(px(2.))
                                    .tw_text_xs()
                                    .text_color(MUTED_FG())
                                    .cursor_pointer()
                                    .hover_now(|b| b.text_color(FOREGROUND()))
                                    .child(i18n::text("common-retry")),
                                Some(retry),
                            )
                            .button_outline(),
                    ),
                None => div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .tw_text_sm_by(scale)
                    .text_color(MUTED_FG())
                    .child(detail::place(
                        anim::spinner("page-loading", "loader-circle", 16., MUTED_FG()),
                        layer,
                    ))
                    .child(i18n::text("common-loading")),
            })
            .into_any_element();
    };
    // The entries' items, by their place in the whole transcript, but for those of the page's own parts.
    let items = |shown: &dyn Fn(usize) -> bool| -> Vec<AnyElement> {
        detail
            .transcript_cache
            .page_items(transcript, range.clone())
            .iter()
            .filter(|item| shown(item.entry()))
            .map(|item| {
                let number = first + item.entry() as u64;
                let files = detail::Files { skills: true, ..files };
                detail::render_item(item, number, entries, first, clock, detail, files, layer, scale, cx)
            })
            .collect()
    };
    // Nothing spaces what the person sent on a page (gasho-web's `SentText` in a plain block).
    let user = |key: &str, at: usize| {
        div().flex().flex_col().children(
            entries[at]
                .blocks
                .iter()
                .enumerate()
                .filter_map(|(b, block)| match block {
                    TranscriptBlock::Text { text, .. } => Some(detail::user_text(
                        &format!("{key}-{}-{b}", first + at as u64),
                        text,
                        true,
                        detail,
                        files,
                        Pixels::ZERO,
                        scale,
                        cx,
                    )),
                    TranscriptBlock::Image => Some(detail::image_mark(scale).into_any_element()),
                    _ => None,
                }),
        )
    };
    let added = parts.added.iter().map(|&at| {
        div()
            .mt(px(-12.))
            .mb_6()
            .text_size(px(15.))
            .text_color(alpha(FOREGROUND(), 0xb3))
            .child(div().tw_text_xs_by(scale).text_color(MUTED_FG()).child(
                match detail::time_of(&entries[at], clock) {
                    Some(at) => i18n::text_with("turns-added-at", [("time", at.into())]),
                    None => i18n::text("turns-added").into(),
                },
            ))
            .child(user("page-added", at))
    });
    if as_is {
        page = page
            .children(added)
            .children(answered)
            .child(div().flex().flex_col().gap_4().children(items(&|_| true)));
        // With no card of its own to be in, after them.
        if turn_after(turns, i).is_none() {
            page = page.children(trial::reply_card_end(shown.ends, |end| end.mt_4(), cx));
        }
    } else {
        page = page
            .child(
                div()
                    .debug_selector(|| "page-prompt".into())
                    .mb_6()
                    .text_size(px(15.))
                    .text_color(alpha(FOREGROUND(), 0xb3))
                    .child(match (&typed, parts.prompt) {
                        (Some(typed), _) => typed_skill(typed, scale).into_any_element(),
                        (None, Some(at)) => user("page-prompt", at).into_any_element(),
                        (None, None) => div().child(turn.prompt.clone()).into_any_element(),
                    }),
            )
            .children(added)
            .children(answered);
        if let Some(cards) = shown.cards {
            let page_of = PageOf {
                turns,
                i,
                state,
                parts: &parts,
                entries,
                first,
                uses: &uses,
            };
            return page
                .children(page_card(&page_of, cards, detail, shown, cx))
                .into_any_element();
        }
        page = match state {
            TurnState::Work => page.child(working_view(
                &parts,
                entries,
                &uses,
                skills.is_some(),
                layer,
                scale,
                clock,
            )),
            // What is asked is over the message box.
            TurnState::Wait => page,
            _ => {
                let mark = turn.title.as_ref().is_some_and(|t| t.by == "mark");
                page.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .mb_2()
                        .children(state.label().map(|label| state_badge(state, label)))
                        .children(
                            end_time(turn, clock).map(|end| div().text_size(px(13.)).text_color(MUTED_FG()).child(end)),
                        ),
                )
                .child(
                    div()
                        .mb_4()
                        .flex()
                        .items_baseline()
                        .gap(px(6.))
                        .text_size(chat_px(26., scale))
                        .line_height(gpui::relative(1.375))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if turn.title.is_some() {
                            FOREGROUND()
                        } else {
                            alpha(FOREGROUND(), 0x99)
                        })
                        .when(turn.title.as_ref().is_some_and(|t| t.by == "haiku"), |b| {
                            b.child(
                                div()
                                    // `text-[0.7em]`.
                                    .text_size(chat_px(26. * 0.7, scale))
                                    .text_color(MUTED_FG())
                                    .child("✦"),
                            )
                        })
                        .child((detail.text_picks).text_in(
                            Kind::Block,
                            format!("page-heading-{}", turn.uuid),
                            turns::heading_of(turn).to_owned(),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .children(answers(&parts, entries, first, mark, detail, files, layer, scale, cx)),
                )
                .when(!uses.is_empty(), |b| {
                    b.child(used_skills(&uses, i, detail, scale, clock, cx))
                })
                .when_some(next.filter(|_| state == TurnState::Ask), |b, next| {
                    b.child(answer_link(&turns[next], next, &answer_stop(i, detail, cx), scale, cx))
                })
            }
        };
        if parts.said > 0 || parts.tools > 0 {
            let steps = parts.steps.clone();
            page = page
                .child(
                    div()
                        .mt_5()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(13.))
                        .text_color(MUTED_FG())
                        .child(i18n::text_with(
                            "turns-steps-hidden",
                            [("said", i18n::plain(parts.said)), ("tools", i18n::plain(parts.tools))],
                        ))
                        .child(
                            div()
                                .id("page-steps")
                                .debug_selector(|| "page-steps".into())
                                .flex()
                                .items_center()
                                .min_h(px(36.))
                                .px_1()
                                .text_color(rgb(SKY_300))
                                .cursor_pointer()
                                .hover_now(|b| b.underline())
                                .on_click(cx.listener(|this, _, _, cx| this.toggle_steps(cx)))
                                .child(i18n::text(if detail.paging.steps_open {
                                    "turns-steps-hide"
                                } else {
                                    "turns-steps-show"
                                })),
                        ),
                )
                .when(detail.paging.steps_open, |b| {
                    b.child(
                        div()
                            .mt_1()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .px_4()
                            .py_3()
                            .rounded(px(RADIUS_LG))
                            .bg(alpha(SURFACE(), 0xb3))
                            .tw_text_sm_by(scale)
                            .children(items(&|entry| steps.contains(&entry))),
                    )
                });
        }
    }
    page.into_any_element()
}

/// The skill typed after "/" that began `turn`, of `entries`: the page's instruction.
fn typed_of<'a>(turn: &TranscriptTurn, entries: &[TranscriptEntry], skills: &'a [SkillInfo]) -> Option<SkillUse<'a>> {
    let first = entries.iter().find(|e| e.uuid == turn.uuid)?;
    turns::typed_skill(first, skills)
}

/// When a turn ended, and how many minutes it took (`15:07 · 40 分`).
fn end_time(turn: &TranscriptTurn, clock: &Clock) -> Option<String> {
    timestamp(turn.end_ts.as_deref(), clock).map(|end| match turns::minutes_of(turn) {
        Some(minutes) => i18n::text_with("turns-took", [("time", end.into()), ("minutes", i18n::plain(minutes))]),
        None => end,
    })
}

/// What the keys come by to the link of the page at `place` to its answer: of that page alone, as the one it goes to may
/// have its own.
fn answer_stop(place: usize, detail: &Detail, cx: &Context<Root>) -> Stop {
    detail.stops.stop(format!("page-answer-{place}"), cx)
}

/// The button to the page `at`, of the turn `next` that answers what the page asks (`AnswerLink`), which the keys come
/// to by `stop`.
fn answer_link(
    next: &TranscriptTurn,
    at: usize,
    stop: &Stop,
    scale: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let link = div()
        .id("page-answer")
        .debug_selector(|| "page-answer".into())
        .mt_4()
        .flex()
        .items_center()
        .gap_2()
        .max_w_full()
        .min_h(px(44.))
        .px(px(14.))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(rgb(SKY_900))
        .bg(alpha(SKY_950, 0x99))
        .tw_text_sm_by(scale)
        .text_color(rgb(SKY_200))
        .cursor_pointer()
        .hover_now(|b| b.bg(rgb(SKY_950)))
        .child(div().min_w_0().truncate().child(i18n::text_with(
            "turns-answered-by",
            [("prompt", next.prompt.as_str().into()), ("turn", i18n::plain(at + 1))],
        )))
        .child(icon("chevron-right", 14., rgb(SKY_200)));
    stop.button(link, Some(act(cx, move |this, _, cx| this.go_page(at, cx))))
        .button_outline()
}

/// A page's turn, its entries loaded.
struct PageOf<'a> {
    turns: &'a [TranscriptTurn],
    i: usize,
    state: TurnState,
    parts: &'a PageParts,
    entries: &'a [TranscriptEntry],
    /// The number of the first of `entries` in the whole conversation.
    first: u64,
    uses: &'a [SkillUse<'a>],
}

/// A page's answer in a card of Claude's reply (`PageReplyCard`), or what Claude does while it works on it; then the
/// subtasks and the skills it used, and the way to the page that answers what it asks.
fn page_card(
    page: &PageOf<'_>,
    cards: &CardsOf,
    detail: &Detail,
    shown: &Shown<'_>,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    let PageOf {
        turns,
        i,
        state,
        parts,
        entries,
        first,
        uses,
    } = *page;
    let turn = &turns[i];
    let live = state.live();
    // The latest turn's page, whatever post comes after it (gasho-web's `latestTurn`).
    let latest = turn_after(turns, i).is_none();
    let answered: Vec<usize> = parts.stops.iter().flatten().copied().collect();
    let mut card = reply_card::Turn {
        key: format!("page-{}", turn.index),
        of: reply_card::Of::Page { answers: &answered },
        entries,
        start: first,
        // A message the person wrote (not a skill or a command typed), sent again from the latest page.
        prompt: (parts.prompt.map(|at| &entries[at])).filter(|entry| entry.role == TranscriptRole::User),
        latest,
        at_work: live,
        label: state.label(),
        timestamp: end_time(turn, shown.clock),
        title: turn.title.as_ref(),
        carried: None,
        waiting: None,
    };
    let mut working = card.shows_working(cards);
    // The latest page goes on with the steps of the pages before (`pagesBefore`): their entries, as far as they are
    // loaded, oldest first. Their calls are as their results say in them or in this page. Over the agent's wait, the
    // card shows with the steps beside it, if some are not done.
    if latest && working {
        let transcript = detail.transcript();
        let mut before: Vec<&[TranscriptEntry]> = (i.saturating_sub(reply_card::CARRIED)..i)
            .rev()
            .map_while(|k| {
                turns::turn_range(turns, k, transcript.start, transcript.entries.len()).map(|r| &transcript.entries[r])
            })
            .collect();
        before.reverse();
        let results: Vec<&[TranscriptEntry]> = before.iter().copied().chain([entries]).collect();
        card.carried = reply_card::carried(
            before
                .iter()
                .map(|&entries| (reply_turns::page_steps(entries, &[], true), entries)),
            &results,
        );
        card.waiting = card.waiting_steps(cards);
        working = card.shows_working(cards);
    }
    // What Claude answered is in the card (`InCard`); what it waits on is in the card or under what it does.
    let files = if working {
        shown.files
    } else {
        detail::Files {
            in_card: true,
            ..shown.files
        }
    };
    let mark = turn.title.as_ref().is_some_and(|t| t.by == "mark");
    let body = if live || working {
        Vec::new()
    } else {
        answers(parts, entries, first, mark, detail, files, shown.layer, shown.scale, cx)
    };
    let drawn = reply_card::Drawn {
        cards,
        state: &detail.reply_cards,
        wide: shown.wide,
        layer: shown.layer,
        scale: shown.scale,
        clock: shown.clock,
        detail,
        files,
        pages: Some(reply_card::PagesBox {
            scroll: &detail.paging.scroll,
            under: shown.under,
        }),
        ends: Some(shown.ends),
    };
    let awaiting = cards.live.awaiting.is_some() && latest;
    let skills = (!uses.is_empty() && !live && !awaiting)
        .then(|| used_skills(uses, i, detail, shown.scale, shown.clock, cx).into_any_element());
    let link = turn_after(turns, i)
        .filter(|_| state == TurnState::Ask)
        .map(|next| answer_link(&turns[next], next, &answer_stop(i, detail, cx), shown.scale, cx).into_any_element());
    let subtasks = trial::used_subtasks(&card, &drawn, cx);
    [
        Some(reply_card::render(&card, body, &drawn, cx)),
        Some(detail.paging.reply_end.mark().into_any_element()),
        subtasks,
        skills,
        link,
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A page's answers, whole: Claude's answer before each place a Stop hook kept it going, then its last. `mark`: the
/// title was taken from the last answer's first line, which is left out. In a card (`files.in_card`), Claude's texts
/// are read as its cards read them.
#[allow(clippy::too_many_arguments)]
fn answers(
    parts: &PageParts,
    entries: &[TranscriptEntry],
    first: u64,
    mark: bool,
    detail: &Detail,
    files: detail::Files,
    layer: Option<&Slots>,
    scale: f32,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    let answer = |at: usize, mark: bool| {
        let text = texts(&entries[at]);
        let text = if mark { turns::without_mark_line(&text) } else { &text };
        let (blocks, look) = if files.in_card {
            (detail.transcript_cache.card_markdown(text), Look::Card)
        } else {
            (detail.transcript_cache.markdown(text), Look::Text)
        };
        let n = first + at as u64;
        div()
            .debug_selector(move || format!("page-answer-{n}"))
            .tw_text_sm_by(scale)
            .child(detail::reply_body(
                &format!("page-answer-{n}"),
                &blocks,
                look,
                detail,
                files,
                layer,
                scale,
                cx,
            ))
    };
    // The files Claude sent, as the conversation shows them; in a card, with why the call failed when it did (gasho-web
    // gives the card the results of the calls).
    let sent = |(at, b): (usize, usize)| {
        let TranscriptBlock::ToolUse {
            id, sent: Some(sent), ..
        } = &entries[at].blocks[b]
        else {
            return div().into_any_element();
        };
        let error = (files.in_card).then(|| sent_error(entries, id.as_deref())).flatten();
        let n = first + at as u64;
        div()
            .debug_selector(move || format!("page-sent-{n}"))
            .my_3()
            .child(detail::render_sent(
                &format!("page-sent-{n}-{b}"),
                sent,
                error.as_deref(),
                detail,
                files,
                layer,
                scale,
                cx,
            ))
            .into_any_element()
    };
    (parts.stops.iter())
        .flat_map(|stop| {
            [
                stop.map(|at| answer(at, false).into_any_element()),
                Some(
                    div()
                        .my_4()
                        .tw_text_xs_by(scale)
                        .text_color(MUTED_FG())
                        .child(i18n::text("turns-stop-hook"))
                        .into_any_element(),
                ),
            ]
            .into_iter()
            .flatten()
        })
        .chain(parts.sent.iter().map(|&at| sent(at)))
        .chain(parts.answer.map(|at| answer(at, mark).into_any_element()))
        .chain(parts.sent_after.iter().map(|&at| sent(at)))
        .collect()
}

/// Why the call `id` that sent files failed, when its result among `entries` says it did.
fn sent_error<'a>(entries: &'a [TranscriptEntry], id: Option<&str>) -> Option<Cow<'a, str>> {
    let id = id?;
    entries.iter().flat_map(|e| e.blocks.iter()).find_map(|b| match b {
        TranscriptBlock::ToolResult {
            tool_use_id: Some(of),
            content,
            is_error: true,
        } if of == id => Some(if content.is_empty() {
            i18n::text("conversation-no-reason")
        } else {
            content.as_str().into()
        }),
        _ => None,
    })
}

/// The words of a skill's purple box, and its edge while it is lit.
const SKILL_INK: Shade = Shade::new(0xcdbbff, 0x7008e7);
const SKILL_LIT: Shade = Shade::new(0x6d5aa8, 0xa684ff);

/// A skill's name in a small purple box; `book` puts a book before it.
fn skill_tag(name: &str, book: bool, scale: f32) -> Div {
    div()
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .gap(px(5.))
        .px_2()
        .py(px(1.))
        .rounded(px(6.))
        .border_1()
        .border_color(rgb(Shade::new(0x3d3160, 0xddd6ff)))
        .bg(rgb(Shade::new(0x1e1830, 0xf5f3ff)))
        .font_family(MONO)
        .text_size(chat_px(12., scale))
        // `leading-5`, a size of the spacing's, which the text's size does not change.
        .line_height(px(20.))
        .text_color(rgb(SKILL_INK))
        .when(book, |b| b.child(icon("book-open", 12., rgb(SKILL_INK))))
        .child(div().min_w_0().truncate().child(mono_text(name.to_owned())))
}

/// A page's instruction that is a skill typed after "/": its tag and arguments, and the start of what the skill does.
fn typed_skill(typed: &SkillUse, scale: f32) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(skill_tag(&typed.skill.name, true, scale))
                .when(!typed.args.is_empty(), |b| {
                    b.child(
                        div()
                            .min_w_0()
                            .text_color(alpha(FOREGROUND(), 0xd9))
                            .child(typed.args.clone()),
                    )
                }),
        )
        .children(
            typed
                .skill
                .description
                .clone()
                .filter(|d| !d.is_empty())
                .map(|description| {
                    div()
                        .mt(px(6.))
                        .line_clamp(2)
                        .text_ellipsis()
                        .tw_text_xs_by(scale)
                        .leading_relaxed()
                        .text_color(MUTED_FG())
                        .child(description)
                }),
        )
}

/// The skills used in the turn, in order, under what Claude is at (gasho-web's `SkillTrail`).
fn skill_trail(uses: &[SkillUse], scale: f32) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.))
        .tw_text_xs_by(scale)
        .text_color(MUTED_FG())
        .child(div().mr(px(2.)).child(i18n::text("turns-skills-used")))
        .children(uses.iter().enumerate().flat_map(|(i, u)| {
            [
                (i > 0).then(|| icon("chevron-right", 12., MUTED_FG()).into_any_element()),
                Some(skill_tag(&u.skill.name, false, scale).into_any_element()),
            ]
            .into_iter()
            .flatten()
        }))
}

/// Under the answer of the page at `place`: the skills used, in order; the one pressed tells what it does, when and how
/// it was used (gasho-web's `UsedSkills`).
fn used_skills(
    uses: &[SkillUse],
    place: usize,
    detail: &Detail,
    scale: f32,
    clock: &Clock,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let open = detail.paging.skill_open.filter(|&(at, _)| at == place).map(|(_, k)| k);
    let shown = open.and_then(|k| uses.get(k));
    div()
        .mt_4()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(6.))
                .tw_text_xs_by(scale)
                .text_color(MUTED_FG())
                .child(div().mr(px(2.)).child(i18n::text("turns-skills-used")))
                .children(uses.iter().enumerate().map(|(k, u)| {
                    let tag = skill_tag(&u.skill.name, false, scale).id(("used-skill-tag", k));
                    let tag = if open == Some(k) {
                        tag.border_color(rgb(SKILL_LIT)).bg(rgb(Shade::new(0x2d2448, 0xede9fe)))
                    } else {
                        tag
                    };
                    let button = div()
                        .id(("used-skill", k))
                        .debug_selector(move || format!("used-skill-{k}"))
                        .flex()
                        .min_h(px(32.))
                        .max_w_full()
                        .items_center()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .child(tag.hover_now(|b| b.border_color(rgb(SKILL_LIT))));
                    let stop = detail.stops.stop(format!("used-skill-{place}-{k}"), cx);
                    stop.button(
                        button,
                        Some(act(cx, move |this, _, cx| this.toggle_skill(place, k, cx))),
                    )
                })),
        )
        .children(shown.map(|u| {
            div()
                .debug_selector(|| "used-skill-details".into())
                .mt_1()
                .px_3()
                .py(px(10.))
                .rounded(px(10.))
                .border_1()
                .border_color(rgb(Shade::new(0x2f2f36, 0xe5e5e5)))
                .bg(rgb(Shade::new(0x141417, 0xffffff)))
                // `shadow-[0_8px_24px_rgba(0,0,0,0.45)]`.
                .shadow(vec![css_shadow(0., 8., 24., 0., shadow(rgba(0x00000073)))])
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x_2()
                        .child(
                            div()
                                .font_family(MONO)
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(SKILL_INK))
                                .child(mono_text(u.skill.name.clone())),
                        )
                        .child(
                            div()
                                .tw_text_xs_by(scale)
                                .text_color(MUTED_FG())
                                .child(used_by(u, clock)),
                        ),
                )
                .children(
                    u.skill
                        .description
                        .clone()
                        .filter(|d| !d.is_empty())
                        .map(|description| {
                            div()
                                .mt(px(6.))
                                .tw_text_xs_by(scale)
                                .leading_relaxed()
                                .text_color(alpha(FOREGROUND(), 0xcc))
                                .child(description)
                        }),
                )
                .child(
                    div()
                        .mt(px(6.))
                        .flex()
                        .flex_wrap()
                        .items_baseline()
                        .gap_x(px(3.))
                        .tw_text_xs_by(scale)
                        .text_color(MUTED_FG())
                        .when(!u.args.is_empty(), |b| {
                            b.child(i18n::text("turns-skill-args"))
                                .child(
                                    div()
                                        .font_family(MONO)
                                        .text_color(alpha(FOREGROUND(), 0xcc))
                                        .child(mono_text(u.args.clone())),
                                )
                                .child("·")
                        })
                        .child(i18n::text_with("turns-skill-tools", [("count", i18n::plain(u.tools))])),
                )
        }))
}

/// The latest page while Claude works: which tool it runs, until its answer comes; the skill it runs, once it has
/// run one, and the skills used so far. `tags`: a call of a skill shows the skill, not its input.
fn working_view(
    parts: &PageParts,
    entries: &[TranscriptEntry],
    uses: &[SkillUse],
    tags: bool,
    layer: Option<&Slots>,
    scale: f32,
    clock: &Clock,
) -> impl IntoElement + use<> {
    let tool = working_tool(parts, entries, tags);
    let current = uses.last().filter(|u| u.by == SkillBy::Claude);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .py(px(14.))
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(alpha(AMBER_900, 0x80))
                .bg(SURFACE())
                .child(detail::place(
                    anim::spinner("page-working", "loader-circle", 20., rgb(AMBER_400)).reduced_to(0.),
                    layer,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(AMBER_400))
                                .child(if parts.tools > 0 {
                                    i18n::text_with("turns-working-tool", [("call", i18n::plain(parts.tools))])
                                } else {
                                    i18n::text("turns-state-working").into_owned()
                                }),
                        )
                        .children(current.map(|current| {
                            let (before, after) = using(current, clock);
                            // The row's gap is in the place of the spaces around the tag.
                            let words = |words: &str| {
                                let words = words.trim();
                                (!words.is_empty()).then(|| div().flex_none().child(words.to_owned()))
                            };
                            div()
                                .mt(px(6.))
                                .flex()
                                .min_w_0()
                                .items_center()
                                .gap_2()
                                .tw_text_xs_by(scale)
                                .text_color(MUTED_FG())
                                .children(words(&before))
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex()
                                        .child(skill_tag(&current.skill.name, true, scale)),
                                )
                                .children(words(&after))
                        }))
                        .children(tool.map(|tool| {
                            div()
                                .when(current.is_some(), |b| b.mt(px(6.)))
                                .truncate()
                                .font_family(MONO)
                                .tw_text_sm_by(scale)
                                .text_color(alpha(FOREGROUND(), 0xe6))
                                .child(tool)
                        })),
                ),
        )
        .when(current.is_some(), |b| {
            b.child(div().mt_3().child(skill_trail(uses, scale)))
        })
        .child(
            div()
                .mt(px(14.))
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(i18n::text("turns-answer-comes")),
        )
}

/// What the latest tool call of the work does, as the page Claude works on says it: with `tags`, a call of a skill is
/// the skill; else what the working server said it does, or what its input works on.
fn working_tool(parts: &PageParts, entries: &[TranscriptEntry], tags: bool) -> Option<String> {
    let (entry, block) = parts.last_tool?;
    let TranscriptBlock::ToolUse {
        name, input, summary, ..
    } = &entries[entry].blocks[block]
    else {
        return None;
    };
    turns::plan_line(name)
        .map(Cow::into_owned)
        .or_else(|| tags.then(|| turns::skill_line(name, input)).flatten())
        .or_else(|| summary.clone())
        .or_else(|| Some(detail::tool_summary(input).into_owned()))
}

/// Before and after the tag of the skill Claude is at: that it uses it, and since when (gasho-web's `CurrentSkill`).
fn using(current: &SkillUse, clock: &Clock) -> (String, String) {
    match timestamp(current.ts.as_deref(), clock) {
        Some(at) => i18n::around("turns-skill-using-since", "skill", [("time", at.into())]),
        None => i18n::around("turns-skill-using", "skill", []),
    }
}

/// Who used a skill, and when, in its details.
fn used_by(u: &SkillUse, clock: &Clock) -> String {
    let by = i18n::text(match u.by {
        SkillBy::Person => "turns-skill-by-person",
        SkillBy::Claude => "turns-skill-by-claude",
    });
    match timestamp(u.ts.as_deref(), clock) {
        Some(at) => i18n::in_a_row([at.as_str(), &by]),
        None => by.into(),
    }
}

/// A turn's tick: a bar of its state's color, for a turn that asks too (a dot is wider than a tick's place among many
/// turns, 4rtofl/Gasho.Epic#1056); the page shown is taller, ringed. It pulses while its turn works or waits
/// ([`tick_pulses`]). `name`, `i`: its id, and its debug selector `{name}-{i}`.
fn tick_mark(
    (name, i): (&'static str, usize),
    state: TurnState,
    current: bool,
    width: f32,
    layer: Option<&Slots>,
) -> AnyElement {
    let (w, h) = tick_size(width, current);
    let mark = move || {
        div()
            .debug_selector(move || format!("{name}-{i}"))
            .flex_none()
            .w(px(w))
            .h(px(h))
            .rounded(px(TICK_RADIUS))
            .bg(rgb(turn_color(state)))
    };
    if current {
        return ringed(mark(), w, h, TICK_RADIUS).into_any_element();
    }
    if tick_pulses(state, current) {
        detail::place(anim::pulse((name, i), 0.7, mark), layer)
    } else {
        mark().opacity(0.7).into_any_element()
    }
}

/// How wide and high a turn's tick is drawn in a place `width` wide (gasho-web's `TickMark`): `width - 4`, from 2 to
/// 6px, by 14px, or 24px for the page shown.
fn tick_size(width: f32, current: bool) -> (f32, f32) {
    ((width - 4.).clamp(2., 6.), if current { 24. } else { 14. })
}

/// How round a tick's corners are (`border-radius: 2px`).
const TICK_RADIUS: f32 = 2.;

/// The page shown's tick in its ring (`box-shadow: 0 0 0 2px surface, 0 0 0 3px #ededed`): out of the room it takes,
/// as a shadow is.
fn ringed(mark: Div, w: f32, h: f32, radius: f32) -> Div {
    let around = |by: f32| {
        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .w(px(w + 2. * by))
            .h(px(h + 2. * by))
            .rounded(px(radius + by))
    };
    around(RING)
        .debug_selector(|| "tick-ring".into())
        .m(px(-RING))
        .bg(rgb(Shade::new(0xededed, 0x171717)))
        .child(around(RING - 1.).bg(SURFACE()).child(mark))
}

/// How far the page shown's ring goes out of its tick: the surface's 2px, then the ring's 1px.
const RING: f32 = 3.;

/// Whether a turn's tick pulses (`animate-pulse`): while the turn works or waits, but for the page shown.
fn tick_pulses(state: TurnState, current: bool) -> bool {
    matches!(state, TurnState::Work | TurnState::Wait | TurnState::Posting) && !current
}

fn arrow(
    id: &'static str,
    name: &'static str,
    to: Option<usize>,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let button = div()
        .id(id)
        .flex_none()
        .w(px(36.))
        .h(px(44.))
        .flex()
        .items_center()
        .justify_center()
        .when(to.is_some(), |b| b.cursor_pointer())
        // `hover:text-foreground` with `disabled:opacity-30`: a button that goes nowhere brightens too.
        .when(to.is_none(), |b| b.opacity(0.3))
        .child(icon(name, 18., alpha(FOREGROUND(), 0xbf)).group_hover_now(id, lit))
        .hover_group(id);
    let go = to.map(|to| act(cx, move |this, _, cx| this.go_page(to, cx)));
    detail.over.stop(id, cx).button(button, go).button_outline()
}

/// `hover:text-foreground`.
fn lit(style: StyleRefinement) -> StyleRefinement {
    style.text_color(FOREGROUND())
}

/// How far below its place the preview of a tick's turn comes up from (gasho-web's `y: 6`).
const PREVIEW_RISE: f32 = 6.;

/// The preview of a tick's turn coming up over the ticks (`TickPreview`): from transparent and [`PREVIEW_RISE`] lower,
/// on [`Spring::PAGE_PREVIEW`]. framer-motion runs each value on a spring of its own, which comes to rest over the
/// opacity's 1 later than over the 6px.
#[derive(Clone, Copy, Debug)]
struct PreviewRise {
    opacity: SpringRun,
    rise: SpringRun,
}

impl PreviewRise {
    fn new() -> Self {
        Self {
            opacity: Spring::PAGE_PREVIEW.run(1.),
            rise: Spring::PAGE_PREVIEW.run(PREVIEW_RISE),
        }
    }

    fn duration(self) -> Duration {
        self.opacity.duration().max(self.rise.duration())
    }

    /// gpui's animation of it, linear: [`Self::at`] gives its delta the springs' curves.
    fn animation(self) -> Animation {
        Animation::new(self.duration())
    }

    /// How opaque the preview is `delta` of the way through its animation, and how far below its place.
    fn at(self, delta: f32) -> (f32, f32) {
        let secs = delta * self.duration().as_secs_f32();
        let along = |run: SpringRun| run.at(secs / run.duration().as_secs_f32());
        // CSS holds an opacity to 1, which the spring goes a little past.
        (along(self.opacity).min(1.), PREVIEW_RISE * (1. - along(self.rise)))
    }
}

/// The turns the ticks show, with their states, and how many instructions wait to begin turns of their own.
struct Ticked<'a> {
    turns: &'a [TranscriptTurn],
    states: &'a [TurnState],
    queued_next: usize,
}

/// The last line of a tick's preview (`TickPreview`): what the person wrote, or a post's event as it is.
fn preview_prompt(turn: &TranscriptTurn) -> String {
    if is_post(turn) {
        turn.prompt.clone()
    } else {
        i18n::text_with("turns-preview-prompt", [("prompt", turn.prompt.as_str().into())])
    }
}

/// The first line of the preview of turn `i` (`TickPreview`): its number and state, and from when to when it went.
fn preview_line(turn: &TranscriptTurn, i: usize, state: TurnState, clock: &Clock) -> String {
    let from = timestamp(turn.ts.as_deref(), clock).unwrap_or_default();
    let to = timestamp(turn.end_ts.as_deref(), clock).unwrap_or_else(|| "…".to_owned());
    let times = [("turn", i18n::plain(i + 1)), ("from", from.into()), ("to", to.into())];
    match state.label() {
        Some(label) => i18n::text_with(
            "turns-preview-state",
            times.into_iter().chain([("state", label.into())]),
        ),
        None => i18n::text_with("turns-preview", times),
    }
}

/// The ticks (a thin bar while the window is narrow), the page's number, ‹ › and the list, over the message box.
fn controls(
    ticked: &Ticked<'_>,
    detail: &Detail,
    query: Entity<TextInput>,
    narrow: bool,
    layer: Option<&Slots>,
    clock: &Clock,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let Ticked {
        turns,
        states,
        queued_next,
    } = *ticked;
    let paging = &detail.paging;
    let count = turns.len();
    let cur = paging.current(count);
    let from = count.saturating_sub(turns::MAX_TICKS);
    let width = turns::tick_width(count - from + queued_next);
    // Where tick `i` was drawn: in its place among what the row holds, after 前の N 件 when there is that, at the end
    // of its place (a gap before it is in its place too).
    // The tick under the pointer may have just scrolled out of the row as a turn came: until the pointer's next tick
    // is told, it has no place.
    let tick_at = |i: usize| {
        let place = i.checked_sub(from)? + usize::from(from > 0);
        paging.ticks_drawn.borrow().get(place).map(|bounds| {
            let center = bounds.right() - px(width / 2.);
            (center, bounds.top())
        })
    };
    let preview = paging.hover.filter(|_| !narrow).and_then(|i| {
        let turn = turns.get(i)?;
        let state = states[i];
        let (center, top) = tick_at(i)?;
        let rise = PreviewRise::new();
        // Above its tick, 8px off the window's sides (`left`: between 8 and the window's width less 288), over the
        // moving parts of the page, which are drawn over the conversation.
        Some(deferred(
            anchored()
                .position(point(center - px(140.), top - px(8.)))
                .anchor(Anchor::BottomLeft)
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .debug_selector(|| "tick-preview".into())
                        .relative()
                        .w(px(280.))
                        .px(px(14.))
                        .py_3()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(overlay(0x1a))
                        .bg(NEUTRAL_900())
                        .shadow(TwShadow::Xl.layers())
                        .child(
                            div()
                                .mb_1()
                                .tw_text_xs()
                                .text_color(rgb(turn_color(state)))
                                .child(preview_line(turn, i, state, clock)),
                        )
                        .child(
                            div()
                                .mb_1()
                                .tw_text_sm()
                                .line_height(gpui::relative(1.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(FOREGROUND())
                                .child(turns::heading_of(turn).to_owned()),
                        )
                        .child(
                            div()
                                .tw_text_xs()
                                .line_height(gpui::relative(1.5))
                                .text_color(MUTED_ON_GRAY())
                                .line_clamp(2)
                                .text_ellipsis()
                                .child(preview_prompt(turn)),
                        )
                        // It comes up as the pointer comes onto the ticks, and stays up from one tick to the next.
                        .with_animation("tick-preview", rise.animation(), move |preview, delta| {
                            let (opacity, below) = rise.at(delta);
                            preview.top(px(below)).opacity(opacity)
                        }),
                ),
        ))
    });
    let row = if narrow {
        // A phone's row: a thin bar of the turns' states, the page shown brighter.
        div()
            .debug_selector(|| "ticks-bar".into())
            .flex()
            .flex_1()
            .min_w_0()
            .h(px(4.))
            .gap(px(1.))
            .rounded_full()
            .overflow_hidden()
            .children(states[from..].iter().enumerate().map(|(k, state)| {
                div()
                    .h_full()
                    .flex_1()
                    .min_w(px(1.))
                    .bg(rgb(turn_color(*state)))
                    .opacity(if from + k == cur { 1. } else { 0.35 })
            }))
            .into_any_element()
    } else {
        let drawn = paging.ticks_drawn.clone();
        div()
            .on_children_prepainted(move |bounds, _, _| *drawn.borrow_mut() = bounds)
            .id("ticks")
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .justify_end()
            .overflow_hidden()
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if !*hovered {
                    this.hover_tick(None, cx);
                }
            }))
            .when(from > 0, |b| {
                let more = div()
                    .id("ticks-more")
                    .debug_selector(|| "ticks-more".into())
                    .mr_auto()
                    .flex_none()
                    .px(px(6.))
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .cursor_pointer()
                    .hover_now(|b| b.text_color(FOREGROUND()))
                    .child(i18n::text_with("turns-earlier", [("count", from.into())]));
                let open = act(cx, |this, window, cx| this.open_turn_list(window, cx));
                b.child(
                    detail
                        .over
                        .stop("ticks-more", cx)
                        .button(more, Some(open))
                        .button_outline(),
                )
            })
            .children((from..count).map(|i| {
                let gap = i > from && turns::gap_before(turns, i).is_some();
                let tick = div()
                    .id(("tick", i))
                    .debug_selector(move || format!("tick-{i}"))
                    .w(px(width))
                    .h(px(44.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.hover_tick(Some(i), cx);
                        }
                    }))
                    .child(tick_mark(("tick-mark", i), states[i], i == cur, width, layer));
                let stop = detail.over.stop(format!("tick-{i}"), cx);
                let go = act(cx, move |this, _, cx| this.go_page(i, cx));
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .when(gap, |b| b.child(div().w(px(if width >= 8. { 12. } else { 8. }))))
                    .child(stop.button(tick, Some(go)).button_outline())
            }))
            // What waits to begin turns of its own, dashed.
            .children((0..queued_next).map(|k| {
                div()
                    .debug_selector(move || format!("tick-queued-{k}"))
                    .flex_none()
                    .w(px(width))
                    .h(px(44.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .w(px((width - 4.).clamp(3., 7.)))
                            .h(px(13.))
                            .rounded(px(2.))
                            .border(px(1.5))
                            .border_dashed()
                            .border_color(NEUTRAL_400()),
                    )
            }))
            .into_any_element()
    };
    let list_color = if paging.list_open {
        FOREGROUND()
    } else {
        alpha(FOREGROUND(), 0xbf)
    };
    let toggle = div()
        .id("turn-list-toggle")
        .debug_selector(|| "turn-list-toggle".into())
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(44.))
        .px(px(10.))
        .text_size(px(13.))
        .text_color(list_color)
        .cursor_pointer()
        // In the text's color (`currentColor`), as it brightens under the pointer.
        .child(icon("list", 16., list_color).group_hover_now("turn-list-toggle", lit))
        .child(i18n::text("turns-list"))
        .hover_group("turn-list-toggle")
        .hover_now(lit);
    let toggle_stop = detail.over.stop("turn-list-toggle", cx);
    div()
        .relative()
        .flex()
        .flex_col()
        .children(preview)
        // While narrow, it is a sheet over the window ([`turn_sheet`]).
        .when(paging.list_open && !narrow, |b| {
            b.child(turn_list(turns, states, detail, query, layer, clock, cx))
        })
        .child(
            div()
                .debug_selector(|| "page-controls".into())
                .flex()
                .items_center()
                .gap(px(2.))
                .px(px(6.))
                .border_b_1()
                .border_color(overlay(0x0f))
                .child(arrow("page-prev", "chevron-left", cur.checked_sub(1), detail, cx))
                .child(row)
                .child(
                    div()
                        .flex_none()
                        .min_w(px(56.))
                        .flex()
                        .justify_center()
                        .text_size(px(13.))
                        .tabular_nums()
                        .text_color(alpha(FOREGROUND(), 0xcc))
                        .child(format!("{} / {count}", cur + 1)),
                )
                .child(arrow(
                    "page-next",
                    "chevron-right",
                    (cur + 1 < count).then_some(cur + 1),
                    detail,
                    cx,
                ))
                .child(div().flex_none().mx_1().w(px(1.)).h(px(20.)).bg(overlay(0x1a)))
                .child(
                    toggle_stop
                        .button(
                            toggle,
                            Some(act(cx, |this, window, cx| this.toggle_turn_list(window, cx))),
                        )
                        .button_outline(),
                ),
        )
}

/// The list of the turns as a sheet up from the bottom of a narrow window, over a backdrop that closes it as it is
/// pressed (gasho-web's `PhoneSheet`): drawn while it shows and while it goes. Pressed, it is dragged down, and let go
/// 80px down, closes.
pub(super) fn turn_sheet(
    live: &Live,
    query: &Entity<TextInput>,
    layer: &Slots,
    window: &mut Window,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let detail = live.detail.as_ref()?;
    let sheet = &detail.paging.sheet;
    let now = cx.background_executor().now();
    let moving = sheet.moving(now);
    if !sheet.open && !moving {
        return None;
    }
    let pages = live.pages().filter(|pages| !pages.turns.is_empty())?;
    if moving {
        window.request_animation_frame();
    }
    let states = pages.states(live.open_status());
    // The list shows the times of day only, which a later time does not change.
    let clock = Clock::new(now_ms());
    let list = turn_list(&pages.turns, &states, detail, query.clone(), Some(layer), &clock, cx);
    let most = super::touch::room(window).height * 0.75;
    // `y: "100%"`, of its own height as it was laid out last; before that, of the most it can be, which is below the
    // window too.
    let down = sheet.tall.get().unwrap_or(most) * sheet.down.value(now) + px(sheet.pulled.value(now));
    let tall = sheet.tall.clone();
    Some(
        div()
            .id("turn-sheet-over")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                this.drag_turn_sheet(event, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &MouseUpEvent, window, cx| {
                    this.let_go_turn_sheet(event.position, window, cx);
                }),
            )
            .child(super::touch::to_edges(
                div()
                    .id("turn-sheet-backdrop")
                    .debug_selector(|| "turn-sheet-backdrop".into())
                    .absolute()
                    .inset_0()
                    .bg(rgba(super::dialogs::BACKDROP))
                    .opacity(sheet.shade.value(now))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| this.close_turn_list(window, cx)),
                    ),
                px(0.),
            ))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .on_children_prepainted(move |bounds, _, _| tall.set(bounds.first().map(|b| b.size.height)))
                    .child(
                        div()
                            .id("turn-sheet")
                            .debug_selector(|| "turn-sheet".into())
                            .relative()
                            .top(down)
                            .flex()
                            .flex_col()
                            .max_h(most)
                            .rounded_t(px(RADIUS_2XL))
                            .border_t_1()
                            .border_color(overlay(0x1a))
                            .bg(SURFACE())
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                    if let Some(detail) = this.detail_mut() {
                                        detail.paging.sheet.grab = Some((event.position, false));
                                    }
                                    // Not the backdrop under it.
                                    cx.stop_propagation();
                                }),
                            )
                            .child(
                                div()
                                    .debug_selector(|| "turn-sheet-handle".into())
                                    .flex_none()
                                    .mx_auto()
                                    .mt_2()
                                    .h_1()
                                    .w(px(40.))
                                    .rounded_full()
                                    .bg(overlay(0x33)),
                            )
                            .child(list),
                    ),
            )
            .into_any_element(),
    )
}

/// Above `turn` in the list, the pause after it until `next` began.
fn gap_line(turn: &TranscriptTurn, next: &TranscriptTurn, clock: &Clock) -> String {
    let from = timestamp(turn.end_ts.as_deref().or(turn.ts.as_deref()), clock).unwrap_or_default();
    let to = timestamp(next.ts.as_deref(), clock).unwrap_or_default();
    i18n::text_with("turns-list-gap", [("from", from.into()), ("to", to.into())])
}

/// The list of the turns, newest first, narrowed by what is typed in its field.
fn turn_list(
    turns: &[TranscriptTurn],
    states: &[TurnState],
    detail: &Detail,
    query: Entity<TextInput>,
    layer: Option<&Slots>,
    clock: &Clock,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let paging = &detail.paging;
    let typed = query.read(cx).text().trim().to_owned();
    let rows = turns::listed(turns, &typed);
    let cur = paging.current(turns.len());
    let count = if typed.is_empty() {
        i18n::text_with("turns-list-all", [("count", i18n::plain(turns.len()))])
    } else {
        i18n::text_with("turns-list-found", [("count", i18n::plain(rows.len()))])
    };
    let empty = rows.is_empty();
    div()
        .flex()
        .flex_col()
        .max_h(px(360.))
        .min_h_0()
        .border_b_1()
        .border_color(overlay(0x0f))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .px_3()
                .pt(px(10.))
                .pb_2()
                .child(div().flex_1().min_w_0().child(query))
                .child(div().flex_none().tw_text_xs().text_color(MUTED_FG()).child(count)),
        )
        .child(
            div()
                .id("turn-list")
                .track_scroll(&paging.list_scroll)
                .flex_1()
                .min_h_0()
                .scroll_down()
                .px(px(6.))
                .pb_2()
                .children(rows.into_iter().map(|i| {
                    let turn = &turns[i];
                    let state = states[i];
                    let gap = typed.is_empty() && turns::gap_before(turns, i + 1).is_some();
                    let stop = (detail.over).stop_in(format!("turn-row-{i}"), &paging.list_scroll, cx);
                    let pick = act(cx, move |this, window, cx| {
                        this.go_page(i, cx);
                        window.focus(&this.focus(INPUT, cx), cx);
                    });
                    div()
                        .when(gap, |b| {
                            b.child(
                                div()
                                    .debug_selector(move || format!("turn-gap-{i}"))
                                    .mx_3()
                                    .mt_2()
                                    .mb_1()
                                    .tw_text_xs()
                                    .text_color(MUTED_FG())
                                    .child(gap_line(turn, &turns[i + 1], clock)),
                            )
                        })
                        .child(
                            stop.button(
                                div()
                                    .id(("turn-row", i))
                                    .flex()
                                    .items_center()
                                    .gap(px(10.))
                                    .min_h(px(48.))
                                    .px(px(10.))
                                    .py(px(6.))
                                    .rounded(px(RADIUS_LG))
                                    .cursor_pointer()
                                    .when(i == cur, |b| b.bg(selected_bg(overlay(0x0f))))
                                    .hover_now(move |b| if i != cur { b.bg(row_hover_bg(overlay(0x0a))) } else { b })
                                    .child(
                                        div()
                                            .flex_none()
                                            .w(px(24.))
                                            .flex()
                                            .justify_end()
                                            .font_family(MONO)
                                            .tw_text_xs()
                                            .text_color(MUTED_ON_GRAY())
                                            .child((i + 1).to_string()),
                                    )
                                    .child(div().flex_none().w(px(12.)).flex().justify_center().child(tick_mark(
                                        ("listed-tick-mark", i),
                                        state,
                                        false,
                                        8.,
                                        layer,
                                    )))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .truncate()
                                                    .tw_text_sm()
                                                    .text_color({
                                                        let title = if turn.title.is_some() {
                                                            FOREGROUND()
                                                        } else {
                                                            alpha(FOREGROUND(), 0x99)
                                                        };
                                                        if i == cur { selected_fg(title) } else { title }
                                                    })
                                                    .child(turns::heading_of(turn).to_owned()),
                                            )
                                            .child(
                                                div()
                                                    .truncate()
                                                    .tw_text_xs()
                                                    .text_color(MUTED_ON_GRAY())
                                                    .child(turn.prompt.clone()),
                                            ),
                                    )
                                    .when_some(state.label().filter(|_| state != TurnState::Done), |b, label| {
                                        b.child(
                                            div()
                                                .flex_none()
                                                .px_2()
                                                .rounded_full()
                                                .tw_text_xs()
                                                .text_color(rgb(turn_color(state)))
                                                .bg(alpha(turn_color(state), 0x1f))
                                                .child(label),
                                        )
                                    })
                                    .children(timestamp(turn.ts.as_deref(), clock).map(|at| {
                                        div().flex_none().tw_text_xs().text_color(MUTED_ON_GRAY()).child(at)
                                    })),
                                Some(pick),
                            )
                            .button_outline(),
                        )
                }))
                .when(empty, |b| {
                    b.child(
                        div()
                            .mx_3()
                            .my_4()
                            .text_size(px(13.))
                            .text_color(MUTED_FG())
                            .child(i18n::text("turns-list-none")),
                    )
                })
                .scrollbars()
                .handle(&paging.list_scroll),
        )
}

#[cfg(test)]
mod tests {
    use gasho_gpui::motion::ease;

    use super::*;

    const MS: Duration = Duration::from_millis(1);

    // The parent's 「`post:` のページの目盛りの見本を Web と同じにする」 (gasho-web's `TickPreview`): a post's says the
    // event it ran on as it is, not as what the person wrote.
    #[test]
    fn a_tick_s_preview_says_what_the_person_wrote_and_a_post_s_event_as_it_is() {
        let turn = |uuid: &str| TranscriptTurn {
            index: 0,
            uuid: uuid.into(),
            ts: None,
            prompt: "直して".into(),
            end_ts: None,
            answer: None,
            title: None,
        };
        assert_eq!(preview_prompt(&turn("u1")), "あなた: 直して");
        assert_eq!(preview_prompt(&turn("post:p1")), "直して");
    }

    // gasho-web's `TickPreview` and `TurnList`: from when to when a turn went, and the pause after it.
    #[test]
    fn a_turn_s_preview_and_the_pause_after_it_say_their_times() {
        let clock = Clock::new(now_ms());
        let time = |ts: &str| clock.time_of_day(parse_iso(ts).unwrap());
        let turn: TranscriptTurn = serde_json::from_value(serde_json::json!({
            "index": 0, "uuid": "a", "prompt": "直して",
            "ts": "2026-12-13T03:00:00Z", "endTs": "2026-12-13T03:40:00Z"
        }))
        .unwrap();
        let (from, to) = (time("2026-12-13T03:00:00Z"), time("2026-12-13T03:40:00Z"));
        assert_eq!(
            preview_line(&turn, 0, TurnState::Done, &clock),
            format!("1 件目 · 完了 · {from} → {to}")
        );
        // One whose state is not known, as it is.
        assert_eq!(
            preview_line(&turn, 0, TurnState::None, &clock),
            format!("1 件目 · {from} → {to}")
        );
        assert_eq!(
            preview_line(&turn, 2, TurnState::Ask, &clock),
            format!("3 件目 · 確認 · {from} → {to}")
        );
        let working = TranscriptTurn {
            end_ts: None,
            ..turn.clone()
        };
        assert_eq!(
            preview_line(&working, 0, TurnState::Work, &clock),
            format!("1 件目 · 作業中 · {from} → …")
        );

        let next = TranscriptTurn {
            ts: Some("2026-12-13T05:00:00Z".into()),
            ..turn.clone()
        };
        let later = time("2026-12-13T05:00:00Z");
        assert_eq!(
            gap_line(&turn, &next, &clock),
            format!("— {to} から {later} まで空いています")
        );
        // A turn that did not end: from when it began.
        assert_eq!(
            gap_line(&working, &next, &clock),
            format!("— {from} から {later} まで空いています")
        );
    }

    // gasho-web's `SessionPages` before it has a page: why, as the pages say it.
    #[test]
    fn the_pages_say_why_they_have_no_page_yet() {
        let mut detail = Detail::new("m1", "s1", false);
        assert_eq!(no_page(&detail, false), NoPage::Offline);
        assert_eq!(NoPage::Offline.text(), "", "the note over the message box says it");
        assert_eq!(no_page(&detail, true), NoPage::Loading);
        detail.set_awaited(Page::Latest);
        assert_eq!(no_page(&detail, false), NoPage::Loading, "asked for, offline or not");
        assert_eq!(NoPage::Loading.text(), "読み込み中…");

        detail.set_not_read(Page::Latest, "見つかりません");
        assert_eq!(no_page(&detail, true), NoPage::Failed("見つかりません".into()));
        detail.set_awaited(Page::Latest);
        assert_eq!(no_page(&detail, true), NoPage::Loading, "asked for again");
        assert_eq!(
            NoPage::Failed("見つかりません".into()).text(),
            "会話を読み込めませんでした：見つかりません"
        );

        detail.transcript_mut().turns = Some(Vec::new());
        assert_eq!(no_page(&detail, true), NoPage::Empty);
        assert_eq!(NoPage::Empty.text(), "まだ会話がありません");
    }

    // gasho-web's `WorkingView`: `(skillLines && skillLine(tool)) || (tool.summary ?? toolSummary(tool.input))`.
    #[test]
    fn the_tool_claude_runs_is_said_by_its_summary_or_by_what_its_input_works_on() {
        let call = |name: &str, input: &str, summary: Option<&str>| {
            let entries: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
                {"uuid": "p", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
                {"uuid": "c", "role": "assistant", "blocks": [
                    {"type": "tool_use", "name": name, "input": input, "summary": summary}
                ]}
            ]))
            .unwrap();
            let parts = turns::page_parts(&entries, "p", false);
            (
                working_tool(&parts, &entries, false),
                working_tool(&parts, &entries, true),
            )
        };
        let ls = |s: &str| Some(s.to_owned());
        assert_eq!(
            call("ExitPlanMode", r##"{"plan":"# 計画"}"##, None),
            (ls("計画を出した"), ls("計画を出した"))
        );
        assert_eq!(
            call("Bash", r#"{"command":"ls -la"}"#, None),
            (ls("ls -la"), ls("ls -la"))
        );
        assert_eq!(
            call("Bash", r#"{"command":"ls"}"#, Some("一覧")),
            (ls("一覧"), ls("一覧"))
        );
        assert_eq!(call("Edit", "{cut", None), (ls("{cut"), ls("{cut")));
        assert_eq!(
            call(turns::SKILL_TOOL, r#"{"skill":"pdf","args":"a.pdf"}"#, Some("Skill")),
            (ls("Skill"), ls("pdf a.pdf"))
        );
    }

    // gasho-web's `CurrentSkill` and `UsedSkills`: since when a skill runs, who used it and when.
    #[test]
    fn a_skill_used_says_when_it_began_and_who_used_it() {
        let clock = Clock::new(now_ms());
        let pdf = SkillInfo {
            name: "pdf".into(),
            description: None,
        };
        let at = "2026-12-13T05:04:00Z";
        let time = clock.time_of_day(parse_iso(at).unwrap());
        let mut used = SkillUse {
            skill: &pdf,
            args: String::new(),
            by: SkillBy::Claude,
            ts: Some(at.into()),
            tools: 0,
        };
        assert_eq!(using(&used, &clock).1, format!("を使用中 · {time} から"));
        assert_eq!(used_by(&used, &clock), format!("{time} · Claude が使った"));
        used.ts = None;
        used.by = SkillBy::Person;
        assert_eq!(using(&used, &clock).1, "を使用中");
        assert_eq!(used_by(&used, &clock), "あなたが打った");
    }

    #[test]
    fn the_tick_of_a_turn_that_works_or_waits_pulses_but_for_the_page_shown() {
        // A Reaction's post pulses while the session it started is at work (4rtofl/Gasho.Epic#823).
        for state in [TurnState::Work, TurnState::Wait, TurnState::Posting] {
            assert!(tick_pulses(state, false), "{state:?}");
            assert!(!tick_pulses(state, true), "{state:?}");
        }
        for state in [
            TurnState::Done,
            TurnState::Ask,
            TurnState::Progress,
            TurnState::None,
            TurnState::Post,
        ] {
            assert!(!tick_pulses(state, false), "{state:?}");
        }
    }

    #[test]
    fn a_page_comes_in_from_the_side_it_was_turned_to_as_it_is_first_drawn() {
        let mut paging = Paging::default();
        let start = Instant::now();
        // The first page drawn, before any page was turned to, stays where it is.
        assert_eq!(turning(&paging, 5, start), None);

        // Turned back: the earlier page comes in from the left over the 200ms of the turn, and stays then.
        paging.turned = Some(PageTurn::Back);
        let turned = start + 1000 * MS;
        assert_eq!(turning(&paging, 2, turned), Some(PageTurn::Back));
        assert_eq!(turning(&paging, 2, turned + 199 * MS), Some(PageTurn::Back));
        assert_eq!(turning(&paging, 2, turned + 200 * MS), None);
        // Drawn again after the session was left, it does not come in again.
        assert_eq!(turning(&paging, 2, turned + 10_000 * MS), None);

        // A turn that came while the latest page shows comes in as the pages were last turned.
        paging.turned = Some(PageTurn::Forward);
        let came = start + 20_000 * MS;
        assert_eq!(turning(&paging, 6, came), Some(PageTurn::Forward));
        // The page of an instruction just sent turns into its turn's where it is: by its place, not its turn.
        assert_eq!(turning(&paging, 6, came + 1000 * MS), None);

        assert_eq!((PageTurn::Back.side_x(), PageTurn::Forward.side_x()), (-24., 24.));
        assert_eq!(page_turned(24., 0.), (24., 0.));
        assert_eq!(page_turned(-24., 0.5), (-12., 0.5));
        assert_eq!(page_turned(24., 1.), (0., 1.));
        assert_eq!(
            (Tween::PAGE_TURN.duration, Tween::PAGE_TURN.ease),
            (200 * MS, ease::FRAMER_EASE_OUT)
        );
    }

    #[test]
    fn a_tick_s_preview_comes_up_6px_and_in_each_on_a_spring_of_its_own() {
        let rise = PreviewRise::new();
        assert_eq!(rise.at(0.), (0., PREVIEW_RISE));
        assert_eq!(rise.at(1.), (1., 0.));
        // The 6px come to rest by the coarser measure of a move of pixels, sooner than the opacity's 1.
        assert!(rise.rise.duration() < rise.opacity.duration(), "{rise:?}");
        assert_eq!(rise.duration(), Spring::PAGE_PREVIEW.settle_time(1.));
        assert_eq!(rise.animation().duration, rise.duration());
        for secs in [0.016, 0.05, 0.1, 0.2] {
            let (opacity, below) = rise.at(secs / rise.duration().as_secs_f32());
            let along = Spring::PAGE_PREVIEW.value(secs);
            assert!((opacity - along.min(1.)).abs() < 1e-4, "{secs}: {opacity}");
            assert!((below - PREVIEW_RISE * (1. - along)).abs() < 1e-3, "{secs}: {below}");
        }
        // The spring goes a little past its target: the opacity is held to 1.
        assert!((0..=100).all(|i| rise.at(i as f32 / 100.).0 <= 1.));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod layer_tests {
    #[cfg(feature = "canary")]
    use gasho_gpui::state::ScheduledMessage;
    use gpui::{Modifiers, ScrollDelta, TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::Sending;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    /// How many moving parts the conversation laid out for the layer over it.
    fn laid_out(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
        root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).laid_out())
    }

    /// A window on s1 of m1, which Claude works on, with the pages of its 2 turns, on the latest page.
    fn paged(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        paged_with(cx, json!({}))
    }

    /// As [`paged`], with what `session` has of s1's state over it.
    fn paged_with(cx: &mut TestAppContext, session: serde_json::Value) -> (Entity<Root>, &mut VisualTestContext) {
        let mut s1 = json!({"sessionId": "s1", "cwd": "/repo", "status": "busy", "managed": true});
        let serde_json::Value::Object(session) = session else {
            panic!("expected an object of the session's state");
        };
        s1.as_object_mut().unwrap().extend(session);
        window_for_test(cx, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [s1]
            }]))
            .unwrap();
            let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
            transcript.loaded = true;
            transcript.start = 100;
            transcript.entries = serde_json::from_value(json!(
                (100..110)
                    .map(|i| json!({"uuid": format!("e{i}"), "role": "user", "blocks": []}))
                    .collect::<Vec<_>>()
            ))
            .unwrap();
            transcript.turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "e0", "prompt": "最初"},
                {"index": 105, "uuid": "e105", "prompt": "最新"}
            ]))
            .unwrap();
            drop(transcript);
            root
        })
    }

    // gasho-web's preview of a tick's turn stays up as keys are pressed (`onMouseEnter`, `onMouseLeave`); gpui's
    // `on_hover` took it down from a key's press until the pointer moved. A tick that comes under the pointer as keys
    // are pressed brings up its own, as Chromium hovers what comes under a pointer that stays.
    #[test]
    fn a_tick_s_preview_stays_up_as_keys_are_pressed_and_follows_the_ticks_that_come_under_the_pointer() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let hover = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.hover)
        };
        let last = cx.debug_bounds("tick-1").expect("the latest turn's tick");
        cx.simulate_mouse_move(last.center(), None, gpui::Modifiers::none());
        assert_eq!(hover(&root, cx), Some(1));
        cx.simulate_keystrokes("a");
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert_eq!(hover(&root, cx), Some(1), "a key leaves it up");

        // A turn more: the ticks end where they did, and the pointer is on the new last one.
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript
                .turns
                .as_mut()
                .unwrap()
                .push(serde_json::from_value(json!({"index": 108, "uuid": "e108", "prompt": "次"})).unwrap());
        });
        assert_eq!(hover(&root, cx), Some(2));
        assert!(cx.debug_bounds("tick-2").unwrap().contains(&last.center()));
    }

    // gasho-web's `TickPreview`: above the tick under the pointer, at its middle but 8px off the window's sides; pressed,
    // the tick leaves it up.
    #[test]
    fn a_tick_s_preview_is_above_it_and_stays_up_as_it_is_pressed() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let redraw = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_secs(1));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        let tick = cx.debug_bounds("tick-0").expect("the first turn's tick");
        cx.simulate_mouse_move(tick.center(), None, gpui::Modifiers::none());
        redraw(&root, cx);
        let preview = cx.debug_bounds("tick-preview").expect("its preview");
        let width = cx.update(|window, _| window.viewport_size().width);
        let left = (tick.center().x - px(140.)).clamp(px(8.), width - px(288.));
        assert!((preview.left() - left).abs() < px(0.5), "{preview:?} {tick:?}");
        assert!(
            (preview.bottom() - (tick.top() - px(8.))).abs() < px(0.5),
            "{preview:?} {tick:?}"
        );

        cx.simulate_click(tick.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2)),
            0
        );
        assert_eq!(
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.hover),
            Some(0)
        );
        assert!(cx.debug_bounds("tick-preview").is_some());
    }

    // gasho-web's `queuedNext`: what waits to be sent once the work is done has a dashed tick of its own, after the
    // turns'; what waits to be typed into the work going on has none.
    #[test]
    fn what_waits_to_begin_a_turn_of_its_own_has_a_dashed_tick() {
        let mut cx = TestAppContext::single();
        let (_, cx) = paged_with(
            &mut cx,
            json!({"queuedInputs": [
                {"id": "q1", "text": "次", "next": true},
                {"id": "q2", "text": "それと"},
                {"id": "q3", "text": "その次", "next": true}
            ]}),
        );
        let last = cx.debug_bounds("tick-1").expect("the latest turn's tick");
        let first = cx.debug_bounds("tick-queued-0").expect("a dashed tick");
        let second = cx.debug_bounds("tick-queued-1").expect("another");
        assert!(cx.debug_bounds("tick-queued-2").is_none());
        assert_eq!(first.left(), last.right());
        assert_eq!(second.left(), first.right());
        assert_eq!(first.size.width, last.size.width);
    }

    /// The window narrowed to a phone's screen, and the list opened there: it is a sheet, drawn at once still below
    /// the window.
    pub(super) fn sheet_opened(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.simulate_resize(gpui::size(px(600.), px(900.)));
        cx.run_until_parked();
        let toggle = cx.debug_bounds("turn-list-toggle").expect("一覧");
        cx.simulate_click(toggle.center(), gpui::Modifiers::none());
        assert!(root.read_with(cx, |root, _| root.turn_list_open()));
    }

    /// The window drawn `by` later.
    pub(super) fn later(root: &Entity<Root>, cx: &mut VisualTestContext, by: Duration) {
        cx.executor().advance_clock(by);
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    // gasho-web's `PhoneSheet`: in a narrow window the list comes up from the bottom by its spring (stiffness 420,
    // damping 40) over a backdrop, and its field does not take the focus; the backdrop pressed, it goes back down.
    #[test]
    fn in_a_narrow_window_the_list_comes_up_from_the_bottom_as_a_sheet() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        sheet_opened(&root, cx);
        let focused = cx.update(|window, cx| root.read(cx).focus(PAGE_QUERY, cx).is_focused(window));
        assert!(!focused, "the keyboard would come up over the list");
        assert!(cx.debug_bounds("turn-sheet-backdrop").is_some());
        let below = cx.debug_bounds("turn-sheet").expect("the sheet");
        assert!(below.top() >= px(900.), "it comes from below the window: {below:?}");
        let tall = below.size.height;

        later(&root, cx, Duration::from_millis(80));
        let up = Spring::PAGE_SHEET.set_off(1., 0., 0.);
        let top = cx.debug_bounds("turn-sheet").unwrap().top();
        let expected = px(900.) - tall * (1. - up.value(0.08));
        assert!((top - expected).abs() < px(0.5), "{top:?} {expected:?}");
        later(&root, cx, up.duration());
        assert_eq!(cx.debug_bounds("turn-sheet").unwrap().bottom(), px(900.));

        cx.simulate_click(point(px(300.), px(40.)), gpui::Modifiers::none());
        assert!(!root.read_with(cx, |root, _| root.turn_list_open()));
        later(&root, cx, Duration::from_millis(80));
        let down = Spring::PAGE_SHEET.set_off(0., 1., 0.);
        let top = cx.debug_bounds("turn-sheet").expect("it goes down drawn").top();
        let expected = px(900.) - tall * (1. - down.value(0.08));
        assert!((top - expected).abs() < px(0.5), "{top:?} {expected:?}");
        later(&root, cx, down.duration().max(Tween::FRAMER_DEFAULT.duration));
        assert!(cx.debug_bounds("turn-sheet").is_none());
        assert!(cx.debug_bounds("turn-sheet-backdrop").is_none());
    }

    /// As [`paged_with`], waiting on `requests`, with their forms and a hub that keeps the answers sent.
    fn asking(
        cx: &mut TestAppContext,
        requests: serde_json::Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> serde_json::Value) {
        use super::super::test_hub::ws_hub;
        use super::super::tests::connect_for_test;

        let (url, next) = ws_hub(&["permission.answer"]);
        let (root, cx) = paged_with(cx, json!({"status": "waiting", "permissionRequests": requests}));
        root.update(cx, |root, cx| {
            root.sync_forms(cx);
            connect_for_test(root, &url, cx);
        });
        cx.simulate_resize(gpui::size(px(1400.), px(900.)));
        cx.run_until_parked();
        (root, cx, next)
    }

    // 4rtofl/Gasho.Epic#537: a question's card over the pages' message box has its first option focused as it shows; ↓
    // moves to the next and chooses it, and Enter on it answers.
    #[test]
    fn a_question_s_card_over_the_pages_box_focuses_its_first_option_and_enter_answers() {
        let mut cx = TestAppContext::single();
        let (root, cx, next) = asking(
            &mut cx,
            json!([{"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
                {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
            ]}]),
        );
        assert!(root.read_with(cx, |root, _| root.card_keyed("p1")));
        let option = |cx: &mut VisualTestContext, at: usize| {
            root.read_with(cx, |root, _| {
                root.form("p1")
                    .unwrap()
                    .question
                    .as_ref()
                    .unwrap()
                    .choice(0, at)
                    .handle
                    .clone()
            })
        };
        let focused =
            |cx: &mut VisualTestContext, handle: &gpui::FocusHandle| cx.update(|window, _| handle.is_focused(window));
        let first = option(cx, 0);
        assert!(focused(cx, &first), "the first option has the keys");

        cx.simulate_keystrokes("down");
        let second = option(cx, 1);
        assert!(focused(cx, &second));
        assert_eq!(
            root.read_with(cx, |root, _| root.form("p1").unwrap().draft.picked(0).to_vec()),
            [1]
        );
        cx.simulate_keystrokes("enter");
        let wire = next();
        assert_eq!(wire["permissionId"], "p1");
        assert_eq!(wire["decision"], "allow");
        assert_eq!(wire["answers"], json!([{"picked": [1]}]));
    }

    // 4rtofl/Gasho.Epic#537: a permission's card over the pages' message box answers 1 with 許可 and 3 with 拒否.
    #[test]
    fn a_permission_s_card_over_the_pages_box_allows_with_1_and_refuses_with_3() {
        for (key, decision) in [("1", "allow"), ("3", "deny")] {
            let mut cx = TestAppContext::single();
            let (root, cx, next) = asking(
                &mut cx,
                json!([{"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)"}]),
            );
            assert!(root.read_with(cx, |root, _| root.card_keyed("p1")));
            cx.simulate_keystrokes(key);
            let wire = next();
            assert_eq!(
                (&wire["permissionId"], &wire["decision"]),
                (&json!("p1"), &json!(decision)),
                "{key}"
            );
        }
    }

    // 4rtofl/Gasho.Epic#531: in a narrow window a thin bar of the turns' states stands for the ticks, and ‹ › on either
    // side of it and the page's number go to the page before and after.
    #[test]
    fn in_a_narrow_window_a_bar_stands_for_the_ticks_and_the_arrows_flip_the_pages() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        cx.simulate_resize(gpui::size(px(1400.), px(900.)));
        cx.run_until_parked();
        assert!(cx.debug_bounds("tick-0").is_some(), "the ticks while wide");
        assert!(cx.debug_bounds("ticks-bar").is_none());

        cx.simulate_resize(gpui::size(px(600.), px(900.)));
        cx.run_until_parked();
        assert!(cx.debug_bounds("tick-0").is_none(), "no ticks while narrow");
        assert!(cx.debug_bounds("tick-1").is_none());
        let bar = cx.debug_bounds("ticks-bar").expect("the bar of the turns' states");
        let row = cx.debug_bounds("page-controls").expect("the pages' row");
        assert_eq!(bar.size.height, px(4.));
        assert!(row.contains(&bar.center()), "{bar:?} in {row:?}");
        // ‹ (36px wide, 2px before the bar) and › (after the page's number, 56px wide, 2px on either side), where they
        // are drawn now.
        let press = |cx: &mut VisualTestContext, next: bool| {
            let bar = cx.debug_bounds("ticks-bar").expect("the bar stays");
            let y = cx.debug_bounds("page-controls").expect("the pages' row").center().y;
            let x = if next {
                bar.right() + px(2. + 56. + 2. + 18.)
            } else {
                bar.left() - px(2. + 18.)
            };
            cx.simulate_click(point(x, y), Modifiers::none());
            cx.run_until_parked();
        };
        assert_eq!(page_now(&root, cx), 1, "the latest page");
        press(cx, false);
        assert_eq!(page_now(&root, cx), 0, "‹");
        press(cx, false);
        assert_eq!(page_now(&root, cx), 0, "‹ goes nowhere from the first");
        press(cx, true);
        assert_eq!(page_now(&root, cx), 1, "›");
        press(cx, true);
        assert_eq!(page_now(&root, cx), 1, "› goes nowhere from the latest");
    }

    // gasho-web's `PhoneSheet` dragged: down, the sheet follows 0.6 of the way, and up, none. Let go 80px down or less,
    // it goes back up by framer-motion's spring back (200, 40); further, it closes.
    #[test]
    fn the_sheet_dragged_down_goes_back_up_or_closes() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        sheet_opened(&root, cx);
        later(&root, cx, Spring::PAGE_SHEET.set_off(1., 0., 0.).duration());
        let rest = cx.debug_bounds("turn-sheet").unwrap().top();
        let handle = cx.debug_bounds("turn-sheet-handle").unwrap().center();
        let left = gpui::Modifiers::none();
        let to = |by: f32| handle + point(px(0.), px(by));
        let top = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            later(root, cx, Duration::ZERO);
            cx.debug_bounds("turn-sheet").unwrap().top() - rest
        };

        cx.simulate_mouse_down(handle, MouseButton::Left, left);
        cx.simulate_mouse_move(to(2.), MouseButton::Left, left);
        assert_eq!(top(&root, cx), px(0.), "not yet dragged");
        cx.simulate_mouse_move(to(50.), MouseButton::Left, left);
        assert_eq!(top(&root, cx), px(30.));
        cx.simulate_mouse_move(to(-20.), MouseButton::Left, left);
        assert_eq!(top(&root, cx), px(0.));
        cx.simulate_mouse_move(to(80.), MouseButton::Left, left);
        cx.simulate_mouse_up(to(80.), MouseButton::Left, left);
        assert!(root.read_with(cx, |root, _| root.turn_list_open()));
        later(&root, cx, Duration::from_millis(50));
        let back = DRAG_BACK.set_off(48., 0., 0.);
        let pulled = cx.debug_bounds("turn-sheet").unwrap().top() - rest;
        assert!((pulled - px(back.value(0.05))).abs() < px(0.5), "{pulled:?}");
        later(&root, cx, back.duration());
        assert_eq!(top(&root, cx), px(0.));

        cx.simulate_mouse_down(handle, MouseButton::Left, left);
        cx.simulate_mouse_move(to(81.), MouseButton::Left, left);
        cx.simulate_mouse_up(to(81.), MouseButton::Left, left);
        assert!(!root.read_with(cx, |root, _| root.turn_list_open()));
    }

    // gasho-web's `motion.article`: a page turned to comes in 24px from the side it was turned to, but where the OS asks
    // for less motion (`useReducedMotion`), where it is at once.
    #[test]
    fn a_page_turned_to_comes_in_from_the_side_unless_motion_is_reduced() {
        for reduced in [false, true] {
            let mut cx = TestAppContext::single();
            let (root, cx) = paged(&mut cx);
            cx.update(|_, cx| anim::set_motion_reduced(cx, reduced));
            let rest = cx.debug_bounds("page-header").expect("the latest page").left();
            root.update(cx, |root, cx| root.go_page(0, cx));
            cx.run_until_parked();
            let left = cx.debug_bounds("page-header").expect("the first page").left();
            let from = if reduced { px(0.) } else { px(-24.) };
            assert!((left - rest - from).abs() < px(0.5), "{reduced}: {left:?} {rest:?}");
        }
    }

    // `motion-reduce:animate-none` on the spinner of a page at work, and on that of a page just sent.
    #[test]
    fn where_the_os_asks_for_less_motion_the_spinners_of_the_pages_stand_still() {
        for reduce in [true, false] {
            for status in ["busy", "idle"] {
                let mut app = TestAppContext::single();
                app.update(|cx| anim::set_motion_reduced(cx, reduce));
                let (root, cx) = paged_with(&mut app, json!({"status": status}));
                if status == "idle" {
                    send(&root, cx, "r1", "直して", true);
                    assert!(cx.debug_bounds("sent-page").is_some());
                }
                let layer = root.read_with(cx, |root, _| root.parts.over_conversation.entity_id());
                let before = anim::moving::times(layer);
                cx.update(|_, cx| cx.notify(layer));
                let moving = usize::from(!reduce);
                assert_eq!(
                    anim::moving::times(layer) - before,
                    moving,
                    "{status}, reduced: {reduce}"
                );
            }
        }
    }

    /// [`paged`], s1 idle, in a window 900px tall, the latest page Claude's answer: a code block of a long line, then more than
    /// the window holds.
    fn swiping(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = paged_with(cx, json!({"status": "idle"}));
        root.update(cx, |root, cx| {
            let mut text = format!("```\n{}\n```\n", "x".repeat(400));
            for i in 0..40 {
                text.push_str(&format!("\n段落 {i}\n"));
            }
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.entries[6] = serde_json::from_value(
                json!({"uuid": "e106", "role": "assistant", "blocks": [{"type": "text", "text": text}]}),
            )
            .unwrap();
            cx.notify();
        });
        cx.simulate_resize(size(px(800.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    fn swipe(cx: &mut VisualTestContext, at: Point<Pixels>, delta: ScrollDelta, modifiers: Modifiers) {
        swipe_phase(cx, at, delta, TouchPhase::Moved, modifiers);
    }

    fn swipe_phase(
        cx: &mut VisualTestContext,
        at: Point<Pixels>,
        delta: ScrollDelta,
        touch_phase: TouchPhase,
        modifiers: Modifiers,
    ) {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta,
            touch_phase,
            modifiers,
            ..Default::default()
        });
        cx.run_until_parked();
    }

    fn pixels(x: f32, y: f32) -> ScrollDelta {
        ScrollDelta::Pixels(point(px(x), px(y)))
    }

    fn page_now(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
        root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2))
    }

    // 4rtofl/Gasho.Epic#1055: the page has the message box's edges, 768px in the middle of a wide window and the same
    // space on either side in one narrower than that.
    #[test]
    fn the_page_has_the_edges_of_the_message_box() {
        let mut cx = TestAppContext::single();
        let (_, cx) = paged(&mut cx);
        for (width, wide) in [(1400., true), (600., false)] {
            cx.simulate_resize(size(px(width), px(900.)));
            cx.run_until_parked();
            let page = cx.debug_bounds("page-body").expect("the page");
            let input = cx.debug_bounds("composer-column").expect("the message box");
            assert_eq!((page.left(), page.right()), (input.left(), input.right()), "{width}");
            if wide {
                assert_eq!(page.size.width, px(COLUMN));
            } else {
                assert!(page.size.width < px(COLUMN), "{page:?}");
                let pane = cx.debug_bounds("session-page").expect("the scroll box");
                assert_eq!(page.left() - pane.left(), px(24.));
                assert_eq!(pane.right() - page.right(), px(24.));
            }
        }
    }

    /// The bounds of `selector` where the conversation is drawn now: drawn again first, as gpui keeps a part's
    /// `debug_bounds` from where it last drew it, and not from a frame that took it from the cache.
    fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        root.update(cx, |root, cx| root.redraw_conversation(cx));
        cx.run_until_parked();
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    // 4rtofl/Gasho.GPUI#578: the page goes on under the message box's top corners, as far as they round, for its card
    // to show outside them rather than the ground of the screen. The box is drawn over it and takes the pointer there;
    // the page's end stops where it did above the box, and the pill back to the latest stays where it was.
    #[test]
    fn the_page_goes_on_under_the_corners_of_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = swiping(&mut app);
        let message_box = cx.debug_bounds("message-box").expect("the message box");
        let page = drawn(&root, cx, "session-page");
        assert_eq!(page.bottom(), message_box.top() + px(RADIUS_COMPOSER));
        let body = drawn(&root, cx, "page-body");
        assert_eq!((body.left(), body.right()), (message_box.left(), message_box.right()));

        let down = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.scroll.offset().y)
        };
        let over = point(message_box.center().x, message_box.top() + px(RADIUS_COMPOSER / 2.));
        swipe(cx, over, pixels(0., -30.), Modifiers::none());
        assert_eq!(down(&root, cx), px(0.), "over the box, the wheel is the box's");
        cx.executor().advance_clock(SWIPE_GAP);
        swipe(cx, over, pixels(-80., 0.), Modifiers::none());
        assert_eq!(page_now(&root, cx), 1, "a swipe over the box does not turn the page");
        let above = point(message_box.center().x, message_box.top() - px(4.));
        cx.executor().advance_clock(SWIPE_GAP);
        swipe(cx, above, pixels(0., -30.), Modifiers::none());
        assert_eq!(down(&root, cx), px(-30.), "above it, the page's");

        swipe(cx, above, pixels(0., -100_000.), Modifiers::none());
        assert!(down(&root, cx) < px(-30.), "scrolled to its end");
        let end = drawn(&root, cx, "page-turn");
        assert_eq!(
            end.bottom() + px(PAGE_END),
            message_box.top(),
            "its end, 32px above the box"
        );

        root.update(cx, |root, cx| root.go_page(0, cx));
        cx.run_until_parked();
        let pill = drawn(&root, cx, "page-latest");
        let page = drawn(&root, cx, "session-page");
        assert_eq!(cx.debug_bounds("message-box"), Some(message_box), "the box stays");
        assert_eq!(pill.bottom() + px(8.), message_box.top(), "the pill, 8px above the box");
        assert_eq!(
            page.bottom(),
            message_box.top() + px(RADIUS_COMPOSER),
            "the page goes on under the pill"
        );
    }

    // 4rtofl/Gasho.Web#365: over the note of a session being brought back, which has no ground, the page would show
    // through its words: it goes on under the box only while the box is the first under it.
    #[test]
    fn the_page_stops_above_a_note_over_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = paged_with(&mut app, json!({"status": "idle", "hibernation": "resuming"}));
        let column = cx.debug_bounds("composer-column").expect("what is under the page");
        let message_box = cx.debug_bounds("message-box").expect("the message box");
        assert!(
            column.top() < message_box.top(),
            "the note is over the box: {column:?} {message_box:?}"
        );
        let page = drawn(&root, cx, "session-page");
        assert_eq!(page.bottom(), column.top());

        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list[0].sessions[0].hibernation = None;
            cx.notify();
        });
        cx.run_until_parked();
        let message_box = cx.debug_bounds("message-box").expect("the message box");
        let page = drawn(&root, cx, "session-page");
        assert_eq!(
            page.bottom(),
            message_box.top() + px(RADIUS_COMPOSER),
            "the box first, under the page"
        );
    }

    /// Sets s1's messages kept to send at a time to `kept` (their ids, an hour from now), and the time picked for the
    /// message being written to `picked` (scheduled-messages, Gasho Canary's).
    #[cfg(feature = "canary")]
    fn schedule(root: &Entity<Root>, cx: &mut VisualTestContext, kept: &[&str], picked: bool) {
        let at = now_ms() as i64 + 3_600_000;
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list[0].scheduled_messages = (kept.iter())
                .map(|id| ScheduledMessage {
                    id: (*id).into(),
                    session_id: "s1".into(),
                    text: "続けて".into(),
                    send_at: at as f64,
                    state: "waiting".into(),
                    ..ScheduledMessage::default()
                })
                .collect();
            root.detail_mut().unwrap().send_at = picked.then_some(at);
            cx.notify();
        });
        cx.run_until_parked();
    }

    // 4rtofl/Gasho.Epic#1139: the messages kept to send at a time and the time picked for the one being written are over
    // the box, as the note is (gasho-web's box is not at the footer's top then): the page stops above them.
    #[cfg(feature = "canary")]
    #[test]
    fn the_page_stops_above_the_scheduled_messages_over_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = paged_with(&mut app, json!({"status": "idle"}));
        let stops_above = |root: &Entity<Root>, cx: &mut VisualTestContext, what: &str| {
            let column = cx.debug_bounds("composer-column").expect("what is under the page");
            let message_box = cx.debug_bounds("message-box").expect("the message box");
            assert!(
                column.top() < message_box.top(),
                "{what} is over the box: {column:?} {message_box:?}"
            );
            assert_eq!(drawn(root, cx, "session-page").bottom(), column.top(), "{what}");
        };
        schedule(&root, cx, &["k1"], false);
        assert!(cx.debug_bounds("scheduled-k1").is_some());
        stops_above(&root, cx, "a kept message");
        schedule(&root, cx, &[], true);
        assert!(cx.debug_bounds("schedule-chosen").is_some());
        stops_above(&root, cx, "the time picked");

        schedule(&root, cx, &[], false);
        let message_box = cx.debug_bounds("message-box").expect("the message box");
        assert_eq!(
            drawn(&root, cx, "session-page").bottom(),
            message_box.top() + px(RADIUS_COMPOSER),
            "the box first, under the page"
        );
    }

    // 4rtofl/Gasho.Epic#1139: what is kept to send later, and the time picked for what is being written, are over the
    // frame of what is asked and of the box too, and the page stops above them.
    #[cfg(feature = "canary")]
    #[test]
    fn the_scheduled_messages_stay_over_what_is_asked_over_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = paged_with(
            &mut app,
            json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]}),
        );
        schedule(&root, cx, &["k1"], true);
        let frame = cx.debug_bounds("asking-box").expect("what is asked, and the box");
        for over in ["scheduled-k1", "schedule-chosen"] {
            let kept = cx
                .debug_bounds(over)
                .unwrap_or_else(|| panic!("{over}, over the frame"));
            assert!(kept.bottom() <= frame.top(), "{over}: {kept:?} {frame:?}");
        }
        let column = cx.debug_bounds("composer-column").expect("what is under the page");
        assert_eq!(drawn(&root, cx, "session-page").bottom(), column.top());

        // With nothing kept, the frame is the first under the page.
        schedule(&root, cx, &[], false);
        let frame = cx.debug_bounds("asking-box").expect("what is asked, and the box");
        assert_eq!(
            drawn(&root, cx, "session-page").bottom(),
            frame.top() + px(RADIUS_COMPOSER)
        );
    }

    // A swipe of the trackpad sideways over the page flips it, as a finger does gasho-web's (`SWIPE_PX`): 60px or more
    // across, more than twice as far as up or down; to the right, the page before. Its momentum flips no more.
    #[test]
    fn a_swipe_sideways_over_the_page_flips_it_once() {
        let mut app = TestAppContext::single();
        let (root, cx) = swiping(&mut app);
        let page = cx.debug_bounds("session-page").expect("the page");
        let at = point(page.left() + px(4.), page.center().y);
        assert_eq!(page_now(&root, cx), 1);
        swipe(cx, at, pixels(30., 0.), Modifiers::none());
        assert_eq!(page_now(&root, cx), 1, "not far enough yet");
        swipe(cx, at, pixels(30., 5.), Modifiers::none());
        assert_eq!(page_now(&root, cx), 0, "to the right, the page before");
        for _ in 0..5 {
            cx.executor().advance_clock(SWIPE_GAP / 2);
            swipe(cx, at, pixels(-80., 0.), Modifiers::none());
        }
        assert_eq!(page_now(&root, cx), 0, "the same swipe, its momentum");

        cx.executor().advance_clock(SWIPE_GAP);
        swipe(cx, at, pixels(-60., 0.), Modifiers::none());
        assert_eq!(page_now(&root, cx), 1, "a swipe again, to the left: the page after");

        cx.executor().advance_clock(SWIPE_GAP);
        swipe(cx, at, pixels(70., 40.), Modifiers::none());
        assert_eq!(page_now(&root, cx), 1, "not twice as far across as down");

        cx.executor().advance_clock(SWIPE_GAP);
        swipe(cx, at, pixels(80., 0.), Modifiers::shift());
        assert_eq!(page_now(&root, cx), 1, "a modifier held");

        // X11 and Windows send it by lines.
        cx.executor().advance_clock(SWIPE_GAP);
        let line = cx.update(|window, _| f32::from(window.line_height()));
        swipe(
            cx,
            at,
            ScrollDelta::Lines(point(60. / line + 0.1, 0.)),
            Modifiers::none(),
        );
        assert_eq!(page_now(&root, cx), 0, "by lines");
    }

    // 4rtofl/Gasho.Epic#1988: when a platform marks a new gesture with `TouchPhase::Started`, it flips immediately even
    // while momentum from the previous swipe is still arriving within `SWIPE_GAP` (both in the same direction and the
    // opposite); pausing mid-gesture without lifting fingers (`Started`..`Ended`) and post-lift momentum (`Moved` after
    // `Ended`) flip no second page; `Cancelled` and `Started` reset partial gestures.
    #[test]
    fn a_new_swipe_started_during_momentum_flips_without_waiting_for_the_gap() {
        let mut app = TestAppContext::single();
        let (root, cx) = swiping(&mut app);
        root.update(cx, |root, cx| {
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.turns = Some(
                serde_json::from_value(json!([
                    {"index": 0, "uuid": "e0", "prompt": "最初"},
                    {"index": 50, "uuid": "e50", "prompt": "次"},
                    {"index": 105, "uuid": "e105", "prompt": "最新"}
                ]))
                .unwrap(),
            );
            cx.notify();
        });
        cx.run_until_parked();

        let page_at = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(3))
        };
        let page = cx.debug_bounds("session-page").expect("the page");
        let at = point(page.left() + px(4.), page.center().y);
        let tick = Duration::from_millis(16);

        assert_eq!(page_at(&root, cx), 2);
        swipe_phase(cx, at, pixels(30., 0.), TouchPhase::Started, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(35., 0.), TouchPhase::Moved, Modifiers::none());
        assert_eq!(page_at(&root, cx), 1, "first swipe flips back 2 -> 1");

        // Pausing longer than SWIPE_GAP without lifting fingers stays in the same swipe and does not flip again.
        cx.executor().advance_clock(SWIPE_GAP + Duration::from_millis(50));
        swipe_phase(cx, at, pixels(80., 0.), TouchPhase::Moved, Modifiers::none());
        assert_eq!(page_at(&root, cx), 1, "pause mid-gesture does not re-flip");

        // Finger lifts and post-fling momentum continues within SWIPE_GAP: no extra flip.
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(15., 0.), TouchPhase::Ended, Modifiers::none());
        for _ in 0..3 {
            cx.executor().advance_clock(tick);
            swipe_phase(cx, at, pixels(80., 0.), TouchPhase::Moved, Modifiers::none());
        }
        assert_eq!(page_at(&root, cx), 1, "momentum stays with the first swipe");

        // A new gesture in the SAME direction interrupts momentum (zero-delta Ended, then zero-delta Started) and flips
        // 1 -> 0 without waiting SWIPE_GAP.
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(0., 0.), TouchPhase::Ended, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(0., 0.), TouchPhase::Started, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(65., 0.), TouchPhase::Moved, Modifiers::none());
        assert_eq!(page_at(&root, cx), 0, "same-direction Started flips 1 -> 0 immediately");
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(0., 0.), TouchPhase::Ended, Modifiers::none());

        // Immediately flipping in the opposite direction works without waiting SWIPE_GAP.
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(-30., 0.), TouchPhase::Started, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(-35., 0.), TouchPhase::Moved, Modifiers::none());
        assert_eq!(
            page_at(&root, cx),
            1,
            "opposite-direction Started flips 0 -> 1 immediately"
        );
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(0., 0.), TouchPhase::Ended, Modifiers::none());

        // Single-event fast Started swipe flips, and its tail does not re-flip.
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(-65., 0.), TouchPhase::Started, Modifiers::none());
        assert_eq!(page_at(&root, cx), 2, "single-event Started swipe flips 1 -> 2");
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(80., 0.), TouchPhase::Moved, Modifiers::none());
        assert_eq!(page_at(&root, cx), 2, "tail of the same swipe does not flip again");

        // Cancelled clears an in-progress gesture so subsequent Moved does not accumulate with it.
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(40., 0.), TouchPhase::Started, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(0., 0.), TouchPhase::Cancelled, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(35., 0.), TouchPhase::Moved, Modifiers::none());
        assert_eq!(page_at(&root, cx), 2, "Cancelled resets partial gesture");

        // Two short separate gestures within SWIPE_GAP do not accumulate across Started.
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(40., 0.), TouchPhase::Started, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(0., 0.), TouchPhase::Ended, Modifiers::none());
        cx.executor().advance_clock(tick);
        swipe_phase(cx, at, pixels(35., 0.), TouchPhase::Started, Modifiers::none());
        assert_eq!(page_at(&root, cx), 2, "separate short gestures reset at Started");
    }

    // Over a box that scrolls sideways (a code block's), the swipe is the box's, as gasho-web on a desktop, whose pages
    // a trackpad does not flip; and a swipe sideways does not scroll the page down (`restrict_scroll_to_axis`).
    #[test]
    fn a_box_that_scrolls_sideways_takes_the_swipe_and_the_page_does_not_scroll_down_for_one() {
        let mut app = TestAppContext::single();
        let (root, cx) = swiping(&mut app);
        let page = cx.debug_bounds("session-page").expect("the page");
        let code = cx.debug_bounds("code-scroll").expect("the code block");
        assert!(page.contains(&code.center()), "{code:?} in {page:?}");
        swipe(cx, code.center(), pixels(100., 0.), Modifiers::none());
        assert_eq!(page_now(&root, cx), 1, "the code block's, not to the page before");

        let at = point(page.left() + px(4.), page.center().y);
        let down = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.scroll.offset().y)
        };
        cx.executor().advance_clock(SWIPE_GAP);
        swipe(cx, at, pixels(-30., 0.), Modifiers::none());
        assert_eq!(down(&root, cx), px(0.), "across, not down");
        swipe(cx, at, pixels(0., -30.), Modifiers::none());
        assert_eq!(down(&root, cx), px(-30.), "it scrolls down");
    }

    // gasho-web's ←→: in the message box while it is empty and has nothing attached; in another field, never.
    #[test]
    fn the_arrows_flip_the_pages_from_the_message_box_while_it_is_empty() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let cur = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2))
        };
        cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
        cx.simulate_keystrokes("left");
        assert_eq!(cur(&root, cx), 0, "from the empty message box");
        cx.simulate_keystrokes("right");
        assert_eq!(cur(&root, cx), 1);
        cx.simulate_keystrokes("shift-left");
        assert_eq!(cur(&root, cx), 1, "a modifier held");

        root.update(cx, |root, cx| {
            root.message_box(cx).update(cx, |input, cx| input.set_text("a", cx))
        });
        cx.simulate_keystrokes("left");
        assert_eq!(cur(&root, cx), 1, "the box moves its cursor");
        root.update(cx, |root, cx| {
            root.message_box(cx).update(cx, |input, cx| input.set_text("", cx));
            let file = gasho_gpui::attachment::IncomingFile {
                name: "a.txt".into(),
                mime: Some("text/plain".into()),
                dedup: None,
                bytes: b"a".to_vec(),
            };
            let _ = root
                .detail_mut()
                .unwrap()
                .attachments
                .add_incoming(vec![file], Vec::new(), false);
        });
        cx.simulate_keystrokes("left");
        assert_eq!(cur(&root, cx), 1, "something attached in the box");

        // The list's field, open in a wide window, has the keys: they move its cursor.
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_turn_list(window, cx)));
        cx.run_until_parked();
        let in_list =
            cx.update(|window, cx| root.read_with(cx, |root, cx| root.focus(PAGE_QUERY, cx).is_focused(window)));
        assert!(in_list);
        cx.simulate_keystrokes("left");
        assert_eq!(cur(&root, cx), 1, "in another field");
    }

    // Out of the fields (the window's keys, which Claude's card over the message box takes), ←→ flip the pages whatever
    // is attached.
    #[test]
    fn out_of_the_fields_the_arrows_flip_the_pages_whatever_is_attached() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged_with(
            &mut cx,
            json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]}),
        );
        root.update(cx, |root, _| {
            let file = gasho_gpui::attachment::IncomingFile {
                name: "a.txt".into(),
                mime: Some("text/plain".into()),
                dedup: None,
                bytes: b"a".to_vec(),
            };
            let _ = root
                .detail_mut()
                .unwrap()
                .attachments
                .add_incoming(vec![file], Vec::new(), false);
        });
        cx.run_until_parked();
        let at_root = cx.update(|window, cx| root.read_with(cx, |root, _| root.focus.is_focused(window)));
        assert!(at_root, "the window's keys");
        cx.simulate_keystrokes("left");
        let cur = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2));
        assert_eq!(cur, 0);
    }

    // gasho-web's `SessionPages`: from the start, while the conversation is read with its turns; read without them, the
    // conversation as a whole (`fallback`).
    #[test]
    fn the_pages_show_from_the_start_and_give_way_to_a_conversation_without_turns() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let redraw = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        root.update(cx, |root, _| {
            let detail = root.detail_mut().unwrap();
            detail.transcript_mut().turns = None;
            detail.transcript_mut().asked_turns = true;
            detail.set_awaited(Page::Latest);
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("no-page").is_some(), "読み込み中…");
        assert!(cx.debug_bounds("session-page").is_some());
        assert!(cx.debug_bounds("page-controls").is_none(), "no turn to tick yet");

        root.update(cx, |root, _| root.detail_mut().unwrap().set_idle());
        redraw(&root, cx);
        assert!(cx.debug_bounds("no-page").is_none());
        assert!(cx.debug_bounds("session-page").is_none());
    }

    // gasho-web's `TurnList`: between turns an hour or more apart, the pause, while nothing narrows it.
    #[test]
    fn the_list_says_where_the_person_paused() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        root.update(cx, |root, cx| {
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            let turns = transcript.turns.as_mut().unwrap();
            turns[0].ts = Some("2026-12-13T03:00:00Z".into());
            turns[0].end_ts = Some("2026-12-13T03:10:00Z".into());
            turns[1].ts = Some("2026-12-13T05:00:00Z".into());
            cx.notify();
        });
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_turn_list(window, cx)));
        cx.run_until_parked();
        assert!(cx.debug_bounds("turn-gap-0").is_some());
        assert!(cx.debug_bounds("turn-gap-1").is_none());
    }

    /// The ids of the moving parts the message box laid out over it.
    fn over_the_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
        root.read_with(cx, |root, cx| root.parts.over_composer.read(cx).laid_out_ids())
    }

    #[test]
    fn the_spinner_and_the_pulsing_tick_of_the_pages_move_over_the_conversation_and_not_in_it() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let pulsing = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            over_the_box(root, cx)
                .iter()
                .filter(|id| id.starts_with("tick-mark"))
                .count()
        };
        // The latest page, which Claude works on: its spinner. Its tick, the page shown, does not pulse.
        assert_eq!(laid_out(&root, cx), 1);
        assert_eq!(pulsing(&root, cx), 0);

        // The first page, whose entries are being read: its spinner, and the tick of the turn Claude works on, over
        // the message box it is in.
        root.update(cx, |root, cx| {
            root.go_page(0, cx);
            // As if the older entries were asked for (there is no gasho-hub to ask here).
            let detail = root.detail_mut().unwrap();
            detail.set_awaited(Page::Older);
        });
        cx.run_until_parked();
        assert_eq!(laid_out(&root, cx), 1);
        assert_eq!(pulsing(&root, cx), 1);
        let turned = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.turned);
        assert_eq!(turned, Some(PageTurn::Back));

        root.update(cx, |root, cx| root.go_page(usize::MAX, cx));
        cx.run_until_parked();
        assert_eq!(laid_out(&root, cx), 1);
        let turned = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.turned);
        assert_eq!(turned, Some(PageTurn::Forward));
    }

    // gasho-web puts the pages' row in the message box (`PromptInput`'s `top`: `-mx-2 -mt-2 mb-1`), over a line, and
    // what was sent and waits under it; the page shown's tick has a ring out of the room it takes.
    #[test]
    fn the_ticks_and_what_was_sent_are_at_the_top_of_the_message_box() {
        let mut cx = TestAppContext::single();
        let (_root, cx) = paged_with(
            &mut cx,
            json!({"queuedInputs": [{"id": "q1", "text": "あとで", "next": true}]}),
        );
        let message_box = cx.debug_bounds("message-box").expect("the message box");
        let row = cx.debug_bounds("page-controls").expect("the pages' row");
        // To its edges: its ring is drawn out from them (4rtofl/Gasho.Web#336).
        assert_eq!(row.origin, message_box.origin);
        assert_eq!(row.size.width, message_box.size.width);
        assert_eq!(row.size.height, px(45.), "44px, and the line under it");
        let waiting = cx.debug_bounds("waiting-inputs").expect("what was sent and waits");
        assert_eq!(waiting.origin, row.bottom_left());
        assert_eq!(waiting.size.width, row.size.width);

        let tick = cx.debug_bounds("tick-1").expect("the latest turn's tick");
        let ring = cx.debug_bounds("tick-ring").expect("the page shown's ring");
        assert_eq!(ring.center(), tick.center());
        // 400px over 2 ticks, 16px at most: a bar of 16 - 4 = 6px by 24, and 2 + 1px around it.
        assert_eq!(ring.size, gpui::size(px(12.), px(30.)));
    }

    // gasho-web's `TickMark` (4rtofl/Gasho.Web#297): a turn that asked is a bar as the others are, told by its color
    // only; its dot was wider than a tick's place among many turns, and went over its neighbors' (4rtofl/Gasho.Epic#1056).
    // The list's rows have the same bars.
    #[test]
    fn the_tick_of_a_turn_that_asked_is_a_bar_of_the_others_size_among_many_turns() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        const COUNT: usize = 91;
        let asks = |i: usize| i % 3 == 1 && i + 1 < COUNT;
        root.update(cx, |root, cx| {
            let turns = (0..COUNT)
                .map(|i| {
                    let index = if i + 1 < COUNT { i } else { 105 };
                    let state = if asks(i) { "ask" } else { "done" };
                    json!({"index": index, "uuid": format!("e{index}"), "prompt": format!("{i}"),
                        "title": {"text": format!("{i}"), "state": state, "by": "mark"}})
                })
                .collect::<Vec<_>>();
            root.detail_mut().unwrap().transcript_mut().turns = serde_json::from_value(json!(turns)).unwrap();
            cx.notify();
        });
        cx.run_until_parked();
        let states = root.read_with(cx, |root, _| {
            let turns = root.detail_ref().unwrap().transcript().turns.as_ref().unwrap();
            [1, 2].map(|i| turns::turn_state(&turns[i], false, SessionStatus::Busy))
        });
        assert_eq!(states, [TurnState::Ask, TurnState::Done]);

        // 400px over 91 ticks: 4px each, and a bar of 2px by 14 in each, the latest's 24.
        assert_eq!(turns::tick_width(COUNT), 4.);
        fn bounds(cx: &mut VisualTestContext, name: &str, i: usize) -> Bounds<Pixels> {
            cx.debug_bounds(format!("{name}-{i}").leak())
                .unwrap_or_else(|| panic!("{name}-{i}"))
        }
        let first = bounds(cx, "tick", 0);
        for i in 0..COUNT {
            let place = bounds(cx, "tick", i);
            assert_eq!(place.origin.x, first.origin.x + px(4. * i as f32), "tick {i}");
            assert_eq!(place.size.width, px(4.), "tick {i}");
            let bar = bounds(cx, "tick-mark", i);
            let tall = if i + 1 < COUNT { 14. } else { 24. };
            assert_eq!(bar.size, gpui::size(px(2.), px(tall)), "tick {i}, asks: {}", asks(i));
            assert_eq!(bar.center(), place.center(), "tick {i}");
        }
        // The page shown's ring, 2 + 1px around its bar.
        let ring = cx.debug_bounds("tick-ring").expect("the page shown's ring");
        assert_eq!(ring.size, gpui::size(px(8.), px(30.)));

        // The list's rows: a bar in an 8px place, 4px by 14, for a turn that asked as for one that did not.
        cx.update(|window, cx| root.update(cx, |root, cx| root.open_turn_list(window, cx)));
        cx.run_until_parked();
        for i in [COUNT - 3, COUNT - 2] {
            assert_eq!(
                bounds(cx, "listed-tick-mark", i).size,
                gpui::size(px(4.), px(14.)),
                "row {i}, asks: {}",
                asks(i)
            );
        }
    }

    // While Claude asks, the row is at the top of the frame of what it asks and of the box.
    #[test]
    fn the_ticks_are_at_the_top_of_what_is_asked_over_the_message_box() {
        let mut cx = TestAppContext::single();
        let (_root, cx) = paged_with(
            &mut cx,
            json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]}),
        );
        let frame = cx.debug_bounds("asking-box").expect("what is asked, and the box");
        let row = cx.debug_bounds("page-controls").expect("the pages' row");
        assert_eq!(row.origin, frame.origin);
        assert_eq!(row.size.width, frame.size.width);
    }

    // 4rtofl/Gasho.GPUI#882: in the one bubble over what is asked, as over the box.
    #[test]
    fn the_session_s_state_and_the_inputs_that_may_not_have_been_sent_are_over_what_is_asked_too() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged_with(
            &mut cx,
            json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]}),
        );
        fn over(cx: &mut VisualTestContext, name: &'static str) -> bool {
            cx.run_until_parked();
            let frame = cx.debug_bounds("asking-box").expect("what is asked, and the box");
            cx.debug_bounds(name)
                .is_some_and(|mark| mark.bottom() < frame.top() && mark.size.height > px(0.))
        }
        let change = |cx: &mut VisualTestContext, change: &dyn Fn(&mut Live)| {
            root.update(cx, |root, cx| {
                if let Screen::Connected(live) = &mut root.screen {
                    change(live);
                }
                cx.notify();
            });
        };
        assert!(!over(cx, "bubble-state") && !over(cx, "bubble-unsent"));

        change(cx, &|live| live.machines.list[0].sessions[0].pending_inputs = 1);
        assert!(over(cx, "bubble-state"), "an input waits");
        change(cx, &|live| {
            live.detail.as_mut().unwrap().error = Some("できない理由".into());
        });
        assert!(
            !over(cx, "bubble-state") && over(cx, "bubble-failed"),
            "the error in its place"
        );
        change(cx, &|live| live.detail.as_mut().unwrap().error = None);

        root.update(cx, |root, cx| {
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), "r1", "直して"));
            root.clear_inflight_inputs(cx);
            cx.notify();
        });
        assert!(over(cx, "bubble-unsent"));
    }

    // gasho-web's `placeholder`: what sending does on the page shown.
    #[test]
    fn the_message_box_says_what_sending_does_on_the_page_shown() {
        assert_eq!(page_placeholder(3, 3, true, true, None), "割り込んで指示する");
        assert_eq!(
            page_placeholder(3, 3, false, true, None),
            "送ると 3 件目の作業に届きます"
        );
        assert_eq!(page_placeholder(3, 3, true, false, None), "続けて指示する");
        assert_eq!(
            page_placeholder(3, 3, false, false, None),
            "送ると 4 件目になり、最新へ移ります"
        );

        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let placeholder = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            root.read_with(cx, |root, cx| root.message_box(cx).read(cx).placeholder().to_owned())
        };
        assert_eq!(placeholder(&root, cx), "割り込んで指示する");
        root.update(cx, |root, cx| root.go_page(0, cx));
        assert_eq!(placeholder(&root, cx), "送ると 2 件目の作業に届きます");
        // Asked for with its turns, it came without (gasho-daemon lists none): the conversation is not in pages.
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.turns = None;
            transcript.asked_turns = true;
        });
        assert_eq!(placeholder(&root, cx), &*i18n::text(PROMPT_PLACEHOLDER));
    }

    // gasho-web's `afterWork`: Codex keeps what is sent while it works until the work is done, and sends it then as the
    // next turn, after those that wait so already; Antigravity takes it into its work, as Claude Code does.
    #[test]
    fn while_codex_works_the_message_box_says_what_is_sent_goes_after_the_work() {
        assert_eq!(page_placeholder(3, 3, true, true, Some(1)), "作業のあとに送る指示");
        assert_eq!(
            page_placeholder(3, 3, false, true, Some(1)),
            "送ると作業のあとに 5 件目になります"
        );
        assert_eq!(page_placeholder(3, 3, true, false, Some(1)), "続けて指示する");
        assert_eq!(
            page_placeholder(3, 3, false, false, Some(1)),
            "送ると 4 件目になり、最新へ移ります"
        );

        let placeholder = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            root.read_with(cx, |root, cx| root.message_box(cx).read(cx).placeholder().to_owned())
        };
        let mut cx = TestAppContext::single();
        let (root, cx) = paged_with(
            &mut cx,
            json!({"agent": "codex", "queuedInputs": [{"id": "q1", "text": "次", "next": true}]}),
        );
        assert_eq!(placeholder(&root, cx), "作業のあとに送る指示");
        root.update(cx, |root, cx| root.go_page(0, cx));
        assert_eq!(placeholder(&root, cx), "送ると作業のあとに 4 件目になります");

        let mut cx = TestAppContext::single();
        let (root, cx) = paged_with(&mut cx, json!({"agent": "antigravity"}));
        assert_eq!(placeholder(&root, cx), "割り込んで指示する");
        root.update(cx, |root, cx| root.go_page(0, cx));
        assert_eq!(placeholder(&root, cx), "送ると 2 件目の作業に届きます");
    }

    /// A message sent to s1 by `request_id` with `text`, as [`Root::send_input`] keeps it while the working server has
    /// not answered: `page`, sent as the newest page.
    fn send(root: &Entity<Root>, cx: &mut VisualTestContext, request_id: &str, text: &str, page: bool) {
        root.update(cx, |root, cx| {
            let transcript = root.detail_ref().unwrap().transcript();
            let after = transcript.start + transcript.entries.len() as u64;
            root.pending_inputs
                .entry(("m1".into(), "s1".into()))
                .or_default()
                .push(Pending {
                    text: text.into(),
                    files: Vec::new(),
                    state: PendingState::Sending,
                    request_id: request_id.into(),
                    after,
                    while_working: false,
                    sent_at: None,
                    page,
                    at: 0.,
                });
            cx.notify();
        });
        cx.run_until_parked();
    }

    /// What the pages of s1 show: how many there are, the one shown, and which way they were last turned.
    fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize, Option<PageTurn>) {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let count = live.pages().unwrap().turns.len();
            let paging = &live.detail.as_ref().unwrap().paging;
            (count, paging.current(count), paging.turned)
        })
    }

    // gasho-web's `SentPage`: sent while Claude is stopped, an instruction is the newest page at once, from any page,
    // with a tick of its own; its turn takes its place there as it comes.
    #[test]
    fn an_instruction_sent_while_claude_is_stopped_is_the_newest_page_until_its_turn_comes() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged_with(&mut cx, json!({"status": "idle"}));
        root.update(cx, |root, cx| root.go_page(0, cx));
        cx.run_until_parked();
        let sends_new_page = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.sends_new_page(),
                _ => unreachable!(),
            })
        };
        assert!(sends_new_page(&root, cx));

        send(&root, cx, "r1", "直して", true);
        assert_eq!(shown(&root, cx), (3, 2, Some(PageTurn::Forward)));
        assert!(cx.debug_bounds("sent-page").is_some());
        assert!(cx.debug_bounds("tick-2").is_some(), "its tick");
        let status = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let sent = root.detail_ref().unwrap().paging.sent.clone();
                sent.map(|sent| sent.status())
            })
        };
        assert_eq!(status(&root, cx).as_deref(), Some("送っています…"));
        // It is the work going on: what is sent now goes to it.
        assert!(!sends_new_page(&root, cx));
        assert_eq!(
            root.read_with(cx, |root, cx| root.message_box(cx).read(cx).placeholder().to_owned()),
            "割り込んで指示する"
        );
        // Not among what waits, as it shows as its page.
        root.read_with(cx, |root, _| {
            let pending = &root.pending_inputs[&("m1".to_owned(), "s1".to_owned())];
            assert!(
                super::super::composer::waiting_rows(pending, None, gasho_gpui::state::CLAUDE, 4, false).is_empty()
            );
        });

        // Typed into the session: Claude is to work on it.
        root.update(cx, |root, cx| {
            root.pending_inputs
                .get_mut(&("m1".to_owned(), "s1".to_owned()))
                .unwrap()[0]
                .state = PendingState::Sent;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(status(&root, cx).as_deref(), Some("作業を始めています…"));
        let drawn = root.read_with(cx, |root, _| *root.detail_ref().unwrap().paging.drawn.borrow());

        // Its turn came: its page is in the place of the one sent, which does not come in again.
        root.update(cx, |root, cx| {
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            let turns = transcript.turns.as_mut().unwrap();
            turns.push(serde_json::from_value(json!({"index": 110, "uuid": "e110", "prompt": "直して"})).unwrap());
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(status(&root, cx), None);
        assert!(cx.debug_bounds("sent-page").is_none());
        assert_eq!(shown(&root, cx), (3, 2, Some(PageTurn::Forward)));
        assert_eq!(
            root.read_with(cx, |root, _| *root.detail_ref().unwrap().paging.drawn.borrow()),
            drawn
        );
    }

    // gasho-web's `onSent`: sent from an earlier page while Claude works, a message goes to the work, and the latest
    // page shows once the working server has it; a shell command's page says it runs.
    #[test]
    fn a_message_sent_while_claude_works_shows_the_latest_page_once_it_is_sent() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        root.update(cx, |root, cx| root.go_page(0, cx));
        cx.run_until_parked();
        root.update(cx, |root, cx| {
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(super::super::Sending::for_test(("m1", "s1"), "r1", "それと"));
        });
        send(&root, cx, "r1", "それと", false);
        assert_eq!(shown(&root, cx), (2, 0, Some(PageTurn::Back)));
        let ok: gasho_gpui::state::CommandResult = serde_json::from_value(json!({"ok": true})).unwrap();
        root.update(cx, |root, cx| root.handle_input_result("r1", &ok, cx));
        cx.run_until_parked();
        assert_eq!(shown(&root, cx), (2, 1, Some(PageTurn::Forward)));

        let shell = SentPage {
            turn: serde_json::from_value(json!({"index": 0, "uuid": "r2"})).unwrap(),
            text: "!ls".into(),
            files: Vec::new(),
            sending: false,
        };
        assert_eq!(shell.status(), "実行中…");
    }

    // gasho-web's 前の N 件 opens the list (`onList(true)`); 一覧 opens and closes it.
    // A turn more past the most the ticks show: the first of them goes out of the row, from under the pointer.
    #[test]
    fn the_tick_under_the_pointer_may_go_out_of_the_row() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        let push = |root: &Entity<Root>, cx: &mut VisualTestContext, n: usize| {
            root.update(cx, |root, cx| {
                let mut transcript = root.detail_mut().unwrap().transcript_mut();
                let turns = transcript.turns.as_mut().unwrap();
                for i in 0..n {
                    turns.push(
                        serde_json::from_value(json!({"index": 200 + i, "uuid": format!("t{i}"), "prompt": "次"}))
                            .unwrap(),
                    );
                }
                cx.notify();
            });
            cx.run_until_parked();
        };
        push(&root, cx, turns::MAX_TICKS - 2);
        root.update(cx, |root, cx| {
            root.detail_mut().unwrap().paging.hover = Some(0);
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("tick-preview").is_some());
        push(&root, cx, 1);
        assert!(cx.debug_bounds("tick-preview").is_none());
    }

    #[test]
    fn the_turns_before_the_ticks_open_the_list_and_leave_it_open() {
        let mut cx = TestAppContext::single();
        let (root, cx) = paged(&mut cx);
        root.update(cx, |root, cx| {
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            let turns = transcript.turns.as_mut().unwrap();
            for i in 0..turns::MAX_TICKS {
                turns.push(
                    serde_json::from_value(json!({"index": 200 + i, "uuid": format!("t{i}"), "prompt": "次"})).unwrap(),
                );
            }
            cx.notify();
        });
        cx.run_until_parked();
        let list_open = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.list_open)
        };
        for _ in 0..2 {
            let more = cx.debug_bounds("ticks-more").expect("前の N 件");
            cx.simulate_click(more.center(), gpui::Modifiers::none());
            assert!(list_open(&root, cx));
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod card_tests {
    use gpui::{TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    /// A window on the pages of s1 of m1, `status`, started from Gasho and running a test in the background
    /// (`background`): its one turn, in which Claude looked,
    /// then answered, and which Haiku titled.
    fn window<'a>(
        app: &'a mut TestAppContext,
        status: &str,
        background: bool,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let mut session = json!({"sessionId": "s1", "cwd": "/repo", "status": status, "managed": true});
            if background {
                session["background"] = json!([{"id": "b1", "kind": "shell", "title": "npm test"}]);
            }
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [session]
            }]))
            .unwrap();
            let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
            transcript.loaded = true;
            transcript.entries = serde_json::from_value(json!([
                {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
                {"uuid": "e1", "role": "assistant", "blocks": [
                    {"type": "text", "text": "調べます。"},
                    {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
                ]},
                {"uuid": "e2", "role": "user", "blocks": [{"type": "tool_result", "toolUseId": "t1", "content": "a"}]},
                {"uuid": "e3", "role": "assistant", "blocks": [{"type": "text", "text": "直しました。"}]}
            ]))
            .unwrap();
            transcript.turns = serde_json::from_value(json!([{
                "index": 0, "uuid": "e0", "prompt": "直して", "ts": "2026-12-13T03:00:00Z",
                "endTs": "2026-12-13T03:40:00Z", "title": {"text": "直した", "state": "done", "by": "haiku"}
            }]))
            .unwrap();
            drop(transcript);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
        (root, cx)
    }

    fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    // gasho-web's `pagesBefore`: the latest page goes on with the steps of the page before,
    // which waited with steps not done. Its calls show how they went, as their results in the pages say
    // (`toolResultsOf` with `before`, 4rtofl/Gasho.Epic#1005).
    #[test]
    fn the_latest_page_goes_on_with_the_steps_of_the_page_before_as_they_went() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "busy", false);
        root.update(cx, |root, cx| {
            let steps = json!({"steps": [
                {"title": "PR を出す", "status": "completed"},
                {"title": "CI を待つ", "status": "in_progress"},
                {"title": "報告する", "status": "pending"}
            ]});
            let call = |uuid: &str, id: &str, name: &str, input: String| {
                json!({"uuid": uuid, "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": id, "name": name, "input": input}
                ]})
            };
            let result = |uuid: &str, id: &str, error: bool| {
                json!({"uuid": uuid, "role": "user", "blocks": [
                    {"type": "tool_result", "toolUseId": id, "content": "x", "isError": error}
                ]})
            };
            let mut transcript = root.detail_mut().unwrap().transcript_mut();
            transcript.entries = serde_json::from_value(json!([
                {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "出して"}]},
                call("e1", "s1", "mcp__gasho__set_steps", steps.to_string()),
                result("e2", "s1", false),
                call("e3", "c1", "Bash", json!({"command": "gh run watch"}).to_string()),
                result("e4", "c1", true),
                call("e5", "w1", "Bash", json!({"command": "gasho-daemon session wait --for CI --then 報告"}).to_string()),
                result("e6", "w1", false),
                {"uuid": "e7", "role": "user", "blocks": [{"type": "text", "text": "CI が終わりました"}]},
                call("e8", "c2", "Bash", json!({"command": "gh run view"}).to_string())
            ]))
            .unwrap();
            transcript.turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "e0", "prompt": "出して", "ts": "2026-12-13T03:00:00Z"},
                {"index": 7, "uuid": "e7", "prompt": "CI が終わりました", "ts": "2026-12-13T03:10:00Z"}
            ]))
            .unwrap();
            drop(transcript);
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
        assert!(drawn(cx, "work-steps"));
        assert!(drawn(cx, "work-steps-errors"), "the call of the page before failed");

        root.update(cx, |root, cx| root.go_page(0, cx));
        cx.run_until_parked();
        assert!(!drawn(cx, "work-steps"), "on the page before");
    }

    // gasho-web's `TurnPage`: the answer in a `PageReplyCard`, under its heading in bold, with when it ended at the
    // header's right, and its button to send the message again; the line of what was left out is not there.
    #[test]
    fn a_page_s_answer_is_in_a_card_with_its_heading_and_its_end() {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, "idle", false);
        assert!(drawn(cx, "reply-card"));
        let card = cx.debug_bounds("reply-card").expect("the card");
        let heading = cx.debug_bounds("reply-card-heading").expect("its heading");
        let speaker = cx.debug_bounds("reply-card-speaker").expect("its header");
        assert!(card.contains(&heading.center()));
        // `mt-2.5` under the header.
        assert!(heading.top() >= speaker.bottom() + px(10.), "{heading:?} {speaker:?}");
        assert!(drawn(cx, "reply-card-time"));
        assert!(drawn(cx, "reply-regenerate"), "the latest page's message, sent again");
        assert!(!drawn(cx, "page-steps"));
    }

    // `PageReplyCard`: while Claude works on the page, what it does, and the work in the background there and not over
    // the message box.
    #[test]
    fn the_page_claude_works_on_shows_what_it_does_and_its_work_in_the_background() {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, "busy", true);
        assert!(drawn(cx, "working-turn"));
        assert!(!drawn(cx, "reply-card"));
        assert!(drawn(cx, "background-list"));
        assert!(!drawn(cx, "background-tasks"));

        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, "idle", true);
        assert!(drawn(cx, "reply-card"));
        assert!(drawn(cx, "reply-agent"));
        assert!(drawn(cx, "background-list"), "動き続けているもの");
        assert!(!drawn(cx, "background-tasks"));
    }

    fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = bounds(cx, selector).center();
        cx.simulate_click(at, gpui::Modifiers::none());
        redraw_for_size(root, cx);
    }

    /// The conversation drawn again, and once more for the size of the pages' box it was laid out in.
    fn redraw_for_size(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..2 {
            root.update(cx, |root, cx| {
                root.redraw_conversation(cx);
                cx.notify();
            });
            cx.run_until_parked();
        }
    }

    /// The ids of the parts the conversation laid out to move over its layer.
    fn moving(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
        root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).laid_out_ids())
    }

    /// gasho-web's `turn` of `waiting-steps.test.tsx`, its entries' uuids and its calls' ids begun with `at`: the
    /// message `prompt`; the steps the agent wrote with set_steps (`steps`, their titles and states; none, no call of
    /// set_steps); a session it started; what it said (`answer`); and its call of `gasho-daemon session wait`.
    fn waiting_turn(at: &str, prompt: &str, steps: &[(&str, &str)], answer: &str) -> Vec<serde_json::Value> {
        let call = |n: u32, id: &str, name: &str, input: String| {
            json!({"uuid": format!("{at}{n}"), "role": "assistant", "blocks": [
                {"type": "tool_use", "id": format!("{at}-{id}"), "name": name, "input": input}
            ]})
        };
        let result = |n: u32, id: &str| {
            json!({"uuid": format!("{at}{n}"), "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": format!("{at}-{id}"), "content": "ok"}
            ]})
        };
        let bash = |command: &str| json!({ "command": command }).to_string();
        let mut turn =
            vec![json!({"uuid": format!("{at}0"), "role": "user", "blocks": [{"type": "text", "text": prompt}]})];
        if !steps.is_empty() {
            let steps: Vec<_> = (steps.iter())
                .map(|(title, status)| json!({"title": title, "status": status}))
                .collect();
            turn.push(call(
                1,
                "s",
                "mcp__gasho__set_steps",
                json!({ "steps": steps }).to_string(),
            ));
            turn.push(result(2, "s"));
        }
        turn.extend([
            call(3, "c", "Bash", bash("gasho-daemon session launch")),
            result(4, "c"),
            json!({"uuid": format!("{at}5"), "role": "assistant", "blocks": [{"type": "text", "text": answer}]}),
            call(
                6,
                "w",
                "Bash",
                bash("gasho-daemon session wait --for 'sub PR のマージ' --then '報告する'"),
            ),
            result(7, "w"),
        ]);
        turn
    }

    /// The steps of gasho-web's `turn`: two done, the one now, one to come.
    const STEPS: [(&str, &str); 4] = [
        ("親の Issue を起票", "completed"),
        ("sub-issue を立てる", "completed"),
        ("sub PR と必須のチェック", "in_progress"),
        ("自動マージ", "pending"),
    ];

    /// s1, `status`, its agent waiting to go on since some time (`awaiting`), with the pages of `turns` (each its
    /// entries), on the latest.
    fn show(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        status: &str,
        awaiting: bool,
        turns: &[Vec<serde_json::Value>],
    ) {
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let mut session = json!({"sessionId": "s1", "cwd": "/repo", "status": status, "managed": true});
            if awaiting {
                session["awaiting"] =
                    json!({"for": "sub PR のマージ", "then": "報告する", "at": 1_797_131_040_000.0_f64});
            }
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [session]
            }]))
            .unwrap();
            let mut index = 0;
            let listed: Vec<serde_json::Value> = (turns.iter())
                .map(|entries| {
                    let turn = json!({
                        "index": index, "uuid": entries[0]["uuid"], "prompt": entries[0]["blocks"][0]["text"],
                        "ts": "2026-12-13T03:00:00Z", "endTs": "2026-12-13T03:40:00Z"
                    });
                    index += entries.len();
                    turn
                })
                .collect();
            let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
            transcript.entries = serde_json::from_value(json!(turns.concat())).unwrap();
            transcript.turns = serde_json::from_value(json!(listed)).unwrap();
            transcript.revision += 1;
        });
        redraw_for_size(root, cx);
    }

    // gasho-web's `CardWithSteps` (4rtofl/Gasho.Epic#734): while the agent waits with steps not done, the latest page
    // shows its card, which says since when the agent works and not when the turn ended, with the steps beside it in
    // place of what the agent does. Where the pages' box is at least 1000px wide, at the card's right with no frame,
    // `gap-6`, `w-[300px]`, their heading level with the card's header; the card and the steps go out at the right of
    // the column by as much as there is room for, 16px off the box's edge, and at most 324px. The step now says what
    // the agent waits for and what it does then, its ring pulsing.
    #[test]
    fn while_the_agent_waits_with_steps_not_done_the_card_shows_with_the_steps_at_its_right() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        let turn = waiting_turn(
            "a",
            "Issue を立てて実装を任せて",
            &STEPS,
            "実装は別のセッションに任せました。",
        );
        show(&root, cx, "idle", true, &[turn]);
        assert!(!drawn(cx, "working-turn"));
        let card = bounds(cx, "reply-card");
        assert!(!drawn(cx, "reply-card-time"), "since when it works, not when it ended");
        let pages = bounds(cx, "session-page");
        assert!(pages.size.width >= px(1000.), "{pages:?}");
        assert!(!drawn(cx, "waiting-steps-line"));

        let aside = bounds(cx, "waiting-steps-aside");
        assert_eq!(aside.size.width, px(300.));
        assert_eq!(aside.left(), card.right() + px(24.));
        assert_eq!(aside.top(), card.top());
        assert_eq!(bounds(cx, "waiting-steps-heading").top(), card.top() + px(24.));
        let width = f32::from(pages.size.width);
        let column_right = pages.left() + px((width + COLUMN) / 2.);
        // `100cqw`: less the room the pages' box keeps for its scrollbar on each side.
        let out = 324_f32.min((width - 12. - COLUMN) / 2. - 16.);
        assert!(
            (aside.right() - column_right - px(out)).abs() < px(0.5),
            "{aside:?} in {pages:?}"
        );

        assert!(drawn(cx, "waiting-step-3"));
        assert!(!drawn(cx, "waiting-step-4"), "4 steps");
        let now = bounds(cx, "waiting-step-2");
        assert!(
            now.contains(&bounds(cx, "waiting-for").center()),
            "under the step now only"
        );
        assert!(now.contains(&bounds(cx, "step-mark-in_progress").center()));
        assert!(bounds(cx, "waiting-step-3").contains(&bounds(cx, "step-mark-pending").center()));
        assert!(moving(&root, cx).iter().any(|id| id == "step-mark-ping-page-0-2"));
    }

    // `motion-reduce:hidden` on the ring's pulse.
    #[test]
    fn where_the_os_asks_for_less_motion_the_ring_of_the_step_now_does_not_pulse() {
        let mut app = TestAppContext::single();
        app.update(|cx| super::super::anim::set_motion_reduced(cx, true));
        let (root, cx) = window(&mut app, "idle", false);
        show(
            &root,
            cx,
            "idle",
            true,
            &[waiting_turn("a", "任せて", &STEPS, "任せました。")],
        );
        assert!(drawn(cx, "step-mark-in_progress"));
        assert!(moving(&root, cx).iter().all(|id| !id.starts_with("step-mark-ping")));
    }

    // `sticky top-[calc(20px*var(--chat-scale,1)_-_10px)]`: scrolled past the card's top, the steps stay 10px under
    // the top of the pages' box, within the card's row; no taller than the box is over the message box, less 50px
    // (`max-h-[calc(var(--transcript-height,100dvh)_-_20px*var(--chat-scale,1)_-_30px)]`), their list scrolling under
    // their heading. Scrolled to the end, they still end over the card's bottom (8px over, as the pages end 32px under
    // the message box, `pb-8`).
    #[test]
    fn the_steps_at_the_right_stick_to_the_top_of_the_box_within_the_card_s_row() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        cx.simulate_resize(size(px(1400.), px(500.)));
        let answer: Vec<String> = (1..=40).map(|i| format!("{i} 行目の答え。")).collect();
        let steps: Vec<(String, &str)> = (1..=12)
            .map(|i| {
                (
                    format!("工程 {i}"),
                    if i < 6 {
                        "completed"
                    } else if i == 6 {
                        "in_progress"
                    } else {
                        "pending"
                    },
                )
            })
            .collect();
        let steps: Vec<(&str, &str)> = steps.iter().map(|(title, status)| (title.as_str(), *status)).collect();
        show(
            &root,
            cx,
            "idle",
            true,
            &[waiting_turn("a", "任せて", &steps, &answer.join("\n\n"))],
        );
        let viewport = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.scroll.bounds());
        let under = root.read_with(cx, |root, _| match &root.screen {
            Screen::Connected(live) => detail::under_composer(live),
            _ => 0.,
        });
        let aside = bounds(cx, "waiting-steps-aside");
        assert!(
            aside.size.height <= viewport.size.height - px(under + 50.) + px(0.5),
            "{aside:?} in {viewport:?}"
        );
        assert!(bounds(cx, "waiting-steps-list").size.height > bounds(cx, "waiting-steps-scroll").size.height);
        assert!(bounds(cx, "waiting-steps-scroll").top() > bounds(cx, "waiting-steps-heading").bottom());
        let thumbs = super::super::scrollbar::thumbs_on("waiting-steps-scroll-page-0");
        assert_eq!(thumbs.map(|thumbs| thumbs.len()), Some(1), "its scrollbar");

        let card = bounds(cx, "reply-card");
        let scroll = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.scroll.clone());
        let past = card.top() - viewport.top() + px(100.);
        scroll.set_offset(point(px(0.), -past));
        redraw_for_size(&root, cx);
        assert_eq!(bounds(cx, "reply-card").top(), card.top() - past);
        assert_eq!(bounds(cx, "waiting-steps-aside").top(), viewport.top() + px(10.));

        scroll.set_offset(point(px(0.), px(-100_000.)));
        redraw_for_size(&root, cx);
        let (aside, card) = (bounds(cx, "waiting-steps-aside"), bounds(cx, "reply-card"));
        assert_eq!(aside.top(), viewport.top() + px(10.));
        assert_eq!(aside.bottom(), card.bottom() - px(8.));
    }

    // Where the pages' box is narrower than 1000px, a line over the card (`gap-2`) says how far the steps are and the
    // step now, a bar a step, and opens the list on a press and closes it on another.
    #[test]
    fn where_the_box_is_narrow_a_line_over_the_card_opens_the_steps() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        cx.simulate_resize(size(px(900.), px(900.)));
        show(
            &root,
            cx,
            "idle",
            true,
            &[waiting_turn("a", "任せて", &STEPS, "任せました。")],
        );
        assert!(bounds(cx, "session-page").size.width < px(1000.));
        assert!(!drawn(cx, "waiting-steps-aside"));
        let (line, card) = (bounds(cx, "waiting-steps-line"), bounds(cx, "reply-card"));
        assert_eq!(card.top(), line.bottom() + px(8.));
        assert_eq!((line.left(), line.right()), (card.left(), card.right()));
        let button = bounds(cx, "waiting-steps-line-button");
        assert!(button.size.height >= px(44.), "{button:?}");
        assert!(button.contains(&bounds(cx, "step-mark-in_progress").center()));
        assert!(button.contains(&bounds(cx, "step-bar-in_progress").center()));
        assert!(!drawn(cx, "waiting-steps-list"));

        press(&root, cx, "waiting-steps-line-button");
        let list = bounds(cx, "waiting-steps-list");
        assert!(list.top() > button.bottom());
        assert!(list.contains(&bounds(cx, "waiting-for").center()));
        assert_eq!(
            bounds(cx, "reply-card").top(),
            bounds(cx, "waiting-steps-line").bottom() + px(8.)
        );

        press(&root, cx, "waiting-steps-line-button");
        assert!(!drawn(cx, "waiting-steps-list"));
    }

    // `@container/chat`: the steps go where the pages' box, as it is now, has them, once the window is made narrower or
    // wider; the box is laid out after the card, which is laid out again for it.
    #[test]
    fn the_steps_go_over_the_card_and_back_to_its_right_as_the_window_narrows_and_widens() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        cx.simulate_resize(size(px(1400.), px(900.)));
        show(
            &root,
            cx,
            "idle",
            true,
            &[waiting_turn("a", "任せて", &STEPS, "任せました。")],
        );
        assert!(drawn(cx, "waiting-steps-aside"));

        cx.simulate_resize(size(px(900.), px(900.)));
        cx.run_until_parked();
        assert!(!drawn(cx, "waiting-steps-aside"));
        assert!(drawn(cx, "waiting-steps-line"));

        cx.simulate_resize(size(px(1400.), px(900.)));
        cx.run_until_parked();
        assert!(drawn(cx, "waiting-steps-aside"));
        assert!(!drawn(cx, "waiting-steps-line"));
    }

    // gasho-web's `PageReplyCard` as before: while the agent works, with every step done, with no steps, and while it
    // does not wait.
    #[test]
    fn while_the_agent_works_with_every_step_done_with_no_steps_and_not_waiting_the_page_shows_as_before() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        let turn = waiting_turn("a", "任せて", &STEPS, "任せました。");
        show(&root, cx, "busy", false, &[turn[..5].to_vec()]);
        assert!(drawn(cx, "working-turn"));
        assert!(!drawn(cx, "reply-card"));
        assert!(!drawn(cx, "waiting-steps-aside"));

        let done = [("親の Issue を起票", "completed"), ("自動マージ", "completed")];
        show(
            &root,
            cx,
            "idle",
            true,
            &[waiting_turn("a", "任せて", &done, "終わりました。")],
        );
        assert!(drawn(cx, "working-turn"));
        assert!(!drawn(cx, "waiting-steps-aside"));

        show(
            &root,
            cx,
            "idle",
            true,
            &[waiting_turn("a", "待って", &[], "待ちます。")],
        );
        assert!(drawn(cx, "working-turn"));
        assert!(!drawn(cx, "waiting-steps-aside"));

        show(&root, cx, "idle", false, &[turn]);
        assert!(drawn(cx, "reply-card"));
        assert!(drawn(cx, "reply-card-time"));
        assert!(!drawn(cx, "waiting-steps-aside"));
        assert!(!drawn(cx, "waiting-steps-line"));
    }

    // gasho-web's `pagesBefore` while the agent waits: a page after a wait that waits again shows the steps it goes
    // on with from the page before; the page before shows its card alone.
    #[test]
    fn a_page_after_a_wait_that_waits_again_shows_the_steps_of_the_page_before() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        let before = waiting_turn(
            "a",
            "任せて",
            &[
                ("起票", "completed"),
                ("マージを待つ", "in_progress"),
                ("報告", "pending"),
            ],
            "任せました。",
        );
        let page = waiting_turn("b", "どう？", &[], "まだです。");
        show(&root, cx, "idle", true, &[before, page]);
        assert!(drawn(cx, "reply-card"));
        assert!(drawn(cx, "waiting-step-2"));
        assert!(!drawn(cx, "waiting-step-3"), "3 steps");
        assert!(bounds(cx, "waiting-step-1").contains(&bounds(cx, "waiting-for").center()));

        root.update(cx, |root, cx| root.go_page(0, cx));
        redraw_for_size(&root, cx);
        assert!(drawn(cx, "reply-card"));
        assert!(!drawn(cx, "waiting-steps-aside"));
    }

    // gasho-web's `StepsList`: a step before the last is as high as its mark and the line down to the next
    // (`my-[3px] min-h-3.5`), 40px, though its words take 34px with the room under them (`pb-3.5`).
    #[test]
    fn a_step_before_the_last_is_as_high_as_its_mark_and_the_line_down() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, "idle", false);
        let turn = waiting_turn(
            "a",
            "任せて",
            &[
                ("起票", "completed"),
                ("マージを待つ", "in_progress"),
                ("報告", "pending"),
            ],
            "任せました。",
        );
        show(&root, cx, "idle", true, &[turn]);
        let first = bounds(cx, "waiting-step-0");
        assert_eq!(first.size.height, px(20. + 3. + 14. + 3.), "{first:?}");
        assert_eq!(bounds(cx, "waiting-step-1").top(), first.bottom());
    }

    /// A window on the pages of s1 of m1, a session of `agent` (none: Claude Code's) stopped: a turn whose answer asked,
    /// then one whose answer was done, each titled from the mark its answer began with.
    fn of_agent<'a>(app: &'a mut TestAppContext, agent: Option<&str>) -> (Entity<Root>, &'a mut VisualTestContext) {
        let mut session = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true});
        if let Some(agent) = agent {
            session["agent"] = json!(agent);
        }
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [session]
            }]))
            .unwrap();
            let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
            transcript.loaded = true;
            transcript.entries = serde_json::from_value(json!([
                {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
                {"uuid": "e1", "role": "assistant", "blocks": [{"type": "text", "text": "❓ A と B のどちらで直しますか？"}]},
                {"uuid": "e2", "role": "user", "blocks": [{"type": "text", "text": "A で"}]},
                {"uuid": "e3", "role": "assistant", "blocks": [{"type": "text", "text": "✅ A で直しました。"}]}
            ]))
            .unwrap();
            transcript.turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "e0", "prompt": "直して", "ts": "2026-12-13T03:00:00Z",
                    "endTs": "2026-12-13T03:10:00Z", "title": {"text": "どちらで直すか", "state": "ask", "by": "mark"}},
                {"index": 2, "uuid": "e2", "prompt": "A で", "ts": "2026-12-13T03:20:00Z",
                    "endTs": "2026-12-13T03:40:00Z", "title": {"text": "A で直した", "state": "done", "by": "mark"}}
            ]))
            .unwrap();
            drop(transcript);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw_for_size(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    // gasho-web's `SessionPages`, whatever agent's session it is (4rtofl/Gasho.Epic#1090): Codex's and Antigravity's
    // conversations are in pages as Claude Code's are, with the ticks, the list and ←→, each page with its heading and
    // whether it ended done or asking. A gasho-daemon that lists no turns of theirs (one of before
    // 4rtofl/Gasho.Daemon#264) has the conversation shown as a whole, as before.
    #[test]
    fn the_sessions_of_codex_and_antigravity_are_in_pages_as_claude_code_s_are() {
        use gasho_gpui::state::ANTIGRAVITY;

        for agent in [None, Some(CODEX), Some(ANTIGRAVITY)] {
            let mut app = TestAppContext::single();
            let (root, cx) = of_agent(&mut app, agent);
            let states = root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                live.pages().map(|pages| pages.states(live.open_status()))
            });
            assert_eq!(states, Some(vec![TurnState::Ask, TurnState::Done]), "{agent:?}");
            let page_parts = ["session-page", "reply-card-heading", "reply-card-status", "reply-agent"];
            for selector in ["page-controls", "tick-0", "tick-1"].into_iter().chain(page_parts) {
                assert!(drawn(cx, selector), "{selector} on the latest page of {agent:?}");
            }

            // ← from the empty message box: the page that asked.
            cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
            cx.simulate_keystrokes("left");
            redraw(&root, cx);
            let cur = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2));
            assert_eq!(cur, 0, "{agent:?}");
            for selector in page_parts {
                assert!(drawn(cx, selector), "{selector} on the first page of {agent:?}");
            }

            // The list, a row a turn.
            cx.update(|window, cx| root.update(cx, |root, cx| root.open_turn_list(window, cx)));
            redraw(&root, cx);
            for selector in ["listed-tick-mark-0", "listed-tick-mark-1"] {
                assert!(drawn(cx, selector), "{selector} of {agent:?}");
            }

            // Read with its turns asked for, it came without.
            root.update(cx, |root, _| {
                let detail = root.detail_mut().unwrap();
                detail.paging.list_open = false;
                detail.transcript_mut().turns = None;
                detail.transcript_mut().asked_turns = true;
            });
            redraw(&root, cx);
            assert!(!drawn(cx, "session-page"), "{agent:?}");
            assert!(!drawn(cx, "page-controls"), "{agent:?}");
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod content_tests {
    use gpui::{Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::detail::layer_tests::Written;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    /// A window on the pages of s1 of m1, stopped, with the skill pdf: its turns `turns` of its entries `entries`, at the chat's text size `text_size`, and what was done
    /// from Gasho `operations`.
    fn window(
        app: &mut TestAppContext,
        entries: Value,
        turns: Value,
        operations: Value,
        text_size: u16,
    ) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.chat_text_size = text_size;
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}]
            }]))
            .unwrap();
            live.machines.operations = serde_json::from_value(operations).unwrap();
            let detail = live.detail.as_mut().unwrap();
            detail.skills = Some(vec![SkillInfo {
                name: "pdf".into(),
                description: Some("PDF を読む".into()),
            }]);
            detail.transcript_mut().loaded = true;
            detail.transcript_mut().entries = serde_json::from_value(entries).unwrap();
            detail.transcript_mut().turns = serde_json::from_value(turns).unwrap();
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
        (root, cx)
    }

    /// One turn, from 03:00 to 03:40, which Haiku titled.
    fn one_turn() -> Value {
        json!([{
            "index": 0, "uuid": "e0", "prompt": "直して", "ts": "2026-12-13T03:00:00Z",
            "endTs": "2026-12-13T03:40:00Z", "title": {"text": "直した", "state": "done", "by": "haiku"}
        }])
    }

    fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector}"))
            .center();
        cx.simulate_click(at, Modifiers::none());
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    // `flex flex-wrap` and `break-words`, 13px at any size of the chat's text; もう一度 is `rounded-full border px-2.5
    // py-0.5 text-xs`.
    #[test]
    fn why_a_page_could_not_be_read_goes_on_in_lines_over_a_round_button_to_read_it_again() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(
            &mut app,
            json!([{"uuid": "e9", "role": "user", "blocks": [{"type": "text", "text": "次"}]}]),
            json!([
                {"index": 0, "uuid": "e0", "prompt": "最初", "endTs": "2026-12-13T03:10:00Z"},
                {"index": 9, "uuid": "e9", "prompt": "次"}
            ]),
            json!([]),
            20,
        );
        let mut read_wrong = |why: String| {
            root.update(cx, |root, cx| {
                let detail = root.detail_mut().unwrap();
                detail.transcript_mut().start = 9;
                detail.set_not_read(Page::Older, &why);
                root.go_page(0, cx);
            });
            // Until the page has come in.
            for _ in 0..2 {
                root.update(cx, |root, cx| {
                    root.redraw_conversation(cx);
                    cx.notify();
                });
                cx.run_until_parked();
                cx.executor().advance_clock(Duration::from_secs(1));
            }
            ["page-failed", "page-error", "page-retry"].map(|part| cx.debug_bounds(part).expect(part))
        };
        let [_, error, retry] = read_wrong("切れました".into());
        assert!((error.center().y - retry.center().y).abs() <= px(1.), "on one line");
        assert_eq!(retry.size.height, px(16. + 4. + 2.));
        let [row, error, retry] = read_wrong("接続が切れたため、会話の続きを読み込めませんでした。".repeat(8));
        assert!(error.size.height >= px(2. * 13. * 1.8), "in lines: {error:?}");
        assert!(
            error.right() <= row.right() && retry.top() >= error.bottom(),
            "{row:?} {error:?} {retry:?}"
        );
        // Its frame is drawn, with no ground.
        let frame = cx.update(|window, _| {
            let scale = window.scale_factor();
            let place = retry.scale(scale);
            let near = |a: gpui::ScaledPixels, b: gpui::ScaledPixels| (a.0 - b.0).abs() <= 1.;
            (window.painted_quads().into_iter())
                .find(|quad| {
                    near(quad.bounds.origin.x, place.origin.x)
                        && near(quad.bounds.origin.y, place.origin.y)
                        && near(quad.bounds.size.width, place.size.width)
                })
                .expect("its frame")
        });
        assert!(frame.border_widths.top.0 > 0. && frame.corner_radii.top_left.0 * 2. >= frame.bounds.size.height.0);
    }

    // gasho-web's `TranscriptEntries` with `skills`: a page of a command typed, which shows its entries as they are.
    #[test]
    fn a_skill_used_on_the_page_of_a_command_typed_shows_its_arguments() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(
            &mut app,
            json!([
                {"uuid": "e0", "role": "system", "blocks": [
                    {"type": "text", "text": "<command-name>/check</command-name>"}
                ]},
                {"uuid": "e1", "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": "t1", "name": "Skill", "input": "{\"skill\":\"pdf\",\"args\":\"a.pdf\"}"}
                ]},
                {"uuid": "e2", "role": "user", "blocks": [
                    {"type": "tool_result", "toolUseId": "t1", "content": "Launching skill: pdf"}
                ]}
            ]),
            json!([{"index": 0, "uuid": "e0", "prompt": "/check", "endTs": "2026-12-13T03:40:00Z"}]),
            json!([]),
            16,
        );
        assert!(cx.debug_bounds("page-prompt").is_none(), "its entries as they are");
        click(&root, cx, "fold-1-0");
        assert!(cx.debug_bounds("fold-part-引数").is_some());
        assert!(cx.debug_bounds("fold-part-結果").is_some());
        assert!(cx.debug_bounds("fold-part-入力").is_none());
    }

    // gasho-web's `PageAnswers` and `answeredLines`: the instruction with its image said, what was answered from Gasho
    // under it, and the files Claude sent before its answer and after it.
    #[test]
    fn a_page_shows_what_was_answered_from_gasho_and_the_files_sent_around_its_answer() {
        let mut app = TestAppContext::single();
        let sent = |id: &str, path: &str, kind: &str| {
            json!({"type": "tool_use", "id": id, "name": "SendUserFile", "input": "{}",
                "sent": {"files": [{"path": path, "kind": kind}]}})
        };
        let (_, cx) = window(
            &mut app,
            json!([
                {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}, {"type": "image"}]},
                {"uuid": "e1", "role": "assistant", "blocks": [sent("f1", "/repo/a.png", "image")]},
                {"uuid": "e2", "role": "user", "blocks": [{"type": "tool_result", "toolUseId": "f1", "content": "ok"}]},
                {"uuid": "e3", "role": "assistant", "blocks": [{"type": "text", "text": "直しました。"}]},
                {"uuid": "e4", "role": "assistant", "blocks": [sent("f2", "/repo/b.txt", "file")]}
            ]),
            one_turn(),
            json!([
                {"machine": "m1", "sessionId": "s1", "event": "Gasho:permission.answer", "at": 1_797_131_100_000.0_f64,
                    "summary": "[allow] Bash ls"},
                {"machine": "m1", "sessionId": "s1", "event": "Gasho:permission.answer", "at": 1_797_130_200_000.0_f64,
                    "summary": "[allow] before the turn"}
            ]),
            16,
        );
        let bounds = |cx: &mut VisualTestContext, selector: &'static str| {
            cx.debug_bounds(selector).unwrap_or_else(|| panic!("{selector}"))
        };
        let prompt = bounds(cx, "page-prompt");
        assert!(
            prompt.contains(&bounds(cx, "image-mark").center()),
            "画像, in the instruction"
        );
        let answered = bounds(cx, "page-answered");
        // `-mt-3` under the instruction's `mb-6`.
        assert_eq!(answered.top(), prompt.bottom() + px(12.));
        let (before, answer, after) = (
            bounds(cx, "page-sent-1"),
            bounds(cx, "page-answer-3"),
            bounds(cx, "page-sent-4"),
        );
        assert!(answered.bottom() < before.top());
        assert!(before.bottom() <= answer.top() && answer.bottom() <= after.top());
    }

    /// A window on the first of `pages` pages, on which Claude sent a GIF that stands still until it is played.
    #[cfg(feature = "canary")]
    fn on_a_page_with_a_gif(app: &mut TestAppContext, pages: usize) -> (Entity<Root>, &mut VisualTestContext) {
        use gasho_gpui::media_controller::Outcome;

        use super::super::tests::gif;

        let image = gpui::Image::from_bytes(gpui::ImageFormat::Gif, gif(&[10, 10]));
        let sent = json!({"type": "tool_use", "id": "f1", "name": "SendUserFile", "input": "{}",
            "sent": {"files": [{"path": "/repo/a.gif", "kind": "image"}]}});
        let text = |text: &str| json!({"type": "text", "text": text});
        let entries: Vec<Value> = (0..pages)
            .flat_map(|page| {
                let answer = if page == 0 { sent.clone() } else { text("はい。") };
                [
                    json!({"uuid": format!("e{}", 2 * page), "role": "user", "blocks": [text("撮って")]}),
                    json!({"uuid": format!("e{}", 2 * page + 1), "role": "assistant", "blocks": [answer]}),
                ]
            })
            .collect();
        let turns: Vec<Value> = (0..pages)
            .map(|page| {
                json!({"index": 2 * page, "uuid": format!("e{}", 2 * page), "prompt": "撮って",
                    "endTs": format!("2026-12-13T03:{}:00Z", 10 + page)})
            })
            .collect();
        let (root, cx) = window(app, entries.into(), turns.into(), json!([]), 16);
        root.update(cx, |root, cx| {
            super::super::anim::set_motion_reduced(cx, true);
            let image = image.to_image_data(cx.svg_renderer()).expect("a GIF");
            let detail = root.detail_mut().unwrap();
            detail.media.put("/repo/a.gif", Outcome::Loaded(image));
            root.go_page(0, cx);
        });
        cx.run_until_parked();
        (root, cx)
    }

    // 4rtofl/Gasho.Epic#1271: the layer draws an image that moves over the page, so what lies over the page's end is
    // drawn there after it, and is pressed as before.
    #[cfg(feature = "canary")]
    #[test]
    fn the_way_to_the_latest_page_is_drawn_after_an_image_that_moves() {
        let mut app = TestAppContext::single();
        let (root, cx) = on_a_page_with_a_gif(&mut app, 2);
        let ids = root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).laid_out_ids());
        assert_eq!(ids.len(), 2, "{ids:?}");
        assert!(ids[0].starts_with("play-"), "{ids:?}");
        assert_eq!(ids[1], "over-the-images");

        let picks = root.read_with(cx, |root, _| root.detail_ref().unwrap().text_picks.clone());
        let heading = "撮って";
        let [from, to] = [0, heading.len()].map(|at| picks.place_in(heading, at).expect("the page's heading"));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        assert_eq!(picks.text().as_deref(), Some(heading));

        let pill = cx
            .debug_bounds("page-latest")
            .expect("the way to the latest page")
            .center();
        cx.simulate_mouse_down(pill, MouseButton::Left, Modifiers::none());
        assert_eq!(picks.text(), None, "a press lets go of the text picked on the page");
        cx.simulate_mouse_up(pill, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("page-latest").is_none());
    }

    // In a narrow window the list of the turns comes up over the page's end: it is pressed there, and not the way to the
    // latest page behind it, which the layer draws.
    #[cfg(feature = "canary")]
    #[test]
    fn the_sheet_over_the_way_to_the_latest_page_is_what_is_pressed() {
        use super::layer_tests::{later, sheet_opened};

        let mut app = TestAppContext::single();
        let (root, cx) = on_a_page_with_a_gif(&mut app, 12);
        sheet_opened(&root, cx);
        later(&root, cx, Duration::from_secs(5));
        let pill = cx.debug_bounds("page-latest").expect("it is behind the sheet").center();
        let sheet = cx.debug_bounds("turn-sheet").expect("the sheet");
        assert!(sheet.contains(&pill), "{sheet:?} {pill:?}");
        cx.simulate_mouse_down(pill, MouseButton::Left, Modifiers::none());
        let grabbed = root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            detail.paging.sheet.grab.is_some()
        });
        assert!(grabbed, "the sheet is pressed");
        cx.simulate_mouse_up(pill, MouseButton::Left, Modifiers::none());
        let page = root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(12));
        assert_ne!(page, 11, "the latest page");
    }

    // The px sizes of gasho-web's pages stay as they are at any text size picked; the page's lines are 1.8 times
    // their text.
    #[test]
    fn the_sizes_given_in_px_on_a_page_are_not_multiplied_by_the_text_size() {
        let entries = json!([
            {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "e1", "role": "assistant", "blocks": [{"type": "text", "text": "直しました。"}]}
        ]);
        let header = |text_size: u16| {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, entries.clone(), one_turn(), json!([]), text_size);
            cx.debug_bounds("page-header").expect("its header").size.height
        };
        // `text-[13px]`, on a line of 1.8 (to the pixels drawn).
        let at_16 = header(16);
        assert!((at_16 - px(13. * 1.8)).abs() <= px(0.5), "{at_16:?}");
        assert_eq!(header(20), at_16);
    }

    // 4rtofl/Gasho.Epic#1239 (V2), as the browser's `line-clamp-2` of what a typed skill does in gasho-web's
    // `SkillTags`, and of the last line of its `TickPreview`: of one long line, and of lines of their own.
    #[test]
    fn what_a_typed_skill_does_and_a_tick_s_preview_past_two_lines_are_cut_with_an_ellipsis() {
        let one = |text: &str| text.repeat(40);
        let lines = |text: &str| [text; 4].join("\n");
        for (description, prompt, cut) in [
            ("PDF を読む".to_owned(), "/pdf a.pdf".to_owned(), false),
            (one("PDF の字と表を読み、"), one("この資料を読んで、"), true),
            (
                lines("PDF の字と表を読みます。"),
                lines("この資料を読んでください。"),
                true,
            ),
        ] {
            let written = std::sync::Arc::new(Written::default());
            let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
            let (root, cx) = window(
                &mut app,
                json!([
                    {"uuid": "e0", "role": "system", "blocks": [{"type": "text", "text": "/pdf a.pdf"}]},
                    {"uuid": "e1", "role": "assistant", "blocks": [{"type": "text", "text": "読みました。"}]}
                ]),
                json!([{"index": 0, "uuid": "e0", "prompt": prompt, "ts": "2026-12-13T03:00:00Z",
                    "endTs": "2026-12-13T03:40:00Z", "title": {"text": "読んだ", "state": "done", "by": "haiku"}}]),
                json!([]),
                16,
            );
            root.update(cx, |root, cx| {
                let skills = root.detail_mut().unwrap().skills.as_mut().unwrap();
                skills[0].description = Some(description.clone());
                root.redraw_conversation(cx);
                cx.notify();
            });
            cx.run_until_parked();
            assert_eq!(written.cut(&description), cut, "{description}");

            let tick = cx.debug_bounds("tick-0").expect("the turn's tick");
            written.clear();
            cx.simulate_mouse_move(tick.center(), None, Modifiers::none());
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            assert!(cx.debug_bounds("tick-preview").is_some(), "its preview");
            assert_eq!(written.cut(&format!("あなた: {prompt}")), cut, "{prompt}");
        }
    }

    // gasho-web's `UsedSkills`: a tag pressed under the answer opens what the skill does and how it was used, and
    // pressed again closes it; the page turned, it is closed.
    #[test]
    fn a_skill_used_pressed_under_the_answer_tells_how_it_was_used() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(
            &mut app,
            json!([
                {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "読んで"}]},
                {"uuid": "e1", "role": "assistant", "ts": "2026-12-13T03:01:00Z", "blocks": [
                    {"type": "tool_use", "name": "Skill", "input": "{\"skill\":\"pdf\",\"args\":\"a.pdf\"}"}
                ]},
                {"uuid": "e2", "role": "assistant", "blocks": [{"type": "tool_use", "name": "Read", "input": "{}"}]},
                {"uuid": "e3", "role": "assistant", "blocks": [{"type": "text", "text": "読みました。"}]},
                {"uuid": "e4", "role": "user", "blocks": [{"type": "text", "text": "次"}]},
                {"uuid": "e5", "role": "assistant", "blocks": [{"type": "text", "text": "はい。"}]}
            ]),
            json!([
                {"index": 0, "uuid": "e0", "prompt": "読んで", "endTs": "2026-12-13T03:10:00Z"},
                {"index": 4, "uuid": "e4", "prompt": "次", "endTs": "2026-12-13T03:20:00Z"}
            ]),
            json!([]),
            16,
        );
        root.update(cx, |root, cx| root.go_page(0, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("used-skill-details").is_none());
        click(&root, cx, "used-skill-0");
        let open = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.skill_open)
        };
        assert_eq!(open(&root, cx), Some((0, 0)));
        let details = cx.debug_bounds("used-skill-details").expect("its details");
        assert!(details.top() >= cx.debug_bounds("used-skill-0").unwrap().bottom());
        click(&root, cx, "used-skill-0");
        assert_eq!(open(&root, cx), None);
        assert!(cx.debug_bounds("used-skill-details").is_none());

        click(&root, cx, "used-skill-0");
        root.update(cx, |root, cx| root.go_page(1, cx));
        root.update(cx, |root, cx| root.go_page(0, cx));
        cx.run_until_parked();
        assert_eq!(open(&root, cx), None);
    }
}
