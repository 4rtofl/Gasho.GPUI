// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The usage limits work goes to another model for (4rtofl/Gasho.Epic#1737): a worker's, which gasho-daemon starts
//! again with the next model of its role ([`Reroute`]), and an orchestrator's, whose person picks who goes on
//! ([`Handoff`]). What is said of them is here, so that the card and the note say it alike.

use std::borrow::Cow;

use serde::Deserialize;

use super::settings::ModelRef;
use crate::i18n::{self, plain};
use crate::state::agent_name;
use crate::usage::{clamp_percent, reset_label, window_limit_name};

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
        let limit = match (self.window.minutes, &self.window.name) {
            (Some(minutes), name) => window_limit_name(minutes, name.as_deref()),
            (None, Some(name)) => i18n::text_with("orchestration-limit-of-model", [("model", name.as_str().into())]),
            (None, None) => i18n::text("usage-plan-limit").into(),
        };
        let (agent, limit) = (("agent", agent_name(&self.agent).into()), ("limit", limit.into()));
        // 「Codex の週の上限」, and 「Codex（仕事用）の週の上限」.
        match account {
            Some(account) => i18n::text_with(
                "orchestration-limit-of-account",
                [agent, limit, ("account", account.into())],
            ),
            None => i18n::text_with("orchestration-limit", [agent, limit]),
        }
    }

    /// What happened, first in the card of a [`Handoff`].
    pub fn happened(&self, account: Option<&str>) -> String {
        let limit = ("limit", self.name(account).into());
        match (self.kind, self.percent) {
            (LimitKind::Reached, _) => i18n::text_with("orchestration-reached", [limit]),
            (LimitKind::Near, Some(percent)) => i18n::text_with(
                "orchestration-used",
                [limit, ("percent", plain(clamp_percent(percent)))],
            ),
            (LimitKind::Near, None) => i18n::text_with("orchestration-near", [limit]),
        }
    }

    /// Why the work went to another model.
    pub fn reason(&self, account: Option<&str>) -> String {
        let limit = ("limit", self.name(account).into());
        match (self.kind, self.percent) {
            (LimitKind::Reached, _) => i18n::text_with("orchestration-as-reached", [limit]),
            (LimitKind::Near, Some(percent)) => i18n::text_with(
                "orchestration-as-used",
                [limit, ("percent", plain(clamp_percent(percent)))],
            ),
            (LimitKind::Near, None) => i18n::text_with("orchestration-as-near", [limit]),
        }
    }

    /// When it starts again, as it is said after [`Self::happened`]: none where it is not known.
    pub fn resets(&self, now: f64) -> Option<String> {
        let at = self.resets_at?;
        Some(if at <= now {
            i18n::text("orchestration-reset-done").into()
        } else {
            i18n::text_with("orchestration-resets", [("reset", reset_label(at, now).into())])
        })
    }

    /// What comes of the session that is not handed over. gasho-daemon does not go on with it by itself once the limit
    /// starts again.
    pub fn staying(&self, now: f64) -> Cow<'static, str> {
        i18n::text(match (self.kind, self.resets_at) {
            (LimitKind::Reached, None) => "orchestration-stays-once-usable",
            (LimitKind::Reached, Some(at)) if at > now => "orchestration-stays-after-reset",
            (LimitKind::Near | LimitKind::Reached, _) => "orchestration-stays",
        })
    }
}
