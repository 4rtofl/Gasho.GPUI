//! Settings shared with gasho-hub and the conversation text size for this device.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::bulk_update;
use gasho_gpui::config::{self, CHAT_TEXT_DEFAULT, CHAT_TEXT_MAX, CHAT_TEXT_MIN};
use gasho_gpui::model;
use gasho_gpui::motion::Spring;
use gasho_gpui::notify;
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::release_channel::{self, AHEAD_TEXT, BETA, STABLE};
use gasho_gpui::state::{
    ANTIGRAVITY, AgentDefault, AgentDefaultField, AgentModel, CLAUDE, CODEX, ClientToHub, CommandResult,
    MAX_HEADING_TITLE, MachineInfo, OTHER_AGENTS, SETTINGS_SIDEBAR, TranscriptEntry, WorktreeHeading, agent_name,
};
use gasho_gpui::transcript_group;
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, FontWeight, ScrollHandle, SharedString, Window, div,
    prelude::*, px, rgb, rgba,
};

use super::accordion::{unfold_body, unfold_title};
use super::anim::{HoverColors, HoverColorsExt, PressExt, TransitionExt};
use super::badge::{Tone, badge};
use super::clock::Clock;
use super::composer::EFFORTS;
use super::detail::{Files, chat_scale, render_item};
use super::fonts::mono_text;
use super::gauge::{GaugeStep, Pick, gauge_radio, semi_gauge};
use super::icons::icon;
use super::input::TextInput;
use super::range::{OnChange, range};
use super::scrollbar::ScrollbarsExt;
use super::select::{OnPick, SelectOption, labelled, select};
use super::tab_stops::{BUTTON_KEYS, LINK_KEYS, Stops, act, pressable};
use super::tabs::animated_tabs;
use super::theme::*;
use super::tooltip;
use super::{Detail, HEADING_NEW, HEADING_TITLE, Link, Live, Root, Screen, failed, headings};

mod nav;

use nav::Category;

const CLAUDE_DEFAULT: &str = "Claude Code の既定";
/// What the section of a plugin's settings is known by among the sections left open, after it the plugin's id.
const PLUGIN_KEY: &str = "plugin:";
/// neutral-600: the round mark of a model card not picked.
const NEUTRAL_600: u32 = 0x525252;
const SETTINGS_TIMEOUT: Duration = Duration::from_secs(20);

fn trim_heading_title(title: &str) -> &str {
    // Match JavaScript's trim(), which gasho-web and gasho-hub use for heading names.
    title.trim_matches(|c: char| c == '\u{feff}' || (c != '\u{85}' && c.is_whitespace()))
}

#[derive(Clone, Copy, Debug)]
enum Section {
    Text,
    Agent,
    Model,
    Effort,
    Versions,
    Notify,
    Codex,
    Headings,
    Home,
    Antigravity,
    Channel,
}

impl Section {
    const ALL: [Self; 11] = [
        Self::Text,
        Self::Agent,
        Self::Model,
        Self::Effort,
        Self::Versions,
        Self::Notify,
        Self::Codex,
        Self::Headings,
        Self::Home,
        Self::Antigravity,
        Self::Channel,
    ];

    /// What it is known by among the sections left open: gasho-web's key (`useSettingsSectionOpen`).
    fn key(self) -> &'static str {
        match self {
            Self::Text => "chat-text",
            Self::Agent => "default-agent",
            Self::Model => "default-model",
            Self::Effort => "default-effort",
            Self::Codex => "codex-defaults",
            Self::Antigravity => "antigravity-defaults",
            Self::Headings => "worktree-headings",
            Self::Home => "home-notifications",
            Self::Notify => "push",
            Self::Channel => "release-channel",
            Self::Versions => "versions",
        }
    }

    /// Its icon (none for the default agent's, as gasho-web's), title and description.
    fn heading(self) -> (Option<&'static str>, &'static str, &'static str) {
        let (glyph, title, description) = match self {
            Self::Text => (
                "type",
                "会話の文字の大きさ",
                "セッション画面の会話の文字です。入力欄の文字は変わりません。",
            ),
            // Said by `agent_description`, by the agents to pick from.
            Self::Agent => return (None, "既定のエージェント", ""),
            Self::Model => (
                "cpu",
                "Claude Code の既定のモデル",
                concat!(
                    "新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）のモデルです。",
                    "どの端末でも同じです。起動したあとは、入力欄でそのセッションだけ切り替えられます。",
                    "開き直し・フォークには使いません。"
                ),
            ),
            Self::Effort => (
                "gauge",
                "Claude Code の既定の Effort",
                concat!(
                    "新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）の Effort です。",
                    "どの端末でも同じです。モデルにその Effort が無いときは、そのモデルにある近い Effort で起動します。",
                    "開き直し・フォークには使いません。"
                ),
            ),
            Self::Codex => (
                "cpu",
                "Codex の既定のモデルと Effort",
                concat!(
                    "新しく起動する Codex のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと Effort です。",
                    "どの端末でも同じです。working server の Codex に無いモデルや Effort は使わずに起動し、",
                    "そのことを画面に出します。開き直し・フォークには使いません。"
                ),
            ),
            Self::Antigravity => (
                "cpu",
                "Antigravity の既定のモデルと Effort",
                concat!(
                    "新しく起動する Antigravity のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと ",
                    "Effort です。どの端末でも同じです。working server の Antigravity に無いモデルは使わずに起動し、",
                    "そのモデルに無い Effort は近いものに寄せて、そのことを画面に出します。開き直し・フォークには使いません。"
                ),
            ),
            // gasho-web's 「Gasho を開いていないときも」: this app notifies while it runs, as the OS's notifications.
            Self::Notify => (
                "bell",
                "この端末に通知する",
                concat!(
                    "Gasho が動いているあいだ、セッションの名前と通知の種類だけを OS の通知で出します。会話の中身は出しません。",
                    "Gasho を前面に出しているあいだは、この端末には通知しません。"
                ),
            ),
            Self::Home => (
                "home",
                "ホームに出す通知",
                concat!(
                    "ホームの通知の一覧と「ホーム」の横の数に出す種類です。どの端末でも同じです。",
                    "オフにした種類の通知も残り、この端末に届く通知は「この端末に通知する」で決めます。"
                ),
            ),
            Self::Headings => (
                "tag",
                "worktree の見出し",
                "サイドバーの worktree の分け方「手で決めた状態」の見出しです。どの端末でも同じです。",
            ),
            Self::Channel => (
                "flask-conical",
                "Beta を有効にする",
                concat!(
                    "On のあいだは、公開された新しいバージョンと Beta 機能を受け取ります（Beta）。",
                    "Off にすると、Beta で試し終えたバージョンだけを受け取ります（Stable）。どの端末でも同じです。"
                ),
            ),
            Self::Versions => (
                "info",
                "バージョン",
                "いま動いている Gasho のバージョンです。不具合を伝えるときは、まとめてコピーして貼ってください。",
            ),
        };
        (Some(glyph), title, description)
    }

    /// Where it is kept, said beside its title in a category whose sections are kept in different places (gasho-web's
    /// `scope` of `SettingsSection`): none for the versions, which are not kept.
    fn scope(self) -> Option<&'static str> {
        match self {
            Self::Notify => Some(nav::THIS_DEVICE),
            Self::Home | Self::Channel => Some(nav::EVERY_DEVICE),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Change {
    pending: Option<PendingChange>,
    error: Option<SharedString>,
}

struct PendingChange {
    request_id: String,
    reset_codex_effort: bool,
    _timeout: gpui::Task<()>,
}

/// The kinds of notification the home shows, as last sent (gasho-web's `sent` of `HomeNotificationsSection`): shown,
/// and changed further, while gasho-hub's list is still the one they were made from, so that a second switch turned
/// before the first's list comes keeps the first change. Each change is sent at once, its answer not waited for.
#[derive(Default)]
struct HomeKinds {
    /// gasho-hub's list they were made from, and the kinds sent.
    sent: Option<(Vec<String>, Vec<String>)>,
    /// The changes not answered yet, by request id.
    pending: Vec<(String, gpui::Task<()>)>,
    error: Option<SharedString>,
}

impl HomeKinds {
    /// The kinds shown, of gasho-hub's `told`.
    fn shown<'a>(&'a self, told: &'a [String]) -> &'a [String] {
        match &self.sent {
            Some((from, kinds)) if from == told => kinds,
            _ => told,
        }
    }

    /// Takes the answer to `id`, if it is one of these changes; a failure shows gasho-hub's list again and says why.
    fn answered(&mut self, id: &str, error: Option<SharedString>) -> bool {
        let Some(at) = self.pending.iter().position(|(pending, _)| pending == id) else {
            return false;
        };
        drop(self.pending.remove(at));
        if error.is_some() {
            self.sent = None;
            self.error = error;
        }
        true
    }
}

/// The changes of the headings sent and not answered yet (gasho-web's `save`, which waits for none of them before the
/// next), and what was said of the last refused.
#[derive(Default)]
struct HeadingChanges {
    pending: Vec<(String, gpui::Task<()>)>,
    error: Option<SharedString>,
    /// A heading renamed and not yet so on gasho-hub: its id, its name then, and the new one, shown in its place
    /// meanwhile, as gasho-web's field keeps what was typed.
    renamed: Option<(String, String, String)>,
}

impl HeadingChanges {
    /// Takes the answer to `id`, if it is one of these changes.
    fn answered(&mut self, id: &str, error: Option<&str>) -> bool {
        let Some(at) = self.pending.iter().position(|(pending, _)| pending == id) else {
            return false;
        };
        drop(self.pending.remove(at));
        if let Some(error) = error {
            self.renamed = None;
            self.error = Some(format!("保存できませんでした：{error}").into());
        }
        true
    }

    /// The name `heading` shows: the one it was renamed to, until gasho-hub's list has it.
    fn title<'a>(&'a self, heading: &'a WorktreeHeading) -> &'a str {
        match &self.renamed {
            Some((id, from, to)) if *id == heading.id && *from == heading.title => to,
            _ => &heading.title,
        }
    }
}

#[derive(Default)]
pub(super) struct Settings {
    open: [bool; 11],
    /// The sections opened once: what they hold is drawn from then on, folded too, as gasho-web keeps it.
    drawn: [bool; 11],
    text_error: Option<SharedString>,
    notify_error: Option<SharedString>,
    agent: Change,
    model: Change,
    effort: Change,
    codex: Change,
    antigravity: Change,
    headings: HeadingChanges,
    channel: Change,
    home_kinds: HomeKinds,
    /// The id of the heading whose name is being changed in [`HEADING_TITLE`].
    pub(super) renaming: Option<String>,
    copied: Option<gpui::Task<()>>,
    /// Where the settings screen of the Beta feature settings-sidebar is.
    pub(super) nav: nav::Nav,
    /// The focus of each control the keys come to.
    pub(super) stops: Stops,
    /// The conversation the size of its text is seen by, made as it is first drawn.
    sample: OnceCell<Box<Detail>>,
    /// The plugins whose sections are open, and those drawn once, by id (gasho-web's `plugin:<id>` sections).
    plugin_open: HashSet<String>,
    plugin_drawn: HashSet<String>,
    /// The plugin whose section is to be scrolled to as the screen is next drawn (its 「設定」 on the plugins screen).
    to_plugin: RefCell<Option<String>>,
    /// Where that section is among what the page holds, as it was drawn.
    plugin_item: Cell<Option<usize>>,
    /// Where the page is scrolled to.
    scroll: ScrollHandle,
}

impl Settings {
    /// With the sections of `keys` open, as they were left, and the rest folded.
    pub(super) fn opened(keys: &[String]) -> Self {
        let open = Section::ALL.map(|section| keys.iter().any(|key| key == section.key()));
        let plugin_open: HashSet<String> = keys
            .iter()
            .filter_map(|key| key.strip_prefix(PLUGIN_KEY))
            .map(str::to_owned)
            .collect();
        Self {
            open,
            drawn: open,
            plugin_drawn: plugin_open.clone(),
            plugin_open,
            ..Self::default()
        }
    }

    /// The sections open, by gasho-web's keys, as they are kept for the next run.
    fn open_keys(&self) -> Vec<String> {
        let mut plugins: Vec<&String> = self.plugin_open.iter().collect();
        plugins.sort();
        Section::ALL
            .into_iter()
            .filter(|section| self.open[*section as usize])
            .map(|section| section.key().to_owned())
            .chain(plugins.into_iter().map(|id| format!("{PLUGIN_KEY}{id}")))
            .collect()
    }

    /// Whether the section of `plugin` is open, and to be scrolled to.
    #[cfg(all(test, target_os = "linux", feature = "just-chat"))]
    pub(super) fn plugin_shown(&self, plugin: &str) -> bool {
        self.plugin_open.contains(plugin) && self.to_plugin.borrow().as_deref() == Some(plugin)
    }

    /// Opens the section of `plugin` and scrolls to it as the screen is next drawn, in the category 「プラグイン」 with
    /// the Beta feature settings-sidebar (gasho-web's `#/settings/p/<plugin>`).
    pub(super) fn show_plugin(&mut self, plugin: &str) {
        self.plugin_open.insert(plugin.to_owned());
        self.plugin_drawn.insert(plugin.to_owned());
        *self.to_plugin.borrow_mut() = Some(plugin.to_owned());
        self.nav.show(Category::Plugins);
    }

    /// The conversation the size of its text is seen by.
    fn sample(&self) -> &Detail {
        self.sample.get_or_init(|| {
            let entries = sample_entries();
            let total = entries.len() as u64;
            let mut detail = Detail::new("", "sample", false);
            detail
                .transcript
                .apply_page("", "sample", entries, 0, total, None, false);
            Box::new(detail)
        })
    }

    /// The sample's conversation, for its folds to open and close, once it is drawn.
    pub(super) fn sample_mut(&mut self) -> Option<&mut Detail> {
        self.sample.get_mut().map(|detail| &mut **detail)
    }

    /// Whether one of the controls of the screen has the focus.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.stops.focused(window)
    }

    /// Afresh for another connection, with the sections open as they are.
    pub(super) fn reset(&mut self) {
        let plugin_open = std::mem::take(&mut self.plugin_open);
        *self = Self {
            open: self.open,
            drawn: self.open,
            plugin_drawn: plugin_open.clone(),
            plugin_open,
            ..Self::default()
        };
    }

    fn result(&mut self, id: &str, result: &CommandResult) -> bool {
        let refused = (!result.ok).then(|| result.error.as_deref().unwrap_or("Gasho サーバーが断りました。"));
        if self.headings.answered(id, refused) {
            return false;
        }
        let error = (!result.ok).then(|| failed("設定を変更できませんでした", result));
        if self.home_kinds.answered(id, error.clone()) {
            return false;
        }
        self.finish(id, error)
            .is_some_and(|pending| result.ok && pending.reset_codex_effort)
    }

    fn timeout(&mut self, id: &str) -> bool {
        let error = Some(SharedString::from("設定の変更がタイムアウトしました。"));
        self.headings.answered(id, Some("答えが来ませんでした。"))
            || self.home_kinds.answered(id, error.clone())
            || self.finish(id, error).is_some()
    }

    fn finish(&mut self, id: &str, error: Option<SharedString>) -> Option<PendingChange> {
        for change in [
            &mut self.agent,
            &mut self.model,
            &mut self.effort,
            &mut self.codex,
            &mut self.antigravity,
            &mut self.channel,
        ] {
            if let Some(pending) = change.pending.take_if(|pending| pending.request_id == id) {
                change.error = error;
                return Some(pending);
            }
        }
        None
    }

    pub(super) fn connection_lost(&mut self) {
        for change in [
            &mut self.agent,
            &mut self.model,
            &mut self.effort,
            &mut self.codex,
            &mut self.antigravity,
            &mut self.channel,
        ] {
            if change.pending.take().is_some() {
                change.error = Some("設定の変更中に接続が切れました。".into());
            }
        }
        let headings = &mut self.headings;
        if !headings.pending.is_empty() {
            headings.pending.clear();
            headings.renamed = None;
            headings.error = Some("保存できませんでした：Gasho サーバーとの接続が切れました。".into());
        }
        let home = &mut self.home_kinds;
        if !home.pending.is_empty() {
            home.pending.clear();
            home.sent = None;
            home.error = Some("設定の変更中に接続が切れました。".into());
        }
    }
}

impl Root {
    /// Writes what `update` changes into the saved file: the device's token and the other settings stay as they were.
    pub(super) fn save_config(&self, update: impl FnOnce(&mut config::Config)) -> Result<(), String> {
        let path = self.path.as_ref().map_err(Clone::clone)?;
        let mut saved = config::load(path)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "設定ファイルが見つかりません。".to_owned())?;
        update(&mut saved);
        config::save(path, &saved).map_err(|e| e.to_string())
    }

    fn set_text_size(&mut self, size: u16, cx: &mut Context<Self>) {
        if self.task.is_some() || self.chat_text_size == size {
            return;
        }
        self.chat_text_size = size;
        self.settings.text_error = self
            .save_config(|saved| saved.chat_text_size = (size != CHAT_TEXT_DEFAULT).then_some(size))
            .err()
            .map(|e| format!("文字の大きさを保存できませんでした。{e}").into());
        cx.notify();
    }

    /// Opens or folds `section`, and keeps which are open for the next run.
    fn toggle_section(&mut self, section: Section, cx: &mut Context<Self>) {
        let index = section as usize;
        let open = !self.settings.open[index];
        self.settings.open[index] = open;
        self.settings.drawn[index] |= open;
        self.keep_open_sections(cx);
    }

    /// Opens or folds the section of `plugin`'s settings, and keeps which are open for the next run.
    fn toggle_plugin_section(&mut self, plugin: &str, cx: &mut Context<Self>) {
        let settings = &mut self.settings;
        if !settings.plugin_open.remove(plugin) {
            settings.plugin_open.insert(plugin.to_owned());
            settings.plugin_drawn.insert(plugin.to_owned());
        }
        self.keep_open_sections(cx);
    }

    fn keep_open_sections(&mut self, cx: &mut Context<Self>) {
        let keys = self.settings.open_keys();
        // Where it cannot be written, it is kept for this run only, as gasho-web's is where storage is blocked.
        let _ = self.save_config(|saved| saved.settings_open = keys);
        cx.notify();
    }

    /// Turns this device's notifications on or off with the switch beside their title (gasho-web's `toggle`): on, with
    /// the default kinds each time, and the section opened to show them where it was folded.
    fn switch_notify(&mut self, on: bool, cx: &mut Context<Self>) {
        self.set_notify(
            |notify| {
                notify.enabled = on;
                if on {
                    notify.kinds = notify::DEFAULT_KINDS.map(str::to_owned).to_vec();
                }
            },
            cx,
        );
        if on && self.settings.notify_error.is_none() && !self.settings.open[Section::Notify as usize] {
            self.toggle_section(Section::Notify, cx);
        }
    }

    fn set_notify(&mut self, change: impl FnOnce(&mut config::Notify), cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        change(&mut self.notify);
        let notify = self.notify.clone();
        self.settings.notify_error = self
            .save_config(|saved| saved.notify = Some(notify))
            .err()
            .map(|e| format!("通知の設定を保存できませんでした。{e}").into());
        cx.notify();
    }

    fn set_default(&mut self, section: Section, value: Option<&str>, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let (change, message) = match section {
            Section::Agent => {
                let Some(agent) = value else {
                    return;
                };
                (
                    &mut self.settings.agent,
                    ClientToHub::DefaultAgentSet {
                        request_id: request_id.clone(),
                        agent: agent.to_owned(),
                    },
                )
            }
            Section::Model => (
                &mut self.settings.model,
                ClientToHub::DefaultModelSet {
                    request_id: request_id.clone(),
                    model: value.map(str::to_owned),
                },
            ),
            Section::Effort => (
                &mut self.settings.effort,
                ClientToHub::DefaultEffortSet {
                    request_id: request_id.clone(),
                    effort: value.map(str::to_owned),
                },
            ),
            _ => return,
        };
        send_change(live, change, request_id, &message, false, cx);
    }

    pub(super) fn settings_result(&mut self, id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if self.settings.result(id, result) {
            self.set_agent_default(CODEX, AgentDefaultField::Effort, None, cx);
        }
    }

    fn set_agent_default(
        &mut self,
        agent: &'static str,
        field: AgentDefaultField,
        value: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(defaults) = live.machines.server.as_ref().and_then(|s| s.agent_defaults.as_ref()) else {
            return;
        };
        let saved_effort = defaults.get(agent).and_then(|saved| saved.effort.as_deref());
        // Antigravity's daemon adjusts an unsupported effort on launch, so the saved value stays.
        let reset_codex_effort = match (agent, field, saved_effort) {
            (CODEX, AgentDefaultField::Model, Some(effort)) => {
                let models = agent_models(&live.machines.list, agent);
                !models.is_empty() && !agent_efforts(&models, value).contains(&effort)
            }
            _ => false,
        };
        let change = if agent == CODEX {
            &mut self.settings.codex
        } else {
            &mut self.settings.antigravity
        };
        let message = ClientToHub::AgentDefaultSet {
            request_id: request_id.clone(),
            agent: agent.to_owned(),
            field,
            value: value.map(str::to_owned),
        };
        send_change(live, change, request_id, &message, reset_codex_effort, cx);
    }

    /// Shows `kind` on the home, or no longer, for every client: shown so at once, and kept so unless gasho-hub refuses
    /// (gasho-web's `toggle` of `HomeNotificationsSection`).
    fn set_home_kind(&mut self, kind: &str, on: bool, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(told) = live
            .machines
            .server
            .as_ref()
            .and_then(|s| s.home_notification_kinds.as_deref())
        else {
            return;
        };
        let home = &mut self.settings.home_kinds;
        let kinds = toggled_kinds(home.shown(told), kind, on);
        let message = ClientToHub::HomeNotificationKindsSet {
            request_id: request_id.clone(),
            kinds: kinds.clone(),
        };
        home.error = None;
        match live.send(&message) {
            Ok(()) => {
                home.sent = Some((told.to_vec(), kinds));
                let id = request_id.clone();
                let timer = cx.background_executor().timer(SETTINGS_TIMEOUT);
                let timeout = cx.spawn(async move |this, cx| {
                    timer.await;
                    this.update(cx, |this, cx| {
                        if this.settings.timeout(&id) {
                            cx.notify();
                        }
                    })
                    .ok();
                });
                home.pending.push((request_id, timeout));
            }
            Err(e) => home.error = Some(format!("設定を変更できませんでした。{e}").into()),
        }
        cx.notify();
    }

    /// Sends a change of the headings, not waiting for the answer to another; whether it was sent.
    fn send_heading(&mut self, message: impl FnOnce(String) -> ClientToHub, cx: &mut Context<Self>) -> bool {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let message = message(request_id.clone());
        let headings = &mut self.settings.headings;
        headings.error = None;
        cx.notify();
        if let Err(e) = live.send(&message) {
            headings.error = Some(format!("保存できませんでした：{e}").into());
            return false;
        }
        let id = request_id.clone();
        let timer = cx.background_executor().timer(SETTINGS_TIMEOUT);
        let timeout = cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                if this.settings.timeout(&id) {
                    cx.notify();
                }
            })
            .ok();
        });
        headings.pending.push((request_id, timeout));
        true
    }

    fn heading_title_fits(&mut self, title: &str, cx: &mut Context<Self>) -> bool {
        if title.encode_utf16().count() > MAX_HEADING_TITLE {
            self.settings.headings.error = Some(format!("見出しの名前は {MAX_HEADING_TITLE} 文字までです。").into());
            cx.notify();
            return false;
        }
        true
    }

    pub(super) fn add_heading(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[HEADING_NEW], cx) {
            return;
        }
        let title = trim_heading_title(self.inputs[HEADING_NEW].read(cx).text()).to_owned();
        if title.is_empty() || !self.heading_title_fits(&title, cx) {
            return;
        }
        if self.send_heading(|request_id| ClientToHub::HeadingAdd { request_id, title }, cx) {
            self.set_value(HEADING_NEW, "", cx);
        }
    }

    /// Puts the field of a heading's name in its place, with its name in it, to be written over (gasho-web's name is
    /// a field from the first). What was typed in another's is kept first, as leaving that field keeps it.
    fn start_heading_rename(&mut self, id: &str, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings.renaming.as_deref() == Some(id) {
            return;
        }
        self.save_heading_title(cx);
        self.settings.renaming = Some(id.to_owned());
        self.set_value(HEADING_TITLE, title, cx);
        window.focus(&self.focus(HEADING_TITLE, cx), cx);
        cx.notify();
    }

    /// Esc in the field of a heading's name: back to the name it has (gasho-web's `setDraft(heading.title)`).
    pub(super) fn revert_heading_title(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.settings.renaming.clone() else {
            return;
        };
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(title) = headings(live)
            .and_then(|hs| hs.iter().find(|h| h.id == id))
            .map(|h| self.settings.headings.title(h).to_owned())
        else {
            return self.cancel_heading_rename(cx);
        };
        self.set_value(HEADING_TITLE, &title, cx);
        cx.notify();
    }

    /// Enter in the field of a heading's name keeps it, and the keys go back to the name, as gasho-web's `blur()`.
    pub(super) fn submit_heading_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.settings.renaming.clone() else {
            return;
        };
        self.save_heading_title(cx);
        if self.settings.renaming.is_none() {
            window.focus(&self.settings.stops.get(heading_name_stop(&id), cx), cx);
        }
    }

    pub(super) fn cancel_heading_rename(&mut self, cx: &mut Context<Self>) {
        self.settings.renaming = None;
        cx.notify();
    }

    /// Renames the heading being renamed as typed; an empty name, or the same one, changes nothing.
    pub(super) fn save_heading_title(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.settings.renaming.clone() else {
            return;
        };
        if self.composing(&[HEADING_TITLE], cx) {
            return;
        }
        let current = match &self.screen {
            Screen::Connected(live) => headings(live).and_then(|hs| {
                hs.iter()
                    .find(|h| h.id == id)
                    .map(|h| (h.title.clone(), self.settings.headings.title(h).to_owned()))
            }),
            _ => None,
        };
        let Some((told, current)) = current else {
            return self.cancel_heading_rename(cx);
        };
        let title = trim_heading_title(self.inputs[HEADING_TITLE].read(cx).text()).to_owned();
        // A heading has a name: an empty one is not kept.
        if title.is_empty() || title == current {
            return self.cancel_heading_rename(cx);
        }
        if !self.heading_title_fits(&title, cx) {
            return;
        }
        let renamed = (id.clone(), told, title.clone());
        if self.send_heading(|request_id| ClientToHub::HeadingRename { request_id, id, title }, cx) {
            self.settings.headings.renamed = Some(renamed);
        }
        self.cancel_heading_rename(cx);
    }

    fn move_heading(&mut self, id: &str, delta: i8, cx: &mut Context<Self>) {
        let id = id.to_owned();
        self.send_heading(|request_id| ClientToHub::HeadingMove { request_id, id, delta }, cx);
    }

    fn remove_heading(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.settings.renaming.as_deref() == Some(id) {
            self.settings.renaming = None;
        }
        let id = id.to_owned();
        self.send_heading(|request_id| ClientToHub::HeadingRemove { request_id, id }, cx);
    }

    /// What the switch of 「Beta を有効にする」 does, as gasho-web's does: Beta at once, Stable once asked in a dialog of
    /// the app (`ConfirmStable`).
    fn switch_release_channel(&mut self, to: &'static str, cx: &mut Context<Self>) {
        if to == BETA {
            return self.set_release_channel(BETA, cx);
        }
        self.open_dialog(super::dialogs::Dialog::StableConfirm(Default::default()), cx);
    }

    /// Puts gasho-hub on the release channel `to`, for every client, unless it is on it already or knows none.
    fn set_release_channel(&mut self, to: &'static str, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if release_channel::channel_of(live.machines.server.as_ref()).is_none_or(|now| now == to) {
            return;
        }
        let message = ClientToHub::ServerChannelSet {
            request_id: request_id.clone(),
            channel: to,
        };
        send_change(live, &mut self.settings.channel, request_id, &message, false, cx);
    }

    /// The 端末 screen, at its updates (gasho-web's `go({ name: "devices", section: "updates" })`).
    fn open_updates(&mut self, cx: &mut Context<Self>) {
        self.devices.show_updates();
        self.go(super::Route::Devices, cx);
    }

    fn copy_versions(&mut self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        let timer = cx.background_executor().timer(Duration::from_secs(2));
        self.settings.copied = Some(cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                this.settings.copied = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

fn send_change(
    live: &Live,
    change: &mut Change,
    request_id: String,
    message: &ClientToHub,
    reset_codex_effort: bool,
    cx: &mut Context<Root>,
) {
    if change.pending.is_some() {
        return;
    }
    change.error = None;
    match live.send(message) {
        Ok(()) => {
            let id = request_id.clone();
            let timer = cx.background_executor().timer(SETTINGS_TIMEOUT);
            let timeout = cx.spawn(async move |this, cx| {
                timer.await;
                this.update(cx, |this, cx| {
                    if this.settings.timeout(&id) {
                        cx.notify();
                    }
                })
                .ok();
            });
            change.pending = Some(PendingChange {
                request_id,
                reset_codex_effort,
                _timeout: timeout,
            });
        }
        Err(e) => change.error = Some(format!("設定を変更できませんでした。{e}").into()),
    }
    cx.notify();
}

/// What the settings screen is drawn from.
pub(super) struct Page<'a> {
    pub(super) live: &'a Live,
    pub(super) size: u16,
    pub(super) notify: &'a config::Notify,
    pub(super) settings: &'a Settings,
    pub(super) inputs: &'a [Entity<TextInput>],
    /// The window is narrower than [`super::sidebar::NARROW`].
    pub(super) narrow: bool,
    /// The width of the screen beside the sidebar.
    pub(super) width: f32,
    pub(super) plugins: &'a super::plugins::Plugins,
}

/// The settings: in categories with the Beta feature settings-sidebar ([`nav`]), otherwise all on one page, each
/// section folded.
pub(super) fn render(page: &Page, cx: &Context<Root>) -> AnyElement {
    if page.live.machines.beta_enabled(SETTINGS_SIDEBAR) {
        return nav::render(page, cx);
    }
    let title = div()
        .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("設定"))
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(20.))
                .text_color(rgb(MUTED_FG))
                // gasho-web's 「スマホと PC で別々に」: this app is on a computer, of which each has its own.
                .child("この端末で使う設定です。端末ごとに別々に決められます。"),
        );
    let shown = sections(page, None, cx);
    // `p-6 gap-6`.
    let items = std::iter::once(title).chain(shown).collect();
    scrolled_page("settings", page, (24., 24.), 24., items, 1)
}

/// A page of the settings, `pad` in from its sides and its top and bottom, and `gap` between what it holds, in a column 768px wide at most,
/// scrolled to the section of the plugin asked for: what it holds is the scrolled box's own, one after another, so that
/// a section is its item to scroll to. `before` of them come before the sections.
fn scrolled_page(
    id: impl Into<gpui::ElementId>,
    page: &Page,
    (pad_x, pad_y): (f32, f32),
    gap: f32,
    items: Vec<Div>,
    before: usize,
) -> AnyElement {
    let settings = page.settings;
    if settings.to_plugin.borrow_mut().take().is_some()
        && let Some(at) = settings.plugin_item.get()
    {
        settings.scroll.scroll_to_top_of_item(before + at);
    }
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .track_scroll(&settings.scroll)
        .py(px(pad_y))
        .flex()
        .flex_col()
        .gap(px(gap))
        .children(
            items
                .into_iter()
                .map(|item| div().w_full().max_w(px(768.)).mx_auto().px(px(pad_x)).child(item)),
        )
        .scrollbars()
        .handle(&settings.scroll)
        .into_any_element()
}

/// The sections of the settings, in the order of the page of them all: those of the category `only`, always open
/// (in the order gasho-web's category has them), or all of them, folded as they were left.
fn sections(page: &Page, only: Option<Category>, cx: &Context<Root>) -> Vec<Div> {
    let &Page {
        live,
        size,
        notify,
        settings,
        inputs,
        ..
    } = page;
    let flat = only.is_some();
    let wanted = |category| only.is_none_or(|only| only == category);
    let server = live.machines.server.as_ref();
    let machines = &live.machines.list;
    let has_pro = machines
        .iter()
        .any(|m| m.claude_subscription_type.as_deref() == Some("pro"));
    let offers_fable = offers_fable(machines);
    let (model, model_name) = selected_model(server.and_then(|s| s.default_model.as_deref()), offers_fable);
    let effort = server.and_then(|s| s.default_effort.as_deref());
    let (default_agent, agents) = default_agent(live);

    // The agents' categories have cards of their own (gasho-web's `ClaudeDefaults`, `AgentDefaults`).
    match only {
        Some(Category::Claude) => return claude_cards(page, cx),
        Some(Category::Codex) => return agent_cards(page, CODEX, cx),
        Some(Category::Antigravity) => return agent_cards(page, ANTIGRAVITY, cx),
        _ => {}
    }
    let mut shown = Vec::new();
    if wanted(Category::Display) {
        shown.push(accordion(
            settings,
            flat,
            Section::Text,
            div()
                .flex()
                .items_center()
                .gap_3()
                .tw_text_sm()
                .child(
                    div()
                        .tabular_nums()
                        .child(format!("{size}px"))
                        .when(size == CHAT_TEXT_DEFAULT, |b| {
                            b.child(div().text_color(rgb(MUTED_FG)).child("（標準）"))
                        })
                        .flex(),
                )
                .when(size != CHAT_TEXT_DEFAULT, |b| b.child(text_size_reset(settings, cx)))
                .into_any_element(),
            || text_size(size, settings, cx).children(error(settings.text_error.as_ref())),
            cx,
        ));
    }
    // On the page of them all, once with Claude Code's; in categories, at the top of each agent's it picks.
    if let Some(current) = default_agent
        && (wanted(Category::Claude) || matches!(only, Some(Category::Codex | Category::Antigravity)))
    {
        shown.push(accordion_described(
            settings,
            flat,
            Section::Agent,
            agent_description(&agents).into(),
            div().child(agent_name(current).to_owned()).into_any_element(),
            None,
            || agent_choices_view(&agents, current, settings, cx),
            cx,
        ));
    }
    if server.is_some() && wanted(Category::Claude) {
        shown.push(accordion(
            settings,
            flat,
            Section::Model,
            div().child(model_name).into_any_element(),
            || model_choices(model, offers_fable, has_pro, settings, cx),
            cx,
        ));
        shown.push(accordion(
            settings,
            flat,
            Section::Effort,
            div()
                .child(
                    EFFORTS
                        .iter()
                        .find(|(id, ..)| Some(*id) == effort)
                        .map_or(CLAUDE_DEFAULT, |(_, name, _)| *name),
                )
                .into_any_element(),
            || effort_gauge(effort, flat, settings, cx),
            cx,
        ));
    }
    if let Some(defaults) = server.and_then(|s| s.agent_defaults.as_ref()) {
        shown.extend(
            OTHER_AGENTS
                .into_iter()
                .filter(|agent| wanted(Category::of_agent(agent)) && offers(machines, agent))
                .map(|agent| agent_defaults(agent, machines, defaults.get(agent), settings, flat, cx)),
        );
    }
    // Not shown with an older gasho-hub, which keeps no headings.
    if wanted(Category::Sidebar)
        && let Some(headings) = headings(live)
    {
        shown.push(accordion(
            settings,
            flat,
            Section::Headings,
            div()
                .child(if headings.is_empty() {
                    "なし".to_owned()
                } else {
                    format!("{} 個", headings.len())
                })
                .into_any_element(),
            || heading_list(headings, inputs, settings, cx),
            cx,
        ));
    }
    if wanted(Category::Notify) {
        let desktop = accordion_described(
            settings,
            flat,
            Section::Notify,
            Section::Notify.heading().2.into(),
            notify_switch(notify, settings, cx),
            notes(error(settings.notify_error.as_ref())),
            || notify_choices(notify, settings, cx),
            cx,
        );
        // Not shown with an older gasho-hub, which shows them all.
        let online = matches!(live.link, Link::Online);
        let home = server.and_then(|s| s.home_notification_kinds.as_deref()).map(|told| {
            let kinds = settings.home_kinds.shown(told);
            accordion_described(
                settings,
                flat,
                Section::Home,
                Section::Home.heading().2.into(),
                div().child(home_kinds_summary(kinds)).into_any_element(),
                notes(error(settings.home_kinds.error.as_ref())),
                || home_kinds(kinds, online, settings, cx),
                cx,
            )
        });
        // The category puts this device's first (gasho-web's `views/settings-nav.tsx`), the page of them all the home's.
        if flat {
            shown.push(desktop);
            shown.extend(home);
        } else {
            shown.extend(home);
            shown.push(desktop);
        }
    }
    settings.plugin_item.set(None);
    if wanted(Category::Plugins) {
        for info in super::plugins::with_settings(live) {
            if settings.to_plugin.borrow().as_deref() == Some(info.id.as_str()) {
                settings.plugin_item.set(Some(shown.len()));
            }
            shown.push(plugin_section(info, page, cx));
        }
    }
    if wanted(Category::About) {
        let channel = release_channel_section(live, settings, flat, cx);
        let versions = versions(live, settings, flat, cx);
        if flat {
            shown.push(versions);
            shown.extend(channel);
        } else {
            shown.extend(channel);
            shown.push(versions);
        }
    }
    shown
}

/// The section of a plugin's settings (gasho-web's `PluginSettingsSection`): folded as it was left, in a category too,
/// with the plugin's name for its title.
fn plugin_section(info: &PluginInfo, page: &Page, cx: &Context<Root>) -> Div {
    let settings = page.settings;
    let open = settings.plugin_open.contains(&info.id);
    let drawn = open || settings.plugin_drawn.contains(&info.id);
    let key = SharedString::from(format!("plugin-settings-{}", info.id));
    let id = info.id.clone();
    let title = pressable(
        unfold_title(
            gpui::ElementId::Name(key.clone()),
            open,
            None,
            info.name().to_owned().into(),
            "プラグインの設定です。".into(),
            cx,
        ),
        &settings.stops.get(key.clone(), cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.toggle_plugin_section(&id, cx))),
    );
    let body = drawn.then(|| {
        div()
            .flex()
            .flex_col()
            .px_4()
            .pb_4()
            .child(super::plugins::settings_body(
                info,
                page.live,
                page.plugins,
                &settings.stops,
                cx,
            ))
            .into_any_element()
    });
    let fold = gpui::ElementId::Name(format!("plugin-fold-{}", info.id).into());
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .bg(rgba(0x12121266))
        .border_1()
        .border_color(border())
        .debug_selector(move || key.to_string())
        .child(div().p_4().child(title))
        .child(unfold_body(fold, open, body, cx))
}

/// A card always open under the heading of its category on the settings-sidebar screen (gasho-web's `SettingsCard`):
/// `title` over `description`, `action` beside them, `notes` under them, and `body` under it all. `key` names it, its
/// body and its action for the tests.
fn card(
    key: String,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    notes: Option<Div>,
    body: Option<Div>,
) -> Div {
    let (card, body_key, action_key) = (
        format!("settings-card-{key}"),
        format!("settings-body-{key}"),
        format!("settings-action-{key}"),
    );
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .bg(rgba(0x12121266))
        .border_1()
        .border_color(border())
        .debug_selector(move || card)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .justify_between()
                .gap_x_3()
                .gap_y_2()
                .p_4()
                .child(
                    div()
                        .flex_1()
                        .flex_basis(px(240.))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(title))
                        .children(
                            description.map(|d| div().mt(px(2.)).tw_text_xs().text_color(rgb(MUTED_FG)).child(d)),
                        ),
                )
                .children(action.map(|action| div().flex_none().debug_selector(move || action_key).child(action))),
        )
        .children(notes)
        .children(body.map(|body| {
            div()
                .flex()
                .flex_col()
                .px_4()
                .pb_4()
                .child(body.debug_selector(move || body_key))
        }))
}

/// 「既定のエージェントにする」, at the top of an agent's category, once there is an agent besides Claude Code to pick
/// (gasho-web's `DefaultAgentSwitch`). Claude Code is what is left when another is turned off: it is turned off by
/// turning another on.
fn default_agent_switch(page: &Page, agent: &'static str, cx: &Context<Root>) -> Option<Div> {
    let current = default_agent(page.live).0?;
    let settings = page.settings;
    let on = current == agent;
    let name = agent_name(agent);
    let description = if agent == CLAUDE {
        "「＋」で Claude Code を起動します。ほかのエージェントを既定にすると、オフになります。".to_owned()
    } else {
        format!(
            "「＋」で {name} を起動します。{name} を使えない working server では、Claude Code を起動します。オフにすると、Claude Code に戻ります。"
        )
    };
    let enabled = !(agent == CLAUDE && on) && settings.agent.pending.is_none();
    let to = if on { CLAUDE } else { agent };
    let switch = pressable(
        switch(SharedString::from(format!("default-agent-switch-{agent}")), on, enabled)
            .debug_selector(move || format!("default-agent-switch-{agent}"))
            .tooltip(tooltip::text("既定のエージェントにする")),
        &settings.stops.get(format!("default-agent-switch-{agent}"), cx),
        BUTTON_KEYS,
        enabled.then(|| act(cx, move |this, _, cx| this.set_default(Section::Agent, Some(to), cx))),
    );
    Some(card(
        format!("default-agent-{agent}"),
        "既定のエージェントにする".into(),
        Some(description.into()),
        Some(switch),
        notes(error(settings.agent.error.as_ref())),
        None,
    ))
}

/// A model to pick a default from, as a card (gasho-web's `ModelCard`).
struct ModelCard {
    name: String,
    description: Option<String>,
    disabled: bool,
}

/// How many columns the model cards are laid in on `page` (gasho-web's `grid-cols-[repeat(auto-fill,minmax(min(13rem,
/// 100%),1fr))] gap-2`): as many 208px ones as the card's body has room for, 8px apart.
fn card_columns(page: &Page) -> u16 {
    let padding = if !page.live.machines.beta_enabled(SETTINGS_SIDEBAR) {
        48.
    } else if page.narrow {
        32.
    } else {
        64.
    };
    // The page's column (`max-w-3xl`), and the card's border and padding.
    let body = page.width.min(768.) - padding - 34.;
    (((body + 8.) / 216.).floor() as u16).max(1)
}

/// What picking the card at an index does.
type PickCard = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// The models to pick a default from, as cards with a round mark of the one picked (gasho-web's `ModelCards`): one that
/// is picked or disabled does nothing pressed.
fn model_cards(
    id: &'static str,
    cards: Vec<ModelCard>,
    at: Option<usize>,
    pick: Option<PickCard>,
    page: &Page,
    cx: &Context<Root>,
) -> Div {
    let settings = page.settings;
    div()
        .debug_selector(move || format!("{id}-cards"))
        .grid()
        .grid_cols(card_columns(page))
        .gap_2()
        .children(cards.into_iter().enumerate().map(|(i, model)| {
            let on = at == Some(i);
            let card = div()
                .id((id, i))
                .debug_selector(move || format!("{id}-card-{i}"))
                .flex()
                .items_start()
                .gap(px(10.))
                .rounded(px(RADIUS_XL))
                .border_1()
                .p_3()
                .min_w_0()
                .when_else(
                    on,
                    |b| b.border_color(rgba(0xfafafab3)).bg(rgb(SURFACE_RAISED)),
                    |b| b.border_color(border()).bg(rgb(BACKGROUND)),
                )
                .when(model.disabled, |b| b.cursor_not_allowed())
                .when(!model.disabled && !on, |b| b.cursor_pointer())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(model.name))
                        .children(
                            model
                                .description
                                .map(|d| div().tw_text_xs().text_color(rgb(MUTED_FG)).child(d)),
                        ),
                )
                .child(div().mt(px(2.)).flex_none().size_4().rounded_full().when_else(
                    on,
                    |b| b.border(px(5.)).border_color(rgb(FOREGROUND)),
                    |b| b.border(px(1.5)).border_color(rgb(NEUTRAL_600)),
                ))
                .hover_colors(if on || model.disabled {
                    HoverColors::default()
                } else {
                    HoverColors::default().border(border(), border_hover())
                });
            if model.disabled {
                return card.opacity(0.5).into_any_element();
            }
            let pick = pick.clone().filter(|_| !on);
            pressable(
                card,
                &settings.stops.get(format!("{id}-card-{i}"), cx),
                BUTTON_KEYS,
                Some(move |window: &mut Window, cx: &mut App| {
                    if let Some(pick) = &pick {
                        pick(i, window, cx)
                    }
                }),
            )
        }))
}

/// Claude Code's category: whether it is the default agent, and the model and effort level its new sessions start
/// with (gasho-web's `ClaudeDefaults`).
fn claude_cards(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    let (live, settings) = (page.live, page.settings);
    let mut shown: Vec<Div> = default_agent_switch(page, CLAUDE, cx).into_iter().collect();
    let Some(server) = live.machines.server.as_ref() else {
        return shown;
    };
    let machines = &live.machines.list;
    let offers_fable = offers_fable(machines);
    let has_pro = machines
        .iter()
        .any(|m| m.claude_subscription_type.as_deref() == Some("pro"));
    let current = server.default_model.as_deref();
    let models: Vec<_> = model::MODELS
        .into_iter()
        .filter(|&(id, ..)| offers_fable || id != "fable")
        .collect();
    let listed = models.iter().position(|&(id, ..)| id == current.unwrap_or("default"));
    let unshown = listed.is_none().then(|| ModelCard {
        name: "Fable".into(),
        description: Some("Pro プランでは使えません".into()),
        disabled: true,
    });
    let first = usize::from(unshown.is_some());
    let values: Vec<Option<&'static str>> = models.iter().map(|&(id, ..)| (id != "default").then_some(id)).collect();
    let cards = unshown
        .into_iter()
        .chain(models.iter().map(|&(id, name, description)| ModelCard {
            name: name.into(),
            description: Some(if id == "default" {
                "working server の Claude Code の設定のまま".into()
            } else {
                description.into()
            }),
            disabled: false,
        }))
        .collect();
    let pick = settings.model.pending.is_none().then(|| {
        let listener = cx.listener(move |this, &i: &usize, _, cx| {
            if let Some(&value) = i.checked_sub(first).and_then(|i| values.get(i)) {
                this.set_default(Section::Model, value, cx)
            }
        });
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as PickCard
    });
    let at = Some(listed.map_or(0, |at| at + first));
    shown.push(card(
        (Section::Model as usize).to_string(),
        "モデル".into(),
        Some(
            concat!(
                "新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）のモデルです。",
                "起動したあとは、入力欄でそのセッションだけ切り替えられます。開き直し・フォークには使いません。"
            )
            .into(),
        ),
        None,
        notes(error(settings.model.error.as_ref())),
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(model_cards("claude-model", cards, at, pick, page, cx))
                .when(has_pro, |b| {
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(concat!(
                        "Pro プランの working server では Fable を使えません。",
                        "既定のモデルが Fable でも、Claude Code の既定のモデルで起動します。"
                    )))
                }),
        ),
    ));
    let effort = server.default_effort.as_deref();
    let at = EFFORTS.iter().position(|(id, ..)| Some(*id) == effort);
    let steps = EFFORTS
        .iter()
        .map(|(_, name, description)| GaugeStep {
            name: (*name).into(),
            description: (*description).into(),
        })
        .collect();
    let pick = settings.effort.pending.is_none().then(|| {
        Rc::new(cx.listener(|this, &i: &Option<usize>, _, cx| {
            this.set_default(Section::Effort, i.map(|i| EFFORTS[i].0), cx);
        })) as PickOrOwn
    });
    let own = "working server の Claude Code の設定（effortLevel）のまま起動します。".into();
    shown.push(card(
        (Section::Effort as usize).to_string(),
        "Effort".into(),
        Some(
            concat!(
                "新しく起動する Claude Code のセッションの Effort です。モデルにその Effort が無いときは、",
                "そのモデルにある近い Effort で起動します。開き直し・フォークには使いません。"
            )
            .into(),
        ),
        None,
        notes(error(settings.effort.error.as_ref())),
        Some(effort_tabs("effort", steps, at, own, pick)),
    ));
    shown
}

/// Codex's or Antigravity's category: whether it is the default agent, and the model and effort level its new sessions
/// start with, with why a saved one will not be used as it is (gasho-web's `AgentDefaults`).
fn agent_cards(page: &Page, agent: &'static str, cx: &Context<Root>) -> Vec<Div> {
    let (live, settings) = (page.live, page.settings);
    let machines = &live.machines.list;
    let mut shown: Vec<Div> = default_agent_switch(page, agent, cx).into_iter().collect();
    let Some(defaults) = live.machines.server.as_ref().and_then(|s| s.agent_defaults.as_ref()) else {
        return shown;
    };
    if !offers(machines, agent) {
        return shown;
    }
    let (section, change) = if agent == CODEX {
        (Section::Codex, &settings.codex)
    } else {
        (Section::Antigravity, &settings.antigravity)
    };
    let saved = defaults.get(agent);
    let name = agent_name(agent);
    let models = agent_models(machines, agent);
    let model = saved.and_then(|saved| saved.model.as_deref());
    let effort = saved.and_then(|saved| saved.effort.as_deref());
    let listed = models.iter().copied().find(|m| Some(m.id.as_str()) == model);
    let levels = agent_efforts(&models, listed.map(|m| m.id.as_str()));
    let no_efforts = listed.is_some_and(|m| m.efforts.is_empty());
    let steps: Vec<&str> = match effort {
        Some(effort) if !no_efforts && !levels.contains(&effort) => levels.into_iter().chain([effort]).collect(),
        _ => levels,
    };
    let unlisted = model.filter(|_| listed.is_none());
    let values: Vec<Option<String>> = std::iter::once(None)
        .chain(unlisted.map(|id| Some(id.to_owned())))
        .chain(models.iter().map(|m| Some(m.id.clone())))
        .collect();
    let cards = std::iter::once(ModelCard {
        name: "既定".into(),
        description: Some(format!("working server の {name} の設定のまま")),
        disabled: false,
    })
    .chain(unlisted.map(|id| ModelCard {
        name: id.to_owned(),
        description: Some("一覧にありません".into()),
        disabled: false,
    }))
    .chain(models.iter().map(|m| ModelCard {
        name: m.name.clone(),
        description: None,
        disabled: false,
    }))
    .collect();
    let at = values.iter().position(|value| value.as_deref() == model);
    let pick = change.pending.is_none().then(|| {
        let listener = cx.listener(move |this, &i: &usize, _, cx| {
            this.set_agent_default(agent, AgentDefaultField::Model, values[i].as_deref(), cx);
        });
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as PickCard
    });
    let how = if agent == ANTIGRAVITY {
        format!("working server の {name} に無いモデルは使わずに起動し、そのモデルに無い Effort は近いものに寄せて、")
    } else {
        format!("working server の {name} に無いモデルや Effort は使わずに起動し、")
    };
    let id = format!("{agent}-model");
    shown.push(card(
        (section as usize).to_string(),
        "モデル".into(),
        Some(
            format!(
                "新しく起動する {name} のセッション（画面、プラグイン、gasho-daemon session launch）のモデルと Effort です。{how}そのことを画面に出します。開き直し・フォークには使いません。"
            )
            .into(),
        ),
        None,
        notes(error(change.error.as_ref())),
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    model_cards(if agent == CODEX { "codex-model" } else { "antigravity-model" }, cards, at, pick, page, cx)
                        .debug_selector(move || format!("{id}-field")),
                )
                .when(models.is_empty(), |b| {
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(format!(
                        "{name} のセッションを開くと、{name} のモデルの一覧から選べます。"
                    )))
                }),
        ),
    ));
    if !steps.is_empty() || no_efforts {
        let own = format!("{name} の設定のまま起動します。");
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .when(!steps.is_empty(), |b| {
                b.child(
                    agent_effort_picker(agent, &own, &steps, effort, true, change, settings, cx)
                        .debug_selector(move || format!("{agent}-effort")),
                )
            })
            .when_some(listed.filter(|_| no_efforts && effort.is_none()), |b, model| {
                b.child(
                    div()
                        .tw_text_xs()
                        .text_color(rgb(MUTED_FG))
                        .child(format!("{} には Effort がありません。", model.name)),
                )
            });
        shown.push(card(
            format!("{agent}-effort"),
            "Effort".into(),
            None,
            None,
            None,
            Some(body),
        ));
    }
    let problems = agent_default_problems(agent, &models, saved);
    if !problems.is_empty() {
        // `space-y-1.5`, each `text-xs text-amber-400`.
        shown.push(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(problems.into_iter().enumerate().map(move |(i, problem)| {
                    div()
                        .debug_selector(move || format!("{agent}-problem-{i}"))
                        .tw_text_xs()
                        .text_color(rgb(AMBER_400))
                        .child(problem)
                })),
        );
    }
    shown
}

/// The sidebar's content while the settings are open in categories on a wide window; none otherwise.
pub(super) fn sidebar(page: &Page, state: &super::SidebarState, cx: &Context<Root>) -> Option<AnyElement> {
    replaces_list(page).then(|| nav::render_sidebar(page, state.collapsed, &state.motion, cx))
}

/// Whether the settings' categories take the place of the sidebar's list.
pub(super) fn replaces_list(page: &Page) -> bool {
    !page.narrow && page.live.route == super::Route::Settings && page.live.machines.beta_enabled(SETTINGS_SIDEBAR)
}

/// Whether Fable can be the default model: some working server, or none known, is not on the Pro plan.
fn offers_fable(machines: &[MachineInfo]) -> bool {
    machines.is_empty()
        || machines
            .iter()
            .any(|m| m.claude_subscription_type.as_deref() != Some("pro"))
}

/// Whether the default agent can be picked: once an agent besides Claude Code can be started somewhere.
fn shows_default_agent(live: &Live) -> bool {
    default_agent(live).0.is_some()
}

/// The agent a new session starts with, and the agents to pick it from: Claude Code, those some working server can
/// start, and the default even where none can now (gasho-web's `useDefaultAgent`). None to pick while no agent besides
/// Claude Code can be started anywhere, or with a gasho-hub that keeps none.
fn default_agent(live: &Live) -> (Option<&str>, Vec<&'static str>) {
    let told = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
    let machines = &live.machines.list;
    let offers_choice = machines
        .iter()
        .any(|m| OTHER_AGENTS.iter().any(|agent| m.offers(agent)));
    let agents = std::iter::once(CLAUDE)
        .chain(
            OTHER_AGENTS
                .into_iter()
                .filter(|&agent| told == Some(agent) || offers(machines, agent)),
        )
        .collect();
    (told.filter(|_| offers_choice), agents)
}

/// What the default agent's section says, by the agents to pick from: which one a working server without it starts.
fn agent_description(agents: &[&str]) -> String {
    let which = match agents {
        [_, other] => format!("{} を", agent_name(other)),
        _ => "選んだエージェントを".to_owned(),
    };
    format!(
        "「＋」で起動するエージェントです。どの端末でも同じです。{which}使えない working server では、Claude Code を起動します。"
    )
}

/// Whether a working server can start `agent`, so that its defaults are shown.
fn offers(machines: &[MachineInfo], agent: &str) -> bool {
    machines.iter().any(|machine| machine.offers(agent))
}

fn accordion(
    settings: &Settings,
    flat: bool,
    section: Section,
    action: AnyElement,
    body_of: impl FnOnce() -> Div,
    cx: &Context<Root>,
) -> Div {
    let description = section.heading().2.into();
    accordion_described(settings, flat, section, description, action, None, body_of, cx)
}

/// What is said under a section's heading, folded too (gasho-web's `notes`: `-mt-1 space-y-1 px-4 pb-4`): why what is
/// beside its title cannot be used, or what went wrong with it. None while there is nothing to say.
fn notes(lines: impl IntoIterator<Item = Div>) -> Option<Div> {
    let lines: Vec<Div> = lines.into_iter().collect();
    (!lines.is_empty()).then(|| {
        div()
            .debug_selector(|| "settings-notes".into())
            .mt(px(-4.))
            .px_4()
            .pb_4()
            .flex()
            .flex_col()
            .gap_1()
            .children(lines)
    })
}

/// A section of the settings that says `description`: folded as it was left on the page of them all, and always open
/// in a category (`flat`), `action` beside its title and `notes` under its heading.
#[allow(clippy::too_many_arguments)]
fn accordion_described(
    settings: &Settings,
    flat: bool,
    section: Section,
    description: SharedString,
    action: AnyElement,
    notes: Option<Div>,
    body_of: impl FnOnce() -> Div,
    cx: &Context<Root>,
) -> Div {
    let (glyph, title, _) = section.heading();
    let index = section as usize;
    // Always open in a category: nothing to fold (gasho-web's `SettingsCard`).
    let open = flat || settings.open[index];
    let title = if flat {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_2()
                    .gap_y_1()
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .children(glyph.map(|glyph| icon(glyph, 16., rgb(FOREGROUND))))
                    .child(title)
                    .children(section.scope().map(nav::scope_chip)),
            )
            .child(
                div()
                    .mt(px(2.))
                    .tw_text_xs()
                    .text_color(rgb(MUTED_FG))
                    .child(description),
            )
            .into_any_element()
    } else {
        pressable(
            unfold_title(("settings-section", index), open, glyph, title.into(), description, cx),
            &settings.stops.get(section.key(), cx),
            BUTTON_KEYS,
            Some(act(cx, move |this, _, cx| this.toggle_section(section, cx))),
        )
    };
    // Columns, not blocks: in the app, a block gave its body the width of the body's content instead of the card's,
    // so the rows were squeezed or ran out of the card.
    let body = |body: Div| {
        div()
            .flex()
            .flex_col()
            .px_4()
            .pb_4()
            .child(body.debug_selector(move || format!("settings-body-{index}")))
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .bg(rgba(0x12121266))
        .border_1()
        .border_color(border())
        .debug_selector(move || format!("settings-card-{index}"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .justify_between()
                .gap_x_3()
                .gap_y_2()
                .p_4()
                // Wide enough for the title before what is beside it goes under it (`basis-60`).
                .child(
                    div()
                        .flex_1()
                        .flex_basis(px(240.))
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(title),
                )
                .child(
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .tw_text_sm()
                        .debug_selector(move || format!("settings-action-{index}"))
                        .child(action),
                ),
        )
        .children(notes)
        .map(|card| {
            if flat {
                card.child(body(body_of()))
            } else {
                let drawn = (open || settings.drawn[index]).then(|| body(body_of()));
                card.child(unfold_body(("settings-fold", index), open, drawn, cx))
            }
        })
}

/// The stop of the name of the heading `id`, which the keys come back to as its field is left by Enter.
fn heading_name_stop(id: &str) -> String {
    format!("heading-name-{id}")
}

/// A button of the headings' section (gasho-web's `BUTTON`: `h-8 rounded-md border px-3 text-xs font-medium gap-1.5`,
/// its icon 14px): `SECONDARY` (`border-border bg-surface`, lit under the pointer) or `GHOST` (`border-transparent
/// text-muted-foreground`, `hover:bg-surface-hover hover:text-foreground`), only its icon (`w-8 px-0`) without a label.
/// Disabled, it is drawn at 40% and the keys do not come to it.
#[allow(clippy::too_many_arguments)]
fn heading_button(
    id: impl Into<gpui::ElementId>,
    glyph: &'static str,
    label: Option<&'static str>,
    title: Option<&'static str>,
    secondary: bool,
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    stop: String,
    settings: &Settings,
    cx: &App,
) -> AnyElement {
    let enabled = act.is_some();
    let (fg, fg_hover) = if secondary {
        (FOREGROUND, FOREGROUND)
    } else {
        (MUTED_FG, FOREGROUND)
    };
    let colors = if secondary {
        HoverColors::default()
            .bg(rgb(SURFACE), rgb(if enabled { SURFACE_HOVER } else { SURFACE }))
            .border(border(), if enabled { border_hover() } else { border() })
    } else {
        HoverColors::default()
            .bg(
                rgba(0x24242400),
                if enabled { rgb(SURFACE_HOVER) } else { rgba(0x24242400) },
            )
            .border(gpui::transparent_black(), gpui::transparent_black())
            .text(rgb(fg), rgb(if enabled { fg_hover } else { fg }))
    };
    let button = div()
        .id(id)
        .h_8()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(RADIUS_MD))
        .border_1()
        .whitespace_nowrap()
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .when_else(label.is_some(), |b| b.px_3(), |b| b.w_8())
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.opacity(0.4))
        .when_some(title, |b, title| b.tooltip(tooltip::text(title)))
        .child(icon(glyph, 14., rgb(fg)))
        .children(label)
        .hover_colors(colors);
    if !enabled {
        return button.into_any_element();
    }
    pressable(button, &settings.stops.get(stop, cx), BUTTON_KEYS, act)
}

/// A heading's name as a field (gasho-web's `FIELD`: `rounded-lg border border-border bg-background px-2.5 py-1.5
/// text-sm`), which a press or Enter puts the field to write it over in place of.
fn heading_name(heading: &WorktreeHeading, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let title = settings.headings.title(heading).to_owned();
    let id = heading.id.clone();
    let field = div()
        .id(SharedString::from(format!("heading-name-{}", heading.id)))
        .debug_selector({
            let id = heading.id.clone();
            move || format!("heading-name-{id}")
        })
        .w_full()
        .min_w_0()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(rgb(BACKGROUND))
        .tw_text_sm()
        .truncate()
        .cursor(gpui::CursorStyle::IBeam)
        .child(title.clone());
    pressable(
        field,
        &settings.stops.get(heading_name_stop(&heading.id), cx),
        LINK_KEYS,
        Some(act(cx, move |this, window, cx| {
            this.start_heading_rename(&id, &title, window, cx)
        })),
    )
}

/// The headings of 「手で決めた状態」, to add, rename, move up and down and remove, as gasho-web's settings have them
/// (`HeadingSettingsSection`, `components/heading-settings.tsx`).
fn heading_list(
    headings: &[WorktreeHeading],
    inputs: &[Entity<TextInput>],
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let count = headings.len();
    let typed = {
        let input = inputs[HEADING_NEW].read(cx);
        !trim_heading_title(input.text()).is_empty() && !input.is_composing()
    };
    let row = |(i, heading): (usize, &WorktreeHeading)| {
        let editing = settings.renaming.as_deref() == Some(heading.id.as_str());
        let (up, down, remove) = (heading.id.clone(), heading.id.clone(), heading.id.clone());
        let key = |what: &str| format!("heading-{what}-{}", heading.id);
        div()
            .id(("heading", i))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().flex_1().min_w_0().map(|b| {
                if editing {
                    b.child(inputs[HEADING_TITLE].clone())
                } else {
                    b.child(heading_name(heading, settings, cx))
                }
            }))
            .child(heading_button(
                ("heading-up", i),
                "arrow-up",
                None,
                Some("上へ"),
                false,
                (i > 0).then(|| act(cx, move |this, _, cx| this.move_heading(&up, -1, cx))),
                key("up"),
                settings,
                cx,
            ))
            .child(heading_button(
                ("heading-down", i),
                "arrow-down",
                None,
                Some("下へ"),
                false,
                (i + 1 < count).then(|| act(cx, move |this, _, cx| this.move_heading(&down, 1, cx))),
                key("down"),
                settings,
                cx,
            ))
            .child(heading_button(
                ("heading-remove", i),
                "trash-2",
                Some("消す"),
                None,
                false,
                Some(act(cx, move |this, _, cx| this.remove_heading(&remove, cx))),
                key("remove"),
                settings,
                cx,
            ))
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().tw_text_xs().leading_relaxed().text_color(rgb(MUTED_FG)).child(concat!(
            "サイドバーの worktree の一覧の ▤ のメニューで、分け方を「手で決めた状態」にすると、この順に見出しが並びます。",
            "worktree の行を見出しへドラッグすると、その見出しに入ります。どの見出しにも入れていない worktree と、",
            "消した見出しにあった worktree は、最後の「その他」に並びます。見出しと、worktree を入れた見出しは、",
            "どの端末でも同じです。"
        )))
        .child(if count == 0 {
            div()
                .tw_text_xs()
                .text_color(rgb(MUTED_FG))
                .child("見出しはありません。どの worktree も「その他」に並びます。")
        } else {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .children(headings.iter().enumerate().map(row))
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .debug_selector(|| "heading-new".into())
                        .child(inputs[HEADING_NEW].clone()),
                )
                .child(heading_button(
                    "heading-add",
                    "plus",
                    Some("見出しを足す"),
                    None,
                    true,
                    typed.then(|| act(cx, |this, _, cx| this.add_heading(cx))),
                    "heading-add".into(),
                    settings,
                    cx,
                )),
        )
        .children(
            settings
                .headings
                .error
                .clone()
                .map(|e| div().tw_text_xs().text_color(rgb(RED_500)).child(e)),
        )
}

fn error(error: Option<&SharedString>) -> Option<Div> {
    error.map(|e| div().tw_text_xs().text_color(rgb(DESTRUCTIVE)).child(e.clone()))
}

/// The switch beside 「この端末に通知する」, which turns this device's notifications on and off folded too
/// (gasho-web's `actions` of `PushSettingsSection`).
fn notify_switch(notify: &config::Notify, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let on = notify.enabled;
    pressable(
        switch("notify-enabled", on, true)
            .debug_selector(|| "notify-enabled".into())
            .tooltip(tooltip::text("この端末に通知する")),
        &settings.stops.get("notify-enabled", cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.switch_notify(!on, cx))),
    )
}

/// The kinds this device is notified of, each to turn on and off, while it is notified; otherwise what turning it on
/// offers (gasho-web's `PushSettingsSection`).
fn notify_choices(notify: &config::Notify, settings: &Settings, cx: &Context<Root>) -> Div {
    if !notify.enabled {
        return div()
            .tw_text_xs()
            .text_color(rgb(MUTED_FG))
            .child("オンにすると、通知する種類を選べます。");
    }
    kind_list(notify::KINDS.iter().enumerate().map(|(index, (kind, label, note))| {
        let on = notify.kinds.iter().any(|k| k == kind);
        kind_row(
            index,
            "notify-kind",
            label,
            note,
            on,
            true,
            settings,
            Some(act(cx, move |this, _, cx| {
                this.set_notify(
                    |n| {
                        if on {
                            n.kinds.retain(|k| k != kind);
                        } else {
                            n.kinds.push((*kind).to_owned());
                        }
                    },
                    cx,
                )
            })),
            cx,
        )
    }))
}

/// The kinds of notification the home shows, each to turn on and off while this app is connected, as gasho-web's
/// settings have them.
fn home_kinds(kinds: &[String], online: bool, settings: &Settings, cx: &Context<Root>) -> Div {
    kind_list(notify::KINDS.iter().enumerate().map(|(index, (kind, label, note))| {
        let on = kinds.iter().any(|k| k == kind);
        kind_row(
            index,
            "home-kind",
            label,
            note,
            on,
            online,
            settings,
            online.then(|| act(cx, move |this, _, cx| this.set_home_kind(kind, !on, cx))),
            cx,
        )
    }))
}

/// The kinds of notification, one under another in a frame (`divide-y divide-border rounded-xl border border-border
/// bg-background`).
fn kind_list(rows: impl Iterator<Item = AnyElement>) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(rgb(BACKGROUND))
        .children(
            rows.enumerate()
                .map(|(i, row)| div().when(i != 0, |b| b.border_t_1().border_color(border())).child(row)),
        )
}

/// A kind of notification, its name over its note, as a row that turns it on and off with the switch put at its end
/// (gasho-web's `<label className="flex cursor-pointer items-center justify-between gap-3 p-3">` around a `Switch`),
/// which the keys come to. `list` and `index` name it for the tests.
#[allow(clippy::too_many_arguments)]
fn kind_row(
    index: usize,
    list: &'static str,
    label: &'static str,
    note: &'static str,
    on: bool,
    enabled: bool,
    settings: &Settings,
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    cx: &App,
) -> AnyElement {
    let row = div()
        .id((list, index))
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .p_3()
        .when(enabled, |row| row.cursor_pointer())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .debug_selector(move || format!("{list}-{index}"))
                .child(div().tw_text_sm().child(label))
                .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(note)),
        )
        .child(switch((list, index), on, enabled).debug_selector(move || format!("{list}-switch-{index}")));
    pressable(
        row,
        &settings.stops.get(format!("{list}-{index}"), cx),
        BUTTON_KEYS,
        act,
    )
}

/// `kinds` with `kind` turned on or off, in the order the settings list them.
fn toggled_kinds(kinds: &[String], kind: &str, on: bool) -> Vec<String> {
    notify::KINDS
        .iter()
        .map(|(k, ..)| *k)
        .filter(|k| if *k == kind { on } else { kinds.iter().any(|x| x == k) })
        .map(str::to_owned)
        .collect()
}

/// The kinds the home shows, as the closed section tells them.
fn home_kinds_summary(kinds: &[String]) -> String {
    let shown: Vec<&str> = notify::KINDS
        .iter()
        .filter(|(kind, ..)| kinds.iter().any(|k| k == kind))
        .map(|(_, label, _)| *label)
        .collect();
    match shown.len() {
        0 => "なし".to_owned(),
        n if n == notify::KINDS.len() => "すべて".to_owned(),
        _ => shown.join("・"),
    }
}

/// A step of the size of the conversation's text, `A` in `glyph` px (`STEP`: `grid size-9 place-items-center rounded-lg
/// border hover:border-border-hover disabled:opacity-40`), with what it does as its tooltip (`title`). Taken to an end,
/// it is disabled, and the keys do not come to it.
fn text_step(
    id: &'static str,
    title: &'static str,
    glyph: (f32, f32),
    next: Option<u16>,
    settings: &Settings,
    cx: &Context<Root>,
) -> AnyElement {
    let step = div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .size_9()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .tooltip(tooltip::text(title))
        .child(
            div()
                .text_size(px(glyph.0))
                .line_height(px(glyph.1))
                .font_weight(FontWeight::MEDIUM)
                .child("A"),
        );
    match next {
        Some(next) => pressable(
            step.cursor_pointer()
                .hover_now(|step| step.border_color(border_hover())),
            &settings.stops.get(id, cx),
            BUTTON_KEYS,
            Some(act(cx, move |this, _, cx| this.set_text_size(next, cx))),
        ),
        None => step.opacity(0.4).into_any_element(),
    }
}

/// 「標準に戻す」, beside the size while it is not the standard one (`rounded-lg border px-2.5 py-1 text-xs`, RotateCcw).
fn text_size_reset(settings: &Settings, cx: &Context<Root>) -> AnyElement {
    pressable(
        div()
            .id("chat-text-reset")
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .px(px(10.))
            .py_1()
            .tw_text_xs()
            .cursor_pointer()
            .hover_now(|b| b.border_color(border_hover()))
            .child(icon("rotate-ccw", 14., rgb(FOREGROUND)))
            .child("標準に戻す"),
        &settings.stops.get("chat-text-reset", cx),
        BUTTON_KEYS,
        Some(act(cx, |this, _, cx| this.set_text_size(CHAT_TEXT_DEFAULT, cx))),
    )
}

/// The size of the conversation's text: a step smaller, a slider and a step larger, over a sample of a conversation
/// drawn at the size as the session screen draws one (gasho-web's `ChatTextSection`).
fn text_size(size: u16, settings: &Settings, cx: &Context<Root>) -> Div {
    let change: OnChange = {
        let listener = cx.listener(|this, &size: &u16, _, cx| this.set_text_size(size, cx));
        Rc::new(move |size, window, cx| listener(&size, window, cx))
    };
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(text_step(
                    "chat-text-smaller",
                    "小さくする",
                    (12., 16.),
                    (size > CHAT_TEXT_MIN).then(|| size - 1),
                    settings,
                    cx,
                ))
                .child(range(
                    "chat-text-size",
                    &settings.stops.get("chat-text-size", cx),
                    size,
                    CHAT_TEXT_MIN,
                    CHAT_TEXT_MAX,
                    change,
                ))
                .child(text_step(
                    "chat-text-larger",
                    "大きくする",
                    (18., 28.),
                    (size < CHAT_TEXT_MAX).then(|| size + 1),
                    settings,
                    cx,
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(rgb(BACKGROUND))
                .p_4()
                .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child("見本"))
                .child(sample(settings.sample(), size, cx)),
        )
}

/// A request, the tools Claude used for it (Read and Edit, in one fold, as in a session), and its answer, in bold, a
/// block of code and a list (gasho-web's `SAMPLE`, `views/settings.tsx`).
fn sample_entries() -> Vec<TranscriptEntry> {
    let answer = [
        "原因は、ボタンを押せなくする条件でした。メールアドレスの前後に**空白**が入っていると、形式が正しくないと判定されていました。",
        "",
        "```ts",
        "const valid = EMAIL.test(email.trim());",
        "```",
        "",
        "- 前後の空白を除いてから判定するように直しました",
        "- `LoginForm` のテストを1件足しました",
    ]
    .join("\n");
    let read = serde_json::json!({ "file_path": "src/LoginForm.tsx" }).to_string();
    let edit = serde_json::json!({
        "file_path": "src/LoginForm.tsx",
        "old_string": "EMAIL.test(email)",
        "new_string": "EMAIL.test(email.trim())",
    })
    .to_string();
    serde_json::from_value(serde_json::json!([
        {
            "uuid": "sample-request",
            "ts": "2026-11-14T00:41:00.000Z",
            "role": "user",
            "blocks": [{ "type": "text", "text": "ログインのボタンが押せないことがある。原因を調べて直して" }],
        },
        {
            "uuid": "sample-tools",
            "role": "assistant",
            "blocks": [
                { "type": "tool_use", "id": "sample-read", "name": "Read", "input": read },
                { "type": "tool_use", "id": "sample-edit", "name": "Edit", "input": edit },
            ],
        },
        {
            "uuid": "sample-results",
            "role": "user",
            "blocks": [
                { "type": "tool_result", "toolUseId": "sample-read", "content": "export function LoginForm() { … }", "isError": false },
                {
                    "type": "tool_result",
                    "toolUseId": "sample-edit",
                    "content": "The file src/LoginForm.tsx has been updated successfully.",
                    "isError": false,
                },
            ],
        },
        {
            "uuid": "sample-answer",
            "role": "assistant",
            "blocks": [{ "type": "text", "text": answer }],
        },
    ]))
    .expect("the sample is a transcript")
}

/// The sample's transcript, at `size`, drawn as the session screen draws its conversation (gasho-web's
/// `TranscriptSample`: `chat-text flex flex-col gap-4`). It is not a session's: what it shows reads nothing.
fn sample(detail: &Detail, size: u16, cx: &Context<Root>) -> Div {
    let entries = &detail.transcript.entries;
    let files = Files {
        online: false,
        thumbnails: false,
        at_work: false,
        narrow: false,
        pictures: false,
        window_height: px(0.),
        in_card: false,
    };
    let clock = Clock::new(now_ms());
    let scale = chat_scale(size);
    div()
        .debug_selector(|| "chat-text-sample".into())
        .flex()
        .flex_col()
        .gap_4()
        .children(transcript_group::group(entries).iter().map(|item| {
            render_item(
                item,
                item.entry() as u64,
                entries,
                0,
                &clock,
                detail,
                files,
                None,
                scale,
                cx,
            )
        }))
}

fn selected_model(current: Option<&str>, offers_fable: bool) -> (Option<&'static str>, &'static str) {
    model::MODELS
        .into_iter()
        .find(|&(id, ..)| id != "default" && Some(id) == current && (id != "fable" || offers_fable))
        .map_or((None, CLAUDE_DEFAULT), |(id, name, _)| (Some(id), name))
}

/// The options of the field of the model a new session of Claude Code starts with, each with what it is for: Fable only
/// while some working server may have it, and a saved Fable that none can have shown first, but not picked. With them,
/// the one shown, and the model each gives (none for Claude Code's own).
fn model_options(current: Option<&str>, offers_fable: bool) -> (Vec<SelectOption>, usize, Vec<Option<&'static str>>) {
    let models: Vec<_> = model::MODELS
        .into_iter()
        .filter(|&(id, ..)| offers_fable || id != "fable")
        .collect();
    let at = models.iter().position(|&(id, ..)| id == current.unwrap_or("default"));
    let unshown = at
        .is_none()
        .then(|| (SelectOption::new("Fable（Pro プランでは使えません）").disabled(), None));
    let (options, values): (Vec<_>, Vec<_>) = unshown
        .into_iter()
        .chain(models.iter().map(|&(id, name, description)| {
            let label = if id == "default" {
                format!("{CLAUDE_DEFAULT}（working server の Claude Code の設定のまま）")
            } else {
                format!("{name}（{description}）")
            };
            (SelectOption::new(label), (id != "default").then_some(id))
        }))
        .unzip();
    (options, at.unwrap_or(0), values)
}

/// The model a new session of Claude Code starts with, picked from a field (gasho-web's `DefaultModelSection`).
fn model_choices(
    current: Option<&str>,
    offers_fable: bool,
    has_pro: bool,
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let (options, at, values) = model_options(current, offers_fable);
    let pick = settings.model.pending.is_none().then(|| {
        let listener = cx.listener(move |this, &i: &usize, _, cx| this.set_default(Section::Model, values[i], cx));
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
    });
    let field = select(
        "settings-model",
        settings.stops.get("settings-model", cx),
        options,
        Some(at),
        pick,
    );
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(labelled("Claude Code の既定のモデル", field))
        .when(has_pro, |b| {
            b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(concat!(
                "Pro プランの working server では Fable を使えません。",
                "既定のモデルが Fable でも、Claude Code の既定のモデルで起動します。"
            )))
        })
        .children(error(settings.model.error.as_ref()))
}

/// The agents a new session can start with, `current` picked (gasho-web's radios of `DefaultAgentSection`).
fn agent_choices_view(agents: &[&'static str], current: &str, settings: &Settings, cx: &Context<Root>) -> Div {
    let enabled = settings.agent.pending.is_none();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(agents.iter().enumerate().map(|(index, &agent)| {
                    pressable(
                        gauge_radio(
                            ("settings-agent", index),
                            agent_name(agent).to_owned(),
                            agent == current,
                        ),
                        &settings.stops.get(format!("settings-agent-{agent}"), cx),
                        BUTTON_KEYS,
                        enabled.then(|| act(cx, move |this, _, cx| this.set_default(Section::Agent, Some(agent), cx))),
                    )
                })),
        )
        .children(error(settings.agent.error.as_ref()))
}

fn agent_models<'a>(machines: &'a [MachineInfo], agent: &str) -> Vec<&'a AgentModel> {
    let mut seen = HashSet::new();
    machines
        .iter()
        .filter_map(|machine| machine.agents.get(agent))
        .flat_map(|agent| &agent.models)
        .filter(|model| seen.insert(model.id.as_str()))
        .collect()
}

fn agent_efforts<'a>(models: &[&'a AgentModel], model: Option<&str>) -> Vec<&'a str> {
    if let Some(model) = models.iter().find(|m| Some(m.id.as_str()) == model) {
        return model.efforts.iter().map(String::as_str).collect();
    }
    let mut seen = HashSet::new();
    models
        .iter()
        .flat_map(|m| m.efforts.iter().map(String::as_str))
        .filter(|effort| seen.insert(*effort))
        .collect()
}

/// The effort levels gasho-web knows beside Claude Code's, with their names and what they do (`OTHER_EFFORTS`,
/// `components/session-controls.tsx`).
const OTHER_EFFORTS: [(&str, &str, &str); 3] = [
    ("none", "None", "考えずに答える"),
    ("minimal", "Minimal", "ほとんど考えずに答える"),
    ("ultra", "Ultra", "いちばんじっくり考え、作業を自動で分けて進める"),
];

/// An effort level's name and what it does: as gasho-web names it, or as it is named, saying nothing.
pub(super) fn agent_effort(effort: &str) -> (&str, &str) {
    EFFORTS
        .iter()
        .chain(&OTHER_EFFORTS)
        .find(|(id, ..)| *id == effort)
        .map_or((effort, ""), |(_, name, description)| (name, description))
}

fn agent_effort_name(effort: &str) -> &str {
    agent_effort(effort).0
}

fn agent_defaults(
    agent: &'static str,
    machines: &[MachineInfo],
    saved: Option<&AgentDefault>,
    settings: &Settings,
    flat: bool,
    cx: &Context<Root>,
) -> Div {
    let (section, change) = if agent == CODEX {
        (Section::Codex, &settings.codex)
    } else {
        (Section::Antigravity, &settings.antigravity)
    };
    let name = agent_name(agent);
    let own = format!("{name} の既定");
    let models = agent_models(machines, agent);
    let model = saved.and_then(|saved| saved.model.as_deref());
    let effort = saved.and_then(|saved| saved.effort.as_deref());
    let listed = models.iter().copied().find(|m| Some(m.id.as_str()) == model);
    let levels = agent_efforts(&models, listed.map(|m| m.id.as_str()));
    // A model without effort levels (Antigravity's Orchestrator ones) offers none, and the saved one is not used on it.
    let no_efforts = listed.is_some_and(|m| m.efforts.is_empty());
    let steps: Vec<&str> = match effort {
        Some(effort) if !no_efforts && !levels.contains(&effort) => levels.into_iter().chain([effort]).collect(),
        _ => levels,
    };
    let model_name = listed.map(|m| m.name.as_str()).or(model).unwrap_or(&own);
    let effort_name = if no_efforts {
        "Effort なし"
    } else {
        effort
            .filter(|effort| steps.contains(effort))
            .map_or(own.as_str(), agent_effort_name)
    };
    let problems = agent_default_problems(agent, &models, saved);
    accordion(
        settings,
        flat,
        section,
        div()
            .max_w(px(230.))
            .truncate()
            .child(format!("{model_name}・{effort_name}"))
            .into_any_element(),
        || {
            let unlisted = model.filter(|_| listed.is_none());
            let values: Vec<Option<String>> = std::iter::once(None)
                .chain(unlisted.map(|id| Some(id.to_owned())))
                .chain(models.iter().map(|m| Some(m.id.clone())))
                .collect();
            let options = std::iter::once(SelectOption::new(format!(
                "{own}（working server の {name} の設定のまま）"
            )))
            .chain(unlisted.map(|id| SelectOption::new(format!("{id}（一覧にありません）"))))
            .chain(models.iter().map(|m| SelectOption::new(m.name.clone())))
            .collect();
            let selected = values.iter().position(|value| value.as_deref() == model);
            let pick = change.pending.is_none().then(|| {
                let listener = cx.listener(move |this, &i: &usize, _, cx| {
                    this.set_agent_default(agent, AgentDefaultField::Model, values[i].as_deref(), cx);
                });
                Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
            });
            let id = format!("{agent}-model");
            let field = select(id.clone(), settings.stops.get(id, cx), options, selected, pick);
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(labelled(format!("{name} の既定のモデル"), field))
                .when(models.is_empty(), |b| {
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(format!(
                        "{name} のセッションを開くと、{name} のモデルの一覧から選べます。"
                    )))
                })
                .when(!steps.is_empty(), |b| {
                    b.child(
                        agent_effort_picker(agent, &own, &steps, effort, flat, change, settings, cx)
                            .debug_selector(move || format!("{agent}-effort")),
                    )
                })
                .when_some(listed.filter(|_| no_efforts && effort.is_none()), |b, model| {
                    b.child(
                        div()
                            .tw_text_xs()
                            .text_color(rgb(MUTED_FG))
                            .child(format!("{} には Effort がありません。", model.name)),
                    )
                })
                .children(problems.into_iter().enumerate().map(move |(i, problem)| {
                    // `flex items-start gap-1.5 text-xs text-amber-400`, CircleAlert `mt-0.5 size-3.5 shrink-0`.
                    div()
                        .debug_selector(move || format!("{agent}-problem-{i}"))
                        .flex()
                        .items_start()
                        .gap(px(6.))
                        .tw_text_xs()
                        .text_color(rgb(AMBER_400))
                        .child(
                            div()
                                .mt(px(2.))
                                .flex_none()
                                .child(icon("circle-alert", 14., rgb(AMBER_400))),
                        )
                        .child(div().min_w_0().child(problem))
                }))
                .children(error(change.error.as_ref()))
        },
        cx,
    )
}

/// Why a saved default of `agent` will not be used as it is (gasho-web's `agentDefaultProblems`, `lib/agents.ts`):
/// gasho-daemon starts the session without one the working server's agent does not offer, or, Antigravity's, with a
/// near effort level the model has. Nothing is said while no working server lists the agent's models.
fn agent_default_problems(agent: &str, models: &[&AgentModel], saved: Option<&AgentDefault>) -> Vec<String> {
    let Some(saved) = saved.filter(|_| !models.is_empty()) else {
        return Vec::new();
    };
    let name = agent_name(agent);
    let listed = models.iter().find(|m| Some(m.id.as_str()) == saved.model.as_deref());
    let mut problems = Vec::new();
    if let Some(model) = saved.model.as_deref().filter(|_| listed.is_none()) {
        problems.push(format!(
            "既定のモデル「{model}」は、どの working server の {name} の一覧にもありません。起動では使わず、{name} の既定のモデルで始めます。"
        ));
    }
    let Some(effort) = saved
        .effort
        .as_deref()
        .filter(|effort| !agent_efforts(models, listed.map(|m| m.id.as_str())).contains(effort))
    else {
        return problems;
    };
    // Antigravity's gasho-daemon moves an effort level the model does not have to a near one it has (`adjustsEffort`).
    let adjusts = agent == ANTIGRAVITY;
    problems.push(match listed {
        Some(model) if adjusts && model.efforts.is_empty() => format!(
            "{} には Effort がありません。既定の Effort「{effort}」は使わずに起動します。",
            model.name
        ),
        Some(model) if adjusts && agent_efforts(models, None).contains(&effort) => format!(
            "既定の Effort「{effort}」は、{0} にはありません。起動では、{0} の近い Effort に寄せます。",
            model.name
        ),
        _ => {
            let on = listed.map_or_else(|| format!("{name} のどのモデルでも"), |m| format!("{} では", m.name));
            format!("既定の Effort「{effort}」は、{on}選べません。起動では使わず、{name} の既定の Effort で始めます。")
        }
    });
    problems
}

/// What is done with an effort level picked from tabs: a step by its index, or none for `既定`.
type PickOrOwn = Rc<dyn Fn(&Option<usize>, &mut Window, &mut App)>;

/// An effort level picked from tabs, `既定` first, with what the one picked does under them, `own` saying what `既定`
/// does (gasho-web's `EffortTabs`, `views/settings-nav.tsx`). `pick` picks a step, or none for `既定`.
fn effort_tabs(
    id: &'static str,
    steps: Vec<GaugeStep>,
    at: Option<usize>,
    own: SharedString,
    pick: Option<PickOrOwn>,
) -> Div {
    let description = at
        .and_then(|at| steps.get(at))
        .map_or(own, |step| step.description.clone());
    let tabs = std::iter::once("既定".into())
        .chain(steps.into_iter().map(|step| step.name))
        .collect();
    let pick = pick.map(|pick| {
        Rc::new(move |&i: &usize, window: &mut Window, cx: &mut App| pick(&i.checked_sub(1), window, cx)) as Pick
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        // gasho-web's are in a block (`space-y-2`), where the bar's `self-start` does nothing: it takes the whole width.
        .child(
            animated_tabs(id, tabs, Some(at.map_or(0, |at| at + 1)), pick)
                .self_stretch()
                .debug_selector(move || format!("{id}-bar")),
        )
        .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(description))
}

fn effort_gauge(current: Option<&str>, flat: bool, settings: &Settings, cx: &Context<Root>) -> Div {
    let change = &settings.effort;
    let at = EFFORTS.iter().position(|(id, ..)| Some(*id) == current);
    let steps = EFFORTS
        .iter()
        .map(|(_, name, description)| GaugeStep {
            name: (*name).into(),
            description: (*description).into(),
        })
        .collect();
    let enabled = change.pending.is_none();
    if flat {
        let pick = enabled.then(|| {
            Rc::new(cx.listener(|this, &i: &Option<usize>, _, cx| {
                this.set_default(Section::Effort, i.map(|i| EFFORTS[i].0), cx);
            })) as PickOrOwn
        });
        let own = "working server の Claude Code の設定を使います。".into();
        return effort_tabs("effort", steps, at, own, pick).children(error(change.error.as_ref()));
    }
    let empty = GaugeStep {
        name: "既定".into(),
        description: "working server の Claude Code の設定（effortLevel）のまま起動します".into(),
    };
    let pick = enabled.then(|| {
        Rc::new(cx.listener(|this, &i: &usize, _, cx| {
            this.set_default(Section::Effort, Some(EFFORTS[i].0), cx);
        })) as Pick
    });
    let focus = (0..EFFORTS.len())
        .map(|i| settings.stops.get(format!("effort-{i}"), cx))
        .collect();
    semi_gauge("effort", steps, at, empty, pick, focus, cx)
        .child(pressable(
            gauge_radio("effort-default", CLAUDE_DEFAULT, at.is_none()),
            &settings.stops.get("effort-default", cx),
            BUTTON_KEYS,
            (enabled && at.is_some()).then(|| act(cx, |this, _, cx| this.set_default(Section::Effort, None, cx))),
        ))
        .children(error(change.error.as_ref()))
}

/// The effort level a new session of `agent` starts with, one of `steps`: on a gauge on gasho-web's settings of one
/// page, and from tabs on its settings in categories (`flat`).
#[allow(clippy::too_many_arguments)]
fn agent_effort_picker(
    agent: &'static str,
    own: &str,
    steps: &[&str],
    effort: Option<&str>,
    flat: bool,
    change: &Change,
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let name = agent_name(agent);
    let at = steps.iter().position(|&id| Some(id) == effort);
    let gauge_steps = steps
        .iter()
        .map(|&id| {
            let (name, description) = agent_effort(id);
            GaugeStep {
                name: name.to_owned().into(),
                description: description.to_owned().into(),
            }
        })
        .collect();
    let empty = GaugeStep {
        name: "既定".into(),
        description: format!("{name} の設定のまま起動します").into(),
    };
    let enabled = change.pending.is_none();
    let ids: Vec<String> = steps.iter().map(|&id| id.to_owned()).collect();
    if flat {
        let pick = enabled.then(|| {
            Rc::new(cx.listener(move |this, &i: &Option<usize>, _, cx| {
                let effort = i.map(|i| ids[i].as_str());
                this.set_agent_default(agent, AgentDefaultField::Effort, effort, cx);
            })) as PickOrOwn
        });
        let own = format!("{name} の設定のまま起動します。").into();
        return effort_tabs("agent-effort", gauge_steps, at, own, pick);
    }
    let pick = enabled.then(|| {
        Rc::new(cx.listener(move |this, &i: &usize, _, cx| {
            this.set_agent_default(agent, AgentDefaultField::Effort, Some(&ids[i]), cx);
        })) as Pick
    });
    let focus = steps
        .iter()
        .map(|step| settings.stops.get(format!("{agent}-effort-{step}"), cx))
        .collect();
    semi_gauge("agent-effort", gauge_steps, at, empty, pick, focus, cx).child(pressable(
        gauge_radio("agent-effort-default", own.to_owned(), effort.is_none()),
        &settings.stops.get(format!("{agent}-effort-default"), cx),
        BUTTON_KEYS,
        (enabled && effort.is_some()).then(|| {
            act(cx, move |this, _, cx| {
                this.set_agent_default(agent, AgentDefaultField::Effort, None, cx)
            })
        }),
    ))
}

/// 「Beta を有効にする」: gasho-hub's release channel, as gasho-web's `release-channel-settings.tsx` has it. Not shown
/// with an older gasho-hub, which knows no channel.
fn release_channel_section(live: &Live, settings: &Settings, flat: bool, cx: &Context<Root>) -> Option<Div> {
    let channel = release_channel::channel_of(live.machines.server.as_ref())?;
    let beta = channel == BETA;
    let enabled = matches!(live.link, Link::Online) && settings.channel.pending.is_none();
    let action = pressable(
        switch("release-channel", beta, enabled).tooltip(tooltip::text("Beta を有効にする")),
        &settings.stops.get("release-channel", cx),
        BUTTON_KEYS,
        enabled.then(|| {
            act(cx, move |this, _, cx| {
                this.switch_release_channel(if beta { STABLE } else { BETA }, cx)
            })
        }),
    );
    let section = accordion_described(
        settings,
        flat,
        Section::Channel,
        Section::Channel.heading().2.into(),
        action,
        notes(error(settings.channel.error.as_ref())),
        || {
            if beta {
                div()
                    .tw_text_sm()
                    .text_color(rgb(MUTED_FG))
                    .child("Beta です。公開された最新のバージョンを、更新として受け取ります。")
            } else {
                stable_versions(live)
            }
        },
        cx,
    );
    Some(section)
}

/// Stable's version of gasho-hub and gasho-daemon, and which runs a newer one (it stays until Stable catches up).
fn stable_versions(live: &Live) -> Div {
    let server = live.machines.server.as_ref();
    let Some(latest) = live
        .machines
        .latest
        .as_ref()
        .filter(|l| release_channel::latest_on_stable(Some(l)))
    else {
        return div()
            .tw_text_sm()
            .text_color(rgb(MUTED_FG))
            .child("Stable のバージョンを調べています…");
    };
    let rows = std::iter::once((
        "Gasho サーバー".to_owned(),
        latest.hub.as_deref(),
        release_channel::hub_ahead(server, Some(latest)),
    ))
    .chain(live.machines.list.iter().map(|m| {
        (
            format!("gasho-daemon（{}）", m.name),
            latest.daemon.as_deref(),
            release_channel::daemon_ahead(m, Some(latest)),
        )
    }));
    let note = |text: &String| div().tw_text_xs().text_color(rgb(MUTED_FG)).child(text.clone());
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .tw_text_xs()
                .text_color(rgb(MUTED_FG))
                .child("Stable の今のバージョン"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .bg(rgb(BACKGROUND))
                .border_1()
                .border_color(border())
                .children(rows.enumerate().map(|(i, (name, version, ahead))| {
                    div()
                        .p_3()
                        .when(i != 0, |b| b.border_t_1().border_color(border()))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(name))
                                .child(
                                    div()
                                        .font_family(MONO)
                                        .tw_text_xs()
                                        .text_color(rgb(MUTED_FG))
                                        .child(mono_text(version.unwrap_or("まだ公開されていません").to_owned())),
                                ),
                        )
                        .when(ahead, |b| {
                            b.child(div().mt_0p5().tw_text_xs().text_color(rgb(MUTED_FG)).child(AHEAD_TEXT))
                        })
                })),
        )
        .children(latest.hub_error.as_ref().map(note))
        .children(latest.error.as_ref().map(note))
}

/// A version the settings list (gasho-web's `VersionRow`, `lib/versions.ts`): what it is of, the version, what is said
/// beside it, and a newer one published, with whether it can be updated to from Gasho now.
#[derive(Debug, PartialEq)]
struct VersionRow {
    label: String,
    value: String,
    details: Vec<String>,
    newer: Option<(String, bool)>,
}

const UNKNOWN: &str = "不明";

/// The versions running now (gasho-web's `versionRows`): the Gasho server with its commit, this app's build, the plugin
/// API, and each working server's gasho-daemon with its plugin API and whether it is offline. A newer version published
/// takes its row to the updates of the 端末 screen.
fn version_rows(live: &Live) -> Vec<VersionRow> {
    let server = live.machines.server.as_ref();
    let latest = live.machines.latest.as_ref();
    let newer = |running: Option<&str>, published: Option<&str>, can: Option<String>| {
        let (running, published) = (running?, published?);
        (bulk_update::version_key(published) > bulk_update::version_key(running))
            .then(|| (published.to_owned(), can.is_some()))
    };
    let hub_version = server.map(|s| s.version.as_str()).filter(|v| !v.is_empty());
    let hub = VersionRow {
        label: "Gasho サーバー（gasho-hub）".into(),
        value: hub_version.unwrap_or(UNKNOWN).into(),
        details: server
            .and_then(|s| s.commit.as_deref())
            .map(|commit| format!("commit {commit}"))
            .into_iter()
            .collect(),
        newer: newer(
            hub_version,
            latest.and_then(|l| l.hub.as_deref()),
            bulk_update::hub_update_to(server, latest),
        ),
    };
    // gasho-web's 「画面のビルド」 is its own build; this app's is its version.
    let build = VersionRow {
        label: "画面のビルド".into(),
        value: format!("gasho-gpui {}", env!("CARGO_PKG_VERSION")),
        details: vec![],
        newer: None,
    };
    let plugin_api = VersionRow {
        label: "プラグインの API".into(),
        value: server
            .and_then(|s| s.plugin_api.clone())
            .unwrap_or_else(|| UNKNOWN.into()),
        details: vec![],
        newer: None,
    };
    [hub, build, plugin_api]
        .into_iter()
        .chain(live.machines.list.iter().map(|m| {
            VersionRow {
                label: format!("gasho-daemon（{}）", m.name),
                value: m.daemon_version.clone().unwrap_or_else(|| UNKNOWN.into()),
                details: m
                    .plugin_api
                    .as_ref()
                    .map(|api| format!("プラグインの API {api}"))
                    .into_iter()
                    .chain((!m.connected).then(|| "オフライン".to_owned()))
                    .collect(),
                newer: newer(
                    m.daemon_version.as_deref(),
                    latest.and_then(|l| l.daemon.as_deref()),
                    bulk_update::daemon_update_to(m, latest),
                ),
            }
        }))
        .collect()
}

/// The rows as text to paste, one per line: "label: version（details）" (gasho-web's `versionsText`).
fn versions_text(rows: &[VersionRow]) -> String {
    rows.iter()
        .map(|row| {
            let details = if row.details.is_empty() {
                String::new()
            } else {
                format!("（{}）", row.details.join("・"))
            };
            format!("{}: {}{details}", row.label, row.value)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 「バージョンをコピー」 (gasho-web's `MorphingButton`): its words and icon change in place to say it copied, by
/// `springSnappy`, and back after 2 seconds; 「コピーしました」 fades in, and 「バージョンをコピー」 comes down 6px as it
/// fades in again.
fn copy_button(text: String, copied: bool, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let button = div()
        .id("versions-copy")
        .flex()
        .items_center()
        .overflow_hidden()
        .px(px(10.))
        .py(px(6.))
        .tw_text_xs()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .cursor_pointer()
        // `MorphingButton`'s `whileTap={{ scale: 0.97 }}`, by `springSnappy`.
        .press(0.97, Spring::SNAPPY)
        .hover_now(|b| b.border_color(border_hover()))
        .child(div().flex().items_center().with_transition(
            "versions-copied",
            if copied { 1. } else { 0. },
            Spring::SNAPPY,
            move |label, along| {
                let (glyph, words, color) = if copied {
                    ("check", "コピーしました", EMERALD)
                } else {
                    ("copy", "バージョンをコピー", FOREGROUND)
                };
                let shown = if copied { along } else { 1. - along };
                label
                    .relative()
                    .top(px(if copied { 0. } else { -6. * along }))
                    .opacity(shown.clamp(0., 1.))
                    .gap(px(6.))
                    .text_color(rgb(color))
                    .child(icon(glyph, 14., rgb(color)))
                    .child(words)
            },
        ));
    pressable(
        button,
        &settings.stops.get("versions-copy", cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.copy_versions(text.clone(), cx))),
    )
}

/// 「バージョン」: the versions running now, a newer one published taking to the updates of the 端末 screen, and a copy
/// of them all (gasho-web's `VersionsSection`).
fn versions(live: &Live, settings: &Settings, flat: bool, cx: &Context<Root>) -> Div {
    let rows = version_rows(live);
    let copy = copy_button(versions_text(&rows), settings.copied.is_some(), settings, cx);
    accordion(
        settings,
        flat,
        Section::Versions,
        copy,
        || {
            div()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .bg(rgb(BACKGROUND))
                .border_1()
                .border_color(border())
                .children(rows.into_iter().enumerate().map(|(i, row)| {
                    div()
                        .debug_selector(move || format!("version-row-{i}"))
                        .p_3()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_x_3()
                        .gap_y(px(6.))
                        .when(i != 0, |b| b.border_t_1().border_color(border()))
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .flex_wrap()
                                .items_baseline()
                                .gap_x_2()
                                .tw_text_sm()
                                .child(div().font_weight(FontWeight::MEDIUM).child(row.label))
                                .child(
                                    div()
                                        .font_family(MONO)
                                        .tw_text_xs()
                                        .text_color(rgba(0xfafafacc))
                                        .child(mono_text(row.value)),
                                )
                                .children(
                                    row.details
                                        .into_iter()
                                        .map(|d| div().tw_text_xs().text_color(rgb(MUTED_FG)).child(d)),
                                ),
                        )
                        .children(row.newer.map(|(version, updatable)| {
                            let (tone, words) = if updatable {
                                (Tone::Success, format!("{version} に更新できます"))
                            } else {
                                (Tone::Neutral, format!("{version} が公開されています"))
                            };
                            pressable(
                                div()
                                    .id(("version-newer", i))
                                    .debug_selector(move || format!("version-newer-{i}"))
                                    .flex_none()
                                    .rounded_full()
                                    .cursor_pointer()
                                    .tooltip(tooltip::text("端末の画面の、更新の欄を開きます"))
                                    .child(badge(
                                        ("version-newer-badge", i),
                                        tone,
                                        Some(Ping::Still),
                                        words.into(),
                                        None,
                                    )),
                                &settings.stops.get(format!("version-newer-{i}"), cx),
                                BUTTON_KEYS,
                                Some(act(cx, |this, _, cx| this.open_updates(cx))),
                            )
                        }))
                }))
        },
        cx,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(request_id: &str) -> PendingChange {
        PendingChange {
            request_id: request_id.into(),
            reset_codex_effort: false,
            _timeout: gpui::Task::ready(()),
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_headings_are_added_renamed_moved_and_removed_on_gasho_hub() {
        use std::{net::TcpListener, sync::mpsc, thread};

        use gasho_gpui::ws;
        use serde_json::Value;

        use super::super::tests::root_for_test;

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..4 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.server = Some(
                    serde_json::from_value(serde_json::json!({
                        "headings": [{"id": "h1", "title": "進行中"}, {"id": "h2", "title": "待ち"}]
                    }))
                    .unwrap(),
                );
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };
                let next = |root: &mut Root, cx: &mut Context<Root>| {
                    let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                    assert_eq!(root.settings.headings.pending.len(), 1);
                    root.settings_result(wire["requestId"].as_str().unwrap(), &ok, cx);
                    assert!(root.settings.headings.pending.is_empty());
                    wire
                };

                let title_at_limit = "😀".repeat(MAX_HEADING_TITLE / 2);
                let title_over_limit = format!("{title_at_limit}あ");
                root.set_value(HEADING_NEW, &title_over_limit, cx);
                root.add_heading(cx);
                assert!(root.settings.headings.pending.is_empty());
                assert_eq!(
                    root.settings.headings.error.as_ref().map(SharedString::as_str),
                    Some("見出しの名前は 80 文字までです。")
                );

                root.set_value(HEADING_NEW, &format!("\u{feff}{title_at_limit}　"), cx);
                root.add_heading(cx);
                let wire = next(root, cx);
                assert_eq!(
                    (&wire["type"], &wire["title"]),
                    (&"heading.add".into(), &title_at_limit.into())
                );
                assert_eq!(root.value(HEADING_NEW, cx), "");
                assert_eq!(root.settings.headings.error, None);

                // The same name, or none, changes nothing.
                root.settings.renaming = Some("h1".into());
                root.set_value(HEADING_TITLE, "進行中", cx);
                root.save_heading_title(cx);
                assert!(root.settings.renaming.is_none() && root.settings.headings.pending.is_empty());
                root.settings.renaming = Some("h1".into());
                root.set_value(HEADING_TITLE, &title_over_limit, cx);
                root.save_heading_title(cx);
                assert_eq!(root.settings.renaming.as_deref(), Some("h1"));
                assert!(root.settings.headings.pending.is_empty());
                root.set_value(HEADING_TITLE, " 作業中 ", cx);
                root.save_heading_title(cx);
                let wire = next(root, cx);
                assert_eq!(
                    (&wire["type"], &wire["id"], &wire["title"]),
                    (&"heading.rename".into(), &"h1".into(), &"作業中".into())
                );
                assert!(root.settings.renaming.is_none());

                root.move_heading("h2", -1, cx);
                let wire = next(root, cx);
                assert_eq!(
                    (&wire["type"], &wire["id"], &wire["delta"]),
                    (&"heading.move".into(), &"h2".into(), &(-1).into())
                );

                root.remove_heading("h1", cx);
                let wire = next(root, cx);
                assert_eq!((&wire["type"], &wire["id"]), (&"heading.remove".into(), &"h1".into()));

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_home_kinds_are_saved_on_gasho_hub_and_leave_the_desktop_notifications_alone() {
        use std::{net::TcpListener, sync::mpsc, thread};

        use gasho_gpui::{state::GashoNotification, ws};
        use serde_json::{Value, json};

        use super::super::{Route, tests::root_for_test};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                let watch: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                assert_eq!(watch["type"], "transcript.watch");
                let mut read = || -> Value { serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap() };
                // Both changes come before either answer: the second is not held back for the first's.
                let (first, second) = (read(), read());
                sent_tx.send(first.clone()).unwrap();
                sent_tx.send(second.clone()).unwrap();
                for reply in [
                    json!({"type": "server.result", "requestId": second["requestId"], "result": {"ok": false, "error": "断りました。"}}),
                    json!({"type": "server", "server": {"homeNotificationKinds": first["kinds"]}}),
                    json!({"type": "server.result", "requestId": first["requestId"], "result": {"ok": true}}),
                    json!({"type": "server", "server": {"homeNotificationKinds": ["permission", "idle"]}}),
                ] {
                    socket
                        .send(tungstenite::Message::Text(reply.to_string().into()))
                        .unwrap();
                }
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.go(Route::Home, cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.server =
                    Some(serde_json::from_value(json!({"homeNotificationKinds": ["done", "error"]})).unwrap());
                live.machines.notifications = ["done", "permission", "idle", "error"]
                    .map(|kind| GashoNotification {
                        id: kind.into(),
                        kind: kind.into(),
                        ..Default::default()
                    })
                    .into();
                let (events_tx, events_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        let _ = events_tx.send(event);
                    },
                )
                .unwrap();
                let next_event = || events_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(next_event(), ws::Event::Connecting);
                assert_eq!(next_event(), ws::Event::Connected);
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                live.sync_watch();
                let desktop = root.notify.clone();
                let shown = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let told = live.machines.server.as_ref().unwrap().home_notification_kinds.as_deref().unwrap();
                    root.settings.home_kinds.shown(told).to_vec()
                };
                let check_home = |root: &Root, expected: &[&str]| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let kinds: Vec<_> = live.machines.home_notifications().map(|n| n.kind.as_str()).collect();
                    assert_eq!(kinds, expected);
                    assert_eq!(live.machines.unread(), expected.len());
                };

                // Shown at once, and the next change is made from what is shown.
                root.set_home_kind("permission", true, cx);
                assert_eq!(shown(root), ["done", "permission", "error"]);
                root.set_home_kind("done", false, cx);
                assert_eq!(shown(root), ["permission", "error"]);
                let first: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                let second: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&first["type"], &first["kinds"], &second["kinds"]),
                    (
                        &"homeNotificationKinds.set".into(),
                        &json!(["done", "permission", "error"]),
                        &json!(["permission", "error"])
                    )
                );
                assert_eq!(root.settings.home_kinds.pending.len(), 2);

                // The second refused: gasho-hub's list shows again, and why is said.
                root.ws_event(next_event(), cx);
                assert_eq!(shown(root), ["done", "error"]);
                assert_eq!(
                    root.settings.home_kinds.error.as_ref().map(SharedString::as_str),
                    Some("設定を変更できませんでした: 断りました。")
                );
                root.ws_event(next_event(), cx);
                check_home(root, &["done", "permission", "error"]);
                root.ws_event(next_event(), cx);
                assert!(root.settings.home_kinds.pending.is_empty());

                // The Hub sends an update from another client without a result for this client.
                root.ws_event(next_event(), cx);
                check_home(root, &["permission", "idle"]);
                assert_eq!(shown(root), ["permission", "idle"]);
                root.set_home_kind("error", true, cx);
                assert_eq!(root.settings.home_kinds.error, None);
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["kinds"], json!(["permission", "idle", "error"]));
                assert_eq!(root.notify, desktop);

                // Offline, its switches cannot be turned; a change waiting for its answer goes back.
                root.settings.connection_lost();
                assert_eq!(shown(root), ["permission", "idle"]);
                assert_eq!(
                    root.settings.home_kinds.error.as_ref().map(SharedString::as_str),
                    Some("設定の変更中に接続が切れました。")
                );

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_release_channel_is_switched_on_gasho_hub_and_says_why_it_was_not() {
        use std::{net::TcpListener, sync::mpsc, thread};

        use gasho_gpui::ws;
        use serde_json::Value;

        use super::super::tests::root_for_test;

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..3 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let on = |root: &mut Root, channel: &str| {
                    let Screen::Connected(live) = &mut root.screen else {
                        panic!("expected connected screen");
                    };
                    live.machines.server = Some(
                        serde_json::from_value(serde_json::json!({"version": "1.41.0", "releaseChannel": channel}))
                            .unwrap(),
                    );
                };
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));

                // An older gasho-hub knows no channel: nothing is sent.
                live.machines.server = Some(serde_json::from_value(serde_json::json!({"version": "1.30.0"})).unwrap());
                root.set_release_channel(STABLE, cx);
                assert!(root.settings.channel.pending.is_none());

                // Beta to Stable (asked first, by the switch).
                on(root, BETA);
                root.set_release_channel(BETA, cx);
                assert!(root.settings.channel.pending.is_none(), "it is on Beta already");
                root.set_release_channel(STABLE, cx);
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["type"], &wire["channel"]),
                    (&"server.channel.set".into(), &"stable".into())
                );
                let id = wire["requestId"].as_str().unwrap().to_owned();
                assert_eq!(
                    root.settings.channel.pending.as_ref().map(|p| p.request_id.as_str()),
                    Some(id.as_str())
                );
                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };
                root.settings_result(&id, &ok, cx);
                assert!(root.settings.channel.pending.is_none());
                assert!(root.settings.channel.error.is_none());

                // gasho-hub sends the server again on Stable; back to Beta, which gasho-hub refuses.
                on(root, STABLE);
                root.set_release_channel(BETA, cx);
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["channel"], "beta");
                let refused = CommandResult {
                    ok: false,
                    error: Some("チャネルの指定が正しくありません（beta か stable）。".into()),
                    ..Default::default()
                };
                root.settings_result(wire["requestId"].as_str().unwrap(), &refused, cx);
                assert_eq!(
                    root.settings.channel.error.as_ref().map(SharedString::as_str),
                    Some("設定を変更できませんでした: チャネルの指定が正しくありません（beta か stable）。")
                );

                // Tried again, it goes through; the error goes once it is sent.
                root.set_release_channel(BETA, cx);
                assert!(root.settings.channel.error.is_none());
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["channel"], "beta");
                root.settings.connection_lost();
                assert_eq!(
                    root.settings.channel.error.as_ref().map(SharedString::as_str),
                    Some("設定の変更中に接続が切れました。")
                );

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn beta_is_turned_off_only_once_off_is_chosen_in_a_dialog_of_the_app() {
        use std::{net::TcpListener, sync::mpsc, thread};

        use gasho_gpui::ws;
        use serde_json::Value;

        use super::super::tests::root_for_test;

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                // Everything sent, until the client goes.
                while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                    sent_tx.send(serde_json::from_str::<Value>(&text).unwrap()).unwrap();
                }
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                live.machines.server = Some(
                    serde_json::from_value(serde_json::json!({"version": "1.41.0", "releaseChannel": BETA})).unwrap(),
                );
            });
            root.update(cx, |root, cx| {
                let dialog = |root: &Root| match &root.screen {
                    Screen::Connected(live) => match &live.dialog {
                        Some(super::super::dialogs::Dialog::StableConfirm(d)) => {
                            Some((d.busy.clone(), d.error.clone()))
                        }
                        _ => None,
                    },
                    _ => None,
                };
                // Turning Beta off asks first, in a dialog of the app; 「キャンセル」 closes it, sending nothing.
                root.switch_release_channel(STABLE, cx);
                assert_eq!(dialog(root), Some((None, None)));
                root.close_modal(cx);
                assert_eq!(dialog(root), None);

                // 「Off にする」 says it is switching, and the dialog stays until gasho-hub answers: it cannot be closed.
                root.switch_release_channel(STABLE, cx);
                root.confirm_stable(cx);
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["type"], &wire["channel"]),
                    (&"server.channel.set".into(), &"stable".into())
                );
                let id = wire["requestId"].as_str().unwrap().to_owned();
                assert_eq!(dialog(root), Some((Some(id.clone()), None)));
                root.close_modal(cx);
                assert!(dialog(root).is_some());

                // Refused, it says why in the dialog, and can be tried again; once gasho-hub agrees, it closes.
                let refused = CommandResult {
                    ok: false,
                    error: Some("チャネルを変えられません。".into()),
                    ..Default::default()
                };
                root.dialog_result(&id, &refused, cx);
                assert_eq!(dialog(root), Some((None, Some("チャネルを変えられません。".into()))));
                root.confirm_stable(cx);
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };
                root.dialog_result(wire["requestId"].as_str().unwrap(), &ok, cx);
                assert_eq!(dialog(root), None);

                // Beta is turned on at once.
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.server = Some(
                        serde_json::from_value(serde_json::json!({"version": "1.41.0", "releaseChannel": STABLE}))
                            .unwrap(),
                    );
                }
                root.switch_release_channel(BETA, cx);
                assert_eq!(dialog(root), None);
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["channel"], "beta");

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            server.join().unwrap();
            assert_eq!(sent_rx.try_iter().collect::<Vec<_>>(), Vec::<Value>::new());
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn home_kinds_are_turned_on_and_off_in_the_order_listed_and_summed_up() {
        let kinds = |list: &[&str]| list.iter().map(|&k| k.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            toggled_kinds(&kinds(&["error", "done"]), "permission", true),
            ["done", "permission", "error"]
        );
        assert_eq!(toggled_kinds(&kinds(&["done", "error"]), "done", false), ["error"]);
        assert_eq!(toggled_kinds(&kinds(&["done"]), "done", true), ["done"]);
        assert_eq!(
            home_kinds_summary(&kinds(&["done", "permission", "idle", "error"])),
            "すべて"
        );
        assert_eq!(home_kinds_summary(&[]), "なし");
        assert_eq!(home_kinds_summary(&kinds(&["error", "permission"])), "確認待ち・エラー");
    }

    #[test]
    fn timed_out_model_can_retry_without_disturbing_effort() {
        let mut settings = Settings::default();
        settings.model.pending = Some(pending("model"));
        settings.effort.pending = Some(pending("effort"));

        assert!(settings.timeout("model"));
        assert!(settings.model.pending.is_none());
        assert_eq!(
            settings.model.error.as_ref().map(SharedString::as_str),
            Some("設定の変更がタイムアウトしました。")
        );
        assert!(settings.effort.pending.is_some());

        settings.model.pending = Some(pending("retry"));
        let success = CommandResult {
            ok: true,
            ..Default::default()
        };
        settings.result("model", &success);
        assert!(settings.model.pending.is_some());
        settings.result("retry", &success);
        assert!(settings.model.pending.is_none());
        assert!(settings.model.error.is_none());
        assert!(!settings.timeout("retry"));
    }

    #[test]
    fn disconnect_clears_both_pending_changes() {
        let mut settings = Settings::default();
        settings.model.pending = Some(pending("model"));
        settings.effort.pending = Some(pending("effort"));

        settings.connection_lost();

        for change in [&settings.model, &settings.effort] {
            assert!(change.pending.is_none());
            assert_eq!(
                change.error.as_ref().map(SharedString::as_str),
                Some("設定の変更中に接続が切れました。")
            );
        }
        assert!(!settings.timeout("model"));
        assert!(!settings.timeout("effort"));
    }

    #[test]
    fn codex_model_save_resets_effort_only_after_success_and_shows_rejection() {
        let mut settings = Settings::default();
        settings.codex.pending = Some(PendingChange {
            reset_codex_effort: true,
            ..pending("model")
        });
        let success = CommandResult {
            ok: true,
            ..Default::default()
        };
        let rejection = CommandResult {
            error: Some("モデルまたは Effort の指定が正しくありません。".into()),
            ..Default::default()
        };

        assert!(!settings.result("unrelated", &success));
        assert!(!settings.result("model", &rejection));
        assert!(
            settings
                .codex
                .error
                .as_ref()
                .unwrap()
                .contains(rejection.error.as_ref().unwrap())
        );
        assert!(!settings.result("model", &success));

        settings.codex.pending = Some(PendingChange {
            reset_codex_effort: true,
            ..pending("retry")
        });
        assert!(settings.result("retry", &success));
        assert!(settings.codex.error.is_none());
    }

    #[test]
    fn codex_defaults_use_first_model_by_id_and_its_efforts() {
        let machines: Vec<MachineInfo> = serde_json::from_value(serde_json::json!([
            {"id": "a", "name": "A", "connected": true, "agents": {"codex": {"models": [
                {"id": "first", "name": "First", "efforts": ["low", "high"]}
            ]}}},
            {"id": "b", "name": "B", "connected": true, "agents": {"codex": {"models": [
                {"id": "first", "name": "Duplicate", "efforts": ["xhigh"]},
                {"id": "second", "name": "Second", "efforts": ["low", "ultra"]}
            ]}}}
        ]))
        .unwrap();
        let models = agent_models(&machines, CODEX);

        assert_eq!(
            models.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(),
            ["First", "Second"]
        );
        assert_eq!(agent_efforts(&models, Some("first")), ["low", "high"]);
        assert_eq!(agent_efforts(&models, Some("second")), ["low", "ultra"]);
        assert_eq!(agent_efforts(&models, None), ["low", "high", "ultra"]);
        assert_eq!(agent_efforts(&models, Some("removed")), ["low", "high", "ultra"]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn antigravity_keeps_effort_when_saving_a_model_with_different_choices() {
        use std::{net::TcpListener, sync::mpsc, thread};

        use gasho_gpui::{state::HubToClient, ws};
        use serde_json::{Value, json};

        use super::super::{Route, tests::root_for_test};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..3 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
            });
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = serde_json::from_value(json!([
                    {"id": "m1", "name": "Test", "connected": true, "agents": {"antigravity": {
                        "canLaunch": true, "models": [
                            {"id": "pro", "name": "Pro", "efforts": ["low", "high"]},
                            {"id": "flash", "name": "Flash", "efforts": ["low", "medium"]},
                            {"id": "orchestrator", "name": "Orchestrator", "efforts": []}
                        ]
                    }}}
                ]))
                .unwrap();
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options::default(),
                    move |event| {
                        if event == ws::Event::Connected {
                            let _ = connected_tx.send(());
                        }
                    },
                )
                .unwrap();
                connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));

                let server_update = |model, effort| {
                    let message: HubToClient = serde_json::from_value(json!({
                        "type": "server", "server": {"agentDefaults": {
                            "antigravity": {"model": model, "effort": effort}
                        }}
                    }))
                    .unwrap();
                    ws::Event::Message(message)
                };
                let check_choices = |root: &Root, expected_model, expected_effort, expected_levels: &[&str]| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let saved = &live.machines.server.as_ref().unwrap().agent_defaults.as_ref().unwrap()[ANTIGRAVITY];
                    assert_eq!(saved.model.as_deref(), Some(expected_model));
                    assert_eq!(saved.effort.as_deref(), Some(expected_effort));
                    let models = agent_models(&live.machines.list, ANTIGRAVITY);
                    assert_eq!(agent_efforts(&models, saved.model.as_deref()), expected_levels);
                    assert!(agent_efforts(&models, Some("orchestrator")).is_empty());
                };

                root.go(Route::Settings, cx);
                let watch = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(watch["type"], "transcript.watch");
                root.ws_event(server_update("pro", "high"), cx);
                check_choices(root, "pro", "high", &["low", "high"]);
                for (field, field_name, value, model, effort) in [
                    (AgentDefaultField::Model, "model", "flash", "flash", "high"),
                    (AgentDefaultField::Effort, "effort", "medium", "flash", "medium"),
                ] {
                    root.set_agent_default(ANTIGRAVITY, field, Some(value), cx);
                    let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                    assert_eq!(wire["type"], "agentDefault.set");
                    assert_eq!(wire["agent"], ANTIGRAVITY);
                    assert_eq!(wire["field"], field_name);
                    assert_eq!(wire["value"], value);
                    root.settings_result(
                        wire["requestId"].as_str().unwrap(),
                        &CommandResult {
                            ok: true,
                            ..Default::default()
                        },
                        cx,
                    );
                    assert!(root.settings.antigravity.pending.is_none());
                    assert!(root.settings.codex.pending.is_none());
                    root.ws_event(server_update(model, effort), cx);
                    root.go(Route::Home, cx);
                    root.go(Route::Settings, cx);
                    check_choices(root, model, effort, &["low", "medium"]);
                }

                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn fable_selection_falls_back_when_unavailable() {
        assert_eq!(selected_model(Some("fable"), false), (None, CLAUDE_DEFAULT));
        assert_eq!(selected_model(Some("fable"), true), (Some("fable"), "Fable"));
        assert_eq!(selected_model(Some("sonnet"), false), (Some("sonnet"), "Sonnet"));
        assert_eq!(selected_model(Some("default"), true), (None, CLAUDE_DEFAULT));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod screen_tests {
    use std::path::PathBuf;

    use gpui::{Bounds, Entity, FocusHandle, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::anim::set_motion_reduced;
    use super::super::input::InputEvent;
    use super::super::{Route, SETTINGS_QUERY, parts::window_for_test, tests::root_for_test};
    use super::*;

    /// A working server that can start `agents` besides Claude Code, Codex's and Antigravity's listing `models`.
    fn machine(agents: &[&str], models: &Value) -> Value {
        let agents: serde_json::Map<String, Value> = agents
            .iter()
            .map(|&agent| (agent.to_owned(), json!({"canLaunch": true, "models": models})))
            .collect();
        json!({"id": "m1", "name": "作業用", "connected": true, "agents": agents})
    }

    /// The settings on a page of them all, gasho-hub keeping `server`, its working server `machine`.
    fn screen(app: &mut TestAppContext, server: Value, machine: Value) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.server = Some(serde_json::from_value(server).unwrap());
            live.machines.list = serde_json::from_value(json!([machine])).unwrap();
            root.go(Route::Settings, cx);
            root
        });
        // The sections open at once, to be pressed in.
        cx.update(|_, cx| set_motion_reduced(cx, true));
        cx.simulate_resize(size(px(1280.), px(4000.)));
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
        cx.debug_bounds(selector.to_owned().leak())
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    fn card(section: Section) -> String {
        format!("settings-card-{}", section as usize)
    }

    fn open(root: &Entity<Root>, cx: &mut VisualTestContext, section: Section) {
        root.update(cx, |root, cx| root.toggle_section(section, cx));
        cx.run_until_parked();
    }

    /// The control the keys are at, by its id among the screen's.
    fn focused_stop(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        cx.update(|window, cx| root.read(cx).settings.stops.focused_id(window).map(|id| id.to_string()))
    }

    fn stop(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) -> FocusHandle {
        let id = id.to_owned();
        cx.update(|_, cx| root.read(cx).settings.stops.get(id, cx))
    }

    fn live_of<T>(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&Live) -> T) -> T {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            f(live)
        })
    }

    /// A `gpui.json` with gasho-hub's URL alone, for a test to read what is written into it.
    fn config_path() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "gasho-gpui-settings-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gpui.json");
        std::fs::write(&path, r#"{"server":"http://127.0.0.1:7742"}"#).unwrap();
        path
    }

    // gasho-web's `useDefaultAgent`: the section shows once an agent besides Claude Code can be started somewhere, with
    // Claude Code and those agents to pick from; its description names the one other agent, or says 「選んだエージェント」.
    #[gpui::test]
    fn the_default_agent_offers_antigravity_where_a_working_server_can_start_it(app: &mut TestAppContext) {
        let server = json!({"version": "1.0.0", "defaultAgent": "claude"});
        let (root, cx) = screen(app, server.clone(), machine(&[ANTIGRAVITY], &json!([])));
        at(cx, &card(Section::Agent));
        assert_eq!(
            live_of(&root, cx, |live| default_agent(live).0.map(str::to_owned)),
            Some(CLAUDE.to_owned())
        );
        assert_eq!(live_of(&root, cx, |live| default_agent(live).1), [CLAUDE, ANTIGRAVITY]);
        assert_eq!(
            agent_description(&[CLAUDE, ANTIGRAVITY]),
            "「＋」で起動するエージェントです。どの端末でも同じです。Antigravity を使えない working server では、Claude Code を起動します。"
        );
        assert!(
            agent_description(&[CLAUDE, CODEX, ANTIGRAVITY]).contains("。選んだエージェントを使えない working server")
        );
        for (agents, offered) in [
            (&[CODEX, ANTIGRAVITY][..], Some(vec![CLAUDE, CODEX, ANTIGRAVITY])),
            (&[CODEX], Some(vec![CLAUDE, CODEX])),
            (&[], None),
        ] {
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = serde_json::from_value(json!([machine(agents, &json!([]))])).unwrap();
                cx.notify();
            });
            cx.run_until_parked();
            let (current, listed) = live_of(&root, cx, |live| {
                let (current, listed) = default_agent(live);
                (current.is_some(), listed)
            });
            assert_eq!(current.then_some(listed), offered, "{agents:?}");
            assert_eq!(
                cx.debug_bounds(card(Section::Agent).leak()).is_some(),
                offered.is_some(),
                "{agents:?}"
            );
        }
        // Where none can start it, the default stays among them.
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.server = Some(serde_json::from_value(json!({"defaultAgent": "antigravity"})).unwrap());
            live.machines.list = serde_json::from_value(json!([machine(&[CODEX], &json!([]))])).unwrap();
        });
        assert_eq!(
            live_of(&root, cx, |live| default_agent(live).1),
            [CLAUDE, CODEX, ANTIGRAVITY]
        );
    }

    // `views/settings.tsx`: 既定・Opus・Fable・Sonnet・Haiku with what each is for (`MODELS`); Fable left out where no
    // working server can have it, but for a saved Fable, shown first and not picked.
    #[test]
    fn the_models_are_listed_with_what_they_are_for_and_fable_only_where_it_can_be_had() {
        let labels = |options: &[SelectOption]| -> Vec<(String, bool)> {
            options.iter().map(|o| (o.label.to_string(), o.enabled)).collect()
        };
        let all = [
            (
                "Claude Code の既定（working server の Claude Code の設定のまま）".to_owned(),
                true,
            ),
            ("Opus（複雑な作業にも、普段の作業にも）".to_owned(), true),
            ("Fable（いちばん難しい課題に）".to_owned(), true),
            ("Sonnet（簡単な作業を効率よく）".to_owned(), true),
            ("Haiku（短い質問に、いちばん速く答える）".to_owned(), true),
        ];
        let (options, at, values) = model_options(Some("fable"), true);
        assert_eq!((labels(&options), at), (all.to_vec(), 2));
        assert_eq!(
            values,
            [None, Some("opus"), Some("fable"), Some("sonnet"), Some("haiku")]
        );
        let (options, at, _) = model_options(None, false);
        let without_fable: Vec<_> = all
            .iter()
            .filter(|(label, _)| !label.starts_with("Fable"))
            .cloned()
            .collect();
        assert_eq!((labels(&options), at), (without_fable.clone(), 0));
        let (options, at, values) = model_options(Some("fable"), false);
        let unshown = ("Fable（Pro プランでは使えません）".to_owned(), false);
        assert_eq!(labels(&options), [vec![unshown], without_fable].concat());
        assert_eq!((at, values[0]), (0, None));
        assert_eq!(model_options(Some("sonnet"), false).1, 2);
    }

    // A browser's select: Space opens its list, ↓ and Enter pick the next; closed, ↑ picks the one before at once.
    #[gpui::test]
    fn the_model_is_picked_from_its_field_with_the_keys(app: &mut TestAppContext) {
        let server = json!({"version": "1.0.0", "defaultModel": "opus"});
        let (root, cx) = screen(app, server, machine(&[], &json!([])));
        open(&root, cx, Section::Model);
        let field = stop(&root, cx, "settings-model");
        cx.update(|window, cx| window.focus(&field, cx));
        cx.simulate_keystrokes("space");
        redraw(&root, cx);
        let list = at(cx, "settings-model-list");
        assert!(list.top() >= at(cx, "settings-model-field").bottom(), "under the field");
        for i in 0..5 {
            at(cx, &format!("settings-model-option-{i}"));
        }
        cx.simulate_keystrokes("down enter");
        redraw(&root, cx);
        assert!(
            cx.debug_bounds("settings-model-list").is_none(),
            "closed as one is picked"
        );
        // Not connected, the change is said to fail: it was asked for.
        let failed = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.settings.model.error.clone())
        };
        assert!(failed(&root, cx).is_some_and(|error| error.starts_with("設定を変更できませんでした")));
        root.update(cx, |root, _| root.settings.model.error = None);
        cx.simulate_keystrokes("up");
        redraw(&root, cx);
        assert!(failed(&root, cx).is_some(), "↑ picks the model before at once");
        assert!(
            cx.update(|window, _| field.is_focused(window)),
            "the keys stay in the field"
        );
    }

    // `<input type="range" min={12} max={20} step={1}>` between the steps `A` smaller and larger (`STEP`), which are
    // disabled at the ends.
    #[gpui::test]
    fn the_text_size_moves_by_its_slider_s_keys_and_its_steps(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        open(&root, cx, Section::Text);
        let size = |root: &Entity<Root>, cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.chat_text_size);
        let slider = stop(&root, cx, "chat-text-size");
        cx.update(|window, cx| window.focus(&slider, cx));
        for (key, want) in [
            ("right", 15),
            ("up", 16),
            ("left", 15),
            ("down", 14),
            ("end", 20),
            ("home", 12),
            ("pageup", 13),
        ] {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
            assert_eq!(size(&root, cx), want, "{key}");
        }
        let (smaller, larger, track) = (
            at(cx, "chat-text-smaller"),
            at(cx, "chat-text-larger"),
            at(cx, "chat-text-size"),
        );
        assert_eq!((smaller.size, larger.size), (size_of(36.), size_of(36.)), "`size-9`");
        assert_eq!(track.left(), smaller.right() + px(12.), "`gap-3`");
        assert_eq!(larger.left(), track.right() + px(12.));
        assert_eq!(track.size.height, px(24.), "`h-6`");
        cx.simulate_click(larger.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(size(&root, cx), 14);
        cx.simulate_click(smaller.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(size(&root, cx), 13);
        // The thumb sits a part of the way along, the way the size is between 12 and 20.
        let thumb = at(cx, "chat-text-size-thumb");
        let along = (thumb.center().x - track.left() - px(8.)) / (track.size.width - px(16.));
        assert!((along - 1. / 8.).abs() < 0.01, "{along}");
        root.update(cx, |root, cx| root.set_text_size(CHAT_TEXT_MIN, cx));
        redraw(&root, cx);
        let smaller = stop(&root, cx, "chat-text-smaller");
        let step = at(cx, "chat-text-smaller").center();
        cx.simulate_click(step, gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(size(&root, cx), CHAT_TEXT_MIN, "disabled at the end");
        assert!(
            !cx.update(|window, _| smaller.is_focused(window)),
            "nor are the keys taken to it"
        );
    }

    fn size_of(side: f32) -> gpui::Size<Pixels> {
        size(px(side), px(side))
    }

    // gasho-web's `TranscriptSample`: the request, Read and Edit in one fold, and the answer, drawn as the session screen
    // draws them; its fold opens and closes on its own, not the open session's.
    #[gpui::test]
    fn the_sample_is_a_conversation_drawn_as_a_session_s_with_its_own_folds(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        open(&root, cx, Section::Text);
        let sample = at(cx, "chat-text-sample");
        let fold = at(cx, "tools-line");
        assert!(
            sample.contains(&fold.center()),
            "the tools are in one fold of the sample"
        );
        let entries = root.update(cx, |root, _| root.settings.sample().transcript.entries.len());
        assert_eq!(entries, 4);
        assert_eq!(
            transcript_group::group(&sample_entries()).len(),
            3,
            "the request, the fold, the answer"
        );
        let opened = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |root, _| {
                let sample = root.settings.sample_mut().map(|sample| sample.toggled.len());
                let session = root.detail_mut().map(|session| session.toggled.len());
                (sample, session)
            })
        };
        let before = opened(&root, cx);
        cx.simulate_click(fold.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        let after = opened(&root, cx);
        assert_eq!(after.0, before.0.map(|n| n + 1), "the sample's fold");
        assert_eq!(after.1, before.1, "not the session's");
    }

    // gasho-web's `gasho.settingsOpen`: the sections left open are kept, by their keys, as other settings are saved.
    #[gpui::test]
    fn the_sections_left_open_are_kept_as_settings_are_saved(app: &mut TestAppContext) {
        let path = config_path();
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        root.update(cx, |root, _| root.path = Ok(path.clone()));
        open(&root, cx, Section::Model);
        open(&root, cx, Section::Text);
        let kept = || config::load(&path).unwrap().expect("written");
        assert_eq!(kept().settings_open, ["chat-text", "default-model"]);
        root.update(cx, |root, cx| root.set_text_size(16, cx));
        let saved = kept();
        assert_eq!((saved.chat_text_size, saved.settings_open.len()), (Some(16), 2));
        open(&root, cx, Section::Text);
        assert_eq!(kept().settings_open, ["default-model"]);
        // Opened again, and connected again.
        let mut settings = Settings::opened(&kept().settings_open);
        assert_eq!(settings.open.iter().filter(|&&open| open).count(), 1);
        assert!(settings.open[Section::Model as usize] && settings.drawn[Section::Model as usize]);
        settings.reset();
        assert!(settings.open[Section::Model as usize]);
    }

    // gasho-web's `plugin:<id>`: a plugin's section left open is kept with the others, and opened as it is shown.
    #[test]
    fn a_plugins_section_left_open_is_kept_with_the_others() {
        let keys = [
            "default-model".to_owned(),
            "plugin:just-chat".to_owned(),
            "plugin:github".to_owned(),
        ];
        let mut settings = Settings::opened(&keys);
        assert!(settings.open[Section::Model as usize]);
        assert!(settings.plugin_open.contains("github") && settings.plugin_drawn.contains("just-chat"));
        assert_eq!(
            settings.open_keys(),
            ["default-model", "plugin:github", "plugin:just-chat"]
        );
        settings.reset();
        assert_eq!(
            settings.open_keys(),
            ["default-model", "plugin:github", "plugin:just-chat"]
        );
        settings.show_plugin("theme");
        assert!(settings.plugin_open.contains("theme"));
        assert_eq!(settings.to_plugin.borrow().as_deref(), Some("theme"));
    }

    // gasho-web's `versionRows` and `versionsText`.
    #[gpui::test]
    fn the_versions_are_listed_and_copied_as_gasho_web_s(app: &mut TestAppContext) {
        let server = json!({"version": "1.82.0", "commit": "abc1234", "pluginApi": "1.30"});
        let machines = json!([
            {"id": "m1", "name": "作業用", "connected": true, "daemonVersion": "1.81.0", "pluginApi": "1.30"},
            {"id": "m2", "name": "予備", "connected": false}
        ]);
        let (root, cx) = screen(app, server, machines[0].clone());
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = serde_json::from_value(machines).unwrap();
            let rows = version_rows(live);
            assert_eq!(
                versions_text(&rows),
                format!(
                    "Gasho サーバー（gasho-hub）: 1.82.0（commit abc1234）\n画面のビルド: gasho-gpui {}\n\
                     プラグインの API: 1.30\ngasho-daemon（作業用）: 1.81.0（プラグインの API 1.30）\n\
                     gasho-daemon（予備）: 不明（オフライン）",
                    env!("CARGO_PKG_VERSION")
                )
            );
            // Nothing newer is known of.
            assert!(rows.iter().all(|row| row.newer.is_none()));
        });
    }

    // `views/settings.tsx`: 文字の大きさ → 既定のエージェント → モデル → Effort → Codex → Antigravity → worktree の見出し →
    // ホームに出す通知 → この端末に通知する → Beta を有効にする → バージョン.
    #[gpui::test]
    fn the_sections_are_in_gasho_web_s_order(app: &mut TestAppContext) {
        let server = json!({
            "version": "1.0.0", "defaultAgent": "claude", "headings": [], "homeNotificationKinds": ["done"],
            "agentDefaults": {}, "releaseChannel": "beta"
        });
        let (_, cx) = screen(app, server, machine(&[CODEX, ANTIGRAVITY], &json!([])));
        let order = [
            Section::Text,
            Section::Agent,
            Section::Model,
            Section::Effort,
            Section::Codex,
            Section::Antigravity,
            Section::Headings,
            Section::Home,
            Section::Notify,
            Section::Channel,
            Section::Versions,
        ];
        let tops: Vec<Pixels> = order.iter().map(|&section| at(cx, &card(section)).top()).collect();
        assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    }

    // A browser's Tab: from each section's title to what it holds once it is open, Enter or Space opening it.
    #[gpui::test]
    fn tab_goes_through_the_titles_and_what_the_open_sections_hold(app: &mut TestAppContext) {
        let server = json!({"version": "1.0.0", "defaultAgent": "claude"});
        let (root, cx) = screen(app, server, machine(&[CODEX], &json!([])));
        cx.update(|window, _| window.activate_window());
        let tab = |root: &Entity<Root>, cx: &mut VisualTestContext, key: &str| {
            cx.simulate_keystrokes(key);
            redraw(root, cx);
            focused_stop(root, cx)
        };
        assert_eq!(tab(&root, cx, "tab").as_deref(), Some("chat-text"));
        assert_eq!(tab(&root, cx, "tab").as_deref(), Some("default-agent"));
        assert_eq!(tab(&root, cx, "shift-tab").as_deref(), Some("chat-text"));
        // Opened with Enter, its controls come next: the steps and the slider.
        tab(&root, cx, "enter");
        assert!(root.read_with(cx, |root, _| root.settings.open[Section::Text as usize]));
        for want in [
            "chat-text-smaller",
            "chat-text-size",
            "chat-text-larger",
            "default-agent",
        ] {
            assert_eq!(tab(&root, cx, "tab").as_deref(), Some(want));
        }
        tab(&root, cx, "space");
        for want in [
            &format!("settings-agent-{CLAUDE}")[..],
            &format!("settings-agent-{CODEX}"),
            "default-model",
            "default-effort",
        ] {
            assert_eq!(tab(&root, cx, "tab").as_deref(), Some(want));
        }
        tab(&root, cx, "enter");
        for i in 0..EFFORTS.len() {
            assert_eq!(tab(&root, cx, "tab"), Some(format!("effort-{i}")));
        }
        assert_eq!(tab(&root, cx, "tab").as_deref(), Some("effort-default"));
    }

    // The search field and the heading's fields are among the controls Tab goes through, as a browser's.
    #[gpui::test]
    fn tab_goes_from_the_fields_to_the_controls_beside_them(app: &mut TestAppContext) {
        let server = json!({"version": "1.0.0", "headings": []});
        let (root, cx) = screen(app, server, machine(&[], &json!([])));
        let in_field = |root: &Entity<Root>, cx: &mut VisualTestContext, index: usize| {
            cx.update(|window, cx| root.read(cx).focus(index, cx).is_focused(window))
        };
        let to_field = |root: &Entity<Root>, cx: &mut VisualTestContext, index: usize| {
            cx.update(|window, cx| window.focus(&root.read(cx).focus(index, cx), cx));
        };
        // The field's own Tab, as the window's subscription to it takes it.
        let tab_from = |root: &Entity<Root>, cx: &mut VisualTestContext, index: usize, back: bool| {
            cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.input_event(index, &InputEvent::Tab { back }, window, cx)
                })
            });
            redraw(root, cx);
            focused_stop(root, cx)
        };
        open(&root, cx, Section::Headings);
        to_field(&root, cx, HEADING_NEW);
        assert_eq!(
            tab_from(&root, cx, HEADING_NEW, true).as_deref(),
            Some("worktree-headings")
        );
        cx.simulate_keystrokes("tab");
        redraw(&root, cx);
        assert!(
            in_field(&root, cx, HEADING_NEW),
            "the field comes after the section's title"
        );
        assert_eq!(tab_from(&root, cx, HEADING_NEW, false).as_deref(), Some("push"));

        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.beta = serde_json::from_value(json!({
                "channel": "beta",
                "features": [{
                    "id": SETTINGS_SIDEBAR, "name": "", "description": "", "epic": "4rtofl/Gasho.Epic#320",
                    "status": "trial", "default": true, "on": true, "chosen": false, "enabled": true
                }]
            }))
            .unwrap();
            root.go(Route::Settings, cx);
        });
        redraw(&root, cx);
        to_field(&root, cx, SETTINGS_QUERY);
        assert_eq!(
            tab_from(&root, cx, SETTINGS_QUERY, false).as_deref(),
            Some("settings-category-0"),
            "the sidebar's search, then its categories, as gasho-web's buttons"
        );
        // Enter opens the category the keys are on.
        cx.simulate_keystrokes("tab enter");
        redraw(&root, cx);
        assert_eq!(focused_stop(&root, cx).as_deref(), Some("settings-category-1"));
        assert!(matches!(
            &root.read_with(cx, |root, _| root.settings.nav.category),
            Some(nav::Category::Notify)
        ));
        to_field(&root, cx, SETTINGS_QUERY);
        cx.simulate_keystrokes("tab shift-tab");
        redraw(&root, cx);
        assert!(in_field(&root, cx, SETTINGS_QUERY));
    }

    // gasho-web's `agentDefaultProblems`: why a saved default is not used as it is, in amber with CircleAlert.
    #[gpui::test]
    fn why_an_agent_s_default_is_not_used_is_said_in_amber(app: &mut TestAppContext) {
        let models = json!([
            {"id": "neon", "name": "Neon", "efforts": ["low", "high"]},
            {"id": "flash", "name": "Flash", "efforts": []}
        ]);
        let server = json!({
            "version": "1.0.0",
            "agentDefaults": {"codex": {"model": "gone", "effort": "max"}, "antigravity": {"model": "neon", "effort": "max"}}
        });
        let (root, cx) = screen(app, server, machine(&[CODEX, ANTIGRAVITY], &models));
        open(&root, cx, Section::Codex);
        open(&root, cx, Section::Antigravity);
        for problem in ["codex-problem-0", "codex-problem-1", "antigravity-problem-0"] {
            at(cx, problem);
        }
        assert!(cx.debug_bounds("antigravity-problem-1").is_none());
        let models: Vec<AgentModel> = serde_json::from_value(models).unwrap();
        let models: Vec<&AgentModel> = models.iter().collect();
        let saved = |model: Option<&str>, effort: Option<&str>| AgentDefault {
            model: model.map(str::to_owned),
            effort: effort.map(str::to_owned),
        };
        assert_eq!(
            agent_default_problems(CODEX, &models, Some(&saved(Some("gone"), Some("max")))),
            [
                "既定のモデル「gone」は、どの working server の Codex の一覧にもありません。起動では使わず、Codex の既定のモデルで始めます。",
                "既定の Effort「max」は、Codex のどのモデルでも選べません。起動では使わず、Codex の既定の Effort で始めます。",
            ]
        );
        assert_eq!(
            agent_default_problems(CODEX, &models, Some(&saved(Some("neon"), Some("max")))),
            ["既定の Effort「max」は、Neon では選べません。起動では使わず、Codex の既定の Effort で始めます。"]
        );
        assert_eq!(
            agent_default_problems(ANTIGRAVITY, &models, Some(&saved(Some("flash"), Some("low")))),
            ["Flash には Effort がありません。既定の Effort「low」は使わずに起動します。"]
        );
        let mut more = models.clone();
        let wide: AgentModel = serde_json::from_value(json!({"id": "pro", "name": "Pro", "efforts": ["max"]})).unwrap();
        more.push(&wide);
        assert_eq!(
            agent_default_problems(ANTIGRAVITY, &more, Some(&saved(Some("neon"), Some("max")))),
            ["既定の Effort「max」は、Neon にはありません。起動では、Neon の近い Effort に寄せます。"]
        );
        assert!(agent_default_problems(CODEX, &[], Some(&saved(Some("gone"), None))).is_empty());
    }
}
