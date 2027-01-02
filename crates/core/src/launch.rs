// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Starting a session: `session.launch`, and when Claude Code asks whether to trust the folder, the same launch again
//! with `trust` only once the person agrees.

use crate::i18n;
use crate::state::{
    AgentAccount, CLAUDE, ClientToHub, CommandResult, MachineAgents as _, MachineInfo, Machines, OTHER_AGENTS, QWEN,
    agent_login_command, agent_name,
};

pub fn offers_agent_choice(machine: &MachineInfo) -> bool {
    OTHER_AGENTS.iter().any(|&agent| machine.offers(agent))
}

pub fn agent_choices(machine: &MachineInfo) -> impl Iterator<Item = (&'static str, Option<String>)> + '_ {
    std::iter::once(CLAUDE)
        .chain(OTHER_AGENTS)
        .filter(|agent| machine.offers(agent))
        .map(|agent| {
            let problem = (!machine.usable(agent)).then(|| {
                let server = machine.name.as_str();
                let login_required = machine.agents[agent].status == "loginRequired";
                if login_required && agent == QWEN {
                    // Qwen Code is "logged in" once a model is written in its settings: it said it had none when a
                    // session started (gasho-web's `agentProblem`).
                    i18n::text_with("app-agent-needs-model", [("server", server.into())])
                } else if let Some(command) = agent_login_command(agent).filter(|_| login_required) {
                    i18n::text_with(
                        "app-agent-needs-login",
                        [("server", server.into()), ("command", command.into())],
                    )
                } else {
                    i18n::text_with(
                        "app-agent-not-checked",
                        [("server", server.into()), ("agent", agent_name(agent).into())],
                    )
                }
            });
            (agent, problem)
        })
}

/// What a 「＋」 that starts a session at once says it does, `what`: where another agent than Claude Code can be
/// picked, also the agent it starts and that a right-click picks another (gasho-web's `launchTitle`).
pub fn launch_title(machine: &MachineInfo, default: Option<&str>, what: &str) -> String {
    if !offers_agent_choice(machine) {
        return what.to_owned();
    }
    let agent = agent_name(launch_agent(machine, None, default));
    i18n::text_with("app-launch-tip", [("action", what.into()), ("agent", agent.into())])
}

/// The hub reports the shared default, but an agent other than Claude Code has to be requested by the client.
pub fn launch_agent<'a>(machine: &MachineInfo, picked: Option<&'a str>, default: Option<&'a str>) -> &'a str {
    picked
        .or(default)
        .filter(|&agent| (agent == CLAUDE || OTHER_AGENTS.contains(&agent)) && machine.usable(agent))
        .unwrap_or(CLAUDE)
}

/// The accounts a session of `agent` can be started with, the default first: none where the working server cannot pick
/// one, or has a single account to use that is not an API connection (gasho-web's `pickableAccounts`). An API
/// connection is never the default, so it is offered even alone.
pub fn account_choices<'a>(machine: &'a MachineInfo, agent: &str) -> Vec<&'a AgentAccount> {
    if !machine.can_pick(agent) {
        return vec![];
    }
    let mut accounts: Vec<_> = machine
        .agent_accounts(agent)
        .into_iter()
        .flat_map(|a| &a.accounts)
        .filter(|a| a.status == "available")
        .collect();
    if accounts.len() < 2 && !accounts.iter().any(|a| a.api.is_some()) {
        return vec![];
    }
    accounts.sort_by_key(|a| !a.is_default);
    accounts
}

/// What the menu of a 「＋」 that starts a session at once offers (gasho-web's `LaunchMenu`): each agent offered,
/// Claude Code first, with why it cannot start where it cannot, and the accounts besides its default to start it with.
/// None where only Claude Code with its default account can start: that 「＋」 has no menu.
pub fn launch_menu(machine: &MachineInfo) -> Vec<(&'static str, Option<String>, Vec<&AgentAccount>)> {
    let menu: Vec<_> = agent_choices(machine)
        .map(|(agent, problem)| {
            let accounts = if agent == CLAUDE || problem.is_none() {
                account_choices(machine, agent)
                    .into_iter()
                    .filter(|a| !a.is_default)
                    .collect()
            } else {
                vec![]
            };
            (agent, problem, accounts)
        })
        .collect();
    let choice = menu.len() > 1 || menu.iter().any(|(_, _, accounts)| !accounts.is_empty());
    if choice { menu } else { vec![] }
}

/// The account picked, while the working server still offers it for `agent`; `None` starts with the default.
pub fn launch_account(machine: &MachineInfo, agent: &str, picked: Option<&str>) -> Option<String> {
    let picked = picked?;
    account_choices(machine, agent)
        .iter()
        .any(|a| a.id == picked)
        .then(|| picked.to_owned())
}

/// The account the launch form sends (gasho-web's `account` and `accountField` of `views/launch.tsx`): of those offered,
/// the one picked while it still is, else the default, else the first; none when that is the default.
pub fn form_account(machine: &MachineInfo, agent: &str, picked: Option<&str>) -> Option<String> {
    let choices = account_choices(machine, agent);
    // The default, where it is offered, is the first.
    let account = picked
        .and_then(|id| choices.iter().find(|a| a.id == id))
        .or(choices.first())?;
    (!account.is_default).then(|| account.id.clone())
}

/// What to start on the machine, with the name, agent and account when given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub machine: String,
    pub cwd: String,
    pub name: Option<String>,
    pub agent: Option<String>,
    pub account: Option<String>,
    /// Starts it as an orchestrator; an ordinary session when absent.
    pub orchestration: Option<Orchestration>,
}

/// A session started to hand work to sessions of other agents and models (the trial feature orchestration,
/// 4rtofl/Gasho.Epic#1735): only Gasho Canary asks for one ([`crate::trial`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Orchestration {
    /// The model it starts with, by the id its agent's list gives it; the agent's default when absent.
    pub model: Option<String>,
}

impl Launch {
    /// A session in `cwd` on `machine`, of the default agent and account, unnamed.
    pub fn at(machine: impl Into<String>, cwd: impl Into<String>) -> Self {
        Self {
            machine: machine.into(),
            cwd: cwd.into(),
            name: None,
            agent: None,
            account: None,
            orchestration: None,
        }
    }

    /// The launch, `trust` only when the person agreed to trust the folder, on its working server of `machines` (whether
    /// it asks for tables, cards and the browser's tools: [`crate::trial::asks_for_tables`],
    /// [`crate::trial::asks_for_g2rusl`], [`crate::trial::asks_for_browser`]), which is told whether 合掌モード is on, as
    /// `gassho_mode` says, where it takes that ([`crate::trial::gassho_mode`]).
    pub fn message(&self, request_id: &str, trust: bool, machines: &Machines, gassho_mode: bool) -> ClientToHub {
        let machine = machines.list.iter().find(|m| m.id == self.machine);
        ClientToHub::SessionLaunch {
            request_id: request_id.into(),
            machine: self.machine.clone(),
            cwd: self.cwd.clone(),
            name: self.name.clone(),
            agent: self.agent.clone().filter(|agent| agent != CLAUDE),
            trust: trust.then_some(true),
            model: self.orchestration.as_ref().and_then(|o| o.model.clone()),
            effort: None,
            profile: None,
            account: self.account.clone(),
            tables: crate::trial::asks_for_tables(machine),
            browser: crate::trial::asks_for_browser(machine),
            g2rusl: crate::trial::asks_for_g2rusl(machine),
            orchestration: self.orchestration.is_some(),
            gassho_mode: crate::trial::gassho_mode(machine, self.agent.as_deref().unwrap_or(CLAUDE), gassho_mode),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum LaunchFlow {
    #[default]
    Idle,
    /// Sent, waiting for its `command.result`.
    Sending {
        launch: Launch,
        request_id: String,
        trusted: bool,
    },
    /// Claude Code asked whether to trust the folder: waiting for the person.
    NeedsTrust { launch: Launch, warnings: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchOutcome {
    /// Started; the new session, when the result names it.
    Started {
        machine: String,
        session_id: Option<String>,
    },
    NeedsTrust,
    Failed(String),
}

impl LaunchFlow {
    pub fn is_sending(&self) -> bool {
        matches!(self, Self::Sending { .. })
    }

    /// The launch was sent with `request_id`.
    pub fn sent(&mut self, launch: Launch, request_id: String, trusted: bool) {
        *self = Self::Sending {
            launch,
            request_id,
            trusted,
        };
    }

    /// The launch to send again with `trust`, while the person is asked to trust its folder.
    pub fn to_trust(&self) -> Option<&Launch> {
        match self {
            Self::NeedsTrust { launch, .. } => Some(launch),
            _ => None,
        }
    }

    /// The person declined to trust the folder: nothing is sent again.
    pub fn cancel(&mut self) {
        if let Self::NeedsTrust { .. } = self {
            *self = Self::Idle;
        }
    }

    /// Takes the result of the launch sent with `request_id`; `None` for another request's.
    pub fn result(&mut self, request_id: &str, result: &CommandResult) -> Option<LaunchOutcome> {
        let Self::Sending {
            launch,
            request_id: sent,
            trusted,
        } = self
        else {
            return None;
        };
        if sent != request_id {
            return None;
        }
        // An answer with trust that still asks has nothing more to agree to.
        if result.needs_trust && !*trusted {
            *self = Self::NeedsTrust {
                launch: launch.clone(),
                warnings: result.trust_warnings.clone(),
            };
            return Some(LaunchOutcome::NeedsTrust);
        }
        let outcome = if result.ok {
            LaunchOutcome::Started {
                machine: launch.machine.clone(),
                session_id: result.session_id.clone(),
            }
        } else {
            LaunchOutcome::Failed(
                result
                    .error
                    .clone()
                    .unwrap_or_else(|| i18n::text("app-not-launched").into()),
            )
        };
        *self = Self::Idle;
        Some(outcome)
    }

    /// Forgets the launch the lost connection will not answer: `true` when there was one.
    pub fn connection_lost(&mut self) -> bool {
        let sending = self.is_sending();
        if sending {
            *self = Self::Idle;
        }
        sending
    }
}
