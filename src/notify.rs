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

/// Shows `title` on a thread of its own, since the OS call waits for the notification service, and calls `clicked` once
/// it is clicked (gasho-web's `gasho.open`, which opens its session). A failure is only logged: no notification must
/// stop the app.
pub fn show(title: String, clicked: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let mut notification = notify_rust::Notification::new();
        notification.appname(crate::edition::NAME).summary(&title);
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

/// Which notification of the service's a session's next one takes the place of.
#[cfg(all(unix, not(target_os = "macos")))]
mod replacing {
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_session_s_next_notification_takes_the_place_of_its_last_one_while_it_is_there() {
            let mut on_screen = OnScreen::default();
            assert_eq!(on_screen.id_of("m1/s1"), None);
            let first = on_screen.put("m1/s1".into(), 7);
            assert_eq!(on_screen.id_of("m1/s1"), Some(7));
            // Another session's is beside it.
            assert_eq!(on_screen.id_of("m1/s2"), None);
            let other = on_screen.put("m1/s2".into(), 8);

            let second = on_screen.put("m1/s1".into(), 7);
            assert_eq!(on_screen.id_of("m1/s1"), Some(7));
            // The service tells both of the click: only the newer one's opens the session.
            assert!(!first.is_latest());
            assert!(second.is_latest() && other.is_latest());
            drop(first);
            assert_eq!(on_screen.id_of("m1/s1"), Some(7));

            // Clicked or closed: the next one is a new one.
            drop(second);
            assert_eq!(on_screen.id_of("m1/s1"), None);
        }
    }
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

    fn of(id: &str, session: &str, at: f64) -> GashoNotification {
        GashoNotification {
            id: id.into(),
            machine: "m1".into(),
            session_id: session.into(),
            at,
            ..notification("done", false)
        }
    }

    const NOW: f64 = 1_800_000_000_000.;

    fn missed_ids(notifications: Vec<GashoNotification>, known: &[&str]) -> Vec<String> {
        let machines = Machines {
            notifications,
            ..Default::default()
        };
        let known = known.iter().map(|&id| id.to_owned()).collect();
        missed(&machines, &known, &on(&["done"]), false, NOW)
            .into_iter()
            .map(|n| n.id.clone())
            .collect()
    }

    #[test]
    fn those_missed_are_the_ones_not_known_before_whatever_the_clocks_say() {
        let read = GashoNotification {
            read: true,
            ..of("read", "s3", NOW)
        };
        let idle = GashoNotification {
            kind: "idle".into(),
            ..of("off", "s4", NOW)
        };
        // Of a working server whose clock runs an hour late: older than one known, and missed all the same.
        let late = of("late", "s2", NOW - 3_600_000.);
        let told = vec![of("known", "s1", NOW), read, idle, late];
        assert_eq!(missed_ids(told.clone(), &["known"]), ["late"]);
        assert!(missed_ids(told, &["known", "late"]).is_empty());
        // Older than gasho-hub's Web Push waits for a browser that is off.
        assert!(missed_ids(vec![of("old", "s1", NOW - MISSED_FOR_MS)], &[]).is_empty());
    }

    #[test]
    fn of_many_missed_the_latest_of_each_session_shows_up_to_three_oldest_first() {
        // As a snapshot lists them, the latest first: two of each session.
        let told: Vec<_> = (0..10)
            .map(|i| of(&format!("n{i}"), &format!("s{}", i % 5), NOW - f64::from(i) * 1000.))
            .collect();
        assert_eq!(missed_ids(told.clone(), &[]), ["n2", "n1", "n0"]);
        // By their times, and not by where they are in the list.
        assert_eq!(missed_ids(told.into_iter().rev().collect(), &[]), ["n2", "n1", "n0"]);
    }

    #[test]
    fn a_notice_says_the_session_s_name_and_what_happened_or_what_the_plugin_says() {
        let session = |title: Option<&str>, name: Option<&str>, cwd: &str| SessionInfo {
            session_id: "0123456789".into(),
            title: title.map(Into::into),
            name: name.map(Into::into),
            cwd: cwd.into(),
            ..Default::default()
        };
        let noticed = |session: Option<SessionInfo>, notification: &GashoNotification| {
            let mut machines = Machines::default();
            machines.list.push(crate::state::MachineInfo {
                id: "m1".into(),
                sessions: session.into_iter().collect(),
                ..Default::default()
            });
            let notice = notice(notification, &machines);
            assert_eq!(notice.tag, "m1/0123456789");
            (notice.title, notice.body)
        };
        let is = |title: &str, body: &str| (title.to_owned(), body.to_owned());
        let told = |kind: &str| GashoNotification {
            kind: kind.into(),
            title: "設計の相談 — 応答が終わりました".into(),
            ..of("n1", "0123456789", NOW)
        };

        // gasho-hub's `sessionLabel` and `kindText`.
        let named = session(Some("設計の相談"), Some("design"), "/work/repo");
        for (kind, body) in [
            ("done", "応答が終わりました"),
            ("permission", "確認を待っています"),
            ("idle", "入力を待っています"),
            ("error", "エラーで止まりました"),
        ] {
            assert_eq!(noticed(Some(named.clone()), &told(kind)), is("設計の相談", body));
        }
        let done = "応答が終わりました";
        let label = |s: SessionInfo| noticed(Some(s), &told("done"));
        assert_eq!(
            label(session(Some(""), Some("design"), "/work/repo")),
            is("design", done)
        );
        assert_eq!(label(session(None, None, "/work/repo/")), is("repo", done));
        assert_eq!(label(session(None, None, "/")), is("01234567", done));

        let by_plugin = GashoNotification {
            title: "テストが 3 件落ちました".into(),
            plugin: Some("ci".into()),
            ..told("done")
        };
        assert_eq!(
            noticed(Some(named), &by_plugin),
            is("設計の相談", "テストが 3 件落ちました")
        );
        // Its session ended, and was removed.
        assert_eq!(noticed(None, &told("done")), is("設計の相談 — 応答が終わりました", ""));
    }
}
