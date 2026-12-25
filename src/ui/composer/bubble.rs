// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bubble over the message box, the one place that says what became of the last input and what to do of it
//! (4rtofl/Gasho.Epic#1749): one thing at a time, the most pressing first, with a button that closes it. It looks and
//! moves as the other bubbles ([`super::super::bubble`]), but has its room over the box, in the flow of the screen.
//! What it tells apart is the color of its mark alone.

use std::cell::Cell;
use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::state::{MachineInfo, SessionInfo, SessionStatus, result_lost};
use gpui::{App, Context, Div, FontWeight, Rgba, SharedString, Window, div, prelude::*, px, rgba};

use super::super::anim::HoverColorsExt as _;
use super::super::bubble::{Arrow, EDGE, GROUND, coming, pointer};
use super::super::detail::UnsentView;
use super::super::icons::icon;
use super::super::tab_stops::act;
use super::super::theme::*;
use super::super::{Detail, Root, tooltip};

/// How far in from the box's sides the bubble is (`margin: 0 12px`), and over the box.
const INSET: f32 = 12.;
const GAP: f32 = 10.;
/// How far from the bubble's left its arrow points.
const ARROW_AT: f32 = 26.;

/// What an input the connection was lost in is said to be, by its id.
const UNSENT: &str = "composer-unsent";

/// What the bubble tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Source {
    /// The last input, stop or file was not taken.
    Failed,
    /// Inputs that may not have been sent.
    Unsent,
    /// What the last input comes with, though it was taken.
    Notice,
    /// What the session's state is.
    State(State),
}

/// The states of a session told in the bubble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum State {
    /// What it waits for did not reach Gasho.
    Unanswerable,
    /// The working server is offline. Told here only until 4rtofl/Gasho.Epic#1751 tells it in the conversation.
    Offline,
    /// Inputs wait to be sent. As [`State::Offline`], only until 4rtofl/Gasho.Epic#1751.
    Waiting,
}

impl State {
    /// The state of `session` to tell of, if any. `paged`: the pages list the inputs that wait.
    pub(in crate::ui) fn of(machine: &MachineInfo, session: &SessionInfo, paged: bool) -> Option<Self> {
        // The box of a session Gasho did not start says why it takes nothing.
        if !session.managed {
            return None;
        }
        if !machine.connected {
            return Some(Self::Offline);
        }
        // Coming back, or why it could not, is said above the box.
        if session.hibernation.as_deref().is_some_and(|h| !h.is_empty()) {
            return None;
        }
        if session.pending_inputs > 0 && !(paged && session.queued_inputs.is_some()) {
            return Some(Self::Waiting);
        }
        (session.status == SessionStatus::Waiting && session.permission_requests.is_empty())
            .then_some(Self::Unanswerable)
    }

    fn text(self, session: &SessionInfo) -> SharedString {
        match self {
            Self::Unanswerable => i18n::text("composer-waiting-elsewhere").into(),
            Self::Offline => i18n::text("common-working-server-offline").into(),
            Self::Waiting => i18n::text_with(
                "composer-waiting-to-send",
                [("count", i18n::plain(session.pending_inputs))],
            )
            .into(),
        }
    }
}

impl Source {
    /// Its mark, the mark's selector and its color.
    fn mark(self) -> (&'static str, &'static str, Rgba) {
        match self {
            Self::Failed => ("circle-alert", "bubble-failed", rgb(RED_400)),
            Self::Unsent => ("circle-alert", "bubble-unsent", rgb(AMBER_400)),
            Self::State(State::Unanswerable) => ("circle-alert", "bubble-state", rgb(AMBER_400)),
            Self::Notice => ("info", "bubble-notice", MUTED_FG()),
            Self::State(_) => ("info", "bubble-state", MUTED_FG()),
        }
    }
}

/// What the bubble says.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::ui) struct Said {
    pub(in crate::ui) source: Source,
    pub(in crate::ui) text: SharedString,
    /// The button that puts the input back in the box: what it says, and whether it does now.
    pub(in crate::ui) put_back: Option<(SharedString, bool)>,
}

/// The first of what there is to say over the box of `session`: what was not sent, what may not have been (`unsent`),
/// what cannot be answered from Gasho, what the last input comes with, then the session's state.
pub(in crate::ui) fn said(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    unsent: Option<UnsentView>,
    paged: bool,
) -> Option<Said> {
    let plain = |source, text| Said {
        source,
        text,
        put_back: None,
    };
    // What else waited as the connection was lost was not refused: it hides no input that may not have been sent, which
    // can be put back.
    let sent_unknown = unsent.is_some() || detail.sent_unknown;
    let error = (detail.error.as_ref()).filter(|error| !(sent_unknown && error.as_str() == result_lost()));
    if let Some(error) = detail.attach_error.as_ref().or(error) {
        return Some(plain(Source::Failed, error.clone()));
    }
    if let Some(unsent) = unsent {
        let label = if unsent.count > 1 {
            i18n::text_with("composer-unsent-put-back-of", [("count", i18n::plain(unsent.count))]).into()
        } else {
            i18n::text("composer-unsent-put-back").into()
        };
        return Some(Said {
            put_back: Some((label, unsent.can_put_back)),
            ..plain(Source::Unsent, i18n::text(UNSENT).into())
        });
    }
    // A chat's is not kept to be put back.
    if detail.sent_unknown {
        return Some(plain(Source::Unsent, i18n::text(UNSENT).into()));
    }
    let state = State::of(machine, session, paged)
        .filter(|state| detail.closed_state != Some(*state))
        .map(|state| plain(Source::State(state), state.text(session)));
    let notice = (detail.notice.clone()).map(|notice| plain(Source::Notice, notice));
    if (state.as_ref()).is_some_and(|said| said.source == Source::State(State::Unanswerable)) {
        state
    } else {
        notice.or(state)
    }
}

/// The bubble that says `said`, over the left of the message box; with nothing to say, what it said last as it goes.
pub(super) fn render(said: Option<Said>, detail: &Detail, cx: &Context<Root>) -> impl IntoElement + use<> {
    let shown = said.is_some();
    if shown {
        detail.last_said.replace(said);
    }
    let transcript = &detail.transcript;
    Moving {
        key: format!("composer-bubble-{}-{}", transcript.machine, transcript.session_id).into(),
        shown,
        bubble: (detail.last_said.borrow().clone()).map(|said| face(said, shown, detail, cx)),
    }
}

/// The bubble, there while `shown`, in the room it has over the message box, which goes once it has.
#[derive(IntoElement)]
struct Moving {
    key: SharedString,
    shown: bool,
    bubble: Option<Div>,
}

impl RenderOnce for Moving {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = coming(window, cx, self.key, self.shown);
        div().flex_none().children(self.bubble.zip(look).map(|(bubble, look)| {
            (div().flex().px(px(INSET)).pb(px(GAP))).child(bubble.top(px(look.away)).opacity(look.opacity))
        }))
    }
}

/// The bubble itself (`padding: 5px 5px 5px 12px`). On its way out, not `shown`, it takes neither the pointer nor the
/// keys.
fn face(said: Said, shown: bool, detail: &Detail, cx: &Context<Root>) -> Div {
    let Said { source, text, put_back } = said;
    let (mark, selector, color) = source.mark();
    let put_back = put_back.map(|(label, enabled)| {
        let button = div()
            .id("bubble-put-back")
            .debug_selector(|| "bubble-put-back".into())
            .flex_none()
            .h(px(24.))
            .flex()
            .items_center()
            .px_2()
            .rounded(px(RADIUS_SM))
            .border_1()
            .border_color(rgba(0xffffff26))
            .whitespace_nowrap()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(FOREGROUND())
            .child(label)
            .hover_now(move |b| if enabled { b.bg(rgba(0xffffff14)) } else { b })
            .when(enabled, |b| b.cursor_pointer())
            .when(!enabled, |b| b.opacity(0.5));
        if !shown {
            return button.into_any_element();
        }
        detail
            .over
            .stop("bubble-put-back", cx)
            .button(
                button,
                enabled.then(|| act(cx, |this, window, cx| this.put_back_unsent(window, cx))),
            )
            .button_outline()
            .into_any_element()
    });
    let close = div()
        .id("bubble-close")
        .debug_selector(|| "bubble-close".into())
        .tooltip(tooltip::text(i18n::text("common-close")))
        .flex_none()
        .size(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_SM))
        .cursor_pointer()
        .child(icon("x", 14., MUTED_FG()))
        .hover_now(|b| b.bg(rgba(0xffffff14)));
    let close = if shown {
        (detail.over.stop("bubble-close", cx))
            .button(close, Some(act(cx, move |this, _, cx| this.close_said(source, cx))))
            .button_outline()
            .into_any_element()
    } else {
        close.into_any_element()
    };
    let arrow = Rc::new(Cell::new(Arrow {
        at: ARROW_AT,
        up: false,
    }));
    div()
        .when(shown, |b| b.debug_selector(|| "composer-bubble".into()))
        .relative()
        .min_w_0()
        .flex()
        .items_center()
        .gap_2()
        .py(px(5.))
        .pl(px(12.))
        .pr(px(5.))
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(rgba(EDGE))
        .bg(rgb(GROUND))
        .shadow(TwShadow::Xl.layers())
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(0xffffff))
        .child(
            div()
                .when(shown, |b| b.debug_selector(move || selector.into()))
                .flex_none()
                .size(px(14.))
                .child(icon(mark, 14., color)),
        )
        .child(div().debug_selector(|| "bubble-text".into()).min_w_0().child(text))
        .children(put_back)
        .child(close)
        .child(pointer(1., arrow))
}
