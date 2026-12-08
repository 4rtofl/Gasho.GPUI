//! Messages sent from here that the conversation does not show yet, as gasho-web's `lib/pending.ts` tells when it does.

use crate::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};

/// The first characters of a message, spaces aside, that its entry in the conversation must hold.
const HEAD: usize = 24;

fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn entry_text(entry: &TranscriptEntry) -> String {
    entry
        .blocks
        .iter()
        .map(|b| match b {
            TranscriptBlock::Text { text } => squeeze(text),
            _ => String::new(),
        })
        .collect()
}

/// Whether the conversation shows the message `text`: an entry recorded after the `after` entries it had when the
/// message was sent, that holds its first characters. Claude Code drops the "!" of a shell command (it records the
/// command inside tags), and records a slash command as a note that starts with it. An entry of tool results alone has
/// no text, and is never the message. `start` is the index of `entries[0]` in the whole conversation.
pub fn recorded(text: &str, after: u64, entries: &[TranscriptEntry], start: u64) -> bool {
    recorded_with_files(text, false, after, entries, start)
}

/// Like [`recorded`], also matching a files-only message (`has_files = true`, empty `text`) against the
/// `/gasho/attachments/` path gasho-daemon writes into the user's entry.
pub fn recorded_with_files(text: &str, has_files: bool, after: u64, entries: &[TranscriptEntry], start: u64) -> bool {
    let trimmed = text.trim_start();
    let head: String = squeeze(trimmed.strip_prefix('!').unwrap_or(trimmed))
        .chars()
        .take(HEAD)
        .collect();
    if head.is_empty() && !has_files {
        return false;
    }
    let command = trimmed.starts_with('/');
    let from = after.saturating_sub(start) as usize;
    entries.iter().skip(from).filter(|e| !e.is_sidechain).any(|e| {
        let found = entry_text(e);
        match e.role {
            TranscriptRole::User => {
                if head.is_empty() {
                    found.contains("/gasho/attachments/")
                } else {
                    found.contains(&head)
                }
            }
            TranscriptRole::System => command && !head.is_empty() && found.starts_with(&head),
            _ => false,
        }
    })
}
