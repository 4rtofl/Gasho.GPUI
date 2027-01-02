// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No quick setup (4rtofl/Gasho.Epic#2167) where the app has no direct way to this machine's gasho-daemon: on Windows
//! (4rtofl/Gasho.Epic#2169), Android and the web. 「セットアップの方法」 has the server setup alone.

use super::*;

/// Nothing is kept of it.
pub(super) struct Quick {
    _none: (),
}

impl Quick {
    pub(super) fn new(_config: &std::path::Path) -> Self {
        Self { _none: () }
    }

    pub(super) fn show_stopped(&mut self) {}

    pub(super) fn is_shown(&self) -> bool {
        false
    }

    pub(super) fn ends_connected(&self) -> bool {
        false
    }
}

pub(super) fn is_stopped(_config: &std::path::Path) -> bool {
    false
}

pub(super) fn is_laptop() -> bool {
    true
}

impl Setup {
    pub(super) fn quick_way(&self, _: &Context<Self>) -> Option<AnyElement> {
        None
    }

    pub(super) fn own_not_connected(&mut self, _: &mut Context<Self>) {}

    pub(super) fn follow_own(&mut self) {}

    pub(super) fn may_open_own(&self) -> Option<bool> {
        None
    }

    pub(super) fn own_login_title(&self, _: Product) -> Option<String> {
        None
    }

    pub(super) fn own_page(&self, _: &Window, _: &Context<Self>) -> Option<AnyElement> {
        None
    }
}
