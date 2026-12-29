// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The desktop notifications as the OS's service sees them (crates/core/src/notify.rs, 4rtofl/Gasho.GPUI#950), with a
//! stand-in for the session bus and its org.freedesktop.Notifications. A program of its own: it writes the environment,
//! where the bus is found.

#![cfg(target_os = "linux")]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, mpsc};
use std::time::{Duration, Instant};

use ashpd::zbus::Message;
use ashpd::zbus::zvariant::serialized::{Context, Data};
use ashpd::zbus::zvariant::{LE, Value};
use gasho_gpui_core::i18n::{ENGLISH, JAPANESE, use_language};
use gasho_gpui_core::notify::{Desktop, Notice, Press};

/// The most threads that wait for a click.
const CAP: usize = 8;

/// What Notify is called with: the app, the id to take the place of, the icon, the title, the body, the actions, the
/// hints and the timeout.
type Notify<'a> = (
    &'a str,
    u32,
    &'a str,
    &'a str,
    &'a str,
    Vec<&'a str>,
    HashMap<&'a str, Value<'a>>,
    i32,
);

/// What the service was asked to show.
#[derive(Clone, Debug)]
struct Shown {
    id: u32,
    title: String,
    /// What it calls the click, where it asks to be told of it.
    opens: Option<String>,
}

impl Shown {
    fn clickable(&self) -> bool {
        self.opens.is_some()
    }
}

#[derive(Default)]
struct Service {
    /// All it was asked to show, in order.
    shown: Vec<Shown>,
    /// Those on screen, by id: who asked for each last, the one alone that hears of it, as dunst and GNOME Shell do.
    on_screen: HashMap<u32, usize>,
    /// The connections open now.
    connections: HashMap<usize, UnixStream>,
    last_connection: usize,
    last_id: u32,
}

type Shared = Arc<Mutex<Service>>;

/// The stand-in all the tests of this program share, as they do the environment: one test at a time has it.
fn service() -> (MutexGuard<'static, ()>, Shared) {
    static SERVICE: LazyLock<Shared> = LazyLock::new(|| {
        let name = format!("gasho-notify-test-{}", std::process::id());
        let listener = UnixListener::bind_addr(&SocketAddr::from_abstract_name(&name).unwrap()).unwrap();
        // SAFETY: the tests of this program begin here, one at a time, and no other thread reads the environment yet.
        unsafe { std::env::set_var("DBUS_SESSION_BUS_ADDRESS", format!("unix:abstract={name}")) };
        let service = Shared::default();
        let shared = service.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let shared = shared.clone();
                std::thread::spawn(move || serve(stream.unwrap(), &shared));
            }
        });
        service
    });
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let service = SERVICE.clone();
    // What the test before left on screen.
    let left: Vec<u32> = service.lock().unwrap().on_screen.keys().copied().collect();
    left.into_iter().for_each(|id| close(&service, id));
    until("the connections of the test before to close", || {
        connections(&service) == 0
    });
    service.lock().unwrap().shown.clear();
    (turn, service)
}

/// Answers one connection until it is closed.
fn serve(stream: UnixStream, service: &Shared) {
    let connection = {
        let mut service = service.lock().unwrap();
        service.last_connection += 1;
        let connection = service.last_connection;
        service.connections.insert(connection, stream.try_clone().unwrap());
        connection
    };
    let mut reader = BufReader::new(stream);
    authenticate(&mut reader);
    while let Some(message) = read_message(&mut reader) {
        answer(&message, connection, &mut service.lock().unwrap());
    }
    service.lock().unwrap().connections.remove(&connection);
}

/// The D-Bus specification's "Authentication Protocol", which lets everyone in.
fn authenticate(reader: &mut BufReader<UnixStream>) {
    let mut line = String::new();
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        let answer: &[u8] = match line.trim_matches(['\0', '\r', '\n']) {
            "BEGIN" => return,
            "NEGOTIATE_UNIX_FD" => b"ERROR\r\n",
            _ => b"OK 0123456789abcdef0123456789abcdef\r\n",
        };
        reader.get_mut().write_all(answer).unwrap();
    }
}

/// The next message, or None once the connection is closed.
fn read_message(reader: &mut impl Read) -> Option<Message> {
    let mut bytes = vec![0; 16];
    reader.read_exact(&mut bytes).ok()?;
    let len = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let whole = 16 + len(12).next_multiple_of(8) + len(4);
    bytes.resize(whole, 0);
    reader.read_exact(&mut bytes[16..]).ok()?;
    // SAFETY: they are the bytes of a whole message, as zbus wrote it at the other end.
    Some(unsafe { Message::from_bytes(Data::new(bytes, Context::new_dbus(LE, 0))) }.unwrap())
}

fn send(message: &Message, connection: usize, service: &mut Service) {
    if let Some(mut stream) = service.connections.get(&connection) {
        // It may have been closed at the other end.
        stream.write_all(message.data()).ok();
    }
}

fn answer(message: &Message, connection: usize, service: &mut Service) {
    let header = message.header();
    let reply = Message::method_return(&header).unwrap();
    let reply = match header.member().unwrap().as_str() {
        "Hello" => reply.build(&format!(":1.{connection}")),
        "Notify" => {
            let body = message.body();
            let (_, replaces, _, title, _, actions, _, _): Notify = body.deserialize().unwrap();
            let id = if service.on_screen.contains_key(&replaces) {
                replaces
            } else {
                service.last_id += 1;
                service.last_id
            };
            service.on_screen.insert(id, connection);
            service.shown.push(Shown {
                id,
                title: title.to_owned(),
                // Each is its name and what it is called, one after the other.
                opens: actions
                    .iter()
                    .position(|&action| action == "default")
                    .map(|at| actions[at + 1].to_owned()),
            });
            reply.build(&id)
        }
        // AddMatch: each connection hears of its own notifications alone in any case.
        _ => reply.build(&()),
    };
    send(&reply.unwrap(), connection, service);
}

/// The person closes the notification.
fn close(service: &Shared, id: u32) {
    let mut service = service.lock().unwrap();
    let connection = service.on_screen.remove(&id).unwrap();
    send(&signal("NotificationClosed", &(id, 2_u32)), connection, &mut service);
}

/// The person clicks the notification, and the service has a token for the app's window, as mako does on Wayland.
fn click_with_token(service: &Shared, id: u32, token: &str) {
    {
        let mut service = service.lock().unwrap();
        let connection = service.on_screen[&id];
        send(&signal("ActivationToken", &(id, token)), connection, &mut service);
    }
    click(service, id);
}

/// The person clicks the notification, which closes it.
fn click(service: &Shared, id: u32) {
    {
        let mut service = service.lock().unwrap();
        let connection = service.on_screen[&id];
        send(&signal("ActionInvoked", &(id, "default")), connection, &mut service);
    }
    close(service, id);
}

fn signal<B: serde::Serialize + ashpd::zbus::zvariant::DynamicType>(name: &str, body: &B) -> Message {
    let service = "org.freedesktop.Notifications";
    Message::signal("/org/freedesktop/Notifications", service, name)
        .unwrap()
        .sender(":1.0")
        .unwrap()
        .build(body)
        .unwrap()
}

#[track_caller]
fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(10), "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// How many connections are open: each notification waited on has its own.
fn connections(service: &Shared) -> usize {
    service.lock().unwrap().connections.len()
}

/// How many threads wait for a click.
fn waiting() -> usize {
    std::fs::read_dir("/proc/self/task")
        .unwrap()
        // A thread may end as it is read.
        .filter_map(|task| std::fs::read_to_string(task.unwrap().path().join("comm")).ok())
        .filter(|name| name.trim_end() == "notice-click")
        .count()
}

/// The title of the notification that was clicked, and its press.
type Opened = (String, Press);

/// The desktop notifications of the app, and what became of them.
struct App {
    desktop: Desktop,
    told: mpsc::Receiver<Result<(), String>>,
    clicked: (mpsc::Sender<Opened>, mpsc::Receiver<Opened>),
}

impl App {
    fn start() -> Self {
        let (tell, told) = mpsc::channel();
        Self {
            desktop: Desktop::start(move |result| {
                tell.send(result).ok();
            }),
            told,
            clicked: mpsc::channel(),
        }
    }

    /// Shows a notification of `session`, and gives what the service was asked for.
    #[track_caller]
    fn show(&self, service: &Shared, session: &str, title: &str) -> Shown {
        let notice = Notice {
            id: title.into(),
            title: title.into(),
            body: "応答が終わりました".into(),
            tag: format!("m1/{session}"),
        };
        let (clicked, title) = (self.clicked.0.clone(), title.to_owned());
        self.desktop.show(
            notice,
            Box::new(move |press| {
                clicked.send((title, press)).ok();
            }),
        );
        self.told
            .recv_timeout(Duration::from_secs(10))
            .expect("told of it")
            .expect("shown");
        // The thread that waits asks for the signals once it is told: a moment for it to listen.
        std::thread::sleep(Duration::from_millis(100));
        service.lock().unwrap().shown.last().unwrap().clone()
    }

    #[track_caller]
    fn assert_opens(&self, title: &str) {
        self.assert_opens_by(title, None);
    }

    /// Opens the one of `title`, by the `token` the service told.
    #[track_caller]
    fn assert_opens_by(&self, title: &str, token: Option<&str>) {
        let press = Press {
            activation_token: token.map(Into::into),
        };
        let opened = self.clicked.1.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(opened, (title.to_owned(), press));
    }

    fn assert_opens_nothing(&self) {
        let opened = self.clicked.1.recv_timeout(Duration::from_millis(200));
        assert_eq!(opened, Err(mpsc::RecvTimeoutError::Timeout));
    }
}

#[test]
fn no_more_than_eight_threads_wait_and_those_over_are_shown_all_the_same() {
    let (_turn, service) = service();
    let app = App::start();
    let shown: Vec<Shown> = (0..12)
        .map(|i| app.show(&service, &format!("s{i}"), &format!("n{i}")))
        .collect();

    let titles: Vec<&str> = shown.iter().map(|n| n.title.as_str()).collect();
    assert_eq!(titles, (0..12).map(|i| format!("n{i}")).collect::<Vec<_>>());
    assert_eq!(service.lock().unwrap().on_screen.len(), 12);
    until("those over to be let go of", || connections(&service) <= CAP);
    assert_eq!((connections(&service), waiting()), (CAP, CAP));
    // Those over do not offer what nobody would hear.
    let clickable: Vec<bool> = shown.iter().map(|n| n.clickable()).collect();
    assert_eq!(clickable, (0..12).map(|i| i < CAP).collect::<Vec<_>>());

    click(&service, shown[3].id);
    app.assert_opens("n3");
}

#[test]
fn a_notification_clicked_or_closed_gives_its_place_to_the_next_one() {
    let (_turn, service) = service();
    let app = App::start();
    let shown: Vec<Shown> = (0..CAP)
        .map(|i| app.show(&service, &format!("s{i}"), &format!("n{i}")))
        .collect();
    assert!(!app.show(&service, "over", "over").clickable());

    close(&service, shown[0].id);
    click(&service, shown[1].id);
    app.assert_opens("n1");
    until("two places", || waiting() == CAP - 2);

    let next = app.show(&service, "next", "next");
    let last = app.show(&service, "last", "last");
    assert!(next.clickable() && last.clickable());
    assert_eq!(waiting(), CAP);
    assert!(!app.show(&service, "over again", "over again").clickable());
    click(&service, last.id);
    app.assert_opens("last");
}

#[test]
fn a_session_s_notifications_take_one_place_and_the_click_opens_the_latest() {
    let (_turn, service) = service();
    let app = App::start();
    let first = app.show(&service, "s1", "n0");
    for i in 1..12 {
        let next = app.show(&service, "s1", &format!("n{i}"));
        // On the first one's place, and as it is clicked still.
        assert_eq!((next.id, next.clickable()), (first.id, true));
        assert_eq!(next.title, format!("n{i}"));
    }
    assert_eq!((connections(&service), waiting()), (1, 1));
    // In the language the screens are in by then.
    use_language(&ENGLISH);
    let english = app.show(&service, "s1", "n12");
    use_language(&JAPANESE);
    assert_eq!((english.id, english.opens.as_deref()), (first.id, Some("Open")));

    click(&service, first.id);
    app.assert_opens("n12");
    app.assert_opens_nothing();
    until("its thread to end", || waiting() == 0);

    // Clicked, and gone: the next one is a new one.
    let next = app.show(&service, "s1", "next");
    assert_ne!(next.id, first.id);
    click(&service, next.id);
    app.assert_opens("next");
}

// 4rtofl/Gasho.GPUI#1061
#[test]
fn the_click_comes_with_the_token_told_before_it_also_on_one_that_took_the_place_of_another() {
    let (_turn, service) = service();
    let app = App::start();
    let first = app.show(&service, "s1", "n0");
    click_with_token(&service, first.id, "of n0");
    app.assert_opens_by("n0", Some("of n0"));

    let next = app.show(&service, "s1", "n1");
    let replaced = app.show(&service, "s1", "n2");
    assert_eq!(replaced.id, next.id);
    click_with_token(&service, next.id, "of n2");
    app.assert_opens_by("n2", Some("of n2"));
    app.assert_opens_nothing();
}
