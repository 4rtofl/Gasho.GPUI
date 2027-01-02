// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The settings screen (4rtofl/Gasho.Epic#320, #401), as gasho-web's
//! `views/settings-nav.tsx`: the settings in categories, each with what it is set to now. On a wide window the sidebar
//! lists the categories while the settings are open, with 「戻る」 at its top and 「設定を探す」 under it, and the page
//! shows the sections of the one picked. On a narrow one the page lists them first, with 「戻る」 over them, and a
//! category's sections go back to the list with 「設定」. The sections are those of the page of them all, always open.

use crate::ui::theme::{HIGHLIGHT, NEUTRAL_300, rgb, row_hover_bg, selected_fg, selected_subtle_fg};
use crate::ui::touch::ScrollsDown as _;
use egpui::{SidebarLook, SidebarRow};
use gasho_gpui::config;
use gasho_gpui::i18n;
use gasho_gpui::not_shown;
use gasho_gpui::state::{ANTIGRAVITY, CLAUDE, CODEX, OTHER_AGENTS, QWEN, agent_name};
use gpui::{AnyElement, App, Context, Div, FocusHandle, FontWeight, SharedString, Window, div, prelude::*, px};
use std::borrow::Cow;
use std::rc::Rc;

use super::super::anim::HoverColorsExt;
use super::super::icons::icon;
use super::super::scrollbar::ScrollbarsExt;
use super::super::search_bar::{SearchBar, search_bar};
use super::super::sidebar::{button_row, item_row, slot};
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::{
    EMERALD_700, FOREGROUND, INDIGO_600, MUTED_FG, MUTED_ON_GRAY, ORANGE_700, RADIUS_MD, RADIUS_XL, ROSE_600,
    SECONDARY, SKY_600, SUBTLE_FG, SUBTLE_ON_GRAY, TwText, VIOLET_600,
};
use super::super::{Live, Root, Route, Screen, headings};
use super::super::{touch, trial};
use super::{
    EFFORTS, Page, SettingsField, SettingsFields, agent_effort_name, agent_efforts, agent_models, default_catalog,
    default_model_name, offers, scrolled_page, sections, shows_default_agent,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Category {
    Display,
    Notify,
    Claude,
    Codex,
    Antigravity,
    Qwen,
    Sidebar,
    Plugins,
    About,
    /// After the others, though listed first: a category's controls are known by its number here.
    General,
    /// The agents' in one ([`Category::listed`]).
    Defaults,
    /// Gasho Canary's alone (the trial feature orchestration), and after the last for the reason above.
    Orchestration,
    /// Gasho Canary's alone (the trial feature display-language), and after the last for the reason above.
    Language,
    /// Gasho Canary's alone, in place of 「バージョン」 (4rtofl/Gasho.Epic#2165), and after the last for the reason above.
    Devices,
    /// Gasho Canary's alone (the trial feature monitor), and after the last for the reason above.
    Monitor,
    /// Gasho Canary's alone (the trial feature log-view), and after the last for the reason above.
    Logs,
}

impl Category {
    /// The category of the defaults of `agent`, one of [`OTHER_AGENTS`].
    pub(super) fn of_agent(agent: &str) -> Self {
        match agent {
            CODEX => Self::Codex,
            QWEN => Self::Qwen,
            _ => Self::Antigravity,
        }
    }

    /// The category its settings are listed in: the agents' are in one in the dialog the settings are in
    /// ([`trial::SETTINGS_MODAL`]).
    fn listed(self) -> Self {
        match self {
            Self::Claude | Self::Codex | Self::Antigravity | Self::Qwen if trial::SETTINGS_MODAL => Self::Defaults,
            _ => self,
        }
    }

    /// The names of its settings, which it is found by besides its own name and what its row says, as gasho-web's
    /// `CATEGORY_WORDS` with this app's settings.
    fn words(self) -> Cow<'static, str> {
        let id = match self {
            Self::General => "settings-general-words",
            Self::Display => "settings-display-words",
            // Found by its name in Japanese and English and the languages' (`Row::words`).
            Self::Language => return Cow::Borrowed(""),
            Self::Notify => "settings-notifications-words",
            Self::Claude => "settings-claude-words",
            Self::Codex | Self::Antigravity => "settings-agent-words",
            Self::Qwen => "settings-qwen-words",
            // Found by the agents' rows too (`Row::words`).
            Self::Defaults => "settings-defaults-words",
            Self::Sidebar => "settings-sidebar-words",
            // Found by the plugins' names and their settings' too (`Row::words`).
            Self::Plugins => "settings-plugins-words",
            Self::Orchestration => "settings-orchestration-words",
            Self::About => "settings-versions-words",
            Self::Devices => return trial::devices_words(),
            Self::Monitor => "settings-monitor-words",
            Self::Logs => "settings-logs-words",
        };
        i18n::text(id)
    }
}

/// neutral-600: the tiles of 「一般」, 「バージョン」, 「ログ」 and 「モニタ」.
const NEUTRAL_600: u32 = 0x525252;

/// fuchsia-700: the tile of 「プラグイン」.
const FUCHSIA_700: u32 = 0xa800b7;
/// violet-700: the tile of Qwen Code's defaults.
const VIOLET_700: u32 = 0x7008e7;

/// The id of the heading over the agents' categories, while nothing is searched for.
const AGENTS_HEADING: &str = "settings-agents-heading";

/// The groups the categories are listed in, apart; the agents' under a heading of their own.
const GROUPS: [(Option<&str>, &[Category]); 5] = [
    (
        None,
        &[
            Category::General,
            Category::Display,
            Category::Language,
            Category::Notify,
            Category::Devices,
            Category::Logs,
            Category::Monitor,
        ],
    ),
    (
        Some(AGENTS_HEADING),
        &[Category::Claude, Category::Codex, Category::Antigravity, Category::Qwen],
    ),
    (Some("settings-agents"), &[Category::Defaults, Category::Orchestration]),
    (None, &[Category::Sidebar, Category::Plugins]),
    (None, &[Category::About]),
];

/// A category as listed.
pub(super) struct Row {
    pub(super) id: Category,
    pub(super) name: SharedString,
    pub(super) icon: &'static str,
    /// The color of its icon's tile.
    tile: u32,
    /// What it is set to now: its row's second line.
    pub(super) value: String,
    /// 「既定」 on the default agent's row.
    default: bool,
    /// What else it is found by, besides its settings' names: the plugins' names and settings.
    words: String,
}

/// Where the settings screen is: the category picked, and the screen to go back to.
#[derive(Default)]
pub(in crate::ui) struct Nav {
    /// None for the list on a narrow window, and the first category on a wide one.
    pub(super) category: Option<Category>,
    /// The screen the settings were opened from.
    from: Option<Route>,
}

impl Nav {
    /// Shows `category`.
    pub(in crate::ui) fn show(&mut self, category: Category) {
        self.category = Some(category);
    }

    /// Opens the settings again at their list; `from` is the screen they are opened from, when it is not themselves.
    pub(in crate::ui) fn open(&mut self, from: Option<Route>) {
        self.category = None;
        if from.is_some() {
            self.from = from;
        }
    }

    /// The category shown: the one picked when it is listed, otherwise the first on a wide window and none (the list)
    /// on a narrow one, as gasho-web's `shownCategory`.
    pub(super) fn shown<'a>(&self, rows: &'a [Row], narrow: bool) -> Option<&'a Row> {
        rows.iter()
            .find(|row| Some(row.id) == self.category.map(Category::listed))
            .or_else(|| rows.first().filter(|_| !narrow))
    }
}

/// The categories shown, in their order: those whose settings this Gasho server and its working servers have.
pub(super) fn categories(
    live: &Live,
    size: u16,
    notify: &config::Notify,
    ctrl_enter_send: bool,
    language: Option<String>,
) -> Vec<Row> {
    // It has only 「Ctrl+Enter で送信する」, so it is there only where the trial feature ctrl-enter-send is Gasho's, and
    // not on a device used by touch, whose return key always breaks the line.
    let general = (gasho_gpui::trial::CTRL_ENTER_SEND && !touch::on()).then(|| Row {
        id: Category::General,
        name: i18n::text("settings-general").into(),
        icon: "settings",
        tile: NEUTRAL_600,
        value: i18n::text(if ctrl_enter_send {
            "settings-general-value-on"
        } else {
            "settings-general-value-off"
        })
        .into(),
        default: false,
        words: String::new(),
    });
    let mut rows: Vec<Row> = general.into_iter().collect();
    rows.push(Row {
        id: Category::Display,
        name: i18n::text("settings-display").into(),
        icon: "type",
        tile: SKY_600,
        value: i18n::text_with("settings-display-value", [("size", size.into())]),
        default: false,
        words: [trial::theme_words(), trial::island_words()].join(" "),
    });
    rows.extend(language.map(|value| Row {
        id: Category::Language,
        name: i18n::text("language").into(),
        icon: "globe",
        tile: SKY_600,
        value,
        default: false,
        words: trial::language_words(),
    }));
    rows.push(Row {
        id: Category::Notify,
        name: i18n::text("settings-notifications").into(),
        icon: "bell",
        tile: ROSE_600,
        value: if notify.enabled {
            i18n::text_with(
                "settings-notifications-on",
                [("count", i18n::plain(notify.kinds.len()))],
            )
        } else {
            i18n::text("settings-notifications-off").into()
        },
        default: false,
        words: String::new(),
    });
    let agents = agent_rows(live);
    if trial::SETTINGS_MODAL {
        rows.extend(defaults_row(&agents, live));
    } else {
        rows.extend(agents);
    }
    rows.extend(trial::orchestration_summary(live).map(|value| Row {
        id: Category::Orchestration,
        name: i18n::text("orchestration-title").into(),
        icon: "workflow",
        tile: ORANGE_700,
        value,
        default: false,
        words: String::new(),
    }));
    let items = super::items::summary(live);
    if items.is_some() || headings(live).is_some() {
        let value = match (items, headings(live)) {
            (Some(items), _) => items,
            (None, Some([])) => i18n::text("settings-sidebar-value-no-headings").into(),
            (None, Some(headings)) => i18n::text_with(
                "settings-sidebar-value-headings",
                [("count", i18n::plain(headings.len()))],
            ),
            (None, None) => String::new(),
        };
        rows.push(Row {
            id: Category::Sidebar,
            name: i18n::text("settings-sidebar").into(),
            icon: "panel-left",
            tile: VIOLET_600,
            value,
            default: false,
            words: if trial::ITEM_LOOK {
                i18n::text("settings-item-look-words").into()
            } else {
                String::new()
            },
        });
    }
    let plugins = super::super::plugins::with_settings(live);
    if !plugins.is_empty() {
        rows.push(Row {
            id: Category::Plugins,
            name: i18n::text("settings-plugins").into(),
            icon: "puzzle",
            tile: FUCHSIA_700,
            value: i18n::dotted(plugins.iter().map(|p| p.name())),
            default: false,
            words: plugins
                .iter()
                .flat_map(|p| {
                    std::iter::once(p.name()).chain(p.manifest.settings.iter().map(|(_, s)| s.label.as_str()))
                })
                .collect::<Vec<_>>()
                .join(" "),
        });
    }
    let about = Row {
        id: Category::About,
        name: i18n::text("settings-versions").into(),
        icon: "info",
        tile: NEUTRAL_600,
        value: format!("gasho-gpui {}", env!("CARGO_PKG_VERSION")),
        default: false,
        words: String::new(),
    };
    rows.push(if trial::DEVICES_IN_SETTINGS {
        Row {
            id: Category::Devices,
            name: i18n::text("devices-title").into(),
            icon: "key-round",
            ..about
        }
    } else {
        about
    });
    rows.extend(trial::logs_name().map(|name| Row {
        id: Category::Logs,
        name,
        icon: "file-text",
        tile: NEUTRAL_600,
        value: String::new(),
        default: false,
        words: String::new(),
    }));
    rows.extend(trial::monitor_name().map(|name| Row {
        id: Category::Monitor,
        name,
        icon: "gauge",
        tile: NEUTRAL_600,
        value: String::new(),
        default: false,
        words: String::new(),
    }));
    rows
}

/// The rows of the agents' categories: Claude Code's, and those of the agents some working server can start.
pub(super) fn agent_rows(live: &Live) -> Vec<Row> {
    let server = live.machines.server.as_ref();
    let machines = &live.machines.list;
    let default_agent = server
        .and_then(|s| s.default_agent.as_deref())
        .filter(|_| shows_default_agent(live));
    let mut rows = Vec::new();
    if let Some(server) = server {
        let model = default_model_name(machines, server.default_model.as_deref());
        let effort = EFFORTS
            .iter()
            .find(|(id, ..)| Some(*id) == server.default_effort.as_deref())
            .map(|(_, name, _)| *name);
        rows.push(Row {
            id: Category::Claude,
            name: agent_name(CLAUDE).into(),
            icon: "square-terminal",
            tile: ORANGE_700,
            value: defaults_text(CLAUDE, model.as_deref(), effort),
            default: default_agent == Some(CLAUDE),
            words: String::new(),
        });
    }
    if let Some(defaults) = server.and_then(|s| s.agent_defaults.as_ref()) {
        rows.extend(
            OTHER_AGENTS
                .into_iter()
                .filter(|agent| offers(machines, agent))
                .map(|agent| {
                    let saved = defaults.get(agent);
                    let model = saved.and_then(|saved| saved.model.as_deref());
                    let effort = saved.and_then(|saved| saved.effort.as_deref());
                    let models = agent_models(machines, agent);
                    let listed = models.iter().find(|m| Some(m.id.as_str()) == model);
                    let levels = agent_efforts(&models, model);
                    let effort = if listed.is_some_and(|m| m.efforts.is_empty()) {
                        Some(i18n::text("settings-no-effort"))
                    } else {
                        effort.filter(|effort| levels.contains(effort)).map(agent_effort_name)
                    };
                    Row {
                        id: Category::of_agent(agent),
                        name: agent_name(agent).into(),
                        icon: "code-xml",
                        tile: match agent {
                            ANTIGRAVITY => INDIGO_600,
                            QWEN => VIOLET_700,
                            _ => EMERALD_700,
                        },
                        value: defaults_text(agent, listed.map(|m| m.name.as_str()).or(model), effort.as_deref()),
                        default: default_agent == Some(agent),
                        words: String::new(),
                    }
                }),
        );
    }
    rows
}

/// 「既定」, in the place of `agents`, their rows: found by all these are, and by the names of the models to pick. None
/// where they are none.
fn defaults_row(agents: &[Row], live: &Live) -> Option<Row> {
    if agents.is_empty() {
        return None;
    }
    let machines = &live.machines.list;
    let words = (agents.iter())
        .flat_map(|row| [row.name.to_string(), row.value.clone(), row.id.words().into_owned()])
        .chain(default_catalog(machines).into_iter().flatten().map(|m| m.display_name))
        .chain(
            (OTHER_AGENTS.into_iter())
                .filter(|agent| offers(machines, agent))
                .flat_map(|agent| agent_models(machines, agent))
                .map(|m| m.name.clone()),
        )
        .collect::<Vec<_>>()
        .join(" ");
    Some(Row {
        id: Category::Defaults,
        name: i18n::text("common-default").into(),
        icon: "bot",
        tile: ORANGE_700,
        value: String::new(),
        default: false,
        words,
    })
}

/// What a row says of an agent's default model and effort level: both its own, the agent's own default.
fn defaults_text(agent: &str, model: Option<&str>, effort: Option<&str>) -> String {
    if model.is_none() && effort.is_none() {
        return i18n::text_with("settings-agent-default", [("agent", agent_name(agent).into())]);
    }
    let default = i18n::text("common-default");
    i18n::dotted([model.unwrap_or(&default), effort.unwrap_or(&default)])
}

/// The full-width katakana of the half-width ones U+FF66 to U+FF9D, in order (NFKC's).
const HALF_KANA: [char; 56] = not_shown!([
    'ヲ', 'ァ', 'ィ', 'ゥ', 'ェ', 'ォ', 'ャ', 'ュ', 'ョ', 'ッ', 'ー', 'ア', 'イ', 'ウ', 'エ', 'オ', 'カ', 'キ', 'ク',
    'ケ', 'コ', 'サ', 'シ', 'ス', 'セ', 'ソ', 'タ', 'チ', 'ツ', 'テ', 'ト', 'ナ', 'ニ', 'ヌ', 'ネ', 'ノ', 'ハ', 'ヒ',
    'フ', 'ヘ', 'ホ', 'マ', 'ミ', 'ム', 'メ', 'モ', 'ヤ', 'ユ', 'ヨ', 'ラ', 'リ', 'ル', 'レ', 'ロ', 'ワ', 'ン',
]);

/// `kana` with its (han)dakuten, as NFKC composes them: ｶﾞ to ガ, ﾊﾟ to パ, ｳﾞ to ヴ. None where there is no such letter.
fn voiced(kana: char, mark: char) -> Option<char> {
    let code = u32::from(kana);
    let shifted = |by| char::from_u32(code + by);
    not_shown!(match (kana, mark) {
        ('ウ', '\u{ff9e}') => Some('ヴ'),
        (_, '\u{ff9e}') if "カキクケコサシスセソタチツテト".contains(kana) => shifted(1),
        ('ハ'..='ホ', '\u{ff9e}') if (code - u32::from('ハ')) % 3 == 0 => shifted(1),
        ('ハ'..='ホ', '\u{ff9f}') if (code - u32::from('ハ')) % 3 == 0 => shifted(2),
        _ => None,
    })
}

/// `text` to be searched, as gasho-web's `normalize("NFKC").toLowerCase()` folds it for Japanese: full-width letters,
/// digits and spaces as half-width ones, half-width katakana as full-width ones (with their (han)dakuten), circled
/// numbers as digits, and in lower case.
fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    for c in text.chars() {
        let c = not_shown!(match c {
            '\u{3000}' => ' ',
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(u32::from(c) - 0xfee0).unwrap_or(c),
            '\u{ff66}'..='\u{ff9d}' => HALF_KANA[(u32::from(c) - 0xff66) as usize],
            '\u{ff9e}' | '\u{ff9f}' => {
                let composed = folded.chars().last().and_then(|last| voiced(last, c));
                if let Some(composed) = composed {
                    folded.pop();
                    folded.push(composed);
                } else {
                    folded.push(if c == '\u{ff9e}' { '\u{3099}' } else { '\u{309a}' });
                }
                continue;
            }
            '\u{ff61}' => '。',
            '\u{ff62}' => '「',
            '\u{ff63}' => '」',
            '\u{ff64}' => '、',
            '\u{ff65}' => '・',
            // ① to ⑳.
            '\u{2460}'..='\u{2473}' => {
                folded.push_str(&(u32::from(c) - 0x245f).to_string());
                continue;
            }
            c => c,
        });
        folded.extend(c.to_lowercase());
    }
    folded
}

/// Whether every word of `query` is in one of `texts`, as gasho-web's `matchesQuery`. An empty query finds all.
pub(super) fn matches_query(query: &str, texts: &[&str]) -> bool {
    let hay = fold(&texts.join(" "));
    fold(query).split_whitespace().all(|word| hay.contains(word))
}

/// The categories found by `query`: by their names, what they are set to, and their settings' names.
pub(super) fn search<'a>(rows: &'a [Row], query: &str) -> Vec<&'a Row> {
    rows.iter()
        .filter(|row| matches_query(query, &[&row.name, &row.value, &row.id.words(), &row.words]))
        .collect()
}

/// The categories in the groups they are listed in, under the ids of their headings; one group while searched for.
pub(super) fn groups<'a>(found: &[&'a Row], searching: bool) -> Vec<(Option<&'static str>, Vec<&'a Row>)> {
    if searching {
        return vec![(None, found.to_vec())];
    }
    GROUPS
        .iter()
        .map(|(title, ids)| {
            (
                *title,
                found.iter().copied().filter(|row| ids.contains(&row.id)).collect(),
            )
        })
        .filter(|(_, rows): &(_, Vec<_>)| !rows.is_empty())
        .collect()
}

pub(super) fn query(fields: &SettingsFields, cx: &App) -> String {
    fields[SettingsField::Query].read(cx).text().to_owned()
}

impl Root {
    pub(super) fn pick_settings_category(&mut self, category: Category, cx: &mut Context<Self>) {
        self.change_settings(cx, |settings| settings.nav.category = Some(category));
        trial::settings_category_picked(self, cx);
        cx.notify();
    }

    /// From a category's sections back to the list, on a narrow window.
    pub(super) fn settings_list(&mut self, cx: &mut Context<Self>) {
        self.change_settings(cx, |settings| settings.nav.category = None);
        trial::settings_category_picked(self, cx);
        cx.notify();
    }

    /// Back to the screen the settings were opened from.
    pub(in crate::ui) fn leave_settings(&mut self, cx: &mut Context<Self>) {
        let from = self.settings_page(cx).nav.from.clone().unwrap_or(Route::Home);
        self.go(from, cx);
    }

    /// Enter in 「設定を探す」 opens the first category found.
    pub(in crate::ui) fn open_found_setting(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let rows = categories(
            live,
            self.chat_text_size,
            &self.notify,
            self.ctrl_enter_send,
            trial::language_summary_of(self),
        );
        if let Some(first) = search(&rows, &query(&self.settings.read(cx).fields, cx)).first() {
            let id = first.id;
            self.pick_settings_category(id, cx);
        }
    }

    /// The settings' own fields shown, in Tab order: 「設定を探す」 while it is shown (in the sidebar on a wide window, or
    /// in the dialog the settings are in, over the list on a narrow one) and the headings' while their category is. None
    /// under a dialog or the palette.
    pub(in crate::ui) fn settings_fields(&self, cx: &App) -> &'static [SettingsField] {
        use SettingsField::{HeadingNew, HeadingTitle, Query};

        let Screen::Connected(live) = &self.screen else {
            return &[];
        };
        if self.palette_open(cx) || self.dialog_open(cx) || !trial::settings_shown(self) {
            return &[];
        }
        let settings = self.settings_page(cx);
        let rows = categories(
            live,
            self.chat_text_size,
            &self.notify,
            self.ctrl_enter_send,
            trial::language_summary_of(self),
        );
        let narrow = trial::settings_narrow(&self.sidebar);
        let shown = settings.nav.shown(&rows, narrow);
        let search = if narrow {
            shown.is_none()
        } else {
            trial::SETTINGS_MODAL || !self.sidebar.collapsed
        };
        let headings = shown.is_some_and(|row| row.id == Category::Sidebar) && headings(live).is_some();
        match (search, headings, settings.renaming.is_some()) {
            (true, true, true) => &[Query, HeadingTitle, HeadingNew],
            (true, true, false) => &[Query, HeadingNew],
            (false, true, true) => &[HeadingTitle, HeadingNew],
            (false, true, false) => &[HeadingNew],
            (true, false, _) => &[Query],
            (false, false, _) => &[],
        }
    }
}

/// The page of the settings: the sections of the category shown, or, on a narrow window, the list of the categories
/// first.
pub(super) fn render(page: &Page, cx: &Context<Root>) -> AnyElement {
    let rows = categories(
        page.live,
        page.size,
        page.notify,
        page.ctrl_enter_send,
        trial::language_summary(page),
    );
    let Some(shown) = page.settings.nav.shown(&rows, page.narrow) else {
        return list(page, &rows, cx);
    };
    let mut items = Vec::new();
    if page.narrow {
        items.push(div().child(back(
            "settings-to-list",
            i18n::text("settings-title").into(),
            &page.settings.stops.get("settings-to-list", cx),
            act(cx, |this, _, cx| this.settings_list(cx)),
        )));
    }
    items.push(
        div().flex().flex_wrap().items_center().gap_x_3().gap_y_1().child(
            div()
                .tw_text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .child(shown.name.clone()),
        ),
    );
    let before = items.len();
    items.extend(sections(page, shown.id, cx));
    // gasho-web's `gap-5 p-4 md:px-8 md:py-10`.
    let pad = if page.narrow { (16., 16.) } else { (32., 40.) };
    scrolled_page(("settings", shown.id as usize), page, pad, 20., items, before).into_any_element()
}

/// A narrow window's first page of the settings: the categories, to be searched, each opening its sections.
fn list(page: &Page, rows: &[Row], cx: &Context<Root>) -> AnyElement {
    let query = query(page.fields, cx);
    let found = search(rows, &query);
    div()
        .id("settings-list")
        .flex_1()
        .min_w_0()
        .h_full()
        .scroll_down()
        .child(
            div()
                .mx_auto()
                .w_full()
                .max_w(px(576.))
                .p_4()
                .flex()
                .flex_col()
                .gap_3()
                .child(back(
                    "settings-back",
                    i18n::text("common-back").into(),
                    &page.settings.stops.get("settings-back", cx),
                    act(cx, |this, _, cx| this.leave_settings(cx)),
                ))
                .child(
                    div()
                        .px_1()
                        .tw_text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::text("settings-title")),
                )
                .child(search_field(page.fields, cx))
                .children(
                    groups(&found, !query.trim().is_empty())
                        .into_iter()
                        .map(|(title, rows)| {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .when_some(title, |b, title| {
                                    b.child(
                                        div()
                                            .px_2()
                                            .pb_1()
                                            .tw_text_xs()
                                            .text_color(MUTED_FG())
                                            .child(i18n::text(title)),
                                    )
                                })
                                .children(rows.into_iter().map(|row| list_row(row, page, cx)))
                        }),
                )
                .when(found.is_empty(), |b| b.child(none_found().px_2())),
        )
        .scrollbars()
        .into_any_element()
}

/// A category of the list, which the keys come to by Tab as gasho-web's button, and press by Enter or Space.
fn list_row(row: &Row, page: &Page, cx: &Context<Root>) -> AnyElement {
    let id = row.id;
    let row = div()
        .id(("settings-category", id as usize))
        .min_h(px(52.))
        .flex()
        .items_center()
        .gap_3()
        .px_2()
        .py(px(6.))
        .rounded(px(RADIUS_XL))
        .cursor_pointer()
        .hover_now(|b| b.bg(row_hover_bg(HIGHLIGHT())))
        .child(tile(row, 32., 18.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(name(row).tw_text_sm().font_weight(FontWeight::MEDIUM))
                .child(
                    div()
                        .truncate()
                        .tw_text_xs()
                        .text_color(MUTED_ON_GRAY())
                        .child(row.value.clone()),
                ),
        )
        .child(icon("chevron-right", 16., MUTED_FG()));
    pressable(
        row,
        &page.settings.stops.get(category_stop(id), cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.pick_settings_category(id, cx))),
    )
}

/// The stop of the category `id`, in the list and in the sidebar.
pub(super) fn category_stop(id: Category) -> String {
    format!("settings-category-{}", id as usize)
}

/// The category row of the sidebar open: the one shown, whose ground glides to it.
pub(super) fn open_row(page: &Page) -> Option<SharedString> {
    let rows = categories(
        page.live,
        page.size,
        page.notify,
        page.ctrl_enter_send,
        trial::language_summary(page),
    );
    page.settings
        .nav
        .shown(&rows, false)
        .map(|row| SharedString::from(category_stop(row.id)))
}

/// The top of the sidebar's content while the settings are open on a wide window: 「戻る」, and, not while folded to its
/// icons, the title and 「設定を探す」. The part of the sidebar that stays has 8 of room around its content, which this has
/// in its own.
pub(super) fn render_sidebar_top(page: &Page, look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    let collapsed = look.collapsed;
    let rows = categories(
        page.live,
        page.size,
        page.notify,
        page.ctrl_enter_send,
        trial::language_summary(page),
    );
    let query = query(page.fields, cx);
    let found = search(&rows, &query);
    // The narrow window's list has its own 「戻る」 in place of this one: the two are not drawn at once.
    let header = div()
        .h(px(56.))
        .flex_none()
        .flex()
        .items_center()
        .px_2()
        .child(pressable(
            button_row("settings-back", false)
                .flex_1()
                .child(slot(icon("chevron-left", 18., MUTED_FG())))
                .when(!collapsed, |b| b.child(i18n::text("common-back"))),
            &page.settings.stops.get("settings-back", cx),
            BUTTON_KEYS,
            Some(act(cx, |this, _, cx| this.leave_settings(cx))),
        ));
    div()
        .mx(px(-8.))
        .mt(px(-8.))
        .child(header)
        .when(!collapsed, |b| {
            b.child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_2()
                    .pb_2()
                    .child(
                        div()
                            .px(px(10.))
                            .tw_text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(FOREGROUND())
                            .child(i18n::text("settings-title")),
                    )
                    .child(search_field(page.fields, cx))
                    .when(found.is_empty(), |b| b.child(none_found().px(px(10.)))),
            )
        })
        .into_any_element()
}

/// `row`, which the keys come to by `focus`, doing `act` when pressed or when one of [`BUTTON_KEYS`] goes down, as
/// [`pressable`] does a button: the click GPUI sends as Enter or Space is let go is left alone, the key having acted as
/// it went down.
fn pressed_row(row: SidebarRow, focus: &FocusHandle, act: impl Fn(&mut Window, &mut App) + 'static) -> SidebarRow {
    let act = Rc::new(act);
    let by_key = act.clone();
    row.focus_handle(focus)
        .on_click(move |event, window, cx| {
            if !event.is_keyboard() {
                act(window, cx);
            }
        })
        .on_key_down(move |event, window, cx| {
            if !event.is_held
                && !event.keystroke.modifiers.modified()
                && BUTTON_KEYS.contains(&event.keystroke.key.as_str())
            {
                by_key(window, cx);
                cx.stop_propagation();
            }
        })
}

/// The categories as searched for, in the list of the sidebar while the settings are open on a wide window; they move
/// as the sidebar's rows do.
pub(super) fn render_sidebar_list(page: &Page, active: &str, look: &SidebarLook, cx: &Context<Root>) -> AnyElement {
    let (collapsed, labels) = (look.collapsed, look.labels);
    let rows = categories(
        page.live,
        page.size,
        page.notify,
        page.ctrl_enter_send,
        trial::language_summary(page),
    );
    let query = query(page.fields, cx);
    let found = search(&rows, &query);
    let item = |row: &Row| {
        let id = row.id;
        // gasho-web's sidebar item with a description (`min-h-9 py-1`), its badge at its right end.
        let key = category_stop(id);
        let current = active == key;
        let row = item_row(look, key, None)
            .py_1()
            // Into the row's padding, as gasho-web's tile (`-mx-1`): folded, it stays where the row's icons are.
            .child(tile(row, 28., 16.).mx(px(-4.)))
            .when(!collapsed || labels > 0., |b| {
                b.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .opacity(labels)
                        .child(
                            div()
                                .truncate()
                                .when(current, |b| b.text_color(selected_fg(FOREGROUND())))
                                .child(row.name.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(16.))
                                .text_color(if current {
                                    selected_subtle_fg(SUBTLE_ON_GRAY())
                                } else {
                                    SUBTLE_ON_GRAY()
                                })
                                .child(row.value.clone()),
                        ),
                )
                .when(row.default, |b| b.child(default_badge().opacity(labels)))
            });
        pressed_row(
            row,
            &page.settings.stops.get(category_stop(id), cx),
            act(cx, move |this, _, cx| this.pick_settings_category(id, cx)),
        )
    };
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(touch::across("settings-across"))
        .children(
            groups(&found, !query.trim().is_empty())
                .into_iter()
                .map(|(title, rows)| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .when_some(title.filter(|_| !collapsed), |b, title| {
                            b.child(
                                div()
                                    .px(px(10.))
                                    .pt_4()
                                    .pb_1()
                                    .tw_text_xs()
                                    .text_color(SUBTLE_FG())
                                    .child(i18n::text(title)),
                            )
                        })
                        .children(rows.into_iter().map(item))
                }),
        )
        .into_any_element()
}

/// A category's name, with 「既定」 on the default agent's.
fn name(row: &Row) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(div().truncate().child(row.name.clone()))
        .when(row.default, |b| b.child(default_badge()))
}

/// 「既定」 on the default agent's category, and on its section of [`Category::Defaults`] (`rounded-md bg-neutral-800
/// px-1.5 text-[11px] text-neutral-300`).
pub(super) fn default_badge() -> Div {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(RADIUS_MD))
        .bg(SECONDARY())
        .text_size(px(11.))
        .text_color(NEUTRAL_300())
        .child(i18n::text("common-default"))
}

/// A category's icon on its tile.
fn tile(row: &Row, size: f32, glyph: f32) -> Div {
    div()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .bg(rgb(row.tile))
        .child(icon(row.icon, glyph, rgb(0xffffff)))
}

pub(super) fn search_field(fields: &SettingsFields, cx: &Context<Root>) -> SearchBar {
    search_bar(
        "settings-search",
        &fields[SettingsField::Query],
        cx.listener(|this, _, window, cx| {
            this.set_settings_field(SettingsField::Query, "", cx);
            window.focus(&this.settings_field_focus(SettingsField::Query, cx), cx);
            cx.notify();
        }),
    )
}

pub(super) fn none_found() -> Div {
    div()
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(i18n::text("settings-none-found"))
}

/// A link back, over a page: to the list (「設定」) or to the screen the settings were opened from (「戻る」), a button
/// the keys come to by `focus` that does `back` (gasho-web's `button`).
pub(super) fn back(
    id: &'static str,
    label: SharedString,
    focus: &FocusHandle,
    back: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    // In a row of its own, so that it is as wide as its label.
    div().flex().child(pressable(
        div()
            .id(id)
            .debug_selector(move || id.to_owned())
            .flex()
            .items_center()
            .gap_1()
            .h(px(36.))
            .pl_1()
            .pr(px(10.))
            .rounded(px(RADIUS_MD))
            .cursor_pointer()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .hover_now(|b| b.text_color(FOREGROUND()))
            .child(icon("chevron-left", 18., MUTED_FG()))
            .child(label),
        focus,
        BUTTON_KEYS,
        Some(back),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: Category, name: &'static str, value: &str) -> Row {
        Row {
            id,
            name: name.into(),
            icon: "info",
            tile: 0,
            value: value.to_owned(),
            default: false,
            words: String::new(),
        }
    }

    fn ids(rows: &[&Row]) -> Vec<Category> {
        rows.iter().map(|row| row.id).collect()
    }

    #[test]
    fn the_categories_are_found_by_every_word_typed_in_any_width_and_case() {
        let rows = [
            row(Category::Display, "表示", "会話の文字 15px"),
            row(Category::Notify, "通知", "オフ"),
            row(Category::Claude, "Claude Code", "Opus・High"),
            row(Category::About, "バージョン", "gasho-gpui 1.0.0"),
        ];
        // By its name, what it is set to, and its settings' names.
        assert_eq!(
            ids(&search(&rows, "")),
            [Category::Display, Category::Notify, Category::Claude, Category::About]
        );
        assert_eq!(ids(&search(&rows, "通知")), [Category::Notify]);
        assert_eq!(ids(&search(&rows, "opus")), [Category::Claude]);
        assert_eq!(ids(&search(&rows, "ＥＦＦＯＲＴ　ｆａｂｌｅ")), [Category::Claude]);
        assert_eq!(ids(&search(&rows, "15px 見本")), [Category::Display]);
        assert_eq!(ids(&search(&rows, "ベル")), [Category::Notify]);
        assert_eq!(ids(&search(&rows, "プラグインの API")), [Category::About]);
        // NFKC, as gasho-web's: half-width katakana, with their (han)dakuten, and circled numbers.
        assert_eq!(ids(&search(&rows, "ｵﾌ")), [Category::Notify]);
        assert_eq!(ids(&search(&rows, "ﾊﾞｰｼﾞｮﾝ")), [Category::About]);
        assert_eq!(fold("ｶﾞｷﾞﾂﾞﾃﾞﾄﾞﾊﾟﾋﾟﾌﾞｳﾞﾝﾞ①⑳｡"), "ガギヅデドパピブヴン\u{3099}120。");
        assert_eq!(ids(&search(&rows, "gasho-gpui")), [Category::About]);
        assert!(search(&rows, "見本 バージョン").is_empty());
    }

    #[test]
    fn the_categories_are_grouped_as_on_gasho_web_but_while_searched_for() {
        let rows = [
            row(Category::Display, "表示", ""),
            row(Category::Claude, "Claude Code", ""),
            row(Category::Codex, "Codex", ""),
            row(Category::About, "バージョン", ""),
        ];
        let found: Vec<&Row> = rows.iter().collect();
        let listed: Vec<_> = groups(&found, false)
            .into_iter()
            .map(|(title, rows)| (title, ids(&rows)))
            .collect();
        assert_eq!(
            listed,
            [
                (None, vec![Category::Display]),
                (Some(AGENTS_HEADING), vec![Category::Claude, Category::Codex]),
                (None, vec![Category::About]),
            ]
        );
        let searched = groups(&found, true);
        assert_eq!(searched.len(), 1);
        assert_eq!(searched[0].0, None);
        assert_eq!(ids(&searched[0].1), ids(&found));
    }

    #[test]
    fn the_category_shown_is_the_one_picked_or_the_first_on_a_wide_window() {
        let rows = [
            row(Category::Display, "表示", ""),
            row(Category::About, "バージョン", ""),
        ];
        let mut nav = Nav::default();
        assert_eq!(nav.shown(&rows, false).map(|r| r.id), Some(Category::Display));
        assert!(nav.shown(&rows, true).is_none());
        nav.category = Some(Category::About);
        assert_eq!(nav.shown(&rows, true).map(|r| r.id), Some(Category::About));
        // One no longer listed is not shown.
        nav.category = Some(Category::Codex);
        assert_eq!(nav.shown(&rows, false).map(|r| r.id), Some(Category::Display));
        assert!(nav.shown(&rows, true).is_none());
        nav.open(None);
        assert!(nav.category.is_none());
    }

    // Gasho's: Gasho Canary's settings are over the screen they are opened from (`modal::tests`).
    #[cfg(all(target_os = "linux", not(feature = "canary")))]
    #[test]
    fn the_settings_open_at_their_categories_and_go_back_where_they_were_opened() {
        use serde_json::json;

        use super::super::super::{Screen, tests::root_for_test};
        use super::super::{render as render_page, replaces_list};

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let opened_from = live.route.clone();
                live.machines.server =
                    Some(serde_json::from_value(json!({"headings": [], "defaultAgent": "claude"})).unwrap());
                let shown = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let rows = categories(
                        live,
                        root.chat_text_size,
                        &root.notify,
                        root.ctrl_enter_send,
                        trial::language_summary_of(root),
                    );
                    root.settings_page(cx)
                        .nav
                        .shown(&rows, root.sidebar.narrow)
                        .map(|row| row.id)
                };
                // Every page of it is drawn, and the sidebar is the categories' on a wide window only.
                let draws = |root: &Root, cx: &Context<Root>| {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let page = root.settings_drawn(live, root.settings.read(cx), cx);
                    render_page(&page, cx);
                    replaces_list(&page)
                };

                // The first category: 「一般」 in Gasho Canary, where it has 「Ctrl+Enter で送信する」, 「表示」 in Gasho.
                let first = if gasho_gpui::trial::CTRL_ENTER_SEND {
                    Category::General
                } else {
                    Category::Display
                };
                root.set_settings_field(SettingsField::Query, "前に探したもの", cx);
                root.go(Route::Settings, cx);
                assert_eq!(root.settings.read(cx).fields[SettingsField::Query].read(cx).text(), "");
                // A wide window: the first category, and 「設定を探す」 in the sidebar.
                assert_eq!(shown(root, cx), Some(first));
                assert_eq!(root.settings_fields(cx), [SettingsField::Query]);
                assert!(draws(root, cx));
                root.pick_settings_category(Category::Sidebar, cx);
                assert_eq!(
                    root.settings_fields(cx),
                    [SettingsField::Query, SettingsField::HeadingNew]
                );
                root.set_settings_field(SettingsField::Query, "ホームに出す", cx);
                root.open_found_setting(cx);
                assert_eq!(shown(root, cx), Some(Category::Notify));
                assert!(draws(root, cx));
                // Opened again from the sidebar, at the first category; where they were opened from stays.
                root.go(Route::Settings, cx);
                assert_eq!(shown(root, cx), Some(first));
                assert_eq!(
                    root.settings.read(cx).fields[SettingsField::Query].read(cx).text(),
                    "ホームに出す"
                );

                // A narrow window: the list first, a category alone, and back to the list.
                root.sidebar.narrow = true;
                assert_eq!(shown(root, cx), None);
                assert_eq!(root.settings_fields(cx), [SettingsField::Query]);
                assert!(!draws(root, cx));
                root.pick_settings_category(Category::Sidebar, cx);
                assert_eq!(shown(root, cx), Some(Category::Sidebar));
                assert_eq!(root.settings_fields(cx), [SettingsField::HeadingNew]);
                assert!(!draws(root, cx));
                root.settings_list(cx);
                assert_eq!(shown(root, cx), None);
                root.leave_settings(cx);
                assert!(matches!(&root.screen, Screen::Connected(live) if live.route == opened_from));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // Gasho Canary has 「テーマ」 in 「表示」 (theme-setting) and 「言語」 as its own category (display-language,
    // 4rtofl/Gasho.Epic#2179), and Gasho has neither.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_themes_and_the_languages_are_found_in_display() {
        use gasho_gpui::i18n::{ENGLISH, JAPANESE, use_language_on_this_thread};

        use super::super::super::{Screen, tests::root_for_test};

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let found = |query: &str| {
                    let rows = categories(
                        live,
                        root.chat_text_size,
                        &root.notify,
                        root.ctrl_enter_send,
                        trial::language_summary_of(root),
                    );
                    ids(&search(&rows, query))
                };
                let in_display = |query: &str| found(query).contains(&Category::Display);
                let in_language = |query: &str| found(query).contains(&Category::Language);
                for query in ["テーマ", "配色", "ayu Dark", "Tokyo Night"] {
                    assert_eq!(in_display(query), cfg!(feature = "canary"), "{query}");
                    assert!(!in_language(query), "{query}");
                }
                // "ayu" matches "Bahasa Melayu" by substring, so check Display alone.
                assert_eq!(in_display("ayu"), cfg!(feature = "canary"), "ayu");
                for query in ["言語", "Language", "English", "日本語", "英語", "Japanese", "toki pona"] {
                    assert_eq!(in_language(query), cfg!(feature = "canary"), "{query}");
                    assert!(!in_display(query), "{query}");
                }
                #[cfg(feature = "canary")]
                for language in gasho_gpui::trial::LANGUAGES {
                    for name in [
                        Cow::from(language.name),
                        language.name_in(&JAPANESE),
                        language.name_in(&ENGLISH),
                    ] {
                        assert!(in_language(&name), "{name}");
                        assert!(!in_display(&name), "{name}");
                    }
                }
                assert!(in_display("会話の文字の大きさ") && !in_display("text size"));
                use_language_on_this_thread(&ENGLISH);
                assert!(in_display("text size") && !in_display("会話の文字の大きさ"));
                assert_eq!(in_display("color scheme"), cfg!(feature = "canary"));
                use_language_on_this_thread(&JAPANESE);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#1290
    #[cfg(target_os = "linux")]
    #[test]
    fn the_settings_are_found_by_their_names_in_the_language_used() {
        use gasho_gpui::i18n::{ENGLISH, JAPANESE, use_language_on_this_thread};
        use serde_json::json;

        use super::super::super::{Screen, tests::root_for_test};

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.server = Some(serde_json::from_value(json!({"headings": []})).unwrap());
                } else {
                    panic!("expected connected screen");
                }
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let found = |query: &str| {
                    let rows = categories(
                        live,
                        root.chat_text_size,
                        &root.notify,
                        root.ctrl_enter_send,
                        trial::language_summary_of(root),
                    );
                    ids(&search(&rows, query))
                };
                use_language_on_this_thread(&ENGLISH);
                for (query, category) in [
                    ("notifications", Category::Notify),
                    // In one category with the other agents, in the settings Gasho Canary has in a dialog.
                    ("default model", Category::Claude.listed()),
                    ("headings", Category::Sidebar),
                    // 「バージョン」 is in 「端末」 there too.
                    (
                        "version",
                        if trial::DEVICES_IN_SETTINGS {
                            Category::Devices
                        } else {
                            Category::About
                        },
                    ),
                ] {
                    assert!(found(query).contains(&category), "{query}: {:?}", found(query));
                }
                assert!(found("通知").is_empty());
                use_language_on_this_thread(&JAPANESE);
                assert!(found("通知").contains(&Category::Notify) && found("headings").is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// Draws every category of the settings on a wide and a narrow window, and checks that what is in each card
    /// takes the card's width and stays in it (4rtofl/Gasho.GPUI#227).
    #[cfg(target_os = "linux")]
    #[test]
    fn every_category_s_settings_fit_their_cards() {
        use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, size};
        use serde_json::json;

        use super::super::super::{Screen, parts::window_for_test, tests::root_for_test};
        use super::super::Section;

        fn bounds(cx: &mut VisualTestContext, selector: String) -> Bounds<Pixels> {
            let leaked: &'static str = selector.leak();
            cx.debug_bounds(leaked)
                .unwrap_or_else(|| panic!("{leaked} is not drawn"))
        }

        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.notify.enabled = true;
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.server = Some(
                serde_json::from_value(json!({
                    "version": "1.0.0", "headings": [], "defaultAgent": "claude", "homeNotificationKinds": ["done"],
                    "agentDefaults": {}
                }))
                .unwrap(),
            );
            let models = json!([
                {"id": "neon", "name": "Gemini 4 Neon", "efforts": ["low", "high"]},
                {"id": "orchestrator", "name": "Orchestrator (Neon)", "efforts": ["low", "medium"]},
                {"id": "flash", "name": "Gemini 4 Neon Flash", "efforts": []},
                {"id": "sonnet", "name": "Claude Sonnet 5.5 (Thinking)", "efforts": []},
                {"id": "opus", "name": "Claude Opus 5.5 (Thinking)", "efforts": []},
                {"id": "gpt", "name": "GPT-OSS 240B (Medium)", "efforts": []}
            ]);
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "作業用のとても長い名前のマシン", "connected": true, "agents": {
                    "codex": {"canLaunch": true, "models": models},
                    "antigravity": {"canLaunch": true, "models": models},
                    "qwen": {"canLaunch": true, "models": models}
                }
            }]))
            .unwrap();
            root.go(Route::Settings, cx);
            root
        });
        let key = |section: Section| (section as usize).to_string();
        // The cards of each category, by what names them: a section's number, or the card's own name.
        let shown: [(Category, Vec<String>); 9] = [
            (
                Category::Display,
                // 「テーマ」 is Gasho Canary's alone (theme-setting).
                if cfg!(feature = "canary") {
                    vec!["theme".into(), key(Section::Text)]
                } else {
                    vec![key(Section::Text)]
                },
            ),
            (Category::Language, vec!["language".into()]),
            (Category::Notify, vec![key(Section::Notify), key(Section::Home)]),
            (
                Category::Claude,
                vec!["default-agent-claude".into(), key(Section::Model), key(Section::Effort)],
            ),
            (
                Category::Codex,
                vec!["default-agent-codex".into(), key(Section::Codex), "codex-effort".into()],
            ),
            (
                Category::Antigravity,
                vec![
                    "default-agent-antigravity".into(),
                    key(Section::Antigravity),
                    "antigravity-effort".into(),
                ],
            ),
            (
                Category::Qwen,
                vec!["default-agent-qwen".into(), key(Section::Qwen), "qwen-effort".into()],
            ),
            (Category::Sidebar, vec![key(Section::Headings)]),
            (Category::About, vec![key(Section::Versions)]),
        ];
        // Gasho offers no Qwen Code (the trial feature qwen-code) and no language picker (display-language). Gasho
        // Canary's settings have the agents in one, without cards (`modal::tests`).
        let shown: Vec<_> = (shown.into_iter())
            .filter(|(category, _)| cfg!(feature = "canary") || !matches!(category, Category::Language))
            .filter(|(category, _)| gasho_gpui::trial::offers_agent(QWEN) || !matches!(category, Category::Qwen))
            .filter(|(category, _)| category.listed() == *category)
            // 「端末」 has its own (`machines::tests`).
            .filter(|(category, _)| !trial::DEVICES_IN_SETTINGS || !matches!(category, Category::About))
            .collect();
        // A card's padding is 16px on each side, and its border, which Gasho Canary's has none of, 1px.
        let beside = if trial::SETTINGS_MODAL { 32. } else { 34. };
        for width in [2464., 480.] {
            cx.simulate_resize(size(px(width), px(1400.)));
            for (category, cards) in &shown {
                let category = *category;
                for _ in 0..2 {
                    root.update(cx, |root, cx| root.pick_settings_category(category, cx));
                    cx.run_until_parked();
                }
                let at = format!("{category:?} at {width}px");
                for name in cards {
                    let card = bounds(cx, format!("settings-card-{name}"));
                    // Also tells a card left from a wider window, which the bounds drawn keep.
                    assert!(
                        card.right() <= px(width),
                        "{name}'s card runs out of the window in {at}"
                    );
                    if let Some(body) = cx.debug_bounds(format!("settings-body-{name}").leak()) {
                        assert_eq!(body.size.width, card.size.width - px(beside), "{name}'s body in {at}");
                    } else {
                        assert!(name.starts_with("default-agent-"), "{name}'s body is not drawn in {at}");
                    }
                    if let Some(action) = cx.debug_bounds(format!("settings-action-{name}").leak()) {
                        assert!(
                            action.right() <= card.right(),
                            "{name}'s summary runs out of the card in {at}"
                        );
                    }
                }
                let body = |cx: &mut VisualTestContext, name: &str| bounds(cx, format!("settings-body-{name}"));
                // The Effort tabs' bar takes the whole width of the body, as gasho-web's in its block.
                let tabs = match category {
                    Category::Claude => Some(("effort-bar", key(Section::Effort))),
                    Category::Codex => Some(("agent-effort-bar", "codex-effort".to_owned())),
                    Category::Antigravity => Some(("agent-effort-bar", "antigravity-effort".to_owned())),
                    Category::Qwen => Some(("agent-effort-bar", "qwen-effort".to_owned())),
                    _ => None,
                };
                if let Some((bar, name)) = tabs {
                    let (bar, body) = (bounds(cx, bar.to_owned()), body(cx, &name));
                    assert_eq!(
                        (bar.left(), bar.right()),
                        (body.left(), body.right()),
                        "the Effort tabs in {at}"
                    );
                }
                match category {
                    Category::Notify => {
                        for (section, name) in [(Section::Notify, "notify-kind"), (Section::Home, "home-kind")] {
                            let body = body(cx, &key(section));
                            for index in 0..gasho_gpui::notify::KINDS.len() {
                                let kind = bounds(cx, format!("{name}-{index}"));
                                // Beside its switch, and not squeezed to a letter a line.
                                assert!(
                                    kind.size.width > body.size.width / 2.,
                                    "{name}-{index} in {at}: {kind:?}"
                                );
                                assert!(kind.size.height < px(60.), "{name}-{index} in {at}: {kind:?}");
                                assert!(kind.right() <= body.right(), "{name}-{index} in {at}: {kind:?}");
                            }
                        }
                    }
                    Category::Sidebar => {
                        let new = bounds(cx, "heading-new".to_owned());
                        let body = body(cx, &key(Section::Headings));
                        assert!(
                            new.size.width > body.size.width / 2.,
                            "the new heading's field in {at}: {new:?}"
                        );
                        assert!(new.right() <= body.right(), "the new heading's field in {at}: {new:?}");
                    }
                    Category::Codex | Category::Antigravity | Category::Qwen => {
                        let (agent, section) = match category {
                            Category::Codex => (CODEX, Section::Codex),
                            Category::Qwen => (QWEN, Section::Qwen),
                            _ => (ANTIGRAVITY, Section::Antigravity),
                        };
                        let models = bounds(cx, format!("{agent}-model-field"));
                        let model_body = body(cx, &key(section));
                        assert!(
                            models.right() <= model_body.right(),
                            "{agent}'s models run out in {at}: {models:?}"
                        );
                        // The model cards sit side by side where there is room, and one a row where there is not.
                        let (first, second) = (
                            bounds(cx, format!("{agent}-model-card-0")),
                            bounds(cx, format!("{agent}-model-card-1")),
                        );
                        if width > 1000. {
                            assert_eq!(first.top(), second.top(), "{agent}'s model cards in {at}");
                        } else {
                            assert!(second.top() > first.top(), "{agent}'s model cards in {at}");
                        }
                        let effort = bounds(cx, format!("{agent}-effort"));
                        let effort_body = body(cx, &format!("{agent}-effort"));
                        assert!(
                            effort.right() <= effort_body.right(),
                            "{agent}'s efforts run out in {at}: {effort:?}"
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    // gasho-web's category keeps its `:hover` color as keys are pressed; gpui's `hover` dropped it from a key's press
    // until the pointer moved.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_category_under_the_pointer_stays_lit_as_keys_are_pressed() {
        use gpui::{Modifiers, TestAppContext, size};
        use serde_json::json;

        use super::super::super::anim::hover_seen;
        use super::super::super::{Screen, parts::window_for_test, tests::root_for_test};

        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.server =
                Some(serde_json::from_value(json!({"headings": [], "defaultAgent": "claude"})).unwrap());
            root.go(Route::Settings, cx);
            root
        });
        // Narrow: the categories, as a list.
        cx.simulate_resize(size(px(600.), px(900.)));
        let lit = |root: &gpui::Entity<Root>, cx: &mut gpui::VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            hover_seen::get("settings-category-0").expect("表示 is laid out")
        };
        let (off, at) = lit(&root, cx);
        assert!(!off);
        cx.simulate_mouse_move(at.center(), None, Modifiers::none());
        assert!(lit(&root, cx).0, "under the pointer");
        cx.simulate_keystrokes("a");
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert!(lit(&root, cx).0, "a key leaves it lit");
    }

    // gasho-web's sidebar items with a description (`min-h-9 py-1` and `text-[11px] leading-4`, `space-y-0.5` apart):
    // a category every 46px. Gasho Canary's categories are not in the sidebar.
    #[cfg(all(target_os = "linux", not(feature = "canary")))]
    #[test]
    fn the_sidebar_s_categories_are_46px_apart() {
        use gpui::{TestAppContext, size};
        use serde_json::json;

        use super::super::super::{Screen, parts::window_for_test, tests::root_for_test};

        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.server =
                Some(serde_json::from_value(json!({"headings": [], "defaultAgent": "claude"})).unwrap());
            root.go(Route::Settings, cx);
            root
        });
        cx.simulate_resize(size(px(1280.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let at = |cx: &mut gpui::VisualTestContext, category: Category| {
            let selector = category_stop(category).leak();
            cx.debug_bounds(selector)
                .unwrap_or_else(|| panic!("{selector} is in the sidebar"))
        };
        let (display, notify) = (at(cx, Category::Display), at(cx, Category::Notify));
        assert_eq!(display.size.height, px(44.));
        assert_eq!(notify.top() - display.top(), px(46.));
    }

    // gasho-web's `IOSSearchBar`: Esc clears what was typed, then leaves the box.
    #[cfg(target_os = "linux")]
    #[test]
    fn esc_in_the_search_box_clears_what_was_typed_then_leaves_the_box() {
        use gpui::TestAppContext;
        use serde_json::json;

        use super::super::super::{Screen, parts::window_for_test, tests::root_for_test};

        let mut cx = TestAppContext::single();
        let (root, cx) = window_for_test(&mut cx, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.server =
                Some(serde_json::from_value(json!({"headings": [], "defaultAgent": "claude"})).unwrap());
            root.go(Route::Settings, cx);
            root
        });
        let in_settings = |root: &Root, _: &gpui::App| trial::settings_shown(root);
        cx.run_until_parked();
        let field = root.read_with(cx, |root, cx| root.settings_field_focus(SettingsField::Query, cx));
        assert!(
            !cx.update(|window, _| field.is_focused(window)),
            "not in the box by itself"
        );
        cx.update(|window, cx| window.focus(&field, cx));
        root.update(cx, |root, cx| root.set_settings_field(SettingsField::Query, "通知", cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        assert_eq!(
            root.read_with(cx, |root, cx| root
                .settings_field(SettingsField::Query, cx)
                .read(cx)
                .text()
                .to_owned()),
            ""
        );
        assert!(cx.update(|window, _| field.is_focused(window)), "still in the box");
        assert!(root.read_with(cx, in_settings), "still in the settings");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!cx.update(|window, _| field.is_focused(window)), "out of the box");
        assert!(root.read_with(cx, in_settings), "still in the settings");
    }

    #[test]
    fn an_agent_s_row_says_its_defaults() {
        assert_eq!(defaults_text(CLAUDE, None, None), "Claude Code の既定");
        assert_eq!(defaults_text(CODEX, Some("GPT-5"), None), "GPT-5・既定");
        assert_eq!(defaults_text(CLAUDE, None, Some("High")), "既定・High");
    }

    // 4rtofl/Gasho.GPUI#464: gasho-hub sends no `sidebarItems` until they are first set, and none again once they are
    // put back, yet keeps them while the trial feature is on: the category 「サイドバー」 is listed then, with no
    // headings too, as they are at first; off, it is not.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_sidebar_is_listed_while_its_items_are_on_though_gasho_hub_sends_none() {
        use serde_json::json;

        use super::super::super::sidebar::items;
        use super::super::super::{Screen, tests::root_for_test};

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let (size, notify, language) = (
                    root.chat_text_size,
                    root.notify.clone(),
                    trial::language_summary_of(root),
                );
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let sidebar = |live: &Live| {
                    categories(live, size, &notify, false, language.clone())
                        .into_iter()
                        .find(|row| row.id == Category::Sidebar)
                        .map(|row| row.value)
                };
                live.machines.server = Some(serde_json::from_value(json!({"version": "1.30.0"})).unwrap());
                if cfg!(feature = "canary") {
                    let count = items::first(live).len();
                    assert_eq!(
                        sidebar(live),
                        Some(format!("項目 {count} 個・隠した 0 個")),
                        "Gasho Canary's"
                    );
                } else {
                    assert_eq!(sidebar(live), None, "Gasho's");
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 4rtofl/Gasho.Epic#524: an agent's row says 「Effort なし」 for a model that has no effort levels, whatever effort is
    // saved, and leaves out an effort the model does not offer.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_agent_s_row_says_effort_nashi_for_a_model_without_effort_levels() {
        use serde_json::json;

        use super::super::super::{Screen, tests::root_for_test};

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = serde_json::from_value(json!([
                    {"id": "m1", "name": "box", "connected": true, "agents": {"codex": {"canLaunch": true, "models": [
                        {"id": "neon", "name": "Neon", "efforts": ["low", "high"]},
                        {"id": "flash", "name": "Flash", "efforts": []}
                    ]}}}
                ]))
                .unwrap();
                for (saved, value) in [
                    (json!({"model": "flash"}), "Flash・Effort なし"),
                    (json!({"model": "flash", "effort": "low"}), "Flash・Effort なし"),
                    (json!({"model": "neon", "effort": "high"}), "Neon・High"),
                    (json!({"model": "neon", "effort": "max"}), "Neon・既定"),
                ] {
                    live.machines.server = Some(
                        serde_json::from_value(json!({"version": "1.0.0", "agentDefaults": {"codex": saved}})).unwrap(),
                    );
                    let row = agent_rows(live)
                        .into_iter()
                        .find(|row| row.id == Category::Codex)
                        .map(|row| row.value);
                    assert_eq!(row.as_deref(), Some(value), "{saved}");
                }
                assert!(agent_rows(live).iter().all(|row| row.id != Category::Qwen));
                // Qwen Code's row comes last of the agents' (here after Codex's), on gasho-web's violet-700 tile, in
                // Gasho Canary; Gasho has no Qwen Code (the trial feature qwen-code), though gasho-daemon tells of it.
                live.machines.list[0].agents.insert(
                    QWEN.to_owned(),
                    serde_json::from_value(json!({"canLaunch": true, "models": [
                        {"id": "qwen3-coder-plus", "name": "Qwen3 Coder Plus", "efforts": ["none", "high"]}
                    ]}))
                    .unwrap(),
                );
                live.machines.server = Some(
                    serde_json::from_value(json!({"version": "1.0.0", "agentDefaults": {
                        "qwen": {"model": "qwen3-coder-plus", "effort": "none"}
                    }}))
                    .unwrap(),
                );
                let rows = agent_rows(live);
                if !cfg!(feature = "canary") {
                    assert!(rows.iter().all(|row| row.id != Category::Qwen));
                    return;
                }
                let qwen = rows
                    .iter()
                    .find(|row| row.id == Category::Qwen)
                    .expect("Qwen Code's row");
                assert_eq!(
                    (qwen.name.as_str(), qwen.tile, qwen.value.as_str()),
                    ("Qwen Code", 0x7008e7, "Qwen3 Coder Plus・思考なし")
                );
                let at = |id| rows.iter().position(|row| row.id == id);
                assert_eq!(at(Category::Qwen), at(Category::Codex).map(|codex| codex + 1));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
