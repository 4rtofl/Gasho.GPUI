// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary, outside the screens.

use crate::plugin::PluginInfo;

/// wasm-plugins (4rtofl/Gasho.Epic#1177): whether this app draws views of `info`'s parts of plugin API 2: it is enabled
/// and adds one to a place this app draws in ([`crate::plugin_views::PLACES`]), or has a list of the sessions for the
/// sidebar ([`crate::session_list`]). Its card then does not say that what it
/// adds to the screens does not run here ([`crate::plugin::COMPONENT_VIEWS_NOTE`]).
pub fn draws_plugin_views(info: &PluginInfo) -> bool {
    crate::session_list::contribution(info).is_some()
        || crate::plugin_views::PLACES
            .iter()
            .any(|(place, _, _)| !crate::plugin_views::contributed(std::slice::from_ref(info), place, true).is_empty())
}

/// wasm-plugins: what a plugin adds to the screens with its parts of plugin API 2 alone is drawn here, so its card says
/// nothing of it.
pub fn misses_plugin_views(_info: &PluginInfo) -> bool {
    false
}
