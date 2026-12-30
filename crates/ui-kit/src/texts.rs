// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app's texts, for what shows one of them by its id: they are gasho-gpui-core's (its `i18n`), so the screens say
//! here how one is found in the language in use, as they tell gpui's window its direction.

use std::borrow::Cow;
#[cfg(any(test, feature = "test-support"))]
use std::cell::OnceCell;
#[cfg(not(any(test, feature = "test-support")))]
use std::sync::OnceLock;

use gpui::SharedString;

/// Finds a text by its id, in the language in use as it is asked for.
type Find = fn(&str) -> Cow<'static, str>;

// The process's, as the side the screens are read from (reading.rs). Each test has its own: a screen that does not tell
// it is not to be hidden by another that did.
#[cfg(not(any(test, feature = "test-support")))]
static FIND: OnceLock<Find> = OnceLock::new();
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static FIND: OnceCell<Find> = const { OnceCell::new() };
}

/// Finds the texts with `find` from now on. The first one told is kept.
pub fn find_with(find: Find) {
    #[cfg(not(any(test, feature = "test-support")))]
    FIND.get_or_init(|| find);
    #[cfg(any(test, feature = "test-support"))]
    FIND.with(|told| {
        told.get_or_init(|| find);
    });
}

/// The text `id`, or its id until [`find_with`] is told how to find it.
pub(crate) fn text(id: &'static str) -> SharedString {
    #[cfg(not(any(test, feature = "test-support")))]
    let find = FIND.get().copied();
    #[cfg(any(test, feature = "test-support"))]
    let find = FIND.with(|told| told.get().copied());
    find.map_or(Cow::Borrowed(id), |find| find(id)).into()
}
