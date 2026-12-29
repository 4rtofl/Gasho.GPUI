// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Clearing the cookies and the data a session's browser keeps, from 「その他」 of the IntegratedBrowser.

use gasho_gpui::i18n;
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px};

use super::super::theme::*;
use super::{Control, DialogFocus, Root, danger, error_text, pressable_button, secondary};

pub struct BrowserData {
    /// The session's name.
    session: String,
    /// The `requestId` not answered yet.
    pub(super) busy: Option<String>,
    error: Option<SharedString>,
}

impl BrowserData {
    pub fn new(session: String) -> Self {
        Self {
            session,
            busy: None,
            error: None,
        }
    }

    /// It was asked as `request`; none, it could not be.
    pub fn asked(&mut self, request: Option<String>) {
        self.error = request.is_none().then(|| "ブラウザーが開いていません。".into());
        self.busy = request;
    }

    /// The answer to `request`, if it is its: whether the dialog closes.
    pub fn answered(&mut self, request: &str, error: Option<String>) -> Option<bool> {
        self.busy.take_if(|busy| busy == request)?;
        self.error = error.map(Into::into);
        Some(self.error.is_none())
    }

    pub fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(i18n::text("common-result-lost").into());
        }
    }
}

pub(super) fn render(d: &BrowserData, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let free = d.busy.is_none();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("cookie と保存したデータを消しますか？"),
        )
        .child(div().mt_2().tw_text_sm().text_color(MUTED_FG()).child(format!(
            "「{}」のブラウザーで開いたサイトから、ログアウトします。",
            d.session
        )))
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(pressable_button(
                    secondary("browser-data-cancel", "キャンセル", free),
                    focus.get(&Control::Cancel),
                    free,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger("browser-data-clear", if free { "消す" } else { "消しています…" }, free),
                    focus.get(&Control::Confirm),
                    free,
                    cx,
                    |this, _, cx| this.clear_browser_data(cx),
                )),
        )
}
