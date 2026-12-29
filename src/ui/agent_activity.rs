// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! What an agent does in a turn, its steps oldest first on a timeline: egpui's `AIAgentActivity`, as gasho-web's
//! `components/ui/ai-agent-activity.tsx` draws it (4rtofl/Gasho.Epic#471). While the agent works on a turn
//! (4rtofl/Gasho.Epic#548), it sits in the conversation itself with no frame (`bare`), and does not open: it shows its
//! latest steps, the ones before above them on a press (`peek`, 4rtofl/Gasho.Epic#655). Here are how the steps go in
//! its header, the line over them, what their lines and their parts say, and what turns while one runs.
//!
//! What it holds is told by [`Activity`]; whether it is open, which steps are, and whether the earlier ones show, is
//! kept by the card it is in ([`super::reply_card`]), which its presses go to.

use crate::ui::theme::{HIGHLIGHT, alpha, overlay, rgb};
use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

use egpui::{
    AIAgentActivity, AIAgentActivityColors, AIAgentActivityVariant, ActivityStatus, AgentActivityDetails,
    AgentActivityIndicator, AgentActivityItemData,
};
use gasho_gpui::i18n;
use gasho_gpui::motion::Spring;
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px};

use super::anim::{self, GroupHoverExt, HoverColorsExt, Slots, motion_reduced};
use super::conversation_pick::TextPicks;
use super::detail::{chat_px, fold_text, place, tool_label};
use super::focus_ring::FocusRingExt;
use super::fonts::mono_text;
use super::icons::icon;
use super::tab_stops::{BUTTON_KEYS, Stop, Stops, act};
use super::theme::*;
use super::{Root, trial};

/// The spring by which a step's parts open and close (egpui's own, `SPRING_PHYSICS`): how long a card keeps the parts of
/// a step that closes.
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
    /// `asking`: the session waits for an answer, which the header says before anything else, and what runs stands
    /// still.
    Peek { all: bool, waiting: bool, asking: bool },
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
    /// Where the text of its steps' parts is picked from.
    pub(super) picks: TextPicks,
}

/// `border-border/60`: the timeline's line and the edge of a step's parts.
fn line() -> gpui::Rgba {
    border_60()
}

/// The activity, with no frame (`bare`): its header and the timeline. The header does not open (`toggles={false}`).
/// Tab comes to each step (`role="button"` with `tabIndex={0}`), marked among the `marks` of the conversation, and to
/// the line over them, among its `stops`.
pub(super) fn render(
    activity: Activity,
    (stops, marks, layer): (&Stops, &Stops, Option<&Slots>),
    cx: &Context<Root>,
) -> AnyElement {
    let reduced = motion_reduced(cx);
    let scale = activity.scale;
    let status = header_status(&activity, layer);
    let Look::Peek { all, asking, .. } = activity.look;
    let before = (activity.hidden > 0).then(|| {
        let stop = stops.stop(format!("activity-peek-{}", activity.key), cx);
        peek_line((&activity.key, &stop), activity.hidden, all, scale, cx)
    });
    // egpui's steps take the focus themselves: each is marked inside it, for Tab to bring it into view.
    let marks: HashMap<SharedString, Stop> = (activity.steps.iter())
        .map(|step| {
            let id = format!("activity-step-{}-{}", activity.key, step.key);
            (step.key.clone().into(), marks.stop(id, cx))
        })
        .collect();
    let items: Vec<AgentActivityItemData> = activity
        .steps
        .iter()
        // Its title is drawn below; each step opens.
        .map(|step| {
            AgentActivityItemData::new(step.key.clone(), "", activity_status(step.status))
                .details(AgentActivityDetails::new())
        })
        .collect();
    let open: Vec<SharedString> = (activity.steps.iter().filter(|step| step.open))
        .map(|step| step.key.clone().into())
        .collect();
    let steps: HashMap<SharedString, Step> = (activity.steps.into_iter())
        .map(|step| (step.key.clone().into(), step))
        .collect();
    let steps = Rc::new(steps);
    let (titles, parts) = (steps.clone(), steps);
    let key = activity.key;
    let (parts_key, spinner_key, toggled) = (key.clone(), key.clone(), key.clone());
    let root = cx.weak_entity();
    let at = trial::Conversation::now();
    let layer = layer.cloned();
    let picks = activity.picks;
    let mut timeline = AIAgentActivity::new(SharedString::from(format!("activity-{key}")))
        .variant(AIAgentActivityVariant::Bare)
        .activities(items)
        .is_running(activity.running)
        .focusable(true)
        .separator(activity.wide)
        .header_status(status)
        .empty_text(i18n::text("turns-activity-empty"))
        .expanded_ids(open)
        .on_toggle(move |step, _, cx| {
            // The card is gone with the window: nothing to open.
            root.update(cx, |root, cx| at.on(root, |root| root.toggle_step(&toggled, step, cx)))
                .ok();
        })
        // 2px past egpui's 12px gap to the chevron, which leaves gasho-web's 10px.
        .title_element(move |step, _, _| {
            let mark = marks.get(step)?;
            let step = titles.get(step)?;
            Some(
                mark.drawn(div().id(SharedString::from(format!("activity-title-{}", step.key))))
                    .relative()
                    .mr(px(-2.))
                    .child(title(&step.title))
                    .child(mark.mark(SharedString::from(format!("activity-mark-{}", step.key))))
                    .into_any_element(),
            )
        })
        .detail_element(move |step, _, _| {
            let parts = parts.get(step)?.parts.as_ref()?;
            Some(step_parts(&format!("{parts_key}-{step}"), parts, &picks, scale).into_any_element())
        })
        .spinner(move |step, _, _| {
            let id = SharedString::from(format!("activity-step-running-{spinner_key}-{step}"));
            running_mark(id, asking, layer.as_ref())
        })
        .status_tooltip(move |status, window, cx| super::tooltip::text(status_label(status, asking))(window, cx))
        .animated(!reduced)
        .metrics(move |m| {
            m.title_size = 13. * scale;
            // The page's line height, 1.8, which a step's title takes from around it.
            m.title_line_height = 13. * 1.8 * scale;
            m.title_tracking = 0.;
            m.empty_text_size = 12. * scale;
        })
        .colors(colors);
    if let Some(before) = before {
        timeline = timeline.before_items(before);
    }
    div()
        .debug_selector(|| "activity".into())
        .w_full()
        .child(timeline)
        .into_any_element()
}

/// That the session waits for an answer, in an activity: a still dot and 「確認待ち」, in amber.
pub(super) fn asking_label() -> Div {
    div()
        .debug_selector(|| "activity-asking".into())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(AMBER_400))
        .child(div().size(px(6.)).rounded_full().bg(rgb(AMBER_400)))
        .child(i18n::text("turns-step-asking"))
}

/// How the steps go, beside the header's title: the session waits for an answer, one runs, the agent waits, or how many
/// are done; and how many failed.
fn header_status(activity: &Activity, layer: Option<&Slots>) -> Div {
    let key = &activity.key;
    let (done, errors) = (activity.done, activity.errors);
    let scale = activity.scale;
    let Look::Peek { waiting, asking, .. } = activity.look;
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .tw_text_xs_by(scale)
        .text_color(MUTED_FG())
        .tabular_nums()
        .child(if asking {
            asking_label()
        } else if activity.running {
            div()
                .debug_selector(|| "activity-running".into())
                .flex()
                .items_center()
                .gap(px(6.))
                .text_color(FOREGROUND())
                .child(place(
                    anim::pulse(SharedString::from(format!("activity-running-{key}")), 1., || {
                        div().size(px(6.)).rounded_full().bg(rgb(EMERALD))
                    })
                    .reduced_to(0.),
                    layer,
                ))
                .child(i18n::text("turns-step-running"))
        } else if waiting {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_color(FOREGROUND())
                .child(div().size(px(6.)).rounded_full().bg(rgb(SKY_400)))
                .child(i18n::text("turns-activity-waiting"))
        } else {
            div().child(i18n::text_with(
                "turns-steps-done",
                [("count", i18n::plain(activity.total)), ("done", i18n::plain(done))],
            ))
        })
        .when(errors > 0, |b| {
            let errors = i18n::text_with("turns-step-errors", [("count", i18n::plain(errors))]);
            b.child(div().text_color(DESTRUCTIVE()).child(errors))
        })
}

/// The line over the steps of an activity that peeks: 「ほか N 件の作業」 under ⋮, which shows the `before` steps before
/// the latest; once they show, 「たたむ」 under a chevron, which takes them away (`min-h-8 gap-2.5 text-xs`). It stays
/// where it is, over the steps.
fn peek_line((key, stop): (&str, &Stop), before: usize, all: bool, scale: f32, cx: &Context<Root>) -> Div {
    let toggle = key.to_owned();
    div().flex().child(
        stop.presses(
            div().id(SharedString::from(format!("activity-peek-{key}"))),
            BUTTON_KEYS,
            act(cx, move |this, _, cx| this.toggle_peek(&toggle, cx)),
        )
        .debug_selector(|| "activity-peek".into())
        .min_h(px(32.))
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .tw_text_xs_by(scale)
        .text_color(MUTED_FG())
        // `hover:text-foreground`, at once, the chevron's `currentColor` too.
        .child(
            // `w-5 justify-center tracking-[2px]`.
            div().w(px(20.)).flex_none().flex().justify_center().map(|mark| {
                if all {
                    mark.child(
                        icon("chevron-up", 14., MUTED_FG()).group_hover_now(PEEK_GROUP, |s| s.text_color(FOREGROUND())),
                    )
                } else {
                    mark.child(div().mr(px(2.)).child("⋮"))
                }
            }),
        )
        .child(if all {
            i18n::text("turns-activity-less")
        } else {
            i18n::text_with("turns-activity-more", [("count", i18n::plain(before))]).into()
        })
        .hover_group(PEEK_GROUP)
        .hover_now(|s| s.text_color(FOREGROUND()))
        // A `<button>` with the browser's ring.
        .focus_ring(Some(&stop.focus))
        .button_outline(),
    )
}

/// What the line over the steps of an activity that peeks is known by for its pointer.
const PEEK_GROUP: &str = "activity-peek";

/// egpui's colors in Gasho's theme: the timeline's, and those of the circle a step's state is in.
fn colors(c: &mut AIAgentActivityColors) {
    c.separator = border().into();
    c.line = line().into();
    c.muted = MUTED_FG().into();
    c.title = FOREGROUND().into();
    c.item_title = alpha(FOREGROUND(), 0xd9).into();
    c.item_title_hover = FOREGROUND().into();
    c.mark_background = SURFACE().into();
    c.mark_border = border().into();
    c.running_ring = alpha(EMERALD, 0x33).into();
    c.success = rgb(EMERALD_400).into();
    c.success_background = alpha(EMERALD, 0x26).into();
    c.error = DESTRUCTIVE().into();
    c.error_background = alpha(RED_500, 0x33).into();
    c.cancelled_border = overlay(0x14).into();
    c.chevron = alpha(MUTED_FG(), 0x99).into();
    c.chevron_hover = FOREGROUND().into();
}

/// What is in the circle of a step under way: it turns, and stands still while the session waits for an answer
/// (`asking`).
fn running_mark(id: SharedString, asking: bool, layer: Option<&Slots>) -> AnyElement {
    if asking {
        return icon("pause", 12., rgb(AMBER_400)).into_any_element();
    }
    place(anim::spinner(id, "rotate-cw", 12., FOREGROUND()).reduced_to(0.), layer)
}

/// A step's state in its circle of 18, as a row of a call shows it: the one running turns its icon, with a ring
/// outside ([`running_mark`]).
pub(super) fn state_circle(status: Status, key: &str, asking: bool, layer: Option<&Slots>) -> AgentActivityIndicator {
    let id = SharedString::from(format!("activity-step-running-{key}"));
    let circle = AgentActivityIndicator::new(id.clone(), activity_status(status))
        .variant(AIAgentActivityVariant::Bare)
        .colors(colors);
    if status == Status::Running {
        circle.spinner(running_mark(id, asking, layer))
    } else {
        circle
    }
}

fn activity_status(status: Status) -> ActivityStatus {
    match status {
        Status::Running => ActivityStatus::Running,
        Status::Success => ActivityStatus::Success,
        Status::Error => ActivityStatus::Error,
        Status::Cancelled => ActivityStatus::Cancelled,
    }
}

/// What a step's state is called (`STATUS_LABELS`), as its circle's `title` says: one under way waits while the session
/// waits for an answer (`asking`).
fn status_label(status: ActivityStatus, asking: bool) -> Cow<'static, str> {
    i18n::text(match status {
        ActivityStatus::Running if asking => "turns-step-asking",
        ActivityStatus::Running => "turns-step-running",
        ActivityStatus::Success => "turns-step-success",
        ActivityStatus::Error => "turns-step-error",
        _ => "turns-step-no-result",
    })
}

/// What a step's line says, in the weight and color its line has.
fn title(title: &Title) -> Div {
    let row = div()
        .debug_selector(|| "activity-step".into())
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2();
    match title {
        Title::Said(said) => row.child(div().min_w_0().truncate().child(clip(said, 200))),
        Title::Call { name, summary } => row.children(tool_label(name, summary)),
        Title::Skill(line) => row
            .child(
                div()
                    .flex_none()
                    .text_color(MUTED_FG())
                    .child(i18n::text("turns-skill")),
            )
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

/// A step's parts (`space-y-2.5 border-l border-border/60 pt-1 pl-3 text-xs`): each a label over its text, which
/// scrolls in its own box past 320px.
fn step_parts(key: &str, parts: &[Part], picks: &TextPicks, scale: f32) -> Div {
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
                    fold_text(format!("activity-part-{key}-{i}"), &part.text, picks, scale)
                        .p(px(10.))
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(overlay(0x0a))
                        .bg(alpha(HIGHLIGHT(), 0x80)),
                )
        }))
}
