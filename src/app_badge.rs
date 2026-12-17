// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app icon's badge: how many sessions wait for a confirmation, as gasho-web's Badging API shows it
//! (`lib/push.ts`). GPUI 0.3.0 has no API for it. On Linux it is the Unity LauncherEntry D-Bus signal the docks read
//! (Dash to Dock, KDE's task manager, Plank), sent with the zbus ashpd brings; on macOS, the Dock tile's badge label.
//! Windows' taskbar is not told yet.

use gpui::App;

/// What the app icon's badge shows, told to the OS only as it changes.
#[derive(Default)]
pub struct AppBadge {
    shown: Option<usize>,
    /// The counts for the task that tells the docks, started with the first.
    #[cfg(target_os = "linux")]
    docks: Option<async_channel::Sender<usize>>,
}

impl AppBadge {
    /// The count shown: none before the first.
    pub fn shown(&self) -> Option<usize> {
        self.shown
    }

    /// Shows `count` on the app icon, nothing for 0.
    pub fn show(&mut self, count: usize, cx: &App) {
        if self.shown.replace(count) == Some(count) {
            return;
        }
        #[cfg(target_os = "linux")]
        {
            let docks = self.docks.get_or_insert_with(|| {
                let (counts, told) = async_channel::unbounded();
                cx.background_executor()
                    .spawn(async move {
                        if let Err(e) = tell_docks(told).await {
                            eprintln!("アプリのアイコンに確認待ちの数を出せませんでした: {e}");
                        }
                    })
                    .detach();
                counts
            });
            docks.try_send(count).ok();
        }
        #[cfg(target_os = "macos")]
        show_on_dock(count);
        #[cfg(not(target_os = "linux"))]
        let _ = cx;
    }
}

/// Tells the docks each count, in order, over one connection kept while the app runs: a dock drops the badge of a
/// sender that leaves the session bus. The app is named by the `.desktop` file its windows' app_id names
/// (`gasho-gpui`, src/main.rs), which the docks match its windows with.
#[cfg(target_os = "linux")]
async fn tell_docks(counts: async_channel::Receiver<usize>) -> Result<(), String> {
    use ashpd::zbus::Connection;
    use ashpd::zvariant::Value;
    use std::collections::HashMap;

    let connection = Connection::session().await.map_err(|e| e.to_string())?;
    while let Ok(count) = counts.recv().await {
        let properties = HashMap::from([
            ("count", Value::from(count as i64)),
            ("count-visible", Value::from(count > 0)),
        ]);
        connection
            .emit_signal(
                None::<&str>,
                "/com/canonical/unity/launcherentry/gasho_gpui",
                "com.canonical.Unity.LauncherEntry",
                "Update",
                &("application://gasho-gpui.desktop", properties),
            )
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Puts `count` on the Dock tile, or takes it off for 0. On the main thread, as AppKit asks.
#[cfg(target_os = "macos")]
#[expect(
    unexpected_cfgs,
    reason = "objc 0.2's `class!` and `msg_send!` test `feature = \"cargo-clippy\"`, which Cargo no longer sets"
)]
fn show_on_dock(count: usize) {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    /// `NSUTF8StringEncoding`.
    const UTF8: usize = 4;
    // SAFETY: `+[NSApplication sharedApplication]` returns the app, which gpui has made and never releases, and
    // `dockTile` its tile. The label is made from `text`'s UTF-8 bytes, which live for the call, and released after
    // `setBadgeLabel:`, which copies it; nil takes the badge off. Each message is sent with the types AppKit declares.
    unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let tile: *mut Object = msg_send![app, dockTile];
        if count == 0 {
            let _: () = msg_send![tile, setBadgeLabel: std::ptr::null_mut::<Object>()];
            return;
        }
        let text = count.to_string();
        let label: *mut Object = msg_send![class!(NSString), alloc];
        let label: *mut Object = msg_send![label, initWithBytes: text.as_ptr() length: text.len() encoding: UTF8];
        let _: () = msg_send![tile, setBadgeLabel: label];
        let _: () = msg_send![label, release];
    }
}
