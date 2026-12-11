//! The home's notifications as gasho-web's `components/ui/notification-stack.tsx` shows them: the first three stacked,
//! each behind the one before it a little lower and narrower, or all of them one under another once 「すべて表示」 is
//! pressed. A card dragged to the right is read; one pressed without moving opens its session. Tab and Shift+Tab go
//! between the button, the cards and their ×, as a browser goes between them, and Enter or Space presses the one reached.

/// The cards shown while stacked (`maxVisible`).
pub const MAX_STACKED: usize = 3;
/// How much lower each card behind lies (`index * 12`).
pub const STACK_OFFSET: f32 = 12.;
/// How much narrower each card behind is, of the whole width (`1 - index * 0.04`).
pub const STACK_SCALE: f32 = 0.04;
/// How far the pointer moves before a press becomes a drag (framer-motion's `distanceThreshold`).
pub const DRAG_DISTANCE: f32 = 3.;
/// How far to the right a card is dragged to be read (`info.offset.x > 60`).
pub const DISMISS_DISTANCE: f32 = 60.;
/// How far a card follows the pointer to the right (`dragConstraints`: 0 to 100); past it, and to the left, it follows
/// by framer-motion's default elasticity.
pub const DRAG_LIMIT: f32 = 100.;
const ELASTIC: f32 = 0.35;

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
    /// Released far enough to the right: the card is being read, and stays where it was left until it goes.
    pub released: bool,
}

impl Drag {
    pub fn new(id: impl Into<String>, at: (f32, f32)) -> Self {
        Drag {
            id: id.into(),
            from: at,
            to: at,
            released: false,
        }
    }

    /// Whether the pointer moved far enough for the press to be a drag, and not a click.
    pub fn moved(&self) -> bool {
        moved(self.from, self.to)
    }

    /// How far to the right the card is drawn.
    pub fn offset(&self) -> f32 {
        let dx = self.to.0 - self.from.0;
        if dx < 0. {
            dx * ELASTIC
        } else if dx > DRAG_LIMIT {
            DRAG_LIMIT + (dx - DRAG_LIMIT) * ELASTIC
        } else {
            dx
        }
    }

    /// Whether the card, released here, is read.
    pub fn dismisses(&self) -> bool {
        self.to.0 - self.from.0 > DISMISS_DISTANCE
    }
}

/// Whether a press at `from` released at `to` moved far enough to be a drag: then it does not open the card.
pub fn moved(from: (f32, f32), to: (f32, f32)) -> bool {
    (to.0 - from.0).hypot(to.1 - from.1) >= DRAG_DISTANCE
}

/// What Tab reaches in the notifications, in the order of gasho-web's page.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// 「すべて表示」 or 「重ねる」.
    Toggle,
    /// The card itself: Enter opens its session.
    Open(String),
    /// Its ×: Enter reads it.
    Dismiss(String),
}

/// The targets of the cards shown, by their ids.
pub fn targets<'a>(shown: impl IntoIterator<Item = &'a str>, total: usize) -> Vec<Target> {
    let mut targets = vec![];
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
        let mut drag = Drag::new("n1", (10., 10.));
        drag.to = (12., 11.);
        assert!(!drag.moved());
        drag.to = (13., 10.);
        assert!(drag.moved());

        drag.to = (70., 10.);
        assert_eq!(drag.offset(), 60.);
        assert!(!drag.dismisses());
        drag.to = (71., 10.);
        assert!(drag.dismisses());

        // Past its limit, and to the left, it follows by a part of the way.
        drag.to = (130., 10.);
        assert_eq!(drag.offset(), 107.);
        drag.to = (-10., 10.);
        assert_eq!(drag.offset(), -7.);
        assert!(!drag.dismisses());
    }

    #[test]
    fn tab_goes_through_the_button_and_each_card_and_its_x_then_leaves() {
        let all = targets(["a", "b"], 4);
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
        assert_eq!(targets(["a"], 1)[0], Target::Open("a".into()));
        assert_eq!(step(&[], None, false), None);
    }
}
