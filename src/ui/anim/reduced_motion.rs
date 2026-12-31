// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gpui::App;

use super::reduced_motion_read;

/// Asks the OS whether it asks for less motion, and draws the windows again if that changed ([`reduced_motion_read`]):
/// run as the window comes to the front, after the OS's settings may have been changed.
pub(in crate::ui) fn read_reduced_motion(cx: &mut App) {
    cx.spawn(async move |cx| {
        let read = gasho_gpui::reduced_motion::os_reduces_motion().await;
        cx.update(|cx| reduced_motion_read(read, cx));
    })
    .detach();
}
