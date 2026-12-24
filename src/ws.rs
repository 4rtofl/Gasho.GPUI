// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The connection to gasho-hub's `/ws/client`, kept open: it connects again after a cut, and stops for good once
//! gasho-hub no longer knows the token. On a computer, on a thread of its own ([`native`]); on the web, where there is
//! no other thread, in a task of the page's ([`web`]), which does what [`link`] says.

use std::time::Duration;

use crate::hub::{self, Error, ProtocolMismatch};
use crate::state::{ClientToHub, HubToClient};

#[cfg(any(target_family = "wasm", test))]
mod link;
#[cfg(not(target_family = "wasm"))]
mod native;
#[cfg(target_family = "wasm")]
mod web;

#[cfg(not(target_family = "wasm"))]
pub use native::Client;
#[cfg(target_family = "wasm")]
pub use web::Client;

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
    /// Made as it is sent, see [`Client::send_with`].
    Build(Box<dyn FnOnce() -> ClientToHub + Send>),
}

impl Outgoing {
    fn of(message: &ClientToHub) -> Result<Self, Error> {
        serde_json::to_string(message)
            .map(Self::Text)
            .map_err(|e| Error::Other(e.to_string()))
    }

    /// The text to send, if it can be written as one.
    fn text(self) -> Option<String> {
        match self {
            Self::Text(text) => Some(text),
            Self::Build(build) => serde_json::to_string(&build()).ok(),
        }
    }
}

const PING: &str = r#"{"type":"ping"}"#;

/// Told where nothing came after a ping.
const SILENT: &str = "gasho-hub が ping に答えません";

/// What `/ws/client` of the gasho-hub at `server` is opened at: the latest operations only, as the instructions are
/// counted from their times (`sentAt`). An older gasho-hub ignores it and sends those of 48 hours.
fn client_url(server: &str) -> Result<String, Error> {
    Ok(format!("{}?operations=latest", hub::ws_url(server)?))
}

/// The answer of gasho-hub's `/api/health`, asked before a connection: whether this app cannot use its protocol, or
/// why the connection is not to be made.
fn mismatch_of(answer: Result<(), Error>) -> Result<Option<ProtocolMismatch>, String> {
    match answer {
        Ok(()) => Ok(None),
        Err(Error::Protocol(mismatch)) => Ok(Some(mismatch)),
        Err(error) => Err(error.to_string()),
    }
}
