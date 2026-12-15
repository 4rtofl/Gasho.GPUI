// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How gasho-web's sidebar moves (`sidebar.tsx`), worked out from the time of each frame: its width and its drawer by
//! its spring, its labels fading as it folds and unfolds, and its marks gliding from row to row: the highlight under
//! the hovered row of each part, and the ground of the picked row (`layoutId`). A value sent elsewhere on its way sets
//! off again from where it is then, as framer-motion's does. A frame is asked for only while something moves.

use crate::ui::theme::rgb;
use std::cell::RefCell;
use std::collections::HashMap;
use std::mem;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::motion::{Spring, SpringMove, Tween, ease};
use gpui::{Bounds, ElementId, IntoElement, Pixels, Point, Styled, canvas, fill, point, px, size};

use super::super::theme::{RADIUS_LG, SECONDARY};
use super::ROW_HOVER;

/// The sidebar's spring (`spring`, `sidebar.tsx`): its width, its drawer, and its marks.
const SPRING: Spring = Spring::SIDEBAR;
/// The labels fading as the sidebar folds and unfolds, and the highlight as the mouse comes and goes:
/// `{ duration: 0.15 }`, which framer-motion runs by easeOut for an opacity.
const FADE: Tween = Tween::new(150, ease::FRAMER_EASE_OUT);
/// The drawer's ground, which gasho-web gives no transition: framer-motion's own for an opacity.
const BACKDROP: Tween = Tween::FRAMER_DEFAULT;
/// A badge coming (`initial={{ opacity: 0 }}`, no transition): framer-motion's own for an opacity.
pub(in crate::ui) const BADGE: Tween = Tween::FRAMER_DEFAULT;
/// framer-motion moves a shared layout (`layoutId`) as a value from 0 to 1000, so that its spring comes to rest as
/// over 1000 pixels however far the box goes (`animationTarget`, motion-dom's `create-projection-node`).
const LAYOUT_DISTANCE: f32 = 1000.;
/// The highlight is as wide as its part, but for this much at each side (`inset-x-2`).
const HIGHLIGHT_INSET: f32 = 8.;

/// A value moving to where it was last sent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::ui) struct Glide {
    to: f32,
    leg: Option<Leg>,
}

/// A glide's way to its target: set off from `from` at `since`, taken by `curve`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    from: f32,
    since: Instant,
    curve: Curve,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Curve {
    /// The spring, moving `units` of the moved value's own for each of the glide's (1 for pixels, the drawer's width
    /// for the part of it in): the move is in the moved value's own units, for framer-motion's measure of rest.
    Spring {
        run: SpringMove,
        units: f32,
    },
    Tween(Tween),
}

impl Curve {
    fn duration(self) -> Duration {
        match self {
            Self::Spring { run, .. } => run.duration(),
            Self::Tween(tween) => tween.duration,
        }
    }
}

impl Glide {
    /// At rest at `value`.
    pub(in crate::ui) const fn at(value: f32) -> Self {
        Self { to: value, leg: None }
    }

    /// Where it is at `now`.
    pub(in crate::ui) fn value(&self, now: Instant) -> f32 {
        let Some(leg) = self.leg else {
            return self.to;
        };
        let duration = leg.curve.duration();
        let gone = now.saturating_duration_since(leg.since);
        if gone >= duration {
            return self.to;
        }
        match leg.curve {
            Curve::Spring { run, units } => run.value(gone.as_secs_f32()) / units,
            Curve::Tween(tween) => {
                leg.from + (self.to - leg.from) * tween.ease.at(gone.as_secs_f32() / duration.as_secs_f32())
            }
        }
    }

    /// How fast it goes at `now`, in its own units a second, by its spring: framer-motion hands it on to the next move.
    /// 0 by a tween or at rest.
    fn velocity(&self, now: Instant) -> f32 {
        match self.leg {
            Some(Leg {
                since,
                curve: Curve::Spring { run, units },
                ..
            }) => run.velocity(now.saturating_duration_since(since).as_secs_f32()) / units,
            _ => 0.,
        }
    }

    /// Whether it is still on its way at `now`.
    pub(in crate::ui) fn moving(&self, now: Instant) -> bool {
        self.leg
            .is_some_and(|leg| now.saturating_duration_since(leg.since) < leg.curve.duration())
    }

    /// Sends it to `to` by the sidebar's spring, which comes to rest as over `units` of the moved value's own for each
    /// of this one's (1 for pixels, the drawer's width for the part of it in). It sets off as fast as it went, as
    /// framer-motion's does.
    pub(in crate::ui) fn spring(&mut self, to: f32, units: f32, now: Instant) {
        if to != self.to {
            let from = self.value(now);
            let run = SPRING.set_off(from * units, to * units, self.velocity(now) * units);
            self.set_off(to, from, Curve::Spring { run, units }, now);
        }
    }

    /// Sends it to `to` by `tween`, which takes its whole time from wherever it is.
    pub(in crate::ui) fn tween(&mut self, to: f32, tween: Tween, now: Instant) {
        if to != self.to {
            let from = self.value(now);
            self.set_off(to, from, Curve::Tween(tween), now);
        }
    }

    /// Puts it at `to` at once.
    pub(in crate::ui) fn jump(&mut self, to: f32) {
        *self = Self::at(to);
    }

    fn set_off(&mut self, to: f32, from: f32, curve: Curve, now: Instant) {
        self.to = to;
        self.leg = Some(Leg {
            from,
            since: now,
            curve,
        });
    }
}

/// How the sidebar is drawn, for its moves to come to: the moves follow it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::ui) struct Rest {
    /// The width beside the page: [`super::COLLAPSED`] folded.
    pub width: f32,
    /// Folded to its icons: the labels are faded out.
    pub folded: bool,
    /// Its edge is dragged: the width follows at once (`{ duration: 0 }`).
    pub dragged: bool,
    /// Over a narrow page, the drawer's width and whether it is open; none beside the page.
    pub drawer: Option<(f32, bool)>,
}

impl Rest {
    fn labels(self) -> f32 {
        if self.folded { 0. } else { 1. }
    }
}

/// Which sidebar is drawn. Each of gasho-web's is a component of its own, which starts with no marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Drawn {
    Beside,
    Drawer,
    Settings,
}

/// Each part of the sidebar's list has a highlight of its own: the part that stays, and the one under it that scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Part {
    Fixed,
    List,
}

impl Part {
    fn index(self) -> usize {
        self as usize
    }
}

/// Where the rows and the parts of the sidebar were laid out, in the window.
#[derive(Debug, Default)]
struct Laid {
    rows: HashMap<ElementId, (Part, Bounds<Pixels>)>,
    /// Where each part's content starts, scrolled with it.
    parts: [Option<Point<Pixels>>; 2],
}

impl Laid {
    fn clear(&mut self) {
        self.rows.clear();
        self.parts = [None; 2];
    }

    /// The part `row` was laid out in, and where in its content.
    fn row(&self, row: &ElementId) -> Option<(Part, Bounds<Pixels>)> {
        let (part, bounds) = self.rows.get(row)?;
        let start = self.parts[part.index()]?;
        Some((*part, Bounds::new(bounds.origin - start, bounds.size)))
    }

    /// `bounds`, laid out in the content of `from`, in that of `to`.
    fn moved(&self, bounds: Bounds<Pixels>, from: Part, to: Part) -> Option<Bounds<Pixels>> {
        let (from, to) = (self.parts[from.index()]?, self.parts[to.index()]?);
        Some(Bounds::new(bounds.origin + from - to, bounds.size))
    }
}

/// The highlight of a part, under the row the mouse came over last, in the part's content.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Highlight {
    y: Glide,
    height: Glide,
    opacity: Glide,
}

impl Highlight {
    /// At `bounds`, shown: as gasho-web's comes the first time (`initial={false}`).
    fn at(bounds: Bounds<Pixels>) -> Self {
        Self {
            y: Glide::at(f32::from(bounds.top())),
            height: Glide::at(f32::from(bounds.size.height)),
            opacity: Glide::at(1.),
        }
    }

    fn moving(&self, now: Instant) -> bool {
        self.y.moving(now) || self.height.moving(now) || self.opacity.moving(now)
    }
}

/// The picked row's ground, gliding to it from where the ground was, in the content of the row's part.
#[derive(Clone, Debug, PartialEq)]
struct Ground {
    row: ElementId,
    part: Part,
    from: Bounds<Pixels>,
    along: Glide,
}

/// The sidebar's marks, and where its rows were laid out for the marks to go to them.
#[derive(Debug, Default)]
struct Marks {
    /// As laid out in the last frame.
    laid: Laid,
    /// As laid out in this one, written as the rows and the parts are prepainted.
    laying: Laid,
    /// The sidebar drawn in the last frame, and in this one.
    drawn: Option<Drawn>,
    drawing: Option<Drawn>,
    /// The row the mouse came over last, while it is over the list.
    hovered: Option<ElementId>,
    highlights: [Option<Highlight>; 2],
    /// The row picked in the last frame, and in this one.
    picked: Option<ElementId>,
    picking: Option<ElementId>,
    ground: Option<Ground>,
}

impl Marks {
    /// Starts the frame drawn at `now`.
    fn next_frame(&mut self, now: Instant) {
        mem::swap(&mut self.laid, &mut self.laying);
        self.laying.clear();
        self.drawn = self.drawing.take();
        self.picked = self.picking.take();
        self.follow_hover(now);
    }

    /// Sends the highlights to the hovered row: its part's glides there and shows, the other's fades where it is.
    fn follow_hover(&mut self, now: Instant) {
        let Some(hovered) = &self.hovered else {
            for highlight in self.highlights.iter_mut().flatten() {
                highlight.opacity.tween(0., FADE, now);
            }
            return;
        };
        // A row not laid out leaves the highlights as they are, until the mouse comes over another.
        let Some((part, bounds)) = self.laid.row(hovered) else {
            return;
        };
        for (index, slot) in self.highlights.iter_mut().enumerate() {
            match slot {
                None if index == part.index() => *slot = Some(Highlight::at(bounds)),
                None => {}
                Some(highlight) if index == part.index() => {
                    highlight.y.spring(f32::from(bounds.top()), 1., now);
                    highlight.height.spring(f32::from(bounds.size.height), 1., now);
                    highlight.opacity.tween(1., FADE, now);
                }
                Some(highlight) => highlight.opacity.tween(0., FADE, now),
            }
        }
    }

    /// `drawn` is drawn in this frame: drawn in place of another, it starts with no marks.
    fn draw(&mut self, drawn: Drawn) {
        self.drawing = Some(drawn);
        if self.drawn != Some(drawn) {
            self.drawn = Some(drawn);
            self.hovered = None;
            self.highlights = [None; 2];
            self.picked = None;
            self.ground = None;
        }
    }

    /// `row` is the picked row in this frame: picked in place of another, the ground glides to it from where it was.
    /// Whether the ground is still on its way, and not yet the row's own.
    fn pick(&mut self, row: &ElementId, now: Instant) -> bool {
        self.picking = Some(row.clone());
        if self.picked.as_ref() != Some(row) {
            self.ground = self.glide_to(row, now);
            self.picked = Some(row.clone());
        }
        self.gliding_to(row, now)
    }

    fn gliding_to(&self, row: &ElementId, now: Instant) -> bool {
        self.ground
            .as_ref()
            .is_some_and(|ground| ground.row == *row && ground.along.moving(now))
    }

    /// The ground set off to `row` from where it is: from the box of the row picked in the last frame, or from where
    /// it was on its way to that row. None where nothing was picked or one of them was not laid out, as
    /// framer-motion's then comes without moving.
    fn glide_to(&self, row: &ElementId, now: Instant) -> Option<Ground> {
        let before = self.picked.as_ref()?;
        let (part, _) = self.laid.row(row)?;
        let (from_part, from) = match &self.ground {
            Some(ground) if self.gliding_to(before, now) => (ground.part, self.ground_at(ground, now)?),
            _ => self.laid.row(before)?,
        };
        let mut along = Glide::at(0.);
        along.spring(1., LAYOUT_DISTANCE, now);
        Some(Ground {
            row: row.clone(),
            part,
            from: self.laid.moved(from, from_part, part)?,
            along,
        })
    }

    /// Where `ground` is at `now`, in its part's content: on its way to its row as the row was last laid out.
    fn ground_at(&self, ground: &Ground, now: Instant) -> Option<Bounds<Pixels>> {
        let (_, to) = self.laid.row(&ground.row)?;
        Some(mix(ground.from, to, ground.along.value(now)))
    }

    /// The ground in `part` at `now`, while it glides there.
    fn ground_in(&self, part: Part, now: Instant) -> Option<Bounds<Pixels>> {
        self.ground
            .as_ref()
            .filter(|ground| ground.part == part && ground.along.moving(now))
            .and_then(|ground| self.ground_at(ground, now))
    }

    /// The highlight of `part` at `now`: where in the part's content it is, how high, and its opacity.
    fn highlight_in(&self, part: Part, now: Instant) -> Option<(f32, f32, f32)> {
        self.highlights[part.index()].map(|h| (h.y.value(now), h.height.value(now), h.opacity.value(now)))
    }

    fn moving(&self, now: Instant) -> bool {
        self.highlights.iter().flatten().any(|h| h.moving(now))
            || self.ground.as_ref().is_some_and(|g| g.along.moving(now))
    }
}

/// The box `along` of the way from `from` to `to` (past 1 where the spring goes past).
fn mix(from: Bounds<Pixels>, to: Bounds<Pixels>, along: f32) -> Bounds<Pixels> {
    let at = |a: Pixels, b: Pixels| a + (b - a) * along;
    Bounds::new(
        point(at(from.origin.x, to.origin.x), at(from.origin.y, to.origin.y)),
        size(at(from.size.width, to.size.width), at(from.size.height, to.size.height)),
    )
}

/// The sidebar's moves, followed at the start of each frame.
#[derive(Debug)]
pub(in crate::ui) struct Motion {
    /// The time of the frame drawn.
    now: Instant,
    width: Glide,
    labels: Glide,
    /// The part of the drawer in the window: 0 out of it (`x: "-100%"`), 1 in.
    drawer: Glide,
    backdrop: Glide,
    /// Shared with the rows and the parts, which lay themselves out in it and draw the marks from it.
    marks: Rc<RefCell<Marks>>,
}

impl Motion {
    /// At rest as `rest`, the drawer closed: gasho-web's sidebar comes as it is (`initial={false}`).
    pub(in crate::ui) fn new(rest: Rest) -> Self {
        Self {
            now: Instant::now(),
            width: Glide::at(rest.width),
            labels: Glide::at(rest.labels()),
            drawer: Glide::at(0.),
            backdrop: Glide::at(0.),
            marks: Rc::default(),
        }
    }

    /// Starts the frame drawn at `now`, the sidebar drawn as `rest`: what changed sets off to it.
    pub(in crate::ui) fn follow(&mut self, rest: Rest, now: Instant) {
        self.now = now;
        match rest.drawer {
            None => {
                if rest.dragged {
                    self.width.jump(rest.width);
                } else {
                    self.width.spring(rest.width, 1., now);
                }
                self.labels.tween(rest.labels(), FADE, now);
                self.drawer.jump(0.);
                self.backdrop.jump(0.);
            }
            // Nothing is drawn beside the page while the window is narrow.
            Some((width, open)) => {
                self.width.jump(rest.width);
                self.labels.jump(rest.labels());
                let shown = if open { 1. } else { 0. };
                self.drawer.spring(shown, width, now);
                self.backdrop.tween(shown, BACKDROP, now);
            }
        }
        self.marks.borrow_mut().next_frame(now);
    }

    /// Whether anything moves in the frame drawn: the next is to be drawn.
    pub(in crate::ui) fn moving(&self) -> bool {
        let now = self.now;
        [self.width, self.labels, self.drawer, self.backdrop]
            .iter()
            .any(|glide| glide.moving(now))
            || self.marks.borrow().moving(now)
    }

    pub(in crate::ui) fn width(&self) -> f32 {
        self.width.value(self.now)
    }

    /// The labels' opacity beside the page.
    pub(in crate::ui) fn labels(&self) -> f32 {
        self.labels.value(self.now)
    }

    /// The part of the drawer in the window, and its ground's opacity: both 0 once it is closed.
    pub(in crate::ui) fn drawer(&self) -> (f32, f32) {
        (self.drawer.value(self.now), self.backdrop.value(self.now))
    }

    /// The mouse came over `row` of the list, or left the list (none).
    /// Where `row` was laid out in the last frame, in the window.
    pub(in crate::ui) fn laid(&self, row: &ElementId) -> Option<Bounds<Pixels>> {
        self.marks.borrow().laid.rows.get(row).map(|&(_, bounds)| bounds)
    }

    pub(in crate::ui) fn hover(&mut self, row: Option<ElementId>) {
        self.marks.borrow_mut().hovered = row;
    }

    /// `drawn` is drawn in this frame.
    pub(in crate::ui) fn draw(&self, drawn: Drawn) {
        self.marks.borrow_mut().draw(drawn);
    }

    /// `row` is picked in this frame: whether the ground is still gliding to it, which it then leaves to the glide.
    pub(in crate::ui) fn pick(&self, row: &ElementId) -> bool {
        self.marks.borrow_mut().pick(row, self.now)
    }

    /// Lays out `row` of `part` for the marks to find it: a child of the row, over all of it.
    pub(in crate::ui) fn lay(&self, row: ElementId, part: Part) -> impl IntoElement + use<> {
        let marks = self.marks.clone();
        canvas(
            move |bounds, _, _| {
                marks.borrow_mut().laying.rows.insert(row, (part, bounds));
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    /// The marks of `part`, drawn once its rows are: the part's first child, under them. It lies where the part's
    /// content starts, as wide as the part and of no height, so that what a list scrolls through stays as it was.
    pub(in crate::ui) fn marks(&self, part: Part) -> impl IntoElement + use<> {
        let (marks, now) = (self.marks.clone(), self.now);
        let laid = marks.clone();
        canvas(
            move |bounds, _, _| {
                laid.borrow_mut().laying.parts[part.index()] = Some(bounds.origin);
            },
            move |bounds, (), window, _| {
                let marks = marks.borrow();
                let highlight = marks.highlight_in(part, now).filter(|(.., opacity)| *opacity > 0.);
                if let Some((y, height, opacity)) = highlight {
                    let mut color = rgb(ROW_HOVER);
                    color.a *= opacity;
                    let at = Bounds::new(
                        point(bounds.left() + px(HIGHLIGHT_INSET), bounds.top() + px(y)),
                        size(bounds.size.width - px(2. * HIGHLIGHT_INSET), px(height)),
                    );
                    window.paint_quad(fill(at, color).corner_radii(px(RADIUS_LG)));
                }
                if let Some(ground) = marks.ground_in(part, now) {
                    let at = Bounds::new(bounds.origin + ground.origin, ground.size);
                    window.paint_quad(fill(at, SECONDARY()).corner_radii(px(RADIUS_LG)));
                }
            },
        )
        .absolute()
        .left_0()
        .right_0()
        .h_0()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    fn near(got: f32, want: f32) -> bool {
        (got - want).abs() < 1e-3
    }

    /// Beside the page, unfolded, 248 wide.
    const OPEN: Rest = Rest {
        width: 248.,
        folded: false,
        dragged: false,
        drawer: None,
    };
    const FOLDED: Rest = Rest {
        width: 56.,
        folded: true,
        ..OPEN
    };

    #[test]
    fn a_glide_moves_by_the_sidebar_spring_for_as_long_as_framer_motion_runs_it() {
        let t0 = Instant::now();
        let mut glide = Glide::at(248.);
        glide.spring(56., 1., t0);
        let run = SPRING.run(192.);
        assert_eq!(run.duration(), ms(450));
        assert_eq!(glide.value(t0), 248.);
        for millis in (50..450).step_by(50) {
            let at = t0 + ms(millis);
            let want = 248. - 192. * run.at(millis as f32 / 450.);
            assert!(
                near(glide.value(at), want),
                "{millis}ms: {} for {want}",
                glide.value(at)
            );
            assert!(glide.moving(at), "{millis}ms");
        }
        assert_eq!(glide.value(t0 + ms(450)), 56.);
        assert!(!glide.moving(t0 + ms(450)));
    }

    #[test]
    fn sent_elsewhere_on_its_way_a_glide_sets_off_from_where_it_is_as_fast_as_it_went() {
        let t0 = Instant::now();
        let mut glide = Glide::at(248.);
        glide.spring(56., 1., t0);
        let t1 = t0 + ms(100);
        let (here, speed) = (glide.value(t1), glide.velocity(t1));
        assert!(56. < here && here < 248., "{here}");
        assert!(speed < 0., "on its way down: {speed}");
        glide.spring(248., 1., t1);
        assert_eq!(glide.value(t1), here);
        assert!(
            (glide.velocity(t1) - speed).abs() < 1e-2,
            "{} for {speed}",
            glide.velocity(t1)
        );
        // It goes on down a little, then turns back up.
        assert!(glide.value(t1 + ms(16)) < here);
        let back = SPRING.set_off(here, 248., speed);
        for millis in (50..back.duration().as_millis() as u64).step_by(50) {
            let at = t1 + ms(millis);
            let want = back.value(millis as f32 / 1000.);
            assert!(
                near(glide.value(at), want),
                "{millis}ms: {} for {want}",
                glide.value(at)
            );
        }
        assert!(glide.moving(t1 + back.duration() - ms(1)));
        assert_eq!(glide.value(t1 + back.duration()), 248.);
        assert_eq!(glide.velocity(t1 + back.duration()), 0.);

        // Sent again where it goes, it keeps on its way.
        let mut again = glide;
        again.spring(248., 1., t1 + ms(50));
        assert_eq!(again, glide);
    }

    #[test]
    fn a_glide_of_parts_of_a_width_hands_on_its_speed_in_its_own_parts() {
        let t0 = Instant::now();
        let mut drawer = Glide::at(0.);
        drawer.spring(1., 272., t0);
        let t1 = t0 + ms(80);
        let (here, speed) = (drawer.value(t1), drawer.velocity(t1));
        assert!(0. < here && here < 1. && speed > 0., "{here} {speed}");
        // As fast as the drawer's edge went, in pixels: the part of its width a second.
        let pixels = SPRING.set_off(0., 272., 0.);
        assert!((speed - pixels.velocity(0.08) / 272.).abs() < 1e-4, "{speed}");

        drawer.spring(0., 272., t1);
        assert_eq!(drawer.value(t1), here);
        assert!((drawer.velocity(t1) - speed).abs() < 1e-4, "{}", drawer.velocity(t1));
        let shut = SPRING.set_off(here * 272., 0., speed * 272.);
        assert!(near(drawer.value(t1 + ms(100)), shut.value(0.1) / 272.));
        assert!(drawer.moving(t1 + shut.duration() - ms(1)));
        assert!(!drawer.moving(t1 + shut.duration()));
    }

    #[test]
    fn a_tween_takes_its_whole_time_by_its_curve_from_wherever_it_is() {
        let t0 = Instant::now();
        let mut glide = Glide::at(1.);
        glide.tween(0., FADE, t0);
        assert!(near(glide.value(t0 + ms(75)), 1. - ease::FRAMER_EASE_OUT.at(0.5)));
        assert!(glide.moving(t0 + ms(149)));
        assert_eq!(glide.value(t0 + ms(150)), 0.);
        assert!(!glide.moving(t0 + ms(150)));

        glide.tween(1., FADE, t0 + ms(75));
        let from = 1. - ease::FRAMER_EASE_OUT.at(0.5);
        assert!(near(glide.value(t0 + ms(75)), from));
        assert!(near(
            glide.value(t0 + ms(150)),
            from + (1. - from) * ease::FRAMER_EASE_OUT.at(0.5)
        ));
        assert!(glide.moving(t0 + ms(224)));
    }

    #[test]
    fn a_jump_is_there_at_once() {
        let t0 = Instant::now();
        let mut glide = Glide::at(248.);
        glide.spring(56., 1., t0);
        glide.jump(300.);
        assert_eq!(glide.value(t0), 300.);
        assert!(!glide.moving(t0));
    }

    #[test]
    fn folding_moves_the_width_by_the_spring_and_fades_the_labels_out_in_150ms() {
        let t0 = Instant::now();
        let mut motion = Motion::new(OPEN);
        motion.follow(OPEN, t0);
        assert!(!motion.moving(), "a sidebar as it was left asks for no frame");

        motion.follow(FOLDED, t0);
        assert_eq!((motion.width(), motion.labels()), (248., 1.));
        motion.follow(FOLDED, t0 + ms(75));
        assert!(near(motion.labels(), 1. - ease::FRAMER_EASE_OUT.at(0.5)));
        assert!(near(motion.width(), 248. - 192. * SPRING.run(192.).at(75. / 450.)));
        motion.follow(FOLDED, t0 + ms(150));
        assert_eq!(motion.labels(), 0.);
        assert!(motion.moving());
        motion.follow(FOLDED, t0 + ms(449));
        assert!(motion.moving());
        motion.follow(FOLDED, t0 + ms(450));
        assert_eq!(motion.width(), 56.);
        assert!(!motion.moving(), "once still, no more frames");

        // Unfolded, the labels fade in as the width grows.
        let t1 = t0 + ms(1000);
        motion.follow(OPEN, t1);
        motion.follow(OPEN, t1 + ms(75));
        assert!(near(motion.labels(), ease::FRAMER_EASE_OUT.at(0.5)));
        assert!(56. < motion.width() && motion.width() < 248.);
    }

    #[test]
    fn the_dragged_edge_moves_the_width_at_once_and_a_reset_by_the_spring() {
        let t0 = Instant::now();
        let mut motion = Motion::new(OPEN);
        let dragged = Rest {
            width: 300.,
            dragged: true,
            ..OPEN
        };
        motion.follow(dragged, t0);
        assert_eq!(motion.width(), 300.);
        assert!(!motion.moving());
        // Let go there, it stays.
        motion.follow(Rest { width: 300., ..OPEN }, t0 + ms(16));
        assert!(!motion.moving());
        // Pressed twice, it goes back to its own width by the spring.
        motion.follow(OPEN, t0 + ms(32));
        motion.follow(OPEN, t0 + ms(32 + 100));
        assert!(248. < motion.width() && motion.width() < 300.);
        motion.follow(OPEN, t0 + ms(32) + SPRING.settle_time(52.));
        assert!(!motion.moving());
    }

    #[test]
    fn the_drawer_slides_in_and_out_by_the_spring_over_its_width_on_a_fading_ground() {
        let t0 = Instant::now();
        let drawer = |open| Rest {
            drawer: Some((272., open)),
            ..OPEN
        };
        let mut motion = Motion::new(OPEN);
        motion.follow(drawer(false), t0);
        assert_eq!(motion.drawer(), (0., 0.));
        assert!(!motion.moving());

        motion.follow(drawer(true), t0);
        assert_eq!(motion.drawer(), (0., 0.));
        motion.follow(drawer(true), t0 + ms(150));
        let (shown, backdrop) = motion.drawer();
        assert!(near(shown, SPRING.run(272.).at(150. / 450.)));
        assert!(near(backdrop, Tween::FRAMER_DEFAULT.ease.at(0.5)));
        motion.follow(drawer(true), t0 + ms(300));
        assert_eq!(motion.drawer().1, 1.);
        assert!(motion.moving());
        motion.follow(drawer(true), t0 + ms(450));
        assert_eq!(motion.drawer(), (1., 1.));
        assert!(!motion.moving());

        // Closed, it is still drawn until it is out.
        let t1 = t0 + ms(1000);
        motion.follow(drawer(false), t1);
        motion.follow(drawer(false), t1 + ms(300));
        let (shown, backdrop) = motion.drawer();
        assert!(shown > 0. && backdrop == 0., "{shown} {backdrop}");
        motion.follow(drawer(false), t1 + ms(450));
        assert_eq!(motion.drawer(), (0., 0.));
        assert!(!motion.moving());

        // The window widened while it was open: there is no drawer to slide out.
        motion.follow(drawer(true), t1 + ms(1000));
        motion.follow(OPEN, t1 + ms(1016));
        assert_eq!(motion.drawer(), (0., 0.));
        assert!(!motion.moving());
    }

    /// Where the parts' content starts in the window: the part that stays at 64, the list (scrolled) at 200.
    const STARTS: [f32; 2] = [64., 200.];
    /// The rows of the sidebar: their ids, parts, and tops and heights in their part's content.
    const ROWS: [(&str, Part, f32, f32); 5] = [
        ("nav-home", Part::Fixed, 0., 36.),
        ("nav-devices", Part::Fixed, 38., 36.),
        ("nav-settings", Part::Fixed, 76., 36.),
        ("worktree-a", Part::List, 0., 52.),
        ("worktree-b", Part::List, 54., 36.),
    ];

    fn row(id: &'static str) -> ElementId {
        ElementId::from(id)
    }

    fn content_box(id: &str) -> Bounds<Pixels> {
        let (_, _, top, height) = ROWS.iter().find(|r| r.0 == id).unwrap();
        Bounds::new(point(px(8.), px(*top)), size(px(232.), px(*height)))
    }

    /// Draws a frame of `drawn` at `now`, `picked` picked: whether the ground glides to it then. The rows are laid out
    /// as [`ROWS`], as the parts' and the rows' canvases lay them out.
    fn frame(motion: &mut Motion, drawn: Drawn, picked: Option<&'static str>, now: Instant) -> bool {
        motion.follow(OPEN, now);
        motion.draw(drawn);
        let gliding = picked.is_some_and(|id| motion.pick(&row(id)));
        let mut marks = motion.marks.borrow_mut();
        marks.laying.parts = STARTS.map(|y| Some(point(px(0.), px(y))));
        for (id, part, ..) in ROWS {
            let at = content_box(id);
            let start = point(px(0.), px(STARTS[part.index()]));
            marks
                .laying
                .rows
                .insert(row(id), (part, Bounds::new(at.origin + start, at.size)));
        }
        gliding
    }

    fn highlight(motion: &Motion, part: Part, now: Instant) -> Option<(f32, f32, f32)> {
        motion.marks.borrow().highlight_in(part, now)
    }

    #[test]
    fn the_highlight_comes_at_once_then_glides_from_row_to_row_and_fades_once_the_mouse_leaves() {
        let t0 = Instant::now();
        let mut motion = Motion::new(OPEN);
        frame(&mut motion, Drawn::Beside, None, t0);
        assert_eq!(highlight(&motion, Part::Fixed, t0), None);

        motion.hover(Some(row("nav-home")));
        frame(&mut motion, Drawn::Beside, None, t0 + ms(16));
        assert_eq!(highlight(&motion, Part::Fixed, t0 + ms(16)), Some((0., 36., 1.)));
        assert!(!motion.moving());

        let t1 = t0 + ms(100);
        motion.hover(Some(row("nav-settings")));
        frame(&mut motion, Drawn::Beside, None, t1);
        let run = SPRING.run(76.);
        let at = t1 + ms(100);
        let (y, height, opacity) = highlight(&motion, Part::Fixed, at).unwrap();
        assert!(near(y, 76. * run.at(100. / run.duration().as_millis() as f32)), "{y}");
        assert_eq!((height, opacity), (36., 1.));
        assert!(motion.moving());
        assert_eq!(
            highlight(&motion, Part::Fixed, t1 + run.duration()),
            Some((76., 36., 1.))
        );

        // Over the list, its own comes at once, and the other fades where it is.
        let t2 = t1 + ms(1000);
        motion.hover(Some(row("worktree-a")));
        frame(&mut motion, Drawn::Beside, None, t2);
        assert_eq!(highlight(&motion, Part::List, t2), Some((0., 52., 1.)));
        let (y, _, opacity) = highlight(&motion, Part::Fixed, t2 + ms(75)).unwrap();
        assert!(y == 76. && near(opacity, 1. - ease::FRAMER_EASE_OUT.at(0.5)));

        // Out of the list, the highlight fades where it is.
        let t3 = t2 + ms(1000);
        motion.hover(None);
        frame(&mut motion, Drawn::Beside, None, t3);
        assert!(motion.moving());
        assert_eq!(highlight(&motion, Part::List, t3 + ms(150)), Some((0., 52., 0.)));
        frame(&mut motion, Drawn::Beside, None, t3 + ms(150));
        assert!(!motion.moving());

        // Back over the list, it glides from where it faded as it shows again.
        let t4 = t3 + ms(1000);
        motion.hover(Some(row("worktree-b")));
        frame(&mut motion, Drawn::Beside, None, t4);
        let (y, height, opacity) = highlight(&motion, Part::List, t4 + ms(75)).unwrap();
        assert!(0. < y && y < 54. && 36. < height && height < 52., "{y} {height}");
        assert!(near(opacity, ease::FRAMER_EASE_OUT.at(0.5)));
    }

    #[test]
    fn the_ground_glides_from_the_row_picked_before_by_the_layout_spring_then_is_the_rows_own() {
        let t0 = Instant::now();
        let mut motion = Motion::new(OPEN);
        // Nothing was picked before: the ground comes at once.
        assert!(!frame(&mut motion, Drawn::Beside, Some("nav-home"), t0));
        assert!(!frame(&mut motion, Drawn::Beside, Some("nav-home"), t0 + ms(16)));
        assert!(!motion.moving());

        let t1 = t0 + ms(100);
        assert!(frame(&mut motion, Drawn::Beside, Some("worktree-b"), t1));
        let run = SPRING.run(LAYOUT_DISTANCE);
        assert_eq!(run.duration(), ms(500));
        // From the home's box, in the list's content, which starts 136 below the part that stays.
        let from = Bounds::new(point(px(8.), px(0. - 136.)), size(px(232.), px(36.)));
        let ground = |motion: &Motion, at| motion.marks.borrow().ground_in(Part::List, at);
        assert_eq!(ground(&motion, t1), Some(from));
        let got = ground(&motion, t1 + ms(200)).unwrap();
        let want = mix(from, content_box("worktree-b"), run.at(0.4));
        assert!(
            near(f32::from(got.top()), f32::from(want.top()))
                && near(f32::from(got.size.height), f32::from(want.size.height)),
            "{got:?} for {want:?}"
        );
        assert_eq!(motion.marks.borrow().ground_in(Part::Fixed, t1 + ms(200)), None);
        assert!(frame(&mut motion, Drawn::Beside, Some("worktree-b"), t1 + ms(499)));
        assert!(motion.moving());
        assert!(!frame(&mut motion, Drawn::Beside, Some("worktree-b"), t1 + ms(500)));
        assert_eq!(ground(&motion, t1 + ms(500)), None);
        assert!(!motion.moving());
    }

    #[test]
    fn picked_again_on_its_way_the_ground_sets_off_from_where_it_is() {
        let t0 = Instant::now();
        let mut motion = Motion::new(OPEN);
        frame(&mut motion, Drawn::Beside, Some("nav-home"), t0);
        frame(&mut motion, Drawn::Beside, Some("nav-settings"), t0 + ms(16));
        let t1 = t0 + ms(116);
        let here = motion.marks.borrow().ground_in(Part::Fixed, t1).unwrap();
        assert!(frame(&mut motion, Drawn::Beside, Some("nav-devices"), t1));
        assert_eq!(motion.marks.borrow().ground_in(Part::Fixed, t1), Some(here));
    }

    #[test]
    fn the_marks_of_another_sidebar_start_afresh_and_nothing_moves_again() {
        let t0 = Instant::now();
        let mut motion = Motion::new(OPEN);
        frame(&mut motion, Drawn::Beside, Some("nav-settings"), t0);
        motion.hover(Some(row("nav-settings")));
        frame(&mut motion, Drawn::Beside, Some("nav-settings"), t0 + ms(16));
        assert!(highlight(&motion, Part::Fixed, t0 + ms(16)).is_some());

        // The settings' sidebar in its place, then the sidebar again: no glide, no highlight until the mouse comes.
        assert!(!frame(&mut motion, Drawn::Settings, Some("worktree-a"), t0 + ms(32)));
        assert_eq!(highlight(&motion, Part::Fixed, t0 + ms(32)), None);
        assert!(!frame(&mut motion, Drawn::Beside, Some("nav-home"), t0 + ms(48)));
        assert!(!motion.moving());

        // A frame without the drawer, as after it is closed: opened again, it starts afresh too.
        frame(&mut motion, Drawn::Drawer, Some("nav-home"), t0 + ms(64));
        motion.follow(OPEN, t0 + ms(80));
        assert!(!frame(&mut motion, Drawn::Drawer, Some("nav-devices"), t0 + ms(96)));
        assert!(!motion.moving());
    }
}
