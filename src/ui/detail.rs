//! The right pane: the open session's transcript, its permission requests and the message to send it.

use gasho_gpui::markdown::{self, Block, Inline};
use gasho_gpui::state::{
    AskedQuestion, PermissionDecision, PermissionRequestInfo, PlanMode, SentFileKind, SentFiles, SessionInfo,
    SessionStatus, TranscriptBlock, TranscriptEntry, TranscriptRole, display_name,
};
use gpui::{
    AnyElement, Context, Entity, FontWeight, HighlightStyle, ObjectFit, SharedString, StyledText, div, img, prelude::*,
    px, rgb,
};

use super::input::TextInput;
use super::theme::{
    ACCENT, ACCENT_SOFT, BORDER, CANVAS, CODE, ERROR, ERROR_SOFT, MONO, MUTED, SECONDARY, SURFACE, TEXT, WAITING,
    WAITING_SOFT, badge, button, clip, mono_box, quiet_button,
};
use super::{Detail, INPUT, Live, Loading, MediaEntry, PermissionForm, RENAME, Root};

/// The most the permission requests take of the footer, below which they scroll: the window is at least 480 high.
const PERMISSIONS_HEIGHT: f32 = 220.;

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

pub fn render(
    live: &Live,
    detail: &Detail,
    inputs: &[Entity<TextInput>],
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .child(render_header(live, detail, inputs[RENAME].clone(), cx))
        .child(render_transcript(detail, cx))
        .child(render_footer(live, detail, inputs[INPUT].clone(), cx))
}

fn render_header(
    live: &Live,
    detail: &Detail,
    rename: Entity<TextInput>,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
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
                .child(div().flex_1().min_w_0().truncate().text_lg().child(name))
                .when_some(open, |b, (_, session)| b.child(status_badge(session.status)))
                .when_some(
                    open.filter(|(_, s)| s.managed && !detail.editing_name && !detail.confirm_remove),
                    |b, (_, session)| b.child(render_actions(session, detail, cx)),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(SECONDARY))
                .truncate()
                .child(facts.join(" ・ ")),
        )
        .when(open.is_some_and(|(_, s)| s.managed), |b| {
            b.when(detail.editing_name, |b| b.child(render_rename(detail, rename, cx)))
                .when(detail.confirm_remove, |b| b.child(render_remove(detail, cx)))
        })
}

/// What can be done to a session started from Gasho.
fn render_actions(session: &SessionInfo, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    let can_interrupt = session.status == SessionStatus::Busy && detail.interrupting.is_none();
    div()
        .flex()
        .flex_none()
        .gap_2()
        .child(
            quiet_button(
                "interrupt",
                if detail.interrupting.is_some() {
                    "中断中…"
                } else {
                    "中断"
                },
                can_interrupt,
            )
            .when(can_interrupt, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.interrupt(cx)))
            }),
        )
        .child(
            quiet_button("rename", "名前を変更", true)
                .on_click(cx.listener(|this, _, window, cx| this.start_rename(window, cx))),
        )
        .child(quiet_button("remove", "削除", true).on_click(cx.listener(|this, _, _, cx| this.ask_remove(cx))))
}

fn render_rename(detail: &Detail, field: Entity<TextInput>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let saving = detail.renaming.is_some();
    let ready = !saving && !field.read(cx).is_composing() && !field.read(cx).text().trim().is_empty();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(div().flex_1().min_w_0().child(field))
        .child(
            button("rename-save", if saving { "保存中…" } else { "保存" }, ready).when(ready, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.save_rename(cx)))
            }),
        )
        .child(
            quiet_button("rename-cancel", "キャンセル", true)
                .on_click(cx.listener(|this, _, _, cx| this.cancel_rename(cx))),
        )
}

fn render_remove(detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    let removing = detail.removing.is_some();
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(rgb(ERROR))
                .child("このセッションを終了して一覧から削除します。よろしいですか？"),
        )
        .child(
            button(
                "remove-confirm",
                if removing { "削除中…" } else { "本当に削除" },
                !removing,
            )
            .bg(rgb(ERROR))
            .when(!removing, |b| b.on_click(cx.listener(|this, _, _, cx| this.remove(cx)))),
        )
        .child(
            quiet_button("remove-cancel", "キャンセル", !removing).when(!removing, |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.cancel_remove(cx)))
            }),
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
        .children(transcript.entries.iter().map(|entry| render_entry(entry, detail, cx)))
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
        None if detail.awaiting => footer.child(
            div()
                .text_color(rgb(MUTED))
                .child("セッションが始まるのを待っています…"),
        ),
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
            .when(!session.permission_requests.is_empty(), |b| {
                // Scrolled within a height that leaves the transcript and the input room even in the smallest
                // window, so that the answers of many questions stay within reach.
                b.child(
                    div()
                        .id("permissions")
                        .max_h(px(PERMISSIONS_HEIGHT))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(session.permission_requests.iter().enumerate().map(|(i, request)| {
                            let form = detail.forms.iter().find(|f| f.permission_id == request.id);
                            match (form, &request.questions, &request.plan) {
                                (Some(form), Some(questions), _) if !questions.is_empty() => {
                                    render_questions(i, request, questions, form, detail, cx).into_any_element()
                                }
                                (Some(form), _, Some(plan)) => {
                                    render_plan(i, request, plan, form, detail, cx).into_any_element()
                                }
                                _ => render_permission(i, request, detail, cx).into_any_element(),
                            }
                        })),
                )
            })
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

fn render_entry(entry: &TranscriptEntry, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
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
        .children(
            entry
                .blocks
                .iter()
                .enumerate()
                .filter_map(|(index, block)| render_block(entry, index, block, detail, cx)),
        )
}

/// What a tool call or result is known by among the folds the user opened or closed: its call's id, else its place.
pub(super) fn fold_key(entry: &TranscriptEntry, index: usize, block: &TranscriptBlock) -> String {
    let (kind, id) = match block {
        TranscriptBlock::ToolUse { id, .. } => ("use", id),
        TranscriptBlock::ToolResult { tool_use_id, .. } => ("result", tool_use_id),
        _ => ("block", &None),
    };
    match id {
        Some(id) if !id.is_empty() => format!("{kind}:{id}"),
        _ => format!("{kind}:{}:{index}", entry.uuid),
    }
}

fn render_block(
    entry: &TranscriptEntry,
    index: usize,
    block: &TranscriptBlock,
    detail: &Detail,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let key = fold_key(entry, index, block);
    let element = match block {
        TranscriptBlock::Text { text } => render_markdown(text).into_any_element(),
        TranscriptBlock::ToolUse { sent: Some(sent), .. } => render_sent(&key, sent, detail, cx).into_any_element(),
        TranscriptBlock::ToolUse {
            name, input, summary, ..
        } => {
            let open = detail.toggled.contains(&key);
            let title = div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(div().flex_none().text_color(rgb(SECONDARY)).child(name.clone()))
                .when_some(summary.clone(), |b, summary| {
                    b.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(MUTED))
                            .child(clip(&summary, 200)),
                    )
                });
            fold(&key, open, false, title, input, cx).into_any_element()
        }
        TranscriptBlock::ToolResult { content, is_error, .. } => {
            // An error is open until it is closed; any other result is closed until it is opened.
            let open = *is_error != detail.toggled.contains(&key);
            let first = content.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
            let title = div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap_2()
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(if *is_error { ERROR } else { SECONDARY }))
                        .child(if *is_error { "エラー" } else { "ツール出力" }),
                )
                .when(!open, |b| {
                    b.child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(MUTED))
                            .child(clip(first.trim(), 120)),
                    )
                })
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(MUTED))
                        .child(format!("{} 文字", content.chars().count())),
                );
            fold(&key, open, *is_error, title, content, cx).into_any_element()
        }
        TranscriptBlock::Image => div()
            .text_xs()
            .text_color(rgb(MUTED))
            .child("［画像］")
            .into_any_element(),
        TranscriptBlock::Unrecognized => return None,
    };
    Some(element)
}

/// A tool call or result in one line, which a click opens on `body` in monospace and closes again.
fn fold(
    key: &str,
    open: bool,
    error: bool,
    title: gpui::Div,
    body: &str,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let toggle = key.to_owned();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(if error { ERROR } else { BORDER }))
        .bg(rgb(if error { ERROR_SOFT } else { CANVAS }))
        .text_xs()
        .child(
            div()
                .id(SharedString::from(format!("fold-{key}")))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_fold(&toggle, cx)))
                .child(
                    div()
                        .flex_none()
                        .text_color(rgb(MUTED))
                        .child(if open { "▼" } else { "▶" }),
                )
                .child(title),
        )
        .when(open, |b| {
            // A very long output would take long to lay out; the start of it says what it was.
            b.child(
                mono_box(SharedString::from(format!("fold-body-{key}")), clip(body, 20_000), 320.)
                    .bg(rgb(SURFACE))
                    .when(error, |b| b.text_color(rgb(ERROR))),
            )
        })
}

fn render_markdown(text: &str) -> impl IntoElement + use<> {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .children(markdown::parse(text).iter().map(render_md_block))
}

fn render_md_block(block: &Block) -> AnyElement {
    match block {
        Block::Paragraph(spans) => div().min_w_0().child(styled(spans)).into_any_element(),
        Block::Heading { level, spans } => div()
            .min_w_0()
            .font_weight(FontWeight::BOLD)
            .map(|b| match level {
                1 => b.text_xl(),
                2 => b.text_lg(),
                _ => b.text_base(),
            })
            .child(styled(spans))
            .into_any_element(),
        Block::CodeBlock { lang, code } => div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER))
            .bg(rgb(CANVAS))
            .when_some(lang.clone(), |b, lang| {
                b.child(div().text_xs().text_color(rgb(MUTED)).child(lang))
            })
            // Long lines wrap: the pane is narrow and has no room to scroll sideways in.
            .child(
                div()
                    .font_family(MONO)
                    .text_xs()
                    .text_color(rgb(TEXT))
                    .child(code.clone()),
            )
            .into_any_element(),
        Block::List { ordered, items } => div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .children(items.iter().map(|item| {
                let mark = match (ordered, item.number) {
                    (true, Some(n)) => format!("{n}."),
                    _ => "•".to_owned(),
                };
                div()
                    .flex()
                    .gap_2()
                    .pl(px(16. * item.depth.min(6) as f32))
                    .child(div().flex_none().min_w(px(16.)).text_color(rgb(SECONDARY)).child(mark))
                    .child(div().flex_1().min_w_0().child(styled(&item.spans)))
            }))
            .into_any_element(),
        Block::Quote(blocks) => div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .pl_3()
            .border_l_2()
            .border_color(rgb(BORDER))
            .text_color(rgb(SECONDARY))
            .children(blocks.iter().map(render_md_block))
            .into_any_element(),
    }
}

/// One run of text with its inline code and bold, so that it wraps as one.
fn styled(spans: &[Inline]) -> StyledText {
    let mut text = String::new();
    let mut highlights = Vec::new();
    for span in spans {
        let start = text.len();
        let style = match span {
            Inline::Text(t) => {
                text.push_str(t);
                continue;
            }
            Inline::Code(t) => {
                text.push_str(t);
                HighlightStyle {
                    color: Some(rgb(CODE).into()),
                    background_color: Some(rgb(CANVAS).into()),
                    ..HighlightStyle::default()
                }
            }
            Inline::Bold(t) => {
                text.push_str(t);
                HighlightStyle {
                    font_weight: Some(FontWeight::BOLD),
                    ..HighlightStyle::default()
                }
            }
        };
        highlights.push((start..text.len(), style));
    }
    StyledText::new(text).with_highlights(highlights)
}

/// The files Claude sent with SendUserFile: the images drawn, the rest named.
fn render_sent(key: &str, sent: &SentFiles, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_2()
        .rounded_md()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE))
        .child(
            div()
                .text_xs()
                .text_color(rgb(SECONDARY))
                .child(if sent.files.len() > 1 {
                    format!("送信されたファイル（{} 件）", sent.files.len())
                } else {
                    "送信されたファイル".to_owned()
                }),
        )
        .when_some(sent.caption.clone().filter(|c| !c.trim().is_empty()), |b, caption| {
            b.child(render_markdown(&caption))
        })
        .children(sent.files.iter().enumerate().map(|(f, file)| {
            let id = format!("{key}-{f}");
            if file.kind == SentFileKind::Image && !sent.attach {
                render_image(&id, &file.path, detail.media.get(&file.path), cx).into_any_element()
            } else {
                let kind = match (sent.attach, file.kind) {
                    (_, SentFileKind::Video) => "動画",
                    (true, _) => "添付",
                    (false, _) => "ファイル",
                };
                file_chip(kind, &file.path, None).into_any_element()
            }
        }))
}

fn render_image(id: &str, path: &str, entry: Option<&MediaEntry>, cx: &Context<Root>) -> impl IntoElement + use<> {
    let body = match entry {
        None | Some(MediaEntry::Loading) => div()
            .text_xs()
            .text_color(rgb(MUTED))
            .child("画像を読み込み中…")
            .into_any_element(),
        Some(MediaEntry::Loaded(image)) => img(image.clone())
            .max_w_full()
            .max_h(px(360.))
            .object_fit(ObjectFit::Contain)
            .into_any_element(),
        Some(MediaEntry::Unsupported(mime)) => {
            let mime = if mime.is_empty() { "種類不明" } else { mime.as_str() };
            file_chip("画像", path, Some(format!("この形式は表示できません: {mime}"))).into_any_element()
        }
        Some(MediaEntry::Failed(error)) => {
            let retry = path.to_owned();
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .text_color(rgb(ERROR))
                        .child(format!("画像を読み込めませんでした: {error}")),
                )
                .child(
                    quiet_button(SharedString::from(format!("media-retry-{id}")), "再読み込み", true)
                        .on_click(cx.listener(move |this, _, _, cx| this.retry_media(&retry, cx))),
                )
                .into_any_element()
        }
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(body)
        .child(div().text_xs().text_color(rgb(MUTED)).truncate().child(path.to_owned()))
}

/// A file named by its kind, its name and where it is.
fn file_chip(kind: &'static str, path: &str, note: Option<String>) -> impl IntoElement + use<> {
    let name = path.rsplit(['/', '\\']).find(|n| !n.is_empty()).unwrap_or(path);
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(CANVAS))
        .text_xs()
        .child(badge(kind, SECONDARY, SURFACE))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(div().truncate().text_color(rgb(TEXT)).child(name.to_owned()))
                .child(div().truncate().text_color(rgb(MUTED)).child(path.to_owned()))
                .when_some(note, |b, note| b.child(div().text_color(rgb(WAITING)).child(note))),
        )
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
    // "allow" would leave the questions unanswered, and there are none to answer them with.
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
                    .child("答えられる質問がありません"),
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
    permission_card(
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

fn permission_card(title: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .rounded_md()
        .border_1()
        .border_color(rgb(WAITING))
        .bg(rgb(WAITING_SOFT))
        .child(title)
}

fn card_title(title: &'static str) -> impl IntoElement {
    div().text_color(rgb(WAITING)).child(title)
}

/// An AskUserQuestion: the options of each question to pick, and a field to write in besides them.
fn render_questions(
    index: usize,
    request: &PermissionRequestInfo,
    questions: &[AskedQuestion],
    form: &PermissionForm,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !detail.answering.iter().any(|(p, _)| *p == request.id);
    let composing = form.fields.iter().any(|f| f.read(cx).is_composing());
    let ready = idle && !composing && form.draft.is_complete();
    let can_deny = idle && !composing;
    let (send_id, deny_id) = (request.id.clone(), request.id.clone());
    permission_card(card_title("Claude からの質問"))
        .when(request.answer_as_message, |b| {
            b.child(
                div()
                    .text_xs()
                    .text_color(rgb(SECONDARY))
                    .child("回答は次のメッセージとして送られます"),
            )
        })
        .children(
            questions
                .iter()
                .enumerate()
                .map(|(q, question)| render_question(index, q, question, &request.id, form, cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    button(("answer-questions", index), "回答を送る", ready).when(ready, |b| {
                        b.on_click(cx.listener(move |this, _, _, cx| this.answer_questions(&send_id, cx)))
                    }),
                )
                .child(
                    quiet_button(("deny-questions", index), "拒否", can_deny).when(can_deny, |b| {
                        b.on_click(
                            cx.listener(move |this, _, _, cx| this.answer(&deny_id, PermissionDecision::Deny, cx)),
                        )
                    }),
                ),
        )
}

fn render_question(
    index: usize,
    q: usize,
    question: &AskedQuestion,
    permission_id: &str,
    form: &PermissionForm,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let multi = question.multi_select;
    div()
        .flex()
        .flex_col()
        .gap_2()
        .pt_2()
        .border_t_1()
        .border_color(rgb(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .when_some(question.header.clone(), |b, header| {
                    b.child(badge(header, SECONDARY, SURFACE))
                })
                .child(div().min_w_0().child(question.question.clone()))
                .child(div().flex_none().text_xs().text_color(rgb(MUTED)).child(if multi {
                    "（複数選べます）"
                } else {
                    "（1 つ選びます）"
                })),
        )
        .children(question.options.iter().enumerate().map(|(o, option)| {
            let picked = form.draft.is_picked(q, o);
            let mark = match (multi, picked) {
                (true, true) => "☑",
                (true, false) => "☐",
                (false, true) => "●",
                (false, false) => "○",
            };
            let id = SharedString::from(format!("option-{index}-{q}-{o}"));
            let permission = permission_id.to_owned();
            div()
                .id(id)
                .flex()
                .flex_col()
                .gap_1()
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(rgb(if picked { ACCENT } else { BORDER }))
                .bg(rgb(if picked { ACCENT_SOFT } else { SURFACE }))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_option(&permission, q, o, cx)))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .flex_none()
                                .text_color(rgb(if picked { ACCENT } else { MUTED }))
                                .child(mark),
                        )
                        .child(div().min_w_0().text_color(rgb(TEXT)).child(option.label.clone())),
                )
                .when_some(option.description.clone(), |b, description| {
                    b.child(div().text_xs().text_color(rgb(SECONDARY)).child(description))
                })
                .when_some(option.preview.clone().filter(|_| picked), |b, preview| {
                    b.child(mono_box(
                        SharedString::from(format!("preview-{index}-{q}-{o}")),
                        preview,
                        240.,
                    ))
                })
        }))
        .when_some(form.fields.get(q).cloned(), |b, field| b.child(field))
}

/// An ExitPlanMode: the plan, to approve in one of two modes or to send back with what to change.
fn render_plan(
    index: usize,
    request: &PermissionRequestInfo,
    plan: &str,
    form: &PermissionForm,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let idle = !detail.answering.iter().any(|(p, _)| *p == request.id);
    let ready = idle && !form.fields.iter().any(|f| f.read(cx).is_composing());
    let approve = |id: &'static str, label: &'static str, mode: PlanMode, primary: bool| {
        let permission = request.id.clone();
        let make = if primary { button } else { quiet_button };
        make((id, index), label, ready).when(ready, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.approve_plan(&permission, mode, cx)))
        })
    };
    let back = request.id.clone();
    permission_card(card_title("計画の確認"))
        .child(mono_box(("plan", index), plan.to_owned(), 320.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(approve("plan-auto", "自動で進める", PlanMode::Auto, true))
                .child(approve("plan-default", "編集ごとに確認", PlanMode::Default, false)),
        )
        .child(
            div()
                .flex()
                .items_end()
                .gap_2()
                .children(form.fields.first().cloned().map(|f| div().flex_1().min_w_0().child(f)))
                .child(quiet_button(("plan-back", index), "差し戻す", ready).when(ready, |b| {
                    b.on_click(cx.listener(move |this, _, _, cx| this.send_back_plan(&back, cx)))
                })),
        )
}
