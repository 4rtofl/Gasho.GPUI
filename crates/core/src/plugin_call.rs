// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Calling a method of a plugin's daemon part on a working server (`plugin.request`, answered with `plugin.response`),
//! as gasho-web's `plugins/requests.ts` does for a plugin's web part. The methods are what this app's screens and a
//! plugin's daemon part agree on (4rtofl/Gasho.Epic#177).

use std::fmt;
use std::time::Duration;

use serde_json::Value;
use web_time::Instant;

use crate::i18n;
use crate::state::{ClientToHub, HubToClient, result_lost};

/// How long to wait for the answer: a little longer than gasho-hub waits for the longest method (120 s).
pub const CALL_TIMEOUT: Duration = Duration::from_secs(130);

/// A call of `method` of the plugin `plugin`'s daemon part on the working server `machine`.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginCall {
    pub machine: String,
    pub plugin: String,
    /// The session the call is about, for a method that takes one.
    pub session_id: Option<String>,
    pub method: String,
    pub params: Option<Value>,
    /// What the operations log records for a `write` method: it is what makes the call one. A `read` method has none.
    pub summary: Option<String>,
    pub timeout: Duration,
}

impl PluginCall {
    /// A call of a `read` method.
    pub fn read(machine: &str, plugin: &str, method: &str) -> Self {
        Self {
            machine: machine.into(),
            plugin: plugin.into(),
            session_id: None,
            method: method.into(),
            params: None,
            summary: None,
            timeout: CALL_TIMEOUT,
        }
    }

    /// A call of a `write` method, which `summary` describes in the operations log.
    pub fn write(machine: &str, plugin: &str, method: &str, summary: &str) -> Self {
        Self {
            summary: Some(summary.into()),
            ..Self::read(machine, plugin, method)
        }
    }

    fn message(&self, request_id: &str) -> ClientToHub {
        ClientToHub::PluginRequest {
            request_id: request_id.into(),
            plugin: self.plugin.clone(),
            machine: self.machine.clone(),
            session_id: self.session_id.clone(),
            method: self.method.clone(),
            params: self.params.clone(),
            summary: self.summary.clone(),
        }
    }
}

/// Why a call has no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// The method failed, or gasho-hub refused the call; the text says why.
    Failed(String),
    /// No answer came in time. A late one is dropped.
    TimedOut,
    /// The connection to gasho-hub ended while the call waited. gasho-hub forgets it, so whether the method ran is
    /// not known: a `write` method is not to be sent again unasked.
    Unknown,
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed(why) => f.write_str(why),
            Self::TimedOut => f.write_str(&i18n::text("common-no-reply")),
            Self::Unknown => f.write_str(&result_lost()),
        }
    }
}

/// What a call came to: the method's result (`null` when it returned none), or why there is none.
pub type CallOutcome = Result<Value, CallError>;

/// The calls sent and not answered yet.
#[derive(Debug, Default)]
pub struct PluginCalls {
    /// With the time each gives up, oldest first.
    waiting: Vec<(String, Instant)>,
}

impl PluginCalls {
    /// Starts `call` as `request_id`: the message to send, and from `now` the time to wait for its answer.
    pub fn start(&mut self, request_id: &str, call: &PluginCall, now: Instant) -> ClientToHub {
        self.waiting.push((request_id.into(), now + call.timeout));
        call.message(request_id)
    }

    /// Forgets a call that could not be sent, which nothing will answer.
    pub fn forget(&mut self, request_id: &str) {
        self.waiting.retain(|(id, _)| id != request_id);
    }

    /// The outcome of the call `message` answers, with its `request_id`; `None` for any other message, and for an
    /// answer to a call given up already.
    pub fn answer(&mut self, message: &HubToClient) -> Option<(String, CallOutcome)> {
        let HubToClient::PluginResponse {
            request_id,
            result,
            error,
        } = message
        else {
            return None;
        };
        let at = self.waiting.iter().position(|(id, _)| id == request_id)?;
        let (request_id, _) = self.waiting.remove(at);
        let outcome = match error {
            Some(why) => Err(CallError::Failed(why.clone())),
            None => Ok(result.clone().unwrap_or(Value::Null)),
        };
        Some((request_id, outcome))
    }

    /// The calls that waited until `now` for an answer, given up.
    pub fn expire(&mut self, now: Instant) -> Vec<(String, CallError)> {
        let (late, waiting) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|(_, by)| *by <= now);
        self.waiting = waiting;
        late.into_iter().map(|(id, _)| (id, CallError::TimedOut)).collect()
    }

    /// The calls a lost connection leaves with no answer to come.
    pub fn connection_lost(&mut self) -> Vec<(String, CallError)> {
        std::mem::take(&mut self.waiting)
            .into_iter()
            .map(|(id, _)| (id, CallError::Unknown))
            .collect()
    }
}
