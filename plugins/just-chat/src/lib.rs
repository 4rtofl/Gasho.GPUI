use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

pub mod view;

pub struct JustChat;

impl JustChat {
    pub const ID: &str = "just-chat";
    pub const API: &str = "1.24";
}

pub const LAST_CHOICE: &str = "lastChoice";
pub const FRESH_FOR: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Claude,
    Codex,
}

impl Agent {
    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    pub fn efforts(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["low", "medium", "high", "xhigh", "max"],
            Self::Codex => &["low", "medium", "high", "xhigh"],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub machine: String,
    #[serde(flatten)]
    pub options: Options,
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
    pub fn title<'a>(&'a self, session_title: Option<&'a str>, session_name: Option<&'a str>) -> &'a str {
        self.title
            .as_deref()
            .into_iter()
            .chain(session_title)
            .chain(session_name.filter(|name| !name.ends_with("-gasho")))
            .map(str::trim)
            .find(|name| !name.is_empty())
            .unwrap_or("新しいチャット")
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
    OpenFailed(String),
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
                    self.phase = Phase::OpenFailed("再開したセッションが見つかりません。".into());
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
            Err(error) => Phase::OpenFailed(error),
        };
    }
}
