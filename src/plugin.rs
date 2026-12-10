//! The plugins gasho-hub keeps and the catalog of GashoPlugins, as `packages/protocol` of gasho-web has them
//! (`PluginInfo`, `PluginCatalog`, …), and what the plugins screen works out of them: the newer versions of the
//! installed plugins, the catalog's plugins by genre, and the settings it may change. Only the managing is here: a
//! plugin's web part and daemon part are not run by this app (4rtofl/Gasho.GPUI#53).

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet, VecDeque};

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::palette::fold;
use crate::state::null_as_default;

/// The plugin API gasho-hub serves (its `plugins.API`): a plugin written for the same major and a minor up to it can be
/// added and updated from the catalog, as gasho-hub accepts it.
pub const PLUGIN_API: &str = "1.28";

/// Whether plugins written for `api` ("1.0") can be used: the same major, a minor up to [`PLUGIN_API`]'s.
pub fn api_supported(api: &str) -> bool {
    fn parts(api: &str) -> Option<(u32, u32)> {
        let (major, minor) = api.split_once('.')?;
        Some((major.parse().ok()?, minor.parse().ok()?))
    }
    match (parts(api), parts(PLUGIN_API)) {
        (Some((major, minor)), Some((own_major, own_minor))) => major == own_major && minor <= own_minor,
        _ => false,
    }
}

/// Built-in screens share a specific API contract with their daemon plugin.
pub fn installed_builtin<'a>(infos: &'a [PluginInfo], id: &str, api: &str) -> Result<&'a PluginInfo, &'a str> {
    let info = infos
        .iter()
        .find(|info| info.id == id)
        .ok_or("プラグインがインストールされていません。")?;
    if !info.enabled {
        return Err("プラグインが無効です。");
    }
    if info.manifest.api != api || !api_supported(api) {
        return Err("このバージョンのプラグイン API に対応していません。");
    }
    if let Some(error) = &info.error {
        return Err(error);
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
    #[serde(default, deserialize_with = "null_as_default")]
    pub permissions: Vec<String>,
    #[serde(default, deserialize_with = "settings_in_order")]
    pub settings: Vec<(String, PluginSetting)>,
    /// Present for a theme.
    #[serde(default)]
    pub theme: Option<Value>,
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
    /// By machine id: only a plugin with a daemon part has it.
    #[serde(default, deserialize_with = "null_as_default")]
    pub daemon: HashMap<String, DaemonState>,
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

/// What a plugin may do, in the words the screen uses; a permission it has no words for is shown as it is.
pub fn permission_name(permission: &str) -> &str {
    match permission {
        "session.input" => "セッションに発言を送る",
        "session.launch" => "セッションを起動する",
        "session.remove" => "セッションを削除する",
        other => other,
    }
}

/// "権限：…" for a plugin that asks for any.
pub fn permissions_text(permissions: &[String]) -> Option<String> {
    (!permissions.is_empty()).then(|| {
        let names: Vec<&str> = permissions.iter().map(|p| permission_name(p)).collect();
        format!("権限：{}", names.join("、"))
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

/// One plugin 「すべて更新」 updates: the version it has and the catalog's it is updated to, and the permissions that
/// version asks for (those the installed one does not ask for apart).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateTarget {
    pub id: String,
    pub name: String,
    pub from: String,
    pub to: String,
    pub permissions: Vec<String>,
    pub new_permissions: Vec<String>,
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
                permissions: newer.permissions.clone(),
                new_permissions: newer
                    .permissions
                    .iter()
                    .filter(|p| !info.manifest.permissions.contains(p))
                    .cloned()
                    .collect(),
            })
        })
        .collect()
}

/// What the dialog that asks first says: a line for each of `targets` with its versions and permissions, and what the
/// updates do.
pub fn describe_updates(targets: &[UpdateTarget]) -> String {
    let mut lines = Vec::new();
    for target in targets {
        lines.push(if target.from.is_empty() {
            format!("・{}：{}", target.name, target.to)
        } else {
            format!("・{}：{} → {}", target.name, target.from, target.to)
        });
        if let Some(text) = permissions_text(&target.permissions) {
            lines.push(format!("　{text}"));
        }
        if !target.new_permissions.is_empty() {
            let names: Vec<&str> = target.new_permissions.iter().map(|p| permission_name(p)).collect();
            lines.push(format!("　新しく要る権限：{}", names.join("、")));
        }
    }
    lines.push(String::new());
    lines.push(
        "1つずつ順に、GashoPlugins の新しいバージョンを取ってきて入れ替えます。入れ替えると、開いている画面と gasho-daemon で、すぐに新しいバージョンが動きます。"
            .into(),
    );
    lines.push("うまくいかなかったプラグインはそのままにして、残りを続けます。".into());
    lines.push("この画面を離れると、そのとき更新しているプラグインのあとは更新しません。".into());
    lines.join("\n")
}

/// A run of 「すべて更新」 of the plugins screen: what is left, the one being updated (and the request it waits for),
/// and how each went. Each update is over when gasho-hub answers its `plugin.update`; a failure does not stop the rest.
/// The 端末 screen's run (`bulk_update`) has the same shape, but waits for the working servers to say how theirs went.
pub struct UpdateAll {
    queue: VecDeque<UpdateTarget>,
    total: usize,
    running: Option<(UpdateTarget, Option<String>)>,
    /// Why a plugin's update did not go, by plugin id.
    pub failures: HashMap<String, String>,
    /// The version each plugin updated to, by plugin id.
    pub done: HashMap<String, String>,
}

impl UpdateAll {
    pub fn new(targets: Vec<UpdateTarget>) -> Self {
        Self {
            total: targets.len(),
            queue: targets.into(),
            running: None,
            failures: HashMap::new(),
            done: HashMap::new(),
        }
    }

    /// The one being updated: its place in the run (from 1), how many the run updates, and it.
    pub fn progress(&self) -> Option<(usize, usize, &UpdateTarget)> {
        let (target, _) = self.running.as_ref()?;
        Some((self.total - self.queue.len(), self.total, target))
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
        self.done.remove(id);
    }

    /// Takes the next target off the queue once none is being updated, to send its command; skips those that cannot
    /// be updated any more (`still` says no: updated or removed meanwhile).
    pub fn begin_next(&mut self, still: impl Fn(&UpdateTarget) -> bool) -> Option<UpdateTarget> {
        if self.running.is_some() {
            return None;
        }
        let target = std::iter::from_fn(|| self.queue.pop_front()).find(|t| still(t))?;
        self.running = Some((target.clone(), None));
        Some(target)
    }

    /// The command was sent as `request_id`.
    pub fn sent(&mut self, request_id: String) {
        if let Some((_, request)) = &mut self.running {
            *request = Some(request_id);
        }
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
        if ok {
            self.done.insert(target.id, target.to);
        } else {
            self.fail(target, why.unwrap_or_default());
        }
        true
    }

    fn fail(&mut self, target: UpdateTarget, why: &str) {
        let text = format!("{} に更新できませんでした。{why}", target.to);
        self.failures.insert(target.id, text);
    }
}
