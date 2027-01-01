// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! orchestration (4rtofl/Gasho.Epic#1735), Gasho Canary's: the launch form's 「オーケストレーション」, which starts the
//! session as an orchestrator, and the model that one starts with, where gasho-daemon takes it ([`can_orchestrate`]).
//! The orchestrator's agent and account are the form's own.

use gasho_gpui::i18n;
use gasho_gpui::launch::{Orchestration, form_account};
use gasho_gpui::state::{CLAUDE, MachineInfo};
use gasho_gpui::trial::orchestration::{ModelChoice, can_orchestrate, commander, orchestrates};
use gasho_gpui::usage::now_ms;
use gpui::{Context, Div, Stateful, div, prelude::*};

use super::super::anim::Hovered;
use super::super::dialogs::{self, Control, Stop, field_label, pressable_button};
use super::super::select::{SelectOption, select_in_dialog};
use super::super::theme::{MUTED_FG, TwText, switch};
use super::super::{LaunchPlacement, Launcher, Live, Root, Screen};
use super::{Drawn, selected_machine, tool_panel};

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
    if !can_orchestrate(machine, launcher.effective_agent(machine, live)) {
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
    if !can_orchestrate(machine, launcher.effective_agent(machine, live)) {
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
                .child(div().tw_text_sm().child(i18n::text("orchestration-title")))
                .child(
                    div()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(i18n::text("orchestration-about")),
                ),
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
    Some(panel.child(
        field_label(i18n::text("orchestration-commander-model")).child(select_in_dialog(
            "launch-model",
            drawn.handle(Control::LaunchModel),
            options,
            Some(selected),
            drawn.pick(move |this, i, cx| this.pick_launch_model(&agent, ids[i].as_deref(), cx)),
        )),
    ))
}

/// Whether the menu of a 「＋」 that starts on `machine` has [`menu_item`].
pub(in crate::ui) fn in_menu(machine: &MachineInfo) -> bool {
    machine.connected && machine.can_launch && machine.can_launch_orchestration
}

pub(in crate::ui) fn menu_item(lit: bool) -> Hovered<Stateful<Div>> {
    let id = "menu-launch-orchestration";
    dialogs::menu_item(id, "workflow", i18n::text("orchestration-launch"), true, false, lit)
        .debug_selector(move || id.into())
}

impl Root {
    /// Opens the launch form on the folder of the worktree `key`, with orchestration on: of Claude Code, where a session
    /// is of an agent that cannot be the orchestrator unless another is picked.
    pub(in crate::ui) fn open_orchestration(&mut self, key: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let entries = live.machines.list.worktrees();
        let Some(target) = entries.iter().find(|e| e.key == key).filter(|_| !live.modal_busy(cx)) else {
            return;
        };
        let (machine, folder) = (target.machine_id.clone(), target.path.clone());
        self.open_launcher(&machine, &folder, LaunchPlacement::Modal, cx);
        if let Screen::Connected(live) = &self.screen
            && let Some(launcher) = live.launcher(cx)
            && selected_machine(live, launcher).is_some_and(|m| !orchestrates(launcher.effective_agent(m, live)))
        {
            self.pick_launch_agent(CLAUDE, cx);
        }
        self.toggle_orchestration(cx);
    }

    /// Turns 「オーケストレーション」 on, picking the orchestrator set in the settings where it can start here, or off.
    /// Claude Code's question whether to trust the folder goes, as it was asked of the launch before.
    fn toggle_orchestration(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(launcher) = live.launcher(cx).filter(|l| !l.busy()) else {
            return;
        };
        let set = selected_machine(live, launcher).and_then(|machine| commander(&live.machines, machine));
        live.change_launcher(cx, |launcher| {
            let form = (launcher.agent, launcher.account.take());
            (launcher.agent, launcher.account) = launcher.orchestration.switch(form, set);
            launcher.flow.cancel();
            launcher.error = None;
        });
        cx.notify();
    }

    /// Picks the model of `agent` the orchestrator starts with, or none for its default; Claude Code's question goes,
    /// as in [`Self::toggle_orchestration`].
    pub(super) fn pick_launch_model(&mut self, agent: &str, model: Option<&str>, cx: &mut Context<Self>) {
        if !self.launcher_free(cx) {
            return;
        }
        self.change_launcher(cx, |launcher| {
            launcher.orchestration.pick_model(agent, model);
            launcher.flow.cancel();
            launcher.error = None;
        });
        cx.notify();
    }
}
