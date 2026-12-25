// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cursor of an agent that operates the browser (4rtofl/Gasho.GPUI#818): what gasho-daemon tells before each thing
//! it does, and where the cursor is meanwhile. Its places are the page's, so that it stays on what it points at however
//! the page is drawn.

use std::f32::consts::PI;
use std::time::Duration;

use serde::Deserialize;
use web_time::Instant;

use super::PageSpace;
use crate::motion::ease;

/// How long it takes at the most, whatever it is told: the farther, the longer.
const LONGEST: f32 = 720.;
const SHORTEST: f32 = 300.;
/// Nearer than this, in px of the window, it is there already.
const NEAR: f32 = 2.;
/// How long a press shows: the cursor's own, and the ring about it.
const PRESS: Duration = Duration::from_millis(220);
const RING: Duration = Duration::from_millis(650);
/// Once there, when its words go and when it rests, and how long each takes.
const SAID: Duration = Duration::from_millis(1000);
const RESTS: Duration = Duration::from_millis(1700);
const FADE: Duration = Duration::from_millis(200);
/// How small and how faint it is at rest.
const REST_SCALE: f32 = 0.8;
const REST_FILL: f32 = 0.55;

/// What an agent is about to do in the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Move,
    Click,
    Type,
    Key,
    Scroll,
    Navigate,
    Read,
    Console,
    Screenshot,
    #[serde(other)]
    Unknown,
}

/// What the agent does next in `tab`, told before it does.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cursor {
    pub view: String,
    pub tab: String,
    pub action: Action,
    /// How long until it does, in ms: the cursor is there by then.
    #[serde(default)]
    pub in_ms: u64,
    /// Where, in the page; none, for what has no place.
    pub x: Option<f32>,
    pub y: Option<f32>,
    /// What the element there is called.
    pub name: Option<String>,
}

// Not what the page says, which no log keeps.
impl std::fmt::Debug for Cursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cursor")
            .field("tab", &self.tab)
            .field("action", &self.action)
            .field("in_ms", &self.in_ms)
            .finish_non_exhaustive()
    }
}

impl Cursor {
    /// What it does, for the person: what the element is called, if it is, and the rest.
    pub fn words(&self) -> Option<(Option<String>, &'static str)> {
        let name = self.name.as_deref().unwrap_or_default();
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let name = Some(name).filter(|name| !name.is_empty());
        let (with, alone) = match self.action {
            Action::Move => ("を指す", None),
            Action::Click => ("を押す", Some("押す")),
            Action::Type => ("に入力する", Some("入力する")),
            Action::Key => ("でキーを押す", Some("キーを押す")),
            Action::Scroll => ("をスクロールする", Some("スクロールする")),
            Action::Navigate => ("を開く", Some("ページを開く")),
            Action::Read => ("を読む", Some("ページを読む")),
            Action::Console => ("の Console を読む", Some("Console を読む")),
            Action::Screenshot => ("を撮る", Some("画面を撮る")),
            Action::Unknown => return None,
        };
        if name.is_some() {
            Some((name, with))
        } else {
            alone.map(|alone| (None, alone))
        }
    }
}

/// The cursor on its way to a place, or at it.
#[derive(Debug, Clone)]
pub struct Shown {
    pub tab: String,
    /// What it says ([`Cursor::words`]).
    pub words: Option<(Option<String>, &'static str)>,
    from: (f32, f32),
    to: (f32, f32),
    begun: Instant,
    takes: Duration,
    /// When it presses, from then.
    presses: Option<Duration>,
}

/// How the cursor is drawn at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Where its tip is in the window.
    pub at: (f32, f32),
    /// In degrees.
    pub turn: f32,
    pub scale: f32,
    /// How opaque its color is, and its words.
    pub fill: f32,
    pub said: f32,
    /// How far the ring of a press has grown.
    pub ring: Option<f32>,
}

impl Shown {
    /// The cursor as `told`, at `now`, from where it was `before`; none, while it has been nowhere in the tab. `still`,
    /// it is there at once.
    pub fn next(
        before: Option<&Self>,
        told: &Cursor,
        space: Option<&PageSpace>,
        now: Instant,
        still: bool,
    ) -> Option<Self> {
        let before = before.filter(|before| before.tab == told.tab);
        let to = told.x.zip(told.y).or(before.map(|before| before.to))?;
        let from = match (before, space) {
            (Some(before), Some(space)) => space.to_page(before.look(space, now, still).at),
            (Some(before), None) => before.to,
            (None, _) => to,
        };
        let longest = Duration::from_millis(told.in_ms.min(1000));
        let takes = match space.map(|space| distance(space.to_window(from), space.to_window(to))) {
            Some(far) if far > NEAR && !still => {
                longest.min(Duration::from_secs_f32((SHORTEST + far * 0.9).min(LONGEST) / 1000.))
            }
            _ => Duration::ZERO,
        };
        Some(Self {
            tab: told.tab.clone(),
            words: told.words(),
            from,
            to,
            begun: now,
            takes,
            // One told with no time to go was pressed before.
            presses: (told.action == Action::Click && !longest.is_zero()).then_some(longest),
        })
    }

    pub fn look(&self, space: &PageSpace, now: Instant, still: bool) -> Look {
        let since = now.saturating_duration_since(self.begun);
        let along = |from: Duration, lasts: Duration| {
            if still || lasts.is_zero() {
                f32::from(since >= from)
            } else {
                (since.saturating_sub(from).as_secs_f32() / lasts.as_secs_f32()).min(1.)
            }
        };
        let (at, turn) = travel(
            space.to_window(self.from),
            space.to_window(self.to),
            along(Duration::ZERO, self.takes),
        );
        let eased = |along: f32| ease::FRAMER_EASE_OUT.at(along);
        let rest = eased(along(self.takes + RESTS, FADE));
        let press = |lasts: Duration| {
            (self.presses.filter(|_| !still))
                .filter(|&at| since >= at && since < at + lasts)
                .map(|at| along(at, lasts))
        };
        let pressed = press(PRESS).map_or(0., |along| (along * PI).sin());
        Look {
            at,
            turn,
            scale: (1. - (1. - REST_SCALE) * rest) * (1. - 0.16 * pressed),
            fill: 1. - (1. - REST_FILL) * rest,
            said: 1. - eased(along(self.takes + SAID, FADE)),
            ring: press(RING).map(eased),
        }
    }

    /// When something of it moves, from when it was told, and for how long.
    fn moving(&self) -> [(Duration, Duration); 4] {
        [
            (Duration::ZERO, self.takes),
            (
                self.presses.unwrap_or_default(),
                self.presses.map_or(Duration::ZERO, |_| RING),
            ),
            (self.takes + SAID, FADE),
            (self.takes + RESTS, FADE),
        ]
    }

    /// Whether it is to be drawn again at the next frame.
    pub fn moves(&self, now: Instant, still: bool) -> bool {
        let since = now.saturating_duration_since(self.begun);
        !still && (self.moving().iter()).any(|&(from, lasts)| since >= from && since < from + lasts)
    }

    /// How long until something of it changes that does not move now; none, when nothing will.
    pub fn wait(&self, now: Instant) -> Option<Duration> {
        let since = now.saturating_duration_since(self.begun);
        (self.moving().iter())
            .filter(|&&(from, lasts)| !lasts.is_zero() && from > since)
            .map(|&(from, _)| from - since)
            .min()
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// Where it is `along` the way from `a` to `b`, in the window, and how it leans: it goes in a slight bow, as a hand
/// moves a mouse.
fn travel(a: (f32, f32), b: (f32, f32), along: f32) -> ((f32, f32), f32) {
    let far = distance(a, b);
    if along >= 1. || far <= NEAR {
        return (b, 0.);
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let eased = if along < 0.5 {
        4. * along.powi(3)
    } else {
        1. - (2. - 2. * along).powi(3) / 2.
    };
    let aside = (eased * PI).sin();
    let side = if dx < 0. { 1. } else { -1. };
    let bow = (far * 0.16).min(46.) * side * aside;
    let at = (a.0 + dx * eased - dy / far * bow, a.1 + dy * eased + dx / far * bow);
    (at, (dx * 0.05).clamp(-12., 12.) * aside)
}
