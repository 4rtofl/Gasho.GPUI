// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Chat page, as gasho-web's Just Chat draws it (Gasho.Plugins' `just-chat/src/web`, 4b57207): the chats of every
//! working server on the left, by the day they were last used (`page.tsx`), and on the right the one open
//! (`chat-view.tsx`) or the first screen of a new one (`new-chat.tsx`). While the window is narrower than `md`
//! (768px), the list and the right take the whole width in turn, and an arrow at the right's top left goes back to the
//! list.

use crate::ui::touch::ScrollsDown as _;
use gasho_gpui::local_time;
use gasho_gpui::state::agent_name;
use gpui::Div;

use super::*;
use crate::ui::focus_ring::{FocusRingExt, Ringed};
use crate::ui::sidebar;
use crate::ui::tab_stops::{CHAT_ACTIONS, KeyedExt, LINK_KEYS, Stop, act};
use crate::ui::window_controls;

/// The day a chat was last used, as the list groups them (gasho-web's Just Chat's `Day`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Day {
    Today,
    Yesterday,
    Earlier,
}

impl Day {
    fn name(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Today => "chat-today",
            Self::Yesterday => "chat-yesterday",
            Self::Earlier => "chat-earlier",
        })
    }
}

/// The day of `at` seen from `now` (milliseconds since the epoch), where the time zone is `offset` seconds east of UTC
/// (gasho-web's Just Chat's `dayOf`, in the browser's time zone). Yesterday is the day before today's midnight: on the
/// day summer time begins or ends, an hour off from where the browser puts it.
pub(super) fn day_of(at: f64, now: f64, offset: i64) -> Day {
    const DAY: f64 = 86_400_000.;
    let shift = offset as f64 * 1000.;
    let today = ((now + shift) / DAY).floor() * DAY - shift;
    if at >= today {
        Day::Today
    } else if at >= today - DAY {
        Day::Yesterday
    } else {
        Day::Earlier
    }
}

/// `chats` (in the order given) by the day they were last used, today first, without the days that have none
/// (gasho-web's Just Chat's `byDay`).
pub(super) fn by_day<T>(chats: Vec<(f64, T)>, now: f64, offset: i64) -> Vec<(Day, Vec<T>)> {
    let mut days: Vec<(Day, Vec<T>)> = [Day::Today, Day::Yesterday, Day::Earlier]
        .map(|day| (day, Vec::new()))
        .into();
    for (at, chat) in chats {
        let day = day_of(at, now, offset);
        if let Some((_, group)) = days.iter_mut().find(|(d, _)| *d == day) {
            group.push(chat);
        }
    }
    days.retain(|(_, group)| !group.is_empty());
    days
}

pub(super) fn render(
    root: &Root,
    live: &Live,
    view: &JustChatView,
    window_width: f32,
    cx: &Context<Root>,
) -> AnyElement {
    let state = &view.page;
    let enabled = JUST_CHAT.installed(&live.machines.plugins).is_some();
    let online = state.snapshot && matches!(live.link, Link::Online);
    let narrow = sidebar::is_narrow(window_width);
    let wide = window_width >= reply_card::WIDE;
    let starts_chats = || live.machines.list.iter().filter(|m| can_start(m));
    // Every working server's list has come, or it has none to come: it is offline, or Just Chat's daemon part does
    // not run there.
    let all_read = starts_chats()
        .all(|m| source_problem(live, m).is_some() || state.lists.contains_key(&m.id) && !state.listing(&m.id));
    let open = match &state.page {
        Page::Chat(key) => state.chat(key).map(|chat| (key, chat)),
        _ => None,
    };
    let main = if !enabled && state.snapshot {
        notice("chat-unavailable")
    } else {
        match (&state.page, open) {
            // The chat open and the list go on showing while the connection is lost.
            (_, Some((key, chat))) => chat_view(root, live, view, key, chat, online, narrow, wide, cx),
            _ if !online && live.list_unread => {
                let unread = div().debug_selector(|| "chat-list-unread".into());
                notice_of(unread.child(i18n::text("app-list-unread"))).into_any_element()
            }
            _ if !online => notice("chat-connecting"),
            (Page::Chat(key), None) => {
                let waiting = machine(live, &key.machine)
                    .is_some_and(|m| can_start(m) && source_problem(live, m).is_none())
                    && !state.lists.contains_key(&key.machine);
                note(if waiting { "common-loading" } else { "chat-missing" })
            }
            (Page::New, _) => start_screen(live, state, online, narrow, cx),
            (Page::Latest | Page::List, _) if !all_read => note("common-loading"),
            (Page::Latest | Page::List, _) => start_screen(live, state, online, narrow, cx),
        }
    };
    // Narrow, the right is shown in the list's place while a chat is open or a new one is being started.
    let main_alone = open.is_some() || state.page == Page::New;
    let chats = if enabled { listed(live, state) } else { Vec::new() };
    window_controls::page()
        .flex()
        .size_full()
        .min_h_0()
        .when(!narrow || !main_alone, |b| {
            b.child(chat_list(live, state, &chats, all_read, narrow, cx))
        })
        .when(!narrow || main_alone, |b| {
            b.child(
                window_controls::vacant()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(main),
            )
        })
        .into_any_element()
}

/// The list on the left: 「新しいチャット」, then every working server's chats by the day they were last used.
fn chat_list(
    live: &Live,
    state: &ChatPage,
    chats: &[(&MachineInfo, &Chat, Option<&SessionInfo>)],
    all_read: bool,
    narrow: bool,
    cx: &Context<Root>,
) -> Div {
    let now = now_ms();
    let offset = local_time::offset_seconds((now / 1000.) as i64);
    let errors = live.machines.list.iter().filter_map(|m| {
        let error = state.lists.get(&m.id)?.as_ref().err()?;
        Some(
            div()
                .px_2()
                .py_1()
                .tw_text_xs()
                .text_color(DESTRUCTIVE())
                .child(i18n::text_with(
                    "chat-problem-of",
                    [("name", m.name.as_str().into()), ("problem", error.as_str().into())],
                )),
        )
    });
    let days = by_day(
        chats
            .iter()
            .map(|&(machine, chat, session)| (last_used(chat, session), (machine, chat, session)))
            .collect(),
        now,
        offset,
    );
    window_controls::vacant()
        .flex()
        .flex_col()
        .flex_none()
        .h_full()
        .bg(SURFACE())
        .border_r_1()
        .border_color(border())
        .when(narrow, |b| b.w_full())
        .when(!narrow, |b| b.w(px(288.)))
        .child(
            window_controls::vacant().p_2().child(
                div()
                    .id("chat-new")
                    .debug_selector(|| "chat-new".into())
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h_9()
                    .w_full()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(border())
                    .bg(BACKGROUND())
                    .tw_text_sm()
                    .text_color(FOREGROUND())
                    .hover_now(|b| b.bg(SURFACE_HOVER()))
                    .cursor_pointer()
                    .on_click(cx.listener(|root, _, _, cx| root.chat_page(Page::New, cx)))
                    .child(icon("square-pen", 16., FOREGROUND()))
                    .child(i18n::text("chat-new-chat"))
                    .keyed(
                        &state.stops.stop("chat-new", cx),
                        act(cx, |root, _, cx| root.chat_page(Page::New, cx)),
                    ),
            ),
        )
        .child(
            div()
                .id("chat-list")
                .flex()
                .flex_col()
                .min_h_0()
                .flex_1()
                .scroll_down()
                .track_scroll(&state.list_scroll)
                .px_2()
                .pb_2()
                .children(errors)
                .when(chats.is_empty(), |b| {
                    b.child(
                        div()
                            .debug_selector(move || if all_read { "chat-none" } else { "chat-reading" }.into())
                            .px_2()
                            .py_3()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text(if all_read { "chat-none" } else { "common-loading" })),
                    )
                })
                .children(days.into_iter().enumerate().map(|(i, (day, chats))| {
                    div()
                        .flex()
                        .flex_col()
                        .when(i > 0, |b| b.mt_2())
                        .child(
                            div()
                                .debug_selector(move || format!("chat-day-{}", day.name()))
                                .px_2()
                                .py_1()
                                .tw_text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(MUTED_FG())
                                .child(day.name()),
                        )
                        .child(
                            div().flex().flex_col().gap(px(2.)).children(
                                chats
                                    .into_iter()
                                    .map(|(machine, chat, session)| chat_row(state, machine, chat, session, cx)),
                            ),
                        )
                })),
        )
}

/// A chat in the list: its agent's mark and its name, lit while it is open.
fn chat_row(
    state: &ChatPage,
    machine: &MachineInfo,
    chat: &Chat,
    session: Option<&SessionInfo>,
    cx: &Context<Root>,
) -> impl IntoElement {
    let key = Key::new(&machine.id, &chat.id);
    let current = state.selected() == Some(&key);
    let id = format!("chat-row/{}/{}", key.machine, key.chat);
    let stop = state.stops.stop_in(id.clone(), &state.list_scroll, cx);
    let by_key = key.clone();
    let row = div()
        .id(SharedString::from(id.clone()))
        .debug_selector(move || id.clone())
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py(px(6.))
        .rounded(px(RADIUS_MD))
        .tw_text_sm()
        .when(current, |b| {
            b.bg(SURFACE_HOVER())
                .font_weight(FontWeight::MEDIUM)
                .text_color(FOREGROUND())
        })
        .when(!current, |b| b.text_color(MUTED_FG()))
        .hover_now(move |b| b.bg(SURFACE_HOVER()).text_color(FOREGROUND()))
        .cursor_pointer()
        .on_click(cx.listener(move |root, _, _, cx| root.chat_select(key.clone(), cx)))
        .child(agent_mark(chat.options.agent, 16., true))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(title(chat, session).into_owned()),
        );
    link(
        row,
        &stop,
        act(cx, move |root, _, cx| root.chat_select(by_key.clone(), cx)),
    )
}

/// `control`, a link (gasho-web's `<a>`), which the keys come to at `stop` too, doing `act`.
fn link<E: ParentElement + Styled + IntoElement + 'static>(
    control: E,
    stop: &Stop,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> Ringed<E> {
    control
        .child(stop.holder(LINK_KEYS, act))
        .focus_ring(Some(&stop.focus))
        .button_outline()
}

/// The agent's mark, in its color (gasho-web's Just Chat's `AgentMark`): named on hover unless beside its name.
fn agent_mark(agent: Agent, size: f32, named: bool) -> AnyElement {
    let mark = crate::ui::session_tabs::mark_of(agent.id(), size).expect("every agent of a chat has an icon");
    if named {
        mark.id(SharedString::from(format!("chat-mark-{}", agent.id())))
            .tooltip(crate::ui::tooltip::text(agent_name(agent.id())))
            .into_any_element()
    } else {
        mark.into_any_element()
    }
}

/// What gasho-web's Just Chat's `ChatPage` itself says on the right, at its top left (`p-6 text-sm`): the text `id`.
fn note(id: &str) -> AnyElement {
    window_controls::words()
        .debug_selector(|| "chat-note".into())
        .p_6()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(i18n::text(id))
        .into_any_element()
}

/// gasho-web's Just Chat's `Notice`: a note, the text `id`, in the middle of the right.
fn notice(id: &str) -> AnyElement {
    notice_of(i18n::text(id)).into_any_element()
}

fn notice_of(child: impl IntoElement) -> Div {
    window_controls::vacant()
        .mx_auto()
        .w_full()
        .max_w(px(512.))
        .p_6()
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(child)
}

/// The kinds of gasho-web's Just Chat's buttons (`ui.ts`).
#[derive(Clone, Copy)]
enum Kind {
    /// `BUTTON`: on the ground, in small text.
    Plain,
    /// `PRIMARY`.
    Primary,
    /// `DANGER`: in red, its border at 40%.
    Danger,
}

fn chat_button(
    id: &'static str,
    label: Cow<'static, str>,
    kind: Kind,
    enabled: bool,
    stops: &Stops,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> impl IntoElement {
    let press = Rc::new(press);
    let by_key = press.clone();
    let base = div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .rounded(px(RADIUS_MD))
        .whitespace_nowrap();
    let base = match kind {
        Kind::Plain | Kind::Danger => base.h_7().px_2().border_1().bg(BACKGROUND()).tw_text_xs(),
        Kind::Primary => base.h_8().px_3().bg(PRIMARY()).tw_text_sm(),
    };
    let base = match kind {
        Kind::Plain => base.border_color(border()).text_color(FOREGROUND()),
        Kind::Primary => base.text_color(PRIMARY_FG()),
        Kind::Danger => base.border_color(alpha(RED_500, 0x66)).text_color(DESTRUCTIVE_ON_RED()),
    };
    base.when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| match (enabled, kind) {
            (false, _) => b,
            (true, Kind::Plain) => b.bg(SURFACE_HOVER()),
            (true, Kind::Primary) => b.opacity(0.9),
            (true, Kind::Danger) => b.bg(alpha(RED_500, 0x1a)),
        })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |root, _, _, cx| press(root, cx)))
        })
        .child(label)
        .keyed_if(
            &stops.stop(id, cx),
            enabled.then(|| act(cx, move |root, _, cx| by_key(root, cx))),
        )
        .button_outline()
}

/// gasho-web's Just Chat's `ICON_BUTTON`: an icon in a square of 28, named on hover, that brightens under the pointer.
fn icon_button(
    id: &'static str,
    name: &'static str,
    label: Cow<'static, str>,
    enabled: bool,
    stops: &Stops,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> impl IntoElement {
    let press = Rc::new(press);
    let by_key = press.clone();
    let icon = icon(name, 16., MUTED_FG());
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size_7()
        .rounded(px(RADIUS_MD))
        .tooltip(crate::ui::tooltip::text(label))
        .when(!enabled, |b| b.opacity(0.5))
        .hover_group(id)
        .hover_now(move |b| if enabled { b.bg(SURFACE_HOVER()) } else { b })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |root, _, _, cx| press(root, cx)))
        })
        .child(if enabled {
            icon.group_hover_now(id, |s| s.text_color(FOREGROUND()))
                .into_any_element()
        } else {
            icon.into_any_element()
        })
        .keyed_if(
            &stops.stop(id, cx),
            enabled.then(|| act(cx, move |root, _, cx| by_key(root, cx))),
        )
}

/// The arrow back to the list, on a narrow window (`md:hidden`).
fn back(id: &'static str, stops: &Stops, cx: &Context<Root>) -> impl IntoElement {
    let arrow = div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .cursor_pointer()
        .hover_group(id)
        .child(icon("arrow-left", 16., MUTED_FG()).group_hover_now(id, |s| s.text_color(FOREGROUND())))
        .on_click(cx.listener(|root, _, _, cx| root.chat_page(Page::List, cx)));
    link(
        arrow,
        &stops.stop(id, cx),
        act(cx, |root, _, cx| root.chat_page(Page::List, cx)),
    )
}

/// A chat open on the right (gasho-web's Just Chat's `ChatView`): its name (which can be changed), its working server
/// and agent, and its conversation with a chat box.
/// A chat, in a window narrower than a computer's screen (`narrow`), or at least 640px `wide` (Tailwind's `sm:`). While
/// not `online` it goes on showing, and nothing is asked of its working server.
#[allow(clippy::too_many_arguments)]
fn chat_view(
    root: &Root,
    live: &Live,
    view: &JustChatView,
    key: &Key,
    chat: &Chat,
    online: bool,
    narrow: bool,
    wide: bool,
    cx: &Context<Root>,
) -> AnyElement {
    let state = &view.page;
    let machine = machine(live, &key.machine);
    let connected = machine.is_some_and(|m| m.connected);
    let ready = online && machine.is_some_and(|m| source_problem(live, m).is_none());
    let busy = state.busy(key);
    let pending = |is: fn(&Operation) -> bool| (state.pending.values()).any(|o| o.chat() == Some(key) && is(o));
    let phase = state.phase(key);
    let said = state.chats.get(key);
    let session = chat_session(live, state, key, chat);
    let name = machine.map_or(key.machine.as_str(), |m| m.name.as_str());
    let repair = state.unattached.contains_key(key);
    let editing = state.editing;
    let confirming = state.confirm_remove;
    let stops = &state.stops;
    let actions = stops.stop(CHAT_ACTIONS, cx);
    let header = window_controls::vacant()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        // At the window's top right, it ends where the window's buttons begin.
        .when(!narrow && window_controls::shown(), |b| {
            b.pr(px(window_controls::WIDTH + 12.))
        })
        .py_2()
        .border_b_1()
        .border_color(border())
        .when(narrow, |b| b.child(back("chat-back", stops, cx)))
        .child(
            window_controls::vacant()
                .flex_1()
                .min_w_0()
                .child(if editing {
                    let saving = pending(|o| matches!(o, Operation::Rename(_)));
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().min_w_0().flex_1().child(view.name.clone()))
                        .child(chat_button(
                            "chat-save-name",
                            i18n::text(if saving { "chat-saving-name" } else { "common-save" }),
                            Kind::Plain,
                            ready && !busy,
                            stops,
                            cx,
                            |root, cx| root.chat_save_name(cx),
                        ))
                        .child(chat_button(
                            "chat-cancel-name",
                            i18n::text("common-stop-doing"),
                            Kind::Plain,
                            !busy,
                            stops,
                            cx,
                            |root, cx| {
                                root.chat_cancel_rename(cx);
                            },
                        ))
                        .into_any_element()
                } else {
                    window_controls::words()
                        .truncate()
                        .tw_text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title(chat, session).into_owned())
                        .into_any_element()
                })
                .child(
                    window_controls::words()
                        .flex()
                        .items_center()
                        .gap_1()
                        .min_w_0()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(agent_mark(chat.options.agent, 14., false))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .child(i18n::in_a_row([name, chat.options.agent.label()])),
                        ),
                ),
        )
        .when(!editing && !confirming, |b| {
            let enabled = ready && connected && !busy;
            b.child(
                actions
                    .around(div().id(CHAT_ACTIONS))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(2.))
                    .child(icon_button(
                        "chat-rename",
                        "pencil",
                        i18n::text("chat-rename-tip"),
                        enabled,
                        stops,
                        cx,
                        |root, cx| root.chat_rename(cx),
                    ))
                    .child(icon_button(
                        "chat-remove",
                        "trash-2",
                        i18n::text("common-delete"),
                        enabled,
                        stops,
                        cx,
                        |root, cx| root.chat_confirm_remove(true, cx),
                    )),
            )
        })
        .when(confirming, |b| {
            let removing = pending(|o| matches!(o, Operation::End(_) | Operation::Remove(_)));
            b.child(
                actions
                    .around(div().id(CHAT_ACTIONS))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text("chat-delete-ends")),
                    )
                    .child(chat_button(
                        "chat-remove-confirm",
                        i18n::text(if removing {
                            "common-deleting"
                        } else {
                            "common-delete-now"
                        }),
                        Kind::Danger,
                        ready && !busy,
                        stops,
                        cx,
                        |root, cx| root.chat_end(cx),
                    ))
                    .child(chat_button(
                        "chat-remove-cancel",
                        i18n::text("common-stop-doing"),
                        Kind::Plain,
                        !busy,
                        stops,
                        cx,
                        |root, cx| root.chat_confirm_remove(false, cx),
                    )),
            )
        });
    let bar = |text: String, color: gpui::Rgba| {
        div()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .py(px(6.))
            .border_b_1()
            .border_color(border())
            .tw_text_xs()
            .child(div().flex_1().min_w_0().text_color(rgb(color)).child(text))
    };
    let body = if !connected {
        notice_of(i18n::text_with("chat-offline", [("server", name.into())])).into_any_element()
    } else if let Some(detail) = live
        .detail
        .as_ref()
        .filter(|d| session.is_some_and(|s| d.transcript.is_for(&key.machine, &s.session_id)))
    {
        conversation(root, live, detail, wide, cx)
    } else if chat.session_id.is_none() && !repair {
        let error = match phase {
            Phase::StartFailed(error) => Some(error.as_str()),
            _ => state.start_errors.get(key).map(String::as_str),
        };
        let starting = *phase == Phase::Starting;
        notice_of(
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(i18n::text("chat-not-started"))
                .when_some(error, |b, error| {
                    b.child(div().mt_1().text_color(DESTRUCTIVE()).child(error.to_owned()))
                })
                .child(div().mt_3().child(chat_button(
                    "chat-launch",
                    i18n::text(if starting { "chat-starting" } else { "chat-start" }),
                    Kind::Primary,
                    ready && !busy,
                    stops,
                    cx,
                    |root, cx| root.chat_retry_launch(cx),
                ))),
        )
        .into_any_element()
    } else if let Phase::OpenFailed(error) = phase {
        notice_of(
            div()
                .flex()
                .flex_col()
                .child(i18n::text("chat-not-reopened"))
                .child(
                    div()
                        .mt_1()
                        .text_color(DESTRUCTIVE())
                        .child((error.clone()).unwrap_or_else(|| i18n::text("chat-session-missing").into())),
                )
                .child(
                    div()
                        .mt_3()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(chat_button(
                            "chat-reopen",
                            i18n::text("chat-open-again"),
                            Kind::Primary,
                            ready && !busy,
                            stops,
                            cx,
                            |root, cx| root.chat_retry_open(cx),
                        ))
                        .child(chat_button(
                            "chat-start-new",
                            i18n::text("chat-start-another"),
                            Kind::Plain,
                            true,
                            stops,
                            cx,
                            |root, cx| root.chat_page(Page::New, cx),
                        )),
                ),
        )
        .into_any_element()
    } else {
        let fresh = state
            .unattached
            .get(key)
            .or(chat.session_id.as_ref())
            .is_some_and(|id| state.fresh.contains_key(&(key.machine.clone(), id.clone())));
        notice(if fresh && *phase != Phase::Opening {
            "chat-waiting-session"
        } else {
            "chat-reopening"
        })
    };
    window_controls::vacant()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .child(header)
        .when_some(said.and_then(|s| s.error.clone()), |b, error| {
            b.child(bar(error, DESTRUCTIVE()).when(repair, |b| {
                b.child(chat_button(
                    "chat-attach",
                    i18n::text("chat-keep-session"),
                    Kind::Plain,
                    ready && !busy,
                    stops,
                    cx,
                    |root, cx| root.chat_retry_attach(cx),
                ))
            }))
        })
        .when_some(said.and_then(|s| s.warning.clone()), |b, warning| {
            b.child(bar(warning, MUTED_FG()))
        })
        .child(div().flex().flex_col().flex_1().min_h_0().child(body))
        .into_any_element()
}

/// The conversation of a chat's session with its chat box, as the session screen draws them.
fn conversation(root: &Root, live: &Live, detail: &Detail, wide: bool, cx: &Context<Root>) -> AnyElement {
    let detail_key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
    let view = detail::View {
        header_open: false,
        controls_room: false,
        under_tabs: None,
        narrow: root.sidebar.narrow,
        popover: root.popover,
        slash: root.slash_matches(cx),
        emoji: root
            .emoji_matches()
            .zip(root.emoji_typed.as_ref().map(|t| t.name.len()))
            .filter(|_| !detail.left_box),
        pending: root.pending_inputs.get(&detail_key).map_or(&[][..], Vec::as_slice),
        unsent: None,
        outside_banner: None,
        page_query: None,
        layers: root.parts.screen_layers(),
        tabs: &root.tab_sort,
        wide,
        tall: px(root.sidebar.window_height),
        toolbar: &root.toolbar_focus,
        list_active: root.list_keys.active,
        list_scroll: &root.list_keys.scroll,
        plus: Vec::new(),
        // The screen keeps the keys in the box: it is left only as the conversation is clicked.
        focus_within: !detail.left_box,
        panel: &root.panel,
        #[cfg(feature = "canary")]
        island: None,
    };
    let transcript = detail::TranscriptView {
        popover: root.popover,
        chat_text_size: root.chat_text_size,
        pending: view.pending,
        working: None,
        page_query: None,
        narrow: false,
        window_height: px(root.sidebar.window_height),
        layer: None,
        cards: None,
        wide,
        ends: Default::default(),
        covered: 0.,
    };
    let transcript = detail::render_transcript_area(live, detail, &transcript, &clock::Clock::new(now_ms()), cx);
    detail::render_conversation(live, detail, root.inputs[INPUT].clone(), &view, transcript, cx).into_any_element()
}

/// The first screen of a new chat, as gasho-web's Just Chat draws it (`NewChat`): the chat icon, 「Just Chat」, and a
/// button for each agent, which starts a chat of it at once on the working server of the settings. Below them, that
/// working server with a link to the settings, and why a button cannot be pressed.
fn start_screen(live: &Live, state: &ChatPage, online: bool, narrow: bool, cx: &Context<Root>) -> AnyElement {
    let machine = live_chat_machine(live);
    // Until the working server's chats are read (they are only where Just Chat's daemon part runs), whether a chat
    // starts there is not known: the buttons wait, without a reason.
    let loading = machine.is_some_and(|m| source_problem(live, m).is_none() && !state.lists.contains_key(&m.id));
    let known = machine.filter(|_| !loading);
    let problem = known.and_then(|m| machine_problem(live, m));
    let problems = Agent::ALL.map(|agent| {
        let problem = known
            .filter(|_| problem.is_none())
            .and_then(|m| agent_problem(m, agent));
        (agent, problem)
    });
    let starting = state.starting.as_ref().map(|s| s.agent);
    let body = match machine {
        None => vec![
            div()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("chat-no-server"))
                .into_any_element(),
        ],
        Some(machine) => {
            let buttons = div()
                .debug_selector(|| "chat-start-buttons".into())
                .flex()
                .flex_wrap()
                .justify_center()
                .gap_2()
                .children(problems.iter().map(|(agent, agent_problem)| {
                    let agent = *agent;
                    let enabled =
                        online && !loading && problem.is_none() && agent_problem.is_none() && starting.is_none();
                    start_button(agent, starting == Some(agent), enabled, &state.stops, cx)
                }));
            let place = div()
                .debug_selector(|| "chat-start-place".into())
                .flex()
                .flex_wrap()
                .justify_center()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(i18n::text_with(
                    "chat-runs-on",
                    [("server", machine.name.as_str().into())],
                ))
                .child(link(
                    div()
                        .id("chat-settings")
                        .cursor_pointer()
                        .underline()
                        .hover_now(|b| b.text_color(FOREGROUND()))
                        .on_click(cx.listener(|root, _, _, cx| root.chat_settings(cx)))
                        .child(i18n::text("chat-change-server")),
                    &state.stops.stop("chat-settings", cx),
                    act(cx, |root, _, cx| root.chat_settings(cx)),
                ));
            let reasons: Vec<String> = match &problem {
                // The band above the page says it.
                Some(_) if stopped(live).is_some() => Vec::new(),
                Some(problem) => vec![problem.clone()],
                None => problems
                    .iter()
                    .filter_map(|(agent, problem)| {
                        let problem = problem.clone()?;
                        Some(i18n::text_with(
                            "chat-problem-of",
                            [("name", agent.start_name().into()), ("problem", problem.into())],
                        ))
                    })
                    .collect(),
            };
            let mut body = vec![buttons.into_any_element(), place.into_any_element()];
            body.extend(loading.then(|| {
                div()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text("common-loading"))
                    .into_any_element()
            }));
            if !reasons.is_empty() {
                body.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .children(reasons)
                        .into_any_element(),
                );
            }
            body.extend(state.error.as_ref().map(|error| {
                div()
                    .tw_text_sm()
                    .text_color(DESTRUCTIVE())
                    .child(error.clone())
                    .into_any_element()
            }));
            body
        }
    };
    window_controls::vacant()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .when(narrow, |b| {
            b.child(div().m_3().self_start().child(back("chat-new-back", &state.stops, cx)))
        })
        .child(
            window_controls::vacant()
                .mx_auto()
                .flex()
                .flex_col()
                .flex_1()
                .w_full()
                .max_w(px(672.))
                .items_center()
                .justify_center()
                .gap_6()
                .p_6()
                .text_center()
                .child(
                    div()
                        .debug_selector(|| "chat-start-head".into())
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .debug_selector(|| "chat-start-icon".into())
                                .flex()
                                .items_center()
                                .justify_center()
                                .size_12()
                                .rounded(px(RADIUS_2XL))
                                .border_1()
                                .border_color(border())
                                .bg(SURFACE())
                                .child(icon("message-circle", 24., FOREGROUND())),
                        )
                        .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("Just Chat")),
                )
                .children(body),
        )
        .into_any_element()
}

/// The first screen's button that starts a chat of `agent` (gasho-web's Just Chat's `START`), saying so while it does.
fn start_button(
    agent: Agent,
    starting: bool,
    enabled: bool,
    stops: &Stops,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let id = SharedString::from(format!("chat-start-{}", agent.id()));
    div()
        .id(id.clone())
        .debug_selector(move || format!("chat-start-{}", agent.id()))
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h_10()
        .px_4()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .tw_text_sm()
        .text_color(FOREGROUND())
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| if enabled { b.bg(SURFACE_HOVER()) } else { b })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |root, _, _, cx| root.chat_start(agent, cx)))
        })
        .child(agent_mark(agent, 16., false))
        .child(if starting {
            i18n::text("chat-starting").into()
        } else {
            i18n::text_with("chat-start-with", [("agent", agent.start_name().into())])
        })
        .keyed_if(
            &stops.stop(id, cx),
            enabled.then(|| act(cx, move |root, _, cx| root.chat_start(agent, cx))),
        )
}
