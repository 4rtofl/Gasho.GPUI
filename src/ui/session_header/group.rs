// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The list a group of plugins' panels (plugin API 2.3) opens under its button, 6px inside its border as the lists of
//! the message box: a row for each panel, the one open with a check.
//!
//! The keys are the "＋" menu's: ↑↓ go round, Home and End go to the ends, Enter and Space open the panel lit, Esc closes
//! the list back to its button, and Tab closes it and goes on. Opened with the keys, it lights its first row.

use gpui::{Context, IntoElement, ScrollHandle, Window, div, prelude::*, px};

use super::super::anchored_list::{AnchoredList, Side};
use super::super::anim::Listeners;
use super::super::focus_ring::focus_by_last_input;
use super::super::icons::icon;
use super::super::pickers::menu_item;
use super::super::theme::*;
use super::super::{Popover, Root, Screen, SidePanel, tooltip, touch};
use super::buttons::{GroupButton, HeaderButton, PanelButton, buttons};
use super::{LIST_PRIORITY, island};

/// How wide the list is, its border too.
const WIDTH: f32 = 220.;
/// How high a row is, and on a device used by touch.
const ROW: f32 = 34.;
const TOUCHED_ROW: f32 = 44.;

/// The buttons over the sessions of a gasho-hub.
#[derive(Default)]
pub(in crate::ui) struct State {
    /// The id of the group whose list is open, or was last ([`Popover::PanelGroup`]).
    pub(in crate::ui) group: Option<String>,
    /// How far the buttons are scrolled across.
    pub(in crate::ui) scroll: ScrollHandle,
}

/// The list of `group` by its button, whose holder it is a child of, their right edges together: the row `active` lit.
pub(in crate::ui) fn list(
    group: &GroupButton,
    active: Option<usize>,
    scroll: &ScrollHandle,
    on: &Listeners<Root>,
) -> impl IntoElement + use<> {
    let rows = (group.panels.iter().enumerate())
        .map(|(i, panel)| row(panel, i, active == Some(i), 8., on).into_any_element())
        .collect();
    let list = AnchoredList::new("panel-group-menu", Side::Roomier, WIDTH, scroll, rows)
        .priority(LIST_PRIORITY)
        .on_mouse_down_out(on.listener(|root: &mut Root, _, _, cx| root.dismiss_popover(cx)));
    // It goes by the left edge of what it is in.
    div().absolute().top_0().right_0().h_full().w(px(WIDTH)).child(list)
}

/// The row of the `at`th panel, with corners of `radius`.
pub(super) fn row(
    panel: &PanelButton,
    at: usize,
    lit: bool,
    radius: f32,
    on: &Listeners<Root>,
) -> impl IntoElement + use<> {
    let id = format!("panel-group-{}-{}", panel.at.plugin, panel.at.id);
    let checked = format!("{id}-open");
    menu_item(("panel-group-row", at), lit, on)
        .debug_selector(move || id)
        .when(at > 0, |b| b.mt(px(2.)))
        .h(px(if touch::on() { TOUCHED_ROW } else { ROW }))
        .py_0()
        .gap(px(10.))
        .rounded(px(radius))
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(FOREGROUND())
        .cursor_pointer()
        .tooltip(tooltip::text(panel.says()))
        .on_click(on.listener(move |root: &mut Root, _, window, cx| root.pick_in_group(at, window, cx)))
        .child(icon(panel.icon, 15., MUTED_FG()))
        .child(div().flex_1().min_w_0().truncate().child(panel.label.clone()))
        .when(panel.lit, |b| {
            b.child(
                div()
                    .debug_selector(move || checked)
                    .flex_none()
                    .child(icon("check", 14., FOREGROUND())),
            )
        })
}

impl Root {
    /// The group whose list is open, as drawn.
    pub(super) fn open_group(&self) -> Option<GroupButton> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let id = live.plugin_views.header.group.as_deref()?;
        let (machine, session) = live.open_session()?;
        (buttons(live, machine, session, &self.panel).into_iter()).find_map(|button| match button {
            HeaderButton::Group(group) if group.id == id => Some(group),
            _ => None,
        })
    }

    /// The button of the group `id`: opens its list (`by_keys`: on its first row), in place of another's, or closes it.
    pub(in crate::ui) fn toggle_panel_group(
        &mut self,
        id: &str,
        by_keys: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.live_mut() else { return };
        let before = live.plugin_views.header.group.replace(id.to_owned());
        if before.as_deref() != Some(id) {
            // What is open, or was just closed by this press, is another's.
            if self.popover == Some(Popover::PanelGroup) {
                self.popover = None;
            }
            self.dismissed = None;
        }
        self.toggle_list(Popover::PanelGroup, by_keys, window, cx);
    }

    /// Closes the list, the focus going back to the button of `group`.
    fn close_panel_group(&mut self, group: &GroupButton, window: &mut Window, cx: &mut Context<Self>) {
        // As an island, it may have its button gathered with the others: read while its list is open.
        let button = if self.gathered(cx) {
            island::MORE.into()
        } else {
            group.stop()
        };
        self.close_popover(cx);
        focus_by_last_input(&self.tabs(cx).stops.get(button, cx), window, cx);
    }

    /// Opens the panel of the `at`th row of the list, which closes. The one open already stays, and gets the keys.
    fn pick_in_group(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut group) = self.open_group().filter(|group| at < group.panels.len()) else {
            return;
        };
        self.close_panel_group(&group, window, cx);
        let panel = group.panels.swap_remove(at).at;
        if matches!(&self.panel, SidePanel::Plugin(open) if *open == panel) {
            self.keys_to_plugin_panel();
        } else {
            self.toggle_plugin_panel(panel, cx);
        }
    }

    /// The keys of the open list: whether `key` was one.
    pub(in crate::ui) fn panel_group_key(
        &mut self,
        key: &str,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(group) = self.open_group() else {
            // Its plugins are gone, and the list with them.
            self.close_popover(cx);
            return false;
        };
        let n = group.panels.len();
        let at = self.lit_list_row(cx).map(|at| at.min(n - 1));
        let to = match key {
            "down" | "up" | "home" | "end" => {
                match gasho_gpui::selectable_list::step_row(at, n, key, gasho_gpui::selectable_list::Ends::Wrap) {
                    Some(to) => to,
                    None => return false,
                }
            }
            "enter" | "space" => {
                if let Some(at) = at {
                    self.pick_in_group(at, window, cx);
                }
                return true;
            }
            "escape" => {
                self.close_panel_group(&group, window, cx);
                return true;
            }
            "tab" => {
                self.close_panel_group(&group, window, cx);
                self.tab_session(shift, window, cx);
                return true;
            }
            _ => return false,
        };
        self.light_list_row(Some(to), cx);
        true
    }
}
