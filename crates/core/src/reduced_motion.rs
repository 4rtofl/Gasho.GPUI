// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Whether the OS asks apps for less motion: what CSS's `prefers-reduced-motion: reduce` tells gasho-web, and
//! GPUI 0.3.0 reads nowhere. Each OS is asked where its browsers ask it: GNOME's `enable-animations` through the
//! desktop portal (Chromium and Firefox read it as GTK's `gtk-enable-animations`), macOS's "Reduce motion", and
//! Windows' "Animation effects" (`SPI_GETCLIENTAREAANIMATION`).

/// Whether the OS asks for less motion, or why that could not be read.
#[cfg(target_os = "linux")]
pub async fn os_reduces_motion() -> Result<bool, String> {
    use ashpd::desktop::settings::Settings;

    let animated = async {
        let settings = Settings::new().await?;
        settings
            .read::<bool>("org.gnome.desktop.interface", "enable-animations")
            .await
    };
    animated.await.map(|animated| !animated).map_err(|e| e.to_string())
}

/// Whether the OS asks for less motion, or why that could not be read.
#[cfg(target_os = "macos")]
#[expect(
    unexpected_cfgs,
    reason = "objc 0.2's `class!` and `msg_send!` test `feature = \"cargo-clippy\"`, which Cargo no longer sets"
)]
pub async fn os_reduces_motion() -> Result<bool, String> {
    use objc::runtime::{BOOL, NO, Object};
    use objc::{class, msg_send, sel, sel_impl};

    // SAFETY: `+[NSWorkspace sharedWorkspace]` takes nothing and returns the app's one workspace, which is never
    // released; `accessibilityDisplayShouldReduceMotion` (macOS 10.12 and after) is a BOOL property read with no
    // arguments. Both are sent with the types AppKit declares them with.
    let reduce: BOOL = unsafe {
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        msg_send![workspace, accessibilityDisplayShouldReduceMotion]
    };
    Ok(reduce != NO)
}

/// Whether the OS asks for less motion, or why that could not be read.
#[cfg(target_os = "windows")]
pub async fn os_reduces_motion() -> Result<bool, String> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };

    // A Win32 BOOL.
    let mut animated: i32 = 1;
    // SAFETY: `SPI_GETCLIENTAREAANIMATION` writes one BOOL, a 32-bit int, through `pvparam`, which points at `animated`
    // for the length of the call, and takes no `uiparam`.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut animated).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .map_err(|e| e.to_string())?;
    Ok(animated == 0)
}

/// Whether the browser says that the OS asks for less motion (`prefers-reduced-motion: reduce`).
#[cfg(target_family = "wasm")]
pub async fn os_reduces_motion() -> Result<bool, String> {
    let window = web_sys::window().ok_or(crate::not_shown!("ページの window がありません"))?;
    let query = window
        .match_media("(prefers-reduced-motion: reduce)")
        .map_err(|e| crate::web_host::reason(&e))?;
    Ok(query.is_some_and(|query| query.matches()))
}

/// Whether the OS asks for less motion, where Gasho does not know how to ask it.
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows",
    target_family = "wasm"
)))]
pub async fn os_reduces_motion() -> Result<bool, String> {
    Ok(false)
}
