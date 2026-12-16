// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! The steps an agent wrote for its work (4rtofl/Gasho.Epic#702): egpui's `Stepper`, vertical, as gasho-web's
//! `components/ui/stepper.tsx` draws it: a circle for each (done, the one now, one to come) on a line down the left, the
//! line filled under the steps done; a step's row opens and closes what is under it (its tool calls); where the OS asks
//! for less motion, at once.
//!
//! What the steps say is told by [`Step`]; which are open is kept by the card it is in ([`StepperState`]).

use crate::ui::theme::rgb;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::time::Instant;

pub(super) use egpui::StepState;
use egpui::{Stepper, StepperColors, StepperOrientation};
use gasho_gpui::motion::Spring;
use gpui::{AnyElement, App, Div, Empty, SharedString, Window, div, prelude::*, px};

use super::anim::Slots;
use super::detail::place;
use super::icons::icon;
use super::theme::*;

/// The spring by which a step's calls open and close (egpui's own: `stiffness: 420, damping: 34, mass: 0.8`).
const SPRING: Spring = Spring::new(420., 34., 0.8);

/// How long a step's calls take to close: they are drawn until then.
pub(super) fn closing_time() -> std::time::Duration {
    SPRING.settle_time(1.) + std::time::Duration::from_millis(50)
}

/// What a press of a step's row does (`onOpenChange`), as `Context::listener` gives it.
pub(super) type Toggle = Box<dyn Fn(&(), &mut Window, &mut App)>;

/// What a step's row opens and closes (`content`, `open`, `onOpenChange`).
pub(super) struct Opens {
    pub(super) open: bool,
    /// What it holds, made only while it is open or closing.
    pub(super) content: Option<AnyElement>,
    pub(super) toggle: Toggle,
}

/// A step (`StepperStep`).
pub(super) struct Step {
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
}

impl StepperState {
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

/// The Stepper of `steps`, known by `id`. `reduced`: the OS asks for less motion.
pub(super) fn stepper(id: &str, steps: Vec<Step>, reduced: bool, scale: f32) -> Stepper {
    let mut toggles = Vec::with_capacity(steps.len());
    let steps: Vec<egpui::Step> = (steps.into_iter())
        .map(|step| {
            let mut drawn = egpui::Step::new(step.title).state(step.state);
            if let Some(description) = step.description {
                drawn = drawn.description_element(once(description));
            }
            let Some(Opens { open, content, toggle }) = step.opens else {
                toggles.push(None);
                return drawn;
            };
            toggles.push(Some(toggle));
            drawn.content(open, once(content.unwrap_or_else(|| Empty.into_any_element())))
        })
        .collect();
    Stepper::new(SharedString::from(id.to_owned()))
        .orientation(StepperOrientation::Vertical)
        .steps(steps)
        .on_toggle(move |&i, window, cx| {
            if let Some(Some(toggle)) = toggles.get(i) {
                toggle(&(), window, cx);
            }
        })
        .animated(!reduced)
        .focusable(false)
        .metrics(move |m| {
            m.step_gap = 22.;
            m.title_size = 14. * scale;
            m.title_line_height = 21. * scale;
            m.title_padding_top = 3.;
            m.truncate_title = false;
            m.number_size = 12. * scale;
            // Under a step that opens nothing too: what is under it takes the width.
            m.fill_label = true;
        })
        .colors(colors)
}

fn colors(c: &mut StepperColors) {
    let (foreground, background) = (FOREGROUND().into(), BACKGROUND().into());
    c.ring = alpha(FOREGROUND(), 0x40).into();
    c.complete_border = foreground;
    c.complete_background = foreground;
    c.complete_text = background;
    c.current_border = foreground;
    c.current_background = background;
    c.current_text = foreground;
    c.upcoming_border = border().into();
    c.upcoming_background = background;
    c.upcoming_text = MUTED_FG().into();
    c.title = foreground;
    c.title_upcoming = MUTED_FG().into();
    c.line = border().into();
    c.line_fill = foreground;
    c.chevron = alpha(MUTED_FG(), 0xcc).into();
}

/// `element`, for what egpui builds as it draws, which it does once.
fn once(element: AnyElement) -> impl Fn(&mut Window, &mut App) -> AnyElement {
    let element = Cell::new(Some(element));
    move |_, _| element.take().unwrap_or_else(|| Empty.into_any_element())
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
