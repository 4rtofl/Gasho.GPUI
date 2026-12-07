//! The right pane: the open session's transcript, its permission requests and the message to send it.

use gasho_gpui::state::{
    PermissionDecision, PermissionRequestInfo, SessionStatus, TranscriptBlock, TranscriptEntry, TranscriptRole,
    display_name,
};
use gpui::{AnyElement, Context, Entity, div, prelude::*, rgb};

use super::input::TextInput;
use super::theme::{
    ACCENT, ACCENT_SOFT, BORDER, CANVAS, ERROR, ERROR_SOFT, MUTED, SECONDARY, SURFACE, WAITING, WAITING_SOFT, badge,
    button, clip, quiet_button,
};
use super::{Detail, Live, Loading, Root};

/// The right pane with no session open.
pub fn render_empty(live: &Live) -> impl IntoElement + use<> {
    let none = live.machines.list.iter().all(|m| m.sessions.is_empty());
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(rgb(MUTED))
        .child(if none {
            "セッションはまだありません"
        } else {
            "左の一覧からセッションを選んでください"
        })
}

pub fn render(live: &Live, detail: &Detail, input: Entity<TextInput>, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(render_header(live, detail))
        .child(render_transcript(detail, cx))
        .child(render_footer(live, detail, input, cx))
}

fn render_header(live: &Live, detail: &Detail) -> impl IntoElement + use<> {
    let open = live.open_session();
    let name = open.map_or_else(|| detail.transcript.session_id.clone(), |(_, s)| display_name(s));
    let machine = open.map_or_else(|| detail.transcript.machine.clone(), |(m, _)| m.name.clone());
    let mut facts = vec![machine];
    if let Some((_, session)) = open {
        facts.push(session.cwd.clone());
        facts.extend(session.git_branch.clone());
        facts.push(
            match session.agent.as_deref() {
                None | Some("claude") => "Claude Code",
                Some("codex") => "Codex",
                Some(other) => other,
            }
            .to_owned(),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_6()
        .py_4()
        .border_b_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().min_w_0().truncate().text_lg().child(name))
                .when_some(open, |b, (_, session)| b.child(status_badge(session.status))),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(SECONDARY))
                .truncate()
                .child(facts.join(" ・ ")),
        )
}

fn status_badge(status: SessionStatus) -> impl IntoElement {
    match status {
        SessionStatus::Waiting => badge("確認待ち", WAITING, WAITING_SOFT),
        SessionStatus::Busy => badge("実行中", ACCENT, ACCENT_SOFT),
        SessionStatus::Idle => badge("待機", SECONDARY, CANVAS),
        SessionStatus::Unknown => badge("不明", MUTED, CANVAS),
    }
}

fn render_transcript(detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    let transcript = &detail.transcript;
    let loading_older = detail.loading == Some(Loading::Older);
    // Always the first child, so that the entries keep their index for scrolling when it changes.
    let top = if !transcript.loaded && detail.loading.is_some() {
        div()
            .text_xs()
            .text_color(rgb(MUTED))
            .child("トランスクリプトを読み込んでいます…")
    } else if !transcript.loaded {
        // The first ask failed, or the connection was lost before its answer.
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("トランスクリプトを読み込めていません"),
            )
            .child(quiet_button("reload", "再読み込み", true).on_click(cx.listener(|this, _, _, cx| this.reload(cx))))
    } else if transcript.start > 0 {
        div().flex().justify_center().child(
            quiet_button(
                "older",
                if loading_older {
                    "読み込み中…"
                } else {
                    "過去の履歴を読み込む"
                },
                !loading_older,
            )
            .on_click(cx.listener(|this, _, _, cx| this.load_older(cx))),
        )
    } else if transcript.entries.is_empty() {
        div().text_xs().text_color(rgb(MUTED)).child("まだ何もありません")
    } else {
        div()
            .flex()
            .justify_center()
            .text_xs()
            .text_color(rgb(MUTED))
            .child("ここから始まります")
    };
    div()
        .id("transcript")
        .track_scroll(&detail.scroll)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px_6()
        .py_4()
        .flex()
        .flex_col()
        .gap_3()
        .child(top)
        .children(transcript.entries.iter().map(render_entry))
}

fn render_footer(
    live: &Live,
    detail: &Detail,
    input: Entity<TextInput>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let footer = div()
        .flex()
        .flex_col()
        .gap_2()
        .px_6()
        .py_4()
        .border_t_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE))
        .when_some(detail.error.clone(), |b, error| {
            b.child(div().text_xs().text_color(rgb(ERROR)).child(error))
        })
        .when_some(detail.notice.clone(), |b, notice| {
            b.child(div().text_xs().text_color(rgb(SECONDARY)).child(notice))
        });
    match live.open_session().map(|(_, session)| session) {
        None => footer.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .text_color(rgb(MUTED))
                        .child("このセッションは終了しました"),
                )
                .child(
                    quiet_button("gone-close", "閉じる", true)
                        .on_click(cx.listener(|this, _, _, cx| this.close_session(cx))),
                ),
        ),
        Some(session) => footer
            .children(
                session
                    .permission_requests
                    .iter()
                    .enumerate()
                    .map(|(i, request)| render_permission(i, request, detail, cx)),
            )
            .child(if session.managed {
                let sending = detail.sending.is_some();
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(input))
                    .child(
                        button("send", if sending { "送信中…" } else { "送信" }, !sending)
                            .on_click(cx.listener(|this, _, _, cx| this.send_input(cx))),
                    )
            } else {
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("Gasho から起動したセッションではないため、入力を送信できません")
            }),
    }
}

fn render_entry(entry: &TranscriptEntry) -> impl IntoElement {
    let (who, color, ground) = match entry.role {
        TranscriptRole::User => ("あなた", ACCENT, ACCENT_SOFT),
        TranscriptRole::Assistant => ("Claude", SECONDARY, SURFACE),
        TranscriptRole::System => ("システム", MUTED, CANVAS),
        TranscriptRole::Unknown => ("不明", MUTED, CANVAS),
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(ground))
        .child(div().text_xs().text_color(rgb(color)).child(who))
        .when(entry.interrupted, |b| {
            b.child(
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("（ユーザーが中断しました）"),
            )
        })
        .children(entry.blocks.iter().filter_map(render_block))
}

fn render_block(block: &TranscriptBlock) -> Option<AnyElement> {
    let element = match block {
        TranscriptBlock::Text { text } => div().min_w_0().child(text.clone()),
        TranscriptBlock::ToolUse { name, summary, .. } => div()
            .flex()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER))
            .bg(rgb(CANVAS))
            .text_xs()
            .child(div().flex_none().text_color(rgb(SECONDARY)).child(name.clone()))
            .when_some(summary.clone(), |b, summary| {
                b.child(div().min_w_0().text_color(rgb(MUTED)).child(clip(&summary, 300)))
            }),
        TranscriptBlock::ToolResult { content, is_error, .. } => div()
            .px_2()
            .py_1()
            .rounded_md()
            .text_xs()
            .text_color(rgb(if *is_error { ERROR } else { MUTED }))
            .bg(rgb(if *is_error { ERROR_SOFT } else { CANVAS }))
            .child(clip(content, 1500)),
        TranscriptBlock::Image => div().text_xs().text_color(rgb(MUTED)).child("［画像］"),
        TranscriptBlock::Unrecognized => return None,
    };
    Some(element.into_any_element())
}

fn render_permission(
    index: usize,
    request: &PermissionRequestInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !detail.answering.iter().any(|(p, _)| *p == request.id);
    let answer = |id: &'static str, label: String, decision: PermissionDecision, primary: bool| {
        let permission = request.id.clone();
        let make = if primary { button } else { quiet_button };
        make((id, index), label, idle)
            .on_click(cx.listener(move |this, _, _, cx| this.answer(&permission, decision, cx)))
    };
    // "allow" would leave the questions unanswered: this app cannot answer them yet.
    let asks = request.questions.is_some();
    let buttons = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .when(asks, |b| {
            b.child(
                div()
                    .text_xs()
                    .text_color(rgb(SECONDARY))
                    .child("質問への回答は Web 画面（gasho-web）から行ってください"),
            )
        })
        .when(!asks, |b| {
            b.child(answer("allow", "許可".into(), PermissionDecision::Allow, true))
        })
        .when_some(request.always.as_ref().filter(|_| !asks), |b, always| {
            b.child(answer(
                "always",
                format!("常に許可（{}）", clip(always, 60)),
                PermissionDecision::Always,
                false,
            ))
        })
        .child(answer("deny", "拒否".into(), PermissionDecision::Deny, false));
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(WAITING))
        .bg(rgb(WAITING_SOFT))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_none().text_color(rgb(WAITING)).child("権限の確認"))
                .child(div().flex_none().child(request.tool_name.clone()))
                .when_some(request.summary.clone(), |b, summary| {
                    b.child(div().min_w_0().text_color(rgb(SECONDARY)).child(clip(&summary, 200)))
                }),
        )
        .child(div().text_xs().text_color(rgb(MUTED)).child(clip(&request.input, 600)))
        .child(buttons)
}
