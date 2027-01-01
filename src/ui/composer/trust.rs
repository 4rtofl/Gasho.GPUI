// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards at the top of the message box of an orchestrator whose subtasks were given in folders the person has not
//! trusted in Claude Code (the trial feature orchestration, 4rtofl/Gasho.Epic#2185, Gasho Canary's alone): what
//! trusting each folder does, and whether to. Neither button is the card's main one, nor does a key answer it but on
//! its button: a folder is trusted by no press meant for something else.

use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult};
use gasho_gpui::trial::orchestration::trust::{State, TrustRequest};

use super::super::Screen;
use super::handoff::{SAID, button};
use super::*;

/// Whether [`render`] has a card.
pub(in crate::ui) fn shown(live: &Live, machine: &MachineInfo, session: &SessionInfo) -> bool {
    !live.trusts.cards(&machine.id, session).is_empty()
}

/// A card of each folder `session` asks about, the oldest first.
pub(in crate::ui) fn render(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> Vec<Div> {
    (live.trusts.cards(&machine.id, session).into_iter())
        .map(|(asked, state)| render_card(machine.connected, asked, state, detail, cx))
        .collect()
}

fn render_card(connected: bool, asked: &TrustRequest, state: State<'_>, detail: &Detail, cx: &Context<Root>) -> Div {
    let named = |part: &'static str| {
        let id = asked.id.clone();
        move || format!("trust-{part}-{id}")
    };
    let changed = state == State::Asking { changed: true };
    div()
        .debug_selector(named("card"))
        .flex_none()
        .flex()
        .flex_col()
        .child(
            div()
                .min_h(px(40.))
                .flex_none()
                .flex()
                .items_center()
                .gap_2()
                .py_1()
                .px(px(14.))
                .child(icon("triangle-alert", 14., rgb(AMBER_400)))
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(AMBER_300))
                        .child(i18n::text("orchestration-trust")),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap_2()
                .px(px(14.))
                .pb(px(10.))
                .text_size(px(12.))
                .child(
                    div()
                        .debug_selector(named("asks"))
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_100())
                        .child(i18n::text_with(
                            "orchestration-trust-asks",
                            [("name", asked.name.as_str().into())],
                        )),
                )
                // All of the path, on as many lines as it takes: its end alone could be that of another folder.
                .child(
                    div()
                        .debug_selector(named("folder"))
                        .px_2()
                        .py(px(6.))
                        .rounded(px(RADIUS_SM))
                        .bg(well(0x33))
                        .font_family(MONO)
                        .text_color(NEUTRAL_100())
                        .child(mono_text(asked.folder.clone())),
                )
                .when(changed, |b| {
                    b.child(
                        div()
                            .debug_selector(named("changed"))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(AMBER_300))
                            .child(i18n::text("orchestration-trust-changed")),
                    )
                })
                .when(!asked.warnings.is_empty(), |b| b.child(render_warnings(asked)))
                .child(
                    div()
                        .debug_selector(named("about"))
                        .text_color(NEUTRAL_300())
                        .child(i18n::text("orchestration-trust-about")),
                ),
        )
        .child(render_foot(connected, asked, state, detail, cx))
}

/// What Claude Code points out of the folder, all of it: the card scrolls, with its buttons under this.
fn render_warnings(asked: &TrustRequest) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .px_2()
        .py(px(6.))
        .rounded(px(RADIUS_SM))
        .border_1()
        .border_color(alpha(AMBER, 0x4d))
        .bg(soft(AMBER))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(AMBER_200))
                .child(i18n::text("clone-trust-warnings")),
        )
        .children(asked.warnings.iter().enumerate().map(|(i, warning)| {
            let id = asked.id.clone();
            div()
                .debug_selector(move || format!("trust-warning-{id}-{i}"))
                .text_color(rgb(AMBER_100))
                .child(warning.clone())
        }))
}

/// What comes of not trusting it while that can be chosen, or why the answer was not taken, and the buttons: the keys
/// come to 「信頼しない」 first.
fn render_foot(connected: bool, asked: &TrustRequest, state: State<'_>, detail: &Detail, cx: &Context<Root>) -> Div {
    let idle = connected && !matches!(state, State::Sending { .. });
    let id = &asked.id;
    let answer = |name: &str, label: &str, trust: bool| {
        let name = format!("trust-{name}-{id}");
        let stop = (detail.over).stop_in(name.clone(), &detail.permission_scroll, cx);
        let id = id.clone();
        let act = idle.then(|| act(cx, move |this, _, cx| this.answer_trust(&id, trust, cx)));
        button(&stop, name, i18n::text(label), Look::Secondary, act)
    };
    let refuse = match state {
        State::Sending { trust: false } => "common-sending",
        _ => "orchestration-trust-refuse",
    };
    let go = match state {
        State::Sending { trust: true } => "orchestration-trust-going",
        _ => "orchestration-trust-go",
    };
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_2()
        .gap_y_1()
        .border_t_1()
        .border_color(overlay(0x0f))
        .py(px(6.))
        .pr(px(6.))
        .pl(px(14.))
        .child(
            div()
                .flex_1()
                .min_w(px(SAID))
                .text_size(px(12.))
                .map(|said| match state {
                    State::Failed(why) => {
                        let id = id.clone();
                        said.debug_selector(move || format!("trust-error-{id}"))
                            .text_color(DESTRUCTIVE())
                            .child(why.to_owned())
                    }
                    State::Asking { .. } => {
                        let id = id.clone();
                        said.debug_selector(move || format!("trust-refusing-{id}"))
                            .text_color(NEUTRAL_400())
                            .child(i18n::text("orchestration-trust-refusing"))
                    }
                    State::Sending { .. } => said,
                }),
        )
        .child(
            div()
                .flex_none()
                .ml_auto()
                .flex()
                .gap_2()
                .child(answer("refuse", refuse, false))
                .child(answer("go", go, true)),
        )
}

impl Root {
    /// Answers the request `id` of the open session: to `trust` its folder and start its subtask, or neither.
    fn answer_trust(&mut self, id: &str, trust: bool, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((machine, session)) = live.open_session().filter(|(machine, _)| machine.connected) else {
            return;
        };
        let cards = live.trusts.cards(&machine.id, session);
        let Some(asked) = (cards.into_iter())
            .find(|(asked, state)| asked.id == id && !matches!(state, State::Sending { .. }))
            .map(|(asked, _)| asked.clone())
        else {
            return;
        };
        let (machine, session_id) = (machine.id.clone(), session.session_id.clone());
        let sent = live.send(&ClientToHub::SessionTrustFolder {
            request_id: request_id.clone(),
            machine: machine.clone(),
            session_id: session_id.clone(),
            trust_request: asked.id.clone(),
            trust,
        });
        let sent = sent.map(|()| request_id).map_err(|e| e.to_string());
        live.trusts.sent(&machine, &session_id, &asked, trust, sent);
        cx.notify();
    }

    /// gasho-daemon's answer to a `session.trustFolder`, if it is `request_id`'s: what there is to say of it that no
    /// card of the open session says is at the top of the screen, with the subtask's name.
    pub(in crate::ui) fn trust_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(told) = live.trusts.answered(request_id, result) else {
            return;
        };
        cx.notify();
        let in_card = (live.open_session())
            .is_some_and(|(machine, session)| live.trusts.tells(&machine.id, session, &told.asked));
        if let Some(says) = told.says.filter(|_| !in_card) {
            let notice = i18n::text_with(
                "orchestration-trust-notice",
                [("name", told.asked.name.into()), ("says", says.into())],
            );
            self.notice = Some(notice.into());
        }
    }
}
