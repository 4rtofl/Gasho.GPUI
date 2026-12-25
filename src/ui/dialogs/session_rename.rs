// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Renaming a session from its menu (`session.rename`), as gasho-web does (`NameDialog`, `components/session-menu.tsx`):
//! the dialog opens over the page open, which stays where it is, with the name written and selected.

use crate::ui::theme::rgb;
use gasho_gpui::dashboard::session_label;
use gasho_gpui::state::{ANTIGRAVITY, CODEX, ClientToHub, CommandResult, QWEN};
use gasho_gpui::worktree::name_problem;
use gpui::{Context, Entity, SharedString, Window, div, prelude::*};

use super::super::info_tip::info_tip_at;
use super::super::input::TextInput;
use super::super::theme::*;
use super::{
    Control, Dialog, DialogFocus, LOST, Root, Screen, error_text, field_label, notice_box, pressable_button, primary,
    secondary, session_actions_unavailable,
};
use crate::ui::SESSION_NAME;

pub struct SessionRename {
    pub machine: String,
    pub session_id: String,
    /// The session's agent, which the dialog says where else the name changes for.
    pub agent: String,
    /// The name it has now.
    pub current: String,
    /// The `requestId` of the `session.rename` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
    /// Renamed, with a warning to tell: it shows in place of the form.
    pub notice: Option<SharedString>,
}

impl SessionRename {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(LOST.into());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            let error = result.error.as_deref().unwrap_or("名前を変えられませんでした。");
            self.error = Some(error.to_owned().into());
            return Some(false);
        }
        match &result.warning {
            Some(warning) => {
                self.notice = Some(warning.clone().into());
                Some(false)
            }
            None => Some(true),
        }
    }

    /// Whether the name written can be sent: not while it waits, nor the same name, nor none.
    pub(super) fn ready(&self, typed: &str) -> bool {
        self.busy.is_none() && !typed.trim().is_empty() && typed.trim() != self.current
    }
}

const TITLE: &str = "名前を変更";

/// Where else renaming a session of `agent` changes its name (gasho-web's `NameDialog`).
pub fn rename_says(agent: &str) -> &'static str {
    match agent {
        CODEX => "Gasho と Codex での名前を変えます。",
        ANTIGRAVITY => "Gasho での名前を変えます。Antigravity の会話の題名は、そのまま残ります。",
        QWEN => "Gasho での名前を変えます。Qwen Code の会話の題名は、そのまま残ります。",
        _ => {
            "Gasho と公式アプリでの名前を変えます。Claude Code には /rename で伝えます（作業中なら、作業が終わってから）。"
        }
    }
}

pub(super) fn render(
    d: &SessionRename,
    inputs: &[Entity<TextInput>],
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    if let Some(notice) = &d.notice {
        return div()
            .flex()
            .flex_col()
            .child(super::tipped_title(TITLE, None))
            .child(
                div()
                    .mt_2()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child("名前を変えました。"),
            )
            .child(
                notice_box(AMBER)
                    .mt_3()
                    .text_color(rgb(AMBER_200))
                    .child(notice.clone()),
            )
            .child(div().mt_5().flex().justify_end().child(pressable_button(
                primary("session-rename-close", "閉じる", true),
                focus.get(&Control::Cancel),
                true,
                cx,
                |this, _, cx| this.close_modal(cx),
            )));
    }
    let busy = d.busy.is_some();
    let field = inputs[SESSION_NAME].read(cx);
    let ready = d.ready(field.text()) && !field.is_composing();
    let tip = info_tip_at(
        "session-rename",
        TITLE,
        rename_says(&d.agent),
        focus.get(&Control::Tip),
        cx,
    )
    .max_width(super::DIALOG_TIP);
    div()
        .flex()
        .flex_col()
        .child(super::tipped_title(TITLE, Some(tip)))
        .child(
            div()
                .mt_4()
                // `disabled:opacity-60`, while the name sent waits.
                .child(
                    field_label("名前").child(div().when(busy, |b| b.opacity(0.6)).child(inputs[SESSION_NAME].clone())),
                ),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("session-rename-cancel", "キャンセル", !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "session-rename-save",
                        if busy {
                            "変更しています…"
                        } else {
                            "変更する"
                        },
                        ready,
                    ),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.save_session_name(cx),
                )),
        )
}

impl Root {
    /// The dialog that renames the session, from its menu: the page open stays.
    pub(in crate::ui) fn ask_rename(
        &mut self,
        machine: &str,
        session_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.modal_busy() {
            return;
        }
        let Some((m, session)) = live.machines.session(machine, session_id) else {
            return;
        };
        if let Some(reason) = session_actions_unavailable(m) {
            self.notice = Some(reason.into());
            cx.notify();
            return;
        }
        let dialog = SessionRename {
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
            agent: session.agent().to_owned(),
            current: session_label(session),
            busy: None,
            error: None,
            notice: None,
        };
        let current = dialog.current.clone();
        let opener = self.dialog_opener_now(window, cx);
        self.set_value(SESSION_NAME, &current, cx);
        self.inputs[SESSION_NAME].update(cx, |input, cx| input.select_all(cx));
        self.open_dialog(Dialog::SessionRename(dialog), cx);
        self.dialog_opener = opener;
        window.focus(&self.focus(SESSION_NAME, cx), cx);
    }

    /// The dialog's 「変更する」, or Enter in its field.
    pub(in crate::ui) fn save_session_name(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[SESSION_NAME], cx) {
            return;
        }
        let typed = self.inputs[SESSION_NAME].read(cx).text().to_owned();
        let Some(Dialog::SessionRename(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) else {
            return;
        };
        if !d.ready(&typed) {
            return;
        }
        if let Some(problem) = name_problem(&typed) {
            d.error = Some(problem.into());
            cx.notify();
            return;
        }
        let (machine, session_id) = (d.machine.clone(), d.session_id.clone());
        let name = typed.trim().to_owned();
        let sent = self.send_command(|request_id| ClientToHub::SessionRename {
            request_id,
            machine,
            session_id,
            name,
        });
        if let Some(Dialog::SessionRename(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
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

    /// The name is written again: what was refused for the last one no longer stands.
    pub(in crate::ui) fn session_name_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::SessionRename(d)) = self.live_mut().and_then(|l| l.dialog.as_mut())
            && d.busy.is_none()
            && d.error.take().is_some()
        {
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dialog() -> SessionRename {
        SessionRename {
            machine: "m1".into(),
            session_id: "s1".into(),
            agent: "claude".into(),
            current: "設計".into(),
            busy: None,
            error: None,
            notice: None,
        }
    }

    // gasho-web's `NameDialog`: 「変更する」 is pressed only for another name, and the answer closes it, unless it
    // warns (then the warning shows in place of the form) or fails (then the reason, under the field).
    #[test]
    fn a_session_is_renamed_to_another_name_and_the_answer_tells_how_it_went() {
        let mut d = dialog();
        assert!(!d.ready("設計"), "the same name");
        assert!(!d.ready("  "), "no name");
        assert!(d.ready("設計 2"));

        d.busy = Some("r1".into());
        assert!(!d.ready("設計 2"), "while it waits");
        assert_eq!(d.answered("other", &CommandResult::default()), None);
        let failed = CommandResult {
            error: Some("見つかりません".into()),
            ..Default::default()
        };
        assert_eq!(d.answered("r1", &failed), Some(false));
        assert_eq!(d.error.as_deref(), Some("見つかりません"));

        d.busy = Some("r2".into());
        let warned = CommandResult {
            ok: true,
            warning: Some("Claude Code には、作業が終わってから伝えます。".into()),
            ..Default::default()
        };
        assert_eq!(d.answered("r2", &warned), Some(false));
        assert!(d.notice.is_some());

        let mut d = dialog();
        d.busy = Some("r3".into());
        let ok = CommandResult {
            ok: true,
            ..Default::default()
        };
        assert_eq!(d.answered("r3", &ok), Some(true));
    }

    #[test]
    fn the_dialog_says_where_else_the_name_changes_for_each_agent() {
        assert!(rename_says("claude").contains("/rename"));
        assert_eq!(rename_says(CODEX), "Gasho と Codex での名前を変えます。");
        assert!(rename_says(ANTIGRAVITY).contains("Antigravity"));
        assert_eq!(
            rename_says(QWEN),
            "Gasho での名前を変えます。Qwen Code の会話の題名は、そのまま残ります。"
        );
    }
}
