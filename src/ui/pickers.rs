//! The buttons of the model and the effort level in a message box that always has one of each picked, as gasho-web's
//! `useMessagePickers` (`plugins/message-pickers.tsx`) puts them in the SDK's MessageInput of Just Chat's chats, while
//! the Beta feature just-chat-pickers is on: the model list of the session screen's message box, and the effort level
//! on a slider ([`effort_slider`]). What is picked is kept in the session's [`Picks`] with the session screen's, and
//! switched to when the next message is sent: Claude Code's `model` and `effort`, or the `agentModel` and `agentEffort`
//! of an agent that lists its own models (Codex, Antigravity).

use gasho_gpui::model::{self, Choice, Current, KEEP, OwnSwitch};
use gasho_gpui::motion::Tween;
use gasho_gpui::state::{CLAUDE, MachineInfo, SessionInfo};
use gpui::{AnyElement, ClickEvent, FontWeight, Transformation, Window, div, percentage, prelude::*, px, rgb, rgba};

use super::anim::{GroupHoverExt, HoverColorsExt, Hovered, Listeners, PressExt, Pressed, TransitionExt as _};
use super::composer::{EFFORTS, ModelRow, render_models};
use super::effort_slider::{self, Change, Level, Slider};
use super::icons::icon;
use super::theme::*;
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
}

impl Pick {
    pub(super) fn keep(self, picks: &mut Picks) {
        match self {
            Self::Model(model) => picks.model = model,
            Self::Effort(effort) => picks.effort = Some(effort),
            Self::AgentModel(model) => picks.agent_model = model,
            Self::AgentEffort(effort) => picks.agent_effort = Some(effort),
        }
    }
}

/// What the buttons show.
#[derive(Debug, PartialEq)]
pub(super) struct Pickers {
    /// The models to pick from: none where the working server does not switch the model.
    pub(super) models: Vec<Choice>,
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
}

impl Pickers {
    pub(super) fn pick_model(&self, id: &str) -> Pick {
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

/// The buttons of `session`'s message box, with what is `picks`ed: none for an agent that neither is Claude Code nor
/// lists its own models.
pub(super) fn pickers(machine: &MachineInfo, session: &SessionInfo, picks: &Picks) -> Option<Pickers> {
    let agent = session.agent();
    let offers = |feature: &str| model::supports(&machine.features, feature) && machine.can_do(agent, feature);
    let own = machine
        .agents
        .get(agent)
        .map(|info| &info.models)
        .filter(|models| !models.is_empty());
    if let Some(own) = own {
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
        return Some(Pickers {
            model: next.model.clone().unwrap_or_default(),
            model_pending: switch.model.is_some(),
            efforts: (offers("effort") && !levels.is_empty()).then(|| Slider {
                levels,
                value: next.effort.clone(),
                current: session.agent_effort.clone(),
            }),
            note: (!switch.is_empty()).then(|| note(model_name, effort_name)),
            models,
            own: true,
            current: session.model.clone(),
        });
    }
    if agent != CLAUDE {
        return None;
    }
    let can_pick_fable = machine.claude_subscription_type.as_deref() != Some("pro");
    let fable = Current::Model("fable".into());
    let current = model::current(&machine.models, session.model.as_deref()).map(|current| {
        if !can_pick_fable && current == fable {
            Current::Keep
        } else {
            current
        }
    });
    let current_id = match &current {
        Some(Current::Model(id)) => Some(id.clone()),
        _ => None,
    };
    let picked = picks
        .model
        .as_deref()
        .filter(|m| *m != "default" && (can_pick_fable || *m != "fable"));
    let models = if offers("model") {
        model::claude_choices(
            &machine.models,
            current.as_ref(),
            session.model.as_deref(),
            can_pick_fable,
            picked,
        )
    } else {
        Vec::new()
    };
    let shown = picked
        .map(str::to_owned)
        .or_else(|| current_id.clone().filter(|id| models.iter().any(|m| m.id == *id)))
        .unwrap_or_else(|| KEEP.into());
    let effort = picks.effort.clone().or_else(|| session.effort.clone());
    let model_to = picked.filter(|m| Some(*m) != current_id.as_deref());
    let effort_to = picks.effort.as_ref().filter(|e| Some(*e) != session.effort.as_ref());
    let model_name = models.iter().find(|m| m.id == shown).map(|m| m.name.clone());
    let effort_name = EFFORTS
        .iter()
        .find(|(id, ..)| Some(*id) == effort.as_deref())
        .map(|(_, name, _)| (*name).to_owned());
    Some(Pickers {
        model: shown,
        model_pending: model_to.is_some(),
        efforts: offers("effort").then(|| Slider {
            levels: EFFORTS.iter().map(|(id, ..)| Level::of(id)).collect(),
            value: effort,
            current: session.effort.clone(),
        }),
        note: (model_to.is_some() || effort_to.is_some()).then(|| note(model_name, effort_name)),
        models,
        own: false,
        current: current_id,
    })
}

fn note(model: Option<String>, effort: Option<String>) -> String {
    let names: Vec<String> = [model, effort]
        .into_iter()
        .flatten()
        .filter(|n| !n.is_empty())
        .collect();
    format!("送るときに {} に切り替えます", names.join("・"))
}

/// The buttons, as gasho-web's `ModelPicker` (`components/ui/prompt-input.tsx`) and `EffortSlider` draw them: lower
/// and narrower where the window is not `wide` (Tailwind's `sm:`).
pub(super) fn render(
    pickers: &Pickers,
    enabled: bool,
    popover: Option<Popover>,
    wide: bool,
    on: &Listeners<Root>,
) -> Vec<AnyElement> {
    let mut buttons = Vec::new();
    if !pickers.models.is_empty() {
        let open = popover == Some(Popover::Model);
        let shown = pickers
            .models
            .iter()
            .find(|m| m.id == pickers.model)
            .or(pickers.models.first());
        let rows = open.then(|| {
            pickers
                .models
                .iter()
                .map(|m| ModelRow {
                    name: m.name.clone(),
                    description: m.description.clone(),
                    on: m.id == pickers.model,
                    now: m.now,
                    pick: pickers.pick_model(&m.id),
                })
                .collect()
        });
        buttons.push(
            div()
                .relative()
                .child(
                    button("pick-model", enabled, false, wide, true)
                        .pl_3()
                        .pr_2()
                        .child(
                            div()
                                .max_w(px(if wide { 152. } else { 112. }))
                                .truncate()
                                .child(shown.map(|m| m.name.clone()).unwrap_or_default()),
                        )
                        .child(model_chevron(open))
                        .when(pickers.model_pending, |b| b.child(pending_dot()))
                        .when(enabled, |b| {
                            b.on_click(on.listener(|this: &mut Root, _: &ClickEvent, _, cx| {
                                this.toggle_popover(Popover::Model, cx)
                            }))
                        }),
                )
                .child(render_models(rows, true, on))
                .into_any_element(),
        );
    }
    if let Some(slider) = &pickers.efforts {
        let open = popover == Some(Popover::EffortSlider);
        let pending = slider.pending();
        buttons.push(
            div()
                .relative()
                .child(
                    // gasho-web's `EffortPicker`, which does not shrink.
                    button("pick-effort", enabled, open, wide, false)
                        .px(px(if wide { 10. } else { 8. }))
                        .tooltip(super::tooltip::text(if pending {
                            "送るときに切り替えます"
                        } else {
                            "Effort"
                        }))
                        .child(lit_icon("gauge", 16., "pick-effort", open))
                        .child(
                            slider
                                .selected()
                                .map_or_else(|| "Effort".to_owned(), |level| level.name.clone()),
                        )
                        .when(wide, |b| b.child(lit_icon("chevron-down", 14., "pick-effort", open)))
                        .when(pending, |b| b.child(pending_dot()))
                        .when(enabled, |b| {
                            b.on_click(on.listener(|this: &mut Root, _: &ClickEvent, window: &mut Window, cx| {
                                this.toggle_effort_slider(window, cx)
                            }))
                        }),
                )
                .when(open, |b| b.child(effort_slider::render(slider, pickers.change(), on)))
                .into_any_element(),
        );
    }
    buttons
}

/// A button of the message box (gasho-web's `softBtn`): gray, lit under the pointer, and while what it opens is
/// `open`; shrinking while pressed where it `shrinks` (`active:scale-[0.94]`).
fn button(
    id: &'static str,
    enabled: bool,
    open: bool,
    wide: bool,
    shrinks: bool,
) -> Hovered<Pressed<gpui::Stateful<gpui::Div>>> {
    let lit = |b: gpui::StyleRefinement| b.bg(rgba(0xffffff12)).text_color(rgb(0xf5f5f5));
    div()
        .id(id)
        .debug_selector(move || id.into())
        .relative()
        .flex_none()
        .h(px(if wide { 36. } else { 40. }))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(12.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(SUBTLE_FG))
        .when(open, |b| b.bg(rgba(0xffffff12)).text_color(rgb(0xf5f5f5)))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.4))
        .press(if enabled && shrinks { 0.94 } else { 1. }, Tween::TRANSITION)
        .hover_group(id)
        .hover_now(move |b| if enabled { lit(b) } else { b })
}

/// An icon of a button, of the button's color (`currentColor`): lit with it.
fn lit_icon(name: &'static str, size: f32, button: &'static str, open: bool) -> impl IntoElement {
    let rest = if open { 0xf5f5f5 } else { SUBTLE_FG };
    icon(name, size, rgb(rest)).group_hover_now(button, |b| b.text_color(rgb(0xf5f5f5)))
}

/// The model button's chevron, of its color, which turns up while the list is open (`rotate-180`, `duration-200`).
fn model_chevron(open: bool) -> impl IntoElement {
    icon("chevron-down", 14., rgb(SUBTLE_FG))
        .group_hover_now("pick-model", |b| b.text_color(rgb(0xf5f5f5)))
        .with_transition(
            "chat-model-chevron",
            if open { 0.5 } else { 0. },
            Tween::TRANSITION.lasting(200),
            |icon, turned| {
                icon.map_element(|icon| icon.with_transformation(Transformation::rotate(percentage(turned))))
            },
        )
}

/// The dot on a button whose pick differs from what the session uses now (gasho-web's `PendingDot`).
fn pending_dot() -> impl IntoElement {
    div()
        .absolute()
        .top(px(6.))
        .right(px(4.))
        .size(px(6.))
        .rounded_full()
        .bg(rgb(AMBER_400))
}

#[cfg(test)]
mod tests {
    use gasho_gpui::state::{ModelOption, SessionProfile};
    use serde_json::json;

    use super::*;

    /// A working server whose Claude Code switches the model, the effort level and ultracode, with /model's names.
    fn machine() -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "features": ["model", "effort", "ultracode", "files"],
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

    fn names(slider: &Slider) -> Vec<&str> {
        slider.levels.iter().map(|level| level.name.as_str()).collect()
    }

    #[test]
    fn a_chat_of_claude_code_picks_among_its_models_and_effort_levels_and_says_what_it_switches_when_sending() {
        let m = machine();
        let s = chat("Opus 5.5", Some("high"));
        let p = pickers(&m, &s, &Picks::default()).unwrap();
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
        let p = pickers(&m, &s, &picked).unwrap();
        assert_eq!((p.model.as_str(), p.model_pending), ("sonnet", true));
        assert!(p.efforts.as_ref().unwrap().pending());
        assert_eq!(p.note.as_deref(), Some("送るときに Sonnet 5.5・Max に切り替えます"));
        // The effort level alone: the note names the model it stays on.
        let effort = Picks {
            effort: Some("max".into()),
            ..Picks::default()
        };
        let p = pickers(&m, &s, &effort).unwrap();
        assert!(!p.model_pending);
        assert_eq!(p.note.as_deref(), Some("送るときに Opus 5.5・Max に切り替えます"));
    }

    #[test]
    fn the_buttons_are_of_what_the_working_server_switches_and_fable_only_where_it_can_be_picked() {
        let mut m = machine();
        m.features = vec!["model".into()];
        let p = pickers(&m, &chat("Opus 5.5", None), &Picks::default()).unwrap();
        assert!(p.efforts.is_none());
        assert!(!p.models.is_empty());
        m.features = vec!["effort".into()];
        let p = pickers(&m, &chat("Opus 5.5", None), &Picks::default()).unwrap();
        assert!(p.models.is_empty());
        assert!(p.efforts.is_some());

        // On Pro, Fable is none of the models: a session on it keeps it.
        let mut pro = machine();
        pro.models.push(ModelOption {
            id: "fable".into(),
            name: "Fable 5".into(),
        });
        pro.claude_subscription_type = Some("pro".into());
        let p = pickers(&pro, &chat("Fable 5", None), &Picks::default()).unwrap();
        assert_eq!(
            ids(&p.models),
            [format!("{KEEP}*"), "opus".into(), "sonnet".into(), "haiku".into()]
        );
        assert_eq!(p.models[0].name, "Fable 5");
        assert_eq!(p.model, KEEP);
        pro.claude_subscription_type = Some("max".into());
        let p = pickers(&pro, &chat("Fable 5", None), &Picks::default()).unwrap();
        assert_eq!(ids(&p.models), ["opus", "fable*", "sonnet", "haiku"]);

        // An agent other than Claude Code that lists no models of its own has none.
        let codex = SessionInfo {
            agent: Some("codex".into()),
            ..chat("gpt-6", None)
        };
        assert_eq!(pickers(&machine(), &codex, &Picks::default()), None);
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
        let p = pickers(&m, &s, &Picks::default()).unwrap();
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
        let p = pickers(&m, &s, &b).unwrap();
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
        let p = pickers(&m, &xhigh, &Picks::default()).unwrap();
        assert_eq!(names(p.efforts.as_ref().unwrap()), ["xHigh", "Low", "Medium"]);

        // Where Codex switches no effort level, there is no slider.
        m.agents.get_mut("codex").unwrap().operations = Some(vec!["model".into()]);
        assert_eq!(pickers(&m, &s, &Picks::default()).unwrap().efforts, None);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use std::time::Duration;

    use gasho_gpui::state::JUST_CHAT_PICKERS;
    use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{INPUT, Screen};
    use super::*;

    /// A window 1200px wide on a session at the effort level High, of a chat where `profile` says so, with the Beta
    /// feature just-chat-pickers `on` or off.
    fn window<'a>(
        app: &'a mut TestAppContext,
        profile: Option<&str>,
        on: bool,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        window_at(app, profile, on, "high")
    }

    fn window_at<'a>(
        app: &'a mut TestAppContext,
        profile: Option<&str>,
        on: bool,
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
                    "features": ["model", "effort", "ultracode", "files"],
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
            live.machines.beta = serde_json::from_value(json!({
                "channel": "beta",
                "features": [{
                    "id": JUST_CHAT_PICKERS, "name": "", "description": "", "epic": "4rtofl/Gasho.Epic#649",
                    "status": "trial", "default": false, "requires": {}, "on": on, "chosen": on, "enabled": on,
                    "missing": []
                }]
            }))
            .expect("the Beta features");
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
    // its rows at least 48px high; what is picked is switched to when sending, which the line under the box says.
    #[test]
    fn a_chat_s_model_list_opens_over_its_button_and_what_is_picked_is_said_under_the_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, Some("chat"), true);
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
        assert!(sonnet.size.height >= px(48.), "{sonnet:?}");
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

    // gasho-web's EffortSlider: 288px wide, 8px over its button; the thumb's middle goes from 8px to 8px short of the
    // ends of the slider, 264px wide; the keys, a click on a level's name and a press on the slider pick a level, and
    // it stays open until Esc, which gives the keys back to the message box.
    #[test]
    fn a_chat_s_effort_slider_takes_the_keys_a_name_and_a_press() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, Some("chat"), true);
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
        assert!(cx.debug_bounds("effort-now").is_some());

        cx.simulate_keystrokes("right");
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("xhigh"));
        assert_eq!(thumb_at(cx), px(8. + 0.75 * 248.));
        assert!(cx.debug_bounds("effort-now").is_none());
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
        let (root, cx) = window_at(&mut app, Some("chat"), true, "turbo");
        let effort = bounds(&root, "pick-effort", cx).expect("the effort button is drawn");
        click(effort, cx);
        assert!(bounds(&root, "effort-slider", cx).is_some());
        cx.simulate_keystrokes("home");
        assert_eq!(picks(&root, cx).effort, None);
        let low = bounds(&root, "effort-level-0", cx).expect("the names are drawn");
        click(low, cx);
        assert_eq!(picks(&root, cx).effort.as_deref(), Some("low"));
    }

    // gasho-web's MessageInput has no buttons without `pickers` on: the Beta feature just-chat-pickers off, a chat's
    // message box has neither the session screen's nor its own.
    #[test]
    fn a_chat_has_no_model_or_effort_button_while_the_beta_feature_is_off() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, Some("chat"), false);
        assert!(bounds(&root, "pick-model", cx).is_none());
        assert!(cx.debug_bounds("pick-effort").is_none());
        for popover in [Popover::Model, Popover::Effort, Popover::EffortSlider] {
            root.update(cx, |root, _| root.popover = Some(popover));
            assert!(bounds(&root, "model-picker", cx).is_none());
            assert!(cx.debug_bounds("effort-picker").is_none());
            assert!(cx.debug_bounds("effort-slider").is_none());
        }
    }

    // The session screen's message box is as it was: its model list 288px wide with rows as high as their names, the
    // effort level in a list, and no line under the box.
    #[test]
    fn the_session_screen_s_buttons_stay_as_they_are_with_the_beta_feature_on() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, None, true);
        assert!(bounds(&root, "pick-model", cx).is_none(), "the chat's buttons");
        root.update(cx, |root, _| root.popover = Some(Popover::Model));
        let list = bounds(&root, "model-picker", cx).expect("the session screen's list is open");
        assert_eq!(list.size.width, px(288.));
        let row = cx.debug_bounds("model-row-0").expect("a model is listed");
        assert!(row.size.height < px(48.), "{row:?}");
        root.update(cx, |root, cx| root.pick(Pick::Model(Some("sonnet".into())), true, cx));
        assert!(bounds(&root, "chat-said", cx).is_none());
        root.update(cx, |root, _| root.popover = Some(Popover::Effort));
        assert!(bounds(&root, "effort-picker", cx).is_some());
        assert!(cx.debug_bounds("effort-slider").is_none());
    }
}

#[cfg(all(test, target_os = "linux"))]
mod send_tests {
    use serde_json::{Value, json};

    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::{INPUT, Screen};
    use super::*;

    /// What is sent with "hi" from the message box of a chat on `session`, of a working server with `agents`, with
    /// `picks`.
    fn sent(agents: Value, session: Value, picks: Picks) -> Value {
        let (url, next) = ws_hub(&["session.input"]);
        let (sent_tx, sent_rx) = std::sync::mpsc::channel();
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                connect_for_test(root, &url, cx);
                let mut session = session.clone();
                session.as_object_mut().unwrap().extend(
                    json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "profile": "chat"})
                        .as_object()
                        .unwrap()
                        .clone(),
                );
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = vec![
                    serde_json::from_value(json!({
                        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                        "features": ["model", "effort", "ultracode", "files"],
                        "models": [{"id": "opus", "name": "Opus 5.5"}, {"id": "sonnet", "name": "Sonnet 5.5"}],
                        "agents": agents, "sessions": [session]
                    }))
                    .expect("a machine"),
                ]
                .into();
                live.follow_open_session();
                root.detail_mut().expect("the session is open").picks = picks.clone();
                root.inputs[INPUT].update(cx, |input, cx| input.set_text("hi", cx));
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
}
