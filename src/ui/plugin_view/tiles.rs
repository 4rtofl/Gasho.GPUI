// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tiles of plugins on the home in Gasho Canary (4rtofl/Gasho.GPUI#844), as gasho-web's `usePluginTiles`
//! (`plugins/parts.tsx`) and `views/home.tsx`: each a place of its own among those of the pages ([`super::pages`]), drawn
//! in Gasho's own tile, by the hub part or by the daemon part on the working server picked or on each. Its view is open
//! while the home is on the screen.
//!
//! The tiles have their places among Gasho's by [`TileOrder`]: after the one they name, or where the person moved them.
//! One that has nothing in it, or whose plugin is gone, is no tile, and its place is kept for it.

use std::collections::{BTreeMap, HashSet};

use gasho_gpui::plugin::TileSize;
use gasho_gpui::plugin_views::{self, Contributed};
use gpui::{AnyElement, App, Context, Entity, FocusHandle, Window, div, prelude::*};

use super::super::home::{HEATMAP, TILE_IDS, TileOrder, arrange_tiles, home_shown, tile, tile_title};
use super::super::plugin_tree_view::named;
use super::super::tab_stops::{reveal, step};
use super::super::theme::*;
use super::super::{Live, Root, Screen, ScrollFocus, focus_ring};
use super::head::Look;
use super::pages::{At, Of, Placed, kept};
use super::plugin;
use super::view::PluginView;

/// Tiles that have another id now, for a saved order to keep them where they were (gasho-web's `MOVED_TILES`): Gasho's
/// own of GitHub moved into the plugin github, which was then renamed git.
const MOVED: [(&str, &str); 2] = [("github", "git.repos"), ("github.repos", "git.repos")];

/// What a tile's `after` calls the tiles that have another id in this app.
const NAMED: [(&str, &str); 2] = [("tokenBreakdown", "token-breakdown"), ("tokenHeatmap", HEATMAP)];

fn renamed<'a>(id: &'a str, names: &[(&str, &'static str)]) -> &'a str {
    names.iter().find(|(from, _)| *from == id).map_or(id, |(_, to)| to)
}

/// The tiles the plugins add, each by its id, `<plugin>.<tile>`.
fn contributed(live: &Live) -> impl Iterator<Item = (&'static str, Contributed)> {
    (plugin_views::contributed(&live.machines.plugins, "homeTile", true).into_iter())
        .map(|item| (kept(&format!("{}.{}", item.plugin, item.contribution.id)), item))
}

/// What the tile `id` has open: its view, while the home is on the screen.
pub(super) fn open_at(live: &Live, id: &str) -> Option<Of> {
    if !home_shown(live) {
        return None;
    }
    let (_, item) = contributed(live).find(|(tile, _)| *tile == id)?;
    Some(Of {
        plugin: item.plugin,
        id: Some(item.contribution.id),
        params: BTreeMap::new(),
    })
}

/// `defaults` with `tiles` (their ids, and the one each comes after) among them: after that one and those put after it
/// already, or at the end (gasho-web's `withPluginTiles`).
fn with_tiles(defaults: &[&'static str], tiles: &[(&'static str, Option<String>)]) -> Vec<&'static str> {
    let mut all = defaults.to_vec();
    let mut put: BTreeMap<&str, usize> = BTreeMap::new();
    for (id, after) in tiles {
        let after = after.as_deref().map(|after| renamed(after, &NAMED));
        match after.and_then(|after| Some((after, all.iter().position(|id| *id == after)?))) {
            Some((after, at)) => {
                let put = put.entry(after).or_default();
                all.insert(at + 1 + *put, *id);
                *put += 1;
            }
            None => all.push(*id),
        }
    }
    all
}

/// The order `saved`, with the tiles that have another id now under that one, once.
pub(in crate::ui) fn saved_tiles(saved: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    (saved.iter())
        .map(|id| renamed(id, &MOVED))
        .filter(|id| seen.insert(*id))
        .map(str::to_owned)
        .collect()
}

/// What to save once the tiles there are, `defaults` in their first order, were put in `order` (gasho-web's
/// `rememberTiles`): one of `saved` that is no tile now (its plugin is off, or it has nothing in it) keeps its place.
/// Nothing in the first order, unless such a one is kept.
pub(in crate::ui) fn tiles_to_save(order: &[&'static str], defaults: &[&'static str], saved: &[String]) -> Vec<String> {
    let mut all = defaults.to_vec();
    all.extend(
        (saved.iter().map(String::as_str))
            .filter(|id| !defaults.contains(id))
            .map(kept),
    );
    if all.len() == defaults.len() && order == defaults {
        return Vec::new();
    }
    // Those there are take their places among the others, which stay where they were.
    let mut next = order.iter();
    (arrange_tiles(&all, saved).into_iter())
        .map(|id| {
            if order.contains(&id) {
                next.next().copied().unwrap_or(id)
            } else {
                id
            }
        })
        .map(str::to_owned)
        .collect()
}

impl TileOrder {
    /// The tiles there are now, in their first order: each is where it was saved, or after the one it comes after.
    fn become_tiles(&mut self, defaults: Vec<&'static str>, cx: &App) {
        self.ids = arrange_tiles(&defaults, &self.saved);
        for &id in &defaults {
            (self.focus.entry(id)).or_insert_with(|| ScrollFocus::new(cx.focus_handle()));
        }
        self.defaults = defaults;
    }
}

/// The tile `id`, while its view is open.
fn placed<'a>(live: &'a Live, id: &'static str) -> Option<&'a Placed> {
    live.plugin_views.pages.at(At::Tile(id))
}

/// Whether `placed` has nothing to see: none while a tree of its views is on its way.
fn blank(placed: &Placed, cx: &App) -> Option<bool> {
    let views = || placed.views.iter().map(|(_, view)| view.read(cx));
    // Another working server, picked in it, may have something.
    if placed.picks() || placed.plan.why.is_some() || views().any(PluginView::shows) {
        Some(false)
    } else {
        views().all(|view| view.tree.is_some()).then_some(true)
    }
}

impl Root {
    /// The screen changed, or a tree came: the views of the tiles open and close with the home, and the tiles there are
    /// have their places in it.
    pub(in crate::ui) fn follow_home_tiles(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let tiles: Vec<_> = contributed(live).collect();
        let mut places: Vec<&'static str> = tiles.iter().map(|(id, _)| *id).collect();
        places.extend(live.plugin_views.pages.tiles.keys());
        if places.is_empty() && self.home.read(cx).tiles.defaults.len() == TILE_IDS.len() {
            return;
        }
        self.sync_plugin_places(places.into_iter().map(At::Tile), cx);
        let Some(live) = self.live_mut() else { return };
        let pages = &mut live.plugin_views.pages;
        pages.tiles.retain(|_, placed| placed.is_some());
        for (&id, placed) in &pages.tiles {
            match placed.as_ref().and_then(|placed| blank(placed, cx)) {
                Some(true) => pages.blank.insert(id),
                Some(false) => pages.blank.remove(id),
                None => false,
            };
        }
        let there: Vec<_> = (tiles.into_iter())
            .filter(|(id, _)| !pages.blank.contains(id))
            .map(|(id, item)| (id, item.contribution.after))
            .collect();
        let defaults = with_tiles(&TILE_IDS, &there);
        if defaults != self.home.read(cx).tiles.defaults {
            self.home.update(cx, |home, cx| home.tiles.become_tiles(defaults, cx));
            cx.notify();
        }
    }
}

/// The plugins' tiles there are: the size, the id and the tile of each.
pub(in crate::ui) fn plugin_tiles(
    live: &Live,
    order: &TileOrder,
    cx: &Context<Root>,
) -> Vec<(TileSize, &'static str, AnyElement)> {
    (contributed(live).filter(|(id, _)| order.defaults.contains(id)))
        .map(|(id, item)| {
            let of = &item.contribution;
            let name = || plugin(live, &item.plugin).map_or(item.plugin.as_str(), |info| info.name());
            let title = of.label.as_deref().unwrap_or_else(name).to_owned();
            let placed = placed(live, id);
            let header = placed.and_then(|placed| match placed.views.as_slice() {
                [(None, view)] => view.read(cx).header(),
                _ => None,
            });
            let icon = (header
                .and_then(|header| header.icon.as_ref())
                .map(|icon| icon.name.as_str()))
            .or(of.icon.as_deref());
            let title = tile_title(
                icon.and_then(named),
                header.map_or(title, |header| header.title.clone()),
            );
            let subtitle = header
                .and_then(|header| header.subtitle.clone())
                .map(|said| div().mb_2().tw_text_xs().text_color(MUTED_FG()).child(said));
            let end = (header.is_some_and(|header| !header.actions.is_empty()))
                .then(|| placed?.heading(Look::Tile, cx))
                .flatten()
                .map(|end| div().mt_3().child(end));
            let body = placed.map(|placed| placed.body(At::Tile(id), &cx.weak_entity(), cx));
            let tile = tile(None).child(title).children(subtitle).children(body).children(end);
            (of.size, id, tile.into_any_element())
        })
        .collect()
}

/// Whether the tile `id` is two rows high, where the grid has room for it (gasho-web's `TALL`).
pub(in crate::ui) fn tall_home_tile(live: &Live, id: &str) -> bool {
    contributed(live).any(|(tile, item)| tile == id && item.contribution.tall)
}

/// Tab among what is in the tiles, which it comes to before a tile's handle, as in gasho-web's page.
impl Root {
    fn tile_views(&self, id: &'static str, cx: &App) -> Option<(&Placed, Vec<Entity<PluginView>>)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let placed = placed(live, id).filter(|_| self.home.read(cx).tiles.ids.contains(&id))?;
        Some((placed, placed.views.iter().map(|(_, view)| view.clone()).collect()))
    }

    /// Whether a control in the tile `id` has the focus.
    fn in_tile(&self, id: &'static str, window: &Window, cx: &App) -> bool {
        self.tile_views(id, cx).is_some_and(|(placed, views)| {
            (placed.picks() && placed.stops.focused(window))
                || views.iter().any(|view| {
                    let view = view.read(cx);
                    view.focused(window, cx) && !view.focus.is_focused(window)
                })
        })
    }

    /// The tile of a plugin `which` says.
    fn plugin_tile(&self, which: impl Fn(&'static str) -> bool) -> Option<&'static str> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        live.plugin_views.pages.tiles.keys().copied().find(|&id| which(id))
    }

    fn tile_with_handle(&self, handle: &FocusHandle, cx: &App) -> Option<&'static str> {
        let tiles = &self.home.read(cx).tiles;
        self.plugin_tile(|id| (tiles.focus.get(id)).is_some_and(|focus| focus.handle == *handle))
    }

    /// Tab came to the handle of a plugin's tile from before it: the first control in the tile takes the focus instead,
    /// if there is one. Whether it did.
    pub(in crate::ui) fn enter_home_tile(&self, handle: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
        let Some(id) = self.tile_with_handle(handle, cx) else {
            return false;
        };
        let Some((placed, views)) = self.tile_views(id, cx) else {
            return false;
        };
        let before = window.focused(cx);
        if placed.picks() {
            let picker = placed.stops.get("machine", cx);
            window.focus(&picker, cx);
        } else if let Some(view) = views.first() {
            let around = view.read(cx).focus.clone();
            window.focus(&around, cx);
            step(false, window, cx);
        }
        self.came_into_tile(id, before, window, cx)
    }

    /// Whether the focus came into the tile `id`, which shows it then; else it is back where it was `before`.
    fn came_into_tile(&self, id: &'static str, before: Option<FocusHandle>, window: &mut Window, cx: &mut App) -> bool {
        if self.in_tile(id, window, cx) {
            focus_ring::moved_by_key(window, cx);
            self.reveal_in_plugin_view(window, cx);
            let picker = (self.tile_views(id, cx)).and_then(|(placed, _)| placed.stops.focused_stop(window));
            if let Some(stop) = picker {
                reveal(stop.bounds(), [&self.home.read(cx).scroll]);
            }
            return true;
        }
        if let Some(before) = before {
            window.focus(&before, cx);
        }
        false
    }

    /// Tab (Shift+Tab `back`) from a control in a plugin's tile, or back from the tile's handle: to the next in the tile,
    /// or to its handle. Whether that is all: past the first of them it goes on, back from the handle.
    pub(in crate::ui) fn tab_in_home_tile(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        if let Some(id) = self.plugin_tile(|id| self.in_tile(id, window, cx)) {
            step(back, window, cx);
            if self.came_into_tile(id, None, window, cx) {
                return true;
            }
            self.focus_home_stop(&self.home.read(cx).tiles.focus[id].clone(), window, cx);
            return !back;
        }
        let Some(before) = window.focused(cx).filter(|_| back) else {
            return false;
        };
        let Some(id) = self.tile_with_handle(&before, cx) else {
            return false;
        };
        // The handle is drawn after what is in the tile.
        step(true, window, cx);
        self.came_into_tile(id, Some(before), window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::{TILE_IDS, saved_tiles, tiles_to_save, with_tiles};

    fn owned(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|&id| id.to_owned()).collect()
    }

    #[test]
    fn a_tile_goes_after_the_one_it_names_and_those_put_there_before_it() {
        let after = |id: &str| Some(id.to_owned());
        let tiles = [
            ("a.x", after("busy")),
            ("b.x", None),
            ("c.x", after("busy")),
            ("d.x", after("nowhere")),
            ("e.x", after("tokenHeatmap")),
        ];
        assert_eq!(
            with_tiles(&["busy", "token-heatmap", "memory"], &tiles),
            ["busy", "a.x", "c.x", "token-heatmap", "e.x", "memory", "b.x", "d.x"]
        );
        assert_eq!(with_tiles(&TILE_IDS, &[]), TILE_IDS);
    }

    #[test]
    fn what_is_saved_keeps_the_places_of_the_tiles_that_are_not_there() {
        let defaults = ["a", "b", "c"];
        assert_eq!(tiles_to_save(&defaults, &defaults, &[]), Vec::<String>::new());
        assert_eq!(tiles_to_save(&["b", "a", "c"], &defaults, &[]), ["b", "a", "c"]);
        let saved = owned(&["gone.x", "a", "b", "off.x", "c"]);
        assert_eq!(
            tiles_to_save(&["c", "b", "a"], &defaults, &saved),
            ["gone.x", "c", "b", "off.x", "a"]
        );
        assert_eq!(tiles_to_save(&defaults, &defaults, &saved), saved);
    }

    #[test]
    fn a_tile_saved_by_ids_it_had_before_is_saved_once_by_its_own() {
        assert_eq!(
            saved_tiles(&owned(&["busy", "github", "github.repos", "git.repos", "idle"])),
            ["busy", "git.repos", "idle"]
        );
    }
}
