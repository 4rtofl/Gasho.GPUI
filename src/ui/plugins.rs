//! The plugins screen, as gasho-web's `views/plugins.tsx`: the plugins installed on gasho-hub (to turn on and off, update,
//! remove and set), and the plugins of GashoPlugins' catalog by genre (to search and add). What a plugin's web part and
//! daemon part do is not run here: this app only manages them (4rtofl/Gasho.GPUI#53).

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use gasho_gpui::plugin::{
    self, CatalogPlugin, PluginCatalog, PluginDaemonState, PluginInfo, PluginSetting, SettingKind, UpdateAll,
    UpdateTarget,
};
use gasho_gpui::state::{ClientToHub, CommandResult, MachineInfo};
use gasho_gpui::usage::{now_ms, relative_time};
use gpui::{
    AnyElement, Context, Div, Entity, FontWeight, PromptButton, PromptLevel, SharedString, Subscription, Task, Window,
    div, prelude::*, px, rgb,
};
use serde_json::Value;

use super::anim::{self, Slots};
use super::devices::{card, note, row, small_button};
use super::icons::icon;
use super::input::{InputEvent, TextInput};
use super::scrollbar::ScrollbarsExt;
use super::theme::{
    AMBER, DESTRUCTIVE, EMERALD, FOREGROUND, MONO, MUTED_FG, PRIMARY_FG, RADIUS_MD, RADIUS_XL, SKY, SUBTLE_FG, TwText,
    border, button, quiet_button,
};
use super::{Link, Live, Root, Route, Screen};

/// Adding and updating fetch the plugin's file first (gasho-hub gives up after 2 minutes).
const INSTALL_WAIT: Duration = Duration::from_secs(150);
const CHANGE_WAIT: Duration = Duration::from_secs(20);

/// What a plugin is being asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Enable,
    Setting,
    Install,
    Update,
    Remove,
}

impl Op {
    fn wait(self) -> Duration {
        match self {
            Self::Install | Self::Update => INSTALL_WAIT,
            _ => CHANGE_WAIT,
        }
    }

    fn failure(self) -> &'static str {
        match self {
            Self::Enable | Self::Setting => "変えられませんでした。",
            Self::Install => "追加できませんでした。",
            Self::Update => "更新できませんでした。",
            Self::Remove => "外せませんでした。",
        }
    }

    fn working(self) -> &'static str {
        match self {
            Self::Enable | Self::Setting => "反映しています…",
            Self::Install => "追加しています…",
            Self::Update => "更新しています…",
            Self::Remove => "外しています…",
        }
    }
}

/// The command a plugin is waiting for the answer to. A timer gives up on it.
struct Pending {
    request_id: String,
    op: Op,
    _timeout: Task<()>,
}

/// The input of a text or number setting, and the subscription that saves it on Enter.
struct Field {
    input: Entity<TextInput>,
    _submit: Subscription,
}

pub(super) struct Plugins {
    search: Entity<TextInput>,
    /// By plugin id: one command at a time for each.
    pending: HashMap<String, Pending>,
    /// By plugin id: why the last command failed.
    errors: HashMap<String, SharedString>,
    /// The plugins whose settings are open.
    open: HashSet<String>,
    /// By plugin id and setting key.
    fields: HashMap<(String, String), Field>,
    /// 「すべて更新」: the run under way, or the last one, whose outcomes the cards keep saying until the next.
    all: Option<UpdateAll>,
}

impl Plugins {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let search = cx.new(|cx| TextInput::new(false, "", "プラグインを検索…", cx).bare());
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self {
            search,
            pending: HashMap::new(),
            errors: HashMap::new(),
            open: HashSet::new(),
            fields: HashMap::new(),
            all: None,
        }
    }

    pub(super) fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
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
    pub(super) fn leave(&mut self) {
        if let Some(all) = &mut self.all {
            all.cancel();
        }
    }

    fn updating_all(&self) -> bool {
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
        if !ok && !in_all {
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

enum Confirm {
    Install(Box<CatalogPlugin>),
    Remove { id: String, name: String, dev: bool },
    UpdateAll(Vec<UpdateTarget>),
}

impl Root {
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
                if this
                    .plugins
                    .finish(&id, false, Some("応答がありませんでした。".into()))
                    .is_some()
                {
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
                _timeout: timeout,
            },
        );
        Some(Ok(request_id))
    }

    /// Sends one command about `plugin` from its card: why it could not be sent is said on the card.
    fn plugin_command(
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
        if let Some(Err(e)) = self.send_plugin_command(plugin, op, build, cx) {
            self.plugins
                .errors
                .insert(plugin.to_owned(), format!("{}{e}", op.failure()).into());
        }
        cx.notify();
    }

    pub(super) fn plugins_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let why = result.error.clone().filter(|e| !e.is_empty());
        let Some((plugin, op)) = self.plugins.finish(request_id, result.ok, why) else {
            return;
        };
        if result.ok && op == Op::Remove {
            self.plugins.forget(&plugin);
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

    fn set_plugin_enabled(&mut self, plugin: &str, enabled: bool, cx: &mut Context<Self>) {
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

    fn update_plugin(&mut self, plugin: &str, cx: &mut Context<Self>) {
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

    /// Saves what was typed for a text or number setting.
    fn save_plugin_text(&mut self, plugin: &str, key: &str, cx: &mut Context<Self>) {
        let Some(field) = self.plugins.fields.get(&(plugin.to_owned(), key.to_owned())) else {
            return;
        };
        let input = field.input.read(cx);
        if input.is_composing() {
            return;
        }
        let text = input.text().to_owned();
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
            Some(SettingKind::String { .. }) => Value::String(text),
            _ => return,
        };
        self.set_plugin_setting(plugin, key, value, cx);
    }

    /// Opens or folds a plugin's settings. Opened, each text or number setting has an input with its value now.
    /// Opens a plugin's settings, on the settings screen at its section (gasho-web's `#/settings/p/<plugin>`).
    pub(super) fn open_plugin_settings(&mut self, plugin: &str, cx: &mut Context<Self>) {
        self.go(Route::Settings, cx);
        self.settings.show_plugin(plugin);
        cx.notify();
    }

    /// Makes the fields of the text and number settings of the plugins the settings screen shows, with their values,
    /// and forgets those of the plugins it no longer shows (gasho-web's sections are drawn anew).
    pub(super) fn plugin_fields(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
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
            let input = cx.new(|cx| TextInput::new(false, &text, "", cx).bare());
            let (id, setting) = (plugin.to_owned(), key.clone());
            let submit = cx.subscribe(&input, move |this, _, event, cx| {
                if matches!(event, InputEvent::Submit) {
                    this.save_plugin_text(&id, &setting, cx);
                }
            });
            self.plugins
                .fields
                .insert((plugin.to_owned(), key), Field { input, _submit: submit });
        }
    }

    fn confirm_plugin_action(&mut self, action: Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let (title, detail, label) = match &action {
            Confirm::Install(plugin) => {
                let mut lines = vec![format!(
                    "{}{}",
                    plugin.version,
                    plugin.description.as_deref().map_or_else(String::new, |d| format!("　{d}"))
                )];
                lines.extend(plugin::permissions_text(&plugin.permissions));
                lines.push("追加すると、すぐに有効になります。プラグインは、Gasho の画面と同じ権限で動きます。".into());
                if plugin.daemon {
                    lines.push("working server で動く部分は、すべての working server で動かします（あとから登録したものでも）。".into());
                }
                (format!("{} を追加しますか？", plugin.name), lines.join("\n"), "追加して有効にする")
            }
            Confirm::Remove { name, dev, .. } => (
                format!("{name} を外しますか？"),
                if *dev {
                    "Gasho サーバーに置いたリンクだけを消します。作っているプラグインのフォルダーは、そのまま残ります。"
                } else {
                    "プラグインのファイルと、Gasho サーバーに保存したこのプラグインの設定を消します。開いている画面と gasho-daemon からも、すぐに外れます。"
                }
                .to_owned(),
                "外す",
            ),
            Confirm::UpdateAll(targets) => (
                format!("{} 個のプラグインを更新しますか？", targets.len()),
                plugin::describe_updates(targets),
                "更新する",
            ),
        };
        let answer = window.prompt(
            PromptLevel::Warning,
            &title,
            Some(&detail),
            &[
                PromptButton::Ok(label.into()),
                PromptButton::Cancel("キャンセル".into()),
            ],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                this.update(cx, |this, cx| {
                    if !this.plugins_open() {
                        return;
                    }
                    match action {
                        Confirm::Install(plugin) => {
                            let id = plugin.id.clone();
                            this.plugin_command(
                                &plugin.id,
                                Op::Install,
                                |request_id| ClientToHub::PluginInstall { request_id, plugin: id },
                                cx,
                            )
                        }
                        Confirm::Remove { id, .. } => {
                            let plugin = id.clone();
                            this.plugin_command(
                                &id,
                                Op::Remove,
                                |request_id| ClientToHub::PluginRemove { request_id, plugin },
                                cx,
                            )
                        }
                        Confirm::UpdateAll(targets) => this.start_plugin_update_all(targets, cx),
                    }
                })
                .ok();
            }
        })
        .detach();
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

pub(super) fn render(live: &Live, plugins: &Plugins, layer: &Slots, cx: &Context<Root>) -> impl IntoElement + use<> {
    let machines = &live.machines;
    let online = matches!(live.link, Link::Online);
    let catalog = machines.catalog.as_ref();
    let infos = &machines.plugins;
    let updates = plugin::updates_of(infos, catalog);
    let missing = plugin::not_in_catalog(infos, catalog);
    let query = plugins.search.read(cx).text().to_owned();
    let available = plugin::available(infos, catalog, &query);
    let groups = plugin::by_genre(&available, catalog.and_then(|c| c.genres.as_deref()));
    let now = now_ms();
    let targets = plugin::update_targets(infos, catalog);
    let progress = plugins.all.as_ref().and_then(|all| all.progress());
    let all_label = match progress {
        Some((index, total, target)) => format!("更新しています（{index}/{total}）：{}", target.name),
        None => format!("すべて更新（{}）", targets.len()),
    };
    let all_shown = progress.is_some() || !targets.is_empty();
    let all_enabled = online && !plugins.updating_all();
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
                .gap_5()
                .child(
                    row()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("プラグイン"))
                                .child(catalog_status(catalog, now)),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .justify_end()
                                .gap_2()
                                .when(all_shown, |b| {
                                    b.child(
                                        button("plugins-update-all", all_label, all_enabled)
                                            .tw_text_xs()
                                            .when(progress.is_some(), |b| {
                                                b.flex_row_reverse().gap(px(6.)).child(
                                                    anim::spinner(
                                                        "plugins-update-all-spin",
                                                        "loader-circle",
                                                        14.,
                                                        anim::dimmed(PRIMARY_FG),
                                                    )
                                                    .over(layer),
                                                )
                                            })
                                            .when(all_enabled, |b| {
                                                b.on_click(cx.listener(move |this, _, window, cx| {
                                                    this.confirm_plugin_action(
                                                        Confirm::UpdateAll(targets.clone()),
                                                        window,
                                                        cx,
                                                    )
                                                }))
                                            }),
                                    )
                                })
                                .when_some(catalog, |b, catalog| {
                                    let enabled = online && !catalog.loading;
                                    b.child(
                                        small_button(
                                            "plugins-reload",
                                            "再読み込み",
                                            (!catalog.loading).then_some("refresh-cw"),
                                            false,
                                            enabled,
                                        )
                                        .when(catalog.loading, |b| {
                                            b.flex_row_reverse().child(
                                                anim::spinner(
                                                    "plugins-reload-spin",
                                                    "refresh-cw",
                                                    14.,
                                                    anim::dimmed(FOREGROUND),
                                                )
                                                .over(layer),
                                            )
                                        })
                                        .when(enabled, |b| {
                                            b.on_click(cx.listener(|this, _, _, cx| this.request_catalog(true, cx)))
                                        }),
                                    )
                                }),
                        ),
                )
                .child(section("入れたもの").child(if !machines.received {
                    note("読み込み中…").into_any_element()
                } else if infos.is_empty() {
                    note("まだプラグインは入っていません。").into_any_element()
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
                                &machines.list,
                                plugins,
                                online,
                                layer,
                                cx,
                            )
                        }))
                        .into_any_element()
                }))
                .when_some(catalog, |b, catalog| {
                    b.child(
                        section("GashoPlugins にあるもの")
                            .child(
                                // Inside a row, as devices.rs has it: as a child of the column the field was laid out
                                // 24px wide (its placeholder one character to a line) under the bar drawn full width.
                                row().child(
                                    row()
                                        .flex_1()
                                        .min_w_0()
                                        .h_9()
                                        .gap_2()
                                        .px_3()
                                        .rounded(px(RADIUS_XL))
                                        .bg(rgb(super::theme::CARD))
                                        .child(icon("search", 14., rgb(MUTED_FG)))
                                        .child(div().flex_1().min_w_0().child(plugins.search.clone())),
                                ),
                            )
                            .child(if available.is_empty() {
                                note(if !query.trim().is_empty() {
                                    "検索に一致するプラグインはありません。"
                                } else if catalog.checked_at.is_some() {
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
                                                    .text_color(rgb(MUTED_FG))
                                                    .child(name.clone().unwrap_or_else(|| "ジャンルなし".into())),
                                            )
                                            .children(group.plugins.into_iter().map(|p| {
                                                catalog_card(p, name.as_deref(), plugins, online, cx)
                                            }))
                                    }))
                                    .into_any_element()
                            } else {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .children(available.iter().map(|p| catalog_card(p, None, plugins, online, cx)))
                                    .into_any_element()
                            }),
                    )
                })
                .child(note(
                    "作っているプラグインは、Gasho サーバーで npm run hub:plugin -- add --link <dist フォルダー> を実行して入れます。ビルドするたびに、画面と gasho-daemon が新しいバージョンに入れ替わります。",
                )),
        )
        .scrollbars()
}

/// Two buttons, the one for the value now filled: gasho-web's switches.
fn choice_pair(
    id: SharedString,
    options: [(&'static str, bool); 2],
    current: bool,
    enabled: bool,
    pick: impl Fn(&mut Root, bool, &mut Context<Root>) + Clone + 'static,
    cx: &Context<Root>,
) -> Div {
    row().gap_1().children(options.map(|(label, value)| {
        let on = current == value;
        let id = SharedString::from(format!("{id}-{}", u8::from(value)));
        let button = if on {
            button(id, label, enabled)
        } else {
            quiet_button(id, label, enabled)
        };
        let pick = pick.clone();
        button.h_7().tw_text_xs().when(enabled && !on, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| pick(this, value, cx)))
        })
    }))
}

fn section(title: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(title))
}

/// Which repository the catalog is read from, when it was last read, and why it could not be read.
fn catalog_status(catalog: Option<&PluginCatalog>, now: f64) -> Div {
    let Some(catalog) = catalog else {
        return note("Gasho サーバーに入っているプラグインです。").text_size(px(13.));
    };
    let when = catalog.checked_at.map(|at| relative_time(at, now));
    // After a failure, the list shown is the one read before (if any).
    let note_text = match (&when, catalog.loading, &catalog.error) {
        (_, true, _) => "（読んでいます…）".to_owned(),
        (None, ..) => String::new(),
        (Some(when), _, Some(_)) => format!("（{when}読んだもの）"),
        (Some(when), _, None) => format!("（{when}確認）"),
    };
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .child(note(format!("{} の一覧{note_text}", catalog.repo)).text_size(px(13.)))
        .when_some(catalog.error.as_ref(), |b, error| {
            b.child(note(format!("一覧を読めませんでした：{error}")).text_color(rgb(DESTRUCTIVE)))
        })
}

fn chip(label: impl Into<SharedString>, color: u32) -> Div {
    div()
        .flex_none()
        .px(px(6.))
        .rounded_full()
        .border_1()
        .border_color(border())
        .text_size(px(11.))
        .text_color(rgb(color))
        .child(label.into())
}

fn title_line(name: &str, version: &str) -> Div {
    row()
        .flex_wrap()
        .gap_x_2()
        .gap_y_1()
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(icon("puzzle", 16., rgb(MUTED_FG)))
        .child(name.to_owned())
        .when(!version.is_empty(), |b| {
            b.child(
                div()
                    .tw_text_xs()
                    .font_weight(FontWeight::NORMAL)
                    .tabular_nums()
                    .text_color(rgb(MUTED_FG))
                    .child(version.to_owned()),
            )
        })
}

#[allow(clippy::too_many_arguments)]
fn installed_card(
    info: &PluginInfo,
    update: Option<&CatalogPlugin>,
    missing: bool,
    genre: Option<&str>,
    machines: &[MachineInfo],
    plugins: &Plugins,
    online: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> Div {
    let pending = plugins.pending.get(&info.id).map(|p| p.op);
    let busy = pending.is_some();
    let enabled = online && !busy;
    // 「すべて更新」 is going: its own turn for each, so none by hand.
    let update_enabled = enabled && !plugins.updating_all();
    let all_failure = plugins.all.as_ref().and_then(|all| all.failures.get(&info.id));
    let all_done = plugins.all.as_ref().and_then(|all| all.done.get(&info.id));
    let id = info.id.clone();
    let name = info.name().to_owned();
    let can_update = update.filter(|u| plugin::api_supported(&u.api));
    let has_settings = has_settings(info);
    let theme = info.manifest.theme.is_some();
    let button_id = |what: &str| SharedString::from(format!("plugin-{what}-{}", info.id));
    card()
        .child(
            row()
                .items_start()
                .flex_wrap()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .child(
                            title_line(&name, &info.manifest.version)
                                .when_some(update, |b, u| {
                                    b.child(
                                        div()
                                            .tw_text_xs()
                                            .font_weight(FontWeight::NORMAL)
                                            .text_color(rgb(if can_update.is_some() { SKY } else { MUTED_FG }))
                                            .child(if can_update.is_some() {
                                                format!("（{} に更新できる）", u.version)
                                            } else {
                                                format!("（{} は API {} が要る）", u.version, u.api)
                                            }),
                                    )
                                })
                                // A theme that names no genre the catalog lists still says it is one.
                                .when_some(genre, |b, g| b.child(chip(g.to_owned(), MUTED_FG)))
                                .when(genre.is_none() && theme, |b| b.child(chip("テーマ", MUTED_FG)))
                                .when(info.dev, |b| b.child(chip("開発中", SKY)))
                                .when(missing, |b| b.child(chip("GashoPlugins の一覧にない", AMBER))),
                        )
                        .when_some(info.manifest.description.as_ref(), |b, d| {
                            b.child(note(d.clone()).mt_1())
                        })
                        .child(
                            note(info.id.clone())
                                .mt_1()
                                .truncate()
                                .font_family(MONO)
                                .text_size(px(11.)),
                        ),
                )
                .child(
                    row()
                        .flex_wrap()
                        .justify_end()
                        .gap_2()
                        .when_some(pending, |b, op| b.child(note(op.working())))
                        .when_some(can_update, |b, _| {
                            b.child(
                                small_button(
                                    button_id("update"),
                                    "更新",
                                    (pending != Some(Op::Update)).then_some("circle-arrow-up"),
                                    false,
                                    update_enabled,
                                )
                                .when(pending == Some(Op::Update), |b| {
                                    b.flex_row_reverse().child(
                                        anim::spinner(
                                            button_id("update-spin"),
                                            "loader-circle",
                                            14.,
                                            anim::dimmed(FOREGROUND),
                                        )
                                        .over(layer),
                                    )
                                })
                                .when(update_enabled, |b| {
                                    let id = id.clone();
                                    b.on_click(cx.listener(move |this, _, _, cx| this.update_plugin(&id, cx)))
                                }),
                            )
                        })
                        .when(has_settings && info.enabled, |b| {
                            b.child(
                                small_button(button_id("settings"), "設定", Some("settings"), false, true).on_click({
                                    let id = id.clone();
                                    cx.listener(move |this, _, _, cx| this.open_plugin_settings(&id, cx))
                                }),
                            )
                        })
                        .child(choice_pair(
                            SharedString::from(format!("plugin-enabled-{}", info.id)),
                            [("無効", false), ("有効", true)],
                            info.enabled,
                            enabled,
                            {
                                let id = id.clone();
                                move |this, value, cx| this.set_plugin_enabled(&id, value, cx)
                            },
                            cx,
                        ))
                        .child(
                            small_button(button_id("remove"), "外す", Some("trash-2"), true, enabled).when(
                                enabled,
                                |b| {
                                    let (id, name, dev) = (id.clone(), name.clone(), info.dev);
                                    b.on_click(cx.listener(move |this, _, window, cx| {
                                        this.confirm_plugin_action(
                                            Confirm::Remove {
                                                id: id.clone(),
                                                name: name.clone(),
                                                dev,
                                            },
                                            window,
                                            cx,
                                        )
                                    }))
                                },
                            ),
                        ),
                ),
        )
        .when_some(info.error.as_ref(), |b, e| {
            b.child(note(e.clone()).text_color(rgb(DESTRUCTIVE)))
        })
        .when_some(plugins.errors.get(&info.id), |b, e| {
            b.child(note(e.clone()).text_color(rgb(DESTRUCTIVE)))
        })
        .when_some(all_failure, |b, e| {
            b.child(note(e.clone()).text_color(rgb(DESTRUCTIVE)))
        })
        .when_some(all_done, |b, version| {
            b.child(note(format!("{version} に更新しました。")).text_color(rgb(EMERALD)))
        })
        .when_some(plugin::permissions_text(&info.manifest.permissions), |b, p| {
            b.child(note(p))
        })
        // Disabled, it runs nowhere: every working server would only say so.
        .when(info.manifest.daemon.is_some() && info.enabled, |b| {
            b.child(daemon_states(info, machines))
        })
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
        .child(
            row()
                .flex_wrap()
                .gap_x_4()
                .gap_y_1()
                .tw_text_xs()
                .child(div().text_color(rgb(MUTED_FG)).child("working server"))
                .children(machines.iter().map(|m| {
                    let state = info.daemon.get(&m.id).map(|d| d.state);
                    let (label, color) = match state {
                        Some(state) => (
                            state.label(),
                            match state {
                                PluginDaemonState::Running => EMERALD,
                                PluginDaemonState::Failed => DESTRUCTIVE,
                                PluginDaemonState::Old => AMBER,
                                _ => SUBTLE_FG,
                            },
                        ),
                        None => ("", SUBTLE_FG),
                    };
                    row()
                        .gap_1p5()
                        .child(super::theme::dot(color))
                        .child(m.name.clone())
                        .child(div().text_color(rgb(color)).child(label))
                })),
        )
        .children(machines.iter().filter_map(|m| {
            let error = info.daemon.get(&m.id)?.error.as_ref()?;
            Some(note(format!("{}：{error}", m.name)).text_color(rgb(DESTRUCTIVE)))
        }))
}

/// The settings gasho-hub keeps for the plugin (those of a browser are that browser's).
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
/// of its manifest, each saying where it is kept.
pub(super) fn settings_body(info: &PluginInfo, live: &Live, plugins: &Plugins, cx: &Context<Root>) -> Div {
    let enabled = matches!(live.link, super::Link::Online);
    div()
        .flex()
        .flex_col()
        .gap_4()
        .children(own_settings(info, &live.machines.list, enabled, cx))
        .children(
            info.server_settings()
                .map(|(key, setting)| setting_row(info, key, setting, plugins, enabled, cx)),
        )
}

fn setting_row(
    info: &PluginInfo,
    key: &str,
    setting: &PluginSetting,
    plugins: &Plugins,
    enabled: bool,
    cx: &Context<Root>,
) -> Div {
    let value = plugin::setting_value(info, key, setting);
    let id = SharedString::from(format!("plugin-setting-{}-{key}", info.id));
    let (plugin_id, key_owned) = (info.id.clone(), key.to_owned());
    let control = match &setting.kind {
        SettingKind::Boolean { .. } => choice_pair(
            id,
            [("オフ", false), ("オン", true)],
            value.as_ref().and_then(Value::as_bool).unwrap_or(false),
            enabled,
            move |this, on, cx| this.set_plugin_setting(&plugin_id, &key_owned, Value::Bool(on), cx),
            cx,
        )
        .into_any_element(),
        SettingKind::Select { options, .. } => {
            let current = value.as_ref().and_then(Value::as_str).map(str::to_owned);
            row()
                .flex_wrap()
                .gap_2()
                .children(options.iter().enumerate().map(|(i, option)| {
                    let picked = current.as_deref() == Some(option.value.as_str());
                    let label = if option.label.is_empty() {
                        &option.value
                    } else {
                        &option.label
                    };
                    let button = if picked {
                        button(SharedString::from(format!("{id}-{i}")), label.clone(), enabled)
                    } else {
                        quiet_button(SharedString::from(format!("{id}-{i}")), label.clone(), enabled)
                    };
                    let (plugin_id, key, value) = (plugin_id.clone(), key_owned.clone(), option.value.clone());
                    button.h_7().tw_text_xs().when(enabled && !picked, |b| {
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            this.set_plugin_setting(&plugin_id, &key, Value::String(value.clone()), cx)
                        }))
                    })
                }))
                .into_any_element()
        }
        SettingKind::String { .. } | SettingKind::Number { .. } => {
            let field = plugins.fields.get(&(info.id.clone(), key.to_owned()));
            let hint = match &setting.kind {
                SettingKind::Number { min, max, .. } => match (min, max) {
                    (Some(min), Some(max)) => Some(format!("{min} から {max} まで")),
                    (Some(min), None) => Some(format!("{min} 以上")),
                    (None, Some(max)) => Some(format!("{max} 以下")),
                    (None, None) => None,
                },
                _ => None,
            };
            row()
                .flex_wrap()
                .gap_2()
                .when_some(field, |b, field| {
                    b.child(
                        row()
                            .w(px(240.))
                            .h_8()
                            .px_2()
                            .rounded(px(RADIUS_MD))
                            .border_1()
                            .border_color(border())
                            .child(div().flex_1().min_w_0().child(field.input.clone())),
                    )
                })
                .child(
                    small_button(SharedString::from(format!("{id}-save")), "保存", None, false, enabled).when(
                        enabled,
                        |b| {
                            b.on_click(
                                cx.listener(move |this, _, _, cx| this.save_plugin_text(&plugin_id, &key_owned, cx)),
                            )
                        },
                    ),
                )
                .when_some(hint, |b, hint| b.child(note(hint)))
                .into_any_element()
        }
        SettingKind::Unknown => div().into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().tw_text_sm().child(if setting.label.is_empty() {
            key.to_owned()
        } else {
            setting.label.clone()
        }))
        .when_some(setting.description.as_ref(), |b, d| b.child(note(d.clone())))
        // gasho-web's 「すべてのブラウザーで共通の設定」: those kept by gasho-hub are the only ones changed here.
        .child(
            div()
                .text_size(px(11.))
                .text_color(rgb(MUTED_FG))
                .child("すべての端末で共通の設定"),
        )
        .child(control)
}

/// A plugin of the catalog that is not installed: added after a question about what it may do.
fn catalog_card(
    plugin: &CatalogPlugin,
    genre: Option<&str>,
    plugins: &Plugins,
    online: bool,
    cx: &Context<Root>,
) -> Div {
    let problem = (!plugin::api_supported(&plugin.api)).then(|| {
        format!(
            "この Gasho では使えません（プラグインの API {} が要ります）。",
            plugin.api
        )
    });
    let pending = plugins.pending.get(&plugin.id).map(|p| p.op);
    let enabled = online && problem.is_none() && pending.is_none();
    let target = plugin.clone();
    card()
        .child(
            row()
                .items_start()
                .flex_wrap()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .child(
                            title_line(&plugin.name, &plugin.version)
                                .when_some(genre, |b, g| b.child(chip(g.to_owned(), MUTED_FG))),
                        )
                        .when_some(plugin.description.as_ref(), |b, d| b.child(note(d.clone()).mt_1()))
                        .when_some(plugin::permissions_text(&plugin.permissions), |b, p| {
                            b.child(note(p).mt_1())
                        })
                        .when_some(problem, |b, p| b.child(note(p).mt_1().text_color(rgb(AMBER)))),
                )
                .child(
                    row()
                        .gap_2()
                        .when_some(pending, |b, op| b.child(note(op.working())))
                        .child(
                            small_button(
                                SharedString::from(format!("plugin-add-{}", plugin.id)),
                                "追加",
                                Some("plus"),
                                false,
                                enabled,
                            )
                            .when(enabled, |b| {
                                b.on_click(cx.listener(move |this, _, window, cx| {
                                    this.confirm_plugin_action(Confirm::Install(Box::new(target.clone())), window, cx)
                                }))
                            }),
                        ),
                ),
        )
        .when_some(plugins.errors.get(&plugin.id), |b, e| {
            b.child(note(e.clone()).text_color(rgb(DESTRUCTIVE)))
        })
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
                root.save_plugin_text("github", "limit", cx);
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
    fn update_all_says_which_plugins_it_updated() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let targets = updatable(root);
                updating_first(root, targets, "r1", cx);
                root.plugins_result("r1", &result(json!({"ok": true})), cx);
                let all = root.plugins.all.as_ref().unwrap();
                assert_eq!(all.done["a"], "1.1.0");
                assert!(!all.failures.contains_key("a"));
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
