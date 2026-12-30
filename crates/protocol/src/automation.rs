// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The automations of a working server (4rtofl/Gasho.Epic#251; docs/automations.md of 4rtofl/Gasho.Hub): what
//! gasho-daemon tells of them (`MachineInfo.automations`), and what each run started or let pass (`automation.runs`).

use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// What starts an automation's session: an event on GitHub, a time, or a session that stopped. `repo`: the repository
/// on GitHub ("owner/name"). `author`: by this login only. `body`: whose text has this in it, as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AutomationTrigger {
    /// A review submitted on a pull request. `state`: of this verdict only.
    Review {
        repo: String,
        author: Option<String>,
        state: Option<String>,
        body: Option<String>,
    },
    /// The checks of a pull request's head commit have all ended. `conclusion`: ending so only.
    Checks { repo: String, conclusion: Option<String> },
    /// A comment on an issue or a pull request. `on`: on these only ("issue" or "pr").
    Comment {
        repo: String,
        on: Option<String>,
        author: Option<String>,
        body: Option<String>,
    },
    /// Every day at `at` ("HH:MM", the working server's local time), or on the days `days` only.
    Schedule {
        at: String,
        #[serde(default)]
        days: Option<Vec<String>>,
    },
    /// A review requested of a person on a pull request. `reviewer`: of
    /// this login only, or "@me".
    #[serde(rename_all = "camelCase")]
    ReviewRequest {
        repo: String,
        reviewer: Option<String>,
        author: Option<String>,
    },
    /// A session that gasho-daemon started stopped, in the folder `folder` or below it (4rtofl/Gasho.Epic#1251).
    /// `state`: this way only ("question" or "ended"). `body`: whose question, or last reply, has this in it. Told of
    /// by Gasho Canary only.
    Session {
        #[serde(rename = "in")]
        folder: String,
        state: Option<String>,
        body: Option<String>,
    },
    /// One of a later gasho-daemon, which this app does not know.
    #[serde(other)]
    Unknown,
}

/// Where an automation starts its session: the worktree that has the pull request's branch checked out (of a session
/// that stopped, that session's folder), or `path`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AutomationFolder {
    Worktree,
    Path {
        path: String,
    },
    #[serde(other)]
    Unknown,
}

/// An automation: when its trigger happens, gasho-daemon starts a session in its folder and sends it its prompt.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Automation {
    pub id: String,
    pub name: String,
    /// One emoji the Reaction is shown by; none shows the initials of its name.
    #[serde(default, deserialize_with = "crate::read::empty_as_none")]
    pub emoji: Option<String>,
    /// Made on the screen and not defined yet: it has no trigger, folder nor prompt, and is not enabled until its
    /// conversation defines them (`gasho-daemon automation edit`).
    #[serde(default, deserialize_with = "crate::read::null_as_default")]
    pub draft: bool,
    /// None while it is a draft.
    #[serde(default)]
    pub trigger: Option<AutomationTrigger>,
    #[serde(default)]
    pub folder: Option<AutomationFolder>,
    /// The text sent, with `{number}` and the others filled in with the event's.
    #[serde(default)]
    pub prompt: Option<String>,
    /// false: paused.
    pub enabled: bool,
    /// When it last started a session or let an event pass (ms since the epoch).
    #[serde(default)]
    pub last_run_at: Option<f64>,
    /// Why GitHub could not be read for it the last time.
    #[serde(default)]
    pub error: Option<String>,
    /// Its sessions start with Claude in Chrome.
    #[serde(default)]
    pub chrome: bool,
    /// The session of its conversation, which gasho-daemon starts (`automation.create`, `automation.chat`): its
    /// `SessionInfo.automationId` is this one's id. None for one made before Reactions, until its
    /// conversation is opened.
    #[serde(default)]
    pub chat_session_id: Option<String>,
}

impl Automation {
    /// What runs it: its trigger, or none while it is a draft.
    pub fn defined(&self) -> Option<(&AutomationTrigger, &AutomationFolder, &str)> {
        match (&self.trigger, &self.folder, &self.prompt) {
            (Some(trigger), Some(folder), Some(prompt)) if !self.draft => Some((trigger, folder, prompt)),
            _ => None,
        }
    }

    /// Whether ▷ can run it now: defined, and in a folder of its own (the worktree of a pull request's branch needs
    /// one, and the folder of a session that stopped such a session, which ▷ has none of). A paused one runs too.
    pub fn runs_by_hand(&self) -> bool {
        self.defined()
            .is_some_and(|(_, folder, _)| matches!(folder, AutomationFolder::Path { .. }))
    }
}

/// The event that ran an automation.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AutomationEvent {
    /// "review", "checks", "comment", "schedule", "reviewRequest" or "session".
    pub kind: String,
    /// When it happened (ms since the epoch).
    pub at: f64,
    pub repo: Option<String>,
    pub number: Option<u64>,
    /// The pull request's or the issue's, or the name of the session that stopped.
    pub title: Option<String>,
    /// The review's, comment's or pull request's page on GitHub.
    pub url: Option<String>,
    /// Who reviewed or commented; for a reviewRequest, who opened the pull request.
    pub author: Option<String>,
    /// For a reviewRequest: of whom the review was requested.
    pub reviewer: Option<String>,
    /// A review's verdict, how the checks ended, or how a session stopped.
    pub state: Option<String>,
}

/// What an event of an automation started, or why it started nothing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRun {
    pub id: String,
    /// The automation it is of.
    #[serde(default)]
    pub automation_id: String,
    /// The automation's name then.
    pub name: String,
    pub at: f64,
    pub event: AutomationEvent,
    /// The session started.
    #[serde(default)]
    pub session_id: Option<String>,
    /// "noWorktree", "dailyLimit" or "launchFailed".
    #[serde(default)]
    pub skipped: Option<String>,
    /// What went wrong, or why there is no worktree.
    #[serde(default)]
    pub error: Option<String>,
    /// The last answer of the session it started (at most 4000 characters), once it answered its first prompt: what
    /// the Reaction's conversation posts.
    #[serde(default, deserialize_with = "crate::read::empty_as_none")]
    pub summary: Option<String>,
    /// When the session it started answered its first prompt, or ended before it did (with no summary).
    #[serde(default)]
    pub finished_at: Option<f64>,
}

impl AutomationRun {
    /// Whether the session it started still works on its prompt: one started and not finished.
    pub fn working(&self) -> bool {
        self.session_id.is_some() && self.skipped.is_none() && self.finished_at.is_none()
    }
}

/// A list of what gasho-daemon told, without the items this app cannot read (of a later gasho-daemon): one of them
/// would otherwise lose the whole list, or the whole working server.
pub fn readable<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: for<'a> Deserialize<'a>,
{
    let Some(Value::Array(list)) = Option::<Value>::deserialize(deserializer)? else {
        return Ok(None);
    };
    Ok(Some(
        list.into_iter().filter_map(|item| T::deserialize(item).ok()).collect(),
    ))
}
