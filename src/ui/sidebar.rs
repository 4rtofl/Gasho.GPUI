//! The left pane: the server and the device, the connection, and the sessions of each machine.

use gasho_gpui::state::{MachineInfo, SessionInfo, SessionStatus, display_name};
use gpui::{Context, SharedString, div, prelude::*, px, rgb};

use super::theme::{
    ACCENT, ACCENT_SOFT, BORDER, CANVAS, ERROR, MUTED, ONLINE, SECONDARY, SURFACE, WAITING, WAITING_SOFT, badge, dot,
    quiet_button,
};
use super::{Link, Live, Root};

pub fn render(
    live: &Live,
    idle: bool,
    narrow: bool,
    message: Option<SharedString>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let (link, link_color) = match &live.link {
        Link::Connecting => ("接続中…".to_owned(), MUTED),
        Link::Online => ("オンライン".to_owned(), ONLINE),
        Link::Reconnecting(error) => (format!("再接続中（{error}）"), ERROR),
        Link::Stopped => ("切断".to_owned(), MUTED),
    };
    let top = div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .border_b_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().min_w_0().text_base().child("Gasho"))
                .child(
                    quiet_button("logout", "ログアウト", idle).on_click(cx.listener(|this, _, _, cx| this.logout(cx))),
                ),
        )
        .child(row("サーバー", live.connected.server.clone()))
        .child(row("端末名", live.connected.me.name.clone()))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(dot(link_color))
                .child(div().min_w_0().text_xs().text_color(rgb(SECONDARY)).child(link)),
        )
        .when_some(message, |b, message| {
            b.child(div().text_xs().text_color(rgb(ERROR)).child(message))
        });
    let open = live
        .detail
        .as_ref()
        .map(|d| (d.transcript.machine.as_str(), d.transcript.session_id.as_str()));
    let machines = &live.machines;
    let list = div()
        .id("machines")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .py_2()
        .flex()
        .flex_col()
        .gap_2()
        .when(machines.list.is_empty(), |b| {
            b.child(
                div()
                    .px_4()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child(if machines.received {
                        "gasho-hub に登録されたマシンはありません"
                    } else {
                        "マシンの一覧を待っています…"
                    }),
            )
        })
        .children(
            machines
                .list
                .iter()
                .enumerate()
                .map(|(i, m)| render_machine(i, m, open, cx)),
        );
    div()
        .w(px(if narrow { 224. } else { 288. }))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .border_r_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE))
        .child(top)
        .child(list)
}

fn row(label: &'static str, value: String) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .text_xs()
        .child(div().flex_none().text_color(rgb(MUTED)).child(label))
        .child(div().min_w_0().truncate().text_color(rgb(SECONDARY)).child(value))
}

fn render_machine(
    index: usize,
    machine: &MachineInfo,
    open: Option<(&str, &str)>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let launch = machine.connected && machine.can_launch;
    let id = machine.id.clone();
    let (state, color) = if machine.connected {
        ("オンライン", ONLINE)
    } else {
        ("オフライン", MUTED)
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_4()
                .py_1()
                .child(dot(color))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(rgb(SECONDARY))
                        .child(machine.name.clone()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_xs()
                        .text_color(rgb(MUTED))
                        .child(format!("{state} ・ {} 件", machine.sessions.len())),
                )
                .when(launch, |b| {
                    b.child(
                        quiet_button(("launch", index), "＋ 新規", true)
                            .h_6()
                            .px_2()
                            .text_xs()
                            .on_click(cx.listener(move |this, _, _, cx| this.open_launcher(&id, cx))),
                    )
                }),
        )
        .when(machine.sessions.is_empty(), |b| {
            b.child(
                div()
                    .px_4()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("セッションはありません"),
            )
        })
        .children(machine.sessions.iter().map(|s| {
            let selected = open == Some((machine.id.as_str(), s.session_id.as_str()));
            render_session(&machine.id, s, selected, cx)
        }))
}

fn render_session(
    machine: &str,
    session: &SessionInfo,
    selected: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let waiting = session.status == SessionStatus::Waiting;
    let permissions = session.permission_requests.len();
    let (status, status_color) = match session.status {
        SessionStatus::Waiting => ("確認待ち", WAITING),
        SessionStatus::Busy => ("実行中", ACCENT),
        SessionStatus::Idle => ("待機", MUTED),
        SessionStatus::Unknown => ("不明", MUTED),
    };
    let place = match &session.git_branch {
        Some(branch) => format!("{} ・ {branch}", session.cwd),
        None => session.cwd.clone(),
    };
    let id = SharedString::from(format!("session-{machine}-{}", session.session_id));
    let (machine, session_id) = (machine.to_owned(), session.session_id.clone());
    div()
        .id(id)
        .mx_2()
        .px_2()
        .py_2()
        .flex()
        .flex_col()
        .gap_1()
        .rounded_md()
        .border_l_2()
        .border_color(if selected {
            rgb(ACCENT)
        } else if waiting {
            rgb(WAITING)
        } else {
            gpui::transparent_black().into()
        })
        .cursor_pointer()
        .when(selected, |b| b.bg(rgb(ACCENT_SOFT)))
        .when(!selected, |b| b.hover(|b| b.bg(rgb(CANVAS))))
        .on_click(cx.listener(move |this, _, _, cx| this.open_session(&machine, &session_id, cx)))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().min_w_0().truncate().child(display_name(session)))
                .when(permissions > 0, |b| {
                    b.child(badge(format!("権限 {permissions}"), WAITING, WAITING_SOFT))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_xs()
                .child(dot(status_color))
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(if waiting { WAITING } else { SECONDARY }))
                        .child(status),
                )
                .when_some(session.waiting_for.clone(), |b, waiting_for| {
                    b.child(div().min_w_0().truncate().text_color(rgb(WAITING)).child(waiting_for))
                }),
        )
        .child(div().text_xs().text_color(rgb(MUTED)).truncate().child(place))
}
