// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Settings shared with gasho-hub and the conversation text size for this device.

use crate::ui::theme::{AMBER_400, EMERALD_TEXT, HIGHLIGHT, alpha, rgb};
use crate::ui::touch::ScrollsDown as _;
use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use egpui::{SidebarLook, UnfoldAccordion, UnfoldAccordionItem, UnfoldAccordionVariant};
use gasho_gpui::bulk_update;
use gasho_gpui::config::{self, CHAT_TEXT_DEFAULT, CHAT_TEXT_MAX, CHAT_TEXT_MIN};
use gasho_gpui::i18n;
use gasho_gpui::model;
use gasho_gpui::motion::Spring;
use gasho_gpui::notify;
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::state::{
    ANTIGRAVITY, AgentDefault, AgentDefaultField, AgentModel, CLAUDE, CODEX, CatalogModel, ClientToHub, CommandResult,
    MAX_HEADING_TITLE, MachineAgents as _, MachineInfo, OTHER_AGENTS, QWEN, TranscriptEntry, WorktreeHeading,
    agent_name, result_lost,
};
use gasho_gpui::store::conversation::Conversation;
use gasho_gpui::transcript_group;
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Empty, Entity, FocusHandle, Focusable, FontWeight, KeyDownEvent,
    ScrollHandle, SharedString, Window, div, prelude::*, px,
};

use super::anim::{HoverColors, HoverColorsExt, PressExt, TransitionExt, motion_reduced};
use super::badge::{Tone, badge};
use super::clock::Clock;
use super::composer::EFFORTS;
use super::detail::{Files, chat_scale, render_item};
use super::focus_ring::focus_visible;
use super::fonts::mono_text;
use super::gauge::{GaugeStep, Pick};
use super::icons::icon;
use super::info_tip::info_tip;
use super::input::{InputEvent, Placeholder, TextInput};
use super::range::{OnChange, range};
use super::reading;
use super::scrollbar::{Scrollbars, ScrollbarsExt};
use super::tab_stops::{BUTTON_KEYS, LINK_KEYS, Stops, act, act_on_key_down, pressable};
use super::tabs::animated_tabs;
use super::theme::*;
use super::tooltip;
use super::{Detail, Link, Live, Root, Screen, headings, trial, window_controls};

#[cfg(all(test, target_os = "linux"))]
mod heading_tests;
#[cfg(feature = "canary")]
pub(super) mod island;
#[cfg(feature = "canary")]
pub(super) mod item_look;
mod items;
#[cfg(feature = "canary")]
pub(super) mod language;
#[cfg(feature = "canary")]
pub(super) mod machines;
#[cfg(feature = "canary")]
pub(super) mod modal;
#[cfg(feature = "canary")]
pub(super) mod monitor;
mod nav;
#[cfg(feature = "canary")]
pub(super) mod orchestration;
#[cfg(all(test, target_os = "linux"))]
mod orchestration_tests;
#[cfg(feature = "canary")]
pub(super) mod themes;
mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;
#[cfg(feature = "canary")]
pub(super) mod worker_notices;

pub(super) use nav::Category;
pub(super) use view::{SettingsField, SettingsFields, SettingsView};

/// What the section of a plugin's settings is known by among the sections left open, after it the plugin's id.
const PLUGIN_KEY: &str = "plugin:";
const SETTINGS_TIMEOUT: Duration = Duration::from_secs(20);
/// Where the dialog the settings are in ([`trial::SETTINGS_MODAL`]) is drawn among what is deferred: over the popovers and
/// the bubbles of the screen under it, of the same priority and deferred before it, and under the dialogs and the menus,
/// which open over it.
const PRIORITY: usize = 1;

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
    SidebarItems,
    Qwen,
    CtrlEnterSend,
}

impl Section {
    /// Its icon and title: none for the agents' defaults, whose cards say their own ([`default_agent_switch`],
    /// [`claude_cards`], [`agent_cards`]).
    fn heading(self) -> (Option<&'static str>, SharedString) {
        let (glyph, title) = match self {
            Self::Agent | Self::Model | Self::Effort | Self::Codex | Self::Antigravity | Self::Qwen => {
                return (None, "".into());
            }
            Self::Text => ("type", "settings-text-size"),
            // gasho-web's 「Gasho を開いていないときも」: this app notifies while it runs, as the OS's notifications.
            Self::Notify => ("bell", "settings-notify"),
            Self::Home => ("home", "settings-home-notify"),
            Self::Headings => ("tag", "settings-headings"),
            Self::SidebarItems => ("list", "settings-items"),
            Self::CtrlEnterSend => ("keyboard", "settings-ctrl-enter-send"),
            Self::Versions => ("info", "settings-versions"),
        };
        (Some(glyph), i18n::text(title).into())
    }

    /// What the 「i」 beside its title says, last whether it is of this device alone or the same on every one: nothing of
    /// the versions, nor of what the agents' categories have cards of their own for ([`claude_cards`]).
    fn says(self) -> Option<SharedString> {
        let says = match self {
            Self::Text => return Some(trial::text_size_says()),
            Self::Notify => "settings-notify-description",
            Self::Home => "settings-home-notify-description",
            Self::Headings => "settings-headings-description",
            Self::SidebarItems => "settings-items-description",
            Self::CtrlEnterSend => "settings-ctrl-enter-send-description",
            Self::Agent
            | Self::Model
            | Self::Effort
            | Self::Codex
            | Self::Antigravity
            | Self::Qwen
            | Self::Versions => return None,
        };
        Some(i18n::text(says).into())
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
            self.error = Some(i18n::text_with("settings-not-saved", [("error", error.into())]).into());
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

/// What the settings keep and show ([`SettingsView`]).
#[derive(Default)]
pub(super) struct Settings {
    text_error: Option<SharedString>,
    notify_error: Option<SharedString>,
    /// Why the OS did not show the last desktop notification: none once it shows one.
    pub(super) notify_failed: Option<SharedString>,
    ctrl_enter_send_error: Option<SharedString>,
    /// Why the theme picked could not be kept (theme-setting).
    #[cfg(feature = "canary")]
    theme_error: Option<SharedString>,
    agent: Change,
    model: Change,
    effort: Change,
    codex: Change,
    antigravity: Change,
    qwen: Change,
    headings: HeadingChanges,
    home_kinds: HomeKinds,
    /// The changes of the sidebar's items (the trial feature `sidebar-items`).
    items: items::ItemChanges,
    /// 「オーケストレーション」 and the changes of it (the trial feature orchestration).
    #[cfg(feature = "canary")]
    pub(super) orchestration: orchestration::Orchestration,
    /// The id of the heading whose name is being changed in [`SettingsField::HeadingTitle`].
    pub(super) renaming: Option<String>,
    copied: Option<gpui::Task<()>>,
    /// Where the settings screen is.
    pub(super) nav: nav::Nav,
    /// The list of the models open in 「既定」.
    #[cfg(feature = "canary")]
    picker: Option<modal::Picker>,
    /// The machine whose page is open in 「端末」, by what runs on it.
    #[cfg(feature = "canary")]
    machine: Option<gasho_gpui::trial::machines::Part>,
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
    pub(super) scroll: ScrollHandle,
    /// The default model's cards show Claude Code's other models after 「その他のモデル」.
    models_more: bool,
}

impl Settings {
    /// With the plugins' sections of `keys` open, as they were left, and the rest folded.
    pub(super) fn opened(keys: &[String]) -> Self {
        let plugin_open: HashSet<String> = keys
            .iter()
            .filter_map(|key| key.strip_prefix(PLUGIN_KEY))
            .map(str::to_owned)
            .collect();
        Self {
            plugin_drawn: plugin_open.clone(),
            plugin_open,
            ..Self::default()
        }
    }

    /// The plugins' sections open, by gasho-web's keys, as they are kept for the next run.
    fn open_keys(&self) -> Vec<String> {
        let mut plugins: Vec<&String> = self.plugin_open.iter().collect();
        plugins.sort();
        plugins.into_iter().map(|id| format!("{PLUGIN_KEY}{id}")).collect()
    }

    /// Whether the section of `plugin` is open, and to be scrolled to.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn plugin_shown(&self, plugin: &str) -> bool {
        self.plugin_open.contains(plugin) && self.to_plugin.borrow().as_deref() == Some(plugin)
    }

    /// Opens the section of `plugin` and scrolls to it as the screen is next drawn, in the category 「プラグイン」
    /// (gasho-web's `#/settings/p/<plugin>`).
    pub(super) fn show_plugin(&mut self, plugin: &str) {
        self.plugin_open.insert(plugin.to_owned());
        self.plugin_drawn.insert(plugin.to_owned());
        *self.to_plugin.borrow_mut() = Some(plugin.to_owned());
        self.nav.show(Category::Plugins);
    }

    /// Whether the section of the settings of `plugin` is shown open: folded, it is drawn on with no height.
    pub(super) fn shows_plugin(&self, plugin: &str) -> bool {
        self.category() == Some(Category::Plugins) && self.plugin_open.contains(plugin)
    }

    /// Shows the category 「サイドバー」, at its items (「サイドバーの項目を設定する」 of 「その他のツール」).
    pub(super) fn show_sidebar(&mut self) {
        self.nav.show(Category::Sidebar);
    }

    /// The category picked: none for the list, or the first shown in its place (gasho-web's `#/settings`).
    pub(super) fn category(&self) -> Option<Category> {
        self.nav.category
    }

    /// The conversation the size of its text is seen by.
    fn sample(&self) -> &Detail {
        self.sample.get_or_init(|| {
            let entries = sample_entries();
            let total = entries.len() as u64;
            let mut transcript = gasho_gpui::state::Transcript::new("", "sample");
            transcript.apply_page("", "sample", entries, 0, total, None, false);
            let mut detail = Detail::new("", "sample", false);
            detail.conversation = Conversation::new(transcript);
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

    /// Afresh for another connection, with the plugins' sections open as they are.
    fn reset(&mut self) {
        let plugin_open = std::mem::take(&mut self.plugin_open);
        *self = Self {
            plugin_drawn: plugin_open.clone(),
            plugin_open,
            ..Self::default()
        };
    }

    fn result(&mut self, id: &str, result: &CommandResult) -> bool {
        let unsaid = i18n::text("settings-refused");
        let refused = (!result.ok).then(|| result.error.as_deref().unwrap_or(&unsaid));
        if self.headings.answered(id, refused) || self.items.answered(id, refused) {
            return false;
        }
        #[cfg(feature = "canary")]
        if self.orchestration.answered(id, refused) {
            return false;
        }
        let why = || {
            result
                .error
                .clone()
                .map_or_else(|| i18n::text("common-not-changed").into(), SharedString::from)
        };
        let error = (!result.ok).then(why);
        if self.home_kinds.answered(id, error.clone()) {
            return false;
        }
        self.finish(id, error)
            .is_some_and(|pending| result.ok && pending.reset_codex_effort)
    }

    fn timeout(&mut self, id: &str) -> bool {
        let no_reply = i18n::text("common-no-reply");
        let error = Some(SharedString::from(no_reply.clone()));
        self.headings.answered(id, Some(&i18n::text("settings-no-answer")))
            || self.home_kinds.answered(id, error.clone())
            || self.items.answered(id, Some(&no_reply))
            || self.orchestration_timeout(id)
            || self.finish(id, error).is_some()
    }

    #[cfg(feature = "canary")]
    fn orchestration_timeout(&mut self, id: &str) -> bool {
        self.orchestration.answered(id, Some(&i18n::text("common-no-reply")))
    }

    #[cfg(not(feature = "canary"))]
    fn orchestration_timeout(&mut self, _id: &str) -> bool {
        false
    }

    /// Before the settings are drawn: what is dragged in them follows the pointer again.
    fn sorting_frame(&mut self, window: &mut Window, cx: &App) {
        self.items.sorting_frame(window, cx);
        #[cfg(feature = "canary")]
        self.orchestration
            .sorting_frame(self.stops.focused_id(window), window, cx);
    }

    /// The settings are not drawn: what was dragged in them is let go where it was.
    pub(super) fn not_drawn(&mut self) {
        self.items.sort.cancel();
        #[cfg(feature = "canary")]
        self.orchestration.not_drawn();
    }

    fn finish(&mut self, id: &str, error: Option<SharedString>) -> Option<PendingChange> {
        for change in [
            &mut self.agent,
            &mut self.model,
            &mut self.effort,
            &mut self.codex,
            &mut self.antigravity,
            &mut self.qwen,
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
            &mut self.qwen,
        ] {
            if change.pending.take().is_some() {
                change.error = Some(result_lost().into());
            }
        }
        let headings = &mut self.headings;
        if !headings.pending.is_empty() {
            headings.pending.clear();
            headings.renamed = None;
            headings.error = Some(i18n::text_with("settings-not-saved", [("error", result_lost().into())]).into());
        }
        self.items.connection_lost();
        #[cfg(feature = "canary")]
        self.orchestration.connection_lost();
        let home = &mut self.home_kinds;
        if !home.pending.is_empty() {
            home.pending.clear();
            home.sent = None;
            home.error = Some(result_lost().into());
        }
    }
}

impl Root {
    /// What the settings keep.
    pub(super) fn settings_page<'a>(&self, cx: &'a App) -> &'a Settings {
        &self.settings.read(cx).page
    }

    /// `change` of what the settings keep, which by itself draws nothing again.
    pub(super) fn change_settings<T>(&self, cx: &mut App, change: impl FnOnce(&mut Settings) -> T) -> T {
        self.settings.update(cx, |view, _| change(&mut view.page))
    }

    /// `change` of what only the settings show: they are drawn again, and not the rest of the window's state.
    pub(super) fn update_settings<T>(&self, cx: &mut App, change: impl FnOnce(&mut Settings) -> T) -> T {
        self.settings.update(cx, |view, cx| {
            cx.notify();
            change(&mut view.page)
        })
    }

    /// The settings afresh for another connection, and closed where they are a dialog.
    pub(super) fn settings_reset(&mut self, cx: &mut Context<Self>) {
        self.change_settings(cx, Settings::reset);
        #[cfg(feature = "canary")]
        {
            self.settings_modal = modal::Modal::default();
            self.monitor.update(cx, |monitor, _| monitor.reset());
        }
    }

    fn settings_field(&self, field: SettingsField, cx: &App) -> Entity<TextInput> {
        self.settings.read(cx).fields[field].clone()
    }

    pub(super) fn settings_field_focus(&self, field: SettingsField, cx: &App) -> FocusHandle {
        self.settings.read(cx).fields[field].read(cx).focus_handle(cx)
    }

    pub(super) fn set_settings_field(&self, field: SettingsField, text: &str, cx: &mut App) {
        self.settings_field(field, cx)
            .update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Until a field of the settings is touched, on a device used by touch, the keyboard is not up for it.
    pub(super) fn settings_untouched(&self, cx: &mut App) {
        for field in SettingsField::ALL {
            self.settings_field(field, cx)
                .update(cx, |input, _| input.set_touched(false));
        }
    }

    /// What one of the settings' own fields tells, while it is shown.
    pub(super) fn settings_field_event(
        &mut self,
        field: SettingsField,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.settings_fields(cx).contains(&field) {
            return;
        }
        match (event, field) {
            (InputEvent::Submit, SettingsField::Query) => self.open_found_setting(cx),
            (InputEvent::Submit, SettingsField::HeadingNew) => self.add_heading(cx),
            (InputEvent::Submit, SettingsField::HeadingTitle) => self.submit_heading_title(window, cx),
            // The sidebar lists what is found too, but where the settings list it themselves.
            (InputEvent::Edited, SettingsField::Query) if trial::SETTINGS_MODAL || self.sidebar.narrow => {
                self.update_settings(cx, |_| ());
            }
            (InputEvent::Edited, SettingsField::Query) => cx.notify(),
            (InputEvent::Tab { back }, _) if !self.tab_over_screen(*back, window, cx) => {
                self.tab_among_controls(*back, window, cx);
            }
            _ => {}
        }
    }

    /// Writes what `update` changes into the saved file: the device's token and the other settings stay as they were.
    pub(super) fn save_config(&self, update: impl FnOnce(&mut config::Config)) -> Result<(), String> {
        let path = self.path.as_ref().map_err(Clone::clone)?;
        let mut saved = config::load(path)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| i18n::text("settings-file-missing").into_owned())?;
        update(&mut saved);
        config::save(path, &saved).map_err(|e| e.to_string())
    }

    pub(super) fn set_text_size(&mut self, size: u16, cx: &mut Context<Self>) {
        if self.task.is_some() || self.chat_text_size == size {
            return;
        }
        self.chat_text_size = size;
        let error = self
            .save_config(|saved| saved.chat_text_size = (size != CHAT_TEXT_DEFAULT).then_some(size))
            .err()
            .map(|e| i18n::text_with("settings-text-size-not-saved", [("error", e.into())]).into());
        self.change_settings(cx, |settings| settings.text_error = error);
        cx.notify();
        // The views of the plugins are drawn again only for what is their own.
        cx.refresh_windows();
    }

    fn set_ctrl_enter_send(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.ctrl_enter_send = on;
        let error = self
            .save_config(|saved| saved.ctrl_enter_send = on)
            .err()
            .map(|e| i18n::text_with("settings-ctrl-enter-send-not-saved", [("error", e.into())]).into());
        self.change_settings(cx, |settings| settings.ctrl_enter_send_error = error);
        cx.notify();
    }

    /// Opens or folds the section of `plugin`'s settings, and keeps which are open for the next run.
    fn toggle_plugin_section(&mut self, plugin: &str, cx: &mut Context<Self>) {
        let keys = self.update_settings(cx, |settings| {
            if !settings.plugin_open.remove(plugin) {
                settings.plugin_open.insert(plugin.to_owned());
                settings.plugin_drawn.insert(plugin.to_owned());
            }
            settings.open_keys()
        });
        // Where it cannot be written, it is kept for this run only, as gasho-web's is where storage is blocked.
        let _ = self.save_config(|saved| saved.settings_open = keys);
    }

    /// Turns this device's notifications on or off with the switch beside their title (gasho-web's `toggle`): on, with
    /// the default kinds each time.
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
        #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
        if on {
            self.ask_to_allow_notices(cx);
        }
    }

    fn set_notify(&mut self, change: impl FnOnce(&mut config::Notify), cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        change(&mut self.notify);
        let notify = self.notify.clone();
        let error = self
            .save_config(|saved| saved.notify = Some(notify))
            .err()
            .map(|e| i18n::text_with("settings-notify-not-saved", [("error", e.into())]).into());
        self.change_settings(cx, |settings| settings.notify_error = error);
        cx.notify();
    }

    fn set_default(&mut self, section: Section, value: Option<&str>, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let (change, message): (fn(&mut Settings) -> &mut Change, _) = match section {
            Section::Agent => {
                let Some(agent) = value else {
                    return;
                };
                (
                    |settings| &mut settings.agent,
                    ClientToHub::DefaultAgentSet {
                        request_id: request_id.clone(),
                        agent: agent.to_owned(),
                    },
                )
            }
            Section::Model => (
                |settings| &mut settings.model,
                ClientToHub::DefaultModelSet {
                    request_id: request_id.clone(),
                    model: value.map(str::to_owned),
                },
            ),
            Section::Effort => (
                |settings| &mut settings.effort,
                ClientToHub::DefaultEffortSet {
                    request_id: request_id.clone(),
                    effort: value.map(str::to_owned),
                },
            ),
            _ => return,
        };
        self.settings.update(cx, |view, cx| {
            view.send_change(live, change, request_id, &message, false, cx);
        });
    }

    pub(super) fn settings_result(&mut self, id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if self.update_settings(cx, |settings| settings.result(id, result)) {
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
        // Only Codex needs a reset. Antigravity and Qwen Code adjust unsupported effort levels on launch.
        let reset_codex_effort = match (agent, field, saved_effort) {
            (CODEX, AgentDefaultField::Model, Some(effort)) => {
                resets_effort(&agent_models(&live.machines.list, agent), value, effort)
            }
            _ => false,
        };
        let change: fn(&mut Settings) -> &mut Change = match agent {
            CODEX => |settings| &mut settings.codex,
            QWEN => |settings| &mut settings.qwen,
            _ => |settings| &mut settings.antigravity,
        };
        let message = ClientToHub::AgentDefaultSet {
            request_id: request_id.clone(),
            agent: agent.to_owned(),
            field,
            value: value.map(str::to_owned),
        };
        self.settings.update(cx, |view, cx| {
            view.send_change(live, change, request_id, &message, reset_codex_effort, cx);
        });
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
        self.settings.update(cx, |view, cx| {
            let home = &mut view.page.home_kinds;
            let kinds = toggled_kinds(home.shown(told), kind, on);
            let message = ClientToHub::HomeNotificationKindsSet {
                request_id: request_id.clone(),
                kinds: kinds.clone(),
            };
            home.error = None;
            match live.send(&message) {
                Ok(()) => {
                    home.sent = Some((told.to_vec(), kinds));
                    let timeout = SettingsView::wait(request_id.clone(), cx);
                    home.pending.push((request_id, timeout));
                }
                Err(e) => home.error = Some(e.to_string().into()),
            }
            cx.notify();
        });
    }

    /// Sends a change of the headings, not waiting for the answer to another; whether it was sent.
    fn send_heading(&mut self, message: impl FnOnce(String) -> ClientToHub, cx: &mut Context<Self>) -> bool {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let message = message(request_id.clone());
        self.settings.update(cx, |view, cx| {
            let headings = &mut view.page.headings;
            headings.error = None;
            cx.notify();
            if let Err(e) = live.send(&message) {
                headings.error = Some(i18n::text_with("settings-not-saved", [("error", e.to_string().into())]).into());
                return false;
            }
            let timeout = SettingsView::wait(request_id.clone(), cx);
            headings.pending.push((request_id, timeout));
            true
        })
    }

    fn heading_title_fits(&mut self, title: &str, cx: &mut Context<Self>) -> bool {
        if title.encode_utf16().count() > MAX_HEADING_TITLE {
            let max = i18n::plain(MAX_HEADING_TITLE);
            let error = i18n::text_with("settings-headings-too-long", [("max", max)]).into();
            self.update_settings(cx, |settings| settings.headings.error = Some(error));
            return false;
        }
        true
    }

    /// What is typed in the field `field` of a heading's name: none while the IME is converting it.
    fn heading_typed(&self, field: SettingsField, cx: &App) -> Option<String> {
        let input = self.settings.read(cx).fields[field].read(cx);
        (!input.is_composing()).then(|| trim_heading_title(input.text()).to_owned())
    }

    pub(super) fn add_heading(&mut self, cx: &mut Context<Self>) {
        let Some(title) = self.heading_typed(SettingsField::HeadingNew, cx) else {
            return;
        };
        if title.is_empty() || !self.heading_title_fits(&title, cx) {
            return;
        }
        if self.send_heading(|request_id| ClientToHub::HeadingAdd { request_id, title }, cx) {
            self.set_settings_field(SettingsField::HeadingNew, "", cx);
        }
    }

    /// Puts the field of a heading's name in its place, with its name in it, to be written over (gasho-web's name is
    /// a field from the first). What was typed in another's is kept first, as leaving that field keeps it.
    fn start_heading_rename(&mut self, id: &str, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_page(cx).renaming.as_deref() == Some(id) {
            return;
        }
        self.save_heading_title(cx);
        self.change_settings(cx, |settings| settings.renaming = Some(id.to_owned()));
        self.set_settings_field(SettingsField::HeadingTitle, title, cx);
        window.focus(&self.settings_field_focus(SettingsField::HeadingTitle, cx), cx);
        cx.notify();
    }

    /// Where Tab came to a heading's name, puts its field in its place, all of the name chosen: as a browser's Tab
    /// comes to an `input`.
    pub(super) fn write_heading_tabbed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let settings = self.settings_page(cx);
        let there = |h: &&WorktreeHeading| {
            let stop = settings.stops.get(heading_name_stop(&h.id), cx);
            stop.is_focused(window)
        };
        let heading = headings(live).and_then(|hs| hs.iter().find(there));
        let Some((id, title)) = heading.map(|h| (h.id.clone(), settings.headings.title(h).to_owned())) else {
            return;
        };
        self.start_heading_rename(&id, &title, window, cx);
        self.settings_field(SettingsField::HeadingTitle, cx)
            .update(cx, |field, cx| field.select_all(cx));
    }

    /// The heading being renamed: its id, its name on gasho-hub, and the one it shows. None where it is gone.
    fn heading_renamed(&self, cx: &App) -> Option<(String, String, String)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let settings = self.settings_page(cx);
        let id = settings.renaming.as_ref()?;
        let heading = headings(live)?.iter().find(|h| h.id == *id)?;
        let shown = settings.headings.title(heading).to_owned();
        Some((id.clone(), heading.title.clone(), shown))
    }

    /// Esc in the field of a heading's name: back to the name it has (gasho-web's `setDraft(heading.title)`).
    pub(super) fn revert_heading_title(&mut self, cx: &mut Context<Self>) {
        match self.heading_renamed(cx) {
            Some((_, _, title)) => self.set_settings_field(SettingsField::HeadingTitle, &title, cx),
            None => self.cancel_heading_rename(cx),
        }
    }

    /// Esc in a field of the settings: a heading's name is what it was again, and gasho-web's search box is cleared, or
    /// left once it is empty, the window's keys coming here. Whether one of them has the focus.
    pub(super) fn escape_settings_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let focused = |field| self.settings_field_focus(field, cx).is_focused(window);
        if self.settings_page(cx).renaming.is_some() && focused(SettingsField::HeadingTitle) {
            self.revert_heading_title(cx);
        } else if !focused(SettingsField::Query) {
            return false;
        } else if self.settings.read(cx).fields[SettingsField::Query]
            .read(cx)
            .text()
            .is_empty()
        {
            window.focus(&self.focus, cx);
        } else {
            self.set_settings_field(SettingsField::Query, "", cx);
            cx.notify();
        }
        true
    }

    /// Enter in the field of a heading's name keeps it, and the keys go back to the name, as gasho-web's `blur()`.
    pub(super) fn submit_heading_title(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.settings_page(cx).renaming.clone() else {
            return;
        };
        self.save_heading_title(cx);
        let settings = self.settings_page(cx);
        if settings.renaming.is_none() {
            let name = settings.stops.get(heading_name_stop(&id), cx);
            window.focus(&name, cx);
        }
    }

    pub(super) fn cancel_heading_rename(&mut self, cx: &mut Context<Self>) {
        self.change_settings(cx, |settings| settings.renaming = None);
        // The field may have the keys, which come back to the window as it is drawn.
        cx.notify();
    }

    /// Renames the heading being renamed as typed; an empty name, or the same one, changes nothing.
    pub(super) fn save_heading_title(&mut self, cx: &mut Context<Self>) {
        if self.settings_page(cx).renaming.is_none() {
            return;
        }
        let Some(title) = self.heading_typed(SettingsField::HeadingTitle, cx) else {
            return;
        };
        let Some((id, told, current)) = self.heading_renamed(cx) else {
            return self.cancel_heading_rename(cx);
        };
        // A heading has a name: an empty one is not kept.
        if title.is_empty() || title == current {
            return self.cancel_heading_rename(cx);
        }
        if !self.heading_title_fits(&title, cx) {
            return;
        }
        let renamed = (id.clone(), told, title.clone());
        if self.send_heading(|request_id| ClientToHub::HeadingRename { request_id, id, title }, cx) {
            self.change_settings(cx, |settings| settings.headings.renamed = Some(renamed));
        }
        self.cancel_heading_rename(cx);
    }

    fn move_heading(&mut self, id: &str, delta: i8, cx: &mut Context<Self>) {
        let id = id.to_owned();
        self.send_heading(|request_id| ClientToHub::HeadingMove { request_id, id, delta }, cx);
    }

    fn remove_heading(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.settings_page(cx).renaming.as_deref() == Some(id) {
            self.cancel_heading_rename(cx);
        }
        let id = id.to_owned();
        self.send_heading(|request_id| ClientToHub::HeadingRemove { request_id, id }, cx);
    }

    /// The 端末 screen, at its updates (gasho-web's `go({ name: "devices", section: "updates" })`).
    pub(super) fn open_updates(&mut self, cx: &mut Context<Self>) {
        self.devices.read(cx).page.show_updates();
        trial::open_devices(self, cx);
    }

    fn copy_versions(&mut self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.settings.update(cx, |view, cx| {
            let timer = cx.background_executor().timer(Duration::from_secs(2));
            view.page.copied = Some(cx.spawn(async move |this, cx| {
                timer.await;
                this.update(cx, |this, cx| {
                    this.page.copied = None;
                    cx.notify();
                })
                .ok();
            }));
            cx.notify();
        });
    }
}

/// What the settings screen is drawn from.
pub(super) struct Page<'a> {
    /// What 「端末」 is drawn from, besides the settings, which are not read here.
    #[cfg(feature = "canary")]
    pub(super) root: &'a Root,
    pub(super) live: &'a Live,
    pub(super) size: u16,
    pub(super) notify: &'a config::Notify,
    /// 「Ctrl+Enter で送信する」 as chosen.
    pub(super) ctrl_enter_send: bool,
    /// The header as an island, and whether it is one (header-island).
    #[cfg(feature = "canary")]
    pub(super) island: &'a super::session_header::Island,
    /// The theme picked on this device (theme-setting).
    #[cfg(feature = "canary")]
    pub(super) picked_theme: Option<super::theme::builtin::BuiltinTheme>,
    /// The language set, and the one looked at (display-language).
    #[cfg(feature = "canary")]
    pub(super) language: &'a language::Picker,
    pub(super) settings: &'a Settings,
    pub(super) fields: &'a SettingsFields,
    /// The window is narrower than [`super::sidebar::NARROW`].
    pub(super) narrow: bool,
    /// The width of the screen beside the sidebar.
    pub(super) width: f32,
    pub(super) plugins: &'a super::plugins::Plugins,
    /// Where the sidebar is in the window, which how wide the settings' panel is goes by.
    #[cfg(feature = "canary")]
    pub(super) sidebar: &'a super::SidebarState,
    /// How the sidebar shows, some of which is set here.
    pub(super) sidebar_view: &'a super::sidebar::view::SidebarView,
}

/// The settings, in categories ([`nav`]).
pub(super) fn render(page: &Page, cx: &Context<Root>) -> AnyElement {
    nav::render(page, cx)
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
) -> Scrollbars {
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
        .scroll_down()
        .track_scroll(&settings.scroll)
        .py(px(pad_y))
        .flex()
        .flex_col()
        .gap(px(gap))
        .children(items.into_iter().map(|item| {
            window_controls::page()
                .w_full()
                .max_w(px(768.))
                .mx_auto()
                .px(px(pad_x))
                .child(item)
        }))
        .scrollbars()
        .handle(&settings.scroll)
}

/// The sections of the settings of the category `only`, always open, in the order gasho-web's category has them.
fn sections(page: &Page, only: Category, cx: &Context<Root>) -> Vec<Div> {
    let &Page {
        live,
        size,
        notify,
        settings,
        fields,
        sidebar_view: sidebar,
        ..
    } = page;
    let wanted = |category| only == category;
    let server = live.machines.server.as_ref();

    // The agents' categories have cards of their own (gasho-web's `ClaudeDefaults`, `AgentDefaults`).
    match only {
        Category::Claude => return claude_cards(page, cx),
        Category::Codex => return agent_cards(page, CODEX, cx),
        Category::Antigravity => return agent_cards(page, ANTIGRAVITY, cx),
        Category::Qwen => return agent_cards(page, QWEN, cx),
        Category::Defaults => return trial::default_sections(page, cx),
        Category::Orchestration => return trial::orchestration_cards(page, cx),
        Category::Language => return trial::language_card(page, cx).into_iter().collect(),
        Category::Devices => return trial::machine_sections(page, cx),
        _ => {}
    }
    let mut shown = Vec::new();
    if wanted(Category::General) {
        shown.push(unbodied(
            Section::CtrlEnterSend,
            ctrl_enter_send_switch(page.ctrl_enter_send, settings, cx),
            notes(error(settings.ctrl_enter_send_error.as_ref())),
            settings,
            cx,
        ));
    }
    if wanted(Category::Display) {
        shown.extend(trial::theme_card(page, cx));
        shown.extend(trial::island_card(page, cx));
        shown.push(accordion(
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
                            b.child(
                                div()
                                    .text_color(MUTED_FG())
                                    .child(SharedString::from(i18n::text("settings-text-size-standard"))),
                            )
                        })
                        .flex(),
                )
                .when(size != CHAT_TEXT_DEFAULT, |b| b.child(text_size_reset(settings, cx)))
                .into_any_element(),
            None,
            settings,
            cx,
            || text_size(size, settings, cx).children(error(settings.text_error.as_ref())),
        ));
    }
    if wanted(Category::Sidebar) {
        shown.extend(trial::item_look_card(sidebar, settings, cx));
    }
    // Above the headings, while the trial feature `sidebar-items` is on, gasho-hub's items set or not.
    if wanted(Category::Sidebar) && super::sidebar::items::kept(live).is_some() {
        shown.push(accordion(
            Section::SidebarItems,
            items::reset_action(live, settings, cx),
            None,
            settings,
            cx,
            || items::body(live, settings, cx),
        ));
    }
    // Not shown with an older gasho-hub, which keeps no headings.
    if wanted(Category::Sidebar)
        && let Some(headings) = headings(live)
    {
        shown.push(accordion(
            Section::Headings,
            div()
                .child(if headings.is_empty() {
                    i18n::text("common-none").into()
                } else {
                    i18n::text_with("settings-headings-count", [("count", i18n::plain(headings.len()))])
                })
                .into_any_element(),
            None,
            settings,
            cx,
            || heading_list(headings, fields, settings, cx),
        ));
    }
    if wanted(Category::Notify) {
        let desktop = accordion(
            Section::Notify,
            notify_switch(notify, settings, cx),
            notes(
                notify_problem(notify, settings)
                    .into_iter()
                    .chain(error(settings.notify_error.as_ref())),
            ),
            settings,
            cx,
            || notify_choices(notify, settings, cx),
        );
        // Not shown with an older gasho-hub, which shows them all.
        let online = matches!(live.link, Link::Online);
        let home = server.and_then(|s| s.home_notification_kinds.as_deref()).map(|told| {
            let kinds = settings.home_kinds.shown(told);
            accordion(
                Section::Home,
                div().child(home_kinds_summary(kinds)).into_any_element(),
                notes(error(settings.home_kinds.error.as_ref())),
                settings,
                cx,
                || home_kinds(kinds, online, settings, cx),
            )
        });
        // This device's first (gasho-web's `views/settings-nav.tsx`).
        shown.push(desktop);
        shown.extend(home);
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
        shown.push(versions(live, settings, cx));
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
    let toggle = Rc::new(act(cx, move |this, _, cx| this.toggle_plugin_section(&id, cx)));
    let by_key = toggle.clone();
    let focus = settings.stops.get(key.clone(), cx);
    let body = if drawn {
        let body = super::plugins::settings_body(info, page.live, page.plugins, &settings.stops, cx);
        div().flex().flex_col().child(body).into_any_element()
    } else {
        Empty.into_any_element()
    };
    let item = UnfoldAccordionItem::new(info.id.clone(), info.name().to_owned(), body).focus_handle(&focus);
    let accordion = UnfoldAccordion::new(gpui::ElementId::Name(format!("plugin-fold-{}", info.id).into()))
        .variant(UnfoldAccordionVariant::Section)
        .items([item])
        .open(open.then(|| info.id.clone()))
        .on_toggle(move |_, window, cx| toggle(window, cx))
        .clip_open_content(false)
        // 16px around the title, which reaches 6px beyond it, and around what it holds.
        .metrics(|m| {
            m.trigger_margin = 10.;
            m.content_padding_x = 16.;
            m.content_padding_bottom = 16.;
            m.subtitle_weight = FontWeight::NORMAL;
            m.focus_ring_width = 2.;
            m.focus_ring_offset = 0.;
        })
        .animated(!motion_reduced(cx));
    let section = framed()
        .flex()
        .flex_col()
        .debug_selector(move || key.to_string())
        .child(accordion);
    act_on_key_down(section, &focus, move |window, cx| by_key(window, cx))
}

/// What holds a section: a card, but in the dialog the settings are in, where a line sets it apart from the one before.
fn framed() -> Div {
    if trial::SETTINGS_MODAL {
        return div();
    }
    div()
        .rounded(px(RADIUS_2XL))
        .bg(alpha(SURFACE(), 0x66))
        .border_1()
        .border_color(border())
}

/// A card always open under the heading of its category on the settings screen (gasho-web's `SettingsCard`):
/// `title`, beside which an 「i」 `says` more of it, `action` beside them, `notes` under them, and `body` under it all.
/// `key` names it, its body and its action for the tests.
#[allow(clippy::too_many_arguments)]
fn card(
    key: String,
    title: SharedString,
    says: Option<SharedString>,
    action: Option<AnyElement>,
    notes: Option<Div>,
    body: Option<Div>,
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let title = titled(&key, None, title, says, settings, cx);
    let (card, body_key, action_key) = (
        format!("settings-card-{key}"),
        format!("settings-body-{key}"),
        format!("settings-action-{key}"),
    );
    framed()
        .flex()
        .flex_col()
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
                        .child(title),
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
    let says = if agent == CLAUDE {
        i18n::text("settings-default-agent-claude").into()
    } else {
        i18n::text_with("settings-default-agent-other", [("agent", agent_name(agent).into())])
    };
    let enabled = !(agent == CLAUDE && on) && settings.agent.pending.is_none();
    let to = if on { CLAUDE } else { agent };
    let switch = pressable(
        switch(SharedString::from(format!("default-agent-switch-{agent}")), on, enabled)
            .debug_selector(move || format!("default-agent-switch-{agent}"))
            .tooltip(tooltip::text(i18n::text("settings-default-agent"))),
        &settings.stops.get(format!("default-agent-switch-{agent}"), cx),
        BUTTON_KEYS,
        enabled.then(|| act(cx, move |this, _, cx| this.set_default(Section::Agent, Some(to), cx))),
    );
    Some(card(
        format!("default-agent-{agent}"),
        i18n::text("settings-default-agent").into(),
        Some(says.into()),
        Some(switch),
        notes(error(settings.agent.error.as_ref())),
        None,
        settings,
        cx,
    ))
}

/// A model to pick a default from, as a card (gasho-web's `ModelCard`).
struct ModelCard {
    name: String,
    description: Option<String>,
    disabled: bool,
    /// It is pressed also while it is marked: 「その他のモデル」, which opens and closes.
    toggles: bool,
}

/// How many columns the model cards are laid in on `page` (gasho-web's `grid-cols-[repeat(auto-fill,minmax(min(13rem,
/// 100%),1fr))] gap-2`): as many 208px ones as the card's body has room for, 8px apart.
fn card_columns(page: &Page) -> u16 {
    let padding = if page.narrow { 32. } else { 64. };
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
                    |b| b.border_color(alpha(FOREGROUND(), 0xb3)).bg(HIGHLIGHT()),
                    |b| b.border_color(border()).bg(BACKGROUND()),
                )
                .when(model.disabled, |b| b.cursor_not_allowed())
                .when(!model.disabled && (!on || model.toggles), |b| b.cursor_pointer())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().tw_text_sm().font_weight(FontWeight::MEDIUM).child(model.name))
                        .children(
                            model
                                .description
                                .map(|d| div().tw_text_xs().text_color(MUTED_ON_GRAY()).child(d)),
                        ),
                )
                .child(div().mt(px(2.)).flex_none().size_4().rounded_full().when_else(
                    on,
                    |b| b.border(px(5.)).border_color(FOREGROUND()),
                    |b| b.border(px(1.5)).border_color(NEUTRAL_600()),
                ))
                .hover_colors(if on || model.disabled {
                    HoverColors::default()
                } else {
                    HoverColors::default().border(border(), border_hover())
                });
            if model.disabled {
                return card.opacity(0.5).into_any_element();
            }
            let pick = pick.clone().filter(|_| !on || model.toggles);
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

/// The models of the working servers' Claude Codes (their default accounts' lists, 4rtofl/Gasho.Epic#1159), each
/// once, in the order the first to list it gives: a new session's default model is picked from them. None while none
/// was read, and the five aliases are offered as before.
fn default_catalog(machines: &[MachineInfo]) -> Option<Vec<CatalogModel>> {
    let mut seen = HashSet::new();
    let catalog: Vec<CatalogModel> = machines
        .iter()
        .filter_map(|m| m.model_catalog.as_deref())
        .flatten()
        .filter(|m| seen.insert(m.value.clone()))
        .cloned()
        .collect();
    (!catalog.is_empty()).then_some(catalog)
}

/// What picking a default model's card does.
#[derive(Clone, Debug, PartialEq, Eq)]
enum CardPick {
    /// Sets the default model: none for Claude Code's own default.
    Model(Option<String>),
    /// Opens or closes 「その他のモデル」.
    More,
    /// Nothing: the card is not to be picked.
    Nothing,
}

/// The default model's cards made from Claude Code's list, what picking each does, and the one picked.
struct DefaultModelCards {
    cards: Vec<ModelCard>,
    picks: Vec<CardPick>,
    at: Option<usize>,
}

/// The card of the saved default model `current` while it is not among those offered, not to be picked (gasho-web's
/// `missing`): Fable where only the Pro plan is, or a model no working server's list has.
fn missing_model_card(current: &str) -> ModelCard {
    let (name, why) = match current {
        "fable" => ("Fable", "settings-model-not-on-pro"),
        _ => (current, "settings-model-not-anywhere"),
    };
    ModelCard {
        name: name.into(),
        description: Some(i18n::text(why).into()),
        disabled: true,
        toggles: false,
    }
}

/// The cards of a new session's default model from the working servers' `catalog` ([`model::arrange`]): 既定, the
/// upper rows, and 「その他のモデル」 last, after which the other models are shown where `open`; closed, it names and
/// marks the `current` one where that is among them. A default none of them is comes first, not to be picked.
fn default_model_cards(catalog: &[CatalogModel], current: Option<&str>, open: bool) -> DefaultModelCards {
    let (top, more) = model::arrange(catalog);
    let card = |m: &CatalogModel| ModelCard {
        name: if m.display_name.is_empty() {
            m.value.clone()
        } else {
            m.display_name.clone()
        },
        description: model::catalog_description(m, catalog),
        disabled: false,
        toggles: false,
    };
    let mut list = DefaultModelCards {
        cards: Vec::new(),
        picks: Vec::new(),
        at: None,
    };
    let listed = current.is_none_or(|c| c == "default" || catalog.iter().any(|m| m.value == c));
    if let Some(current) = current.filter(|_| !listed) {
        list.cards.push(missing_model_card(current));
        list.picks.push(CardPick::Nothing);
        list.at = Some(0);
    }
    for m in top {
        if m.value == "default" {
            list.cards.push(ModelCard {
                name: i18n::text("common-default").into(),
                description: Some(as_set_in(CLAUDE)),
                disabled: false,
                toggles: false,
            });
            list.picks.push(CardPick::Model(None));
            if current.is_none_or(|c| c == "default") {
                list.at = Some(list.cards.len() - 1);
            }
            continue;
        }
        if current == Some(m.value.as_str()) {
            list.at = Some(list.cards.len());
        }
        list.cards.push(card(m));
        list.picks.push(CardPick::Model(Some(m.value.clone())));
    }
    if more.is_empty() {
        return list;
    }
    let behind = more.iter().find(|m| Some(m.value.as_str()) == current);
    if !open && behind.is_some() {
        list.at = Some(list.cards.len());
    }
    list.cards.push(ModelCard {
        name: i18n::text("settings-more-models").into(),
        description: behind.filter(|_| !open).map(|m| card(m).name),
        disabled: false,
        toggles: true,
    });
    list.picks.push(CardPick::More);
    if open {
        for m in more {
            if current == Some(m.value.as_str()) {
                list.at = Some(list.cards.len());
            }
            list.cards.push(card(m));
            list.picks.push(CardPick::Model(Some(m.value.clone())));
        }
    }
    list
}

/// The card of the default model, made from the working servers' Claude Code lists (the trial feature
/// [`MODEL_CATALOG`](gasho_gpui::trial::MODEL_CATALOG)).
fn catalog_model_cards(catalog: &[CatalogModel], page: &Page, cx: &Context<Root>) -> Div {
    let settings = page.settings;
    let current = page
        .live
        .machines
        .server
        .as_ref()
        .and_then(|s| s.default_model.as_deref());
    let list = default_model_cards(catalog, current, settings.models_more);
    let picks = list.picks;
    let pending = settings.model.pending.is_some();
    let listener = cx.listener(move |this, &i: &usize, _, cx| match picks.get(i) {
        Some(CardPick::More) => {
            this.update_settings(cx, |settings| settings.models_more = !settings.models_more);
        }
        Some(CardPick::Model(value)) if !pending => this.set_default(Section::Model, value.as_deref(), cx),
        _ => {}
    });
    let pick = Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as PickCard;
    model_cards("claude-model", list.cards, list.at, Some(pick), page, cx)
}

/// The cards of a new session's default model from [`model::MODELS`], where Claude Code's list is not picked from
/// ([`default_model_cards`]): Fable among them where `offers_fable`. A default none of them is comes first
/// ([`missing_model_card`]).
fn alias_model_cards(current: Option<&str>, offers_fable: bool) -> DefaultModelCards {
    let current = current.unwrap_or("default");
    let mut list = DefaultModelCards {
        cards: Vec::new(),
        picks: Vec::new(),
        at: None,
    };
    for m in model::MODELS {
        if m.id == "fable" && !offers_fable {
            continue;
        }
        if m.id == current {
            list.at = Some(list.cards.len());
        }
        let (value, description) = match m.id {
            "default" => (None, as_set_in(CLAUDE)),
            _ => (Some(m.id.to_owned()), m.note().into()),
        };
        list.cards.push(ModelCard {
            name: m.name().into(),
            description: Some(description),
            disabled: false,
            toggles: false,
        });
        list.picks.push(CardPick::Model(value));
    }
    if list.at.is_none() {
        list.cards.insert(0, missing_model_card(current));
        list.picks.insert(0, CardPick::Nothing);
        list.at = Some(0);
    }
    list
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
    let catalog = default_catalog(machines).filter(|_| gasho_gpui::trial::MODEL_CATALOG);
    let offers_fable = offers_fable(machines);
    let has_pro = machines
        .iter()
        .any(|m| m.claude_subscription_type.as_deref() == Some("pro"));
    let current = server.default_model.as_deref();
    let DefaultModelCards { cards, picks, at } = alias_model_cards(current, offers_fable);
    let pick = settings.model.pending.is_none().then(|| {
        let listener = cx.listener(move |this, &i: &usize, _, cx| {
            if let Some(CardPick::Model(value)) = picks.get(i) {
                this.set_default(Section::Model, value.as_deref(), cx)
            }
        });
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as PickCard
    });
    shown.push(card(
        (Section::Model as usize).to_string(),
        i18n::text("common-model").into(),
        Some(i18n::text("settings-claude-model-description").into()),
        None,
        notes(error(settings.model.error.as_ref())),
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(match &catalog {
                    // Claude Code's list says what each account can use.
                    Some(catalog) => catalog_model_cards(catalog, page, cx),
                    None => model_cards("claude-model", cards, at, pick, page, cx),
                })
                .when(has_pro && catalog.is_none(), |b| {
                    b.child(
                        div()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text("settings-no-fable-on-pro")),
                    )
                }),
        ),
        settings,
        cx,
    ));
    let effort = server.default_effort.as_deref();
    let at = EFFORTS.iter().position(|(id, ..)| Some(*id) == effort);
    let steps = EFFORTS.iter().map(|(id, ..)| effort_step(id)).collect();
    let pick = settings.effort.pending.is_none().then(|| {
        Rc::new(cx.listener(|this, &i: &Option<usize>, _, cx| {
            this.set_default(Section::Effort, i.map(|i| EFFORTS[i].0), cx);
        })) as PickOrOwn
    });
    let own = i18n::text("settings-claude-effort-own").into();
    shown.push(card(
        (Section::Effort as usize).to_string(),
        "Effort".into(),
        Some(i18n::text("settings-claude-effort-description").into()),
        None,
        notes(error(settings.effort.error.as_ref())),
        Some(effort_tabs(
            "effort",
            steps,
            at,
            own,
            pick,
            &settings.stops.get("effort-tabs", cx),
        )),
        settings,
        cx,
    ));
    shown
}

/// What the 「i」 beside the default model of `agent` (not Claude Code) says of it and of its effort level.
fn agent_says(agent: &str) -> SharedString {
    let description = if model::adjusts_effort(agent) {
        "settings-agent-model-description-near"
    } else {
        "settings-agent-model-description"
    };
    i18n::text_with(description, [("agent", agent_name(agent).into())]).into()
}

/// An agent's category besides Claude Code's: whether it is the default agent, and the model and effort level its new sessions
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
    let (section, change, id) = match agent {
        CODEX => (Section::Codex, &settings.codex, "codex-model"),
        QWEN => (Section::Qwen, &settings.qwen, "qwen-model"),
        _ => (Section::Antigravity, &settings.antigravity, "antigravity-model"),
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
        name: i18n::text("common-default").into(),
        description: Some(as_set_in(agent)),
        disabled: false,
        toggles: false,
    })
    .chain(unlisted.map(|id| ModelCard {
        name: id.to_owned(),
        description: Some(i18n::text("settings-model-not-listed").into()),
        disabled: false,
        toggles: false,
    }))
    .chain(models.iter().map(|m| ModelCard {
        name: m.name.clone(),
        description: None,
        disabled: false,
        toggles: false,
    }))
    .collect();
    let at = values.iter().position(|value| value.as_deref() == model);
    let pick = change.pending.is_none().then(|| {
        let listener = cx.listener(move |this, &i: &usize, _, cx| {
            this.set_agent_default(agent, AgentDefaultField::Model, values[i].as_deref(), cx);
        });
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as PickCard
    });
    shown.push(card(
        (section as usize).to_string(),
        i18n::text("common-model").into(),
        Some(agent_says(agent)),
        None,
        notes(error(change.error.as_ref())),
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(model_cards(id, cards, at, pick, page, cx).debug_selector(move || format!("{id}-field")))
                .when(models.is_empty(), |b| {
                    b.child(
                        div()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text_with("settings-no-models-yet", [("agent", name.into())])),
                    )
                }),
        ),
        settings,
        cx,
    ));
    if !steps.is_empty() || no_efforts {
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .when(!steps.is_empty(), |b| {
                b.child(
                    agent_effort_picker(agent, &steps, effort, change, &settings.stops, cx)
                        .debug_selector(move || format!("{agent}-effort")),
                )
            })
            .when_some(listed.filter(|_| no_efforts && effort.is_none()), |b, model| {
                b.child(
                    div()
                        .debug_selector(move || format!("{agent}-no-effort"))
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(i18n::text_with(
                            "settings-model-without-effort",
                            [("model", model.name.as_str().into())],
                        )),
                )
            });
        shown.push(card(
            format!("{agent}-effort"),
            "Effort".into(),
            None,
            None,
            None,
            Some(body),
            settings,
            cx,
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

/// The top of the sidebar's content while the settings are open in categories on a wide window: 「戻る」, the title and
/// 「設定を探す」.
pub(super) fn sidebar_top(page: &Page, look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    nav::render_sidebar_top(page, look, cx)
}

/// The categories, as searched for, in the sidebar's list while the settings are open in categories on a wide window.
pub(super) fn sidebar_list(page: &Page, active: &str, look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    nav::render_sidebar_list(page, active, look, cx)
}

/// The id of the sidebar's row of the category shown, which the ground of the open row glides to.
pub(super) fn open_row(page: &Page) -> Option<SharedString> {
    nav::open_row(page)
}

/// Whether the settings' categories take the place of the sidebar's list.
pub(super) fn replaces_list(page: &Page) -> bool {
    !page.narrow && page.live.route == super::Route::Settings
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

/// Whether a working server can start `agent`, so that its defaults are shown.
fn offers(machines: &[MachineInfo], agent: &str) -> bool {
    machines.iter().any(|machine| machine.offers(agent))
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

/// A section of the settings, always open in its category (gasho-web's `SettingsCard`): `action` beside its title and
/// `notes` under its heading.
fn accordion(
    section: Section,
    action: AnyElement,
    notes: Option<Div>,
    settings: &Settings,
    cx: &Context<Root>,
    body_of: impl FnOnce() -> Div,
) -> Div {
    let index = section as usize;
    // Columns, not blocks: in the app, a block gave its body the width of the body's content instead of the card's,
    // so the rows were squeezed or ran out of the card.
    let body = div()
        .flex()
        .flex_col()
        .px_4()
        .pb_4()
        .child(body_of().debug_selector(move || format!("settings-body-{index}")));
    unbodied(section, action, notes, settings, cx).child(body)
}

/// A section of the settings with nothing under its heading and its notes (gasho-web's `SettingsCard` without
/// `children`, whose body is `empty:hidden`).
fn unbodied(section: Section, action: AnyElement, notes: Option<Div>, settings: &Settings, cx: &Context<Root>) -> Div {
    let (glyph, title) = section.heading();
    let key = (section as usize).to_string();
    headed(key, (glyph, title), section.says(), Some(action), notes, settings, cx)
}

/// A card of the settings under its icon and its title, beside which an 「i」 `says` more of it: `action` beside them and
/// `notes` under them. `key` names it and its action for the tests.
fn headed(
    key: String,
    (glyph, title): (Option<&'static str>, SharedString),
    says: Option<SharedString>,
    action: Option<AnyElement>,
    notes: Option<Div>,
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let action_key = format!("settings-action-{key}");
    let title = titled(&key, glyph, title, says, settings, cx);
    framed()
        .flex()
        .flex_col()
        .debug_selector(move || format!("settings-card-{key}"))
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
                .children(action.map(|action| {
                    div()
                        .flex_none()
                        .whitespace_nowrap()
                        .tw_text_sm()
                        .debug_selector(move || action_key)
                        .child(action)
                })),
        )
        .children(notes)
}

/// The title of the card `key`, after its icon, and the 「i」 that `says` more of it.
fn titled(
    key: &str,
    glyph: Option<&'static str>,
    title: SharedString,
    says: Option<SharedString>,
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let tip = says.map(|says| {
        let tip = info_tip(format!("settings-{key}"), &title, says, &settings.stops, cx);
        // The headings', long as it is, in fewer lines.
        if key == (Section::Headings as usize).to_string() {
            tip.max_width(560.)
        } else {
            tip
        }
    });
    let name = format!("settings-title-{key}");
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .children(glyph.map(|glyph| icon(glyph, 16., FOREGROUND()).mr(px(2.))))
        .child(div().min_w_0().debug_selector(move || name).child(title))
        .children(tip)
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
    label: Option<SharedString>,
    title: Option<SharedString>,
    secondary: bool,
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    stop: String,
    settings: &Settings,
    cx: &App,
) -> AnyElement {
    let enabled = act.is_some();
    let (fg, fg_hover) = if secondary {
        (FOREGROUND(), FOREGROUND())
    } else {
        (MUTED_FG(), FOREGROUND())
    };
    let colors = if secondary {
        HoverColors::default()
            .bg(SURFACE(), rgb(if enabled { SURFACE_HOVER() } else { SURFACE() }))
            .border(border(), if enabled { border_hover() } else { border() })
    } else {
        HoverColors::default()
            .bg(
                alpha(SURFACE_HOVER(), 0x00),
                if enabled {
                    SURFACE_HOVER()
                } else {
                    alpha(SURFACE_HOVER(), 0x00)
                },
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

/// The field of a heading's name, which takes no more than its `maxLength` (gasho-web's `HeadingSettingsSection`).
pub(super) fn heading_field(placeholder: impl Into<Placeholder>, cx: &mut Context<TextInput>) -> TextInput {
    TextInput::new(false, "", placeholder, cx)
        .field()
        .tab_stop()
        .max_len(MAX_HEADING_TITLE)
}

/// A heading's name as a field (gasho-web's `FIELD`: `rounded-lg border border-border bg-background px-2.5 py-1.5
/// text-sm`), which a press or Enter puts the field to write it over in place of.
fn heading_name(heading: &WorktreeHeading, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let title = settings.headings.title(heading).to_owned();
    let id = heading.id.clone();
    let stop = settings.stops.get(heading_name_stop(&heading.id), cx);
    let focus = stop.clone();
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
        .bg(BACKGROUND())
        .tw_text_sm()
        .truncate()
        .cursor(gpui::CursorStyle::IBeam)
        .child(title.clone());
    pressable(
        field,
        &stop,
        LINK_KEYS,
        Some(act(cx, move |this, window, cx| {
            let pressed = !focus_visible(&focus, window, cx);
            this.start_heading_rename(&id, &title, window, cx);
            if pressed {
                let at = window.mouse_position();
                let field = this.settings_field(SettingsField::HeadingTitle, cx);
                field.update(cx, |field, _| field.press_once_drawn(at));
            }
        })),
    )
}

/// The headings of 「手で決めた状態」, to add, rename, move up and down and remove, as gasho-web's settings have them
/// (`HeadingSettingsSection`, `components/heading-settings.tsx`).
fn heading_list(headings: &[WorktreeHeading], fields: &SettingsFields, settings: &Settings, cx: &Context<Root>) -> Div {
    let count = headings.len();
    let typed = {
        let input = fields[SettingsField::HeadingNew].read(cx);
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
                    b.child(fields[SettingsField::HeadingTitle].clone())
                } else {
                    b.child(heading_name(heading, settings, cx))
                }
            }))
            .child(heading_button(
                ("heading-up", i),
                "arrow-up",
                None,
                Some(i18n::text("settings-move-up").into()),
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
                Some(i18n::text("settings-move-down").into()),
                false,
                (i + 1 < count).then(|| act(cx, move |this, _, cx| this.move_heading(&down, 1, cx))),
                key("down"),
                settings,
                cx,
            ))
            .child(heading_button(
                ("heading-remove", i),
                "trash-2",
                Some(i18n::text("settings-headings-delete").into()),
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
        .child(if count == 0 {
            div()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(i18n::text("settings-headings-none"))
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
                        .child(fields[SettingsField::HeadingNew].clone()),
                )
                .child(heading_button(
                    "heading-add",
                    "plus",
                    Some(i18n::text("settings-headings-add").into()),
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
    error.map(|e| div().tw_text_xs().text_color(DESTRUCTIVE()).child(e.clone()))
}

/// Why this device's notifications do not show, while they are on, as gasho-web says it (`text-xs text-amber-400`).
fn notify_problem(notify: &config::Notify, settings: &Settings) -> Option<Div> {
    let why = settings.notify_failed.clone().filter(|_| notify.enabled)?;
    Some(
        div()
            .debug_selector(|| "notify-problem".into())
            .tw_text_xs()
            .text_color(rgb(AMBER_400))
            .child(why),
    )
}

/// The switch beside 「この端末に通知する」, which turns this device's notifications on and off folded too
/// (gasho-web's `actions` of `PushSettingsSection`).
fn notify_switch(notify: &config::Notify, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let on = notify.enabled;
    pressable(
        switch("notify-enabled", on, true)
            .debug_selector(|| "notify-enabled".into())
            .tooltip(tooltip::text(i18n::text("settings-notify"))),
        &settings.stops.get("notify-enabled", cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.switch_notify(!on, cx))),
    )
}

/// The switch beside 「Ctrl+Enter で送信する」.
fn ctrl_enter_send_switch(on: bool, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    pressable(
        switch("ctrl-enter-send", on, true)
            .debug_selector(|| "ctrl-enter-send".into())
            .tooltip(tooltip::text(i18n::text("settings-ctrl-enter-send"))),
        &settings.stops.get("ctrl-enter-send", cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.set_ctrl_enter_send(!on, cx))),
    )
}

/// The kinds this device is notified of, each to turn on and off, while it is notified; otherwise what turning it on
/// offers (gasho-web's `PushSettingsSection`).
fn notify_choices(notify: &config::Notify, settings: &Settings, cx: &Context<Root>) -> Div {
    if !notify.enabled {
        return div()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(i18n::text("settings-notify-choose"));
    }
    let kinds = notify::KINDS.iter().enumerate().map(|(index, (kind, label, note))| {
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
    });
    kind_list(kinds.chain(trial::worker_notices(notify, settings, cx)))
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
        .bg(BACKGROUND())
        .children(
            rows.enumerate()
                .map(|(i, row)| div().when(i != 0, |b| b.border_t_1().border_color(border())).child(row)),
        )
}

/// A kind of notification, its name over its note, as a row that turns it on and off with the switch put at its end
/// (gasho-web's `<label className="flex cursor-pointer items-center justify-between gap-3 p-3">` around a `Switch`),
/// which the keys come to. `label` and `note` are the ids of their texts, and `list` and `index` name it for the tests.
#[allow(clippy::too_many_arguments)]
fn kind_row(
    index: usize,
    list: &'static str,
    label: &str,
    note: &str,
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
                .child(div().tw_text_sm().child(i18n::text(label)))
                .child(div().tw_text_xs().text_color(MUTED_FG()).child(i18n::text(note))),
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
    let shown: Vec<Cow<str>> = notify::KINDS
        .iter()
        .filter(|(kind, ..)| kinds.iter().any(|k| k == kind))
        .map(|(_, label, _)| i18n::text(label))
        .collect();
    match shown.len() {
        0 => i18n::text("common-none").into(),
        n if n == notify::KINDS.len() => i18n::text("common-all").into(),
        _ => i18n::dotted(shown),
    }
}

/// A step of the size of the conversation's text, `A` in `glyph` px (`STEP`: `grid size-9 place-items-center rounded-lg
/// border hover:border-border-hover disabled:opacity-40`), with what it does as its tooltip (`title`). Taken to an end,
/// it is disabled, and the keys do not come to it.
fn text_step(
    id: &'static str,
    title: SharedString,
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
            .child(icon("rotate-ccw", 14., FOREGROUND()))
            .child(SharedString::from(i18n::text("settings-text-size-reset"))),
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
                    i18n::text("settings-text-size-smaller").into(),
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
                    i18n::text("settings-text-size-larger").into(),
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
                .bg(BACKGROUND())
                .p_4()
                .child(
                    div()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(SharedString::from(i18n::text("settings-text-size-sample"))),
                )
                .child(sample(settings.sample(), size, cx)),
        )
}

/// A request, the tools Claude used for it (Read and Edit, in one fold, as in a session), and its answer, in bold, a
/// block of code and a list (gasho-web's `SAMPLE`, `views/settings.tsx`).
fn sample_entries() -> Vec<TranscriptEntry> {
    let answer = format!(
        "{}\n\n```ts\nconst valid = EMAIL.test(email.trim());\n```\n\n- {}\n- {}",
        i18n::text("settings-sample-cause"),
        i18n::text("settings-sample-trimmed"),
        i18n::text("settings-sample-tested"),
    );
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
            "blocks": [{ "type": "text", "text": i18n::text("settings-sample-request") }],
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
    let entries = &detail.transcript().entries;
    let files = Files {
        online: false,
        thumbnails: false,
        at_work: false,
        narrow: false,
        wide: false,
        pictures: false,
        window_height: px(0.),
        in_card: false,
        skills: false,
        data_table: false,
        github_refs: false,
        visual_turn: super::detail::VisualTurn::Past,
        turning: false,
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

/// What a new session's default model is called where it is picked from ([`claude_cards`]), as gasho-web's
/// `useDefaultModel`: as it is kept where it is not there. None for Claude Code's own default.
fn default_model_name(machines: &[MachineInfo], current: Option<&str>) -> Option<String> {
    let current = current.filter(|&id| id != "default")?;
    let name = match default_catalog(machines).filter(|_| gasho_gpui::trial::MODEL_CATALOG) {
        Some(catalog) => catalog
            .into_iter()
            .find(|m| m.value == current)
            .map(|m| m.display_name)
            .filter(|name| !name.is_empty()),
        None => model::MODELS
            .into_iter()
            .find(|m| m.id == current && (m.id != "fable" || offers_fable(machines)))
            .map(|m| m.name().into()),
    };
    Some(name.unwrap_or_else(|| current.to_owned()))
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

/// Whether Codex's saved `effort` goes back to the default as its model becomes `model`: only once the working servers
/// list Codex's models, and `model` does not offer it.
fn resets_effort(models: &[&AgentModel], model: Option<&str>, effort: &str) -> bool {
    !models.is_empty() && !agent_efforts(models, model).contains(&effort)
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

/// The effort levels gasho-web knows beside Claude Code's, with their names and the ids of the texts of what they do
/// (`OTHER_EFFORTS`, `components/session-controls.tsx`).
const OTHER_EFFORTS: [(&str, &str, &str); 2] = [
    ("minimal", "Minimal", "settings-effort-minimal-note"),
    ("ultra", "Ultra", "settings-effort-ultra-note"),
];

/// An effort level's name and what it does: as gasho-web names it, or as it is named, saying nothing.
fn agent_effort(effort: &str) -> (Cow<'_, str>, Cow<'static, str>) {
    // Qwen Code's none stops its thinking, as Codex's does: not the English "None".
    if effort == "none" {
        return (
            i18n::text("settings-effort-none"),
            i18n::text("settings-effort-none-note"),
        );
    }
    EFFORTS
        .iter()
        .chain(&OTHER_EFFORTS)
        .find(|(id, ..)| *id == effort)
        .map_or((effort.into(), "".into()), |&(_, name, description)| {
            (name.into(), i18n::text(description))
        })
}

pub(super) fn agent_effort_name(effort: &str) -> Cow<'_, str> {
    agent_effort(effort).0
}

/// The effort level `effort` as a tab.
fn effort_step(effort: &str) -> GaugeStep {
    let (name, description) = agent_effort(effort);
    GaugeStep {
        name: name.into_owned().into(),
        description: description.into(),
    }
}

/// What 「既定」 among the models of `agent` says it does.
fn as_set_in(agent: &str) -> String {
    i18n::text_with("settings-model-own", [("agent", agent_name(agent).into())])
}

/// Why a saved default of `agent` will not be used as it is (gasho-web's `agentDefaultProblems`, `lib/agents.ts`):
/// gasho-daemon starts the session without one the working server's agent does not offer, or, for agents that adjust effort, with a
/// near effort level the model has. Nothing is said while no working server lists the agent's models.
fn agent_default_problems(agent: &str, models: &[&AgentModel], saved: Option<&AgentDefault>) -> Vec<String> {
    let Some(saved) = saved.filter(|_| !models.is_empty()) else {
        return Vec::new();
    };
    let name = agent_name(agent);
    let listed = models.iter().find(|m| Some(m.id.as_str()) == saved.model.as_deref());
    let mut problems = Vec::new();
    if let Some(model) = saved.model.as_deref().filter(|_| listed.is_none()) {
        problems.push(i18n::text_with(
            "settings-default-model-gone",
            [("model", model.into()), ("agent", name.into())],
        ));
    }
    let Some(effort) = saved
        .effort
        .as_deref()
        .filter(|effort| !agent_efforts(models, listed.map(|m| m.id.as_str())).contains(effort))
    else {
        return problems;
    };
    // Antigravity's and Qwen Code's gasho-daemon moves an effort level the model does not have to a near one it has.
    let adjusts = model::adjusts_effort(agent);
    problems.push(match listed {
        Some(model) if adjusts && model.efforts.is_empty() => i18n::text_with(
            "settings-default-effort-without",
            [("model", model.name.as_str().into()), ("effort", effort.into())],
        ),
        Some(model) if adjusts && agent_efforts(models, None).contains(&effort) => i18n::text_with(
            "settings-default-effort-near",
            [("model", model.name.as_str().into()), ("effort", effort.into())],
        ),
        Some(model) => i18n::text_with(
            "settings-default-effort-not-on-model",
            [
                ("model", model.name.as_str().into()),
                ("effort", effort.into()),
                ("agent", name.into()),
            ],
        ),
        None => i18n::text_with(
            "settings-default-effort-not-on-any",
            [("effort", effort.into()), ("agent", name.into())],
        ),
    });
    problems
}

/// What is done with an effort level picked from tabs: a step by its index, or none for `既定`.
type PickOrOwn = Rc<dyn Fn(&Option<usize>, &mut Window, &mut App)>;

/// An effort level picked from tabs, `既定` first, with what the one picked does under them, `own` saying what `既定`
/// does (gasho-web's `EffortTabs`, `views/settings-nav.tsx`). `pick` picks a step, or none for `既定`. The tab picked
/// takes `focus`, and the arrows pick the next or the one before, round the ends, as gasho-web's radios: ← → Home End
/// as the tabs take them, ↑ ↓ here.
fn effort_tabs(
    id: &'static str,
    steps: Vec<GaugeStep>,
    at: Option<usize>,
    own: SharedString,
    pick: Option<PickOrOwn>,
    focus: &FocusHandle,
) -> Div {
    let description = at
        .and_then(|at| steps.get(at))
        .map_or(own, |step| step.description.clone());
    let (count, picked) = (steps.len() + 1, at.map_or(0, |at| at + 1));
    let tabs = std::iter::once(i18n::text("common-default").into())
        .chain(steps.into_iter().map(|step| step.name))
        .collect();
    let pick = pick.map(|pick| {
        Rc::new(move |&i: &usize, window: &mut Window, cx: &mut App| pick(&i.checked_sub(1), window, cx)) as Pick
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .debug_selector(move || format!("{id}-bar"))
                .on_key_down({
                    let pick = pick.clone();
                    move |event: &KeyDownEvent, window, cx| {
                        let next = match event.keystroke.key.as_str() {
                            "down" => (picked + 1) % count,
                            "up" => (picked + count - 1) % count,
                            _ => return,
                        };
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        cx.stop_propagation();
                        if let Some(pick) = &pick {
                            pick(&next, window, cx);
                        }
                    }
                })
                .child(reading::keys_along(animated_tabs(
                    id,
                    tabs,
                    Some(picked),
                    pick,
                    Some(focus),
                ))),
        )
        .child(div().tw_text_xs().text_color(MUTED_FG()).child(description))
}

/// The effort level a new session of `agent` starts with, one of `steps`, from tabs (gasho-web's settings in
/// categories).
fn agent_effort_picker(
    agent: &'static str,
    steps: &[&str],
    effort: Option<&str>,
    change: &Change,
    focus: &Stops,
    cx: &Context<Root>,
) -> Div {
    let at = steps.iter().position(|&id| Some(id) == effort);
    let gauge_steps = steps.iter().map(|id| effort_step(id)).collect();
    let ids: Vec<String> = steps.iter().map(|&id| id.to_owned()).collect();
    let pick = change.pending.is_none().then(|| {
        Rc::new(cx.listener(move |this, &i: &Option<usize>, _, cx| {
            let effort = i.map(|i| ids[i].as_str());
            this.set_agent_default(agent, AgentDefaultField::Effort, effort, cx);
        })) as PickOrOwn
    });
    let own = i18n::text_with("settings-agent-effort-own", [("agent", agent_name(agent).into())]).into();
    let focus = focus.get(format!("{agent}-effort-tabs"), cx);
    effort_tabs("agent-effort", gauge_steps, at, own, pick, &focus)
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
    let unknown = || i18n::text("common-unknown").into_owned();
    let hub_version = server.map(|s| s.version.as_str()).filter(|v| !v.is_empty());
    let hub = VersionRow {
        label: i18n::text("settings-versions-hub").into(),
        value: hub_version.map_or_else(unknown, str::to_owned),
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
        label: i18n::text("settings-versions-build").into(),
        value: format!("gasho-gpui {}", env!("CARGO_PKG_VERSION")),
        details: vec![],
        newer: None,
    };
    let plugin_api = VersionRow {
        label: i18n::text("settings-versions-plugin-api").into(),
        value: server.and_then(|s| s.plugin_api.clone()).unwrap_or_else(unknown),
        details: vec![],
        newer: None,
    };
    [hub, build, plugin_api]
        .into_iter()
        .chain(live.machines.list.iter().map(|m| {
            VersionRow {
                label: i18n::text_with("settings-versions-daemon", [("name", m.name.as_str().into())]),
                value: m.daemon_version.clone().unwrap_or_else(unknown),
                details: m
                    .plugin_api
                    .as_ref()
                    .map(|api| i18n::text_with("settings-versions-plugin-api-of", [("version", api.into())]))
                    .into_iter()
                    .chain((!m.connected).then(|| i18n::text("common-offline").into()))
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
            let version = format!("{}: {}", row.label, row.value);
            if row.details.is_empty() {
                return version;
            }
            let details = i18n::dotted(&row.details);
            i18n::text_with(
                "settings-versions-line",
                [("version", version.into()), ("details", details.into())],
            )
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
                    ("check", "settings-versions-copied", rgb(EMERALD_TEXT))
                } else {
                    ("copy", "settings-versions-copy", FOREGROUND())
                };
                let shown = if copied { along } else { 1. - along };
                label
                    .relative()
                    .top(px(if copied { 0. } else { -6. * along }))
                    .opacity(shown.clamp(0., 1.))
                    .gap(px(6.))
                    .text_color(rgb(color))
                    .child(icon(glyph, 14., rgb(color)))
                    .child(i18n::text(words))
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
fn versions(live: &Live, settings: &Settings, cx: &Context<Root>) -> Div {
    let rows = version_rows(live);
    let copy = copy_button(versions_text(&rows), settings.copied.is_some(), settings, cx);
    accordion(Section::Versions, copy, None, settings, cx, || {
        div()
            .flex()
            .flex_col()
            .rounded(px(RADIUS_XL))
            .bg(BACKGROUND())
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
                                    .text_color(alpha(FOREGROUND(), 0xcc))
                                    .child(mono_text(row.value)),
                            )
                            .children(
                                row.details
                                    .into_iter()
                                    .map(|d| div().tw_text_xs().text_color(MUTED_FG()).child(d)),
                            ),
                    )
                    .children(row.newer.map(|(version, updatable)| {
                        let (tone, words) = if updatable {
                            (Tone::Success, "settings-versions-update")
                        } else {
                            (Tone::Neutral, "settings-versions-newer")
                        };
                        pressable(
                            div()
                                .id(("version-newer", i))
                                .debug_selector(move || format!("version-newer-{i}"))
                                .flex_none()
                                .rounded_full()
                                .cursor_pointer()
                                .tooltip(tooltip::text(i18n::text("settings-versions-open-updates")))
                                .child(badge(
                                    ("version-newer-badge", i),
                                    tone,
                                    Some(Ping::Still),
                                    i18n::text_with(words, [("version", version.into())]).into(),
                                    None,
                                )),
                            &settings.stops.get(format!("version-newer-{i}"), cx),
                            BUTTON_KEYS,
                            Some(act(cx, |this, _, cx| this.open_updates(cx))),
                        )
                    }))
            }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The model cards' names, the one picked with a "*".
    fn card_names(list: &DefaultModelCards) -> Vec<String> {
        list.cards
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if list.at == Some(i) {
                    format!("{}*", c.name)
                } else {
                    c.name.clone()
                }
            })
            .collect()
    }

    fn catalog_machine(id: &str, catalog: serde_json::Value) -> MachineInfo {
        serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "connected": true, "modelCatalog": catalog
        }))
        .expect("a machine")
    }

    // gasho-web's `missing` of `ClaudeDefaults`: a default saved that is not offered comes first, picked, by its name and
    // why it is not to be picked: Fable where only the Pro plan is, any other for being in no working server's list.
    #[test]
    fn a_default_model_not_offered_is_named_with_why_before_the_aliases() {
        let first = |list: &DefaultModelCards| {
            let card = &list.cards[0];
            (card.description.clone(), card.disabled, list.picks[0].clone())
        };
        let list = alias_model_cards(Some("claude-opus-4-1"), true);
        assert_eq!(
            card_names(&list),
            ["claude-opus-4-1*", "既定", "Opus", "Fable", "Sonnet", "Haiku"]
        );
        let none_has_it = "どの working server の一覧にもありません";
        assert_eq!(first(&list), (Some(none_has_it.into()), true, CardPick::Nothing));
        assert_eq!(
            list.picks[1..3],
            [CardPick::Model(None), CardPick::Model(Some("opus".into()))]
        );

        let list = alias_model_cards(Some("fable"), false);
        assert_eq!(card_names(&list), ["Fable*", "既定", "Opus", "Sonnet", "Haiku"]);
        let on_pro = "Pro プランでは使えません";
        assert_eq!(first(&list), (Some(on_pro.into()), true, CardPick::Nothing));

        // Those offered are marked where they are, and Claude Code's own is 既定.
        for (saved, names) in [
            (Some("fable"), ["既定", "Opus", "Fable*", "Sonnet", "Haiku"]),
            (Some("sonnet"), ["既定", "Opus", "Fable", "Sonnet*", "Haiku"]),
            (Some("default"), ["既定*", "Opus", "Fable", "Sonnet", "Haiku"]),
            (None, ["既定*", "Opus", "Fable", "Sonnet", "Haiku"]),
        ] {
            assert_eq!(card_names(&alias_model_cards(saved, true)), names, "{saved:?}");
        }
    }

    // 4rtofl/Gasho.GPUI#769's 7: the message box's lists say no more what a model or an effort level is; the settings'
    // 「既定のモデル」 and 「既定の Effort」 still do, 「既定」 among them.
    #[test]
    fn the_default_model_and_effort_still_say_what_each_is() {
        let list = alias_model_cards(None, true);
        let said: Vec<_> = list
            .cards
            .iter()
            .map(|c| (c.name.as_str(), c.description.as_deref()))
            .collect();
        assert_eq!(
            said,
            [
                ("既定", Some("working server の Claude Code の設定のまま")),
                ("Opus", Some("複雑な作業にも、普段の作業にも")),
                ("Fable", Some("いちばん難しい課題に")),
                ("Sonnet", Some("簡単な作業を効率よく")),
                ("Haiku", Some("短い質問に、いちばん速く答える")),
            ]
        );
        let efforts: Vec<_> = EFFORTS.iter().map(|(id, ..)| agent_effort(id)).collect();
        let efforts: Vec<_> = efforts.iter().map(|(name, note)| (&**name, &**note)).collect();
        assert_eq!(
            efforts,
            [
                ("Low", "速さを優先する"),
                ("Medium", "標準"),
                ("High", "じっくり考える"),
                ("xHigh", "さらにじっくり考える"),
                ("Max", "いちばんじっくり考える"),
            ]
        );
    }

    // 「設定の既定のモデルの一覧を、それから作る」: the working servers' lists, the first one's order, with Mythos 5.2
    // among the upper cards and 「その他のモデル」 as the last, which opens the others after it.
    #[test]
    fn with_the_catalog_the_default_model_is_picked_from_it_and_the_other_models_open_from_the_last_card() {
        let first = catalog_machine(
            "m1",
            serde_json::json!([
                {"value": "default", "displayName": "Default (recommended)"},
                {"value": "opus", "displayName": "Opus 5.5", "description": "Most capable"},
                {"value": "claude-opus-4-8", "displayName": "Opus 4.8", "overflow": true},
                {"value": "claude-mythos-5-2", "displayName": "Mythos 5.2", "overflow": true}
            ]),
        );
        let second = catalog_machine(
            "m2",
            serde_json::json!([
                {"value": "default", "displayName": "Default (recommended)"},
                {"value": "sonnet", "displayName": "Sonnet 5.5"},
                {"value": "claude-opus-4-7", "displayName": "Opus 4.7", "overflow": true}
            ]),
        );
        let machines = vec![first, second];
        let catalog = default_catalog(&machines).expect("the working servers' lists");
        let list = default_model_cards(&catalog, None, false);
        assert_eq!(
            card_names(&list),
            ["既定*", "Opus 5.5", "Sonnet 5.5", "Mythos 5.2", "その他のモデル"]
        );
        assert_eq!(
            list.cards[0].description.as_deref(),
            Some("working server の Claude Code の設定のまま")
        );
        assert_eq!(
            list.cards[1].description.as_deref(),
            Some("複雑な作業にも、普段の作業にも"),
            "an alias, in Gasho's words"
        );
        assert_eq!(
            list.picks,
            [
                CardPick::Model(None),
                CardPick::Model(Some("opus".into())),
                CardPick::Model(Some("sonnet".into())),
                CardPick::Model(Some("claude-mythos-5-2".into())),
                CardPick::More,
            ]
        );
        // Opened: the other models after it.
        let list = default_model_cards(&catalog, Some("claude-opus-4-7"), true);
        assert_eq!(
            card_names(&list),
            [
                "既定",
                "Opus 5.5",
                "Sonnet 5.5",
                "Mythos 5.2",
                "その他のモデル",
                "Opus 4.8",
                "Opus 4.7*"
            ]
        );
        assert_eq!(list.picks[6], CardPick::Model(Some("claude-opus-4-7".into())));
        // Closed with one of them picked: the last card names it, marked.
        let list = default_model_cards(&catalog, Some("claude-opus-4-7"), false);
        assert_eq!(card_names(&list)[4], "その他のモデル*");
        assert_eq!(list.cards[4].description.as_deref(), Some("Opus 4.7"));
        // A default no list has: shown first, not to be picked.
        let list = default_model_cards(&catalog, Some("claude-gone-1"), false);
        assert_eq!(card_names(&list)[0], "claude-gone-1*");
        assert!(list.cards[0].disabled);
        assert_eq!(
            list.cards[0].description.as_deref(),
            Some("どの working server の一覧にもありません")
        );
        assert_eq!(list.picks[0], CardPick::Nothing);
        // Fable is in no list where only the Pro plan is: named so, with why (gasho-web's `missing`).
        let list = default_model_cards(&catalog, Some("fable"), false);
        assert_eq!(card_names(&list)[0], "Fable*");
        assert_eq!(list.cards[0].description.as_deref(), Some("Pro プランでは使えません"));
        assert!(list.cards[0].disabled);
    }

    // 「届いていないとき・Beta が off のときは今の形のまま」: no list read, the five as before.
    #[test]
    fn without_a_catalog_the_default_model_is_one_of_the_five() {
        let old: MachineInfo =
            serde_json::from_value(serde_json::json!({"id": "m1", "name": "m1", "connected": true})).unwrap();
        assert_eq!(default_catalog(&[old]), None);
        assert_eq!(default_catalog(&[]), None);
    }

    fn pending(request_id: &str) -> PendingChange {
        PendingChange {
            request_id: request_id.into(),
            reset_codex_effort: false,
            _timeout: gpui::Task::ready(()),
        }
    }

    // gasho-web's `HomeNotificationsSection`: the kinds count for the bells of the sidebar and the tabs too. Where it
    // says every browser, this app says every device, as its other sections do.
    #[test]
    fn the_home_notifications_say_they_ring_the_bells_of_the_sidebar_and_the_tabs() {
        assert_eq!(
            Section::Home.says().as_deref(),
            Some(concat!(
                "ホームの通知の一覧と「ホーム」の横の数、サイドバーとタブのベルに出す種類です。",
                "オフにした種類の通知も残り、この端末に届く通知は「この端末に通知する」で決めます。どの端末でも同じです。"
            ))
        );
    }

    // 4rtofl/Gasho.Epic#1754: in place of the badges, each says last where it is kept, once.
    #[test]
    fn what_is_said_of_a_section_ends_with_where_it_is_kept() {
        const EVERY: &str = "どの端末でも同じです。";
        const THIS: &str = "この端末だけの設定です。";
        for (section, kept) in [
            (Section::Text, THIS),
            (Section::Notify, THIS),
            (Section::CtrlEnterSend, THIS),
            (Section::Home, EVERY),
            (Section::Headings, EVERY),
            (Section::SidebarItems, EVERY),
        ] {
            let says = section.says().expect("it has something to say");
            assert!(says.ends_with(kept), "{says}");
            assert_eq!(says.matches(EVERY).count() + says.matches(THIS).count(), 1, "{says}");
        }
        assert_eq!(Section::Versions.says(), None);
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
                    &root.connection.connected_for_test().device,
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
                    assert_eq!(root.settings_page(cx).headings.pending.len(), 1);
                    root.settings_result(wire["requestId"].as_str().unwrap(), &ok, cx);
                    assert!(root.settings_page(cx).headings.pending.is_empty());
                    wire
                };

                let title_at_limit = "😀".repeat(MAX_HEADING_TITLE / 2);
                let title_over_limit = format!("{title_at_limit}あ");
                root.set_settings_field(SettingsField::HeadingNew, &title_over_limit, cx);
                root.add_heading(cx);
                assert!(root.settings_page(cx).headings.pending.is_empty());
                assert_eq!(
                    root.settings_page(cx).headings.error.as_ref().map(SharedString::as_str),
                    Some("見出しの名前は 80 文字までです。")
                );

                root.set_settings_field(SettingsField::HeadingNew, &format!("\u{feff}{title_at_limit}　"), cx);
                root.add_heading(cx);
                let wire = next(root, cx);
                assert_eq!(
                    (&wire["type"], &wire["title"]),
                    (&"heading.add".into(), &title_at_limit.into())
                );
                assert_eq!(root.settings_field(SettingsField::HeadingNew, cx).read(cx).text(), "");
                assert_eq!(root.settings_page(cx).headings.error, None);

                // The same name, or none, changes nothing.
                root.change_settings(cx, |settings| settings.renaming = Some("h1".into()));
                root.set_settings_field(SettingsField::HeadingTitle, "進行中", cx);
                root.save_heading_title(cx);
                assert!(
                    root.settings_page(cx).renaming.is_none() && root.settings_page(cx).headings.pending.is_empty()
                );
                root.change_settings(cx, |settings| settings.renaming = Some("h1".into()));
                root.set_settings_field(SettingsField::HeadingTitle, &title_over_limit, cx);
                root.save_heading_title(cx);
                assert_eq!(root.settings_page(cx).renaming.as_deref(), Some("h1"));
                assert!(root.settings_page(cx).headings.pending.is_empty());
                root.set_settings_field(SettingsField::HeadingTitle, " 作業中 ", cx);
                root.save_heading_title(cx);
                let wire = next(root, cx);
                assert_eq!(
                    (&wire["type"], &wire["id"], &wire["title"]),
                    (&"heading.rename".into(), &"h1".into(), &"作業中".into())
                );
                assert!(root.settings_page(cx).renaming.is_none());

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
                    &root.connection.connected_for_test().device,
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
                let shown = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let told = live.machines.server.as_ref().unwrap().home_notification_kinds.as_deref().unwrap();
                    root.settings_page(cx).home_kinds.shown(told).to_vec()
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
                assert_eq!(shown(root, cx), ["done", "permission", "error"]);
                root.set_home_kind("done", false, cx);
                assert_eq!(shown(root, cx), ["permission", "error"]);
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
                assert_eq!(root.settings_page(cx).home_kinds.pending.len(), 2);

                // The second refused: gasho-hub's list shows again, and why is said.
                root.ws_event(next_event(), cx);
                assert_eq!(shown(root, cx), ["done", "error"]);
                assert_eq!(
                    root.settings_page(cx).home_kinds.error.as_ref().map(SharedString::as_str),
                    Some("断りました。")
                );
                root.ws_event(next_event(), cx);
                check_home(root, &["done", "permission", "error"]);
                root.ws_event(next_event(), cx);
                assert!(root.settings_page(cx).home_kinds.pending.is_empty());

                // The Hub sends an update from another client without a result for this client.
                root.ws_event(next_event(), cx);
                check_home(root, &["permission", "idle"]);
                assert_eq!(shown(root, cx), ["permission", "idle"]);
                root.set_home_kind("error", true, cx);
                assert_eq!(root.settings_page(cx).home_kinds.error, None);
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["kinds"], json!(["permission", "idle", "error"]));
                assert_eq!(root.notify, desktop);

                // Offline, its switches cannot be turned; a change waiting for its answer goes back.
                root.change_settings(cx, |settings| settings.connection_lost());
                assert_eq!(shown(root, cx), ["permission", "idle"]);
                assert_eq!(
                    root.settings_page(cx).home_kinds.error.as_ref().map(SharedString::as_str),
                    Some(&*result_lost())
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
            Some("応答がありませんでした。")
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

    // gasho-web's settings: why gasho-hub refused as it says it, else 「変えられませんでした。」, with nothing before it.
    #[test]
    fn a_change_refused_says_why_as_gasho_hub_does_or_that_it_was_not_made() {
        let refused = |error: Option<&str>| {
            let mut settings = Settings::default();
            settings.model.pending = Some(pending("model"));
            settings.result(
                "model",
                &CommandResult {
                    error: error.map(str::to_owned),
                    ..Default::default()
                },
            );
            settings.model.error.map(|error| error.to_string())
        };
        assert_eq!(refused(Some("断りました。")).as_deref(), Some("断りました。"));
        assert_eq!(refused(None).as_deref(), Some("変えられませんでした。"));
    }

    // Not sent, it says why, with nothing before it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_change_not_sent_says_only_why() {
        use super::super::tests::root_for_test;

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("connected")
                };
                live.machines.server = Some(gasho_gpui::state::ServerInfo {
                    home_notification_kinds: Some(vec!["done".into()]),
                    ..Default::default()
                });
                root.set_home_kind("permission", true, cx);
                assert_eq!(
                    root.settings_page(cx)
                        .home_kinds
                        .error
                        .as_ref()
                        .map(SharedString::as_str),
                    Some(&*gasho_gpui::state::not_connected())
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn disconnect_clears_both_pending_changes() {
        let mut settings = Settings::default();
        settings.model.pending = Some(pending("model"));
        settings.effort.pending = Some(pending("effort"));

        settings.connection_lost();

        for change in [&settings.model, &settings.effort] {
            assert!(change.pending.is_none());
            assert_eq!(change.error.as_ref().map(SharedString::as_str), Some(&*result_lost()));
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

    // 4rtofl/Gasho.Epic#451: Codex's saved effort goes back to the default as its model changes only when the new model
    // does not offer it, and not while no working server lists Codex's models.
    #[test]
    fn codex_s_effort_goes_back_to_the_default_only_where_the_new_model_does_not_offer_it() {
        let models: Vec<AgentModel> = serde_json::from_value(serde_json::json!([
            {"id": "first", "name": "First", "efforts": ["low", "high"]},
            {"id": "second", "name": "Second", "efforts": ["low", "ultra"]}
        ]))
        .unwrap();
        let models: Vec<&AgentModel> = models.iter().collect();

        assert!(resets_effort(&models, Some("second"), "high"), "Second has no high");
        assert!(!resets_effort(&models, Some("second"), "ultra"));
        assert!(!resets_effort(&models, Some("first"), "high"));
        // The default model, or one no longer listed: the levels of every model.
        assert!(!resets_effort(&models, None, "ultra"));
        assert!(resets_effort(&models, Some("removed"), "max"));
        assert!(!resets_effort(&[], Some("second"), "high"), "no models listed");
    }

    // 4rtofl/Gasho.Epic#524: through the change shared with Antigravity, Codex's saved effort goes back to None once
    // the model it moves to does not offer it, and stays where it does.
    #[cfg(target_os = "linux")]
    #[test]
    fn codex_puts_its_effort_back_to_none_when_saving_a_model_without_it() {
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
                for _ in 0..5 {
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
                    {"id": "m1", "name": "Test", "connected": true, "agents": {"codex": {
                        "canLaunch": true, "models": [
                            {"id": "first", "name": "First", "efforts": ["low", "high"]},
                            {"id": "second", "name": "Second", "efforts": ["low", "ultra"]}
                        ]
                    }}}
                ]))
                .unwrap();
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &root.connection.connected_for_test().device,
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

                let server_update = |model: &str, effort: Option<&str>| {
                    let message: HubToClient = serde_json::from_value(json!({
                        "type": "server", "server": {"agentDefaults": {
                            "codex": {"model": model, "effort": effort}
                        }}
                    }))
                    .unwrap();
                    ws::Event::Message(message)
                };
                let next = || sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                let sent = |wire: &Value, field: &str, value: Value| {
                    assert_eq!(wire["type"], "agentDefault.set");
                    assert_eq!(wire["agent"], CODEX);
                    assert_eq!(wire["field"], field);
                    assert_eq!(wire["value"], value);
                    wire["requestId"].as_str().unwrap().to_owned()
                };
                let ok = CommandResult {
                    ok: true,
                    ..Default::default()
                };

                // From the home: Gasho Canary's settings leave the session they are opened from shown behind them.
                root.go(Route::Home, cx);
                root.go(Route::Settings, cx);
                assert_eq!(next()["type"], "transcript.watch");

                // First's high is not Second's: once the model is saved, the effort is set back to None.
                root.ws_event(server_update("first", Some("high")), cx);
                root.set_agent_default(CODEX, AgentDefaultField::Model, Some("second"), cx);
                let model = sent(&next(), "model", json!("second"));
                root.settings_result(&model, &ok, cx);
                let effort = sent(&next(), "effort", Value::Null);
                assert!(
                    root.settings_page(cx).codex.pending.is_some(),
                    "the effort is being put back"
                );
                root.settings_result(&effort, &ok, cx);
                assert!(root.settings_page(cx).codex.pending.is_none());

                // Second's low is First's too: it stays, and the next change sent is the one asked for.
                root.ws_event(server_update("second", Some("low")), cx);
                root.set_agent_default(CODEX, AgentDefaultField::Model, Some("first"), cx);
                let model = sent(&next(), "model", json!("first"));
                root.settings_result(&model, &ok, cx);
                assert!(root.settings_page(cx).codex.pending.is_none(), "nothing more is sent");
                root.set_agent_default(CODEX, AgentDefaultField::Effort, Some("high"), cx);
                sent(&next(), "effort", json!("high"));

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
                    &root.connection.connected_for_test().device,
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

                // From the home: Gasho Canary's settings leave the session they are opened from shown behind them.
                root.go(Route::Home, cx);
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
                    assert!(root.settings_page(cx).antigravity.pending.is_none());
                    assert!(root.settings_page(cx).codex.pending.is_none());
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
}

#[cfg(all(test, target_os = "linux"))]
mod screen_tests {
    use std::path::PathBuf;

    use gpui::{Bounds, Entity, FocusHandle, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::anim::set_motion_reduced;
    use super::super::input::InputEvent;
    use super::super::tab_stops::reveal;
    use super::super::{Route, parts::window_for_test, tests::root_for_test};
    use super::*;

    /// A working server that can start `agents` besides Claude Code, Codex's and Antigravity's listing `models`.
    pub(super) fn machine(agents: &[&str], models: &Value) -> Value {
        let agents: serde_json::Map<String, Value> = agents
            .iter()
            .map(|&agent| (agent.to_owned(), json!({"canLaunch": true, "models": models})))
            .collect();
        json!({"id": "m1", "name": "作業用", "connected": true, "agents": agents})
    }

    /// The settings on a page of them all, gasho-hub keeping `server`, its working server `machine`.
    pub(super) fn screen(
        app: &mut TestAppContext,
        server: Value,
        machine: Value,
    ) -> (Entity<Root>, &mut VisualTestContext) {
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

    pub(super) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    pub(super) fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
        cx.debug_bounds(selector.to_owned().leak())
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    /// Scrolls to what is drawn as `selector`: Gasho Canary's settings are in a dialog lower than what 「表示」 holds.
    pub(super) fn scroll_to(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
        let bounds = at(cx, selector);
        root.update(cx, |root, cx| reveal(bounds, [&root.settings_page(cx).scroll]));
        redraw(root, cx);
    }

    /// The settings of `category` shown.
    pub(super) fn show(root: &Entity<Root>, cx: &mut VisualTestContext, category: Category) {
        root.update(cx, |root, cx| {
            root.change_settings(cx, |settings| settings.nav.category = Some(category));
            cx.notify();
        });
        cx.run_until_parked();
    }

    // gasho-web's 「通知」 says why this device cannot be told (`push-settings.tsx`), under its switch.
    #[gpui::test]
    fn why_the_os_did_not_show_a_notification_is_told_until_it_shows_one(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({}), machine(&[], &json!([])));
        root.update(cx, |root, cx| {
            root.notify.enabled = true;
            root.notice_told(Err("no notification service".into()), cx);
        });
        show(&root, cx, Category::Notify);
        let (switch, why) = (at(cx, "notify-enabled"), at(cx, "notify-problem"));
        assert!(why.top() > switch.top());

        root.update(cx, |root, cx| {
            let told = |root: &Root, cx: &App| notify_problem(&root.notify, root.settings_page(cx)).is_some();
            assert_eq!(
                root.settings_page(cx).notify_failed.as_ref().map(SharedString::as_str),
                Some("この端末に通知を出せませんでした：no notification service")
            );
            assert!(told(root, cx));
            root.notify.enabled = false;
            assert!(!told(root, cx), "nothing is to be shown while they are off");
            root.notify.enabled = true;
            root.notice_told(Ok(()), cx);
            assert!(!told(root, cx));
        });
    }

    // What only the web's app does: the page asks the person, who may refuse (`gashoHost.allowNotifications`).
    #[gpui::test]
    fn the_page_is_asked_to_allow_the_notifications_as_they_are_turned_on_and_why_not_is_told(
        app: &mut TestAppContext,
    ) {
        let (root, cx) = screen(app, json!({}), machine(&[], &json!([])));
        let answers = Rc::new(RefCell::new(Vec::new()));
        root.update(cx, |root, _| {
            let answers = answers.clone();
            root.allow_notices = Box::new(move || {
                let (answer, answered) = async_channel::bounded(1);
                answers.borrow_mut().push(answer);
                Box::pin(async move { answered.recv().await.unwrap() })
            });
        });
        show(&root, cx, Category::Notify);
        let press = |cx: &mut VisualTestContext| {
            let switch = at(cx, "notify-enabled");
            cx.simulate_click(switch.center(), gpui::Modifiers::none());
            redraw(&root, cx);
            root.read_with(cx, |root, _| root.notify.enabled)
        };
        let asked = || answers.borrow().len();
        let answer = |cx: &mut VisualTestContext, with: Result<(), String>| {
            answers.borrow().last().unwrap().try_send(with).unwrap();
            cx.run_until_parked();
            root.read_with(cx, |root, cx| root.settings_page(cx).notify_failed.clone())
        };
        assert_eq!(asked(), 0);

        assert!(press(cx));
        assert_eq!(asked(), 1);
        assert_eq!(
            answer(cx, Err("許されていません".into())).as_deref(),
            Some("この端末に通知を出せませんでした：許されていません")
        );
        at(cx, "notify-problem");
        assert!(!press(cx));
        assert_eq!(asked(), 1, "not as they are turned off");

        assert!(press(cx));
        assert_eq!(asked(), 2);
        assert_eq!(answer(cx, Ok(())), None);

        // Not turned on while the app registers or signs out: nothing to ask for.
        assert!(!press(cx));
        root.update(cx, |root, cx| {
            root.task = Some(gpui::Task::ready(()));
            root.switch_notify(true, cx);
            assert!(!root.notify.enabled);
        });
        assert_eq!(asked(), 2);
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 6.
    #[cfg(feature = "canary")]
    #[test]
    fn the_notices_of_workers_are_switched_off_and_on_and_kept_for_the_next_run() {
        let path = config_path();
        let untouched = json!({"enabled": true, "kinds": ["done", "idle"]});
        let saved = json!({"server": "http://127.0.0.1:7742", "notify": untouched});
        std::fs::write(&path, saved.to_string()).unwrap();
        // The app opened with what the file has, and the switch pressed: what the file has then.
        let pressed = || {
            let mut app = TestAppContext::single();
            let (root, cx) = screen(&mut app, json!({}), machine(&[], &json!([])));
            root.update(cx, |root, _| {
                root.notify = config::load(&path).unwrap().unwrap().notify.unwrap();
                root.path = Ok(path.clone());
            });
            show(&root, cx, Category::Notify);
            scroll_to(&root, cx, "notify-workers-switch-0");
            let switch = at(cx, "notify-workers-switch-0");
            cx.simulate_click(switch.center(), gpui::Modifiers::none());
            redraw(&root, cx);
            let saved: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            saved["notify"].clone()
        };
        let muted = json!({"enabled": true, "kinds": ["done", "idle"], "workersMuted": true});
        assert_eq!(pressed(), muted);
        assert_eq!(pressed(), untouched);
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn the_switch_of_the_notices_of_workers_is_searched_for(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({}), machine(&[], &json!([])));
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let language = trial::language_summary_of(root);
            let rows = nav::categories(live, root.chat_text_size, &root.notify, root.ctrl_enter_send, language);
            let found = nav::search(&rows, "worker");
            assert!(found.iter().any(|row| row.id == Category::Notify));
        });
    }

    // 4rtofl/Gasho.GPUI#1287 の完了の条件 7.
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn gasho_has_no_switch_of_the_notices_of_workers(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({}), machine(&[], &json!([])));
        root.update(cx, |root, _| root.notify.enabled = true);
        show(&root, cx, Category::Notify);
        at(cx, "notify-kind-3");
        assert!(cx.debug_bounds("notify-workers-0").is_none());
    }

    /// The control the keys are at, by its id among the screen's.
    pub(super) fn focused_stop(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        cx.update(|window, cx| {
            root.read(cx)
                .settings_page(cx)
                .stops
                .focused_id(window)
                .map(|id| id.to_string())
        })
    }

    fn stop(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) -> FocusHandle {
        let id = id.to_owned();
        cx.update(|_, cx| root.read(cx).settings_page(cx).stops.get(id, cx))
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
    pub(super) fn config_path() -> PathBuf {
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

    // gasho-web's `#/settings/<category>`, a page of its own: another category opens at its top (`pageOf`).
    #[gpui::test]
    fn another_category_opens_at_its_top(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        cx.simulate_resize(size(px(1280.), px(300.)));
        redraw(&root, cx);
        // 「表示」, long enough to scroll: in Gasho Canary the settings open at 「一般」, too short to.
        show(&root, cx, Category::Display);
        let at = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.settings_page(cx).scroll.offset().y);
        root.update(cx, |root, cx| {
            root.settings_page(cx).scroll.set_offset(gpui::point(px(0.), px(-120.)))
        });
        redraw(&root, cx);
        assert_eq!(at(cx), px(-120.), "kept while the category shows");
        show(&root, cx, Category::Notify);
        assert_eq!(at(cx), px(0.));
    }

    // 4rtofl/Gasho.Epic#1234 (5-1), as gasho-web's `useDefaultModel`: the row 「Claude Code」 of the list says the default
    // model picked by the name it has where it is picked from (Claude Code's list, in Gasho Canary), as it is kept where
    // it is not there, and 「既定」 for Claude Code's own alone.
    #[gpui::test]
    fn the_list_names_the_default_model_picked(app: &mut TestAppContext) {
        let machine = |plan: &str, catalog: Value| {
            json!({"id": "m1", "name": "作業用", "connected": true,
                "claudeSubscriptionType": plan, "modelCatalog": catalog})
        };
        let catalog = json!([
            {"value": "default", "displayName": "Default (recommended)"},
            {"value": "opus", "displayName": "Opus 5.5"},
            {"value": "claude-opus-4-8", "displayName": "Opus 4.8", "overflow": true}
        ]);
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine("max", Value::Null));
        let mut says = |default_model: Value, machine: Value| {
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let server = json!({"version": "1.0.0", "defaultModel": default_model});
                live.machines.server = Some(serde_json::from_value(server).unwrap());
                live.machines.list = serde_json::from_value(json!([machine])).unwrap();
                nav::agent_rows(live)
                    .into_iter()
                    .find(|row| row.id == Category::Claude)
                    .expect("its row")
                    .value
            })
        };
        // Gasho has no list to pick from: the five aliases alone.
        let (picked, alias) = if gasho_gpui::trial::MODEL_CATALOG {
            ("Opus 4.8・既定", "Opus 5.5・既定")
        } else {
            ("claude-opus-4-8・既定", "Opus・既定")
        };
        let listed = || machine("max", catalog.clone());
        assert_eq!(says(json!("claude-opus-4-8"), listed()), picked);
        assert_eq!(says(json!("opus"), listed()), alias);
        assert_eq!(says(json!("claude-opus-4-1"), listed()), "claude-opus-4-1・既定");
        assert_eq!(says(json!("default"), listed()), "Claude Code の既定");
        assert_eq!(says(Value::Null, listed()), "Claude Code の既定");

        // No list was read: the aliases, Fable among them unless every working server is on the Pro plan.
        assert_eq!(says(json!("sonnet"), machine("max", Value::Null)), "Sonnet・既定");
        assert_eq!(says(json!("fable"), machine("max", Value::Null)), "Fable・既定");
        assert_eq!(says(json!("fable"), machine("pro", Value::Null)), "fable・既定");
        assert_eq!(
            says(json!("claude-opus-4-8"), machine("max", Value::Null)),
            "claude-opus-4-8・既定"
        );
    }

    // gasho-web's `useDefaultAgent`: the section shows once an agent besides Claude Code can be started somewhere, with
    // Claude Code and those agents to pick from; its description names the one other agent, or says 「選んだエージェント」.
    #[gpui::test]
    fn the_default_agent_offers_antigravity_where_a_working_server_can_start_it(app: &mut TestAppContext) {
        let server = json!({"version": "1.0.0", "defaultAgent": "claude"});
        let (root, cx) = screen(app, server.clone(), machine(&[ANTIGRAVITY], &json!([])));
        assert_eq!(
            live_of(&root, cx, |live| default_agent(live).0.map(str::to_owned)),
            Some(CLAUDE.to_owned())
        );
        assert_eq!(live_of(&root, cx, |live| default_agent(live).1), [CLAUDE, ANTIGRAVITY]);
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

    // `<input type="range" min={12} max={20} step={1}>` between the steps `A` smaller and larger (`STEP`), which are
    // disabled at the ends.
    #[gpui::test]
    fn the_text_size_moves_by_its_slider_s_keys_and_its_steps(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        show(&root, cx, Category::Display);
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
        scroll_to(&root, cx, "chat-text-size");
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
        show(&root, cx, Category::Display);
        scroll_to(&root, cx, "tools-line");
        let sample = at(cx, "chat-text-sample");
        let fold = at(cx, "tools-line");
        assert!(
            sample.contains(&fold.center()),
            "the tools are in one fold of the sample"
        );
        let entries = root.update(cx, |root, cx| {
            root.settings_page(cx).sample().transcript().entries.len()
        });
        assert_eq!(entries, 4);
        assert_eq!(
            transcript_group::group(&sample_entries()).len(),
            3,
            "the request, the fold, the answer"
        );
        let opened = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.update(cx, |root, cx| {
                let sample = root.settings_page(cx).sample().toggled.len();
                let session = root.detail_mut().map(|session| session.toggled.len());
                (sample, session)
            })
        };
        let before = opened(&root, cx);
        cx.simulate_click(fold.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        let after = opened(&root, cx);
        assert_eq!(after.0, before.0 + 1, "the sample's fold");
        assert_eq!(after.1, before.1, "not the session's");
    }
    // 「一般」's 「Ctrl+Enter で送信する」 (4rtofl/Gasho.Epic#1035): shown, and used by the message box, only while its
    // trial feature is Gasho's (Gasho Canary); the switch saves it for the next run. Gasho has neither the category nor
    // the use of what was saved.
    #[gpui::test]
    fn ctrl_enter_send_is_switched_in_general_where_its_trial_feature_is_gashos(app: &mut TestAppContext) {
        let path = config_path();
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        root.update(cx, |root, _| root.path = Ok(path.clone()));
        root.update(cx, |root, cx| {
            root.change_settings(cx, |settings| settings.nav.category = Some(Category::General));
            cx.notify();
        });
        cx.run_until_parked();
        // Whether 「一般」 is listed first, what it says, what is chosen, and how the message box sends.
        let state = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let rows = nav::categories(
                    live,
                    root.chat_text_size,
                    &root.notify,
                    root.ctrl_enter_send,
                    trial::language_summary_of(root),
                );
                let general = rows.first().filter(|row| row.id == Category::General);
                (
                    general.map(|row| row.value.clone()),
                    root.ctrl_enter_send,
                    root.message_box(cx).read(cx).is_ctrl_enter_send(),
                )
            })
        };
        let switch = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            let at = at(cx, "ctrl-enter-send").center();
            cx.simulate_click(at, gpui::Modifiers::none());
            redraw(root, cx);
        };
        let saved = || config::load(&path).unwrap().expect("written").ctrl_enter_send;

        let (off, on) = (
            Some("Ctrl+Enter で送信 オフ".to_owned()),
            Some("Ctrl+Enter で送信 オン".to_owned()),
        );
        if !cfg!(feature = "canary") {
            assert_eq!(state(&root, cx), (None, false, false), "Gasho: not listed");
            root.update(cx, |root, cx| {
                root.ctrl_enter_send = true;
                cx.notify();
            });
            cx.run_until_parked();
            assert_eq!(state(&root, cx), (None, true, false), "kept, but not used");
            return;
        }
        assert_eq!(state(&root, cx), (off.clone(), false, false), "off at first");
        switch(&root, cx);
        assert_eq!(state(&root, cx), (on.clone(), true, true));
        assert!(saved());
        switch(&root, cx);
        assert_eq!(state(&root, cx), (off, false, false));
        assert!(!saved());
    }

    // 4rtofl/Gasho.GPUI#829: the return key of a device used by touch breaks the line whatever is chosen, so there is
    // nothing to choose; nor is it found by what it was named.
    #[cfg(all(target_os = "linux", feature = "canary"))]
    #[gpui::test]
    fn ctrl_enter_send_is_not_offered_on_a_device_used_by_touch(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        let first = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let rows = nav::categories(
                    live,
                    root.chat_text_size,
                    &root.notify,
                    root.ctrl_enter_send,
                    trial::language_summary_of(root),
                );
                (rows[0].id, rows.iter().any(|row| row.id == Category::General))
            })
        };
        assert_eq!(first(&root, cx), (Category::General, true));
        crate::ui::touch::set_for_test(true);
        assert_eq!(first(&root, cx), (Category::Display, false));
    }

    // gasho-web's `gasho.settingsOpen`: the plugins' sections left open are kept, by their keys, as other settings are
    // saved.
    #[gpui::test]
    fn the_sections_left_open_are_kept_as_settings_are_saved(app: &mut TestAppContext) {
        let path = config_path();
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        root.update(cx, |root, _| root.path = Ok(path.clone()));
        let toggle = |root: &Entity<Root>, cx: &mut VisualTestContext, plugin: &str| {
            root.update(cx, |root, cx| root.toggle_plugin_section(plugin, cx));
            cx.run_until_parked();
        };
        toggle(&root, cx, "theme");
        toggle(&root, cx, "github");
        let kept = || config::load(&path).unwrap().expect("written");
        assert_eq!(kept().settings_open, ["plugin:github", "plugin:theme"]);
        root.update(cx, |root, cx| root.set_text_size(16, cx));
        let saved = kept();
        assert_eq!((saved.chat_text_size, saved.settings_open.len()), (Some(16), 2));
        toggle(&root, cx, "github");
        assert_eq!(kept().settings_open, ["plugin:theme"]);
        // Opened again, and connected again.
        let mut settings = Settings::opened(&kept().settings_open);
        assert!(settings.plugin_open.contains("theme") && settings.plugin_drawn.contains("theme"));
        settings.reset();
        assert_eq!(settings.open_keys(), ["plugin:theme"]);
    }

    // gasho-web's `plugin:<id>`: a plugin's section left open is kept, and opened as it is shown; the key of a section
    // of the page of them all, which folded, is left.
    #[test]
    fn a_plugins_section_left_open_is_kept_with_the_others() {
        let keys = [
            "default-model".to_owned(),
            "plugin:just-chat".to_owned(),
            "plugin:github".to_owned(),
        ];
        let mut settings = Settings::opened(&keys);
        assert!(settings.plugin_open.contains("github") && settings.plugin_drawn.contains("just-chat"));
        assert_eq!(settings.open_keys(), ["plugin:github", "plugin:just-chat"]);
        settings.reset();
        assert_eq!(settings.open_keys(), ["plugin:github", "plugin:just-chat"]);
        settings.show_plugin("theme");
        assert!(settings.plugin_open.contains("theme"));
        assert_eq!(settings.to_plugin.borrow().as_deref(), Some("theme"));
    }

    #[gpui::test]
    fn a_plugin_s_section_opens_and_folds_as_its_title_is_pressed(app: &mut TestAppContext) {
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.plugins = serde_json::from_value(json!([{"id": "github", "enabled": true, "manifest": {
                "name": "GitHub", "version": "1.0.0",
                "settings": {"notify": {"label": "通知", "scope": "server", "type": "boolean"}}}}]))
            .unwrap();
        });
        show(&root, cx, Category::Plugins);
        let folded = at(cx, "plugin-settings-github");
        let title = folded.center();
        cx.simulate_click(title, gpui::Modifiers::none());
        // What it holds is measured as it is first drawn.
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(at(cx, "plugin-settings-github").size.height > folded.size.height);
        cx.simulate_click(title, gpui::Modifiers::none());
        redraw(&root, cx);
        redraw(&root, cx);
        assert_eq!(at(cx, "plugin-settings-github").size.height, folded.size.height);

        // Enter and Space act as they go down, and nothing more as they are let go.
        let stop = root.read_with(cx, |root, cx| {
            root.settings_page(cx).stops.get("plugin-settings-github", cx)
        });
        cx.update(|window, cx| window.focus(&stop, cx));
        for (key, opens) in [("enter", true), ("space", false)] {
            // The key down alone.
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
            redraw(&root, cx);
            assert_eq!(
                at(cx, "plugin-settings-github").size.height > folded.size.height,
                opens,
                "{key} down"
            );
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
            redraw(&root, cx);
            redraw(&root, cx);
            assert_eq!(
                at(cx, "plugin-settings-github").size.height > folded.size.height,
                opens,
                "{key} up"
            );
        }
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

    // The search field and the heading's fields are among the controls Tab goes through, as a browser's.
    #[gpui::test]
    fn tab_goes_from_the_fields_to_the_controls_beside_them(app: &mut TestAppContext) {
        let server = json!({"version": "1.0.0", "headings": []});
        let (root, cx) = screen(app, server, machine(&[], &json!([])));
        let in_field = |root: &Entity<Root>, cx: &mut VisualTestContext, field: SettingsField| {
            cx.update(|window, cx| root.read(cx).settings_field_focus(field, cx).is_focused(window))
        };
        let to_field = |root: &Entity<Root>, cx: &mut VisualTestContext, field: SettingsField| {
            cx.update(|window, cx| window.focus(&root.read(cx).settings_field_focus(field, cx), cx));
        };
        // The field's own Tab, as the window's subscription to it takes it.
        let tab_from = |root: &Entity<Root>, cx: &mut VisualTestContext, field: SettingsField, back: bool| {
            cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.settings_field_event(field, &InputEvent::Tab { back }, window, cx)
                })
            });
            redraw(root, cx);
            focused_stop(root, cx)
        };
        // The first two categories: 「一般」 (the last of the enum's) and 「表示」 in Gasho Canary, 「表示」 and 「通知」 in Gasho.
        let (first, second, opened) = if gasho_gpui::trial::CTRL_ENTER_SEND {
            ("settings-category-9", "settings-category-0", nav::Category::Display)
        } else {
            ("settings-category-0", "settings-category-1", nav::Category::Notify)
        };
        root.update(cx, |root, cx| root.go(Route::Settings, cx));
        redraw(&root, cx);
        to_field(&root, cx, SettingsField::Query);
        assert_eq!(
            tab_from(&root, cx, SettingsField::Query, false).as_deref(),
            Some(first),
            "the sidebar's search, then its categories, as gasho-web's buttons"
        );
        // Enter opens the category the keys are on.
        cx.simulate_keystrokes("tab enter");
        redraw(&root, cx);
        assert_eq!(focused_stop(&root, cx).as_deref(), Some(second));
        assert_eq!(
            root.read_with(cx, |root, cx| root.settings_page(cx).nav.category),
            Some(opened)
        );
        to_field(&root, cx, SettingsField::Query);
        cx.simulate_keystrokes("tab shift-tab");
        redraw(&root, cx);
        assert!(in_field(&root, cx, SettingsField::Query));
    }

    // gasho-web's `EffortTabs` are radios: the one picked takes the focus, and the arrows pick the next or the one
    // before, round the ends, the focus staying on the tabs. Gasho Canary's have no 既定 (`modal::tests`).
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_arrows_pick_an_effort_level_and_the_focus_stays_on_the_tabs() {
        let (url, next) = crate::ui::test_hub::ws_hub(&["defaultEffort.set"]);
        let mut app = TestAppContext::single();
        let server = json!({"version": "1.0.0", "headings": []});
        let (root, cx) = screen(&mut app, server, machine(&[], &json!([])));
        root.update(cx, |root, cx| crate::ui::tests::connect_for_test(root, &url, cx));
        show(&root, cx, Category::Claude);
        let tabs = stop(&root, cx, "effort-tabs");
        cx.update(|window, cx| window.focus(&tabs, cx));
        cx.simulate_keystrokes("right");
        redraw(&root, cx);
        assert_eq!(next()["effort"], EFFORTS[0].0, "the one after 既定");
        assert_eq!(focused_stop(&root, cx).as_deref(), Some("effort-tabs"));
        // Still 既定 until gasho-hub's answer comes, which lets it be picked again: ↑ goes round to the last.
        root.update(cx, |root, cx| {
            root.change_settings(cx, |settings| settings.effort.pending = None)
        });
        redraw(&root, cx);
        cx.simulate_keystrokes("up");
        redraw(&root, cx);
        assert_eq!(next()["effort"], EFFORTS[EFFORTS.len() - 1].0);
        assert_eq!(focused_stop(&root, cx).as_deref(), Some("effort-tabs"));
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
        show(&root, cx, Category::Codex);
        for problem in ["codex-problem-0", "codex-problem-1"] {
            at(cx, problem);
        }
        show(&root, cx, Category::Antigravity);
        at(cx, "antigravity-problem-0");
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

    // 4rtofl/Gasho.Epic#524: the card of Effort shows once there are levels to pick, or the model saved has none, which
    // it then says while no effort is saved; with no models listed and none saved, there is no card. Gasho Canary has no
    // cards (`modal::tests`).
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn the_effort_s_card_shows_its_levels_or_says_the_model_has_none(app: &mut TestAppContext) {
        let models = json!([
            {"id": "neon", "name": "Neon", "efforts": ["low", "high"]},
            {"id": "flash", "name": "Flash", "efforts": []}
        ]);
        let server = |saved: Value| json!({"version": "1.0.0", "agentDefaults": {"codex": saved}});
        let (root, cx) = screen(
            app,
            server(json!({"model": "neon", "effort": "high"})),
            machine(&[CODEX], &models),
        );
        show(&root, cx, Category::Codex);
        let drawn = |cx: &mut VisualTestContext, selector: &'static str| cx.debug_bounds(selector).is_some();
        let saving = |root: &Entity<Root>, cx: &mut VisualTestContext, server: Value, machine: Value| {
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.server = Some(serde_json::from_value(server).unwrap());
                live.machines.list = serde_json::from_value(json!([machine])).unwrap();
                cx.notify();
            });
            cx.run_until_parked();
        };
        assert!(drawn(cx, "settings-card-codex-effort"));
        assert!(drawn(cx, "codex-effort"), "Neon's levels");
        assert!(!drawn(cx, "codex-no-effort"));

        // A model with no effort levels: the card says so, with nothing to pick.
        saving(&root, cx, server(json!({"model": "flash"})), machine(&[CODEX], &models));
        assert!(drawn(cx, "settings-card-codex-effort"));
        assert!(!drawn(cx, "codex-effort"));
        assert!(drawn(cx, "codex-no-effort"), "Flash には Effort がありません。");

        // An effort saved for it: what is wrong with it is said among the problems instead.
        saving(
            &root,
            cx,
            server(json!({"model": "flash", "effort": "low"})),
            machine(&[CODEX], &models),
        );
        assert!(drawn(cx, "settings-card-codex-effort"));
        assert!(!drawn(cx, "codex-effort"));
        assert!(!drawn(cx, "codex-no-effort"));
        assert!(drawn(cx, "codex-problem-0"));

        // No models listed and no effort saved: no card.
        saving(&root, cx, server(json!({})), machine(&[CODEX], &json!([])));
        assert!(drawn(cx, "codex-model-field"));
        assert!(!drawn(cx, "settings-card-codex-effort"));
    }

    // gasho-web's Just Chat picks the working server new chats start on from a `<select>` whose offline ones cannot be
    // picked, and says under it why it could not be kept.
    #[gpui::test]
    fn just_chat_s_working_server_is_picked_from_a_list_where_those_offline_cannot_be(app: &mut TestAppContext) {
        let chat = |id: &str, name: &str, connected: bool| json!({"id": id, "name": name, "connected": connected, "profiles": ["chat"]});
        let (root, cx) = screen(app, json!({"version": "1.0.0"}), chat("m1", "作業用", true));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let more = json!([chat("m2", "休み", false), chat("m3", "予備", true)]);
            live.machines
                .list
                .extend(serde_json::from_value::<Vec<MachineInfo>>(more).unwrap());
            live.machines.plugins = serde_json::from_value(json!([{
                "id": "just-chat", "enabled": true, "manifest": {"api": "1.30", "name": "Just Chat"}
            }]))
            .unwrap();
            root.change_settings(cx, |settings| settings.show_plugin("just-chat"));
            cx.notify();
        });
        redraw(&root, cx);
        redraw(&root, cx);
        let click = |cx: &mut VisualTestContext, selector: &str| {
            let center = at(cx, selector).center();
            cx.simulate_click(center, gpui::Modifiers::none());
            redraw(&root, cx);
        };
        let key = ("just-chat".to_owned(), "workingServer".to_owned());
        click(cx, "just-chat-working-server-field");
        click(cx, "just-chat-working-server-option-1");
        root.read_with(cx, |root, cx| {
            assert!(
                root.plugins_page(cx).pending.is_empty() && root.plugins_page(cx).setting_errors.is_empty(),
                "offline"
            );
        });
        click(cx, "just-chat-working-server-option-2");
        root.read_with(cx, |root, cx| {
            assert!(root.plugins_page(cx).setting_errors[&key].starts_with("変えられませんでした。"));
        });
    }
}
