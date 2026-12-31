// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The buttons of the model and the effort level in a message box that always has one of each picked, as gasho-web's
//! `useMessagePickers` (`plugins/message-pickers.tsx`) puts them in the SDK's MessageInput of Just Chat's chats: the
//! model list of the session screen's message box, and the effort level
//! on a slider ([`effort_slider`]). What is picked is kept in the session's [`Picks`] with the session screen's, and
//! switched to when the next message is sent: Claude Code's `model` and `effort`, or the `agentModel` and `agentEffort`
//! of an agent that lists its own models (Codex, Antigravity). The session screen's box also has the button of the
//! tools right of its effort level, with Ultracode and Fast (gasho-web's `ToolsPicker`, the trial feature
//! [`PROMPT_TOOLS`](gasho_gpui::state::PROMPT_TOOLS)), and those of every agent (`agent_tools.rs`, Gasho Canary's);
//! without it, Ultracode is in the effort menu.

use crate::ui::theme::{AMBER_400, Shade, overlay, rgb};
use egpui::PromptToolButton;
use egpui::motion::animate_from;
use gasho_gpui::i18n;
use gasho_gpui::model::{self, Choice, Current, KEEP, OwnSwitch};
use gasho_gpui::motion::{Tween, ease};
use gasho_gpui::reply_turns::{cvp_model_label, cvp_tip, model_cvp};
use gasho_gpui::state::{ApiConnection, CLAUDE, CatalogModel, MachineInfo, SessionCvp, SessionInfo};
use gpui::{
    AnyElement, App, ClickEvent, FocusHandle, FontWeight, HoverListenerMode, Hsla, MouseButton, Role, ScrollHandle,
    SharedString, Transformation, Window, div, percentage, prelude::*, px, relative,
};
use std::borrow::Cow;

use super::anchored_list::{AnchoredList, Look, Side};
use super::anim::{Listeners, TransitionExt as _, motion_reduced};
use super::composer::EFFORTS;
use super::effort_slider::{self, Change, Level, Slider};
use super::focus_ring::watch_pointer;
use super::icons::icon;
use super::theme::*;
use super::toolbar_keys::ToolbarFocus;
use super::touch::row::{Name, Row};
use super::{Picks, Popover, Root};

/// What picking a model or an effort level keeps in [`Picks`] for the next message.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Pick {
    /// One of Claude Code's models, or none to keep the session's.
    Model(Option<String>),
    Effort(String),
    /// One of the models of an agent that lists its own, or none to keep the session's.
    AgentModel(Option<String>),
    AgentEffort(String),
    /// Opens 「その他のモデル」 in the model list's place, or goes back from it: nothing is picked.
    More(bool),
}

/// The id of the model list's last row, 「その他のモデル」, which opens Claude Code's other models in its place.
pub(super) const MORE: &str = "gasho:more";
/// The id of the first row of 「その他のモデル」, which goes back to the upper rows.
pub(super) const BACK: &str = "gasho:back";

impl Pick {
    pub(super) fn keep(self, picks: &mut Picks) {
        match self {
            Self::Model(model) => picks.model = model,
            Self::Effort(effort) => picks.effort = Some(effort),
            Self::AgentModel(model) => picks.agent_model = model,
            Self::AgentEffort(effort) => picks.agent_effort = Some(effort),
            Self::More(_) => {}
        }
    }
}

/// What the buttons show.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pickers {
    /// The models to pick from: none where the working server does not switch the model. Made from Claude Code's list
    /// (the trial feature [`MODEL_CATALOG`](gasho_gpui::trial::MODEL_CATALOG)), the upper rows, with 「その他のモデル」 ([`MORE`]) last where it has others.
    pub(super) models: Vec<Choice>,
    /// Claude Code's other models, which [`MORE`] opens ([`Pickers::opened`]).
    pub(super) more: Vec<Choice>,
    /// The upper rows while 「その他のモデル」 is open in their place: the button still names the one among them.
    upper: Vec<Choice>,
    /// The id of the one shown as picked.
    pub(super) model: String,
    /// The model shown is not the session's: it is switched to when sending.
    pub(super) model_pending: bool,
    /// The effort levels, where the working server switches them.
    pub(super) efforts: Option<Slider>,
    /// "送るときに <モデル>・<effort> に切り替えます", while something picked differs from what the session uses.
    pub(super) note: Option<String>,
    /// The agent lists its own models: what is picked is its `agentModel` and `agentEffort`.
    own: bool,
    /// The id of the model the session uses, as the list has it: picking it keeps the session's.
    current: Option<String>,
    /// Ultracode in the effort menu, where the session screen's box switches it without the button of the tools.
    pub(super) ultracode: Option<Switch>,
    /// The button of the tools, where the session screen's box switches any of them with it.
    pub(super) tools: Option<Tools>,
    /// The effort level is picked from a menu (the session screen's `EffortPicker`), not on a slider (a chat's).
    pub(super) menu: bool,
    /// The session runs in the Cyber Verification Program and the trial feature cvp-model-label is `on`: the model
    /// button and the list say 「CVP」 after each Opus, Sonnet and Mythos, and the button why by the pointer
    /// ([`super::composer::Buttons::of`], [`cvp_name`]).
    pub(super) cvp: Option<SessionCvp>,
}

/// A tool turned on or off for the next message (gasho-web's `UltracodeChoice`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Switch {
    /// What is picked for the next message, or the session's.
    pub(super) value: bool,
    /// What the session uses now.
    pub(super) current: bool,
}

impl Switch {
    pub(super) fn pending(self) -> bool {
        self.value != self.current
    }

    /// What the next message switches it to, where it does.
    pub(super) fn switched(self) -> Option<bool> {
        self.pending().then_some(self.value)
    }
}

/// One of the tools of the session screen's message box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Ultracode,
    Fast,
    Plan,
    /// The next message is the goal the agent goes on until it reaches: of that message alone.
    Goal,
    /// 「回答を簡略化」 (`simplify.rs`).
    Simplify,
    Orchestration,
}

impl Tool {
    pub(super) fn name(self) -> Cow<'static, str> {
        match self {
            Self::Ultracode => "Ultracode".into(),
            Self::Fast => "Fast".into(),
            Self::Plan => "Plan".into(),
            Self::Goal => i18n::text("composer-tools-goal"),
            Self::Simplify => i18n::text("composer-tools-simplify"),
            Self::Orchestration => i18n::text("orchestration-title"),
        }
    }

    /// What its row says under its name: of the goal, which alone goes off as the message is sent.
    fn about(self) -> Option<Cow<'static, str>> {
        (self == Self::Goal).then(|| i18n::text("composer-tools-goal-about"))
    }

    /// Its icon, also on the button while it is on: Ultracode's Workflow, Fast's Zap.
    fn icon(self) -> &'static str {
        match self {
            Self::Ultracode => "workflow",
            Self::Fast => "zap",
            Self::Plan => "clipboard-list",
            Self::Goal => "flag",
            Self::Simplify => "text-align-start",
            Self::Orchestration => "network",
        }
    }

    /// The color of its icon and its switch while it is on.
    fn colors(self) -> (Shade, Shade) {
        match self {
            Self::Ultracode => (VIOLET_300, VIOLET),
            Self::Fast => (CYAN_300, CYAN),
            Self::Plan => (PINK_300, PINK),
            Self::Goal => (AMBER_300, AMBER),
            Self::Simplify => (EMERALD_300, EMERALD),
            Self::Orchestration => (SKY_300, SKY),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Ultracode => "ultracode",
            Self::Fast => "fast",
            Self::Plan => "plan",
            Self::Goal => "goal",
            Self::Simplify => "simplify",
            Self::Orchestration => "orchestration",
        }
    }
}

/// The tools the session screen's box switches with their button (gasho-web's `ToolsPicker`), each where the working
/// server and the agent switch it: Ultracode and Fast, Fast not on a model that does not have it, and those of every
/// agent ([`super::trial::agent_tools`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Tools {
    pub(super) ultracode: Option<Switch>,
    pub(super) fast: Option<Switch>,
    pub(super) plan: Option<Switch>,
    pub(super) goal: Option<Switch>,
    pub(super) simplify: Option<Switch>,
    pub(super) orchestration: Option<Switch>,
}

impl Tools {
    /// Them, where there is any to switch.
    fn offered(self) -> Option<Self> {
        self.rows().next().is_some().then_some(self)
    }

    /// The menu's rows, in its order.
    pub(super) fn rows(self) -> impl Iterator<Item = (Tool, Switch)> {
        [
            (Tool::Ultracode, self.ultracode),
            (Tool::Fast, self.fast),
            (Tool::Plan, self.plan),
            (Tool::Goal, self.goal),
            (Tool::Simplify, self.simplify),
            (Tool::Orchestration, self.orchestration),
        ]
        .into_iter()
        .filter_map(|(tool, switch)| Some((tool, switch?)))
    }

    /// Whether those of every agent (Gasho Canary's) are among them: the row may have no room for the icons of all that
    /// are on beside the names, in a wide window too.
    pub(super) fn crowd(self) -> bool {
        (self.plan.or(self.goal))
            .or(self.simplify)
            .or(self.orchestration)
            .is_some()
    }

    pub(super) fn pending(self) -> bool {
        self.rows().any(|(_, switch)| switch.pending())
    }

    /// The button's tooltip (gasho-web's `title`), which is its name for assistive technology too: 送るときに切り替えます
    /// while any is pending, else the tools offered ("Ultracode と Fast"); and that 「回答を簡略化」 is on.
    pub(super) fn title(self) -> Cow<'static, str> {
        let simplify = self.simplify.is_some_and(|switch| switch.value);
        if self.pending() {
            return if simplify {
                i18n::text("composer-switches-on-send-simplify")
            } else {
                i18n::text("composer-switches-on-send")
            };
        }
        let tools: Vec<_> = self.rows().map(|(tool, _)| tool).collect();
        match tools[..] {
            [Tool::Ultracode, Tool::Fast] => i18n::text("composer-tools-both"),
            _ => i18n::dotted(tools.into_iter().map(|tool| match tool {
                Tool::Simplify if simplify => i18n::text("composer-tools-simplify-on"),
                _ => tool.name(),
            }))
            .into(),
        }
    }
}

impl Pickers {
    /// The button of the `tools` alone.
    fn of_tools(tools: Tools) -> Self {
        Self {
            models: Vec::new(),
            more: Vec::new(),
            upper: Vec::new(),
            model: String::new(),
            model_pending: false,
            efforts: None,
            note: None,
            own: true,
            current: None,
            ultracode: None,
            tools: Some(tools),
            menu: true,
            cvp: None,
        }
    }

    /// The list with 「その他のモデル」 open in its place where `more`: 戻る ([`BACK`]), then the other models.
    pub(super) fn opened(mut self, more: bool) -> Self {
        if more && !self.more.is_empty() {
            let back = Choice {
                id: BACK.into(),
                name: i18n::text("common-back").into(),
                default_on: None,
                note: None,
                now: false,
                default: false,
            };
            let opened = std::iter::once(back).chain(self.more.iter().cloned()).collect();
            self.upper = std::mem::replace(&mut self.models, opened);
        }
        self
    }

    /// The model `id` of the list, among its upper rows or its other models.
    pub(super) fn choice(&self, id: &str) -> Option<&Choice> {
        self.models
            .iter()
            .chain(&self.upper)
            .chain(&self.more)
            .find(|m| m.id == id)
    }

    pub(super) fn pick_model(&self, id: &str) -> Pick {
        match id {
            MORE => return Pick::More(true),
            BACK => return Pick::More(false),
            _ => {}
        }
        let keeps = Some(id) == self.current.as_deref() || !self.own && id == KEEP;
        let model = (!keeps).then(|| id.to_owned());
        if self.own {
            Pick::AgentModel(model)
        } else {
            Pick::Model(model)
        }
    }

    pub(super) fn pick_effort(&self, level: String) -> Pick {
        if self.own {
            Pick::AgentEffort(level)
        } else {
            Pick::Effort(level)
        }
    }

    /// What the slider does with the level picked on it: it stays open.
    fn change(&self) -> Change {
        if self.own {
            |this, level, cx| this.pick(Pick::AgentEffort(level), false, cx)
        } else {
            |this, level, cx| this.pick(Pick::Effort(level), false, cx)
        }
    }
}

/// The models Claude Code offers `session`'s account where the trial feature
/// [`MODEL_CATALOG`](gasho_gpui::trial::MODEL_CATALOG) is Gasho's ([`MachineInfo::model_catalog_for`]): the lists are
/// made from them. None where it is not or none came, and the lists are the five of /model as before.
pub(super) fn catalog_of<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a [CatalogModel]> {
    machine
        .model_catalog_for(session)
        .filter(|_| session.agent() == CLAUDE && gasho_gpui::trial::MODEL_CATALOG)
}

/// The names to tell the session's model by: the catalog's where there is one, else those /model gave.
fn model_names<'a>(
    machine: &'a MachineInfo,
    catalog: Option<&[CatalogModel]>,
) -> Cow<'a, [gasho_gpui::state::ModelOption]> {
    match catalog {
        Some(catalog) => Cow::Owned(model::catalog_options(catalog)),
        None => Cow::Borrowed(&machine.models),
    }
}

/// The effort levels offered on the model `shown`: those of Claude Code's list for it (none where it takes none), or
/// all of them where there is no list or it does not have the model.
fn effort_levels(catalog: Option<&[CatalogModel]>, shown: &str) -> Option<Vec<Level>> {
    match catalog.and_then(|c| model::catalog_efforts(c, shown)) {
        Some([]) => None,
        Some(levels) => Some(levels.iter().map(|id| Level::of(id)).collect()),
        None => Some(EFFORTS.iter().map(|(id, ..)| Level::of(id)).collect()),
    }
}

/// The upper rows of Claude Code's list with 「その他のモデル」 last where there are others, and the others.
fn with_more(listed: model::Listed) -> (Vec<Choice>, Vec<Choice>) {
    let mut top = listed.top;
    if !listed.more.is_empty() {
        top.push(Choice {
            id: MORE.into(),
            name: i18n::text("composer-model-others").into(),
            default_on: None,
            note: None,
            now: false,
            default: false,
        });
    }
    (top, listed.more)
}

/// The id of the row of the model `id` in Claude Code's list `models` and `more`: the default's is that of the model it
/// stands for, where the list marks one ([`Choice::default`]).
fn row_of(id: &str, models: &[Choice], more: &[Choice]) -> String {
    let marked = || models.iter().chain(more).find(|m| m.default);
    match (id == "default").then(marked).flatten() {
        Some(model) => model.id.clone(),
        None => id.to_owned(),
    }
}

/// The buttons of `session`'s message box, with what is `picks`ed: none for an agent that neither is Claude Code nor
/// lists its own models. The models are Claude Code's `catalog` where there is one ([`catalog_of`]).
pub(super) fn pickers(
    machine: &MachineInfo,
    session: &SessionInfo,
    picks: &Picks,
    now: f64,
    catalog: Option<&[CatalogModel]>,
) -> Option<Pickers> {
    let agent = session.agent();
    let offers = |feature: &str| model::supports(&machine.features, feature) && machine.can_do(agent, feature);
    let own = machine
        .agents
        .get(agent)
        .map(|info| &info.models)
        .filter(|models| !models.is_empty());
    if let Some(own) = own {
        return Some(own_pickers(own, session, picks, offers));
    }
    if agent != CLAUDE {
        return None;
    }
    let catalog = catalog.filter(|c| !c.is_empty());
    // Claude Code's list says whether Fable can be picked, where there is one.
    let can_pick_fable = catalog.is_some() || machine.claude_subscription_type.as_deref() != Some("pro");
    let fable = Current::Model("fable".into());
    let current = model::current(&model_names(machine, catalog), session.model.as_deref()).map(|current| {
        if !can_pick_fable && current == fable {
            Current::Keep
        } else {
            current
        }
    });
    let api = api_connection(machine, session);
    let picked = picks.model.as_deref().filter(|m| {
        api.is_none()
            && *m != "default"
            && (can_pick_fable || *m != "fable")
            && catalog.is_none_or(|c| c.iter().any(|listed| listed.value == *m))
    });
    let (models, more) = match api {
        Some(api) => (model::api_choices(&api.model), Vec::new()),
        None if offers("model") => match catalog {
            Some(catalog) => with_more(model::catalog_choices(
                catalog,
                current.as_ref(),
                session.model.as_deref(),
                false,
            )),
            None => (
                model::claude_choices(
                    &machine.models,
                    machine.models_at,
                    now,
                    current.as_ref(),
                    session.model.as_deref(),
                    can_pick_fable,
                    picked,
                ),
                Vec::new(),
            ),
        },
        None => (Vec::new(), Vec::new()),
    };
    let current_id = match &current {
        Some(Current::Model(id)) => Some(row_of(id, &models, &more)),
        _ => None,
    };
    let listed = |id: &str| models.iter().chain(&more).find(|m| m.id == id);
    let shown = picked
        .map(str::to_owned)
        .or_else(|| current_id.clone().filter(|id| listed(id).is_some()))
        .unwrap_or_else(|| KEEP.into());
    let effort = picks.effort.clone().or_else(|| session.effort.clone());
    let model_to = picked.filter(|m| Some(*m) != current_id.as_deref());
    let effort_to = picks.effort.as_ref().filter(|e| Some(*e) != session.effort.as_ref());
    let model_name = listed(&shown).map(|m| m.name.clone());
    let effort_name = EFFORTS
        .iter()
        .find(|(id, ..)| Some(*id) == effort.as_deref())
        .map(|(_, name, _)| (*name).to_owned());
    let levels = effort_levels(catalog, &shown);
    Some(Pickers {
        model: shown,
        model_pending: model_to.is_some(),
        efforts: offers("effort").then_some(levels).flatten().map(|levels| Slider {
            levels,
            value: effort,
            current: session.effort.clone(),
        }),
        note: (model_to.is_some() || effort_to.is_some()).then(|| note(model_name, effort_name)),
        models,
        more,
        upper: Vec::new(),
        own: false,
        current: current_id,
        ultracode: None,
        tools: None,
        menu: false,
        cvp: None,
    })
}

/// The buttons of the session screen's message box (gasho-web's `Composer`, `views/session.tsx`): for Claude Code, its
/// models with the default among them, or marked on the model it stands for ([`model::session_choices`]), the one
/// picked or used shown (the default while that is not known), its effort levels, and Ultracode and Fast on the button
/// of the `tools` (the trial feature [`PROMPT_TOOLS`](gasho_gpui::state::PROMPT_TOOLS)), or else Ultracode in the
/// effort menu; for an agent that lists its own models, as in a chat. None for another agent, or one whose list did not
/// come through. An agent of either kind has the button of the tools too, where it has any
/// ([`super::trial::agent_tools`]).
pub(super) fn session_pickers(
    machine: &MachineInfo,
    session: &SessionInfo,
    picks: &Picks,
    now: f64,
    tools: bool,
    catalog: Option<&[CatalogModel]>,
) -> Option<Pickers> {
    let agent = session.agent();
    let offers = |feature: &str| model::supports(&machine.features, feature) && machine.can_do(agent, feature);
    let of_agent = if tools {
        super::trial::agent_tools(machine, session, picks)
    } else {
        Tools::default()
    };
    if let Some(own) = machine
        .agents
        .get(agent)
        .map(|info| &info.models)
        .filter(|models| !models.is_empty())
    {
        // The session screen's model button has no dot (gasho-web's `Composer` gives no `modelPending`).
        return Some(Pickers {
            model_pending: false,
            note: None,
            menu: true,
            tools: of_agent.offered(),
            ..own_pickers(own, session, picks, offers)
        });
    }
    if agent != CLAUDE {
        return of_agent.offered().map(Pickers::of_tools);
    }
    let catalog = catalog.filter(|c| !c.is_empty());
    // Claude Code's list says whether Fable can be picked, where there is one.
    let can_pick_fable = catalog.is_some() || machine.claude_subscription_type.as_deref() != Some("pro");
    let fable = Current::Model("fable".into());
    let current = model::current(&model_names(machine, catalog), session.model.as_deref()).map(|current| {
        if !can_pick_fable && current == fable {
            Current::Keep
        } else {
            current
        }
    });
    let api = api_connection(machine, session);
    let picked = picks.model.as_deref().filter(|m| {
        api.is_none()
            && (can_pick_fable || *m != "fable")
            && catalog.is_none_or(|c| c.iter().any(|listed| listed.value == *m))
    });
    let (models, more) = match api {
        Some(api) => (model::api_choices(&api.model), Vec::new()),
        None if offers("model") => match catalog {
            Some(catalog) => with_more(model::catalog_choices(
                catalog,
                current.as_ref(),
                session.model.as_deref(),
                true,
            )),
            None => (
                model::session_choices(
                    &machine.models,
                    machine.models_at,
                    now,
                    current.as_ref(),
                    session.model.as_deref(),
                    can_pick_fable,
                    picked,
                ),
                Vec::new(),
            ),
        },
        None => (Vec::new(), Vec::new()),
    };
    let current_id = match &current {
        Some(Current::Model(id)) => Some(row_of(id, &models, &more)),
        _ => None,
    };
    let shown = if api.is_some() {
        KEEP.into()
    } else {
        match (picked, &current) {
            (Some(id), _) => row_of(id, &models, &more),
            (None, Some(Current::Model(id))) => row_of(id, &models, &more),
            (None, Some(Current::Keep)) => KEEP.into(),
            (None, None) => row_of("default", &models, &more),
        }
    };
    let effort = picks.effort.clone().or_else(|| session.effort.clone());
    let efforts = offers("effort")
        .then(|| effort_levels(catalog, &shown))
        .flatten()
        .map(|levels| Slider {
            levels,
            value: effort,
            current: session.effort.clone(),
        });
    let ultracode = Switch {
        value: picks.ultracode.unwrap_or(session.ultracode),
        current: session.ultracode,
    };
    let (ultracode, tools) = if tools {
        let fast = Switch {
            value: picks.fast.unwrap_or(session.fast),
            current: session.fast,
        };
        let tools = Tools {
            ultracode: offers("ultracode").then_some(ultracode),
            fast: fast_offered(machine, session, &shown, catalog).then_some(fast),
            ..of_agent
        };
        (None, tools.offered())
    } else {
        ((efforts.is_some() && offers("ultracode")).then_some(ultracode), None)
    };
    Some(Pickers {
        // No dot on the session screen's model button (gasho-web's `Composer` gives no `modelPending`).
        model_pending: false,
        model: shown,
        efforts,
        note: None,
        models,
        more,
        upper: Vec::new(),
        own: false,
        current: current_id,
        ultracode,
        tools,
        menu: true,
        cvp: None,
    })
}

/// The id of the model of the session screen's list that the next message runs on: the one picked, else the one the
/// session uses ([`KEEP`] where the list does not have it), else the default; the model the default stands for where
/// the `catalog` has it, as the list shows it. [`KEEP`] for a session of an API connection, which runs its own.
pub(super) fn next_claude_model(
    machine: &MachineInfo,
    session: &SessionInfo,
    picks: &Picks,
    catalog: Option<&[CatalogModel]>,
) -> String {
    if api_connection(machine, session).is_some() {
        return KEEP.into();
    }
    let label = session.model.as_deref();
    let next = picks
        .model
        .clone()
        .unwrap_or_else(|| match model::current(&model_names(machine, catalog), label) {
            Some(Current::Model(id)) => id,
            Some(Current::Keep) => KEEP.into(),
            None => "default".into(),
        });
    match catalog.and_then(|c| model::catalog_default(c, label)) {
        Some(model) if next == "default" => model.to_owned(),
        _ => next,
    }
}

/// What the next message switches its session to (`session.input`), of a model and an effort level.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Switches {
    pub(super) model: Option<String>,
    pub(super) effort: Option<String>,
    /// For a session of an agent that lists its own models.
    pub(super) own: OwnSwitch,
}

/// What of `picks` the next message to `session` switches: only what differs from what it uses now. A session of an API
/// connection keeps its model.
pub(super) fn switches(machine: &MachineInfo, session: &SessionInfo, picks: &Picks) -> Switches {
    let catalog = catalog_of(machine, session);
    let names = model_names(machine, catalog);
    let model = picks.model.clone().filter(|id| {
        api_connection(machine, session).is_none() && model::switches(&names, session.model.as_deref(), id)
    });
    // Not an effort level that the model the next reply runs on does not take, by Claude Code's list.
    let next = next_claude_model(machine, session, picks, catalog);
    let takes = |level: &String| {
        (catalog.and_then(|catalog| model::catalog_efforts(catalog, &next))).is_none_or(|levels| levels.contains(level))
    };
    let effort = (picks.effort.clone()).filter(|level| {
        model::supports(&machine.features, "effort") && Some(level) != session.effort.as_ref() && takes(level)
    });
    // An agent that lists its own models switches among them instead.
    let own = (machine.agents.get(session.agent()))
        .map(|agent| &agent.models)
        .filter(|models| !models.is_empty())
        .map_or_else(OwnSwitch::default, |models| {
            let next = model::next_model(
                models,
                session,
                picks.agent_model.as_deref(),
                picks.agent_effort.as_deref(),
            );
            OwnSwitch::of(&next, session)
        });
    Switches { model, effort, own }
}

/// The API connection `session` runs with (gasho-web's `otherAccount(…)?.api`): its model is the only one offered, and
/// none of Claude Code's is switched to.
pub(super) fn api_connection<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a ApiConnection> {
    machine.session_account(session)?.api.as_ref()
}

/// Whether the session screen's box offers Claude Code's Fast for `session`, the model `shown` picked or used: where
/// the working server switches it and not on Sonnet or Haiku ([`model::fast_works`]), or, with Claude Code's
/// `catalog`, on a model it says has it ([`model::catalog_fast`]). What is picked is sent only then.
pub(super) fn fast_offered(
    machine: &MachineInfo,
    session: &SessionInfo,
    shown: &str,
    catalog: Option<&[CatalogModel]>,
) -> bool {
    let agent = session.agent();
    let works = match catalog.filter(|c| !c.is_empty()) {
        Some(catalog) => model::catalog_fast(catalog, shown, session.model.as_deref()),
        None => model::fast_works(&machine.models, shown, session.model.as_deref()),
    };
    agent == CLAUDE && model::supports(&machine.features, "fast") && machine.can_do(agent, "fast") && works
}

/// The buttons of a session of an agent that lists its own models (Codex's, Antigravity's): those models, and the
/// effort levels of the one the next reply runs on (gasho-web's `ownModelOptions`, `nextModel`).
fn own_pickers(
    own: &[gasho_gpui::state::AgentModel],
    session: &SessionInfo,
    picks: &Picks,
    offers: impl Fn(&str) -> bool,
) -> Pickers {
    let next = model::next_model(
        own,
        session,
        picks.agent_model.as_deref(),
        picks.agent_effort.as_deref(),
    );
    let models = if offers("model") {
        model::own_choices(own, session.model.as_deref())
    } else {
        Vec::new()
    };
    // The session's own comes first where its model does not list it.
    let levels: Vec<Level> = next
        .efforts
        .iter()
        .filter(|efforts| !efforts.is_empty())
        .flat_map(|efforts| {
            let unlisted = next.effort.iter().filter(|e| !efforts.contains(e));
            unlisted.chain(efforts.iter()).map(|id| Level::of(id))
        })
        .collect();
    let switch = OwnSwitch::of(&next, session);
    let model_name = models
        .iter()
        .find(|m| Some(&m.id) == next.model.as_ref())
        .map(|m| m.name.clone())
        .or_else(|| next.model.clone());
    let effort_name = levels
        .iter()
        .find(|l| Some(&l.id) == next.effort.as_ref())
        .map(|l| l.name.clone())
        .or_else(|| next.effort.clone());
    Pickers {
        model: next.model.clone().unwrap_or_default(),
        model_pending: switch.model.is_some(),
        efforts: (offers("effort") && !levels.is_empty()).then(|| Slider {
            levels,
            value: next.effort.clone(),
            current: session.agent_effort.clone(),
        }),
        note: (!switch.is_empty()).then(|| note(model_name, effort_name)),
        models,
        more: Vec::new(),
        upper: Vec::new(),
        own: true,
        current: session.model.clone(),
        ultracode: None,
        tools: None,
        menu: false,
        cvp: None,
    }
}

fn note(model: Option<String>, effort: Option<String>) -> String {
    let names = i18n::dotted([model, effort].into_iter().flatten().filter(|n| !n.is_empty()));
    i18n::text_with("composer-switches-on-send-to", [("names", names.into())])
}

/// What the keys need of the buttons: the focus they take, and the row of their open list that is lit, and how far
/// that list is scrolled.
#[derive(Clone, Copy)]
pub(super) struct Keys<'a> {
    pub(super) focus: &'a ToolbarFocus,
    pub(super) active: Option<usize>,
    pub(super) scroll: &'a ScrollHandle,
}

/// The names on the buttons, which a row with no room for them cuts ([`Row`]).
#[derive(Default)]
pub(super) struct Names {
    /// The window has room for longer ones.
    wide: bool,
    model: Name,
    effort: Name,
}

impl Names {
    pub(super) fn new(wide: bool) -> Self {
        Self {
            wide,
            ..Self::default()
        }
    }
}

/// The buttons [`render`] draws of `pickers`, in `row`, the names on them cut there where it has no room for them.
pub(super) fn in_row(row: Row, pickers: &Pickers, buttons: Vec<AnyElement>, names: &Names) -> Row {
    /// What is left of the model's name before the effort level is cut, too.
    const MODEL: f32 = 40.;

    let mut buttons = buttons.into_iter();
    let mut row = row;
    if !pickers.models.is_empty()
        && let Some(model) = buttons.next()
    {
        // Its paddings, and its chevron 6px after its name.
        row = row.named(model, &names.model, 12. + 6. + 14. + 8., MODEL);
    }
    if pickers.efforts.is_some()
        && let Some(effort) = buttons.next()
    {
        // The gauge 6px before the level, and ultracode's icon and the chevron 6px after it.
        let ultracode = pickers.menu && pickers.ultracode.is_some_and(|switch| switch.value);
        let after = f32::from(u8::from(ultracode) + u8::from(names.wide));
        let beside = side(names.wide) * 2. + 16. + 6. + after * (6. + 14.);
        row = row.named(effort, &names.effort, beside, 0.);
    }
    row.children(buttons)
}

/// The buttons, as gasho-web's `ModelPicker` (`components/ui/prompt-input.tsx`) and `EffortSlider` draw them: lower
/// and narrower where the window is not `wide` (Tailwind's `sm:`).
pub(super) fn render(
    pickers: &Pickers,
    enabled: bool,
    popover: Option<Popover>,
    names: &Names,
    keys: Keys<'_>,
    on: &Listeners<Root>,
) -> Vec<AnyElement> {
    let wide = names.wide;
    let mut buttons = Vec::new();
    if !pickers.models.is_empty() {
        let open = popover == Some(Popover::Model);
        let shown = pickers.choice(&pickers.model).or(pickers.models.first());
        let (name, cvp) = shown.map(|m| cvp_name(m, pickers.cvp.as_ref())).unwrap_or_default();
        let tip = cvp.map(cvp_tip);
        let pending = pickers.model_pending;
        let model = names.model.clone();
        buttons.push(
            div()
                .relative()
                .child(
                    // Not lit while its list is open: gasho-web's `ModelPicker` lights its chevron alone.
                    button("pick-model", enabled, false, wide, true, (12., 8.), &keys.focus.model)
                        .on_click(
                            on.listener(|this: &mut Root, event: &ClickEvent, window: &mut Window, cx| {
                                // Enter and Space are the window's keys ([`Root::toolbar_key`]).
                                if !event.is_keyboard() {
                                    this.toggle_list(Popover::Model, false, window, cx)
                                }
                            }),
                        )
                        .content(move |state| {
                            let mut content = vec![
                                div()
                                    .id("pick-model-name")
                                    .max_w(model.at_most(if wide { 152. } else { 112. }))
                                    .truncate()
                                    .when_some(tip, |b, tip| b.tooltip(super::tooltip::text(tip)))
                                    .child(name)
                                    .into_any_element(),
                                model_chevron(open, state.ink).into_any_element(),
                            ];
                            if pending {
                                content.push(pending_dot().into_any_element());
                            }
                            content
                        }),
                )
                .child(model_list(pickers, open, wide, keys, on))
                .into_any_element(),
        );
    }
    if let Some(slider) = pickers.efforts.as_ref().filter(|_| pickers.menu) {
        buttons.push(effort_menu_button(
            pickers,
            slider,
            enabled,
            popover == Some(Popover::Effort),
            names,
            keys,
            on,
        ));
    } else if let Some(slider) = &pickers.efforts {
        let open = popover == Some(Popover::EffortSlider);
        let pending = slider.pending();
        let level = slider
            .selected()
            .map_or_else(|| "Effort".to_owned(), |level| level.name.clone());
        let effort = names.effort.clone();
        buttons.push(
            div()
                .relative()
                .child(
                    // gasho-web's `EffortPicker`, which does not shrink.
                    tipped(
                        "pick-effort-tip",
                        if pending {
                            i18n::text("composer-switches-on-send")
                        } else {
                            "Effort".into()
                        },
                        button(
                            "pick-effort",
                            enabled,
                            open,
                            wide,
                            false,
                            (side(wide), side(wide)),
                            &keys.focus.effort,
                        )
                        .on_click(
                            on.listener(|this: &mut Root, event: &ClickEvent, window: &mut Window, cx| {
                                if !event.is_keyboard() {
                                    this.toggle_effort_slider(window, cx)
                                }
                            }),
                        )
                        .content(move |state| {
                            let mut content = vec![icon("gauge", 16., state.ink).into_any_element()];
                            content.extend(effort.cut(level));
                            if wide {
                                content.push(icon("chevron-down", 14., state.ink).into_any_element());
                            }
                            if pending {
                                content.push(pending_dot().into_any_element());
                            }
                            content
                        }),
                    ),
                )
                .when(open, |b| b.child(effort_slider::render(slider, pickers.change(), on)))
                .into_any_element(),
        );
    }
    if let Some(tools) = pickers.tools {
        buttons.push(tools_button(
            tools,
            enabled,
            popover == Some(Popover::Tools),
            wide,
            keys,
            on,
        ));
    }
    buttons
}

/// The button of the tools right of the effort level, and its menu (gasho-web's `ToolsPicker`): the sliders, with the
/// icon of each tool that is on, and the dot while any differs from what the session uses. A window that is not `wide`
/// has no room for more than two icons: one, and how many more are on.
fn tools_button(
    tools: Tools,
    enabled: bool,
    open: bool,
    wide: bool,
    keys: Keys<'_>,
    on: &Listeners<Root>,
) -> AnyElement {
    let title = tools.title();
    let mut lit: Vec<_> = tools
        .rows()
        .filter(|(_, switch)| switch.value)
        .map(|(tool, _)| (tool, tool.colors().0))
        .collect();
    let more = if wide || lit.len() <= 2 { 0 } else { lit.len() - 1 };
    if more > 0 {
        // Plan is always seen: some agents do nothing but plan until it is turned off.
        lit.sort_by_key(|(tool, _)| *tool != Tool::Plan);
        lit.truncate(1);
    }
    let pending = tools.pending();
    div()
        .relative()
        .child(
            tipped(
                "pick-tools-tip",
                title.clone(),
                button(
                    "pick-tools",
                    enabled,
                    open,
                    wide,
                    false,
                    (side(wide), side(wide)),
                    &keys.focus.tools,
                )
                .on_click(
                    on.listener(|this: &mut Root, event: &ClickEvent, window: &mut Window, cx| {
                        if !event.is_keyboard() {
                            this.toggle_list(Popover::Tools, false, window, cx)
                        }
                    }),
                )
                .content(move |state| {
                    let mut content = vec![icon("sliders-horizontal", 16., state.ink).into_any_element()];
                    content.extend(lit.into_iter().map(|(tool, color)| {
                        icon(tool.icon(), 14., rgb(color))
                            .debug_selector(move || format!("pick-tools-{}", tool.id()))
                            .into_any_element()
                    }));
                    if more > 0 {
                        content.push(format!("+{more}").into_any_element());
                    }
                    if wide {
                        content.push(icon("chevron-down", 14., state.ink).into_any_element());
                    }
                    if pending {
                        content.push(pending_dot().into_any_element());
                    }
                    content
                }),
            )
            // Its icons say nothing to assistive technology.
            .role(Role::Button)
            .aria_label(title)
            .aria_expanded(open),
        )
        .when(open, |b| b.child(tools_menu(tools, keys, on)))
        .into_any_element()
}

/// The menu of the tools by its button, as the effort menu but wider (`w-72 p-1.5 text-sm`): the title ツール, and
/// a switch of each tool, which keeps the menu open: the orchestration's under a line, where any is over it.
fn tools_menu(tools: Tools, keys: Keys<'_>, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let rows = tools.rows().enumerate().map(|(i, (tool, switch))| {
        let row = tool_row(tool, switch, i, keys.active == Some(i), on);
        if tool != Tool::Orchestration || i == 0 {
            return row.into_any_element();
        }
        // The line is in the row's own child: the keys scroll to the children by their number.
        div()
            .child(
                div()
                    .debug_selector(|| "tools-line".into())
                    .mx_1()
                    .my(px(6.))
                    .h(px(1.))
                    .bg(overlay(0x14)),
            )
            .child(row)
            .into_any_element()
    });
    let rows = std::iter::once(menu_title(i18n::text("composer-tools-heading")).into_any_element())
        .chain(rows)
        .collect();
    // `w-72` inside its ring, drawn outside it: the border here is inside.
    AnchoredList::new("tools-picker", Side::Over, 288. + 2., keys.scroll, rows)
        .on_mouse_down_out(on.listener(|this: &mut Root, _, _, cx| this.dismiss_popover(cx)))
}

/// The title of a menu of the toolbar (`text-[12px] text-neutral-500`).
fn menu_title(title: Cow<'static, str>) -> impl IntoElement {
    div()
        .px(px(10.))
        .pt_1()
        .pb(px(6.))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(SUBTLE_FG())
        .child(title)
}

/// The item of `tool`, the `row`th of its menu, which itself is the checkbox (gasho-web's `DropdownMenu.CheckboxItem`):
/// its icon, its name with what it does under it, and the switch. It keeps the menu open.
fn tool_row(tool: Tool, switch: Switch, row: usize, lit: bool, on: &Listeners<Root>) -> gpui::Stateful<gpui::Div> {
    let now = switch.current;
    let icon_color = tool.colors().0;
    menu_item((tool.id(), row), lit, on)
        .debug_selector(move || format!("{}-row", tool.id()))
        .child(icon(
            tool.icon(),
            16.,
            if switch.value { rgb(icon_color) } else { SUBTLE_FG() },
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(menu_name(tool.name().into()))
                .children(tool.about().map(|about| menu_description(about.into()))),
        )
        .child(switch_look(tool, switch.value))
        .role(Role::MenuItemCheckBox)
        .aria_label(tool.name())
        .aria_toggled(switch.value.into())
        .on_click(on.listener(move |this: &mut Root, _: &ClickEvent, _, cx| this.toggle_prompt_tool(tool, now, cx)))
}

/// The session screen's effort button and its menu (gasho-web's `EffortPicker`): the level picked, with the Workflow
/// icon while ultracode is on, and the dot while either differs from what the session uses.
fn effort_menu_button(
    pickers: &Pickers,
    slider: &Slider,
    enabled: bool,
    open: bool,
    names: &Names,
    keys: Keys<'_>,
    on: &Listeners<Root>,
) -> AnyElement {
    let (wide, effort) = (names.wide, names.effort.clone());
    let ultra_on = pickers.ultracode.is_some_and(|u| u.value);
    let pending = slider.pending() || pickers.ultracode.is_some_and(Switch::pending);
    let title = if pending {
        i18n::text("composer-switches-on-send")
    } else if pickers.ultracode.is_some() {
        i18n::text("composer-effort-and-ultracode")
    } else {
        "Effort".into()
    };
    let level = slider
        .selected()
        .map_or_else(|| "Effort".to_owned(), |level| level.name.clone());
    div()
        .relative()
        .child(tipped(
            "pick-effort-tip",
            title,
            button(
                "pick-effort",
                enabled,
                open,
                wide,
                false,
                (side(wide), side(wide)),
                &keys.focus.effort,
            )
            .on_click(
                on.listener(|this: &mut Root, event: &ClickEvent, window: &mut Window, cx| {
                    if !event.is_keyboard() {
                        this.toggle_list(Popover::Effort, false, window, cx)
                    }
                }),
            )
            .content(move |state| {
                let mut content = vec![icon("gauge", 16., state.ink).into_any_element()];
                content.extend(effort.cut(level));
                if ultra_on {
                    content.push(icon("workflow", 14., rgb(VIOLET_300)).into_any_element());
                }
                if wide {
                    content.push(icon("chevron-down", 14., state.ink).into_any_element());
                }
                if pending {
                    content.push(pending_dot().into_any_element());
                }
                content
            }),
        ))
        .when(open, |b| b.child(effort_menu(pickers, slider, keys, on)))
        .into_any_element()
}

/// The effort menu by its button (gasho-web's `EffortPicker`'s `DropdownMenu.Content`, `w-64 p-1.5 text-sm`, its
/// `ring-1` outside those 256px, as wide inside its border here): the title Effort, the names of the levels with a check
/// on the one picked, and ultracode under a line, which keeps the menu open.
fn effort_menu(pickers: &Pickers, slider: &Slider, keys: Keys<'_>, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let active = keys.active;
    let levels = slider.levels.iter().enumerate().map(|(i, level)| {
        let pick = pickers.pick_effort(level.id.clone());
        let picked = slider.value.as_ref() == Some(&level.id);
        menu_item(("effort", i), active == Some(i), on)
            .debug_selector(move || format!("effort-row-{i}"))
            .child(menu_name(level.name.clone()).flex_1())
            .when(picked, |b| b.child(icon("check", 16., rgb(MENU_FG))))
            .on_click(
                on.listener(move |this: &mut Root, _: &ClickEvent, window: &mut Window, cx| {
                    this.pick_in_list(pick.clone(), window, cx)
                }),
            )
            .into_any_element()
    });
    let ultracode_row = slider.levels.len();
    let ultracode = pickers.ultracode.map(|u| {
        div()
            .w_full()
            .child(div().mx_1().my(px(6.)).h(px(1.)).bg(overlay(0x14)))
            // Stays open: the effort level can be picked after it.
            .child(tool_row(
                Tool::Ultracode,
                u,
                ultracode_row,
                active == Some(ultracode_row),
                on,
            ))
            .into_any_element()
    });
    let rows = std::iter::once(menu_title("Effort".into()).into_any_element())
        .chain(levels)
        .chain(ultracode)
        .collect();
    // `w-64` inside its ring, drawn outside it: the border here is inside.
    AnchoredList::new("effort-picker", Side::Over, 256. + 2., keys.scroll, rows)
        .on_mouse_down_out(on.listener(|this: &mut Root, _, _, cx| this.dismiss_popover(cx)))
}

/// The text of the menu's names (`text-neutral-100`).
const MENU_FG: Shade = Shade::new(0xf5f5f5, 0x171717);

/// The ring of a button of the toolbar that the keyboard brought the focus to (`focusRing`, the effort button's
/// `focus-visible:ring-white/40`).
pub(super) fn ring_white() -> gpui::Rgba {
    overlay(0x66)
}

/// An item of the effort menu (gasho-web's `ITEM`): lit while the keys or the pointer are on it
/// (`data-[highlighted]:bg-white/[0.06]`). Its id's number is its row among the menu's items.
pub(super) fn menu_item(id: (&'static str, usize), lit: bool, on: &Listeners<Root>) -> gpui::Stateful<gpui::Div> {
    let row = id.1;
    div()
        .id(id)
        .w_full()
        .flex()
        .items_center()
        .gap_2()
        .rounded(px(12.))
        .px(px(10.))
        .py_2()
        .when(lit, |b| b.bg(overlay(0x0f)))
        .on_hover(on.listener(move |this: &mut Root, hovered: &bool, _, cx| this.hover_list_row(row, *hovered, cx)))
}

pub(super) fn menu_name(name: String) -> gpui::Div {
    div()
        .min_w_0()
        .truncate()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(MENU_FG))
        .child(name)
}

/// What an item does (`text-[12px] text-neutral-500`, at the menu's line height for `text-sm`).
pub(super) fn menu_description(text: SharedString) -> impl IntoElement {
    div()
        .text_size(px(12.))
        .line_height(px(12. * 20. / 14.))
        .text_color(SUBTLE_ON_GRAY())
        .child(text)
}

/// A switch drawn in a tool's item, which itself is the checkbox (gasho-web's `SwitchLook`): a track 36 by 20 with 2
/// inside it, of the tool's `color` while on, and a knob 16 across that slides 16 to the right (both `duration-150`).
/// Each tool's switch moves on its own.
fn switch_look(tool: Tool, on: bool) -> impl IntoElement {
    let color = tool.colors().1;
    div()
        .flex_none()
        .w(px(36.))
        .h(px(20.))
        .child(div().size_full().relative().rounded_full().with_transition(
            match tool {
                Tool::Ultracode => "ultracode-switch",
                Tool::Fast => "fast-switch",
                Tool::Plan => "plan-switch",
                Tool::Goal => "goal-switch",
                Tool::Simplify => "simplify-switch",
                Tool::Orchestration => "orchestration-switch",
            },
            if on { 1. } else { 0. },
            Tween::TRANSITION,
            move |track, along| {
                track
                    .bg(super::anim::mix_oklab(overlay(0x1f).into(), rgb(color).into(), along))
                    .child(
                        div()
                            .absolute()
                            .top(px(2.))
                            .left(px(2. + 16. * along))
                            .size(px(16.))
                            .rounded_full()
                            .bg(rgb(0xffffff))
                            .shadow(TwShadow::Sm.layers()),
                    )
            },
        ))
}

/// The room at each side of a button that holds an icon and a name, `px-2.5` where the window is `wide` (`sm:`).
fn side(wide: bool) -> f32 {
    if wide { 10. } else { 8. }
}

/// A button of the message box (gasho-web's `softBtn`), egpui's [`PromptToolButton`]: gray, lit under the pointer, and
/// while what it opens is `open`; shrinking while pressed where it `shrinks` (`active:scale-[0.94]`). `padding` is the
/// room before and after what it holds, which the caller gives with [`PromptToolButton::content`]. The keys are the
/// window's ([`Root::toolbar_key`]), which the caller leaves [`ClickEvent`]s of a key out for.
fn button(
    id: &'static str,
    enabled: bool,
    open: bool,
    wide: bool,
    shrinks: bool,
    padding: (f32, f32),
    focus: &FocusHandle,
) -> PromptToolButton {
    PromptToolButton::new(id)
        .disabled(!enabled)
        .lit(open)
        .focus_handle(focus)
        .colors(|c| {
            c.ground = overlay(0x12).into();
            c.ink = SUBTLE_FG().into();
            c.ink_active = NEUTRAL_100().into();
            c.ring = ring_white().into();
            c.outline = None;
        })
        .metrics(move |m| {
            m.height = px(if wide { 36. } else { 40. });
            m.radius = Some(px(12.));
            m.padding_left = px(padding.0);
            m.padding_right = px(padding.1);
            m.gap = px(6.);
            m.text_size = Some(px(13.));
            m.font_weight = Some(FontWeight::MEDIUM);
            m.press_scale = shrinks.then_some(0.94);
        })
        .selectors(move |s| s.button = Some(id.into()))
}

/// `button` with the words that say what it does by the pointer once it rests on it.
fn tipped(id: &'static str, tip: impl Into<SharedString>, button: impl IntoElement) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .tooltip(super::tooltip::text(tip))
        .child(button)
}

/// A row of the model list.
#[derive(Clone, Debug, PartialEq)]
struct ModelRow {
    kind: RowKind,
    name: String,
    /// Under the name: that the model of an API connection cannot be switched, or on 「その他のモデル」, the one of its
    /// models that is picked.
    note: Option<String>,
    /// The default stands for it: it has the badge 「既定」.
    default: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowKind {
    Model {
        picked: bool,
    },
    /// 「その他のモデル」 ([`MORE`]).
    More,
    /// 戻る ([`BACK`]).
    Back,
}

/// The rows of the list, as `pickers.models` has them.
fn model_rows(pickers: &Pickers) -> Vec<ModelRow> {
    let behind = pickers.more.iter().find(|m| m.id == pickers.model);
    (pickers.models.iter())
        .zip(row_names(pickers))
        .map(|(m, name)| {
            let (kind, note) = match m.id.as_str() {
                MORE => (RowKind::More, behind.map(|b| cvp_name(b, pickers.cvp.as_ref()).0)),
                BACK => (RowKind::Back, None),
                id => (
                    RowKind::Model {
                        picked: id == pickers.model,
                    },
                    m.note.clone(),
                ),
            };
            ModelRow {
                kind,
                name,
                note,
                default: m.default,
            }
        })
        .collect()
}

/// The model list by its button (gasho-web's `ModelPicker`): it holds no focus nor keys, which are the window's
/// ([`Root::toolbar_key`]).
fn model_list(pickers: &Pickers, open: bool, wide: bool, keys: Keys<'_>, on: &Listeners<Root>) -> ModelList {
    ModelList {
        open,
        rows: model_rows(pickers),
        picks: pickers.models.iter().map(|m| pickers.pick_model(&m.id)).collect(),
        lit: keys.active,
        width: if wide { 320. } else { 288. },
        scroll: keys.scroll.clone(),
        on: on.clone(),
    }
}

/// What [`model_list`] draws: it comes and goes as gasho-web's `motion.div`, and goes with the rows it had last.
#[derive(IntoElement)]
struct ModelList {
    open: bool,
    rows: Vec<ModelRow>,
    picks: Vec<Pick>,
    lit: Option<usize>,
    width: f32,
    scroll: ScrollHandle,
    on: Listeners<Root>,
}

/// `transition={{ duration: 0.16, ease: EASE_OUT }}` of the list coming, and `{ duration: 0.12 }` of it going.
const LIST_ENTER: Tween = Tween::new(160, ease::WEB_EASE_OUT);
const LIST_EXIT: Tween = Tween::new(120, ease::FRAMER_EASE_IN_OUT);

impl ModelList {
    /// How it is drawn `shown` of the way in: from 0.96 of its size and 6px nearer to its button, and out to 0.97 of
    /// its size. Where the OS asks for less motion, it only fades.
    fn look(&self, shown: f32, still: bool) -> Look {
        let shown = shown.clamp(0., 1.);
        let from = if self.open { 0.96 } else { 0.97 };
        Look {
            opacity: shown,
            scale: if still { 1. } else { from + (1. - from) * shown },
            nearer: if still || !self.open { 0. } else { 6. * (1. - shown) },
        }
    }
}

impl RenderOnce for ModelList {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let last = window.use_keyed_state("model-list-last", cx, |_, _| (Vec::new(), None));
        let (to, tween) = if self.open { (1., LIST_ENTER) } else { (0., LIST_EXIT) };
        let shown = animate_from(
            window,
            cx,
            "model-list-shown",
            0.,
            to,
            egpui::motion::Tween::from(tween),
        );
        if self.open {
            let now = (self.rows.clone(), self.lit);
            last.update(cx, |last, _| *last = now);
        } else if shown <= 0. {
            return gpui::Empty.into_any_element();
        } else {
            (self.rows, self.lit) = last.read(cx).clone();
        }
        let look = self.look(shown, motion_reduced(cx));
        let (picks, on, lit) = (self.picks, self.on, self.lit);
        let rows = (self.rows.into_iter().enumerate())
            .map(|(i, row)| {
                let pick = picks.get(i).filter(|_| self.open).cloned();
                model_row(row, i, lit == Some(i), &on)
                    .when_some(pick, |b, pick| {
                        b.on_click(
                            on.listener(move |this: &mut Root, _: &ClickEvent, window: &mut Window, cx| {
                                this.pick_in_list(pick.clone(), window, cx)
                            }),
                        )
                    })
                    .into_any_element()
            })
            .collect();
        AnchoredList::new("model-picker", Side::Roomier, self.width, &self.scroll, rows)
            .look(look)
            .on_mouse_down_out(on.listener(|this: &mut Root, _, _, cx| this.dismiss_popover(cx)))
            .into_any_element()
    }
}

/// The `at`th row of the model list: its name, with 「既定」 on the model the default stands for, its note, and a check
/// on the one picked; a › on 「その他のモデル」, and on 戻る a ‹ and its name alone, gray. A row with nothing under its
/// name is lower.
fn model_row(row: ModelRow, at: usize, lit: bool, on: &Listeners<Root>) -> gpui::Stateful<gpui::Div> {
    let ModelRow {
        kind,
        name,
        note,
        default,
    } = row;
    let back = kind == RowKind::Back;
    let mark = |what: &'static str, name: &'static str, ink: Hsla| {
        div()
            .debug_selector(move || format!("model-{what}-{at}"))
            .flex_none()
            .size(px(16.))
            .child(icon(name, 16., ink))
    };
    let gray: Hsla = SUBTLE_ON_GRAY().into();
    let ink: Hsla = NEUTRAL_100().into();
    watch_pointer(div())
        .id(("model-row", at))
        .debug_selector(move || format!("model-row-{at}"))
        .w_full()
        .min_h(px(if note.is_none() { 40. } else { 48. }))
        .flex()
        .items_center()
        .gap_3()
        .rounded(px(12.))
        .px_3()
        .py_2()
        .cursor_pointer()
        .when(lit, |b| b.bg(overlay(0x12)))
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(on.listener(move |this: &mut Root, hovered: &bool, _, cx| this.hover_list_row(at, *hovered, cx)))
        // The keys stay the window's.
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .when(back, |b| b.child(mark("back", "chevron-left", gray)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.5))
                                .line_height(relative(1.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if back { gray } else { ink })
                                .child(name),
                        )
                        .when(default, |b| {
                            b.child(default_badge().debug_selector(move || format!("model-default-{at}")))
                        }),
                )
                .when_some(note, |b, note| {
                    let selector = format!("model-note-{at}-{note}");
                    b.child(
                        div()
                            .debug_selector(move || selector)
                            .mt(px(2.))
                            .text_size(px(12.))
                            .line_height(relative(1.375))
                            .text_color(gray)
                            .child(note),
                    )
                }),
        )
        .when(kind == RowKind::Model { picked: true }, |b| {
            b.child(mark("check", "check", ink))
        })
        .when(kind == RowKind::More, |b| b.child(mark("more", "chevron-right", gray)))
}

/// The badge 「既定」 after the name of the model the default stands for.
pub(super) fn default_badge() -> gpui::Div {
    div()
        .flex_none()
        .rounded_full()
        .bg(overlay(0x14))
        .px(px(6.))
        .py(px(1.))
        .text_size(px(10.5))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(SUBTLE_ON_GRAY())
        .child(i18n::text("common-default"))
}

/// A model's name in the list or on the button, with 「CVP」 after the model while the session runs in the program
/// and the program reaches the model ([`cvp_model_label`]), and the state that says why: the default's own row by the
/// model it runs ("既定（Sonnet 5.5 CVP）"), none where that is not known ("既定").
fn cvp_name<'a>(model: &Choice, cvp: Option<&'a SessionCvp>) -> (String, Option<&'a SessionCvp>) {
    match &model.default_on {
        Some(on) => (
            model::default_name(Some(&cvp_model_label(on.as_str(), cvp))),
            model_cvp(on, cvp),
        ),
        None => (cvp_model_label(model.name.as_str(), cvp), model_cvp(&model.name, cvp)),
    }
}

/// The names of the models in the list, as on the button ([`cvp_name`]).
fn row_names(pickers: &Pickers) -> Vec<String> {
    (pickers.models.iter())
        .map(|m| cvp_name(m, pickers.cvp.as_ref()).0)
        .collect()
}

/// The model button's chevron, in the button's color `ink`, which turns up while the list is open (`rotate-180`,
/// `duration-200`).
fn model_chevron(open: bool, ink: Hsla) -> impl IntoElement {
    icon("chevron-down", 14., ink).with_transition(
        "chat-model-chevron",
        if open { 0.5 } else { 0. },
        Tween::TRANSITION.lasting(200),
        |icon, turned| icon.with_transformation(Transformation::rotate(percentage(turned))),
    )
}

/// The dot on a button whose pick differs from what the session uses now (gasho-web's `PendingDot`).
fn pending_dot() -> impl IntoElement {
    div()
        .debug_selector(|| "pending-dot".into())
        .absolute()
        .top(px(6.))
        .right(px(4.))
        .size(px(6.))
        .rounded_full()
        .bg(rgb(AMBER_400))
}

/// A catalog of Claude Code with Opus 4.8 and Mythos 5.2 among the other models, for the window tests of Gasho Canary
/// (model-catalog).
#[cfg(all(test, target_os = "linux", feature = "canary"))]
pub(super) fn catalog_json() -> serde_json::Value {
    serde_json::json!([
        {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)",
         "effortLevels": ["low", "medium", "high", "xhigh", "max"], "fast": true},
        {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5",
         "effortLevels": ["low", "medium", "high", "xhigh", "max"], "fast": true},
        {"value": "sonnet", "displayName": "Sonnet 5.5", "effortLevels": ["low", "medium", "high"]},
        {"value": "claude-opus-4-8", "displayName": "Opus 4.8", "overflow": true,
         "effortLevels": ["low", "medium", "high", "max"]},
        {"value": "claude-mythos-5-2", "displayName": "Mythos 5.2", "overflow": true,
         "effortLevels": ["low", "medium", "high", "xhigh", "max"]}
    ])
}

#[cfg(test)]
mod tests {
    use gasho_gpui::state::{CatalogModel, ModelOption, SessionProfile};
    use serde_json::json;

    use super::*;

    /// A working server whose Claude Code switches the model, the effort level, ultracode and Fast, with /model's names.
    fn machine() -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "features": ["model", "effort", "ultracode", "fast", "files"],
            "models": [
                {"id": "default", "name": "Sonnet 5.5"}, {"id": "opus", "name": "Opus 5.5"},
                {"id": "sonnet", "name": "Sonnet 5.5"}, {"id": "haiku", "name": "Haiku 4.5"}
            ]
        }))
        .unwrap()
    }

    fn chat(model: &str, effort: Option<&str>) -> SessionInfo {
        SessionInfo {
            profile: Some(SessionProfile::Chat),
            model: Some(model.into()),
            effort: effort.map(Into::into),
            ..SessionInfo::default()
        }
    }

    /// The ids of `choices`, the one used now with a "*".
    fn ids(choices: &[Choice]) -> Vec<String> {
        choices
            .iter()
            .map(|c| if c.now { format!("{}*", c.id) } else { c.id.clone() })
            .collect()
    }

    /// The ids of the models with the badge 「既定」, among the upper rows or the other models.
    fn badged(p: &Pickers) -> Vec<&str> {
        let models = p.models.iter().chain(&p.more);
        models.filter(|c| c.default).map(|c| c.id.as_str()).collect()
    }

    fn names(slider: &Slider) -> Vec<&str> {
        slider.levels.iter().map(|level| level.name.as_str()).collect()
    }

    #[test]
    fn a_chat_of_claude_code_picks_among_its_models_and_effort_levels_and_says_what_it_switches_when_sending() {
        let m = machine();
        let s = chat("Opus 5.5", Some("high"));
        let p = pickers(&m, &s, &Picks::default(), 0., None).unwrap();
        assert_eq!(ids(&p.models), ["opus*", "sonnet", "haiku"]);
        assert_eq!(
            (p.model.as_str(), p.model_pending, p.note.as_deref()),
            ("opus", false, None)
        );
        let efforts = p.efforts.as_ref().unwrap();
        assert_eq!(names(efforts), ["Low", "Medium", "High", "xHigh", "Max"]);
        assert_eq!(efforts.value.as_deref(), Some("high"));
        assert!(!efforts.pending());
        // What the session uses already is no pick.
        assert_eq!(p.pick_model("opus"), Pick::Model(None));
        assert_eq!(p.pick_model(KEEP), Pick::Model(None));
        assert_eq!(p.pick_model("sonnet"), Pick::Model(Some("sonnet".into())));
        assert_eq!(p.pick_effort("max".into()), Pick::Effort("max".into()));

        let picked = Picks {
            model: Some("sonnet".into()),
            effort: Some("max".into()),
            ..Picks::default()
        };
        let p = pickers(&m, &s, &picked, 0., None).unwrap();
        assert_eq!((p.model.as_str(), p.model_pending), ("sonnet", true));
        assert!(p.efforts.as_ref().unwrap().pending());
        assert_eq!(p.note.as_deref(), Some("送るときに Sonnet 5.5・Max に切り替えます"));
        // The effort level alone: the note names the model it stays on.
        let effort = Picks {
            effort: Some("max".into()),
            ..Picks::default()
        };
        let p = pickers(&m, &s, &effort, 0., None).unwrap();
        assert!(!p.model_pending);
        assert_eq!(p.note.as_deref(), Some("送るときに Opus 5.5・Max に切り替えます"));
    }

    #[test]
    fn the_buttons_are_of_what_the_working_server_switches_and_fable_only_where_it_can_be_picked() {
        let mut m = machine();
        m.features = vec!["model".into()];
        let p = pickers(&m, &chat("Opus 5.5", None), &Picks::default(), 0., None).unwrap();
        assert!(p.efforts.is_none());
        assert!(!p.models.is_empty());
        m.features = vec!["effort".into()];
        let p = pickers(&m, &chat("Opus 5.5", None), &Picks::default(), 0., None).unwrap();
        assert!(p.models.is_empty());
        assert!(p.efforts.is_some());

        // On Pro, Fable is none of the models: a session on it keeps it.
        let mut pro = machine();
        pro.models.push(ModelOption {
            id: "fable".into(),
            name: "Fable 5".into(),
        });
        pro.claude_subscription_type = Some("pro".into());
        let p = pickers(&pro, &chat("Fable 5", None), &Picks::default(), 0., None).unwrap();
        assert_eq!(
            ids(&p.models),
            [format!("{KEEP}*"), "opus".into(), "sonnet".into(), "haiku".into()]
        );
        assert_eq!(p.models[0].name, "Fable 5");
        assert_eq!(p.model, KEEP);
        pro.claude_subscription_type = Some("max".into());
        let p = pickers(&pro, &chat("Fable 5", None), &Picks::default(), 0., None).unwrap();
        assert_eq!(ids(&p.models), ["opus", "fable*", "sonnet", "haiku"]);

        // An agent other than Claude Code that lists no models of its own has none.
        let codex = SessionInfo {
            agent: Some("codex".into()),
            ..chat("gpt-6", None)
        };
        assert_eq!(pickers(&machine(), &codex, &Picks::default(), 0., None), None);
    }

    #[test]
    fn a_chat_of_an_agent_with_models_of_its_own_picks_among_them_and_the_effort_levels_of_the_model_it_runs_on() {
        let mut m = machine();
        m.agents = serde_json::from_value(json!({
            "codex": {
                "status": "available", "canLaunch": true, "operations": ["model", "effort", "files"],
                "models": [
                    {"id": "a", "name": "A", "efforts": ["low", "medium"], "defaultEffort": "medium"},
                    {"id": "b", "name": "B", "efforts": ["high", "xhigh"], "defaultEffort": "high"}
                ]
            }
        }))
        .unwrap();
        let s = SessionInfo {
            agent: Some("codex".into()),
            agent_effort: Some("low".into()),
            ..chat("a", None)
        };
        let p = pickers(&m, &s, &Picks::default(), 0., None).unwrap();
        assert_eq!(ids(&p.models), ["a*", "b"]);
        assert_eq!(
            (p.model.as_str(), p.model_pending, p.note.as_deref()),
            ("a", false, None)
        );
        let efforts = p.efforts.as_ref().unwrap();
        assert_eq!(names(efforts), ["Low", "Medium"]);
        assert_eq!(efforts.value.as_deref(), Some("low"));
        assert_eq!(p.pick_model("a"), Pick::AgentModel(None));
        assert_eq!(p.pick_model("b"), Pick::AgentModel(Some("b".into())));
        assert_eq!(p.pick_effort("medium".into()), Pick::AgentEffort("medium".into()));

        // Switched to a model without the session's effort level, the next reply takes the model's default.
        let b = Picks {
            agent_model: Some("b".into()),
            ..Picks::default()
        };
        let p = pickers(&m, &s, &b, 0., None).unwrap();
        assert_eq!((p.model.as_str(), p.model_pending), ("b", true));
        let efforts = p.efforts.as_ref().unwrap();
        assert_eq!(names(efforts), ["High", "xHigh"]);
        assert_eq!(efforts.value.as_deref(), Some("high"));
        assert_eq!(p.note.as_deref(), Some("送るときに B・High に切り替えます"));

        // The session's effort level comes first where its model does not list it.
        let xhigh = SessionInfo {
            agent_effort: Some("xhigh".into()),
            ..s.clone()
        };
        let p = pickers(&m, &xhigh, &Picks::default(), 0., None).unwrap();
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["xHigh", "Low", "Medium"]);

        // Where Codex switches no effort level, there is no slider.
        m.agents.get_mut("codex").unwrap().operations = Some(vec!["model".into()]);
        assert_eq!(pickers(&m, &s, &Picks::default(), 0., None).unwrap().efforts, None);
    }

    fn session(model: Option<&str>, effort: Option<&str>) -> SessionInfo {
        SessionInfo {
            model: model.map(Into::into),
            effort: effort.map(Into::into),
            ..SessionInfo::default()
        }
    }

    // gasho-web's `Composer`: the session screen lists the default among Claude Code's models while the model it stands
    // for is not known, shows the one picked or used (the default while that is not known), puts no dot on the model
    // button, and has ultracode in its effort menu.
    #[test]
    fn the_session_screen_lists_the_default_and_shows_what_is_picked_or_used_without_a_dot() {
        let m = machine();
        let now = gasho_gpui::usage::now_ms();
        let p = session_pickers(
            &m,
            &session(Some("Opus 5.5"), Some("high")),
            &Picks::default(),
            now,
            false,
            None,
        )
        .unwrap();
        assert_eq!(ids(&p.models), ["default", "opus*", "sonnet", "haiku"]);
        assert_eq!(p.models[0].name, "既定");
        assert_eq!(p.model, "opus");
        assert!(p.menu);
        assert_eq!(
            p.ultracode,
            Some(Switch {
                value: false,
                current: false
            })
        );
        // Without the trial feature prompt-tools, no button of the tools.
        assert_eq!(p.tools, None);
        assert_eq!(
            names(p.efforts.as_ref().unwrap()),
            ["Low", "Medium", "High", "xHigh", "Max"]
        );
        // Picked: shown, still without a dot; the effort button has one.
        let picks = Picks {
            model: Some("sonnet".into()),
            effort: Some("max".into()),
            ultracode: Some(true),
            ..Picks::default()
        };
        let p = session_pickers(&m, &session(Some("Opus 5.5"), Some("high")), &picks, now, false, None).unwrap();
        assert_eq!((p.model.as_str(), p.model_pending), ("sonnet", false));
        assert!(p.efforts.as_ref().unwrap().pending());
        assert!(p.ultracode.unwrap().pending());
        // Not known yet: the default.
        let p = session_pickers(&m, &session(None, None), &Picks::default(), now, false, None).unwrap();
        assert_eq!(p.model, "default");
        // The session's own name for the default tells the row of its model.
        let p = session_pickers(
            &m,
            &session(Some("Sonnet 5.5 (default)"), None),
            &Picks::default(),
            now,
            false,
            None,
        )
        .unwrap();
        assert_eq!(ids(&p.models), ["opus", "sonnet*", "haiku"]);
        assert_eq!((p.model.as_str(), badged(&p)), ("sonnet", vec!["sonnet"]));
        // On Pro, no Fable, and a session on it shows as a model the list does not have.
        let mut pro = m.clone();
        pro.models.push(ModelOption {
            id: "fable".into(),
            name: "Fable 5.2".into(),
        });
        pro.claude_subscription_type = Some("pro".into());
        let p = session_pickers(
            &pro,
            &session(Some("Fable 5.2"), None),
            &Picks::default(),
            now,
            false,
            None,
        )
        .unwrap();
        assert_eq!(
            ids(&p.models),
            [
                KEEP.to_owned() + "*",
                "default".into(),
                "opus".into(),
                "sonnet".into(),
                "haiku".into()
            ]
        );
        assert_eq!(p.model, KEEP);
        // Without "model" among what the working server switches, no model button; without "ultracode", no ultracode.
        let mut old = m.clone();
        old.features = vec!["effort".into()];
        let p = session_pickers(
            &old,
            &session(Some("Opus 5.5"), None),
            &Picks::default(),
            now,
            false,
            None,
        )
        .unwrap();
        assert!(p.models.is_empty());
        assert_eq!(p.ultracode, None);
    }

    // gasho-web's `Composer` for a session of an agent with its own models: its models and the effort levels of the one
    // the next reply runs on, in a menu, without ultracode; none for an agent whose list did not come through.
    #[test]
    fn the_session_screen_of_codex_picks_among_its_own_models_and_their_effort_levels() {
        let mut m = machine();
        m.agents = serde_json::from_value(json!({
            "codex": {
                "status": "available", "canLaunch": true, "operations": ["model", "effort", "files"],
                "models": [
                    {"id": "a", "name": "A", "efforts": ["low", "medium"], "defaultEffort": "medium"},
                    {"id": "b", "name": "B", "efforts": ["none", "minimal", "ultra"], "defaultEffort": "minimal"}
                ]
            },
            "antigravity": {"status": "available", "canLaunch": true, "operations": ["model", "effort"]}
        }))
        .unwrap();
        let s = SessionInfo {
            agent: Some("codex".into()),
            agent_effort: Some("low".into()),
            ..session(Some("a"), None)
        };
        let now = gasho_gpui::usage::now_ms();
        let p = session_pickers(&m, &s, &Picks::default(), now, false, None).unwrap();
        assert_eq!(ids(&p.models), ["a*", "b"]);
        assert!(p.menu);
        assert_eq!(p.ultracode, None);
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["Low", "Medium"]);
        let b = Picks {
            agent_model: Some("b".into()),
            ..Picks::default()
        };
        let p = session_pickers(&m, &s, &b, now, false, None).unwrap();
        assert_eq!(
            (p.model.as_str(), p.model_pending, p.note.as_deref()),
            ("b", false, None)
        );
        let efforts = p.efforts.as_ref().unwrap();
        assert_eq!(names(efforts), ["思考なし", "Minimal", "Ultra"]);
        assert_eq!(efforts.value.as_deref(), Some("minimal"));
        assert_eq!(p.pick_effort("ultra".into()), Pick::AgentEffort("ultra".into()));
        // Antigravity without its list: neither Claude Code's nor its own.
        let agy = SessionInfo {
            agent: Some("antigravity".into()),
            ..session(Some("x"), None)
        };
        assert_eq!(session_pickers(&m, &agy, &Picks::default(), now, false, None), None);
    }

    // 「API 接続のセッションのモデルピッカーに通常の Claude のモデルが出ず、切り替えられない」: gasho-web's
    // `apiModelOptions`, in a chat's box (`useMessagePickers`) as on the session screen (`Composer`).
    #[test]
    fn a_session_of_an_api_connection_offers_its_model_alone_and_switches_none() {
        let mut m: MachineInfo = serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "features": ["model", "effort", "ultracode", "fast", "files"],
            "models": [
                {"id": "default", "name": "Sonnet 5.5"}, {"id": "opus", "name": "Opus 5.5"},
                {"id": "sonnet", "name": "Sonnet 5.5"}, {"id": "haiku", "name": "Haiku 4.5"}
            ],
            "accounts": {"claude": {"accounts": [
                {"id": "home", "status": "available", "default": true},
                {"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}
            ]}}
        }))
        .unwrap();
        let opus = Picks {
            model: Some("opus".into()),
            ..Picks::default()
        };
        let now = gasho_gpui::usage::now_ms();
        let on_api = |s: SessionInfo| SessionInfo {
            account: Some("q1".into()),
            ..s
        };
        for (p, screen) in [
            (
                pickers(&m, &on_api(chat("qwen3", Some("high"))), &opus, 0., None),
                false,
            ),
            (
                session_pickers(
                    &m,
                    &on_api(session(Some("qwen3"), Some("high"))),
                    &opus,
                    now,
                    true,
                    None,
                ),
                true,
            ),
        ] {
            let p = p.unwrap();
            assert_eq!(ids(&p.models), [format!("{KEEP}*")], "screen: {screen}");
            assert_eq!(p.models[0].name, "qwen3");
            assert_eq!(
                p.models[0].note.as_deref(),
                Some("API 接続のモデル（切り替えられません）")
            );
            // What was picked of Claude Code's models is not shown, nor said to be switched to.
            assert_eq!(
                (p.model.as_str(), p.model_pending, p.note.as_deref()),
                (KEEP, false, None),
                "screen: {screen}"
            );
            assert_eq!(p.pick_model(KEEP), Pick::Model(None));
            // Its effort level is picked as before.
            assert!(p.efforts.is_some());
        }
        // Where the working server does not say it switches the model, the connection's model is still shown.
        m.features = vec!["effort".into()];
        let p = session_pickers(
            &m,
            &on_api(session(Some("qwen3"), None)),
            &Picks::default(),
            now,
            false,
            None,
        )
        .unwrap();
        assert_eq!(ids(&p.models), [format!("{KEEP}*")]);
        // The default account's session lists Claude Code's.
        m.features = vec!["model".into()];
        let p = session_pickers(
            &m,
            &session(Some("Opus 5.5"), None),
            &Picks::default(),
            now,
            false,
            None,
        )
        .unwrap();
        assert_eq!(ids(&p.models), ["default", "opus*", "sonnet", "haiku"]);
    }

    #[test]
    fn qwen_code_offers_no_thinking_and_the_models_effort_levels() {
        let mut m = machine();
        m.agents = serde_json::from_value(json!({
            "qwen": {
                "status": "available", "canLaunch": true, "operations": ["model", "effort"],
                "models": [{"id": "plus", "name": "Plus", "efforts": ["none", "low", "high"]}]
            }
        }))
        .unwrap();
        let s = SessionInfo {
            agent: Some("qwen".into()),
            agent_effort: Some("high".into()),
            ..session(Some("plus"), None)
        };
        let p = session_pickers(&m, &s, &Picks::default(), 0., false, None).unwrap();
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["思考なし", "Low", "High"]);
        assert_eq!(p.pick_effort("none".into()), Pick::AgentEffort("none".into()));
    }

    fn tools(p: &Pickers) -> (Option<Switch>, Option<Switch>) {
        let tools = p.tools.expect("the button of the tools");
        (tools.ultracode, tools.fast)
    }

    const OFF: Switch = Switch {
        value: false,
        current: false,
    };

    // gasho-web's `ToolsPicker` (the trial feature prompt-tools): Ultracode and Fast on the button of the tools, which
    // shows what is picked, the session's otherwise, and the dot while they differ; the effort menu has no ultracode.
    #[test]
    fn with_prompt_tools_ultracode_and_fast_are_on_the_button_of_the_tools_rather_than_in_the_effort_menu() {
        let m = machine();
        let now = gasho_gpui::usage::now_ms();
        let opus = session(Some("Opus 5.5"), Some("high"));
        let p = session_pickers(&m, &opus, &Picks::default(), now, true, None).unwrap();
        assert_eq!(p.ultracode, None);
        assert!(p.efforts.is_some());
        assert_eq!(tools(&p), (Some(OFF), Some(OFF)));
        assert!(!p.tools.unwrap().pending());
        assert_eq!(p.tools.unwrap().title(), "Ultracode と Fast");
        // Fast picked: pending.
        let fast = Picks {
            fast: Some(true),
            ..Picks::default()
        };
        let p = session_pickers(&m, &opus, &fast, now, true, None).unwrap();
        let on = Switch {
            value: true,
            current: false,
        };
        assert_eq!(tools(&p), (Some(OFF), Some(on)));
        assert!(p.tools.unwrap().pending());
        assert_eq!(p.tools.unwrap().title(), "送るときに切り替えます");
        // The session uses Fast: the button's icon, without a dot.
        let s = SessionInfo {
            fast: true,
            ..opus.clone()
        };
        let p = session_pickers(&m, &s, &Picks::default(), now, true, None).unwrap();
        let used = Switch {
            value: true,
            current: true,
        };
        assert_eq!(tools(&p), (Some(OFF), Some(used)));
        assert!(!p.tools.unwrap().pending());
        let rows: Vec<_> = p.tools.unwrap().rows().map(|(tool, _)| tool).collect();
        assert_eq!(rows, [Tool::Ultracode, Tool::Fast]);
    }

    // Fast is only Fable 5.2's, Opus 5.5's and Opus 5's: its switch is not drawn on Sonnet or Haiku, the one picked
    // or else the one the session uses, the default by the model it stands for.
    #[test]
    fn fast_is_not_offered_on_sonnet_or_haiku() {
        let m = machine();
        let now = gasho_gpui::usage::now_ms();
        let fast = |s: &SessionInfo, picks: &Picks| {
            session_pickers(&m, s, picks, now, true, None)
                .unwrap()
                .tools
                .unwrap()
                .fast
        };
        let opus = session(Some("Opus 5.5"), None);
        let picked = |id: &str| Picks {
            model: Some(id.into()),
            ..Picks::default()
        };
        assert!(fast(&opus, &Picks::default()).is_some());
        assert_eq!(fast(&opus, &picked("sonnet")), None);
        assert_eq!(fast(&opus, &picked("haiku")), None);
        // The default here is Sonnet 5.5.
        assert_eq!(fast(&opus, &picked("default")), None);
        assert_eq!(fast(&session(Some("Sonnet 5.5"), None), &Picks::default()), None);
        assert_eq!(fast(&session(Some("Haiku 4.5"), None), &Picks::default()), None);
        assert_eq!(
            fast(&session(Some("Sonnet 5.5 (default)"), None), &Picks::default()),
            None
        );
        assert!(fast(&session(Some("Sonnet 5.5"), None), &picked("opus")).is_some());
        assert!(fast(&session(Some("Opus 5.5 (default)"), None), &Picks::default()).is_some());
        // Ultracode stays.
        let p = session_pickers(&m, &opus, &picked("sonnet"), now, true, None).unwrap();
        assert_eq!(tools(&p), (Some(OFF), None));
        assert_eq!(p.tools.unwrap().title(), "Ultracode");
    }

    // The button of the tools has what the working server's `features` and the agent's `operations` switch: no Fast
    // from a gasho-daemon that does not know it, and no button with neither; none for Codex.
    #[test]
    fn the_tools_are_those_the_working_server_and_the_agent_switch() {
        let now = gasho_gpui::usage::now_ms();
        let opus = session(Some("Opus 5.5"), Some("high"));
        let mut old = machine();
        old.features.retain(|f| f != "fast");
        let p = session_pickers(&old, &opus, &Picks::default(), now, true, None).unwrap();
        assert_eq!(tools(&p), (Some(OFF), None));
        let mut ops = machine();
        ops.agents = serde_json::from_value(json!({
            "claude": {"status": "available", "canLaunch": true, "operations": ["model", "effort", "ultracode"]}
        }))
        .unwrap();
        let p = session_pickers(&ops, &opus, &Picks::default(), now, true, None).unwrap();
        assert_eq!(tools(&p), (Some(OFF), None));
        let mut neither = machine();
        neither.features = vec!["model".into(), "effort".into()];
        let p = session_pickers(&neither, &opus, &Picks::default(), now, true, None).unwrap();
        assert_eq!(p.tools, None);
        assert_eq!(p.ultracode, None);
        // An older gasho-daemon (no `features`): neither.
        let mut oldest = machine();
        oldest.features.clear();
        assert_eq!(
            session_pickers(&oldest, &opus, &Picks::default(), now, true, None)
                .unwrap()
                .tools,
            None
        );
        // Codex: none.
        let mut m = machine();
        m.agents = serde_json::from_value(json!({
            "codex": {
                "status": "available", "canLaunch": true, "operations": ["model", "effort", "ultracode", "fast"],
                "models": [{"id": "a", "name": "A", "efforts": ["low"]}]
            }
        }))
        .unwrap();
        let codex = SessionInfo {
            agent: Some("codex".into()),
            ..session(Some("a"), None)
        };
        assert_eq!(
            session_pickers(&m, &codex, &Picks::default(), now, true, None)
                .unwrap()
                .tools,
            None
        );
    }
    /// The list gasho-daemon read of Claude Code (`modelCatalog`, 4rtofl/Gasho.Epic#1159): Haiku takes no effort level,
    /// Sonnet three and no Fast, and Opus 4.8 and Mythos 5.2 are among the other models.
    fn catalog() -> Vec<CatalogModel> {
        serde_json::from_value(json!([
            {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)",
             "effortLevels": ["low", "medium", "high", "xhigh", "max"], "fast": true},
            {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5",
             "description": "Most capable", "effortLevels": ["low", "medium", "high", "xhigh", "max"], "fast": true},
            {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5",
             "effortLevels": ["low", "medium", "high"], "fast": false},
            {"value": "haiku", "resolvedModel": "claude-haiku-5-5", "displayName": "Haiku 5.5"},
            {"value": "claude-opus-4-8", "displayName": "Opus 4.8", "overflow": true,
             "effortLevels": ["low", "medium", "high", "max"]},
            {"value": "claude-mythos-5-2", "displayName": "Mythos 5.2", "overflow": true,
             "effortLevels": ["low", "medium", "high", "xhigh", "max"]}
        ]))
        .unwrap()
    }

    fn picked(model: &str) -> Picks {
        Picks {
            model: Some(model.into()),
            ..Picks::default()
        }
    }

    // 「modelCatalog が届いているときは、入力欄のモデルのピッカー…を、それから作る」: Mythos 5.2 among the upper rows,
    // and 「その他のモデル」 as the last of them, which opens the others in its place.
    #[test]
    fn with_the_catalog_the_session_screen_lists_mythos_above_and_the_other_models_behind_the_last_row() {
        let m = machine();
        let catalog = catalog();
        let now = gasho_gpui::usage::now_ms();
        let s = session(Some("Opus 5.5"), Some("high"));
        let p = session_pickers(&m, &s, &Picks::default(), now, true, Some(&catalog)).unwrap();
        assert_eq!(ids(&p.models), ["opus*", "sonnet", "haiku", "claude-mythos-5-2", MORE]);
        assert_eq!(badged(&p), ["opus"]);
        assert_eq!(p.models[4].name, "その他のモデル");
        assert_eq!(ids(&p.more), ["claude-opus-4-8"]);
        assert_eq!(p.pick_model(MORE), Pick::More(true));
        // Opened: 戻る, then the other models.
        let opened = p.opened(true);
        assert_eq!(ids(&opened.models), [BACK, "claude-opus-4-8"]);
        // The button still names the session's model, which is among the upper rows.
        assert_eq!(opened.choice(&opened.model).map(|c| c.name.as_str()), Some("Opus 5.5"));
        assert_eq!(opened.pick_model(BACK), Pick::More(false));
        assert_eq!(
            opened.pick_model("claude-opus-4-8"),
            Pick::Model(Some("claude-opus-4-8".into()))
        );
        // One of the other models picked: the button names it, from either list.
        let p = session_pickers(&m, &s, &picked("claude-opus-4-8"), now, true, Some(&catalog)).unwrap();
        assert_eq!(p.model, "claude-opus-4-8");
        assert_eq!(p.choice(&p.model).map(|c| c.name.as_str()), Some("Opus 4.8"));
        // A chat's list is the same.
        let p = pickers(&m, &chat("Mythos 5.2", None), &Picks::default(), 0., Some(&catalog)).unwrap();
        assert_eq!(ids(&p.models), ["opus", "sonnet", "haiku", "claude-mythos-5-2*", MORE]);
        assert_eq!(p.model, "claude-mythos-5-2");
    }

    // 4rtofl/Gasho.GPUI#769's 1 to 3, on the session screen and in a chat: while the model the default stands for is
    // known, it has the badge and there is no row of the default; a session on its default shows that model as picked,
    // and picking it keeps the session's.
    #[test]
    fn a_session_on_its_default_shows_the_model_it_stands_for_as_picked_and_picking_it_picks_nothing() {
        let mut m = machine();
        let now = 1e12;
        m.models_at = Some(now - 1000.);
        let catalog = catalog();
        let on_opus = session(Some("Opus 5.5 (default)"), Some("high"));
        let chat_on_opus = chat("Opus 5.5 (default)", Some("high"));
        let none = Picks::default();
        for (p, rows) in [
            (session_pickers(&m, &on_opus, &none, now, true, None), 3),
            (pickers(&m, &chat_on_opus, &none, now, None), 3),
            (session_pickers(&m, &on_opus, &none, now, true, Some(&catalog)), 5),
            (pickers(&m, &chat_on_opus, &none, now, Some(&catalog)), 5),
        ] {
            let p = p.unwrap();
            assert_eq!(p.models.len(), rows);
            assert_eq!(ids(&p.models)[..2], ["opus*", "sonnet"]);
            assert_eq!((p.model.as_str(), badged(&p)), ("opus", vec!["opus"]));
            assert_eq!((p.model_pending, p.note.as_deref()), (false, None));
            assert_eq!(p.pick_model("opus"), Pick::Model(None));
            assert_eq!(p.pick_model("sonnet"), Pick::Model(Some("sonnet".into())));
        }
        // Picked while it ran on another model, the row is no switch either once it runs on its default.
        let p = pickers(&m, &chat_on_opus, &picked("opus"), now, None).unwrap();
        assert_eq!((p.model_pending, p.note.as_deref()), (false, None));
        // On another model, the row with the badge switches to its model, not to the default.
        for p in [
            session_pickers(&m, &session(Some("Opus 5.5"), None), &none, now, true, None),
            pickers(&m, &chat("Opus 5.5", None), &none, now, None),
        ] {
            let p = p.unwrap();
            assert_eq!(ids(&p.models), ["opus*", "sonnet", "haiku"]);
            assert_eq!((p.model.as_str(), badged(&p)), ("opus", vec!["sonnet"]));
            assert_eq!(p.pick_model("sonnet"), Pick::Model(Some("sonnet".into())));
        }
        // Not known yet what the session uses: the default's model.
        let p = session_pickers(&m, &session(None, None), &none, now, true, None).unwrap();
        assert_eq!((p.model.as_str(), ids(&p.models)[0].as_str()), ("sonnet", "opus"));
        // The default's row was picked before its model was known.
        let p = session_pickers(
            &m,
            &session(Some("Opus 5.5"), None),
            &picked("default"),
            now,
            true,
            None,
        )
        .unwrap();
        assert_eq!(p.model, "sonnet");
        // Not known, or read more than a day ago: the row of the default on the session screen, and the session's
        // model first in a chat.
        m.models_at = Some(now - 25. * 3_600_000.);
        let p = session_pickers(&m, &session(None, None), &none, now, true, None).unwrap();
        assert_eq!(ids(&p.models), ["default", "opus", "sonnet", "haiku"]);
        assert_eq!((p.model.as_str(), badged(&p)), ("default", vec![]));
        let gone = session(Some("Opus 3 (default)"), None);
        let p = session_pickers(&m, &gone, &none, now, true, Some(&catalog)).unwrap();
        assert_eq!(p.models[0].name, "既定（Opus 3）");
        assert_eq!((p.model.as_str(), badged(&p)), ("default", vec![]));
        assert_eq!(p.pick_model("default"), Pick::Model(None));
        let p = pickers(&m, &chat("Opus 3 (default)", None), &none, now, Some(&catalog)).unwrap();
        assert_eq!((p.models[0].name.as_str(), p.model.as_str()), ("Opus 3", KEEP));
    }

    // 1 and 2 where the model is among 「その他のモデル」: its row there has the badge, and 「その他のモデル」 names it.
    #[test]
    fn the_model_the_default_stands_for_has_the_badge_among_the_other_models_too() {
        let m = machine();
        let catalog = catalog();
        let s = session(Some("Opus 4.8 (default)"), Some("high"));
        let p = session_pickers(&m, &s, &Picks::default(), 0., true, Some(&catalog)).unwrap();
        assert_eq!(ids(&p.models), ["opus", "sonnet", "haiku", "claude-mythos-5-2", MORE]);
        assert_eq!(
            (p.model.as_str(), badged(&p)),
            ("claude-opus-4-8", vec!["claude-opus-4-8"])
        );
        assert_eq!(p.pick_model("claude-opus-4-8"), Pick::Model(None));
        // The effort levels are that model's, drawn as sent.
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["Low", "Medium", "High", "Max"]);
        assert_eq!(
            next_claude_model(&m, &s, &Picks::default(), Some(&catalog)),
            "claude-opus-4-8"
        );
        assert_eq!(model_rows(&p)[4].note.as_deref(), Some("Opus 4.8"));
        let rows = model_rows(&p.opened(true));
        assert_eq!(rows[1].kind, RowKind::Model { picked: true });
        assert!(rows[1].default);
    }

    // 4: nothing under the models' names but what tells a state: the model picked among 「その他のモデル」, and that the
    // model of an API connection cannot be switched.
    #[test]
    fn the_rows_of_the_models_say_their_names_alone() {
        let m = machine();
        let catalog = catalog();
        let s = session(Some("Opus 3"), None);
        for catalog in [None, Some(&catalog[..])] {
            let p = session_pickers(&m, &s, &Picks::default(), 0., true, catalog).unwrap();
            assert_eq!(p.model, KEEP);
            assert!(model_rows(&p).iter().all(|row| row.note.is_none()), "{p:?}");
            let p = pickers(&m, &chat("Opus 3", None), &Picks::default(), 0., catalog).unwrap();
            assert!(model_rows(&p).iter().all(|row| row.note.is_none()), "{p:?}");
        }
    }

    // 「Effort の段階と Fast の出し方は、選んだモデルの effortLevels・fast に従う（無いモデルでは出さない）」
    #[test]
    fn with_the_catalog_the_effort_levels_and_fast_are_those_of_the_model_picked_or_used() {
        let m = machine();
        let catalog = catalog();
        let now = gasho_gpui::usage::now_ms();
        let s = session(Some("Opus 5.5"), Some("high"));
        let at = |picks: &Picks| session_pickers(&m, &s, picks, now, true, Some(&catalog)).unwrap();
        let p = at(&Picks::default());
        assert_eq!(
            names(p.efforts.as_ref().unwrap()),
            ["Low", "Medium", "High", "xHigh", "Max"]
        );
        assert!(tools(&p).1.is_some());
        // Sonnet: three levels, no Fast.
        let p = at(&picked("sonnet"));
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["Low", "Medium", "High"]);
        assert_eq!(tools(&p).1, None);
        assert!(!fast_offered(&m, &s, "sonnet", Some(&catalog)));
        // Opus 4.8: its four.
        let p = at(&picked("claude-opus-4-8"));
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["Low", "Medium", "High", "Max"]);
        // Haiku takes none: no effort button.
        let p = at(&picked("haiku"));
        assert_eq!(p.efforts, None);
        // A chat's slider too.
        let p = pickers(&m, &chat("Haiku 5.5", None), &Picks::default(), 0., Some(&catalog)).unwrap();
        assert_eq!(p.efforts, None);
        // A model the list does not have: all of them, as without it.
        let p = session_pickers(
            &m,
            &session(Some("Opus 3"), None),
            &Picks::default(),
            now,
            true,
            Some(&catalog),
        )
        .unwrap();
        assert_eq!(p.model, KEEP);
        assert_eq!(p.efforts.as_ref().map(|e| e.levels.len()), Some(5));
    }

    // 「届いていないとき・model-catalog が無いときは今の形のまま」: without the catalog, the five of /model, Fable only where
    // it can be picked.
    #[test]
    fn without_the_catalog_the_lists_are_the_five_as_before() {
        let m = machine();
        let now = gasho_gpui::usage::now_ms();
        let s = session(Some("Opus 5.5"), Some("high"));
        let p = session_pickers(&m, &s, &Picks::default(), now, true, None).unwrap();
        assert_eq!(ids(&p.models), ["default", "opus*", "sonnet", "haiku"]);
        assert!(p.more.is_empty());
        assert_eq!(p.clone().opened(true), p);
        let p = session_pickers(&m, &session(None, None), &Picks::default(), now, true, Some(&[])).unwrap();
        assert_eq!(ids(&p.models), ["default", "opus", "sonnet", "haiku"]);
    }

    // 「今の Pro の Fable の扱い（canPickFable）は、一覧があるときは一覧に従う」
    #[test]
    fn on_pro_the_catalog_decides_whether_fable_is_offered() {
        let mut pro = machine();
        pro.claude_subscription_type = Some("pro".into());
        let now = gasho_gpui::usage::now_ms();
        let catalog: Vec<CatalogModel> = serde_json::from_value(json!([
            {"value": "default", "displayName": "Default (recommended)"},
            {"value": "fable", "displayName": "Fable 5.2"}
        ]))
        .unwrap();
        let p = session_pickers(
            &pro,
            &session(Some("Fable 5.2"), None),
            &Picks::default(),
            now,
            true,
            Some(&catalog),
        )
        .unwrap();
        assert_eq!(ids(&p.models), ["default", "fable*"]);
    }

    // The account's list where the session runs on another account; the trial feature model-catalog (Gasho Canary's)
    // decides whether any is used.
    #[test]
    fn the_catalog_is_the_session_account_s_and_only_with_the_trial_feature() {
        let m: MachineInfo = serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "modelCatalog": [{"value": "opus", "displayName": "Opus 5.5"},
                             {"value": "claude-mythos-5-2", "displayName": "Mythos 5.2", "overflow": true}],
            "accounts": {"claude": {"accounts": [
                {"id": "work", "status": "available", "default": false,
                 "modelCatalog": [{"value": "opus", "displayName": "Opus 5.5"}]}
            ], "login": null}}
        }))
        .unwrap();
        let s = session(Some("Opus 5.5"), None);
        let on = gasho_gpui::trial::MODEL_CATALOG;
        assert_eq!(catalog_of(&m, &s).map(<[_]>::len), on.then_some(2));
        let work = SessionInfo {
            account: Some("work".into()),
            ..s
        };
        assert_eq!(catalog_of(&m, &work).map(<[_]>::len), on.then_some(1));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use std::time::Duration;

    use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::input::InputEvent;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::toolbar_keys::Stop;
    use super::super::{INPUT, Screen};
    use super::*;

    /// A window 1200px wide on a session at the effort level High, of a chat where `profile` says so.
    fn window<'a>(app: &'a mut TestAppContext, profile: Option<&str>) -> (Entity<Root>, &'a mut VisualTestContext) {
        window_at(app, profile, "high")
    }

    /// [`window`] on `model`, whose working server read just now that the default is Sonnet 5.5.
    fn default_window<'a>(
        app: &'a mut TestAppContext,
        profile: Option<&str>,
        model: &str,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window(app, profile);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = live.machines.list[0].clone();
            machine.models_at = Some(gasho_gpui::usage::now_ms());
            machine.sessions[0].model = Some(model.into());
            live.machines.list = vec![machine].into();
            cx.notify();
        });
        cx.run_until_parked();
        (root, cx)
    }

    fn window_at<'a>(
        app: &'a mut TestAppContext,
        profile: Option<&str>,
        effort: &str,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let profile = profile.map(str::to_owned);
        let effort = effort.to_owned();
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "features": ["model", "effort", "ultracode", "fast", "files"],
                    "models": [
                        {"id": "default", "name": "Sonnet 5.5"}, {"id": "opus", "name": "Opus 5.5"},
                        {"id": "sonnet", "name": "Sonnet 5.5"}, {"id": "haiku", "name": "Haiku 4.5"}
                    ],
                    "sessions": [{
                        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "profile": profile,
                        "model": "Opus 5.5", "effort": effort
                    }]
                }))
                .expect("a machine"),
            ]
            .into();
            live.follow_open_session();
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    /// Where `selector` is drawn, once what moves has come to rest.
    fn bounds(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.debug_bounds(selector)
    }

    fn picks(root: &Entity<Root>, cx: &mut VisualTestContext) -> Picks {
        root.read_with(cx, |root, _| {
            root.detail_ref().expect("the session is open").picks.clone()
        })
    }

    fn click(at: Bounds<Pixels>, cx: &mut VisualTestContext) {
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    // gasho-web's ModelPicker in the SDK's MessageInput: a button 36px high, whose list opens 8px over it, 320px wide,
    // its rows 40px high; what is picked is switched to when sending, which the line under the box says.
    #[test]
    fn a_chat_s_model_list_opens_over_its_button_and_what_is_picked_is_said_under_the_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, Some("chat"));
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        let effort = cx.debug_bounds("pick-effort").expect("the effort button is drawn");
        assert_eq!((model.size.height, effort.size.height), (px(36.), px(36.)));
        assert_eq!(effort.left(), model.right() + px(2.));
        assert!(cx.debug_bounds("chat-said").is_none());

        click(model, cx);
        let list = bounds(&root, "model-picker", cx).expect("the list is open");
        assert_eq!(list.size.width, px(320.));
        assert_eq!((list.left(), list.bottom()), (model.left(), model.top() - px(8.)));
        let sonnet = cx.debug_bounds("model-row-1").expect("Sonnet is listed");
        assert_eq!(sonnet.size.height, px(40.));
        click(sonnet, cx);
        assert_eq!(picks(&root, cx).model.as_deref(), Some("sonnet"));
        assert!(bounds(&root, "model-picker", cx).is_none());
        let note = cx.debug_bounds("chat-said").expect("the note is drawn");
        assert_eq!(
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!("the tests' window is connected")
                };
                let (machine, session) = live.open_session().expect("the session is open");
                pickers(
                    machine,
                    session,
                    &live.detail.as_ref().expect("the session is open").picks,
                    0.,
                    None,
                )
                .and_then(|p| p.note)
            }),
            Some("送るときに Sonnet 5.5・High に切り替えます".into())
        );
        // The line under the box pushes it up.
        let model = cx.debug_bounds("pick-model").expect("the model button is drawn");
        assert!(note.top() > model.bottom());
        // Picking what the session uses picks nothing.
        click(model, cx);
        let opus = bounds(&root, "model-row-0", cx).expect("Opus is listed");
        click(opus, cx);
        assert_eq!(picks(&root, cx), Picks::default());
        assert!(bounds(&root, "chat-said", cx).is_none());
    }

    // 4rtofl/Gasho.GPUI#769's 1, 2 and 4, on the session screen and in a chat: the badge is on the row of the model the
    // default stands for, right of its name, the check on the one the session uses, and a row is its name alone, 40px
    // high; picking the row of a session on its default picks nothing.
    #[test]
    fn the_badge_of_the_default_is_on_its_model_s_row_and_a_row_is_its_name_alone() {
        for profile in [None, Some("chat")] {
            for (model, check) in [("Opus 5.5", "model-check-0"), ("Sonnet 5.5 (default)", "model-check-1")] {
                let mut app = TestAppContext::single();
                let (root, cx) = default_window(&mut app, profile, model);
                let button = bounds(&root, "pick-model", cx).expect("the model button is drawn");
                click(button, cx);
                bounds(&root, "model-picker", cx).expect("the list is open");
                // Opus 5.5, Sonnet 5.5, Haiku 4.5.
                assert!(cx.debug_bounds("model-row-3").is_none());
                for row in ["model-row-0", "model-row-1", "model-row-2"] {
                    let row = cx.debug_bounds(row).expect("three models");
                    assert_eq!(row.size.height, px(40.), "{profile:?} {model}");
                }
                assert!(cx.debug_bounds("model-default-0").is_none());
                assert!(cx.debug_bounds("model-default-2").is_none());
                let sonnet = cx.debug_bounds("model-row-1").expect("Sonnet is listed");
                let badge = cx.debug_bounds("model-default-1").expect("the badge on Sonnet");
                assert!(badge.left() > sonnet.left() && badge.right() < sonnet.right());
                assert!(badge.top() >= sonnet.top() && badge.bottom() <= sonnet.bottom());
                for row in ["model-check-0", "model-check-1", "model-check-2"] {
                    assert_eq!(
                        cx.debug_bounds(row).is_some(),
                        row == check,
                        "{profile:?} {model} {row}"
                    );
                }
                click(sonnet, cx);
                let picked = (model == "Opus 5.5").then_some("sonnet");
                assert_eq!(picks(&root, cx).model.as_deref(), picked, "{profile:?} {model}");
            }
        }
    }

    // 3: the row of the default stays while the model it stands for is not known, with no badge.
    #[test]
    fn the_session_screen_s_list_has_the_row_of_the_default_while_its_model_is_not_known() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        let button = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(button, cx);
        bounds(&root, "model-picker", cx).expect("the list is open");
        // 既定, Opus 5.5, Sonnet 5.5, Haiku 4.5.
        let row = cx.debug_bounds("model-row-3").expect("four rows");
        assert_eq!(row.size.height, px(40.));
        for badge in [
            "model-default-0",
            "model-default-1",
            "model-default-2",
            "model-default-3",
        ] {
            assert!(cx.debug_bounds(badge).is_none(), "{badge}");
        }
        click(cx.debug_bounds("model-row-0").expect("the default is listed"), cx);
        assert_eq!(picks(&root, cx).model.as_deref(), Some("default"));
    }

    // 5: a level of the effort menu is its name alone, the session's as the others: 8px over and under the name.
    #[test]
    fn a_level_of_the_effort_menu_is_its_name_alone() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        click(effort, cx);
        bounds(&root, "effort-picker", cx).expect("the menu is open");
        for row in [
            "effort-row-0",
            "effort-row-1",
            "effort-row-2",
            "effort-row-3",
            "effort-row-4",
        ] {
            let row = cx.debug_bounds(row).expect("five levels");
            assert_eq!(row.size.height, px(36.));
        }
    }

    // gasho-web's EffortSlider: 288px wide, 8px over its button; the thumb's middle goes from 8px to 8px short of the
    // ends of the slider, 264px wide; the keys, a click on a level's name and a press on the slider pick a level, and
    // it stays open until Esc, which gives the keys back to the message box.
    #[test]
    fn a_chat_s_effort_slider_takes_the_keys_a_name_and_a_press() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, Some("chat"));
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        click(effort, cx);
        let slider = bounds(&root, "effort-slider", cx).expect("the slider is open");
        assert_eq!(slider.size.width, px(288.));
        assert_eq!((slider.left(), slider.bottom()), (effort.left(), effort.top() - px(8.)));
        let track = cx.debug_bounds("effort-track").expect("the slider is drawn");
        assert_eq!(
            (track.left(), track.size.width, track.size.height),
            (slider.left() + px(12.), px(264.), px(20.))
        );
        // Once a level is picked, the line under the box saying so pushes it up.
        let thumb_at = |cx: &mut VisualTestContext| {
            let thumb = bounds(&root, "effort-thumb", cx).expect("the thumb is drawn");
            let track = cx.debug_bounds("effort-track").expect("the slider is drawn");
            assert_eq!(thumb.size, size(px(16.), px(16.)));
            assert_eq!(thumb.center().y, track.center().y);
            thumb.center().x - track.left()
        };
        // High, the third of five.
        assert_eq!(thumb_at(cx), px(8. + 0.5 * 248.));
        // The levels' names are the last of it: nothing says what the one picked does (4rtofl/Gasho.GPUI#769's 5), and
        // its name is at the right of the heading alone.
        let name_alone = |cx: &mut VisualTestContext| {
            let slider = bounds(&root, "effort-slider", cx).expect("the slider is open");
            let low = cx.debug_bounds("effort-level-0").expect("the names are drawn");
            assert_eq!(low.bottom(), slider.bottom() - px(12.));
        };
        name_alone(cx);

        cx.simulate_keystrokes("right");
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("xhigh"));
        assert_eq!(thumb_at(cx), px(8. + 0.75 * 248.));
        name_alone(cx);
        cx.simulate_keystrokes("home");
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("low"));
        assert_eq!(thumb_at(cx), px(8.));

        let track = cx.debug_bounds("effort-track").expect("the slider is drawn");
        let max = cx.debug_bounds("effort-level-4").expect("the names are drawn");
        assert_eq!(max.right(), track.right());
        click(max, cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("max"));
        // A press a quarter of the way along is nearest to Medium.
        let quarter = gpui::point(track.left() + px(66.), track.center().y);
        cx.simulate_mouse_down(quarter, gpui::MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(quarter, gpui::MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("medium"));
        assert!(bounds(&root, "effort-slider", cx).is_some());

        cx.simulate_keystrokes("escape");
        assert!(bounds(&root, "effort-slider", cx).is_none());
        assert!(cx.update(|window, cx| root.read(cx).focus(INPUT, cx).is_focused(window)));
    }

    // A session at an effort level none of the slider's shows on the first, Low, whose name still picks it (gasho-web's
    // `e.id !== value`); the keys move on from there.
    #[test]
    fn a_level_s_name_picks_it_while_the_session_s_effort_level_is_none_of_the_slider_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_at(&mut app, Some("chat"), "turbo");
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        click(effort, cx);
        assert!(bounds(&root, "effort-slider", cx).is_some());
        cx.simulate_keystrokes("home");
        assert_eq!(picks(&root, cx).effort, None);
        let low = bounds(&root, "effort-level-0", cx).expect("the names are drawn");
        click(low, cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("low"));
    }

    // gasho-web's `Composer`: the session screen's model list is its ModelPicker, 320px wide and 8px over its button,
    // its rows 40px high, the default first while its model is not known; its effort level is in a menu (`EffortPicker`, 256px wide), whose
    // levels close it and whose ultracode keeps it open; no line under the box.
    // Ultracode in the effort menu: Gasho's, without the button of the tools (prompt-tools).
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_session_screen_s_model_list_and_effort_menu_are_gasho_web_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(model, cx);
        let list = bounds(&root, "model-picker", cx).expect("the list is open");
        assert_eq!(list.size.width, px(320.));
        assert_eq!((list.left(), list.bottom()), (model.left(), model.top() - px(8.)));
        let row = cx.debug_bounds("model-row-0").expect("the default is listed");
        assert_eq!(row.size.height, px(40.));
        let sonnet = cx.debug_bounds("model-row-2").expect("Sonnet is listed");
        click(sonnet, cx);
        assert_eq!(picks(&root, cx).model.as_deref(), Some("sonnet"));
        assert!(bounds(&root, "model-picker", cx).is_none());
        assert!(cx.debug_bounds("chat-said").is_none());

        let effort = cx.debug_bounds("pick-effort").expect("the effort button is drawn");
        click(effort, cx);
        let menu = bounds(&root, "effort-picker", cx).expect("the menu is open");
        assert_eq!(menu.size.width, px(258.));
        assert_eq!((menu.left(), menu.bottom()), (effort.left(), effort.top() - px(8.)));
        assert!(cx.debug_bounds("effort-slider").is_none());
        let ultracode = cx.debug_bounds("ultracode-row").expect("ultracode is in the menu");
        assert_eq!(ultracode.size.height, px(36.), "its name alone");
        // Without the trial feature prompt-tools: no button of the tools, and no Fast.
        assert!(cx.debug_bounds("pick-tools").is_none());
        assert!(cx.debug_bounds("fast-row").is_none());
        assert!(cx.debug_bounds("pending-dot").is_none());
        click(ultracode, cx);
        assert_eq!(picks(&root, cx).ultracode, Some(true));
        // To be switched to: the dot on the button says so, and its row nothing.
        assert!(bounds(&root, "pending-dot", cx).is_some());
        let ultracode = cx.debug_bounds("ultracode-row").expect("the menu stays open");
        assert_eq!(ultracode.size.height, px(36.));
        let max = bounds(&root, "effort-row-4", cx).expect("the menu stays open");
        click(max, cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("max"));
        assert!(bounds(&root, "effort-picker", cx).is_none());
    }

    // gasho-web's `usePicks` (`lib/drafts.ts`): what is picked stays with its session while another is open, and goes
    // once the session runs with it (the effects in `Composer`).
    #[test]
    fn what_is_picked_stays_with_its_session_and_goes_once_the_session_runs_with_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut other = live.machines.list[0].sessions[0].clone();
            other.session_id = "s2".into();
            live.machines.list[0].sessions.push(other);
            root.pick(Pick::Effort("max".into()), true, cx);
            root.pick(Pick::Model(Some("sonnet".into())), true, cx);
            root.open_session("m1", "s2", cx);
        });
        cx.run_until_parked();
        assert_eq!(picks(&root, cx), Picks::default());
        root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
        cx.run_until_parked();
        let kept = picks(&root, cx);
        assert_eq!(
            (kept.model.as_deref(), kept.effort.as_deref()),
            (Some("sonnet"), Some("max"))
        );
        // The session now at Max: only the model stays picked.
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list[0].sessions[0].effort = Some("max".into());
            root.settle_picks(cx);
        });
        let kept = picks(&root, cx);
        assert_eq!((kept.model.as_deref(), kept.effort), (Some("sonnet"), None));
    }

    /// Whether the toolbar's button `which` has the focus.
    fn focused(root: &Entity<Root>, which: Stop, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| {
            let focus = &root.read(cx).composer.read(cx).toolbar_focus;
            match which {
                Stop::Attach => focus.attach.is_focused(window),
                Stop::Model => focus.model.is_focused(window),
                Stop::Effort => focus.effort.is_focused(window),
                Stop::Tools => focus.tools.is_focused(window),
                Stop::Background => focus.background.is_focused(window),
                Stop::Send => focus.send.is_focused(window),
            }
        })
    }

    fn active(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
        root.read_with(cx, |root, cx| root.lit_list_row(cx))
    }

    // gasho-web's `focusRing` buttons: Tab goes from the message box to the files, the model and the effort level, and
    // Shift+Tab back.
    #[test]
    fn tab_goes_from_the_message_box_through_the_toolbar_s_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        bounds(&root, "pick-model", cx).expect("the model button is drawn");
        cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
        cx.run_until_parked();
        // The box's Tab (the tests' window does not hear its events).
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.input_event(INPUT, &InputEvent::Tab { back: false }, window, cx)
            })
        });
        cx.run_until_parked();
        assert!(focused(&root, Stop::Attach, cx));
        cx.simulate_keystrokes("tab");
        assert!(focused(&root, Stop::Model, cx));
        cx.simulate_keystrokes("tab");
        assert!(focused(&root, Stop::Effort, cx));
        cx.simulate_keystrokes("shift-tab shift-tab");
        assert!(focused(&root, Stop::Attach, cx));
        cx.simulate_keystrokes("shift-tab");
        assert!(cx.update(|window, cx| root.read(cx).focus(INPUT, cx).is_focused(window)));
    }

    // gasho-web's `focus-within:ring-white/25` (4rtofl/Gasho.Web#336): the box's ring is lit while the focus is in its
    // field or on a button of its toolbar, and at rest once the conversation is clicked.
    #[test]
    fn the_box_s_ring_is_lit_while_the_focus_is_within_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        bounds(&root, "pick-model", cx).expect("the model button is drawn");
        let within = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, cx| root.read(cx).focus_within_box(window, cx))
        };
        cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
        assert!(within(cx));
        cx.update(|window, cx| {
            let model = root.read(cx).composer.read(cx).toolbar_focus.model.clone();
            window.focus(&model, cx);
        });
        assert!(focused(&root, Stop::Model, cx));
        assert!(within(cx), "a button of the toolbar has it");
        root.update(cx, |root, cx| root.leave_box(cx));
        assert!(!within(cx), "the conversation was clicked");
    }

    // gasho-web's `ModelPicker`: ↓ on the button opens the list on the model picked; ↑↓ go round, letters find a model,
    // Enter picks it and gives the focus back to the button; Esc closes the list back to the button.
    #[test]
    fn the_model_list_takes_the_keys_as_gasho_web_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        bounds(&root, "pick-model", cx).expect("the model button is drawn");
        cx.update(|window, cx| {
            let model = root.read(cx).composer.read(cx).toolbar_focus.model.clone();
            window.focus(&model, cx);
        });
        cx.run_until_parked();
        assert!(focused(&root, Stop::Model, cx));
        cx.simulate_keystrokes("down");
        assert!(bounds(&root, "model-picker", cx).is_some());
        // 既定, Opus (used now), Sonnet, Haiku.
        assert_eq!(active(&root, cx), Some(1));
        cx.simulate_keystrokes("up up");
        assert_eq!(active(&root, cx), Some(3));
        cx.simulate_keystrokes("end home");
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("s");
        assert_eq!(active(&root, cx), Some(2));
        cx.simulate_keystrokes("enter");
        assert_eq!(picks(&root, cx).model.as_deref(), Some("sonnet"));
        assert!(bounds(&root, "model-picker", cx).is_none());
        assert!(focused(&root, Stop::Model, cx));
        cx.simulate_keystrokes("space");
        // Opened on the model picked.
        assert_eq!(active(&root, cx), Some(2));
        cx.simulate_keystrokes("escape");
        assert!(bounds(&root, "model-picker", cx).is_none());
        assert!(focused(&root, Stop::Model, cx));
        assert_eq!(picks(&root, cx).model.as_deref(), Some("sonnet"));
        // Tab closes it and goes on.
        cx.simulate_keystrokes("enter tab");
        assert!(bounds(&root, "model-picker", cx).is_none());
        assert!(focused(&root, Stop::Effort, cx));
    }

    /// Whether the toolbar's button `which`, which has the focus back, is ringed.
    fn ringed(root: &Entity<Root>, which: Stop, cx: &mut VisualTestContext) -> bool {
        assert!(focused(root, which, cx), "the focus is back on the button");
        cx.update(|window, cx| {
            let focus = &root.read(cx).composer.read(cx).toolbar_focus;
            let button = match which {
                Stop::Effort => &focus.effort,
                _ => &focus.model,
            };
            egpui::focus::is_focus_visible(button, window, cx)
        })
    }

    fn type_in_the_box(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("x");
    }

    // 4rtofl/Gasho.Epic#1847: the list occludes the window, whose own element hears nothing of what is pressed in it.
    #[test]
    fn a_model_picked_with_the_pointer_after_typing_leaves_no_ring_on_its_button() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        type_in_the_box(&root, cx);
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(model, cx);
        let sonnet = bounds(&root, "model-row-2", cx).expect("Sonnet is listed");
        click(sonnet, cx);
        assert_eq!(picks(&root, cx).model.as_deref(), Some("sonnet"));
        assert!(!ringed(&root, Stop::Model, cx), "picked with the pointer");

        cx.simulate_keystrokes("down home enter");
        assert_eq!(picks(&root, cx).model.as_deref(), Some("default"));
        assert!(ringed(&root, Stop::Model, cx), "picked with the keys");
    }

    // The effort menu, Radix's on gasho-web, is left as it was by 4rtofl/Gasho.Epic#1847.
    #[test]
    fn a_level_picked_with_the_pointer_leaves_its_button_ringed_after_typing_alone() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        let pick = |row: &'static str, cx: &mut VisualTestContext| {
            let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
            click(effort, cx);
            let level = bounds(&root, row, cx).expect("the levels are listed");
            click(level, cx);
        };
        pick("effort-row-0", cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("low"));
        assert!(!ringed(&root, Stop::Effort, cx), "no key was pressed");

        type_in_the_box(&root, cx);
        pick("effort-row-1", cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("medium"));
        assert!(ringed(&root, Stop::Effort, cx), "after typing");

        // An answer pressed in between is heard, as a browser hears it.
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = live.machines.list[0].clone();
            machine.sessions[0].permission_requests = serde_json::from_value(json!([
                {"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
                    {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
                ]}
            ]))
            .expect("a question");
            live.machines.list = vec![machine].into();
            root.sync_forms(cx);
            cx.notify();
        });
        type_in_the_box(&root, cx);
        let answer = bounds(&root, "option-0-1", cx).expect("the second answer");
        click(answer, cx);
        pick("effort-row-0", cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("low"));
        assert!(!ringed(&root, Stop::Effort, cx), "after typing and pressing an answer");
    }

    // Radix's menu: Enter on the button opens it on its first item; ↑↓ stop at the ends; Enter turns ultracode on and
    // keeps it open, and picks a level, closing it back to the button. Opened with the pointer, nothing is lit.
    // Ultracode in the effort menu: Gasho's, without the button of the tools (prompt-tools).
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_effort_menu_takes_the_keys_as_radix_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        click(effort, cx);
        assert!(bounds(&root, "effort-picker", cx).is_some());
        assert_eq!(active(&root, cx), None);
        cx.simulate_keystrokes("escape");
        assert!(focused(&root, Stop::Effort, cx));
        cx.simulate_keystrokes("enter");
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("up");
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("end down");
        // The levels, then ultracode.
        assert_eq!(active(&root, cx), Some(5));
        cx.simulate_keystrokes("enter");
        assert_eq!(picks(&root, cx).ultracode, Some(true));
        assert!(bounds(&root, "effort-picker", cx).is_some());
        cx.simulate_keystrokes("tab");
        assert!(bounds(&root, "effort-picker", cx).is_some());
        cx.simulate_keystrokes("m");
        assert_eq!(active(&root, cx), Some(1));
        cx.simulate_keystrokes("a");
        assert_eq!(active(&root, cx), Some(4));
        cx.simulate_keystrokes("space");
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("max"));
        assert!(bounds(&root, "effort-picker", cx).is_none());
        assert!(focused(&root, Stop::Effort, cx));
    }

    /// [`window`], its session in the Cyber Verification Program as `cvp` says (cvp-model-label, Gasho Canary's).
    fn cvp_window(app: &mut TestAppContext, cvp: Option<SessionCvp>) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window(app, None);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut list: Vec<MachineInfo> = live.machines.list.iter().cloned().collect();
            list[0].sessions[0].cvp = cvp;
            live.machines.list = list.into();
            cx.notify();
        });
        cx.run_until_parked();
        (root, cx)
    }

    fn shown_cvp(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<SessionCvp> {
        root.read_with(cx, |root, _| root.box_pickers().expect("the buttons are drawn").cvp)
    }

    // 4rtofl/Gasho.Epic#1069: the model button says "Opus 5.5 CVP" while the session runs in the Cyber Verification
    // Program in Gasho Canary (cvp-model-label), and why by the pointer, and the list so each Opus, Sonnet and
    // Mythos but not Haiku or Fable; else the model alone.
    #[cfg(feature = "canary")]
    #[test]
    fn the_model_button_says_cvp_while_the_session_runs_in_the_program() {
        let account = SessionCvp {
            enabled: true,
            tier: None,
            source: "account".into(),
        };
        let mut app = TestAppContext::single();
        let (root, cx) = cvp_window(&mut app, Some(account.clone()));
        assert!(bounds(&root, "pick-model", cx).is_some());
        let cvp = shown_cvp(&root, cx);
        assert_eq!(cvp.as_ref(), Some(&account));
        assert_eq!(cvp_model_label("Opus 5.5", cvp.as_ref()), "Opus 5.5 CVP");
        assert_eq!(cvp.as_ref().map(cvp_tip).as_deref(), Some("CVP が有効"));
        // Each model of the list as the program reaches it: not Haiku.
        let names = root.read_with(cx, |root, _| {
            row_names(&root.box_pickers().expect("the buttons are drawn"))
        });
        assert_eq!(names, ["既定", "Opus 5.5 CVP", "Sonnet 5.5 CVP", "Haiku 4.5"]);

        // The default by the model it runs, and the button by the model shown.
        let sonnet = Some(&account);
        let model = |name: &str| Choice {
            name: name.into(),
            ..Choice::default()
        };
        let default_on = |model: &str| Choice {
            name: model::default_name(Some(model)),
            default_on: Some(model.into()),
            ..Choice::default()
        };
        assert_eq!(
            cvp_name(&default_on("Sonnet 5.5"), sonnet),
            ("既定（Sonnet 5.5 CVP）".to_owned(), sonnet)
        );
        assert_eq!(
            cvp_name(&default_on("Fable 5.2"), sonnet),
            ("既定（Fable 5.2）".to_owned(), None)
        );
        assert_eq!(
            cvp_name(&model("Mythos 5.2"), sonnet),
            ("Mythos 5.2 CVP".to_owned(), sonnet)
        );
        assert_eq!(cvp_name(&model("Haiku 4.5"), sonnet), ("Haiku 4.5".to_owned(), None));
        i18n::use_language_on_this_thread(&i18n::ENGLISH);
        assert_eq!(
            cvp_name(&default_on("Sonnet 5.5"), sonnet),
            ("Default (Sonnet 5.5 CVP)".to_owned(), sonnet)
        );
        i18n::use_language_on_this_thread(&i18n::JAPANESE);

        let mut app = TestAppContext::single();
        let off = SessionCvp {
            enabled: false,
            tier: Some("defense".into()),
            source: "refusal".into(),
        };
        let (root, cx) = cvp_window(&mut app, Some(off));
        assert_eq!(shown_cvp(&root, cx), None, "Claude Code said it is not in the program");
        let mut app = TestAppContext::single();
        let (root, cx) = cvp_window(&mut app, None);
        assert_eq!(shown_cvp(&root, cx), None);
    }

    // Gasho has no cvp-model-label: the model alone, whatever the session says.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn gasho_says_the_model_alone_though_the_session_runs_in_the_program() {
        let account = SessionCvp {
            enabled: true,
            tier: None,
            source: "account".into(),
        };
        let mut app = TestAppContext::single();
        let (root, cx) = cvp_window(&mut app, Some(account));
        assert_eq!(shown_cvp(&root, cx), None);
        let names = root.read_with(cx, |root, _| {
            row_names(&root.box_pickers().expect("the buttons are drawn"))
        });
        assert_eq!(names, ["既定", "Opus 5.5", "Sonnet 5.5", "Haiku 4.5"]);
    }

    /// [`window`], whose box has the button of the tools (prompt-tools, Gasho Canary's).
    #[cfg(feature = "canary")]
    fn tools_window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        window(app, None)
    }

    // gasho-web's `ToolsPicker`: right of the effort button, a menu 288px wide 8px over it, titled ツール, with
    // Ultracode and Fast, whose switches keep it open; the effort menu has no ultracode.
    #[cfg(feature = "canary")]
    #[test]
    fn with_prompt_tools_the_button_of_the_tools_is_right_of_the_effort_level_and_its_switches_keep_it_open() {
        let mut app = TestAppContext::single();
        let (root, cx) = tools_window(&mut app);
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        let tools = cx.debug_bounds("pick-tools").expect("the button of the tools is drawn");
        assert!(tools.left() >= effort.right(), "{effort:?} {tools:?}");
        assert_eq!(tools.top(), effort.top());
        click(effort, cx);
        assert!(bounds(&root, "effort-picker", cx).is_some());
        assert!(cx.debug_bounds("ultracode-row").is_none());
        cx.simulate_keystrokes("escape");
        assert!(bounds(&root, "effort-picker", cx).is_none());

        click(tools, cx);
        let menu = bounds(&root, "tools-picker", cx).expect("the menu is open");
        assert_eq!(menu.size.width, px(290.));
        assert_eq!((menu.left(), menu.bottom()), (tools.left(), tools.top() - px(8.)));
        let ultracode = cx.debug_bounds("ultracode-row").expect("Ultracode is in the menu");
        let fast = cx.debug_bounds("fast-row").expect("Fast is in the menu");
        assert!(fast.top() >= ultracode.bottom());
        assert_eq!(
            (ultracode.size.height, fast.size.height),
            (px(36.), px(36.)),
            "names alone"
        );
        assert!(cx.debug_bounds("pending-dot").is_none());
        click(fast, cx);
        assert_eq!(picks(&root, cx).fast, Some(true));
        // To be switched to: the dot on the button says so, and its row nothing (4rtofl/Gasho.GPUI#769's 6).
        let dot = bounds(&root, "pending-dot", cx).expect("the dot");
        let tools = cx.debug_bounds("pick-tools").expect("the button of the tools is drawn");
        assert!(tools.contains(&dot.center()), "{dot:?} on {tools:?}");
        let fast = cx.debug_bounds("fast-row").expect("the menu stays open");
        assert_eq!(fast.size.height, px(36.));
        let ultracode = bounds(&root, "ultracode-row", cx).expect("the menu stays open");
        click(ultracode, cx);
        assert_eq!(picks(&root, cx).ultracode, Some(true));
        let fast = bounds(&root, "fast-row", cx).expect("the menu stays open");
        click(fast, cx);
        assert_eq!(picks(&root, cx).fast, Some(false));
    }

    // 6 while the session uses a tool: its row is its name alone too, and the button has no dot.
    #[cfg(feature = "canary")]
    #[test]
    fn the_row_of_a_tool_the_session_uses_is_its_name_alone() {
        let mut app = TestAppContext::single();
        let (root, cx) = tools_window(&mut app);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = live.machines.list[0].clone();
            machine.sessions[0].fast = true;
            live.machines.list = vec![machine].into();
            cx.notify();
        });
        let tools = bounds(&root, "pick-tools", cx).expect("the button of the tools is drawn");
        click(tools, cx);
        let fast = bounds(&root, "fast-row", cx).expect("Fast is in the menu");
        assert_eq!(fast.size.height, px(36.));
        assert!(cx.debug_bounds("pending-dot").is_none());
        // Turned off for the next message: the dot.
        click(fast, cx);
        assert_eq!(picks(&root, cx).fast, Some(false));
        assert!(bounds(&root, "pending-dot", cx).is_some());
    }

    // On Sonnet, the menu has no Fast.
    #[cfg(feature = "canary")]
    #[test]
    fn the_menu_of_the_tools_has_no_fast_on_sonnet() {
        let mut app = TestAppContext::single();
        let (root, cx) = tools_window(&mut app);
        root.update(cx, |root, cx| root.pick(Pick::Model(Some("sonnet".into())), true, cx));
        let tools = bounds(&root, "pick-tools", cx).expect("the button of the tools is drawn");
        click(tools, cx);
        assert!(bounds(&root, "tools-picker", cx).is_some());
        assert!(cx.debug_bounds("ultracode-row").is_some());
        assert!(cx.debug_bounds("fast-row").is_none());
    }

    // Tab goes on from the effort level to the tools; their menu takes the keys as the effort menu, but Enter and
    // Space turn the tool lit on or off and keep it open.
    #[cfg(feature = "canary")]
    #[test]
    fn the_menu_of_the_tools_takes_the_keys_as_radix_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = tools_window(&mut app);
        bounds(&root, "pick-tools", cx).expect("the button of the tools is drawn");
        cx.update(|window, cx| {
            let effort = root.read(cx).composer.read(cx).toolbar_focus.effort.clone();
            window.focus(&effort, cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        assert!(focused(&root, Stop::Tools, cx));
        cx.simulate_keystrokes("shift-tab");
        assert!(focused(&root, Stop::Effort, cx));
        cx.simulate_keystrokes("tab enter");
        assert!(bounds(&root, "tools-picker", cx).is_some());
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("down down");
        assert_eq!(active(&root, cx), Some(1));
        cx.simulate_keystrokes("enter");
        assert_eq!(picks(&root, cx).fast, Some(true));
        assert!(bounds(&root, "tools-picker", cx).is_some());
        cx.simulate_keystrokes("u");
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("space tab");
        assert_eq!(picks(&root, cx).ultracode, Some(true));
        assert!(bounds(&root, "tools-picker", cx).is_some());
        cx.simulate_keystrokes("escape");
        assert!(bounds(&root, "tools-picker", cx).is_none());
        assert!(focused(&root, Stop::Tools, cx));
    }

    // gasho-web's `onListKey`: → on 「その他のモデル」 opens the others, lit at the one picked, else at the first. ← and Esc
    // go back from them to 「その他のモデル」, and Esc closes the upper rows.
    #[cfg(feature = "canary")]
    #[test]
    fn the_arrows_open_the_other_models_and_go_back_as_esc_does_before_it_closes_the_list() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = live.machines.list[0].clone();
            let mut catalog = catalog_json();
            let other = json!({"value": "claude-opus-4-6", "displayName": "Opus 4.6", "overflow": true});
            catalog.as_array_mut().expect("a list").push(other);
            machine.model_catalog = serde_json::from_value(catalog).expect("the catalog");
            live.machines.list = vec![machine].into();
        });
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(model, cx);
        bounds(&root, "model-picker", cx).expect("the list is open");
        // Opus 5.5, Sonnet 5.5, Mythos 5.2, その他のモデル; or 戻る, Opus 4.8, Opus 4.6.
        let within = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            bounds(root, "model-picker", cx).expect("the list is open");
            cx.debug_bounds("model-row-3").is_none()
        };
        cx.simulate_keystrokes("home right left");
        assert_eq!(
            (within(&root, cx), active(&root, cx)),
            (false, Some(0)),
            "no other row opens"
        );
        for back in ["left", "escape"] {
            cx.simulate_keystrokes("end right");
            assert_eq!((within(&root, cx), active(&root, cx)), (true, Some(1)));
            cx.simulate_keystrokes("right");
            assert_eq!((within(&root, cx), active(&root, cx)), (true, Some(1)));
            cx.simulate_keystrokes(back);
            assert_eq!((within(&root, cx), active(&root, cx)), (false, Some(3)), "{back}");
        }
        cx.simulate_keystrokes("escape");
        assert!(bounds(&root, "model-picker", cx).is_none());
        assert!(focused(&root, Stop::Model, cx));

        // One of them picked is the one lit as they open again.
        cx.simulate_keystrokes("enter end right down enter");
        assert!(bounds(&root, "model-picker", cx).is_none());
        assert_eq!(picks(&root, cx).model.as_deref(), Some("claude-opus-4-6"));
        cx.simulate_keystrokes("enter end right");
        assert_eq!((within(&root, cx), active(&root, cx)), (true, Some(2)));
    }

    // 「「その他のモデル」から Opus 4.8 などを選べる」: the last row opens them in the list's place, 戻る goes back,
    // and picking one closes the list with it picked.
    #[cfg(feature = "canary")]
    #[test]
    fn the_other_models_open_from_the_last_row_and_one_of_them_is_picked() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = live.machines.list[0].clone();
            machine.model_catalog = serde_json::from_value(catalog_json()).expect("the catalog");
            live.machines.list = vec![machine].into();
            cx.notify();
        });
        cx.run_until_parked();
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(model, cx);
        bounds(&root, "model-picker", cx).expect("the list is open");
        // Opus 5.5, Sonnet 5.5, Mythos 5.2, その他のモデル.
        assert!(cx.debug_bounds("model-row-4").is_none());
        let more = cx.debug_bounds("model-row-3").expect("その他のモデル is the last row");
        click(more, cx);
        bounds(&root, "model-picker", cx).expect("the list stays open");
        assert!(
            cx.debug_bounds("model-row-3").is_none(),
            "戻る and the two other models"
        );
        let back = cx.debug_bounds("model-row-0").expect("戻る is the first row");
        click(back, cx);
        assert!(bounds(&root, "model-row-3", cx).is_some(), "back to the upper rows");
        click(cx.debug_bounds("model-row-3").unwrap(), cx);
        let opus_4_8 = bounds(&root, "model-row-1", cx).expect("Opus 4.8 is listed");
        click(opus_4_8, cx);
        assert_eq!(picks(&root, cx).model.as_deref(), Some("claude-opus-4-8"));
        assert!(bounds(&root, "model-picker", cx).is_none());
        // Opened again, it shows the upper rows.
        click(model, cx);
        bounds(&root, "model-picker", cx).expect("the list is open");
        assert!(cx.debug_bounds("model-row-3").is_some());
    }

    // `ModelPicker`'s rows: 「その他のモデル」 has a › and says the model picked among those it opens, with no check;
    // 戻る is lower (`min-h-[40px]`), with a ‹ and its name alone.
    #[cfg(feature = "canary")]
    #[test]
    fn the_row_of_the_other_models_and_the_row_back_from_them_are_gasho_web_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let mut machine = live.machines.list[0].clone();
            machine.model_catalog = serde_json::from_value(catalog_json()).expect("the catalog");
            live.machines.list = vec![machine].into();
            root.pick(Pick::Model(Some("claude-opus-4-8".into())), true, cx);
        });
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(model, cx);
        let more = bounds(&root, "model-row-3", cx).expect("その他のモデル is the last row");
        assert!(more.size.height >= px(48.), "{more:?}");
        assert!(cx.debug_bounds("model-note-3-Opus 4.8").is_some(), "the model picked");
        let into = cx.debug_bounds("model-more-3").expect("a › at its right");
        assert_eq!((into.size.width, into.right()), (px(16.), more.right() - px(12.)));
        for row in 0..4 {
            let check = format!("model-check-{row}").leak();
            assert!(cx.debug_bounds(check).is_none(), "no check on the row {row}");
        }

        click(more, cx);
        let back = bounds(&root, "model-row-0", cx).expect("戻る is the first row");
        assert_eq!(back.size.height, px(40.));
        let out = cx.debug_bounds("model-back-0").expect("a ‹ at its left");
        assert_eq!((out.size.width, out.left()), (px(16.), back.left() + px(12.)));
        assert!(
            cx.debug_bounds("model-note-0-その他のモデル").is_none(),
            "its name alone"
        );
        assert!(cx.debug_bounds("model-check-1").is_some(), "the model picked, Opus 4.8");
    }

    /// [`window`] of Codex with ten models, `height` high.
    fn low_window(app: &mut TestAppContext, height: f32) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window(app, None);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let models: Vec<_> = (0..10)
                .map(|i| json!({"id": format!("m{i}"), "name": format!("モデル {i}"), "efforts": ["low", "medium", "high", "xhigh", "max"]}))
                .collect();
            let mut machine = live.machines.list[0].clone();
            machine.agents = serde_json::from_value(json!({"codex": {
                "status": "available", "canLaunch": true, "operations": ["model", "effort"], "models": models
            }}))
            .expect("the agents");
            machine.sessions[0].agent = Some("codex".into());
            machine.sessions[0].model = Some("m0".into());
            live.machines.list = vec![machine].into();
            cx.notify();
        });
        cx.simulate_resize(size(px(1200.), px(height)));
        cx.run_until_parked();
        (root, cx)
    }

    // The smallest window is 480px high (`window_min_size`): the lists stay in it, and the keys bring the rows that do
    // not show into them.
    #[test]
    fn a_list_longer_than_its_room_stays_in_the_window_and_the_keys_bring_its_rows_into_it() {
        let shown =
            |row: Bounds<Pixels>, list: Bounds<Pixels>| row.top() >= list.top() && row.bottom() <= list.bottom();
        let mut app = TestAppContext::single();
        let (root, cx) = low_window(&mut app, 480.);
        let model = bounds(&root, "pick-model", cx).expect("the model button is drawn");
        click(model, cx);
        let list = bounds(&root, "model-picker", cx).expect("the list is open");
        assert!(list.top() >= px(8.) && list.size.height <= px(360.), "{list:?}");
        assert_eq!(list.bottom(), model.top() - px(8.));
        let last = cx.debug_bounds("model-row-9").expect("the last row is laid out");
        assert!(!shown(last, list), "{last:?} in {list:?}");
        cx.simulate_keystrokes("end");
        let last = bounds(&root, "model-row-9", cx).expect("the last row is drawn");
        assert!(shown(last, list), "{last:?} in {list:?}");
        cx.simulate_keystrokes("down");
        let first = bounds(&root, "model-row-0", cx).expect("the first row is drawn");
        assert!(shown(first, list), "round to {first:?} in {list:?}");
        cx.simulate_keystrokes("escape");

        // Radix's menu of the effort levels, with its title over them.
        let mut app = TestAppContext::single();
        let (root, cx) = low_window(&mut app, 320.);
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        click(effort, cx);
        let menu = bounds(&root, "effort-picker", cx).expect("the menu is open");
        assert!(menu.top() >= px(12.), "{menu:?}");
        assert_eq!(menu.bottom(), effort.top() - px(8.));
        let last = cx.debug_bounds("effort-row-4").expect("the last level is laid out");
        assert!(!shown(last, menu), "{last:?} in {menu:?}");
        cx.simulate_keystrokes("end");
        let last = bounds(&root, "effort-row-4", cx).expect("the last level is drawn");
        assert!(shown(last, menu), "{last:?} in {menu:?}");
        cx.simulate_keystrokes("home");
        let first = bounds(&root, "effort-row-0", cx).expect("the first level is drawn");
        assert!(shown(first, menu), "{first:?} in {menu:?}");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod send_tests {
    use serde_json::{Value, json};

    use super::super::Screen;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::*;

    /// What is sent with "hi" from the message box of a chat on `session`, of a working server with `agents`, with
    /// `picks`.
    fn sent(agents: Value, session: Value, picks: Picks) -> Value {
        sent_from("chat", agents, session, picks)
    }

    /// What is sent from the session screen's message box.
    fn sent_with_tools(session: Value, picks: Picks) -> Value {
        sent_from("default", json!({}), session, picks)
    }

    fn sent_from(profile: &'static str, agents: Value, session: Value, picks: Picks) -> Value {
        sent_on(json!({"agents": agents}), profile, session, picks)
    }

    /// What is sent from the box of `profile`, of a working server with the fields of `machine` besides its own.
    fn sent_on(machine: Value, profile: &'static str, session: Value, picks: Picks) -> Value {
        let (url, next) = ws_hub(&["session.input"]);
        let (sent_tx, sent_rx) = std::sync::mpsc::channel();
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                connect_for_test(root, &url, cx);
                let mut session = session.clone();
                session.as_object_mut().unwrap().extend(
                    json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "profile": profile})
                        .as_object()
                        .unwrap()
                        .clone(),
                );
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                let mut fields = json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "features": ["model", "effort", "ultracode", "fast", "files"],
                    "models": [{"id": "opus", "name": "Opus 5.5"}, {"id": "sonnet", "name": "Sonnet 5.5"}],
                    "sessions": [session]
                });
                fields
                    .as_object_mut()
                    .unwrap()
                    .extend(machine.as_object().unwrap().clone());
                live.machines.list = vec![serde_json::from_value(fields).expect("a machine")].into();
                live.follow_open_session();
                root.detail_mut().expect("the session is open").picks = picks.clone();
                root.message_box(cx).update(cx, |input, cx| input.set_text("hi", cx));
                root.send_input(cx);
            });
            sent_tx.send(next()).unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
        let mut sent = sent_rx.recv().unwrap();
        for key in ["type", "requestId", "machine", "sessionId", "text"] {
            sent.as_object_mut().unwrap().remove(key);
        }
        sent
    }

    // 「選んだモデルの value を SessionModel として送る」, only with the trial feature model-catalog (Gasho Canary's): an
    // older gasho-daemon takes none but the five.
    #[cfg(feature = "canary")]
    #[test]
    fn with_the_catalog_the_model_picked_is_sent_by_its_value() {
        let machine = json!({"modelCatalog": catalog_json()});
        let opus = json!({"model": "Opus 5.5", "effort": "high"});
        let mythos = Picks {
            model: Some("claude-mythos-5-2".into()),
            ..Picks::default()
        };
        assert_eq!(
            sent_on(machine.clone(), "default", opus.clone(), mythos.clone()),
            json!({"model": "claude-mythos-5-2"})
        );
        // On Mythos already: nothing to switch.
        let on_mythos = json!({"model": "Mythos 5.2", "effort": "high"});
        assert_eq!(sent_on(machine.clone(), "default", on_mythos, mythos), json!({}));
        // An effort level the model picked does not take is not sent.
        let to_sonnet = Picks {
            model: Some("sonnet".into()),
            effort: Some("max".into()),
            ..Picks::default()
        };
        assert_eq!(sent_on(machine, "default", opus, to_sonnet), json!({"model": "sonnet"}));
    }

    // 4rtofl/Gasho.GPUI#769's 2: a session on its default switches nothing with the model it stands for, though it was
    // picked while the session ran on another; from another model, the model itself is sent, not the default.
    #[test]
    fn the_model_the_default_stands_for_is_not_sent_from_a_session_on_its_default() {
        let opus = Picks {
            model: Some("opus".into()),
            ..Picks::default()
        };
        let on_default = json!({"model": "Opus 5.5 (default)", "effort": "high"});
        let on_sonnet = json!({"model": "Sonnet 5.5", "effort": "high"});
        // With Claude Code's list (Gasho Canary's), and with /model's names alone.
        for machine in [json!({"modelCatalog": catalog_of_opus()}), json!({})] {
            for profile in ["default", "chat"] {
                assert_eq!(
                    sent_on(machine.clone(), profile, on_default.clone(), opus.clone()),
                    json!({}),
                    "{profile}"
                );
                assert_eq!(
                    sent_on(machine.clone(), profile, on_sonnet.clone(), opus.clone()),
                    json!({"model": "opus"}),
                    "{profile}"
                );
            }
        }
    }

    /// Claude Code's list, whose default is Opus 5.5.
    fn catalog_of_opus() -> Value {
        json!([
            {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)",
             "effortLevels": ["low", "medium", "high"]},
            {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5",
             "effortLevels": ["low", "medium", "high"]},
            {"value": "sonnet", "displayName": "Sonnet 5.5", "effortLevels": ["low", "medium", "high"]}
        ])
    }

    #[test]
    fn a_chat_of_claude_code_switches_its_model_and_effort_level_when_sending() {
        let picks = Picks {
            model: Some("sonnet".into()),
            effort: Some("max".into()),
            ..Picks::default()
        };
        assert_eq!(
            sent(json!({}), json!({"model": "Opus 5.5", "effort": "high"}), picks),
            json!({"model": "sonnet", "effort": "max"})
        );
    }

    #[test]
    fn a_chat_of_an_agent_with_models_of_its_own_switches_among_them_when_sending() {
        let agents = json!({
            "codex": {
                "status": "available", "canLaunch": true, "operations": ["model", "effort"],
                "models": [
                    {"id": "a", "name": "A", "efforts": ["low", "medium"]},
                    {"id": "b", "name": "B", "efforts": ["high"], "defaultEffort": "high"}
                ]
            }
        });
        let session = json!({"agent": "codex", "model": "a", "agentEffort": "low"});
        let to_b = Picks {
            agent_model: Some("b".into()),
            ..Picks::default()
        };
        assert_eq!(
            sent(agents.clone(), session.clone(), to_b),
            json!({"agentModel": "b", "agentEffort": "high"})
        );
        // An effort level the model has not is not sent.
        let not_a_s = Picks {
            agent_effort: Some("high".into()),
            ..Picks::default()
        };
        assert_eq!(sent(agents, session, not_a_s), json!({}));
    }

    // Gasho has no button of the tools (prompt-tools): no `fast` is sent.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn gasho_sends_no_fast() {
        let on = Picks {
            fast: Some(true),
            ..Picks::default()
        };
        assert_eq!(
            sent_with_tools(json!({"model": "Opus 5.5", "effort": "high"}), on),
            json!({})
        );
    }

    // `session.input`'s `fast`: sent where it differs from what the session uses, with the button of the tools only
    // (Gasho Canary's), and not for Sonnet.
    #[cfg(feature = "canary")]
    #[test]
    fn fast_is_sent_with_the_button_of_the_tools_where_it_differs_from_the_session_s() {
        let on = Picks {
            fast: Some(true),
            ..Picks::default()
        };
        let opus = json!({"model": "Opus 5.5", "effort": "high"});
        assert_eq!(sent_with_tools(opus.clone(), on.clone()), json!({"fast": true}));
        let fast = json!({"model": "Opus 5.5", "effort": "high", "fast": true});
        assert_eq!(sent_with_tools(fast.clone(), on.clone()), json!({}));
        let off = Picks {
            fast: Some(false),
            ..Picks::default()
        };
        assert_eq!(sent_with_tools(fast, off), json!({"fast": false}));
        let to_sonnet = Picks {
            model: Some("sonnet".into()),
            ..on.clone()
        };
        assert_eq!(sent_with_tools(opus, to_sonnet), json!({"model": "sonnet"}));
        assert_eq!(sent_with_tools(json!({"model": "Sonnet 5.5"}), on), json!({}));
    }

    // 「API 接続のセッションのモデルピッカーに通常の Claude のモデルが出ず、切り替えられない」: no `model` is sent for a
    // session of an API connection, whatever was picked (gasho-web's `picked`), from a chat or the session screen.
    #[test]
    fn a_session_of_an_api_connection_sends_no_model() {
        let machine = json!({"canPickAccount": true, "accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}
        ]}}});
        let picks = Picks {
            model: Some("opus".into()),
            effort: Some("max".into()),
            ..Picks::default()
        };
        let session = json!({"account": "q1", "model": "qwen3", "effort": "high"});
        for profile in ["chat", "default"] {
            assert_eq!(
                sent_on(machine.clone(), profile, session.clone(), picks.clone()),
                json!({"effort": "max"}),
                "{profile}"
            );
        }
    }
}
