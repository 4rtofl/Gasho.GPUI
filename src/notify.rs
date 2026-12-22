// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! OS desktop notifications of gasho-hub's notifications, as Gasho.Web's Web Push settings choose them.

use crate::config::Notify;
use crate::i18n::{self, JAPANESE};
use crate::not_shown;
use crate::state::GashoNotification;

/// The kinds turned on with the notifications: "idle" mostly follows "done".
pub const DEFAULT_KINDS: [&str; 3] = ["done", "permission", "error"];

/// `(kind, label, note)` of every kind gasho-hub sends, in the order the settings list them, the last two by the ids of
/// their texts.
pub const KINDS: [(&str, &str, &str); 4] = [
    ("done", "settings-notify-done", "settings-notify-done-note"),
    (
        "permission",
        "settings-notify-permission",
        "settings-notify-permission-note",
    ),
    ("idle", "settings-notify-idle", "settings-notify-idle-note"),
    ("error", "settings-notify-error", "settings-notify-error-note"),
];

/// Whether `notification` is shown as a desktop notification: of an enabled kind, unread, and while the app is not in
/// front (gasho-web's: gasho-hub sends no Web Push to a browser whose Gasho is on screen, `onScreen`).
pub fn should_show(settings: &Notify, notification: &GashoNotification, window_active: bool) -> bool {
    settings.enabled && !notification.read && settings.kinds.contains(&notification.kind) && !window_active
}

/// How the Gasho server ends a notification's title, after the name of its session, and the text that says the same in
/// the language the screens are in: it puts them together in Japanese alone (Gasho.Hub's `notificationFor`).
const TITLES: [(&str, &str); 6] = not_shown!([
    (" の応答が終わりました", "app-notification-done"),
    (" がエラーで止まりました", "app-notification-error"),
    (" が質問しています", "app-notification-question"),
    (" が計画の承認を待っています", "app-notification-plan"),
    (" が権限の確認を待っています", "app-notification-permission"),
    (" が入力を待っています", "app-notification-idle"),
]);

/// `notification`'s title in the language the screens are in; as it is where the Gasho server did not write it in one of
/// the forms of [`TITLES`], as a plugin's.
pub fn title_of(notification: &GashoNotification) -> String {
    let title = &notification.title;
    if *i18n::in_use() == JAPANESE {
        return title.clone();
    }
    let told = TITLES.iter().find_map(|(end, id)| Some((title.strip_suffix(end)?, id)));
    told.map_or_else(
        || title.clone(),
        |(session, id)| i18n::text_with(id, [("session", session.into())]),
    )
}

/// Shows `title` on a thread of its own, since the OS call waits for the notification service, and calls `clicked` once
/// it is clicked (gasho-web's `gasho.open`, which opens its session). A failure is only logged: no notification must
/// stop the app.
pub fn show(title: String, clicked: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let mut notification = notify_rust::Notification::new();
        notification.appname(crate::edition::NAME).summary(&title);
        // The action a click on its body takes, where the notification service asks for one (XDG's "default").
        #[cfg(all(unix, not(target_os = "macos")))]
        notification.action("default", &i18n::text("app-notification-open"));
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
        // macOS's is sent here, not as the handle is dropped, and its click comes through the app's main run loop,
        // which gpui runs.
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        let _ = handle.wait_for_response(|response: &notify_rust::NotificationResponse| {
            if response.is_default_action() {
                clicked();
            }
        });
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

    // The Gasho server puts the title together in Japanese (Gasho.Hub's `notificationFor`).
    #[test]
    fn a_notification_is_in_the_language_the_screens_are_in() {
        let title = |title: &str| {
            title_of(&GashoNotification {
                title: title.into(),
                ..Default::default()
            })
        };
        let sent = [
            ("Fix the login の応答が終わりました", "Fix the login has finished"),
            (
                "Fix the login がエラーで止まりました",
                "Fix the login stopped with an error",
            ),
            ("Fix the login が質問しています", "Fix the login has a question for you"),
            (
                "Fix the login が計画の承認を待っています",
                "Fix the login is waiting for you to approve its plan",
            ),
            (
                "Fix the login が権限の確認を待っています",
                "Fix the login is waiting for your permission",
            ),
            ("Fix the login が入力を待っています", "Fix the login is ready for input"),
        ];
        for (japanese, _) in sent {
            assert_eq!(title(japanese), japanese);
        }
        crate::i18n::use_language_on_this_thread(&crate::i18n::ENGLISH);
        for (japanese, english) in sent {
            assert_eq!(title(japanese), english);
        }
        // A plugin's own, or one of a newer Gasho server: as it is.
        assert_eq!(title("テストが通りました"), "テストが通りました");
    }

    #[test]
    fn turns_on_the_default_kinds_of_the_web() {
        let settings = Notify::default();
        assert!(!settings.enabled);
        assert_eq!(settings.kinds, ["done", "permission", "error"]);
    }
}
