// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the agent does in a turn while it works on it, in the conversation itself with no card
//! (4rtofl/Gasho.Epic#548), as gasho-web's `WorkingTurn` and `WorkingActivity`
//! (`components/transcript.tsx`) draw it: 「いまの様子」 (what it waits for, or what it said last), its steps on an
//! activity that peeks at the latest of them ([`agent_activity`]), the work it runs in the background, each with its
//! stop button (`BackgroundList`, `components/background-tasks.tsx`), and the rows of the turn that are not steps. Its
//! calls of `gasho-daemon session wait` are neither shown nor counted.

use crate::ui::theme::{AMBER_TEXT, DESTRUCTIVE_ON_RED, RED_400, Shade, alpha, overlay, rgb};
use std::borrow::Cow;

use gasho_gpui::i18n;
use gasho_gpui::reply_turns::{self, Step as TurnStep};
use gasho_gpui::state::{BackgroundTask, SessionAwaiting};
use gasho_gpui::transcript_group::CallState;
use gasho_gpui::turns;
use gasho_gpui::usage::{elapsed_time, elapsed_time_changes};
use gasho_gpui::work_steps::{self, WorkStep, WorkStepStatus};
use gpui::{AnyElement, App, Context, FontWeight, Hsla, SharedString, Stateful, Window, div, prelude::*, px, relative};
use web_time::Instant;

use super::super::accordion::smooth_accordion;
use super::super::agent_activity::{self, Activity, Look, Status};
use super::super::anim::{self, HoverColorsExt, Slots, mix_oklab};
use super::super::detail::{chat_px, html_of, place, reply_body, tool_summary};
use super::super::focus_ring::FocusRingExt;
use super::super::fonts::mono_text;
use super::super::markdown_view::Look as MarkdownLook;
use super::super::stepper::{self, Opens, StepState, StepperState};
use super::super::tab_stops::{BUTTON_KEYS, Stop, act};
use super::super::theme::*;
use super::super::{tooltip, trial};
use super::{CardState, Drawn, LiveTurn, Root, Turn, WorkCall, activity_steps, call_of, closing_time, step_status};

/// `leading-relaxed`.
const RELAXED: f32 = 1.625;

/// A turn the agent works on (`WorkingTurn`): what it does, then `body`, the rows of the turn that are not steps.
pub(super) fn render(
    turn: &Turn<'_>,
    body: Vec<AnyElement>,
    live: &LiveTurn,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let now = cx.background_executor().now();
    let generating = turn.generating();
    // What the latest turn's agent waits for (`useAwaiting`).
    let awaiting = live.awaiting.as_ref().filter(|_| turn.latest);
    let all = reply_turns::working_steps(&turn.steps(true), turn.entries);
    // Its calls of set_steps are neither shown nor counted.
    let steps: Vec<TurnStep> = (all.iter())
        .filter(
            |step| !matches!(step, TurnStep::Call(call) if work_steps::is_set_steps(call_of(call, turn.entries).name)),
        )
        .copied()
        .collect();
    // The steps it wrote with set_steps, or that it goes on with from the turn before.
    let calls: Vec<WorkCall<'_>> = (all.iter())
        .filter_map(|step| match step {
            TurnStep::Call(call) => Some(WorkCall::of(call, turn.entries, turn.at_work)),
            TurnStep::Said(_) => None,
        })
        .collect();
    let plan = work_steps::work_steps(&calls, turn.carried.as_deref());
    let (activity, told_open) = {
        let mut states = drawn.state.states.borrow_mut();
        let state = states.entry(turn.key.clone()).or_default();
        let activity = match &plan {
            Some(plan) => work_steps_view(&turn.key, plan, &mut state.stepper, drawn, now, cx),
            None => {
                let activity = activity_of(turn, &steps, state, generating, awaiting.is_some(), drawn, now);
                agent_activity::render(activity, (&drawn.detail.stops, &drawn.detail.marks, drawn.layer), cx)
                    .into_any_element()
            }
        };
        (activity, state.told_open)
    };
    // 「いまの様子」 shows what it said last only with no steps.
    let said = match awaiting {
        Some(_) => None,
        None if plan.is_some() => None,
        None => reply_turns::last_said(&steps, turn.entries),
    };
    let now_box = (awaiting.is_some() || said.is_some()).then(|| {
        let mark = if generating && !live.asking {
            div().mt(px(2.)).flex_none().child(place(
                anim::spinner(
                    SharedString::from(format!("working-spinner-{}", turn.key)),
                    "loader-circle",
                    16.,
                    rgb(SKY_400),
                )
                // `motion-reduce:animate-none`.
                .reduced_to(0.),
                drawn.layer,
            ))
        } else {
            div()
                .mt(px(6.))
                .flex_none()
                .size(px(8.))
                .rounded_full()
                .bg(rgb(if live.asking { AMBER_400 } else { SKY_400 }))
        };
        let words = match awaiting {
            Some(awaiting) => {
                let told = reply_turns::said_after_calls(&steps, turn.entries).join("\n\n");
                awaited(awaiting, drawn.scale)
                    .children((!told.is_empty()).then(|| told_fold(turn, &told, told_open, drawn, cx)))
                    .into_any_element()
            }
            None => div()
                .debug_selector(|| "working-said".into())
                // gpui cuts lines broken at `\n` only with an ellipsis set.
                .line_clamp(4)
                .text_ellipsis()
                .text_size(chat_px(14., drawn.scale))
                .line_height(relative(RELAXED))
                .text_color(FOREGROUND())
                .child(said.unwrap_or_default().to_owned())
                .into_any_element(),
        };
        div()
            .debug_selector(|| "working-now".into())
            .flex()
            .min_w_0()
            .items_start()
            .gap(px(10.))
            .rounded(px(RADIUS_XL))
            .bg(alpha(FOREGROUND(), 0x0a))
            .px(px(14.))
            .py(px(12.))
            .child(mark)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        // `tracking-wide`: gpui spaces no letters, so each character has its space after it.
                        div()
                            .flex()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(MUTED_ON_GRAY())
                            .children(
                                i18n::text("turns-now")
                                    .chars()
                                    .map(|c| div().mr(px(0.025 * 11.)).child(SharedString::from(c.to_string()))),
                            ),
                    )
                    .child(words),
            )
    });
    div()
        .debug_selector(|| "working-turn".into())
        .w_full()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .debug_selector(|| "working-activity".into())
                .flex()
                .flex_col()
                .gap_3()
                .children(now_box)
                .child(activity)
                .children(html_made(turn, &calls, drawn))
                .children(background_list(
                    &turn.key,
                    live,
                    i18n::text("turns-background"),
                    drawn,
                    cx,
                )),
        )
        .children(body)
        .children(drawn.end_of(turn, cx))
        .into_any_element()
}

/// The HTML an agent makes now: the card that is to be, while the call that puts it in the reply goes on.
fn html_made(turn: &Turn<'_>, calls: &[WorkCall<'_>], drawn: &Drawn<'_>) -> Option<AnyElement> {
    let call = calls.iter().rfind(|call| call.state == CallState::Running)?;
    trial::html_made(&turn.key, (call.name, call.input), drawn.files.html, drawn.layer)
}

/// What a call's state is called on its row in a step (`STEP_STATUS_WORDS`), as its circle's `title` says: one under way
/// waits while the session waits for an answer (`asking`).
fn call_word(status: Status, asking: bool) -> Cow<'static, str> {
    i18n::text(match status {
        Status::Running if asking => "turns-step-asking",
        Status::Running => "turns-step-running",
        Status::Success => "turns-step-success",
        Status::Error => "turns-step-error",
        Status::Cancelled => "turns-step-stopped",
    })
}

fn call_status(call: &WorkCall<'_>) -> Status {
    match call.state {
        CallState::Running => Status::Running,
        CallState::Success => Status::Success,
        CallState::Error => Status::Error,
        CallState::Stopped => Status::Cancelled,
    }
}

/// What a call worked on, for its row in a step (`callTarget`): a skill's name, else the call's summary.
fn call_target(call: &WorkCall<'_>) -> (String, String) {
    if let Some(said) = turns::plan_line(call.name) {
        return (said.into(), String::new());
    }
    match turns::skill_line(call.name, call.input) {
        Some(line) => (i18n::text("turns-skill").into(), line),
        None => (
            call.name.to_owned(),
            call.summary
                .map_or_else(|| tool_summary(call.input).into_owned(), str::to_owned),
        ),
    }
}

/// How many of `calls` failed.
fn failed(calls: &[WorkCall<'_>]) -> usize {
    calls.iter().filter(|call| call.state == CallState::Error).count()
}

/// `text-red-600 dark:text-red-400`.
const RED: Shade = RED_400;

/// A step's calls as its row says them (`StepCount`): 「ツール 3 件」, and 「 · エラー 1 件」 in red when some failed.
fn step_count(calls: usize, errors: usize, scale: f32) -> gpui::Div {
    div()
        .debug_selector(|| "step-count".into())
        .flex()
        .flex_wrap()
        .tw_text_xs_by(scale)
        .line_height(relative(RELAXED))
        .text_color(MUTED_FG())
        .tabular_nums()
        .child(tools_said(calls))
        .when(errors > 0, |b| {
            b.child(div().text_color(rgb(RED)).child(format!(" · {}", errors_said(errors))))
        })
}

/// 「ツール 3 件」.
fn tools_said(calls: usize) -> String {
    i18n::text_with("turns-step-tools", [("count", i18n::plain(calls))])
}

/// 「エラー 1 件」.
fn errors_said(errors: usize) -> String {
    i18n::text_with("turns-step-errors", [("count", i18n::plain(errors))])
}

/// The step now, while it is closed (`data-step-now`): the ring while its latest call runs, how many calls it made,
/// and the latest of them.
fn step_now(key: &str, calls: &[WorkCall<'_>], drawn: &Drawn<'_>) -> Option<gpui::Div> {
    let latest = calls.last()?;
    let (tool, target) = call_target(latest);
    Some(
        div()
            .debug_selector(|| "step-now".into())
            .mt(px(6.))
            .flex()
            .min_w_0()
            .items_baseline()
            .gap(px(6.))
            .tw_text_xs_by(drawn.scale)
            .line_height(relative(RELAXED))
            .text_color(MUTED_FG())
            .when(latest.state == CallState::Running && !drawn.cards.live.asking, |b| {
                b.child(
                    stepper::progress_ring(SharedString::from(format!("step-now-ring-{key}")), drawn.layer)
                        .self_center(),
                )
            })
            .child(
                div()
                    .flex_none()
                    .tabular_nums()
                    .child(format!("{} ·", tools_said(calls.len()))),
            )
            .child(div().flex_none().max_w(relative(0.4)).truncate().child(tool))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_family(MONO)
                    .child(mono_text(clip(&target, 200))),
            ),
    )
}

/// A call in a step's list (`WorkCallRow`): its state's circle (in the middle of the line), then the tool and what it
/// worked on (monospaced), on the line their letters sit on.
fn call_row(key: &str, call: &WorkCall<'_>, drawn: &Drawn<'_>) -> gpui::Div {
    let status = call_status(call);
    let (tool, target) = call_target(call);
    let asking = drawn.cards.live.asking;
    div()
        .debug_selector(|| "work-call".into())
        .flex()
        .min_w_0()
        .items_baseline()
        .gap_2()
        .px(px(10.))
        .py(px(6.))
        .text_size(chat_px(13., drawn.scale))
        .line_height(px(18.))
        .text_color(rgb(if status == Status::Running {
            FOREGROUND()
        } else {
            MUTED_FG()
        }))
        .child(
            div()
                .id(SharedString::from(format!("work-call-state-{key}")))
                .flex_none()
                .self_center()
                .tooltip(tooltip::text(call_word(status, asking)))
                .child(agent_activity::state_circle(status, key, asking, drawn.layer)),
        )
        .child(div().flex_none().max_w(relative(0.45)).truncate().child(tool))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .text_size(chat_px(12., drawn.scale))
                .child(mono_text(clip(&target, 200))),
        )
}

/// The steps the agent wrote with set_steps, on the Stepper (`WorkStepsView`):
/// 「作業の工程」 and how many are done (and how many calls failed, in red), then the steps. Each step's calls are closed
/// at first and open on a press of its row, and stay as they are once it is done; the step now says, while closed,
/// the ring (while a call runs), how many calls it made and the latest of them.
fn work_steps_view(
    turn_key: &str,
    steps: &[WorkStep<WorkCall<'_>>],
    state: &mut StepperState,
    drawn: &Drawn<'_>,
    now: Instant,
    cx: &Context<Root>,
) -> AnyElement {
    state
        .closed
        .retain(|_, at| now.saturating_duration_since(*at) < stepper::closing_time());
    let done = steps.iter().filter(|s| s.status == WorkStepStatus::Completed).count();
    let errors: usize = steps.iter().map(|s| failed(&s.calls)).sum();
    let items: Vec<stepper::Step> = (steps.iter().enumerate())
        .map(|(i, s)| {
            let key = format!("{i}:{}", s.title);
            let open = state.open.contains(&key);
            let shown = match s.status {
                WorkStepStatus::Completed => StepState::Complete,
                WorkStepStatus::InProgress => StepState::Current,
                WorkStepStatus::Pending => StepState::Upcoming,
            };
            let row_key = format!("{turn_key}-{key}");
            let description = match shown {
                StepState::Complete => {
                    Some(step_count(s.calls.len(), failed(&s.calls), drawn.scale).into_any_element())
                }
                StepState::Current if !open => step_now(&row_key, &s.calls, drawn).map(IntoElement::into_any_element),
                _ => None,
            };
            let description = if s.calls.is_empty() {
                description
            } else {
                // egpui's row takes the focus itself: it is marked inside it, from its title's line, above this, for Tab
                // to bring it into view.
                let id = format!("work-step-{row_key}");
                let mark = drawn.detail.marks.stop(id.clone(), cx);
                let row = mark
                    .drawn(div().id(SharedString::from(id.clone())))
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .top(px(-24. * drawn.scale))
                    .child(mark.mark(format!("{id}-mark").into()));
                let description = div().relative().flex().flex_col().children(description).child(row);
                Some(description.into_any_element())
            };
            let opens = (!s.calls.is_empty()).then(|| {
                let (card, step) = (turn_key.to_owned(), key.clone());
                let content = state.drawn_open(&key, now).then(|| {
                    div()
                        .debug_selector(|| "work-calls".into())
                        .flex()
                        .flex_col()
                        .rounded(px(10.))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE())
                        .py(px(6.))
                        .children(
                            (s.calls.iter().enumerate())
                                .map(|(j, call)| call_row(&format!("{row_key}-{j}"), call, drawn)),
                        )
                        .into_any_element()
                });
                Opens {
                    open,
                    content,
                    toggle: Box::new(trial::heard(cx, move |this, _, _, cx| {
                        this.toggle_work_step(&card, &step, cx)
                    })),
                }
            });
            stepper::Step {
                title: SharedString::from(s.title.clone()),
                state: shown,
                description,
                opens,
            }
        })
        .collect();
    div()
        .debug_selector(|| "work-steps".into())
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(10.))
                .gap_y_1()
                .px(px(2.))
                .child(
                    div()
                        .text_size(chat_px(13., drawn.scale))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .child(i18n::text("turns-steps")),
                )
                .when(drawn.cards.live.asking, |b| {
                    b.child(agent_activity::asking_label().tw_text_xs_by(drawn.scale))
                })
                .child(
                    div()
                        .debug_selector(|| "work-steps-done".into())
                        .tw_text_xs_by(drawn.scale)
                        .text_color(MUTED_FG())
                        .tabular_nums()
                        .child(i18n::text_with(
                            "turns-steps-done",
                            [("count", i18n::plain(steps.len())), ("done", i18n::plain(done))],
                        )),
                )
                .when(errors > 0, |b| {
                    b.child(
                        div()
                            .debug_selector(|| "work-steps-errors".into())
                            .tw_text_xs_by(drawn.scale)
                            .text_color(rgb(RED))
                            .child(errors_said(errors)),
                    )
                }),
        )
        .child(div().px(px(2.)).child(stepper::stepper(
            &format!("work-steps-{turn_key}"),
            items,
            anim::motion_reduced(cx),
            drawn.scale,
        )))
        .into_any_element()
}

/// The activity of a turn the agent works on (`AIAgentActivity bare peek={2}`): its latest steps, the ones before too
/// once its state says so. `waiting`: the agent said it waits to go on (「待機中」).
fn activity_of(
    turn: &Turn<'_>,
    steps: &[reply_turns::Step],
    state: &mut CardState,
    generating: bool,
    waiting: bool,
    drawn: &Drawn<'_>,
    now: Instant,
) -> Activity {
    state
        .steps_closed
        .retain(|_, at| now.saturating_duration_since(*at) < closing_time());
    let statuses: Vec<Status> = steps.iter().map(|step| step_status(step, turn.at_work)).collect();
    let before = steps.len().saturating_sub(agent_activity::PEEK);
    let from = if state.peek_all { 0 } else { before };
    Activity {
        look: Look::Peek {
            all: state.peek_all,
            waiting,
            asking: drawn.cards.live.asking,
        },
        key: turn.key.clone(),
        steps: activity_steps(turn, steps, &statuses, from, state),
        total: steps.len(),
        done: statuses.iter().filter(|&&s| s == Status::Success).count(),
        errors: statuses.iter().filter(|&&s| s == Status::Error).count(),
        running: generating,
        hidden: before,
        wide: drawn.wide,
        scale: drawn.scale,
        picks: drawn.detail.text_picks.clone(),
    }
}

/// What the agent waits for and what it does then, as a list of two terms (`grid-cols-[auto_1fr] gap-x-2 gap-y-0.5`):
/// the terms' column as wide as the wider of them.
fn awaited(awaiting: &SessionAwaiting, scale: f32) -> gpui::Div {
    let terms = ["turns-awaiting-what", "turns-awaiting-then"].map(i18n::text);
    let row = |at: usize, what: &str| {
        div()
            .flex()
            .gap_2()
            .child(
                // The other term, laid out with no height: the column is as wide as the wider.
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .text_color(MUTED_ON_GRAY())
                    .child(terms[at].clone())
                    .child(div().h_0().overflow_hidden().invisible().child(terms[1 - at].clone())),
            )
            .child(div().flex_1().min_w_0().text_color(FOREGROUND()).child(what.to_owned()))
    };
    div()
        .debug_selector(|| "working-awaiting".into())
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_size(chat_px(14., scale))
        .line_height(relative(RELAXED))
        .child(row(0, &awaiting.waits_for))
        .child(row(1, &awaiting.then))
}

/// What the agent wrote after its last call while it waits, whole (`data-awaiting-said`): folded under its first line
/// that says something (「書いた文」 without one), open or folded for the turn.
fn told_fold(turn: &Turn<'_>, told: &str, open: bool, drawn: &Drawn<'_>, cx: &Context<Root>) -> impl IntoElement {
    let key = &turn.key;
    let html: Vec<_> = (turn.entries.iter().zip(turn.start..))
        .flat_map(|(entry, number)| html_of(entry, number))
        .collect();
    let title = reply_turns::first_plain_line(told);
    let title = if title.is_empty() {
        i18n::text("turns-told").into_owned()
    } else {
        title
    };
    let scale = drawn.scale;
    let toggle = key.clone();
    let id = SharedString::from(format!("working-told-{key}"));
    let stop = drawn.detail.stops.stop(id.clone(), cx);
    let blocks = drawn.detail.transcript_cache.card_markdown(told);
    let body = div()
        .text_size(chat_px(14., scale))
        .text_color(FOREGROUND())
        .child(reply_body(
            &format!("working-told-{key}"),
            &blocks,
            &html,
            MarkdownLook::Card,
            drawn.detail,
            drawn.files,
            drawn.layer,
            scale,
            cx,
        ));
    let fold = smooth_accordion(
        id.clone(),
        div()
            .w_full()
            .min_w_0()
            .truncate()
            .text_size(chat_px(14., scale))
            .font_weight(FontWeight::NORMAL)
            .line_height(relative(RELAXED))
            .child(title),
        open,
        true,
        trial::heard(cx, move |this, _, _, cx| this.toggle_told(&toggle, cx)),
        body,
        cx,
    )
    .focus_handle(&stop.focus);
    stop.drawn(div().id(SharedString::from(format!("{id}-line"))))
        .debug_selector(|| "working-told".into())
        .mt_2()
        .border_t_1()
        .border_color(border_60())
        .pt(px(6.))
        .flex()
        .flex_col()
        .child(fold)
}

/// The work the session runs in the background, in the conversation (`BackgroundList`), under `title`: each with how
/// long it has run and its button that stops it; what the last stop said under them, and the sessions it handed work to
/// that are at it. None while nothing runs.
pub(super) fn background_list(
    key: &str,
    live: &LiveTurn,
    title: Cow<'static, str>,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let subtasks = trial::subtask_list(key, drawn, cx);
    let runs = !live.background.is_empty();
    if !runs && subtasks.is_none() {
        return None;
    }
    let scale = drawn.scale;
    let enabled = live.connected && live.stopping.is_none();
    let header = list_heading(
        format!("background-list-ping-{key}").into(),
        title.into(),
        live.background.len(),
        scale,
        drawn.layer,
    );
    let rows = live.background.iter().map(|task| {
        let stopping = live
            .stopping
            .as_ref()
            .is_some_and(|t| t.as_deref() == Some(task.id.as_str()));
        div()
            .min_h(px(44.))
            .flex()
            .items_center()
            .gap_3()
            .py_1()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id(SharedString::from(format!("background-list-title-{key}-{}", task.id)))
                            .truncate()
                            .text_size(chat_px(13., scale))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(FOREGROUND())
                            .tooltip(tooltip::text(task.title.clone()))
                            .child(task.title.clone()),
                    )
                    .child(task_line(task, drawn).tw_text_xs_by(scale).text_color(MUTED_ON_GRAY())),
            )
            .child(stop_button(key, task, (stopping, enabled), drawn, cx))
    });
    let said = live.stop_said.as_ref().map(|(words, error)| {
        div()
            .debug_selector(|| "background-list-said".into())
            .tw_text_xs_by(scale)
            .text_color(if *error { DESTRUCTIVE_ON_RED() } else { rgb(AMBER_TEXT) })
            .child(words.clone())
    });
    Some(
        div()
            .debug_selector(|| "background-list".into())
            .flex()
            .flex_col()
            .gap_1()
            .rounded(px(RADIUS_XL))
            .border_1()
            // `border-border/70`.
            .border_color(overlay(0x12))
            .bg(alpha(FOREGROUND(), 0x05))
            .px_3()
            .py_2()
            .when(runs, |b| b.child(header).child(div().flex().flex_col().children(rows)))
            .children(said)
            .children(subtasks)
            .into_any_element(),
    )
}

/// What heads a list of `count` that run, `title`, with its dot, which pings by the id `ping`.
pub(in crate::ui) fn list_heading(
    ping: SharedString,
    title: SharedString,
    count: usize,
    scale: f32,
    layer: Option<&Slots>,
) -> gpui::Div {
    div()
        .min_h(px(32.))
        .flex()
        .items_center()
        .gap_2()
        // `motion-reduce:hidden`: the ping stays under the dot.
        .child(place(anim::pinging_dot(ping, SKY_400, 8.), layer))
        .child(
            div()
                .min_w_0()
                .truncate()
                .tw_text_xs_by(scale)
                .font_weight(FontWeight::MEDIUM)
                .text_color(MUTED_ON_GRAY())
                .child(title),
        )
        .child(
            div()
                .flex_none()
                .rounded_full()
                .bg(alpha(FOREGROUND(), 0x14))
                .px(px(6.))
                .py(px(1.))
                .text_size(px(10.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(MUTED_ON_GRAY())
                .tabular_nums()
                .child(count.to_string()),
        )
}

/// A task's button that stops it: red under the pointer.
fn stop_button(
    key: &str,
    task: &BackgroundTask,
    (stopping, enabled): (bool, bool),
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> impl IntoElement {
    let id = task.id.clone();
    let to = drawn.cards.live.session.clone();
    let name = format!("background-list-stop-{key}-{}", task.id);
    let stop = drawn.detail.stops.stop(name.clone(), cx);
    let button = div()
        .id(SharedString::from(name))
        .debug_selector(|| "background-list-stop".into())
        .tooltip(tooltip::text(i18n::text("turns-task-stop-tip")));
    row_button(
        button,
        SharedString::from(i18n::text(if stopping {
            "turns-task-stopping"
        } else {
            "turns-task-stop"
        })),
        (alpha(RED_500, 0x1a).into(), DESTRUCTIVE_ON_RED().into()),
        &stop,
        enabled.then(|| act(cx, move |this, _, cx| this.stop_task(to.clone(), Some(id.clone()), cx))),
    )
}

/// A button at the end of a row of the list (`h-8 rounded-lg px-2.5 text-[12.5px] ring-1 ring-border`): `button`, with
/// its id, says `label` and does `act` at `stop`, its ground and its ink those given under the pointer, over
/// `transition-[color,background-color]`; at 40% while it cannot (none).
pub(in crate::ui) fn row_button<F: Fn(&mut Window, &mut App) + 'static>(
    button: Stateful<gpui::Div>,
    label: SharedString,
    (ground, ink): (Hsla, Hsla),
    stop: &Stop,
    act: Option<F>,
) -> impl IntoElement + use<F> {
    let enabled = act.is_some();
    button
        .relative()
        .flex_none()
        .h(px(32.))
        .flex()
        .items_center()
        .px(px(10.))
        .rounded(px(RADIUS_LG))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        // `ring-1 ring-border`: a line outside it, which takes no room.
        .child(
            div()
                .absolute()
                .top(px(-1.))
                .left(px(-1.))
                .right(px(-1.))
                .bottom(px(-1.))
                .rounded(px(RADIUS_LG + 1.))
                .border_1()
                .border_color(border()),
        )
        // A `<button disabled>` is not tabbable.
        .map(|b| match act {
            Some(act) => stop.presses(b, BUTTON_KEYS, act).cursor_pointer(),
            None => b.opacity(0.4),
        })
        .hover_along(move |b, along| {
            let along = if enabled { along } else { 0. };
            b.bg(mix_oklab(gpui::transparent_black(), ground, along))
                .text_color(mix_oklab(FOREGROUND().into(), ink, along))
                .child(label)
        })
        // `focus-visible:ring-2 focus-visible:ring-ring`.
        .focus_ring(enabled.then_some(&stop.focus))
        .ring_color(RING())
}

/// What a task's second line says (`TaskLine`): its kind and since when it runs, then its command when that is not its
/// title, in the monospaced font (`font-mono text-[11.5px]`). How long it has run is said again every 10 seconds, as
/// gasho-web's `useNow(10_000)` says it.
pub(in crate::ui) fn task_line(task: &BackgroundTask, drawn: &Drawn<'_>) -> gpui::Div {
    let (said, command) = task_words(task, drawn.clock.now);
    if let Some(at) = task.started_at {
        let clock = drawn.clock;
        clock.changes_at(elapsed_time_changes(at, clock.now).max(clock.now + 10_000.));
    }
    div()
        .flex()
        .min_w_0()
        .items_baseline()
        .overflow_hidden()
        .whitespace_nowrap()
        .child(div().flex_none().child(said))
        .children(command.map(|command| {
            div()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .text_size(px(11.5))
                .child(command)
        }))
}

/// What a task's second line says, `now`: its kind and since when (with ` · ` after them when its command follows), and
/// its command when that is not its title.
pub(in crate::ui) fn task_words(task: &BackgroundTask, now: f64) -> (String, Option<String>) {
    let kind = i18n::text(match task.kind.as_str() {
        "monitor" => "turns-task-monitor",
        "agent" => "turns-task-agent",
        "workflow" => "turns-task-workflow",
        _ => "turns-task-shell",
    });
    let mut said = kind.into_owned();
    if let Some(at) = task.started_at {
        said.push_str(" · ");
        said.push_str(&i18n::text_with(
            "turns-task-since",
            [("time", elapsed_time(at, now).into())],
        ));
    }
    let command = task.command.clone().filter(|c| *c != task.title);
    if command.is_some() {
        said.push_str(" · ");
    }
    (said, command)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(kind: &str, title: &str, command: Option<&str>, started_at: Option<f64>) -> BackgroundTask {
        BackgroundTask {
            id: "t1".into(),
            kind: kind.into(),
            title: title.into(),
            command: command.map(Into::into),
            started_at,
        }
    }

    // gasho-web's `TaskLine`: `[label, since].join(" · ")`, then ` · ` and the command when it is not the title.
    #[test]
    fn a_task_s_line_says_its_kind_since_when_it_runs_and_its_command_when_that_is_not_its_title() {
        const MIN: f64 = 60_000.;
        assert_eq!(
            task_words(&task("shell", "npm test", Some("npm test"), Some(0.)), 5. * MIN),
            ("シェル · 5分前から".to_owned(), None)
        );
        assert_eq!(
            task_words(&task("monitor", "ログ", Some("tail -f log"), Some(0.)), 65. * MIN),
            ("監視 · 1時間5分前から · ".to_owned(), Some("tail -f log".to_owned()))
        );
        assert_eq!(
            task_words(&task("agent", "調べもの", None, None), 0.),
            ("サブエージェント".to_owned(), None)
        );
        assert_eq!(task_words(&task("other", "x", None, None), 0.).0, "シェル");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, size};
    use serde_json::{Value, json};

    use super::super::super::anim;
    use super::super::super::parts::window_for_test;
    use super::super::super::tab_stops::session_tests::{at, press_and_let_go, tab};
    use super::super::super::tests::{hub_event, root_for_test};
    use super::super::window_tests::{click, moving, redraw, set_with};
    use super::*;

    /// The session s1, `status`, started from Gasho, its agent waiting for a test (`awaiting`) and running it in the
    /// background (`background`).
    fn session(status: &str, awaiting: bool, background: bool) -> Value {
        let mut session = json!({"sessionId": "s1", "cwd": "/repo", "status": status, "managed": true});
        if awaiting {
            session["awaiting"] = json!({"for": "テストの終わり", "then": "結果を伝える", "at": 1});
        }
        if background {
            session["background"] = json!([
                {"id": "b1", "kind": "shell", "title": "npm test", "command": "npm test", "startedAt": 1}
            ]);
        }
        session
    }

    /// A question Claude works on: it looked, ran the tests, waits for them with `gasho-daemon session wait`, and said
    /// so; the message after it, unanswered (`next`).
    fn conversation(next: bool) -> Value {
        let call = |id: &str, command: &str| json!({"type": "tool_use", "id": id, "name": "Bash", "input": json!({"command": command}).to_string()});
        let result = |id: &str| json!({"type": "tool_result", "toolUseId": id, "content": "ok"});
        let mut entries = vec![
            json!({"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]}),
            json!({"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "調べます。"}, call("t1", "ls")
            ]}),
            json!({"uuid": "r1", "role": "user", "blocks": [result("t1")]}),
            json!({"uuid": "a2", "role": "assistant", "blocks": [
                {"type": "text", "text": "試験を流します。"}, call("t2", "npm test")
            ]}),
            json!({"uuid": "r2", "role": "user", "blocks": [result("t2")]}),
            json!({"uuid": "a3", "role": "assistant", "blocks": [
                call("t3", "gasho-daemon session wait --for 試験 --then 伝える")
            ]}),
            json!({"uuid": "r3", "role": "user", "blocks": [result("t3")]}),
            json!({"uuid": "a4", "role": "assistant", "blocks": [
                {"type": "text", "text": "## 試験を待ちます\n\n終わったら伝えます。"}
            ]}),
        ];
        if next {
            entries.push(json!({"uuid": "u2", "role": "user", "blocks": [{"type": "text", "text": "次"}]}));
        }
        Value::Array(entries)
    }

    fn window(app: &mut TestAppContext, session: Value, entries: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            set_with(&mut root, session, entries);
            root
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn change(root: &Entity<Root>, cx: &mut VisualTestContext, session: Value, entries: Value) {
        root.update(cx, |root, _| set_with(root, session, entries));
        redraw(root, cx);
    }

    fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    fn state(root: &Entity<Root>, cx: &mut VisualTestContext) -> (bool, bool) {
        root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            let states = detail.reply_cards.states.borrow();
            states.get("0").map_or((false, false), |s| (s.peek_all, s.told_open))
        })
    }

    // gasho-web's `TurnRows`: while Claude works on the turn, what it does in place of its card, and once it is done,
    // its card with the agent's mark and no activity.
    #[test]
    fn a_turn_at_work_shows_what_claude_does_and_once_done_its_card() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), conversation(false));
        assert!(drawn(cx, "working-turn"));
        assert!(!drawn(cx, "reply-card"));
        assert!(drawn(cx, "working-said"), "what it said last");
        assert!(drawn(cx, "activity"), "its steps");
        assert!(!drawn(cx, "activity-toggle"), "which do not open and close");
        let ids = moving(&root, cx);
        assert!(ids.iter().any(|id| id == "working-spinner-0"), "{ids:?}");

        change(&root, cx, session("idle", false, false), conversation(false));
        assert!(drawn(cx, "reply-card"));
        assert!(!drawn(cx, "working-turn"));
        assert!(drawn(cx, "reply-agent"), "the agent's mark in its header");
        assert!(!drawn(cx, "activity"), "no activity in it");
        assert!(moving(&root, cx).is_empty(), "no orb");
    }

    // gasho-web's `line-clamp-4` on what Claude said last: four lines at most, a text of more lines cut after its
    // fourth.
    #[test]
    fn what_claude_said_last_shows_four_lines_at_most() {
        let mut app = TestAppContext::single();
        let mut entries = conversation(false);
        let lines: Vec<String> = (1..=8).map(|i| format!("{i} 行目")).collect();
        entries[7]["blocks"][0]["text"] = json!(lines.join("\n"));
        let (_, cx) = window(&mut app, session("busy", false, false), entries);
        let said = cx.debug_bounds("working-said").expect("what it said last");
        let line = 14. * RELAXED;
        assert!(
            (said.size.height - px(4. * line)).abs() < px(line / 2.),
            "four lines: {said:?}"
        );
    }

    // `showsWorking` once the turn is done: the latest turn, whose agent said it waits, shows what it waits for and,
    // folded under its heading, what it wrote; a turn before it shows its card.
    #[test]
    fn the_latest_turn_whose_agent_waits_shows_what_it_waits_for_and_what_it_wrote_folded() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("idle", true, false), conversation(false));
        assert!(drawn(cx, "working-turn"));
        assert!(drawn(cx, "working-awaiting"));
        assert!(
            !drawn(cx, "working-said"),
            "said in what it wrote, not as its last words"
        );
        assert!(drawn(cx, "working-told"));
        assert!(moving(&root, cx).iter().all(|id| !id.starts_with("working-spinner")));
        assert_eq!(state(&root, cx), (false, false));
        click(cx, "accordion-button");
        redraw(&root, cx);
        assert_eq!(state(&root, cx), (false, true), "what it wrote, open");

        change(&root, cx, session("idle", true, false), conversation(true));
        assert!(!drawn(cx, "working-turn"));
        assert!(drawn(cx, "reply-card"), "a turn before the latest");
    }

    // 4rtofl/Gasho.Epic#1239 (2-17): gasho-web's `border-border/60` and `bg-border/60`, which a theme's `--border` colors.
    #[test]
    fn the_thin_lines_of_a_turn_are_60_percent_of_the_theme_s_border() {
        use super::super::super::parts::painted_lines;

        const THEME_60: u32 = 0x33669999;
        super::super::super::theme::set(&[("border".to_owned(), "#336699".to_owned())].into());
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session("idle", true, false), conversation(false));
        let told = cx.debug_bounds("working-told").expect("what it wrote");
        // Painted at whole pixels of the screen.
        let near = |a: gpui::Pixels, b: gpui::Pixels| (a - b).abs() < px(1.);
        let lines = painted_lines(cx);
        assert!(
            (lines.iter()).any(|(line, color)| *color == THEME_60
                && line.size.height == px(1.)
                && near(line.top(), told.top())
                && near(line.left(), told.left())),
            "over what it wrote, at {told:?}: {lines:?}"
        );

        // A step open: the timeline's line, and the edge of the step's parts.
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), conversation(false));
        click(cx, "activity-step");
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        redraw(&root, cx);
        let parts = cx.debug_bounds("activity-parts").expect("the step is open");
        let lines = painted_lines(cx);
        let beside_parts: Vec<bool> = (lines.iter())
            .filter(|(line, color)| *color == THEME_60 && line.size.width == px(1.))
            .map(|(line, _)| near(line.left(), parts.left()))
            .collect();
        assert!(
            beside_parts.contains(&true),
            "beside its parts, at {parts:?}: {lines:?}"
        );
        assert!(beside_parts.contains(&false), "the timeline's: {lines:?}");
    }

    // gasho-web's `VisualSkeleton` in what the agent wrote while it waits (`ReplyVisuals` under `VisualTurnOf`): while
    // the session is at its work, a gasho-ui block not closed yet is one being made (`p-4`; a line of `text-xs`, then
    // `mt-3` and a pulsing box 150px high); once it is done, one that cannot be drawn.
    #[test]
    fn a_gasho_ui_block_being_written_is_one_being_made_and_once_done_one_that_cannot_be_drawn() {
        let mut entries = conversation(false);
        entries[7]["blocks"][0]["text"] =
            json!("## 試験を待ちます\n\n```gasho-ui\n{\"component\": \"bar-chart\", \"data\": [");
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", true, false), entries.clone());
        click(cx, "accordion-button");
        redraw(&root, cx);
        let made = cx.debug_bounds("visual-being-made").expect("a figure being made");
        let pulse = cx.debug_bounds("visual-pulse").expect("its pulsing box");
        assert_eq!(pulse.size.height, px(150.));
        assert_eq!(pulse.left() - made.left(), px(16.));
        assert_eq!(made.right() - pulse.right(), px(16.));
        assert_eq!(pulse.top() - made.top(), px(16. + 16. + 12.));
        assert_eq!(made.bottom() - pulse.bottom(), px(16.));
        assert!(!drawn(cx, "visual-not-drawn"));

        change(&root, cx, session("idle", true, false), entries);
        assert!(!drawn(cx, "visual-being-made"));
        assert!(drawn(cx, "visual-not-drawn"));
    }

    // 4rtofl/Gasho.Epic#1751, 完了の条件 3: while the session waits for an answer, the activity says 確認待ち, and nothing
    // turns; with the steps of set_steps, they say it.
    #[test]
    fn while_an_answer_is_waited_for_the_activity_says_so() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("waiting", false, false), conversation(false));
        assert!(drawn(cx, "activity-asking"));
        assert!(!drawn(cx, "activity-running"));
        let ids = moving(&root, cx);
        assert!(ids.is_empty(), "nothing turns: {ids:?}");

        change(&root, cx, session("busy", false, false), conversation(false));
        assert!(!drawn(cx, "activity-asking"));
        assert!(drawn(cx, "activity-running"));

        change_steps(&root, cx, session("waiting", false, false), working());
        assert!(drawn(cx, "work-steps") && drawn(cx, "activity-asking"));
        change_steps(&root, cx, session("busy", false, false), working());
        assert!(drawn(cx, "work-steps") && !drawn(cx, "activity-asking"));
    }

    // `AIAgentActivity peek={2}`: the latest two steps, under a line that shows the ones before and takes them away.
    // The call of `gasho-daemon session wait` is not one of them.
    #[test]
    fn the_line_over_the_latest_steps_shows_the_ones_before_and_takes_them_away() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), conversation(false));
        click(cx, "activity-peek");
        redraw(&root, cx);
        assert_eq!(state(&root, cx), (true, false));
        click(cx, "activity-peek");
        redraw(&root, cx);
        assert_eq!(state(&root, cx), (false, false));

        let mut app = TestAppContext::single();
        let two = json!([
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "調べます。"},
                {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
            ]}
        ]);
        let (_, cx) = window(&mut app, session("busy", false, false), two);
        assert!(drawn(cx, "activity-step"));
        assert!(!drawn(cx, "activity-peek"), "no step before the latest two");
    }

    // `BackgroundList` and `useBackgroundInConversation`: the work in the background shows in the latest turn, while
    // Claude works and in its card once it is done, and the list over the message box and its button do not.
    #[test]
    fn the_work_in_the_background_shows_in_the_latest_turn_in_place_of_over_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, true), conversation(false));
        let list = cx.debug_bounds("background-list").expect("in what Claude does");
        let turn = cx.debug_bounds("working-turn").expect("what Claude does");
        assert!(turn.contains(&list.center()));
        assert!(!drawn(cx, "background-tasks"));
        assert!(!drawn(cx, "toggle-background"));
        assert!(moving(&root, cx).iter().any(|id| id == "background-list-ping-0"));

        change(&root, cx, session("idle", false, true), conversation(false));
        let list = cx.debug_bounds("background-list").expect("in its card");
        let card = cx.debug_bounds("reply-card").expect("its card");
        assert!(card.contains(&list.center()));
        assert!(!drawn(cx, "background-tasks"));
    }

    // `motion-reduce:animate-none` on the spinner and on the dot of 「実行中」, and `motion-reduce:hidden` on the ping
    // (still under the dot, it does not show).
    #[test]
    fn where_the_os_asks_for_less_motion_the_spinner_the_running_dot_and_the_ping_stand_still() {
        for (reduce, moving) in [(true, 0), (false, 3)] {
            let mut app = TestAppContext::single();
            app.update(|cx| anim::set_motion_reduced(cx, reduce));
            let (root, cx) = window(&mut app, session("busy", false, true), conversation(false));
            let layer = root.read_with(cx, |root, _| root.parts.over_conversation.entity_id());
            let before = anim::moving::times(layer);
            cx.update(|_, cx| cx.notify(layer));
            assert_eq!(anim::moving::times(layer) - before, moving, "reduced: {reduce}");
        }
    }

    fn said(uuid: &str, role: &str, text: &str) -> Value {
        json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
    }

    fn bash(uuid: &str, id: &str, command: &str) -> Value {
        json!({"uuid": uuid, "role": "assistant", "blocks": [
            {"type": "tool_use", "id": id, "name": "Bash", "input": json!({"command": command}).to_string()}
        ]})
    }

    fn set_steps(uuid: &str, id: &str, steps: &[(&str, &str)]) -> Value {
        let steps: Vec<Value> = steps
            .iter()
            .map(|(title, status)| json!({"title": title, "status": status}))
            .collect();
        json!({"uuid": uuid, "role": "assistant", "blocks": [
            {"type": "tool_use", "id": id, "name": "mcp__gasho__set_steps", "input": json!({"steps": steps}).to_string()}
        ]})
    }

    fn result(uuid: &str, id: &str, error: bool) -> Value {
        json!({"uuid": uuid, "role": "user", "blocks": [
            {"type": "tool_result", "toolUseId": id, "content": if error { "error TS1109" } else { "ok" }, "isError": error}
        ]})
    }

    /// gasho-web's `working`: Claude fetched, wrote its steps, read, moved to the next step, whose typecheck failed, and
    /// runs the tests.
    fn working() -> Vec<Value> {
        vec![
            said("u1", "user", "Stepper を入れて"),
            bash("a0", "c0", "git fetch"),
            result("r0", "c0", false),
            set_steps(
                "s1",
                "s1",
                &[("読む", "in_progress"), ("書く", "pending"), ("確かめる", "pending")],
            ),
            result("rs1", "s1", false),
            json!({"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "c1", "name": "Read", "input": "{\"file_path\":\"src/transcript.tsx\"}"}
            ]}),
            result("r1", "c1", false),
            set_steps(
                "s2",
                "s2",
                &[("読む", "completed"), ("書く", "in_progress"), ("確かめる", "pending")],
            ),
            result("rs2", "s2", false),
            bash("a2", "c2", "npm run typecheck"),
            result("r2", "c2", true),
            bash("a3", "c3", "npm test"),
        ]
    }

    fn change_steps(root: &Entity<Root>, cx: &mut VisualTestContext, session: Value, entries: Vec<Value>) {
        root.update(cx, |root, _| set_with(root, session, Value::Array(entries)));
        redraw(root, cx);
    }

    fn work_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
        root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            let states = detail.reply_cards.states.borrow();
            let mut open: Vec<String> = states
                .get("0")
                .map_or_else(Vec::new, |s| s.stepper.open.iter().cloned().collect());
            open.sort();
            open
        })
    }

    // gasho-web's `WorkStepsView`: with set_steps in the turn, what Claude does is its steps on the Stepper, done, now
    // and to come, the errors of their calls counted, in place of the activity and of 「いまの様子」.
    #[test]
    fn with_set_steps_in_the_turn_what_claude_does_is_its_steps_on_the_stepper() {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session("busy", false, false), Value::Array(working()));
        assert!(drawn(cx, "work-steps"));
        assert!(drawn(cx, "work-steps-errors"));
        assert!(drawn(cx, "step-count"), "the step done says how many calls it made");
        assert!(drawn(cx, "step-now"), "the step now says its latest call");
        assert!(!drawn(cx, "activity"));
        assert!(!drawn(cx, "working-now"), "no 「いまの様子」 while it works");
    }

    // A step's calls are closed at first, and open and close on a press of its row; the step now says the ring, how
    // many and the latest while closed; done, a step stays as it is.
    #[test]
    fn a_step_s_calls_open_and_close_on_a_press_of_its_row() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), Value::Array(working()));
        assert!(!drawn(cx, "work-calls"));
        assert!(drawn(cx, "step-now"));
        assert!(drawn(cx, "progress-ring"), "its latest call runs");
        click(cx, "step-now");
        cx.executor().advance_clock(stepper::closing_time());
        redraw(&root, cx);
        assert_eq!(work_open(&root, cx), ["1:書く"]);
        assert!(drawn(cx, "work-calls"));
        assert!(drawn(cx, "work-call"));
        assert!(!drawn(cx, "step-now"), "open, it has no folded line");

        let mut next = working();
        next.extend([
            result("r3", "c3", false),
            set_steps(
                "s3",
                "s3",
                &[
                    ("読む", "completed"),
                    ("書く", "completed"),
                    ("確かめる", "in_progress"),
                ],
            ),
            result("rs3", "s3", false),
        ]);
        change_steps(&root, cx, session("busy", false, false), next);
        assert_eq!(work_open(&root, cx), ["1:書く"], "done, it stays open");
        assert!(drawn(cx, "work-calls"));
        assert!(!drawn(cx, "step-now"), "the step now has no call yet");
        // Its row, over its calls.
        let calls = cx.debug_bounds("work-calls").expect("open");
        cx.simulate_click(point(calls.left() + px(10.), calls.top() - px(18.)), Modifiers::none());
        cx.run_until_parked();
        cx.executor().advance_clock(stepper::closing_time());
        redraw(&root, cx);
        assert!(work_open(&root, cx).is_empty());
        assert!(!drawn(cx, "work-calls"));
    }

    /// Where Tab goes round the window, of the places that begin with `to`.
    fn tab_through(root: &Entity<Root>, cx: &mut VisualTestContext, to: &str) -> Vec<String> {
        let mut gone = Vec::new();
        for _ in 0..100 {
            tab(root, cx, false);
            let now = at(root, cx);
            if gone.first() == Some(&now) {
                break;
            }
            gone.push(now);
        }
        gone.retain(|at| at.starts_with(to));
        gone
    }

    // gasho-web's `Stepper`: the row of a step that has calls is a `<button>`, and Enter opens them.
    #[test]
    fn tab_comes_to_the_steps_with_calls_and_enter_opens_them() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), Value::Array(working()));
        let steps = tab_through(&root, cx, "step:work-step-");
        assert_eq!(
            steps,
            ["step:work-step-0-0:読む", "step:work-step-0-1:書く"],
            "not the one to come, which has none"
        );
        while at(&root, cx) != steps[1] {
            tab(&root, cx, false);
        }
        assert!(work_open(&root, cx).is_empty());
        press_and_let_go(&root, cx, "enter");
        assert_eq!(work_open(&root, cx), ["1:書く"]);
        assert!(drawn(cx, "work-calls"));
        assert_eq!(at(&root, cx), steps[1], "open, it keeps the focus");
    }

    // gasho-web's `SmoothAccordionItem` is a `<button>`: Tab comes to what the agent wrote while it waits, and Enter
    // unfolds it.
    #[test]
    fn tab_comes_to_what_the_waiting_agent_wrote_and_enter_unfolds_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("idle", true, false), conversation(false));
        assert_eq!(
            tab_through(&root, cx, "session:working-told"),
            ["session:working-told-0"]
        );
        while at(&root, cx) != "session:working-told-0" {
            tab(&root, cx, false);
        }
        press_and_let_go(&root, cx, "enter");
        assert_eq!(state(&root, cx), (false, true), "open");
        press_and_let_go(&root, cx, "enter");
        assert_eq!(state(&root, cx), (false, false), "folded again");
    }

    // The ring shows only while the latest call of the step now runs.
    #[test]
    fn the_ring_shows_only_while_a_call_runs() {
        let mut entries = working();
        entries.push(result("r3", "c3", false));
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session("busy", false, false), Value::Array(entries));
        assert!(drawn(cx, "step-now"));
        assert!(!drawn(cx, "progress-ring"));
    }

    // While Claude waits, 「いまの様子」 shows over the Stepper.
    #[test]
    fn while_claude_waits_what_it_waits_for_shows_over_the_stepper() {
        let mut entries = working();
        entries.extend([
            result("r3", "c3", false),
            bash("aw", "w1", "gasho-daemon session wait --for 'CI' --then '報告'"),
            result("rw", "w1", false),
        ]);
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session("idle", true, false), Value::Array(entries));
        let note = cx.debug_bounds("working-awaiting").expect("「いまの様子」");
        assert!(note.bottom() < cx.debug_bounds("work-steps").expect("the steps").top());
    }

    // A turn after a wait goes on with the steps of the turn before, until it sets its own; not when every step of
    // the turn before was done.
    #[test]
    fn a_turn_after_a_wait_goes_on_with_the_steps_of_the_turn_before() {
        let before = vec![
            said("u1", "user", "出して"),
            set_steps(
                "s1",
                "s1",
                &[
                    ("PR を出す", "completed"),
                    ("CI を待つ", "in_progress"),
                    ("報告する", "pending"),
                ],
            ),
            result("rs1", "s1", false),
            bash("a1", "c1", "gh run watch"),
            result("r1", "c1", false),
            bash("aw", "w1", "gasho-daemon session wait --for CI --then 報告"),
            result("rw", "w1", false),
        ];
        let mut after = before.clone();
        after.extend([said("u2", "user", "CI が終わりました"), bash("a2", "c2", "gh run view")]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("busy", false, false), Value::Array(after));
        assert!(drawn(cx, "work-steps"));
        // Its calls are those of the turn before and its own, the latest of them running.
        click(cx, "step-now");
        cx.executor().advance_clock(stepper::closing_time());
        redraw(&root, cx);
        assert!(drawn(cx, "work-call"));

        let done = vec![
            said("u1", "user", "出して"),
            set_steps("s1", "s1", &[("PR を出す", "completed")]),
            result("rs1", "s1", false),
            bash("aw", "w1", "gasho-daemon session wait --for CI --then 報告"),
            result("rw", "w1", false),
            said("u2", "user", "次"),
            bash("a2", "c2", "ls"),
        ];
        change_steps(&root, cx, session("busy", false, false), done);
        assert!(!drawn(cx, "work-steps"));
        assert!(drawn(cx, "activity"));
    }

    // A turn with no set_steps shows the activity.
    #[test]
    fn with_no_set_steps_the_activity_shows() {
        let plain = json!([said("u1", "user", "テスト"), bash("a1", "c1", "npm test")]);
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session("busy", false, false), plain);
        assert!(drawn(cx, "activity"));
        assert!(!drawn(cx, "work-steps"));
    }

    // `useStopTasks`: what a stop said is under the list, red when it failed, until a stop starts again or nothing
    // runs.
    #[test]
    fn what_a_stop_said_is_under_the_list_until_nothing_runs() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session("idle", false, true), conversation(false));
        let result = |request: &str, result: Value| {
            hub_event(json!({"type": "command.result", "requestId": request, "machine": "m1", "result": result}))
        };
        let said = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                (root.detail_ref().expect("the session is open").stop_said.clone())
                    .map(|(said, error)| (said.to_string(), error))
            })
        };
        for (answer, told) in [
            (json!({"ok": false}), Some(("止められませんでした。", true))),
            (json!({"ok": false, "error": "理由"}), Some(("理由", true))),
            (json!({"ok": true, "warning": "注意"}), Some(("注意", false))),
            (json!({"ok": true}), None),
        ] {
            root.update(cx, |root, cx| {
                root.detail_mut().expect("the session is open").stopping = Some(("r1".into(), Some("b1".into())));
                root.ws_event(result("r1", answer.clone()), cx);
            });
            redraw(&root, cx);
            let told = told.map(|(said, error)| (said.to_owned(), error));
            assert_eq!(said(&root, cx), told, "{answer}");
            assert_eq!(drawn(cx, "background-list-said"), told.is_some(), "{answer}");
        }

        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").stopping = Some(("r2".into(), None));
            root.ws_event(result("r2", json!({"ok": false, "error": "理由"})), cx);
            root.ws_event(
                hub_event(json!({"type": "machine", "machine": {
                    "id": "m1", "name": "box", "connected": true, "sessions": [session("idle", false, false)]
                }})),
                cx,
            );
        });
        redraw(&root, cx);
        assert_eq!(said(&root, cx), None, "nothing runs");
        assert!(!drawn(cx, "background-list"));
    }
}
