// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The run logs read from a screen (4rtofl/Gasho.Epic#2233), Gasho Canary's: a page of what gasho-daemon, gasho-hub or
//! gasho-senju wrote of its own work ([`ClientToHub::LogGet`]), the newest line first. gasho-hub passes it on to the one
//! asked, and answers for itself.
//!
//! [`ClientToHub::LogGet`]: crate::messages::ClientToHub::LogGet

use serde::{Deserialize, Serialize};

use crate::messages::{readable_list, readable_option};
use crate::read::{empty_as_none, null_as_default};

/// Whose log it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LogTarget {
    /// That of [`LogGet::machine`].
    Daemon,
    Hub,
    /// That of [`LogGet::device`].
    Senju,
}

/// How much a line matters, the most first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

/// Asks for a page of a log. Times are in ms since the epoch.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogGet {
    pub request_id: String,
    pub target: LogTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// Where the page before ended ([`LogPage::cursor`]); none for the newest lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Lines from this time on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// Lines before this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
    /// Lines that matter as much as this or more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<LogLevel>,
    /// Lines that have this in them, or in what wrote them, in capitals or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// 1 to 500.
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LogLine {
    /// ms since the epoch.
    pub at: i64,
    pub level: LogLevel,
    /// The part of the program that wrote it.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub source: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub text: String,
}

/// Why a log was not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogRefusal {
    /// The one asked is not connected, or is no longer.
    Offline,
    /// The one asked is an older one, which cannot be asked.
    Unsupported,
    /// What was asked for makes no sense to it.
    Invalid,
    /// It keeps none.
    Off,
    Unreadable,
    /// It did not answer, or has too much to answer.
    Timeout,
}

/// What came of a [`LogGet`].
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogPage {
    pub request_id: String,
    /// The newest first.
    #[serde(default, deserialize_with = "readable_list")]
    pub lines: Vec<LogLine>,
    /// What the older ones are asked for by, also where the page has no line; none where there are none.
    #[serde(default)]
    pub cursor: Option<String>,
    /// How many lines could not be read, and were passed over.
    #[serde(default, deserialize_with = "null_as_default")]
    pub skipped: u64,
    /// Why it was not read, for people. There is no line then.
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, deserialize_with = "readable_option")]
    pub reason: Option<LogRefusal>,
}
