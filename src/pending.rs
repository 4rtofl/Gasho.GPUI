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

/// A pending message reference used for ordered one-to-one transcript matching.
pub struct PendingRef<'a> {
    pub text: &'a str,
    pub files: &'a [String],
    pub after: u64,
}

/// Composes common NFD sequences (macOS Japanese Kana dakuten/handakuten and Latin diacritics) into NFC so
/// `saved_name` matches gasho-daemon's `safe_file_name`.
fn nfc_compose(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        let composed = match chars.peek().copied() {
            Some('\u{3099}') => compose_dakuten(c),
            Some('\u{309A}') => compose_handakuten(c),
            Some(mark) => compose_latin(c, mark),
            None => None,
        };
        if let Some(ch) = composed {
            chars.next();
            out.push(ch);
        } else {
            out.push(c);
        }
    }
    out
}

fn compose_dakuten(c: char) -> Option<char> {
    Some(match c {
        'か' => 'が',
        'き' => 'ぎ',
        'く' => 'ぐ',
        'け' => 'げ',
        'こ' => 'ご',
        'さ' => 'ざ',
        'し' => 'じ',
        'す' => 'ず',
        'せ' => 'ぜ',
        'そ' => 'ぞ',
        'た' => 'だ',
        'ち' => 'ぢ',
        'つ' => 'づ',
        'て' => 'で',
        'と' => 'ど',
        'は' => 'ば',
        'ひ' => 'び',
        'ふ' => 'ぶ',
        'へ' => 'べ',
        'ほ' => 'ぼ',
        'う' => 'ゔ',
        'ゝ' => 'ゞ',
        'カ' => 'ガ',
        'キ' => 'ギ',
        'ク' => 'グ',
        'ケ' => 'ゲ',
        'コ' => 'ゴ',
        'サ' => 'ザ',
        'シ' => 'ジ',
        'ス' => 'ズ',
        'セ' => 'ゼ',
        'ソ' => 'ゾ',
        'タ' => 'ダ',
        'チ' => 'ヂ',
        'ツ' => 'ヅ',
        'テ' => 'デ',
        'ト' => 'ド',
        'ハ' => 'バ',
        'ヒ' => 'ビ',
        'フ' => 'ブ',
        'ヘ' => 'ベ',
        'ホ' => 'ボ',
        'ウ' => 'ヴ',
        'ワ' => 'ヷ',
        'ヰ' => 'ヸ',
        'ヱ' => 'ヹ',
        'ヲ' => 'ヺ',
        'ヽ' => 'ヾ',
        _ => return None,
    })
}

fn compose_handakuten(c: char) -> Option<char> {
    Some(match c {
        'は' => 'ぱ',
        'ひ' => 'ぴ',
        'ふ' => 'ぷ',
        'へ' => 'ぺ',
        'ほ' => 'ぽ',
        'ハ' => 'パ',
        'ヒ' => 'ピ',
        'フ' => 'プ',
        'ヘ' => 'ペ',
        'ホ' => 'ポ',
        _ => return None,
    })
}

fn compose_latin(base: char, mark: char) -> Option<char> {
    Some(match (base, mark) {
        ('A', '\u{0300}') => 'À',
        ('A', '\u{0301}') => 'Á',
        ('A', '\u{0302}') => 'Â',
        ('A', '\u{0303}') => 'Ã',
        ('A', '\u{0308}') => 'Ä',
        ('A', '\u{030A}') => 'Å',
        ('C', '\u{0327}') => 'Ç',
        ('E', '\u{0300}') => 'È',
        ('E', '\u{0301}') => 'É',
        ('E', '\u{0302}') => 'Ê',
        ('E', '\u{0308}') => 'Ë',
        ('I', '\u{0300}') => 'Ì',
        ('I', '\u{0301}') => 'Í',
        ('I', '\u{0302}') => 'Î',
        ('I', '\u{0308}') => 'Ï',
        ('N', '\u{0303}') => 'Ñ',
        ('O', '\u{0300}') => 'Ò',
        ('O', '\u{0301}') => 'Ó',
        ('O', '\u{0302}') => 'Ô',
        ('O', '\u{0303}') => 'Õ',
        ('O', '\u{0308}') => 'Ö',
        ('U', '\u{0300}') => 'Ù',
        ('U', '\u{0301}') => 'Ú',
        ('U', '\u{0302}') => 'Û',
        ('U', '\u{0308}') => 'Ü',
        ('a', '\u{0300}') => 'à',
        ('a', '\u{0301}') => 'á',
        ('a', '\u{0302}') => 'â',
        ('a', '\u{0303}') => 'ã',
        ('a', '\u{0308}') => 'ä',
        ('a', '\u{030A}') => 'å',
        ('c', '\u{0327}') => 'ç',
        ('e', '\u{0300}') => 'è',
        ('e', '\u{0301}') => 'é',
        ('e', '\u{0302}') => 'ê',
        ('e', '\u{0308}') => 'ë',
        ('i', '\u{0300}') => 'ì',
        ('i', '\u{0301}') => 'í',
        ('i', '\u{0302}') => 'î',
        ('i', '\u{0308}') => 'ï',
        ('n', '\u{0303}') => 'ñ',
        ('o', '\u{0300}') => 'ò',
        ('o', '\u{0301}') => 'ó',
        ('o', '\u{0302}') => 'ô',
        ('o', '\u{0303}') => 'õ',
        ('o', '\u{0308}') => 'ö',
        ('u', '\u{0300}') => 'ù',
        ('u', '\u{0301}') => 'ú',
        ('u', '\u{0302}') => 'û',
        ('u', '\u{0308}') => 'ü',
        _ => return None,
    })
}

/// Sanitizes a filename the same way gasho-daemon (`safeFileName`) and gasho-web (`savedName`) do.
pub fn saved_name(name: &str) -> String {
    let base = nfc_compose(name.rsplit(['/', '\\']).next().unwrap_or(""));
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

/// Matches a sequence of pending messages (oldest first) one-to-one against transcript entries starting at or after
/// `*matched_until`, advancing `*matched_until` past each consumed absolute entry index so repeated calls never reuse
/// an already-matched transcript entry for a subsequent pending message.
pub fn match_recorded_from(
    pending: &[PendingRef<'_>],
    entries: &[TranscriptEntry],
    start: u64,
    matched_until: &mut u64,
) -> Vec<bool> {
    let mut abs_cursor = *matched_until;
    let out: Vec<bool> = pending
        .iter()
        .map(|p| {
            let abs_from = p.after.max(abs_cursor);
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

/// Convenience wrapper over [`match_recorded_from`] with a fresh watermark at `0`.
pub fn match_recorded(pending: &[PendingRef<'_>], entries: &[TranscriptEntry], start: u64) -> Vec<bool> {
    let mut watermark = 0;
    match_recorded_from(pending, entries, start, &mut watermark)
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
