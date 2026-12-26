// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The usage limits work goes to another model for (4rtofl/Gasho.Epic#1737): a worker's, which gasho-daemon starts
//! again with the next model of its role ([`Reroute`]), and an orchestrator's, whose person picks who goes on
//! ([`Handoff`]). What is said of them is here, so that the card and the note say it alike.

use serde::Deserialize;

use super::settings::ModelRef;
use crate::state::agent_name;
use crate::usage::{clamp_percent, reset_label, span_name};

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

impl Limit {
    /// What the limit is called, with whose it is. `account`: the name of its account, where it is to be told from
    /// others.
    pub fn name(&self, account: Option<&str>) -> String {
        let whose = agent_name(&self.agent);
        let account = account.map(|account| format!("（{account}）")).unwrap_or_default();
        let limit = match (self.window.minutes.map(span_name), &self.window.name) {
            (Some(span), Some(name)) => format!("{span}の上限（{name}）"),
            (Some(span), None) => format!("{span}の上限"),
            // Its name is in the letters of its agent, with the space they have beside them.
            (None, Some(name)) => format!(" {name} の上限"),
            (None, None) => "使用量の上限".to_owned(),
        };
        // 「Codex の週の上限」, and 「Codex（仕事用）の週の上限」.
        let space = if account.is_empty() { " " } else { "" };
        format!("{whose}{account}{space}の{limit}")
    }

    /// What happened, first in the card of a [`Handoff`].
    pub fn happened(&self, account: Option<&str>) -> String {
        let name = self.name(account);
        match (self.kind, self.percent) {
            (LimitKind::Reached, _) => format!("{name}に達しました。"),
            (LimitKind::Near, Some(percent)) => format!("{name}を {}% 使いました。", clamp_percent(percent)),
            (LimitKind::Near, None) => format!("{name}が近づいています。"),
        }
    }

    /// Why the work went to another model.
    pub fn reason(&self, account: Option<&str>) -> String {
        let name = self.name(account);
        match (self.kind, self.percent) {
            (LimitKind::Reached, _) => format!("{name}に達したため"),
            (LimitKind::Near, Some(percent)) => format!("{name}を {}% 使っていたため", clamp_percent(percent)),
            (LimitKind::Near, None) => format!("{name}が近づいていたため"),
        }
    }

    /// When it starts again, as it is said after [`Self::happened`]: none where it is not known.
    pub fn resets(&self, now: f64) -> Option<String> {
        let at = self.resets_at?;
        Some(if at <= now {
            "もうリセットされています。".to_owned()
        } else {
            format!("{}されます。", reset_label(at, now))
        })
    }

    /// What comes of the session that is not handed over. gasho-daemon does not go on with it by itself once the limit
    /// starts again.
    pub fn staying(&self, now: f64) -> &'static str {
        match (self.kind, self.resets_at) {
            (LimitKind::Reached, None) => "また使えるようになったら、この会話で続けられます",
            (LimitKind::Reached, Some(at)) if at > now => "リセットのあと、この会話で続けられます",
            (LimitKind::Near | LimitKind::Reached, _) => "この会話のまま続けられます",
        }
    }
}
