// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is set of orchestration (4rtofl/Gasho.Epic#1736), the same for every client: who orchestrates, who takes each
//! role at which effort level, and what each model is good at. gasho-hub keeps only what differs ([`Settings`]) from
//! what gasho-daemon has built in ([`Defaults`]); here the one is laid over the other as gasho-daemon lays it.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::model::MODELS;
use crate::plugin::compare_versions;
use crate::state::{CLAUDE, MachineInfo, OTHER_AGENTS, agent_name};

/// The effort level the orchestrator picks by the weight of the work: that of a role with none set.
pub const RECOMMENDED: &str = "recommended";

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

/// A model of an agent. `account` is the API connection that runs it: none for the agent's default account.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ModelRef {
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    pub model: String,
}

impl ModelRef {
    /// What tells it from every other.
    pub fn key(&self) -> String {
        format!(
            "{}/{}/{}",
            self.agent,
            self.account.as_deref().unwrap_or_default(),
            self.model
        )
    }
}

/// The orchestrator the launch form starts with. No `model`: its agent's default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commander {
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// What a model is good at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    #[serde(flatten)]
    pub of: ModelRef,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// A model that takes a role. No `effort`: the role's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    #[serde(flatten)]
    pub of: ModelRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
}

/// What is set of a role: of one built in only what is changed, and of one's own its candidates at least.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleSettings {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidates: Option<Vec<Candidate>>,
}

/// `ServerInfo.orchestration`, and what `orchestration.set` replaces it with: what differs from what is built in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commander: Option<Commander>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<Profile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<RoleSettings>,
    /// What a newer gasho-hub keeps beside them: sent back as it came, since the whole is replaced.
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// What gasho-daemon has built in (`orchestrationDefaults`): each role is for [`RECOMMENDED`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Defaults {
    #[serde(default)]
    pub models: Vec<Profile>,
    #[serde(default)]
    pub roles: Vec<DefaultRole>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DefaultRole {
    pub name: String,
    pub candidates: Vec<Candidate>,
}

/// A role as gasho-daemon uses it: the first of `candidates` that can be used takes its work.
#[derive(Debug, Clone, PartialEq)]
pub struct Role {
    pub name: String,
    /// One gasho-daemon has, which can be changed and not removed.
    pub built_in: bool,
    /// Something is set of it.
    pub changed: bool,
    /// [`RECOMMENDED`] or one of [`LEVELS`].
    pub effort: String,
    pub candidates: Vec<Candidate>,
}

impl Settings {
    /// Whether nothing is set: all is as it is built in.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The roles: those built in, then one's own.
    pub fn roles_over(&self, defaults: &Defaults) -> Vec<Role> {
        let effort = |set: Option<&RoleSettings>| {
            set.and_then(|set| set.effort.clone())
                .unwrap_or_else(|| RECOMMENDED.to_owned())
        };
        let built_in = defaults.roles.iter().map(|role| {
            let set = self.roles.iter().find(|set| set.name == role.name);
            Role {
                name: role.name.clone(),
                built_in: true,
                changed: set.is_some(),
                effort: effort(set),
                candidates: set
                    .and_then(|set| set.candidates.clone())
                    .unwrap_or_else(|| role.candidates.clone()),
            }
        });
        let own = self.roles.iter().filter_map(|set| {
            let built_in = defaults.roles.iter().any(|role| role.name == set.name);
            Some(Role {
                name: set.name.clone(),
                built_in: false,
                changed: true,
                effort: effort(Some(set)),
                candidates: set.candidates.clone().filter(|_| !built_in)?,
            })
        });
        built_in.chain(own).collect()
    }

    /// Sets the effort level of `role`: [`RECOMMENDED`] or one of [`LEVELS`].
    pub fn set_effort(&mut self, role: &str, effort: &str) {
        let effort = (effort != RECOMMENDED).then(|| effort.to_owned());
        self.change_role(role, |set| set.effort = effort);
    }

    /// Sets who takes `role`, the best first.
    pub fn set_candidates(&mut self, defaults: &Defaults, role: &str, candidates: Vec<Candidate>) {
        let built_in = (defaults.roles.iter()).any(|r| r.name == role && r.candidates == candidates);
        self.change_role(role, |set| set.candidates = (!built_in).then_some(candidates));
    }

    fn change_role(&mut self, name: &str, change: impl FnOnce(&mut RoleSettings)) {
        let at = self.roles.iter().position(|set| set.name == name).unwrap_or_else(|| {
            self.roles.push(RoleSettings {
                name: name.to_owned(),
                effort: None,
                candidates: None,
            });
            self.roles.len() - 1
        });
        let set = &mut self.roles[at];
        change(set);
        if set.effort.is_none() && set.candidates.is_none() {
            self.roles.remove(at);
        }
    }

    /// Adds a role of one's own, which `first` takes.
    pub fn add_role(&mut self, name: &str, first: ModelRef) {
        self.roles.push(RoleSettings {
            name: name.to_owned(),
            effort: None,
            candidates: Some(vec![Candidate {
                of: first,
                effort: None,
            }]),
        });
    }

    /// Puts a role built in back as it is, or removes one of one's own.
    pub fn forget_role(&mut self, name: &str) {
        self.roles.retain(|set| set.name != name);
    }

    /// What `of` is good at, where it is set or built in.
    pub fn profile<'a>(&'a self, defaults: &'a Defaults, of: &ModelRef) -> Option<&'a Profile> {
        self.models.iter().chain(&defaults.models).find(|p| p.of == *of)
    }

    /// Sets what `of` is good at.
    pub fn set_profile(&mut self, defaults: &Defaults, of: &ModelRef, tags: Vec<String>, note: String) {
        let profile = Profile {
            of: of.clone(),
            tags,
            note,
        };
        let as_built_in = match defaults.models.iter().find(|p| p.of == *of) {
            Some(built_in) => *built_in == profile,
            None => profile.tags.is_empty() && profile.note.is_empty(),
        };
        if as_built_in {
            self.forget_profile(of);
        } else if let Some(set) = self.models.iter_mut().find(|p| p.of == *of) {
            *set = profile;
        } else {
            self.models.push(profile);
        }
    }

    /// Puts what `of` is good at back as it is built in.
    pub fn forget_profile(&mut self, of: &ModelRef) {
        self.models.retain(|p| p.of != *of);
    }
}

/// The tags typed in a field, with 、 or a comma between them: each once.
pub fn split_tags(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    text.split(['、', ',', '，'])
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

/// A model that some working server can give work to now.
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

/// The models `agent` lists on `machine` with its default account, there and logged in.
fn listed(machine: &MachineInfo, agent: &str) -> Vec<Known> {
    if status(machine, agent) != Some("available") {
        return vec![];
    }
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

/// The models work can be given to, each once, by agent: Claude Code's with those of its API connections after them.
pub fn known(machines: &[MachineInfo]) -> Vec<Known> {
    let api = |machine: &MachineInfo| -> Vec<Known> {
        let accounts = machine.agent_accounts(CLAUDE).into_iter().flat_map(|a| &a.accounts);
        accounts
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
            })
            .collect()
    };
    let mut seen = HashSet::new();
    (orchestrating(machines).flat_map(|m| listed(m, CLAUDE)))
        .chain(orchestrating(machines).flat_map(api))
        .chain(
            OTHER_AGENTS
                .into_iter()
                .flat_map(|agent| orchestrating(machines).flat_map(move |m| listed(m, agent))),
        )
        .filter(|known| seen.insert(known.of.clone()))
        .collect()
}

/// What `of` is called: as it is listed, else Claude Code's name of its alias, else its id.
pub fn name(known: &[Known], of: &ModelRef) -> String {
    let alias = || (MODELS.into_iter()).find(|&(id, ..)| of.agent == CLAUDE && id == of.model);
    (known.iter().find(|k| k.of == *of).map(|k| k.name.clone()))
        .or_else(|| alias().map(|(_, name, _)| name.to_owned()))
        .unwrap_or_else(|| of.model.clone())
}

/// Why no working server can give work to a model, the nearest to its use last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unusable {
    /// Its agent is on none.
    NotInstalled,
    LoggedOut,
    /// How its agent is could not be told.
    Untold,
    /// The API connection that runs it is on none.
    NoAccount,
    /// Its agent does not list it.
    NotListed,
}

impl Unusable {
    /// What is said of `of`.
    pub fn why(self, of: &ModelRef) -> String {
        let agent = agent_name(&of.agent);
        match self {
            Self::NotInstalled => format!("{agent} が、どの working server にもありません"),
            Self::LoggedOut => format!("{agent} にログインしていません"),
            Self::Untold => format!("{agent} の状態を確かめられませんでした"),
            Self::NoAccount => "この API 接続が、どの working server にもありません".to_owned(),
            Self::NotListed => format!("どの working server の {agent} の一覧にもありません"),
        }
    }
}

/// Why no working server can give work to `of`: none where one can, or where its agent's models are not read yet, which
/// gasho-daemon asks for as the work is given.
pub fn unusable(machines: &[MachineInfo], of: &ModelRef) -> Option<Unusable> {
    let on = |machine: &MachineInfo| {
        if let Some(id) = &of.account {
            let mut accounts = (machine.agent_accounts(&of.agent).into_iter()).flat_map(|a| &a.accounts);
            return match accounts.find(|a| a.id == *id) {
                None => Some(Unusable::NoAccount),
                Some(account) => {
                    let runs = account.api.as_ref().is_none_or(|api| api.model == of.model);
                    (!runs).then_some(Unusable::NotListed)
                }
            };
        }
        match status(machine, &of.agent) {
            None => Some(Unusable::NotInstalled),
            Some("available") => {
                let listed = listed(machine, &of.agent);
                (!listed.is_empty() && listed.iter().all(|k| k.of != *of)).then_some(Unusable::NotListed)
            }
            Some("loginRequired") => Some(Unusable::LoggedOut),
            Some(_) => Some(Unusable::Untold),
        }
    };
    let everywhere: Option<Vec<Unusable>> = orchestrating(machines).map(on).collect();
    everywhere?.into_iter().max()
}
