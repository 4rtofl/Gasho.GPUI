// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A Reaction's post: the page of one of its runs among the pages of its conversation (4rtofl/Gasho.Epic#823), as the
//! prototype draws it. Its heading (「3 件目 · ci-fix が動いた · 14:04」), the event that ran it, and then, while the
//! session it started is at its prompt, what that session does now and its activity, in the card of its latest page
//! (gasho-web's `RunWorking`, read apart from the conversation open: [`super::AtWork`]); once it is done, the answer
//! card with the session's last reply (or why it started nothing), a button to copy it and 「セッションを開く ↗」.

use gasho_gpui::automation::{AutomationRun, event_text, skip_text};
use gasho_gpui::i18n;
use gasho_gpui::state::{CLAUDE, MachineInfo};
use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::anim::{self, GroupHoverExt, HoverColorsExt, Slots};
use super::super::badge::{Tone, badge};
use super::super::detail::{self, chat_px};
use super::super::focus_ring::FocusRingExt;
use super::super::icons::icon;
use super::super::markdown_view::COPIED_FOR;
use super::super::reply_card;
use super::super::session_tabs::mark_of;
use super::super::tab_stops::{LINK_KEYS, Stops, act};
use super::super::theme::{AMBER_400, EMERALD, FOREGROUND, MUTED_FG, Ping, RING, Shade, TwText, alpha, rgb};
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

/// The page of a post. `at_work`: while its run works, the card of what its session does now, once that is read.
pub(in crate::ui) fn post_page(
    post: &Post<'_>,
    at_work: Option<AnyElement>,
    detail: &Detail,
    scale: f32,
    layer: Option<&Slots>,
    cx: &Context<Root>,
) -> AnyElement {
    let run = post.run;
    // `text-[15px]` whatever the conversation's text size, at the page's `leading-[1.8]`.
    let event = div()
        .debug_selector(|| "post-event".into())
        .mb_6()
        .flex()
        .items_start()
        .gap_2()
        .text_size(px(15.))
        .line_height(gpui::relative(1.8))
        .text_color(alpha(FOREGROUND(), 0xb3))
        .child(div().mt(px(6.)).child(icon("zap", 16., MUTED_FG())))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_color(MUTED_FG()).child(i18n::text("reactions-post-event")))
                .flex()
                .flex_wrap()
                .child(event_link(run, post.offset, &detail.stops, cx)),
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
                        i18n::text("reactions-post-skipped").into(),
                        layer,
                    ))
                }),
        )
        .child(event);
    let body = if run.working() {
        working(post, at_work, layer)
    } else {
        answer(post, detail, scale, cx).into_any_element()
    };
    page.child(body).into_any_element()
}

/// The event, a link to it where it has one (a PR, a comment), as gasho-web's.
fn event_link(run: &AutomationRun, offset: i64, stops: &Stops, cx: &Context<Root>) -> AnyElement {
    let text = event_text(&run.event, offset);
    match run.event.url.clone() {
        Some(url) => {
            let id = SharedString::from(format!("post-event-link-{}", run.id));
            let stop = stops.stop(id.clone(), cx);
            let link = div()
                .id(id)
                .underline()
                .cursor_pointer()
                .hover_now(|s| s.text_color(FOREGROUND()))
                .child(text);
            stop.presses(link, LINK_KEYS, move |_, cx| cx.open_url(&url))
                .focus_ring(Some(&stop.focus))
                .button_outline()
                .into_any_element()
        }
        None => div().child(text).into_any_element(),
    }
}

/// While the session it started is at its prompt (gasho-web's `RunWorking`): the card of what it does now, once its
/// conversation is read; till then, a line that says it is being read, or, while its working server does not list it
/// yet, that it works.
fn working(post: &Post<'_>, at_work: Option<AnyElement>, layer: Option<&Slots>) -> AnyElement {
    let shown = match at_work {
        Some(card) => div().debug_selector(|| "post-at-work".into()).child(card),
        None => {
            let listed = (post.run.session_id.as_deref())
                .is_some_and(|id| (post.machine.sessions.iter()).any(|s| s.session_id == id && s.managed));
            div()
                .debug_selector(|| "post-reading".into())
                .flex()
                .items_center()
                .gap_2()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(detail::place(
                    anim::spinner("post-spinner", "loader-circle", 16., MUTED_FG()).reduced_to(0.),
                    layer,
                ))
                .child(i18n::text(if listed {
                    "common-loading"
                } else {
                    "reactions-post-working"
                }))
        }
    };
    div()
        .debug_selector(|| "post-working".into())
        .child(shown)
        .into_any_element()
}

/// Once it is done: the answer card (gasho-web's `ai-response`), with the session's last reply, or why it started
/// nothing, or that it ended before it replied.
fn answer(post: &Post<'_>, detail: &Detail, scale: f32, cx: &Context<Root>) -> impl IntoElement + use<> {
    let run = post.run;
    let skipped = skip_text(run);
    // What the copy button copies (gasho-web's `copyText`): the reply, or why it started nothing.
    let copied = (run.summary.clone()).or_else(|| skipped.as_deref().map(str::to_owned));
    let session = (run.session_id.as_deref()).and_then(|id| post.machine.sessions.iter().find(|s| s.session_id == id));
    let model = session.and_then(reply_card::model_of);
    let (status, status_color) = if skipped.is_some() {
        ("reactions-post-skipped", rgb(AMBER_400))
    } else {
        ("reactions-post-done", MUTED_FG())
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
        (None, Some(summary)) => {
            detail::render_markdown(&key, summary, detail, &detail.text_picks, cx).into_any_element()
        }
        (None, None) => div()
            .text_size(px(14.))
            .text_color(MUTED_FG())
            .child((run.error.clone()).unwrap_or_else(|| i18n::text("reactions-post-no-reply").into()))
            .into_any_element(),
    };
    let open = session.map(|s| (post.machine.id.clone(), s.session_id.clone()));
    // A session it started that is no longer there (gasho-web's 「終了したセッション」).
    let ended = open.is_none() && run.session_id.is_some();
    let copy_id = SharedString::from(format!("post-copy-{}", run.id));
    // ✓ for a while once it was copied, as a reply's card has.
    let was_copied = detail.copied.as_deref() == Some(copy_id.as_ref());
    let footer = div()
        .ml(px(-8.))
        .flex()
        .items_center()
        .gap(px(2.))
        .pt_3()
        .when_some(copied, |b, text| {
            let stop = detail.stops.stop(copy_id.clone(), cx);
            let button = card_button(copy_id.clone())
                .debug_selector(|| "post-copy".into())
                .tooltip(super::super::tooltip::text(i18n::text("common-copy")))
                .child(if was_copied {
                    div()
                        .debug_selector(|| "post-copied".into())
                        .child(icon("code-check", 15., rgb(EMERALD)))
                } else {
                    div().child(
                        icon("code-copy", 15., MUTED_FG())
                            .group_hover_now(copy_id.clone(), |s| s.text_color(FOREGROUND())),
                    )
                });
            let copy = act(cx, move |this, _, cx| this.copy_code(&copy_id, &text, COPIED_FOR, cx));
            b.child(stop.button(button, Some(copy)).ring_color(RING()))
        })
        .when_some(open, |b, (machine, session)| {
            let id = SharedString::from(format!("post-session-{}", run.id));
            let stop = detail.stops.stop(id.clone(), cx);
            let button = card_button(id.clone())
                .debug_selector(|| "post-session".into())
                .gap(px(6.))
                .px_2()
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .hover_now(|s| s.text_color(FOREGROUND()))
                .child(i18n::text("reactions-open-session"))
                .child(icon("arrow-up-right", 14., MUTED_FG()).group_hover_now(id, |s| s.text_color(FOREGROUND())));
            let open = act(cx, move |this, _, cx| this.open_session(&machine, &session, cx));
            b.child(stop.button(button, Some(open)))
        })
        .when(ended, |b| {
            b.child(
                div()
                    .debug_selector(|| "post-ended".into())
                    .px_2()
                    .text_size(px(13.))
                    .text_color(MUTED_FG())
                    .child(i18n::text("reactions-session-ended")),
            )
        });
    div()
        .debug_selector(|| "post-answer".into())
        .rounded(px(20.))
        .bg(rgb(Shade::new(0x121212, 0xffffff)))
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
                        .children(model.map(|m| {
                            let selector = format!("post-model-{m}");
                            div()
                                .debug_selector(move || selector)
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(m)
                        })),
                )
                .child(
                    div()
                        .debug_selector(|| "post-status".into())
                        .flex()
                        .items_center()
                        .gap_3()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(div().text_color(status_color).child(i18n::text(status)))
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
        .hover_now(|s| s.bg(rgb(Shade::new(0x242424, 0xf2f2f2))))
}
