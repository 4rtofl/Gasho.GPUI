// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The note under the header of a worker's session whose work went on with another model as a usage limit was near or
//! reached (the trial feature orchestration, 4rtofl/Gasho.Epic#1737, Gasho Canary's alone): from which to which, and why.

use gasho_gpui::i18n;
use gasho_gpui::reply_turns::model_label;
use gasho_gpui::state::{MachineInfo, SessionInfo, agent_name};
use gasho_gpui::trial::orchestration::handoff::LimitText as _;
use gasho_gpui::trial::orchestration::settings::{self as kept, ModelRef};
use gpui::{AnyElement, Div, Pixels, SharedString, div, prelude::*, px};

use super::composer::handoff::account_of;
use super::icons::icon;
use super::scrollbar::ScrollbarsExt;
use super::theme::*;
use super::touch::ScrollsDown;

/// The most of the note that shows, past which it scrolls: five of its lines and half of the next, which tells that
/// there are more.
const MOST: f32 = 5. * (16. + 4.) + 8.;
/// In a low window, this much of its height at most.
const OF_WINDOW: f32 = 0.15;

/// What the note says, the earliest first: which model took the place of which, and why.
pub(super) fn said(machine: &MachineInfo, session: &SessionInfo) -> Vec<(String, String)> {
    let known = kept::known(std::slice::from_ref(machine));
    let agent = session.agent();
    // An agent besides Claude Code tells the id of its model, which its list has the name of.
    let now = match model_label(session.model.as_deref()) {
        Some(model) => kept::name(
            &known,
            &ModelRef {
                agent: agent.to_owned(),
                account: None,
                model,
            },
        ),
        None => agent_name(agent).to_owned(),
    };
    let from = session.rerouted.iter().map(|r| kept::name(&known, &r.from));
    let to = from.clone().skip(1).chain([now]);
    (session.rerouted.iter().zip(from.zip(to)))
        .map(|(rerouted, (from, to))| {
            let limit = &rerouted.limit;
            (
                i18n::text_with("orchestration-rerouted", [("from", from.into()), ("to", to.into())]),
                limit.reason(account_of(machine, limit).as_deref()),
            )
        })
        .collect()
}

/// The note, in a window `tall`, `narrow` with each reason under what it is of; none while the work stayed with its model.
pub(super) fn render(machine: &MachineInfo, session: &SessionInfo, narrow: bool, tall: Pixels) -> Option<AnyElement> {
    if session.rerouted.is_empty() {
        return None;
    }
    let lines = said(machine, session).into_iter().enumerate();
    let changed = |i: usize, text: String| {
        div()
            .debug_selector(move || format!("rerouted-{i}"))
            .text_color(FOREGROUND())
            .child(text)
    };
    let column = || div().min_w_0().flex().flex_col().gap_1();
    let body: Div = if narrow {
        column().children(
            lines.map(|(i, (what, why))| div().flex().flex_col().child(changed(i, what)).child(div().child(why))),
        )
    } else {
        let (what, why): (Vec<Div>, Vec<Div>) = lines
            .map(|(i, (what, why))| (changed(i, what).whitespace_nowrap(), div().truncate().child(why)))
            .unzip();
        div()
            .min_w_0()
            .flex()
            .gap_4()
            .child(column().flex_none().children(what))
            .child(column().flex_1().children(why))
    };
    Some(
        div()
            .debug_selector(|| "rerouted".into())
            .flex_none()
            .flex()
            .gap_2()
            .px_6()
            .py_2()
            .border_b_1()
            .border_color(border())
            .tw_text_xs()
            .text_color(MUTED_FG())
            // In the middle of the first line, which is 16px high.
            .child(div().pt(px(1.)).child(icon("arrow-left-right", 14., MUTED_FG())))
            .child(
                div()
                    .id(SharedString::from(format!("rerouted-{}", session.session_id)))
                    .flex_1()
                    .min_w_0()
                    .max_h(px(MOST).min(tall * OF_WINDOW))
                    .scroll_down()
                    .flex()
                    .flex_col()
                    .child(body.flex_none())
                    .scrollbars(),
            )
            .into_any_element(),
    )
}
