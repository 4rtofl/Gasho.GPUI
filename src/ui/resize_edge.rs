// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The edge of a pane dragged to change its width, as gasho-web's `ResizeHandle` (`components/resize-handle.tsx`): the
//! right edge of the sidebar and the left edge of the panel beside the conversation. Pressed twice, it takes the pane
//! back to its own width; with the focus, ←/→ move it by 8. A width it is let go at, or moved to by a key, is kept.

use crate::ui::theme::{Shade, rgb};
use gasho_gpui::i18n;
use gasho_gpui::motion::Tween;
use gpui::{
    App, Context, CursorStyle, FocusHandle, HoverListenerMode, KeyDownEvent, Keystroke, MouseButton, MouseDownEvent,
    MouseMoveEvent, Window, div, prelude::*, px,
};

use super::anim::{TransitionExt, mix_oklab};
use super::theme::alpha;
use super::{Root, focus_ring, reading, sidebar, tooltip};

/// How far ←/→ move a focused edge.
const STEP: f32 = 8.;
/// Where the pointer takes the edge, inside the pane (`w-1.5`).
const HIT_WIDTH: f32 = 6.;
/// The line drawn along the edge (`w-0.5`).
const LINE_WIDTH: f32 = 2.;
/// The line under the pointer (`dark:group-hover:bg-neutral-700`).
const LINE_HOVER: Shade = Shade::new(0x404040, 0xd4d4d4);
/// The line of an edge the keyboard brought the focus to (`dark:group-focus-visible:bg-neutral-600`).
const LINE_FOCUS: Shade = Shade::new(0x525252, 0xa1a1a1);

/// A pane whose edge changes its width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Pane {
    Sidebar,
    /// The panel beside the conversation.
    Panel,
}

impl Pane {
    /// Which way moves the edge out of the pane: the sidebar's edge is at its right, the panel's at its left.
    fn outward(self) -> f32 {
        match self {
            Self::Sidebar => 1.,
            Self::Panel => -1.,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar-resize",
            Self::Panel => "dock-resize",
        }
    }
}

/// Whether the pointer is over an edge, and where it is dragged.
#[derive(Debug, Default)]
pub(super) struct Edge {
    hovered: bool,
    drag: Option<Drag>,
}

#[derive(Clone, Copy, Debug)]
struct Drag {
    /// Where the pointer pressed it.
    x: f32,
    /// The pane's width then.
    from: f32,
    to: f32,
}

impl Edge {
    /// The width it is dragged to, while it is.
    pub(super) fn dragged(&self) -> Option<f32> {
        self.drag.map(|drag| drag.to)
    }

    /// Lets the drag go, keeping nothing: the pane went while it was dragged (the sidebar folded with ⌘B, the panel
    /// closed with Esc).
    pub(super) fn cancel(&mut self) {
        self.drag = None;
    }
}

/// What each edge has the focus by.
pub(super) struct EdgeFocus {
    sidebar: FocusHandle,
    panel: FocusHandle,
}

impl EdgeFocus {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            sidebar: cx.focus_handle(),
            panel: cx.focus_handle(),
        }
    }

    /// Whether an edge has the focus.
    pub(super) fn has(&self, window: &Window) -> bool {
        self.sidebar.is_focused(window) || self.panel.is_focused(window)
    }

    pub(super) fn of(&self, pane: Pane) -> &FocusHandle {
        match pane {
            Pane::Sidebar => &self.sidebar,
            Pane::Panel => &self.panel,
        }
    }
}

/// The step ←/→ move an edge by: out of its pane, or into it.
fn step(keystroke: &Keystroke, pane: Pane) -> Option<f32> {
    let towards = match reading::along(&keystroke.key) {
        "left" => -1.,
        "right" => 1.,
        _ => return None,
    };
    Some(towards * STEP * pane.outward())
}

/// `pane`'s edge, laid out at that side of the pane, which it is drawn in.
pub(super) fn render(pane: Pane, root: &Root, window: &Window, cx: &Context<Root>) -> impl IntoElement + use<> {
    let edge = root.edge(pane);
    let focus = root.edge_focus.of(pane);
    let keyboard = focus_ring::focus_visible(focus, window, cx);
    // Dragged, it keeps the color it has under the pointer: the edge holds the pointer (`setPointerCapture`), so it
    // stays `:hover`, whose rule outranks the drag's `dark:bg-neutral-600`.
    let lit = edge.hovered || edge.drag.is_some() || keyboard;
    let at_side = move |b: gpui::Div| match pane {
        Pane::Sidebar => b.right_0(),
        Pane::Panel => b.left_0(),
    };
    at_side(div())
        // The sidebar's own 1px border, drawn within egpui's sidebar, lies at its edge: the hit area and the line stand
        // inside it, as they did in the sidebar's own box.
        .when(matches!(pane, Pane::Sidebar), |b| b.right(px(1.)))
        .id(pane.id())
        .debug_selector(move || pane.id().into())
        .absolute()
        .top_0()
        .h_full()
        .w(px(HIT_WIDTH))
        .track_focus(focus)
        .cursor(CursorStyle::ResizeLeftRight)
        .tooltip(tooltip::text(i18n::text("app-resize-tip")))
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_hover(cx.listener(move |this, over: &bool, _, cx| {
            this.edge_mut(pane).hovered = *over;
            match pane {
                Pane::Sidebar => this.sidebar_shows(cx),
                Pane::Panel => cx.notify(),
            }
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                window.focus(this.edge_focus.of(pane), cx);
                this.press_edge(pane, f32::from(event.position.x), event.click_count, cx);
                cx.stop_propagation();
            }),
        )
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
            if let Some(by) = step(&event.keystroke, pane) {
                this.step_edge(pane, by, cx);
                cx.stop_propagation();
            }
        }))
        .child(
            at_side(div())
                .debug_selector(move || format!("{}-line", pane.id()))
                .absolute()
                .top_0()
                .h_full()
                .w(px(LINE_WIDTH))
                .with_transitions(
                    "line",
                    [f32::from(u8::from(lit)), f32::from(u8::from(keyboard))],
                    [Tween::TRANSITION.into(); 2],
                    move |line, [lit, keyboard]| {
                        let color = mix_oklab(rgb(LINE_HOVER).into(), rgb(LINE_FOCUS).into(), keyboard);
                        let color = mix_oklab(alpha(LINE_HOVER, 0).into(), color, lit);
                        #[cfg(test)]
                        tests::LINES.with_borrow_mut(|lines| lines.insert(pane, color));
                        line.bg(color)
                    },
                ),
        )
}

impl Root {
    fn edge(&self, pane: Pane) -> &Edge {
        match pane {
            Pane::Sidebar => &self.sidebar.edge,
            Pane::Panel => &self.panel_edge,
        }
    }

    fn edge_mut(&mut self, pane: Pane) -> &mut Edge {
        match pane {
            Pane::Sidebar => &mut self.sidebar.edge,
            Pane::Panel => &mut self.panel_edge,
        }
    }

    /// The pane's width as it is drawn.
    pub(super) fn pane_width(&self, pane: Pane, cx: &App) -> f32 {
        match pane {
            Pane::Sidebar => self.sidebar.shown_width(),
            Pane::Panel => self.panel_width_in(self.room(), cx),
        }
    }

    /// `width` brought within the widths the pane can take in the window as it is.
    fn fit_pane(&self, pane: Pane, width: f32) -> f32 {
        match pane {
            Pane::Sidebar => sidebar::clamp_width(width, self.sidebar.window_width),
            Pane::Panel => self.fit_panel_width(width, self.room()),
        }
    }

    /// Keeps `width` as the pane's, or, with none, takes it back to its own.
    fn keep_pane(&mut self, pane: Pane, width: Option<f32>, cx: &mut Context<Self>) {
        match pane {
            Pane::Sidebar => {
                self.sidebar.width = width.unwrap_or(sidebar::WIDTH);
                self.keep_sidebar(cx);
            }
            Pane::Panel => {
                // What it has for a while beside what it shows is not the width it was given.
                let extra = super::trial::panel_extra(self, self.dock.read(cx), cx);
                self.panel_width = width.map(|width| (width - extra).max(super::dock_panel::MIN_WIDTH.min(width)));
                self.keep_panel_width();
            }
        }
    }

    /// The pane's edge was pressed at `x`: dragged from there, or, pressed twice, back to the pane's own width.
    pub(super) fn press_edge(&mut self, pane: Pane, x: f32, clicks: usize, cx: &mut Context<Self>) {
        if clicks >= 2 {
            self.edge_mut(pane).drag = None;
            self.keep_pane(pane, None, cx);
        } else {
            let from = self.pane_width(pane, cx);
            self.edge_mut(pane).drag = Some(Drag { x, from, to: from });
        }
        cx.notify();
    }

    /// Moves the edge dragged with the pointer; one whose button was let go outside the window is let go, keeping
    /// nothing.
    pub(super) fn drag_edges(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        for pane in [Pane::Sidebar, Pane::Panel] {
            let Some(drag) = self.edge(pane).drag else {
                continue;
            };
            if event.pressed_button != Some(MouseButton::Left) {
                self.edge_mut(pane).cancel();
                cx.notify();
                continue;
            }
            let to = self.fit_pane(
                pane,
                drag.from + pane.outward() * (f32::from(event.position.x) - drag.x),
            );
            if to != drag.to {
                self.edge_mut(pane).drag = Some(Drag { to, ..drag });
                cx.notify();
            }
        }
    }

    /// The pointer's button was let go: a pane dragged to another width keeps it.
    pub(super) fn release_edges(&mut self, cx: &mut Context<Self>) {
        for pane in [Pane::Sidebar, Pane::Panel] {
            let Some(drag) = self.edge_mut(pane).drag.take() else {
                continue;
            };
            if drag.to != drag.from {
                self.keep_pane(pane, Some(drag.to), cx);
            }
            cx.notify();
        }
    }

    /// Moves the focused edge `by`; at the end of the pane's widths, nothing is kept, so a wider width kept in a wider
    /// window stays.
    fn step_edge(&mut self, pane: Pane, by: f32, cx: &mut Context<Self>) {
        let width = self.pane_width(pane, cx);
        let to = self.fit_pane(pane, width + by);
        if to != width {
            self.keep_pane(pane, Some(to), cx);
            cx.notify();
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::Hsla;

    use super::*;

    thread_local! {
        /// The color each edge's line was drawn in last.
        pub(in crate::ui) static LINES: RefCell<HashMap<Pane, Hsla>> = RefCell::default();
    }

    #[test]
    fn the_arrows_move_the_sidebar_s_right_edge_and_the_panel_s_left_edge_by_8() {
        let key = |key: &'static str| Keystroke::parse(key).unwrap();
        assert_eq!(step(&key("right"), Pane::Sidebar), Some(8.));
        assert_eq!(step(&key("left"), Pane::Sidebar), Some(-8.));
        assert_eq!(step(&key("left"), Pane::Panel), Some(8.));
        assert_eq!(step(&key("right"), Pane::Panel), Some(-8.));
        assert_eq!(step(&key("up"), Pane::Panel), None);
        // The sidebar is on the right there, and the edge dragged is its left one (4rtofl/Gasho.Epic#1310).
        i18n::use_language_on_this_thread(&i18n::ARABIC);
        reading::read_from_right(true);
        assert_eq!(step(&key("left"), Pane::Sidebar), Some(8.));
        assert_eq!(step(&key("right"), Pane::Panel), Some(8.));
    }
}
