// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of HTML of the open session, and the view each has on its pages: what gasho-hub tells of them, what is to be
//! asked of it, and what there is to draw. Nothing here sends or draws: what is to be sent, and the images drawn no more,
//! wait for [`Root::with_html`](super::super::Root::with_html).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range as Rows;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use gasho_gpui::browser::input::MouseAction;
use gasho_gpui::browser::{Frames, Input, PageSpace, Rect};
use gasho_gpui::html::source::{self, Source};
use gasho_gpui::html::{
    self, Blocked, CAP, Closed, Focus, Frame, Kept, Layout, Opened, Page, Place, Reason, Request, Reveal, Select,
    State, Theme, is_enough, shown_height, to_close,
};
use gasho_gpui::i18n;
use gasho_gpui::state::ReplyHtml;
use gpui::{App, Bounds, FocusHandle, Pixels, RenderImage, ScrollHandle, SharedString, Task, Window};

use super::super::browser_panel::NO_ANSWER;
use super::super::browser_panel::hands::Hands;
use super::super::browser_panel::select::Menu;
use super::super::theme::is_light;

/// How high a card's page is until its height is known.
const UNMEASURED: f32 = 200.;

/// A card: the ticket, and the number of the entry of the conversation it is in, whichever way that is shown.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(in crate::ui) struct Key {
    pub(super) entry: u64,
    pub(super) ticket: String,
}

impl Key {
    /// The id of the `part` of the card.
    pub(super) fn id(&self, part: &str) -> SharedString {
        format!("html-{}-{}-{part}", self.entry, self.ticket).into()
    }
}

/// The frame drawn.
pub(super) struct Drawn {
    pub(super) image: Arc<RenderImage>,
    pub(super) seq: u64,
    /// Where it starts in the page.
    pub(super) top: f32,
    pub(super) css: (f32, f32),
    /// gasho-daemon was told that it was taken.
    pub(super) taken: bool,
}

/// The page's selected text asked for.
pub(super) struct Copying {
    pub(super) request: String,
    /// It goes from the page once it is copied.
    pub(super) cut: bool,
}

pub(super) enum View {
    /// To be opened, once it is seen and the working server is there.
    Waiting,
    Opening {
        request: String,
        layout: Layout,
    },
    Open(Box<Open>),
    /// Why there is none; `offline`, it is opened again as the working server is back.
    Failed {
        error: String,
        offline: bool,
    },
}

pub(super) struct Open {
    id: String,
    frames: Frames,
    pub(super) frame: Option<Drawn>,
    decoding: Option<Task<()>>,
    /// The newest frame that came while another was decoded.
    next: Option<Frame>,
    /// The layout last asked for, with what of the page gasho-daemon was last told is seen.
    layout: Layout,
    /// The first layout of the place it is shown in: a frame of one before it is of another place.
    since: u32,
    /// The layout to ask for once the size stays the same.
    wanted: Option<Layout>,
    settling: Option<Task<()>>,
    /// Whether gasho-daemon was told that it is seen.
    shown: bool,
    pub(super) hands: Hands,
    pub(super) caret: Option<Focus>,
    /// The list of a `<select>` of the page.
    pub(super) select: Option<Menu>,
    copying: Option<Copying>,
}

/// The source of a page, in the rows it is shown in.
pub(super) struct Text {
    pub(super) text: String,
    pub(super) rows: Vec<Rows<usize>>,
    /// The row with the most characters.
    pub(super) widest: usize,
}

impl Text {
    fn new(text: String) -> Self {
        let rows = source::rows(&text);
        let widest = (0..rows.len()).max_by_key(|&row| rows[row].len()).unwrap_or(0);
        Self { text, rows, widest }
    }
}

/// The source being read, a part at a time.
struct Reading {
    request: String,
    page: String,
    offset: u64,
    text: String,
}

pub(in crate::ui) struct Card {
    pub(super) html: ReplyHtml,
    pub(super) view: View,
    /// What was last told of the pages, kept while there is no view.
    state: Option<State>,
    /// Of its pages: the app's as the card came, until it is turned.
    pub(super) theme: Theme,
    /// All of the page is shown, however tall it is.
    pub(super) open: bool,
    /// The height the page shown had last, until its own is known.
    last: Option<f32>,
    blocked: HashMap<String, Blocked>,
    /// The addresses the page was kept from are shown.
    pub(super) blocked_open: bool,
    /// The source is shown.
    pub(super) source_open: bool,
    /// The source goes into the clipboard once it is read.
    copies: bool,
    sources: HashMap<String, Rc<Text>>,
    reading: Option<Reading>,
    pub(super) source_error: Option<String>,
    pub(super) source_scroll: ScrollHandle,
    /// The keys are the page's while it has the focus.
    pub(super) focus: FocusHandle,
    /// Something was done in the page.
    used: bool,
    /// The last thing done in it was by a key: what takes the keys next is brought into view.
    keyed: bool,
    seen: bool,
    seen_at: u64,
}

/// Where a card's page was laid out in the conversation, and what of it can be seen there.
#[derive(Clone, Copy)]
pub(super) struct Laid {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) mask: Bounds<Pixels>,
}

/// What the cards are shown in, as the window is drawn.
pub(super) struct Now<'a> {
    pub(super) machine: &'a str,
    pub(super) session: &'a str,
    /// A view can be opened.
    pub(super) can: bool,
    /// The name of the working server, while it is offline.
    pub(super) offline: Option<String>,
    /// The conversation is on the screen.
    pub(super) laid: bool,
    /// Nothing of the window is seen, or something lies over all of it.
    pub(super) hidden: bool,
    pub(super) scale: f32,
}

/// What is to be done in a while.
#[derive(Default)]
pub(super) struct Todo {
    /// The views whose size is to have stayed the same.
    pub(super) settle: Vec<Key>,
    /// The sources asked for, by their requests.
    pub(super) reads: Vec<(Key, String)>,
}

/// What became of the source asked for.
pub(super) enum Copied {
    Text(String),
    Failed(String),
}

/// What came of a part of the source.
#[derive(Default)]
pub(super) struct Told {
    /// What is to be copied, or why it cannot be.
    pub(super) copied: Option<(Key, Copied)>,
    /// The request of the next part.
    pub(super) next: Option<(Key, String)>,
}

#[derive(Default)]
struct Out {
    requests: Vec<Request>,
    images: Vec<Arc<RenderImage>>,
}

#[derive(Default)]
pub(in crate::ui) struct Cards {
    cards: HashMap<Key, Card>,
    laid: HashMap<Key, Laid>,
    /// Those drawn since the conversation was last drawn: one is drawn once.
    drawn: HashSet<Key>,
    /// What of the conversation is painted: its pages go on under the message box's corners.
    painted: Option<Bounds<Pixels>>,
    /// The card shown in the panel beside the conversation, and the place its page goes in there.
    side: Option<Key>,
    side_area: Option<Bounds<Pixels>>,
    /// The card whose page has the keys.
    active: Option<Key>,
    /// What of a page is to be brought into view, in CSS px of the page.
    reveal: Option<(Key, Rect)>,
    can: bool,
    offline: Option<String>,
    /// Counts the times the cards were synced.
    tick: u64,
    /// Counts the changes the conversation is drawn again for.
    looks: u64,
    /// Another frame, or what is drawn over the pages, is to be drawn.
    redraw: bool,
    out: Out,
}

/// The cards of a session, which its [`Detail`](super::super::Detail) and [`Root`](super::super::Root) share.
pub(in crate::ui) type Shared = Rc<RefCell<Cards>>;

fn next_request() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    format!("gpui-html-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// Where the page of a frame `css` large goes in `bounds`: in a card, as wide as it, from its top; in the panel, at its
/// own size.
pub(super) fn space_in(bounds: Bounds<Pixels>, place: Place, css: (f32, f32)) -> Option<PageSpace> {
    let origin = (f32::from(bounds.left()), f32::from(bounds.top()));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if place == Place::Panel {
        return PageSpace::fit(origin, (width, height), css);
    }
    (css.0 > 0. && width > 0. && height > 0.).then(|| PageSpace {
        origin,
        size: (width, height),
        css: (css.0, height * css.0 / width),
    })
}

/// Where a view is shown, as large as what of it is `seen`, from its top.
#[derive(Clone, Copy)]
struct Placed {
    place: Place,
    size: (f32, f32),
    seen: Option<(f32, f32)>,
}

impl Placed {
    fn layout(&self, scale: f32) -> Layout {
        let height = match self.place {
            Place::Card => CAP,
            Place::Panel => self.size.1,
        };
        Layout::new(self.place, (self.size.0, height), scale)
    }

    /// What is seen of the page in a card, and how much of it the card shows, in CSS px of a page `width` wide.
    fn seen_of(&self, width: u32) -> Option<((f32, f32), f32)> {
        let k = width as f32 / self.size.0.max(1.);
        let (top, bottom) = self.seen.filter(|_| self.place == Place::Card)?;
        Some(((top * k, bottom * k), self.size.1 * k))
    }

    fn range(&self, width: u32) -> Option<html::Range> {
        let (seen, height) = self.seen_of(width)?;
        html::range(seen, height)
    }
}

impl Open {
    fn new(id: String, layout: Layout) -> Self {
        Self {
            id,
            frames: Frames::default(),
            frame: None,
            decoding: None,
            next: None,
            since: layout.layout,
            layout,
            wanted: None,
            settling: None,
            shown: true,
            hands: Hands::default(),
            caret: None,
            select: None,
            copying: None,
        }
    }

    fn took(&self, seq: u64, out: &mut Out) {
        out.requests.push(Request::FrameAck {
            view: self.id.clone(),
            seq,
        });
    }

    /// The frame drawn is of what is not shown any more.
    fn drop_frame(&mut self, out: &mut Out) {
        let next = self.next.take().map(|frame| frame.seq);
        let untaken = self.frame.take().and_then(|drawn| {
            let seq = (!drawn.taken).then_some(drawn.seq);
            out.images.push(drawn.image);
            seq
        });
        if let Some(seq) = next.or(untaken) {
            self.took(seq, out);
        }
    }

    /// Lets go of all that is held in `page`.
    fn let_go(&mut self, page: Option<&str>, out: &mut Out) {
        let let_go = self.hands.let_go();
        if let Some(page) = page {
            for input in let_go {
                out.requests.push(Request::Input {
                    view: self.id.clone(),
                    page: page.to_owned(),
                    input,
                });
            }
        }
        self.hands.elsewhere();
    }

    /// Tells gasho-daemon where and how large the view is, and what of it is seen, as far as that changed; whether its
    /// size is to be told once it stays the same.
    fn follow(&mut self, placed: Option<Placed>, page: Option<&str>, scale: f32, out: &mut Out) -> bool {
        let mut settle = false;
        if let Some(placed) = placed {
            let mut asked = placed.layout(scale);
            if asked.place != self.layout.place {
                self.let_go(page, out);
                self.drop_frame(out);
                asked.layout = self.layout.layout + 1;
                asked.range = placed.range(asked.width);
                self.since = asked.layout;
                self.wanted = None;
                self.settling = None;
                self.lay_out(asked, out);
            } else if placed.seen.is_none() || asked.is_as(&self.layout) {
                self.wanted = None;
                self.settling = None;
            } else if !self.wanted.is_some_and(|wanted| wanted.is_as(&asked)) {
                self.wanted = Some(asked);
                settle = true;
            }
        }
        match placed.filter(|placed| placed.seen.is_some()) {
            None if self.shown => {
                self.shown = false;
                self.layout.range = None;
                self.drop_frame(out);
                self.show(out);
            }
            None => {}
            Some(placed) => {
                let enough = placed
                    .seen_of(self.layout.width)
                    .is_none_or(|(seen, height)| (self.layout.range).is_some_and(|told| is_enough(told, seen, height)));
                if !self.shown || !enough {
                    self.shown = true;
                    self.layout.range = placed.range(self.layout.width);
                    self.show(out);
                }
            }
        }
        settle
    }

    fn show(&self, out: &mut Out) {
        out.requests.push(Request::Show {
            view: self.id.clone(),
            shown: self.shown,
            range: self.layout.range,
        });
    }

    fn lay_out(&mut self, layout: Layout, out: &mut Out) {
        self.layout = layout;
        out.requests.push(Request::Layout {
            view: self.id.clone(),
            layout,
        });
    }
}

impl Card {
    fn new(html: ReplyHtml, focus: FocusHandle) -> Self {
        Self {
            html,
            view: View::Waiting,
            state: None,
            theme: if is_light() { Theme::Light } else { Theme::Dark },
            open: false,
            last: None,
            blocked: HashMap::new(),
            blocked_open: false,
            source_open: false,
            copies: false,
            sources: HashMap::new(),
            reading: None,
            source_error: None,
            source_scroll: ScrollHandle::new(),
            focus,
            used: false,
            keyed: false,
            seen: false,
            seen_at: 0,
        }
    }

    pub(super) fn opened(&self) -> Option<&Open> {
        match &self.view {
            View::Open(open) => Some(open),
            _ => None,
        }
    }

    fn opened_mut(&mut self) -> Option<&mut Open> {
        match &mut self.view {
            View::Open(open) => Some(open),
            _ => None,
        }
    }

    /// The page shown.
    pub(super) fn page_id(&self) -> Option<&str> {
        match &self.state {
            Some(state) => Some(&state.page),
            None => self.html.pages.first().map(|page| page.id.as_str()),
        }
    }

    /// What was told of it.
    pub(super) fn page(&self) -> Option<&Page> {
        let state = self.state.as_ref()?;
        state.pages.iter().find(|page| page.id == state.page)
    }

    /// The ids and the titles of the pages.
    pub(super) fn pages(&self) -> Vec<(String, String)> {
        match &self.state {
            Some(state) => (state.pages.iter())
                .map(|page| (page.id.clone(), page.title.clone()))
                .collect(),
            None => (self.html.pages.iter())
                .map(|page| (page.id.clone(), page.title.clone()))
                .collect(),
        }
    }

    /// Where the pages came from, from the session's folder.
    pub(super) fn path(&self) -> &str {
        match &self.state {
            Some(state) => &state.path,
            None => &self.html.path,
        }
    }

    /// Why the page shown is not, while the others are.
    pub(super) fn page_error(&self) -> Option<&str> {
        self.page()?.error.as_ref().map(|error| error.text.as_str())
    }

    fn height(&self) -> Option<f32> {
        self.page().and_then(|page| page.height).or(self.last)
    }

    /// A list of the page is open: the mouse and the keys are the list's.
    pub(super) fn has_select(&self) -> bool {
        self.opened().is_some_and(|open| open.select.is_some())
    }

    pub(super) fn measured(&self) -> bool {
        self.height().is_some()
    }

    /// The page is taller than the card shows by itself.
    pub(super) fn is_tall(&self) -> bool {
        self.height().is_some_and(html::is_cut)
    }

    /// How high the card shows the page.
    pub(super) fn shown_height(&self) -> f32 {
        self.height()
            .map_or(UNMEASURED, |height| shown_height(height, self.open))
    }

    /// What the page shown was kept from.
    pub(super) fn blocked(&self) -> Option<&Blocked> {
        self.blocked.get(self.page_id()?)
    }

    pub(super) fn source(&self) -> Option<Rc<Text>> {
        self.sources.get(self.page_id()?).cloned()
    }

    fn close(&mut self, out: &mut Out) {
        self.reading = None;
        if let View::Open(open) = std::mem::replace(&mut self.view, View::Waiting) {
            out.images.extend(open.frame.map(|drawn| drawn.image));
            out.requests.push(Request::Close { view: open.id });
        }
    }

    /// The view is gone, with no word to gasho-daemon.
    fn lose(&mut self, now: View, out: &mut Out) {
        self.reading = None;
        if let View::Open(open) = std::mem::replace(&mut self.view, now) {
            out.images.extend(open.frame.map(|drawn| drawn.image));
        }
    }

    /// Asks for the source of the page shown, where it is wanted and not there; the request.
    fn read_source(&mut self, out: &mut Out) -> Option<String> {
        if !(self.source_open && self.source_error.is_none() || self.copies) || self.source().is_some() {
            return None;
        }
        let page = self.page_id()?.to_owned();
        if self.reading.as_ref().is_some_and(|reading| reading.page == page) {
            return None;
        }
        self.reading = Some(Reading {
            request: String::new(),
            page,
            offset: 0,
            text: String::new(),
        });
        self.read_on(out)
    }

    /// Asks for the part of the source from where it was read to.
    fn read_on(&mut self, out: &mut Out) -> Option<String> {
        let View::Open(open) = &self.view else {
            self.reading = None;
            return None;
        };
        let reading = self.reading.as_mut()?;
        reading.request = next_request();
        out.requests.push(Request::SourceGet {
            view: open.id.clone(),
            request_id: reading.request.clone(),
            page: reading.page.clone(),
            offset: reading.offset,
        });
        Some(reading.request.clone())
    }

    fn source_failed(&mut self, error: String) -> Option<Copied> {
        self.reading = None;
        self.source_error = Some(error.clone());
        std::mem::take(&mut self.copies).then_some(Copied::Failed(error))
    }
}

impl Cards {
    pub(super) fn get(&self, key: &Key) -> Option<&Card> {
        self.cards.get(key)
    }

    /// The card `key` to change: the conversation is drawn again.
    pub(super) fn change(&mut self, key: &Key) -> Option<&mut Card> {
        self.looks += 1;
        self.cards.get_mut(key)
    }

    /// The card `key`, as it is drawn: made as it first is; none where it is drawn already.
    pub(super) fn draw(&mut self, key: &Key, html: &ReplyHtml, cx: &App) -> Option<&Card> {
        if !self.drawn.insert(key.clone()) {
            return None;
        }
        Some(
            self.cards
                .entry(key.clone())
                .or_insert_with(|| Card::new(html.clone(), cx.focus_handle())),
        )
    }

    pub(in crate::ui) fn looks(&self) -> u64 {
        self.looks
    }

    pub(super) fn offline(&self) -> Option<&str> {
        self.offline.as_deref()
    }

    pub(super) fn side(&self) -> Option<&Key> {
        self.side.as_ref()
    }

    /// Where its page goes in the panel, as that was laid out last.
    pub(super) fn side_area(&self) -> Option<Bounds<Pixels>> {
        self.side_area
    }

    pub(super) fn active(&self) -> Option<&Key> {
        self.active.as_ref()
    }

    /// The conversation is drawn anew: what it has of the cards is told again.
    pub(in crate::ui) fn forget_drawn(&mut self) {
        self.drawn.clear();
        self.laid.clear();
    }

    pub(super) fn lay(&mut self, key: &Key, laid: Laid) {
        self.laid.insert(key.clone(), laid);
    }

    /// Whether what of the conversation is painted is another now.
    pub(super) fn paint(&mut self, mask: Bounds<Pixels>) -> bool {
        self.painted.replace(mask) != Some(mask)
    }

    pub(super) fn laid(&self, key: &Key) -> Option<Laid> {
        self.laid.get(key).copied()
    }

    /// What of the conversation is painted.
    pub(super) fn painted(&self) -> Option<Bounds<Pixels>> {
        self.painted
    }

    /// The cards whose pages are seen in the conversation.
    pub(super) fn seen_in_conversation(&self) -> Vec<(Key, Laid)> {
        let mut seen: Vec<_> = (self.laid.iter())
            .filter(|(key, _)| self.side.as_ref() != Some(*key))
            .filter(|(key, _)| self.cards.get(*key).is_some_and(|card| card.seen))
            .map(|(key, laid)| (key.clone(), *laid))
            .collect();
        seen.sort_by_key(|(_, laid)| laid.bounds.top());
        seen
    }

    pub(super) fn is_focused(&self, window: &Window) -> bool {
        self.focused(window).is_some()
    }

    /// The card whose page the focus is on.
    pub(super) fn focused(&self, window: &Window) -> Option<Key> {
        (self.cards.iter())
            .find(|(_, card)| card.focus.is_focused(window))
            .map(|(key, _)| key.clone())
    }

    /// What is to be sent, and the images drawn no more; whether another frame is to be drawn.
    pub(super) fn take(&mut self) -> (Vec<Request>, Vec<Arc<RenderImage>>, bool) {
        let out = std::mem::take(&mut self.out);
        (out.requests, out.images, std::mem::take(&mut self.redraw))
    }

    fn placed(&self, key: &Key, now: &Now) -> Option<Placed> {
        let size = |bounds: Bounds<Pixels>| (f32::from(bounds.size.width), f32::from(bounds.size.height));
        if self.side.as_ref() == Some(key) {
            let area = self.side_area?;
            return Some(Placed {
                place: Place::Panel,
                size: size(area),
                seen: (!now.hidden).then(|| (0., size(area).1)),
            });
        }
        let laid = self.laid(key)?;
        let shows = laid.bounds.intersect(&laid.mask);
        let seen = now.laid && !now.hidden && shows.size.width > Pixels::ZERO && shows.size.height > Pixels::ZERO;
        let from_top = |y: Pixels| f32::from(y - laid.bounds.top());
        Some(Placed {
            place: Place::Card,
            size: size(laid.bounds),
            seen: seen.then(|| (from_top(shows.top()), from_top(shows.bottom()))),
        })
    }

    /// Opens the views seen, tells of each where it is and what of it is seen, and closes those that are too many.
    pub(super) fn sync(&mut self, now: &Now) -> Todo {
        let mut todo = Todo::default();
        self.tick += 1;
        let back = !std::mem::replace(&mut self.can, now.can) && now.can;
        if self.offline != now.offline {
            self.offline.clone_from(&now.offline);
            self.looks += 1;
        }
        let places: HashMap<Key, Placed> = (self.cards.keys())
            .filter_map(|key| Some((key.clone(), self.placed(key, now)?)))
            .collect();
        let mut to_open = Vec::new();
        for (key, card) in &mut self.cards {
            let placed = places.get(key).copied();
            card.seen = placed.is_some_and(|placed| placed.seen.is_some());
            if card.seen {
                card.seen_at = self.tick;
            }
            if back && matches!(card.view, View::Failed { offline: true, .. }) {
                card.view = View::Waiting;
                self.looks += 1;
            }
            // Until the panel is laid out, there is no telling how large it is there.
            if self.side_area.is_none() && self.side.as_ref() == Some(key) {
                continue;
            }
            let page = card.page_id().map(str::to_owned);
            match &mut card.view {
                View::Waiting => to_open.extend(placed.filter(|_| card.seen && now.can).map(|at| (key.clone(), at))),
                View::Open(open) => {
                    if open.follow(placed, page.as_deref(), now.scale, &mut self.out) {
                        todo.settle.push(key.clone());
                    }
                    todo.reads
                        .extend(card.read_source(&mut self.out).map(|request| (key.clone(), request)));
                }
                _ => {}
            }
        }
        for (key, placed) in to_open {
            self.make_room();
            let Some(card) = self.cards.get_mut(&key) else { continue };
            let mut layout = placed.layout(now.scale);
            layout.range = placed.range(layout.width);
            let request = next_request();
            self.out.requests.push(Request::Open {
                request_id: request.clone(),
                machine: now.machine.to_owned(),
                session_id: now.session.to_owned(),
                ticket: key.ticket.clone(),
                page: card.state.as_ref().map(|state| state.page.clone()),
                theme: card.theme,
                layout,
            });
            card.view = View::Opening { request, layout };
        }
        todo
    }

    /// Closes the views gasho-hub would have too many with one more.
    fn make_room(&mut self) {
        let (keys, views): (Vec<Key>, Vec<Kept>) = (self.cards.iter())
            .filter(|(_, card)| matches!(card.view, View::Opening { .. } | View::Open(_)))
            .map(|(key, card)| {
                let kept = Kept {
                    held: card.seen || self.side.as_ref() == Some(key),
                    used: card.used,
                    seen_at: card.seen_at,
                };
                (key.clone(), kept)
            })
            .unzip();
        for i in to_close(&views) {
            if let Some(card) = self.cards.get_mut(&keys[i]) {
                card.close(&mut self.out);
                card.used = false;
            }
        }
    }

    pub(super) fn settling(&mut self, key: &Key, task: Task<()>) {
        if let Some(open) = self.cards.get_mut(key).and_then(Card::opened_mut) {
            open.settling = Some(task);
        }
    }

    /// The size of the view stayed the same.
    pub(super) fn settled(&mut self, key: &Key) {
        let Some(open) = self.cards.get_mut(key).and_then(Card::opened_mut) else {
            return;
        };
        if let Some(wanted) = open.wanted.take() {
            let layout = Layout {
                layout: open.layout.layout + 1,
                range: open.layout.range,
                ..wanted
            };
            open.lay_out(layout, &mut self.out);
        }
    }

    fn view(&mut self, id: &str) -> Option<(Key, &mut Card)> {
        (self.cards.iter_mut())
            .find(|(_, card)| card.opened().is_some_and(|open| open.id == id))
            .map(|(key, card)| (key.clone(), card))
    }

    pub(super) fn opened(&mut self, opened: Opened) {
        let found = (self.cards.values_mut()).find_map(|card| match &card.view {
            View::Opening { request, layout } if *request == opened.request_id => Some((*layout, card)),
            _ => None,
        });
        let Some((layout, card)) = found else {
            // It was given up as it was opened: only now has the view an id to be closed by.
            self.out
                .requests
                .extend(opened.view.map(|view| Request::Close { view }));
            return;
        };
        card.view = match opened.view {
            Some(view) => View::Open(Box::new(Open::new(view, layout))),
            None => View::Failed {
                error: opened.error.unwrap_or_else(|| i18n::text(NO_ANSWER).into()),
                offline: opened.reason == Some(Reason::Offline),
            },
        };
        self.looks += 1;
    }

    /// The card whose pages were told of, and how high it showed them before.
    pub(super) fn told(&mut self, state: State) -> Option<(Key, f32)> {
        let (key, card) = self.view(&state.view)?;
        let before = card.shown_height();
        let moved = card.state.is_some() && card.page_id() != Some(state.page.as_str());
        if let Some(height) = card.height() {
            card.last = Some(height);
        }
        card.state = Some(state);
        if moved {
            card.source_error = None;
        }
        let mut out = Out::default();
        if let Some(open) = card.opened_mut().filter(|_| moved) {
            open.drop_frame(&mut out);
            open.hands.elsewhere();
            open.caret = None;
            open.select = None;
        }
        self.out.requests.append(&mut out.requests);
        self.out.images.append(&mut out.images);
        self.looks += 1;
        Some((key, before))
    }

    /// The frame, where it is to be decoded now.
    pub(super) fn frame(&mut self, frame: Frame) -> Option<(Key, Frame)> {
        let (key, card) = self.view(&frame.view)?;
        let page = card.page_id().map(str::to_owned);
        let open = card.opened_mut()?;
        let newest = open.frames.take(frame.seq, &frame.page, page.as_deref());
        if !newest || !open.shown || frame.layout < open.since {
            let request = Request::FrameAck {
                view: frame.view,
                seq: frame.seq,
            };
            self.out.requests.push(request);
            None
        } else if open.decoding.is_some() {
            // The one it takes the place of is told taken with it.
            open.next = Some(frame);
            None
        } else {
            Some((key, frame))
        }
    }

    pub(super) fn decoding(&mut self, key: &Key, task: Task<()>) {
        if let Some(open) = self.cards.get_mut(key).and_then(Card::opened_mut) {
            open.decoding = Some(task);
        }
    }

    /// The frame `seq` of `page`, of the view's `layout`, was decoded; the next to decode.
    pub(super) fn decoded(
        &mut self,
        key: &Key,
        (view, page, layout): (&str, &str, u32),
        seq: u64,
        drawn: Option<Drawn>,
    ) -> Option<Frame> {
        let card = self.cards.get_mut(key)?;
        let shows = card.page_id() == Some(page);
        let open = card.opened_mut().filter(|open| open.id == view)?;
        open.decoding = None;
        let next = open.next.take();
        match drawn.filter(|_| shows && open.shown && layout >= open.since) {
            Some(drawn) => {
                self.out
                    .images
                    .extend(open.frame.replace(drawn).map(|before| before.image));
                self.redraw = true;
            }
            None => open.took(seq, &mut self.out),
        }
        next
    }

    /// The frame is on the screen: gasho-daemon may send another.
    pub(super) fn frame_drawn(&mut self, key: &Key) {
        let Some(open) = self.cards.get_mut(key).and_then(Card::opened_mut) else {
            return;
        };
        if let Some(drawn) = open.frame.as_mut().filter(|drawn| !drawn.taken) {
            drawn.taken = true;
            let seq = drawn.seq;
            open.took(seq, &mut self.out);
        }
    }

    pub(super) fn blocked(&mut self, blocked: Blocked) {
        if let Some((_, card)) = self.view(&blocked.view) {
            card.blocked.insert(blocked.page.clone(), blocked);
            self.looks += 1;
        }
    }

    pub(super) fn focus(&mut self, focus: Focus) {
        let Some((key, card)) = self.view(&focus.view) else {
            return;
        };
        if card.page_id() != Some(focus.page.as_str()) {
            return;
        }
        let reveals = focus.rect.filter(|_| card.keyed);
        if let Some(open) = card.opened_mut() {
            open.caret = Some(focus);
        }
        if let Some(rect) = reveals {
            self.bring(key, rect);
        }
        self.redraw = true;
    }

    /// Not where the person did nothing in the page: it does not move the conversation by itself.
    pub(super) fn revealed(&mut self, reveal: Reveal) {
        if let Some((key, card)) = self.view(&reveal.view)
            && card.used
        {
            self.bring(key, reveal.rect);
        }
    }

    /// `rect` of the page is to be brought into view: all of the page is shown where the card shows only its start.
    fn bring(&mut self, key: Key, rect: Rect) {
        if self.side.as_ref() == Some(&key) {
            return;
        }
        let Some(card) = self.cards.get_mut(&key) else { return };
        if card.is_tall() && !card.open && rect.y + rect.height > CAP {
            card.open = true;
            self.looks += 1;
        }
        self.reveal = Some((key, rect));
        self.redraw = true;
    }

    /// Where in the window what is to be brought into view is, once its card is laid out as high as it is to be.
    pub(super) fn take_reveal(&mut self) -> Option<Bounds<Pixels>> {
        let (key, _) = self.reveal.as_ref()?;
        let laid = self.laid(key)?;
        let height = self.cards.get(key)?.shown_height();
        if (f32::from(laid.bounds.size.height) - height).abs() > 1. {
            return None;
        }
        let (key, rect) = self.reveal.take()?;
        let width = self.cards.get(&key)?.opened()?.layout.width as f32;
        let space = space_in(laid.bounds, Place::Card, (width, 0.))?;
        Some(super::super::browser_panel::page::bounds_of(space.rect_to_window(rect)))
    }

    /// The list of a `<select>` opened, or closed. One that comes once the keys have gone from its page is given up.
    pub(super) fn selects(&mut self, select: Select) {
        let active = self.active.clone();
        let Some((key, card)) = self.view(&select.view) else {
            return;
        };
        let has_keys = active == Some(key);
        let Some(open) = card.opened_mut() else { return };
        match select.list {
            Some(_) if !has_keys => self.out.requests.push(Request::SelectChoose {
                view: select.view,
                page: select.page,
                id: select.id,
                selected: None,
            }),
            Some(list) => open.select = Some(Menu::new(select.id, select.page, list)),
            None => {
                open.select.take_if(|menu| menu.id == select.id);
            }
        }
        self.redraw = true;
    }

    /// What `f` does with the list open in the page that has the keys: no other has one ([`Self::selects`]).
    pub(super) fn with_select<R>(&mut self, f: impl FnOnce(&mut Menu) -> R) -> Option<R> {
        let open = self.cards.get_mut(self.active.as_ref()?)?.opened_mut()?;
        open.select.as_mut().map(f)
    }

    pub(super) fn answer_select(&mut self, chosen: bool) {
        for open in self.cards.values_mut().filter_map(Card::opened_mut) {
            if let Some(menu) = open.select.take() {
                let (page, id, selected) = menu.answer(chosen);
                self.out.requests.push(Request::SelectChoose {
                    view: open.id.clone(),
                    page,
                    id,
                    selected,
                });
                self.redraw = true;
            }
        }
    }

    pub(super) fn closed(&mut self, closed: Closed) {
        let Some((_, card)) = self.view(&closed.view) else {
            return;
        };
        let now = match closed.reason {
            Reason::Idle => View::Waiting,
            reason => View::Failed {
                error: closed.error,
                offline: reason == Reason::Offline,
            },
        };
        let mut out = Out::default();
        card.used = false;
        card.lose(now, &mut out);
        self.out.images.append(&mut out.images);
        self.looks += 1;
    }

    /// A message of the view `view` was refused; the message `request`, whose refusal ends what waits for it.
    pub(super) fn refused(&mut self, view: Option<&str>, request: Option<&str>, error: &str) -> Option<Copied> {
        let (_, card) = self.view(view?)?;
        let request = request?;
        if let Some(open) = card.opened_mut() {
            open.copying.take_if(|copying| copying.request == request);
        }
        if card.reading.as_ref().is_none_or(|reading| reading.request != request) {
            return None;
        }
        let failed = card.source_failed(error.to_owned());
        self.looks += 1;
        failed
    }

    /// The page the person picked: it shows once it is told ([`Self::told`]).
    pub(super) fn pick_page(&mut self, key: &Key, page: &str) {
        let Some(card) = self.cards.get_mut(key) else { return };
        let before = card.page_id().map(str::to_owned);
        match &mut card.view {
            View::Open(open) => {
                open.let_go(before.as_deref(), &mut self.out);
                self.out.requests.push(Request::PageSelect {
                    view: open.id.clone(),
                    page: page.to_owned(),
                });
            }
            // It is the one the view is opened with.
            _ => {
                if let Some(state) = &mut card.state {
                    page.clone_into(&mut state.page);
                    self.looks += 1;
                }
            }
        }
    }

    pub(super) fn turn_theme(&mut self, key: &Key) {
        let Some(card) = self.change(key) else { return };
        card.theme = card.theme.other();
        let theme = card.theme;
        if let Some(view) = card.opened().map(|open| open.id.clone()) {
            self.out.requests.push(Request::Theme { view, theme });
        }
    }

    /// Reads the page shown again; opens the view again where there is none.
    pub(super) fn reload(&mut self, key: &Key) {
        let Some(card) = self.change(key) else { return };
        let page = card.page_id().map(str::to_owned);
        match &card.view {
            View::Open(open) => {
                let request = page.map(|page| Request::Reload {
                    view: open.id.clone(),
                    page,
                });
                self.out.requests.extend(request);
            }
            View::Failed { .. } => card.view = View::Waiting,
            _ => {}
        }
    }

    /// Shows the card in the panel beside the conversation; none, in the conversation again.
    pub(super) fn show_beside(&mut self, key: Option<Key>) {
        if self.side != key {
            self.answer_select(false);
            self.side = key;
            self.side_area = None;
            self.looks += 1;
            self.redraw = true;
        }
    }

    /// The place the page goes in, in the panel; whether it is another.
    pub(super) fn beside_at(&mut self, area: Bounds<Pixels>) -> bool {
        self.side.is_some() && self.side_area.replace(area) != Some(area)
    }

    /// Where the page is drawn, for the places of the window and of the page to be told from one another.
    pub(super) fn space(&self, key: &Key) -> Option<PageSpace> {
        let css = self.cards.get(key)?.opened()?.frame.as_ref()?.css;
        if self.side.as_ref() == Some(key) {
            space_in(self.side_area?, Place::Panel, css)
        } else {
            space_in(self.laid(key)?.bounds, Place::Card, css)
        }
    }

    /// The page of the card has the keys; none, no page has.
    pub(super) fn activate(&mut self, key: Option<Key>) {
        if self.active == key {
            return;
        }
        if let Some(before) = self.active.take() {
            self.answer_select(false);
            if let Some(card) = self.cards.get_mut(&before) {
                let page = card.page_id().map(str::to_owned);
                if let Some(open) = card.opened_mut() {
                    open.let_go(page.as_deref(), &mut self.out);
                }
            }
        }
        self.active = key;
        self.redraw = true;
    }

    /// What is done with the hands of the page of `key`: what comes of it goes to the page. Whether the rest is to be
    /// sent frame by frame ([`Self::frame_passed`]).
    pub(super) fn does(&mut self, key: &Key, f: impl FnOnce(&mut Hands) -> Option<Input>) -> bool {
        let Some(card) = self.cards.get_mut(key).filter(|card| card.page_error().is_none()) else {
            return false;
        };
        let Some(page) = card.page_id().map(str::to_owned) else {
            return false;
        };
        let View::Open(open) = &mut card.view else { return false };
        let Some(input) = f(&mut open.hands) else { return false };
        match &input {
            Input::Mouse {
                action: MouseAction::Move | MouseAction::Leave,
                ..
            } => {}
            input => {
                card.used = true;
                card.keyed = matches!(input, Input::Key { .. });
            }
        }
        for input in open.hands.pace.push(input) {
            self.out.requests.push(Request::Input {
                view: open.id.clone(),
                page: page.clone(),
                input,
            });
        }
        open.hands.pace.running() && open.hands.pacing.is_none()
    }

    pub(super) fn pacing(&mut self, key: &Key, task: Task<()>) {
        if let Some(open) = self.cards.get_mut(key).and_then(Card::opened_mut) {
            open.hands.pacing = Some(task);
        }
    }

    /// Sends the moves and the turns of the wheel kept for this frame; whether another is to be waited for.
    pub(super) fn frame_passed(&mut self, key: &Key) -> bool {
        let Some(card) = self.cards.get_mut(key) else {
            return false;
        };
        let page = card.page_id().map(str::to_owned);
        let Some((open, page)) = card.opened_mut().zip(page) else {
            return false;
        };
        for input in open.hands.pace.tick() {
            self.out.requests.push(Request::Input {
                view: open.id.clone(),
                page: page.clone(),
                input,
            });
        }
        let running = open.hands.pace.running();
        if !running {
            open.hands.pacing = None;
        }
        running
    }

    /// Asks for the text selected in the page; the request.
    pub(super) fn copy_selection(&mut self, key: &Key, cut: bool) -> Option<String> {
        let card = self.cards.get_mut(key)?;
        let page = card.page_id()?.to_owned();
        let open = card.opened_mut()?;
        let request = next_request();
        open.copying = Some(Copying {
            request: request.clone(),
            cut,
        });
        self.out.requests.push(Request::SelectionGet {
            view: open.id.clone(),
            request_id: request.clone(),
            page,
        });
        Some(request)
    }

    /// The card that asked for the selected text by `request`, which is waited for no more.
    pub(super) fn copied_selection(&mut self, request: &str) -> Option<(Key, Copying)> {
        self.cards.iter_mut().find_map(|(key, card)| {
            let copying = card
                .opened_mut()?
                .copying
                .take_if(|copying| copying.request == request)?;
            Some((key.clone(), copying))
        })
    }

    pub(super) fn toggle_source(&mut self, key: &Key) {
        if let Some(card) = self.change(key) {
            card.source_open = !card.source_open;
            card.source_error = None;
        }
    }

    /// The source to copy, if it is there; it is copied once it is, or why it cannot be.
    pub(super) fn copy_source(&mut self, key: &Key) -> Option<Copied> {
        let card = self.change(key)?;
        if let Some(source) = card.source() {
            return Some(Copied::Text(source.text.clone()));
        }
        if let View::Failed { error, .. } = &card.view {
            return Some(Copied::Failed(error.clone()));
        }
        card.copies = true;
        card.source_error = None;
        None
    }

    /// A part of the source.
    pub(super) fn source(&mut self, source: Source) -> Told {
        let Some((key, card)) = self.view(&source.view) else {
            return Told::default();
        };
        let Some(reading) = (card.reading.as_mut())
            .filter(|reading| reading.request == source.request_id && reading.offset == source.offset)
        else {
            return Told::default();
        };
        if let Some(error) = source.error {
            let copied = card.source_failed(error).map(|failed| (key, failed));
            self.looks += 1;
            return Told { copied, next: None };
        }
        reading.text.push_str(&source.text);
        // One that does not go on would be read for ever.
        if let Some(next) = source.next.filter(|next| *next > reading.offset) {
            reading.offset = next;
            let mut out = Out::default();
            let request = card.read_on(&mut out);
            self.out.requests.append(&mut out.requests);
            return Told {
                copied: None,
                next: request.map(|request| (key, request)),
            };
        }
        let mut copied = None;
        if let Some(reading) = card.reading.take() {
            if std::mem::take(&mut card.copies) {
                copied = Some((key, Copied::Text(reading.text.clone())));
            }
            card.sources.insert(reading.page, Rc::new(Text::new(reading.text)));
        }
        self.looks += 1;
        Told { copied, next: None }
    }

    /// The part of the source asked for by `request` did not come.
    pub(super) fn source_late(&mut self, key: &Key, request: &str) -> Option<Copied> {
        let card = self.cards.get_mut(key)?;
        if card.reading.as_ref()?.request != request {
            return None;
        }
        let failed = card.source_failed(i18n::text_with(
            "html-source-not-read",
            [("error", i18n::text(NO_ANSWER).into())],
        ));
        self.looks += 1;
        failed
    }

    /// How many views there are, or are asked for, and how many cards.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn asked(&self) -> (usize, usize) {
        let has = |card: &&Card| matches!(card.view, View::Opening { .. } | View::Open(_));
        (self.cards.values().filter(has).count(), self.cards.len())
    }

    /// The session goes from the screen: all of the views are closed.
    pub(super) fn leave(&mut self) {
        for card in self.cards.values_mut() {
            card.close(&mut self.out);
        }
        self.side = None;
        self.side_area = None;
        self.active = None;
        self.reveal = None;
    }

    /// The connection to gasho-hub was lost, and the views with it: they are opened again once it is back.
    pub(super) fn disconnected(&mut self) {
        for card in self.cards.values_mut() {
            if matches!(card.view, View::Opening { .. } | View::Open(_)) {
                card.lose(View::Waiting, &mut self.out);
            }
            card.used = false;
            card.copies = false;
        }
        self.can = false;
        self.looks += 1;
    }
}
