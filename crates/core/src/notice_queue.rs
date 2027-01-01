// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The notices shown one under the other, the newest last: each goes at its own deadline, or as it is cancelled, or as
//! newer ones leave no room for it. It is told what time it is, and waits for nothing itself: the caller calls
//! [`NoticeQueue::expire`] at [`NoticeQueue::next_deadline`].
//!
//! A notice pushed is handed back once, by whichever of [`NoticeQueue::push`], [`NoticeQueue::expire`] and
//! [`NoticeQueue::cancel`] takes it out, so that what is to be done as it goes is neither missed nor done twice.

use web_time::Instant;

/// Which notice of a [`NoticeQueue`]: a number no later one of the queue takes, even once this one is gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoticeId(u64);

/// What [`NoticeQueue::push`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pushed<T> {
    pub id: NoticeId,
    /// The oldest notice, which there was no more room for.
    pub dropped: Option<T>,
}

#[derive(Debug, Clone)]
struct Shown<T> {
    id: NoticeId,
    notice: T,
    deadline: Option<Instant>,
}

impl<T> Shown<T> {
    fn is_due(&self, now: Instant) -> bool {
        self.deadline.is_some_and(|deadline| deadline <= now)
    }
}

/// The notices shown, `most` of them at most.
#[derive(Debug, Clone)]
pub struct NoticeQueue<T> {
    most: usize,
    /// How many were ever pushed, which numbers the next.
    pushed: u64,
    shown: Vec<Shown<T>>,
}

impl<T> NoticeQueue<T> {
    pub fn new(most: usize) -> Self {
        Self {
            most,
            pushed: 0,
            shown: Vec::new(),
        }
    }

    /// Shows `notice` until `deadline`, or, without one, until it is cancelled or dropped.
    pub fn push(&mut self, notice: T, deadline: Option<Instant>) -> Pushed<T> {
        let id = NoticeId(self.pushed);
        self.pushed += 1;
        self.shown.push(Shown { id, notice, deadline });
        let dropped = (self.shown.len() > self.most).then(|| self.shown.remove(0).notice);
        Pushed { id, dropped }
    }

    /// Those shown, the oldest first.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (NoticeId, &T)> {
        self.shown.iter().map(|shown| (shown.id, &shown.notice))
    }

    /// When the next of them ends, if any does by itself.
    pub fn next_deadline(&self) -> Option<Instant> {
        self.shown.iter().filter_map(|shown| shown.deadline).min()
    }

    /// Those whose deadlines have come at `now`, the oldest first: [`Self::expire`] takes them out, but for one given
    /// another ([`Self::set_deadline`]) meanwhile.
    pub fn due(&self, now: Instant) -> impl Iterator<Item = NoticeId> {
        (self.shown.iter())
            .filter(move |shown| shown.is_due(now))
            .map(|shown| shown.id)
    }

    /// Takes out those whose deadlines have come at `now`, the oldest first.
    pub fn expire(&mut self, now: Instant) -> Vec<T> {
        self.shown
            .extract_if(.., |shown| shown.is_due(now))
            .map(|shown| shown.notice)
            .collect()
    }

    /// Takes `id` out before its deadline. `None`: it is gone already.
    pub fn cancel(&mut self, id: NoticeId) -> Option<T> {
        let at = self.shown.iter().position(|shown| shown.id == id)?;
        Some(self.shown.remove(at).notice)
    }

    /// Gives `id` another deadline, or none, as while it is pointed at. Whether it is still shown.
    pub fn set_deadline(&mut self, id: NoticeId, deadline: Option<Instant>) -> bool {
        let shown = self.shown.iter_mut().find(|shown| shown.id == id);
        shown.map(|shown| shown.deadline = deadline).is_some()
    }
}
