// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Under the transcript, in its column, as on gasho-web: the permission requests (`components/permission-card.tsx`),
//! the work running in the background (`background-tasks.tsx`), a hibernated session coming back
//! (`hibernation-notice.tsx`), and the floating message box (`ui/prompt-input.tsx`) with its "/" and ":" lists, its
//! model and effort pickers, and the line of hints under it. A chat's box is gasho-web's `MessageInput`
//! (`plugins/conversation.tsx`), with no hints but a line of what became of the last input under it.

use crate::ui::theme::rgb;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::attachment;
use gasho_gpui::emoji;
use gasho_gpui::motion::{DurationSpring, Spring, Tween};
use gasho_gpui::senju;
use gasho_gpui::state::{
    AskedQuestion, BackgroundTask, CLAUDE, MachineInfo, PROMPT_TOOLS, PermissionDecision, PermissionRequestInfo,
    PlanMode, SENJU, ScreenAsk, ScreenLevel, SessionInfo, SessionProfile, SessionStatus, WaitingInput, agent_name,
    agent_speaker,
};
use gasho_gpui::transcript_group::is_shell_input;
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, BoxShadow, Context, Div, Entity, ExternalPaths, FontWeight, HighlightStyle, HoverListenerMode, Hsla,
    KeyDownEvent, MouseButton, MouseDownEvent, ObjectFit, Pixels, RenderImage, ScrollHandle, SharedString, Stateful,
    StyledText, UnderlineStyle, deferred, div, hsla, img, prelude::*, px, rgba,
};

use super::anim::{
    HoverColors, HoverColorsExt, Hovered, Listeners, PressExt, Pressed as PressedElement, Slots, Timing,
    TransitionExt as _, Turn, chevron, fit_height, lit_along, mix_oklab, motion_reduced, part_height, pinging_dot,
    presence, presence_list, pressed_icon, spinner,
};
use super::detail::{COLUMN, FADE, RISE, SlashView, View, render_markdown};
use super::focus_ring::FocusRingExt;
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::pickers::{self, Pick, Pickers};
use super::reply_card;
use super::rich_text::{Inlines, Piece, rich_text};
use super::session_pages::{self, ComposerPages};
use super::tab_stops::{BUTTON_KEYS, act, presses};
use super::theme::*;
use super::tooltip;
use super::{
    Answer, Detail, Live, MAX_INPUT, Pending, PendingState, PermissionForm, Pressed, QuestionControls, Root, input_len,
    over_limit,
};

mod motion;

use motion::{DropTarget, Origin, scaled_face};

/// Claude Code's effort levels, lowest first, with its own names.
pub(super) const EFFORTS: &[(&str, &str, &str)] = &[
    ("low", "Low", "速さを優先する"),
    ("medium", "Medium", "標準"),
    ("high", "High", "じっくり考える"),
    ("xhigh", "xHigh", "さらにじっくり考える"),
    ("max", "Max", "いちばんじっくり考える"),
];

pub fn render(
    live: &Live,
    detail: &Detail,
    input: Entity<TextInput>,
    view: &View<'_>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    // The pages have their own way to the latest (the pill over the ticks).
    let pages = view.page_query.as_ref().and_then(|_| live.composer_pages());
    let near_end = detail.near_end() || pages.is_some();
    let carded = pages.is_some_and(|p| p.card.is_some());
    // Not over the message box while the latest turn shows it.
    let paged = view.page_query.is_some() && live.shown_turns().is_some();
    // Just Chat's box is gasho-web's MessageInput.
    let chat = live
        .open_session()
        .is_some_and(|(_, session)| session.profile == Some(SessionProfile::Chat));
    let body = match live.open_session() {
        None if detail.awaiting => note("セッションが始まるのを待っています…").into_any_element(),
        None => div()
            .flex()
            .items_center()
            .gap_3()
            .child(note("このセッションは終了しました"))
            .child(
                quiet_button("gone-close", "閉じる", true)
                    .on_click(cx.listener(|this, _, _, cx| this.close_session(cx))),
            )
            .into_any_element(),
        Some((machine, session)) => {
            let buttons = Buttons::of(machine, session, detail, live.machines.beta_enabled(PROMPT_TOOLS));
            let note = buttons.note();
            let background = offers_background(live, paged);
            let top = pages.map(|pages| page_top(live, machine, session, detail, view, pages.next_number, cx));
            div()
                .min_h_0()
                .flex()
                .flex_col()
                .when(!carded && !session.permission_requests.is_empty(), |b| {
                    let screens = screen_cards(live);
                    b.child(render_requests(session, detail, "", machine.connected, view.tall, screens, cx).mb_2())
                })
                .when(
                    session.managed && detail.background_open && !session.background.is_empty() && background,
                    |b| b.child(render_background(machine, session, detail, view.layers.root, cx)),
                )
                .children(render_hibernation(machine, session, detail, cx))
                .map(|b| match (pages, top) {
                    (Some(pages), Some(top)) if carded => b.child(render_carded(
                        machine,
                        session,
                        detail,
                        top,
                        pages,
                        view.tall,
                        screen_cards(live),
                        cx,
                    )),
                    (_, top) => {
                        let toolbar = Toolbar {
                            buttons,
                            background,
                            top,
                        };
                        b.child(render_prompt(
                            machine,
                            session,
                            detail,
                            input.clone(),
                            view,
                            toolbar,
                            cx,
                        ))
                        .when(!chat, |b| {
                            b.child(render_hints(machine, session, detail, input, cx))
                                .children(render_status(machine, session, detail, pages.is_some()))
                                .children(view.unsent.map(|unsent| render_unsent(unsent, cx)))
                        })
                    }
                })
                .when(chat, |b| {
                    b.children(render_send_failed(detail))
                        .children(render_said(machine, session, detail, note))
                })
                .into_any_element()
        }
    };
    div().min_h_0().flex().flex_col().items_center().px_6().pb_2().child(
        div()
            .relative()
            .min_h_0()
            .w_full()
            .max_w(px(COLUMN))
            .flex()
            .flex_col()
            .child(to_latest(!near_end, cx))
            // Just Chat gives its MessageInput `px-3 pb-3`.
            .child(
                div()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when(chat, |b| b.px_3().pb_3())
                    .child(body),
            ),
    )
}

/// What gasho-web's `PromptInput` says under a chat's box for [`super::SEND_FAILED_FOR`] once its input was not taken
/// (`flashError`, on its line with no hint: `min-h-[1.5rem] pt-2 px-3 text-[12px]`, the text `text-rose-500`, on the
/// page's lines of 1.5).
fn render_send_failed(detail: &Detail) -> Option<impl IntoElement + use<>> {
    detail.send_failed.as_ref()?;
    Some(
        div()
            .debug_selector(|| "send-failed".into())
            .min_h(px(24.))
            .flex()
            .items_center()
            .pt_2()
            .px_3()
            .text_size(px(12.))
            .line_height(px(18.))
            .text_color(rgb(ROSE_500))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .child("送れませんでした。入力は欄に戻しました。"),
            ),
    )
}

/// What gasho-web's `MessageInput` says under a chat's box (`said ?? status ?? note`), and in which colour: what
/// became of the last input or stop, the working server's state, or what the buttons switch when sending.
fn said(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    note: Option<String>,
) -> Option<(SharedString, gpui::Rgba)> {
    Some(if let Some(error) = &detail.error {
        (error.clone(), DESTRUCTIVE())
    } else if let Some(notice) = &detail.notice {
        (notice.clone(), rgb(AMBER_400))
    } else if !machine.connected {
        ("working server がオフラインです。".into(), MUTED_FG())
    } else if session.pending_inputs > 0 {
        let waiting = session.pending_inputs;
        (
            format!("送信待ち {waiting} 件。作業が終わったら順に送ります。").into(),
            MUTED_FG(),
        )
    } else {
        (note?.into(), MUTED_FG())
    })
}

/// The line of [`said`], `mt-1.5 px-3 text-xs`.
fn render_said(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    note: Option<String>,
) -> Option<impl IntoElement + use<>> {
    let (text, color) = said(machine, session, detail, note)?;
    Some(
        div()
            .debug_selector(|| "chat-said".into())
            .mt(px(6.))
            .px_3()
            .tw_text_xs()
            .text_color(rgb(color))
            .child(text),
    )
}

/// The way to the latest message (最新の発言へ), over the message box while the conversation is not scrolled to its
/// end: it comes in growing from 80% and rising 6px, and goes so (`transcript.tsx`). gpui scales no div: the button and
/// its arrow grow about their middle. Drawn while it is hidden as well, for it to come in from there: it takes no
/// pointer then.
fn to_latest(shown: bool, cx: &Context<Root>) -> impl IntoElement {
    let risen = if shown { 1. } else { 0. };
    let arrow =
        icon("arrow-down", 20., NEUTRAL_100()).with_transition("to-latest-arrow", risen, RISE, |arrow, risen| {
            arrow.size(px(20. * to_latest_risen(risen).0))
        });
    let button = div()
        .id("to-latest")
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(alpha(NEUTRAL_800(), 0xb3))
        .border_1()
        .border_color(rgba(0xffffff26))
        .shadow(TwShadow::Lg.layers())
        .hover_now(move |b| if shown { b.bg(alpha(NEUTRAL_700(), 0xcc)) } else { b })
        .when(shown, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.scroll_to_latest(cx)))
        })
        .child(arrow)
        .with_transition("to-latest-rise", risen, RISE, |button, risen| {
            let (scale, below) = to_latest_risen(risen);
            button.size(px(40. * scale)).relative().top(px(below))
        });
    div()
        .absolute()
        .bottom_full()
        .left_0()
        .right_0()
        .mb_3()
        .flex()
        .justify_center()
        .child(
            // The button's place, for it to grow about its middle.
            div()
                .size(px(40.))
                .flex()
                .items_center()
                .justify_center()
                .child(button)
                .with_transition("to-latest-fade", risen, FADE, |place, opacity| place.opacity(opacity)),
        )
}

/// How large the way to the latest is, of its size, `risen` of the way in (eased), and how far below its place.
fn to_latest_risen(risen: f32) -> (f32, f32) {
    (0.8 + 0.2 * risen, 6. * (1. - risen))
}

/// The cards of the permission requests, oldest first. `prefix`: put before each card's heading (which turn asks,
/// while the pages show another one).
/// The cards of the requests, in a window `tall` high. `screens`: the working servers, while the Beta feature senju is
/// enabled, for the questions of screen tools to have cards of their own ([`screen_cards`]).
fn render_requests(
    session: &SessionInfo,
    detail: &Detail,
    prefix: &str,
    connected: bool,
    tall: Pixels,
    screens: Option<&[MachineInfo]>,
    cx: &Context<Root>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id("permissions")
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&detail.permission_scroll)
        .flex()
        .flex_col()
        .gap_2()
        .children(session.permission_requests.iter().enumerate().map(|(i, request)| {
            let form = detail.forms.iter().find(|f| f.permission_id == request.id);
            // gasho-web's `disabled`: while its answer is sent and once it was taken, and while the working server is
            // offline.
            let held = held(detail, request) || !connected;
            let agent = session.agent();
            match (permission_card(request, screens.is_some()), form) {
                (PermissionCard::Terminal(reason), _) => {
                    render_terminal_answer(i, request, reason, session, prefix, tall).into_any_element()
                }
                (PermissionCard::Questions(questions), Some(form)) => {
                    let asks = Asks {
                        index: i,
                        request,
                        questions,
                        agent,
                        prefix,
                        tall,
                        held,
                    };
                    render_questions(&asks, form, detail, cx).into_any_element()
                }
                (PermissionCard::Plan(plan), Some(form)) => {
                    render_plan(i, request, plan, form, detail, agent, prefix, held, cx).into_any_element()
                }
                (PermissionCard::Screen(ask), Some(form)) => {
                    let asks = ScreenAsks {
                        index: i,
                        request,
                        ask,
                        machines: screens.unwrap_or_default(),
                        agent,
                        prefix,
                        held,
                    };
                    render_screen(&asks, form, detail, cx).into_any_element()
                }
                _ => render_permission(i, request, detail, prefix, agent, held, cx).into_any_element(),
            }
        }))
}

/// What the pages put at the top of the message box, or of the card that takes its place (gasho-web's `paging.top`):
/// the ticks' row, then what was sent and waits.
fn page_top(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    view: &View<'_>,
    next_number: usize,
    cx: &Context<Root>,
) -> AnyElement {
    let layer = view.layers.root;
    div()
        .flex()
        .flex_col()
        .children(
            view.page_query
                .clone()
                .and_then(|query| session_pages::page_controls(live, detail, query, view.narrow, layer, cx)),
        )
        .children(render_waiting(
            machine,
            session,
            view.pending,
            next_number,
            detail,
            layer,
            cx,
        ))
        .into_any_element()
}

/// What was sent and has not reached Claude yet, at the top of the pages' message box, as gasho-web's
/// `WaitingInputs`: those waiting on the working server can be taken back.
fn render_waiting(
    machine: &MachineInfo,
    session: &SessionInfo,
    pending: &[Pending],
    next_number: usize,
    detail: &Detail,
    over: &Slots,
    cx: &Context<Root>,
) -> Option<impl IntoElement + use<>> {
    let rows = waiting_rows(pending, session.queued_inputs.as_deref(), next_number);
    if rows.is_empty() {
        return None;
    }
    let cancelling = detail.cancelling.as_ref().map(|(_, id)| id.clone());
    Some(
        div()
            .debug_selector(|| "waiting-inputs".into())
            .flex()
            .flex_col()
            .gap(px(6.))
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(rgba(0xffffff0f))
            .child(
                div()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(format!("送った指示 {} 件", rows.len())),
            )
            .children(rows.into_iter().enumerate().map(|(i, row)| {
                let cancel = row.id.clone().filter(|_| machine.can_cancel_input);
                let this_cancelling = cancel.is_some() && cancelling == cancel;
                let enabled = cancelling.is_none() && machine.connected;
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px_3()
                    .py_2()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_dashed()
                    .border_color(rgb(0x3a3a42))
                    .bg(rgb(0x17171b))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .truncate()
                                    .tw_text_sm()
                                    .text_color(alpha(FOREGROUND(), 0xd9))
                                    .child(row.text),
                            )
                            .child(
                                div()
                                    .tw_text_xs()
                                    .text_color(rgb(if row.uncancellable { rgb(AMBER_400) } else { MUTED_FG() }))
                                    .child(row.note),
                            ),
                    )
                    .when_some(cancel, |b, id| {
                        b.child(
                            card_button(
                                ("cancel-input", i),
                                if this_cancelling {
                                    // In the disabled button's half opacity, as `disabled:opacity-50` shows it.
                                    spinning("cancel-input-spinner", "loader-circle", 14., MUTED_FG(), 0.5, over)
                                } else {
                                    "取り消す".into_any_element()
                                },
                                Look::Quiet,
                                enabled,
                            )
                            .when(enabled, |b| {
                                b.on_click(cx.listener(move |this, _, _, cx| this.cancel_input(&id, cx)))
                            }),
                        )
                    })
            })),
    )
}

/// A row of [`render_waiting`].
#[derive(Debug, PartialEq)]
pub(super) struct WaitingRow {
    pub text: String,
    pub note: String,
    /// Typed into the work going on already: it cannot be taken back.
    pub uncancellable: bool,
    /// What `session.cancelInput` takes: one waiting on the working server.
    pub id: Option<String>,
}

/// The rows of what was sent and waits: the inputs sent from here that wait (those the working server does not list,
/// from a gasho-daemon that does not), then those `queued` lists. `next_number`: the number the next instruction of
/// its own gets.
pub(super) fn waiting_rows(
    pending: &[Pending],
    queued: Option<&[WaitingInput]>,
    next_number: usize,
) -> Vec<WaitingRow> {
    let shown = |text: &str, files: &[String]| {
        if text.is_empty() {
            files.join("、")
        } else {
            text.to_owned()
        }
    };
    let mut rows: Vec<WaitingRow> = pending
        .iter()
        .filter_map(|p| {
            let (note, uncancellable) = match p.state {
                // One that begins a turn shows as its page meanwhile.
                PendingState::Sending if !p.page => ("送っています…", false),
                PendingState::Queued if queued.is_none() => ("作業が終わったら送ります", false),
                PendingState::Sent if p.while_working => ("今の手順が終わったら届きます · 取り消せません", true),
                _ => return None,
            };
            Some(WaitingRow {
                text: shown(&p.text, &p.files),
                note: note.into(),
                uncancellable,
                id: None,
            })
        })
        .collect();
    let mut number = next_number;
    for input in queued.unwrap_or_default() {
        let note = if input.next {
            number += 1;
            format!("作業が終わったら送ります · {} 件目になります", number - 1)
        } else {
            "確認に答えたら届きます".into()
        };
        rows.push(WaitingRow {
            text: shown(&input.text, &input.files),
            note,
            uncancellable: false,
            id: Some(input.id.clone()),
        });
    }
    rows
}

/// The pages' message box while Claude asks: the first request's card takes its place, until 指示を書く, as on
/// gasho-web.
#[allow(clippy::too_many_arguments)]
fn render_carded(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    top: AnyElement,
    pages: ComposerPages<'_>,
    tall: Pixels,
    screens: Option<&[MachineInfo]>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let asking = pages.card.expect("a card to show");
    let question = asking.questions.is_some() || asking.tool_name == "AskUserQuestion";
    let prefix = pages.prefix.map(|total| format!("{total} 件目 · ")).unwrap_or_default();
    let queued = session.queued_inputs.as_ref().is_some_and(|q| !q.is_empty());
    let id = asking.id.clone();
    let line = detail
        .error
        .clone()
        .map(|e| (e, DESTRUCTIVE()))
        .or_else(|| detail.notice.clone().map(|n| (n, rgb(AMBER_400))));
    div()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .debug_selector(|| "carded-box".into())
                .min_h_0()
                .flex()
                .flex_col()
                .p_2()
                .rounded(px(RADIUS_COMPOSER))
                .border_1()
                .border_color(rgb(if question { 0x1d3a5c } else { 0x5a4314 }))
                .bg(SURFACE())
                // `rounded-[24px] border bg-surface p-2`: no shadow, as gasho-web's.
                .child(top_edge(top).mb_2())
                .child(render_requests(
                    session,
                    detail,
                    &prefix,
                    machine.connected,
                    tall,
                    screens,
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .pt_2()
                        .when(queued, |b| {
                            b.child(div().flex_1().min_w_0().tw_text_xs().text_color(MUTED_FG()).child(
                                if asking.questions.is_some() {
                                    "答えずに止めると、送った指示の 1 件目が次の指示になります"
                                } else {
                                    "拒否すると、送った指示の 1 件目が次の指示になります"
                                },
                            ))
                        })
                        .child(
                            div().ml_auto().child(
                                card_button("write-instead", "指示を書く", Look::Quiet, true).on_click(
                                    cx.listener(move |this, _, window, cx| this.write_instead(&id, window, cx)),
                                ),
                            ),
                        ),
                ),
        )
        .when_some(line, |b, (text, color)| {
            b.child(div().mt(px(6.)).px_3().tw_text_xs().text_color(rgb(color)).child(text))
        })
}

fn note(text: &'static str) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .py_2()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(text)
}

/// The buttons of the cards, as gasho-web's `permission-card.tsx` draws them.
#[derive(Clone, Copy)]
enum Look {
    Primary,
    Secondary,
    Quiet,
    Deny,
}

fn card_button(
    id: impl Into<gpui::ElementId>,
    label: impl IntoElement,
    look: Look,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    let id = id.into();
    let selector = id.clone();
    let b = div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .flex_none()
        .whitespace_nowrap()
        .px_3()
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .child(label);
    let b = match look {
        Look::Primary => b.bg(PRIMARY()).text_color(PRIMARY_FG()),
        Look::Secondary => b.bg(rgba(0xffffff14)).text_color(FOREGROUND()),
        Look::Quiet => b.text_color(MUTED_FG()),
        Look::Deny => b.text_color(DESTRUCTIVE()),
    };
    let b = b.hover_now(move |b| match look {
        _ if !enabled => b,
        Look::Primary => b.bg(alpha(PRIMARY(), 0xe6)),
        Look::Secondary => b.bg(rgba(0xffffff24)),
        Look::Quiet => b.bg(rgba(0xffffff0f)).text_color(FOREGROUND()),
        Look::Deny => b.bg(soft(RED_500)),
    });
    b.when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
}

/// A card of what waits for an answer, in the color of its kind.
fn card(edge_color: impl Tint) -> gpui::Div {
    card_face(edge_color)
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .tw_text_sm()
}

/// The background, border and shadow of a card (`CARD`'s `shadow-lg`).
fn card_face(edge_color: impl Tint) -> gpui::Div {
    div()
        .border_1()
        .border_color(edge(edge_color))
        .bg(alpha(NEUTRAL_900(), 0xe6))
        .shadow(TwShadow::Lg.layers())
}

fn card_title(
    name: &'static str,
    color: impl Tint,
    text: impl Tint,
    title: impl Into<SharedString>,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .pt(px(10.))
        .tw_text_xs()
        .text_color(text.tint())
        .child(icon(name, 16., color.tint()))
        .child(title.into())
}

/// Whether the card of `request` sends nothing now ([`Detail::answer_held`]).
fn held(detail: &Detail, request: &PermissionRequestInfo) -> bool {
    detail.answer_held(&request.id)
}

/// A button's `label`, or 送信中… while the answer it sent is (`sending === which`).
fn sending_label(
    detail: &Detail,
    request: &PermissionRequestInfo,
    pressed: Pressed,
    label: impl Into<SharedString>,
) -> SharedString {
    match detail.answers.get(&request.id) {
        Some(Answer::Sending { pressed: sent, .. }) if *sent == pressed => "送信中…".into(),
        _ => label.into(),
    }
}

/// Why the answer was not taken (`error`), at the end of a card's buttons (`text-xs text-red-400`).
fn answer_error_note(detail: &Detail, request: &PermissionRequestInfo, index: usize) -> Option<impl IntoElement> {
    let Some(Answer::Failed(error)) = detail.answers.get(&request.id) else {
        return None;
    };
    Some(
        div()
            .debug_selector(move || format!("answer-error-{index}"))
            .tw_text_xs()
            .text_color(DESTRUCTIVE())
            .child(error.clone()),
    )
}

pub(super) enum PermissionCard<'a> {
    Terminal(&'a str),
    Questions(&'a [AskedQuestion]),
    Plan(&'a str),
    /// A question of a session's screen tools, while the Beta feature senju is enabled.
    Screen(&'a ScreenAsk),
    Permission,
}

/// The card `request` has. `screens`: the Beta feature senju is enabled, and a question of a screen tool has a card of
/// its own; while it is not, it is shown as any other permission (gasho-web's `PermissionRequests`).
pub(super) fn permission_card(request: &PermissionRequestInfo, screens: bool) -> PermissionCard<'_> {
    if let Some(reason) = request.unanswerable_reason() {
        PermissionCard::Terminal(reason)
    } else if let Some(questions) = request.questions.as_deref().filter(|questions| !questions.is_empty()) {
        PermissionCard::Questions(questions)
    } else if let Some(ask) = request.screen.as_ref().filter(|_| screens) {
        PermissionCard::Screen(ask)
    } else if let Some(plan) = request.plan.as_deref() {
        PermissionCard::Plan(plan)
    } else {
        PermissionCard::Permission
    }
}

/// A question to answer in the session's terminal (gasho-web's `TerminalAnswerCard`): why, what it asks, read only, and
/// how to open the terminal (the command that attaches to it on the working server) or the official app.
fn render_terminal_answer(
    index: usize,
    request: &PermissionRequestInfo,
    reason: &str,
    session: &SessionInfo,
    prefix: &str,
    tall: Pixels,
) -> impl IntoElement + use<> {
    let reason = match reason {
        "expired" => "質問の待ち時間が切れたため、Gasho からは答えられなくなりました。端末で答えてください。",
        "undelivered" => "この質問は Gasho に届かなかったため、Gasho からは答えられません。端末で答えてください。",
        _ => "この質問は Gasho から答えられなくなりました。端末で答えてください。",
    };
    let terminal = session.terminal.as_deref().filter(|name| !name.is_empty());
    let (command, instructions) = match terminal {
        Some(name) => (
            format!("gasho-daemon attach {name}"),
            "working server で次のコマンドを実行すると、このセッションの端末が開きます（Ctrl+] で抜けます）。",
        ),
        None => (
            "gasho-daemon attach".into(),
            "working server で次のコマンドを実行すると、セッションの端末の一覧が出ます。",
        ),
    };
    let questions = request.questions.as_deref().unwrap_or_default();
    let heading = terminal_heading(request, session.agent());
    card(AMBER)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .pt(px(10.))
                .tw_text_xs()
                .text_color(rgb(AMBER_300))
                .child(icon("message-circle-question", 16., rgb(AMBER_400)))
                .child(format!("{prefix}{heading}"))
                .child(
                    div()
                        .debug_selector(|| "terminal-badge".into())
                        .flex_none()
                        .px(px(6.))
                        .py(px(2.))
                        .rounded(px(RADIUS_MD))
                        .bg(alpha(AMBER, 0x26))
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .child("端末で答える"),
                ),
        )
        .child(div().px_3().pt_1().tw_text_xs().child(reason))
        .when(!questions.is_empty(), |b| {
            b.child(
                div()
                    .id(("terminal-questions", index))
                    .debug_selector(|| "terminal-questions".into())
                    .mx_3()
                    .mt_2()
                    .max_h(tall * 0.3)
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(border())
                    .bg(rgba(0x00000033))
                    .px_3()
                    .py_2()
                    .children(questions.iter().map(|question| {
                        div()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .items_start()
                            .when_some(question.header.clone(), |b, header| {
                                b.child(
                                    div()
                                        .mb_1()
                                        .px(px(6.))
                                        .py(px(2.))
                                        .rounded(px(RADIUS_MD))
                                        .bg(alpha(SKY, 0x26))
                                        .text_size(px(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(SKY_300))
                                        .child(header),
                                )
                            })
                            .child(
                                div()
                                    .w_full()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(FOREGROUND())
                                    .child(question.question.clone()),
                            )
                            // `list-disc pl-5`: each option after its disc, in the room on the left.
                            .when(!question.options.is_empty(), |b| {
                                b.child(
                                    div()
                                        .w_full()
                                        .mt_1()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.))
                                        .tw_text_xs()
                                        .text_color(MUTED_FG())
                                        .children(question.options.iter().map(|option| {
                                            div()
                                                .flex()
                                                .child(
                                                    div().flex_none().w(px(20.)).flex().justify_end().pr_1().child("•"),
                                                )
                                                .child(div().flex_1().min_w_0().child(option.label.clone()))
                                        })),
                                )
                            })
                    })),
            )
        })
        .child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .px_3()
                .py(px(10.))
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(
                    div()
                        .debug_selector(move || format!("attach-instructions-{index}"))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(icon("square-terminal", 14., MUTED_FG()))
                        .child(div().flex_1().min_w_0().child(instructions)),
                )
                .child(
                    command_line(("copy-attach", index), command)
                        .debug_selector(move || format!("copy-attach-{index}")),
                )
                .when(terminal.is_none(), |b| {
                    let before = format!("一覧からこのセッションのフォルダー（{}）の名前を選び、", session.cwd);
                    let attach = "gasho-daemon attach <名前>";
                    let inlines = Inlines {
                        text: format!("{before}{attach} で開いてください（Ctrl+] で抜けます）。").into(),
                        pieces: vec![Piece {
                            range: before.len()..before.len() + attach.len(),
                            style: HighlightStyle::default(),
                            mono: true,
                        }],
                        ..Inlines::default()
                    };
                    b.child(
                        div()
                            .mt(px(6.))
                            .child(rich_text(("terminal-pick", index), Rc::new(inlines))),
                    )
                })
                .when_some(
                    session.bridge_session_id.as_ref().filter(|id| !id.is_empty()),
                    |b, id| {
                        let url = format!("https://claude.ai/code/{id}");
                        b.child(
                            div()
                                .id(("open-official-app", index))
                                .mt_2()
                                .flex()
                                .items_center()
                                .gap_1()
                                .cursor_pointer()
                                .text_color(FOREGROUND())
                                .hover_now(|b| b.underline())
                                .on_click(move |_, _, cx| cx.open_url(&url))
                                .child(icon("external-link", 14., FOREGROUND()))
                                .child("公式アプリで開く"),
                        )
                    },
                ),
        )
}

/// What the cards' buttons say of themselves under the pointer (gasho-web's `title`).
const ANSWER_ALL: &str = "すべての質問に答えてください";
const EDIT_BY_EDIT: &str = "ファイルの編集のたびに、権限の確認を出します";
const STOP_PLAN: &str = "計画を承認せずに、Claude の作業を止めます。Claude は次の指示を待ちます";

/// A permission's card's heading, by its tool (gasho-web's `PermissionCard`).
fn permission_heading(request: &PermissionRequestInfo, agent: &str) -> String {
    match request.tool_name.as_str() {
        "AskUserQuestion" => format!("{} からの質問", agent_speaker(agent)),
        "ExitPlanMode" => "計画の承認".into(),
        _ => "権限の確認".into(),
    }
}

/// A question to answer in the terminal's heading: what asks, a tool's name otherwise (gasho-web's
/// `TerminalAnswerCard`).
fn terminal_heading(request: &PermissionRequestInfo, agent: &str) -> String {
    if request.tool_name == "AskUserQuestion" || request.questions.is_some() {
        format!("{} からの質問", agent_speaker(agent))
    } else {
        request.tool_name.clone()
    }
}

/// A permission's 拒否, by the agent that asks.
fn deny_title(agent: &str) -> String {
    if agent == CLAUDE {
        "Claude は作業を止めて、次の指示を待ちます".into()
    } else {
        let speaker = agent_speaker(agent);
        format!("{speaker} に拒否を伝えます。{speaker} は、拒否されたことを受けて応答します")
    }
}

/// A card of questions' 答えずに止める, by the agent that asks.
fn stop_questions_title(agent: &str) -> String {
    if agent == CLAUDE {
        "質問に答えずに、Claude の作業を止めます。Claude は次の指示を待ちます".into()
    } else {
        format!("質問に答えずに、{} に返します", agent_speaker(agent))
    }
}

/// A permission's card (gasho-web's `PermissionCard`): which tool asks, its input to unfold, and the answers.
fn render_permission(
    index: usize,
    request: &PermissionRequestInfo,
    detail: &Detail,
    prefix: &str,
    agent: &str,
    held: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !held;
    // An older daemon can show these tools without the data needed to answer them.
    let needs_response = matches!(request.tool_name.as_str(), "AskUserQuestion" | "ExitPlanMode");
    let answer = |id: &'static str, label: String, decision: PermissionDecision, pressed: Pressed, look: Look| {
        let permission = request.id.clone();
        let label = sending_label(detail, request, pressed, label);
        card_button((id, index), label, look, idle).when(idle, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.answer(&permission, decision, cx)))
        })
    };
    let heading = format!("{prefix}{}", permission_heading(request, agent));
    let input_key = format!("perm-input-{}", request.id);
    let input_open = detail.toggled.contains(&input_key);
    card(AMBER)
        .debug_selector(|| "permission-card".into())
        .child(
            div()
                .flex()
                .items_start()
                .gap_2()
                .px_3()
                .pt(px(10.))
                .child(
                    div()
                        .flex_none()
                        .mt(px(2.))
                        .child(icon("shield-alert", 16., rgb(AMBER_400))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().tw_text_xs().text_color(rgb(AMBER_300)).child(heading))
                        .child(
                            div()
                                .mt(px(2.))
                                .flex()
                                .min_w_0()
                                .items_baseline()
                                .gap_2()
                                .font_family(MONO)
                                // A long name (an MCP tool's) is cut, with all of it under the pointer.
                                .child(
                                    div()
                                        .id(("perm-tool", index))
                                        .debug_selector(|| "perm-tool".into())
                                        .min_w_0()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(FOREGROUND())
                                        .tooltip(tooltip::text(request.tool_name.clone()))
                                        .child(request.tool_name.clone()),
                                )
                                .when_some(request.summary.clone(), |b, summary| {
                                    b.child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .tw_text_xs()
                                            .text_color(MUTED_FG())
                                            .child(mono_text(clip(&summary, 200))),
                                    )
                                }),
                        ),
                ),
        )
        .child(
            div()
                .px_3()
                .pt_1()
                .child(
                    div()
                        .id(("perm-input", index))
                        .flex()
                        .items_center()
                        .gap_1()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .cursor_pointer()
                        .hover_now(|b| b.text_color(FOREGROUND()))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&input_key, cx)))
                        .child(chevron(
                            SharedString::from(format!("perm-input-chevron-{}", request.id)),
                            Turn::Quarter,
                            input_open,
                            14.,
                            MUTED_FG(),
                            Tween::TRANSITION,
                        ))
                        .child("入力"),
                )
                .when(input_open, |b| {
                    b.child(
                        div()
                            .id(("perm-input-body", index))
                            .mt_1()
                            .max_h(px(240.))
                            .overflow_y_scroll()
                            .px(px(10.))
                            .py_2()
                            .rounded(px(RADIUS_SM))
                            .bg(rgba(0x0000004d))
                            .font_family(MONO)
                            .text_size(px(11.))
                            .leading_relaxed()
                            .text_color(alpha(FOREGROUND(), 0xcc))
                            .child(mono_text(clip(&request.input, 20_000))),
                    )
                }),
        )
        .when(needs_response, |b| {
            b.child(
                div()
                    .px_3()
                    .pt_2()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child("この working server の gasho-daemon は古いため、Gasho からは答えられません。端末か公式アプリで答えてください。"),
            )
        })
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .px_3()
                .pt_2()
                .pb(px(10.))
                .when(!needs_response, |b| {
                    b.child(answer(
                        "allow",
                        "許可".into(),
                        PermissionDecision::Allow,
                        Pressed::Allow,
                        Look::Primary,
                    ))
                })
                .when_some(request.always.as_ref().filter(|_| !needs_response), |b, always| {
                    // `max-w-full truncate`: cut at the card's width.
                    b.child(
                        answer(
                            "always",
                            format!("今後も許可（{always}）"),
                            PermissionDecision::Always,
                            Pressed::Always,
                            Look::Secondary,
                        )
                        .max_w_full()
                        .truncate()
                        .tooltip(tooltip::text(format!("今後は確認せずに許可します：{always}"))),
                    )
                })
                .child(answer(
                    "deny",
                    if request.tool_name == "AskUserQuestion" {
                        "答えずに止める"
                    } else {
                        "拒否"
                    }
                    .into(),
                    PermissionDecision::Deny,
                    Pressed::Deny,
                    Look::Deny,
                )
                .tooltip(tooltip::text(deny_title(agent))))
                .children(answer_error_note(detail, request, index)),
        )
}

/// What a card of questions asks (gasho-web's `QuestionCard`): its place among the cards, the request and its
/// questions, the agent that asks, what is put before its heading, the window's height, and whether it sends nothing
/// now (`disabled`).
struct Asks<'a> {
    index: usize,
    request: &'a PermissionRequestInfo,
    questions: &'a [AskedQuestion],
    agent: &'a str,
    prefix: &'a str,
    tall: Pixels,
    held: bool,
}

/// gasho-web's `Panel`, as the cards over the message box are: `bg-popover shadow-xl ring-1 ring-white/[0.1]`, round
/// by `rounded-2xl`.
fn panel_face() -> Div {
    div()
        .bg(CARD())
        .border_1()
        .border_color(border())
        .shadow(TwShadow::Xl.layers())
}

/// What a question's card says of an answer that Claude takes as a message (`answerAsMessage`).
const AS_MESSAGE: &str = "この質問には、Gasho から直接は答えられません。答えると、端末の質問を閉じてから、答えを次の発言として Claude に送ります。";

/// A question's tile (`PANEL_TILE`, round for a question that takes one answer and square for one that takes several):
/// quiet, or sky when what it stands for is chosen.
fn choice_tile(on: bool, round: bool) -> Div {
    div()
        .flex_none()
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .map(|tile| {
            if round {
                tile.rounded_full()
            } else {
                tile.rounded(px(RADIUS_LG))
            }
        })
        .border_1()
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .tabular_nums()
        .map(|tile| {
            if on {
                tile.bg(alpha(SKY, 0x26))
                    .text_color(rgb(SKY_300))
                    .border_color(alpha(SKY_400, 0x4d))
            } else {
                tile.bg(rgba(0xffffff0d))
                    .text_color(NEUTRAL_400())
                    .border_color(rgba(0xffffff0f))
            }
        })
}

/// `bg-white/[0.06]`: a row chosen.
const CHOSEN: u32 = 0xffffff0f;

/// An AskUserQuestion, as gasho-web's `QuestionCard` draws it in a panel: its questions, each option in a row with its
/// number in a tile, and a row to answer in one's own words; how many are answered, and its two buttons.
fn render_questions(
    asks: &Asks<'_>,
    form: &PermissionForm,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let Asks {
        index,
        request,
        questions,
        agent,
        prefix,
        tall,
        held,
    } = *asks;
    let idle = !held;
    let composing = form.fields.iter().any(|f| f.read(cx).is_composing());
    let ready = idle && form.question_ready(detail, cx);
    let controls = form.question.as_ref().expect("question controls");
    let can_stop = idle && !composing;
    let (answer_id, answer_key_id, stop_id, stop_key_id) = (
        request.id.clone(),
        request.id.clone(),
        request.id.clone(),
        request.id.clone(),
    );
    let pressed = |event: &KeyDownEvent| {
        !event.is_held
            && !event.keystroke.modifiers.modified()
            && matches!(event.keystroke.key.as_str(), "space" | "enter")
    };
    let stop = div()
        .id(("deny-questions", index))
        .debug_selector(|| "deny-questions".into())
        .flex_none()
        .whitespace_nowrap()
        .h(px(32.))
        .flex()
        .items_center()
        .px(px(10.))
        .rounded(px(RADIUS_LG))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        // Tab comes to it while it can be pressed (`<button disabled>` is not tabbable).
        .track_focus(&controls.stop.handle.clone().tab_stop(idle))
        .tooltip(tooltip::text(stop_questions_title(agent)))
        .when(can_stop, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.answer(&stop_id, PermissionDecision::Deny, cx)))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                    if pressed(event) {
                        this.answer(&stop_key_id, PermissionDecision::Deny, cx);
                        cx.stop_propagation();
                    }
                }))
        })
        .when(!can_stop, |b| b.opacity(0.4))
        .child(sending_label(detail, request, Pressed::Deny, "答えずに止める"))
        // `STOP text-neutral-500`: red under the pointer, unless it cannot be pressed.
        .hover_colors(if can_stop {
            HoverColors::default()
                .bg(gpui::transparent_black(), alpha(RED_500, 0x1a))
                .text(NEUTRAL_500(), rgb(RED_300))
        } else {
            HoverColors::default().text(NEUTRAL_500(), NEUTRAL_500())
        })
        .focus_ring(Some(&controls.stop.handle))
        .ring_color(rgba(0xffffff66));
    let send = div()
        .id(("answer-questions", index))
        .debug_selector(|| "answer-questions".into())
        .flex_none()
        .whitespace_nowrap()
        .h(px(32.))
        .flex()
        .items_center()
        .px_3()
        .rounded(px(RADIUS_LG))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(CARD())
        .track_scroll(&controls.answer.layout)
        .when(ready, |b| {
            b.track_focus(&controls.answer.handle)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.answer_questions(&answer_id, cx)))
                .on_key_down(cx.listener(move |this, event, _, cx| {
                    this.question_answer_key(&answer_key_id, event, cx);
                }))
        })
        .when(!ready, |b| b.opacity(0.4))
        .when(!form.draft.is_complete(), |b| b.tooltip(tooltip::text(ANSWER_ALL)))
        .child(sending_label(detail, request, Pressed::Allow, "回答する"))
        // `bg-neutral-100 hover:bg-white`, not while it cannot be pressed (`disabled:hover:bg-neutral-100`).
        .hover_colors(HoverColors::default().bg(NEUTRAL_100(), rgb(if ready { rgb(0xffffff) } else { NEUTRAL_100() })))
        .focus_ring(Some(&controls.answer.handle))
        .ring_color(rgba(0xffffff66));
    let body = div()
        .flex()
        .flex_col()
        .child(
            div()
                .min_h(px(40.))
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .pl(px(14.))
                .pr(px(6.))
                .child(icon("message-circle-question", 14., rgb(SKY_400)))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_400())
                        .child(format!("{prefix}{} からの質問", agent_speaker(agent))),
                )
                .child(
                    div()
                        .debug_selector(|| "questions-count".into())
                        .flex_none()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded_full()
                        .bg(rgba(0xffffff14))
                        .text_size(px(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_400())
                        .tabular_nums()
                        .child(questions.len().to_string()),
                ),
        )
        .when(request.answer_as_message, |b| {
            b.child(
                div()
                    .px(px(14.))
                    .pb_1()
                    .text_size(px(12.))
                    .text_color(NEUTRAL_500())
                    .child(AS_MESSAGE),
            )
        })
        .child(
            div()
                .id(("questions", index))
                .debug_selector(|| "questions".into())
                .min_h_0()
                .max_h(tall * 0.45)
                .overflow_y_scroll()
                .track_scroll(&controls.scroll)
                .flex()
                .flex_col()
                .gap_2()
                .px(px(6.))
                .pb(px(6.))
                .children(
                    (questions.iter().enumerate())
                        .map(|(q, question)| render_question(asks, q, question, form, controls, held, cx)),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .border_t_1()
                .border_color(rgba(0xffffff0f))
                .py(px(6.))
                .pr(px(6.))
                .pl(px(14.))
                .child(
                    div()
                        .debug_selector(|| "questions-answered".into())
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.))
                        .map(|said| match detail.answers.get(&request.id) {
                            Some(Answer::Failed(error)) => said.text_color(DESTRUCTIVE()).child(error.clone()),
                            Some(Answer::Sent { .. }) => said.text_color(rgb(SKY_300)).child("送りました"),
                            _ => said.text_color(NEUTRAL_500()).child(format!(
                                "{} / {} 問に答えました",
                                form.draft.answered(),
                                questions.len()
                            )),
                        }),
                )
                .child(stop)
                .child(send),
        );
    motion::panel(
        SharedString::from(format!("questions-panel-{}", request.id)),
        div().flex().flex_col().p(px(1.)),
        panel_face(),
        RADIUS_2XL,
        body,
    )
}

/// One question (`QuestionField`): its header, what it asks, and its rows: each option, and the answer written; the
/// preview of the option chosen of a question that takes one, under them.
fn render_question(
    asks: &Asks<'_>,
    q: usize,
    question: &AskedQuestion,
    form: &PermissionForm,
    controls: &QuestionControls,
    held: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let (index, permission_id) = (asks.index, asks.request.id.as_str());
    let multi = question.multi_select;
    let draft = &form.draft;
    let other = draft.is_other(q);
    let field = form.fields.get(q).cloned();
    // Tab comes to each checkbox, and to one radio button of a question that takes one answer, as a browser's: the one
    // chosen, or the first; the arrows go among the rest.
    let radio_stop = (draft.picked(q).first().copied())
        .or_else(|| other.then_some(question.options.len()))
        .unwrap_or(0);
    let stops_at = move |at: usize| multi || at == radio_stop;
    // A row of a choice (`PANEL_ROW`), with its radio button or checkbox all over it: chosen, or lit under the pointer.
    let choice_row = |at: usize, on: bool| {
        let focus = controls.choice(q, at);
        let (permission, keyboard_id) = (permission_id.to_owned(), permission_id.to_owned());
        div()
            .id(SharedString::from(format!("option-{index}-{q}-{at}")))
            .debug_selector(move || format!("option-{q}-{at}"))
            .min_h(px(48.))
            .flex()
            .items_center()
            .gap_3()
            .px_2()
            .py(px(6.))
            .rounded(px(RADIUS_XL))
            .when(on, |b| b.bg(rgba(CHOSEN)))
            .track_focus(&focus.handle.clone().tab_stop(stops_at(at)))
            .track_scroll(&focus.layout)
            .on_key_down(cx.listener(move |this, event, window, cx| {
                this.question_option_key(
                    &keyboard_id,
                    (q, at, multi),
                    event,
                    |focus, inner, outer, cx| focus.focus(Some(inner), outer, window, cx),
                    cx,
                );
            }))
            // `<fieldset disabled>` while the answer is sent, and once it was taken.
            .when(!held, |b| {
                b.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_option(&permission, q, at, cx)))
            })
    };
    let options = question.options.iter().enumerate().map(|(o, option)| {
        let on = draft.is_picked(q, o);
        let focus = controls.choice(q, o).handle.clone();
        choice_row(o, on)
            .child(choice_tile(on, !multi).map(|tile| {
                if on {
                    tile.child(icon("check", 16., rgb(SKY_300)))
                } else {
                    tile.child((o + 1).to_string())
                }
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(NEUTRAL_100())
                            .child(option.label.clone()),
                    )
                    .when_some(option.description.clone(), |b, description| {
                        b.child(div().text_size(px(12.)).text_color(NEUTRAL_500()).child(description))
                    }),
            )
            .hover_now(move |b| if on { b } else { b.bg(rgba(0xffffff0a)) })
            .focus_ring(Some(&focus))
            .ring_color(rgba(0xffffff4d))
    });
    // The answer written: its tile (`PenLine`), which chooses it, and its field, writing in which chooses it too.
    let own = field.map(|field| {
        let focus = controls.choice(q, question.options.len()).handle.clone();
        let (permission, keyboard_id) = (permission_id.to_owned(), permission_id.to_owned());
        let at = question.options.len();
        div()
            .id(SharedString::from(format!("question-text-{index}-{q}")))
            .debug_selector(move || format!("question-other-{q}"))
            .track_scroll(&controls.text[q].layout)
            .min_h(px(48.))
            .flex()
            .items_start()
            .gap_3()
            .px_2()
            .py(px(6.))
            .rounded(px(RADIUS_XL))
            .when(other, |b| b.bg(rgba(CHOSEN)))
            .child(
                choice_tile(other, !multi)
                    .id(SharedString::from(format!("option-{index}-{q}-{at}")))
                    .debug_selector(move || format!("option-{q}-{at}"))
                    .track_focus(&focus.clone().tab_stop(stops_at(at)))
                    .track_scroll(&controls.others[q].layout)
                    .on_key_down(cx.listener(move |this, event, window, cx| {
                        this.question_option_key(
                            &keyboard_id,
                            (q, at, multi),
                            event,
                            |focus, inner, outer, cx| focus.focus(Some(inner), outer, window, cx),
                            cx,
                        );
                    }))
                    .when(!held, |b| {
                        b.cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| this.toggle_option(&permission, q, at, cx)))
                    })
                    .child(icon(
                        "pen-line",
                        16.,
                        rgb(if other { rgb(SKY_300) } else { NEUTRAL_400() }),
                    ))
                    .focus_ring(Some(&focus))
                    .ring_color(rgba(0xffffff4d)),
            )
            .child(div().flex_1().min_w_0().max_h(px(160.)).child(field))
    });
    // `preview`: of the option chosen of a question that takes one.
    let preview = (!multi).then(|| draft.picked(q)).and_then(|picked| match picked {
        [one] => question.options.get(*one)?.preview.clone(),
        _ => None,
    });
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .px_2()
                .pt_2()
                .pb_1()
                .when_some(question.header.clone(), |b, header| {
                    b.child(
                        div()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(RADIUS_MD))
                            .bg(alpha(SKY, 0x26))
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(SKY_300))
                            .child(header),
                    )
                })
                .child(
                    div()
                        .mt_1()
                        .w_full()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_100())
                        .child(question.question.clone()),
                )
                .when(multi, |b| {
                    b.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(NEUTRAL_500())
                            .child("いくつでも選べます"),
                    )
                }),
        )
        .children(options)
        .children(own)
        .when_some(preview, |b, preview| {
            b.child(
                div()
                    .id(SharedString::from(format!("preview-{index}-{q}")))
                    .debug_selector(move || format!("question-preview-{q}"))
                    .mx_2()
                    .mt_1()
                    .max_h(px(240.))
                    .overflow_y_scroll()
                    .px(px(10.))
                    .py_2()
                    .rounded(px(RADIUS_MD))
                    .bg(rgba(0x0000004d))
                    .font_family(MONO)
                    .text_size(px(11.))
                    .leading_relaxed()
                    .text_color(NEUTRAL_300())
                    .child(mono_text(preview)),
            )
        })
}

/// The working servers while the Beta feature senju is enabled: the questions of screen tools then have cards of their
/// own, which name the sessions by them.
pub(super) fn screen_cards(live: &Live) -> Option<&[MachineInfo]> {
    live.machines
        .beta_enabled(SENJU)
        .then_some(live.machines.list.as_slice())
}

/// What a question of a screen tool's card shows (gasho-web's `ScreenCard`): its place among the cards, the request and
/// what it asks for, the working servers that name the session that operates the Senju, the agent that asks, what is
/// put before its heading, and whether it sends nothing now.
struct ScreenAsks<'a> {
    index: usize,
    request: &'a PermissionRequestInfo,
    ask: &'a ScreenAsk,
    machines: &'a [MachineInfo],
    agent: &'a str,
    prefix: &'a str,
    held: bool,
}

/// A question of a session's screen tools (gasho-web's `ScreenCard`): the Senju and the level, answered this once
/// (allow), for the rest of the session (always, which the question's `always` says in Gasho's words), or refused
/// (deny), with words for the agent if any are written. While another session operates the Senju (`holder`), "allow"
/// is not offered: "always" moves the grant to operate to this session.
fn render_screen(
    asks: &ScreenAsks<'_>,
    form: &PermissionForm,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let ScreenAsks {
        index,
        request,
        ask,
        machines,
        agent,
        prefix,
        held,
    } = *asks;
    let idle = !held;
    let field = form.fields.first().cloned();
    let composing = field.as_ref().is_some_and(|f| f.read(cx).is_composing());
    let ready = idle && !composing;
    let refusing = detail.toggled.contains(&format!("revise-{}", request.id));
    let level = senju::level_text(ask.level);
    let note = match &ask.holder {
        Some(holder) => Some(format!(
            "今は「{}」が操作しています。このセッションに移すと、あちらは操作できなくなります。",
            senju::screen_session_name(holder, machines)
        )),
        None => (ask.level == ScreenLevel::Operate).then(|| "操作するには、見るのも含みます。".to_owned()),
    };
    let head = div()
        .flex()
        .items_start()
        .gap_2()
        .px_3()
        .pt(px(10.))
        .child(
            div()
                .flex_none()
                .mt(px(2.))
                .child(icon("monitor-smartphone", 16., rgb(AMBER_400))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .tw_text_xs()
                        .text_color(rgb(AMBER_300))
                        .child(format!("{prefix}画面の許可")),
                )
                .child(
                    div()
                        .debug_selector(|| "screen-ask".into())
                        .mt(px(2.))
                        .min_w_0()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .child(format!("{} の画面を{level}", ask.device_name)),
                )
                .when_some(note, |b, note| {
                    b.child(
                        div()
                            .debug_selector(|| "screen-note".into())
                            .mt_1()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(note),
                    )
                }),
        );
    let speaker = agent_speaker(agent).to_owned();
    let (back, close, open) = (request.id.clone(), request.id.clone(), request.id.clone());
    // 断る sends "deny", with what was written or without it.
    let refused_label = match detail.answers.get(&request.id) {
        Some(Answer::Sending {
            pressed: Pressed::Deny | Pressed::Revise,
            ..
        }) => SharedString::from("送信中…"),
        _ => "断る".into(),
    };
    let body = if refusing {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .px_3()
            .pt(px(10.))
            .pb(px(10.))
            .children(field)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        card_button(("screen-refuse", index), refused_label, Look::Deny, ready).when(ready, |b| {
                            b.on_click(cx.listener(move |this, _, _, cx| this.send_back_plan(&back, cx)))
                        }),
                    )
                    .child(
                        card_button(("screen-back", index), "戻る", Look::Quiet, idle).when(idle, |b| {
                            b.on_click(cx.listener(move |this, _, window, cx| this.close_revise(&close, window, cx)))
                        }),
                    )
                    .children(answer_error_note(detail, request, index)),
            )
    } else {
        let answers = senju::screen_answers(ask, request.always.as_deref());
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .px_3()
            .pt(px(10.))
            .pb(px(10.))
            .children(answers.into_iter().enumerate().map(|(at, answer)| {
                let permission = request.id.clone();
                let decision = answer.decision;
                let pressed = match decision {
                    PermissionDecision::Allow => Pressed::Allow,
                    PermissionDecision::Always => Pressed::Always,
                    PermissionDecision::Deny => Pressed::Deny,
                };
                let id = match decision {
                    PermissionDecision::Allow => "screen-allow",
                    _ => "screen-always",
                };
                let look = if at == 0 { Look::Primary } else { Look::Secondary };
                card_button(
                    (id, index),
                    sending_label(detail, request, pressed, answer.label),
                    look,
                    ready,
                )
                .tooltip(tooltip::text(answer.title))
                .when(ready, |b| {
                    b.on_click(cx.listener(move |this, _, _, cx| this.answer(&permission, decision, cx)))
                })
            }))
            .child(
                card_button(("screen-deny", index), refused_label, Look::Deny, ready)
                    .when_some(form.revise.as_ref(), |b, button| b.track_focus(button))
                    .tooltip(tooltip::text(format!(
                        "断ります。このセッションでは聞き直しません。添えた文は {speaker} に伝わります"
                    )))
                    .when(ready, |b| {
                        b.on_click(cx.listener(move |this, _, window, cx| this.open_revise(&open, window, cx)))
                    }),
            )
            .children(answer_error_note(detail, request, index))
    };
    card(AMBER)
        .debug_selector(|| "screen-card".into())
        .child(head)
        .child(body)
}

/// An ExitPlanMode: the plan, to approve in one of two modes, to send back with what to change, or to stop at.
#[allow(clippy::too_many_arguments)]
fn render_plan(
    index: usize,
    request: &PermissionRequestInfo,
    plan: &str,
    form: &PermissionForm,
    detail: &Detail,
    agent: &str,
    prefix: &str,
    held: bool,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let speaker = agent_speaker(agent).to_owned();
    let idle = !held;
    let feedback = form.fields.first().cloned();
    let composing = feedback.as_ref().is_some_and(|f| f.read(cx).is_composing());
    let written = feedback.as_ref().is_some_and(|f| !f.read(cx).text().trim().is_empty());
    let ready = idle && !composing;
    let revise_key = format!("revise-{}", request.id);
    let revising = detail.toggled.contains(&revise_key);
    let approve = |id: &'static str, label: &'static str, mode: PlanMode, pressed: Pressed, look: Look| {
        let permission = request.id.clone();
        card_button((id, index), sending_label(detail, request, pressed, label), look, ready).when(ready, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.approve_plan(&permission, mode, cx)))
        })
    };
    let (back, stop) = (request.id.clone(), request.id.clone());
    let (open_revise, close_revise) = (request.id.clone(), request.id.clone());
    card(VIOLET)
        .child(card_title(
            "clipboard-list",
            VIOLET_400,
            VIOLET_300,
            format!("{prefix}計画の承認"),
        ))
        .child(
            div()
                .px_3()
                .pt_1()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(format!("{speaker} が計画を立てました。この計画で進めますか？")),
        )
        .child(
            div()
                .id(("plan", index))
                .mx_3()
                .mt_2()
                .max_h(px(320.))
                .overflow_y_scroll()
                .px_3()
                .py_2()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .bg(rgba(0x00000033))
                .child(render_markdown(&format!("plan-{}", request.id), plan, detail, cx)),
        )
        .map(|b| {
            if revising {
                b.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .px_3()
                        .pt(px(10.))
                        .pb(px(10.))
                        .children(feedback)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    card_button(
                                        ("plan-send", index),
                                        sending_label(detail, request, Pressed::Revise, "送る"),
                                        Look::Primary,
                                        ready && written,
                                    )
                                    .when(ready && written, |b| {
                                        b.on_click(cx.listener(move |this, _, _, cx| this.send_back_plan(&back, cx)))
                                    }),
                                )
                                .child(
                                    card_button(("plan-back", index), "戻る", Look::Quiet, idle).when(idle, |b| {
                                        b.on_click(cx.listener(move |this, _, window, cx| {
                                            this.close_revise(&close_revise, window, cx);
                                        }))
                                    }),
                                )
                                .children(answer_error_note(detail, request, index)),
                        ),
                )
            } else {
                b.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .pt(px(10.))
                        .pb(px(10.))
                        .child(approve(
                            "plan-auto",
                            "はい、auto モードで進める",
                            PlanMode::Auto,
                            Pressed::Auto,
                            Look::Primary,
                        ))
                        .child(
                            approve(
                                "plan-default",
                                "はい、編集はその都度承認する",
                                PlanMode::Default,
                                Pressed::Default,
                                Look::Secondary,
                            )
                            .tooltip(tooltip::text(EDIT_BY_EDIT)),
                        )
                        .child(
                            card_button(
                                ("plan-revise", index),
                                "直してほしいところを伝える",
                                Look::Secondary,
                                ready,
                            )
                            .when_some(form.revise.as_ref(), |b, button| b.track_focus(button))
                            .when(ready, |b| {
                                b.on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_revise(&open_revise, window, cx);
                                }))
                            }),
                        )
                        .child(
                            card_button(
                                ("plan-stop", index),
                                sending_label(detail, request, Pressed::Deny, "止める"),
                                Look::Quiet,
                                ready,
                            )
                            .tooltip(tooltip::text(STOP_PLAN))
                            .when(ready, |b| {
                                b.on_click(
                                    cx.listener(move |this, _, _, cx| this.answer(&stop, PermissionDecision::Deny, cx)),
                                )
                            }),
                        )
                        .children(answer_error_note(detail, request, index)),
                )
            }
        })
}

/// The work a session started from Gasho runs in the background, each to stop, and all at once when there are several.
fn render_background(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let tasks = &session.background;
    let enabled = machine.connected && detail.stopping.is_none();
    let stopping_all = matches!(&detail.stopping, Some((_, None)));
    let now = now_ms();
    // `STOP` (`panel.tsx`): quiet until pointed at, then red over `duration-150`. While it cannot be pressed
    // (`disabled:pointer-events-none`), the pointer finds nothing: no red, and nothing said of it.
    let stop_button = |id: gpui::ElementId, label: &'static str, color: gpui::Rgba, title: &'static str| {
        div()
            .id(id)
            .flex_none()
            .whitespace_nowrap()
            .h(px(32.))
            .flex()
            .items_center()
            .px(px(10.))
            .rounded(px(RADIUS_LG))
            .text_size(px(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(color)
            .map(|b| {
                if enabled {
                    b.cursor_pointer().tooltip(tooltip::text(title))
                } else {
                    b.opacity(0.4)
                }
            })
            .hover_colors(if enabled {
                HoverColors::default()
                    .bg(gpui::transparent_black(), alpha(RED_500, 0x1a))
                    .text(color, rgb(RED_300))
            } else {
                HoverColors::default()
            })
            .child(label)
    };
    let body = div()
        .flex()
        .flex_col()
        .child(
            div()
                .min_h(px(40.))
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .pl(px(14.))
                .pr(px(6.))
                .child(pinging_dot("background-ping", SKY_400, 8.).over(layer))
                .child(
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_400())
                        .child("バックグラウンドで実行中"),
                )
                .child(
                    div()
                        .flex_none()
                        .px(px(6.))
                        .rounded_full()
                        .bg(rgba(0xffffff14))
                        .text_size(px(10.5))
                        .tabular_nums()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_400())
                        .child(tasks.len().to_string()),
                )
                .child(div().flex_1())
                .when(tasks.len() > 1, |b| {
                    b.child(
                        stop_button(
                            "stop-all".into(),
                            if stopping_all {
                                "止めています…"
                            } else {
                                "すべて止める"
                            },
                            NEUTRAL_500(),
                            "バックグラウンドで動いているものを、すべて止めます",
                        )
                        .debug_selector(|| "stop-all".into())
                        .when(enabled, |b| {
                            b.on_click(cx.listener(|this, _, _, cx| this.stop_task(None, cx)))
                        }),
                    )
                }),
        )
        .child(
            div()
                .id("background-tasks")
                .debug_selector(|| "background-tasks".into())
                .max_h(px(176.))
                .overflow_y_scroll()
                .px(px(6.))
                .pb(px(6.))
                .flex()
                .flex_col()
                .children(tasks.iter().enumerate().map(|(i, task)| {
                    let stopping = matches!(&detail.stopping, Some((_, Some(t))) if *t == task.id);
                    let id = task.id.clone();
                    let command = task.command.clone().filter(|c| *c != task.title);
                    div()
                        .id(("background-task", i))
                        .debug_selector(move || format!("background-task-{i}"))
                        .min_h(px(48.))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_2()
                        .py(px(6.))
                        .rounded(px(RADIUS_XL))
                        // `hover:bg-white/[0.04]`, at once: `PANEL_ROW` has no transition.
                        .hover_now(|b| b.bg(rgba(0xffffff0a)))
                        .child(
                            div()
                                .flex_none()
                                .size(px(32.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(RADIUS_LG))
                                .bg(rgba(0xffffff0d))
                                .border_1()
                                .border_color(rgba(0xffffff0f))
                                .child(icon(task_icon(task), 16., NEUTRAL_300())),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .id(("background-task-title", i))
                                        .truncate()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(NEUTRAL_100())
                                        .tooltip(tooltip::text(task.title.clone()))
                                        .child(task.title.clone()),
                                )
                                .child(
                                    task_line(task, now)
                                        .id(("background-task-note", i))
                                        .tw_text_xs()
                                        .text_color(NEUTRAL_500())
                                        .when_some(command, |b, command| b.tooltip(tooltip::text(command))),
                                ),
                        )
                        .child(
                            stop_button(
                                ("stop-task", i).into(),
                                if stopping { "止めています…" } else { "止める" },
                                NEUTRAL_300(),
                                "Claude Code のタスクの一覧で止めます。止めたことは Claude に伝わります",
                            )
                            .debug_selector(move || format!("stop-task-{i}"))
                            .border_1()
                            .border_color(rgba(0xffffff14))
                            .when(enabled, |b| {
                                b.on_click(cx.listener(move |this, _, _, cx| this.stop_task(Some(id.clone()), cx)))
                            }),
                        )
                })),
        )
        // What the last stop said (`border-t border-white/[0.06] px-3.5 py-2 text-xs`).
        .children(detail.stop_said.as_ref().map(|(said, error)| {
            div()
                .border_t_1()
                .border_color(rgba(0xffffff0f))
                .px(px(14.))
                .py_2()
                .tw_text_xs()
                .text_color(rgb(if *error { RED_400 } else { AMBER_400 }))
                .child(said.clone())
        }));
    motion::panel(
        "background-panel",
        div().mb_2().flex().flex_col().p(px(1.)),
        panel_face(),
        RADIUS_2XL,
        body,
    )
}

fn task_icon(task: &BackgroundTask) -> &'static str {
    match task.kind.as_str() {
        "monitor" => "radio",
        "agent" => "bot",
        "workflow" => "workflow",
        _ => "square-terminal",
    }
}

/// Its kind, since when it runs, and its command when that is not its title, in the monospaced font (`TaskLine`).
fn task_line(task: &BackgroundTask, now: f64) -> Div {
    let (said, command) = reply_card::task_words(task, now);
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

/// A hibernated session coming back, or why it could not, with a button to try again.
fn render_hibernation(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if !machine.connected {
        return None;
    }
    let failed = session.hibernation.as_deref() == Some("hibernated") && session.resume_error.is_some();
    let text = match (session.hibernation.as_deref(), &session.resume_error) {
        (Some("resuming"), _) => format!("{} を再開しています。", agent_name(session.agent())),
        (Some("hibernated"), Some(error)) => format!("再開できませんでした：{error}"),
        _ => return None,
    };
    let waking = detail.waking.is_some();
    Some(
        div()
            .mb(px(6.))
            .px_3()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_1()
            .tw_text_xs()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(rgb(if failed { DESTRUCTIVE() } else { MUTED_FG() }))
                    .child(text),
            )
            .when(failed, |b| {
                b.child(
                    div()
                        .id("wake")
                        .flex_none()
                        .whitespace_nowrap()
                        .px_2()
                        .py_1()
                        .rounded(px(RADIUS_SM))
                        .bg(rgba(0xffffff14))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .when(waking, |b| b.opacity(0.5))
                        .hover_now(move |b| if waking { b } else { b.bg(rgba(0xffffff24)) })
                        .when(!waking, |b| {
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.wake(cx)))
                        })
                        .child("もう一度再開"),
                )
            })
            .into_any_element(),
    )
}

/// The model and effort buttons of a message box: the session screen's, with the button of the `tools` while the
/// Beta feature prompt-tools is enabled, or a chat's (gasho-web's MessageInput, `pickers`).
pub(super) enum Buttons {
    Session(Option<Pickers>),
    Chat(Option<Pickers>),
}

impl Buttons {
    pub(super) fn of(machine: &MachineInfo, session: &SessionInfo, detail: &Detail, tools: bool) -> Self {
        if session.profile != Some(SessionProfile::Chat) {
            return Self::Session(pickers::session_pickers(
                machine,
                session,
                &detail.picks,
                now_ms(),
                tools,
            ));
        }
        Self::Chat(pickers::pickers(machine, session, &detail.picks))
    }

    /// The buttons drawn, if any.
    pub(super) fn pickers(self) -> Option<Pickers> {
        match self {
            Self::Session(pickers) | Self::Chat(pickers) => pickers,
        }
    }

    /// What the chat's buttons switch when sending.
    fn note(&self) -> Option<String> {
        match self {
            Self::Chat(Some(pickers)) => pickers.note.clone(),
            _ => None,
        }
    }
}

/// What the row of buttons of the message box has, besides what the session itself tells.
struct Toolbar {
    buttons: Buttons,
    /// The box offers the work in the background: not while the conversation shows it, nor in a chat's box.
    background: bool,
    /// The pages' parts at the top of the box ([`page_top`]).
    top: Option<AnyElement>,
}

/// What the message box says while it is empty, where the conversation is not shown in pages.
pub(super) const PROMPT_PLACEHOLDER: &str = "Agent への指示を入力…";

/// What a chat's box says while it is empty (gasho-web's MessageInput).
pub(super) const CHAT_PLACEHOLDER: &str = "メッセージを入力…";

/// The pages' parts at the top of a box of [`RADIUS_COMPOSER`] (`-mx-2 -mt-2`): over its padding, to its sides.
fn top_edge(top: AnyElement) -> Div {
    div().mx(px(-8.)).mt(px(-8.)).flex().flex_col().child(top)
}

/// Whether the message box offers the work in the background: not while the conversation shows it (drawn in pages,
/// `paged`), nor in a chat's box.
pub(super) fn offers_background(live: &Live, paged: bool) -> bool {
    let chat = live
        .open_session()
        .is_some_and(|(_, session)| session.profile == Some(SessionProfile::Chat));
    !chat && !reply_card::background_in_conversation(live, paged)
}

/// Whether the box has the background tasks' button (`views/session.tsx`), where it `offers` the work in the background.
pub(super) fn background_toggle(machine: &MachineInfo, session: &SessionInfo, offers: bool) -> bool {
    session.managed && machine.can_do(session.agent(), "background") && !session.background.is_empty() && offers
}

/// Whether the send button stops the agent's work (`stopShown`), and whether it sends what the box holds, `text`
/// (`canSend`): it is disabled while it does neither (`disabled={!sendReady}`).
pub(super) fn send_ready(machine: &MachineInfo, session: &SessionInfo, detail: &Detail, text: &str) -> (bool, bool) {
    let managed = session.managed;
    let attachments = detail.attachments.len();
    let stop = attachment::is_stop_shown(session.status == SessionStatus::Busy, managed, text, attachments);
    let ready = managed
        && machine.connected
        && (attachments == 0 || attachment::allows_attachments(machine, session))
        && attachment::can_send(text, attachments, over_limit(text));
    (stop, ready)
}

fn render_prompt(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    input: Entity<TextInput>,
    view: &View<'_>,
    toolbar: Toolbar,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let text = input.read(cx).text().to_owned();
    let shell = session.allows_shell(machine) && is_shell_input(&text);
    let managed = session.managed;
    let busy = session.status == SessionStatus::Busy;
    let attachments_len = detail.attachments.len();
    let (stop, ready) = send_ready(machine, session, detail, &text);
    // gasho-web tells the message box of a session it did not start nothing of its work.
    let streaming = managed && busy;
    let allow_attachments = attachment::allows_attachments(machine, session);
    let can_attach =
        managed && machine.connected && allow_attachments && !shell && attachments_len < attachment::MAX_FILES;
    let session_buttons = matches!(toolbar.buttons, Buttons::Session(_));
    // A chat's box has no hints under it: it says how long the text is beside its send button once near the limit.
    let count = input_len(&text);
    let near_limit = !session_buttons && count > MAX_INPUT * 85 / 100;
    // The model and effort buttons: the session screen's (gasho-web's `Composer`, with the effort level in a menu), or
    // a chat's. Neither is pressed while the working server is offline (`disabled={offline}`).
    let pickers = match &toolbar.buttons {
        Buttons::Session(Some(pickers)) | Buttons::Chat(Some(pickers)) => pickers::render(
            pickers,
            managed && machine.connected,
            view.popover,
            view.wide,
            pickers::Keys {
                focus: view.toolbar,
                active: view.list_active,
            },
            &Listeners::of(cx),
        ),
        _ => Vec::new(),
    };
    // gasho-web's `softBtn`, which shrinks while pressed where it `shrinks` (`active:scale-[0.94]`).
    // `lit`: open (`data-[state=open]:` and the background tasks' `open &&`), in the colors it has under the pointer.
    // `fill` puts what it holds in it, the icons in `fill`'s color: they take the text's (`currentColor`).
    let tool = |id: &'static str, enabled: bool, shrinks: bool, lit: bool, fill: ToolFill| {
        div()
            .id(id)
            .relative()
            .flex_none()
            .h(px(36.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .rounded(px(12.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .when(enabled, |b| b.cursor_pointer())
            .press(if enabled && shrinks { 0.94 } else { 1. }, Tween::TRANSITION)
            .hover_along(move |b, hovered| {
                let (bg, fg) = soft_button(enabled, lit, hovered);
                fill(b.bg(bg).text_color(fg), fg)
            })
            .when(!enabled, |b| b.opacity(0.4))
    };
    let on = Listeners::of(cx);
    let slash = view.slash.clone().map(|slash| SlashList {
        active: detail
            .slash_active
            .map(|at| at.min(slash.found.len().saturating_sub(1))),
        slash,
    });
    let emoji = view.emoji.clone().map(|(found, typed)| EmojiList {
        active: detail.emoji_active.min(found.len().saturating_sub(1)),
        found,
        typed,
    });
    let droppable = managed && machine.connected && allow_attachments && !shell;
    // Files are taken where they are dropped on the box only (`dragProps`), as it shows.
    let on_drop = cx.listener(|this, paths: &ExternalPaths, _, cx| this.drop_paths(paths.paths().to_vec(), cx));
    let message_box = div()
        .debug_selector(|| "message-box".into())
        .relative()
        // Caught on its way in: the text field keeps its own clicks to itself.
        .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
            if event.button == MouseButton::Left {
                this.back_in_box(cx);
            }
        }))
        .flex()
        .flex_col()
        .p_2()
        .rounded(px(RADIUS_COMPOSER))
        .bg(SURFACE())
        // `disabled && "opacity-60"`: a session not started by Gasho, or one whose working server is offline.
        .when(!managed || !machine.connected, |b| b.opacity(0.6))
        .children(toolbar.top.map(|top| top_edge(top).mb_1()))
        .child(render_slash(slash, detail.slash_scroll.clone(), &on))
        .child(render_emoji(emoji, detail.emoji_scroll.clone(), &on))
        .child(render_attachments(detail, &on))
        .child(if managed {
            fit_height(
                "prompt-height",
                DurationSpring::COMPOSER_HEIGHT,
                // gasho-web's `shellMode && "font-mono"`.
                div()
                    .min_h(px(40.))
                    .when(shell, |b| b.font_family(MONO))
                    .capture_key_down(cx.listener(Root::flip_from_box))
                    .child(input),
            )
            .into_any_element()
        } else {
            div()
                .min_h(px(40.))
                .px_3()
                .py_2()
                .text_size(px(15.))
                .text_color(NEUTRAL_500())
                .child("Gasho からは入力できません")
                .into_any_element()
        })
        .child(
            div()
                .mt_1()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(2.))
                        .when(shell, |b| {
                            b.child(
                                div()
                                    .flex_none()
                                    .h(px(32.))
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .px(px(10.))
                                    .rounded(px(RADIUS_LG))
                                    .bg(alpha(AMBER, 0x26))
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(AMBER_300))
                                    .child(div().font_family(MONO).font_weight(FontWeight::SEMIBOLD).child("!"))
                                    .child("シェル"),
                            )
                        })
                        .when(allow_attachments, |b| {
                            b.child(
                                div()
                                    .id("attach-files")
                                    .when(can_attach, |b| b.track_focus(&view.toolbar.attach))
                                    .flex_none()
                                    .size(px(36.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(12.))
                                    // `softBtn`: not while it is disabled (`disabled:pointer-events-none`).
                                    .press(if can_attach { 0.94 } else { 1. }, Tween::TRANSITION)
                                    .hover_along(move |b, hovered| {
                                        let (bg, color) = soft_button(can_attach, false, hovered);
                                        b.bg(bg).child(pressed_icon(icon("paperclip", 18., color)))
                                    })
                                    .when(can_attach, |b| {
                                        b.cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| this.pick_attachments(cx)))
                                    })
                                    .when(!can_attach, |b| b.opacity(0.4))
                                    // `focusRing`: `focus-visible:ring-2 dark:focus-visible:ring-white/40`.
                                    .focus_ring(can_attach.then_some(&view.toolbar.attach))
                                    .ring_color(alpha(0xffffff, 0x66)),
                            )
                        })
                        .children(pickers)
                        .when(background_toggle(machine, session, toolbar.background), |b| {
                            let background_spinner = spinner("background-spinner", "loader-circle", 16., rgb(SKY_400))
                                .over(view.layers.root);
                            let background_count = session.background.len();
                            let focus = &view.toolbar.background;
                            // The background tasks' button (`views/session.tsx`): it does not shrink. Lit while
                            // its list is open.
                            let toggle = tool(
                                "toggle-background",
                                true,
                                false,
                                detail.background_open,
                                Box::new(move |b, _| b.child(background_spinner).child(format!("{background_count}"))),
                            )
                            .debug_selector(|| "toggle-background".into())
                            .tooltip(tooltip::text(if detail.background_open {
                                "バックグラウンドで実行中の一覧を隠す"
                            } else {
                                "バックグラウンドで実行中の一覧を出す"
                            }))
                            .tabular_nums();
                            let toggled = act(cx, |this, _, cx| this.toggle_background(cx));
                            b.child(
                                presses(toggle, focus, BUTTON_KEYS, toggled)
                                    // `BUTTON`'s `focus-visible:ring-2 focus-visible:ring-white/40`.
                                    .focus_ring(Some(focus))
                                    .ring_color(alpha(0xffffff, 0x66)),
                            )
                        }),
                )
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_2()
                        .when(near_limit, |b| {
                            b.child(
                                div()
                                    .debug_selector(|| "chat-count".into())
                                    .text_size(px(11.5))
                                    .line_height(px(17.25))
                                    .tabular_nums()
                                    .text_color(rgb(if count > MAX_INPUT {
                                        rgb(ROSE_500)
                                    } else {
                                        NEUTRAL_500()
                                    }))
                                    .child(format!("{count}/{MAX_INPUT}")),
                            )
                        })
                        .child(send_button(stop, ready, streaming, detail, view, cx)),
                ),
        );
    div()
        .relative()
        .flex()
        .flex_col()
        .child(motion::Glow::new(streaming, view.layers.beneath))
        // Its ring lights as the focus comes within the box, over `transition-[box-shadow] duration-200`.
        .child(lit_along(
            "message-box-focus",
            view.focus_within,
            Tween::TRANSITION.lasting(200),
            move |_, along| {
                let message_box = message_box.shadow(box_shadows(shell, along));
                if droppable {
                    DropTarget::new("drop-files", message_box.on_drop(on_drop), RADIUS_COMPOSER).into_any_element()
                } else {
                    message_box.into_any_element()
                }
            },
        ))
}

/// What puts what a button of the toolbar holds in it, given the color its icons take.
type ToolFill = Box<dyn FnOnce(PressedElement<Stateful<Div>>, Hsla) -> PressedElement<Stateful<Div>>>;

/// The message box's frame and shadow, both box-shadows as gasho-web draws them (4rtofl/Gasho.Web#336): `ring-1` in
/// [`box_border`]'s color, out from its edge so that it moves nothing in it, over
/// `shadow-[0_1px_2px_rgba(0,0,0,0.04),0_18px_40px_-24px_rgba(0,0,0,0.25)]`, whose first is drawn over the other.
fn box_shadows(shell: bool, along: f32) -> Vec<BoxShadow> {
    with_ring(
        vec![
            css_shadow(0., 18., 40., -24., hsla(0., 0., 0., 0.25)),
            css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)),
        ],
        1.,
        box_border(shell, along),
    )
}

/// The color of the message box's ring, `along` of the way to its color while the box has the focus:
/// `ring-white/[0.09] focus-within:ring-white/25`, and in a shell command `ring-amber-400/40
/// focus-within:ring-amber-400/60`.
fn box_border(shell: bool, along: f32) -> Hsla {
    let (rest, focused) = if shell {
        (alpha(AMBER_400, 0x66), alpha(AMBER_400, 0x99))
    } else {
        (rgba(0xffffff17), rgba(0xffffff40))
    };
    mix_oklab(rest.into(), focused.into(), along)
}

/// The background and the color of a button of the toolbar (`softBtn`, and `BUTTON` of `session-controls.tsx`),
/// `hovered` of the way to theirs under the pointer: `text-neutral-500 hover:bg-white/[0.07] hover:text-neutral-100`,
/// over `duration-150`. `lit`: in those while open. A disabled one does not change.
fn soft_button(enabled: bool, lit: bool, hovered: f32) -> (Hsla, Hsla) {
    let along = if !enabled {
        0.
    } else if lit {
        1.
    } else {
        hovered
    };
    (
        mix_oklab(Hsla::transparent_black(), rgba(0xffffff12).into(), along),
        mix_oklab(NEUTRAL_500().into(), NEUTRAL_100().into(), along),
    )
}

/// The send button, and the stop button it turns into while the agent works, with the ring that turns round it then
/// (`prompt-input.tsx`): it grows under the pointer while it stops (`whileHover`), and shrinks while held down
/// (`whileTap`). While the ring turns, the window's layer draws it with the button's face over it. Tab comes to it
/// while it can be pressed (`disabled={!sendReady}`), and Enter and Space press it.
fn send_button(
    stop: bool,
    ready: bool,
    streaming: bool,
    detail: &Detail,
    view: &View<'_>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let lit = stop || ready;
    // `focusRing`'s `focus-visible:ring-2 dark:focus-visible:ring-white/40`, round the face as it rounds and shrinks.
    let focus = view.toolbar.send.clone();
    let ringed = lit.then(|| focus.clone());
    let hovered = stop && detail.send_hovered;
    // Neither grows nor shrinks where the OS asks for less motion (`!reduce`).
    let still = motion_reduced(cx);
    let pressed = lit && detail.send_pressed && !still;
    let layer = view.layers.root.clone();
    let colors = Timing::from(Tween::TRANSITION.lasting(200));
    div()
        .id("send")
        .debug_selector(|| "send".into())
        .relative()
        .flex_none()
        .size(px(40.))
        .when(lit, |b| {
            let send_or_stop = act(cx, |this, _, cx| this.send_or_stop(cx));
            presses(b.cursor_pointer(), &focus, BUTTON_KEYS, send_or_stop)
        })
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
            point_at_send(this, |detail| &mut detail.send_hovered, *hovered, cx)
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| point_at_send(this, |detail| &mut detail.send_pressed, true, cx)),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| point_at_send(this, |detail| &mut detail.send_pressed, false, cx)),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| point_at_send(this, |detail| &mut detail.send_pressed, false, cx)),
        )
        .with_transitions(
            "send-look",
            [
                if hovered && !still { 1.08 } else { 1. },
                if pressed { 0.92 } else { 1. },
                if stop { 14. } else { 20. },
                if lit { 1. } else { 0. },
                if hovered { 1. } else { 0. },
                if stop { 0. } else { 1. },
                if stop { 1. } else { 0. },
                if streaming { 1. } else { 0. },
                if streaming { 1. } else { 0.85 },
            ],
            [
                Spring::SNAPPY.into(),
                DurationSpring::SEND_BUTTON.into(),
                DurationSpring::SEND_BUTTON.into(),
                colors,
                colors,
                DurationSpring::SEND_ARROW.into(),
                DurationSpring::STOP_SQUARE.into(),
                motion::fade(200),
                motion::shift(200),
            ],
            move |b, [hover, tap, radius, lit, hot, arrow, square, ring_opacity, ring_scale]| {
                let look = motion::SendLook {
                    scale: hover * tap,
                    radius,
                    lit,
                    hot,
                    arrow,
                    square,
                };
                let ring = (ring_opacity, ring_scale * hover);
                let place = div().absolute().left(px(-motion::RING_OUT)).top(px(-motion::RING_OUT));
                if streaming {
                    let turning = motion::turning_ring("send-ring", ring, look, ringed.clone());
                    b.child(place.child(turning.over(&layer)))
                } else {
                    b.when(ring_opacity > 0., |b| {
                        b.child(place.child(motion::send_ring(ring.0, ring.1, 0.)))
                    })
                    .child(motion::send_face(look, ringed.as_ref()))
                }
            },
        )
}

/// Sets what the pointer does to the send button (`state`, of the open session's screen) to `to`, drawing the window's
/// state again only where that changes it: a button let go anywhere in the window lets it go.
fn point_at_send(root: &mut Root, state: impl FnOnce(&mut Detail) -> &mut bool, to: bool, cx: &mut Context<Root>) {
    let Some(detail) = root.detail_mut() else {
        return;
    };
    let state = state(detail);
    if *state != to {
        *state = to;
        cx.notify();
    }
}

/// How tall a row of the "/" and ":" lists is.
const SUGGESTION_ROW: f32 = 38.;
/// The room around the rows of the "/" and ":" lists.
const SUGGESTION_PAD: f32 = 6.;

/// The skills the "/" list shows, and which of them is picked.
#[derive(Clone, Debug, PartialEq)]
struct SlashList {
    slash: SlashView,
    /// The row chosen by ↑↓ or the pointer: none until then.
    active: Option<usize>,
}

/// The emoji the ":" list shows, how long the name typed is, and which of them is picked.
#[derive(Clone, Debug, PartialEq)]
struct EmojiList {
    found: Vec<emoji::Match>,
    typed: usize,
    active: usize,
}

/// Scrolls a "/" or ":" list to its row `row`. The highlight that glides to the picked row comes before the rows.
pub(super) fn scroll_to_suggestion(scroll: &ScrollHandle, row: usize) {
    scroll.scroll_to_item(row + 1);
}

/// The skills the "/" written could be, over the message box: ↑↓ pick one, Tab or Enter puts it in, Esc closes.
fn render_slash(list: Option<SlashList>, scroll: ScrollHandle, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let on = on.clone();
    presence("slash", list, motion::SUGGESTIONS, move |list, look| {
        let SlashView { found, typed, note } = list.slash.clone();
        let listed = !found.is_empty();
        let rows = if !listed {
            // `px-4 py-3`, outside the rows' `p-1.5`.
            vec![
                div()
                    .debug_selector(|| "slash-note".into())
                    .m(px(-SUGGESTION_PAD))
                    .px_4()
                    .py_3()
                    .text_size(px(12.5))
                    .text_color(NEUTRAL_500())
                    .children(note)
                    .into_any_element(),
            ]
        } else {
            found
                .into_iter()
                .enumerate()
                .map(|(i, (skill, at))| {
                    let name = format!("/{}", skill.name);
                    let picked = skill.clone();
                    suggestion(("slash", i))
                        .on_mouse_move(on.listener(move |this, _, _, cx| this.hover_slash(i, cx)))
                        .on_click(on.listener(move |this, _, _, cx| this.pick_skill(&picked, cx)))
                        .child(
                            div()
                                .flex_none()
                                .max_w(gpui::relative(0.6))
                                .truncate()
                                .font_family(MONO)
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(NEUTRAL_100())
                                .map(|b| match typed_range(&name, at, typed) {
                                    // `Typed`: the part of the name typed is underlined.
                                    Some(range) if name.is_ascii() => {
                                        b.child(StyledText::new(name).with_highlights([(range, typed_underline())]))
                                    }
                                    _ => b.child(mono_text(name)),
                                }),
                        )
                        .when_some(skill.description.clone(), |b, description| {
                            b.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .text_color(NEUTRAL_500())
                                    .child(description),
                            )
                        })
                        .into_any_element()
                })
                .collect()
        };
        let active = list.active.filter(|_| listed);
        suggestions("slash-list", &scroll, look, active, rows)
    })
}

/// Where in `shown` ("/" and the name) the text typed is, `typed` long from `at` in the name; `None` when that is
/// not within it.
fn typed_range(shown: &str, at: usize, typed: usize) -> Option<std::ops::Range<usize>> {
    let range = 1 + at..1 + at + typed;
    (typed > 0 && shown.get(range.clone()).is_some()).then_some(range)
}

/// The underline of what was typed in a row of the "/" or ":" list: `underline decoration-neutral-400
/// underline-offset-[3px]`.
fn typed_underline() -> HighlightStyle {
    HighlightStyle {
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: Some(NEUTRAL_400().into()),
            wavy: false,
        }),
        ..HighlightStyle::default()
    }
}

/// The emoji the ":" and name written could be, over the message box: ↑↓ pick one, Tab or Enter puts it in, Esc
/// closes. Each by the name it was found by, with the part typed underlined, as gasho-web's `prompt-input.tsx` lists them.
fn render_emoji(list: Option<EmojiList>, scroll: ScrollHandle, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let on = on.clone();
    presence("emoji", list, motion::SUGGESTIONS, move |list, look| {
        let underline = HighlightStyle {
            underline: Some(UnderlineStyle {
                thickness: px(1.),
                color: Some(NEUTRAL_400().into()),
                wavy: false,
            }),
            ..HighlightStyle::default()
        };
        let rows = list
            .found
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let typed_at = 1 + m.at..1 + m.at + list.typed;
                let picked = m.emoji;
                suggestion(("emoji", i))
                    .on_mouse_move(on.listener(move |this, _, _, cx| this.hover_emoji(i, cx)))
                    .on_click(on.listener(move |this, _, _, cx| this.pick_emoji(picked, cx)))
                    .child(
                        div()
                            .flex_none()
                            .w(px(24.))
                            .flex()
                            .justify_center()
                            .text_size(px(18.))
                            .line_height(px(18.))
                            .child(m.emoji),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(MONO)
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(NEUTRAL_100())
                            .child(StyledText::new(format!(":{}:", m.name)).with_highlights([(typed_at, underline)])),
                    )
                    .into_any_element()
            })
            .collect();
        suggestions("emoji-list", &scroll, look, Some(list.active), rows)
    })
}

/// A row of the "/" or ":" list.
fn suggestion(id: impl Into<gpui::ElementId>) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(SUGGESTION_ROW))
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py(px(6.))
        .rounded(px(12.))
        .cursor_pointer()
}

/// The "/" or ":" list over the message box, at its opacity and as far below its place as `look` has them, with one
/// highlight that glides to the picked row (`active`). The rows are the scroll box's own children, after the
/// highlight, so that ↑↓ scroll to the one they pick ([`scroll_to_suggestion`]).
fn suggestions(
    id: &'static str,
    scroll: &ScrollHandle,
    [opacity, below]: [f32; 2],
    active: Option<usize>,
    rows: Vec<AnyElement>,
) -> AnyElement {
    let highlight = match active {
        Some(row) => div()
            .absolute()
            .left(px(SUGGESTION_PAD))
            .right(px(SUGGESTION_PAD))
            .h(px(SUGGESTION_ROW))
            .rounded(px(12.))
            .bg(rgba(0xffffff12))
            .with_transition("glide", glide_top(row), Spring::GLIDE, |b, top| b.top(px(top)))
            .into_any_element(),
        None => div().absolute().into_any_element(),
    };
    deferred(
        div()
            .id(id)
            .track_scroll(scroll)
            .absolute()
            .bottom_full()
            .left_0()
            .right_0()
            .mb(px(8. - below))
            .max_h(px(256.))
            .overflow_y_scroll()
            .occlude()
            .rounded(px(16.))
            .bg(CARD())
            .border_1()
            .border_color(border())
            .shadow(TwShadow::Xl.layers())
            .p(px(SUGGESTION_PAD))
            .flex()
            .flex_col()
            .opacity(opacity)
            .child(highlight)
            .children(rows),
    )
    .with_priority(1)
    .into_any_element()
}

/// Where the highlight of a "/" or ":" list is over its row `row`, from the top of the list's room for its rows.
fn glide_top(row: usize) -> f32 {
    SUGGESTION_PAD + SUGGESTION_ROW * row as f32
}

/// The background, border and shadow of a popover (`shadow-xl`).
pub(super) fn picker_face() -> gpui::Div {
    div()
        .bg(CARD())
        .border_1()
        .border_color(border())
        .shadow(TwShadow::Xl.layers())
}

/// A row of a picker, marked いま where it is what the session uses `now`.
fn picker_row_now(
    id: impl Into<gpui::ElementId>,
    name: String,
    description: Option<String>,
    on: bool,
    now: bool,
) -> gpui::Stateful<gpui::Div> {
    let name = div()
        .min_w_0()
        .truncate()
        .text_size(px(13.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(NEUTRAL_100())
        .child(name);
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(12.))
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .map(|b| {
                    if now {
                        b.child(div().flex().items_center().gap_2().child(name).child(now_badge()))
                    } else {
                        b.child(name)
                    }
                })
                .when_some(description, |b, d| {
                    b.child(div().mt(px(2.)).tw_text_xs().text_color(NEUTRAL_500()).child(d))
                }),
        )
        .when(on, |b| b.child(icon("check", 16., NEUTRAL_100())))
}

/// The badge いま of what the session uses now, in a list of models (gasho-web's `PromptModel` `badge`).
fn now_badge() -> impl IntoElement {
    div()
        .flex_none()
        .rounded_full()
        .bg(rgba(0xffffff14))
        .px(px(6.))
        .py(px(1.))
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(NEUTRAL_500())
        .child("いま")
}

/// A model of the model list, as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ModelRow {
    pub(super) name: String,
    pub(super) description: Option<String>,
    /// The model picked, or used now.
    pub(super) on: bool,
    /// What the session uses now: marked いま.
    pub(super) now: bool,
    /// What picking it keeps.
    pub(super) pick: Pick,
    /// Lit by the keys or the pointer (`i === active`): on opening, the one picked.
    pub(super) lit: bool,
}

/// The model list over its button, while `rows` shows: it comes in from below its place and from 96%, and goes. As
/// gasho-web's `ModelPicker` (the SDK's MessageInput, a chat's) where it is `wide`: 320px wide, its rows at least 48px
/// tall.
pub(super) fn render_models(rows: Option<Vec<ModelRow>>, wide: bool, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let on = on.clone();
    presence(
        "model-list",
        rows,
        motion::MODEL_LIST,
        move |rows, [opacity, scale, below]| {
            deferred(
                div()
                    .id("model-picker")
                    .debug_selector(|| "model-picker".into())
                    .absolute()
                    .bottom_full()
                    .left_0()
                    .mb(px(8. - below))
                    .w(px(if wide { 320. } else { 288. }))
                    .p(px(1.))
                    .flex()
                    .flex_col()
                    .occlude()
                    .on_mouse_down_out(on.listener(|this, _, _, cx| this.dismiss_popover(cx)))
                    .opacity(opacity)
                    .child(scaled_face(picker_face(), scale, Origin::BottomLeft, 16.))
                    .child(
                        div()
                            .p(px(6.))
                            .flex()
                            .flex_col()
                            .children(rows.iter().enumerate().map(|(i, row)| {
                                let pick = row.pick.clone();
                                picker_row_now(("model", i), row.name.clone(), row.description.clone(), row.on, row.now)
                                    .debug_selector(move || format!("model-row-{i}"))
                                    .when(wide, |b| b.min_h(px(48.)))
                                    // `i === active && bg-white/[0.07]`, `duration-100`.
                                    .when(row.lit, |b| b.bg(rgba(0xffffff12)))
                                    .on_hover(on.listener(move |this, hovered: &bool, _, cx| {
                                        this.hover_list_row(i, *hovered, cx)
                                    }))
                                    .on_click(on.listener(move |this, _, window, cx| {
                                        this.pick_in_list(pick.clone(), window, cx)
                                    }))
                            })),
                    ),
            )
            .with_priority(1)
            .into_any_element()
        },
    )
}

/// Under the message box: how it sends (or what became of the last input), and how much is written.
/// What the session screen says under its message box (`views/session.tsx`, `error ?? warning ?? status`): what became
/// of the last input or stop, else the session's state.
fn status(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    paged: bool,
) -> Option<(SharedString, gpui::Rgba)> {
    if let Some(error) = &detail.error {
        return Some((error.clone(), DESTRUCTIVE()));
    }
    if let Some(notice) = &detail.notice {
        return Some((notice.clone(), rgb(AMBER_400)));
    }
    let text = if !machine.connected {
        "working server がオフラインです。".to_owned()
    } else if session.hibernation.as_deref().is_some_and(|h| !h.is_empty()) {
        // Coming back, or why it could not, is said above the box.
        return None;
    } else if session.pending_inputs > 0 && !(paged && session.queued_inputs.is_some()) {
        format!("送信待ち {} 件。作業が終わったら順に送ります。", session.pending_inputs)
    } else if session.status == SessionStatus::Waiting && session.permission_requests.is_empty() {
        if session.waiting_for.as_deref() == Some("input needed") {
            "この質問は Gasho に届いていないため、端末か公式アプリで答えてください。（質問中の gasho-daemon の再起動や時間切れ、更新前に起動したセッションで起こります）".to_owned()
        } else {
            "確認を待っています。端末か公式アプリで答えてください。".to_owned()
        }
    } else {
        return None;
    };
    Some((text.into(), MUTED_FG()))
}

/// The line of [`status`], `mt-1.5 px-3 text-xs`. Only for a session Gasho started: the other's box says why it takes
/// nothing.
fn render_status(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    paged: bool,
) -> Option<impl IntoElement + use<>> {
    if !session.managed {
        return None;
    }
    let (text, color) = status(machine, session, detail, paged)?;
    Some(
        div()
            .debug_selector(|| "session-status".into())
            .mt(px(6.))
            .px_3()
            .tw_text_xs()
            .text_color(rgb(color))
            .child(text),
    )
}

/// What the session screen says of the inputs that may not have been sent (`views/session.tsx`): the note in amber, and
/// after it on its line 入力欄に戻す and 閉じる (`ml-1.5`, `ml-3`), underlined (`font-medium underline
/// decoration-amber-400/50`). One paragraph, as gasho-web's `<p>`, so that the buttons follow the note's last line.
fn render_unsent(unsent: super::detail::UnsentView, cx: &Context<Root>) -> impl IntoElement + use<> {
    let put_back = if unsent.count > 1 {
        format!("入力欄に戻す（残り {} 件）", unsent.count)
    } else {
        "入力欄に戻す".to_owned()
    };
    let note = super::unknown_sent(unsent.unread);
    // Two spaces and four, about the 6px and 12px of the buttons' margins at `text-xs`.
    let put_back_at = note.len() + 2;
    let dismiss_at = put_back_at + put_back.len() + 4;
    let text = format!("{note}  {put_back}    閉じる");
    let link = |enabled: bool| HighlightStyle {
        font_weight: Some(FontWeight::MEDIUM),
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: Some(alpha(AMBER_400, 0x80).into()),
            wavy: false,
        }),
        fade_out: (!enabled).then_some(0.5),
        ..HighlightStyle::default()
    };
    let put_back_range = put_back_at..put_back_at + put_back.len();
    let dismiss_range = dismiss_at..text.len();
    let styled = StyledText::new(text).with_highlights([
        (put_back_range.clone(), link(unsent.can_put_back)),
        (dismiss_range.clone(), link(true)),
    ]);
    // Where the paragraph was laid out, to find which button a click is on: the paragraph's own click, which a quick
    // press and release does not miss (gpui's `InteractiveText` waits for a frame between them).
    let layout = styled.layout().clone();
    let can_put_back = unsent.can_put_back;
    div()
        .id("composer-unsent")
        .debug_selector(|| "composer-unsent".into())
        .mt(px(6.))
        .px_3()
        .tw_text_xs()
        .text_color(rgb(AMBER_400))
        .on_click(cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
            let Ok(at) = layout.index_for_position(event.position()) else {
                return;
            };
            if can_put_back && put_back_range.contains(&at) {
                this.put_back_unsent(window, cx);
            } else if dismiss_range.contains(&at) {
                this.dismiss_unsent(cx);
            }
        }))
        .child(styled)
}

fn render_hints(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    input: Entity<TextInput>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let text = input.read(cx).text();
    let count = input_len(text);
    let shell = session.allows_shell(machine) && is_shell_input(text);
    let key = |label: &'static str| {
        div()
            .flex_none()
            .h(px(18.))
            .min_w(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .px_1()
            .rounded(px(5.))
            .bg(rgba(0xffffff14))
            .text_size(px(10.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(NEUTRAL_300())
            .child(label)
    };
    // `PromptInput`'s own error (`flashError`) in place of the hint; the session's errors are said on the line below
    // ([`render_status`]).
    let left = if detail.send_failed.is_some() {
        div()
            .debug_selector(|| "send-failed".into())
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(rgb(ROSE_500))
            .child("送れませんでした。入力は欄に戻しました。")
            .into_any_element()
    } else if session.managed {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            // gasho-web's on a desktop: `<Kbd>↵</Kbd> で送信<span class="ml-2" /><Kbd>⇧</Kbd><Kbd>↵</Kbd> で改行`, as
            // the items of `Hint`'s `flex items-center gap-1`.
            .gap_1()
            .child(key("↵"))
            .child(div().flex_none().whitespace_nowrap().child(if shell {
                "でシェルのコマンドを実行"
            } else {
                "で送信"
            }))
            .child(div().flex_none().ml_2())
            .child(key("⇧"))
            .child(key("↵"))
            .child(div().min_w_0().truncate().child("で改行"))
            .into_any_element()
    } else {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .child("Gasho から起動したセッションではないため、入力を送信できません")
            .into_any_element()
    };
    div()
        .debug_selector(|| "hints".into())
        .min_h(px(24.))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .pt_2()
        .tw_text_xs()
        .text_color(NEUTRAL_500())
        .child(left)
        .when(session.managed, |b| {
            b.child(
                div()
                    .flex_none()
                    .tabular_nums()
                    // gasho-web's `over && "text-rose-500"`: red only past the limit.
                    .text_color(rgb(if count > MAX_INPUT {
                        rgb(ROSE_500)
                    } else {
                        NEUTRAL_500()
                    }))
                    .child(format!("{count}/{MAX_INPUT}")),
            )
        })
}

/// A file attached to the message box, as its chip draws it.
#[derive(Clone)]
struct Chip {
    id: u64,
    name: String,
    size: String,
    icon: &'static str,
    thumb: Option<Arc<RenderImage>>,
}

/// Preview chips for files attached to the composer, matching gasho-web's `PromptInput`: the row opens and closes,
/// and each chip comes and goes, the rest moving to where they are laid out anew.
fn render_attachments(detail: &Detail, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let chips: Vec<(usize, Chip)> = detail
        .attachments
        .items()
        .iter()
        .map(|file| {
            let chip = Chip {
                id: file.id,
                name: file.name.clone(),
                size: attachment::format_bytes(file.size),
                icon: attachment::kind_of(&file.name, file.mime.as_deref()).icon_name(),
                thumb: detail.attachment_thumbs.get(&file.id).cloned(),
            };
            (file.id as usize, chip)
        })
        .collect();
    let on = on.clone();
    presence(
        "attachments",
        (!chips.is_empty()).then_some(chips),
        motion::ATTACHMENTS,
        move |chips, [part, opacity]| {
            let on = on.clone();
            let row = presence_list(
                "attachment-chips",
                div().flex().flex_wrap().gap_2().px_1().pb_2(),
                chips.clone(),
                motion::ATTACHMENT,
                move |chip, [opacity, scale]| render_chip(chip, opacity, scale, &on),
            )
            .still_at_first()
            .sliding(DurationSpring::ATTACHMENT);
            div()
                .flex()
                .flex_col()
                .opacity(opacity)
                .child(part_height("attachments-height", part, row))
                .into_any_element()
        },
    )
    .still_at_first()
}

fn render_chip(chip: &Chip, opacity: f32, scale: f32, on: &Listeners<Root>) -> AnyElement {
    let id = chip.id;
    div()
        .flex_none()
        .h(px(48.))
        .max_w_full()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(7.))
        .pl(px(7.))
        .pr(px(5.))
        .opacity(opacity)
        .child(scaled_face(
            div().bg(rgba(0xffffff0d)).border_1().border_color(rgba(0xffffff0f)),
            scale,
            Origin::Center,
            12.,
        ))
        .child(
            div()
                .flex_none()
                .size(px(36.))
                .rounded(px(RADIUS_LG))
                .bg(rgba(0xffffff12))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .map(|b| match chip.thumb.clone() {
                    Some(image) => b.child(img(image).size_full().object_fit(ObjectFit::Cover)),
                    None => b.child(icon(chip.icon, 18., NEUTRAL_500())),
                }),
        )
        .child(
            div()
                .min_w_0()
                .pr_1()
                .flex()
                .flex_col()
                .child(
                    div()
                        .max_w(px(208.))
                        .truncate()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_200())
                        .child(chip.name.clone()),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(11.5))
                        .text_color(NEUTRAL_500())
                        .child(chip.size.clone()),
                ),
        )
        .child(
            div()
                .id(("remove-attachment", id as usize))
                .flex_none()
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_LG))
                .cursor_pointer()
                // `softBtn`'s `active:scale-[0.94]`.
                .press(0.94, Tween::TRANSITION)
                .hover_now(|b| b.bg(rgba(0xffffff14)))
                .on_click(on.listener(move |this, _, _, cx| this.remove_attachment(id, cx)))
                .child(pressed_icon(icon("x", 14., NEUTRAL_500()))),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_to_the_latest_comes_in_from_80_percent_and_6px_below() {
        assert_eq!(to_latest_risen(0.), (0.8, 6.));
        let (scale, below) = to_latest_risen(0.5);
        assert!(
            (scale - 0.9).abs() < 1e-6 && (below - 3.).abs() < 1e-6,
            "{scale} {below}"
        );
        assert_eq!(to_latest_risen(1.), (1., 0.));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod send_tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::super::tests::root_for_test;
    use super::*;

    // gasho-web's stop button keeps its `whileHover` as a message is written under it; gpui's `on_hover` let it go
    // from a key's press.
    #[test]
    fn the_stop_button_under_the_pointer_stays_grown_as_a_message_is_written() {
        use gpui::{Modifiers, TestAppContext};

        use super::super::parts::window_for_test;
        use super::super::{INPUT, Screen};

        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(serde_json::json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy"}]
                }))
                .expect("a machine"),
            ]
            .into();
            root
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
        let hovered = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            root.read_with(cx, |root, _| {
                root.detail_ref().expect("the session is open").send_hovered
            })
        };
        let send = cx.debug_bounds("send").expect("the stop button is drawn");
        cx.simulate_mouse_move(send.center(), None, Modifiers::none());
        assert!(hovered(cx));
        cx.simulate_keystrokes("a");
        assert_eq!(
            root.read_with(cx, |root, cx| root.inputs[INPUT].read(cx).text().to_owned()),
            "a"
        );
        assert!(hovered(cx), "a key leaves it");
    }

    // gasho-web's `whileTap={reduce ? undefined : { scale: 0.92 }}`.
    #[test]
    fn pressed_the_send_button_shrinks_to_92_percent_but_not_where_the_os_asks_for_less_motion() {
        use gpui::{Modifiers, MouseButton, TestAppContext};

        use super::super::anim::set_motion_reduced;
        use super::super::parts::window_for_test;
        use super::super::{INPUT, Screen};

        for (reduce, side) in [(false, 36.8), (true, 40.)] {
            let mut cx = TestAppContext::single();
            let (root, cx) = window_for_test(&mut cx, |cx| {
                set_motion_reduced(cx, reduce);
                let mut root = root_for_test("m1", "s1", cx);
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = vec![
                    serde_json::from_value(serde_json::json!({
                        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                        "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
                    }))
                    .expect("a machine"),
                ]
                .into();
                root
            });
            cx.run_until_parked();
            cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
            cx.simulate_keystrokes("a");
            cx.run_until_parked();
            let send = cx.debug_bounds("send").expect("the send button is drawn");
            cx.simulate_mouse_move(send.center(), None, Modifiers::none());
            cx.simulate_mouse_down(send.center(), MouseButton::Left, Modifiers::none());
            // Once the spring has come to rest.
            cx.executor().advance_clock(std::time::Duration::from_secs(1));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            let face = cx.debug_bounds("send-face").expect("its face is drawn");
            // gpui draws it on whole pixels.
            assert!(
                (face.size.width.as_f32() - side).abs() <= 0.5,
                "reduced {reduce}: {face:?}"
            );
            assert_eq!(face.center(), send.center(), "about its middle");
        }
    }

    #[test]
    fn a_button_let_go_draws_the_window_s_state_again_only_where_it_held_the_send_button_down() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let notified = Rc::new(Cell::new(0));
            let _counting = cx.observe(&root, {
                let notified = notified.clone();
                move |_, _| notified.set(notified.get() + 1)
            });
            let press = |pressed: bool, cx: &mut gpui::App| {
                root.update(cx, |root, cx| {
                    point_at_send(root, |detail| &mut detail.send_pressed, pressed, cx)
                });
            };
            press(false, cx);
            assert_eq!(notified.get(), 0, "let go elsewhere");
            press(true, cx);
            press(false, cx);
            assert_eq!(notified.get(), 2);
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

#[cfg(test)]
mod said_tests {
    use gasho_gpui::state::{MachineInfo, SessionInfo};
    use serde_json::json;

    use super::*;

    // gasho-web's MessageInput: `said?.text ?? status ?? picked?.note`, said in red when it is an error and in amber
    // when it is a warning.
    #[test]
    fn a_chat_says_what_became_of_its_input_before_the_working_server_s_state() {
        let mut machine: MachineInfo =
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).expect("a machine");
        let session: SessionInfo = serde_json::from_value(
            json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy", "pendingInputs": 2}),
        )
        .expect("a session");
        let mut detail = Detail::new("m1", "s1", false);
        let line = |machine: &MachineInfo, detail: &Detail| {
            said(machine, &session, detail, None).map(|(text, color)| (text.to_string(), color))
        };
        assert_eq!(
            line(&machine, &detail),
            Some(("送信待ち 2 件。作業が終わったら順に送ります。".into(), MUTED_FG()))
        );
        machine.connected = false;
        assert_eq!(
            line(&machine, &detail),
            Some(("working server がオフラインです。".into(), MUTED_FG()))
        );
        detail.notice = Some("あとで送ります。".into());
        assert_eq!(
            line(&machine, &detail),
            Some(("あとで送ります。".into(), rgb(AMBER_400)))
        );
        detail.error = Some("セッションが見つかりません。".into());
        assert_eq!(
            line(&machine, &detail),
            Some(("セッションが見つかりません。".into(), DESTRUCTIVE()))
        );

        let idle = SessionInfo {
            pending_inputs: 0,
            ..session.clone()
        };
        machine.connected = true;
        assert_eq!(said(&machine, &idle, &Detail::new("m1", "s1", false), None), None);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod chat_box_tests {
    use std::time::Duration;

    use gasho_gpui::state::{CommandResult, HubToClient};
    use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::input::Nav;
    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::{INPUT, SEND_FAILED_FOR, Screen, Sending};
    use super::answer_tests::titled;
    use super::*;

    /// A window 1200px wide on the session s1, idle, with what `session` says of it besides.
    fn window(app: &mut TestAppContext, session: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            set_session(&mut root, &session);
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    fn set_session(root: &mut Root, session: &Value) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let mut info = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"});
        info.as_object_mut()
            .expect("an object")
            .extend(session.as_object().expect("an object").clone());
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "sessions": [info]
            }))
            .expect("a machine"),
        ]
        .into();
        live.follow_open_session();
    }

    /// Where `selector` is drawn, once what moves has come to rest.
    fn bounds(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.debug_bounds(selector)
    }

    fn type_in(root: &Entity<Root>, text: &str, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.inputs[INPUT].update(cx, |input, cx| input.set_text(text, cx));
        });
    }

    // Just Chat's MessageInput: `PromptInput` with `hint={false}`, in `px-3 pb-3`; the count beside the send button
    // once the text passes 85% of the limit.
    #[test]
    fn a_chat_s_box_has_no_hints_under_it_and_sits_in_just_chat_s_padding() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let session_box = bounds(&root, "message-box", cx).expect("the box is drawn");
        let hints = cx
            .debug_bounds("hints")
            .expect("the session screen's box has its hints");
        assert_eq!(hints.top(), session_box.bottom());
        type_in(&root, &"a".repeat(17_001), cx);
        assert!(bounds(&root, "chat-count", cx).is_none());
        assert!(cx.debug_bounds("chat-said").is_none());

        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"profile": "chat"}));
        let chat_box = bounds(&root, "message-box", cx).expect("the box is drawn");
        assert!(cx.debug_bounds("hints").is_none());
        assert!(cx.debug_bounds("chat-said").is_none());
        assert_eq!(chat_box.left(), session_box.left() + px(12.));
        assert_eq!(chat_box.right(), session_box.right() - px(12.));
        assert_eq!(chat_box.bottom(), hints.bottom() - px(12.));

        type_in(&root, &"a".repeat(17_000), cx);
        assert!(bounds(&root, "chat-count", cx).is_none());
        type_in(&root, &"a".repeat(17_001), cx);
        let count = bounds(&root, "chat-count", cx).expect("the count is drawn");
        let send = cx.debug_bounds("send").expect("the send button is drawn");
        assert_eq!(count.right() + px(8.), send.left());
        // `text-[11.5px]` on the page's lines of 1.5 (17.25px), on whole pixels.
        assert_eq!(count.size.height, px(17.));
    }

    // gasho-web's PromptInput says 「送れませんでした。入力は欄に戻しました。」 for 5 seconds on its line under the box,
    // and MessageInput the error as the working server gave it under that.
    #[test]
    fn a_chat_s_input_not_taken_stays_in_its_box_and_is_said_under_it_for_5_seconds() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"profile": "chat"}));
        type_in(&root, "hi", cx);
        let failed: CommandResult =
            serde_json::from_value(json!({"ok": false, "error": "セッションが見つかりません。"})).expect("a result");
        root.update(cx, |root, cx| {
            root.sending_inputs.push(Sending::for_test(("m1", "s1"), "r1", "hi"));
            root.handle_input_result("r1", &failed, cx);
        });
        let message_box = bounds(&root, "message-box", cx).expect("the box is drawn");
        let flash = cx.debug_bounds("send-failed").expect("said under the box");
        let said = cx.debug_bounds("chat-said").expect("the error is said under that");
        assert_eq!((flash.top(), flash.left()), (message_box.bottom(), message_box.left()));
        assert_eq!(flash.size.height, px(26.));
        assert_eq!((said.top(), said.size.height), (flash.bottom() + px(6.), px(16.)));
        root.read_with(cx, |root, cx| {
            assert_eq!(root.inputs[INPUT].read(cx).text(), "hi");
            let detail = root.detail_ref().expect("the session is open");
            assert_eq!(detail.error.as_deref(), Some("セッションが見つかりません。"));
        });

        cx.executor().advance_clock(SEND_FAILED_FOR - Duration::from_secs(2));
        cx.run_until_parked();
        assert!(cx.debug_bounds("send-failed").is_some(), "4 seconds on");
        assert!(bounds(&root, "send-failed", cx).is_none(), "5 seconds on");
        assert!(cx.debug_bounds("chat-said").is_some());
    }

    // `p-2` and `ring-1` (4rtofl/Gasho.Web#336): the ring is drawn out from the box's edge, so what is in the box is 8px
    // in from it, and the send button in its corner so.
    #[test]
    fn the_box_s_ring_takes_no_room_in_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let message_box = bounds(&root, "message-box", cx).expect("the box is drawn");
        let send = cx.debug_bounds("send").expect("the send button is drawn");
        assert_eq!(
            (send.right(), send.bottom()),
            (message_box.right() - px(8.), message_box.bottom() - px(8.))
        );
    }

    // gasho-web's `submit`: what was sent comes back into the empty box, `PromptInput` says so in place of its hint for
    // 5 seconds, and the session screen says the error as the working server gave it on the line under that.
    #[test]
    fn the_session_screen_puts_an_input_not_taken_back_and_says_so() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let failed: CommandResult =
            serde_json::from_value(json!({"ok": false, "error": "セッションが見つかりません。"})).expect("a result");
        root.update(cx, |root, cx| {
            root.sending_inputs.push(Sending::for_test(("m1", "s1"), "r1", "hi"));
            root.handle_input_result("r1", &failed, cx);
        });
        let hints = bounds(&root, "hints", cx).expect("the hints are drawn");
        let flash = cx.debug_bounds("send-failed").expect("said in place of the hint");
        assert!(hints.contains(&flash.center()));
        let status = cx
            .debug_bounds("session-status")
            .expect("the error is said under the hints");
        assert_eq!(status.top(), hints.bottom() + px(6.));
        root.read_with(cx, |root, cx| {
            assert_eq!(root.inputs[INPUT].read(cx).text(), "hi");
            let detail = root.detail_ref().expect("the session is open");
            assert_eq!(detail.error.as_deref(), Some("セッションが見つかりません。"));
        });
        cx.executor().advance_clock(SEND_FAILED_FOR + Duration::from_millis(10));
        cx.run_until_parked();
        assert!(
            bounds(&root, "send-failed", cx).is_none(),
            "5 seconds on, the hint again"
        );
    }

    // gasho-web's `unsent`: the amber note under the box, with 入力欄に戻す（残り N 件） and 閉じる; 入力欄に戻す puts the
    // oldest back in the box.
    #[test]
    fn inputs_whose_results_were_lost_are_put_back_from_under_the_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        assert!(cx.debug_bounds("composer-unsent").is_none());
        root.update(cx, |root, cx| {
            root.sending_inputs.push(Sending::for_test(("m1", "s1"), "r1", "first"));
            root.sending_inputs
                .push(Sending::for_test(("m1", "s1"), "r2", "second"));
            root.clear_inflight_inputs();
            cx.notify();
        });
        cx.run_until_parked();
        let hints = bounds(&root, "hints", cx).expect("the hints are drawn");
        let unsent = cx.debug_bounds("composer-unsent").expect("the note is drawn");
        assert_eq!(unsent.top(), hints.bottom() + px(6.));
        cx.update(|window, cx| root.update(cx, |root, cx| root.put_back_unsent(window, cx)));
        cx.run_until_parked();
        root.read_with(cx, |root, cx| {
            assert_eq!(root.inputs[INPUT].read(cx).text(), "first");
            assert_eq!(root.unsent[&("m1".to_owned(), "s1".to_owned())].len(), 1);
        });
        root.update(cx, |root, cx| root.dismiss_unsent(cx));
        assert!(bounds(&root, "composer-unsent", cx).is_none());
    }

    // gasho-web's `submit`: the box is emptied and the text is in the history as it is sent, and another can be sent
    // while the first one's result is awaited.
    #[test]
    fn the_box_is_emptied_as_it_sends_and_another_can_be_sent_meanwhile() {
        let (url, next) = ws_hub(&["session.input"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        type_in(&root, "one", cx);
        root.update(cx, |root, cx| root.send_input(cx));
        cx.run_until_parked();
        assert_eq!(next()["text"], "one");
        root.read_with(cx, |root, cx| {
            assert_eq!(root.inputs[INPUT].read(cx).text(), "");
            let key = ("m1".to_owned(), "s1".to_owned());
            assert_eq!(root.prompt_histories[&key].entries(), ["one".to_owned()]);
        });
        type_in(&root, "two", cx);
        let send = bounds(&root, "send", cx).expect("the send button is drawn");
        cx.simulate_click(send.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(next()["text"], "two", "sent while the first one's result is awaited");
        root.read_with(cx, |root, _| assert_eq!(root.sending_inputs.len(), 2));
    }

    // `views/session.tsx`'s `status`: the error, else the warning, else the working server offline, the messages
    // waiting, or what the session waits for.
    #[test]
    fn the_line_under_the_box_says_the_session_s_state_as_gasho_web_s() {
        let machine = |connected: bool| -> MachineInfo {
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": connected})).expect("a machine")
        };
        let session = |extra: Value| -> SessionInfo {
            let mut info = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"});
            info.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            serde_json::from_value(info).expect("a session")
        };
        let mut detail = Detail::new("m1", "s1", false);
        let said = |m: &MachineInfo, s: &SessionInfo, d: &Detail, paged: bool| {
            status(m, s, d, paged).map(|(text, color)| (text.to_string(), color))
        };
        assert_eq!(said(&machine(true), &session(json!({})), &detail, false), None);
        assert_eq!(
            said(&machine(false), &session(json!({"pendingInputs": 2})), &detail, false),
            Some(("working server がオフラインです。".into(), MUTED_FG()))
        );
        assert_eq!(
            said(
                &machine(true),
                &session(json!({"status": "busy", "pendingInputs": 2})),
                &detail,
                false
            ),
            Some(("送信待ち 2 件。作業が終わったら順に送ります。".into(), MUTED_FG()))
        );
        let queued = session(json!({"pendingInputs": 1, "queuedInputs": [{"id": "q1", "text": "それと"}]}));
        assert_eq!(
            said(&machine(true), &queued, &detail, true),
            None,
            "the pages list what waits"
        );
        assert_eq!(
            said(&machine(true), &session(json!({"status": "waiting"})), &detail, false),
            Some((
                "確認を待っています。端末か公式アプリで答えてください。".into(),
                MUTED_FG()
            ))
        );
        let lost = session(json!({"status": "waiting", "waitingFor": "input needed"}));
        assert!(
            said(&machine(true), &lost, &detail, false)
                .unwrap()
                .0
                .starts_with("この質問は Gasho に届いていないため")
        );
        detail.notice = Some("警告".into());
        assert_eq!(
            said(&machine(false), &lost, &detail, false),
            Some(("警告".into(), rgb(AMBER_400)))
        );
        detail.error = Some("止められませんでした。".into());
        assert_eq!(
            said(&machine(false), &lost, &detail, false),
            Some(("止められませんでした。".into(), DESTRUCTIVE()))
        );
    }

    // gasho-web's `disabled={offline}`: while the working server is offline, the box is faded, takes nothing typed,
    // shows no "/" list and picks no model or effort.
    #[test]
    fn the_box_takes_nothing_while_the_working_server_is_offline() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        root.update(cx, |root, cx| {
            if let Some(detail) = root.detail_mut() {
                detail.skills = Some(vec![serde_json::from_value(json!({"name": "review"})).unwrap()]);
            }
            root.inputs[INPUT].update(cx, |input, cx| input.set_text("/re", cx));
        });
        assert!(root.read_with(cx, |root, cx| root.slash_matches(cx).is_some()));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let mut machines = live.machines.list.to_vec();
            machines[0].connected = false;
            live.machines.list = machines.into();
            cx.notify();
        });
        cx.run_until_parked();
        root.read_with(cx, |root, cx| {
            assert!(root.inputs[INPUT].read(cx).is_read_only());
            assert!(root.slash_matches(cx).is_none());
            assert!(root.emoji_matches().is_none());
        });
        assert!(cx.debug_bounds("session-status").is_some(), "says it is offline");
        let model = cx.debug_bounds("pick-model");
        if let Some(model) = model {
            cx.simulate_click(model.center(), Modifiers::none());
            cx.run_until_parked();
            assert_eq!(root.read_with(cx, |root, _| root.popover), None);
        }
    }

    // `prompt-input.tsx`: no row of the "/" list is chosen until ↑↓ choose one; Enter then sends what was typed, and
    // Tab puts the chosen row, or the first.
    #[test]
    fn the_slash_list_chooses_no_row_until_the_arrows_do() {
        let (url, next) = ws_hub(&["session.input"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            if let Screen::Connected(live) = &mut root.screen {
                let mut list = live.machines.list.to_vec();
                list[0].can_list_skills = true;
                live.machines.list = list.into();
            }
            if let Some(detail) = root.detail_mut() {
                detail.skills = Some(vec![
                    serde_json::from_value(json!({"name": "review"})).unwrap(),
                    serde_json::from_value(json!({"name": "release"})).unwrap(),
                ]);
            }
        });
        let typed = |root: &Entity<Root>, text: &str, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                root.inputs[INPUT].update(cx, |input, cx| input.set_text(text, cx));
                root.sync_slash(cx);
            });
        };
        let chosen = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().slash_active)
        };
        let text = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| root.inputs[INPUT].read(cx).text().to_owned())
        };
        typed(&root, "/re", cx);
        assert_eq!(chosen(&root, cx), None);
        let first = root.read_with(cx, |root, cx| {
            format!("/{} ", root.slash_matches(cx).unwrap().found[0].0.name)
        });
        root.update(cx, |root, cx| root.slash_nav(Nav::Up, cx));
        assert_eq!(chosen(&root, cx), Some(1), "↑ chooses the last");
        root.update(cx, |root, cx| root.slash_nav(Nav::Down, cx));
        assert_eq!(chosen(&root, cx), Some(0));
        root.update(cx, |root, cx| root.slash_nav(Nav::Enter, cx));
        assert_eq!(text(&root, cx), first);

        typed(&root, "/rel", cx);
        typed(&root, "/re", cx);
        assert_eq!(chosen(&root, cx), None, "a change of what was typed drops the choice");
        root.update(cx, |root, cx| root.slash_nav(Nav::Tab, cx));
        assert_eq!(text(&root, cx), first, "Tab puts the first");

        typed(&root, "/re", cx);
        root.update(cx, |root, cx| root.slash_nav(Nav::Enter, cx));
        cx.run_until_parked();
        assert_eq!(next()["text"], "/re", "Enter sends what was typed");
    }

    // gasho-web's MessageInput takes no `shell`: "!ls" is a message, which gasho-daemon types so that the chat's
    // agent gets it as one (4rtofl/Gasho.Epic#208).
    #[test]
    fn a_chat_sends_a_text_that_starts_with_an_exclamation_mark() {
        let (url, next) = ws_hub(&["session.input"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({"profile": "chat"}));
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        type_in(&root, "!ls", cx);
        let send = bounds(&root, "send", cx).expect("the send button is drawn");
        cx.simulate_click(send.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(next()["text"], "!ls");
    }

    #[test]
    fn a_chat_s_box_offers_no_work_in_the_background() {
        for (profile, offered) in [(Value::Null, true), (json!("chat"), false)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(
                &mut app,
                json!({"profile": profile, "background": [{"id": "b1", "kind": "shell", "title": "npm test"}]}),
            );
            root.update(cx, |root, _| {
                root.detail_mut().expect("the session is open").background_open = true;
            });
            assert_eq!(bounds(&root, "toggle-background", cx).is_some(), offered, "{profile}");
            assert_eq!(cx.debug_bounds("background-tasks").is_some(), offered, "{profile}");
        }
    }

    // gasho-web's `BackgroundTasks` and `BackgroundToggle`: each stop button says what it does by its `title`, and says
    // nothing while it cannot be pressed (`disabled:pointer-events-none`); the toggle says what it does next.
    #[test]
    fn the_work_in_the_background_says_how_it_is_stopped() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(
            &mut app,
            json!({"background": [
                {"id": "b1", "kind": "shell", "title": "テスト", "command": "npm test"},
                {"id": "b2", "kind": "monitor", "title": "ログを見る"},
            ]}),
        );
        bounds(&root, "background-tasks", cx).expect("the list is open");
        assert!(titled(cx, "stop-task-0"));
        assert!(titled(cx, "stop-all"));
        assert!(titled(cx, "toggle-background"));
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").stopping = Some(("r1".into(), None));
            cx.notify();
        });
        bounds(&root, "background-tasks", cx).expect("the list is open");
        assert!(!titled(cx, "stop-task-0"), "while all are being stopped");
        assert!(!titled(cx, "stop-all"));
    }

    // gasho-web's MessageInput takes no `commands`.
    #[test]
    fn a_chat_s_box_lists_no_skills_after_a_slash() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                for (profile, listed) in [(Value::Null, true), (json!("chat"), false)] {
                    set_session(root, &json!({"profile": profile}));
                    root.detail_mut().expect("the session is open").skills = Some(vec![
                        serde_json::from_value(json!({"name": "review"})).expect("a skill"),
                    ]);
                    root.inputs[INPUT].update(cx, |input, cx| input.set_text("/", cx));
                    assert_eq!(root.slash_matches(cx).is_some(), listed, "{profile}");
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's MessageInput asks for 「メッセージを入力…」; the session screen's box, for an instruction.
    #[test]
    fn a_chat_s_box_asks_for_a_message() {
        for (profile, asks) in [(Value::Null, PROMPT_PLACEHOLDER), (json!("chat"), CHAT_PLACEHOLDER)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, json!({"profile": profile}));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            let placeholder = root.read_with(cx, |root, cx| root.inputs[INPUT].read(cx).placeholder().to_owned());
            assert_eq!(placeholder, asks, "{profile}");
        }
    }

    // gasho-web's MessageInput says nothing of a stop that went well, and of one that did not what went wrong.
    #[test]
    fn a_chat_says_only_what_went_wrong_with_a_stop() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let stop = |root: &mut Root, result: Value| {
                    let Screen::Connected(live) = &mut root.screen else {
                        unreachable!("the tests' window is connected")
                    };
                    let detail = live.detail.as_mut().expect("the session is open");
                    detail.interrupting = Some("r1".into());
                    live.message_for_open_detail(HubToClient::CommandResult {
                        request_id: "r1".into(),
                        machine: "m1".into(),
                        result: serde_json::from_value(result).expect("a result"),
                    });
                    let detail = live.detail.as_ref().expect("the session is open");
                    (
                        detail.error.clone().map(|e| e.to_string()),
                        detail.notice.clone().map(|n| n.to_string()),
                    )
                };
                set_session(root, &json!({"profile": "chat"}));
                assert_eq!(stop(root, json!({"ok": true})), (None, None));
                assert_eq!(
                    stop(root, json!({"ok": false})),
                    (Some("止められませんでした。".into()), None)
                );
                set_session(root, &json!({}));
                assert_eq!(stop(root, json!({"ok": true})), (None, Some("中断しました".into())));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod question_tests {
    use std::time::Duration;

    use gpui::{Bounds, Entity, Focusable, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::Screen;
    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::*;

    /// A window 1200px wide and `tall` high on the session s1, which waits on its questions `questions`.
    fn asked(app: &mut TestAppContext, questions: Value, tall: f32) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "sessions": [{
                        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting",
                        "permissionRequests": [
                            {"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions}
                        ]
                    }]
                }))
                .expect("a machine"),
            ]
            .into();
            live.follow_open_session();
            root
        });
        root.update(cx, |root, cx| root.sync_forms(cx));
        cx.simulate_resize(size(px(1200.), px(tall)));
        settle(&root, cx);
        (root, cx)
    }

    /// Drawn again once what moves has come to rest.
    fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn at(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let center = at(cx, selector).center();
        cx.simulate_click(center, gpui::Modifiers::none());
        settle(root, cx);
    }

    /// What the questions of p1 have chosen: for each, the options and whether the answer written is.
    fn chosen(root: &Entity<Root>, cx: &mut VisualTestContext, question: usize) -> (Vec<usize>, bool) {
        root.read_with(cx, |root, _| {
            let draft = &root.form("p1").expect("p1's form").draft;
            (draft.picked(question).to_vec(), draft.is_other(question))
        })
    }

    fn two_questions() -> Value {
        json!([
            {"question": "どちら？", "header": "方式", "options": [
                {"label": "A", "description": "速い"}, {"label": "B", "preview": "fn b() {}"}
            ]},
            {"question": "どれ？", "multiSelect": true, "options": [
                {"label": "C", "preview": "fn c() {}"}, {"label": "D"}
            ]}
        ])
    }

    // gasho-web's `QuestionField`: of a question that takes one answer, an option or the words written, whichever was
    // chosen last (writing chooses the words, a press of その他's tile too); one that takes several takes both.
    #[test]
    fn a_question_that_takes_one_answer_takes_an_option_or_the_words_not_both() {
        let mut app = TestAppContext::single();
        let (root, cx) = asked(&mut app, two_questions(), 900.);
        click(&root, cx, "option-0-1");
        assert_eq!(chosen(&root, cx, 0), (vec![1], false));

        let field = root.read_with(cx, |root, _| root.form("p1").unwrap().fields[0].clone());
        cx.update(|window, cx| window.focus(&field.read(cx).focus_handle(cx), cx));
        cx.simulate_input("自分で");
        assert_eq!(chosen(&root, cx, 0), (vec![], true), "writing chooses the words");

        click(&root, cx, "option-0-0");
        assert_eq!(
            chosen(&root, cx, 0),
            (vec![0], false),
            "an option chooses no more the words"
        );
        click(&root, cx, "option-0-2");
        assert_eq!(chosen(&root, cx, 0), (vec![], true), "その他's tile");
        click(&root, cx, "option-0-2");
        assert_eq!(chosen(&root, cx, 0), (vec![], true), "a radio button stays chosen");

        click(&root, cx, "option-1-1");
        click(&root, cx, "option-1-2");
        assert_eq!(chosen(&root, cx, 1), (vec![1], true), "several: both");
        click(&root, cx, "option-1-2");
        assert_eq!(chosen(&root, cx, 1), (vec![1], false), "a checkbox no more");
        let answered = root.read_with(cx, |root, _| root.form("p1").unwrap().draft.answered());
        assert_eq!(answered, 2);
    }

    // The preview of an option shows under the question's rows (`preview`), only of a question that takes one answer,
    // while one option is chosen.
    #[test]
    fn the_preview_of_the_option_chosen_is_under_the_rows_of_a_question_that_takes_one() {
        let mut app = TestAppContext::single();
        let (root, cx) = asked(&mut app, two_questions(), 900.);
        assert!(cx.debug_bounds("question-preview-0").is_none());
        click(&root, cx, "option-0-1");
        let (preview, other) = (at(cx, "question-preview-0"), at(cx, "question-other-0"));
        assert_eq!(preview.top(), other.bottom() + px(4.), "under その他's row, by `mt-1`");
        assert_eq!(preview.left(), other.left() + px(8.), "`mx-2`");
        click(&root, cx, "option-1-0");
        assert!(cx.debug_bounds("question-preview-1").is_none(), "several");
        click(&root, cx, "option-0-2");
        assert!(cx.debug_bounds("question-preview-0").is_none(), "the words chosen");
    }

    // The band's buttons: 回答する sends what is chosen (the words only where they are chosen), 答えずに止める denies.
    #[test]
    fn the_band_s_buttons_send_the_answers_or_stop() {
        for (button, decision) in [("answer-questions", "allow"), ("deny-questions", "deny")] {
            let (url, next) = ws_hub(&["permission.answer"]);
            let mut app = TestAppContext::single();
            let (root, cx) = asked(&mut app, two_questions(), 900.);
            root.update(cx, |root, cx| connect_for_test(root, &url, cx));
            click(&root, cx, "option-0-1");
            let field = root.read_with(cx, |root, _| root.form("p1").unwrap().fields[1].clone());
            cx.update(|window, cx| window.focus(&field.read(cx).focus_handle(cx), cx));
            cx.simulate_input("ほかに");
            click(&root, cx, "option-1-0");
            click(&root, cx, button);
            let wire = next();
            assert_eq!(wire["permissionId"], "p1", "{button}");
            assert_eq!(wire["decision"], decision, "{button}");
            if decision == "allow" {
                assert_eq!(
                    wire["answers"],
                    json!([{"picked": [1]}, {"picked": [0], "text": "ほかに"}])
                );
            }
        }
    }

    // `PANEL_ROW` and the band under the questions: 48px rows, how many are answered on the left, and 答えずに止める then
    // 回答する, 32px high, on the right; the questions are at most 45% of the window high.
    #[test]
    fn the_questions_are_laid_out_as_a_panel_s_rows_over_its_band() {
        let mut app = TestAppContext::single();
        let many: Vec<Value> = (0..6)
            .map(|i| json!({"question": format!("問い {i}"), "options": [{"label": "A"}, {"label": "B"}]}))
            .collect();
        let (_root, cx) = asked(&mut app, Value::Array(many), 700.);
        let row = at(cx, "option-0-0");
        assert_eq!(row.size.height, px(48.));
        let list = at(cx, "questions");
        assert_eq!(list.size.height, px(700. * 0.45), "`max-h-[45vh]`, scrolled");
        let (answered, stop, send) = (
            at(cx, "questions-answered"),
            at(cx, "deny-questions"),
            at(cx, "answer-questions"),
        );
        assert_eq!(stop.size.height, px(32.));
        assert_eq!(send.size.height, px(32.));
        assert!(
            answered.right() <= stop.left() && stop.right() < send.left(),
            "{answered:?} {stop:?} {send:?}"
        );
        assert_eq!(
            stop.top(),
            list.bottom() + px(1. + 6.),
            "under the line (`border-t`), in `py-1.5`"
        );
        assert_eq!(answered.center().y, stop.center().y);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod answer_tests {
    use std::time::Duration;

    use gpui::{Entity, Focusable, Modifiers, TestAppContext, VisualTestContext, point, size};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, hub_event, root_for_test};
    use super::super::{ANSWERED_FOR, Screen};
    use super::*;

    /// A window on the session s1, which waits on `request` (p1), connected to a hub: what it is sent, one by one.
    fn waiting(app: &mut TestAppContext, request: Value) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value) {
        on_session(app, true, json!({"status": "waiting", "permissionRequests": [request]}))
    }

    /// A window on the session s1 of `session` on the machine m1, `connected` or not, as [`waiting`].
    fn on_session(
        app: &mut TestAppContext,
        connected: bool,
        session: Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value) {
        let (url, next) = ws_hub(&["permission.answer"]);
        let mut fields = json!({"sessionId": "s1", "cwd": "/repo", "managed": true});
        fields
            .as_object_mut()
            .expect("an object")
            .extend(session.as_object().expect("an object").clone());
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": connected, "sessions": [fields]
                }))
                .expect("a machine"),
            ]
            .into();
            live.follow_open_session();
            root
        });
        root.update(cx, |root, cx| {
            root.sync_forms(cx);
            connect_for_test(root, &url, cx);
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        draw(&root, cx);
        (root, cx, next)
    }

    /// Drawn again, the clock where it is.
    fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// A click on `selector`, as it was last drawn.
    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    /// gasho-hub's answer to what was sent as `wire`.
    fn reply(root: &Entity<Root>, cx: &mut VisualTestContext, wire: &Value, result: Value) {
        let event = hub_event(json!({
            "type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result
        }));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        draw(root, cx);
    }

    fn answer_of(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Answer> {
        root.read_with(cx, |root, _| root.detail_ref().unwrap().answers.get("p1").cloned())
    }

    /// What the button `pressed` of p1's card says.
    fn label(root: &Entity<Root>, cx: &mut VisualTestContext, pressed: Pressed) -> SharedString {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            let (_, session) = live.open_session().expect("s1 is open");
            sending_label(
                root.detail_ref().unwrap(),
                &session.permission_requests[0],
                pressed,
                "押す前",
            )
        })
    }

    fn bash() -> Value {
        json!({"id": "p1", "toolName": "Bash", "input": "{}", "summary": "ls"})
    }

    // gasho-web's `useAnswer`: the button pressed says 送信中… until the answer is taken; then the card sends nothing
    // for 15 seconds, by which its request has left the session's list.
    #[test]
    fn a_card_says_it_is_sending_and_then_sends_nothing_for_15_seconds() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = waiting(&mut app, bash());
        click(cx, "allow-0");
        let wire = next();
        assert_eq!(wire["decision"], "allow");
        let sending = Some(Answer::Sending {
            request_id: wire["requestId"].as_str().unwrap().to_owned(),
            pressed: Pressed::Allow,
        });
        assert_eq!(answer_of(&root, cx), sending);
        assert_eq!(label(&root, cx, Pressed::Allow), "送信中…");
        assert_eq!(label(&root, cx, Pressed::Deny), "押す前");
        click(cx, "deny-0");
        assert_eq!(answer_of(&root, cx), sending, "nothing else is sent meanwhile");

        reply(&root, cx, &wire, json!({"ok": true}));
        assert!(matches!(answer_of(&root, cx), Some(Answer::Sent { .. })));
        assert_eq!(label(&root, cx, Pressed::Allow), "押す前");
        click(cx, "deny-0");
        assert!(
            matches!(answer_of(&root, cx), Some(Answer::Sent { .. })),
            "nor once taken"
        );

        cx.executor().advance_clock(ANSWERED_FOR - Duration::from_millis(1));
        cx.run_until_parked();
        assert!(matches!(answer_of(&root, cx), Some(Answer::Sent { .. })));
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        assert_eq!(answer_of(&root, cx), None);
        click(cx, "deny-0");
        assert_eq!(next()["decision"], "deny", "15 seconds on");
    }

    // Why an answer was not taken is said in its card, in red after its buttons (gasho-web's `error`), not over the
    // screen; it is sent again as before, which says it no more.
    #[test]
    fn why_an_answer_was_not_taken_is_said_in_its_card() {
        for (result, said) in [
            (json!({"ok": false, "error": "古い要求です"}), "古い要求です"),
            (json!({"ok": false}), "答えられませんでした。"),
        ] {
            let mut app = TestAppContext::single();
            let (root, cx, next) = waiting(&mut app, bash());
            click(cx, "allow-0");
            reply(&root, cx, &next(), result);
            assert_eq!(answer_of(&root, cx), Some(Answer::Failed(said.into())));
            let error = cx.debug_bounds("answer-error-0").expect("said in the card");
            let deny = cx.debug_bounds("deny-0").expect("the card's last button");
            assert!(error.left() > deny.right(), "after the buttons: {error:?} {deny:?}");
            assert_eq!(
                root.read_with(cx, |root, _| root.detail_ref().unwrap().error.clone()),
                None
            );

            click(cx, "allow-0");
            assert_eq!(next()["decision"], "allow", "{said}: sent again");
            draw(&root, cx);
            assert!(cx.debug_bounds("answer-error-0").is_none(), "{said}");
        }
    }

    // A card of questions: its choices hold while its answer is sent and once it was taken (`<fieldset disabled>`).
    #[test]
    fn a_card_of_questions_holds_its_choices_once_answered() {
        let mut app = TestAppContext::single();
        let questions = json!([{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]);
        let (root, cx, next) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions}),
        );
        let picked = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.form("p1").unwrap().draft.picked(0).to_vec())
        };
        click(cx, "option-0-0");
        draw(&root, cx);
        click(cx, "answer-questions");
        let wire = next();
        assert_eq!(wire["answers"], json!([{"picked": [0]}]));
        assert_eq!(label(&root, cx, Pressed::Allow), "送信中…");
        draw(&root, cx);
        click(cx, "option-0-1");
        assert_eq!(picked(cx), [0], "while it is sent");
        reply(&root, cx, &wire, json!({"ok": true}));
        click(cx, "option-0-1");
        assert_eq!(picked(cx), [0], "once it was taken");
    }

    // gasho-web's `PlanCard`: 直してほしいところを伝える opens the field with the focus; Enter breaks the line, and
    // Ctrl+Enter sends it back, as 送る does once something is written; 戻る gives the focus back to the button.
    #[test]
    fn what_to_change_in_a_plan_is_written_in_a_field_that_takes_the_focus() {
        for by_key in [true, false] {
            let mut app = TestAppContext::single();
            let (root, cx, next) = waiting(
                &mut app,
                json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"}),
            );
            let (field, button) = root.read_with(cx, |root, _| {
                let form = root.form("p1").unwrap();
                (form.fields[0].clone(), form.revise.clone().unwrap())
            });
            let focused = |cx: &mut VisualTestContext| {
                cx.update(|window, cx| {
                    (
                        field.read(cx).focus_handle(cx).is_focused(window),
                        button.is_focused(window),
                    )
                })
            };
            click(cx, "plan-revise-0");
            assert_eq!(focused(cx), (true, false), "the field, as it opens");
            click(cx, "plan-back-0");
            assert_eq!(focused(cx), (false, true), "back to the button");
            click(cx, "plan-revise-0");
            assert_eq!(focused(cx), (true, false));

            click(cx, "plan-send-0");
            assert_eq!(answer_of(&root, cx), None, "nothing written");
            cx.simulate_input("ここを直して");
            cx.simulate_keystrokes("enter");
            assert_eq!(
                field.read_with(cx, |field, _| field.text().to_owned()),
                "ここを直して\n"
            );
            assert_eq!(answer_of(&root, cx), None, "Enter breaks the line");
            if by_key {
                cx.simulate_keystrokes("ctrl-enter");
            } else {
                // Something written, 送る takes the click.
                click(cx, "plan-send-0");
            }
            let wire = next();
            assert_eq!(wire["decision"], "deny");
            assert_eq!(wire["message"], "ここを直して");
            assert_eq!(label(&root, cx, Pressed::Revise), "送信中…");
        }
    }

    /// Longer than a `title` waits for the pointer to rest.
    const TITLE_WAIT: Duration = Duration::from_millis(600);

    /// Whether `selector` says something of itself once the pointer rests on it.
    pub(super) fn titled(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
            .center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.executor().advance_clock(TITLE_WAIT);
        cx.run_until_parked();
        let shown = cx.debug_bounds("tooltip").is_some();
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        cx.run_until_parked();
        shown
    }

    // gasho-web's `disabled` holds `!machine.connected`: while the working server is offline, no card sends, and a card
    // of questions' choices hold, with no stop for Tab at its buttons.
    #[test]
    fn no_card_answers_while_the_working_server_is_offline() {
        // Tab from the field of the question, which comes before 答えずに止める.
        let tab_reaches_stop = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            let (field, stop) = root.read_with(cx, |root, _| {
                let controls = root.form("p2").unwrap().question.as_ref().unwrap();
                (controls.text[0].handle.clone(), controls.stop.handle.clone())
            });
            cx.update(|window, cx| {
                window.activate_window();
                window.focus(&field, cx);
            });
            cx.run_until_parked();
            cx.simulate_keystrokes("tab");
            cx.run_until_parked();
            cx.update(|window, _| stop.is_focused(window))
        };
        let questions = json!([{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]);
        let session = json!({"status": "waiting", "permissionRequests": [
            {"id": "p1", "toolName": "Bash", "input": "{}"},
            {"id": "p2", "toolName": "AskUserQuestion", "input": "{}", "questions": questions}
        ]});
        let mut app = TestAppContext::single();
        let (root, cx, _) = on_session(&mut app, false, session.clone());
        click(cx, "allow-0");
        click(cx, "deny-0");
        click(cx, "option-0-0");
        root.update(cx, |root, cx| root.answer("p1", PermissionDecision::Allow, cx));
        root.read_with(cx, |root, _| {
            assert!(root.detail_ref().unwrap().answers.is_empty(), "nothing is sent");
            assert!(root.form("p2").unwrap().draft.picked(0).is_empty(), "nothing is chosen");
        });
        assert!(!tab_reaches_stop(&root, cx), "no stop for Tab");

        let mut app = TestAppContext::single();
        let (root, cx, next) = on_session(&mut app, true, session);
        click(cx, "option-0-0");
        root.read_with(cx, |root, _| assert_eq!(root.form("p2").unwrap().draft.picked(0), [0]));
        assert!(tab_reaches_stop(&root, cx));
        click(cx, "allow-0");
        assert_eq!(next()["decision"], "allow", "once it is on line");
    }

    // gasho-web's `title`s of a permission's card: its tool's whole name, what 今後も許可 allows, and what 拒否 does.
    #[test]
    fn a_permission_s_buttons_say_what_they_do_under_the_pointer() {
        let mut app = TestAppContext::single();
        let (_, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)"}),
        );
        for selector in ["perm-tool", "always-0", "deny-0"] {
            assert!(titled(cx, selector), "{selector}");
        }
        assert!(!titled(cx, "allow-0"), "許可 has none");
    }

    // A long tool's name (an MCP tool's) and a long rule for 今後も許可 are cut at the card's edge (`truncate`,
    // `max-w-full truncate`), not past it.
    #[test]
    fn a_long_tool_s_name_and_rule_are_cut_at_the_card_s_edge() {
        let mut app = TestAppContext::single();
        let long = "mcp__a_server_with_a_long_name__".repeat(12);
        let (_, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": long, "input": "{}", "always": long}),
        );
        let card = cx.debug_bounds("permission-card").expect("the card");
        let tool = cx.debug_bounds("perm-tool").expect("the tool's name");
        let always = cx.debug_bounds("always-0").expect("今後も許可");
        assert!(tool.right() <= card.right() - px(12.), "{tool:?} in {card:?}");
        assert!(always.right() <= card.right() - px(12.), "{always:?} in {card:?}");
    }

    // A card of questions: 回答する says why it cannot be pressed until every question is answered, and 答えずに止める
    // what it does.
    #[test]
    fn a_card_of_questions_says_why_it_cannot_answer_yet() {
        let mut app = TestAppContext::single();
        let questions = json!([{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]);
        let (root, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions}),
        );
        assert!(titled(cx, "answer-questions"), "nothing chosen");
        assert!(titled(cx, "deny-questions"));
        click(cx, "option-0-0");
        draw(&root, cx);
        assert!(!titled(cx, "answer-questions"), "all answered");
    }

    // A plan's card: what その都度承認する and 止める do.
    #[test]
    fn a_plan_s_buttons_say_what_they_do_under_the_pointer() {
        let mut app = TestAppContext::single();
        let (_, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"}),
        );
        for selector in ["plan-default-0", "plan-stop-0"] {
            assert!(titled(cx, selector), "{selector}");
        }
    }

    // gasho-web's `TerminalAnswerCard`: its questions in a box of 30% of the window's height at most, scrolled, and
    // none when it has none.
    #[test]
    fn a_question_to_answer_in_the_terminal_shows_its_questions_in_a_box() {
        let many: Vec<Value> = (0..12)
            .map(|i| json!({"question": format!("問い {i}"), "header": "選ぶ", "options": [{"label": "A"}, {"label": "B"}]}))
            .collect();
        let mut app = TestAppContext::single();
        let (_, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": many, "unanswerable": "expired"}),
        );
        assert!(cx.debug_bounds("terminal-badge").is_some(), "端末で答える");
        let questions = cx.debug_bounds("terminal-questions").expect("the questions");
        assert_eq!(questions.size.height, px(900. * 0.3));

        let mut app = TestAppContext::single();
        let (_, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "Bash", "input": "{}", "summary": "ls", "unanswerable": "expired"}),
        );
        assert!(cx.debug_bounds("terminal-badge").is_some());
        assert!(cx.debug_bounds("terminal-questions").is_none(), "nor its summary");
    }

    // 4rtofl/Gasho.Epic#444: a question to answer in the terminal is read only: none of the buttons that answer a
    // permission, a question or a plan.
    #[test]
    fn a_question_to_answer_in_the_terminal_has_no_buttons_to_answer_it() {
        let questions = json!([{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]);
        for request in [
            json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions, "unanswerable": "expired"}),
            json!({"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)", "unanswerable": "undelivered"}),
            json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画", "unanswerable": "expired"}),
        ] {
            let mut app = TestAppContext::single();
            let (_, cx, _) = waiting(&mut app, request.clone());
            assert!(cx.debug_bounds("terminal-badge").is_some(), "{request}");
            for button in [
                "allow-0",
                "always-0",
                "deny-0",
                "answer-questions",
                "deny-questions",
                "option-0-0",
                "plan-default-0",
                "plan-stop-0",
            ] {
                assert!(cx.debug_bounds(button).is_none(), "{button} of {request}");
            }
        }
    }

    // 4rtofl/Gasho.Epic#444: the terminal's card copies the command that attaches to the session's terminal, or, while
    // the session has no terminal's name, the one that lists them.
    #[test]
    fn a_question_to_answer_in_the_terminal_copies_the_command_that_opens_it() {
        let request = json!({"id": "p1", "toolName": "Bash", "input": "{}", "unanswerable": "expired"});
        for (terminal, command) in [
            (json!("gasho-repo-1"), "gasho-daemon attach gasho-repo-1"),
            (json!(""), "gasho-daemon attach"),
            (Value::Null, "gasho-daemon attach"),
        ] {
            let mut app = TestAppContext::single();
            let (_, cx, _) = on_session(
                &mut app,
                true,
                json!({"status": "waiting", "terminal": terminal, "permissionRequests": [request]}),
            );
            click(cx, "copy-attach-0");
            assert_eq!(
                cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
                Some(command),
                "{terminal}"
            );
        }
    }

    // gasho-web's `PermissionCard`: the command 6px under the sentence that says what it opens (`CommandLine`'s own
    // `mt-1.5`).
    #[test]
    fn the_terminal_s_command_is_6px_under_its_sentence() {
        let request = json!({"id": "p1", "toolName": "Bash", "input": "{}", "unanswerable": "expired"});
        let mut app = TestAppContext::single();
        let (_, cx, _) = on_session(
            &mut app,
            true,
            json!({"status": "waiting", "terminal": "gasho-repo-1", "permissionRequests": [request]}),
        );
        let said = cx.debug_bounds("attach-instructions-0").expect("the sentence is drawn");
        let command = cx.debug_bounds("copy-attach-0").expect("the command is drawn");
        assert_eq!(command.top() - said.bottom(), px(6.));
    }

    // 4rtofl/Gasho.Epic#444: a question or a plan from a gasho-daemon too old to pass its answer on is shown as a
    // permission's card that can only be refused: 許可 or 今後も許可 would spend it.
    #[test]
    fn a_question_or_a_plan_that_cannot_be_answered_from_gasho_can_only_be_refused() {
        for tool in ["AskUserQuestion", "ExitPlanMode"] {
            let mut app = TestAppContext::single();
            let (_, cx, _) = waiting(
                &mut app,
                json!({"id": "p1", "toolName": tool, "input": "{}", "always": "Bash(ls:*)"}),
            );
            assert!(cx.debug_bounds("permission-card").is_some(), "{tool}");
            assert!(cx.debug_bounds("allow-0").is_none(), "{tool}");
            assert!(cx.debug_bounds("always-0").is_none(), "{tool}");
            assert!(cx.debug_bounds("deny-0").is_some(), "{tool}");
        }
        let mut app = TestAppContext::single();
        let (_, cx, _) = waiting(
            &mut app,
            json!({"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)"}),
        );
        for button in ["allow-0", "always-0", "deny-0"] {
            assert!(cx.debug_bounds(button).is_some(), "{button} of Bash");
        }
    }

    // gasho-web's session screen says, under its message box, how to answer what Claude waits on that did not reach
    // Gasho (`status`, `mt-1.5`), under the hints.
    #[test]
    fn how_to_answer_what_did_not_reach_gasho_is_said_under_the_message_box() {
        let mut app = TestAppContext::single();
        let (_, cx, _) = on_session(
            &mut app,
            true,
            json!({"status": "waiting", "waitingFor": "input needed"}),
        );
        let hints = cx.debug_bounds("hints").expect("the hints");
        let status = cx.debug_bounds("session-status").expect("the status");
        assert_eq!(status.top(), hints.bottom() + px(6.));

        let mut app = TestAppContext::single();
        let (_, cx, _) = on_session(&mut app, true, json!({"status": "idle"}));
        assert!(cx.debug_bounds("session-status").is_none());
    }
}

/// What the cards and the line under the message box say.
#[cfg(test)]
mod says_tests {
    use serde_json::{Value, json};

    use super::*;

    fn request(fields: Value) -> PermissionRequestInfo {
        let mut request = json!({"id": "p1", "toolName": "Bash", "input": "{}"});
        request
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        serde_json::from_value(request).expect("a request")
    }

    #[test]
    fn a_card_s_heading_says_what_asks() {
        let heading = |fields| permission_heading(&request(fields), CLAUDE);
        assert_eq!(heading(json!({"toolName": "AskUserQuestion"})), "Claude からの質問");
        assert_eq!(heading(json!({"toolName": "ExitPlanMode"})), "計画の承認");
        assert_eq!(heading(json!({})), "権限の確認");
        assert_eq!(
            permission_heading(&request(json!({"toolName": "AskUserQuestion"})), "codex"),
            "Codex からの質問"
        );

        let heading = |fields| terminal_heading(&request(fields), CLAUDE);
        assert_eq!(heading(json!({"toolName": "AskUserQuestion"})), "Claude からの質問");
        assert_eq!(
            heading(json!({"toolName": "mcp__x__ask", "questions": []})),
            "Claude からの質問"
        );
        assert_eq!(heading(json!({})), "Bash");
    }

    #[test]
    fn stopping_says_what_the_agent_does_then() {
        assert_eq!(deny_title(CLAUDE), "Claude は作業を止めて、次の指示を待ちます");
        assert_eq!(
            deny_title("codex"),
            "Codex に拒否を伝えます。Codex は、拒否されたことを受けて応答します"
        );
        assert_eq!(
            stop_questions_title(CLAUDE),
            "質問に答えずに、Claude の作業を止めます。Claude は次の指示を待ちます"
        );
        assert_eq!(stop_questions_title("codex"), "質問に答えずに、Codex に返します");
    }

    fn status_of(connected: bool, session: Value, paged: bool) -> Option<String> {
        let machine: MachineInfo =
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": connected})).expect("a machine");
        let mut fields = json!({"sessionId": "s1", "cwd": "/repo", "managed": true});
        fields
            .as_object_mut()
            .unwrap()
            .extend(session.as_object().unwrap().clone());
        let session: SessionInfo = serde_json::from_value(fields).expect("a session");
        status(&machine, &session, &Detail::new("m1", "s1", false), paged).map(|(text, _)| String::from(text))
    }

    // gasho-web's `status`, in its order.
    #[test]
    fn the_line_under_the_box_says_how_to_answer_what_did_not_reach_gasho() {
        let not_here = "この質問は Gasho に届いていないため、端末か公式アプリで答えてください。（質問中の gasho-daemon の再起動や時間切れ、更新前に起動したセッションで起こります）";
        let waiting = "確認を待っています。端末か公式アプリで答えてください。";
        let said = |session| status_of(true, session, false);
        assert_eq!(
            said(json!({"status": "waiting", "waitingFor": "input needed"})).as_deref(),
            Some(not_here)
        );
        assert_eq!(
            said(json!({"status": "waiting", "waitingFor": "permission"})).as_deref(),
            Some(waiting)
        );
        assert_eq!(said(json!({"status": "waiting"})).as_deref(), Some(waiting));
        assert_eq!(
            said(json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]})),
            None,
            "its card says it"
        );
        assert_eq!(said(json!({"status": "idle"})), None);
        assert_eq!(said(json!({"status": "busy"})), None);

        assert_eq!(
            status_of(false, json!({"status": "waiting"}), false).as_deref(),
            Some("working server がオフラインです。"),
            "offline"
        );
        assert_eq!(
            said(json!({"status": "waiting", "hibernation": "resuming"})),
            None,
            "said over the box"
        );
        assert_eq!(
            said(json!({"status": "waiting", "pendingInputs": 1})).as_deref(),
            Some("送信待ち 1 件。作業が終わったら順に送ります。"),
            "what waits to be sent"
        );
        assert_eq!(
            status_of(
                true,
                json!({"status": "waiting", "pendingInputs": 1, "queuedInputs": []}),
                true
            )
            .as_deref(),
            Some(waiting),
            "listed by the pages"
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod details_tests {
    use std::time::Duration;

    use gasho_gpui::state::SkillInfo;
    use gpui::{App, Entity, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{INPUT, Screen};
    use super::*;

    /// A window on the session s1 of a working server with what `machine` says of it besides.
    fn window(app: &mut TestAppContext, machine: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            set_machine(&mut root, &machine);
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    fn set_machine(root: &mut Root, machine: &Value) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let mut info = json!({
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        });
        info.as_object_mut()
            .expect("an object")
            .extend(machine.as_object().expect("an object").clone());
        live.machines.list = vec![serde_json::from_value(info).expect("a machine")].into();
        live.follow_open_session();
    }

    fn skills(names: &[&str]) -> Option<Vec<SkillInfo>> {
        Some(
            names
                .iter()
                .map(|n| serde_json::from_value(json!({ "name": n })).expect("a skill"))
                .collect(),
        )
    }

    // gasho-web's `commandsNote`, and `matchSlash` with where in each name the typed text is.
    #[test]
    fn the_slash_list_says_why_it_has_no_skills_and_where_the_typed_name_is() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let note = |root: &Root, cx: &App| root.slash_matches(cx).and_then(|m| m.note.map(|n| n.to_string()));
                root.inputs[INPUT].update(cx, |input, cx| input.set_text("/", cx));
                set_machine(root, &json!({}));
                assert_eq!(
                    note(root, cx).as_deref(),
                    Some(
                        "この working server の gasho-daemon は古いため、スキルの候補を出せません。gasho-daemon を更新してください。"
                    )
                );
                set_machine(root, &json!({"canListSkills": true}));
                assert_eq!(note(root, cx).as_deref(), Some("スキルを読み込んでいます…"));
                let detail = root.detail_mut().expect("the session is open");
                detail.skills = Some(vec![]);
                detail.skills_error = Some("応答がありませんでした。".into());
                assert_eq!(
                    note(root, cx).as_deref(),
                    Some("スキルを読み込めませんでした：応答がありませんでした。")
                );
                // Read, with none: nothing to say, and the list does not show.
                root.detail_mut().expect("the session is open").skills_error = None;
                assert_eq!(root.slash_matches(cx), None);

                let detail = root.detail_mut().expect("the session is open");
                detail.skills = skills(&["review", "impl-review", "preview"]);
                detail.skills_error = Some("前に読めなかった".into());
                root.inputs[INPUT].update(cx, |input, cx| input.set_text("/rev", cx));
                let shown = root.slash_matches(cx).expect("the list shows");
                assert_eq!(shown.note, None, "the skills read before are listed");
                assert_eq!(shown.typed, 3);
                let found: Vec<_> = shown.found.iter().map(|(s, at)| (s.name.as_str(), *at)).collect();
                assert_eq!(found, [("review", 0), ("impl-review", 5)]);
                // "view" is only in the middle of their names.
                root.inputs[INPUT].update(cx, |input, cx| input.set_text("/view", cx));
                assert_eq!(root.slash_matches(cx), None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_typed_part_of_a_name_is_where_it_was_found() {
        assert_eq!(typed_range("/impl-review", 5, 3), Some(6..9));
        assert_eq!(typed_range("/review", 0, 0), None, "nothing typed");
        assert_eq!(typed_range("/rev", 0, 9), None);
    }

    // `slashShown` and `emojiShown` are `focused && …`: a click elsewhere puts the list away until the box is back. The
    // session screen keeps the keys in its box: a click in the conversation leaves it as gasho-web's focus would.
    #[test]
    fn the_slash_list_is_put_away_as_the_conversation_is_clicked() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        root.update(cx, |root, cx| {
            root.inputs[INPUT].update(cx, |input, cx| input.set_text("/", cx));
        });
        let shown = |cx: &mut VisualTestContext| {
            cx.executor().advance_clock(Duration::from_secs(1));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            cx.debug_bounds("slash-note").is_some()
        };
        cx.update(|window, cx| {
            window.focus(&root.read(cx).focus(INPUT, cx), cx);
            // The tests' root is not told of what is typed, as `Root::new`'s is.
            root.update(cx, |root, cx| {
                let input = root.inputs[INPUT].clone();
                cx.subscribe_in(&input, window, |root, _, event, window, cx| {
                    root.input_event(INPUT, event, window, cx)
                })
                .detach();
            });
        });
        assert!(shown(cx));
        let message_box = cx.debug_bounds("message-box").expect("the box is drawn");
        // What is under the pointer is known as it moves, as a person's does before a click.
        let click = |at: gpui::Point<gpui::Pixels>, cx: &mut VisualTestContext| {
            cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
            cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        };
        // Above the box, in the conversation.
        click(gpui::point(message_box.center().x, message_box.top() - px(200.)), cx);
        assert!(!shown(cx));
        click(message_box.center(), cx);
        assert!(shown(cx), "the box is clicked again");
        root.update(cx, |root, cx| root.leave_box(cx));
        assert!(!shown(cx));
        cx.simulate_keystrokes("a");
        assert!(shown(cx), "typed in again");
    }

    // `ring-white/[0.09] focus-within:ring-white/25`, and the shell's `ring-amber-400/40 focus-within:ring-amber-400/60`.
    #[test]
    fn the_box_s_border_lights_with_the_focus() {
        assert_eq!(box_border(false, 0.), rgba(0xffffff17).into());
        assert_eq!(box_border(false, 1.), rgba(0xffffff40).into());
        assert_eq!(box_border(true, 0.), alpha(AMBER_400, 0x66).into());
        assert_eq!(box_border(true, 1.), alpha(AMBER_400, 0x99).into());
    }

    // 4rtofl/Gasho.Web#336: `ring-1` over `shadow-[0_1px_2px_rgba(0,0,0,0.04),0_18px_40px_-24px_rgba(0,0,0,0.25)]`,
    // all box-shadows: the ring 1px out from the edge, unblurred, drawn over the shadow (last here, as gpui paints).
    #[test]
    fn the_box_draws_its_ring_over_its_shadow() {
        for (shell, along) in [(false, 0.), (false, 1.), (true, 0.), (true, 0.5)] {
            let [far, near, ring] = <[BoxShadow; 3]>::try_from(box_shadows(shell, along)).unwrap();
            assert_eq!(far, css_shadow(0., 18., 40., -24., hsla(0., 0., 0., 0.25)));
            assert_eq!(near, css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)));
            assert_eq!(ring, css_shadow(0., 0., 0., 1., box_border(shell, along)));
        }
    }

    // `softBtn` and `BUTTON`: `text-neutral-500`, `hover:bg-white/[0.07] hover:text-neutral-100`, and the background
    // tasks' button so while its list is open.
    #[test]
    fn a_toolbar_button_lights_under_the_pointer_and_while_open() {
        let rest = (Hsla::transparent_black(), NEUTRAL_500().into());
        let lit = (rgba(0xffffff12).into(), rgb(0xf5f5f5).into());
        assert_eq!(soft_button(true, false, 0.), rest);
        assert_eq!(soft_button(true, false, 1.), lit);
        assert_eq!(soft_button(true, true, 0.), lit);
        assert_eq!(soft_button(false, false, 1.), rest, "a disabled one does not change");
    }

    // gasho-web's `flashError`: 5 seconds, from the last one.
    #[test]
    fn the_error_of_files_not_attached_goes_after_5_seconds() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let error = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            root.read_with(cx, |root, _| root.detail_ref().and_then(|d| d.error.clone()))
        };
        root.update(cx, |root, cx| root.flash_attach_error(Some("1 つめ".into()), cx));
        cx.executor().advance_clock(Duration::from_secs(3));
        root.update(cx, |root, cx| root.flash_attach_error(Some("2 つめ".into()), cx));
        cx.executor().advance_clock(Duration::from_secs(3));
        assert_eq!(error(cx).as_deref(), Some("2 つめ"));
        cx.executor().advance_clock(Duration::from_secs(2));
        assert_eq!(error(cx), None);
        // One that something else said meanwhile stays.
        root.update(cx, |root, cx| root.flash_attach_error(Some("添付".into()), cx));
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").error = Some("送信できませんでした".into())
        });
        cx.executor().advance_clock(Duration::from_secs(6));
        assert_eq!(error(cx).as_deref(), Some("送信できませんでした"));
    }

    // gasho-web's `useBackgroundListOpen`: hidden in one session, the list is hidden in the others.
    #[test]
    fn the_background_list_stays_hidden_in_another_session() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                assert!(root.detail_ref().expect("the session is open").background_open);
                root.toggle_background(cx);
                assert!(!root.background_open);
                root.open_session("m1", "s2", cx);
                assert!(!root.detail_ref().expect("the session is open").background_open);
                root.toggle_background(cx);
                root.open_session("m1", "s1", cx);
                assert!(root.detail_ref().expect("the session is open").background_open);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
