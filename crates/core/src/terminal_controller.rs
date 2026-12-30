// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The terminals on the screen, and which of gasho-hub's answers is whose. gasho-hub gives a terminal's ID only as it
//! answers `terminal.open`, so the answer may come once its terminal is off the screen, was given up on or was opened
//! again: nothing else would close the terminal it brings, which is closed as it comes.
//!
//! It sends nothing and keeps no time: what to send is given back, and the caller says what could not be sent and when
//! [`OPEN_TIMEOUT`] is over.

use std::{collections::BTreeMap, time::Duration};

use crate::{
    i18n,
    state::{ClientToHub, HubToClient},
    terminal::{REQUEST_PREFIX, Status, Terminal},
};

/// How long the answer to a `terminal.open` is waited for.
pub const OPEN_TIMEOUT: Duration = Duration::from_secs(20);

/// A terminal on the screen, from [`TerminalController::add`] to [`TerminalController::remove`], however often its
/// shell is opened again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TerminalKey(u64);

/// One `terminal.open`, which its answer names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(String);

impl RequestId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The folder a shell is opened in: a session's, on its working server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub machine: String,
    pub session_id: String,
}

/// What a message of gasho-hub did.
#[derive(Debug, Default, PartialEq)]
pub struct Received {
    /// The terminal it was for, to be drawn again.
    pub terminal: Option<TerminalKey>,
    /// Its shell ended by itself, rather than with the connection or the working server's.
    pub shell_ended: bool,
    /// What to send back, in this order.
    pub replies: Vec<ClientToHub>,
}

struct Attachment {
    /// The plugin that opens it: gasho-hub checks its permission `terminal`.
    plugin: String,
    /// The working server it was last asked of.
    machine: Option<String>,
    terminal: Terminal,
}

impl Attachment {
    fn takes(&self, message: &HubToClient) -> bool {
        match message {
            HubToClient::TerminalOpened {
                request_id, machine, ..
            } => self.terminal.pending(request_id) && self.machine.as_ref() == Some(machine),
            HubToClient::TerminalOutput { terminal, .. } | HubToClient::TerminalExit { terminal, .. } => {
                self.terminal.id() == Some(terminal)
            }
            _ => false,
        }
    }
}

/// The terminals of one connection to gasho-hub. There is to be one of it: it closes what the answers to requests of
/// this app's that are none of its own bring.
#[derive(Default)]
pub struct TerminalController {
    terminals: BTreeMap<TerminalKey, Attachment>,
    next_key: u64,
    next_request: u64,
}

impl TerminalController {
    /// A terminal `plugin` shows, waiting to be opened.
    pub fn add(&mut self, plugin: String) -> TerminalKey {
        self.next_key += 1;
        let key = TerminalKey(self.next_key);
        self.terminals.insert(
            key,
            Attachment {
                plugin,
                machine: None,
                terminal: Terminal::default(),
            },
        );
        key
    }

    /// The terminal is off the screen, and its shell goes on without it: what to send, if it was open. One still
    /// opening is closed as its answer comes.
    #[must_use = "gasho-hub is to be sent it"]
    pub fn remove(&mut self, key: TerminalKey) -> Option<ClientToHub> {
        let attachment = self.terminals.remove(&key)?;
        attachment.terminal.id().map(close)
    }

    pub fn terminal(&self, key: TerminalKey) -> Option<&Terminal> {
        self.terminals.get(&key).map(|attachment| &attachment.terminal)
    }

    /// For its size, its keys, its selection and [`Terminal::retry`]. It is opened by [`Self::open`], and takes
    /// gasho-hub's messages by [`Self::receive`].
    pub fn terminal_mut(&mut self, key: TerminalKey) -> Option<&mut Terminal> {
        self.terminals.get_mut(&key).map(|attachment| &mut attachment.terminal)
    }

    /// Opens the terminal in `folder`, if it waits to be: the request, and what to send.
    #[must_use = "gasho-hub is to be sent it"]
    pub fn open(&mut self, key: TerminalKey, folder: Folder) -> Option<(RequestId, ClientToHub)> {
        let attachment = self.terminals.get_mut(&key)?;
        if attachment.terminal.status != Status::Waiting {
            return None;
        }
        self.next_request += 1;
        let request = RequestId(format!("{REQUEST_PREFIX}{}", self.next_request));
        attachment.machine = Some(folder.machine.clone());
        let message = attachment.terminal.open(
            request.0.clone(),
            attachment.plugin.clone(),
            folder.machine,
            folder.session_id,
        );
        Some((request, message))
    }

    /// `request` could not be sent: the terminal that failed with it.
    pub fn not_sent(&mut self, request: &RequestId, error: String) -> Option<TerminalKey> {
        let (&key, attachment) = self
            .terminals
            .iter_mut()
            .find(|(_, attachment)| attachment.terminal.pending(&request.0))?;
        attachment.terminal.fail(error);
        Some(key)
    }

    /// [`OPEN_TIMEOUT`] is over since `request` was sent: the terminal that failed with it, if it still waited for the
    /// answer.
    pub fn timed_out(&mut self, request: &RequestId) -> Option<TerminalKey> {
        self.not_sent(request, i18n::text("common-no-reply").into())
    }

    /// The connection to gasho-hub went away, which closes its terminals: those open or opening wait to be opened
    /// again.
    pub fn disconnected(&mut self) {
        for attachment in self.terminals.values_mut() {
            attachment.terminal.disconnected();
        }
    }

    pub fn receive(&mut self, message: HubToClient) -> Received {
        let taker = self
            .terminals
            .iter_mut()
            .find(|(_, attachment)| attachment.takes(&message));
        let Some((&key, attachment)) = taker else {
            return Received {
                replies: close_unclaimed(&message).into_iter().collect(),
                ..Received::default()
            };
        };
        Received {
            terminal: Some(key),
            shell_ended: matches!(message, HubToClient::TerminalExit { error: None, .. }),
            replies: attachment.terminal.receive(message),
        }
    }
}

fn close(terminal: &str) -> ClientToHub {
    ClientToHub::TerminalClose {
        terminal: terminal.into(),
    }
}

/// Closes the terminal that `message`, which none on the screen takes, opened for this app.
fn close_unclaimed(message: &HubToClient) -> Option<ClientToHub> {
    match message {
        HubToClient::TerminalOpened {
            request_id,
            terminal: Some(terminal),
            error: None,
            ..
        } if request_id.starts_with(REQUEST_PREFIX) => Some(close(terminal)),
        _ => None,
    }
}
