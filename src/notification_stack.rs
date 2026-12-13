//! The home's notifications as gasho-web's `components/ui/notification-stack.tsx` shows them: the first three stacked,
//! each behind the one before it a little lower and narrower, or all of them one under another once 「すべて表示」 is
//! pressed. A card dragged to the right is read; one pressed without moving opens its session. Tab and Shift+Tab go
//! between the button, the cards and their ×, as a browser goes between them, and Enter or Space presses the one reached.
//!
//! The cards move as framer-motion 14.12 moves gasho-web's: each value by `springResponsive` from where it is and as
//! fast as it goes; a card's place moving under it by a layout animation (`layout`); one gone from the list going out
//! over the others (`AnimatePresence mode="popLayout"`); one let go thrown by its drag's inertia.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::motion::{MotionValue, Spring};
use crate::state::GashoNotification;

/// The cards shown while stacked (`maxVisible`).
pub const MAX_STACKED: usize = 3;
/// How much lower each card behind lies (`index * 12`).
pub const STACK_OFFSET: f32 = 12.;
/// How much narrower each card behind is, of the whole width (`1 - index * 0.04`).
pub const STACK_SCALE: f32 = 0.04;
/// The gap between the cards shown one under another (`marginBottom: 8`).
pub const SPREAD_GAP: f32 = 8.;
/// How far the pointer moves before a press becomes a drag (framer-motion's `distanceThreshold`).
pub const DRAG_DISTANCE: f32 = 3.;
/// How far to the right a card is dragged to be read (`info.offset.x > 60`).
pub const DISMISS_DISTANCE: f32 = 60.;
/// How far a card follows the pointer to the right (`dragConstraints`: 0 to 100); past it, and to the left, it follows
/// by framer-motion's default elasticity.
pub const DRAG_LIMIT: f32 = 100.;
const ELASTIC: f32 = 0.35;
/// framer-motion measures the speed a drag is let go at over the pointer's last 100ms (`getVelocity(history, 0.1)`).
const VELOCITY_SPAN: Duration = Duration::from_millis(100);

/// What the cards move by (`motionTransitions.springResponsive`).
const SPRING: Spring = Spring::RESPONSIVE;
/// A card comes in from transparent, this far above its place, at this size (`initial`).
const ENTER: Pose = Pose {
    opacity: 0.,
    x: 0.,
    y: -20.,
    scale: 0.95,
};
/// A card goes out to transparent, this far to the right, at this size (`exit`), where it is up and down.
const EXIT_X: f32 = 80.;
const EXIT_SCALE: f32 = 0.9;

/// How many of `total` cards are shown.
pub fn shown(total: usize, expanded: bool) -> usize {
    if expanded { total } else { total.min(MAX_STACKED) }
}

/// Whether the button that spreads and stacks the cards is shown: with two cards or more.
pub fn can_expand(total: usize) -> bool {
    total > 1
}

/// Where the card at `index` lies while stacked: how much lower than the first, and its width as a part of the whole.
pub fn stacked(index: usize) -> (f32, f32) {
    (index as f32 * STACK_OFFSET, 1. - index as f32 * STACK_SCALE)
}

/// A press on a card, followed while the button is held.
#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub id: String,
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// How far to the right the card was when pressed.
    pub origin: f32,
    /// The pointer moved far enough for the press to be a drag, which it stays until let go.
    pub started: bool,
    /// Where across the pointer was, and when: pressed, then at each move of the drag.
    trail: Vec<(Instant, f32)>,
}

impl Drag {
    /// A press at `at` on the card `id`, which was `origin` to the right.
    pub fn new(id: impl Into<String>, at: (f32, f32), origin: f32, now: Instant) -> Self {
        Drag {
            id: id.into(),
            from: at,
            to: at,
            origin,
            started: false,
            trail: vec![(now, at.0)],
        }
    }

    /// The pointer moved to `at` with the button held.
    pub fn move_to(&mut self, at: (f32, f32), now: Instant) {
        self.to = at;
        self.started |= self.moved();
        if self.started {
            self.trail.push((now, at.0));
        }
    }

    /// Whether the pointer is far enough from the press for it to be a drag, and not a click.
    pub fn moved(&self) -> bool {
        moved(self.from, self.to)
    }

    /// How far to the right the card is drawn: as far on from where it was as the pointer went, and past its
    /// constraints by a part of that.
    pub fn offset(&self) -> f32 {
        let x = self.origin + self.to.0 - self.from.0;
        if x < 0. {
            x * ELASTIC
        } else if x > DRAG_LIMIT {
            DRAG_LIMIT + (x - DRAG_LIMIT) * ELASTIC
        } else {
            x
        }
    }

    /// Whether the card, let go here, is read: by how far the pointer went, wherever the card was.
    pub fn dismisses(&self) -> bool {
        self.to.0 - self.from.0 > DISMISS_DISTANCE
    }

    /// How fast the pointer went across when it last moved, a second, as framer-motion measures it: from the last
    /// place back to the first more than 100ms before it, or to the press. A press held long before it moved is
    /// passed over for the first move.
    pub fn velocity(&self) -> f32 {
        let Some(&(last_at, last_x)) = self.trail.last() else {
            return 0.;
        };
        let mut back = self
            .trail
            .iter()
            .rposition(|&(at, _)| last_at.duration_since(at) > VELOCITY_SPAN)
            .unwrap_or(0);
        if back == 0 && self.trail.len() > 2 && last_at.duration_since(self.trail[0].0) > 2 * VELOCITY_SPAN {
            back = 1;
        }
        let (at, x) = self.trail[back];
        let secs = last_at.duration_since(at).as_secs_f32();
        if secs == 0. { 0. } else { (last_x - x) / secs }
    }
}

/// Whether a press at `from` released at `to` moved far enough to be a drag: then it does not open the card.
pub fn moved(from: (f32, f32), to: (f32, f32)) -> bool {
    (to.0 - from.0).hypot(to.1 - from.1) >= DRAG_DISTANCE
}

/// How a card shows at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub opacity: f32,
    /// To the right of its place.
    pub x: f32,
    /// Below its place.
    pub y: f32,
    /// Of its width.
    pub scale: f32,
}

/// A card shown or going out, and how it moves.
#[derive(Clone, Debug)]
pub struct Card {
    pub notification: GashoNotification,
    /// Where it is shown among the cards; going out, where it was.
    pub index: usize,
    /// Its place below the stack's top: 0 while stacked; while spread, under the cards above it in the column.
    pub place: f32,
    /// Spread and measured, it lies in the column of cards one under another. Spread and not measured yet, it lies
    /// over the column at its place until it is, taking no room.
    pub laid: bool,
    /// Gone from the list, it goes out over the others, and is then dropped.
    pub leaving: bool,
    opacity: MotionValue,
    x: MotionValue,
    y: MotionValue,
    scale: MotionValue,
    /// How far below its place it shows since its place moved, going to 0 (framer-motion's layout animation).
    shift: MotionValue,
    /// Painted over the cards with less (`zIndex`).
    z: usize,
}

impl Card {
    /// How it shows at `now`.
    pub fn pose(&self, now: Instant) -> Pose {
        Pose {
            opacity: self.opacity.at(now).clamp(0., 1.),
            x: self.x.at(now),
            y: self.y.at(now) + self.shift.at(now),
            scale: self.scale.at(now),
        }
    }

    /// How it shows once it has stopped.
    pub fn rest(&self) -> Pose {
        Pose {
            opacity: self.opacity.target(),
            x: self.x.target(),
            y: self.y.target() + self.shift.target(),
            scale: self.scale.target(),
        }
    }

    fn is_moving(&self, now: Instant) -> bool {
        [&self.opacity, &self.x, &self.y, &self.scale, &self.shift]
            .iter()
            .any(|value| value.is_moving(now))
    }

    /// Gone out: what it went out by has stopped (`onExitComplete`).
    fn gone(&self, now: Instant) -> bool {
        self.leaving
            && ![&self.opacity, &self.x, &self.scale]
                .iter()
                .any(|value| value.is_moving(now))
    }
}

/// The cards shown and going out, kept from frame to frame, in the order they are painted.
#[derive(Clone, Debug, Default)]
pub struct Motion {
    cards: Vec<Card>,
    /// The cards shown last, in order, and whether each was laid in the column.
    laid: Vec<(String, bool)>,
}

impl Motion {
    /// The cards, those painted over the others last.
    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    pub fn card(&self, id: &str) -> Option<&Card> {
        self.cards.iter().find(|card| card.notification.id == id)
    }

    fn card_mut(&mut self, id: &str) -> Option<&mut Card> {
        self.cards
            .iter_mut()
            .find(|card| card.notification.id == id && !card.leaving)
    }

    /// Brings the cards to those `shown` at `now`, of `total` unread (`expanded`: all shown, one under another), the
    /// cards measured `heights` high as tall as their content: those come since come in, those gone go out, and each
    /// goes to its place. A card's place moved by the cards above it, or by spreading or stacking them, it moves there
    /// from where it showed; moved by one above it growing or shrinking, it is just there, as gasho-web's is, which is
    /// laid out anew only as the list changes.
    pub fn update(
        &mut self,
        shown: &[&GashoNotification],
        total: usize,
        expanded: bool,
        heights: &HashMap<String, f32>,
        now: Instant,
    ) {
        let laid: Vec<(String, bool)> = shown
            .iter()
            .map(|n| (n.id.clone(), expanded && heights.contains_key(&n.id)))
            .collect();
        for (index, &notification) in shown.iter().enumerate() {
            let place = place_in(&laid, index, heights);
            let (y, scale) = if expanded { (0., 1.) } else { stacked(index) };
            let card = match self
                .cards
                .iter()
                .position(|card| card.notification.id == notification.id)
            {
                Some(at) => {
                    let card = &mut self.cards[at];
                    let was = (self.laid.iter())
                        .position(|(id, _)| *id == notification.id)
                        .map_or(card.place, |at| place_in(&self.laid, at, heights));
                    if was != place {
                        let shows_at = card.shift.at(now) + was - place;
                        card.shift.spring_from(SPRING, shows_at, 0., now);
                    }
                    card.notification.clone_from(notification);
                    card
                }
                None => {
                    self.cards.push(Card {
                        notification: notification.clone(),
                        index,
                        place,
                        laid: false,
                        leaving: false,
                        opacity: MotionValue::new(ENTER.opacity, now),
                        x: MotionValue::new(ENTER.x, now),
                        y: MotionValue::new(ENTER.y, now),
                        scale: MotionValue::new(ENTER.scale, now),
                        shift: MotionValue::new(0., now),
                        z: 0,
                    });
                    self.cards.last_mut().expect("just pushed")
                }
            };
            card.place = place;
            card.laid = laid[index].1;
            if card.leaving {
                // Back before it has gone out, it comes back from where it is.
                card.leaving = false;
                card.x.spring_to(SPRING, 0., now);
            }
            card.index = index;
            card.z = total - index;
            card.opacity.spring_to(SPRING, 1., now);
            card.y.spring_to(SPRING, y, now);
            card.scale.spring_to(SPRING, scale, now);
        }
        for card in &mut self.cards {
            if !card.leaving && !shown.iter().any(|n| n.id == card.notification.id) {
                card.leaving = true;
                card.opacity.spring_to(SPRING, 0., now);
                card.x.spring_to(SPRING, EXIT_X, now);
                card.scale.spring_to(SPRING, EXIT_SCALE, now);
            }
        }
        self.cards.retain(|card| !card.gone(now));
        // A card going out stays over those shown at its height.
        self.cards.sort_by_key(|card| (card.z, card.leaving));
        self.laid = laid;
    }

    /// Whether a card moves at `now`: until none does, the stack is to be drawn again at each frame.
    pub fn is_moving(&self, now: Instant) -> bool {
        self.cards.iter().any(|card| card.is_moving(now))
    }

    /// Stops the card `id` across where it is, as framer-motion stops a card pressed: where it stopped.
    pub fn hold(&mut self, id: &str, now: Instant) -> Option<f32> {
        let card = self.card_mut(id)?;
        let x = card.x.at(now);
        card.x.set(x, now);
        Some(x)
    }

    /// Puts the dragged card `id` at `x` across.
    pub fn drag(&mut self, id: &str, x: f32, now: Instant) {
        if let Some(card) = self.card_mut(id) {
            card.x.set(x, now);
        }
    }

    /// Throws the card `id` let go at `velocity` a second, between its constraints (`dragConstraints`).
    pub fn throw(&mut self, id: &str, velocity: f32, now: Instant) {
        if let Some(card) = self.card_mut(id) {
            card.x.throw(velocity, 0., DRAG_LIMIT, now);
        }
    }

    /// Forgets the cards: drawn again, they come in again, as gasho-web's do once the home is mounted anew.
    pub fn forget(&mut self) {
        self.cards.clear();
        self.laid.clear();
    }
}

/// How far below the stack's top the card at `index` of `laid` lies: under those above it laid in the column, by the
/// height they are measured.
fn place_in(laid: &[(String, bool)], index: usize, heights: &HashMap<String, f32>) -> f32 {
    laid[..index]
        .iter()
        .filter(|(_, laid)| *laid)
        .map(|(id, _)| heights.get(id).map_or(0., |height| height + SPREAD_GAP))
        .sum()
}

/// What Tab reaches in the notifications, in the order of gasho-web's page.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// 「すべて既読」 (Beta: notification-read-all).
    ReadAll,
    /// 「すべて表示」 or 「重ねる」.
    Toggle,
    /// The card itself: Enter opens its session.
    Open(String),
    /// Its ×: Enter reads it.
    Dismiss(String),
}

/// The targets of the cards shown, by their ids; first 「すべて既読」, with `read_all` (Beta: notification-read-all).
pub fn targets<'a>(shown: impl IntoIterator<Item = &'a str>, total: usize, read_all: bool) -> Vec<Target> {
    let mut targets = vec![];
    if read_all && total > 0 {
        targets.push(Target::ReadAll);
    }
    if can_expand(total) {
        targets.push(Target::Toggle);
    }
    for id in shown {
        targets.push(Target::Open(id.to_owned()));
        targets.push(Target::Dismiss(id.to_owned()));
    }
    targets
}

/// The target Tab (`back`: Shift+Tab) goes to from `at`. From none it goes to the first (the last); past either end
/// it leaves the notifications, as focus leaves them in a browser.
pub fn step(targets: &[Target], at: Option<&Target>, back: bool) -> Option<Target> {
    let index = at.and_then(|at| targets.iter().position(|t| t == at));
    let next = match (index, back) {
        (None, false) => Some(0),
        (None, true) => targets.len().checked_sub(1),
        (Some(i), false) => Some(i + 1),
        (Some(i), true) => i.checked_sub(1),
    };
    next.and_then(|i| targets.get(i)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_are_stacked_until_all_are_shown() {
        assert_eq!(shown(5, false), 3);
        assert_eq!(shown(5, true), 5);
        assert_eq!(shown(2, false), 2);
        assert!(!can_expand(1));
        assert!(can_expand(2));
        assert_eq!(stacked(0), (0., 1.));
        let (offset, width) = stacked(2);
        assert_eq!(offset, 24.);
        assert!((width - 0.92).abs() < 1e-6);
    }

    #[test]
    fn a_card_follows_the_pointer_to_the_right_and_is_read_past_sixty() {
        let now = Instant::now();
        let mut drag = Drag::new("n1", (10., 10.), 0., now);
        drag.move_to((12., 11.), now);
        assert!(!drag.moved() && !drag.started);
        drag.move_to((13., 10.), now);
        assert!(drag.moved() && drag.started);

        drag.move_to((70., 10.), now);
        assert_eq!(drag.offset(), 60.);
        assert!(!drag.dismisses());
        drag.move_to((71., 10.), now);
        assert!(drag.dismisses());

        // Past its limit, and to the left, it follows by a part of the way.
        drag.move_to((130., 10.), now);
        assert_eq!(drag.offset(), 107.);
        drag.move_to((-10., 10.), now);
        assert_eq!(drag.offset(), -7.);
        assert!(!drag.dismisses());
        // Back near where it was pressed, it is still a drag.
        drag.move_to((11., 10.), now);
        assert!(drag.started);

        // A card left 40 to the right goes on from there, and is read by how far the pointer went.
        let mut drag = Drag::new("n1", (10., 10.), 40., now);
        drag.move_to((60., 10.), now);
        assert_eq!(drag.offset(), 90.);
        assert!(!drag.dismisses());
        drag.move_to((80., 10.), now);
        assert_eq!(drag.offset(), 100. + 10. * ELASTIC);
        assert!(drag.dismisses());
    }

    #[test]
    fn a_drag_is_let_go_as_fast_as_the_pointer_went_over_its_last_100ms() {
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        let mut drag = Drag::new("n1", (0., 0.), 0., t0);
        // Short of a drag, the pointer's moves are not measured.
        drag.move_to((2., 0.), ms(10));
        for (at, x) in [
            (16, 4.),
            (32, 12.),
            (48, 20.),
            (64, 28.),
            (80, 36.),
            (96, 44.),
            (112, 52.),
            (128, 60.),
        ] {
            drag.move_to((x, 0.), ms(at));
        }
        // From its last place back to the first more than 100ms before it: 56 across in 112ms.
        assert!((drag.velocity() - 500.).abs() < 1e-2, "{}", drag.velocity());

        // Held long before it moved, the press is passed over for the first move.
        let mut held = Drag::new("n1", (0., 0.), 0., t0);
        held.move_to((5., 0.), ms(500));
        assert!((held.velocity() - 10.).abs() < 1e-3, "{}", held.velocity());
        held.move_to((13., 0.), ms(516));
        assert!((held.velocity() - 500.).abs() < 1e-2, "{}", held.velocity());
        // Not moved, it is let go still.
        assert_eq!(Drag::new("n1", (0., 0.), 0., t0).velocity(), 0.);
    }

    fn notification(id: &str) -> GashoNotification {
        GashoNotification {
            id: id.into(),
            ..Default::default()
        }
    }

    /// The stack's cards at `now`: each id, whether it is going out, and how it shows, in the order they are painted.
    fn poses(motion: &Motion, now: Instant) -> Vec<(String, bool, Pose)> {
        motion
            .cards()
            .iter()
            .map(|card| (card.notification.id.clone(), card.leaving, card.pose(now)))
            .collect()
    }

    const SETTLED: Duration = Duration::from_secs(3);

    #[test]
    fn a_card_comes_in_from_above_and_goes_to_its_place_once() {
        let (a, b) = (notification("a"), notification("b"));
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a, &b], 2, false, &HashMap::new(), t0);
        for (_, leaving, pose) in poses(&motion, t0) {
            assert!(!leaving);
            assert_eq!(pose, ENTER);
        }
        // The first, in front, is painted last.
        assert_eq!(motion.cards()[1].notification.id, "a");
        assert!(motion.is_moving(t0 + Duration::from_millis(100)));

        let end = t0 + SETTLED;
        assert!(!motion.is_moving(end));
        let behind = motion.card("b").unwrap().pose(end);
        assert_eq!(
            behind,
            Pose {
                opacity: 1.,
                x: 0.,
                y: STACK_OFFSET,
                scale: stacked(1).1
            }
        );
        assert_eq!(
            motion.card("a").unwrap().pose(end),
            Pose {
                opacity: 1.,
                x: 0.,
                y: 0.,
                scale: 1.
            }
        );

        // Drawn again as they are, the cards do not move again.
        motion.update(&[&a, &b], 2, false, &HashMap::new(), end);
        assert!(!motion.is_moving(end));
        assert_eq!(motion.card("b").unwrap().pose(end), behind);

        // Forgotten, as the home is left, they come in again.
        motion.forget();
        motion.update(&[&a, &b], 2, false, &HashMap::new(), end);
        assert_eq!(motion.card("a").unwrap().pose(end), ENTER);
    }

    #[test]
    fn the_card_read_goes_out_over_the_others_as_they_move_up() {
        let (a, b, c, d) = (
            notification("a"),
            notification("b"),
            notification("c"),
            notification("d"),
        );
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a, &b, &c], 4, false, &HashMap::new(), t0);
        let t1 = t0 + SETTLED;
        motion.update(&[&b, &c, &d], 3, false, &HashMap::new(), t1);

        // The first goes out to the right, over the others; the others go up a place from where they are; the fourth
        // comes in behind them.
        let order: Vec<_> = poses(&motion, t1)
            .into_iter()
            .map(|(id, leaving, _)| (id, leaving))
            .collect();
        assert_eq!(
            order,
            [
                ("d".into(), false),
                ("c".into(), false),
                ("b".into(), false),
                ("a".into(), true)
            ]
        );
        assert_eq!(
            motion.card("b").unwrap().pose(t1),
            Pose {
                opacity: 1.,
                x: 0.,
                y: STACK_OFFSET,
                scale: stacked(1).1
            }
        );
        let a_rest = motion.card("a").unwrap().rest();
        assert_eq!((a_rest.opacity, a_rest.x, a_rest.scale), (0., 80., 0.9));
        assert_eq!(
            motion.card("b").unwrap().rest(),
            Pose {
                opacity: 1.,
                x: 0.,
                y: 0.,
                scale: 1.
            }
        );
        assert_eq!(motion.card("d").unwrap().rest().y, 24.);

        // Midway, it is part of the way out.
        let mid = t1 + Duration::from_millis(60);
        let going = motion.card("a").unwrap().pose(mid);
        assert!(
            going.opacity < 1. && going.opacity > 0. && going.x > 0. && going.x < 80.,
            "{going:?}"
        );

        // Gone out, it is dropped.
        let t2 = t1 + SETTLED;
        motion.update(&[&b, &c, &d], 3, false, &HashMap::new(), t2);
        assert!(motion.card("a").is_none());
        assert!(!motion.is_moving(t2));
    }

    #[test]
    fn a_new_card_in_front_pushes_the_third_out_under_the_others() {
        let (a, b, c, n) = (
            notification("a"),
            notification("b"),
            notification("c"),
            notification("n"),
        );
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a, &b, &c], 3, false, &HashMap::new(), t0);
        let t1 = t0 + SETTLED;
        motion.update(&[&n, &a, &b], 4, false, &HashMap::new(), t1);
        let order: Vec<_> = poses(&motion, t1)
            .into_iter()
            .map(|(id, leaving, _)| (id, leaving))
            .collect();
        assert_eq!(
            order,
            [
                ("c".into(), true),
                ("b".into(), false),
                ("a".into(), false),
                ("n".into(), false)
            ]
        );
    }

    #[test]
    fn spread_and_stacked_again_the_cards_move_from_where_they_showed() {
        let (a, b, c) = (notification("a"), notification("b"), notification("c"));
        let heights: HashMap<String, f32> = [("a".into(), 80.), ("b".into(), 60.), ("c".into(), 70.)].into();
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a, &b, &c], 3, false, &heights, t0);
        let t1 = t0 + SETTLED;
        let top = |motion: &Motion, id: &str, at: Instant| {
            let card = motion.card(id).unwrap();
            card.place + card.pose(at).y
        };
        let before = top(&motion, "c", t1);
        assert_eq!(before, 24.);

        // Spread, each card's place is under those above it, and it moves there from where it showed.
        motion.update(&[&a, &b, &c], 3, true, &heights, t1);
        assert_eq!(motion.card("c").unwrap().place, 80. + 8. + 60. + 8.);
        assert!((top(&motion, "c", t1) - before).abs() < 1e-3);
        assert!(motion.is_moving(t1 + Duration::from_millis(100)));
        let t2 = t1 + SETTLED;
        assert_eq!(top(&motion, "c", t2), 156.);
        assert_eq!(motion.card("c").unwrap().pose(t2).scale, 1.);

        // Midway back to the stack, it moves on from where it is.
        motion.update(&[&a, &b, &c], 3, false, &heights, t2);
        let mid = t2 + Duration::from_millis(50);
        let midway = top(&motion, "c", mid);
        assert!(midway < 156. && midway > 24., "{midway}");
        motion.update(&[&a, &b, &c], 3, true, &heights, mid);
        assert!((top(&motion, "c", mid) - midway).abs() < 1e-3);
        assert_eq!(top(&motion, "c", mid + SETTLED), 156.);
    }

    #[test]
    fn a_card_not_measured_yet_takes_no_room_and_those_under_it_move_once_it_is() {
        let (a, b, c) = (notification("a"), notification("b"), notification("c"));
        let mut heights: HashMap<String, f32> = [("a".into(), 80.)].into();
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a, &b, &c], 3, true, &heights, t0);
        let t1 = t0 + SETTLED;
        motion.update(&[&a, &b, &c], 3, true, &heights, t1);
        let laid = |motion: &Motion| ["a", "b", "c"].map(|id| motion.card(id).unwrap().laid);
        assert_eq!(laid(&motion), [true, false, false]);
        assert_eq!(motion.card("c").unwrap().place, 88.);
        assert!(!motion.is_moving(t1));

        // Measured, the second is laid in the column, and the third moves down from where it showed.
        heights.insert("b".into(), 60.);
        motion.update(&[&a, &b, &c], 3, true, &heights, t1);
        assert_eq!(laid(&motion), [true, true, false]);
        let c = motion.card("c").unwrap();
        assert_eq!((c.place, c.place + c.pose(t1).y), (156., 88.));
        assert_eq!(c.rest().y, 0.);
    }

    #[test]
    fn a_card_moved_by_one_above_it_growing_is_just_there() {
        let (a, b) = (notification("a"), notification("b"));
        let mut heights: HashMap<String, f32> = [("a".into(), 80.), ("b".into(), 60.)].into();
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a, &b], 2, true, &heights, t0);
        let t1 = t0 + SETTLED;
        motion.update(&[&a, &b], 2, true, &heights, t1);
        heights.insert("a".into(), 95.);
        motion.update(&[&a, &b], 2, true, &heights, t1);
        let b = motion.card("b").unwrap();
        assert_eq!((b.place, b.pose(t1).y), (103., 0.));
        assert!(!motion.is_moving(t1));
    }

    #[test]
    fn a_card_let_go_slowly_stays_and_one_dragged_back_past_its_start_returns() {
        let a = notification("a");
        let t0 = Instant::now();
        let mut motion = Motion::default();
        motion.update(&[&a], 1, false, &HashMap::new(), t0);
        let t1 = t0 + SETTLED;
        assert_eq!(motion.hold("a", t1), Some(0.));
        motion.drag("a", 40., t1);
        motion.throw("a", 0., t1);
        assert_eq!(motion.card("a").unwrap().pose(t1 + SETTLED).x, 40.);
        assert!(!motion.is_moving(t1));

        // Pressed again where it was left, dragged out to the left and let go, it springs back to the start.
        assert_eq!(motion.hold("a", t1), Some(40.));
        motion.drag("a", -7., t1);
        motion.throw("a", 0., t1);
        assert!(motion.is_moving(t1 + Duration::from_millis(100)));
        assert_eq!(motion.card("a").unwrap().pose(t1 + SETTLED).x, 0.);

        // Thrown hard, it stops at the end of its constraints.
        let t2 = t1 + SETTLED;
        motion.hold("a", t2);
        motion.throw("a", 2000., t2);
        assert_eq!(motion.card("a").unwrap().rest().x, DRAG_LIMIT);

        // A card going out is not dragged.
        motion.update(&[], 0, false, &HashMap::new(), t1);
        assert_eq!(motion.hold("a", t1), None);
    }

    #[test]
    fn tab_goes_through_the_button_and_each_card_and_its_x_then_leaves() {
        let all = targets(["a", "b"], 4, false);
        assert_eq!(
            all,
            [
                Target::Toggle,
                Target::Open("a".into()),
                Target::Dismiss("a".into()),
                Target::Open("b".into()),
                Target::Dismiss("b".into()),
            ]
        );
        assert_eq!(step(&all, None, false), Some(Target::Toggle));
        assert_eq!(step(&all, Some(&Target::Toggle), false), Some(Target::Open("a".into())));
        assert_eq!(step(&all, Some(&Target::Dismiss("b".into())), false), None);
        assert_eq!(step(&all, None, true), Some(Target::Dismiss("b".into())));
        assert_eq!(step(&all, Some(&Target::Toggle), true), None);
        // A card that went away is as if none were reached.
        assert_eq!(step(&all, Some(&Target::Open("z".into())), false), Some(Target::Toggle));

        // One card has no button to spread them.
        assert_eq!(targets(["a"], 1, false)[0], Target::Open("a".into()));
        // 「すべて既読」 comes first, before 「すべて表示」, once there is a notification to read.
        assert_eq!(targets(["a", "b"], 2, true)[..2], [Target::ReadAll, Target::Toggle]);
        assert_eq!(
            targets(["a"], 1, true)[..2],
            [Target::ReadAll, Target::Open("a".into())]
        );
        assert!(targets([], 0, true).is_empty());
        assert_eq!(step(&[], None, false), None);
    }
}
