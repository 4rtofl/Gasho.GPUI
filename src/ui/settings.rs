//! Settings shared with gasho-hub and the conversation text size for this device.

use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::config::{self, CHAT_TEXT_DEFAULT, CHAT_TEXT_MAX, CHAT_TEXT_MIN};
use gasho_gpui::motion::Spring;
use gasho_gpui::notify;
use gasho_gpui::release_channel::{self, AHEAD_TEXT, BETA, STABLE, STABLE_CONFIRM_LINES};
use gasho_gpui::state::{
    ANTIGRAVITY, AgentDefault, AgentDefaultField, AgentModel, CLAUDE, CODEX, ClientToHub, CommandResult,
    MAX_HEADING_TITLE, MachineInfo, OTHER_AGENTS, SETTINGS_SIDEBAR, WorktreeHeading, agent_name,
};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, FontWeight, PromptButton, PromptLevel, SharedString,
    Stateful, Task, Window, div, prelude::*, px, relative, rgb, rgba,
};

use super::accordion::{unfold_body, unfold_title};
use super::anim::{HoverColorsExt, Hovered, PressExt, pressed_icon};
use super::composer::EFFORTS;
use super::fonts::mono_text;
use super::gauge::{GaugeStep, Pick, gauge_radio, semi_gauge};
use super::icons::icon;
use super::input::TextInput;
use super::scrollbar::ScrollbarsExt;
use super::tabs::animated_tabs;
use super::theme::*;
use super::{HEADING_NEW, HEADING_TITLE, Link, Live, Root, Screen, failed, headings};

mod nav;

use nav::Category;

const CLAUDE_DEFAULT: &str = "Claude Code の既定";
const SETTINGS_TIMEOUT: Duration = Duration::from_secs(20);
const MODELS: [(&str, &str); 4] = [
    ("opus", "Opus"),
    ("sonnet", "Sonnet"),
    ("haiku", "Haiku"),
    ("fable", "Fable"),
];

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
    fn heading(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Text => (
                "type",
                "会話の文字の大きさ",
                "セッション画面の会話の文字です。入力欄の文字は変わりません。",
            ),
            Self::Agent => (
                "bot",
                "既定のエージェント",
                concat!(
                    "新しく起動するセッションのエージェントです。どの端末でも同じです。",
                    "選んだエージェントを使えない working server では、Claude Code を起動します。"
                ),
            ),
            Self::Model => (
                "cpu",
                "既定のモデル",
                concat!(
                    "新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）のモデルです。",
                    "どの端末でも同じです。起動後は、入力欄でそのセッションだけ切り替えられます。",
                    "Codex のセッションと、開き直し・フォークには使いません。"
                ),
            ),
            Self::Effort => (
                "gauge",
                "既定の Effort",
                concat!(
                    "新しく起動する Claude Code のセッション（画面、プラグイン、gasho-daemon session launch）の Effort です。",
                    "どの端末でも同じです。その Effort が使えないモデルでは、使える中で近い Effort で起動します。",
                    "Codex のセッションと、開き直し・フォークには使いません。"
                ),
            ),
            Self::Codex => (
                "cpu",
                "Codex の既定のモデルと Effort",
                concat!(
                    "新しく起動する Codex のセッションのモデルと Effort です。どの端末でも同じです。",
                    "「Codex の既定」を選ぶと、working server の Codex の設定で起動します。"
                ),
            ),
            Self::Antigravity => (
                "cpu",
                "Antigravity の既定のモデルと Effort",
                concat!(
                    "新しく起動する Antigravity のセッションのモデルと Effort です。どの端末でも同じです。",
                    "working server に指定したモデルがなければ、Antigravity の既定のモデルで起動します。",
                    "選んだモデルにない Effort は、起動時に近い Effort に調整されます。"
                ),
            ),
            Self::Notify => (
                "bell",
                "デスクトップ通知",
                concat!(
                    "Gasho を見ていないときに、セッションの名前と通知の種類を OS の通知で出します。会話の中身は出しません。",
                    "Gasho を前面に出して、その通知のセッションを開いているあいだは出しません。この端末だけの設定です。"
                ),
            ),
            Self::Home => (
                "home",
                "ホームに出す通知",
                concat!(
                    "ホームの通知の一覧と、サイドバーの「ホーム」の横の数に出す種類です。どの端末でも同じです。",
                    "オフにした種類の通知も残ります。この端末に出す OS の通知は「デスクトップ通知」で決めます。"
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
    headings: Change,
    home: Change,
    channel: Change,
    /// The id of the heading whose name is being changed in [`HEADING_TITLE`].
    pub(super) renaming: Option<String>,
    copied: Option<gpui::Task<()>>,
    /// Where the settings screen of the Beta feature settings-sidebar is.
    pub(super) nav: nav::Nav,
}

impl Settings {
    fn result(&mut self, id: &str, result: &CommandResult) -> bool {
        self.finish(id, (!result.ok).then(|| failed("設定を変更できませんでした", result)))
            .is_some_and(|pending| result.ok && pending.reset_codex_effort)
    }

    fn timeout(&mut self, id: &str) -> bool {
        self.finish(id, Some("設定の変更がタイムアウトしました。".into()))
            .is_some()
    }

    fn finish(&mut self, id: &str, error: Option<SharedString>) -> Option<PendingChange> {
        for change in [
            &mut self.agent,
            &mut self.model,
            &mut self.effort,
            &mut self.codex,
            &mut self.antigravity,
            &mut self.headings,
            &mut self.home,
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
            &mut self.headings,
            &mut self.home,
            &mut self.channel,
        ] {
            if change.pending.take().is_some() {
                change.error = Some("設定の変更中に接続が切れました。".into());
            }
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

    /// Shows `kind` on the home, or no longer, for every client.
    fn set_home_kind(&mut self, kind: &str, on: bool, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(kinds) = live
            .machines
            .server
            .as_ref()
            .and_then(|s| s.home_notification_kinds.as_deref())
        else {
            return;
        };
        let message = ClientToHub::HomeNotificationKindsSet {
            request_id: request_id.clone(),
            kinds: toggled_kinds(kinds, kind, on),
        };
        send_change(live, &mut self.settings.home, request_id, &message, false, cx);
    }

    /// Sends a change of the headings unless one is still in flight; whether it was sent.
    fn send_heading(&mut self, message: impl FnOnce(String) -> ClientToHub, cx: &mut Context<Self>) -> bool {
        if self.settings.headings.pending.is_some() {
            return false;
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let message = message(request_id.clone());
        send_change(live, &mut self.settings.headings, request_id, &message, false, cx);
        self.settings.headings.pending.is_some()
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

    fn start_heading_rename(&mut self, heading: &WorktreeHeading, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.renaming = Some(heading.id.clone());
        self.set_value(HEADING_TITLE, &heading.title, cx);
        window.focus(&self.focus(HEADING_TITLE, cx), cx);
        cx.notify();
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
            Screen::Connected(live) => {
                headings(live).and_then(|hs| hs.iter().find(|h| h.id == id).map(|h| h.title.clone()))
            }
            _ => None,
        };
        let Some(current) = current else {
            return self.cancel_heading_rename(cx);
        };
        let title = trim_heading_title(self.inputs[HEADING_TITLE].read(cx).text()).to_owned();
        if title.is_empty() || title == current {
            return self.cancel_heading_rename(cx);
        }
        if !self.heading_title_fits(&title, cx) {
            return;
        }
        if self.send_heading(|request_id| ClientToHub::HeadingRename { request_id, id, title }, cx) {
            self.cancel_heading_rename(cx);
        }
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

    /// What the switch of 「Beta を有効にする」 does, as gasho-web's does: Beta at once, Stable once asked.
    fn switch_release_channel(&mut self, to: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if to == BETA {
            return self.set_release_channel(BETA, cx);
        }
        let answer = window.prompt(
            PromptLevel::Warning,
            "Beta を Off にしますか？",
            Some(&STABLE_CONFIRM_LINES.join("\n")),
            &[
                PromptButton::Ok("Off にする".into()),
                PromptButton::Cancel("キャンセル".into()),
            ],
            cx,
        );
        self.stable_once_confirmed(answer, cx).detach();
    }

    /// Puts gasho-hub on Stable once `answer` is 0 (「Off にする」); a cancel, or a dialog closed unanswered, sends
    /// nothing. Apart from the prompt, which needs a window, for the tests.
    fn stable_once_confirmed<E>(
        &mut self,
        answer: impl Future<Output = Result<usize, E>> + 'static,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            if matches!(answer.await, Ok(0)) {
                this.update(cx, |this, cx| this.set_release_channel(STABLE, cx)).ok();
            }
        })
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
}

/// The settings: in categories with the Beta feature settings-sidebar ([`nav`]), otherwise all on one page, each
/// section folded.
pub(super) fn render(page: &Page, cx: &Context<Root>) -> AnyElement {
    if page.live.machines.beta_enabled(SETTINGS_SIDEBAR) {
        return nav::render(page, cx);
    }
    div()
        .id("settings")
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_y_scroll()
        .child(
            div()
                .mx_auto()
                .w_full()
                .max_w(px(768.))
                .p_6()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("設定"))
                        .child(
                            div()
                                .text_size(px(13.))
                                .line_height(px(20.))
                                .text_color(rgb(MUTED_FG))
                                .child("この端末で使う設定です。"),
                        ),
                )
                .children(sections(page, None, cx)),
        )
        .scrollbars()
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
    let default_agent = server.and_then(|s| s.default_agent.as_deref());
    // Offered once an agent besides Claude Code can be started somewhere.
    let offers_codex = machines.iter().any(|m| m.offers(CODEX));
    let agent_choices: Vec<&str> = std::iter::once(CLAUDE)
        .chain((offers_codex || default_agent == Some(CODEX)).then_some(CODEX))
        .collect();
    let show_agent = shows_default_agent(live);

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
                .tabular_nums()
                .child(format!(
                    "{size}px{}",
                    if size == CHAT_TEXT_DEFAULT { "（標準）" } else { "" }
                ))
                .when(size != CHAT_TEXT_DEFAULT, |b| {
                    b.child(
                        quiet_button("chat-text-reset", "標準に戻す", true)
                            .on_click(cx.listener(|this, _, _, cx| this.set_text_size(CHAT_TEXT_DEFAULT, cx))),
                    )
                })
                .into_any_element(),
            || text_size(size, cx).children(error(settings.text_error.as_ref())),
            cx,
        ));
    }
    if wanted(Category::Notify) {
        shown.push(accordion(
            settings,
            flat,
            Section::Notify,
            div()
                .child(if notify.enabled { "オン" } else { "オフ" })
                .into_any_element(),
            || notify_choices(notify, settings, cx),
            cx,
        ));
        // Not shown with an older gasho-hub, which shows them all.
        shown.extend(server.and_then(|s| s.home_notification_kinds.as_deref()).map(|kinds| {
            accordion(
                settings,
                flat,
                Section::Home,
                div().child(home_kinds_summary(kinds)).into_any_element(),
                || home_kinds(kinds, &settings.home, cx),
                cx,
            )
        }));
    }
    // On the page of them all, once with Claude Code's; in categories, at the top of each agent's it picks.
    if show_agent && (wanted(Category::Claude) || only == Some(Category::Codex)) {
        shown.push(accordion(
            settings,
            flat,
            Section::Agent,
            div()
                .child(default_agent.map_or("", agent_name).to_owned())
                .into_any_element(),
            || agent_choices_view(&agent_choices, default_agent, &settings.agent, cx),
            cx,
        ));
    }
    if server.is_some() && wanted(Category::Claude) {
        shown.push(accordion(
            settings,
            flat,
            Section::Model,
            div().child(model_name).into_any_element(),
            || model_choices(model, offers_fable, has_pro, &settings.model, cx),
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
            || effort_gauge(effort, flat, &settings.effort, cx),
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
    let default_agent = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
    default_agent.is_some() && live.machines.list.iter().any(|m| m.offers(CODEX))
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
    let (glyph, title, description) = section.heading();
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
                    .child(icon(glyph, 16., rgb(FOREGROUND)))
                    .child(title),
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
        unfold_title(
            ("settings-section", index),
            open,
            glyph,
            title.into(),
            description.into(),
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            let open = !this.settings.open[index];
            this.settings.open[index] = open;
            this.settings.drawn[index] |= open;
            cx.notify();
        }))
        .into_any_element()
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
        .map(|card| {
            if flat {
                card.child(body(body_of()))
            } else {
                let drawn = (open || settings.drawn[index]).then(|| body(body_of()));
                card.child(unfold_body(("settings-fold", index), open, drawn, cx))
            }
        })
}

/// The headings of 「手で決めた状態」, to add, rename, move up and down and remove, as gasho-web's settings have them.
fn heading_list(
    headings: &[WorktreeHeading],
    inputs: &[Entity<TextInput>],
    settings: &Settings,
    cx: &Context<Root>,
) -> Div {
    let busy = settings.headings.pending.is_some();
    let count = headings.len();
    let typed = |field: usize| {
        let input = inputs[field].read(cx);
        !trim_heading_title(input.text()).is_empty() && !input.is_composing()
    };
    let row = |(i, heading): (usize, &WorktreeHeading)| {
        let editing = settings.renaming.as_deref() == Some(heading.id.as_str());
        let id = heading.id.clone();
        let base = div().id(("heading", i)).flex().items_center().gap_2().min_h(px(32.));
        if editing {
            let ready = !busy && typed(HEADING_TITLE);
            return base
                .child(div().flex_1().min_w_0().child(inputs[HEADING_TITLE].clone()))
                .child(button(("heading-save", i), "保存", ready).when(ready, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.save_heading_title(cx)))
                }))
                .child(
                    quiet_button(("heading-cancel", i), "やめる", true)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_heading_rename(cx))),
                );
        }
        let (up, down, rename, remove) = (id.clone(), id.clone(), heading.clone(), id);
        base.child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .tw_text_sm()
                .child(heading.title.clone()),
        )
        .child(
            quiet_button(("heading-up", i), "上へ", !busy && i > 0).when(!busy && i > 0, |b| {
                b.on_click(cx.listener(move |this, _, _, cx| this.move_heading(&up, -1, cx)))
            }),
        )
        .child(
            quiet_button(("heading-down", i), "下へ", !busy && i + 1 < count).when(!busy && i + 1 < count, |b| {
                b.on_click(cx.listener(move |this, _, _, cx| this.move_heading(&down, 1, cx)))
            }),
        )
        .child(
            quiet_button(("heading-rename", i), "名前を変える", !busy).when(!busy, |b| {
                b.on_click(cx.listener(move |this, _, window, cx| this.start_heading_rename(&rename, window, cx)))
            }),
        )
        .child(danger_button(("heading-remove", i), "消す", !busy).when(!busy, |b| {
            b.on_click(cx.listener(move |this, _, _, cx| this.remove_heading(&remove, cx)))
        }))
    };
    let ready = !busy && typed(HEADING_NEW);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(div().tw_text_xs().leading_relaxed().text_color(rgb(MUTED_FG)).child(concat!(
            "サイドバーの worktree の一覧のメニューで、分け方を「手で決めた状態」にすると、この順に見出しが並びます。",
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
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .debug_selector(|| "heading-new".into())
                        .child(inputs[HEADING_NEW].clone()),
                )
                .child(quiet_button("heading-add", "見出しを足す", ready).when(ready, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.add_heading(cx)))
                })),
        )
        .children(error(settings.headings.error.as_ref()))
}

fn error(error: Option<&SharedString>) -> Option<Div> {
    error.map(|e| div().tw_text_xs().text_color(rgb(DESTRUCTIVE)).child(e.clone()))
}

fn notify_choices(notify: &config::Notify, settings: &Settings, cx: &Context<Root>) -> Div {
    let toggle = |id: gpui::ElementId, label: &'static str, on: bool| {
        if on {
            button(id, label, true)
        } else {
            quiet_button(id, label, true)
        }
    };
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .gap_2()
                .children([(false, "オフ"), (true, "オン")].map(|(enabled, label)| {
                    toggle(
                        ("notify-enabled", usize::from(enabled)).into(),
                        label,
                        notify.enabled == enabled,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.set_notify(|n| n.enabled = enabled, cx)))
                })),
        )
        .when(notify.enabled, |b| {
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(notify::KINDS.iter().enumerate().map(|(index, (kind, label, note))| {
                        let on = notify.kinds.iter().any(|k| k == kind);
                        kind_row(("notify-kind-row", index), index, "notify-kind", label, note)
                            .child(switch(("notify-kind", index), on, true))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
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
                            }))
                    })),
            )
        })
        .children(error(settings.notify_error.as_ref()))
}

/// The kinds of notification the home shows, each to turn on and off, as gasho-web's settings have them.
fn home_kinds(kinds: &[String], change: &Change, cx: &Context<Root>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .children(notify::KINDS.iter().enumerate().map(|(index, (kind, label, note))| {
            let on = kinds.iter().any(|k| k == kind);
            let enabled = change.pending.is_none();
            kind_row(("home-kind-row", index), index, "home-kind", label, note)
                .child(switch(("home-kind", index), on, enabled))
                .when(enabled, |row| {
                    row.cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| this.set_home_kind(kind, !on, cx)))
                })
        }))
        .children(error(change.error.as_ref()))
}

/// A kind of notification, its name over its note, as a row that turns it on and off with the switch put at its end
/// (gasho-web's `<label>` around a `Switch`). `list` and `index` name its words for the tests.
fn kind_row(
    id: impl Into<gpui::ElementId>,
    index: usize,
    list: &'static str,
    label: &'static str,
    note: &'static str,
) -> Stateful<Div> {
    div().id(id).flex().items_center().justify_between().gap_3().child(
        div()
            .flex_1()
            .min_w_0()
            .debug_selector(move || format!("{list}-{index}"))
            .child(div().tw_text_sm().child(label))
            .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(note)),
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

fn text_size(size: u16, cx: &Context<Root>) -> Div {
    let step = |label, next, can_change| {
        quiet_button(("chat-text-step", usize::from(next)), label, can_change).when_else(
            can_change,
            |b| b.on_click(cx.listener(move |this, _, _, cx| this.set_text_size(next, cx))),
            |b| b.opacity(0.4),
        )
    };
    div().flex().flex_col().gap_3()
        .child(div().flex().items_center().gap_2()
            .child(step("−", size - 1, size > CHAT_TEXT_MIN))
            .child(div().flex_1().flex().gap_1().children((CHAT_TEXT_MIN..=CHAT_TEXT_MAX).map(|value| {
                div().id(("chat-text-size", usize::from(value))).flex_1().h(px(24.)).flex().items_center()
                    .justify_center().cursor_pointer().rounded(px(RADIUS_SM))
                    .bg(rgb(if value == size { PRIMARY } else { SURFACE_RAISED }))
                    .text_color(rgb(if value == size { PRIMARY_FG } else { MUTED_FG })).tw_text_xs().child(value.to_string())
                    .on_click(cx.listener(move |this, _, _, cx| this.set_text_size(value, cx)))
            })))
            .child(step("+", size + 1, size < CHAT_TEXT_MAX)))
        .child(div().bg(rgb(BACKGROUND)).rounded(px(RADIUS_XL)).border_1().border_color(border()).p_4()
            // leading-relaxed, as gasho-web's conversation and its sample
            .flex().flex_col().gap_3().text_size(px(f32::from(size))).leading_relaxed()
            .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child("見本"))
            .child(
                div()
                    .w_full()
                    .pl(relative(0.15))
                    .flex()
                    .flex_col()
                    .items_end()
                    .child(
                        div()
                            .max_w_full()
                            .bg(soft(PRIMARY))
                            .rounded(px(RADIUS_XL))
                            .px_3()
                            .py_2()
                            .child("ログインのボタンが押せないことがある。原因を調べて直して"),
                    ),
            )
            .child("メールアドレスの前後に空白があると、形式が正しくないと判定されていました。前後の空白を除いてから判定するように直しました。"))
}

fn selected_model(current: Option<&str>, offers_fable: bool) -> (Option<&'static str>, &'static str) {
    MODELS
        .into_iter()
        .find(|(id, _)| Some(*id) == current && (*id != "fable" || offers_fable))
        .map_or((None, CLAUDE_DEFAULT), |(id, name)| (Some(id), name))
}

fn model_choices(current: Option<&str>, offers_fable: bool, has_pro: bool, change: &Change, cx: &Context<Root>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div().flex().flex_wrap().gap_2().children(
                std::iter::once((None, CLAUDE_DEFAULT))
                    .chain(MODELS.into_iter().map(|(id, label)| (Some(id), label)))
                    .enumerate()
                    .map(|(index, (id, label))| {
                        if id == Some("fable") && !offers_fable {
                            return quiet_button(("settings-model", index), "Fable（Pro プランでは使えません）", false);
                        }
                        choice(
                            ("settings-model", index),
                            label,
                            id == current,
                            change,
                            move |this, cx| this.set_default(Section::Model, id, cx),
                            cx,
                        )
                    }),
            ),
        )
        .when(has_pro, |b| {
            b.child(
                div().tw_text_xs().text_color(rgb(MUTED_FG)).child(
                    "Pro プランの working server では Fable の代わりに Claude Code の既定のモデルで起動します。",
                ),
            )
        })
        .children(error(change.error.as_ref()))
}

fn agent_choices_view(agents: &[&'static str], current: Option<&str>, change: &Change, cx: &Context<Root>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(agents.iter().enumerate().map(|(index, agent)| {
                    choice(
                        ("settings-agent", index),
                        agent_name(agent),
                        Some(*agent) == current,
                        change,
                        {
                            let agent = *agent;
                            move |this, cx| this.set_default(Section::Agent, Some(agent), cx)
                        },
                        cx,
                    )
                })),
        )
        .children(error(change.error.as_ref()))
}

fn choice(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    change: &Change,
    pick: impl Fn(&mut Root, &mut Context<Root>) + 'static,
    cx: &Context<Root>,
) -> Hovered<Stateful<Div>> {
    (if selected {
        button(id, label, change.pending.is_none())
    } else {
        quiet_button(id, label, change.pending.is_none())
    })
    .when(change.pending.is_none(), |b| {
        b.on_click(cx.listener(move |this, _, _, cx| pick(this, cx)))
    })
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
    let listed = models.iter().find(|m| Some(m.id.as_str()) == model);
    let levels = agent_efforts(&models, model);
    let unlisted_model = model.filter(|_| listed.is_none());
    let unlisted_effort = effort.filter(|effort| !levels.contains(effort));
    let no_efforts = listed.filter(|m| m.efforts.is_empty());
    let show_efforts = agent == CODEX || no_efforts.is_none() && (!levels.is_empty() || effort.is_some());
    let model_name = listed.map(|m| m.name.as_str()).or(model).unwrap_or(&own);
    let effort_name = if no_efforts.is_some() && (agent == ANTIGRAVITY || effort.is_none()) {
        "Effort なし"
    } else {
        effort.map_or(own.as_str(), agent_effort_name)
    };
    let pick = |field, group, options: Vec<(Option<&str>, SharedString)>, current| {
        let group = SharedString::from(format!("{agent}-{group}"));
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .debug_selector({
                let group = group.clone();
                move || group.to_string()
            })
            .children(options.into_iter().enumerate().map(|(index, (value, label))| {
                let selected = value == current;
                let value = value.map(str::to_owned);
                choice(
                    (group.clone(), index),
                    label,
                    selected,
                    change,
                    move |this, cx| {
                        if !selected {
                            this.set_agent_default(agent, field, value.as_deref(), cx);
                        }
                    },
                    cx,
                )
            }))
    };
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
            let model_options = std::iter::once((None, own.clone().into()))
                .chain(unlisted_model.map(|id| (Some(id), format!("{id}（一覧にありません）").into())))
                .chain(models.iter().map(|m| (Some(m.id.as_str()), m.name.clone().into())))
                .collect();
            let steps: Vec<&str> = levels.into_iter().chain(unlisted_effort).collect();
            let effort_options = std::iter::once((None, own.clone().into()))
                .chain(
                    steps
                        .iter()
                        .map(|&id| (Some(id), agent_effort_name(id).to_owned().into())),
                )
                .collect();
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().tw_text_sm().child(format!("{own}のモデル")))
                .child(pick(AgentDefaultField::Model, "model", model_options, model))
                .when(models.is_empty(), |b| {
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG))
                        .child(format!("{name} のセッションを開くと、{name} のモデルの一覧から選べます。")))
                })
                .when(show_efforts, |b| {
                    b.child(div().tw_text_sm().child(format!("{own}の Effort"))).child(if steps.is_empty() {
                        pick(AgentDefaultField::Effort, "effort", effort_options, effort)
                    } else {
                        agent_effort_picker(agent, &own, &steps, effort, flat, change, cx)
                            .debug_selector(move || format!("{agent}-effort"))
                    })
                })
                .when_some(no_efforts.filter(|_| agent == ANTIGRAVITY && effort.is_none()), |b, model| {
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(format!("{} には Effort がありません。", model.name)))
                })
                .when_some(unlisted_model.filter(|_| !models.is_empty()), |b, id| {
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(format!(
                        "既定のモデル「{id}」は、どの working server の {name} の一覧にもありません。起動時は {name} の既定のモデルを使います。"
                    )))
                })
                .when_some(unlisted_effort.filter(|_| !models.is_empty()), |b, id| {
                    let message = match (agent, listed) {
                        (ANTIGRAVITY, Some(model)) if model.efforts.is_empty() => format!(
                            "{} には Effort がありません。既定の Effort「{id}」は使わずに起動します。", model.name
                        ),
                        (ANTIGRAVITY, Some(model)) if models.iter().any(|m| m.efforts.iter().any(|effort| effort == id)) => format!(
                            "既定の Effort「{id}」は、{} にはありません。起動時は近い Effort に調整されます。", model.name
                        ),
                        _ => {
                            let on = listed.map_or_else(|| format!("{name} のどのモデルでも"), |m| format!("{} では", m.name));
                            format!("既定の Effort「{id}」は、{on}選べません。起動時は {name} の既定の Effort を使います。")
                        }
                    };
                    b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(message))
                })
                .children(error(change.error.as_ref()))
        },
        cx,
    )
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

fn effort_gauge(current: Option<&str>, flat: bool, change: &Change, cx: &Context<Root>) -> Div {
    let at = EFFORTS.iter().position(|(id, ..)| Some(*id) == current);
    let steps = EFFORTS
        .iter()
        .map(|(_, name, description)| GaugeStep {
            name: (*name).into(),
            description: (*description).into(),
        })
        .collect();
    let empty = GaugeStep {
        name: CLAUDE_DEFAULT.into(),
        description: "working server の Claude Code の設定を使います。".into(),
    };
    let enabled = change.pending.is_none();
    if flat {
        let pick = enabled.then(|| {
            Rc::new(cx.listener(|this, &i: &Option<usize>, _, cx| {
                this.set_default(Section::Effort, i.map(|i| EFFORTS[i].0), cx);
            })) as PickOrOwn
        });
        return effort_tabs("effort", steps, at, empty.description, pick).children(error(change.error.as_ref()));
    }
    let pick = enabled.then(|| {
        Rc::new(cx.listener(|this, &i: &usize, _, cx| {
            this.set_default(Section::Effort, Some(EFFORTS[i].0), cx);
        })) as Pick
    });
    semi_gauge("effort", steps, at, empty, pick, cx)
        .child(
            gauge_radio("effort-default", CLAUDE_DEFAULT, at.is_none()).when(enabled && at.is_some(), |b| {
                b.on_click(cx.listener(|this, _, _, cx| this.set_default(Section::Effort, None, cx)))
            }),
        )
        .children(error(change.error.as_ref()))
}

/// The effort level a new session of `agent` starts with, one of `steps`: on a gauge on gasho-web's settings of one
/// page, and from tabs on its settings in categories (`flat`).
fn agent_effort_picker(
    agent: &'static str,
    own: &str,
    steps: &[&str],
    effort: Option<&str>,
    flat: bool,
    change: &Change,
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
    semi_gauge("agent-effort", gauge_steps, at, empty, pick, cx).child(
        gauge_radio("agent-effort-default", own.to_owned(), effort.is_none()).when(enabled && effort.is_some(), |b| {
            b.on_click(cx.listener(move |this, _, _, cx| {
                this.set_agent_default(agent, AgentDefaultField::Effort, None, cx);
            }))
        }),
    )
}

/// 「Beta を有効にする」: gasho-hub's release channel, as gasho-web's `release-channel-settings.tsx` has it. Not shown
/// with an older gasho-hub, which knows no channel.
fn release_channel_section(live: &Live, settings: &Settings, flat: bool, cx: &Context<Root>) -> Option<Div> {
    let channel = release_channel::channel_of(live.machines.server.as_ref())?;
    let beta = channel == BETA;
    let enabled = matches!(live.link, Link::Online) && settings.channel.pending.is_none();
    let action = switch("release-channel", beta, enabled)
        .when(enabled, |b| {
            b.on_click(cx.listener(move |this, _, window, cx| {
                this.switch_release_channel(if beta { STABLE } else { BETA }, window, cx)
            }))
        })
        .into_any_element();
    let section = accordion(
        settings,
        flat,
        Section::Channel,
        action,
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
    // Below the body, not in it: the body is not drawn while the section is folded.
    Some(section.children(error(settings.channel.error.as_ref()).map(|e| div().px_4().pb_4().child(e))))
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

/// A switch, on or off, as gasho-web's.
fn versions(live: &Live, settings: &Settings, flat: bool, cx: &Context<Root>) -> Div {
    let hub = live.machines.server.as_ref();
    let rows = [
        (
            "Gasho サーバー（gasho-hub）".into(),
            hub.map(|s| s.version.clone())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "不明".into()),
        ),
        ("gasho-gpui".into(), env!("CARGO_PKG_VERSION").into()),
    ]
    .into_iter()
    .chain(live.machines.list.iter().map(|m| {
        let version = m.daemon_version.as_deref().unwrap_or("不明");
        (
            format!("gasho-daemon（{}）", m.name),
            if m.connected {
                version.to_owned()
            } else {
                format!("{version}（オフライン）")
            },
        )
    }))
    .collect::<Vec<_>>();
    let copied = settings.copied.is_some();
    accordion(
        settings,
        flat,
        Section::Versions,
        {
            let text = rows
                .iter()
                .map(|(name, version)| format!("{name}: {version}"))
                .collect::<Vec<_>>()
                .join("\n");
            div()
                .id("versions-copy")
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .tw_text_xs()
                .h(px(30.))
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .cursor_pointer()
                // `MorphingButton`'s `whileTap={{ scale: 0.97 }}`, by `springSnappy`.
                .press(0.97, Spring::SNAPPY)
                .hover_now(|b| b.border_color(border_hover()))
                .child(pressed_icon(icon(
                    if copied { "check" } else { "copy" },
                    14.,
                    rgb(FOREGROUND),
                )))
                .child(if copied {
                    "コピーしました"
                } else {
                    "バージョンをコピー"
                })
                .on_click(cx.listener(move |this, _, _, cx| this.copy_versions(text.clone(), cx)))
                .into_any_element()
        },
        || {
            div()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .bg(rgb(BACKGROUND))
                .border_1()
                .border_color(border())
                .children(rows.into_iter().enumerate().map(|(i, (name, version))| {
                    div()
                        .p_3()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .when(i != 0, |b| b.border_t_1().border_color(border()))
                        .child(div().tw_text_sm().child(name))
                        .child(
                            div()
                                .font_family(MONO)
                                .tw_text_xs()
                                .text_color(rgb(MUTED_FG))
                                .child(version),
                        )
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
                    assert!(root.settings.headings.pending.is_some());
                    root.settings_result(wire["requestId"].as_str().unwrap(), &ok, cx);
                    assert!(root.settings.headings.pending.is_none());
                    wire
                };

                let title_at_limit = "😀".repeat(MAX_HEADING_TITLE / 2);
                let title_over_limit = format!("{title_at_limit}あ");
                root.set_value(HEADING_NEW, &title_over_limit, cx);
                root.add_heading(cx);
                assert!(root.settings.headings.pending.is_none());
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
                assert!(root.settings.renaming.is_none() && root.settings.headings.pending.is_none());
                root.settings.renaming = Some("h1".into());
                root.set_value(HEADING_TITLE, &title_over_limit, cx);
                root.save_heading_title(cx);
                assert_eq!(root.settings.renaming.as_deref(), Some("h1"));
                assert!(root.settings.headings.pending.is_none());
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
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire.clone()).unwrap();
                for reply in [
                    json!({"type": "server", "server": {"homeNotificationKinds": wire["kinds"]}}),
                    json!({"type": "server.result", "requestId": wire["requestId"], "result": {"ok": true}}),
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
                let check_home = |root: &Root, expected: &[&str]| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let kinds: Vec<_> = live.machines.home_notifications().map(|n| n.kind.as_str()).collect();
                    assert_eq!(kinds, expected);
                    assert_eq!(live.machines.unread(), expected.len());
                };

                root.set_home_kind("permission", true, cx);
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["type"], &wire["kinds"]),
                    (
                        &"homeNotificationKinds.set".into(),
                        &json!(["done", "permission", "error"])
                    )
                );
                // A second change waits for the answer to the first.
                root.set_home_kind("done", false, cx);
                assert_eq!(
                    root.settings.home.pending.as_ref().map(|p| p.request_id.as_str()),
                    wire["requestId"].as_str()
                );
                root.ws_event(next_event(), cx);
                check_home(root, &["done", "permission", "error"]);
                assert!(root.settings.home.pending.is_some());
                root.ws_event(next_event(), cx);
                assert!(root.settings.home.pending.is_none());

                // The Hub sends an update from another client without a result for this client.
                root.ws_event(next_event(), cx);
                check_home(root, &["permission", "idle"]);
                root.set_home_kind("error", true, cx);
                let wire: Value = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["kinds"], json!(["permission", "idle", "error"]));
                assert_eq!(root.notify, desktop);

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
    fn beta_is_turned_off_only_once_off_is_chosen_in_the_dialog() {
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
            cx.spawn(async move |cx| {
                let confirm = |answer: Result<usize, ()>, cx: &mut gpui::AsyncApp| {
                    root.update(cx, |root, cx| root.stable_once_confirmed(async move { answer }, cx))
                };
                // 「キャンセル」, and the dialog closed unanswered: nothing is sent.
                for answer in [Ok(1), Err(())] {
                    confirm(answer, cx).await;
                    root.read_with(cx, |root, _| {
                        assert!(root.settings.channel.pending.is_none(), "{answer:?}")
                    });
                }
                // 「Off にする」: Stable.
                confirm(Ok(0), cx).await;
                let request_id = root
                    .read_with(cx, |root, _| {
                        root.settings.channel.pending.as_ref().map(|p| p.request_id.clone())
                    })
                    .expect("Stable is sent once Off is chosen");
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["type"], &wire["channel"], &wire["requestId"]),
                    (&"server.channel.set".into(), &"stable".into(), &request_id.into())
                );

                root.update(cx, |root, _| {
                    if let Screen::Connected(live) = &mut root.screen
                        && let Some((client, _)) = live.ws.take()
                    {
                        client.join();
                    }
                });
                server.join().unwrap();
                assert_eq!(sent_rx.try_iter().collect::<Vec<_>>(), Vec::<Value>::new());
                cx.update(|cx| cx.quit());
            })
            .detach();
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
