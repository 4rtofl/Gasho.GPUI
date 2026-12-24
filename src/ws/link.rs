// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What [`super::web`] does next, apart from the page that does it: when to connect again and when to stop, when to
//! ping, and which messages are still for the connection open now. As [`super::native`]'s thread decides it, but told
//! what happened, and at what time, in place of waiting for it.

use std::time::Duration;

use web_time::Instant;

use super::{CLOSE_UNAUTHORIZED, Event, Options, PING, SILENT, SILENT_WAIT};
use crate::hub::ProtocolMismatch;
use crate::state::HubToClient;

/// What is to be done, in order.
#[derive(Debug, PartialEq)]
#[allow(clippy::large_enum_variant, reason = "a few are made at a time, and taken at once")]
pub(super) enum Step {
    Tell(Event),
    /// Ask gasho-hub's `/api/health`, and hand its answer to [`Link::health`] with [`Link::attempt`].
    AskHealth,
    /// Open the socket, and hand what happens to it to [`Link::socket`] with [`Link::attempt`].
    Open,
    Send(String),
    Close,
}

/// What happened to a socket.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum SocketEvent {
    Open,
    Text(String),
    /// Closed, or cut, once it was open.
    Closed {
        code: u16,
        reason: String,
    },
    /// Not opened: with the HTTP status, where gasho-hub refused it.
    Failed {
        status: Option<u16>,
        message: String,
    },
}

#[derive(Debug)]
enum State {
    /// Waiting for the answer of `/api/health`.
    Asking,
    Opening,
    Open {
        /// A snapshot came on it: only then does the wait start again from the shortest, so that a gasho-hub that cuts
        /// every connection at once is not asked again each second.
        settled: bool,
        /// When to send the next ping, once a snapshot says gasho-hub answers it.
        heartbeat: Option<Instant>,
        /// When the ping not answered yet was sent.
        ping_sent: Option<Instant>,
    },
    /// Until the next attempt.
    Waiting {
        until: Instant,
        /// The wait after this one, should that attempt fail.
        next: Duration,
    },
    Ended,
}

pub(super) struct Link {
    options: Options,
    /// Asks `/api/health` before each connection.
    checked: bool,
    /// Its answer, until the socket is open.
    mismatch: Option<ProtocolMismatch>,
    state: State,
    backoff: Duration,
    /// Asked by [`Self::check`] while connecting.
    check: bool,
    /// Counts the attempts to connect: what comes with another's number is of a connection that ended.
    attempt: u64,
}

impl Link {
    pub fn new(options: Options, checked: bool) -> Self {
        Self {
            backoff: options.min_backoff,
            options,
            checked,
            mismatch: None,
            state: State::Ended,
            check: false,
            attempt: 0,
        }
    }

    pub fn attempt(&self) -> u64 {
        self.attempt
    }

    /// The attempt whose connection is open, for what is sent on it.
    pub fn online(&self) -> Option<u64> {
        matches!(self.state, State::Open { .. }).then_some(self.attempt)
    }

    /// When to call [`Self::tick`], if nothing happens before.
    pub fn deadline(&self) -> Option<Instant> {
        match &self.state {
            State::Open {
                heartbeat, ping_sent, ..
            } => match ping_sent {
                Some(sent) => Some(*sent + self.options.pong_timeout),
                None => *heartbeat,
            },
            State::Waiting { until, .. } => Some(*until),
            State::Asking | State::Opening | State::Ended => None,
        }
    }

    pub fn start(&mut self) -> Vec<Step> {
        let mut steps = vec![Step::Tell(Event::Connecting)];
        steps.extend(self.connect());
        steps
    }

    fn connect(&mut self) -> Vec<Step> {
        self.attempt += 1;
        if self.checked {
            self.state = State::Asking;
            vec![Step::AskHealth]
        } else {
            self.state = State::Opening;
            vec![Step::Open]
        }
    }

    /// `/api/health` answered `attempt`: whether this app cannot use gasho-hub's protocol, or why it is not reached.
    pub fn health(
        &mut self,
        attempt: u64,
        answer: Result<Option<ProtocolMismatch>, String>,
        now: Instant,
    ) -> Vec<Step> {
        if attempt != self.attempt || !matches!(self.state, State::Asking) {
            return vec![];
        }
        match answer {
            Ok(mismatch) => {
                self.mismatch = mismatch;
                self.state = State::Opening;
                vec![Step::Open]
            }
            Err(error) => self.lost(error, now),
        }
    }

    pub fn socket(&mut self, attempt: u64, event: SocketEvent, now: Instant) -> Vec<Step> {
        if attempt != self.attempt || !matches!(self.state, State::Opening | State::Open { .. }) {
            return vec![];
        }
        if let Some(steps) = self.silent(now) {
            return steps;
        }
        match event {
            SocketEvent::Open => {
                // What was asked while connecting is answered by the connection being open.
                self.check = false;
                self.state = State::Open {
                    settled: false,
                    heartbeat: None,
                    ping_sent: None,
                };
                let protocol = self.checked.then(|| Event::Protocol(self.mismatch.take()));
                protocol.into_iter().chain([Event::Connected]).map(Step::Tell).collect()
            }
            SocketEvent::Text(text) => self.heard(&text, now),
            SocketEvent::Closed {
                code: CLOSE_UNAUTHORIZED,
                ..
            }
            | SocketEvent::Failed { status: Some(401), .. } => {
                self.state = State::Ended;
                vec![Step::Tell(Event::Unauthorized)]
            }
            SocketEvent::Closed { code, reason } => self.lost(closed(code, &reason), now),
            SocketEvent::Failed { message, .. } => self.lost(message, now),
        }
    }

    fn heard(&mut self, text: &str, now: Instant) -> Vec<Step> {
        let State::Open {
            settled,
            heartbeat,
            ping_sent,
        } = &mut self.state
        else {
            return vec![];
        };
        let next = now + self.options.heartbeat;
        // Any message answers the ping (gasho-web's `heard`).
        if ping_sent.take().is_some() {
            *heartbeat = Some(next);
        }
        // A message of a known type in a shape this app does not read is skipped, as unknown types are.
        let Ok(message) = serde_json::from_str::<HubToClient>(text) else {
            return vec![];
        };
        if let HubToClient::Snapshot { heartbeat: on, .. } = &message {
            *settled = true;
            *heartbeat = on.then_some(next);
        }
        vec![Step::Tell(Event::Message(message))]
    }

    /// Whether the connection of `attempt` still takes what was queued for it; what is to be done first, if anything.
    pub fn takes(&mut self, attempt: u64, now: Instant) -> Result<(), Vec<Step>> {
        if let Some(steps) = self.silent(now) {
            return Err(steps);
        }
        if self.online() == Some(attempt) {
            Ok(())
        } else {
            Err(vec![])
        }
    }

    /// Connects at once where it waits to, from the shortest wait on again, or asks gasho-hub at once whether an open
    /// connection still is.
    pub fn check(&mut self, now: Instant) -> Vec<Step> {
        match &mut self.state {
            State::Waiting { .. } => {
                self.backoff = self.options.min_backoff;
                self.connect()
            }
            State::Open { heartbeat, .. } => {
                if heartbeat.is_some() {
                    *heartbeat = Some(now);
                }
                self.tick(now)
            }
            State::Asking | State::Opening => {
                self.check = true;
                vec![]
            }
            State::Ended => vec![],
        }
    }

    /// Does what is due at `now`.
    pub fn tick(&mut self, now: Instant) -> Vec<Step> {
        if let Some(steps) = self.silent(now) {
            return steps;
        }
        match &mut self.state {
            State::Open {
                heartbeat: Some(next),
                ping_sent: ping_sent @ None,
                ..
            } if now >= *next => {
                *ping_sent = Some(now);
                vec![Step::Send(PING.into())]
            }
            State::Waiting { until, next } if now >= *until => {
                self.backoff = *next;
                self.connect()
            }
            _ => vec![],
        }
    }

    /// Closes the connection, for good.
    pub fn stop(&mut self) -> Vec<Step> {
        let open = matches!(self.state, State::Opening | State::Open { .. });
        self.state = State::Ended;
        if open { vec![Step::Close] } else { vec![] }
    }

    /// The connection taken for lost, once nothing came in time after a ping: it seemed open, and gasho-hub is likely
    /// there, so the wait is short.
    fn silent(&mut self, now: Instant) -> Option<Vec<Step>> {
        let State::Open {
            ping_sent: Some(sent), ..
        } = &self.state
        else {
            return None;
        };
        if now.saturating_duration_since(*sent) < self.options.pong_timeout {
            return None;
        }
        self.backoff = self.options.min_backoff;
        let steps = self.wait(SILENT.into(), SILENT_WAIT.min(self.backoff), self.backoff, now);
        Some([Step::Close].into_iter().chain(steps).collect())
    }

    fn lost(&mut self, error: String, now: Instant) -> Vec<Step> {
        if matches!(self.state, State::Open { settled: true, .. }) {
            self.backoff = self.options.min_backoff;
        }
        let next = (self.backoff * 2).min(self.options.max_backoff);
        self.wait(error, self.backoff, next, now)
    }

    fn wait(&mut self, error: String, wait: Duration, next: Duration, now: Instant) -> Vec<Step> {
        self.state = State::Waiting {
            until: now + wait,
            next,
        };
        let mut steps = vec![Step::Tell(Event::Reconnecting { error })];
        if std::mem::take(&mut self.check) {
            steps.extend(self.check(now));
        }
        steps
    }
}

fn closed(code: u16, reason: &str) -> String {
    match code {
        // No code came with the close, or none at all (docs/web-host.md).
        1005 => "gasho-hub が接続を閉じました".into(),
        1006 => "gasho-hub との接続が切れました".into(),
        _ if reason.is_empty() => format!("gasho-hub が接続を閉じました（{code}）"),
        _ => format!("gasho-hub が接続を閉じました（{code}: {reason}）"),
    }
}

#[cfg(test)]
mod tests;
