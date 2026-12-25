// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 「i」 beside a title, which tells more of what it names in a [`bubble`] over it (4rtofl/Gasho.Epic#1754): for what
//! helps only where one hesitates. What one must know before a press is said on the screen itself.
//!
//! Pressed, the mark opens its bubble, and closes it again; one bubble shows at a time. A press outside it, Esc
//! ([`close`]) and what it is beside scrolled out of view close it too.

use gasho_gpui::i18n;
use gpui::{
    App, Context, Entity, FocusHandle, Global, Role, ScrollHandle, SharedString, WeakEntity, Window, div, prelude::*,
    px,
};

use super::anim::HoverColorsExt;
use super::bubble::bubble;
use super::icons::icon;
use super::tab_stops::{BUTTON_KEYS, Stops, pressable};
use super::theme::{NEUTRAL_500, RADIUS_SM, SURFACE_HOVER};
use super::{Root, ScrollFocus};

/// How far the arrow is from the bubble's left, where the window has the room.
const LEAD: f32 = 22.;

/// Whether a mark's bubble shows, kept while the mark is drawn.
#[derive(Default)]
struct Tip {
    open: bool,
}

/// The bubble that shows in the window, if one does.
#[derive(Default)]
struct Shown {
    tip: Option<WeakEntity<Tip>>,
    /// The press of the mouse being told has closed one.
    pressed_away: bool,
}

impl Global for Shown {}

/// Closes the bubble that shows: whether there was one (Esc closes it before what else it does).
pub(super) fn close(cx: &mut App) -> bool {
    let shown = cx.default_global::<Shown>().tip.take();
    let Some(tip) = shown.and_then(|tip| tip.upgrade()) else {
        return false;
    };
    tip.update(cx, |tip, cx| {
        let open = std::mem::take(&mut tip.open);
        cx.notify();
        open
    })
}

/// Whether the press of the mouse being told has closed a bubble: beside a dialog, it does not close that as well.
pub(super) fn pressed_away(cx: &App) -> bool {
    cx.try_global::<Shown>().is_some_and(|shown| shown.pressed_away)
}

/// Opens the bubble of `tip` in place of the one that shows, or closes it if it is that one.
fn toggle(tip: &Entity<Tip>, cx: &mut App) {
    let open = tip.read(cx).open;
    close(cx);
    if !open {
        cx.default_global::<Shown>().tip = Some(tip.downgrade());
        tip.update(cx, |tip, cx| {
            tip.open = true;
            cx.notify();
        });
    }
}

/// The 「i」 `id` beside `title`, that `says` more of it, which the keys come to by its stop among `stops`.
pub(super) fn info_tip(
    id: impl Into<SharedString>,
    title: &str,
    says: impl Into<SharedString>,
    stops: &Stops,
    cx: &App,
) -> InfoTip {
    let id = id.into();
    let stop = stops.stop(format!("info-tip-{id}"), cx);
    InfoTip::new(id, title, says.into(), stop.focus.clone(), stop.scroll().clone())
}

/// [`info_tip`] of a dialog or of the home, whose controls keep their focus themselves; none is given by a form that
/// cannot be reached.
pub(super) fn info_tip_at(
    id: impl Into<SharedString>,
    title: &str,
    says: impl Into<SharedString>,
    focus: Option<&ScrollFocus>,
    cx: &Context<Root>,
) -> InfoTip {
    let (focus, drawn) = match focus {
        Some(focus) => (focus.handle.clone(), focus.layout.clone()),
        None => (cx.focus_handle(), ScrollHandle::new()),
    };
    InfoTip::new(id.into(), title, says.into(), focus, drawn)
}

/// [`info_tip`].
#[derive(IntoElement)]
pub(super) struct InfoTip {
    id: SharedString,
    /// What it is read out as.
    label: SharedString,
    says: SharedString,
    focus: FocusHandle,
    /// What follows where it is drawn, to bring it into view as the keys come to it.
    drawn: ScrollHandle,
    max_width: Option<f32>,
}

impl InfoTip {
    fn new(id: SharedString, title: &str, says: SharedString, focus: FocusHandle, drawn: ScrollHandle) -> Self {
        Self {
            id,
            label: i18n::text_with("settings-about", [("title", title.into())]).into(),
            says,
            focus,
            drawn,
            max_width: None,
        }
    }

    /// Its bubble at most `width` wide.
    pub(super) fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }
}

impl RenderOnce for InfoTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            says,
            focus,
            drawn,
            max_width,
        } = self;
        let name = SharedString::from(format!("info-tip-{id}"));
        let tip = window.use_keyed_state(SharedString::from(format!("info-tip-open-{id}")), cx, |_, _| {
            Tip::default()
        });
        let open = tip.read(cx).open;
        let mark = div()
            .id(name.clone())
            .debug_selector(move || name.to_string())
            .track_scroll(&drawn)
            .role(Role::Button)
            .aria_label(label)
            .aria_expanded(open)
            .size_6()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_SM))
            .cursor_pointer()
            .hover_now(|b| b.bg(SURFACE_HOVER()))
            .child(
                div()
                    .debug_selector(|| "info-tip-mark".into())
                    .child(icon("info", 16., NEUTRAL_500())),
            );
        let pressed = tip.clone();
        let mark = pressable(
            mark,
            &focus,
            BUTTON_KEYS,
            Some(move |_: &mut Window, cx: &mut App| toggle(&pressed, cx)),
        );
        let bubble = bubble(format!("info-tip-bubble-{id}"), open, says)
            .lead(LEAD)
            .on_press_outside(|event, mark, _, cx| {
                // The mark closes it itself, once the press is let go.
                if !mark.contains(&event.position) && close(cx) {
                    cx.default_global::<Shown>().pressed_away = true;
                    cx.defer(|cx| cx.default_global::<Shown>().pressed_away = false);
                }
            })
            .on_out_of_view(|cx| {
                close(cx);
            });
        div()
            .relative()
            .flex_none()
            // No higher than the title it is beside.
            .my(px(-2.))
            .child(mark)
            .child(match max_width {
                Some(width) => bubble.max_width(width),
                None => bubble,
            })
    }
}
