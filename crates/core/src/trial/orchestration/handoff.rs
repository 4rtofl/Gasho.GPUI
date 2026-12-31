// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The usage limits work goes to another model for (4rtofl/Gasho.Epic#1737): a worker's, which gasho-daemon starts
//! again with the next model of its role ([`Reroute`]), and an orchestrator's, whose person picks who goes on
//! ([`Handoff`]). What is said of them is here, so that the card and the note say it alike.

use std::borrow::Cow;

pub use gasho_gpui_protocol::orchestration::handoff::*;

use crate::i18n::{self, plain};
use crate::state::agent_name;
use crate::usage::{clamp_percent, reset_label, window_limit_name};

/// What is said of a [`Limit`].
pub trait LimitText {
    /// What the limit is called, with whose it is. `account`: the name of its account, where it is to be told from
    /// others.
    fn name(&self, account: Option<&str>) -> String;

    /// What happened, first in the card of a [`Handoff`].
    fn happened(&self, account: Option<&str>) -> String;

    /// Why the work went to another model.
    fn reason(&self, account: Option<&str>) -> String;

    /// When it starts again, as it is said after [`Self::happened`]: none where it is not known.
    fn resets(&self, now: f64) -> Option<String>;

    /// What comes of the session that is not handed over. gasho-daemon does not go on with it by itself once the limit
    /// starts again.
    fn staying(&self, now: f64) -> Cow<'static, str>;
}

impl LimitText for Limit {
    fn name(&self, account: Option<&str>) -> String {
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

    fn happened(&self, account: Option<&str>) -> String {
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

    fn reason(&self, account: Option<&str>) -> String {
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

    fn resets(&self, now: f64) -> Option<String> {
        let at = self.resets_at?;
        Some(if at <= now {
            i18n::text("orchestration-reset-done").into()
        } else {
            i18n::text_with("orchestration-resets", [("reset", reset_label(at, now).into())])
        })
    }

    fn staying(&self, now: f64) -> Cow<'static, str> {
        i18n::text(match (self.kind, self.resets_at) {
            (LimitKind::Reached, None) => "orchestration-stays-once-usable",
            (LimitKind::Reached, Some(at)) if at > now => "orchestration-stays-after-reset",
            (LimitKind::Near | LimitKind::Reached, _) => "orchestration-stays",
        })
    }
}
