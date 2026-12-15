// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `Badge` in its soft look (`components/ui/badge.tsx`), and the `StatusBadge` of a session's state that
//! the home's cards and a session's header show (`components/status-badge.tsx`).

use crate::ui::theme::rgb;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use gasho_gpui::motion::Spring;
use gasho_gpui::state::{SessionInfo, SessionStatus};
use gasho_gpui::worktree::shown_status;
use gpui::{AnyElement, Div, ElementId, FontWeight, Rgba, SharedString, div, point, prelude::*, px};

use super::anim::{Slots, Timing, Way, presence_list};
use super::theme::{
    AMBER, AMBER_400, EMERALD, EMERALD_400, NEUTRAL_300, NEUTRAL_400, NEUTRAL_800, Ping, TwText, alpha, state_dot,
};

/// The tone of a badge (gasho-web's `BadgeTone`), of those Gasho's badges are drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Neutral,
    Success,
    Warning,
}

impl Tone {
    /// Its ground, its words' color and its dot's color, in the soft look (`dark:` of `styles.soft`, and `dots`).
    fn colors(self) -> (Rgba, Rgba, Rgba) {
        match self {
            Self::Neutral => (NEUTRAL_800(), NEUTRAL_300(), NEUTRAL_400()),
            Self::Success => (alpha(EMERALD, 0x1a), rgb(EMERALD_400), rgb(EMERALD)),
            Self::Warning => (alpha(AMBER, 0x1a), rgb(AMBER_400), rgb(AMBER)),
        }
    }
}

/// How high a badge's words are (`text-xs`'s line): they roll by a part of it.
const WORDS_HIGH: f32 = 16.;

/// gasho-web's `Badge` in its soft look, of `tone`: `words` in a pill 24 high, after a dot 6 across where `dot` is
/// given, which pings while [`Ping::Pinging`] (`pulse`) `over` the layer of the cached view it is in, as
/// [`state_dot`] lays it; `id` names its ping. Its words roll to new ones as they change.
pub(super) fn badge(
    id: impl Into<ElementId>,
    tone: Tone,
    dot: Option<Ping>,
    words: SharedString,
    over: Option<&Slots>,
) -> Div {
    let id = id.into();
    let (ground, color, dot_color) = tone.colors();
    div()
        .flex_none()
        .h(px(24.))
        .flex()
        .items_center()
        .gap(px(6.))
        .whitespace_nowrap()
        .rounded_full()
        .border_1()
        .border_color(gpui::transparent_black())
        .px(px(10.))
        .bg(ground)
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(color))
        .when_some(dot, |b, ping| b.child(state_dot(id.clone(), dot_color, 6., ping, over)))
        .child(rolling(ElementId::NamedChild(Arc::new(id), "words".into()), words))
}

/// A badge's words, rolling as they change (gasho-web's `roll`): the new ones come up from 70% of their height below
/// and fade in, as the old ones go on up as far and fade out, both by [`Spring::BADGE`]. What goes is out of the
/// layout (`popLayout`), and the frame cuts both (`overflow-hidden py-px`).
fn rolling(id: ElementId, words: SharedString) -> impl IntoElement {
    let roll = Timing::Spring(Spring::BADGE);
    let ways = [
        Way {
            from: 70.,
            to: 0.,
            gone: -70.,
            enter: roll,
            exit: roll,
        },
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter: roll,
            exit: roll,
        },
    ];
    let mut key = DefaultHasher::new();
    words.hash(&mut key);
    let shown = vec![(key.finish() as usize, words)];
    let frame = div().relative().flex().overflow_hidden().py(px(1.));
    presence_list(id, frame, shown, ways, |words, [rise, opacity]| {
        let named = words.clone();
        div()
            .debug_selector(move || format!("badge-words-{named}"))
            .relative()
            .top(px(rise / 100. * WORDS_HIGH))
            .opacity(opacity)
            .tabular_nums()
            .child(words.clone())
            .into_any_element()
    })
    .still_at_first()
    .popping(point(px(0.), px(1.)))
}

/// A session's state as gasho-web's `StatusBadge` shows it: working and idle by a dot 10 across alone, in a place as
/// high as a badge, which pings while the session works; waiting for an answer, a state not known and a session coming
/// back by their words in a badge, whose dot pings while the session waits or comes back. Its dots ping `over` the
/// layer of the cached view it is in; `id` names them.
pub(super) fn status_badge(id: impl Into<ElementId>, s: &SessionInfo, over: &Slots) -> AnyElement {
    let id = id.into();
    let words = |tone, ping, words: &'static str| {
        badge(id.clone(), tone, Some(ping), words.into(), Some(over)).into_any_element()
    };
    if s.hibernation.as_deref() == Some("resuming") {
        return words(Tone::Neutral, Ping::Pinging, "再開中");
    }
    match shown_status(s) {
        SessionStatus::Waiting => words(Tone::Warning, Ping::Pinging, "確認待ち"),
        SessionStatus::Unknown => words(Tone::Neutral, Ping::Still, "不明"),
        status => {
            let busy = status == SessionStatus::Busy;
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
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Render, TestAppContext, Window};

    use super::*;

    #[test]
    fn a_badge_is_of_gasho_web_s_soft_colors() {
        // bg-neutral-800 text-neutral-300 and a neutral-400 dot; amber-500 at 10%, amber-400 and an amber-500 dot.
        assert_eq!(Tone::Neutral.colors(), (rgb(0x262626), rgb(0xd4d4d4), rgb(0xa1a1a1)));
        assert_eq!(Tone::Warning.colors(), (alpha(AMBER, 0x1a), rgb(AMBER_400), rgb(AMBER)));
    }

    /// A badge of `words`, in a window.
    struct Badged(SharedString);

    impl Render for Badged {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let badge = badge("badge", Tone::Neutral, Some(Ping::Still), self.0.clone(), None);
            div().p_10().child(badge.debug_selector(|| "badge".into()))
        }
    }

    #[test]
    fn a_badge_s_words_follow_its_dot_and_roll_up_as_they_change() {
        let mut app = TestAppContext::single();
        let (view, cx) = app.add_window_view(|_, _| Badged("不明".into()));
        let badge = cx.debug_bounds("badge").expect("the badge is drawn");
        let words = cx.debug_bounds("badge-words-不明").expect("its words are drawn");
        assert_eq!(badge.size.height, px(24.));
        // Its border of 1, its padding of 10, its dot of 6 and a gap of 6; in the middle of its height.
        assert_eq!(words.left() - badge.left(), px(23.));
        assert_eq!(words.center().y, badge.center().y);

        view.update(cx, |view, cx| {
            view.0 = "確認待ち".into();
            cx.notify();
        });
        cx.run_until_parked();
        let coming = cx
            .debug_bounds("badge-words-確認待ち")
            .expect("the new words are drawn");
        let going = cx
            .debug_bounds("badge-words-不明")
            .expect("the old words are drawn as they go");
        assert_eq!(going.origin, words.origin, "the old words set off from where they were");
        assert_eq!(coming.left(), going.left());
        // The new words set off 70% of their line below; a few ms of the spring may have gone by.
        let below = f32::from(coming.top() - going.top());
        assert!((below - 0.7 * WORDS_HIGH).abs() < 1., "{below}");
    }
}
