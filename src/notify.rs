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

/// Whether `notification` is shown as a desktop notification: of an enabled kind, unread, and not in front of the
/// user, who is looking at neither the app nor, in it, the session it is about.
pub fn should_show(
    settings: &Notify,
    notification: &GashoNotification,
    window_active: bool,
    viewing_session: bool,
) -> bool {
    settings.enabled
        && !notification.read
        && settings.kinds.contains(&notification.kind)
        && !(window_active && viewing_session)
}

/// Shows `title` on a thread of its own, since the OS call can wait for the notification service. A failure is only
/// logged: no notification must stop the app.
pub fn show(title: String) {
    std::thread::spawn(move || {
        if let Err(e) = notify_rust::Notification::new().appname("Gasho").summary(&title).show() {
            eprintln!("デスクトップ通知を出せませんでした: {e}");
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
        let shown = |kind| should_show(&settings, &notification(kind, false), false, false);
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
        assert!(!should_show(&settings, &notification("done", false), false, false));
    }

    #[test]
    fn shows_nothing_read() {
        assert!(!should_show(&on(&["done"]), &notification("done", true), false, false));
    }

    #[test]
    fn stays_quiet_only_in_front_of_the_session_it_is_about() {
        let settings = on(&["done"]);
        let done = notification("done", false);
        assert!(!should_show(&settings, &done, true, true));
        // Another session, another screen, or the window behind others.
        assert!(should_show(&settings, &done, true, false));
        assert!(should_show(&settings, &done, false, true));
        assert!(should_show(&settings, &done, false, false));
    }

    #[test]
    fn turns_on_the_default_kinds_of_the_web() {
        let settings = Notify::default();
        assert!(!settings.enabled);
        assert_eq!(settings.kinds, ["done", "permission", "error"]);
    }
}
