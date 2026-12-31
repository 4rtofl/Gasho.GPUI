// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Taking a repository off its working server (`repo.unregister`) from the menu of its category's heading, as
//! gasho-web's `UnregisterDialog` (`components/repo-menu.tsx`): what stays in the list (its worktrees with sessions)
//! and what leaves it (those without), as they were when it opened. Its folders and files stay.

use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult};
use gasho_gpui::worktree::UnregisterPlan;
use gpui::{Context, SharedString, div, prelude::*};

use super::super::theme::*;
use super::{Asked, Confirmed, Dialog, Fact, Root, facts, says};

pub struct RepoUnregister {
    pub machine: String,
    pub machine_name: String,
    /// The repository's folder.
    pub path: String,
    /// The title of its category.
    pub title: String,
    pub plan: UnregisterPlan,
    /// The `repo.unregister` not answered yet.
    pub busy: Option<Asked>,
}

impl RepoUnregister {
    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        let asked = Asked::take(&mut self.busy, request_id)?;
        if result.ok {
            asked.answer.done();
        } else {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("dialogs-repo-unregister-failed").into());
            asked.answer.failed(SharedString::from(error));
        }
        Some(result.ok)
    }
}

/// What the dialog says under its title.
pub(super) fn body(d: &RepoUnregister) -> impl IntoElement + use<> {
    let UnregisterPlan {
        staying,
        sessions,
        leaving,
    } = d.plan;
    div()
        .flex()
        .flex_col()
        .text_color(FOREGROUND())
        .child(
            says()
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
}

impl Root {
    pub(in crate::ui) fn unregister_from_heading(&mut self, cx: &mut Context<Self>) -> Confirmed {
        let Some(Dialog::RepoUnregister(d)) = self.live_mut().and_then(|live| live.dialog(cx)) else {
            return Confirmed::NotStarted;
        };
        if d.busy.is_some() {
            return Confirmed::NotStarted;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let sent = self.send_command(|request_id| ClientToHub::RepoUnregister {
            request_id,
            machine,
            path,
        });
        cx.notify();
        self.awaits(sent, cx)
    }
}
