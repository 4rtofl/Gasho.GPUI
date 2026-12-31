// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tools of the message box that Gasho Canary has for the sessions of every agent (4rtofl/Gasho.Epic#2100): Codex's
//! Fast, Plan, the goal, 「回答を簡略化」 ([`super::simplify`]) and the orchestration. Claude Code's Ultracode and Fast are
//! [`super::pickers`]' own.

use gasho_gpui::model;
use gasho_gpui::state::{CLAUDE, MachineInfo, SessionInfo};

use super::pickers::{Switch, Tools};
use super::{Picks, simplify};

/// Those of them that `session` has, with what is picked for its next message: each where both its working server and
/// its agent take it, but for 「回答を簡略化」, which goes by the agent alone.
pub(super) fn offered(machine: &MachineInfo, session: &SessionInfo, picks: &Picks) -> Tools {
    let agent = session.agent();
    let offers = |tool: &str| model::supports(&machine.features, tool) && machine.can_do(agent, tool);
    let switch = |picked: Option<bool>, current: bool| Switch {
        value: picked.unwrap_or(current),
        current,
    };
    // An orchestrator's own work is not handed on, and a chat or a Reaction's conversation has none to hand.
    let orchestrates = offers("orchestration") && machine.lists(session) && session.subtask.is_none();
    Tools {
        ultracode: None,
        fast: (offers("fast") && next_model_has_fast(machine, session, picks))
            .then(|| switch(picks.fast, session.fast)),
        plan: offers("plan").then(|| switch(picks.plan, session.plan)),
        // Of one message: the session is never told to be on it.
        goal: offers("goal").then(|| switch(picks.goal, false)),
        simplify: simplify::switch(machine, session, picks.simplify),
        orchestration: orchestrates.then(|| switch(picks.orchestration, session.orchestration)),
    }
}

/// Whether the next reply of a session of an agent that lists its own models runs on one with Fast.
fn next_model_has_fast(machine: &MachineInfo, session: &SessionInfo, picks: &Picks) -> bool {
    if session.agent() == CLAUDE {
        return false;
    }
    machine.agents.get(session.agent()).is_some_and(|agent| {
        let next = model::next_model(
            &agent.models,
            session,
            picks.agent_model.as_deref(),
            picks.agent_effort.as_deref(),
        );
        (agent.models.iter()).any(|model| model.fast && Some(&model.id) == next.model.as_ref())
    })
}
