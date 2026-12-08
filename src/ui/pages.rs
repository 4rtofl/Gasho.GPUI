//! The pages of the sidebar besides home and the sessions: a worktree without sessions, the devices and the settings.

use std::time::{SystemTime, UNIX_EPOCH};

use gasho_gpui::launch::ago;
use gasho_gpui::worktree::{WorktreeEntry, basename};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb};

use super::icons::icon;
use super::theme::{
    AMBER, DESTRUCTIVE, EMERALD, FOREGROUND, MONO, MUTED_FG, NEUTRAL_DOT, RADIUS_2XL, RADIUS_MD, RADIUS_XL, SUBTLE_FG,
    SURFACE, SURFACE_RAISED, border, button, danger_button, edge,
};
use super::{Link, Live, Root};

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0., |d| d.as_millis() as f64)
}

/// A page: its title and what is under it, with a button at the right of the title.
fn page(
    id: &'static str,
    title: impl Into<SharedString>,
    subtitle: Option<String>,
    action: Option<AnyElement>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .px_6()
        .py_5()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_start()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(title.into()))
                        .when_some(subtitle, |b, s| {
                            b.child(div().text_sm().text_color(rgb(MUTED_FG)).child(s))
                        }),
                )
                .children(action),
        )
}

/// A box of the page, under a heading with an icon.
fn panel(name: &'static str, title: impl Into<SharedString>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(RADIUS_2XL))
        .bg(rgb(SURFACE))
        .border_1()
        .border_color(border())
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child(icon(name, 16., rgb(MUTED_FG)))
                .child(title.into()),
        )
}

/// A worktree without sessions (or whose sessions are gone): where to start one.
pub fn render_worktree(
    live: &Live,
    entry: Option<&WorktreeEntry>,
    path: &str,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machine = entry.and_then(|e| live.machines.list.iter().find(|m| m.id == e.machine_id));
    let title = entry.map_or_else(|| basename(path).to_owned(), |e| e.title().to_owned());
    let subtitle = entry.map(|e| {
        [e.repo.clone(), Some(e.machine_name.clone())]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    });
    let can_launch = machine.is_some_and(|m| m.connected && m.can_launch);
    let launch = machine.map(|m| (m.id.clone(), path.to_owned()));
    page("worktree", title, subtitle, None).child(
        panel("folder-git-2", "worktree")
            .child(
                div()
                    .font_family(MONO)
                    .text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child(path.to_owned()),
            )
            .child(div().text_sm().text_color(rgb(MUTED_FG)).child(if entry.is_none() {
                "この worktree は一覧から外れました。"
            } else if can_launch {
                "この worktree で動いているセッションはありません。"
            } else {
                "この working server ではセッションを起動できません（オフラインか、起動に対応していません）。"
            }))
            .when_some(launch.filter(|_| can_launch), |b, (machine, path)| {
                b.child(
                    div().flex().child(
                        button("worktree-launch", "この worktree で新しいセッション", true)
                            .on_click(cx.listener(move |this, _, _, cx| this.new_session(Some((&machine, &path)), cx))),
                    ),
                )
            }),
    )
}

fn fact(label: &'static str, value: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .gap_3()
        .text_sm()
        .child(div().w(px(120.)).flex_none().text_color(rgb(MUTED_FG)).child(label))
        .child(div().flex_1().min_w_0().truncate().child(value.into()))
}

fn link_text(link: &Link) -> (String, u32) {
    match link {
        Link::Connecting => ("接続中…".to_owned(), AMBER),
        Link::Online => ("オンライン".to_owned(), EMERALD),
        Link::Reconnecting(error) => (format!("再接続中（{error}）"), DESTRUCTIVE),
        Link::Stopped => ("切断".to_owned(), NEUTRAL_DOT),
    }
}

fn gigabytes(bytes: f64) -> String {
    format!("{:.1} GB", bytes / 1e9)
}

pub fn render_devices(live: &Live) -> impl IntoElement + use<> {
    let machines = &live.machines.list;
    let now = now();
    page(
        "devices",
        "端末",
        Some(format!("{} 台の working server", machines.len())),
        None,
    )
    .child(
        panel("key-round", "この端末")
            .child(fact("名前", live.connected.me.name.clone()))
            .child(fact("サーバー", live.connected.server.clone())),
    )
    .child(panel("monitor", "working server").children(if machines.is_empty() {
        vec![
            div()
                .text_sm()
                .text_color(rgb(SUBTLE_FG))
                .child(if live.machines.received {
                    "gasho-hub に登録された working server はありません"
                } else {
                    "一覧を待っています…"
                })
                .into_any_element(),
        ]
    } else {
        machines
            .iter()
            .map(|m| {
                let memory = live.machines.memory.get(&m.id);
                let facts = [
                    m.daemon_version.as_ref().map(|v| format!("gasho-daemon {v}")),
                    Some(format!("{} セッション", m.sessions.len())),
                    memory.map(|mem| format!("メモリ {} / {}", gigabytes(mem.used), gigabytes(mem.total))),
                    (!m.connected)
                        .then_some(m.last_seen)
                        .flatten()
                        .map(|at| format!("最終接続 {}", ago(at, now))),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · ");
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .rounded(px(RADIUS_XL))
                    .bg(rgb(SURFACE_RAISED))
                    .child(
                        div()
                            .size(px(8.))
                            .rounded_full()
                            .bg(rgb(if m.connected { EMERALD } else { NEUTRAL_DOT })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().truncate().text_sm().child(m.name.clone()))
                            .child(div().truncate().text_xs().text_color(rgb(MUTED_FG)).child(facts)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(if m.connected { EMERALD } else { SUBTLE_FG }))
                            .child(if m.connected {
                                "オンライン"
                            } else {
                                "オフライン"
                            }),
                    )
                    .into_any_element()
            })
            .collect()
    }))
}

pub fn render_settings(live: &Live, idle: bool, cx: &Context<Root>) -> impl IntoElement + use<> {
    let (link, color) = link_text(&live.link);
    let server = live.machines.server.as_ref();
    let latest = live.machines.latest.as_ref();
    page("settings", "設定", None, None)
        .child(
            panel("settings", "接続")
                .child(fact("サーバー", live.connected.server.clone()))
                .child(fact("この端末の名前", live.connected.me.name.clone()))
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .text_sm()
                        .child(div().w(px(120.)).flex_none().text_color(rgb(MUTED_FG)).child("状態"))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().size(px(8.)).rounded_full().bg(rgb(color)))
                                .child(link),
                        ),
                )
                .when_some(server, |b, server| b.child(fact("gasho-hub", server.version.clone())))
                .when_some(latest.and_then(|l| l.hub.clone()), |b, hub| {
                    b.child(fact("最新の gasho-hub", hub))
                })
                .when_some(latest.and_then(|l| l.daemon.clone()), |b, daemon| {
                    b.child(fact("最新の gasho-daemon", daemon))
                })
                .child(fact("このアプリ", env!("CARGO_PKG_VERSION"))),
        )
        .child(
            panel("log-out", "ログアウト")
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(MUTED_FG))
                        .child("この端末の登録を取り消し、登録コードの入力に戻ります。"),
                )
                .child(
                    div().flex().child(
                        danger_button("logout", "ログアウト", idle)
                            .border_1()
                            .border_color(edge(DESTRUCTIVE))
                            .rounded(px(RADIUS_MD))
                            .when(idle, |b| b.on_click(cx.listener(|this, _, _, cx| this.logout(cx)))),
                    ),
                ),
        )
}

/// What is said above the page while the connection is not up, or after something failed.
pub fn render_banner(live: &Live, message: Option<SharedString>) -> Option<impl IntoElement + use<>> {
    let link = match &live.link {
        Link::Online => None,
        other => Some(link_text(other)),
    };
    if link.is_none() && message.is_none() {
        return None;
    }
    Some(
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .px_6()
            .py_2()
            .border_b_1()
            .border_color(border())
            .text_xs()
            .when_some(link, |b, (text, color)| {
                b.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_color(rgb(MUTED_FG))
                        .child(div().size(px(6.)).rounded_full().bg(rgb(color)))
                        .child(text),
                )
            })
            .when_some(message, |b, message| {
                b.child(div().text_color(rgb(DESTRUCTIVE)).child(message))
            })
            .text_color(rgb(FOREGROUND)),
    )
}
