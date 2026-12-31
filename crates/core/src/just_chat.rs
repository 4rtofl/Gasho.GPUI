// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The built-in Chat's plugin, just-chat: its id and API, its chats as its daemon part gives them, and what comes next
//! for a chat's conversation.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use web_time::Instant;

pub struct JustChat;

impl JustChat {
    pub const ID: &str = "just-chat";
    pub const API: &str = "1.30";
}

/// The key of Just Chat's shared state that holds the working server new chats start on (its machine id), as
/// gasho-web's Just Chat keeps it: the same for every screen.
pub const WORKING_SERVER: &str = "workingServer";
pub const FRESH_FOR: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Claude,
    Codex,
    Antigravity,
}

impl Agent {
    /// The agents a chat starts with, in the order of the first screen's buttons.
    pub const ALL: [Self; 3] = [Self::Claude, Self::Codex, Self::Antigravity];

    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Antigravity => "antigravity",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
        }
    }

    /// What the first screen's button calls it: by its models' name.
    pub fn start_name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "GPT",
            Self::Antigravity => "Gemini",
        }
    }

    /// What a new chat of it starts with: Claude Code with Opus and Gasho's default effort; Codex and Antigravity with
    /// Gasho's defaults for them.
    pub fn new_chat(self) -> Options {
        Options {
            agent: self,
            model: (self == Self::Claude).then(|| "opus".into()),
            effort: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Options {
    pub agent: Agent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chat {
    pub id: String,
    pub title: Option<String>,
    #[serde(flatten)]
    pub options: Options,
    pub created_at: f64,
    pub session_id: Option<String>,
    pub cwd: String,
}

impl Chat {
    /// Its name, of its own or its session's: none while it has none.
    pub fn title<'a>(&'a self, session_title: Option<&'a str>, session_name: Option<&'a str>) -> Option<&'a str> {
        self.title
            .as_deref()
            .into_iter()
            .chain(session_title)
            .chain(session_name.filter(|name| !name.ends_with("-gasho")))
            .map(str::trim)
            .find(|name| !name.is_empty())
    }
}

#[derive(Deserialize)]
pub struct ChatList {
    pub chats: Vec<Chat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    pub machine: String,
    pub chat: String,
}

impl Key {
    pub fn new(machine: &str, chat: &str) -> Self {
        Self {
            machine: machine.into(),
            chat: chat.into(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Unopened,
    Starting,
    StartFailed(String),
    Opening,
    Waiting(Instant),
    Open,
    /// Why, or none where the session resumed did not come.
    OpenFailed(Option<String>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Next<'a> {
    Offline,
    Launch,
    Resume(&'a str),
    Waiting,
    Show,
    Hold,
}

#[derive(Debug, Default)]
pub struct Conversation {
    pub phase: Phase,
    attempted_resume: bool,
}

impl Conversation {
    pub fn next<'a>(&mut self, chat: &'a Chat, online: bool, listed: bool, now: Instant) -> Next<'a> {
        if !online {
            return Next::Offline;
        }
        if listed {
            if matches!(self.phase, Phase::Opening | Phase::Starting | Phase::OpenFailed(_)) {
                return Next::Hold;
            }
            self.phase = Phase::Open;
            return Next::Show;
        }
        match self.phase {
            Phase::Starting | Phase::Opening | Phase::StartFailed(_) | Phase::OpenFailed(_) => Next::Hold,
            Phase::Waiting(until) if now < until => Next::Waiting,
            Phase::Unopened | Phase::Open | Phase::Waiting(_) => match chat.session_id.as_deref() {
                None => Next::Launch,
                Some(_) if self.attempted_resume => {
                    self.phase = Phase::OpenFailed(None);
                    Next::Hold
                }
                Some(id) => {
                    self.attempted_resume = true;
                    self.phase = Phase::Opening;
                    Next::Resume(id)
                }
            },
        }
    }

    pub fn started(&mut self, result: Result<(), String>, now: Instant) {
        self.phase = match result {
            Ok(()) => Phase::Waiting(now + FRESH_FOR),
            Err(error) if self.phase == Phase::Starting => Phase::StartFailed(error),
            Err(error) => Phase::OpenFailed(Some(error)),
        };
    }
}
