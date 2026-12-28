// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] with ureq. A request waits where it is polled: callers poll it off the window's thread.

use std::io::{self, Read};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

use super::{MAX_REDIRECTS, Request, SendError, Times, connection_cut};
use crate::i18n;

#[derive(Clone)]
pub struct Agent(ureq::Agent);

impl From<ureq::Agent> for Agent {
    fn from(agent: ureq::Agent) -> Self {
        Self(agent)
    }
}

impl Agent {
    /// Hands every status back, so that 401 and gasho-hub's `{"error"}` can be read.
    pub(crate) fn new(times: Times) -> Self {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(MAX_REDIRECTS)
            .timeout_connect(Some(times.connect))
            .timeout_recv_response(times.response)
            .timeout_per_read(times.read)
            .timeout_global(times.total)
            .build()
            .into();
        agent.into()
    }

    pub fn config(&self) -> &ureq::config::Config {
        self.0.config()
    }

    pub(crate) fn total_time(&self) -> Option<Duration> {
        self.0.config().timeouts().global
    }
}

impl Request<'_> {
    pub(super) async fn perform(self) -> Result<Response, SendError> {
        let mut request = ureq::http::Request::builder().method(self.method).uri(&self.url);
        for (name, value) in &self.headers {
            request = request.header(*name, value);
        }
        let sent = match &self.body {
            // `Agent::run` sends the body of a DELETE too, which gasho-hub asks for.
            Some(body) => run(&self, request.body(body.as_str())),
            None => run(&self, request.body(())),
        };
        sent.map(Response).map_err(|e| match e {
            ureq::Error::Io(e) if closed(&e) => SendError(connection_cut().into_owned()),
            e => SendError(e.to_string()),
        })
    }
}

/// Whether `e` tells that the server closed the connection.
fn closed(e: &io::Error) -> bool {
    use io::ErrorKind::{ConnectionAborted, ConnectionReset, UnexpectedEof};
    matches!(e.kind(), UnexpectedEof | ConnectionReset | ConnectionAborted)
}

fn run<B: ureq::AsSendBody>(
    asked: &Request<'_>,
    request: ureq::http::Result<ureq::http::Request<B>>,
) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    let agent = &asked.agent.0;
    let configured = agent
        .configure_request(request?)
        .max_redirects(if asked.follow { MAX_REDIRECTS } else { 0 })
        .timeout_global(asked.total)
        .build();
    agent.run(configured)
}

/// An answer, its body still to read.
pub struct Response(ureq::http::Response<ureq::Body>);

impl Response {
    pub fn status(&self) -> u16 {
        self.0.status().as_u16()
    }

    /// What the status is called in HTTP ("Not Found"), empty for one it does not name.
    pub fn reason(&self) -> &'static str {
        self.0.status().canonical_reason().unwrap_or_default()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.0.headers().get(name)?.to_str().ok()
    }

    pub fn headers<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.0.headers().get_all(name).iter().filter_map(|v| v.to_str().ok())
    }

    pub fn read_to_string(&mut self) -> Result<String, String> {
        self.0.body_mut().read_to_string().map_err(|e| e.to_string())
    }

    /// The body's bytes, `max` of them at most: the rest is not read. Given up with an error once `stop` is set.
    pub fn read_up_to(&mut self, max: u64, stop: &AtomicBool) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        let body = Stoppable {
            inner: self.reader(),
            stop,
        };
        let read = body.take(max).read_to_end(&mut bytes);
        read.map(|_| bytes).map_err(|e| e.to_string())
    }

    /// The body's bytes, an error once they are more than `limit`.
    pub fn read_to_limit(&mut self, limit: u64) -> Result<Vec<u8>, String> {
        let body = self.0.body_mut().with_config().limit(limit);
        body.read_to_vec().map_err(|e| e.to_string())
    }

    /// The body as it comes, of any length.
    pub fn reader(&mut self) -> impl Read + '_ {
        Told(self.0.body_mut().as_reader())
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
