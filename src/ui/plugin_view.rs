// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The host of the views of plugins of plugin API 2 in Gasho Canary (the trial feature wasm-plugins,
//! 4rtofl/Gasho.Epic#1177): any number of them open at once, each a gpui view of its own ([`PluginView`]) with its tree,
//! what the person did in it, its fields and its focus, drawn again by itself alone. gasho-gpui's screens put them where
//! gasho-plugin.json `wasm.contributes` says: the bubble of a reply's text picked ([`bubble`]), the panel beside a
//! session and the tabs of a worktree ([`panels`]), the plugins' pages and settings ([`pages`]), the tiles of the home
//! ([`tiles`]), and the ends of the latest reply and of the conversation ([`ends`]). What a plugin adds to the sidebar's
//! list of the sessions is no view, but a tree that is read ([`list`]); nor is what it adds to the header over a session
//! and to a worktree's tabs, which is held as one ([`added`]).
//!
//! A place of the screen:
//!
//! 1. lists what the plugins add to it: `plugin_views::contributed(plugins, "sessionPanel", true)` (its name and slot in
//!    `plugin_views::PLACES`);
//! 2. opens a view of one of them: [`Root::open_plugin_view`], with what the place gives it (`ViewOpen`: the slot, what
//!    it is for, its arguments…). Asked again with the same `ViewKey`, it is the view open already. The host picks the
//!    part that draws it (the app part, run by this app, or the daemon part or the hub part through gasho-hub), asks for
//!    its tree, and asks again when the part says it changed, when the connection comes back, and when another part has
//!    to take over;
//! 3. puts it on the screen, in one of two ways:
//!    - in [`Root`]'s own drawing, [`room`] keeps the room the view goes to, styled as any element, and the views' layer
//!      draws it there, over it, and scrolls it: drawing the view again then draws neither [`Root`] nor the
//!      conversation;
//!    - in a view of the place's own that is not drawn in [`Root`] (the layer's bubble), or where being drawn with what
//!      is around it is right (a card in the conversation), [`fitted`], as high as what it shows;
//! 4. closes it once it is no longer shown: [`Root::close_plugin_view`] (its part is told, `plugin.view.close`).
//!
//! What a view holds of the app's own (terminals, a conversation, the rows of sessions and worktrees) is in `embeds.rs`.
//!
//! What a plugin asks of the screen comes by `origin.rs`, which leaves out what would take the person from where they went
//! themselves, and is done in `screen.rs` (`asks.rs` for what came with plugin API 2.2): a place that is where one of
//! `ScreenAction` leads fills in its arm there. What the views are told of the app is `told.rs`'s. The keys: a view's
//! buttons and fields are reached by Tab where the place is, Esc closes the bubble or the panel, and a list open in a
//! view first ([`PluginView::close_inner`]).

mod added;
mod asks;
mod bubble;
mod deeds;
#[cfg(all(test, target_os = "linux"))]
mod embed_tests;
mod embeds;
pub(super) mod ends;
mod head;
mod layer;
pub(super) mod list;
#[cfg(all(test, target_os = "linux"))]
mod list_tests;
mod notices;
mod on_device;
mod opening;
#[cfg(all(test, target_os = "linux"))]
mod opening_tests;
mod origin;
pub(super) mod pages;
mod panels;
#[cfg(all(test, target_os = "linux"))]
mod part_tests;
#[cfg(all(test, target_os = "linux"))]
mod parts_2_tests;
mod screen;
mod shortcut;
mod target;
#[cfg(all(test, target_os = "linux"))]
mod tests;
pub(super) mod tiles;
mod told;
#[cfg(all(test, target_os = "linux"))]
mod typing_tests;
mod unsent;
mod view;
mod writing;

/// The app parts of the plugins, and their answers.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
mod app;
#[cfg(any(target_family = "wasm", target_os = "android"))]
#[path = "plugin_view/no_app.rs"]
mod app;

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_drafts::Owner;
use gasho_gpui::plugin_host::{Away, Ran};
use gasho_gpui::plugin_views::{self, Contributed, Source, Tone, ViewKey, ViewOpen, ViewParts};
use gasho_gpui::state::{ClientToHub, HubToClient, result_lost};
use gpui::{App, AppContext, Context, Entity, FocusHandle, Focusable, KeyDownEvent, Subscription, Window};
use serde_json::{Value, json};

use super::dialogs::{Dialog, PluginButtonAsk};
use super::input::TextInput;
use super::tab_stops::round_until;
use super::{Link, Live, Root, Screen, focus_ring};

pub(super) use layer::Layer;
// For the places of the views (4rtofl/Gasho.Epic#1678), which come after the bubble.
use view::{Gone, Next, Said};
#[allow(unused_imports)]
pub(super) use view::{PluginView, fitted, room};

/// The most views gasho-hub keeps of a connection.
const MOST: usize = 200;
/// Why a view past [`MOST`] is not drawn, by its id.
const TOO_MANY: &str = "plugins-view-too-many";
/// How long gasho-hub may take to answer for a tree (it cuts one at 15 s), and for an event (63 s).
const TREE_WAIT: Duration = Duration::from_secs(20);
const EVENT_WAIT: Duration = Duration::from_secs(75);
/// Why a part did not answer in time, by its id.
const NO_ANSWER: &str = "plugins-view-timed-out";

/// What was asked of gasho-hub for the view of an instance: a render or an event, by its number.
enum Asked {
    Render(String, u64),
    Event(String, u64),
}

/// A view open, and what it says heard.
struct Held {
    view: Entity<PluginView>,
    /// Its fields, which the screen knows the keys may be in ([`Views::fields`]).
    fields: Vec<Entity<TextInput>>,
    /// What it holds of the app's own.
    embeds: embeds::Held,
    _said: Subscription,
    /// Draws its place again as what heads it changes.
    _heads: Subscription,
}

/// What the plugins put in the header over a session themselves.
pub(super) use added::header;
/// The tabs that open the views of their place, and what is drawn around the views.
pub(super) use panels::{heading, panel, tab_page, tabs};

/// The drafts of a view on their way with a form, each by its key.
type Drafts = Vec<(String, String)>;

/// The plugins' views open on the screen, by instance, and what draws them.
#[derive(Default)]
pub(super) struct Views {
    open: HashMap<String, Held>,
    asked: HashMap<String, Asked>,
    /// What the person did in a view that closed before it was answered, by the view and the event: whose view that was,
    /// and the drafts on their way with it.
    leaving: HashMap<(String, u64), (Owner, Drafts)>,
    /// What this device keeps of them.
    on_device: Option<Rc<on_device::OnDevice>>,
    /// What was being written in their message boxes that are gone.
    writing: writing::Writing,
    /// What was sent to sessions from them.
    sends: embeds::Sends,
    /// How many were opened, for their instances.
    opened: u64,
    apps: app::Apps,
    bubble: bubble::Bubble,
    pages: pages::Pages,
    notices: notices::Notices,
    origins: origin::Origins,
    told: told::Told,
    sent: deeds::Sent,
    /// Where the daemon parts ran last, for the views of a working server that is away.
    pub(super) ran: Ran,
    /// The buttons of the panels over a session.
    pub(super) header: super::session_header::State,
    places: panels::Places,
    ends: ends::Ends,
    added: added::Added,
    pub(super) list: list::SessionList,
    /// The key that is down.
    down: shortcut::Down,
    /// Whose dialog shows over the app.
    dialogs: layer::Dialogs,
    /// Where the screen was as the views were told last.
    shown_at: Option<super::trail::Place>,
    layer: Option<Entity<Layer>>,
}

impl Views {
    fn get(&self, instance: &str) -> Option<&Entity<PluginView>> {
        self.open.get(instance).map(|held| &held.view)
    }

    fn all(&self) -> impl Iterator<Item = &Entity<PluginView>> {
        self.open.values().map(|held| &held.view)
    }

    /// Those that are on the screen, in the order they were opened: in the room [`Root`] keeps for them, in the bubble, in
    /// a page, its panel or a tile, or in the conversation. While the detail of the plugin `detail` is over the screen,
    /// those of its settings alone, which are in it.
    fn placed(&self, detail: Option<&str>, cx: &App) -> impl Iterator<Item = &Entity<PluginView>> {
        let mut placed: Vec<_> = self.all().collect();
        placed.retain(|&view| {
            let of = view.read(cx);
            match (detail, of.detail()) {
                (None, None) => {
                    of.room.get().is_some()
                        || self.bubble.view() == Some(of.instance.as_str())
                        || self.pages.shows(view)
                        || self.ends.has(view)
                }
                (detail, of) => detail == of,
            }
        });
        placed.sort_by_key(|view| view.entity_id());
        placed.into_iter()
    }

    /// Whether the dialog of a view shows over the app.
    pub(super) fn dialog_open(&self) -> bool {
        self.dialogs.is_open()
    }

    /// The dialog that shows gives the keys back to `opener` as it closes: whether one shows.
    pub(super) fn dialog_opened_from(&self, opener: &FocusHandle) -> bool {
        self.dialogs.opened_from(opener)
    }

    /// The view whose dialog shows over the app.
    fn with_dialog(&self) -> Option<(&Entity<PluginView>, layer::Showing)> {
        let showing = self.dialogs.showing()?;
        Some((self.get(&showing.instance)?, showing))
    }

    /// The text fields of the views open.
    pub(super) fn fields(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        self.open.values().flat_map(|held| &held.fields)
    }

    /// The text picked in one of the views: of one, as a press in one lets go of what was picked in the others.
    pub(super) fn picked_text(&self, cx: &App) -> Option<String> {
        self.all().find_map(|view| view.read(cx).picked_text())
    }

    /// Whether a view open, or the bubble, has the focus.
    pub(super) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.bubble.focused(window, cx)
            || self.pages.focused(window)
            || self.all().any(|view| view.read(cx).focused(window, cx))
    }

    /// Whether the person types in a view: a text field of it, or its terminal, has the focus.
    pub(super) fn typed_in(&self, window: &Window, cx: &App) -> bool {
        (self.fields()).any(|field| field.read(cx).focus_handle(cx).is_focused(window))
            || (self.terminals()).any(|(_, focus)| focus.is_focused(window))
    }

    /// What draws the views over [`Root`], once one was opened.
    pub(super) fn layer(&self) -> Option<Entity<Layer>> {
        self.layer.clone()
    }

    /// Takes the answer `message` is to a call of an app part (`plugin.response`, `plugin.result`): whether it was one.
    pub(super) fn answer(&self, message: &HubToClient) -> bool {
        self.apps.answer(message)
    }

    /// Whether something is written in a field of a view open ([`PluginView::written`]), or was in the message box of
    /// one closed since.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn written(&self, cx: &App) -> bool {
        self.writing.any() || self.all().any(|view| view.read(cx).written(cx))
    }

    /// [`Root`] is being drawn again, which lays out again the rooms it still keeps ([`room`]).
    pub(super) fn forget_rooms(&self, cx: &App) {
        for view in self.all().map(|view| view.read(cx)) {
            // The panel's room is not in what is drawn again: it lasts as long as the panel's view.
            if !self.places.is_panel(&view.instance) {
                view.room.forget();
            }
        }
        self.pages.forget_rooms();
    }
}

/// The plugin whose detail is over the screen, with the views of its settings in it.
fn detail_shown<'a>(live: &Live, cx: &'a App) -> Option<&'a str> {
    match live.dialog(cx) {
        Some(Dialog::PluginDetail(id)) => Some(id),
        _ => None,
    }
}

fn plugin<'a>(live: &'a Live, id: &str) -> Option<&'a PluginInfo> {
    live.machines.plugins.iter().find(|p| p.id == id)
}

/// Opening and closing the views, for the places they show in.
impl Root {
    /// The view of `item`, a contribution of a place, opened with what the place gives it, `open`: the one open already
    /// for the same [`ViewKey`], told of what else of `open` changed. None once the plugin is gone.
    pub(super) fn open_plugin_view(
        &mut self,
        item: &Contributed,
        mut open: ViewOpen,
        cx: &mut Context<Self>,
    ) -> Option<Entity<PluginView>> {
        let live = self.live_mut()?;
        let info = plugin(live, &item.plugin)?;
        open.id = item.contribution.id.clone();
        open.settings = plugin_views::app_settings(info);
        let key = ViewKey::new(&item.plugin, &open);
        let same = (live.plugin_views.all()).find(|view| view.read(cx).key == key).cloned();
        if let Some(view) = same {
            if view.update(cx, |view, _| view.reopened(open)) {
                self.draw_plugin_view(&view.read(cx).instance.clone(), cx);
            }
            return Some(view);
        }
        let label = (item.contribution.label.clone()).unwrap_or_else(|| info.name().to_owned());
        live.plugin_views.opened += 1;
        // Of its own among the views of a connection, this start of the app's or another's.
        let instance = format!(
            "gpui-{:x}-{}",
            gasho_gpui::usage::now_ms() as u64,
            live.plugin_views.opened
        );
        let app = (self.agent.clone(), cx.weak_entity(), self.terminal_controller.clone());
        let on_device = self.plugin_on_device();
        let writing = self.live_mut()?.plugin_views.writing.clone();
        let view = cx.new(|cx| {
            let mut view = PluginView::new(instance.clone(), key, label, item.clone(), open, app, cx);
            view.on_device = on_device;
            view.writing = writing;
            view
        });
        let said = cx.subscribe(&view, Self::plugin_view_said);
        let mut headed = false;
        let heads = cx.observe(&view, move |_, view, cx| {
            let heads = view.read(cx).headed && view.read(cx).header().is_some();
            if std::mem::replace(&mut headed, heads) || heads {
                cx.notify();
            }
        });
        self.live_mut()?.plugin_views.open.insert(
            instance.clone(),
            Held {
                view: view.clone(),
                fields: Vec::new(),
                embeds: embeds::Held::default(),
                _said: said,
                _heads: heads,
            },
        );
        self.plugin_layer(cx);
        self.pick_part(&instance, cx);
        self.draw_plugin_view(&instance, cx);
        Some(view)
    }

    /// `view` goes on as that of `item` for `open`, which are its own but for what it is opened with (its params, the id
    /// /clear gave its session): whether it does. One of the first parts does not, which is told of them as it is made
    /// alone.
    pub(super) fn move_plugin_view(
        &mut self,
        view: &Entity<PluginView>,
        item: &Contributed,
        mut open: ViewOpen,
        cx: &mut Context<Self>,
    ) -> bool {
        if !view.read(cx).goes_on() || view.read(cx).item != *item {
            return false;
        }
        let Some(live) = self.live_mut() else { return false };
        let Some(info) = plugin(live, &item.plugin) else {
            return false;
        };
        open.id.clone_from(&item.contribution.id);
        open.settings = plugin_views::app_settings(info);
        let key = ViewKey::new(&item.plugin, &open);
        if live.plugin_views.all().any(|other| other.read(cx).key == key) {
            return false;
        }
        if view.update(cx, |view, _| view.moved(key, open)) {
            self.draw_plugin_view(&view.read(cx).instance.clone(), cx);
        }
        true
    }

    /// The view `instance` is no longer shown: its part forgets it.
    pub(super) fn close_plugin_view(&mut self, instance: &str, cx: &mut Context<Self>) {
        let view = self
            .live_mut()
            .and_then(|live| live.plugin_views.get(instance).cloned());
        let Some(view) = view else { return };
        // What was typed, and what waits for the answer to what was done before it, is told before that.
        let (rest, done) = view.update(cx, |view, cx| {
            view.leave(cx);
            view.leave_writing(cx);
            view.leaving()
        });
        let owner = view.read(cx).owner();
        // One that is back and has not answered yet has no view of this instance to tell.
        if !view.read(cx).away {
            // Before they are sent: that may fail at once.
            if let Some(live) = self.live_mut() {
                let done = done
                    .into_iter()
                    .map(|(n, drafts)| ((instance.to_owned(), n), (owner.clone(), drafts)));
                live.plugin_views.leaving.extend(done);
            }
            for (n, event) in rest {
                self.send_plugin_event(&view, n, event, cx);
            }
        }
        self.plugin_question_gone(instance, cx);
        let Some(live) = self.live_mut() else { return };
        let Some(held) = live.plugin_views.open.remove(instance) else {
            return;
        };
        // What the person did in it is answered still, and what that asks is done.
        (live.plugin_views.asked).retain(|_, asked| !matches!(asked, Asked::Render(of, _) if of.as_str() == instance));
        let view = held.view.read(cx);
        (live.plugin_views.origins).closed(instance, view.key.clone(), view.parts.current().cloned());
        leave_part(live, view);
        let asks = (live.plugin_views.dialogs.showing()).is_some_and(|showing| showing.instance == instance);
        if asks || live.plugin_views.notices.has(instance) {
            self.redraw_plugin_layer(cx);
        }
        self.plugin_view_let_go(held.embeds, cx);
        // The field with the keys may have gone with it.
        cx.notify();
    }

    /// The layer the views are drawn in, made as the first is opened.
    fn plugin_layer(&mut self, cx: &mut Context<Self>) -> Option<Entity<Layer>> {
        let root = cx.weak_entity();
        let live = self.live_mut()?;
        if live.plugin_views.layer.is_none() {
            let dialogs = live.plugin_views.dialogs.clone();
            live.plugin_views.layer = Some(cx.new(|_| Layer::new(root, dialogs)));
            cx.notify();
        }
        live.plugin_views.layer.clone()
    }

    /// The bubble, or the notices, changed: they are drawn again, and [`Root`] is not.
    fn redraw_plugin_layer(&mut self, cx: &mut Context<Self>) {
        if let Some(layer) = self.plugin_layer(cx) {
            layer.update(cx, |_, cx| cx.notify());
        }
    }
}

/// The part that draws `view` is told it is no longer shown, if it was ever asked for it.
fn leave_part(live: &Live, view: &PluginView) {
    if view.is_added() {
        // Its part keeps nothing of it.
        return;
    }
    // One that is away still has it, as gasho-hub counts them.
    let by = view.parts.current().filter(|_| view.asked).or(view.left.as_ref());
    match by {
        Some(Source::App) => live.plugin_views.apps.close(&view.key.plugin, &view.instance),
        Some(source) => {
            live.send(&ClientToHub::PluginViewClose {
                plugin: view.key.plugin.clone(),
                machine: source.machine().map(str::to_owned),
                instance: view.instance.clone(),
            })
            .ok();
        }
        None => {}
    }
}

/// Whether what is asked of the part that draws `view` reaches it now: an app part runs here.
fn reaches(live: &Live, view: &PluginView) -> bool {
    matches!(live.link, Link::Online) || view.parts.current() == Some(&Source::App)
}

/// The views' trees.
impl Root {
    /// The parts that can draw the view as the working servers and the plugins stand now, from the first of them; one
    /// that draws it already goes on. Whether another is to draw it from now on.
    fn pick_part(&mut self, instance: &str, cx: &mut Context<Self>) -> bool {
        let Some(live) = self.live_mut() else { return false };
        let Some(view) = live.plugin_views.get(instance).cloned() else {
            return false;
        };
        let info = plugin(live, &view.read(cx).key.plugin).filter(|info| info.enabled);
        let away = {
            let of = view.read(cx);
            let by_daemon = of.away || matches!(of.parts.current(), Some(Source::Daemon(_)));
            let machine =
                (of.open.view_for.machine()).and_then(|id| live.machines.list.iter().find(|machine| machine.id == id));
            info.zip(machine)
                .filter(|_| by_daemon && of.tree.is_some())
                .and_then(|(info, machine)| live.plugin_views.ran.why_away(info, machine))
        };
        let (sources, why) = {
            let of = view.read(cx);
            let (item, machine) = (&of.item, of.open.view_for.machine());
            let machines = &live.machines.list;
            match info {
                Some(info) => {
                    let sources =
                        plugin_views::sources(info, &item.contribution, item.place_part, true, machines, machine);
                    let sources = (of.tries).pick(info.hash.as_deref(), sources, of.tree.is_some());
                    let why = sources
                        .is_empty()
                        .then(|| plugin_views::no_part(info, &item.contribution, item.place_part, machines, machine));
                    // The conversation says that its working server is away, and the views in it do not again.
                    let said = (machines.iter().find(|server| Some(server.id.as_str()) == machine))
                        .filter(|_| ends::IN_CONVERSATION.contains(&of.open.slot.as_str()))
                        .map(plugin_views::not_connected);
                    (sources, why.filter(|why| said.as_ref() != Some(why)))
                }
                None => (Vec::new(), Some(plugin_views::no_part_runs())),
            }
        };
        let files = info.and_then(|info| info.hash.clone());
        let anew = view.update(cx, |view, _| view.tries.files(files));
        if sources.is_empty() && view.read(cx).tree.is_some() {
            // Its last tree stays, and nothing in it is pressed.
            let gone = if away == Some(Away::Offline) {
                Gone::Machine
            } else {
                Gone::Part
            };
            let stopped = match away {
                Some(Away::Offline) => None,
                Some(Away::Starting) => Some(plugin_views::starting()),
                Some(Away::Old) => Some(plugin_views::old_daemon()),
                None => why,
            };
            view.update(cx, |view, cx| {
                if view.parts.current().is_some() || !view.away {
                    view.went_away(gone, cx);
                }
                view.stopped_by(stopped, cx);
            });
            return false;
        }
        let kept = (view.read(cx).parts.current()).and_then(|now| sources.iter().position(|source| source == now));
        // One that was away, and is back, goes on with the view it had.
        let back = (view.read(cx).left.as_ref()).is_some_and(|left| sources.first() == Some(left));
        if kept.is_none() && !back {
            leave_part(live, view.read(cx));
        }
        let another = view.update(cx, |view, cx| match kept {
            Some(at) => {
                view.parts = ViewParts { sources, at };
                if anew {
                    view.made_anew();
                }
                anew
            }
            None => {
                view.part_changed(ViewParts::new(sources), why, cx);
                view.parts.current().is_some()
            }
        });
        if kept.is_none() {
            self.plugin_view_shows(&view, cx);
        }
        another
    }

    /// Asks the part that draws the view for its tree: once more after the one on its way, if one is.
    fn draw_plugin_view(&mut self, instance: &str, cx: &mut Context<Self>) {
        let narrow = self.sidebar.narrow;
        let view = self
            .live_mut()
            .and_then(|live| live.plugin_views.get(instance).cloned());
        let Some(view) = view else { return };
        let Some(source) = view.read(cx).parts.current().cloned() else {
            return;
        };
        if view.read(cx).is_added() && self.plugins_unseen() {
            return;
        }
        let told = self.plugin_told(&view.read(cx).key.plugin);
        let Some(live) = self.live_mut() else { return };
        let kept = (live.plugin_views.all())
            .filter(|other| **other != view)
            .map(|other| other.read(cx))
            .filter(|other| other.asked && !other.is_added() && other.parts.current() != Some(&Source::App))
            .count();
        if !view.read(cx).asked && source != Source::App && kept >= MOST {
            view.update(cx, |view, cx| view.trouble(i18n::text(TOO_MANY).into(), cx));
            return;
        }
        let session = told::session_key(live, &view.read(cx).open.view_for);
        let Some(n) = view.update(cx, |view, _| view.ask(narrow, session)) else {
            return;
        };
        let (plugin, open) = {
            let view = view.read(cx);
            (view.key.plugin.clone(), view.open.clone())
        };
        // The fields of its own that this device has a draft of, which go with what it is told of the app.
        let drafts = match &told {
            Some(_) => self.plugin_draft_keys(&view.read(cx).owner()),
            None => Vec::new(),
        };
        if source == Source::App {
            let told = told.map(|now| (now, drafts));
            if let Err(why) = self.render_app_part(&plugin, instance, n, &open, told, cx) {
                self.plugin_tree_said(instance, n, Err(why), cx);
            }
            return;
        }
        let Some(live) = self.live_mut() else { return };
        let request_id = format!("{instance}-render-{n}");
        let machine = source.machine().map(str::to_owned);
        let mut context = open.to_json();
        if let Some(told) = told {
            told.tell(&mut context["app"]);
            if !drafts.is_empty() {
                context["drafts"] = json!(drafts);
            }
        }
        let sent = if view.read(cx).is_added() {
            let (session_id, worktree) = open.view_for.of_list();
            live.send(&ClientToHub::PluginViewContributions {
                request_id: request_id.clone(),
                plugin,
                place: open.slot.clone(),
                machine,
                session_id,
                worktree,
                app: context["app"].take(),
            })
        } else {
            live.send(&ClientToHub::PluginViewRender {
                request_id: request_id.clone(),
                plugin,
                machine,
                instance: instance.to_owned(),
                view: context,
            })
        };
        match sent {
            Ok(()) => {
                (live.plugin_views.asked).insert(request_id.clone(), Asked::Render(instance.to_owned(), n));
                self.answer_late(request_id, TREE_WAIT, cx);
            }
            Err(e) => self.plugin_tree_said(instance, n, Err(e.to_string()), cx),
        }
    }

    /// What was asked of gasho-hub as `request_id` is answered by why there is no answer, once `wait` went by without
    /// one.
    fn answer_late(&mut self, request_id: String, wait: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |root, cx| {
            cx.background_executor().timer(wait).await;
            root.update(cx, |root, cx| {
                let asked = root
                    .live_mut()
                    .and_then(|live| live.plugin_views.asked.remove(&request_id));
                match asked {
                    Some(Asked::Render(instance, n)) => {
                        root.plugin_tree_said(&instance, n, Err(i18n::text(NO_ANSWER).into()), cx);
                    }
                    Some(Asked::Event(instance, n)) => {
                        root.plugin_event_said(&instance, n, Err(i18n::text(NO_ANSWER).into()), cx);
                    }
                    None => {}
                }
            })
            .ok();
        })
        .detach();
    }

    /// The render `n` of the view was answered: its tree with the revision of its parts, or why there is none.
    fn plugin_tree_said(&mut self, instance: &str, n: u64, tree: Result<(Value, u32), String>, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(view) = live.plugin_views.get(instance).cloned() else {
            return;
        };
        let online = reaches(live, view.read(cx));
        let waited = view.read(cx).away || view.read(cx).lost;
        let next = view.update(cx, |view, cx| {
            let next = view.tree_said(n, tree, cx);
            view.lost &= !online || view.waits_for_tree();
            next
        });
        if let Some(held) = live.plugin_views.open.get_mut(instance) {
            held.fields = view.read(cx).fields();
        }
        if next == Next::OtherPart {
            live.plugin_views.apps.close(&view.read(cx).key.plugin, instance);
        }
        let holds = view.read(cx).held();
        self.plugin_view_holds(instance, holds, cx);
        self.plugin_view_shows(&view, cx);
        if view.read(cx).wants_dialog().is_some() {
            // It is drawn over the app, and not with its view.
            self.redraw_plugin_layer(cx);
        }
        if waited && !(view.read(cx).away || view.read(cx).lost) {
            self.send_plugin_events(instance, cx);
        }
        // An app part that ended starts again as the view is opened, or as [`Root::app_parts_changed`] has it.
        let ended = next == Next::Again && self.app_part_ended(&view, cx);
        if next != Next::Nothing && !ended {
            self.draw_plugin_view(instance, cx);
        }
    }
}

/// What the person does in the views.
impl Root {
    fn plugin_view_said(&mut self, view: Entity<PluginView>, said: &Said, cx: &mut Context<Self>) {
        let instance = view.read(cx).instance.clone();
        match said {
            Said::Events => {
                self.plugin_events_done_here(&view, cx);
                self.send_plugin_events(&instance, cx);
            }
            Said::Again => self.draw_plugin_view(&instance, cx),
            Said::Resized => self.follow_end_of(&view, cx),
            Said::Go(to) => {
                let from = view.read(cx).key.clone();
                self.leaving_viewer(true, cx, |root, cx| root.go_to_target(&from, to, cx));
            }
            Said::Back(to) => {
                let from = view.read(cx).key.clone();
                self.leaving_viewer(true, cx, |root, cx| root.return_to_target(&from, to, cx));
            }
            Said::Fields => {
                let fields = view.read(cx).fields();
                if let Some(held) = (self.live_mut()).and_then(|live| live.plugin_views.open.get_mut(&instance)) {
                    held.fields = fields;
                }
            }
            Said::Errand(errand) => {
                self.leaving_viewer(true, cx, |root, cx| root.plugin_errand(&view, errand.clone(), cx));
            }
            Said::Ask(asked) => {
                if self
                    .live_mut()
                    .is_some_and(|live| live.plugin_views.get(&instance).is_some())
                {
                    let over = self.over_plugin_detail(cx);
                    self.open_dialog(Dialog::PluginButton(PluginButtonAsk { over, ..asked.clone() }), cx);
                }
            }
            Said::AskGone => self.plugin_question_gone(&instance, cx),
            Said::Keep => self.keep_plugin_views(cx),
            Said::Widths => self.plugin_widths_changed(&view, cx),
            Said::Failed(why) => {
                let plugin = view.read(cx).key.plugin.clone();
                self.plugin_failed_once(&plugin, why, cx);
            }
            Said::DraftsSent(sent) => {
                let owner = view.read(cx).owner();
                self.plugin_drafts_sent(&owner, &instance, sent, cx);
            }
        }
    }

    /// What the view `instance` asked about is gone: so is the question, with no answer.
    fn plugin_question_gone(&mut self, instance: &str, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut()
            && matches!(live.dialog(cx), Some(Dialog::PluginButton(asked)) if asked.instance == instance)
            && !self.back_to_plugin_detail(cx)
            && let Some(live) = self.live_mut()
        {
            live.drop_dialog(cx);
            cx.notify();
        }
    }

    /// The person said yes to a `confirm`: the view does what it asked about, if it is still open.
    pub(in crate::ui) fn plugin_button_yes(&mut self, cx: &mut Context<Self>) {
        let asked = match self.live_mut().and_then(|live| live.dialog(cx)) {
            Some(Dialog::PluginButton(asked)) if !asked.is_shut(cx) => asked.clone(),
            _ => return,
        };
        self.close_modal(cx);
        let view = self
            .live_mut()
            .and_then(|live| live.plugin_views.get(&asked.instance).cloned());
        if let Some(view) = view {
            view.update(cx, |view, cx| view.answered_yes(&asked, cx));
        }
    }

    /// Sends the view's next event to its part, unless one is on its way.
    fn send_plugin_events(&mut self, instance: &str, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(view) = live.plugin_views.get(instance).cloned() else {
            return;
        };
        if view.read(cx).away {
            // What changed goes once it is back.
            return;
        }
        if view.read(cx).parts.current().is_none() {
            view.update(cx, |view, _| view.lose_events());
            return;
        }
        let online = reaches(live, view.read(cx));
        let next = view.update(cx, |view, _| match (view.lost, online) {
            (false, _) => view.events.next_to_send(),
            // Once it is drawn again.
            (true, true) => None,
            // A press fails, and says why.
            (true, false) => view.events.press_to_send(),
        });
        if let Some((n, event)) = next {
            self.send_plugin_event(&view, n, event, cx);
        }
    }

    /// Sends the event `n` of `view` to its part.
    fn send_plugin_event(&mut self, view: &Entity<PluginView>, n: u64, event: Value, cx: &mut Context<Self>) {
        let (source, plugin, instance) = {
            let view = view.read(cx);
            let Some(source) = view.parts.current().cloned() else {
                return;
            };
            (source, view.key.plugin.clone(), view.instance.clone())
        };
        let instance = instance.as_str();
        let done = view.read(cx).events.done_as(n);
        self.plugin_event_from_here(instance, n, done, cx);
        if source == Source::App {
            self.app_part_event(&plugin, instance, n, event, cx);
            return;
        }
        let Some(live) = self.live_mut() else { return };
        let (session_id, worktree) = view.read(cx).open.view_for.of_list();
        let machine = source.machine().map(str::to_owned);
        let request_id = format!("{instance}-event-{n}");
        let sent = if view.read(cx).is_added() {
            live.send(&ClientToHub::PluginPlaceEvent {
                request_id: request_id.clone(),
                plugin,
                place: view.read(cx).key.slot.clone(),
                machine,
                session_id,
                worktree,
                event,
            })
        } else {
            live.send(&ClientToHub::PluginViewEvent {
                request_id: request_id.clone(),
                plugin,
                machine,
                instance: instance.to_owned(),
                session_id,
                event,
            })
        };
        match sent {
            Ok(()) => {
                (live.plugin_views.asked).insert(request_id.clone(), Asked::Event(instance.to_owned(), n));
                self.answer_late(request_id, EVENT_WAIT, cx);
            }
            Err(e) => self.plugin_event_said(instance, n, Err(e.to_string()), cx),
        }
    }

    /// The event `n` of the view was handled: what its handler asked of the screen is done and the view drawn again, or
    /// the part it was of says why it failed. What the person did meanwhile goes next. Of a view closed since, what it
    /// asked is done ([`Root::plugin_asks`]); why what the person did in it failed, or the button of a notice, a notice
    /// says.
    fn plugin_event_said(&mut self, instance: &str, n: u64, said: Result<Vec<Value>, String>, cx: &mut Context<Self>) {
        let by_button = notices::by_button(n);
        let leaving = self
            .live_mut()
            .and_then(|live| live.plugin_views.leaving.remove(&(instance.to_owned(), n)));
        match (leaving, &said) {
            (Some((owner, drafts)), Ok(_)) => self.plugin_drafts_sent(&owner, instance, &drafts, cx),
            (Some((owner, _)), Err(why)) => self.plugin_failed_closed(&owner.plugin, why, cx),
            (None, _) => {}
        }
        let Some((key, _)) = self.plugin_origin(instance, cx) else {
            return;
        };
        let view = self
            .live_mut()
            .and_then(|live| live.plugin_views.get(instance).cloned());
        let (actions, why) = match said {
            Ok(actions) => (Some(actions), None),
            Err(why) => (None, Some(why)),
        };
        if let Some(view) = &view
            && !by_button
            && !view.update(cx, |view, cx| view.event_said(n, why.clone(), cx))
        {
            return;
        }
        if let Some(actions) = actions {
            if self.plugin_asks(&key, instance, Some(n), &actions, cx) {
                self.tell_plugin_views(&key.plugin, Some(instance), cx);
            }
            // What is added to a list is read again as the plugin says that it changed.
            if !view.is_some_and(|view| view.read(cx).is_added()) {
                self.draw_plugin_view(instance, cx);
            }
        } else if let Some(live) = self.live_mut() {
            live.plugin_views.origins.answered(instance, n);
        }
        if !by_button {
            self.send_plugin_events(instance, cx);
        } else if let Some(why) = why {
            self.plugin_notice_of(why, Tone::Error, cx);
        }
    }
}

/// What gasho-hub tells.
impl Root {
    /// The plugins or the working servers changed: the app parts follow, and a view whose part no longer draws it, or
    /// that had none, goes to one that does.
    pub(super) fn plugin_views_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.plugin_views.ran.told(&live.machines.plugins);
        }
        let started_again = self.app_parts_changed(cx);
        self.session_list_changed(cx);
        self.plugin_pages_changed(cx);
        let Some(live) = self.live_mut() else { return };
        let views: Vec<_> = live.plugin_views.all().cloned().collect();
        for view in views {
            let (instance, of, app) = {
                let view = view.read(cx);
                let app = view.parts.current() == Some(&Source::App);
                (view.instance.clone(), view.key.plugin.clone(), app)
            };
            let info = self.live_mut().and_then(|live| plugin(live, &of).cloned());
            let settings = info.as_ref().map(plugin_views::app_settings);
            let mut changed = view.update(cx, |view, _| view.settings_changed(settings));
            if let Some(live) = self
                .live_mut()
                .filter(|_| view.read(cx).goes_on() || view.read(cx).is_added())
            {
                let view = view.read(cx);
                changed |= told::session_key(live, &view.open.view_for) != view.session;
            }
            // Its session goes on under the id /clear gave it: it is drawn for that as its place follows, not once more
            // for the one that is gone.
            let cleared = self.live_mut().is_some_and(|live| {
                let view_for = &view.read(cx).open.view_for;
                origin::view_for_now(live, view_for) != *view_for
            });
            let started_again = app && started_again.contains(&of);
            if started_again {
                view.update(cx, |view, _| view.made_anew());
            }
            // One whose app part ended, and is not started again yet, is told what changed once it is.
            changed &= !self.app_part_ended(&view, cx);
            let again = self.pick_part(&instance, cx) || changed || started_again;
            if again && !cleared {
                self.draw_plugin_view(&instance, cx);
            }
        }
        self.bubble_items_changed(cx);
        self.embeds_changed(cx);
    }

    /// No answer comes to what was asked of gasho-hub. Of what the person did with the button of a notice, or in a view
    /// closed since, a notice says so, once for each plugin; a view that is open says it itself. An app part, which this
    /// app runs, answers still.
    fn plugin_events_lost(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let asked = std::mem::take(&mut live.plugin_views.asked);
        let mut plugins = BTreeSet::new();
        for asked in asked.into_values() {
            let Asked::Event(instance, n) = asked else { continue };
            let by_button = notices::by_button(n);
            let left = self
                .live_mut()
                .and_then(|live| live.plugin_views.leaving.remove(&(instance.clone(), n)));
            if let Some((owner, _)) = left {
                plugins.insert(owner.plugin);
            } else if by_button && let Some((key, _)) = self.plugin_origin(&instance, cx) {
                plugins.insert(key.plugin);
            }
        }
        for plugin in plugins {
            self.plugin_failed_once(&plugin, &result_lost(), cx);
        }
    }

    /// The connection to gasho-hub ended: no answer comes to what was asked of it, nor to the app parts' calls.
    pub(super) fn plugin_views_lost(&mut self, cx: &mut Context<Self>) {
        self.session_list_lost();
        self.plugin_events_lost(cx);
        let Some(live) = self.live_mut() else { return };
        live.plugin_views.origins.lost();
        live.plugin_views.apps.connection_lost();
        for view in live.plugin_views.all() {
            if view.read(cx).parts.current() != Some(&Source::App) {
                view.update(cx, |view, cx| view.connection_lost(cx));
            }
        }
        self.plugin_sends_lost(cx);
        self.plugin_inputs_lost(cx);
    }

    /// The connection came back. gasho-hub forgot the views of the one before: their next render makes each of them
    /// again, by the same instance. An app part, which this app runs, still has its own.
    pub(super) fn plugin_views_connected(&mut self, cx: &mut Context<Self>) {
        self.plugin_views_lost(cx);
        self.draw_plugin_views(|view| view.parts.current() != Some(&Source::App), cx);
        self.sync_talks(cx);
        self.ask_session_list(cx);
    }

    /// Draws again the views `which` says.
    fn draw_plugin_views(&mut self, which: impl Fn(&PluginView) -> bool, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let views: Vec<_> = (live.plugin_views.all())
            .map(|view| view.read(cx))
            .filter(|view| which(view))
            .map(|view| view.instance.clone())
            .collect();
        for instance in views {
            self.draw_plugin_view(&instance, cx);
        }
    }

    /// The part `source` of `plugin` says the view `instance` changed, or no longer has it (`anew`).
    fn plugin_view_invalidated(
        &mut self,
        plugin: &str,
        instance: &str,
        source: &Source,
        anew: bool,
        cx: &mut Context<Self>,
    ) {
        let view = self
            .live_mut()
            .and_then(|live| live.plugin_views.get(instance).cloned())
            .filter(|view| {
                let view = view.read(cx);
                view.key.plugin == plugin && view.parts.current() == Some(source)
            });
        let Some(view) = view else { return };
        if anew {
            view.update(cx, |view, _| view.made_anew());
        }
        self.draw_plugin_view(instance, cx);
    }

    /// What gasho-hub said that is the plugins' views': whether it was.
    pub(super) fn plugin_view_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        if self.session_list_message(message, cx) {
            return true;
        }
        // Of a daemon part on a working server, or of the hub part.
        let source = |machine: &Option<String>| machine.clone().map_or(Source::Hub, Source::Daemon);
        let Some(live) = self.live_mut() else { return false };
        match message {
            HubToClient::PluginViewTree {
                request_id,
                revision,
                tree,
                error,
            } => {
                let Some(Asked::Render(instance, n)) = live.plugin_views.asked.remove(request_id) else {
                    return false;
                };
                let tree = match (tree, error) {
                    (_, Some(why)) => Err(why.clone()),
                    (Some(tree), None) => Ok((tree.clone(), revision.unwrap_or(1))),
                    (None, None) => Err(gasho_gpui::plugin_tree::bad_tree()),
                };
                self.plugin_tree_said(&instance, n, tree, cx);
            }
            HubToClient::PluginViewResult {
                request_id,
                screen,
                error,
            } => {
                let Some(Asked::Event(instance, n)) = live.plugin_views.asked.remove(request_id) else {
                    return false;
                };
                let said = match error {
                    Some(why) => Err(why.clone()),
                    None => Ok(screen.clone()),
                };
                self.plugin_event_said(&instance, n, said, cx);
            }
            HubToClient::PluginViewInvalidate {
                plugin,
                machine,
                instance,
                anew,
            } => self.plugin_view_invalidated(plugin, instance, &source(machine), *anew, cx),
            HubToClient::PluginViewScreen {
                plugin,
                machine,
                instance,
                actions,
            } => self.plugin_view_asks(plugin, &source(machine), instance, actions, cx),
            HubToClient::PluginViewRefresh { plugin, machine } => {
                live.plugin_views.apps.refreshed(plugin);
                let source = source(machine);
                self.draw_plugin_views(
                    |view| view.key.plugin == *plugin && view.parts.current() == Some(&source),
                    cx,
                );
            }
            _ => return false,
        }
        true
    }
}

/// The keys.
impl Root {
    /// Whether the person is typing: in a text field, in a terminal, of the app's own or of a view, or in the browser's
    /// page. The message box,
    /// which the app gives the keys when nothing else has them, is not typed in while it is empty.
    fn types(&self, window: &Window, cx: &App) -> bool {
        let waits = || {
            let input = self.message_box(cx).read(cx);
            input.text().is_empty() && input.focus_handle(cx).is_focused(window)
        };
        let in_field = (window.context_stack().iter()).any(|context| context.contains("TextInput"));
        (in_field && !waits()) || self.keys_go_out(window, cx)
    }

    fn plugin_views(&self) -> Option<&Views> {
        match &self.screen {
            Screen::Connected(live) => Some(&live.plugin_views),
            _ => None,
        }
    }

    /// Whether the keys belong to what is Gasho's own and open over a view: one in the detail of the plugin `detail`
    /// ([`PluginView::detail`]) is not under that.
    pub(super) fn is_over_plugin_view(&self, detail: Option<&str>, cx: &App) -> bool {
        let within =
            detail.is_some() && matches!(&self.screen, Screen::Connected(live) if detail_shown(live, cx) == detail);
        if within {
            self.keys_over_dialogs(cx)
        } else {
            self.own_keys(cx)
        }
    }

    /// The dialog of a view that shows over the app.
    fn plugin_dialog(&self) -> Option<layer::Showing> {
        self.plugin_views()?.dialogs.showing()
    }

    /// The keys while a view's dialog shows over the app: Tab goes round what it holds, or what is open in it, and Esc
    /// closes the innermost of that. Whether it does; no other key does anything behind it either.
    pub(super) fn plugin_dialog_key(&self, key: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((view, showing)) = self.plugin_views().and_then(Views::with_dialog) else {
            return false;
        };
        if self.is_over_plugin_view(view.read(cx).detail(), cx) {
            return false;
        }
        let m = key.keystroke.modifiers;
        if showing.is_shut(cx) || m.control || m.alt || m.platform || m.function {
            return true;
        }
        match key.keystroke.key.as_str() {
            "tab" => {
                let around = (view.read(cx).window_in_focus(window, cx)).unwrap_or_else(|| showing.focus.clone());
                self.tab_round(&around, m.shift, window, cx);
            }
            "escape" => {
                view.clone().update(cx, |view, cx| {
                    if !view.close_inner(cx) {
                        view.close_dialog(cx);
                    }
                });
            }
            _ => return true,
        }
        cx.stop_propagation();
        true
    }

    /// Tab (Shift+Tab `back`) goes round the controls in `around`.
    fn tab_round(&self, around: &FocusHandle, back: bool, window: &mut Window, cx: &mut App) {
        round_until(back, window, cx, |window, cx| {
            around.contains_focused(window, cx) && !around.is_focused(window)
        });
        focus_ring::moved_by_key(window, cx);
        self.reveal_in_plugin_view(window, cx);
    }

    /// Tab goes round the small window of a view that has the keys: whether it did.
    pub(super) fn tab_plugin_window(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let around = self.plugin_views().and_then(|views| {
            views.all().find_map(|view| {
                let view = view.read(cx);
                let around = view.window_in_focus(window, cx)?;
                (!self.is_over_plugin_view(view.detail(), cx)).then_some(around)
            })
        });
        let Some(around) = around else { return false };
        self.tab_round(&around, back, window, cx);
        true
    }

    /// Esc in the detail of a plugin: closes the innermost of what is open in the views of its settings. Whether there
    /// was one.
    pub(super) fn escape_plugin_settings(&self, cx: &mut Context<Self>) -> bool {
        let Some(views) = self.plugin_views() else {
            return false;
        };
        let mut within: Vec<_> = views.all().cloned().collect();
        within.retain(|view| {
            let detail = view.read(cx).detail();
            detail.is_some() && !self.is_over_plugin_view(detail, cx)
        });
        (within.iter()).any(|view| view.update(cx, |view, cx| view.close_inner(cx)))
    }

    /// Esc: closes the list open in the view that has the keys, or else the bubble, or else the panel with the keys, or the
    /// panel beside a plugin's page. Whether it did.
    pub(super) fn escape_plugin_views(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(views) = self.plugin_views() else {
            return false;
        };
        let bubble = views.bubble.view().and_then(|instance| views.get(instance));
        let keyed = (views.all().find(|view| view.read(cx).focused(window, cx)))
            .or(bubble)
            .cloned();
        keyed.is_some_and(|view| view.update(cx, |view, cx| view.close_inner(cx)))
            || self.close_bubble(cx)
            || self.escape_plugin_panel(window, cx)
            || (!self.keys_owned(cx) && self.close_page_panel(cx))
    }

    /// What had the keys in a view is no longer drawn (a button its new tree has not): the view around it takes them.
    /// So does the bubble as the menu's item pressed gives way to its view, and the screen as the bubble is closed.
    pub(super) fn plugin_focus_lost(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(views) = self.plugin_views() else {
            return false;
        };
        // What had them in the dialog is gone: they stay in that.
        if let Some((view, showing)) = views.with_dialog()
            && self.focus.contains(&showing.focus, window)
            && (window.focused(cx).is_none() || view.read(cx).holds_lost_focus(window))
        {
            window.focus(&showing.focus, cx);
            window.on_next_frame(|window, _| window.refresh());
            return true;
        }
        // The field that had them is gone: the screen's own takes them as it is drawn.
        if window.focused(cx).is_none() && !views.open.is_empty() {
            cx.notify();
            window.on_next_frame(|window, _| window.refresh());
            return true;
        }
        if views.bubble.holds_lost_focus(window) {
            match views.bubble.around().filter(|focus| self.focus.contains(focus, window)) {
                Some(focus) => window.focus(focus, cx),
                None => window.blur(cx),
            }
            window.on_next_frame(|window, _| window.refresh());
            return true;
        }
        let held = views.all().find(|view| view.read(cx).holds_lost_focus(window));
        let around = (self.panel_over_focused(window, cx)).or_else(|| held.map(|view| view.read(cx).focus.clone()));
        let Some(focus) = around else {
            return false;
        };
        if !self.focus.contains(&focus, window) {
            return false;
        }
        window.focus(&focus, cx);
        window.on_next_frame(|window, _| window.refresh());
        true
    }

    /// Brings the control of a view that Tab came to into the room the view is scrolled in.
    pub(super) fn reveal_in_plugin_view(&self, window: &Window, cx: &App) {
        if let Some(views) = self.plugin_views() {
            for view in views.all() {
                view.read(cx).reveal_focused(window, cx);
            }
        }
    }
}
