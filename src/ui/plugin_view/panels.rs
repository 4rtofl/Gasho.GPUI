// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The places "sessionPanel" and "worktreeView" (4rtofl/Gasho.GPUI#842), as gasho-web's `plugins/parts.tsx`: the panel
//! beside a session, which a button over the session opens, and the tabs of a worktree after its sessions'.
//!
//! Which of them is open is the screen's own state, as for the panels and the pages of Gasho: `SidePanel::Plugin` and
//! `Route::PluginTab`, which the history goes over. Their views follow it ([`Root::follow_plugin_places`]), whatever
//! changed it: one is opened as its place comes to show, and closed as it no longer does. A place whose plugin is gone,
//! or turned off, is left.
//!
//! What opens them is a list ([`Opener`]) worked out from the plugins, which the buttons and the tabs are drawn from.

use std::collections::BTreeMap;

use gasho_gpui::palette::fold;
use gasho_gpui::plugin::{PartKind, PluginAt};
use gasho_gpui::plugin_views::{Contributed, ViewFor, ViewKey, ViewOpen, contributed, slot, sources};
use gasho_gpui::state::MachineInfo;
use gasho_gpui::worktree;
use gpui::{AnyElement, App, Context, Entity, SharedString, Window, div, prelude::*, px};

use super::super::anim::{GroupHoverExt, HoverColorsExt};
use super::super::dock_panel::Heading;
use super::super::focus_ring;
use super::super::icons::icon;
use super::super::plugin_tree_view::named;
use super::super::session_tabs::{self, TabSort};
use super::super::tab_stops::{Stops, act, round_until};
use super::super::theme::*;
use super::super::{Live, Root, Route, Screen, SidePanel, pages, tooltip, touch, window_controls};
use super::origin::view_for_now;
use super::view::{PluginView, Within, room};
use super::{Views, plugin};

/// The padding of a view in its place (gasho-web's `p-4`).
const PADDING: f32 = 16.;
const NO_PANEL: &str = "このパネルはありません。";
const NO_VIEW: &str = "この画面はありません。";

/// The two places, each showing a view at most.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Panel,
    Tab,
}

impl Kind {
    /// The place's name in gasho-plugin.json `wasm.contributes`.
    fn place(self) -> &'static str {
        match self {
            Self::Panel => "sessionPanel",
            Self::Tab => "worktreeView",
        }
    }

    fn within(self) -> Within {
        Within {
            padding: PADDING,
            // The panel comes after the message box, as the panels of Gasho ([`Root::tab_session`]).
            groups: match self {
                Self::Panel => 2,
                Self::Tab => 0,
            },
        }
    }
}

/// The view a place shows.
struct Placed {
    instance: String,
    at: PluginAt,
    view_for: ViewFor,
}

/// The views of the two places.
#[derive(Default)]
pub(super) struct Places {
    panel: Option<Placed>,
    tab: Option<Placed>,
    /// The panel was opened by the person, or by a view of theirs: the keys go to it as it is drawn.
    focus: bool,
}

impl Places {
    fn of(&self, kind: Kind) -> Option<&Placed> {
        match kind {
            Kind::Panel => self.panel.as_ref(),
            Kind::Tab => self.tab.as_ref(),
        }
    }

    fn of_mut(&mut self, kind: Kind) -> &mut Option<Placed> {
        match kind {
            Kind::Panel => &mut self.panel,
            Kind::Tab => &mut self.tab,
        }
    }

    /// The panel's view: beside the conversation, it is not in [`Root`]'s own drawing, which may be drawn again without
    /// it.
    pub(super) fn is_panel(&self, instance: &str) -> bool {
        self.panel.as_ref().is_some_and(|placed| placed.instance == instance)
    }
}

/// What opens a view of a place: a button over a session, a tab of a worktree.
struct Opener {
    at: PluginAt,
    label: String,
    icon: Option<String>,
}

/// What opens the views of `place` on the working server `machine`: those with a label, by their plugins' names. A view
/// with none is opened by a handler alone.
fn openers(live: &Live, place: &str, machine: &str) -> Vec<Opener> {
    let mut openers: Vec<(String, Opener)> = contributed(&live.machines.plugins, place, true)
        .into_iter()
        .filter_map(|item| {
            let name = fold(plugin(live, &item.plugin)?.name());
            let label = item.contribution.label.clone()?;
            drawn_on(live, &item, machine).then(|| {
                let opener = Opener {
                    at: PluginAt {
                        plugin: item.plugin,
                        id: item.contribution.id,
                        params: BTreeMap::new(),
                    },
                    label,
                    icon: item.contribution.icon,
                };
                (name, opener)
            })
        })
        .collect();
    openers.sort_by(|(a, _), (b, _)| a.cmp(b));
    openers.into_iter().map(|(_, opener)| opener).collect()
}

/// Whether `item` is of `machine`: its daemon part's component is there (one that does not run now has its view say why),
/// or was and is away for a while, or another of its parts draws it.
pub(super) fn drawn_on(live: &Live, item: &Contributed, machine: &str) -> bool {
    let Some(info) = plugin(live, &item.plugin) else {
        return false;
    };
    let by_daemon = match &item.contribution.parts {
        Some(parts) => parts.contains(&PartKind::Daemon),
        None => item.place_part == PartKind::Daemon,
    };
    let away = || {
        let server = live.machines.list.iter().find(|server| server.id == machine);
        server.is_some_and(|server| live.plugin_views.ran.away(info, server))
    };
    (by_daemon && (info.daemon.get(machine).is_some_and(|daemon| daemon.wasm) || away()))
        || !sources(
            info,
            &item.contribution,
            item.place_part,
            true,
            &live.machines.list,
            Some(machine),
        )
        .is_empty()
}

/// The contribution `at` is of, while its plugin is there and enabled.
fn item_at(live: &Live, kind: Kind, at: &PluginAt) -> Option<Contributed> {
    contributed(&live.machines.plugins, kind.place(), true)
        .into_iter()
        .find(|item| item.plugin == at.plugin && item.contribution.id == at.id)
}

/// Whether the worktree is in the sidebar, as gasho-web shows its page.
fn listed(live: &Live, machine: &str, path: &str) -> bool {
    let key = worktree::key(machine, path);
    live.machines.list.worktrees().iter().any(|entry| entry.key == key)
}

fn placed_view(live: &Live, kind: Kind) -> Option<&Entity<PluginView>> {
    let views: &Views = &live.plugin_views;
    views.get(&views.places.of(kind)?.instance)
}

/// The views follow the places.
impl Root {
    /// What the place shows, and what for: none while it is not on the screen.
    fn wanted(&self, kind: Kind) -> Option<(PluginAt, ViewFor)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        match kind {
            Kind::Panel => {
                let SidePanel::Plugin(at) = &self.panel else {
                    return None;
                };
                let (machine, session_id) = self.panel_session()?;
                live.machines.session(machine, session_id)?;
                let view_for = ViewFor::Session {
                    machine: machine.to_owned(),
                    session_id: session_id.to_owned(),
                };
                Some((at.clone(), view_for))
            }
            Kind::Tab => {
                let Route::PluginTab { machine, path, view } = &live.route else {
                    return None;
                };
                let view_for = ViewFor::Worktree {
                    machine: machine.clone(),
                    path: path.clone(),
                };
                listed(live, machine, path).then(|| (view.clone(), view_for))
            }
        }
    }

    /// The screen changed: the views of the two places are those they show now.
    pub(in crate::ui) fn follow_plugin_places(&mut self, cx: &mut Context<Self>) {
        self.tell_plugins_width(cx);
        for kind in [Kind::Panel, Kind::Tab] {
            self.follow_place(kind, cx);
        }
    }

    fn follow_place(&mut self, kind: Kind, cx: &mut Context<Self>) {
        let wanted = self.wanted(kind);
        let Some(live) = self.live_mut() else { return };
        let item = (wanted.as_ref()).and_then(|(at, _)| item_at(live, kind, at));
        // Before gasho-hub told of the plugins, they are not known to be gone.
        let gone = wanted.is_some() && item.is_none() && live.machines.received;
        let wanted = wanted.zip(item);
        let placed = live.plugin_views.places.of(kind);
        match (&wanted, placed) {
            (None, None) if !gone => return,
            (Some(((at, view_for), _)), Some(placed)) if placed.at == *at && placed.view_for == *view_for => return,
            _ => {}
        }
        // The same place, of the same session under the id /clear gave it: its view goes on, with other params.
        let goes_on = (wanted.as_ref().zip(placed)).is_some_and(|(((at, view_for), _), placed)| {
            (&at.plugin, &at.id) == (&placed.at.plugin, &placed.at.id)
                && view_for_now(live, &placed.view_for) == *view_for
        });
        let shown = placed_view(live, kind).filter(|_| goes_on).cloned();
        let before = live.plugin_views.places.of_mut(kind).take();
        if gone {
            self.leave_place(kind, cx);
        }
        if let Some(((at, view_for), item)) = wanted {
            let open = ViewOpen {
                slot: slot(kind.place()).unwrap_or_default().into(),
                view_for: view_for.clone(),
                params: at.params.clone(),
                ..ViewOpen::default()
            };
            if let (Some(view), Some(before)) = (shown, &before)
                && self.move_plugin_view(&view, &item, open.clone(), cx)
            {
                let instance = before.instance.clone();
                if let Some(live) = self.live_mut() {
                    *live.plugin_views.places.of_mut(kind) = Some(Placed { instance, at, view_for });
                }
                return;
            }
            if let Some(view) = self.open_plugin_view(&item, open, cx) {
                let instance = view.update(cx, |view, _| {
                    view.within = kind.within();
                    view.instance.clone()
                });
                if let Some(live) = self.live_mut() {
                    *live.plugin_views.places.of_mut(kind) = Some(Placed { instance, at, view_for });
                }
                // Its room is laid out for it.
                cx.notify();
            }
        }
        if let Some(before) = before {
            self.close_plugin_view(&before.instance, cx);
        }
    }

    /// The plugin of what the place shows is gone, or turned off: the panel closes, and the worktree goes to another of
    /// its screens.
    fn leave_place(&mut self, kind: Kind, cx: &mut Context<Self>) {
        match kind {
            Kind::Panel => self.close_panel(cx),
            Kind::Tab => {
                let Some(Route::PluginTab { machine, path, .. }) = self.live_mut().map(|live| &live.route) else {
                    return;
                };
                let key = worktree::key(machine, path);
                self.replacing(cx, |this, cx| this.open_worktree(&key, cx));
            }
        }
    }

    /// The panel that goes on beside another session, on the working server `machine`: the one its own button opens there
    /// too. One opened with arguments was of the session before; and a narrow window, which it covers, shows the session.
    pub(in crate::ui) fn plugin_panel_carried_to(&self, machine: &str) -> Option<SidePanel> {
        let (Screen::Connected(live), SidePanel::Plugin(at)) = (&self.screen, &self.panel) else {
            return None;
        };
        let opens = |opener: &Opener| opener.at == *at;
        (!self.sidebar.narrow && openers(live, Kind::Panel.place(), machine).iter().any(opens))
            .then(|| self.panel.clone())
    }
}

/// The panel opened and closed.
impl Root {
    /// The button over the session: opens its panel, or closes it.
    fn toggle_plugin_panel(&mut self, at: PluginAt, cx: &mut Context<Self>) {
        if matches!(&self.panel, SidePanel::Plugin(open) if *open == at) {
            self.close_panel(cx);
        } else if self.panel == SidePanel::None {
            self.show_plugin_panel(at, cx);
        } else {
            // As gasho-web's: one already open is swapped, not stacked in the history.
            self.replacing(cx, |this, cx| this.show_plugin_panel(at, cx));
        }
    }

    fn show_plugin_panel(&mut self, at: PluginAt, cx: &mut Context<Self>) {
        self.open_panel(SidePanel::Plugin(at), cx);
        if let Some(live) = self.live_mut() {
            live.plugin_views.places.focus = true;
        }
        cx.notify();
    }

    /// [`Root`] is being drawn: the keys go to the panel just opened, for Esc to close it.
    pub(in crate::ui) fn focus_plugin_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        if !std::mem::take(&mut live.plugin_views.places.focus) {
            return;
        }
        if let Some(view) = placed_view(live, Kind::Panel) {
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
        }
    }

    /// Esc in the panel closes it: whether it did. In a narrow window, which it covers, from anywhere.
    pub(super) fn escape_plugin_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let (Screen::Connected(live), SidePanel::Plugin(_)) = (&self.screen, &self.panel) else {
            return false;
        };
        let keyed = placed_view(live, Kind::Panel).is_some_and(|view| view.read(cx).focused(window, cx));
        // What is open over the screen closes first.
        if self.keys_owned() || !(keyed || self.panel_alone()) {
            return false;
        }
        self.close_panel(cx);
        true
    }

    /// Tab (Shift+Tab `back`) goes round what is in the panel while it covers a narrow window: whether it did.
    pub(in crate::ui) fn tab_plugin_panel(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let (Screen::Connected(live), SidePanel::Plugin(_)) = (&self.screen, &self.panel) else {
            return false;
        };
        let Some(view) = placed_view(live, Kind::Panel).filter(|_| self.panel_alone() && !self.keys_owned()) else {
            return false;
        };
        round_until(back, window, cx, |window, cx| {
            let view = view.read(cx);
            view.focused(window, cx) && !view.focus.is_focused(window)
        });
        focus_ring::moved_by_key(window, cx);
        self.reveal_in_plugin_view(window, cx);
        true
    }
}

/// Where a view's handler goes (`screen.rs`).
impl Root {
    /// `open-panel` and `replace-panel` of a view of a session: the panel `id` of its plugin beside that session.
    pub(super) fn open_asked_panel(
        &mut self,
        from: &ViewKey,
        id: String,
        params: BTreeMap<String, String>,
        replace: bool,
        cx: &mut Context<Self>,
    ) {
        let ViewFor::Session { machine, session_id } = &from.view_for else {
            return;
        };
        let plugin = from.plugin.clone();
        let at = PluginAt { plugin, id, params };
        if !self.has_place(Kind::Panel, &at) {
            self.plugin_toast(NO_PANEL.into(), cx);
            return;
        }
        let left = self.place();
        // The session and its panel are one place.
        self.replacing(cx, |this, cx| {
            if this.panel_session() != Some((machine.as_str(), session_id.as_str())) {
                this.open_session(machine, session_id, cx);
            }
            this.show_plugin_panel(at, cx);
        });
        if !replace {
            self.passed(left);
        }
    }

    /// `close-panel` of a view of a session: the panel of its plugin beside that session.
    pub(super) fn close_asked_panel(&mut self, from: &ViewKey, cx: &mut Context<Self>) {
        let ViewFor::Session { machine, session_id } = &from.view_for else {
            return;
        };
        let its = matches!(&self.panel, SidePanel::Plugin(at) if at.plugin == from.plugin);
        if its && self.panel_session() == Some((machine.as_str(), session_id.as_str())) {
            self.close_panel(cx);
        }
    }

    /// `open-worktree-view`: the view `at` of the worktree, whether it has a session or not.
    pub(super) fn open_asked_tab(&mut self, machine: String, path: String, at: PluginAt, cx: &mut Context<Self>) {
        if self.has_place(Kind::Tab, &at) {
            let tab = Route::PluginTab {
                machine,
                path,
                view: at,
            };
            self.go(tab, cx);
        } else {
            self.plugin_toast(NO_VIEW.into(), cx);
        }
    }

    fn has_place(&self, kind: Kind, at: &PluginAt) -> bool {
        matches!(&self.screen, Screen::Connected(live) if item_at(live, kind, at).is_some())
    }
}

/// The buttons over a session of `machine` that open the plugins' panels, after the rest of its header; `panel` is the
/// one open.
pub(in crate::ui) fn buttons(
    live: &Live,
    machine: &MachineInfo,
    panel: &SidePanel,
    stops: &Stops,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    // As what the session is in beside them: on a device used by touch, one longer than the window is cut at its edge.
    let cut = touch::on();
    let button = |opener: Opener| {
        let Opener { at, label, icon: name } = opener;
        let lit = matches!(panel, SidePanel::Plugin(open) if open.plugin == at.plugin && open.id == at.id);
        let id = SharedString::from(format!("meta-plugin-{}-{}", at.plugin, at.id));
        let color = if lit { FOREGROUND() } else { MUTED_FG() };
        let mark = name
            .as_deref()
            .and_then(named)
            .map(|name| icon(name, 14., color).group_hover_now(id.clone(), |icon| icon.text_color(FOREGROUND())));
        let control = div()
            .id(id.clone())
            .debug_selector({
                let id = id.clone();
                move || id.to_string()
            })
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .when(lit, |b| b.text_color(FOREGROUND()))
            .hover_group(id.clone())
            .hover_now(|b| b.text_color(FOREGROUND()).underline())
            .children(mark)
            .map(|b| {
                if cut {
                    b.max_w_full().child(div().min_w_0().truncate().child(label))
                } else {
                    b.child(label)
                }
            });
        let press = act(cx, move |this, _, cx| this.toggle_plugin_panel(at.clone(), cx));
        stops.stop(id, cx).button(control, Some(press)).into_any_element()
    };
    openers(live, Kind::Panel.place(), &machine.id)
        .into_iter()
        .map(button)
        .collect()
}

/// The plugins' tabs of the open worktree, after a line; none when there are none. `before`: how much is before them in
/// the row, which the one open is scrolled into view in.
pub(in crate::ui) fn tabs(live: &Live, sort: &TabSort, before: usize, cx: &Context<Root>) -> Vec<AnyElement> {
    let (machine, path, open) = match &live.route {
        Route::PluginTab { machine, path, view } => (machine, path, Some(view)),
        Route::Worktree { machine, path } => (machine, path, None),
        _ => match live.open_session() {
            Some((machine, session)) => {
                let path = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
                (&machine.id, path, None)
            }
            None => return Vec::new(),
        },
    };
    let openers = openers(live, Kind::Tab.place(), machine);
    if openers.is_empty() {
        return Vec::new();
    }
    // `before:my-2 before:mr-1 before:w-px before:bg-border`.
    let line = div().flex_none().w(px(1.)).h(px(20.)).mr_1().bg(border());
    let tab = |(i, opener): (usize, Opener)| {
        let Opener { at, label, icon: name } = opener;
        // As gasho-web's: the same view, with every argument the tab has.
        let lit = open.is_some_and(|open| {
            open.plugin == at.plugin && open.id == at.id && at.params.iter().all(|(k, v)| open.params.get(k) == Some(v))
        });
        let id = SharedString::from(format!("tab-plugin-{}-{}", at.plugin, at.id));
        if lit {
            sort.opened((machine.clone(), id.to_string()), before + 1 + i);
        }
        let color = if lit { FOREGROUND() } else { MUTED_FG() };
        let mark = name
            .as_deref()
            .and_then(named)
            .map(|name| icon(name, 14., color).group_hover_now(id.clone(), |icon| icon.text_color(FOREGROUND())));
        let control = div()
            .id(id.clone())
            .debug_selector({
                let id = id.clone();
                move || id.to_string()
            })
            .relative()
            .flex_none()
            .h(px(36.))
            .max_w(px(224.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .tw_text_xs()
            .text_color(color)
            .cursor_pointer()
            .tooltip(tooltip::text(label.clone()))
            .hover_group(id.clone())
            .hover_now(|b| b.text_color(FOREGROUND()))
            .children(mark)
            .child(div().min_w_0().truncate().child(label))
            .when(lit, |b| {
                b.child(
                    div()
                        .absolute()
                        .left(px(6.))
                        .right(px(6.))
                        .bottom_0()
                        .h(px(2.))
                        .rounded_full()
                        .bg(FOREGROUND()),
                )
            });
        let to = Route::PluginTab {
            machine: machine.clone(),
            path: path.clone(),
            view: at,
        };
        let press = act(cx, move |this, _, cx| {
            if !lit {
                this.go(to.clone(), cx);
            }
        });
        (sort.stop(id, cx).button(control, Some(press)).button_outline()).into_any_element()
    };
    let tabs = openers.into_iter().enumerate().map(tab);
    std::iter::once(line.into_any_element()).chain(tabs).collect()
}

/// The heading of the panel `at`.
pub(in crate::ui) fn heading(root: &Root, at: &PluginAt) -> Heading {
    let title = match &root.screen {
        Screen::Connected(live) => item_at(live, Kind::Panel, at)
            .and_then(|item| item.contribution.label)
            .or_else(|| plugin(live, &at.plugin).map(|info| info.name().to_owned())),
        _ => None,
    };
    Heading {
        title: title.unwrap_or_else(|| at.plugin.clone()).into(),
        subtitle: None,
        actions: Vec::new(),
    }
}

/// The panel `at` beside the session, or, `alone`, in its place, with its heading in the top bar.
pub(in crate::ui) fn panel(root: &Root, at: &PluginAt, alone: bool, cx: &Context<Root>) -> AnyElement {
    div()
        .size_full()
        .flex()
        .flex_col()
        .when(!alone, |b| b.child(heading(root, at).beside(cx)))
        .children(rooms(root, Kind::Panel, cx))
        .into_any_element()
}

/// The page of a worktree on a plugin's tab: the tabs, and the plugin's view under them.
pub(in crate::ui) fn tab_page(root: &Root, live: &Live, machine: &str, path: &str, cx: &Context<Root>) -> AnyElement {
    let (tabs, popover, layers, narrow) = (&root.tab_sort, root.popover, root.parts.layers(), root.sidebar.narrow);
    let banner = root.outside_banner_for(live, machine, path);
    let server = (live.machines.list.iter()).find(|m| m.id == machine && listed(live, machine, path));
    let Some(server) = server else {
        // It says the worktree is not in the sidebar.
        return pages::render_worktree(live, machine, None, tabs, popover, banner, layers, narrow, cx)
            .into_any_element();
    };
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .when_some(banner, |b, banner| {
            b.child(session_tabs::render_outside_banner(
                banner,
                window_controls::shown(),
                cx,
            ))
        })
        .child(session_tabs::render_worktree_tabs(
            live, server, tabs, popover, layers, narrow, cx,
        ))
        .children(rooms(root, Kind::Tab, cx))
        .into_any_element()
}

/// The room of the view the place shows, taking what is left of a column.
fn rooms(root: &Root, kind: Kind, cx: &App) -> Option<impl IntoElement + use<>> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    Some(room(placed_view(live, kind)?, cx).flex_1().min_h_0().w_full())
}
