// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The HTTP requests of [`crate::hub`], sent the same way everywhere: with ureq on a computer, where each waits on a
//! thread of its own, and by the page (`gashoHost.http`, docs/web-host.md) on the web. Neither holds the thread that polls
//! it, and the rest of the app does not know which.

use std::borrow::Cow;
use std::fmt;
#[cfg(target_family = "wasm")]
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::i18n;

#[cfg(not(target_family = "wasm"))]
mod native;
#[cfg(target_family = "wasm")]
mod web;
#[cfg(not(target_family = "wasm"))]
mod worker;

#[cfg(not(target_family = "wasm"))]
pub(crate) use native::io_kind;
#[cfg(not(target_family = "wasm"))]
pub use native::{Agent, Response, block_on};
#[cfg(target_family = "wasm")]
pub use web::{Agent, Response};
#[cfg(not(target_family = "wasm"))]
pub use worker::on_worker;

/// How many redirects a request follows.
pub(crate) const MAX_REDIRECTS: u32 = 10;

/// The most of an answer's body read where the request does not say: ureq's own limit for a text.
const MAX_BODY_BYTES: u64 = 10 * 1024 * 1024;

/// How long a request may take.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Times {
    pub connect: Duration,
    /// From the request to the head of its answer. The page has no such time, only the two others.
    #[cfg_attr(target_family = "wasm", expect(dead_code))]
    pub response: Option<Duration>,
    /// From one part of the answer to the next, for one with no time in all: nothing tells of a connection cut on its
    /// way. The page has no such time either.
    #[cfg_attr(target_family = "wasm", expect(dead_code))]
    pub read: Option<Duration>,
    /// From the start to the end of the answer's body.
    pub total: Option<Duration>,
}

/// Why a connection the server closed gave no answer, or not the whole of one.
pub(crate) fn connection_cut() -> Cow<'static, str> {
    i18n::text("http-cut-off")
}

/// What the run log is told where no answer came, and the kind of what went wrong is not known.
pub(crate) const NO_ANSWER: &str = "no answer";

/// Why no answer came: nothing answered, or not in time.
#[derive(Debug)]
pub struct SendError {
    says: String,
    /// What the run log is told of it: its kind alone, as `says` may have what the page or the other side wrote.
    logged: Cow<'static, str>,
}

impl SendError {
    pub(crate) fn too_many_redirects() -> Self {
        let says = "too many redirects";
        Self {
            says: says.into(),
            logged: says.into(),
        }
    }

    /// The page says `says` of it, which may be anything.
    #[cfg(any(target_family = "wasm", test))]
    fn by_page(says: String) -> Self {
        Self {
            says,
            logged: NO_ANSWER.into(),
        }
    }
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.says)
    }
}

impl std::error::Error for SendError {}

/// What came of the requests of an agent of [`Agent::noted`], for the run log: nothing of it tells where they were sent,
/// nor what the other side wrote.
#[derive(Clone, Default)]
pub(crate) struct Notes(Arc<Mutex<Noted>>);

#[derive(Default)]
enum Noted {
    #[default]
    NothingAsked,
    Answered,
    /// The first that went wrong since one was answered with 200: those after it look elsewhere because of it.
    Wrong(String),
}

impl Notes {
    fn take(&self, answer: &Result<Response, SendError>) {
        let mut noted = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let wrong = match answer {
            Ok(response) if response.status() == 200 => {
                *noted = Noted::Answered;
                return;
            }
            Ok(response) => format!("HTTP {}", response.status()),
            Err(error) => error.logged.to_string(),
        };
        if !matches!(*noted, Noted::Wrong(_)) {
            *noted = Noted::Wrong(wrong);
        }
    }

    /// Why what the requests were for was not done.
    pub fn why(&self) -> String {
        match &*self.0.lock().unwrap_or_else(PoisonError::into_inner) {
            Noted::NothingAsked => "nothing could be asked".into(),
            Noted::Answered => "the answer could not be used".into(),
            Noted::Wrong(why) => why.clone(),
        }
    }
}

/// A request to send with [`Self::call`], or with a body with [`Self::send`].
pub(crate) struct Request<'a> {
    agent: &'a Agent,
    method: &'static str,
    url: String,
    headers: Vec<(&'static str, String)>,
    body: Option<String>,
    follow: bool,
    total: Option<Duration>,
    /// The most of the body the caller takes. Only the page needs it told: elsewhere the body is read as it comes.
    #[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
    max_bytes: u64,
}

impl Agent {
    /// The same agent, and what comes of the requests it sends from now on.
    pub(crate) fn noted(&self) -> (Self, Notes) {
        let notes = Notes::default();
        let mut agent = self.clone();
        agent.notes = Some(notes.clone());
        (agent, notes)
    }

    pub(crate) fn get(&self, url: impl Into<String>) -> Request<'_> {
        self.request("GET", url)
    }

    pub(crate) fn head(&self, url: impl Into<String>) -> Request<'_> {
        self.request("HEAD", url)
    }

    pub(crate) fn post(&self, url: impl Into<String>) -> Request<'_> {
        self.request("POST", url)
    }

    pub(crate) fn patch(&self, url: impl Into<String>) -> Request<'_> {
        self.request("PATCH", url)
    }

    pub(crate) fn delete(&self, url: impl Into<String>) -> Request<'_> {
        self.request("DELETE", url)
    }

    fn request(&self, method: &'static str, url: impl Into<String>) -> Request<'_> {
        Request {
            agent: self,
            method,
            url: url.into(),
            headers: Vec::new(),
            body: None,
            follow: true,
            total: self.total_time(),
            max_bytes: MAX_BODY_BYTES,
        }
    }
}

impl Request<'_> {
    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    /// Hands a redirect back as it is, and takes `total` in all, in place of the agent's time.
    pub fn one_step(mut self, total: Option<Duration>) -> Self {
        self.follow = false;
        self.total = total;
        self
    }

    pub fn max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    /// Any status is an answer, 4xx and 5xx too.
    pub async fn call(self) -> Result<Response, SendError> {
        let notes = self.agent.notes.clone();
        let answer = self.perform().await;
        if let Some(notes) = notes {
            notes.take(&answer);
        }
        answer
    }

    pub async fn send(mut self, body: impl Into<String>) -> Result<Response, SendError> {
        self.body = Some(body.into());
        self.call().await
    }
}

/// The page has read the body whole: nothing is left to wait for.
#[cfg(target_family = "wasm")]
impl Response {
    pub(crate) async fn text(&mut self) -> Result<String, String> {
        self.read_to_string()
    }

    pub(crate) async fn bytes_up_to(&mut self, max: u64, stop: &Arc<AtomicBool>) -> Result<Vec<u8>, String> {
        self.read_up_to(max, stop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a page's host may say of a request, as one that hands on what the server wrote does.
    #[test]
    fn what_the_page_says_of_a_request_is_shown_and_is_not_in_the_run_log() {
        const SAID: &str = "registration failed: ABCD-1234";
        let error = SendError::by_page(SAID.into());
        assert_eq!(error.to_string(), SAID);
        let notes = Notes::default();
        notes.take(&Err(error));
        assert_eq!(notes.why(), "no answer");
    }
}
