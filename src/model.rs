// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which of the /model picker's models a session uses, as gasho-web's `views/session.tsx` (`currentModel`) tells, and
//! what a message box offers to switch it to (`lib/session-models.ts`, `lib/agents.ts`).

use std::borrow::Cow;

use crate::i18n;
use crate::state::{ANTIGRAVITY, AgentModel, CatalogModel, ModelOption, QWEN, SessionInfo};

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

/// The models of Claude Code's /model picker (gasho-web's `MODELS`, `components/session-controls.tsx`). The working
/// server names them with their versions ("Opus 5.5").
pub const MODELS: [Model; 5] = [
    Model::new("default", None, "composer-model-default-note"),
    Model::new("opus", Some("Opus"), "composer-model-opus-note"),
    Model::new("fable", Some("Fable"), "composer-model-fable-note"),
    Model::new("sonnet", Some("Sonnet"), "composer-model-sonnet-note"),
    Model::new("haiku", Some("Haiku"), "composer-model-haiku-note"),
];

/// One of [`MODELS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Model {
    pub id: &'static str,
    /// None: the default, which is said in the language the screens are in.
    name: Option<&'static str>,
    /// The id of the text that says what it is for.
    note: &'static str,
}

impl Model {
    const fn new(id: &'static str, name: Option<&'static str>, note: &'static str) -> Self {
        Self { id, name, note }
    }

    pub fn name(self) -> Cow<'static, str> {
        self.name.map_or_else(|| i18n::text("common-default"), Cow::Borrowed)
    }

    /// What it is for.
    pub fn note(self) -> Cow<'static, str> {
        i18n::text(self.note)
    }
}

/// The default by the model it runs `on`, where that is known: 「既定（Sonnet 5.5）」.
pub fn default_name(on: Option<&str>) -> String {
    match on {
        Some(on) => i18n::text_with("composer-model-default-on", [("model", on.into())]),
        None => i18n::text("common-default").into(),
    }
}

/// The first of [`claude_choices`] when the session's model is none of them: picking it switches nothing.
pub const KEEP: &str = "keep";

/// The text of what the first of a list says of the session's model when the list does not have it.
const NOW: &str = "composer-model-now-note";

/// A model to pick in a list that always has one picked (gasho-web's `PromptModel`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: String,
    /// The model the default runs on, where this is the default and that is known: `name` says it
    /// ([`default_name`]).
    pub default_on: Option<String>,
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
        .filter(|m| m.id != "default" && (can_pick_fable || m.id != "fable") && listed(m.id))
        .map(|m| Choice {
            id: m.id.into(),
            name: named(m.id).map_or_else(|| m.name().into(), str::to_owned),
            default_on: None,
            description: Some(m.note().into()),
            now: current == Some(&Current::Model(m.id.into())),
        })
        .collect();
    if !choices.iter().any(|c| c.now) {
        let name = label.map(without_default).filter(|name| !name.is_empty());
        choices.insert(
            0,
            Choice {
                id: KEEP.into(),
                name: name.map_or_else(|| i18n::text("composer-model-now").into(), str::to_owned),
                default_on: None,
                description: Some(i18n::text(NOW).into()),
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
        default_on: None,
        description: Some(i18n::text("composer-model-api-note").into()),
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
        .filter(|m| (can_pick_fable || m.id != "fable") && listed(m.id))
        .map(|m| {
            let read = named(m.id);
            let mut name = read.map_or_else(|| m.name().into(), str::to_owned);
            let mut default_on = None;
            let mut description = m.note().into_owned();
            if m.id == "default" {
                let fresh_name = read.zip(fresh);
                default_on = own_default.or(fresh_name.map(|(read, _)| read)).map(str::to_owned);
                name = default_name(default_on.as_deref());
                if let (None, Some((_, at))) = (own_default, fresh_name)
                    && now - at > DEFAULT_NAME_AGE_NOTE_MS
                {
                    let ago = crate::usage::relative_time(at, now);
                    description = i18n::text_with("composer-model-default-note-checked", [("ago", ago.into())]);
                }
            }
            Choice {
                id: m.id.into(),
                name,
                default_on,
                description: Some(description),
                now: is_current(m.id),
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
                default_on: None,
                description: Some(i18n::text(NOW).into()),
                now: true,
            },
        );
    }
    choices
}

/// The family of a model by Claude Code's name for it: its first word, as "mythos" of "Mythos 5.2".
fn family(name: &str) -> String {
    name.split_whitespace().next().unwrap_or_default().to_lowercase()
}

/// The version of a model by Claude Code's name for it, as its numbers: [5, 2] of "Mythos 5.2", [1, 10] of
/// "Zephyr 1.10" (after [1, 9]). None where the name has none.
fn version(name: &str) -> Vec<u64> {
    name.split_whitespace()
        .skip(1)
        .find_map(|word| {
            let numbers: Option<Vec<u64>> = word.split('.').map(|n| n.parse().ok()).collect();
            numbers.filter(|n| !n.is_empty())
        })
        .unwrap_or_default()
}

/// Claude Code's models in two (4rtofl/Gasho.Epic#1159), as gasho-web and this app list them: the upper rows, those not
/// among its other models (`overflow`) in its order, then the newest of each family none of them is of (Mythos 5.2);
/// and the rest, in its order, for 「その他のモデル」. No name, family or order is known beforehand.
pub fn arrange(catalog: &[CatalogModel]) -> (Vec<&CatalogModel>, Vec<&CatalogModel>) {
    let mut top: Vec<&CatalogModel> = catalog.iter().filter(|m| !m.overflow).collect();
    let above: Vec<String> = top.iter().map(|m| family(&m.display_name)).collect();
    let mut raised: Vec<&CatalogModel> = Vec::new();
    for model in catalog.iter().filter(|m| m.overflow) {
        let name = family(&model.display_name);
        if above.contains(&name) {
            continue;
        }
        match raised.iter_mut().find(|r| family(&r.display_name) == name) {
            Some(newest) if version(&model.display_name) > version(&newest.display_name) => *newest = model,
            Some(_) => {}
            None => raised.push(model),
        }
    }
    let more = catalog
        .iter()
        .filter(|m| m.overflow && !raised.iter().any(|r| std::ptr::eq(*r, *m)))
        .collect();
    // In Claude Code's order among themselves.
    raised.sort_by_key(|r| catalog.iter().position(|m| std::ptr::eq(m, *r)));
    top.extend(raised);
    (top, more)
}

/// The catalog's models by the names Claude Code gives them, to tell the session's from its name ([`current`],
/// [`switches`]).
pub fn catalog_options(catalog: &[CatalogModel]) -> Vec<ModelOption> {
    catalog
        .iter()
        .map(|m| ModelOption {
            id: m.value.clone(),
            name: m.display_name.clone(),
        })
        .collect()
}

/// A list made from Claude Code's models: the upper rows, and those of 「その他のモデル」.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listed {
    pub top: Vec<Choice>,
    pub more: Vec<Choice>,
}

/// The name of the model the default runs on, by Claude Code's own name for another model on it ("Opus 5.5").
fn default_runs_on(catalog: &[CatalogModel]) -> Option<&str> {
    let default = catalog.iter().find(|m| m.value == "default")?;
    let resolved = default.resolved_model.as_deref()?;
    catalog
        .iter()
        .find(|m| m.value != "default" && m.resolved_model.as_deref() == Some(resolved))
        .map(|m| m.display_name.as_str())
        .filter(|name| !name.is_empty())
}

/// What a model of Claude Code's list is for (gasho-web's `catalogDescription`): in Gasho's own words where it is one of
/// /model's aliases ([`MODELS`]) or is told of in an alias's words (Opus 4.8 is "For complex work and everyday tasks", as
/// Opus is); else as Claude Code tells it.
pub fn catalog_description(m: &CatalogModel, catalog: &[CatalogModel]) -> Option<String> {
    let own = |id: &str| MODELS.iter().find(|m| m.id == id).map(|m| m.note());
    let told = m.description.as_deref().filter(|d| !d.is_empty());
    own(&m.value)
        .or_else(|| {
            let told = told?;
            (catalog.iter())
                .filter(|o| o.value != "default" && o.description.as_deref() == Some(told))
                .find_map(|o| own(&o.value))
        })
        .or(told.map(Cow::Borrowed))
        .map(Cow::into_owned)
}

/// The list of Claude Code's models where it read them ([`arrange`]), with Claude Code's names and what each is for; the
/// default first among them where `default` (the session screen's, "既定（Opus 5.5）", named by the session's own name
/// for it while it uses it), and not otherwise (a chat's). The session's model is marked いま, also among the other
/// models; where the list does not have it, it comes first as [`KEEP`]: on the session screen when its name is known,
/// in a chat whenever none is marked (as [`claude_choices`] and [`session_choices`] put it).
pub fn catalog_choices(
    catalog: &[CatalogModel],
    current: Option<&Current>,
    label: Option<&str>,
    default: bool,
) -> Listed {
    let is_current = |id: &str| current == Some(&Current::Model(id.into()));
    let own_default = label
        .filter(|_| is_current("default"))
        .map(without_default)
        .filter(|name| !name.is_empty());
    let choice = |m: &CatalogModel| {
        let default_on = (m.value == "default")
            .then(|| own_default.or_else(|| default_runs_on(catalog)))
            .flatten();
        let name = if m.value == "default" {
            default_name(default_on)
        } else if m.display_name.is_empty() {
            m.value.clone()
        } else {
            m.display_name.clone()
        };
        Choice {
            id: m.value.clone(),
            name,
            default_on: default_on.map(str::to_owned),
            description: catalog_description(m, catalog),
            now: is_current(&m.value),
        }
    };
    let shown = |m: &&CatalogModel| default || m.value != "default";
    let (top, more) = arrange(catalog);
    let mut listed = Listed {
        top: top.into_iter().filter(shown).map(choice).collect(),
        more: more.into_iter().filter(shown).map(choice).collect(),
    };
    let marked = listed.top.iter().chain(&listed.more).any(|c| c.now);
    let label = label.map(str::trim).filter(|l| !l.is_empty());
    let keep = if default {
        (current == Some(&Current::Keep))
            .then_some(label)
            .flatten()
            .map(str::to_owned)
    } else if !marked {
        Some(
            label
                .map(without_default)
                .filter(|name| !name.is_empty())
                .map_or_else(|| i18n::text("composer-model-now").into(), str::to_owned),
        )
    } else {
        None
    };
    if let Some(name) = keep {
        listed.top.insert(
            0,
            Choice {
                id: KEEP.into(),
                name,
                default_on: None,
                description: Some(i18n::text(NOW).into()),
                now: true,
            },
        );
    }
    listed
}

/// The effort levels of the catalog's model `id`, lowest first: none where it takes none. None where the catalog does
/// not have it ([`KEEP`]): not known, all of them are offered.
pub fn catalog_efforts<'a>(catalog: &'a [CatalogModel], id: &str) -> Option<&'a [String]> {
    let model = catalog.iter().find(|m| m.value == id)?;
    Some(model.effort_levels.as_deref().unwrap_or_default())
}

/// Whether Claude Code's Fast works on the catalog's model `id`, as it says (`supportsFastMode`). Where the catalog does
/// not have it ([`KEEP`]), by the session's name for its model (`label`), as [`fast_works`] tells.
pub fn catalog_fast(catalog: &[CatalogModel], id: &str, label: Option<&str>) -> bool {
    match catalog.iter().find(|m| m.value == id) {
        Some(model) => model.fast == Some(true),
        None => fast_works(&[], KEEP, label),
    }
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
            default_on: None,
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
                default_on: None,
                description: Some(i18n::text(NOW).into()),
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
