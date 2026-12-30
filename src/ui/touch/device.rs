// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use wasm_bindgen::{JsCast as _, JsValue};

/// Tells gasho-gpui-ui-kit whether the app is on a device used by touch, in Gasho Canary alone: run before the window is
/// opened. Only a page is ever on one.
pub fn tell() {
    super::set_on(gasho_gpui::trial::TOUCH && coarse().unwrap_or(false));
}

/// Whether the browser's first pointer is a finger (`(pointer: coarse)`), which does not change while the app runs.
fn coarse() -> Option<bool> {
    let global = js_sys::global();
    let query: js_sys::Function = js_sys::Reflect::get(&global, &JsValue::from_str("matchMedia"))
        .ok()?
        .dyn_into()
        .ok()?;
    let answer = query.call1(&global, &JsValue::from_str("(pointer: coarse)")).ok()?;
    js_sys::Reflect::get(&answer, &JsValue::from_str("matches"))
        .ok()?
        .as_bool()
}
