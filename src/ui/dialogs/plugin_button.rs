// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Asking the person before a button of a plugin's view does what it does (the trial feature wasm-plugins, Gasho
//! Canary's alone): a button of the view's tree with `confirm` (WIT's "Asks the person with this text before the
//! action."), as this app's other dialogs that confirm. Its event goes to the view's part only when the person says
//! yes, and only while that view is still open.

use gpui::{Context, FontWeight, div, prelude::*};
use serde_json::Value;

use super::super::theme::*;
use super::{Control, DialogFocus, Root, danger, pressable_button, primary, secondary};

pub struct PluginButtonAsk {
    /// The view the button is of (its `instance`).
    pub instance: String,
    /// The plugin's name, under the question.
    pub plugin: String,
    /// The button's `confirm`: what is asked.
    pub text: String,
    /// The button's label, on the button that says yes.
    pub label: String,
    /// The button is `danger`: so is the one that says yes.
    pub danger: bool,
    /// The button's `ui-event`, sent when the person says yes.
    pub event: Value,
}

pub(super) fn render(d: &PluginButtonAsk, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let label = if d.label.is_empty() {
        "はい".to_owned()
    } else {
        d.label.clone()
    };
    let yes = if d.danger {
        danger("plugin-button-yes", label, true)
    } else {
        primary("plugin-button-yes", label, true)
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(d.text.clone()),
        )
        .child(
            div()
                .mt_2()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(format!("{} のボタンです。", d.plugin)),
        )
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("plugin-button-cancel", "キャンセル", true),
                    focus.get(&Control::Cancel),
                    true,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    yes,
                    focus.get(&Control::Confirm),
                    true,
                    cx,
                    |this, _, cx| this.plugin_button_yes(cx),
                )),
        )
}
