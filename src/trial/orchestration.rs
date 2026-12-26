// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! orchestration (4rtofl/Gasho.Epic#1735), Gasho Canary's: what is picked in the launch form to start a session as an
//! orchestrator, which hands work to sessions of other agents and models, where gasho-daemon takes it
//! ([`MachineInfo::can_launch_orchestration`]).

use crate::launch::Orchestration;
use crate::model::{Choice, Listed, catalog_choices, own_choices, session_choices};
use crate::state::{CLAUDE, MachineInfo, Machines, QWEN};

/// Whether gasho-daemon starts an orchestrator of `agent` on `machine`: none of Qwen Code, which work can still be given
/// to.
pub fn can_orchestrate(machine: &MachineInfo, agent: &str) -> bool {
    machine.can_launch_orchestration && agent != QWEN
}

/// A model the orchestrator can start with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    /// What is sent; none for the agent's default, of which nothing is.
    pub id: Option<String>,
    pub name: String,
}

/// What is picked of it in the launch form: off until it is switched on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picks {
    pub on: bool,
    /// The model picked, with the agent it is of: another agent starts with its default.
    model: Option<(String, String)>,
}

impl Picks {
    /// Picks a model of `agent`, or none for its default.
    pub fn pick_model(&mut self, agent: &str, model: Option<&str>) {
        self.model = model.map(|model| (agent.to_owned(), model.to_owned()));
    }

    /// The place among `choices`, the models of `agent`, of the one it starts with: the one picked while it is among
    /// them, else its default, the first.
    pub fn picked(&self, agent: &str, choices: &[ModelChoice]) -> usize {
        self.model
            .as_ref()
            .filter(|(of, _)| of == agent)
            .and_then(|(_, model)| choices.iter().position(|c| c.id.as_ref() == Some(model)))
            .unwrap_or(0)
    }

    /// What a launch of `agent` with `account` on `machine` asks for: nothing while it is off, or where gasho-daemon does
    /// not take it ([`can_orchestrate`]). `now` is as [`model_choices`] takes it.
    pub fn launch(
        &self,
        machines: &Machines,
        machine: &MachineInfo,
        agent: &str,
        account: Option<&str>,
        now: f64,
    ) -> Option<Orchestration> {
        (self.on && can_orchestrate(machine, agent)).then(|| {
            let choices = model_choices(machines, machine, agent, account, now);
            let at = self.picked(agent, &choices);
            Orchestration {
                model: choices.into_iter().nth(at).and_then(|choice| choice.id),
            }
        })
    }
}

/// The models a session of `agent` can start with on `machine`: its default first, named by the model it is where that
/// is known, then those the message box offers a session of it. Claude Code's are those of `account` (none: the
/// default one). Empty where there is none to pick: an API connection's, whose model is its own, an agent whose list
/// was not read, and one besides Claude Code whose model gasho-daemon does not take at the start
/// ([`MachineInfo::can_launch_agent_model`]). `now` (ms since the epoch) tells how old the names of `/model` are.
pub fn model_choices(
    machines: &Machines,
    machine: &MachineInfo,
    agent: &str,
    account: Option<&str>,
    now: f64,
) -> Vec<ModelChoice> {
    let server = machines.server.as_ref();
    let (listed, set) = if agent == CLAUDE {
        let set = server.and_then(|s| s.default_model.as_deref());
        (claude_models(machine, account, now), Some(set.unwrap_or("default")))
    } else {
        let set = server
            .and_then(|s| s.agent_defaults.as_ref()?.get(agent))
            .and_then(|default| default.model.as_deref());
        let own = (machine.agents.get(agent)).filter(|_| machine.can_launch_agent_model);
        (own.map(|info| own_choices(&info.models, None)).unwrap_or_default(), set)
    };
    // Claude Code's own default is marked on the model it stands for, or has a row that says itself which it is.
    let is_set = |c: &&Choice| Some(c.id.as_str()) == set || c.default && set == Some("default");
    let default = match listed.iter().find(is_set) {
        Some(c) if c.id == "default" => c.name.clone(),
        Some(c) => format!("既定（{}）", c.name),
        None => "既定".to_owned(),
    };
    let mut choices = vec![ModelChoice {
        id: None,
        name: default,
    }];
    choices.extend(
        listed
            .into_iter()
            .filter(|c| agent != CLAUDE || c.id != "default")
            .map(|c| ModelChoice {
                id: Some(c.id),
                name: c.name,
            }),
    );
    if choices.len() > 1 { choices } else { vec![] }
}

/// Claude Code's models for `account` (none: the default one), with the one its own default stands for marked, or that
/// default ("default") among them.
fn claude_models(machine: &MachineInfo, account: Option<&str>, now: f64) -> Vec<Choice> {
    let account = account.and_then(|id| {
        let accounts = &machine.agent_accounts(CLAUDE)?.accounts;
        accounts.iter().find(|a| a.id == id)
    });
    if account.is_some_and(|a| a.api.is_some()) {
        return vec![];
    }
    let catalog = match account {
        Some(account) => account.model_catalog.as_deref(),
        None => machine.model_catalog.as_deref(),
    };
    match catalog.filter(|c| !c.is_empty()) {
        Some(catalog) => {
            let Listed { mut top, more } = catalog_choices(catalog, None, None, true);
            top.extend(more);
            top
        }
        None => {
            let can_pick_fable = machine.claude_subscription_type.as_deref() != Some("pro");
            session_choices(
                &machine.models,
                machine.models_at,
                now,
                None,
                None,
                can_pick_fable,
                None,
            )
        }
    }
}
