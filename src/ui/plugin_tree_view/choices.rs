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
use super::super::focus_ring::{FocusRingExt, watch_pointer};
use super::super::icons::icon;
use super::super::pickers::default_badge;
use super::super::select::{end, step};
use super::super::theme::*;
use super::super::touch::{self, ScrollsDown as _};
use super::windows::{EDGE, OFF, window_look};
use super::{Act, Drawing, NodeId, Part, Tone, icon_color, plugin_icon};

/// A line of a list.
pub(super) enum Choice {
    Item {
        label: String,
        /// A second line.
        hint: Option<String>,
        /// Whether it has the badge 「既定」 after its label, as the model the default stands for in the app's own list.
        default: bool,
        icon: Option<String>,
        /// Whether it is on, of one of several to choose from: a room for that is at its left.
        check: Option<bool>,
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
    /// The node the control is of, and the one whose list it opens.
    pub(super) control: NodeId,
    pub(super) node: NodeId,
    /// Which of the lists of that node it opens, where it has more than one.
    pub(super) part: &'static str,
    pub(super) choices: Vec<Choice>,
    /// Its right edge at the control's (a menu's), or its left.
    pub(super) at_end: bool,
    /// Whether the control is as wide as where it is.
    pub(super) wide: bool,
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
            control: of,
            node,
            part,
            choices,
            at_end,
            wide,
            usable,
        } = opens;
        // A menu of revision 2 is as gasho-web's menus.
        let as_menu = self.tree.revision >= 2 && matches!(self.tree.nodes[node].part, Part::Menu { .. });
        let key = self.tree.state_key(node);
        let stop = self.stop(what, of, cx);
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
            (open.as_ref().filter(|open| open.is(key, part) && usable)).map(|open| (open.at, open.scroll.clone()))
        };
        // Read as a key comes, which may be before what the key before it did is drawn.
        let is_open = {
            let (kept, key) = (self.kept.clone(), key.to_owned());
            move || {
                (kept.open.borrow().as_ref())
                    .filter(|open| open.is(&key, part))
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
                        None => Act::OpenList(node, part, start),
                    },
                    cx,
                );
            });
            let (act, enabled, pick) = (self.act.clone(), enabled.clone(), pick.clone());
            let own = stop.focus.clone();
            control.on_key_down(move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                // What a card or a row holds has its own keys.
                if !own.is_focused(window) {
                    return;
                }
                let m = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                if m.control || m.platform || (m.shift && key != "tab") {
                    return;
                }
                let does = match (key, is_open()) {
                    ("enter" | "space", _) if event.is_held => None,
                    ("enter" | "space" | "up" | "down", None) => Some(Act::OpenList(node, part, start)),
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
            let high = (self.window_height - px(2. * EDGE)).max(px(120.));
            let list = watch_pointer(div())
                .id(self.id(&format!("{what}-list"), node))
                .debug_selector({
                    let name = format!("{what}-list-{key}");
                    move || name
                })
                .occlude()
                .scroll_down()
                .track_scroll(&scroll)
                .flex()
                .flex_col()
                .map(|list| {
                    if as_menu {
                        return window_look(list).min_w(px(208.)).max_w(px(288.)).max_h(high).p(px(6.));
                    }
                    list.min_w(stop.bounds().size.width.max(px(160.)))
                        .max_w(px(320.))
                        .max_h(touch::at_most(320., 16.))
                        .p_1()
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(border())
                        .bg(BACKGROUND())
                        .shadow(TwShadow::Lg.layers())
                        .tw_text_sm()
                        .font_weight(FontWeight::NORMAL)
                        .text_color(FOREGROUND())
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_down_out(move |event: &MouseDownEvent, _, cx| {
                    // A press on the control closes it by its own.
                    if !control.bounds().contains(&event.position) {
                        act(Act::CloseList, cx);
                    }
                })
                .children(
                    (choices.into_iter().enumerate())
                        .map(|(i, choice)| self.choice((node, i), choice, (at == Some(i), as_menu), &pick)),
                );
            let edge = if as_menu { EDGE } else { 8. };
            let placed = anchored()
                .anchor(if at_end { Anchor::TopRight } else { Anchor::TopLeft })
                .snap_to_window_with_margin(px(edge))
                .child(touch::fit(list, edge));
            div()
                .absolute()
                .top_full()
                .mt(px(if as_menu { OFF } else { 4. }))
                .map(|under| if at_end { under.right_0() } else { under.left_0() })
                .child(deferred(placed).with_priority(MENU_PRIORITY))
        });
        div()
            .relative()
            .when(wide, |b| b.min_w_0().w_full())
            .child(control.focus_ring(Some(&stop.focus)))
            .children(list)
            .into_any_element()
    }

    fn choice(
        &self,
        (node, i): (NodeId, usize),
        choice: Choice,
        (lit, as_menu): (bool, bool),
        pick: &Rc<impl Fn(usize) -> Act + 'static>,
    ) -> AnyElement {
        let across = px(if as_menu { 10. } else { 8. });
        let ((label, badge), hint, named, check, danger, enabled, picked) = match choice {
            Choice::Item {
                label,
                hint,
                default,
                icon,
                check,
                danger,
                enabled,
                picked,
            } => {
                let badge = default.then(|| default_badge().debug_selector(move || format!("choice-default-{i}")));
                ((label, badge), hint, icon, check, danger, enabled, picked)
            }
            Choice::Heading(text) => {
                return div()
                    .flex_none()
                    .px(across)
                    .py(px(4.))
                    .tw_text_xs()
                    .when(as_menu, |b| b.pt(px(6.)).font_weight(FontWeight::MEDIUM))
                    .text_color(MUTED_FG())
                    .child(text)
                    .into_any_element();
            }
            Choice::Text(text, tone) => {
                return div()
                    .flex_none()
                    .px(across)
                    .py(px(if as_menu { 6. } else { 4. }))
                    .tw_text_xs()
                    .text_color(icon_color(tone))
                    .child(text)
                    .into_any_element();
            }
            Choice::Divider => {
                return div()
                    .flex_none()
                    .my(px(if as_menu { 6. } else { 4. }))
                    .h(px(1.))
                    .bg(border())
                    .into_any_element();
            }
        };
        // Why it is not picked is said as plainly as the rest.
        let faint = as_menu && !enabled && hint.is_some();
        let color = match (enabled, danger) {
            (false, _) if !as_menu => MUTED_FG(),
            (_, true) if as_menu => rgb(RED_400),
            (false, _) => FOREGROUND(),
            (true, true) => rgb(RED_400),
            (true, false) if lit => selected_fg(FOREGROUND()),
            (true, false) => FOREGROUND(),
        };
        let row: Stateful<Div> =
            div()
                .id(self.id(&format!("choice{i}"), node))
                .debug_selector({
                    let name = format!("choice-{i}");
                    move || name
                })
                .flex_none()
                .flex()
                .items_center()
                .gap(across)
                .px(across)
                .py(px(6.))
                .rounded(px(if as_menu { RADIUS_LG } else { 6. }))
                .text_color(color)
                .when(lit && enabled, |row| row.bg(selected_bg(SURFACE_RAISED())))
                .children(check.map(|on| {
                    (div().flex_none().size(px(16.))).when(on, |b| b.child(icon("check", 16., FOREGROUND())))
                }))
                .children(
                    (named.and_then(|name| plugin_icon(self.icon_name(&name), 14., color)))
                        .map(|mark| div().flex_none().when(faint, |b| b.opacity(0.4)).child(mark)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().when(faint, |b| b.opacity(0.4)).map(|b| {
                            match badge {
                                Some(badge) => (b.flex().items_center().gap_2())
                                    .child(div().min_w_0().truncate().child(label))
                                    .child(badge),
                                None => b.child(label),
                            }
                        }))
                        .children(hint.map(|hint| div().tw_text_xs().text_color(MUTED_FG()).child(hint))),
                )
                .when(picked && check.is_none(), |row| {
                    row.child(icon("check", 14., MUTED_FG()))
                });
        if !enabled {
            let row = match (as_menu, faint) {
                (true, true) => row,
                (true, false) => row.opacity(0.4),
                (false, _) => row.opacity(0.6),
            };
            return row.into_any_element();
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
