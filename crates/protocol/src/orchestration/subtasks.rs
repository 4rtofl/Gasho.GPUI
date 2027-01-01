// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions an orchestrator hands work to with its tool `orchestration_delegate` (4rtofl/Gasho.Epic#1941).

use serde::Deserialize;

/// `SessionInfo.subtask`: the session was handed work with `orchestration_delegate`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtask {
    /// The session the work was handed to first, which `orchestration_delegate` answered with: the same for those that
    /// take the work over.
    pub first_session_id: String,
    /// The session that goes on with the work in its place, its usage limit being reached.
    pub replaced_by: Option<String>,
    /// How its last turn went: none while it works or asks, and for a moment after.
    pub outcome: Option<Outcome>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Done,
    /// It ended in an error, or was stopped.
    Failed,
}
