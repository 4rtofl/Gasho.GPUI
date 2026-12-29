// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window: pairing with gasho-hub, then gasho-web's sidebar on the left (its pages and the worktrees of all
//! working servers) and the page or the session open on the right, with the command palette over them.

mod accordion;
mod accounts;
mod agent_activity;
mod anchored_list;
mod anim;
#[cfg(not(target_family = "wasm"))]
mod app_update;
#[cfg(target_family = "wasm")]
#[path = "no_updates.rs"]
mod app_update;
mod attached_image;
mod auth;
mod automations;
mod badge;
#[cfg(feature = "canary")]
mod browser_panel;
mod bubble;
mod builtin_plugins;
mod cleared;
mod clock;
mod clone_palette;
mod composer;
mod conversation_pick;
mod desktop_notices;
mod detail;
mod devices;
mod dialogs;
mod dock_panel;
mod effort_slider;
mod enter;
#[cfg(all(feature = "canary", not(target_family = "wasm")))]
pub mod file_viewer;
mod files_panel;
mod focus_ring;
pub mod fonts;
mod footer;
mod gauge;
mod graph_panel;
mod heatmap;
#[cfg(feature = "canary")]
mod highlight;
mod home;
pub mod icons;
mod image_size;
mod info_tip;
#[cfg(all(test, target_os = "linux"))]
mod info_tip_tests;
mod input;
#[cfg(feature = "just-chat")]
mod just_chat;
mod launcher;
mod lazy_rows;
mod markdown_view;
mod md_input;
#[cfg(target_family = "wasm")]
mod on_web;
mod pages;
mod palette;
mod parts;
mod peek_card;
mod pick_text;
mod pickers;
#[cfg(feature = "canary")]
mod plugin_tree_view;
#[cfg(feature = "canary")]
mod plugin_view;
mod plugins;
mod plugins_grid;
mod plus_menu;
#[cfg(feature = "canary")]
mod question_bubble;
mod radios;
mod range;
mod reactions;
mod reconnect;
mod ref_card;
mod registered_again;
mod reply_card;
#[cfg(feature = "canary")]
mod reply_html;
mod reply_visuals;
#[cfg(feature = "canary")]
mod rerouted;
mod resize_edge;
mod rich_text;
#[cfg(feature = "canary")]
mod scheduled;
mod screens;
mod scrollbar;
mod search_bar;
mod select;
mod session_pages;
mod session_tabs;
mod settings;
mod sheet;
#[cfg(feature = "canary")]
mod shortcuts;
mod sidebar;
mod skeleton;
#[cfg(feature = "canary")]
mod slash_commands;
mod sortable;
mod split_button;
mod spotlight_card;
mod stat_card;
mod stepper;
mod sticky;
mod tab_stops;
mod tabs;
mod terminal;
mod terminal_scrollbar;
mod theme;
mod toolbar_keys;
mod tooltip;
mod touch;
pub mod traffic_lights;
mod trail;
mod trial;
mod unanswered;
mod undo_toast;
#[cfg(all(test, target_os = "linux"))]
mod unreadable_tests;
#[cfg(feature = "canary")]
mod week_pace;
pub mod window_controls;

pub use app_update::Back;
pub use parts::Shell;

use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use egpui::OTPInput;
use gasho_gpui::app_badge::AppBadge;
use gasho_gpui::attachment::{self, AttachmentQueue, IncomingFile};
use gasho_gpui::cloneable::Cloneable;
use gasho_gpui::config;
use gasho_gpui::emoji;
use gasho_gpui::file_text::{decode_base64, is_svg};
use gasho_gpui::folders::{daemon_at_least, folder_choices, repo_folder_name};
use gasho_gpui::github_refs::Reading;
use gasho_gpui::hub::{self, Error, ProtocolMismatch};
use gasho_gpui::i18n;
use gasho_gpui::image_view::is_attached_image;
use gasho_gpui::launch::{Launch, LaunchFlow, LaunchOutcome, form_account, launch_account, launch_agent};
use gasho_gpui::model;
use gasho_gpui::notify;
use gasho_gpui::outside::{self, OutsideDismissed};
use gasho_gpui::palette::{PaletteIndex, PaletteItem, step};
use gasho_gpui::pending;
use gasho_gpui::plugin::{PluginAt, PluginInfo};
use gasho_gpui::prompt_history::PromptHistory;
use gasho_gpui::question::QuestionDraft;
#[cfg(feature = "canary")]
use gasho_gpui::question_bubbles::QuestionBubbles;
use gasho_gpui::reply_image::{ReplyImage, reply_image};
use gasho_gpui::session::{self, Connected};
use gasho_gpui::slash;
use gasho_gpui::state::{
    ANTIGRAVITY, CLAUDE, CODEX, CatalogModel, ClientToHub, CommandResult, FEATURES, GashoNotification,
    HiddenTranscripts, HubToClient, KEEP_HIDDEN, MachineInfo, Machines, PastConversation, PermissionDecision, PlanMode,
    QuestionAnswer, SentFileKind, SessionInfo, SessionProfile, SessionStatus, SkillInfo, Transcript, TranscriptBlock,
    TranscriptEntry, TranscriptRole, Watching, WorktreeHeading, agent_of, agent_speaker, display_name, not_connected,
    result_lost,
};
use gasho_gpui::transcript_group;
use gasho_gpui::turns;
use gasho_gpui::usage::{self, now_ms};
use gasho_gpui::working::{self, Working};
use gasho_gpui::worktree::grouping::{self, Group, Grouping};
use gasho_gpui::worktree::{self, Row, WorktreeEntry};
use gasho_gpui::ws;
#[cfg(all(test, target_os = "linux"))]
use gasho_gpui_test_support as test_hub;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, Keystroke, Pixels, ScrollHandle, SharedString,
    Task, Window, div, prelude::*, px,
};
use web_time::Instant;

use composer::{PermissionCard, permission_card};
use input::{HistoryNav, InputEvent, Nav, Placeholder, TextInput};
use parts::Versioned;
use theme::StatusDot;

/// How many transcript entries to ask for at a time.
const PAGE: u64 = 50;

/// How near the end of the transcript it must be scrolled to follow what comes, as on gasho-web.
const FOLLOW: f32 = 120.;

/// The most characters an input may have.
pub const MAX_INPUT: usize = 20_000;

/// How long an input is, as its counter shows it: in UTF-16 units, as gasho-web's `text.length` counts it (an emoji
/// such as 😀 is 2).
pub fn input_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// How long a card whose answer was taken keeps its buttons disabled (gasho-web's `useAnswer`): its request leaves the
/// session's list meanwhile, and the card with it.
const ANSWERED_FOR: Duration = Duration::from_secs(15);

/// The button of a permission's card an answer was sent with, which says 送信中… until the answer is taken or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pressed {
    Allow,
    Always,
    Deny,
    /// A plan's はい、auto モードで進める.
    Auto,
    /// A plan's はい、編集はその都度承認する.
    Default,
    /// A plan's 送る, with what to change.
    Revise,
}

/// What became of the answer sent to a permission request (gasho-web's `useAnswer`).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Answer {
    /// Sent with the button `pressed`, as the request `request_id`, and not answered yet.
    Sending { request_id: String, pressed: Pressed },
    /// Taken, by the request `request_id`: the card sends nothing more for [`ANSWERED_FOR`].
    Sent { request_id: String },
    /// Not taken, for the reason the card says.
    Failed(SharedString),
}

/// Whether the message box holds more than can be sent: counted as its counter shows it.
pub fn over_limit(text: &str) -> bool {
    input_len(text) > MAX_INPUT
}

/// How old the plan usage gasho-hub knows may be: for the footer, and while its details are open.
const USAGE_MAX_AGE_MS: u64 = 5 * 60_000;
const USAGE_DETAILS_MAX_AGE_MS: u64 = 60_000;
/// How long a session just started may be missing from its working server's list before its page says it is not found
/// (gasho-web's `STARTING_MS`): an older gasho-daemon answers before it sends the list that has the session.
const STARTING_FOR: Duration = Duration::from_secs(30);

/// How often the footer asks for the plan usage (gasho-web's `ASK_EVERY_MS`): gasho-hub reads it anew only once it is
/// older than the footer or its details may show, and answers from what it knows till then.
const USAGE_ASK_EVERY: Duration = Duration::from_secs(60);

/// How long the skills read are not read again, as gasho-web keeps them.
const SKILLS_FRESH: Duration = Duration::from_secs(60);

enum Screen {
    /// Checking the saved token at startup.
    Connecting,
    /// The saved token could not be checked for a reason other than 401: try again, perhaps at another URL.
    Retry,
    Pair,
    Connected(Box<Live>),
}

/// What the right of the window shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    Home,
    Session {
        machine: String,
        session_id: String,
    },
    /// A worktree with no session to open.
    Worktree {
        machine: String,
        path: String,
    },
    /// A plugin's view of a worktree, under the worktree's tabs (the trial feature wasm-plugins).
    PluginTab {
        machine: String,
        path: String,
        view: PluginAt,
    },
    Devices,
    Plugins,
    /// The automations of the working servers, shown in the sidebar.
    Automations,
    #[cfg(feature = "just-chat")]
    JustChat,
    Settings,
    /// The accounts on a screen of their own, which a narrow window's drawer opens (gasho-web's `#/accounts`).
    Accounts,
    /// A page of a plugin of plugin API 2 (wasm-plugins), with the panel beside it.
    #[cfg(feature = "canary")]
    Plugin(gasho_gpui::plugin_views::PagePlace),
}

impl Route {
    fn session_key(&self) -> Option<(&str, &str)> {
        match self {
            Self::Session { machine, session_id } => Some((machine, session_id)),
            _ => None,
        }
    }
}

/// The page a route shows (gasho-web's `pageOf`): another starts at its top. The settings' category is a page of its
/// own, as gasho-web's `#/settings/<category>`.
#[derive(Debug)]
struct ShownPage {
    route: Route,
    category: Option<settings::Category>,
}

/// How the sidebar is drawn, kept while the app runs.
pub struct SidebarState {
    /// Folded to its icons.
    collapsed: bool,
    /// Its width as kept, which the window may leave too little room for ([`Self::shown_width`]).
    width: f32,
    /// Its right edge, dragged to change its width.
    edge: resize_edge::Edge,
    /// The window's width, as drawn last.
    window_width: f32,
    /// The repositories to narrow the list to are being picked.
    filter_open: bool,
    /// The item of the filter's menu the keys or the pointer highlight, among its items in the order they show.
    filter_highlight: Option<usize>,
    /// The press under way began on the filter's button: it is not one outside its menu.
    filter_pressed: bool,
    /// 「その他のツール」's dropdown is open, the item of it highlighted, and the press under way began on its button
    /// (the trial feature `sidebar-items`).
    more_open: bool,
    more_highlight: Option<usize>,
    more_pressed: bool,
    /// 「リポジトリを追加」's panel (the trial feature add-repo, Gasho Canary's).
    #[cfg(feature = "canary")]
    add_repo: sidebar::add_repo::AddRepo,
    /// The repositories picked to narrow the list to, by [`worktree::RepoChoice::key`]: it is narrowed to those of them
    /// a worktree is in ([`worktree::narrowed`]); none narrows nothing.
    repos: HashSet<String>,
    /// The worktrees are not nested under those they were started from ("worktree を入れ子にする" is off).
    unnested: bool,
    /// The window's height when last drawn, which the filter's menu fits in.
    window_height: f32,
    /// The worktrees whose nested worktrees are folded, by key.
    folded: HashSet<String>,
    /// The Reactions' stack is folded under their heading ([`config::Sidebar::reactions_folded`]).
    reactions_folded: bool,
    /// The items show as tiles with their icon alone ([`config::Sidebar::item_tiles`]), in Gasho Canary.
    item_tiles: bool,
    #[cfg(feature = "canary")]
    tiles: sidebar::tiles::Tiles,
    /// The keys of the worktrees in the order they were dragged into; empty until one is.
    order: Vec<String>,
    grouping: Grouping,
    folded_groups: BTreeMap<Grouping, Vec<String>>,
    /// What this device keeps of the plugins' lists of the sessions ([`config::Sidebar::plugin_lists`]), which Gasho Canary
    /// shows.
    plugin_lists: config::PluginLists,
    /// The categories' order dragged into, by grouping ([`config::Sidebar::group_order`]).
    group_order: BTreeMap<Grouping, Vec<String>>,
    /// The rows' order dragged into in each category, by grouping ([`config::Sidebar::row_order`]).
    row_order: BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
    /// The worktrees kept in the list once their sessions are gone, as the working servers' list lists them.
    kept: worktree::Kept,
    /// The list as it showed when the pointer came over it, or the drawer opened: it shows so meanwhile.
    held: Option<sidebar::sorting::Held>,
    /// The pointer is over the list.
    over_list: bool,
    /// The worktrees and categories dragged into another order.
    sort: sortable::Sorter<sidebar::sorting::SortList>,
    /// What the worktrees scroll in: the list, or, while the part of the sidebar that stays leaves the list less than
    /// [`sidebar::LIST_MIN`], the whole of the sidebar under its header.
    list_scroll: ScrollHandle,
    /// What brings the open worktree's row into its view.
    reveal: sidebar::Reveal,
    /// The tooltip beside a row.
    tip: sidebar::Tip,
    /// The row or heading pressed last, which Alt+↑↓ moves, until the mouse is pressed outside the list.
    focused: Option<(sidebar::sorting::SortList, String)>,
    /// Its controls, which Tab comes to.
    stops: tab_stops::Stops,
    /// The worktrees dropped under another heading, shown there until gasho-hub answers.
    placing: Vec<Placing>,
    /// Those refused of a drop that others of are still in [`Self::placing`], and how many drops there were.
    refused: Vec<Refused>,
    drops: u64,
    /// Why those dropped last under another heading could not be put there, told under the worktrees' heading until
    /// the task clears it ([`MOVE_ERROR`]) or another is dropped.
    move_error: Option<(SharedString, Task<()>)>,
    /// The window was narrower than [`sidebar::NARROW`] when last drawn: the sidebar is not beside the page then, but
    /// opened over it from the top bar.
    narrow: bool,
    /// Opened over the page while the window is narrow, as gasho-web's drawer.
    drawer: bool,
    /// The worktrees' rows selected together (pressed with Shift), by key: a menu of one of them is theirs.
    selection: HashSet<String>,
    /// The row a range of them starts from: the one opened last from the sidebar.
    range_start: Option<String>,
}

/// How long the sidebar tells why a worktree could not be put under another heading (gasho-web's `MOVE_ERROR_MS`).
const MOVE_ERROR: Duration = Duration::from_secs(10);

/// A worktree's row dropped under another heading: `worktree.place` was sent.
struct Placing {
    request_id: String,
    key: String,
    heading: Option<String>,
    /// The category it was dropped from, with its rows as they showed.
    from: String,
    before: Vec<String>,
    /// Which drop it is of, and its place among the rows of that.
    drop: (u64, usize),
}

/// A row of a drop ([`Placing`]) that could not be put under another heading, told with the others of its drop.
struct Refused {
    key: String,
    reason: String,
    drop: (u64, usize),
}

impl SidebarState {
    /// Whether a menu of its own, or the panel of a trial feature, is open.
    fn menu_open(&self) -> bool {
        self.filter_open || self.more_open || trial::sidebar_panel_open(self)
    }

    fn close_menus(&mut self) {
        self.filter_open = false;
        self.more_open = false;
        trial::close_sidebar_panel(self);
    }

    /// The sidebar as it was left, unfolded: a width out of [`sidebar::MIN_WIDTH`] and [`sidebar::MAX_WIDTH`] is
    /// brought within them.
    fn restore(kept: &config::Sidebar) -> Self {
        let width = kept.width.map_or(sidebar::WIDTH, |w| {
            f32::from(w).clamp(sidebar::MIN_WIDTH, sidebar::MAX_WIDTH)
        });
        let list_scroll = ScrollHandle::new();
        Self {
            collapsed: false,
            width,
            edge: resize_edge::Edge::default(),
            window_width: 0.,
            filter_open: false,
            filter_highlight: None,
            filter_pressed: false,
            more_open: false,
            more_highlight: None,
            more_pressed: false,
            #[cfg(feature = "canary")]
            add_repo: sidebar::add_repo::AddRepo::default(),
            repos: kept.repos.iter().cloned().collect(),
            unnested: kept.unnested,
            window_height: 0.,
            folded: kept.folded.iter().cloned().collect(),
            reactions_folded: kept.reactions_folded,
            item_tiles: kept.item_tiles,
            #[cfg(feature = "canary")]
            tiles: sidebar::tiles::Tiles::default(),
            order: kept.order.clone(),
            grouping: kept.grouping,
            folded_groups: kept.folded_groups.clone(),
            plugin_lists: kept.plugin_lists.clone(),
            group_order: kept.group_order.clone(),
            row_order: {
                let mut rows = kept.row_order.clone();
                // As a file written before `row_order` keeps the order under the headings made by hand.
                if !kept.heading_order.is_empty() {
                    rows.entry(Grouping::Manual)
                        .or_insert_with(|| kept.heading_order.clone());
                }
                rows
            },
            kept: kept.kept.clone(),
            held: None,
            over_list: false,
            sort: {
                let sort = sortable::Sorter::new(sortable::Mode::List);
                sort.scroll_in(&list_scroll);
                sort
            },
            list_scroll,
            reveal: sidebar::Reveal::default(),
            tip: sidebar::Tip::default(),
            focused: None,
            placing: Vec::new(),
            refused: Vec::new(),
            drops: 0,
            move_error: None,
            stops: tab_stops::Stops::default(),
            narrow: false,
            drawer: false,
            selection: HashSet::new(),
            range_start: None,
        }
    }

    /// Follows the window's width: widened past [`sidebar::NARROW`], the sidebar is beside the page again, and the
    /// drawer is closed.
    fn fit(&mut self, window_width: f32) {
        self.window_width = window_width;
        let was_narrow = std::mem::replace(&mut self.narrow, sidebar::is_narrow(window_width));
        if self.narrow != was_narrow {
            trial::close_sidebar_panel(self);
        }
        if !self.narrow {
            self.drawer = false;
        }
    }

    /// Its width unfolded beside the page: the one dragged to, or kept, within what the window has room for.
    fn shown_width(&self) -> f32 {
        sidebar::clamp_width(self.edge.dragged().unwrap_or(self.width), self.window_width)
    }
}

/// The step of ↑ (-1) or ↓ (1).
fn arrow_step(keystroke: &Keystroke) -> Option<isize> {
    match keystroke.key.as_str() {
        "up" => Some(-1),
        "down" => Some(1),
        _ => None,
    }
}

/// ⌘ on a Mac, Ctrl elsewhere: the keys of tab-shortcuts are taken with it (Gasho Canary's).
#[cfg(feature = "canary")]
fn secondary_modifier(m: gpui::Modifiers) -> bool {
    if APPLE { m.platform } else { m.control }
}

/// Whether the keys are a Mac's (gasho-web's `appleBrowser`).
const APPLE: bool = cfg!(target_os = "macos");

/// The key the screen's shortcuts of gasho-web's `shortcutOf` (the palette, the sidebar, the next worktree, the
/// removal) are taken with: ⌘ on a Mac (`apple`), and Ctrl too but not in a box that text is written in (`typing`),
/// where Ctrl with a letter moves the cursor; Ctrl elsewhere.
fn shortcut_modifier(m: gpui::Modifiers, apple: bool, typing: bool) -> bool {
    if apple {
        m.platform || (m.control && !typing)
    } else {
        m.control
    }
}

/// Ctrl+Alt+↑/↓ (⌘⌥ on macOS), without Shift as gasho-web's: the worktree over (-1) or under (1) the open one opens.
fn worktree_key(keystroke: &Keystroke, apple: bool, typing: bool) -> Option<isize> {
    let m = keystroke.modifiers;
    (shortcut_modifier(m, apple, typing) && m.alt && !m.shift)
        .then(|| arrow_step(keystroke))
        .flatten()
}

/// Alt+↑/↓ alone: the row or heading of the sidebar pressed last moves up (-1) or down (1), as gasho-web's.
fn sort_key(keystroke: &Keystroke) -> Option<isize> {
    let m = keystroke.modifiers;
    (m.alt && !m.control && !m.platform && !m.shift && !m.function)
        .then(|| arrow_step(keystroke))
        .flatten()
}

fn remove_session_key(keystroke: &Keystroke, apple: bool, typing: bool) -> bool {
    let m = keystroke.modifiers;
    keystroke.key == "w" && shortcut_modifier(m, apple, typing) && m.alt && m.number_of_modifiers() == 2
}

/// What a row of the command palette does.
#[derive(Debug, Clone, PartialEq)]
enum Command {
    Sidebar,
    Next,
    Previous,
    RemoveSession,
    Launch,
    Repos,
    CloneRepo,
    #[cfg(feature = "just-chat")]
    Chat,
    Go(Route),
    /// The Reactions screen, at the one opened last (gasho-web's `go({ name: "automations" })`).
    Reactions,
    Worktree(String),
    Session(String, String),
}

/// A row of the command palette.
pub struct PaletteEntry {
    item: PaletteItem,
    command: Command,
    icon: &'static str,
    /// In place of the icon: the dot of the worktree or the session it opens, and what names the dot among the rows'.
    /// gasho-web keys a row by what it opens, which keeps a bell from shaking again as a search finds other rows.
    dot: Option<(SharedString, StatusDot)>,
    /// The keys of its shortcut, each a chip.
    keys: Vec<&'static str>,
    unavailable: Option<String>,
}

/// A session the tabs' "+" starts, with the page it was begun on (gasho-web's `WorktreeLaunch`): what it starts opens
/// only while that page shows. Once another page opens, it is dropped: the "+" no longer spins, and the session it
/// starts does not open. The page shown in place of the session removed takes it over ([`Live::hand_tab_launch`]).
struct TabLaunch {
    request_id: String,
    /// What it starts: sent again with `trust` from the launcher, should Claude Code ask whether to trust the folder.
    launch: Launch,
    page: Route,
    /// What the worktree shows as ([`worktree::WorktreeEntry::title`]), for why it could not start.
    title: String,
    /// Taken over by the page shown in place of the session removed, whose tabs were not those it was begun in: why it
    /// could not start is told at the top of the screen.
    handed: bool,
}

/// The connected screen: the machines `/ws/client` tells of, while it is open.
struct Live {
    connected: Connected,
    link: Link,
    machines: Machines,
    /// The runs of the Reactions, by working server: their posts and the records (4rtofl/Gasho.Epic#823).
    reaction_records: reactions::Records,
    /// What was sent of the Senjus and is not answered yet (the trial feature senju).
    senju: screens::SenjuOps,
    route: Route,
    #[cfg(feature = "just-chat")]
    chat: just_chat::ChatPage,
    /// The connection and the task that takes its events to the screen. Dropping them stops both, and no event of the
    /// connection reaches the screen after.
    ws: Option<(ws::Client, Task<()>)>,
    /// The session open on the right; none, and the right asks to pick one.
    detail: Option<Detail>,
    worktree_history: History,
    /// The places back and forward go to.
    trail: trail::Trail,
    /// The launch form open, on the home or as a dialog.
    launcher: Option<Launcher>,
    /// The home's form, put away while a dialog is open over it ([`Root::keep_home_launcher`]).
    home_kept: Option<Launcher>,
    /// The launch forms left while they waited for an answer, which is told all the same ([`unanswered`]).
    launch_left: Vec<Launcher>,
    /// So are the cards of who goes on for an orchestrator, of the sessions left while they waited.
    #[cfg(feature = "canary")]
    handoffs_left: Vec<composer::handoff::Left>,
    /// The `session.remove`s not answered yet, kept after their sessions are closed, for a failure that comes after
    /// the list no longer has the session (and to drop its draft on success).
    removing: Vec<dialogs::Removal>,
    /// The worktrees removed in the background (the trial feature worktree-remove-background), until they are over.
    remove_in_turn: dialogs::RemoveInTurn,
    /// The `session.launch` the tabs' "+" sent, until its answer comes or another page opens.
    tab_launch: Option<TabLaunch>,
    /// The sessions a start from here answered with (`session.launch`, `session.fork`, `session.resume`) that their
    /// working server has not listed yet, and when they were answered (gasho-web's `rememberStarting`).
    starting: HashMap<(String, String), Instant>,
    /// The session a category's 「＋」 started, until its answer comes.
    heading_launch: Option<sidebar::Launching>,
    /// Why the tabs' "+" could not start a session: told among the tabs until it is pressed again, or another session
    /// or page opens (gasho-web's `useWorktreeLaunch`).
    tab_launch_error: Option<SharedString>,
    /// gasho-hub's protocol, when this app cannot use it: told above the screen, which is used all the same.
    protocol: Option<ProtocolMismatch>,
    /// The list of the connection open now could not be read: told above the screen, over the list before, if any.
    list_unread: bool,
    /// A newer version of this app is out ([`app_update`]), as of when the screen was last drawn.
    app_update: bool,
    /// What the log was told could not be read on the connection open now, each once: a message that comes over and over
    /// (a terminal's output) would fill it.
    unreadable: HashSet<ws::Unreadable>,
    /// A dialog open over the screen besides the launcher's.
    dialog: Option<dialogs::Dialog>,
    /// The GitHub repositories the working servers can clone, read for the clone palette and kept a minute.
    cloneable: Cloneable,
    /// The transcripts of the sessions no longer open, kept for a minute in case one opens again.
    hidden: HiddenTranscripts,
    /// Which conversations gasho-hub was told are shown: the open one, and those of the posts at work.
    watching: Watching,
    /// The conversations of the sessions the posts of the Reaction's conversation open are at work in.
    at_work: reactions::AtWork,
    /// Which sessions owe the bubble 「✋質問」 under their tabs (the trial feature tab-question-bubble, Gasho Canary's).
    #[cfg(feature = "canary")]
    question_bubbles: QuestionBubbles,
    /// The plugins' views (plugin API 2) and the app parts that draw them (the trial feature wasm-plugins).
    plugin_views: trial::PluginViews,
    /// The sessions the open one handed work to (the trial feature orchestration).
    subtasks: trial::Subtasks,
}

/// What the launcher makes in the folder picked before starting there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    /// A new folder inside it (`folder.create`).
    Folder,
    /// A GitHub repository cloned into it (`repo.clone`).
    Clone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LaunchPlacement {
    Home,
    Modal,
}

/// The form that starts a session on a working server.
struct Launcher {
    placement: LaunchPlacement,
    /// The working server picked: the form shows the first that can start a session while this one cannot.
    machine: String,
    agent: Option<&'static str>,
    /// The account picked for the agent; its default until one is.
    account: Option<String>,
    /// Whether it starts as an orchestrator, and the model picked for it (the trial feature orchestration, Gasho
    /// Canary's).
    #[cfg(feature = "canary")]
    orchestration: gasho_gpui::trial::orchestration::Picks,
    /// The folder picked from the list on the working server it was picked on; `None` for one typed in (gasho-web's
    /// `picked`).
    folder: (String, Option<String>),
    flow: LaunchFlow,
    /// A session that started with something to tell, shown before it opens: its working server, its id, and what it
    /// tells (gasho-web's `started`).
    started: Option<(String, String, SharedString)>,
    notice: Option<SharedString>,
    error: Option<SharedString>,
    /// The tool open under the folder.
    tool: Option<Tool>,
    /// The tool that waits for its answer, with its `requestId`.
    working: Option<(Tool, String)>,
    tool_error: Option<SharedString>,
    /// Folders made here, by working server, offered until the working server lists them itself.
    made: Vec<(String, String)>,
    /// What the last tool made: what to say, the folder, and whether to offer picking it (a clone).
    made_notice: Option<(SharedString, String, bool)>,
}

impl Launcher {
    fn new(machine: &str, placement: LaunchPlacement) -> Self {
        Self {
            placement,
            machine: machine.into(),
            agent: None,
            account: None,
            #[cfg(feature = "canary")]
            orchestration: Default::default(),
            folder: (machine.into(), None),
            flow: LaunchFlow::Idle,
            started: None,
            notice: None,
            error: None,
            tool: None,
            working: None,
            tool_error: None,
            made: vec![],
            made_notice: None,
        }
    }

    /// The folders made here on `machine`.
    fn made_on(&self, machine: &str) -> Vec<String> {
        self.made
            .iter()
            .filter(|(on, _)| on == machine)
            .map(|(_, path)| path.clone())
            .collect()
    }

    fn effective_agent<'a>(&self, machine: &MachineInfo, live: &'a Live) -> &'a str {
        launch_agent(
            machine,
            self.agent,
            live.machines
                .server
                .as_ref()
                .and_then(|server| server.default_agent.as_deref()),
        )
    }

    /// Whether a launch, a resume or a tool waits for its answer: the form stays open to show it.
    fn busy(&self) -> bool {
        self.flow.is_sending() || self.working.is_some()
    }

    /// The `requestId` of what waits for its answer.
    fn waiting(&self) -> Option<&str> {
        match (&self.flow, &self.working) {
            (LaunchFlow::Sending { request_id, .. }, _) | (_, Some((_, request_id))) => Some(request_id),
            _ => None,
        }
    }

    fn connection_lost(&mut self) {
        let waited = self.flow.connection_lost() | self.working.take().is_some();
        if waited {
            self.notice = None;
            self.error = Some(result_lost().into());
        }
    }

    /// What a `command.result` changes here: the session to open once one was started. One that started with something
    /// to tell stays in the form, which tells it, until 「セッションを開く」 is pressed (gasho-web's `started`).
    fn result(&mut self, request_id: &str, result: &CommandResult) -> Option<(String, String)> {
        let outcome = self.flow.result(request_id, result)?;
        self.notice = None;
        self.error = None;
        match outcome {
            LaunchOutcome::Started {
                machine,
                session_id: Some(session_id),
            } => match result.warning.clone() {
                Some(warning) => self.started = Some((machine, session_id, warning.into())),
                None => return Some((machine, session_id)),
            },
            LaunchOutcome::Started { session_id: None, .. } => {
                self.notice = Some(match &result.warning {
                    Some(warning) => {
                        i18n::text_with("app-launched-warning", [("warning", warning.as_str().into())]).into()
                    }
                    None => i18n::text("app-launched").into(),
                })
            }
            LaunchOutcome::NeedsTrust => {}
            LaunchOutcome::Failed(error) => self.error = Some(error.into()),
        }
        None
    }
}

/// The answers being written to a permission request that asks questions or a plan: one field per question, or the
/// feedback to send a plan back with.
struct PermissionForm {
    permission_id: String,
    draft: QuestionDraft,
    fields: Vec<Entity<TextInput>>,
    question: Option<QuestionControls>,
    /// A plan's 直してほしいところを伝える, which has the focus back from the field it opens (gasho-web's `reviseButton`).
    revise: Option<FocusHandle>,
}

impl PermissionForm {
    fn question_ready(&self, detail: &Detail, cx: &App) -> bool {
        self.draft.is_complete()
            && !detail.answer_held(&self.permission_id)
            && !self.fields.iter().any(|field| field.read(cx).is_composing())
    }
}

struct QuestionControls {
    options: Vec<Vec<ScrollFocus>>,
    /// Each question's tile of the answer written (gasho-web's radio button or checkbox of その他).
    others: Vec<ScrollFocus>,
    text: Vec<ScrollFocus>,
    /// 答えずに止める.
    stop: ScrollFocus,
    answer: ScrollFocus,
    scroll: ScrollHandle,
}

impl QuestionControls {
    /// The control of a question's choice `at`: its option, or past them the tile of the answer written.
    fn choice(&self, question: usize, at: usize) -> &ScrollFocus {
        self.options[question].get(at).unwrap_or(&self.others[question])
    }
}

type QuestionFocus<'a> = (&'a ScrollFocus, Option<&'a ScrollHandle>);

#[derive(Clone)]
struct ScrollFocus {
    handle: FocusHandle,
    layout: ScrollHandle,
}

impl ScrollFocus {
    fn new(handle: FocusHandle) -> Self {
        Self {
            handle,
            layout: ScrollHandle::new(),
        }
    }

    /// A control Tab comes to (a choice, or a button of the card), as a browser's.
    fn stop(cx: &App) -> Self {
        Self::new(cx.focus_handle().tab_stop(true))
    }

    fn focus(&self, inner: Option<&ScrollHandle>, outer: &ScrollHandle, window: &mut Window, cx: &mut App) {
        // Reveal the control in the question list first, then in the list of cards.
        tab_stops::reveal(self.layout.bounds(), inner.into_iter().chain([outer]));
        window.focus(&self.handle, cx);
    }
}

/// The paths of the images a SendUserFile call sent to be shown, not offered as files.
fn shown_images(block: &TranscriptBlock) -> impl Iterator<Item = &str> {
    let files = match block {
        TranscriptBlock::ToolUse { sent: Some(sent), .. } if !sent.attach => sent.files.as_slice(),
        _ => &[],
    };
    files
        .iter()
        .filter(|f| f.kind == SentFileKind::Image)
        .map(|f| f.path.as_str())
}

/// The images the user sent from Gasho with a message, by their path on the working server: the files of its text
/// [`detail::user_text`] shows that are images.
fn attached_images(entry: &TranscriptEntry) -> impl Iterator<Item = &str> {
    let texts = match entry.role {
        TranscriptRole::Assistant => &[][..],
        _ => &entry.blocks[..],
    };
    texts
        .iter()
        .filter_map(|block| match block {
            TranscriptBlock::Text { text, .. } => Some(text.lines()),
            _ => None,
        })
        .flatten()
        .filter_map(attachment::sent_attachment)
        .filter(|file| is_attached_image(file.name))
        .map(|file| file.path)
}

/// gasho-hub's headings of the worktrees grouped by hand; `None` from an older one, which keeps none.
fn headings(live: &Live) -> Option<&[gasho_gpui::state::WorktreeHeading]> {
    live.machines.server.as_ref()?.headings.as_deref()
}

fn failed(what: &str, result: &CommandResult) -> SharedString {
    format!("{what}: {}", why_failed(result)).into()
}

/// Why what `result` answers failed, as gasho-hub said it.
fn why_failed(result: &CommandResult) -> Cow<'_, str> {
    (result.error.as_deref()).map_or_else(|| i18n::text("app-unknown-reason"), Cow::Borrowed)
}

/// What is open over the session screen, one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Popover {
    /// The worktree's past conversations, from the tabs.
    History,
    Model,
    Effort,
    /// The tools right of the effort level, in the session screen's message box.
    Tools,
    /// The effort level on a slider, in a chat's message box.
    EffortSlider,
    SentPrompts,
    /// The usage details, over the footer.
    Usage,
    /// The repositories in the session's folder, from the header's "複数のリポジトリ…".
    Repos,
    /// The "＋" menu at the left of the message box's toolbar (4rtofl/Gasho.Epic#849).
    Plus,
}

/// Whether the session screen shows its full header, as gasho-web's `lib/session-header` keeps it: in a roomy window
/// ([`Root::roomy`]) as last chosen there, kept in `gpui.json`; elsewhere as chosen since the session opened, closed at
/// first, so that the conversation has the room.
#[derive(Debug, Clone, Copy)]
struct SessionHeader {
    roomy: bool,
    small: bool,
}

/// How high a roomy window is at least (gasho-web's `ROOMY`): lower, the header and the message box left the
/// conversation about 30px.
const ROOMY_HEIGHT: f32 = 500.;

/// The model and effort picked for the next input, sent with it when they differ from the session's.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picks {
    /// An id of the machine's `models`.
    model: Option<String>,
    effort: Option<String>,
    ultracode: Option<bool>,
    /// Claude Code's Fast.
    fast: Option<bool>,
    /// For a session of an agent that lists its own models: one of them, and one of its effort levels.
    agent_model: Option<String>,
    agent_effort: Option<String>,
}

impl Picks {
    /// What the session now runs with is no longer picked: the buttons follow the session again (gasho-web's effects
    /// in `Composer`, `views/session.tsx`).
    /// The session's model is told by the names of Claude Code's `catalog` where there is one.
    fn settle(&mut self, machine: &MachineInfo, session: &SessionInfo, catalog: Option<&[CatalogModel]>) {
        let names = catalog.map_or_else(|| machine.models.clone(), model::catalog_options);
        let switches = |m: &String| model::switches(&names, session.model.as_deref(), m);
        if self.model.as_ref().is_some_and(|m| !switches(m)) {
            self.model = None;
        }
        if self.effort.is_some() && self.effort == session.effort {
            self.effort = None;
        }
        if self.ultracode == Some(session.ultracode) {
            self.ultracode = None;
        }
        if self.fast == Some(session.fast) {
            self.fast = None;
        }
        if self.agent_model.is_some() && self.agent_model == session.model {
            self.agent_model = None;
        }
        if self.agent_effort.is_some() && self.agent_effort == session.agent_effort {
            self.agent_effort = None;
        }
    }

    /// What `sent` asked to switch and the working server could not (`unapplied`) stays as the session has it: the
    /// pick is dropped, unless another was picked since, for the next message.
    fn unapplied(&mut self, sent: &Picks, fields: &[String]) {
        for field in fields {
            match field.as_str() {
                "model" if self.model == sent.model => self.model = None,
                "effort" if self.effort == sent.effort => self.effort = None,
                "ultracode" if self.ultracode == sent.ultracode => self.ultracode = None,
                "fast" if self.fast == sent.fast => self.fast = None,
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod picks_tests {
    use super::*;

    // gasho-web's `Composer`: `unapplied`'s "fast" drops only the Fast picked, and what the session runs with is no
    // longer picked.
    #[test]
    fn fast_that_was_not_switched_or_that_the_session_uses_is_no_longer_picked() {
        let sent = Picks {
            ultracode: Some(true),
            fast: Some(true),
            ..Picks::default()
        };
        let mut picks = sent.clone();
        picks.unapplied(&sent, &["fast".into()]);
        assert_eq!((picks.ultracode, picks.fast), (Some(true), None));
        let mut picks = sent.clone();
        picks.unapplied(&sent, &["ultracode".into()]);
        assert_eq!((picks.ultracode, picks.fast), (None, Some(true)));
        // Picked again since: it stays.
        let mut picks = Picks {
            fast: Some(false),
            ..sent.clone()
        };
        picks.unapplied(&sent, &["fast".into()]);
        assert_eq!(picks.fast, Some(false));

        let machine = MachineInfo::default();
        let session = SessionInfo {
            fast: true,
            ..SessionInfo::default()
        };
        let mut picks = sent.clone();
        picks.settle(&machine, &session, None);
        assert_eq!((picks.ultracode, picks.fast), (Some(true), None));
    }

    // 4rtofl/Gasho.GPUI#769's 2: the model picked is no longer picked once the session runs on its default, which
    // stands for that model.
    #[test]
    fn the_model_the_default_stands_for_is_no_longer_picked_once_the_session_runs_on_its_default() {
        let machine: MachineInfo = serde_json::from_value(serde_json::json!({
            "id": "m1", "name": "box", "connected": true,
            "models": [{"id": "default", "name": "Opus 5.5"}, {"id": "opus", "name": "Opus 5.5"},
                       {"id": "sonnet", "name": "Sonnet 5.5"}]
        }))
        .expect("a machine");
        let session = SessionInfo {
            model: Some("Opus 5.5 (default)".into()),
            ..SessionInfo::default()
        };
        for (picked, stays) in [("opus", false), ("default", false), ("sonnet", true)] {
            let mut picks = Picks {
                model: Some(picked.into()),
                ..Picks::default()
            };
            picks.settle(&machine, &session, None);
            assert_eq!(picks.model.is_some(), stays, "{picked}");
        }
    }
}

/// The past conversations of the open session's worktree, read for the tabs' history.
#[derive(Default)]
struct History {
    /// The `requestId` of the `session.history` not answered yet.
    reading: Option<String>,
    list: Option<Vec<PastConversation>>,
    /// The `requestId` of the `session.resume` not answered yet, and the conversation it resumes.
    resuming: Option<(String, String)>,
    error: Option<SharedString>,
    /// The account picked above the list for each agent's conversations; none: the one it ran with (gasho-web's
    /// `accounts` of `SessionHistory`).
    accounts: HashMap<String, String>,
    /// Resumed with something to tell before going to it: the session, and what it tells (gasho-web's `notice`).
    notice: Option<(String, SharedString)>,
    /// The focus of the fields of the accounts, of the conversations and of the list around them ([`History::LIST`]).
    stops: tab_stops::Stops,
    /// What the conversations scroll in.
    scroll: ScrollHandle,
}

impl History {
    /// The id of the stop around the list, which has the focus while no control in it does.
    const LIST: &str = "history-popover";

    /// Whether a control of the list has the focus, not the list itself.
    fn control_focused(&self, window: &Window, cx: &App) -> bool {
        (self.stops.focused_stop(window)).is_some_and(|stop| stop.focus != self.stops.get(Self::LIST, cx))
    }

    fn connection_lost(&mut self) {
        let reading = self.reading.take().is_some();
        if self.resuming.take().is_some() || reading {
            self.error = Some(result_lost().into());
        }
    }

    /// Takes the answer to `id`: the list read, or the session resumed to go to. What failed says why as the server
    /// says it, else as gasho-web's `SessionHistory` does.
    fn result(&mut self, id: &str, result: &CommandResult) -> Option<String> {
        let said = |otherwise: &str| -> SharedString { result.error.as_deref().unwrap_or(otherwise).to_owned().into() };
        if self.reading.take_if(|r| r == id).is_some() {
            if result.ok {
                self.list = Some(result.history.clone().unwrap_or_default());
            } else {
                self.error = Some(said(&i18n::text("app-history-not-loaded")));
            }
        } else if self.resuming.take_if(|(r, _)| r == id).is_some() {
            match (result.ok, &result.session_id) {
                // What the answer warns of is told in the list, with 「開く」 to go to the session.
                (true, Some(session_id)) => match &result.warning {
                    Some(warning) => self.notice = Some((session_id.clone(), warning.clone().into())),
                    None => return Some(session_id.clone()),
                },
                _ => self.error = Some(said(&i18n::text("app-history-not-reopened"))),
            }
        }
        None
    }
}

/// An input sent and not in the transcript yet, shown at its end until it is.
pub struct Pending {
    text: String,
    files: Vec<String>,
    state: PendingState,
    request_id: String,
    /// How many entries the conversation had when it was sent: it is recorded after them.
    after: u64,
    /// Typed into the session while it worked: stays shown until the session stops working or records it.
    while_working: bool,
    /// When it was typed into the session: a text Claude Code records otherwise (a slash command that only changes the
    /// session) goes after a while, as on gasho-web.
    sent_at: Option<Instant>,
    /// Sent from the pages while the session was stopped: it begins a turn, and the pages show it as the newest page
    /// until that turn comes ([`session_pages`]'s sent page).
    page: bool,
    /// When its state last changed, in ms since the epoch: the time its page shows.
    at: f64,
}

/// How long a message typed into the session stays shown from here, should the conversation not show it by then.
const SENT_GRACE: Duration = Duration::from_secs(20);

/// Drops the messages the conversation now shows (matched one-to-one in send order), and those past [`SENT_GRACE`].
/// Tells the requests of those the conversation shows.
fn settle_pending_list(pending: &mut Vec<Pending>, transcript: &Transcript) -> Vec<String> {
    let refs: Vec<pending::PendingRef<'_>> = pending
        .iter()
        .map(|p| pending::PendingRef {
            text: &p.text,
            files: &p.files,
            after: p.after,
        })
        .collect();
    let matched = pending::match_recorded(&refs, &transcript.entries, transcript.start);
    let shown = pending.iter().zip(&matched).filter(|(_, shown)| **shown);
    let delivered = shown.map(|(p, _)| p.request_id.clone()).collect();
    let mut idx = 0;
    pending.retain(|p| {
        let is_recorded = matched.get(idx).copied().unwrap_or(false);
        idx += 1;
        !is_recorded && p.sent_at.is_none_or(|at| at.elapsed() < SENT_GRACE)
    });
    delivered
}

/// Drops the inputs that may not have been sent once the conversation shows them (gasho-web's `notRecordedYet`).
/// Tells their requests.
fn settle_unsent_list(unsent: &mut Vec<Unsent>, transcript: &Transcript) -> Vec<String> {
    let names: Vec<Vec<String>> = unsent.iter().map(|u| u.attachments.names()).collect();
    let sent: Vec<pending::SentAs<'_>> = unsent
        .iter()
        .zip(&names)
        .map(|(u, files)| pending::SentAs {
            text: &u.text,
            files,
            after: u.after,
            at: u.at,
        })
        .collect();
    let mut left = pending::not_recorded_yet(&sent, &transcript.entries, transcript.start).into_iter();
    let mut recorded = Vec::new();
    unsent.retain_mut(|u| match left.next().flatten() {
        Some(after) => {
            u.after = after;
            true
        }
        None => {
            recorded.push(std::mem::take(&mut u.request_id));
            false
        }
    });
    recorded
}

/// An input currently waiting for its `command.result` from gasho-hub. The box was emptied as it was sent (gasho-web's
/// `PromptInput`): what it held is kept here, to be put back should it not be taken.
struct Sending {
    /// `(machine, session_id)`.
    key: (String, String),
    request_id: String,
    /// What is sent: trimmed.
    text: String,
    /// What the box held, as it was typed.
    typed: String,
    attachments: AttachmentQueue,
    thumbs: HashMap<u64, Arc<gpui::RenderImage>>,
    picks: Picks,
    /// How many entries the conversation had when it was sent.
    after: u64,
    /// When it was sent (ms).
    at: f64,
}

#[cfg(all(test, target_os = "linux"))]
impl Sending {
    /// An input of `text` with no files, sent to the session `(machine, session_id)` as `request_id`.
    fn for_test(key: (&str, &str), request_id: &str, text: &str) -> Self {
        Self {
            key: (key.0.to_owned(), key.1.to_owned()),
            request_id: request_id.to_owned(),
            text: text.to_owned(),
            typed: text.to_owned(),
            attachments: AttachmentQueue::default(),
            thumbs: HashMap::new(),
            picks: Picks::default(),
            after: 0,
            at: now_ms(),
        }
    }
}

/// Why a message cannot be sent now ([`Root::sendable`]).
enum NotSent {
    /// There is nothing to send, or no session that takes it: nothing is said.
    Nothing,
    /// Of its files: said for a while, as of files not attached.
    Files(SharedString),
    Said(SharedString),
}

/// An input sent when the connection closed before its result came: it may have been typed into the session, so it is
/// not put back in the box until asked (gasho-web's `unsent`, `views/session.tsx`), and goes once the conversation
/// shows it.
struct Unsent {
    request_id: String,
    text: String,
    attachments: AttachmentQueue,
    thumbs: HashMap<u64, Arc<gpui::RenderImage>>,
    after: u64,
    /// When it was sent (ms).
    at: f64,
    /// The requests of the inputs that waited to be delivered as the connection was lost: one delivered that is none of
    /// them was sent after it.
    waited: Vec<String>,
}

/// Unsent composer text and attachments preserved while switching away from a session.
struct Draft {
    text: String,
    attachments: AttachmentQueue,
    thumbs: HashMap<u64, Arc<gpui::RenderImage>>,
}

/// Data rendered in the banner above session/worktree tabs for outside-started sessions.
#[derive(Clone)]
pub struct OutsideBanner {
    pub machine_id: String,
    pub worktree_path: String,
    pub worktree_key: String,
    pub outside_ids: Vec<String>,
    pub usable: bool,
    pub notice: Option<SharedString>,
}

impl Pending {
    /// Typed into the session, or kept by gasho-hub until the session is idle (`queued`) (`settlePending`). A shell
    /// command, and any other message typed while the session works, stays shown while it works.
    fn settle(&mut self, queued: bool, shell: bool, session_busy: bool, now: Instant) {
        if queued {
            self.state = PendingState::Queued;
            self.while_working = false;
            self.sent_at = None;
        } else {
            self.state = PendingState::Sent;
            // One sent while the session was stopped is what it works on, should it work already.
            self.while_working = !shell && !self.page && session_busy;
            self.sent_at = (!(shell || self.while_working) || !session_busy).then_some(now);
        }
        self.at = now_ms();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingState {
    Sending,
    /// gasho-hub took it, to send once the session is idle.
    Queued,
    Sent,
}

/// The images of a SendUserFile call shown over the whole window.
pub struct Viewer {
    paths: Vec<String>,
    index: usize,
    /// The image is shown at its own size, to scroll around in, rather than fit to the window.
    actual: bool,
    /// Where the image is shown, as last laid out: what it fits in.
    stage: Option<Bounds<Pixels>>,
}

/// The screen of one session: its transcript, its permission requests, and the input to send it.
struct Detail {
    /// Tells this session's screen from those opened before it, for [`parts::Parts`] to tell when another is drawn.
    id: u64,
    transcript: Transcript,
    /// The `transcript.get` not answered yet.
    loading: Option<Loading>,
    older_error: Option<SharedString>,
    /// Why the latest page could not be read, said in the conversation (gasho-web's `TranscriptState.error`).
    transcript_error: Option<SharedString>,
    prepend_anchor: Cell<Option<(usize, Pixels)>>,
    /// Files attached in the composer, waiting to be sent with the next input.
    attachments: AttachmentQueue,
    /// Decoded thumbnails for attached image files, keyed by [`gasho_gpui::attachment::QueuedFile::id`].
    attachment_thumbs: HashMap<u64, Arc<gpui::RenderImage>>,
    /// Active save operation `(op_id, remote_path)` for a `SendUserFile` file.
    saving_file: Option<(u64, String)>,
    /// What became of the answers sent to the session's permission requests, by `permissionId`.
    answers: HashMap<String, Answer>,
    /// The forms of the permission requests that ask questions or a plan, kept in step with the session's.
    forms: Vec<PermissionForm>,
    permission_scroll: ScrollHandle,
    /// The list of the work in the background, over the message box.
    background_scroll: ScrollHandle,
    /// The controls of the conversation the keys come to, by their id (gasho-web's buttons and links in it).
    stops: tab_stops::Stops,
    /// Those around the conversation: over the message box, its pages' and the cards of what is asked.
    over: tab_stops::Stops,
    /// Those of the image or the file open over the whole window.
    viewer_stops: tab_stops::Stops,
    /// What had the focus as that opened, to give it back to as it closes.
    viewer_opener: Option<FocusHandle>,
    /// Tells the image or the file open over the whole window from one opened since: another once it closes.
    #[cfg(feature = "canary")]
    viewing_now: Rc<()>,
    /// The marks of the controls of egpui's in the conversation, which have a focus of their own: the steps of its
    /// activities.
    marks: tab_stops::Stops,
    /// The figures of the replies drawn by egpui, around its controls that have a focus of their own.
    figures: tab_stops::Stops,
    /// The `requestId` of the `session.interrupt` not answered yet.
    interrupting: Option<String>,
    /// Opened as soon as it was started, before gasho-hub lists it: its transcript is asked for once it is listed.
    awaiting: bool,
    /// What became of the last input or answer.
    notice: Option<SharedString>,
    error: Option<SharedString>,
    /// The connection was lost before the result of a chat's input came.
    sent_unknown: bool,
    /// The session's state whose bubble was closed, while it is so ([`composer::bubble::State`]).
    closed_state: Option<composer::bubble::State>,
    /// What the bubble over the message box said last: it says it still as it goes.
    last_said: RefCell<Option<composer::bubble::Said>>,
    /// Whether the working server was connected and what the session did as they were last told: a notice goes as
    /// either changes.
    seen_state: Option<(bool, SessionStatus)>,
    scroll: ScrollHandle,
    /// How many times the transcript was scrolled to its end from here ([`Self::scroll_to_bottom`],
    /// [`Self::glide_to_end`]).
    scrolled: u64,
    /// The transcript scrolling smoothly to its end, while it does.
    glide: Rc<Cell<Option<detail::Glide>>>,
    working_rows: u8,
    /// Whether the working server was connected as `working_rows` was last told.
    working_online: bool,
    sent_prompts_scroll: ScrollHandle,
    /// The item of the open list of the messages sent that the keys or the pointer highlight, from its top.
    sent_highlight: Option<usize>,
    /// The list of the messages sent was just opened: it scrolls to the one being read once its items are laid out.
    sent_center: Rc<Cell<bool>>,
    /// The transcript glides to a message picked from the list of those sent.
    jumping: bool,
    /// How tall the message box over the end of the conversation is, without what says that the working server is offline
    /// (`offline_room`): the conversation makes room for it under its end.
    composer_height: Pixels,
    /// Whether the working server was connected as `composer_height` was last told.
    composer_online: bool,
    /// How much room what says that the working server is offline takes over the message box, as it was last laid out: 0
    /// while it is connected ([`detail::offline_over_box`]).
    offline_room: Rc<Cell<Pixels>>,
    /// The tool calls and results opened or closed by a click, by [`detail::fold_key`]: the others stay as they are
    /// first drawn (an error open, the rest closed).
    toggled: Versioned<HashSet<String>>,
    /// The images Claude sent in this session, by their path on the working server, and those of its replies drawn as
    /// pictures, by that path or their address on the web.
    media: Versioned<HashMap<String, MediaEntry>>,
    /// The images of Claude's replies asked for with `file.get`, by their path from the session's folder: where they are
    /// kept in `media`, and the generation they were asked with.
    asked_files: HashMap<String, (String, u64)>,
    /// The session's folder, as the list of sessions says, from which the images of Claude's replies are found.
    cwd: Option<String>,
    /// The GitHub repositories the numbers in its replies are of, as the list of sessions says: the session's, which
    /// `#123` is of, and those named before one.
    reading: Reading,
    /// What was read of the numbers of issues and pull requests in its replies, for their cards (`github.refs`).
    github_refs: Rc<gasho_gpui::github_refs::RefCache>,
    /// The GitHub icons of those who opened them, by their address, once read.
    ref_avatars: Rc<HashMap<String, Arc<gpui::RenderImage>>>,
    /// The icons asked for, read or not.
    asked_avatars: HashSet<String>,
    picks: Picks,
    /// The model list shows 「その他のモデル」 in its place: set as its last row is picked, cleared as it opens.
    models_more: bool,
    history: History,
    /// What its Claude Code takes after "/", once read.
    skills: Option<Vec<SkillInfo>>,
    /// When `skills` were read; none while they are not, or the last read failed.
    skills_at: Option<Instant>,
    /// The `requestId` of the `session.skills` not answered yet.
    skills_request: Option<String>,
    /// Why the last read of `skills` failed; none once one did not.
    skills_error: Option<String>,
    /// Why files were not attached, said in the bubble over the box before [`Detail::error`].
    attach_error: Option<SharedString>,
    /// The conversation was clicked since the message box was: the box is left as gasho-web's is as its focus goes
    /// (the "/" and ":" lists put away, its border at rest), though the keys still go to it.
    left_box: bool,
    /// The row of the "/" list Enter picks.
    /// The "/" list's row chosen by ↑↓ or the pointer: none until then.
    slash_active: Option<usize>,
    slash_scroll: ScrollHandle,
    /// The text the "/" list was closed at with Esc: it stays closed until the text changes.
    slash_closed: Option<String>,
    /// The row of the ":" list Enter picks.
    emoji_active: usize,
    emoji_scroll: ScrollHandle,
    /// The ":" and name the ":" list was closed at with Esc: it stays closed until another one is typed.
    emoji_closed: Option<emoji::Query>,
    viewer: Option<Viewer>,
    /// An image the user sent, open over the whole window.
    attached: Option<attached_image::AttachedViewer>,
    /// The `requestId` of the `session.stopTask` not answered yet, with the task (none: all of them).
    stopping: Option<(String, Option<String>)>,
    /// What the last `session.stopTask` said, and whether it failed (`useStopTasks`' `message`): under the list of the
    /// work in the background, until a stop starts again or nothing runs.
    stop_said: Option<(SharedString, bool)>,
    /// Whether the background tasks are listed over the message box.
    background_open: bool,
    /// The pointer is over the send button (framer-motion's `whileHover`): the ring that turns round it grows with it.
    send_hovered: bool,
    /// The `requestId` of the `session.wake` not answered yet.
    waking: Option<String>,
    /// Why the last `session.wake` failed, said in the note of the hibernated session.
    wake_error: Option<composer::WakeError>,
    /// The code block copied last, by its key, while its button says so.
    copied: Option<String>,
    /// Ends what [`Detail::copied`] says, once its time is up.
    copied_until: Option<gpui::Task<()>>,
    /// A session to open once this message is taken (a fork, a resumed conversation).
    open_next: Option<(String, String)>,
    /// The page shown, while the conversation shows a turn at a time.
    paging: session_pages::Paging,
    /// The `requestId` of the `session.cancelInput` not answered yet, with the input it takes back.
    cancelling: Option<(String, String)>,
    /// When the message being written is sent, picked from ＋'s 「メッセージを予約」 (ms since the epoch): it is then
    /// kept by gasho-daemon (`schedule.create`) instead of sent at once (4rtofl/Gasho.Epic#849).
    #[cfg(feature = "canary")]
    send_at: Option<i64>,
    /// The cards of the HTML in the replies ([`reply_html`]).
    #[cfg(feature = "canary")]
    html: reply_html::Shared,
    /// The `schedule.create` and `schedule.cancel` not answered yet.
    #[cfg(feature = "canary")]
    scheduling: Vec<scheduled::Waiting>,
    /// The file open in the Viewer, and the file panel's that it opens (file-viewer).
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    file_viewing: file_viewer::FileViewing,
    /// Waits for the next minute, while the screen says how long until a message goes.
    #[cfg(feature = "canary")]
    send_tick: Option<Task<()>>,
    /// What is picked and sent of who goes on for an orchestrator near its usage limit.
    #[cfg(feature = "canary")]
    handoff: composer::handoff::Card,
    transcript_cache: detail::TranscriptCache,
    /// What the reply cards of the conversation keep of their own.
    reply_cards: reply_card::Cards,
    /// What is picked of the conversation's text, to be copied.
    text_picks: conversation_pick::TextPicks,
    /// What is picked of the text of the cards over the message box, which does not go on into the conversation.
    card_picks: conversation_pick::TextPicks,
}

/// An image Claude sent, read through gasho-hub's `/media/` once it is shown.
enum MediaEntry {
    /// Asked for, by the ask of this generation: an answer of another is dropped.
    Loading(u64),
    Loaded(Arc<gpui::RenderImage>),
    /// Read, in a type GPUI does not draw.
    Unsupported(String),
    /// Not read, or not decoded. Why is written to the standard error, as a browser writes it to its console: the
    /// screen says only that it cannot be shown (gasho-web's `Unavailable`).
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Loading {
    Last,
    Older,
}

impl Detail {
    /// The control of a card of questions that has the focus, and the list of its questions when it is in it.
    fn focused_question(&self, window: &Window) -> Option<QuestionFocus<'_>> {
        self.forms
            .iter()
            .filter_map(|form| form.question.as_ref())
            .find_map(|controls| {
                let in_list = (controls.options.iter().flatten())
                    .chain(&controls.others)
                    .chain(&controls.text)
                    .find(|focus| focus.handle.is_focused(window))
                    .map(|focus| (focus, Some(&controls.scroll)));
                in_list.or_else(|| {
                    [&controls.stop, &controls.answer]
                        .into_iter()
                        .find(|focus| focus.handle.is_focused(window))
                        .map(|focus| (focus, None))
                })
            })
    }

    /// Forgets what is waiting for an answer the lost connection will not bring, saying so when there was any.
    fn new(machine: &str, session_id: &str, awaiting: bool) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            transcript: Transcript::new(machine, session_id),
            loading: None,
            older_error: None,
            transcript_error: None,
            prepend_anchor: Cell::new(None),
            attachments: AttachmentQueue::default(),
            attachment_thumbs: HashMap::new(),
            saving_file: None,
            answers: HashMap::new(),
            forms: vec![],
            permission_scroll: ScrollHandle::new(),
            background_scroll: ScrollHandle::new(),
            stops: tab_stops::Stops::default(),
            over: tab_stops::Stops::default(),
            viewer_stops: tab_stops::Stops::default(),
            viewer_opener: None,
            #[cfg(feature = "canary")]
            viewing_now: Rc::default(),
            marks: tab_stops::Stops::default(),
            figures: tab_stops::Stops::default(),
            interrupting: None,
            awaiting,
            notice: None,
            error: None,
            scroll: ScrollHandle::new(),
            scrolled: 0,
            glide: Rc::default(),
            working_rows: 0,
            working_online: true,
            sent_prompts_scroll: ScrollHandle::new(),
            sent_highlight: None,
            sent_center: Rc::default(),
            jumping: false,
            composer_height: px(0.),
            composer_online: true,
            offline_room: Rc::default(),
            toggled: Versioned::default(),
            media: Versioned::default(),
            asked_files: HashMap::new(),
            cwd: None,
            reading: Reading::default(),
            github_refs: Rc::default(),
            ref_avatars: Rc::default(),
            asked_avatars: HashSet::new(),
            picks: Picks::default(),
            models_more: false,
            history: History::default(),
            skills: None,
            skills_at: None,
            skills_request: None,
            skills_error: None,
            attach_error: None,
            left_box: false,
            sent_unknown: false,
            closed_state: None,
            last_said: RefCell::default(),
            seen_state: None,
            slash_active: None,
            slash_scroll: ScrollHandle::new(),
            slash_closed: None,
            emoji_active: 0,
            emoji_scroll: ScrollHandle::new(),
            emoji_closed: None,
            viewer: None,
            attached: None,
            stopping: None,
            stop_said: None,
            background_open: true,
            send_hovered: false,
            waking: None,
            wake_error: None,
            copied: None,
            copied_until: None,
            open_next: None,
            paging: session_pages::Paging::default(),
            cancelling: None,
            #[cfg(feature = "canary")]
            send_at: None,
            #[cfg(feature = "canary")]
            html: reply_html::Shared::default(),
            #[cfg(feature = "canary")]
            scheduling: Vec::new(),
            #[cfg(all(feature = "canary", not(target_family = "wasm")))]
            file_viewing: file_viewer::FileViewing::default(),
            #[cfg(feature = "canary")]
            send_tick: None,
            #[cfg(feature = "canary")]
            handoff: composer::handoff::Card::default(),
            transcript_cache: detail::TranscriptCache::default(),
            reply_cards: reply_card::Cards::default(),
            text_picks: conversation_pick::TextPicks::default(),
            card_picks: conversation_pick::TextPicks::default(),
        }
    }

    /// The button of the card of `permission_id` that opens the field of what to change, or of why it is refused.
    fn revise_stop(&self, permission_id: &str, cx: &App) -> tab_stops::Stop {
        (self.over).stop_in(format!("revise-{permission_id}"), &self.permission_scroll, cx)
    }

    /// Whether an image or a file is open over the whole window.
    fn viewing(&self) -> bool {
        self.viewer.is_some() || self.attached.is_some() || trial::viewing_file(self)
    }

    /// Closes the image or the file open over the whole window.
    fn stop_viewing(&mut self) {
        self.viewer = None;
        self.attached = None;
        trial::close_file(self);
        #[cfg(feature = "canary")]
        {
            self.viewing_now = Rc::default();
        }
    }

    /// Scrolls the transcript to its end, as it is laid out next.
    fn scroll_to_bottom(&mut self) {
        self.scroll.scroll_to_bottom();
        self.scrolled += 1;
    }

    /// Scrolls the transcript smoothly to where its end is now, as a browser scrolls by `behavior: "smooth"`; at once
    /// where the OS asks for less motion, as gasho-web scrolls by `behavior: "auto"` there.
    fn glide_to_end(&mut self, now: Instant, reduced: bool) {
        self.jumping = false;
        if reduced {
            self.glide.set(None);
            self.scroll_to_bottom();
            return;
        }
        let from = self.scroll.offset().y;
        let to = -self.scroll.max_offset().y;
        self.glide.set(Some(detail::Glide::new(from, to, now)));
        self.scrolled += 1;
    }

    /// Scrolls the transcript to the message sent at `row`, as gasho-web's `scrollToSent`: smoothly, or at once where
    /// the OS asks for less motion. Nothing scrolls when it is there already.
    fn scroll_to_sent(&mut self, row: usize, now: Instant, reduced: bool) {
        let Some(bounds) = self.scroll.bounds_for_item(row) else {
            return;
        };
        let offset = self.scroll.offset();
        let to = detail::sent_offset(bounds.top() - self.scroll.bounds().top(), self.scroll.max_offset().y);
        if (to - offset.y).abs() < px(1.) {
            return;
        }
        if reduced {
            self.glide.set(None);
            self.scroll.set_offset(gpui::point(offset.x, to));
        } else {
            self.glide.set(Some(detail::Glide::new(offset.y, to, now)));
            self.jumping = true;
        }
    }

    /// Whether the transcript is scrolled near its end, so that it follows what comes.
    fn near_end(&self) -> bool {
        // On its way to a message sent, as gasho-web's `jumpGoesOn`: its first frames are still near the end, where what
        // comes would take it back.
        if self.jumping && self.glide.get().is_some() {
            return false;
        }
        let scroll = &self.scroll;
        scroll.offset().y <= -scroll.max_offset().y + px(FOLLOW)
    }

    fn can_load_older(&self) -> bool {
        self.transcript.loaded && self.transcript.start > 0 && self.loading.is_none()
    }

    fn should_prefetch_older(&self) -> bool {
        self.can_load_older()
            && self.older_error.is_none()
            && detail::near_transcript_top(self.scroll.offset().y, self.scroll.bounds().size.height)
    }

    /// An input whose result was lost is not said here: it is kept to put back ([`Unsent`]).
    fn connection_lost(&mut self) {
        if self.loading == Some(Loading::Older) {
            self.older_error = Some(result_lost().into());
        }
        let waited = self.loading == Some(Loading::Last)
            || self.answers.values().any(|a| matches!(a, Answer::Sending { .. }))
            || self.interrupting.is_some()
            || self.stopping.is_some()
            || self.waking.is_some()
            || self.cancelling.is_some()
            || self.history.resuming.is_some();
        #[cfg(feature = "canary")]
        let waited = !std::mem::take(&mut self.scheduling).is_empty() || waited;
        // Its card says it itself.
        #[cfg(feature = "canary")]
        self.handoff.connection_lost();
        self.loading = None;
        self.answers.retain(|_, a| !matches!(a, Answer::Sending { .. }));
        self.interrupting = None;
        self.stopping = None;
        self.waking = None;
        self.cancelling = None;
        self.skills_request = None;
        self.history.connection_lost();
        if waited {
            self.notice = None;
            self.error = Some(result_lost().into());
        }
    }

    /// Whether the card of the request `permission_id` sends nothing now: while its answer is sent, and for
    /// [`ANSWERED_FOR`] once it was taken (gasho-web's `disabled`).
    fn answer_held(&self, permission_id: &str) -> bool {
        self.answers
            .get(permission_id)
            .is_some_and(|a| !matches!(a, Answer::Failed(_)))
    }

    /// Whether something is written in the card of a permission request (an answer to a question, what to change in a
    /// plan, why a screen tool is refused) that was not taken yet.
    #[cfg(not(target_family = "wasm"))]
    fn answer_written(&self, cx: &App) -> bool {
        self.forms
            .iter()
            .filter(|form| !matches!(self.answers.get(&form.permission_id), Some(Answer::Sent { .. })))
            .flat_map(|form| &form.fields)
            .any(|field| !field.read(cx).text().trim().is_empty())
    }

    /// What gasho-web says of a command's result under the box: the error as the working server gave it, else `failed`,
    /// or the warning.
    fn said(&mut self, result: &CommandResult, failed: impl Into<SharedString>) {
        self.notice = None;
        self.error = None;
        if !result.ok {
            self.error = Some(result.error.clone().map_or_else(|| failed.into(), Into::into));
        } else if let Some(warning) = &result.warning {
            self.notice = Some(warning.clone().into());
        }
    }
}

impl Live {
    /// Whether the tabs' "+" starts a session from the page shown (gasho-web's `useWorktreeLaunching`).
    fn tab_launching(&self) -> bool {
        self.tab_launch.as_ref().is_some_and(|l| l.page == self.route)
    }

    /// `route` opens: the "+"'s launch begun on another page is dropped (gasho-web's `dropHidden`).
    fn drop_hidden_launch(&mut self, route: &Route) {
        self.tab_launch.take_if(|l| l.page != *route);
    }

    /// `to` opens in place of the page of the session removed: the "+"'s launch begun there goes on in it (gasho-web's
    /// `leaveRemovedSession`).
    fn hand_tab_launch(&mut self, to: &Route) {
        if let Some(l) = self.tab_launch.as_mut().filter(|l| l.page == self.route) {
            l.page = to.clone();
            l.handed = true;
        }
    }

    fn unread_for_open_session(&self) -> Vec<String> {
        let Some((machine, session_id)) = self.route.session_key() else {
            return vec![];
        };
        // A conversation keeps its notifications across /clear, which gives it a new session ID.
        let previous_ids = self
            .machines
            .session(machine, session_id)
            .map_or(&[][..], |(_, session)| session.previous_session_ids.as_slice());
        self.machines
            .notifications
            .iter()
            .filter(|n| {
                !n.read && n.machine == machine && (n.session_id == session_id || previous_ids.contains(&n.session_id))
            })
            .map(|n| n.id.clone())
            .collect()
    }

    /// Whether Chat is offered (the sidebar's item, the palette's, and opening it): Just Chat is installed and
    /// enabled, as gasho-web shows an enabled plugin's sidebar items. Its page tells why a working server cannot start
    /// one.
    #[cfg(feature = "just-chat")]
    fn has_chat(&self) -> bool {
        gasho_gpui::plugin::installed_builtin(
            &self.machines.plugins,
            gasho_gpui_just_chat::JustChat::ID,
            gasho_gpui_just_chat::JustChat::API,
        )
        .is_ok()
    }

    fn modal_busy(&self) -> bool {
        self.dialog.as_ref().is_some_and(dialogs::Dialog::busy)
            || self.launcher_at(LaunchPlacement::Modal).is_some_and(Launcher::busy)
    }

    fn launcher_at(&self, placement: LaunchPlacement) -> Option<&Launcher> {
        self.launcher
            .as_ref()
            .filter(|launcher| launcher.placement == placement)
    }

    /// The open session as `machines` has it now: `None` once it is gone (or with no session open).
    fn open_session(&self) -> Option<(&MachineInfo, &SessionInfo)> {
        let detail = self.detail.as_ref()?;
        self.machines
            .session(&detail.transcript.machine, &detail.transcript.session_id)
    }

    fn removable_session_machine(&self) -> Option<&MachineInfo> {
        let (machine, session) = self.open_session()?;
        session.managed.then_some(machine)
    }

    fn remove_unavailable(&self) -> Option<String> {
        match self.removable_session_machine() {
            Some(machine) => dialogs::session_actions_unavailable(machine),
            None => Some(i18n::text("app-palette-no-session").into()),
        }
    }

    fn panel_machine_connected(&self) -> bool {
        let Route::Session { machine, .. } = &self.route else {
            return false;
        };
        self.machines.list.iter().any(|m| m.id == *machine && m.connected)
    }

    /// The images already read that new entries of `message` send again, perhaps changed under the same path.
    fn resent_images(&self, message: &HubToClient) -> Vec<String> {
        let (
            Some(detail),
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            },
        ) = (&self.detail, message)
        else {
            return vec![];
        };
        if !detail.transcript.is_for(machine, session_id) {
            return vec![];
        }
        let new = entries.iter().filter(|e| !detail.transcript.shows(&e.uuid));
        new.flat_map(|e| &e.blocks)
            .flat_map(shown_images)
            .filter(|path| detail.media.contains_key(*path))
            .map(str::to_owned)
            .collect()
    }

    fn connection_lost(&mut self) {
        // The dialog open tells how it went.
        self.removing.clear();
        self.worktree_history.connection_lost();
        // gasho-web's HibernationNotice: a wake left without its answer is said in the session's note, not under the box.
        let wake_lost = match (&self.detail, self.open_session()) {
            (Some(detail), Some((_, session))) if detail.waking.is_some() => {
                Some(composer::WakeError::new(result_lost().into(), session))
            }
            _ => None,
        };
        if let Some(detail) = &mut self.detail {
            if wake_lost.is_some() {
                detail.waking = None;
                detail.wake_error = wake_lost;
            }
            detail.connection_lost();
            detail.github_refs_lost();
        }
        for launcher in [&mut self.launcher, &mut self.home_kept].into_iter().flatten() {
            launcher.connection_lost();
        }
        if let Some(dialog) = &mut self.dialog {
            dialog.connection_lost();
        }
        self.cloneable.connection_lost(Instant::now());
        trial::subtasks_lost(&mut self.subtasks);
    }

    /// Follows the open session in the list: asks for its transcript once a session opened as soon as it was started
    /// is listed.
    fn follow_open_session(&mut self) {
        let cwd = self.open_session().map(|(_, s)| s.cwd.clone());
        let reading = (self.open_session()).map(|(machine, session)| Reading::of(machine, session));
        let listed = cwd.is_some();
        let Some(detail) = &mut self.detail else {
            return;
        };
        if listed && detail.cwd != cwd {
            detail.cwd = cwd;
        }
        if let Some(reading) = reading
            && detail.reading != reading
        {
            detail.reading = reading;
        }
        if listed && detail.awaiting {
            detail.awaiting = false;
            self.load(Loading::Last);
            self.read_extras(USAGE_MAX_AGE_MS);
        }
    }

    /// Tells gasho-hub which conversations are shown, when it was not told that yet: the open one, and those of the
    /// sessions the posts at work are in ([`Self::posts_at_work`]), those the plugins' views show, and the subtask's in
    /// the panel; it sends the appends of those only. Then asks for what is to be read of the posts' sessions.
    fn sync_watch(&mut self) {
        let at_work = self.posts_at_work();
        let open = (self.detail.as_ref()).map(|d| (d.transcript.machine.as_str(), d.transcript.session_id.as_str()));
        let mut shown: Vec<(&str, &str)> = (open.into_iter())
            .chain(
                at_work
                    .iter()
                    .map(|(machine, session_id)| (machine.as_str(), session_id.as_str())),
            )
            .collect();
        let mut talks = trial::plugin_talks(&self.plugin_views);
        talks.extend(trial::subtask_talk(&self.subtasks));
        for (machine, session_id) in &talks {
            let talk = (machine.as_str(), session_id.as_str());
            if !shown.contains(&talk) {
                shown.push(talk);
            }
        }
        if let Some(message) = self.watching.tell(&shown)
            && self.send(&message).is_err()
        {
            self.watching.forget();
        }
        // Read once watched, so that nothing recorded in between is missed.
        for message in self.at_work.keep(&at_work) {
            if self.send(&message).is_err() {
                self.at_work.forget();
                break;
            }
        }
    }

    /// The sessions the posts of the Reaction whose conversation is open are at work in, while their working server is
    /// connected and lists them (gasho-web's `RunWorking`'s `listed`).
    fn posts_at_work(&self) -> Vec<(String, String)> {
        let Some((machine, a)) = self.open_reaction().filter(|(m, _)| m.connected) else {
            return Vec::new();
        };
        (self.reaction_records.posts(&machine.id, &a.id).into_iter())
            .filter(|run| run.working())
            .filter_map(|run| run.session_id.as_deref())
            .filter(|&id| (machine.sessions.iter()).any(|s| s.session_id == id && s.managed))
            .map(|id| (machine.id.clone(), id.to_owned()))
            .collect()
    }

    /// Keeps the open session's transcript for a minute, as the session is left.
    fn hide_detail(&mut self) -> bool {
        match self.detail.take() {
            Some(detail) => {
                #[cfg(feature = "canary")]
                self.handoffs_left.extend(detail.handoff.left(&detail.transcript));
                self.hidden.hide(detail.transcript, Instant::now());
                true
            }
            None => false,
        }
    }

    fn send(&self, message: &ClientToHub) -> Result<(), Error> {
        match &self.ws {
            Some((client, _)) => client.send(message),
            None => Err(Error::Other(not_connected().into())),
        }
    }

    /// Sends what `build` makes, made on the connection's thread ([`ws::Client::send_with`]).
    fn send_with(&self, build: impl FnOnce() -> ClientToHub + Send + 'static) -> Result<(), Error> {
        match &self.ws {
            Some((client, _)) => client.send_with(build),
            None => Err(Error::Other(not_connected().into())),
        }
    }

    /// Asks for the usage of every account of the working servers that read it per account (only of `machine`, when
    /// given), for the account list and the launch's account picker: Antigravity's only where the list has their rows
    /// ([`accounts::unified()`]).
    fn read_account_usage(&mut self, machine: Option<&str>) {
        let agy = accounts::unified();
        let messages: Vec<_> = self
            .machines
            .list
            .iter()
            .filter(|m| m.connected && m.can_read_account_usage && machine.is_none_or(|id| m.id == id))
            .flat_map(|m| {
                let agents = [CLAUDE, CODEX]
                    .into_iter()
                    .chain((agy && m.can_read_antigravity_usage).then_some(ANTIGRAVITY));
                agents.flat_map(move |agent| {
                    m.agent_accounts(agent)
                        .into_iter()
                        .flat_map(|a| &a.accounts)
                        .filter(|a| a.status == "available")
                        .map(move |a| ClientToHub::UsageGet {
                            machine: m.id.clone(),
                            max_age_ms: USAGE_MAX_AGE_MS,
                            agent: Some(agent),
                            account: Some(a.id.clone()),
                        })
                })
            })
            .collect();
        for message in &messages {
            self.send(message).ok();
        }
    }

    /// Asks for what the open session's screen shows besides its transcript: the skills of its Claude Code (unless
    /// read within [`SKILLS_FRESH`]) and the plan usage of its machine, when the machine can tell them.
    fn read_extras(&mut self, max_age_ms: u64) {
        self.read_usage(max_age_ms);
        self.read_skills();
    }

    /// A session a start answered with, before its working server lists it (gasho-web's `rememberStarting`): only the
    /// starts' results tell a session.
    fn remember_starting(&mut self, machine: &str, result: &CommandResult, now: Instant) {
        let Some(session_id) = result.session_id.as_ref().filter(|_| result.ok) else {
            return;
        };
        if self.machines.session(machine, session_id).is_some() {
            return;
        }
        self.starting.retain(|_, at| now.duration_since(*at) < STARTING_FOR);
        self.starting.insert((machine.to_owned(), session_id.clone()), now);
    }

    /// The sessions the working servers list are started: one of them missing later has ended (gasho-web's
    /// `forgetStarting`).
    fn forget_listed_starting(&mut self) {
        let machines = &self.machines;
        self.starting
            .retain(|(machine, session_id), _| machines.session(machine, session_id).is_none());
    }

    /// Whether the working servers are not known, and are not waited for: the only list that came could not be read.
    fn list_unknown(&self) -> bool {
        self.list_unread && !self.machines.received
    }

    /// Why the open session's page does not show it, if it does not (gasho-web's `SessionNotShown`): it is not listed, or
    /// Gasho did not start it. Before the first list of the working servers, nothing is known to be missing.
    fn not_shown(&self, now: Instant) -> Option<pages::NotShown> {
        let detail = self.detail.as_ref().filter(|_| self.machines.received)?;
        let (machine_id, session_id) = (&detail.transcript.machine, &detail.transcript.session_id);
        let machine = self.machines.list.iter().find(|m| m.id == *machine_id);
        let session = machine.and_then(|m| m.sessions.iter().find(|s| s.session_id == *session_id));
        let starting = self
            .starting
            .get(&(machine_id.clone(), session_id.clone()))
            .and_then(|at| STARTING_FOR.checked_sub(now.duration_since(*at)))
            .filter(|left| !left.is_zero() && machine.is_some_and(|m| m.connected));
        match (session, starting) {
            (Some(session), _) if session.managed => None,
            (Some(_), _) => Some(pages::NotShown::NotGasho),
            (None, Some(left)) => Some(pages::NotShown::Starting(left)),
            (None, None) => Some(pages::NotShown::Missing(machine.map(|m| m.name.clone()))),
        }
    }

    /// Whether the open session's footer shows the limits of a Claude.ai plan that its machine can read: what gasho-web
    /// asks for the usage on.
    fn reads_usage(&self) -> bool {
        self.open_session().is_some_and(|(machine, session)| {
            machine.connected && machine.can_read_usage && usage::on_claude_plan(machine, session)
        })
    }

    /// Whether the open session's footer shows the limits of its account of Antigravity, which its machine reads.
    fn reads_agy_usage(&self) -> bool {
        self.open_session()
            .is_some_and(|(machine, session)| machine.connected && reads_agy_usage(machine, session))
    }

    /// Asks for the plan usage the open session's footer shows, unless gasho-hub knows it from within `max_age_ms`.
    fn read_usage(&mut self, max_age_ms: u64) {
        if self.reads_agy_usage() {
            let Some((machine, session)) = self.open_session() else {
                return;
            };
            let message = ClientToHub::UsageGet {
                machine: machine.id.clone(),
                max_age_ms,
                agent: Some(ANTIGRAVITY),
                account: machine.account_of(session).map(str::to_owned),
            };
            self.send(&message).ok();
            return;
        }
        if !self.reads_usage() {
            return;
        }
        let Some((machine, session)) = self.open_session() else {
            return;
        };
        let id = machine.id.clone();
        // The usage of the account the session runs with, where it can be read; else the default account's.
        // gasho-web's `readsAccountUsage`.
        let account = session.account.clone().filter(|_| machine.can_read_account_usage);
        self.send(&ClientToHub::UsageGet {
            machine: id,
            max_age_ms,
            agent: account.is_some().then_some(CLAUDE),
            account,
        })
        .ok();
    }

    /// Asks for the skills of the open session's Claude Code, unless they are being read or were read within
    /// [`SKILLS_FRESH`].
    fn read_skills(&mut self) {
        let Some((machine, session)) = self.open_session() else {
            return;
        };
        if !(machine.connected && machine.can_list_skills && machine.can_do(session.agent(), "skills")) {
            return;
        }
        let id = machine.id.clone();
        let Some(detail) = &self.detail else {
            return;
        };
        if detail.skills_request.is_some() || detail.skills_at.is_some_and(|at| at.elapsed() < SKILLS_FRESH) {
            return;
        }
        let request_id = format!("gpui-skills-{}", detail.transcript.session_id);
        let message = ClientToHub::SessionSkills {
            request_id: request_id.clone(),
            machine: id,
            session_id: detail.transcript.session_id.clone(),
        };
        if self.send(&message).is_ok()
            && let Some(detail) = &mut self.detail
        {
            detail.skills_request = Some(request_id);
        }
    }

    /// Asks for the last entries of the open transcript, or for those before the ones shown.
    fn load(&mut self, which: Loading) {
        self.load_page(which, PAGE);
    }

    /// Asks for `limit` entries before the ones shown.
    fn load_older(&mut self, limit: u64) {
        self.load_page(Loading::Older, limit);
    }

    fn load_page(&mut self, which: Loading, limit: u64) {
        let Some(detail) = &self.detail else {
            return;
        };
        if detail.loading.is_some() {
            return;
        }
        let transcript = &detail.transcript;
        let before = match which {
            Loading::Last => None,
            Loading::Older if detail.can_load_older() => Some(transcript.start),
            Loading::Older => return,
        };
        // The pages list all the turns: the latest page brings them (older pages have them already).
        let turns = which == Loading::Last;
        let message = ClientToHub::TranscriptGet {
            machine: transcript.machine.clone(),
            session_id: transcript.session_id.clone(),
            before,
            limit,
            turns,
        };
        let sent = self.send(&message);
        if let Some(detail) = &mut self.detail {
            match sent {
                Ok(()) => {
                    detail.loading = Some(which);
                    detail.transcript.asked_turns |= turns;
                    // Asked for again, as gasho-web's `requestPage`: why it could not be read is no longer said.
                    detail.older_error = None;
                    detail.transcript_error = None;
                }
                Err(e) if which == Loading::Older => detail.older_error = Some(e.to_string().into()),
                Err(e) => detail.transcript_error = Some(e.to_string().into()),
            }
        }
    }

    /// What a message changes on the open session's screen. Returns `true` when the open transcript changed.
    fn message_for_detail(&mut self, message: HubToClient) -> bool {
        // A post's session at its work: its conversation is kept apart from the open one, and its post is drawn again
        // with the screen.
        if self.at_work.takes(&message) {
            self.at_work.take(message);
            return false;
        }
        let page = matches!(message, HubToClient::TranscriptPage { .. });
        let changed = self.message_for_open_detail(message);
        if page {
            // A page shown far back is read on.
            self.load_for_page();
        }
        changed
    }

    /// A new connection: the open transcript may have grown meanwhile, and gasho-hub appends only once asked.
    fn snapshot_for_detail(&mut self) {
        trial::reload_subtask(self);
        let Some(detail) = &mut self.detail else {
            return;
        };
        detail.loading = None;
        self.load(Loading::Last);
        self.read_extras(USAGE_MAX_AGE_MS);
    }

    fn message_for_open_detail(&mut self, message: HubToClient) -> bool {
        let layout = detail::Layout::of(self);
        let Some(detail) = self.detail.as_mut() else {
            return false;
        };
        match message {
            HubToClient::TranscriptPage {
                machine,
                session_id,
                entries,
                start,
                total,
                error,
                turns,
            } => {
                // Asked for before the session was opened again: the page asked for since comes after it.
                let Some(loading) = detail.loading else {
                    return false;
                };
                let older = loading == Loading::Older;
                let previous = (older && error.is_none()).then(|| detail::row_ids(&detail.transcript.entries, layout));
                let previous_len = detail.transcript.entries.len();
                if !detail
                    .transcript
                    .apply_page(&machine, &session_id, entries, start, total, error.as_deref(), older)
                {
                    return false;
                }
                detail.loading = None;
                if error.is_none() {
                    // A page read again after the connection came back: the older pages may be read again too.
                    detail.older_error = None;
                    detail.transcript_error = None;
                    if turns.is_some() {
                        detail.transcript.turns = turns;
                    }
                }
                if let Some(error) = error {
                    if older {
                        detail.older_error = Some(error.into());
                    } else {
                        detail.transcript_error = Some(error.into());
                    }
                } else if let Some(previous) = previous {
                    let added = detail.transcript.entries.len() - previous_len;
                    let rows = detail::row_ids(&detail.transcript.entries, layout);
                    detail
                        .prepend_anchor
                        .set(detail::prepend_anchor(&detail.scroll, &previous, &rows, added));
                } else {
                    detail.scroll_to_bottom();
                    return true;
                }
            }
            HubToClient::TranscriptTurn {
                machine,
                session_id,
                turn,
            } => {
                let before = detail.transcript.turns.as_ref().map_or(0, Vec::len);
                if !detail.transcript.apply_turn(&machine, &session_id, turn) {
                    return false;
                }
                // A turn begun may use a skill added since the skills were read: they are read again, as gasho-web
                // does.
                if detail.transcript.turns.as_ref().map_or(0, Vec::len) > before {
                    self.read_skills();
                }
                return true;
            }
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            } => {
                let at_bottom = detail.near_end();
                if detail.transcript.apply_append(&machine, &session_id, entries) {
                    if at_bottom {
                        detail.scroll_to_bottom();
                    }
                    return true;
                }
            }
            HubToClient::CommandResult { request_id, result, .. } => {
                if detail.skills_request.take_if(|r| *r == request_id).is_some() {
                    // A read again that failed keeps the skills read before.
                    if result.ok || detail.skills.is_none() {
                        detail.skills = Some(result.skills.clone().unwrap_or_default());
                    }
                    detail.skills_at = result.ok.then(Instant::now);
                    detail.skills_error = (!result.ok).then(|| {
                        result
                            .error
                            .clone()
                            .unwrap_or_else(|| i18n::text("app-skills-not-loaded").into())
                    });
                } else if detail.stopping.take_if(|(r, _)| *r == request_id).is_some() {
                    detail.stop_said = if result.ok {
                        result.warning.clone().map(|warning| (warning.into(), false))
                    } else {
                        let error = (result.error.clone()).unwrap_or_else(|| i18n::text("app-task-not-stopped").into());
                        Some((error.into(), true))
                    };
                } else if detail.waking.take_if(|r| *r == request_id).is_some() {
                    // In the note of the hibernated session, as gasho-web's HibernationNotice says it.
                    let session = self
                        .machines
                        .session(&detail.transcript.machine, &detail.transcript.session_id);
                    if let (false, Some(error), Some((_, session))) = (result.ok, &result.error, session) {
                        detail.wake_error = Some(composer::WakeError::new(error.clone(), session));
                    }
                } else if detail.cancelling.take_if(|(r, _)| *r == request_id).is_some() {
                    detail.said(&result, i18n::text("app-cancel-failed"));
                } else if detail.history.reading.as_deref() == Some(&request_id)
                    || detail.history.resuming.as_ref().is_some_and(|(r, _)| *r == request_id)
                {
                    if let Some(session_id) = detail.history.result(&request_id, &result) {
                        detail.open_next = Some((detail.transcript.machine.clone(), session_id));
                    }
                } else if let Some(answer) = detail
                    .answers
                    .values_mut()
                    .find(|a| matches!(a, Answer::Sending { request_id: r, .. } if *r == request_id))
                {
                    *answer = if result.ok {
                        Answer::Sent { request_id }
                    } else {
                        Answer::Failed(
                            (result.error.clone())
                                .unwrap_or_else(|| i18n::text("app-not-answered").into())
                                .into(),
                        )
                    };
                } else if detail.interrupting.take_if(|r| *r == request_id).is_some() {
                    detail.said(&result, i18n::text("app-task-not-stopped"));
                }
            }
            _ => {}
        }
        false
    }
}

/// What the events taken at once leave to do, once, after them ([`Root::ws_events`]).
#[derive(Default)]
struct AfterEvents {
    /// An event besides those of the panels and the terminal was taken.
    any: bool,
    restore: bool,
    sync_notification_reads: bool,
    machines_changed: bool,
    /// The plugins changed: the settings' fields of theirs are made again for them.
    plugins_changed: bool,
    /// What the open session's images depended on as the messages taken since an event of another kind began: `None`
    /// once they are seen to.
    media_was: Option<MediaState>,
    /// Those messages brought entries, or images sent again.
    media: bool,
}

/// What decides which images of the open session are read ([`Root::fetch_media`]), besides its entries.
#[derive(Default, PartialEq)]
struct MediaState {
    session: Option<(String, String)>,
    online: bool,
    thumbnails: bool,
}

impl MediaState {
    fn of(live: &Live) -> Self {
        let files = detail::Files::of(live);
        Self {
            session: live
                .detail
                .as_ref()
                .map(|d| (d.transcript.machine.clone(), d.transcript.session_id.clone())),
            online: files.online,
            thumbnails: files.thumbnails,
        }
    }
}

/// An image's data as `file.get` gives it: an image in base64, an SVG as its text.
enum Picture {
    Base64(String),
    Text(String),
}

/// The image `key` of type `mime` decoded, or that it cannot be shown, as [`Root::media_done`] keeps it.
fn decoded(key: &str, mime: &str, bytes: Vec<u8>, svg_renderer: gpui::SvgRenderer) -> (String, MediaEntry) {
    let entry = match gpui::ImageFormat::from_mime_type(mime) {
        None => MediaEntry::Unsupported(mime.to_owned()),
        Some(format) => {
            let image = image_size::to_decode(format, bytes)
                .ok_or_else(|| gasho_gpui::not_shown!("大きすぎるか、大きさを読めません").to_owned())
                .and_then(|bytes| {
                    let image = gpui::Image::from_bytes(format, bytes);
                    image.to_image_data(svg_renderer).map_err(|e| e.to_string())
                });
            match image {
                Ok(image) => MediaEntry::Loaded(image),
                Err(e) => {
                    eprintln!("画像をデコードできませんでした（{key}）: {e}");
                    MediaEntry::Failed
                }
            }
        }
    };
    (key.to_owned(), entry)
}

enum Link {
    Connecting,
    Online,
    Reconnecting,
    Stopped,
}

const URL: usize = 0;
const NAME: usize = 1;
/// The boxes of a registration code: `ABCD-EF23`.
const CODE_GROUPS: [usize; 2] = [4, 4];
const INPUT: usize = 2;
const FOLDER: usize = 3;
const LAUNCH_NAME: usize = 4;
/// The title of the chat open, being renamed on the screen of just-chat.
const RENAME: usize = 5;
const PALETTE: usize = 6;
/// The new folder's name, in the launcher.
const FOLDER_NAME: usize = 7;
/// The repository to clone and the folder to clone it as, in the launcher and the clone dialog.
const CLONE_REPO: usize = 8;
const CLONE_AS: usize = 9;
/// The fields of the launch form, which the home's form keeps while a dialog is open over it.
const LAUNCH_FIELDS: [usize; 5] = [FOLDER, LAUNCH_NAME, FOLDER_NAME, CLONE_REPO, CLONE_AS];
const WORKTREE_NAME: usize = 10;
/// The name of a heading to add, and of the heading being renamed, on the settings screen.
const HEADING_NEW: usize = 11;
const HEADING_TITLE: usize = 12;
/// The text to replace in the names of the worktrees selected together, and what to replace it with.
const NAMES_SEARCH: usize = 13;
const NAMES_REPLACE: usize = 14;
/// A registered device's new name, in its dialog on the devices' screen.
const DEVICE_NAME: usize = 15;
/// What narrows the list of the turns, on the session's pages.
const PAGE_QUERY: usize = 16;
/// 「設定を探す」, on the settings screen.
const SETTINGS_QUERY: usize = 17;
/// The name of a fork, in its dialog.
const FORK_NAME: usize = 18;
/// The name of a session, in the dialog its menu opens.
pub(crate) const SESSION_NAME: usize = 19;
/// The one box of the clone palette: the repository, the place, then the name.
const CLONE_QUERY: usize = 20;
/// The code a login shows, pasted in the dialog that adds an account (unified-accounts).
const ACCOUNT_CODE: usize = 21;
/// An API connection's name, URL, model, context and key, in the dialog that registers it (unified-accounts).
const API_NAME: usize = 22;
const API_URL: usize = 23;
const API_MODEL: usize = 24;
const API_TOKENS: usize = 25;
const API_KEY: usize = 26;
/// A Reaction's name, in the dialog that makes it and changes it (4rtofl/Gasho.Epic#823).
pub(crate) const REACTION_NAME: usize = 27;

#[derive(Clone, Debug, PartialEq, Eq)]
enum SidePanel {
    None,
    Graph {
        repo: Option<String>,
    },
    Folder {
        path: String,
    },
    File {
        path: String,
    },
    Terminal,
    /// The IntegratedBrowser ([`browser_panel`]).
    #[cfg(feature = "canary")]
    Browser,
    /// The HTML of a card of a reply ([`reply_html`]).
    #[cfg(feature = "canary")]
    Html,
    /// A plugin's (the trial feature wasm-plugins).
    #[cfg_attr(not(feature = "canary"), allow(dead_code))]
    Plugin(PluginAt),
    /// The conversation of a session the open one handed work to (the trial feature orchestration).
    #[cfg_attr(not(feature = "canary"), allow(dead_code))]
    Subtask {
        session_id: String,
    },
}

pub struct Root {
    agent: hub::Agent,
    /// The page downloads the files sent on the web ([`Self::keep_sent_file`]).
    #[cfg(not(target_family = "wasm"))]
    download_agent: hub::Agent,
    path: Result<PathBuf, String>,
    screen: Screen,
    /// The fields, by [`URL`], [`NAME`], [`INPUT`], [`FOLDER`], [`LAUNCH_NAME`], [`RENAME`], [`PALETTE`],
    /// [`FOLDER_NAME`], [`CLONE_REPO`], [`CLONE_AS`], [`WORKTREE_NAME`], [`HEADING_NEW`],
    /// [`HEADING_TITLE`], [`NAMES_SEARCH`], [`NAMES_REPLACE`], [`DEVICE_NAME`], [`PAGE_QUERY`], [`SETTINGS_QUERY`],
    /// [`FORK_NAME`], [`SESSION_NAME`], [`CLONE_QUERY`], [`ACCOUNT_CODE`], [`API_NAME`], [`API_URL`], [`API_MODEL`],
    /// [`API_TOKENS`], [`API_KEY`] and [`REACTION_NAME`].
    inputs: [Entity<TextInput>; 28],
    /// The boxes of the registration code ([`CODE_GROUPS`]); the tests' roots have none unless they make it.
    code: Option<Entity<OTPInput>>,
    /// The fields of [`LAUNCH_FIELDS`] not in [`Self::inputs`] now: the home's form's while a dialog is open over it,
    /// else spares for that dialog.
    home_inputs: [Entity<TextInput>; 5],
    /// Where the keys go while no field has them: the shortcuts are read from them here.
    focus: FocusHandle,
    /// The buttons of the message box's toolbar that take the focus.
    toolbar_focus: toolbar_keys::ToolbarFocus,
    /// The open model list's or effort menu's row lit, and the letters typed in it.
    list_keys: toolbar_keys::ListKeys,
    /// The items the tests put in the "＋" menu ([`Root::plus_items`]).
    #[cfg(test)]
    plus_for_test: Vec<plus_menu::PlusItem>,
    sidebar: SidebarState,
    /// The sidebar's rows and the palette's commands, with what they were worked out from ([`Self::lists`]).
    lists: RefCell<Option<(ListInputs, Rc<Lists>)>>,
    /// The row of the open command palette that Enter runs.
    palette: Option<usize>,
    /// The search the palette's row was picked in: another one starts from the first row.
    palette_query: String,
    palette_scroll: gpui::ListState,
    /// ↑↓ moved the palette's row: the list scrolls it into view.
    palette_follow: bool,
    /// What had the focus when the palette opened: it goes back there as the palette closes.
    palette_opener: Option<FocusHandle>,
    /// What had the focus when the registering or the clone dialog opened: it goes back there as the dialog closes.
    dialog_opener: Option<FocusHandle>,
    /// The focus of the controls of the registering and the clone dialog.
    dialog_focus: dialogs::DialogFocus,
    /// Whether the pairing form shows the server's URL to change it.
    show_server: bool,
    /// The session each worktree had open last, by its key.
    last_opened: HashMap<String, String>,
    /// The key of the worktree whose page or session was open last: opened again when the app starts.
    selected: Option<String>,
    /// The plugin's tab open in it.
    selected_tab: Option<PluginAt>,
    /// The sidebar as `gpui.json` holds it, last read or written: [`Self::keep_sidebar`] leaves the file alone while
    /// it stays so.
    kept_sidebar: Option<config::Sidebar>,
    /// Connected and waiting for the first snapshot, to open [`Self::selected`] again with it.
    restoring: bool,
    message: Option<SharedString>,
    notice: Option<SharedString>,
    /// The request in flight: while there is one, the buttons and Enter do nothing.
    task: Option<Task<()>>,
    /// The server tried again by itself, while it cannot be reached ([`Screen::Retry`]).
    retrying: Option<reconnect::Retrying>,
    /// The work going on in the open session, as the window was last drawn.
    working: Option<Working>,
    working_tick: Option<Task<()>>,
    /// Waits for the next minute's read of the plan usage the open session's footer shows.
    usage_tick: Option<Task<()>>,
    /// Waits for the open session's page to say that it is no longer starting ([`STARTING_FOR`]).
    starting_tick: Option<Task<()>>,
    /// For the next `requestId` sent on `/ws/client`.
    next_request: u64,
    /// For the generation of the next image asked for.
    next_media: u64,
    /// Monotonic id for async file dialog / download operations.
    next_file_op: u64,
    /// The images read and drawn, until [`Self::release_images`] drops them.
    images: Vec<Arc<gpui::RenderImage>>,
    /// Whether the session screen shows its header ([`Self::header_open`]).
    header: SessionHeader,
    popover: Option<Popover>,
    /// The popover a press outside closed, and when: the press on its own button then does not open it again.
    dismissed: Option<(Popover, Instant)>,
    /// The "/" query the list's row was picked in: another one starts from the first row.
    slash_query: Option<String>,
    /// The ":" and name typed before the cursor of the message box, found as its text changed (see `sync_emoji`).
    emoji_typed: Option<emoji::Query>,
    /// The emoji [`Self::emoji_typed`] could be, found with it.
    emoji_found: Vec<emoji::Match>,
    /// The message box's text, and whether the IME was converting in it, when the ":" list last looked.
    emoji_seen: (String, bool),
    /// What was written (and attached) in the message box of each session (machine, session) left with it.
    drafts: HashMap<(String, String), Draft>,
    /// What was picked in the message box of each session (machine, session) left with it, kept while Gasho is open
    /// (gasho-web's `usePicks`, `lib/drafts.ts`).
    kept_picks: HashMap<(String, String), Picks>,
    /// In-flight `session.input` requests, surviving tab switches: several may be for one session.
    sending_inputs: Vec<Sending>,
    /// The inputs of each session `(machine, session_id)` whose results were lost with the connection, oldest first.
    unsent: HashMap<(String, String), Vec<Unsent>>,
    /// The server the drafts and the inputs kept are of, once it ended this device's registration
    /// ([`registered_again`]).
    written_on: Option<String>,
    /// Pending user messages keyed by `(machine, session_id)`, surviving tab switches.
    pending_inputs: HashMap<(String, String), Vec<Pending>>,
    /// The messages a reply card sent again, unanswered, by their `requestId`: their sessions and cards, surviving tab
    /// switches ([`reply_card`]).
    resends: HashMap<String, ((String, String), String)>,
    /// Sent prompt history per session (machine, session), recalled with ↑/↓.
    prompt_histories: HashMap<(String, String), PromptHistory>,
    /// Outside-started sessions dismissed from the banner per worktree key.
    outside_dismissed: OutsideDismissed,
    /// Post-`session.end` banner notices per worktree key.
    outside_notices: HashMap<String, SharedString>,
    /// The menu a right click opened, where it was clicked.
    menu: Option<dialogs::OpenMenu>,
    /// What had the focus as a menu opened and took the keys, given back once it closes (Radix's `ContextMenu`).
    menu_opener: Option<FocusHandle>,
    /// A menu has taken the keys ([`Root::sync_menu_focus`]).
    menu_keys: bool,
    panel: SidePanel,
    terminal: Option<Entity<terminal::Panel>>,
    terminal_focus: FocusHandle,
    #[cfg(feature = "canary")]
    browser: browser_panel::Browser,
    #[cfg(feature = "canary")]
    html: reply_html::Html,
    /// What the panel beside the conversation holds, which takes the keys as it is clicked, as a page's element does:
    /// Esc pressed in it closes it ([`Self::in_docked_panel`]).
    panel_focus: FocusHandle,
    /// The width the panel beside the conversation was given; none, 40% of the window.
    panel_width: Option<f32>,
    /// Whether the list of the work running in the background shows above the message box: hidden with its button, it
    /// is for every session, and next time too (gasho-web's `useBackgroundListOpen`).
    background_open: bool,
    /// The panel's left edge, dragged to change its width.
    panel_edge: resize_edge::Edge,
    edge_focus: resize_edge::EdgeFocus,
    /// The buttons of the screens before the connection Tab comes to, with their fields.
    auth_stops: tab_stops::Stops,
    /// The moves made now replace the place rather than leave it on the trail ([`Self::replacing`]).
    replace_moves: bool,
    notifications: home::Notifications,
    home_scroll: ScrollHandle,
    /// The page drawn last ([`Self::top_of_page`]).
    drawn_page: Option<ShownPage>,
    home_tiles: home::TileOrder,
    tab_sort: session_tabs::TabSort,
    graph: graph_panel::GraphPanel,
    files: files_panel::Files,
    devices: devices::Devices,
    plugins: plugins::Plugins,
    /// How many sessions wait for a confirmation, on the app icon.
    app_badge: AppBadge,
    desktop: desktop_notices::Show,
    /// Has the page allow the notifications ([`Self::ask_to_allow_notices`]).
    #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
    allow_notices: desktop_notices::Allow,
    /// The id of the notification pressed, until its session opened ([`Self::open_pressed_notification`]).
    #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
    pressed_notification: Option<String>,
    settings: settings::Settings,
    accounts: accounts::Accounts,
    automations: automations::Automations,
    reactions: reactions::Reactions,
    chat_text_size: u16,
    notify: config::Notify,
    /// 「Ctrl+Enter で送信する」 as chosen in 「一般」: used only where the trial feature ctrl-enter-send is Gasho's
    /// ([`gasho_gpui::trial::CTRL_ENTER_SEND`]).
    ctrl_enter_send: bool,
    /// The theme picked in 「表示」, drawn with whichever theme plugin is enabled; none until one is (theme-setting).
    #[cfg(feature = "canary")]
    picked_theme: Option<theme::builtin::BuiltinTheme>,
    /// 「言語」 in 「表示」: the language set, and the one looked at (display-language).
    #[cfg(feature = "canary")]
    language: settings::language::Picker,
    window_active: bool,
    /// The app's own updates.
    updates: app_update::Updates,
    parts: parts::Parts,
}

/// The language the screens open in, on an OS set to `os`: the one picked, as the settings kept it, or else the OS's, among
/// those this app offers (Gasho Japanese alone: display-language).
fn language_at_start(saved: Option<&config::Config>, os: Option<&str>) -> &'static i18n::Language {
    let picked = saved.and_then(|c| c.language.as_deref());
    i18n::resolve(&gasho_gpui::trial::LANGUAGES, picked, os)
}

impl Root {
    pub fn new(back: Option<Back>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let path = config::path().map_err(|e| e.to_string());
        // Gasho Canary starts from a copy of Gasho's settings, once, where none is set apart by `GASHO_GPUI_CONFIG`.
        if let Ok(path) = &path
            && std::env::var_os(config::PATH_VAR).is_none()
            && let Err(e) = config::inherit(path)
        {
            eprintln!("Gasho の設定を写せませんでした: {e}");
        }
        let saved = path.as_deref().ok().and_then(|path| config::load(path).ok().flatten());
        // The theme in use when the app was left, from the first frame on (gasho-web's index.html).
        theme::set(&trial::theme_at_start(saved.as_ref()));
        theme::set_egpui_theme(cx);
        #[cfg(feature = "canary")]
        let picked_theme = settings::themes::picked(saved.as_ref());
        let chat_text_size = saved
            .as_ref()
            .and_then(|c| c.chat_text_size)
            .unwrap_or(config::CHAT_TEXT_DEFAULT)
            .clamp(config::CHAT_TEXT_MIN, config::CHAT_TEXT_MAX);
        let notify = saved.as_ref().and_then(|c| c.notify.clone()).unwrap_or_default();
        let ctrl_enter_send = saved.as_ref().is_some_and(|c| c.ctrl_enter_send);
        // Before anything of the screens is made: a field keeps the placeholder it is made with.
        let os_language = i18n::os_language();
        i18n::use_language(language_at_start(saved.as_ref(), os_language.as_deref()));
        // Why there is no path is said on the screens: in their language.
        let path = path.or_else(|_| config::path().map_err(|e| e.to_string()));
        #[cfg(feature = "canary")]
        let language = settings::language::Picker::new(saved.as_ref(), os_language, cx);
        let settings = settings::Settings::opened(saved.as_ref().map_or(&[], |c| &c.settings_open));
        let home_tiles = home::TileOrder::new(saved.as_ref().map_or(&[], |c| &c.home_tile_order), cx);
        let tab_sort = session_tabs::TabSort::new(saved.as_ref().map(|c| c.tab_order.clone()).unwrap_or_default());
        let background_open = !saved.as_ref().is_some_and(|c| c.background_hidden);
        let panel_flags = saved.as_ref().map(|c| c.panel_flags.clone()).unwrap_or_default();
        let outside_dismissed = saved.as_ref().map(|c| c.outside_dismissed.clone()).unwrap_or_default();
        let reactions = saved.as_ref().map_or_else(reactions::Reactions::default, |c| {
            reactions::Reactions::new(c.reactions_opened.clone(), c.reactions_last.clone())
        });
        let panel_width = saved
            .as_ref()
            .and_then(|c| c.panel_width)
            .map(|w| trial::kept_panel_width(f32::from(w)));
        let header = SessionHeader {
            roomy: !saved.as_ref().is_some_and(|c| c.session_header_hidden),
            small: false,
        };
        let (server, kept) = saved.map(|c| (c.server, c.sidebar)).unzip();
        let kept: config::Sidebar = kept.unwrap_or_default();
        let inputs = [
            cx.new(|cx| auth::server_field(server.as_deref(), cx)),
            cx.new(|cx| TextInput::new(false, &default_name(), "", cx).max_len(60).tab_stop()),
            cx.new(|cx| {
                TextInput::new(true, "", Placeholder::Text(composer::PROMPT_PLACEHOLDER), cx)
                    .prompt()
                    .tab_stop()
            }),
            cx.new(|cx| launch_field(FOLDER, cx)),
            cx.new(|cx| launch_field(LAUNCH_NAME, cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx).chat_name().tab_stop()),
            cx.new(|cx| TextInput::new(false, "", Placeholder::Text("app-palette-search"), cx).bare()),
            cx.new(|cx| launch_field(FOLDER_NAME, cx)),
            cx.new(|cx| launch_field(CLONE_REPO, cx)),
            cx.new(|cx| launch_field(CLONE_AS, cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx).max_len(worktree::MAX_NAME)),
            cx.new(|cx| settings::heading_field(Placeholder::Text("app-new-heading-name"), cx)),
            cx.new(|cx| settings::heading_field(Placeholder::Text("app-heading-name"), cx)),
            cx.new(|cx| TextInput::new(false, "", "feat/", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx).max_len(worktree::MAX_NAME)),
            cx.new(|cx| TextInput::new(false, "", Placeholder::Text("app-filter-conversations"), cx).tab_stop()),
            cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("app-search-settings"), cx)
                    .search()
                    .tab_stop()
            }),
            cx.new(|cx| TextInput::new(false, "", "", cx).max_chars(dialogs::session_fork::MAX_SESSION_NAME)),
            cx.new(|cx| TextInput::new(false, "", "", cx).max_len(worktree::MAX_NAME)),
            cx.new(|cx| TextInput::new(false, "", "", cx).palette_box()),
            cx.new(|cx| TextInput::new(false, "", Placeholder::Text("app-login-code"), cx).small_code()),
            cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("app-api-name"), cx)
                    .form()
                    .max_len(gasho_gpui::api_account::MAX_NAME)
            }),
            cx.new(dialogs::account_add::api_url_field),
            cx.new(|cx| {
                TextInput::new(false, "", "qwen3-coder-480b", cx)
                    .form()
                    .mono()
                    .max_len(gasho_gpui::api_account::MAX_MODEL)
            }),
            cx.new(|cx| TextInput::new(false, "", "200000", cx).form().mono()),
            cx.new(|cx| TextInput::new(false, "", "", cx).form().mono().right_room(36.)),
            cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("app-reaction-name"), cx)
                    .form()
                    .max_chars(reactions::MAX_NAME)
            }),
        ];
        let code = auth::code_input(window, cx);
        for (index, input) in inputs.iter().enumerate() {
            cx.subscribe_in(input, window, move |this, _, event, window, cx| {
                this.input_event(index, event, window, cx)
            })
            .detach();
        }
        let home_inputs = LAUNCH_FIELDS.map(|index| {
            let input = cx.new(|cx| launch_field(index, cx));
            cx.subscribe_in(&input, window, move |this, _, event, window, cx| {
                this.input_event(index, event, window, cx)
            })
            .detach();
            input
        });
        // gasho-web's `onBlur={commit}`: a heading's name is kept once its field is left.
        let heading_title = inputs[HEADING_TITLE].read(cx).focus_handle(cx);
        cx.on_blur(&heading_title, window, |this, _, cx| this.save_heading_title(cx))
            .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            this.window_activation_changed(window.is_window_active(), cx);
        })
        .detach();
        // A tab's bubble waits for the window to be seen (tab-question-bubble).
        #[cfg(feature = "canary")]
        cx.observe_window_visibility(window, Self::window_visibility_changed)
            .detach();
        cx.on_focus_lost(window, Self::focus_lost).detach();
        anim::read_reduced_motion(cx);
        // Closed while a file is not saved, the window asks first, as gasho-web's `beforeunload` has the browser ask.
        let root = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let Some(root) = root.upgrade() else {
                return true;
            };
            if !root.read(cx).unsaved_files(cx) {
                return true;
            }
            root.update(cx, |root, cx| {
                root.leave_unsaved(window, cx, |_, window, _| window.remove_window());
            });
            false
        });
        code.update(cx, |code, cx| code.focus(window, cx));
        cx.observe_self(Self::parts_changed).detach();
        let mut root = Self {
            agent: hub::agent(),
            #[cfg(not(target_family = "wasm"))]
            download_agent: hub::download_agent(),
            path,
            screen: Screen::Connecting,
            inputs,
            code: Some(code),
            home_inputs,
            focus: cx.focus_handle(),
            toolbar_focus: toolbar_keys::ToolbarFocus::new(cx),
            list_keys: toolbar_keys::ListKeys::default(),
            #[cfg(test)]
            plus_for_test: Vec::new(),
            sidebar: SidebarState::restore(&kept),
            lists: RefCell::new(None),
            palette: None,
            palette_query: String::new(),
            palette_scroll: palette::scroll(),
            palette_follow: false,
            palette_opener: None,
            dialog_opener: None,
            dialog_focus: dialogs::DialogFocus::default(),
            show_server: auth::asks_server(server.as_deref()),
            last_opened: HashMap::new(),
            selected: None,
            selected_tab: None,
            kept_sidebar: None,
            restoring: false,
            message: None,
            notice: None,
            task: None,
            retrying: None,
            working: None,
            working_tick: None,
            usage_tick: None,
            starting_tick: None,
            next_request: 0,
            next_media: 0,
            next_file_op: 0,
            images: vec![],
            header,
            popover: None,
            dismissed: None,
            slash_query: None,
            emoji_typed: None,
            emoji_found: Vec::new(),
            emoji_seen: (String::new(), false),
            drafts: HashMap::new(),
            kept_picks: HashMap::new(),
            sending_inputs: Vec::new(),
            unsent: HashMap::new(),
            written_on: None,
            pending_inputs: HashMap::new(),
            resends: HashMap::new(),
            prompt_histories: HashMap::new(),
            outside_dismissed,
            outside_notices: HashMap::new(),
            menu: None,
            menu_opener: None,
            menu_keys: false,
            panel: SidePanel::None,
            terminal: None,
            terminal_focus: cx.focus_handle(),
            #[cfg(feature = "canary")]
            browser: browser_panel::Browser::new(cx),
            #[cfg(feature = "canary")]
            html: reply_html::Html::new(cx),
            panel_focus: cx.focus_handle(),
            panel_width,
            background_open,
            panel_edge: resize_edge::Edge::default(),
            edge_focus: resize_edge::EdgeFocus::new(cx),
            auth_stops: tab_stops::Stops::default(),
            replace_moves: false,
            notifications: home::Notifications::new(cx),
            home_scroll: ScrollHandle::new(),
            drawn_page: None,
            home_tiles,
            tab_sort,
            graph: graph_panel::GraphPanel::new(!panel_flags.branches_folded),
            files: files_panel::Files::new(&panel_flags),
            devices: devices::Devices::new(),
            plugins: plugins::Plugins::new(cx),
            app_badge: AppBadge::default(),
            desktop: desktop_notices::os(cx),
            #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
            allow_notices: desktop_notices::page(),
            #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
            pressed_notification: None,
            settings,
            accounts: accounts::Accounts::default(),
            automations: automations::Automations::new(cx),
            reactions,
            chat_text_size,
            notify,
            ctrl_enter_send,
            #[cfg(feature = "canary")]
            picked_theme,
            #[cfg(feature = "canary")]
            language,
            window_active: window.is_window_active(),
            updates: app_update::Updates::of_this_build(back),
            parts: parts::Parts::new(cx),
        };
        #[cfg(feature = "canary")]
        {
            root.read_recent_pages();
            root.browser.posts_at_once(panel_flags.browser_post_now);
        }
        root.restore_sidebar(kept);
        #[cfg(target_family = "wasm")]
        on_web::follow(cx);
        root.connect(cx);
        root.watch_updates(cx);
        root
    }

    /// Takes back how the sidebar was left (`gpui.json`'s `sidebar`): its own state, and the sessions and the worktree
    /// open last.
    fn restore_sidebar(&mut self, kept: config::Sidebar) {
        self.kept_sidebar = Some(kept.clone());
        self.sidebar = SidebarState::restore(&kept);
        self.last_opened = kept.last_opened.into_iter().collect();
        self.selected = kept.selected;
        self.selected_tab = kept.selected_tab.filter(|_| trial::PLUGIN_TABS);
    }

    fn value(&self, index: usize, cx: &App) -> String {
        self.inputs[index].read(cx).text().trim().to_owned()
    }

    fn set_value(&self, index: usize, text: &str, cx: &mut Context<Self>) {
        self.inputs[index].update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Whether the IME is converting in one of the fields: what it holds is not the text to send yet.
    fn composing(&self, fields: &[usize], cx: &App) -> bool {
        fields.iter().any(|&i| self.inputs[i].read(cx).is_composing())
    }

    fn focus(&self, index: usize, cx: &App) -> FocusHandle {
        self.inputs[index].read(cx).focus_handle(cx)
    }

    /// The characters typed in the boxes of the registration code.
    fn code_value(&self, cx: &App) -> String {
        self.code.as_ref().map(|code| code.read(cx).code()).unwrap_or_default()
    }

    /// Whether the keys are in a box of the registration code, which the pairing screen shows.
    fn code_focused(&self, window: &Window, cx: &App) -> bool {
        matches!(self.screen, Screen::Pair)
            && self
                .code
                .as_ref()
                .is_some_and(|code| code.read(cx).is_focused(window, cx))
    }

    /// Gives the focus back to `opener` if the frame drawn last still showed it. Otherwise it goes where a screen change
    /// leaves it (the first field shown, or the window's keys, see `render`), as gasho-web leaves it to Radix once
    /// what had it has left the page.
    fn focus_back(&self, opener: &FocusHandle, window: &mut Window, cx: &mut App) {
        if self.focus.contains(opener, window) {
            focus_ring::focus_by_last_input(opener, window, cx);
        }
    }

    /// Runs `work` off the window's thread, then `done` with its result.
    fn run<T: Send + 'static, F: Future<Output = Result<T, Error>> + Send>(
        &mut self,
        cx: &mut Context<Self>,
        work: impl FnOnce(hub::Agent, PathBuf) -> F + Send + 'static,
        done: impl FnOnce(&mut Self, Result<T, Error>, &mut Context<Self>) + 'static,
    ) {
        if self.task.is_some() {
            return;
        }
        let agent = self.agent.clone();
        let path = self.path.clone();
        let work = cx
            .background_executor()
            .spawn(async move { work(agent, path.map_err(Error::Other)?).await });
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.task = None;
                done(this, result, cx);
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn connect(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Connecting;
        self.run(
            cx,
            |agent, path| async move { session::connect(&agent, &path).await },
            Self::connect_done,
        );
    }

    fn connect_done(&mut self, result: Result<Option<Connected>, Error>, cx: &mut Context<Self>) {
        self.retrying = None;
        match result {
            Ok(Some(connected)) => {
                self.connected(connected, cx);
                #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
                self.ask_to_allow_notices(cx);
            }
            Ok(None) => self.screen = Screen::Pair,
            Err(Error::Unauthorized) => {
                self.message = Some(Error::Unauthorized.to_string().into());
                self.screen = Screen::Pair;
            }
            Err(e) => {
                // The screen's heading says that nothing answers.
                self.message = (e != Error::Unreachable).then(|| e.to_string().into());
                self.screen = Screen::Retry;
                self.retry_later(self.value(URL, cx), reconnect::RETRY_EVERY, cx);
            }
        }
    }

    /// Connects again with the saved token, at the URL in the form.
    fn retry(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        if self.composing(&[URL], cx) {
            return;
        }
        let url = self.value(URL, cx);
        self.retrying = None;
        self.message = None;
        self.screen = Screen::Connecting;
        self.run(
            cx,
            move |agent, path| async move { session::reconnect(&agent, &path, &url).await },
            Self::connect_done,
        );
    }

    fn back_to_pair(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.retrying = None;
        self.message = None;
        self.screen = Screen::Pair;
        cx.notify();
    }

    fn pair(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        if self.composing(&[URL, NAME], cx) {
            return;
        }
        // gasho-web's 「登録する」 is not pressed until every box and the name are filled.
        if !self.pair_ready(cx) {
            return;
        }
        let [url, name] = [URL, NAME].map(|i| self.value(i, cx));
        let code = auth::dashed(&self.code_value(cx));
        self.message = None;
        let by_touch = touch::on();
        self.run(
            cx,
            move |agent, path| async move {
                let paired = session::pair(&agent, &path, &url, &name, &code).await;
                if by_touch && matches!(paired, Err(Error::Other(_))) && hub::shuts_out(&agent, &url).await {
                    return Err(Error::Other(i18n::text(auth::SHUT_OUT).into()));
                }
                paired
            },
            |this, result, cx| match result {
                Ok(connected) => {
                    if let Some(code) = &this.code {
                        code.update(cx, |code, cx| code.set_value("", cx));
                    }
                    this.connected(connected, cx);
                }
                Err(e) => {
                    this.message = Some(e.to_string().into());
                    // The server may be the one wrong, unless it answered: its URL is shown to check.
                    this.show_server |= !matches!(e, Error::Refused(_));
                }
            },
        );
    }

    /// Whether every box of the code and the name are filled, for 「登録する」.
    fn pair_ready(&self, cx: &App) -> bool {
        self.code_value(cx).len() == CODE_GROUPS.iter().sum::<usize>()
            && !self.value(NAME, cx).is_empty()
            // A device used by touch starts with no server ([`auth::server_field`]).
            && !(touch::on() && self.value(URL, cx).is_empty())
    }

    /// Opens the server's URL on the pairing form, to change it.
    fn show_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_server = true;
        window.focus(&self.focus(URL, cx), cx);
        cx.notify();
    }

    /// Signs this device out, revoking its registration. `in_dialog`: from the dialog that revokes it, which keeps why
    /// it could not.
    fn logout(&mut self, in_dialog: bool, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.message = None;
        // The connection is closed before the token is revoked, off the window's thread: else gasho-hub could take
        // the logout first and cut the connection with 4401.
        let mut client = None;
        if let Screen::Connected(live) = &mut self.screen {
            client = live.ws.take().map(|(client, _events)| client);
            live.link = Link::Stopped;
        }
        let logout = move |agent: hub::Agent, path: PathBuf| async move {
            if let Some(client) = client {
                client.join();
            }
            session::logout(&agent, &path).await
        };
        self.panel_connection_lost(cx);
        self.settings.connection_lost();
        self.accounts.connection_lost();
        self.automations.connection_lost();
        self.reactions_connection_lost();
        self.sidebar.placing.clear();
        self.run(cx, logout, move |this, result, cx| match result {
            Ok(()) => {
                this.palette = None;
                this.notice = None;
                this.forget_written(cx);
                this.outside_notices.clear();
                this.close_panel(cx);
                this.panel_file_logout(cx);
                this.devices_reset();
                this.plugins_reset(cx);
                this.accounts = accounts::Accounts::default();
                this.screen = Screen::Pair;
            }
            Err(e) => {
                match this.device_dialog().filter(|_| in_dialog) {
                    Some(dialog) => {
                        dialog.busy = false;
                        dialog.error = Some(e.to_string().into());
                    }
                    None => {
                        let error = ("error", e.to_string().into());
                        this.notice = Some(i18n::text_with("app-log-out-failed", [error]).into());
                    }
                }
                this.open_ws(cx);
            }
        });
    }

    fn connected(&mut self, connected: Connected, cx: &mut Context<Self>) {
        self.written_belongs_to(&connected.server, cx);
        self.set_value(URL, &connected.server, cx);
        self.devices_reset();
        self.plugins_reset(cx);
        self.settings.reset();
        self.accounts = accounts::Accounts::default();
        self.message = None;
        self.screen = Screen::Connected(Box::new(Live {
            connected,
            link: Link::Stopped,
            machines: Machines::default(),
            reaction_records: reactions::Records::default(),
            senju: screens::SenjuOps::default(),
            route: Route::Home,
            #[cfg(feature = "just-chat")]
            chat: just_chat::ChatPage::default(),
            ws: None,
            detail: None,
            worktree_history: History::default(),
            trail: trail::Trail::default(),
            launcher: None,
            home_kept: None,
            launch_left: Vec::new(),
            #[cfg(feature = "canary")]
            handoffs_left: Vec::new(),
            removing: Vec::new(),
            remove_in_turn: dialogs::RemoveInTurn::default(),
            tab_launch: None,
            starting: HashMap::new(),
            heading_launch: None,
            tab_launch_error: None,
            protocol: None,
            list_unread: false,
            app_update: false,
            unreadable: HashSet::new(),
            dialog: None,
            cloneable: Cloneable::default(),
            hidden: HiddenTranscripts::default(),
            watching: Watching::default(),
            at_work: reactions::AtWork::default(),
            #[cfg(feature = "canary")]
            question_bubbles: QuestionBubbles::default(),
            plugin_views: trial::PluginViews::default(),
            subtasks: trial::Subtasks::default(),
        }));
        self.restoring = true;
        self.open_ws(cx);
    }

    /// Opens `/ws/client` for the connected screen, its events taken to [`Self::ws_event`].
    fn open_ws(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let (tx, rx) = async_channel::unbounded();
        let client = ws::Client::start_checked(
            &live.connected.server,
            &live.connected.device,
            ws::Options::default(),
            self.agent.clone(),
            move |event| {
                tx.try_send(event).ok();
            },
        );
        let client = match client {
            Ok(client) => client,
            Err(e) => {
                live.link = Link::Reconnecting;
                self.notice = Some(e.to_string().into());
                return;
            }
        };
        let task = cx.spawn(async move |this, cx| {
            while let Ok(event) = rx.recv().await {
                // Those that came meanwhile are taken with it, so that what they leave to do is done once.
                let queued = rx.len();
                let events = std::iter::once(event).chain((0..queued).filter_map(|_| rx.try_recv().ok()));
                if this.update(cx, |this, cx| this.ws_events(events, cx)).is_err() {
                    return;
                }
            }
        });
        live.link = Link::Connecting;
        live.ws = Some((client, task));
    }

    #[cfg(all(test, target_os = "linux"))]
    fn ws_event(&mut self, event: ws::Event, cx: &mut Context<Self>) {
        self.ws_events(vec![event], cx);
    }

    /// Takes the events in order, then does once what they leave to do: what follows the messages of gasho-hub, after
    /// each run of them, and what follows any event, after the last.
    fn ws_events(&mut self, events: impl IntoIterator<Item = ws::Event>, cx: &mut Context<Self>) {
        let mut after = AfterEvents::default();
        for event in events {
            if !matches!(event, ws::Event::Message(_)) {
                self.after_messages(&mut after, cx);
            }
            self.take_event(event, &mut after, cx);
        }
        self.after_messages(&mut after, cx);
        if !after.any {
            return;
        }
        if after.plugins_changed {
            self.apply_theme(cx);
            self.plugin_fields(cx);
        }
        if after.plugins_changed || after.machines_changed {
            trial::plugin_views_changed(self, cx);
        }
        if after.machines_changed {
            #[cfg(feature = "canary")]
            if let Screen::Connected(live) = &mut self.screen {
                live.question_bubbles.follow(&live.machines);
            }
            self.remember_worktrees();
            self.forget_stop_said();
            self.settle_picks();
            self.account_add_changed(cx);
            // Unknown until the first snapshot: the badge is left as it was (gasho-web's `watchBadge`).
            if let Screen::Connected(live) = &self.screen
                && live.machines.received
            {
                self.app_badge
                    .show(gasho_gpui::dashboard::waiting_count(&live.machines.list), cx);
            }
        }
        #[cfg(feature = "just-chat")]
        self.chat_sync(cx);
        if after.restore {
            self.restore_selected(cx);
        }
        #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
        self.open_pressed_notification(cx);
        // A session has come to the worktree open without one (started elsewhere): it opens, as on gasho-web.
        if let Screen::Connected(live) = &self.screen
            && live.launcher.is_none()
            && let Route::Worktree { machine, path } = &live.route
        {
            let key = worktree::key(machine, path);
            if live
                .machines
                .list
                .worktrees()
                .iter()
                .any(|e| e.key == key && !e.sessions.is_empty())
            {
                self.replacing(cx, |this, cx| this.open_worktree(&key, cx));
            }
        }
        self.leave_closed_session(cx);
        if after.sync_notification_reads && !after.restore {
            self.mark_open_session_read(cx);
        }
        cx.notify();
    }

    /// What the messages taken since the last event of another kind leave to do on the open session and the terminal.
    fn after_messages(&mut self, after: &mut AfterEvents, cx: &mut Context<Self>) {
        let Some(media_was) = after.media_was.take() else {
            return;
        };
        self.sync_forms(cx);
        let media_now = match &self.screen {
            Screen::Connected(live) => MediaState::of(live),
            _ => MediaState::default(),
        };
        let asked = std::mem::take(&mut after.media);
        if media_now.online && !media_was.online {
            self.read_failed_media_again(cx);
        } else if asked || media_now != media_was {
            self.fetch_media(cx);
        }
        self.sync_terminal(cx);
        #[cfg(feature = "canary")]
        self.sync_browser(cx);
    }

    /// The open session's page goes with the session closed (removed).
    fn leave_closed_session(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && matches!(live.route, Route::Session { .. })
            && live.detail.is_none()
        {
            live.route = Route::Home;
            self.close_panel(cx);
        }
    }

    fn take_event(&mut self, event: ws::Event, after: &mut AfterEvents, cx: &mut Context<Self>) {
        if matches!(event, ws::Event::Connected | ws::Event::Reconnecting { .. }) {
            self.answers_lost(after, cx);
        }
        if let ws::Event::Message(message) = &event
            && (trial::plugin_talk_message(self, message, cx) || trial::subtask_message(self, message, cx))
        {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        match event {
            ws::Event::Connecting => live.link = Link::Connecting,
            ws::Event::Connected => {
                live.link = Link::Online;
                live.unreadable.clear();
                live.connection_lost();
                // Before the open transcript is asked for (with the snapshot): gasho-hub takes them in order.
                live.send(&ClientToHub::Features {
                    features: FEATURES.to_vec(),
                })
                .ok();
                // As gasho-web: connecting again with the plugins screen open reads a catalog older than 10 minutes.
                if live.route == Route::Plugins {
                    live.send(&ClientToHub::PluginCatalogGet { refresh: false }).ok();
                }
                live.watching.forget();
                live.at_work.forget();
                live.sync_watch();
                self.remove_in_turn_lost();
                #[cfg(feature = "canary")]
                self.add_repo_lost();
                self.clear_inflight_inputs();
                self.resends_lost(cx);
                trial::plugin_views_connected(self, cx);
                self.read_failed_media_again(cx);
                // gasho-web's `SessionHistory`: the past conversations open are read again as the connection comes back.
                if self.popover == Some(Popover::History) {
                    self.read_tab_history(cx);
                }
            }
            ws::Event::Reconnecting { .. } => {
                live.link = Link::Reconnecting;
                live.list_unread = false;
                live.senju.connection_lost();
                live.connection_lost();
                self.remove_in_turn_lost();
                #[cfg(feature = "canary")]
                self.add_repo_lost();
                self.clear_inflight_inputs();
                self.resends_lost(cx);
                trial::plugin_views_lost(self, cx);
                self.panel_connection_lost(cx);
                self.devices.connection_lost();
                self.plugins.connection_lost();
                self.settings.connection_lost();
                self.accounts.connection_lost();
                self.automations.connection_lost();
                self.reactions_connection_lost();
                #[cfg(feature = "just-chat")]
                self.chat_disconnected(cx);
            }
            ws::Event::Message(message) => {
                // The plugins' views' trees and answers, and the answers to their app parts' calls.
                if matches!(
                    message,
                    HubToClient::PluginViewTree { .. }
                        | HubToClient::PluginViewResult { .. }
                        | HubToClient::PluginViewInvalidate { .. }
                        | HubToClient::PluginViewScreen { .. }
                        | HubToClient::PluginViewRefresh { .. }
                ) {
                    trial::plugin_view_message(self, &message, cx);
                    return;
                }
                if live.plugin_views.answer(&message) {
                    return;
                }
                if matches!(
                    message,
                    HubToClient::GitGraph { .. } | HubToClient::Dir { .. } | HubToClient::File { .. }
                ) {
                    self.reply_file_received(&message, cx);
                    self.panel_message(message, cx);
                    return;
                }
                if matches!(
                    message,
                    HubToClient::TerminalOpened { .. }
                        | HubToClient::TerminalOutput { .. }
                        | HubToClient::TerminalExit { .. }
                ) {
                    self.terminal_message(message, cx);
                    return;
                }
                #[cfg(feature = "canary")]
                if message.is_browser() {
                    self.browser_message(message, cx);
                    return;
                }
                #[cfg(feature = "canary")]
                if message.is_html() {
                    self.html_message(message, cx);
                    return;
                }
                after.media_was.get_or_insert_with(|| MediaState::of(live));
                let snapshot = matches!(message, HubToClient::Snapshot { .. });
                #[cfg(feature = "just-chat")]
                let chat_answer = live.chat.hub_message(&message, snapshot);
                let restore = snapshot && std::mem::take(&mut self.restoring);
                after.restore |= restore;
                let machines_changed = matches!(
                    message,
                    HubToClient::Snapshot { .. } | HubToClient::Machine { .. } | HubToClient::MachineRemoved { .. }
                );
                after.sync_notification_reads |= machines_changed
                    || matches!(
                        message,
                        HubToClient::MachineSessions { .. } | HubToClient::Notification { .. }
                    );
                after.media |= matches!(
                    message,
                    HubToClient::TranscriptPage { .. } | HubToClient::TranscriptAppend { .. }
                );
                let check_panel_connection = machines_changed && self.panel != SidePanel::None;
                let panel_was_connected = check_panel_connection && live.panel_machine_connected();
                let encodings_were_taken = check_panel_connection && trial::file_encodings_taken(live);
                let device_count = live.machines.list.len();
                // A notification gasho-hub sends again is not news.
                if let HubToClient::Notification { notification } = &message
                    && !live.machines.notifications.iter().any(|n| n.id == notification.id)
                    && live.machines.notification_is_listed(notification)
                    && notify::should_show(
                        &self.notify,
                        notification,
                        desktop_notices::in_front(desktop_notices::ON_WEB, self.window_active, cx),
                    )
                {
                    Self::show_notification(&self.desktop, notification, &live.machines, cx);
                }
                let known = desktop_notices::known_before(&message, &live.machines);
                after.plugins_changed |= matches!(message, HubToClient::Plugins { .. } | HubToClient::Snapshot { .. });
                // What the machines did not take: of the open session, and the answers.
                let version = live.machines.list.version();
                let message = live.machines.apply(message);
                if let Some(known) = known {
                    let in_front = desktop_notices::in_front(desktop_notices::ON_WEB, self.window_active, cx);
                    Self::show_missed(&self.desktop, &self.notify, &known, &live.machines, in_front, cx);
                }
                after.machines_changed |= live.machines.list.version() != version;
                // A Reaction's run, as it starts and as it ends: kept while the Reactions are shown, else left as the
                // 「自動処理」 screen reads its records itself (4rtofl/Gasho.Epic#823).
                if let Some(HubToClient::AutomationRun { machine, run }) = &message
                    && reactions::shown(live)
                {
                    live.reaction_records.told(machine, (**run).clone());
                }
                if machines_changed {
                    let unified = gasho_gpui::trial::UNIFIED_ACCOUNTS;
                    self.accounts.sync(&live.machines.list, unified);
                    if let Some(dialogs::Dialog::AccountAdd(d)) = &mut live.dialog {
                        d.sync(&live.machines.list);
                    }
                }
                // The accounts open read their usage again as they change.
                if machines_changed && self.accounts.usage_to_read(&live.machines) {
                    live.read_account_usage(None);
                }
                if machines_changed {
                    live.forget_listed_starting();
                }
                if let Some(HubToClient::CommandResult {
                    machine,
                    request_id,
                    result,
                }) = &message
                {
                    self.accounts.result(&live.machines.list, machine, request_id, result);
                    self.automations.result(machine, request_id, result);
                    live.remember_starting(machine, result, cx.background_executor().now());
                }
                for machine in live.machines.take_stale() {
                    live.send(&ClientToHub::MachineGet { machine }).ok();
                }
                let reload_devices =
                    matches!(live.route, Route::Devices) && (snapshot || device_count != live.machines.list.len());
                let panel_connected = check_panel_connection && live.panel_machine_connected();
                let encodings_told = panel_connected && !encodings_were_taken && trial::file_encodings_taken(live);
                if machines_changed && self.menu.as_ref().is_some_and(|open| !open.menu.target_exists(live)) {
                    self.menu = None;
                }
                let answered = match &message {
                    Some(
                        HubToClient::CommandResult { request_id, result, .. }
                        | HubToClient::ServerResult { request_id, result }
                        | HubToClient::PluginResult { request_id, result },
                    ) => Some((request_id.clone(), result.clone())),
                    _ => None,
                };
                // A year of tokens per day for the home's heatmap, again on each connection.
                if snapshot {
                    live.list_unread = false;
                    live.send(&ClientToHub::TokenDaysGet).ok();
                }
                let open = match (&message, &mut live.launcher) {
                    (Some(HubToClient::CommandResult { request_id, result, .. }), Some(launcher)) => {
                        launcher.result(request_id, result)
                    }
                    _ => None,
                };
                // A removal answered: the session's draft goes, and the page that shows it goes to the tab after it. One
                // a tab's "×" removed at once that failed is told at the top of the screen.
                let mut remove_failed = None;
                let mut removed_session = None;
                let mut leave_to = None;
                if let Some(HubToClient::CommandResult { request_id, result, .. }) = &message {
                    match live.removal_answered(request_id, result) {
                        Some(dialogs::RemovalAnswer::Removed { key, after }) => {
                            removed_session = Some(key);
                            leave_to = after;
                        }
                        Some(dialogs::RemovalAnswer::Failed(notice)) => remove_failed = notice,
                        None => {}
                    }
                }
                // A session the tabs' "+" started opens, while the page it was begun on shows; a folder it asks to trust
                // is left to the launcher.
                let mut tab_launched = None;
                if let Some(HubToClient::CommandResult { request_id, result, .. }) = &message
                    && let Some(launch) = live.tab_launch.take_if(|l| l.request_id == *request_id)
                    && launch.page == live.route
                {
                    tab_launched = Some((launch, result.clone()));
                }
                let heading_launched = match &message {
                    Some(HubToClient::CommandResult { request_id, result, .. })
                        if live.heading_launch.as_ref().is_some_and(|l| l.answers(request_id)) =>
                    {
                        Some((request_id.clone(), result.clone()))
                    }
                    _ => None,
                };
                let resent = message.as_ref().map(|m| live.resent_images(m)).unwrap_or_default();
                let taken = match &message {
                    Some(HubToClient::CommandResult { request_id, result, .. }) if result.ok => {
                        Some(request_id.clone())
                    }
                    _ => None,
                };
                if snapshot {
                    live.snapshot_for_detail();
                }
                let transcript_changed = message.is_some_and(|m| live.message_for_detail(m));
                if let Some(request_id) = taken
                    && live.detail.as_ref().is_some_and(|d| {
                        (d.answers.values()).any(|a| matches!(a, Answer::Sent { request_id: r } if *r == request_id))
                    })
                {
                    Self::forget_answered(request_id, cx);
                }
                live.follow_open_session();
                let leave_to = leave_to.or_else(|| live.route_from_removed());
                live.sync_watch();
                let open_next = live.detail.as_mut().and_then(|d| d.open_next.take());
                if let Some(route) = leave_to {
                    live.hand_tab_launch(&route);
                    self.replacing(cx, |this, cx| this.go(route, cx));
                }
                if after.machines_changed {
                    self.follow_cleared(cx);
                }
                // The runs are read again as an automation runs, or a working server comes or goes.
                if after.machines_changed {
                    self.sync_automation_runs(cx);
                    self.sync_reactions(cx);
                }
                if let Some(key) = removed_session {
                    self.drafts.remove(&key);
                    self.kept_picks.remove(&key);
                    self.pending_inputs.remove(&key);
                    self.sending_inputs.retain(|s| s.key != key);
                    self.unsent.remove(&key);
                    self.prompt_histories.remove(&key);
                    #[cfg(feature = "canary")]
                    self.forget_comments(&key);
                }
                if transcript_changed {
                    self.settle_open_pending();
                    self.show_asked_post(cx);
                }
                if self.sync_pending_for_machines() {
                    self.schedule_pending_cleanup(cx);
                }
                #[cfg(feature = "canary")]
                self.show_settled_comments(cx);
                if panel_was_connected && !panel_connected {
                    // The panel says the working server is offline, as gasho-web's, without an error of its own.
                    self.stop_panel_loads();
                }
                if let Some(error) = remove_failed {
                    self.notice = Some(error);
                }
                if let Some((machine, session_id)) = open_next {
                    self.open_session(&machine, &session_id, cx);
                }
                if let Some((request_id, result)) = heading_launched {
                    self.heading_launched(&request_id, &result, cx);
                }
                if let Some((tab, result)) = tab_launched {
                    match (&result.session_id, result.ok) {
                        // Started without a default its agent does not offer: said at the top of the session it goes to.
                        (Some(session_id), true) => {
                            self.open_session(&tab.launch.machine, session_id, cx);
                            if let Some(warning) = result.warning.clone() {
                                self.notice = Some(warning.into());
                            }
                        }
                        // Claude Code asks whether to trust the folder: the launcher asks it, with what Claude Code
                        // warned of, and 「信頼して起動する」 there starts the same session (gasho-web's `onAskTrust`).
                        _ if result.needs_trust => {
                            self.open_failed_launch(tab.launch, None, result.trust_warnings.clone(), cx)
                        }
                        (_, true) => {}
                        (_, false) => {
                            let why = (result.error.clone()).unwrap_or_else(|| i18n::text("app-not-launched").into());
                            if tab.handed {
                                let said = i18n::text_with(
                                    "app-not-launched-in",
                                    [("worktree", tab.title.as_str().into()), ("why", why.into())],
                                );
                                self.notice = Some(said.into());
                            } else if let Screen::Connected(live) = &mut self.screen {
                                live.tab_launch_error = Some(why.into());
                            }
                        }
                    }
                }
                if let Some((machine, session_id)) = open {
                    self.open_session(&machine, &session_id, cx);
                }
                if !resent.is_empty() {
                    after.media = true;
                    if let Some(detail) = self.detail_mut() {
                        for path in resent {
                            detail.media.make_mut().remove(&path);
                        }
                    }
                }
                if let Some((request_id, result)) = answered {
                    #[cfg(feature = "canary")]
                    {
                        self.scheduled_result(&request_id, &result, cx);
                        self.handoff_result(&request_id, &result, cx);
                        self.add_repo_result(&request_id, &result, cx);
                    }
                    self.handle_input_result(&request_id, &result, cx);
                    self.resend_result(&request_id, &result, cx);
                    self.tool_result(&request_id, &result, cx);
                    self.left_launcher_result(&request_id, &result, cx);
                    self.dialog_result(&request_id, &result, cx);
                    self.remove_in_turn_result(&request_id, &result, cx);
                    self.senju_result(&request_id, &result, cx);
                    self.clone_palette_result(&request_id, &result, cx);
                    self.github_refs_result(&request_id, &result, cx);
                    self.panel_file_result(&request_id, &result, cx);
                    self.devices_result(&request_id, &result, cx);
                    self.plugins_result(&request_id, &result, cx);
                    self.settings_result(&request_id, &result, cx);
                    self.place_result(&request_id, &result, cx);
                    self.worktree_history_result(&request_id, &result, cx);
                    self.reactions_result(&request_id, &result, cx);
                    self.pin_result(&request_id, &result, cx);
                    #[cfg(feature = "just-chat")]
                    self.chat_command_result(&request_id, &result, cx);
                }
                #[cfg(feature = "just-chat")]
                if let Some((id, result)) = chat_answer {
                    self.chat_plugin_result(&id, result, cx);
                }
                self.update_all_step(cx);
                if snapshot {
                    self.terminal_snapshot(cx);
                }
                if reload_devices {
                    self.devices_reload(cx);
                }
                if panel_connected && (snapshot || !panel_was_connected) && !trial::file_encodings_awaited(self) {
                    trial::panel_file_read_again(self);
                    self.reload_panel(cx);
                } else if encodings_told {
                    trial::file_encodings_told(self, cx);
                }
            }
            ws::Event::Unauthorized => {
                self.message = Some(Error::Unauthorized.to_string().into());
                self.settings.connection_lost();
                self.sidebar.placing.clear();
                self.palette = None;
                self.notice = None;
                self.keep_written(cx);
                self.outside_notices.clear();
                self.close_panel(cx);
                self.panel_file_logout(cx);
                self.devices_reset();
                self.plugins_reset(cx);
                self.accounts = accounts::Accounts::default();
                self.screen = Screen::Pair;
            }
            ws::Event::Protocol(mismatch) => live.protocol = mismatch,
            ws::Event::Unreadable(unreadable) => {
                live.list_unread |= unreadable.is_snapshot();
                if live.unreadable.insert(unreadable.clone()) {
                    eprintln!("{unreadable}");
                }
            }
        }
        after.any = true;
        self.leave_closed_session(cx);
    }

    /// The fields the screen shows, in Tab order.
    fn visible_fields(&self, cx: &App) -> &'static [usize] {
        match &self.screen {
            _ if self.palette.is_some() => &[PALETTE],
            Screen::Pair if self.show_server => &[NAME, URL],
            Screen::Pair => &[NAME],
            Screen::Retry => &[URL],
            Screen::Connected(live) => {
                if let Some(dialog) = &live.dialog {
                    return dialog.visible_fields();
                }
                // The home's form may be written in the screen behind them.
                if trial::settings_modal_open(self) && !self.dialog_open() {
                    return self.settings_fields(live);
                }
                if let Some(launcher) = &live.launcher {
                    return launcher::visible_fields(live, launcher, &self.inputs, cx);
                }
                #[cfg(feature = "just-chat")]
                if live.route == Route::JustChat {
                    // The name being changed too, unlike under an image, gives the keys to the Viewer.
                    if live.detail.as_ref().is_some_and(trial::viewing_file) {
                        return &[];
                    }
                    let input =
                        live.chat.conversation_visible(live) && live.detail.as_ref().is_some_and(|d| !d.viewing());
                    return match (live.chat.editing, input) {
                        (true, true) => &[RENAME, INPUT],
                        (true, false) => &[RENAME],
                        (false, true) => &[INPUT],
                        (false, false) => &[],
                    };
                }
                if matches!(live.route, Route::Settings) {
                    return self.settings_fields(live);
                }
                let listing = self.turn_list_open();
                match &live.detail {
                    Some(detail) if detail.viewing() => &[],
                    // The conversation is hidden behind the panel that takes its place.
                    Some(_) if self.panel_alone() => &[],
                    Some(_) if live.open_session().is_some_and(|(_, s)| s.managed) => {
                        if listing {
                            &[PAGE_QUERY, INPUT]
                        } else {
                            &[INPUT]
                        }
                    }
                    Some(_) if listing => &[PAGE_QUERY],
                    _ => &[],
                }
            }
            Screen::Connecting => &[],
        }
    }

    /// The text fields of the permission forms of the conversations on the screen, including plan feedback.
    fn form_fields(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        let under_none =
            self.palette.is_none() && !self.modal_open() && !self.detail_ref().is_some_and(Detail::viewing);
        self.details()
            .filter(move |_| under_none)
            .flat_map(|d| d.forms.iter().flat_map(|f| f.fields.iter()))
    }

    /// The step of an activity of the conversation that has the focus, or the figure of a reply with the control that
    /// has it: egpui's, which take it themselves, found by the step's mark inside it or the figure around it. The
    /// window's own focus, around them all, is none.
    fn marked_focused(&self, detail: &Detail, window: &Window, cx: &App) -> Option<tab_stops::Stop> {
        let focused = window.focused(cx).filter(|focused| *focused != self.focus)?;
        (detail.marks.marked_inside(&focused, window)).or_else(|| detail.figures.holding(&focused, window))
    }

    /// Brings the control that has the focus into view, as a browser does as Tab brings it there: one of the sidebar in
    /// it, one of the tabs' row across it, one of the files in their list, and, of the open session's screen, one of the
    /// conversation in it, one over the message box in the list it is in, one of a card of questions in its list of
    /// questions and in the list of the cards.
    fn reveal_focused(&self, window: &Window, cx: &App) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        self.sidebar.reveal_focused(window, cx);
        trial::reveal_in_plugin_views(self, window, cx);
        if let Some(stop) = self.tab_sort.stops.focused_stop(window)
            && let Some(tabs) = stop
                .within
                .first()
                .filter(|_| matches!(live.route, Route::Session { .. }))
        {
            tab_stops::reveal_across(stop.bounds(), tabs);
        }
        if let Some(stop) = self.files.stops.focused_stop(window) {
            tab_stops::reveal(stop.bounds(), &stop.within);
        }
        let page = self.chat_stops().unwrap_or(&self.automations.stops);
        if let Some(stop) = page.focused_stop(window) {
            tab_stops::reveal(stop.bounds(), &stop.within);
        }
        if let Some(detail) = &live.detail {
            let scroll = if live.shown_turns().is_some() {
                &detail.paging.scroll
            } else {
                &detail.scroll
            };
            self.reveal_in_conversation(detail, scroll, window, cx);
        }
        if let Some(detail) = trial::beside(&live.subtasks) {
            self.reveal_in_conversation(detail, &detail.scroll, window, cx);
        }
    }

    /// As [`Self::reveal_focused`], a control of the conversation `detail`, which `scroll` scrolls, or of what is asked
    /// in it.
    fn reveal_in_conversation(&self, detail: &Detail, scroll: &ScrollHandle, window: &Window, cx: &App) {
        let stop = (detail.stops.focused_stop(window)).or_else(|| self.marked_focused(detail, window, cx));
        if let Some(stop) = stop {
            tab_stops::reveal(stop.bounds(), [scroll]);
        } else if let Some(stop) = detail.over.focused_stop(window) {
            tab_stops::reveal(stop.bounds(), &stop.within);
        } else if let Some((focus, inner)) = detail.focused_question(window) {
            tab_stops::reveal(
                focus.layout.bounds(),
                inner.into_iter().chain([&detail.permission_scroll]),
            );
        }
    }

    /// What the field of a card typed in on a device used by touch scrolls in, the innermost first: a question's is in
    /// the list of the questions, in that of the cards.
    fn card_typed_in(&self, window: &Window, cx: &App) -> Option<Vec<&ScrollHandle>> {
        let (detail, form) = self.details().find_map(|detail| {
            let mut forms = detail.forms.iter();
            let form = forms.find(|form| form.fields.iter().any(|field| field.read(cx).typed_in(window)))?;
            Some((detail, form))
        })?;
        let questions = form.question.as_ref().map(|controls| &controls.scroll);
        Some(questions.into_iter().chain([&detail.permission_scroll]).collect())
    }

    fn input_event(&mut self, index: usize, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.visible_fields(cx);
        let Some(at) = visible.iter().position(|&i| i == index) else {
            return;
        };
        match event {
            InputEvent::Submit => self.submit(index, window, cx),
            InputEvent::Nav(nav) if self.emoji_matches().is_some() => self.emoji_nav(*nav, cx),
            InputEvent::Nav(nav) => self.slash_key(*nav, window, cx),
            InputEvent::History(nav) if index == INPUT => self.recall_history(*nav, cx),
            InputEvent::History(_) => {}
            InputEvent::Edited if index == INPUT => {
                self.history_edited();
                self.box_rewritten(cx);
                self.back_in_box(cx);
            }
            InputEvent::Edited if index == DEVICE_NAME => self.device_name_edited(cx),
            InputEvent::Edited if index == SESSION_NAME => self.session_name_edited(cx),
            InputEvent::Edited if index == WORKTREE_NAME => self.worktree_name_edited(cx),
            // The glyph follows the name written.
            InputEvent::Edited if index == REACTION_NAME => self.reaction_name_edited(cx),
            InputEvent::Edited if matches!(index, NAMES_SEARCH | NAMES_REPLACE) => self.names_edited(cx),
            InputEvent::Edited if matches!(index, PAGE_QUERY | SETTINGS_QUERY) => cx.notify(),
            // A code typed: the page was gone to (gasho-web's `setOpened(true)`).
            InputEvent::Edited if index == ACCOUNT_CODE => self.account_add_opened(cx),
            // The context takes digits alone (`replace(/\D/g, "")`).
            InputEvent::Edited if index == API_TOKENS => {
                let text = self.value(API_TOKENS, cx);
                if text.chars().any(|c| !c.is_ascii_digit()) {
                    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                    self.set_value(API_TOKENS, &digits, cx);
                }
                cx.notify();
            }
            InputEvent::Edited if matches!(index, API_NAME | API_URL | API_MODEL | API_KEY) => cx.notify(),
            // A folder typed anew: Claude Code's question for the one before goes (gasho-web's `setTrustAsk(undefined)`).
            InputEvent::Edited if index == FOLDER => self.folder_typed(cx),
            InputEvent::Edited => {}
            InputEvent::PasteImages(images) if index == INPUT => self.paste_images(images.take(), cx),
            InputEvent::PasteImages(_) => {}
            InputEvent::PastePaths(paths) if index == INPUT => self.drop_paths(paths.take(), cx),
            InputEvent::PastePaths(_) | InputEvent::Blur => {}
            InputEvent::Tab { back } => {
                if self.tab_dialog(*back, window, cx)
                    || self.tab_held(*back, window, cx)
                    || trial::tab_plugin_views(self, *back, window, cx)
                    || trial::tab_settings_modal(self, *back, window, cx)
                    || (self.sidebar.drawer && trial::tab_item_tiles(self, *back, window, cx))
                {
                    return;
                }
                // Through the open session's screen or the Chat page, as a browser's Tab goes through its page.
                if matches!(index, INPUT | PAGE_QUERY | RENAME) && self.tab_session(*back, window, cx) {
                    return;
                }
                // From the message box, to the buttons under it (gasho-web's order).
                if index == INPUT && !*back && self.tab_into_toolbar(window, cx) {
                    return;
                }
                // Among the controls of the settings screen, and of those before the connection, as a browser's.
                if matches!(index, SETTINGS_QUERY | HEADING_NEW | HEADING_TITLE)
                    || matches!(self.screen, Screen::Pair | Screen::Retry)
                {
                    if *back {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    focus_ring::moved_by_key(window, cx);
                    self.write_heading_tabbed(window, cx);
                    return;
                }
                // Past the last field, or back from the first, through the sidebar's tiles, where it has them.
                let edge = if *back { at == 0 } else { at + 1 == visible.len() };
                if edge && trial::tab_item_tiles(self, *back, window, cx) {
                    return;
                }
                let next = if *back {
                    (at + visible.len() - 1) % visible.len()
                } else {
                    (at + 1) % visible.len()
                };
                window.focus(&self.focus(visible[next], cx), cx);
            }
        }
    }

    /// Tab from the last button under the message box: to the field after the box, as Tab from the box went.
    fn tab_past_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let visible = self.visible_fields(cx);
        let Some(at) = visible.iter().position(|&i| i == INPUT) else {
            window.focus(&self.focus(INPUT, cx), cx);
            return;
        };
        if at + 1 == visible.len() && trial::tab_item_tiles(self, false, window, cx) {
            return;
        }
        window.focus(&self.focus(visible[(at + 1) % visible.len()], cx), cx);
    }

    fn submit(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        match self.screen {
            Screen::Pair => self.pair(cx),
            Screen::Retry => self.retry(cx),
            Screen::Connected(_) => match index {
                PALETTE => {
                    if let Some(row) = self.palette {
                        self.run_palette_row(row, window, cx);
                    }
                }
                FOLDER | LAUNCH_NAME => self.launch(cx),
                FOLDER_NAME => self.make_folder(cx),
                CLONE_REPO | CLONE_AS => self.clone_in_launcher(cx),
                WORKTREE_NAME => self.save_worktree_name(false, cx),
                FORK_NAME => self.send_fork(cx),
                ACCOUNT_CODE => self.send_account_code(cx),
                API_NAME | API_URL | API_MODEL | API_TOKENS | API_KEY => self.send_api_account(cx),
                DEVICE_NAME => self.save_device_name(cx),
                SESSION_NAME => self.save_session_name(cx),
                REACTION_NAME => self.send_reaction_dialog(cx),
                NAMES_SEARCH | NAMES_REPLACE => self.rename_worktrees(cx),
                PAGE_QUERY => {
                    if self.pick_listed(cx) {
                        window.focus(&self.focus(INPUT, cx), cx);
                    }
                }
                #[cfg(feature = "just-chat")]
                RENAME if self.chat_open() => self.chat_save_name(cx),
                SETTINGS_QUERY => self.open_found_setting(cx),
                HEADING_NEW => self.add_heading(cx),
                HEADING_TITLE => self.submit_heading_title(window, cx),
                _ => self.send_written(window, cx),
            },
            Screen::Connecting => {}
        }
    }

    fn request_id(&mut self) -> String {
        self.next_request += 1;
        format!("gpui-{}", self.next_request)
    }

    /// Opens the session on the right and asks for the last entries of its transcript.
    /// Keeps what is written and attached in the message box with the open session, for when it opens again.
    fn keep_draft(&mut self, cx: &App) {
        let Some((key, attachments, thumbs, picks)) = self.detail_mut().map(|d| {
            (
                (d.transcript.machine.clone(), d.transcript.session_id.clone()),
                std::mem::take(&mut d.attachments),
                std::mem::take(&mut d.attachment_thumbs),
                std::mem::take(&mut d.picks),
            )
        }) else {
            return;
        };
        if picks == Picks::default() {
            self.kept_picks.remove(&key);
        } else {
            self.kept_picks.insert(key.clone(), picks);
        }
        let text = self.inputs[INPUT].read(cx).text().to_owned();
        if text.trim().is_empty() && attachments.is_empty() {
            self.drafts.remove(&key);
        } else {
            self.drafts.insert(
                key,
                Draft {
                    text,
                    attachments,
                    thumbs,
                },
            );
        }
    }

    fn open_session(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        let route = Route::Session {
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
        };
        trial::go_over(self, &route, cx);
        let from = self.place();
        self.show_session(machine, session_id, route, cx);
        self.passed(from);
    }

    fn show_session(&mut self, machine: &str, session_id: &str, route: Route, cx: &mut Context<Self>) {
        let ordinary = matches!(route, Route::Session { .. });
        if ordinary {
            self.reactions.show_run = None;
        }
        let same = self
            .detail_ref()
            .is_some_and(|d| d.transcript.machine == machine && d.transcript.session_id == session_id);
        let mut carried = None;
        if !same {
            self.devices.leave();
            self.plugins_leave(cx);
            self.keep_draft(cx);
            #[cfg(feature = "canary")]
            self.browser_goes_with_session();
            carried = trial::panel_carried_to(self, machine, session_id).filter(|_| ordinary);
            self.close_panel(cx);
            // gasho-web's `closeSmallSessionHeader`.
            self.header.small = false;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.tab_launch_error = None;
        live.drop_hidden_launch(&route);
        live.leave_launcher();
        if same {
            live.route = route;
            self.reload(cx);
            self.mark_open_session_read(cx);
            cx.notify();
            return;
        }
        let awaiting = live.machines.session(machine, session_id).is_none();
        let mut remembered = false;
        if ordinary && let Some((_, session)) = live.machines.session(machine, session_id) {
            let path = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
            let before = self
                .last_opened
                .insert(worktree::key(machine, path), session_id.to_owned());
            remembered = before.as_deref() != Some(session_id);
        }
        live.route = route;
        let hid = live.hide_detail();
        let mut opened = Detail::new(machine, session_id, awaiting);
        trial::share_code_colors(&self.files.colors, &mut opened);
        opened.background_open = self.background_open;
        opened.cwd = live.machines.session(machine, session_id).map(|(_, s)| s.cwd.clone());
        opened.reading = (live.machines.session(machine, session_id))
            .map(|(machine, session)| Reading::of(machine, session))
            .unwrap_or_default();
        if let Some(kept) = live.hidden.show(machine, session_id, Instant::now()) {
            opened.transcript = kept;
        }
        #[cfg(feature = "canary")]
        live.take_back_handoff(&mut opened);
        live.detail = Some(opened);
        live.sync_watch();
        if hid {
            Self::forget_hidden_later(cx);
        }
        if !awaiting {
            live.load(Loading::Last);
            live.read_extras(USAGE_MAX_AGE_MS);
        }
        self.popover = None;
        let draft = self.drafts.remove(&(machine.to_owned(), session_id.to_owned()));
        let (draft_text, draft_attachments, draft_thumbs) = match draft {
            Some(d) => (d.text, d.attachments, d.thumbs),
            None => (String::new(), AttachmentQueue::default(), HashMap::new()),
        };
        let picks = self
            .kept_picks
            .remove(&(machine.to_owned(), session_id.to_owned()))
            .unwrap_or_default();
        if let Some(detail) = self.detail_mut() {
            detail.attachments = draft_attachments;
            detail.attachment_thumbs = draft_thumbs;
            detail.picks = picks;
        }
        if let Some(panel) = carried {
            self.panel = panel;
        }
        self.set_value(INPUT, &draft_text, cx);
        self.sync_forms(cx);
        if ordinary && (self.select_open() || remembered) {
            self.keep_sidebar();
        }
        self.mark_open_session_read(cx);
        #[cfg(feature = "canary")]
        self.browser_comes_back(cx);
        cx.notify();
    }

    /// Asks again for the last entries of the open transcript when the first ask failed or brought an error.
    fn reload(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        if detail.loading.is_some() || (detail.transcript.loaded && detail.transcript_error.is_none()) {
            return;
        }
        detail.transcript_error = None;
        live.load(Loading::Last);
        cx.notify();
    }

    /// Opens a closed tool call or result, or closes an open one.
    fn toggle_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        // On the settings, the folds are the sample conversation's.
        if let Some(detail) = if trial::settings_shown(self) {
            self.settings.sample_mut()
        } else {
            self.detail_mut()
        } {
            let toggled = detail.toggled.make_mut();
            if !toggled.remove(key) {
                toggled.insert(key.to_owned());
            }
        }
        cx.notify();
    }

    /// Reads the images of the open transcript not asked for yet, each once, while the working server is connected: those
    /// Claude sent, and those the user sent while they are small pictures.
    fn fetch_media(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let files = detail::Files::of(live);
        let Some(detail) = &live.detail else {
            return;
        };
        if !files.online {
            return;
        }
        let mut asked = HashSet::new();
        let mut wanted = Vec::new();
        for entry in &detail.transcript.entries {
            let attached = files.thumbnails.then(|| attached_images(entry)).into_iter().flatten();
            for path in entry.blocks.iter().flat_map(shown_images).chain(attached) {
                if !detail.media.contains_key(path) && asked.insert(path) {
                    wanted.push(path.to_owned());
                }
            }
        }
        for path in wanted {
            self.spawn_media(path, cx);
        }
    }

    /// Reads again the images that could not be read, once gasho-hub or the working server is connected again: they may
    /// have failed only because it was away (gasho-web reads its pictures again as it connects).
    /// The images of Claude's replies asked for with `file.get` are asked for again too, as they are drawn: the answer may
    /// not come over the lost connection.
    fn read_failed_media_again(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            let asked = std::mem::take(&mut detail.asked_files);
            if !asked.is_empty() || detail.media.values().any(|entry| matches!(entry, MediaEntry::Failed)) {
                let media = detail.media.make_mut();
                media.retain(|key, entry| {
                    !matches!(entry, MediaEntry::Failed) && !asked.values().any(|(path, _)| path == key)
                });
            }
        }
        self.fetch_media(cx);
    }

    /// Reads the image `src` of a reply of Claude's, drawn as a picture, unless it was
    /// asked for already: from the web; from the session's folder with `file.get`, as the files panel reads its files;
    /// else by its absolute path, as the files Claude sent are read.
    fn read_reply_image(&mut self, src: &str, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let Some(at) = reply_image(src, detail.cwd.as_deref()) else {
            return;
        };
        if detail.media.contains_key(at.key()) {
            return;
        }
        match at {
            ReplyImage::Web(url) => {
                let agent = self.agent.clone();
                self.spawn_image(url.clone(), async move { hub::fetch_web_image(&agent, &url).await }, cx);
            }
            ReplyImage::Local { abs, rel: None } => self.spawn_media(abs, cx),
            ReplyImage::Local { abs, rel: Some(rel) } => self.ask_reply_file(abs, rel, cx),
        }
    }

    /// Asks gasho-hub for the file `rel` of the open session's folder, an image of Claude's reply kept as `abs`.
    fn ask_reply_file(&mut self, abs: String, rel: String, cx: &mut Context<Self>) {
        self.next_media += 1;
        let generation = self.next_media;
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        let message = ClientToHub::FileGet {
            machine: detail.transcript.machine.clone(),
            session_id: detail.transcript.session_id.clone(),
            path: rel.clone(),
            encoding: trial::reply_file_encoding(live),
        };
        let sent = matches!(live.link, Link::Online) && live.send(&message).is_ok();
        let Some(detail) = &mut live.detail else {
            return;
        };
        if sent {
            detail.asked_files.insert(rel, (abs.clone(), generation));
        }
        let entry = if sent {
            MediaEntry::Loading(generation)
        } else {
            MediaEntry::Failed
        };
        detail.media.make_mut().insert(abs, entry);
        cx.notify();
    }

    /// Takes a file of the open session's folder asked for as an image of Claude's reply: its picture, decoded off the
    /// window's thread, or that it cannot be shown, which shows its link.
    fn reply_file_received(&mut self, message: &HubToClient, cx: &mut Context<Self>) {
        let HubToClient::File {
            machine,
            session_id,
            path,
            file,
            ..
        } = message
        else {
            return;
        };
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if !detail.transcript.is_for(machine, session_id) {
            return;
        }
        let Some((abs, generation)) = detail.asked_files.remove(path) else {
            return;
        };
        let picture = file.as_ref().and_then(|file| match &file.image {
            Some(image) => Some((image.mime.clone(), Picture::Base64(image.data.clone()))),
            None => file
                .text
                .as_deref()
                .filter(|_| is_svg(path))
                .map(|text| ("image/svg+xml".to_owned(), Picture::Text(text.to_owned()))),
        });
        let Some((mime, picture)) = picture else {
            self.media_done(&abs, generation, MediaEntry::Failed, cx);
            return;
        };
        let svg_renderer = cx.svg_renderer();
        let at = trial::Conversation::now();
        let work = cx.background_executor().spawn(async move {
            let bytes = match picture {
                Picture::Base64(data) => decode_base64(&data),
                Picture::Text(text) => Some(text.strip_prefix('\u{feff}').unwrap_or(&text).as_bytes().to_vec()),
            };
            match bytes {
                Some(bytes) => decoded(&abs, &mime, bytes, svg_renderer),
                None => (abs, MediaEntry::Failed),
            }
        });
        cx.spawn(async move |this, cx| {
            let (path, entry) = work.await;
            this.update(cx, |this, cx| {
                at.on(this, |this| this.media_done(&path, generation, entry, cx));
            })
            .ok();
        })
        .detach();
    }

    /// Asks for the image at `path` of the open session, through gasho-hub's `/media/`.
    fn spawn_media(&mut self, path: String, cx: &mut Context<Self>) {
        let agent = self.agent.clone();
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        let server = live.connected.server.clone();
        let device = live.connected.device.clone();
        let machine = detail.transcript.machine.clone();
        let session_id = detail.transcript.session_id.clone();
        let at = path.clone();
        self.spawn_image(
            path,
            async move { hub::fetch_media(&agent, &server, &device, &machine, &session_id, &at).await },
            cx,
        );
    }

    /// Reads an image with `read`, kept in the open session's `media` as `key`, marked as asked for first so that it is
    /// asked for once. The answer is decoded off the window's thread, so that a broken image is said as one.
    fn spawn_image(
        &mut self,
        key: String,
        read: impl Future<Output = Result<hub::Media, hub::Error>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.next_media += 1;
        let generation = self.next_media;
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail
            .media
            .make_mut()
            .insert(key.clone(), MediaEntry::Loading(generation));
        let svg_renderer = cx.svg_renderer();
        let at = trial::Conversation::now();
        let work = cx.background_executor().spawn(async move {
            match read.await {
                Ok(media) => decoded(&key, &media.mime, media.bytes, svg_renderer),
                Err(e) => {
                    eprintln!("画像を読めませんでした（{key}）: {e}");
                    (key, MediaEntry::Failed)
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let (key, entry) = work.await;
            this.update(cx, |this, cx| {
                at.on(this, |this| this.media_done(&key, generation, entry, cx));
            })
            .ok();
        })
        .detach();
    }

    /// Keeps what was read, unless it was asked for again since or for another session (whose ask has another
    /// generation). A 401 is said on the image, not by leaving the screen: the connection, which would hear it too, is
    /// what sends back to pairing. An image not kept was never drawn, and goes with its last `Arc`.
    fn media_done(&mut self, path: &str, generation: u64, entry: MediaEntry, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let Some(slot) = detail
            .media
            .make_mut()
            .get_mut(path)
            .filter(|e| matches!(e, MediaEntry::Loading(g) if *g == generation))
        else {
            return;
        };
        let loaded = match &entry {
            MediaEntry::Loaded(image) => Some(image.clone()),
            _ => None,
        };
        *slot = entry;
        // The image pushes what is below it down: the latest entries stay in view when they were. An image the user
        // sent is shown over the conversation, which it leaves where it was.
        if loaded.is_some() && detail.near_end() && detail.attached.as_ref().is_none_or(|a| a.path != path) {
            detail.scroll_to_bottom();
        }
        self.images.extend(loaded);
        cx.notify();
    }

    /// Frees, in every window, the images no longer held by the conversations on the screen (closed, switched, logged
    /// out of, read again or sent again): GPUI keeps an image drawn from its own bytes until it is told to drop it.
    fn release_images(&mut self, cx: &mut Context<Self>) {
        if self.images.is_empty() {
            return;
        }
        let mut held: HashSet<*const gpui::RenderImage> = (self.details())
            .flat_map(|d| {
                d.media
                    .values()
                    .filter_map(|e| match e {
                        MediaEntry::Loaded(image) => Some(Arc::as_ptr(image)),
                        _ => None,
                    })
                    .chain(d.attachment_thumbs.values().map(Arc::as_ptr))
            })
            .collect();
        held.extend(self.drafts.values().flat_map(|d| d.thumbs.values().map(Arc::as_ptr)));
        self.images.retain(|image| {
            let kept = held.contains(&Arc::as_ptr(image));
            if !kept {
                let image = image.clone();
                // Deferred, so that the window being updated now is among those it is dropped from.
                cx.defer(move |cx| cx.drop_image(image, None));
            }
            kept
        });
    }

    fn close_session(&mut self, cx: &mut Context<Self>) {
        self.go(Route::Home, cx);
    }

    /// Asks for the entries before those shown once the conversation is scrolled near their top, as gasho-web does.
    fn prefetch_older(&mut self, cx: &mut Context<Self>) {
        self.load_older_if(Detail::should_prefetch_older, cx);
    }

    /// Asks again for the entries before those shown, after asking for them failed.
    fn retry_older(&mut self, cx: &mut Context<Self>) {
        self.load_older_if(|detail| detail.can_load_older() && detail.older_error.is_some(), cx);
    }

    fn load_older_if(&mut self, ready: impl FnOnce(&Detail) -> bool, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && live.detail.as_ref().is_some_and(ready)
        {
            live.load(Loading::Older);
            cx.notify();
        }
    }

    fn send_input(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[INPUT], cx) {
            return;
        }
        let raw_text = self.inputs[INPUT].read(cx).text().to_owned();
        let Some(attachments) = self.detail_ref().map(|detail| detail.attachments.clone()) else {
            return;
        };
        match self.sendable(&raw_text, &attachments) {
            Ok(()) => {}
            Err(NotSent::Nothing) => return,
            Err(NotSent::Files(why)) => {
                self.say_attach_error(why, cx);
                return;
            }
            Err(NotSent::Said(why)) => {
                if let Some(detail) = self.detail_mut() {
                    detail.notice = None;
                    detail.error = Some(why);
                    cx.notify();
                }
                return;
            }
        }
        #[cfg(feature = "canary")]
        if self.detail_ref().is_some_and(trial::sends_later) {
            self.schedule_input(raw_text.trim(), cx);
            return;
        }
        let sent = self.deliver(raw_text, attachments, cx);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        detail.notice = None;
        let mut sending = match sent {
            Ok(sending) => sending,
            Err(why) => {
                if let NotSent::Said(why) = why {
                    detail.error = Some(why);
                }
                cx.notify();
                return;
            }
        };
        detail.error = None;
        detail.sent_unknown = false;
        detail.attach_error = None;
        // Emptied at once, and in the history at once (gasho-web's `submit`): another can be written and sent while this
        // one's result is awaited, and what it held comes back should it not be taken.
        sending.attachments = std::mem::take(&mut detail.attachments);
        sending.thumbs = std::mem::take(&mut detail.attachment_thumbs);
        if !sending.text.is_empty() {
            let history = self.prompt_histories.entry(sending.key.clone()).or_default();
            history.on_edit();
            history.push(&sending.text);
        }
        self.inputs[INPUT].update(cx, |input, cx| input.set_text("", cx));
        self.sending_inputs.push(sending);
        cx.notify();
    }

    /// Whether `raw_text` with `attachments` can be sent now to the session open.
    fn sendable(&self, raw_text: &str, attachments: &AttachmentQueue) -> Result<(), NotSent> {
        let Screen::Connected(live) = &self.screen else {
            return Err(NotSent::Nothing);
        };
        let (Some((machine, session)), Some(_)) = (live.open_session(), &live.detail) else {
            return Err(NotSent::Nothing);
        };
        if !session.managed || !machine.connected {
            return Err(NotSent::Nothing);
        }
        if !attachments.is_empty() && !attachment::allows_attachments(machine, session) {
            return Err(NotSent::Said(i18n::text("app-attach-remove").into()));
        }
        attachment::validate_send(raw_text, attachments, over_limit(raw_text)).map_err(|why| {
            if why.is_empty() {
                NotSent::Nothing
            } else if why == attachment::shell_takes_no_files() {
                NotSent::Files(why.into())
            } else {
                NotSent::Said(why.into())
            }
        })
    }

    /// Sends `raw_text` with `attachments` to the session open, which is to be [`Self::sendable`], with what is picked
    /// in its message box: what it is shown as in the conversation, and what is to be kept until its result comes
    /// ([`Self::sending_inputs`]), without the files, which whoever sends them gives.
    fn deliver(
        &mut self,
        raw_text: String,
        attachments: AttachmentQueue,
        cx: &mut Context<Self>,
    ) -> Result<Sending, NotSent> {
        let text = raw_text.trim().to_owned();
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return Err(NotSent::Nothing);
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return Err(NotSent::Nothing);
        };
        let key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
        // Only what differs from what the session uses now is switched.
        let picks = &detail.picks;
        let pickers::Switches { model, effort, own } = pickers::switches(machine, session, picks);
        let catalog = pickers::catalog_of(machine, session);
        let next = pickers::next_claude_model(machine, session, picks, catalog);
        let ultracode = picks
            .ultracode
            .filter(|u| model::supports(&machine.features, "ultracode") && *u != session.ultracode);
        // Fast only where its switch is drawn: with the button of the tools, and not on Sonnet or Haiku.
        let fast = picks.fast.filter(|f| {
            *f != session.fast
                && gasho_gpui::trial::PROMPT_TOOLS
                && pickers::fast_offered(machine, session, &next, catalog)
        });
        let file_names = attachments.names();
        let attachments = (!attachments.is_empty()).then_some(attachments);
        let sent_picks = detail.picks.clone();
        let after = detail.transcript.start + detail.transcript.entries.len() as u64;
        // Sent while Claude is stopped, it shows at once as the newest page (gasho-web's `newPage`).
        let page = live.sends_new_page() && turns::begins_turn(&text);
        let (machine_id, session_id, input) = (key.0.clone(), key.1.clone(), text.clone());
        let input_request = request_id.clone();
        // Just Chat's box sends as a plugin's does in gasho-web (`sendFromPlugin`), which the operations log names.
        #[cfg(feature = "just-chat")]
        let via = (live.route == Route::JustChat).then(|| gasho_gpui_just_chat::JustChat::ID.to_owned());
        #[cfg(not(feature = "just-chat"))]
        let via = None;
        // Up to 10 MB of files, encoded where the screen does not wait for them.
        let sent = live.send_with(move || ClientToHub::SessionInput {
            request_id: input_request,
            machine: machine_id,
            session_id,
            text: input,
            model,
            effort,
            ultracode,
            fast,
            agent_model: own.model,
            agent_effort: own.effort,
            files: attachments.map(|a| a.to_input_files()),
            via,
        });
        if let Err(e) = sent {
            return Err(NotSent::Said(e.to_string().into()));
        }
        if let Some(detail) = &mut live.detail {
            detail.scroll_to_bottom();
        }
        self.pending_inputs.entry(key.clone()).or_default().push(Pending {
            text: text.clone(),
            files: file_names,
            state: PendingState::Sending,
            request_id: request_id.clone(),
            after,
            while_working: false,
            sent_at: None,
            page,
            at: now_ms(),
        });
        cx.notify();
        Ok(Sending {
            key,
            request_id,
            text,
            typed: raw_text,
            attachments: AttachmentQueue::default(),
            thumbs: HashMap::new(),
            picks: sent_picks,
            after,
            at: now_ms(),
        })
    }

    /// The inputs whose results the connection took with it: kept to be put back when asked ([`Unsent`]), but for a
    /// chat's, which its box says may not have been sent (gasho-web's `MessageInput`) while the chat is open.
    fn clear_inflight_inputs(&mut self) {
        let inflight = std::mem::take(&mut self.sending_inputs);
        for sending in inflight {
            trial::input_lost(self, &sending.key, &sending.request_id);
            if let Some(list) = self.pending_inputs.get_mut(&sending.key) {
                list.retain(|p| p.request_id != sending.request_id);
                if list.is_empty() {
                    self.pending_inputs.remove(&sending.key);
                }
            }
            // The bubble of the input tells of the loss: it is not said again once that goes.
            if let Some(detail) = self.detail_mut()
                && detail.transcript.is_for(&sending.key.0, &sending.key.1)
            {
                detail.error.take_if(|error| error.as_str() == result_lost());
            }
            if let Screen::Connected(live) = &mut self.screen
                && let Some((_, session)) = live.machines.session(&sending.key.0, &sending.key.1)
                && session.profile == Some(SessionProfile::Chat)
            {
                if let Some(detail) = &mut live.detail
                    && detail.transcript.is_for(&sending.key.0, &sending.key.1)
                {
                    detail.notice = None;
                    detail.sent_unknown = true;
                }
                continue;
            }
            let waited = (self.pending_inputs.get(&sending.key).into_iter().flatten())
                .map(|p| p.request_id.clone())
                .collect();
            self.unsent.entry(sending.key).or_default().push(Unsent {
                request_id: sending.request_id,
                waited,
                text: sending.text,
                attachments: sending.attachments,
                thumbs: sending.thumbs,
                after: sending.after,
                at: sending.at,
            });
        }
    }

    /// What is said over the box of `detail`'s inputs whose results were lost.
    fn unsent_view(&self, detail: &Detail) -> Option<detail::UnsentView> {
        let transcript = &detail.transcript;
        let list = self
            .unsent
            .get(&(transcript.machine.clone(), transcript.session_id.clone()))?;
        let first = list.first()?;
        Some(detail::UnsentView {
            count: list.len(),
            can_put_back: !first.text.is_empty() || self.can_attach_open() && !first.attachments.is_empty(),
        })
    }

    /// Puts the oldest input that may not have been sent back in the message box, after what was typed since: each goes
    /// back as it was sent, to be sent again on its own. Files the box does not take now stay to put back.
    fn put_back_unsent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.open_key() else {
            return;
        };
        let can_attach = self.can_attach_open();
        let Some(first) = self.unsent.get_mut(&key).and_then(|list| list.first_mut()) else {
            return;
        };
        let text = std::mem::take(&mut first.text);
        let request_id = first.request_id.clone();
        let mut over = None;
        if let Screen::Connected(live) = &mut self.screen
            && let Some(detail) = &mut live.detail
            && can_attach
        {
            for (was, now) in detail.attachments.take_fitting(&mut first.attachments) {
                if let Some(thumb) = first.thumbs.remove(&was) {
                    detail.attachment_thumbs.insert(now, thumb);
                }
            }
            if !first.attachments.is_empty() {
                over = Some(if detail.attachments.len() < attachment::MAX_FILES {
                    i18n::text_with(
                        "composer-attach-too-large-together",
                        [("size", i18n::plain(attachment::MAX_TOTAL_BYTES / (1024 * 1024)))],
                    )
                } else {
                    i18n::text_with("composer-attach-too-many", [("count", attachment::MAX_FILES.into())])
                });
            }
        }
        if let Some(list) = self.unsent.get_mut(&key) {
            if list
                .first()
                .is_some_and(|u| u.text.is_empty() && u.attachments.is_empty())
            {
                list.remove(0);
            }
            if list.is_empty() {
                self.unsent.remove(&key);
            }
        }
        if !text.is_empty() {
            let typed = self.inputs[INPUT].read(cx).text().trim_end().to_owned();
            let value = if typed.is_empty() {
                text
            } else {
                format!("{typed}\n{text}")
            };
            self.history_edited();
            self.inputs[INPUT].update(cx, |input, cx| input.set_text_at(&value, value.len(), cx));
        }
        if let Some(over) = over {
            self.say_attach_error(over.into(), cx);
        }
        // It is in the box, and nowhere else.
        trial::input_answered(self, &key, &request_id, true, cx);
        window.focus(&self.focus(INPUT, cx), cx);
        cx.notify();
    }

    /// Forgets the inputs that may not have been sent, which the bubble over the box told of.
    fn dismiss_unsent(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.open_key() {
            for unsent in self.unsent.remove(&key).unwrap_or_default() {
                trial::input_answered(self, &key, &unsent.request_id, false, cx);
            }
        }
        cx.notify();
    }

    /// Closes the bubble over the message box, which says what `source` tells.
    fn close_said(&mut self, source: composer::bubble::Source, cx: &mut Context<Self>) {
        use composer::bubble::Source;
        if source == Source::Unsent {
            self.dismiss_unsent(cx);
        }
        if let Some(detail) = self.detail_mut() {
            match source {
                Source::Failed => {
                    detail.error = None;
                    detail.attach_error = None;
                }
                Source::Unsent => detail.sent_unknown = false,
                Source::Notice => detail.notice = None,
                Source::State(state) => detail.closed_state = Some(state),
            }
        }
        cx.notify();
    }

    /// The person wrote in the message box: all its bubble had to say goes.
    fn box_rewritten(&mut self, cx: &mut Context<Self>) {
        self.dismiss_unsent(cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let state = (live.open_session()).and_then(|(machine, session)| {
            composer::bubble::State::of(machine, session, live.composer_pages().is_some())
        });
        if let Some(detail) = &mut live.detail {
            detail.error = None;
            detail.attach_error = None;
            detail.sent_unknown = false;
            detail.notice = None;
            detail.closed_state = state.or(detail.closed_state);
        }
    }

    /// The working servers told of their sessions: what the bubble over the message box said of the open one's state
    /// goes as that changes, and a state closed is told again once it comes back.
    fn follow_said(&mut self) {
        use composer::bubble::State;
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((machine, session)) = live.open_session() else {
            return;
        };
        let seen = (machine.connected, session.status);
        let states = [false, true].map(|paged| State::of(machine, session, paged));
        if let Some(detail) = &mut live.detail {
            if detail.seen_state.replace(seen).is_some_and(|before| before != seen) {
                detail.notice = None;
            }
            detail.closed_state.take_if(|closed| !states.contains(&Some(*closed)));
        }
    }

    /// The open session's `(machine, session_id)`.
    fn open_key(&self) -> Option<(String, String)> {
        self.detail_ref()
            .map(|d| (d.transcript.machine.clone(), d.transcript.session_id.clone()))
    }

    /// Drops what was picked in the sessions' message boxes that they now run with ([`Picks::settle`]).
    fn settle_picks(&mut self) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if let Some(detail) = &mut live.detail
            && let Some((machine, session)) = live
                .machines
                .session(&detail.transcript.machine, &detail.transcript.session_id)
        {
            detail
                .picks
                .settle(machine, session, pickers::catalog_of(machine, session));
        }
        self.kept_picks.retain(|(machine, session_id), picks| {
            if let Some((machine, session)) = live.machines.session(machine, session_id) {
                picks.settle(machine, session, pickers::catalog_of(machine, session));
            }
            *picks != Picks::default()
        });
    }

    fn settle_open_pending(&mut self) {
        if self.pending_inputs.is_empty() && self.unsent.is_empty() {
            return;
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &mut live.detail else {
            return;
        };
        let transcript = &detail.transcript;
        let key = (transcript.machine.clone(), transcript.session_id.clone());
        let mut delivered = Vec::new();
        if let Some(list) = self.pending_inputs.get_mut(&key) {
            delivered = settle_pending_list(list, transcript);
            if list.is_empty() {
                self.pending_inputs.remove(&key);
            }
        }
        // Those told of no more, and whether they are known to have been sent.
        let mut settled: Vec<(String, bool)> = Vec::new();
        if let Some(list) = self.unsent.get_mut(&key) {
            let recorded = settle_unsent_list(list, transcript);
            settled.extend(recorded.into_iter().map(|request| (request, true)));
            // The bubble goes as an instruction sent after them is delivered.
            list.retain(|u| {
                let kept = delivered.iter().all(|id| u.waited.contains(id));
                if !kept {
                    settled.push((u.request_id.clone(), false));
                }
                kept
            });
            if list.is_empty() {
                self.unsent.remove(&key);
            }
        }
        if !delivered.is_empty() {
            detail.notice = None;
        }
        for (request_id, sent) in settled {
            trial::input_settled(self, &key, &request_id, sent);
        }
    }

    fn sync_pending_for_machines(&mut self) -> bool {
        self.follow_said();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let now = Instant::now();
        let mut started_grace = false;
        let keys: Vec<(String, String)> = self.pending_inputs.keys().cloned().collect();
        for key in keys {
            let Some((_, session)) = live.machines.session(&key.0, &key.1) else {
                continue;
            };
            let busy = session.status == SessionStatus::Busy;
            let pending_count = session.pending_inputs;
            if let Some(list) = self.pending_inputs.get_mut(&key) {
                for p in list.iter_mut() {
                    if p.state == PendingState::Queued && pending_count == 0 && !busy {
                        p.state = PendingState::Sent;
                        p.while_working = false;
                        p.sent_at = Some(now);
                        started_grace = true;
                    } else if p.state == PendingState::Sent && !busy && p.sent_at.is_none() {
                        p.sent_at = Some(now);
                        started_grace = true;
                    }
                }
            }
        }
        self.settle_open_pending();
        started_grace
    }

    fn handle_input_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(at) = self.sending_inputs.iter().position(|s| s.request_id == request_id) else {
            return;
        };
        let sending = self.sending_inputs.remove(at);
        let key = sending.key.clone();
        let session_busy = match &self.screen {
            Screen::Connected(live) => live
                .machines
                .session(&key.0, &key.1)
                .is_some_and(|(_, s)| s.status == SessionStatus::Busy),
            _ => false,
        };
        let is_open = self.detail_ref().is_some_and(|d| d.transcript.is_for(&key.0, &key.1));
        let of_page = trial::input_answered(self, &key, request_id, result.ok, cx);
        if result.ok {
            let shell = transcript_group::is_shell_input(&sending.text);
            let mut page = false;
            if let Some(list) = self.pending_inputs.get_mut(&key)
                && let Some(pending) = list.iter_mut().find(|p| p.request_id == request_id)
            {
                pending.settle(result.queued, shell, session_busy, Instant::now());
                page = pending.page;
            }
            if !is_open && let Some(picks) = self.kept_picks.get_mut(&key) {
                picks.unapplied(&sending.picks, &result.unapplied);
            }
            if is_open {
                // First: what the result says of an input already delivered stays to be read.
                self.settle_open_pending();
                #[cfg(feature = "canary")]
                self.show_settled_comments(cx);
                if let Some(detail) = self.detail_mut() {
                    detail.said(result, "");
                    detail.picks.unapplied(&sending.picks, &result.unapplied);
                }
                // Sent from an earlier page, the latest is shown (its own page showed as it was sent).
                if !page {
                    self.go_page(usize::MAX, cx);
                }
            }
            self.schedule_pending_cleanup(cx);
            return;
        }
        if let Some(list) = self.pending_inputs.get_mut(&key) {
            list.retain(|p| p.request_id != request_id);
            if list.is_empty() {
                self.pending_inputs.remove(&key);
            }
        }
        // What was not written in the box does not go there.
        if of_page {
            trial::input_refused(self, result, cx);
            return;
        }
        // Everything is put back, so that nothing typed is lost: the text into an empty box, the files where none are.
        if is_open {
            let composing = self.inputs[INPUT].read(cx).is_composing();
            if self.inputs[INPUT].read(cx).text().is_empty() && !composing {
                self.inputs[INPUT].update(cx, |input, cx| input.set_text(&sending.typed, cx));
            }
            if let Some(detail) = self.detail_mut() {
                if detail.attachments.is_empty() {
                    detail.attachments = sending.attachments;
                    detail.attachment_thumbs = sending.thumbs;
                }
                // A command put back opens no "/" list, which would be over what the bubble says of it.
                detail.slash_closed = Some(sending.typed);
                detail.said(result, i18n::text("app-not-sent"));
                detail.attach_error = None;
            }
            cx.notify();
        } else {
            let draft = self.drafts.entry(key).or_insert_with(|| Draft {
                text: String::new(),
                attachments: AttachmentQueue::default(),
                thumbs: HashMap::new(),
            });
            if draft.text.is_empty() {
                draft.text = sending.typed;
            }
            if draft.attachments.is_empty() {
                draft.attachments = sending.attachments;
                draft.thumbs = sending.thumbs;
            }
            self.notice = Some(failed(&i18n::text("app-send-failed"), result));
        }
    }

    /// Lets the card whose answer went as the request `request_id` send again once [`ANSWERED_FOR`] has passed.
    fn forget_answered(request_id: String, cx: &mut Context<Self>) {
        let at = trial::Conversation::now();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED_FOR).await;
            this.update(cx, |this, cx| {
                at.on(this, |this| {
                    let Some(detail) = this.detail_mut() else {
                        return;
                    };
                    let sent = |a: &Answer| matches!(a, Answer::Sent { request_id: r } if *r == request_id);
                    if detail.answers.values().any(sent) {
                        detail.answers.retain(|_, a| !sent(a));
                        cx.notify();
                    }
                });
            })
            .ok();
        })
        .detach();
    }

    /// Forgets the transcripts kept for a session no longer open once [`KEEP_HIDDEN`] has passed.
    fn forget_hidden_later(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(KEEP_HIDDEN + Duration::from_millis(50))
                .await;
            this.update(cx, |this, _| {
                if let Screen::Connected(live) = &mut this.screen {
                    live.hidden.expire(Instant::now());
                }
            })
            .ok();
        })
        .detach();
    }

    /// The work going on in the open session, as its screen shows it under the transcript.
    fn shown_working(&self) -> Option<Working> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if !matches!(live.route, Route::Session { .. }) || !matches!(live.link, Link::Online) {
            return None;
        }
        let detail = live.detail.as_ref()?;
        let (machine, session) = live.open_session()?;
        working::shown(machine, session, &live.machines.events, &detail.transcript.entries)
    }

    fn sync_working(&mut self, cx: &mut Context<Self>) -> Option<Working> {
        let working = self.shown_working();
        if let Screen::Connected(live) = &mut self.screen
            && matches!(live.route, Route::Session { .. })
        {
            let online = detail::offline(live).is_none();
            if let Some(detail) = &mut live.detail {
                let rows = working.as_ref().map_or(0, |work| 1 + u8::from(work.tool.is_some()));
                // As the working server goes or comes back, the conversation stays where it is read.
                let turned = std::mem::replace(&mut detail.working_online, online) != online;
                if rows != detail.working_rows && !turned && detail.near_end() {
                    detail.scroll_to_bottom();
                }
                detail.working_rows = rows;
            }
        }
        self.tick_each_second(timed(working.as_ref()), cx);
        working
    }

    /// Why the open session's page does not show it, if it does not; while it says the session is starting, it is drawn
    /// again once that is no longer so, as gasho-web's `useNow(1_000)` draws it again.
    fn session_not_shown(&mut self, cx: &mut Context<Self>) -> Option<pages::NotShown> {
        let now = cx.background_executor().now();
        let why = match &self.screen {
            Screen::Connected(live) if matches!(live.route, Route::Session { .. }) => live.not_shown(now),
            _ => None,
        };
        match &why {
            Some(pages::NotShown::Starting(left)) => {
                let left = *left;
                self.starting_tick.get_or_insert_with(|| {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(left).await;
                        this.update(cx, |this, cx| {
                            this.starting_tick = None;
                            cx.notify();
                        })
                        .ok();
                    })
                });
            }
            _ => self.starting_tick = None,
        }
        why
    }

    /// While the open session's footer shows the limits of a Claude.ai plan, asks for them each [`USAGE_ASK_EVERY`]
    /// (gasho-web's `useUsageReads`), for them to stay as new as the footer, or its details while open, may show them.
    fn ask_usage_each_minute(&mut self, cx: &mut Context<Self>) {
        let reads = matches!(&self.screen, Screen::Connected(live)
            if matches!(live.route, Route::Session { .. }) && (live.reads_usage() || live.reads_agy_usage()));
        if !reads {
            self.usage_tick = None;
            return;
        }
        self.usage_tick.get_or_insert_with(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(USAGE_ASK_EVERY).await;
                this.update(cx, |this, cx| {
                    this.usage_tick = None;
                    let max_age_ms = if this.popover == Some(Popover::Usage) {
                        USAGE_DETAILS_MAX_AGE_MS
                    } else {
                        USAGE_MAX_AGE_MS
                    };
                    if let Screen::Connected(live) = &mut this.screen {
                        live.read_usage(max_age_ms);
                    }
                    // Drawn again, to wait for the next minute.
                    cx.notify();
                })
                .ok();
            })
        });
    }

    /// Waits for the next second of the work going on, while it says how long it has been going on (`timed`).
    fn tick_each_second(&mut self, timed: bool, cx: &mut Context<Self>) {
        if timed {
            self.working_tick.get_or_insert_with(|| {
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    this.update(cx, |this, cx| this.tick_working(cx)).ok();
                })
            });
        } else {
            self.working_tick = None;
        }
    }

    /// Runs pending cleanup once [`SENT_GRACE`] elapses so expired pending bubbles vanish even if no WS event arrives.
    fn schedule_pending_cleanup(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(SENT_GRACE + Duration::from_millis(50))
                .await;
            this.update(cx, |this, cx| {
                let open = match &this.screen {
                    Screen::Connected(live) => live.detail.as_ref().map(|d| &d.transcript),
                    _ => None,
                };
                let mut changed = false;
                this.pending_inputs.retain(|key, list| {
                    let before = list.len();
                    match open.filter(|t| t.is_for(&key.0, &key.1)) {
                        Some(transcript) => {
                            settle_pending_list(list, transcript);
                        }
                        None => list.retain(|p| p.sent_at.is_none_or(|at| at.elapsed() < SENT_GRACE)),
                    }
                    changed |= list.len() != before;
                    !list.is_empty()
                });
                if changed {
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Whether the open session is one started from Gasho and working.
    fn open_busy(&self) -> bool {
        match &self.screen {
            Screen::Connected(live) => live
                .open_session()
                .is_some_and(|(_, s)| s.managed && s.status == SessionStatus::Busy),
            _ => false,
        }
    }

    /// The round button of the message box: sends, or with nothing written (and no attachments) while the session works, stops it.
    fn send_or_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let attachments_len = self.detail_ref().map_or(0, |d| d.attachments.len());
        if attachment::is_stop_shown(self.open_busy(), true, &self.value(INPUT, cx), attachments_len) {
            self.interrupt(cx);
        } else {
            self.send_written(window, cx);
        }
    }

    /// Sends what is written in the message box, or does it where it is a command the box does itself.
    fn send_written(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !trial::take_command(self, window, cx) {
            self.send_input(cx);
        }
    }

    /// Whether the message box holds a shell command ("!") that the open session's agent runs.
    fn shell_input_open(&self, cx: &gpui::App) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        live.open_session().is_some_and(|(m, s)| s.allows_shell(m))
            && transcript_group::is_shell_input(self.inputs[INPUT].read(cx).text())
    }

    /// Whether the currently open session accepts file attachments, where its box is shown: on its screen, on the
    /// Reactions', or on Just Chat's.
    fn can_attach_open(&self) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let shown = match live.route {
            Route::Session { .. } => true,
            Route::Automations => self.reactions.conversation_visible(live, self.sidebar.narrow),
            #[cfg(feature = "just-chat")]
            Route::JustChat => live.chat.conversation_visible(live),
            _ => false,
        };
        shown
            && live
                .open_session()
                .is_some_and(|(m, s)| s.managed && m.connected && attachment::allows_attachments(m, s))
    }

    fn next_op_id(&mut self) -> u64 {
        self.next_file_op += 1;
        self.next_file_op
    }

    /// Opens the OS file dialog to attach one or more files to the open session.
    fn pick_attachments(&mut self, cx: &mut Context<Self>) {
        if !self.can_attach_open() {
            return;
        }
        let Some((machine, session_id)) = self
            .detail_ref()
            .map(|d| (d.transcript.machine.clone(), d.transcript.session_id.clone()))
        else {
            return;
        };
        let shell = self.shell_input_open(cx);
        if shell {
            self.say_attach_error(i18n::text("composer-attach-shell").into(), cx);
            return;
        }
        if self
            .detail_ref()
            .is_some_and(|d| d.attachments.len() >= attachment::MAX_FILES)
        {
            self.say_attach_error(attachment::too_many_files().into(), cx);
            return;
        }
        self.pick_files(machine, session_id, cx);
    }

    /// Asks which files to attach, in the OS's dialog.
    #[cfg(not(target_family = "wasm"))]
    fn pick_files(&mut self, machine: String, session_id: String, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(i18n::text("app-attach-pick").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.await else {
                return;
            };
            this.update(cx, |this, cx| {
                if !this
                    .detail_ref()
                    .is_some_and(|d| d.transcript.is_for(&machine, &session_id))
                {
                    return;
                }
                match result {
                    Ok(Some(paths)) if !paths.is_empty() && this.can_attach_open() => this.attach_paths(paths, cx),
                    Ok(_) => {}
                    Err(e) => {
                        if let Some(detail) = this.detail_mut() {
                            let error = ("error", e.to_string().into());
                            detail.error = Some(i18n::text_with("app-attach-pick-failed", [error]).into());
                            cx.notify();
                        }
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Handles OS drag-and-drop paths onto the open session window.
    fn drop_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if paths.is_empty() || !self.can_attach_open() {
            return;
        }
        self.attach_paths(paths, cx);
    }

    /// Reads local files off the UI thread (respecting remaining count/size budgets before buffering) and queues them.
    fn attach_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some((machine, session_id, existing_count, existing_bytes, existing_dedup)) = self.detail_ref().map(|d| {
            (
                d.transcript.machine.clone(),
                d.transcript.session_id.clone(),
                d.attachments.len(),
                d.attachments.total_bytes(),
                d.attachments
                    .items()
                    .iter()
                    .filter_map(|f| f.dedup.clone())
                    .collect::<Vec<_>>(),
            )
        }) else {
            return;
        };
        let svg_renderer = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            let (accepted, pre_errors) =
                attachment::read_local_batch(&paths, existing_count, existing_bytes, &existing_dedup);
            let loaded: Vec<(IncomingFile, Option<Arc<gpui::RenderImage>>)> = accepted
                .into_iter()
                .map(|mut file| {
                    let thumb = decode_thumbnail(file.mime.as_deref(), &mut file.bytes, &svg_renderer);
                    (file, thumb)
                })
                .collect();
            (loaded, pre_errors)
        });
        cx.spawn(async move |this, cx| {
            let (loaded, pre_errors) = work.await;
            this.update(cx, |this, cx| {
                this.finish_attach(&machine, &session_id, loaded, pre_errors, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Attaches images pasted from the clipboard into the open session, checking budgets before decoding thumbnails.
    fn paste_images(&mut self, images: Vec<gpui::Image>, cx: &mut Context<Self>) {
        if images.is_empty() || !self.can_attach_open() {
            return;
        }
        let Some((machine, session_id, existing_count, existing_bytes)) = self.detail_ref().map(|d| {
            (
                d.transcript.machine.clone(),
                d.transcript.session_id.clone(),
                d.attachments.len(),
                d.attachments.total_bytes(),
            )
        }) else {
            return;
        };
        let svg_renderer = cx.svg_renderer();
        let work = cx.background_executor().spawn(async move {
            let mut count = existing_count;
            let mut total_bytes = existing_bytes;
            let mut accepted = Vec::new();
            let mut pre_errors = Vec::new();
            for mut image in images {
                let ext = image_extension(image.format);
                let size = image.bytes.len();
                if size > attachment::MAX_FILE_BYTES {
                    pre_errors.push(attachment::too_large(&format!("image.{ext}")));
                    continue;
                }
                if count >= attachment::MAX_FILES {
                    pre_errors.push(attachment::too_many_files());
                    continue;
                }
                if total_bytes.saturating_add(size) > attachment::MAX_TOTAL_BYTES {
                    pre_errors.push(attachment::too_large_together());
                    continue;
                }
                let mime = image.format.mime_type().to_owned();
                let thumb = decode_thumbnail(Some(&mime), &mut image.bytes, &svg_renderer);
                count += 1;
                total_bytes += size;
                accepted.push((ext, mime, image.bytes, thumb));
            }
            (accepted, pre_errors)
        });
        cx.spawn(async move |this, cx| {
            let (decoded, pre_errors) = work.await;
            this.update(cx, |this, cx| {
                let Some(detail) = this.detail_ref() else {
                    return;
                };
                if !detail.transcript.is_for(&machine, &session_id) {
                    return;
                }
                let mut names_taken: HashSet<String> =
                    detail.attachments.items().iter().map(|f| f.name.clone()).collect();
                let mut loaded = Vec::with_capacity(decoded.len());
                for (ext, mime, bytes, thumb) in decoded {
                    let mut name = format!("image.{ext}");
                    if names_taken.contains(&name) {
                        let mut n = 2usize;
                        loop {
                            let candidate = format!("image-{n}.{ext}");
                            if !names_taken.contains(&candidate) {
                                name = candidate;
                                break;
                            }
                            n += 1;
                        }
                    }
                    names_taken.insert(name.clone());
                    loaded.push((
                        IncomingFile {
                            name,
                            mime: Some(mime),
                            dedup: None,
                            bytes,
                        },
                        thumb,
                    ));
                }
                this.finish_attach(&machine, &session_id, loaded, pre_errors, cx);
            })
            .ok();
        })
        .detach();
    }

    fn finish_attach(
        &mut self,
        machine: &str,
        session_id: &str,
        loaded: Vec<(IncomingFile, Option<Arc<gpui::RenderImage>>)>,
        pre_errors: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        let can_attach = self.can_attach_open();
        if !self
            .detail_ref()
            .is_some_and(|d| d.transcript.is_for(machine, session_id))
        {
            return;
        }
        if !can_attach {
            self.say_attach_error(i18n::text("app-attach-unavailable").into(), cx);
            return;
        }
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let mut new_thumbs = Vec::new();
        let mut combined_errors = pre_errors;
        for (file, thumb) in loaded {
            let outcome = detail.attachments.add_incoming(vec![file], Vec::new(), false);
            if let Some(id) = outcome.added_ids.first().copied()
                && let Some(thumb) = thumb
            {
                detail.attachment_thumbs.insert(id, thumb.clone());
                new_thumbs.push(thumb);
            }
            if let Some(err) = outcome.error {
                combined_errors.push(err);
            }
        }
        self.images.extend(new_thumbs);
        if let Some(error) = attachment::summarize_problems(&combined_errors) {
            self.say_attach_error(error.into(), cx);
        }
        cx.notify();
    }

    /// The conversation was clicked: the message box is left ([`Detail::left_box`]).
    fn leave_box(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && !detail.left_box
        {
            detail.left_box = true;
            cx.notify();
        }
    }

    /// The focus is within the message box as gasho-web's `focus-within` takes it, in its field or on a button of its
    /// toolbar, and the box was not left for the conversation since.
    fn focus_within_box(&self, window: &Window, cx: &App) -> bool {
        (self.focus(INPUT, cx).is_focused(window) || self.toolbar_focus.has(window))
            && self.detail_ref().is_some_and(|detail| !detail.left_box)
    }

    /// The message box was clicked or typed in again: what was picked of the conversation is let go of, as a page's
    /// text is once the focus goes to a field.
    fn back_in_box(&mut self, cx: &mut Context<Self>) {
        self.let_go_of_text(cx);
        self.let_go_of_card(cx);
        self.let_go_of_file_text(cx);
        if let Some(detail) = self.detail_mut()
            && detail.left_box
        {
            detail.left_box = false;
            cx.notify();
        }
    }

    /// A press in the conversation starts picking its text there (a word with two clicks, a paragraph with three), or
    /// with Shift, moves the pick's end there. The terminal gives up the focus to the window, as to a page's text
    /// pressed, for Ctrl+C to copy what is picked and not to interrupt, and a table in the file panel, for it not to
    /// copy its cell; what else has it keeps it, as what is pressed may have just taken it (a field, a link).
    fn press_text(&mut self, event: &gpui::MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if trial::press_beside_plugin_views(self, event.click_count, cx) {
            return;
        }
        let Some(detail) = self.detail_ref() else {
            return;
        };
        if detail
            .text_picks
            .press(event.position, event.modifiers.shift, event.click_count)
        {
            self.parts.picked.update(cx, |_, cx| cx.notify());
        }
        if self.keys_go_out(window) || trial::file_text_focused(self, window) {
            window.focus(&self.focus, cx);
        }
    }

    /// The pick of the conversation's text let go of: the plugins' views offered for it (the trial feature
    /// wasm-plugins).
    fn release_text(&mut self, event: &gpui::MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        trial::text_picked(self, event.position, cx);
    }

    /// A press out of the conversation lets go of what was picked of it, as a press elsewhere in a page does.
    fn press_out_of_text(&mut self, event: &gpui::MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == gpui::MouseButton::Left {
            self.let_go_of_text(cx);
        }
    }

    fn let_go_of_text(&mut self, cx: &mut Context<Self>) {
        if self.detail_ref().is_some_and(|detail| detail.text_picks.clear()) {
            self.parts.picked.update(cx, |_, cx| cx.notify());
        }
    }

    /// Ctrl+C (⌘C) copies what is picked of the conversation, a card or a file's Markdown, before what has the keys
    /// takes them: the page's selection is the one copied, once its text was pressed. Over them lies the file open in
    /// the Viewer, and what is picked of it alone is copied. The terminal keeps its Ctrl+C, an interrupt.
    fn copy_picked(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        if keystroke.key != "c"
            || !modifiers.secondary(cx)
            || modifiers.alt
            || modifiers.shift
            || self.keys_owned()
            || self.keys_go_out(window)
        {
            return;
        }
        let picked = if self.detail_ref().is_some_and(trial::viewing_file) {
            trial::picked_of_viewed_file(self, cx)
        } else if trial::file_text_focused(self, window) {
            // The table in the file panel copies the cell picked in it.
            None
        } else {
            self.picked_text(cx)
        };
        let Some(text) = picked else {
            return;
        };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        cx.stop_propagation();
    }

    /// Says why files were not attached or sent, in the bubble over the message box.
    fn say_attach_error(&mut self, error: SharedString, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.attach_error = Some(error);
            cx.notify();
        }
    }

    fn remove_attachment(&mut self, id: u64, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.attachments.remove(id);
            detail.attachment_thumbs.remove(&id);
            detail.attach_error = None;
        }
        cx.notify();
    }

    /// Prompts for a local destination and downloads a `SendUserFile` file from gasho-hub's `/media/`.
    fn save_sent_file(&mut self, path: String, cx: &mut Context<Self>) {
        let name = attachment::remote_file_name(&path).to_owned();
        self.save_file_as(path, name, cx);
    }

    /// As [`Self::save_sent_file`], of any file `/media/` reads, its destination first called `suggested`.
    fn save_file_as(&mut self, path: String, suggested: String, cx: &mut Context<Self>) {
        let op_id = self.next_op_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some((machine_info, _)) = live.open_session() else {
            return;
        };
        if !machine_info.connected {
            return;
        }
        let server = live.connected.server.clone();
        let device = live.connected.device.clone();
        let Some(detail) = &mut live.detail else {
            return;
        };
        if detail.saving_file.is_some() {
            return;
        }
        let machine = detail.transcript.machine.clone();
        let session_id = detail.transcript.session_id.clone();
        detail.saving_file = Some((op_id, path.clone()));
        detail.error = None;
        detail.notice = None;
        cx.notify();
        let file = SentFile {
            op_id,
            server,
            device,
            machine,
            session_id,
            path,
            suggested,
        };
        self.keep_sent_file(file, cx);
    }

    /// Asks where to keep `file` in the OS's dialog, and downloads it there.
    #[cfg(not(target_family = "wasm"))]
    fn keep_sent_file(&mut self, file: SentFile, cx: &mut Context<Self>) {
        let SentFile {
            op_id,
            server,
            device,
            machine,
            session_id,
            path,
            suggested,
        } = file;
        let agent = self.download_agent.clone();
        let (from_machine, from_session) = (machine.clone(), session_id.clone());
        self.keep_as(
            op_id,
            machine,
            session_id,
            suggested,
            move |dest| async move {
                hub::download_media(&agent, &server, &device, &from_machine, &from_session, &path, &dest).await
            },
            cx,
        );
    }

    /// Prompts for a local destination, first called `suggested`, and has `save` write a file there. `path` is what the
    /// file is known by while it is saved.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    fn save_as(
        &mut self,
        path: String,
        suggested: String,
        save: impl FnOnce(&std::path::Path) -> Result<u64, hub::Error> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let op_id = self.next_op_id();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if detail.saving_file.is_some() {
            return;
        }
        let machine = detail.transcript.machine.clone();
        let session_id = detail.transcript.session_id.clone();
        detail.saving_file = Some((op_id, path));
        detail.error = None;
        detail.notice = None;
        cx.notify();
        self.keep_as(
            op_id,
            machine,
            session_id,
            suggested,
            move |dest| async move { save(&dest) },
            cx,
        );
    }

    /// Asks where to keep a file in the OS's dialog, first called `suggested`, and has `work` write it there, as the
    /// save `op_id` of the session `session_id` on `machine`.
    #[cfg(not(target_family = "wasm"))]
    fn keep_as<F>(
        &mut self,
        op_id: u64,
        machine: String,
        session_id: String,
        suggested: String,
        work: impl FnOnce(PathBuf) -> F + 'static,
        cx: &mut Context<Self>,
    ) where
        F: std::future::Future<Output = Result<u64, hub::Error>> + Send + 'static,
    {
        let dir = default_download_dir();
        let rx = cx.prompt_for_new_path(&dir, Some(&suggested));
        cx.spawn(async move |this, cx| {
            let picked = match rx.await {
                Ok(Ok(Some(dest))) => dest,
                Ok(Ok(None)) | Err(_) => {
                    this.update(cx, |this, cx| {
                        if let Some(detail) = this.detail_mut()
                            && detail.transcript.is_for(&machine, &session_id)
                            && detail.saving_file.as_ref().is_some_and(|(id, _)| *id == op_id)
                        {
                            detail.saving_file = None;
                            cx.notify();
                        }
                    })
                    .ok();
                    return;
                }
                Ok(Err(e)) => {
                    this.update(cx, |this, cx| {
                        if let Some(detail) = this.detail_mut()
                            && detail.transcript.is_for(&machine, &session_id)
                            && let Some((_, path)) = detail.saving_file.take_if(|(id, _)| *id == op_id)
                        {
                            let error = ("error", e.to_string().into());
                            detail.error = Some(i18n::text_with("app-save-where-failed", [error]).into());
                            trial::told_of_file(detail, &path);
                            cx.notify();
                        }
                    })
                    .ok();
                    return;
                }
            };
            let result = cx.background_executor().spawn(work(picked.clone())).await;
            this.update(cx, |this, cx| {
                if let Some(detail) = this.detail_mut()
                    && detail.transcript.is_for(&machine, &session_id)
                    && let Some((_, path)) = detail.saving_file.take_if(|(id, _)| *id == op_id)
                {
                    match result {
                        Ok(_) => {
                            detail.error = None;
                            let path = ("path", picked.display().to_string().into());
                            detail.notice = Some(i18n::text_with("app-file-saved", [path]).into());
                        }
                        Err(e) => {
                            detail.notice = None;
                            let error = ("error", e.to_string().into());
                            detail.error = Some(i18n::text_with("app-file-not-saved", [error]).into());
                        }
                    }
                    trial::told_of_file(detail, &path);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn answer(&mut self, permission_id: &str, decision: PermissionDecision, cx: &mut Context<Self>) {
        self.answer_with(permission_id, decision, None, None, None, cx);
    }

    fn answer_with(
        &mut self,
        permission_id: &str,
        decision: PermissionDecision,
        answers: Option<Vec<QuestionAnswer>>,
        mode: Option<PlanMode>,
        message: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        // Not while the working server is offline (gasho-web's `disabled`).
        if !live.open_session().is_some_and(|(machine, session)| {
            machine.connected
                && session
                    .permission_requests
                    .iter()
                    .any(|request| request.id == permission_id && request.unanswerable_reason().is_none())
        }) {
            return;
        }
        if detail.answer_held(permission_id) {
            return;
        }
        let pressed = match (decision, mode, message.is_some()) {
            (PermissionDecision::Allow, Some(PlanMode::Auto), _) => Pressed::Auto,
            (PermissionDecision::Allow, Some(PlanMode::Default), _) => Pressed::Default,
            (PermissionDecision::Allow, None, _) => Pressed::Allow,
            (PermissionDecision::Always, ..) => Pressed::Always,
            (PermissionDecision::Deny, _, true) => Pressed::Revise,
            (PermissionDecision::Deny, _, false) => Pressed::Deny,
        };
        let message = ClientToHub::PermissionAnswer {
            request_id: request_id.clone(),
            machine: detail.transcript.machine.clone(),
            session_id: detail.transcript.session_id.clone(),
            permission_id: permission_id.to_owned(),
            decision,
            answers,
            mode,
            message,
        };
        let answer = match live.send(&message) {
            Ok(()) => Answer::Sending { request_id, pressed },
            Err(e) => Answer::Failed(e.to_string().into()),
        };
        if let Some(detail) = &mut live.detail {
            detail.answers.insert(permission_id.to_owned(), answer);
        }
        cx.notify();
    }
}

/// A `SendUserFile` file asked to be kept ([`Root::save_sent_file`]).
struct SentFile {
    /// What [`Detail::saving_file`] was asked with.
    op_id: u64,
    server: String,
    device: config::Device,
    machine: String,
    session_id: String,
    path: String,
    /// What it is first called where it is kept.
    suggested: String,
}

/// The phone's name, as the page tells it.
#[cfg(target_family = "wasm")]
fn default_name() -> String {
    gasho_gpui::web_host::device_name()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Web".into())
}

/// The machine's name, which gasho-web lists the device by until it is renamed.
#[cfg(not(target_family = "wasm"))]
fn default_name() -> String {
    ["COMPUTERNAME", "HOSTNAME"]
        .iter()
        .find_map(|name| std::env::var(name).ok())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        // As gasho-web names a browser by its OS when nothing else tells.
        .unwrap_or_else(|| match std::env::consts::OS {
            "macos" => "Mac".into(),
            "windows" => "Windows".into(),
            "linux" => "Linux".into(),
            other => other.into(),
        })
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        parts::drawn::count(cx.entity_id());
        self.parts.root_drawn();
        trial::follow_plugin_views(self, cx);
        self.release_images(cx);
        // A removal asked again opens once no dialog is open, before the home's form comes back in its place.
        self.ask_worktree_again(cx);
        self.restore_home_launcher(cx);
        self.working = self.sync_working(cx);
        self.ask_usage_each_minute(cx);
        #[cfg(feature = "canary")]
        self.tick_send_times(cx);
        self.sync_sent_page();
        let app_update = self.updates.newer();
        if let Some(live) = self.live_mut() {
            live.app_update = app_update;
        }
        // The fields first: 「登録する」 beside each is a control of the dialog.
        self.sync_repo_fields(cx);
        self.sync_name_fields(cx);
        #[cfg(feature = "just-chat")]
        self.sync_chat_name(cx);
        self.blur_waiting_fields(window, cx);
        self.sync_dialog_focus(cx);
        self.sync_offer_lists(window, cx);
        self.sync_menu_focus(window, cx);
        #[cfg(feature = "canary")]
        self.sync_add_repo(window, cx);
        self.sync_accounts_focus(window, cx);
        self.sync_history_focus(window, cx);
        self.sync_viewer_focus(window, cx);
        self.focus_opened_dialog(window, cx);
        if let Some(opener) = self.closed_opener() {
            self.focus_back(&opener, window, cx);
        }
        // After what gives the focus back as it closes, which the settings were opened from.
        trial::sync_settings_modal(self, window, cx);
        trial::focus_plugin_panel(self, window, cx);
        let room = touch::room(window);
        let window_width = f32::from(room.width);
        let height = f32::from(room.height);
        let was_high = std::mem::replace(&mut self.sidebar.window_height, height);
        // The keyboard of a device used by touch came or went: read at its end, the conversation stays there.
        if touch::on()
            && was_high > 0.
            && was_high != height
            && let Some(detail) = self.detail_mut().filter(|detail| detail.near_end())
        {
            detail.scroll_to_bottom();
        }
        let was_narrow = self.sidebar.narrow;
        self.sidebar.fit(window_width);
        // With nothing picked, the Reactions' screen opens a conversation on a computer's window alone.
        if self.sidebar.narrow != was_narrow && self.reactions_open() {
            self.sync_reactions(cx);
        }
        // The list beside the アカウント button goes with it as the window narrows: the drawer has none.
        if self.sidebar.narrow && self.accounts.open {
            self.close_accounts(cx);
        }
        self.sync_turn_sheet(cx.background_executor().now());
        if let Screen::Connected(live) = &self.screen
            && let Some(detail) = &live.detail
        {
            let conversation = matches!(live.route, Route::Session { .. }) && !self.panel_alone();
            detail.transcript_cache.sweep(conversation);
        }
        self.sync_accounts_page();
        self.top_of_page(cx);
        self.accounts.prepare_inputs(cx);
        if self.palette.is_none() && !self.modal_open() && self.detail_ref().is_none_or(|d| !d.viewing()) {
            self.focus_panel_file_input(window, cx);
        }
        // Asked behind the settings, it takes the keys once they close.
        if !trial::settings_modal_open(self) {
            self.focus_keyed_card(window, cx);
        }
        self.clone_palette_focus(window, cx);
        let on_tile = trial::item_tile_focused(self, window, cx);
        let card_takes_keys = self.card_takes_keys(cx);
        // A screen change can hide the focused field, leaving the keys with nowhere to go.
        let visible = self.visible_fields(cx);
        if !visible.iter().any(|&i| self.focus(i, cx).is_focused(window))
            && !self.code_focused(window, cx)
            && !self
                .additional_fields()
                .any(|f| f.read(cx).focus_handle(cx).is_focused(window))
            && !self.panel_image_focused(window)
            && !self.new_file_button_focused(window)
            && !self.revise_focused(window)
            && !self.terminal_focused(window)
            && !trial::panel_keeps_focus(self, window, cx)
            && !self.dialog_control_focused(window, cx)
            && !self.clone_palette_focused(window, cx)
            // Not once the home is left: its controls, no longer drawn, keep the focus and get no key.
            && !(matches!(&self.screen, Screen::Connected(live) if home::home_shown(live))
                && self.home_tiles.focused(window))
            && !self.notifications.focused(window, cx)
            && !self.settings.focused(window)
            && !self.screen_control_focused(window, cx)
            && !trial::plugin_views_focused(self, window, cx)
            && !self.edge_focus.has(window)
            && !on_tile
            && !reply_visuals::table_searched(window)
            && !self.in_docked_panel(window, cx)
            && !trial::file_encoding_focused(self, window, cx)
            && !trial::file_text_focused(self, window)
            // The list of the messages sent, the effort level's slider, the model list or the effort menu took the keys
            // from the field as it opened.
            && !(matches!(
                self.popover,
                Some(
                    Popover::SentPrompts
                        | Popover::EffortSlider
                        | Popover::Model
                        | Popover::Effort
                        | Popover::Tools
                        | Popover::Plus
                )
            ) && self.focus.is_focused(window))
            // So did a menu ([`Self::sync_menu_focus`]), as one opened by a key from the sidebar.
            && !(self.menu_keys && self.focus.is_focused(window))
            // The window has them for the card of what is asked.
            && !(card_takes_keys && self.focus.is_focused(window))
            && !self.toolbar_focus.has(window)
        {
            // gasho-web's settings put the keys in none of their fields by themselves: their search box lights as it is
            // clicked or tabbed to, and Esc leaves it.
            let settings = trial::settings_shown(self);
            match visible.first() {
                // The registration code is the first field of the pairing screen.
                _ if matches!(self.screen, Screen::Pair) && self.code.is_some() => {
                    if touch::on() {
                        // It takes the keys as it is touched, and has the keyboard up then.
                        if !self.focus.is_focused(window) {
                            window.focus(&self.focus, cx);
                        }
                    } else if let Some(code) = &self.code {
                        code.update(cx, |code, cx| code.focus(window, cx));
                    }
                }
                Some(&first) if !settings && !(card_takes_keys && first == INPUT) => {
                    window.focus(&self.focus(first, cx), cx)
                }
                // No field: the window's keys come here, for the shortcuts.
                _ if !self.focus.is_focused(window) => window.focus(&self.focus, cx),
                _ => {}
            }
        }
        self.sync_slash(cx);
        self.sync_placeholder(cx);
        self.sync_launch_placeholders(cx);
        self.clone_palette_frame(cx);
        let idle = self.task.is_none();
        let query = self.inputs[PALETTE].read(cx).text();
        if query != self.palette_query {
            query.clone_into(&mut self.palette_query);
            self.palette_scroll = palette::scroll();
            if let Some(active) = &mut self.palette {
                *active = 0;
            }
        }
        // The sidebar's list, beside the page or in the drawer once it is open: held while the pointer is over it, and
        // the row dragged under the pointer.
        let list = matches!(&self.screen, Screen::Connected(live) if !settings::replaces_list(&self.settings_page(live)))
            && (!self.sidebar.narrow || self.sidebar.drawer);
        if list {
            self.sorting_frame(window, cx);
        } else {
            self.list_gone();
        }
        self.tab_sorting_frame(window, cx);
        self.home_sorting_frame(window, cx);
        self.sidebar_items_sorting_frame(window, cx);
        trial::candidates_sorting_frame(self, window, cx);
        // Before the places the window is dragged by: on macOS they are the app's too.
        traffic_lights::lay(self, window);
        if let Screen::Connected(live) = &self.screen {
            // The row of the tabs begins these pages, at the window's top: the lists of the others' are beside it.
            let tabs_first = matches!(
                live.route,
                Route::Session { .. } | Route::Worktree { .. } | Route::PluginTab { .. }
            );
            #[cfg(feature = "just-chat")]
            let chat_stopped = just_chat::stopped(live).is_some();
            #[cfg(not(feature = "just-chat"))]
            let chat_stopped = false;
            // What is told over the page is at the window's top in its place.
            let told_over = live.protocol.is_some() || live.list_unread || self.notice.is_some() || chat_stopped;
            traffic_lights::new_page(tabs_first, told_over);
        }
        window_controls::new_page(cx);
        let page = div().id("root").relative().size_full().flex();
        let follow = std::mem::take(&mut self.palette_follow);
        let not_shown = self.session_not_shown(cx);
        let Screen::Connected(live) = &self.screen else {
            return page.child(auth::render(self, &self.screen, idle, cx));
        };
        // gasho-web's `disabled={offline}`: nothing is typed in the box while the working server is offline.
        let offline = live.open_session().is_some_and(|(m, _)| !m.connected);
        if self.inputs[INPUT].read(cx).is_read_only() != offline {
            self.inputs[INPUT].update(cx, |input, _| input.set_read_only(offline));
            if offline && self.inputs[INPUT].read(cx).focus_handle(cx).is_focused(window) {
                window.blur(cx);
            }
        }
        // On a device used by touch, the return key breaks the line, and the button sends.
        let ctrl_enter_send = (self.ctrl_enter_send && gasho_gpui::trial::CTRL_ENTER_SEND) || touch::on();
        if self.inputs[INPUT].read(cx).is_ctrl_enter_send() != ctrl_enter_send {
            self.inputs[INPUT].update(cx, |input, _| input.set_ctrl_enter_send(ctrl_enter_send));
        }
        let lists = self.lists(live);
        let main_width = self.room();
        // While the window is narrow, the files or the Git graph take the conversation's place, as on gasho-web.
        let alone = self.alone_panel(main_width, cx);
        let mut dock = self
            .dock_layout(main_width)
            .map(|layout| self.parts.docked(layout, main_width));
        let main = match (&live.route, &live.detail, alone) {
            // In its place also while the session is not shown: gasho-web draws the panels apart from the session.
            (Route::Session { .. }, Some(_), Some(alone)) => alone,
            // gasho-web's `SessionNotShown`, in place of the rest of the session's screen.
            (Route::Session { .. }, Some(_), _) if let Some(why) = &not_shown => {
                pages::render_session_not_shown(why, &self.tab_sort.stops, &self.parts.layers(), cx)
            }
            (Route::Session { .. }, Some(detail), None) => {
                let key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
                let pending = self.pending_inputs.get(&key).map_or(&[][..], Vec::as_slice);
                let outside_banner = live.open_session().and_then(|(m, s)| {
                    let folder = s.worktree.as_ref().map_or(s.cwd.as_str(), |w| w.path.as_str());
                    self.outside_banner_for(live, &m.id, folder)
                });
                let typing = self.focus(INPUT, cx).is_focused(window) && !detail.left_box;
                let focus_within = self.focus_within_box(window, cx);
                let view = detail::View {
                    header_open: self.header_open(),
                    controls_room: window_controls::shown() && !self.sidebar.narrow,
                    under_tabs: dock.take_if(|_| window_controls::shown()),
                    narrow: self.sidebar.narrow,
                    popover: self.popover,
                    // The lists show while the box has the focus: a click elsewhere puts them away until it is back.
                    slash: self.slash_matches(cx).filter(|_| typing),
                    emoji: self
                        .emoji_matches()
                        .zip(self.emoji_typed.as_ref().map(|t| t.name.len()))
                        .filter(|_| typing),
                    pending,
                    unsent: self.unsent_view(detail),
                    outside_banner,
                    page_query: Some(self.inputs[PAGE_QUERY].clone()),
                    layers: self.parts.layers(),
                    tabs: &self.tab_sort,
                    wide: room.width >= px(reply_card::WIDE),
                    tall: room.height,
                    toolbar: &self.toolbar_focus,
                    list_active: self.list_keys.active,
                    list_scroll: &self.list_keys.scroll,
                    plus: self.plus_items(),
                    focus_within,
                    panel: &self.panel,
                };
                let transcript = self.parts.transcript();
                let beside = self.dock_layout(main_width).filter(|dock| !dock.overlay);
                let footer_room = footer::Room {
                    width: main_width - beside.map_or(0., |dock| dock.width),
                    at_edge: beside.is_none(),
                };
                detail::render(live, detail, &self.inputs, view, transcript, footer_room, cx).into_any_element()
            }
            (Route::Worktree { machine, path }, _, _) => {
                // From all of them: narrowing the sidebar leaves the page open as it is.
                let key = worktree::key(machine, path);
                let entry = live.machines.list.worktrees().iter().find(|e| e.key == key);
                let outside_banner = self.outside_banner_for(live, machine, path);
                let layers = self.parts.layers();
                let narrow = self.sidebar.narrow;
                let (tabs, popover) = (&self.tab_sort, self.popover);
                pages::render_worktree(live, machine, entry, tabs, popover, outside_banner, layers, narrow, cx)
                    .into_any_element()
            }
            (Route::PluginTab { machine, path, .. }, _, _) => trial::plugin_tab_page(self, live, machine, path, cx),
            (Route::Devices, _, _) => {
                let viewport = f32::from(room.width);
                devices::render(
                    live,
                    &self.devices,
                    self.app_update(cx),
                    viewport,
                    main_width,
                    &self.parts.root_motion,
                    cx,
                )
                .into_any_element()
            }
            (Route::Plugins, _, _) => {
                plugins::render(live, &self.plugins, main_width, &self.parts.root_motion, window, cx).into_any_element()
            }
            // The list of the Reactions and a conversation, in place of the 「自動処理」 screen (4rtofl/Gasho.Epic#823).
            (Route::Automations, _, _) if reactions::shown(live) => {
                reactions::render(self, live, f32::from(room.width), main_width, cx)
            }
            (Route::Automations, _, _) => {
                automations::render(live, &self.automations, main_width, self.sidebar.narrow, cx).into_any_element()
            }
            #[cfg(feature = "just-chat")]
            (Route::JustChat, _, _) => just_chat::render(self, live, f32::from(room.width), cx),
            #[cfg(feature = "canary")]
            (Route::Plugin(_), _, _) => trial::plugin_page(self, main_width, window, cx),
            (Route::Settings, _, _) => settings::render(&self.settings_page(live), cx),
            (Route::Accounts, _, _) => accounts::render_page(self, live, self.sidebar.narrow, cx),
            (Route::Home | Route::Session { .. }, _, _) => {
                home::render_home(live, self, main_width, window, cx).into_any_element()
            }
        };
        #[cfg(feature = "just-chat")]
        let chat_stopped =
            just_chat::stopped(live).map(|text| pages::render_chat_stopped(text, self.sidebar.narrow, cx));
        #[cfg(not(feature = "just-chat"))]
        let chat_stopped = None::<gpui::Empty>;
        // The page of a session not shown has no row of tabs to have it under.
        let dock = match (dock, self.dock_layout(main_width)) {
            (Some(dock), Some(layout)) if window_controls::shown() => Some(dock_panel::lowered(dock, layout)),
            (dock, _) => dock,
        };
        // One over the page keeps the mouse for itself.
        let beside = self.dock_layout(main_width).filter(|dock| !dock.overlay);
        let main = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(
                live.protocol
                    .map(|mismatch| pages::render_protocol(mismatch, &live.route, self.sidebar.narrow, cx)),
            )
            .children(
                live.list_unread
                    .then(|| pages::render_list_unread(live, self.sidebar.narrow)),
            )
            .children(
                self.notice
                    .clone()
                    .map(|notice| pages::render_notice(notice, self.sidebar.narrow, cx)),
            )
            .children(chat_stopped)
            // On macOS, beside the folded sidebar, a page with no row of tabs is under a row of the window's buttons.
            .children(traffic_lights::band())
            .when(self.sidebar.narrow && !trial::panel_has_bar(self), |b| {
                b.child(sidebar::render_top_bar(
                    matches!(live.link, Link::Online),
                    self.top_bar(live, cx),
                    &self.sidebar.stops,
                    cx,
                ))
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .flex()
                    .child(main)
                    .children(window_controls::top("page-drag", beside.map_or(0., |dock| dock.width)))
                    .children(dock),
            );
        let palette = self.palette.map(|active| {
            let palette = lists.palette(self, live);
            let found = palette.found(&self.palette_query);
            let active = active.min(found.len().saturating_sub(1));
            palette::render(
                palette.entries.clone(),
                found,
                active,
                self.inputs[PALETTE].clone(),
                &self.palette_scroll,
                follow,
                room,
                &self.parts.palette_motion,
                cx,
            )
        });
        let turn_sheet = session_pages::turn_sheet(live, &self.inputs[PAGE_QUERY], &self.parts.root_motion, window, cx);
        let desktop = room.width >= px(plugins_grid::DESKTOP);
        let modal = match (&live.dialog, live.launcher_at(LaunchPlacement::Modal)) {
            (Some(dialogs::Dialog::ClonePalette(d)), _) => Some(clone_palette::render(
                live,
                d,
                &self.inputs[CLONE_QUERY],
                room,
                &self.parts.modal_motion,
                cx,
            )),
            (Some(dialogs::Dialog::PluginDetail(id)), _) => {
                Some(plugins_grid::detail(live, &self.plugins, id, desktop, cx))
            }
            (Some(dialog), _) => Some(dialogs::render(
                live,
                dialog,
                &self.inputs,
                &self.dialog_focus,
                &self.parts.modal_motion,
                cx,
            )),
            (None, Some(launcher)) => Some(launcher::render(
                live,
                launcher,
                &self.inputs,
                &self.dialog_focus,
                &self.parts.modal_motion,
                self.sidebar.window_width,
                cx,
            )),
            (None, None) => None,
        };
        let under_modal = (live.dialog.as_ref().and_then(dialogs::Dialog::over_detail))
            .map(|id| plugins_grid::detail(live, &self.plugins, id, desktop, cx));
        let menu = self.menu.as_ref().map(|menu| dialogs::render_menu(live, menu, cx));
        // Before the sidebar, whose filter menu is deferred after it.
        let page = page.when(
            menu.is_some() || self.sidebar.menu_open() || self.reactions.more_open,
            |b| b.child(dialogs::menu_backdrop(window, cx)),
        );
        // Beside the page, or, in a window narrower than [`sidebar::NARROW`], a drawer over it that egpui draws: the
        // viewers and the accounts, which `Shell` draws after the conversation, lie under it as they do over the page.
        let page = page
            .child(
                div()
                    .relative()
                    .h_full()
                    .flex_none()
                    .flex()
                    .map(|b| match traffic_lights::corner() {
                        // On macOS, the folded sidebar, and its line, begin under the window's three buttons.
                        Some(corner) => b.flex_col().child(corner).child(
                            div()
                                .debug_selector(|| "sidebar-beside".into())
                                .flex_1()
                                .min_h_0()
                                .flex()
                                .child(sidebar::render(self, live, self.accounts.shown(), cx)),
                        ),
                        None => b.child(sidebar::render(self, live, self.accounts.shown(), cx)),
                    })
                    .when(!self.sidebar.collapsed && !self.sidebar.narrow, |b| {
                        b.child(resize_edge::render(resize_edge::Pane::Sidebar, self, window, cx))
                    }),
            )
            .child(main);
        page.children(turn_sheet)
            .children(under_modal)
            .children(modal)
            .children(menu)
            .children(palette)
    }
}

/// Whether the work going on says how long it has been going on: what it says changes each second.
fn timed(working: Option<&Working>) -> bool {
    working.is_some_and(|work| work.started_at.is_some())
}

/// The key of the worktree whose page or session is open, when the sidebar lists it.
fn open_worktree_key(live: &Live, entries: &[WorktreeEntry]) -> Option<String> {
    route_worktree_key(live)
        .flatten()
        .filter(|key| entries.iter().any(|e| e.key == *key))
}

/// The key of the worktree whose page or session the route opens: `Some(None)` for a screen of no worktree, `None`
/// for a session not known yet.
fn route_worktree_key(live: &Live) -> Option<Option<String>> {
    match &live.route {
        Route::Worktree { machine, path } | Route::PluginTab { machine, path, .. } => {
            Some(Some(worktree::key(machine, path)))
        }
        Route::Session { machine, session_id } => {
            let (_, session) = live.machines.session(machine, session_id)?;
            let path = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
            Some(Some(worktree::key(machine, path)))
        }
        Route::Home | Route::Devices | Route::Plugins | Route::Automations | Route::Settings | Route::Accounts => {
            Some(None)
        }
        #[cfg(feature = "just-chat")]
        Route::JustChat => Some(None),
        #[cfg(feature = "canary")]
        Route::Plugin(_) => Some(None),
    }
}

/// The notifications of the home screen.
impl Root {
    fn window_activation_changed(&mut self, active: bool, cx: &mut Context<Self>) {
        self.window_active = active;
        if active {
            anim::read_reduced_motion(cx);
            self.reconnect_now(cx);
        } else {
            focus_ring::keys_gone(cx);
            // What is dragged is let go where it is, as gasho-web's `onBlur`: the button's release may go elsewhere.
            self.release_sorted(cx);
            self.release_tab(cx);
            self.release_home_tile(cx);
            self.release_sidebar_item(cx);
            trial::plugin_keys_let_go(self, cx);
            trial::release_candidate(self, cx);
        }
        self.mark_open_session_read(cx);
    }

    fn mark_open_session_read(&mut self, cx: &mut Context<Self>) {
        if self.window_active
            && let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            let ids = live.unread_for_open_session();
            if !ids.is_empty() {
                self.mark_read(ids, cx);
            }
        }
    }

    /// Marks notifications read, on every client: gasho-hub tells them all. Whether it was sent.
    fn mark_read(&mut self, ids: Vec<String>, cx: &mut Context<Self>) -> bool {
        cx.notify();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        match live.send(&ClientToHub::NotificationRead { ids }) {
            Ok(()) => true,
            Err(e) => {
                self.notice = Some(e.to_string().into());
                false
            }
        }
    }

    /// Opens the session a notification is of, which is then read: from under an image or a file open over it too.
    fn open_notification(&mut self, id: &str, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        self.mark_read(vec![id.to_owned()], cx);
        self.close_viewer(cx);
        self.open_session(machine, session_id, cx);
    }

    /// What a click on the desktop notification of `notification` does, called on the notification's thread: brings
    /// the app to the front and opens the session it is of (gasho-web's `gasho.open`).
    fn on_notification_clicked(
        notification: &GashoNotification,
        cx: &mut Context<Self>,
    ) -> impl FnOnce() + Send + 'static {
        let (clicked, click) = async_channel::bounded::<()>(1);
        let (id, machine, session_id) = (
            notification.id.clone(),
            notification.machine.clone(),
            notification.session_id.clone(),
        );
        cx.spawn(async move |this, cx| {
            if click.recv().await.is_ok() {
                this.update(cx, |this, cx| {
                    desktop_notices::bring_to_front(desktop_notices::ON_WINDOWS, cx);
                    this.open_notification(&id, &machine, &session_id, cx);
                })
                .ok();
            }
        })
        .detach();
        move || {
            clicked.try_send(()).ok();
        }
    }
}

/// What the sidebar's rows and the palette's commands are worked out from: [`Lists`] is worked out again once any of
/// it changes.
struct ListInputs {
    machines: u64,
    headings: Option<Vec<WorktreeHeading>>,
    plugins: Vec<PluginInfo>,
    online: bool,
    route: Route,
    narrow: bool,
    collapsed: bool,
    grouping: Grouping,
    placing: Vec<(String, Option<String>)>,
    order: Vec<String>,
    repos: HashSet<String>,
    unnested: bool,
    folded: HashSet<String>,
    folded_groups: BTreeMap<Grouping, Vec<String>>,
    group_order: BTreeMap<Grouping, Vec<String>>,
    row_order: BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
    held: Option<sidebar::sorting::Held>,
    /// [`session_tabs::unread_notified`]: with the machines, which of the palette's dots are bells.
    unread: Vec<(String, String)>,
    /// [`Machines::failures`]: with the machines, which of them have the mark of an error.
    failures: HashSet<(String, String)>,
    /// The order of the sidebar's items the palette lists its pages in, while the trial feature `sidebar-items` is on.
    sidebar_items: Option<gasho_gpui::state::SidebarItems>,
    /// [`reactions::shown`]: the palette has 「Reactions」 in place of 「自動処理」.
    reactions: bool,
    /// The one the headings and the palette's commands are in.
    language: &'static i18n::Language,
    /// [`trial::plugin_list_made`]: the palette goes through the rows of the sidebar's list.
    plugin_list: Option<u64>,
}

impl ListInputs {
    fn of(root: &Root, live: &Live) -> Self {
        let sidebar = &root.sidebar;
        Self {
            machines: live.machines.list.version(),
            headings: headings(live).map(<[_]>::to_vec),
            plugins: live.machines.plugins.clone(),
            online: matches!(live.link, Link::Online),
            route: live.route.clone(),
            narrow: sidebar.narrow,
            collapsed: sidebar.collapsed,
            grouping: sidebar.grouping,
            placing: sidebar
                .placing
                .iter()
                .map(|p| (p.key.clone(), p.heading.clone()))
                .collect(),
            order: sidebar.order.clone(),
            repos: sidebar.repos.clone(),
            unnested: sidebar.unnested,
            folded: sidebar.folded.clone(),
            folded_groups: sidebar.folded_groups.clone(),
            group_order: sidebar.group_order.clone(),
            row_order: sidebar.row_order.clone(),
            held: sidebar.held.clone(),
            unread: session_tabs::unread_notified(&live.machines)
                .map(|(machine, session_id)| (machine.to_owned(), session_id.to_owned()))
                .collect(),
            failures: live.machines.failures().clone(),
            sidebar_items: sidebar::items::kept(live).cloned(),
            reactions: reactions::shown(live),
            language: i18n::in_use(),
            plugin_list: trial::plugin_list_made(root, live),
        }
    }

    /// Whether `root` and `live` are still as these were taken from them, compared in place, so that nothing is copied
    /// while they are.
    fn hold_for(&self, root: &Root, live: &Live) -> bool {
        let Self {
            machines,
            headings: kept_headings,
            plugins,
            online,
            route,
            narrow,
            collapsed,
            grouping,
            placing,
            order,
            repos,
            unnested,
            folded,
            folded_groups,
            group_order,
            row_order,
            held,
            unread,
            failures,
            sidebar_items,
            reactions,
            language,
            plugin_list,
        } = self;
        let sidebar = &root.sidebar;
        *machines == live.machines.list.version()
            && *reactions == reactions::shown(live)
            && *language == i18n::in_use()
            && *plugin_list == trial::plugin_list_made(root, live)
            && sidebar_items.as_ref() == sidebar::items::kept(live)
            && kept_headings.as_deref() == headings(live)
            && *plugins == live.machines.plugins
            && *online == matches!(live.link, Link::Online)
            && *route == live.route
            && *narrow == sidebar.narrow
            && *collapsed == sidebar.collapsed
            && *grouping == sidebar.grouping
            && placing.len() == sidebar.placing.len()
            && placing
                .iter()
                .zip(&sidebar.placing)
                .all(|((key, heading), p)| *key == p.key && *heading == p.heading)
            && *order == sidebar.order
            && *repos == sidebar.repos
            && *unnested == sidebar.unnested
            && *folded == sidebar.folded
            && *folded_groups == sidebar.folded_groups
            && *group_order == sidebar.group_order
            && *row_order == sidebar.row_order
            && *held == sidebar.held
            && failures == live.machines.failures()
            && unread
                .iter()
                .map(|(machine, session_id)| (machine.as_str(), session_id.as_str()))
                .eq(session_tabs::unread_notified(&live.machines))
    }
}

/// The sidebar's rows as it shows them, and the palette's commands once it is opened, kept by [`Root::lists`].
struct Lists {
    /// The repositories the list can be narrowed to, and the keys of those it is narrowed to.
    repos: Vec<worktree::RepoChoice>,
    narrowed: HashSet<String>,
    entries: Arc<Vec<WorktreeEntry>>,
    open: Option<String>,
    rows: Vec<Row>,
    groups: Vec<Group>,
    palette: OnceCell<Palette>,
}

/// The palette's commands, and the rows of them the last search shows.
struct Palette {
    entries: Rc<Vec<PaletteEntry>>,
    index: PaletteIndex,
    found: RefCell<Option<(String, Rc<Vec<usize>>)>>,
}

impl Lists {
    /// The key of the worktree under (`step` 1) or over (-1) the open one, as the sidebar shows them; the first or the
    /// last while none of them is open. None past the ends (gasho-web's `rowFrom`).
    fn worktree_from(&self, step: isize) -> Option<&str> {
        let keys: Vec<&str> = self
            .rows
            .iter()
            .chain(self.groups.iter().flat_map(|group| &group.rows))
            .map(|r| self.entries[r.index].key.as_str())
            .collect();
        let at = self.open.as_deref().and_then(|o| keys.iter().position(|k| *k == o));
        match at {
            Some(at) => at.checked_add_signed(step).and_then(|i| keys.get(i)).copied(),
            None if step > 0 => keys.first().copied(),
            None => keys.last().copied(),
        }
    }

    fn of(root: &Root, live: &Live) -> Self {
        let all = live.machines.list.worktrees();
        let repos = worktree::repo_choices(all);
        let narrowed = worktree::narrowed(&repos, &root.sidebar.repos);
        let entries = root.sidebar_entries(live, &narrowed);
        let open = open_worktree_key(live, &entries);
        let (rows, groups) = root.sidebar_rows(live, &entries, open.as_deref());
        Self {
            repos,
            narrowed,
            entries,
            open,
            rows,
            groups,
            palette: OnceCell::new(),
        }
    }

    fn palette(&self, root: &Root, live: &Live) -> &Palette {
        self.palette.get_or_init(|| {
            let entries = root.palette_entries(live, self);
            Palette {
                index: PaletteIndex::new(entries.iter().map(|e| &e.item)),
                entries: Rc::new(entries),
                found: RefCell::new(None),
            }
        })
    }
}

impl Palette {
    /// The rows `query` shows, in the palette's order.
    fn found(&self, query: &str) -> Rc<Vec<usize>> {
        let mut found = self.found.borrow_mut();
        match &*found {
            Some((kept, rows)) if kept == query => rows.clone(),
            _ => {
                let rows = Rc::new(self.index.shown(query));
                *found = Some((query.to_owned(), rows.clone()));
                rows
            }
        }
    }
}

/// The sidebar, the shortcuts and the command palette.
impl Root {
    /// The sidebar's rows and the palette's commands, worked out again only once what they come from changes.
    fn lists(&self, live: &Live) -> Rc<Lists> {
        if let Some((inputs, lists)) = &*self.lists.borrow()
            && inputs.hold_for(self, live)
        {
            return lists.clone();
        }
        let lists = Rc::new(Lists::of(self, live));
        *self.lists.borrow_mut() = Some((ListInputs::of(self, live), lists.clone()));
        lists
    }

    /// The keys of the repositories the list is narrowed to ([`worktree::narrowed`]).
    fn narrowed(&self, live: &Live) -> HashSet<String> {
        worktree::narrowed(
            &worktree::repo_choices(live.machines.list.worktrees()),
            &self.sidebar.repos,
        )
    }

    /// `entries`, not nested under those they were started from while "worktree を入れ子にする" is off.
    fn nested(&self, mut entries: Vec<WorktreeEntry>) -> Vec<WorktreeEntry> {
        if self.sidebar.unnested {
            for entry in &mut entries {
                entry.launched_from = None;
            }
        }
        entries
    }

    /// The sidebar's rows, from `lists`.
    fn shown_list<'a>(&'a self, live: &'a Live, lists: &'a Lists) -> sidebar::List<'a> {
        sidebar::List {
            entries: &lists.entries,
            rows: &lists.rows,
            groups: &lists.groups,
            grouping: self.shown_grouping(live),
            manual_offered: headings(live).is_some(),
            open: lists.open.as_deref(),
            repos: &lists.repos,
            narrowed: &lists.narrowed,
            several: live.machines.list.len() > 1,
            selection: &self.sidebar.selection,
            removals: &live.remove_in_turn,
            ordered: self.has_order(self.shown_grouping(live)),
        }
    }

    /// The grouping the sidebar shows: the one picked, but the worktrees ungrouped while 「手で決めた状態」 is picked
    /// and gasho-hub keeps no headings (an older one), as in Web.
    fn shown_grouping(&self, live: &Live) -> Grouping {
        match self.sidebar.grouping {
            Grouping::Manual if headings(live).is_none() => Grouping::Flat,
            grouping => grouping,
        }
    }

    fn sidebar_entries(&self, live: &Live, narrowed: &HashSet<String>) -> Arc<Vec<WorktreeEntry>> {
        let grouping = self.shown_grouping(live);
        let all = live.machines.list.shared_worktrees();
        let ordered = grouping == Grouping::Flat && (self.sidebar.held.is_some() || !self.sidebar.order.is_empty());
        let placing = grouping == Grouping::Manual && !self.sidebar.placing.is_empty();
        if !ordered && !placing && narrowed.is_empty() && !self.sidebar.unnested {
            return all.clone();
        }
        let mut entries = all.to_vec();
        if grouping == Grouping::Manual {
            // A row dropped under another heading shows there while gasho-hub has not answered yet.
            for placing in &self.sidebar.placing {
                if let Some(entry) = entries.iter_mut().find(|e| e.key == placing.key) {
                    entry.heading = placing.heading.clone();
                }
            }
        }
        let entries = if grouping == Grouping::Flat {
            self.in_order(entries)
        } else {
            entries
        };
        Arc::new(self.nested(worktree::narrow(entries, narrowed)))
    }

    /// `entries` as held, then in the order dragged into.
    fn in_order(&self, entries: Vec<WorktreeEntry>) -> Vec<WorktreeEntry> {
        let held = self.sidebar.held.as_ref().map_or(&[][..], |h| h.order.as_slice());
        worktree::arrange(worktree::arrange(entries, held), &self.sidebar.order)
    }

    /// What puts the categories of `grouping` and their rows in order: the orders dragged into, and `held`.
    fn order_of<'a>(
        &'a self,
        live: &'a Live,
        grouping: Grouping,
        held: Option<&'a [grouping::Held]>,
    ) -> grouping::Order<'a> {
        static NONE: BTreeMap<String, Vec<String>> = BTreeMap::new();
        grouping::Order {
            headings: headings(live).unwrap_or_default(),
            categories: self.sidebar.group_order.get(&grouping).map_or(&[], Vec::as_slice),
            rows: self.sidebar.row_order.get(&grouping).unwrap_or(&NONE),
            held,
        }
    }

    fn sidebar_rows(&self, live: &Live, entries: &[WorktreeEntry], open: Option<&str>) -> (Vec<Row>, Vec<Group>) {
        let grouping = self.shown_grouping(live);
        if grouping == Grouping::Flat {
            return (worktree::rows(entries, &self.sidebar.folded, open), Vec::new());
        }
        let groups = grouping::groups(
            grouping,
            entries,
            live.machines.list.len() > 1,
            self.sidebar.folded_groups.get(&grouping).map_or(&[], Vec::as_slice),
            &self.sidebar.folded,
            open,
            self.order_of(
                live,
                grouping,
                self.sidebar
                    .held
                    .as_ref()
                    .and_then(|h| h.categories.as_ref())
                    .filter(|(held, _)| *held == grouping)
                    .map(|(_, categories)| categories.as_slice()),
            ),
        );
        (Vec::new(), groups)
    }

    /// What gasho-hub answered to a `worktree.place`: the row goes back where it was when it was refused.
    fn place_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(at) = self.sidebar.placing.iter().position(|p| p.request_id == request_id) else {
            return;
        };
        let placing = self.sidebar.placing.remove(at);
        if !result.ok {
            self.unplace_held(&placing);
            self.sidebar.refused.push(Refused {
                key: placing.key,
                reason: why_failed(result).into_owned(),
                drop: placing.drop,
            });
        }
        self.tell_refused(cx);
        cx.notify();
    }

    /// Tells under the worktrees' heading, for [`MOVE_ERROR`], that the worktrees `refused` could not be put under
    /// another heading, and why: as gasho-web's `moveRow`, 「<name>」「<name>」を移せませんでした（<reason>、<reason>）。
    fn show_move_error(&mut self, refused: &[Refused], cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let worktrees = live.machines.list.worktrees();
        let mut names = String::new();
        let mut reasons: Vec<&str> = Vec::new();
        for r in refused {
            let title = worktrees
                .iter()
                .find(|e| e.key == r.key)
                .map_or(r.key.as_str(), WorktreeEntry::title);
            names = if names.is_empty() {
                i18n::text_with("app-worktree-not-moved-first", [("worktree", title.into())])
            } else {
                i18n::text_with(
                    "app-worktree-not-moved-next",
                    [("worktrees", names.into()), ("worktree", title.into())],
                )
            };
            if !reasons.contains(&r.reason.as_str()) {
                reasons.push(&r.reason);
            }
        }
        self.tell_move_error(
            i18n::text_with(
                "app-worktree-not-moved",
                [("worktrees", names.into()), ("reason", i18n::listed(reasons).into())],
            ),
            cx,
        );
    }

    /// Tells `text` under the list's heading, for [`MOVE_ERROR`].
    fn tell_move_error(&mut self, text: String, cx: &mut Context<Self>) {
        let clear = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MOVE_ERROR).await;
            this.update(cx, |this, cx| {
                this.sidebar.move_error = None;
                cx.notify();
            })
            .ok();
        });
        self.sidebar.move_error = Some((text.into(), clear));
    }

    /// The worktrees of all working servers, as held, and in the order dragged into where there is one.
    fn arranged(&self, live: &Live) -> Vec<WorktreeEntry> {
        self.in_order(live.machines.list.worktrees().to_vec())
    }

    /// Keeps the worktrees with sessions, so that they stay in the list once their sessions are gone, as gasho-web's
    /// `rememberWorktrees`; the list lists those kept.
    fn remember_worktrees(&mut self) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.machines.list.kept() != &self.sidebar.kept {
            live.machines.list.keep(self.sidebar.kept.clone());
        }
        let Some(kept) = self.sidebar.kept.with(live.machines.list.worktrees()) else {
            return;
        };
        live.machines.list.keep(kept.clone());
        self.sidebar.kept = kept;
        // Not written, they are kept while the app runs, as gasho-web keeps them for the page's view.
        self.write_sidebar().ok();
    }

    /// Takes the worktree `key` removed off the list: it shows again while it has sessions.
    pub(super) fn forget_worktree(&mut self, key: &str) {
        let Some(kept) = self.sidebar.kept.without(key) else {
            return;
        };
        if let Screen::Connected(live) = &mut self.screen {
            live.machines.list.keep(kept.clone());
        }
        self.sidebar.kept = kept;
        self.write_sidebar().ok();
    }

    /// Keeps how the sidebar was left, so that the app opens it the same next time, and tells when it cannot.
    fn keep_sidebar(&mut self) {
        if let Err(e) = self.write_sidebar() {
            self.notice = Some(i18n::text_with("app-sidebar-not-kept", [("error", e.into())]).into());
        }
    }

    /// Writes how the sidebar was left into `gpui.json`, unless it is written so already.
    fn write_sidebar(&mut self) -> Result<(), String> {
        let sorted = |set: &HashSet<String>| {
            let mut keys: Vec<String> = set.iter().cloned().collect();
            keys.sort();
            keys
        };
        let sidebar = config::Sidebar {
            width: (self.sidebar.width != sidebar::WIDTH).then_some(self.sidebar.width.round() as u16),
            repos: sorted(&self.sidebar.repos),
            unnested: self.sidebar.unnested,
            order: self.sidebar.order.clone(),
            folded: sorted(&self.sidebar.folded),
            reactions_folded: self.sidebar.reactions_folded,
            item_tiles: self.sidebar.item_tiles,
            grouping: self.sidebar.grouping,
            folded_groups: self.sidebar.folded_groups.clone(),
            plugin_lists: self.sidebar.plugin_lists.clone(),
            group_order: self.sidebar.group_order.clone(),
            row_order: self.sidebar.row_order.clone(),
            heading_order: BTreeMap::new(),
            kept: self.sidebar.kept.clone(),
            last_opened: self.last_opened.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            selected: self.selected.clone(),
            selected_tab: self.selected_tab.clone(),
        };
        if self.kept_sidebar.as_ref() == Some(&sidebar) {
            return Ok(());
        }
        let save = |sidebar: &config::Sidebar| -> Result<(), String> {
            let path = self.path.as_ref().map_err(Clone::clone)?;
            let mut saved = config::load(path)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| i18n::text("settings-file-missing").into_owned())?;
            if saved.sidebar == *sidebar {
                return Ok(());
            }
            saved.sidebar = sidebar.clone();
            config::save(path, &saved).map_err(|e| e.to_string())
        };
        save(&sidebar)?;
        self.kept_sidebar = Some(sidebar);
        Ok(())
    }

    /// What the settings screen is drawn from.
    fn settings_page<'a>(&'a self, live: &'a Live) -> settings::Page<'a> {
        settings::Page {
            live,
            size: self.chat_text_size,
            notify: &self.notify,
            ctrl_enter_send: self.ctrl_enter_send,
            #[cfg(feature = "canary")]
            picked_theme: self.picked_theme,
            #[cfg(feature = "canary")]
            language: &self.language,
            settings: &self.settings,
            inputs: &self.inputs,
            narrow: trial::settings_narrow(&self.sidebar),
            width: self.room(),
            plugins: &self.plugins,
            sidebar: &self.sidebar,
        }
    }

    fn go(&mut self, route: Route, cx: &mut Context<Self>) {
        if trial::go_over(self, &route, cx) {
            return;
        }
        let from = self.place();
        self.show_route(route, cx);
        self.passed(from);
    }

    fn show_route(&mut self, route: Route, cx: &mut Context<Self>) {
        if let Route::Session { machine, session_id } = &route {
            let (machine, session_id) = (machine.clone(), session_id.clone());
            self.show_session(&machine, &session_id, route, cx);
            return;
        }
        self.reactions.show_run = None;
        self.keep_draft(cx);
        #[cfg(feature = "canary")]
        self.browser_goes_with_session();
        self.close_panel(cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        // The home's own form goes with the home, as gasho-web's goes once another page shows in its place.
        if route != Route::Home || live.route != Route::Home {
            live.leave_launcher();
        } else {
            live.launcher.take_if(|l| !l.busy());
        }
        let hid = live.hide_detail();
        live.sync_watch();
        if hid {
            Self::forget_hidden_later(cx);
        }
        if route != Route::Devices {
            self.devices.leave();
        }
        if route != Route::Plugins {
            self.plugins_leave(cx);
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        #[cfg(feature = "just-chat")]
        if route == Route::JustChat {
            live.chat.enter();
        }
        // The settings open at their list. Opened from another screen, they go back to it, and what was searched for
        // there before is let go.
        let entering_settings = route == Route::Settings && live.route != Route::Settings;
        // The 「自動処理」 screen reads its record again, and forgets what it showed, as it is opened from another.
        let entering_automations = route == Route::Automations && live.route != Route::Automations;
        let reactions_shown = reactions::shown(live);
        let to_automations = route == Route::Automations;
        if route == Route::Settings {
            self.settings.nav.open(entering_settings.then(|| live.route.clone()));
        }
        if entering_automations {
            live.reaction_records.retry_failed();
        }
        if live.route != route {
            live.worktree_history = History::default();
            live.tab_launch_error = None;
            live.drop_hidden_launch(&route);
            live.route = route;
            self.popover = None;
            self.dismissed = None;
        }
        let (devices, plugins) = (live.route == Route::Devices, live.route == Route::Plugins);
        let settings = live.route == Route::Settings;
        if devices {
            self.devices_reload(cx);
        }
        if settings {
            self.plugin_fields(cx);
        }
        if plugins {
            self.request_catalog(false, cx);
        }
        if entering_settings {
            self.set_value(SETTINGS_QUERY, "", cx);
        }
        if entering_automations {
            self.automations.enter(reactions_shown, cx);
            self.sync_automation_runs(cx);
        }
        // The Reactions' screen opens the conversation it shows, which went as the route changed.
        if to_automations {
            self.sync_reactions(cx);
        }
        if self.select_open() {
            self.keep_sidebar();
        }
        #[cfg(feature = "just-chat")]
        self.chat_sync(cx);
        cx.notify();
    }

    /// The pages back at their tops as another shows, as gasho-web's `main`, which they all scroll in: before a page
    /// scrolls to a part of itself as it is drawn (the devices' updates, a plugin's settings).
    fn top_of_page(&mut self, cx: &mut Context<Self>) {
        // A page that came to be behind the settings is, once they close.
        if trial::settings_modal_open(self) {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let category = self.settings.category().filter(|_| live.route == Route::Settings);
        if self
            .drawn_page
            .as_ref()
            .is_some_and(|drawn| drawn.route == live.route && drawn.category == category)
        {
            return;
        }
        self.drawn_page = Some(ShownPage {
            route: live.route.clone(),
            category,
        });
        for scroll in [&self.home_scroll, &self.devices.scroll, &self.settings.scroll] {
            scroll.set_offset(gpui::Point::default());
        }
        // Nor is the keyboard of a device used by touch up, until a field of the page is touched.
        if touch::on() {
            for input in &self.inputs {
                input.update(cx, |input, _| input.set_touched(false));
            }
        }
    }

    /// Takes the worktree the route opens as the one to open again when the app starts. Returns whether it changed.
    fn select_open(&mut self) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        // A session not known yet leaves the one before: its worktree is not known either.
        let Some(key) = route_worktree_key(live) else {
            return false;
        };
        let tab = match &live.route {
            Route::PluginTab { view, .. } => Some(view.clone()),
            _ => None,
        };
        let changed = self.selected != key || self.selected_tab != tab;
        self.selected = key;
        self.selected_tab = tab;
        changed
    }

    /// Opens again the worktree open when the app was left, with the session it had open: the home stays when it is
    /// gone, its working server is not connected, or something else was opened meanwhile.
    fn restore_selected(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.route != Route::Home || live.launcher.is_some() {
            return;
        }
        let entries = live.machines.list.worktrees();
        let Some(entry) = worktree::to_restore(entries, self.selected.as_deref()) else {
            return;
        };
        let key = entry.key.clone();
        let tab = self.selected_tab.clone().map(|view| Route::PluginTab {
            machine: entry.machine_id.clone(),
            path: entry.path.clone(),
            view,
        });
        // The place the app starts at, as gasho-web's page loaded: none before it.
        self.replacing(cx, |this, cx| match tab {
            Some(tab) => this.go(tab, cx),
            None => this.open_worktree(&key, cx),
        });
    }

    /// Opens a worktree of the sidebar: the session it had open last, or the one used last, or its page without one.
    fn open_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(entry) = live.machines.list.worktrees().iter().find(|e| e.key == key).cloned() else {
            return;
        };
        // Opened without Shift: the rows selected together are let go, and a range starts from this one.
        self.sidebar.selection.clear();
        self.sidebar.range_start = Some(key.to_owned());
        let route = match entry.session_to_open(self.last_opened.get(key).map(String::as_str)) {
            Some(session_id) => Route::Session {
                machine: entry.machine_id.clone(),
                session_id: session_id.to_owned(),
            },
            None => Route::Worktree {
                machine: entry.machine_id.clone(),
                path: entry.path.clone(),
            },
        };
        self.go(route, cx);
    }

    /// The keys of the worktrees' rows as the sidebar shows them, and the key of the open one among them.
    fn shown_worktrees(&self, live: &Live) -> (Vec<String>, Option<String>) {
        let lists = self.lists(live);
        let keys = lists
            .rows
            .iter()
            .chain(lists.groups.iter().flat_map(|group| &group.rows))
            .map(|r| lists.entries[r.index].key.clone())
            .collect();
        (keys, lists.open.clone())
    }

    /// Opens the worktree under (`step` 1) or over (-1) the open one, as the sidebar shows them; the first or the last
    /// from elsewhere. It stops at the ends.
    fn move_worktree(&mut self, step: isize, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if let Some(next) = trial::session_from(self, live, step) {
            if let Some((machine, session_id)) = next {
                self.open_session(&machine, &session_id, cx);
            }
            return;
        }
        let next = self.lists(live).worktree_from(step).map(str::to_owned);
        if let Some(key) = next {
            self.open_worktree(&key, cx);
        }
    }

    /// A worktree's row pressed with Shift: the rows from the one opened last from the sidebar (or the open one) to it
    /// are selected, as in Web.
    fn select_worktrees_to(&mut self, key: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let (shown, open) = self.shown_worktrees(live);
        let start = [self.sidebar.range_start.clone(), open]
            .into_iter()
            .flatten()
            .find(|k| shown.contains(k))
            .unwrap_or_else(|| key.to_owned());
        self.sidebar.selection = worktree::range(&shown, &start, key).into_iter().collect();
        self.sidebar.range_start = Some(start);
        cx.notify();
    }

    /// The worktrees selected together, in the order the sidebar shows them.
    fn selected_worktrees(&self, live: &Live) -> Vec<String> {
        let (shown, _) = self.shown_worktrees(live);
        shown
            .into_iter()
            .filter(|k| self.sidebar.selection.contains(k))
            .collect()
    }

    fn clear_worktree_selection(&mut self, cx: &mut Context<Self>) {
        self.sidebar.selection.clear();
        cx.notify();
    }

    /// Folds the sidebar to its icons or unfolds it; while the window is narrow, opens or closes the drawer instead.
    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar.close_menus();
        if self.sidebar.narrow {
            self.sidebar.drawer = !self.sidebar.drawer;
        } else {
            self.sidebar.collapsed = !self.sidebar.collapsed;
            self.sidebar.edge.cancel();
            self.sidebar.tip.go();
        }
        cx.notify();
    }

    fn open_drawer(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.narrow && !self.sidebar.drawer {
            self.sidebar.drawer = true;
            // The command palette opens it from over a file too, which would go on with the keys under it.
            if let Some(detail) = self.detail_mut().filter(|detail| trial::viewing_file(detail)) {
                detail.stop_viewing();
            }
            cx.notify();
        }
    }

    fn run_sidebar_command(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.narrow {
            self.open_drawer(cx);
        } else {
            self.toggle_sidebar(cx);
        }
    }

    fn close_drawer(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.drawer {
            self.sidebar.drawer = false;
            self.sidebar.close_menus();
            cx.notify();
        }
    }

    /// A page of the sidebar was picked: it opens, and the drawer it was picked in closes.
    fn pick_page(&mut self, route: Route, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.go(route, cx);
    }

    /// An item of the sidebar, or of 「その他のツール」, was picked: its page opens, and the drawer it was picked in
    /// closes.
    fn open_sidebar_item(&mut self, open: Command, cx: &mut Context<Self>) {
        match open {
            Command::Go(route) => self.pick_page(route, cx),
            #[cfg(feature = "just-chat")]
            Command::Chat => {
                self.close_drawer(cx);
                self.open_chat(cx);
            }
            _ => {}
        }
    }

    /// A worktree of the sidebar was picked: it opens, and the drawer it was picked in closes.
    fn pick_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.open_worktree(key, cx);
    }

    fn toggle_filter(&mut self, cx: &mut Context<Self>) {
        self.sidebar.filter_open = !self.sidebar.filter_open;
        self.sidebar.filter_highlight = None;
        cx.notify();
    }

    fn close_filter(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.filter_open {
            self.sidebar.filter_open = false;
            cx.notify();
        }
    }

    fn pick_grouping(&mut self, grouping: Grouping, cx: &mut Context<Self>) {
        self.sidebar.grouping = grouping;
        self.sidebar.close_menus();
        self.keep_sidebar();
        cx.notify();
    }

    fn toggle_fold_group(&mut self, id: &str, cx: &mut Context<Self>) {
        if trial::fold_plugin_category(self, id, cx) {
            return;
        }
        let grouping = self.sidebar.grouping;
        let folded = self.sidebar.folded_groups.entry(grouping).or_default();
        if let Some(i) = folded.iter().position(|key| key == id) {
            folded.remove(i);
            if folded.is_empty() {
                self.sidebar.folded_groups.remove(&grouping);
            }
        } else {
            folded.push(id.to_owned());
        }
        self.keep_sidebar();
        cx.notify();
    }

    /// Narrows the list to a repository too, or no longer; `None` shows them all.
    fn pick_repo(&mut self, repo: Option<&str>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        // As gasho-web's: those checked now, of the repositories offered; one picked before that is not among them goes.
        self.sidebar.repos = match repo {
            None => HashSet::new(),
            Some(repo) => worktree::repo_choices(live.machines.list.worktrees())
                .into_iter()
                .filter(|c| (c.key == repo) != self.sidebar.repos.contains(&c.key))
                .map(|c| c.key)
                .collect(),
        };
        self.keep_sidebar();
        cx.notify();
    }

    /// The repository just cloned into `path` on `machine` is added to those the list is narrowed to, while it is
    /// narrowed: it would not show otherwise (gasho-web's `showCloned`).
    pub(super) fn show_cloned(&mut self, machine: &str, path: &str) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if self.narrowed(live).is_empty() {
            return;
        }
        self.sidebar.repos.insert(worktree::key(machine, path));
        self.keep_sidebar();
    }

    /// Nests the worktrees under those they were started from, or no longer.
    fn toggle_nesting(&mut self, cx: &mut Context<Self>) {
        self.sidebar.unnested = !self.sidebar.unnested;
        self.keep_sidebar();
        cx.notify();
    }

    fn toggle_fold_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.sidebar.folded.remove(key) {
            self.sidebar.folded.insert(key.to_owned());
        }
        self.keep_sidebar();
        cx.notify();
    }

    /// What the top bar of a narrow window shows, as gasho-web's: the heading of the panel that takes the page's place;
    /// the session on the page, if Gasho started it; or the logo.
    fn top_bar(&self, live: &Live, cx: &Context<Self>) -> sidebar::TopBar {
        if let Some(bar) = self.panel_alone().then(|| self.panel_bar(cx)).flatten() {
            return bar;
        }
        if let Some(bar) = trial::plugin_panel_bar(self, cx) {
            return bar;
        }
        match live.open_session() {
            Some((machine, session)) if matches!(live.route, Route::Session { .. }) && session.managed => {
                sidebar::TopBar::Session {
                    name: gasho_gpui::state::display_name(session).into(),
                    state: session_tabs::status_badge(
                        "top-bar-ping",
                        &live.machines,
                        machine,
                        session,
                        &self.parts.root_motion,
                    ),
                    toggle: {
                        let open = self.header_open();
                        let toggle = session_tabs::header_toggle("top-bar-header", open, &self.tab_sort.stops, cx);
                        match trial::hidden_browser_button(open, &self.panel, Some(session), cx) {
                            None => toggle.into_any_element(),
                            Some(button) => (div().flex_none().flex().items_center())
                                .child(button)
                                .child(toggle)
                                .into_any_element(),
                        }
                    },
                }
            }
            _ => sidebar::TopBar::Logo,
        }
    }

    /// What the sidebar leaves the page, as the window was drawn last.
    fn room(&self) -> f32 {
        let sidebar_width = if self.sidebar.narrow {
            0.
        } else if self.sidebar.collapsed {
            sidebar::COLLAPSED
        } else {
            self.sidebar.shown_width()
        };
        self.sidebar.window_width - sidebar_width
    }

    /// Opens the launch form with the first machine that can start a session selected.
    fn new_session(&mut self, placement: LaunchPlacement, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if placement == LaunchPlacement::Home {
            self.home_scroll.set_offset(gpui::point(px(0.), px(0.)));
            if live.launcher_at(placement).is_some() {
                cx.notify();
                return;
            }
        }
        let machines = &live.machines.list;
        let machine = machines
            .iter()
            .find(|m| m.connected && m.can_launch)
            .or_else(|| machines.first());
        let machine = machine.map(|m| m.id.clone()).unwrap_or_default();
        self.sidebar.close_menus();
        self.open_launcher(&machine, "", placement, cx);
    }

    /// Whether a plan's 直してほしいところを伝える has the focus, given back from the field it opened.
    fn revise_focused(&self, window: &Window) -> bool {
        self.details()
            .flat_map(|d| &d.forms)
            .filter_map(|f| f.revise.as_ref())
            .any(|button| button.is_focused(window))
    }

    fn additional_fields(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        let settings_over = trial::settings_modal_open(self);
        // An image or a file open on the screen lies under them.
        let viewing = !settings_over && self.detail_ref().is_some_and(|d| d.viewing());
        let under_none = self.palette.is_none() && !self.dialog_open() && !viewing;
        let unobscured = under_none && !settings_over;
        self.form_fields()
            .chain(trial::sidebar_field(&self.sidebar))
            .chain(trial::plugin_view_fields(self).filter(move |_| unobscured))
            .chain(trial::plugin_settings_fields(self).filter(move |_| self.palette.is_none()))
            .chain(self.accounts.inputs().filter(move |_| unobscured))
            .chain(unobscured.then(|| self.panel_file_input()).flatten())
            .chain(unobscured.then(|| trial::panel_field(self)).flatten())
            .chain(
                (unobscured && self.plugins_open())
                    .then(|| self.plugins.inputs())
                    .into_iter()
                    .flatten(),
            )
            .chain(
                (under_none && trial::settings_shown(self))
                    .then(|| self.plugins.setting_inputs(&self.settings))
                    .into_iter()
                    .flatten(),
            )
            .chain(trial::language_field(self).filter(move |_| under_none))
            .chain(
                (under_none && trial::settings_shown(self))
                    .then(|| trial::orchestration_fields(&self.settings))
                    .into_iter()
                    .flatten(),
            )
            .chain(
                (unobscured && self.automations_open())
                    .then(|| self.automations.inputs())
                    .into_iter()
                    .flatten(),
            )
    }

    /// Esc once nothing before it in [`Self::key_down`] took it, `in_prompt` when the message box has the keys; whether
    /// it did anything.
    fn escape_last(&mut self, in_prompt: bool, cx: &mut Context<Self>) -> bool {
        // As on gasho-web: Esc in the message box stops the work, keeping what is written there.
        if in_prompt && self.open_busy() {
            self.interrupt(cx);
        } else if self.sidebar.drawer {
            self.close_drawer(cx);
        } else {
            return false;
        }
        true
    }

    /// Whether the keys belong to what is open over the screen (the palette, a dialog, a menu, a popover, the sidebar's
    /// filter, the accounts or the drawer), and are not the screen's shortcuts: gasho-web's `useShortcuts` leaves the
    /// keys pressed in a dialog or a menu to it.
    fn keys_owned(&self) -> bool {
        self.own_keys() || trial::plugin_dialog_open(self)
    }

    /// [`Self::keys_owned`], by what is not a plugin's: over the dialog of one of its views too.
    fn own_keys(&self) -> bool {
        self.modal_open() || self.keys_over_dialogs()
    }

    /// [`Self::own_keys`], by what is open over a dialog too.
    fn keys_over_dialogs(&self) -> bool {
        self.popover.is_some() || self.keys_beside_popover()
    }

    /// As [`Self::keys_over_dialogs`], by any of them but a popover.
    fn keys_beside_popover(&self) -> bool {
        self.palette.is_some()
            || self.menu.is_some()
            || self.sidebar.menu_open()
            || self.reactions.more_open
            || self.sidebar.drawer
            || self.accounts.open
    }

    /// Whether the field with the focus has what the IME is converting, which takes the keys first.
    fn composing_in_focus(&self, window: &Window, cx: &App) -> bool {
        self.field_in_focus(window, cx) == Some(true)
    }

    /// Whether the box that text is written in with the focus has what the IME is converting: none while no box has
    /// the focus (gasho-web's `typingIn`).
    fn field_in_focus(&self, window: &Window, cx: &App) -> Option<bool> {
        let own = self
            .visible_fields(cx)
            .iter()
            .map(|&i| &self.inputs[i])
            .chain(self.additional_fields())
            .find(|field| field.read(cx).focus_handle(cx).is_focused(window))
            .or_else(|| self.dialog_focus.focused_repo_field(window, cx))
            .map(|field| field.read(cx).is_composing());
        own.or_else(|| {
            self.dialog_focus
                .searches(cx)
                .map(|search| search.read(cx))
                .find(|search| search.focus_handle(cx).is_focused(window))
                .map(|search| search.is_composing())
        })
    }

    /// Whether the keys go out of the app, but those with ⌘: to the terminal, or to the browser's page.
    fn keys_go_out(&self, window: &Window) -> bool {
        self.terminal_focused(window) || trial::page_focused(self, window)
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.keys_go_out(window) && !event.keystroke.modifiers.platform {
            return;
        }
        if self.composing_in_focus(window, cx) {
            return;
        }
        if !matches!(self.screen, Screen::Connected(_)) {
            self.tab_auth(&event.keystroke, window, cx);
            return;
        }
        let keystroke = &event.keystroke;
        let m = keystroke.modifiers;
        let typing = APPLE && self.field_in_focus(window, cx).is_some();
        let only_secondary = shortcut_modifier(m, APPLE, typing) && !m.alt && !m.shift;
        let up = keystroke.key == "up";
        let worktree = worktree_key(keystroke, APPLE, typing);
        let sorting = sort_key(keystroke);
        let viewing = self.palette.is_none() && !self.modal_open() && self.detail_ref().is_some_and(|d| d.viewing());
        let over_file = self.detail_ref().is_some_and(trial::viewing_file);
        let in_prompt = self.in_prompt(self.focus(INPUT, cx).is_focused(window));
        if trial::plugin_dialog_key(self, event, window, cx) {
            return;
        }
        if let Some(way) = trail::Way::of_key(keystroke) {
            self.travel_shortcut(way, cx);
            return;
        }
        match keystroke.key.as_str() {
            // Esc puts the order dragged back, and does nothing else meanwhile, as gasho-web's.
            "escape"
                if self.cancel_sorted(cx)
                    || self.cancel_tab_drag(cx)
                    || self.cancel_home_tile_drag(cx)
                    || self.cancel_sidebar_item_drag(cx)
                    || trial::cancel_candidate_drag(self, cx) => {}
            // The card of a number open in a reply closes first, as a popover does.
            "escape" if rich_text::close_card(cx) => {}
            "tab" if !m.control && !m.alt && !m.platform && !m.function && self.tab_held(m.shift, window, cx) => {}
            "tab"
                if !m.control
                    && !m.alt
                    && !m.platform
                    && !m.function
                    && trial::tab_plugin_views(self, m.shift, window, cx) => {}
            "tab"
                if self.sidebar.drawer
                    && !m.control
                    && !m.alt
                    && !m.platform
                    && !m.function
                    && trial::tab_item_tiles(self, m.shift, window, cx) => {}
            "tab" if self.tab_dialog(m.shift, window, cx) => {}
            "tab"
                if !m.control
                    && !m.alt
                    && !m.platform
                    && !m.function
                    && trial::tab_settings_modal(self, m.shift, window, cx) => {}
            "escape" if self.palette.is_some() => self.close_palette(cx),
            "escape" if self.menu.is_some() => self.close_menu(cx),
            // The bubble of a 「i」, over a dialog too, closes before the dialog.
            "escape" if info_tip::close(cx) => {}
            "up" | "down" | "home" | "end" | "enter" | "space"
                if self.menu.is_some() && !m.modified() && self.menu_key(&keystroke.key, window, cx) => {}
            "up" | "down" | "home" | "end" | "enter" | "space"
                if self.sidebar.filter_open && !m.modified() && self.filter_key(&keystroke.key, window, cx) => {}
            "up" | "down" | "home" | "end" | "enter" | "space"
                if self.sidebar.more_open && !m.modified() && self.more_key(&keystroke.key, window, cx) => {}
            "up" | "down" | "home" | "end" | "enter" | "space"
                if self.reactions.more_open && !m.modified() && self.reactions_more_key(&keystroke.key, cx) => {}
            "up" | "down" | "home" | "end" | "enter" | "space"
                if !m.modified() && trial::model_picker_key(self, &keystroke.key, window, cx) => {}
            // What is open in the settings of a plugin's detail closes before that.
            "escape" if self.dialog_open() && trial::escape_plugin_settings(self, cx) => {}
            "escape" if self.dialog_open() => self.close_modal(cx),
            "escape" if trial::escape_settings_modal(self, window, cx) => {}
            "escape" if viewing => self.close_viewed(cx),
            // Before the images: a table takes ← and → too.
            _ if viewing
                && self.field_in_focus(window, cx).is_none()
                && trial::viewed_file_key(self, keystroke, window, cx) => {}
            "left" if viewing => self.step_viewer(-1, cx),
            "right" if viewing => self.step_viewer(1, cx),
            "escape" if self.accounts.open => self.close_accounts(cx),
            // As on gasho-web, the preview of an image of the file panel goes on to the other images of its folder.
            "left" | "right"
                if !m.modified()
                    && self.palette.is_none()
                    && !self.modal_open()
                    && self.panel_image_focused(window)
                    && self.panel_image_has_others() =>
            {
                self.step_panel_image(if keystroke.key == "left" { -1 } else { 1 }, cx);
            }
            // The buttons under the message box and their lists (gasho-web's `ModelPicker`, Radix's menu).
            _ if self.toolbar_key(keystroke, window, cx) => {}
            "tab" if !m.control && !m.alt && !m.platform && !m.function && self.tab_session(m.shift, window, cx) => {}
            "escape" if self.popover.is_some() => self.close_popover(cx),
            // The bubble over the conversation closes, and the agent goes on.
            "escape" if trial::escape_plugin_views(self, window, cx) => {}
            "up" | "down" | "home" | "end" | "pageup" | "pagedown" | "enter" | "space"
                if !m.modified()
                    && self.popover == Some(Popover::SentPrompts)
                    && self.sent_prompts_key(keystroke.key.as_str(), cx) => {}
            "left" | "right" | "up" | "down" | "home" | "end" | "pageup" | "pagedown"
                if !m.control
                    && !m.alt
                    && !m.platform
                    && self.popover == Some(Popover::EffortSlider)
                    && self.effort_slider_key(keystroke.key.as_str(), m.shift, cx) => {}
            #[cfg(feature = "just-chat")]
            "escape" if self.chat_cancel_rename(cx) => {}
            "escape" if self.escape_settings_field(window, cx) => {}
            "tab" if self.tab_home_tiles(keystroke, window, cx) || self.tab_controls(keystroke, window, cx) => {
                self.write_heading_tabbed(window, cx)
            }
            "tab"
                if !m.control
                    && !m.alt
                    && !m.platform
                    && !m.function
                    && trial::tab_item_tiles(self, m.shift, window, cx) => {}
            "escape" if self.leave_notifications(window, cx) => {}
            "b" if only_secondary && !over_file => self.toggle_sidebar(cx),
            // The palette closes with it as it opened: it is the palette's own key.
            "k" if only_secondary && self.palette.is_some() => self.close_palette(cx),
            "k" if only_secondary && !self.keys_owned() => self.toggle_palette(window, cx),
            "w" if remove_session_key(keystroke, APPLE, typing)
                && !self.keys_owned()
                && self.detail_ref().is_none_or(|d| !d.viewing()) =>
            {
                self.ask_remove_open(cx)
            }
            "up" | "down" if worktree.is_some() && !over_file && !self.keys_owned() => {
                self.move_worktree(worktree.unwrap_or_default(), cx)
            }
            // The keys of the row or heading pressed, as gasho-web's, in the drawer too. The keys of the window go back to
            // the message box once a row is pressed, and the row stays pressed until the mouse is pressed elsewhere.
            "up" | "down"
                if sorting.is_some()
                    && !over_file
                    && self.palette.is_none()
                    && !self.modal_open()
                    && self.menu.is_none()
                    && self.popover.is_none()
                    && !self.sidebar.menu_open()
                    && !self.accounts.open
                    && self.step_sorted(sorting.unwrap_or_default(), cx) => {}
            "up" | "down" if self.palette.is_some() && !m.modified() => self.step_palette(if up { -1 } else { 1 }, cx),
            "escape" if self.sidebar.filter_open => self.toggle_filter(cx),
            "escape" if self.sidebar.more_open => self.close_more(cx),
            "escape" if self.reactions.more_open => self.close_reactions_more(cx),
            "escape" if !self.sidebar.selection.is_empty() && self.focus.is_focused(window) => {
                self.clear_worktree_selection(cx)
            }
            // As on gasho-web's pages: Esc closes the list of the turns, then goes to the latest page.
            "escape" if self.paging_escape(window, cx) => {}
            "escape" if trial::panel_escape(self, window, cx) => {}
            // gasho-web's `SidePanel` takes the Esc pressed in it, before the card's keys and the window's (`docked`).
            "escape" if self.in_docked_panel(window, cx) => {
                if !self.cancel_panel_creation(cx) {
                    self.close_panel(cx);
                }
            }
            // The card over the pages' message box answers with keys, while no field has them.
            "1" | "2" | "3" | "escape"
                if !m.modified()
                    && self.palette.is_none()
                    && !self.modal_open()
                    && !viewing
                    && !self.panel_alone()
                    && self.card_key(keystroke.key.as_str(), window, cx) => {}
            // Not in a dialog or a menu over the screen (gasho-web's `overScreen`).
            "left" | "right"
                if !m.modified()
                    && !self.keys_owned()
                    && self.flip_page(if keystroke.key == "left" { -1 } else { 1 }, window, cx) => {}
            "escape" if self.escape_last(in_prompt, cx) => {}
            "s" if only_secondary
                && !viewing
                && self.palette.is_none()
                && !self.modal_open()
                && matches!(self.panel, SidePanel::File { .. }) =>
            {
                self.save_panel_file(cx)
            }
            "v" if only_secondary
                && !viewing
                && self.palette.is_none()
                && !self.modal_open()
                && self.can_attach_open() =>
            {
                if let Some(item) = cx.read_from_clipboard() {
                    let images = input::clipboard_images(item);
                    if !images.is_empty() {
                        self.paste_images(images, cx);
                    } else {
                        return;
                    }
                } else {
                    return;
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    fn toggle_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            self.close_palette(cx);
            return;
        }
        self.menu = None;
        self.popover = None;
        self.sidebar.close_menus();
        self.palette_opener = window.focused(cx);
        self.palette = Some(0);
        self.palette_scroll = palette::scroll();
        self.set_value(PALETTE, "", cx);
        window.focus(&self.focus(PALETTE, cx), cx);
        cx.notify();
    }

    fn close_palette(&mut self, cx: &mut Context<Self>) {
        self.palette = None;
        cx.notify();
    }

    #[cfg(feature = "just-chat")]
    fn open_chat(&mut self, cx: &mut Context<Self>) {
        if matches!(&self.screen, Screen::Connected(live) if live.has_chat())
            && let Some(plugin) = builtin_plugins::REGISTERED
                .iter()
                .find(|plugin| plugin.id() == gasho_gpui_just_chat::JustChat::ID)
            && let Some(route) = plugin.route()
        {
            self.go(route, cx);
        }
    }

    fn hover_palette(&mut self, row: usize, cx: &mut Context<Self>) {
        if self.palette.is_some_and(|active| active != row) {
            self.palette = Some(row);
            cx.notify();
        }
    }

    fn palette_rows<R>(&self, cx: &App, read: impl FnOnce(&[PaletteEntry], &[usize]) -> R) -> R {
        let Screen::Connected(live) = &self.screen else {
            return read(&[], &[]);
        };
        let lists = self.lists(live);
        let palette = lists.palette(self, live);
        read(&palette.entries, &palette.found(self.inputs[PALETTE].read(cx).text()))
    }

    fn step_palette(&mut self, by: isize, cx: &mut Context<Self>) {
        let len = self.palette_rows(cx, |_, rows| rows.len());
        if let Some(active) = &mut self.palette {
            *active = step((*active).min(len.saturating_sub(1)), len, by);
            self.palette_follow = true;
        }
        cx.notify();
    }

    /// Closes the palette and does what its row `row` does.
    fn run_palette_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        // Rows may have gone since it was picked: the last one is run, as the palette shows it picked.
        let Some(command) = self.palette_rows(cx, |entries, rows| {
            let i = rows.get(row).or_else(|| rows.last())?;
            let entry = &entries[*i];
            entry.unavailable.is_none().then(|| entry.command.clone())
        }) else {
            return;
        };
        self.palette = None;
        // The focus goes back before the row is run, as on gasho-web: a dialog the row opens gives it back there.
        if let Some(opener) = self.palette_opener.take() {
            self.focus_back(&opener, window, cx);
        }
        // What is gone to may be the screen under the image or the file open already, which would stay over it.
        if matches!(
            command,
            Command::Reactions | Command::Worktree(_) | Command::Session(..)
        ) {
            self.close_viewer(cx);
        }
        match command {
            Command::Sidebar => self.run_sidebar_command(cx),
            Command::Next => self.move_worktree(1, cx),
            Command::Previous => self.move_worktree(-1, cx),
            Command::RemoveSession => self.ask_remove_open(cx),
            Command::Launch => self.new_session(LaunchPlacement::Modal, cx),
            Command::Repos => trial::register_repos(self, window, cx),
            Command::CloneRepo => self.open_clone(window, cx),
            #[cfg(feature = "just-chat")]
            Command::Chat => self.open_chat(cx),
            Command::Go(route) => self.go(route, cx),
            Command::Reactions => self.open_reactions(cx),
            Command::Worktree(key) => self.open_worktree(&key, cx),
            Command::Session(machine, session_id) => self.open_session(&machine, &session_id, cx),
        }
        cx.notify();
    }

    /// The palette's commands, as gasho-web's `paletteItems`: what can be done, each with the keys of its shortcut and,
    /// while it cannot be done, why; the sidebar's pages; every worktree, however the sidebar narrows, groups or folds
    /// them, in the order dragged into; and the sessions, those of the worktree used last first.
    fn palette_entries(&self, live: &Live, lists: &Lists) -> Vec<PaletteEntry> {
        let entry =
            |group: &str, label: &str, description: String, icon: &'static str, command: Command| PaletteEntry {
                item: PaletteItem {
                    group: group.into(),
                    label: label.into(),
                    description,
                },
                command,
                icon,
                dot: None,
                keys: Vec::new(),
                unavailable: None,
            };
        let [actions, pages, in_worktrees, in_sessions] = [
            "app-palette-actions",
            "app-palette-pages",
            "app-palette-worktrees",
            "app-palette-sessions",
        ]
        .map(i18n::text);
        // Those whose name is the text `id`.
        let operation = |id: &str, icon: &'static str, command: Command| {
            entry(&actions, &i18n::text(id), String::new(), icon, command)
        };
        let page = |id: &str, icon: &'static str, route: Route| {
            entry(&pages, &i18n::text(id), String::new(), icon, Command::Go(route))
        };
        let sidebar = if self.sidebar.narrow || self.sidebar.collapsed {
            "app-palette-open-sidebar"
        } else {
            "app-palette-fold-sidebar"
        };
        let several = live.machines.list.len() > 1;
        let unread = session_tabs::Unread::of(&live.machines);
        // The rows of the sidebar's list: the worktrees, or the sessions of a plugin's categories.
        let from = |step| trial::session_from(self, live, step);
        let of_sessions = from(1).is_some();
        let goes = |step| from(step).map_or_else(|| lists.worktree_from(step).is_some(), |next| next.is_some());
        let mut items = vec![
            PaletteEntry {
                keys: palette::shortcut_keys(false, "B"),
                ..operation(sidebar, "panel-left", Command::Sidebar)
            },
            PaletteEntry {
                keys: palette::shortcut_keys(true, "↓"),
                unavailable: (!goes(1)).then(|| {
                    i18n::text(if of_sessions {
                        "app-palette-no-next-session"
                    } else {
                        "app-palette-no-next"
                    })
                    .into()
                }),
                ..operation(
                    if of_sessions {
                        "app-palette-next-session"
                    } else {
                        "app-palette-next"
                    },
                    "arrow-down",
                    Command::Next,
                )
            },
            PaletteEntry {
                keys: palette::shortcut_keys(true, "↑"),
                unavailable: (!goes(-1)).then(|| {
                    i18n::text(if of_sessions {
                        "app-palette-no-previous-session"
                    } else {
                        "app-palette-no-previous"
                    })
                    .into()
                }),
                ..operation(
                    if of_sessions {
                        "app-palette-previous-session"
                    } else {
                        "app-palette-previous"
                    },
                    "arrow-up",
                    Command::Previous,
                )
            },
            PaletteEntry {
                keys: palette::shortcut_keys(true, "W"),
                unavailable: live.remove_unavailable(),
                ..operation("app-palette-delete-session", "trash-2", Command::RemoveSession)
            },
            operation("app-palette-new-session", "plus", Command::Launch),
            operation("app-palette-repos", "folder-git-2", Command::Repos),
            operation("app-palette-clone", "book-open", Command::CloneRepo),
        ];
        // The sidebar's pages, in its order, those hidden in 「その他のツール」 too; its 「Reactions」 while they show; and
        // 「アカウント」, which a narrow window's sidebar has in place of the button at its foot.
        items.extend(
            sidebar::items::ordered(live)
                .into_iter()
                .map(|item| entry(&pages, &item.label, String::new(), item.icon, item.open)),
        );
        if reactions::shown(live) {
            items.push(entry(&pages, "Reactions", String::new(), "smile", Command::Reactions));
        }
        items.push(page("app-palette-settings", "settings", Route::Settings));
        if self.sidebar.narrow {
            items.push(page("app-palette-accounts", "circle-user-round", Route::Accounts));
        }

        let all = live.machines.list.shared_worktrees();
        fn key<'a>(entry: &'a &WorktreeEntry) -> &'a str {
            &entry.key
        }
        let held = self.sidebar.held.as_ref().map_or(&[][..], |h| h.order.as_slice());
        let worktrees = worktree::arrange_by(
            worktree::arrange_by(all.iter().collect(), held, key),
            &self.sidebar.order,
            key,
        );
        let sessions: HashMap<(&str, &str), (&MachineInfo, &SessionInfo)> = live
            .machines
            .list
            .iter()
            .flat_map(|m| {
                m.sessions
                    .iter()
                    .map(move |s| ((m.id.as_str(), s.session_id.as_str()), (m, s)))
            })
            .collect();
        items.reserve(worktrees.len() + sessions.len());
        for w in worktrees {
            // What the name given to it stands in for (gasho-web's `worktreeOrigin`).
            let origin = w.name.as_ref().map(|_| match &w.branch {
                Some(branch) => i18n::text_with("app-palette-branch", [("branch", branch.as_str().into())]),
                None => i18n::text_with("app-palette-folder", [("folder", w.label.as_str().into())]),
            });
            let description = [
                w.repo.as_deref(),
                several.then_some(w.machine_name.as_str()),
                origin.as_deref(),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
            items.push(PaletteEntry {
                dot: Some((format!("worktree-{}", w.key).into(), sidebar::worktree_dot(w, &unread))),
                ..entry(
                    &in_worktrees,
                    w.title(),
                    description,
                    "folder-git-2",
                    Command::Worktree(w.key.clone()),
                )
            });
        }
        for w in all.iter() {
            let mut shown: Vec<_> = w
                .sessions
                .iter()
                .filter_map(|s| sessions.get(&(w.machine_id.as_str(), s.session_id.as_str())))
                .collect();
            shown.sort_by(|(_, a), (_, b)| {
                a.started_at
                    .unwrap_or(0.)
                    .total_cmp(&b.started_at.unwrap_or(0.))
                    .then_with(|| a.session_id.cmp(&b.session_id))
            });
            let description = if several {
                format!("{} · {}", w.title(), w.machine_name)
            } else {
                w.title().to_owned()
            };
            for &&(machine, s) in &shown {
                items.push(PaletteEntry {
                    dot: Some((
                        format!("session-{}-{}", machine.id, s.session_id).into(),
                        session_tabs::session_status_dot(machine, s, &unread),
                    )),
                    ..entry(
                        &in_sessions,
                        &display_name(s),
                        description.clone(),
                        "terminal",
                        Command::Session(machine.id.clone(), s.session_id.clone()),
                    )
                });
            }
        }
        items
    }
}

/// A field of [`LAUNCH_FIELDS`], as gasho-web's launch form has it: the name takes 60 characters at most. What the
/// fields say while empty follows the form ([`Root::sync_launch_placeholders`]).
fn launch_field(index: usize, cx: &mut Context<TextInput>) -> TextInput {
    let field = TextInput::new(false, "", launch_placeholder(index), cx);
    if index == LAUNCH_NAME {
        field.max_chars(launcher::NAME_MAX)
    } else {
        field
    }
}

/// What a field of [`LAUNCH_FIELDS`] says while empty, while no launch form is open (the clone dialog uses some of
/// them).
fn launch_placeholder(index: usize) -> Placeholder {
    match index {
        FOLDER => "/home/me/project".into(),
        FOLDER_NAME => Placeholder::Text("app-folder-name"),
        CLONE_REPO => Placeholder::Text("app-clone-repo"),
        CLONE_AS => Placeholder::Text("app-clone-folder"),
        _ => "".into(),
    }
}

/// Starting sessions.
impl Root {
    /// What the launch form's fields say while empty, as gasho-web's: the name's who names a session started without
    /// one; the folder's and the repository's gasho-web's own; the clone's folder the name the repository gives.
    pub(super) fn sync_launch_placeholders(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let shown = live.launcher.as_ref().and_then(|launcher| {
            let machine = launcher::selected_machine(live, launcher)?;
            Some(launcher::name_placeholder(
                machine,
                launcher.effective_agent(machine, live),
            ))
        });
        let repo = self.inputs[CLONE_REPO].read(cx).text().trim().to_owned();
        let placeholders: [(usize, Placeholder); 4] = match shown {
            Some(name) => [
                (LAUNCH_NAME, name.into()),
                (FOLDER, Placeholder::Text(launcher::FOLDER_PLACEHOLDER)),
                (CLONE_REPO, Placeholder::Text(launcher::REPO_PLACEHOLDER)),
                (CLONE_AS, repo_folder_name(&repo).unwrap_or_default().into()),
            ],
            None => [LAUNCH_NAME, FOLDER, CLONE_REPO, CLONE_AS].map(|i| (i, launch_placeholder(i))),
        };
        for (i, placeholder) in placeholders {
            self.inputs[i].update(cx, |input, cx| input.set_placeholder(placeholder, cx));
        }
    }

    fn launcher_mut(&mut self) -> Option<&mut Launcher> {
        match &mut self.screen {
            Screen::Connected(live) => live.launcher.as_mut(),
            _ => None,
        }
    }

    /// Opens the launcher for `machine`, with `folder` picked: one of its list, else typed in (gasho-web's `opened`);
    /// none given, its first folder, or one to type in where it lists none. The home's form, open under a dialog the
    /// launcher opens as, is kept until the dialog closes (gasho-web's are two forms).
    fn open_launcher(&mut self, machine: &str, folder: &str, placement: LaunchPlacement, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.modal_busy() {
            return;
        }
        if placement == LaunchPlacement::Modal {
            self.keep_home_launcher(cx);
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let mut launcher = Launcher::new(machine, placement);
        let typed = match live.machines.list.iter().find(|m| m.id == machine) {
            Some(m) if folder.is_empty() => {
                launcher.folder.1 = m.folders.first().cloned();
                String::new()
            }
            Some(m)
                if folder_choices(&m.folders, &[], daemon_at_least(m.daemon_version.as_deref(), 0, 10))
                    .iter()
                    .any(|f| f == folder) =>
            {
                launcher.folder.1 = Some(folder.to_owned());
                String::new()
            }
            _ => folder.to_owned(),
        };
        live.launcher = Some(launcher);
        live.read_account_usage(Some(machine));
        live.dialog = None;
        if let Some(detail) = &mut live.detail {
            detail.stop_viewing();
        }
        self.menu = None;
        self.dialog_focus.launch_opened = placement == LaunchPlacement::Modal;
        self.set_value(FOLDER, &typed, cx);
        for field in [LAUNCH_NAME, FOLDER_NAME, CLONE_REPO, CLONE_AS] {
            self.set_value(field, "", cx);
        }
        cx.notify();
    }

    /// Puts the home's form away while a dialog is open over it, with what its fields hold: their fields stay with it,
    /// and the dialog gets fields of its own.
    pub(super) fn keep_home_launcher(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.launcher_at(LaunchPlacement::Home).is_none() {
            return;
        }
        live.home_kept = live.launcher.take();
        self.swap_launch_fields();
        for i in LAUNCH_FIELDS {
            self.set_value(i, "", cx);
        }
    }

    /// The fields of the home's form in those of the launcher, and back.
    fn swap_launch_fields(&mut self) {
        for (k, &i) in LAUNCH_FIELDS.iter().enumerate() {
            std::mem::swap(&mut self.inputs[i], &mut self.home_inputs[k]);
        }
    }

    /// The fields the home's form is drawn with while it is kept under a dialog.
    pub(super) fn kept_home_inputs(&self) -> Vec<Entity<TextInput>> {
        let mut inputs = self.inputs.to_vec();
        for (k, &i) in LAUNCH_FIELDS.iter().enumerate() {
            inputs[i] = self.home_inputs[k].clone();
        }
        inputs
    }

    /// The home's form back, once the dialog over it has closed, while the home is still the screen: gone with it
    /// once another screen opened, as gasho-web's home and its form are.
    pub(super) fn restore_home_launcher(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.home_kept.is_none() || live.launcher.is_some() || live.dialog.is_some() {
            return;
        }
        let kept = live.home_kept.take();
        if live.route != Route::Home {
            return;
        }
        live.launcher = kept;
        self.swap_launch_fields();
        cx.notify();
    }

    /// Picks another machine in the open launcher: its first folder, and the default agent there. What is typed in the
    /// form's fields and the tool open stay (gasho-web's `onChange`).
    fn launcher_machine(&mut self, machine: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(launcher) = (live.launcher.as_mut()).filter(|l| !l.busy() && l.machine != machine) else {
            return;
        };
        let picked = live.machines.list.iter().find(|m| m.id == machine);
        *launcher = Launcher {
            folder: (machine.into(), picked.and_then(|m| m.folders.first().cloned())),
            tool: launcher.tool,
            made: std::mem::take(&mut launcher.made),
            ..Launcher::new(machine, launcher.placement)
        };
        live.read_account_usage(Some(machine));
        cx.notify();
    }

    /// Closes the launcher, unless something waits for its answer: it stays open to show it.
    fn close_launcher(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && live.launcher.as_ref().is_some_and(|l| !l.busy())
        {
            live.launcher = None;
        }
        self.restore_home_launcher(cx);
        cx.notify();
    }

    /// A folder typed anew in the launcher: Claude Code's question for the one before goes.
    fn folder_typed(&mut self, cx: &mut Context<Self>) {
        if let Some(launcher) = self.launcher_mut() {
            launcher.flow.cancel();
        }
        cx.notify();
    }

    /// 「セッションを開く」 of a session that started with something to tell.
    fn open_started(&mut self, cx: &mut Context<Self>) {
        let Some((machine, session_id, _)) = self.launcher_mut().and_then(|l| l.started.take()) else {
            return;
        };
        self.open_session(&machine, &session_id, cx);
    }

    /// Sends what `build` makes of a new `requestId` for the launcher: the `requestId`, once sent.
    fn send_for_launcher(
        &mut self,
        build: impl FnOnce(&str, &Launcher, &Machines) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        let message = build(&request_id, live.launcher.as_ref()?, &live.machines);
        let sent = live.send(&message);
        let launcher = live.launcher.as_mut()?;
        launcher.notice = None;
        cx.notify();
        match sent {
            Ok(()) => {
                launcher.error = None;
                Some(request_id)
            }
            Err(e) => {
                launcher.error = Some(e.to_string().into());
                None
            }
        }
    }

    /// The working server and the folder to start in, or `None` with the error said when there is no folder (or the
    /// IME is converting).
    fn launch_folder(&mut self, cx: &mut Context<Self>) -> Option<(String, String)> {
        if self.composing(&[FOLDER, LAUNCH_NAME], cx) {
            return None;
        }
        let (machine, cwd) = self.launcher_cwd(cx)?;
        if cwd.is_empty() {
            let launcher = self.launcher_mut()?;
            launcher.error = Some(i18n::text("app-folder-missing").into());
            cx.notify();
            return None;
        }
        Some((machine, cwd))
    }

    fn launch(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(launcher) = live.launcher.as_ref().filter(|l| !l.busy() && l.started.is_none()) else {
            return;
        };
        let Some(machine) = launcher::selected_machine(live, launcher) else {
            return;
        };
        // Claude Code's question on another working server is gone (gasho-web's `trustAsk` of the one shown).
        if matches!(&launcher.flow, LaunchFlow::NeedsTrust { launch, .. } if launch.machine == machine.id) {
            return;
        }
        let agent = launcher.effective_agent(machine, live);
        let account = form_account(machine, agent, launcher.account.as_deref());
        let orchestration = trial::launch_orchestration(live, launcher, machine);
        let agent = Some(agent.to_owned());
        let Some((machine, cwd)) = self.launch_folder(cx) else {
            return;
        };
        let name = Some(self.value(LAUNCH_NAME, cx)).filter(|n| !n.is_empty());
        if let Some(launcher) = self.launcher_mut() {
            launcher.flow.cancel();
        }
        let mut launch = None;
        let sent = self.send_for_launcher(
            |request_id, _, machines| {
                let made = Launch {
                    machine,
                    cwd,
                    name,
                    agent,
                    account,
                    orchestration,
                };
                let message = made.message(request_id, false, machines);
                launch = Some(made);
                message
            },
            cx,
        );
        if let (Some(request_id), Some(launch), Some(launcher)) = (sent, launch, self.launcher_mut()) {
            launcher.flow.sent(launch, request_id, false);
        }
    }

    /// Launches again what asked whether to trust its folder, trusting it.
    fn trust_launch(&mut self, cx: &mut Context<Self>) {
        let Some(launch) = self
            .launcher_mut()
            .filter(|l| !l.busy())
            .and_then(|l| l.flow.to_trust().cloned())
        else {
            return;
        };
        let sent = self.send_for_launcher(|request_id, _, machines| launch.message(request_id, true, machines), cx);
        if let (Some(request_id), Some(launcher)) = (sent, self.launcher_mut()) {
            launcher.flow.sent(launch, request_id, true);
        }
    }

    /// 「やめる」 on Claude Code's question: 「起動する」 is back in its place, with the focus it had (gasho-web's
    /// `cancelled`).
    fn cancel_trust(&mut self, cx: &mut Context<Self>) {
        if let Some(launcher) = self.launcher_mut() {
            launcher.flow.cancel();
        }
        self.dialog_focus.launch_cancelled = true;
        cx.notify();
    }
}

/// What the header does to the open session, and the answers to questions and plans.
impl Root {
    fn detail_mut(&mut self) -> Option<&mut Detail> {
        match &mut self.screen {
            Screen::Connected(live) => live.detail.as_mut(),
            _ => None,
        }
    }

    /// Sends what `build` makes of a new `requestId`, the machine and the open session: the `requestId`, once sent.
    fn send_for_session(
        &mut self,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        self.send_to_session(None, build, cx)
    }

    /// [`Self::send_for_session`] for the session `to` (its working server and id), or the open one; what went wrong is
    /// said on the open session's screen.
    fn send_to_session(
        &mut self,
        to: Option<(String, String)>,
        build: impl FnOnce(String, String, String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        let transcript = &live.detail.as_ref()?.transcript;
        let (machine, session_id) = to.unwrap_or_else(|| (transcript.machine.clone(), transcript.session_id.clone()));
        let message = build(request_id.clone(), machine, session_id);
        let sent = live.send(&message);
        let detail = live.detail.as_mut()?;
        detail.notice = None;
        cx.notify();
        match sent {
            Ok(()) => {
                detail.error = None;
                Some(request_id)
            }
            Err(e) => {
                detail.error = Some(e.to_string().into());
                None
            }
        }
    }

    /// In the message box of the conversation on the screen, `prompt_focused` when it has the focus: not behind a panel
    /// that took the conversation's place, which keeps the focus the message box had.
    fn in_prompt(&self, prompt_focused: bool) -> bool {
        prompt_focused && !self.panel_alone()
    }

    fn interrupt(&mut self, cx: &mut Context<Self>) {
        if self.detail_mut().is_none_or(|d| d.interrupting.is_some()) {
            return;
        }
        let sent = self.send_for_session(
            |request_id, machine, session_id| ClientToHub::SessionInterrupt {
                request_id,
                machine,
                session_id,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.interrupting = Some(request_id);
        }
    }

    /// Takes back an input waiting on the working server (the pages' list of what was sent).
    fn cancel_input(&mut self, input_id: &str, cx: &mut Context<Self>) {
        if self.detail_mut().is_none_or(|d| d.cancelling.is_some()) {
            return;
        }
        let input = input_id.to_owned();
        let sent = self.send_for_session(
            |request_id, machine, session_id| ClientToHub::SessionCancelInput {
                request_id,
                machine,
                session_id,
                input_id: input,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.cancelling = Some((request_id, input_id.to_owned()));
        }
    }

    /// Ctrl+Alt+W and the palette's 「セッションを削除」: the dialog asks whether to remove the open session.
    fn ask_remove_open(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.removable_session_machine().is_none() {
            return;
        }
        let Some((machine, session)) = live.open_session().map(|(m, s)| (m.id.clone(), s.session_id.clone())) else {
            return;
        };
        self.palette = None;
        self.popover = None;
        self.ask_remove(&machine, &session, cx);
    }

    /// Keeps a form for each permission request of the open session that asks questions or a plan, and none for
    /// those gone.
    fn sync_forms(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let screens = gasho_gpui::trial::SENJU;
        let requests: Vec<_> = match live.open_session() {
            Some((_, session)) => session
                .permission_requests
                .iter()
                .filter(|r| {
                    matches!(
                        permission_card(r, screens),
                        PermissionCard::Questions(_)
                            | PermissionCard::Plan(_)
                            | PermissionCard::Screen(_)
                            | PermissionCard::Browser(_)
                    )
                })
                .cloned()
                .collect(),
            None => vec![],
        };
        let speaker = agent_speaker(live.open_session().map_or(CLAUDE, |(_, session)| session.agent())).to_owned();
        let at = trial::Conversation::now();
        let Some(detail) = &mut live.detail else {
            return;
        };
        detail
            .forms
            .retain(|f| requests.iter().any(|r| r.id == f.permission_id));
        for request in requests {
            if detail.forms.iter().any(|f| f.permission_id == request.id) {
                continue;
            }
            let form = match permission_card(&request, screens) {
                PermissionCard::Questions(questions) => {
                    let fields: Vec<_> = (0..questions.len())
                        .map(|q| {
                            let field = cx.new(|cx| {
                                TextInput::new(true, "", Placeholder::Text("app-other-answer"), cx)
                                    .question()
                                    .tab_stop()
                            });
                            let permission = request.id.clone();
                            cx.subscribe(&field, move |this, field, event, cx| {
                                at.on(this, |this| match event {
                                    InputEvent::Submit => this.answer_questions(&permission, cx),
                                    InputEvent::Edited => {
                                        let text = field.read(cx).text().to_owned();
                                        this.write_answer(&permission, q, &text, cx);
                                    }
                                    _ => {}
                                });
                            })
                            .detach();
                            cx.observe(&field, |_, _, cx| cx.notify()).detach();
                            field
                        })
                        .collect();
                    let question = QuestionControls {
                        options: questions
                            .iter()
                            .map(|q| q.options.iter().map(|_| ScrollFocus::stop(cx)).collect())
                            .collect(),
                        others: questions.iter().map(|_| ScrollFocus::stop(cx)).collect(),
                        text: fields
                            .iter()
                            .map(|field| ScrollFocus::new(field.read(cx).focus_handle(cx)))
                            .collect(),
                        stop: ScrollFocus::stop(cx),
                        answer: ScrollFocus::stop(cx),
                        scroll: ScrollHandle::new(),
                    };
                    PermissionForm {
                        permission_id: request.id.clone(),
                        draft: QuestionDraft::new(questions),
                        fields,
                        question: Some(question),
                        revise: None,
                    }
                }
                PermissionCard::Plan(_) => {
                    // Enter breaks the line, and Ctrl+Enter (⌘+Enter) sends it back (gasho-web's `sendOnModEnter`).
                    let field = cx.new(|cx| {
                        TextInput::new(true, "", Placeholder::Text("app-plan-feedback"), cx)
                            .send_with_modifier()
                            .pass_tab()
                    });
                    let permission = request.id.clone();
                    cx.subscribe(&field, move |this, _, event, cx| {
                        if matches!(event, InputEvent::Submit) {
                            at.on(this, |this| this.send_back_plan(&permission, cx));
                        }
                    })
                    .detach();
                    PermissionForm {
                        permission_id: request.id.clone(),
                        draft: QuestionDraft::default(),
                        fields: vec![field],
                        question: None,
                        revise: Some(detail.revise_stop(&request.id, cx).focus),
                    }
                }
                PermissionCard::Screen(_) | PermissionCard::Browser(_) => {
                    // 断る opens it; Ctrl+Enter (⌘+Enter) refuses with what was written, as 断る does.
                    let placeholder = i18n::text_with("app-screen-feedback", [("agent", speaker.as_str().into())]);
                    let field = cx.new(|cx| {
                        TextInput::new(true, "", placeholder, cx)
                            .send_with_modifier()
                            .pass_tab()
                    });
                    let permission = request.id.clone();
                    cx.subscribe(&field, move |this, _, event, cx| {
                        if matches!(event, InputEvent::Submit) {
                            at.on(this, |this| this.send_back_plan(&permission, cx));
                        }
                    })
                    .detach();
                    PermissionForm {
                        permission_id: request.id.clone(),
                        draft: QuestionDraft::default(),
                        fields: vec![field],
                        question: None,
                        revise: Some(detail.revise_stop(&request.id, cx).focus),
                    }
                }
                PermissionCard::Terminal(_) | PermissionCard::Permission => continue,
            };
            detail.forms.push(form);
        }
    }

    fn form(&self, permission_id: &str) -> Option<&PermissionForm> {
        match &self.screen {
            Screen::Connected(live) => live
                .detail
                .as_ref()?
                .forms
                .iter()
                .find(|f| f.permission_id == permission_id),
            _ => None,
        }
    }

    /// Whether the IME is converting in one of the form's fields.
    fn form_composing(&self, permission_id: &str, cx: &App) -> bool {
        self.form(permission_id)
            .is_some_and(|f| f.fields.iter().any(|field| field.read(cx).is_composing()))
    }

    fn draft_mut(&mut self, permission_id: &str) -> Option<&mut QuestionDraft> {
        let forms = &mut self.detail_mut()?.forms;
        Some(&mut forms.iter_mut().find(|f| f.permission_id == permission_id)?.draft)
    }

    /// Chooses a question's choice `at` ([`QuestionDraft::choose`]).
    fn toggle_option(&mut self, permission_id: &str, question: usize, at: usize, cx: &mut Context<Self>) {
        if let Some(draft) = self.draft_mut(permission_id) {
            draft.choose(question, at);
        }
        cx.notify();
    }

    /// What is written as a question's answer: something written chooses it.
    fn write_answer(&mut self, permission_id: &str, question: usize, text: &str, cx: &mut Context<Self>) {
        if let Some(draft) = self.draft_mut(permission_id) {
            draft.set_text(question, text);
        }
        cx.notify();
    }

    fn question_option_key(
        &mut self,
        permission_id: &str,
        (question, option, multi): (usize, usize, bool),
        event: &KeyDownEvent,
        focus_option: impl FnOnce(&ScrollFocus, &ScrollHandle, &ScrollHandle, &mut App),
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        // `<fieldset disabled>`: while the answer is sent, once it was taken, and while the working server is offline.
        let connected = matches!(&self.screen, Screen::Connected(live)
            if live.open_session().is_some_and(|(machine, _)| machine.connected));
        let Some(detail) = self.detail_ref().filter(|d| connected && !d.answer_held(permission_id)) else {
            return;
        };
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let Some(controls) = &form.question else {
            return;
        };
        // The options, then the tile of the answer written: a radio group's arrows go round them all.
        let choices = controls.options[question].len() + 1;
        let selected = match event.keystroke.key.as_str() {
            // The card over the pages' message box: Enter answers, as its button does.
            "enter" if !event.is_held && self.card_keyed(permission_id) => {
                self.answer_questions(permission_id, cx);
                cx.stop_propagation();
                return;
            }
            "space" if !event.is_held => option,
            "left" | "up" if !multi => (option + choices - 1) % choices,
            "right" | "down" if !multi => (option + 1) % choices,
            _ => return,
        };
        if selected != option {
            focus_option(
                controls.choice(question, selected),
                &controls.scroll,
                &detail.permission_scroll,
                cx,
            );
        }
        self.toggle_option(permission_id, question, selected, cx);
        cx.stop_propagation();
    }

    fn question_answer_key(&mut self, permission_id: &str, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if !event.is_held
            && !event.keystroke.modifiers.modified()
            && matches!(event.keystroke.key.as_str(), "space" | "enter")
        {
            self.answer_questions(permission_id, cx);
            cx.stop_propagation();
        }
    }

    fn answer_questions(&mut self, permission_id: &str, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let Some(answers) = form.draft.answers() else {
            return;
        };
        self.answer_with(permission_id, PermissionDecision::Allow, Some(answers), None, None, cx);
    }

    fn approve_plan(&mut self, permission_id: &str, mode: PlanMode, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        self.answer_with(permission_id, PermissionDecision::Allow, None, Some(mode), None, cx);
    }

    /// Opens the field of what to change in the plan `permission_id`, which takes the focus (gasho-web's `autoFocus`).
    fn open_revise(&mut self, permission_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.set_revising(permission_id, true, cx);
        if let Some(field) = self.form(permission_id).and_then(|f| f.fields.first()).cloned() {
            window.focus(&field.read(cx).focus_handle(cx), cx);
        }
    }

    /// Closes it: the button that opened it has the focus back, the field and 戻る that had it being gone.
    fn close_revise(&mut self, permission_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.set_revising(permission_id, false, cx);
        if let Some(button) = self.form(permission_id).and_then(|f| f.revise.clone()) {
            window.focus(&button, cx);
        }
    }

    fn set_revising(&mut self, permission_id: &str, on: bool, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            let key = format!("revise-{permission_id}");
            let toggled = detail.toggled.make_mut();
            if on {
                toggled.insert(key);
            } else {
                toggled.remove(&key);
            }
        }
        cx.notify();
    }

    /// Sends the plan back with what was written, or declines it when nothing was; refuses a question of a screen tool
    /// or about a site with what was written for the agent, or without it.
    fn send_back_plan(&mut self, permission_id: &str, cx: &mut Context<Self>) {
        if self.form_composing(permission_id, cx) {
            return;
        }
        let Some(form) = self.form(permission_id) else {
            return;
        };
        let message = form
            .fields
            .first()
            .map(|f| f.read(cx).text().trim().to_owned())
            .filter(|m| !m.is_empty());
        self.answer_with(permission_id, PermissionDecision::Deny, None, None, message, cx);
    }
}

/// The session screen's tabs, header, message box, footer and image viewer.
impl Root {
    fn detail_ref(&self) -> Option<&Detail> {
        match &self.screen {
            Screen::Connected(live) => live.detail.as_ref(),
            _ => None,
        }
    }

    /// The conversations on the screen: the open session's, then the one in the panel beside it.
    fn details(&self) -> impl Iterator<Item = &Detail> {
        let live = match &self.screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        };
        live.into_iter()
            .flat_map(|live| live.detail.iter().chain(trial::beside(&live.subtasks)))
    }

    /// A window of a computer's width, high enough for the header and the conversation (gasho-web's `ROOMY`).
    fn roomy(&self) -> bool {
        !self.sidebar.narrow && self.sidebar.window_height >= ROOMY_HEIGHT
    }

    fn header_open(&self) -> bool {
        if self.roomy() {
            self.header.roomy
        } else {
            self.header.small
        }
    }

    fn toggle_header(&mut self, cx: &mut Context<Self>) {
        if self.roomy() {
            self.header.roomy = !self.header.roomy;
            let hidden = !self.header.roomy;
            // As gasho-web's, where the choice cannot be kept: for as long as the app runs, saying nothing.
            let _ = self.save_config(|saved| saved.session_header_hidden = hidden);
        } else {
            self.header.small = !self.header.small;
        }
        cx.notify();
    }

    /// Opens a popover, or closes it when it is open (or was just closed by the press on its own button).
    fn toggle_popover(&mut self, popover: Popover, cx: &mut Context<Self>) {
        let just_closed = self
            .dismissed
            .take()
            .is_some_and(|(p, at)| p == popover && at.elapsed() < Duration::from_millis(300));
        if self.popover == Some(popover) || just_closed {
            self.popover = None;
        } else {
            self.popover = Some(popover);
            match popover {
                Popover::History => self.read_tab_history(cx),
                Popover::Usage => {
                    if let Screen::Connected(live) = &mut self.screen {
                        live.read_extras(USAGE_DETAILS_MAX_AGE_MS);
                    }
                }
                Popover::Model
                | Popover::Effort
                | Popover::Tools
                | Popover::EffortSlider
                | Popover::SentPrompts
                | Popover::Repos
                | Popover::Plus => {}
            }
        }
        cx.notify();
    }

    /// A press outside the open popover closes it.
    fn dismiss_popover(&mut self, cx: &mut Context<Self>) {
        if let Some(popover) = self.popover.take() {
            self.dismissed = Some((popover, Instant::now()));
            cx.notify();
        }
    }

    fn close_popover(&mut self, cx: &mut Context<Self>) {
        self.popover = None;
        cx.notify();
    }

    /// Asks gasho-hub to read the plan usage again now.
    fn reread_usage(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen {
            live.read_extras(0);
        }
        cx.notify();
    }

    /// The open session's machine and the top folder of its worktree.
    fn open_worktree_folder(&self) -> Option<(String, String)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if let Route::Worktree { machine, path } | Route::PluginTab { machine, path, .. } = &live.route {
            return Some((machine.clone(), path.clone()));
        }
        let (machine, session) = live.open_session()?;
        let path = session.worktree.as_ref().map_or(&session.cwd, |w| &w.path);
        Some((machine.id.clone(), path.clone()))
    }

    /// Reads the past conversations of the open session's worktree, as the list opens: what a resume warned of before
    /// is no longer told.
    fn read_tab_history(&mut self, cx: &mut Context<Self>) {
        let Some((machine, cwd)) = self.open_worktree_folder() else {
            return;
        };
        let mut subfolders = false;
        if let Screen::Connected(live) = &mut self.screen {
            // A git worktree's sessions may run in the folders inside it: theirs are listed too (gasho-web's
            // `worktree.subfolders`).
            let key = worktree::key(&machine, &cwd);
            subfolders = live.machines.list.worktrees().iter().any(|e| e.key == key && e.git);
            let history = live
                .detail
                .as_mut()
                .map_or(&mut live.worktree_history, |d| &mut d.history);
            history.notice = None;
        }
        self.send_tab_history(
            |request_id| ClientToHub::SessionHistory {
                request_id,
                machine,
                cwd,
                subfolders: subfolders.then_some(true),
            },
            None,
            cx,
        );
    }

    /// Opens the past conversation `session_id` again: with the account picked above the list for its agent, while the
    /// working server still offers it, else the one it ran with (gasho-web's `resume` of `SessionHistory`).
    fn resume_from_tabs(&mut self, session_id: &str, cx: &mut Context<Self>) {
        let Some((machine, _)) = self.open_worktree_folder() else {
            return;
        };
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let history = live.detail.as_ref().map_or(&live.worktree_history, |d| &d.history);
        let agent = (history.list.iter().flatten())
            .find(|c| c.session_id == session_id)
            .map_or(CLAUDE, |c| agent_of(c.agent.as_deref()));
        let account = live
            .machines
            .list
            .iter()
            .find(|m| m.id == machine)
            .and_then(|m| launch_account(m, agent, history.accounts.get(agent).map(String::as_str)));
        let resumed = session_id.to_owned();
        let session_id = session_id.to_owned();
        self.send_tab_history(
            |request_id| ClientToHub::SessionResume {
                request_id,
                machine,
                session_id,
                account,
            },
            Some(resumed),
            cx,
        );
    }

    /// Picks `account` above the past conversations for `agent`'s; none: the one each ran with.
    fn pick_history_account(&mut self, agent: &str, account: Option<String>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let history = live
            .detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history);
        if history.resuming.is_some() {
            return;
        }
        match account {
            Some(account) => history.accounts.insert(agent.to_owned(), account),
            None => history.accounts.remove(agent),
        };
        cx.notify();
    }

    /// 「開く」 under what the resume warned of: goes to the session it opened.
    fn open_history_notice(&mut self, cx: &mut Context<Self>) {
        let Some((machine, _)) = self.open_worktree_folder() else {
            return;
        };
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let history = live
            .detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history);
        let Some((session_id, _)) = history.notice.take() else {
            return;
        };
        self.popover = None;
        self.open_session(&machine, &session_id, cx);
    }

    /// Sends what `message` makes, to read the worktree's past conversations, or to resume one (`resuming`).
    fn send_tab_history(
        &mut self,
        message: impl FnOnce(String) -> ClientToHub,
        resuming: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let history = live.detail.as_ref().map_or(&live.worktree_history, |d| &d.history);
        if history.reading.is_some() || history.resuming.is_some() {
            return;
        }
        let sent = live.send(&message(id.clone()));
        let history = live
            .detail
            .as_mut()
            .map_or(&mut live.worktree_history, |d| &mut d.history);
        history.error = None;
        match (sent, resuming) {
            (Ok(()), Some(session_id)) => history.resuming = Some((id, session_id)),
            (Ok(()), None) => history.reading = Some(id),
            (Err(e), _) => history.error = Some(e.to_string().into()),
        }
        cx.notify();
    }

    fn worktree_history_result(&mut self, id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if let Route::Worktree { machine, .. } | Route::PluginTab { machine, .. } = &live.route
            && let Some(session) = live.worktree_history.result(id, result)
        {
            let machine = machine.clone();
            self.open_session(&machine, &session, cx);
        }
    }

    /// Starts a session in the open session's worktree at once, as the tabs' "+" does.
    fn launch_in_worktree(&mut self, cx: &mut Context<Self>) {
        self.launch_in_worktree_as(None, None, cx);
    }

    /// The tabs' "+": starts a session in the open worktree, with the agent and account picked from its menu, or the
    /// default ones.
    fn launch_in_worktree_as(&mut self, agent: Option<&'static str>, account: Option<String>, cx: &mut Context<Self>) {
        let Some((machine, cwd)) = self.open_worktree_folder() else {
            return;
        };
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.tab_launching() {
            return;
        }
        // The agent picked from the menu, else the default one where this working server can start it (gasho-web's
        // `launchAgentFor`): gasho-hub does not apply the default itself.
        let (agent, account) = match live.machines.list.iter().find(|m| m.id == machine) {
            Some(m) => {
                let default = live.machines.server.as_ref().and_then(|s| s.default_agent.as_deref());
                let agent = launch_agent(m, agent, default);
                (Some(agent.to_owned()), launch_account(m, agent, account.as_deref()))
            }
            None => (None, None),
        };
        live.tab_launch_error = None;
        let key = worktree::key(&machine, &cwd);
        let title = (live.machines.list.worktrees().iter())
            .find(|e| e.key == key)
            .map_or_else(|| worktree::basename(&cwd).to_owned(), |e| e.title().to_owned());
        let launch = Launch {
            machine,
            cwd,
            name: None,
            agent,
            account,
            orchestration: None,
        };
        match live.send(&launch.message(&request_id, false, &live.machines)) {
            Ok(()) => {
                live.tab_launch = Some(TabLaunch {
                    request_id,
                    launch,
                    page: live.route.clone(),
                    title,
                    handed: false,
                })
            }
            Err(e) => live.tab_launch_error = Some(e.to_string().into()),
        }
        cx.notify();
    }

    /// Stops a background task of the session `to` (a post's at its work), or of the open session; or all of them. The
    /// stop on its way and what it said are the open session's screen's, where it was pressed.
    fn stop_task(&mut self, to: Option<(String, String)>, task_id: Option<String>, cx: &mut Context<Self>) {
        if self.detail_ref().is_none_or(|d| d.stopping.is_some()) {
            return;
        }
        let task = task_id.clone();
        let sent = self.send_to_session(
            to,
            |request_id, machine, session_id| ClientToHub::SessionStopTask {
                request_id,
                machine,
                session_id,
                task_id: task,
            },
            cx,
        );
        if let (Some(request_id), Some(detail)) = (sent, self.detail_mut()) {
            detail.stopping = Some((request_id, task_id));
            detail.stop_said = None;
        }
    }

    /// What the last stop said is of the work in the background then: once none runs, in the open session nor in those
    /// the posts shown are at work in, it is no longer said.
    fn forget_stop_said(&mut self) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let at_work = live.posts_at_work();
        let idle = live
            .open_session()
            .is_none_or(|(_, session)| session.background.is_empty())
            && at_work.iter().all(|(machine, id)| {
                (live.machines.list.iter())
                    .filter(|m| m.id == *machine)
                    .flat_map(|m| &m.sessions)
                    .all(|s| s.session_id != *id || s.background.is_empty())
            });
        if let Some(detail) = live.detail.as_mut().filter(|_| idle) {
            detail.stop_said = None;
        }
    }

    fn toggle_background(&mut self, cx: &mut Context<Self>) {
        self.background_open = !self.background_open;
        let open = self.background_open;
        if let Some(detail) = self.detail_mut() {
            detail.background_open = open;
        }
        if let Err(e) = self.save_config(|saved| saved.background_hidden = !open) {
            self.notice = Some(i18n::text_with("app-background-not-kept", [("error", e.into())]).into());
        }
        cx.notify();
    }

    /// Brings back a hibernated session that could not be. Why it could not be sent, or why it failed, is said in the
    /// session's note in place of what it says, until it is asked again (gasho-web's HibernationNotice).
    fn wake(&mut self, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let (Some((_, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return;
        };
        if detail.waking.is_some() {
            return;
        }
        let message = ClientToHub::SessionWake {
            request_id: request_id.clone(),
            machine: detail.transcript.machine.clone(),
            session_id: detail.transcript.session_id.clone(),
        };
        let sent = live
            .send(&message)
            .map_err(|e| composer::WakeError::new(e.to_string(), session));
        let Some(detail) = &mut live.detail else {
            return;
        };
        match sent {
            Ok(()) => {
                detail.waking = Some(request_id);
                detail.wake_error = None;
            }
            Err(error) => detail.wake_error = Some(error),
        }
        cx.notify();
    }

    /// Keeps `pick` for the next message, and `close`s the popover it was picked in.
    fn pick(&mut self, pick: pickers::Pick, close: bool, cx: &mut Context<Self>) {
        if let pickers::Pick::More(more) = pick {
            // The list stays open, the keys on the model picked among the others, else on the first of them, or back
            // on 「その他のモデル」 (gasho-web's `openMore` and `back`).
            if let Some(detail) = self.detail_mut() {
                detail.models_more = more;
            }
            let row = self.box_pickers().and_then(|p| {
                let to = if more { &*p.model } else { pickers::MORE };
                p.models.iter().position(|m| m.id == to)
            });
            self.list_keys.active = Some(row.unwrap_or(usize::from(more)));
            cx.notify();
            return;
        }
        if let Some(detail) = self.detail_mut() {
            pick.keep(&mut detail.picks);
        }
        if close {
            self.popover = None;
        }
        cx.notify();
    }

    /// Opens the effort level's slider, or closes it.
    fn toggle_effort_slider(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_popover(Popover::EffortSlider, cx);
        if self.popover == Some(Popover::EffortSlider) {
            // As Radix gives its slider the focus: the keys move it, not the cursor of the message box.
            window.focus(&self.focus, cx);
        }
    }

    /// The keys of the open slider of the effort level, as Radix's slider takes them: whether `key` was one.
    fn effort_slider_key(&mut self, key: &str, shift: bool, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), &live.detail) else {
            return false;
        };
        let catalog = pickers::catalog_of(machine, session);
        let Some(pickers) = pickers::pickers(machine, session, &detail.picks, now_ms(), catalog) else {
            return false;
        };
        let Some(slider) = &pickers.efforts else {
            return false;
        };
        let Some(to) = slider.step(key, shift) else {
            return false;
        };
        if let Some(level) = slider.moved(to) {
            let pick = pickers.pick_effort(level.id.clone());
            self.pick(pick, false, cx);
        }
        true
    }

    /// Turns `tool` on or off for the next message, from what is picked or what the session uses `now`.
    fn toggle_prompt_tool(&mut self, tool: pickers::Tool, now: bool, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            let pick = match tool {
                pickers::Tool::Ultracode => &mut detail.picks.ultracode,
                pickers::Tool::Fast => &mut detail.picks.fast,
            };
            *pick = Some(!pick.unwrap_or(now));
        }
        cx.notify();
    }

    /// Copies a code block's `code`, and has its button say so for `hold`.
    fn copy_code(&mut self, key: &str, code: &str, hold: Duration, cx: &mut Context<Self>) {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.to_owned()));
        let timer = cx.background_executor().timer(hold);
        let at = trial::Conversation::now();
        let until = cx.spawn(async move |this, cx| {
            timer.await;
            this.update(cx, |this, cx| {
                at.on(this, |this| {
                    if let Some(detail) = this.detail_mut() {
                        detail.copied = None;
                    }
                });
                cx.notify();
            })
            .ok();
        });
        if let Some(detail) = self.detail_mut() {
            detail.copied = Some(key.to_owned());
            detail.copied_until = Some(until);
        }
        cx.notify();
    }

    fn open_viewer(&mut self, paths: Vec<String>, index: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.viewer = Some(Viewer {
                paths,
                index,
                actual: false,
                stage: None,
            });
        }
        self.read_viewed_image(cx);
        cx.notify();
    }

    fn step_viewer(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.viewer.as_mut()) {
            let len = viewer.paths.len() as isize;
            viewer.index = (viewer.index as isize + by).rem_euclid(len.max(1)) as usize;
            viewer.actual = false;
        }
        self.read_viewed_image(cx);
        cx.notify();
    }

    /// Reads the image the viewer shows, when it is not read yet: one Claude offered as a file is read only once opened.
    fn read_viewed_image(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let online = detail::Files::of(live).online;
        let Some(path) = live.detail.as_ref().and_then(|d| {
            d.viewer
                .as_ref()
                .and_then(|v| v.paths.get(v.index))
                .filter(|p| !d.media.contains_key(*p))
        }) else {
            return;
        };
        if online {
            self.spawn_media(path.clone(), cx);
        }
    }

    /// Shows the viewer's image at its own size, or fit to the window again.
    fn toggle_viewer_size(&mut self, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.viewer.as_mut()) {
            viewer.actual = !viewer.actual;
        }
        cx.notify();
    }

    fn measure_viewer_stage(&mut self, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        if let Some(viewer) = self.detail_mut().and_then(|d| d.viewer.as_mut())
            && viewer.stage != Some(bounds)
        {
            viewer.stage = Some(bounds);
            cx.notify();
        }
    }

    /// Whether an image or a file is open over the whole window, and drawn: a dialog or the settings show in its place.
    fn viewer_shown(&self) -> bool {
        !self.modal_open() && self.detail_ref().is_some_and(|detail| detail.viewing())
    }

    /// Closes the image or the file seen over the window: one opened from another file there goes back to that file.
    fn close_viewed(&mut self, cx: &mut Context<Self>) {
        if self.detail_mut().is_some_and(trial::close_inner_file) {
            cx.notify();
        } else {
            self.close_viewer(cx);
        }
    }

    fn close_viewer(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.stop_viewing();
        }
        cx.notify();
    }

    fn scroll_to_latest(&mut self, cx: &mut Context<Self>) {
        let reduced = anim::motion_reduced(cx);
        if let Some(detail) = self.detail_mut() {
            detail.glide_to_end(cx.background_executor().now(), reduced);
        }
        cx.notify();
    }

    /// The message box over the end of the conversation is now `height` tall, its working server `online` or not: the
    /// conversation stays at its end if it was there, but where it is read as the working server goes or comes back.
    fn composer_resized(&mut self, height: Pixels, online: bool, cx: &mut Context<Self>) {
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let turned = std::mem::replace(&mut detail.composer_online, online) != online;
        if detail.composer_height != height {
            if !turned && detail.near_end() {
                detail.scroll_to_bottom();
            }
            detail.composer_height = height;
            cx.notify();
        }
    }

    /// Opens the list of the messages sent from its pill, or closes it.
    fn toggle_sent_prompts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.toggle_popover(Popover::SentPrompts, cx);
        let open = self.popover == Some(Popover::SentPrompts);
        if let Some(detail) = self.detail_mut() {
            detail.sent_highlight = None;
            detail.sent_center.set(open);
        }
        if open {
            // As Radix gives its menu the focus: the keys go to the list, not to the message box.
            window.focus(&self.focus, cx);
        }
    }

    /// Opens it as a key pressed on the pill does, its first item highlighted, as Radix's menu: the pill keeps the focus,
    /// and the keys go on from it to the list ([`Self::sent_prompts_key`]).
    fn open_sent_prompts_by_key(&mut self, cx: &mut Context<Self>) {
        self.toggle_popover(Popover::SentPrompts, cx);
        if let Some(detail) = self.detail_mut() {
            detail.sent_highlight = Some(0);
            detail.sent_center.set(true);
        }
    }

    fn highlight_sent(&mut self, item: Option<usize>, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && detail.sent_highlight != item
        {
            detail.sent_highlight = item;
            cx.notify();
        }
    }

    /// The pointer left `item` of the list of the messages sent: it is highlighted no more, unless the keys moved on.
    fn unhighlight_sent(&mut self, item: usize, cx: &mut Context<Self>) {
        if self
            .detail_ref()
            .is_some_and(|detail| detail.sent_highlight == Some(item))
        {
            self.highlight_sent(None, cx);
        }
    }

    /// Scrolls the transcript to the message sent at its `row`, and closes the list of them.
    fn pick_sent_prompt(&mut self, row: usize, cx: &mut Context<Self>) {
        let reduced = anim::motion_reduced(cx);
        if let Some(detail) = self.detail_mut() {
            detail.scroll_to_sent(row, cx.background_executor().now(), reduced);
        }
        self.close_popover(cx);
    }

    /// The keys of the open list of the messages sent, as Radix's menu takes them: whether `key` was one.
    fn sent_prompts_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Some(detail) = self.detail_mut() else {
            return false;
        };
        if matches!(key, "enter" | "space") {
            let Some(row) = detail::highlighted_sent_row(detail) else {
                return false;
            };
            self.pick_sent_prompt(row, cx);
        } else if detail::step_sent_highlight(detail, key) {
            cx.notify();
        } else {
            return false;
        }
        true
    }

    /// What the "/" list shows for what is written now, or `None` while it shows nothing: there is no "/" query, the
    /// session takes no input or lists no skills, Esc closed it, or no skill has the name and there is nothing to say
    /// (gasho-web's `slashShown`, but for the focus, which [`Self::render`] looks at).
    fn slash_matches(&self, cx: &App) -> Option<detail::SlashView> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, session) = live.open_session()?;
        // gasho-web's MessageInput, a chat's box, lists no skills after "/"; nor does a box that is `disabled` (the
        // working server offline).
        if session.profile == Some(SessionProfile::Chat)
            || !machine.connected
            || !machine.can_do(session.agent(), "skills")
        {
            return None;
        }
        let detail = live.detail.as_ref()?;
        let text = self.inputs[INPUT].read(cx).text();
        let query = slash::query(text)?;
        if detail.slash_closed.as_deref() == Some(text) {
            return None;
        }
        let skills = detail.skills.as_deref().filter(|_| machine.can_list_skills);
        let found: Vec<(SkillInfo, usize)> = slash::matches(skills.unwrap_or_default(), query)
            .into_iter()
            .map(|m| (m.skill.clone(), m.at))
            .collect();
        // gasho-web's `commandsNote`: said while no skill is listed at all.
        let note: Option<SharedString> = if !machine.can_list_skills {
            Some(i18n::text("app-skills-outdated").into())
        } else if skills.is_some_and(|s| !s.is_empty()) {
            None
        } else if let Some(error) = &detail.skills_error {
            Some(i18n::text_with("app-skills-failed", [("error", error.as_str().into())]).into())
        } else if detail.skills_request.is_some() || skills.is_none() {
            Some(i18n::text("app-skills-loading").into())
        } else {
            None
        };
        (!found.is_empty() || note.is_some()).then_some(detail::SlashView {
            found,
            typed: query.len(),
            note,
        })
    }

    /// Keeps the "/" list's row on the first one when the query changes, and gives the keys to the "/" or ":" list
    /// while it has rows.
    fn sync_slash(&mut self, cx: &mut Context<Self>) {
        let query = slash::query(self.inputs[INPUT].read(cx).text()).map(str::to_owned);
        if query != self.slash_query {
            // The skills are read again as the list opens, unless they were a moment ago (gasho-web's
            // `onCommandsOpen`).
            if self.slash_query.is_none()
                && query.is_some()
                && let Screen::Connected(live) = &mut self.screen
            {
                live.read_skills();
            }
            self.slash_query = query;
            if let Some(detail) = self.detail_mut() {
                detail.slash_active = None;
                composer::scroll_to_suggestion(&detail.slash_scroll, 0);
            }
        }
        self.sync_emoji(cx);
        let listing = self.emoji_matches().is_some() || self.slash_matches(cx).is_some_and(|m| !m.found.is_empty());
        // gasho-web leaves the Markdown of a shell command as typed (`shellMode ? [] : markdownLooks`).
        let shell = self.shell_input_open(cx);
        self.inputs[INPUT].update(cx, |input, cx| {
            input.set_intercept(listing);
            input.set_markdown(!shell, cx);
        });
    }

    /// The emoji the ":" list shows for the name typed, or `None` while it shows nothing: no name is typed, none has
    /// it, or Esc closed it.
    fn emoji_matches(&self) -> Option<Vec<emoji::Match>> {
        let detail = self.detail_ref()?;
        // `!disabled`: none while the working server is offline.
        if let Screen::Connected(live) = &self.screen
            && live.open_session().is_some_and(|(m, _)| !m.connected)
        {
            return None;
        }
        let typed = self.emoji_typed.as_ref()?;
        if detail.emoji_closed.as_ref() == Some(typed) {
            return None;
        }
        (!self.emoji_found.is_empty()).then(|| self.emoji_found.clone())
    }

    /// Reads the ":" and name before the message box's cursor, as gasho-web's `prompt-input.tsx` does. Only a change of
    /// the text finds one: a cursor moved into a name, or back to one closed by Esc, would make the next Enter put an
    /// emoji in place of the part before it instead of a line break. None while the IME converts (the name is its own
    /// until it is written), and read again once it has.
    fn sync_emoji(&mut self, cx: &mut Context<Self>) {
        // A shell command is not prose (gasho-web's `!shellMode`).
        let shell = self.shell_input_open(cx);
        let input = self.inputs[INPUT].read(cx);
        let (text, at, composing) = (input.text(), input.selected_range(), input.is_composing());
        let found = (!composing && !shell && at.is_empty())
            .then(|| emoji::query(&text[..at.start]))
            .flatten();
        let changed = text != self.emoji_seen.0 || self.emoji_seen.1 && !composing;
        let typed = match found {
            Some(found) if self.emoji_typed.as_ref() == Some(&found) => Some(found),
            found if changed => found,
            _ => None,
        };
        if changed {
            self.emoji_seen = (text.to_owned(), composing);
        }
        if typed != self.emoji_typed {
            if let Some(detail) = self.detail_mut() {
                detail.emoji_active = 0;
                composer::scroll_to_suggestion(&detail.emoji_scroll, 0);
                if typed.is_none() {
                    detail.emoji_closed = None;
                }
            }
            self.emoji_found = typed.as_ref().map_or_else(Vec::new, |t| emoji::matches(&t.name));
            self.emoji_typed = typed;
        }
    }

    fn emoji_nav(&mut self, nav: Nav, cx: &mut Context<Self>) {
        let Some(found) = self.emoji_matches() else {
            return;
        };
        let typed = self.emoji_typed.clone();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let len = found.len();
        match nav {
            Nav::Up | Nav::Down => {
                let step = if nav == Nav::Up { len - 1 } else { 1 };
                detail.emoji_active = (detail.emoji_active.min(len - 1) + step) % len;
                composer::scroll_to_suggestion(&detail.emoji_scroll, detail.emoji_active);
            }
            Nav::Tab | Nav::Enter => {
                let at = detail.emoji_active.min(len - 1);
                self.pick_emoji(found[at].emoji, cx);
                return;
            }
            Nav::Close => detail.emoji_closed = typed,
        }
        cx.notify();
    }

    /// Puts `emoji` in place of the ":" and name before the message box's cursor.
    fn pick_emoji(&mut self, emoji: &str, cx: &mut Context<Self>) {
        let input = self.inputs[INPUT].read(cx);
        let at = input.selected_range();
        let Some((text, cursor)) = at
            .is_empty()
            .then(|| emoji::complete(input.text(), at.start, emoji))
            .flatten()
        else {
            return;
        };
        self.history_edited();
        // As typed: Ctrl+Z takes the emoji back to its name (gasho-web's `putEmoji`).
        self.inputs[INPUT].update(cx, |input, cx| input.edit_text_at(&text, cursor, cx));
        cx.notify();
    }

    fn hover_emoji(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && detail.emoji_active != row
        {
            detail.emoji_active = row;
            cx.notify();
        }
    }

    /// The keys of the "/" list: Enter with no row chosen sends what was typed ([`Root::slash_nav`]), or does it where it
    /// is a command the box does itself.
    fn slash_key(&mut self, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.detail_ref().is_some_and(|d| d.slash_active.is_some());
        if nav == Nav::Enter && !chosen && trial::take_command(self, window, cx) {
            return;
        }
        self.slash_nav(nav, cx);
    }

    /// gasho-web's: no row is chosen until ↑↓ (or the pointer) choose one. Enter puts the chosen row, and sends what was
    /// typed while none is, since Claude Code's own commands (/review, /help) are not in the list. Tab puts the chosen
    /// row, or the first.
    fn slash_nav(&mut self, nav: Nav, cx: &mut Context<Self>) {
        let Some(found) = self.slash_matches(cx).map(|m| m.found) else {
            return;
        };
        let text = self.inputs[INPUT].read(cx).text().to_owned();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        let len = found.len();
        let chosen = detail.slash_active.filter(|_| len > 0).map(|at| at.min(len - 1));
        match nav {
            Nav::Up | Nav::Down if len > 0 => {
                let down = nav == Nav::Down;
                let next = match chosen {
                    None if down => 0,
                    None => len - 1,
                    Some(at) if down => (at + 1) % len,
                    Some(at) => (at + len - 1) % len,
                };
                detail.slash_active = Some(next);
                composer::scroll_to_suggestion(&detail.slash_scroll, next);
            }
            Nav::Tab | Nav::Enter => {
                let at = if nav == Nav::Tab { chosen.or(Some(0)) } else { chosen };
                match at.and_then(|at| found.get(at)) {
                    Some((skill, _)) => self.pick_skill(skill, cx),
                    None if nav == Nav::Enter => self.send_input(cx),
                    None => {}
                }
                return;
            }
            Nav::Close => detail.slash_closed = Some(text),
            Nav::Up | Nav::Down => {}
        }
        cx.notify();
    }

    fn pick_skill(&mut self, skill: &SkillInfo, cx: &mut Context<Self>) {
        self.history_edited();
        self.box_rewritten(cx);
        self.set_value(INPUT, &slash::complete(skill), cx);
        cx.notify();
    }

    fn history_edited(&mut self) {
        if let Some(key) = self
            .detail_ref()
            .map(|d| (d.transcript.machine.clone(), d.transcript.session_id.clone()))
            && let Some(history) = self.prompt_histories.get_mut(&key)
        {
            history.on_edit();
        }
    }

    fn recall_history(&mut self, nav: HistoryNav, cx: &mut Context<Self>) {
        let Some(key) = self
            .detail_ref()
            .map(|d| (d.transcript.machine.clone(), d.transcript.session_id.clone()))
        else {
            return;
        };
        let current = self.inputs[INPUT].read(cx).text().to_owned();
        let Some(history) = self.prompt_histories.get_mut(&key) else {
            return;
        };
        let next = match nav {
            HistoryNav::Up => history.recall_up(&current).map(|s| (s.to_owned(), 0usize)),
            HistoryNav::Down => history.recall_down().map(|s| (s.to_owned(), s.len())),
        };
        if let Some((text, cursor)) = next {
            self.inputs[INPUT].update(cx, |input, cx| input.set_text_at(&text, cursor, cx));
            self.box_rewritten(cx);
        }
    }

    fn outside_banner_for(&self, live: &Live, machine_id: &str, worktree_path: &str) -> Option<OutsideBanner> {
        let worktree_key = worktree::key(machine_id, worktree_path);
        let notice = self.outside_notices.get(&worktree_key).cloned();
        let machine = live.machines.list.iter().find(|m| m.id == machine_id)?;
        let outside_ids: Vec<String> = outside::outside_sessions(machine, worktree_path)
            .into_iter()
            .map(|s| s.session_id.clone())
            .collect();
        let visible = self.outside_dismissed.is_visible(&worktree_key, &outside_ids);
        if !visible && notice.is_none() {
            return None;
        }
        Some(OutsideBanner {
            machine_id: machine_id.to_owned(),
            worktree_path: worktree_path.to_owned(),
            worktree_key,
            outside_ids,
            usable: machine.connected && machine.can_end,
            notice,
        })
    }

    /// Closes the banner of the worktree `worktree_key` over the conversations open outside Gasho now, and keeps that
    /// for the next run. Not kept, it stays closed for this run only, as gasho-web's blocked localStorage does.
    fn dismiss_outside(&mut self, worktree_key: &str, outside_ids: Vec<String>, cx: &mut Context<Self>) {
        self.outside_dismissed.dismiss(worktree_key, outside_ids);
        let dismissed = self.outside_dismissed.clone();
        if let Err(e) = self.save_config(|saved| saved.outside_dismissed = dismissed) {
            eprintln!("Gasho の外の会話の帯を閉じたことを保存できませんでした: {e}");
        }
        cx.notify();
    }

    fn clear_outside_notice(&mut self, worktree_key: &str, cx: &mut Context<Self>) {
        self.outside_notices.remove(worktree_key);
        cx.notify();
    }

    fn hover_slash(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && detail.slash_active != Some(row)
        {
            detail.slash_active = Some(row);
            cx.notify();
        }
    }
}

fn decode_thumbnail(
    mime: Option<&str>,
    bytes: &mut Vec<u8>,
    renderer: &gpui::SvgRenderer,
) -> Option<Arc<gpui::RenderImage>> {
    if !attachment::should_decode_thumbnail(mime, bytes) {
        return None;
    }
    let format = mime.and_then(gpui::ImageFormat::from_mime_type)?;
    let decode = |bytes: Vec<u8>| {
        let image = gpui::Image::from_bytes(format, bytes);
        (image.to_image_data(renderer.clone()).ok(), image.bytes)
    };
    let full = match format {
        gpui::ImageFormat::Svg => {
            let edge = gpui::DevicePixels(attachment::THUMBNAIL_EDGE_PX as i32);
            let svg = renderer.parse_svg(bytes).ok()?;
            let as_wide = gpui::SvgSize::Size(gpui::size(edge, edge));
            renderer.render_parsed(&svg, as_wide).ok()?
        }
        gpui::ImageFormat::Gif => decode(attachment::first_gif_frame(bytes)?).0?,
        _ => {
            let (decoded, file) = decode(std::mem::take(bytes));
            *bytes = file;
            decoded?
        }
    };
    let size = full.size(0);
    let (w, h) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
    if w <= attachment::THUMBNAIL_EDGE_PX && h <= attachment::THUMBNAIL_EDGE_PX {
        return Some(full);
    }
    let raw = full.as_bytes(0)?;
    let bmp = attachment::downsample_bgra_to_bmp(
        raw,
        w,
        h,
        attachment::THUMBNAIL_EDGE_PX,
        theme::to_hex(theme::SURFACE_RAISED()),
    )?;
    drop(full);
    gpui::Image::from_bytes(gpui::ImageFormat::Bmp, bmp)
        .to_image_data(renderer.clone())
        .ok()
}

fn image_extension(format: gpui::ImageFormat) -> &'static str {
    match format {
        gpui::ImageFormat::Png => "png",
        gpui::ImageFormat::Jpeg => "jpg",
        gpui::ImageFormat::Webp => "webp",
        gpui::ImageFormat::Gif => "gif",
        gpui::ImageFormat::Svg => "svg",
        gpui::ImageFormat::Bmp => "bmp",
        gpui::ImageFormat::Tiff => "tif",
        gpui::ImageFormat::Ico => "ico",
        gpui::ImageFormat::Pnm => "pnm",
    }
}

#[cfg(not(target_family = "wasm"))]
fn default_download_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_DOWNLOAD_DIR").map(PathBuf::from)
        && dir.is_dir()
    {
        return dir;
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(home) = home {
        let downloads = home.join("Downloads");
        if downloads.is_dir() {
            return downloads;
        }
        if home.is_dir() {
            return home;
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Whether a session's footer shows the limits of its account of Antigravity: one of Antigravity, on a machine that
/// reads them.
pub(crate) fn reads_agy_usage(machine: &MachineInfo, session: &SessionInfo) -> bool {
    session.agent() == ANTIGRAVITY && machine.can_read_antigravity_usage
}

#[cfg(test)]
mod shortcut_tests {
    use super::{Keystroke, palette, remove_session_key, shortcut_modifier, worktree_key};

    #[test]
    fn remove_shortcut_requires_alt_and_the_platform_modifier() {
        for apple in [false, true] {
            for (key, matches) in [
                ("cmd-alt-w", apple),
                ("ctrl-alt-w", true),
                ("cmd-w", false),
                ("ctrl-w", false),
                ("cmd-alt-shift-w", false),
                ("ctrl-alt-shift-w", false),
                ("ctrl-cmd-alt-w", false),
                ("cmd-alt-q", false),
                ("ctrl-alt-q", false),
            ] {
                let keystroke = Keystroke::parse(key).unwrap();
                assert_eq!(
                    remove_session_key(&keystroke, apple, false),
                    matches,
                    "{key}, apple: {apple}"
                );
            }
        }
    }

    // gasho-web's `shortcutOf`: on a Mac, ⌘ or Ctrl, but not Ctrl in a box that text is written in, where Ctrl with a
    // letter moves the cursor; elsewhere Ctrl alone.
    #[test]
    fn a_mac_takes_ctrl_for_the_shortcuts_outside_a_box_text_is_written_in() {
        let modifiers = |key: &'static str| Keystroke::parse(key).unwrap().modifiers;
        for (key, apple, typing, takes) in [
            ("cmd-k", true, false, true),
            ("cmd-k", true, true, true),
            ("ctrl-k", true, false, true),
            ("ctrl-k", true, true, false),
            ("ctrl-k", false, false, true),
            ("ctrl-k", false, true, true),
            ("cmd-k", false, false, false),
        ] {
            assert_eq!(
                shortcut_modifier(modifiers(key), apple, typing),
                takes,
                "{key}, apple: {apple}, typing: {typing}"
            );
        }
        let keystroke = |key: &'static str| Keystroke::parse(key).unwrap();
        assert_eq!(worktree_key(&keystroke("ctrl-alt-up"), true, false), Some(-1));
        assert_eq!(worktree_key(&keystroke("ctrl-alt-down"), true, true), None);
        assert_eq!(worktree_key(&keystroke("cmd-alt-down"), true, true), Some(1));
        assert!(remove_session_key(&keystroke("ctrl-alt-w"), true, false));
        assert!(!remove_session_key(&keystroke("ctrl-alt-w"), true, true));
    }

    // gasho-web's `shortcutKeys`: each key a chip of its own.
    #[test]
    fn a_shortcut_s_keys_are_the_platform_s() {
        let (remove, palette) = if cfg!(target_os = "macos") {
            (["⌥", "⌘", "W"].as_slice(), ["⌘", "K"].as_slice())
        } else {
            (["Ctrl", "Alt", "W"].as_slice(), ["Ctrl", "K"].as_slice())
        };
        assert_eq!(palette::shortcut_keys(true, "W"), remove);
        assert_eq!(palette::shortcut_keys(false, "K"), palette);
    }
}

#[cfg(test)]
mod history_tests {
    use super::{CommandResult, History};

    // gasho-web's `SessionHistory`: what the server says of why the list or a resume failed, as it says it; else its
    // own words.
    #[test]
    fn the_history_says_why_as_the_server_says_it_else_gasho_web_s_words() {
        for (resuming, error, said) in [
            (false, Some("読めません"), "読めません"),
            (false, None, "過去の会話を読み込めませんでした。"),
            (true, Some("開けません"), "開けません"),
            (true, None, "会話を開き直せませんでした。"),
        ] {
            let mut history = History::default();
            if resuming {
                history.resuming = Some(("r".into(), "c".into()));
            } else {
                history.reading = Some("r".into());
            }
            let failed = CommandResult {
                error: error.map(str::to_owned),
                ..CommandResult::default()
            };
            assert_eq!(history.result("r", &failed), None);
            assert_eq!(history.error.as_deref(), Some(said), "resuming: {resuming}");
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    // As gasho-web: a gasho-hub whose protocol does not go with the app is connected to, and a band above the screen
    // tells it while the connection says so.
    #[test]
    fn the_open_list_of_the_messages_sent_takes_the_keys_as_radix_s_menu() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let detail = root.detail_mut().unwrap();
                detail.transcript.loaded = true;
                detail.transcript.entries = ["直して", "テストも"]
                    .map(|text| TranscriptEntry {
                        uuid: text.into(),
                        role: TranscriptRole::User,
                        blocks: vec![TranscriptBlock::Text {
                            text: text.into(),
                            html: vec![],
                        }]
                        .into(),
                        ..TranscriptEntry::default()
                    })
                    .to_vec();
                root.popover = Some(Popover::SentPrompts);
                let highlight = |root: &Root| root.detail_ref().unwrap().sent_highlight;

                // Nothing to pick before one is highlighted, nor other keys to take.
                assert!(!root.sent_prompts_key("enter", cx));
                assert!(!root.sent_prompts_key("left", cx));
                assert!(root.sent_prompts_key("up", cx));
                assert_eq!(highlight(root), Some(1));
                assert!(root.sent_prompts_key("home", cx));
                assert_eq!(highlight(root), Some(0));
                assert!(root.sent_prompts_key("space", cx));
                assert_eq!(root.popover, None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_gasho_hub_of_another_protocol_is_used_and_told_above_the_screen() {
        use test_hub::{Reply, Server, health, not_found, temp_dir};

        gpui_platform::headless().run(|cx| {
            for (protocol, mismatch) in [(0, ProtocolMismatch::HubTooOld(0)), (2, ProtocolMismatch::HubTooNew(2))] {
                let server = Server::start(move |request| match request.path.as_str() {
                    "/api/health" => health(protocol),
                    "/api/me" if request.header("cookie") == Some("gasho_device=dev.tok") => {
                        Reply::json(200, r#"{"id":"dev","name":"test"}"#)
                    }
                    _ => not_found(),
                });
                let dir = temp_dir("protocol-band");
                let path = dir.join("gpui.json");
                let root = cx.new(|cx| root_for_test("m1", "s1", cx));
                root.update(cx, |root, cx| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    config::save(
                        &path,
                        &config::Config {
                            server: server.url.clone(),
                            device: Some(live.connected.device.clone()),
                            chat_text_size: None,
                            notify: None,
                            sidebar: config::Sidebar::default(),
                            home_tile_order: Vec::new(),
                            tab_order: Default::default(),
                            panel_width: None,
                            settings_open: Vec::new(),
                            background_hidden: false,
                            panel_flags: Default::default(),
                            outside_dismissed: Default::default(),
                            theme: Default::default(),
                            picked_theme: None,
                            reactions_opened: Default::default(),
                            reactions_last: None,
                            session_header_hidden: false,
                            ctrl_enter_send: false,
                            language: None,
                            plugin_kept: Default::default(),
                            #[cfg(feature = "canary")]
                            plugin_views: Default::default(),
                        },
                    )
                    .unwrap();
                    root.connect_done(gasho_gpui::http::block_on(session::connect(&root.agent, &path)), cx);
                    let Screen::Connected(live) = &mut root.screen else {
                        panic!("a gasho-hub of another protocol is connected to");
                    };
                    assert_eq!(live.connected.me.name, "test");
                    let (socket, _) = live.ws.take().expect("the connection is opened");
                    socket.join();
                    assert_eq!(&server.routes()[..2], ["GET /api/health", "GET /api/me"]);

                    let protocol = |root: &Root| match &root.screen {
                        Screen::Connected(live) => live.protocol,
                        _ => panic!("the screen stays connected"),
                    };
                    root.ws_event(ws::Event::Protocol(Some(mismatch)), cx);
                    assert_eq!(protocol(root), Some(mismatch));
                    // gasho-hub was updated while the app ran: the next connection tells so.
                    root.ws_event(ws::Event::Protocol(None), cx);
                    assert_eq!(protocol(root), None);
                });
                std::fs::remove_dir_all(dir).unwrap();
            }
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `readableEntries`: an entry of another shape no longer loses the whole page, which stayed loading.
    #[test]
    fn a_page_with_an_entry_of_another_shape_is_shown_with_it_marked_in_its_place() {
        use gasho_gpui::transcript_group::{Item, Part};
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        let page: HubToClient = serde_json::from_str(
            r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","start":0,"total":3,"entries":[
              {"uuid":"u1","role":"user","blocks":[{"type":"text","text":"直して"}]},
              {"uuid":"x1","role":"assistant","blocks":[{"text":"no type"}]},
              {"uuid":"a1","role":"assistant","blocks":[{"type":"text","text":"直しました"}]}]}"#,
        )
        .unwrap();
        root.update(&mut app, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.detail.as_mut().unwrap().loading = Some(Loading::Last);
            live.message_for_detail(page);
            let detail = live.detail.as_ref().unwrap();
            assert!(detail.loading.is_none());
            assert!(detail.transcript.entries[1].unreadable);
            assert_eq!(
                transcript_group::group(&detail.transcript.entries),
                [
                    Item::Entry {
                        entry: 0,
                        parts: vec![Part::Said(0)]
                    },
                    Item::Entry {
                        entry: 1,
                        parts: vec![]
                    },
                    Item::Entry {
                        entry: 2,
                        parts: vec![Part::Said(0)]
                    },
                ]
            );
        });
    }

    // gasho-web's `useCopy`: a code block's button says it copied for 1.8 seconds from the last copy.
    #[test]
    fn a_copied_code_block_says_so_until_its_time_is_up() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        let copied = |app: &mut gpui::TestAppContext| {
            root.read_with(app, |root, _| {
                root.detail_ref().and_then(|detail| detail.copied.clone())
            })
        };
        let copy = |app: &mut gpui::TestAppContext, key: &str| {
            root.update(app, |root, cx| root.copy_code(key, "ls", markdown_view::COPIED_FOR, cx));
        };
        copy(&mut app, "a");
        assert_eq!(app.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("ls"));
        app.executor().advance_clock(Duration::from_millis(1000));
        copy(&mut app, "b");
        app.executor().advance_clock(Duration::from_millis(1799));
        app.run_until_parked();
        assert_eq!(copied(&mut app).as_deref(), Some("b"));
        app.executor().advance_clock(Duration::from_millis(1));
        app.run_until_parked();
        assert_eq!(copied(&mut app), None);
    }

    // gasho-web's `MOVE_ERROR_MS`: why a worktree could not be put under another heading is told for 10 seconds.
    #[test]
    fn a_worktree_that_could_not_be_moved_is_told_for_ten_seconds() {
        let mut app = gpui::TestAppContext::single();
        let root = app.new(|cx| {
            let mut root = root_for_test("m1", "s1", cx);
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![
                    serde_json::from_value(serde_json::json!({
                        "id": "m1", "name": "box", "connected": true,
                        "sessions": [{"sessionId": "s1", "managed": true, "cwd": "/repo", "status": "idle"}]
                    }))
                    .unwrap(),
                ]
                .into();
            }
            root
        });
        let key = worktree::key("m1", "/repo");
        root.update(&mut app, |root, cx| {
            let refused = Refused {
                key,
                reason: "見出しがありません".into(),
                drop: (1, 0),
            };
            root.show_move_error(&[refused], cx)
        });
        let told = |app: &mut gpui::TestAppContext| {
            root.read_with(app, |root, _| {
                root.sidebar.move_error.as_ref().map(|(text, _)| text.clone())
            })
        };
        assert_eq!(
            told(&mut app).as_ref().map(SharedString::as_str),
            Some("「repo」を移せませんでした（見出しがありません）。")
        );
        app.executor().advance_clock(MOVE_ERROR - Duration::from_millis(1));
        app.run_until_parked();
        assert!(told(&mut app).is_some());
        app.executor().advance_clock(Duration::from_millis(1));
        app.run_until_parked();
        assert_eq!(told(&mut app), None);
    }

    /// A BMP of `width` × `height` grey pixels, for an image to show.
    pub(super) fn bmp(width: u32, height: u32) -> Vec<u8> {
        let data = (width * 3).div_ceil(4) * 4 * height;
        let mut bytes = b"BM".to_vec();
        bytes.extend((54 + data).to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend(54u32.to_le_bytes());
        bytes.extend(40u32.to_le_bytes());
        bytes.extend(width.to_le_bytes());
        bytes.extend(height.to_le_bytes());
        bytes.extend(1u16.to_le_bytes());
        bytes.extend(24u16.to_le_bytes());
        bytes.extend([0; 24]);
        bytes.resize(bytes.len() + data as usize, 0x80);
        bytes
    }

    /// Connects `root` to the hub at `url` (a [`super::test_hub::ws_hub`]), as it connects once it has signed in.
    pub(super) fn connect_for_test(root: &mut Root, url: &str, cx: &mut Context<Root>) {
        use std::{sync::mpsc, time::Duration};

        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let (connected_tx, connected_rx) = mpsc::channel();
        let client = ws::Client::start(url, &live.connected.device, ws::Options::default(), move |event| {
            if event == ws::Event::Connected {
                connected_tx.send(event).ok();
            }
        })
        .unwrap();
        live.ws = Some((client, cx.spawn(async |_, _| {})));
        root.ws_event(connected_rx.recv_timeout(Duration::from_secs(5)).unwrap(), cx);
    }

    pub(super) fn root_for_test(open_machine: &str, open_session: &str, cx: &mut Context<Root>) -> Root {
        let inputs = [
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(true, "", "", cx).prompt().tab_stop()),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx).chat_name()),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx).tab_stop()),
            cx.new(|cx| TextInput::new(false, "", "", cx).tab_stop()),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx)),
            cx.new(|cx| TextInput::new(false, "", "", cx).tab_stop()),
            cx.new(|cx| TextInput::new(false, "", "", cx).tab_stop()),
            cx.new(|cx| TextInput::new(false, "", "", cx).max_chars(dialogs::session_fork::MAX_SESSION_NAME)),
            cx.new(|cx| TextInput::new(false, "", "", cx).max_len(worktree::MAX_NAME)),
            cx.new(|cx| TextInput::new(false, "", "", cx).palette_box()),
            cx.new(|cx| TextInput::new(false, "", "コード", cx).small_code()),
            cx.new(|cx| TextInput::new(false, "", "", cx).form()),
            cx.new(|cx| TextInput::new(false, "", "", cx).form().mono()),
            cx.new(|cx| TextInput::new(false, "", "", cx).form().mono()),
            cx.new(|cx| TextInput::new(false, "", "", cx).form().mono()),
            cx.new(|cx| TextInput::new(false, "", "", cx).form().mono().right_room(36.)),
            cx.new(|cx| TextInput::new(false, "", "", cx).form().max_chars(reactions::MAX_NAME)),
        ];
        let connected = Connected {
            server: "http://127.0.0.1:0".into(),
            device: config::Device {
                device_id: "dev".into(),
                token: "tok".into(),
                name: "test".into(),
            },
            me: hub::Me {
                id: "dev".into(),
                name: "test".into(),
            },
        };
        let live = Live {
            connected,
            link: Link::Online,
            machines: Machines::default(),
            reaction_records: reactions::Records::default(),
            senju: screens::SenjuOps::default(),
            route: Route::Session {
                machine: open_machine.into(),
                session_id: open_session.into(),
            },
            #[cfg(feature = "just-chat")]
            chat: just_chat::ChatPage::default(),
            ws: None,
            // Read with its turns asked for, which came without: the conversation as a whole until a test gives it
            // turns, as gasho-web's `fallback` (the pages show once it has them).
            detail: Some({
                let mut detail = Detail::new(open_machine, open_session, false);
                detail.transcript.loaded = true;
                detail.transcript.asked_turns = true;
                detail
            }),
            worktree_history: History::default(),
            trail: trail::Trail::default(),
            launcher: None,
            home_kept: None,
            launch_left: Vec::new(),
            #[cfg(feature = "canary")]
            handoffs_left: Vec::new(),
            removing: Vec::new(),
            remove_in_turn: dialogs::RemoveInTurn::default(),
            tab_launch: None,
            starting: HashMap::new(),
            heading_launch: None,
            tab_launch_error: None,
            protocol: None,
            list_unread: false,
            app_update: false,
            unreadable: HashSet::new(),
            dialog: None,
            cloneable: Cloneable::default(),
            hidden: HiddenTranscripts::default(),
            watching: Watching::default(),
            at_work: reactions::AtWork::default(),
            #[cfg(feature = "canary")]
            question_bubbles: QuestionBubbles::default(),
            plugin_views: trial::PluginViews::default(),
            subtasks: trial::Subtasks::default(),
        };
        cx.observe_self(Root::parts_changed).detach();
        Root {
            agent: hub::agent(),
            download_agent: hub::download_agent(),
            path: Err("test".into()),
            screen: Screen::Connected(Box::new(live)),
            inputs,
            code: None,
            home_inputs: LAUNCH_FIELDS.map(|index| cx.new(|cx| launch_field(index, cx))),
            focus: cx.focus_handle(),
            toolbar_focus: toolbar_keys::ToolbarFocus::new(cx),
            list_keys: toolbar_keys::ListKeys::default(),
            plus_for_test: Vec::new(),
            sidebar: SidebarState::restore(&config::Sidebar::default()),
            lists: RefCell::new(None),
            palette: None,
            palette_query: String::new(),
            palette_scroll: palette::scroll(),
            palette_follow: false,
            palette_opener: None,
            dialog_opener: None,
            dialog_focus: dialogs::DialogFocus::default(),
            show_server: false,
            last_opened: HashMap::new(),
            selected: None,
            selected_tab: None,
            kept_sidebar: None,
            restoring: false,
            message: None,
            notice: None,
            task: None,
            retrying: None,
            working: None,
            working_tick: None,
            usage_tick: None,
            starting_tick: None,
            next_request: 0,
            next_media: 0,
            next_file_op: 0,
            images: vec![],
            header: SessionHeader {
                roomy: true,
                small: false,
            },
            popover: None,
            dismissed: None,
            slash_query: None,
            emoji_typed: None,
            emoji_found: Vec::new(),
            emoji_seen: (String::new(), false),
            drafts: HashMap::new(),
            kept_picks: HashMap::new(),
            sending_inputs: Vec::new(),
            unsent: HashMap::new(),
            written_on: None,
            pending_inputs: HashMap::new(),
            resends: HashMap::new(),
            prompt_histories: HashMap::new(),
            outside_dismissed: OutsideDismissed::default(),
            outside_notices: HashMap::new(),
            menu: None,
            menu_opener: None,
            menu_keys: false,
            panel: SidePanel::None,
            terminal: None,
            terminal_focus: cx.focus_handle(),
            #[cfg(feature = "canary")]
            browser: browser_panel::Browser::new(cx),
            #[cfg(feature = "canary")]
            html: reply_html::Html::new(cx),
            panel_focus: cx.focus_handle(),
            panel_width: None,
            background_open: true,
            panel_edge: resize_edge::Edge::default(),
            edge_focus: resize_edge::EdgeFocus::new(cx),
            auth_stops: tab_stops::Stops::default(),
            replace_moves: false,
            notifications: home::Notifications::new(cx),
            home_scroll: ScrollHandle::new(),
            drawn_page: None,
            home_tiles: home::TileOrder::new(&[], cx),
            tab_sort: session_tabs::TabSort::new(BTreeMap::new()),
            graph: graph_panel::GraphPanel::default(),
            files: files_panel::Files::default(),
            devices: devices::Devices::new(),
            plugins: plugins::Plugins::new(cx),
            app_badge: AppBadge::default(),
            desktop: desktop_notices::os(cx),
            #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
            allow_notices: desktop_notices::page(),
            #[cfg(any(target_family = "wasm", all(test, target_os = "linux")))]
            pressed_notification: None,
            settings: settings::Settings::default(),
            accounts: accounts::Accounts::default(),
            automations: automations::Automations::new(cx),
            reactions: reactions::Reactions::default(),
            chat_text_size: config::CHAT_TEXT_DEFAULT,
            notify: config::Notify::default(),
            ctrl_enter_send: false,
            #[cfg(feature = "canary")]
            picked_theme: None,
            // On an OS in Japanese.
            #[cfg(feature = "canary")]
            language: settings::language::Picker::new(None, Some("ja-JP".into()), cx),
            window_active: false,
            updates: app_update::Updates::default(),
            parts: parts::Parts::new(cx),
        }
    }

    // As gasho-web's `FolderImage` (`loadFile`): an image of Claude's in the session's folder is asked for with file.get,
    // by its path from the folder, once; and again once connected again, as the answer may not come over the connection
    // lost.
    #[test]
    fn an_image_of_claude_s_in_the_session_s_folder_is_asked_for_with_file_get_once() {
        use serde_json::{Value, json};
        use std::{net::TcpListener, sync::mpsc, thread};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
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
                live.detail.as_mut().unwrap().cwd = Some("/repo".into());

                root.read_reply_image("./docs/a.png", cx);
                root.read_reply_image("docs/a.png", cx);
                assert_eq!(
                    sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
                    json!({"type": "file.get", "machine": "m1", "sessionId": "s1", "path": "docs/a.png"})
                );
                assert!(
                    sent_rx.recv_timeout(Duration::from_millis(300)).is_err(),
                    "asked for once"
                );
                let detail = root.detail_ref().unwrap();
                assert!(matches!(
                    detail.media.get("/repo/docs/a.png"),
                    Some(MediaEntry::Loading(_))
                ));

                root.read_failed_media_again(cx);
                let detail = root.detail_ref().unwrap();
                assert!(detail.media.get("/repo/docs/a.png").is_none());
                assert!(detail.asked_files.is_empty());

                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                if let Some((client, _)) = live.ws.take() {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn older_history_retries_the_failed_page_and_stops_at_the_oldest_entry() {
        use serde_json::{Value, json};
        use std::{net::TcpListener, sync::mpsc, thread};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..2 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
                }
                // Asked for neither while the page was read nor once the oldest entry came.
                socket
                    .get_ref()
                    .set_read_timeout(Some(Duration::from_millis(500)))
                    .unwrap();
                assert!(!matches!(socket.read(), Ok(tungstenite::Message::Text(_))));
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

                let page = |start, error| HubToClient::TranscriptPage {
                    machine: "m1".into(),
                    session_id: "s1".into(),
                    entries: vec![],
                    start,
                    total: 100,
                    error,
                    turns: None,
                };
                live.detail.as_mut().unwrap().loading = Some(Loading::Last);
                live.message_for_detail(page(50, None));
                live.load(Loading::Older);
                assert!(!live.detail.as_ref().unwrap().can_load_older());
                live.load(Loading::Older);

                live.message_for_detail(page(0, Some("履歴を取得できませんでした".into())));
                let detail = live.detail.as_ref().unwrap();
                assert_eq!(detail.transcript.start, 50);
                assert_eq!(
                    detail.older_error.as_ref().map(SharedString::as_str),
                    Some("履歴を取得できませんでした")
                );

                root.retry_older(cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let detail = live.detail.as_ref().unwrap();
                assert!(detail.loading == Some(Loading::Older));
                assert!(detail.older_error.is_none());

                let expected = json!({
                    "type": "transcript.get", "machine": "m1", "sessionId": "s1", "before": 50, "limit": PAGE
                });
                assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), expected);
                assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), expected);
                live.message_for_detail(page(0, None));
                assert!(!live.detail.as_ref().unwrap().can_load_older());
                live.load(Loading::Older);
                assert!(live.detail.as_ref().unwrap().loading.is_none());
                if let Some((client, _)) = live.ws.take() {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_pages_ask_for_the_turns_read_back_to_a_page_far_back_and_follow_the_latest() {
        use serde_json::{Value, json};
        use std::{net::TcpListener, sync::mpsc, thread};

        gpui_platform::headless().run(|cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                for _ in 0..2 {
                    let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                    sent_tx.send(wire).unwrap();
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
                live.machines.list = vec![MachineInfo {
                    id: "m1".into(),
                    connected: true,
                    sessions: vec![SessionInfo {
                        session_id: "s1".into(),
                        status: SessionStatus::Idle,
                        ..SessionInfo::default()
                    }],
                    ..MachineInfo::default()
                }]
                .into();
                live.load(Loading::Last);
                assert!(live.detail.as_ref().unwrap().transcript.asked_turns);
                assert_eq!(
                    sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
                    json!({"type": "transcript.get", "machine": "m1", "sessionId": "s1", "limit": PAGE, "turns": true})
                );
                // While it is read with its turns, the pages say so (gasho-web's `SessionPages`).
                assert_eq!(live.shown_turns().map(<[_]>::len), Some(0));

                let page: HubToClient = serde_json::from_value(json!({
                    "type": "transcript.page", "machine": "m1", "sessionId": "s1", "start": 100, "total": 110,
                    "entries": (100..110).map(|i| json!({"uuid": format!("e{i}"), "role": "user", "blocks": []}))
                        .collect::<Vec<_>>(),
                    "turns": [
                        {"index": 0, "uuid": "e0", "prompt": "最初"},
                        {"index": 60, "uuid": "e60", "prompt": "途中"},
                        {"index": 105, "uuid": "e105", "prompt": "最新"}
                    ]
                }))
                .unwrap();
                live.message_for_detail(page);
                assert_eq!(live.shown_turns().map(<[_]>::len), Some(3));
                // The latest page's entries are loaded: nothing more is read.
                assert!(live.detail.as_ref().unwrap().loading.is_none());

                // The first page is far back: what is before it is read at once.
                root.go_page(0, cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let detail = live.detail.as_ref().unwrap();
                assert!(detail.loading == Some(Loading::Older));
                assert_eq!(detail.paging.current(3), 0);
                assert_eq!(
                    sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
                    json!({"type": "transcript.get", "machine": "m1", "sessionId": "s1", "before": 100, "limit": 100})
                );

                // A turn that began joins the list; the page shown stays where it is.
                let turn: HubToClient = serde_json::from_value(json!({
                    "type": "transcript.turn", "machine": "m1", "sessionId": "s1",
                    "turn": {"index": 110, "uuid": "e110", "prompt": "次"}
                }))
                .unwrap();
                assert!(live.message_for_detail(turn));
                assert_eq!(live.shown_turns().map(<[_]>::len), Some(4));
                assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 0);

                // Enter with nothing listed leaves the page and the list as they are.
                live.detail.as_mut().unwrap().paging.list_open = true;
                root.set_value(PAGE_QUERY, "どこにもない", cx);
                assert!(!root.pick_listed(cx));
                assert!(root.turn_list_open());
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 0);

                // The list narrows to the typed words, and Enter opens the first and closes the list.
                root.set_value(PAGE_QUERY, "途中", cx);
                assert!(root.pick_listed(cx));
                assert!(!root.turn_list_open());
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 1);

                // A row clicked in the list opens its page and closes the list.
                live.detail.as_mut().unwrap().paging.list_open = true;
                root.go_page(2, cx);
                assert!(!root.turn_list_open());
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 2);

                // Sent an instruction, the latest page is shown, and follows what comes.
                root.go_page(usize::MAX, cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 3);
                assert_eq!(live.detail.as_ref().unwrap().paging.current(5), 4);
                if let Some((client, _)) = live.ws.take() {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_skills_are_read_again_as_a_turn_begins() {
        use serde_json::{Value, json};
        use std::{net::TcpListener, sync::mpsc, thread};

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
            let asked =
                json!({"type": "session.skills", "requestId": "gpui-skills-s1", "machine": "m1", "sessionId": "s1"});
            let answer = |ok: bool, names: &[&str]| -> HubToClient {
                serde_json::from_value(json!({
                    "type": "command.result", "requestId": "gpui-skills-s1", "machine": "m1",
                    "result": {"ok": ok, "skills": names.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()}
                }))
                .unwrap()
            };
            let turn = |i: usize| -> HubToClient {
                serde_json::from_value(json!({
                    "type": "transcript.turn", "machine": "m1", "sessionId": "s1",
                    "turn": {"index": i, "uuid": format!("e{i}"), "prompt": "次"}
                }))
                .unwrap()
            };
            let names = |live: &Live| -> Vec<String> {
                let skills = live.detail.as_ref().unwrap().skills.as_deref().unwrap();
                skills.iter().map(|k| k.name.clone()).collect()
            };
            // As if the skills were read a minute ago.
            let age = |live: &mut Live| {
                let detail = live.detail.as_mut().unwrap();
                detail.skills_at = detail.skills_at.map(|at| at.checked_sub(SKILLS_FRESH).unwrap());
            };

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
                live.machines.list = vec![MachineInfo {
                    id: "m1".into(),
                    connected: true,
                    can_list_skills: true,
                    sessions: vec![SessionInfo {
                        session_id: "s1".into(),
                        status: SessionStatus::Idle,
                        ..SessionInfo::default()
                    }],
                    ..MachineInfo::default()
                }]
                .into();
                live.detail.as_mut().unwrap().transcript.turns = Some(vec![]);

                // Read as the session opens.
                live.read_extras(USAGE_MAX_AGE_MS);
                assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), asked);
                live.message_for_detail(answer(true, &["a"]));
                assert_eq!(names(live), ["a"]);

                // A turn begun within the minute does not read them again.
                assert!(live.message_for_detail(turn(0)));
                assert!(live.detail.as_ref().unwrap().skills_request.is_none());

                // A turn changed, not begun, does not either.
                age(live);
                assert!(live.message_for_detail(turn(0)));
                assert!(live.detail.as_ref().unwrap().skills_request.is_none());

                // A turn begun a minute later does; a read that fails keeps the tags of the skills read before.
                assert!(live.message_for_detail(turn(1)));
                assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), asked);
                live.message_for_detail(answer(false, &[]));
                assert_eq!(names(live), ["a"]);

                // The skill added meanwhile is read with the next turn begun.
                assert!(live.message_for_detail(turn(2)));
                assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), asked);
                live.message_for_detail(answer(true, &["a", "b"]));
                assert_eq!(names(live), ["a", "b"]);
                if let Some((client, _)) = live.ws.take() {
                    client.join();
                }
            });
            server.join().unwrap();
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_pages_list_what_waits_and_put_the_card_in_place_of_the_box() {
        use serde_json::{Value, json};
        use std::{net::TcpListener, sync::mpsc, thread};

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
                let machine = |requests: Value| -> MachineInfo {
                    serde_json::from_value(json!({
                        "id": "m1", "name": "box", "connected": true, "canCancelInput": true,
                        "sessions": [{
                            "sessionId": "s1", "cwd": "/repo", "status": "waiting", "managed": true,
                            "pendingInputs": 2,
                            "queuedInputs": [
                                {"id": "q1", "text": "テストも足して", "next": false},
                                {"id": "q2", "text": "/model opus", "next": true}
                            ],
                            "permissionRequests": requests
                        }]
                    }))
                    .unwrap()
                };
                live.machines.list = vec![machine(json!([
                    {"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)"}
                ]))]
                .into();
                let detail = live.detail.as_mut().unwrap();
                detail.transcript.turns = Some(
                    serde_json::from_value(json!([
                        {"index": 0, "uuid": "e0", "prompt": "最初"},
                        {"index": 4, "uuid": "e4", "prompt": "最新"}
                    ]))
                    .unwrap(),
                );

                // The card is over the message box, which stays to write in.
                let pages = live.composer_pages().unwrap();
                assert_eq!(pages.card.map(|r| r.id.as_str()), Some("p1"));
                assert_eq!((pages.prefix, pages.next_number), (None, 3));
                assert!(root.card_keyed("p1"));
                assert_eq!(root.visible_fields(cx), &[INPUT]);

                // What waits on the working server can be taken back; one typed into the work going on cannot.
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let session = live.open_session().unwrap().1;
                let typed = Pending {
                    text: "それと".into(),
                    files: vec![],
                    state: PendingState::Sent,
                    request_id: "r0".into(),
                    after: 4,
                    while_working: true,
                    sent_at: None,
                    page: false,
                    at: 0.,
                };
                let rows = composer::waiting_rows(
                    std::slice::from_ref(&typed),
                    session.queued_inputs.as_deref(),
                    CLAUDE,
                    3,
                    true,
                );
                let notes: Vec<_> = rows.iter().map(|r| (r.note.as_str(), r.id.as_deref())).collect();
                assert_eq!(
                    notes,
                    [
                        ("今の手順が終わったら届きます · 取り消せません", None),
                        ("確認に答えたら届きます", Some("q1")),
                        ("作業が終わったら送ります · 3 件目になります", Some("q2")),
                    ]
                );
                assert!(rows[0].uncancellable);
                // gasho-web's `joins`: Antigravity's one not typed as an instruction of its own (sent while it comes
                // back from hibernation or switches its effort level) goes into the work the one before begins.
                let rows = composer::waiting_rows(&[], session.queued_inputs.as_deref(), ANTIGRAVITY, 3, true);
                let notes: Vec<_> = rows.iter().map(|r| r.note.as_str()).collect();
                assert_eq!(
                    notes,
                    [
                        "前の指示の作業に加わります",
                        "作業が終わったら送ります · 3 件目になります"
                    ]
                );
                root.cancel_input("q2", cx);
                let mut wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert!(wire.as_object_mut().unwrap().remove("requestId").is_some());
                assert_eq!(
                    wire,
                    json!({"type": "session.cancelInput", "machine": "m1", "sessionId": "s1", "inputId": "q2"})
                );

                // On an earlier page, the card says which turn asks.
                root.go_page(0, cx);
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                assert_eq!(live.composer_pages().unwrap().prefix, Some(2));
                // Back on the latest page, Esc right away is the one that moved there.
                root.go_page(usize::MAX, cx);
                assert!(root.detail_ref().unwrap().paging.just_moved());

                // 1 2 3 answer a permission: 2 allows from now on.
                assert!(!root.answer_card_key("4", cx));
                assert!(root.answer_card_key("2", cx));
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["permissionId"], &wire["decision"]),
                    (&json!("p1"), &json!("always"))
                );

                // A question: Esc stops without answering; the numbers are not its.
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = vec![machine(json!([
                    {"id": "p2", "toolName": "AskUserQuestion", "input": "{}",
                     "questions": [{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]}
                ]))]
                .into();
                root.sync_forms(cx);
                assert!(root.card_keyed("p2"));
                assert!(!root.answer_card_key("1", cx));
                assert!(root.answer_card_key("escape", cx));
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["permissionId"], &wire["decision"]),
                    (&json!("p2"), &json!("deny"))
                );

                // A plan: Esc stops it, but not while what to change is written.
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = vec![machine(json!([
                    {"id": "p3", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"}
                ]))]
                .into();
                root.sync_forms(cx);
                root.toggle_fold("revise-p3", cx);
                assert!(!root.answer_card_key("escape", cx));
                root.toggle_fold("revise-p3", cx);
                assert!(root.answer_card_key("escape", cx));
                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(
                    (&wire["permissionId"], &wire["decision"]),
                    (&json!("p3"), &json!("deny"))
                );

                // One that cannot be allowed from now on.
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = vec![machine(json!([
                    {"id": "p4", "toolName": "Bash", "input": "{}"}
                ]))]
                .into();
                assert!(root.card_keyed("p4"));
                assert_eq!(root.visible_fields(cx), &[INPUT]);
                assert!(!root.answer_card_key("2", cx));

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

    fn question_key(key: &'static str) -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke::parse(key).unwrap(),
            is_held: false,
            prefer_character_input: false,
        }
    }

    fn question_session(requests: serde_json::Value) -> MachineInfo {
        serde_json::from_value(serde_json::json!({
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{
                "sessionId": "s1", "cwd": "/repo", "status": "waiting", "managed": true,
                "permissionRequests": requests
            }]
        }))
        .unwrap()
    }

    #[test]
    fn question_keys_select_one_radio_option_and_toggle_checkboxes() {
        use serde_json::json;

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = vec![question_session(json!([
                    {"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
                        {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]},
                        {"question": "どれ？", "multiSelect": true, "options": [{"label": "C"}, {"label": "D"}]}
                    ]}
                ]))]
                .into();
                root.sync_forms(cx);

                let controls = root.form("p1").unwrap().question.as_ref().unwrap();
                let choice = |at: usize| controls.choice(0, at).handle.clone();
                let (first, other) = (choice(0), choice(2));
                // The radio buttons and the tile of その他: Space chooses, and the arrows go round the three, choosing.
                for (key, current, picked, chose_other, moved) in [
                    ("space", 0, &[0][..], false, None),
                    ("space", 0, &[0][..], false, None),
                    ("space", 1, &[1][..], false, None),
                    ("right", 1, &[][..], true, Some(other.clone())),
                    ("right", 2, &[0][..], false, Some(first.clone())),
                    ("up", 0, &[][..], true, Some(other.clone())),
                    ("down", 2, &[0][..], false, Some(first.clone())),
                    ("left", 0, &[][..], true, Some(other)),
                ] {
                    let mut new_focus = None;
                    root.question_option_key(
                        "p1",
                        (0, current, false),
                        &question_key(key),
                        |focus, _, _, _| new_focus = Some(focus.handle.clone()),
                        cx,
                    );
                    let draft = &root.form("p1").unwrap().draft;
                    assert_eq!(draft.picked(0), picked, "{key}");
                    assert_eq!(draft.is_other(0), chose_other, "{key}");
                    assert_eq!(new_focus, moved, "{key}");
                }
                // The checkboxes, その他's too: Space chooses or no more, the arrows do nothing.
                for (key, at, picked, chose_other) in [
                    ("space", 0, &[0][..], false),
                    ("space", 1, &[0, 1][..], false),
                    ("left", 1, &[0, 1][..], false),
                    ("space", 2, &[0, 1][..], true),
                    ("space", 1, &[0][..], true),
                    ("space", 2, &[0][..], false),
                    ("space", 0, &[][..], false),
                ] {
                    root.question_option_key(
                        "p1",
                        (1, at, true),
                        &question_key(key),
                        |_, _, _, _| panic!("checkbox keys should leave focus in place"),
                        cx,
                    );
                    let draft = &root.form("p1").unwrap().draft;
                    assert_eq!(draft.picked(1), picked, "{key} {at}");
                    assert_eq!(draft.is_other(1), chose_other, "{key} {at}");
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn only_the_answerable_question_sends_a_reply_by_enter_or_space() {
        for key in ["enter", "space"] {
            check_question_answer_key(key);
        }
    }

    fn check_question_answer_key(key: &'static str) {
        use serde_json::{Value, json};
        use std::{net::TcpListener, sync::mpsc, thread};

        gpui_platform::headless().run(move |cx| {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = mpsc::channel();
            let server = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            });

            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let question =
                    json!({"question": "どの方式にしますか？", "options": [{"label": "A 案"}, {"label": "B 案"}]});
                let machine: MachineInfo = serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true,
                    "sessions": [{
                        "sessionId": "s1", "cwd": "/repo", "status": "waiting", "permissionRequests": [
                            {"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [question],
                             "unanswerable": "expired", "answerAsMessage": true},
                            {"id": "p2", "toolName": "AskUserQuestion", "input": "", "unanswerable": "undelivered",
                             "summary": "どの方式にしますか？"},
                            {"id": "p3", "toolName": "AskUserQuestion", "input": "{}", "questions": [question]}
                        ]
                    }]
                }))
                .unwrap();
                let requests = &machine.sessions[0].permission_requests;
                assert!(matches!(
                    permission_card(&requests[0], false),
                    PermissionCard::Terminal("expired")
                ));
                assert!(matches!(
                    permission_card(&requests[1], false),
                    PermissionCard::Terminal("undelivered")
                ));
                assert!(matches!(
                    permission_card(&requests[2], false),
                    PermissionCard::Questions(_)
                ));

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
                live.machines.list = vec![machine].into();
                root.sync_forms(cx);

                assert!(root.form("p1").is_none());
                assert!(root.form("p2").is_none());
                let ready =
                    |root: &Root, cx: &App| root.form("p3").unwrap().question_ready(root.detail_ref().unwrap(), cx);
                assert!(!ready(root, cx), "nothing chosen");
                root.answer("p1", PermissionDecision::Deny, cx);
                root.answer("p2", PermissionDecision::Allow, cx);
                root.toggle_option("p3", 0, 1, cx);
                assert!(ready(root, cx), "回答する can be pressed");
                for event in [
                    question_key("tab"),
                    question_key("shift-enter"),
                    KeyDownEvent {
                        is_held: true,
                        ..question_key(key)
                    },
                ] {
                    root.question_answer_key("p3", &event, cx);
                    assert!(root.detail_ref().unwrap().answers.is_empty());
                }
                root.question_answer_key("p3", &question_key(key), cx);

                let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
                assert_eq!(wire["type"], "permission.answer");
                assert_eq!(wire["sessionId"], "s1");
                assert_eq!(wire["permissionId"], "p3");
                assert_eq!(wire["decision"], "allow");
                assert_eq!(wire["answers"], json!([{"picked": [1]}]));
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

    /// Writes `text` into the message box with the cursor at `cursor`, as typed, and lets the lists look at it.
    fn type_into_prompt(root: &mut Root, text: &str, cursor: usize, cx: &mut Context<Root>) {
        root.inputs[INPUT].update(cx, |input, cx| input.set_text_at(text, cursor, cx));
        root.sync_slash(cx);
    }

    fn prompt_text(root: &Root, cx: &App) -> String {
        root.inputs[INPUT].read(cx).text().to_owned()
    }

    fn emoji_names(root: &Root) -> Option<Vec<&'static str>> {
        root.emoji_matches().map(|found| found.iter().map(|m| m.name).collect())
    }

    #[test]
    fn the_emoji_are_looked_up_once_the_name_typed_changes() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                type_into_prompt(root, ":sm", 3, cx);
                assert_eq!(root.emoji_found, emoji::matches("sm"));
                type_into_prompt(root, ":smi", 4, cx);
                assert_eq!(root.emoji_found, emoji::matches("smi"));
                assert_ne!(emoji::matches("smi"), emoji::matches("sm"));
                type_into_prompt(root, ":smi ", 5, cx);
                assert!(root.emoji_found.is_empty());
                assert_eq!(emoji_names(root), None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_colon_list_shows_picks_and_closes() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                // No session open runs shell commands: "!" is prose as any other text.
                for before in ["見て ", "!echo "] {
                    // Shown for the name typed, the first row picked.
                    let text = format!("{before}:sm");
                    type_into_prompt(root, &text, text.len(), cx);
                    assert_eq!(
                        emoji_names(root).unwrap()[..3],
                        ["smile", "smirk", "smiley"],
                        "{before}"
                    );
                    assert_eq!(root.detail_ref().unwrap().emoji_active, 0);

                    // ↑↓ move the row, round the ends; Enter or Tab puts its emoji in place of ":sm".
                    root.emoji_nav(Nav::Down, cx);
                    assert_eq!(root.detail_ref().unwrap().emoji_active, 1);
                    root.emoji_nav(Nav::Up, cx);
                    root.emoji_nav(Nav::Up, cx);
                    let last = root.emoji_matches().unwrap().len() - 1;
                    assert_eq!(root.detail_ref().unwrap().emoji_active, last);
                    root.emoji_nav(Nav::Down, cx);
                    root.emoji_nav(Nav::Down, cx);
                    root.emoji_nav(Nav::Enter, cx);
                    root.sync_slash(cx);
                    assert_eq!(prompt_text(root, cx), format!("{before}😏"));
                    assert_eq!(
                        root.inputs[INPUT].read(cx).selected_range(),
                        text.len() - 3 + 4..text.len() - 3 + 4
                    );
                    assert_eq!(emoji_names(root), None);

                    // Esc closes it and leaves the text as it is, until another name is typed.
                    let text = format!("{before}:tad");
                    type_into_prompt(root, &text, text.len(), cx);
                    assert_eq!(emoji_names(root), Some(vec!["tada"]));
                    root.emoji_nav(Nav::Close, cx);
                    root.sync_slash(cx);
                    assert_eq!(emoji_names(root), None);
                    assert_eq!(prompt_text(root, cx), text);
                    let text = format!("{before}:tada");
                    type_into_prompt(root, &text, text.len(), cx);
                    assert_eq!(emoji_names(root), Some(vec!["tada"]));

                    // A row clicked is put in, the pointer moving the row to it first.
                    root.hover_emoji(0, cx);
                    root.pick_emoji("🎉", cx);
                    root.sync_slash(cx);
                    assert_eq!(prompt_text(root, cx), format!("{before}🎉"));
                    assert_eq!(emoji_names(root), None);
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `prompt-input.tsx`: the ":" list is shown only while `!shellMode`.
    #[test]
    fn the_colon_list_is_not_shown_in_a_shell_command() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| {
                let mut root = root_for_test("m1", "s1", cx);
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list = vec![MachineInfo {
                        id: "m1".into(),
                        connected: true,
                        sessions: vec![SessionInfo {
                            session_id: "s1".into(),
                            managed: true,
                            status: SessionStatus::Idle,
                            ..SessionInfo::default()
                        }],
                        ..MachineInfo::default()
                    }]
                    .into();
                }
                root
            });
            root.update(cx, |root, cx| {
                for text in ["!echo :sm", "  !echo :tada"] {
                    type_into_prompt(root, text, text.len(), cx);
                    assert_eq!(emoji_names(root), None, "{text}");
                }
                type_into_prompt(root, "echo :sm", "echo :sm".len(), cx);
                assert_eq!(emoji_names(root).unwrap()[..3], ["smile", "smirk", "smiley"]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_colon_list_opens_only_as_a_name_is_typed_and_leaves_the_slash_list_alone() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                // The cursor moved into a name already written does not open it: Enter there breaks the line.
                let text = "見て :tada と送る";
                type_into_prompt(root, text, text.len(), cx);
                assert_eq!(emoji_names(root), None);
                type_into_prompt(root, text, "見て :tada".len(), cx);
                assert_eq!(emoji_names(root), None);

                // A time, a URL and a "/" command are not names.
                for text in ["12:30", "https://example", "/sm", "/review"] {
                    type_into_prompt(root, text, text.len(), cx);
                    assert_eq!(emoji_names(root), None, "{text}");
                }
                assert_eq!(root.slash_query.as_deref(), Some("review"));

                // A name no emoji has shows nothing, and Enter is the box's own.
                type_into_prompt(root, ":zzzzz", 6, cx);
                assert_eq!(emoji_names(root), None);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn reads_only_the_open_session_notifications_while_the_window_is_active() {
        use serde_json::json;
        use std::sync::mpsc;

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s2", cx));
            root.update(cx, |root, cx| {
                let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                let (requests, received) = mpsc::channel();
                let server = std::thread::spawn(move || {
                    let (stream, _) = listener.accept().unwrap();
                    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                    let mut socket = tungstenite::accept(stream).unwrap();
                    while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                        let message: serde_json::Value = serde_json::from_str(&text).unwrap();
                        if matches!(message["type"].as_str(), Some("notification.read" | "latest.check")) {
                            requests.send(message).unwrap();
                        }
                    }
                });
                let (events, connection) = mpsc::channel();
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let client = ws::Client::start(
                    &format!("http://{addr}"),
                    &live.connected.device,
                    ws::Options {
                        poll: Duration::from_millis(10),
                        ..ws::Options::default()
                    },
                    move |event| {
                        let _ = events.send(event);
                    },
                )
                .unwrap();
                loop {
                    match connection.recv_timeout(Duration::from_secs(5)).unwrap() {
                        ws::Event::Connected => break,
                        ws::Event::Connecting => continue,
                        other => panic!("unexpected ws event: {other:?}"),
                    }
                }
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                let event = |msg| ws::Event::Message(serde_json::from_value(msg).unwrap());
                let notice = |id, machine, session_id| json!({"id": id, "machine": machine, "sessionId": session_id});
                let incoming = |id| event(json!({"type": "notification", "notification": notice(id, "m1", "s1")}));
                let ack = |ids| event(json!({"type": "notification.read", "ids": ids}));
                let next_request = || received.recv_timeout(Duration::from_secs(5)).unwrap();

                root.go(Route::Home, cx);
                root.window_activation_changed(true, cx);
                root.ws_event(
                    event(json!({
                        "type": "snapshot",
                        "machines": [
                            {"id": "m1", "name": "box", "connected": true, "sessions": [
                                {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true,
                                 "previousSessionIds": ["old-s1"]}
                            ]},
                            {"id": "m2", "name": "box2", "connected": true, "sessions": [
                                {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}
                            ]}
                        ],
                        "notifications": [
                            notice("open", "m1", "s1"), notice("before-clear", "m1", "old-s1"),
                            notice("other-session", "m1", "s2"), notice("other-machine", "m2", "s1")
                        ]
                    })),
                    cx,
                );
                root.go(
                    Route::Session {
                        machine: "m1".into(),
                        session_id: "s1".into(),
                    },
                    cx,
                );
                assert_eq!(
                    next_request(),
                    json!({"type": "notification.read", "ids": ["open", "before-clear"]})
                );
                root.ws_event(ack(json!(["open", "before-clear"])), cx);

                root.ws_event(incoming("new"), cx);
                assert_eq!(next_request(), json!({"type": "notification.read", "ids": ["new"]}));
                root.ws_event(ack(json!(["new"])), cx);

                root.window_activation_changed(false, cx);
                root.ws_event(incoming("background"), cx);
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                // A request queued after the notification proves no read was sent while in the background.
                live.send(&ClientToHub::LatestCheck).unwrap();
                assert_eq!(next_request(), json!({"type": "latest.check"}));
                root.window_activation_changed(true, cx);
                assert_eq!(
                    next_request(),
                    json!({"type": "notification.read", "ids": ["background"]})
                );
                root.ws_event(ack(json!(["background"])), cx);

                root.go(Route::Home, cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                let unread: Vec<_> = live
                    .machines
                    .listed_notifications()
                    .filter(|n| !n.read)
                    .map(|n| n.id.as_str())
                    .collect();
                assert_eq!(unread, ["other-session", "other-machine"]);
                assert_eq!(live.machines.unread(), 2);

                let (client, _) = live.ws.take().unwrap();
                client.join();
                server.join().unwrap();
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn remove_command_asks_in_the_dialog_and_cancel_keeps_the_session() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected a connected screen");
                };
                live.machines.list.push(
                    serde_json::from_value(serde_json::json!({
                        "id": "m1",
                        "name": "box",
                        "connected": true,
                        "daemonVersion": "0.9.0",
                        "sessions": [{
                            "sessionId": "s1",
                            "cwd": "/repo",
                            "managed": true,
                            "status": "idle",
                            "lastActivityAt": 100.0
                        }]
                    }))
                    .unwrap(),
                );
                root.inputs[PALETTE].update(cx, |i, cx| i.set_text("削除", cx));

                for (managed, connected, version, reason) in [
                    (false, true, "0.9.0", Some("セッションを開いているときに使えます。")),
                    (true, false, "0.9.0", Some("box はオフラインです。")),
                    (
                        true,
                        true,
                        "0.8.0",
                        Some("box の gasho-daemon を 0.9.0 以上に更新すると使えます。"),
                    ),
                    (true, true, "0.9.0", None),
                ] {
                    let Screen::Connected(live) = &mut root.screen else {
                        unreachable!();
                    };
                    let machine = &mut live.machines.list[0];
                    machine.sessions[0].managed = managed;
                    machine.connected = connected;
                    machine.daemon_version = Some(version.into());
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let palette = root.palette_entries(live, &root.lists(live));
                    let remove = palette.iter().find(|e| e.command == Command::RemoveSession).unwrap();
                    assert_eq!(remove.keys, ["Ctrl", "Alt", "W"]);
                    assert_eq!(remove.unavailable.as_deref(), reason);
                    assert_eq!(
                        root.palette_rows(cx, |entries, rows| rows
                            .iter()
                            .map(|&i| (entries[i].command.clone(), entries[i].unavailable.is_none()))
                            .collect::<Vec<_>>()),
                        vec![(Command::RemoveSession, reason.is_none())]
                    );

                    root.notice = None;
                    if let Screen::Connected(live) = &mut root.screen {
                        live.dialog = None;
                    }
                    root.ask_remove_open(cx);
                    assert_eq!(
                        root.notice.as_ref().map(|notice| notice.as_ref()),
                        if managed { reason } else { None }
                    );
                    let asks = matches!(&root.screen, Screen::Connected(live)
                        if matches!(live.dialog, Some(dialogs::Dialog::SessionRemove(_))));
                    assert_eq!(asks, reason.is_none());
                    assert_eq!(root.next_request, 0);
                }

                root.close_modal(cx);
                assert!(matches!(&root.screen, Screen::Connected(live) if live.dialog.is_none()));
                assert!(root.detail_ref().unwrap().transcript.is_for("m1", "s1"));
                root.remove_asked(cx);
                assert_eq!(root.next_request, 0);

                root.ask_remove_open(cx);
                root.remove_asked(cx);
                assert_eq!(root.next_request, 1);

                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.route = Route::Home;
                live.detail = None;
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let palette = root.palette_entries(live, &root.lists(live));
                let remove = palette.iter().find(|e| e.command == Command::RemoveSession).unwrap();
                assert_eq!(
                    remove.unavailable.as_deref(),
                    Some("セッションを開いているときに使えます。")
                );
                assert_eq!(
                    root.palette_rows(cx, |entries, rows| rows
                        .iter()
                        .map(|&i| (entries[i].command.clone(), entries[i].unavailable.is_none()))
                        .collect::<Vec<_>>()),
                    vec![(Command::RemoveSession, false)]
                );
                root.notice = None;
                root.ask_remove_open(cx);
                assert!(root.notice.is_none());
                assert!(root.detail_ref().is_none());
                assert_eq!(root.next_request, 1);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_message_typed_in_is_shown_until_recorded_kept_waiting_or_while_the_session_works() {
        let now = Instant::now();
        let settled = |queued: bool, shell: bool, busy: bool| {
            let mut pending = Pending {
                text: "それと".into(),
                files: vec![],
                state: PendingState::Sending,
                request_id: "r1".into(),
                after: 3,
                while_working: true,
                sent_at: Some(now),
                page: false,
                at: 0.,
            };
            pending.settle(queued, shell, busy, now);
            (pending.state, pending.while_working, pending.sent_at.is_some())
        };
        // Kept by gasho-hub until the session is idle: no time runs on it, whatever it is.
        assert_eq!(settled(true, false, true), (PendingState::Queued, false, false));
        assert_eq!(settled(true, true, false), (PendingState::Queued, false, false));
        // Typed in while the session is idle: it goes a while after, should the conversation not show it.
        assert_eq!(settled(false, false, false), (PendingState::Sent, false, true));
        assert_eq!(settled(false, true, false), (PendingState::Sent, false, true));
        // Typed in while it works: a message waits in Claude Code, and a shell command runs, as long as it works.
        assert_eq!(settled(false, false, true), (PendingState::Sent, true, false));
        assert_eq!(settled(false, true, true), (PendingState::Sent, false, false));
        // Sent as the newest page while the session was stopped, it is the work going on, should it work already.
        let mut page = Pending {
            text: "直して".into(),
            files: vec![],
            state: PendingState::Sending,
            request_id: "r2".into(),
            after: 3,
            while_working: false,
            sent_at: None,
            page: true,
            at: 0.,
        };
        page.settle(false, false, true, now);
        assert_eq!((page.state, page.while_working), (PendingState::Sent, false));
        assert!(page.at > 0., "the time it was typed in");
    }

    // gasho-web's `submit`: an input not taken comes back to its own session's box (its draft, while another session is
    // open), into an empty one only; the open session's box is untouched.
    #[test]
    fn an_input_not_taken_goes_back_to_its_own_session_s_draft() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s2", cx));
            let key_a = ("m1".to_owned(), "s1".to_owned());
            root.update(cx, |root, cx| {
                root.inputs[INPUT].update(cx, |i, cx| i.set_text("typing in B", cx));
                root.sending_inputs
                    .push(Sending::for_test(("m1", "s1"), "req-a", "hello from A"));
                root.sending_inputs
                    .push(Sending::for_test(("m1", "s1"), "req-a2", "again from A"));
                let err: CommandResult =
                    serde_json::from_value(serde_json::json!({ "ok": false, "error": "boom" })).unwrap();
                root.handle_input_result("req-a", &err, cx);
                assert_eq!(root.drafts.get(&key_a).map(|d| d.text.as_str()), Some("hello from A"));
                assert_eq!(root.inputs[INPUT].read(cx).text(), "typing in B");
                // A second one not taken does not write over what came back first.
                root.handle_input_result("req-a2", &err, cx);
                assert_eq!(root.drafts.get(&key_a).map(|d| d.text.as_str()), Some("hello from A"));
                assert!(root.sending_inputs.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `unsent`: inputs whose results the connection took are kept, not put back at once; 入力欄に戻す puts
    // the oldest back after what was typed since, and 閉じる forgets it; the conversation showing one drops it.
    #[test]
    fn inputs_whose_results_were_lost_wait_to_be_put_back() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let key = ("m1".to_owned(), "s1".to_owned());
            root.update(cx, |root, cx| {
                root.sending_inputs.push(Sending::for_test(("m1", "s1"), "r1", "first"));
                root.sending_inputs
                    .push(Sending::for_test(("m1", "s1"), "r2", "second"));
                root.sending_inputs.push(Sending::for_test(("m1", "s1"), "r3", "third"));
                root.clear_inflight_inputs();
                assert!(root.sending_inputs.is_empty());
                let texts = |root: &Root| root.unsent[&key].iter().map(|u| u.text.clone()).collect::<Vec<_>>();
                assert_eq!(texts(root), ["first", "second", "third"]);
                assert_eq!(root.inputs[INPUT].read(cx).text(), "", "not put back at once");

                root.unsent.get_mut(&key).unwrap().drain(..2);
                assert_eq!(texts(root), ["third"]);
            });
            root.update(cx, |root, _| {
                // Nothing else waits: the conversation is looked through all the same.
                assert!(root.pending_inputs.is_empty());
                let mut show = |uuid: &str, ts: &str, text: &str| {
                    let entry = serde_json::json!({
                        "uuid": uuid, "ts": ts, "role": "user", "blocks": [{"type": "text", "text": text}]
                    });
                    let transcript = &mut root.detail_mut().unwrap().transcript;
                    transcript.entries.push(serde_json::from_value(entry).unwrap());
                    root.settle_open_pending();
                    root.unsent.get(&key).map_or(0, Vec::len)
                };
                assert_eq!(show("u1", "2020-01-01T00:00:00Z", "third"), 1, "of before it was sent");
                assert_eq!(show("u2", "2100-01-01T00:00:00Z", "third time"), 1, "another");
                assert_eq!(
                    show("u3", "2100-01-01T00:00:00Z", "third"),
                    0,
                    "the conversation shows it"
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn end_outside_routes_to_remaining_session_or_empty_worktree_and_batches_over_100() {
        let mut all_ids: Vec<String> = (0..105).map(|i| format!("ext-{i}")).collect();
        let batch1 = dialogs::take_end_batch(&mut all_ids);
        let batch2 = dialogs::take_end_batch(&mut all_ids);
        assert_eq!(batch1.len(), 100);
        assert_eq!(batch2.len(), 5);
        assert!(all_ids.is_empty());

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "ext-b", cx));
            root.update(cx, |root, cx| {
                let machine: MachineInfo = serde_json::from_value(serde_json::json!({
                    "id": "m1",
                    "name": "box",
                    "connected": true,
                    "canEnd": true,
                    "sessions": [
                        {
                            "sessionId": "managed-a",
                            "cwd": "/repo",
                            "managed": true,
                            "status": "idle",
                            "lastActivityAt": 200.0
                        },
                        {
                            "sessionId": "ext-b",
                            "cwd": "/repo",
                            "managed": false,
                            "status": "idle",
                            "pid": 1234,
                            "lastActivityAt": 100.0
                        },
                        {
                            "sessionId": "ext-only",
                            "cwd": "/repo2",
                            "managed": false,
                            "status": "idle",
                            "pid": 5678,
                            "lastActivityAt": 100.0
                        }
                    ]
                }))
                .unwrap();
                let key_repo = worktree::key("m1", "/repo");
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list = vec![machine].into();
                    live.dialog = Some(dialogs::Dialog::EndOutside(dialogs::EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/repo".into(),
                        worktree_key: key_repo.clone(),
                        sessions: vec![],
                        busy: Some("req-1".into()),
                        pending: vec![],
                        ended_so_far: vec![],
                        warnings: vec![],
                        error: None,
                    }));
                }
                let res: CommandResult =
                    serde_json::from_value(serde_json::json!({ "ok": true, "ended": ["ext-b"] })).unwrap();
                root.dialog_result("req-1", &res, cx);
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                assert!(live.dialog.is_none());
                assert_eq!(
                    live.route,
                    Route::Session {
                        machine: "m1".into(),
                        session_id: "managed-a".into(),
                    }
                );
                assert!(root.outside_notices.contains_key(&key_repo));

                // When no sessions remain in the worktree (even across >100 batched ends), route to Route::Worktree
                // and report the combined count from all batches.
                let key_repo2 = worktree::key("m1", "/repo2");
                if let Screen::Connected(live) = &mut root.screen {
                    live.route = Route::Session {
                        machine: "m1".into(),
                        session_id: "ext-only".into(),
                    };
                    live.dialog = Some(dialogs::Dialog::EndOutside(dialogs::EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/repo2".into(),
                        worktree_key: key_repo2.clone(),
                        sessions: vec![],
                        busy: Some("req-2".into()),
                        pending: vec![],
                        ended_so_far: (0..100).map(|i| format!("prior-{i}")).collect(),
                        warnings: vec![],
                        error: None,
                    }));
                }
                let res2: CommandResult =
                    serde_json::from_value(serde_json::json!({ "ok": true, "ended": ["ext-only"] })).unwrap();
                root.dialog_result("req-2", &res2, cx);
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                assert!(live.dialog.is_none());
                assert_eq!(
                    live.route,
                    Route::Worktree {
                        machine: "m1".into(),
                        path: "/repo2".into(),
                    }
                );
                assert_eq!(
                    root.outside_notices.get(&key_repo2).map(|s| s.as_ref()),
                    Some(outside::end_notice(101, None).as_str())
                );

                // Follow-up batch failure: viewing an ended session from batch 1 must navigate away immediately (not
                // stay stranded on the ended session), and retrying the remaining batch must preserve prior ended count
                // and warnings in the final notice.
                let key_repo3 = worktree::key("m1", "/repo3");
                let machine3: MachineInfo = serde_json::from_value(serde_json::json!({
                    "id": "m1",
                    "name": "box",
                    "connected": true,
                    "canEnd": true,
                    "sessions": [
                        {
                            "sessionId": "managed-keep",
                            "cwd": "/repo3",
                            "managed": true,
                            "status": "idle",
                            "lastActivityAt": 50.0
                        },
                        {
                            "sessionId": "ext-1",
                            "cwd": "/repo3",
                            "managed": false,
                            "status": "idle",
                            "pid": 1001,
                            "lastActivityAt": 300.0
                        },
                        {
                            "sessionId": "ext-2",
                            "cwd": "/repo3",
                            "managed": false,
                            "status": "idle",
                            "pid": 1002,
                            "lastActivityAt": 200.0
                        }
                    ]
                }))
                .unwrap();
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list = vec![machine3].into();
                    live.route = Route::Session {
                        machine: "m1".into(),
                        session_id: "ext-1".into(),
                    };
                    live.dialog = Some(dialogs::Dialog::EndOutside(dialogs::EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/repo3".into(),
                        worktree_key: key_repo3.clone(),
                        sessions: vec![
                            dialogs::OutsideRow {
                                session_id: "ext-1".into(),
                                pid: Some(1001),
                                name: "ext-1".into(),
                                dot: theme::rgb(0),
                                time: None,
                                working: false,
                            },
                            dialogs::OutsideRow {
                                session_id: "ext-2".into(),
                                pid: Some(1002),
                                name: "ext-2".into(),
                                dot: theme::rgb(0),
                                time: None,
                                working: false,
                            },
                        ],
                        busy: Some("req-b1".into()),
                        pending: vec!["ext-2".into()],
                        ended_so_far: vec![],
                        warnings: vec![],
                        error: None,
                    }));
                }
                // Batch 1 ends ext-1 (with warning), then batch 2 send fails (ws is None in test).
                let res_b1: CommandResult = serde_json::from_value(serde_json::json!({
                    "ok": true,
                    "ended": ["ext-1"],
                    "warning": "warn-1"
                }))
                .unwrap();
                root.dialog_result("req-b1", &res_b1, cx);
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                // Immediately switched off ended ext-1 to non-pending managed-keep despite batch 2 error.
                assert_eq!(
                    live.route,
                    Route::Session {
                        machine: "m1".into(),
                        session_id: "managed-keep".into(),
                    }
                );
                let Some(dialogs::Dialog::EndOutside(d)) = &live.dialog else {
                    panic!("dialog must stay open showing batch-2 send error");
                };
                assert!(d.error.is_some());
                assert_eq!(d.ended_so_far, vec!["ext-1".to_owned()]);
                assert_eq!(d.warnings, vec!["warn-1".to_owned()]);
                assert_eq!(d.sessions.len(), 1);
                assert_eq!(d.sessions[0].session_id, "ext-2");

                // Attach a live loopback WebSocket so retrying via confirm_end_outside exercises the real Ok(request_id)
                // send branch and preserves prior ended_so_far and warnings.
                let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
                let addr = listener.local_addr().unwrap();
                let (sent_tx, sent_rx) = std::sync::mpsc::channel::<String>();
                let server = std::thread::spawn(move || {
                    let (stream, _) = listener.accept().unwrap();
                    let mut sock = tungstenite::accept(stream).unwrap();
                    if let Ok(tungstenite::Message::Text(text)) = sock.read() {
                        let _ = sent_tx.send(text.to_string());
                    }
                    let _ = sock.close(None);
                });
                let (ev_tx, ev_rx) = std::sync::mpsc::channel();
                let ws_client = ws::Client::start(
                    &format!("http://{addr}"),
                    &config::Device {
                        device_id: "dev".into(),
                        token: "tok".into(),
                        name: "test".into(),
                    },
                    ws::Options {
                        poll: std::time::Duration::from_millis(10),
                        ..ws::Options::default()
                    },
                    move |ev| {
                        let _ = ev_tx.send(ev);
                    },
                )
                .unwrap();
                loop {
                    match ev_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() {
                        ws::Event::Connected => break,
                        ws::Event::Connecting => continue,
                        other => panic!("unexpected ws event before connected: {other:?}"),
                    }
                }
                if let Screen::Connected(live) = &mut root.screen {
                    live.ws = Some((ws_client, cx.spawn(async |_, _| {})));
                }

                root.confirm_end_outside(cx);
                let retry_req_id = {
                    let Screen::Connected(live) = &root.screen else {
                        panic!("expected connected screen");
                    };
                    let Some(dialogs::Dialog::EndOutside(d)) = &live.dialog else {
                        panic!("dialog must remain open while retry request is in flight");
                    };
                    assert!(d.error.is_none());
                    assert_eq!(d.ended_so_far, vec!["ext-1".to_owned()]);
                    assert_eq!(d.warnings, vec!["warn-1".to_owned()]);
                    d.busy.clone().expect("confirm_end_outside must issue retry request_id")
                };
                let wire: serde_json::Value =
                    serde_json::from_str(&sent_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()).unwrap();
                assert_eq!(wire["type"], "session.end");
                assert_eq!(wire["requestId"], retry_req_id);
                assert_eq!(wire["sessionIds"], serde_json::json!(["ext-2"]));

                // Completing the retry request reports combined count (2) and combined warnings.
                let res_b2: CommandResult = serde_json::from_value(serde_json::json!({
                    "ok": true,
                    "ended": ["ext-2"],
                    "warning": "warn-2"
                }))
                .unwrap();
                root.dialog_result(&retry_req_id, &res_b2, cx);
                if let Screen::Connected(live) = &mut root.screen
                    && let Some((client, _)) = live.ws.take()
                {
                    client.stop();
                }
                server.join().unwrap();
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                assert!(live.dialog.is_none());
                assert_eq!(
                    root.outside_notices.get(&key_repo3).map(|s| s.as_ref()),
                    Some(outside::end_notice(2, Some("warn-1 / warn-2")).as_str())
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The home of a root just connected, waiting for its first snapshot, that had `selected` open last.
    fn restoring_root(selected: Option<String>, cx: &mut Context<Root>) -> Root {
        let mut root = root_for_test("m1", "s0", cx);
        if let Screen::Connected(live) = &mut root.screen {
            live.route = Route::Home;
            live.detail = None;
        }
        root.selected = selected;
        root.restoring = true;
        root
    }

    /// A snapshot of the working server m1, with the sessions s1 and s2 (used last) in the folder /repo.
    fn snapshot_of_m1(connected: bool) -> ws::Event {
        ws::Event::Message(
            serde_json::from_value(serde_json::json!({
                "type": "snapshot",
                "machines": [{
                    "id": "m1",
                    "name": "box",
                    "connected": connected,
                    "sessions": [
                        {"sessionId": "s1", "managed": true, "cwd": "/repo", "status": "idle", "lastActivityAt": 100.0},
                        {"sessionId": "s2", "managed": true, "cwd": "/repo", "status": "idle", "lastActivityAt": 200.0}
                    ]
                }]
            }))
            .unwrap(),
        )
    }

    fn route_of(root: &Root) -> Route {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        live.route.clone()
    }

    #[test]
    fn closing_the_home_launcher_and_the_sidebar_dialog_uses_their_own_placement() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.new_session(LaunchPlacement::Home, cx);
                assert_eq!(route_of(root), Route::Home);
                assert!(!root.modal_open());

                root.close_modal(cx);
                root.launcher_machine("m2", cx);
                let launcher = root.launcher_mut().unwrap();
                assert!(launcher.placement == LaunchPlacement::Home);
                assert_eq!(launcher.machine, "m2");
                assert!(!root.modal_open());

                root.close_launcher(cx);
                assert!(root.launcher_mut().is_none());
                assert_eq!(route_of(root), Route::Home);

                root.ws_event(snapshot_of_m1(true), cx);
                root.new_session(LaunchPlacement::Home, cx);
                root.set_value(LAUNCH_NAME, "ホームから", cx);
                root.new_session(LaunchPlacement::Modal, cx);
                assert!(root.modal_open());
                assert!(root.launcher_mut().unwrap().placement == LaunchPlacement::Modal);
                assert!(root.value(LAUNCH_NAME, cx).is_empty());
                // gasho-web's home form is its own: back as it was once the dialog closes.
                root.close_modal(cx);
                let launcher = root.launcher_mut().unwrap();
                assert!(launcher.placement == LaunchPlacement::Home);
                assert_eq!(root.value(LAUNCH_NAME, cx), "ホームから");
                assert_eq!(route_of(root), Route::Home);

                // …and gone with the home, once another screen opened meanwhile.
                root.new_session(LaunchPlacement::Modal, cx);
                root.go(Route::Devices, cx);
                root.go(Route::Home, cx);
                root.restore_home_launcher(cx);
                assert!(root.launcher_mut().is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// A working server m1 that starts sessions in /a or /b (gasho-daemon 0.10.0), and m2 that also can.
    fn launchable() -> ws::Event {
        ws::Event::Message(
            serde_json::from_value(serde_json::json!({
                "type": "snapshot",
                "machines": [
                    {"id": "m1", "name": "box", "connected": true, "canLaunch": true, "folders": ["/a", "/b"],
                     "daemonVersion": "0.10.0", "sessions": []},
                    {"id": "m2", "name": "other", "connected": true, "canLaunch": true, "folders": ["/c"],
                     "daemonVersion": "0.10.0", "sessions": []}
                ]
            }))
            .unwrap(),
        )
    }

    fn asked_trust(root: &mut Root, machine: &str, cwd: &str) {
        root.launcher_mut().unwrap().flow = LaunchFlow::NeedsTrust {
            launch: Launch {
                machine: machine.into(),
                cwd: cwd.into(),
                name: None,
                agent: None,
                account: None,
                orchestration: None,
            },
            warnings: vec![],
        };
    }

    // gasho-web's `onChange` of the folder: picked anew or typed anew, Claude Code's question goes and 「起動する」 is
    // back; the folder is picked from the list, the last choice typed in.
    #[test]
    fn picking_or_typing_another_folder_takes_the_trust_question_away() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.ws_event(launchable(), cx);
                root.new_session(LaunchPlacement::Modal, cx);
                assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/a".into())));
                asked_trust(root, "m1", "/a");
                root.pick_launch_folder(Some("/b".into()), cx);
                assert_eq!(root.launcher_mut().unwrap().flow, LaunchFlow::Idle);
                assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/b".into())));

                root.pick_launch_folder(None, cx);
                assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), String::new())));
                assert_eq!(root.visible_fields(cx), &[LAUNCH_NAME, FOLDER]);
                asked_trust(root, "m1", "/x");
                root.set_value(FOLDER, "/x/y", cx);
                root.folder_typed(cx);
                assert_eq!(root.launcher_mut().unwrap().flow, LaunchFlow::Idle);
                assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/x/y".into())));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `machine`: the working server picked, while it can start one; else the first that can, with its first
    // folder, and Claude Code's question asked on the one before is gone.
    #[test]
    fn the_launcher_moves_to_another_working_server_when_the_one_picked_goes() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.ws_event(launchable(), cx);
                root.new_session(LaunchPlacement::Home, cx);
                root.launcher_machine("m2", cx);
                assert_eq!(root.launcher_cwd(cx), Some(("m2".into(), "/c".into())));
                asked_trust(root, "m2", "/c");
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[1].connected = false;
                }
                assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/a".into())));
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let launcher = live.launcher.as_ref().unwrap();
                let stops = launcher::stops(live, launcher, &root.inputs, cx);
                assert!(stops.contains(&(dialogs::Stop::Control(dialogs::Control::Launch), true)));
                assert!(
                    !stops
                        .iter()
                        .any(|(s, _)| *s == dialogs::Stop::Control(dialogs::Control::Trust))
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's form is all HTML controls: Tab goes through each, in the order they show, past those disabled.
    #[test]
    fn tab_goes_through_every_control_of_the_launcher_in_order() {
        use dialogs::{Control, Stop};
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.ws_event(launchable(), cx);
                root.new_session(LaunchPlacement::Modal, cx);
                let order = |root: &Root, cx: &App| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    launcher::stops(live, live.launcher.as_ref().unwrap(), &root.inputs, cx)
                };
                assert_eq!(
                    order(root, cx),
                    [
                        (Stop::Control(Control::Close), true),
                        (Stop::Control(Control::LaunchMachine), true),
                        (Stop::Field(LAUNCH_NAME), true),
                        (Stop::Control(Control::Tip), true),
                        (Stop::Control(Control::LaunchFolder), true),
                        (Stop::Control(Control::ToolFolder), true),
                        (Stop::Control(Control::ToolClone), true),
                        (Stop::Control(Control::Launch), true),
                    ]
                );
                root.pick_launch_folder(None, cx);
                asked_trust(root, "m1", "/a");
                assert_eq!(
                    order(root, cx)[3..],
                    [
                        (Stop::Control(Control::Tip), true),
                        (Stop::Control(Control::LaunchFolder), true),
                        (Stop::Field(FOLDER), true),
                        (Stop::Control(Control::ToolFolder), false),
                        (Stop::Control(Control::ToolClone), false),
                        (Stop::Control(Control::TrustCancel), true),
                        (Stop::Control(Control::Trust), true),
                    ]
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `started`: a session that started with a warning is not opened until 「セッションを開く」.
    #[test]
    fn a_launch_with_a_warning_tells_it_before_the_session_opens() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.ws_event(snapshot_of_m1(true), cx);
                root.new_session(LaunchPlacement::Modal, cx);
                root.launcher_mut().unwrap().flow.sent(
                    Launch {
                        machine: "m1".into(),
                        cwd: "/repo".into(),
                        name: None,
                        agent: None,
                        account: None,
                        orchestration: None,
                    },
                    "launch".into(),
                    false,
                );
                root.ws_event(
                    ws::Event::Message(HubToClient::CommandResult {
                        request_id: "launch".into(),
                        machine: "m1".into(),
                        result: CommandResult {
                            ok: true,
                            session_id: Some("s1".into()),
                            warning: Some("Codex は使えないため、Claude Code で起動しました。".into()),
                            ..CommandResult::default()
                        },
                    }),
                    cx,
                );
                assert_eq!(route_of(root), Route::Home);
                assert!(root.modal_open());
                assert_eq!(root.visible_fields(cx), &[] as &[usize]);
                root.open_started(cx);
                assert!(matches!(route_of(root), Route::Session { session_id, .. } if session_id == "s1"));
                assert!(root.launcher_mut().is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `maxLength={60}` and its placeholders: who names a session started without a name.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_launcher_s_name_takes_60_characters_and_says_who_names_it() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.ws_event(launchable(), cx);
                root.new_session(LaunchPlacement::Modal, cx);
                root.inputs[LAUNCH_NAME].update(cx, |field, cx| {
                    field.set_text("", cx);
                });
                root.sync_launch_placeholders(cx);
                assert_eq!(
                    root.inputs[LAUNCH_NAME].read(cx).placeholder(),
                    "空なら、最初のメッセージから付けます"
                );
                assert_eq!(
                    root.inputs[FOLDER].read(cx).placeholder(),
                    "/home/rg/repos/…（絶対パス）"
                );
                root.set_value(CLONE_REPO, "https://github.com/owner/tool.git", cx);
                root.sync_launch_placeholders(cx);
                assert_eq!(root.inputs[CLONE_AS].read(cx).placeholder(), "tool");
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[0].daemon_version = Some("0.9.0".into());
                }
                root.sync_launch_placeholders(cx);
                assert_eq!(root.inputs[LAUNCH_NAME].read(cx).placeholder(), "例：Bobert の調査");
                root.close_modal(cx);
                root.sync_launch_placeholders(cx);
                assert_eq!(root.inputs[FOLDER].read(cx).placeholder(), "/home/me/project");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_successful_launch_opens_the_conversation_from_either_placement() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| restoring_root(None, cx));
            root.update(cx, |root, cx| {
                root.ws_event(snapshot_of_m1(true), cx);
                for placement in [LaunchPlacement::Home, LaunchPlacement::Modal] {
                    root.go(Route::Home, cx);
                    root.new_session(placement, cx);
                    root.launcher_mut().unwrap().flow.sent(
                        Launch {
                            machine: "m1".into(),
                            cwd: "/repo".into(),
                            name: None,
                            agent: None,
                            account: None,
                            orchestration: None,
                        },
                        "launch".into(),
                        false,
                    );

                    root.close_launcher(cx);
                    assert!(root.launcher_mut().unwrap().busy());
                    root.ws_event(
                        ws::Event::Message(HubToClient::CommandResult {
                            request_id: "launch".into(),
                            machine: "m1".into(),
                            result: CommandResult {
                                ok: true,
                                session_id: Some("s1".into()),
                                ..CommandResult::default()
                            },
                        }),
                        cx,
                    );
                    assert!(root.detail_ref().unwrap().transcript.is_for("m1", "s1"));
                    assert!(matches!(route_of(root), Route::Session { session_id, .. } if session_id == "s1"));
                    assert!(root.launcher_mut().is_none());
                    assert!(!root.modal_open());
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_files_and_the_graph_take_the_conversation_s_place_while_the_window_is_narrow() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected a connected screen");
                };
                live.machines.list.push(
                    serde_json::from_value(serde_json::json!({
                        "id": "m1",
                        "name": "box",
                        "connected": true,
                        "sessions": [{
                            "sessionId": "s1",
                            "cwd": "/repo",
                            "managed": true,
                            "status": "idle",
                            "lastActivityAt": 100.0
                        }]
                    }))
                    .unwrap(),
                );
                let session = Route::Session {
                    machine: "m1".into(),
                    session_id: "s1".into(),
                };
                let panels: [fn() -> SidePanel; 3] = [
                    || SidePanel::Folder { path: "/repo".into() },
                    || SidePanel::File {
                        path: "/repo/README.md".into(),
                    },
                    || SidePanel::Graph { repo: None },
                ];
                for panel in panels {
                    // Wide: beside the conversation.
                    root.sidebar.narrow = false;
                    root.open_panel(panel(), cx);
                    assert!(root.panel == panel());
                    assert!(!root.panel_alone());
                    assert!(root.alone_panel(400., cx).is_none());
                    assert!(root.dock_layout(1200.).is_some());
                    assert_eq!(root.visible_fields(cx), &[INPUT]);

                    // Narrowed while open: in the conversation's place, which is hidden.
                    root.sidebar.narrow = true;
                    assert!(root.panel_alone());
                    assert!(root.alone_panel(400., cx).is_some());
                    assert!(root.dock_layout(1200.).is_none());
                    assert!(root.visible_fields(cx).is_empty());

                    // Closed: the same conversation again.
                    root.close_panel(cx);
                    assert!(root.panel == SidePanel::None);
                    assert!(!root.panel_alone());
                    assert!(root.alone_panel(400., cx).is_none());
                    assert_eq!(route_of(root), session);
                    assert!(root.detail_ref().unwrap().transcript.is_for("m1", "s1"));
                    assert_eq!(root.visible_fields(cx), &[INPUT]);

                    // Opened while narrow: in the conversation's place at once; widened, beside it.
                    root.open_panel(panel(), cx);
                    assert!(root.panel_alone());
                    assert!(root.alone_panel(400., cx).is_some());
                    root.sidebar.narrow = false;
                    assert!(root.alone_panel(400., cx).is_none());
                    assert!(root.dock_layout(1200.).is_some());
                    root.close_panel(cx);
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The machine `m1` with the session `s1` started from Gasho, in `status`, asking what `requests` hold.
    fn machine_with_s1(status: &str, requests: serde_json::Value) -> MachineInfo {
        serde_json::from_value(serde_json::json!({
            "id": "m1",
            "name": "box",
            "connected": true,
            "sessions": [{
                "sessionId": "s1",
                "cwd": "/repo",
                "managed": true,
                "status": status,
                "lastActivityAt": 100.0,
                "permissionRequests": requests
            }]
        }))
        .unwrap()
    }

    // 4rtofl/Gasho.Epic#535: what opened a dialog or the palette gets the focus back only if the frame drawn last still
    // showed it; one that has gone with its screen, or was never drawn, does not.
    #[test]
    fn the_focus_goes_back_only_to_an_opener_the_last_frame_showed() {
        let mut app = gpui::TestAppContext::single();
        let (root, cx) = parts::window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected a connected screen");
            };
            live.machines.list.push(machine_with_s1("idle", serde_json::json!([])));
            root
        });
        cx.simulate_resize(gpui::size(px(1200.), px(900.)));
        cx.run_until_parked();
        let (window_keys, message_box, never_drawn) = root.update(cx, |root, cx| {
            (root.focus.clone(), root.focus(INPUT, cx), cx.focus_handle())
        });
        // The keys on the window, then given back to `opener`: whether `opener` has them, and whether the window still
        // does, before anything is drawn again (a frame drawn puts them in the first field shown).
        let back = |cx: &mut gpui::VisualTestContext, opener: &FocusHandle| {
            cx.update(|window, cx| {
                window.focus(&window_keys, cx);
                root.update(cx, |root, cx| root.focus_back(opener, window, cx));
                (opener.is_focused(window), window_keys.is_focused(window))
            })
        };

        // The message box, drawn in the conversation.
        assert_eq!(back(cx, &message_box), (true, false));
        assert_eq!(back(cx, &never_drawn), (false, true), "never drawn");

        // Gone with the conversation, as the home is drawn.
        root.update(cx, |root, cx| root.go(Route::Home, cx));
        cx.run_until_parked();
        assert_eq!(back(cx, &message_box), (false, true), "gone with its screen");
    }

    #[test]
    fn esc_in_the_conversation_s_place_neither_closes_the_panel_nor_stops_the_work_behind_it() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected a connected screen");
                };
                live.machines.list.push(machine_with_s1("busy", serde_json::json!([])));
                let session = route_of(root);
                // No hub in the test: the stop asked for says that it could not be sent.
                let stop_asked = |root: &Root| {
                    root.detail_ref()
                        .unwrap()
                        .error
                        .as_ref()
                        .is_some_and(|e| e == &*not_connected())
                };

                // Beside the conversation: Esc in its message box stops the work, and the panel stays.
                root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx);
                assert!(root.escape_last(root.in_prompt(true), cx));
                assert!(stop_asked(root));
                assert!(matches!(root.panel, SidePanel::Folder { .. }));
                root.detail_mut().unwrap().error = None;

                // In the conversation's place, as gasho-web's on a phone: the hidden message box keeps the focus, but Esc
                // stops nothing, and the panel stays (its button back closes it).
                root.sidebar.narrow = true;
                assert!(root.panel_alone());
                assert!(!root.escape_last(root.in_prompt(true), cx));
                assert!(!stop_asked(root));
                assert!(matches!(root.panel, SidePanel::Folder { .. }));
                assert_eq!(route_of(root), session);

                // Back in the conversation, which is narrow too: Esc in its message box stops the work again.
                root.close_panel(cx);
                assert!(root.escape_last(root.in_prompt(true), cx));
                assert!(stop_asked(root));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_first_snapshot_opens_again_the_worktree_and_the_session_open_last() {
        gpui_platform::headless().run(|cx| {
            let key = worktree::key("m1", "/repo");
            let root = cx.new(|cx| restoring_root(Some(key.clone()), cx));
            root.update(cx, |root, cx| {
                root.last_opened.insert(key.clone(), "s1".into());
                root.ws_event(snapshot_of_m1(true), cx);
                let s1 = Route::Session {
                    machine: "m1".into(),
                    session_id: "s1".into(),
                };
                assert_eq!(route_of(root), s1);
                assert_eq!(root.selected.as_deref(), Some(key.as_str()));
                assert!(!root.restoring);
                // The place the app starts at, as gasho-web's page loaded: there is none before it.
                root.travel(trail::Way::Back, cx);
                assert_eq!(route_of(root), s1);

                // The home taken since is what is opened again next; a snapshot of a later connection opens nothing.
                root.go(Route::Home, cx);
                assert_eq!(root.selected, None);
                root.ws_event(snapshot_of_m1(true), cx);
                assert_eq!(route_of(root), Route::Home);

                // Opening a session selects its worktree.
                root.open_session("m1", "s2", cx);
                assert_eq!(root.selected.as_deref(), Some(key.as_str()));
                assert_eq!(root.last_opened.get(&key).map(String::as_str), Some("s2"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's `watchBadge`: the app icon's badge is left as it was until the first snapshot, then follows the
    // sessions waiting for a confirmation.
    #[test]
    fn the_app_icon_shows_the_sessions_waiting_from_the_first_snapshot() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let m1_with_s1 = |status: &str| {
                    hub_event(serde_json::json!({
                        "type": "machine",
                        "machine": {"id": "m1", "name": "box", "connected": true, "sessions": [
                            {"sessionId": "s1", "managed": true, "cwd": "/repo", "status": status}
                        ]}
                    }))
                };
                root.ws_event(m1_with_s1("waiting"), cx);
                assert_eq!(root.app_badge.shown(), None);
                root.ws_event(snapshot_of_m1(true), cx);
                assert_eq!(root.app_badge.shown(), Some(0));
                root.ws_event(m1_with_s1("waiting"), cx);
                assert_eq!(root.app_badge.shown(), Some(1));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_session_used_last_opens_when_the_one_open_last_is_gone() {
        gpui_platform::headless().run(|cx| {
            let key = worktree::key("m1", "/repo");
            let root = cx.new(|cx| restoring_root(Some(key.clone()), cx));
            root.update(cx, |root, cx| {
                root.last_opened.insert(key.clone(), "gone".into());
                root.ws_event(snapshot_of_m1(true), cx);
                let s2 = Route::Session {
                    machine: "m1".into(),
                    session_id: "s2".into(),
                };
                assert_eq!(route_of(root), s2);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_home_opens_when_nothing_is_selected_or_the_worktree_cannot_be_opened() {
        gpui_platform::headless().run(|cx| {
            let cases = [
                // A gpui.json from before: nothing selected.
                (None, true),
                // The worktree is gone, or its working server's registration with it.
                (Some(worktree::key("m1", "/gone")), true),
                (Some(worktree::key("m9", "/repo")), true),
                // Its working server is not connected.
                (Some(worktree::key("m1", "/repo")), false),
            ];
            for (selected, connected) in cases {
                let root = cx.new(|cx| restoring_root(selected.clone(), cx));
                root.update(cx, |root, cx| {
                    root.ws_event(snapshot_of_m1(connected), cx);
                    assert_eq!(route_of(root), Route::Home, "{selected:?} {connected}");
                    assert!(!root.restoring);
                    // Kept for the next start, when it may be there again.
                    assert_eq!(root.selected, selected);
                });
            }
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    pub(super) fn hub_event(json: serde_json::Value) -> ws::Event {
        ws::Event::Message(serde_json::from_value(json).unwrap())
    }

    /// A snapshot of the working server m1, numbered for its `machine.sessions`, with the sessions s1 and s2.
    fn numbered_snapshot(connected: bool) -> ws::Event {
        hub_event(serde_json::json!({
            "type": "snapshot",
            "machines": [{
                "id": "m1", "name": "box", "connected": connected, "sessionsSeq": 1,
                "sessions": [
                    {"sessionId": "s1", "cwd": "/repo", "status": "idle"},
                    {"sessionId": "s2", "cwd": "/repo", "status": "idle"}
                ]
            }]
        }))
    }

    fn s1_status(seq: u64, status: &str) -> ws::Event {
        hub_event(serde_json::json!({
            "type": "machine.sessions", "machine": "m1", "seq": seq, "ids": ["s1", "s2"],
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": status}]
        }))
    }

    /// An append to s1 of an entry `uuid` sending the image at `path`.
    fn sent_image(uuid: &str, path: &str) -> ws::Event {
        hub_event(serde_json::json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": uuid, "role": "assistant", "blocks": [
                {"type": "tool_use", "name": "SendUserFile", "sent": {"files": [{"path": path, "kind": "image"}]}}
            ]}]
        }))
    }

    fn media_asked(root: &Root) -> Vec<String> {
        let mut asked: Vec<_> = root.detail_ref().unwrap().media.keys().cloned().collect();
        asked.sort();
        asked
    }

    /// A snapshot of the working server m1, with a session in each of the folders /a and /b.
    fn two_folders() -> ws::Event {
        hub_event(serde_json::json!({
            "type": "snapshot",
            "machines": [{
                "id": "m1", "name": "box", "connected": true,
                "sessions": [
                    {"sessionId": "s1", "managed": true, "cwd": "/a", "status": "idle"},
                    {"sessionId": "s2", "managed": true, "cwd": "/b", "status": "idle"}
                ]
            }]
        }))
    }

    fn kept_lists(root: &Root) -> Rc<Lists> {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let lists = root.lists(live);
        // Kept, it is what would be worked out now: the same rows, in the same order.
        let fresh = Lists::of(root, live);
        let keys = |l: &Lists| l.entries.iter().map(|e| e.key.clone()).collect::<Vec<_>>();
        let groups = |l: &Lists| {
            l.groups
                .iter()
                .map(|g| (g.id.clone(), g.rows.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(keys(&lists), keys(&fresh));
        assert_eq!(lists.rows, fresh.rows);
        assert_eq!(groups(&lists), groups(&fresh));
        assert_eq!((&lists.open, &lists.repos), (&fresh.open, &fresh.repos));
        lists
    }

    fn shown_paths(lists: &Lists) -> Vec<&str> {
        lists
            .rows
            .iter()
            .chain(lists.groups.iter().flat_map(|g| &g.rows))
            .map(|r| lists.entries[r.index].path.as_str())
            .collect()
    }

    #[test]
    fn the_sidebar_is_worked_out_again_only_once_what_it_comes_from_changes() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.ws_event(two_folders(), cx);
                let kept = kept_lists(root);
                assert_eq!(shown_paths(&kept), ["/a", "/b"]);
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                assert!(Arc::ptr_eq(&kept.entries, live.machines.list.shared_worktrees()));
                assert_eq!(kept.open, Some(worktree::key("m1", "/a")));
                // Drawn again, or told what is not of the machines: the same.
                assert!(Rc::ptr_eq(&kept, &kept_lists(root)));
                root.ws_event(
                    hub_event(serde_json::json!({"type": "notification.read", "ids": []})),
                    cx,
                );
                assert!(Rc::ptr_eq(&kept, &kept_lists(root)));

                // Each of what the rows come from works them out again.
                let a = worktree::key("m1", "/a");
                let b = worktree::key("m1", "/b");
                let mut last = kept;
                let mut worked_out_again = |root: &Root, what: &str| {
                    let now = kept_lists(root);
                    assert!(!Rc::ptr_eq(&last, &now), "{what}");
                    last = now;
                };
                root.sidebar.order = vec![b.clone(), a.clone()];
                worked_out_again(root, "order");
                root.sidebar.folded.insert(a.clone());
                worked_out_again(root, "folded");
                root.sidebar.repos.insert("gasho".into());
                worked_out_again(root, "narrowed");
                root.sidebar.unnested = true;
                worked_out_again(root, "nesting");
                root.sidebar.grouping = Grouping::Status;
                worked_out_again(root, "grouping");
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.route = Route::Home;
                worked_out_again(root, "route");
                root.ws_event(
                    hub_event(serde_json::json!({
                        "type": "machine",
                        "machine": {"id": "m1", "name": "box", "connected": true, "sessions": [
                            {"sessionId": "s1", "cwd": "/a", "status": "busy"}
                        ]}
                    })),
                    cx,
                );
                worked_out_again(root, "machines");
                let notification = |id: &str, read: bool| {
                    hub_event(serde_json::json!({
                        "type": "notification",
                        "notification": {
                            "id": id, "machine": "m1", "sessionId": "s1", "at": 1, "kind": "done", "read": read
                        }
                    }))
                };
                root.ws_event(notification("n1", false), cx);
                worked_out_again(root, "a notification come");
                root.ws_event(
                    hub_event(serde_json::json!({"type": "notification.read", "ids": ["n1"]})),
                    cx,
                );
                worked_out_again(root, "a notification read");
                assert_eq!(last.open, None);
                // A notification already read shows no bell: the same.
                root.ws_event(notification("n2", true), cx);
                assert!(Rc::ptr_eq(&last, &kept_lists(root)));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_palette_is_made_once_and_searched_again_for_another_query() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.ws_event(two_folders(), cx);
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let lists = root.lists(live);
                let palette = lists.palette(root, live);
                let made = root.palette_entries(live, &lists);
                assert_eq!(
                    palette.entries.iter().map(|e| &e.command).collect::<Vec<_>>(),
                    made.iter().map(|e| &e.command).collect::<Vec<_>>()
                );
                assert!(std::ptr::eq(palette, root.lists(live).palette(root, live)));

                let items: Vec<_> = made.into_iter().map(|e| e.item).collect();
                let all = palette.found("");
                assert_eq!(*all, gasho_gpui::palette::shown(&items, ""));
                assert!(Rc::ptr_eq(&all, &palette.found("")));
                let b = palette.found("/b");
                assert_eq!(*b, gasho_gpui::palette::shown(&items, "/b"));
                assert!(b.len() < all.len());
                assert_eq!(palette.found(""), all);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's palette: the sidebar's pages, and no logging out.
    #[test]
    fn the_palette_s_pages_are_the_sidebar_s() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let labels = |root: &Root, group: &str| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let lists = root.lists(live);
                    let palette = lists.palette(root, live);
                    palette
                        .entries
                        .iter()
                        .filter(|e| e.item.group == group)
                        .map(|e| e.item.label.clone())
                        .collect::<Vec<_>>()
                };
                let pages = ["ホーム", "端末", "プラグイン", "自動処理", "設定"];
                assert_eq!(labels(root, "ページ"), pages);
                assert!(!labels(root, "操作").iter().any(|label| label.contains("ログアウト")));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_palette_shows_the_dot_of_each_worktree_and_session_and_a_bell_for_one_with_a_notification_not_read() {
        use serde_json::json;

        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.list = vec![
                    serde_json::from_value(json!({
                        "id": "m1", "name": "box", "connected": true, "sessions": [
                            {"sessionId": "s1", "cwd": "/a", "managed": true, "status": "idle"},
                            {
                                "sessionId": "s2", "cwd": "/b", "managed": true, "status": "idle",
                                "hibernation": "resuming"
                            },
                        ]
                    }))
                    .unwrap(),
                ]
                .into();
                let dots = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let mut dots: Vec<(String, StatusDot)> = root
                        .palette_entries(live, &root.lists(live))
                        .into_iter()
                        .filter_map(|e| e.dot)
                        .map(|(key, dot)| (key.to_string(), dot))
                        .collect();
                    dots.sort_by(|a, b| a.0.cmp(&b.0));
                    dots
                };
                let still = StatusDot::Dot {
                    color: theme::rgb(theme::EMERALD),
                    ping: theme::Ping::Still,
                };
                // s2 coming back: its worktree is shown at rest, as gasho-web's `worktreeDot` shows it.
                let working = StatusDot::Dot {
                    color: theme::rgb(theme::AMBER),
                    ping: theme::Ping::Pinging,
                };
                let (a, b) = (
                    format!("worktree-{}", worktree::key("m1", "/a")),
                    format!("worktree-{}", worktree::key("m1", "/b")),
                );
                let (s1, s2) = ("session-m1-s1".to_owned(), "session-m1-s2".to_owned());
                let mut want = vec![(s1, still), (s2, working), (a, still), (b, still)];
                want.sort_by(|x, y| x.0.cmp(&y.0));
                assert_eq!(dots(root), want);

                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.notifications = vec![
                    serde_json::from_value(
                        json!({"id": "n1", "machine": "m1", "sessionId": "s1", "kind": "done", "title": "n1"}),
                    )
                    .unwrap(),
                ];
                for (key, dot) in &mut want {
                    if key.ends_with("-s1") || key.ends_with(&worktree::key("m1", "/a")) {
                        *dot = StatusDot::Bell;
                    }
                }
                assert_eq!(dots(root), want);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_images_are_looked_for_when_what_they_come_from_changes_not_at_each_message() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                root.ws_event(numbered_snapshot(true), cx);
                root.ws_event(sent_image("a", "/a.png"), cx);
                assert_eq!(media_asked(root), ["/a.png"]);

                // Forgotten (as an image sent again is): a session working does not look for it again.
                root.detail_mut().unwrap().media.make_mut().clear();
                root.ws_event(s1_status(2, "busy"), cx);
                assert!(media_asked(root).is_empty());
                // While the working server is away, nothing is read (gasho-web shows no picture then); back, it is.
                root.ws_events(vec![numbered_snapshot(false), s1_status(2, "busy")], cx);
                assert!(media_asked(root).is_empty());
                root.ws_event(numbered_snapshot(true), cx);
                assert_eq!(media_asked(root), ["/a.png"]);

                root.detail_mut().unwrap().media.make_mut().clear();
                root.ws_events(vec![s1_status(3, "idle"), sent_image("b", "/b.png")], cx);
                assert_eq!(media_asked(root), ["/a.png", "/b.png"]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // As gasho-web's `Picture`, which reads again once connected: it may have failed only because a server was away.
    #[test]
    fn an_image_that_could_not_be_read_is_read_again_once_gasho_hub_or_the_working_server_is_back() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let failed = |root: &mut Root| {
                    let media = root.detail_mut().unwrap().media.make_mut();
                    media.insert("/a.png".into(), MediaEntry::Failed);
                };
                let state = |root: &Root| match root.detail_ref().unwrap().media.get("/a.png") {
                    Some(MediaEntry::Failed) => "failed",
                    Some(MediaEntry::Loading(_)) => "reading",
                    _ => "other",
                };
                root.ws_event(numbered_snapshot(true), cx);
                root.ws_event(sent_image("a", "/a.png"), cx);
                failed(root);
                root.ws_event(s1_status(2, "busy"), cx);
                assert_eq!(state(root), "failed", "not at each message");
                root.ws_event(ws::Event::Connected, cx);
                assert_eq!(state(root), "reading", "gasho-hub connected again");

                failed(root);
                root.ws_event(numbered_snapshot(false), cx);
                assert_eq!(state(root), "failed");
                root.ws_event(numbered_snapshot(true), cx);
                assert_eq!(state(root), "reading", "the working server connected again");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn events_taken_together_leave_what_they_leave_one_by_one() {
        gpui_platform::headless().run(|cx| {
            let events = || {
                vec![
                    numbered_snapshot(true),
                    sent_image("a", "/a.png"),
                    s1_status(2, "busy"),
                    hub_event(serde_json::json!({
                        "type": "notification",
                        "notification": {"id": "n1", "machine": "m1", "sessionId": "s2", "at": 1, "kind": "done", "read": true}
                    })),
                    sent_image("b", "/b.png"),
                    sent_image("a", "/a.png"),
                    s1_status(3, "idle"),
                ]
            };
            let state = |root: &Root| {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let detail = live.detail.as_ref().unwrap();
                (
                    detail.transcript.entries.clone(),
                    live.machines.clone(),
                    media_asked(root),
                    live.route.clone(),
                )
            };
            let one_by_one = cx.new(|cx| root_for_test("m1", "s1", cx));
            let together = cx.new(|cx| root_for_test("m1", "s1", cx));
            one_by_one.update(cx, |root, cx| {
                for event in events() {
                    root.ws_event(event, cx);
                }
            });
            together.update(cx, |root, cx| root.ws_events(events(), cx));
            let expected = state(one_by_one.read(cx));
            assert_eq!(state(together.read(cx)), expected);
            let uuids: Vec<_> = expected.0.iter().map(|e| e.uuid.as_str()).collect();
            assert_eq!(uuids, ["a", "b"]);
            assert_eq!(expected.1.list[0].sessions[0].status, SessionStatus::Idle);
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
