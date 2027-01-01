// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The rows of the subtasks in their orchestrator's conversation: those at work, in the box of the work in the
//! background or over the message box, and all of them, in the line of where they were handed out.

use gasho_gpui::i18n;
use gasho_gpui::trial::orchestration::subtasks::{self, Doing, Outcome, Row, Task};
use gasho_gpui::usage::{elapsed_time, elapsed_time_changes, now_ms};
use gpui::{AnyElement, Context, Div, FontWeight, Hsla, SharedString, div, prelude::*, px, relative};

use super::super::super::accordion::smooth_accordion;
use super::super::super::agent_activity::asking_label;
use super::super::super::anim::{self, Slots};
use super::super::super::clock::Clock;
use super::super::super::detail::{chat_px, place};
use super::super::super::reply_card::{CardsOf, Drawn, Turn, list_heading, row_button};
use super::super::super::scrollbar::ScrollbarsExt as _;
use super::super::super::session_tabs::agent_mark_sized;
use super::super::super::tab_stops::{Stop, act};
use super::super::super::theme::*;
use super::super::super::touch::{ScrollsDown as _, prompt};
use super::super::super::{Live, Root, tooltip};
use super::used;

/// The subtasks the cards of a conversation tell of: none but in a session's own ([`delegated`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::ui) struct Delegated {
    /// The session the conversation is of.
    orchestrator: Option<String>,
    /// Those of its working server: what it handed out goes on under another once it was handed over.
    pub(super) rows: Vec<Row>,
}

impl Delegated {
    fn listed(&self) -> Vec<&Row> {
        (self.orchestrator.iter())
            .flat_map(|session| subtasks::at_work(&self.rows, session).chain(subtasks::failed(&self.rows, session)))
            .collect()
    }
}

/// The subtasks the cards of the open session tell of.
pub(in crate::ui) fn delegated(live: &Live) -> Delegated {
    let Some((machine, session)) = live.open_session() else {
        return Delegated::default();
    };
    Delegated {
        orchestrator: Some(session.session_id.clone()),
        rows: subtasks::rows(machine, &live.machines, &live.subtasks.stops),
    }
}

/// The count for the background toggle includes failures even after the last worker stops.
pub(in crate::ui) fn subtasks_at_work(live: &Live) -> usize {
    delegated(live).listed().len()
}

/// Fold the list when only failures remain so they stay reachable without filling the conversation.
pub(in crate::ui) fn subtask_list(key: &str, drawn: &Drawn<'_>, cx: &Context<Root>) -> Option<AnyElement> {
    let live = &drawn.cards.live;
    let rows = live.delegated.listed();
    if rows.is_empty() {
        return None;
    }
    let list = Rows {
        key,
        scale: drawn.scale,
        layer: drawn.layer,
        clock: drawn.clock,
        connected: live.connected,
        stop: &|id| drawn.detail.stops.stop(id, cx),
    };
    let body = div()
        .flex()
        .flex_col()
        .children(rows.iter().map(|row| list.row(row, cx)));
    if rows.iter().all(|row| row.failure.is_some()) {
        let fold = format!("failed-subtasks-{key}");
        let open = drawn.detail.toggled.contains(&fold);
        let stop = drawn.detail.stops.stop(fold.clone(), cx);
        let toggle = {
            let fold = fold.clone();
            act(cx, move |root, _, cx| root.toggle_fold(&fold, cx))
        };
        let accordion = smooth_accordion(
            SharedString::from(fold.clone()),
            div()
                .flex()
                .gap_2()
                .text_size(chat_px(13., drawn.scale))
                .child(i18n::text("conversation-subtasks"))
                .child(
                    div()
                        .text_color(DESTRUCTIVE_ON_RED())
                        .child(i18n::text("sidebar-state-failed")),
                ),
            open,
            true,
            move |_, window, cx| toggle(window, cx),
            body,
            cx,
        )
        .focus_handle(&stop.focus);
        return Some(
            stop.drawn(div().id(SharedString::from(format!("{fold}-line"))))
                .debug_selector(|| "failed-subtasks".into())
                .flex()
                .flex_col()
                .child(accordion)
                .into_any_element(),
        );
    }
    Some(
        div()
            .debug_selector(|| "subtasks".into())
            .flex()
            .flex_col()
            .child(list.heading(rows.len()))
            .child(body)
            .into_any_element(),
    )
}

/// The subtasks listed over the message box, where it `offers` the work in the background: those at work while the list
/// is open, and those that ask whether it is or not.
fn over_box(live: &Live, offers: bool) -> Vec<Row> {
    let Some(detail) = live.detail.as_ref().filter(|_| offers) else {
        return Vec::new();
    };
    (delegated(live).listed().into_iter())
        .filter(|row| detail.background_open || row.doing == Doing::Asking)
        .cloned()
        .collect()
}

/// Whether subtasks are listed over the message box, where it `offers` the work in the background.
pub(in crate::ui) fn subtasks_over_box(live: &Live, offers: bool) -> bool {
    !over_box(live, offers).is_empty()
}

/// The subtasks listed over the message box, in the panel of the work in the background.
pub(in crate::ui) fn render_subtasks_over_box(
    live: &Live,
    offers: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let rows = over_box(live, offers);
    let (Some(detail), Some((machine, _)), false) = (&live.detail, live.open_session(), rows.is_empty()) else {
        return None;
    };
    let scroll = &live.subtasks.over_box_scroll;
    let clock = Clock::new(now_ms());
    let list = Rows {
        key: "over-box",
        scale: 1.,
        layer: Some(layer),
        clock: &clock,
        connected: machine.connected,
        stop: &|id| detail.over.stop_in(id, scroll, cx),
    };
    let body = div()
        .debug_selector(|| "subtasks-over-box".into())
        .flex()
        .flex_col()
        .child(div().px(px(14.)).pt_1().child(list.heading(rows.len())))
        .child(
            div()
                .id("subtasks-over-box")
                .when_some(prompt::share(Some(176.)), |b, most| b.max_h(most))
                .scroll_down()
                .track_scroll(scroll)
                .px(px(14.))
                .pb(px(6.))
                .flex()
                .flex_col()
                .children(rows.iter().map(|row| list.row(row, cx)))
                .scrollbars()
                .handle(scroll),
        );
    live.subtasks.over_box_tick.at(clock.changes.get(), cx);
    Some(body.into_any_element())
}

/// How the rows of the subtasks at work are drawn where they are.
struct Rows<'a> {
    /// What tells the ids of these rows from those of others.
    key: &'a str,
    scale: f32,
    layer: Option<&'a Slots>,
    clock: &'a Clock,
    /// Their working server is connected: they can be stopped.
    connected: bool,
    /// Where the keys come to a control of theirs, by its id.
    stop: &'a dyn Fn(SharedString) -> Stop,
}

impl Rows<'_> {
    fn heading(&self, count: usize) -> Div {
        list_heading(
            format!("subtasks-ping-{}", self.key).into(),
            i18n::text("conversation-subtasks").into(),
            count,
            self.scale,
            self.layer,
        )
    }

    /// What tells of `part` of the row of `session`.
    fn id(&self, part: &str, session: &str) -> SharedString {
        format!("subtask-{part}-{}-{session}", self.key).into()
    }

    /// Its agent, its name and what it does now; then that it works or asks, since when, and its buttons, under those
    /// where there is no room beside them; and why it could not be stopped.
    fn row(&self, row: &Row, cx: &Context<Root>) -> Div {
        let session = row.session_id.as_str();
        let scale = self.scale;
        let name = div()
            .id(self.id("name", session))
            .debug_selector(selector("name", session))
            .min_w_0()
            .truncate()
            .when(row.tool.is_some(), |b| b.max_w(relative(0.6)))
            .text_size(chat_px(13., scale))
            .font_weight(FontWeight::MEDIUM)
            .text_color(FOREGROUND())
            .tooltip(tooltip::text(row.name.clone()))
            .child(row.name.clone());
        let what = div()
            .flex_1()
            // `min-w-[180px]`: narrower, what is beside it goes under it.
            .min_w(px(180.))
            .flex()
            .items_center()
            .gap_2()
            .children(
                agent_mark_sized(self.id("agent", session), &row.agent, AGENT)
                    .map(|mark| mark.debug_selector(selector("agent", session)).flex_none()),
            )
            .child(name)
            .children(row.tool.clone().map(|tool| {
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .tw_text_xs_by(scale)
                    .text_color(MUTED_ON_GRAY())
                    .child(tool)
            }));
        let state = if row.failure.is_some() {
            row_state(row, self.id("failure", session), |part| {
                format!("subtask-{part}-{session}")
            })
            .tw_text_xs_by(scale)
        } else if row.doing == Doing::Asking {
            div()
                .debug_selector(selector("asking", session))
                .tw_text_xs_by(scale)
                .child(asking_label())
        } else {
            let spinner = anim::spinner(self.id("spinner", session), "loader-circle", 16., rgb(SKY_400));
            div()
                .debug_selector(selector("working", session))
                .child(place(spinner.reduced_to(0.), self.layer))
        };
        let since = row.since.filter(|_| row.failure.is_none()).map(|since| {
            let now = self.clock.now;
            self.clock
                .changes_at(elapsed_time_changes(since, now).max(now + 10_000.));
            div()
                .debug_selector(selector("elapsed", session))
                .tw_text_xs_by(scale)
                .text_color(MUTED_ON_GRAY())
                .tabular_nums()
                .child(elapsed_time(since, now))
        });
        let open = open_button(
            self.id("open", session),
            selector("open", session),
            session,
            self.stop,
            cx,
        );
        let stop_button = row.at_work().then(|| {
            let stop_id = self.id("stop", session);
            let stop = {
                let session = session.to_owned();
                (self.connected && !row.stopping).then(|| act(cx, move |root, _, cx| root.stop_subtask(&session, cx)))
            };
            row_button(
                div()
                    .id(stop_id.clone())
                    .debug_selector(selector("stop", session))
                    .tooltip(tooltip::text(i18n::text("conversation-subtask-stop-tip"))),
                stop_label(row.stopping),
                stop_lit(),
                &(self.stop)(stop_id),
                stop,
            )
            .into_any_element()
        });
        div()
            .debug_selector({
                let selector = format!("subtask-{session}");
                move || selector
            })
            .flex()
            .flex_col()
            .py_1()
            .child(
                div()
                    .min_h(px(36.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .child(what)
                    .child(
                        div()
                            .flex_none()
                            .ml_auto()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(state.flex_none())
                            .children(since)
                            .child(open)
                            .children(stop_button),
                    ),
            )
            .children(row.error.clone().map(|error| {
                div()
                    .debug_selector(selector("error", session))
                    .tw_text_xs_by(scale)
                    .text_color(DESTRUCTIVE_ON_RED())
                    .child(error)
            }))
    }
}

/// How large the mark of a subtask's agent is.
pub(super) const AGENT: f32 = 16.;

/// What the tests find `part` of the row of `session` by.
fn selector(part: &str, session: &str) -> impl FnOnce() -> String + use<> {
    let selector = format!("subtask-{part}-{session}");
    move || selector
}

/// What the button that stops a subtask says.
pub(super) fn stop_label(stopping: bool) -> SharedString {
    i18n::text(if stopping {
        "conversation-subtask-stopping"
    } else {
        "conversation-subtask-stop"
    })
    .into()
}

/// The ground and the ink of the button that stops a subtask, under the pointer.
pub(super) fn stop_lit() -> (Hsla, Hsla) {
    (alpha(RED_500, 0x1a).into(), DESTRUCTIVE_ON_RED().into())
}

/// The button `id` that opens the conversation of `session` in the panel beside its orchestrator's.
fn open_button(
    id: SharedString,
    selector: impl FnOnce() -> String,
    session: &str,
    stop: &dyn Fn(SharedString) -> Stop,
    cx: &Context<Root>,
) -> AnyElement {
    let session = session.to_owned();
    row_button(
        div().id(id.clone()).debug_selector(selector),
        i18n::text("conversation-subtask-open").into(),
        (overlay(0x12).into(), FOREGROUND().into()),
        &stop(id),
        Some(act(cx, move |root, _, cx| root.open_subtask(&session, cx))),
    )
    .into_any_element()
}

/// Whether the reply of `turn` lists the sessions it handed work to ([`with_delegated`]).
pub(in crate::ui) fn lists_delegated(turn: &Turn<'_>, cards: &CardsOf) -> bool {
    cards.live.delegated.orchestrator.is_some() && !turn.delegated_answers().is_empty()
}

/// `body`, the rows of `turn` that are not steps, under the line of the subtasks handed out in it, if any were: folded,
/// it says how many; open, it lists them all, those over too. Not where they are listed under the turn's card.
pub(in crate::ui) fn with_delegated(
    turn: &Turn<'_>,
    mut body: Vec<AnyElement>,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    let delegated = &drawn.cards.live.delegated;
    if delegated.orchestrator.is_none() || used::listed_under(turn, drawn.cards) {
        return body;
    }
    let answers = turn.delegated_answers();
    if answers.is_empty() {
        return body;
    }
    let cache = &drawn.detail.transcript_cache;
    let mut tasks: Vec<Task> = Vec::new();
    for result in &answers {
        tasks.extend_from_slice(&cache.delegated_tasks(result));
    }
    if tasks.is_empty() {
        return body;
    }
    let scale = drawn.scale;
    let fold = format!("delegated-{}", turn.key);
    let open = drawn.detail.toggled.contains(&fold);
    let stop = drawn.detail.stops.stop(fold.clone(), cx);
    let toggle = {
        let fold = fold.clone();
        act(cx, move |root, _, cx| root.toggle_fold(&fold, cx))
    };
    let rows = (tasks.iter().enumerate()).map(|(n, task)| task_row(&turn.key, n, task, &delegated.rows, drawn, cx));
    let list = smooth_accordion(
        SharedString::from(fold.clone()),
        div()
            .w_full()
            .min_w_0()
            .truncate()
            .text_size(chat_px(13., scale))
            .font_weight(FontWeight::NORMAL)
            .text_color(MUTED_FG())
            .child(i18n::text_with(
                "conversation-subtasks-given",
                [("count", tasks.len().into())],
            )),
        open,
        true,
        move |_, window, cx| toggle(window, cx),
        // Room for the ring of a button at the end of a row, which the fold cuts off at its side.
        div().flex().flex_col().pr_1().children(rows),
        cx,
    )
    .focus_handle(&stop.focus);
    let line = stop
        .drawn(div().id(SharedString::from(format!("{fold}-line"))))
        .debug_selector(|| "delegated".into())
        .flex()
        .flex_col()
        .child(list);
    body.insert(0, line.into_any_element());
    body
}

pub(super) fn row_state(row: &Row, id: SharedString, selector: impl FnOnce(&str) -> String) -> Div {
    let Some(failure) = &row.failure else {
        return state(row.doing, selector);
    };
    let selector = selector("failed");
    div()
        .debug_selector(move || selector)
        .text_color(DESTRUCTIVE_ON_RED())
        .child(
            div()
                .id(id)
                .child(i18n::text("sidebar-state-failed"))
                .when_some(failure.reason.clone(), |label, reason| {
                    label.tooltip(tooltip::text(reason))
                }),
        )
}

/// How a subtask goes, in words, which the tests find by what `selector` makes of it.
pub(in crate::ui) fn state(doing: Doing, selector: impl FnOnce(&str) -> String) -> Div {
    let (part, said) = match doing {
        Doing::Asking => ("asking", None),
        Doing::Working => ("working", Some("conversation-subtask-working")),
        Doing::Stopped => ("stopped", Some("conversation-subtask-stopped")),
        Doing::Ended(Outcome::Done) => ("done", Some("conversation-subtask-done")),
        Doing::Ended(Outcome::Failed) => ("failed", Some("conversation-subtask-unfinished")),
    };
    let selector = selector(part);
    let state = div().debug_selector(move || selector);
    match said {
        Some(said) => state.text_color(MUTED_FG()).child(i18n::text(said)),
        None => state.child(asking_label()),
    }
}

/// The `n`th subtask handed out in the turn `key`: its agent, its name and how it goes, with the button that opens it;
/// its name alone once its session is gone, and why it could not be started.
fn task_row(key: &str, n: usize, task: &Task, rows: &[Row], drawn: &Drawn<'_>, cx: &Context<Root>) -> Div {
    let scale = drawn.scale;
    let selector = |part: &str| {
        let selector = format!("delegated-{part}-{n}");
        move || selector
    };
    let row = task.row(rows);
    let state = row.map(|row| {
        row_state(row, format!("delegated-state-{key}-{n}").into(), |part| {
            format!("delegated-{part}-{n}")
        })
    });
    let agent = row.map(|row| row.agent.as_str()).or(task.agent.as_deref());
    let mark = agent
        .and_then(|agent| agent_mark_sized(SharedString::from(format!("delegated-agent-{key}-{n}")), agent, AGENT));
    let open = row.map(|row| {
        open_button(
            format!("delegated-open-{key}-{n}").into(),
            selector("open"),
            &row.session_id,
            &|id| drawn.detail.stops.stop(id, cx),
            cx,
        )
    });
    let name = row.map_or(&task.name, |row| &row.name);
    div()
        .debug_selector(move || format!("delegated-{n}"))
        .flex()
        .flex_col()
        .py_1()
        .child(
            div()
                .min_h(px(32.))
                .flex()
                .items_center()
                .gap_2()
                .children(mark.map(|mark| mark.flex_none()))
                .child(
                    div()
                        .id(SharedString::from(format!("delegated-name-{key}-{n}")))
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(chat_px(13., scale))
                        .text_color(FOREGROUND())
                        .tooltip(tooltip::text(name.clone()))
                        .child(name.clone()),
                )
                .children(state.map(|state| state.flex_none().tw_text_xs_by(scale)))
                .children(open),
        )
        .children(task.error.as_ref().map(|error| {
            div()
                .debug_selector(selector("error"))
                .tw_text_xs_by(scale)
                .text_color(DESTRUCTIVE_ON_RED())
                .child(i18n::text_with(
                    "conversation-subtask-not-started",
                    [("error", error.as_str().into())],
                ))
        }))
}
