// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`crate::trial`]: none of the trial features.

use crate::i18n::{JAPANESE, Language};
use crate::state::{ANTIGRAVITY, CODEX, GashoNotification, MachineInfo, Machines, QWEN, SessionInfo};

/// The tabs of a worktree have each session in it, whatever started it (no orchestration).
pub fn in_tabs(_machine: &MachineInfo, _session: &SessionInfo) -> bool {
    true
}

/// …and none goes right after another's.
pub fn orchestrator_beside<'a>(_machine: &'a MachineInfo, _session: &SessionInfo) -> Option<&'a SessionInfo> {
    None
}

/// …nor does any conversation ask whether to trust a folder: a subtask given in one not trusted fails.
pub const FEATURES: &[&str] = &["machine.sessions"];

/// A chat's box (Just Chat) takes no files: a session's alone does ([`crate::attachment::allows_attachments`]).
pub const CHAT_ATTACHMENTS: bool = false;

/// Sessions are started without asking gasho-daemon to have tables written as `gasho-ui` `data-table` blocks
/// (`session.launch`'s `tables`), whatever the working server takes.
pub fn asks_for_tables(_machine: Option<&MachineInfo>) -> bool {
    false
}

/// Sessions are started without asking gasho-daemon to tell the agent of the cards of a reply (`session.launch`'s
/// `g2rusl`), whatever the working server takes: a ticket in a reply stays a line of it.
pub fn asks_for_g2rusl(_machine: Option<&MachineInfo>) -> bool {
    false
}

/// No agent is told of 合掌モード (`gasshoMode`), whatever it takes, and whatever Gasho Canary left in the settings.
pub fn gassho_mode(_machine: Option<&MachineInfo>, _agent: &str, _on: bool) -> Option<bool> {
    None
}

/// No notification is left out for the session it is of, whatever Gasho Canary left in the settings (no
/// worker-notices).
pub fn can_be_muted(_machines: &Machines, _notification: &GashoNotification) -> bool {
    false
}

/// A reply's `data-table` block is not a figure ([`crate::reply_visual::read_block`]).
pub const DATA_TABLES: bool = false;

/// The agents besides Claude Code the screen shows: not Qwen Code (qwen-code), which gasho-daemon tells of whenever it
/// finds it.
pub const OTHER_AGENTS: [&str; 2] = [CODEX, ANTIGRAVITY];

/// Whether the agent `agent` a working server tells of is offered: not Qwen Code.
pub fn offers_agent(agent: &str) -> bool {
    agent != QWEN
}

/// sidebar-items: the sidebar's items stay in their first order, none hidden in 「その他のツール」.
pub const SIDEBAR_ITEMS: bool = false;

/// unified-accounts: the accounts are listed by agent, each with its own login.
pub const UNIFIED_ACCOUNTS: bool = false;

/// prompt-tools: Ultracode is in the effort menu, and the message box has no button of the tools nor Fast.
pub const PROMPT_TOOLS: bool = false;

/// worktree-remove-background: a dialog removing worktrees stays open until gasho-daemon answers.
pub const WORKTREE_REMOVE_BACKGROUND: bool = false;

/// session-tab-pin: no tab shows pinned, and a tab's menu does not pin it.
pub const SESSION_TAB_PIN: bool = false;

/// senju: none of the screens of Senjus is shown, and a question of a screen tool is shown as any other permission.
pub const SENJU: bool = false;

/// integrated-browser: sessions are started without the tools of their browser (`session.launch`'s `browser`), whatever
/// the working server takes…
pub fn asks_for_browser(_machine: Option<&MachineInfo>) -> bool {
    false
}

/// …and the question about a site such a tool is to open is shown as any other permission.
pub const INTEGRATED_BROWSER: bool = false;

/// reactions: the automations are shown as 「自動処理」.
pub const REACTIONS: bool = false;

/// ctrl-enter-send: neither the settings' 「一般」 nor the choice saved is seen, and Enter sends.
pub const CTRL_ENTER_SEND: bool = false;

/// touch: a device used by touch is drawn and pressed as any other.
pub const TOUCH: bool = false;

/// cvp-model-label: no 「CVP」 after a model, nor in an account's row.
pub const CVP_MODEL_LABEL: bool = false;

/// model-catalog: the message box's model list and the settings' default model are the five aliases.
pub const MODEL_CATALOG: bool = false;

/// more-images: no file is shown as an image besides those of [`crate::image_view`].
pub const MORE_IMAGES: [&str; 0] = [];

/// github-ref-cards:the numbers in a reply are not read: `#123` is text, and an address the link it was.
pub const GITHUB_REF_CARDS: bool = false;

/// display-language: the screens are in Japanese, whatever the OS's language and the one saved.
pub static LANGUAGES: [&Language; 1] = [&JAPANESE];

/// …and Gasho is not built for the web.
pub const NOT_ON_WEB: [&str; 0] = [];

/// session-stopped-reaction: an automation that starts when a session stopped is one of an event not known (the id of
/// the text that says so)…
pub fn stopped_trigger(_state: Option<&str>) -> &'static str {
    "reactions-when-unknown"
}

/// …with no conditions said…
pub fn stopped_conditions(_folder: &str, _state: Option<&str>, _body: Option<&str>) -> Vec<String> {
    Vec::new()
}

/// …its folder said as that of any other…
pub const STOPPED_FOLDER: &str = "reactions-worktree-of-pr";

/// …and a run of it has no words of its own: its event is written as gasho-daemon told it.
pub fn stopped_event(_state: Option<&str>, _name: Option<&str>) -> Option<String> {
    None
}

/// devices-in-settings: 「端末」 calls the Gasho server and the working servers as the rest of the screens do.
pub fn devices_text(id: &'static str) -> &'static str {
    id
}
