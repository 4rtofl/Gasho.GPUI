// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Taking a repository off its working server (`repo.unregister`) from the menu of its category's heading, as
//! gasho-web's `UnregisterDialog` (`components/repo-menu.tsx`): what stays in the list (its worktrees with sessions)
//! and what leaves it (those without), as they were when it opened. Its folders and files stay.

use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult};
use gasho_gpui::worktree::UnregisterPlan;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::theme::*;
use super::{Control, Dialog, DialogFocus, Fact, Root, danger, error_text, facts, lost, pressable_button, secondary};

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
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("dialogs-repo-unregister-failed").into());
            self.error = Some(error.into());
        }
        Some(result.ok)
    }
}

pub(super) fn render(d: &RepoUnregister, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let UnregisterPlan {
        staying,
        sessions,
        leaving,
    } = d.plan;
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("dialogs-repo-unregister-title")),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .debug_selector(|| "confirm-says".into())
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text_with(
                    "dialogs-repo-unregister-does",
                    [
                        ("name", d.title.as_str().into()),
                        ("server", d.machine_name.as_str().into()),
                    ],
                ))
                .when(staying > 0, |b| {
                    let sessions = i18n::text_with("dialogs-sessions", [("count", i18n::plain(sessions))]);
                    b.child(i18n::text_with(
                        "dialogs-repo-unregister-staying",
                        [("count", i18n::plain(staying)), ("sessions", sessions.into())],
                    ))
                })
                .when(leaving > 0, |b| {
                    b.child(i18n::text_with(
                        "dialogs-repo-unregister-leaving",
                        [("count", i18n::plain(leaving))],
                    ))
                }),
        )
        .child(facts(&[
            Fact::path("common-folder", d.path.clone()),
            Fact::text("dialogs-working-server", d.machine_name.clone()),
        ]))
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("repo-unregister-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger(
                        "repo-unregister-run",
                        i18n::text(if busy {
                            "dialogs-repo-unregister-running"
                        } else {
                            "dialogs-repo-unregister-run"
                        }),
                        !busy,
                    ),
                    focus.get(&Control::Confirm),
                    !busy,
                    cx,
                    |this, _, cx| this.unregister_from_heading(cx),
                )),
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
