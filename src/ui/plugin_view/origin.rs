// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where what a plugin asks of the screen comes from (4rtofl/Gasho.GPUI#861), as gasho-web's `plugins/origin.ts`: a view,
//! as the answer to what the person did in it (`plugin.view.result`) or later (`plugin.view.screen`). It is done also when
//! the view is closed by then, but for going to another place ([`ScreenAction::moves`]): not once the person went to one
//! themselves since they did what it answers. A session /clear gave a new id is the same place.

use std::collections::{HashMap, VecDeque};

use gasho_gpui::plugin_views::{Moves, ScreenAction, Source, ViewFor, ViewKey};
use gpui::{Context, Entity};
use serde_json::Value;

use super::super::{Live, Root, Route, SidePanel};
use super::PluginView;
use super::pages::detail_in;

/// The most views closed that are remembered: what was on its way as one closed still comes.
const CLOSED: usize = 100;

/// Where the person is on the screen.
#[derive(Clone, Debug, PartialEq)]
struct Here {
    route: Route,
    panel: SidePanel,
    /// The plugin whose detail is open over it.
    detail: Option<String>,
    /// Whether the settings are open over it.
    settings: bool,
}

impl Here {
    /// The page alone, whatever panel is beside it.
    fn page(&self) -> Self {
        let route = match &self.route {
            Route::Plugin(place) => Route::Plugin(gasho_gpui::plugin_views::PagePlace {
                panel: None,
                ..place.clone()
            }),
            route => route.clone(),
        };
        Self {
            route,
            panel: SidePanel::None,
            detail: self.detail.clone(),
            settings: self.settings,
        }
    }
}

/// What the person did in a view.
#[derive(Default)]
struct Origin {
    /// Where they were as they did something in it last: what the plugin itself opened since does not count as going
    /// elsewhere.
    last: Option<Here>,
    /// So for each thing they did that has no answer yet, by which it is (`Events::pending`): it may be sent later.
    done: Vec<(u64, Here)>,
    /// So for what was sent and is not answered yet, by its number.
    waiting: Vec<(u64, Here)>,
    /// What it was, and what drew it, once it is closed.
    closed: Option<(ViewKey, Option<Source>)>,
}

/// The origins of what the plugins ask, by the instance of the view.
#[derive(Default)]
pub(super) struct Origins {
    of: HashMap<String, Origin>,
    /// Those closed, the oldest first.
    closed: VecDeque<String>,
}

impl Origins {
    /// The view `instance`, which was `key` and drawn by `source`, closed.
    pub(super) fn closed(&mut self, instance: &str, key: ViewKey, source: Option<Source>) {
        self.of.entry(instance.to_owned()).or_default().closed = Some((key, source));
        self.closed.push_back(instance.to_owned());
        while self.closed.len() > CLOSED {
            if let Some(oldest) = self.closed.pop_front() {
                self.of.remove(&oldest);
            }
        }
    }

    /// The event `n` of `instance` was answered, or never will be.
    pub(super) fn answered(&mut self, instance: &str, n: u64) {
        if let Some(origin) = self.of.get_mut(instance) {
            origin.waiting.retain(|(of, _)| *of != n);
        }
    }

    /// Nothing more comes of `instance`.
    pub(super) fn forget(&mut self, instance: &str) {
        self.of.remove(instance);
    }

    /// The connection ended: no answer comes.
    pub(super) fn lost(&mut self) {
        for origin in self.of.values_mut() {
            origin.waiting.clear();
        }
    }
}

/// The session `session_id` of `machine` by the id it goes on under by now ([`Live::cleared_sessions`]).
fn session_now(live: &Live, machine: &str, session_id: &str) -> String {
    (live.cleared_sessions().into_iter())
        .find(|((m, from), _)| m == machine && from == session_id)
        .map_or_else(|| session_id.to_owned(), |(_, (_, to))| to)
}

/// `here`, of its session by the id it has by now.
fn by_now(live: &Live, here: &Here) -> Here {
    let mut here = here.clone();
    if let Route::Session { machine, session_id } = &mut here.route {
        *session_id = session_now(live, machine, session_id);
    }
    here
}

/// `view_for`, of its session by the id it has by now.
pub(super) fn view_for_now(live: &Live, view_for: &ViewFor) -> ViewFor {
    let mut view_for = view_for.clone();
    if let ViewFor::Session { machine, session_id } = &mut view_for {
        *session_id = session_now(live, machine, session_id);
    }
    view_for
}

/// `key`, of its session by the id it has by now.
fn key_now(live: &Live, key: &ViewKey) -> ViewKey {
    ViewKey {
        view_for: view_for_now(live, &key.view_for),
        ..key.clone()
    }
}

impl Root {
    fn here(&mut self) -> Option<Here> {
        let (panel, settings) = (self.panel.clone(), self.settings_modal_open());
        let live = self.live_mut()?;
        Some(Here {
            route: live.route.clone(),
            panel,
            detail: live.dialog.as_ref().and_then(detail_in).map(str::to_owned),
            settings,
        })
    }

    /// The person did something in `view` just now, which may wait to be sent: this is where they are.
    pub(super) fn plugin_events_done_here(&mut self, view: &Entity<PluginView>, cx: &mut Context<Self>) {
        let here = self.here();
        let (instance, pending) = {
            let view = view.read(cx);
            (view.instance.clone(), view.events.pending().collect::<Vec<_>>())
        };
        let (Some(live), Some(here)) = (self.live_mut(), here) else {
            return;
        };
        if live.plugin_views.get(&instance).is_none() {
            // Closed by now.
            return;
        }
        let origin = live.plugin_views.origins.of.entry(instance).or_default();
        origin.done.retain(|(which, _)| pending.contains(which));
        for which in pending {
            if !origin.done.iter().any(|(of, _)| *of == which) {
                origin.last = Some(here.clone());
                origin.done.push((which, here.clone()));
            }
        }
    }

    /// What the person did in the view `instance` is told to its part as the event `n`: which of all that was done there
    /// it is (`done`), or, with none, one done just now.
    pub(super) fn plugin_event_from_here(&mut self, instance: &str, n: u64, done: Option<u64>) {
        let now = self.here();
        if let (Some(live), Some(now)) = (self.live_mut(), now) {
            let origin = live.plugin_views.origins.of.entry(instance.to_owned()).or_default();
            let then = origin.done.iter().find(|(which, _)| Some(*which) == done);
            let here = then.map(|(_, here)| here.clone()).unwrap_or_else(|| {
                origin.last = Some(now.clone());
                now
            });
            origin.waiting.push((n, here));
        }
    }

    /// What the view `instance` is, and what draws it: as it was, once it is closed.
    pub(super) fn plugin_origin(&mut self, instance: &str, cx: &Context<Self>) -> Option<(ViewKey, Option<Source>)> {
        let views = &self.live_mut()?.plugin_views;
        if let Some(view) = views.get(instance) {
            let view = view.read(cx);
            return Some((view.key.clone(), view.parts.current().cloned()));
        }
        views.origins.of.get(instance)?.closed.clone()
    }

    /// Does on the screen what the view `from`, by its `instance`, asks, in order: as the answer to its event `n`, or
    /// by itself. Whether what its plugin keeps on this device changed, which its views are to be told.
    pub(super) fn plugin_asks(
        &mut self,
        from: &ViewKey,
        instance: &str,
        n: Option<u64>,
        actions: &[Value],
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(live) = self.live_mut() else { return false };
        let from = key_now(live, from);
        let mut kept = false;
        for asked in actions {
            let Some(action) = ScreenAction::from_json(asked) else {
                continue;
            };
            let moves = action.moves();
            match action {
                ScreenAction::Keep { name, value } => {
                    kept |= self.plugin_keeps(&from.plugin, &name, value.as_deref());
                }
                ScreenAction::Notify(notice) => self.plugin_notice(notice, Some(instance.to_owned()), cx),
                _ => {
                    let Some(moves) = moves else {
                        self.do_on_screen(&from, std::slice::from_ref(asked), cx);
                        continue;
                    };
                    if self.went_elsewhere(instance, n, moves) {
                        continue;
                    }
                    let before = self.here();
                    self.do_on_screen(&from, std::slice::from_ref(asked), cx);
                    if let Some(before) = before {
                        self.went_with(instance, &before);
                    }
                }
            }
        }
        if let (Some(n), Some(live)) = (n, self.live_mut()) {
            live.plugin_views.origins.answered(instance, n);
        }
        kept
    }

    /// A view asked for what opened: the detail of a plugin that it asked in, over the screen, goes. Not where nothing
    /// opened, as for a view that the plugin does not have.
    pub(super) fn leave_plugin_detail(&mut self, cx: &mut Context<Self>) {
        let live = self.live_mut();
        let detail = live.and_then(|live| live.dialog.take_if(|dialog| detail_in(dialog).is_some()));
        if detail.is_some() {
            cx.notify();
        }
    }

    /// Whether the person went to another place since they did the event `n` in the view `instance` (the last one, with
    /// none).
    fn went_elsewhere(&mut self, instance: &str, n: Option<u64>, moves: Moves) -> bool {
        let Some(now) = self.here() else { return true };
        let Some(live) = self.live_mut() else { return true };
        let views = &live.plugin_views;
        let since = views.origins.of.get(instance).and_then(|origin| {
            let of = n.and_then(|n| origin.waiting.iter().find(|(of, _)| *of == n));
            of.map(|(_, here)| here).or(origin.last.as_ref())
        });
        let Some(since) = since else {
            return now.settings || views.get(instance).is_none();
        };
        let (then, now) = (by_now(live, since), by_now(live, &now));
        match moves {
            Moves::Panel => then != now,
            Moves::Page => then.page() != now.page(),
        }
    }

    /// The plugin itself went elsewhere from `before`: whoever was there goes with it.
    fn went_with(&mut self, instance: &str, before: &Here) {
        let Some(now) = self.here() else { return };
        let Some(live) = self.live_mut() else { return };
        let before = by_now(live, before);
        let Some(mut origin) = live.plugin_views.origins.of.remove(instance) else {
            return;
        };
        let done = origin.waiting.iter_mut().chain(&mut origin.done);
        for here in done.map(|(_, here)| here).chain(&mut origin.last) {
            if by_now(live, here) == before {
                *here = now.clone();
            }
        }
        live.plugin_views.origins.of.insert(instance.to_owned(), origin);
    }

    /// `plugin.view.screen`: what the view `instance` of `plugin`, drawn by its part `source`, asks by itself. Not one
    /// that another part asks in its name.
    pub(super) fn plugin_view_asks(
        &mut self,
        plugin: &str,
        source: &Source,
        instance: &str,
        actions: &[Value],
        cx: &mut Context<Self>,
    ) {
        let Some((key, drawn_by)) = self.plugin_origin(instance, cx) else {
            return;
        };
        if key.plugin != plugin || drawn_by.as_ref() != Some(source) {
            return;
        }
        if self.plugin_asks(&key, instance, None, actions, cx) {
            self.tell_plugin_views(plugin, None, cx);
        }
    }
}
