// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

#[cfg(feature = "just-chat")]
use gasho_gpui::plugin::{PluginInfo, installed_builtin};

#[cfg(feature = "just-chat")]
use super::Route;

pub(super) trait Plugin {
    fn id(&self) -> &'static str;
    fn api(&self) -> &'static str;
    /// Its own screen; none for one that only adds to other screens.
    #[cfg(feature = "just-chat")]
    fn route(&self) -> Option<Route>;
}

impl dyn Plugin {
    #[cfg(feature = "just-chat")]
    pub(super) fn installed<'a>(&self, infos: &'a [PluginInfo]) -> Option<&'a PluginInfo> {
        installed_builtin(infos, self.id(), self.api()).ok()
    }
}

#[cfg(feature = "just-chat")]
impl Plugin for gasho_gpui_just_chat::JustChat {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn api(&self) -> &'static str {
        Self::API
    }

    fn route(&self) -> Option<Route> {
        Some(Route::JustChat)
    }
}

/// The test of the terminal component (4rtofl/Gasho.GPUI#116): opens the terminal of the session's folder from the
/// session's header. Its manifest, for gasho-hub, is `plugins/gpui-terminal-test`.
pub(super) struct TerminalTest;

impl Plugin for TerminalTest {
    fn id(&self) -> &'static str {
        "gpui-terminal-test"
    }

    /// The plugin API the permission `terminal` came with.
    fn api(&self) -> &'static str {
        "1.22"
    }

    #[cfg(feature = "just-chat")]
    fn route(&self) -> Option<Route> {
        None
    }
}

#[cfg(feature = "just-chat")]
pub(super) const JUST_CHAT: &dyn Plugin = &gasho_gpui_just_chat::JustChat;

pub(super) const TERMINAL_TEST: &dyn Plugin = &TerminalTest;

#[cfg(feature = "just-chat")]
pub(super) const REGISTERED: &[&dyn Plugin] = &[JUST_CHAT, TERMINAL_TEST];

/// Whether this app draws what the plugin `id` adds to the screens itself (in place of its web part).
pub(super) fn is_builtin(id: &str) -> bool {
    #[cfg(feature = "just-chat")]
    if id == gasho_gpui_just_chat::JustChat::ID {
        return true;
    }
    id == TERMINAL_TEST.id()
}
