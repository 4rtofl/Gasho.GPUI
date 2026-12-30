// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's motion, for the screens to move as its screens do: the curves of its CSS (Tailwind's `transition` and
//! `animate-*`, tw-animate-css's `animate-in`) and of framer-motion (its eases and springs, `lib/motion-tokens.ts`, and
//! those its components set for themselves), worked out as a browser and framer-motion 14.12 work them out.
//!
//! A curve stays within 0..=1, so it goes to gpui as the easing of an [`Animation`]. A spring can pass its target,
//! which gpui's easing must not, so a spring's animation runs linearly and its animator asks the spring where it is
//! ([`SpringRun::at`]).

use std::time::Duration;

use gpui::Animation;
use web_time::Instant;

/// A CSS `cubic-bezier(x1, y1, x2, y2)` timing function: from (0, 0) to (1, 1), pulled towards the two points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    /// `x1`, `y1`, `x2`, `y2`, as CSS writes them.
    points: [f64; 4],
    // x(t) = ((ax·t + bx)·t + cx)·t, and y(t) alike.
    ax: f64,
    bx: f64,
    cx: f64,
    ay: f64,
    by: f64,
    cy: f64,
}

/// How near the time of the curve found for an `x` must come to it (Chromium's `kBezierEpsilon`).
const BEZIER_EPSILON: f64 = 1e-7;
/// Enough steps for halving alone to come within [`BEZIER_EPSILON`]; Newton's steps take about five.
const BEZIER_STEPS: usize = 32;

impl CubicBezier {
    /// The curve CSS writes `cubic-bezier(x1, y1, x2, y2)`; `x1` and `x2` lie within 0..=1, as CSS has them.
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        let cx = 3. * x1;
        let bx = 3. * (x2 - x1) - cx;
        let cy = 3. * y1;
        let by = 3. * (y2 - y1) - cy;
        Self {
            points: [x1, y1, x2, y2],
            ax: 1. - cx - bx,
            bx,
            cx,
            ay: 1. - cy - by,
            by,
            cy,
        }
    }

    /// How far along the curve is `x` of the way through the time: 0 at 0, 1 at 1.
    pub fn at(self, x: f32) -> f32 {
        if x <= 0. {
            return 0.;
        }
        if x >= 1. {
            return 1.;
        }
        let t = self.time_of(f64::from(x));
        (((self.ay * t + self.by) * t + self.cy) * t) as f32
    }

    /// The curve as gpui's easing, for [`Animation::with_easing`].
    pub fn easing(self) -> impl Fn(f32) -> f32 + Copy + 'static {
        move |x| self.at(x)
    }

    /// The time of the curve at which it reaches `x`: by Newton's method, halving the bracket instead where a step
    /// would leave it (where the curve is nearly flat), as browsers find it.
    fn time_of(self, x: f64) -> f64 {
        let (mut low, mut high, mut t) = (0., 1., x);
        for _ in 0..BEZIER_STEPS {
            let off = ((self.ax * t + self.bx) * t + self.cx) * t - x;
            if off.abs() < BEZIER_EPSILON {
                break;
            }
            if off > 0. {
                high = t;
            } else {
                low = t;
            }
            let slope = (3. * self.ax * t + 2. * self.bx) * t + self.cx;
            let next = t - off / slope;
            t = if next > low && next < high {
                next
            } else {
                f64::midpoint(low, high)
            };
        }
        t
    }
}

/// CSS's `cubic-bezier(x1, y1, x2, y2)` as gpui's easing, for [`Animation::with_easing`].
pub fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64) -> impl Fn(f32) -> f32 + Copy + 'static {
    CubicBezier::new(x1, y1, x2, y2).easing()
}

/// The curves gasho-web moves by.
pub mod ease {
    use super::CubicBezier;

    /// Tailwind's `transition*` (`--default-transition-timing-function`, which is also `ease-in-out`; tailwindcss
    /// 4.3.5 `theme.css`).
    pub const TAILWIND: CubicBezier = CubicBezier::new(0.4, 0., 0.2, 1.);
    /// CSS's `ease`, by which tw-animate-css's `animate-in` runs.
    pub const CSS_EASE: CubicBezier = CubicBezier::new(0.25, 0.1, 0.25, 1.);
    /// framer-motion's `"easeIn"` (motion-utils `easing/ease.mjs`).
    pub const FRAMER_EASE_IN: CubicBezier = CubicBezier::new(0.42, 0., 1., 1.);
    /// framer-motion's `"easeOut"`. It is also what `{ duration }` without an `ease` runs by for a value that
    /// framer-motion hands to the browser: opacity, filter, clip-path (motion-dom `waapi/utils/apply-generator.mjs`).
    pub const FRAMER_EASE_OUT: CubicBezier = CubicBezier::new(0., 0., 0.58, 1.);
    /// framer-motion's `"easeInOut"`. It is also what `{ duration }` without an `ease` runs by for a value that
    /// framer-motion moves itself: height, width, x, scale (motion-dom `generators/keyframes.mjs`).
    pub const FRAMER_EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0., 0.58, 1.);
    /// The `EASE_OUT` gasho-web's components define for themselves (`panel.tsx`, `prompt-input.tsx`,
    /// `data-table.tsx`, `stat-card.tsx`, `activity-heatmap.tsx`), each with its own time.
    pub const WEB_EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1., 0.32, 1.);
    /// The curve EasyUI's parts move their content by (`unfold-accordion.tsx`, `semi-gauge.tsx`).
    pub const EASYUI_OUT: CubicBezier = CubicBezier::new(0.16, 1., 0.3, 1.);
}

/// A CSS transition or a framer-motion tween: a time, and the curve it is taken by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    pub duration: Duration,
    pub ease: CubicBezier,
}

impl Tween {
    /// Tailwind's `transition*`: 150ms (`--default-transition-duration`) by [`ease::TAILWIND`]. `duration-200` and
    /// its like set the time alone: `Tween::TRANSITION.lasting(200)`.
    pub const TRANSITION: Self = Self::new(150, ease::TAILWIND);
    /// tw-animate-css 1.4.0's `animate-in` (`enter`): 150ms by CSS's `ease`. gasho-web's dialogs, menus and palettes
    /// enter by it from [`ENTER_SCALE`] and transparent (`fade-in-0 zoom-in-95`, `dialog-styles.ts`), their
    /// backdrops from transparent alone.
    pub const ANIMATE_IN: Self = Self::new(150, ease::CSS_EASE);
    /// What framer-motion runs a value by that is given no transition at all, transforms apart, which spring
    /// (motion-dom `animation/utils/default-transitions.mjs`).
    pub const FRAMER_DEFAULT: Self = Self::new(300, CubicBezier::new(0.25, 0.1, 0.35, 1.));
    /// `motionTransitions.easeSoft` (`lib/motion-tokens.ts`).
    pub const SOFT: Self = Self::new(320, CubicBezier::new(0.22, 1., 0.36, 1.));
    /// `motionTransitions.easeFast` (`lib/motion-tokens.ts`).
    pub const FAST: Self = Self::new(200, CubicBezier::new(0.2, 0., 0., 1.));
    /// A sidebar item opening onto its children, and closing (`sidebar.tsx`).
    pub const SIDEBAR_UNFOLD: Self = Self::new(220, CubicBezier::new(0.32, 0.72, 0., 1.));
    /// A session's page coming in from the side it was turned to (`session-pages.tsx`).
    pub const PAGE_TURN: Self = Self::new(200, ease::FRAMER_EASE_OUT);
    /// One icon turning into another (`MorphingIcon`'s `TRANSITION`, `components/ui/morphing-icon.tsx`).
    pub const MORPHING_ICON: Self = Self::new(300, ease::TAILWIND);
    /// The name and description of the step a gauge has picked giving way to another's (`components/ui/semi-gauge.tsx`).
    pub const GAUGE_FADE: Self = Self::new(160, ease::EASYUI_OUT);

    pub const fn new(millis: u64, ease: CubicBezier) -> Self {
        Self {
            duration: Duration::from_millis(millis),
            ease,
        }
    }

    /// The same curve over another time.
    pub const fn lasting(self, millis: u64) -> Self {
        Self::new(millis, self.ease)
    }

    /// gpui's animation of it, run once.
    pub fn animation(self) -> Animation {
        Animation::new(self.duration).with_easing(self.ease.easing())
    }
}

/// The size gasho-web's dialogs, menus and palettes enter from by [`Tween::ANIMATE_IN`], of their own
/// (`zoom-in-95`, `dialog-styles.ts`).
pub const ENTER_SCALE: f32 = 0.95;

/// A framer-motion spring set by its physics (`{ type: "spring", stiffness, damping, mass }`), set off from rest
/// towards a target. Its moves are told as parts of the way there: 0 at the start, 1 at the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    stiffness: f64,
    damping: f64,
    mass: f64,
}

/// framer-motion's measure of a spring at rest over a move of under 5 (`restDelta`, `restSpeed`): at most this far
/// from its target, and at most this fast a second.
const REST_GRANULAR: (f64, f64) = (0.005, 0.01);
/// framer-motion's measure of a spring at rest over a longer move, in the moved value's own units (pixels).
const REST_DEFAULT: (f64, f64) = (0.5, 2.);
/// framer-motion looks for rest at every 50ms of a spring, and ends it at the first found (`calcGeneratorDuration`).
const REST_STEP_MILLIS: u64 = 50;
/// framer-motion stops looking for rest after 20s (`maxGeneratorDuration`).
const REST_MAX_MILLIS: u64 = 20_000;

impl Spring {
    /// `motionTransitions.springGentle` (`lib/motion-tokens.ts`): tabs, accordions, dialogs' fades.
    pub const GENTLE: Self = Self::new(170., 26., 0.9);
    /// `motionTransitions.springSmooth` (`lib/motion-tokens.ts`).
    pub const SMOOTH: Self = Self::new(200., 28., 0.85);
    /// `motionTransitions.springSnappy` (`lib/motion-tokens.ts`): buttons, hover marks.
    pub const SNAPPY: Self = Self::new(380., 30., 0.5);
    /// `motionTransitions.springMorph` (`lib/motion-tokens.ts`): a shared layout's moves, as a tab's background.
    pub const MORPH: Self = Self::new(220., 32., 1.);
    /// `motionTransitions.springResponsive` (`lib/motion-tokens.ts`): the home's stack of notifications. It goes
    /// about 1.5% past its target.
    pub const RESPONSIVE: Self = Self::new(320., 24., 0.7);
    /// `motionTransitions.springSoft` (`lib/motion-tokens.ts`).
    pub const SOFT: Self = Self::new(150., 22., 0.9);
    /// The sidebar's width, its drawer, and its marks of the picked and the hovered row moving (`sidebar.tsx`).
    pub const SIDEBAR: Self = Self::new(420., 36., 0.8);
    /// A dragged row's neighbours making way, and the row settling (`SORT_SPRING`, `lib/sortable.ts`).
    pub const SORT: Self = Self::new(520., 44., 0.8);
    /// A list's one highlight gliding to the active row: the command palette's (`command-palette.tsx`,
    /// `clone-palette.tsx`), a combobox's (`combobox-list.tsx`) and the composer's suggestions' (`glide`,
    /// `prompt-input.tsx`).
    pub const GLIDE: Self = Self::new(520., 40., 0.6);
    /// A sheet sliding in from the edge (`sheet.tsx`).
    pub const SHEET: Self = Self::new(380., 38., 0.9);
    /// The preview of a session's page over its tick (`TickPreview`, `session-pages.tsx`).
    pub const PAGE_PREVIEW: Self = Self::new(520., 36., 1.);
    /// A phone's list of a session's pages, from the bottom of the screen (`PhoneSheet`, `session-pages.tsx`).
    pub const PAGE_SHEET: Self = Self::new(420., 40., 1.);
    /// A badge's words rolling to the next (`Badge`, `components/ui/badge.tsx`).
    pub const BADGE: Self = Self::new(520., 36., 0.6);

    /// framer-motion's `mass` is 1 where gasho-web leaves it out.
    pub const fn new(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    /// Below 1 the spring goes past its target and back; at 1 and above it comes to it without passing it.
    pub fn damping_ratio(self) -> f64 {
        self.damping / (2. * (self.stiffness * self.mass).sqrt())
    }

    /// The part of the way the spring has come `secs` seconds after setting off.
    pub fn value(self, secs: f32) -> f32 {
        self.motion(f64::from(secs)).0 as f32
    }

    /// How long framer-motion runs the spring over `distance`, in the moved value's own units: until it is at rest,
    /// found at every 50ms. A move of under 5 (opacity, scale) is held to a finer measure of rest than a longer one
    /// (pixels). A move of 0 takes no time, and is not to be animated.
    pub fn settle_time(self, distance: f32) -> Duration {
        let distance = f64::from(distance.abs());
        let (rest_delta, rest_speed) = if distance < 5. { REST_GRANULAR } else { REST_DEFAULT };
        let mut millis = 0;
        while millis < REST_MAX_MILLIS {
            let (along, speed) = self.motion(millis as f64 / 1000.);
            if (distance * (1. - along)).abs() <= rest_delta && (distance * speed).abs() <= rest_speed {
                break;
            }
            millis += REST_STEP_MILLIS;
        }
        Duration::from_millis(millis)
    }

    /// How long the spring runs, set off `delta` short of its target at `velocity` a second, until it is at rest by
    /// `rest` (`restDelta`, `restSpeed`), found at every 50ms.
    fn rest_time(self, delta: f64, velocity: f64, (rest_delta, rest_speed): (f64, f64)) -> Duration {
        let mut millis = 0;
        while millis < REST_MAX_MILLIS {
            let (past, speed) = self.moving(millis as f64 / 1000., delta, velocity);
            if past.abs() <= rest_delta && speed.abs() <= rest_speed {
                break;
            }
            millis += REST_STEP_MILLIS;
        }
        Duration::from_millis(millis)
    }

    /// The spring run over `distance` as framer-motion runs it.
    pub fn run(self, distance: f32) -> SpringRun {
        SpringRun {
            spring: self,
            duration: self.settle_time(distance),
        }
    }

    /// The spring set off from `from` towards `to` at `velocity` a second, as framer-motion sets one off on a value
    /// already moving: the value goes on as fast as it went, and comes round to `to`.
    pub fn set_off(self, from: f32, to: f32, velocity: f32) -> SpringMove {
        SpringMove::new(self, from, to, velocity, rest_measure(f64::from(to - from)))
    }

    /// The part of the way come `t` seconds after setting off from rest, and how fast it is coming, in parts a second.
    /// framer-motion's closed forms (motion-dom `generators/spring.mjs`).
    fn motion(self, t: f64) -> (f64, f64) {
        let undamped = (self.stiffness / self.mass).sqrt();
        let ratio = self.damping_ratio();
        let decay = ratio * undamped;
        if ratio < 1. {
            let damped = undamped * (1. - ratio * ratio).sqrt();
            let envelope = (-decay * t).exp();
            let (sin, cos) = (damped * t).sin_cos();
            (
                1. - envelope * (decay / damped * sin + cos),
                envelope * undamped * undamped / damped * sin,
            )
        } else if ratio == 1. {
            let envelope = (-undamped * t).exp();
            (1. - envelope * (1. + undamped * t), envelope * undamped * undamped * t)
        } else {
            // framer-motion cuts a physics spring short once a damped frequency of over 1000 rad/s has turned 300 rad;
            // Gasho's springs' are under 40 rad/s.
            let damped = undamped * (ratio * ratio - 1.).sqrt();
            let (slow, fast) = (decay - damped, decay + damped);
            let p = decay / damped;
            let (slow_part, fast_part) = ((1. + p) / 2., (1. - p) / 2.);
            let (slow_left, fast_left) = ((-slow * t).exp(), (-fast * t).exp());
            (
                1. - slow_part * slow_left - fast_part * fast_left,
                slow * slow_part * slow_left + fast * fast_part * fast_left,
            )
        }
    }

    /// Where the spring is `t` seconds after setting off `delta` short of its target at `velocity` a second: how far
    /// past its target it is (short of it, below 0), and how fast it goes. framer-motion's closed forms (motion-dom
    /// `generators/spring.mjs`).
    fn moving(self, t: f64, delta: f64, velocity: f64) -> (f64, f64) {
        let undamped = (self.stiffness / self.mass).sqrt();
        let ratio = self.damping_ratio();
        let decay = ratio * undamped;
        if ratio < 1. {
            let damped = undamped * (1. - ratio * ratio).sqrt();
            let swing = (decay * delta - velocity) / damped;
            let envelope = (-decay * t).exp();
            let (sin, cos) = (damped * t).sin_cos();
            (
                -envelope * (swing * sin + delta * cos),
                envelope * ((decay * swing + delta * damped) * sin + (decay * delta - swing * damped) * cos),
            )
        } else if ratio == 1. {
            let envelope = (-undamped * t).exp();
            let lag = undamped * delta - velocity;
            (
                -envelope * (delta + lag * t),
                envelope * (velocity + undamped * lag * t),
            )
        } else {
            // framer-motion cuts a physics spring short once a damped frequency of over 1000 rad/s has turned 300 rad;
            // Gasho's springs' are under 40 rad/s.
            let damped = undamped * (ratio * ratio - 1.).sqrt();
            let (slow, fast) = (decay - damped, decay + damped);
            let lag = (decay * delta - velocity) / damped;
            let (slow_part, fast_part) = ((delta + lag) / 2., (delta - lag) / 2.);
            let (slow_left, fast_left) = ((-slow * t).exp(), (-fast * t).exp());
            (
                -slow_part * slow_left - fast_part * fast_left,
                slow * slow_part * slow_left + fast * fast_part * fast_left,
            )
        }
    }
}

/// framer-motion's measure of rest for a move of `distance` in the moved value's own units: finer under 5.
fn rest_measure(distance: f64) -> (f64, f64) {
    if distance.abs() < 5. {
        REST_GRANULAR
    } else {
        REST_DEFAULT
    }
}

/// A spring set off from a value towards a target at a speed, run until framer-motion has it at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringMove {
    spring: Spring,
    from: f32,
    to: f32,
    velocity: f32,
    duration: Duration,
}

impl SpringMove {
    fn new(spring: Spring, from: f32, to: f32, velocity: f32, rest: (f64, f64)) -> Self {
        Self {
            spring,
            from,
            to,
            velocity,
            duration: spring.rest_time(f64::from(to - from), f64::from(velocity), rest),
        }
    }

    pub fn duration(self) -> Duration {
        self.duration
    }

    pub fn target(self) -> f32 {
        self.to
    }

    /// Where it is `secs` seconds after setting off: at its target from its duration on.
    pub fn value(self, secs: f32) -> f32 {
        if secs >= self.duration.as_secs_f32() {
            return self.to;
        }
        (f64::from(self.to) + self.motion(secs).0) as f32
    }

    /// How fast it goes `secs` seconds after setting off, a second.
    pub fn velocity(self, secs: f32) -> f32 {
        if secs >= self.duration.as_secs_f32() {
            return 0.;
        }
        self.motion(secs).1 as f32
    }

    fn motion(self, secs: f32) -> (f64, f64) {
        self.spring.moving(
            f64::from(secs),
            f64::from(self.to - self.from),
            f64::from(self.velocity),
        )
    }
}

/// A framer-motion spring set by its time and bounce (`{ type: "spring", duration, bounce }`): it ends at `duration`
/// whatever the distance, bouncing more the higher `bounce` is (0 does not pass the target).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DurationSpring {
    secs: f64,
    bounce: f64,
}

/// How far a duration spring has left to go at its duration (framer-motion's `safeMin`).
const DURATION_SPRING_LEFT: f64 = 0.001;
/// framer-motion keeps a spring set by bounce this damped at the least (`minDamping`).
const MIN_DAMPING_RATIO: f64 = 0.05;
/// framer-motion holds a spring's duration within 0.01s..=10s (`minDuration`, `maxDuration`).
const DURATION_SPRING_SECS: (f64, f64) = (0.01, 10.);

impl DurationSpring {
    /// The editor's height gliding to its text's (`prompt-input.tsx`).
    pub const COMPOSER_HEIGHT: Self = Self::new(0.34, 0.);
    /// The row of attached files opening and closing (`prompt-input.tsx`).
    pub const ATTACHMENTS: Self = Self::new(0.35, 0.);
    /// An attached file's chip coming and going (`prompt-input.tsx`).
    pub const ATTACHMENT: Self = Self::new(0.3, 0.1);
    /// The send button's corners rounding into the stop button's and back (`prompt-input.tsx`).
    pub const SEND_BUTTON: Self = Self::new(0.35, 0.25);
    /// The send button's arrow going as the stop button comes, and coming back (`prompt-input.tsx`).
    pub const SEND_ARROW: Self = Self::new(0.35, 0.2);
    /// The stop button's square coming in the send button, and going (`prompt-input.tsx`).
    pub const STOP_SQUARE: Self = Self::new(0.35, 0.3);

    /// The spring framer-motion writes `{ type: "spring", duration: secs, bounce }`. A negative `bounce` comes
    /// to the target more slowly at first, and arrives at the same time.
    pub const fn new(secs: f64, bounce: f64) -> Self {
        Self { secs, bounce }
    }

    /// The physics framer-motion finds for it (`findSpring`): the stiffness at which the spring has
    /// [`DURATION_SPRING_LEFT`] left to go at its duration, with a mass of 1.
    pub fn spring(self) -> Spring {
        let ratio = if self.bounce < 0. {
            1. / (1. + self.bounce).max(MIN_DAMPING_RATIO)
        } else {
            (1. - self.bounce).max(MIN_DAMPING_RATIO)
        };
        let secs = self.duration().as_secs_f64();
        let critical = if ratio < 1. {
            let height = ratio / (1. - ratio * ratio).sqrt();
            approximate_root(
                |freq| DURATION_SPRING_LEFT - height * (-freq * ratio * secs).exp(),
                |freq| height * ratio * secs * (-freq * ratio * secs).exp(),
                5. / secs,
            )
        } else {
            approximate_root(
                |freq| (-freq * secs).exp() * (freq * secs + 1.) - DURATION_SPRING_LEFT,
                |freq| -(-freq * secs).exp() * freq * secs * secs,
                5. / secs,
            )
        };
        let undamped = critical * overdamped_freq_scale(ratio, critical * secs);
        let stiffness = undamped * undamped;
        Spring::new(stiffness, ratio * 2. * stiffness.sqrt(), 1.)
    }

    /// How long framer-motion runs it.
    pub fn duration(self) -> Duration {
        let (min, max) = DURATION_SPRING_SECS;
        Duration::from_secs_f64(self.secs.clamp(min, max))
    }

    /// The spring run as framer-motion runs it: for its duration, from rest.
    pub fn run(self) -> SpringRun {
        SpringRun {
            spring: self.spring(),
            duration: self.duration(),
        }
    }
}

/// framer-motion's Newton's method: eleven steps from `guess`, converged or not (`approximateRoot`).
fn approximate_root(f: impl Fn(f64) -> f64, slope: impl Fn(f64) -> f64, guess: f64) -> f64 {
    (1..12).fold(guess, |x, _| x - f(x) / slope(x))
}

/// How much faster an overdamped duration spring's undamped frequency is than the critically damped one's, for it to
/// have as far left to go at its duration (`overdampedFreqScale`).
fn overdamped_freq_scale(ratio: f64, critical_freq_time: f64) -> f64 {
    if ratio <= 1. {
        return 1.;
    }
    let root = (ratio * ratio - 1.).sqrt();
    let (slow, fast) = (ratio - root, ratio + root);
    let target = 2. * root * (-critical_freq_time).exp() * (1. + critical_freq_time);
    approximate_root(
        |freq_time| fast * (-slow * freq_time).exp() - slow * (-fast * freq_time).exp() - target,
        |freq_time| (-fast * freq_time).exp() - (-slow * freq_time).exp(),
        critical_freq_time,
    ) / critical_freq_time
}

/// A spring run for as long as framer-motion runs it: gpui's [`Animation`] of it, and where the spring is at each
/// delta of that animation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringRun {
    spring: Spring,
    duration: Duration,
}

impl SpringRun {
    pub fn duration(self) -> Duration {
        self.duration
    }

    /// gpui's animation of the run, linear: [`Self::at`] gives its delta the spring's curve.
    pub fn animation(self) -> Animation {
        Animation::new(self.duration)
    }

    /// The part of the way the spring has come `delta` of the way through the run: past 1 on the way where it
    /// bounces, and 1 at the end, where framer-motion puts it at its target.
    pub fn at(self, delta: f32) -> f32 {
        if delta >= 1. {
            return 1.;
        }
        self.spring.value(delta * self.duration.as_secs_f32())
    }
}

/// These curves and springs as egpui's motion (`egpui::motion`) takes them, which works them out as these are: the
/// parts of `crates/ui-kit/src/anim/` that egpui moves (its `Course`, `Hovered`, `layout_motion`) are given them in egpui's types.
impl From<Tween> for egpui::motion::Tween {
    fn from(tween: Tween) -> Self {
        let [x1, y1, x2, y2] = tween.ease.points.map(|point| point as f32);
        Self::new(
            tween.duration.as_secs_f32(),
            egpui::motion::Easing::CubicBezier(x1, y1, x2, y2),
        )
    }
}

impl From<Spring> for egpui::motion::Spring {
    fn from(spring: Spring) -> Self {
        Self::new(spring.stiffness as f32, spring.damping as f32, spring.mass as f32)
    }
}

impl From<DurationSpring> for egpui::motion::DurationSpring {
    fn from(spring: DurationSpring) -> Self {
        Self::new(spring.secs as f32, spring.bounce as f32)
    }
}

impl From<Tween> for egpui::motion::Timing {
    fn from(tween: Tween) -> Self {
        Self::Css(tween.into())
    }
}

impl From<Spring> for egpui::motion::Timing {
    fn from(spring: Spring) -> Self {
        Self::Spring(spring.into())
    }
}

impl From<DurationSpring> for egpui::motion::Timing {
    fn from(spring: DurationSpring) -> Self {
        Self::DurationSpring(spring.into())
    }
}

/// framer-motion's drag glides on by this part of the speed a value is let go at, a second (inertia's `power`).
const THROW_POWER: f64 = 0.8;
/// The time over which a value thrown by framer-motion's drag slows to a part of e of its speed, in seconds (the
/// drag's `timeConstant`).
const THROW_TIME_CONSTANT: f64 = 0.75;
/// The spring framer-motion's drag springs a value thrown out of its constraints back by, while it is elastic
/// (`bounceStiffness`, `bounceDamping`).
const THROW_BOUNCE: Spring = Spring::new(200., 40., 1.);
/// The drag's measure of rest of a thrown value (`restDelta`, `restSpeed`).
const THROW_REST: (f64, f64) = (1., 10.);

/// A value framer-motion's drag throws as it is let go, between constraints (an `inertia` animation,
/// `VisualElementDragControls.startAnimation`): it glides on by a part of the speed it was let go at, slowing down,
/// and once out of its constraints is sprung back to the nearer end. Let go still within them, it stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throw {
    from: f32,
    /// How far it glides, unless it is sprung back first.
    glide: f32,
    /// When it is sprung back, in seconds, and the spring.
    bounce: Option<(f32, SpringMove)>,
    /// Where it comes to rest.
    end: f32,
    duration: Duration,
}

impl Throw {
    /// The value let go at `from`, going `velocity` a second, between `min` and `max`.
    pub fn new(from: f32, velocity: f32, min: f32, max: f32) -> Self {
        let glide = THROW_POWER * f64::from(velocity);
        let target = f64::from(from) + glide;
        let out = |value: f64| value < f64::from(min) || value > f64::from(max);
        let nearer = |value: f64| {
            if (f64::from(min) - value).abs() < (f64::from(max) - value).abs() {
                min
            } else {
                max
            }
        };
        // The glide's speed `secs` in.
        let speed = |secs: f64| glide / THROW_TIME_CONSTANT * (-secs / THROW_TIME_CONSTANT).exp();
        let bounce = |secs: f64, at: f32| {
            let spring = SpringMove::new(THROW_BOUNCE, at, nearer(f64::from(at)), speed(secs) as f32, THROW_REST);
            (secs as f32, spring)
        };
        let (bounce, end, duration) = if out(f64::from(from)) {
            let (secs, spring) = bounce(0., from);
            (Some((secs, spring)), spring.target(), spring.duration())
        } else if out(target) && (target - f64::from(nearer(target))).abs() > THROW_REST.0 {
            // It glides out where it passes the end: the glide's way left there is how far it would go beyond it.
            let edge = nearer(target);
            let secs = THROW_TIME_CONSTANT * (glide / (target - f64::from(edge))).ln();
            let (secs, spring) = bounce(secs, edge);
            (
                Some((secs, spring)),
                edge,
                Duration::from_secs_f32(secs) + spring.duration(),
            )
        } else {
            // A glide ends where its way left is under the measure of rest; just out of the constraints, the spring
            // back is at rest at once.
            let secs = if glide.abs() > THROW_REST.0 {
                THROW_TIME_CONSTANT * (glide.abs() / THROW_REST.0).ln()
            } else {
                0.
            };
            (
                None,
                target.clamp(f64::from(min), f64::from(max)) as f32,
                Duration::from_secs_f64(secs),
            )
        };
        Self {
            from,
            glide: glide as f32,
            bounce,
            end,
            duration,
        }
    }

    pub fn duration(self) -> Duration {
        self.duration
    }

    /// Where it comes to rest.
    pub fn target(self) -> f32 {
        self.end
    }

    /// Where it is `secs` seconds after it was let go.
    pub fn value(self, secs: f32) -> f32 {
        match self.bounce {
            Some((at, spring)) if secs >= at => spring.value(secs - at),
            _ if secs >= self.duration.as_secs_f32() => self.end,
            _ => self.from + self.glide * (1. - (-secs / THROW_TIME_CONSTANT as f32).exp()),
        }
    }

    /// How fast it goes `secs` seconds after it was let go, a second.
    pub fn velocity(self, secs: f32) -> f32 {
        match self.bounce {
            Some((at, spring)) if secs >= at => spring.velocity(secs - at),
            _ if secs >= self.duration.as_secs_f32() => 0.,
            _ => self.glide / THROW_TIME_CONSTANT as f32 * (-secs / THROW_TIME_CONSTANT as f32).exp(),
        }
    }
}

/// A value moved as framer-motion moves a motion value: put somewhere, sprung to a target from where it is and as fast
/// as it goes, or thrown. A new move takes over from where the last one is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionValue {
    since: Instant,
    path: Path,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Path {
    Still(f32),
    Spring(SpringMove),
    Throw(Throw),
}

impl MotionValue {
    /// The value put at `value`.
    pub fn new(value: f32, now: Instant) -> Self {
        Self {
            since: now,
            path: Path::Still(value),
        }
    }

    /// Where it is at `now`.
    pub fn at(&self, now: Instant) -> f32 {
        let secs = self.secs(now);
        match self.path {
            Path::Still(value) => value,
            Path::Spring(spring) => spring.value(secs),
            Path::Throw(throw) => throw.value(secs),
        }
    }

    /// How fast it goes at `now`, a second.
    pub fn velocity(&self, now: Instant) -> f32 {
        let secs = self.secs(now);
        match self.path {
            Path::Still(_) => 0.,
            Path::Spring(spring) => spring.velocity(secs),
            Path::Throw(throw) => throw.velocity(secs),
        }
    }

    /// Where it comes to rest.
    pub fn target(&self) -> f32 {
        match self.path {
            Path::Still(value) => value,
            Path::Spring(spring) => spring.target(),
            Path::Throw(throw) => throw.target(),
        }
    }

    /// Whether it still moves at `now`: until then, what shows it is to be drawn again at each frame.
    pub fn is_moving(&self, now: Instant) -> bool {
        let duration = match self.path {
            Path::Still(_) => return false,
            Path::Spring(spring) => spring.duration(),
            Path::Throw(throw) => throw.duration(),
        };
        now.saturating_duration_since(self.since) < duration
    }

    /// Puts it at `value` at once, and stops it there.
    pub fn set(&mut self, value: f32, now: Instant) {
        *self = Self::new(value, now);
    }

    /// Springs it to `target` from where it is, as fast as it goes: unless it already goes there, as framer-motion
    /// leaves a value alone that is animated to where it is animated already.
    pub fn spring_to(&mut self, spring: Spring, target: f32, now: Instant) {
        if self.target() != target {
            self.spring_from(spring, self.at(now), target, now);
        }
    }

    /// Springs it to `target` from `from`, as fast as it goes: from where it shows now that what it is measured from
    /// has moved under it (a layout moving).
    pub fn spring_from(&mut self, spring: Spring, from: f32, target: f32, now: Instant) {
        let velocity = self.velocity(now);
        let path = spring.set_off(from, target, velocity);
        self.since = now;
        self.path = if path.duration().is_zero() {
            Path::Still(target)
        } else {
            Path::Spring(path)
        };
    }

    /// Throws it from where it is at `velocity` a second, between `min` and `max`, as framer-motion's drag throws the
    /// value let go.
    pub fn throw(&mut self, velocity: f32, min: f32, max: f32, now: Instant) {
        let throw = Throw::new(self.at(now), velocity, min, max);
        self.since = now;
        self.path = if throw.duration().is_zero() {
            Path::Still(throw.target())
        } else {
            Path::Throw(throw)
        };
    }

    fn secs(&self, now: Instant) -> f32 {
        now.saturating_duration_since(self.since).as_secs_f32()
    }
}

/// Tailwind's `animate-spin` (`spin 1s linear infinite`): its delta is the part of a turn made.
pub fn spin() -> Animation {
    Animation::new(Duration::from_secs(1)).repeat()
}

/// Tailwind's `animate-ping` (`ping 1s cubic-bezier(0, 0, 0.2, 1) infinite`): its delta goes to [`Ping::at`].
pub fn ping() -> Animation {
    Animation::new(Duration::from_secs(1)).repeat()
}

/// Tailwind's `animate-pulse` (`pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite`): its delta goes to
/// [`pulse_opacity`].
pub fn pulse() -> Animation {
    Animation::new(Duration::from_secs(2)).repeat()
}

/// `animate-ping`'s curve, taken from each keyframe to the next as CSS takes it (tailwindcss 4.3.5 `theme.css`).
const PING_EASE: CubicBezier = CubicBezier::new(0., 0., 0.2, 1.);
/// `animate-pulse`'s curve, taken from each keyframe to the next.
const PULSE_EASE: CubicBezier = CubicBezier::new(0.4, 0., 0.6, 1.);

/// A dot of `animate-ping` at a point of its round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ping {
    /// Of the dot's own size.
    pub scale: f32,
    /// Of the dot's own opacity (`opacity-60` starts it at 0.6).
    pub opacity: f32,
}

impl Ping {
    /// The dot `delta` of the way through a round: over the first three quarters it grows to twice its size and
    /// fades out, then stays so until the next round.
    pub fn at(delta: f32) -> Self {
        let grown = PING_EASE.at(delta / 0.75);
        Self {
            scale: 1. + grown,
            opacity: 1. - grown,
        }
    }
}

/// `animate-pulse`'s opacity `delta` of the way through a round: from opaque to half at the middle, and back.
pub fn pulse_opacity(delta: f32) -> f32 {
    if delta < 0.5 {
        1. - 0.5 * PULSE_EASE.at(delta / 0.5)
    } else {
        0.5 + 0.5 * PULSE_EASE.at((delta - 0.5) / 0.5)
    }
}

/// The shake of the bell gasho-web's `StatusDot` shows in place of a dot, as it comes (`SHAKE`,
/// `{ duration: 0.5, ease: "easeInOut" }`), run once: its delta goes to [`bell_angle`].
pub fn bell_shake() -> Animation {
    Animation::new(Duration::from_millis(500))
}

/// The angles of the bell's shake (`SHAKE`'s `rotate`), in degrees: framer-motion spaces them evenly over its time.
const BELL_ANGLES: [f32; 7] = [0., -12., 10., -8., 6., -2., 0.];

/// How far the bell is turned, in degrees, `delta` of the way through its shake: from each angle to the next by
/// framer-motion's `"easeInOut"`, which it takes for each of them (motion-dom `generators/keyframes.mjs`).
pub fn bell_angle(delta: f32) -> f32 {
    let steps = (BELL_ANGLES.len() - 1) as f32;
    let along = delta.clamp(0., 1.) * steps;
    let step = (along as usize).min(BELL_ANGLES.len() - 2);
    let (from, to) = (BELL_ANGLES[step], BELL_ANGLES[step + 1]);
    from + (to - from) * ease::FRAMER_EASE_IN_OUT.at(along - step as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURVES: [CubicBezier; 9] = [
        ease::TAILWIND,
        ease::CSS_EASE,
        ease::FRAMER_EASE_IN,
        ease::FRAMER_EASE_OUT,
        ease::FRAMER_EASE_IN_OUT,
        ease::WEB_EASE_OUT,
        Tween::SIDEBAR_UNFOLD.ease,
        PING_EASE,
        PULSE_EASE,
    ];

    /// The curve's y where its x is `x`, found by halving alone, apart from [`CubicBezier::at`]'s way.
    fn bisected(x1: f64, y1: f64, x2: f64, y2: f64, x: f64) -> f64 {
        let bernstein =
            |t: f64, a: f64, b: f64| 3. * (1. - t) * (1. - t) * t * a + 3. * (1. - t) * t * t * b + t * t * t;
        let (mut low, mut high) = (0., 1.);
        for _ in 0..100 {
            let t = f64::midpoint(low, high);
            if bernstein(t, x1, x2) < x {
                low = t;
            } else {
                high = t;
            }
        }
        bernstein(f64::midpoint(low, high), y1, y2)
    }

    #[test]
    fn a_curve_runs_from_0_to_1_and_never_back() {
        for curve in CURVES {
            assert_eq!(curve.at(0.), 0., "{curve:?}");
            assert_eq!(curve.at(1.), 1., "{curve:?}");
            let mut last = 0.;
            for i in 1..=1000 {
                let y = curve.at(i as f32 / 1000.);
                assert!((last..=1.).contains(&y), "{curve:?} at {i}: {y} after {last}");
                last = y;
            }
        }
    }

    #[test]
    fn css_ease_is_where_browsers_have_it() {
        // Browsers give `ease` these values (Chromium's and WebKit's cubic-bezier tests).
        let ease = ease::CSS_EASE;
        assert!((ease.at(0.25) - 0.408_510_6).abs() < 1e-3, "{}", ease.at(0.25));
        assert!((ease.at(0.5) - 0.802_403_4).abs() < 1e-3, "{}", ease.at(0.5));
        assert!((ease.at(0.75) - 0.960_459).abs() < 1e-3, "{}", ease.at(0.75));
        // framer-motion's easeInOut and pulse's curve are symmetric about their middle.
        for curve in [ease::FRAMER_EASE_IN_OUT, PULSE_EASE] {
            assert!((curve.at(0.5) - 0.5).abs() < 1e-6, "{curve:?}");
            for x in [0.1, 0.3, 0.45] {
                assert!((curve.at(x) + curve.at(1. - x) - 1.).abs() < 1e-6, "{curve:?} at {x}");
            }
        }
    }

    #[test]
    fn a_curve_is_found_where_halving_alone_finds_it() {
        let points = [
            (0.4, 0., 0.2, 1.),
            (0.25, 0.1, 0.25, 1.),
            (0., 0., 0.58, 1.),
            (0.42, 0., 1., 1.),
            (0.23, 1., 0.32, 1.),
            (0.32, 0.72, 0., 1.),
            // Flat at the start: Newton's steps leave the bracket there.
            (1., 0., 1., 1.),
            (0., 0., 1., 1.),
        ];
        for (x1, y1, x2, y2) in points {
            let curve = CubicBezier::new(x1, y1, x2, y2);
            let easing = cubic_bezier(x1, y1, x2, y2);
            for i in 1..100 {
                let x = i as f32 / 100.;
                let want = bisected(x1, y1, x2, y2, f64::from(x));
                assert!(
                    (f64::from(curve.at(x)) - want).abs() < 1e-5,
                    "({x1}, {y1}, {x2}, {y2}) at {x}: {} for {want}",
                    curve.at(x)
                );
                assert_eq!(easing(x), curve.at(x));
            }
        }
    }

    #[test]
    fn tweens_take_gasho_web_s_times_and_curves() {
        // As gasho-web's sources and the packages it builds with write them.
        let tweens = [
            // tailwindcss 4.3.5 theme.css: --default-transition-duration, --default-transition-timing-function.
            (Tween::TRANSITION, 150, (0.4, 0., 0.2, 1.)),
            // tw-animate-css 1.4.0: animate-in's --tw-duration (.15s) and --tw-ease (ease).
            (Tween::ANIMATE_IN, 150, (0.25, 0.1, 0.25, 1.)),
            // motion-dom 14.12.0 default-transitions.mjs: `ease`.
            (Tween::FRAMER_DEFAULT, 300, (0.25, 0.1, 0.35, 1.)),
            // lib/motion-tokens.ts: easeSoft, easeFast.
            (Tween::SOFT, 320, (0.22, 1., 0.36, 1.)),
            (Tween::FAST, 200, (0.2, 0., 0., 1.)),
            // components/ui/sidebar.tsx: an item's children opening.
            (Tween::SIDEBAR_UNFOLD, 220, (0.32, 0.72, 0., 1.)),
            // components/session-pages.tsx: `{ duration: 0.2, ease: "easeOut" }`, with motion-utils 14.7.0's easeOut.
            (Tween::PAGE_TURN, 200, (0., 0., 0.58, 1.)),
            // components/ui/morphing-icon.tsx: `{ duration: 0.3, ease: [0.4, 0, 0.2, 1] }`.
            (Tween::MORPHING_ICON, 300, (0.4, 0., 0.2, 1.)),
            // components/ui/semi-gauge.tsx: FADE, `{ duration: 0.16, ease: [0.16, 1, 0.3, 1] }`.
            (Tween::GAUGE_FADE, 160, (0.16, 1., 0.3, 1.)),
        ];
        for (tween, millis, (x1, y1, x2, y2)) in tweens {
            assert_eq!(tween.duration, Duration::from_millis(millis), "{tween:?}");
            assert_eq!(tween.ease, CubicBezier::new(x1, y1, x2, y2), "{tween:?}");
        }
        // motion-utils 14.7.0 ease.mjs, and the EASE_OUT of panel.tsx, prompt-input.tsx and chart-primitives.tsx.
        assert_eq!(ease::FRAMER_EASE_IN, CubicBezier::new(0.42, 0., 1., 1.));
        assert_eq!(ease::FRAMER_EASE_IN_OUT, CubicBezier::new(0.42, 0., 0.58, 1.));
        assert_eq!(ease::WEB_EASE_OUT, CubicBezier::new(0.23, 1., 0.32, 1.));
        // tw-animate-css 1.4.0: zoom-in-95 sets --tw-enter-scale to 95%.
        assert_eq!(ENTER_SCALE, 0.95);
    }

    #[test]
    fn a_tween_is_animated_over_its_time_by_its_curve() {
        let animation = Tween::TRANSITION.animation();
        assert_eq!(animation.duration, Duration::from_millis(150));
        assert!(animation.oneshot);
        assert_eq!((animation.easing)(0.3), ease::TAILWIND.at(0.3));

        let longer = Tween::TRANSITION.lasting(200);
        assert_eq!(longer.duration, Duration::from_millis(200));
        assert_eq!(longer.ease, ease::TAILWIND);
    }

    /// The spring's motion found step by step from its forces (m·x'' = −k·(x − 1) − c·x', by Runge–Kutta), apart from
    /// the closed forms.
    fn integrated(spring: Spring, until: f64) -> (f64, f64) {
        integrated_from(spring, 0., 1., 0., until)
    }

    /// The same, set off from `from` towards `to` at `velocity` a second.
    fn integrated_from(spring: Spring, from: f64, to: f64, velocity: f64, until: f64) -> (f64, f64) {
        let Spring {
            stiffness,
            damping,
            mass,
        } = spring;
        let force = |x: f64, v: f64| (-stiffness * (x - to) - damping * v) / mass;
        let step = 1e-4;
        let (mut x, mut v) = (from, velocity);
        for _ in 0..(until / step).round() as usize {
            let (x1, v1) = (v, force(x, v));
            let (x2, v2) = (v + v1 * step / 2., force(x + x1 * step / 2., v + v1 * step / 2.));
            let (x3, v3) = (v + v2 * step / 2., force(x + x2 * step / 2., v + v2 * step / 2.));
            let (x4, v4) = (v + v3 * step, force(x + x3 * step, v + v3 * step));
            x += step / 6. * (x1 + 2. * x2 + 2. * x3 + x4);
            v += step / 6. * (v1 + 2. * v2 + 2. * v3 + v4);
        }
        (x, v)
    }

    #[test]
    fn a_spring_moves_as_its_forces_move_it() {
        let springs = [
            Spring::RESPONSIVE,
            Spring::SIDEBAR,
            Spring::SNAPPY,
            Spring::GENTLE,
            DurationSpring::COMPOSER_HEIGHT.spring(),
            DurationSpring::SEND_BUTTON.spring(),
            DurationSpring::new(0.3, -0.5).spring(),
        ];
        for spring in springs {
            for until in [0.016, 0.05, 0.1, 0.2, 0.4] {
                let (along, speed) = spring.motion(until);
                let (want_along, want_speed) = integrated(spring, until);
                assert!(
                    (along - want_along).abs() < 1e-6,
                    "{spring:?} at {until}s: {along} for {want_along}"
                );
                assert!(
                    (speed - want_speed).abs() < 1e-4,
                    "{spring:?} at {until}s: {speed} for {want_speed}"
                );
            }
            assert_eq!(spring.value(0.), 0.);
        }
    }

    /// The farthest the spring goes over its first two seconds.
    fn farthest(spring: Spring) -> f32 {
        (0..2000).map(|ms| spring.value(ms as f32 / 1000.)).fold(0., f32::max)
    }

    #[test]
    fn a_spring_passes_its_target_only_when_it_is_underdamped() {
        // Underdamped by 0.80, it passes by exp(−π·ζ/√(1 − ζ²)): about 1.5%.
        let ratio = Spring::RESPONSIVE.damping_ratio();
        assert!(ratio < 1.);
        let overshoot = (-std::f64::consts::PI * ratio / (1. - ratio * ratio).sqrt()).exp() as f32;
        assert!((farthest(Spring::RESPONSIVE) - 1. - overshoot).abs() < 1e-4);
        assert!((overshoot - 0.015).abs() < 1e-3, "{overshoot}");

        for spring in [
            Spring::SNAPPY,
            Spring::GENTLE,
            Spring::MORPH,
            Spring::SORT,
            Spring::GLIDE,
        ] {
            assert!(spring.damping_ratio() > 1., "{spring:?}");
            assert!(farthest(spring) <= 1., "{spring:?}");
        }
        assert_eq!(DurationSpring::COMPOSER_HEIGHT.spring().damping_ratio(), 1.);
        assert!(farthest(DurationSpring::COMPOSER_HEIGHT.spring()) <= 1.);
        assert!(farthest(DurationSpring::SEND_BUTTON.spring()) > 1.);
    }

    /// Whether framer-motion has the spring at rest at `secs` over `distance`.
    fn at_rest(spring: Spring, distance: f64, secs: f64) -> bool {
        let (rest_delta, rest_speed) = if distance < 5. { REST_GRANULAR } else { REST_DEFAULT };
        let (along, speed) = spring.motion(secs);
        (distance * (1. - along)).abs() <= rest_delta && (distance * speed).abs() <= rest_speed
    }

    #[test]
    fn a_spring_ends_at_the_first_50ms_framer_motion_finds_it_at_rest() {
        for spring in [
            Spring::SNAPPY,
            Spring::RESPONSIVE,
            Spring::GENTLE,
            Spring::SIDEBAR,
            Spring::SORT,
        ] {
            for distance in [1., 6., 100., 256.] {
                let time = spring.settle_time(distance);
                let millis = time.as_millis() as u64;
                assert_eq!(millis % REST_STEP_MILLIS, 0, "{spring:?} over {distance}: {time:?}");
                let secs = time.as_secs_f64();
                assert!(
                    at_rest(spring, f64::from(distance), secs),
                    "{spring:?} over {distance}: {time:?}"
                );
                assert!(
                    !at_rest(spring, f64::from(distance), secs - 0.05),
                    "{spring:?} over {distance}: {time:?}"
                );
                assert_eq!(spring.settle_time(-distance), time);
            }
        }
        // A short move of pixels is done by a coarse measure; a long one by a finer one than opacity's.
        let gentle = |distance| Spring::GENTLE.settle_time(distance);
        assert!(gentle(6.) < gentle(1.), "{:?} {:?}", gentle(6.), gentle(1.));
        assert!(gentle(1.) <= gentle(256.), "{:?} {:?}", gentle(1.), gentle(256.));
        assert_eq!(Spring::SNAPPY.settle_time(0.), Duration::ZERO);
    }

    #[test]
    fn a_spring_moves_and_rests_as_framer_motion_s_own_spring_does() {
        // framer-motion 14.12.0's own `spring({ keyframes: [0, distance], stiffness, damping, mass })`, run on
        // gasho-web's motion-dom: where it is over a move of 1 at 50, 100, 200 and 400ms, and the time
        // `calcGeneratorDuration` finds it at rest over moves of 1, 6 and 256, in ms.
        let framer = [
            (Spring::GENTLE, [0.14863, 0.388401, 0.738145, 0.961668], [800, 450, 800]),
            (
                Spring::SMOOTH,
                [0.174355, 0.435053, 0.779118, 0.971706],
                [750, 400, 750],
            ),
            (
                Spring::SNAPPY,
                [0.382106, 0.724367, 0.953472, 0.998766],
                [450, 300, 500],
            ),
            (Spring::MORPH, [0.16542, 0.41789, 0.762116, 0.966547], [800, 400, 800]),
            (
                Spring::RESPONSIVE,
                [0.319824, 0.716658, 1.002953, 1.000892],
                [450, 250, 500],
            ),
            (Spring::SOFT, [0.139641, 0.380764, 0.753028, 0.97865], [650, 400, 650]),
            (
                Spring::SIDEBAR,
                [0.32054, 0.674522, 0.948831, 0.999387],
                [450, 300, 450],
            ),
            (Spring::SORT, [0.349579, 0.690365, 0.941537, 0.998109], [500, 300, 500]),
            (Spring::GLIDE, [0.402564, 0.737449, 0.954584, 0.998681], [450, 250, 500]),
            (Spring::SHEET, [0.270814, 0.598638, 0.905827, 0.996052], [550, 300, 550]),
            (
                Spring::PAGE_PREVIEW,
                [0.352285, 0.76247, 1.013977, 1.000027],
                [450, 250, 450],
            ),
            (
                Spring::PAGE_SHEET,
                [0.276458, 0.616236, 0.924657, 0.998608],
                [500, 300, 500],
            ),
            (Spring::BADGE, [0.428145, 0.783884, 0.977272, 1.], [400, 250, 400]),
        ];
        for (spring, along, rest) in framer {
            for (secs, want) in [0.05, 0.1, 0.2, 0.4].into_iter().zip(along) {
                // Where a run of it has it: at its target once framer-motion finds it at rest.
                let run = spring.run(1.);
                let at = run.at(secs / run.duration().as_secs_f32());
                assert!((at - want).abs() < 1e-5, "{spring:?} at {secs}s: {at} for {want}");
            }
            for (distance, millis) in [1., 6., 256.].into_iter().zip(rest) {
                assert_eq!(
                    spring.settle_time(distance),
                    Duration::from_millis(millis),
                    "{spring:?} over {distance}"
                );
            }
        }
    }

    #[test]
    fn a_duration_spring_moves_as_framer_motion_s_own_spring_does() {
        // framer-motion 14.12.0's own `spring({ keyframes: [0, 1], duration, bounce })`: its `calculatedDuration`, and
        // where it is at 50, 100, 200 and 300ms.
        let framer = [
            (
                DurationSpring::COMPOSER_HEIGHT,
                340,
                [0.393532, 0.754176, 0.97185, 0.997351],
            ),
            (
                DurationSpring::ATTACHMENTS,
                350,
                [0.379914, 0.73989, 0.967918, 0.996742],
            ),
            (DurationSpring::ATTACHMENT, 300, [0.436928, 0.820974, 0.996828, 1.]),
            (
                DurationSpring::SEND_BUTTON,
                350,
                [0.446868, 0.877899, 1.024519, 1.000879],
            ),
            (DurationSpring::SEND_ARROW, 350, [0.411023, 0.825724, 1.01509, 1.002966]),
            (
                DurationSpring::STOP_SQUARE,
                350,
                [0.490139, 0.935018, 1.027214, 0.998051],
            ),
        ];
        for (spring, millis, along) in framer {
            let run = spring.run();
            assert_eq!(run.duration(), Duration::from_millis(millis), "{spring:?}");
            for (secs, want) in [0.05, 0.1, 0.2, 0.3].into_iter().zip(along) {
                let at = run.at(secs / run.duration().as_secs_f32());
                assert!((at - want).abs() < 1e-5, "{spring:?} at {secs}s: {at} for {want}");
            }
        }
    }

    #[test]
    fn a_spring_run_ends_at_its_target() {
        let run = Spring::SIDEBAR.run(256.);
        assert_eq!(run.duration(), Spring::SIDEBAR.settle_time(256.));
        assert_eq!(run.animation().duration, run.duration());
        assert_eq!(run.at(0.), 0.);
        assert_eq!(run.at(1.), 1.);
        let halfway = run.duration().as_secs_f32() / 2.;
        assert_eq!(run.at(0.5), Spring::SIDEBAR.value(halfway));

        let bouncing = DurationSpring::SEND_BUTTON.run();
        assert!((0..100).any(|i| bouncing.at(i as f32 / 100.) > 1.));
        assert_eq!(bouncing.at(1.), 1.);
    }

    #[test]
    fn a_spring_set_off_moving_goes_on_as_fast_and_comes_round_to_its_target() {
        let springs = [
            Spring::RESPONSIVE,
            Spring::SNAPPY,
            THROW_BOUNCE,
            DurationSpring::COMPOSER_HEIGHT.spring(),
        ];
        for spring in springs {
            for (from, to, velocity) in [(-20., 12., 0.), (12., 0., -300.), (40., 40., 500.), (0.95, 1., 2.)] {
                let moved = spring.set_off(from, to, velocity);
                assert!((moved.value(0.) - from).abs() < 1e-5, "{moved:?}");
                assert!((moved.velocity(0.) - velocity).abs() < 1e-3, "{moved:?}");
                for until in [0.016, 0.1, 0.2] {
                    if until >= moved.duration().as_secs_f64() {
                        continue;
                    }
                    let (x, v) = integrated_from(spring, from.into(), to.into(), velocity.into(), until);
                    let (got_x, got_v) = (moved.value(until as f32), moved.velocity(until as f32));
                    assert!(
                        (f64::from(got_x) - x).abs() < 1e-3,
                        "{moved:?} at {until}s: {got_x} for {x}"
                    );
                    assert!(
                        (f64::from(got_v) - v).abs() < 1e-2,
                        "{moved:?} at {until}s: {got_v} for {v}"
                    );
                }
                let end = moved.duration().as_secs_f32();
                assert_eq!((moved.value(end), moved.velocity(end)), (to, 0.), "{moved:?}");
            }
        }
    }

    #[test]
    fn a_spring_set_off_from_rest_runs_as_its_run_over_the_distance() {
        let moved = Spring::SIDEBAR.set_off(0., 256., 0.);
        assert_eq!(moved.duration(), Spring::SIDEBAR.settle_time(256.));
        for secs in [0.05, 0.1, 0.2] {
            let want = 256. * Spring::SIDEBAR.value(secs);
            assert!(
                (moved.value(secs) - want).abs() < 1e-3,
                "{secs}s: {}",
                moved.value(secs)
            );
        }
        // From 1 down to 0.95 it is held to the finer measure of rest, as a move of under 5 is.
        assert_eq!(
            Spring::RESPONSIVE.set_off(1., 0.95, 0.).duration(),
            Spring::RESPONSIVE.settle_time(0.05)
        );
        assert_eq!(Spring::RESPONSIVE.set_off(3., 3., 0.).duration(), Duration::ZERO);
    }

    #[test]
    fn a_value_let_go_within_its_constraints_glides_on_or_stays() {
        let still = Throw::new(40., 0., 0., 100.);
        assert_eq!(
            (still.duration(), still.target(), still.value(0.3)),
            (Duration::ZERO, 40., 40.)
        );

        // Going 50 a second, it glides 40 further, slowing to a part of e of its speed each 750ms, until it has under
        // 1 to go.
        let glide = Throw::new(40., 50., 0., 100.);
        assert_eq!(glide.target(), 80.);
        assert!(
            (glide.duration().as_secs_f64() - 0.75 * 40_f64.ln()).abs() < 1e-6,
            "{glide:?}"
        );
        assert!((glide.velocity(0.) - 40. / 0.75).abs() < 1e-3, "{glide:?}");
        let e = std::f32::consts::E;
        assert!(
            (glide.value(0.75) - (40. + 40. * (1. - 1. / e))).abs() < 1e-3,
            "{glide:?}"
        );
        assert_eq!(glide.value(glide.duration().as_secs_f32()), 80.);
    }

    #[test]
    fn a_value_thrown_out_of_its_constraints_is_sprung_back_to_the_nearer_end() {
        // Dragged out past its start and let go still, it goes back to the start, without passing it.
        let back = Throw::new(-7., 0., 0., 100.);
        assert_eq!((back.target(), back.value(0.)), (0., -7.));
        assert!((0..100).all(|i| back.value(i as f32 / 100.) <= 0.), "{back:?}");
        assert_eq!(back.value(back.duration().as_secs_f32()), 0.);

        // Thrown hard to the right, it glides past the end as fast as it went, and is sprung back to it.
        let thrown = Throw::new(50., 500., 0., 100.);
        assert_eq!(thrown.target(), 100.);
        let (at, _) = thrown.bounce.expect("it passes the end");
        assert!((thrown.value(at) - 100.).abs() < 1e-3, "{thrown:?}");
        assert!(
            (thrown.velocity(at) - thrown.velocity(at - 1e-4)).abs() < 1.,
            "{thrown:?}"
        );
        let farthest = (0..300).map(|i| thrown.value(i as f32 / 100.)).fold(f32::MIN, f32::max);
        assert!(farthest > 100., "{farthest}");
        assert_eq!(thrown.value(thrown.duration().as_secs_f32()), 100.);

        // Gliding to under 1 past the end, it stops at the end when it stops.
        let just = Throw::new(99.5, 1.5, 0., 100.);
        assert!(just.bounce.is_none());
        assert_eq!(just.target(), 100.);
    }

    #[test]
    fn a_moving_value_taken_over_goes_on_from_where_it_is_as_fast() {
        let start = Instant::now();
        let mut y = MotionValue::new(-20., start);
        assert!(!y.is_moving(start));
        y.spring_to(Spring::RESPONSIVE, 0., start);
        let mid = start + Duration::from_millis(80);
        assert!(y.is_moving(mid));
        let (at, speed) = (y.at(mid), y.velocity(mid));
        y.spring_to(Spring::RESPONSIVE, 12., mid);
        assert_eq!(y.at(mid), at);
        assert!(
            (y.velocity(mid) - speed).abs() < 1e-2,
            "{} for {speed}",
            y.velocity(mid)
        );
        assert_eq!(y.target(), 12.);

        // Sent where it goes already, it goes on as it went.
        let going = y;
        y.spring_to(Spring::RESPONSIVE, 12., mid + Duration::from_millis(10));
        assert_eq!(y, going);

        let end = mid + Duration::from_secs(2);
        assert!(!y.is_moving(end));
        assert_eq!(y.at(end), 12.);

        // Thrown still within its constraints, it stays.
        y.throw(0., 0., 100., end);
        assert!(!y.is_moving(end));
        y.set(5., end);
        assert_eq!(y.at(end + Duration::from_secs(1)), 5.);
    }

    /// How far the spring has left to go at its duration, if framer-motion found its physics right.
    fn left_at_end(spring: DurationSpring) -> f64 {
        1. - spring.spring().motion(spring.duration().as_secs_f64()).0
    }

    #[test]
    fn a_duration_spring_has_almost_arrived_at_its_duration() {
        // Without bounce it is critically damped and comes to 0.001 short of its target.
        for spring in [DurationSpring::COMPOSER_HEIGHT, DurationSpring::ATTACHMENTS] {
            assert_eq!(spring.spring().damping_ratio(), 1.);
            assert!((left_at_end(spring) - DURATION_SPRING_LEFT).abs() < 1e-9, "{spring:?}");
        }
        // With bounce its damping ratio is 1 − bounce, and by then its swings have died down to framer-motion's
        // measure of them: ζ/√(1 − ζ²)·e^(−ζ·ω·t) = 0.001.
        for spring in [
            DurationSpring::ATTACHMENT,
            DurationSpring::SEND_BUTTON,
            DurationSpring::SEND_ARROW,
            DurationSpring::STOP_SQUARE,
        ] {
            let physics = spring.spring();
            assert!(
                (physics.damping_ratio() - (1. - spring.bounce)).abs() < 1e-12,
                "{spring:?}"
            );
            assert_eq!(physics.mass, 1.);
            let ratio = physics.damping_ratio();
            let swing = ratio / (1. - ratio * ratio).sqrt() * (-ratio * physics.stiffness.sqrt() * spring.secs).exp();
            assert!((swing - DURATION_SPRING_LEFT).abs() < 1e-9, "{spring:?}: {swing}");
        }
        // A negative bounce is overdamped, and has as far left to go then as no bounce has.
        let slow = DurationSpring::new(0.3, -0.5);
        assert!((slow.spring().damping_ratio() - 2.).abs() < 1e-12);
        assert!((left_at_end(slow) - left_at_end(DurationSpring::new(0.3, 0.))).abs() < 1e-9);
    }

    #[test]
    fn a_duration_spring_runs_for_its_duration_within_framer_motions_limits() {
        assert_eq!(
            DurationSpring::COMPOSER_HEIGHT.run().duration(),
            Duration::from_millis(340)
        );
        assert_eq!(DurationSpring::new(0., 0.).duration(), Duration::from_millis(10));
        assert_eq!(DurationSpring::new(12., 0.).duration(), Duration::from_secs(10));
    }

    #[test]
    fn spin_ping_and_pulse_repeat_over_their_rounds() {
        for (animation, secs) in [(spin(), 1), (ping(), 1), (pulse(), 2)] {
            assert!(!animation.oneshot);
            assert_eq!(animation.duration, Duration::from_secs(secs));
            assert_eq!((animation.easing)(0.4), 0.4);
        }
    }

    #[test]
    fn a_ping_grows_and_fades_over_three_quarters_and_stays_so() {
        assert_eq!(Ping::at(0.), Ping { scale: 1., opacity: 1. });
        let halfway = Ping::at(0.375);
        assert_eq!(halfway.scale, 1. + PING_EASE.at(0.5));
        assert_eq!(halfway.opacity, 1. - PING_EASE.at(0.5));
        for delta in [0.75, 0.8, 0.99, 1.] {
            assert_eq!(Ping::at(delta), Ping { scale: 2., opacity: 0. }, "{delta}");
        }
    }

    #[test]
    fn a_pulse_dims_to_half_at_the_middle_and_back() {
        assert_eq!(pulse_opacity(0.), 1.);
        assert_eq!(pulse_opacity(0.5), 0.5);
        assert_eq!(pulse_opacity(1.), 1.);
        for delta in [0.1, 0.25, 0.4] {
            assert!(
                (pulse_opacity(delta) - pulse_opacity(1. - delta)).abs() < 1e-6,
                "{delta}"
            );
            assert!((0.5..1.).contains(&pulse_opacity(delta)), "{delta}");
        }
        assert!(pulse_opacity(0.1) > pulse_opacity(0.2));
    }

    #[test]
    fn a_bell_shakes_once_over_half_a_second() {
        let animation = bell_shake();
        assert!(animation.oneshot);
        assert_eq!(animation.duration, Duration::from_millis(500));
        assert_eq!((animation.easing)(0.4), 0.4, "the angles take their own curve");
    }

    #[test]
    fn a_bell_turns_to_each_angle_of_gasho_web_s_shake_in_turn_by_ease_in_out() {
        // Each angle at its sixth of the half second.
        for (i, angle) in [0., -12., 10., -8., 6., -2., 0.].into_iter().enumerate() {
            let delta = i as f32 / 6.;
            assert!(
                (bell_angle(delta) - angle).abs() < 1e-4,
                "at {delta}: {}",
                bell_angle(delta)
            );
        }
        // Between two, by easeInOut: halfway at the middle of the sixth, a quarter of the way at its quarter.
        assert!((bell_angle(1. / 12.) + 6.).abs() < 1e-4, "{}", bell_angle(1. / 12.));
        let quarter = ease::FRAMER_EASE_IN_OUT.at(0.25);
        assert!(quarter < 0.25, "easeInOut sets off slowly: {quarter}");
        let at = 1. / 6. + 0.25 / 6.;
        assert!(
            (bell_angle(at) - (-12. + 22. * quarter)).abs() < 1e-3,
            "{}",
            bell_angle(at)
        );
        assert_eq!(bell_angle(1.), 0., "still once it has shaken");
    }
}
