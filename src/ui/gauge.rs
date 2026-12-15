// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a picker of a few steps is made of: a step's name and what it does, and what is done with the one picked.

use std::rc::Rc;

use gpui::{App, SharedString, Window};

/// What is done with the step picked, by its index.
pub(super) type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A step of a gauge: its name, and what it does.
pub(super) struct GaugeStep {
    pub(super) name: SharedString,
    pub(super) description: SharedString,
}
