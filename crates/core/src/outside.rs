// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Sessions started outside Gasho in the same worktree and the banner dismissal state,
//! matching gasho-web's `components/outside-sessions.tsx` and `lib/outside-dismissed.ts`.

use serde::{Deserialize, Serialize};

use crate::i18n;
use crate::state::{MachineInfo, SessionInfo};

/// Maximum number of worktrees kept in the dismissed list (`MAX = 100` on gasho-web).
pub const MAX_DISMISSED: usize = 100;

/// Sessions on `machine` in `worktree_path` that were started outside Gasho and have a live PID (`can_end` targets),
/// ordered by start time then session id.
pub fn outside_sessions<'a>(machine: &'a MachineInfo, worktree_path: &str) -> Vec<&'a SessionInfo> {
    let mut list: Vec<&SessionInfo> = machine
        .sessions
        .iter()
        .filter(|s| {
            !s.managed
                && machine.lists(s)
                && s.pid.is_some_and(|p| p > 0)
                && s.worktree.as_ref().map_or(s.cwd.as_str(), |w| w.path.as_str()) == worktree_path
        })
        .collect();
    list.sort_by(|a, b| {
        a.started_at
            .unwrap_or(0.)
            .total_cmp(&b.started_at.unwrap_or(0.))
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    list
}

/// Tracks which outside-session ids were open when a worktree's banner was dismissed.
/// While only those sessions remain open, the banner stays hidden; a newly opened outside session makes it reappear.
/// Kept in the app's file, as gasho-web keeps it in localStorage (`gasho.outsideSessions.dismissed`), the worktree
/// closed last first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OutsideDismissed {
    entries: Vec<Dismissed>,
}

/// The conversations open in a worktree, by its key, when its banner was closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Dismissed {
    worktree: String,
    sessions: Vec<String>,
}

impl OutsideDismissed {
    pub fn dismissed(&self, worktree_key: &str) -> &[String] {
        self.entries
            .iter()
            .find(|d| d.worktree == worktree_key)
            .map_or(&[], |d| d.sessions.as_slice())
    }

    pub fn is_visible(&self, worktree_key: &str, outside_ids: &[String]) -> bool {
        if outside_ids.is_empty() {
            return false;
        }
        let dismissed = self.dismissed(worktree_key);
        outside_ids.iter().any(|id| !dismissed.contains(id))
    }

    pub fn dismiss(&mut self, worktree_key: &str, outside_ids: Vec<String>) {
        self.entries.retain(|d| d.worktree != worktree_key);
        self.entries.insert(
            0,
            Dismissed {
                worktree: worktree_key.to_owned(),
                sessions: outside_ids,
            },
        );
        self.entries.truncate(MAX_DISMISSED);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Banner notice shown after `session.end` succeeds, matching gasho-web's `EndDialog`.
pub fn end_notice(ended_count: usize, warning: Option<&str>) -> String {
    let base = i18n::text_with("devices-outside-ended", [("count", i18n::plain(ended_count))]);
    match warning.map(str::trim).filter(|w| !w.is_empty()) {
        Some(w) => format!("{base} {w}"),
        None => base,
    }
}
