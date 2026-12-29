// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The steps of an agent's work beside its reply's card while it waits to go on (4rtofl/Gasho.Epic#734), as
//! gasho-web's `CardWithSteps` (`components/waiting-steps.tsx`) draws them: the steps it wrote with set_steps, with no
//! frame and no ground of their own. Where the pages' box is wide, at the right of the card, their first line level
//! with the card's header, sticking to the top of the box as it is scrolled; where it is not, a line over the card that
//! opens the list. Under the step now, what the agent waits for and what it does then (`gasho-daemon session wait`).

use crate::ui::theme::rgb;
use crate::ui::touch::ScrollsDown as _;

use gasho_gpui::i18n;
use gasho_gpui::motion::{self, Ping, Tween};
use gasho_gpui::state::SessionAwaiting;
use gasho_gpui::work_steps::{self, StepsProgress, WorkStep, WorkStepStatus};
use gpui::{
    AlignSelf, AnyElement, Context, Display, FlexDirection, FontWeight, Pixels, ScrollHandle, SharedString, Size,
    Style, canvas, div, prelude::*, px, relative,
};

use super::super::anim::{self, Motion, Turn as Chevron};
use super::super::clock::Clock;
use super::super::detail::{COLUMN, chat_px, place};
use super::super::focus_ring::FocusRingExt;
use super::super::icons::icon;
use super::super::scrollbar::{ScrollbarsExt, THICKNESS};
use super::super::sticky::Sticky;
use super::super::tab_stops::{BUTTON_KEYS, act};
use super::super::theme::*;
use super::{Drawn, Root, Turn, WorkCall};

/// The width of the pages' box from which the steps are at the right of the card (`@min-[1000px]/chat`).
const BESIDE_FROM: f32 = 1000.;
/// The steps at the right of the card (`w-[300px]`), and the gap between them (`gap-6`).
const ASIDE: f32 = 300.;
const ASIDE_GAP: f32 = 24.;
/// How far the steps at the right are off the right edge of the pages' box, at the least.
const EDGE: f32 = 16.;
/// A step's mark (`size-5`).
const MARK: f32 = 20.;

/// What the card's header says while the agent waits (`waitingLabel`): 「作業中 · 18:44 から」, from when it said it
/// waits.
pub(super) fn label(awaiting: &SessionAwaiting, clock: &Clock) -> String {
    i18n::text_with("turns-working-since", [("time", clock.time_of_day(awaiting.at).into())])
}

/// How far the card and the steps go out at the right of the column in a pages' box `width` wide
/// (`-mr-[min(324px,calc((100cqw_-_768px)/2_-_16px))]`): by the steps and their gap, as far as there is room for them
/// [`EDGE`] off the box's edge.
fn out_right(width: f32) -> f32 {
    (ASIDE + ASIDE_GAP).min((width - COLUMN) / 2. - EDGE)
}

/// A page's card (`card`) with the steps beside it (`CardWithSteps`): at its right where the pages' box is at least
/// [`BESIDE_FROM`] wide (the card narrows by what the room at the right of the column lacks for them), and the line
/// over the card where it is narrower. The box is as it was laid out in the frame before; laid out at another size,
/// the pages are drawn again for it.
pub(super) fn card_with_steps(
    turn: &Turn<'_>,
    steps: &[WorkStep<WorkCall<'_>>],
    awaiting: &SessionAwaiting,
    card: AnyElement,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let Some(pages) = drawn.pages else {
        return card;
    };
    let key = turn.key.as_str();
    let viewport = pages.scroll.bounds();
    // `100cqw`: less the room it keeps for its scrollbar on each side.
    let width = f32::from(viewport.size.width) - 2. * THICKNESS;
    let row = div().debug_selector(|| "card-with-steps".into()).flex();
    let row = if width >= BESIDE_FROM {
        // `--transcript-height`: the box's height over the message box.
        let room = f32::from(viewport.size.height) - pages.under;
        row.flex_row()
            .items_start()
            .gap(px(ASIDE_GAP))
            .mr(px(-out_right(width)))
            .child(div().flex_1().min_w_0().flex().flex_col().child(card))
            // `sticky top-[calc(20px*var(--chat-scale,1)_-_10px)] w-[300px] shrink-0`, in a column as tall as the
            // card's row.
            .child(Sticky {
                child: aside(key, steps, awaiting, room, drawn, cx).into_any_element(),
                viewport: pages.scroll.clone(),
                top: px(20. * drawn.scale - 10.),
                style: Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.,
                    align_self: Some(AlignSelf::Stretch),
                    ..Style::default()
                },
            })
    } else {
        let open = (drawn.state.states.borrow().get(key)).is_some_and(|state| state.steps_line_open);
        row.flex_col()
            .gap_2()
            .child(line(key, steps, awaiting, open, drawn, cx))
            .child(div().min_w_0().flex().flex_col().child(card))
    };
    row.child(redrawn_when_resized(pages.scroll.clone(), viewport.size, cx))
        .into_any_element()
}

/// Draws the pages again once their box is laid out at another size than `drawn`, the one the steps beside the card
/// were laid out by: its prepaint comes after the box's, which knows its size.
fn redrawn_when_resized(scroll: ScrollHandle, drawn: Size<Pixels>, cx: &Context<Root>) -> impl IntoElement {
    let root = cx.entity().downgrade();
    canvas(
        move |_, _, cx| {
            if scroll.bounds().size != drawn {
                cx.defer(move |cx| {
                    root.update(cx, |root, cx| root.parts.conversation.update(cx, |_, cx| cx.notify()))
                        .ok();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

/// 「4 / 6」 after 「作業工程」 (`Progress`).
fn progress_words(progress: StepsProgress, scale: f32) -> gpui::Div {
    div()
        .debug_selector(|| "waiting-steps-progress".into())
        .text_size(chat_px(12., scale))
        .text_color(MUTED_FG())
        .tabular_nums()
        .child(format!("{} / {}", progress.at, progress.of))
}

/// The steps at the right of the card (`StepsAside`): their heading level with the card's header (24px down, its
/// padding), no taller than `room` (the pages' box over the message box) leaves under the line they stick at, less
/// 40px over where the blur over the message box begins: what does not fit scrolls in the list.
fn aside(
    key: &str,
    steps: &[WorkStep<WorkCall<'_>>],
    awaiting: &SessionAwaiting,
    room: f32,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> gpui::Div {
    let scale = drawn.scale;
    div()
        .debug_selector(|| "waiting-steps-aside".into())
        .w(px(ASIDE))
        .flex()
        .flex_col()
        .pt_6()
        // `max-h-[calc(var(--transcript-height,100dvh)_-_20px*var(--chat-scale,1)_-_30px)]`.
        .max_h(px((room - 20. * scale - 30.).max(0.)))
        .child(
            div()
                .mb(px(2.))
                .flex()
                .flex_none()
                .items_baseline()
                .gap_2()
                .child(
                    div()
                        .debug_selector(|| "waiting-steps-heading".into())
                        .text_size(chat_px(13., scale))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(FOREGROUND())
                        .child(i18n::text("turns-waiting-steps")),
                )
                .child(progress_words(work_steps::steps_progress(steps), scale)),
        )
        // 10px more on every side (and as much less outside it), so that the ring's pulse, twice its size, is not cut.
        .child(
            div()
                .id(SharedString::from(format!("waiting-steps-scroll-{key}")))
                .debug_selector(|| "waiting-steps-scroll".into())
                .mx(px(-10.))
                .mb(px(-10.))
                .min_h_0()
                .overflow_x_hidden()
                .scroll_down()
                .p(px(10.))
                .child(list(key, steps, awaiting, drawn, cx))
                .scrollbars(),
        )
}

/// The steps over the card where the pages' box is narrow (`StepsLine`): a line of the step now and a bar a step, which
/// opens the list (`open`) on a press and closes it on another.
fn line(
    key: &str,
    steps: &[WorkStep<WorkCall<'_>>],
    awaiting: &SessionAwaiting,
    open: bool,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> gpui::Div {
    let scale = drawn.scale;
    let progress = work_steps::steps_progress(steps);
    let now = steps.get(progress.at - 1);
    let name = format!("waiting-steps-line-{key}");
    let stop = drawn.detail.stops.stop(name.clone(), cx);
    let toggle = key.to_owned();
    let chevron = anim::chevron(
        SharedString::from(format!("waiting-steps-chevron-{key}")),
        Chevron::Half,
        open,
        16.,
        MUTED_FG(),
        // `transition-transform motion-reduce:transition-none`.
        if anim::motion_reduced(cx) {
            Tween::TRANSITION.lasting(0)
        } else {
            Tween::TRANSITION
        },
    );
    let button = stop
        .presses(
            div().id(SharedString::from(name)),
            BUTTON_KEYS,
            act(cx, move |this, _, cx| this.toggle_steps_line(&toggle, cx)),
        )
        .debug_selector(|| "waiting-steps-line-button".into())
        .flex()
        .w_full()
        .min_h(px(44.))
        .items_center()
        .gap(px(10.))
        .rounded(px(RADIUS_LG))
        .px(px(2.))
        .py_1()
        .cursor_pointer()
        .child(mark(
            &format!("{key}-line"),
            now.map_or(WorkStepStatus::Pending, |step| step.status),
            drawn,
            cx,
        ))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .child(
                    div()
                        .text_size(chat_px(12., scale))
                        .text_color(MUTED_FG())
                        .tabular_nums()
                        .child(i18n::text_with(
                            "turns-waiting-steps-at",
                            [("step", i18n::plain(progress.at)), ("steps", i18n::plain(progress.of))],
                        )),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(chat_px(13., scale))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(FOREGROUND())
                        .child(now.map(|step| step.title.clone()).unwrap_or_default()),
                ),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .gap(px(3.))
                .children(steps.iter().map(|step| bar(step.status))),
        )
        .child(div().flex_none().child(chevron))
        // `focus-visible:ring-2 focus-visible:ring-ring/50`.
        .focus_ring(Some(&stop.focus));
    div()
        .debug_selector(|| "waiting-steps-line".into())
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(button)
        .when(open, |b| {
            b.child(div().px(px(2.)).pb(px(6.)).child(list(key, steps, awaiting, drawn, cx)))
        })
}

/// A step's bar on the line (`h-1 w-3 rounded-full`): done, now, to come.
fn bar(status: WorkStepStatus) -> gpui::Div {
    let (selector, color) = match status {
        WorkStepStatus::Completed => ("step-bar-completed", MUTED_FG()),
        WorkStepStatus::InProgress => ("step-bar-in_progress", rgb(BLUE_400)),
        WorkStepStatus::Pending => ("step-bar-pending", border()),
    };
    div()
        .debug_selector(move || selector.into())
        .h(px(4.))
        .w(px(12.))
        .rounded_full()
        .bg(color)
}

/// The steps, oldest first (`StepsList`), a line down from each mark to the next, and under the step now what the agent
/// waits for and what it does then.
fn list(
    key: &str,
    steps: &[WorkStep<WorkCall<'_>>],
    awaiting: &SessionAwaiting,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> gpui::Div {
    let scale = drawn.scale;
    let last = steps.len().saturating_sub(1);
    let rows = steps.iter().enumerate().map(|(i, step)| {
        let now = step.status == WorkStepStatus::InProgress;
        // `my-[3px] min-h-3.5 w-0.5 flex-1 rounded-full`, the part under a step done lit. Grown from 14px, not from 0
        // as `flex-1`: taffy leaves `min-h` out of the column's own height, which the row would then take.
        let down = (i < last).then(|| {
            div()
                .my(px(3.))
                .min_h(px(14.))
                .w(px(2.))
                .flex_grow(1.)
                .flex_basis(px(14.))
                .rounded_full()
                .bg(if step.status == WorkStepStatus::Completed {
                    alpha(FOREGROUND(), 0x40)
                } else {
                    border()
                })
        });
        let title = div()
            .text_size(chat_px(13., scale))
            .line_height(px(20.))
            .text_color(if step.status == WorkStepStatus::Pending {
                MUTED_FG()
            } else {
                FOREGROUND()
            })
            .when(now, |b| b.font_weight(FontWeight::SEMIBOLD))
            .child(step.title.clone());
        div()
            .debug_selector(move || format!("waiting-step-{i}"))
            .flex()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .w(px(MARK))
                    .flex_col()
                    .items_center()
                    .child(mark(&format!("{key}-{i}"), step.status, drawn, cx))
                    .children(down),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .flex_col()
                    .when(i < last, |b| b.pb(px(14.)))
                    .child(title)
                    .when(now, |b| b.child(awaited(awaiting, scale))),
            )
    });
    div()
        .debug_selector(|| "waiting-steps-list".into())
        .flex()
        .flex_col()
        .children(rows)
}

/// What the agent waits for and what it does then, under the step now (`data-waiting-for`).
fn awaited(awaiting: &SessionAwaiting, scale: f32) -> gpui::Div {
    // `text-blue-700 dark:text-blue-300`.
    let term = |id: &str| div().text_color(rgb(BLUE_300)).child(i18n::text(id));
    let what = |words: &str| div().text_color(FOREGROUND()).child(words.to_owned());
    div()
        .debug_selector(|| "waiting-for".into())
        .mt_1()
        .flex()
        .flex_col()
        .text_size(chat_px(12., scale))
        .line_height(relative(1.625))
        .child(term("turns-awaiting-what"))
        .child(what(&awaiting.waits_for))
        .child(term("turns-awaiting-then").mt(px(2.)))
        .child(what(&awaiting.then))
}

/// A step's mark (`StepMark`): a check when done, a blue ring that pulses now (still where the OS asks for less motion,
/// `motion-reduce:hidden`), a dashed circle to come. `id`: what its pulse is known by.
fn mark(id: &str, status: WorkStepStatus, drawn: &Drawn<'_>, cx: &Context<Root>) -> AnyElement {
    match status {
        WorkStepStatus::Completed => div()
            .debug_selector(|| "step-mark-completed".into())
            .flex()
            .flex_none()
            .size(px(MARK))
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(alpha(FOREGROUND(), 0x26))
            .child(icon("step-check", 12., FOREGROUND()))
            .into_any_element(),
        WorkStepStatus::InProgress => {
            let mark = div()
                .debug_selector(|| "step-mark-in_progress".into())
                .relative()
                .flex_none()
                .size(px(MARK));
            if anim::motion_reduced(cx) {
                return mark.child(ring()).into_any_element();
            }
            // The pulse and the ring over it, drawn together by the layer that draws what moves.
            let pulsing = Motion::new(
                SharedString::from(format!("step-mark-ping-{id}")),
                motion::ping(),
                pulsing,
            );
            mark.child(place(pulsing, drawn.layer)).into_any_element()
        }
        WorkStepStatus::Pending => div()
            .debug_selector(|| "step-mark-pending".into())
            .flex_none()
            .size(px(MARK))
            .rounded_full()
            .border(px(1.5))
            .border_dashed()
            .border_color(alpha(MUTED_FG(), 0xb3))
            .into_any_element(),
    }
}

/// The ring of the step now (`border-2 border-blue-600 bg-background dark:border-blue-400`), a dot in it (`size-2`).
fn ring() -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(rgb(BLUE_400))
        .bg(BACKGROUND())
        .child(div().size(px(8.)).rounded_full().bg(rgb(BLUE_400)))
}

/// The ring with its pulse behind it `delta` of the way through a round (`animate-ping` of `bg-blue-400/30`): grown to
/// twice its size about its middle as it fades out.
fn pulsing(delta: f32) -> AnyElement {
    let ping = Ping::at(delta);
    let grown = MARK * ping.scale;
    let from = px((MARK - grown) / 2.);
    div()
        .relative()
        .size(px(MARK))
        .child(
            div()
                .absolute()
                .left(from)
                .top(from)
                .size(px(grown))
                .rounded_full()
                .bg(alpha(BLUE_400, 0x4d))
                .opacity(ping.opacity),
        )
        .child(ring())
        .into_any_element()
}
