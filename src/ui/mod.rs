// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window: pairing with gasho-hub, then gasho-web's sidebar on the left (its pages and the worktrees of all
//! working servers) and the page or the session open on the right, with the command palette over them.

mod accordion;
mod accounts;
mod agent_activity;
#[cfg(feature = "canary")]
mod agent_tools;
mod anchored_list;
#[cfg(feature = "canary")]
mod animated_image;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
mod app_update;
#[cfg(any(target_family = "wasm", target_os = "android"))]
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
mod connection;
#[cfg(all(test, target_os = "linux"))]
mod connection_tests;
mod conversation_pick;
mod conversation_reads;
#[cfg(all(test, target_os = "linux"))]
mod conversation_reads_tests;
mod desktop_notices;
mod detail;
mod devices;
mod dialogs;
mod dock_panel;
mod effects;
mod effort_slider;
mod file_reads;
#[cfg(all(test, target_os = "linux"))]
mod file_reads_tests;
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub mod file_viewer;
mod files_panel;
mod footer;
mod forms;
#[cfg(feature = "canary")]
mod g2rusl;
#[cfg(feature = "canary")]
mod gassho;
mod gauge;
mod graph_panel;
mod heatmap;
#[cfg(feature = "canary")]
mod highlight;
mod home;
mod hub_events;
mod image_size;
mod info_tip;
#[cfg(all(test, target_os = "linux"))]
mod info_tip_tests;
mod just_chat;
mod key_actions;
mod key_bindings;
#[cfg(all(test, target_os = "linux"))]
mod key_tests;
mod launcher;
mod lazy_rows;
mod live_state;
#[cfg(all(test, target_os = "linux"))]
mod machines_tests;
mod media;
#[cfg(all(test, target_os = "linux"))]
mod media_tests;
mod messaging;
#[cfg(feature = "canary")]
mod more_images;
mod navigation;
#[cfg(target_family = "wasm")]
mod on_web;
mod overlay_host;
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
mod reading;
mod reconnect;
mod ref_card;
mod registered_again;
mod reply_card;
mod reply_visuals;
#[cfg(feature = "canary")]
mod rerouted;
mod resize_edge;
#[cfg(feature = "canary")]
mod scheduled;
mod screens;
mod search_bar;
mod select;
mod session_controls;
#[cfg(feature = "canary")]
mod session_header;
mod session_pages;
mod session_tabs;
mod settings;
mod sheet;
#[cfg(feature = "canary")]
mod shortcuts;
mod sidebar;
#[cfg(feature = "canary")]
mod simplify;
mod skeleton;
#[cfg(feature = "canary")]
mod slash_commands;
mod sortable;
#[cfg(feature = "canary")]
mod sound_output;
mod split_button;
mod spotlight_card;
mod stat_card;
mod stepper;
mod sticky;
mod suggestions;
mod tab_stops;
mod tabs;
mod terminal;
mod terminal_scrollbar;
mod terminals;
#[cfg(all(test, target_os = "linux"))]
mod terminals_tests;
mod toolbar_keys;
pub mod traffic_lights;
mod trail;
mod trial;
mod unanswered;
mod undo_toast;
#[cfg(all(test, target_os = "linux"))]
mod unreadable_tests;
#[cfg(feature = "canary")]
mod week_pace;
#[cfg(not(target_os = "android"))]
pub mod window_controls;
#[cfg(target_os = "android")]
#[path = "no_window_controls.rs"]
pub mod window_controls;

pub use app_update::Back;
pub use gasho_gpui_ui_kit::fonts;
use gasho_gpui_ui_kit::{enter, focus_ring, input, rich_text, tooltip};
pub use parts::Shell;

/// gasho-gpui-ui-kit's moving parts, and what asks the OS for less motion.
mod anim {
    mod reduced_motion;

    pub(super) use gasho_gpui_ui_kit::anim::*;
    pub(super) use reduced_motion::read_reduced_motion;
}

/// gasho-gpui-ui-kit's icons, tested against the operations' of gasho-gpui-core.
pub mod icons {
    #[cfg(test)]
    mod tests;

    pub use gasho_gpui_ui_kit::icons::*;
}

/// gasho-gpui-ui-kit's Markdown, with what it is given of the app.
mod markdown_view {
    mod shown;

    pub(super) use gasho_gpui_ui_kit::markdown_view::*;
    pub(super) use shown::{FindPicture, Reply, Session, figure_data, ref_key, reply_picture, shown};
}

/// gasho-gpui-ui-kit's scrollbars, tested on the conversation's boxes.
mod scrollbar {
    #[cfg(all(test, target_os = "linux"))]
    mod conversation;

    pub(super) use gasho_gpui_ui_kit::scrollbar::*;
}

/// gasho-gpui-ui-kit's theme, with what takes the plugins of gasho-gpui-core or a tooltip.
mod theme {
    #[cfg(feature = "canary")]
    pub(super) mod builtin;
    mod command_line;
    #[cfg(all(test, feature = "canary"))]
    mod light_tests;
    #[cfg(any(test, not(feature = "canary")))]
    mod plugins;

    pub(super) use command_line::command_line;
    pub(super) use gasho_gpui_ui_kit::theme::*;
    // In Gasho Canary, the tests of 設定 › 表示 alone take it, on Linux.
    #[cfg(any(all(test, target_os = "linux"), not(feature = "canary")))]
    pub(super) use plugins::of_plugins;
}

/// gasho-gpui-ui-kit's screens used by touch, with what tells it of the device, the message box's room and its buttons.
pub mod touch {
    #[cfg(any(
        target_family = "wasm",
        target_os = "android",
        all(test, target_os = "linux", feature = "canary")
    ))]
    mod device;
    pub(super) mod prompt;
    pub(super) mod row;
    #[cfg(all(test, target_os = "linux", feature = "canary"))]
    mod tests;

    #[cfg(any(target_family = "wasm", target_os = "android"))]
    pub use device::tell;
    #[cfg(all(test, target_os = "linux", feature = "canary"))]
    pub(super) use gasho_gpui_ui_kit::touch::set_on as set_for_test;
    pub(super) use gasho_gpui_ui_kit::touch::*;

    // gasho-gpui-ui-kit does not know what the app draws a field in.
    const _: () = assert!(
        menu::PRIORITY > super::palette::PRIORITY,
        "a field's menu is drawn over the palette"
    );
}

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
use gasho_gpui::connection_controller::Attempt;
use gasho_gpui::emoji;
use gasho_gpui::folders::{daemon_at_least, folder_choices};
use gasho_gpui::github_refs::Reading;
use gasho_gpui::hub::{self, Error, ProtocolMismatch};
use gasho_gpui::i18n;
use gasho_gpui::image_view::is_attached_image;
use gasho_gpui::launch::{Launch, LaunchFlow, form_account, launch_account, launch_agent};
use gasho_gpui::model;
use gasho_gpui::notify::{self, Press};
use gasho_gpui::outside::{self, OutsideDismissed};
use gasho_gpui::palette::{PaletteIndex, PaletteItem};
use gasho_gpui::pending;
use gasho_gpui::plugin::{PluginAt, PluginInfo};
use gasho_gpui::question::QuestionDraft;
#[cfg(feature = "canary")]
use gasho_gpui::question_bubbles::QuestionBubbles;
use gasho_gpui::session_ui_state::{MAX_INPUT, PendingInput, PendingState, WakeError, asking, over_limit};
use gasho_gpui::sidebar_ui_state::{HeldList, Placed, SidebarInput, SidebarUiState};
use gasho_gpui::slash;
use gasho_gpui::state::{
    ANTIGRAVITY, CLAUDE, CODEX, CatalogModel, ClientToHub, CommandResult, FEATURES, GashoNotification,
    HiddenTranscripts, HubToClient, KEEP_HIDDEN, MachineInfo, Machines, PastConversation, PermissionDecision, PlanMode,
    QuestionAnswer, SentImage as _, SessionInfo, SessionProfile, SessionStatus, SkillInfo, Transcript, TranscriptBlock,
    TranscriptEntry, TranscriptRole, Watching, WorktreeHeading, agent_of, agent_speaker, display_name, not_connected,
    result_lost,
};
use gasho_gpui::store::conversation::{Conversation, Page};
use gasho_gpui::terminal_controller::TerminalController;
use gasho_gpui::transcript_group;
use gasho_gpui::turns;
use gasho_gpui::usage::{self, now_ms};
use gasho_gpui::working::{self, Working};
use gasho_gpui::worktree::grouping::Grouping;
use gasho_gpui::worktree::{self, WorktreeEntry};
use gasho_gpui::ws;
#[cfg(all(test, target_os = "linux"))]
use gasho_gpui_test_support as test_hub;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, Pixels, ScrollHandle, SharedString, Task,
    Window, div, prelude::*, px,
};
use web_time::Instant;

use composer::view::ComposerView;
use composer::{PermissionCard, permission_card};
use detail::view::TranscriptView;
use file_reads::FileReads;
use hub_events::AfterEvents;
#[cfg(feature = "canary")]
use hub_events::MediaState;
use input::{HistoryNav, InputEvent, Placeholder, TextInput};
use launcher::{LaunchForms, LaunchOpen, LaunchPlacement, Launcher, Tool};
use media::{decode_thumbnail, image_extension};
use navigation::{ListInputs, Lists};
use overlay_host::{OVERLAY_FIELDS, OverlayHost};
use parts::Versioned;
use session_pages::view::SessionPagesView;
use session_tabs::view::SessionTabsView;
use sidebar::view::SidebarView;
use theme::StatusDot;

/// How many transcript entries to ask for at a time.
const PAGE: u64 = 50;

/// How near the end of the transcript it must be scrolled to follow what comes, as on gasho-web.
const FOLLOW: f32 = 120.;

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

/// Where the sidebar is in the window, which the page is laid out beside: what it shows is [`SidebarView`]'s.
pub struct SidebarState {
    /// Folded to its icons.
    collapsed: bool,
    /// Its width as kept, which the window may leave too little room for ([`Self::shown_width`]).
    width: f32,
    /// Its right edge, dragged to change its width.
    edge: resize_edge::Edge,
    /// The window's width, as drawn last.
    window_width: f32,
    /// The window's height when last drawn, which the filter's menu fits in.
    window_height: f32,
    /// The window was narrower than [`sidebar::NARROW`] when last drawn: the sidebar is not beside the page then, but
    /// opened over it from the top bar.
    narrow: bool,
    /// Opened over the page while the window is narrow, as gasho-web's drawer.
    drawer: bool,
    /// The width it is drawn in, and the page laid out beside, as the window was drawn last ([`Self::follow_width`]).
    drawn_width: f32,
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
    /// The sidebar as it was left, unfolded: a width out of [`sidebar::MIN_WIDTH`] and [`sidebar::MAX_WIDTH`] is
    /// brought within them.
    fn restore(kept: &config::Sidebar) -> Self {
        let width = kept.width.map_or(sidebar::WIDTH, |w| {
            f32::from(w).clamp(sidebar::MIN_WIDTH, sidebar::MAX_WIDTH)
        });
        Self {
            collapsed: false,
            width,
            edge: resize_edge::Edge::default(),
            window_width: 0.,
            window_height: 0.,
            narrow: false,
            drawer: false,
            drawn_width: 0.,
        }
    }

    /// Follows the window's width: widened past [`sidebar::NARROW`], the sidebar is beside the page again, and the
    /// drawer is closed. Whether the window became narrow, or no longer is.
    fn fit(&mut self, window_width: f32) -> bool {
        self.window_width = window_width;
        let was_narrow = std::mem::replace(&mut self.narrow, sidebar::is_narrow(window_width));
        if !self.narrow {
            self.drawer = false;
        }
        self.narrow != was_narrow
    }

    /// Its width unfolded beside the page: the one dragged to, or kept, within what the window has room for.
    fn shown_width(&self) -> f32 {
        sidebar::clamp_width(self.edge.dragged().unwrap_or(self.width), self.window_width)
    }
}

/// Whether the keys are a Mac's (gasho-web's `appleBrowser`).
const APPLE: bool = cfg!(target_os = "macos");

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
    /// Written by [`Root::show_link`] alone.
    link: Link,
    /// It is of gasho-daemon on its direct way (4rtofl/Gasho.Epic#2164), where there are no plugins and no devices.
    direct: bool,
    machines: Machines,
    /// The runs of the Reactions, by working server: their posts and the records (4rtofl/Gasho.Epic#823).
    reaction_records: reactions::Records,
    /// What was sent of the Senjus and is not answered yet (the trial feature senju).
    senju: screens::SenjuOps,
    route: Route,
    /// The connection and the task that takes its events to the screen. Dropping them stops both, and no event of the
    /// connection reaches the screen after.
    ws: Option<(ws::Client, Task<()>)>,
    /// The session open on the right; none, and the right asks to pick one.
    detail: Option<Detail>,
    worktree_history: History,
    /// The places back and forward go to.
    trail: trail::Trail,
    /// The launch forms, [`Root`]'s.
    launch: LaunchForms,
    /// Which of them are open.
    launch_open: LaunchOpen,
    /// The launch forms left while they waited for an answer, which is told all the same ([`unanswered`]).
    launch_left: Vec<Launcher>,
    /// So are the cards of who goes on for an orchestrator, of the sessions left while they waited.
    #[cfg(feature = "canary")]
    handoffs_left: Vec<composer::handoff::Left>,
    /// The answers to whether to trust the folders of subtasks, of whichever session.
    #[cfg(feature = "canary")]
    trusts: gasho_gpui::trial::orchestration::trust::Answers,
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
    /// The palettes and the dialogs, [`Root`]'s: the dialog open over the screen besides the launcher's is in it.
    overlay: Entity<OverlayHost>,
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
    files.iter().filter(|f| f.is_image()).map(|f| f.path.as_str())
}

/// The paths of the images a SendUserFile call sent that are read again where they were read before: those to be shown,
/// and those offered as files that are offered to be saved where they could not be read, which are not to be opened, nor
/// offered so, by what they were.
fn images_read_again(block: &TranscriptBlock) -> impl Iterator<Item = &str> {
    let (files, offered) = match block {
        TranscriptBlock::ToolUse { sent: Some(sent), .. } => (sent.files.as_slice(), sent.attach),
        _ => (&[][..], false),
    };
    files
        .iter()
        .filter(move |f| f.is_image() && (!offered || trial::saved_unread(f)))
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
    format!("{what}: {}", i18n::apart(&why_failed(result))).into()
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
    /// The usage limits details, over the footer.
    Usage,
    /// The context window details, over the footer.
    Context,
    /// The connection and machine memory details, over a phone's footer.
    Memory,
    /// The repositories in the session's folder, from the header's "複数のリポジトリ…".
    Repos,
    /// The "＋" menu at the left of the message box's toolbar (4rtofl/Gasho.Epic#849).
    Plus,
    /// The panels of a group of plugins' buttons, from its button in the header.
    #[cfg(feature = "canary")]
    PanelGroup,
    /// The plugins' buttons gathered in the header as an island, from its 「…」.
    #[cfg(feature = "canary")]
    HeaderMore,
}

impl Popover {
    /// Whether it is one of the details opened from the session footer.
    pub(super) fn is_footer(self) -> bool {
        matches!(self, Self::Usage | Self::Context | Self::Memory)
    }

    /// Whether it took the keys from the message box as it opened, for the window's own ([`key_actions`]).
    fn takes_keys(self) -> bool {
        match self {
            Self::SentPrompts | Self::EffortSlider | Self::Model | Self::Effort | Self::Tools | Self::Plus => true,
            #[cfg(feature = "canary")]
            Self::PanelGroup => true,
            #[cfg(feature = "canary")]
            Self::HeaderMore => false,
            Self::History | Self::Usage | Self::Context | Self::Memory | Self::Repos => false,
        }
    }

    /// Whether Tab stays in it while it is open. The footer details only show, and what the header gathers is buttons
    /// Tab goes through.
    fn holds_tab(self) -> bool {
        match self {
            Self::Usage | Self::Context | Self::Memory => false,
            #[cfg(feature = "canary")]
            Self::HeaderMore => false,
            _ => true,
        }
    }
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
    /// Claude Code's Fast, or Codex's.
    fast: Option<bool>,
    /// These four Gasho Canary alone offers ([`trial::agent_tools`]).
    plan: Option<bool>,
    /// Of the next message alone: gone as it is sent.
    goal: Option<bool>,
    orchestration: Option<bool>,
    /// 「回答を簡略化」.
    simplify: Option<bool>,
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
        if self.plan == Some(session.plan) {
            self.plan = None;
        }
        if self.orchestration == Some(session.orchestration) {
            self.orchestration = None;
        }
        if self.simplify == Some(session.simplify) {
            self.simplify = None;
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
                "plan" if self.plan == sent.plan => self.plan = None,
                "orchestration" if self.orchestration == sent.orchestration => self.orchestration = None,
                // "goal" is gone since the message was sent: one picked is for the next.
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod picks_tests;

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
    /// Whether the text was a goal ([`Picks::goal`]), as it is again once put back.
    goal: Option<bool>,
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
    /// What it is to the screen, which says how far it has got.
    fn input(&self) -> PendingInput<'_> {
        PendingInput {
            text: &self.text,
            files: &self.files,
            state: self.state,
            while_working: self.while_working,
            page: self.page,
        }
    }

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

/// The images of a SendUserFile call shown over the whole window.
pub struct Viewer {
    paths: Vec<String>,
    index: usize,
    /// The image is shown at its own size, to scroll around in, rather than fit to the window.
    actual: bool,
    /// Where the image is shown, as last laid out, with the buttons under it: what the two fit in.
    stage: Option<Bounds<Pixels>>,
    /// Its frames, where it has several (the trial feature animated-images).
    playback: trial::Playback,
}

/// The screen of one session: its transcript, its permission requests, and the input to send it.
struct Detail {
    /// Tells this session's screen from those opened before it, for [`parts::Parts`] to tell when another is drawn.
    id: u64,
    /// Changed only by the reducer ([`Live::conversation_takes`]).
    conversation: Conversation,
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
    /// The request of the last input whose switches were not all made, and why, as `notice` says it: that stays as this
    /// input is delivered and worked on, which comes at once after it was told.
    unswitched: Option<(String, SharedString)>,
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
    /// Where it was scrolled to as its working server went, above its end ([`Self::images_go`]).
    read_above: Cell<Option<Pixels>>,
    /// How many times the transcript was scrolled to its end from here ([`Self::scroll_to_bottom`],
    /// [`Self::glide_to_end`]).
    scrolled: u64,
    /// The transcript scrolling smoothly to its end, while it does.
    glide: Rc<Cell<Option<detail::Glide>>>,
    /// Whether the message box was last drawn with the button to the latest message.
    to_latest_drawn: Cell<bool>,
    working_rows: u8,
    /// Whether the working server was connected as `working_rows` was last told.
    working_online: bool,
    sent_prompts_scroll: ScrollHandle,
    /// The item of the open list of the messages sent that the keys or the pointer highlight, from its top.
    sent_highlight: Option<usize>,
    /// The list of the messages sent was just opened: it scrolls to the one being read once its items are laid out.
    sent_center: Rc<Cell<bool>>,
    /// The row of the message picked from the list of those sent that the transcript glides to.
    jumping: Option<usize>,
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
    media: media::Images,
    /// The paths whose files were read to be of another format than the one of their names, which this app draws none of
    /// ([`trial::never_drawn`]). It is not said of them as they are read again either.
    misnamed: HashSet<String>,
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
    slash_list: suggestions::SlashRows,
    slash_scroll: ScrollHandle,
    emoji_list: suggestions::EmojiRows,
    emoji_scroll: ScrollHandle,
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
    wake_error: Option<WakeError>,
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
    /// The `schedule.create` and `schedule.cancel` not answered yet.
    #[cfg(feature = "canary")]
    scheduling: Vec<scheduled::Waiting>,
    /// The frames of the images Claude sent that have several (animated-images).
    #[cfg(feature = "canary")]
    playbacks: animated_image::Playbacks,
    /// The file open in the Viewer, and the file panel's that it opens (file-viewer).
    #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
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
    /// How high the rows of its conversation are, for those out of view to be left out.
    row_heights: detail::rows_in_view::RowHeights,
    /// What is picked of the text of the cards over the message box, which does not go on into the conversation.
    card_picks: conversation_pick::TextPicks,
}

/// An image of a plugin's screen. Those of a conversation are [`media::Images`].
#[cfg(feature = "canary")]
enum MediaEntry {
    /// Asked for, by the ask of this generation: an answer of another is dropped.
    Loading(u64),
    Loaded(Arc<gpui::RenderImage>),
    /// Read, in a type GPUI does not draw.
    Unsupported,
    /// Not read, or not decoded.
    Failed,
}

#[cfg(feature = "canary")]
impl From<media::Came> for MediaEntry {
    fn from(came: media::Came) -> Self {
        use gasho_gpui::media_controller::Outcome;
        match came {
            Outcome::Loaded(image) => Self::Loaded(image),
            Outcome::Unsupported(_) => Self::Unsupported,
            Outcome::Failed => Self::Failed,
        }
    }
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
/// What narrows the list of the turns, on the session's pages.
/// After those of [`Root::inputs`]: [`session_pages::view::SessionPagesView`] has it.
const PAGE_QUERY: usize = 2;
/// The message box's: [`composer::view::ComposerView`] has it.
const INPUT: usize = 3;
/// The fields of the palettes and the dialogs, after them: [`overlay_host::OverlayHost`] has them.
const PALETTE: usize = 4;
const WORKTREE_NAME: usize = 5;
/// The text to replace in the names of the worktrees selected together, and what to replace it with.
const NAMES_SEARCH: usize = 6;
const NAMES_REPLACE: usize = 7;
/// A Reaction's name, in the dialog that makes it and changes it (4rtofl/Gasho.Epic#823).
pub(crate) const REACTION_NAME: usize = 8;
/// The name of a fork, in its dialog.
const FORK_NAME: usize = 9;
/// The name of a session, in the dialog its menu opens.
pub(crate) const SESSION_NAME: usize = 10;
/// The one box of the clone palette: the repository, the place, then the name.
const CLONE_QUERY: usize = 11;
/// The fields of a launch form, after those of the palettes and the dialogs: each form has its own ([`launcher::LaunchFormView`]).
const FOLDER: usize = 12;
const LAUNCH_NAME: usize = 13;
/// The new folder's name, in the launcher.
const FOLDER_NAME: usize = 14;
/// The repository to clone and the folder to clone it as, in the launcher.
const CLONE_REPO: usize = 15;
const CLONE_AS: usize = 16;
const LAUNCH_FIELDS: [usize; 5] = [FOLDER, LAUNCH_NAME, FOLDER_NAME, CLONE_REPO, CLONE_AS];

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
    /// The fields, by [`URL`] and [`NAME`].
    inputs: [Entity<TextInput>; 2],
    /// The message box, a view of its own: what is typed in it and what is kept of it by session are its
    /// [`ComposerView`]'s.
    composer: Entity<ComposerView>,
    /// The boxes of the registration code ([`CODE_GROUPS`]); the tests' roots have none unless they make it.
    code: Option<Entity<OTPInput>>,
    /// Where the keys go while no field has them: the shortcuts are read from them here.
    focus: FocusHandle,
    /// Whether Esc is the button back of Android, which gpui-mobile tells of as that key.
    esc_is_back: bool,
    /// The items the tests put in the "＋" menu ([`Root::plus_items`]).
    #[cfg(test)]
    plus_for_test: Vec<plus_menu::PlusItem>,
    sidebar: SidebarState,
    /// The sidebar, a view of its own: what it shows and how it was left are [`SidebarView`]'s.
    sidebar_view: Entity<SidebarView>,
    /// The sidebar's rows and the palette's commands, with what they were worked out from ([`Self::lists`]).
    lists: RefCell<Option<(ListInputs, Rc<Lists>)>>,
    /// The palettes and the dialogs, a view of their own: its state is [`OverlayHost`]'s.
    overlay: Entity<OverlayHost>,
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
    /// Whether anyone is signed in, and where: [`Self::screen`] follows it.
    connection: connection::Connection,
    /// Waits for the next minute's read of the plan usage the open session's footer shows.
    usage_tick: Option<Task<()>>,
    /// Waits for the open session's page to say that it is no longer starting ([`STARTING_FOR`]).
    starting_tick: Option<Task<()>>,
    /// For the next `requestId` sent on `/ws/client`.
    next_request: u64,
    /// The terminals of the window, wherever they are drawn ([`terminals`]).
    terminal_controller: Entity<TerminalController>,
    /// The folders and files being read: whose answers are waited for, and by what.
    file_reads: FileReads,
    /// Monotonic id for async file dialog / download operations.
    next_file_op: u64,
    /// The images read and drawn, until [`Self::release_images`] drops them.
    images: Vec<Arc<gpui::RenderImage>>,
    /// Whether the session screen shows its header ([`Self::header_open`]).
    header: SessionHeader,
    popover: Option<Popover>,
    /// The popover a press outside closed, and when: the press on its own button then does not open it again.
    dismissed: Option<(Popover, Instant)>,
    /// The server the drafts and the inputs kept are of, once it ended this device's registration
    /// ([`registered_again`]).
    written_on: Option<String>,
    /// Pending user messages keyed by `(machine, session_id)`, surviving tab switches.
    pending_inputs: HashMap<(String, String), Vec<Pending>>,
    /// The messages a reply card sent again, unanswered, by their `requestId`: their sessions and cards, surviving tab
    /// switches ([`reply_card`]).
    resends: HashMap<String, ((String, String), String)>,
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
    /// What the panel shows.
    dock: Entity<dock_panel::DockView>,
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
    /// The buttons and close controls of the warning banners shown above the page.
    banner_stops: tab_stops::Stops,
    /// The moves made now replace the place rather than leave it on the trail ([`Self::replacing`]).
    replace_moves: bool,
    home: Entity<home::HomeView>,
    /// The launch forms, the home's and the dialog's: which are open is [`Live::launch_open`].
    launch: LaunchForms,
    just_chat: Entity<just_chat::JustChatView>,
    /// The page drawn last ([`Self::top_of_page`]).
    drawn_page: Option<ShownPage>,
    /// The tabs over a session's screen and a worktree's.
    tabs_view: Entity<SessionTabsView>,
    /// The conversation of the open session as a whole.
    transcript_view: Entity<TranscriptView>,
    /// The same a turn at a time, where it has its turns.
    pages_view: Entity<SessionPagesView>,
    devices: Entity<devices::DevicesView>,
    /// Updating all at once, in Gasho Canary (update-together): its run, which the panel over the window shows, and
    /// what the cards of the 端末 screen say of it.
    together: trial::Together,
    /// The first run's setup, in Gasho Canary ([`trial::open_server_setup`]).
    setup: trial::ServerSetup,
    plugins: Entity<plugins::PluginsView>,
    /// How many sessions wait for a confirmation, on the app icon.
    app_badge: AppBadge,
    desktop: desktop_notices::Show,
    /// Has the page, or Android, allow the notifications ([`Self::ask_to_allow_notices`]).
    #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
    allow_notices: desktop_notices::Allow,
    /// The id of the notification pressed, until its session opened ([`Self::open_pressed_notification`]).
    #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
    pressed_notification: Option<String>,
    settings: Entity<settings::SettingsView>,
    #[cfg(feature = "canary")]
    settings_modal: settings::modal::Modal,
    /// What 「モニタ」 in the settings shows, and what is told of it to gasho-hub (monitor).
    #[cfg(feature = "canary")]
    monitor: Entity<settings::monitor::MonitorView>,
    accounts: Entity<accounts::AccountsView>,
    automations: Entity<automations::AutomationsView>,
    reactions: reactions::Reactions,
    chat_text_size: u16,
    notify: config::Notify,
    /// 「Ctrl+Enter で送信する」 as chosen in 「一般」: used only where the trial feature ctrl-enter-send is Gasho's
    /// ([`gasho_gpui::trial::CTRL_ENTER_SEND`]).
    ctrl_enter_send: bool,
    /// The header over a session as an island, and whether it is one (header-island).
    #[cfg(feature = "canary")]
    island: session_header::Island,
    /// 合掌モード, and the easter egg that switches it (gassho-mode).
    #[cfg(feature = "canary")]
    gassho: gassho::Gassho,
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
        #[cfg(feature = "canary")]
        g2rusl::remember(saved.as_ref().map_or(&[], |c| &c.sent_cards));
        // The theme in use when the app was left, from the first frame on (gasho-web's index.html).
        theme::set(&trial::theme_at_start(saved.as_ref()));
        #[cfg(feature = "canary")]
        let picked_theme = settings::themes::picked(saved.as_ref());
        #[cfg(feature = "canary")]
        let island = session_header::Island::new(settings::island::chosen(saved.as_ref()), cx);
        #[cfg(feature = "canary")]
        let gassho = gassho::Gassho::new(saved.as_ref());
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
        // Its font is the language's.
        fonts::set_in(i18n::in_use().tag);
        theme::set_egpui_theme(cx);
        // Why there is no path is said on the screens: in their language.
        let path = path.or_else(|_| config::path().map_err(|e| e.to_string()));
        #[cfg(feature = "canary")]
        let language = settings::language::Picker::new(saved.as_ref(), os_language, cx);
        let settings = settings::Settings::opened(saved.as_ref().map_or(&[], |c| &c.settings_open));
        let home_tiles = home::TileOrder::new(saved.as_ref().map_or(&[], |c| &c.home_tile_order), cx);
        let tab_sort = session_tabs::TabSort::new(saved.as_ref().map(|c| c.tab_order.clone()).unwrap_or_default());
        let tabs_view = {
            let root = cx.weak_entity();
            cx.new(|_| SessionTabsView::new(root, tab_sort))
        };
        let transcript_view = {
            let root = cx.weak_entity();
            cx.new(|_| TranscriptView::new(root))
        };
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
        ];
        let composer = {
            let root = cx.weak_entity();
            cx.new(|cx| ComposerView::new(root, composer::PROMPT_PLACEHOLDER, cx))
        };
        let message = composer.read(cx).input.clone();
        let pages_view = {
            let root = cx.weak_entity();
            cx.new(|cx| SessionPagesView::new(root, Placeholder::Text("app-filter-conversations"), cx))
        };
        let query = pages_view.read(cx).query.clone();
        let code = auth::code_input(window, cx);
        for (index, input) in inputs
            .iter()
            .enumerate()
            .chain([(PAGE_QUERY, &query), (INPUT, &message)])
        {
            cx.subscribe_in(input, window, move |this, _, event, window, cx| {
                this.input_event(index, event, window, cx)
            })
            .detach();
        }
        let home = {
            let root = cx.weak_entity();
            cx.new(|cx| home::HomeView::new(root, home_tiles, cx))
        };
        let dock = {
            let root = cx.weak_entity();
            cx.new(|cx| dock_panel::DockView::new(root, &panel_flags, cx))
        };
        let overlay = {
            let root = cx.weak_entity();
            cx.new(|cx| OverlayHost::new(root, cx))
        };
        for index in OVERLAY_FIELDS {
            let input = overlay.read(cx).fields[index].clone();
            cx.subscribe_in(&input, window, move |this, _, event, window, cx| {
                this.input_event(index, event, window, cx)
            })
            .detach();
        }
        let launch = LaunchForms::new(cx);
        for form in [&launch.home, &launch.dialog] {
            for index in LAUNCH_FIELDS {
                let input = form.read(cx).fields[index].clone();
                cx.subscribe_in(&input, window, move |this, _, event, window, cx| {
                    this.input_event(index, event, window, cx)
                })
                .detach();
            }
        }
        let just_chat = {
            let root = cx.weak_entity();
            cx.new(|cx| just_chat::JustChatView::new(root, cx))
        };
        {
            let name = just_chat.read(cx).name.clone();
            cx.subscribe_in(&name, window, |this, _, event, window, cx| {
                this.chat_name_event(event, window, cx)
            })
            .detach();
        }
        let devices = {
            let root = cx.weak_entity();
            cx.new(|cx| devices::DevicesView::new(root, cx))
        };
        let automations = {
            let root = cx.weak_entity();
            cx.new(|cx| automations::AutomationsView::new(root, cx))
        };
        let plugins = {
            let root = cx.weak_entity();
            cx.new(|cx| plugins::PluginsView::new(root, cx))
        };
        let accounts = {
            let root = cx.weak_entity();
            cx.new(|cx| accounts::AccountsView::new(root, cx))
        };
        let settings = {
            let root = cx.weak_entity();
            cx.new(|cx| settings::SettingsView::new(root, settings, cx))
        };
        for field in settings::SettingsField::ALL {
            let input = settings.read(cx).fields[field].clone();
            cx.subscribe_in(&input, window, move |this, _, event, window, cx| {
                this.settings_field_event(field, event, window, cx)
            })
            .detach();
        }
        for field in dialogs::AddField::ALL {
            let input = accounts.read(cx).add[field].clone();
            cx.subscribe_in(&input, window, move |this, _, event, window, cx| {
                this.account_add_event(field, event, window, cx)
            })
            .detach();
        }
        let device_name = devices.read(cx).name.clone();
        cx.subscribe_in(&device_name, window, |this, _, event, window, cx| {
            this.device_name_event(event, window, cx)
        })
        .detach();
        // gasho-web's `onBlur={commit}`: a heading's name is kept once its field is left.
        let heading_title = settings.read(cx).fields[settings::SettingsField::HeadingTitle]
            .read(cx)
            .focus_handle(cx);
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
        let (connection, step) = connection::Connection::start();
        let mut root = Self {
            agent: hub::agent(),
            #[cfg(not(target_family = "wasm"))]
            download_agent: hub::download_agent(),
            path,
            screen: Screen::Connecting,
            inputs,
            code: Some(code),
            focus: cx.focus_handle(),
            esc_is_back: cfg!(target_os = "android"),
            composer,
            #[cfg(test)]
            plus_for_test: Vec::new(),
            sidebar: SidebarState::restore(&kept),
            lists: RefCell::new(None),
            sidebar_view: {
                let root = cx.weak_entity();
                cx.new(|_| SidebarView::new(root, &config::Sidebar::default()))
            },
            overlay,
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
            connection,
            usage_tick: None,
            starting_tick: None,
            next_request: 0,
            terminal_controller: cx.new(|_| TerminalController::default()),
            file_reads: FileReads::default(),
            next_file_op: 0,
            images: vec![],
            header,
            popover: None,
            dismissed: None,
            written_on: None,
            pending_inputs: HashMap::new(),
            resends: HashMap::new(),
            outside_dismissed,
            outside_notices: HashMap::new(),
            menu: None,
            menu_opener: None,
            menu_keys: false,
            panel: SidePanel::None,
            dock,
            panel_width,
            background_open,
            panel_edge: resize_edge::Edge::default(),
            edge_focus: resize_edge::EdgeFocus::new(cx),
            auth_stops: tab_stops::Stops::default(),
            banner_stops: tab_stops::Stops::default(),
            replace_moves: false,
            home,
            launch,
            just_chat,
            drawn_page: None,
            tabs_view,
            transcript_view,
            pages_view,
            devices,
            together: trial::Together::default(),
            setup: trial::ServerSetup::default(),
            plugins,
            app_badge: AppBadge::default(),
            desktop: desktop_notices::os(cx),
            #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
            allow_notices: desktop_notices::page(),
            #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
            pressed_notification: None,
            settings,
            #[cfg(feature = "canary")]
            settings_modal: settings::modal::Modal::default(),
            #[cfg(feature = "canary")]
            monitor: settings::monitor::view(cx),
            accounts,
            automations,
            reactions,
            chat_text_size,
            notify,
            ctrl_enter_send,
            #[cfg(feature = "canary")]
            island,
            #[cfg(feature = "canary")]
            gassho,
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
            root.read_recent_pages(cx);
            root.browser(cx)
                .update(cx, |browser, _| browser.posts_at_once(panel_flags.browser_post_now));
        }
        root.restore_sidebar(kept, cx);
        #[cfg(target_family = "wasm")]
        on_web::follow(cx);
        #[cfg(any(target_family = "wasm", target_os = "android"))]
        desktop_notices::follow_pressed(cx);
        root.take_step(step, cx);
        root.watch_updates(cx);
        root
    }

    /// Takes back how the sidebar was left (`gpui.json`'s `sidebar`): its own state, and the sessions and the worktree
    /// open last.
    fn restore_sidebar(&mut self, kept: config::Sidebar, cx: &mut Context<Self>) {
        self.kept_sidebar = Some(kept.clone());
        self.sidebar = SidebarState::restore(&kept);
        self.sidebar_view.as_mut(cx).restore(&kept);
        self.last_opened = kept.last_opened.into_iter().collect();
        self.selected = kept.selected;
        self.selected_tab = kept.selected_tab.filter(|_| trial::PLUGIN_TABS);
    }

    /// The field `index` in use: of those of a launch form, the open one's, else the dialog's.
    fn field<'a>(&'a self, index: usize, cx: &'a App) -> &'a Entity<TextInput> {
        if OVERLAY_FIELDS.contains(&index) {
            return &self.overlay.read(cx).fields[index];
        }
        if index == INPUT {
            return &self.composer.read(cx).input;
        }
        if index == PAGE_QUERY {
            return &self.pages_view.read(cx).query;
        }
        if !LAUNCH_FIELDS.contains(&index) {
            return &self.inputs[index];
        }
        let open = match &self.screen {
            Screen::Connected(live) => live.launch_form(cx),
            _ => None,
        };
        &open.unwrap_or(&self.launch.dialog).read(cx).fields[index]
    }

    fn value(&self, index: usize, cx: &App) -> String {
        self.field(index, cx).read(cx).text().trim().to_owned()
    }

    fn set_value(&self, index: usize, text: &str, cx: &mut Context<Self>) {
        let field = self.field(index, cx).clone();
        field.update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Whether the IME is converting in one of the fields: what it holds is not the text to send yet.
    fn composing(&self, fields: &[usize], cx: &App) -> bool {
        fields.iter().any(|&i| self.field(i, cx).read(cx).is_composing())
    }

    fn focus(&self, index: usize, cx: &App) -> FocusHandle {
        self.field(index, cx).read(cx).focus_handle(cx)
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

    /// The screen of who has just signed in, before `/ws/client` is opened.
    fn connected(&mut self, cx: &mut Context<Self>) {
        let Some(server) = self.connection.connected().map(|connected| connected.server.clone()) else {
            return;
        };
        self.written_belongs_to(&server, cx);
        let direct = gasho_gpui::direct::is_direct(&server);
        if !direct {
            self.set_value(URL, &server, cx);
        }
        self.devices_reset(cx);
        self.plugins_reset(cx);
        self.settings_reset(cx);
        self.accounts.update(cx, accounts::AccountsView::reset);
        self.just_chat.update(cx, just_chat::JustChatView::reset);
        self.launch.reset(cx);
        self.overlay.update(cx, OverlayHost::reset);
        self.message = None;
        self.screen = Screen::Connected(Box::new(Live {
            link: Link::Stopped,
            direct,
            machines: Machines::default(),
            reaction_records: reactions::Records::default(),
            senju: screens::SenjuOps::default(),
            route: Route::Home,
            ws: None,
            detail: None,
            worktree_history: History::default(),
            trail: trail::Trail::default(),
            launch: self.launch.clone(),
            overlay: self.overlay.clone(),
            launch_open: LaunchOpen::default(),
            launch_left: Vec::new(),
            #[cfg(feature = "canary")]
            handoffs_left: Vec::new(),
            #[cfg(feature = "canary")]
            trusts: Default::default(),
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
    }

    /// The fields of [`Self::inputs`] the screen shows, in Tab order. The settings' own are [`Self::settings_fields`].
    fn visible_fields(&self, cx: &App) -> &'static [usize] {
        match &self.screen {
            _ if self.palette_open(cx) => &[PALETTE],
            Screen::Pair if self.show_server => &[NAME, URL],
            Screen::Pair => &[NAME],
            Screen::Retry => &[URL],
            Screen::Connected(live) => {
                if let Some(dialog) = live.dialog(cx) {
                    return dialog.visible_fields();
                }
                // The home's form may be written in the screen behind them.
                if trial::settings_modal_open(self) && !self.dialog_open(cx) {
                    return &[];
                }
                if let Some(form) = live.launch_form(cx) {
                    return launcher::visible_fields(live, form.read(cx), cx);
                }
                if live.route == Route::JustChat {
                    // The name being changed too, unlike under an image, gives the keys to the Viewer.
                    if live.detail.as_ref().is_some_and(trial::viewing_file) {
                        return &[];
                    }
                    let input =
                        just_chat::conversation_visible(live) && live.detail.as_ref().is_some_and(|d| !d.viewing());
                    return if input { &[INPUT] } else { &[] };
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
    fn form_fields(&self, cx: &App) -> impl Iterator<Item = &Entity<TextInput>> {
        let under_none =
            !self.palette_open(cx) && !self.modal_open(cx) && !self.detail_ref().is_some_and(Detail::viewing);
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
        self.sidebar_view.read(cx).reveal_focused(window, cx);
        trial::reveal_in_plugin_views(self, window, cx);
        if let Some(stop) = self.tabs(cx).stops.focused_stop(window)
            && let Some(tabs) = stop
                .within
                .first()
                .filter(|_| matches!(live.route, Route::Session { .. }))
        {
            tab_stops::reveal_across(stop.bounds(), tabs);
        }
        if let Some(stop) = self.dock.read(cx).files.stops.focused_stop(window) {
            tab_stops::reveal(stop.bounds(), &stop.within);
        }
        let page = self.chat_stops(cx).unwrap_or(&self.automations.read(cx).page.stops);
        if let Some(stop) = page.focused_stop(window) {
            tab_stops::reveal(stop.bounds(), &stop.within);
        }
        if let Some(detail) = &live.detail {
            // Out from under the message box, which lies over the end of either, with what is said over it.
            let (scroll, covered) = if live.shown_turns().is_some() {
                (&detail.paging.scroll, px(detail::under_composer(live)))
            } else {
                (&detail.scroll, detail.composer_height + detail.offline_room.get())
            };
            self.reveal_in_conversation(detail, scroll, covered, window, cx);
        }
        if let Some(detail) = trial::beside(&live.subtasks) {
            self.reveal_in_conversation(detail, &detail.scroll, px(0.), window, cx);
        }
    }

    /// As [`Self::reveal_focused`], a control of the conversation `detail`, which `scroll` scrolls with something over its
    /// last `covered` pixels, or of what is asked in it.
    fn reveal_in_conversation(
        &self,
        detail: &Detail,
        scroll: &ScrollHandle,
        covered: Pixels,
        window: &Window,
        cx: &App,
    ) {
        let stop = (detail.stops.focused_stop(window)).or_else(|| self.marked_focused(detail, window, cx));
        if let Some(stop) = stop {
            tab_stops::reveal_above(stop.bounds(), scroll, covered);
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
            InputEvent::Nav(nav) if self.emoji_matches(cx).is_some() => self.emoji_nav(*nav, cx),
            InputEvent::Nav(nav) => self.slash_key(*nav, window, cx),
            InputEvent::History(nav) if index == INPUT => self.recall_history(*nav, cx),
            InputEvent::History(_) => {}
            InputEvent::Edited if index == INPUT => {
                self.history_edited(cx);
                self.box_rewritten(cx);
                self.back_in_box(cx);
                // Whether the card over the box has the keys goes by what is written in it.
                if matches!(&self.screen, Screen::Connected(live) if live.keyed_card().is_some()) {
                    cx.notify();
                }
            }
            InputEvent::Edited if index == SESSION_NAME => self.session_name_edited(cx),
            InputEvent::Edited if index == WORKTREE_NAME => self.worktree_name_edited(cx),
            // The glyph follows the name written.
            InputEvent::Edited if index == REACTION_NAME => self.reaction_name_edited(cx),
            InputEvent::Edited if matches!(index, NAMES_SEARCH | NAMES_REPLACE) => self.names_edited(cx),
            InputEvent::Edited if index == PAGE_QUERY => self.turn_list_shows(cx),
            // A folder typed anew: Claude Code's question for the one before goes (gasho-web's `setTrustAsk(undefined)`).
            InputEvent::Edited if index == FOLDER => self.folder_typed(cx),
            InputEvent::Edited => {}
            InputEvent::PasteImages(images) if index == INPUT => self.paste_images(images.take(), cx),
            InputEvent::PasteImages(_) => {}
            InputEvent::PastePaths(paths) if index == INPUT => self.drop_paths(paths.take(), cx),
            InputEvent::PastePaths(_) | InputEvent::Blur => {}
            InputEvent::Tab { back } => {
                if self.tab_over_screen(*back, window, cx) {
                    return;
                }
                // Through the open session's screen or the Chat page, as a browser's Tab goes through its page.
                if matches!(index, INPUT | PAGE_QUERY) && self.tab_session(*back, window, cx) {
                    return;
                }
                // From the message box, to the buttons under it (gasho-web's order).
                if index == INPUT && !*back && self.tab_into_toolbar(window, cx) {
                    return;
                }
                // Among the controls of the screens before the connection, as a browser's.
                if matches!(self.screen, Screen::Pair | Screen::Retry) {
                    self.tab_among_controls(*back, window, cx);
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

    /// Tab (Shift+Tab `back`) from a field, where what is open over the screen or beside it takes it: whether it did.
    fn tab_over_screen(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.tab_dialog(back, window, cx)
            || self.tab_held(back, window, cx)
            || trial::tab_plugin_views(self, back, window, cx)
            || trial::tab_settings_modal(self, back, window, cx)
            || (self.sidebar.drawer && trial::tab_item_tiles(self, back, window, cx))
    }

    /// Tab (Shift+Tab `back`) from a field to the control drawn after it, as a browser's.
    fn tab_among_controls(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if back {
            window.focus_prev(cx);
        } else {
            window.focus_next(cx);
        }
        focus_ring::moved_by_key(window, cx);
        self.write_heading_tabbed(window, cx);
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
                PALETTE => self.enter_palette(window, cx),
                FOLDER | LAUNCH_NAME => self.launch(cx),
                FOLDER_NAME => self.make_folder(cx),
                CLONE_REPO | CLONE_AS => self.clone_in_launcher(cx),
                WORKTREE_NAME => self.save_worktree_name(false, cx),
                FORK_NAME => self.send_fork(cx),
                SESSION_NAME => self.save_session_name(cx),
                REACTION_NAME => self.send_reaction_dialog(cx),
                NAMES_SEARCH | NAMES_REPLACE => self.rename_worktrees(cx),
                PAGE_QUERY => {
                    if self.pick_listed(cx) {
                        window.focus(&self.focus(INPUT, cx), cx);
                    }
                }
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
    fn keep_draft(&mut self, cx: &mut App) {
        let Some((key, attachments, thumbs, picks)) = self.detail_mut().map(|d| {
            (
                (d.transcript().machine.clone(), d.transcript().session_id.clone()),
                std::mem::take(&mut d.attachments),
                std::mem::take(&mut d.attachment_thumbs),
                std::mem::take(&mut d.picks),
            )
        }) else {
            return;
        };
        let text = self.message_box(cx).read(cx).text().to_owned();
        self.update_composer(cx, |composer| {
            if picks == Picks::default() {
                composer.kept_picks.remove(&key);
            } else {
                composer.kept_picks.insert(key.clone(), picks);
            }
            if text.trim().is_empty() && attachments.is_empty() {
                composer.drafts.remove(&key);
            } else {
                composer.drafts.insert(
                    key,
                    Draft {
                        text,
                        attachments,
                        thumbs,
                    },
                );
            }
        });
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
        self.see_failure(machine, session_id, cx);
        self.display_session(machine, session_id, route, cx);
    }

    fn see_failure(&mut self, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && live.machines.mark_failure_seen(machine, session_id)
        {
            self.sidebar_shows(cx);
            cx.notify();
        }
    }

    fn display_session(&mut self, machine: &str, session_id: &str, route: Route, cx: &mut Context<Self>) {
        let ordinary = matches!(route, Route::Session { .. });
        if ordinary {
            self.reactions.show_run = None;
        }
        let same = self
            .detail_ref()
            .is_some_and(|d| d.transcript().machine == machine && d.transcript().session_id == session_id);
        let mut carried = None;
        if !same {
            self.devices.update(cx, |devices, _| devices.page.leave());
            self.plugins_leave(cx);
            self.keep_draft(cx);
            #[cfg(feature = "canary")]
            self.browser_goes_with_session(cx);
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
        // The screen that comes has the focus, and not what opened the form.
        if live.leave_launcher(cx) {
            self.dialog_opener = None;
        }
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
        trial::share_code_colors(&self.dock.read(cx).files.colors, &mut opened);
        opened.background_open = self.background_open;
        opened.cwd = live.machines.session(machine, session_id).map(|(_, s)| s.cwd.clone());
        opened.reading = (live.machines.session(machine, session_id))
            .map(|(machine, session)| Reading::of(machine, session))
            .unwrap_or_default();
        if let Some(kept) = live.hidden.show(machine, session_id, Instant::now()) {
            opened.conversation = Conversation::new(kept);
        }
        #[cfg(feature = "canary")]
        live.take_back_handoff(&mut opened);
        live.detail = Some(opened);
        live.sync_watch();
        if hid {
            Self::forget_hidden_later(cx);
        }
        if !awaiting {
            live.load(Page::Latest);
            live.read_extras(USAGE_MAX_AGE_MS);
        }
        self.popover = None;
        let key = (machine.to_owned(), session_id.to_owned());
        let (draft, picks) = self.update_composer(cx, |composer| {
            (composer.drafts.remove(&key), composer.kept_picks.remove(&key))
        });
        let (draft_text, draft_attachments, draft_thumbs) = match draft {
            Some(d) => (d.text, d.attachments, d.thumbs),
            None => (String::new(), AttachmentQueue::default(), HashMap::new()),
        };
        if let Some(detail) = self.detail_mut() {
            detail.attachments = draft_attachments;
            detail.attachment_thumbs = draft_thumbs;
            detail.picks = picks.unwrap_or_default();
        }
        if let Some(panel) = carried {
            self.panel = panel;
        }
        if ordinary {
            self.remember_run(machine, session_id, cx);
        }
        self.set_value(INPUT, &draft_text, cx);
        self.sync_forms(cx);
        if ordinary && (self.select_open() || remembered) {
            self.keep_sidebar(cx);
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
        let Some(detail) = &live.detail else {
            return;
        };
        if detail.awaited().is_some() || (detail.transcript().loaded && detail.not_read(Page::Latest).is_none()) {
            return;
        }
        live.load(Page::Latest);
        cx.notify();
    }

    /// Opens a closed tool call or result, or closes an open one.
    fn toggle_fold(&mut self, key: &str, cx: &mut Context<Self>) {
        let toggle = |detail: &mut Detail| {
            let toggled = detail.toggled.make_mut();
            if !toggled.remove(key) {
                toggled.insert(key.to_owned());
            }
        };
        // On the settings, the folds are the sample conversation's.
        if trial::settings_shown(self) {
            self.update_settings(cx, |settings| settings.sample_mut().map(toggle));
            return;
        }
        self.detail_mut().map(toggle);
        self.conversation_shows(cx);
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
        self.load_older_if(
            |detail| detail.can_load_older() && detail.not_read(Page::Older).is_some(),
            cx,
        );
    }

    fn load_older_if(&mut self, ready: impl FnOnce(&Detail) -> bool, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && live.detail.as_ref().is_some_and(ready)
        {
            live.load(Page::Older);
            cx.notify();
        }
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

/// The phone's name, as the app of Android that holds this library tells it.
#[cfg(target_os = "android")]
fn default_name() -> String {
    gasho_gpui::android_host::device_name()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Android".into())
}

/// The machine's name, which gasho-web lists the device by until it is renamed.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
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
        trial::header_drawn(self);
        trial::follow_plugin_views(self, cx);
        self.release_images(cx);
        // A removal asked again opens once no dialog is open.
        self.ask_worktree_again(cx);
        let working = self.sync_working(cx);
        self.transcript_view.update(cx, |view, _| view.working = working);
        self.ask_usage_each_minute(cx);
        #[cfg(feature = "canary")]
        self.tick_send_times(cx);
        let app_update = self.updates.newer();
        if let Some(live) = self.live_mut() {
            live.app_update = app_update;
        }
        // The fields first: 「登録する」 beside each is a control of the dialog.
        self.sync_repo_fields(cx);
        self.sync_name_fields(cx);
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
        self.sync_hosted(window, cx);
        if let Some(opener) = self.closed_opener(cx) {
            self.focus_back(&opener, window, cx);
        }
        // After what gives the focus back as it closes, which the settings were opened from.
        trial::sync_settings_modal(self, window, cx);
        trial::focus_plugin_panel(self, window, cx);
        let room = self.laid_out_in(window);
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
        if self.sidebar.fit(window_width) {
            self.sidebar_view
                .update(cx, |sidebar, _| trial::close_sidebar_panel(sidebar));
            // With nothing picked, the Reactions' screen opens a conversation on a computer's window alone.
            if self.reactions_open() {
                self.sync_reactions(cx);
            }
        }
        // The list beside the アカウント button goes with it as the window narrows: the drawer has none.
        if self.sidebar.narrow && self.accounts_page(cx).open {
            self.close_accounts(cx);
        }
        self.sync_turn_sheet(cx.background_executor().now());
        if let Screen::Connected(live) = &self.screen
            && let Some(detail) = &live.detail
        {
            let conversation = matches!(live.route, Route::Session { .. }) && !self.panel_alone();
            // The Chat page does as it is drawn, which it is without the window's state too.
            if self.chat_stops(cx).is_none() {
                detail.transcript_cache.sweep(conversation);
            }
        }
        self.sync_accounts_page(cx);
        self.top_of_page(cx);
        self.prepare_account_codes(cx);
        if !self.palette_open(cx) && !self.modal_open(cx) && self.detail_ref().is_none_or(|d| !d.viewing()) {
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
                .additional_fields(cx)
                .any(|f| f.read(cx).focus_handle(cx).is_focused(window))
            && !self.panel_image_focused(window, cx)
            && !self.new_file_button_focused(window, cx)
            && !self.revise_focused(window)
            && !self.terminal_focused(window, cx)
            && !trial::panel_keeps_focus(self, window, cx)
            && !self.dialog_control_focused(window, cx)
            && !self.confirming_focused(window, cx)
            && !self.clone_palette_focused(window, cx)
            // Not once the home is left: its controls, no longer drawn, keep the focus and get no key.
            && !(matches!(&self.screen, Screen::Connected(live) if home::home_shown(live))
                && self.home.read(cx).tiles.focused(window))
            && !self.home.read(cx).notifications.focused(window, cx)
            && !self.settings_page(cx).focused(window)
            && !self.screen_control_focused(window, cx)
            && !self.undo_toast_focused(window, cx)
            && !trial::plugin_views_focused(self, window, cx)
            && !trial::update_lock_focused(self, window)
            && !trial::server_setup_shown(self)
            && !trial::setup_over_asks(self, cx)
            && !trial::gassho_open(self)
            && !trial::header_focused(self, window, cx)
            && !self.edge_focus.has(window)
            && !on_tile
            && !reply_visuals::table_searched(window)
            && !self.in_docked_panel(window, cx)
            && !trial::file_encoding_focused(self, window, cx)
            && !trial::file_text_focused(self, window, cx)
            // The list of the messages sent, the effort level's slider, the model list or the effort menu took the keys
            // from the field as it opened.
            && !(self.popover.is_some_and(Popover::takes_keys) && self.focus.is_focused(window))
            // So did a menu ([`Self::sync_menu_focus`]), as one opened by a key from the sidebar.
            && !(self.menu_keys && self.focus.is_focused(window))
            // The window has them for the card of what is asked.
            && !(card_takes_keys && self.focus.is_focused(window))
            && !self.composer.read(cx).toolbar_focus.has(window)
        {
            // gasho-web's settings put the keys in none of their fields by themselves: their search box lights as it is
            // clicked or tabbed to, and Esc leaves it.
            let settings = trial::settings_shown(self);
            let chat_name = self.chat_name_field(cx);
            let of_dialog = self
                .device_name_field(cx)
                .or(chat_name)
                .or_else(|| self.account_add_fields(cx).next().filter(|_| !settings))
                .map(|field| field.read(cx).focus_handle(cx));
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
                _ if let Some(field) = &of_dialog => window.focus(field, cx),
                Some(&first) if !settings && !(card_takes_keys && first == INPUT) => {
                    window.focus(&self.focus(first, cx), cx)
                }
                // No field: the dialog's keys come to it still.
                _ if let Some(rest) = self.dialog_rest(cx) => window.focus(&rest, cx),
                // The window's keys come here, for the shortcuts.
                _ if !self.focus.is_focused(window) => window.focus(&self.focus, cx),
                _ => {}
            }
        }
        trial::sync_update_lock(self, window, cx);
        self.sync_slash(cx);
        self.sync_placeholder(cx);
        self.clone_palette_frame(cx);
        let idle = self.task.is_none();
        // Connected, the sidebar follows its list as it is drawn.
        if !matches!(self.screen, Screen::Connected(_)) {
            self.list_gone(cx);
        }
        // Before the places the window is dragged by: on macOS they are the app's too.
        traffic_lights::lay(self, window);
        if let Screen::Connected(live) = &self.screen {
            // The row of the tabs begins these pages, at the window's top: the lists of the others' are beside it.
            let tabs_first = matches!(
                live.route,
                Route::Session { .. } | Route::Worktree { .. } | Route::PluginTab { .. }
            );
            let chat_stopped = just_chat::stopped(live).is_some();
            // What is told over the page is at the window's top in its place.
            let told_over = live.protocol.is_some() || live.list_unread || self.notice.is_some() || chat_stopped;
            traffic_lights::new_page(tabs_first, told_over);
        }
        window_controls::new_page(cx);
        if !matches!(&self.screen, Screen::Connected(live) if home::home_shown(live)) {
            self.change_home(cx, home::HomeView::not_drawn);
        }
        if !trial::settings_shown(self) {
            self.change_settings(cx, settings::Settings::not_drawn);
        }
        let page = div().id("root").relative().size_full().flex();
        if matches!(self.screen, Screen::Connected(_)) {
            self.sidebar.follow_width(window, cx);
        }
        if let Some(setup) = trial::server_setup_view(self) {
            return page.child(setup);
        }
        let not_shown = self.session_not_shown(cx);
        let Screen::Connected(live) = &self.screen else {
            return page.child(auth::render(self, &self.screen, idle, cx));
        };
        // gasho-web's `disabled={offline}`: nothing is typed in the box while the working server is offline.
        let offline = live.open_session().is_some_and(|(m, _)| !m.connected);
        if self.message_box(cx).read(cx).is_read_only() != offline {
            self.message_box(cx).update(cx, |input, _| input.set_read_only(offline));
            if offline && self.message_box(cx).read(cx).focus_handle(cx).is_focused(window) {
                window.blur(cx);
            }
        }
        // On a device used by touch, the return key breaks the line, and the button sends.
        let ctrl_enter_send = (self.ctrl_enter_send && gasho_gpui::trial::CTRL_ENTER_SEND) || touch::on();
        if self.message_box(cx).read(cx).is_ctrl_enter_send() != ctrl_enter_send {
            self.message_box(cx)
                .update(cx, |input, _| input.set_ctrl_enter_send(ctrl_enter_send));
        }
        let main_width = self.room();
        // While the window is narrow, the files or the Git graph take the conversation's place, as on gasho-web.
        let alone = self.panel_alone().then(|| self.parts.panel_alone(main_width));
        let mut dock = self
            .dock_layout(main_width, cx)
            .map(|layout| self.parts.docked(layout, main_width));
        let main = match (&live.route, &live.detail, alone) {
            // In its place also while the session is not shown: gasho-web draws the panels apart from the session.
            (Route::Session { .. }, Some(_), Some(alone)) => alone,
            // gasho-web's `SessionNotShown`, in place of the rest of the session's screen.
            (Route::Session { .. }, Some(_), _) if let Some(why) = &not_shown => {
                pages::render_session_not_shown(why, &self.tabs(cx).stops, &self.parts.root_motion, cx)
            }
            (Route::Session { .. }, Some(detail), None) => {
                let outside_banner = live.open_session().and_then(|(m, s)| {
                    let folder = s.worktree.as_ref().map_or(s.cwd.as_str(), |w| w.path.as_str());
                    self.outside_banner_for(live, &m.id, folder)
                });
                let view = detail::View {
                    header_open: self.header_open(),
                    controls_room: self.controls_room(),
                    under_tabs: dock.take_if(|_| window_controls::shown()),
                    stops: &self.tabs(cx).stops,
                    narrow: self.sidebar.narrow,
                    popover: self.popover,
                    outside_banner,
                    layer: &self.parts.root_motion,
                    panel: &self.panel,
                    tall: room.height,
                    device: self.connection.connected().map_or("", |connected| &connected.me.name),
                    #[cfg(feature = "canary")]
                    list_active: self.lit_list_row(cx),
                    #[cfg(feature = "canary")]
                    list_scroll: &self.composer.read(cx).list_keys.scroll,
                    #[cfg(feature = "canary")]
                    island: self.island.spot(),
                };
                let conversation = self.parts.conversation_and_box();
                let beside = self.dock_layout(main_width, cx).filter(|dock| !dock.overlay);
                let footer_room = footer::Room {
                    width: main_width - beside.map_or(0., |dock| dock.width),
                    at_edge: beside.is_none(),
                };
                let tabs = self.parts.tabs(session_tabs::reaction_tab::height(live));
                detail::render(live, detail, view, tabs, conversation, footer_room, cx).into_any_element()
            }
            (Route::Worktree { machine, path }, _, _) => {
                // From all of them: narrowing the sidebar leaves the page open as it is.
                let key = worktree::key(machine, path);
                let entry = live.machines.list.worktrees().iter().find(|e| e.key == key);
                let outside_banner = self.outside_banner_for(live, machine, path);
                pages::render_worktree(live, machine, entry, self.tabs(cx), &self.parts, outside_banner, cx)
                    .into_any_element()
            }
            (Route::PluginTab { machine, path, .. }, _, _) => trial::plugin_tab_page(self, live, machine, path, cx),
            (Route::Devices, _, _) => self.parts.screen(),
            (Route::Plugins, _, _) => self.parts.screen(),
            // The list of the Reactions and a conversation, in place of the 「自動処理」 screen (4rtofl/Gasho.Epic#823).
            (Route::Automations, _, _) if reactions::shown(live) => {
                reactions::render(self, live, f32::from(room.width), cx)
            }
            (Route::Automations, _, _) => self.parts.screen(),
            (Route::JustChat, _, _) => self.parts.screen(),
            #[cfg(feature = "canary")]
            (Route::Plugin(_), _, _) => trial::plugin_page(self, main_width, window, cx),
            (Route::Settings, _, _) => self.parts.screen(),
            (Route::Accounts, _, _) => self.parts.screen(),
            (Route::Home | Route::Session { .. }, _, _) => self.parts.screen(),
        };
        let chat_stopped = just_chat::stopped(live)
            .map(|text| pages::render_chat_stopped(text, self.sidebar.narrow, &self.banner_stops, cx));
        // The page of a session not shown has no row of tabs to have it under.
        let dock = match (dock, self.dock_layout(main_width, cx)) {
            (Some(dock), Some(layout)) if window_controls::shown() => Some(dock_panel::lowered(dock, layout)),
            (dock, _) => dock,
        };
        // One over the page keeps the mouse for itself.
        let beside = self.dock_layout(main_width, cx).filter(|dock| !dock.overlay);
        let main = div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .children(live.protocol.map(|mismatch| {
                pages::render_protocol(mismatch, &live.route, self.sidebar.narrow, &self.banner_stops, cx)
            }))
            .children(
                live.list_unread
                    .then(|| pages::render_list_unread(live, self.sidebar.narrow, &self.banner_stops, cx)),
            )
            .children(
                self.notice
                    .clone()
                    .map(|notice| pages::render_notice(notice, self.sidebar.narrow, &self.banner_stops, cx)),
            )
            .children(chat_stopped)
            // On macOS, beside the folded sidebar, a page with no row of tabs is under a row of the window's buttons.
            .children(traffic_lights::band())
            .when(self.sidebar.narrow && !trial::panel_has_bar(self), |b| {
                b.child(sidebar::render_top_bar(
                    matches!(live.link, Link::Online),
                    self.top_bar(live, cx),
                    &self.sidebar_view.read(cx).stops,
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
        let menu = self.menu.as_ref().map(|menu| dialogs::render_menu(live, menu, cx));
        // Before the sidebar, whose filter menu is deferred after it.
        let page = page.when(
            menu.is_some() || self.sidebar_view.read(cx).menu_open() || self.reactions.more_open,
            |b| b.child(dialogs::menu_backdrop(window, cx)),
        );
        // Beside the page, or, in a window narrower than [`sidebar::NARROW`], a drawer over it that egpui draws: the
        // viewers and the accounts, which `Shell` draws after the conversation, lie under it as they do over the page.
        // Its size is the one the window is laid out in, behind a video over the whole screen too.
        let beside = div()
            .flex_none()
            .w(room.width)
            .h(room.height)
            .flex()
            .child(self.parts.sidebar(self.sidebar.drawn_width))
            .child(main);
        page.child(beside)
            .children(menu)
            .children(trial::update_lock_panel(self, cx))
    }
}

/// Whether the work going on says how long it has been going on: what it says changes each second.
fn timed(working: Option<&Working>) -> bool {
    working.is_some_and(|work| work.started_at.is_some())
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
        Route::Home
        | Route::Devices
        | Route::Plugins
        | Route::Automations
        | Route::JustChat
        | Route::Settings
        | Route::Accounts => Some(None),
        #[cfg(feature = "canary")]
        Route::Plugin(_) => Some(None),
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
mod history_tests;
#[cfg(test)]
mod shortcut_tests;
#[cfg(all(test, target_os = "linux"))]
mod tests;
