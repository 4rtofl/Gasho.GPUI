//! The form that starts a session on a working server, as in gasho-web's `views/launch.tsx`: the
//! working server, the name and the folder, with the tools that make a folder or clone a repository into the chosen
//! one first, Claude Code's question whether to trust the folder, and the folder's past conversations to open again.

use std::time::{SystemTime, UNIX_EPOCH};

use gasho_gpui::folders::{
    child_path, daemon_at_least, folder_choices, folder_name_problem, repo_folder_name, repo_problem,
};
use gasho_gpui::launch::{LaunchFlow, account_choices, agent_choices, launch_account, offers_agent_choice};
use gasho_gpui::state::{
    AgentAccount, CLAUDE, ClientToHub, CommandResult, MachineInfo, Machines, PastConversation, agent_name, agent_of,
};
use gasho_gpui::usage::account_usage_line;
use gasho_gpui::usage::relative_time;
use gpui::{AnyElement, Context, ElementId, Entity, FontWeight, SharedString, Window, div, prelude::*, px, rgb, rgba};

use super::accounts::account_name;
use super::anim::{self, HoverColorsExt, Slots};
use super::dialogs::{field_label, modal, notice_box};
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::session_tabs::agent_mark;
use super::theme::*;
use super::{CLONE_AS, CLONE_REPO, FOLDER, FOLDER_NAME, LAUNCH_NAME, Launcher, Live, Root, Screen, Tool, failed};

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

pub(super) fn selected_machine<'a>(live: &'a Live, launcher: &Launcher) -> Option<&'a MachineInfo> {
    live.machines
        .list
        .iter()
        .find(|m| m.id == launcher.machine && m.connected && m.can_launch)
}

pub(super) fn visible_fields(
    live: &Live,
    launcher: &Launcher,
    inputs: &[Entity<TextInput>],
    cx: &gpui::App,
) -> &'static [usize] {
    let Some(machine) = selected_machine(live, launcher) else {
        return &[];
    };
    if can_make(machine) && !inputs[FOLDER].read(cx).text().trim().is_empty() {
        match launcher.tool {
            Some(Tool::Folder) => return &[FOLDER, LAUNCH_NAME, FOLDER_NAME],
            Some(Tool::Clone) => return &[FOLDER, LAUNCH_NAME, CLONE_REPO, CLONE_AS],
            None => {}
        }
    }
    &[FOLDER, LAUNCH_NAME]
}

/// The form as a dialog: what moves in it is laid out over `layer`, the dialogs' layer.
pub fn render(
    live: &Live,
    launcher: &Launcher,
    inputs: &[Entity<TextInput>],
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    modal("launcher", 576., content(live, launcher, inputs, layer, cx), None, cx)
}

/// The form on the home: what moves in it is laid out over `layer`, `Root`'s layer.
pub(super) fn render_home(
    live: &Live,
    launcher: &Launcher,
    inputs: &[Entity<TextInput>],
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement {
    div()
        .id("home-launch-panel")
        .p_4()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(rgba((SURFACE << 8) | 0x80))
        .tw_text_sm()
        .child(content(live, launcher, inputs, layer, cx))
}

fn content(
    live: &Live,
    launcher: &Launcher,
    inputs: &[Entity<TextInput>],
    layer: &Slots,
    cx: &Context<Root>,
) -> gpui::Div {
    let busy = launcher.busy();
    let candidates = candidates(live);
    let header = div()
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .tw_text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("新しいセッションを起動する"),
                )
                .child(
                    div()
                        .tw_text_xs()
                        .text_color(rgb(MUTED_FG))
                        .child(if candidates.iter().any(|m| offers_agent_choice(m)) {
                            "working server でセッションを起動します。Gasho から入力できます。"
                        } else {
                            "working server で claude --remote-control を起動します。Gasho から入力でき、公式アプリからも操作できます。"
                        }),
                ),
        )
        .child(close_button("launcher-close", busy, cx, |this, cx| this.close_launcher(cx)));
    let body = match selected_machine(live, launcher) {
        None if candidates.is_empty() => div()
            .tw_text_sm()
            .text_color(rgb(MUTED_FG))
            .child("起動できる working server がありません。接続していて、セッションの端末を作れる working server が必要です（gasho-daemon の doctor の「端末」）。")
            .into_any_element(),
        None => div()
            .flex()
            .flex_col()
            .gap_3()
            .child(machine_picker(&candidates, &launcher.machine, busy, cx))
            .child(
                div()
                    .tw_text_xs()
                    .text_color(rgb(DESTRUCTIVE))
                    .child("選んでいた working server では、いま起動できません。ほかの working server を選んでください。"),
            )
            .into_any_element(),
        Some(machine) => render_form(
            &live.machines,
            machine,
            &candidates,
            launcher,
            inputs,
            launcher.effective_agent(machine, live),
            layer,
            cx,
        ),
    };
    div().flex().flex_col().gap_4().child(header).child(body)
}

fn close_button(
    id: &'static str,
    busy: bool,
    cx: &Context<Root>,
    close: fn(&mut Root, &mut Context<Root>),
) -> impl IntoElement {
    div()
        .id(id)
        .flex_none()
        .p_1()
        .rounded(px(RADIUS_SM))
        .when(busy, |b| b.opacity(0.4))
        .hover_now(move |b| if !busy { b.bg(rgb(SURFACE_HOVER)) } else { b })
        .when(!busy, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| close(this, cx)))
        })
        .child(icon("x", 16., rgb(MUTED_FG)))
}

/// The working servers to pick from, as chips, when there are several.
fn machine_picker(candidates: &[&MachineInfo], picked: &str, busy: bool, cx: &Context<Root>) -> AnyElement {
    field_label("working server")
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(candidates.iter().enumerate().map(|(i, m)| {
                    let on = m.id == picked;
                    let id = m.id.clone();
                    div()
                        .id(("launch-machine", i))
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(32.))
                        .px_3()
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(if on { border_hover() } else { border() })
                        .when(on, |b| b.bg(rgb(SURFACE_RAISED)))
                        .tw_text_sm()
                        .when(!busy, |b| {
                            b.cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| this.launcher_machine(&id, cx)))
                        })
                        .child(dot(EMERALD))
                        .child(m.name.clone())
                })),
        )
        .into_any_element()
}

fn agent_picker(machine: &MachineInfo, picked: &str, busy: bool, cx: &Context<Root>) -> AnyElement {
    let mut chips = div().flex().flex_wrap().gap_2();
    let mut reasons = Vec::new();
    for (agent, problem) in agent_choices(machine) {
        let enabled = !busy && problem.is_none();
        let on = agent == picked;
        chips = chips.child(
            div()
                .id((ElementId::from("launch-agent"), agent))
                .flex()
                .items_center()
                .h(px(32.))
                .px_3()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(if on { border_hover() } else { border() })
                .when(on, |b| b.bg(rgb(SURFACE_RAISED)))
                .tw_text_sm()
                .when(problem.is_some(), |b| b.opacity(0.5))
                .hover_now(move |b| if enabled { b.bg(rgb(SURFACE_HOVER)) } else { b })
                .when(enabled, |b| {
                    b.cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.pick_launch_agent(agent, cx)))
                })
                .child(agent_name(agent)),
        );
        reasons.extend(problem);
    }
    field_label("エージェント")
        .child(chips)
        .children(
            reasons
                .into_iter()
                .map(|reason| div().tw_text_xs().text_color(rgb(MUTED_FG)).child(reason)),
        )
        .into_any_element()
}

/// The accounts to start the session with, as chips, the default first and picked until another is.
fn account_picker(
    accounts: &[&AgentAccount],
    usage: impl Fn(&AgentAccount) -> Option<String>,
    picked: Option<&str>,
    busy: bool,
    cx: &Context<Root>,
) -> AnyElement {
    field_label("アカウント")
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(accounts.iter().enumerate().map(|(i, account)| {
                    let on = picked.map_or(account.is_default, |id| id == account.id);
                    let id = account.id.clone();
                    let name = account_name(account);
                    let usage = usage(account);
                    div()
                        .id(("launch-account", i))
                        .flex()
                        .items_center()
                        .h(px(32.))
                        .px_3()
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(if on { border_hover() } else { border() })
                        .when(on, |b| b.bg(rgb(SURFACE_RAISED)))
                        .tw_text_sm()
                        .hover_now(move |b| if !busy { b.bg(rgb(SURFACE_HOVER)) } else { b })
                        .when(!busy, |b| {
                            b.cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| this.pick_launch_account(&id, cx)))
                        })
                        .child(if account.is_default {
                            format!("{name}（既定）")
                        } else {
                            name.to_owned()
                        })
                        .children(usage.map(|usage| div().ml_2().tw_text_xs().text_color(rgb(MUTED_FG)).child(usage)))
                })),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_form(
    machines: &Machines,
    machine: &MachineInfo,
    candidates: &[&MachineInfo],
    launcher: &Launcher,
    inputs: &[Entity<TextInput>],
    agent: &str,
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let busy = launcher.busy();
    let marks = machines.shows_agents();
    let folder = inputs[FOLDER].read(cx).text().trim().to_owned();
    let can_make = can_make(machine);
    let choices = folder_choices(&machine.folders, &launcher.made, can_make);
    let composing = [FOLDER, LAUNCH_NAME, FOLDER_NAME, CLONE_REPO, CLONE_AS]
        .iter()
        .any(|&i| inputs[i].read(cx).is_composing());
    let mut form = div().flex().flex_col().gap_4();
    if candidates.len() > 1 {
        form = form.child(machine_picker(candidates, &machine.id, busy, cx));
    }
    if offers_agent_choice(machine) {
        form = form.child(agent_picker(machine, agent, busy, cx));
    }
    let accounts = account_choices(machine, agent);
    if !accounts.is_empty() {
        let picked = launch_account(machine, agent, launcher.account.as_deref());
        let usage = |account: &AgentAccount| {
            machine
                .can_read_account_usage
                .then(|| account_usage_line(machines.usage_of(&machine.id, agent, Some(&account.id)), agent))
                .flatten()
        };
        form = form.child(account_picker(&accounts, usage, picked.as_deref(), busy, cx));
    }
    let name_label = if agent == CLAUDE {
        "名前（任意。公式アプリにこの名前で出ます）"
    } else {
        "名前（任意）"
    };
    form = form.child(field_label(name_label).child(inputs[LAUNCH_NAME].clone()));
    let chips = div()
        .flex()
        .flex_wrap()
        .gap_2()
        .children(choices.iter().enumerate().map(|(i, path)| {
            let on = *path == folder;
            let picked = path.clone();
            div()
                .id(("folder", i))
                .px_2()
                .py_1()
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(if on { border_hover() } else { border() })
                .bg(rgb(if on { SURFACE_RAISED } else { BACKGROUND }))
                .font_family(MONO)
                .tw_text_xs()
                .text_color(rgb(if on { FOREGROUND } else { MUTED_FG }))
                .hover_now(move |b| {
                    if !busy {
                        b.bg(rgb(SURFACE_HOVER)).text_color(rgb(FOREGROUND))
                    } else {
                        b
                    }
                })
                .when(!busy, |b| {
                    b.cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.pick_folder(&picked, cx)))
                })
                .child(mono_text(clip(path, 80)))
        }));
    let mut folders = field_label("フォルダー").child(inputs[FOLDER].clone()).child(chips);
    if can_make {
        let tool_button = |id: &'static str, name: &'static str, label: &'static str, tool: Tool| {
            let on = launcher.tool == Some(tool);
            let enabled = !folder.is_empty() && !busy;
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
                .when(on, |b| b.bg(rgb(SURFACE_RAISED)))
                .tw_text_xs()
                .text_color(rgb(if on { FOREGROUND } else { MUTED_FG }))
                .when(!enabled, |b| b.opacity(0.5))
                .hover_now(move |b| {
                    if enabled {
                        b.bg(rgb(SURFACE_RAISED)).text_color(rgb(FOREGROUND))
                    } else {
                        b
                    }
                })
                .when(enabled, |b| {
                    b.cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| this.toggle_tool(tool, window, cx)))
                })
                .child(icon(name, 14., rgb(if on { FOREGROUND } else { MUTED_FG })))
                .child(label)
        };
        folders = folders.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(tool_button(
                    "tool-folder",
                    "folder-plus",
                    "新しいフォルダー",
                    Tool::Folder,
                ))
                .child(tool_button(
                    "tool-clone",
                    "folder-git-2",
                    "GitHub から clone",
                    Tool::Clone,
                )),
        );
    } else {
        folders = folders.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(format!(
            "フォルダーの作成と clone は、{} の gasho-daemon を 0.10.0 以上に更新すると使えます。",
            machine.name
        )));
    }
    let working = launcher.working.as_ref().map(|(t, _)| *t);
    if can_make && !folder.is_empty() {
        match launcher.tool {
            Some(Tool::Folder) => {
                let name = inputs[FOLDER_NAME].read(cx).text().trim().to_owned();
                let ready = !busy && !name.is_empty() && !composing;
                folders = folders.child(
                    tool_panel()
                        .child(
                            field_label("選んだフォルダーの中に作るフォルダーの名前")
                                .child(inputs[FOLDER_NAME].clone()),
                        )
                        .child(
                            tool_footer(child_path(&folder, if name.is_empty() { "…" } else { &name })).child(
                                quiet_button(
                                    "make-folder",
                                    if working == Some(Tool::Folder) {
                                        "作っています…"
                                    } else {
                                        "作る"
                                    },
                                    ready,
                                )
                                .when(ready, |b| {
                                    b.on_click(cx.listener(|this, _, _, cx| this.make_folder(cx)))
                                }),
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
                        .child(field_label("リポジトリ（owner/name か、GitHub の URL）").child(inputs[CLONE_REPO].clone()))
                        .child(
                            field_label("フォルダーの名前（任意。空ならリポジトリの名前）").child(inputs[CLONE_AS].clone()),
                        )
                        .child(
                            tool_footer(child_path(&folder, &target)).child(
                                quiet_button(
                                    "clone-here",
                                    if working == Some(Tool::Clone) {
                                        "clone しています…"
                                    } else {
                                        "clone する"
                                    },
                                    ready,
                                )
                                .when(working == Some(Tool::Clone), |b| {
                                    b.flex_row_reverse().gap(px(6.)).child(
                                        anim::spinner(
                                            "clone-here-spin",
                                            "loader-circle",
                                            14.,
                                            anim::dimmed(FOREGROUND),
                                        )
                                        .over(layer),
                                    )
                                })
                                .when(ready, |b| b.on_click(cx.listener(|this, _, _, cx| this.clone_in_launcher(cx)))),
                            ),
                        )
                        .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(format!(
                            "{} の GitHub CLI で gh repo clone します。gh のログインが要ります。大きいリポジトリでは数分かかります。",
                            machine.name
                        ))),
                );
            }
            None => {}
        }
    }
    if let Some(error) = launcher.tool_error.clone() {
        folders = folders.child(div().tw_text_sm().text_color(rgb(DESTRUCTIVE)).child(error));
    }
    if let Some((text, path, offer)) = launcher.made_notice.clone() {
        let pick = path.clone();
        folders = folders.child(
            notice_box(EMERALD)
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
                                .text_color(rgb(MUTED_FG))
                                .child(mono_text(path.clone())),
                        ),
                )
                .when(offer && folder != path, |b| {
                    b.child(
                        quiet_button("pick-made", "このフォルダーを選ぶ", !busy).when(!busy, |b| {
                            b.on_click(cx.listener(move |this, _, _, cx| this.pick_made(&pick, cx)))
                        }),
                    )
                }),
        );
    }
    form = form.child(folders).child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(if can_make {
        "一覧には、Claude Code が信頼しているフォルダーと、その親フォルダーが出ます。Claude Code がまだ信頼していないフォルダーで起動するときは、信頼するかを先に確かめます。"
    } else {
        "一覧に出るのは、Claude Code がすでに信頼しているフォルダーです。ほかのフォルダーは、端末で一度 claude を起動して信頼してから使ってください。"
    }));
    if let Some(error) = launcher.error.clone() {
        form = form.child(div().tw_text_sm().text_color(rgb(DESTRUCTIVE)).child(error));
    }
    if let Some(notice) = launcher.notice.clone() {
        form = form.child(div().tw_text_sm().text_color(rgb(MUTED_FG)).child(notice));
    }
    form = match &launcher.flow {
        LaunchFlow::NeedsTrust { launch, warnings } => form.child(render_trust(&launch.cwd, warnings, !busy, cx)),
        flow => {
            let ready = !busy && !composing && !folder.is_empty();
            form.child(
                div().flex().child(
                    button(
                        "launch",
                        if flow.is_sending() {
                            "起動しています…（最大30秒）"
                        } else {
                            "起動する"
                        },
                        ready,
                    )
                    .flex_row_reverse()
                    .child(icon("plus", 16., rgb(PRIMARY_FG)))
                    .when(ready, |b| b.on_click(cx.listener(|this, _, _, cx| this.launch(cx)))),
                ),
            )
        }
    };
    if machine.can_resume {
        form = form.child(render_history(launcher, composing, marks, cx));
    }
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
        .bg(gpui::rgba(0x0a0a0a66))
}

/// Where the tool's folder goes, beside its button.
fn tool_footer(target: String) -> gpui::Div {
    div().flex().flex_wrap().items_center().justify_between().gap_2().child(
        div()
            .flex_1()
            .min_w_0()
            .font_family(MONO)
            .tw_text_xs()
            .text_color(rgb(MUTED_FG))
            .child(mono_text(target)),
    )
}

/// Claude Code asks whether to trust the folder: the launch is sent again with `trust` only when the person agrees.
fn render_trust(cwd: &str, warnings: &[String], enabled: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let text = |t: &'static str| div().text_color(alpha(AMBER_100, 0xe6)).child(t);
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
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child("このフォルダーは、まだ Claude Code に信頼されていません"),
                ),
        )
        .child(div().font_family(MONO).tw_text_xs().text_color(alpha(AMBER_100, 0xcc)).child(mono_text(cwd.to_owned())))
        .child(text(
            "信頼すると、Claude Code はこのフォルダーのファイルを読み書きし、コマンドを実行できるようになります。フォルダーの中の設定（.claude/settings.json の許可や hooks など）も使われます。自分で作ったものや、よく知っているリポジトリだけを信頼してください。信頼したことは Claude Code に保存され、次からは確かめません。",
        ))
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
                            .child("Claude Code からの注意"),
                    )
                    .children(warnings.iter().map(|w| {
                        div()
                            .px_2()
                            .py(px(6.))
                            .rounded(px(RADIUS_SM))
                            .bg(gpui::rgba(0x00000033))
                            .tw_text_xs()
                            .text_color(alpha(AMBER_50, 0xe6))
                            .child(w.clone())
                    })),
            )
        })
        .child(
            div()
                .tw_text_xs()
                .text_color(alpha(AMBER_100, 0xb3))
                .child("フォルダーの .mcp.json に MCP サーバーがあっても、Gasho は有効にしません（使わない設定にして起動します）。"),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    quiet_button("trust-cancel", "やめる", true)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_trust(cx))),
                )
                .child(
                    button("trust", "信頼して起動する", enabled)
                        .when(enabled, |b| b.on_click(cx.listener(|this, _, _, cx| this.trust_launch(cx)))),
                ),
        )
}

/// The past conversations of the folder in the field, each to open again.
fn render_history(launcher: &Launcher, blocked: bool, marks: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let reading = launcher.reading.is_some();
    let busy = launcher.busy();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0., |d| d.as_millis() as f64);
    let ready = !reading && !blocked;
    let section = field_label("過去の会話から再開")
        .pt_4()
        .border_t_1()
        .border_color(border())
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    quiet_button(
                        "history",
                        if reading {
                            "読み込み中…"
                        } else {
                            "履歴を読む"
                        },
                        ready,
                    )
                    .when(ready, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.read_history(cx)))
                    }),
                )
                .child(
                    div()
                        .id("subfolders")
                        .flex()
                        .gap_1()
                        .tw_text_xs()
                        .text_color(rgb(MUTED_FG))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_subfolders(cx)))
                        .child(if launcher.subfolders { "☑" } else { "☐" })
                        .child("中のフォルダーも含める"),
                ),
        );
    let Some((cwd, history)) = &launcher.history else {
        return section;
    };
    if history.is_empty() {
        return section.child(
            div()
                .tw_text_xs()
                .text_color(rgb(SUBTLE_FG))
                .child(format!("{cwd} に再開できる会話はありません")),
        );
    }
    section.children(
        history
            .iter()
            .enumerate()
            .map(|(i, past)| render_past(i, past, now, !busy && !blocked, marks, cx)),
    )
}

fn render_past(
    index: usize,
    past: &PastConversation,
    now: f64,
    enabled: bool,
    marks: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let mark = marks
        .then(|| agent_mark(("past-agent", index), agent_of(past.agent.as_deref())))
        .flatten();
    let title: SharedString = past
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map_or_else(|| past.session_id.chars().take(8).collect::<String>(), |t| clip(t, 120))
        .into();
    let session_id = past.session_id.clone();
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(border())
        .bg(rgb(BACKGROUND))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .children(mark)
                        .child(div().min_w_0().truncate().child(title)),
                )
                .child(div().truncate().tw_text_xs().text_color(rgb(SUBTLE_FG)).child(format!(
                    "{} ・ {}",
                    past.cwd,
                    relative_time(past.last_activity_at, now)
                ))),
        )
        .child(quiet_button(("resume", index), "再開", enabled).when(enabled, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.resume(&session_id, cx)))
        }))
}

/// The launcher's tools: a folder made, or a repository cloned, inside the folder picked.
impl Root {
    fn pick_launch_agent(&mut self, agent: &'static str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(launcher) = live.launcher.as_ref().filter(|l| !l.busy()) else {
            return;
        };
        if !selected_machine(live, launcher).is_some_and(|machine| machine.usable(agent)) {
            return;
        }
        if let Some(launcher) = &mut live.launcher {
            launcher.agent = Some(agent);
            // Accounts are the agent's own: another agent starts with its default.
            launcher.account = None;
            launcher.flow.cancel();
            launcher.error = None;
            cx.notify();
        }
    }

    fn pick_launch_account(&mut self, account: &str, cx: &mut Context<Self>) {
        let Some(launcher) = self.launcher_mut().filter(|l| !l.busy()) else {
            return;
        };
        launcher.account = Some(account.to_owned());
        launcher.flow.cancel();
        launcher.error = None;
        cx.notify();
    }

    fn toggle_tool(&mut self, tool: Tool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(launcher) = self.launcher_mut().filter(|l| !l.busy()) else {
            return;
        };
        launcher.tool = (launcher.tool != Some(tool)).then_some(tool);
        launcher.tool_error = None;
        let open = launcher.tool;
        match open {
            Some(Tool::Folder) => window.focus(&self.focus(FOLDER_NAME, cx), cx),
            Some(Tool::Clone) => window.focus(&self.focus(CLONE_REPO, cx), cx),
            None => {}
        }
        cx.notify();
    }

    /// Picks a folder a clone made, closing the tool: left open, it would clone into the repository just picked.
    fn pick_made(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Some(launcher) = self.launcher_mut() {
            launcher.tool = None;
            launcher.flow.cancel();
            launcher.error = None;
        }
        self.pick_folder(path, cx);
    }

    /// Sends a tool's command for the folder in the field: the `requestId`, once sent.
    fn send_tool(
        &mut self,
        tool: Tool,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) {
        let parent = self.value(FOLDER, cx);
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(launcher) = &live.launcher else {
            return;
        };
        let sent = live.send(&build(request_id.clone(), launcher.machine.clone(), parent));
        let Some(launcher) = &mut live.launcher else {
            return;
        };
        launcher.made_notice = None;
        match sent {
            Ok(()) => {
                launcher.working = Some((tool, request_id));
                launcher.tool_error = None;
            }
            Err(e) => launcher.tool_error = Some(e.to_string().into()),
        }
        cx.notify();
    }

    /// Whether the tool can be sent now: nothing waits, the IME is not converting, and a folder is picked.
    fn tool_ready(&mut self, fields: &[usize], cx: &mut Context<Self>) -> bool {
        if self.composing(fields, cx) || self.value(FOLDER, cx).is_empty() {
            return false;
        }
        self.launcher_mut().is_some_and(|l| !l.busy())
    }

    fn tool_problem(&mut self, problem: &str, cx: &mut Context<Self>) {
        if let Some(launcher) = self.launcher_mut() {
            launcher.tool_error = Some(problem.to_owned().into());
        }
        cx.notify();
    }

    pub(super) fn make_folder(&mut self, cx: &mut Context<Self>) {
        if !self.tool_ready(&[FOLDER, FOLDER_NAME], cx) {
            return;
        }
        let name = self.value(FOLDER_NAME, cx);
        if let Some(problem) = folder_name_problem(&name) {
            return self.tool_problem(problem, cx);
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
        let problem = repo_problem(&repo).or(if name.is_empty() {
            repo_folder_name(&repo)
                .is_none()
                .then_some("clone 先のフォルダーの名前を入れてください。")
        } else {
            folder_name_problem(&name)
        });
        if let Some(problem) = problem {
            return self.tool_problem(problem, cx);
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

    /// What the answer to a tool changes: a folder made is picked at once; a clone is offered to pick.
    pub(super) fn tool_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(launcher) = self.launcher_mut() else {
            return;
        };
        let Some((tool, _)) = launcher.working.take_if(|(_, r)| r == request_id) else {
            return;
        };
        let path = result.path.clone().filter(|_| result.ok);
        let Some(path) = path else {
            launcher.tool_error = Some(match tool {
                Tool::Folder => failed("フォルダーを作れませんでした", result),
                Tool::Clone => failed("clone できませんでした", result),
            });
            cx.notify();
            return;
        };
        launcher.made.push(path.clone());
        match tool {
            Tool::Folder => {
                launcher.tool = None;
                launcher.flow.cancel();
                launcher.made_notice = Some(("フォルダーを作って、選びました".into(), path.clone(), false));
                self.set_value(FOLDER_NAME, "", cx);
                self.set_value(FOLDER, &path, cx);
            }
            Tool::Clone => {
                // The folder picked stays, so that more repositories can be cloned next to this one.
                let repo = self.value(CLONE_REPO, cx);
                if let Some(launcher) = self.launcher_mut() {
                    launcher.made_notice = Some((format!("{repo} を clone しました").into(), path, true));
                }
                self.set_value(CLONE_REPO, "", cx);
                self.set_value(CLONE_AS, "", cx);
            }
        }
        cx.notify();
    }
}
