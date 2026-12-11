//! gasho-web's motion, for the screens to move as its screens do: the curves of its CSS (Tailwind's `transition` and
//! `animate-*`, tw-animate-css's `animate-in`) and of framer-motion (its eases and springs, `lib/motion-tokens.ts`, and
//! those its components set for themselves), worked out as a browser and framer-motion 14.12 work them out.
//!
//! A curve stays within 0..=1, so it goes to gpui as the easing of an [`Animation`]. A spring can pass its target,
//! which gpui's easing must not, so a spring's animation runs linearly and its animator asks the spring where it is
//! ([`SpringRun::at`]).

use std::time::Duration;

use gpui::Animation;

/// A CSS `cubic-bezier(x1, y1, x2, y2)` timing function: from (0, 0) to (1, 1), pulled towards the two points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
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

    /// The spring run over `distance` as framer-motion runs it.
    pub fn run(self, distance: f32) -> SpringRun {
        SpringRun {
            spring: self,
            duration: self.settle_time(distance),
        }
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
        let Spring {
            stiffness,
            damping,
            mass,
        } = spring;
        let force = |x: f64, v: f64| (-stiffness * (x - 1.) - damping * v) / mass;
        let step = 1e-4;
        let (mut x, mut v) = (0., 0.);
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
}
