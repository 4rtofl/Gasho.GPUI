// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `Badge` in its soft look (`components/ui/badge.tsx`), and the `StatusBadge` of a session's state that
//! the home's cards and a session's header show (`components/status-badge.tsx`).

use crate::ui::theme::rgb;

use gasho_gpui::i18n;
use gasho_gpui::state::{SessionInfo, SessionStatus};
use gasho_gpui::worktree::shown_status;
use gpui::{AnyElement, ElementId, Rgba, SharedString, div, prelude::*, px};

use super::anim::Slots;
use super::icons::icon;
use super::theme::{
    AMBER, AMBER_400, EMERALD, EMERALD_400, NEUTRAL_300, NEUTRAL_400, NEUTRAL_800, Ping, RED_200, RED_400, RED_500,
    alpha, state_dot,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Neutral,
    Success,
    Warning,
    Danger,
}

impl Tone {
    /// Its ground, its words' color and its dot's color, in the soft look (`dark:` of `styles.soft`, and `dots`).
    fn colors(self) -> (Rgba, Rgba, Rgba) {
        match self {
            Self::Neutral => (NEUTRAL_800(), NEUTRAL_300(), NEUTRAL_400()),
            Self::Success => (alpha(EMERALD, 0x1a), rgb(EMERALD_400), rgb(EMERALD)),
            Self::Warning => (alpha(AMBER, 0x1a), rgb(AMBER_400), rgb(AMBER)),
            Self::Danger => (alpha(RED_500, 0x29), rgb(RED_200), rgb(RED_400)),
        }
    }
}

/// gasho-web's `Badge` in its soft look, of `tone`: `words` in a pill 24 high, after a dot 6 across where `dot` is
/// given, which pings while [`Ping::Pinging`] (`pulse`) `over` the layer of the cached view it is in, as
/// [`state_dot`] lays it; `id` names its ping. Its words roll to new ones as they change.
pub(super) fn badge(
    id: impl Into<ElementId>,
    tone: Tone,
    dot: Option<Ping>,
    words: SharedString,
    over: Option<&Slots>,
) -> egpui::Badge {
    let id = id.into();
    let (ground, color, dot_color) = tone.colors();
    let badge = egpui::Badge::new(id.clone()).text(words).colors(move |c| {
        c.background = Some(ground.into());
        c.text = rgb(color).into();
        c.dot = dot_color.into();
    });
    match dot {
        Some(ping) => badge.dot_element(state_dot(id, dot_color, 6., ping, over)),
        None => badge,
    }
}

/// A session's state as gasho-web's `StatusBadge` shows it: working and idle by a dot 10 across alone, in a place as
/// high as a badge, which pings while the session works; and the others by [`worded`]. Its dots ping `over` the layer of
/// the cached view it is in; `id` names them.
pub(super) fn status_badge(id: impl Into<ElementId>, s: &SessionInfo, failed: bool, over: &Slots) -> AnyElement {
    let id = id.into();
    worded(id.clone(), s, failed, over).unwrap_or_else(|| {
        let busy = shown_status(s) == SessionStatus::Busy;
        div()
            .h(px(24.))
            .flex()
            .items_center()
            .child(state_dot(
                id,
                if busy { AMBER } else { EMERALD },
                10.,
                Ping::if_working(busy),
                Some(over),
            ))
            .into_any_element()
    })
}

/// The states [`status_badge`] tells by their words in a badge, none for the others: waiting for an answer, a state not
/// known and a session coming back, whose dot pings while the session waits or comes back; and one an error stopped
/// (`failed`, [`Machines::stopped_by_error`](gasho_gpui::state::Machines::stopped_by_error)), with the mark of an error
/// for its dot.
pub(super) fn worded(id: impl Into<ElementId>, s: &SessionInfo, failed: bool, over: &Slots) -> Option<AnyElement> {
    let id = id.into();
    if failed {
        let mark = icon("circle-alert", 12., Tone::Danger.colors().2).debug_selector(|| "status-failed".into());
        return Some(
            badge(id, Tone::Danger, None, i18n::text("sidebar-state-failed").into(), None)
                .dot_element(mark)
                .into_any_element(),
        );
    }
    let (tone, ping, words) = if s.hibernation.as_deref() == Some("resuming") {
        (Tone::Neutral, Ping::Pinging, i18n::text("sidebar-state-resuming"))
    } else {
        match shown_status(s) {
            SessionStatus::Waiting => (Tone::Warning, Ping::Pinging, i18n::text("sidebar-state-waiting")),
            SessionStatus::Unknown => (Tone::Neutral, Ping::Still, i18n::text("common-unknown")),
            SessionStatus::Busy | SessionStatus::Idle => return None,
        }
    };
    Some(badge(id, tone, Some(ping), words.into(), Some(over)).into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_badge_is_of_gasho_web_s_soft_colors() {
        // bg-neutral-800 text-neutral-300 and a neutral-400 dot; amber-500 at 10%, amber-400 and an amber-500 dot.
        assert_eq!(Tone::Neutral.colors(), (rgb(0x262626), rgb(0xd4d4d4), rgb(0xa1a1a1)));
        assert_eq!(Tone::Warning.colors(), (alpha(AMBER, 0x1a), rgb(AMBER_400), rgb(AMBER)));
    }
}
