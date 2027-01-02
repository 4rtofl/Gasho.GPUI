// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on the web: the page opens the socket (`gashoHost.webSocket`, docs/web-host.md), and one task of the page's
//! does in order what [`Link`] says of what happens.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use async_channel::{Receiver, Sender};
use js_sys::{Function, Promise};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_time::Instant;

use super::link::{Link, SocketEvent, Step};
use super::{Event, Options, Outgoing, client_url, mismatch_of};
use crate::config::Device;
use crate::hub::{self, Agent, Error, ProtocolMismatch};
use crate::runlog;
use crate::state::{self, ClientToHub};
use crate::web_host::{self, HostSocket, field};

/// What the task is told: with the number of the attempt to connect it is of, where it is of one.
enum Told {
    Health(u64, Result<Option<ProtocolMismatch>, String>),
    Socket(u64, SocketEvent),
    Queued(u64, Outgoing),
    Check,
    Stop,
    /// The time [`Task::wake_at`] asked for has come.
    Due,
}

/// The task that keeps the connection. Dropping it stops the task, which then sends no more events.
pub struct Client {
    stop: Arc<AtomicBool>,
    /// The number of the attempt whose connection is open, 0 while none is: [`Client::send`] fails then.
    online: Arc<AtomicU64>,
    tell: Sender<Told>,
}

impl Client {
    /// Opens `/ws/client` of the gasho-hub at `server` as `device`, sending what happens to `emit` in the task.
    pub fn start(
        server: &str,
        device: &Device,
        options: Options,
        emit: impl FnMut(Event) + Send + 'static,
    ) -> Result<Self, Error> {
        Self::spawn(server, device, options, None, emit)
    }

    /// The hub may have changed versions between socket connections.
    pub fn start_checked(
        server: &str,
        device: &Device,
        options: Options,
        agent: Agent,
        emit: impl FnMut(Event) + Send + 'static,
    ) -> Result<Self, Error> {
        Self::spawn(server, device, options, Some((agent, server.to_owned())), emit)
    }

    fn spawn(
        server: &str,
        device: &Device,
        options: Options,
        health_check: Option<(Agent, String)>,
        emit: impl FnMut(Event) + Send + 'static,
    ) -> Result<Self, Error> {
        let stop = Arc::new(AtomicBool::new(false));
        let online = Arc::new(AtomicU64::new(0));
        let (tell, told) = async_channel::unbounded();
        let task = Task {
            url: client_url(server)?,
            cookie: hub::cookie(device),
            connect_timeout: options.connect_timeout,
            link: Link::new(options, health_check.is_some()),
            health_check,
            socket: None,
            due: None,
            stop: stop.clone(),
            online: online.clone(),
            tell: tell.clone(),
            emit: Box::new(emit),
        };
        spawn_local(task.run(told));
        Ok(Self { stop, online, tell })
    }

    /// Sends `message` on the connection open now. A message the connection ends before sending is dropped, not sent on
    /// the next one: gasho-hub does not answer it, as for one lost on the way.
    pub fn send(&self, message: &ClientToHub) -> Result<(), Error> {
        self.queue(|| Outgoing::of(message))
    }

    /// Sends what `build` makes, as [`Client::send`] sends a message, made once the caller is done.
    pub fn send_with(&self, build: impl FnOnce() -> ClientToHub + Send + 'static) -> Result<(), Error> {
        self.queue(|| Ok(Outgoing::Build(Box::new(build))))
    }

    fn queue(&self, outgoing: impl FnOnce() -> Result<Outgoing, Error>) -> Result<(), Error> {
        let not_connected = || Error::Other(state::not_connected().into());
        let attempt = self.online.load(Ordering::SeqCst);
        if self.stop.load(Ordering::SeqCst) || attempt == 0 {
            return Err(not_connected());
        }
        let queued = self.tell.try_send(Told::Queued(attempt, outgoing()?));
        queued.map_err(|_| not_connected())
    }

    /// Has the task connect at once where it waits to, from the shortest wait on again, or ask gasho-hub at once
    /// whether an open connection still is: what a phone that slept, or a network that changed, leaves looks open.
    pub fn check(&self) {
        self.tell.try_send(Told::Check).ok();
    }

    /// Asks the task to close the connection and end.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.tell.try_send(Told::Stop).ok();
    }

    /// [`Self::stop`]: nothing waits on the web. The task was asked first, so it closes the connection before the page
    /// is asked what the caller asks it next.
    pub fn join(self) {}
}

impl Drop for Client {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A socket the page opened, with what it calls as long as it is open.
struct Socket {
    host: HostSocket,
    _on: Closure<dyn FnMut(JsValue)>,
}

struct Task {
    url: String,
    cookie: String,
    connect_timeout: Duration,
    link: Link,
    health_check: Option<(Agent, String)>,
    socket: Option<Socket>,
    /// The earliest time [`Told::Due`] comes.
    due: Option<Instant>,
    stop: Arc<AtomicBool>,
    online: Arc<AtomicU64>,
    tell: Sender<Told>,
    emit: Box<dyn FnMut(Event) + Send>,
}

impl Task {
    async fn run(mut self, told: Receiver<Told>) {
        let steps = self.link.start();
        self.take(steps);
        while let Ok(what) = told.recv().await {
            // Asked while other things were queued: nothing more is done of them.
            if self.stop.load(Ordering::SeqCst) || matches!(what, Told::Stop) {
                let steps = self.link.stop();
                self.take(steps);
                return;
            }
            let now = Instant::now();
            let steps = match what {
                Told::Health(attempt, answer) => self.link.health(attempt, answer, now),
                Told::Socket(attempt, event) => self.link.socket(attempt, event, now),
                Told::Queued(attempt, outgoing) => match self.link.takes(attempt, now) {
                    Ok(()) => outgoing.text().map(Step::Send).into_iter().collect(),
                    Err(steps) => steps,
                },
                Told::Check => self.link.check(now),
                Told::Due => {
                    self.due = None;
                    self.link.tick(now)
                }
                Told::Stop => return,
            };
            self.take(steps);
        }
    }

    fn take(&mut self, steps: Vec<Step>) {
        // Before the screen is told: what it sends on `Connected` is for this connection.
        self.online.store(self.link.online().unwrap_or(0), Ordering::SeqCst);
        for step in steps {
            match step {
                Step::Tell(event) => {
                    if !self.stop.load(Ordering::SeqCst) {
                        runlog::link(&event);
                        (self.emit)(event);
                    }
                }
                Step::AskHealth => self.ask_health(),
                Step::Open => self.open(),
                // Thrown by a socket that has just closed: the page says that next.
                Step::Send(text) => {
                    if let Some(socket) = &self.socket {
                        socket.host.send(&text).ok();
                    }
                }
                Step::Close => {
                    if let Some(socket) = self.socket.take() {
                        socket.host.close().ok();
                    }
                }
            }
        }
        if let Some(deadline) = self.link.deadline() {
            self.wake_at(deadline);
        }
    }

    fn ask_health(&self) {
        let Some((agent, server)) = self.health_check.clone() else {
            return;
        };
        let (tell, attempt) = (self.tell.clone(), self.link.attempt());
        spawn_local(async move {
            let answer = mismatch_of(hub::check_health(&agent, &server).await);
            tell.try_send(Told::Health(attempt, answer)).ok();
        });
    }

    fn open(&mut self) {
        let (tell, attempt) = (self.tell.clone(), self.link.attempt());
        let on = Closure::<dyn FnMut(JsValue)>::new({
            let tell = tell.clone();
            move |event| {
                if let Some(event) = read(&event) {
                    tell.try_send(Told::Socket(attempt, event)).ok();
                }
            }
        });
        let request = web_host::object(&[
            ("url", self.url.as_str().into()),
            ("headers", web_host::header_list([("cookie", self.cookie.as_str())])),
            (
                "connectTimeoutMs",
                JsValue::from_f64(self.connect_timeout.as_secs_f64() * 1000.),
            ),
        ]);
        let opened = web_host::host().and_then(|host| {
            host.web_socket(&request, on.as_ref().unchecked_ref())
                .map_err(|e| web_host::reason(&e))
        });
        match opened {
            Ok(host) => self.socket = Some(Socket { host, _on: on }),
            Err(message) => {
                let failed = SocketEvent::Failed { status: None, message };
                tell.try_send(Told::Socket(attempt, failed)).ok();
            }
        }
    }

    /// Has [`Told::Due`] come at `deadline`, or before it.
    fn wake_at(&mut self, deadline: Instant) {
        if self.due.is_some_and(|due| due <= deadline) {
            return;
        }
        self.due = Some(deadline);
        let tell = self.tell.clone();
        let wait = deadline.saturating_duration_since(Instant::now());
        spawn_local(async move {
            sleep(wait).await;
            // Of a client that is gone, it reaches no one.
            tell.try_send(Told::Due).ok();
        });
    }
}

/// `SocketEvent` of docs/web-host.md.
fn read(event: &JsValue) -> Option<SocketEvent> {
    let text = |key| field(event, key).as_string().unwrap_or_default();
    let number = |key| field(event, key).as_f64().map(|n| n as u16);
    Some(match text("type").as_str() {
        "open" => SocketEvent::Open,
        "text" => SocketEvent::Text(text("data")),
        "close" => SocketEvent::Closed {
            code: number("code").unwrap_or(1006),
            reason: text("reason"),
        },
        "failed" => SocketEvent::Failed {
            status: number("status"),
            message: text("message"),
        },
        _ => return None,
    })
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(callback: &Function, millis: i32) -> JsValue;
}

async fn sleep(wait: Duration) {
    // Rounded up: a timer that ends a little early would only be set again.
    let millis = i32::try_from(wait.as_micros().div_ceil(1000)).unwrap_or(i32::MAX);
    let slept = Promise::new(&mut |resolve, _| {
        set_timeout(&resolve, millis);
    });
    JsFuture::from(slept).await.ok();
}
