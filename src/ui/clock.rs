// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The time a screen is drawn at, and when the first of the times it shows reads otherwise: the screen is drawn again
//! then, rather than at each tick.

use std::cell::Cell;

use gasho_gpui::local_time;
use gasho_gpui::usage::{relative_time, relative_time_changes};

pub(super) struct Clock {
    pub(super) now: f64,
    pub(super) changes: Cell<f64>,
    /// The system's offset from UTC, in seconds east of it, as it is at `now`.
    offset: i64,
}

impl Clock {
    pub(super) fn new(now: f64) -> Self {
        Self {
            now,
            changes: Cell::new(f64::INFINITY),
            offset: local_time::offset_seconds((now / 1000.) as i64),
        }
    }

    pub(super) fn changes_at(&self, at: f64) {
        self.changes.set(self.changes.get().min(at));
    }

    pub(super) fn relative(&self, at: f64) -> String {
        self.changes_at(relative_time_changes(at, self.now));
        relative_time(at, self.now)
    }

    /// The system's offset from UTC at `now`, in seconds east of it.
    pub(super) fn offset(&self) -> i64 {
        self.offset
    }

    /// The time of day of `at` here: "09:07" (gasho-web's `clockTime`).
    pub(super) fn time_of_day(&self, at: f64) -> String {
        local_time::clock_time(at, self.offset)
    }
}
