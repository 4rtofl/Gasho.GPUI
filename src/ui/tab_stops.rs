// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The controls of a screen the keys come to, as a browser's buttons and links are: Tab and Shift+Tab go from one to
//! the next in the order they are drawn, round from the last to the first, and Enter (and Space, for a button) presses
//! the one they are at, which is ringed while the keys brought them there.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, FocusHandle, InteractiveElement, KeyDownEvent, Keystroke, SharedString,
    StatefulInteractiveElement, Styled, Window, prelude::*,
};

use super::focus_ring::FocusRingExt;
use super::{Root, Route, Screen};

/// Enter and Space, as a `button` takes them.
pub(super) const BUTTON_KEYS: &[&str] = &["enter", "space"];
/// Enter, as a link takes it.
pub(super) const LINK_KEYS: &[&str] = &["enter"];

/// The focus of each control of a screen the keys come to, by its id, made as it is first drawn.
#[derive(Default)]
pub(super) struct Stops(RefCell<HashMap<SharedString, FocusHandle>>);

impl Stops {
    /// The focus of the control `id`.
    pub(super) fn get(&self, id: impl Into<SharedString>, cx: &App) -> FocusHandle {
        self.0
            .borrow_mut()
            .entry(id.into())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    /// Whether one of the controls has the focus.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.0.borrow().values().any(|focus| focus.is_focused(window))
    }

    /// The control that has the focus.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn focused_id(&self, window: &Window) -> Option<SharedString> {
        let stops = self.0.borrow();
        stops
            .iter()
            .find(|(_, focus)| focus.is_focused(window))
            .map(|(id, _)| id.clone())
    }
}

/// `f` on the screen, as what a press or a key does.
pub(super) fn act(
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let listener = cx.listener(move |root, _: &(), window, cx| f(root, window, cx));
    move |window, cx| listener(&(), window, cx)
}

/// `control`, which the keys come to by `focus`, ringed while they brought it there, doing `act` (none while it is
/// disabled) when pressed or when one of `keys` is.
pub(super) fn pressable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    let control = control.track_focus(focus);
    let control = match act {
        Some(act) => {
            let act = Rc::new(act);
            let by_key = act.clone();
            control.on_click(move |_, window, cx| act(window, cx)).on_key_down(
                move |event: &KeyDownEvent, window, cx| {
                    if !event.is_held
                        && !event.keystroke.modifiers.modified()
                        && keys.contains(&event.keystroke.key.as_str())
                    {
                        by_key(window, cx);
                        cx.stop_propagation();
                    }
                },
            )
        }
        None => control,
    };
    control.focus_ring(Some(focus)).into_any_element()
}

/// `holder` of a button of egpui's which `focus` has the keys of, doing `act` as Enter or Space goes down, as
/// [`pressable`] does: egpui's button would act as the key is let go, by the click GPUI sends then.
pub(super) fn act_on_key_down<E: InteractiveElement>(
    holder: E,
    focus: &FocusHandle,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    let focus = focus.clone();
    holder.capture_key_down(move |event: &KeyDownEvent, window, cx| {
        let key = &event.keystroke;
        if !focus.is_focused(window) || key.modifiers.modified() || !BUTTON_KEYS.contains(&key.key.as_str()) {
            return;
        }
        if !event.is_held {
            act(window, cx);
        }
        // Kept from the button, which would click for it.
        cx.stop_propagation();
    })
}

impl Root {
    /// Takes Tab (Shift+Tab back) among the controls of the 「Beta 機能」 and settings screens, as a browser's: true
    /// where it did.
    pub(super) fn tab_controls(&self, key: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let m = key.modifiers;
        if m.control
            || m.alt
            || m.platform
            || m.function
            || !matches!(&self.screen, Screen::Connected(live) if tabs_controls(&live.route))
            || self.palette.is_some()
            || self.menu.is_some()
            || self.modal_open()
            || self.sidebar.drawer
        {
            return false;
        }
        if m.shift {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        super::focus_ring::moved_by_key(window, cx);
        true
    }
}

/// Whether Tab goes among the controls of the screen at `route`, its fields among them, as a browser's.
pub(super) fn tabs_controls(route: &Route) -> bool {
    matches!(route, Route::Beta | Route::Settings)
}
