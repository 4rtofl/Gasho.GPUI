// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! easyui's Stepper, as gasho-web's `components/ui/stepper.tsx` draws it (4rtofl/Gasho.Epic#702): the steps an agent wrote for its work, a circle for each (done, the one now, one to come)
//! on a line down the left, the line filled under the steps done. The ring of the step now moves to the next one, a
//! step done draws its check, the line fills, and a step's row opens and closes what is under it (its tool calls);
//! where the OS asks for less motion, at once. Only the vertical form is kept, as gasho-web's.
//!
//! What the steps say is told by [`Step`]; which are open, and where the ring was, is kept by the card it is in
//! ([`StepperState`]).

use crate::ui::theme::rgb;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::{CubicBezier, Spring, Tween, ease};
use gpui::{
    AnyElement, App, ClickEvent, Div, FontWeight, SharedString, Transformation, Window, div, prelude::*, px, radians,
    relative,
};

use super::anim::{GroupHoverExt, HoverColorsExt, Slots, Timing, TransitionExt, mix_oklab, part_height};
use super::detail::{chat_px, place};
use super::icons::icon;
use super::theme::*;

/// `{ type: "spring", stiffness: 420, damping: 34, mass: 0.8 }`: the ring as it moves, and a step's calls as they open
/// and close.
pub(super) const SPRING: Spring = Spring::new(420., 34., 0.8);
/// `fill`: the line under a step as it is filled (`duration: 0.35, ease: [0.32, 0.72, 0, 1]`).
const FILL: Tween = Tween::new(350, CubicBezier::new(0.32, 0.72, 0., 1.));
/// `transition-colors duration-300`: a circle's and a title's colors.
const COLORS: Tween = Tween::new(300, ease::TAILWIND);
/// The chevron, as it turns (`{ duration: 0.2 }`, framer-motion's tween: `easeInOut`).
const CHEVRON: Tween = Tween::new(200, ease::FRAMER_EASE_IN_OUT);
/// The check, as it is drawn: after 80ms, in 300ms `easeOut`, run on a line of their whole time.
const CHECK_DELAY_MS: f32 = 80.;
const CHECK_MS: f32 = 300.;
const CHECKING: Tween = Tween::new(380, CubicBezier::new(0., 0., 1., 1.));
/// How long a step's calls take to close: they are drawn until then.
pub(super) fn closing_time() -> std::time::Duration {
    SPRING.settle_time(1.) + std::time::Duration::from_millis(50)
}

/// A step's state: done, the one now, or one to come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StepState {
    Complete,
    Current,
    Upcoming,
}

/// What a press of a step's row does (`onOpenChange`).
pub(super) type Toggle = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What a step's row opens and closes (`content`, `open`, `onOpenChange`).
pub(super) struct Opens {
    pub(super) open: bool,
    /// What it holds, made only while it is open or closing.
    pub(super) content: Option<AnyElement>,
    pub(super) toggle: Toggle,
}

/// A step (`StepperStep`).
pub(super) struct Step {
    /// What it is known by among the steps, which keeps its own moves.
    pub(super) key: String,
    pub(super) title: SharedString,
    pub(super) state: StepState,
    /// Under the title: what the step did, or how it goes.
    pub(super) description: Option<AnyElement>,
    /// None, and the row is no button.
    pub(super) opens: Option<Opens>,
}

/// What a card keeps of its Stepper.
#[derive(Debug, Default)]
pub(super) struct StepperState {
    /// Its steps open, by their keys, and when the others were last closed.
    pub(super) open: HashSet<String>,
    pub(super) closed: HashMap<String, Instant>,
    /// The step now when it was last drawn, and the tops of the steps as they were last laid out, from the first's:
    /// where the ring moves from.
    current: Option<usize>,
    tops: Rc<RefCell<Vec<f32>>>,
    /// It was drawn before: the steps done as it is first drawn do not draw their checks (`ready`).
    drawn: bool,
    /// The steps done as it was last drawn: only a step done since draws its check, so that one done while it was not
    /// drawn (on another page) shows its check whole, as gasho-web's Stepper drawn anew.
    done: HashSet<String>,
}

impl StepperState {
    /// It is not drawn: as it is drawn again, it is drawn as at first.
    pub(super) fn forget(&mut self) {
        self.current = None;
        self.drawn = false;
    }

    pub(super) fn toggle(&mut self, key: &str, now: Instant) {
        if self.open.remove(key) {
            self.closed.insert(key.to_owned(), now);
        } else {
            self.open.insert(key.to_owned());
        }
    }

    /// Whether the step `key` is drawn open: open, or closing at `now`.
    pub(super) fn drawn_open(&self, key: &str, now: Instant) -> bool {
        self.open.contains(key)
            || (self.closed.get(key)).is_some_and(|at| now.saturating_duration_since(*at) < closing_time())
    }
}

/// How far across the check is drawn, of its 24 (`pathLength` `along` of the way): from its left end to its right
/// one, which it goes right all the way to, a round end 1.5 wide past each.
fn check_reach(along: f32) -> f32 {
    const DOWN: f32 = 4.5 * std::f32::consts::SQRT_2;
    const UP: f32 = 9.5 * std::f32::consts::SQRT_2;
    if along <= 0. {
        return 0.;
    }
    let way = along * (DOWN + UP);
    let x = if way <= DOWN {
        5. + way / std::f32::consts::SQRT_2
    } else {
        9.5 + (way - DOWN) / std::f32::consts::SQRT_2
    };
    x + 1.5
}

/// The part of the check drawn `along` its 380ms (`initial={{ pathLength: 0 }}`, 0.3s `easeOut` after 0.08s).
fn checked(along: f32) -> f32 {
    let ms = along * (CHECK_DELAY_MS + CHECK_MS);
    if ms <= CHECK_DELAY_MS {
        0.
    } else {
        ease::FRAMER_EASE_OUT.at((ms - CHECK_DELAY_MS) / CHECK_MS)
    }
}

fn or_at_once(timing: impl Into<Timing>, reduced: bool) -> Timing {
    if reduced {
        Timing::Tween(Tween::TRANSITION.lasting(0))
    } else {
        timing.into()
    }
}

/// The Stepper of `steps`, known by `id` (`Stepper`, `flex flex-col`). `reduced`: the OS asks for less motion.
pub(super) fn stepper(id: &str, steps: Vec<Step>, state: &mut StepperState, reduced: bool, scale: f32) -> Div {
    let last = steps.len().saturating_sub(1);
    let current = steps.iter().position(|s| s.state == StepState::Current);
    // `layoutId`: the ring set off from the step now before, as far up or down as that was laid out from this one.
    let ring_from = match (state.current, current) {
        (Some(before), Some(now)) if before != now && !reduced => {
            let tops = state.tops.borrow();
            tops.get(before).zip(tops.get(now)).map(|(before, now)| before - now)
        }
        _ => None,
    };
    let ready = state.drawn;
    let done = (steps.iter())
        .filter(|s| s.state == StepState::Complete)
        .map(|s| s.key.clone())
        .collect();
    let was_done = std::mem::replace(&mut state.done, done);
    state.current = current;
    state.drawn = true;
    let tops = state.tops.clone();
    div()
        .flex()
        .flex_col()
        .on_children_prepainted(move |bounds, _, _| {
            let first = bounds.first().map(|b| b.top());
            *tops.borrow_mut() = (bounds.iter())
                .map(|b| first.map_or(0., |first| f32::from(b.top() - first)))
                .collect();
        })
        .children(steps.into_iter().enumerate().map(|(i, step)| {
            let key = format!("{id}-{}", step.key);
            let checks = ready && !reduced && !was_done.contains(&step.key);
            item(
                &key,
                i,
                step,
                i == last,
                ring_from.filter(|_| Some(i) == current),
                checks,
                reduced,
                scale,
            )
        }))
}

/// A step (`li`, `relative pb-[22px] last:pb-0`): its circle and its title on a row, what the row opens under them,
/// and the line down to the next.
#[allow(clippy::too_many_arguments)]
fn item(
    key: &str,
    i: usize,
    step: Step,
    last: bool,
    ring_from: Option<f32>,
    checks: bool,
    reduced: bool,
    scale: f32,
) -> Div {
    let Step {
        title,
        state,
        description,
        opens,
        ..
    } = step;
    let complete = state == StepState::Complete;
    let upcoming = state == StepState::Upcoming;
    let indicator = indicator(key, i, state, ring_from, checks, reduced, scale);
    let shown = title.clone();
    let text = div()
        .flex()
        .flex_1()
        .min_w_0()
        .flex_col()
        .pt(px(3.))
        .child(
            div()
                .debug_selector(|| "step-title".into())
                .text_size(chat_px(14., scale))
                .line_height(relative(1.5))
                .when(!upcoming, |b| b.font_weight(FontWeight::MEDIUM))
                .map(|title| {
                    if opens.is_none() {
                        return title.child(shown);
                    }
                    // `group-hover:underline`.
                    title.child(
                        div()
                            .group_hover_now(SharedString::from(format!("step-row-{key}")), |s| s.underline())
                            .child(shown),
                    )
                })
                .with_transition(
                    SharedString::from(format!("step-title-{key}")),
                    f32::from(u8::from(upcoming)),
                    or_at_once(Timing::Css(COLORS), reduced),
                    |title, upcoming| title.text_color(mix_oklab(FOREGROUND().into(), MUTED_FG().into(), upcoming)),
                ),
        )
        .children(description);
    let (row, content) = match opens {
        Some(Opens { open, content, toggle }) => {
            let row = div()
                .id(SharedString::from(format!("step-row-{key}")))
                .debug_selector(move || format!("step-row-{i}"))
                .cursor_pointer()
                .on_click(toggle)
                .flex()
                .w_full()
                .items_start()
                .gap_3()
                .rounded(px(RADIUS_LG))
                .child(indicator)
                .child(text)
                .child(div().mt_2().flex_none().child(
                    icon("chevron-down", 14., alpha(MUTED_FG(), 0xcc)).with_transition(
                        SharedString::from(format!("step-chevron-{key}")),
                        if open { 180. } else { 0. },
                        or_at_once(Timing::Tween(CHEVRON), reduced),
                        |chevron, degrees| {
                            chevron.with_transformation(Transformation::rotate(radians(degrees.to_radians())))
                        },
                    ),
                ))
                .hover_group(SharedString::from(format!("step-row-{key}")))
                .into_any_element();
            // `AnimatePresence initial={false}`: open as it is first drawn, at once.
            let content = Cell::new(content);
            let drawer = div().flex().flex_col().with_transition(
                SharedString::from(format!("step-open-{key}")),
                if open { 1. } else { 0. },
                or_at_once(SPRING, reduced),
                move |fold, part| {
                    let Some(content) = content.take().filter(|_| part > 0.) else {
                        return fold;
                    };
                    fold.opacity(part)
                        .pl_10()
                        .child(part_height("height", part, div().pt_2().child(content)))
                },
            );
            (row, Some(drawer))
        }
        None => (
            div()
                .flex()
                .items_start()
                .gap_3()
                .child(indicator)
                .child(text)
                .into_any_element(),
            None,
        ),
    };
    let named = match state {
        StepState::Complete => "complete",
        StepState::Current => "current",
        StepState::Upcoming => "upcoming",
    };
    div()
        .debug_selector(move || format!("step-{i}-{named}"))
        .relative()
        .when(!last, |b| b.pb(px(22.)))
        .child(row)
        .children(content)
        // `absolute top-[34px] bottom-1 left-[13.5px] w-px overflow-hidden bg-border`, filled from its top once the
        // step is done (`initial={false}`).
        .when(!last, |b| {
            b.child(
                div()
                    .debug_selector(move || format!("step-line-{i}"))
                    .absolute()
                    .top(px(34.))
                    .bottom_1()
                    .left(px(13.5))
                    .w(px(1.))
                    .overflow_hidden()
                    .bg(border())
                    .child(
                        div()
                            .debug_selector(move || format!("step-line-fill-{i}"))
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .bg(FOREGROUND())
                            .with_transition(
                                SharedString::from(format!("step-line-{key}")),
                                f32::from(u8::from(complete)),
                                or_at_once(Timing::Tween(FILL), reduced),
                                |fill, filled| fill.h(relative(filled)),
                            ),
                    ),
            )
        })
}

/// A step's circle (`size-7 rounded-full border text-xs font-medium tabular-nums`): its number, or its check once it
/// is done, drawn from its left end when it `checks`; the ring around the step now.
#[allow(clippy::too_many_arguments)]
fn indicator(
    key: &str,
    i: usize,
    state: StepState,
    ring_from: Option<f32>,
    checks: bool,
    reduced: bool,
    scale: f32,
) -> AnyElement {
    let complete = state == StepState::Complete;
    let upcoming = state == StepState::Upcoming;
    let mark = if complete {
        // The course is kept from its first frame on, where it enters.
        let drawn = div().relative().flex_none().size(px(14.)).with_transition(
            SharedString::from(format!("step-check-{key}")),
            1.,
            Timing::Tween(CHECKING),
            move |slot, along| {
                let reach = check_reach(checked(along)) * 14. / 24.;
                slot.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .debug_selector(move || format!("step-check-{i}"))
                        .h(px(14.))
                        .w(px(reach.min(14.)))
                        .overflow_hidden()
                        .child(icon("step-check", 14., BACKGROUND())),
                )
            },
        );
        if checks {
            drawn.entering([0.], [Timing::Tween(CHECKING)]).into_any_element()
        } else {
            drawn.into_any_element()
        }
    } else {
        div().child(SharedString::from((i + 1).to_string())).into_any_element()
    };
    let ring = (state == StepState::Current).then(|| {
        let ring = div()
            .debug_selector(|| "step-ring".into())
            .absolute()
            .left(px(-5.))
            .right(px(-5.))
            .rounded_full()
            .border_1()
            .border_color(alpha(FOREGROUND(), 0x40));
        let moving = ring.with_transition(
            SharedString::from(format!("step-ring-{key}")),
            0.,
            or_at_once(SPRING, reduced),
            |ring, off| ring.top(px(-5. + off)).bottom(px(-5. - off)),
        );
        match ring_from {
            Some(from) => moving.entering([from], [Timing::Spring(SPRING)]),
            None => moving,
        }
    });
    div()
        .debug_selector(move || format!("step-indicator-{i}"))
        .relative()
        .flex_none()
        .size(px(28.))
        .rounded_full()
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .tw_text_xs_by(scale)
        .font_weight(FontWeight::MEDIUM)
        .tabular_nums()
        .children(ring)
        .child(mark)
        .with_transitions(
            SharedString::from(format!("step-indicator-{key}")),
            [f32::from(u8::from(complete)), f32::from(u8::from(upcoming))],
            [or_at_once(Timing::Css(COLORS), reduced); 2],
            |circle, [complete, upcoming]| {
                let foreground = FOREGROUND().into();
                let background = BACKGROUND().into();
                circle
                    .border_color(mix_oklab(foreground, border().into(), upcoming))
                    .bg(mix_oklab(background, foreground, complete))
                    .text_color(mix_oklab(
                        mix_oklab(foreground, background, complete),
                        MUTED_FG().into(),
                        upcoming,
                    ))
            },
        )
        .into_any_element()
}

/// The small ring that turns while a step's tool runs (`ProgressRing`, `size-3.5 animate-spin`); still where the OS
/// asks for less motion.
pub(super) fn progress_ring(id: impl Into<gpui::ElementId>, layer: Option<&Slots>) -> Div {
    div()
        .debug_selector(|| "progress-ring".into())
        .relative()
        .flex_none()
        .size(px(14.))
        .child(icon("progress-ring", 14., border()))
        .child(div().absolute().top_0().left_0().child(place(
            super::anim::spinner(id, "progress-ring-arc", 14., rgb(EMERALD_400)).reduced_to(0.),
            layer,
        )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_is_drawn_from_its_left_end_to_its_right_one() {
        assert_eq!(check_reach(0.), 0.);
        let down = 4.5 * std::f32::consts::SQRT_2;
        let up = 9.5 * std::f32::consts::SQRT_2;
        assert!((check_reach(down / (down + up)) - 11.).abs() < 1e-4, "at its corner");
        assert!((check_reach(1.) - 20.5).abs() < 1e-4);
        // Nothing for the first 80ms, then all of it by 380ms.
        assert_eq!(checked(80. / 380.), 0.);
        assert!(checked(0.5) > 0.);
        assert_eq!(checked(1.), 1.);
    }
}
