// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's terminal's scrollbar: xterm.js 6's (`browser/Viewport.ts`), which is VS Code's
//! (`vs/base/browser/ui/scrollbar`, `SmoothScrollableElement` with `ScrollbarVisibility.Auto`), over the 14px FitAddon
//! leaves right of the columns. [`super::scrollbar`] draws Chromium's scrollbars, which this one is like in being
//! dragged alone: it is wider and square, in the terminal's foreground, shown only while the terminal is used, and a
//! press on its track jumps instead of paging.
//!
//! It is as high as the rows, its thumb no shorter than 20px. It shows while the pointer is over the rows, while it is
//! held, and for half a second after the lines scroll or grow, as long as there are lines above the screen; it comes in
//! over 100ms and goes over 800ms, linearly (`xterm.css`), and takes no press while going or gone. gasho-web does not
//! stop these transitions where the OS asks for less motion, and nor does this.

use std::time::Duration;
use std::time::Instant;

use gasho_gpui::motion::{CubicBezier, Tween};
use gpui::{Bounds, Pixels, Point, point, px, size};

use super::anim::Course;

/// `ViewportConstants.DEFAULT_SCROLL_BAR_WIDTH`: the bar's width, and the room FitAddon leaves for it.
pub(super) const WIDTH: f32 = 14.;
/// `MINIMUM_SLIDER_SIZE`.
const MIN_THUMB: f32 = 20.;
/// `HIDE_TIMEOUT`: how long it stays after the lines scroll, unless the pointer is over them.
pub(super) const HIDE_AFTER: Duration = Duration::from_millis(500);
const LINEAR: CubicBezier = CubicBezier::new(0., 0., 1., 1.);
/// `.visible { transition: opacity 100ms linear }`.
const COME: Tween = Tween::new(100, LINEAR);
/// `.invisible.fade { transition: opacity 800ms linear }`.
const GO: Tween = Tween::new(800, LINEAR);
/// On Windows, a thumb dragged this far to the side goes back to where it was held (`POINTER_DRAG_RESET_DISTANCE`).
const DRAG_RESET: f32 = 140.;
/// The thumb's alpha in the terminal's foreground (xterm's `ThemeService`, `color.opacity(foreground, 0.2)` and its
/// like, which round to a byte): at rest (`scrollbarSliderBackground`)…
pub(super) const REST: u8 = 0x33;
/// …under the pointer (`scrollbarSliderHoverBackground`)…
pub(super) const HOVER: u8 = 0x66;
/// …and held (`scrollbarSliderActiveBackground`).
pub(super) const HELD: u8 = 0x80;

/// The lines a terminal scrolls through, as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lines {
    /// Those above the screen (the scrollback).
    pub(super) kept: usize,
    /// Those of them above the first row shown (xterm's `ydisp`).
    pub(super) above: usize,
    pub(super) rows: u16,
    /// A row's height.
    pub(super) height: f32,
}

impl Lines {
    /// The rows' height (the scrollable's `height`).
    fn visible(self) -> f32 {
        f32::from(self.rows) * self.height
    }

    /// All the lines' height (`scrollHeight`).
    fn all(self) -> f32 {
        (self.kept + usize::from(self.rows)) as f32 * self.height
    }

    /// How far down they scroll.
    fn max(self) -> f32 {
        self.all() - self.visible()
    }

    /// Where the rows are drawn from `origin`, `width` wide: the pointer over them shows the bar.
    pub(super) fn area(self, origin: Point<Pixels>, width: Pixels) -> Bounds<Pixels> {
        Bounds::new(origin, size(width, px(self.visible())))
    }

    /// The bar's track, on the right of the rows drawn in `bounds` (`getRectangleLargeSize`).
    pub(super) fn track(self, bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        Bounds::new(
            point(bounds.right() - px(WIDTH), bounds.top()),
            size(px(WIDTH), px(js_round(self.visible()))),
        )
    }
}

/// The thumb along the track, from its top, as VS Code's `ScrollbarState` lays it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Thumb {
    pub(super) start: f32,
    pub(super) length: f32,
    /// How far the thumb moves for each px the lines scroll (`computedSliderRatio`).
    ratio: f32,
}

impl Thumb {
    /// The thumb over `lines` scrolled `top` px down: as much of the track as shows of them, in whole px, no shorter
    /// than [`MIN_THUMB`]; none while they all show.
    fn of(lines: Lines, top: f32) -> Option<Thumb> {
        let (visible, all) = (lines.visible(), lines.all());
        if all <= visible {
            return None;
        }
        let length = js_round(MIN_THUMB.max((visible * visible / all).floor()));
        let ratio = (visible - length) / (all - visible);
        Some(Thumb {
            start: js_round(top * ratio),
            length,
            ratio,
        })
    }

    /// Its place on the track `track`.
    pub(super) fn bounds(self, track: Bounds<Pixels>) -> Bounds<Pixels> {
        Bounds::new(
            point(track.left(), track.top() + px(self.start)),
            size(track.size.width, px(self.length)),
        )
    }

    fn holds(self, along: f32) -> bool {
        (self.start..self.start + self.length).contains(&along)
    }
}

/// The thumb, held by the pointer (`_sliderPointerDown`).
#[derive(Clone, Copy, Debug)]
struct Grab {
    /// Where the pointer pressed.
    from: Point<Pixels>,
    /// The thumb as it was then.
    thumb: Thumb,
    /// How far down the lines were then.
    top: f32,
}

/// What a press on the bar did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pressed {
    /// The row it scrolled the lines to (`ydisp`).
    pub(super) to: Option<usize>,
    /// The bar took it: the left button holds the thumb, which goes nowhere else (`preventDefault`).
    pub(super) held: bool,
}

/// How the bar is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub(super) thumb: Thumb,
    /// The thumb's alpha in the terminal's foreground: [`REST`], [`HOVER`] or [`HELD`].
    pub(super) alpha: u8,
    /// How much of it shows, coming in or going.
    pub(super) opacity: f32,
    /// Whether it is still coming in or going: drawn again on the next frame.
    pub(super) moving: bool,
}

/// A terminal's scrollbar, from one drawing to the next.
#[derive(Clone, Copy, Debug)]
pub(super) struct Scrollbar {
    /// Where the bar scrolled the lines to last (xterm's `scrollTop`, which it puts between rows), with the row that
    /// then shows at the top: kept while that row does.
    top: Option<(f32, usize)>,
    /// The lines as drawn last.
    seen: Option<Lines>,
    grab: Option<Grab>,
    /// The pointer is over the rows (`_mouseIsOver`)…
    over: bool,
    /// …and over the thumb.
    on_thumb: bool,
    /// It is to show once there are lines above the screen (`_shouldBeVisible`).
    asked: bool,
    /// It shows, or comes in, and takes presses (`_isVisible`, `.visible`).
    visible: bool,
    opacity: Course,
}

impl Default for Scrollbar {
    fn default() -> Self {
        Self {
            top: None,
            seen: None,
            grab: None,
            over: false,
            on_thumb: false,
            asked: false,
            visible: false,
            opacity: Course::at(0.),
        }
    }
}

impl Scrollbar {
    /// The lines as drawn last.
    pub(super) fn seen(&self) -> Option<Lines> {
        self.seen
    }

    /// It shows, or comes in: it takes presses, under an arrow.
    pub(super) fn shows(&self) -> bool {
        self.visible
    }

    /// Its thumb is held.
    pub(super) fn held(&self) -> bool {
        self.grab.is_some()
    }

    /// Whether the pointer is over the rows, and over the thumb, as it was told last ([`Self::point`]).
    pub(super) fn pointed(&self) -> (bool, bool) {
        (self.over, self.on_thumb)
    }

    /// The lines drawn now scrolled or changed since drawn last (`_onDidScroll`): it shows. Whether to hide it
    /// [`HIDE_AFTER`] from now (`_scheduleHide`).
    pub(super) fn scrolled(&mut self, lines: Lines, now: Instant) -> bool {
        self.seen = Some(lines);
        self.reveal(now)
    }

    /// The pointer moved: whether it is over the rows, and over the thumb as drawn. Whether that changed.
    pub(super) fn point(&mut self, over: bool, on_thumb: bool, now: Instant) -> bool {
        let changed = (over, on_thumb) != (self.over, self.on_thumb);
        self.on_thumb = on_thumb;
        if over != self.over {
            self.over = over;
            if over {
                self.reveal(now);
            } else {
                self.hide(now);
            }
        }
        changed
    }

    /// Whether `along` the track is on the thumb, over `lines`.
    pub(super) fn on_thumb(&self, lines: Lines, along: f32) -> bool {
        Thumb::of(lines, self.top(lines)).is_some_and(|thumb| thumb.holds(along))
    }

    /// The pointer pressed `along` the track, at `pointer`, over `lines`: on the thumb, the left button holds it; off
    /// it, the thumb's middle comes there (`getDesiredScrollPositionFromOffset`), and the left button holds it there.
    /// It takes no press while going or gone (`.invisible { pointer-events: none }`).
    pub(super) fn press(&mut self, lines: Lines, along: f32, pointer: Point<Pixels>, left: bool) -> Pressed {
        let Some(thumb) = Thumb::of(lines, self.top(lines)).filter(|_| self.visible) else {
            return Pressed::default();
        };
        let (mut top, mut to) = (self.top(lines), None);
        if !thumb.holds(along) {
            let (jumped, above) = self.scroll_to(lines, (along - thumb.length / 2.) / thumb.ratio);
            (top, to) = (jumped, Some(above));
        }
        if left {
            self.grab = Thumb::of(lines, top).map(|thumb| Grab {
                from: pointer,
                thumb,
                top,
            });
        }
        Pressed { to, held: left }
    }

    /// The pointer held the thumb to `pointer`: the row it scrolled the lines to.
    pub(super) fn drag(&mut self, lines: Lines, pointer: Point<Pixels>) -> Option<usize> {
        let grab = self.grab?;
        let top = if cfg!(windows) && f32::from(pointer.x - grab.from.x).abs() > DRAG_RESET {
            grab.top
        } else {
            (grab.thumb.start + f32::from(pointer.y - grab.from.y)) / grab.thumb.ratio
        };
        Some(self.scroll_to(lines, top).1)
    }

    /// The thumb let go of (`_onDragEnd`): it goes unless the pointer is over the rows. Whether it was held.
    pub(super) fn release(&mut self, now: Instant) -> bool {
        let held = self.grab.take().is_some();
        if held {
            self.hide(now);
        }
        held
    }

    /// It goes, unless the pointer is over the rows or holds it (`_hide`).
    pub(super) fn hide(&mut self, now: Instant) {
        if !self.over && self.grab.is_none() {
            self.asked = false;
            self.show(now);
        }
    }

    /// How it is drawn over `lines` at `now`: not while there is nothing above the screen, nor once gone.
    pub(super) fn look(&self, lines: Lines, now: Instant) -> Option<Look> {
        let thumb = Thumb::of(lines, self.top(lines))?;
        let (opacity, moving) = (self.opacity.value(now), self.opacity.moving(now));
        if opacity <= 0. && !moving {
            return None;
        }
        let alpha = if self.grab.is_some() {
            HELD
        } else if self.visible && self.on_thumb {
            HOVER
        } else {
            REST
        };
        Some(Look {
            thumb,
            alpha,
            opacity,
            moving,
        })
    }

    /// `_reveal`: whether to hide it a while from now.
    fn reveal(&mut self, now: Instant) -> bool {
        self.asked = true;
        self.show(now);
        !self.over && self.grab.is_none()
    }

    /// It comes in as it is asked to and needed, goes as it is not asked to, and is gone at once as it is not needed
    /// (`ensureVisibility`).
    fn show(&mut self, now: Instant) {
        let needed = self.seen.is_some_and(|lines| Thumb::of(lines, 0.).is_some());
        if !needed {
            if self.visible {
                self.visible = false;
                self.opacity = Course::at(0.);
            }
        } else if self.asked != self.visible {
            self.visible = self.asked;
            let (to, tween) = if self.asked { (1., COME) } else { (0., GO) };
            self.opacity.set(to, tween, now);
        }
    }

    /// How far down `lines` are, in px (`scrollTop`).
    fn top(&self, lines: Lines) -> f32 {
        match self.top {
            Some((top, above)) if above == lines.above => top.min(lines.max()),
            _ => lines.above as f32 * lines.height,
        }
    }

    /// Scrolls `lines` to `top` px down, in whole px and as far as they go (`setScrollPositionNow`): where to, and the
    /// row that then shows at the top (Viewport's `_handleScroll`).
    fn scroll_to(&mut self, lines: Lines, top: f32) -> (f32, usize) {
        let top = js_round(top).clamp(0., lines.max());
        let above = (js_round(top / lines.height) as usize).min(lines.kept);
        self.top = Some((top, above));
        (top, above)
    }
}

/// JavaScript's `Math.round`, which rounds a half up.
fn js_round(x: f32) -> f32 {
    (x + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui::{Bounds, point, px, size};

    use super::{HELD, HOVER, Lines, Pressed, REST, Scrollbar, Thumb, js_round};

    /// 100 lines above 24 rows 15px high, scrolled to the newest.
    const LINES: Lines = Lines {
        kept: 100,
        above: 100,
        rows: 24,
        height: 15.,
    };

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    /// A bar over [`LINES`], coming in since `now`.
    fn shown(now: Instant) -> Scrollbar {
        let mut bar = Scrollbar::default();
        bar.scrolled(LINES, now);
        bar
    }

    fn opacity(bar: &Scrollbar, at: Instant) -> Option<f32> {
        bar.look(LINES, at).map(|look| (look.opacity * 1000.).round() / 1000.)
    }

    // VS Code's `ScrollbarState`: as much of the 360px track as shows of the 1860px of lines, rounded down, and moved
    // as far along the rest as they are scrolled, rounded half up; 20px at least.
    #[test]
    fn the_thumb_is_as_long_and_as_far_down_as_vs_code_lays_it_out() {
        let at = |lines: Lines| {
            let thumb = Thumb::of(lines, lines.above as f32 * lines.height).unwrap();
            (thumb.start, thumb.length)
        };
        assert_eq!(at(LINES), (291., 69.), "at the bottom of the track");
        assert_eq!(at(Lines { above: 0, ..LINES }), (0., 69.));
        assert_eq!(at(Lines { above: 50, ..LINES }), (146., 69.), "145.5 rounded up");
        assert_eq!(
            at(Lines {
                kept: 5000,
                above: 0,
                ..LINES
            }),
            (0., 20.)
        );
        assert_eq!(
            Thumb::of(
                Lines {
                    kept: 0,
                    above: 0,
                    ..LINES
                },
                0.
            ),
            None
        );
        let track = LINES.track(Bounds::new(point(px(10.), px(20.)), size(px(500.), px(400.))));
        assert_eq!(track, Bounds::new(point(px(496.), px(20.)), size(px(14.), px(360.))));
    }

    // A press off the thumb brings its middle there, the lines to the row nearest, and holds it there; a drag moves the
    // thumb with the pointer, between rows too, and the lines to the row nearest.
    #[test]
    fn a_press_on_the_track_jumps_there_and_a_drag_moves_the_thumb_with_the_pointer() {
        let now = Instant::now();
        let mut bar = shown(now);
        bar.point(true, false, now);
        // (200 - 34.5) / (291 / 1500) = 853.09: 853px down, row 57 (56.87) at the top.
        assert_eq!(
            bar.press(LINES, 200., point(px(0.), px(200.)), true),
            Pressed {
                to: Some(57),
                held: true
            }
        );
        let lines = Lines { above: 57, ..LINES };
        assert_eq!(bar.look(lines, now).unwrap().thumb.start, 165.);
        // (165 - 35) / (291 / 1500) = 670.1: 670px down, row 45 (44.67) at the top.
        assert_eq!(bar.drag(lines, point(px(0.), px(165.))), Some(45));
        let lines = Lines { above: 45, ..LINES };
        assert_eq!(
            bar.look(lines, now).unwrap().thumb.start,
            130.,
            "where the pointer put it, and not at row 45 (131)"
        );
        assert_eq!(bar.drag(lines, point(px(0.), px(-500.))), Some(0));
        assert_eq!(bar.drag(lines, point(px(0.), px(900.))), Some(100));
        assert!(bar.release(now));

        let pressed = bar.press(LINES, 300., point(px(0.), px(300.)), true);
        assert_eq!(
            pressed,
            Pressed { to: None, held: true },
            "a press on the thumb holds it where it is"
        );
        bar.release(now);
        assert_eq!(
            bar.press(LINES, 0., point(px(0.), px(0.)), false),
            Pressed {
                to: Some(0),
                held: false
            },
            "another button jumps alone"
        );
        assert_eq!(bar.drag(LINES, point(px(0.), px(100.))), None);
        assert_eq!(
            bar.look(Lines { above: 30, ..LINES }, now).unwrap().thumb.start,
            js_round(30. * 15. * 291. / 1500.),
            "the lines scrolled otherwise, it is at their row"
        );
    }

    // It comes in over 100ms as the lines scroll, and goes over 800ms, taking no press as it goes; coming back as it
    // goes, it comes from where it is, as fast as it comes.
    #[test]
    fn it_comes_in_as_the_lines_scroll_and_goes_slowly() {
        let now = Instant::now();
        let mut bar = Scrollbar::default();
        bar.scrolled(
            Lines {
                kept: 0,
                above: 0,
                ..LINES
            },
            now,
        );
        assert_eq!(opacity(&bar, now), None, "nothing above the screen");
        assert!(bar.scrolled(LINES, now), "to go after a while");
        assert_eq!(opacity(&bar, now), Some(0.));
        assert_eq!(opacity(&bar, now + ms(50)), Some(0.5));
        assert_eq!(opacity(&bar, now + ms(100)), Some(1.));
        assert!(!bar.look(LINES, now + ms(100)).unwrap().moving);

        bar.hide(now + ms(500));
        assert_eq!(opacity(&bar, now + ms(900)), Some(0.5));
        assert_eq!(bar.press(LINES, 0., point(px(0.), px(0.)), true), Pressed::default());
        assert_eq!(opacity(&bar, now + ms(1300)), None, "gone");

        bar.scrolled(LINES, now + ms(900));
        assert_eq!(opacity(&bar, now + ms(925)), Some(0.75), "from half, a hundredth a ms");
        assert_eq!(opacity(&bar, now + ms(950)), Some(1.));
    }

    // It stays while the pointer is over the rows and while the thumb is held, lit under the pointer and more while
    // held; it is gone at once once nothing is above the screen.
    #[test]
    fn it_stays_while_the_pointer_is_over_the_rows_or_holds_it() {
        let now = Instant::now();
        let later = now + ms(2000);
        let mut bar = shown(now);
        assert!(bar.point(true, false, now));
        assert!(
            !bar.scrolled(LINES, now),
            "not to go while the pointer is over the rows"
        );
        bar.hide(now);
        let alpha = |bar: &Scrollbar| bar.look(LINES, later).map(|look| look.alpha);
        assert_eq!(alpha(&bar), Some(REST));
        assert!(bar.point(true, true, now));
        assert_eq!(alpha(&bar), Some(HOVER));
        bar.press(LINES, 300., point(px(0.), px(300.)), true);
        assert_eq!(alpha(&bar), Some(HELD));
        bar.point(false, false, now);
        assert_eq!(alpha(&bar), Some(HELD), "held off the rows");
        assert!(bar.release(now + ms(1000)));
        assert_eq!(alpha(&bar), None, "let go of off the rows, it goes");

        bar.point(true, false, later);
        assert_eq!(opacity(&bar, later + ms(100)), Some(1.));
        bar.scrolled(
            Lines {
                kept: 0,
                above: 0,
                ..LINES
            },
            later + ms(100),
        );
        assert_eq!(opacity(&bar, later + ms(100)), None, "gone at once");
    }
}
