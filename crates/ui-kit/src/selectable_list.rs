// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A list picked from with the keys while the focus stays in the field that narrows it, as the command palette's and the
//! message box's "/" and ":" lists: ↑↓ highlight a row and scroll to it, the pointer highlights the one it moves over,
//! and one highlight glides between them.
//!
//! It is drawn from values and keeps none: which row is highlighted, and what a key does to that, is the app's
//! (gasho-gpui-core's `SelectableList`, which this crate does not know). A screen keeps a [`SelectableListHandle`], has
//! it [hear the keys](SelectableListHandle::keys) on an element around the field and the list, and draws a
//! [`SelectableListView`] of the rows there are.

use std::cell::Cell;
use std::rc::Rc;

use egpui::motion::Spring;
use egpui::{SpotlightSearchHighlight, SpotlightSearchMark};
use gpui::{
    AnyElement, App, Entity, FocusHandle, Focusable, KeyDownEvent, Keystroke, MouseButton, Pixels, ScrollHandle,
    SharedString, Window, div, point, prelude::*, px,
};

use super::anim::motion_reduced;
use super::input::TextInput;
use super::scrollbar::ScrollbarsExt as _;
use super::theme::{HIGHLIGHT, RADIUS_LG};
use super::touch::ScrollsDown as _;

/// The room around the rows (`p-1.5`).
const PADDING: Pixels = px(6.);

/// A key a list may take, pressed with no modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKey {
    Up,
    Down,
    Enter,
    /// Picks as Enter does in the lists that complete what is typed; the others leave it.
    Tab,
    Escape,
}

impl ListKey {
    fn of(keystroke: &Keystroke) -> Option<Self> {
        if keystroke.modifiers.modified() {
            return None;
        }
        match keystroke.key.as_str() {
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            "enter" => Some(Self::Enter),
            "tab" => Some(Self::Tab),
            "escape" => Some(Self::Escape),
            _ => None,
        }
    }
}

/// What has the focus while a list takes the keys.
#[derive(Clone)]
enum Keys {
    Field(Entity<TextInput>),
    Own(FocusHandle),
}

/// What a screen keeps of a list between its drawings: where its keys come from, and how far it is scrolled.
#[derive(Clone)]
pub struct SelectableListHandle {
    keys: Keys,
    scroll: ScrollHandle,
    /// Whether the next drawing scrolls to the row highlighted: after a key, and not as the pointer moves.
    follow: Rc<Cell<bool>>,
}

impl SelectableListHandle {
    /// Of a list that `field` narrows, which keeps the focus.
    pub fn of_field(field: &Entity<TextInput>) -> Self {
        Self::new(Keys::Field(field.clone()))
    }

    /// Of a list with no field, which takes the focus itself.
    pub fn focusable(cx: &App) -> Self {
        Self::new(Keys::Own(cx.focus_handle()))
    }

    fn new(keys: Keys) -> Self {
        Self {
            keys,
            scroll: ScrollHandle::new(),
            follow: Rc::default(),
        }
    }

    /// Shows the list from its top, as for a new query.
    pub fn scroll_to_top(&self) {
        self.follow.set(false);
        self.scroll.set_offset(point(px(0.), px(0.)));
    }

    /// Has `around`, which the field and the list are in, tell `on_key` of the list's keys before the field takes them:
    /// it says whether the list had a use for the key, which otherwise goes on to the field. Not while the field's IME
    /// converts, whose keys they are, nor while another control in `around` has the focus. Only for as long as the list
    /// is open.
    pub fn keys<E: InteractiveElement>(
        &self,
        around: E,
        on_key: impl Fn(ListKey, &mut Window, &mut App) -> bool + 'static,
    ) -> E {
        let handle = self.clone();
        around.capture_key_down(move |event: &KeyDownEvent, window, cx| {
            let Some(key) = ListKey::of(&event.keystroke).filter(|_| handle.has_keys(window, cx)) else {
                return;
            };
            if on_key(key, window, cx) {
                if matches!(key, ListKey::Up | ListKey::Down) {
                    handle.follow.set(true);
                }
                cx.stop_propagation();
            }
        })
    }

    fn has_keys(&self, window: &Window, cx: &App) -> bool {
        let composing = match &self.keys {
            Keys::Field(field) => field.read(cx).is_composing(),
            Keys::Own(_) => false,
        };
        !composing && self.focus_handle(cx).is_focused(window)
    }
}

impl Focusable for SelectableListHandle {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.keys {
            Keys::Field(field) => field.focus_handle(cx),
            Keys::Own(focus) => focus.clone(),
        }
    }
}

type OnRow = Rc<dyn Fn(usize, &mut Window, &mut App)>;

enum Line {
    Row(AnyElement),
    Plain(AnyElement),
}

/// The rows of a list, as high as they are up to the room there is, where they scroll. Every row is laid out at each
/// drawing: it is for lists of tens of rows, not of thousands.
#[derive(IntoElement)]
pub struct SelectableListView {
    /// What it and its rows (`{id}-row-{i}`) are found by in a test, too.
    id: SharedString,
    handle: SelectableListHandle,
    highlighted: Option<usize>,
    lines: Vec<Line>,
    on_point: Option<OnRow>,
    on_pick: Option<OnRow>,
}

impl SelectableListView {
    /// A list with the row `highlighted`, counted among those of [`Self::row`].
    pub fn new(id: impl Into<SharedString>, handle: &SelectableListHandle, highlighted: Option<usize>) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            highlighted,
            lines: Vec::new(),
            on_point: None,
            on_pick: None,
        }
    }

    /// A row that can be highlighted, after those there are.
    pub fn row(mut self, content: impl IntoElement) -> Self {
        self.lines.push(Line::Row(content.into_any_element()));
        self
    }

    /// What is no row, after those there are: a heading, a row that cannot be used, or why there is none.
    pub fn plain(mut self, content: impl IntoElement) -> Self {
        self.lines.push(Line::Plain(content.into_any_element()));
        self
    }

    /// Told of the row the pointer moved over, unless it is the one highlighted.
    pub fn on_point(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_point = Some(Rc::new(handler));
        self
    }

    /// Told of the row clicked.
    pub fn on_pick(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SelectableListView {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            handle,
            highlighted,
            lines,
            on_point,
            on_pick,
        } = self;
        let mark = SpotlightSearchMark::new();
        let mut rows = 0;
        let lines = lines.into_iter().map(|line| {
            let content = match line {
                Line::Plain(content) => return content,
                Line::Row(content) => content,
            };
            let row = rows;
            rows += 1;
            let on = highlighted == Some(row);
            let name = format!("{id}-row-{row}");
            div()
                .id(("row", row))
                .debug_selector(move || name)
                .relative()
                .flex()
                .flex_col()
                .cursor_pointer()
                .when(on, |b| b.child(mark.probe()))
                .when_some(on_point.clone().filter(|_| !on), |b, on_point| {
                    b.on_mouse_move(move |_, window, cx| on_point(row, window, cx))
                })
                .when_some(on_pick.clone(), |b, on_pick| {
                    b.on_click(move |_, window, cx| on_pick(row, window, cx))
                })
                .child(content)
                .into_any_element()
        });
        let list = div().flex().flex_col().p(PADDING).children(lines);
        let highlight = SpotlightSearchHighlight::new("highlight", list)
            .mark(&mark)
            // framer-motion's, as the palettes' and the message box's lists.
            .spring(Spring::new(520., 40., 0.6))
            .animated(!motion_reduced(cx))
            .colors(|c| {
                c.background = HIGHLIGHT().into();
                c.border = None;
            })
            .metrics(|m| m.radius = px(RADIUS_LG))
            .when(handle.follow.take(), |highlight| highlight.follow(&handle.scroll));
        let selector = id.clone();
        div()
            .id(id)
            .debug_selector(move || selector.into())
            .min_h_0()
            .scroll_down()
            .track_scroll(&handle.scroll)
            .map(|b| match &handle.keys {
                // The field keeps the focus, and with it the keys.
                Keys::Field(_) => b.on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default()),
                Keys::Own(focus) => b.track_focus(focus),
            })
            .child(highlight)
            .scrollbars()
            .handle(&handle.scroll)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
