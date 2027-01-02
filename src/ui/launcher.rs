// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The form that starts a session on a working server, as in gasho-web's `views/launch.tsx`: the working server, the
//! name, the agent, the account and the folder, picked in fields as a browser's `<select>` is, with the tools that make
//! a folder or clone a repository into the chosen one first, and Claude Code's question whether to trust the folder.
//! Tab goes through all of them in the order they show (gasho-web's form is all HTML controls).

use crate::ui::theme::{AMBER, AMBER_100, AMBER_200, HIGHLIGHT, alpha, rgb, soft, well};
use std::borrow::Cow;
use std::rc::Rc;

use gasho_gpui::folders::{
    child_path, daemon_at_least, folder_choices, folder_name_problem, repo_folder_name, repo_problem,
};
use gasho_gpui::i18n::{self, FluentValue};
use gasho_gpui::launch::{LaunchFlow, account_choices, agent_choices, launch_account, offers_agent_choice};
use gasho_gpui::state::{
    AgentAccount, CLAUDE, CODEX, ClientToHub, CommandResult, MachineAgents as _, MachineInfo, agent_name,
};
use gasho_gpui::usage::{account_usage_line, now_ms};
use gpui::{
    AnyElement, App, Context, Div, Entity, Font, FontWeight, SharedString, Stateful, StyledText, TextRun, Window, div,
    prelude::*, px,
};

use super::accounts::account_choice_name;
use super::anim::{self, GroupHoverExt, HoverColorsExt, Hovered, Slots};
use super::dialogs::{
    Control, DIALOG_TIP, DialogFocus, Stop, field_label, pressable_button, primary, secondary, sent_field, tipped_label,
};
use super::fonts::mono_text;
use super::icons::icon;
use super::info_tip::info_tip_at;
use super::select::{OnPick, SelectOption, select_in_dialog};
use super::theme::*;
use super::{CLONE_AS, CLONE_REPO, FOLDER, FOLDER_NAME, LAUNCH_NAME, Live, Root, Screen, ScrollFocus, trial};

#[cfg(feature = "canary")]
pub(super) mod orchestration;
#[cfg(all(test, target_os = "linux"))]
mod orchestration_tests;
mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

pub(super) use view::{LaunchFormView, LaunchForms, LaunchOpen, LaunchPlacement, Launcher, Tool};

/// The name of the folder field, by its id.
const FOLDER_LABEL: &str = "common-folder";
/// What the field of a folder typed in says while empty (gasho-web's `placeholder`), by its id.
pub(super) const FOLDER_PLACEHOLDER: &str = "clone-launch-folder-example";
/// What the field of the repository to clone says while empty, by its id.
pub(super) const REPO_PLACEHOLDER: &str = "clone-launch-repo-example";
/// The most a session's name takes (gasho-web's `maxLength={60}`).
pub(super) const NAME_MAX: usize = 60;

/// The working servers a session can be started on.
fn candidates(live: &Live) -> Vec<&MachineInfo> {
    live.machines
        .list
        .iter()
        .filter(|m| m.connected && m.can_launch)
        .collect()
}

/// gasho-daemon 0.10.0 makes folders, clones, and answers Claude Code's question whether to trust a folder.
fn can_make(machine: &MachineInfo) -> bool {
    daemon_at_least(machine.daemon_version.as_deref(), 0, 10)
}

/// The working server the form starts on: the one picked while it can start one, else the first that can, as gasho-web
/// moves to it without a word (`candidates.find(…) ?? candidates[0]`).
pub(super) fn selected_machine<'a>(live: &'a Live, launcher: &Launcher) -> Option<&'a MachineInfo> {
    let candidates = candidates(live);
    candidates
        .iter()
        .find(|m| m.id == launcher.machine)
        .or(candidates.first())
        .copied()
}

/// The folder picked from the list, `None` for 「ほかのフォルダーを入力する…」: the one picked on the working server
/// shown, else that one's first, as gasho-web's `folder`.
pub(super) fn picked_folder(launcher: &Launcher, machine: &MachineInfo) -> Option<String> {
    match &launcher.folder {
        (on, folder) if *on == machine.id => folder.clone(),
        _ => machine.folders.first().cloned(),
    }
}

/// The folder the session starts in: the one picked, or the one typed in (gasho-web's `cwd`).
pub(super) fn launch_cwd(view: &LaunchFormView, machine: &MachineInfo, cx: &App) -> String {
    picked_folder(&view.form, machine).unwrap_or_else(|| view.fields[FOLDER].read(cx).text().trim().to_owned())
}

/// The tool open under the folder, while it can be used: a folder is picked and the working server can make one.
fn open_tool(launcher: &Launcher, machine: &MachineInfo, cwd: &str) -> Option<Tool> {
    launcher.tool.filter(|_| can_make(machine) && !cwd.is_empty())
}

/// Claude Code's question, while it was asked on the working server shown: moved to another, it is gone.
fn trust_asked<'a>(launcher: &'a Launcher, machine: &MachineInfo) -> Option<(&'a str, &'a [String])> {
    match &launcher.flow {
        LaunchFlow::NeedsTrust { launch, warnings } if launch.machine == machine.id => {
            Some((launch.cwd.as_str(), warnings.as_slice()))
        }
        _ => None,
    }
}

pub(super) fn visible_fields(live: &Live, view: &LaunchFormView, cx: &App) -> &'static [usize] {
    let launcher = &view.form;
    let Some(machine) = selected_machine(live, launcher) else {
        return &[];
    };
    // What was sent is passed over while it waits, as the dialogs' ([`Dialog::visible_fields`]).
    if launcher.started.is_some() || launcher.busy() {
        return &[];
    }
    let typed = picked_folder(launcher, machine).is_none();
    let cwd = launch_cwd(view, machine, cx);
    match (typed, open_tool(launcher, machine, &cwd)) {
        (false, None) => &[LAUNCH_NAME],
        (true, None) => &[LAUNCH_NAME, FOLDER],
        (false, Some(Tool::Folder)) => &[LAUNCH_NAME, FOLDER_NAME],
        (true, Some(Tool::Folder)) => &[LAUNCH_NAME, FOLDER, FOLDER_NAME],
        (false, Some(Tool::Clone)) => &[LAUNCH_NAME, CLONE_REPO, CLONE_AS],
        (true, Some(Tool::Clone)) => &[LAUNCH_NAME, FOLDER, CLONE_REPO, CLONE_AS],
    }
}

/// What Tab goes through in the form, in the order gasho-web's shows them, each with whether it can be used now (a
/// disabled control is passed over).
pub(super) fn stops(live: &Live, view: &LaunchFormView, cx: &App) -> Vec<(Stop, bool)> {
    let (launcher, inputs) = (&view.form, &view.fields);
    let control = |c: Control, usable: bool| (Stop::Control(c), usable);
    let busy = launcher.busy();
    let mut stops = vec![control(Control::Close, !busy)];
    let Some(machine) = selected_machine(live, launcher) else {
        return stops;
    };
    if launcher.started.is_some() {
        stops.push(control(Control::LaunchOpen, true));
        return stops;
    }
    let agent = launcher.effective_agent(machine, live);
    stops.push(control(Control::LaunchMachine, !busy));
    stops.push((Stop::Field(LAUNCH_NAME), !busy));
    if offers_agent_choice(machine) {
        stops.push(control(Control::LaunchAgent, !busy));
    }
    if !account_choices(machine, agent).is_empty() {
        stops.push(control(Control::LaunchAccount, !busy));
    }
    stops.extend(trial::launch_option_stops(live, launcher, machine));
    if agent == CLAUDE {
        stops.push(control(Control::Tip, true));
    }
    stops.push(control(Control::LaunchFolder, !busy));
    let picked = picked_folder(launcher, machine);
    if picked.is_none() {
        stops.push((Stop::Field(FOLDER), !busy));
    }
    let cwd = launch_cwd(view, machine, cx);
    if can_make(machine) {
        stops.push(control(Control::ToolFolder, !cwd.is_empty() && !busy));
        stops.push(control(Control::ToolClone, !cwd.is_empty() && !busy));
    }
    let typed = |i: usize| !inputs[i].read(cx).text().trim().is_empty();
    match open_tool(launcher, machine, &cwd) {
        Some(Tool::Folder) => {
            stops.push((Stop::Field(FOLDER_NAME), !busy));
            stops.push(control(Control::MakeFolder, !busy && typed(FOLDER_NAME)));
        }
        Some(Tool::Clone) => {
            stops.push((Stop::Field(CLONE_REPO), !busy));
            stops.push((Stop::Field(CLONE_AS), !busy));
            stops.push(control(Control::CloneHere, !busy && typed(CLONE_REPO)));
        }
        None => {}
    }
    if let Some((_, path, true)) = &launcher.made_notice
        && picked.as_ref() != Some(path)
    {
        stops.push(control(Control::PickMade, !busy));
    }
    if trust_asked(launcher, machine).is_some() {
        stops.push(control(Control::TrustCancel, true));
        stops.push(control(Control::Trust, !busy));
    } else {
        stops.push(control(Control::Launch, !busy && !cwd.is_empty()));
    }
    stops
}

/// What the name's field says while empty (gasho-web's `placeholder`): who names a session started without one.
pub(super) fn name_placeholder(machine: &MachineInfo, agent: &str) -> Cow<'static, str> {
    i18n::text(if agent == CODEX {
        "clone-launch-name-by-codex"
    } else if agent != CLAUDE || can_make(machine) {
        // gasho-daemon 0.10.0 and later name a session started without one after its first message.
        "clone-launch-name-by-message"
    } else {
        "clone-launch-name-example"
    })
}

/// The form `view`: as a dialog, or on the home. Under a dialog, the home's is drawn as it was, reached by nothing.
fn render(root: &Root, live: &Live, view: &LaunchFormView, cx: &Context<Root>) -> AnyElement {
    let placement = view.form.placement;
    let focus = live.launcher_at(placement, cx).then_some(&root.dialog_focus);
    let drawn = Drawn::new(focus, &view.form, root.sidebar.window_width, cx);
    match placement {
        LaunchPlacement::Modal => {
            root.parts.launch_motion.clear();
            content(live, view, &root.parts.launch_motion, drawn).into_any_element()
        }
        LaunchPlacement::Home => div()
            .id("home-launch-panel")
            .p_4()
            .rounded(px(RADIUS_2XL))
            .border_1()
            .border_color(border())
            .bg(alpha(SURFACE(), 0x80))
            .tw_text_sm()
            .child(content(live, view, &root.parts.screen_motion, drawn))
            .into_any_element(),
    }
}

/// What the form is drawn with.
pub(super) struct Drawn<'a> {
    focus: Option<&'a DialogFocus>,
    busy: bool,
    /// The window is as wide as Tailwind's `sm:` at least.
    wide: bool,
    cx: &'a Context<'a, Root>,
}

/// Tailwind's `sm:`: the window's width from which gasho-web's form sets the working server and the name side by side.
const SM: f32 = 640.;

impl<'a> Drawn<'a> {
    fn new(focus: Option<&'a DialogFocus>, launcher: &Launcher, window_width: f32, cx: &'a Context<'a, Root>) -> Self {
        Self {
            focus,
            busy: launcher.busy(),
            wide: window_width >= SM,
            cx,
        }
    }
}

impl Drawn<'_> {
    fn get(&self, control: Control) -> Option<&ScrollFocus> {
        self.focus.and_then(|focus| focus.get(&control))
    }

    /// The focus of a field that picks: a handle of its own while it is not reached (kept under a dialog).
    fn handle(&self, control: Control) -> ScrollFocus {
        (self.get(control).cloned()).unwrap_or_else(|| ScrollFocus::new(self.cx.focus_handle()))
    }

    /// What picking the `i`th option does, none while something waits for its answer.
    fn pick(&self, f: impl Fn(&mut Root, usize, &mut Context<Root>) + 'static) -> Option<OnPick> {
        (!self.busy).then(|| {
            let listener = self.cx.listener(move |this, &i: &usize, _, cx| f(this, i, cx));
            Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
        })
    }
}

/// What moves in it is laid out over `layer`.
fn content(live: &Live, view: &LaunchFormView, layer: &Slots, drawn: Drawn) -> Div {
    let launcher = &view.form;
    let candidates = candidates(live);
    // gasho-web's home form `text-sm font-medium`; the dialog's `text-base font-semibold tracking-tight`.
    let title = div().child(i18n::text("clone-launch-title")).map(|b| {
        if launcher.placement == LaunchPlacement::Modal {
            b.tw_text_base().font_weight(FontWeight::SEMIBOLD)
        } else {
            b.tw_text_sm().font_weight(FontWeight::MEDIUM)
        }
    });
    let header = div()
        .debug_selector(|| "launcher-header".into())
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(div().flex_1().min_w_0().child(title))
        .child(close_button(&drawn));
    let body = match selected_machine(live, launcher) {
        None => div()
            .debug_selector(|| "launcher-no-machine".into())
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text("clone-launch-no-server"))
            .into_any_element(),
        Some(machine) => match &launcher.started {
            Some((_, _, warning)) => render_started(warning.clone(), &drawn),
            None => render_form(live, machine, &candidates, view, layer, &drawn),
        },
    };
    div().flex().flex_col().gap_4().child(header).child(body)
}

/// ✕: `text-muted-foreground hover:text-foreground`, with no box of its own; dimmed while something waits.
fn close_button(drawn: &Drawn) -> impl IntoElement {
    let busy = drawn.busy;
    pressable_button(
        div()
            .id("launcher-close")
            .hover_group("launcher-close")
            .flex_none()
            .rounded(px(RADIUS_SM))
            .when(busy, |b| b.opacity(0.4))
            .when(!busy, |b| b.cursor_pointer())
            .child(icon("x", 16., MUTED_FG()).group_hover_now("launcher-close", move |s| {
                if busy { s } else { s.text_color(FOREGROUND()) }
            })),
        drawn.get(Control::Close),
        !busy,
        drawn.cx,
        |this, _, cx| this.close_launcher(cx),
    )
}

/// A session that started with something to tell: 「起動しました。」, what it tells on amber, and 「セッションを開く」,
/// which opens it (gasho-web's `started`).
fn render_started(warning: SharedString, drawn: &Drawn) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_sm()
                .text_color(FOREGROUND())
                .child(icon("check", 16., rgb(EMERALD_400)))
                .child(i18n::text("clone-launch-started")),
        )
        .child(
            div()
                .px_3()
                .py_2()
                .rounded(px(RADIUS_LG))
                .bg(soft(AMBER))
                .tw_text_sm()
                .text_color(rgb(AMBER_200))
                .child(warning),
        )
        .child(div().flex().justify_end().child(pressable_button(
            super::dialogs::primary("launch-open", i18n::text("clone-launch-open"), true),
            drawn.get(Control::LaunchOpen),
            true,
            drawn.cx,
            |this, _, cx| this.open_started(cx),
        )))
        .into_any_element()
}

fn render_form(
    live: &Live,
    machine: &MachineInfo,
    candidates: &[&MachineInfo],
    view: &LaunchFormView,
    layer: &Slots,
    drawn: &Drawn,
) -> AnyElement {
    let (launcher, inputs) = (&view.form, &view.fields);
    let cx = drawn.cx;
    let busy = drawn.busy;
    let agent = launcher.effective_agent(machine, live);
    let can_make = can_make(machine);
    let picked = picked_folder(launcher, machine);
    let cwd = launch_cwd(view, machine, cx);
    let choices = folder_choices(&machine.folders, &launcher.made_on(&machine.id), can_make);
    let composing = [FOLDER, LAUNCH_NAME, FOLDER_NAME, CLONE_REPO, CLONE_AS]
        .iter()
        .any(|&i| inputs[i].read(cx).is_composing());
    let mut form = div().flex().flex_col().gap_4();

    // The working server and the name, side by side (`grid gap-3 sm:grid-cols-2`).
    let ids: Vec<String> = candidates.iter().map(|m| m.id.clone()).collect();
    let selected = candidates.iter().position(|m| m.id == machine.id);
    let machine_field = select_in_dialog(
        "launch-machine",
        drawn.handle(Control::LaunchMachine),
        candidates.iter().map(|m| SelectOption::new(m.name.clone())).collect(),
        selected,
        drawn.pick(move |this, i, cx| this.launcher_machine(&ids[i], cx)),
    );
    let name_label = i18n::text(if agent == CLAUDE {
        "clone-launch-name-claude"
    } else {
        "clone-launch-name"
    });
    form = form.child(
        div()
            .flex()
            .when(!drawn.wide, |b| b.flex_col())
            .gap_3()
            .child(
                field_label(i18n::text("clone-launch-server"))
                    .debug_selector(|| "launch-machine-label".into())
                    .flex_1()
                    .min_w_0()
                    .child(machine_field),
            )
            .child(
                field_label(name_label)
                    .debug_selector(|| "launch-name-label".into())
                    .flex_1()
                    .min_w_0()
                    .child(sent_field(&inputs[LAUNCH_NAME], busy)),
            ),
    );

    if offers_agent_choice(machine) {
        let choices: Vec<(&'static str, Option<String>)> = agent_choices(machine).collect();
        let agents: Vec<&'static str> = choices.iter().map(|(a, _)| *a).collect();
        let selected = agents.iter().position(|a| *a == agent);
        let options = choices
            .iter()
            .map(|(a, problem)| {
                let option = SelectOption::new(agent_name(a));
                if problem.is_some() { option.disabled() } else { option }
            })
            .collect();
        let field = select_in_dialog(
            "launch-agent",
            drawn.handle(Control::LaunchAgent),
            options,
            selected,
            drawn.pick(move |this, i, cx| this.pick_launch_agent(agents[i], cx)),
        );
        form = form.child(
            field_label(i18n::text("clone-launch-agent")).child(field).children(
                choices
                    .into_iter()
                    .filter_map(|(_, problem)| problem)
                    .map(|reason| div().tw_text_xs().text_color(MUTED_FG()).child(reason)),
            ),
        );
    }

    let accounts = account_choices(machine, agent);
    if !accounts.is_empty() {
        let picked_account = launch_account(machine, agent, launcher.account.as_deref());
        let now = now_ms();
        let usage = |account: &AgentAccount| {
            machine
                .can_read_account_usage
                .then(|| {
                    account_usage_line(
                        live.machines.usage_of(&machine.id, agent, Some(&account.id)),
                        agent,
                        now,
                    )
                })
                .flatten()
        };
        let selected = accounts
            .iter()
            .position(|a| picked_account.as_deref().map_or(a.is_default, |id| id == a.id))
            .or(Some(0));
        let options = accounts
            .iter()
            .map(|a| SelectOption::new(account_label(a, usage(a))))
            .collect();
        let ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
        form = form.child(field_label(i18n::text("common-account")).child(select_in_dialog(
            "launch-account",
            drawn.handle(Control::LaunchAccount),
            options,
            selected,
            drawn.pick(move |this, i, cx| this.pick_launch_account(&ids[i], cx)),
        )));
    }

    form = form.children(trial::launch_options(live, launcher, machine, drawn));

    // The folder: one of the list, or one typed in under it.
    let selected = match &picked {
        Some(folder) => choices.iter().position(|f| f == folder),
        None => Some(choices.len()),
    };
    let options = choices
        .iter()
        .map(|f| SelectOption::new(f.clone()))
        .chain([SelectOption::new(i18n::text("clone-launch-other-folder"))])
        .collect();
    let values: Vec<Option<String>> = choices.iter().cloned().map(Some).chain([None]).collect();
    let label = i18n::text(FOLDER_LABEL);
    // Only Claude Code trusts folders (gasho-web's `agent === "claude"`).
    let tip = (agent == CLAUDE).then(|| {
        let says = i18n::text(if can_make {
            "clone-launch-folders-note"
        } else {
            "clone-launch-folders-note-old"
        });
        info_tip_at("launch-folder", &label, says, drawn.get(Control::Tip), cx).max_width(DIALOG_TIP)
    });
    let label = match tip {
        Some(tip) => tipped_label(label, tip),
        None => field_label(label),
    };
    let mut folders = div().flex().flex_col().gap_2().child(label.child(select_in_dialog(
        "launch-folder",
        drawn.handle(Control::LaunchFolder),
        options,
        selected,
        drawn.pick(move |this, i, cx| this.pick_launch_folder(values[i].clone(), cx)),
    )));
    if picked.is_none() {
        folders = folders.child(sent_field(&inputs[FOLDER], busy));
    }
    if can_make {
        let tool_button = |id: &'static str, name: &'static str, label: &'static str, tool: Tool, control: Control| {
            let on = launcher.tool == Some(tool);
            let color = if on { selected_fg(FOREGROUND()) } else { MUTED_FG() };
            let enabled = !cwd.is_empty() && !busy;
            pressable_button(
                div()
                    .id(id)
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(10.))
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(if on { border_hover() } else { border() })
                    .when(on, |b| b.bg(selected_bg(HIGHLIGHT())))
                    .tw_text_xs()
                    .text_color(color)
                    .when(!enabled, |b| b.opacity(0.5))
                    .when(enabled, |b| b.cursor_pointer())
                    .hover_now(move |b| {
                        if enabled && !on {
                            b.bg(row_hover_bg(HIGHLIGHT())).text_color(FOREGROUND())
                        } else {
                            b
                        }
                    })
                    .child(icon(name, 14., color))
                    .child(i18n::text(label)),
                drawn.get(control),
                enabled,
                cx,
                move |this, window, cx| this.toggle_tool(tool, window, cx),
            )
        };
        folders = folders.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(tool_button(
                    "tool-folder",
                    "folder-plus",
                    "clone-launch-new-folder",
                    Tool::Folder,
                    Control::ToolFolder,
                ))
                .child(tool_button(
                    "tool-clone",
                    "folder-git-2",
                    "clone-launch-from-github",
                    Tool::Clone,
                    Control::ToolClone,
                )),
        );
    } else {
        folders = folders.child(div().tw_text_xs().text_color(MUTED_FG()).child(i18n::text_with(
            "clone-launch-tools-old",
            [("server", machine.name.as_str().into())],
        )));
    }
    let working = launcher.working.as_ref().map(|(t, _)| *t);
    match open_tool(launcher, machine, &cwd) {
        Some(Tool::Folder) => {
            let name = inputs[FOLDER_NAME].read(cx).text().trim().to_owned();
            let ready = !busy && !name.is_empty() && !composing;
            folders = folders.child(
                tool_panel()
                    .child(
                        field_label(i18n::text("clone-launch-new-folder-name"))
                            .child(sent_field(&inputs[FOLDER_NAME], busy)),
                    )
                    .child(
                        tool_footer(child_path(&cwd, if name.is_empty() { "…" } else { &name })).child(
                            pressable_button(
                                tool_action(
                                    "make-folder",
                                    i18n::text(if working == Some(Tool::Folder) {
                                        "clone-launch-making"
                                    } else {
                                        "clone-launch-make"
                                    }),
                                    ready,
                                ),
                                drawn.get(Control::MakeFolder),
                                ready,
                                cx,
                                |this, _, cx| this.make_folder(cx),
                            ),
                        ),
                    ),
            );
        }
        Some(Tool::Clone) => {
            let repo = inputs[CLONE_REPO].read(cx).text().trim().to_owned();
            let name = inputs[CLONE_AS].read(cx).text().trim().to_owned();
            let ready = !busy && !repo.is_empty() && !composing;
            let target = if name.is_empty() {
                repo_folder_name(&repo).unwrap_or_else(|| "…".into())
            } else {
                name
            };
            folders = folders.child(
                tool_panel()
                    .child(field_label(i18n::text("clone-launch-repo")).child(sent_field(&inputs[CLONE_REPO], busy)))
                    .child(
                        field_label(i18n::text("clone-launch-clone-name")).child(sent_field(&inputs[CLONE_AS], busy)),
                    )
                    .child(
                        tool_footer(child_path(&cwd, &target)).child(pressable_button(
                            tool_action(
                                "clone-here",
                                i18n::text(if working == Some(Tool::Clone) {
                                    "clone-launch-cloning"
                                } else {
                                    "clone-launch-clone"
                                }),
                                ready,
                            )
                            .when(working == Some(Tool::Clone), |b| {
                                b.flex_row_reverse().gap(px(6.)).child(
                                    anim::spinner("clone-here-spin", "loader-circle", 14., anim::dimmed(FOREGROUND()))
                                        .over(layer),
                                )
                            }),
                            drawn.get(Control::CloneHere),
                            ready,
                            cx,
                            |this, _, cx| this.clone_in_launcher(cx),
                        )),
                    )
                    .child(div().tw_text_xs().text_color(MUTED_FG()).child(WithCommand::of(
                        "clone-launch-clone-note",
                        "gh repo clone",
                        [("server", machine.name.as_str().into())],
                    ))),
            );
        }
        None => {}
    }
    if let Some(error) = launcher.tool_error.clone() {
        folders = folders.child(div().tw_text_sm().text_color(DESTRUCTIVE()).child(error));
    }
    if let Some((text, path, offer)) = launcher.made_notice.clone() {
        let pick = path.clone();
        let shown = offer && picked.as_ref() != Some(&path);
        folders = folders.child(
            div()
                .px_3()
                .py_2()
                .rounded(px(RADIUS_LG))
                .bg(soft(EMERALD))
                .tw_text_sm()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_color(rgb(EMERALD_300))
                                .child(icon("check", 16., rgb(EMERALD_300)))
                                .child(div().flex_1().min_w_0().child(text)),
                        )
                        .child(
                            div()
                                .font_family(MONO)
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(mono_text(path.clone())),
                        ),
                )
                .when(shown, |b| {
                    b.child(pressable_button(
                        tool_action("pick-made", i18n::text("clone-launch-pick-made"), !busy),
                        drawn.get(Control::PickMade),
                        !busy,
                        cx,
                        move |this, _, cx| this.pick_made(&pick, cx),
                    ))
                }),
        );
    }
    form = form.child(folders);
    if let Some(error) = launcher.error.clone() {
        form = form.child(div().tw_text_sm().text_color(DESTRUCTIVE()).child(error));
    }
    if let Some(notice) = launcher.notice.clone() {
        form = form.child(div().tw_text_sm().text_color(MUTED_FG()).child(notice));
    }
    form = match trust_asked(launcher, machine) {
        Some((cwd, warnings)) => form.child(render_trust(cwd, warnings, !busy, drawn)),
        None => {
            let ready = !busy && !composing && !cwd.is_empty();
            form.child(
                div().flex().child(pressable_button(
                    // `rounded-lg px-3 py-2 text-sm`, its icon 6px before its words (`gap-1.5`).
                    button_marked(
                        "launch",
                        i18n::text(if launcher.flow.is_sending() {
                            "clone-launch-starting"
                        } else {
                            "clone-launch-start"
                        }),
                        Some(icon("plus", 16., PRIMARY_FG()).into_any_element()),
                        ready,
                    )
                    .debug_selector(|| "launch".into())
                    .h_9()
                    .rounded(px(RADIUS_LG)),
                    drawn.get(Control::Launch),
                    ready,
                    cx,
                    |this, _, cx| this.launch(cx),
                )),
            )
        }
    };
    form.into_any_element()
}

fn tool_panel() -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(alpha(BACKGROUND(), 0x66))
}

/// Where the tool's folder goes, beside its button.
fn tool_footer(target: String) -> gpui::Div {
    div().flex().flex_wrap().items_center().justify_between().gap_2().child(
        div()
            .flex_1()
            .min_w_0()
            .font_family(MONO)
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(mono_text(target)),
    )
}

/// Claude Code asks whether to trust the folder: the launch is sent again with `trust` only when the person agrees.
fn render_trust(cwd: &str, warnings: &[String], enabled: bool, drawn: &Drawn) -> impl IntoElement + use<> {
    let cx = drawn.cx;
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(14.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(alpha(AMBER, 0x4d))
        .bg(soft(AMBER))
        .tw_text_sm()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(AMBER_200))
                .child(icon("triangle-alert", 16., rgb(AMBER_200)))
                .child(div().flex_1().min_w_0().child(i18n::text("clone-trust-title"))),
        )
        .child(
            div()
                .font_family(MONO)
                .tw_text_xs()
                .text_color(alpha(AMBER_100, 0xcc))
                .child(mono_text(cwd.to_owned())),
        )
        .child(
            div()
                .debug_selector(|| "confirm-says".into())
                .text_color(alpha(AMBER_100, 0xe6))
                .child(i18n::text("clone-trust-note")),
        )
        .when(!warnings.is_empty(), |b| {
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .tw_text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(AMBER_200))
                            .child(i18n::text("clone-trust-warnings")),
                    )
                    .children(warnings.iter().map(|w| {
                        div()
                            .px_2()
                            .py(px(6.))
                            .rounded(px(RADIUS_SM))
                            .bg(well(0x33))
                            .tw_text_xs()
                            .text_color(alpha(AMBER_50, 0xe6))
                            .child(w.clone())
                    })),
            )
        })
        .child(
            div()
                .tw_text_xs()
                .text_color(faint(AMBER_100, 0xb3))
                .child(i18n::text("clone-trust-mcp")),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("trust-cancel", i18n::text("common-stop-doing"), true),
                    drawn.get(Control::TrustCancel),
                    true,
                    cx,
                    |this, _, cx| this.cancel_trust(cx),
                ))
                .child(pressable_button(
                    primary("trust", i18n::text("clone-trust-start"), enabled),
                    drawn.get(Control::Trust),
                    enabled,
                    cx,
                    |this, _, cx| this.trust_launch(cx),
                )),
        )
}

/// A button of the form's tools (gasho-web's `cn(BUTTON_SECONDARY, "ml-auto h-8 shrink-0 px-3")`).
fn tool_action(id: &'static str, label: impl Into<SharedString>, enabled: bool) -> Hovered<Stateful<Div>> {
    secondary(id, label, enabled).ml_auto().h(px(32.)).px_3()
}

/// A line of the form with a command in it, which is in [`MONO`] (gasho-web's `<code className="font-mono">`).
#[derive(IntoElement)]
struct WithCommand {
    before: String,
    command: &'static str,
    after: String,
}

impl WithCommand {
    /// The text `id`, with `command` in its place of that name.
    fn of<'a>(id: &str, command: &'static str, args: impl IntoIterator<Item = (&'a str, FluentValue<'a>)>) -> Self {
        let (before, after) = i18n::around(id, "command", args);
        Self { before, command, after }
    }
}

impl RenderOnce for WithCommand {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { before, command, after } = self;
        let style = window.text_style();
        let mono = Font {
            family: MONO.into(),
            ..style.font()
        };
        let runs = vec![
            style.to_run(before.len()),
            TextRun {
                font: mono,
                ..style.to_run(command.len())
            },
            style.to_run(after.len()),
        ];
        StyledText::new(format!("{before}{command}{after}")).with_runs(runs)
    }
}

/// How the launch form's field names an account: as among those to pick from, the default said so, and its `usage`
/// beside it where read (gasho-web's `<option>` of `views/launch.tsx`).
fn account_label(account: &AgentAccount, usage: Option<String>) -> String {
    let name = account_choice_name(account);
    let name = if account.is_default {
        i18n::text_with("clone-launch-account-default", [("name", name.into())])
    } else {
        name
    };
    match usage {
        Some(usage) => i18n::in_a_row([name, usage]),
        None => name,
    }
}

/// The launcher's tools: a folder made, or a repository cloned, inside the folder picked.
impl Root {
    fn pick_launch_agent(&mut self, agent: &'static str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let usable = live.launcher(cx).is_some_and(|launcher| {
            !launcher.busy() && selected_machine(live, launcher).is_some_and(|machine| machine.usable(agent))
        });
        if !usable {
            return;
        }
        live.change_launcher(cx, |launcher| {
            launcher.agent = Some(agent);
            // Accounts are the agent's own: another agent starts with its default.
            launcher.account = None;
            launcher.flow.cancel();
            launcher.error = None;
        });
        cx.notify();
    }

    fn pick_launch_account(&mut self, account: &str, cx: &mut Context<Self>) {
        if !self.launcher_free(cx) {
            return;
        }
        self.change_launcher(cx, |launcher| {
            launcher.account = Some(account.to_owned());
            launcher.error = None;
        });
        cx.notify();
    }

    /// Picks a folder of the list, or `None` to type one in: Claude Code's question for another folder goes, and
    /// 「起動する」 is back (gasho-web's `onChange`).
    pub(super) fn pick_launch_folder(&mut self, folder: Option<String>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(launcher) = live.launcher(cx).filter(|l| !l.busy()) else {
            return;
        };
        let Some(machine) = selected_machine(live, launcher).map(|m| m.id.clone()) else {
            return;
        };
        live.change_launcher(cx, |launcher| {
            launcher.folder = (machine, folder);
            launcher.flow.cancel();
            launcher.error = None;
        });
        cx.notify();
    }

    fn toggle_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.launcher_free(cx) {
            return;
        }
        let open = self.change_launcher(cx, |launcher| {
            launcher.tool = (launcher.tool != Some(tool)).then_some(tool);
            launcher.tool_error = None;
            launcher.tool
        });
        match open.flatten() {
            Some(Tool::Folder) => window.focus(&self.focus(FOLDER_NAME, cx), cx),
            Some(Tool::Clone) => window.focus(&self.focus(CLONE_REPO, cx), cx),
            None => {}
        }
        cx.notify();
    }

    /// Picks a folder a clone made, closing the tool: left open, it would clone into the repository just picked.
    fn pick_made(&mut self, path: &str, cx: &mut Context<Self>) {
        self.change_launcher(cx, |launcher| launcher.tool = None);
        self.pick_launch_folder(Some(path.to_owned()), cx);
    }

    /// The working server the launcher shows, and the folder its tools and launch go to there.
    pub(super) fn launcher_cwd(&self, cx: &App) -> Option<(String, String)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let view = live.launch_form(cx)?.read(cx);
        let machine = selected_machine(live, &view.form)?;
        Some((machine.id.clone(), launch_cwd(view, machine, cx)))
    }

    /// Sends a tool's command for the folder picked: the `requestId`, once sent.
    fn send_tool(
        &mut self,
        tool: Tool,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) {
        let Some((machine, parent)) = self.launcher_cwd(cx) else {
            return;
        };
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let sent = live.send(&build(request_id.clone(), machine, parent));
        live.change_launcher(cx, |launcher| {
            launcher.made_notice = None;
            match sent {
                Ok(()) => {
                    launcher.working = Some((tool, request_id));
                    launcher.tool_error = None;
                }
                Err(e) => launcher.tool_error = Some(e.to_string().into()),
            }
        });
        cx.notify();
    }

    /// Whether the tool can be sent now: nothing waits, the IME is not converting, and a folder is picked.
    fn tool_ready(&self, fields: &[usize], cx: &App) -> bool {
        !self.composing(fields, cx)
            && self.launcher_cwd(cx).is_some_and(|(_, cwd)| !cwd.is_empty())
            && self.launcher_free(cx)
    }

    fn tool_problem(&mut self, problem: &str, cx: &mut Context<Self>) {
        self.change_launcher(cx, |launcher| launcher.tool_error = Some(problem.to_owned().into()));
        cx.notify();
    }

    pub(super) fn make_folder(&mut self, cx: &mut Context<Self>) {
        if !self.tool_ready(&[FOLDER, FOLDER_NAME], cx) {
            return;
        }
        let name = self.value(FOLDER_NAME, cx);
        if let Some(problem) = folder_name_problem(&name) {
            return self.tool_problem(&problem, cx);
        }
        self.send_tool(
            Tool::Folder,
            |request_id, machine, parent| ClientToHub::FolderCreate {
                request_id,
                machine,
                parent,
                name,
            },
            cx,
        );
    }

    pub(super) fn clone_in_launcher(&mut self, cx: &mut Context<Self>) {
        if !self.tool_ready(&[FOLDER, CLONE_REPO, CLONE_AS], cx) {
            return;
        }
        let repo = self.value(CLONE_REPO, cx);
        let name = self.value(CLONE_AS, cx);
        let problem = repo_problem(&repo).or_else(|| {
            if name.is_empty() {
                (repo_folder_name(&repo).is_none()).then(|| i18n::text("clone-launch-clone-name-empty"))
            } else {
                folder_name_problem(&name)
            }
        });
        if let Some(problem) = problem {
            return self.tool_problem(&problem, cx);
        }
        self.send_tool(
            Tool::Clone,
            |request_id, machine, parent| ClientToHub::RepoClone {
                request_id,
                machine,
                parent,
                repo,
                name: Some(name).filter(|n| !n.is_empty()),
            },
            cx,
        );
    }

    /// The answer to a tool of the form that is used now.
    pub(super) fn tool_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &self.screen
            && let Some(form) = live.launch_form(cx)
        {
            tool_answered(live, form, request_id, result, cx);
        }
    }
}

/// What the answer to a tool of `form` changes in it: a folder made is picked at once; a clone is offered to pick.
pub(super) fn tool_answered(
    live: &Live,
    form: &Entity<LaunchFormView>,
    request_id: &str,
    result: &CommandResult,
    cx: &mut Context<Root>,
) {
    let machine = selected_machine(live, &form.read(cx).form).map(|machine| machine.id.clone());
    let answered = form.update(cx, |view, cx| {
        let LaunchFormView { form, fields, .. } = view;
        let Some((tool, _)) = form.working.take_if(|(_, id)| id == request_id) else {
            return false;
        };
        cx.notify();
        let Some(path) = result.path.clone().filter(|_| result.ok) else {
            let otherwise = i18n::text(match tool {
                Tool::Folder => "clone-launch-not-made",
                Tool::Clone => "clone-failed-unknown",
            });
            form.tool_error = Some(result.error.as_deref().unwrap_or(&otherwise).to_owned().into());
            return true;
        };
        let machine = machine.unwrap_or_else(|| form.machine.clone());
        form.made.push((machine.clone(), path.clone()));
        let done: &[usize] = match tool {
            Tool::Folder => {
                // The new folder is where the next clone goes and where the session starts.
                form.tool = None;
                form.flow.cancel();
                form.folder = (machine, Some(path.clone()));
                form.made_notice = Some((i18n::text("clone-launch-made").into(), path, false));
                &[FOLDER_NAME]
            }
            Tool::Clone => {
                // The folder picked stays, so that more repositories can be cloned next to this one.
                let repo = fields[CLONE_REPO].read(cx).text().trim();
                let cloned = i18n::text_with("clone-launch-cloned", [("repo", repo.into())]);
                form.made_notice = Some((cloned.into(), path, true));
                &[CLONE_REPO, CLONE_AS]
            }
        };
        for &index in done {
            fields[index].update(cx, |field, cx| field.set_text("", cx));
        }
        true
    });
    if answered {
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // 「通常のアカウントと API 接続があるとき、…API 接続が `<名前> · <モデル名>` と出る」: gasho-web's launch form names
    // each by `accountChoiceName`, the default said so, with its usage beside it where read.
    #[test]
    fn the_launch_form_names_an_api_connection_with_its_model() {
        let account = |fields: serde_json::Value| -> AgentAccount { serde_json::from_value(fields).unwrap() };
        let home = account(json!({"id": "home", "status": "available", "default": true, "email": "home@example.com"}));
        let api = account(
            json!({"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}),
        );
        assert_eq!(account_label(&home, None), "home@example.com（既定）");
        assert_eq!(account_label(&api, None), "社内 · qwen3");
        assert_eq!(
            account_label(&api, Some("5時間 12%".into())),
            "社内 · qwen3 · 5時間 12%"
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gasho_gpui::launch::Launch;
    use gpui::{TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::tests::{hub_event, root_for_test};
    use super::super::{LaunchPlacement, Screen};
    use super::*;

    /// The launch form in its dialog, in a window `width` wide, on m1, which can launch in /repo.
    fn form(app: &mut TestAppContext, width: f32) -> &mut VisualTestContext {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "canLaunch": true, "folders": ["/repo"]
            }]))
            .unwrap();
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        root.update(cx, |root, cx| root.new_session(LaunchPlacement::Modal, cx));
        cx.run_until_parked();
        cx
    }

    // gasho-web's `LaunchDialog`: with no working server to start on, it opens and says what is needed.
    #[test]
    fn with_no_working_server_to_start_on_the_dialog_says_what_is_needed() {
        for machines in [
            json!([]),
            json!([{"id": "m1", "name": "box", "connected": true, "canLaunch": false}]),
        ] {
            let mut app = TestAppContext::single();
            let (root, cx) = window_for_test(&mut app, |cx| {
                let mut root = root_for_test("m1", "s1", cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = serde_json::from_value(machines.clone()).unwrap();
                root
            });
            cx.simulate_resize(size(px(1280.), px(900.)));
            root.update(cx, |root, cx| root.new_session(LaunchPlacement::Modal, cx));
            cx.run_until_parked();
            assert!(cx.debug_bounds("launcher-no-machine").is_some(), "{machines}");
            assert_eq!(root.read_with(cx, |root, _| root.notice.clone()), None, "{machines}");
        }
    }

    // gasho-web's `grid gap-3 sm:grid-cols-2`: the working server and the name side by side in a window 640px wide or
    // wider (`sm:`), one under the other, 12px apart, in a narrower one.
    #[test]
    fn the_working_server_and_the_name_stand_side_by_side_only_in_a_window_640_wide() {
        for (width, beside) in [(640., true), (639., false)] {
            let mut app = TestAppContext::single();
            let cx = form(&mut app, width);
            let machine = cx.debug_bounds("launch-machine-label").expect("the working server");
            let name = cx.debug_bounds("launch-name-label").expect("the name");
            if beside {
                assert_eq!(name.top(), machine.top(), "{width}");
                assert!(machine.right() < name.left(), "{width}");
            } else {
                assert_eq!(name.top(), machine.bottom() + px(12.), "{width}");
                assert_eq!(name.left(), machine.left(), "{width}");
            }
        }
    }

    // gasho-web's 「起動する」: `rounded-lg px-3 py-2 text-sm`, 36px high, its icon 6px before its words (`gap-1.5`).
    #[test]
    fn the_launch_button_is_as_high_as_gasho_web_s() {
        let mut app = TestAppContext::single();
        let cx = form(&mut app, 1280.);
        let button = cx.debug_bounds("launch").expect("起動する");
        assert_eq!(button.size.height, px(36.));
    }

    /// The launch form in its dialog on m1, whose folders are /a and /b; m2 has /c. Both can start Codex, and make
    /// folders and clone.
    fn form_of_two(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let agents = json!({"codex": {"canLaunch": true, "status": "available"}});
            live.machines.list = serde_json::from_value(json!([
                {"id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "0.11.0",
                 "folders": ["/a", "/b"], "agents": agents},
                {"id": "m2", "name": "other", "connected": true, "canLaunch": true, "daemonVersion": "0.11.0",
                 "folders": ["/c"], "agents": agents}
            ]))
            .unwrap();
            root
        });
        cx.simulate_resize(size(px(1280.), px(1000.)));
        root.update(cx, |root, cx| root.new_session(LaunchPlacement::Modal, cx));
        cx.run_until_parked();
        (root, cx)
    }

    // gasho-web's `onChange` of the working server (`views/launch.tsx`): the agent, the folder picked, Claude Code's
    // question and what was told go back; what was typed and the tool open stay.
    #[test]
    fn another_working_server_keeps_what_was_typed_and_the_tool_open() {
        let mut app = TestAppContext::single();
        let (root, cx) = form_of_two(&mut app);
        let typed = [
            (LAUNCH_NAME, "調べもの"),
            (FOLDER, "/typed/here"),
            (FOLDER_NAME, "docs"),
            (CLONE_REPO, "owner/tool"),
            (CLONE_AS, "tool-2"),
        ];
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.pick_launch_agent(CODEX, cx);
                root.pick_launch_folder(Some("/b".into()), cx);
                root.toggle_tool(Tool::Clone, window, cx);
                for (field, text) in typed {
                    root.set_value(field, text, cx);
                }
            })
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("clone-here").is_some(), "the tool is open");
        root.update(cx, |root, cx| {
            root.change_launcher(cx, |launcher| {
                launcher.account = Some("work".into());
                launcher.flow = LaunchFlow::NeedsTrust {
                    launch: Launch::at("m1", "/b"),
                    warnings: vec![],
                };
                launcher.error = Some("起動できない理由".into());
                launcher.tool_error = Some("clone できない理由".into());
                launcher.made = vec![("m1".into(), "/b/made".into())];
                launcher.made_notice = Some(("clone しました".into(), "/b/made".into(), true));
            });
            root.launcher_machine("m2", cx);
        });
        cx.run_until_parked();

        assert!(cx.debug_bounds("clone-here").is_some(), "the tool stays open");
        root.update(cx, |root, cx| {
            for (field, text) in typed {
                assert_eq!(root.value(field, cx), text);
            }
            assert_eq!(root.visible_fields(cx), &[LAUNCH_NAME, CLONE_REPO, CLONE_AS]);
            assert_eq!(
                root.launcher_cwd(cx),
                Some(("m2".into(), "/c".into())),
                "its first folder"
            );
            let launcher = root.launcher(cx).unwrap();
            assert_eq!((launcher.agent, launcher.account.as_ref()), (None, None));
            assert_eq!(launcher.flow, LaunchFlow::Idle);
            assert_eq!((&launcher.error, &launcher.tool_error), (&None, &None));
            assert!(launcher.made_notice.is_none());
            assert_eq!(launcher.made_on("m1"), ["/b/made"], "offered again on m1");

            // The folder typed is there again once one is to be typed.
            root.pick_launch_folder(None, cx);
            assert_eq!(root.launcher_cwd(cx), Some(("m2".into(), "/typed/here".into())));
        });
    }

    // gasho-web's `r.error ?? "起動できませんでした。"`, `… "フォルダーを作れませんでした。"` and `… "clone できませんでした。"`.
    #[test]
    fn a_refusal_is_told_as_the_server_says_it_else_in_gasho_web_s_words() {
        for error in [Some("owner/none というリポジトリは見つかりません"), None] {
            let mut app = TestAppContext::single();
            let (root, cx) = form_of_two(&mut app);
            root.update(cx, |root, cx| {
                let refused = |root: &mut Root, id: &str, cx: &mut Context<Root>| {
                    root.ws_event(
                        hub_event(json!({
                            "type": "command.result", "requestId": id, "machine": "m1",
                            "result": {"ok": false, "error": error}
                        })),
                        cx,
                    )
                };
                root.change_launcher(cx, |l| l.flow.sent(Launch::at("m1", "/a"), "launch".into(), false));
                refused(root, "launch", cx);
                let said = root.change_launcher(cx, |l| l.error.take()).flatten();
                assert_eq!(said.as_deref(), Some(error.unwrap_or("起動できませんでした。")));
                for (tool, otherwise) in [
                    (Tool::Folder, "フォルダーを作れませんでした。"),
                    (Tool::Clone, "clone できませんでした。"),
                ] {
                    root.change_launcher(cx, |l| l.working = Some((tool, "tool".into())));
                    refused(root, "tool", cx);
                    let said = root.change_launcher(cx, |l| l.tool_error.take()).flatten();
                    assert_eq!(said.as_deref(), Some(error.unwrap_or(otherwise)), "{tool:?}");
                }
            });
        }
    }

    // gasho-web's `sendCommand` answers what it cannot send with the reason alone.
    #[test]
    fn a_launch_that_cannot_be_sent_says_only_why() {
        let mut app = TestAppContext::single();
        let (root, cx) = form_of_two(&mut app);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let launch = Launch::at("m1", "/a");
            let why = live
                .send(&launch.message("r", false, &live.machines, false))
                .expect_err("no gasho-hub in a test")
                .to_string();
            root.launch(cx);
            root.change_launcher(cx, |launcher| {
                assert_eq!(launcher.error.take().as_deref(), Some(why.as_str()));
                launcher.flow = LaunchFlow::NeedsTrust {
                    launch,
                    warnings: vec![],
                };
            });
            root.trust_launch(cx);
            assert_eq!(root.launcher(cx).unwrap().error.as_deref(), Some(why.as_str()));
        });
    }
}
