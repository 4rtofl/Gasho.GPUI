//! Above a session, as on gasho-web (`components/session-tabs.tsx`, `views/session.tsx`): the tabs of the sessions in
//! the same worktree, with the worktree's past conversations before them, "+" after them and the header's toggle at the
//! right end; then the header, which can be hidden.

use gasho_gpui::hub;
use gasho_gpui::state::{
    ANTIGRAVITY, CLAUDE, CODEX, MachineInfo, SessionInfo, SessionStatus, agent_name, agent_of, display_name,
};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui::worktree::shown_status;
use gpui::{
    AnyElement, Context, Entity, FontWeight, MouseButton, SharedString, deferred, div, prelude::*, px, rgb, rgba,
};

use super::accounts::account_name;
use super::anim::Slots;
use super::builtin_plugins::TERMINAL_TEST;
use super::dialogs::Menu;
use super::icons::icon;
use super::input::TextInput;
use super::parts::RootLayers;
use super::theme::*;
use super::{Detail, History, Live, OutsideBanner, Popover, Root};

/// Banner above the tabs when Claude Code sessions started outside Gasho are open in the same worktree,
/// or after ending them (`components/outside-sessions.tsx`).
pub(super) fn render_outside_banner(banner: OutsideBanner, cx: &Context<Root>) -> impl IntoElement + use<> {
    let text: SharedString = match banner.notice.clone() {
        Some(notice) => notice,
        None => format!("Gasho の外で {} 件の会話が開いています", banner.outside_ids.len()).into(),
    };
    let is_notice = banner.notice.is_some();
    let usable = banner.usable;
    let machine_id = banner.machine_id;
    let worktree_path = banner.worktree_path;
    let worktree_key_dismiss = banner.worktree_key.clone();
    let worktree_key_clear = banner.worktree_key;
    let outside_ids = banner.outside_ids;
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .px_4()
        .py(px(6.))
        .border_b_1()
        .border_color(border())
        .bg(rgb(SURFACE))
        .text_xs()
        .text_color(rgb(MUTED_FG))
        .child(div().flex_1().min_w_0().child(text))
        .child(if is_notice {
            icon_button("outside-notice-close", "x", 24., 14.)
                .on_click(cx.listener(move |this, _, _, cx| this.clear_outside_notice(&worktree_key_clear, cx)))
                .into_any_element()
        } else {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .id("outside-move")
                        .flex_none()
                        .whitespace_nowrap()
                        .px_2()
                        .py_1()
                        .rounded(px(RADIUS_MD))
                        .border_1()
                        .border_color(border())
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(FOREGROUND))
                        .when(usable, |b| {
                            b.cursor_pointer().hover(|b| b.bg(rgb(SURFACE_RAISED))).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.ask_end_outside(&machine_id, &worktree_path, cx)
                                }),
                            )
                        })
                        .when(!usable, |b| b.opacity(0.4))
                        .child("Gasho に移す"),
                )
                .child(
                    icon_button("outside-dismiss", "x", 24., 14.).on_click(cx.listener(move |this, _, _, cx| {
                        this.dismiss_outside(&worktree_key_dismiss, outside_ids.clone(), cx)
                    })),
                )
                .into_any_element()
        })
}

/// A round button of an icon, in the muted color that brightens under the mouse.
pub fn icon_button(
    id: impl Into<gpui::ElementId>,
    name: &'static str,
    box_px: f32,
    icon_px: f32,
) -> gpui::Stateful<gpui::Div> {
    icon_box(id, box_px).child(icon(name, icon_px, rgb(MUTED_FG)))
}

/// [`icon_button`] without its icon.
fn icon_box(id: impl Into<gpui::ElementId>, box_px: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(box_px))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .text_color(rgb(MUTED_FG))
        .cursor_pointer()
        .hover(|b| b.bg(rgb(SURFACE_RAISED)).text_color(rgb(FOREGROUND)))
}

/// A loader turning (`animate-spin`): [`spinning`]'s `loader-circle`.
fn loader(id: impl Into<gpui::ElementId>, size: f32, color: u32, opacity: f32, over: &Slots) -> AnyElement {
    spinning(id, "loader-circle", size, rgb(color), opacity, over)
}

/// The color of a session's dot.
pub fn session_dot(machine: &MachineInfo, session: &SessionInfo) -> u32 {
    if !machine.connected {
        return 0x404040;
    }
    match shown_status(session) {
        SessionStatus::Busy | SessionStatus::Waiting => AMBER,
        SessionStatus::Idle => EMERALD,
        SessionStatus::Unknown => NEUTRAL_DOT,
    }
}

/// Whether a session's dot pings: while it works or waits for an answer (gasho-web's `StatusDot`).
pub(super) fn pings(machine: &MachineInfo, session: &SessionInfo) -> bool {
    machine.connected && matches!(shown_status(session), SessionStatus::Busy | SessionStatus::Waiting)
}

pub fn render_tabs(
    live: &Live,
    detail: &Detail,
    header_open: bool,
    popover: Option<Popover>,
    layers: RootLayers,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let open = live.open_session();
    let (machine, session) = match open {
        Some((m, s)) => (Some(m), Some(s)),
        None => (None, None),
    };
    // The sessions Gasho shows in the same worktree on the same machine, in the order they started.
    let folder = session.map(|s| s.worktree.as_ref().map_or(s.cwd.clone(), |w| w.path.clone()));
    let mut tabs: Vec<&SessionInfo> = match (machine, &folder) {
        (Some(m), Some(folder)) => m
            .sessions
            .iter()
            .filter(|s| {
                s.is_listed()
                    && (s.managed || Some(s.session_id.as_str()) == session.map(|o| o.session_id.as_str()))
                    && s.worktree.as_ref().map_or(&s.cwd, |w| &w.path) == folder
            })
            .collect(),
        _ => vec![],
    };
    tabs.sort_by(|a, b| {
        a.started_at
            .unwrap_or(0.)
            .total_cmp(&b.started_at.unwrap_or(0.))
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    let sessions = div()
        .id("tabs")
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .gap_1()
        .overflow_x_scroll()
        .children(tabs.into_iter().filter_map(|s| {
            let m = machine?;
            Some(render_tab(
                m,
                s,
                s.session_id == detail.transcript.session_id,
                live,
                layers.root,
                cx,
            ))
        }));
    tab_bar(
        live,
        machine,
        &detail.history,
        popover,
        Some(sessions.into_any_element()),
        layers,
        cx,
    )
    .child(
        div().mr_2().child(
            icon_button(
                "tabs-header",
                if header_open {
                    "panel-top-close"
                } else {
                    "panel-top-open"
                },
                32.,
                16.,
            )
            .rounded(px(RADIUS_LG))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_header(cx))),
        ),
    )
}

pub(super) fn render_worktree_tabs(
    live: &Live,
    machine: &MachineInfo,
    popover: Option<Popover>,
    layers: RootLayers,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    tab_bar(live, Some(machine), &live.worktree_history, popover, None, layers, cx)
}

fn tab_bar(
    live: &Live,
    machine: Option<&MachineInfo>,
    history: &History,
    popover: Option<Popover>,
    sessions: Option<AnyElement>,
    layers: RootLayers,
    cx: &Context<Root>,
) -> gpui::Div {
    let launching = live.tab_launch.is_some();
    let can_launch = !launching && machine.is_some_and(|m| m.connected && m.can_launch);
    let can_resume = machine.is_some_and(|m| m.connected && m.can_resume);
    let marks = live.machines.shows_agents();
    div()
        .flex_none()
        .h(px(37.))
        .flex()
        .items_center()
        .border_b_1()
        .border_color(border())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .gap_1()
                .px_4()
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .child(
                            icon_button("tabs-history", "history", 36., 16.)
                                .when(!can_resume, |b| b.opacity(0.4))
                                .when(can_resume, |b| {
                                    b.on_click(cx.listener(|this, _, _, cx| this.toggle_popover(Popover::History, cx)))
                                }),
                        )
                        .when(popover == Some(Popover::History), |b| {
                            b.child(render_history(history, marks, layers.popovers, cx))
                        }),
                )
                .children(sessions)
                .child(
                    icon_box("tabs-launch", 36.)
                        .child(if launching {
                            loader("tabs-launching", 16., MUTED_FG, 0.4, layers.root)
                        } else {
                            icon("plus", 16., rgb(MUTED_FG)).into_any_element()
                        })
                        .when(!can_launch, |b| b.opacity(0.4))
                        .when(can_launch, |b| {
                            b.on_click(cx.listener(|this, _, _, cx| this.launch_in_worktree(cx)))
                        }),
                ),
        )
}

fn render_tab(
    machine: &MachineInfo,
    session: &SessionInfo,
    active: bool,
    live: &Live,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let (open_m, open_s) = (machine.id.clone(), session.session_id.clone());
    let (menu_m, menu_s) = (open_m.clone(), open_s.clone());
    let (close_m, close_s) = (machine.id.clone(), session.session_id.clone());
    let closing = live.removing.is_some();
    // Removed at once, it spins until it is gone, as bright as it was.
    let removing = live
        .removing
        .as_ref()
        .is_some_and(|(_, m, s)| *m == machine.id && *s == session.session_id);
    let can_close = session.managed && machine.connected && !closing;
    let close_opacity = if can_close || removing { 0.6 } else { 0.25 };
    let id = &session.session_id;
    div()
        .id(SharedString::from(format!("tab-{}", session.session_id)))
        .relative()
        .flex_none()
        .h(px(36.))
        .max_w(px(224.))
        .flex()
        .items_center()
        .text_xs()
        .text_color(rgb(if active { FOREGROUND } else { MUTED_FG }))
        .when(!active, |b| b.hover(|b| b.text_color(rgb(FOREGROUND))))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                this.open_menu(
                    Menu::Session {
                        machine: menu_m.clone(),
                        session_id: menu_s.clone(),
                    },
                    event.position,
                    cx,
                );
            }),
        )
        .child(
            div()
                .id(SharedString::from(format!("tab-open-{}", session.session_id)))
                .h_full()
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .pl(px(10.))
                .pr_1()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !active {
                        this.open_session(&open_m, &open_s, cx);
                    }
                }))
                .child(state_dot(
                    SharedString::from(format!("tab-ping-{id}")),
                    session_dot(machine, session),
                    8.,
                    Ping::if_working(pings(machine, session)),
                    Some(over),
                ))
                .children(
                    live.machines
                        .shows_agents()
                        .then(|| agent_mark(session.agent()))
                        .flatten(),
                )
                .child(div().min_w_0().truncate().child(display_name(session)))
                // Work Claude started that runs on in the background: sky-400.
                .when(machine.connected && !session.background.is_empty(), |b| {
                    b.child(loader(
                        SharedString::from(format!("tab-background-{id}")),
                        12.,
                        0x38bdf8,
                        1.,
                        over,
                    ))
                }),
        )
        .child(
            div()
                .id(SharedString::from(format!("tab-close-{}", session.session_id)))
                .flex_none()
                .mr(px(6.))
                .size(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .opacity(close_opacity)
                .when(can_close, |b| {
                    b.cursor_pointer()
                        .hover(|b| b.opacity(1.).bg(rgba(0xffffff26)))
                        .on_click(cx.listener(move |this, _, _, cx| this.close_tab(&close_m, &close_s, cx)))
                })
                .child(if removing {
                    loader(
                        SharedString::from(format!("tab-removing-{id}")),
                        12.,
                        FOREGROUND,
                        close_opacity,
                        over,
                    )
                } else {
                    icon("x", 12., rgb(FOREGROUND)).into_any_element()
                }),
        )
        .when(active, |b| {
            b.child(
                div()
                    .absolute()
                    .left(px(6.))
                    .right(px(6.))
                    .bottom_0()
                    .h(px(2.))
                    .rounded_full()
                    .bg(rgb(FOREGROUND)),
            )
        })
        .into_any_element()
}

/// The worktree's past conversations, under the history button.
/// The mark of the agent that runs a session or kept a conversation: its name in its color.
pub(super) fn agent_mark(agent: &str) -> Option<gpui::Div> {
    let color = agent_color(agent)?;
    Some(
        div()
            .flex_none()
            .px_1()
            .rounded(px(RADIUS_SM))
            .bg(rgba((color << 8) | 0x26))
            .text_size(px(10.))
            .line_height(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(color))
            .child(agent_name(agent).to_owned()),
    )
}

/// The color of an agent's mark, as the Web's: none for an agent this app does not know.
fn agent_color(agent: &str) -> Option<u32> {
    match agent {
        CLAUDE => Some(0xd97757),
        CODEX => Some(0x7a9dff),
        ANTIGRAVITY => Some(0x9b7bf7),
        _ => None,
    }
}

fn render_history(history: &History, marks: bool, over: &Slots, cx: &Context<Root>) -> impl IntoElement + use<> {
    let resuming = history.resuming.as_ref().map(|(_, session_id)| session_id.as_str());
    let body = if history.reading.is_some() {
        div()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py(px(6.))
            .text_color(rgb(MUTED_FG))
            .child(loader("history-reading", 16., MUTED_FG, 1., over))
            .child("読み込んでいます…")
            .into_any_element()
    } else if let Some(list) = history.list.as_ref().filter(|l| !l.is_empty()) {
        div()
            .id("history-list")
            .max_h(px(384.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .children(list.iter().map(|c| {
                let id = c.session_id.clone();
                let now = now_ms();
                div()
                    .id(SharedString::from(format!("history-{}", c.session_id)))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py(px(6.))
                    .rounded(px(RADIUS_MD))
                    .when(resuming.is_none(), |b| {
                        b.cursor_pointer()
                            .hover(|b| b.bg(rgb(SURFACE_HOVER)))
                            .on_click(cx.listener(move |this, _, _, cx| this.resume_from_tabs(&id, cx)))
                    })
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
                                    .children(marks.then(|| agent_mark(agent_of(c.agent.as_deref()))).flatten())
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .child(c.title.clone().unwrap_or_else(|| "（題のない会話）".into())),
                                    ),
                            )
                            .child(div().truncate().text_xs().text_color(rgb(MUTED_FG)).child(format!(
                                "{} · {}",
                                relative_time(c.last_activity_at, now),
                                c.cwd
                            ))),
                    )
                    .when(resuming == Some(c.session_id.as_str()), |b| {
                        b.child(loader(
                            SharedString::from(format!("history-resuming-{}", c.session_id)),
                            16.,
                            MUTED_FG,
                            1.,
                            over,
                        ))
                    })
            }))
            .into_any_element()
    } else if history.list.is_some() {
        div()
            .px_2()
            .py(px(6.))
            .text_color(rgb(MUTED_FG))
            .child("開いていない過去の会話はありません。")
            .into_any_element()
    } else {
        div().into_any_element()
    };
    deferred(
        div()
            .id("history-popover")
            .absolute()
            .top(px(38.))
            .left_0()
            .w(px(384.))
            .flex()
            .flex_col()
            .p(px(6.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(rgb(SURFACE))
            .shadow_lg()
            .text_sm()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.dismiss_popover(cx)))
            .child(
                div()
                    .px_2()
                    .pt_1()
                    .pb(px(6.))
                    .text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child("過去の会話"),
            )
            .child(body)
            .when_some(history.error.clone(), |b, error| {
                b.child(
                    div()
                        .px_2()
                        .pt(px(6.))
                        .text_xs()
                        .text_color(rgb(DESTRUCTIVE))
                        .child(error),
                )
            }),
    )
    .with_priority(1)
}

pub fn render_header(
    live: &Live,
    detail: &Detail,
    rename: Entity<TextInput>,
    over: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let open = live.open_session();
    let name = open.map_or_else(|| detail.transcript.session_id.clone(), |(_, s)| display_name(s));
    let machine_name = open.map_or_else(|| detail.transcript.machine.clone(), |(m, _)| m.name.clone());
    let place = match open {
        Some((_, s)) => format!("{machine_name} · {}", s.cwd),
        None => machine_name,
    };
    let mark = open
        .filter(|_| live.machines.shows_agents())
        .and_then(|(_, s)| agent_mark(s.agent()));
    let account = open
        .and_then(|(m, s)| m.session_account(s))
        .map(|a| account_name(a).to_owned());
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap_2()
        .px_6()
        .py_3()
        .border_b_1()
        .border_color(border())
        .child(
            div()
                .id("back-home")
                .flex()
                .items_center()
                .gap_1()
                .text_xs()
                .line_height(px(16.))
                .text_color(rgb(MUTED_FG))
                .cursor_pointer()
                .hover(|b| b.text_color(rgb(FOREGROUND)))
                .on_click(cx.listener(|this, _, _, cx| this.close_session(cx)))
                .child(icon("arrow-left", 14., rgb(MUTED_FG)))
                .child("ホーム"),
        )
        .child(
            div()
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
                        .child(
                            div()
                                .truncate()
                                .text_lg()
                                .line_height(px(28.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(name),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .text_xs()
                                .line_height(px(16.))
                                .text_color(rgb(MUTED_FG))
                                .children(mark)
                                .children(account.map(|name| {
                                    div()
                                        .flex_none()
                                        .max_w(px(240.))
                                        .truncate()
                                        .text_color(rgb(FOREGROUND))
                                        .child(name)
                                }))
                                .child(div().min_w_0().truncate().child(place)),
                        ),
                )
                .when_some(open, |b, (machine, session)| {
                    b.child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap_1()
                            .when(session.managed && !detail.editing_name && !detail.confirm_remove, |b| {
                                b.child(render_actions(machine, session, detail, cx))
                            })
                            .when(super::terminal::added(TERMINAL_TEST, &live.machines.plugins), |b| {
                                b.child(icon_button("header-terminal-test", "terminal", 28., 14.).on_click(
                                    cx.listener(|root, _, window, cx| root.open_terminal(TERMINAL_TEST, window, cx)),
                                ))
                            })
                            .child(status_badge(machine, session, over)),
                    )
                }),
        )
        .when_some(open, |b, (_, session)| b.child(render_meta(session, cx)))
        .when(open.is_some_and(|(_, s)| s.managed), |b| {
            b.when(detail.editing_name, |b| b.child(render_rename(detail, rename, cx)))
                .when(detail.confirm_remove, |b| b.child(render_remove(detail, cx)))
        })
}

/// The state of the session: working and idle by their dot alone, waiting and the rest with their words. Its dot
/// pings while it works, waits or comes back (gasho-web's `StatusBadge`).
fn status_badge(machine: &MachineInfo, session: &SessionInfo, over: &Slots) -> AnyElement {
    if !machine.connected {
        return div()
            .flex_none()
            .whitespace_nowrap()
            .text_xs()
            .text_color(rgb(MUTED_FG))
            .child("オフライン")
            .into_any_element();
    }
    let pill = |label: &'static str, color: u32, ping: Ping| {
        div()
            .flex_none()
            .whitespace_nowrap()
            .h(px(24.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .rounded_full()
            .bg(soft(color))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(color))
            .child(state_dot("header-ping", color, 6., ping, Some(over)))
            .child(label)
            .into_any_element()
    };
    if session.hibernation.as_deref() == Some("resuming") {
        return pill("再開中", MUTED_FG, Ping::Pinging);
    }
    match shown_status(session) {
        SessionStatus::Waiting => pill("確認待ち", AMBER, Ping::Pinging),
        SessionStatus::Unknown => pill("不明", MUTED_FG, Ping::Still),
        status => {
            let busy = status == SessionStatus::Busy;
            div()
                .h(px(24.))
                .flex()
                .items_center()
                .child(state_dot(
                    "header-ping",
                    if busy { AMBER } else { EMERALD },
                    8.,
                    Ping::if_working(busy),
                    Some(over),
                ))
                .into_any_element()
        }
    }
}

/// Renaming, forking and removing a session started from Gasho.
fn render_actions(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let online = machine.connected;
    let can_fork = machine.can_do(session.agent(), "fork");
    let forking = detail.forking.is_some();
    div()
        .flex()
        .items_center()
        .child(
            icon_button("header-rename", "pencil", 28., 14.)
                .on_click(cx.listener(|this, _, window, cx| this.start_rename(window, cx))),
        )
        .children(can_fork.then(|| {
            icon_button("header-fork", "git-fork", 28., 14.)
                .when(!online || forking, |b| b.opacity(0.4))
                .when(online && !forking, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.fork(cx)))
                })
        }))
        .child(
            icon_button("header-remove", "trash-2", 28., 14.)
                .on_click(cx.listener(|this, _, _, cx| this.ask_remove(cx))),
        )
}

/// What the session is in: why it waits, its repository, branch and pull requests, when it was last used, its cost.
fn render_meta(session: &SessionInfo, cx: &Context<Root>) -> impl IntoElement + use<> {
    let item = || div().flex().items_center().gap_1().flex_none();
    let (github, branch) = match session.repos.as_slice() {
        [] => (
            session.github.clone(),
            session
                .worktree
                .as_ref()
                .and_then(|worktree| worktree.branch.clone())
                .or_else(|| session.git_branch.clone())
                .or_else(|| session.worktree.as_ref().map(|_| "HEAD".into())),
        ),
        [repo] => (
            repo.github.clone(),
            Some(repo.branch.clone().unwrap_or_else(|| repo.path.clone())),
        ),
        _ => (None, Some("ブランチ…".into())),
    };
    let branch_url = match (&github, &branch) {
        (Some(g), Some(b)) if !g.url.is_empty() && b != "HEAD" => Some(hub::branch_url(&g.url, b)),
        _ => None,
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .text_xs()
        .line_height(px(16.))
        .text_color(rgb(MUTED_FG))
        .when(session.status == SessionStatus::Waiting, |b| {
            b.child(
                div()
                    .text_color(rgb(0xfbbf24))
                    .child(session.waiting_for.clone().unwrap_or_else(|| "確認待ち".into())),
            )
        })
        .when_some(github.clone(), |b, g| {
            let url = g.url.clone();
            b.child(
                item()
                    .id("meta-repo")
                    .when(!url.is_empty(), |b| {
                        b.cursor_pointer()
                            .hover(|b| b.text_color(rgb(FOREGROUND)))
                            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                    })
                    .child(format!("{}/{}", g.owner, g.name)),
            )
        })
        .when_some(branch, |b, branch| {
            b.child(
                item()
                    .child(
                        item()
                            .id("meta-branch-graph")
                            .cursor_pointer()
                            .hover(|b| b.text_color(rgb(FOREGROUND)))
                            .child(icon("git-branch", 14., rgb(MUTED_FG)))
                            .child(branch)
                            .on_click(cx.listener(|this, _, _, cx| this.open_graph(None, cx))),
                    )
                    .when_some(branch_url, |b, url| {
                        b.child(
                            div()
                                .id("meta-branch-link")
                                .size(px(20.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .cursor_pointer()
                                .hover(|b| b.bg(rgb(SURFACE_RAISED)))
                                .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                                .child(icon("external-link", 12., rgb(MUTED_FG))),
                        )
                    }),
            )
        })
        .child(
            item()
                .id("meta-files")
                .cursor_pointer()
                .hover(|b| b.text_color(rgb(FOREGROUND)))
                .on_click(cx.listener(|this, _, _, cx| this.open_folder(String::new(), cx)))
                .child(icon("folder-open", 14., rgb(MUTED_FG)))
                .child("ファイル"),
        )
        .children(session.pr_links.iter().enumerate().map(|(i, pr)| {
            let url = pr.url.clone();
            item()
                .id(("meta-pr", i))
                .when(!url.is_empty(), |b| {
                    b.cursor_pointer()
                        .hover(|b| b.text_color(rgb(FOREGROUND)))
                        .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                })
                .child(icon("git-pull-request", 14., rgb(MUTED_FG)))
                .child(format!("#{}", pr.number))
        }))
        .when_some(session.last_activity_at, |b, at| {
            b.child(item().child(format!("最終更新 {}", relative_time(at, now_ms()))))
        })
        .when_some(session.cost_usd, |b, cost| {
            b.child(item().child(format!("費用 ${cost:.2}")))
        })
}

fn render_rename(detail: &Detail, field: Entity<TextInput>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let saving = detail.renaming.is_some();
    let ready = !saving && !field.read(cx).is_composing() && !field.read(cx).text().trim().is_empty();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(div().flex_1().min_w_0().child(field))
        .child(
            button("rename-save", if saving { "保存中…" } else { "保存" }, ready).when(ready, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.save_rename(cx)))
            }),
        )
        .child(
            quiet_button("rename-cancel", "キャンセル", true)
                .on_click(cx.listener(|this, _, _, cx| this.cancel_rename(cx))),
        )
}

fn render_remove(detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    let removing = detail.removing.is_some();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(rgb(DESTRUCTIVE))
                .child("このセッションを終了して一覧から削除します。よろしいですか？"),
        )
        .child(
            button(
                "remove-confirm",
                if removing { "削除中…" } else { "本当に削除" },
                !removing,
            )
            .bg(rgb(DESTRUCTIVE))
            .when(!removing, |b| b.on_click(cx.listener(|this, _, _, cx| this.remove(cx)))),
        )
        .child(
            quiet_button("remove-cancel", "キャンセル", !removing).when(!removing, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.cancel_remove(cx)))
            }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_agent_has_a_mark_of_its_own_color() {
        let colors = [CLAUDE, CODEX, ANTIGRAVITY].map(|agent| agent_color(agent).unwrap());
        assert_ne!(colors[0], colors[1]);
        assert_ne!(colors[0], colors[2]);
        assert_ne!(colors[1], colors[2]);
        assert_eq!(agent_color("gemini"), None);
    }
}
