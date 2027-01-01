// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bubble over the message box, the one place that says what became of the last input and what to do of it
//! (4rtofl/Gasho.Epic#1749): one thing at a time, the most pressing first, with a button that closes it. It looks and
//! moves as the other bubbles ([`super::super::bubble`]), but has its room over the box, in the flow of the screen.
//! What it tells apart is the color of its mark alone. The message box of a plugin's view has the same ([`over_box`]).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gasho_gpui::i18n;
#[cfg(all(test, feature = "canary", target_os = "linux"))]
pub(in crate::ui) use gasho_gpui::session_ui_state::UNSENT;
use gasho_gpui::session_ui_state::{self, Outcome};
pub(in crate::ui) use gasho_gpui::session_ui_state::{Source, State};
use gasho_gpui::state::{MachineInfo, SessionInfo};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, Rgba, SharedString, Stateful, Window, div, prelude::*, px, rgba,
};

use super::super::anim::{HoverColorsExt as _, Hovered};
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

/// The mark of what the bubble tells of, the mark's selector and its color.
fn mark_of(source: Source) -> (&'static str, &'static str, Rgba) {
    match source {
        Source::Failed => ("circle-alert", "bubble-failed", RED_400.on_dark()),
        Source::Unsent => ("circle-alert", "bubble-unsent", AMBER_400.on_dark()),
        Source::State(State::Unanswerable) => ("circle-alert", "bubble-state", AMBER_400.on_dark()),
        Source::Notice => ("info", "bubble-notice", MUTED_ON_DARK()),
        Source::State(_) => ("info", "bubble-state", MUTED_ON_DARK()),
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

impl From<session_ui_state::Said<'_>> for Said {
    fn from(said: session_ui_state::Said<'_>) -> Self {
        Self {
            source: said.source,
            text: said.text.into_owned().into(),
            put_back: said.put_back.map(|(label, enabled)| (label.into(), enabled)),
        }
    }
}

/// What the buttons of the bubble do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Press {
    /// Puts the input back in the box.
    PutBack,
    /// Closes the bubble, which tells of this.
    Close(Source),
}

/// What there is to say over the box of `session` ([`session_ui_state::said`]), whose screen is `detail`.
pub(in crate::ui) fn said(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    unsent: Option<UnsentView>,
    paged: bool,
) -> Option<Said> {
    let outcome = Outcome {
        attach_error: detail.attach_error.as_deref(),
        error: detail.error.as_deref(),
        unsent,
        sent_unknown: detail.sent_unknown,
        notice: detail.notice.as_deref(),
        closed_state: detail.closed_state,
    };
    session_ui_state::said(machine, session, &outcome, paged).map(Said::from)
}

/// The bubble that says `said`, over the left of the message box; with nothing to say, what it said last as it goes.
pub(super) fn render(said: Option<Said>, detail: &Detail, cx: &Context<Root>) -> Moving {
    let transcript = detail.transcript();
    let key = format!("composer-bubble-{}-{}", transcript.machine, transcript.session_id).into();
    over_box(key, said, &detail.last_said, |press, button, enabled| match press {
        Press::PutBack => (detail.over.stop("bubble-put-back", cx))
            .button(
                button,
                enabled.then(|| act(cx, |this, window, cx| this.put_back_unsent(window, cx))),
            )
            .button_outline()
            .into_any_element(),
        Press::Close(source) => (detail.over.stop("bubble-close", cx))
            .button(
                button,
                enabled.then(|| act(cx, move |this, _, cx| this.close_said(source, cx))),
            )
            .button_outline()
            .into_any_element(),
    })
}

/// The bubble kept by `key` that says `said`, in the room it has over a message box; with nothing to say, `last`, what it
/// said last, as it goes. `button` makes each of its buttons, drawn already, do what it says, if it does now.
pub(in crate::ui) fn over_box(
    key: SharedString,
    said: Option<Said>,
    last: &RefCell<Option<Said>>,
    button: impl FnMut(Press, Hovered<Stateful<Div>>, bool) -> AnyElement,
) -> Moving {
    let shown = said.is_some();
    if shown {
        last.replace(said);
    }
    let said = last.borrow().clone();
    Moving {
        key,
        shown,
        bubble: said.map(|said| face(said, shown, button)),
    }
}

/// The bubble, there while `shown`, in the room it has over the message box, which goes once it has.
#[derive(IntoElement)]
pub(in crate::ui) struct Moving {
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
fn face(said: Said, shown: bool, mut button: impl FnMut(Press, Hovered<Stateful<Div>>, bool) -> AnyElement) -> Div {
    let Said { source, text, put_back } = said;
    let mut pressed = |press, drawn: Hovered<Stateful<Div>>, enabled| {
        if shown {
            button(press, drawn, enabled)
        } else {
            drawn.into_any_element()
        }
    };
    let (mark, selector, color) = mark_of(source);
    let put_back = put_back.map(|(label, enabled)| {
        let drawn = div()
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
            .text_color(FOREGROUND_ON_DARK())
            .child(label)
            .hover_now(move |b| if enabled { b.bg(rgba(0xffffff14)) } else { b })
            .when(enabled, |b| b.cursor_pointer())
            .when(!enabled, |b| b.opacity(0.5));
        pressed(Press::PutBack, drawn, enabled)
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
        .child(icon("x", 14., MUTED_ON_DARK()))
        .hover_now(|b| b.bg(rgba(0xffffff14)));
    let close = pressed(Press::Close(source), close, true);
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
