// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The folders of subtasks that the person has not trusted in Claude Code yet (4rtofl/Gasho.Epic#2185).

use serde::Deserialize;

/// `SessionInfo.trustRequests`: whether to trust a folder and start the subtask that was given in it. All of it is
/// needed: one read without its warnings would be answered without them seen.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TrustRequest {
    pub id: String,
    /// The subtask's.
    pub name: String,
    /// Its real path.
    pub folder: String,
    /// What Claude Code points out of the folder, as it wrote it: empty where there is nothing.
    pub warnings: Vec<String>,
    /// When it was first asked, in milliseconds: kept as it is asked again under another id with other warnings.
    pub at: f64,
}
