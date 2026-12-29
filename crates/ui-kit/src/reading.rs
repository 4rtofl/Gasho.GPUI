// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The side the screens are read from (4rtofl/Gasho.Epic#1310), for what points along the line: the language in use is
//! gasho-gpui-core's, so the screens say it here as they tell gpui's window its direction.

// The app draws on one thread, and reads it there: it is the process's. Each test has its own (its own thread), as with
// the colors in use (theme/palette.rs).
#[cfg(not(any(test, feature = "test-support")))]
static FROM_RIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static FROM_RIGHT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Draws what points along the line for screens read from the right from now on, or from the left.
pub fn read_from_right(from_right: bool) {
    #[cfg(not(any(test, feature = "test-support")))]
    FROM_RIGHT.store(from_right, std::sync::atomic::Ordering::Relaxed);
    #[cfg(any(test, feature = "test-support"))]
    FROM_RIGHT.set(from_right);
}

pub(crate) fn from_right() -> bool {
    #[cfg(not(any(test, feature = "test-support")))]
    let from_right = FROM_RIGHT.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(any(test, feature = "test-support"))]
    let from_right = FROM_RIGHT.get();
    from_right
}
