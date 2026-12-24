// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No wasm-plugins: in Gasho, and in Gasho Canary on the web, where there is no wasmtime to run an app part with.

/// wasm-plugins: no plugin's view is offered nor drawn, no app part is run (Gasho is built without wasmtime), and no
/// command runs a component: the app starts, whatever its arguments.
pub fn wasm_check(_args: &[String]) -> Option<i32> {
    None
}

/// wasm-plugins: no view of a plugin's parts of plugin API 2 is drawn, so a card says as before that what it adds to
/// the screens does not run here ([`crate::plugin::WEB_PART_NOTE`]).
pub fn draws_plugin_views(_info: &crate::plugin::PluginInfo) -> bool {
    false
}
