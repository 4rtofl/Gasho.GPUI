// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The desktop notifications of what gasho-hub tells ([`gasho_gpui::notify`]): the news as it comes, what came while
//! the connection was lost once it is back, and why the OS did not show one, told in the settings.

use std::cell::LazyCell;
use std::collections::HashSet;
#[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
use std::pin::Pin;

use gasho_gpui::i18n;
use gasho_gpui::notify::{self, Clicked, Notice, Press};
use gasho_gpui::state::{GashoNotification, HubToClient, Machines};
use gasho_gpui::usage::now_ms;
use gpui::{App, Context};

use super::Root;
#[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
use super::Screen;

#[cfg(target_os = "linux")]
mod xdg_activation;

/// Shows a notification on the desktop, and calls back once it is clicked. The tests keep what they are given instead.
pub(super) type Show = Box<dyn Fn(Notice, Clicked)>;

/// The OS's notifications, asked for from the first one on.
pub(super) fn os(cx: &mut Context<Root>) -> Show {
    let (tell, told) = async_channel::unbounded();
    cx.spawn(async move |this, cx| {
        while let Ok(told) = told.recv().await {
            if this.update(cx, |this, cx| this.notice_told(told, cx)).is_err() {
                return;
            }
        }
    })
    .detach();
    let desktop = LazyCell::new(move || {
        notify::Desktop::start(move |told| {
            tell.try_send(told).ok();
        })
    });
    Box::new(move |notice, clicked| desktop.show(notice, clicked))
}

/// Has the page, or Android, ask the person to allow the notifications: why not, once they refused. The tests answer
/// instead.
#[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
pub(super) type Allow = Box<dyn Fn() -> Pin<Box<dyn Future<Output = Result<(), String>>>>>;

/// The page's `allowNotifications` (docs/web-host.md), and the like of the app of Android that holds this library
/// (docs/android-host.md); the desktop, on which only the tests come here, asks for nothing.
#[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
pub(super) fn page() -> Allow {
    Box::new(|| {
        #[cfg(target_family = "wasm")]
        let allowed = gasho_gpui::web_host::allow_notifications();
        #[cfg(target_os = "android")]
        let allowed = gasho_gpui::android_host::allow_notifications();
        #[cfg(not(any(target_family = "wasm", target_os = "android")))]
        let allowed = std::future::ready(Ok(()));
        Box::pin(allowed)
    })
}

/// Whether the app runs in a page.
pub(super) const ON_WEB: bool = cfg!(target_family = "wasm");

/// Whether the app runs on a phone's platform, in a page or on Android, whose one window alone says whether it is used.
pub(super) const ONE_WINDOW: bool = ON_WEB || cfg!(target_os = "android");

/// Whether the app is in front, where it shows no notification. With [`ONE_WINDOW`] that is whether its window is used
/// (`Root::window_active`): gpui_platform_web 0.3.0 has its window as the active one until it is closed, also while the
/// page is not seen, and gpui-mobile has none on Android.
pub(super) fn in_front(one_window: bool, window_active: bool, cx: &App) -> bool {
    if one_window {
        window_active
    } else {
        cx.active_window().is_some()
    }
}

/// Whether the app comes to the front by its window: gpui 0.3.0 does nothing for the app on Windows and Linux.
pub(super) const BY_WINDOW: bool = cfg!(any(target_os = "windows", target_os = "linux"));

/// Brings the app to the front, as a notification is pressed. Its window ([`BY_WINDOW`]) comes by the token of `press`
/// where Wayland takes one, and is restored on Windows where it is minimized.
pub(super) fn bring_to_front(
    by_window: bool,
    #[cfg_attr(
        not(target_os = "linux"),
        expect(unused_variables, reason = "only Linux's has a token")
    )]
    press: &Press,
    cx: &mut App,
) {
    if !by_window {
        cx.activate(true);
        return;
    }
    for window in cx.windows() {
        window
            .update(cx, |_, window, _| {
                #[cfg(target_os = "linux")]
                if let Some(token) = &press.activation_token
                    && xdg_activation::activate(window, token)
                {
                    return;
                }
                window.activate_window();
            })
            .ok();
    }
}

/// The ids of the notifications known as `message` comes, for [`Root::show_missed`]: none unless it is the snapshot of
/// a connection made again. The first of a sign-in tells what came before the app was there to miss it.
pub(super) fn known_before(message: &HubToClient, machines: &Machines) -> Option<HashSet<String>> {
    (matches!(message, HubToClient::Snapshot { .. }) && machines.received)
        .then(|| machines.notifications.iter().map(|n| n.id.clone()).collect())
}

/// Opens the session of each notification pressed, as the page or the app of Android that holds this library tells it,
/// for as long as the app runs.
#[cfg(any(target_family = "wasm", target_os = "android"))]
pub(super) fn follow_pressed(cx: &mut Context<Root>) {
    #[cfg(target_os = "android")]
    use gasho_gpui::android_host as host;
    #[cfg(target_family = "wasm")]
    use gasho_gpui::web_host as host;

    let (tell, pressed) = async_channel::unbounded();
    host::on_notification_opened(move |id| {
        tell.try_send(id).ok();
    });
    cx.spawn(async move |this, cx| {
        while let Ok(id) = pressed.recv().await {
            let told = this.update(cx, |this, cx| {
                this.pressed_notification = Some(id);
                this.open_pressed_notification(cx);
            });
            if told.is_err() {
                return;
            }
        }
    })
    .detach();
}

impl Root {
    pub(super) fn show_notification(
        show: &Show,
        notification: &GashoNotification,
        machines: &Machines,
        cx: &mut Context<Self>,
    ) {
        let clicked = Self::on_notification_clicked(notification, cx);
        show(notify::notice(notification, machines), Box::new(clicked));
    }

    /// Shows what came while the connection was lost: `machines` as the new one's snapshot left them, `known` from
    /// before it ([`known_before`]), `in_front` as [`in_front`] says it.
    pub(super) fn show_missed(
        show: &Show,
        settings: &gasho_gpui::config::Notify,
        known: &HashSet<String>,
        machines: &Machines,
        in_front: bool,
        cx: &mut Context<Self>,
    ) {
        for notification in notify::missed(machines, known, settings, in_front, now_ms()) {
            Self::show_notification(show, notification, machines, cx);
        }
    }

    /// Opens the session of the notification pressed on a phone, told by its id alone, once gasho-hub told of it: the
    /// app may have started for it.
    #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
    pub(super) fn open_pressed_notification(&mut self, cx: &mut Context<Self>) {
        let (Some(id), Screen::Connected(live)) = (&self.pressed_notification, &self.screen) else {
            return;
        };
        let Some(notification) = live.machines.notifications.iter().find(|n| n.id == *id).cloned() else {
            return;
        };
        self.pressed_notification = None;
        self.open_notification(&notification.id, &notification.machine, &notification.session_id, cx);
    }

    /// Has the page, or Android, ask the person to allow the notifications, where they are on, as they are turned on: the
    /// first one comes while the app is not in front, too late to ask. And as the app opens registered: an iPhone forgets
    /// what it allowed once the app is removed, and its Keychain keeps the settings.
    #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
    pub(super) fn ask_to_allow_notices(&mut self, cx: &mut Context<Self>) {
        if !self.notify.enabled {
            return;
        }
        let allowed = (self.allow_notices)();
        cx.spawn(async move |this, cx| {
            let told = allowed.await;
            this.update(cx, |this, cx| this.notice_told(told, cx)).ok();
        })
        .detach();
    }

    /// The OS showed a notification, or why it did not.
    pub(super) fn notice_told(&mut self, told: Result<(), String>, cx: &mut Context<Self>) {
        let failed = told
            .err()
            .map(|why| i18n::text_with("settings-notify-not-shown", [("why", why.into())]).into());
        self.change_settings(cx, |settings| settings.notify_failed = failed);
        cx.notify();
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use gasho_gpui::hub::Error;
    use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, hub_event, root_for_test};
    use super::super::{Route, ws};
    use super::*;

    /// What was shown, as `(title, body)`.
    type Shown = Rc<RefCell<Vec<(String, String)>>>;

    /// The app's state with the notifications on, keeping what it shows.
    fn recording(cx: &mut App) -> (Entity<Root>, Shown) {
        let shown = Shown::default();
        let root = cx.new(|cx| {
            let mut root = root_for_test("", "", cx);
            root.notify.enabled = true;
            root.desktop = Box::new({
                let shown = shown.clone();
                move |notice, _| shown.borrow_mut().push((notice.title, notice.body))
            });
            root
        });
        (root, shown)
    }

    fn told(id: &str, session: &str, read: bool) -> Value {
        json!({
            "id": id, "machine": "m1", "sessionId": session, "at": now_ms() - 60_000., "kind": "done", "title": id,
            "read": read
        })
    }

    /// The snapshot of a connection: the sessions 設計 (s1) and 実装 (s2) on m1, and 調査 (c1), which s1 handed work to and
    /// which was active after all that is [`told`]; and `notifications`.
    fn snapshot(notifications: &[Value]) -> ws::Event {
        hub_event(json!({
            "type": "snapshot",
            "machines": [{"id": "m1", "name": "box", "connected": true, "sessions": [
                {"sessionId": "s1", "managed": true, "cwd": "/repo", "status": "idle", "title": "設計"},
                {"sessionId": "s2", "managed": true, "cwd": "/repo", "status": "idle", "title": "実装"},
                {"sessionId": "c1", "managed": true, "cwd": "/repo", "status": "idle", "title": "調査",
                 "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": "c1"},
                 "lastActivityAt": now_ms()}
            ]}],
            "notifications": notifications
        }))
    }

    fn connect_again(root: &mut Root, notifications: &[Value], cx: &mut Context<Root>) {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        root.ws_event(ws::Event::Connected, cx);
        root.ws_event(snapshot(notifications), cx);
    }

    /// Not a `#[gpui::test]`: a snapshot has the app icon's badge connect to D-Bus on a thread of its own, which that one
    /// takes for a test that is not deterministic.
    fn run(test: impl FnOnce(&mut Root, &Shown, &mut Context<Root>) + 'static) {
        gpui_platform::headless().run(|cx| {
            let (root, shown) = recording(cx);
            root.update(cx, |root, cx| test(root, &shown, cx));
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn done(session: &str) -> (String, String) {
        (session.into(), "応答が終わりました".into())
    }

    #[test]
    fn what_came_while_the_connection_was_lost_shows_once_as_it_is_back() {
        run(|root, shown, cx| {
            let before = told("before", "s1", false);
            // The first connection: what it has came before the app was there to miss it.
            root.ws_event(snapshot(std::slice::from_ref(&before)), cx);
            assert!(shown.borrow().is_empty());
            // One told as it comes.
            let live = told("live", "s1", false);
            root.ws_event(hub_event(json!({"type": "notification", "notification": live})), cx);
            assert_eq!(shown.take(), [done("設計")]);

            // Known before, or read elsewhere meanwhile: not again.
            let known = [before, live];
            connect_again(root, &known, cx);
            assert!(shown.borrow().is_empty());
            let mut all = known.to_vec();
            all.extend([told("missed", "s2", false), told("read", "s1", true)]);
            connect_again(root, &all, cx);
            assert_eq!(shown.take(), [done("実装")]);
            // The connection lost again and again: each shows once.
            connect_again(root, &all, cx);
            connect_again(root, &all, cx);
            assert!(shown.borrow().is_empty());
        });
    }

    // 4rtofl/Gasho.GPUI#1126 の完了の条件 6.
    #[cfg(feature = "canary")]
    #[test]
    fn that_a_subtask_in_no_tab_ended_its_turn_shows_though_it_is_marked_read_at_once() {
        run(|root, shown, cx| {
            let (url, next) = ws_hub(&["notification.read"]);
            connect_for_test(root, &url, cx);
            root.ws_event(snapshot(&[]), cx);
            let live = told("live", "c1", false);
            root.ws_event(hub_event(json!({"type": "notification", "notification": live})), cx);
            assert_eq!(shown.take(), [done("調査")]);
            assert_eq!(next(), json!({"type": "notification.read", "ids": ["live"]}));

            // What came while the connection was lost.
            connect_again(root, &[told("live", "c1", true), told("missed", "c1", false)], cx);
            assert_eq!(shown.take(), [done("調査")]);
            assert_eq!(next(), json!({"type": "notification.read", "ids": ["missed"]}));

            // Turned off, it shows none, and is marked read all the same.
            root.notify.kinds.retain(|kind| kind != "done");
            let off = told("off", "c1", false);
            root.ws_event(hub_event(json!({"type": "notification", "notification": off})), cx);
            assert!(shown.borrow().is_empty());
            assert_eq!(next(), json!({"type": "notification.read", "ids": ["off"]}));
        });
    }

    // 4rtofl/Gasho.GPUI#1220 の完了の条件 5.
    #[test]
    fn what_a_subtask_asked_shows_as_it_comes_though_it_is_marked_read_once_answered() {
        run(|root, shown, cx| {
            let asked = |id, read| {
                let mut asked = told(id, "c1", read);
                asked["kind"] = json!("permission");
                asked
            };
            // 調査, which has done nothing since it asked.
            let c1 = |status| {
                hub_event(json!({"type": "machine", "machine": {
                    "id": "m1", "name": "box", "connected": true, "sessions": [
                        {"sessionId": "c1", "managed": true, "cwd": "/repo", "status": status, "title": "調査",
                         "launchedBy": {"sessionId": "s1", "cwd": "/repo"}}
                    ]
                }}))
            };
            let notice = || ("調査".to_owned(), "確認を待っています".to_owned());
            let (url, next) = ws_hub(&["notification.read"]);
            connect_for_test(root, &url, cx);
            root.ws_event(snapshot(&[]), cx);
            root.ws_event(c1("busy"), cx);
            let live = asked("live", false);
            root.ws_event(hub_event(json!({"type": "notification", "notification": live})), cx);
            assert_eq!(shown.take(), [notice()]);
            for status in ["waiting", "busy"] {
                root.ws_event(c1(status), cx);
            }
            assert_eq!(next(), json!({"type": "notification.read", "ids": ["live"]}));
            assert!(shown.borrow().is_empty());

            // Asked and answered while the connection was lost.
            connect_again(root, &[asked("live", true), asked("missed", false)], cx);
            assert_eq!(shown.take(), [notice()]);
            assert_eq!(next(), json!({"type": "notification.read", "ids": ["missed"]}));
        });
    }

    /// m1 with those of `ids` of 設計 (s1) and what it started: 実装 (w1), which was w0 before its /clear, and 調査 (o1), which
    /// started 検索 (w2) while it was o0.
    fn team(ids: &[&str]) -> Value {
        let by = |id: &str| json!({"sessionId": id, "cwd": "/repo"});
        let sessions: Vec<_> = [
            ("s1", "設計", Value::Null, json!([])),
            ("w1", "実装", by("s1"), json!(["w0"])),
            ("o1", "調査", by("s1"), json!(["o0"])),
            ("w2", "検索", by("o0"), json!([])),
        ]
        .into_iter()
        .filter(|(id, ..)| ids.contains(id))
        .map(|(id, title, launched_by, previous)| {
            json!({"sessionId": id, "managed": true, "cwd": "/repo", "status": "idle", "title": title,
                "launchedBy": launched_by, "previousSessionIds": previous})
        })
        .collect();
        json!({"id": "m1", "name": "box", "connected": true, "sessions": sessions})
    }

    /// The snapshot of a connection to the whole [`team`], and `notifications`.
    fn team_snapshot(notifications: &[Value]) -> ws::Event {
        let machines = [team(&["s1", "w1", "o1", "w2"])];
        hub_event(json!({"type": "snapshot", "machines": machines, "notifications": notifications}))
    }

    /// The settings as the file keeps them, every kind on: with nothing said of the workers, or with them `muted`.
    fn every_kind(muted: bool) -> gasho_gpui::config::Notify {
        let mut saved = json!({"enabled": true, "kinds": ["done", "permission", "idle", "error"]});
        if muted {
            saved["workersMuted"] = json!(true);
        }
        serde_json::from_value(saved).unwrap()
    }

    fn of_kind(kind: &str, session: &str) -> Value {
        let mut told = told(&format!("{session}-{kind}"), session, false);
        told["kind"] = json!(kind);
        told
    }

    /// Whether the notification of `kind` of `session` shows as it comes.
    fn shows(root: &mut Root, shown: &Shown, kind: &str, session: &str, cx: &mut Context<Root>) -> bool {
        let told = of_kind(kind, session);
        root.ws_event(hub_event(json!({"type": "notification", "notification": told})), cx);
        !shown.take().is_empty()
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 1.
    #[test]
    fn that_workers_ended_or_wait_for_input_shows_while_the_settings_say_nothing_of_them() {
        run(|root, shown, cx| {
            root.notify = every_kind(false);
            root.ws_event(team_snapshot(&[]), cx);
            for worker in ["w1", "w2"] {
                for kind in ["done", "idle"] {
                    assert!(shows(root, shown, kind, worker, cx), "{kind} of {worker}");
                }
            }
        });
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 2.
    #[cfg(feature = "canary")]
    #[test]
    fn that_workers_ended_or_wait_for_input_does_not_show_while_they_are_muted() {
        run(|root, shown, cx| {
            root.notify = every_kind(true);
            root.ws_event(team_snapshot(&[]), cx);
            for worker in ["w1", "w0", "w2"] {
                for kind in ["done", "idle"] {
                    assert!(!shows(root, shown, kind, worker, cx), "{kind} of {worker}");
                }
            }
            // What 調査 started is not in the list any more: it is a worker as the others.
            root.ws_event(
                hub_event(json!({"type": "machine", "machine": team(&["s1", "w1", "o1"])})),
                cx,
            );
            assert!(!shows(root, shown, "done", "o1", cx));
        });
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 3.
    #[cfg(feature = "canary")]
    #[test]
    fn what_muted_workers_ask_and_their_errors_show_where_their_kinds_are_on() {
        run(|root, shown, cx| {
            root.notify = every_kind(true);
            root.ws_event(team_snapshot(&[]), cx);
            for kind in ["permission", "error"] {
                assert!(shows(root, shown, kind, "w1", cx), "{kind}");
                root.notify.kinds.retain(|on| on != kind);
                assert!(!shows(root, shown, kind, "w2", cx), "{kind}, turned off");
            }
        });
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 4.
    #[cfg(feature = "canary")]
    #[test]
    fn orchestrators_show_all_the_same_while_workers_are_muted() {
        run(|root, shown, cx| {
            root.notify = every_kind(true);
            root.ws_event(team_snapshot(&[]), cx);
            for orchestrator in ["s1", "o1"] {
                for kind in ["done", "idle"] {
                    assert!(shows(root, shown, kind, orchestrator, cx), "{kind} of {orchestrator}");
                }
            }
        });
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 5.
    #[cfg(feature = "canary")]
    #[test]
    fn what_muted_workers_did_while_the_connection_was_lost_does_not_show() {
        run(|root, shown, cx| {
            root.notify = every_kind(true);
            root.ws_event(team_snapshot(&[]), cx);
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
            root.ws_event(ws::Event::Connected, cx);
            let missed = [of_kind("done", "w1"), of_kind("idle", "w2"), of_kind("done", "o1")];
            root.ws_event(team_snapshot(&missed), cx);
            assert_eq!(shown.take(), [done("調査")]);
        });
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 7.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn gasho_shows_what_workers_did_whatever_its_settings_say_of_them() {
        run(|root, shown, cx| {
            root.notify = every_kind(true);
            root.ws_event(team_snapshot(&[]), cx);
            for kind in ["done", "idle"] {
                assert!(shows(root, shown, kind, "w1", cx), "{kind}");
            }
        });
    }

    // gpui's web side says that its window is the active one until it is closed, also while the page is not seen
    // (4rtofl/Gasho.GPUI#868).
    #[gpui::test]
    fn the_web_s_app_is_in_front_while_its_window_is_used_and_the_desktop_s_while_one_of_its_windows_is(
        app: &mut TestAppContext,
    ) {
        let in_front = |app: &mut TestAppContext, one_window, window_active| {
            app.update(|cx| super::in_front(one_window, window_active, cx))
        };
        assert!(in_front(app, true, true));
        assert!(!in_front(app, false, true), "the OS says which window is used");

        let (_, cx) = window_for_test(app, |cx| root_for_test("", "", cx));
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        assert!(!in_front(app, true, false), "the page is not seen");
        assert!(in_front(app, false, false));
    }

    // gpui's `App::activate` does nothing on Windows (4rtofl/Gasho.GPUI#1050) and Linux (4rtofl/Gasho.GPUI#1061).
    #[gpui::test]
    fn a_notification_pressed_opens_its_session_and_the_window_itself_comes_to_the_front(app: &mut TestAppContext) {
        let (root, cx) = window_for_test(app, |cx| root_for_test("", "", cx));
        cx.deactivate_window();
        let pressed = Rc::new(RefCell::new(None));
        root.update(cx, |_, cx| {
            let show: Show = Box::new({
                let pressed = pressed.clone();
                move |_, clicked| *pressed.borrow_mut() = Some(clicked)
            });
            let told = serde_json::from_value(told("n1", "s1", false)).unwrap();
            Root::show_notification(&show, &told, &Machines::default(), cx);
        });
        // The tests' window is not Wayland's: it comes to the front as without a token.
        let press = Press {
            activation_token: Some("token".into()),
        };
        pressed.take().expect("it is shown")(press.clone());
        cx.run_until_parked();
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            assert!(matches!(&live.route, Route::Session { session_id, .. } if session_id == "s1"));
        });

        let in_front = |cx: &mut VisualTestContext| cx.cx.update(|cx| super::in_front(false, false, cx));
        assert!(in_front(cx));

        let mut brought = |by_window, press: &Press| {
            cx.deactivate_window();
            // Away from the window, as the press comes: the one being updated cannot be brought.
            cx.cx.update(|cx| bring_to_front(by_window, press, cx));
            cx.run_until_parked();
            in_front(cx)
        };
        assert!(!brought(false, &press), "macOS is asked for the app alone, as before");
        assert!(brought(true, &Press::default()), "no token came with the press");
    }

    // The registration of an app removed and installed again is still in the phone's Keychain, and what it was allowed is
    // not.
    #[test]
    fn the_page_is_asked_to_allow_the_notifications_once_as_the_app_opens_registered_and_with_them_on() {
        run(|root, _, cx| {
            let asked = Rc::new(Cell::new(0));
            root.allow_notices = Box::new({
                let asked = asked.clone();
                move || {
                    asked.set(asked.get() + 1);
                    Box::pin(std::future::ready(Ok(())))
                }
            });
            let mut registered = root.connection.connected_for_test().clone();
            // Nowhere to connect to: the test tells what comes.
            registered.server.clear();
            let mut opens = |enabled, result| {
                root.notify.enabled = enabled;
                root.connect_done(result, cx);
                asked.take()
            };
            assert_eq!(opens(false, Ok(Some(registered.clone()))), 0, "they are off");
            assert_eq!(opens(true, Ok(None)), 0, "it is not registered");
            assert_eq!(opens(true, Err(Error::Unauthorized)), 0, "its registration ended");
            assert_eq!(opens(true, Ok(Some(registered))), 1);
            root.ws_event(snapshot(&[]), cx);
            connect_again(root, &[], cx);
            assert_eq!(asked.get(), 0, "not as it connects again");
        });
    }

    #[test]
    fn a_notification_pressed_before_the_list_came_opens_its_session_once_it_did() {
        run(|root, _, cx| {
            let opened = |root: &Root| match &root.screen {
                Screen::Connected(live) => match &live.route {
                    Route::Session { session_id, .. } => Some(session_id.clone()),
                    _ => None,
                },
                _ => None,
            };
            let before = opened(root);
            root.pressed_notification = Some("n2".into());
            root.open_pressed_notification(cx);
            assert_eq!(opened(root), before, "the list has not come");
            assert_eq!(root.pressed_notification.as_deref(), Some("n2"));
            root.ws_event(snapshot(&[told("n1", "s1", false), told("n2", "s2", false)]), cx);
            assert_eq!(opened(root).as_deref(), Some("s2"));
            assert_eq!(root.pressed_notification, None);
        });
    }

    #[test]
    fn the_first_connection_after_registering_again_shows_nothing() {
        run(|root, shown, cx| {
            root.ws_event(snapshot(&[]), cx);
            let mut registered = root.connection.connected_for_test().clone();
            // Nowhere to connect to: the test tells what comes.
            registered.server.clear();
            root.ws_event(ws::Event::Unauthorized, cx);
            assert!(matches!(root.screen, Screen::Pair));
            root.register_for_test(registered, cx);
            root.ws_event(snapshot(&[told("meanwhile", "s1", false)]), cx);
            assert!(shown.borrow().is_empty(), "{shown:?}");
        });
    }
}
