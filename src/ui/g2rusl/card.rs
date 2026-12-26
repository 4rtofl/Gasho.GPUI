// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of the replies as they are worked: each with its values, kept while the app runs by the session, the entry
//! of its transcript and the ticket, so that they stay as the conversation is left and shown again. Nothing of it is
//! asked of gasho-daemon. That a message was sent from a card is also kept in the settings, for the work it starts not
//! to be started again after the app was.
//!
//! The text of a card is an agent's, and is not trusted: `g2rusl` bounds what it takes to run, and a card whose text
//! stops keeps what it showed ([`Card::change`]).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Duration;

use g2rusl::tree::{NodeId, Part, Press};
use g2rusl::{Live, Now, Program, Refused, State, Tree, Value};
use gasho_gpui::reply_visual::cards::follow::Follow;
use gasho_gpui::reply_visual::cards::layout;
use gpui::{App, ElementId, EntityId, SharedString, WeakEntity, Window};
use web_time::Instant;

use super::controls::{Slid, Written};
use super::player;
use super::pull::Pulled;
use super::scene;
use crate::ui::Root;
use crate::ui::anim::motion_reduced;

#[cfg(all(test, target_os = "linux"))]
pub(super) use seen::forget;

/// How many cards are kept as they are, and of how many more their values alone.
pub(in crate::ui) const KEPT: usize = 64;
const PUT_AWAY: usize = 512;
/// How many cards a message was sent from are kept in the settings.
const SENT: usize = 1000;
/// The most a clock goes on in a frame: after a stop, it goes on from where it was.
const FRAME: f64 = 0.1;
/// How often the conversation is drawn again at most for what a clock changes in it, the drawings aside.
const REDRAW: Duration = Duration::from_millis(100);

/// Which card it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::ui) struct Key {
    pub(in crate::ui) machine: String,
    pub(in crate::ui) session: String,
    /// The entry of the transcript it is in: where that is among the others changes as older ones are read.
    pub(in crate::ui) uuid: String,
    pub(in crate::ui) ticket: String,
}

impl Key {
    /// As the settings keep it.
    fn saved(&self) -> String {
        format!("{}/{}/{}/{}", self.machine, self.session, self.uuid, self.ticket)
    }

    /// The card as what sends a message again knows it (`Root::regenerate`)…
    pub(super) fn sender(&self) -> String {
        format!("g2:{}:{}", self.uuid, self.ticket)
    }

    /// …and the card of `session` it is by that.
    fn of_sender((machine, session): &(String, String), sender: &str) -> Option<Self> {
        let (uuid, ticket) = sender.strip_prefix("g2:")?.rsplit_once(':')?;
        Some(Self {
            machine: machine.clone(),
            session: session.clone(),
            uuid: uuid.to_owned(),
            ticket: ticket.to_owned(),
        })
    }
}

/// The numbers of a drawing on their way to where they are set.
#[derive(Default)]
pub(super) struct Chase {
    pub(super) follow: Follow,
    pub(super) last: Option<Instant>,
}

struct Inner {
    program: Program,
    state: State,
    now: Now,
    tree: Rc<Tree>,
    /// The tree the conversation was last drawn with.
    drawn: Rc<Tree>,
    /// Why the text could not go on.
    trouble: Option<String>,
    sent: bool,
    /// The button of `tree` it was sent from, while the app that sent it runs.
    sent_from: Option<NodeId>,
    /// Why the message was not sent.
    error: Option<SharedString>,
    /// Whether its text has a clock: not known before it was asked for once.
    clocks: Option<bool>,
    /// When its clocks went on last: none while they stand.
    last: Option<Instant>,
    /// Its text may tell where its sound is (`sound()`).
    hears: bool,
    /// Its clocks go on, or its sound where the text tells where that is.
    running: bool,
}

pub(in crate::ui) struct Card {
    pub(in crate::ui) key: Key,
    inner: RefCell<Inner>,
    /// The conversation it is in, and the window's root.
    pub(super) view: Cell<Option<EntityId>>,
    pub(super) root: RefCell<Option<WeakEntity<Root>>>,
    /// How wide it was drawn last, by where: a reply may have its ticket twice, once in a quote.
    widths: RefCell<HashMap<SharedString, f32>>,
    /// It is seen: drawn where the conversation shows it, in the window at the front.
    pub(super) seen: Cell<bool>,
    /// In how many places it is shown ([`Shown`]).
    shown: Cell<usize>,
    redrawn: Cell<Option<Instant>>,
    /// The parts folded and unfolded by hand, by their order.
    pub(super) unfolded: RefCell<HashMap<usize, bool>>,
    /// By the part a drawing is, and which of its drawings.
    pub(super) chases: RefCell<HashMap<(NodeId, usize), Chase>>,
    /// What the mouse went down on in a drawing, and the name of that.
    pub(super) pressing: RefCell<Option<(SharedString, Press)>>,
    /// The words of the button the mouse went down on.
    pub(super) aimed: RefCell<Option<Arc<str>>>,
    /// Its scenes, as they are turned and drawn.
    pub(super) scenes: RefCell<HashMap<scene::Key, scene::Stage>>,
    /// The fields that are written in, and what is pulled.
    pub(super) written: RefCell<HashMap<SharedString, Written>>,
    pub(super) pulled: RefCell<HashMap<SharedString, Pulled>>,
    /// The slider a finger moves.
    pub(super) slid: RefCell<Option<Slid>>,
    pub(super) live: super::live::Reading,
    /// Which sound of it could not be played, and why.
    unheard: RefCell<Option<(Arc<str>, String)>>,
    #[cfg(all(test, target_os = "linux"))]
    stop: Cell<bool>,
    #[cfg(all(test, target_os = "linux"))]
    ticked: Cell<usize>,
    #[cfg(all(test, target_os = "linux"))]
    pub(super) selectors: RefCell<Vec<String>>,
}

impl Card {
    fn new(key: Key, program: Program, kept: Option<&PutAway>, sent: bool) -> Option<Self> {
        let mut state = match kept {
            Some(kept) => program.restore(&kept.state),
            None => program.start(),
        };
        let mut now = Now::default();
        // Values kept from another version of the text may not do for it: from the first ones, then.
        let mut tree = match program.run(&mut state, &now) {
            Ok(tree) => tree,
            Err(_) => {
                state = program.start();
                now = Now::default();
                program.run(&mut state, &now).ok()?
            }
        };
        // No sound is on until it is pressed, whatever the text and the values kept say.
        let on = player::turned_on(&tree);
        if !on.is_empty() {
            for name in on {
                let _ = state.set(&name, false);
            }
            tree = program.run(&mut state, &now).ok()?;
        }
        let tree = Rc::new(tree);
        let hears = program.source().contains("sound");
        Some(Self {
            key,
            inner: RefCell::new(Inner {
                program,
                state,
                now,
                drawn: tree.clone(),
                tree,
                trouble: None,
                sent: sent || kept.is_some_and(|kept| kept.sent),
                sent_from: None,
                error: None,
                clocks: None,
                last: None,
                hears,
                running: false,
            }),
            view: Cell::default(),
            root: RefCell::default(),
            widths: RefCell::default(),
            seen: Cell::default(),
            shown: Cell::default(),
            redrawn: Cell::default(),
            unfolded: RefCell::default(),
            chases: RefCell::default(),
            pressing: RefCell::default(),
            aimed: RefCell::default(),
            scenes: RefCell::default(),
            written: RefCell::default(),
            pulled: RefCell::default(),
            slid: RefCell::default(),
            live: Default::default(),
            unheard: RefCell::default(),
            #[cfg(all(test, target_os = "linux"))]
            stop: Cell::default(),
            #[cfg(all(test, target_os = "linux"))]
            ticked: Cell::default(),
            #[cfg(all(test, target_os = "linux"))]
            selectors: RefCell::default(),
        })
    }

    pub(super) fn tree(&self) -> Rc<Tree> {
        self.inner.borrow().tree.clone()
    }

    /// The tree, for the conversation to draw.
    pub(super) fn draw(&self) -> Rc<Tree> {
        let mut inner = self.inner.borrow_mut();
        inner.drawn = inner.tree.clone();
        inner.drawn.clone()
    }

    pub(super) fn source(&self) -> String {
        self.inner.borrow().program.source().to_owned()
    }

    pub(super) fn lives(&self) -> Vec<Live> {
        self.inner.borrow().program.lives()
    }

    /// The card in words, as it is now.
    pub(in crate::ui) fn words(&self) -> String {
        g2rusl::describe(&self.tree())
    }

    pub(super) fn trouble(&self) -> Option<String> {
        self.inner.borrow().trouble.clone()
    }

    pub(super) fn error(&self) -> Option<SharedString> {
        self.inner.borrow().error.clone()
    }

    /// Whether a message was sent from it, or is on its way: it is worked no more.
    pub(in crate::ui) fn is_sent(&self) -> bool {
        self.inner.borrow().sent
    }

    /// Whether its clocks go on, or its sound where it tells where that is.
    pub(super) fn is_running(&self) -> bool {
        self.inner.borrow().running
    }

    pub(super) fn unheard(&self) -> Option<(Arc<str>, String)> {
        self.unheard.borrow().clone()
    }

    pub(super) fn say_unheard(&self, unheard: Option<(Arc<str>, String)>) {
        self.unheard.replace(unheard);
    }

    fn run(&self, inner: &mut Inner) -> Result<(), String> {
        #[cfg(all(test, target_os = "linux"))]
        if self.stop.take() {
            return Err("止めました".into());
        }
        let Inner {
            program, state, now, ..
        } = inner;
        let tree = program.run(state, now).map_err(|stopped| stopped.message.clone())?;
        if tree != *inner.tree {
            inner.tree = Rc::new(tree);
        }
        Ok(())
    }

    /// Changes its values by `change`, and shows what they give at once. A change its text cannot go on with is not
    /// made, and the card says so. One a message was sent from does not change.
    pub(super) fn change(&self, cx: &mut App, change: impl FnOnce(&mut State) -> Result<(), Refused>) {
        self.change_and_play(|_, was_off| was_off, cx, change);
    }

    /// Goes back to the first values. No sound is turned on by that, whatever the text says of it, and the one played
    /// stops: as when it was made, each is off until it is pressed.
    pub(super) fn reset(&self, cx: &mut App) {
        if let Some(name) = player::playing(&self.key) {
            self.play(&name, false, cx);
        }
        self.change_and_play(
            |_, _| false,
            cx,
            |state| {
                state.reset();
                Ok(())
            },
        );
    }

    /// Plays its sound `name` from its start, or stops it.
    pub(super) fn play(&self, name: &str, on: bool, cx: &mut App) {
        let asked = |sound: &str, was_off: bool| was_off || on && sound == name;
        self.change_and_play(asked, cx, |state| state.set(name, on));
        if !on && player::plays(&self.key, name) {
            // Stopped even where its text cannot go on with that. Another of its sounds goes on.
            player::leave(self);
        }
    }

    /// As [`Self::change`]. Of a sound that is on after it, `asked` says whether it is to be played, by its name and
    /// whether it was off before: a sound is also turned on by another control of its value.
    fn change_and_play(
        &self,
        asked: impl Fn(&str, bool) -> bool,
        cx: &mut App,
        change: impl FnOnce(&mut State) -> Result<(), Refused>,
    ) {
        let before = {
            let mut inner = self.inner.borrow_mut();
            if inner.sent {
                return;
            }
            let before = inner.state.clone();
            if change(&mut inner.state).is_err() {
                inner.state = before;
                return;
            }
            inner.trouble = match self.run(&mut inner) {
                Ok(()) => None,
                Err(why) => {
                    inner.state = before.clone();
                    Some(why)
                }
            };
            before
        };
        let was_off = |name: &str| before.get(name) == Some(&Value::Flag(false));
        player::follow(self, |name| asked(name, was_off(name)), cx);
        self.redraw(cx);
    }

    /// Its sound `name` is not played any more.
    pub(super) fn turn_off(&self, name: &str, cx: &mut App) {
        {
            let mut inner = self.inner.borrow_mut();
            inner.now.sound = 0.;
            let set = inner.state.set(name, false).is_ok();
            if set && let Err(why) = self.run(&mut inner) {
                inner.trouble = Some(why);
            }
        }
        self.redraw_next(cx);
    }

    /// Shows what changed outside it, such as a pull request: but in one a message was sent from, which stays as it was
    /// sent.
    pub(super) fn tell(&self, cx: &mut App, tell: impl FnOnce(&mut Now)) {
        let changed = {
            let mut inner = self.inner.borrow_mut();
            if inner.sent {
                return;
            }
            let (before, was) = (inner.now.clone(), inner.tree.clone());
            tell(&mut inner.now);
            if inner.now == before {
                return;
            }
            if self.run(&mut inner).is_err() {
                inner.now = before;
            }
            !Rc::ptr_eq(&was, &inner.tree)
        };
        if changed {
            player::follow(self, |_| false, cx);
            self.redraw(cx);
        }
    }

    /// Whether the conversation it is in is the one open.
    pub(super) fn is_open(&self, cx: &App) -> bool {
        let root = self.root.borrow().as_ref().and_then(WeakEntity::upgrade);
        root.is_some_and(|root| {
            (root.read(cx).detail_ref())
                .is_some_and(|detail| detail.transcript.is_for(&self.key.machine, &self.key.session))
        })
    }

    /// Has the conversation it is in drawn again.
    pub(super) fn redraw(&self, cx: &mut App) {
        if let Some(view) = self.view.get() {
            cx.notify(view);
        }
    }

    /// As [`Self::redraw`], from what is being drawn.
    pub(super) fn redraw_next(&self, cx: &mut App) {
        if let Some(view) = self.view.get() {
            cx.defer(move |cx| cx.notify(view));
        }
    }

    /// It is shown at `place` in this frame: told in each, as its layer is drawn. It is seen no more once a frame goes by
    /// without that, whatever took its place: another page, another session, or what it was scrolled out for.
    pub(super) fn show(self: &Rc<Self>, place: SharedString, window: &mut Window, cx: &mut App) {
        let came = window.with_global_id(ElementId::Name(place), |id, window| {
            window.with_element_state(id, |before: Option<Shown>, _| {
                match before.filter(|before| before.0.as_ptr() == Rc::as_ptr(self)) {
                    Some(before) => (false, before),
                    None => (true, Shown::new(self)),
                }
            })
        });
        // What held a part of it while it was not shown may have been let go since, with nothing here to hear of it.
        if came && self.shown.get() == 1 {
            self.slid.replace(None);
            self.pressing.replace(None);
            for pulled in self.pulled.borrow().values() {
                pulled.let_go(cx);
            }
            for stage in self.scenes.borrow_mut().values_mut() {
                stage.leave();
            }
        }
    }

    /// Moves its clocks and where its sound is on to this frame, and shows what they give. Run while it is seen, as its
    /// layer is drawn: the conversation under it is drawn again only where more than its drawings changed. They stand
    /// while the window is behind another, and the clocks where the OS asks for less motion.
    pub(super) fn frame(&self, window: &mut Window, cx: &mut App) {
        self.seen.set(window.is_window_active());
        let at = cx.background_executor().now();
        let tree;
        let redraw = {
            let mut inner = self.inner.borrow_mut();
            if inner.sent || !window.is_window_active() {
                inner.last = None;
                inner.running = false;
                return;
            }
            let heard = inner.hears.then(|| player::at(&self.key)).flatten();
            let may_tick = inner.clocks != Some(false) && !motion_reduced(cx);
            let seconds = (inner.last).map_or(0., |last| at.saturating_duration_since(last).as_secs_f64().min(FRAME));
            let before = inner.now.clone();
            let Inner {
                program, state, now, ..
            } = &mut *inner;
            if let Some(heard) = heard {
                now.sound = heard;
            }
            let ticks = may_tick && {
                #[cfg(all(test, target_os = "linux"))]
                self.ticked.set(self.ticked.get() + 1);
                let ticked = program.tick(state, now, seconds);
                if ticked.is_ok() {
                    // It notes each of them, those that stand too.
                    inner.clocks = Some(!inner.now.clocks.is_empty());
                }
                ticked.unwrap_or(false)
            };
            inner.last = ticks.then_some(at);
            inner.running = ticks || heard.is_some();
            if !inner.running {
                return;
            }
            tree = inner.tree.clone();
            if inner.now != before
                && let Err(why) = self.run(&mut inner)
            {
                // It stands where it was, until a value changes.
                inner.now = before;
                inner.last = None;
                inner.running = false;
                inner.trouble = Some(why);
                drop(inner);
                self.redraw_next(cx);
                return;
            }
            !Rc::ptr_eq(&inner.tree, &inner.drawn) && !layout::alike(&inner.drawn, &inner.tree)
        };
        window.request_animation_frame();
        if !Rc::ptr_eq(&tree, &self.tree()) {
            // Its notes may be of where it is, or of a clock.
            player::follow(self, |_| false, cx);
        }
        let long_ago = |last: Instant| at.saturating_duration_since(last) >= REDRAW;
        if redraw && self.redrawn.get().is_none_or(long_ago) {
            self.redrawn.set(Some(at));
            self.redraw_next(cx);
        }
    }

    /// How wide it is at `place`: as wide as another was, until it is drawn there.
    pub(super) fn width(&self, place: &str) -> f32 {
        let known = self.widths.borrow().get(place).copied();
        known.unwrap_or_else(|| LAST_WIDTH.get())
    }

    /// It was drawn `width` wide at `place`: drawn again where it was not laid out for that.
    pub(super) fn drawn_at(&self, place: &SharedString, width: f32, cx: &mut App) {
        let before = self.width(place);
        self.widths.borrow_mut().insert(place.clone(), width);
        LAST_WIDTH.set(width);
        if (before - width).abs() > 0.5 {
            self.redraw_next(cx);
        }
    }

    /// The button its message was sent from. Once the app was started again, which it was is known where there is one
    /// alone.
    pub(super) fn sent_from(&self) -> Option<NodeId> {
        let inner = self.inner.borrow();
        if !inner.sent || inner.sent_from.is_some() {
            return inner.sent_from;
        }
        let mut sends = (0..)
            .zip(&inner.tree.nodes)
            .filter(|(_, node)| matches!(node.part, Part::Send(_)));
        let first = sends.next();
        first.filter(|_| sends.next().is_none()).map(|(id, _)| id)
    }

    /// Its message is on its way from the button `from`, as the conversation shows it. It stays as it is from here on.
    pub(super) fn sending(&self, from: NodeId) {
        let mut inner = self.inner.borrow_mut();
        // What it shows may have changed since the conversation was drawn, and the button with it: back to what was
        // pressed. Where a clock moved the drawings alone, they stay where they are.
        if !layout::alike(&inner.drawn, &inner.tree) {
            inner.tree = inner.drawn.clone();
        }
        inner.sent = true;
        inner.sent_from = Some(from);
        inner.error = None;
        inner.last = None;
        inner.running = false;
    }

    /// The message was not sent, for `why`: it can be sent again, and goes on.
    pub(super) fn not_sent(&self, why: impl Into<SharedString>, cx: &mut App) {
        {
            let mut inner = self.inner.borrow_mut();
            inner.sent = false;
            inner.sent_from = None;
            inner.error = Some(why.into());
            // One that stops here stays as it was, as in `tell`.
            self.run(&mut inner).ok();
            // A sound that stopped as it was sent is off.
            let on = player::turned_on(&inner.tree);
            let stopped: Vec<_> = on.iter().filter(|name| !player::plays(&self.key, name)).collect();
            if !stopped.is_empty() {
                for name in stopped {
                    let _ = inner.state.set(name, false);
                }
                inner.now.sound = 0.;
                self.run(&mut inner).ok();
            }
        }
        // The keys stay with what was pulled, so it is not made anew.
        for pulled in self.pulled.borrow().values() {
            pulled.go_back(cx);
        }
    }
}

/// A place a card is shown at, kept by the window from one frame to the next: dropped with the first frame that does
/// not have it.
struct Shown(Weak<Card>);

impl Shown {
    fn new(card: &Rc<Card>) -> Self {
        card.shown.set(card.shown.get() + 1);
        Self(Rc::downgrade(card))
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        if let Some(card) = self.0.upgrade() {
            card.shown.set(card.shown.get().saturating_sub(1));
            if card.shown.get() == 0 {
                card.seen.set(false);
            }
        }
    }
}

/// What is kept of a card that was not drawn for long.
struct PutAway {
    key: Key,
    state: serde_json::Value,
    sent: bool,
}

#[derive(Default)]
struct Cards {
    /// The one drawn last at the end.
    kept: Vec<Rc<Card>>,
    put_away: VecDeque<PutAway>,
    /// The cards whose text cannot be read.
    unread: HashSet<Key>,
    /// The cards a message was sent from ([`Key::saved`]), the latest last.
    sent: Vec<String>,
}

thread_local! {
    /// The cards of the app: gpui's windows are all of one thread.
    static CARDS: RefCell<Cards> = RefCell::default();
    /// How wide a card was drawn last, which another is taken to be until it is drawn.
    static LAST_WIDTH: Cell<f32> = const { Cell::new(0.) };
}

impl Cards {
    fn card(&mut self, key: &Key, source: &str) -> Option<Rc<Card>> {
        if let Some(at) = self.kept.iter().rposition(|card| card.key == *key) {
            let card = self.kept.remove(at);
            self.kept.push(card.clone());
            return Some(card);
        }
        if self.unread.contains(key) {
            return None;
        }
        let kept = (self.put_away.iter().position(|kept| kept.key == *key)).and_then(|at| self.put_away.remove(at));
        let sent = self.sent.contains(&key.saved());
        let made = (g2rusl::check(source).program)
            .and_then(|program| Card::new(key.clone(), program, kept.as_ref(), sent))
            .map(Rc::new);
        let Some(card) = made else {
            if self.unread.len() >= PUT_AWAY {
                self.unread.clear();
            }
            self.unread.insert(key.clone());
            return None;
        };
        self.kept.push(card.clone());
        self.put_away();
        Some(card)
    }

    /// Keeps of the cards not drawn for longest their values alone, but of those being drawn.
    fn put_away(&mut self) {
        while self.kept.len() > KEPT {
            let Some(at) = self.kept.iter().position(|card| Rc::strong_count(card) == 1) else {
                return;
            };
            let card = self.kept.remove(at);
            let inner = card.inner.borrow();
            if let Ok(state) = serde_json::to_value(&inner.state) {
                self.put_away.push_back(PutAway {
                    key: card.key.clone(),
                    state,
                    sent: inner.sent,
                });
            }
            if self.put_away.len() > PUT_AWAY {
                self.put_away.pop_front();
            }
        }
    }
}

/// The card `key`, whose text is `source`: none where it cannot be read.
pub(in crate::ui) fn card(key: &Key, source: &str) -> Option<Rc<Card>> {
    CARDS.with_borrow_mut(|cards| cards.card(key, source))
}

/// The card `key`, where it is kept as it is.
pub(super) fn kept(key: &Key) -> Option<Rc<Card>> {
    CARDS.with_borrow(|cards| cards.kept.iter().find(|card| card.key == *key).cloned())
}

/// The cards kept as they are.
pub(in crate::ui) fn all() -> Vec<Rc<Card>> {
    CARDS.with_borrow(|cards| cards.kept.clone())
}

/// The cards a message was sent from before the app was started, as the settings keep them.
pub(in crate::ui) fn remember(sent: &[String]) {
    CARDS.with_borrow_mut(|cards| cards.sent = sent.to_vec());
}

/// What became of the message the card `sender` of `session` sent: none where it is not a card's.
pub(super) fn answered(
    session: &(String, String),
    sender: &str,
    error: Option<&str>,
    cx: &mut App,
) -> Option<Answered> {
    let key = Key::of_sender(session, sender)?;
    CARDS.with_borrow_mut(|cards| {
        let card = cards.kept.iter().find(|card| card.key == key).cloned();
        let saved = key.saved();
        match error {
            Some(error) => {
                if let Some(card) = &card {
                    card.not_sent(error.to_owned(), cx);
                }
                if let Some(kept) = cards.put_away.iter_mut().find(|kept| kept.key == key) {
                    kept.sent = false;
                }
            }
            None => note_sent(&mut cards.sent, saved.clone()),
        }
        Some(Answered {
            card,
            sent: error.is_none().then_some(saved),
        })
    })
}

pub(super) struct Answered {
    pub(super) card: Option<Rc<Card>>,
    /// As the settings keep it, once sent.
    pub(super) sent: Option<String>,
}

/// Puts `card` last among those `sent`, of which the oldest go.
pub(super) fn note_sent(sent: &mut Vec<String>, card: String) {
    sent.retain(|other| *other != card);
    sent.push(card);
    if sent.len() > SENT {
        sent.drain(..sent.len() - SENT);
    }
}

/// What the tests see of the cards.
#[cfg(all(test, target_os = "linux"))]
pub(super) mod seen {
    use gpui::{Bounds, Pixels, VisualTestContext};

    use super::*;

    /// Forgets them all, as the app does when it is left.
    pub(in crate::ui) fn forget() {
        player::forget();
        let cards = CARDS.take();
        drop(cards);
        LAST_WIDTH.set(0.);
    }

    impl Card {
        pub(in crate::ui::g2rusl) fn clock(&self, name: &str) -> f64 {
            self.inner.borrow().now.clocks.get(name).copied().unwrap_or(0.)
        }

        pub(in crate::ui::g2rusl) fn is_seen(&self) -> bool {
            self.seen.get()
        }

        /// When its pull requests were asked for last.
        pub(in crate::ui::g2rusl) fn asked_at(&self) -> Option<Instant> {
            self.live.asked_at.get()
        }

        pub(in crate::ui::g2rusl) fn tree_json(&self) -> String {
            serde_json::to_string(&*self.tree()).expect("a tree")
        }

        pub(in crate::ui::g2rusl) fn state_json(&self) -> serde_json::Value {
            let inner = self.inner.borrow();
            // The values that were set: the first ones are not among them.
            serde_json::to_value(&inner.state).expect("the values")
        }

        /// How often its clocks were asked for.
        pub(in crate::ui::g2rusl) fn ticked(&self) -> usize {
            self.ticked.get()
        }

        /// Its text stops the next time it is run.
        pub(in crate::ui::g2rusl) fn stop_next(&self) {
            self.stop.set(true);
        }

        pub(in crate::ui::g2rusl) fn set_for_test(&self, name: &str, value: &str) {
            let mut inner = self.inner.borrow_mut();
            inner.state.set(name, value).expect("a value of it");
            self.run(&mut inner).expect("goes on");
        }

        /// Where its parts were drawn, by their selectors.
        pub(in crate::ui::g2rusl) fn drawn_parts(&self, cx: &mut VisualTestContext) -> Vec<(String, Bounds<Pixels>)> {
            let selectors = self.selectors.borrow().clone();
            (selectors.into_iter())
                .filter_map(|selector| {
                    let bounds = cx.debug_bounds(Box::leak(selector.clone().into_boxed_str()))?;
                    Some((selector, bounds))
                })
                .collect()
        }
    }
}
