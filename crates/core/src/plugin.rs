// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the plugins screen works out of the plugins gasho-hub keeps and the catalog of GashoPlugins, whose types are
//! gasho-gpui-protocol's: the newer versions of the installed plugins, the catalog's plugins by genre, and the settings
//! it may change. Only the managing is here: a plugin's web part and daemon part are not run by this app
//! (4rtofl/Gasho.GPUI#53).

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use gasho_gpui_protocol::plugin::*;

pub use crate::version::compare_versions;

use crate::i18n;
use crate::just_chat::JustChat;
use crate::palette::fold;
use crate::state::MachineInfo;
use crate::version::{api_parts, api_up_to};

/// The plugin API gasho-hub serves (its `plugins.API`): a plugin written for the same major and a minor up to it can be
/// added and updated from the catalog, as gasho-hub accepts it.
pub const PLUGIN_API: &str = "1.31";

/// The plugin API 2 whose views this Gasho draws: a plugin with none but those names it alone (gasho-plugin.json `api`).
/// Gasho (Stable), which draws none of them, adds and updates the same ones.
pub const WASM_API: &str = "2.3";

/// Whether plugins written for `api` ("1.0") can be used: a minor up to [`PLUGIN_API`]'s, or [`WASM_API`]'s, of its major.
pub fn api_supported(api: &str) -> bool {
    [PLUGIN_API, WASM_API].iter().any(|own| api_up_to(api, own))
}

/// The plugin `id`, installed, turned on and usable; or why it is not.
pub fn usable<'a>(infos: &'a [PluginInfo], id: &str) -> Result<&'a PluginInfo, Cow<'a, str>> {
    let info = turned_on(infos, id)?;
    match &info.error {
        Some(error) => Err(error.into()),
        None => Ok(info),
    }
}

fn turned_on<'a>(infos: &'a [PluginInfo], id: &str) -> Result<&'a PluginInfo, Cow<'a, str>> {
    let info = infos
        .iter()
        .find(|info| info.id == id)
        .ok_or_else(|| i18n::text("plugins-is-missing"))?;
    if info.enabled {
        Ok(info)
    } else {
        Err(i18n::text("plugins-is-disabled"))
    }
}

/// Built-in screens share a specific API contract with their daemon plugin. The built-in Chat goes on with its plugin once
/// its screens are of plugin API 2.
pub fn installed_builtin<'a>(infos: &'a [PluginInfo], id: &str, api: &str) -> Result<&'a PluginInfo, Cow<'a, str>> {
    let info = turned_on(infos, id)?;
    let own = &info.manifest.api;
    let serves = own == api || (id == JustChat::ID && api_up_to(own, WASM_API));
    if !serves || !api_supported(api) {
        return Err(i18n::text("plugins-api-unsupported"));
    }
    if let Some(error) = &info.error {
        return Err(error.into());
    }
    Ok(info)
}

/// What the screens call the state of a part.
pub trait DaemonStateText {
    fn label(self) -> Cow<'static, str>;
}

impl DaemonStateText for PluginDaemonState {
    fn label(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Running => "plugins-state-running",
            Self::Stopped => "plugins-state-stopped",
            Self::Off => "plugins-state-off",
            Self::Old => "plugins-state-old",
            Self::Failed => "plugins-state-failed",
            Self::Offline => "common-offline",
            Self::Unknown => "common-unknown",
        })
    }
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

/// What a plugin may do, in the words the screen uses (gasho-web's `PERMISSION_NAMES`); a permission it has no words
/// for is shown as it is.
pub fn permission_name(permission: &str) -> Cow<'_, str> {
    i18n::text(match permission {
        "session.input" => "plugins-may-input",
        "session.launch" => "plugins-may-launch",
        "session.remove" => "plugins-may-remove-session",
        "worktree.remove" => "plugins-may-remove-worktree",
        "session.notification" => "plugins-may-notification",
        "terminal" => "plugins-may-terminal",
        "process" => "plugins-may-process",
        // Of plugin API 2.1.
        "github.read" => "plugins-may-github-read",
        "github.write" => "plugins-may-github-write",
        "files.read" => "plugins-may-files-read",
        "session.read" => "plugins-may-session-read",
        "session.ask" => "plugins-may-session-ask",
        other => return other.into(),
    })
}

/// "権限：…" for a plugin that asks for any, with the `commands` it may run after what asks to.
pub fn permissions_text(permissions: &[String], commands: &[String]) -> Option<String> {
    let name = |permission: &String| match permission_name(permission) {
        name if permission == "process" && !commands.is_empty() => i18n::text_with(
            "plugins-may-process-only",
            [("name", name.into()), ("commands", i18n::dotted(commands).into())],
        ),
        name => name.into_owned(),
    };
    (!permissions.is_empty()).then(|| {
        let names = i18n::listed(permissions.iter().map(name));
        i18n::text_with("plugins-permissions", [("permissions", names.into())])
    })
}

/// The plugins whose parts Gasho took in (gasho-web's `lib/absorbed-plugins.ts`, 4rtofl/Gasho.Epic#218): the plugins
/// screen asks for one still installed to be removed.
pub const ABSORBED_PLUGINS: [&str; 4] = ["better-worktree-list", "worktree-status", "pondering", "image-preview"];

/// The text of what the plugins screen tells on the card of such a plugin.
pub const ABSORBED_NOTE: &str = "plugins-absorbed";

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
        return Some(i18n::text(ABSORBED_NOTE).into());
    }
    let themes = enabled_themes(infos);
    let (in_use, others) = themes.split_first()?;
    (others.iter().any(|t| t.id == info.id))
        .then(|| i18n::text_with("plugins-two-themes", [("theme", in_use.name().into())]))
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
pub fn parse_number(text: &str) -> Result<Value, Cow<'static, str>> {
    let not_a_number = || i18n::text("plugins-not-a-number");
    let number: f64 = text.trim().parse().map_err(|_| not_a_number())?;
    if !number.is_finite() {
        return Err(not_a_number());
    }
    // A whole number is sent as one, as JavaScript's JSON does.
    let value = if number.fract() == 0.0 && number.abs() < 9e15 {
        Value::from(number as i64)
    } else {
        serde_json::Number::from_f64(number)
            .map(Value::Number)
            .ok_or_else(not_a_number)?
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
    i18n::dotted(machines.map(|m| m.name.as_str()))
}

/// What is told before `plugin` is added or updated to, if its daemon part does not run on some of the working servers
/// connected, whose gasho-daemon is too old for it (as gasho-web does).
pub fn old_daemons_note(plugin: &CatalogPlugin, machines: &[MachineInfo]) -> Option<String> {
    let old = names(machines.iter().filter(|m| too_old_for(m, plugin)));
    (!old.is_empty()).then(|| i18n::text_with("plugins-old-daemons", [("servers", old.into())]))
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
        i18n::text_with(
            "plugins-old-daemons-of-all",
            [("servers", old.into()), ("plugins", i18n::listed(plugins).into())],
        )
    })
}

/// The texts the dialog that asks first has under the list of what it updates (gasho-web's `ConfirmPluginUpdates`).
pub const UPDATE_ALL_NOTES: [&str; 3] = [
    "plugins-update-all-how",
    "plugins-update-all-failed-one",
    "plugins-update-all-leaving",
];

/// `failed`, which says what could not be done, and then `why`.
pub fn failed_why(failed: &str, why: &str) -> String {
    i18n::text_with("plugins-failed-why", [("failed", failed.into()), ("why", why.into())])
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
        let failed = i18n::text_with("plugins-not-updated-to", [("version", target.to.into())]);
        let text = if why.is_empty() {
            failed
        } else {
            failed_why(&failed, why)
        };
        self.failures.insert(target.id, text);
    }
}

/// The text of what the plugins screen says of an enabled plugin whose web part this app does not run
/// (4rtofl/Gasho.GPUI#53): what it adds to gasho-web's screens is not shown here.
pub const WEB_PART_NOTE: &str = "plugins-web-part";

/// What it says instead of one with no web part, whose views are of components alone (plugin API 2,
/// `wasm.contributes`): only Gasho Canary draws those (4rtofl/Gasho.GPUI#852 (10)).
pub const COMPONENT_VIEWS_NOTE: &str = "plugins-component-views";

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

    pub fn label(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Installed => "plugins-tab-installed",
            Self::Find => "plugins-tab-find",
            Self::Updates => "plugins-tab-updates",
        })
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

/// Where a plugin runs besides Gasho's screens (gasho-web's 「動く場所」 of the detail).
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
    /// Not known: a plugin the catalog alone has, with parts of plugin API 2 (`wasm`) but no `daemon`, which may run
    /// on gasho-hub or the working servers (the catalog does not say which parts it has).
    Unknown,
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

    /// Where the catalog says it runs.
    pub fn of_catalog(plugin: &CatalogPlugin) -> Self {
        if plugin.daemon {
            Self::Machines
        } else if plugin.wasm.is_some() {
            Self::Unknown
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
    if let Some(error) = &info.error {
        out.push((error.clone(), Tone::Error));
    }
    if info.enabled && entry.daemon {
        let states: Vec<Option<PluginDaemonState>> =
            machines.iter().map(|m| info.daemon.get(*m).map(|d| d.state)).collect();
        if states.contains(&Some(PluginDaemonState::Failed)) {
            out.push((i18n::text("plugins-not-running").into(), Tone::Error));
        }
        if states.contains(&Some(PluginDaemonState::Old)) {
            out.push((i18n::text("plugins-old-daemon").into(), Tone::Warning));
        }
    }
    // One Gasho took in is not in the catalog any more, which its note says better.
    if missing && !ABSORBED_PLUGINS.contains(&info.id.as_str()) {
        out.push((i18n::text("plugins-not-in-catalog").into(), Tone::Warning));
    }
    if let Some(note) = note {
        out.push((note.to_owned(), Tone::Warning));
    }
    if let Some(u) = entry.update.filter(|u| !api_supported(&u.api)) {
        let needs = [("version", u.version.as_str().into()), ("api", u.api.as_str().into())];
        out.push((i18n::text_with("plugins-version-needs-api", needs), Tone::Muted));
    }
    if !info.enabled {
        out.push((i18n::text("plugins-disabled").into(), Tone::Muted));
    }
    if info.dev {
        out.push((i18n::text("plugins-in-development").into(), Tone::Muted));
    }
    if web_unused && info.enabled {
        let note = if info.manifest.web.is_some() {
            WEB_PART_NOTE
        } else {
            COMPONENT_VIEWS_NOTE
        };
        out.push((i18n::text(note).into(), Tone::Muted));
    }
    out
}

/// Why a plugin of the catalog cannot be added: the plugin API it needs.
pub fn needs_api(api: &str) -> String {
    i18n::text_with("plugins-needs-api", [("api", api.into())])
}
