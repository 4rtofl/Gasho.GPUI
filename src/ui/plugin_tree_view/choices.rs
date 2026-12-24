// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The list a `select` and a `menu` of a plugin's view open under them as they are pressed: ↑/↓, Home and End move
//! along it, Enter or Space picks, and Esc, Tab or a press outside closes it. The keys stay with what opened it. It is
//! drawn over all that scrolls or is cut around it, and the view keeps it open as its tree is drawn again.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Div, FontWeight, KeyDownEvent, MouseButton, MouseDownEvent, Stateful, Window, anchored,
    deferred, div, prelude::*, px,
};

use super::super::dialogs::MENU_PRIORITY;
use super::super::focus_ring::FocusRingExt;
use super::super::icons::icon;
use super::super::select::{end, step};
use super::super::theme::*;
use super::{Act, Drawing, NodeId, Tone, icon_color, plugin_icon};

/// A line of a list.
pub(super) enum Choice {
    Item {
        label: String,
        /// A second line.
        hint: Option<String>,
        icon: Option<String>,
        danger: bool,
        enabled: bool,
        picked: bool,
    },
    Heading(String),
    /// A line that is not picked.
    Text(String, Tone),
    Divider,
}

impl Choice {
    fn enabled(&self) -> bool {
        matches!(self, Choice::Item { enabled: true, .. })
    }
}

/// How a list opens under its control.
pub(super) struct Opens {
    /// What the control is called among the view's stops.
    pub(super) what: &'static str,
    pub(super) node: NodeId,
    pub(super) choices: Vec<Choice>,
    /// Its right edge at the control's (a menu's), or its left.
    pub(super) at_end: bool,
    /// Whether it can be opened.
    pub(super) usable: bool,
}

impl Drawing {
    /// `control`, which opens the list of `opens` as it is pressed; `pick` is what picking a choice does.
    pub(super) fn opens<E>(
        self: &Rc<Self>,
        control: E,
        opens: Opens,
        pick: impl Fn(usize) -> Act + 'static,
        cx: &App,
    ) -> AnyElement
    where
        E: StatefulInteractiveElement + Styled + IntoElement + 'static,
    {
        let Opens {
            what,
            node,
            choices,
            at_end,
            usable,
        } = opens;
        let key = self.tree.state_key(node);
        let stop = self.stop(what, node, cx);
        let enabled: Rc<[bool]> = choices.iter().map(Choice::enabled).collect();
        let start = (choices.iter())
            .position(|choice| {
                matches!(
                    choice,
                    Choice::Item {
                        enabled: true,
                        picked: true,
                        ..
                    }
                )
            })
            .or_else(|| end(&enabled, false));
        let pick = Rc::new(pick);
        let open = {
            let open = self.kept.open.borrow();
            (open.as_ref().filter(|open| open.key == key && usable)).map(|open| (open.at, open.scroll.clone()))
        };
        // Read as a key comes, which may be before what the key before it did is drawn.
        let is_open = {
            let (kept, key) = (self.kept.clone(), key.to_owned());
            move || {
                (kept.open.borrow().as_ref())
                    .filter(|open| open.key == key)
                    .map(|open| open.at)
            }
        };
        let control = stop.drawn(control).track_focus(&stop.focus).when(usable, |control| {
            let (by_press, act, focus) = (is_open.clone(), self.act.clone(), stop.focus.clone());
            let control = control.on_click(move |event, window, cx| {
                // Enter and Space did theirs as they went down.
                if event.is_keyboard() {
                    return;
                }
                window.focus(&focus, cx);
                act(
                    match by_press() {
                        Some(_) => Act::CloseList,
                        None => Act::OpenList(node, start),
                    },
                    cx,
                );
            });
            let (act, enabled, pick) = (self.act.clone(), enabled.clone(), pick.clone());
            control.on_key_down(move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
                let m = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                if m.control || m.platform || (m.shift && key != "tab") {
                    return;
                }
                let does = match (key, is_open()) {
                    ("enter" | "space", _) if event.is_held => None,
                    ("enter" | "space" | "up" | "down", None) => Some(Act::OpenList(node, start)),
                    ("enter" | "space", Some(at)) => {
                        Some((at.filter(|&at| enabled.get(at) == Some(&true))).map_or(Act::CloseList, |at| pick(at)))
                    }
                    ("escape", Some(_)) => Some(Act::CloseList),
                    ("up", Some(at)) => step(&enabled, at, -1).map(|at| Act::MoveTo(at, true)),
                    ("down", Some(at)) => step(&enabled, at, 1).map(|at| Act::MoveTo(at, true)),
                    ("home", Some(_)) => end(&enabled, false).map(|at| Act::MoveTo(at, true)),
                    ("end", Some(_)) => end(&enabled, true).map(|at| Act::MoveTo(at, true)),
                    ("tab", Some(_)) => {
                        // It goes on to the next control, or with Shift to the one before.
                        act(Act::CloseList, cx);
                        return;
                    }
                    _ => return,
                };
                if let Some(does) = does {
                    act(does, cx);
                }
                cx.stop_propagation();
            })
        });
        let list = open.map(|(at, scroll)| {
            let (act, control) = (self.act.clone(), stop.clone());
            let list = div()
                .id(self.id(&format!("{what}-list"), node))
                .debug_selector({
                    let name = format!("{what}-list-{key}");
                    move || name
                })
                .occlude()
                .min_w(stop.bounds().size.width.max(px(160.)))
                .max_w(px(320.))
                .max_h(px(320.))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .p_1()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .shadow(TwShadow::Lg.layers())
                .tw_text_sm()
                .font_weight(FontWeight::NORMAL)
                .text_color(FOREGROUND())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down_out(move |event: &MouseDownEvent, _, cx| {
                    // A press on the control closes it by its own.
                    if !control.bounds().contains(&event.position) {
                        act(Act::CloseList, cx);
                    }
                })
                .children(
                    (choices.into_iter().enumerate())
                        .map(|(i, choice)| self.choice(node, i, choice, at == Some(i), &pick)),
                );
            let placed = anchored()
                .anchor(if at_end { Anchor::TopRight } else { Anchor::TopLeft })
                .snap_to_window_with_margin(px(8.))
                .child(list);
            div()
                .absolute()
                .top_full()
                .mt(px(4.))
                .map(|under| if at_end { under.right_0() } else { under.left_0() })
                .child(deferred(placed).with_priority(MENU_PRIORITY))
        });
        div()
            .relative()
            .child(control.focus_ring(Some(&stop.focus)))
            .children(list)
            .into_any_element()
    }

    fn choice(
        &self,
        node: NodeId,
        i: usize,
        choice: Choice,
        lit: bool,
        pick: &Rc<impl Fn(usize) -> Act + 'static>,
    ) -> AnyElement {
        let (label, hint, named, danger, enabled, picked) = match choice {
            Choice::Item {
                label,
                hint,
                icon,
                danger,
                enabled,
                picked,
            } => (label, hint, icon, danger, enabled, picked),
            Choice::Heading(text) => {
                return div()
                    .flex_none()
                    .px(px(8.))
                    .py(px(4.))
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(text)
                    .into_any_element();
            }
            Choice::Text(text, tone) => {
                return div()
                    .flex_none()
                    .px(px(8.))
                    .py(px(4.))
                    .tw_text_xs()
                    .text_color(icon_color(tone))
                    .child(text)
                    .into_any_element();
            }
            Choice::Divider => return div().flex_none().my_1().h(px(1.)).bg(border()).into_any_element(),
        };
        let color = match (enabled, danger) {
            (false, _) => MUTED_FG(),
            (true, true) => rgb(RED_400),
            (true, false) => FOREGROUND(),
        };
        let row: Stateful<Div> = div()
            .id(self.id(&format!("choice{i}"), node))
            .debug_selector({
                let name = format!("choice-{i}");
                move || name
            })
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(8.))
            .py(px(6.))
            .rounded(px(6.))
            .text_color(color)
            .when(lit && enabled, |row| row.bg(SURFACE_RAISED()))
            .children(named.and_then(|name| plugin_icon(self.icon_name(&name), 14., color)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(label)
                    .children(hint.map(|hint| div().tw_text_xs().text_color(MUTED_FG()).child(hint))),
            )
            .when(picked, |row| row.child(icon("check", 14., MUTED_FG())));
        if !enabled {
            return row.opacity(0.6).into_any_element();
        }
        let (over, act, pick) = (self.act.clone(), self.act.clone(), pick.clone());
        row.cursor_pointer()
            .on_mouse_move(move |_, _, cx| {
                if !lit {
                    over(Act::MoveTo(i, false), cx);
                }
            })
            .on_click(move |_, _, cx| act(pick(i), cx))
            .into_any_element()
    }
}
