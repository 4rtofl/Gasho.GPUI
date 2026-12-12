//! Taking a repository off its working server (`repo.unregister`) from the menu of its category's heading, as
//! gasho-web's `UnregisterDialog` (`components/repo-menu.tsx`): what stays in the list (its worktrees with sessions)
//! and what leaves it (those without), as they were when it opened. Its folders and files stay.

use gasho_gpui::state::{ClientToHub, CommandResult};
use gasho_gpui::worktree::UnregisterPlan;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgb};

use super::super::fonts::mono_text;
use super::super::theme::*;
use super::super::tooltip;
use super::{Dialog, LOST, Root, danger, error_text, secondary};

pub struct RepoUnregister {
    pub machine: String,
    pub machine_name: String,
    /// The repository's folder.
    pub path: String,
    /// The title of its category.
    pub title: String,
    pub plan: UnregisterPlan,
    /// The `requestId` of the `repo.unregister` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl RepoUnregister {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(LOST.into());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            self.error = Some(
                result
                    .error
                    .as_deref()
                    .unwrap_or("登録を外せませんでした。")
                    .to_owned()
                    .into(),
            );
        }
        Some(result.ok)
    }
}

pub(super) fn render(d: &RepoUnregister, cx: &Context<Root>) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let UnregisterPlan {
        staying,
        sessions,
        leaving,
    } = d.plan;
    let fact = |label: &'static str, value: String, mono: bool| {
        div()
            .id(label)
            .flex()
            .gap_3()
            .tw_text_xs()
            .child(div().flex_none().text_color(rgb(MUTED_FG)).child(label))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(mono, |b| b.font_family(MONO))
                    .child(mono_text(value.clone())),
            )
            .when(mono, |b| b.tooltip(tooltip::text(value)))
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("リポジトリの登録を外しますか？"),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(rgb(MUTED_FG))
                .child(format!(
                    "{} を、{} に登録したリポジトリから外します。フォルダーとファイルは消しません。",
                    d.title, d.machine_name
                ))
                .when(staying > 0, |b| {
                    b.child(format!(
                        "セッションのある worktree {staying} 件（セッション {sessions} 件）は、登録を外したあとも一覧に残ります。"
                    ))
                })
                .when(leaving > 0, |b| {
                    b.child(format!("セッションの無い worktree {leaving} 件は、一覧から消えます。"))
                }),
        )
        .child(
            div()
                .mt_3()
                .flex()
                .flex_col()
                .gap_1()
                .px_3()
                .py_2()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .child(fact("フォルダー", d.path.clone(), true))
                .child(fact("working server", d.machine_name.clone(), false)),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    secondary("repo-unregister-cancel", "キャンセル", !busy)
                        .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.close_modal(cx)))),
                )
                .child(
                    danger(
                        "repo-unregister-run",
                        if busy { "外しています…" } else { "登録を外す" },
                        !busy,
                    )
                    .when(!busy, |b| b.on_click(cx.listener(|this, _, _, cx| this.unregister_from_heading(cx)))),
                ),
        )
}

impl Root {
    pub(in crate::ui) fn unregister_from_heading(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::RepoUnregister(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let sent = self.send_command(|request_id| ClientToHub::RepoUnregister {
            request_id,
            machine,
            path,
        });
        if let Some(Dialog::RepoUnregister(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }
}
