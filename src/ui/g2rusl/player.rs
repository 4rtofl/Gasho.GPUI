// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What plays the sounds of the cards: one of them at a time, from when it is turned on by hand, for as long as what
//! stops it is on the screen ([`is_open`]). It goes on by the card's values, not by what is drawn of it: a sound goes on
//! as its button is scrolled out of sight, and behind another window.
//!
//! The device's thread waits for the lock of what it plays: the waves are written ([`Score::of`]) before it is taken.

use std::cell::RefCell;
use std::ptr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use g2rusl::Tree;
use g2rusl::tree::{Part, Sound};
use gasho_gpui::reply_visual::cards::sound::{Score, Synth};
use gasho_gpui::turns::turn_range;
use gpui::{App, WeakEntity};

use super::card::{self, Card, Key};
use crate::ui::sound_output::{Output, Source, Unplayed, lock};
use crate::ui::{Detail, Root, Screen};

/// How often it is looked at whether the sound ended, and whether what stops it is still on the screen.
pub(super) const TICK: Duration = Duration::from_millis(50);
/// The frames a second asked of a device that lets them be.
const RATE: u32 = 48_000;

/// What the device plays.
#[derive(Default)]
struct Heard {
    synth: Synth,
    /// How long before it is heard the last of what the device was given is, in seconds.
    ahead: f64,
    /// Why the device plays no more.
    failed: Option<Unplayed>,
}

impl Source for Heard {
    fn rate(&self) -> u32 {
        RATE
    }

    fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32, held: usize) {
        self.synth.fill(out, channels, rate);
        self.ahead = (held + out.len() / channels.max(1)) as f64 / f64::from(rate.max(1));
    }

    fn fail(&mut self, why: Unplayed) {
        self.failed = Some(why);
    }
}

/// The sound of a card that is on.
#[derive(Clone)]
struct On {
    key: Key,
    sound: Sound,
    root: Option<WeakEntity<Root>>,
}

struct Player {
    heard: Arc<Mutex<Heard>>,
    _output: Output,
    /// None once it was stopped, until the device has played the last of it.
    on: Option<On>,
}

thread_local! {
    /// The app's: gpui's windows are all of one thread.
    static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
}

fn sounds(tree: &Tree) -> impl Iterator<Item = &Sound> {
    tree.nodes.iter().filter_map(|node| match &node.part {
        Part::Sound(sound) => Some(sound),
        _ => None,
    })
}

/// The names of the sounds of `tree` that are on.
pub(super) fn turned_on(tree: &Tree) -> Vec<Arc<str>> {
    sounds(tree)
        .filter(|sound| sound.on)
        .map(|sound| sound.name.clone())
        .collect()
}

/// Reads the sound that is on, of the card `key`.
fn on<T>(key: &Key, read: impl FnOnce(&Player, &On) -> T) -> Option<T> {
    PLAYER.with_borrow(|player| {
        let player = player.as_ref()?;
        let on = player.on.as_ref().filter(|on| on.key == *key)?;
        Some(read(player, on))
    })
}

/// Whether the sound `name` of the card `key` is played.
pub(super) fn plays(key: &Key, name: &str) -> bool {
    on(key, |_, on| *on.sound.name == *name).unwrap_or(false)
}

/// The name of the sound of the card `key` that is played.
pub(super) fn playing(key: &Key) -> Option<Arc<str>> {
    on(key, |_, on| on.sound.name.clone())
}

/// Where the sound of the card `key` is, in seconds, while one of it is played.
pub(super) fn at(key: &Key) -> Option<f64> {
    on(key, |player, _| {
        let heard = lock(&player.heard);
        heard.synth.at(heard.ahead)
    })
}

/// Plays the sounds of `card` as its values are now: the one of `asked`, just turned on by hand, from its start, and the
/// one that is played already goes on as it is now. One that is on for neither is turned off: it was not asked for.
pub(super) fn follow(card: &Card, asked: impl Fn(&str) -> bool, cx: &mut App) {
    let tree = card.tree();
    let playing = on(&card.key, |_, on| on.sound.clone());
    let is_on = || sounds(&tree).filter(|sound| sound.on);
    let goes_on = |sound: &&Sound| (playing.as_ref()).is_some_and(|playing| playing.name == sound.name);
    let next = (is_on().find(|sound| !goes_on(sound) && asked(&sound.name))).or_else(|| is_on().find(goes_on));
    match (next, &playing) {
        (Some(next), Some(playing)) if playing.name == next.name => {
            if playing != next {
                change(next);
            }
        }
        (Some(next), _) => start(card, next, cx),
        (None, Some(playing)) => {
            stop();
            card.turn_off(&playing.name, cx);
        }
        (None, None) => {}
    }
    for name in turned_on(&tree) {
        if next.is_none_or(|next| next.name != name) {
            card.turn_off(&name, cx);
        }
    }
}

fn change(sound: &Sound) {
    let score = Score::of(sound);
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player
            && let Some(on) = &mut player.on
        {
            on.sound = sound.clone();
            lock(&player.heard).synth.change(score);
        }
    });
}

fn start(card: &Card, sound: &Sound, cx: &mut App) {
    card.say_unheard(None);
    let score = Score::of(sound);
    let on = On {
        key: card.key.clone(),
        sound: sound.clone(),
        root: card.root.borrow().clone(),
    };
    let before = PLAYER.with_borrow_mut(|player| {
        let before = player.as_mut().and_then(|player| player.on.take());
        // One whose device failed is not played on.
        let kept = player.take().filter(|player| lock(&player.heard).failed.is_none());
        let player = player.insert(kept.unwrap_or_else(|| open(cx)));
        lock(&player.heard).synth.start(score);
        player.on = Some(on);
        before
    });
    if let Some(before) = before.filter(|before| before.key != card.key)
        && let Some(other) = card::kept(&before.key)
    {
        other.turn_off(&before.sound.name, cx);
    }
}

/// A device that plays nothing yet, looked at every [`TICK`].
fn open(cx: &App) -> Player {
    let heard = Arc::new(Mutex::new(Heard::default()));
    let looked = heard.clone();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(TICK).await;
            if !cx.update(|cx| look(&looked, cx)) {
                return;
            }
        }
    })
    .detach();
    Player {
        _output: Output::open(heard.clone()),
        heard,
        on: None,
    }
}

/// Stops what is played.
fn stop() {
    PLAYER.with_borrow_mut(|player| {
        if let Some(player) = player {
            player.on = None;
            lock(&player.heard).synth.stop();
        }
    });
}

/// Stops the sound of `card`, which a message was sent from: its values stay as they are.
pub(super) fn leave(card: &Card) {
    if on(&card.key, |_, _| ()).is_some() {
        stop();
    }
}

/// Whether what stops the sound is on the screen, scrolled out of sight or not: its card is on the page shown of the
/// conversation open, or in the conversation in the panel beside it, and nothing hides that conversation.
fn is_open(on: &On, cx: &App) -> bool {
    let Some(root) = on.root.as_ref().and_then(WeakEntity::upgrade) else {
        return false;
    };
    let root = root.read(cx);
    let Screen::Connected(live) = &root.screen else {
        return false;
    };
    if root.viewing() {
        return false;
    }
    let is_in = |detail: &&Detail| detail.transcript().is_for(&on.key.machine, &on.key.session);
    let Some(detail) = root.details().find(is_in) else {
        return false;
    };
    let transcript = detail.transcript();
    let entries = &transcript.entries;
    let is_beside = !(live.detail.iter()).any(|open| ptr::eq(open, detail));
    // In a narrow window, the panel is in the place of the conversation open.
    if !is_beside && root.panel_alone() {
        return false;
    }
    // The panel shows its conversation whole, whatever page the one open is on.
    let page = match live.pages().filter(|_| !is_beside) {
        Some(pages) => {
            let at = detail.paging.current(pages.turns.len());
            turn_range(&pages.turns, at, transcript.start, entries.len())
        }
        None => Some(0..entries.len()),
    };
    page.is_some_and(|page| entries[page].iter().any(|entry| entry.uuid == on.key.uuid))
}

/// Turns the sound off once it ended, once what stops it is on the screen no more and where the device failed, and lets
/// the device go once the last of it is heard: false then.
fn look(heard: &Arc<Mutex<Heard>>, cx: &mut App) -> bool {
    let on = PLAYER.with_borrow(|player| {
        let player = player.as_ref().filter(|player| Arc::ptr_eq(&player.heard, heard))?;
        Some(player.on.clone())
    });
    let Some(on) = on else { return false };
    let (failed, ended, silent) = {
        let mut heard = lock(heard);
        let (ended, silent) = (heard.synth.has_ended(heard.ahead), heard.synth.is_silent(heard.ahead));
        (heard.failed.take(), ended, silent)
    };
    if let Some(on) = &on {
        if failed.is_none() && !ended && is_open(on, cx) {
            return true;
        }
        stop();
        if let Some(card) = card::kept(&on.key) {
            card.say_unheard(failed.clone().map(|why| (on.sound.name.clone(), why)));
            card.turn_off(&on.sound.name, cx);
        }
    }
    let done = failed.is_some() || on.is_none() && silent;
    if done {
        // Dropped once it is no longer borrowed: what it drops is its own.
        let player = PLAYER.take();
        drop(player);
    }
    !done
}

/// Forgets what is played, as the app does when it is left.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn forget() {
    let player = PLAYER.take();
    drop(player);
}
