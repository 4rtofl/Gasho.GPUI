//! Messages sent from here that the conversation does not show yet, as gasho-web's `lib/pending.ts` tells when it does.

use std::collections::HashSet;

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

/// Position in the transcript after which a pending message is expected to appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAfter {
    /// Sent once the transcript had loaded: must match at or after this absolute entry index.
    Loaded(u64),
    /// Sent before the first `TranscriptPage` arrived, when this many pre-load appends were already buffered.
    PreLoad(usize),
}

/// A pending message reference used for ordered one-to-one transcript matching.
pub struct PendingRef<'a> {
    pub text: &'a str,
    pub files: &'a [String],
    pub after: PendingAfter,
}

/// Sanitizes a filename the same way gasho-daemon (`safeFileName`) and gasho-web (`savedName`) do.
pub fn saved_name(name: &str) -> String {
    let base = crate::nfc::nfc(name.rsplit(['/', '\\']).next().unwrap_or(""));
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

/// Extracts basenames of `@.../gasho/attachments/...` mentions written by gasho-daemon into a user transcript entry.
fn attachment_basenames(entry: &TranscriptEntry) -> Vec<String> {
    let mut out = Vec::new();
    for block in &entry.blocks {
        let TranscriptBlock::Text { text } = block else {
            continue;
        };
        for token in text.split_whitespace() {
            let Some(path) = token.strip_prefix('@') else {
                continue;
            };
            let norm = path.replace('\\', "/");
            if (norm.contains("/gasho/attachments/") || norm.contains("/.gasho/attachments/"))
                && let Some(base) = norm.rsplit('/').next()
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
    let found = attachment_basenames(entry);
    if found.len() != expected_files.len() {
        return false;
    }
    expected_files.iter().enumerate().all(|(k, name)| {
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

/// Computes the absolute transcript index (`PendingAfter::Loaded`) for a pending message that was sent while the
/// transcript was not yet loaded (with `pre_load_len` entries already buffered) once the first `TranscriptPage`
/// (`page_entries`) has been applied to produce `loaded_entries` starting at `start`.
///
/// Entries appended before send (`pre_load[..pre_load_len]`) and historical page entries are skipped; entries appended
/// after send (`pre_load[pre_load_len..]`) remain eligible whether they were appended after the page or deduplicated
/// into it by UUID.
pub fn resolve_pre_load_after(
    pre_load_len: usize,
    pre_load: &[TranscriptEntry],
    page_entries: &[TranscriptEntry],
    loaded_entries: &[TranscriptEntry],
    start: u64,
) -> u64 {
    let k = pre_load_len.min(pre_load.len());
    let after_send = &pre_load[k..];
    if after_send.is_empty() {
        return start + loaded_entries.len() as u64;
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut page_dedup_len = 0usize;
    for e in page_entries {
        if e.uuid.is_empty() || seen.insert(e.uuid.as_str()) {
            page_dedup_len += 1;
        }
    }
    let mut before_k_appended = 0usize;
    for e in &pre_load[..k] {
        if e.uuid.is_empty() || seen.insert(e.uuid.as_str()) {
            before_k_appended += 1;
        }
    }
    let tail_start = page_dedup_len + before_k_appended;
    let mut earliest: Option<usize> = None;
    for e in after_send {
        if e.uuid.is_empty() || seen.insert(e.uuid.as_str()) {
            earliest = Some(earliest.map_or(tail_start, |cur| cur.min(tail_start)));
        } else if let Some(pos) = loaded_entries.iter().position(|le| le.uuid == e.uuid) {
            earliest = Some(earliest.map_or(pos, |cur| cur.min(pos)));
        }
    }
    start + earliest.unwrap_or(loaded_entries.len()) as u64
}

/// Matches a sequence of pending messages (oldest first) one-to-one against transcript entries:
/// - When `loaded == true`, matches `PendingAfter::Loaded(after)` starting at `after.max(*matched_until)` and advances
///   `*matched_until` past each consumed absolute entry index.
/// - When `loaded == false`, matches `PendingAfter::PreLoad(k)` against pre-load appended entries starting at
///   `k.max(*pre_load_cursor)` and advances `*pre_load_cursor` without touching `*matched_until`.
pub fn match_recorded_from(
    pending: &[PendingRef<'_>],
    entries: &[TranscriptEntry],
    start: u64,
    loaded: bool,
    matched_until: &mut u64,
    pre_load_cursor: &mut usize,
) -> Vec<bool> {
    if !loaded {
        let mut cursor = *pre_load_cursor;
        let out: Vec<bool> = pending
            .iter()
            .map(|p| {
                let PendingAfter::PreLoad(k) = p.after else {
                    return false;
                };
                let from = k.max(cursor);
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
            .collect();
        *pre_load_cursor = (*pre_load_cursor).max(cursor);
        return out;
    }

    let mut abs_cursor = *matched_until;
    let out: Vec<bool> = pending
        .iter()
        .map(|p| {
            let PendingAfter::Loaded(after) = p.after else {
                return false;
            };
            let abs_from = after.max(abs_cursor);
            let from = abs_from.saturating_sub(start) as usize;
            for (i, e) in entries.iter().enumerate().skip(from) {
                if e.is_sidechain {
                    continue;
                }
                if entry_matches(p.text, p.files, e) {
                    abs_cursor = start + i as u64 + 1;
                    return true;
                }
            }
            false
        })
        .collect();
    *matched_until = (*matched_until).max(abs_cursor);
    out
}

/// Convenience wrapper over [`match_recorded_from`] for loaded transcripts with a fresh watermark at `0`.
pub fn match_recorded(pending: &[PendingRef<'_>], entries: &[TranscriptEntry], start: u64) -> Vec<bool> {
    let mut watermark = 0;
    let mut pre_cursor = 0;
    match_recorded_from(pending, entries, start, true, &mut watermark, &mut pre_cursor)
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
