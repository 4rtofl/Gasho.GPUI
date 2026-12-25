// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins gasho-hub keeps and the catalog of GashoPlugins, as `packages/protocol` of gasho-web has them
//! (`PluginInfo`, `PluginCatalog`, …), and what the plugins screen works out of them: the newer versions of the
//! installed plugins, the catalog's plugins by genre, and the settings it may change. Only the managing is here: a
//! plugin's web part and daemon part are not run by this app (4rtofl/Gasho.GPUI#53).

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::palette::fold;
use crate::state::{MachineInfo, null_as_default};

/// The plugin API gasho-hub serves (its `plugins.API`): a plugin written for the same major and a minor up to it can be
/// added and updated from the catalog, as gasho-hub accepts it.
pub const PLUGIN_API: &str = "1.31";

/// The plugin API 2 whose views this Gasho draws: a plugin with none but those names it alone (gasho-plugin.json `api`).
/// Gasho (Stable), which draws none of them, adds and updates the same ones.
pub const WASM_API: &str = "2.2";

/// Whether plugins written for `api` ("1.0") can be used: a minor up to [`PLUGIN_API`]'s, or [`WASM_API`]'s, of its major.
pub fn api_supported(api: &str) -> bool {
    [PLUGIN_API, WASM_API].iter().any(|own| up_to(api, own))
}

/// The major and the minor of a plugin API ("2.10").
fn api_parts(api: &str) -> Option<(u32, u32)> {
    let (major, minor) = api.split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Whether `api` is of the same major as `own`, and a minor up to its.
fn up_to(api: &str, own: &str) -> bool {
    match (api_parts(api), api_parts(own)) {
        (Some((major, minor)), Some((own_major, own_minor))) => major == own_major && minor <= own_minor,
        _ => false,
    }
}

/// The plugin `id`, installed, turned on and usable; or why it is not.
pub fn usable<'a>(infos: &'a [PluginInfo], id: &str) -> Result<&'a PluginInfo, &'a str> {
    let info = turned_on(infos, id)?;
    match info.not_run() {
        Some(why) => Err(why),
        None => Ok(info),
    }
}

fn turned_on<'a>(infos: &'a [PluginInfo], id: &str) -> Result<&'a PluginInfo, &'a str> {
    let info = infos
        .iter()
        .find(|info| info.id == id)
        .ok_or("プラグインがインストールされていません。")?;
    if info.enabled {
        Ok(info)
    } else {
        Err("プラグインが無効です。")
    }
}

/// The plugin of the built-in Chat, which goes on with it once its screens are of plugin API 2.
const JUST_CHAT: &str = "just-chat";

/// Built-in screens share a specific API contract with their daemon plugin.
pub fn installed_builtin<'a>(infos: &'a [PluginInfo], id: &str, api: &str) -> Result<&'a PluginInfo, &'a str> {
    let info = turned_on(infos, id)?;
    // Before its plugin API: what is to be done of one that does not run at all.
    if let Some(why) = info.not_run() {
        return Err(why);
    }
    let own = &info.manifest.api;
    let serves = own == api || (id == JUST_CHAT && up_to(own, WASM_API));
    if !serves || !api_supported(api) {
        return Err("このバージョンのプラグイン API に対応していません。");
    }
    Ok(info)
}

/// How a plugin's daemon part stands on one working server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PluginDaemonState {
    Running,
    Stopped,
    Off,
    /// Its gasho-daemon is too old for plugins.
    Old,
    Failed,
    Offline,
    #[serde(other)]
    Unknown,
}

impl PluginDaemonState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "動いている",
            Self::Stopped => "起動中",
            Self::Off => "動かさない",
            Self::Old => "gasho-daemon が古い",
            Self::Failed => "失敗",
            Self::Offline => "オフライン",
            Self::Unknown => "不明",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DaemonState {
    pub state: PluginDaemonState,
    #[serde(default)]
    pub error: Option<String>,
    /// What runs there is its component (plugin API 2), whose views the screens draw from their trees; false: its
    /// daemon.js.
    #[serde(default, deserialize_with = "null_as_default")]
    pub wasm: bool,
}

/// How a plugin's hub part (plugin API 2) stands beside gasho-hub (`PluginInfo.hub`): only while gasho-hub runs its
/// hub.wasm (4rtofl/Gasho.Epic#1176).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HubState {
    pub state: PluginDaemonState,
    #[serde(default)]
    pub error: Option<String>,
}

/// A part of a plugin of plugin API 2 (`PluginPartKind`): where its component runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PartKind {
    /// daemon.wasm, on every working server.
    Daemon,
    /// hub.wasm, beside gasho-hub.
    Hub,
    /// app.wasm, run by this app.
    App,
    /// One a newer Gasho has: never drawn.
    #[serde(other)]
    Unknown,
}

/// A view a plugin of plugin API 2 adds to a place (`PluginContribution`). gasho-hub passes it on as gasho-plugin.json
/// has it, so what is of another shape than the plugin API's is as if it was not written; one with no id is none.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Contribution {
    pub id: String,
    #[serde(default, deserialize_with = "well_formed")]
    pub label: Option<String>,
    #[serde(default, deserialize_with = "well_formed")]
    pub icon: Option<String>,
    /// The parts that draw it, in the order an app tries them; none: the part its place belongs to.
    #[serde(default, deserialize_with = "well_formed")]
    pub parts: Option<Vec<PartKind>>,
    /// Where its daemon part draws it, of a page, a page's panel, a plugin's settings or a tile of the home; none: as
    /// [`OnMachines::Pick`].
    #[serde(default, deserialize_with = "well_formed")]
    pub machines: Option<OnMachines>,
    /// While a list of the sessions (`sessionCategories`) shows, the tabs over a session leave out the others of its
    /// worktree.
    #[serde(default, rename = "hideSessionTabs", deserialize_with = "well_formed")]
    pub hide_session_tabs: bool,
    // Those that follow: plugin API 2.2 ([`Self::before_2_2`]).
    /// The tile of the home it comes after, of a tile (`homeTile`); none: at the end.
    #[serde(default, deserialize_with = "well_formed")]
    pub after: Option<String>,
    /// How large a tile of the home is.
    #[serde(default, deserialize_with = "well_formed")]
    pub size: TileSize,
    /// A tile of the home two rows high.
    #[serde(default, deserialize_with = "well_formed")]
    pub tall: bool,
    /// Where the button of a panel (`sessionPanel`) comes among those over a session: Gasho's own are at 0 to 1000.
    #[serde(default, deserialize_with = "well_formed")]
    pub order: Option<f64>,
    /// What that button says under the pointer.
    #[serde(default, deserialize_with = "well_formed")]
    pub title: Option<String>,
    /// The sessions it is over.
    #[serde(default, deserialize_with = "well_formed")]
    pub when: Option<When>,
    /// The agents whose sessions it is over; none: any.
    #[serde(default, deserialize_with = "well_formed")]
    pub agents: Option<Vec<String>>,
    /// The panel of the same plugin that shows the button as pressed too, while it is open.
    #[serde(default, deserialize_with = "well_formed")]
    pub opens: Option<String>,
    /// How a page is laid out; none: with margins, as wide as Gasho's own.
    #[serde(default, deserialize_with = "well_formed")]
    pub layout: Option<Layout>,
}

impl Contribution {
    /// It, of a plugin for a plugin API before 2.2, which has none of what came with that.
    pub fn before_2_2(self) -> Self {
        Self {
            after: None,
            size: TileSize::default(),
            tall: false,
            order: None,
            title: None,
            when: None,
            agents: None,
            opens: None,
            layout: None,
            ..self
        }
    }
}

/// The sessions a button is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum When {
    /// Those of a repository on GitHub.
    Github,
}

/// How a page is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    /// As wide and as high as the screen, inside the margins of any page.
    Full,
}

/// A value of the shape it is to have, or else what it is when left out.
fn well_formed<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(deserializer: D) -> Result<T, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(deserializer)?).unwrap_or_default())
}

/// What `wasm.contributes` says, by place: only the contributions that are of their shape.
fn contributions<'de, D: Deserializer<'de>>(deserializer: D) -> Result<HashMap<String, Vec<Contribution>>, D::Error> {
    let places: Map<String, Value> = well_formed(deserializer)?;
    let read = |item| serde_json::from_value(item).ok();
    Ok(places
        .into_iter()
        .map(|(place, items)| match items {
            Value::Array(items) => (place, items.into_iter().filter_map(read).collect()),
            _ => (place, Vec::new()),
        })
        .collect())
}

/// How large a tile of the home is: how many of the grid's columns it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TileSize {
    /// A number's.
    Stat,
    Medium,
    Large,
    /// So is one of a size a newer Gasho has.
    #[default]
    #[serde(other)]
    Small,
}

/// The working servers a view of no working server's is drawn on, by its daemon part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnMachines {
    /// Each that runs the part, one view under another.
    Each,
    /// One of them, which the person picks; so is a way a newer Gasho has.
    #[serde(other)]
    Pick,
}

/// A view of a plugin that is a place of the screen of its own (the panel beside a session, a tab of a worktree): the
/// contribution `id` of `plugin`, opened with `params`. Kept in the history of the places gone through and in
/// [`crate::config::Sidebar`]; only Gasho Canary goes to one (the trial feature wasm-plugins).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginAt {
    pub plugin: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
}

/// The parts of plugin API 2 of a plugin (gasho-plugin.json `wasm`, `PluginWasmSpec`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct WasmSpec {
    /// The plugin API 2 its components are built for ("2.0").
    #[serde(default)]
    pub api: String,
    #[serde(default)]
    pub daemon: Option<String>,
    #[serde(default)]
    pub hub: Option<String>,
    #[serde(default)]
    pub app: Option<String>,
    /// What they ask besides [`PluginManifest::permissions`] ("process" among them).
    #[serde(default, deserialize_with = "null_as_default")]
    pub permissions: Vec<String>,
    /// What the permission "process" may run.
    #[serde(default, deserialize_with = "null_as_default")]
    pub commands: Vec<String>,
    /// What it adds to Gasho's screens, by place ("answerSelection", …), in the manifest's order.
    #[serde(default, deserialize_with = "contributions")]
    pub contributes: HashMap<String, Vec<Contribution>>,
}

/// A component of a plugin (`PluginComponent`), as gasho-hub serves it: by its SHA-256.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PluginComponent {
    pub part: PartKind,
    pub sha256: String,
    #[serde(default)]
    pub size: u64,
}

/// What the catalog says of a plugin's parts of plugin API 2 (`CatalogPlugin.wasm`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct CatalogWasm {
    #[serde(default)]
    pub api: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub permissions: Vec<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub commands: Vec<String>,
}

/// The kind of a setting and what bounds its value.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SettingKind {
    Boolean {
        #[serde(default)]
        default: Option<bool>,
    },
    Number {
        #[serde(default)]
        default: Option<f64>,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
        #[serde(default)]
        step: Option<f64>,
    },
    String {
        #[serde(default)]
        default: Option<String>,
        #[serde(default, rename = "maxLength")]
        max_length: Option<usize>,
    },
    Select {
        #[serde(default)]
        default: Option<String>,
        #[serde(default, deserialize_with = "null_as_default")]
        options: Vec<SelectOption>,
    },
    /// A kind a newer gasho-hub has: it is not shown.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SelectOption {
    pub value: String,
    #[serde(default)]
    pub label: String,
}

/// A setting of a plugin (`PluginSettingSpec`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PluginSetting {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    /// "browser": kept by each browser; "server": the same for every screen, kept by gasho-hub.
    #[serde(default)]
    pub scope: String,
    #[serde(flatten)]
    pub kind: SettingKind,
}

impl PluginSetting {
    /// Only these can be changed from here: a browser's settings are kept in that browser.
    pub fn is_server(&self) -> bool {
        self.scope == "server"
    }
}

/// The settings in the order the manifest lists them (a JSON object's order, which a map would lose).
fn settings_in_order<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<(String, PluginSetting)>, D::Error> {
    struct Settings;
    impl<'de> Visitor<'de> for Settings {
        type Value = Vec<(String, PluginSetting)>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("the settings of a plugin")
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(Vec::new())
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut settings = Vec::new();
            while let Some(setting) = map.next_entry()? {
                settings.push(setting);
            }
            Ok(settings)
        }
    }
    deserializer.deserialize_any(Settings)
}

/// What a plugin asks Gasho to do, by [`permission_name`]'s names: `own`, and what its parts of plugin API 2 ask
/// (`wasm`) that is not among it.
fn asked(own: &[String], wasm: &[String]) -> Vec<String> {
    let more = wasm.iter().filter(|p| !own.contains(p));
    own.iter().chain(more).cloned().collect()
}

/// A plugin's gasho-plugin.json, as far as this app reads it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct PluginManifest {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    /// The id of its genre, one of the catalog's.
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub api: String,
    /// Present when it has a daemon part.
    #[serde(default)]
    pub daemon: Option<Value>,
    /// Present when it has a web part: what it adds to gasho-web's screens, which this app does not run.
    #[serde(default)]
    pub web: Option<Value>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub permissions: Vec<String>,
    #[serde(default, deserialize_with = "settings_in_order")]
    pub settings: Vec<(String, PluginSetting)>,
    /// Present for a theme.
    #[serde(default)]
    pub theme: Option<Value>,
    /// Present when it has parts of plugin API 2.
    #[serde(default)]
    pub wasm: Option<WasmSpec>,
}

impl PluginManifest {
    /// What it asks Gasho to do, its parts of plugin API 2 included.
    pub fn asks(&self) -> Vec<String> {
        asked(
            &self.permissions,
            self.wasm.as_ref().map_or(&[], |wasm| &wasm.permissions),
        )
    }

    /// Whether it is of the old make, as gasho-hub's `ErrOldMake`: it has a part of plugin API 1 (`web`, a web.js;
    /// `daemon`, a daemon.js), which no Gasho runs any more (4rtofl/Gasho.Epic#1702), and no component of it draws
    /// anything (`wasm.contributes`). One whose component does runs without those parts.
    pub fn of_the_old_make(&self) -> bool {
        let views = |wasm: &WasmSpec| wasm.contributes.values().any(|views| !views.is_empty());
        (self.web.is_some() || self.daemon.is_some()) && !self.wasm.as_ref().is_some_and(views)
    }
}

/// A plugin installed on gasho-hub (`PluginInfo`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct PluginInfo {
    pub id: String,
    #[serde(default)]
    pub manifest: PluginManifest,
    /// Linked from a folder being developed.
    #[serde(default)]
    pub dev: bool,
    #[serde(default)]
    pub enabled: bool,
    /// The values of its server settings, defaults included.
    #[serde(default, deserialize_with = "null_as_default")]
    pub values: Map<String, Value>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub shared: Map<String, Value>,
    /// Why the plugin, or its newest files, cannot be used.
    #[serde(default)]
    pub error: Option<String>,
    /// The hash of its files: none while gasho-hub has none of them to serve.
    #[serde(default)]
    pub hash: Option<String>,
    /// By machine id: only a plugin with a daemon part has it.
    #[serde(default, deserialize_with = "null_as_default")]
    pub daemon: HashMap<String, DaemonState>,
    /// Its components (plugin API 2), for an app that runs a part itself: this app runs the one of part "app".
    #[serde(default, deserialize_with = "null_as_default")]
    pub components: Vec<PluginComponent>,
    /// Its hub part beside gasho-hub, while it runs one.
    #[serde(default)]
    pub hub: Option<HubState>,
}

impl PluginInfo {
    /// The name to show: the manifest's, or the id of one that names nothing.
    pub fn name(&self) -> &str {
        if self.manifest.name.is_empty() {
            &self.id
        } else {
            &self.manifest.name
        }
    }

    /// Why it does not run: what gasho-hub says, or, of a gasho-hub from before that does not say it of one of the old
    /// make, what the newer ones do.
    pub fn not_run(&self) -> Option<&str> {
        self.error
            .as_deref()
            .or_else(|| self.of_the_old_make().then_some(OLD_MAKE_NOTE))
    }

    /// Whether it is of the old make ([`PluginManifest::of_the_old_make`]) and so is to be updated, whatever gasho-hub
    /// says. Not Just Chat: the built-in Chat asks its daemon part alone, which a gasho-hub from before runs still, and
    /// goes on until gasho-hub says that it does not run.
    pub fn of_the_old_make(&self) -> bool {
        self.id != JUST_CHAT && self.manifest.of_the_old_make()
    }

    /// Whether gasho-hub runs nothing of it and told of its manifest without its parts and permissions: it says why, and
    /// has none of its files to serve.
    pub fn told_without_parts(&self) -> bool {
        self.error.is_some() && self.hash.is_none()
    }

    /// The settings that can be changed from here, in the manifest's order.
    pub fn server_settings(&self) -> impl Iterator<Item = &(String, PluginSetting)> {
        self.manifest
            .settings
            .iter()
            .filter(|(_, s)| s.is_server() && s.kind != SettingKind::Unknown)
    }
}

/// A plugin of the catalog (`CatalogPlugin`): its newest version.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CatalogPlugin {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub api: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub permissions: Vec<String>,
    /// Whether it has a daemon part.
    #[serde(default)]
    pub daemon: bool,
    /// Present when it has parts of plugin API 2.
    #[serde(default)]
    pub wasm: Option<CatalogWasm>,
}

impl CatalogPlugin {
    /// What it asks Gasho to do, its parts of plugin API 2 included: said before it is added.
    pub fn asks(&self) -> Vec<String> {
        asked(
            &self.permissions,
            self.wasm.as_ref().map_or(&[], |wasm| &wasm.permissions),
        )
    }

    /// The commands its parts of plugin API 2 may run: none unless they ask to ("process").
    pub fn runs(&self) -> &[String] {
        match &self.wasm {
            Some(wasm) if wasm.permissions.iter().any(|p| p == "process") => &wasm.commands,
            _ => &[],
        }
    }
}

/// A genre of the catalog's plugins.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PluginGenre {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

/// The catalog of GashoPlugins as gasho-hub last read it (`PluginCatalog`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginCatalog {
    #[serde(default)]
    pub repo: String,
    /// When gasho-hub last read it (ms); absent until it could.
    #[serde(default)]
    pub checked_at: Option<f64>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub plugins: Vec<CatalogPlugin>,
    /// In the order the screen lists them; absent when the catalog names none.
    #[serde(default)]
    pub genres: Option<Vec<PluginGenre>>,
    /// Why the last reading failed; `plugins` are then those read before, if any.
    #[serde(default)]
    pub error: Option<String>,
    /// Being read now.
    #[serde(default)]
    pub loading: bool,
}

/// What a plugin may do, in the words the screen uses (gasho-web's `PERMISSION_NAMES`); a permission it has no words
/// for is shown as it is.
pub fn permission_name(permission: &str) -> &str {
    match permission {
        "session.input" => "セッションに発言を送る",
        "session.launch" => "セッションを起動する",
        "session.remove" => "セッションを削除する",
        "worktree.remove" => "worktree を削除する",
        "session.notification" => "セッションの通知を受け取る",
        "terminal" => "ターミナルを開く",
        "process" => "コマンドを動かす",
        // Of plugin API 2.1.
        "github.read" => "GitHub を読む",
        "github.write" => "GitHub に書き込む",
        "files.read" => "リポジトリのファイルを読む",
        "session.read" => "セッションの会話を読む",
        "session.ask" => "セッションの写しに質問する",
        other => other,
    }
}

/// "権限：…" for a plugin that asks for any, with the `commands` it may run after what asks to.
pub fn permissions_text(permissions: &[String], commands: &[String]) -> Option<String> {
    let name = |permission: &String| match permission_name(permission) {
        name if permission == "process" && !commands.is_empty() => format!("{name}（{}）", commands.join("・")),
        name => name.to_owned(),
    };
    (!permissions.is_empty()).then(|| {
        let names: Vec<String> = permissions.iter().map(name).collect();
        format!("権限：{}", names.join("、"))
    })
}

/// The plugins whose parts Gasho took in (gasho-web's `lib/absorbed-plugins.ts`, 4rtofl/Gasho.Epic#218): the plugins
/// screen asks for one still installed to be removed.
pub const ABSORBED_PLUGINS: [&str; 4] = ["better-worktree-list", "worktree-status", "pondering", "image-preview"];

/// What the plugins screen tells on the card of such a plugin.
pub const ABSORBED_NOTE: &str = "Gasho の本体に取り込みました。外してください。";

/// The enabled themes, the one in use first (by id), as gasho-web's `enabledThemes`.
pub fn enabled_themes(infos: &[PluginInfo]) -> Vec<&PluginInfo> {
    let mut themes: Vec<&PluginInfo> = infos
        .iter()
        .filter(|i| i.enabled && i.hash.is_some() && i.manifest.theme.is_some())
        .collect();
    themes.sort_by(|a, b| a.id.cmp(&b.id));
    themes
}

/// Why an installed plugin is not used in full (gasho-web's `usePluginNote`): Gasho took it in, or another theme is the
/// one in use. (gasho-web's notes about the sidebar's session list come from plugins' web parts, which this app does
/// not run.)
pub fn plugin_note(infos: &[PluginInfo], info: &PluginInfo) -> Option<String> {
    if ABSORBED_PLUGINS.contains(&info.id.as_str()) {
        return Some(ABSORBED_NOTE.to_owned());
    }
    let themes = enabled_themes(infos);
    let (in_use, others) = themes.split_first()?;
    others.iter().any(|t| t.id == info.id).then(|| {
        format!(
            "テーマが2つ以上有効です。当てているのは {} です。使わないテーマを無効にしてください。",
            in_use.name()
        )
    })
}

/// Orders two plugin versions ("1.2.0", "1.2.0-beta.1"): `Less` when `a` is older than `b`, as gasho-hub orders them.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn parse(version: &str) -> ([u64; 3], Option<&str>) {
        let numbers = version.split(['-', '+']).next().unwrap_or_default();
        let mut parts = numbers.split('.');
        let mut next = || parts.next().and_then(|p| p.parse().ok());
        let (Some(x), Some(y), Some(z)) = (next(), next(), next()) else {
            return ([0; 3], None);
        };
        let pre = version.strip_prefix(numbers).and_then(|rest| rest.strip_prefix('-'));
        ([x, y, z], pre.map(|p| p.split('+').next().unwrap_or(p)))
    }
    let (x, pre_x) = parse(a);
    let (y, pre_y) = parse(b);
    x.cmp(&y).then_with(|| match (pre_x, pre_y) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(p), Some(q)) => p.cmp(q),
    })
}

/// The catalog's newer versions of the installed plugins, by id. Plugins being developed are left out: they are never
/// updated from the catalog.
pub fn updates_of<'a>(infos: &[PluginInfo], catalog: Option<&'a PluginCatalog>) -> HashMap<String, &'a CatalogPlugin> {
    let mut updates = HashMap::new();
    for info in infos.iter().filter(|i| !i.dev) {
        let newer = catalog
            .and_then(|c| c.plugins.iter().find(|p| p.id == info.id))
            .filter(|p| {
                info.manifest.version.is_empty() || compare_versions(&p.version, &info.manifest.version).is_gt()
            });
        if let Some(newer) = newer {
            updates.insert(info.id.clone(), newer);
        }
    }
    updates
}

/// The ids of installed plugins the catalog does not list (renamed or removed in GashoPlugins), only while its last
/// reading went well. Plugins being developed are left out.
pub fn not_in_catalog(infos: &[PluginInfo], catalog: Option<&PluginCatalog>) -> HashSet<String> {
    let Some(catalog) = catalog.filter(|c| c.checked_at.is_some() && c.error.is_none()) else {
        return HashSet::new();
    };
    infos
        .iter()
        .filter(|i| !i.dev && !catalog.plugins.iter().any(|p| p.id == i.id))
        .map(|i| i.id.clone())
        .collect()
}

/// The genre of an installed plugin: its own, or else the catalog's for it.
pub fn genre_of<'a>(info: &'a PluginInfo, catalog: Option<&'a PluginCatalog>) -> Option<&'a str> {
    info.manifest
        .genre
        .as_deref()
        .or_else(|| catalog?.plugins.iter().find(|p| p.id == info.id)?.genre.as_deref())
}

/// The name of a genre as the catalog gives it; none for a genre the catalog does not list.
pub fn genre_name<'a>(catalog: Option<&'a PluginCatalog>, id: Option<&str>) -> Option<&'a str> {
    let id = id?;
    catalog?
        .genres
        .as_ref()?
        .iter()
        .find(|g| g.id == id)
        .map(|g| g.name.as_str())
}

/// Plugins of the catalog under one genre, the genre none for those of a genre the catalog does not list.
#[derive(Debug, Clone, PartialEq)]
pub struct GenreGroup<'a> {
    pub genre: Option<&'a PluginGenre>,
    pub plugins: Vec<&'a CatalogPlugin>,
}

/// `plugins` by genre, in the order of the catalog's genres, each keeping the order it was given; genres with none are
/// left out, and plugins of a genre the catalog does not list come last. None when the catalog lists no genres.
pub fn by_genre<'a>(plugins: &[&'a CatalogPlugin], genres: Option<&'a [PluginGenre]>) -> Option<Vec<GenreGroup<'a>>> {
    let genres = genres.filter(|g| !g.is_empty())?;
    let mut groups: Vec<GenreGroup> = genres
        .iter()
        .map(|genre| GenreGroup {
            genre: Some(genre),
            plugins: plugins
                .iter()
                .copied()
                .filter(|p| p.genre.as_deref() == Some(genre.id.as_str()))
                .collect(),
        })
        .collect();
    groups.push(GenreGroup {
        genre: None,
        plugins: plugins
            .iter()
            .copied()
            .filter(|p| !genres.iter().any(|g| Some(g.id.as_str()) == p.genre.as_deref()))
            .collect(),
    });
    groups.retain(|g| !g.plugins.is_empty());
    Some(groups)
}

/// The catalog's plugins that are not installed and match `query` (every word in its name, id, description or
/// genre's name), by name.
pub fn available<'a>(infos: &[PluginInfo], catalog: Option<&'a PluginCatalog>, query: &str) -> Vec<&'a CatalogPlugin> {
    let Some(catalog) = catalog else {
        return Vec::new();
    };
    let query = fold(query);
    let mut found: Vec<&CatalogPlugin> = catalog
        .plugins
        .iter()
        .filter(|p| !infos.iter().any(|i| i.id == p.id))
        .filter(|p| {
            let genre = genre_name(Some(catalog), p.genre.as_deref()).unwrap_or_default();
            let text = fold(&format!(
                "{} {} {} {genre}",
                p.name,
                p.id,
                p.description.as_deref().unwrap_or_default()
            ));
            query.split_whitespace().all(|word| text.contains(word))
        })
        .collect();
    found.sort_by_cached_key(|p| fold(&p.name));
    found
}

/// The installed plugins by name.
pub fn installed(infos: &[PluginInfo]) -> Vec<&PluginInfo> {
    let mut sorted: Vec<&PluginInfo> = infos.iter().collect();
    sorted.sort_by_cached_key(|i| fold(i.name()));
    sorted
}

/// The value a server setting has now: the one gasho-hub keeps, or else the manifest's default.
pub fn setting_value(info: &PluginInfo, key: &str, setting: &PluginSetting) -> Option<Value> {
    if let Some(value) = info.values.get(key).filter(|v| !v.is_null()) {
        return Some(value.clone());
    }
    match &setting.kind {
        SettingKind::Boolean { default } => default.map(Value::Bool),
        SettingKind::Number { default, .. } => default.and_then(serde_json::Number::from_f64).map(Value::Number),
        SettingKind::String { default, .. } | SettingKind::Select { default, .. } => default.clone().map(Value::String),
        SettingKind::Unknown => None,
    }
}

/// The text a value of a text or number setting is edited as.
pub fn setting_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// What a typed number is saved as, or why it cannot be (a number setting's bounds are checked by gasho-hub too).
pub fn parse_number(text: &str) -> Result<Value, &'static str> {
    let number: f64 = text.trim().parse().map_err(|_| "数を入れてください。")?;
    if !number.is_finite() {
        return Err("数を入れてください。");
    }
    // A whole number is sent as one, as JavaScript's JSON does.
    let value = if number.fract() == 0.0 && number.abs() < 9e15 {
        Value::from(number as i64)
    } else {
        serde_json::Number::from_f64(number)
            .map(Value::Number)
            .ok_or("数を入れてください。")?
    };
    Ok(value)
}

/// What ↑ (`up`) or ↓ makes of the `typed` number of a setting, as the browser takes them in gasho-web's `<input
/// type="number">` (HTML's `stepUp` and `stepDown`): the next of the steps from the least it can be, or from the number
/// `saved` where it has none, and none past the least and the most. None where it stays as it is.
pub fn step_number(kind: &SettingKind, typed: &str, saved: &str, up: bool) -> Option<String> {
    let SettingKind::Number { min, max, step, .. } = kind else {
        return None;
    };
    let number = |text: &str| text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
    let step = step.filter(|step| *step > 0.).unwrap_or(1.);
    let base = min.or_else(|| number(saved)).unwrap_or(0.);
    let from = number(typed).unwrap_or(0.);
    // How many steps a number is from the first: a whole number though a tenth is none in binary.
    let steps = |n: f64| {
        let steps = (n - base) / step;
        if (steps - steps.round()).abs() < 1e-9 {
            steps.round()
        } else {
            steps
        }
    };
    let mut to = if up {
        steps(from).floor() + 1.
    } else {
        steps(from).ceil() - 1.
    };
    if let Some(min) = min {
        to = to.max(steps(*min).ceil());
    }
    if let Some(max) = max {
        to = to.min(steps(*max).floor());
    }
    let digits = |n: f64| n.to_string().split_once('.').map_or(0, |(_, part)| part.len());
    let places = digits(base).max(digits(step));
    let to: f64 = format!("{:.places$}", base + to * step).parse().ok()?;
    let moves = if up { to > from } else { to < from };
    (moves && min.is_none_or(|min| to >= min)).then(|| to.to_string())
}

/// One plugin 「すべて更新」 updates: the version it has and the catalog's it is updated to, and the permissions that
/// version asks for, with the commands it may run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateTarget {
    pub id: String,
    pub name: String,
    pub from: String,
    pub to: String,
    pub permissions: Vec<String>,
    pub commands: Vec<String>,
}

/// What 「すべて更新」 updates now, by name: the installed plugins with a newer catalog version this Gasho can run (as
/// the sidebar's badge counts them).
pub fn update_targets(infos: &[PluginInfo], catalog: Option<&PluginCatalog>) -> Vec<UpdateTarget> {
    let updates = updates_of(infos, catalog);
    installed(infos)
        .into_iter()
        .filter_map(|info| {
            let newer = updates.get(&info.id).filter(|p| api_supported(&p.api))?;
            Some(UpdateTarget {
                id: info.id.clone(),
                name: info.name().to_owned(),
                from: info.manifest.version.clone(),
                to: newer.version.clone(),
                permissions: newer.asks(),
                commands: newer.runs().to_vec(),
            })
        })
        .collect()
}

/// Whether the gasho-daemon of `machine`, connected, is too old for the daemon part of `plugin`: one of plugin API 2.2 or
/// later, which has no daemon.js to run instead.
fn too_old_for(machine: &MachineInfo, plugin: &CatalogPlugin) -> bool {
    let needs = plugin.wasm.as_ref().filter(|_| plugin.daemon && machine.connected);
    let needs = needs.and_then(|wasm| api_parts(&wasm.api)).filter(|api| *api >= (2, 2));
    let runs = machine.wasm_api.as_deref().and_then(api_parts);
    needs.is_some_and(|needs| runs.is_none_or(|runs| runs < needs))
}

fn names<'a>(machines: impl Iterator<Item = &'a MachineInfo>) -> String {
    machines.map(|m| m.name.as_str()).collect::<Vec<_>>().join("・")
}

/// What is told before `plugin` is added or updated to, if its daemon part does not run on some of the working servers
/// connected, whose gasho-daemon is too old for it (as gasho-web does).
pub fn old_daemons_note(plugin: &CatalogPlugin, machines: &[MachineInfo]) -> Option<String> {
    let old = names(machines.iter().filter(|m| too_old_for(m, plugin)));
    (!old.is_empty()).then(|| {
        format!("{old} の gasho-daemon は古いので、このバージョンは、そこでは動きません。先に gasho-daemon を更新してください。")
    })
}

/// The same of all that 「すべて更新」 updates. A disabled plugin runs nowhere, and is not told of.
pub fn old_daemons_note_of_all(
    targets: &[UpdateTarget],
    infos: &[PluginInfo],
    catalog: Option<&PluginCatalog>,
    machines: &[MachineInfo],
) -> Option<String> {
    let updates = updates_of(infos, catalog);
    let enabled = |id: &str| infos.iter().any(|info| info.id == id && info.enabled);
    let stopped: Vec<(&str, &CatalogPlugin)> = (targets.iter())
        .filter(|target| enabled(&target.id))
        .filter_map(|target| Some((target.name.as_str(), *updates.get(&target.id)?)))
        .filter(|(_, plugin)| machines.iter().any(|m| too_old_for(m, plugin)))
        .collect();
    let old = names((machines.iter()).filter(|m| stopped.iter().any(|(_, plugin)| too_old_for(m, plugin))));
    let plugins: Vec<&str> = stopped.iter().map(|(name, _)| *name).collect();
    (!old.is_empty()).then(|| {
        format!(
            "{old} の gasho-daemon は古いので、次のプラグインの新しいバージョンは、そこでは動きません：{}。先に gasho-daemon を更新してください。",
            plugins.join("、")
        )
    })
}

/// What the dialog that asks first says under the list of what it updates (gasho-web's `ConfirmPluginUpdates`).
pub const UPDATE_ALL_NOTES: [&str; 3] = [
    "1つずつ順に、GashoPlugins の新しいバージョンを取ってきて入れ替えます。入れ替えると、開いている画面と gasho-daemon で、すぐに新しいバージョンが動きます。",
    "うまくいかなかったプラグインはそのままにして、残りを続けます。",
    "この画面を離れると、そのとき更新しているプラグインのあとは更新しません。",
];

/// What the dialog before a plugin is added says that it can do, below what it asks (gasho-web's `InstallDialog`).
pub const INSTALL_NOTE: &str = "入れると、すぐに有効になります。コマンド・リポジトリのファイル・GitHub・セッションについて、できるのは上に挙げたことだけです。セッションと worktree の一覧は、どのプラグインも読めます。";

/// What it says after that of a plugin that may run commands.
pub const INSTALL_COMMANDS_NOTE: &str = "コマンドは、working server を動かしている人の権限で動きます。";

/// What it says below that of a plugin with a part on the working servers.
pub const INSTALL_MACHINES_NOTE: &str =
    "working server で動く部分は、すべての working server で動かします（あとから登録したものでも）。";

/// A run of 「すべて更新」 of the plugins screen: what is left, the one being updated (and the request it waits for),
/// and how each went. Each update is over when gasho-hub answers its `plugin.update`; a failure does not stop the rest.
/// The 端末 screen's run (`bulk_update`) has the same shape, but waits for the working servers to say how theirs went.
pub struct UpdateAll {
    queue: VecDeque<UpdateTarget>,
    total: usize,
    running: Option<(UpdateTarget, Option<String>)>,
    /// Why a plugin's update did not go, by plugin id.
    pub failures: HashMap<String, String>,
}

impl UpdateAll {
    pub fn new(targets: Vec<UpdateTarget>) -> Self {
        Self {
            total: targets.len(),
            queue: targets.into(),
            running: None,
            failures: HashMap::new(),
        }
    }

    /// The one being updated: its place in the run (from 1), how many the run updates, and it.
    pub fn progress(&self) -> Option<(usize, usize, &UpdateTarget)> {
        let (target, _) = self.running.as_ref()?;
        Some((self.total - self.queue.len(), self.total, target))
    }

    /// The next to be updated while none is, as [`Self::progress`]: all that are left wait for another command.
    pub fn waiting(&self) -> Option<(usize, usize, &UpdateTarget)> {
        let target = self.queue.front().filter(|_| self.running.is_none())?;
        Some((self.total - self.queue.len() + 1, self.total, target))
    }

    /// Whether nothing is left to do.
    pub fn is_finished(&self) -> bool {
        self.queue.is_empty() && self.running.is_none()
    }

    /// Leaves the rest: the screen was left. The one being updated goes on.
    pub fn cancel(&mut self) {
        self.queue.clear();
    }

    /// Forgets how a plugin went: it is updated by itself.
    pub fn forget(&mut self, id: &str) {
        self.failures.remove(id);
    }

    /// Takes the next target off the queue once none is being updated, to send its command; skips those that cannot
    /// be updated any more (`still` says no: updated or removed meanwhile).
    pub fn begin_next(&mut self, still: impl Fn(&UpdateTarget) -> bool) -> Option<UpdateTarget> {
        self.begin_next_free(still, |_| false)
    }

    /// As [`Self::begin_next`], leaving for later those that wait for the answer to another command (`busy`): none
    /// while all that are left do.
    pub fn begin_next_free(
        &mut self,
        still: impl Fn(&UpdateTarget) -> bool,
        busy: impl Fn(&UpdateTarget) -> bool,
    ) -> Option<UpdateTarget> {
        if self.running.is_some() {
            return None;
        }
        let mut at = 0;
        while let Some(target) = self.queue.get(at) {
            if !still(target) {
                self.queue.remove(at);
            } else if busy(target) {
                at += 1;
            } else {
                let target = self.queue.remove(at)?;
                self.running = Some((target.clone(), None));
                return Some(target);
            }
        }
        None
    }

    /// The command was sent as `request_id`.
    pub fn sent(&mut self, request_id: String) {
        if let Some((_, request)) = &mut self.running {
            *request = Some(request_id);
        }
    }

    /// Whether `request_id` is of the command being waited for.
    pub fn waits_for(&self, request_id: &str) -> bool {
        matches!(&self.running, Some((_, Some(request))) if request == request_id)
    }

    /// The command could not be sent, for `why`.
    pub fn send_failed(&mut self, why: &str) {
        if let Some((target, _)) = self.running.take() {
            self.fail(target, why);
        }
    }

    /// The answer to the command: `ok`, or why not (if it says). `false` when it is not the one being waited for.
    pub fn answered(&mut self, request_id: &str, ok: bool, why: Option<&str>) -> bool {
        let Some((target, _)) = self
            .running
            .take_if(|(_, request)| request.as_deref() == Some(request_id))
        else {
            return false;
        };
        if !ok {
            self.fail(target, why.unwrap_or_default());
        }
        true
    }

    fn fail(&mut self, target: UpdateTarget, why: &str) {
        let text = format!("{} に更新できませんでした。{why}", target.to);
        self.failures.insert(target.id, text);
    }
}

/// What the plugins screen says of an enabled plugin whose views, of components (plugin API 2, `wasm.contributes`), this
/// app does not draw: only Gasho Canary does (4rtofl/Gasho.GPUI#852 (10)).
pub const COMPONENT_VIEWS_NOTE: &str = "画面に足す部分は、この Gasho では動きません（Gasho Canary で使えます）。";

/// Why an installed plugin of the old make does not run ([`PluginManifest::of_the_old_make`]), in gasho-hub's words
/// (`OldMakeNotRun`).
pub const OLD_MAKE_NOTE: &str =
    "このプラグインは古い作り（web.js・daemon.js）なので、動かせません。新しいバージョンに更新してください。";

/// The tabs of the grid of cards (gasho-web's `PluginTab`): what is installed, the catalog (installed or not), and what
/// can be updated now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PluginTab {
    Installed,
    #[default]
    Find,
    Updates,
}

impl PluginTab {
    pub const ALL: [PluginTab; 3] = [Self::Installed, Self::Find, Self::Updates];

    pub fn label(self) -> &'static str {
        match self {
            Self::Installed => "入れているもの",
            Self::Find => "探す",
            Self::Updates => "更新",
        }
    }
}

/// A plugin as a card of the grid shows it (gasho-web's `PluginEntry`): installed (`info`), in the catalog (`catalog`),
/// or both.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginEntry<'a> {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    /// The installed version, or else the catalog's.
    pub version: Option<String>,
    /// The id of its genre.
    pub genre: Option<String>,
    /// What it asks Gasho to do ([`PluginManifest::asks`]): the installed version, or else the catalog's.
    pub permissions: Vec<String>,
    /// Whether it has a part that runs on the working servers.
    pub daemon: bool,
    /// Where it runs besides the screens.
    pub runs_on: RunsOn,
    pub info: Option<&'a PluginInfo>,
    pub catalog: Option<&'a CatalogPlugin>,
    /// The catalog's newer version of the installed one.
    pub update: Option<&'a CatalogPlugin>,
}

/// Where a plugin's parts run besides this app (gasho-web's 「動く場所」 of the detail).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunsOn {
    /// Nowhere else: no part runs on the working servers nor on gasho-hub.
    Screens,
    /// On every working server: a `daemon` or a `wasm.daemon` (as gasho-hub's `HasDaemonPart`).
    Machines,
    /// On gasho-hub: a `wasm.hub`.
    Hub,
    /// On gasho-hub and on every working server.
    HubAndMachines,
}

impl RunsOn {
    /// Where the parts in its manifest run.
    pub fn of_manifest(manifest: &PluginManifest) -> Self {
        let wasm = manifest.wasm.as_ref();
        let machines = manifest.daemon.is_some() || wasm.is_some_and(|w| w.daemon.is_some());
        let hub = wasm.is_some_and(|w| w.hub.is_some());
        match (hub, machines) {
            (true, true) => Self::HubAndMachines,
            (true, false) => Self::Hub,
            (false, true) => Self::Machines,
            (false, false) => Self::Screens,
        }
    }

    /// Where the catalog says it runs: with parts of plugin API 2 (`wasm`) and none on the working servers (`daemon`), on
    /// gasho-hub.
    pub fn of_catalog(plugin: &CatalogPlugin) -> Self {
        if plugin.daemon {
            Self::Machines
        } else if plugin.wasm.is_some() {
            Self::Hub
        } else {
            Self::Screens
        }
    }

    /// Whether it runs on the working servers.
    pub fn on_machines(self) -> bool {
        matches!(self, Self::Machines | Self::HubAndMachines)
    }
}

impl PluginEntry<'_> {
    /// Whether it has a newer version that this Gasho can run (as the sidebar's badge counts them).
    pub fn can_update(&self) -> bool {
        self.update.is_some_and(|u| api_supported(&u.api))
    }

    /// What is told before it is added, or updated if it is enabled ([`old_daemons_note`]).
    pub fn old_daemons_note(&self, machines: &[MachineInfo]) -> Option<String> {
        let next = match self.info {
            Some(info) => self.update.filter(|_| info.enabled),
            None => self.catalog,
        };
        old_daemons_note(next.filter(|c| api_supported(&c.api))?, machines)
    }

    fn in_tab(&self, tab: PluginTab) -> bool {
        match tab {
            PluginTab::Installed => self.info.is_some(),
            PluginTab::Find => self.catalog.is_some(),
            PluginTab::Updates => self.can_update(),
        }
    }
}

/// Every plugin to show, by name: the installed ones and the catalog's (gasho-web's `pluginEntries`). Those in
/// `removed` are shown as not installed (to be removed once 「元に戻す」 is no longer offered, or being removed).
pub fn plugin_entries<'a>(
    infos: &'a [PluginInfo],
    catalog: Option<&'a PluginCatalog>,
    removed: &HashSet<String>,
) -> Vec<PluginEntry<'a>> {
    let updates = updates_of(infos, catalog);
    let installed: Vec<&PluginInfo> = infos.iter().filter(|i| !removed.contains(&i.id)).collect();
    let listed: &[CatalogPlugin] = catalog.map_or(&[], |c| &c.plugins);
    let mut ids: Vec<&str> = installed.iter().map(|i| i.id.as_str()).collect();
    for p in listed {
        if !ids.contains(&p.id.as_str()) {
            ids.push(&p.id);
        }
    }
    let mut entries: Vec<PluginEntry> = ids
        .into_iter()
        .map(|id| {
            let info = installed.iter().copied().find(|i| i.id == id);
            let c = listed.iter().find(|p| p.id == id);
            let m = info.map(|i| &i.manifest);
            let runs_on = match (m, c) {
                (Some(m), _) => RunsOn::of_manifest(m),
                (None, Some(c)) => RunsOn::of_catalog(c),
                (None, None) => RunsOn::Screens,
            };
            let pick = |own: Option<&str>, theirs: Option<&str>| {
                own.filter(|s| !s.is_empty())
                    .or(theirs.filter(|s| !s.is_empty()))
                    .map(str::to_owned)
            };
            PluginEntry {
                id: id.to_owned(),
                name: pick(m.map(|m| m.name.as_str()), c.map(|c| c.name.as_str())).unwrap_or_else(|| id.to_owned()),
                description: pick(
                    m.and_then(|m| m.description.as_deref()),
                    c.and_then(|c| c.description.as_deref()),
                ),
                version: pick(m.map(|m| m.version.as_str()), c.map(|c| c.version.as_str())),
                genre: match info {
                    Some(info) => genre_of(info, catalog).map(str::to_owned),
                    None => c.and_then(|c| c.genre.clone()),
                },
                permissions: match (m, c) {
                    (Some(m), _) => m.asks(),
                    (None, Some(c)) => c.asks(),
                    (None, None) => Vec::new(),
                },
                daemon: runs_on.on_machines(),
                runs_on,
                info,
                catalog: c,
                update: info.and_then(|i| updates.get(&i.id).copied()),
            }
        })
        .collect();
    entries.sort_by_cached_key(|e| fold(&e.name));
    entries
}

/// How many entries each tab has, in the order of [`PluginTab::ALL`].
pub fn tab_counts(entries: &[PluginEntry]) -> [usize; 3] {
    PluginTab::ALL.map(|tab| entries.iter().filter(|e| e.in_tab(tab)).count())
}

/// The entries a tab, a genre (none: every genre) and the words of the search box leave (gasho-web's `filterEntries`):
/// the words are looked for in the name, the description, the id and the genre's name, any case.
pub fn filter_entries<'a, 'b>(
    entries: &'b [PluginEntry<'a>],
    tab: PluginTab,
    genre: Option<&str>,
    query: &str,
    catalog: Option<&PluginCatalog>,
) -> Vec<&'b PluginEntry<'a>> {
    let q = query.trim().to_lowercase();
    entries
        .iter()
        .filter(|e| e.in_tab(tab))
        .filter(|e| genre.is_none() || e.genre.as_deref() == genre)
        .filter(|e| {
            q.is_empty()
                || [
                    Some(e.name.as_str()),
                    e.description.as_deref(),
                    Some(e.id.as_str()),
                    genre_name(catalog, e.genre.as_deref()),
                ]
                .into_iter()
                .flatten()
                .any(|s| s.to_lowercase().contains(&q))
        })
        .collect()
}

/// The letters on a card's tile, in place of an icon (gasho-web's `monogram`): the initials of the first two words
/// ("GitHub Review" → "GR"), a short word whole ("Git"), the capitals of one word ("GitHub" → "GH"), or else the first
/// letter ("カンバン" → "カ").
pub fn monogram(name: &str) -> String {
    let words: Vec<&str> = name
        .trim()
        .split([' ', '\t', '\n', '_', '-'])
        .filter(|w| !w.is_empty())
        .collect();
    let first = words.first().copied().unwrap_or_default();
    if !first.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return first.chars().take(1).collect();
    }
    if let Some(second) = words.get(1) {
        let initials: String = first.chars().take(1).chain(second.chars().take(1)).collect();
        return initials.to_uppercase();
    }
    if first.chars().count() <= 3 {
        return first.to_owned();
    }
    let capitals: Vec<char> = first.chars().filter(char::is_ascii_uppercase).collect();
    if capitals.len() >= 2 {
        capitals[..2].iter().collect()
    } else {
        first.chars().take(1).collect::<String>().to_uppercase()
    }
}

/// How pressing a thing to know of a plugin is: its color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Error,
    Warning,
    Muted,
}

/// What is to know of a plugin, most pressing first (gasho-web's `statusOf`): why it cannot be used, what stands in its
/// way, that it is disabled or being developed. A card shows the first; the detail shows them all. `machines`: the ids
/// of the working servers; `note`: [`plugin_note`]'s; `web_unused`: what it adds to the screens is not shown here.
pub fn status_of(
    entry: &PluginEntry,
    machines: &[&str],
    missing: bool,
    note: Option<&str>,
    web_unused: bool,
) -> Vec<(String, Tone)> {
    let mut out = Vec::new();
    let Some(info) = entry.info else {
        if let Some(c) = entry.catalog.filter(|c| !api_supported(&c.api)) {
            out.push((needs_api(&c.api), Tone::Warning));
        }
        return out;
    };
    // One that Gasho took in is to be removed, whatever stops it: its `note` says so.
    let why = info.not_run().filter(|_| !ABSORBED_PLUGINS.contains(&info.id.as_str()));
    if let Some(why) = why {
        out.push((why.to_owned(), Tone::Error));
    }
    // How a daemon.js stands on the working servers is the same matter.
    if info.enabled && entry.daemon && !info.of_the_old_make() {
        let states: Vec<Option<PluginDaemonState>> =
            machines.iter().map(|m| info.daemon.get(*m).map(|d| d.state)).collect();
        if states.contains(&Some(PluginDaemonState::Failed)) {
            out.push(("working server で動かせていません。".into(), Tone::Error));
        }
        if states.contains(&Some(PluginDaemonState::Old)) {
            out.push(("gasho-daemon が古い working server があります。".into(), Tone::Warning));
        }
    }
    if missing {
        out.push(("GashoPlugins の一覧にありません。".into(), Tone::Warning));
    }
    if let Some(note) = note {
        out.push((note.to_owned(), Tone::Warning));
    }
    if let Some(u) = entry.update.filter(|u| !api_supported(&u.api)) {
        out.push((format!("{} は API {} が要ります。", u.version, u.api), Tone::Muted));
    }
    if !info.enabled {
        out.push(("無効にしています。".into(), Tone::Muted));
    }
    if info.dev {
        out.push(("開発中（リンクで入れたもの）".into(), Tone::Muted));
    }
    if web_unused && info.enabled {
        out.push((COMPONENT_VIEWS_NOTE.into(), Tone::Muted));
    }
    out
}

/// Why a plugin of the catalog cannot be added: the plugin API it needs.
pub fn needs_api(api: &str) -> String {
    format!("この Gasho では使えません（プラグインの API {api} が要ります）。")
}
