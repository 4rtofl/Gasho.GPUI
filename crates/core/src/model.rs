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

/// Whether picking `id` switches the session's model: always but to the model it already uses, that which its default
/// stands for among them ("Sonnet 5.5 (default)" uses Sonnet 5.5).
pub fn switches(models: &[ModelOption], label: Option<&str>, id: &str) -> bool {
    current(models, label) != Some(Current::Model(id.into()))
        && own_default(label).and_then(|name| named(models, name)) != Some(id)
}

/// The model that the default stands for, by the session's own name for it while it uses it: "Sonnet 5.5" of
/// "Sonnet 5.5 (default)".
fn own_default(label: Option<&str>) -> Option<&str> {
    label
        .filter(|l| l.to_lowercase().contains("(default)"))
        .map(without_default)
        .filter(|name| !name.is_empty())
}

/// The id of the model of `models` with the name `name`, but for the default.
fn named<'a>(models: &'a [ModelOption], name: &str) -> Option<&'a str> {
    let name = name.trim().to_lowercase();
    models
        .iter()
        .find(|m| m.id != "default" && m.name.trim().to_lowercase() == name)
        .map(|m| m.id.as_str())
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

/// The models of Claude Code's /model picker, with what each is for, which the settings say (gasho-web's `MODELS`,
/// `components/session-controls.tsx`). The working server names them with their versions ("Opus 5.5").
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

/// The first of [`claude_choices`] when the session's model is none of them: picking it switches nothing.
pub const KEEP: &str = "keep";

/// A model to pick in a list that always has one picked (gasho-web's `PromptModel`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    pub id: String,
    pub name: String,
    /// The model the default runs on, where this is the default's own row and that is known: `name` says it
    /// ([`default_name`]).
    pub default_on: Option<String>,
    /// Said under its name: that the model of an API connection cannot be switched.
    pub note: Option<String>,
    /// The session uses it now, by itself or by the default that stands for it: picking it switches nothing.
    pub now: bool,
    /// The default stands for it: it has the badge 「既定」, and the default has no row of its own.
    pub default: bool,
}

impl Choice {
    /// The first of a list that does not have the session's model.
    fn keep(id: &str, name: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            default_on: None,
            note: None,
            now: true,
            default: false,
        }
    }
}

/// The default's name where the model it stands for is not known or has no row: by that one's name where it is known,
/// 「既定（Sonnet 5.5）」.
pub fn default_name(stands_for: Option<&str>) -> String {
    match stands_for {
        Some(name) => i18n::text_with("composer-model-default-on", [("model", name.into())]),
        None => i18n::text("common-default").into(),
    }
}

/// The default's own row ([`default_name`]).
fn default_row(stands_for: Option<&str>, current: Option<&Current>) -> Choice {
    Choice {
        default_on: stands_for.map(str::to_owned),
        ..choice("default", &default_name(stands_for), current, None)
    }
}

/// Claude Code's models where one is always picked (gasho-web's `claudeModelOptions`): those the working server read
/// from /model (all of [`MODELS`] while it has none), never its default, and Fable only where it can be picked. The
/// model the default stands for is marked as on the session screen ([`session_choices`]). What the session uses comes
/// first as [`KEEP`] when it is not one of them (its default among them where its model is not, named by that), and the
/// one `picked` is always among them.
pub fn claude_choices(
    models: &[ModelOption],
    models_at: Option<f64>,
    now: f64,
    current: Option<&Current>,
    label: Option<&str>,
    can_pick_fable: bool,
    picked: Option<&str>,
) -> Vec<Choice> {
    let listed = |id: &str| {
        let known = models.is_empty() || models.iter().any(|m| m.id == id);
        (can_pick_fable || id != "fable") && (known || picked == Some(id))
    };
    let (mut choices, _) = picker_choices(models, models_at, now, current, label, listed);
    if !choices.iter().any(|c| c.now) {
        choices.insert(0, Choice::keep(KEEP, &kept_name(label)));
    }
    choices
}

/// The name of a chat's model that its list does not have.
fn kept_name(label: Option<&str>) -> Cow<'_, str> {
    label
        .map(without_default)
        .filter(|name| !name.is_empty())
        .map_or_else(|| i18n::text("composer-model-now"), Cow::Borrowed)
}

/// The /model picker's models that are `listed`, but for the default, with the names the working server read ("Opus
/// 5.5"), and the name of the model the default stands for: the session's own for it where it uses it, the surest, else
/// the picker's while it was read less than a day before `now`. The one of that name is marked, and is the session's
/// while the session uses its default.
fn picker_choices<'a>(
    models: &'a [ModelOption],
    models_at: Option<f64>,
    now: f64,
    current: Option<&Current>,
    label: Option<&'a str>,
    listed: impl Fn(&str) -> bool,
) -> (Vec<Choice>, Option<&'a str>) {
    let read = |id: &str| {
        models
            .iter()
            .find(|m| m.id == id)
            .map(|m| m.name.as_str())
            .filter(|name| !name.is_empty())
    };
    let fresh = models_at.is_some_and(|at| now - at < DEFAULT_NAME_MAX_AGE_MS);
    let stands_for = own_default(label).or_else(|| read("default").filter(|_| fresh));
    let default = stands_for.and_then(|name| named(models, name));
    let choices = MODELS
        .iter()
        .filter(|m| m.id != "default" && listed(m.id))
        .map(|m| {
            let name = read(m.id).map_or_else(|| m.name(), Cow::Borrowed);
            choice(m.id, &name, current, default)
        })
        .collect();
    (choices, stands_for)
}

/// The row of the model `id`, where the session uses `current` and the default stands for the model `default`.
fn choice(id: &str, name: &str, current: Option<&Current>, default: Option<&str>) -> Choice {
    let is_default = default == Some(id);
    let uses = |id: &str| current == Some(&Current::Model(id.into()));
    Choice {
        id: id.into(),
        name: name.into(),
        default_on: None,
        note: None,
        now: uses(id) || is_default && uses("default"),
        default: is_default,
    }
}

/// The only model of a session of an API connection ([`AgentAccount::api`](crate::state::AgentAccount::api)): its own,
/// which Claude Code's models cannot replace. Picking it switches nothing (gasho-web's `apiModelOptions`).
pub fn api_choices(model: &str) -> Vec<Choice> {
    vec![Choice {
        note: Some(i18n::text("composer-model-api-note").into()),
        ..Choice::keep(KEEP, model)
    }]
}

/// How long after the working server read the picker the name of the model that the default stands for is taken to hold:
/// the default can move to another model, the other names hardly change (gasho-web's `DEFAULT_NAME_MAX_AGE_MS`).
const DEFAULT_NAME_MAX_AGE_MS: f64 = 24. * 3_600_000.;

/// The model list of the session screen's message box (gasho-web's `modelOptions`, `views/session.tsx`): the picker's
/// models in its order, with the names the working server read ("Opus 5.5"), Fable only where it can be picked. While
/// it has read none, all of them. The session's model and the `picked` one are always among them; a model the picker
/// does not list comes first.
///
/// The model the default stands for is marked ([`Choice::default`]); while that is not known ([`picker_choices`]) or
/// has no row, the default has its own ("既定", "既定（Haiku 4.5）"), before the others.
pub fn session_choices(
    models: &[ModelOption],
    models_at: Option<f64>,
    now: f64,
    current: Option<&Current>,
    label: Option<&str>,
    can_pick_fable: bool,
    picked: Option<&str>,
) -> Vec<Choice> {
    let is_current = |id: &str| current == Some(&Current::Model(id.into()));
    let listed = |id: &str| {
        let known = models.is_empty() || models.iter().any(|m| m.id == id);
        (can_pick_fable || id != "fable") && (known || is_current(id) || picked == Some(id))
    };
    let (mut choices, stands_for) = picker_choices(models, models_at, now, current, label, listed);
    if !choices.iter().any(|c| c.default) && listed("default") {
        choices.insert(0, default_row(stands_for, current));
    }
    if current == Some(&Current::Keep)
        && let Some(label) = label.map(str::trim).filter(|l| !l.is_empty())
    {
        choices.insert(0, Choice::keep(KEEP, label));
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
    name.split_whitespace().skip(1).find_map(numbers).unwrap_or_default()
}

/// The numbers of a version, [5, 2] of "5.2": none where `word` is not one.
pub(crate) fn numbers(word: &str) -> Option<Vec<u64>> {
    word.split('.').map(|n| n.parse().ok()).collect()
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

/// The model of the catalog that the default runs on: the one the session names while it uses its default (none where
/// the catalog does not have it), else another that Claude Code says runs on the same (`resolvedModel`).
fn default_runs_on<'a>(catalog: &'a [CatalogModel], label: Option<&str>) -> Option<&'a CatalogModel> {
    let mut others = catalog.iter().filter(|m| m.value != "default");
    if let Some(name) = own_default(label) {
        let name = name.to_lowercase();
        return others.find(|m| m.display_name.trim().to_lowercase() == name);
    }
    let default = catalog.iter().find(|m| m.value == "default")?;
    let resolved = default.resolved_model.as_deref()?;
    others.find(|m| m.resolved_model.as_deref() == Some(resolved))
}

/// The id of the catalog's model that the default stands for, for a session whose model Claude Code calls `label`: the
/// one marked in its list ([`catalog_choices`]).
pub fn catalog_default<'a>(catalog: &'a [CatalogModel], label: Option<&str>) -> Option<&'a str> {
    default_runs_on(catalog, label).map(|m| m.value.as_str())
}

/// What a model of Claude Code's list is for, as the settings say it (gasho-web's `catalogDescription`): in Gasho's own
/// words where it is one of /model's aliases ([`MODELS`]) or is told of in an alias's words (Opus 4.8 is "For complex
/// work and everyday tasks", as Opus is); else as Claude Code tells it.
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

/// The list of Claude Code's models where it read them ([`arrange`]), with Claude Code's names. The model the default
/// runs on is marked ([`Choice::default`]), also among the other models, and is the session's while the session uses its
/// default; where none of them is known to be that, the default has its own row first on the `session_screen` ("既定",
/// or "既定（Opus 3）" by the session's own name for it), and none in a chat. Where the list does not have the session's
/// model, it comes first as [`KEEP`]: on the session screen when its name is known, in a chat whenever none is the
/// session's (as [`claude_choices`] and [`session_choices`] put it).
pub fn catalog_choices(
    catalog: &[CatalogModel],
    current: Option<&Current>,
    label: Option<&str>,
    session_screen: bool,
) -> Listed {
    let default = catalog_default(catalog, label);
    let row = |m: &CatalogModel| {
        if m.value == "default" {
            return default_row(own_default(label), current);
        }
        let name = if m.display_name.is_empty() {
            &m.value
        } else {
            &m.display_name
        };
        choice(&m.value, name, current, default)
    };
    let shown = |m: &&CatalogModel| m.value != "default" || session_screen && default.is_none();
    let (top, more) = arrange(catalog);
    let mut listed = Listed {
        top: top.into_iter().filter(shown).map(row).collect(),
        more: more.into_iter().filter(shown).map(row).collect(),
    };
    let keep = if session_screen {
        (label.map(str::trim))
            .filter(|l| !l.is_empty() && current == Some(&Current::Keep))
            .map(Cow::Borrowed)
    } else {
        let marked = listed.top.iter().chain(&listed.more).any(|c| c.now);
        (!marked).then(|| kept_name(label))
    };
    if let Some(name) = keep {
        listed.top.insert(0, Choice::keep(KEEP, &name));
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
            note: None,
            now: current == Some(m.id.as_str()),
            default: false,
        })
        .collect();
    if let Some(current) = current
        && !choices.iter().any(|c| c.now)
    {
        choices.insert(0, Choice::keep(current, current));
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
