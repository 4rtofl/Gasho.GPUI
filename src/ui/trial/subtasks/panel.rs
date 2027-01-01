// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conversation of a subtask in the panel beside its orchestrator's: read there, answered what it asks, and stopped.

use gasho_gpui::i18n;
use gasho_gpui::state::{MachineInfo, SessionInfo, agent_name, agent_speaker, display_name};
use gasho_gpui::trial::orchestration::subtasks::Row;
use gasho_gpui::usage::now_ms;
use gpui::{AnyElement, Context, Div, MouseButton, MouseDownEvent, SharedString, div, prelude::*, px, relative};

use super::super::super::anim::{HoverColorsExt as _, Slots, mix_oklab};
use super::super::super::clock::Clock;
use super::super::super::composer::{render_requests, screen_cards};
use super::super::super::detail::{TranscriptLook, offline_over_box, render_transcript_area};
use super::super::super::dock_panel::{Heading, panel_button};
use super::super::super::reply_card::{CardsOf, cards_of_post};
use super::super::super::tab_stops::act;
use super::super::super::theme::*;
use super::super::super::{Detail, Live, Root, tooltip};
use super::list::{delegated, stop_label, stop_lit};
use super::{Conversation, beside, heard};

/// What is said of the subtask `session`, unless it is one no more.
fn row_of(live: &Live, session: &SessionInfo) -> Option<Row> {
    (delegated(live).rows.into_iter()).find(|row| row.session_id == session.session_id)
}

/// The heading of the panel of the subtask `session`: its name over its agent, and the buttons that stop it and open it
/// over the whole window.
pub(in crate::ui) fn subtask_heading(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    cx: &Context<Root>,
) -> Heading {
    let button = |detail: &Detail, id: &'static str, enabled: bool| {
        let button = panel_button(id, enabled)
            .debug_selector(move || id.into())
            .text_color(FOREGROUND());
        (detail.over.stop(id, cx), button)
    };
    let stop = |detail: &Detail| {
        let row = row_of(live, session).filter(Row::at_work)?;
        let can_stop = machine.connected && !row.stopping;
        let (stop, button) = button(detail, "subtask-panel-stop", can_stop);
        let (ground, ink) = stop_lit();
        let button = button
            .tooltip(tooltip::text(i18n::text("conversation-subtask-stop-tip")))
            .child(stop_label(row.stopping))
            .hover_along(move |b, along| {
                let along = if can_stop { along } else { 0. };
                b.bg(mix_oklab(gpui::transparent_black(), ground, along))
                    .text_color(mix_oklab(FOREGROUND().into(), ink, along))
            });
        let session = session.session_id.clone();
        let press = can_stop.then(|| act(cx, move |root, _, cx| root.stop_subtask(&session, cx)));
        Some(stop.button(button, press).into_any_element())
    };
    let full = |detail: &Detail| {
        let (stop, button) = button(detail, "subtask-panel-full", true);
        let (machine, session) = (machine.id.clone(), session.session_id.clone());
        let press = act(cx, move |root, _, cx| root.open_subtask_in_full(&machine, &session, cx));
        stop.button(button.child(i18n::text("conversation-subtask-full")), Some(press))
            .into_any_element()
    };
    let actions = beside(&live.subtasks).map(|detail| stop(detail).into_iter().chain([full(detail)]).collect());
    Heading {
        title: display_name(session).into(),
        subtitle: Some(SharedString::from(agent_name(session.agent()).to_owned())),
        actions: actions.unwrap_or_default(),
        own: None,
    }
}

/// The panel of the subtask `session`; `alone`, the top bar has its heading.
pub(in crate::ui) fn subtask_panel(
    root: &Root,
    live: &Live,
    (machine, session): (&MachineInfo, &SessionInfo),
    alone: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let error = row_of(live, session).and_then(|row| row.error);
    let conversation = beside(&live.subtasks)
        .filter(|detail| detail.transcript().is_for(&machine.id, &session.session_id))
        .map(|detail| {
            Conversation::of(detail).marked(|| conversation(root, live, (machine, session), detail, layer, cx))
        });
    div()
        .debug_selector(|| "subtask-panel".into())
        .size_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .when(!alone, |b| {
            b.child(subtask_heading(live, machine, session, cx).beside(cx))
        })
        .children(error.map(|error| {
            div()
                .debug_selector(|| "subtask-panel-error".into())
                .flex_none()
                .px_4()
                .py_2()
                .tw_text_xs()
                .text_color(DESTRUCTIVE())
                .child(error)
        }))
        .children(conversation)
        .into_any_element()
}

/// The conversation of `session`, over what it asks.
fn conversation(
    root: &Root,
    live: &Live,
    (machine, session): (&MachineInfo, &SessionInfo),
    detail: &Detail,
    layer: &Slots,
    cx: &Context<Root>,
) -> Div {
    let cache = &detail.transcript_cache;
    cache.sweep(true);
    cache.hold();
    detail.text_picks.forget_drawn();
    detail.card_picks.forget_drawn();
    let tall = px(root.sidebar.window_height);
    let view = TranscriptLook {
        popover: None,
        chat_text_size: root.chat_text_size,
        pending: &[],
        working: None,
        pages: false,
        // The panel is as narrow as a phone.
        narrow: true,
        window_height: tall,
        layer: Some(layer),
        cards: Some(CardsOf {
            speaker: SharedString::from(agent_speaker(session.agent()).to_owned()),
            agent: SharedString::from(session.agent().to_owned()),
            ..cards_of_post(machine, session, detail)
        }),
        wide: false,
        under_panel: false,
        ends: Default::default(),
        covered: 0.,
        in_part: None,
        by_rows: false,
    };
    let clock = Clock::new(now_ms());
    let transcript = render_transcript_area(live, detail, &view, &clock, cx);
    live.subtasks.panel_tick.at(clock.changes.get(), cx);
    let asked = (!session.permission_requests.is_empty()).then(|| {
        div()
            .max_h(relative(0.6))
            .min_h_0()
            .flex()
            .flex_col()
            .border_t_1()
            .border_color(border())
            .px_2()
            .py_1()
            .child(render_requests(
                machine,
                session,
                detail,
                None,
                tall,
                screen_cards(live),
                cx,
            ))
    });
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .on_mouse_down(
                    MouseButton::Left,
                    heard(cx, |root, event: &MouseDownEvent, window, cx| {
                        root.press_text(event, window, cx);
                        cx.notify();
                    }),
                )
                .on_mouse_down_out(heard(cx, |root, event: &MouseDownEvent, window, cx| {
                    root.press_out_of_text(event, window, cx);
                    cx.notify();
                }))
                .child(transcript)
                .child(detail.text_picks.over_conversation()),
        )
        .children(offline_over_box(live, detail))
        .children(asked)
}
