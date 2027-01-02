// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The file the app keeps between runs: the gasho-hub URL it found and, once paired, the device's token, and how the
//! sidebar and home were left.

use std::collections::BTreeMap;
use std::ffi::OsString;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use std::fs;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use std::io;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use crate::i18n;
use crate::worktree::grouping::Grouping;

/// On the web, the page keeps the settings in place of a file.
#[cfg(target_family = "wasm")]
mod page;
#[cfg(target_family = "wasm")]
pub use page::{inherit, load, path, save, store, tell_unsaved};

/// On Android, the app that holds this library does.
#[cfg(any(target_os = "android", test))]
pub(crate) mod android;
#[cfg(target_os = "android")]
pub use android::{inherit, load, path, save, store};

/// Names the file in place of the one under the platform's configuration folder.
pub const PATH_VAR: &str = "GASHO_GPUI_CONFIG";

pub const CHAT_TEXT_DEFAULT: u16 = 14;
pub const CHAT_TEXT_MIN: u16 = 12;
pub const CHAT_TEXT_MAX: u16 = 20;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    /// gasho-hub's base URL, as `/api/health` answered it, such as `http://127.0.0.1:7742`.
    pub server: String,
    /// Absent until the device pairs, and again after it logs out: the URL stays, so that it pairs again at the same hub.
    #[serde(flatten)]
    pub device: Option<Device>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_text_size: Option<u16>,
    /// Absent until the settings screen saves a choice: desktop notifications are off, as Web Push is until it is turned on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<Notify>,
    /// Kept through a logout, as the URL and the text size are: they are this machine's, not the device's.
    #[serde(default, skip_serializing_if = "Sidebar::is_default")]
    pub sidebar: Sidebar,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub home_tile_order: Vec<String>,
    /// The sessions' ids of each worktree's tabs, by the worktree's key ([`crate::worktree::key`]), in the order they
    /// were dragged into. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tab_order: BTreeMap<String, Vec<String>>,
    /// The width of the panel beside a session once its edge was moved, the same for every panel (gasho-web's
    /// `gasho.panelWidth`); absent, 40% of the window. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub panel_width: Option<u16>,
    /// The sections of the settings screen left open, by gasho-web's keys (`gasho.settingsOpen`); all are folded at
    /// first. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings_open: Vec<String>,
    /// The list of the work running in the background above the message box was hidden with its button, for every
    /// session (gasho-web's `gasho.backgroundList`). Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub background_hidden: bool,
    /// The conversations open outside Gasho in each worktree when the banner above its tabs was closed (gasho-web's
    /// `gasho.outsideSessions.dismissed`): while only they are open, it stays closed. Kept through a logout, as
    /// gasho-web's localStorage is.
    #[serde(default, skip_serializing_if = "crate::outside::OutsideDismissed::is_empty")]
    pub outside_dismissed: crate::outside::OutsideDismissed,
    /// How the panels beside a session show what they show (gasho-web's `gasho.files.wrap`, `gasho.files.source` and
    /// `gasho.branchList`). Kept through a logout, as gasho-web's localStorage is.
    #[serde(default, skip_serializing_if = "PanelFlags::is_default")]
    pub panel_flags: PanelFlags,
    /// The values of the theme plugin in use, by name, as gasho-web keeps them in localStorage (`gasho.theme`) for its
    /// `index.html` to set them before the page is drawn: the window opens in them, not in Gasho's own colors first.
    /// The plugins gasho-hub sends replace them. Kept through a logout, as gasho-web's localStorage is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub theme: BTreeMap<String, String>,
    /// The theme picked in 設定 › 表示 of Gasho Canary, by its id (the trial feature theme-setting,
    /// 4rtofl/Gasho.Epic#1255); absent until one is, while the theme plugin enabled is followed. Gasho keeps it as it is,
    /// and draws with the plugin's. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picked_theme: Option<String>,
    /// When the conversation of each Reaction was last opened on this machine, in ms since the epoch, by
    /// `<working server>/<automation>` (gasho-web's `gasho.reactions.opened`, 4rtofl/Gasho.Epic#823): what it posted
    /// after then is not read. One seen for the first time is put in as read then. Kept through a logout, as gasho-web's
    /// localStorage is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reactions_opened: BTreeMap<String, f64>,
    /// The Reaction whose conversation was opened last, by the same key (`gasho.reactions.last`): 「Reactions」 opens it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reactions_last: Option<String>,
    /// The session screen's header was hidden in a roomy window (gasho-web's `gasho.sessionHeader`); absent, it shows.
    /// Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub session_header_hidden: bool,
    /// The message box puts in a line break with Enter and sends with Ctrl+Enter (⌘+Enter), as chosen in 「一般」 while
    /// the trial feature [`crate::trial::CTRL_ENTER_SEND`] is Gasho's (gasho-web's `gasho.ctrlEnterSend`). Kept through a
    /// logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ctrl_enter_send: bool,
    /// The cards of replies a message was sent from (g2rusl, 4rtofl/Gasho.GPUI#785), the latest last, so that the work
    /// one starts is not started again: `<working server>/<session>/<entry>/<ticket>`. Kept through a logout, as the
    /// sidebar is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sent_cards: Vec<String>,
    /// The session screen's header is an island over the conversation, as switched in 設定 › 表示 of Gasho Canary (the trial
    /// feature header-island, 4rtofl/Gasho.GPUI#1071); absent, it is the row. Gasho keeps it as it is, and has its own
    /// header. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub island_header: bool,
    /// 合掌モード, switched by the easter egg of 設定 › 端末 of Gasho Canary (4rtofl/Gasho.Epic#2263): the agents are told to put
    /// no emoji in their replies but one 🙏 where they ask for something. Off until it is switched. Gasho keeps it as it is,
    /// and tells the agents nothing. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gassho_mode: bool,
    /// The language picked in 「言語」 of 設定 › 表示 of Gasho Canary, by its tag ([`crate::i18n::Language::tag`]; the trial
    /// feature display-language, 4rtofl/Gasho.Epic#1286); absent, the OS's is followed. One the app does not offer is kept
    /// as it is, and the OS's followed meanwhile. Kept through a logout, as the sidebar is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// What the plugins keep on this device by the screen action `keep`, by plugin and name (gasho-web's
    /// `gasho.pluginKept:<plugin>`), in Gasho Canary; Gasho keeps it as it is. Kept through a logout, as gasho-web's
    /// localStorage is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub plugin_kept: BTreeMap<String, BTreeMap<String, String>>,
    /// What this device keeps of the plugins' views (the trial feature wasm-plugins, Gasho Canary's alone): the drafts
    /// of their fields. Kept through a logout, as gasho-web's localStorage is.
    #[cfg(feature = "canary")]
    #[serde(default, skip_serializing_if = "crate::plugin_drafts::OnDevice::is_empty")]
    pub plugin_views: crate::plugin_drafts::OnDevice,
}

/// How the panels beside a session were left showing what they show; absent, as a computer's gasho-web shows it first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanelFlags {
    /// The file panel wraps long lines (`gasho.files.wrap`, off on a computer).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub files_wrap: bool,
    /// The file panel shows Markdown and SVG as their text (`gasho.files.source`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub files_source: bool,
    /// The branch graph's list of branches is folded (`gasho.branchList` off).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub branches_folded: bool,
    /// A comment on the page of the IntegratedBrowser is sent as it is written (「即時投稿」, the trial feature
    /// integrated-browser).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub browser_post_now: bool,
}

impl PanelFlags {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The plugins' lists of the sessions, as this device keeps them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PluginLists {
    /// The one shown last: as the app starts, it is waited for, and the worktrees do not show meanwhile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shown: Option<ShownList>,
    /// By the plugin's id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub lists: BTreeMap<String, PluginList>,
}

impl PluginLists {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The plugin whose list of the sessions showed, and whether it hid the tabs of the other sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShownList {
    pub plugin: String,
    #[serde(default)]
    pub hide_tabs: bool,
}

/// What this device keeps of a plugin's list of the sessions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PluginList {
    /// The categories' ids, in the order dragged into.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    /// The keys of the sessions of each category, by its id, in the order dragged into.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub sessions: BTreeMap<String, Vec<String>>,
    /// The categories folded.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub folded: Vec<String>,
}

/// Which notifications of gasho-hub this device shows as the OS's desktop notifications.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notify {
    pub enabled: bool,
    /// `GashoNotification::kind`s: "done", "permission", "idle", "error".
    pub kinds: Vec<String>,
    /// Those of the sessions another one started are left out, but what they ask and their errors, as switched in 設定 ›
    /// 通知 of Gasho Canary (the trial feature worker-notices, 4rtofl/Gasho.Epic#2278). Gasho keeps it as it is, and
    /// shows them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub workers_muted: bool,
}

impl Default for Notify {
    fn default() -> Self {
        Self {
            enabled: false,
            kinds: crate::notify::DEFAULT_KINDS
                .iter()
                .map(|&kind| kind.to_owned())
                .collect(),
            workers_muted: false,
        }
    }
}

/// How the sidebar was left, read back when the app opens. A file without it (or without some of it) opens as the app
/// does when new. Folded to its icons or not, it opens unfolded, as gasho-web's: the `collapsed` of a file written
/// before then is not read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sidebar {
    /// Its width in px when dragged off its own; `None` for its own.
    pub width: Option<u16>,
    /// The repositories the list is narrowed to, by their working server's id and their folder (gasho-web's
    /// `RepoChoice.key`). Those of a file written before then, by name, narrow nothing.
    pub repos: Vec<String>,
    /// The worktrees are not nested under those they were started from (gasho-web's `worktreeNesting` off).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unnested: bool,
    /// The worktrees' keys in the order they were dragged into.
    pub order: Vec<String>,
    /// The worktrees whose nested worktrees are folded, by key.
    pub folded: Vec<String>,
    /// The Reactions' stack is folded under their heading (4rtofl/Gasho.Epic#950).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reactions_folded: bool,
    /// The items over the worktrees are tiles with their icon alone (the trial feature sidebar-tiles,
    /// 4rtofl/Gasho.Epic#1231), and not rows with their names. Gasho keeps it as it is, and shows the rows.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub item_tiles: bool,
    #[serde(skip_serializing_if = "Grouping::is_default")]
    pub grouping: Grouping,
    /// Category IDs are scoped to the grouping that produced them.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub folded_groups: BTreeMap<Grouping, Vec<String>>,
    /// The categories' ids of each grouping, in the order dragged into.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub group_order: BTreeMap<Grouping, Vec<String>>,
    /// The worktrees' keys in each category of each grouping, by the category's id, in the order dragged into: kept on
    /// this device, as gasho-web keeps them in each browser. Which heading made by hand a worktree is under is
    /// gasho-hub's.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub row_order: BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
    /// The order under the headings made by hand, as a file written before `row_order` keeps it: read into
    /// `row_order`, and not written.
    #[serde(skip_serializing)]
    pub heading_order: BTreeMap<String, Vec<String>>,
    /// The lists of the sessions that plugins give in place of the worktrees (4rtofl/Gasho.GPUI#845), in Gasho Canary;
    /// Gasho keeps them as they are.
    #[serde(skip_serializing_if = "PluginLists::is_default")]
    pub plugin_lists: PluginLists,
    /// The worktrees kept in the list once their sessions are gone.
    #[serde(skip_serializing_if = "crate::worktree::Kept::is_empty")]
    pub kept: crate::worktree::Kept,
    /// The session each worktree had open last, by the worktree's key.
    pub last_opened: BTreeMap<String, String>,
    /// The key of the worktree whose page or session was open last, opened again when the app starts; `None` when
    /// another screen (the home) was. Kept through a logout, as `last_opened` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<String>,
    /// The plugin's tab open in it, if one was (the trial feature wasm-plugins).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_tab: Option<crate::plugin::PluginAt>,
}

impl Sidebar {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// What `POST /api/pair` gave this device: sent back as the `gasho_device` cookie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub device_id: String,
    pub token: String,
    pub name: String,
}

/// The file for the platform `os` (as `std::env::consts::OS` names it), reading the environment through `var`. `None`
/// when the variables it needs are missing.
pub fn resolve_path(os: &str, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let var = |name: &str| var(name).filter(|v| !v.is_empty());
    if let Some(path) = var(PATH_VAR) {
        return Some(path.into());
    }
    let dir = match os {
        "windows" => PathBuf::from(var("APPDATA")?),
        "macos" => PathBuf::from(var("HOME")?).join("Library").join("Application Support"),
        _ => match var("XDG_CONFIG_HOME") {
            Some(dir) => dir.into(),
            None => PathBuf::from(var("HOME")?).join(".config"),
        },
    };
    Some(dir.join("gasho").join(crate::edition::CONFIG_FILE))
}

/// The file for this machine.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn path() -> io::Result<PathBuf> {
    resolve_path(std::env::consts::OS, |name| std::env::var_os(name)).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            i18n::text_with("app-config-no-place", [("variable", PATH_VAR.into())]),
        )
    })
}

/// Gasho Canary's first run on a machine where Gasho was used: while it has no file of its own at `own`, it starts from
/// a copy of Gasho's beside it ([`crate::edition::INHERITS`]), so that it is paired with the same gasho-hub. Once its
/// own is there, nothing is copied again, and Gasho's file is never changed. Gasho copies nothing. Whether it copied.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn inherit(own: &Path) -> io::Result<bool> {
    let Some(from) = crate::edition::INHERITS else {
        return Ok(false);
    };
    if own.try_exists()? {
        return Ok(false);
    }
    let Some(config) = load(&own.with_file_name(from))? else {
        return Ok(false);
    };
    save(own, &config)?;
    Ok(true)
}

/// `None` when there is no file yet.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn load(path: &Path) -> io::Result<Option<Config>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Writes `config`, readable by the user alone on Unix: the token lets anyone holding it act as this device. It goes to a
/// file beside the one at `path`, renamed over it once whole and on the disk: cut short, the file is as it was.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn save(path: &Path, config: &Config) -> io::Result<()> {
    write_for_the_user(path, &serde_json::to_vec_pretty(config)?)
}

/// Writes `json` as [`save`] writes the settings.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub(crate) fn write_for_the_user(path: &Path, json: &[u8]) -> io::Result<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        create_dir(dir)?;
    }
    let path = follow_links(path)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let (temp, mut file) = loop {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let temp = path.with_file_name(format!(".gasho-config-{}-{seq}.tmp", std::process::id()));
        match options.open(&temp) {
            Ok(file) => break (temp, file),
            // Left by an app that was killed as it saved, with the same process id.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    };
    let written = io::Write::write_all(&mut file, json).and_then(|()| file.sync_all());
    drop(file);
    written.and_then(|()| fs::rename(&temp, &path)).inspect_err(|_| {
        fs::remove_file(&temp).ok();
    })
}

/// The file `path` leads to through symbolic links, there or not: a rename over `path` would replace the link.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
fn follow_links(path: &Path) -> io::Result<PathBuf> {
    // Links that go around fail here, and end below.
    if let Err(e) = fs::metadata(path)
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(e);
    }
    let mut path = path.to_owned();
    while let Ok(to) = fs::read_link(&path) {
        path = path.parent().unwrap_or(Path::new("")).join(to);
    }
    Ok(path)
}

// Only the folders it creates get 0700: one that is there already (a GASHO_GPUI_CONFIG in /tmp) belongs to others too.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
fn create_dir(dir: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// [`save`] for the steps that go on once `config` is kept: written on return, or why it could not be, on the web too,
/// where [`save`] does not wait for the page.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub async fn store(path: &Path, config: &Config) -> io::Result<()> {
    save(path, config)
}
