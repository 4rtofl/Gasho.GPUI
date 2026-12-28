// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app parts of wasm-plugins in Gasho Canary on a computer, outside the screens.

/// wasm-plugins (4rtofl/Gasho.Epic#1177): the app parts of plugins of plugin API 2 run in this app
/// ([`crate::app_part`]), Gasho Canary's module alone. `gasho-gpui wasm-check <app.wasm>` runs a component as an app
/// part, with no window, and says as JSON what it drew ([`crate::app_part::check_main`]): CI checks with it that the
/// signed build of macOS runs the code wasmtime compiles. The code to exit with, when `args` are that command's; none,
/// when the app is to start.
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
