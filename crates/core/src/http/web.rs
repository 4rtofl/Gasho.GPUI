// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on the web: the page sends the request (`gashoHost.http`) and hands the whole answer back.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use js_sys::{Array, Uint8Array};
use wasm_bindgen::JsValue;

use super::{Notes, Request, SendError, Times};
use crate::i18n;
use crate::web_host::{self, field};

#[derive(Clone)]
pub struct Agent {
    connect: Duration,
    total: Option<Duration>,
    pub(super) notes: Option<Notes>,
}

impl Agent {
    /// The page has no time for the head of an answer alone (`Times::response`), nor for each part of it (`Times::read`).
    pub(crate) fn new(times: Times) -> Self {
        Self {
            connect: times.connect,
            total: times.total,
            notes: None,
        }
    }

    pub(crate) fn total_time(&self) -> Option<Duration> {
        self.total
    }
}

/// What the page is asked, apart from the JavaScript it is asked in, which does not leave the task that asks.
struct Asked {
    method: &'static str,
    url: String,
    headers: Vec<(&'static str, String)>,
    body: Option<String>,
    follow: bool,
    connect: Duration,
    total: Option<Duration>,
    max_bytes: u64,
}

impl Request<'_> {
    /// Asked in a task of the page's own, so that waiting for the answer is a future any executor may run: a
    /// JavaScript promise is not `Send`.
    pub(super) async fn perform(self) -> Result<Response, SendError> {
        let asked = Asked {
            method: self.method,
            url: self.url,
            headers: self.headers,
            body: self.body,
            follow: self.follow,
            connect: self.agent.connect,
            total: self.total,
            max_bytes: self.max_bytes,
        };
        let (answer, answered) = async_channel::bounded(1);
        wasm_bindgen_futures::spawn_local(async move {
            // Not taken once who asked is gone.
            answer.try_send(ask(asked).await).ok();
        });
        match answered.recv().await {
            Ok(answer) => answer.map_err(SendError::by_page),
            Err(_) => Err(SendError::by_page(i18n::text("app-page-no-answer").into())),
        }
    }
}

fn millis(time: Duration) -> JsValue {
    JsValue::from_f64(time.as_secs_f64() * 1000.)
}

async fn ask(asked: Asked) -> Result<Response, String> {
    let body = match &asked.body {
        Some(body) => Uint8Array::from(body.as_bytes()).into(),
        None => JsValue::NULL,
    };
    let request = web_host::object(&[
        ("method", asked.method.into()),
        ("url", asked.url.as_str().into()),
        (
            "headers",
            web_host::header_list(asked.headers.iter().map(|(name, value)| (*name, value.as_str()))),
        ),
        ("body", body),
        ("redirects", if asked.follow { "follow" } else { "manual" }.into()),
        ("connectTimeoutMs", millis(asked.connect)),
        ("timeoutMs", asked.total.map_or(JsValue::NULL, millis)),
        ("maxBytes", JsValue::from_f64(asked.max_bytes as f64)),
    ]);
    let answer = web_host::settled(web_host::host()?.http(&request)).await?;
    let status = field(&answer, "status").as_f64().unwrap_or_default() as u16;
    let headers = Array::from(&field(&answer, "headers"))
        .iter()
        .filter_map(|header| {
            let header = Array::from(&header);
            Some((header.get(0).as_string()?, header.get(1).as_string()?))
        })
        .collect();
    Ok(Response {
        status,
        headers,
        body: Uint8Array::new(&field(&answer, "body")).to_vec(),
    })
}

/// An answer, read whole by the page.
pub struct Response {
    status: u16,
    /// Names in lower case.
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Response {
    pub fn status(&self) -> u16 {
        self.status
    }

    /// What the status is called in HTTP ("Not Found"), empty for one it does not name.
    pub fn reason(&self) -> &'static str {
        ::http::StatusCode::from_u16(self.status)
            .ok()
            .and_then(|status| status.canonical_reason())
            .unwrap_or_default()
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn headers<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        self.headers
            .iter()
            .filter(move |(n, _)| n == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn read_to_string(&mut self) -> Result<String, String> {
        String::from_utf8(std::mem::take(&mut self.body)).map_err(|e| e.to_string())
    }

    /// The body's bytes, `max` of them at most. The page has read them all: nothing is left to give up.
    pub fn read_up_to(&mut self, max: u64, _stop: &AtomicBool) -> Result<Vec<u8>, String> {
        let mut bytes = std::mem::take(&mut self.body);
        bytes.truncate(usize::try_from(max).unwrap_or(usize::MAX));
        Ok(bytes)
    }
}
