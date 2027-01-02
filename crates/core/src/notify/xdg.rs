// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Linux's notifications, asked of the desktop's notification service over D-Bus (the Desktop Notifications spec), and
//! not with notify-rust: 4.19.0 does not read the `ActivationToken` that comes with a press, and keeps its connection
//! to itself, the only one that dunst and GNOME Shell tell of the press.
//!
//! All are asked for by one connection, kept open for as long as the app runs: once the connection that showed the
//! first of an app's notifications is closed, GNOME Shell drops all of the app's (4rtofl/Gasho.GPUI#1199).

use std::collections::HashMap;
use std::sync::{Arc, Weak, mpsc};

use futures_lite::StreamExt;
use url::Url;
use zbus::message::{self, Message, Sequence};
use zbus::{Connection, Error, MatchRule, MessageStream, Variant};

use super::{Clicked, Notice, Press};
use crate::{app_icon, edition, i18n};

/// The service's name on the bus, and its interface's.
const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

enum Event {
    Show(Notice, Clicked),
    /// A signal, by the connection of this number ([`OnScreen::number`]).
    Told(u32, Message),
}

/// Shows the desktop notifications one after another, on a thread of its own, since the call waits for the notification
/// service. The same thread is told of the presses, so that none waits for one. A session's takes the place of its last
/// one while that is on screen.
pub struct Desktop {
    /// The one strong reference: the threads end once it is dropped.
    queue: Arc<mpsc::Sender<Event>>,
}

impl Desktop {
    /// `told` is called with what became of each: that it was shown, or why the service did not.
    pub fn start(told: impl Fn(Result<(), String>) + Send + 'static) -> Self {
        let (queue, events) = mpsc::channel();
        let queue = Arc::new(queue);
        let signals = Arc::downgrade(&queue);
        std::thread::spawn(move || {
            let mut on_screen: Option<OnScreen> = None;
            let mut connections = 0;
            for event in events {
                match event {
                    Event::Show(notice, clicked) => {
                        let shown = zbus::block_on(async {
                            if let Some(on_screen) = &mut on_screen {
                                match on_screen.ask(&notice).await {
                                    // The connection was lost: by a new one, once.
                                    Err(Error::InputOutput(_)) => {}
                                    asked => return asked.map(|asked| on_screen.put(notice.tag, asked, clicked)),
                                }
                            }
                            connections += 1;
                            let connection = Connection::session().await?;
                            let on_screen =
                                on_screen.insert(OnScreen::by(connection, connections, signals.clone()).await?);
                            let asked = on_screen.ask(&notice).await?;
                            on_screen.put(notice.tag, asked, clicked);
                            Ok(())
                        });
                        told(shown.map_err(|e: Error| e.to_string()));
                    }
                    Event::Told(by, signal) => {
                        if let Some(on_screen) = &mut on_screen
                            && on_screen.number == by
                        {
                            on_screen.told(&signal);
                        }
                    }
                }
            }
            // The thread that listens has the connection, too.
            if let Some(OnScreen { connection, .. }) = on_screen {
                zbus::block_on(connection.close()).ok();
            }
        });
        Self { queue }
    }

    /// Shows `notice`, and calls `clicked` once it is clicked (gasho-web's `gasho.open`, which opens its session).
    pub fn show(&self, notice: Notice, clicked: Clicked) {
        self.queue.send(Event::Show(notice, clicked)).ok();
    }
}

/// The app's notifications on screen.
struct OnScreen {
    connection: Connection,
    /// Tells the connection from the one before, whose signals may come late.
    number: u32,
    /// The one of each session, by its notice's tag.
    shown: HashMap<String, Shown>,
}

struct Shown {
    id: u32,
    /// When the service said it is shown: what it told before that is of the one before, which may have had the id.
    since: Sequence,
    activation_token: Option<String>,
    clicked: Clicked,
}

impl OnScreen {
    /// None yet, those to come by `connection`. What the service tells of them goes to `queue`.
    async fn by(connection: Connection, number: u32, queue: Weak<mpsc::Sender<Event>>) -> zbus::Result<Self> {
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .interface(SERVICE)
            .path(PATH)
            .build()?;
        let signals = MessageStream::for_match_rule(rule, &connection, None).await?;
        let owner = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .sender("org.freedesktop.DBus")
            .interface("org.freedesktop.DBus")
            .member("NameOwnerChanged")
            .add_arg(SERVICE)
            .build()?;
        let mut signals = MessageStream::for_match_rule(owner, &connection, None)
            .await?
            .or(signals);
        // On a thread that does nothing else: zbus reads no reply either while the signals of all the apps, which some
        // services tell to all, fill the stream.
        std::thread::Builder::new().name("notice-click".into()).spawn(move || {
            while let Some(Ok(signal)) = zbus::block_on(signals.next())
                && let Some(queue) = queue.upgrade()
            {
                queue.send(Event::Told(number, signal)).ok();
            }
        })?;
        Ok(Self {
            connection,
            number,
            shown: HashMap::new(),
        })
    }

    /// Asks for `notice`, in the place of the last one of its session where that is on screen: what [`OnScreen::put`]
    /// takes.
    async fn ask(&self, notice: &Notice) -> zbus::Result<(u32, Sequence)> {
        let last = self.shown.get(&notice.tag).map_or(0, |last| last.id);
        let asked = notify(&self.connection, notice, last).await;
        if last != 0 && asked.is_err() {
            // The service may refuse an id that is gone by now, as GNOME Shell does one of another connection's.
            return notify(&self.connection, notice, 0).await;
        }
        asked
    }

    /// Keeps the notification of `tag` that was shown.
    fn put(&mut self, tag: String, (id, since): (u32, Sequence), clicked: Clicked) {
        // One of another session that had the id is gone: a service that started anew gives its ids again.
        self.shown.retain(|_, shown| shown.id != id);
        let shown = Shown {
            id,
            since,
            activation_token: None,
            clicked,
        };
        self.shown.insert(tag, shown);
    }

    /// Takes in a signal of the service, which may be of another app's notification, or the bus's of the service.
    fn told(&mut self, signal: &Message) {
        let (header, body) = (signal.header(), signal.body());
        match header.member().map(|member| member.as_str()) {
            Some("ActivationToken") => {
                if let Ok((id, token)) = body.deserialize::<(u32, String)>()
                    && let Some(shown) = self.shown.values_mut().find(|shown| shown.is_told_of(id, signal))
                {
                    shown.activation_token = Some(token);
                }
            }
            Some("ActionInvoked") => {
                if let Ok((id, action)) = body.deserialize::<(u32, &str)>()
                    && let Some(shown) = self.take(id, signal)
                    && action == "default"
                {
                    (shown.clicked)(Press {
                        activation_token: shown.activation_token,
                    });
                }
            }
            Some("NotificationClosed") => {
                if let Ok((id, _reason)) = body.deserialize::<(u32, u32)>() {
                    self.take(id, signal);
                }
            }
            // Another service, or none: those shown until then are gone, and their ids may be of others.
            Some("NameOwnerChanged") => self.shown.retain(|_, shown| shown.since > signal.recv_position()),
            _ => {}
        }
    }

    /// Lets go of the one `signal` tells of by `id`: the service may give its id to another app's.
    fn take(&mut self, id: u32, signal: &Message) -> Option<Shown> {
        self.shown
            .extract_if(|_, shown| shown.is_told_of(id, signal))
            .next()
            .map(|(_, shown)| shown)
    }
}

impl Shown {
    fn is_told_of(&self, id: u32, signal: &Message) -> bool {
        self.id == id && self.since < signal.recv_position()
    }
}

/// Asks for `notice` in the place of the notification of the id `replaces`, or of none by 0, and gives its id and
/// when the service said it is shown.
async fn notify(connection: &Connection, notice: &Notice, replaces: u32) -> zbus::Result<(u32, Sequence)> {
    // What a click on the notification takes, where the service asks for one.
    let open = i18n::text("app-notification-open");
    let actions: &[&str] = &["default", &open];
    let (entry, icon) = shown_as();
    let reply = connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some(SERVICE),
            "Notify",
            &(
                edition::NAME,
                replaces,
                icon,
                &notice.title,
                &notice.body,
                actions,
                HashMap::from([("desktop-entry", Variant::from(entry))]),
                // For as long as the service has it.
                -1i32,
            ),
        )
        .await?;
    Ok((reply.body().deserialize()?, reply.recv_position()))
}

/// The app's desktop entry, and the icon that [`app_icon::show`] or a package put, by its file: by a name, mako looks for
/// one under `/usr/share` alone. Empty, which is none, where there is no icon.
fn shown_as() -> (String, String) {
    let var = |name: &str| std::env::var_os(name);
    let dirs: Vec<_> = app_icon::data_dir(var)
        .into_iter()
        .chain(app_icon::system_data_dirs(var))
        .collect();
    let (entry, icon) = app_icon::notified_as(&dirs);
    let icon = icon.and_then(|icon| Url::from_file_path(icon).ok());
    (entry, icon.map(String::from).unwrap_or_default())
}

#[cfg(test)]
mod tests;
