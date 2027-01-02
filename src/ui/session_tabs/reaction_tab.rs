// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The one tab of the sessions a Reaction started in the open worktree ([`SessionInfo::reaction_id`],
//! 4rtofl/Gasho.Epic#2135): after "+", however many they are, pinned or not. It opens the one opened last, else the one
//! started last. While one of them is open, a row under the tabs picks which, with the menu of the one shown on a
//! right-click.

use std::rc::Rc;

use gasho_gpui::automation::month_day_time;
use gasho_gpui::i18n;
use gasho_gpui::local_time;
use gasho_gpui::session_ui_state::dot_status;
use gasho_gpui::state::{MachineInfo, SessionInfo, SessionStatus, display_name};
use gasho_gpui::worktree;
use gpui::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Stateful, Window, div,
    prelude::*, px,
};

use super::super::anim::{HoverColors, HoverColorsExt, Hovered, Slots};
use super::super::dialogs::Menu;
use super::super::icons::icon;
use super::super::select::{OnPick, Select, SelectOption};
use super::super::tab_stops::{KeyedExt, act};
use super::super::theme::{FOREGROUND, MUTED_FG, Ping, StatusDot, TwText, border, rgb, selected_fg, status_dot};
use super::super::{Live, Root, Route, Screen, tooltip, touch};
use super::{ROW, TabSort, Unread, mark_of, session_status_dot, tab_before, worktree_sessions};

/// How high the row that picks the run is, with its line.
const RUNS_ROW: f32 = 41.;

/// Whether a Reaction started `session`: it is in the Reaction tab, and has none of its own.
pub(super) fn is_run(session: &SessionInfo) -> bool {
    session.reaction_id.is_some()
}

/// The run of `runs`, in the order they started, the Reaction tab shows: the one open (`open`, or the orchestrator of
/// the subtask open), else the one opened last (`last`), else the one started last.
pub(super) fn run_shown<'a>(
    runs: &[&'a SessionInfo],
    open: Option<&str>,
    last: Option<&str>,
) -> Option<&'a SessionInfo> {
    // Under the id it had before /clear too.
    let of = |id: &str| {
        let had = |s: &&SessionInfo| s.session_id == id || s.previous_session_ids.iter().any(|previous| previous == id);
        runs.iter().copied().find(had)
    };
    (open.and_then(of))
        .or_else(|| last.and_then(of))
        .or_else(|| runs.last().copied())
}

/// The dot of the Reaction tab: the most pressing state of `runs`, an error first, then what was not read.
pub(super) fn dot(machine: &MachineInfo, runs: &[&SessionInfo], unread: &Unread) -> Option<StatusDot> {
    let pressing = |s: &SessionInfo| match session_status_dot(machine, s, unread) {
        StatusDot::Failed => 5,
        StatusDot::Bell => 4,
        StatusDot::Dot { .. } => match dot_status(machine, s) {
            SessionStatus::Waiting => 3,
            SessionStatus::Busy => 2,
            SessionStatus::Idle => 1,
            SessionStatus::Unknown => 0,
        },
    };
    let run = runs.iter().max_by_key(|s| pressing(s))?;
    Some(session_status_dot(machine, run, unread))
}

/// What a run is picked by: its name, which the runs of one Reaction may have in common, and when it started, `offset`
/// seconds east of UTC.
pub(super) fn run_name(session: &SessionInfo, offset: i64) -> String {
    let started = session.started_at.map(|at| month_day_time(at, offset));
    i18n::in_a_row(std::iter::once(display_name(session)).chain(started))
}

/// The run open, with its machine, while the tabs show.
fn run_open(live: &Live) -> Option<(&MachineInfo, &SessionInfo)> {
    let shows = matches!(live.route, Route::Session { .. }) && !super::super::trial::hides_session_tabs(live);
    live.open_session().filter(|(_, session)| shows && is_run(session))
}

/// How high the tabs are over a session's screen, with the row that picks the run while one is open.
pub(in crate::ui) fn height(live: &Live) -> f32 {
    ROW + if run_open(live).is_some() { RUNS_ROW } else { 0. }
}

/// The tab, which opens `run`: `active` while one of the runs is open.
#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    machine: &MachineInfo,
    runs: &[&SessionInfo],
    run: &SessionInfo,
    active: bool,
    unread: &Unread,
    sort: &TabSort,
    over: &Slots,
    cx: &Context<Root>,
) -> Hovered<Stateful<Div>> {
    let to = (machine.id.clone(), run.session_id.clone());
    let by_key = to.clone();
    let color = if active { selected_fg(FOREGROUND()) } else { MUTED_FG() };
    div()
        .id("tab-reaction")
        .debug_selector(|| "tab-reaction".into())
        .relative()
        .flex_none()
        .h(px(36.))
        .flex()
        .items_center()
        .tw_text_xs()
        .text_color(rgb(color))
        .hover_colors(HoverColors::default().text(color, if active { color } else { FOREGROUND() }))
        .child(
            div()
                .id("tab-open-reaction")
                .h_full()
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .cursor_pointer()
                .tooltip(tooltip::text(display_name(run)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !active {
                        this.open_session(&to.0, &to.1, cx);
                    }
                }))
                .children(dot(machine, runs, unread).map(|dot| status_dot("tab-ping-reaction", dot, 10., Some(over))))
                .child(icon("smile", 14., color))
                .child(
                    div()
                        .debug_selector(|| "tab-label-reaction".into())
                        .child(i18n::text("tabs-reaction")),
                )
                .keyed(
                    &sort.stop("tab-open-reaction", cx),
                    act(cx, move |this, _, cx| {
                        if !active {
                            this.open_session(&by_key.0, &by_key.1, cx);
                        }
                    }),
                )
                .button_outline(),
        )
        .when(active, |b| {
            b.child(
                div()
                    .debug_selector(|| "tab-active-reaction".into())
                    .absolute()
                    .left(px(6.))
                    .right(px(6.))
                    .bottom_0()
                    .h(px(2.))
                    .rounded_full()
                    .bg(color),
            )
        })
}

/// The row under the tabs while a run is open, which picks the one shown, the latest first.
pub(super) fn render_runs(live: &Live, sort: &TabSort, narrow: bool, cx: &Context<Root>) -> Option<AnyElement> {
    let (machine, open) = run_open(live)?;
    let (_, sessions) = worktree_sessions(machine, open);
    let runs: Vec<&SessionInfo> = sessions.into_iter().rev().filter(|s| is_run(s)).collect();
    let selected = runs.iter().position(|s| s.session_id == open.session_id);
    let unread = Unread::of(&live.machines);
    let options = runs.iter().map(|s| {
        let offset = local_time::offset_seconds((s.started_at.unwrap_or(0.) / 1000.) as i64);
        // Its state and agent, by which to tell the run that waits; the tab's dot alone pings.
        let dot = match session_status_dot(machine, s, &unread) {
            StatusDot::Dot { color, .. } => StatusDot::Dot {
                color,
                ping: Ping::Still,
            },
            told => told,
        };
        let (id, agent) = (s.session_id.clone(), s.agent().to_owned());
        SelectOption::new(run_name(s, offset)).marked(move || {
            let selector = format!("reaction-run-dot-{id}");
            div()
                .debug_selector(|| selector.clone())
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .child(status_dot(SharedString::from(selector), dot, 10., None))
                .children(mark_of(&agent, 14.))
                .into_any_element()
        })
    });
    let ids: Vec<String> = runs.iter().map(|s| s.session_id.clone()).collect();
    let machine = machine.id.clone();
    let menu = {
        let (machine, session_id) = (machine.clone(), open.session_id.clone());
        move || Menu::Session {
            machine: machine.clone(),
            session_id: session_id.clone(),
        }
    };
    let held = menu.clone();
    let picked = cx.listener(move |this, &i: &usize, _, cx| {
        if let Some(id) = ids.get(i) {
            this.open_session(&machine, id, cx);
        }
    });
    let pick = Rc::new(move |i, window: &mut Window, cx: &mut App| picked(&i, window, cx)) as OnPick;
    let field = div()
        .id("reaction-run-menu")
        .w_full()
        .max_w(px(384.))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| this.open_menu(menu(), event.position, cx)),
        )
        .child(
            Select::new(
                "reaction-run",
                sort.stops.get("reaction-run", cx),
                options.collect(),
                selected,
                Some(pick),
            )
            .small(),
        );
    let field = touch::held(
        field,
        cx.listener(move |this, at: &Point<Pixels>, _, cx| this.open_menu(held(), *at, cx)),
    );
    let row = div()
        .debug_selector(|| "reaction-runs".into())
        .flex_none()
        .h(px(RUNS_ROW))
        .flex()
        .items_center()
        .px(px(if narrow { 8. } else { 16. }))
        .border_b_1()
        .border_color(border())
        .child(field);
    Some(row.into_any_element())
}

/// The run the Reaction tab of the worktree `key`, whose sessions are `sessions`, shows while `open` is open.
pub(super) fn run_of_tab<'a>(
    machine: &MachineInfo,
    sessions: &[&'a SessionInfo],
    open: Option<&SessionInfo>,
    sort: &TabSort,
    key: &str,
) -> Option<&'a SessionInfo> {
    let runs: Vec<&SessionInfo> = sessions.iter().copied().filter(|s| is_run(s)).collect();
    let open = open.map(|open| tab_before(machine, open).unwrap_or(open).session_id.as_str());
    run_shown(&runs, open, sort.runs_opened.get(key).map(String::as_str))
}

impl Root {
    /// Keeps the session `id` of `machine` as the one the Reaction tab of its worktree opens, where a Reaction started it.
    pub(in crate::ui) fn remember_run(&self, machine: &str, id: &str, cx: &mut App) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some((_, session)) = live.machines.session(machine, id).filter(|(_, s)| is_run(s)) else {
            return;
        };
        let path = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
        let key = worktree::key(machine, path);
        self.update_tabs(cx, |tabs| tabs.runs_opened.insert(key, id.to_owned()));
    }
}
