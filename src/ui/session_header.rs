// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The header over a session in Gasho Canary (4rtofl/Gasho.Epic#1996): one row, 44px high, of where the session is
//! ([`place`]), its state where that is told in words, when it was last used and its cost, and the buttons that open the
//! panels beside it ([`buttons`]), those of a group of plugins' panels behind one ([`group`]). Gasho has gasho-web's
//! (`session_tabs::render_header`).
//!
//! Each part is worked out from the session ([`Place::of`], [`buttons::buttons`]) apart from how it is drawn, so that a header
//! of another shape can have the same.
//!
//! As picked in the settings, it is an island over the conversation instead ([`island`]).
//!
//! Where the row is narrow, when the session was last used and its cost go first ([`USED_FROM`]), then the
//! repository's name ([`REPO_FROM`]); then the branch is cut, and the buttons are scrolled across.

mod buttons;
mod group;
pub(super) mod island;
mod place;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use gasho_gpui::i18n;
use gasho_gpui::state::{MachineInfo, SessionInfo, SessionStatus};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui::worktree::shown_status;
use gpui::{AnyElement, Context, IntoElement, div, prelude::*, px};

use super::anim::Slots;
use super::badge::worded;
use super::detail::View;
use super::icons::icon;
use super::theme::*;
use super::{Detail, Live, Popover, Root, SidePanel, tooltip};

pub(super) use buttons::hidden_browser;
#[cfg(all(test, target_os = "linux"))]
pub(super) use buttons::{GroupButton, HeaderButton, buttons};
pub(super) use group::State;
pub(super) use island::Island;
use place::{Place, Shown};

const HEIGHT: f32 = 44.;
/// Where the lists of the header are drawn among what is deferred: over the instruction being read, at the top of the
/// conversation, which is deferred with the popovers (1) and after them. The dialogs, deferred later still, are over them.
const LIST_PRIORITY: usize = super::dialogs::MODAL_PRIORITY;
/// How wide the row is at least to have when the session was last used and its cost, and the repository's name.
const USED_FROM: f32 = 700.;
const REPO_FROM: f32 = 560.;

/// The header, `width` wide.
pub(super) fn render(
    live: &Live,
    detail: &Detail,
    view: &View<'_>,
    width: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let row = div()
        .debug_selector(|| "session-header".into())
        .flex_none()
        .w_full()
        .h(px(HEIGHT))
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(if view.narrow { 12. } else { 24. }))
        // The buttons end 8px from the edge, with the room for their rings.
        .pr(px(8. - buttons::RING))
        .border_b_1()
        .border_color(border())
        .text_size(px(13.))
        .line_height(px(20.))
        .text_color(MUTED_FG());
    let Some((machine, session)) = live.open_session() else {
        // The working server no longer has it: where it was is all there is to say.
        return row.child(div().min_w_0().truncate().child(detail.transcript.machine.clone()));
    };
    let shown = Shown {
        repo: width >= REPO_FROM,
        graph_open: matches!(view.panel, SidePanel::Graph { .. }),
        repos_open: view.popover == Some(Popover::Repos),
    };
    let state = (!view.narrow)
        .then(|| state(live, machine, session, view.layer))
        .flatten();
    row.child(place::crumbs(&Place::of(live, machine, session), session, shown, cx))
        .child(div().flex_1())
        .children(state.map(|state| div().debug_selector(|| "header-state".into()).flex_none().child(state)))
        .children(used(session).filter(|_| width >= USED_FROM))
        .child(buttons::row(live, machine, session, view, cx))
}

/// The state of the session, where it is told in words: an error stopped it, it comes back, or it is not known. The dot
/// of one at work or at rest is on its tab, right over the row, and the top bar of a narrow window has them all. None
/// where the page itself says it: while it waits for an answer, and while its working server is offline
/// (4rtofl/Gasho.Epic#1751).
fn state(live: &Live, machine: &MachineInfo, session: &SessionInfo, over: &Slots) -> Option<AnyElement> {
    let failed = live.machines.stopped_by_error(machine, session);
    (machine.connected && shown_status(session) != SessionStatus::Waiting)
        .then(|| worded("header-ping", session, failed, over))
        .flatten()
}

/// When the session was last used and its cost, each saying what it is under the pointer. None where neither is known.
fn used(session: &SessionInfo) -> Option<AnyElement> {
    let ago = session.last_activity_at.map(|at| relative_time(at, now_ms()));
    let cost = session.cost_usd.map(|cost| format!("{cost:.2}"));
    if ago.is_none() && cost.is_none() {
        return None;
    }
    let both = ago.is_some() && cost.is_some();
    let line = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(5.))
        .tw_text_xs()
        .tabular_nums()
        .child(icon("clock", 12., MUTED_FG()))
        .children(ago.map(|ago| {
            div()
                .id("header-last-active")
                .debug_selector(|| "header-last-active".into())
                .tooltip(tooltip::text(i18n::text_with(
                    "tabs-last-active",
                    [("ago", ago.clone().into())],
                )))
                .child(ago)
        }))
        .when(both, |b| b.child("·"))
        .children(cost.map(|cost| {
            div()
                .id("header-cost")
                .debug_selector(|| "header-cost".into())
                .tooltip(tooltip::text(i18n::text_with(
                    "tabs-cost",
                    [("cost", cost.clone().into())],
                )))
                .child(format!("${cost}"))
        }));
    Some(line.into_any_element())
}
