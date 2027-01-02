// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The course of the easter egg, as gasho-web's (`lib/gassho.ts` and `components/gassho.tsx`), at the times it is given:
//! nothing here reads a clock, draws or plays.

use std::time::Duration;

use gasho_gpui_primitives::motion::{CubicBezier, Spring, SpringMove, ease};
use web_time::Instant;

#[cfg(test)]
mod tests;

/// The taps on the 🙏 that start it, each so long after the one before.
pub(super) const TAPS: u8 = 3;
const TAP_GAP: std::ops::Range<Duration> = Duration::from_millis(1000)..Duration::from_millis(3000);
/// How long the hands take to part as far as the window's edges, at one speed.
const HOLD_TO_EDGE: Duration = Duration::from_millis(5000);
/// A press let go sooner is a tap: the hands go back without a clap.
const MIN_HOLD: Duration = Duration::from_millis(500);
/// The 🙏's way from its card to the middle of the window, and the window dimming once it is there.
const FLIGHT: Duration = Duration::from_millis(800);
const FLIGHT_EASE: CubicBezier = CubicBezier::new(0.65, 0., 0.35, 1.);
const DIM: Duration = Duration::from_millis(300);
/// How often the hands' trembling changes while they are held.
const SHAKE: Duration = Duration::from_millis(33);
/// How long it takes to fade away.
const LEAVE: Duration = Duration::from_millis(200);

/// A run of taps: how many so far, and when the last one was.
#[derive(Clone, Copy, Debug)]
pub(super) struct Taps {
    pub(super) count: u8,
    at: Instant,
}

/// The run after a tap `now`: one more when it came in time after the last, or else a new run that it starts.
pub(super) fn count_tap(last: Option<Taps>, now: Instant) -> Taps {
    let in_time = last.filter(|last| last.count < TAPS && TAP_GAP.contains(&now.saturating_duration_since(last.at)));
    Taps {
        count: in_time.map_or(1, |last| last.count + 1),
        at: now,
    }
}

/// How large the 🙏 is in the middle of a window: 36% of its shorter side, at most 200px.
pub(super) fn centre_size(width: f32, height: f32) -> f32 {
    (0.36 * width.min(height)).min(200.).round()
}

/// How far each hand goes when they are parted all the way: its outer side reaches the window's edge.
pub(super) fn edge_distance(width: f32, size: f32) -> f32 {
    ((width - size) / 2.).max(0.)
}

/// How long the hands take to come back together for the clap from `spread`: a little longer from afar.
fn clap_time(spread: f32) -> Duration {
    Duration::from_secs_f32(0.08 + 0.12 * spread.clamp(0., 1.))
}

/// How far each hand shifts at most, trembling `spread` apart: from 1% of the 🙏's size to 4% at the edges.
fn shake_shift(spread: f32, size: f32) -> f32 {
    size * (0.01 + 0.03 * spread.clamp(0., 1.))
}

/// What holds the hands apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    Pointer,
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    /// The 🙏 is on its way to the middle.
    Flying,
    /// It can be held.
    Ready,
    Holding,
    /// The hands come together.
    Clapping,
    /// It fades away.
    Leaving,
    Gone,
}

/// How far apart the hands are, as they move.
#[derive(Clone, Copy, Debug)]
enum Spread {
    Together,
    /// From so far apart to the edges.
    Parting(f32),
    /// Back, without a clap.
    Back(SpringMove),
    /// Back from so far apart, for the clap.
    Closing(f32),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Egg {
    began: Instant,
    phase: Phase,
    /// When the phase began.
    since: Instant,
    /// When the 🙏 came to the middle.
    arrived: Option<Instant>,
    spread: Spread,
    holder: Option<Holder>,
    /// The OS asks for less motion: the 🙏 fades in where it goes, and does not tremble.
    reduced: bool,
}

/// How much of `all` went by from `since` to `now`: 0 to 1.
fn part(since: Instant, now: Instant, all: Duration) -> f32 {
    (now.saturating_duration_since(since).as_secs_f32() / all.as_secs_f32()).min(1.)
}

impl Egg {
    pub(super) fn new(now: Instant, reduced: bool) -> Self {
        Self {
            began: now,
            phase: Phase::Flying,
            since: now,
            arrived: None,
            spread: Spread::Together,
            holder: None,
            reduced,
        }
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    fn to(&mut self, phase: Phase, now: Instant) {
        self.phase = phase;
        self.since = now;
    }

    /// `by` takes hold of the hands, which part from now on: whether it does.
    pub(super) fn press(&mut self, by: Holder, now: Instant) -> bool {
        if self.phase != Phase::Ready {
            return false;
        }
        self.spread = Spread::Parting(self.spread(now));
        self.holder = Some(by);
        self.to(Phase::Holding, now);
        true
    }

    /// `by` lets the hands go: they clap, but where they were held too briefly.
    pub(super) fn release(&mut self, by: Holder, now: Instant) {
        if self.phase != Phase::Holding || self.holder != Some(by) {
            return;
        }
        let spread = self.spread(now);
        self.holder = None;
        if now.saturating_duration_since(self.since) < MIN_HOLD {
            let speed = 1. / HOLD_TO_EDGE.as_secs_f32();
            self.spread = Spread::Back(Spring::GENTLE.set_off(spread, 0., speed));
            self.to(Phase::Ready, now);
        } else {
            self.spread = Spread::Closing(spread);
            self.to(Phase::Clapping, now);
        }
    }

    /// It goes, with no clap any more.
    pub(super) fn leave(&mut self, now: Instant) {
        if matches!(self.phase, Phase::Leaving | Phase::Gone) {
            return;
        }
        // Where they are.
        let spread = self.spread(now);
        self.spread = Spread::Back(Spring::GENTLE.set_off(spread, 0., 0.));
        self.holder = None;
        self.to(Phase::Leaving, now);
    }

    /// Comes to what time alone brings by `now`: whether the hands met, which it tells once.
    pub(super) fn tick(&mut self, now: Instant) -> bool {
        let Some(at) = self.next_change().filter(|at| now >= *at) else {
            return false;
        };
        match self.phase {
            Phase::Flying => {
                self.arrived = Some(at);
                self.to(Phase::Ready, at);
            }
            Phase::Clapping => {
                self.spread = Spread::Together;
                self.to(Phase::Leaving, at);
                return true;
            }
            Phase::Leaving => self.to(Phase::Gone, at),
            Phase::Ready | Phase::Holding | Phase::Gone => {}
        }
        false
    }

    /// When time alone brings the next phase.
    pub(super) fn next_change(&self) -> Option<Instant> {
        let lasts = match (self.phase, self.spread) {
            (Phase::Flying, _) if self.reduced => DIM,
            (Phase::Flying, _) => FLIGHT,
            (Phase::Clapping, Spread::Closing(from)) => clap_time(from),
            (Phase::Leaving, _) => LEAVE,
            _ => return None,
        };
        Some(self.since + lasts)
    }

    /// Whether it is drawn otherwise a moment after `now`.
    pub(super) fn moves(&self, now: Instant) -> bool {
        match self.phase {
            Phase::Flying | Phase::Clapping | Phase::Leaving => true,
            Phase::Holding => !self.reduced || self.spread(now) < 1. || self.dim(now) < 1.,
            Phase::Ready => {
                let back = match self.spread {
                    Spread::Back(back) => now.saturating_duration_since(self.since) < back.duration(),
                    _ => false,
                };
                back || self.dim(now) < 1.
            }
            Phase::Gone => false,
        }
    }

    /// How far the 🙏 came from its card to the middle: 0 to 1. Left on its way, it goes on as it fades away.
    pub(super) fn flown(&self, now: Instant) -> f32 {
        if self.reduced {
            1.
        } else {
            FLIGHT_EASE.at(part(self.began, now, FLIGHT))
        }
    }

    /// How much of it all is seen: 0 to 1.
    pub(super) fn shown(&self, now: Instant) -> f32 {
        let came = if self.reduced { part(self.began, now, DIM) } else { 1. };
        match self.phase {
            Phase::Leaving => came * (1. - part(self.since, now, LEAVE)),
            Phase::Gone => 0.,
            _ => came,
        }
    }

    /// How much of its dimming the window has: 0 to 1.
    pub(super) fn dim(&self, now: Instant) -> f32 {
        self.arrived.map_or(0., |arrived| part(arrived, now, DIM))
    }

    /// How far apart the hands are: 0, together; 1, at the window's edges.
    pub(super) fn spread(&self, now: Instant) -> f32 {
        let spread = match self.spread {
            Spread::Together => 0.,
            Spread::Parting(from) => {
                from + now.saturating_duration_since(self.since).as_secs_f32() / HOLD_TO_EDGE.as_secs_f32()
            }
            Spread::Back(back) => back.value(now.saturating_duration_since(self.since).as_secs_f32()),
            Spread::Closing(from) => from * (1. - ease::FRAMER_EASE_IN.at(part(self.since, now, clap_time(from)))),
        };
        spread.clamp(0., 1.)
    }

    /// How far the left and the right hand of a 🙏 of `size` are shifted, across and down, as they tremble.
    pub(super) fn shake(&self, now: Instant, size: f32) -> [[f32; 2]; 2] {
        if self.phase != Phase::Holding || self.reduced {
            return [[0.; 2]; 2];
        }
        let most = shake_shift(self.spread(now), size);
        let step = now.saturating_duration_since(self.since).as_nanos() / SHAKE.as_nanos();
        let shift = |n: u64| most * either(step as u64 * 4 + n);
        [[shift(0), shift(1)], [shift(2), shift(3)]]
    }
}

/// The `n`th of numbers between -1 and 1 that follow no order to be seen (the mix of SplitMix64).
fn either(n: u64) -> f32 {
    let mut z = n.wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((z ^ (z >> 31)) >> 40) as f32 / (1_u32 << 23) as f32 - 1.
}
