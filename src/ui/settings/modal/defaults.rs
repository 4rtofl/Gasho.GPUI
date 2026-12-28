// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「既定」: what new sessions start with, in one category (4rtofl/Gasho.Epic#1143): the agent, then each agent's model
//! and effort level. What was not picked is shown as nothing picked, and is not offered: picked once, it is not put back
//! to the working server's own from here.

use std::collections::HashMap;
use std::rc::Rc;

use egpui::TabItem;
use gasho_gpui::state::{AgentDefault, AgentDefaultField, CLAUDE, CODEX, OTHER_AGENTS, QWEN, agent_name};
use gpui::{AnyElement, Context, Div, FontWeight, KeyDownEvent, SharedString, div, prelude::*, px};

use super::super::{
    Change, EFFORTS, Page, Section, agent_default_problems, agent_effort_name, agent_efforts, agent_models, agent_says,
    default_agent, error, missing_model_card, nav::default_badge, offers,
};
use super::model_picker::{self, Offers};
use crate::ui::Root;
use crate::ui::gauge::Pick;
use crate::ui::info_tip::info_tip;
use crate::ui::session_tabs::mark_of;
use crate::ui::tab_stops::focusable;
use crate::ui::tabs::tab_bar;
use crate::ui::theme::{AMBER_400, MUTED_FG, RADIUS_XL, TwText, rgb};

/// What is said of the default agent.
const DEFAULT_AGENT: &str = concat!(
    "「＋」で起動するエージェントです。選んだエージェントを使えない working server では、Claude Code を起動します。",
    "どの端末でも同じです。"
);
/// What is said of Claude Code's model and effort level, which Gasho says apart ([`super::super::claude_cards`]).
const CLAUDE_CODE: &str = concat!(
    "新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと Effort です。",
    "モデルにその Effort が無いときは、そのモデルにある近い Effort で起動します。",
    "起動したあとは、入力欄でそのセッションだけ切り替えられます。開き直し・フォークには使いません。どの端末でも同じです。"
);

/// The agent new sessions start with, where there is one to pick, and what each agent's do.
pub(in crate::ui) fn sections(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    let live = page.live;
    let Some(server) = &live.machines.server else {
        return Vec::new();
    };
    let others = (server.agent_defaults.iter()).flat_map(|defaults| {
        (OTHER_AGENTS.into_iter())
            .filter(|agent| offers(&live.machines.list, agent))
            .map(move |agent| Defaults::other(agent, defaults, page))
    });
    default_agent_section(page, cx)
        .into_iter()
        .chain(
            std::iter::once(Defaults::claude(page))
                .chain(others)
                .map(|agent| agent_section(agent, page, cx)),
        )
        .collect()
}

fn default_agent_section(page: &Page, cx: &Context<Root>) -> Option<Div> {
    let settings = page.settings;
    let (current, agents) = default_agent(page.live);
    let current = current?;
    let tabs = (agents.iter().enumerate())
        .map(|(i, &agent)| {
            let face = div().flex().items_center().gap_2().children(mark_of(agent, 16.));
            tab(i, format!("default-agent-tab-{agent}"), face.child(agent_name(agent)))
        })
        .collect();
    let bar = Radios {
        stop: "default-agent-tabs".into(),
        selector: "default-agent-tabs".into(),
        at: agents.iter().position(|&agent| agent == current),
        tabs,
        pick: settings.agent.pending.is_none().then(|| {
            Rc::new(cx.listener(move |this, &i: &usize, _, cx| {
                this.set_default(Section::Agent, Some(agents[i]), cx);
            })) as Pick
        }),
    };
    Some(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .child(title(
                "agent",
                None,
                "既定のエージェント",
                None,
                DEFAULT_AGENT.into(),
                page,
                cx,
            ))
            .child(bar.render(page, cx))
            .children(error(settings.agent.error.as_ref())),
    )
}

/// What new sessions of an agent start with, and what it is picked from.
struct Defaults<'a> {
    agent: &'static str,
    models: Offers,
    model: &'a Change,
    /// The effort levels, by their IDs, and the one saved.
    efforts: Vec<&'a str>,
    effort: Option<&'a str>,
    effort_change: &'a Change,
    /// What the screen does not show otherwise: under the model, and in the place of the levels.
    of_model: Option<SharedString>,
    of_effort: Option<SharedString>,
    /// Why what is saved is not used as it is.
    problems: Vec<String>,
}

impl<'a> Defaults<'a> {
    fn claude(page: &Page<'a>) -> Self {
        let live = page.live;
        let machines = &live.machines.list;
        let models = Offers::of(CLAUDE, live);
        let missing = (model_picker::saved(CLAUDE, live).filter(|saved| !models.has(saved))).map(|saved| {
            let card = missing_model_card(saved);
            format!("{} は、{}。", card.name, card.description.unwrap_or_default())
        });
        let has_pro = (machines.iter()).any(|m| m.claude_subscription_type.as_deref() == Some("pro"));
        // Claude Code's list says what each account can use.
        let listed = machines.iter().any(|m| m.model_catalog.is_some());
        let effort = live.machines.server.as_ref().and_then(|s| s.default_effort.as_deref());
        Self {
            agent: CLAUDE,
            models,
            model: &page.settings.model,
            efforts: EFFORTS.iter().map(|(id, ..)| *id).collect(),
            effort,
            effort_change: &page.settings.effort,
            of_model: (has_pro && !listed).then(|| {
                concat!(
                    "Pro プランの working server では Fable を使えません。",
                    "既定のモデルが Fable でも、Claude Code の既定のモデルで起動します。"
                )
                .into()
            }),
            of_effort: None,
            problems: missing.into_iter().collect(),
        }
    }

    fn other(agent: &'static str, defaults: &'a HashMap<String, AgentDefault>, page: &Page<'a>) -> Self {
        let live = page.live;
        let saved = defaults.get(agent);
        let models = agent_models(&live.machines.list, agent);
        let model = saved.and_then(|saved| saved.model.as_deref());
        let effort = saved.and_then(|saved| saved.effort.as_deref());
        let listed = models.iter().find(|m| Some(m.id.as_str()) == model);
        let none = listed.filter(|m| m.efforts.is_empty());
        let mut efforts = agent_efforts(&models, listed.map(|m| m.id.as_str()));
        if none.is_none() {
            // The one saved is shown though the model has it no more, with why under it.
            let gone = effort.filter(|effort| !efforts.contains(effort));
            efforts.extend(gone);
        }
        let change = match agent {
            CODEX => &page.settings.codex,
            QWEN => &page.settings.qwen,
            _ => &page.settings.antigravity,
        };
        let name = agent_name(agent);
        Self {
            agent,
            models: Offers::of(agent, live),
            model: change,
            efforts,
            effort,
            effort_change: change,
            of_model: models
                .is_empty()
                .then(|| format!("{name} のセッションを開くと、{name} のモデルの一覧から選べます。").into()),
            // One saved for it is among the problems.
            of_effort: none
                .filter(|_| effort.is_none())
                .map(|m| format!("{} には Effort がありません。", m.name).into()),
            problems: agent_default_problems(agent, &models, saved),
        }
    }
}

fn agent_section(defaults: Defaults, page: &Page, cx: &Context<Root>) -> Div {
    let Defaults { agent, .. } = defaults;
    let says = if agent == CLAUDE {
        CLAUDE_CODE.into()
    } else {
        agent_says(agent)
    };
    let note = |words: SharedString| div().tw_text_xs().text_color(MUTED_FG()).child(words);
    let failed = |of: &'static str, change: &Change| {
        error(change.error.as_ref()).map(|e| e.debug_selector(move || format!("{agent}-{of}-error")))
    };
    let pending = defaults.model.pending.is_some();
    // One change is of both of them, but Claude Code's.
    let of_effort = (agent == CLAUDE)
        .then(|| failed("effort", defaults.effort_change))
        .flatten();
    let effort = match defaults.of_effort {
        Some(words) => Some(
            note(words)
                .debug_selector(move || format!("{agent}-no-effort"))
                .into_any_element(),
        ),
        None if defaults.efforts.is_empty() => None,
        None => {
            let pending = defaults.effort_change.pending.is_some();
            Some(efforts(agent, &defaults.efforts, defaults.effort, pending, page, cx))
        }
    };
    let badge = (default_agent(page.live).0 == Some(agent))
        .then(|| default_badge().debug_selector(move || format!("{agent}-default-badge")));
    div()
        .debug_selector(move || format!("{agent}-defaults"))
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .child(title(
            agent,
            mark_of(agent, 16.),
            agent_name(agent),
            badge,
            says,
            page,
            cx,
        ))
        .child(row(
            "モデル",
            page,
            model_picker::button(agent, &defaults.models, pending, page, cx),
        ))
        .children(defaults.of_model.map(note))
        .children(failed("model", defaults.model))
        .children(effort.map(|effort| row("Effort", page, effort)))
        .children(of_effort)
        .children(defaults.problems.into_iter().enumerate().map(|(i, problem)| {
            div()
                .debug_selector(move || format!("{agent}-problem-{i}"))
                .tw_text_xs()
                .text_color(rgb(AMBER_400))
                .child(problem)
        }))
}

/// The title of the section `key`, between `mark` and `badge`, and the 「i」 that `says` more of it, as
/// [`super::super::titled`] has them.
fn title(
    key: &str,
    mark: Option<Div>,
    name: &'static str,
    badge: Option<Div>,
    says: SharedString,
    page: &Page,
    cx: &Context<Root>,
) -> Div {
    let selector = format!("defaults-title-{key}");
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .font_weight(FontWeight::MEDIUM)
        .children(mark.map(|mark| mark.mr(px(2.))))
        .child(div().min_w_0().debug_selector(move || selector.clone()).child(name))
        .children(badge)
        .child(info_tip(
            format!("defaults-{key}"),
            name,
            says,
            &page.settings.stops,
            cx,
        ))
}

/// What is picked with `control`, its `name` beside it, or over it on a narrow page.
fn row(name: &'static str, page: &Page, control: impl IntoElement) -> Div {
    let control = div().min_w_0().flex().flex_col().child(control);
    div()
        .flex()
        .map(|b| {
            if page.narrow {
                b.flex_col().gap(px(6.))
            } else {
                b.items_center().gap_3()
            }
        })
        .child(div().flex_none().w(px(56.)).text_color(MUTED_FG()).child(name))
        .child(if page.narrow { control } else { control.flex_1() })
}

fn efforts(
    agent: &'static str,
    levels: &[&str],
    current: Option<&str>,
    pending: bool,
    page: &Page,
    cx: &Context<Root>,
) -> AnyElement {
    let ids: Vec<String> = levels.iter().map(|&id| id.to_owned()).collect();
    let tabs = (levels.iter().enumerate())
        .map(|(i, &id)| {
            let name = agent_effort_name(id).to_owned();
            tab(i, format!("{agent}-effort-tab-{id}"), div().child(name))
        })
        .collect();
    Radios {
        stop: format!("{agent}-effort-tabs").into(),
        selector: format!("{agent}-effort-bar").into(),
        at: levels.iter().position(|&id| Some(id) == current),
        tabs,
        pick: (!pending).then(|| {
            Rc::new(cx.listener(move |this, &i: &usize, _, cx| {
                if agent == CLAUDE {
                    this.set_default(Section::Effort, Some(&ids[i]), cx);
                } else {
                    this.set_agent_default(agent, AgentDefaultField::Effort, Some(&ids[i]), cx);
                }
            })) as Pick
        }),
    }
    .render(page, cx)
}

/// The tab at `i` of [`Radios`], which shows `face`.
fn tab(i: usize, selector: String, face: Div) -> TabItem {
    // In the place of the label, which is words alone: it takes no room itself, but for the gap after it.
    TabItem::new(i.to_string(), "").trailing(face.ml(px(-6.)).debug_selector(move || selector.clone()))
}

/// Tabs of which one is picked, or none yet. The keys come to the one picked, or to all of them, and ← → ↑ ↓ Home End
/// pick another.
struct Radios {
    stop: SharedString,
    selector: SharedString,
    tabs: Vec<TabItem>,
    at: Option<usize>,
    /// None while it cannot be changed.
    pick: Option<Pick>,
}

impl Radios {
    fn render(self, page: &Page, cx: &Context<Root>) -> AnyElement {
        let Self {
            stop: id,
            selector,
            tabs,
            at,
            pick,
        } = self;
        let stop = page.settings.stops.stop_in(id.clone(), &page.settings.scroll, cx);
        let count = tabs.len();
        let bar = tab_bar(id.clone(), tabs, at, pick.clone(), at.is_some().then_some(&stop.focus));
        let bar = div()
            .id(id)
            .debug_selector(move || selector.to_string())
            .flex()
            .flex_col()
            .rounded(px(RADIUS_XL))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                // The tabs take ← → Home End of the one picked themselves.
                let to = match (event.keystroke.key.as_str(), at) {
                    _ if event.keystroke.modifiers.modified() => return,
                    ("down", Some(at)) => (at + 1) % count,
                    ("up", Some(at)) => (at + count - 1) % count,
                    ("right" | "down" | "home" | "enter" | "space", None) => 0,
                    ("left" | "up" | "end", None) => count - 1,
                    _ => return,
                };
                cx.stop_propagation();
                if let Some(pick) = &pick {
                    pick(&to, window, cx);
                }
            })
            .child(bar);
        let bar = stop.drawn(bar);
        if at.is_some() {
            bar.into_any_element()
        } else {
            focusable(bar, &stop.focus)
        }
    }
}
