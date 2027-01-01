// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「回答を簡略化」 (g2rusl, 4rtofl/Gasho.Epic#1460), Gasho Canary's: a switch in the menu of the message box's
//! tools, the first under the line, where Gasho's own are ([`super::agent_tools`]). While it is on, gasho-daemon tells
//! the agent to put no cards in its replies and to write them shorter. It is the session's own: it goes on until it is
//! switched off, and a new session begins without it.

use gasho_gpui::state::{MachineInfo, SessionInfo};

use super::pickers::Switch;

/// The operation of an agent ([`gasho_gpui::state::AgentInfo::operations`]) whose sessions take `session.input`'s
/// `simplify`.
const OPERATION: &str = "simplify";

/// The switch of `session`, with what is `picked` for its next message: none where gasho-daemon does not say that its
/// agent takes it. One that does not tell what its agents do is older than it.
pub(super) fn switch(machine: &MachineInfo, session: &SessionInfo, picked: Option<bool>) -> Option<Switch> {
    let operations = machine.agents.get(session.agent())?.operations.as_ref()?;
    operations.iter().any(|o| o == OPERATION).then(|| Switch {
        value: picked.unwrap_or(session.simplify),
        current: session.simplify,
    })
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests;
