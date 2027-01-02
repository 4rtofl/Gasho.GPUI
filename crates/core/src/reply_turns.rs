// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Claude's replies as cards, a turn to a card (4rtofl/Gasho.Epic#361), as gasho-web's
//! `lib/reply-turns.ts` puts them: what the conversation shows from one message the person sent to the next goes in one
//! card. Here: how the items of the conversation ([`crate::transcript_group`]) are put into turns, and what a card says
//! of its turn.

use std::ops::Range;

use crate::i18n;
use crate::markdown::{js_line_end, js_space};
use crate::state::{CLAUDE, SessionCvp, SessionInfo, TranscriptBlock, TranscriptEntry, TranscriptRole};
use crate::transcript_group::{self, At, Call, Item, Part};

/// What a card's header says of its turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyStatus {
    Generating,
    Complete,
    Cancelled,
    Error,
}

/// The items of the conversation, with those of a turn in one card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// An item on a row of its own (its index): a message the person sent, a shell command, a compaction.
    Row(usize),
    /// The items after a message the person sent, up to the next (their indices). `prompt`: that message's entry; none
    /// for a turn whose message is on a page not loaded yet. A message with nothing after it yet has a turn with no
    /// items.
    Turn { prompt: Option<usize>, items: Range<usize> },
}

/// The entry of a message the person sent, which starts a turn: not the results of tool calls, nor what Claude told a
/// subagent, nor a message taken in while Claude worked (queued: more of the same turn), nor the mark of an
/// interruption.
pub fn starts_turn(item: &Item, entries: &[TranscriptEntry]) -> Option<usize> {
    let Item::Entry { entry, .. } = item else {
        return None;
    };
    let e = &entries[*entry];
    (e.sent_by_person() && !(e.unreadable || e.interrupted || e.queued)).then_some(*entry)
}

/// The items put into turns (`replySegments`). A message the person sent stays a row of its own, and the items after
/// it, up to the next one, are its turn; a shell command and a compaction stay rows of their own, between turns.
pub fn segments(items: &[Item], entries: &[TranscriptEntry]) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut turn: Option<usize> = None;
    for (i, item) in items.iter().enumerate() {
        if let Some(prompt) = starts_turn(item, entries) {
            out.push(Segment::Row(i));
            out.push(Segment::Turn {
                prompt: Some(prompt),
                items: i + 1..i + 1,
            });
            turn = Some(out.len() - 1);
        } else if matches!(item, Item::Shell { .. } | Item::Compaction { .. }) {
            turn = None;
            out.push(Segment::Row(i));
        } else if let Some(Segment::Turn { items, .. }) = turn.and_then(|t| out.get_mut(t)) {
            items.end = i + 1;
        } else {
            out.push(Segment::Turn {
                prompt: None,
                items: i..i + 1,
            });
            turn = Some(out.len() - 1);
        }
    }
    out
}

/// A tool call of Claude's own, which a card's activity shows: not files it sent, nor a subagent's.
fn own_call(block: &TranscriptBlock, entry: &TranscriptEntry) -> bool {
    matches!(block, TranscriptBlock::ToolUse { sent: None, .. }) && !entry.is_sidechain
}

fn own_entry(entry: &TranscriptEntry) -> bool {
    entry.role == TranscriptRole::Assistant && !entry.is_sidechain && !entry.unreadable
}

/// The items a card shows in its body (their indices, `replyBody`): all but Claude's own tool calls, which its
/// activity holds.
pub fn reply_body(items: &[Item], entries: &[TranscriptEntry]) -> Vec<usize> {
    (0..items.len())
        .filter(|&i| match &items[i] {
            Item::ToolRun { is_sidechain, .. } => *is_sidechain,
            Item::Entry { entry, .. } => {
                let e = &entries[*entry];
                e.unreadable || e.blocks.is_empty() || !e.blocks.iter().all(|b| own_call(b, e))
            }
            Item::Shell { .. } | Item::Compaction { .. } => true,
        })
        .collect()
}

/// The items that show under the activity while the agent works (their indices, `workingBody`): those of [`reply_body`], but for its own entries of texts and calls only, which are all
/// steps then ([`reply_steps`] with `trailing`).
pub fn working_body(items: &[Item], entries: &[TranscriptEntry]) -> Vec<usize> {
    reply_body(items, entries)
        .into_iter()
        .filter(|&i| match &items[i] {
            Item::Entry { entry, .. } => {
                let e = &entries[*entry];
                !own_entry(e) || !(e.blocks.iter()).all(|b| matches!(b, TranscriptBlock::Text { .. }) || own_call(b, e))
            }
            _ => true,
        })
        .collect()
}

/// A step of what Claude did in a turn, for the card's activity (4rtofl/Gasho.Epic#471).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// What it said on the way: a text block of its own.
    Said(At),
    /// One of its own tool calls (a skill's too).
    Call(Call),
}

/// A block of an item, as the steps see it.
#[derive(Clone, Copy)]
enum Piece {
    Call(Call),
    Text(At),
    Other,
}

/// An item's blocks, in order, and whether they are Claude's own (texts it wrote are steps or its answer).
struct Unit {
    pieces: Vec<Piece>,
    own: bool,
}

/// Entry `at`'s blocks, its calls found by `call` from their blocks' indices.
fn unit_of_entry(at: usize, entries: &[TranscriptEntry], call: impl Fn(usize) -> Option<Call>) -> Unit {
    let e = &entries[at];
    Unit {
        pieces: (e.blocks.iter().enumerate())
            .map(|(b, block)| match block {
                _ if own_call(block, e) => call(b).map_or(Piece::Other, Piece::Call),
                TranscriptBlock::Text { .. } => Piece::Text(At { entry: at, block: b }),
                _ => Piece::Other,
            })
            .collect(),
        own: own_entry(e),
    }
}

fn units(items: &[Item], entries: &[TranscriptEntry]) -> Vec<Unit> {
    items
        .iter()
        .map(|item| match item {
            Item::Entry { entry, parts } => unit_of_entry(*entry, entries, |b| {
                parts.iter().find_map(|p| match p {
                    Part::Call(c) if c.at.block == b => Some(*c),
                    _ => None,
                })
            }),
            Item::ToolRun {
                calls, is_sidechain, ..
            } => Unit {
                pieces: (calls.iter())
                    .map(|c| if *is_sidechain { Piece::Other } else { Piece::Call(*c) })
                    .collect(),
                own: false,
            },
            Item::Shell { .. } | Item::Compaction { .. } => Unit {
                pieces: Vec::new(),
                own: false,
            },
        })
        .collect()
}

/// Where the last of Claude's own calls is: the unit's index and the block's.
fn last_call_of(units: &[Unit]) -> Option<(usize, usize)> {
    units.iter().enumerate().rev().find_map(|(i, u)| {
        (u.pieces.iter())
            .rposition(|p| matches!(p, Piece::Call(_)))
            .map(|j| (i, j))
    })
}

fn has_words(at: At, entries: &[TranscriptEntry]) -> bool {
    matches!(&entries[at.entry].blocks[at.block], TranscriptBlock::Text { text, .. } if !text.trim_matches(js_space).is_empty())
}

/// The steps of a turn's items, oldest first (`replySteps`): Claude's own tool calls, and its texts before the last of
/// them (what it said on the way). Its texts after the last call are its answer, which the card's body shows
/// ([`activity_body`]), or with `trailing`, steps too.
pub fn reply_steps(items: &[Item], entries: &[TranscriptEntry], trailing: bool) -> Vec<Step> {
    steps_of(&units(items, entries), entries, trailing)
}

fn steps_of(units: &[Unit], entries: &[TranscriptEntry], trailing: bool) -> Vec<Step> {
    let last = last_call_of(units);
    let mut steps = Vec::new();
    for (i, u) in units.iter().enumerate() {
        for (j, piece) in u.pieces.iter().enumerate() {
            match *piece {
                Piece::Call(call) => steps.push(Step::Call(call)),
                Piece::Text(at) if u.own && has_words(at, entries) => {
                    let before = last.is_some_and(|(unit, block)| i < unit || (i == unit && j < block));
                    if before || trailing {
                        steps.push(Step::Said(at));
                    }
                }
                Piece::Text(_) | Piece::Other => {}
            }
        }
    }
    steps
}

/// The steps of a page's entries (`pageSteps`), as [`reply_steps`] reads a turn's items, but entry by entry: those the
/// conversation shows otherwise (a compaction's) included. `answers` are left out (Claude's answers before a Stop hook
/// kept it going, which the page shows whole). `trailing`: the texts after the last call are steps too (a page while
/// Claude works, whose answer is not shown yet).
pub fn page_steps(entries: &[TranscriptEntry], answers: &[usize], trailing: bool) -> Vec<Step> {
    let calls = transcript_group::calls(entries);
    let units: Vec<Unit> = (0..entries.len())
        .map(|e| {
            if answers.contains(&e) {
                return Unit {
                    pieces: Vec::new(),
                    own: false,
                };
            }
            unit_of_entry(e, entries, |b| {
                let at = calls.binary_search_by_key(&(e, b), |c| (c.at.entry, c.at.block));
                at.ok().map(|i| calls[i])
            })
        })
        .collect();
    steps_of(&units, entries, trailing)
}

/// The input of a call, as its block holds it.
fn call_input<'a>(call: &Call, entries: &'a [TranscriptEntry]) -> &'a str {
    match &entries[call.at.entry].blocks[call.at.block] {
        TranscriptBlock::ToolUse { input, .. } => input,
        _ => "",
    }
}

/// The text of what was said at `at`.
fn text_at(at: At, entries: &[TranscriptEntry]) -> &str {
    match &entries[at.entry].blocks[at.block] {
        TranscriptBlock::Text { text, .. } => text,
        _ => "",
    }
}

/// Whether a call tells Gasho that the agent waits to go on by itself (`isWaitCall`: `gasho-daemon session wait`, which
/// sets the session's `awaiting`; 4rtofl/Gasho.Epic#548): a command run in a shell, its words joined when they come as
/// a list (Codex's), the `CommandLine` of Antigravity's `run_command`, or an input that is not JSON as the command
/// itself; whatever came of it.
pub fn is_wait_call(call: &Call, entries: &[TranscriptEntry]) -> bool {
    is_wait_input(call_input(call, entries))
}

/// Whether a call of `input` tells Gasho that the agent waits to go on by itself ([`is_wait_call`]).
pub fn is_wait_input(input: &str) -> bool {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return wait_command(input);
    };
    match value.get("command") {
        Some(serde_json::Value::String(command)) => wait_command(command),
        Some(serde_json::Value::Array(words)) => {
            let words: Vec<&str> = words.iter().filter_map(serde_json::Value::as_str).collect();
            wait_command(&words.join(" "))
        }
        _ => (value.get("CommandLine").and_then(serde_json::Value::as_str)).is_some_and(wait_command),
    }
}

/// `/(^|[\s;&|/])gasho-daemon\s+session\s+wait\b/`: `gasho-daemon session wait` in a command, wherever it starts
/// (after `cd … &&`, a path, a pipe).
fn wait_command(command: &str) -> bool {
    const NAME: &str = "gasho-daemon";
    command.match_indices(NAME).any(|(at, _)| {
        let starts = command[..at]
            .chars()
            .next_back()
            .is_none_or(|c| js_space(c) || matches!(c, ';' | '&' | '|' | '/'));
        starts
            && after_spaced(&command[at + NAME.len()..], "session")
                .and_then(|rest| after_spaced(rest, "wait"))
                .is_some_and(|rest| !rest.starts_with(js_word))
    })
}

/// `\s+` then `word`: what follows it in `rest`, or none.
fn after_spaced<'a>(rest: &'a str, word: &str) -> Option<&'a str> {
    let words = rest.trim_start_matches(js_space);
    if words.len() == rest.len() {
        return None;
    }
    words.strip_prefix(word)
}

/// JavaScript's `\w`, without the `u` flag.
fn js_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The steps an activity while the agent works shows (`workingSteps`): all but its calls of `gasho-daemon session wait`.
pub fn working_steps(steps: &[Step], entries: &[TranscriptEntry]) -> Vec<Step> {
    (steps.iter())
        .filter(|step| !matches!(step, Step::Call(call) if is_wait_call(call, entries)))
        .copied()
        .collect()
}

/// What the agent wrote after its last call among `steps` (those of [`working_steps`], `saidAfterCalls`): while it
/// waits to go on, what it wants the person to read, which 「いまの様子」 shows whole. Empty when it wrote nothing.
pub fn said_after_calls<'a>(steps: &[Step], entries: &'a [TranscriptEntry]) -> Vec<&'a str> {
    let from = steps
        .iter()
        .rposition(|step| matches!(step, Step::Call(_)))
        .map_or(0, |at| at + 1);
    (steps[from..].iter())
        .filter_map(|step| match step {
            Step::Said(at) => Some(text_at(*at, entries)),
            Step::Call(_) => None,
        })
        .collect()
}

/// What the agent said last among `steps` (`lastSaid`, 「いまの様子」 while it works): none when it said nothing.
pub fn last_said<'a>(steps: &[Step], entries: &'a [TranscriptEntry]) -> Option<&'a str> {
    steps.iter().rev().find_map(|step| match step {
        Step::Said(at) => Some(text_at(*at, entries).trim_matches(js_space)),
        Step::Call(_) => None,
    })
}

/// The first line of a Markdown text as words (`firstPlainLine`, the heading of 「いまの様子」's text while the agent
/// waits): its first line that says something, without the marks of a heading, a list, a quote, emphasis, code or a
/// link. Fences and rules are skipped. Empty when there is none.
pub fn first_plain_line(text: &str) -> String {
    for raw in text.split('\n') {
        let line = raw.trim_matches(js_space);
        if line.is_empty() || is_fence(line) || is_rule(line) {
            continue;
        }
        let line = strip_list_mark(strip_heading_mark(strip_quote_marks(line)));
        let plain = [
            links_as_words as fn(&str) -> String,
            code_as_words,
            strong_as_words,
            |t| emphasis_as_words(t, '*', |c| js_word(c) || c == '*'),
            |t| emphasis_as_words(t, '_', js_word),
            struck_as_words,
        ]
        .iter()
        .fold(line.to_owned(), |text, replace| replace(&text));
        let plain = plain.trim_matches(js_space);
        if !plain.is_empty() {
            return plain.to_owned();
        }
    }
    String::new()
}

/// `/^(`{3,}|~{3,})/`.
fn is_fence(line: &str) -> bool {
    line.starts_with("```") || line.starts_with("~~~")
}

/// `/^([-*_])(\s*\1){2,}$/`: three or more of one of `-*_`, and spaces between them only.
fn is_rule(line: &str) -> bool {
    let Some(mark) = line.chars().next().filter(|c| matches!(c, '-' | '*' | '_')) else {
        return false;
    };
    line.chars().all(|c| c == mark || js_space(c)) && line.chars().filter(|&c| c == mark).count() >= 3
}

/// `.replace(/^(>\s*)+/, "")`.
fn strip_quote_marks(mut line: &str) -> &str {
    while let Some(rest) = line.strip_prefix('>') {
        line = rest.trim_start_matches(js_space);
    }
    line
}

/// `.replace(/^#{1,6}\s+/, "")`.
fn strip_heading_mark(line: &str) -> &str {
    let rest = line.trim_start_matches('#');
    let marks = line.len() - rest.len();
    match rest.trim_start_matches(js_space) {
        words if (1..=6).contains(&marks) && words.len() < rest.len() => words,
        _ => line,
    }
}

/// `.replace(/^([-*+]|\d+[.)])\s+(\[[ xX]\]\s+)?/, "")`.
fn strip_list_mark(line: &str) -> &str {
    let after_mark = match line.strip_prefix(['-', '*', '+']) {
        Some(rest) => rest,
        None => {
            let rest = line.trim_start_matches(|c: char| c.is_ascii_digit());
            if rest.len() == line.len() {
                return line;
            }
            match rest.strip_prefix(['.', ')']) {
                Some(rest) => rest,
                None => return line,
            }
        }
    };
    let words = after_mark.trim_start_matches(js_space);
    if words.len() == after_mark.len() {
        return line;
    }
    let checked = ["[ ]", "[x]", "[X]"].iter().find_map(|box_| words.strip_prefix(box_));
    match checked.map(|rest| (rest, rest.trim_start_matches(js_space))) {
        Some((rest, after)) if after.len() < rest.len() => after,
        _ => words,
    }
}

/// Replaces in `text` each match `at` finds where it is tried (at each char, from the end of the last match on) by what
/// it gives: the match's length in bytes and what to put in its place.
fn replace_all(text: &str, at: impl Fn(&str, &str) -> Option<(usize, String)>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    while from < text.len() {
        match at(&text[..from], &text[from..]) {
            Some((len, words)) if len > 0 => {
                out.push_str(&words);
                from += len;
            }
            _ => {
                let c = text[from..].chars().next().expect("not at the end");
                out.push(c);
                from += c.len_utf8();
            }
        }
    }
    out
}

/// `(.+?)` then `close`: the fewest chars, one at least, after which `close` comes and `after` holds (`.` is any char
/// but a line break's). Its length in bytes.
fn lazy_until(rest: &str, close: &str, after: impl Fn(&str) -> bool) -> Option<usize> {
    let mut chars = rest.char_indices().skip(1).map(|(i, _)| i).chain([rest.len()]);
    let mut at = 0;
    loop {
        let c = rest[at..].chars().next()?;
        if js_line_end(c) {
            return None;
        }
        at = chars.next()?;
        if rest[at..].starts_with(close) && after(&rest[at + close.len()..]) {
            return Some(at);
        }
    }
}

/// `.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")`.
fn links_as_words(text: &str) -> String {
    replace_all(text, |_, rest| {
        let after = rest.strip_prefix('!').unwrap_or(rest);
        let label_and_more = after.strip_prefix('[')?;
        let label_end = label_and_more.find(']')?;
        let address = label_and_more[label_end + 1..].strip_prefix('(')?;
        let address_end = address.find(')')?;
        let len = rest.len() - address.len() + address_end + 1;
        Some((len, label_and_more[..label_end].to_owned()))
    })
}

/// `.replace(/(`+)(.+?)\1/g, "$2")`: the longest run of backticks first, then shorter ones.
fn code_as_words(text: &str) -> String {
    replace_all(text, |_, rest| {
        let run = rest.len() - rest.trim_start_matches('`').len();
        (1..=run).rev().find_map(|ticks| {
            let close = &rest[..ticks];
            let inner = &rest[ticks..];
            let len = lazy_until(inner, close, |_| true)?;
            Some((ticks + len + ticks, inner[..len].to_owned()))
        })
    })
}

/// `.replace(/(\*\*|__)(.+?)\1/g, "$2")`.
fn strong_as_words(text: &str) -> String {
    replace_all(text, |_, rest| {
        let mark = ["**", "__"].into_iter().find(|mark| rest.starts_with(mark))?;
        let inner = &rest[2..];
        let len = lazy_until(inner, mark, |_| true)?;
        Some((2 + len + 2, inner[..len].to_owned()))
    })
}

/// `.replace(/(?<![\w*])\*(?!\s)(.+?)\*(?![\w*])/g, "$1")` with `*`, and `.replace(/(?<!\w)_(?!\s)(.+?)_(?!\w)/g, "$1")`
/// with `_`: `mark` around words, not next to a char `stuck` says goes on with them.
fn emphasis_as_words(text: &str, mark: char, stuck: impl Fn(char) -> bool) -> String {
    let close = mark.to_string();
    replace_all(text, |before, rest| {
        let inner = rest.strip_prefix(mark)?;
        if before.chars().next_back().is_some_and(&stuck) || inner.starts_with(js_space) {
            return None;
        }
        let len = lazy_until(inner, &close, |after| !after.starts_with(&stuck))?;
        Some((1 + len + 1, inner[..len].to_owned()))
    })
}

/// `.replace(/~~(.+?)~~/g, "$1")`.
fn struck_as_words(text: &str) -> String {
    replace_all(text, |_, rest| {
        let inner = rest.strip_prefix("~~")?;
        let len = lazy_until(inner, "~~", |_| true)?;
        Some((2 + len + 2, inner[..len].to_owned()))
    })
}

/// The items a card shows in its body under the activity (their indices, `activityBody`): those of [`reply_body`], but
/// for Claude's own entries whose texts all come before its last tool call (the activity shows them as steps). What
/// else an entry holds (an image, files sent) keeps it in the body.
pub fn activity_body(items: &[Item], entries: &[TranscriptEntry]) -> Vec<usize> {
    let body = reply_body(items, entries);
    let units = units(items, entries);
    let Some((last_unit, last_block)) = last_call_of(&units) else {
        return body;
    };
    body.into_iter()
        .filter(|&i| {
            let u = &units[i];
            if !u.own || i > last_unit {
                return true;
            }
            let steps_only = u.pieces.iter().enumerate().all(|(j, piece)| match piece {
                Piece::Text(_) => i < last_unit || j < last_block,
                Piece::Call(_) => true,
                Piece::Other => false,
            });
            !steps_only
        })
        .collect()
}

/// The entries of a turn's items (`entriesOf`): those shown as entries of their own.
pub fn turn_entries<'a>(
    items: &'a [Item],
    entries: &'a [TranscriptEntry],
) -> impl Iterator<Item = &'a TranscriptEntry> + Clone {
    items.iter().filter_map(|item| match item {
        Item::Entry { entry, .. } => Some(&entries[*entry]),
        _ => None,
    })
}

/// Claude's own texts that say something, in order (not its subagents').
fn reply_texts<'a>(entries: impl IntoIterator<Item = &'a TranscriptEntry>) -> impl Iterator<Item = &'a str> {
    entries
        .into_iter()
        .filter(|e| e.role == TranscriptRole::Assistant && !e.is_sidechain)
        .flat_map(|e| e.blocks.iter())
        .filter_map(|b| match b {
            TranscriptBlock::Text { text, .. } if !text.trim_matches(js_space).is_empty() => Some(text.as_str()),
            _ => None,
        })
}

/// What the copy button copies (`replyMarkdown`): the Markdown of Claude's texts, a blank line between them.
pub fn reply_markdown<'a>(entries: impl IntoIterator<Item = &'a TranscriptEntry>) -> String {
    reply_texts(entries).collect::<Vec<_>>().join("\n\n")
}

/// The state of a turn (`replyStatus`). `generating`: it is the latest and the session is at its work. Otherwise,
/// cancelled once the person interrupted it (Claude Code's "[Request interrupted by user]"), an error when Claude's last
/// text is an error of the API (Claude Code writes one as Claude's text, beginning so), and complete.
pub fn reply_status<'a>(
    entries: impl IntoIterator<Item = &'a TranscriptEntry> + Clone,
    generating: bool,
) -> ReplyStatus {
    if generating {
        return ReplyStatus::Generating;
    }
    if entries.clone().into_iter().any(|e| e.interrupted) {
        return ReplyStatus::Cancelled;
    }
    // `/^\s*API Error\b/`.
    let api_error = |text: &str| {
        text.trim_start_matches(js_space)
            .strip_prefix("API Error")
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
    };
    match reply_texts(entries).last() {
        Some(last) if api_error(last) => ReplyStatus::Error,
        _ => ReplyStatus::Complete,
    }
}

/// What regenerating sends again (`promptText`): the text the person sent; none when it had no text (only images).
pub fn prompt_text(entry: &TranscriptEntry) -> Option<String> {
    let text = (entry.blocks.iter())
        .filter_map(|b| match b {
            TranscriptBlock::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let text = text.trim_matches(js_space);
    (!text.is_empty()).then(|| text.to_owned())
}

/// The model's name for a card (`modelLabel`): Claude Code's ("Opus 5.5"), without "(default)".
pub fn model_label(model: Option<&str>) -> Option<String> {
    let name = model?.trim_end_matches(js_space);
    let cut = name.len().checked_sub("(default)".len());
    let name = match cut.and_then(|at| name.get(at..).map(|tail| (at, tail))) {
        Some((at, tail)) if tail.eq_ignore_ascii_case("(default)") => &name[..at],
        _ => name,
    };
    let name = name.trim_matches(js_space);
    (!name.is_empty()).then(|| name.to_owned())
}

/// The session's state in the Cyber Verification Program, where the trial feature cvp-model-label is `on` and it runs in
/// it: Claude Code's sessions only (4rtofl/Gasho.Epic#1069).
pub fn session_cvp(session: &SessionInfo, on: bool) -> Option<&SessionCvp> {
    session
        .cvp
        .as_ref()
        .filter(|cvp| on && cvp.enabled && session.agent() == CLAUDE)
}

/// Whether the program reaches the model of this name (4rtofl/Gasho.Epic#1069): Opus, Sonnet and Mythos ("Opus 5.5",
/// "Sonnet 5.5", "Mythos 5.2", as Claude Code names them, in any case), not Fable, Haiku or any other.
pub fn cvp_model(name: &str) -> bool {
    ["opus", "sonnet", "mythos"].iter().any(|family| {
        name.get(..family.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(family))
    })
}

/// The session's state in the program ([`session_cvp`]) for the model of this name: none where the program does not
/// reach the model ([`cvp_model`]). The mark follows the model the session runs now.
pub fn model_cvp<'a>(name: &str, cvp: Option<&'a SessionCvp>) -> Option<&'a SessionCvp> {
    cvp.filter(|_| cvp_model(name))
}

/// The model's name with 「CVP」 after it while the session runs in the Cyber Verification Program ([`session_cvp`])
/// and the program reaches the model ([`model_cvp`]): "Opus 5.5 CVP", but "Haiku 5.5". The same on the home's card,
/// the reply cards, the message box's model button and each model of its list.
pub fn cvp_model_label(name: impl Into<String>, cvp: Option<&SessionCvp>) -> String {
    let name = name.into();
    match model_cvp(&name, cvp) {
        Some(_) => format!("{name} CVP"),
        None => name,
    }
}

/// What the pointer resting on a model with 「CVP」 says, as gasho-web's: its tier where Claude Code said it
/// ("CVP（Defense Access）"), else that the program is on.
pub fn cvp_tip(cvp: &SessionCvp) -> String {
    match cvp.tier.as_deref().and_then(cvp_tier_name) {
        Some(tier) => i18n::text_with("turns-cvp", [("tier", tier.into())]),
        None => i18n::text("turns-cvp-on").into(),
    }
}

/// A tier as gasho-daemon tells it, in words.
fn cvp_tier_name(tier: &str) -> Option<&'static str> {
    Some(match tier {
        "defense" => "Defense Access",
        "red_team" => "Red Team Access",
        "specialized" => "Specialized Access",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::TranscriptRole::{Assistant, User};
    use crate::transcript_group::group;

    fn entry(role: TranscriptRole, blocks: Vec<TranscriptBlock>) -> TranscriptEntry {
        TranscriptEntry {
            role,
            blocks: blocks.into(),
            ..TranscriptEntry::default()
        }
    }

    fn text(t: &str) -> TranscriptBlock {
        TranscriptBlock::Text {
            text: t.to_owned(),
            cards: Vec::new(),
        }
    }

    fn said(role: TranscriptRole, t: &str) -> TranscriptEntry {
        entry(role, vec![text(t)])
    }

    fn call(id: &str) -> TranscriptBlock {
        TranscriptBlock::ToolUse {
            id: Some(id.to_owned()),
            name: "Bash".to_owned(),
            input: "{}".to_owned(),
            summary: None,
            sent: None,
        }
    }

    fn result(id: &str) -> TranscriptEntry {
        entry(
            User,
            vec![TranscriptBlock::ToolResult {
                tool_use_id: Some(id.to_owned()),
                content: "ok".to_owned(),
                is_error: false,
            }],
        )
    }

    fn sidechain(mut e: TranscriptEntry) -> TranscriptEntry {
        e.is_sidechain = true;
        e
    }

    fn queued(mut e: TranscriptEntry) -> TranscriptEntry {
        e.queued = true;
        e
    }

    /// What a segment is, to compare: the kind of a row, or a turn's number of items.
    fn shape(segment: &Segment, items: &[Item]) -> String {
        match segment {
            Segment::Row(i) => match items[*i] {
                Item::Shell { .. } => "shell".to_owned(),
                _ => "entry".to_owned(),
            },
            Segment::Turn { items, .. } => format!("turn({})", items.len()),
        }
    }

    fn shell(id: &str, command: serde_json::Value, name: &str) -> TranscriptBlock {
        TranscriptBlock::ToolUse {
            id: Some(id.to_owned()),
            name: name.to_owned(),
            input: serde_json::json!({ "command": command }).to_string(),
            summary: None,
            sent: None,
        }
    }

    /// Whether the call of the one entry `block` is in is a wait.
    fn waits(block: TranscriptBlock) -> bool {
        let entries = [entry(Assistant, vec![block])];
        let call = Call {
            at: At { entry: 0, block: 0 },
            result: None,
            is_error: false,
            awaited: false,
        };
        is_wait_call(&call, &entries)
    }

    // gasho-web's test/reply-turns.test.ts.
    #[test]
    fn a_call_of_gasho_daemon_session_wait_is_told_by_its_command_after_cd_or_a_path_too_and_by_no_other_call() {
        let wait = "gasho-daemon session wait --for 'Web のリリース' --then '/cur で報告'";
        assert!(waits(shell("a", wait.into(), "Bash")));
        assert!(waits(shell("b", format!("cd /work && {wait}").into(), "Bash")));
        assert!(waits(shell("c", format!("~/.local/bin/{wait}").into(), "Bash")));
        // Codex's commands may come as a list of words, and an input that is not JSON as the command itself.
        assert!(waits(shell(
            "d",
            serde_json::json!(["bash", "-lc", wait]),
            "commandExecution"
        )));
        assert!(waits(TranscriptBlock::ToolUse {
            id: Some("e".to_owned()),
            name: "shell".to_owned(),
            input: wait.to_owned(),
            summary: None,
            sent: None,
        }));
        assert!(!waits(shell("f", "gasho-daemon session list".into(), "Bash")));
        assert!(!waits(shell("g", "echo my-gasho-daemon session wait".into(), "Bash")));
        assert!(!waits(shell("h", "gasho-daemon session waiting".into(), "Bash")));
        assert!(!waits(TranscriptBlock::ToolUse {
            id: Some("i".to_owned()),
            name: "Grep".to_owned(),
            input: serde_json::json!({ "pattern": wait }).to_string(),
            summary: None,
            sent: None,
        }));
    }

    // Antigravity's `run_command` (4rtofl/Gasho.GPUI#1289).
    #[test]
    fn a_wait_of_antigravity_is_told_by_its_command_line_when_that_is_a_string() {
        let wait = "gasho-daemon session wait --for 'CI' --then '報告'";
        let of = |line: serde_json::Value| is_wait_input(&serde_json::json!({ "CommandLine": line }).to_string());
        assert!(of(wait.into()));
        assert!(of(format!("cd /work && {wait}").into()));
        assert!(!of("ls -la".into()));
        assert!(!of("gasho-daemon session list".into()));
        // Only a string is a command line.
        assert!(!of(serde_json::json!(["bash", "-lc", wait])));
        assert!(!of(serde_json::json!({ "line": wait })));
        assert!(!of(1.into()));
        assert!(!of(serde_json::Value::Null));
    }

    #[test]
    fn while_claude_works_its_activity_leaves_out_its_waits_says_what_it_said_last_and_the_body_keeps_no_step() {
        let entries = [
            said(User, "リリースまで進めて"),
            entry(Assistant, vec![text("マージします。"), call("a")]),
            result("a"),
            said(Assistant, "リリースを待ちます。\n\n決めたこと：**版は 1.68.0**"),
            entry(
                Assistant,
                vec![shell("w", "gasho-daemon session wait --for x --then y".into(), "Bash")],
            ),
            entry(
                User,
                vec![TranscriptBlock::ToolResult {
                    tool_use_id: Some("w".to_owned()),
                    content: "denied".to_owned(),
                    is_error: true,
                }],
            ),
            said(Assistant, "違う扱いにしたければ教えてください。"),
        ];
        let items = group(&entries);
        let Some(Segment::Turn { items: turn, .. }) = segments(&items, &entries).pop() else {
            panic!("a turn")
        };
        let turn = &items[turn];
        let steps = working_steps(&reply_steps(turn, &entries, true), &entries);
        // The wait is neither shown nor counted, failed or not.
        let names: Vec<String> = (steps.iter())
            .map(|step| match step {
                Step::Said(at) => text_at(*at, &entries).to_owned(),
                Step::Call(call) => format!("call:{}", call.at.entry),
            })
            .collect();
        assert_eq!(
            names,
            [
                "マージします。",
                "call:1",
                "リリースを待ちます。\n\n決めたこと：**版は 1.68.0**",
                "違う扱いにしたければ教えてください。"
            ]
        );
        assert_eq!(
            last_said(&steps, &entries),
            Some("違う扱いにしたければ教えてください。")
        );
        // What it wrote after its last call (the wait left out), whole, for 「いまの様子」 while it waits.
        assert_eq!(
            said_after_calls(&steps, &entries),
            [
                "リリースを待ちます。\n\n決めたこと：**版は 1.68.0**",
                "違う扱いにしたければ教えてください。"
            ]
        );
        assert!(said_after_calls(&[], &entries).is_empty());
        // Its texts and calls are all steps: no row of them is left in the body.
        assert!(working_body(turn, &entries).is_empty());
        // An image Claude made keeps its entry in the body.
        let with_image = [
            said(User, "描いて"),
            entry(Assistant, vec![text("どうぞ"), TranscriptBlock::Image]),
        ];
        let items = group(&with_image);
        let Some(Segment::Turn { items: turn, .. }) = segments(&items, &with_image).pop() else {
            panic!("a turn")
        };
        assert_eq!(working_body(&items[turn], &with_image).len(), 1);
    }

    #[test]
    fn the_heading_of_what_the_agent_wrote_while_it_waits_is_its_first_line_that_says_something_as_words() {
        assert_eq!(
            first_plain_line("リリースを待ちます。\n\n決めたこと：**版は 1.68.0**"),
            "リリースを待ちます。"
        );
        assert_eq!(first_plain_line("\n\n  ## **確認**したこと  \n- a"), "確認したこと");
        assert_eq!(first_plain_line("- [x] `npm test` が通る"), "npm test が通る");
        assert_eq!(
            first_plain_line("1. [PR #12](https://github.com/o/r/pull/12) を _見て_ ~~いない~~"),
            "PR #12 を 見て いない"
        );
        assert_eq!(first_plain_line("> 引用の *文*"), "引用の 文");
        // Fences and rules are skipped; a word with underscores keeps them.
        assert_eq!(first_plain_line("```sh\nsnake_case_name\n```"), "snake_case_name");
        assert_eq!(first_plain_line("---\n* * *\n本文"), "本文");
        assert_eq!(first_plain_line(" \n```\n```"), "");
        // As the expressions match: a longer run of backticks closes only with as many, a heading's marks need a space
        // after them, and emphasis stuck to a word stays.
        assert_eq!(first_plain_line("``a`b`` と `c`"), "a`b と c");
        assert_eq!(first_plain_line("#タグ"), "#タグ");
        assert_eq!(first_plain_line("####### 七つ"), "####### 七つ");
        assert_eq!(first_plain_line("a*b*c と *d*"), "a*b*c と d");
        assert_eq!(first_plain_line("***太字と斜体***"), "太字と斜体");
    }

    // gasho-web's test/reply-turns.test.ts.
    #[test]
    fn a_message_the_person_sent_starts_a_turn_up_to_the_next_one_and_shell_commands_stay_between_turns() {
        let entries = [
            said(Assistant, "前のページの続き"),
            said(User, "テストを流して"),
            entry(Assistant, vec![call("t1")]),
            result("t1"),
            said(Assistant, "流しました。"),
            said(User, "<bash-input>git status</bash-input>"),
            said(User, "<bash-stdout>clean</bash-stdout><bash-stderr></bash-stderr>"),
            said(User, "PR にして"),
            queued(said(User, "タイトルは日本語で")),
            said(Assistant, "作りました。"),
        ];
        let items = group(&entries);
        let segments = segments(&items, &entries);
        // The turn whose message is on an older page; its message and turn; the shell command; a message taken in
        // while Claude worked stays in its turn.
        assert_eq!(
            segments.iter().map(|s| shape(s, &items)).collect::<Vec<_>>(),
            ["turn(1)", "entry", "turn(2)", "shell", "entry", "turn(2)"]
        );
        let Segment::Turn {
            prompt: Some(prompt), ..
        } = &segments[2]
        else {
            panic!("the turn of a message")
        };
        assert_eq!(prompt_text(&entries[*prompt]).as_deref(), Some("テストを流して"));
        assert_eq!(
            segments[0],
            Segment::Turn {
                prompt: None,
                items: 0..1
            }
        );
        // A message with nothing after it yet has an empty turn.
        let waiting = [said(User, "続けて")];
        assert_eq!(
            super::segments(&group(&waiting), &waiting).last(),
            Some(&Segment::Turn {
                prompt: Some(0),
                items: 1..1,
            })
        );
    }

    /// The blocks of each item of `at`, joined: a text by what it says, another by its kind.
    fn kinds(at: &[usize], items: &[Item], entries: &[TranscriptEntry]) -> Vec<String> {
        at.iter()
            .map(|&i| match &items[i] {
                Item::Entry { entry, .. } => (entries[*entry].blocks.iter())
                    .map(|b| match b {
                        TranscriptBlock::Text { text, .. } => text.clone(),
                        TranscriptBlock::ToolUse { .. } => "tool_use".to_owned(),
                        TranscriptBlock::Image => "image".to_owned(),
                        _ => "other".to_owned(),
                    })
                    .collect::<Vec<_>>()
                    .join("+"),
                Item::ToolRun { .. } => "tools".to_owned(),
                _ => "row".to_owned(),
            })
            .collect()
    }

    #[test]
    fn a_card_s_body_leaves_claude_s_own_tool_calls_to_its_activity_and_a_subagent_s_stay_in_it() {
        let entries = [
            said(Assistant, "見ます。"),
            entry(Assistant, vec![call("a")]),
            result("a"),
            entry(Assistant, vec![call("b"), call("c")]),
            entry(Assistant, vec![text("途中です。"), call("d")]),
            sidechain(entry(Assistant, vec![call("e")])),
            said(Assistant, "終わりました。"),
        ];
        let items = group(&entries);
        assert_eq!(
            kinds(&reply_body(&items, &entries), &items, &entries),
            ["見ます。", "途中です。+tool_use", "tool_use", "終わりました。"]
        );
    }

    #[test]
    fn a_card_copies_claude_s_own_texts_and_its_state_follows_the_work_an_interruption_and_an_error_of_the_api() {
        let entries = vec![
            said(Assistant, "## 結果\n\n- 1"),
            sidechain(said(Assistant, "サブエージェントの文")),
            entry(Assistant, vec![call("x")]),
            said(Assistant, "  "),
            said(Assistant, "終わり"),
        ];
        assert_eq!(reply_markdown(&entries), "## 結果\n\n- 1\n\n終わり");
        assert_eq!(reply_status(&entries, false), ReplyStatus::Complete);
        assert_eq!(reply_status(&entries, true), ReplyStatus::Generating);
        let mut interrupted = said(User, "[Request interrupted by user]");
        interrupted.interrupted = true;
        let with = |e: TranscriptEntry| entries.iter().cloned().chain([e]).collect::<Vec<_>>();
        assert_eq!(reply_status(&with(interrupted), false), ReplyStatus::Cancelled);
        assert_eq!(
            reply_status(&with(said(Assistant, " API Error: 529 Overloaded")), false),
            ReplyStatus::Error
        );
        assert_eq!(
            reply_status(&with(said(Assistant, "API Errors")), false),
            ReplyStatus::Complete
        );
    }

    #[test]
    fn the_model_is_named_as_claude_code_names_it_without_default() {
        assert_eq!(model_label(Some("Opus 5.5")).as_deref(), Some("Opus 5.5"));
        assert_eq!(
            model_label(Some("Sonnet 5.5 (default) ")).as_deref(),
            Some("Sonnet 5.5")
        );
        assert_eq!(model_label(Some("Fable (DEFAULT)")).as_deref(), Some("Fable"));
        assert_eq!(model_label(Some("(default)")), None);
        assert_eq!(model_label(Some("日本語")).as_deref(), Some("日本語"));
        assert_eq!(model_label(None), None);
        assert_eq!(prompt_text(&entry(User, vec![TranscriptBlock::Image])), None);
    }

    /// The steps by what they are: a call's id, or the text said.
    fn names(steps: &[Step], entries: &[TranscriptEntry]) -> Vec<String> {
        steps
            .iter()
            .map(|s| match s {
                Step::Call(c) => match &entries[c.at.entry].blocks[c.at.block] {
                    TranscriptBlock::ToolUse { id, .. } => id.clone().unwrap_or_default(),
                    _ => "?".to_owned(),
                },
                Step::Said(at) => match &entries[at.entry].blocks[at.block] {
                    TranscriptBlock::Text { text, .. } => text.clone(),
                    _ => "?".to_owned(),
                },
            })
            .collect()
    }

    #[test]
    fn a_card_s_activity_holds_claude_s_own_calls_and_what_it_said_before_the_last_and_the_body_keeps_the_answer() {
        let entries = [
            said(Assistant, "見ます。"),
            entry(Assistant, vec![call("a")]),
            result("a"),
            entry(Assistant, vec![call("b"), call("c")]),
            entry(Assistant, vec![text("途中です。"), call("d")]),
            sidechain(entry(Assistant, vec![call("e")])),
            sidechain(said(Assistant, "サブエージェントの文")),
            entry(Assistant, vec![text("画像です。"), TranscriptBlock::Image]),
            queued(said(User, "割り込みの追加")),
            said(Assistant, "終わりました。"),
        ];
        let items = group(&entries);
        // Oldest first; a subagent's calls and texts are not Claude's own steps.
        assert_eq!(
            names(&reply_steps(&items, &entries, false), &entries),
            ["見ます。", "a", "b", "c", "途中です。", "d"]
        );
        // The body: the subagent's rows, an entry with an image (its text is a step too), the message taken in, the
        // answer.
        assert_eq!(
            kinds(&activity_body(&items, &entries), &items, &entries),
            [
                "tool_use",
                "サブエージェントの文",
                "画像です。+image",
                "割り込みの追加",
                "終わりました。"
            ]
        );
        // A turn with no tool call keeps all its texts in its body, and has no step.
        let plain = [said(Assistant, "はい。"), said(Assistant, "以上です。")];
        let items = group(&plain);
        assert!(reply_steps(&items, &plain, false).is_empty());
        assert_eq!(activity_body(&items, &plain), [0, 1]);
    }

    #[test]
    fn a_page_s_steps_are_its_entries_own_calls_and_texts_and_while_claude_works_the_texts_after_the_last_call_too() {
        let entries = [
            said(Assistant, "調べます。"),
            entry(Assistant, vec![call("a")]),
            result("a"),
            said(Assistant, "答えです。"),
        ];
        assert_eq!(names(&page_steps(&entries, &[], false), &entries), ["調べます。", "a"]);
        assert_eq!(
            names(&page_steps(&entries, &[], true), &entries),
            ["調べます。", "a", "答えです。"]
        );
        // An answer before a Stop hook kept Claude going is shown whole, not as a step.
        assert_eq!(names(&page_steps(&entries, &[0], false), &entries), ["a"]);
        // A call's state comes with it.
        let Step::Call(a) = page_steps(&entries, &[], false)[1] else {
            panic!("a call")
        };
        assert_eq!(a.result, Some(At { entry: 2, block: 0 }));
        // A page reads entry by entry: an entry the conversation shows as a compaction counts too.
        let mut summary = said(Assistant, "要約");
        summary.compaction = Some("summary".to_owned());
        let entries = [summary, entry(Assistant, vec![call("b")])];
        assert_eq!(names(&page_steps(&entries, &[], false), &entries), ["要約", "b"]);
        assert!(
            reply_steps(&group(&entries), &entries, false)
                .iter()
                .all(|s| matches!(s, Step::Call(_)))
        );
    }

    fn cvp_session(cvp: Option<SessionCvp>) -> SessionInfo {
        SessionInfo {
            model: Some("Opus 5.5 (default)".into()),
            cvp,
            ..SessionInfo::default()
        }
    }

    fn cvp(enabled: bool, tier: Option<&str>, source: &str) -> SessionCvp {
        SessionCvp {
            enabled,
            tier: tier.map(Into::into),
            source: source.into(),
        }
    }

    fn shown(session: &SessionInfo, on: bool) -> Option<String> {
        model_label(session.model.as_deref()).map(|name| cvp_model_label(name, session_cvp(session, on)))
    }

    #[test]
    fn a_session_in_the_cyber_verification_program_says_cvp_after_its_model_while_the_beta_feature_is_on() {
        let on = cvp_session(Some(cvp(true, None, "account")));
        assert_eq!(shown(&on, true).as_deref(), Some("Opus 5.5 CVP"));
        assert_eq!(session_cvp(&on, true).map(cvp_tip).as_deref(), Some("CVP が有効"));
        let refused = cvp_session(Some(cvp(true, Some("defense"), "refusal")));
        assert_eq!(shown(&refused, true).as_deref(), Some("Opus 5.5 CVP"));
        assert_eq!(
            session_cvp(&refused, true).map(cvp_tip).as_deref(),
            Some("CVP（Defense Access）")
        );
        assert_eq!(
            cvp_tip(&cvp(true, Some("red_team"), "refusal")),
            "CVP（Red Team Access）"
        );
        assert_eq!(
            cvp_tip(&cvp(true, Some("specialized"), "refusal")),
            "CVP（Specialized Access）"
        );
        assert_eq!(cvp_tip(&cvp(true, None, "refusal")), "CVP が有効");
        assert_eq!(cvp_tip(&cvp(true, Some("other"), "account")), "CVP が有効");
    }

    #[test]
    fn a_session_off_the_program_or_with_the_beta_feature_off_says_its_model_alone() {
        let off = cvp_session(Some(cvp(false, Some("defense"), "refusal")));
        assert_eq!(shown(&off, true).as_deref(), Some("Opus 5.5"));
        assert_eq!(shown(&cvp_session(None), true).as_deref(), Some("Opus 5.5"));
        let on = cvp_session(Some(cvp(true, None, "account")));
        assert_eq!(shown(&on, false).as_deref(), Some("Opus 5.5"));
        assert_eq!(session_cvp(&on, false), None);
        let codex = SessionInfo {
            agent: Some("codex".into()),
            ..on
        };
        assert_eq!(session_cvp(&codex, true), None);
    }

    // 4rtofl/Gasho.Epic#1069: the program reaches Opus, Sonnet and Mythos alone, so the mark follows the model the
    // session runs, whatever its account says.
    #[test]
    fn only_opus_sonnet_and_mythos_say_cvp_after_their_model() {
        let account = cvp(true, None, "account");
        for name in ["Opus 5.5", "Sonnet 5.5", "Mythos 5.2", "opus 4.8", "SONNET 5"] {
            assert_eq!(cvp_model_label(name, Some(&account)), format!("{name} CVP"));
            assert_eq!(model_cvp(name, Some(&account)), Some(&account));
        }
        for name in ["Fable 5.2", "Haiku 5.5", "Default (recommended)", "", "Op"] {
            assert_eq!(cvp_model_label(name, Some(&account)), name);
            assert_eq!(model_cvp(name, Some(&account)), None);
        }
        let haiku = SessionInfo {
            model: Some("Haiku 5.5".into()),
            ..cvp_session(Some(account.clone()))
        };
        assert_eq!(shown(&haiku, true).as_deref(), Some("Haiku 5.5"));
        let fable = SessionInfo {
            model: Some("Fable 5.2 (default)".into()),
            ..cvp_session(Some(account.clone()))
        };
        assert_eq!(shown(&fable, true).as_deref(), Some("Fable 5.2"));
        let mythos = SessionInfo {
            model: Some("Mythos 5.2".into()),
            ..cvp_session(Some(account))
        };
        assert_eq!(shown(&mythos, true).as_deref(), Some("Mythos 5.2 CVP"));
    }
}
