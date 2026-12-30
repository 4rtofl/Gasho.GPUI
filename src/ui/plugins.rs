// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins screen, as gasho-web's `views/plugins.tsx`: the plugins installed on gasho-hub (to turn on and off, update,
//! remove and set), and the plugins of GashoPlugins' catalog by genre (to search and add). What a plugin's web part and
//! daemon part do is not run here: this app only manages them (4rtofl/Gasho.GPUI#53).

use crate::ui::theme::{SURFACE, rgb};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::plugin::{
    self, DaemonStateText as _, PluginCatalog, PluginDaemonState, PluginInfo, PluginSetting, SettingKind, UpdateAll,
    UpdateTarget,
};
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo, not_connected, result_lost};
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, FontWeight, KeyDownEvent, Rgba, SharedString, Stateful,
    Subscription, Task, Window, div, prelude::*, px,
};
use serde_json::Value;

use super::anim::{self, HoverColorsExt, Hovered, Slots};
use super::devices::{note, row};
use super::dialogs::{Dialog, PluginAsk};
use super::icons::icon;
use super::input::{InputEvent, Placeholder, TextInput};
use super::select::{OnPick, SelectOption, select};
use super::settings::Settings;
use super::tab_stops::Stops;
use super::theme::{
    AMBER_400, BACKGROUND, EMERALD_400, FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_2XL, RADIUS_LG, RED_400,
    SKY_400, TwText, alpha, border, border_hover,
};
use super::{Link, Live, Root, Route, Screen};

mod view;

pub(super) use view::PluginsView;

/// Adding and updating fetch the plugin's file first (gasho-hub gives up after 2 minutes).
const INSTALL_WAIT: Duration = Duration::from_secs(150);
const CHANGE_WAIT: Duration = Duration::from_secs(20);

/// What a plugin is being asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Op {
    Enable,
    Setting,
    /// 「入れる」 of the grid of cards.
    Put,
    Update,
    Remove,
}

impl Op {
    fn wait(self) -> Duration {
        match self {
            Self::Put | Self::Update => INSTALL_WAIT,
            _ => CHANGE_WAIT,
        }
    }

    pub(super) fn failure(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Enable | Self::Setting => "common-not-changed",
            Self::Put => "plugins-not-installed-now",
            Self::Update => "plugins-not-updated",
            Self::Remove => "plugins-not-removed",
        })
    }
}

/// The command a plugin is waiting for the answer to. A timer gives up on it.
pub(super) struct Pending {
    request_id: String,
    pub(super) op: Op,
    _timeout: Task<()>,
}

/// A setting asked to be changed: its key, and for a text or number setting, the text of its field as it was sent.
struct Asked {
    key: String,
    typed: Option<String>,
}

/// Makes a command of its request's id.
type Build = Box<dyn FnOnce(String) -> ClientToHub>;

/// The input of a text or number setting, and the subscription that saves it on Enter and as it loses the focus.
struct Field {
    input: Entity<TextInput>,
    /// The text as it was last saved or shown: losing the focus saves only what was typed since.
    saved: String,
    /// The value gasho-hub keeps, as it was last shown: a field shows it again only as it changes.
    kept: String,
    _submit: Subscription,
}

/// What the プラグイン screen keeps and shows ([`PluginsView`]), and the settings of the plugins with it.
pub(super) struct Plugins {
    /// The search box of the grid of cards.
    pub(super) search: Entity<TextInput>,
    /// By plugin id: one command at a time for each.
    pub(super) pending: HashMap<String, Pending>,
    /// By plugin id: why the last command failed.
    pub(super) errors: HashMap<String, SharedString>,
    /// By plugin id and setting key: why a setting could not be changed, said under it (gasho-web's `SettingRow`).
    pub(super) setting_errors: HashMap<(String, String), SharedString>,
    /// By plugin id: the setting its command waited for changes.
    setting_sent: HashMap<String, Asked>,
    /// By plugin id: the changes of its settings that wait for the command before them, the last of each setting.
    changes: HashMap<String, VecDeque<(Asked, Build)>>,
    /// The plugins whose settings are open.
    open: HashSet<String>,
    /// By plugin id and setting key.
    fields: HashMap<(String, String), Field>,
    /// 「すべて更新」: the run under way, or the last one, whose failures the cards keep saying until the next.
    pub(super) all: Option<UpdateAll>,
    /// What the grid of cards keeps.
    pub(super) grid: super::plugins_grid::Grid,
}

impl Plugins {
    fn new(cx: &mut Context<PluginsView>) -> Self {
        let search = cx.new(|cx| {
            TextInput::new(false, "", Placeholder::Text("plugins-search"), cx)
                .search()
                .pass_tab()
        });
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self {
            search,
            pending: HashMap::new(),
            errors: HashMap::new(),
            setting_errors: HashMap::new(),
            setting_sent: HashMap::new(),
            changes: HashMap::new(),
            open: HashSet::new(),
            fields: HashMap::new(),
            all: None,
            grid: super::plugins_grid::Grid {
                tab_focus: Some(cx.focus_handle().tab_stop(true)),
                detail_focus: Some(cx.focus_handle()),
                ..Default::default()
            },
        }
    }

    pub(super) fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> + use<'_> {
        std::iter::once(&self.search).chain(self.fields.values().map(|f| &f.input))
    }

    /// The fields of the text and number settings in the sections open on the settings screen.
    pub(super) fn setting_inputs<'a>(&'a self, settings: &'a Settings) -> impl Iterator<Item = &'a Entity<TextInput>> {
        (self.fields.iter())
            .filter(|((plugin, _), _)| settings.shows_plugin(plugin))
            .map(|(_, field)| &field.input)
    }

    /// What was waited for will not be answered: the connection is gone. The removals and the settings' changes that
    /// waited are not sent on the next one, and 「すべて更新」 does not go on.
    pub(super) fn connection_lost(&mut self) {
        let requests: Vec<String> = self.pending.values().map(|p| p.request_id.clone()).collect();
        for request_id in requests {
            let finished = self.finish(&request_id, false, Some(result_lost().into()));
            if let Some((plugin, _)) = finished
                && self.grid.removal.sent.remove(&plugin)
            {
                self.errors.insert(plugin, result_lost().into());
            }
        }
        for (plugin, changes) in self.changes.drain() {
            for (asked, _) in changes {
                self.setting_errors
                    .insert((plugin.clone(), asked.key), result_lost().into());
            }
        }
        self.leave();
    }

    /// Leaving the screen: the plugin being updated by 「すべて更新」 goes on, the rest are not started.
    fn leave(&mut self) {
        if let Some(all) = &mut self.all {
            all.cancel();
        }
    }

    pub(super) fn updating_all(&self) -> bool {
        self.all.as_ref().is_some_and(|all| !all.is_finished())
    }

    /// What 「すべて更新」 updates now: none that is being removed, as its card shows no update.
    pub(super) fn update_targets(&self, live: &Live) -> Vec<UpdateTarget> {
        let removed = self.grid.removal.hidden();
        let mut targets = plugin::update_targets(&live.machines.plugins, live.machines.catalog.as_ref());
        targets.retain(|t| !removed.contains(&t.id));
        targets
    }

    /// The text last sent, or waiting to be, for the setting `key` of `plugin`.
    fn asked_text(&self, plugin: &str, key: &str) -> Option<&str> {
        let waiting = self.changes.get(plugin).into_iter().flatten().map(|(asked, _)| asked);
        (self.setting_sent.get(plugin).into_iter())
            .chain(waiting)
            .rfind(|asked| asked.key == key)?
            .typed
            .as_deref()
    }

    /// Ends the wait for `request_id`: it went (`ok`), or not for `why` (if it says). A failure is kept for the plugin, as
    /// what was asked when `why` is none; but 「すべて更新」 keeps how the plugin it updates went. One not removed is
    /// shown as installed again. The plugin and what it was asked, if it was waited for.
    fn finish(&mut self, request_id: &str, ok: bool, why: Option<String>) -> Option<(String, Op)> {
        let plugin = self
            .pending
            .iter()
            .find(|(_, p)| p.request_id == request_id)
            .map(|(plugin, _)| plugin.clone())?;
        let pending = self.pending.remove(&plugin)?;
        let in_all = self
            .all
            .as_mut()
            .is_some_and(|all| all.answered(request_id, ok, why.as_deref()));
        if !ok && !in_all {
            let error = why.unwrap_or_else(|| pending.op.failure().into());
            self.fail(&plugin, pending.op, error.into());
        } else if let Some(asked) = self.setting_sent.remove(&plugin)
            && let Some(typed) = asked.typed
            && let Some(field) = self.fields.get_mut(&(plugin.clone(), asked.key))
        {
            field.saved = typed;
        }
        if !ok && pending.op == Op::Remove {
            self.grid.removal.sent.remove(&plugin);
        }
        Some((plugin, pending.op))
    }

    /// Says why `op` failed: under the setting it changed, else on the plugin's card.
    fn fail(&mut self, plugin: &str, op: Op, error: SharedString) {
        match self.setting_sent.remove(plugin).filter(|_| op == Op::Setting) {
            Some(asked) => self.setting_errors.insert((plugin.to_owned(), asked.key), error),
            None => self.errors.insert(plugin.to_owned(), error),
        };
    }

    fn forget(&mut self, plugin: &str) {
        self.open.remove(plugin);
        self.fields.retain(|(id, _), _| id != plugin);
        self.setting_errors.retain(|(id, _), _| id != plugin);
    }
}

impl Root {
    /// Leaving the plugins screen: 「すべて更新」 starts no other, and what waits to be removed is removed now.
    pub(super) fn plugins_leave(&mut self, cx: &mut Context<Self>) {
        self.change_plugins(cx, Plugins::leave);
        self.grid_leave(cx);
    }

    pub(super) fn plugins_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::Plugins)
    }

    pub(super) fn plugins_reset(&mut self, cx: &mut Context<Self>) {
        self.plugins.update(cx, PluginsView::reset);
    }

    /// What the screen keeps.
    pub(super) fn plugins_page<'a>(&self, cx: &'a App) -> &'a Plugins {
        &self.plugins.read(cx).page
    }

    /// `change` of what the screen keeps, which by itself draws nothing again ([`Self::plugins_changed`]).
    pub(super) fn change_plugins<T>(&self, cx: &mut App, change: impl FnOnce(&mut Plugins) -> T) -> T {
        self.plugins.update(cx, |plugins, _| change(&mut plugins.page))
    }

    /// What the screen keeps changed, and is drawn again where it shows: on the screen alone or in the settings, unless a
    /// plugin's detail is open, which is drawn as the window's state is.
    pub(super) fn plugins_changed(&self, cx: &mut Context<Self>) {
        if super::trial::settings_shown(self) && !self.dialog_open(cx) {
            self.update_settings(cx, |_| ());
            // Behind them, where they are a dialog.
            if self.plugins_open() {
                self.plugins.update(cx, |_, cx| cx.notify());
            }
        } else if self.plugins_open() && !self.modal_open(cx) {
            self.plugins.update(cx, |_, cx| cx.notify());
        } else {
            cx.notify();
        }
    }

    /// Asks gasho-hub to read the catalog again: if it is older than 10 minutes, or now (`refresh`).
    pub(super) fn request_catalog(&mut self, refresh: bool, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            live.send(&ClientToHub::PluginCatalogGet { refresh }).ok();
            self.plugins_changed(cx);
        }
    }

    /// Sends one command about `plugin`, and waits for its `plugin.result` (`plugins_result`): the request id, or why it
    /// could not be sent. None while the plugin waits for another.
    fn send_plugin_command(
        &mut self,
        plugin: &str,
        op: Op,
        build: impl FnOnce(String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<Result<String, String>> {
        if self.plugins_page(cx).pending.contains_key(plugin) {
            return None;
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if live.send(&build(request_id.clone())).is_err() {
            return Some(Err(not_connected().into()));
        }
        let id = request_id.clone();
        let timer = cx.background_executor().timer(op.wait());
        let timeout = cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                let no_answer = i18n::text("common-no-reply").into();
                let finished = this.change_plugins(cx, |page| page.finish(&id, false, Some(no_answer)));
                if let Some((plugin, op)) = finished {
                    this.plugin_free(&plugin, op, cx);
                }
            })
            .ok();
        });
        let pending = Pending {
            request_id: request_id.clone(),
            op,
            _timeout: timeout,
        };
        self.change_plugins(cx, |page| page.pending.insert(plugin.to_owned(), pending));
        Some(Ok(request_id))
    }

    /// Sends one command about `plugin` from its card: why it could not be sent is said on the card.
    pub(super) fn plugin_command(
        &mut self,
        plugin: &str,
        op: Op,
        build: impl FnOnce(String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) {
        if self.plugins_page(cx).pending.contains_key(plugin) {
            return;
        }
        self.change_plugins(cx, |page| page.errors.remove(plugin));
        if let Some(Err(e)) = self.send_plugin_command(plugin, op, build, cx) {
            self.change_plugins(cx, |page| page.fail(plugin, op, e.into()));
        }
        self.plugins_changed(cx);
    }

    pub(super) fn plugins_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let why = result.error.clone().filter(|e| !e.is_empty());
        let finished = self.change_plugins(cx, |page| {
            let in_all = page.all.as_ref().is_some_and(|all| all.waits_for(request_id));
            let (plugin, op) = page.finish(request_id, result.ok, why)?;
            if result.ok && op == Op::Remove {
                page.forget(&plugin);
                page.changes.remove(&plugin);
            }
            Some((plugin, op, in_all))
        });
        let Some((plugin, op, in_all)) = finished else {
            return;
        };
        if result.ok && !in_all && matches!(op, Op::Put | Op::Update) {
            self.grid_done(&plugin, op == Op::Put, cx);
        }
        self.plugin_free(&plugin, op, cx);
    }

    /// `plugin` waits for no command now, as `op` ended: what waited for that goes on, its removal first.
    fn plugin_free(&mut self, plugin: &str, op: Op, cx: &mut Context<Self>) {
        if op != Op::Remove && self.plugins_page(cx).grid.removal.sent.contains(plugin) {
            self.grid_send_removal(plugin, cx);
        }
        self.send_plugin_changes(plugin, cx);
        self.plugins_update_all_step(cx);
        self.plugins_changed(cx);
    }

    fn start_plugin_update_all(&mut self, targets: Vec<UpdateTarget>, cx: &mut Context<Self>) {
        if targets.is_empty() || self.plugins_page(cx).updating_all() {
            return;
        }
        self.change_plugins(cx, |page| {
            for target in &targets {
                page.errors.remove(&target.id);
            }
            page.all = Some(UpdateAll::new(targets));
        });
        self.plugins_update_all_step(cx);
    }

    /// Goes on with 「すべて更新」: once none is being updated, sends the next plugin's `plugin.update`, skipping those
    /// updated or removed meanwhile, leaving for later those that wait for another command, and going on past one that
    /// cannot be sent.
    fn plugins_update_all_step(&mut self, cx: &mut Context<Self>) {
        if !self.plugins_page(cx).updating_all() {
            return;
        }
        loop {
            let Screen::Connected(live) = &self.screen else {
                return;
            };
            let still: HashSet<String> = (self.plugins_page(cx).update_targets(live).into_iter())
                .map(|t| t.id)
                .collect();
            let next = self.change_plugins(cx, |Plugins { all, pending, .. }| {
                all.as_mut()?
                    .begin_next_free(|t| still.contains(&t.id), |t| pending.contains_key(&t.id))
            });
            let Some(target) = next else {
                break;
            };
            let id = target.id.clone();
            let sent = self.send_plugin_command(
                &target.id,
                Op::Update,
                |request_id| ClientToHub::PluginUpdate { request_id, plugin: id },
                cx,
            );
            let Some(sent) = sent else {
                return;
            };
            self.change_plugins(cx, |page| match (&mut page.all, sent) {
                (Some(all), Ok(request_id)) => all.sent(request_id),
                (Some(all), Err(why)) => all.send_failed(&why),
                (None, _) => {}
            });
        }
        self.plugins_changed(cx);
    }

    pub(super) fn set_plugin_enabled(&mut self, plugin: &str, enabled: bool, cx: &mut Context<Self>) {
        let id = plugin.to_owned();
        self.plugin_command(
            plugin,
            Op::Enable,
            |request_id| ClientToHub::PluginEnable {
                request_id,
                plugin: id,
                enabled,
            },
            cx,
        );
    }

    pub(super) fn update_plugin(&mut self, plugin: &str, cx: &mut Context<Self>) {
        if self.plugins_page(cx).updating_all() {
            return;
        }
        self.change_plugins(cx, |page| {
            if let Some(all) = &mut page.all {
                all.forget(plugin);
            }
        });
        let id = plugin.to_owned();
        self.plugin_command(
            plugin,
            Op::Update,
            |request_id| ClientToHub::PluginUpdate { request_id, plugin: id },
            cx,
        );
    }

    fn set_plugin_setting(&mut self, plugin: &str, key: &str, value: Value, cx: &mut Context<Self>) {
        self.save_plugin_setting(plugin, key, value, None, cx);
    }

    /// Saves `value` for a setting: `typed` in its field, if it has one.
    fn save_plugin_setting(
        &mut self,
        plugin: &str,
        key: &str,
        value: Value,
        typed: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let (id, setting) = (plugin.to_owned(), key.to_owned());
        let build = move |request_id| ClientToHub::PluginSetting {
            request_id,
            plugin: id,
            key: setting,
            value: Some(value),
        };
        let key = key.to_owned();
        self.change_plugin(plugin, Asked { key, typed }, Box::new(build), cx);
    }

    /// Stores a value shared by the clients of a plugin (its web part's `useSharedState`), as its settings are stored.
    pub(super) fn set_plugin_shared(&mut self, plugin: &str, key: &str, value: Value, cx: &mut Context<Self>) {
        let (id, shared) = (plugin.to_owned(), key.to_owned());
        let build = move |request_id| ClientToHub::PluginShared {
            request_id,
            plugin: id,
            key: shared,
            value,
        };
        // Said under its control in the settings, as a setting's failure is.
        let (key, typed) = (key.to_owned(), None);
        self.change_plugin(plugin, Asked { key, typed }, Box::new(build), cx);
    }

    /// Sends the change of a setting once `plugin` waits for no other command (gasho-web sends each at once), in place
    /// of one of the same setting that waits still.
    fn change_plugin(&mut self, plugin: &str, asked: Asked, build: Build, cx: &mut Context<Self>) {
        self.change_plugins(cx, |page| {
            page.errors.remove(plugin);
            page.setting_errors.remove(&(plugin.to_owned(), asked.key.clone()));
            let changes = page.changes.entry(plugin.to_owned()).or_default();
            changes.retain(|(other, _)| other.key != asked.key);
            changes.push_back((asked, build));
        });
        self.send_plugin_changes(plugin, cx);
    }

    /// Sends the next change of the settings of `plugin` that waits, unless it waits for a command: one that cannot be
    /// sent is said under its setting, and the next is.
    fn send_plugin_changes(&mut self, plugin: &str, cx: &mut Context<Self>) {
        let next = |page: &mut Plugins| {
            if page.pending.contains_key(plugin) {
                return None;
            }
            let (asked, build) = page.changes.get_mut(plugin)?.pop_front()?;
            // Why the change before it of the same setting failed.
            page.setting_errors.remove(&(plugin.to_owned(), asked.key.clone()));
            page.setting_sent.insert(plugin.to_owned(), asked);
            Some(build)
        };
        while let Some(build) = self.change_plugins(cx, next) {
            // Not `plugin_command`: why the plugin was not removed stays on its card.
            if let Some(Err(e)) = self.send_plugin_command(plugin, Op::Setting, build, cx) {
                let error = plugin::failed_why(&Op::Setting.failure(), &e.to_string());
                self.change_plugins(cx, |page| page.fail(plugin, Op::Setting, error.into()));
            }
        }
        self.plugins_changed(cx);
    }

    /// Saves what was typed for a text or number setting: on Enter, and as it loses the focus (`onBlur`) when something
    /// was typed since it was last saved, or it could not be (`typed`); not while the same is being saved already.
    fn save_plugin_text(&mut self, plugin: &str, key: &str, typed: bool, cx: &mut Context<Self>) {
        let at = (plugin.to_owned(), key.to_owned());
        let page = self.plugins_page(cx);
        let Some(field) = page.fields.get(&at) else {
            return;
        };
        let field_input = field.input.clone();
        let input = field_input.read(cx);
        if input.is_composing() {
            return;
        }
        let text = input.text().to_owned();
        let done = match page.asked_text(plugin, key) {
            Some(asked) => text == asked,
            None => typed && text == field.saved && !page.setting_errors.contains_key(&at),
        };
        if done {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let kind = live
            .machines
            .plugins
            .iter()
            .find(|i| i.id == plugin)
            .and_then(|i| i.manifest.settings.iter().find(|(k, _)| k == key))
            .map(|(_, s)| &s.kind);
        let value = match kind {
            Some(SettingKind::Number { .. }) => match plugin::parse_number(&text) {
                Ok(value) => value,
                Err(why) => {
                    self.change_plugins(cx, |page| page.setting_errors.insert(at, why.into()));
                    self.plugins_changed(cx);
                    return;
                }
            },
            Some(SettingKind::String { .. }) => Value::String(text.clone()),
            _ => return,
        };
        // As it is saved: "09" is 9.
        let saved = plugin::setting_text(Some(&value));
        if saved != text {
            field_input.update(cx, |input, cx| input.set_text(&saved, cx));
        }
        self.save_plugin_setting(plugin, key, value, Some(saved), cx);
    }

    /// ↑ and ↓ in the field of a number setting: a step up or down, which is saved as what is typed is.
    fn step_plugin_number(
        &mut self,
        plugin: &str,
        key: &str,
        kind: &SettingKind,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) {
        let up = match event.keystroke.key.as_str() {
            "up" => true,
            "down" => false,
            _ => return,
        };
        let at = (plugin.to_owned(), key.to_owned());
        let Some(field) = self.plugins_page(cx).fields.get(&at) else {
            return;
        };
        let input = field.input.read(cx);
        if event.keystroke.modifiers.modified() || input.is_composing() {
            return;
        }
        if let Some(text) = plugin::step_number(kind, input.text(), &field.saved, up) {
            field.input.clone().update(cx, |input, cx| input.set_text(&text, cx));
        }
        cx.stop_propagation();
    }

    /// Opens or folds a plugin's settings. Opened, each text or number setting has an input with its value now.
    /// Opens a plugin's settings, on the settings screen at its section (gasho-web's `#/settings/p/<plugin>`).
    pub(super) fn open_plugin_settings(&mut self, plugin: &str, cx: &mut Context<Self>) {
        self.go(Route::Settings, cx);
        self.change_settings(cx, |settings| settings.show_plugin(plugin));
        cx.notify();
    }

    /// Draws with the theme in use ([`super::trial::theme_in_use`]): the theme plugin enabled (P16), as gasho-web's
    /// `plugins/theme.ts` does on `snapshot` and `plugins`. The windows are drawn again in its colors, and they are kept
    /// for the next start, so that it opens in them. As gasho-web's localStorage, a file that cannot be written leaves the
    /// next start in Gasho's own colors at first.
    pub(super) fn apply_theme(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let values = super::trial::theme_in_use(self, &live.machines.plugins);
        if super::theme::draw_with(&values, cx) {
            self.save_config(|saved| saved.theme = values).ok();
        }
    }

    /// Makes the fields of the text and number settings of the plugins the settings screen shows, with their values,
    /// and forgets those of the plugins it no longer shows (gasho-web's sections are drawn anew).
    pub(super) fn plugin_fields(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        // A plugin removed is no longer hidden by the grid: installed again later, it shows.
        let installed: HashSet<String> = live.machines.plugins.iter().map(|i| i.id.clone()).collect();
        let shown: Vec<String> = with_settings(live).iter().map(|info| info.id.clone()).collect();
        self.change_plugins(cx, |page| {
            page.grid.removal.sent.retain(|id| installed.contains(id));
            let gone: Vec<String> = (page.open.iter()).filter(|id| !shown.contains(id)).cloned().collect();
            for plugin in gone {
                page.forget(&plugin);
            }
        });
        for plugin in shown {
            self.make_plugin_fields(&plugin, cx);
        }
    }

    /// Gives each text or number setting of `plugin` its field, with the value now: a field already made shows the value
    /// as gasho-hub's changes (from another device), unless what is typed in it is not saved yet; a value it refused is
    /// left in it, with why under it.
    fn make_plugin_fields(&mut self, plugin: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(info) = live.machines.plugins.iter().find(|i| i.id == plugin) else {
            return;
        };
        let texts: Vec<(String, String, Option<usize>)> = info
            .server_settings()
            .filter_map(|(key, s)| {
                let max = match &s.kind {
                    SettingKind::String { max_length, .. } => *max_length,
                    SettingKind::Number { .. } => None,
                    _ => return None,
                };
                let text = plugin::setting_text(plugin::setting_value(info, key, s).as_ref());
                Some((key.clone(), text, max))
            })
            .collect();
        self.change_plugins(cx, |page| {
            page.open.insert(plugin.to_owned());
            (page.fields).retain(|(id, key), _| id != plugin || texts.iter().any(|(k, ..)| k == key));
        });
        for (key, text, max) in texts {
            let at = (plugin.to_owned(), key);
            let made = self.plugins.update(cx, |plugins, cx| {
                let Some(field) = plugins.page.fields.get_mut(&at) else {
                    return false;
                };
                if field.kept != text && field.input.read(cx).text() == field.saved {
                    field.input.update(cx, |input, cx| input.set_text(&text, cx));
                    field.saved.clone_from(&text);
                }
                field.kept.clone_from(&text);
                true
            });
            if made {
                continue;
            }
            // `<input maxLength>`: no longer than the setting's `maxLength` as it is typed.
            let input = cx.new(|cx| {
                let input = TextInput::new(false, &text, "", cx).field().pass_tab();
                match max {
                    Some(max) => input.max_len(max),
                    None => input,
                }
            });
            let (id, setting) = at.clone();
            let submit = cx.subscribe(&input, move |this, _, event, cx| match event {
                InputEvent::Submit => this.save_plugin_text(&id, &setting, false, cx),
                InputEvent::Blur => this.save_plugin_text(&id, &setting, true, cx),
                _ => {}
            });
            let field = Field {
                input,
                saved: text.clone(),
                kept: text,
                _submit: submit,
            };
            self.change_plugins(cx, |page| page.fields.insert(at, field));
        }
    }

    /// The dialog's 「更新する」「入れる」: 「すべて更新」 and the grid's adding go on from the screen once it closes.
    pub(super) fn confirm_plugin_dialog(&mut self, cx: &mut Context<Self>) {
        if !self.plugins_open() {
            return;
        }
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(Dialog::Plugin(d)) = live
            .overlay
            .as_mut(cx)
            .dialog
            .take_if(|d| matches!(d, Dialog::Plugin(_)))
        else {
            return;
        };
        match d.ask {
            PluginAsk::UpdateAll(targets) => self.start_plugin_update_all(targets, cx),
            PluginAsk::InstallFromGrid(p) => self.grid_install(&p.id, true, false, cx),
        }
        cx.notify();
    }
}

/// How many installed plugins can be updated now: a newer version that this Gasho can run (the sidebar's badge).
pub(super) fn update_count(live: &Live) -> usize {
    plugin::updates_of(&live.machines.plugins, live.machines.catalog.as_ref())
        .values()
        .filter(|p| plugin::api_supported(&p.api))
        .count()
}

/// How many installed plugins the catalog no longer lists (the sidebar's badge counts them too).
pub(super) fn not_in_catalog_count(live: &Live) -> usize {
    plugin::not_in_catalog(&live.machines.plugins, live.machines.catalog.as_ref()).len()
}

/// 「すべて更新（N）」, or which one a run is updating (gasho-web's `UpdateAllButton`): `ArrowUpCircle` while it waits, the
/// turning `LoaderCircle` while it runs, the words cut short where there is no room.
pub(super) fn update_all_button(label: String, running: bool, enabled: bool, layer: &Slots) -> Hovered<Stateful<Div>> {
    let mark = if running {
        anim::spinner("plugins-update-all-spin", "loader-circle", 14., PRIMARY_FG())
            .over(layer)
            .into_any_element()
    } else {
        icon("circle-arrow-up", 14., PRIMARY_FG()).into_any_element()
    };
    row()
        .id("plugins-update-all")
        .debug_selector(|| "plugins-update-all".into())
        .max_w_full()
        .min_w_0()
        .gap(px(6.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .bg(PRIMARY())
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(PRIMARY_FG())
        .child(mark)
        .child(div().min_w_0().truncate().child(label))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.6))
        .hover_now(move |b| if enabled { b.opacity(0.9) } else { b })
}

/// What 「すべて更新」 says: how many it can update, or which one it is updating.
pub(super) fn update_all_label(plugins: &Plugins, count: usize) -> (String, bool) {
    match (plugins.all.as_ref()).and_then(|all| all.progress().or_else(|| all.waiting())) {
        Some((index, total, target)) => {
            let args = [
                ("index", i18n::plain(index)),
                ("total", i18n::plain(total)),
                ("name", target.name.as_str().into()),
            ];
            (i18n::text_with("plugins-updating-all", args), true)
        }
        None => (
            i18n::text_with("plugins-update-all", [("count", i18n::plain(count))]),
            false,
        ),
    }
}

/// The empty list, or one not known yet (`rounded-2xl border border-border bg-surface/40 p-4 text-sm`).
pub(super) fn empty_box(text: impl Into<SharedString>) -> Div {
    div()
        .p_4()
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE(), 0x66))
        .tw_text_sm()
        .text_color(MUTED_FG())
        .child(text.into())
}

/// What is said under the title (gasho-web's `CatalogStatus`): with no catalog, what the screen lists; else only why
/// the catalog could not be read (where it is read from and when are not said: 「再読み込み」's icon turns while it is).
pub(super) fn catalog_status(catalog: Option<&PluginCatalog>) -> Option<Div> {
    let Some(catalog) = catalog else {
        return Some(
            div()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("plugins-on-server")),
        );
    };
    catalog.error.as_ref().map(|error| {
        div().tw_text_xs().text_color(rgb(RED_400)).child(i18n::text_with(
            "plugins-catalog-failed",
            [("why", error.as_str().into())],
        ))
    })
}

/// Whether the screen tells that what `info` adds to the screens does not run here: it has a web part, or views of plugin
/// API 2 that this app does not draw ([`gasho_gpui::trial::misses_plugin_views`]), it is not built into this app, and
/// this app draws no view of its parts of plugin API 2 (Gasho Canary does, [`gasho_gpui::trial::draws_plugin_views`]).
pub(super) fn web_unused(info: &PluginInfo) -> bool {
    (info.manifest.web.is_some() || gasho_gpui::trial::misses_plugin_views(info))
        && !super::builtin_plugins::is_builtin(&info.id)
        && !gasho_gpui::trial::draws_plugin_views(info)
}

/// The dot and the words of a daemon part's state (gasho-web's `STATE`): none for a state it has no words for.
pub(super) fn state_look(state: Option<PluginDaemonState>) -> (Option<Cow<'static, str>>, gpui::Rgba, Rgba) {
    let words = state
        .filter(|s| *s != PluginDaemonState::Unknown)
        .map(PluginDaemonState::label);
    let (color, dot) = match state {
        Some(PluginDaemonState::Running) => (rgb(EMERALD_400), rgb(EMERALD_400)),
        Some(PluginDaemonState::Old) => (rgb(AMBER_400), rgb(AMBER_400)),
        Some(PluginDaemonState::Failed) => (rgb(RED_400), rgb(RED_400)),
        Some(PluginDaemonState::Stopped | PluginDaemonState::Off) => (MUTED_FG(), MUTED_FG()),
        Some(PluginDaemonState::Offline | PluginDaemonState::Unknown) | None => (MUTED_FG(), alpha(MUTED_FG(), 0x80)),
    };
    (words, color, dot)
}

/// The settings a plugin built into this app keeps itself, above those of its manifest: Just Chat's working server.
fn own_settings(
    info: &PluginInfo,
    machines: &[MachineInfo],
    enabled: bool,
    plugins: &Plugins,
    stops: &Stops,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    super::just_chat::settings(info, machines, enabled, &plugins.setting_errors, stops, cx)
}

/// Whether the settings screen has a section of `info`'s settings: those of its manifest this app changes, or its own
/// (gasho-web's `usePluginsWithSettings`).
pub(super) fn has_settings(info: &PluginInfo) -> bool {
    let own = info.id == gasho_gpui::just_chat::JustChat::ID;
    own || info.server_settings().next().is_some()
}

/// The enabled plugins that have settings, by name (gasho-web's `usePluginsWithSettings`).
pub(super) fn with_settings(live: &Live) -> Vec<&PluginInfo> {
    let mut shown: Vec<&PluginInfo> = live
        .machines
        .plugins
        .iter()
        .filter(|info| info.enabled && has_settings(info))
        .collect();
    shown.sort_by(|a, b| a.name().cmp(b.name()));
    shown
}

/// What a plugin's section of the settings holds (gasho-web's `PluginSettingsSection`): its own settings, then those
/// of its manifest, each saying where it is kept. `stops`: the focus of its checkboxes and lists.
pub(super) fn settings_body(
    info: &PluginInfo,
    live: &Live,
    plugins: &Plugins,
    stops: &Stops,
    cx: &Context<Root>,
) -> Div {
    let enabled = matches!(live.link, super::Link::Online);
    div()
        .flex()
        .flex_col()
        .gap_4()
        .children(own_settings(info, &live.machines.list, enabled, plugins, stops, cx))
        .children(
            info.server_settings()
                .map(|(key, setting)| setting_row(info, key, setting, plugins, enabled, stops, cx)),
        )
}

/// A checkbox (`<input type="checkbox" className="size-4 accent-foreground">`): ticked by a click, and by Space while
/// it has the focus.
fn checkbox(id: SharedString, checked: bool, enabled: bool, focus: FocusHandle) -> Stateful<Div> {
    div()
        .id(id)
        .track_focus(&focus)
        .flex_none()
        .size(px(16.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(border_hover())
        .when(checked, |b| {
            b.bg(FOREGROUND())
                .border_color(FOREGROUND())
                .child(icon("check", 12., BACKGROUND()))
        })
        .focus_visible(|b| b.border_color(rgb(SKY_400)))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
}

fn setting_row(
    info: &PluginInfo,
    key: &str,
    setting: &PluginSetting,
    plugins: &Plugins,
    enabled: bool,
    stops: &Stops,
    cx: &Context<Root>,
) -> Div {
    let value = plugin::setting_value(info, key, setting);
    let id = SharedString::from(format!("plugin-setting-{}-{key}", info.id));
    let (plugin_id, key_owned) = (info.id.clone(), key.to_owned());
    let control = match &setting.kind {
        SettingKind::Boolean { .. } => {
            let on = value.as_ref().and_then(Value::as_bool) == Some(true);
            let toggle = cx.listener(move |this: &mut Root, _: &(), _, cx| {
                this.set_plugin_setting(&plugin_id, &key_owned, Value::Bool(!on), cx)
            });
            let toggle = Rc::new(toggle);
            let by_key = toggle.clone();
            checkbox(id.clone(), on, enabled, stops.get(id, cx))
                .when(enabled, |b| {
                    b.on_click(move |_, window, cx| toggle(&(), window, cx)).on_key_down(
                        move |event: &KeyDownEvent, window, cx| {
                            if !event.is_held && !event.keystroke.modifiers.modified() && event.keystroke.key == "space"
                            {
                                by_key(&(), window, cx);
                                cx.stop_propagation();
                            }
                        },
                    )
                })
                .into_any_element()
        }
        SettingKind::Select { options, .. } => {
            let current = value.as_ref().and_then(Value::as_str).map(str::to_owned);
            let values: Vec<String> = options.iter().map(|o| o.value.clone()).collect();
            let shown = options
                .iter()
                .map(|o| {
                    SelectOption::new(if o.label.is_empty() {
                        o.value.clone()
                    } else {
                        o.label.clone()
                    })
                })
                .collect();
            let selected = values.iter().position(|v| Some(v) == current.as_ref());
            let pick = enabled.then(|| {
                let listener = cx.listener(move |this, &i: &usize, _, cx| {
                    if let Some(v) = values.get(i) {
                        this.set_plugin_setting(&plugin_id, &key_owned, Value::String(v.clone()), cx)
                    }
                });
                Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
            });
            div()
                .flex_none()
                .min_w(px(160.))
                .child(select(id.clone(), stops.get(id, cx), shown, selected, pick))
                .into_any_element()
        }
        SettingKind::String { .. } | SettingKind::Number { .. } => {
            let number = matches!(setting.kind, SettingKind::Number { .. });
            match plugins.fields.get(&(info.id.clone(), key.to_owned())) {
                Some(field) => div()
                    .map(|b| {
                        if number {
                            let kind = setting.kind.clone();
                            b.w(px(112.))
                                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                                    this.step_plugin_number(&plugin_id, &key_owned, &kind, event, cx)
                                }))
                        } else {
                            b.w_full().max_w(px(384.))
                        }
                    })
                    .child(field.input.clone())
                    .into_any_element(),
                None => div().into_any_element(),
            }
        }
        SettingKind::Unknown => div().into_any_element(),
    };
    row()
        .flex_wrap()
        .justify_between()
        .gap_x_4()
        .gap_y_2()
        .child(
            div()
                .min_w_0()
                .child(div().tw_text_sm().child(if setting.label.is_empty() {
                    key.to_owned()
                } else {
                    setting.label.clone()
                }))
                .when_some(setting.description.as_ref(), |b, d| b.child(note(d.clone())))
                // Those kept by gasho-hub are the only ones shown here: a browser's are read by the plugin's web part,
                // which this app does not run (4rtofl/Gasho.Epic#177).
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(MUTED_FG())
                        .child(i18n::text("plugins-setting-shared")),
                )
                .children(
                    (plugins.setting_errors.get(&(info.id.clone(), key.to_owned())))
                        .map(|error| div().tw_text_xs().text_color(rgb(RED_400)).child(error.clone())),
                ),
        )
        .child(control)
}

#[cfg(all(test, target_os = "linux"))]
mod key_tests;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

// Linux only, as `ui::tests`, whose Root these use.
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::TestAppContext;
    use serde_json::json;

    use super::super::dialogs::PluginConfirm;
    use super::super::sidebar::heading::tests::connect_to;
    use super::super::{tests::root_for_test, trial};
    use super::*;

    fn result(json: Value) -> CommandResult {
        serde_json::from_value(json).unwrap()
    }

    fn waiting(root: &mut Root, plugin: &str, request_id: &str, op: Op, cx: &mut Context<Root>) {
        let timeout = cx.spawn(async move |_, _| {});
        let pending = Pending {
            request_id: request_id.to_owned(),
            op,
            _timeout: timeout,
        };
        root.change_plugins(cx, |page| page.pending.insert(plugin.to_owned(), pending));
    }

    fn installed(root: &mut Root) {
        let plugins = json!([{"id": "github", "enabled": true, "values": {"limit": 8}, "manifest": {
            "name": "GitHub", "version": "1.0.0", "settings": {
                "token": {"label": "トークン", "scope": "server", "type": "string"},
                "limit": {"label": "件数", "scope": "server", "type": "number", "default": 5},
                "notify": {"label": "通知", "scope": "server", "type": "boolean"},
                "color": {"label": "色", "scope": "browser", "type": "string"}}}}]);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("not connected");
        };
        live.machines.plugins = serde_json::from_value(plugins).unwrap();
    }

    #[test]
    fn a_result_ends_the_wait_and_a_failure_is_kept_for_the_plugin() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                waiting(root, "github", "r1", Op::Put, cx);
                // Another request's answer is not this one's.
                root.plugins_result("other", &result(json!({"ok": true})), cx);
                assert!(root.plugins_page(cx).pending.contains_key("github"));

                root.plugins_result("r1", &result(json!({"ok": false, "error": "取れません"})), cx);
                assert!(root.plugins_page(cx).pending.is_empty());
                assert_eq!(root.plugins_page(cx).errors["github"], "取れません");

                // A failure that says nothing is said as what was asked.
                waiting(root, "github", "r2", Op::Update, cx);
                root.plugins_result("r2", &result(json!({"ok": false})), cx);
                assert_eq!(root.plugins_page(cx).errors["github"], "更新できませんでした。");

                waiting(root, "github", "r3", Op::Enable, cx);
                root.plugins_result("r3", &result(json!({"ok": true})), cx);
                assert!(root.plugins_page(cx).pending.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_lost_connection_ends_every_wait_with_an_error() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                waiting(root, "a", "r1", Op::Update, cx);
                waiting(root, "b", "r2", Op::Remove, cx);
                root.change_plugins(cx, |page| page.connection_lost());
                assert!(root.plugins_page(cx).pending.is_empty());
                assert_eq!(root.plugins_page(cx).errors["a"], &*result_lost());
                assert_eq!(root.plugins_page(cx).errors["b"], &*result_lost());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_command_that_cannot_be_sent_says_so_and_waits_for_nothing() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.set_plugin_enabled("github", false, cx);
                assert!(root.plugins_page(cx).pending.is_empty());
                assert_eq!(root.plugins_page(cx).errors["github"], &*not_connected());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `SettingRow` says why a setting could not be changed under it, not on the plugin's card.
    #[test]
    fn a_setting_that_could_not_be_changed_is_said_under_it() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let key = ("github".to_owned(), "limit".to_owned());
                root.set_plugin_setting("github", "limit", json!(30), cx);
                assert!(root.plugins_page(cx).setting_errors[&key].starts_with("変えられませんでした。"));
                assert!(root.plugins_page(cx).errors.is_empty());

                // gasho-hub's why, as it checks the manifest's `max`.
                root.change_plugins(cx, |page| page.setting_errors.clear());
                waiting(root, "github", "r1", Op::Setting, cx);
                let asked = Asked {
                    key: "limit".to_owned(),
                    typed: None,
                };
                root.change_plugins(cx, |page| page.setting_sent.insert("github".to_owned(), asked));
                root.plugins_result(
                    "r1",
                    &result(json!({"ok": false, "error": "10 以下にしてください。"})),
                    cx,
                );
                assert_eq!(root.plugins_page(cx).setting_errors[&key], "10 以下にしてください。");
                assert!(root.plugins_page(cx).errors.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// 4rtofl/Gasho.GPUI#852 (10): where this app draws no view of a plugin's (Gasho), a plugin of components alone that
    /// adds one to a screen says that this does not run here. In Gasho Canary it does not.
    #[test]
    fn a_plugin_of_components_alone_says_that_its_views_are_not_drawn_here() {
        let unused = |id: &str, manifest: Value| {
            let info = json!({"id": id, "enabled": true, "manifest": manifest});
            web_unused(&serde_json::from_value(info).unwrap())
        };
        let views = |contributes: Value| {
            json!({"name": "P", "version": "2.0.0", "api": "2.1",
                "wasm": {"api": "2.1", "daemon": "daemon.wasm", "contributes": contributes}})
        };
        let draws = cfg!(feature = "canary");
        for place in ["sessionPanel", "homeTile", "sessionList"] {
            let adds = views(json!({place: [{"id": "v", "label": "画面"}]}));
            assert_eq!(unused("p", adds), !draws, "{place}");
        }
        assert!(!unused("p", views(json!({}))) && !unused("p", views(json!({"sessionPanel": []}))));
        assert!(!unused("theme", json!({"name": "T", "version": "1.0.0", "api": "1.0"})));
        let web = json!({"name": "W", "version": "1.0.0", "api": "1.0", "web": "web.js"});
        assert!(unused("w", web.clone()));
        // One this app has built in shows its own screen.
        let panel = json!({"sessionPanel": [{"id": "v", "label": "画面"}]});
        assert!(!unused("gpui-terminal-test", views(panel)) && !unused("gpui-terminal-test", web));
    }

    /// 4rtofl/Gasho.GPUI#852 (10): a plugin with a web part says that its views are in Gasho in a browser; one of
    /// components alone, which no other Gasho draws, that they are in Gasho Canary. One that adds nothing to the screens,
    /// and one built into this app, say neither.
    #[test]
    fn a_plugin_says_where_its_views_not_drawn_here_are() {
        let said = |id: &str, manifest: Value| -> Vec<String> {
            let info = json!({"id": id, "enabled": true, "manifest": manifest});
            let infos: Vec<PluginInfo> = vec![serde_json::from_value(info).unwrap()];
            let entries = plugin::plugin_entries(&infos, None, &HashSet::new());
            let status = plugin::status_of(&entries[0], &[], false, None, web_unused(&infos[0]));
            status.into_iter().map(|(text, _)| text).collect()
        };
        let browser = "画面に足す部分は、Gasho のデスクトップ版では動きません（ブラウザーの Gasho で使えます）。";
        let canary = "画面に足す部分は、この Gasho では動きません（Gasho Canary で使えます）。";
        let views = json!({"sessionPanel": [{"id": "v", "label": "画面"}]});
        let of = |web: Option<&str>, contributes: &Value| {
            json!({"name": "P", "version": "2.0.0", "api": "2.2", "web": web,
                "wasm": {"api": "2.2", "daemon": "daemon.wasm", "contributes": contributes}})
        };
        let old = json!({"name": "P", "version": "1.0.0", "api": "1.0", "web": "web.js"});
        assert_eq!(said("p", old), [browser]);
        // Gasho Canary draws the views of components, whatever else the plugin has.
        if cfg!(feature = "canary") {
            assert!(said("p", of(Some("web.js"), &views)).is_empty());
            assert!(said("p", of(None, &views)).is_empty());
        } else {
            assert_eq!(said("p", of(Some("web.js"), &views)), [browser]);
            assert_eq!(said("p", of(None, &views)), [canary]);
        }
        assert!(said("p", of(None, &json!({}))).is_empty());
        for id in ["just-chat", "gpui-terminal-test"] {
            assert!(said(id, of(None, &views)).is_empty(), "{id}");
        }
    }

    #[test]
    fn a_plugin_waits_for_one_command_at_a_time() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                waiting(root, "github", "r1", Op::Update, cx);
                root.set_plugin_enabled("github", false, cx);
                // Not sent, so not failed either: the update is still waited for.
                assert_eq!(root.plugins_page(cx).pending["github"].request_id, "r1");
                assert!(root.plugins_page(cx).errors.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The answer to a command taken from what [`connect_to`] hands over.
    fn answer(root: &mut Root, wire: &Value, ok: bool, cx: &mut Context<Root>) {
        let request_id = wire["requestId"].as_str().expect("its request").to_owned();
        let answer = if ok {
            json!({"ok": true})
        } else {
            json!({"ok": false, "error": "10 以下にしてください。"})
        };
        root.plugins_result(&request_id, &result(answer), cx);
    }

    /// gasho-hub keeps `value` for the setting `key` of the first plugin, and tells it (`plugins`).
    fn kept(root: &mut Root, key: &str, value: Value, cx: &mut Context<Root>) {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("not connected");
        };
        live.machines.plugins[0].values.insert(key.to_owned(), value);
        root.plugin_fields(cx);
    }

    fn text_of(root: &Root, key: &str, cx: &App) -> String {
        let field = &root.plugins_page(cx).fields[&("github".to_owned(), key.to_owned())];
        field.input.read(cx).text().to_owned()
    }

    fn type_in(root: &mut Root, key: &str, text: &str, cx: &mut Context<Root>) {
        let field = &root.plugins_page(cx).fields[&("github".to_owned(), key.to_owned())];
        field.input.clone().update(cx, |input, cx| input.set_text(text, cx));
    }

    // 4rtofl/Gasho.Epic#1234 (6-3), as gasho-web's `SettingRow`, which sends each change as it is made: what is changed
    // while the change before it waits for its answer is sent too, the last value of each setting last, and an answer to
    // an earlier value does not bring that value back.
    #[gpui::test]
    fn settings_changed_while_another_change_waits_are_sent_after_it(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            installed(root);
            root.open_plugin_settings("github", cx);
            let sent = connect_to(root, vec!["plugin.setting"], cx);
            let next = || {
                let wire = sent().expect("the next change is sent");
                (wire["key"].as_str().unwrap().to_owned(), wire["value"].clone(), wire)
            };
            // The number's field left with a click on the checkbox, which is changed; then the number twice more.
            type_in(root, "limit", "9", cx);
            root.save_plugin_text("github", "limit", true, cx);
            root.set_plugin_setting("github", "notify", json!(true), cx);
            for text in ["7", "6"] {
                type_in(root, "limit", text, cx);
                root.save_plugin_text("github", "limit", true, cx);
            }

            let (key, value, first) = next();
            assert_eq!((key.as_str(), value), ("limit", json!(9)));
            // gasho-hub keeps it and tells it, before it answers.
            kept(root, "limit", json!(9), cx);
            answer(root, &first, true, cx);
            assert_eq!(text_of(root, "limit", cx), "6", "what was typed since stays");

            let (key, value, second) = next();
            assert_eq!((key.as_str(), value), ("notify", json!(true)));
            answer(root, &second, true, cx);
            kept(root, "notify", json!(true), cx);

            let (key, value, third) = next();
            assert_eq!((key.as_str(), value), ("limit", json!(6)), "the last picked");
            // It answers before it tells it.
            answer(root, &third, true, cx);
            assert_eq!(text_of(root, "limit", cx), "6");
            kept(root, "limit", json!(6), cx);
            assert_eq!(text_of(root, "limit", cx), "6");
            assert!(root.plugins_page(cx).pending.is_empty() && root.plugins_page(cx).setting_errors.is_empty());

            // Typed otherwise than gasho-hub tells it, it shows as it is kept.
            type_in(root, "limit", "07", cx);
            root.save_plugin_text("github", "limit", true, cx);
            root.save_plugin_text("github", "limit", true, cx);
            let (_, value, fourth) = next();
            assert_eq!(value, json!(7));
            kept(root, "limit", json!(7), cx);
            answer(root, &fourth, true, cx);
            assert_eq!(text_of(root, "limit", cx), "7");
            assert!(root.plugins_page(cx).pending.is_empty(), "the same is sent once");

            // Saved now: leaving the field sends nothing, and a change from another device shows in it.
            root.save_plugin_text("github", "limit", true, cx);
            assert!(root.plugins_page(cx).pending.is_empty());
            kept(root, "limit", json!(4), cx);
            assert_eq!(text_of(root, "limit", cx), "4");
        });
    }

    // One refused is said under it, and does not stop the others that wait.
    #[gpui::test]
    fn a_setting_refused_leaves_the_changes_after_it_to_be_sent(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            installed(root);
            root.open_plugin_settings("github", cx);
            let sent = connect_to(root, vec!["plugin.setting"], cx);
            root.set_plugin_setting("github", "limit", json!(30), cx);
            root.set_plugin_setting("github", "notify", json!(true), cx);
            let limit = sent().expect("the first");
            answer(root, &limit, false, cx);
            let key = ("github".to_owned(), "limit".to_owned());
            assert_eq!(root.plugins_page(cx).setting_errors[&key], "10 以下にしてください。");
            let notify = sent().expect("the one after it");
            assert_eq!((&notify["key"], &notify["value"]), (&json!("notify"), &json!(true)));
            answer(root, &notify, true, cx);
            assert_eq!(root.plugins_page(cx).setting_errors.len(), 1, "only the one refused");
            assert!(root.plugins_page(cx).pending.is_empty());
        });
    }

    // 4rtofl/Gasho.Epic#1234 (6-3): a value typed that could not be sent, was refused or lost its answer is not taken
    // as saved: leaving its field again sends it again, as gasho-web's draft, kept until it is saved. None of those that
    // waited goes with the next connection.
    #[gpui::test]
    fn a_setting_typed_that_was_not_saved_can_be_sent_again(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            installed(root);
            root.open_plugin_settings("github", cx);
            let key = |key: &str| ("github".to_owned(), key.to_owned());
            // No connection: it cannot be sent.
            type_in(root, "limit", "9", cx);
            root.save_plugin_text("github", "limit", true, cx);
            assert!(root.plugins_page(cx).setting_errors[&key("limit")].starts_with("変えられませんでした。"));

            let sent = connect_to(root, vec!["plugin.setting"], cx);
            root.save_plugin_text("github", "limit", true, cx);
            let again = sent().expect("sent as it can be");
            assert_eq!(again["value"], json!(9));
            assert!(root.plugins_page(cx).setting_errors.is_empty(), "no longer said");

            // Refused.
            answer(root, &again, false, cx);
            root.save_plugin_text("github", "limit", true, cx);
            assert_eq!(sent().expect("sent again")["value"], json!(9));

            // The connection is lost, with another change waiting for the answer.
            type_in(root, "token", "abc", cx);
            root.save_plugin_text("github", "token", true, cx);
            root.change_plugins(cx, |page| page.connection_lost());
            assert!(root.plugins_page(cx).pending.is_empty());
            for lost in ["limit", "token"] {
                assert_eq!(
                    root.plugins_page(cx).setting_errors[&key(lost)],
                    &*result_lost(),
                    "{lost}"
                );
            }
            // Connected again, only what is changed then is sent.
            let sent = connect_to(root, vec!["plugin.setting"], cx);
            root.save_plugin_text("github", "token", true, cx);
            let token = sent().expect("sent again");
            assert_eq!((&token["key"], &token["value"]), (&json!("token"), &json!("abc")));
            answer(root, &token, true, cx);
            assert!(root.plugins_page(cx).pending.is_empty(), "the other did not wait on");
        });
    }

    // 4rtofl/Gasho.Epic#1234 (6-2): a removal asked for while the plugin waits for the answer to a change of its settings
    // is sent once, after that answer and before the changes that wait too. Not removed, or never sent as the connection
    // is lost, the plugin shows as installed again, with why on its card.
    #[gpui::test]
    fn a_removal_asked_for_while_a_setting_is_saved_is_sent_after_it(app: &mut TestAppContext) {
        const KINDS: [&str; 2] = ["plugin.setting", "plugin.remove"];
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            installed(root);
            let hidden = |root: &Root, cx: &App| root.plugins_page(cx).grid.removal.hidden().contains("github");
            let why = |root: &Root, cx: &App| root.plugins_page(cx).errors.get("github").map(|e| e.to_string());
            // Two settings changed one after the other, then 「外す」, and the screen left.
            let change_and_remove = |root: &mut Root, cx: &mut Context<Root>| {
                root.set_plugin_setting("github", "limit", json!(9), cx);
                root.set_plugin_setting("github", "notify", json!(true), cx);
                root.change_plugins(cx, |page| {
                    page.grid.removal.waiting = Some(("github".to_owned(), "GitHub".to_owned()))
                });
                root.plugins_leave(cx);
                assert!(hidden(root, cx), "being removed");
            };

            // The connection is lost before the answer: neither the removal nor the other change is sent on the next.
            let sent = connect_to(root, KINDS.to_vec(), cx);
            change_and_remove(root, cx);
            assert_eq!(sent().expect("the change")["key"], "limit");
            root.change_plugins(cx, |page| page.connection_lost());
            assert!(!hidden(root, cx));
            assert_eq!(why(root, cx).as_deref(), Some(&*result_lost()));

            let sent = connect_to(root, KINDS.to_vec(), cx);
            change_and_remove(root, cx);
            let limit = sent().expect("the change");
            assert_eq!(limit["key"], "limit");
            answer(root, &limit, true, cx);
            let removal = sent().expect("the removal, after its answer");
            assert_eq!(
                (&removal["type"], &removal["plugin"]),
                (&json!("plugin.remove"), &json!("github"))
            );
            assert!(hidden(root, cx));
            assert_eq!(why(root, cx), None);

            // Refused: why stays on the card as the change that waited goes on.
            answer(root, &removal, false, cx);
            assert!(!hidden(root, cx));
            let notify = sent().expect("the change that waited");
            assert_eq!(notify["key"], "notify");
            assert_eq!(why(root, cx).as_deref(), Some("10 以下にしてください。"));
            answer(root, &notify, true, cx);
            assert_eq!(why(root, cx).as_deref(), Some("10 以下にしてください。"));

            // Refused the change before it: the removal goes all the same. Removed: nothing more is sent.
            change_and_remove(root, cx);
            answer(root, &sent().expect("the change"), false, cx);
            let removal = sent().expect("the removal, after its answer");
            assert_eq!(removal["type"], "plugin.remove");
            answer(root, &removal, true, cx);
            assert!(
                root.plugins_page(cx).pending.is_empty(),
                "sent once, and the other change let go"
            );
            assert!(hidden(root, cx), "until gasho-hub tells it is gone");
        });
    }

    #[test]
    fn its_settings_open_on_the_settings_screen_with_inputs_for_the_text_and_number_settings_of_the_server() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                installed(root);
                root.open_plugin_settings("github", cx);
                let Screen::Connected(live) = &root.screen else {
                    panic!("not connected");
                };
                assert!(live.dialog(cx).is_none() && trial::settings_shown(root));
                assert!(root.plugins_page(cx).open.contains("github"));
                let mut keys: Vec<&str> = root
                    .plugins_page(cx)
                    .fields
                    .keys()
                    .map(|(_, key)| key.as_str())
                    .collect();
                keys.sort();
                assert_eq!(keys, ["limit", "token"]);
                let limit = &root.plugins_page(cx).fields[&("github".to_owned(), "limit".to_owned())];
                assert_eq!(limit.input.read(cx).text(), "8");

                // Changed on another device: shown, but not over what is typed and not saved yet.
                let field = |root: &Root, key: &str, cx: &App| {
                    root.plugins_page(cx).fields[&("github".to_owned(), key.to_owned())]
                        .input
                        .clone()
                };
                field(root, "token", cx).update(cx, |input, cx| input.set_text("typed", cx));
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.plugins[0].values =
                        serde_json::from_value(json!({"limit": 9, "token": "remote"})).unwrap();
                }
                root.plugin_fields(cx);
                assert_eq!(field(root, "limit", cx).read(cx).text(), "9");
                assert_eq!(field(root, "token", cx).read(cx).text(), "typed");
                // Saved but refused, it is left as typed while gasho-hub keeps the value it had.
                field(root, "limit", cx).update(cx, |input, cx| input.set_text("30", cx));
                root.save_plugin_text("github", "limit", false, cx);
                root.change_plugins(cx, |page| page.pending.clear());
                root.plugin_fields(cx);
                assert_eq!(field(root, "limit", cx).read(cx).text(), "30");

                // Not a number: nothing is sent, and it is said under it.
                field(root, "limit", cx).update(cx, |input, cx| input.set_text("many", cx));
                root.save_plugin_text("github", "limit", false, cx);
                assert_eq!(
                    root.plugins_page(cx).setting_errors[&("github".to_owned(), "limit".to_owned())],
                    "数を入れてください。"
                );
                assert!(root.plugins_page(cx).pending.is_empty());

                // Turned off, it has no section, and its fields go.
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.plugins[0].enabled = false;
                }
                root.plugin_fields(cx);
                assert!(root.plugins_page(cx).open.is_empty() && root.plugins_page(cx).fields.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn removing_a_plugin_forgets_its_open_settings() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                installed(root);
                root.open_plugin_settings("github", cx);
                waiting(root, "github", "r1", Op::Remove, cx);
                root.plugins_result("r1", &result(json!({"ok": true})), cx);
                assert!(root.plugins_page(cx).open.is_empty() && root.plugins_page(cx).fields.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// Plugins "a", "b" and "c", each with a newer version in the catalog.
    fn updatable(root: &mut Root) -> Vec<UpdateTarget> {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("not connected");
        };
        live.machines.plugins = serde_json::from_value(json!([
            {"id": "a", "manifest": {"name": "a", "version": "1.0.0"}},
            {"id": "b", "manifest": {"name": "b", "version": "1.0.0"}},
            {"id": "c", "manifest": {"name": "c", "version": "1.0.0"}}]))
        .unwrap();
        live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
            {"id": "a", "version": "1.1.0", "api": "1.0"},
            {"id": "b", "version": "1.2.0", "api": "1.0"},
            {"id": "c", "version": "1.3.0", "api": "1.0"}]}))
        .unwrap();
        plugin::update_targets(&live.machines.plugins, live.machines.catalog.as_ref())
    }

    /// 「すべて更新」 of `targets`, its first plugin's update sent as `request_id`.
    fn updating_first(root: &mut Root, targets: Vec<UpdateTarget>, request_id: &str, cx: &mut Context<Root>) {
        let mut all = UpdateAll::new(targets);
        let first = all.begin_next(|_| true).unwrap();
        all.sent(request_id.to_owned());
        root.change_plugins(cx, |page| page.all = Some(all));
        waiting(root, &first.id, request_id, Op::Update, cx);
    }

    #[test]
    fn update_all_goes_on_past_a_plugin_that_failed() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                updating_first(root, targets, "r1", cx);
                root.plugins_result("r1", &result(json!({"ok": false, "error": "取れません"})), cx);
                let all = root.plugins_page(cx).all.as_ref().unwrap();
                // The run keeps why, not the card's own error.
                assert_eq!(all.failures["a"], "1.1.0 に更新できませんでした。取れません");
                assert!(root.plugins_page(cx).errors.is_empty());
                // The rest were tried (they cannot be sent here: no connection).
                assert!(all.failures["b"].starts_with("1.2.0 に更新できませんでした。"));
                assert!(all.failures["c"].starts_with("1.3.0 に更新できませんでした。"));
                assert!(all.is_finished());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn update_all_says_nothing_of_a_plugin_it_updated() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                updating_first(root, targets, "r1", cx);
                root.plugins_result("r1", &result(json!({"ok": true})), cx);
                let all = root.plugins_page(cx).all.as_ref().unwrap();
                assert!(!all.failures.contains_key("a"));
                assert!(!root.plugins_page(cx).errors.contains_key("a"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn dialog_open(root: &Root, cx: &App) -> bool {
        matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_some())
    }

    #[test]
    fn update_all_closes_its_dialog_and_starts() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                root.go(Route::Plugins, cx);
                root.open_dialog(Dialog::Plugin(PluginConfirm::new(PluginAsk::UpdateAll(targets))), cx);
                root.confirm_plugin_dialog(cx);
                assert!(!dialog_open(root, cx));
                // Started: each one was tried (none can be sent here).
                assert_eq!(root.plugins_page(cx).all.as_ref().unwrap().failures.len(), 3);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#472: 「すべて更新」's dialog cancelled starts no run and sends nothing: the next plugin.update
    // gasho-hub gets is the one a card sends afterwards.
    #[test]
    fn update_all_cancelled_starts_nothing_and_sends_nothing() {
        use super::super::test_hub::ws_hub;
        use super::super::tests::connect_for_test;

        gpui_platform::headless().run(|cx| {
            let (url, next) = ws_hub(&["plugin.update"]);
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                connect_for_test(root, &url, cx);
                let targets = updatable(root);
                root.go(Route::Plugins, cx);
                root.open_dialog(Dialog::Plugin(PluginConfirm::new(PluginAsk::UpdateAll(targets))), cx);
                assert!(dialog_open(root, cx));
                // 「キャンセル」 (`plugin-confirm-cancel`), as Esc.
                root.close_modal(cx);
                assert!(!dialog_open(root, cx));
                assert!(root.plugins_page(cx).all.is_none());
                assert!(root.plugins_page(cx).pending.is_empty());
                assert!(!root.plugins_page(cx).updating_all());
                // Nothing to confirm once it is closed.
                root.confirm_plugin_dialog(cx);
                assert!(root.plugins_page(cx).all.is_none());
                assert!(root.plugins_page(cx).pending.is_empty());

                root.update_plugin("b", cx);
                let sent = next();
                assert_eq!(sent["plugin"], "b", "nothing was sent before: {sent}");
                assert_eq!(
                    sent["requestId"].as_str(),
                    Some(root.plugins_page(cx).pending["b"].request_id.as_str())
                );
                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#1234 (6-11), as gasho-web's `usePluginUpdateAll`, which sends each update whatever its plugin
    // waits for: one waiting for the answer to another command is left for later, not failed, and updated after it.
    #[gpui::test]
    fn update_all_updates_a_plugin_after_the_command_it_waits_for(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            let sent = connect_to(root, vec!["plugin.enable", "plugin.update"], cx);
            let targets = updatable(root);
            root.go(Route::Plugins, cx);
            root.set_plugin_enabled("a", false, cx);
            let enable = sent().expect("a waits for this");
            assert_eq!(
                (&enable["type"], &enable["plugin"]),
                (&json!("plugin.enable"), &json!("a"))
            );

            root.open_dialog(Dialog::Plugin(PluginConfirm::new(PluginAsk::UpdateAll(targets))), cx);
            root.confirm_plugin_dialog(cx);
            for plugin in ["b", "c"] {
                let update = sent().expect("those that wait for nothing go first");
                assert_eq!(
                    (&update["type"], &update["plugin"]),
                    (&json!("plugin.update"), &json!(plugin))
                );
                answer(root, &update, true, cx);
            }
            assert!(
                root.plugins_page(cx).all.as_ref().unwrap().failures.is_empty(),
                "a is not failed"
            );
            assert!(root.plugins_page(cx).updating_all(), "a is still to be updated");
            assert!(
                update_all_label(root.plugins_page(cx), 1).1,
                "and it is said to be updating"
            );

            answer(root, &enable, true, cx);
            let update = sent().expect("a is updated after it");
            assert_eq!(
                (&update["type"], &update["plugin"]),
                (&json!("plugin.update"), &json!("a"))
            );
            answer(root, &update, true, cx);
            assert!(!root.plugins_page(cx).updating_all());
            assert!(root.plugins_page(cx).all.as_ref().unwrap().failures.is_empty());
        });
    }

    // 4rtofl/Gasho.Epic#1239 (6-10), as gasho-web's `done`, which only a card's own commands set: 「更新しました」 shows on
    // the card of a plugin updated by itself, and not on those of the ones 「すべて更新」 updated.
    #[gpui::test]
    fn only_a_plugin_updated_by_itself_says_that_it_was(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            let sent = connect_to(root, vec!["plugin.update"], cx);
            let targets = updatable(root);
            root.start_plugin_update_all(targets[..2].to_vec(), cx);
            for plugin in ["a", "b"] {
                let update = sent().expect("updated by 「すべて更新」");
                assert_eq!(update["plugin"], plugin);
                answer(root, &update, true, cx);
                assert!(root.plugins_page(cx).grid.done.is_empty(), "{plugin}");
            }
            assert!(!root.plugins_page(cx).updating_all());

            root.update_plugin("c", cx);
            let update = sent().expect("updated by itself");
            answer(root, &update, true, cx);
            let done: Vec<(&str, bool)> = (root.plugins_page(cx).grid.done.iter())
                .map(|(id, (installed, _))| (id.as_str(), *installed))
                .collect();
            assert_eq!(done, [("c", false)]);
        });
    }

    // The connection lost while all that is left waits for another command: the run is over, and another can start.
    #[gpui::test]
    fn a_lost_connection_ends_update_all_with_a_plugin_waiting_for_another_command(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            let sent = connect_to(root, vec!["plugin.enable", "plugin.update"], cx);
            let targets = updatable(root);
            root.go(Route::Plugins, cx);
            root.set_plugin_enabled("a", false, cx);
            sent().expect("a waits for this");
            root.start_plugin_update_all(targets[..1].to_vec(), cx);
            assert!(root.plugins_page(cx).updating_all(), "a waits its turn");
            assert_eq!(root.plugins_page(cx).pending.len(), 1);

            root.change_plugins(cx, |page| page.connection_lost());
            assert!(root.plugins_page(cx).pending.is_empty());
            assert!(!root.plugins_page(cx).updating_all());
            assert_eq!(root.plugins_page(cx).errors["a"], &*result_lost());

            let sent = connect_to(root, vec!["plugin.enable", "plugin.update"], cx);
            root.start_plugin_update_all(targets[..1].to_vec(), cx);
            assert_eq!(sent().expect("another run")["type"], "plugin.update");
        });
    }

    #[test]
    fn a_lost_connection_fails_the_plugin_being_updated_and_starts_no_other() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                updating_first(root, targets, "r1", cx);
                root.change_plugins(cx, |page| page.connection_lost());
                let all = root.plugins_page(cx).all.as_ref().unwrap();
                assert_eq!(
                    all.failures["a"],
                    "1.1.0 に更新できませんでした。Gasho サーバーとの接続が切れたので、結果が分かりません。"
                );
                assert!(all.is_finished() && all.failures.len() == 1);
                assert!(root.plugins_page(cx).errors.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn its_own_update_waits_for_update_all_and_then_forgets_how_the_run_went() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                updating_first(root, targets, "r1", cx);
                root.update_plugin("b", cx);
                assert!(root.plugins_page(cx).errors.is_empty() && root.plugins_page(cx).pending.len() == 1);

                root.plugins_result("r1", &result(json!({"ok": false})), cx);
                assert!(root.plugins_page(cx).all.as_ref().unwrap().failures.contains_key("b"));
                root.update_plugin("b", cx);
                assert!(!root.plugins_page(cx).all.as_ref().unwrap().failures.contains_key("b"));
                // Its own update says on the card why it could not be sent.
                assert_eq!(root.plugins_page(cx).errors["b"], &*not_connected());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_sidebar_counts_the_updates_this_gasho_can_run() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("not connected");
                };
                live.machines.plugins = serde_json::from_value(json!([
                    {"id": "a", "manifest": {"version": "1.0.0"}},
                    {"id": "b", "manifest": {"version": "1.0.0"}},
                    {"id": "c", "manifest": {"version": "1.0.0"}}]))
                .unwrap();
                live.machines.catalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
                    {"id": "a", "version": "1.1.0", "api": "1.0"},
                    {"id": "b", "version": "1.1.0", "api": "9.0"},
                    {"id": "c", "version": "1.0.0", "api": "1.0"}]}))
                .unwrap();
                assert_eq!(update_count(live), 1);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
