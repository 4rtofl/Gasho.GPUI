// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

#[cfg(target_family = "wasm")]
use wasm_bindgen::{JsCast as _, JsValue};

/// Tells gasho-gpui-ui-kit whether the app is on a device used by touch, in Gasho Canary alone: run before the window is
/// opened. Only a page is ever on one, and the app of Android, always.
#[cfg(any(target_family = "wasm", target_os = "android"))]
pub fn tell() {
    super::set_on(by_touch(
        gasho_gpui::trial::TOUCH,
        cfg!(target_os = "android"),
        finger_first,
    ));
}

/// Whether an app with the trial feature touch or not (`trial`), on Android or elsewhere (`android`), is on a device used
/// by touch, where `finger` tells whether the first pointer is one.
pub(super) fn by_touch(trial: bool, android: bool, finger: impl FnOnce() -> bool) -> bool {
    trial && (android || finger())
}

#[cfg(target_os = "android")]
fn finger_first() -> bool {
    true
}

/// Whether the browser's first pointer is a finger (`(pointer: coarse)`), which does not change while the app runs.
#[cfg(target_family = "wasm")]
fn finger_first() -> bool {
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
    coarse().unwrap_or(false)
}
