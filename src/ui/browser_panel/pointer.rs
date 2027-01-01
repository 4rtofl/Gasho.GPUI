// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the cursor of the agent that operates the browser is, and how it looks, as time goes: on its way, pressing, and
//! at rest. Its places are the page's, so that it stays on what it points at however the page is drawn.

use std::f32::consts::PI;
use std::time::Duration;

use gasho_gpui::browser::PageSpace;
use gasho_gpui::browser::cursor::{self, Action, Cursor, Words};
use gasho_gpui::motion::ease;
use web_time::Instant;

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

/// The cursor on its way to a place, or at it.
#[derive(Debug, Clone)]
pub(super) struct Shown {
    pub tab: String,
    /// What it says ([`Cursor::words`]).
    pub words: Option<Words>,
    from: (f32, f32),
    to: (f32, f32),
    begun: Instant,
    takes: Duration,
    /// When it presses, from then.
    presses: Option<Duration>,
}

/// How the cursor is drawn at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Look {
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
    pub(super) fn next(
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
            words: cursor::words(told),
            from,
            to,
            begun: now,
            takes,
            // One told with no time to go was pressed before.
            presses: (told.action == Action::Click && !longest.is_zero()).then_some(longest),
        })
    }

    pub(super) fn look(&self, space: &PageSpace, now: Instant, still: bool) -> Look {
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
    pub(super) fn moves(&self, now: Instant, still: bool) -> bool {
        let since = now.saturating_duration_since(self.begun);
        !still && (self.moving().iter()).any(|&(from, lasts)| since >= from && since < from + lasts)
    }

    /// How long until something of it changes that does not move now; none, when nothing will.
    pub(super) fn wait(&self, now: Instant) -> Option<Duration> {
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

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn told(more: Value) -> Cursor {
        let mut cursor = json!({"view": "v1", "tab": "t1", "action": "click", "inMs": 400});
        (cursor.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
        serde_json::from_value(cursor).expect("a cursor")
    }

    /// The place 100, 50 of the window, at the page's own size.
    const SPACE: PageSpace = PageSpace {
        origin: (100., 50.),
        size: (800., 600.),
        css: (800., 600.),
    };

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    fn is_near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 0.1 && (a.1 - b.1).abs() < 0.1
    }

    // 1: it goes there in no longer than it is told to take, and is where it was told then.
    #[test]
    fn the_cursor_goes_to_the_place_told_in_no_longer_than_told() {
        let start = Instant::now();
        let first = Shown::next(None, &told(json!({"x": 100, "y": 100})), Some(&SPACE), start, false).unwrap();
        // With nowhere to come from, it is there at once.
        assert!(is_near(first.look(&SPACE, start, false).at, (200., 150.)));

        let begun = start + ms(3000);
        let to = |in_ms: u64| {
            let told = told(json!({"x": 700, "y": 500, "inMs": in_ms}));
            Shown::next(Some(&first), &told, Some(&SPACE), begun, false).unwrap()
        };
        for in_ms in [100, 400, 1000] {
            let goes = to(in_ms);
            let at = |after: u64| goes.look(&SPACE, begun + ms(after), false).at;
            assert!(is_near(at(0), (200., 150.)), "from where it was");
            let half = at(in_ms.min(720) / 2);
            assert!(half.0 > 210. && half.0 < 790., "{in_ms}: {half:?}");
            assert!(is_near(at(in_ms), (800., 550.)), "{in_ms}: {:?}", at(in_ms));
        }
        // As the page is drawn elsewhere and smaller, it stays on the same place of the page.
        let small = PageSpace {
            origin: (10., 20.),
            size: (400., 300.),
            css: (800., 600.),
        };
        assert!(is_near(to(400).look(&small, begun + ms(400), false).at, (360., 270.)));
    }

    // 1: what is done with no place leaves it where it is, and says what is done.
    #[test]
    fn the_cursor_stays_for_what_has_no_place() {
        let start = Instant::now();
        let reads = told(json!({"action": "read"}));
        assert!(Shown::next(None, &reads, Some(&SPACE), start, false).is_none());
        let first = Shown::next(None, &told(json!({"x": 100, "y": 100})), Some(&SPACE), start, false).unwrap();
        let reads = Shown::next(Some(&first), &reads, Some(&SPACE), start + ms(5000), false).unwrap();
        for after in [0, 200, 5000] {
            let look = reads.look(&SPACE, start + ms(5000 + after), false);
            assert!(is_near(look.at, (200., 150.)));
            assert_eq!(look.ring, None, "nothing is pressed");
        }
        // Of another tab, it is not where it was in this one.
        let elsewhere = told(json!({"tab": "t2", "x": 700, "y": 500}));
        let elsewhere = Shown::next(Some(&first), &elsewhere, Some(&SPACE), start, false).unwrap();
        assert!(is_near(elsewhere.look(&SPACE, start, false).at, (800., 550.)));
    }

    // At rest it is drawn no more: only what moves asks for frames, and what is to change later is waited for.
    #[test]
    fn the_cursor_asks_for_no_frame_while_nothing_of_it_moves() {
        let start = Instant::now();
        let first = Shown::next(None, &told(json!({"x": 100, "y": 100})), Some(&SPACE), start, false).unwrap();
        let begun = start + ms(5000);
        let shown = Shown::next(
            Some(&first),
            &told(json!({"x": 300, "y": 100, "name": "借りる"})),
            Some(&SPACE),
            begun,
            false,
        )
        .unwrap();
        assert!(shown.moves(begun + ms(100), false));
        let look = |after: u64| shown.look(&SPACE, begun + ms(after), false);
        assert!(look(500).ring.is_some(), "pressed as it is done");
        assert_eq!(look(1200).ring, None);
        assert!(
            !shown.moves(begun + ms(1200), false),
            "between the press and the words' going"
        );
        assert_eq!((look(1200).said, look(1200).scale), (1., 1.));
        let end = begun + ms(5000);
        assert!(!shown.moves(end, false) && shown.wait(end).is_none());
        assert_eq!(look(5000).said, 0., "its words are gone");
        assert!(
            (look(5000).scale - 0.8).abs() < 0.001 && look(5000).fill < 0.6,
            "small and faint"
        );
        // Whatever is waited for comes, and then nothing.
        let (mut now, mut waits) = (begun, 0);
        while let Some(wait) = shown.wait(now) {
            assert!(wait > Duration::ZERO);
            now += wait;
            waits += 1;
            assert!(waits < 10);
        }
    }

    // 8
    #[test]
    fn the_cursor_is_there_at_once_with_less_motion() {
        let start = Instant::now();
        let first = Shown::next(None, &told(json!({"x": 100, "y": 100})), Some(&SPACE), start, true).unwrap();
        let shown = Shown::next(
            Some(&first),
            &told(json!({"x": 700, "y": 500})),
            Some(&SPACE),
            start,
            true,
        )
        .unwrap();
        for after in [0, 50, 200, 450, 1500, 3000] {
            let now = start + ms(after);
            let look = shown.look(&SPACE, now, true);
            assert!(is_near(look.at, (800., 550.)), "{after}");
            assert_eq!((look.turn, look.ring), (0., None));
            assert!(!shown.moves(now, true));
        }
    }
}
