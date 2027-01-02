// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The card at the top of the message box of an orchestrator whose usage limit is near or reached (the trial feature
//! orchestration, 4rtofl/Gasho.Epic#1737, Gasho Canary's alone): what happened, and which model goes on. The model
//! picked goes on in a session of its own, which opens; the one asked stays as it is.

use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult, Transcript, display_name, result_lost};
use gasho_gpui::trial::orchestration::handoff::{Handoff, Limit, LimitText as _};
use gasho_gpui::trial::orchestration::settings::{self as kept, Known, ModelRef};
use gpui::Stateful;

use super::super::radios::Radios;
use super::super::session_tabs::mark_of;
use super::super::settings::orchestration::agent_label;
use super::super::{Live, Screen, ScrollFocus};
use super::*;

/// How much of the window the models may take: the rest of them scroll…
const MODELS: f32 = 0.2;
/// …with this left in a low one for what is over the conversation, some lines of it, the rest of the card and the box to
/// write in…
const REST: f32 = 600.;
/// …but no less than a model, with the space under it.
const ROW: f32 = 46.;
/// What is said at the left of the buttons goes over them where it would be narrower.
pub(super) const SAID: f32 = 240.;

/// What the card keeps of the handoff it is of.
#[derive(Default)]
pub(in crate::ui) struct Card {
    /// The handoff's id: what is kept of one is nothing to the next.
    id: String,
    /// The model picked; none until one is, which is the first then.
    picked: Option<ModelRef>,
    step: Step,
    scroll: ScrollHandle,
}

#[derive(Default)]
enum Step {
    #[default]
    Asking,
    Sending {
        request_id: String,
        /// A model goes on, rather than none.
        hands_over: bool,
        /// The name of the session it is of.
        name: String,
    },
    Failed(SharedString),
    Answered,
}

impl Card {
    fn step_of(&self, id: &str) -> &Step {
        if self.id == id { &self.step } else { &Step::Asking }
    }

    fn sending(&self, id: &str) -> bool {
        matches!(self.step_of(id), Step::Sending { .. })
    }

    /// Which of the candidates is picked.
    fn picked_of(&self, handoff: &Handoff) -> usize {
        let picked = self.picked.as_ref().filter(|_| self.id == handoff.id);
        (handoff.candidates.iter())
            .position(|of| Some(of) == picked)
            .unwrap_or(0)
    }

    /// The card, of the handoff `id` from now on.
    fn of(&mut self, id: &str) -> &mut Self {
        if self.id != id {
            *self = Self {
                id: id.to_owned(),
                ..Self::default()
            };
        }
        self
    }

    pub(in crate::ui) fn connection_lost(&mut self) {
        if matches!(self.step, Step::Sending { .. }) {
            self.step = Step::Failed(result_lost().into());
        }
    }

    /// The `requestId` of the answer it waits for.
    fn waiting(&self) -> Option<&str> {
        match &self.step {
            Step::Sending { request_id, .. } => Some(request_id),
            _ => None,
        }
    }

    /// The session of `transcript` is left: its card is kept while it waits for its answer.
    pub(in crate::ui) fn left(self, transcript: &Transcript) -> Option<Left> {
        self.waiting().is_some().then(|| Left {
            machine: transcript.machine.clone(),
            session_id: transcript.session_id.clone(),
            card: self,
        })
    }
}

/// The card of a session left while it waited for its answer, which is told with the session's name, or in the card
/// again once the session is open again.
pub(in crate::ui) struct Left {
    machine: String,
    session_id: String,
    card: Card,
}

impl Left {
    /// The `requestId` of the answer it waits for.
    pub(in crate::ui) fn waiting(&self) -> Option<&str> {
        self.card.waiting()
    }
}

impl Live {
    /// The session of `opened` opens again: its card goes on from where it was left.
    pub(in crate::ui) fn take_back_handoff(&mut self, opened: &mut Detail) {
        let of = opened.transcript();
        let at =
            (self.handoffs_left.iter()).position(|left| left.machine == of.machine && left.session_id == of.session_id);
        if let Some(at) = at {
            opened.handoff = self.handoffs_left.remove(at).card;
        }
    }
}

/// The handoff the session asks for, where the answer is taken: a gasho-hub that does not take it leaves the limits out
/// of what is built in, while it passes the handoff on. None once it was answered.
fn asked<'a>(machine: &MachineInfo, session: &'a SessionInfo, detail: &Detail) -> Option<&'a Handoff> {
    let taken = (machine.orchestration_defaults.as_ref()).is_some_and(|defaults| defaults.limits.is_some());
    (session.handoff.as_ref()).filter(|handoff| taken && !matches!(detail.handoff.step_of(&handoff.id), Step::Answered))
}

/// Whether [`render`] draws the card.
pub(in crate::ui) fn shown(machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> bool {
    asked(machine, session, detail).is_some()
}

/// The name of the account `limit` is of, where its agent has more than one on `machine`.
pub(in crate::ui) fn account_of<'a>(machine: &'a MachineInfo, limit: &Limit) -> Option<Cow<'a, str>> {
    let accounts = &machine.agent_accounts(&limit.agent)?.accounts;
    let account = (accounts.iter()).find(|account| Some(&account.id) == limit.account.as_ref())?;
    (accounts.len() > 1).then(|| super::super::accounts::account_name(account))
}

pub(in crate::ui) fn render(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    tall: Pixels,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let handoff = asked(machine, session, detail)?;
    let limit = &handoff.limit;
    let happened = limit.happened(account_of(machine, limit).as_deref()) + &limit.resets(now_ms()).unwrap_or_default();
    let can = !handoff.candidates.is_empty();
    let said = |size: f32| div().text_size(px(size));
    let body = div()
        .debug_selector(|| "handoff-card".into())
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
                .child(icon("workflow", 14., rgb(SKY_400)))
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_400())
                        .child(i18n::text("orchestration-handoff")),
                ),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap_1()
                .px(px(14.))
                .pb(px(10.))
                .child(
                    said(13.5)
                        .debug_selector(|| "handoff-happened".into())
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(NEUTRAL_100())
                        .child(happened),
                )
                .child(
                    said(12.)
                        .debug_selector(|| "handoff-about".into())
                        .text_color(NEUTRAL_400())
                        .child(i18n::text(if can {
                            "orchestration-handoff-about"
                        } else {
                            "orchestration-handoff-none"
                        })),
                ),
        )
        .when(can, |b| b.child(render_models(machine, handoff, detail, tall, cx)))
        .child(render_foot(machine, handoff, detail, cx));
    Some(body.into_any_element())
}

/// Who can go on, each in a row as a question's options are, the best first.
fn render_models(
    machine: &MachineInfo,
    handoff: &Handoff,
    detail: &Detail,
    tall: Pixels,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let card = &detail.handoff;
    let known: Vec<Known> = kept::known(std::slice::from_ref(machine));
    let picked = card.picked_of(handoff);
    let idle = !card.sending(&handoff.id);
    let stop = (detail.over).stop_in_each(
        format!("handoff-to-{}", handoff.id),
        [&card.scroll, &detail.permission_scroll],
        cx,
    );
    let focus = ScrollFocus {
        handle: stop.focus.clone(),
        layout: stop.scroll().clone(),
    };
    let (id, candidates) = (handoff.id.clone(), handoff.candidates.clone());
    let radios = Radios::new(
        // While it is sent another is not taken ([`Root::pick_handoff`]), but the keys stay on it.
        vec![true; handoff.candidates.len()],
        Some(picked),
        Some(&focus),
        &card.scroll,
        cx,
        move |this, at, cx| this.pick_handoff(&id, &candidates[at], cx),
    );
    let rows = handoff.candidates.iter().enumerate().map(|(i, of)| {
        let (on, key) = (i == picked, of.key());
        let picked_key = key.clone();
        let row = div()
            .id(SharedString::from(format!("handoff-to-{key}")))
            .debug_selector(move || format!("handoff-to-{key}"))
            .flex_none()
            .min_h(px(40.))
            .flex()
            .items_center()
            .gap_3()
            .px_2()
            .py_1()
            .rounded(px(RADIUS_XL))
            .when(on, |b| b.bg(selected_bg(overlay(CHOSEN))))
            .when(idle, |b| b.cursor_pointer())
            .child(choice_tile(on, true).map(|tile| {
                if on {
                    tile.debug_selector(move || format!("handoff-picked-{picked_key}"))
                        .child(icon("check", 16., rgb(SKY_300)))
                } else {
                    tile.child((i + 1).to_string())
                }
            }))
            .children(mark_of(&of.agent, 16.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if on { selected_fg(NEUTRAL_100()) } else { NEUTRAL_100() })
                            .child(kept::name(&known, of)),
                    )
                    .child(quiet(agent_label(of), on)),
            )
            .when(i == 0, |b| b.child(quiet(i18n::text("orchestration-handoff-best"), on)));
        (radios.option(i, row))
            .hover_now(move |b| if on { b } else { b.bg(row_hover_bg(overlay(0x0a))) })
            .focus_ring(radios.focus(i))
            .ring_color(overlay(0x4d))
    });
    div()
        .id("handoff-models")
        .max_h((tall * MODELS).min(tall - px(REST)).max(px(ROW)))
        .scroll_down()
        .track_scroll(&card.scroll)
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(6.))
        .pb(px(6.))
        .children(rows)
        .scrollbars()
        .handle(&card.scroll)
}

/// What is said of a model beside its name.
fn quiet(text: impl Into<SharedString>, on: bool) -> Div {
    div()
        .flex_none()
        .whitespace_nowrap()
        .text_size(px(12.))
        .text_color(if on {
            selected_subtle_fg(NEUTRAL_500())
        } else {
            NEUTRAL_500()
        })
        .child(text.into())
}

/// What comes of not handing over, or why it could not be, and the buttons.
fn render_foot(
    machine: &MachineInfo,
    handoff: &Handoff,
    detail: &Detail,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let card = &detail.handoff;
    let step = card.step_of(&handoff.id);
    let idle = machine.connected && !matches!(step, Step::Sending { .. });
    let picked = handoff.candidates.get(card.picked_of(handoff));
    let answer = |to: Option<&ModelRef>| {
        let (id, to) = (handoff.id.clone(), to.cloned());
        idle.then(|| act(cx, move |this, _, cx| this.answer_handoff(&id, to.clone(), cx)))
    };
    let stop = |id: &str| (detail.over).stop_in(format!("{id}-{}", handoff.id), &detail.permission_scroll, cx);
    let keep_label = match (step, picked) {
        (Step::Sending { hands_over: false, .. }, _) => "common-sending",
        (_, Some(_)) => "orchestration-handoff-keep",
        (_, None) => "common-close",
    };
    let go_label = match step {
        Step::Sending { hands_over: true, .. } => "orchestration-handoff-going",
        _ => "orchestration-handoff-go",
    };
    let staying = handoff.limit.staying(now_ms());
    let keep_look = if picked.is_some() { Look::Quiet } else { Look::Secondary };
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
        .child(div().flex_1().min_w(px(SAID)).text_size(px(12.)).map(|said| {
            match (step, picked) {
                (Step::Failed(why), _) => said
                    .debug_selector(|| "handoff-error".into())
                    .text_color(DESTRUCTIVE())
                    .child(why.clone()),
                (_, Some(_)) => said.text_color(NEUTRAL_500()).child(i18n::text_with(
                    "orchestration-not-switched",
                    [("stays", staying.into())],
                )),
                (_, None) => said.text_color(NEUTRAL_500()).child(staying),
            }
        }))
        .child(
            div()
                .flex_none()
                .ml_auto()
                .flex()
                .gap_2()
                .child(button(
                    &stop("handoff-keep"),
                    "handoff-keep",
                    i18n::text(keep_label),
                    keep_look,
                    answer(None),
                ))
                .children(picked.map(|to| {
                    button(
                        &stop("handoff-go"),
                        "handoff-go",
                        i18n::text(go_label),
                        Look::Primary,
                        answer(Some(to)),
                    )
                })),
        )
}

/// A button of the card, as high as a question's card has them. None while it cannot be pressed.
pub(super) fn button(
    stop: &Stop,
    id: impl Into<SharedString>,
    label: Cow<'static, str>,
    look: Look,
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> Ringed<Hovered<Stateful<Div>>> {
    let (ground, lit, ink) = match look {
        Look::Primary => (NEUTRAL_100(), rgb(0xffffff), CARD()),
        Look::Secondary => (overlay(0x14), overlay(0x24), NEUTRAL_100()),
        _ => (overlay(0x00), overlay(0x14), NEUTRAL_400()),
    };
    let enabled = act.is_some();
    let id = id.into();
    let selector = id.clone();
    let button = div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .flex_none()
        .whitespace_nowrap()
        .h(px(32.))
        .flex()
        .items_center()
        .px_3()
        .rounded(px(RADIUS_LG))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.opacity(0.4))
        .child(label)
        .hover_colors(HoverColors::default().bg(ground, if enabled { lit } else { ground }));
    stop.button(button, act).ring_color(overlay(0x66))
}

impl Root {
    /// Picks `of` to go on, of the handoff `id`.
    fn pick_handoff(&mut self, id: &str, of: &ModelRef, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && !detail.handoff.sending(id)
        {
            detail.handoff.of(id).picked = Some(of.clone());
            cx.notify();
        }
    }

    /// Answers the handoff `id`: `to` goes on, or, with none, the session stays as it is.
    fn answer_handoff(&mut self, id: &str, to: Option<ModelRef>, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), live.detail.as_ref()) else {
            return;
        };
        let asks = asked(machine, session, detail).is_some_and(|handoff| handoff.id == id);
        if !asks || !machine.connected || detail.handoff.sending(id) {
            return;
        }
        let (hands_over, name) = (to.is_some(), display_name(session));
        let sent = live.send(&ClientToHub::SessionHandoff {
            request_id: request_id.clone(),
            machine: machine.id.clone(),
            session_id: session.session_id.clone(),
            handoff: id.to_owned(),
            to,
        });
        if let Some(detail) = &mut live.detail {
            detail.handoff.of(id).step = match sent {
                Ok(()) => Step::Sending {
                    request_id,
                    hands_over,
                    name,
                },
                Err(e) => Step::Failed(e.to_string().into()),
            };
        }
        cx.notify();
    }

    /// gasho-daemon's answer to a `session.handoff`, if it is `request_id`'s: the session that goes on opens, where the
    /// one asked is still open. Where it was left, what is open stays, and what there is to tell is at the top of the
    /// screen.
    pub(in crate::ui) fn handoff_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let refused = (!result.ok).then(|| {
            let why = result.error.clone();
            why.unwrap_or_else(|| i18n::text("orchestration-handoff-failed").into())
        });
        if let Some(at) = (live.handoffs_left.iter()).position(|left| left.waiting() == Some(request_id)) {
            if let Step::Sending { name, .. } = live.handoffs_left.remove(at).card.step
                && let Some(says) = refused.or_else(|| result.warning.clone())
            {
                let notice = i18n::text_with(
                    "orchestration-handoff-notice",
                    [("session", name.into()), ("says", says.into())],
                );
                self.notice = Some(notice.into());
                cx.notify();
            }
            return;
        }
        let Some(detail) = (live.detail.as_mut()).filter(|detail| detail.handoff.waiting() == Some(request_id)) else {
            return;
        };
        let card = &mut detail.handoff;
        cx.notify();
        if let Some(why) = refused {
            card.step = Step::Failed(why.into());
            return;
        }
        card.step = Step::Answered;
        let machine = detail.transcript().machine.clone();
        if let Some(session_id) = &result.session_id {
            self.open_session(&machine, session_id, cx);
        }
        if let Some(warning) = &result.warning {
            self.notice = Some(warning.clone().into());
        }
    }
}
