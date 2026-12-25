// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Asking the person before a button of a plugin's view does what it does (the trial feature wasm-plugins, Gasho
//! Canary's alone): a button of the view's tree with `confirm` (WIT's "Asks the person with this text before the
//! action."), as gasho-web's `ButtonPart` asks, so that the same button asks the same in both: the button's label
//! over the text, and 「やめる」 beside a button that says the label again. Its event goes to the view's part only when
//! the person says yes, and only while that view is still open.

use gpui::{Context, FocusHandle, FontWeight, div, prelude::*};
use serde_json::Value;

use super::super::theme::*;
use super::{Control, DialogFocus, Root, danger, pressable_button, primary, secondary};

#[derive(Clone)]
pub struct PluginButtonAsk {
    /// The view the button is of (its `instance`).
    pub instance: String,
    /// The button's `confirm`: what is asked, under the label.
    pub text: String,
    /// The button's label: the heading, and the button that says yes.
    pub label: String,
    /// The button is `danger`: so is the one that says yes.
    pub danger: bool,
    /// The button's `ui-event`, sent when the person says yes.
    pub event: Value,
    /// The plugin's detail it was asked in, which it is over and gives way to again.
    pub over: Option<OverDetail>,
}

/// The detail of a plugin, open under a question of the view of its settings.
#[derive(Clone)]
pub struct OverDetail {
    pub plugin: String,
    /// What has the focus back as the detail closes.
    pub opener: Option<FocusHandle>,
}

pub(super) fn render(d: &PluginButtonAsk, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let (heading, yes) = if d.label.is_empty() {
        ("確かめる".to_owned(), "続ける".to_owned())
    } else {
        (d.label.clone(), d.label.clone())
    };
    let yes = if d.danger {
        danger("plugin-button-yes", yes, true)
    } else {
        primary("plugin-button-yes", yes, true)
    };
    div()
        .flex()
        .flex_col()
        .child(div().tw_text_base().font_weight(FontWeight::SEMIBOLD).child(heading))
        // `whitespace-pre-wrap`: gpui draws each line of the text on a line of its own, and wraps them.
        .child(div().mt_2().tw_text_sm().text_color(MUTED_FG()).child(d.text.clone()))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("plugin-button-cancel", "やめる", true),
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
