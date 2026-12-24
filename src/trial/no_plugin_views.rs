// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No wasm-plugins, in Gasho.

/// wasm-plugins: whether `info` adds something to the screens with its parts of plugin API 2 alone, which its card says
/// does not run here, as of one with a web part.
pub fn misses_plugin_views(info: &crate::plugin::PluginInfo) -> bool {
    let wasm = info.manifest.wasm.as_ref();
    wasm.is_some_and(|wasm| wasm.contributes.values().any(|views| !views.is_empty()))
}

/// wasm-plugins: no view of a plugin's parts of plugin API 2 is drawn, so a card says as before that what it adds to
/// the screens does not run here ([`crate::plugin::WEB_PART_NOTE`]).
pub fn draws_plugin_views(_info: &crate::plugin::PluginInfo) -> bool {
    false
}
