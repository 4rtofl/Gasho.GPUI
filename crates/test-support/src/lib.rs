// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A gasho-hub (or gasho-web) stand-in on 127.0.0.1, answering each request with a handler, one per connection, and
//! what else the tests of gasho-gpui-core and of the screens share (4rtofl/Gasho.Epic#1730). A dev-dependency alone.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(any(unix, windows))]
#[cfg_attr(windows, path = "direct_windows.rs")]
mod direct;
#[cfg(any(unix, windows))]
pub use direct::DirectWay;
#[cfg(windows)]
pub use direct::{give_away, pipe_name};

use tungstenite::protocol::CloseFrame;
use tungstenite::{Message, WebSocket};

#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    /// Names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    pub fn route(&self) -> String {
        format!("{} {}", self.method, self.path)
    }
}

pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn json(status: u16, body: &str) -> Reply {
        Reply {
            status,
            headers: vec![("content-type".into(), "application/json".into())],
            body: body.into(),
        }
    }

    pub fn header(mut self, name: &str, value: &str) -> Reply {
        self.headers.push((name.into(), value.into()));
        self
    }
}

pub fn not_found() -> Reply {
    Reply::json(404, r#"{"error":"not found"}"#)
}

pub fn health(protocol: u32) -> Reply {
    Reply::json(
        200,
        &format!(r#"{{"ok":true,"version":"1.3.1","protocol":{protocol}}}"#),
    )
}

pub struct Server {
    pub url: String,
    requests: Arc<Mutex<Vec<Request>>>,
}

impl Server {
    pub fn start(handler: impl Fn(&Request) -> Reply + Send + 'static) -> Server {
        Self::listen(TcpListener::bind("127.0.0.1:0").unwrap(), handler, None)
    }

    /// [`Self::start`], which takes `/ws/client` as well: the connections opened there, for the test to talk on.
    pub fn start_hub(handler: impl Fn(&Request) -> Reply + Send + 'static) -> (Server, Receiver<HubSocket>) {
        let (sockets, opened) = mpsc::channel();
        let server = Self::listen(TcpListener::bind("127.0.0.1:0").unwrap(), handler, Some(sockets));
        (server, opened)
    }

    /// [`Self::start`] at a [`closed_url`]: a server that starts later than what asks it.
    pub fn start_at(url: &str, handler: impl Fn(&Request) -> Reply + Send + 'static) -> Server {
        Self::listen(
            TcpListener::bind(url.trim_start_matches("http://")).unwrap(),
            handler,
            None,
        )
    }

    fn listen(
        listener: TcpListener,
        handler: impl Fn(&Request) -> Reply + Send + 'static,
        sockets: Option<Sender<HubSocket>>,
    ) -> Server {
        let url = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = requests.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                if let Some(sockets) = sockets.as_ref().filter(|_| opens_socket(&stream)) {
                    if let Ok(socket) = tungstenite::accept(stream) {
                        sockets.send(HubSocket(socket)).ok();
                    }
                    continue;
                }
                let Some(request) = read_request(&stream) else { continue };
                let reply = handler(&request);
                seen.lock().unwrap().push(request);
                write_reply(stream, reply);
            }
        });
        Server { url, requests }
    }

    pub fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }

    pub fn routes(&self) -> Vec<String> {
        self.requests().iter().map(Request::route).collect()
    }
}

/// One `/ws/client` the app opened, as gasho-hub has it. Dropped, it is cut.
pub struct HubSocket(WebSocket<TcpStream>);

impl HubSocket {
    /// Tells the app `message`.
    pub fn tell(&mut self, message: &serde_json::Value) {
        self.0.send(Message::text(message.to_string())).unwrap();
    }

    /// What the app sent, in its order, up to the first of the type `kind`, which is left out.
    pub fn sent_before(&mut self, kind: &str) -> Vec<serde_json::Value> {
        self.sent_to(kind).0
    }

    /// The first message of the type `kind` the app sent: what it sent before is left out.
    pub fn sent(&mut self, kind: &str) -> serde_json::Value {
        self.sent_to(kind).1
    }

    fn sent_to(&mut self, kind: &str) -> (Vec<serde_json::Value>, serde_json::Value) {
        self.0.get_ref().set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut sent = Vec::new();
        loop {
            let Message::Text(text) = self.0.read().unwrap() else {
                continue;
            };
            let message: serde_json::Value = serde_json::from_str(text.as_str()).unwrap();
            if message["type"] == kind {
                return (sent, message);
            }
            sent.push(message);
        }
    }

    /// Ends the device's registration, as gasho-hub does.
    pub fn close_4401(self) {
        self.close_with(4401, "");
    }

    /// Ends the connection with the close code `code`, and why, of 123 bytes at most.
    pub fn close_with(mut self, code: u16, reason: &str) {
        let close = CloseFrame {
            code: code.into(),
            reason: reason.into(),
        };
        self.0.close(Some(close)).unwrap();
        // What the app sent is read, or the close would be lost with it.
        while self.0.read().is_ok() {}
    }

    /// Closes it as gasho-daemon does its direct way once the Gasho server at `hub` has taken what it kept.
    pub fn close_handed_over(mut self, hub: &str) {
        let over = CloseFrame {
            code: 4010.into(),
            reason: hub.to_owned().into(),
        };
        self.0.close(Some(over)).unwrap();
        while self.0.read().is_ok() {}
    }

    /// Whether the app closes it within `wait`.
    pub fn closed_within(mut self, wait: Duration) -> bool {
        self.0.get_ref().set_read_timeout(Some(wait)).unwrap();
        loop {
            match self.0.read() {
                Ok(Message::Close(_)) => return true,
                Ok(_) => {}
                Err(tungstenite::Error::Io(e)) => return e.kind() != std::io::ErrorKind::WouldBlock,
                Err(_) => return true,
            }
        }
    }
}

/// Whether what comes on `stream`, which is left to be read, opens `/ws/client`.
fn opens_socket(stream: &TcpStream) -> bool {
    const OPENS: &[u8] = b"GET /ws/client";
    let mut start = [0; OPENS.len()];
    loop {
        match stream.peek(&mut start) {
            Ok(read) if read == OPENS.len() => return start == OPENS,
            // The rest of a line that came in part.
            Ok(read) if read > 0 && OPENS.starts_with(&start[..read]) => std::thread::yield_now(),
            _ => return false,
        }
    }
}

fn read_request(stream: &TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let method = parts.next()?.to_owned();
    let path = parts.next()?.to_owned();
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        let (name, value) = line.split_once(':')?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    let length = headers
        .iter()
        .find(|(n, _)| n == "content-length")
        .map_or(0, |(_, v)| v.parse().unwrap());
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Request {
        method,
        path,
        headers,
        body: String::from_utf8(body).ok()?,
    })
}

fn write_reply(mut stream: TcpStream, reply: Reply) {
    let mut out = format!("HTTP/1.1 {} X\r\n", reply.status);
    for (name, value) in &reply.headers {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    // A reply that gives its own length (or sends its body in chunks) keeps it, to stand for a server that lies or
    // does not say.
    let framed = reply
        .headers
        .iter()
        .any(|(n, _)| n.eq_ignore_ascii_case("content-length") || n.eq_ignore_ascii_case("transfer-encoding"));
    if !framed {
        out.push_str(&format!("content-length: {}\r\n", reply.body.len()));
    }
    out.push_str("connection: close\r\n\r\n");
    let _ = stream.write_all(&[out.as_bytes(), &reply.body].concat());
}

/// A URL nothing listens at, nor will but [`Server::start_at`]. A port let go of may be given to the server of another
/// test: a connection left open there keeps it until the tests end, and new ones are refused all the same.
pub fn closed_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::mem::forget((TcpStream::connect(addr).unwrap(), listener.accept().unwrap()));
    format!("http://{addr}")
}

/// An empty folder of the test's own under the system's temporary folder.
pub fn temp_dir(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "gasho-gpui-test-{}-{}-{name}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// What the app sends gasho-hub of the types `kinds`, through a hub of its own on this machine that answers nothing:
/// its WebSocket's URL, and what waits for the next of them.
pub fn ws_hub(kinds: &'static [&'static str]) -> (String, impl Fn() -> serde_json::Value) {
    use std::{sync::mpsc, thread, time::Duration};

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (sent_tx, sent_rx) = mpsc::channel();
    thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        // No read timeout: a test may take longer than any to act, and the app closing its end ends the thread.
        let mut socket = tungstenite::accept(stream).unwrap();
        while let Ok(tungstenite::Message::Text(text)) = socket.read() {
            let message: serde_json::Value = serde_json::from_str(text.as_str()).unwrap();
            if message["type"].as_str().is_some_and(|kind| kinds.contains(&kind)) {
                sent_tx.send(message).unwrap();
            }
        }
    });
    (format!("http://{addr}"), move || {
        sent_rx.recv_timeout(Duration::from_secs(5)).unwrap()
    })
}

/// Tries that `pixels`, a picture `width` wide of four bytes to a pixel, is the one kept as
/// `tests/fixtures/pictures/<name>.bgra`, which was drawn before its code was changed (4rtofl/Gasho.GPUI#1243). With
/// `GASHO_KEEP_PICTURES` set, it is kept instead: where a change is meant to be seen.
///
/// The sines, cosines and roots of the OSes differ in their last digit, by which a sample may be in a triangle or beside
/// it: a few pixels may be off by more than rounding.
pub fn is_the_picture_kept(name: &str, width: usize, pixels: &[u8]) {
    /// How far a channel is off by rounding, and how many of a thousand pixels may be further.
    const ROUNDED: u8 = 1;
    const FURTHER: usize = 2;
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../tests/fixtures/pictures/{name}.bgra"));
    if std::env::var_os("GASHO_KEEP_PICTURES").is_some() {
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder to keep it in");
        std::fs::write(&path, pixels).expect("kept");
        return;
    }
    let kept = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(kept.len(), pixels.len(), "{name}: as large as it was");
    let off: Vec<(usize, u8)> = (kept.chunks(4).zip(pixels.chunks(4)).enumerate())
        .filter_map(|(at, (kept, pixel))| {
            let most = kept.iter().zip(pixel).map(|(a, b)| a.abs_diff(*b)).max()?;
            (most > ROUNDED).then_some((at, most))
        })
        .collect();
    let first = off.first().map(|(at, by)| (at % width, at / width, *by));
    assert!(
        off.len() * 1000 <= kept.len() / 4 * FURTHER,
        "{name}: {} of {} pixels are not as they were, the first (x, y, by) {first:?}",
        off.len(),
        kept.len() / 4,
    );
}

#[cfg(test)]
mod tests {
    use super::{Server, closed_url, health, ws_hub};
    use std::{io::ErrorKind, net::TcpStream, thread, time::Duration};

    #[test]
    fn a_closed_url_refuses_connections_until_a_server_starts_there() {
        let url = closed_url();
        let connect = || TcpStream::connect(url.trim_start_matches("http://"));
        assert_eq!(connect().unwrap_err().kind(), ErrorKind::ConnectionRefused);
        let server = Server::start_at(&url, |_| health(1));
        assert_eq!(server.url, url);
        connect().unwrap();
    }

    #[test]
    fn ws_hub_hears_what_is_sent_after_more_than_five_silent_seconds() {
        let (url, next) = ws_hub(&["session.input"]);
        let (mut socket, _) = tungstenite::connect(url.replacen("http", "ws", 1)).unwrap();
        thread::sleep(Duration::from_millis(5500));
        socket.send(r#"{"type":"session.input"}"#.into()).unwrap();
        assert_eq!(next()["type"], "session.input");
    }
}
