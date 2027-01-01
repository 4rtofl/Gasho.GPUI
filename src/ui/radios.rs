// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of a group of radio buttons, as a browser's (gasho-web's `<input type="radio">`s of one name): the group is
//! one stop of Tab, at the one picked, and ↑↓←→ pick the one before or after it, round the ends and past those that
//! cannot be picked. The group has one focus, drawn on the one picked: as an arrow picks another, the focus is there.
//!
//! A group in rows ([`Radios::in_rows`]) is one stop too, and its arrows go by the rows.
//!
//! In gasho-web Enter also sends the form the radio buttons are in; here it only picks, so that what a dialog lets
//! happen is always asked of its own button.

use std::rc::Rc;

use gpui::{App, Context, FocusHandle, KeyDownEvent, ScrollHandle, StatefulInteractiveElement, Window, prelude::*};

use super::reading;
use super::tab_stops::reveal;
use super::{Root, ScrollFocus};
use gasho_gpui_ui_kit::tab_stops::next_stop;

/// What picks one of a group.
type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A group being drawn.
pub(super) struct Radios {
    /// Whether each can be picked now.
    usable: Rc<[bool]>,
    /// The one Tab comes to: the one picked, or the first that can be.
    at: usize,
    focus: Option<ScrollFocus>,
    /// How many are in a row, of a group in rows.
    columns: Option<usize>,
    /// Where each is drawn, to bring the one an arrow picks into the view of `scroll`.
    drawn: Rc<[ScrollHandle]>,
    scroll: ScrollHandle,
    pick: Pick,
}

impl Radios {
    /// The group of as many as `usable`, the one `picked` among them, which `focus` has the keys of; `pick` picks one.
    pub(super) fn new(
        usable: Vec<bool>,
        picked: Option<usize>,
        focus: Option<&ScrollFocus>,
        scroll: &ScrollHandle,
        cx: &Context<Root>,
        pick: impl Fn(&mut Root, usize, &mut Context<Root>) + 'static,
    ) -> Self {
        let can = |i: &usize| usable.get(*i) == Some(&true);
        let at = (picked.filter(can))
            .or_else(|| usable.iter().position(|usable| *usable))
            .unwrap_or(0);
        let mut drawn: Vec<ScrollHandle> = usable.iter().map(|_| ScrollHandle::new()).collect();
        if let (Some(focus), Some(drawn)) = (focus, drawn.get_mut(at)) {
            *drawn = focus.layout.clone();
        }
        Self {
            usable: usable.into(),
            at,
            focus: focus.cloned(),
            columns: None,
            drawn: drawn.into(),
            scroll: scroll.clone(),
            pick: Rc::new(cx.listener(move |root, i: &usize, _, cx| pick(root, *i, cx))),
        }
    }

    /// The group in rows of `columns`, as gasho-web's emoji of a Reaction: ←→ pick the one before or after, ↑↓ the one
    /// above or below, and the first or the last where there is none that way.
    pub(super) fn in_rows(mut self, columns: usize) -> Self {
        self.columns = Some(columns);
        self
    }

    /// The focus the one at `i` shows the ring of, none but at the one Tab comes to.
    pub(super) fn focus(&self, i: usize) -> Option<&FocusHandle> {
        self.focus.as_ref().filter(|_| i == self.at).map(|focus| &focus.handle)
    }

    /// `option`, the one at `i`, picked by a click, which leaves the focus on it, and by the keys.
    pub(super) fn option<E: StatefulInteractiveElement + IntoElement>(&self, i: usize, option: E) -> E {
        let focus = self.focus.as_ref().map(|focus| focus.handle.clone());
        let pick = self.pick.clone();
        let option = option.track_scroll(&self.drawn[i]).when(self.usable[i], |b| {
            b.on_click(move |event, window, cx| {
                if !event.is_keyboard() {
                    pick(&i, window, cx);
                    if let Some(focus) = &focus {
                        window.focus(focus, cx);
                    }
                }
            })
        });
        let Some(focus) = self.focus(i) else {
            return option;
        };
        let (usable, columns, drawn, scroll, pick) = (
            self.usable.clone(),
            self.columns,
            self.drawn.clone(),
            self.scroll.clone(),
            self.pick.clone(),
        );
        option
            .track_focus(focus)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let key = reading::along(&event.keystroke.key);
                let back = matches!(key, "up" | "left");
                let to = match (key, columns) {
                    ("up" | "left" | "down" | "right", None) => next_stop(&usable, Some(i), back),
                    ("up" | "left" | "down" | "right", Some(columns)) => {
                        let by = if matches!(key, "up" | "down") { columns } else { 1 };
                        let to = if back {
                            i.saturating_sub(by)
                        } else {
                            (i + by).min(usable.len() - 1)
                        };
                        usable[to].then_some(to)
                    }
                    ("space" | "enter", _) => usable[i].then_some(i),
                    _ => return,
                };
                if let Some(to) = to {
                    reveal(drawn[to].bounds(), [&scroll]);
                    pick(&to, window, cx);
                }
                cx.stop_propagation();
            })
    }
}
