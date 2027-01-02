// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is set of orchestration (4rtofl/Gasho.Epic#1736), the same for every client: who orchestrates, who takes each
//! role at which effort level, and what each model is good at. Its types are gasho-gpui-protocol's; here are the models
//! it can be set to, and why one cannot be used.

use std::collections::HashSet;

pub use gasho_gpui_protocol::orchestration::settings::*;

use crate::i18n;
use crate::model::{MODELS, arrange, numbers};
use crate::plugin::compare_versions;
use crate::state::{ANTIGRAVITY, CLAUDE, CODEX, MachineAgents as _, MachineInfo, OTHER_AGENTS, agent_name};

/// The effort levels a role or a candidate can be kept to, lowest first.
pub const LEVELS: [&str; 6] = ["none", "low", "medium", "high", "xhigh", "max"];

/// What gasho-hub takes at most (4rtofl/Gasho.Hub#416), its lengths in UTF-16 units: past one of them it refuses the
/// whole.
pub const MAX_ROLES: usize = 30;
pub const MAX_ROLE_NAME: usize = 60;
pub const MAX_CANDIDATES: usize = 30;
pub const MAX_TAGS: usize = 10;
pub const MAX_TAG: usize = 30;
pub const MAX_NOTE: usize = 300;

/// The tags typed in a field, with 、 or a comma between them, the Arabic one too: each once.
pub fn split_tags(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.split(crate::not_shown!(['、', ',', '，', '،']))
        .map(str::trim)
        .filter(|tag| !tag.is_empty() && seen.insert(*tag))
        .map(str::to_owned)
        .collect()
}

/// The working servers whose gasho-daemon can give work by what is set.
fn orchestrating(machines: &[MachineInfo]) -> impl DoubleEndedIterator<Item = &MachineInfo> {
    machines.iter().filter(|m| m.orchestration_defaults.is_some())
}

/// What is built in, by the newest gasho-daemon that says it; none where none does.
pub fn defaults(machines: &[MachineInfo]) -> Option<&Defaults> {
    fn version(machine: &MachineInfo) -> &str {
        machine.daemon_version.as_deref().unwrap_or_default()
    }
    // Of the same version, the first listed: `max_by` gives the last.
    orchestrating(machines)
        .rev()
        .max_by(|a, b| compare_versions(version(a), version(b)))?
        .orchestration_defaults
        .as_ref()
}

/// A model work can be given to: one a working server lists, or one built in, of an agent whose list was not read yet.
#[derive(Debug, Clone, PartialEq)]
pub struct Known {
    pub of: ModelRef,
    pub name: String,
    /// Its effort levels, lowest first (empty: it takes none); none where they were not read.
    pub efforts: Option<Vec<String>>,
}

/// How `agent` is on `machine` ([`AgentInfo::status`]); none where it is not there.
///
/// [`AgentInfo::status`]: crate::state::AgentInfo::status
fn status<'a>(machine: &'a MachineInfo, agent: &str) -> Option<&'a str> {
    let info = machine.agents.get(agent);
    if agent == CLAUDE {
        return Some(info.map_or("available", |info| info.status.as_str()));
    }
    info.filter(|_| machine.offers(agent)).map(|info| info.status.as_str())
}

/// The models `agent`, logged in on `machine`, lists there with its default account: empty while its list is not read.
fn listed(machine: &MachineInfo, agent: &str) -> Vec<Known> {
    let known = |id: &str, name: &str, efforts: Option<Vec<String>>| Known {
        of: ModelRef {
            agent: agent.to_owned(),
            account: None,
            model: id.to_owned(),
        },
        name: if name.is_empty() { id } else { name }.to_owned(),
        efforts,
    };
    let mut listed: Vec<Known> = if agent != CLAUDE {
        let models = machine.agents.get(agent).into_iter().flat_map(|info| &info.models);
        models.map(|m| known(&m.id, &m.name, Some(m.efforts.clone()))).collect()
    } else if let Some(catalog) = machine.model_catalog.as_deref().filter(|c| !c.is_empty()) {
        (catalog.iter())
            .map(|m| {
                known(
                    &m.value,
                    &m.display_name,
                    Some(m.effort_levels.clone().unwrap_or_default()),
                )
            })
            .collect()
    } else {
        let pro = machine.claude_subscription_type.as_deref() == Some("pro");
        (machine.models.iter())
            .filter(|m| !(pro && m.id == "fable"))
            .map(|m| known(&m.id, &m.name, None))
            .collect()
    };
    // It stands for another of them.
    listed.retain(|m| agent != CLAUDE || m.of.model != "default");
    listed
}

/// The models of `agent` where it is logged in: those listed, then those built in where its list was not read yet.
fn of_agent(machines: &[MachineInfo], agent: &str) -> Vec<Known> {
    let mut read = Vec::new();
    let mut unread = Vec::new();
    for machine in orchestrating(machines).filter(|m| status(m, agent) == Some("available")) {
        let listed = listed(machine, agent);
        if listed.is_empty() {
            let built_in = machine.orchestration_defaults.iter().flat_map(|d| &d.models);
            unread.extend(built_in.map(|p| &p.of).filter(|of| of.agent == agent).map(|of| Known {
                of: of.clone(),
                name: name(&[], of),
                efforts: None,
            }));
        }
        read.extend(listed);
    }
    read.extend(unread);
    read
}

/// The models work can be given to, each once, by agent: Claude Code's with those of its API connections after them.
pub fn known(machines: &[MachineInfo]) -> Vec<Known> {
    let api = orchestrating(machines)
        .filter_map(|machine| machine.agent_accounts(CLAUDE))
        .flat_map(|accounts| &accounts.accounts)
        .filter_map(|account| {
            let api = account.api.as_ref()?;
            Some(Known {
                of: ModelRef {
                    agent: CLAUDE.to_owned(),
                    account: Some(account.id.clone()),
                    model: api.model.clone(),
                },
                name: api.name.clone(),
                efforts: Some(vec![]),
            })
        });
    let mut seen = HashSet::new();
    (of_agent(machines, CLAUDE).into_iter())
        .chain(api)
        .chain(OTHER_AGENTS.into_iter().flat_map(|agent| of_agent(machines, agent)))
        .filter(|known| seen.insert(known.of.clone()))
        .collect()
}

/// The family of a model of Codex or Antigravity by its id, and its version: "gpt-astra" and [6, 2] of
/// "gpt-6.2-astra".
fn family_and_version(id: &str) -> (Vec<&str>, Option<Vec<u64>>) {
    let mut words: Vec<&str> = id.split('-').collect();
    let at = words.iter().position(|word| numbers(word).is_some());
    let version = at.and_then(|at| numbers(words.remove(at)));
    (words, version)
}

/// Whether `of` is among the other models of Codex or Antigravity, which has it in `listed`: a newer one of its family
/// is there too, or it is one of Antigravity's orchestrators or of Claude's models.
fn is_other(of: &ModelRef, listed: &[Known]) -> bool {
    let (family, version) = family_and_version(&of.model);
    let newer = |known: &Known| {
        let (its_family, its_version) = family_and_version(&known.of.model);
        its_family == family && its_version > version
    };
    let apart = of.model.contains("orchestrator") || of.model.starts_with("claude-");
    (of.agent == ANTIGRAVITY && apart) || (version.is_some() && listed.iter().any(newer))
}

/// The models in 「その他のモデル」 on every working server that lists them: Claude Code's as [`arrange`] has them, and
/// those of Codex and Antigravity that are so by their ids.
pub fn others(machines: &[MachineInfo]) -> HashSet<ModelRef> {
    let (mut main, mut others) = (HashSet::new(), HashSet::new());
    for machine in orchestrating(machines) {
        let (_, more) = arrange(machine.model_catalog.as_deref().unwrap_or_default());
        for agent in [CLAUDE, CODEX, ANTIGRAVITY] {
            if status(machine, agent) != Some("available") {
                continue;
            }
            let listed = listed(machine, agent);
            for Known { of, .. } in &listed {
                let other = if agent == CLAUDE {
                    more.iter().any(|m| m.value == of.model)
                } else {
                    is_other(of, &listed)
                };
                let among = if other { &mut others } else { &mut main };
                among.insert(of.clone());
            }
        }
    }
    others.retain(|of| !main.contains(of));
    others
}

/// What `of` is called: as it is listed, else Claude Code's name of its alias, else its id.
pub fn name(known: &[Known], of: &ModelRef) -> String {
    let alias = || (MODELS.into_iter()).find(|m| of.agent == CLAUDE && m.id == of.model);
    (known.iter().find(|k| k.of == *of).map(|k| k.name.clone()))
        .or_else(|| alias().map(|m| m.name().into_owned()))
        .unwrap_or_else(|| of.model.clone())
}

/// Whether work can be given to a model, the nearest to it last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    /// Its agent is on no working server.
    NotInstalled,
    LoggedOut,
    /// How its agent is could not be told.
    Untold,
    /// The API connection that runs it is on none.
    NoAccount,
    /// Its agent does not list it.
    NotListed,
    /// Its agent is logged in, and its list was not read yet: gasho-daemon reads it as work is first given.
    Unread,
    Usable,
}

impl Standing {
    /// Why `of` cannot be used; none where it can, or where that is not known yet.
    pub fn why(self, of: &ModelRef) -> Option<String> {
        let agent = [("agent", agent_name(&of.agent).into())];
        Some(match self {
            Self::NotInstalled => i18n::text_with("orchestration-not-installed", agent),
            Self::LoggedOut => i18n::text_with("orchestration-logged-out", agent),
            Self::Untold => i18n::text_with("orchestration-untold", agent),
            Self::NoAccount => i18n::text("orchestration-no-account").into(),
            Self::NotListed => i18n::text("settings-model-not-anywhere").into(),
            Self::Unread | Self::Usable => return None,
        })
    }
}

/// Whether work can be given to `of` on some working server.
pub fn standing(machines: &[MachineInfo], of: &ModelRef) -> Standing {
    let on = |machine: &MachineInfo| {
        if let Some(id) = &of.account {
            let mut accounts = (machine.agent_accounts(&of.agent).into_iter()).flat_map(|a| &a.accounts);
            return match accounts.find(|a| a.id == *id) {
                None => Standing::NoAccount,
                Some(account) if account.api.as_ref().is_none_or(|api| api.model == of.model) => Standing::Usable,
                Some(_) => Standing::NotListed,
            };
        }
        match status(machine, &of.agent) {
            None => Standing::NotInstalled,
            Some("available") => {
                let listed = listed(machine, &of.agent);
                if listed.is_empty() {
                    Standing::Unread
                } else if listed.iter().any(|k| k.of == *of) {
                    Standing::Usable
                } else {
                    Standing::NotListed
                }
            }
            Some("loginRequired") => Standing::LoggedOut,
            Some(_) => Standing::Untold,
        }
    };
    (orchestrating(machines).map(on).max()).unwrap_or(Standing::NotInstalled)
}
