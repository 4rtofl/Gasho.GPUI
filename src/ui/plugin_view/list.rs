// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions in the categories of a plugin (`sessionCategories`), which the sidebar of Gasho Canary lists in place of
//! the worktrees (4rtofl/Gasho.GPUI#845), as gasho-web's `useSessionListMode`: the tree its hub part gives of them is
//! asked for with `plugin.view.contributions`, again as the part says it changed, and kept while the connection is down.
//! What the sidebar draws of it is in `ui/sidebar/plugin_list.rs`, and what it is made of in `crates/core/src/session_list.rs`.
//!
//! A session dropped in another category is told to the part, and shows there until the part gives the tree it made of it:
//! that tree says where it is.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::config::{PluginList, ShownList};
use gasho_gpui::i18n;
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_views::{self, Renders, ViewKey, ViewOpen};
use gasho_gpui::session_list::{self, Category, Mode, PLACE, Said};
use gasho_gpui::state::{ClientToHub, HubToClient, display_name};
use gasho_gpui::worktree::{self, grouping::Held};
use gpui::{App, Context, Task};
use serde_json::{Map, Value};

use super::super::{Live, Root, Route, Screen};
use super::{EVENT_WAIT, NO_ANSWER, TREE_WAIT};

/// How long a hub part has to start before the worktrees are listed, as gasho-web waits.
const START_WAIT: Duration = Duration::from_secs(15);

/// Whose list is asked for: as one of these changes, it is asked for anew.
#[derive(Clone, PartialEq)]
struct Of {
    plugin: String,
    hash: Option<String>,
    settings: Map<String, Value>,
}

/// A session dropped in the category `to`, whose sessions then were `keys`.
#[derive(Clone, PartialEq)]
struct Move {
    request_id: String,
    key: String,
    to: String,
    keys: Vec<String>,
    /// The part took it: the next tree asked for says where the session is.
    taken: bool,
}

/// What the categories shown are worked out from.
#[derive(PartialEq)]
struct Inputs {
    machines: u64,
    said: u64,
    prefs: PluginList,
    held: Option<Vec<Held>>,
    moves: Vec<Move>,
}

/// The categories as they show while none of them is dragged.
pub(in crate::ui) struct Shown {
    /// Another number for each that was worked out.
    pub(in crate::ui) made: u64,
    pub(in crate::ui) categories: Vec<Category>,
    pub(in crate::ui) prefs: PluginList,
}

impl Shown {
    pub(in crate::ui) fn folds(&self, category: &Category) -> bool {
        self.prefs.folded.contains(&category.id)
    }

    /// Whether a session can be dropped in another category.
    pub(in crate::ui) fn movable(&self) -> bool {
        self.categories.iter().any(|c| c.on_drop.is_some())
    }
}

/// The plugin's list, as this connection knows it.
#[derive(Default)]
pub(in crate::ui) struct SessionList {
    of: Option<Of>,
    renders: Renders,
    /// The request on its way, and the number of its render.
    asked: Option<(String, u64)>,
    said: Option<Said>,
    /// How many times it was said.
    times: u64,
    moves: Vec<Move>,
    /// The categories as they showed when the list was held.
    held: Option<Vec<Held>>,
    /// The plugins whose hub part has not started, each until it is `late`.
    starting: HashMap<String, Task<()>>,
    late: HashSet<String>,
    /// The tabs over a session leave out the others of its worktree, as [`Root`] was drawn last.
    hides_tabs: Cell<bool>,
    shown: RefCell<Option<(Inputs, Rc<Shown>)>>,
}

impl SessionList {
    pub(in crate::ui) fn hides_tabs(&self) -> bool {
        self.hides_tabs.get()
    }

    /// Why the list of `plugin`, one of `plugins`, cannot be shown.
    pub(in crate::ui) fn trouble(&self, plugins: &[PluginInfo], plugin: &str) -> Option<String> {
        session_list::trouble(plugins, self.said.as_ref(), &self.late, plugin)
    }

    /// What was asked for has no answer to come.
    fn lost(&mut self) {
        self.renders.lost();
        self.asked = None;
    }
}

/// What it shows.
impl Root {
    pub(in crate::ui) fn session_list_mode(&self, live: &Live, cx: &App) -> Mode {
        session_list::mode(
            live.machines.received,
            &live.machines.plugins,
            live.plugin_views.list.said.as_ref(),
            self.sidebar_view.read(cx).plugin_lists.shown.as_ref(),
            &live.plugin_views.list.late,
        )
    }

    /// [`Root`] is being drawn: what is drawn of a session, which knows only [`Live`], is told whether its tabs show.
    pub(in crate::ui) fn follow_session_list(&self, cx: &App) {
        if let Screen::Connected(live) = &self.screen {
            let hides = self.session_list_mode(live, cx).hides_tabs();
            live.plugin_views.list.hides_tabs.set(hides);
        }
    }

    /// The plugin's categories, while the sidebar lists them.
    pub(in crate::ui) fn session_list(&self, live: &Live, cx: &App) -> Option<Rc<Shown>> {
        let Mode::Plugin { plugin, .. } = self.session_list_mode(live, cx) else {
            return None;
        };
        let list = &live.plugin_views.list;
        let tree = list.said.as_ref()?.tree.as_ref().ok()?;
        let inputs = Inputs {
            machines: live.machines.list.version(),
            said: list.times,
            prefs: (self.sidebar_view.read(cx).plugin_lists.lists.get(&plugin).cloned()).unwrap_or_default(),
            held: list.held.clone(),
            moves: list.moves.clone(),
        };
        let mut shown = list.shown.borrow_mut();
        if let Some((of, shown)) = &*shown
            && *of == inputs
        {
            return Some(shown.clone());
        }
        let ids = session_list::moved(&live.machines.list);
        let mut categories = session_list::categories(tree, live.machines.list.worktrees(), &ids);
        for moved in &inputs.moves {
            let home = categories
                .iter_mut()
                .find_map(|c| Some((c.sessions.iter().position(|s| s.key == moved.key)?, c)));
            let Some(session) = home.map(|(at, c)| c.sessions.remove(at)) else {
                continue;
            };
            if let Some(to) = categories.iter_mut().find(|c| c.id == moved.to) {
                to.sessions.push(session);
            }
        }
        // 「その他」 is there only for what is in it.
        categories.retain(|c| c.id != session_list::OTHER || !c.sessions.is_empty());
        let mut categories = session_list::arrange(categories, &inputs.prefs, inputs.held.as_deref(), &ids);
        for moved in &inputs.moves {
            if let Some(to) = categories.iter_mut().find(|c| c.id == moved.to) {
                to.sessions = worktree::arrange_by(std::mem::take(&mut to.sessions), &moved.keys, |s| &s.key);
            }
        }
        let made = Rc::new(Shown {
            made: shown.as_ref().map_or(0, |(_, before)| before.made) + 1,
            categories,
            prefs: inputs.prefs.clone(),
        });
        *shown = Some((inputs, made.clone()));
        Some(made)
    }

    /// The list is held in the order it shows (`on`), or let go: what a category before had stays in its place in it.
    pub(in crate::ui) fn hold_session_list(&mut self, on: bool, cx: &App) {
        let held = match &self.screen {
            Screen::Connected(live) => {
                let list = &live.plugin_views.list;
                if on == list.held.is_some() || (on && !list.moves.is_empty()) {
                    return;
                }
                on.then(|| self.session_list(live, cx)).flatten().map(|shown| {
                    let keys = |c: &Category| c.sessions.iter().map(|s| s.key.clone()).collect();
                    (shown.categories.iter())
                        .map(|c| Held {
                            id: c.id.clone(),
                            keys: keys(c),
                        })
                        .collect()
                })
            }
            _ => return,
        };
        if let Some(live) = self.live_mut() {
            live.plugin_views.list.held = held;
        }
    }

    /// Changes what this device keeps of the list shown, and writes it.
    pub(in crate::ui) fn change_session_list(&mut self, change: impl FnOnce(&mut PluginList), cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else { return };
        let Mode::Plugin { plugin, .. } = self.session_list_mode(live, cx) else {
            return;
        };
        let mut sidebar = self.sidebar_view.as_mut(cx);
        let lists = &mut sidebar.plugin_lists.lists;
        let prefs = lists.entry(plugin.clone()).or_default();
        change(prefs);
        if *prefs == PluginList::default() {
            lists.remove(&plugin);
        }
        drop(sidebar);
        self.keep_sidebar(cx);
        cx.notify();
    }

    /// 「最後に使った順に戻す」: at once, held or not.
    pub(in crate::ui) fn reset_session_list(&mut self, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.plugin_views.list.held = None;
        }
        self.change_session_list(PluginList::forget_order, cx);
    }
}

/// Its tree.
impl Root {
    /// The plugins changed: the list of another is asked for, or that of the same one anew.
    pub(super) fn session_list_changed(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let of = session_list::source(&live.machines.plugins).map(|(info, _)| Of {
            plugin: info.id.clone(),
            hash: info.hash.clone(),
            settings: plugin_views::app_settings(info),
        });
        let list = &mut live.plugin_views.list;
        if list.of != of {
            let files = |of: &Option<Of>| of.as_ref().map(|of| (of.plugin.clone(), of.hash.clone()));
            if files(&list.of) != files(&of) {
                list.said = None;
                list.moves.clear();
                list.held = None;
            }
            list.lost();
            list.of = of;
            self.ask_session_list(cx);
        }
        self.wait_for_hub_parts(cx);
        self.remember_session_list(cx);
    }

    /// The hub parts that have not started are waited for, from when they were first told of so.
    fn wait_for_hub_parts(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let starting = session_list::starting(&live.machines.plugins);
        let list = &mut live.plugin_views.list;
        list.starting.retain(|id, _| starting.contains(id));
        list.late.retain(|id| starting.contains(id));
        for id in starting {
            list.starting.entry(id.clone()).or_insert_with(|| {
                cx.spawn(async move |root, cx| {
                    cx.background_executor().timer(START_WAIT).await;
                    root.update(cx, |root, cx| {
                        if let Some(live) = root.live_mut() {
                            live.plugin_views.list.late.insert(id);
                            cx.notify();
                        }
                    })
                    .ok();
                })
            });
        }
    }

    /// Keeps which plugin's list shows, for the next start of the app, or that none does any more.
    fn remember_session_list(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else { return };
        let shown = match self.session_list_mode(live, cx) {
            Mode::Plugin { plugin, hide_tabs } => Some(ShownList { plugin, hide_tabs }),
            Mode::Gasho { forget: true, .. } => None,
            Mode::Gasho { .. } | Mode::Pending { .. } => return,
        };
        if self.sidebar_view.read(cx).plugin_lists.shown != shown {
            self.sidebar_view.as_mut(cx).plugin_lists.shown = shown;
            self.keep_sidebar(cx);
        }
    }

    /// The connection to gasho-hub ended: no answer comes. The list stays as it is.
    pub(super) fn session_list_lost(&mut self) {
        if let Some(live) = self.live_mut() {
            live.plugin_views.list.lost();
            live.plugin_views.list.moves.clear();
        }
    }

    /// Asks the part for its tree: once more after the one on its way, if one is; and as the app is seen, while it is not.
    pub(super) fn ask_session_list(&mut self, cx: &mut Context<Self>) {
        if self.plugins_unseen() {
            return;
        }
        let narrow = self.sidebar.narrow;
        let request_id = self.request_id();
        let of = self.live_mut().and_then(|live| live.plugin_views.list.of.clone());
        let Some(of) = of else { return };
        let mut app = plugin_views::app_context(narrow, &of.settings);
        if let Some(told) = self.plugin_told(&of.plugin) {
            told.tell(&mut app);
        }
        let Some(live) = self.live_mut() else { return };
        let list = &mut live.plugin_views.list;
        let Some(n) = list.renders.ask() else { return };
        list.asked = Some((request_id.clone(), n));
        let sent = live.send(&ClientToHub::PluginViewContributions {
            request_id: request_id.clone(),
            plugin: of.plugin,
            place: PLACE.to_owned(),
            machine: None,
            session_id: None,
            worktree: None,
            app,
        });
        if sent.is_err() {
            // Not connected: it is asked for as the connection comes.
            live.plugin_views.list.lost();
            return;
        }
        cx.spawn(async move |root, cx| {
            cx.background_executor().timer(TREE_WAIT).await;
            root.update(cx, |root, cx| {
                root.session_list_said(&request_id, Err(NO_ANSWER.to_owned()), cx);
            })
            .ok();
        })
        .detach();
    }

    /// The request `request_id` was answered with the tree and the revision of its parts, or why there is none: whether it
    /// was the list's.
    fn session_list_said(
        &mut self,
        request_id: &str,
        tree: Result<(Value, u32), String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(live) = self.live_mut() else { return false };
        let list = &mut live.plugin_views.list;
        let Some((_, n)) = list.asked.take_if(|(id, _)| id.as_str() == request_id) else {
            return false;
        };
        let again = list.renders.answered(n).unwrap_or_default();
        if let Some(of) = &list.of {
            list.said = Some(Said {
                plugin: of.plugin.clone(),
                hash: of.hash.clone(),
                tree: tree.and_then(|(tree, revision)| gasho_gpui::plugin_tree::Tree::read(&tree, revision)),
            });
            list.times += 1;
        }
        // Asked for after the part took them: the sessions dropped are where it says.
        if !again && list.moves.iter().any(|moved| moved.taken) {
            list.moves.retain(|moved| !moved.taken);
            list.held = None;
        }
        if again {
            self.ask_session_list(cx);
        }
        self.remember_session_list(cx);
        cx.notify();
        true
    }

    /// What gasho-hub said, if it is the list's own.
    pub(super) fn session_list_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        match message {
            HubToClient::PluginViewTree {
                request_id,
                revision,
                tree,
                error,
            } => {
                let tree = match (tree, error) {
                    (_, Some(why)) => Err(why.clone()),
                    (Some(tree), None) => Ok((tree.clone(), revision.unwrap_or(1))),
                    (None, None) => Err(gasho_gpui::plugin_tree::bad_tree()),
                };
                self.session_list_said(request_id, tree, cx)
            }
            HubToClient::PluginViewResult {
                request_id,
                screen,
                error,
            } => {
                let said = match error {
                    Some(why) => Err(why.clone()),
                    None => Ok(screen.clone()),
                };
                self.session_dropped(request_id, said, cx)
            }
            // The plugin's views are drawn again too.
            HubToClient::PluginViewRefresh { plugin, machine: None } => {
                let live = self.live_mut();
                if live.is_some_and(|l| (l.plugin_views.list.of.as_ref()).is_some_and(|of| of.plugin == *plugin)) {
                    self.ask_session_list(cx);
                }
                false
            }
            _ => false,
        }
    }
}

/// A session dropped in another category.
impl Root {
    /// The session `key` was dropped in the category `to`, whose sessions are then `keys`: the part is told, unless the
    /// category takes none, and the session shows there meanwhile.
    pub(in crate::ui) fn drop_session(&mut self, key: &str, to: &str, keys: Vec<String>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else { return };
        let Some(shown) = self.session_list(live, cx) else {
            return;
        };
        let find = |c: &Category| c.sessions.iter().find(|s| s.key == key).cloned();
        let session = shown.categories.iter().find_map(find);
        let on_drop = (shown.categories.iter())
            .find(|c| c.id == to)
            .and_then(|c| c.on_drop.clone());
        let (Some(session), Some(on_drop)) = (session, on_drop) else {
            return;
        };
        if shown.prefs.sessions.contains_key(to) {
            // In the order its sessions were dragged into, which stays over the plugin's.
            let (to, keys) = (to.to_owned(), keys.clone());
            self.change_session_list(
                |prefs| {
                    let saved = prefs.sessions.entry(to).or_default();
                    *saved = worktree::remember_order(keys, saved);
                },
                cx,
            );
        }
        let request_id = self.request_id();
        self.sidebar_view.as_mut(cx).move_error = None;
        self.plugin_event_from_here(&request_id, 0, None, cx);
        let Some(live) = self.live_mut() else { return };
        let Some(plugin) = live.plugin_views.list.of.as_ref().map(|of| of.plugin.clone()) else {
            return;
        };
        let sent = live.send(&ClientToHub::PluginPlaceEvent {
            request_id: request_id.clone(),
            plugin,
            place: PLACE.to_owned(),
            machine: None,
            session_id: None,
            worktree: None,
            event: on_drop.event(&session.session),
        });
        let moves = &mut live.plugin_views.list.moves;
        moves.retain(|moved| moved.key != key);
        moves.push(Move {
            request_id: request_id.clone(),
            key: key.to_owned(),
            to: to.to_owned(),
            keys,
            taken: false,
        });
        if let Err(why) = sent {
            self.session_dropped(&request_id, Err(why.to_string()), cx);
            return;
        }
        cx.spawn(async move |root, cx| {
            cx.background_executor().timer(EVENT_WAIT).await;
            root.update(cx, |root, cx| {
                root.session_dropped(&request_id, Err(NO_ANSWER.to_owned()), cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// The drop told as `request_id` was handled, or not: the session then goes back. Whether it was one.
    fn session_dropped(&mut self, request_id: &str, said: Result<Vec<Value>, String>, cx: &mut Context<Self>) -> bool {
        let Some(live) = self.live_mut() else { return false };
        let list = &mut live.plugin_views.list;
        let Some(at) = (list.moves.iter()).position(|moved| moved.request_id == request_id && !moved.taken) else {
            return false;
        };
        if said.is_err() {
            live.plugin_views.origins.forget(request_id);
        }
        let list = &mut live.plugin_views.list;
        match said {
            Ok(actions) => {
                list.moves[at].taken = true;
                let plugin = list.of.as_ref().map(|of| of.plugin.clone()).unwrap_or_default();
                let from = ViewOpen {
                    slot: PLACE.to_owned(),
                    ..ViewOpen::default()
                };
                if self.plugin_asks(&ViewKey::new(&plugin, &from), request_id, Some(0), &actions, cx) {
                    self.tell_plugin_views(&plugin, None, cx);
                }
                if let Some(live) = self.live_mut() {
                    live.plugin_views.origins.forget(request_id);
                }
                self.ask_session_list(cx);
            }
            Err(why) => {
                let moved = list.moves.remove(at);
                let name = (live.machines.list.iter())
                    .flat_map(|m| m.sessions.iter().map(move |s| (m, s)))
                    .find(|(m, s)| worktree::key(&m.id, &s.session_id) == moved.key)
                    .map_or(moved.key, |(_, s)| display_name(s));
                self.tell_move_error(
                    i18n::text_with(
                        "plugins-list-not-moved",
                        [("session", name.into()), ("why", why.into())],
                    ),
                    cx,
                );
            }
        }
        cx.notify();
        true
    }
}

/// The session the page shows, by its key in the list.
pub(in crate::ui) fn open_session_key(live: &Live) -> Option<String> {
    match &live.route {
        Route::Session { machine, session_id } => Some(worktree::key(machine, session_id)),
        _ => None,
    }
}
