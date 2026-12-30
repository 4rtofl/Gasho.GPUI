// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of plugins of plugin API 2 in Gasho Canary, the panel beside one, and the view of a plugin's settings in
//! its detail (4rtofl/Gasho.GPUI#843), as gasho-web's `plugins/hub-views.tsx` and `plugins/parts.tsx`. They belong to no
//! working server: the hub part draws them, or the daemon part, on the working server picked or on each
//! (`machines`).
//!
//! What is open is told by the screen alone: the route ([`PagePlace`]) and the dialog. The views follow it
//! ([`Root::sync_plugin_pages`]): opened as it comes to them, closed as it leaves them. [`Root`] keeps the room of a page
//! and of its panel, and the views' layer ([`super::Layer`]) draws in it what the page is, scrolled as one.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};

use gasho_gpui::i18n;
use gasho_gpui::plugin::Layout;
use gasho_gpui::plugin_views::{self, Contributed, DrawnOn, PagePanel, PagePlace, ViewFor, ViewKey, ViewOpen};
use gpui::{
    AnyElement, App, Bounds, Context, Div, Entity, FocusHandle, FontWeight, ScrollHandle, SharedString, WeakEntity,
    Window, canvas, div, point, prelude::*, px, size,
};

use super::super::dialogs::{Dialog, OverDetail, PluginButtonAsk};
use super::super::dock_panel::{Heading, overlay_shadow};
use super::super::input::TextInput;
use super::super::parts::{Spot, drawn_at};
use super::super::plugin_tree_view::{self, named};
use super::super::scrollbar::ScrollbarsExt;
use super::super::select::{SelectOption, select};
use super::super::sidebar::TopBar;
use super::super::sidebar::items::Item;
use super::super::tab_stops::Stops;
use super::super::theme::*;
use super::super::touch::ScrollsDown as _;
use super::super::{Command, Live, Root, Route, Screen, resize_edge, trial, window_controls};
use super::head::{self, Head, Look};
use super::view::{PluginView, SETTINGS, fitted};
use super::{Views, plugin};

/// How wide a page's content goes (gasho-web's `max-w-5xl`).
const PAGE_WIDTH: f32 = 1024.;
/// The margins of a page, and those in a narrow window.
const MARGIN: f32 = 24.;
const NARROW_MARGIN: f32 = 16.;
/// The width of the select of the working server.
const PICKER: f32 = 220.;

/// The places of this file, each of which shows one thing at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum At {
    Page,
    Panel,
    /// In a plugin's detail.
    Settings,
    /// A tile of the home, by its id ([`super::tiles`]).
    Tile(&'static str),
}

impl At {
    /// Those there is one of.
    const ALL: [Self; 3] = [Self::Page, Self::Panel, Self::Settings];

    /// Its key in gasho-plugin.json `wasm.contributes`.
    fn place(self) -> &'static str {
        match self {
            Self::Page => "page",
            Self::Panel => "pagePanel",
            Self::Settings => SETTINGS,
            Self::Tile(_) => "homeTile",
        }
    }

    /// What its elements are known by.
    fn id(self) -> &'static str {
        match self {
            Self::Page => "plugin-page",
            Self::Panel => "plugin-page-panel",
            Self::Settings => "plugin-settings-view",
            Self::Tile(id) => id,
        }
    }

    /// What it says of a contribution the plugin has not.
    fn none(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Page => "plugins-no-page",
            Self::Panel => "plugins-no-panel",
            Self::Settings => "plugins-no-settings",
            Self::Tile(_) => "plugins-no-tile",
        })
    }
}

/// What is open at a place.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Of {
    pub(super) plugin: String,
    /// The contribution's id; none for every one of the place.
    pub(super) id: Option<String>,
    pub(super) params: BTreeMap<String, String>,
}

/// A view of a place: a contribution, on a working server for the daemon part's.
#[derive(Clone, Debug, PartialEq)]
struct One {
    item: Contributed,
    machine: Option<String>,
    /// The working server's name, over its view where each has one.
    heading: Option<String>,
}

impl One {
    fn view_for(&self) -> ViewFor {
        match &self.machine {
            Some(machine) => ViewFor::On {
                machine: machine.clone(),
            },
            None => ViewFor::Gasho,
        }
    }
}

/// What a place shows, as the plugins and the working servers stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Plan {
    title: String,
    views: Vec<One>,
    /// The working servers to pick from, by id and name, while there are several, and the one shown.
    machines: Vec<(String, String)>,
    shown: Option<String>,
    /// Why there is nothing to show.
    pub(super) why: Option<String>,
}

/// A place with something open, and its views.
pub(super) struct Placed {
    of: Of,
    pub(super) plan: Plan,
    /// The working server the person picked, which is shown whenever it is there.
    picked: Option<String>,
    /// The views of the plan, in its order, each with what is over it.
    pub(super) views: Vec<(Option<SharedString>, Entity<PluginView>)>,
    /// Where [`Root`] keeps its room, and what scrolls it there.
    spot: Spot,
    scroll: ScrollHandle,
    pub(super) stops: Stops,
}

impl Placed {
    fn new(of: Of) -> Self {
        Self {
            of,
            plan: Plan::default(),
            picked: None,
            views: Vec::new(),
            spot: Spot::default(),
            scroll: ScrollHandle::new(),
            stops: Stops::default(),
        }
    }

    /// `of`, open in the place of `before`: of the same working server, when it is the same page with other params.
    fn after(before: Option<Self>, of: Of) -> Self {
        let same = before.filter(|placed| placed.of.plugin == of.plugin && placed.of.id == of.id);
        let mut placed = Self::new(of);
        if let Some(before) = same {
            placed.picked = before.picked;
            placed.plan.shown = before.plan.shown;
        }
        placed
    }

    /// The working servers to show, the first of them that is there: the one the person picked, and then the one shown.
    fn stays(&self) -> [Option<&str>; 2] {
        [self.picked.as_deref(), self.plan.shown.as_deref()]
    }

    /// Whether the select of the working server is drawn.
    pub(super) fn picks(&self) -> bool {
        self.plan.machines.len() > 1
    }

    /// Whether it is a page as wide as the screen (gasho-plugin.json `layout` "full").
    fn full(&self) -> bool {
        (self.plan.views.first()).is_some_and(|one| one.item.contribution.layout == Some(Layout::Full))
    }

    /// The view that heads it, if it is one's alone: not one of those on each working server.
    pub(super) fn heading(&self, look: Look, cx: &App) -> Option<Head> {
        Head::of(self.alone()?, look, cx)
    }

    /// What heads it as a page, in the bar over it, where the bar goes on over the panel beside it too, to the window's
    /// buttons ([`window_controls`]): [`render`] then draws it, and not the page's room ([`in_rooms`]).
    fn bar_over_panel(&self, narrow: bool, cx: &App) -> Option<Head> {
        (window_controls::shown() && !narrow && self.full()).then(|| self.heading(Look::Bar, cx))?
    }

    /// Its view, if there is one alone, and not one on each working server.
    fn alone(&self) -> Option<&Entity<PluginView>> {
        match self.views.as_slice() {
            [(None, view)] => Some(view),
            _ => None,
        }
    }

    /// Whether its views have nothing to show now, and are not only on their way.
    fn empty(&self, cx: &App) -> bool {
        !self.picks() && self.views.iter().all(|(_, view)| view.read(cx).nothing())
    }

    /// The select of the working server, the views and what is over them, or why there are none.
    pub(super) fn body(&self, at: At, root: &WeakEntity<Root>, cx: &App) -> Div {
        let of_alone = |is: fn(&PluginView) -> bool| self.alone().is_some_and(|view| is(view.read(cx)));
        let (fills, edges) = (of_alone(PluginView::fills), of_alone(PluginView::edges));
        let picker = self.picks().then(|| {
            let options = (self.plan.machines.iter())
                .map(|(_, name)| SelectOption::new(name.clone()))
                .collect();
            let picked = (self.plan.machines.iter()).position(|(id, _)| Some(id) == self.plan.shown.as_ref());
            let root = root.clone();
            let pick = move |i: usize, _: &mut Window, cx: &mut App| {
                root.update(cx, |root, cx| root.pick_page_machine(at, i, cx)).ok();
            };
            div()
                .flex_none()
                .when(edges, |b| b.px_4().pt_4())
                .flex()
                .items_center()
                .gap_2()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(div().flex_none().child("working server"))
                .child(div().flex_1().min_w_0().max_w(px(PICKER)).child(select(
                    format!("plugin-machine-{}", at.id()),
                    self.stops.get("machine", cx),
                    options,
                    picked,
                    Some(Rc::new(pick)),
                )))
        });
        // One with nothing in it leaves no name over it.
        let there = (self.views.iter()).filter(|(heading, view)| heading.is_none() || !view.read(cx).nothing());
        let views = there.map(|(heading, view)| {
            div()
                .w_full()
                .when(fills, |b| b.flex_1().min_h_0())
                .flex()
                .flex_col()
                .gap_2()
                .children(heading.clone().map(|name| {
                    div()
                        .debug_selector(|| format!("{}-on-{name}", at.id()))
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(MUTED_FG())
                        .child(name)
                }))
                .child(fitted(view, cx))
        });
        let why = (self.plan.why.clone()).map(|why| div().tw_text_sm().text_color(MUTED_FG()).child(why));
        div()
            .w_full()
            .when(fills, |b| b.flex_1().min_h_0())
            .flex()
            .flex_col()
            .gap_4()
            .children(picker)
            .children(views)
            .children(why)
    }
}

/// What the pages, their panels, the plugins' settings and the tiles of the home have open.
#[derive(Default)]
pub(super) struct Pages {
    page: Option<Placed>,
    panel: Option<Placed>,
    settings: Option<Placed>,
    /// What was pressed in a plugin's detail, which has the keys back from what that asked.
    back: Option<FocusHandle>,
    /// The tiles by their ids, while the home is on the screen; and those that had nothing in them last, which are not
    /// there until something is ([`super::tiles`]).
    pub(super) tiles: BTreeMap<&'static str, Option<Placed>>,
    pub(super) blank: BTreeSet<&'static str>,
}

impl Pages {
    pub(super) fn at(&self, at: At) -> Option<&Placed> {
        match at {
            At::Page => self.page.as_ref(),
            At::Panel => self.panel.as_ref(),
            At::Settings => self.settings.as_ref(),
            At::Tile(id) => self.tiles.get(id)?.as_ref(),
        }
    }

    /// Whether the name of its working server is over `view`, while there is something in it.
    pub(super) fn names(&self, view: &Entity<PluginView>) -> bool {
        (At::ALL.into_iter().filter_map(|at| self.at(at)))
            .any(|placed| (placed.views.iter()).any(|(heading, of)| heading.is_some() && of == view))
    }

    /// Whether `view` is on the screen in a page, its panel or a tile.
    pub(super) fn shows(&self, view: &Entity<PluginView>) -> bool {
        let rooms = [&self.page, &self.panel].into_iter().flatten();
        (rooms.filter(|placed| placed.spot.get().is_some()))
            .chain(self.tiles.values().flatten())
            .any(|placed| placed.views.iter().any(|(_, of)| of == view))
    }

    fn slot(&mut self, at: At) -> &mut Option<Placed> {
        match at {
            At::Page => &mut self.page,
            At::Panel => &mut self.panel,
            At::Settings => &mut self.settings,
            At::Tile(id) => self.tiles.entry(id).or_default(),
        }
    }

    /// Whether the select of a working server has the focus.
    pub(super) fn focused(&self, window: &Window) -> bool {
        At::ALL
            .into_iter()
            .filter_map(|at| self.at(at))
            .chain(self.tiles.values().flatten())
            .any(|placed| placed.picks() && placed.stops.focused(window))
    }

    pub(super) fn forget_rooms(&self) {
        for placed in At::ALL.into_iter().filter_map(|at| self.at(at)) {
            placed.spot.forget();
        }
    }
}

/// What is open at `at`, as the screen says.
fn open_at(live: &Live, at: At, cx: &App) -> Option<Of> {
    if let At::Tile(id) = at {
        return super::tiles::open_at(live, id);
    }
    let detail = live.dialog(cx).and_then(detail_in);
    match (at, &live.route, detail) {
        (At::Page, Route::Plugin(place), _) => Some(Of {
            plugin: place.plugin.clone(),
            id: Some(place.page.clone()),
            params: place.params.clone(),
        }),
        (At::Panel, Route::Plugin(place), _) => place.panel.as_ref().map(|panel| Of {
            plugin: place.plugin.clone(),
            id: Some(panel.id.clone()),
            params: panel.params.clone(),
        }),
        (At::Settings, _, Some(id)) => {
            let has = plugin(live, id).is_some_and(|info| {
                !plugin_views::contributed(std::slice::from_ref(info), at.place(), true).is_empty()
            });
            has.then(|| Of {
                plugin: id.to_owned(),
                id: None,
                params: BTreeMap::new(),
            })
        }
        _ => None,
    }
}

/// What `at` shows of `of`, on the first of the working servers `stays` that is there, else on the first there is.
fn plan(live: &Live, at: At, of: &Of, stays: [Option<&str>; 2]) -> Plan {
    let info = plugin(live, &of.plugin);
    let name = info.map_or(of.plugin.as_str(), |info| info.name());
    let none = |why: String| Plan {
        title: name.to_owned(),
        why: Some(why),
        ..Plan::default()
    };
    let Some(info) = info else {
        return none(i18n::text("plugins-not-on-server").into());
    };
    if !info.enabled {
        return none(i18n::text_with("plugins-part-disabled", [("name", name.into())]));
    }
    let mut items = plugin_views::contributed(std::slice::from_ref(info), at.place(), true);
    items.retain(|item| of.id.as_ref().is_none_or(|id| *id == item.contribution.id));
    let Some(first) = items.first() else {
        return none(at.none().into());
    };
    let list = &live.machines.list;
    let ran = &live.plugin_views.ran;
    let away = |id: &str| (list.iter().find(|m| m.id == id)).is_some_and(|m| ran.away(info, m));
    let name_of = |id: &str| (list.iter().find(|m| m.id == id)).map_or_else(|| id.to_owned(), |m| m.name.clone());
    let mut plan = Plan {
        title: first.contribution.label.clone().unwrap_or_else(|| name.to_owned()),
        ..Plan::default()
    };
    for item in items {
        match plugin_views::drawn_on(info, &item.contribution, item.place_part, list, ran) {
            DrawnOn::Once => plan.views.push(One {
                item,
                machine: None,
                heading: None,
            }),
            DrawnOn::Machines { machines, each: true } => {
                plan.views.extend(machines.into_iter().map(|machine| One {
                    item: item.clone(),
                    heading: Some(name_of(&machine)),
                    machine: Some(machine),
                }));
            }
            DrawnOn::Machines { machines, each: false } => {
                let there = |stays: &str| machines.iter().find(|id| *id == stays);
                let machine = (stays.into_iter().flatten().find_map(there))
                    .or(machines.iter().find(|id| !away(id)))
                    .or(machines.first())
                    .cloned();
                plan.shown.clone_from(&machine);
                plan.machines = (machines.into_iter())
                    .map(|id| {
                        let name = name_of(&id);
                        (id, name)
                    })
                    .collect();
                plan.views.push(One {
                    item,
                    machine,
                    heading: None,
                });
            }
        }
    }
    plan
}

/// The views follow what the screen has open.
impl Root {
    /// [`Root`] is being drawn: the views of what the screen no longer has open are closed once it is, and those of what
    /// it has opened.
    pub(in crate::ui) fn follow_plugin_pages(&self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if At::ALL.into_iter().any(|at| stale(live, at, cx)) {
            let root = cx.weak_entity();
            cx.defer(move |cx| {
                root.update(cx, |root, cx| root.sync_plugin_pages(cx)).ok();
            });
        }
    }

    /// Opens the views of the page, the panel and the settings that the screen has open, and closes those of what it
    /// has not.
    pub(super) fn sync_plugin_pages(&mut self, cx: &mut Context<Self>) {
        self.sync_plugin_places(At::ALL, cx);
    }

    /// So it does for `places`.
    pub(super) fn sync_plugin_places(&mut self, places: impl IntoIterator<Item = At>, cx: &mut Context<Self>) {
        let mut changed = false;
        for at in places {
            let Some(live) = self.live_mut() else { return };
            if stale(live, at, cx) {
                self.sync_plugin_place(at, cx);
                changed = true;
            }
        }
        if changed {
            self.place_plugin_pages(cx);
            self.redraw_plugin_layer(cx);
            cx.notify();
        }
    }

    /// How the page and its panel hold their views, as wide as the window is: one alone may be as high as they are, and
    /// goes to the edges of a page of the layout "full" where it has the margins itself.
    pub(super) fn place_plugin_pages(&mut self, cx: &mut Context<Self>) {
        let margin = margin(self.sidebar.narrow);
        let Some(live) = self.live_mut() else { return };
        for at in [At::Page, At::Panel] {
            let Some(placed) = live.plugin_views.pages.at(at) else {
                continue;
            };
            let full = at == At::Page && placed.full();
            if let Some(view) = placed.alone() {
                let placed = plugin_tree_view::Placed {
                    high: true,
                    edged: full.then_some(margin),
                };
                view.update(cx, |view, cx| view.placed_as(placed, cx));
            }
        }
    }

    fn sync_plugin_place(&mut self, at: At, cx: &mut Context<Self>) {
        let home = self.home.read(cx).scroll.clone();
        let Some(live) = self.live_mut() else { return };
        let before = live.plugin_views.pages.slot(at).take();
        let old: Vec<_> = (before.iter().flat_map(|placed| &placed.views))
            .map(|(_, view)| view.clone())
            .collect();
        let mut kept: Vec<Entity<PluginView>> = Vec::new();
        if let Some(of) = open_at(live, at, cx) {
            // The same place with other params goes on, but for one of the first parts, which is made anew.
            let goes_on = |placed: &Placed| {
                (&placed.of.plugin, &placed.of.id) == (&of.plugin, &of.id)
                    && old.iter().any(|view| view.read(cx).goes_on())
            };
            let mut placed = match before {
                Some(placed) if placed.of == of || goes_on(&placed) => Placed { of, ..placed },
                before => Placed::after(before, of),
            };
            if matches!(at, At::Tile(_)) {
                placed.scroll = home;
            }
            placed.plan = plan(live, at, &placed.of, placed.stays());
            placed.views.clear();
            for one in &placed.plan.views {
                // Changed in its plugin's new version, it is another view.
                let changed = old.iter().find(|view| {
                    let view = view.read(cx);
                    view.item != one.item
                        && view.item.contribution.id == one.item.contribution.id
                        && view.open.view_for == one.view_for()
                });
                if let Some(view) = changed {
                    self.close_plugin_view(&view.read(cx).instance.clone(), cx);
                }
                let open = ViewOpen {
                    slot: plugin_views::slot(at.place()).unwrap_or_default().into(),
                    view_for: one.view_for(),
                    params: placed.of.params.clone(),
                    ..ViewOpen::default()
                };
                let shown = (old.iter())
                    .find(|view| view.read(cx).item == one.item && view.read(cx).open.view_for == one.view_for());
                if let Some(view) = shown {
                    self.move_plugin_view(view, &one.item, open.clone(), cx);
                }
                let Some(view) = self.open_plugin_view(&one.item, open, cx) else {
                    continue;
                };
                // Scrolled with what is around it.
                view.update(cx, |view, _| {
                    view.scroll_with(&placed.scroll);
                    view.headed = one.heading.is_none() && at != At::Settings;
                });
                kept.push(view.clone());
                placed.views.push((one.heading.clone().map(Into::into), view));
            }
            if let Some(live) = self.live_mut() {
                *live.plugin_views.pages.slot(at) = Some(placed);
            }
        } else if at == At::Panel {
            self.panel_edge.cancel();
        }
        for view in old.iter().filter(|view| !kept.contains(view)) {
            self.close_plugin_view(&view.read(cx).instance.clone(), cx);
        }
    }

    /// The plugins or the working servers changed: the page open of a plugin turned off, or gone, closes, and the views
    /// of the rest follow.
    pub(super) fn plugin_pages_changed(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        // One gone back to, whose plugin was gone already, says so.
        let gone = (live.plugin_views.pages.page.as_ref())
            .filter(|placed| placed.plan.why.is_none() && open_at(live, At::Page, cx).as_ref() == Some(&placed.of))
            .is_some_and(|placed| plan(live, At::Page, &placed.of, [None; 2]).why.is_some());
        if gone {
            self.replacing(cx, |root, cx| root.go(Route::Home, cx));
        }
        self.sync_plugin_pages(cx);
    }

    /// The working server `i` of those offered at `at` is picked.
    fn pick_page_machine(&mut self, at: At, i: usize, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(placed) = live.plugin_views.pages.slot(at) else {
            return;
        };
        if let Some((id, _)) = placed.plan.machines.get(i) {
            placed.picked = Some(id.clone());
            self.sync_plugin_places([at], cx);
        }
    }
}

/// Whether what is kept of `at` is not what the screen has open there, as the plugins and the working servers stand.
fn stale(live: &Live, at: At, cx: &App) -> bool {
    match (open_at(live, at, cx), live.plugin_views.pages.at(at)) {
        (None, None) => false,
        (Some(of), Some(placed)) if placed.of == of => plan(live, at, &of, placed.stays()) != placed.plan,
        _ => true,
    }
}

/// Going among them.
impl Root {
    /// The page `page` of `plugin`, opened with `params`, as a view asks (`open-page`).
    pub(super) fn open_plugin_page(
        &mut self,
        plugin: &str,
        page: String,
        params: BTreeMap<String, String>,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.live_mut() else { return };
        // Asked for in the detail of a plugin, over the screen.
        live.overlay
            .as_mut(cx)
            .dialog
            .take_if(|dialog| detail_in(dialog).is_some());
        if live.has_chat() && plugin == gasho_gpui::just_chat::JustChat::ID {
            self.open_chat(cx);
            return;
        }
        let place = PagePlace {
            plugin: plugin.to_owned(),
            page,
            params,
            panel: None,
        };
        self.go(Route::Plugin(place), cx);
        // The view that asked is not drawn again once it is left.
        self.sync_plugin_pages(cx);
    }

    /// The panel `id` opens beside the page open, which `from` is on. It takes the place of the one open there among those
    /// gone through; with none open, that of the page alone with `replace`, and else it is a step to go back.
    pub(super) fn open_page_panel(
        &mut self,
        from: &ViewKey,
        id: String,
        params: BTreeMap<String, String>,
        replace: bool,
        cx: &mut Context<Self>,
    ) {
        let panel = Some(PagePanel { id, params });
        let beside = self.page_open().is_some_and(|place| place.panel.is_some());
        self.show_page_panel(from, panel, replace || beside, cx);
    }

    /// The way back leads to the panel `id` beside the page open, which `from` is on: a step to go back from, whatever is
    /// open there (gasho-web's `returnTo`).
    pub(super) fn return_to_page_panel(
        &mut self,
        from: &ViewKey,
        id: String,
        params: BTreeMap<String, String>,
        cx: &mut Context<Self>,
    ) {
        self.show_page_panel(from, Some(PagePanel { id, params }), false, cx);
    }

    /// The panel beside the page that `from` is on closes, as it asks.
    pub(super) fn close_page_panel_of(&mut self, from: &ViewKey, cx: &mut Context<Self>) {
        self.show_page_panel(from, None, true, cx);
    }

    /// The panel beside the page that `from` is on closes, as the person pressed what leads to it: a step to go back.
    pub(super) fn leave_page_panel(&mut self, from: &ViewKey, cx: &mut Context<Self>) {
        self.show_page_panel(from, None, false, cx);
    }

    fn show_page_panel(&mut self, from: &ViewKey, panel: Option<PagePanel>, replace: bool, cx: &mut Context<Self>) {
        let Some(Route::Plugin(place)) = self.live_mut().map(|live| &live.route) else {
            return;
        };
        if place.plugin != from.plugin {
            return;
        }
        let to = Route::Plugin(PagePlace { panel, ..place.clone() });
        if replace {
            self.replacing(cx, |root, cx| root.go(to, cx));
        } else {
            self.go(to, cx);
        }
        self.sync_plugin_pages(cx);
    }

    /// Closes the panel beside the page open: whether one was.
    pub(super) fn close_page_panel(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(place) = self.page_open().filter(|place| place.panel.is_some()).cloned() else {
            return false;
        };
        let to = Route::Plugin(PagePlace { panel: None, ..place });
        self.replacing(cx, |root, cx| root.go(to, cx));
        self.sync_plugin_pages(cx);
        true
    }

    /// In a narrow window, whose panel is drawn in the page's place, what takes the keys of a control of the page: the
    /// panel, for Esc and Tab to go on in it.
    pub(super) fn panel_over_focused(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        if !self.sidebar.narrow || self.page_open()?.panel.is_none() {
            return None;
        }
        let pages = &self.plugin_views()?.pages;
        let page = pages.page.as_ref()?;
        let held = (page.picks() && page.stops.focused(window))
            || (page.views.iter()).any(|(_, view)| view.read(cx).focused(window, cx));
        let panel = pages.panel.as_ref().and_then(|panel| panel.views.first());
        held.then(|| panel.map_or_else(|| self.focus.clone(), |(_, view)| view.read(cx).focus.clone()))
    }

    fn page_open(&self) -> Option<&PagePlace> {
        match &self.screen {
            Screen::Connected(live) => match &live.route {
                Route::Plugin(place) => Some(place),
                _ => None,
            },
            _ => None,
        }
    }
}

/// The margins of a page.
fn margin(narrow: bool) -> f32 {
    if narrow { NARROW_MARGIN } else { MARGIN }
}

/// Whether the view `from` is on a page, or in the panel beside one: where the panels it opens go.
pub(super) fn on_page(from: &ViewKey) -> bool {
    [At::Page, At::Panel]
        .into_iter()
        .any(|at| plugin_views::slot(at.place()) == Some(from.slot.as_str()))
}

/// The page open, in [`Root`]'s drawing: the room of it, and of the panel beside it, or, in a narrow window, of the panel
/// alone. The views' layer draws them there ([`in_rooms`]).
pub(in crate::ui) fn render(root: &Root, width: f32, window: &Window, cx: &Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return div().into_any_element();
    };
    let pages = &live.plugin_views.pages;
    let room = |at: At| pages.at(at).map(|placed| placed.spot.hold().size_full());
    let has_panel = root.page_open().is_some_and(|place| place.panel.is_some());
    let page = || {
        div()
            .debug_selector(|| At::Page.id().into())
            .flex_1()
            .min_w_0()
            .h_full()
            .children(room(At::Page))
    };
    let panel = || {
        div()
            .debug_selector(|| At::Panel.id().into())
            .h_full()
            .flex()
            .flex_col()
            .bg(BACKGROUND())
    };
    let bar = (pages.page.as_ref()).and_then(|placed| placed.bar_over_panel(root.sidebar.narrow, cx));
    let at_top = bar.is_none();
    let within = div().relative().flex_1().min_w_0().min_h_0().h_full().flex();
    let under_bar = |within: Div| match bar {
        None => within.into_any_element(),
        Some(head) => div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(page_bar(head).pr(px(window_controls::WIDTH + 16.)))
            .child(within)
            .into_any_element(),
    };
    if !has_panel {
        return under_bar(within.child(page()));
    }
    // In the page's place, its heading is in the top bar ([`panel_bar`]).
    if root.sidebar.narrow {
        let alone = panel()
            .flex_1()
            .min_w_0()
            .child(div().flex_1().min_h_0().w_full().children(room(At::Panel)));
        return within.child(alone).into_any_element();
    }
    let dock = root.dock_in(trial::panel_extra(root, root.dock.read(cx), cx), width);
    let heading = panel_heading(live, false, cx).beside_closing(
        at_top,
        cx.listener(|root, _, _, cx| {
            root.close_page_panel(cx);
        }),
    );
    let panel = panel()
        .w(px(dock.width))
        .flex_none()
        .border_l_1()
        .border_color(border())
        .map(|panel| {
            if dock.overlay {
                (panel.absolute().top_0().right_0()).shadow(overlay_shadow()).occlude()
            } else {
                panel.relative()
            }
        })
        .child(heading)
        .child(div().flex_1().min_h_0().w_full().children(room(At::Panel)))
        .child(resize_edge::render(resize_edge::Pane::Panel, root, window, cx));
    under_bar(within.child(page()).child(panel))
}

/// The bar over a page as wide as the screen, which `head` heads.
fn page_bar(head: impl IntoElement) -> Div {
    window_controls::page()
        .debug_selector(|| "plugin-page-bar".into())
        .flex_none()
        .w_full()
        .px_4()
        .py_2()
        .border_b_1()
        .border_color(border())
        .child(head)
}

fn panel_heading(live: &Live, alone: bool, cx: &App) -> Heading {
    let placed = live.plugin_views.pages.panel.as_ref();
    let view = placed.and_then(|placed| placed.views.first());
    Heading {
        title: placed
            .map(|placed| placed.plan.title.clone().into())
            .unwrap_or_default(),
        subtitle: None,
        actions: Vec::new(),
        own: view.and_then(|(_, view)| head::of_panel(view, alone, cx)),
    }
}

/// The heading of the panel that takes the page's place in a narrow window, for the top bar.
pub(in crate::ui) fn panel_bar(root: &Root, cx: &Context<Root>) -> Option<TopBar> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    (root.sidebar.narrow && root.page_open()?.panel.is_some()).then(|| {
        let back = cx.listener(|root, _, _, cx| {
            root.close_page_panel(cx);
        });
        panel_heading(live, true, cx).in_top_bar_back(i18n::text("common-back"), back)
    })
}

/// The page and the panel open, drawn in the rooms [`Root`] keeps for them.
pub(super) fn in_rooms(views: &Views, root: &Entity<Root>, cx: &App) -> Vec<AnyElement> {
    let narrow = root.read(cx).sidebar.narrow;
    let root = root.downgrade();
    let pages = &views.pages;
    let rooms = [At::Page, At::Panel].into_iter().filter_map(|at| {
        let placed = pages.at(at)?;
        let body = placed.body(at, &root, cx);
        let title = || {
            window_controls::words()
                .debug_selector(|| "plugin-page-title".into())
                .tw_text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(placed.plan.title.clone())
        };
        let view = placed.alone();
        let fills = view.is_some_and(|view| view.read(cx).fills());
        let edges = view.is_some_and(|view| view.read(cx).edges());
        // Over the page and its panel, the bar is not in the page's room.
        let bar_over = at == At::Page && placed.bar_over_panel(narrow, cx).is_some();
        let mut bar = None;
        let content = if at == At::Page {
            let full = placed.full();
            let look = if full { Look::Bar } else { Look::Page };
            let head = placed.heading(look, cx).map(IntoElement::into_any_element);
            // The label of one as wide as the screen shows only where its view leaves nothing else to see.
            let title = match head {
                Some(head) if full => {
                    bar = (!bar_over).then(|| page_bar(head));
                    None
                }
                Some(head) => Some(head),
                None => (!full || placed.empty(cx)).then(|| title().into_any_element()),
            };
            window_controls::page()
                .w_full()
                .when(!full, |b| b.max_w(px(PAGE_WIDTH)).mx_auto())
                .when(fills, |b| b.h_full())
                .when(!edges, |b| b.p(px(margin(narrow))))
                .flex()
                .flex_col()
                .gap_6()
                .children(title)
                .child(body)
        } else {
            div()
                .w_full()
                .when(fills, |b| b.h_full())
                .p_4()
                .flex()
                .flex_col()
                .child(body)
        };
        // What is over it takes of the height that it has.
        let measured = view.filter(|_| edges && !fills && !placed.picks()).map(|view| {
            let view = view.downgrade();
            canvas(
                move |bounds, window, cx| {
                    window.defer(cx, move |_, cx| {
                        view.update(cx, |view, cx| view.place_measured(bounds.size.height, cx))
                            .ok();
                    });
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0()
        });
        let area = div()
            .id(at.id())
            .relative()
            .w_full()
            .flex_1()
            .min_h_0()
            .text_color(FOREGROUND())
            .children(measured)
            .child(content);
        let area = if fills {
            // Its view scrolls in itself.
            area.into_any_element()
        } else {
            (area.scroll_down().track_scroll(&placed.scroll).scrollbars())
                .handle(&placed.scroll)
                .into_any_element()
        };
        let shown = div()
            .size_full()
            .flex()
            .flex_col()
            .children(bar)
            .child(area)
            .children(
                // Under the bar, it is not at the window's top, which [`Root`] tells what is empty of.
                (at == At::Page && !bar_over)
                    .then(|| window_controls::top("plugin-page-drag", 0.))
                    .flatten(),
            )
            .into_any_element();
        let spot = placed.spot.clone();
        // A panel over the page, rather than beside it, hides what is under it.
        let over = (pages.panel.as_ref().filter(|_| at == At::Page)).map(|panel| panel.spot.clone());
        let drawn = drawn_at(move || {
            let place = spot.get()?;
            let mask = match over.and_then(|over| over.get()) {
                Some(over) => left_of(place.mask, over.bounds),
                None => place.mask,
            };
            Some((shown, place.bounds, mask))
        });
        Some(drawn.into_any_element())
    });
    rooms.collect()
}

/// What of `mask` is at the left of `over`.
fn left_of(mask: Bounds<gpui::Pixels>, over: Bounds<gpui::Pixels>) -> Bounds<gpui::Pixels> {
    let right = mask.right().min(over.left()).max(mask.left());
    Bounds::new(
        point(mask.left(), mask.top()),
        size(right - mask.left(), mask.size.height),
    )
}

/// The plugin whose detail is open as `dialog`, or under it.
pub(in crate::ui) fn detail_in(dialog: &Dialog) -> Option<&str> {
    match dialog {
        Dialog::PluginDetail(id) => Some(id),
        _ => dialog.over_detail(),
    }
}

/// What the views of the settings ask over the detail of their plugin.
impl Root {
    /// The detail a view asks in, if one is open.
    pub(super) fn over_plugin_detail(&self, cx: &App) -> Option<OverDetail> {
        let opener = self.dialog_opener.clone();
        match &self.overlay.read(cx).dialog {
            Some(Dialog::PluginDetail(id)) => Some(OverDetail {
                plugin: id.clone(),
                opener,
            }),
            Some(Dialog::PluginButton(asked)) => asked.over.clone(),
            _ => None,
        }
    }

    /// The question over the detail of a plugin closes, which goes on: whether there was one.
    pub(in crate::ui) fn back_to_plugin_detail(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(live) = self.live_mut() else { return false };
        let Some(Dialog::PluginButton(PluginButtonAsk { over: Some(over), .. })) = live.dialog(cx) else {
            return false;
        };
        let OverDetail { plugin, opener } = over.clone();
        live.show_dialog(Dialog::PluginDetail(plugin), cx);
        let pressed = std::mem::replace(&mut self.dialog_opener, opener);
        if let Some(live) = self.live_mut() {
            live.plugin_views.pages.back = pressed;
        }
        cx.notify();
        true
    }

    /// What was pressed in the detail has the keys again, once the question that asked closed.
    pub(in crate::ui) fn focus_plugin_detail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(pressed) = self.live_mut().and_then(|live| live.plugin_views.pages.back.take()) {
            window.focus(&pressed, cx);
        }
    }
}

/// The views of the settings of the plugin whose detail is open, in it; none of a plugin with none.
pub(in crate::ui) fn settings(live: &Live, cx: &Context<Root>) -> Option<AnyElement> {
    let placed = live.plugin_views.pages.settings.as_ref()?;
    let heading = div()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(i18n::text("settings-title"));
    let settings = div()
        .debug_selector(|| At::Settings.id().into())
        .w_full()
        .flex()
        .flex_col()
        .gap_2()
        .child(heading)
        .child(placed.body(At::Settings, &cx.weak_entity(), cx));
    Some(settings.into_any_element())
}

/// The text fields of [`settings`], which the keys go to while the detail is open over the screen.
pub(in crate::ui) fn settings_fields<'a>(live: &'a Live, cx: &'a App) -> impl Iterator<Item = &'a Entity<TextInput>> {
    let views = &live.plugin_views;
    let placed =
        (views.pages.settings.iter()).filter(move |_| matches!(live.dialog(cx), Some(Dialog::PluginDetail(_))));
    placed
        .flat_map(|placed| &placed.views)
        .flat_map(move |(_, view)| views.open.values().filter(move |held| held.view == *view))
        .flat_map(|held| &held.fields)
}

/// The items of the sidebar the plugins' pages with a label make, as gasho-web's `useHubSidebarItems`: of every plugin
/// enabled, whether its part runs or not, which the page then says. Not those of Just Chat while this app's own shows.
pub(in crate::ui) fn sidebar_items(live: &Live) -> Vec<Item> {
    let own = (live.has_chat()).then_some(gasho_gpui::just_chat::JustChat::ID);
    plugin_views::contributed(&live.machines.plugins, At::Page.place(), true)
        .into_iter()
        .filter(|item| own != Some(item.plugin.as_str()))
        .filter_map(|item| {
            let label = kept(item.contribution.label.as_deref()?);
            let id = kept(&item_id(&item.plugin, &item.contribution.id));
            let name = plugin(live, &item.plugin)?.name().to_owned();
            Some(Item {
                id,
                page: id,
                label: label.into(),
                icon: (item.contribution.icon.as_deref().and_then(named)).unwrap_or("puzzle"),
                open: Command::Go(Route::Plugin(PagePlace {
                    plugin: item.plugin,
                    page: item.contribution.id,
                    ..PagePlace::default()
                })),
                badge: None,
                plugin: Some(name),
            })
        })
        .collect()
}

/// The page of the sidebar that `place` is, when an item opens it.
pub(in crate::ui) fn sidebar_page(place: &PagePlace) -> Option<&'static str> {
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(item_id(&place.plugin, &place.page).as_str())
        .copied()
}

/// gasho-web's id of the item of the page `page` of `plugin`, which the order is kept by.
fn item_id(plugin: &str, page: &str) -> String {
    format!("plugin:{plugin}:{page}")
}

/// The ids and the labels of the plugins' items, and the ids of their tiles ([`kept`]).
static KEPT: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

/// `text`, kept as long as the app runs, once: the sidebar's items and the home's tiles are known by such texts, and those of the plugins are
/// a few, of the plugins installed.
pub(super) fn kept(text: &str) -> &'static str {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(text) = kept.get(text).copied() {
        return text;
    }
    let text: &'static str = Box::leak(text.into());
    kept.insert(text);
    text
}
