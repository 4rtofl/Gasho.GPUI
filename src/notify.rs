// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! OS desktop notifications of gasho-hub's notifications, as Gasho.Web's Web Push settings choose them.

use crate::config::Notify;
use crate::state::GashoNotification;

/// The kinds turned on with the notifications: "idle" mostly follows "done".
pub const DEFAULT_KINDS: [&str; 3] = ["done", "permission", "error"];

/// `(kind, label, note)` of every kind gasho-hub sends, in the order the settings list them.
pub const KINDS: [(&str, &str, &str); 4] = [
    ("done", "完了", "エージェントが応答を終えたとき"),
    ("permission", "確認待ち", "権限の確認、質問、計画の承認を待っているとき"),
    ("idle", "入力待ち", "応答のあと、しばらく入力がないとき"),
    ("error", "エラー", "エラーで止まったとき"),
];

/// Whether `notification` is shown as a desktop notification: of an enabled kind, unread, and while the app is not in
/// front (gasho-web's: gasho-hub sends no Web Push to a browser whose Gasho is on screen, `onScreen`).
pub fn should_show(settings: &Notify, notification: &GashoNotification, window_active: bool) -> bool {
    settings.enabled && !notification.read && settings.kinds.contains(&notification.kind) && !window_active
}

/// Shows `title` on a thread of its own, since the OS call can wait for the notification service, and calls `clicked`
/// once it is clicked (gasho-web's `gasho.open`, which opens its session), where the OS tells of it: on Linux and
/// Windows. A failure is only logged: no notification must stop the app.
pub fn show(title: String, clicked: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let mut notification = notify_rust::Notification::new();
        notification.appname("Gasho").summary(&title);
        // The action a click on its body takes, where the notification service asks for one (XDG's "default").
        #[cfg(all(unix, not(target_os = "macos")))]
        notification.action("default", "開く");
        let handle = match notification.show() {
            Ok(handle) => handle,
            Err(e) => return eprintln!("デスクトップ通知を出せませんでした: {e}"),
        };
        #[cfg(all(unix, not(target_os = "macos")))]
        handle.wait_for_action(|action| {
            if action == "default" {
                clicked();
            }
        });
        #[cfg(target_os = "windows")]
        let _ = handle.wait_for_response(|response: &notify_rust::NotificationResponse| {
            if response.is_default_action() {
                clicked();
            }
        });
        // macOS's is sent as the handle is dropped; what it tells of a click needs a run loop of its own.
        #[cfg(target_os = "macos")]
        {
            drop(handle);
            drop(clicked);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notification(kind: &str, read: bool) -> GashoNotification {
        GashoNotification {
            kind: kind.into(),
            read,
            ..Default::default()
        }
    }

    fn on(kinds: &[&str]) -> Notify {
        Notify {
            enabled: true,
            kinds: kinds.iter().map(|&kind| kind.to_owned()).collect(),
        }
    }

    #[test]
    fn shows_only_the_enabled_kinds() {
        let settings = on(&["permission", "error"]);
        let shown = |kind| should_show(&settings, &notification(kind, false), false);
        assert!(shown("permission"));
        assert!(shown("error"));
        assert!(!shown("done"));
        assert!(!shown("idle"));
        assert!(!shown("unknown"));
    }

    #[test]
    fn shows_nothing_while_turned_off() {
        let settings = Notify {
            enabled: false,
            ..on(&["done"])
        };
        assert!(!should_show(&settings, &notification("done", false), false));
    }

    #[test]
    fn shows_nothing_read() {
        assert!(!should_show(&on(&["done"]), &notification("done", true), false));
    }

    #[test]
    fn stays_quiet_while_the_app_is_in_front() {
        let settings = on(&["done"]);
        let done = notification("done", false);
        // In front, whatever screen it shows.
        assert!(!should_show(&settings, &done, true));
        assert!(should_show(&settings, &done, false));
    }

    #[test]
    fn turns_on_the_default_kinds_of_the_web() {
        let settings = Notify::default();
        assert!(!settings.enabled);
        assert_eq!(settings.kinds, ["done", "permission", "error"]);
    }
}
