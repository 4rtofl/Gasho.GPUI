// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screens show, changed apart from what the change leaves to do: the [`Reducer`] of a domain gives the next
//! state and the effects, and an [`EffectExecutor`] does them (4rtofl/Gasho.Epic#1875).
//!
//! A reducer sends nothing, waits for nothing and reads no clock. What an effect brings comes back to it as an input
//! like any other.

use std::collections::VecDeque;

pub mod conversation;
pub mod machines;

/// The state of one domain.
pub trait Reducer: Sized {
    type Input;
    /// What is to be done outside the state, as a value.
    type Effect;

    /// The same state and input give the same answer, its texts in the language in use.
    fn reduce(self, input: Self::Input) -> Next<Self, Self::Effect>;
}

/// What an input leads to.
#[derive(Debug, Clone, PartialEq)]
#[must_use]
pub struct Next<S, E> {
    pub state: S,
    /// To be done in this order.
    pub effects: Vec<E>,
}

impl<S, E> Next<S, E> {
    pub fn new(state: S, effects: Vec<E>) -> Self {
        Self { state, effects }
    }

    /// `state`, with nothing to be done.
    pub fn state(state: S) -> Self {
        Self::new(state, Vec::new())
    }
}

/// Does what the reducer `R` leaves to do: the one place that talks to gasho-hub, or to the window.
pub trait EffectExecutor<R: Reducer> {
    /// Does `effect`, or begins it, without waiting. Returns the input it leads to when that is known at once, as of a
    /// message that could not be sent; what is known later comes as an input of its own.
    fn execute(&mut self, effect: R::Effect) -> Option<R::Input>;
}

/// Takes `input` in and has `executor` do what it leaves to do, then the same with each input that leads to. Returns the
/// state they all come to.
#[must_use]
pub fn run<R: Reducer>(mut state: R, input: R::Input, executor: &mut impl EffectExecutor<R>) -> R {
    let mut inputs = VecDeque::from([input]);
    while let Some(input) = inputs.pop_front() {
        let next = state.reduce(input);
        state = next.state;
        inputs.extend(next.effects.into_iter().filter_map(|effect| executor.execute(effect)));
    }
    state
}
