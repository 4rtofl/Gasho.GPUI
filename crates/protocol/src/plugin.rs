// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins gasho-hub keeps and the catalog of GashoPlugins, as `packages/protocol` of gasho-web has them
//! (`PluginInfo`, `PluginCatalog`, …).

use std::collections::HashMap;

use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::read::null_as_default;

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
    // Plugin API 2.3's ([`Self::before_2_3`]).
    /// The group (`sessionPanelGroups`) the button of a panel is in, by its id, which the plugins share.
    #[serde(default, deserialize_with = "well_formed")]
    pub group: Option<String>,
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

    /// It, of a plugin for a plugin API before 2.3, which has none of what came with that.
    pub fn before_2_3(self) -> Self {
        Self { group: None, ..self }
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

/// What a plugin asks Gasho to do, by the names of gasho-plugin.json's `permissions`: `own`, and what its parts of plugin API 2 ask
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
