//! The plugins screen, as gasho-web's `views/plugins.tsx`: the plugins installed on gasho-hub (to turn on and off, update,
//! remove and set), and the plugins of GashoPlugins' catalog by genre (to search and add). What a plugin's web part and
//! daemon part do is not run here: this app only manages them (4rtofl/Gasho.GPUI#53).

use crate::ui::theme::rgb;
use crate::ui::theme::{SURFACE, Tint};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use std::rc::Rc;

use gasho_gpui::plugin::{
    self, CatalogPlugin, PluginCatalog, PluginDaemonState, PluginInfo, PluginSetting, SettingKind, UpdateAll,
    UpdateTarget,
};
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo, PLUGINS_CARD_GRID};
use gpui::{
    AnyElement, App, Context, Div, ElementId, Entity, FocusHandle, FontWeight, KeyDownEvent, Rgba, SharedString,
    Stateful, Subscription, Task, Window, div, prelude::*, px,
};
use serde_json::Value;

use super::anim::{self, HoverColorsExt, Hovered, Slots};
use super::devices::{card, note, row};
use super::dialogs::{Dialog, PluginAsk, PluginConfirm};
use super::icons::icon;
use super::input::{InputEvent, TextInput};
use super::scrollbar::ScrollbarsExt;
use super::select::{OnPick, SelectOption, select};
use super::tab_stops::Stops;
use super::theme::{
    AMBER, AMBER_400, BACKGROUND, DESTRUCTIVE, EMERALD_400, FOREGROUND, MONO, MUTED_FG, PRIMARY, PRIMARY_FG,
    RADIUS_2XL, RADIUS_LG, RED_400, SKY, SKY_300, SKY_400, TwText, alpha, border, border_hover, soft, switch,
};
use super::{Link, Live, Root, Route, Screen};

/// Adding and updating fetch the plugin's file first (gasho-hub gives up after 2 minutes).
const INSTALL_WAIT: Duration = Duration::from_secs(150);
const CHANGE_WAIT: Duration = Duration::from_secs(20);

/// What a plugin is being asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Op {
    Enable,
    Setting,
    Install,
    /// 「入れる」 of the grid of cards.
    Put,
    Update,
    Remove,
}

impl Op {
    fn wait(self) -> Duration {
        match self {
            Self::Install | Self::Put | Self::Update => INSTALL_WAIT,
            _ => CHANGE_WAIT,
        }
    }

    fn failure(self) -> &'static str {
        match self {
            Self::Enable | Self::Setting => "変えられませんでした。",
            Self::Install => "追加できませんでした。",
            Self::Put => "入れられませんでした。",
            Self::Update => "更新できませんでした。",
            Self::Remove => "外せませんでした。",
        }
    }
}

/// The command a plugin is waiting for the answer to. A timer gives up on it.
pub(super) struct Pending {
    request_id: String,
    pub(super) op: Op,
    /// Sent from a dialog, which says how it went: the card does not.
    dialog: bool,
    _timeout: Task<()>,
}

/// The input of a text or number setting, and the subscription that saves it on Enter and as it loses the focus.
struct Field {
    input: Entity<TextInput>,
    /// The text as it was last saved or shown: losing the focus saves only what was typed since.
    saved: String,
    _submit: Subscription,
}

pub(super) struct Plugins {
    /// The search box of the grid of cards (Beta plugins-card-grid).
    pub(super) search: Entity<TextInput>,
    /// By plugin id: one command at a time for each.
    pub(super) pending: HashMap<String, Pending>,
    /// By plugin id: why the last command failed.
    pub(super) errors: HashMap<String, SharedString>,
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
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let search = cx.new(|cx| TextInput::new(false, "", "名前・できることで探す", cx).search());
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self {
            search,
            pending: HashMap::new(),
            errors: HashMap::new(),
            open: HashSet::new(),
            fields: HashMap::new(),
            all: None,
            grid: super::plugins_grid::Grid {
                tab_focus: Some(cx.focus_handle().tab_stop(true)),
                ..Default::default()
            },
        }
    }

    pub(super) fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> + use<'_> {
        std::iter::once(&self.search).chain(self.fields.values().map(|f| &f.input))
    }

    /// What was waited for will not be answered: the connection is gone. 「すべて更新」 does not go on.
    pub(super) fn connection_lost(&mut self) {
        let requests: Vec<String> = self.pending.values().map(|p| p.request_id.clone()).collect();
        for request_id in requests {
            self.finish(&request_id, false, Some("接続が切れました。".into()));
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

    /// Ends the wait for `request_id`: it went (`ok`), or not for `why` (if it says). A failure is kept for the plugin, as
    /// what was asked when `why` is none; but 「すべて更新」 keeps how the plugin it updates went. The plugin and what it
    /// was asked, if it was waited for.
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
        if !ok && !in_all && !pending.dialog {
            let error = why.unwrap_or_else(|| pending.op.failure().to_owned());
            self.errors.insert(plugin.clone(), error.into());
        }
        Some((plugin, pending.op))
    }

    fn forget(&mut self, plugin: &str) {
        self.open.remove(plugin);
        self.fields.retain(|(id, _), _| id != plugin);
    }
}

impl Root {
    /// Leaving the plugins screen: 「すべて更新」 starts no other, and what waits to be removed is removed now.
    pub(super) fn plugins_leave(&mut self, cx: &mut Context<Self>) {
        self.plugins.leave();
        self.grid_leave(cx);
    }

    pub(super) fn plugins_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::Plugins)
    }

    pub(super) fn plugins_reset(&mut self, cx: &mut Context<Self>) {
        self.plugins = Plugins::new(cx);
    }

    /// Asks gasho-hub to read the catalog again: if it is older than 10 minutes, or now (`refresh`).
    pub(super) fn request_catalog(&mut self, refresh: bool, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            live.send(&ClientToHub::PluginCatalogGet { refresh }).ok();
            cx.notify();
        }
    }

    /// Sends one command about `plugin`, and waits for its `plugin.result` (`plugins_result`): the request id, or why it
    /// could not be sent. None while the plugin waits for another.
    fn send_plugin_command(
        &mut self,
        plugin: &str,
        op: Op,
        dialog: bool,
        build: impl FnOnce(String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<Result<String, String>> {
        if self.plugins.pending.contains_key(plugin) {
            return None;
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if let Err(e) = live.send(&build(request_id.clone())) {
            return Some(Err(e.to_string()));
        }
        let id = request_id.clone();
        let timer = cx.background_executor().timer(op.wait());
        let timeout = cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                const NO_ANSWER: &str = "応答がありませんでした。";
                if this.plugins.finish(&id, false, Some(NO_ANSWER.into())).is_some() {
                    this.plugin_dialog_answered(&id, false, Some(NO_ANSWER));
                    this.plugins_update_all_step(cx);
                    cx.notify();
                }
            })
            .ok();
        });
        self.plugins.pending.insert(
            plugin.to_owned(),
            Pending {
                request_id: request_id.clone(),
                op,
                dialog,
                _timeout: timeout,
            },
        );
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
        if self.plugins.pending.contains_key(plugin) {
            return;
        }
        self.plugins.errors.remove(plugin);
        if let Some(Err(e)) = self.send_plugin_command(plugin, op, false, build, cx) {
            self.plugins
                .errors
                .insert(plugin.to_owned(), format!("{}{e}", op.failure()).into());
        }
        cx.notify();
    }

    pub(super) fn plugins_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let why = result.error.clone().filter(|e| !e.is_empty());
        let Some((plugin, op)) = self.plugins.finish(request_id, result.ok, why.clone()) else {
            return;
        };
        self.plugin_dialog_answered(request_id, result.ok, why.as_deref());
        if result.ok && op == Op::Remove {
            self.plugins.forget(&plugin);
        }
        if !result.ok && op == Op::Remove {
            // The grid shows it again, with why on its card.
            self.plugins.grid.removal.sent.remove(&plugin);
        }
        if result.ok && matches!(op, Op::Put | Op::Update) {
            self.grid_done(&plugin, op == Op::Put, cx);
        }
        self.plugins_update_all_step(cx);
        cx.notify();
    }

    fn start_plugin_update_all(&mut self, targets: Vec<UpdateTarget>, cx: &mut Context<Self>) {
        if targets.is_empty() || self.plugins.updating_all() {
            return;
        }
        for target in &targets {
            self.plugins.errors.remove(&target.id);
        }
        self.plugins.all = Some(UpdateAll::new(targets));
        self.plugins_update_all_step(cx);
    }

    /// Goes on with 「すべて更新」: once none is being updated, sends the next plugin's `plugin.update`, skipping those
    /// updated or removed meanwhile, and going on past one that cannot be sent.
    fn plugins_update_all_step(&mut self, cx: &mut Context<Self>) {
        if !self.plugins.updating_all() {
            return;
        }
        loop {
            let Screen::Connected(live) = &self.screen else {
                return;
            };
            let still: HashSet<String> = plugin::update_targets(&live.machines.plugins, live.machines.catalog.as_ref())
                .into_iter()
                .map(|t| t.id)
                .collect();
            let Some(all) = &mut self.plugins.all else {
                return;
            };
            let Some(target) = all.begin_next(|t| still.contains(&t.id)) else {
                break;
            };
            let id = target.id.clone();
            let sent = self.send_plugin_command(
                &target.id,
                Op::Update,
                false,
                |request_id| ClientToHub::PluginUpdate { request_id, plugin: id },
                cx,
            );
            let Some(all) = &mut self.plugins.all else {
                return;
            };
            match sent {
                Some(Ok(request_id)) => all.sent(request_id),
                Some(Err(why)) => all.send_failed(&why),
                None => all.send_failed("ほかの変更が終わるのを待っています。"),
            }
        }
        cx.notify();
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
        if self.plugins.updating_all() {
            return;
        }
        if let Some(all) = &mut self.plugins.all {
            all.forget(plugin);
        }
        let id = plugin.to_owned();
        self.plugin_command(
            plugin,
            Op::Update,
            |request_id| ClientToHub::PluginUpdate { request_id, plugin: id },
            cx,
        );
    }

    fn set_plugin_setting(&mut self, plugin: &str, key: &str, value: Value, cx: &mut Context<Self>) {
        let (id, key) = (plugin.to_owned(), key.to_owned());
        self.plugin_command(
            plugin,
            Op::Setting,
            |request_id| ClientToHub::PluginSetting {
                request_id,
                plugin: id,
                key,
                value: Some(value),
            },
            cx,
        );
    }

    /// Stores a value shared by the clients of a plugin (its web part's `useSharedState`), as its settings are stored.
    #[cfg(feature = "just-chat")]
    pub(super) fn set_plugin_shared(&mut self, plugin: &str, key: &str, value: Value, cx: &mut Context<Self>) {
        let (id, key) = (plugin.to_owned(), key.to_owned());
        self.plugin_command(
            plugin,
            Op::Setting,
            |request_id| ClientToHub::PluginShared {
                request_id,
                plugin: id,
                key,
                value,
            },
            cx,
        );
    }

    /// Saves what was typed for a text or number setting: on Enter, and as it loses the focus (`onBlur`) when something
    /// was typed since it was last saved (`typed`).
    fn save_plugin_text(&mut self, plugin: &str, key: &str, typed: bool, cx: &mut Context<Self>) {
        let Some(field) = self.plugins.fields.get(&(plugin.to_owned(), key.to_owned())) else {
            return;
        };
        let input = field.input.read(cx);
        if input.is_composing() {
            return;
        }
        let text = input.text().to_owned();
        if typed && text == field.saved {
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
                    self.plugins.errors.insert(plugin.to_owned(), why.into());
                    cx.notify();
                    return;
                }
            },
            Some(SettingKind::String { .. }) => Value::String(text.clone()),
            _ => return,
        };
        if let Some(field) = self.plugins.fields.get_mut(&(plugin.to_owned(), key.to_owned())) {
            field.saved = text;
        }
        self.set_plugin_setting(plugin, key, value, cx);
    }

    /// Opens or folds a plugin's settings. Opened, each text or number setting has an input with its value now.
    /// Opens a plugin's settings, on the settings screen at its section (gasho-web's `#/settings/p/<plugin>`).
    pub(super) fn open_plugin_settings(&mut self, plugin: &str, cx: &mut Context<Self>) {
        self.go(Route::Settings, cx);
        self.settings.show_plugin(plugin);
        cx.notify();
    }

    /// Draws with the theme plugin in use (P16), as gasho-web's `plugins/theme.ts` does on `snapshot` and `plugins`: the
    /// windows are drawn again in its colors, and they are kept for the next start, so that it opens in them. As
    /// gasho-web's localStorage, a file that cannot be written leaves the next start in Gasho's own colors at first.
    pub(super) fn apply_theme(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let values = super::theme::of_plugins(&live.machines.plugins);
        if super::theme::set(&values) {
            cx.refresh_windows();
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
        self.plugins.grid.removal.sent.retain(|id| installed.contains(id));
        let shown: Vec<String> = with_settings(live).iter().map(|info| info.id.clone()).collect();
        let gone: Vec<String> = self
            .plugins
            .open
            .iter()
            .filter(|id| !shown.contains(id))
            .cloned()
            .collect();
        for plugin in gone {
            self.plugins.forget(&plugin);
        }
        for plugin in shown {
            if !self.plugins.open.contains(&plugin) {
                self.make_plugin_fields(&plugin, cx);
            }
        }
    }

    fn make_plugin_fields(&mut self, plugin: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(info) = live.machines.plugins.iter().find(|i| i.id == plugin) else {
            return;
        };
        let texts: Vec<(String, String)> = info
            .server_settings()
            .filter(|(_, s)| matches!(s.kind, SettingKind::String { .. } | SettingKind::Number { .. }))
            .map(|(key, s)| {
                (
                    key.clone(),
                    plugin::setting_text(plugin::setting_value(info, key, s).as_ref()),
                )
            })
            .collect();
        self.plugins.open.insert(plugin.to_owned());
        for (key, text) in texts {
            let input = cx.new(|cx| TextInput::new(false, &text, "", cx).field().tab_stop());
            let (id, setting) = (plugin.to_owned(), key.clone());
            let submit = cx.subscribe(&input, move |this, _, event, cx| match event {
                InputEvent::Submit => this.save_plugin_text(&id, &setting, false, cx),
                InputEvent::Blur => this.save_plugin_text(&id, &setting, true, cx),
                _ => {}
            });
            self.plugins.fields.insert(
                (plugin.to_owned(), key),
                Field {
                    input,
                    saved: text,
                    _submit: submit,
                },
            );
        }
    }

    /// Opens the dialog that asks first.
    fn ask_plugin(&mut self, ask: PluginAsk, cx: &mut Context<Self>) {
        self.open_dialog(Dialog::Plugin(PluginConfirm::new(ask)), cx);
    }

    /// The dialog's 「追加して有効にする」「外す」「更新する」「入れる」: adding and removing wait with the dialog open, and say
    /// in it why they did not go; 「すべて更新」 and the grid's adding go on from the screen once it closes.
    pub(super) fn confirm_plugin_dialog(&mut self, cx: &mut Context<Self>) {
        if !self.plugins_open() {
            return;
        }
        let Some(Dialog::Plugin(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        let (plugin, op, build): (String, Op, Box<dyn FnOnce(String) -> ClientToHub>) = match &d.ask {
            PluginAsk::UpdateAll(targets) => {
                let targets = targets.clone();
                if let Some(live) = self.live_mut() {
                    live.dialog = None;
                }
                self.start_plugin_update_all(targets, cx);
                cx.notify();
                return;
            }
            PluginAsk::InstallFromGrid(p) => {
                let id = p.id.clone();
                if let Some(live) = self.live_mut() {
                    live.dialog = None;
                }
                self.grid_install(&id, true, None, cx);
                cx.notify();
                return;
            }
            PluginAsk::Install(p) => {
                let id = p.id.clone();
                (
                    id.clone(),
                    Op::Install,
                    Box::new(move |request_id| ClientToHub::PluginInstall { request_id, plugin: id }),
                )
            }
            PluginAsk::Remove { id, .. } => {
                let plugin = id.clone();
                (
                    id.clone(),
                    Op::Remove,
                    Box::new(move |request_id| ClientToHub::PluginRemove { request_id, plugin }),
                )
            }
        };
        let sent = self.send_plugin_command(&plugin, op, true, build, cx);
        if let Some(Dialog::Plugin(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Some(Ok(request_id)) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Some(Err(e)) => d.error = Some(format!("{}{e}", op.failure()).into()),
                None => d.error = Some("ほかの変更が終わるのを待っています。".into()),
            }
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

pub(super) fn render(
    live: &Live,
    plugins: &Plugins,
    width: f32,
    layer: &Slots,
    window: &mut Window,
    cx: &mut Context<Root>,
) -> AnyElement {
    if live.machines.beta_enabled(PLUGINS_CARD_GRID) {
        return super::plugins_grid::render(live, plugins, width, layer, window, cx).into_any_element();
    }
    render_list(live, plugins, layer, cx).into_any_element()
}

/// gasho-web's `BUTTON` of the plugins screen: `inline-flex items-center gap-1.5 rounded-lg border border-border px-2.5
/// py-1 text-xs hover:border-border-hover disabled:opacity-50`, with `mark` (`size-3.5`) before its label.
pub(super) fn plugin_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
    enabled: bool,
) -> Hovered<Stateful<Div>> {
    row()
        .id(id)
        .flex_none()
        .whitespace_nowrap()
        .gap(px(6.))
        .px(px(10.))
        .py_1()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .tw_text_xs()
        .text_color(FOREGROUND())
        .children(mark)
        .child(label.into())
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| if enabled { b.border_color(border_hover()) } else { b })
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
    match plugins.all.as_ref().and_then(|all| all.progress()) {
        Some((index, total, target)) => (format!("更新しています（{index}/{total}）：{}", target.name), true),
        None => (format!("すべて更新（{count}）"), false),
    }
}

/// gasho-web's `REMOVE_BUTTON`: a red trash can alone, 28 across, its ground red at 10% under the pointer.
fn remove_button(id: impl Into<ElementId>, enabled: bool) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .flex_none()
        .size(px(28.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .child(icon("trash-2", 16., DESTRUCTIVE()))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| if enabled { b.bg(soft(DESTRUCTIVE())) } else { b })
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

/// The reloading of the catalog (`requestCatalog(true)`), its icon turning while it is read.
fn reload_button(catalog: &PluginCatalog, online: bool, layer: &Slots, cx: &Context<Root>) -> Hovered<Stateful<Div>> {
    let enabled = online && !catalog.loading;
    let mark = if catalog.loading {
        anim::spinner("plugins-reload-spin", "refresh-cw", 14., FOREGROUND())
            .over(layer)
            .into_any_element()
    } else {
        icon("refresh-cw", 14., FOREGROUND()).into_any_element()
    };
    plugin_button("plugins-reload", "再読み込み", Some(mark), enabled).when(enabled, |b| {
        b.on_click(cx.listener(|this, _, _, cx| this.request_catalog(true, cx)))
    })
}

fn render_list(live: &Live, plugins: &Plugins, layer: &Slots, cx: &Context<Root>) -> impl IntoElement + use<> {
    let machines = &live.machines;
    let online = matches!(live.link, Link::Online);
    let catalog = machines.catalog.as_ref();
    let infos = &machines.plugins;
    let updates = plugin::updates_of(infos, catalog);
    let missing = plugin::not_in_catalog(infos, catalog);
    let available = plugin::available(infos, catalog, "");
    let groups = plugin::by_genre(&available, catalog.and_then(|c| c.genres.as_deref()));
    let targets = plugin::update_targets(infos, catalog);
    let (all_label, running) = update_all_label(plugins, targets.len());
    let all_shown = running || !targets.is_empty();
    let all_enabled = online && !running;
    div()
        .id("plugins")
        .size_full()
        .flex_1()
        .min_w_0()
        .overflow_y_scroll()
        .child(
            div()
                .w_full()
                .max_w(px(768.))
                .mx_auto()
                .p_6()
                .flex()
                .flex_col()
                .gap_6()
                .child(
                    row()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .min_w_0()
                                .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("プラグイン"))
                                .children(catalog_status(catalog)),
                        )
                        .child(
                            row()
                                .min_w_0()
                                .flex_wrap()
                                .justify_end()
                                .gap_2()
                                .when(all_shown, |b| {
                                    b.child(update_all_button(all_label, running, all_enabled, layer).when(
                                        all_enabled,
                                        |b| {
                                            b.on_click(cx.listener(move |this, _, _, cx| {
                                                this.ask_plugin(PluginAsk::UpdateAll(targets.clone()), cx)
                                            }))
                                        },
                                    ))
                                })
                                .when_some(catalog, |b, catalog| b.child(reload_button(catalog, online, layer, cx))),
                        ),
                )
                .child(section("入れたもの").child(if !machines.received {
                    empty_box("読み込み中…").into_any_element()
                } else if infos.is_empty() {
                    empty_box("まだプラグインは入っていません。").into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .children(plugin::installed(infos).into_iter().map(|info| {
                            installed_card(
                                info,
                                updates.get(&info.id).copied(),
                                missing.contains(&info.id),
                                plugin::genre_name(catalog, plugin::genre_of(info, catalog)),
                                plugin::plugin_note(infos, info),
                                live,
                                plugins,
                                online,
                                layer,
                                cx,
                            )
                        }))
                        .into_any_element()
                }))
                .when_some(catalog, |b, catalog| {
                    b.child(section("GashoPlugins にあるもの").child(if available.is_empty() {
                        empty_box(if catalog.checked_at.is_some() {
                            "ほかに入れられるプラグインはありません。"
                        } else if catalog.loading {
                            "一覧を読んでいます…"
                        } else {
                            "一覧をまだ読めていません。"
                        })
                        .into_any_element()
                    } else if let Some(groups) = groups {
                        div()
                            .flex()
                            .flex_col()
                            .gap_5()
                            .children(groups.into_iter().map(|group| {
                                let name = group.genre.map(|g| g.name.clone());
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .tw_text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(MUTED_FG())
                                            .child(name.clone().unwrap_or_else(|| "ジャンルなし".into())),
                                    )
                                    .child(
                                        div().flex().flex_col().gap_3().children(
                                            group
                                                .plugins
                                                .into_iter()
                                                .map(|p| catalog_card(p, name.as_deref(), online, cx)),
                                        ),
                                    )
                            }))
                            .into_any_element()
                    } else {
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .children(available.iter().map(|p| catalog_card(p, None, online, cx)))
                            .into_any_element()
                    }))
                }),
        )
        .scrollbars()
}

fn section(title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(title))
}

/// What is said under the title (gasho-web's `CatalogStatus`): with no catalog, what the screen lists; else only why
/// the catalog could not be read (where it is read from and when are not said: 「再読み込み」's icon turns while it is).
pub(super) fn catalog_status(catalog: Option<&PluginCatalog>) -> Option<Div> {
    let Some(catalog) = catalog else {
        return Some(
            div()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child("Gasho サーバーに入っているプラグインです。"),
        );
    };
    catalog.error.as_ref().map(|error| {
        div()
            .tw_text_xs()
            .text_color(rgb(RED_400))
            .child(format!("一覧を読めませんでした：{error}"))
    })
}

/// gasho-web's `CHIP`: `rounded-full border border-border px-1.5 py-px text-[11px] font-normal`.
fn chip(label: impl Into<SharedString>, text: impl Tint, edge: Rgba) -> Div {
    div()
        .flex_none()
        .px(px(6.))
        .py(px(1.))
        .rounded_full()
        .border_1()
        .border_color(edge)
        .text_size(px(11.))
        .line_height(px(15.))
        .font_weight(FontWeight::NORMAL)
        .text_color(text.tint())
        .child(label.into())
}

/// The name line of a card: the icon (`Palette` for a theme, `Puzzle` otherwise), the name and the version.
fn title_line(name: &str, version: &str, theme: bool) -> Div {
    row()
        .flex_wrap()
        .gap_x_2()
        .gap_y_1()
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(icon(if theme { "palette" } else { "puzzle" }, 16., MUTED_FG()))
        .child(name.to_owned())
        .when(!version.is_empty(), |b| {
            b.child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::NORMAL)
                    .tabular_nums()
                    .text_color(MUTED_FG())
                    .child(version.to_owned()),
            )
        })
}

/// A line of `text-xs` in `color`.
fn said(text: impl Into<SharedString>, color: u32) -> Div {
    div().tw_text_xs().text_color(rgb(color)).child(text.into())
}

/// Whether the screen tells that `info`'s web part is not run here: it has one, and it is not built into this app.
pub(super) fn web_unused(info: &PluginInfo) -> bool {
    info.manifest.web.is_some() && !super::builtin_plugins::is_builtin(&info.id)
}

#[allow(clippy::too_many_arguments)]
fn installed_card(
    info: &PluginInfo,
    update: Option<&CatalogPlugin>,
    missing: bool,
    genre: Option<&str>,
    warning: Option<String>,
    live: &Live,
    plugins: &Plugins,
    online: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> Div {
    let pending = plugins.pending.get(&info.id).map(|p| p.op);
    // While 「すべて更新」 updates it, it is busy as when its own 「更新」 was pressed.
    let updating = pending == Some(Op::Update);
    let enabled = online && pending.is_none();
    // 「すべて更新」 is going: its own turn for each, so none by hand.
    let update_enabled = enabled && !plugins.updating_all();
    let can_update = update.filter(|u| plugin::api_supported(&u.api));
    let all_failure = plugins
        .all
        .as_ref()
        .and_then(|all| all.failures.get(&info.id))
        .filter(|_| can_update.is_some());
    let id = info.id.clone();
    let name = info.name().to_owned();
    let has_settings = has_settings(info);
    let theme = info.manifest.theme.is_some();
    let button_id = |what: &str| SharedString::from(format!("plugin-{what}-{}", info.id));
    card()
        .child(
            row()
                .items_start()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            title_line(&name, &info.manifest.version, theme)
                                .when_some(update, |b, u| {
                                    b.child(
                                        div()
                                            .tw_text_xs()
                                            .font_weight(FontWeight::NORMAL)
                                            .text_color(rgb(if can_update.is_some() {
                                                rgb(SKY_300)
                                            } else {
                                                MUTED_FG()
                                            }))
                                            .child(if can_update.is_some() {
                                                format!("（{} に更新できる）", u.version)
                                            } else {
                                                format!("（{} は API {} が要る）", u.version, u.api)
                                            }),
                                    )
                                })
                                // A theme that names no genre the catalog lists still says it is one.
                                .when_some(genre, |b, g| b.child(chip(g.to_owned(), MUTED_FG(), border())))
                                .when(genre.is_none() && theme, |b| {
                                    b.child(chip("テーマ", MUTED_FG(), border()))
                                })
                                .when(info.dev, |b| b.child(chip("開発中", SKY_300, alpha(SKY, 0x66))))
                                .when(missing, |b| {
                                    b.child(chip("GashoPlugins の一覧にない", AMBER_400, alpha(AMBER, 0x4d)))
                                }),
                        )
                        .when_some(info.manifest.description.as_ref(), |b, d| {
                            b.child(note(d.clone()).mt_1())
                        })
                        .child(note(info.id.clone()).mt_1().font_family(MONO).text_size(px(11.))),
                )
                .child(
                    row()
                        .flex_none()
                        .flex_wrap()
                        .gap_2()
                        .when_some(can_update, |b, _| {
                            let mark = if updating {
                                anim::spinner(button_id("update-spin"), "loader-circle", 14., FOREGROUND())
                                    .over(layer)
                                    .into_any_element()
                            } else {
                                icon("circle-arrow-up", 14., FOREGROUND()).into_any_element()
                            };
                            b.child(
                                plugin_button(
                                    button_id("update"),
                                    if updating { "更新しています…" } else { "更新" },
                                    Some(mark),
                                    update_enabled,
                                )
                                .when(update_enabled, |b| {
                                    let id = id.clone();
                                    b.on_click(cx.listener(move |this, _, _, cx| this.update_plugin(&id, cx)))
                                }),
                            )
                        })
                        .when(has_settings && info.enabled, |b| {
                            b.child(
                                plugin_button(
                                    button_id("settings"),
                                    "設定",
                                    Some(icon("settings-2", 14., FOREGROUND()).into_any_element()),
                                    true,
                                )
                                .on_click({
                                    let id = id.clone();
                                    cx.listener(move |this, _, _, cx| this.open_plugin_settings(&id, cx))
                                }),
                            )
                        })
                        .child(
                            switch(button_id("enabled"), info.enabled, enabled)
                                .tooltip(super::tooltip::text(if info.enabled { "有効" } else { "無効" }))
                                .when(enabled, |b| {
                                    let (id, on) = (id.clone(), info.enabled);
                                    b.on_click(cx.listener(move |this, _, _, cx| this.set_plugin_enabled(&id, !on, cx)))
                                }),
                        )
                        .child(
                            remove_button(button_id("remove"), enabled)
                                .tooltip(super::tooltip::text("外す"))
                                .when(enabled, |b| {
                                    let (id, name, dev) = (id.clone(), name.clone(), info.dev);
                                    b.on_click(cx.listener(move |this, _, _, cx| {
                                        this.ask_plugin(
                                            PluginAsk::Remove {
                                                id: id.clone(),
                                                name: name.clone(),
                                                dev,
                                            },
                                            cx,
                                        )
                                    }))
                                }),
                        ),
                ),
        )
        .when_some(info.error.as_ref(), |b, e| b.child(said(e.clone(), RED_400)))
        .when_some(plugins.errors.get(&info.id), |b, e| b.child(said(e.clone(), RED_400)))
        .when_some(all_failure, |b, e| b.child(said(e.clone(), RED_400)))
        .when_some(warning, |b, n| b.child(said(n, AMBER_400)))
        .when(web_unused(info) && info.enabled, |b| {
            b.child(note(plugin::WEB_PART_NOTE))
        })
        .when_some(plugin::permissions_text(&info.manifest.permissions), |b, p| {
            b.child(note(p))
        })
        // Disabled, it runs nowhere: every working server would only say so.
        .when(info.manifest.daemon.is_some() && info.enabled, |b| {
            b.child(daemon_states(info, &live.machines.list))
        })
}

/// The dot and the words of a daemon part's state (gasho-web's `STATE`): none for a state it has no words for.
pub(super) fn state_look(state: Option<PluginDaemonState>) -> (Option<&'static str>, gpui::Rgba, Rgba) {
    let muted = MUTED_FG();
    match state {
        Some(PluginDaemonState::Running) => (Some("動いている"), rgb(EMERALD_400), rgb(EMERALD_400)),
        Some(PluginDaemonState::Old) => (Some("gasho-daemon が古い"), rgb(AMBER_400), rgb(AMBER_400)),
        Some(PluginDaemonState::Failed) => (Some("失敗"), rgb(RED_400), rgb(RED_400)),
        Some(PluginDaemonState::Offline) => (Some("オフライン"), MUTED_FG(), alpha(MUTED_FG(), 0x80)),
        Some(s @ (PluginDaemonState::Stopped | PluginDaemonState::Off)) => (Some(s.label()), MUTED_FG(), muted),
        Some(PluginDaemonState::Unknown) | None => (None, MUTED_FG(), alpha(MUTED_FG(), 0x80)),
    }
}

/// How the daemon part stands on each working server: it runs on every one of them while the plugin is enabled.
fn daemon_states(info: &PluginInfo, machines: &[MachineInfo]) -> Div {
    if machines.is_empty() {
        return note("working server はまだ登録されていません。");
    }
    div()
        .flex()
        .flex_col()
        .gap_1()
        .tw_text_xs()
        .child(
            row()
                .items_start()
                .gap_3()
                .child(div().flex_none().text_color(MUTED_FG()).child("working server"))
                .child(
                    row()
                        .min_w_0()
                        .flex_wrap()
                        .gap_x_4()
                        .gap_y_1()
                        .children(machines.iter().map(|m| {
                            let (label, color, dot) = state_look(info.daemon.get(&m.id).map(|d| d.state));
                            row()
                                .min_w_0()
                                .gap(px(6.))
                                .child(div().flex_none().size(px(6.)).rounded_full().bg(dot))
                                .child(div().min_w_0().truncate().child(m.name.clone()))
                                .children(
                                    label
                                        .map(|l| div().flex_none().whitespace_nowrap().text_color(rgb(color)).child(l)),
                                )
                        })),
                ),
        )
        .children(machines.iter().filter_map(|m| {
            let error = info.daemon.get(&m.id)?.error.as_ref()?;
            Some(div().text_color(rgb(RED_400)).child(format!("{}：{error}", m.name)))
        }))
}

/// The settings a plugin built into this app keeps itself, above those of its manifest: Just Chat's working server.
fn own_settings(info: &PluginInfo, machines: &[MachineInfo], enabled: bool, cx: &Context<Root>) -> Option<AnyElement> {
    #[cfg(feature = "just-chat")]
    return super::just_chat::settings(info, machines, enabled, cx);
    #[cfg(not(feature = "just-chat"))]
    {
        let _ = (info, machines, enabled, cx);
        None
    }
}

/// Whether the settings screen has a section of `info`'s settings: those of its manifest this app changes, or its own
/// (gasho-web's `usePluginsWithSettings`).
fn has_settings(info: &PluginInfo) -> bool {
    #[cfg(feature = "just-chat")]
    let own = info.id == gasho_gpui_just_chat::JustChat::ID;
    #[cfg(not(feature = "just-chat"))]
    let own = false;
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
        .children(own_settings(info, &live.machines.list, enabled, cx))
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
                            b.w(px(112.))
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
                // Those kept by gasho-hub are the only ones changed here: a browser's are kept by that browser.
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(MUTED_FG())
                        .child("すべてのブラウザーで共通の設定"),
                ),
        )
        .child(control)
}

/// A plugin of the catalog that is not installed: added after the questions of the dialog.
fn catalog_card(plugin: &CatalogPlugin, genre: Option<&str>, online: bool, cx: &Context<Root>) -> Div {
    let problem = (!plugin::api_supported(&plugin.api)).then(|| plugin::needs_api(&plugin.api));
    let enabled = online && problem.is_none();
    let target = plugin.clone();
    card().child(
        row()
            .items_start()
            .flex_wrap()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        title_line(&plugin.name, &plugin.version, false)
                            .when_some(genre, |b, g| b.child(chip(g.to_owned(), MUTED_FG(), border()))),
                    )
                    .when_some(plugin.description.as_ref(), |b, d| b.child(note(d.clone()).mt_1()))
                    .when_some(plugin::permissions_text(&plugin.permissions), |b, p| {
                        b.child(note(p).mt_1())
                    })
                    .when_some(problem, |b, p| b.child(said(p, AMBER_400).mt_1())),
            )
            .child(
                plugin_button(
                    SharedString::from(format!("plugin-add-{}", plugin.id)),
                    "追加",
                    Some(icon("plus", 14., FOREGROUND()).into_any_element()),
                    enabled,
                )
                .when(enabled, |b| {
                    b.on_click(cx.listener(move |this, _, _, cx| {
                        this.ask_plugin(PluginAsk::Install(Box::new(target.clone())), cx)
                    }))
                }),
            ),
    )
}

// Linux only, as `ui::tests`, whose Root these use.
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use serde_json::json;

    use super::super::tests::root_for_test;
    use super::*;

    fn result(json: Value) -> CommandResult {
        serde_json::from_value(json).unwrap()
    }

    fn waiting(root: &mut Root, plugin: &str, request_id: &str, op: Op, cx: &mut Context<Root>) {
        let timeout = cx.spawn(async move |_, _| {});
        root.plugins.pending.insert(
            plugin.to_owned(),
            Pending {
                request_id: request_id.to_owned(),
                op,
                dialog: false,
                _timeout: timeout,
            },
        );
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
                waiting(root, "github", "r1", Op::Install, cx);
                // Another request's answer is not this one's.
                root.plugins_result("other", &result(json!({"ok": true})), cx);
                assert!(root.plugins.pending.contains_key("github"));

                root.plugins_result("r1", &result(json!({"ok": false, "error": "取れません"})), cx);
                assert!(root.plugins.pending.is_empty());
                assert_eq!(root.plugins.errors["github"], "取れません");

                // A failure that says nothing is said as what was asked.
                waiting(root, "github", "r2", Op::Update, cx);
                root.plugins_result("r2", &result(json!({"ok": false})), cx);
                assert_eq!(root.plugins.errors["github"], "更新できませんでした。");

                waiting(root, "github", "r3", Op::Enable, cx);
                root.plugins_result("r3", &result(json!({"ok": true})), cx);
                assert!(root.plugins.pending.is_empty());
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
                root.plugins.connection_lost();
                assert!(root.plugins.pending.is_empty());
                assert_eq!(root.plugins.errors["a"], "接続が切れました。");
                assert_eq!(root.plugins.errors["b"], "接続が切れました。");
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
                assert!(root.plugins.pending.is_empty());
                assert!(root.plugins.errors["github"].starts_with("変えられませんでした。"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_plugin_waits_for_one_command_at_a_time() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                waiting(root, "github", "r1", Op::Update, cx);
                root.set_plugin_enabled("github", false, cx);
                // Not sent, so not failed either: the update is still waited for.
                assert_eq!(root.plugins.pending["github"].request_id, "r1");
                assert!(root.plugins.errors.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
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
                assert_eq!(live.route, Route::Settings);
                assert!(root.plugins.open.contains("github"));
                let mut keys: Vec<&str> = root.plugins.fields.keys().map(|(_, key)| key.as_str()).collect();
                keys.sort();
                assert_eq!(keys, ["limit", "token"]);
                let limit = &root.plugins.fields[&("github".to_owned(), "limit".to_owned())];
                assert_eq!(limit.input.read(cx).text(), "8");

                // Not a number: nothing is sent, and it is said.
                limit.input.clone().update(cx, |input, cx| input.set_text("many", cx));
                root.save_plugin_text("github", "limit", false, cx);
                assert_eq!(root.plugins.errors["github"], "数を入れてください。");
                assert!(root.plugins.pending.is_empty());

                // Turned off, it has no section, and its fields go.
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.plugins[0].enabled = false;
                }
                root.plugin_fields(cx);
                assert!(root.plugins.open.is_empty() && root.plugins.fields.is_empty());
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
                assert!(root.plugins.open.is_empty() && root.plugins.fields.is_empty());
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
        root.plugins.all = Some(all);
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
                let all = root.plugins.all.as_ref().unwrap();
                // The run keeps why, not the card's own error.
                assert_eq!(all.failures["a"], "1.1.0 に更新できませんでした。取れません");
                assert!(root.plugins.errors.is_empty());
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
                let all = root.plugins.all.as_ref().unwrap();
                assert!(!all.failures.contains_key("a"));
                assert!(!root.plugins.errors.contains_key("a"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn confirm(root: &Root) -> &PluginConfirm {
        let Screen::Connected(live) = &root.screen else {
            panic!("not connected");
        };
        match &live.dialog {
            Some(Dialog::Plugin(d)) => d,
            _ => panic!("no plugin dialog"),
        }
    }

    fn dialog_open(root: &Root) -> bool {
        matches!(&root.screen, Screen::Connected(live) if live.dialog.is_some())
    }

    /// The dialog of `ask`, open on the plugins screen, waiting for `request_id` about `plugin`.
    fn asked_and_sent(root: &mut Root, ask: PluginAsk, plugin: &str, op: Op, request_id: &str, cx: &mut Context<Root>) {
        root.go(Route::Plugins, cx);
        root.ask_plugin(ask, cx);
        waiting(root, plugin, request_id, op, cx);
        root.plugins.pending.get_mut(plugin).unwrap().dialog = true;
        if let Screen::Connected(live) = &mut root.screen
            && let Some(Dialog::Plugin(d)) = &mut live.dialog
        {
            d.busy = Some(request_id.to_owned());
        }
    }

    fn catalog_plugin(id: &str) -> Box<CatalogPlugin> {
        Box::new(serde_json::from_value(json!({"id": id, "name": "Kanban", "version": "1.0.0", "api": "1.0"})).unwrap())
    }

    #[test]
    fn adding_waits_in_its_dialog_and_says_there_why_it_did_not_go() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                asked_and_sent(
                    root,
                    PluginAsk::Install(catalog_plugin("kanban")),
                    "kanban",
                    Op::Install,
                    "r1",
                    cx,
                );
                // While it waits, it stays open: neither Esc nor a press outside closes it.
                root.close_modal(cx);
                assert!(confirm(root).busy.is_some());

                root.plugins_result("r1", &result(json!({"ok": false, "error": "取れません"})), cx);
                let d = confirm(root);
                assert!(d.busy.is_none());
                assert_eq!(d.error.as_deref(), Some("取れません"));
                // Said in the dialog, not on the card.
                assert!(root.plugins.errors.is_empty());

                // Sent again, and it went: the dialog closes.
                waiting(root, "kanban", "r2", Op::Install, cx);
                root.plugins.pending.get_mut("kanban").unwrap().dialog = true;
                if let Screen::Connected(live) = &mut root.screen
                    && let Some(Dialog::Plugin(d)) = &mut live.dialog
                {
                    d.busy = Some("r2".into());
                }
                root.plugins_result("r2", &result(json!({"ok": true})), cx);
                assert!(!dialog_open(root));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn removing_that_says_nothing_of_why_it_failed_says_it_could_not() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let ask = PluginAsk::Remove {
                    id: "github".into(),
                    name: "GitHub".into(),
                    dev: false,
                };
                asked_and_sent(root, ask, "github", Op::Remove, "r1", cx);
                root.plugins_result("r1", &result(json!({"ok": false})), cx);
                assert_eq!(confirm(root).error.as_deref(), Some("外せませんでした。"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_dialog_whose_command_cannot_be_sent_says_so_in_it() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.go(Route::Plugins, cx);
                root.ask_plugin(PluginAsk::Install(catalog_plugin("kanban")), cx);
                root.confirm_plugin_dialog(cx);
                let d = confirm(root);
                assert!(d.busy.is_none());
                assert!(d.error.as_deref().unwrap().starts_with("追加できませんでした。"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn update_all_closes_its_dialog_and_starts() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                root.go(Route::Plugins, cx);
                root.ask_plugin(PluginAsk::UpdateAll(targets), cx);
                root.confirm_plugin_dialog(cx);
                assert!(!dialog_open(root));
                // Started: each one was tried (none can be sent here).
                assert_eq!(root.plugins.all.as_ref().unwrap().failures.len(), 3);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_lost_connection_fails_the_plugin_being_updated_and_starts_no_other() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                updating_first(root, targets, "r1", cx);
                root.plugins.connection_lost();
                let all = root.plugins.all.as_ref().unwrap();
                assert_eq!(all.failures["a"], "1.1.0 に更新できませんでした。接続が切れました。");
                assert!(all.is_finished() && all.failures.len() == 1);
                assert!(root.plugins.errors.is_empty());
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
                assert!(root.plugins.errors.is_empty() && root.plugins.pending.len() == 1);

                root.plugins_result("r1", &result(json!({"ok": false})), cx);
                assert!(root.plugins.all.as_ref().unwrap().failures.contains_key("b"));
                root.update_plugin("b", cx);
                assert!(!root.plugins.all.as_ref().unwrap().failures.contains_key("b"));
                // Its own update says on the card why it could not be sent.
                assert!(root.plugins.errors["b"].starts_with("更新できませんでした。"));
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
