// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] with ureq, which waits on a thread of its own ([`super::worker`]) for the head of an answer and for its body.

use std::borrow::Cow;
use std::io::{self, Read};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

use super::worker::{self, answer};
use super::{MAX_REDIRECTS, NO_ANSWER, Notes, Request, SendError, Times, connection_cut};
use crate::direct;
use crate::i18n;

#[derive(Clone)]
pub struct Agent {
    agent: ureq::Agent,
    pub(super) notes: Option<Notes>,
}

impl From<ureq::Agent> for Agent {
    fn from(agent: ureq::Agent) -> Self {
        Self { agent, notes: None }
    }
}

impl Agent {
    /// Hands every status back, so that 401 and gasho-hub's `{"error"}` can be read.
    pub(crate) fn new(times: Times) -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(MAX_REDIRECTS)
            .timeout_connect(Some(times.connect))
            .timeout_recv_response(times.response)
            .timeout_per_read(times.read)
            .timeout_global(times.total)
            .build();
        direct::agent(config).into()
    }

    pub fn config(&self) -> &ureq::config::Config {
        self.agent.config()
    }

    pub(crate) fn total_time(&self) -> Option<Duration> {
        self.agent.config().timeouts().global
    }
}

/// Reads some of a body, on the thread that has it.
type BodyRead = Box<dyn FnOnce(&mut ureq::Body) + Send>;

impl Request<'_> {
    /// One thread sends the request and keeps the body until the [`Response`] is dropped, so that what is left of the
    /// request's time is never spent waiting for another thread.
    pub(super) async fn perform(self) -> Result<Response, SendError> {
        let agent = self.agent.agent.clone();
        let (method, url, headers, body) = (self.method, self.url, self.headers, self.body);
        let (follow, total) = (self.follow, self.total);
        let (reads, asked) = mpsc::channel::<BodyRead>();
        let (tell, told) = answer();
        worker::start(Box::new(move || {
            let mut body_left = None;
            tell.of(|| {
                let mut request = ureq::http::Request::builder().method(method).uri(url);
                for (name, value) in headers {
                    request = request.header(name, value);
                }
                let sent = match body {
                    // `Agent::run` sends the body of a DELETE too, which gasho-hub asks for.
                    Some(body) => run(&agent, request.body(body), follow, total),
                    None => run(&agent, request.body(()), follow, total),
                };
                let (head, body) = sent?.into_parts();
                body_left = Some(body);
                Ok(head)
            });
            if let Some(mut body) = body_left {
                asked.into_iter().for_each(|read| read(&mut body));
            }
        }));
        told.await.map(|head| Response { head, reads })
    }
}

impl From<ureq::Error> for SendError {
    fn from(error: ureq::Error) -> Self {
        let says = match &error {
            ureq::Error::Io(e) if closed(e) => connection_cut().into_owned(),
            error => error.to_string(),
        };
        Self {
            says,
            logged: logged(&error),
        }
    }
}

/// What the run log is told of `error`. Not its words, which may have where it was sent or what the other side wrote,
/// but those of the system for the error's number, or what its kind is called here.
fn logged(error: &ureq::Error) -> Cow<'static, str> {
    use ureq::Error as E;
    match error {
        E::Io(e) => io_kind(e).unwrap_or(NO_ANSWER.into()),
        E::Timeout(_) => "timed out".into(),
        E::HostNotFound => "host not found".into(),
        E::ConnectionFailed => "connection failed".into(),
        E::TooManyRedirects => "too many redirects".into(),
        E::Tls(_) | E::Rustls(_) | E::Pem(_) | E::TlsRequired => "TLS".into(),
        E::Protocol(_) => "not an HTTP answer".into(),
        _ => NO_ANSWER.into(),
    }
}

/// What the run log is told of `e`: see [`logged`]. None where its kind is not known.
pub(crate) fn io_kind(e: &io::Error) -> Option<Cow<'static, str>> {
    /// As std says of a name that the system does not find, which has no number.
    const LOOKUP: &str = "failed to lookup address information";
    if let Some(number) = e.raw_os_error() {
        return Some(io::Error::from_raw_os_error(number).to_string().into());
    }
    if closed(e) {
        return Some("connection closed".into());
    }
    if e.get_ref().is_some_and(|inner| inner.is::<rustls::Error>()) {
        return Some("TLS".into());
    }
    if e.to_string().starts_with(LOOKUP) {
        return Some("host not found".into());
    }
    match e.kind() {
        io::ErrorKind::Other => None,
        kind => Some(kind.to_string().into()),
    }
}

/// Whether `e` tells that the server closed the connection.
fn closed(e: &io::Error) -> bool {
    use io::ErrorKind::{ConnectionAborted, ConnectionReset, UnexpectedEof};
    matches!(e.kind(), UnexpectedEof | ConnectionReset | ConnectionAborted)
}

fn run<B: ureq::AsSendBody>(
    agent: &ureq::Agent,
    request: ureq::http::Result<ureq::http::Request<B>>,
    follow: bool,
    total: Option<Duration>,
) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    let configured = agent
        .configure_request(request?)
        .max_redirects(if follow { MAX_REDIRECTS } else { 0 })
        .timeout_global(total)
        .build();
    agent.run(configured)
}

/// An answer, its body still to read. It keeps a thread until it is dropped.
pub struct Response {
    head: ureq::http::response::Parts,
    reads: Sender<BodyRead>,
}

impl Response {
    pub fn status(&self) -> u16 {
        self.head.status.as_u16()
    }

    /// What the status is called in HTTP ("Not Found"), empty for one it does not name.
    pub fn reason(&self) -> &'static str {
        self.head.status.canonical_reason().unwrap_or_default()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.head.headers.get(name)?.to_str().ok()
    }

    pub fn headers<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.head.headers.get_all(name).iter().filter_map(|v| v.to_str().ok())
    }

    /// The body as text.
    pub(crate) async fn text(&mut self) -> Result<String, String> {
        self.read(|body| body.read_to_string().map_err(|e| e.to_string())).await
    }

    /// The body's bytes, `max` of them at most: the rest is not read. Given up with an error once `stop` is set.
    pub(crate) async fn bytes_up_to(&mut self, max: u64, stop: &Arc<AtomicBool>) -> Result<Vec<u8>, String> {
        let stop = stop.clone();
        self.read(move |body| {
            let mut bytes = Vec::new();
            let body = Stoppable {
                inner: Told(body.as_reader()),
                stop: &stop,
            };
            let read = body.take(max).read_to_end(&mut bytes);
            read.map(|_| bytes).map_err(|e| e.to_string())
        })
        .await
    }

    /// The body's bytes, an error once they are more than `limit`.
    pub(crate) async fn bytes_to_limit(&mut self, limit: u64) -> Result<Vec<u8>, String> {
        self.read(move |body| {
            let body = body.with_config().limit(limit);
            body.read_to_vec().map_err(|e| e.to_string())
        })
        .await
    }

    /// What `take` makes of the body as it comes, of any length. It may wait: it has the request's thread.
    pub(crate) async fn stream<T: Send + 'static>(
        &mut self,
        take: impl FnOnce(&mut dyn Read) -> T + Send + 'static,
    ) -> T {
        self.read(move |body| take(&mut Told(body.as_reader()))).await
    }

    async fn read<T: Send + 'static>(&mut self, read: impl FnOnce(&mut ureq::Body) -> T + Send + 'static) -> T {
        let (tell, told) = answer();
        self.reads
            .send(Box::new(move |body| tell.of(|| read(body))))
            .expect("the request's thread takes reads until the answer is dropped");
        told.await
    }
}

/// What `0` reads, a body that stands still or is cut off told in words: ureq's are "timeout: per read" and "Peer
/// disconnected".
struct Told<R>(R);

impl<R: Read> Read for Told<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf).map_err(|e| {
            let why = e.get_ref().and_then(|why| why.downcast_ref::<ureq::Error>());
            if matches!(why, Some(ureq::Error::Timeout(ureq::Timeout::PerRead))) {
                io::Error::other(i18n::text("http-stalled"))
            } else if closed(&e) {
                io::Error::other(connection_cut())
            } else {
                e
            }
        })
    }
}

/// What `inner` reads, until `stop` is set.
struct Stoppable<'a, R> {
    inner: R,
    stop: &'a AtomicBool,
}

impl<R: Read> Read for Stoppable<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.stop.load(Ordering::Relaxed) {
            // Not `Interrupted`, on which `read_to_end` reads again.
            return Err(io::Error::other("stopped"));
        }
        self.inner.read(buf)
    }
}

struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs `future` to its end on this thread: for the connection's thread ([`crate::ws`]) and the tests.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_went_wrong_is_in_the_run_log_by_its_kind_alone() {
        const WROTE: &str = "https://hub.example/ABCD-1234";
        let os = || io::Error::from_raw_os_error(1);
        let refused = io::Error::from(io::ErrorKind::ConnectionRefused);
        for (error, logged) in [
            (ureq::Error::Io(os()), os().to_string()),
            (ureq::Error::Io(refused), "connection refused".into()),
            (ureq::Error::Io(io::Error::other(WROTE)), "no answer".into()),
            (
                ureq::Error::Io(io::Error::new(io::ErrorKind::InvalidData, WROTE)),
                "invalid data".into(),
            ),
            (
                ureq::Error::Io(io::ErrorKind::ConnectionReset.into()),
                "connection closed".into(),
            ),
            (ureq::Error::Timeout(ureq::Timeout::Connect), "timed out".into()),
            (ureq::Error::HostNotFound, "host not found".into()),
            (
                ureq::Error::Io(io::Error::other("failed to lookup address information: none")),
                "host not found".into(),
            ),
            (ureq::Error::TooManyRedirects, "too many redirects".into()),
            (ureq::Error::Tls("a certificate"), "TLS".into()),
            (
                // As a certificate that is not taken is told of.
                ureq::Error::Io(io::Error::new(
                    io::ErrorKind::InvalidData,
                    rustls::Error::General(WROTE.into()),
                )),
                "TLS".into(),
            ),
            (ureq::Error::BadUri(WROTE.into()), "no answer".into()),
            (ureq::Error::ConnectProxyFailed(WROTE.into()), "no answer".into()),
        ] {
            let shown = format!("{error:?}");
            assert_eq!(SendError::from(error).logged, logged, "{shown}");
        }
    }

    /// What is shown of it is as it was.
    #[test]
    fn what_went_wrong_is_shown_as_it_is_said() {
        let error = SendError::from(ureq::Error::BadUri("no-url".into()));
        assert_eq!(error.to_string(), ureq::Error::BadUri("no-url".into()).to_string());
        let cut = SendError::from(ureq::Error::Io(io::ErrorKind::UnexpectedEof.into()));
        assert_eq!(cut.to_string(), connection_cut());
    }
}
