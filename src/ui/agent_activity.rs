// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! easyui's AI Agent Activity, as gasho-web's `components/ui/ai-agent-activity.tsx` draws it: what an agent does in a
//! turn, its steps oldest first on a timeline (4rtofl/Gasho.Epic#471). While the agent works on a turn
//! (4rtofl/Gasho.Epic#548), it sits in the conversation itself with no frame (`bare`), and does not open: it shows its
//! latest steps, the ones before above them on a press (`peek`, 4rtofl/Gasho.Epic#655). Its header says how the steps
//! go; a step opens on its labelled parts (what went in, what came out), its height and opacity by the activity's
//! spring, and its chevron turns by it; where the OS asks for less motion, at once.
//!
//! What it holds is told by [`Activity`]; whether it is open, which steps are, and whether the earlier ones show, is
//! kept by the card it is in ([`super::reply_card`]), which its presses go to.

use crate::ui::theme::rgb;
use std::cell::Cell;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, Transformation, div, prelude::*, px, radians, rgba};

use super::Root;
use super::anim::{
    self, GroupHoverExt, HoverColorsExt, Slots, Timing, TransitionExt, mix_oklab, motion_reduced, part_height,
};
use super::detail::{chat_px, fold_text, place, tool_label};
use super::fonts::mono_text;
use super::icons::icon;
use super::theme::*;

/// `SPRING_PHYSICS`: how the timeline and a step's parts open and close, and how the chevrons turn.
pub(super) const SPRING: Spring = Spring::new(300., 32., 0.6);

/// How a step went (`ActivityStatus`): one running, done, failed, or one that will not get its result
/// (`cancelled`, 「結果なし」).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
    Running,
    Success,
    Error,
    Cancelled,
}

/// What a step says on its line.
#[derive(Clone)]
pub(super) enum Title {
    /// The first line of what the agent said on the way.
    Said(String),
    /// A tool call: the tool and what it worked on (`ToolLabel`).
    Call { name: String, summary: String },
    /// A skill run: 「スキル」 and the skill with its arguments.
    Skill(String),
}

/// A labelled part of what a step shows open (`AgentActivityDetail`): its input, its result.
pub(super) struct Part {
    pub(super) label: String,
    pub(super) text: String,
    pub(super) error: bool,
}

/// A step of the timeline (`AgentActivityItemData`). Each has parts to show: `parts` are what they say, made only
/// while the step is open or closing.
pub(super) struct Step {
    /// What it is known by in the activity, which keeps whether it is open.
    pub(super) key: String,
    pub(super) status: Status,
    pub(super) title: Title,
    pub(super) open: bool,
    pub(super) parts: Option<Vec<Part>>,
}

/// How an activity is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// With no frame, in the conversation while the agent works (`bare`, `peek`, `title="Activity"`): its header does
    /// not open it; the timeline shows its latest steps, and the ones before too once `all` (「ほか N 件の作業」 was
    /// pressed). `waiting`: the agent said it waits to go on, which the header says when nothing runs (`statusLabel`).
    Peek { all: bool, waiting: bool },
}

/// How many of the latest steps an activity that peeks shows (`peek={2}`).
pub(super) const PEEK: usize = 2;

/// An activity, as its card holds it (`AIAgentActivity`).
pub(super) struct Activity {
    pub(super) look: Look,
    /// What its presses and its elements are known by: its card's key.
    pub(super) key: String,
    /// The steps the timeline shows, while it is drawn: all but the `hidden` earliest.
    pub(super) steps: Vec<Step>,
    /// How many steps it has.
    pub(super) total: usize,
    /// How many of its steps are done, and how many failed.
    pub(super) done: usize,
    pub(super) errors: usize,
    /// The agent works on the turn (`isRunning`).
    pub(super) running: bool,
    /// How many of the earliest steps are not shown, for a button that shows them (`limit`); peeking, how many there
    /// are before the latest, shown or not.
    pub(super) hidden: usize,
    /// The window is at least 640px wide (`sm:`): the header has a dot between its title and how the steps went.
    pub(super) wide: bool,
    pub(super) scale: f32,
}

/// `border-border/60`: the line under an open header, the timeline's line and the edge of a step's parts.
fn line() -> gpui::Rgba {
    rgba(0xffffff0f)
}

/// `timing`, or at once where the OS asks for less motion (`reduce ? { duration: 0 } : SPRING_PHYSICS`).
fn spring_or_at_once(reduced: bool) -> Timing {
    if reduced {
        Timing::Tween(Tween::TRANSITION.lasting(0))
    } else {
        Timing::Spring(SPRING)
    }
}

/// The activity, with no frame (`bare`): its header and the timeline.
pub(super) fn render(activity: Activity, layer: Option<&Slots>, cx: &Context<Root>) -> AnyElement {
    let reduced = motion_reduced(cx);
    let header = header(&activity, layer);
    div()
        .debug_selector(|| "activity".into())
        .w_full()
        .flex()
        .flex_col()
        .child(header)
        .child(timeline(&activity, layer, reduced, cx))
        .into_any_element()
}

/// The header (`AgentActivityHeader`), peeking: its title and how the steps go only (`toggles={false}`).
fn header(activity: &Activity, layer: Option<&Slots>) -> Div {
    let key = activity.key.clone();
    let (done, errors) = (activity.done, activity.errors);
    let scale = activity.scale;
    let waiting = matches!(activity.look, Look::Peek { waiting: true, .. });
    let status = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .tw_text_xs_by(scale)
        .text_color(MUTED_FG())
        .tabular_nums()
        .child(if activity.running {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_color(FOREGROUND())
                .child(place(
                    anim::pulse(SharedString::from(format!("activity-running-{key}")), 1., || {
                        div().size(px(6.)).rounded_full().bg(rgb(EMERALD))
                    })
                    // `motion-reduce:animate-none`.
                    .reduced_to(0.),
                    layer,
                ))
                .child("実行中")
        } else if waiting {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_color(FOREGROUND())
                .child(div().size(px(6.)).rounded_full().bg(rgb(SKY_400)))
                .child("待機中")
        } else {
            div().child(format!("{} 件中 {done} 件完了", activity.total))
        })
        .when(errors > 0, |b| {
            b.child(div().text_color(DESTRUCTIVE()).child(format!("エラー {errors} 件")))
        });
    let title = div()
        .min_w_0()
        .truncate()
        .text_size(chat_px(13., scale))
        .font_weight(FontWeight::MEDIUM)
        .text_color(FOREGROUND())
        .child("Activity");
    // `hidden sm:inline-block`.
    let dot = activity
        .wide
        .then(|| div().flex_none().size(px(4.)).rounded_full().bg(border()));
    let label = [Some(title), dot, Some(status)].into_iter().flatten();
    let row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(12.))
        .gap_y(px(4.))
        .py(px(8.));
    // `border-b-0 px-0`.
    row.child(
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h(px(32.))
            .items_center()
            .gap_2()
            .children(label),
    )
}

/// The timeline (`AgentActivityTimeline` with `limit`): its latest steps, under a button for the ones before; or that
/// nothing was done yet. Peeking (`peek`, `pt-1 px-0`), under a line that shows the ones before and takes them away.
fn timeline(activity: &Activity, layer: Option<&Slots>, reduced: bool, cx: &Context<Root>) -> AnyElement {
    let scale = activity.scale;
    let column = div().pt_1().w_full().flex().flex_col().pb(px(4.));
    if activity.total == 0 {
        return column
            .child(
                div()
                    .py(px(24.))
                    .text_center()
                    .tw_text_xs_by(scale)
                    .text_color(MUTED_FG())
                    .child("まだ何もしていません"),
            )
            .into_any_element();
    }
    let shown = &activity.steps;
    let key = activity.key.clone();
    let Look::Peek { all, .. } = activity.look;
    let count = shown.len();
    column
        .children((activity.hidden > 0).then(|| peek_line(&key, activity.hidden, all, scale, cx)))
        .children(shown.iter().enumerate().map(|(i, step)| {
            div()
                .when(i > 0, |b| b.mt_1())
                .child(item(&key, step, i + 1 == count, layer, reduced, scale, cx))
        }))
        .into_any_element()
}

/// The line over the steps of an activity that peeks: 「ほか N 件の作業」 under ⋮, which shows the `before` steps before
/// the latest; once they show, 「たたむ」 under a chevron, which takes them away (`mb-1 min-h-8 gap-2.5 text-xs`). It stays
/// where it is, over the steps.
fn peek_line(key: &str, before: usize, all: bool, scale: f32, cx: &Context<Root>) -> impl IntoElement {
    let toggle = key.to_owned();
    // Its own `mb-1`, in place of the `space-y-1` under it (Tailwind 4 gives that zero specificity).
    div().flex().mb_1().child(
        div()
            .id(SharedString::from(format!("activity-peek-{key}")))
            .debug_selector(|| "activity-peek".into())
            .min_h(px(32.))
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .tw_text_xs_by(scale)
            .text_color(MUTED_FG())
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_peek(&toggle, cx)))
            // `hover:text-foreground`, at once, the chevron's `currentColor` too.
            .child(
                // `w-5 justify-center tracking-[2px]`.
                div().w(px(20.)).flex_none().flex().justify_center().map(|mark| {
                    if all {
                        mark.child(
                            icon("chevron-up", 14., MUTED_FG())
                                .group_hover_now(PEEK_GROUP, |s| s.text_color(FOREGROUND())),
                        )
                    } else {
                        mark.child(div().mr(px(2.)).child("⋮"))
                    }
                }),
            )
            .child(if all {
                "たたむ".to_owned()
            } else {
                format!("ほか {before} 件の作業")
            })
            .hover_group(PEEK_GROUP)
            .hover_now(|s| s.text_color(FOREGROUND())),
    )
}

/// What the line over the steps of an activity that peeks is known by for its pointer.
const PEEK_GROUP: &str = "activity-peek";

/// A step's state, in its circle (`getActivityIcon` in the state indicator), opaque over the line behind it where
/// gasho-web's is.
fn indicator(status: Status, key: &str, layer: Option<&Slots>) -> Div {
    div()
        .mt(px(2.))
        .flex_none()
        .size(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .child(state_circle(status, key, layer))
}

/// A step's state in its circle of 18 (`getActivityIcon`): the one running turns its icon, with a ring outside.
pub(super) fn state_circle(status: Status, key: &str, layer: Option<&Slots>) -> Div {
    let circle = div()
        .size(px(18.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full();
    match status {
        Status::Running => circle
            .relative()
            .border_1()
            .border_color(border())
            .bg(SURFACE())
            // `ring-2 ring-emerald-500/20`: a line outside it, that takes no room.
            .child(
                div()
                    .absolute()
                    .top(px(-3.))
                    .left(px(-3.))
                    .right(px(-3.))
                    .bottom(px(-3.))
                    .rounded_full()
                    .border_2()
                    .border_color(alpha(EMERALD, 0x33)),
            )
            .child(place(
                anim::spinner(
                    SharedString::from(format!("activity-step-running-{key}")),
                    "rotate-cw",
                    12.,
                    FOREGROUND(),
                )
                // `motion-reduce:animate-none`.
                .reduced_to(0.),
                layer,
            )),
        Status::Success => circle
            .bg(alpha(EMERALD, 0x26))
            .child(icon("check-thick", 12., rgb(EMERALD_400))),
        Status::Error => circle
            .bg(alpha(RED_500, 0x33))
            .child(icon("circle-alert", 14., DESTRUCTIVE())),
        Status::Cancelled => circle
            .border_1()
            .border_color(rgba(0xffffff14))
            .bg(SURFACE())
            .child(icon("pause", 12., MUTED_FG())),
    }
}

/// What a step's state is called (`STATUS_LABELS`), as its circle's `title` says.
fn status_label(status: Status) -> &'static str {
    match status {
        Status::Running => "実行中",
        Status::Success => "成功",
        Status::Error => "エラー",
        Status::Cancelled => "結果なし",
    }
}

/// A step's title, `along` of the way from rest to under the pointer: one running is in the text's color and of
/// medium weight; the others are at 85% of it, and in it under the pointer (`group-hover/row:text-foreground`).
fn title(title: &Title, running: bool, along: f32, scale: f32) -> Div {
    let color = if running {
        FOREGROUND().into()
    } else {
        mix_oklab(alpha(FOREGROUND(), 0xd9).into(), FOREGROUND().into(), along)
    };
    let row = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap_2()
        .text_size(chat_px(13., scale))
        .font_weight(if running {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(color);
    match title {
        Title::Said(said) => row.child(div().min_w_0().truncate().child(clip(said, 200))),
        Title::Call { name, summary } => row.children(tool_label(name, summary)),
        Title::Skill(line) => row
            .child(div().flex_none().text_color(MUTED_FG()).child("スキル"))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_family(MONO)
                    .child(mono_text(clip(line, 200))),
            ),
    }
}

/// A step (`AgentActivityItem`): its state on the timeline's line, and its title, which opens and closes its parts.
fn item(
    activity: &str,
    step: &Step,
    last: bool,
    layer: Option<&Slots>,
    reduced: bool,
    scale: f32,
    cx: &Context<Root>,
) -> Div {
    let key = format!("{activity}-{}", step.key);
    let running = step.status == Status::Running;
    let (toggle_activity, toggle_step) = (activity.to_owned(), step.key.clone());
    let chevron_turn = if step.open { 180. } else { 0. };
    let header = div()
        .id(SharedString::from(format!("activity-step-{key}")))
        .debug_selector(|| "activity-step".into())
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| this.toggle_step(&toggle_activity, &toggle_step, cx)))
        .hover_along({
            let key = key.clone();
            let shown = step.title.clone();
            move |row, along| {
                let chevron = mix_oklab(alpha(MUTED_FG(), 0x99).into(), FOREGROUND().into(), along);
                row.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .child(title(&shown, running, along, scale))
                        .child(div().flex().flex_none().items_center().gap_2().child(
                            icon("chevron-down", 14., chevron).with_transition(
                                SharedString::from(format!("activity-step-chevron-{key}")),
                                chevron_turn,
                                spring_or_at_once(reduced),
                                |chevron, degrees| {
                                    chevron.with_transformation(Transformation::rotate(radians(degrees.to_radians())))
                                },
                            ),
                        )),
                )
            }
        });
    let parts = Cell::new(step.parts.as_ref().map(|parts| step_parts(&key, parts, scale)));
    let drawer = div().flex().flex_col().with_transition(
        SharedString::from(format!("activity-step-open-{key}")),
        if step.open { 1. } else { 0. },
        spring_or_at_once(reduced),
        move |fold, part| {
            let Some(parts) = parts.take().filter(|_| part > 0.) else {
                return fold;
            };
            // `mt-2` stays while it is drawn, outside what opens.
            fold.mt_2().opacity(part).child(part_height("height", part, parts))
        },
    );
    div()
        .relative()
        .flex()
        .items_start()
        .gap(px(10.))
        // `absolute top-6 bottom-[-8px] left-[9.5px] w-px`.
        .when(!last, |b| {
            b.child(
                div()
                    .absolute()
                    .top(px(24.))
                    .bottom(px(-8.))
                    .left(px(9.5))
                    .w(px(1.))
                    .bg(line()),
            )
        })
        .child(
            div()
                .id(SharedString::from(format!("activity-state-{key}")))
                .flex_none()
                .tooltip(super::tooltip::text(status_label(step.status)))
                .child(indicator(step.status, &key, layer)),
        )
        .child(div().flex_1().min_w_0().pb(px(12.)).child(header).child(drawer))
}

/// A step's parts (`space-y-2.5 border-l border-border/60 pt-1 pl-3 text-xs`): each a label over its text, which
/// scrolls in its own box past 320px.
fn step_parts(key: &str, parts: &[Part], scale: f32) -> Div {
    div()
        .debug_selector(|| "activity-parts".into())
        .flex()
        .flex_col()
        .gap(px(10.))
        .border_l_1()
        .border_color(line())
        .pt_1()
        .pl_3()
        .tw_text_xs_by(scale)
        .children(parts.iter().enumerate().map(|(i, part)| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(chat_px(10.5, scale))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(if part.error { DESTRUCTIVE() } else { MUTED_FG() }))
                        .child(part.label.clone()),
                )
                .child(
                    fold_text(format!("activity-part-{key}-{i}"), &part.text, scale)
                        .p(px(10.))
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(rgba(0xffffff0a))
                        .bg(alpha(SURFACE_RAISED(), 0x80)),
                )
        }))
}
