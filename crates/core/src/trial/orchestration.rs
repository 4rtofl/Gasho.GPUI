// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! orchestration (4rtofl/Gasho.Epic#1735), Gasho Canary's: what is picked in the launch form to start a session as an
//! orchestrator, which hands work to sessions of other agents and models, where gasho-daemon takes it
//! ([`MachineInfo::can_launch_orchestration`]).

use crate::i18n;
use crate::launch::{Orchestration, launch_account};
use crate::model::{Choice, Listed, MODELS, catalog_choices, own_choices, session_choices};
use crate::state::{CLAUDE, CatalogModel, MachineAgents as _, MachineInfo, Machines, OTHER_AGENTS, QWEN};

pub mod handoff;
pub mod settings;
pub mod subtasks;
pub mod trust;

/// Whether an orchestrator can be of `agent`: not of Qwen Code, which work can still be given to.
pub fn orchestrates(agent: &str) -> bool {
    agent != QWEN
}

/// Whether gasho-daemon starts an orchestrator of `agent` on `machine`.
pub fn can_orchestrate(machine: &MachineInfo, agent: &str) -> bool {
    machine.can_launch_orchestration && orchestrates(agent)
}

/// A model the orchestrator can start with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelChoice {
    /// What is sent; none for the agent's default, of which nothing is.
    pub id: Option<String>,
    pub name: String,
}

/// The agent and the account a launch form has picked: none for the default.
pub type Form = (Option<&'static str>, Option<String>);

/// The orchestrator set for every client ([`settings::Commander`]), else the one built in, as the form picks it on
/// `machine`, and its model (none: the default). None while there is neither, and where it cannot start there.
pub fn commander(machines: &Machines, machine: &MachineInfo) -> Option<(Form, Option<String>)> {
    let set = machines.server.as_ref()?.orchestration.as_ref()?.commander.as_ref();
    let set = set.or_else(|| settings::defaults(&machines.list)?.commander.as_ref())?;
    let agent = std::iter::once(CLAUDE)
        .chain(OTHER_AGENTS)
        .find(|&agent| agent == set.agent && orchestrates(agent) && machine.usable(agent))?;
    let account = match set.account.as_deref() {
        Some(id) => Some(launch_account(machine, agent, Some(id))?),
        None => None,
    };
    Some(((Some(agent), account), set.model.clone()))
}

/// What is picked of it in the launch form: off until it is switched on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picks {
    pub on: bool,
    /// The model picked, with the agent it is of: another agent starts with its default.
    model: Option<(String, String)>,
    /// The orchestrator set, which took the place of what the form had picked.
    set: Option<Set>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Set {
    form: Form,
    model: Option<String>,
    /// What the form had picked.
    before: Form,
}

impl Picks {
    /// Switches it on or off in a form that has `form` picked, and gives what the form is to pick then: on, the
    /// orchestrator set (`commander`, as [`commander()`] gives it) where there is one; off again, what it had, unless
    /// another was picked meanwhile.
    pub fn switch(&mut self, form: Form, commander: Option<(Form, Option<String>)>) -> Form {
        self.on = !self.on;
        if !self.on {
            return match self.set.take() {
                Some(set) if set.form == form => set.before,
                _ => form,
            };
        }
        let Some((set, model)) = commander else {
            return form;
        };
        if let Some(agent) = set.0 {
            self.pick_model(agent, model.as_deref());
        }
        self.set = Some(Set {
            form: set.clone(),
            model,
            before: form,
        });
        set
    }

    /// The models the form offers for `agent` ([`model_choices`]). Where its list was not read yet, the model of the
    /// orchestrator set is still offered: gasho-daemon looks it up as it starts, and says so where there is none such.
    pub fn choices(
        &self,
        machines: &Machines,
        machine: &MachineInfo,
        agent: &str,
        account: Option<&str>,
        now: f64,
    ) -> Vec<ModelChoice> {
        let mut choices = model_choices(machines, machine, agent, account, now);
        let set = self.set.as_ref().filter(|set| set.form.0 == Some(agent));
        let Some(model) = set.and_then(|set| set.model.as_ref()) else {
            return choices;
        };
        let unread = if agent == CLAUDE {
            // Its aliases are known without the list.
            claude_catalog(machine, account).is_some_and(<[_]>::is_empty) && MODELS.iter().all(|m| m.id != model)
        } else {
            let own = machine.agents.get(agent);
            machine.can_launch_agent_model && own.is_some_and(|info| info.models.is_empty())
        };
        if unread {
            if choices.is_empty() {
                choices.push(ModelChoice {
                    id: None,
                    name: i18n::text("common-default").into(),
                });
            }
            choices.push(ModelChoice {
                id: Some(model.clone()),
                name: model.clone(),
            });
        }
        choices
    }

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
            let choices = self.choices(machines, machine, agent, account, now);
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
        Some(c) => i18n::text_with("composer-model-default-on", [("model", c.name.as_str().into())]),
        None => i18n::text("common-default").into(),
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

/// Claude Code's list for `account` (none: the default one): empty while it is not read. None for an API connection,
/// which runs its own model alone.
fn claude_catalog<'a>(machine: &'a MachineInfo, account: Option<&str>) -> Option<&'a [CatalogModel]> {
    let account = account.and_then(|id| {
        let accounts = &machine.agent_accounts(CLAUDE)?.accounts;
        accounts.iter().find(|a| a.id == id)
    });
    if account.is_some_and(|a| a.api.is_some()) {
        return None;
    }
    let catalog = match account {
        Some(account) => account.model_catalog.as_deref(),
        None => machine.model_catalog.as_deref(),
    };
    Some(catalog.unwrap_or_default())
}

/// Claude Code's models for `account` (none: the default one), with the one its own default stands for marked, or that
/// default ("default") among them.
fn claude_models(machine: &MachineInfo, account: Option<&str>, now: f64) -> Vec<Choice> {
    match claude_catalog(machine, account) {
        None => vec![],
        Some(catalog) if !catalog.is_empty() => {
            let Listed { mut top, more } = catalog_choices(catalog, None, None, true);
            top.extend(more);
            top
        }
        Some(_) => {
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
