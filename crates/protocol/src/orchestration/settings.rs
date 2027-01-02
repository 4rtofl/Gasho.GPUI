// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is set of orchestration (4rtofl/Gasho.Epic#1736), the same for every client: who orchestrates, who takes each
//! role at which effort level, and what each model is good at. gasho-hub keeps only what differs ([`Settings`]) from
//! what gasho-daemon has built in ([`Defaults`]); here the one is laid over the other as gasho-daemon lays it.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The effort level left to the orchestrator ([`Recommended`]): that of a role with none set.
pub const RECOMMENDED: &str = "recommended";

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

/// The shares of a usage limit, in percent, at which work goes to another model before the limit stops it
/// (4rtofl/Gasho.Epic#1737): only what is changed of [`DefaultLimits`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commander: Option<u32>,
}

/// The shares gasho-daemon has built in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct DefaultLimits {
    pub worker: u32,
    pub commander: u32,
}

/// Whose work a share is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitOf {
    /// The work given out, which goes to the next model of its role by itself.
    Worker,
    /// The orchestrator, whose person is asked first.
    Commander,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Limits>,
    /// What a newer gasho-hub keeps beside them: sent back as it came, since the whole is replaced.
    #[serde(flatten)]
    rest: Map<String, Value>,
}

/// What gasho-daemon has built in (`orchestrationDefaults`): the effort level of each role is [`RECOMMENDED`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Defaults {
    /// Absent from a gasho-daemon that has none, and where gasho-hub does not keep it.
    pub commander: Option<Commander>,
    #[serde(default)]
    pub models: Vec<Profile>,
    #[serde(default)]
    pub roles: Vec<DefaultRole>,
    /// Absent from a gasho-daemon that waits until a limit is reached, and where gasho-hub does not keep them.
    pub limits: Option<DefaultLimits>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DefaultRole {
    pub name: String,
    pub recommended: Option<Recommended>,
    pub candidates: Vec<Candidate>,
}

impl DefaultRole {
    /// Who takes it while it is worked on at `effort`: one that is set is that of them all.
    fn candidates_at(&self, effort: &str) -> Vec<Candidate> {
        let mut candidates = self.candidates.clone();
        if effort != RECOMMENDED {
            for candidate in &mut candidates {
                candidate.effort = None;
            }
        }
        candidates
    }
}

/// The effort level the work of a role starts at where the orchestrator asks for none.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Recommended {
    pub effort: String,
    /// The one the orchestrator is told to ask for as the work is hard.
    pub hard: Option<String>,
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
    /// What [`RECOMMENDED`] is of it; none where it is all left to the orchestrator.
    pub recommended: Option<Recommended>,
    pub candidates: Vec<Candidate>,
}

impl Settings {
    /// Whether nothing is set: all is as it is built in.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Sets who orchestrates; none for the one built in.
    pub fn set_commander(&mut self, defaults: &Defaults, commander: Option<Commander>) {
        self.commander = commander.filter(|set| defaults.commander.as_ref() != Some(set));
    }

    /// The roles: those built in, then one's own.
    pub fn roles_over(&self, defaults: &Defaults) -> Vec<Role> {
        let effort = |set: Option<&RoleSettings>| {
            set.and_then(|set| set.effort.clone())
                .unwrap_or_else(|| RECOMMENDED.to_owned())
        };
        let built_in = defaults.roles.iter().map(|role| {
            let set = self.roles.iter().find(|set| set.name == role.name);
            let effort = effort(set);
            Role {
                name: role.name.clone(),
                built_in: true,
                changed: set.is_some(),
                recommended: role.recommended.clone(),
                candidates: set
                    .and_then(|set| set.candidates.clone())
                    .unwrap_or_else(|| role.candidates_at(&effort)),
                effort,
            }
        });
        let own = self.roles.iter().filter_map(|set| {
            let built_in = defaults.roles.iter().any(|role| role.name == set.name);
            Some(Role {
                name: set.name.clone(),
                built_in: false,
                changed: true,
                effort: effort(Some(set)),
                recommended: None,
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
        let built_in = defaults.roles.iter().find(|built_in| built_in.name == role);
        self.change_role(role, |set| {
            let effort = set.effort.as_deref().unwrap_or(RECOMMENDED);
            let as_built_in = built_in.is_some_and(|built_in| built_in.candidates_at(effort) == candidates);
            set.candidates = (!as_built_in).then_some(candidates);
        });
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

    /// The share of a limit the work of `of` goes to another model at.
    pub fn limit(&self, defaults: &DefaultLimits, of: LimitOf) -> u32 {
        let set = self.limits.as_ref();
        match of {
            LimitOf::Worker => set.and_then(|set| set.worker).unwrap_or(defaults.worker),
            LimitOf::Commander => set.and_then(|set| set.commander).unwrap_or(defaults.commander),
        }
    }

    /// Sets that share, in percent.
    pub fn set_limit(&mut self, defaults: &DefaultLimits, of: LimitOf, percent: u32) {
        let limits = self.limits.get_or_insert_default();
        let (set, built_in) = match of {
            LimitOf::Worker => (&mut limits.worker, defaults.worker),
            LimitOf::Commander => (&mut limits.commander, defaults.commander),
        };
        *set = (percent != built_in).then_some(percent);
        if *limits == Limits::default() {
            self.limits = None;
        }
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
