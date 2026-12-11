//! The time a screen is drawn at, and when the first of the times it shows reads otherwise: the screen is drawn again
//! then, rather than at each tick.

use std::cell::Cell;

use gasho_gpui::usage::{relative_time, relative_time_changes};

pub(super) struct Clock {
    pub(super) now: f64,
    pub(super) changes: Cell<f64>,
}

impl Clock {
    pub(super) fn new(now: f64) -> Self {
        Self {
            now,
            changes: Cell::new(f64::INFINITY),
        }
    }

    pub(super) fn changes_at(&self, at: f64) {
        self.changes.set(self.changes.get().min(at));
    }

    pub(super) fn relative(&self, at: f64) -> String {
        self.changes_at(relative_time_changes(at, self.now));
        relative_time(at, self.now)
    }
}
