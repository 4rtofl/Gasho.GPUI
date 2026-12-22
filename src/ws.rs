// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The connection to gasho-hub's `/ws/client`, kept open on a thread of its own: it connects again after a cut, and
//! stops for good once gasho-hub no longer knows the token.

use std::io;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use polling::Poller;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::HandshakeError;
use tungstenite::http::{HeaderValue, Uri};
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Connector, Message, WebSocket};

use crate::config::Device;
use crate::hub::{self, Error, ProtocolMismatch};
use crate::i18n;
use crate::state::{ClientToHub, HubToClient, not_connected};

/// The close code gasho-hub cuts a connection with when the token is not one it knows.
pub const CLOSE_UNAUTHORIZED: u16 = 4401;

/// The wait to reconnect once nothing came after a ping, where gasho-web connects at once: what the screen sends
/// before it takes [`Event::Reconnecting`] would go out on the next connection, and be told as lost with this one.
const SILENT_WAIT: Duration = Duration::from_millis(200);

/// The timings, which tests shorten.
#[derive(Debug, Clone)]
pub struct Options {
    /// How often to send `{"type":"ping"}` once the snapshot says gasho-hub answers it.
    pub heartbeat: Duration,
    /// How long to wait for the `{"type":"pong"}`, or any other message, before the connection is taken for lost.
    pub pong_timeout: Duration,
    /// The wait before the first reconnection, doubled after each failed one up to `max_backoff`.
    pub min_backoff: Duration,
    pub max_backoff: Duration,
    /// How long to connect and to finish the handshake.
    pub connect_timeout: Duration,
    /// How often the thread looks whether it is to stop, or to check, while it waits to reconnect.
    pub poll: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            heartbeat: Duration::from_secs(25),
            pong_timeout: Duration::from_secs(8),
            min_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(15),
            connect_timeout: Duration::from_secs(10),
            poll: Duration::from_millis(200),
        }
    }
}

// Not boxed: each event is moved once, through the channel to the screen, where a snapshot is taken apart.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The first attempt has begun.
    Connecting,
    Connected,
    Message(HubToClient),
    /// The connection was lost or could not be made: the thread tries again after a wait.
    Reconnecting {
        error: String,
    },
    /// gasho-hub does not know the token (close 4401, or 401 at the handshake). The thread has ended.
    Unauthorized,
    /// gasho-hub's protocol, read before each connection of a client started with [`Client::start_checked`]: whether
    /// this app cannot use it. The connection goes on either way, as gasho-web's.
    Protocol(Option<ProtocolMismatch>),
}

/// What waits to be sent on the connection, in order.
enum Outgoing {
    Text(String),
    /// Made on the connection's thread, see [`Client::send_with`].
    Build(Box<dyn FnOnce() -> ClientToHub + Send>),
}

/// The thread that keeps the connection. Dropping it stops the thread without waiting for it; after [`Client::stop`]
/// the thread sends no more events.
pub struct Client {
    stop: Arc<AtomicBool>,
    /// Between [`Event::Connected`] and the connection's end: [`Client::send`] fails outside it.
    online: Arc<AtomicBool>,
    /// Asked by [`Client::check`], until the thread takes it.
    check: Arc<AtomicBool>,
    outbox: Sender<Outgoing>,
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
        agent: ureq::Agent,
        emit: impl FnMut(Event) + Send + 'static,
    ) -> Result<Self, Error> {
        Self::spawn(server, device, options, Some((agent, server.to_owned())), emit)
    }

    fn spawn(
        server: &str,
        device: &Device,
        options: Options,
        health_check: Option<(ureq::Agent, String)>,
        emit: impl FnMut(Event) + Send + 'static,
    ) -> Result<Self, Error> {
        // The latest operations only: the instructions are counted from their times (`sentAt`). An older gasho-hub
        // ignores it and sends those of 48 hours.
        let url = format!("{}?operations=latest", hub::ws_url(server)?);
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
        let (outbox, queued) = mpsc::channel();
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
            outbox: queued,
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
            poller,
            wakes,
            thread: Some(thread),
        })
    }

    /// Sends `message` on the connection open now, at once. A message the connection ends before
    /// sending is dropped, not sent on the next one: gasho-hub does not answer it, as for one lost on the way.
    pub fn send(&self, message: &ClientToHub) -> Result<(), Error> {
        self.check_online()?;
        let text = serde_json::to_string(message).map_err(|e| Error::Other(e.to_string()))?;
        self.queue(Outgoing::Text(text))
    }

    /// Sends what `build` makes, as [`Client::send`] sends a message, made and written on the connection's thread: for
    /// one that takes long to make (files encoded in base64), so that the caller does not wait for it.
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
        self.outbox
            .send(outgoing)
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

/// How a connection ended.
enum End {
    Stopped,
    Unauthorized,
    /// Lost, after a snapshot came on it (`true`) or before: only then does the wait start again from the shortest, so
    /// that a gasho-hub that cuts every connection at once is not asked again each second.
    Lost(String, bool),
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
    health_check: Option<(ureq::Agent, String)>,
    stop: Arc<AtomicBool>,
    online: Arc<AtomicBool>,
    check: Arc<AtomicBool>,
    outbox: Receiver<Outgoing>,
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
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    poller: Arc<Poller>,
}

impl Registered {
    /// Makes the socket non-blocking, so that a read or a write that would wait returns WouldBlock, and registers it.
    fn new(socket: WebSocket<MaybeTlsStream<TcpStream>>, poller: Arc<Poller>) -> io::Result<Self> {
        let tcp = tcp_of(socket.get_ref())?;
        tcp.set_nonblocking(true)?;
        // SAFETY: deleted in Drop, before the socket is dropped (fields drop after it).
        unsafe { poller.add(tcp, polling::Event::none(SOCKET))? };
        Ok(Self { socket, poller })
    }

    /// Waits until the socket can be read, or written when `write`, until `deadline`, or until [`Poller::notify`].
    /// Interest is one-shot: it is set again before each wait.
    fn wait(&self, write: bool, deadline: Option<Instant>, events: &mut polling::Events) -> io::Result<()> {
        let tcp = tcp_of(self.socket.get_ref())?;
        self.poller.modify(tcp, polling::Event::new(SOCKET, true, write))?;
        events.clear();
        let timeout = deadline.map(|d| d.saturating_duration_since(Instant::now()));
        self.poller.wait(events, timeout)?;
        Ok(())
    }

    /// Back to a blocking socket (with the write timeout of [`Worker::open`]), then writes what is buffered: for the
    /// last frames, the close, which would be lost if the socket would not take them yet.
    fn flush_blocking(&mut self) {
        if let Ok(tcp) = tcp_of(self.socket.get_ref()) {
            tcp.set_nonblocking(false).ok();
        }
        self.socket.flush().ok();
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
            (self.emit)(event);
        }
    }

    fn run(mut self) {
        let mut backoff = self.options.min_backoff;
        self.emit(Event::Connecting);
        loop {
            let end = self.connect();
            self.online.store(false, Ordering::SeqCst);
            self.discard_outbox();
            match end {
                End::Stopped => return,
                End::Unauthorized => {
                    self.emit(Event::Unauthorized);
                    return;
                }
                End::Lost(error, settled) => {
                    if settled {
                        backoff = self.options.min_backoff;
                    }
                    self.emit(Event::Reconnecting { error });
                    backoff = match self.sleep(backoff) {
                        Slept::Through => (backoff * 2).min(self.options.max_backoff),
                        Slept::Checked => self.options.min_backoff,
                        Slept::Stopped => return,
                    };
                }
                End::Silent => {
                    backoff = self.options.min_backoff;
                    self.emit(Event::Reconnecting {
                        error: i18n::text("app-ws-ping").into(),
                    });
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
        let mismatch = match hub::check_health(agent, server) {
            Ok(()) => None,
            Err(Error::Protocol(mismatch)) => Some(mismatch),
            Err(error) => return Err(End::Lost(error.to_string(), false)),
        };
        if self.stopped() {
            return Err(End::Stopped);
        }
        Ok(mismatch)
    }

    fn open(&self) -> Result<WebSocket<MaybeTlsStream<TcpStream>>, End> {
        let lost = |e: String| End::Lost(e, false);
        let tcp = tcp_connect(self.request.uri(), self.options.connect_timeout).map_err(|e| lost(e.to_string()))?;
        let timeout = Some(self.options.connect_timeout);
        tcp.set_read_timeout(timeout).map_err(|e| lost(e.to_string()))?;
        tcp.set_write_timeout(timeout).map_err(|e| lost(e.to_string()))?;
        match tungstenite::client_tls_with_config(
            self.request.clone(),
            tcp,
            None,
            Some(Connector::Rustls(self.tls.clone())),
        ) {
            Ok((socket, _)) => Ok(socket),
            Err(HandshakeError::Failure(tungstenite::Error::Http(response))) if response.status() == 401 => {
                Err(End::Unauthorized)
            }
            Err(HandshakeError::Failure(e)) => Err(lost(e.to_string())),
            Err(HandshakeError::Interrupted(_)) => Err(lost(i18n::text("app-ws-handshake").into())),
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
            Err(e) => return End::Lost(e.to_string(), false),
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
        loop {
            if self.stopped() {
                conn.socket.close(None).ok();
                conn.flush_blocking();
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
                match socket.send(Message::text(r#"{"type":"ping"}"#)) {
                    // Buffered by tungstenite when the socket would not take it all: the flush before the wait writes
                    // what is left, or says that the thread is to wait to write it.
                    Ok(()) => {}
                    Err(e) if would_block(&e) => {}
                    Err(e) => return End::Lost(e.to_string(), settled),
                }
                ping_sent = Some(now);
            }
            while let Ok(outgoing) = self.outbox.try_recv() {
                let text = match outgoing {
                    Outgoing::Text(text) => text,
                    Outgoing::Build(build) => match serde_json::to_string(&build()) {
                        Ok(text) => text,
                        Err(_) => continue,
                    },
                };
                match socket.send(Message::text(text)) {
                    Ok(()) => {}
                    Err(e) if would_block(&e) => {}
                    Err(e) => return End::Lost(e.to_string(), settled),
                }
            }
            match socket.read() {
                Ok(Message::Text(text)) => {
                    // A message of a known type in a shape this app does not read is skipped, as unknown types are.
                    if let Ok(message) = serde_json::from_str::<HubToClient>(&text) {
                        if let HubToClient::Snapshot { heartbeat: on, .. } = &message {
                            settled = true;
                            heartbeat = on.then(|| Instant::now() + self.options.heartbeat);
                            ping_sent = None;
                        }
                        self.emit(Event::Message(message));
                    }
                    // Any message answers the ping (gasho-web's `heard`), but not once the wait for it is over: what
                    // was queued meanwhile is not sent on a connection already taken for lost.
                    if ping_sent.is_some_and(|sent| sent.elapsed() < self.options.pong_timeout) {
                        heartbeat = Some(Instant::now() + self.options.heartbeat);
                        ping_sent = None;
                    }
                }
                Ok(Message::Close(frame)) => {
                    // tungstenite has queued the answering close: without it gasho-hub sees the socket reset.
                    conn.flush_blocking();
                    let code = frame.as_ref().map(|f| u16::from(f.code));
                    if code == Some(CLOSE_UNAUTHORIZED) {
                        return End::Unauthorized;
                    }
                    let error = match frame {
                        Some(f) if !f.reason.is_empty() => i18n::text_with(
                            "app-ws-closed-why",
                            [
                                ("code", f.code.to_string().into()),
                                ("reason", f.reason.to_string().into()),
                            ],
                        ),
                        Some(f) if f.code != CloseCode::Status => {
                            i18n::text_with("app-ws-closed-code", [("code", f.code.to_string().into())])
                        }
                        _ => i18n::text("app-ws-closed").into(),
                    };
                    return End::Lost(error, settled);
                }
                // tungstenite queues the answer to a WebSocket Ping itself; it goes out with the flush below.
                Ok(_) => {}
                // Nothing more to read, neither on the socket nor buffered in rustls or tungstenite: only now does the
                // thread wait, after writing what it can.
                Err(e) if would_block(&e) => {
                    // Whether tungstenite still holds frames the socket would not take, from a send above, an answer
                    // it queued, or an earlier flush: the flush is Ok only once it wrote all of them, so its result
                    // alone says whether to wait to write as well.
                    let unwritten = match socket.flush() {
                        Ok(()) => false,
                        Err(e) if would_block(&e) => true,
                        Err(e) => return End::Lost(e.to_string(), settled),
                    };
                    // The next ping, or the end of the wait for its pong; none before a snapshot asks for the
                    // heartbeat, and then only the socket, a queued message or the stop wake the thread.
                    let deadline = match ping_sent {
                        Some(sent) => Some(sent + self.options.pong_timeout),
                        None => heartbeat,
                    };
                    if let Err(e) = conn.wait(unwritten, deadline, &mut events) {
                        return End::Lost(e.to_string(), settled);
                    }
                    self.wakes.fetch_add(1, Ordering::SeqCst);
                }
                Err(e) => return End::Lost(e.to_string(), settled),
            }
        }
    }
}

/// The TCP socket under the TLS, if any.
fn tcp_of(stream: &MaybeTlsStream<TcpStream>) -> io::Result<&TcpStream> {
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
