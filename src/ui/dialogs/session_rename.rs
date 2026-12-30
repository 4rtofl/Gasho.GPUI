// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Renaming a session from its menu (`session.rename`), as gasho-web does (`NameDialog`, `components/session-menu.tsx`):
//! the dialog opens over the page open, which stays where it is, with the name written and selected.

use crate::ui::overlay_host::OverlayFields;
use crate::ui::theme::rgb;
use std::borrow::Cow;

use gasho_gpui::dashboard::session_label;
use gasho_gpui::i18n;
use gasho_gpui::state::{ANTIGRAVITY, CODEX, ClientToHub, CommandResult, QWEN};
use gasho_gpui::worktree::name_problem;
use gpui::{Context, SharedString, Window, div, prelude::*};

use super::super::info_tip::info_tip_at;
use super::super::theme::*;
use super::{
    Control, Dialog, DialogFocus, Root, Screen, error_text, field_label, lost, notice_box, pressable_button, primary,
    rename_label, secondary, session_actions_unavailable,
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
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("dialogs-session-not-renamed").into());
            self.error = Some(error.into());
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

/// Where else renaming a session of `agent` changes its name (gasho-web's `NameDialog`).
pub fn rename_says(agent: &str) -> Cow<'static, str> {
    i18n::text(match agent {
        CODEX => "dialogs-session-rename-codex",
        ANTIGRAVITY => "dialogs-session-rename-antigravity",
        QWEN => "dialogs-session-rename-qwen",
        _ => "dialogs-session-rename-claude",
    })
}

pub(super) fn render(
    d: &SessionRename,
    inputs: &OverlayFields,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    if let Some(notice) = &d.notice {
        return div()
            .flex()
            .flex_col()
            .child(super::tipped_title(i18n::text("common-rename"), None))
            .child(
                div()
                    .mt_2()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(i18n::text("dialogs-session-renamed")),
            )
            .child(
                notice_box(AMBER)
                    .debug_selector(|| "session-rename-notice".into())
                    .mt_3()
                    .text_color(rgb(AMBER_200))
                    .child(notice.clone()),
            )
            .child(div().mt_5().flex().justify_end().child(pressable_button(
                primary("session-rename-close", i18n::text("common-close"), true),
                focus.get(&Control::Cancel),
                true,
                cx,
                |this, _, cx| this.close_modal(cx),
            )));
    }
    let busy = d.busy.is_some();
    let field = inputs[SESSION_NAME].read(cx);
    let ready = d.ready(field.text()) && !field.is_composing();
    let title = i18n::text("common-rename");
    let tip = info_tip_at(
        "session-rename",
        &title,
        rename_says(&d.agent),
        focus.get(&Control::Tip),
        cx,
    )
    .max_width(super::DIALOG_TIP);
    div()
        .flex()
        .flex_col()
        .child(super::tipped_title(title, Some(tip)))
        .child(
            div()
                .mt_4()
                // `disabled:opacity-60`, while the name sent waits.
                .child(
                    field_label(i18n::text("common-name"))
                        .child(div().when(busy, |b| b.opacity(0.6)).child(inputs[SESSION_NAME].clone())),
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
                    secondary("session-rename-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary("session-rename-save", rename_label(busy), ready),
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
        if live.modal_busy(cx) {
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
        self.field(SESSION_NAME, cx)
            .clone()
            .update(cx, |input, cx| input.select_all(cx));
        self.open_dialog(Dialog::SessionRename(dialog), cx);
        self.dialog_opener = opener;
        window.focus(&self.focus(SESSION_NAME, cx), cx);
    }

    /// The dialog's 「変更する」, or Enter in its field.
    pub(in crate::ui) fn save_session_name(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[SESSION_NAME], cx) {
            return;
        }
        let typed = self.field(SESSION_NAME, cx).read(cx).text().to_owned();
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::SessionRename(d)) = &mut overlay.dialog else {
            return;
        };
        if !d.ready(&typed) {
            return;
        }
        if let Some(problem) = name_problem(&typed) {
            d.error = Some(problem.into());
            return;
        }
        let (machine, session_id) = (d.machine.clone(), d.session_id.clone());
        drop(overlay);
        let name = typed.trim().to_owned();
        let sent = self.send_command(|request_id| ClientToHub::SessionRename {
            request_id,
            machine,
            session_id,
            name,
        });
        if let Some(Dialog::SessionRename(d)) = &mut self.overlay.as_mut(cx).dialog {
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
        if let Some(Dialog::SessionRename(d)) = &mut self.overlay.as_mut(cx).dialog
            && d.busy.is_none()
        {
            d.error = None;
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    use super::super::super::{parts::window_for_test, tests::root_for_test};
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
    // What the answer warns of is in a box of its own in place of the form, as high as its lines.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_warning_of_the_answer_is_in_a_box_as_wide_as_the_dialog(app: &mut gpui::TestAppContext) {
        use gpui::px;

        let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
        let mut lay = |notice: String| {
            let dialog = SessionRename {
                notice: Some(notice.into()),
                ..dialog()
            };
            root.update(cx, |root, cx| root.open_dialog(Dialog::SessionRename(dialog), cx));
            cx.run_until_parked();
            let notice = cx.debug_bounds("session-rename-notice").expect("the box is drawn");
            let dialog = cx.debug_bounds("session-rename-dialog").expect("the dialog is drawn");
            let title = cx.debug_bounds("dialog-title").expect("its title is drawn");
            // `p-5` and the dialog's line.
            assert_eq!(notice.left() - dialog.left(), px(21.));
            assert_eq!(dialog.right() - notice.right(), px(21.));
            // Under the line that says it was renamed.
            assert_eq!(notice.top() - title.bottom(), px(8. + 20. + 12.));
            notice.size.height
        };
        assert_eq!(lay("作業が終わってから伝えます。".into()), px(16. + 20.));
        assert_eq!(lay("終わってから。\n".repeat(3).trim_end().into()), px(16. + 60.));
        assert!(
            lay("作業が終わってから伝えます。".repeat(5)) > px(16. + 20.),
            "it goes on in more lines"
        );
    }
}
