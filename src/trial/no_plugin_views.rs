// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No wasm-plugins, in Gasho.

/// wasm-plugins: no view of a plugin's parts of plugin API 2 is drawn, so a card says as before that what it adds to
/// the screens does not run here ([`crate::plugin::WEB_PART_NOTE`]).
pub fn draws_plugin_views(_info: &crate::plugin::PluginInfo) -> bool {
    false
}
