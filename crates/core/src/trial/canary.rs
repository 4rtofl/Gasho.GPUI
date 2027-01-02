// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`crate::trial`]: the trial features outside the screens.

use crate::i18n::{self, Language};
use crate::model::supports;
use crate::state::{ANTIGRAVITY, CODEX, GashoNotification, MachineInfo, Machines, QWEN, SessionInfo, living_parent_id};

/// orchestration (4rtofl/Gasho.Epic#1941): the tabs of a worktree leave out the subtasks beside their orchestrator, whose
/// conversation shows them. The tabs of those at work (4rtofl/Gasho.Epic#2083) and of one open over the whole window
/// (4rtofl/Gasho.Epic#2072) go right after its orchestrator's.
pub use super::orchestration::subtasks::{in_tabs, orchestrator_beside};

/// …and an orchestrator's conversation asks whether to trust the folder of a subtask (4rtofl/Gasho.Epic#2185), which
/// gasho-daemon has wait for the answer only while an app says so.
pub const FEATURES: &[&str] = &["machine.sessions", "session.trustFolder"];

/// chat-attachments (4rtofl/Gasho.Epic#1002): a chat's box (Just Chat) attaches files as a session's does
/// ([`crate::attachment::allows_attachments`]).
pub const CHAT_ATTACHMENTS: bool = true;

/// reply-data-table (4rtofl/Gasho.Epic#851): sessions are started asking gasho-daemon to have tables written as
/// `gasho-ui` `data-table` blocks (`session.launch`'s `tables`), on a working server whose gasho-daemon says it takes
/// it ([`MachineInfo::can_launch_tables`]): an older one refuses a launch that asks for it.
pub fn asks_for_tables(machine: Option<&MachineInfo>) -> bool {
    machine.is_some_and(|machine| machine.can_launch_tables)
}

/// g2rusl (4rtofl/Gasho.Epic#1460): sessions are started asking gasho-daemon to tell the agent of the cards it can place
/// in a reply (`session.launch`'s `g2rusl`), on a working server whose gasho-daemon says it takes it
/// ([`MachineInfo::can_launch_g2rusl`]). A reply's cards are drawn in place of their tickets (`src/ui/g2rusl.rs`).
pub fn asks_for_g2rusl(machine: Option<&MachineInfo>) -> bool {
    machine.is_some_and(|machine| machine.can_launch_g2rusl)
}

/// gassho-mode (4rtofl/Gasho.Epic#2263): what an input and a launch tell `agent` of 合掌モード (`gasshoMode`), which is `on` or
/// not. An agent that takes it is told that it is off too, for a session told before that it is on. None is said where the
/// working server or the agent does not take it: gasho-hub refuses the whole message then.
pub fn gassho_mode(machine: Option<&MachineInfo>, agent: &str, on: bool) -> Option<bool> {
    const TAKES: &str = "gasshoMode";
    let machine = machine?;
    let operations = machine.agents.get(agent)?.operations.as_ref()?;
    (supports(&machine.features, TAKES) && operations.iter().any(|o| o == TAKES)).then_some(on)
}

/// worker-notices (4rtofl/Gasho.Epic#2278): whether `notification` is one the desktop leaves out while the workers are
/// muted ([`crate::config::Notify::workers_muted`]): that a session another one started ended its turn or waits for
/// input. One that started a session in the list itself is an orchestrator, and no worker.
pub fn can_be_muted(machines: &Machines, notification: &GashoNotification) -> bool {
    matches!(notification.kind.as_str(), "done" | "idle")
        && machines
            .session_told_of(notification)
            .is_some_and(|(machine, session)| {
                let started = |s: &SessionInfo| living_parent_id(machine, s) == Some(session.session_id.as_str());
                session.launched_by.is_some() && !machine.sessions.iter().any(started)
            })
}

/// …and a reply's `data-table` block is a figure ([`crate::reply_visual::read_block`]).
pub const DATA_TABLES: bool = true;

/// qwen-code (4rtofl/Gasho.Epic#826): the agents besides Claude Code the screen shows, Qwen Code among them…
pub const OTHER_AGENTS: [&str; 3] = [CODEX, ANTIGRAVITY, QWEN];

/// …and every agent a working server tells of is offered.
pub fn offers_agent(_agent: &str) -> bool {
    true
}

/// sidebar-items (4rtofl/Gasho.Epic#768): the sidebar's items in the order set, the same for every client, and some of
/// them in 「その他のツール」 ([`crate::sidebar_items`]).
pub const SIDEBAR_ITEMS: bool = true;

/// unified-accounts (4rtofl/Gasho.Epic#777): the accounts of a working server in one list, added from its 「＋」, with
/// Antigravity's mark in its colors.
pub const UNIFIED_ACCOUNTS: bool = true;

/// prompt-tools (4rtofl/Gasho.Epic#780): a button of the tools by the effort level switches Ultracode and Fast.
pub const PROMPT_TOOLS: bool = true;

/// worktree-remove-background (4rtofl/Gasho.Epic#804): the dialogs removing worktrees close once pressed, each working
/// server removes one at a time, and the row says 「削除中」 until gasho-daemon answers.
pub const WORKTREE_REMOVE_BACKGROUND: bool = true;

/// session-tab-pin (4rtofl/Gasho.Epic#800): a tab's menu pins it, and the pinned tabs come first, with their status and
/// agent only, where gasho-daemon pins them ([`crate::state::MachineInfo::can_pin_sessions`]).
pub const SESSION_TAB_PIN: bool = true;

/// senju (4rtofl/Gasho.Epic#782): the screens of Senjus, where gasho-hub tells of them: the questions of a session's
/// screen tools, its grants on its card, and each Senju on the 端末 screen with its policy.
pub const SENJU: bool = true;

/// integrated-browser (4rtofl/Gasho.Epic#1554): sessions are started with the tools of their browser (`session.launch`'s
/// `browser`), on a working server whose gasho-daemon says it takes it ([`MachineInfo::can_launch_browser`])…
pub fn asks_for_browser(machine: Option<&MachineInfo>) -> bool {
    machine.is_some_and(|machine| machine.can_launch_browser)
}

/// …and the question about a site such a tool is to open has a card of its own.
pub const INTEGRATED_BROWSER: bool = true;

/// reactions (4rtofl/Gasho.Epic#823): the automations as Reactions, each with its conversation, where gasho-daemon
/// keeps them ([`crate::state::MachineInfo::can_reactions`]).
pub const REACTIONS: bool = true;

/// ctrl-enter-send (4rtofl/Gasho.Epic#1035): the settings' 「一般」 and its 「Ctrl+Enter で送信する」: on there, the message
/// box puts in a line break with Enter and sends with Ctrl+Enter (⌘+Enter).
pub const CTRL_ENTER_SEND: bool = true;

/// touch (4rtofl/Gasho.Epic#1662): on a device used by touch, the screens lie in what is seen of the window, a long
/// press opens what a right click opens, and the keyboard comes as a field is touched.
pub const TOUCH: bool = true;

/// cvp-model-label (4rtofl/Gasho.Epic#1069): 「CVP」 after the model of a session in the Cyber Verification Program
/// (an Opus, a Sonnet or a Mythos), and in the row of an account of Claude Code in it in the one list of accounts.
pub const CVP_MODEL_LABEL: bool = true;

/// model-catalog (4rtofl/Gasho.Epic#1159): the message box's model list and the settings' default model are made from
/// all the models Claude Code offers an account ([`crate::state::MachineInfo::model_catalog`], an account's
/// [`crate::state::AgentAccount::model_catalog`]), the other models in 「その他のモデル」, and a model is sent by its
/// `value`. Where no list came, the five aliases as before.
pub const MODEL_CATALOG: bool = true;

/// github-ref-cards (4rtofl/Gasho.Epic#1156): the numbers of GitHub's issues and pull requests in an agent's reply are
/// links, and the pointer resting on one opens its card, where gasho-daemon reads GitHub
/// ([`crate::state::MachineInfo::can_read_github_refs`], [`crate::github_refs::cards_for`]).
pub const GITHUB_REF_CARDS: bool = true;

/// more-images (4rtofl/Gasho.Epic#1272): the files shown as images besides those of [`crate::image_view`], by their
/// extension, in the file panel, sent by Claude and attached by the user.
pub const MORE_IMAGES: [&str; 5] = ["ico", "tif", "tiff", "heic", "heif"];

/// display-language (4rtofl/Gasho.Epic#1286, 4rtofl/Gasho.Epic#1310, 4rtofl/Gasho.Epic#1291): the languages the screens can be in, picked in
/// 設定 › 表示, in the order of their own names, the Latin letters first. The web has all but [`NOT_ON_WEB`].
pub static LANGUAGES: [&Language; OFFERED] = [
    &i18n::INDONESIAN,
    &i18n::MALAY,
    &i18n::CZECH,
    &i18n::DANISH,
    &i18n::GERMAN,
    &i18n::ENGLISH,
    &i18n::SPANISH,
    &i18n::FRENCH,
    &i18n::ITALIAN,
    &i18n::HUNGARIAN,
    &i18n::DUTCH,
    &i18n::NORWEGIAN,
    &i18n::POLISH,
    &i18n::BRAZILIAN_PORTUGUESE,
    &i18n::EUROPEAN_PORTUGUESE,
    &i18n::ROMANIAN,
    &i18n::FINNISH,
    &i18n::SWEDISH,
    &i18n::VIETNAMESE,
    &i18n::TOKI_PONA,
    &i18n::TURKISH,
    &i18n::GREEK,
    &i18n::RUSSIAN,
    &i18n::UKRAINIAN,
    &i18n::HEBREW,
    &i18n::ARABIC,
    #[cfg(not(target_family = "wasm"))]
    &i18n::HINDI,
    #[cfg(not(target_family = "wasm"))]
    &i18n::BENGALI,
    #[cfg(not(target_family = "wasm"))]
    &i18n::THAI,
    &i18n::KOREAN,
    &i18n::JAPANESE,
    &i18n::SIMPLIFIED_CHINESE,
    &i18n::TRADITIONAL_CHINESE,
];

/// …and the tags of those the web does not offer: the app's fonts have none of their letters, and there it cannot draw
/// with the OS's (`ui/fonts.rs`).
pub const NOT_ON_WEB: [&str; 3] = ["hi", "bn", "th"];

const OFFERED: usize = if cfg!(target_family = "wasm") {
    33 - NOT_ON_WEB.len()
} else {
    33
};

/// session-stopped-reaction (4rtofl/Gasho.Epic#1251): what is said of an automation that starts when a session stopped
/// ([`crate::automation::AutomationTrigger::Session`]): how it stops, the id of its text…
pub fn stopped_trigger(state: Option<&str>) -> &'static str {
    match state {
        Some("question") => "reactions-when-stopped-question",
        Some("ended") => "reactions-when-stopped-ended",
        None => "reactions-when-stopped-either",
        Some(_) => "reactions-when-stopped",
    }
}

/// …the sessions it is of, and the words looked for in what they said last…
pub fn stopped_conditions(folder: &str, state: Option<&str>, body: Option<&str>) -> Vec<String> {
    let said = match state {
        Some("question") => "reactions-if-question",
        Some("ended") => "reactions-if-last-reply",
        _ => "reactions-if-question-or-reply",
    };
    std::iter::once(i18n::text_with("reactions-if-session-in", [("folder", folder.into())]))
        .chain(body.map(|body| i18n::text_with(said, [("body", body.into())])))
        .collect()
}

/// …where it starts its session, the id of its text too…
pub const STOPPED_FOLDER: &str = "reactions-folder-of-stopped";

/// …and, of a run, how a session stopped and which: 「セッションの質問 #241 直す」.
pub fn stopped_event(state: Option<&str>, name: Option<&str>) -> Option<String> {
    let what = i18n::text(match state {
        Some("question") => "reactions-event-question",
        Some("ended") => "reactions-event-turn-ended",
        _ => "reactions-event-stopped",
    });
    Some(match name.filter(|name| !name.is_empty()) {
        Some(name) => i18n::text_with("reactions-event", [("kind", what.into()), ("what", name.into())]),
        None => what.into(),
    })
}

/// devices-in-settings (4rtofl/Gasho.GPUI#1268): what 「端末」 says in the place of the shared text `id`. It calls the
/// Gasho server 「中継サーバー」 and a working server 「マシン」, as the setup does; the shared texts are Gasho's too.
pub fn devices_text(id: &'static str) -> &'static str {
    match id {
        "common-gasho-server" => "setup-relay",
        "devices-agy-needs-hub" => "machines-agy-needs-relay",
        "devices-db-failed" => "machines-db-failed",
        "devices-db-failing" => "machines-db-failing",
        "devices-does-not-check" => "machines-does-not-check",
        "devices-lost-hub" => "machines-lost-relay",
        "devices-lost-hub-note" => "machines-lost-relay-note",
        "devices-lost-machine-note" => "machines-lost-note",
        "devices-machine-count" => "machines-count",
        "devices-machine-restart" => "machines-restart-note",
        "devices-offline" => "machines-offline",
        "devices-revert-hub-title" => "machines-revert-relay-title",
        "devices-update-hub-title" => "machines-update-relay-title",
        id => id,
    }
}
