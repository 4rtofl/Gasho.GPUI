// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! orchestration (4rtofl/Gasho.Epic#1735), Gasho Canary's: the launch form's 「オーケストレーション」, which starts the
//! session as an orchestrator, and the model that one starts with, where gasho-daemon takes it
//! ([`MachineInfo::can_launch_orchestration`]). The orchestrator's agent and account are the form's own.

use gasho_gpui::launch::{Orchestration, form_account};
use gasho_gpui::state::MachineInfo;
use gasho_gpui::trial::orchestration::{ModelChoice, commander};
use gasho_gpui::usage::now_ms;
use gpui::{Context, Div, div, prelude::*};

use super::super::dialogs::{Control, Stop, field_label, pressable_button};
use super::super::select::{SelectOption, select};
use super::super::theme::{MUTED_FG, TwText, switch};
use super::super::{Launcher, Live, Root, Screen};
use super::{Drawn, selected_machine, tool_panel};

const TITLE: &str = "オーケストレーション";
const ABOUT: &str =
    "このセッションが司令塔になり、ほかのエージェントやモデルのセッションに作業を任せて、結果をまとめます。";
const MODEL: &str = "司令塔のモデル";

/// The agent the form starts, and the models it can start with there.
fn models<'a>(live: &'a Live, launcher: &Launcher, machine: &MachineInfo) -> (&'a str, Vec<ModelChoice>) {
    let agent = launcher.effective_agent(machine, live);
    let account = form_account(machine, agent, launcher.account.as_deref());
    let choices = launcher
        .orchestration
        .choices(&live.machines, machine, agent, account.as_deref(), now_ms());
    (agent, choices)
}

pub(in crate::ui) fn asked(live: &Live, launcher: &Launcher, machine: &MachineInfo) -> Option<Orchestration> {
    let agent = launcher.effective_agent(machine, live);
    let account = form_account(machine, agent, launcher.account.as_deref());
    launcher
        .orchestration
        .launch(&live.machines, machine, agent, account.as_deref(), now_ms())
}

pub(in crate::ui) fn stops(live: &Live, launcher: &Launcher, machine: &MachineInfo) -> Vec<(Stop, bool)> {
    if !machine.can_launch_orchestration {
        return vec![];
    }
    let free = !launcher.busy();
    let mut stops = vec![(Stop::Control(Control::LaunchOrchestration), free)];
    if launcher.orchestration.on && !models(live, launcher, machine).1.is_empty() {
        stops.push((Stop::Control(Control::LaunchModel), free));
    }
    stops
}

pub(in crate::ui) fn render(live: &Live, launcher: &Launcher, machine: &MachineInfo, drawn: &Drawn) -> Option<Div> {
    if !machine.can_launch_orchestration {
        return None;
    }
    let (on, free) = (launcher.orchestration.on, !drawn.busy);
    let row = div()
        .id("launch-orchestration")
        .debug_selector(|| "launch-orchestration".into())
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .when(free, |row| row.cursor_pointer())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().tw_text_sm().child(TITLE))
                .child(div().tw_text_xs().text_color(MUTED_FG()).child(ABOUT)),
        )
        .child(switch("launch-orchestration-switch", on, free));
    let panel = tool_panel().gap_3().child(pressable_button(
        row,
        drawn.get(Control::LaunchOrchestration),
        free,
        drawn.cx,
        |this, _, cx| this.toggle_orchestration(cx),
    ));
    let (agent, choices) = models(live, launcher, machine);
    if !on || choices.is_empty() {
        return Some(panel);
    }
    let selected = launcher.orchestration.picked(agent, &choices);
    let agent = agent.to_owned();
    let (ids, options): (Vec<_>, Vec<_>) = choices
        .into_iter()
        .map(|choice| (choice.id, SelectOption::new(choice.name)))
        .unzip();
    Some(panel.child(field_label(MODEL).child(select(
        "launch-model",
        drawn.handle(Control::LaunchModel),
        options,
        Some(selected),
        drawn.pick(move |this, i, cx| this.pick_launch_model(&agent, ids[i].as_deref(), cx)),
    ))))
}

impl Root {
    /// Turns 「オーケストレーション」 on, picking the orchestrator set in the settings where it can start here, or off.
    /// Claude Code's question whether to trust the folder goes, as it was asked of the launch before.
    fn toggle_orchestration(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let set =
            (live.launcher.as_ref()).and_then(|launcher| commander(&live.machines, selected_machine(live, launcher)?));
        let Some(launcher) = live.launcher.as_mut().filter(|l| !l.busy()) else {
            return;
        };
        let form = (launcher.agent, launcher.account.take());
        (launcher.agent, launcher.account) = launcher.orchestration.switch(form, set);
        launcher.flow.cancel();
        launcher.error = None;
        cx.notify();
    }

    /// Picks the model of `agent` the orchestrator starts with, or none for its default; Claude Code's question goes,
    /// as in [`Self::toggle_orchestration`].
    pub(super) fn pick_launch_model(&mut self, agent: &str, model: Option<&str>, cx: &mut Context<Self>) {
        let Some(launcher) = self.launcher_mut().filter(|l| !l.busy()) else {
            return;
        };
        launcher.orchestration.pick_model(agent, model);
        launcher.flow.cancel();
        launcher.error = None;
        cx.notify();
    }
}
