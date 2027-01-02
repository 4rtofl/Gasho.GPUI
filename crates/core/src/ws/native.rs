// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on a thread of its own, with tungstenite over the socket and rustls.

use std::io;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use polling::Poller;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::HandshakeError;
use tungstenite::http::{HeaderValue, Uri};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Connector, Message, WebSocket};

use super::{
    CLOSE_UNAUTHORIZED, Event, Lost, Options, Outgoing, PING, SILENT_WAIT, check_health, client_url, read, silent,
};
use crate::config::Device;
use crate::direct::{self, Socket};
use crate::http::{block_on, io_kind};
use crate::hub::{self, Agent, Error, ProtocolMismatch};
use crate::state::{ClientToHub, HubToClient, not_connected};
use crate::{i18n, runlog};

/// The largest message gasho-hub takes (`MaxMessage` in its `ws.go`): it cuts the connection at a larger one.
const MAX_MESSAGE: usize = 16 << 20;

/// How many bytes of messages may wait to be sent, over which [`Client::send`] fails: a few of the largest, as
/// gasho-hub may take nothing for as long as the connection stays open.
const MAX_QUEUED: usize = 4 * MAX_MESSAGE;

/// How much tungstenite may hold unwritten: the one message the thread hands it at a time, with room for its header and
/// for the pings and the close behind it.
const MAX_UNWRITTEN: usize = MAX_MESSAGE + (64 << 10);

/// The bytes of a message in [`MAX_QUEUED`], from [`Client::send`] until it is written or dropped.
struct Room {
    bytes: usize,
    queued: Arc<AtomicUsize>,
}

impl Room {
    fn take(queued: &Arc<AtomicUsize>, bytes: usize) -> Result<Self, Error> {
        queued
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |held| {
                held.checked_add(bytes).filter(|&held| held <= MAX_QUEUED)
            })
            .map_err(|_| Error::Other(i18n::text("app-ws-full").into()))?;
        Ok(Self {
            bytes,
            queued: queued.clone(),
        })
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        self.queued.fetch_sub(self.bytes, Ordering::SeqCst);
    }
}

/// The thread that keeps the connection. Dropping it stops the thread without waiting for it; after [`Client::stop`]
/// the thread sends no more events.
pub struct Client {
    stop: Arc<AtomicBool>,
    /// Between [`Event::Connected`] and the connection's end: [`Client::send`] fails outside it.
    online: Arc<AtomicBool>,
    /// Asked by [`Client::check`], until the thread takes it.
    check: Arc<AtomicBool>,
    outbox: Sender<(Outgoing, Room)>,
    /// The bytes held by every [`Room`] of this client.
    queued: Arc<AtomicUsize>,
    /// What the thread waits on while connected: the socket, and [`Poller::notify`] for what is queued and the stop.
    poller: Arc<Poller>,
    wakes: Arc<AtomicU64>,
    thread: Option<JoinHandle<()>>,
}

impl Client {
    /// Opens `/ws/client` of the gasho-hub at `server` as `device`, sending what happens to `emit` on the thread.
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
        let url = client_url(server)?;
        let mut request = url.as_str().into_client_request().map_err(|e| {
            Error::Other(i18n::text_with(
                "app-ws-url",
                [("url", url.as_str().into()), ("error", e.to_string().into())],
            ))
        })?;
        let cookie = HeaderValue::from_str(&hub::cookie(device))
            .map_err(|_| Error::Other(i18n::text("app-ws-cookie").into()))?;
        request.headers_mut().insert("cookie", cookie);
        let stop = Arc::new(AtomicBool::new(false));
        let online = Arc::new(AtomicBool::new(false));
        let check = Arc::new(AtomicBool::new(false));
        let (outbox, waiting) = mpsc::channel();
        let poller = Poller::new()
            .map_err(|e| Error::Other(i18n::text_with("app-ws-no-wait", [("error", e.to_string().into())])))?;
        let poller = Arc::new(poller);
        let wakes = Arc::new(AtomicU64::new(0));
        let worker = Worker {
            request,
            options,
            health_check,
            stop: stop.clone(),
            online: online.clone(),
            check: check.clone(),
            outbox: waiting,
            emit: Box::new(emit),
            tls: Arc::new(tls_config()),
            poller: poller.clone(),
            wakes: wakes.clone(),
        };
        let thread = thread::Builder::new()
            .name("gasho-ws".into())
            .spawn(move || worker.run())
            .map_err(|e| Error::Other(i18n::text_with("app-ws-no-thread", [("error", e.to_string().into())])))?;
        Ok(Self {
            stop,
            online,
            check,
            outbox,
            queued: Arc::default(),
            poller,
            wakes,
            thread: Some(thread),
        })
    }

    /// Sends `message` on the connection open now, at once. A message the connection ends before
    /// sending is dropped, not sent on the next one: gasho-hub does not answer it, as for one lost on the way.
    ///
    /// # Errors
    /// Without a connection, for a message larger than gasho-hub takes, and while too much waits for gasho-hub to take
    /// it.
    pub fn send(&self, message: &ClientToHub) -> Result<(), Error> {
        self.check_online()?;
        self.queue(Outgoing::of(message)?)
    }

    /// Sends what `build` makes, as [`Client::send`] sends a message, made and written on the connection's thread: for
    /// one that takes long to make (files encoded in base64), so that the caller does not wait for it.
    /// Until it is made it counts as the largest message; made larger than that, it ends the connection.
    pub fn send_with(&self, build: impl FnOnce() -> ClientToHub + Send + 'static) -> Result<(), Error> {
        self.check_online()?;
        self.queue(Outgoing::Build(Box::new(build)))
    }

    fn check_online(&self) -> Result<(), Error> {
        if self.stop.load(Ordering::SeqCst) || !self.online.load(Ordering::SeqCst) {
            return Err(Error::Other(not_connected().into()));
        }
        Ok(())
    }

    fn queue(&self, outgoing: Outgoing) -> Result<(), Error> {
        let bytes = match &outgoing {
            Outgoing::Text(text) => text.len(),
            Outgoing::Build(_) => MAX_MESSAGE,
        };
        if bytes > MAX_MESSAGE {
            return Err(Error::Other(i18n::text("app-ws-too-large").into()));
        }
        let room = Room::take(&self.queued, bytes)?;
        self.outbox
            .send((outgoing, room))
            .map_err(|_| Error::Other(not_connected().into()))?;
        self.wake();
        Ok(())
    }

    /// Has the thread connect at once where it waits to, from the shortest wait on again, or ask gasho-hub at once
    /// whether an open connection still is: what a computer that slept, or a network that changed, leaves looks open
    /// (gasho-web's `retryNow`).
    pub fn check(&self) {
        self.check.store(true, Ordering::SeqCst);
        self.wake();
    }

    /// Asks the thread to close the connection and end, without waiting for it.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
        self.wake();
    }

    /// Wakes the thread from its wait on the connection, or makes its next wait end at once.
    fn wake(&self) {
        self.poller.notify().ok();
    }

    /// How many times the thread has come back from its wait on a connection, for any reason: for tests, which look
    /// that it sleeps while nothing comes.
    #[doc(hidden)]
    pub fn wakes(&self) -> u64 {
        self.wakes.load(Ordering::SeqCst)
    }

    /// What queues a text as it is, behind all that was sent before it, and says whether it did (not outside a
    /// connection, as [`Client::send`]): for tests, whose stand-in gasho-hub knows by such a mark that all the app sent
    /// before it has come, without waiting to see that nothing more does.
    #[doc(hidden)]
    pub fn marker(&self) -> impl Fn(&str) -> bool + Send + use<> {
        let (stop, online) = (self.stop.clone(), self.online.clone());
        let (outbox, poller, held) = (self.outbox.clone(), self.poller.clone(), self.queued.clone());
        move |text| {
            if stop.load(Ordering::SeqCst) || !online.load(Ordering::SeqCst) {
                return false;
            }
            let Ok(room) = Room::take(&held, text.len()) else {
                return false;
            };
            let queued = outbox.send((Outgoing::Text(text.to_owned()), room)).is_ok();
            poller.notify().ok();
            queued
        }
    }

    /// Stops the thread and waits for it to end.
    pub fn join(mut self) {
        self.stop();
        if let Some(thread) = self.thread.take() {
            thread.join().ok();
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.stop();
    }
}

// rustls has both ring and aws-lc-rs here, so it cannot pick one by itself: aws-lc-rs, as ureq does.
fn tls_config() -> rustls::ClientConfig {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .expect("aws-lc-rs supports the default TLS versions")
        .with_root_certificates(roots)
        .with_no_client_auth()
}

impl From<io::Error> for Lost {
    fn from(error: io::Error) -> Self {
        Self::Failed {
            says: error.to_string(),
            kind: io_kind(&error),
        }
    }
}

impl From<tungstenite::Error> for Lost {
    fn from(error: tungstenite::Error) -> Self {
        use tungstenite::Error as E;
        use tungstenite::error::ProtocolError::ResetWithoutClosingHandshake;
        let kind = match &error {
            E::Io(e) => io_kind(e),
            E::ConnectionClosed | E::AlreadyClosed | E::Protocol(ResetWithoutClosingHandshake) => {
                Some("connection closed".into())
            }
            E::Protocol(_) => Some("WebSocket protocol".into()),
            E::Capacity(_) => Some("a message too large".into()),
            E::Tls(_) => Some("TLS".into()),
            _ => None,
        };
        Self::Failed {
            says: error.to_string(),
            kind,
        }
    }
}

/// How a connection ended.
enum End {
    Stopped,
    Unauthorized(Lost),
    /// Lost, after a snapshot came on it (`true`) or before: only then does the wait start again from the shortest, so
    /// that a gasho-hub that cuts every connection at once is not asked again each second.
    Lost(Lost, bool),
    /// Lost, as nothing came after a ping: it seemed open, and gasho-hub is likely there.
    Silent,
}

/// How a wait to reconnect ended.
enum Slept {
    Through,
    Stopped,
    /// Cut short by [`Client::check`].
    Checked,
}

struct Worker {
    request: tungstenite::handshake::client::Request,
    options: Options,
    health_check: Option<(Agent, String)>,
    stop: Arc<AtomicBool>,
    online: Arc<AtomicBool>,
    check: Arc<AtomicBool>,
    outbox: Receiver<(Outgoing, Room)>,
    emit: Box<dyn FnMut(Event) + Send>,
    tls: Arc<rustls::ClientConfig>,
    poller: Arc<Poller>,
    wakes: Arc<AtomicU64>,
}

/// The key of the socket in the poller, the only source registered in it.
const SOCKET: usize = 0;

/// A connection's socket, registered in the poller from [`Registered::new`] until it is dropped: polling requires it to
/// be deleted from the poller before it is closed.
struct Registered {
    socket: WebSocket<MaybeTlsStream<Socket>>,
    poller: Arc<Poller>,
}

impl Registered {
    /// Makes the socket non-blocking, so that a read or a write that would wait returns WouldBlock, and registers it.
    fn new(socket: WebSocket<MaybeTlsStream<Socket>>, poller: Arc<Poller>) -> io::Result<Self> {
        let tcp = tcp_of(socket.get_ref())?;
        tcp.set_nonblocking(true)?;
        // SAFETY: deleted in Drop, before the socket is dropped (fields drop after it).
        unsafe { poller.add(tcp, polling::Event::none(SOCKET))? };
        Ok(Self { socket, poller })
    }

    /// Waits until the socket is ready for `interest`, until `deadline`, or until [`Poller::notify`]. Interest is
    /// one-shot: it is set again before each wait.
    fn wait(
        &self,
        interest: polling::Event,
        deadline: Option<Instant>,
        events: &mut polling::Events,
    ) -> io::Result<()> {
        let tcp = tcp_of(self.socket.get_ref())?;
        self.poller.modify(tcp, interest)?;
        events.clear();
        let timeout = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        self.poller.wait(events, timeout)?;
        Ok(())
    }

    /// Writes what is buffered, for `limit` at most: for the last frames, the close, which would be lost if the socket
    /// would not take them yet. Not with a blocking socket's write timeout, which starts again at each write, so that a
    /// gasho-hub that reads slowly would hold the thread for as long as there is something to write.
    fn flush_within(&mut self, limit: Duration, events: &mut polling::Events) {
        let deadline = Instant::now() + limit;
        // Not to be read: what gasho-hub still sends would end each wait at once.
        while matches!(self.socket.flush(), Err(e) if would_block(&e))
            && Instant::now() < deadline
            && self
                .wait(polling::Event::writable(SOCKET), Some(deadline), events)
                .is_ok()
        {}
    }
}

impl Drop for Registered {
    fn drop(&mut self) {
        if let Ok(tcp) = tcp_of(self.socket.get_ref()) {
            self.poller.delete(tcp).ok();
        }
    }
}

impl Worker {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    /// Drops what was queued for a connection that has ended.
    fn discard_outbox(&self) {
        while self.outbox.try_recv().is_ok() {}
    }

    fn emit(&mut self, event: Event) {
        if !self.stopped() {
            runlog::link(&event);
            (self.emit)(event);
        }
    }

    /// Tells the run log why the connection is gone, which was `opened` or was not yet, and the screen `event`.
    fn gone(&mut self, lost: &Lost, opened: bool, event: Event) {
        if !self.stopped() {
            runlog::lost(&lost.logged(opened));
        }
        self.emit(event);
    }

    fn run(mut self) {
        let mut backoff = self.options.min_backoff;
        self.emit(Event::Connecting);
        loop {
            let end = self.connect();
            let opened = self.online.swap(false, Ordering::SeqCst);
            self.discard_outbox();
            match end {
                End::Stopped => return,
                End::Unauthorized(lost) => {
                    self.gone(&lost, opened, Event::Unauthorized);
                    return;
                }
                End::Lost(lost, settled) => {
                    if settled {
                        backoff = self.options.min_backoff;
                    }
                    self.gone(&lost, opened, Event::Reconnecting { error: lost.told() });
                    backoff = match self.sleep(backoff) {
                        Slept::Through => (backoff * 2).min(self.options.max_backoff),
                        Slept::Checked => self.options.min_backoff,
                        Slept::Stopped => return,
                    };
                }
                End::Silent => {
                    backoff = self.options.min_backoff;
                    let lost = silent();
                    self.gone(&lost, opened, Event::Reconnecting { error: lost.told() });
                    if matches!(self.sleep(SILENT_WAIT.min(backoff)), Slept::Stopped) {
                        return;
                    }
                }
            }
        }
    }

    /// Waits `duration`, or less once asked to stop or to check.
    fn sleep(&self, duration: Duration) -> Slept {
        let until = Instant::now() + duration;
        loop {
            if self.stopped() {
                return Slept::Stopped;
            }
            if self.check.swap(false, Ordering::SeqCst) {
                return Slept::Checked;
            }
            let now = Instant::now();
            if now >= until {
                return Slept::Through;
            }
            thread::sleep((until - now).min(self.options.poll));
        }
    }

    /// gasho-hub's protocol, when the client checks it: whether this app cannot use it.
    fn check_health(&self) -> Result<Option<ProtocolMismatch>, End> {
        let Some((agent, server)) = &self.health_check else {
            return Ok(None);
        };
        let mismatch = block_on(check_health(agent, server)).map_err(|lost| End::Lost(lost, false))?;
        if self.stopped() {
            return Err(End::Stopped);
        }
        Ok(mismatch)
    }

    fn open(&self) -> Result<WebSocket<MaybeTlsStream<Socket>>, End> {
        let lost = |e: io::Error| End::Lost(e.into(), false);
        let uri = self.request.uri();
        let tcp = direct::open(uri, || tcp_connect(uri, self.options.connect_timeout)).map_err(lost)?;
        let timeout = Some(self.options.connect_timeout);
        tcp.set_read_timeout(timeout).map_err(lost)?;
        tcp.set_write_timeout(timeout).map_err(lost)?;
        match tungstenite::client_tls_with_config(
            self.request.clone(),
            tcp,
            Some(WebSocketConfig::default().max_write_buffer_size(MAX_UNWRITTEN)),
            Some(Connector::Rustls(self.tls.clone())),
        ) {
            Ok((socket, _)) => Ok(socket),
            Err(HandshakeError::Failure(e)) => {
                let status = match &e {
                    tungstenite::Error::Http(response) => response.status().as_u16(),
                    _ => return Err(End::Lost(e.into(), false)),
                };
                let refused = Lost::Refused {
                    status,
                    message: e.to_string(),
                };
                Err(if status == 401 {
                    End::Unauthorized(refused)
                } else {
                    End::Lost(refused, false)
                })
            }
            Err(HandshakeError::Interrupted(_)) => Err(End::Lost(Lost::app(i18n::text("app-ws-handshake")), false)),
        }
    }

    /// One connection, from the handshake until it ends.
    fn connect(&mut self) -> End {
        let mismatch = match self.check_health() {
            Ok(mismatch) => mismatch,
            Err(end) => return end,
        };
        let socket = match self.open() {
            Ok(opened) => opened,
            Err(end) => return end,
        };
        if self.stopped() {
            return End::Stopped;
        }
        // Non-blocking, waited on with the poller: the thread sleeps until the socket can be read, something is
        // queued to send, it is asked to stop, or the heartbeat is due.
        let mut conn = match Registered::new(socket, self.poller.clone()) {
            Ok(conn) => conn,
            Err(e) => return End::Lost(e.into(), false),
        };
        let mut events = polling::Events::new();
        // Queued by a sender that saw the last connection open just before it ended.
        self.discard_outbox();
        self.online.store(true, Ordering::SeqCst);
        if self.health_check.is_some() {
            self.emit(Event::Protocol(mismatch));
        }
        self.emit(Event::Connected);
        let mut settled = false;
        // Set once a snapshot says gasho-hub answers ping: when to send the next one, and when the last was sent.
        let mut heartbeat: Option<Instant> = None;
        let mut ping_sent: Option<Instant> = None;
        // Whether tungstenite holds frames the socket would not take yet, and the room of the message among them: the
        // next one is taken from the outbox, where it is counted, only once they are written.
        let mut unwritten = false;
        let mut writing: Option<Room> = None;
        loop {
            if self.stopped() {
                conn.socket.close(None).ok();
                conn.flush_within(self.options.connect_timeout, &mut events);
                return End::Stopped;
            }
            let socket = &mut conn.socket;
            let now = Instant::now();
            if let Some(sent) = ping_sent
                && now.duration_since(sent) >= self.options.pong_timeout
            {
                return End::Silent;
            }
            if self.check.swap(false, Ordering::SeqCst) && heartbeat.is_some() {
                heartbeat = Some(now);
            }
            if ping_sent.is_none()
                && let Some(next) = heartbeat
                && now >= next
            {
                match socket.send(Message::text(PING)) {
                    Ok(()) => {}
                    // Kept by tungstenite when the socket would not take it all, or not even that when gasho-hub has
                    // long taken nothing: it is asked all the same, and has as long to say something.
                    Err(e) if would_block(&e) => unwritten = true,
                    Err(tungstenite::Error::WriteBufferFull(_)) => unwritten = true,
                    Err(e) => return End::Lost(e.into(), settled),
                }
                ping_sent = Some(now);
            }
            if unwritten {
                match socket.flush() {
                    Ok(()) => unwritten = false,
                    Err(e) if would_block(&e) => {}
                    Err(e) => return End::Lost(e.into(), settled),
                }
            }
            while !unwritten {
                drop(writing.take());
                let Ok((outgoing, room)) = self.outbox.try_recv() else {
                    break;
                };
                let Some(text) = outgoing.text() else {
                    continue;
                };
                // Only one made here: its sender has been told that it is queued, so that the connection ends, as
                // gasho-hub would end it.
                if text.len() > MAX_MESSAGE {
                    return End::Lost(Lost::app(i18n::text("app-ws-too-large")), settled);
                }
                match socket.send(Message::text(text)) {
                    Ok(()) => {}
                    Err(e) if would_block(&e) => {
                        unwritten = true;
                        writing = Some(room);
                    }
                    Err(e) => return End::Lost(e.into(), settled),
                }
            }
            match socket.read() {
                Ok(Message::Text(text)) => {
                    let event = read(&text);
                    if let Event::Message(HubToClient::Snapshot { heartbeat: on, .. }) = &event {
                        settled = true;
                        heartbeat = on.then(|| Instant::now() + self.options.heartbeat);
                        ping_sent = None;
                    }
                    self.emit(event);
                    // Any message answers the ping (gasho-web's `heard`), but not once the wait for it is over: what
                    // was queued meanwhile is not sent on a connection already taken for lost.
                    if ping_sent.is_some_and(|sent| sent.elapsed() < self.options.pong_timeout) {
                        heartbeat = Some(Instant::now() + self.options.heartbeat);
                        ping_sent = None;
                    }
                }
                Ok(Message::Close(frame)) => {
                    // tungstenite has queued the answering close: without it gasho-hub sees the socket reset.
                    conn.flush_within(self.options.connect_timeout, &mut events);
                    let (code, reason) = frame.map_or_else(
                        || (u16::from(CloseCode::Status), String::new()),
                        |f| (u16::from(f.code), f.reason.to_string()),
                    );
                    let moved = direct::moved(self.request.uri(), Some(code), &reason);
                    let lost = Lost::Closed { code, reason };
                    if code == CLOSE_UNAUTHORIZED || moved {
                        return End::Unauthorized(lost);
                    }
                    return End::Lost(lost, settled);
                }
                // tungstenite queues the answer to a WebSocket Ping itself; it goes out with the flush below.
                Ok(_) => {}
                // Nothing more to read, neither on the socket nor buffered in rustls or tungstenite: only now does the
                // thread wait, after writing what it can.
                Err(e) if would_block(&e) => {
                    // An answer tungstenite queued as it read; what was unwritten before is tried again after the wait.
                    if !unwritten {
                        match socket.flush() {
                            Ok(()) => {}
                            Err(e) if would_block(&e) => unwritten = true,
                            Err(e) => return End::Lost(e.into(), settled),
                        }
                    }
                    // The next ping, or the end of the wait for its pong; none before a snapshot asks for the
                    // heartbeat, and then only the socket, a queued message or the stop wake the thread.
                    let deadline = match ping_sent {
                        Some(sent) => Some(sent + self.options.pong_timeout),
                        None => heartbeat,
                    };
                    if let Err(e) = conn.wait(polling::Event::new(SOCKET, true, unwritten), deadline, &mut events) {
                        return End::Lost(e.into(), settled);
                    }
                    self.wakes.fetch_add(1, Ordering::SeqCst);
                }
                Err(e) => return End::Lost(e.into(), settled),
            }
        }
    }
}

/// The socket under the TLS, if any.
fn tcp_of(stream: &MaybeTlsStream<Socket>) -> io::Result<&Socket> {
    match stream {
        MaybeTlsStream::Plain(tcp) => Ok(tcp),
        MaybeTlsStream::Rustls(tls) => Ok(tls.get_ref()),
        _ => Err(io::Error::other(i18n::text("app-ws-kind"))),
    }
}

/// A read or a write the non-blocking socket could not do yet. tungstenite keeps what it read so far for the next read,
/// and what it could not write for the next write or flush.
fn would_block(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(e) if e.kind() == io::ErrorKind::WouldBlock)
}

fn tcp_connect(uri: &Uri, timeout: Duration) -> io::Result<TcpStream> {
    let host = uri
        .host()
        .unwrap_or_default()
        .trim_start_matches('[')
        .trim_end_matches(']');
    let port = uri
        .port_u16()
        .unwrap_or(if uri.scheme_str() == Some("wss") { 443 } else { 80 });
    let addrs: Vec<SocketAddr> = (host, port).to_socket_addrs()?.collect();
    let mut last = io::Error::new(
        io::ErrorKind::NotFound,
        i18n::text_with("app-ws-address", [("host", host.into())]),
    );
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(stream) => return Ok(stream),
            Err(e) => last = e,
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use tungstenite::error::{ProtocolError, UrlError};

    use super::*;

    #[test]
    fn what_went_wrong_is_in_the_run_log_by_its_kind_alone_and_shown_as_it_is_said() {
        use tungstenite::Error as E;
        const WROTE: &str = "https://hub.example/ABCD-1234";
        let os = || io::Error::from_raw_os_error(1);
        for (error, opened, logged) in [
            (E::Io(os()), false, format!("not opened: {}", os())),
            (E::Io(os()), true, format!("cut: {}", os())),
            (E::Io(io::Error::other(WROTE)), false, "not opened: no answer".into()),
            (E::Io(io::Error::other(WROTE)), true, "cut".into()),
            (
                E::Protocol(ProtocolError::ResetWithoutClosingHandshake),
                true,
                "cut: connection closed".into(),
            ),
            (
                E::Protocol(ProtocolError::HandshakeIncomplete),
                false,
                "not opened: WebSocket protocol".into(),
            ),
            (E::Utf8(WROTE.into()), true, "cut".into()),
            (
                E::Url(UrlError::UnableToConnect(WROTE.into())),
                false,
                "not opened: no answer".into(),
            ),
        ] {
            let said = error.to_string();
            let lost = Lost::from(error);
            assert_eq!(lost.logged(opened), logged, "{said}");
            assert_eq!(lost.told(), said);
        }
        let late = Lost::from(io::Error::from(io::ErrorKind::TimedOut));
        assert_eq!(late.logged(false), "not opened: timed out");
    }
}
