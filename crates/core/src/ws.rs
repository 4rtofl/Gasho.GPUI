// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The connection to gasho-hub's `/ws/client`, kept open: it connects again after a cut, and stops for good once
//! gasho-hub no longer knows the token. On a computer, on a thread of its own ([`native`]); on the web, where there is
//! no other thread, in a task of the page's ([`web`]), which does what [`link`] says.

use std::borrow::Cow;
use std::fmt;
use std::time::Duration;

use serde::Deserialize;

use crate::http::NO_ANSWER;
use crate::hub::{self, Agent, Error, ProtocolMismatch};
use crate::state::{ClientToHub, HubToClient};
use crate::{i18n, not_shown};

#[cfg(any(target_family = "wasm", test))]
mod link;
#[cfg(not(target_family = "wasm"))]
mod native;
#[cfg(not(target_family = "wasm"))]
pub(crate) mod polled;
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
    /// A message came that this app cannot read: it is skipped, and the connection goes on.
    Unreadable(Unreadable),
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

/// Why a message of gasho-hub could not be read. It goes to the log, so it has nothing of what the message holds, which
/// may be of a conversation, or a token.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Unreadable {
    /// Its `type`, where that is one this app knows.
    kind: Option<String>,
    why: String,
}

impl Unreadable {
    fn of(text: &str, error: &serde_json::Error) -> Self {
        #[derive(Deserialize)]
        struct Typed {
            r#type: String,
        }
        // Any other type is read as `Unrecognized`, whatever comes with it.
        let known = |kind: &String| {
            let alone = serde_json::from_value(serde_json::json!({ "type": kind }));
            !matches!(alone, Ok(HubToClient::Unrecognized))
        };
        Self {
            kind: (serde_json::from_str(text).ok())
                .map(|Typed { r#type }| r#type)
                .filter(known),
            why: why(error),
        }
    }

    /// Whether it is the list of the working servers and their sessions, which each connection begins with.
    pub fn is_snapshot(&self) -> bool {
        self.kind.as_deref() == Some("snapshot")
    }
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = self.kind.as_deref().unwrap_or(not_shown!("type は不明"));
        not_shown!(write!(
            f,
            "Gasho サーバーからのメッセージを読めませんでした（{kind}）: {}",
            self.why
        ))
    }
}

/// What `error` says without the value it is of, which serde quotes: only of the errors whose other words are the code's
/// own, and without the place, so that the same error reads the same in each message.
fn why(error: &serde_json::Error) -> String {
    if !error.is_data() {
        return not_shown!("JSON として読めません").into();
    }
    let text = error.to_string();
    let place = format!(" at line {} column {}", error.line(), error.column());
    let text = text.strip_suffix(&place).unwrap_or(&text);
    if text.starts_with("missing field `") || text.starts_with("duplicate field `") {
        return text.into();
    }
    // The value may read as the rest of an error does: what was expected is after the last of these words.
    match text.rsplit_once(", expected ") {
        Some((found, expected))
            if ["invalid type: ", "invalid value: ", "unknown variant `"]
                .iter()
                .any(|known| found.starts_with(known)) =>
        {
            let found = found.split(['`', '"']).next().unwrap_or_default();
            format!("{}, expected {expected}", found.trim_end())
        }
        _ => not_shown!("形が違います").into(),
    }
}

/// What `text`, a message of gasho-hub, tells the screen.
pub fn read(text: &str) -> Event {
    match serde_json::from_str(text) {
        Ok(message) => Event::Message(message),
        Err(error) => Event::Unreadable(Unreadable::of(text, &error)),
    }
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

/// What gasho-hub says as it closes the connection of an app, always in these words (Gasho.Hub's `go/internal/relay`).
const CLOSE_REASONS: [&str; 2] = ["registration revoked", "this browser is not registered"];

/// Why a connection is gone, or could not be made.
enum Lost {
    /// Closed by the other side, with what it wrote: 1005 where it gave no code, and 1006 where the page says that the
    /// connection was cut (docs/web-host.md).
    Closed { code: u16, reason: String },
    /// Refused as it was to be opened, with the HTTP status.
    Refused { status: u16, message: String },
    /// As this app, the system or the page `says` it, which may have what the other side wrote or where that is.
    Failed {
        says: String,
        /// What the run log is told of it: its kind alone, and none where that is not known.
        kind: Option<Cow<'static, str>>,
    },
}

impl Lost {
    /// The app itself `says` it, always in these words.
    fn app(says: Cow<'static, str>) -> Self {
        Self::Failed {
            says: says.clone().into_owned(),
            kind: Some(says),
        }
    }

    /// The page `says` it, which may be anything.
    #[cfg(any(target_family = "wasm", test))]
    fn page(says: String) -> Self {
        Self::Failed { says, kind: None }
    }

    /// As the screen is told it.
    fn told(&self) -> String {
        let (code, reason) = match self {
            Self::Closed { code, reason } => (*code, reason),
            Self::Refused { message: says, .. } | Self::Failed { says, .. } => return says.clone(),
        };
        match code {
            1005 => i18n::text("app-ws-closed").into(),
            1006 => i18n::text("app-ws-cut").into(),
            _ if reason.is_empty() => i18n::text_with("app-ws-closed-code", [("code", code.to_string().into())]),
            _ => i18n::text_with(
                "app-ws-closed-why",
                [("code", code.to_string().into()), ("reason", reason.as_str().into())],
            ),
        }
    }

    /// As the run log keeps it, of a connection that was `opened` or was not yet: without what the other side wrote, which
    /// may be of a conversation, unless it is what gasho-hub always says.
    fn logged(&self, opened: bool) -> String {
        match self {
            Self::Closed { code: 1005, .. } => "closed".into(),
            Self::Closed { code: 1006, .. } => "cut".into(),
            Self::Closed { code, reason } if CLOSE_REASONS.contains(&reason.as_str()) => {
                format!("closed ({code}: {reason})")
            }
            Self::Closed { code, .. } => format!("closed ({code})"),
            Self::Refused { status, .. } => format!("not opened: HTTP {status}"),
            Self::Failed { kind: Some(kind), .. } if opened => format!("cut: {kind}"),
            Self::Failed { kind: None, .. } if opened => "cut".into(),
            Self::Failed { kind, .. } => format!("not opened: {}", kind.as_deref().unwrap_or(NO_ANSWER)),
        }
    }
}

/// Nothing came after a ping.
fn silent() -> Lost {
    Lost::app(i18n::text("app-ws-ping"))
}

/// What `/ws/client` of the gasho-hub at `server` is opened at: the latest operations only, as the instructions are
/// counted from their times (`sentAt`). An older gasho-hub ignores it and sends those of 48 hours.
fn client_url(server: &str) -> Result<String, Error> {
    Ok(format!("{}?operations=latest", hub::ws_url(server)?))
}

/// Asks `/api/health` of the gasho-hub at `server` before a connection: whether this app cannot use its protocol, or why
/// the connection is not to be made.
async fn check_health(agent: &Agent, server: &str) -> Result<Option<ProtocolMismatch>, Lost> {
    let (agent, notes) = agent.noted();
    match hub::check_health(&agent, server).await {
        Ok(()) => Ok(None),
        Err(Error::Protocol(mismatch)) => Ok(Some(mismatch)),
        Err(error) => Err(Lost::Failed {
            says: error.to_string(),
            kind: Some(notes.why().into()),
        }),
    }
}
