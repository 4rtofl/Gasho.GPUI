// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary on a computer, outside the screens.

use crate::plugin::PluginInfo;

/// wasm-plugins (4rtofl/Gasho.Epic#1177): the views of plugins of plugin API 2, drawn from their trees (for now, the
/// bubble of a reply's text picked), and their app parts run in this app ([`crate::app_part`], [`crate::plugin_views`]),
/// are Gasho Canary's modules alone. `gasho-gpui wasm-check <app.wasm>` runs a component as an app part, with no window, and says as JSON what it
/// drew ([`crate::app_part::check_main`]): CI checks with it that the signed build of macOS runs the code wasmtime
/// compiles. The code to exit with, when `args` are that command's; none, when the app is to start.
pub fn wasm_check(args: &[String]) -> Option<i32> {
    if args.get(1).map(String::as_str) != Some("wasm-check") {
        return None;
    }
    let Some(file) = args.get(2) else {
        eprintln!("usage: gasho-gpui wasm-check <app.wasm>");
        return Some(2);
    };
    match crate::app_part::check_main(file) {
        Ok(drawn) => {
            println!("{drawn}");
            Some(0)
        }
        Err(why) => {
            eprintln!("wasm-check: {why}");
            Some(1)
        }
    }
}

/// wasm-plugins: whether this app draws views of `info`'s parts of plugin API 2: it is enabled and adds one to a place
/// this app draws in ([`crate::plugin_views::PLACES`]). Its card then does not say that what it adds to the screens
/// does not run here ([`crate::plugin::WEB_PART_NOTE`]).
pub fn draws_plugin_views(info: &PluginInfo) -> bool {
    crate::plugin_views::PLACES
        .iter()
        .any(|(place, _, _)| !crate::plugin_views::contributed(std::slice::from_ref(info), place, true).is_empty())
}
