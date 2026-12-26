// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Messages sent from here that the conversation does not show yet, as gasho-web's `lib/pending.ts` tells when it does.

use crate::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
use crate::transcript_group::shell_command;
use crate::usage::parse_iso;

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
            TranscriptBlock::Text { text, .. } => squeeze(text),
            _ => String::new(),
        })
        .collect()
}

/// A pending message reference used for ordered one-to-one transcript matching.
pub struct PendingRef<'a> {
    pub text: &'a str,
    pub files: &'a [String],
    pub after: u64,
}

/// Sanitizes a filename the same way gasho-daemon (`safeFileName`) and gasho-web (`savedName`) do.
pub fn saved_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let mut cleaned = String::with_capacity(base.len());
    let mut prev_underscore = false;
    for ch in base.chars() {
        if ch.is_alphanumeric() || matches!(ch, '.' | '_' | '-') {
            cleaned.push(ch);
            prev_underscore = false;
        } else if !prev_underscore {
            cleaned.push('_');
            prev_underscore = true;
        }
    }
    let trimmed = cleaned.trim_start_matches(['.', '_']);
    let mut tail: Vec<char> = Vec::new();
    let mut units = 0usize;
    for c in trimmed.chars().rev() {
        if units + c.len_utf16() > 100 {
            break;
        }
        units += c.len_utf16();
        tail.push(c);
    }
    let out: String = tail.into_iter().rev().collect();
    if out.is_empty() { "file".to_owned() } else { out }
}

/// Whether `path` is under the folder gasho-daemon saves the files sent in.
fn is_attachment(path: &str) -> bool {
    let norm = path.replace('\\', "/");
    norm.contains("/gasho/attachments/") || norm.contains("/.gasho/attachments/")
}

/// Extracts basenames of `@.../gasho/attachments/...` mentions written by gasho-daemon into a user transcript entry.
fn attachment_basenames(entry: &TranscriptEntry) -> Vec<String> {
    let mut out = Vec::new();
    for block in &entry.blocks {
        let TranscriptBlock::Text { text, .. } = block else {
            continue;
        };
        for token in text.split_whitespace() {
            let Some(path) = token.strip_prefix('@') else {
                continue;
            };
            if is_attachment(path)
                && let Some(base) = path.rsplit(['/', '\\']).next()
                && !base.is_empty()
            {
                out.push(base.to_owned());
            }
        }
    }
    out
}

fn attachments_match(expected_files: &[String], entry: &TranscriptEntry) -> bool {
    if expected_files.is_empty() {
        return true;
    }
    saved_as(expected_files, &attachment_basenames(entry))
}

/// Whether `found` are the names gasho-daemon saves the files `sent` as, in their order.
fn saved_as(sent: &[String], found: &[String]) -> bool {
    if found.len() != sent.len() {
        return false;
    }
    sent.iter().enumerate().all(|(k, name)| {
        let suffix = format!("{}-{}", k + 1, saved_name(name));
        found[k] == suffix || found[k].ends_with(&format!("-{suffix}"))
    })
}

fn entry_matches(text: &str, files: &[String], entry: &TranscriptEntry) -> bool {
    let trimmed = text.trim_start();
    let head: String = squeeze(trimmed.strip_prefix('!').unwrap_or(trimmed))
        .chars()
        .take(HEAD)
        .collect();
    if head.is_empty() && files.is_empty() {
        return false;
    }
    let command = trimmed.starts_with('/');
    let found = entry_text(entry);
    match entry.role {
        TranscriptRole::User => {
            let text_ok = head.is_empty() || found.contains(&head);
            text_ok && attachments_match(files, entry)
        }
        TranscriptRole::System => command && files.is_empty() && !head.is_empty() && found.starts_with(&head),
        _ => false,
    }
}

/// Matches a sequence of pending messages (oldest first) one-to-one against transcript entries so that an earlier
/// recorded attachment message cannot also clear a subsequent pending message with the same `after` index.
pub fn match_recorded(pending: &[PendingRef<'_>], entries: &[TranscriptEntry], start: u64) -> Vec<bool> {
    let mut cursor = 0usize;
    pending
        .iter()
        .map(|p| {
            let from = (p.after.saturating_sub(start) as usize).max(cursor);
            for (i, e) in entries.iter().enumerate().skip(from) {
                if e.is_sidechain {
                    continue;
                }
                if entry_matches(p.text, p.files, e) {
                    cursor = i + 1;
                    return true;
                }
            }
            false
        })
        .collect()
}

/// A message as it was sent: how many entries the conversation had then, and when (ms, this machine's clock).
pub struct SentAs<'a> {
    pub text: &'a str,
    pub files: &'a [String],
    pub after: u64,
    pub at: f64,
}

/// Whether `entry` is the message as it was sent: its whole text (spaces aside) and nothing else, and its files
/// (gasho-web's `isAsSent`).
fn is_as_sent(m: &SentAs<'_>, entry: &TranscriptEntry) -> bool {
    if entry.is_sidechain {
        return false;
    }
    let raw: String = (entry.blocks.iter())
        .filter_map(|b| match b {
            TranscriptBlock::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    match entry.role {
        TranscriptRole::System => m.text.starts_with('/') && m.files.is_empty() && squeeze(&raw) == squeeze(m.text),
        TranscriptRole::User => {
            if let Some(command) = m.text.strip_prefix('!') {
                return shell_command(&raw).is_some_and(|ran| squeeze(ran) == squeeze(command));
            }
            // The files gasho-daemon mentions after the text: "@<attachments>/<session>/<time>-<n>-<name>".
            let mut text = String::new();
            for word in raw.split_whitespace() {
                let mention = word.split_once('@').filter(|(_, path)| is_attachment(path));
                text.push_str(mention.map_or(word, |(before, _)| before));
            }
            text == squeeze(m.text) && saved_as(m.files, &attachment_basenames(entry))
        }
        _ => false,
    }
}

/// Which of the messages whose results never came (oldest first) the conversation does not show yet (gasho-web's
/// `notRecordedYet`): each one's `after` from then on, or `None` for one it shows. Stricter than [`match_recorded`], as
/// the text of one it shows is let go: the entry is the message as it was sent, was not recorded before it, and comes
/// after the entry of an older one. The same short text (「はい」, 「続けて」) is often sent again.
pub fn not_recorded_yet(list: &[SentAs<'_>], entries: &[TranscriptEntry], start: u64) -> Vec<Option<u64>> {
    let mut past = 0;
    list.iter()
        .map(|m| {
            let after = m.after.max(past);
            let from = after.saturating_sub(start) as usize;
            // The working server's clock: should this machine's be ahead, a message that reached the session stays.
            let before = |e: &TranscriptEntry| e.ts.as_deref().and_then(parse_iso).is_some_and(|ts| ts < m.at);
            match (entries.iter().enumerate().skip(from)).find(|(_, e)| !before(e) && is_as_sent(m, e)) {
                Some((i, _)) => {
                    past = start + i as u64 + 1;
                    None
                }
                None => Some(after),
            }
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
