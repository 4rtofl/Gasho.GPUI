// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a device used by touch, an iPhone, asks of the screens (4rtofl/Gasho.Epic#1662, the trial feature touch).
//! Whether the app is on one is decided in [`on`] alone.

#[cfg(test)]
use std::cell::Cell;

#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod tests;

#[cfg(test)]
thread_local! {
    static TEST_ON: Cell<bool> = const { Cell::new(false) };
}

/// Draws this test's windows as on a device used by touch ([`on`]) or not: gpui's tests draw each window on the thread
/// of their test.
#[cfg(all(test, target_os = "linux", feature = "canary"))]
fn set_for_test(on: bool) {
    TEST_ON.with(|cell| cell.set(on));
}
