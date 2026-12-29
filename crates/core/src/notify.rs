// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! OS desktop notifications of gasho-hub's notifications, as Gasho.Web's Web Push settings choose them.

use std::borrow::Cow;
use std::collections::HashSet;
#[cfg(not(any(target_family = "wasm", target_os = "android", target_os = "windows")))]
use std::sync::mpsc;

use crate::config::Notify;
use crate::i18n::{self, JAPANESE};
use crate::not_shown;
use crate::state::{GashoNotification, Machines, SessionInfo};

#[cfg(any(target_os = "android", test))]
pub(crate) mod android;
#[cfg(target_os = "android")]
pub use android::Desktop;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use self::windows::{Desktop, register};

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

/// The most notifications [`missed`] gives, one per session: a computer back from sleep is not to be flooded.
pub const MISSED_SHOWN: usize = 3;
/// How long ago a notification missed may be from (ms): as long as gasho-hub's Web Push is kept for a browser that is
/// off (its `ttlS`).
pub const MISSED_FOR_MS: f64 = 24. * 3600. * 1000.;

/// The notifications to show of those that came while the connection was lost, oldest first: `machines` are as the
/// snapshot of the new connection left them, `known` the ids known before it. The latest of each session, as one takes
/// the place of the last on gasho-web, and the latest [`MISSED_SHOWN`] of them.
///
/// Not told from those known by its time: `at` is of its working server's clock, and one that runs late would lose its.
pub fn missed<'a>(
    machines: &'a Machines,
    known: &HashSet<String>,
    settings: &Notify,
    window_active: bool,
    now: f64,
) -> Vec<&'a GashoNotification> {
    let mut missed: Vec<_> = machines
        .listed_notifications()
        .filter(|n| !known.contains(&n.id) && now - n.at < MISSED_FOR_MS && should_show(settings, n, window_active))
        .collect();
    missed.sort_by(|a, b| b.at.total_cmp(&a.at).then_with(|| b.id.cmp(&a.id)));
    let mut sessions = HashSet::new();
    missed.retain(|n| sessions.insert((&n.machine, &n.session_id)));
    missed.truncate(MISSED_SHOWN);
    missed.reverse();
    missed
}

/// What a desktop notification says, as gasho-hub's Web Push does (`PayloadOf`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The notification's id, by which the web says which was pressed.
    pub id: String,
    /// The session's name.
    pub title: String,
    /// What happened, nothing of the conversation; a plugin's says what its title says.
    pub body: String,
    /// The session it is of: its next one takes its place, where the OS can ([`Desktop`]).
    pub tag: String,
}

/// What the desktop notification of `notification` says. One of a session `machines` have no more says its own title
/// alone, which has the session's name in it.
pub fn notice(notification: &GashoNotification, machines: &Machines) -> Notice {
    let n = notification;
    let (title, body) = match machines.session(&n.machine, &n.session_id) {
        Some((_, session)) if n.plugin.is_some() => (session_name(session), n.title.clone()),
        Some((_, session)) => (session_name(session), kind_text(&n.kind).into()),
        None => (title_of(n), String::new()),
    };
    Notice {
        id: n.id.clone(),
        title,
        body,
        tag: format!("{}/{}", n.machine, n.session_id),
    }
}

/// gasho-hub's `kindText`, in the language the screens are in.
fn kind_text(kind: &str) -> Cow<'static, str> {
    i18n::text(match kind {
        "done" => "app-notice-done",
        "permission" => "app-notice-permission",
        "idle" => "app-notice-idle",
        _ => "app-notice-error",
    })
}

/// What gasho-hub calls a session in its notifications (`sessionLabel`), the title of its conversation before the name
/// it was given.
fn session_name(session: &SessionInfo) -> String {
    let given = |v: &Option<String>| v.clone().filter(|v| !v.is_empty());
    given(&session.title)
        .or_else(|| given(&session.name))
        .or_else(|| {
            let cwd = &session.cwd;
            let folder = cwd.split('/').rfind(|part| !part.is_empty()).unwrap_or(cwd);
            (!cwd.is_empty()).then(|| folder.to_owned())
        })
        .unwrap_or_else(|| session.session_id.chars().take(8).collect())
}

type Clicked = Box<dyn FnOnce() + Send>;

/// Shows the desktop notifications one after another, on a thread of its own, since the OS call waits for the
/// notification service. The click of each is waited for on another thread, of which there are `slots::MAX` at most:
/// a notification over them is shown all the same, and its click opens nothing.
///
/// On Linux, a session's takes the place of its last one while that is still waited on. notify-rust 4.19.0 has no way to
/// do so on macOS (`NSUserNotificationCenter`, by ids it makes itself): there they pile up.
#[cfg(not(any(target_family = "wasm", target_os = "android", target_os = "windows")))]
pub struct Desktop {
    queue: mpsc::Sender<(Notice, Clicked)>,
}

/// The name of the threads that wait for a click.
#[cfg(not(any(target_family = "wasm", target_os = "android", target_os = "windows")))]
const CLICK_THREAD: &str = "notice-click";

#[cfg(not(any(target_family = "wasm", target_os = "android", target_os = "windows")))]
impl Desktop {
    /// `told` is called with what became of each: that it was shown, or why the OS did not. macOS does not say that the
    /// user has not allowed the notifications.
    pub fn start(told: impl Fn(Result<(), String>) + Clone + Send + 'static) -> Self {
        let (queue, notices) = mpsc::channel::<(Notice, Clicked)>();
        std::thread::spawn(move || {
            let mut slots = slots::Slots::default();
            #[cfg(all(unix, not(target_os = "macos")))]
            let mut on_screen = replacing::OnScreen::default();
            for (notice, clicked) in notices {
                // By the connection that showed the last one, as dunst and GNOME Shell tell of the click and the
                // closing to that alone, and in the same slot.
                #[cfg(all(unix, not(target_os = "macos")))]
                if let Some((mut handle, slot)) = on_screen.take(&notice.tag) {
                    handle.summary(&notice.title).body(&notice.body);
                    // In the language the screens are in now.
                    handle.actions.clear();
                    handle.action("default", &i18n::text("app-notification-open"));
                    if handle.update().is_ok() {
                        told(Ok(()));
                        on_screen.wait(notice.tag, handle, slot, clicked);
                        continue;
                    }
                }
                let slot = slots.take();
                let mut notification = notify_rust::Notification::new();
                notification
                    .appname(crate::edition::NAME)
                    .summary(&notice.title)
                    .body(&notice.body);
                // The action a click on its body takes, where the notification service asks for one (XDG's "default").
                #[cfg(all(unix, not(target_os = "macos")))]
                if slot.is_some() {
                    notification.action("default", &i18n::text("app-notification-open"));
                }
                let handle = match notification.show() {
                    Ok(handle) => handle,
                    Err(e) => {
                        told(Err(e.to_string()));
                        continue;
                    }
                };
                told(Ok(()));
                let Some(slot) = slot else {
                    // macOS's is sent here, as the handle is dropped: why it could not be is not told then.
                    drop(handle);
                    continue;
                };
                #[cfg(all(unix, not(target_os = "macos")))]
                on_screen.wait(notice.tag, handle, slot, clicked);
                #[cfg(target_os = "macos")]
                {
                    let told = told.clone();
                    let waiting = std::thread::Builder::new().name(CLICK_THREAD.into()).spawn(move || {
                        let _slot = slot;
                        let waited = handle.wait_for_response(|response: &notify_rust::NotificationResponse| {
                            if response.is_default_action() {
                                clicked();
                            }
                        });
                        // macOS's is sent here, not as the handle is dropped, and its click comes through the app's
                        // main run loop, which gpui runs: that it could not be sent is known here too.
                        if let Err(e) = waited {
                            told(Err(e.to_string()));
                        }
                    });
                    // Without a thread it is as one over the slots, which the closure gave back.
                    drop(waiting);
                }
            }
        });
        Self { queue }
    }

    /// Shows `notice`, and calls `clicked` once it is clicked (gasho-web's `gasho.open`, which opens its session).
    pub fn show(&self, notice: Notice, clicked: Clicked) {
        self.queue.send((notice, clicked)).ok();
    }
}

/// Has the page show the notifications (`gashoHost.notify`, docs/web-host.md).
#[cfg(target_family = "wasm")]
pub struct Desktop {
    told: std::rc::Rc<dyn Fn(Result<(), String>)>,
}

#[cfg(target_family = "wasm")]
impl Desktop {
    /// `told` is called with what became of each: that it was shown, or why the page did not.
    pub fn start(told: impl Fn(Result<(), String>) + Clone + Send + 'static) -> Self {
        Self {
            told: std::rc::Rc::new(told),
        }
    }

    /// Shows `notice`. The page says by its id that it was pressed, even once the app started anew
    /// ([`crate::web_host::on_notification_opened`]): `clicked` is let go of.
    pub fn show(&self, notice: Notice, _clicked: Clicked) {
        let told = self.told.clone();
        wasm_bindgen_futures::spawn_local(async move {
            told(crate::web_host::notify(&notice.id, &notice.title, &notice.body).await);
        });
    }
}

/// How many threads may wait for a click at once.
#[cfg(not(any(target_family = "wasm", target_os = "android", target_os = "windows")))]
mod slots {
    use std::sync::Arc;

    pub const MAX: usize = 8;

    /// Counts the [`Slot`]s taken: the references to this one are they, and its own.
    #[derive(Default)]
    pub struct Slots(Arc<()>);

    /// One thread's, given back as it is dropped, however the thread ends.
    pub struct Slot {
        _taken: Arc<()>,
    }

    impl Slots {
        /// None while [`MAX`] are taken. `&mut`: no other is taken between the count and this one.
        pub fn take(&mut self) -> Option<Slot> {
            (Arc::strong_count(&self.0) <= MAX).then(|| Slot { _taken: self.0.clone() })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn there_are_eight_and_each_comes_back_as_its_thread_ends_even_by_a_panic() {
            let mut slots = Slots::default();
            let mut taken: Vec<_> = (0..8).map(|_| slots.take().unwrap()).collect();
            assert!(slots.take().is_none());

            for panics in [false, true] {
                let slot = taken.pop().unwrap();
                let thread = std::thread::spawn(move || {
                    let _slot = slot;
                    assert!(!panics, "as notify-rust may");
                });
                assert_eq!(thread.join().is_err(), panics);
                taken.push(slots.take().unwrap());
                assert!(slots.take().is_none());
            }
        }
    }
}

/// The notifications whose click is waited for, which the next one of their session takes the place of.
#[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
mod replacing {
    use std::collections::HashMap;
    use std::pin::pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::task::{Context, Poll, Wake};
    use std::thread::{JoinHandle, Thread};

    use notify_rust::{NotificationHandle, NotificationResponse};

    use super::slots::Slot;
    use super::{CLICK_THREAD, Clicked};

    /// The one of each tag.
    #[derive(Default)]
    pub struct OnScreen(HashMap<String, Waiting>);

    struct Waiting {
        /// Gives back what it waited with if it was stopped, and nothing once the notification was clicked or closed.
        thread: JoinHandle<Option<(NotificationHandle, Slot)>>,
        stopped: Arc<AtomicBool>,
    }

    impl OnScreen {
        /// Waits for the click of the notification of `handle`, on a thread of its own.
        pub fn wait(&mut self, tag: String, handle: NotificationHandle, slot: Slot, clicked: Clicked) {
            let stopped = Arc::new(AtomicBool::new(false));
            let thread = std::thread::Builder::new().name(CLICK_THREAD.into()).spawn({
                let stopped = stopped.clone();
                move || {
                    let answered = handle.wait_for_action_async(|response| {
                        if matches!(response, NotificationResponse::Default) {
                            clicked();
                        }
                    });
                    let answered = run_until_stopped(answered, &stopped);
                    answered.is_none().then_some((handle, slot))
                }
            });
            // Without a thread it is as one over the slots, which the closure gave back.
            if let Ok(thread) = thread {
                self.0.insert(tag, Waiting { thread, stopped });
            }
        }

        /// Stops waiting for the click of `tag`'s, for the next one to take its place. None once it was clicked or
        /// closed: the service may give its id to another app's.
        pub fn take(&mut self, tag: &str) -> Option<(NotificationHandle, Slot)> {
            self.0.retain(|_, waiting| !waiting.thread.is_finished());
            let Waiting { thread, stopped } = self.0.remove(tag)?;
            stopped.store(true, Ordering::Release);
            thread.thread().unpark();
            // notify-rust panics when its connection is lost: nothing is there to take the place of.
            thread.join().ok().flatten()
        }
    }

    /// Runs `future` on this thread until it is done, or None once `stopped` is set and the thread is unparked.
    fn run_until_stopped<F: Future>(future: F, stopped: &AtomicBool) -> Option<F::Output> {
        struct Unpark(Thread);
        impl Wake for Unpark {
            fn wake(self: Arc<Self>) {
                self.0.unpark();
            }
        }
        let waker = Arc::new(Unpark(std::thread::current())).into();
        let mut future = pin!(future);
        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut Context::from_waker(&waker)) {
                return Some(output);
            }
            if stopped.load(Ordering::Acquire) {
                return None;
            }
            std::thread::park();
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
        let mut machines = Machines::default();
        machines.notifications = notifications;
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
        assert_eq!(label(session(None, None, "/")), is("/", done));
        assert_eq!(label(session(None, None, "")), is("01234567", done));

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
