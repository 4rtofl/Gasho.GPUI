// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「Beta を Off にしますか？」, asked before gasho-hub is put on Stable, as gasho-web's `ConfirmStable`
//! (`components/release-channel-settings.tsx`): what turning Beta off changes; 「Off にする」 says 「切り替えています…」 and
//! the dialog stays until gasho-hub answers, saying in it why it did not.

use gasho_gpui::release_channel::{STABLE, STABLE_CONFIRM_LINES};
use gasho_gpui::state::{ClientToHub, CommandResult};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::theme::*;
use super::{Control, Dialog, DialogFocus, LOST, Root, error_text, pressable_button, primary, secondary};

#[derive(Default)]
pub struct StableConfirm {
    /// The `requestId` of the `server.channel.set` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl StableConfirm {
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
                    .unwrap_or("切り替えられませんでした。")
                    .to_owned()
                    .into(),
            );
        }
        Some(result.ok)
    }
}

pub(super) fn render(d: &StableConfirm, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Beta を Off にしますか？"),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .children(STABLE_CONFIRM_LINES.iter().map(|&line| div().child(line))),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("stable-confirm-cancel", "キャンセル", !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "stable-confirm-run",
                        if busy {
                            "切り替えています…"
                        } else {
                            "Off にする"
                        },
                        !busy,
                    ),
                    focus.get(&Control::Confirm),
                    !busy,
                    cx,
                    |this, _, cx| this.confirm_stable(cx),
                )),
        )
}

impl Root {
    /// 「Off にする」: puts gasho-hub on Stable, and waits for its answer with the dialog open.
    pub(in crate::ui) fn confirm_stable(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::StableConfirm(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        let sent = self.send_command(|request_id| ClientToHub::ServerChannelSet {
            request_id,
            channel: STABLE,
        });
        if let Some(Dialog::StableConfirm(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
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
