// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which of the /model picker's models a session uses, as gasho-web's `views/session.tsx` (`currentModel`) tells, and
//! what a message box offers to switch it to (`lib/session-models.ts`, `lib/agents.ts`).

use crate::state::{ANTIGRAVITY, AgentModel, ModelOption, QWEN, SessionInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Current {
    /// One of the picker's models, by its id.
    Model(String),
    /// A model the picker does not list ("Opus 4.6").
    Keep,
}

/// From Claude Code's name for the session's model: "Sonnet 5.5 (default)" (its name after picking the default) is
/// "default", whatever other model has the same name; other names must equal a name the picker gives. Without the
/// picker's names, the family ("opus") is the best guess. None while gasho-daemon has not read it yet.
pub fn current(models: &[ModelOption], label: Option<&str>) -> Option<Current> {
    let label = label?.trim();
    if label.is_empty() {
        return None;
    }
    if label.to_lowercase().contains("(default)") {
        return Some(Current::Model("default".into()));
    }
    let name = label
        .split_once('(')
        .map_or(label, |(name, _)| name)
        .trim()
        .to_lowercase();
    if !models.is_empty() {
        return Some(
            models
                .iter()
                .find(|m| m.id != "default" && m.name.to_lowercase() == name)
                .map_or(Current::Keep, |m| Current::Model(m.id.clone())),
        );
    }
    let family = name.split_whitespace().next().unwrap_or_default();
    Some(match family {
        "opus" | "fable" | "sonnet" | "haiku" => Current::Model(family.into()),
        _ => Current::Keep,
    })
}

/// Whether picking `id` switches the session's model: always but to the model it already uses.
pub fn switches(models: &[ModelOption], label: Option<&str>, id: &str) -> bool {
    current(models, label) != Some(Current::Model(id.into()))
}

/// Whether gasho-daemon switches or carries `feature` with an input. One older than 0.6.0 does not tell (no
/// `features`): it switches the model and carries files, but not the effort level, ultracode or Fast.
pub fn supports(features: &[String], feature: &str) -> bool {
    if features.is_empty() {
        matches!(feature, "model" | "files")
    } else {
        features.iter().any(|f| f == feature)
    }
}

/// Whether Claude Code's Fast works on the model `id` of the session screen's list, the one picked or the one the
/// session uses: not on Sonnet or Haiku (only Fable 5.2, Opus 5.5 and Opus 5 have it, and `/fast on` on another
/// switches to Opus). The default is the model it stands for, by the session's name for it ("Sonnet 5.5 (default)")
/// or the picker's; [`KEEP`] is the session's `label`. A model not known by its name is taken to have it: gasho-daemon
/// says so (`unapplied`) where it does not.
pub fn fast_works(models: &[ModelOption], id: &str, label: Option<&str>) -> bool {
    let label = label.map(str::trim).filter(|l| !l.is_empty());
    let name = match id {
        "default" => label
            .filter(|l| l.to_lowercase().contains("(default)"))
            .or_else(|| models.iter().find(|m| m.id == "default").map(|m| m.name.as_str())),
        KEEP => label,
        id => Some(id),
    };
    let name = name.unwrap_or_default().to_lowercase();
    !(name.contains("sonnet") || name.contains("haiku"))
}

/// The models of Claude Code's /model picker, with what each is for (gasho-web's `MODELS`,
/// `components/session-controls.tsx`). The working server names them with their versions ("Opus 5.5").
pub const MODELS: [(&str, &str, &str); 5] = [
    ("default", "既定", "Claude Code の既定（おすすめ）のモデル"),
    ("opus", "Opus", "複雑な作業にも、普段の作業にも"),
    ("fable", "Fable", "いちばん難しい課題に"),
    ("sonnet", "Sonnet", "簡単な作業を効率よく"),
    ("haiku", "Haiku", "短い質問に、いちばん速く答える"),
];

/// The first of [`claude_choices`] when the session's model is none of them: picking it switches nothing.
pub const KEEP: &str = "keep";

/// What the first of a list says of the session's model when the list does not have it.
const NOW: &str = "このセッションがいま使っているモデル";

/// A model to pick in a list that always has one picked (gasho-web's `PromptModel`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    /// The session uses it now: it is marked so (いま).
    pub now: bool,
}

/// Claude Code's models where one is always picked (gasho-web's `claudeModelOptions`): those the working server read
/// from /model (all of [`MODELS`] while it has none), never its default, and Fable only where it can be picked. What
/// the session uses comes first as [`KEEP`] when it is not one of them (its default among them, named by the model it
/// stands for), and the one `picked` is always among them.
pub fn claude_choices(
    models: &[ModelOption],
    current: Option<&Current>,
    label: Option<&str>,
    can_pick_fable: bool,
    picked: Option<&str>,
) -> Vec<Choice> {
    let named = |id: &str| {
        models
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.name.as_str())
            .filter(|name| !name.is_empty())
    };
    let listed = |id: &str| models.is_empty() || models.iter().any(|m| m.id == id) || picked == Some(id);
    let mut choices: Vec<Choice> = MODELS
        .iter()
        .filter(|(id, ..)| *id != "default" && (can_pick_fable || *id != "fable") && listed(id))
        .map(|&(id, name, description)| Choice {
            id: id.into(),
            name: named(id).unwrap_or(name).into(),
            description: Some(description.into()),
            now: current == Some(&Current::Model(id.into())),
        })
        .collect();
    if !choices.iter().any(|c| c.now) {
        let name = label.map(without_default).filter(|name| !name.is_empty());
        choices.insert(
            0,
            Choice {
                id: KEEP.into(),
                name: name.unwrap_or("いまのモデル").into(),
                description: Some(NOW.into()),
                now: true,
            },
        );
    }
    choices
}

/// The only model of a session of an API connection ([`AgentAccount::api`](crate::state::AgentAccount::api)): its own,
/// which Claude Code's models cannot replace. Picking it switches nothing (gasho-web's `apiModelOptions`).
pub fn api_choices(model: &str) -> Vec<Choice> {
    vec![Choice {
        id: KEEP.into(),
        name: model.into(),
        description: Some("API 接続のモデル（切り替えられません）".into()),
        now: true,
    }]
}

/// How long after the working server read the picker the name of the model that the default stands for is shown
/// ("既定（Sonnet 5.5）"): the default can move to another model, the other names hardly change (gasho-web's
/// `DEFAULT_NAME_MAX_AGE_MS`).
const DEFAULT_NAME_MAX_AGE_MS: f64 = 24. * 3_600_000.;
/// After an hour, the default's row says when its name was read (`DEFAULT_NAME_AGE_NOTE_MS`).
const DEFAULT_NAME_AGE_NOTE_MS: f64 = 3_600_000.;

/// The model list of the session screen's message box (gasho-web's `modelOptions`, `views/session.tsx`): the picker's
/// models in its order, with the names the working server read ("既定（Sonnet 5.5）", "Opus 5.5") and what each is
/// for, Fable only where it can be picked. While it has read none, all five. The session's model and the `picked` one
/// are always among them, marked いま where it is the session's; a model the picker does not list comes first.
///
/// The default is named by the session's own name for it ("Sonnet 5.5 (default)") where it uses it, the surest; else
/// by the picker's while it was read less than a day before `now` (saying when after an hour), else "既定".
pub fn session_choices(
    models: &[ModelOption],
    models_at: Option<f64>,
    now: f64,
    current: Option<&Current>,
    label: Option<&str>,
    can_pick_fable: bool,
    picked: Option<&str>,
) -> Vec<Choice> {
    let named = |id: &str| {
        models
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.name.as_str())
            .filter(|name| !name.is_empty())
    };
    let is_current = |id: &str| current == Some(&Current::Model(id.into()));
    let listed =
        |id: &str| models.is_empty() || models.iter().any(|m| m.id == id) || is_current(id) || picked == Some(id);
    let own_default = label
        .filter(|_| is_current("default"))
        .map(without_default)
        .filter(|name| !name.is_empty());
    let fresh = models_at.filter(|at| now - at < DEFAULT_NAME_MAX_AGE_MS);
    let mut choices: Vec<Choice> = MODELS
        .iter()
        .filter(|(id, ..)| (can_pick_fable || *id != "fable") && listed(id))
        .map(|&(id, name, description)| {
            let read = named(id);
            let mut shown = read.unwrap_or(name).to_owned();
            let mut description = description.to_owned();
            if id == "default" {
                let fresh_name = read.zip(fresh);
                shown = match (own_default, fresh_name) {
                    (Some(own), _) => format!("既定（{own}）"),
                    (None, Some((read, _))) => format!("既定（{read}）"),
                    (None, None) => name.to_owned(),
                };
                if let (None, Some((_, at))) = (own_default, fresh_name)
                    && now - at > DEFAULT_NAME_AGE_NOTE_MS
                {
                    description = format!("{description}（{}に確認）", crate::usage::relative_time(at, now));
                }
            }
            Choice {
                id: id.into(),
                name: shown,
                description: Some(description),
                now: is_current(id),
            }
        })
        .collect();
    if current == Some(&Current::Keep)
        && let Some(label) = label.map(str::trim).filter(|l| !l.is_empty())
    {
        choices.insert(
            0,
            Choice {
                id: KEEP.into(),
                name: label.into(),
                description: Some(NOW.into()),
                now: true,
            },
        );
    }
    choices
}

/// Claude Code's name for its model without the "(default)" it says after the default was picked.
fn without_default(label: &str) -> &str {
    let label = label.trim();
    label
        .to_ascii_lowercase()
        .strip_suffix("(default)")
        .map_or(label, |rest| label[..rest.len()].trim_end())
}

/// The models of an agent that lists its own (Codex's, Antigravity's), with the session's first when the list does
/// not have it (gasho-web's `ownModelOptions`).
pub fn own_choices(models: &[AgentModel], current: Option<&str>) -> Vec<Choice> {
    let current = current.filter(|c| !c.is_empty());
    let mut choices: Vec<Choice> = models
        .iter()
        .map(|m| Choice {
            id: m.id.clone(),
            name: m.name.clone(),
            description: None,
            now: current == Some(m.id.as_str()),
        })
        .collect();
    if let Some(current) = current
        && !choices.iter().any(|c| c.now)
    {
        choices.insert(
            0,
            Choice {
                id: current.into(),
                name: current.into(),
                description: Some(NOW.into()),
                now: true,
            },
        );
    }
    choices
}

/// What the next reply of a session of an agent with its own models runs on, with what is picked for it (gasho-web's
/// `NextModel`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Next {
    pub model: Option<String>,
    pub effort: Option<String>,
    /// The effort levels of `model`: none when the list does not have it.
    pub efforts: Option<Vec<String>>,
}

/// Whether the agent's gasho-daemon moves an effort level that a model does not have to a near one the model has,
/// rather than leaving it out: as for Antigravity and Qwen Code (4rtofl/Gasho.Daemon#147).
pub fn adjusts_effort(agent: &str) -> bool {
    matches!(agent, ANTIGRAVITY | QWEN)
}

/// The model and effort level the next reply runs on: those picked, or the session's (gasho-web's `nextModel`). A
/// picked effort level the model does not have is left out. Switching the model to one without the session's effort
/// level switches to the model's default, so as not to send one it cannot take; the session's own stays while its
/// model does, and where gasho-daemon moves it itself ([`adjusts_effort`]).
pub fn next_model(models: &[AgentModel], session: &SessionInfo, model: Option<&str>, effort: Option<&str>) -> Next {
    let model = model.or(session.model.as_deref());
    let own = session.agent_effort.as_deref();
    let Some(listed) = models.iter().find(|m| Some(m.id.as_str()) == model) else {
        return Next {
            model: model.map(Into::into),
            effort: effort.or(own).map(Into::into),
            efforts: None,
        };
    };
    let takes = |e: &&str| listed.efforts.iter().any(|l| l == e);
    let kept = if model == session.model.as_deref() || adjusts_effort(session.agent()) {
        own
    } else {
        own.filter(takes)
            .or_else(|| listed.default_effort.as_deref().filter(takes))
    };
    Next {
        model: model.map(Into::into),
        effort: effort.filter(takes).or(kept).map(Into::into),
        efforts: Some(listed.efforts.clone()),
    }
}

/// What session.input switches for a session of an agent with its own models (`agentModel`, `agentEffort`): what the
/// next reply runs on that differs from what the session uses (gasho-web's `ownModelSwitch`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnSwitch {
    pub model: Option<String>,
    pub effort: Option<String>,
}

impl OwnSwitch {
    pub fn of(next: &Next, session: &SessionInfo) -> Self {
        Self {
            model: next.model.clone().filter(|m| Some(m) != session.model.as_ref()),
            effort: next.effort.clone().filter(|e| Some(e) != session.agent_effort.as_ref()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.model.is_none() && self.effort.is_none()
    }
}
