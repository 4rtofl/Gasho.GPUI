//! Under the transcript, in its column, as on gasho-web: the permission requests (`components/permission-card.tsx`),
//! the work running in the background (`background-tasks.tsx`), a hibernated session coming back
//! (`hibernation-notice.tsx`), and the floating message box (`ui/prompt-input.tsx`) with its "/" and ":" lists, its
//! model and effort pickers, and the line of hints under it. A chat's box is gasho-web's `MessageInput`
//! (`plugins/conversation.tsx`), with no hints but a line of what became of the last input under it.

use std::sync::Arc;

use gasho_gpui::attachment;
use gasho_gpui::emoji;
use gasho_gpui::model;
use gasho_gpui::motion::{DurationSpring, Spring, Tween};
use gasho_gpui::state::{
    AskedQuestion, BackgroundTask, CLAUDE, JUST_CHAT_PICKERS, MachineInfo, ModelOption, PermissionDecision,
    PermissionRequestInfo, PlanMode, SessionInfo, SessionProfile, SessionStatus, SkillInfo, WaitingInput, agent_name,
    agent_speaker,
};
use gasho_gpui::transcript_group::is_shell_input;
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, HighlightStyle, HoverListenerMode, MouseButton, ObjectFit,
    RenderImage, ScrollHandle, SharedString, StyledText, UnderlineStyle, deferred, div, hsla, img, prelude::*, px, rgb,
    rgba,
};

use super::anim::{
    HoverColorsExt, Hovered, Listeners, PressExt, Slots, Timing, TransitionExt as _, Turn, chevron, fit_height,
    motion_reduced, part_height, pinging_dot, presence, presence_list, pressed_icon, spinner,
};
use super::detail::{COLUMN, FADE, RISE, View, render_markdown};
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::pickers::{self, Pick, Pickers};
use super::reply_card;
use super::session_pages::{self, ComposerPages};
use super::theme::*;
use super::{
    Detail, Live, MAX_INPUT, Pending, PendingState, PermissionForm, Popover, QuestionControls, Root, over_limit,
};

mod motion;

use motion::{DropTarget, Origin, scaled_face};

const NEUTRAL_500: u32 = 0x737373;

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
    // Not over the message box while the latest turn shows it (the Beta feature activity-while-working).
    let paged = view.page_query.is_some() && live.shown_turns().is_some();
    let in_conversation = reply_card::background_in_conversation(live, paged);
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
            let buttons = Buttons::of(live, machine, session, detail);
            let note = buttons.note();
            // The box offers the work in the background: not while the conversation shows it, nor in a chat's box.
            let background = !chat && !in_conversation;
            let top = pages.map(|pages| page_top(live, machine, session, detail, view, pages.next_number, cx));
            div()
                .min_h_0()
                .flex()
                .flex_col()
                .when(!carded && !session.permission_requests.is_empty(), |b| {
                    b.child(render_requests(session, detail, "", cx).mb_2())
                })
                .when(
                    session.managed && detail.background_open && !session.background.is_empty() && background,
                    |b| b.child(render_background(machine, session, detail, view.layers.root, cx)),
                )
                .children(render_hibernation(machine, session, detail, cx))
                .map(|b| match (pages, top) {
                    (Some(pages), Some(top)) if carded => b.child(render_carded(session, detail, top, pages, cx)),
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
                        .when(!chat, |b| b.child(render_hints(machine, session, detail, input, cx)))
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
) -> Option<(SharedString, u32)> {
    Some(if let Some(error) = &detail.error {
        (error.clone(), DESTRUCTIVE)
    } else if let Some(notice) = &detail.notice {
        (notice.clone(), AMBER_400)
    } else if !machine.connected {
        ("working server がオフラインです。".into(), MUTED_FG)
    } else if session.pending_inputs > 0 {
        let waiting = session.pending_inputs;
        (
            format!("送信待ち {waiting} 件。作業が終わったら順に送ります。").into(),
            MUTED_FG,
        )
    } else {
        (note?.into(), MUTED_FG)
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
        icon("arrow-down", 20., rgb(0xf5f5f5)).with_transition("to-latest-arrow", risen, RISE, |arrow, risen| {
            arrow.size(px(20. * to_latest_risen(risen).0))
        });
    let button = div()
        .id("to-latest")
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgba(0x262626b3))
        .border_1()
        .border_color(rgba(0xffffff26))
        .shadow(TwShadow::Lg.layers())
        .hover_now(move |b| if shown { b.bg(rgba(0x404040cc)) } else { b })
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
fn render_requests(
    session: &SessionInfo,
    detail: &Detail,
    prefix: &str,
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
            match (permission_card(request), form) {
                (PermissionCard::Terminal(reason), _) => {
                    render_terminal_answer(i, request, reason, session, prefix).into_any_element()
                }
                (PermissionCard::Questions(questions), Some(form)) => {
                    render_questions(i, request, questions, form, detail, session.agent(), prefix, cx)
                        .into_any_element()
                }
                (PermissionCard::Plan(plan), Some(form)) => {
                    render_plan(i, request, plan, form, detail, session.agent(), prefix, cx).into_any_element()
                }
                _ => render_permission(i, request, detail, prefix, cx).into_any_element(),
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
                    .text_color(rgb(MUTED_FG))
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
                                    .text_color(rgba(0xfafafad9))
                                    .child(row.text),
                            )
                            .child(
                                div()
                                    .tw_text_xs()
                                    .text_color(rgb(if row.uncancellable { AMBER_400 } else { MUTED_FG }))
                                    .child(row.note),
                            ),
                    )
                    .when_some(cancel, |b, id| {
                        b.child(
                            card_button(
                                ("cancel-input", i),
                                if this_cancelling {
                                    // In the disabled button's half opacity, as `disabled:opacity-50` shows it.
                                    spinning("cancel-input-spinner", "loader-circle", 14., rgb(MUTED_FG), 0.5, over)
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
fn render_carded(
    session: &SessionInfo,
    detail: &Detail,
    top: AnyElement,
    pages: ComposerPages<'_>,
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
        .map(|e| (e, DESTRUCTIVE))
        .or_else(|| detail.notice.clone().map(|n| (n, AMBER_400)));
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
                .bg(rgb(SURFACE))
                // `rounded-[24px] border bg-surface p-2`: no shadow, as gasho-web's.
                .child(top_edge(top).mb_2())
                .child(render_requests(session, detail, &prefix, cx))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .px_1()
                        .pt_2()
                        .when(queued, |b| {
                            b.child(div().flex_1().min_w_0().tw_text_xs().text_color(rgb(MUTED_FG)).child(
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
        .text_color(rgb(MUTED_FG))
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
    let b = div()
        .id(id)
        .flex_none()
        .whitespace_nowrap()
        .px_3()
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .child(label);
    let b = match look {
        Look::Primary => b.bg(rgb(PRIMARY)).text_color(rgb(PRIMARY_FG)),
        Look::Secondary => b.bg(rgba(0xffffff14)).text_color(rgb(FOREGROUND)),
        Look::Quiet => b.text_color(rgb(MUTED_FG)),
        Look::Deny => b.text_color(rgb(DESTRUCTIVE)),
    };
    let b = b.hover_now(move |b| match look {
        _ if !enabled => b,
        Look::Primary => b.bg(alpha(PRIMARY, 0xe6)),
        Look::Secondary => b.bg(rgba(0xffffff24)),
        Look::Quiet => b.bg(rgba(0xffffff0f)).text_color(rgb(FOREGROUND)),
        Look::Deny => b.bg(soft(RED_500)),
    });
    b.when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
}

/// A card of what waits for an answer, in the color of its kind.
fn card(edge_color: u32) -> gpui::Div {
    card_face(edge_color)
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .tw_text_sm()
}

/// The background, border and shadow of a card (`CARD`'s `shadow-lg`).
fn card_face(edge_color: u32) -> gpui::Div {
    div()
        .border_1()
        .border_color(edge(edge_color))
        .bg(rgba(0x171717e6))
        .shadow(TwShadow::Lg.layers())
}

fn card_title(name: &'static str, color: u32, text: u32, title: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .pt(px(10.))
        .tw_text_xs()
        .text_color(rgb(text))
        .child(icon(name, 16., rgb(color)))
        .child(title.into())
}

fn answering(detail: &Detail, request: &PermissionRequestInfo) -> bool {
    detail.answering.iter().any(|(p, _)| *p == request.id)
}

pub(super) enum PermissionCard<'a> {
    Terminal(&'a str),
    Questions(&'a [AskedQuestion]),
    Plan(&'a str),
    Permission,
}

pub(super) fn permission_card(request: &PermissionRequestInfo) -> PermissionCard<'_> {
    if let Some(reason) = request.unanswerable_reason() {
        PermissionCard::Terminal(reason)
    } else if let Some(questions) = request.questions.as_deref().filter(|questions| !questions.is_empty()) {
        PermissionCard::Questions(questions)
    } else if let Some(plan) = request.plan.as_deref() {
        PermissionCard::Plan(plan)
    } else {
        PermissionCard::Permission
    }
}

fn render_terminal_answer(
    index: usize,
    request: &PermissionRequestInfo,
    reason: &str,
    session: &SessionInfo,
    prefix: &str,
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
    card(AMBER)
        .child(card_title(
            "message-circle-question",
            AMBER_400,
            AMBER_300,
            format!("{prefix}{} からの質問（端末で答える）", agent_speaker(session.agent())),
        ))
        .child(div().px_3().pt_1().tw_text_xs().child(reason))
        .when(!questions.is_empty(), |b| {
            b.child(
                div()
                    .id(("terminal-questions", index))
                    .mx_3()
                    .mt_2()
                    .max_h(px(240.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(border())
                    .bg(rgba(0x00000033))
                    .px_3()
                    .py_2()
                    .children(questions.iter().map(|question| {
                        div()
                            .when_some(question.header.clone(), |b, header| {
                                b.child(div().tw_text_xs().text_color(rgb(SKY_300)).child(header))
                            })
                            .child(div().font_weight(FontWeight::MEDIUM).child(question.question.clone()))
                            .children(question.options.iter().map(|option| {
                                div()
                                    .pl_2()
                                    .tw_text_xs()
                                    .text_color(rgb(MUTED_FG))
                                    .child(format!("• {}", option.label))
                            }))
                    })),
            )
        })
        .when_some(request.summary.as_ref().filter(|_| questions.is_empty()), |b, summary| {
            b.child(div().px_3().pt_2().font_weight(FontWeight::MEDIUM).child(summary.clone()))
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .px_3()
                .py(px(10.))
                .tw_text_xs()
                .text_color(rgb(MUTED_FG))
                .child(instructions)
                .child(command_line(("copy-attach", index), command))
                .when(terminal.is_none(), |b| {
                    b.child(format!(
                        "一覧からこのセッションのフォルダー（{}）の名前を選び、gasho-daemon attach <名前> で開いてください（Ctrl+] で抜けます）。",
                        session.cwd
                    ))
                })
                .when_some(session.bridge_session_id.as_ref().filter(|id| !id.is_empty()), |b, id| {
                    let url = format!("https://claude.ai/code/{id}");
                    b.child(
                        div()
                            .id(("open-official-app", index))
                            .flex()
                            .items_center()
                            .gap_1()
                            .cursor_pointer()
                            .text_color(rgb(FOREGROUND))
                            .hover_now(|b| b.underline())
                            .on_click(move |_, _, cx| cx.open_url(&url))
                            .child(icon("external-link", 14., rgb(FOREGROUND)))
                            .child("公式アプリで開く"),
                    )
                }),
        )
}

fn render_permission(
    index: usize,
    request: &PermissionRequestInfo,
    detail: &Detail,
    prefix: &str,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !answering(detail, request);
    // An older daemon can show these tools without the data needed to answer them.
    let needs_response = matches!(request.tool_name.as_str(), "AskUserQuestion" | "ExitPlanMode");
    let answer = |id: &'static str, label: String, decision: PermissionDecision, look: Look| {
        let permission = request.id.clone();
        card_button((id, index), label, look, idle).when(idle, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.answer(&permission, decision, cx)))
        })
    };
    let input_key = format!("perm-input-{}", request.id);
    let input_open = detail.toggled.contains(&input_key);
    card(AMBER)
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
                        .child(div().tw_text_xs().text_color(rgb(AMBER_300)).child(format!("{prefix}権限の確認")))
                        .child(
                            div()
                                .mt(px(2.))
                                .flex()
                                .min_w_0()
                                .items_baseline()
                                .gap_2()
                                .font_family(MONO)
                                .child(
                                    div()
                                        .flex_none()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(FOREGROUND))
                                        .child(request.tool_name.clone()),
                                )
                                .when_some(request.summary.clone(), |b, summary| {
                                    b.child(
                                        div()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .tw_text_xs()
                                            .text_color(rgb(MUTED_FG))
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
                        .text_color(rgb(MUTED_FG))
                        .cursor_pointer()
                        .hover_now(|b| b.text_color(rgb(FOREGROUND)))
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&input_key, cx)))
                        .child(chevron(
                            SharedString::from(format!("perm-input-chevron-{}", request.id)),
                            Turn::Quarter,
                            input_open,
                            14.,
                            rgb(MUTED_FG),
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
                            .text_color(rgba(0xfafafacc))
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
                    .text_color(rgb(MUTED_FG))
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
                    b.child(answer("allow", "許可".into(), PermissionDecision::Allow, Look::Primary))
                })
                .when_some(request.always.as_ref().filter(|_| !needs_response), |b, always| {
                    b.child(answer(
                        "always",
                        format!("今後も許可（{}）", clip(always, 60)),
                        PermissionDecision::Always,
                        Look::Secondary,
                    ))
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
                    Look::Deny,
                )),
        )
}

/// A round or square mark of an option, filled when picked.
fn choice_mark(multi: bool, picked: bool) -> impl IntoElement {
    div()
        .flex_none()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .when(multi, |b| b.rounded(px(3.)))
        .when(!multi, |b| b.rounded_full())
        .border_1()
        .border_color(if picked { rgb(SKY_400) } else { rgba(0x00000066) })
        .bg(rgb(if picked { SKY_400 } else { 0xffffff }))
        .when(picked && !multi, |b| {
            b.child(div().size(px(6.)).rounded_full().bg(rgb(0x0a0a0a)))
        })
        .when(picked && multi, |b| b.child(icon("check", 12., rgb(0x0a0a0a))))
}

/// An AskUserQuestion: the options of each question to pick, and its own words besides them.
#[allow(clippy::too_many_arguments)]
fn render_questions(
    index: usize,
    request: &PermissionRequestInfo,
    questions: &[AskedQuestion],
    form: &PermissionForm,
    detail: &Detail,
    agent: &str,
    prefix: &str,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !answering(detail, request);
    let composing = form.fields.iter().any(|f| f.read(cx).is_composing());
    let ready = form.question_ready(detail, cx);
    let controls = form.question.as_ref().expect("question controls");
    let speaker = agent_speaker(agent).to_owned();
    let can_deny = idle && !composing;
    let (send_id, deny_id) = (request.id.clone(), request.id.clone());
    let body = div()
        .flex()
        .flex_col()
        .child(card_title(
            "message-circle-question",
            SKY_400,
            SKY_300,
            format!("{prefix}{speaker} からの質問"),
        ))
        .when(request.answer_as_message, |b| {
            b.child(
                div()
                    .px_3()
                    .pt_1()
                    .tw_text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child("回答は次のメッセージとして送られます"),
            )
        })
        .child(
            div()
                .id(("questions", index))
                .max_h(px(360.))
                .overflow_y_scroll()
                .track_scroll(&controls.scroll)
                .flex()
                .flex_col()
                .gap_4()
                .px_3()
                .pt_2()
                .children(
                    questions
                        .iter()
                        .enumerate()
                        .map(|(q, question)| render_question(index, q, question, &request.id, form, controls, cx)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .px_3()
                .pt_3()
                .pb(px(10.))
                .child(
                    card_button(("answer-questions", index), "回答する", Look::Primary, ready)
                        .track_scroll(&controls.answer.layout)
                        .border_1()
                        .border_color(gpui::transparent_black())
                        .when(ready, |b| {
                            let keyboard_id = send_id.clone();
                            b.track_focus(&controls.answer.handle)
                                .focus(|b| b.border_color(rgb(SKY_400)))
                                .on_click(cx.listener(move |this, _, _, cx| this.answer_questions(&send_id, cx)))
                                .on_key_down(cx.listener(move |this, event, _, cx| {
                                    this.question_answer_key(&keyboard_id, event, cx);
                                }))
                        }),
                )
                .child(
                    card_button(("deny-questions", index), "答えずに止める", Look::Quiet, can_deny).when(
                        can_deny,
                        |b| {
                            b.on_click(
                                cx.listener(move |this, _, _, cx| this.answer(&deny_id, PermissionDecision::Deny, cx)),
                            )
                        },
                    ),
                ),
        );
    motion::panel(
        SharedString::from(format!("questions-panel-{}", request.id)),
        div().flex().flex_col().p(px(1.)).tw_text_sm(),
        // gasho-web's `Panel`: `shadow-xl`.
        card_face(SKY).shadow(TwShadow::Xl.layers()),
        RADIUS_XL,
        body,
    )
}

fn render_question(
    index: usize,
    q: usize,
    question: &AskedQuestion,
    permission_id: &str,
    form: &PermissionForm,
    controls: &QuestionControls,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let multi = question.multi_select;
    let field = form.fields.get(q).cloned();
    let written = field.as_ref().is_some_and(|f| !f.read(cx).text().trim().is_empty());
    let picked_box = |picked: bool| {
        div()
            .flex()
            .items_start()
            .gap(px(10.))
            .px(px(10.))
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(if picked { alpha(SKY_400, 0x99) } else { border() })
            .when(picked, |b| b.bg(soft(SKY)))
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .when_some(question.header.clone(), |b, header| {
                    b.child(
                        div()
                            .mb_1()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(RADIUS_SM))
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
                        .text_color(rgb(FOREGROUND))
                        .child(question.question.clone()),
                )
                .when(multi, |b| {
                    b.child(
                        div()
                            .mt(px(2.))
                            .text_size(px(11.))
                            .text_color(rgb(MUTED_FG))
                            .child("いくつでも選べます"),
                    )
                }),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(question.options.iter().enumerate().map(|(o, option)| {
                    let picked = form.draft.is_picked(q, o);
                    let permission = permission_id.to_owned();
                    let keyboard_id = permission.clone();
                    picked_box(picked)
                        .id(SharedString::from(format!("option-{index}-{q}-{o}")))
                        .py_2()
                        .cursor_pointer()
                        .hover_now(move |b| if picked { b } else { b.border_color(border_hover()) })
                        .when_some(
                            controls.options.get(q).and_then(|options| options.get(o)),
                            |b, focus| {
                                b.track_focus(&focus.handle)
                                    .track_scroll(&focus.layout)
                                    .focus(|b| b.border_color(rgb(SKY_400)))
                                    .on_key_down(cx.listener(move |this, event, window, cx| {
                                        this.question_option_key(
                                            &keyboard_id,
                                            (q, o, multi),
                                            event,
                                            |focus, inner, outer, cx| focus.focus(Some(inner), outer, window, cx),
                                            cx,
                                        );
                                    }))
                            },
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_option(&permission, q, o, cx)))
                        .child(div().flex_none().mt(px(2.)).child(choice_mark(multi, picked)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().text_color(rgb(FOREGROUND)).child(option.label.clone()))
                                .when_some(option.description.clone(), |b, description| {
                                    b.child(
                                        div()
                                            .mt(px(2.))
                                            .tw_text_xs()
                                            .text_color(rgb(MUTED_FG))
                                            .child(description),
                                    )
                                })
                                .when_some(option.preview.clone().filter(|_| picked), |b, preview| {
                                    b.child(
                                        div()
                                            .id(SharedString::from(format!("preview-{index}-{q}-{o}")))
                                            .mt_2()
                                            .max_h(px(240.))
                                            .overflow_y_scroll()
                                            .px(px(10.))
                                            .py_2()
                                            .rounded(px(RADIUS_SM))
                                            .bg(rgba(0x0000004d))
                                            .font_family(MONO)
                                            .text_size(px(11.))
                                            .leading_relaxed()
                                            .text_color(rgba(0xfafafacc))
                                            .child(mono_text(preview)),
                                    )
                                }),
                        )
                }))
                .when_some(field, |b, field| {
                    b.child(
                        picked_box(written)
                            .id(("question-text", q))
                            .track_scroll(&controls.text[q].layout)
                            .items_center()
                            .py(px(6.))
                            .child(choice_mark(multi, written))
                            .child(div().flex_1().min_w_0().child(field)),
                    )
                }),
        )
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
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let speaker = agent_speaker(agent).to_owned();
    let idle = !answering(detail, request);
    let feedback = form.fields.first().cloned();
    let composing = feedback.as_ref().is_some_and(|f| f.read(cx).is_composing());
    let written = feedback.as_ref().is_some_and(|f| !f.read(cx).text().trim().is_empty());
    let ready = idle && !composing;
    let revise_key = format!("revise-{}", request.id);
    let revising = detail.toggled.contains(&revise_key);
    let approve = |id: &'static str, label: &'static str, mode: PlanMode, look: Look| {
        let permission = request.id.clone();
        card_button((id, index), label, look, ready).when(ready, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.approve_plan(&permission, mode, cx)))
        })
    };
    let (back, stop) = (request.id.clone(), request.id.clone());
    let (open_revise, close_revise) = (revise_key.clone(), revise_key);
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
                .text_color(rgb(MUTED_FG))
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
                                    card_button(("plan-send", index), "送る", Look::Primary, ready && written).when(
                                        ready && written,
                                        |b| {
                                            b.on_click(
                                                cx.listener(move |this, _, _, cx| this.send_back_plan(&back, cx)),
                                            )
                                        },
                                    ),
                                )
                                .child(
                                    card_button(("plan-back", index), "戻る", Look::Quiet, true).on_click(
                                        cx.listener(move |this, _, _, cx| this.toggle_fold(&close_revise, cx)),
                                    ),
                                ),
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
                            Look::Primary,
                        ))
                        .child(approve(
                            "plan-default",
                            "はい、編集はその都度承認する",
                            PlanMode::Default,
                            Look::Secondary,
                        ))
                        .child(
                            card_button(
                                ("plan-revise", index),
                                "直してほしいところを伝える",
                                Look::Secondary,
                                ready,
                            )
                            .when(ready, |b| {
                                b.on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&open_revise, cx)))
                            }),
                        )
                        .child(
                            card_button(("plan-stop", index), "止める", Look::Quiet, ready).when(ready, |b| {
                                b.on_click(
                                    cx.listener(move |this, _, _, cx| this.answer(&stop, PermissionDecision::Deny, cx)),
                                )
                            }),
                        ),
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
    let stop_button = |id: gpui::ElementId, label: &'static str| {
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
            .when(enabled, |b| b.cursor_pointer())
            .hover_now(move |b| if enabled { b.bg(rgba(0xffffff14)) } else { b })
            .when(!enabled, |b| b.opacity(0.4))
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
                        .text_color(rgb(NEUTRAL_400))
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
                        .text_color(rgb(NEUTRAL_400))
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
                        )
                        .text_color(rgb(NEUTRAL_500))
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
                    div()
                        .min_h(px(48.))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_2()
                        .py(px(6.))
                        .rounded(px(12.))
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
                                .child(icon(task_icon(task), 16., rgb(0xd4d4d4))),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(rgb(0xf5f5f5))
                                        .child(task.title.clone()),
                                )
                                .child(task_line(task, now).tw_text_xs().text_color(rgb(NEUTRAL_500))),
                        )
                        .child(
                            stop_button(
                                ("stop-task", i).into(),
                                if stopping { "止めています…" } else { "止める" },
                            )
                            .text_color(rgb(0xd4d4d4))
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
                .text_color(rgb(if *error { DESTRUCTIVE } else { AMBER_400 }))
                .child(said.clone())
        }));
    motion::panel(
        "background-panel",
        div().mb_2().flex().flex_col().p(px(1.)),
        div()
            .bg(rgb(CARD))
            .border_1()
            .border_color(border())
            .shadow(TwShadow::Xl.layers()),
        16.,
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
                    .text_color(rgb(if failed { DESTRUCTIVE } else { MUTED_FG }))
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
                        .text_color(rgb(FOREGROUND))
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

/// Whether the machine switches what `feature` names with an input: an older gasho-daemon does not tell, and does.
fn switches(machine: &MachineInfo, feature: &str) -> bool {
    model::supports(&machine.features, feature)
}

/// The model and effort buttons of a message box: the session screen's, or a chat's, which has them only while the
/// Beta feature just-chat-pickers is on (gasho-web's MessageInput, `pickers`).
enum Buttons {
    Session,
    Chat(Option<Pickers>),
}

impl Buttons {
    fn of(live: &Live, machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> Self {
        if session.profile != Some(SessionProfile::Chat) {
            return Self::Session;
        }
        let on = live.machines.beta_enabled(JUST_CHAT_PICKERS);
        Self::Chat(on.then(|| pickers::pickers(machine, session, &detail.picks)).flatten())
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
    let agent = session.agent();
    let shell = session.allows_shell(machine) && is_shell_input(&text);
    let managed = session.managed;
    let sending = view.sending;
    let busy = session.status == SessionStatus::Busy;
    let attachments_len = detail.attachments.len();
    let stop = attachment::is_stop_shown(busy, managed, &text, attachments_len);
    // gasho-web tells the message box of a session it did not start nothing of its work.
    let streaming = managed && busy;
    let allow_attachments = attachment::allows_attachments(machine, session);
    let ready = managed
        && !sending
        && machine.connected
        && (attachments_len == 0 || allow_attachments)
        && attachment::can_send(&text, attachments_len, over_limit(&text));
    let can_attach =
        managed && machine.connected && allow_attachments && !shell && attachments_len < attachment::MAX_FILES;
    // The pickers list Claude Code's models and effort levels: another agent that can switch them has lists of its own.
    let claude = agent == CLAUDE;
    let picks = &detail.picks;
    let model_name = picks
        .model
        .as_ref()
        .and_then(|id| machine.models.iter().find(|m| m.id == *id))
        .map(model_label)
        .or_else(|| session.model.clone());
    let session_buttons = matches!(toolbar.buttons, Buttons::Session);
    // A chat's box has no hints under it: it says how long the text is beside its send button once near the limit.
    let count = text.chars().count();
    let near_limit = !session_buttons && count > MAX_INPUT * 85 / 100;
    let offers_model = session_buttons && claude && machine.can_do(agent, "model");
    let offers_effort = session_buttons && claude && machine.can_do(agent, "effort");
    let chat_pickers = match &toolbar.buttons {
        Buttons::Chat(Some(pickers)) => pickers::render(
            pickers,
            managed && machine.connected,
            view.popover,
            view.wide,
            &Listeners::of(cx),
        ),
        _ => Vec::new(),
    };
    let can_model = managed && !machine.models.is_empty() && switches(machine, "model");
    let effort_now = picks.effort.clone().or_else(|| session.effort.clone());
    let effort_name = effort_now
        .as_deref()
        .and_then(|e| EFFORTS.iter().find(|(id, ..)| *id == e))
        .map(|(_, name, _)| *name);
    let can_effort = managed && switches(machine, "effort");
    let model_pending = picks.model.is_some();
    let effort_pending = picks
        .effort
        .as_ref()
        .is_some_and(|e| Some(e) != session.effort.as_ref())
        || picks.ultracode.is_some_and(|u| u != session.ultracode);
    // gasho-web's `softBtn`, which shrinks while pressed where it `shrinks` (`active:scale-[0.94]`).
    let tool = |id: &'static str, enabled: bool, shrinks: bool| {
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
            .text_color(rgb(NEUTRAL_500))
            .when(enabled, |b| b.cursor_pointer())
            .press(if enabled && shrinks { 0.94 } else { 1. }, Tween::TRANSITION)
            .hover_now(move |b| {
                if enabled {
                    b.bg(rgba(0xffffff12)).text_color(rgb(0xf5f5f5))
                } else {
                    b
                }
            })
            .when(!enabled, |b| b.opacity(0.4))
    };
    let pending_dot = || {
        div()
            .absolute()
            .top(px(6.))
            .right(px(4.))
            .size(px(6.))
            .rounded_full()
            .bg(rgb(AMBER_400))
    };
    let on = Listeners::of(cx);
    let slash = view.slash.clone().map(|skills| SlashList {
        active: detail.slash_active.min(skills.len().saturating_sub(1)),
        loading: detail.skills.is_none(),
        skills,
    });
    let emoji = view.emoji.clone().map(|(found, typed)| EmojiList {
        active: detail.emoji_active.min(found.len().saturating_sub(1)),
        found,
        typed,
    });
    let model_open = view.popover == Some(Popover::Model);
    let droppable = managed && machine.connected && allow_attachments && !shell;
    let message_box =
        div()
            .debug_selector(|| "message-box".into())
            .relative()
            .flex()
            .flex_col()
            .p_2()
            .rounded(px(RADIUS_COMPOSER))
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(if shell {
                alpha(AMBER_400, 0x66)
            } else {
                rgba(0xffffff17)
            })
            // Its own `boxShadow`, `0 1px 2px rgba(0,0,0,0.04), 0 18px 40px -24px rgba(0,0,0,0.25)`, the first drawn over
            // the other.
            .shadow(vec![
                css_shadow(0., 18., 40., -24., hsla(0., 0., 0., 0.25)),
                css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)),
            ])
            .when(!managed, |b| b.opacity(0.6))
            .children(toolbar.top.map(|top| top_edge(top).mb_1()))
            .child(render_slash(slash, detail.slash_scroll.clone(), &on))
            .child(render_emoji(emoji, detail.emoji_scroll.clone(), &on))
            .child(render_attachments(detail, &on))
            .child(if managed {
                fit_height(
                    "prompt-height",
                    DurationSpring::COMPOSER_HEIGHT,
                    div()
                        .min_h(px(40.))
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
                    .text_color(rgb(NEUTRAL_500))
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
                                        .flex_none()
                                        .size(px(36.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(12.))
                                        // `softBtn`: not while it is disabled (`disabled:pointer-events-none`).
                                        .press(if can_attach { 0.94 } else { 1. }, Tween::TRANSITION)
                                        .hover_now(move |b| if can_attach { b.bg(rgba(0xffffff12)) } else { b })
                                        .when(can_attach, |b| {
                                            b.cursor_pointer()
                                                .on_click(cx.listener(|this, _, _, cx| this.pick_attachments(cx)))
                                        })
                                        .when(!can_attach, |b| b.opacity(0.4))
                                        .child(pressed_icon(icon(
                                            "paperclip",
                                            18.,
                                            rgb(if can_attach { 0xd4d4d4 } else { NEUTRAL_500 }),
                                        ))),
                                )
                            })
                            .when(offers_model, |b| {
                                b.child(
                                    div()
                                        .relative()
                                        .child(
                                            tool("pick-model", can_model, true)
                                                .child(
                                                    div()
                                                        .max_w(px(152.))
                                                        .truncate()
                                                        .child(model_name.unwrap_or_else(|| "モデル".into())),
                                                )
                                                .child(chevron(
                                                    "model-chevron",
                                                    Turn::Half,
                                                    model_open,
                                                    14.,
                                                    rgb(NEUTRAL_500),
                                                    Tween::TRANSITION.lasting(200),
                                                ))
                                                .when(model_pending, |b| b.child(pending_dot()))
                                                .when(can_model, |b| {
                                                    b.on_click(cx.listener(|this, _, _, cx| {
                                                        this.toggle_popover(Popover::Model, cx)
                                                    }))
                                                }),
                                        )
                                        .child(render_models(
                                            model_open.then(|| model_rows(machine, session, detail)),
                                            false,
                                            &on,
                                        )),
                                )
                            })
                            .when(offers_effort, |b| {
                                b.child(
                                    div()
                                        .relative()
                                        .child(
                                            // gasho-web's `EffortPicker`, which does not shrink.
                                            tool("pick-effort", can_effort, false)
                                                .child(icon("gauge", 16., rgb(NEUTRAL_500)))
                                                .child(effort_name.unwrap_or("Effort"))
                                                .child(icon("chevron-down", 14., rgb(NEUTRAL_500)))
                                                .when(effort_pending, |b| b.child(pending_dot()))
                                                .when(can_effort, |b| {
                                                    b.on_click(cx.listener(|this, _, _, cx| {
                                                        this.toggle_popover(Popover::Effort, cx)
                                                    }))
                                                }),
                                        )
                                        .when(view.popover == Some(Popover::Effort), |b| {
                                            b.child(render_efforts(machine, session, detail, cx))
                                        }),
                                )
                            })
                            .children(chat_pickers)
                            .when(
                                managed
                                    && machine.can_do(agent, "background")
                                    && !session.background.is_empty()
                                    && toolbar.background,
                                |b| {
                                    b.child(
                                        // The background tasks' button (`views/session.tsx`): it does not shrink.
                                        tool("toggle-background", true, false)
                                            .debug_selector(|| "toggle-background".into())
                                            .tabular_nums()
                                            .child(
                                                spinner("background-spinner", "loader-circle", 16., rgb(SKY_400))
                                                    .over(view.layers.root),
                                            )
                                            .child(format!("{}", session.background.len()))
                                            .on_click(cx.listener(|this, _, _, cx| this.toggle_background(cx))),
                                    )
                                },
                            ),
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
                                        .text_color(rgb(if count > MAX_INPUT { ROSE_500 } else { NEUTRAL_500 }))
                                        .child(format!("{count}/{MAX_INPUT}")),
                                )
                            })
                            .child(send_button(stop, ready, streaming, detail, view.layers.root, cx)),
                    ),
            );
    div()
        .relative()
        .flex()
        .flex_col()
        .child(motion::Glow::new(streaming, view.layers.beneath))
        .map(|b| {
            if droppable {
                b.child(DropTarget::new("drop-files", message_box, RADIUS_COMPOSER))
            } else {
                b.child(message_box)
            }
        })
}

/// The send button, and the stop button it turns into while the agent works, with the ring that turns round it then
/// (`prompt-input.tsx`): it grows under the pointer while it stops (`whileHover`), and shrinks while held down
/// (`whileTap`). While the ring turns, the window's layer draws it with the button's face over it.
fn send_button(
    stop: bool,
    ready: bool,
    streaming: bool,
    detail: &Detail,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let lit = stop || ready;
    let hovered = stop && detail.send_hovered;
    // Neither grows nor shrinks where the OS asks for less motion (`!reduce`).
    let still = motion_reduced(cx);
    let pressed = lit && detail.send_pressed && !still;
    let layer = layer.clone();
    let colors = Timing::from(Tween::TRANSITION.lasting(200));
    div()
        .id("send")
        .debug_selector(|| "send".into())
        .relative()
        .flex_none()
        .size(px(40.))
        .when(lit, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.send_or_stop(cx)))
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
                    b.child(place.child(motion::turning_ring("send-ring", ring, look).over(&layer)))
                } else {
                    b.when(ring_opacity > 0., |b| {
                        b.child(place.child(motion::send_ring(ring.0, ring.1, 0.)))
                    })
                    .child(motion::send_face(look))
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
    skills: Vec<SkillInfo>,
    active: usize,
    /// The skills are yet to be read.
    loading: bool,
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
        let rows = if list.loading {
            vec![
                div()
                    .px_3()
                    .py_2()
                    .text_size(px(12.5))
                    .text_color(rgb(NEUTRAL_500))
                    .child("スキルを読み込んでいます…")
                    .into_any_element(),
            ]
        } else {
            list.skills
                .iter()
                .enumerate()
                .map(|(i, skill)| {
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
                                .text_color(rgb(0xf5f5f5))
                                .child(mono_text(format!("/{}", skill.name))),
                        )
                        .when_some(skill.description.clone(), |b, description| {
                            b.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(12.5))
                                    .text_color(rgb(NEUTRAL_500))
                                    .child(description),
                            )
                        })
                        .into_any_element()
                })
                .collect()
        };
        suggestions(
            "slash-list",
            &scroll,
            look,
            (!list.loading).then_some(list.active),
            rows,
        )
    })
}

/// The emoji the ":" and name written could be, over the message box: ↑↓ pick one, Tab or Enter puts it in, Esc
/// closes. Each by the name it was found by, with the part typed underlined, as gasho-web's `prompt-input.tsx` lists them.
fn render_emoji(list: Option<EmojiList>, scroll: ScrollHandle, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let on = on.clone();
    presence("emoji", list, motion::SUGGESTIONS, move |list, look| {
        let underline = HighlightStyle {
            underline: Some(UnderlineStyle {
                thickness: px(1.),
                color: Some(rgb(NEUTRAL_400).into()),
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
                            .text_color(rgb(0xf5f5f5))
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
            .bg(rgb(CARD))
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

/// A popover over a button of the message box's toolbar.
fn picker(id: &'static str, cx: &Context<Root>) -> gpui::Stateful<gpui::Div> {
    picker_face()
        .id(id)
        .debug_selector(move || id.into())
        .absolute()
        .bottom_full()
        .left_0()
        .mb_2()
        .w(px(288.))
        .p(px(6.))
        .flex()
        .flex_col()
        .rounded(px(16.))
        .occlude()
        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.dismiss_popover(cx)))
}

/// The background, border and shadow of a popover (`shadow-xl`).
pub(super) fn picker_face() -> gpui::Div {
    div()
        .bg(rgb(CARD))
        .border_1()
        .border_color(border())
        .shadow(TwShadow::Xl.layers())
}

fn picker_row(
    id: impl Into<gpui::ElementId>,
    name: String,
    description: Option<String>,
    on: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    picker_row_now(id, name, description, on, false)
}

/// A row of a picker, marked いま where it is what the session uses `now`.
fn picker_row_now(
    id: impl Into<gpui::ElementId>,
    name: String,
    description: Option<String>,
    on: bool,
    now: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    let name = div()
        .min_w_0()
        .truncate()
        .text_size(px(13.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(0xf5f5f5))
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
        .hover_now(|b| b.bg(rgba(0xffffff12)))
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
                    b.child(div().mt(px(2.)).tw_text_xs().text_color(rgb(NEUTRAL_500)).child(d))
                }),
        )
        .when(on, |b| b.child(icon("check", 16., rgb(0xf5f5f5))))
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
        .text_color(rgb(NEUTRAL_500))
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
}

fn model_rows(machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> Vec<ModelRow> {
    let current = detail.picks.model.as_ref();
    let now = model::current(&machine.models, session.model.as_deref());
    machine
        .models
        .iter()
        .map(|m| ModelRow {
            name: model_label(m),
            description: None,
            on: match current {
                Some(id) => *id == m.id,
                None => now == Some(model::Current::Model(m.id.clone())),
            },
            now: false,
            pick: Pick::Model(Some(m.id.clone())),
        })
        .collect()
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
                                    .on_click(on.listener(move |this, _, _, cx| this.pick(pick.clone(), true, cx)))
                            })),
                    ),
            )
            .with_priority(1)
            .into_any_element()
        },
    )
}

/// A model of the picker by its name: the default with the model it is now ("既定（Sonnet 5.5）"), as on gasho-web.
fn model_label(m: &ModelOption) -> String {
    let name = if m.name.is_empty() { &m.id } else { &m.name };
    if m.id == "default" {
        format!("既定（{name}）")
    } else {
        name.clone()
    }
}

fn render_efforts(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let current = detail.picks.effort.clone().or_else(|| session.effort.clone());
    let ultracode = detail.picks.ultracode.unwrap_or(session.ultracode);
    let now = session.ultracode;
    let can_ultracode = switches(machine, "ultracode") && machine.can_do(session.agent(), "ultracode");
    deferred(
        picker("effort-picker", cx)
            .children(EFFORTS.iter().enumerate().map(|(i, (id, name, description))| {
                let on = current.as_deref() == Some(*id);
                picker_row(("effort", i), (*name).to_owned(), Some((*description).to_owned()), on)
                    .on_click(cx.listener(move |this, _, _, cx| this.pick(Pick::Effort((*id).into()), true, cx)))
            }))
            .when(can_ultracode, |b| {
                b.child(div().my_1().h(px(1.)).bg(border())).child(
                    picker_row(
                        "ultracode",
                        "Ultracode".into(),
                        Some("長い作業を最後まで自分で進める".into()),
                        ultracode,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_ultracode(now, cx))),
                )
            }),
    )
    .with_priority(1)
}

/// Under the message box: how it sends (or what became of the last input), and how much is written.
fn render_hints(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    input: Entity<TextInput>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let text = input.read(cx).text();
    let count = text.chars().count();
    let shell = session.allows_shell(machine) && is_shell_input(text);
    let modifier = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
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
            .text_color(rgb(0xd4d4d4))
            .child(label)
    };
    let left = if let Some(error) = detail.error.clone() {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(rgb(ROSE_500))
            .child(error)
            .into_any_element()
    } else if let Some(notice) = detail.notice.clone() {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(rgb(AMBER_400))
            .child(notice)
            .into_any_element()
    } else if session.managed {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap_1()
            .child(key(modifier))
            .child(key("↵"))
            .child(div().flex_1().min_w_0().truncate().child(if shell {
                "でシェルのコマンドを実行"
            } else {
                "で送信"
            }))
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
        .text_color(rgb(NEUTRAL_500))
        .child(left)
        .when(session.managed, |b| {
            b.child(
                div()
                    .flex_none()
                    .tabular_nums()
                    .text_color(rgb(if count > MAX_INPUT {
                        ROSE_500
                    } else if count > MAX_INPUT * 85 / 100 {
                        AMBER_400
                    } else {
                        NEUTRAL_500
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
                    None => b.child(icon(chip.icon, 18., rgb(NEUTRAL_500))),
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
                        .text_color(rgb(0xe5e5e5))
                        .child(chip.name.clone()),
                )
                .child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(11.5))
                        .text_color(rgb(NEUTRAL_500))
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
                .child(pressed_icon(icon("x", 14., rgb(NEUTRAL_500)))),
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
            Some(("送信待ち 2 件。作業が終わったら順に送ります。".into(), MUTED_FG))
        );
        machine.connected = false;
        assert_eq!(
            line(&machine, &detail),
            Some(("working server がオフラインです。".into(), MUTED_FG))
        );
        detail.notice = Some("あとで送ります。".into());
        assert_eq!(line(&machine, &detail), Some(("あとで送ります。".into(), AMBER_400)));
        detail.error = Some("セッションが見つかりません。".into());
        assert_eq!(
            line(&machine, &detail),
            Some(("セッションが見つかりません。".into(), DESTRUCTIVE))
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

    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::{INPUT, Picks, SEND_FAILED_FOR, Screen, Sending};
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
            root.sending_inputs.insert(
                ("m1".into(), "s1".into()),
                Sending {
                    request_id: "r1".into(),
                    text: "hi".into(),
                    attachment_ids: vec![],
                    picks: Picks::default(),
                    browse_gen: 0,
                },
            );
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

    #[test]
    fn the_session_screen_says_an_input_not_taken_on_its_line_of_hints_as_before() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let failed: CommandResult =
            serde_json::from_value(json!({"ok": false, "error": "セッションが見つかりません。"})).expect("a result");
        root.update(cx, |root, cx| {
            root.sending_inputs.insert(
                ("m1".into(), "s1".into()),
                Sending {
                    request_id: "r1".into(),
                    text: "hi".into(),
                    attachment_ids: vec![],
                    picks: Picks::default(),
                    browse_gen: 0,
                },
            );
            root.handle_input_result("r1", &failed, cx);
        });
        assert!(bounds(&root, "send-failed", cx).is_none());
        root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            assert_eq!(
                detail.error.as_deref(),
                Some("gasho-hub が受け付けませんでした: セッションが見つかりません。")
            );
            assert_eq!(detail.send_failed, None);
        });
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
