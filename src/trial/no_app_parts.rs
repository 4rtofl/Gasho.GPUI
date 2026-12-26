// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No app part of wasm-plugins: in Gasho, and in Gasho Canary on the web and on Android, where there is no wasmtime to run one
//! with.

/// wasm-plugins: no app part is run, and no command runs a component: the app starts, whatever its arguments.
pub fn wasm_check(_args: &[String]) -> Option<i32> {
    None
}
