// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Reaction's post: the page of one of its runs among the pages of its conversation (4rtofl/Gasho.Epic#823), as the
//! prototype draws it. Its heading (「3 件目 · ci-fix が動いた · 14:04」), the event that ran it, and then, while the
//! session it started is at its prompt, 「いまの様子」 and its activity; once it is done, the answer card with the
//! session's last reply (or why it started nothing), a button to copy it and 「セッションを開く ↗」.

use gasho_gpui::automation::{AutomationRun, event_text, skip_text};
use gasho_gpui::state::{CLAUDE, MachineInfo, SessionStatus};
use gpui::{AnyElement, ClipboardItem, Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::anim::{self, GroupHoverExt, HoverColorsExt, Slots};
use super::super::badge::{Tone, badge};
use super::super::detail::{self, chat_px};
use super::super::icons::icon;
use super::super::session_tabs::mark_of;
use super::super::theme::{AMBER_400, EMERALD, FOREGROUND, MUTED_FG, Ping, SKY_400, TwText, alpha, rgb};
use super::super::{Detail, Root};

/// What a post's page shows of its run.
pub(in crate::ui) struct Post<'a> {
    pub(in crate::ui) run: &'a AutomationRun,
    /// The working server of its Reaction.
    pub(in crate::ui) machine: &'a MachineInfo,
    /// 「3 件目 · ci-fix が動いた · 14:04」.
    pub(in crate::ui) head: String,
    /// When the session's reply came, and how long it took: 「14:06 · 2 分」.
    pub(in crate::ui) replied: Option<String>,
    /// The time zone's offset, for the event's own time.
    pub(in crate::ui) offset: i64,
}

/// The page of a post.
pub(in crate::ui) fn post_page(
    post: &Post<'_>,
    detail: &Detail,
    scale: f32,
    layer: Option<&Slots>,
    cx: &Context<Root>,
) -> AnyElement {
    let run = post.run;
    let event = div()
        .debug_selector(|| "post-event".into())
        .mb_6()
        .flex()
        .items_start()
        .gap_2()
        .text_size(chat_px(14., scale))
        .line_height(gpui::relative(1.625))
        .text_color(alpha(FOREGROUND(), 0xb3))
        .child(div().mt(px(4.)).child(icon("zap", 16., MUTED_FG())))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_color(MUTED_FG()).child("出来事："))
                .flex()
                .flex_wrap()
                .child(event_link(run, post.offset, cx)),
        );
    let page = div()
        .debug_selector(|| "post-page".into())
        .flex()
        .flex_col()
        .text_size(chat_px(16., scale))
        .line_height(gpui::relative(1.8))
        .text_color(alpha(FOREGROUND(), 0xe6))
        .child(
            div()
                .debug_selector(|| "post-head".into())
                .mb_1()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(post.head.clone())
                .when(run.skipped.is_some(), |b| {
                    b.child(badge(
                        SharedString::from(format!("post-skipped-{}", run.id)),
                        Tone::Warning,
                        Some(Ping::Still),
                        "見送り".into(),
                        layer,
                    ))
                }),
        )
        .child(event);
    let body = if run.working() {
        working(post, scale, layer).into_any_element()
    } else {
        answer(post, detail, scale, cx).into_any_element()
    };
    page.child(body).into_any_element()
}

/// The event, a link to it where it has one (a PR, a comment), as gasho-web's.
fn event_link(run: &AutomationRun, offset: i64, cx: &Context<Root>) -> AnyElement {
    let text = event_text(&run.event, offset);
    match run.event.url.clone() {
        Some(url) => div()
            .id(SharedString::from(format!("post-event-link-{}", run.id)))
            .underline()
            .cursor_pointer()
            .hover_now(|s| s.text_color(FOREGROUND()))
            .child(text)
            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
            .into_any_element(),
        None => div().child(text).into_any_element(),
    }
}

/// While the session it started is at its prompt: 「いまの様子」 (what it waits for, or that it works), and the
/// activity's heading with 「実行中」.
fn working(post: &Post<'_>, scale: f32, layer: Option<&Slots>) -> impl IntoElement + use<> {
    let session =
        (post.run.session_id.as_deref()).and_then(|id| post.machine.sessions.iter().find(|s| s.session_id == id));
    let now = match session {
        Some(s) if s.waiting_for.is_some() => s.waiting_for.clone().unwrap_or_default(),
        Some(s) if s.status == SessionStatus::Waiting => "あなたの答えを待っています。".into(),
        Some(_) => "作業しています。".into(),
        None => "セッションを起動しています。".into(),
    };
    div()
        .debug_selector(|| "post-working".into())
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .rounded(px(14.))
                .bg(alpha(FOREGROUND(), 0x0a))
                .px(px(14.))
                .py_3()
                .child(div().mt(px(2.)).child(detail::place(
                    anim::spinner("post-spinner", "loader-circle", 16., rgb(SKY_400)).reduced_to(0.),
                    layer,
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(MUTED_FG())
                                .child("いまの様子"),
                        )
                        .child(
                            div()
                                .debug_selector(|| "post-now".into())
                                .text_size(chat_px(14., scale))
                                .line_height(gpui::relative(1.625))
                                .text_color(FOREGROUND())
                                .child(now),
                        ),
                ),
        )
        .child(
            div()
                .min_h(px(32.))
                .flex()
                .items_center()
                .gap_2()
                .py_2()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child("Activity"),
                )
                .child(div().size(px(4.)).rounded_full().bg(alpha(FOREGROUND(), 0x1a)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .tw_text_xs()
                        .text_color(FOREGROUND())
                        .child(detail::place(
                            anim::pulse("post-running", 1., || {
                                div().size(px(6.)).rounded_full().bg(rgb(EMERALD))
                            }),
                            layer,
                        ))
                        .child("実行中"),
                ),
        )
}

/// Once it is done: the answer card (gasho-web's `ai-response`), with the session's last reply, or why it started
/// nothing, or that it ended before it replied.
fn answer(post: &Post<'_>, detail: &Detail, scale: f32, cx: &Context<Root>) -> impl IntoElement + use<> {
    let run = post.run;
    let skipped = skip_text(run);
    // What the copy button copies (gasho-web's `copyText`): the reply, or why it started nothing.
    let copied = run.summary.clone().or_else(|| skipped.map(str::to_owned));
    let session = (run.session_id.as_deref()).and_then(|id| post.machine.sessions.iter().find(|s| s.session_id == id));
    let model = session.and_then(|s| s.model.clone());
    let (status, status_color) = if skipped.is_some() {
        ("見送り", rgb(AMBER_400))
    } else {
        ("完了", MUTED_FG())
    };
    let key = format!("post-{}", run.id);
    // As gasho-web's: why it started nothing, else the reply, else why there is none.
    let body = match (skipped, &run.summary) {
        (Some(skipped), _) => div()
            .flex()
            .flex_col()
            .gap_1()
            .text_size(px(14.))
            .child(
                div()
                    .debug_selector(|| "post-skipped".into())
                    .flex()
                    .items_start()
                    .gap_2()
                    .text_color(rgb(AMBER_400))
                    .child(div().mt(px(4.)).child(icon("triangle-alert", 16., rgb(AMBER_400))))
                    .child(div().flex_1().min_w_0().child(skipped)),
            )
            .children(run.error.clone().map(|e| div().text_color(MUTED_FG()).child(e)))
            .into_any_element(),
        (None, Some(summary)) => detail::render_markdown(&key, summary, detail, cx).into_any_element(),
        (None, None) => div()
            .text_size(px(14.))
            .text_color(MUTED_FG())
            .child(run.error.clone().unwrap_or_else(|| "返答の文はありません。".into()))
            .into_any_element(),
    };
    let open = session.map(|s| (post.machine.id.clone(), s.session_id.clone()));
    // A session it started that is no longer there (gasho-web's 「終了したセッション」).
    let ended = open.is_none() && run.session_id.is_some();
    let copy_id = SharedString::from(format!("post-copy-{}", run.id));
    let footer = div()
        .ml(px(-8.))
        .flex()
        .items_center()
        .gap(px(2.))
        .pt_3()
        .when_some(copied, |b, text| {
            b.child(
                card_button(copy_id.clone())
                    .tooltip(super::super::tooltip::text("コピー"))
                    .child(
                        icon("copy", 15., MUTED_FG()).group_hover_now(copy_id.clone(), |s| s.text_color(FOREGROUND())),
                    )
                    .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))),
            )
        })
        .when_some(open, |b, (machine, session)| {
            let id = SharedString::from(format!("post-session-{}", run.id));
            b.child(
                card_button(id.clone())
                    .debug_selector(|| "post-session".into())
                    .gap(px(6.))
                    .px_2()
                    .text_size(px(13.))
                    .text_color(MUTED_FG())
                    .hover_now(|s| s.text_color(FOREGROUND()))
                    .child("セッションを開く")
                    .child(icon("arrow-up-right", 14., MUTED_FG()).group_hover_now(id, |s| s.text_color(FOREGROUND())))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_session(&machine, &session, cx))),
            )
        })
        .when(ended, |b| {
            b.child(
                div()
                    .debug_selector(|| "post-ended".into())
                    .px_2()
                    .text_size(px(13.))
                    .text_color(MUTED_FG())
                    .child("終了したセッション"),
            )
        });
    div()
        .debug_selector(|| "post-answer".into())
        .rounded(px(20.))
        .bg(rgb(0x121212))
        .border_1()
        .border_color(alpha(FOREGROUND(), 0x1a))
        .p_4()
        .text_color(alpha(FOREGROUND(), 0xe6))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap(px(10.))
                        .children(mark_of(CLAUDE, 18.))
                        .child(
                            div()
                                .text_size(px(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(FOREGROUND())
                                .child("Claude"),
                        )
                        .children(model.map(|m| div().tw_text_xs().text_color(MUTED_FG()).child(m))),
                )
                .child(
                    div()
                        .debug_selector(|| "post-status".into())
                        .flex()
                        .items_center()
                        .gap_3()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(div().text_color(status_color).child(status))
                        .children(post.replied.clone().map(|at| div().tabular_nums().child(at))),
                ),
        )
        .child(
            div()
                .mt_3()
                .text_size(chat_px(14., scale))
                .line_height(gpui::relative(1.625))
                .child(body),
        )
        .child(footer)
}

/// A button of the card's footer (`cbtn`): 32 high, brighter under the pointer.
fn card_button(id: SharedString) -> anim::Hovered<gpui::Stateful<gpui::Div>> {
    div()
        .id(id.clone())
        .hover_group(id)
        .h_8()
        .min_w(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(10.))
        .cursor_pointer()
        .hover_now(|s| s.bg(gpui::rgb(0x242424)))
}
