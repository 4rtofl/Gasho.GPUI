//! Per-session sent-prompt history with ↑/↓ recall and draft restoration,
//! matching gasho-web's `ui/prompt-input.tsx`.

/// Maximum number of sent messages kept per session (`slice(0, 30)` on gasho-web).
pub const MAX_HISTORY: usize = 30;

/// Sent messages of one session (newest first) and the current ↑/↓ recall position.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PromptHistory {
    entries: Vec<String>,
    cursor: Option<usize>,
    unsent: String,
}

impl PromptHistory {
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn is_browsing(&self) -> bool {
        self.cursor.is_some()
    }

    /// Records a sent message at the front, deduplicating earlier identical entries and capping at [`MAX_HISTORY`].
    pub fn push(&mut self, text: &str) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        self.entries.retain(|e| e != trimmed);
        self.entries.insert(0, trimmed.to_owned());
        self.entries.truncate(MAX_HISTORY);
        self.cursor = None;
        self.unsent.clear();
    }

    /// Moves one step older in history, saving `current` as the unsent draft when starting from the live input.
    /// Returns the recalled text if the input should be replaced.
    pub fn recall_up(&mut self, current: &str) -> Option<&str> {
        if self.entries.is_empty() {
            return None;
        }
        let next = match self.cursor {
            None => {
                self.unsent = current.to_owned();
                0
            }
            Some(i) => (i + 1).min(self.entries.len() - 1),
        };
        if self.cursor == Some(next) && current == self.entries[next] {
            return None;
        }
        self.cursor = Some(next);
        Some(&self.entries[next])
    }

    /// Moves one step newer in history, restoring the saved draft once moving past the newest entry.
    /// Returns `None` when not currently browsing history.
    pub fn recall_down(&mut self) -> Option<&str> {
        let i = self.cursor?;
        if i == 0 {
            self.cursor = None;
            Some(&self.unsent)
        } else {
            self.cursor = Some(i - 1);
            Some(&self.entries[i - 1])
        }
    }

    /// Exits history browsing when the user edits the text directly or completes a slash command.
    pub fn on_edit(&mut self) {
        self.cursor = None;
    }
}
