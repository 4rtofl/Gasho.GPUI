// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The usage limits work goes to another model for (4rtofl/Gasho.Epic#1737): a worker's, which gasho-daemon starts
//! again with the next model of its role ([`Reroute`]), and an orchestrator's, whose person picks who goes on
//! ([`Handoff`]).

use serde::Deserialize;

use super::settings::ModelRef;

/// The limit of a plan, as it was when work was, or is to be, given to another model.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub agent: String,
    /// The account it is of: none for the agent's default account.
    pub account: Option<String>,
    pub window: LimitWindow,
    pub kind: LimitKind,
    /// How much of it was used.
    pub percent: Option<f64>,
    /// When it starts again, in milliseconds.
    pub resets_at: Option<f64>,
}

/// What a limit is over. Either may be absent, as the agent tells it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LimitWindow {
    pub minutes: Option<f64>,
    /// The model, or the group of models, it is of alone.
    pub name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LimitKind {
    /// The share set ([`super::settings::Limits`]) was used: work goes to another before it stops.
    Near,
    /// All of it was. What stopped may be a subtask alone.
    Reached,
}

/// `SessionInfo.rerouted`: a model the session's work went on from.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Reroute {
    pub from: ModelRef,
    pub limit: Limit,
}

/// `SessionInfo.handoff`: an orchestrator that asks who goes on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Handoff {
    pub id: String,
    pub limit: Limit,
    /// Who can, the best first: empty where none can now.
    pub candidates: Vec<ModelRef>,
}
