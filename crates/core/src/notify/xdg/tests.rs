// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::os::unix::net::UnixStream;
use std::time::Duration;

use futures_lite::future;
use zbus::{DynamicType, Guid, OwnedVariant, connection};

use super::*;

/// The arguments of `Notify`.
type Asked = (
    String,
    u32,
    String,
    String,
    String,
    Vec<String>,
    HashMap<String, OwnedVariant>,
    i32,
);

/// A notification service. No bus is between it and the app, so that the desktop of who runs the tests is asked for
/// nothing.
struct Service {
    connection: Connection,
    calls: MessageStream,
}

impl Service {
    /// The service, and the app's connection to it.
    async fn start() -> (Self, Connection) {
        let (app, service) = UnixStream::pair().unwrap();
        let (app, connection) = future::try_zip(
            connection::Builder::unix_stream(app).p2p().build(),
            connection::Builder::unix_stream(service)
                .p2p()
                .server(Guid::generate())
                .build(),
        )
        .await
        .unwrap();
        let calls = MessageStream::from(&connection);
        (Self { connection, calls }, app)
    }

    /// Answers `asking` with the id `id`: what it was asked, and what came of it.
    async fn answer<T>(&mut self, id: u32, asking: impl Future<Output = zbus::Result<T>>) -> (Asked, T) {
        let answered = async {
            let call = self.calls.next().await.expect("the service is asked")?;
            assert_eq!(call.header().member().unwrap(), "Notify");
            let asked: Asked = call.body().deserialize()?;
            self.connection.reply(&call.header(), &id).await?;
            Ok(asked)
        };
        future::try_zip(answered, asking).await.unwrap()
    }

    fn tell(&self, signal: &str, said: &(impl serde::Serialize + DynamicType)) {
        zbus::block_on(self.connection.emit_signal(None::<&str>, PATH, SERVICE, signal, said)).unwrap();
    }
}

/// As the bus tells that another service took the name.
async fn tell_owner_changed(bus: &Connection) {
    let dbus = "org.freedesktop.DBus";
    let changed = Message::signal("/org/freedesktop/DBus", dbus, "NameOwnerChanged")
        .sender(dbus)
        .build(&(SERVICE, ":1.7", ":1.8"))
        .unwrap();
    bus.send(&changed).await.unwrap();
}

fn notice() -> Notice {
    Notice {
        id: "n1".into(),
        title: "設計".into(),
        body: "応答が終わりました".into(),
        tag: "m1/s1".into(),
    }
}

/// The app, as the thread of its [`Desktop`] has it. What waits for a signal is not within a `block_on`, whose thread
/// would have to read it.
struct App {
    on_screen: OnScreen,
    events: mpsc::Receiver<Event>,
    _queue: Arc<mpsc::Sender<Event>>,
    clicked: (mpsc::Sender<Press>, mpsc::Receiver<Press>),
}

impl App {
    fn start() -> (Service, Self) {
        let (service, connection) = zbus::block_on(Service::start());
        let (queue, events) = mpsc::channel();
        let queue = Arc::new(queue);
        let app = Self {
            on_screen: zbus::block_on(OnScreen::by(connection, 1, Arc::downgrade(&queue))).unwrap(),
            events,
            _queue: queue,
            clicked: mpsc::channel(),
        };
        (service, app)
    }

    /// Shows a notice of the one session, which `service` gives the id `id`: what it was asked.
    fn show(&mut self, service: &mut Service, id: u32) -> Asked {
        let (asked, shown) = zbus::block_on(service.answer(id, self.on_screen.ask(&notice())));
        self.put(shown);
        asked
    }

    fn put(&mut self, shown: (u32, Sequence)) {
        let clicked = self.clicked.0.clone();
        let clicked = Box::new(move |press| clicked.send(press).unwrap());
        self.on_screen.put(notice().tag, shown, clicked);
    }

    /// Takes in the next `count` signals: the press they made, if any.
    fn hear(&mut self, count: usize) -> Option<Press> {
        for _ in 0..count {
            match self.events.recv_timeout(Duration::from_secs(10)).unwrap() {
                Event::Told(_, signal) => self.on_screen.told(&signal),
                Event::Show(..) => panic!("not a signal"),
            }
        }
        self.clicked.1.try_recv().ok()
    }
}

/// A service that shows a notice by the id 7, and the app.
fn shown() -> (Service, App) {
    let (mut service, mut app) = App::start();
    app.show(&mut service, 7);
    (service, app)
}

fn press(token: &str) -> Press {
    Press {
        activation_token: Some(token.into()),
    }
}

#[test]
fn a_notification_has_the_app_s_name_its_icon_s_file_and_its_desktop_entry() {
    let (mut service, mut app) = App::start();
    let asked = app.show(&mut service, 7);
    // The one that takes its place has them, too.
    let next = app.show(&mut service, 7);
    for (asked, place) in [(asked, 0), (next, 7)] {
        let (name, replaces, icon, title, body, actions, hints, timeout) = asked;
        assert_eq!((name.as_str(), replaces, timeout), (edition::NAME, place, -1));
        assert_eq!((title.as_str(), body.as_str()), ("設計", "応答が終わりました"));
        assert_eq!(actions, ["default", "開く"]);
        // By its file: mako looks for a name under /usr/share alone, and the app's icon is under the user's folder. None
        // where the app was never started: there is no file.
        let var = |name: &str| std::env::var_os(name);
        let dirs: Vec<_> = app_icon::data_dir(var)
            .into_iter()
            .chain(app_icon::system_data_dirs(var))
            .collect();
        let (entry, file) = app_icon::notified_as(&dirs);
        let icon = (!icon.is_empty()).then(|| Url::parse(&icon).unwrap().to_file_path().unwrap());
        assert_eq!(icon, file);
        assert_eq!(<&str>::try_from(&*hints["desktop-entry"]).unwrap(), entry);
    }
}

#[test]
fn a_press_comes_with_the_token_told_right_before_it() {
    let (service, mut app) = shown();
    service.tell("ActivationToken", &(7u32, "token"));
    // Those of another notification are told to all, too.
    service.tell("ActivationToken", &(8u32, "another's"));
    service.tell("ActionInvoked", &(8u32, "default"));
    assert_eq!(app.hear(3), None);
    service.tell("ActionInvoked", &(7u32, "default"));
    assert_eq!(app.hear(1), Some(press("token")));
}

#[test]
fn what_was_told_of_a_notification_is_not_of_the_one_that_took_its_place() {
    let (mut service, mut app) = shown();
    // It closes as its next one is asked for, which dunst shows by the same id all the same.
    service.tell("ActivationToken", &(7u32, "of the last one"));
    service.tell("NotificationClosed", &(7u32, 1u32));
    assert_eq!(app.show(&mut service, 7).1, 7);
    service.tell("ActionInvoked", &(7u32, "default"));
    assert_eq!(app.hear(3), Some(Press::default()));

    // mako gives it a new one.
    app.show(&mut service, 7);
    assert_eq!(app.show(&mut service, 8).1, 7);
    service.tell("NotificationClosed", &(7u32, 3u32));
    service.tell("ActivationToken", &(8u32, "token"));
    service.tell("ActionInvoked", &(8u32, "default"));
    assert_eq!(app.hear(3), Some(press("token")));
}

#[test]
fn one_refused_the_place_of_the_last_is_shown_as_a_new_one() {
    let (mut service, mut app) = shown();
    // As GNOME Shell does.
    let refused = async {
        let call = service.calls.next().await.expect("the service is asked")?;
        let error = "org.freedesktop.DBus.Error.InvalidArgs";
        let why = "Invalid notification ID";
        service.connection.reply_error(&call.header(), error, &why).await?;
        let call = service.calls.next().await.expect("the service is asked again")?;
        service.connection.reply(&call.header(), &8u32).await?;
        call.body().deserialize::<Asked>()
    };
    let (asked, shown) = zbus::block_on(future::try_zip(refused, app.on_screen.ask(&notice()))).unwrap();
    app.put(shown);
    assert_eq!(asked.1, 0);
    service.tell("ActionInvoked", &(8u32, "default"));
    assert_eq!(app.hear(1), Some(Press::default()));
}

#[test]
fn one_closed_was_not_pressed() {
    let (mut service, mut app) = shown();
    service.tell("NotificationClosed", &(7u32, 1u32));
    // By now of another app's.
    service.tell("ActionInvoked", &(7u32, "default"));
    assert_eq!(app.hear(2), None);
    assert_eq!(app.show(&mut service, 9).1, 0);
}

#[test]
fn what_another_service_showed_is_not_taken_the_place_of() {
    let (mut service, mut app) = shown();
    zbus::block_on(tell_owner_changed(&service.connection));
    app.hear(1);
    // By now of another app's.
    assert_eq!(app.show(&mut service, 8).1, 0);

    // The service that starts as it is first asked has the name before it answers.
    zbus::block_on(tell_owner_changed(&service.connection));
    assert_eq!(app.show(&mut service, 9).1, 8);
    app.hear(1);
    assert_eq!(app.show(&mut service, 9).1, 9);
}
