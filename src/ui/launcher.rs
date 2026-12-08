//! The right pane that starts a session on a machine, or opens one of the folder's past conversations again.

use std::time::{SystemTime, UNIX_EPOCH};

use gasho_gpui::launch::{LaunchFlow, ago};
use gasho_gpui::state::PastConversation;
use gpui::{Context, Entity, SharedString, div, prelude::*, px, rgb};

use super::input::TextInput;
use super::theme::*;
use super::{FOLDER, LAUNCH_NAME, Launcher, Live, Root};

pub fn render(
    live: &Live,
    launcher: &Launcher,
    inputs: &[Entity<TextInput>],
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machine = live.machines.list.iter().find(|m| m.id == launcher.machine);
    let name = machine.map_or_else(|| launcher.machine.clone(), |m| m.name.clone());
    let header = div()
        .flex()
        .items_center()
        .gap_2()
        .px_6()
        .py_4()
        .border_b_1()
        .border_color(border())
        .bg(rgb(SURFACE))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_lg()
                .child(format!("新しいセッション ・ {name}")),
        )
        .child(
            quiet_button("launcher-close", "閉じる", true)
                .on_click(cx.listener(|this, _, _, cx| this.close_launcher(cx))),
        );
    // With several working servers, the one to start the session on is picked here.
    let machines = &live.machines.list;
    let picker = (machines.len() > 1).then(|| {
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .px_6()
            .pt_4()
            .children(machines.iter().enumerate().map(|(i, m)| {
                let picked = m.id == launcher.machine;
                let id = m.id.clone();
                div()
                    .id(("launch-machine", i))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1()
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(if picked { border_hover() } else { border() })
                    .when(picked, |b| b.bg(rgb(SURFACE_HOVER)))
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.launcher_machine(&id, cx)))
                    .child(dot(if m.connected { EMERALD } else { NEUTRAL_DOT }))
                    .child(m.name.clone())
            }))
    });
    let body = div()
        .id("launcher")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px_6()
        .py_4()
        .flex()
        .flex_col()
        .gap_4()
        .when_some(launcher.error.clone(), |b, error| {
            b.child(div().text_xs().text_color(rgb(DESTRUCTIVE)).child(error))
        })
        .when_some(launcher.notice.clone(), |b, notice| {
            b.child(div().text_xs().text_color(rgb(MUTED_FG)).child(notice))
        });
    let body = match (machine, &launcher.flow) {
        (None, _) => body.child(div().text_color(rgb(SUBTLE_FG)).child("このマシンは一覧から外れました")),
        (Some(_), LaunchFlow::NeedsTrust { launch, warnings }) => {
            body.child(render_trust(&launch.cwd, warnings, !launcher.busy(), cx))
        }
        (Some(machine), flow) => {
            let folder = inputs[FOLDER].clone();
            let composing = [FOLDER, LAUNCH_NAME].iter().any(|&i| inputs[i].read(cx).is_composing());
            let sending = flow.is_sending();
            let ready = !launcher.busy() && !composing;
            let offline = !machine.connected;
            body.when(offline, |b| {
                b.child(
                    div()
                        .text_xs()
                        .text_color(rgb(DESTRUCTIVE))
                        .child("このマシンはオフラインです"),
                )
            })
            .child(
                section("フォルダー")
                    .child(folder)
                    .when(!machine.folders.is_empty(), |b| {
                        b.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .children(machine.folders.iter().enumerate().map(|(i, path)| {
                                    let picked = path.clone();
                                    div()
                                        .id(("folder", i))
                                        .px_2()
                                        .py_1()
                                        .rounded(px(RADIUS_MD))
                                        .border_1()
                                        .border_color(border())
                                        .bg(rgb(BACKGROUND))
                                        .text_xs()
                                        .text_color(rgb(MUTED_FG))
                                        .cursor_pointer()
                                        .hover(|b| b.bg(rgb(SURFACE_HOVER)).text_color(rgb(FOREGROUND)))
                                        .on_click(cx.listener(move |this, _, _, cx| this.pick_folder(&picked, cx)))
                                        .child(clip(path, 80))
                                })),
                        )
                    }),
            )
            .child(section("名前（任意）").child(inputs[LAUNCH_NAME].clone()))
            .child(
                div().flex().child(
                    button("launch", if sending { "起動中…" } else { "起動" }, ready && !offline)
                        .when(ready && !offline, |b| {
                            b.on_click(cx.listener(|this, _, _, cx| this.launch(cx)))
                        }),
                ),
            )
            .when(machine.can_resume, |b| {
                b.child(render_history(launcher, composing || offline, cx))
            })
        }
    };
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(header)
        .children(picker)
        .child(body)
}

fn section(label: &'static str) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_xs().text_color(rgb(MUTED_FG)).child(label))
}

/// Claude Code asks whether to trust the folder: the launch is sent again with `trust` only when the person agrees.
fn render_trust(cwd: &str, warnings: &[String], enabled: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(rgb(AMBER))
        .bg(soft(AMBER))
        .child(div().text_color(rgb(AMBER)).child("このフォルダーを信頼しますか？"))
        .child(div().text_xs().text_color(rgb(MUTED_FG)).child(format!(
            "Claude Code は、まだ信頼していないフォルダー {cwd} で起動してよいかを聞いています。信頼すると、フォルダーにある設定や許可がそのまま使われます。"
        )))
        .children(
            warnings
                .iter()
                .map(|w| div().text_xs().text_color(rgb(DESTRUCTIVE)).child(format!("・{w}"))),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(
                    button("trust", "このフォルダーを信頼して起動する", enabled)
                        .when(enabled, |b| b.on_click(cx.listener(|this, _, _, cx| this.trust_launch(cx)))),
                )
                .child(
                    quiet_button("trust-cancel", "キャンセル", true)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_trust(cx))),
                ),
        )
}

/// The past conversations of the folder in the field, each to open again.
fn render_history(launcher: &Launcher, blocked: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let reading = launcher.reading.is_some();
    let busy = launcher.busy();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0., |d| d.as_millis() as f64);
    let ready = !reading && !blocked;
    let section = section("過去の会話から再開")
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
                        .text_xs()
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
                .text_xs()
                .text_color(rgb(SUBTLE_FG))
                .child(format!("{cwd} に再開できる会話はありません")),
        );
    }
    section.children(
        history
            .iter()
            .enumerate()
            .map(|(i, past)| render_past(i, past, now, !busy && !blocked, cx)),
    )
}

fn render_past(
    index: usize,
    past: &PastConversation,
    now: f64,
    enabled: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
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
        .bg(rgb(SURFACE))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().truncate().child(title))
                .child(div().truncate().text_xs().text_color(rgb(SUBTLE_FG)).child(format!(
                    "{} ・ {}",
                    past.cwd,
                    ago(past.last_activity_at, now)
                ))),
        )
        .child(quiet_button(("resume", index), "再開", enabled).when(enabled, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.resume(&session_id, cx)))
        }))
}
