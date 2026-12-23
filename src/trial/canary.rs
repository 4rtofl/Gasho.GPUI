// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`crate::trial`]: the trial features outside the screens.

use crate::plugin::PluginInfo;
use crate::state::{ANTIGRAVITY, CODEX, MachineInfo, QWEN};

/// chat-attachments (4rtofl/Gasho.Epic#1002): a chat's box (Just Chat) attaches files as a session's does
/// ([`crate::attachment::allows_attachments`]).
pub const CHAT_ATTACHMENTS: bool = true;

/// reply-data-table (4rtofl/Gasho.Epic#851): sessions are started asking gasho-daemon to have tables written as
/// `gasho-ui` `data-table` blocks (`session.launch`'s `tables`), on a working server whose gasho-daemon says it takes
/// it ([`MachineInfo::can_launch_tables`]): an older one refuses a launch that asks for it.
pub fn asks_for_tables(machine: Option<&MachineInfo>) -> bool {
    machine.is_some_and(|machine| machine.can_launch_tables)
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

/// cvp-model-label (4rtofl/Gasho.Epic#1069): 「CVP」 after the model of a session in the Cyber Verification Program
/// (an Opus, a Sonnet or a Mythos), and an account of Claude Code set as in it from its 「…」 in the one list of accounts.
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

/// wasm-plugins (4rtofl/Gasho.Epic#1177): the views of plugins of plugin API 2, drawn from their trees (for now, the
/// bubble of a reply's text picked), and their app parts run in this app ([`crate::app_part`], [`crate::plugin_views`]),
/// are Gasho Canary's modules alone. `gasho-gpui wasm-check <app.wasm>` runs a component as an app part, with no window, and says as JSON what it
/// drew ([`crate::app_part::check_main`]): CI checks with it that the signed build of macOS runs the code wasmtime
/// compiles. The code to exit with, when `args` are that command's; none, when the app is to start.
pub fn wasm_check(args: &[String]) -> Option<i32> {
    if args.get(1).map(String::as_str) != Some("wasm-check") {
        return None;
    }
    let Some(file) = args.get(2) else {
        eprintln!("usage: gasho-gpui wasm-check <app.wasm>");
        return Some(2);
    };
    match crate::app_part::check_main(file) {
        Ok(drawn) => {
            println!("{drawn}");
            Some(0)
        }
        Err(why) => {
            eprintln!("wasm-check: {why}");
            Some(1)
        }
    }
}

/// wasm-plugins: whether this app draws views of `info`'s parts of plugin API 2: it is enabled and adds one to a place
/// this app draws in ([`crate::plugin_views::PLACES`]). Its card then does not say that what it adds to the screens
/// does not run here ([`crate::plugin::WEB_PART_NOTE`]).
pub fn draws_plugin_views(info: &PluginInfo) -> bool {
    crate::plugin_views::PLACES
        .iter()
        .any(|(place, _, _)| !crate::plugin_views::contributed(std::slice::from_ref(info), place, true).is_empty())
}
