//! gasho-web's motion, for the screens to move as its screens do: the curves of its CSS (Tailwind's `transition` and
//! `animate-*`, tw-animate-css's `animate-in`) and of framer-motion (its eases and springs, `lib/motion-tokens.ts`, and
//! those its components set for themselves), worked out as a browser and framer-motion 14.12 work them out.
//!
//! A curve stays within 0..=1, so it goes to gpui as the easing of an [`Animation`].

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
