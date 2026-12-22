// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the transcript shows, in order, as gasho-web's `lib/transcript-items.ts` puts it: Claude Code records each
//! tool call and each result as an entry of its own, so tool calls that come in a row (entries of nothing but calls,
//! the results between them included) are shown together, as one item. A shell-mode command and what it printed, and
//! the two entries of a compaction, are shown together too. Any other entry is an item of its own.

use std::collections::{HashMap, HashSet};

use crate::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};

/// A block of the transcript, by the index of its entry among those given and its index in the entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At {
    pub entry: usize,
    pub block: usize,
}

/// A tool call, with its result when that is loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call {
    pub at: At,
    pub result: Option<At>,
    pub is_error: bool,
    /// Neither Claude nor the person wrote after it: Claude writes nothing while it waits for a result, so a call
    /// without one runs while the session works, and has stopped otherwise (gasho-web's `toolResultsOf`).
    pub awaited: bool,
}

/// What a call shows of how it went, on its line of a timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    Running,
    Success,
    Error,
    /// It will not get its result: it was interrupted, or the session ended.
    Stopped,
}

impl Call {
    /// How it went, while the session is at its work (`working`) or not.
    pub fn state(&self, working: bool) -> CallState {
        match self.result {
            Some(_) if self.is_error => CallState::Error,
            Some(_) => CallState::Success,
            None if working && self.awaited => CallState::Running,
            None => CallState::Stopped,
        }
    }
}

/// What an entry shows, block by block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Its text, or an image: the block's index in the entry.
    Said(usize),
    /// A tool call, in a fold of its own.
    Call(Call),
    /// The files Claude sent with SendUserFile, shown as they are, with the result that says why they could not be.
    Sent { block: usize, error: Option<At> },
    /// A result whose call is not loaded (on an older page), or that names none.
    Result(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// An entry, with what it shows. One that cannot be read, or that marks an interruption, shows that instead.
    Entry { entry: usize, parts: Vec<Part> },
    /// Two or more tool calls in a row, oldest first.
    ToolRun {
        calls: Vec<Call>,
        /// How many of them ended in an error.
        error_count: usize,
        is_sidechain: bool,
    },
    /// A shell-mode command and what it printed. Either can be missing where a page ends between them.
    Shell {
        entry: usize,
        command: Option<String>,
        output: Option<ShellOutput>,
    },
    /// Where Claude Code summarized the conversation, and the summary it goes on from (missing until it is recorded).
    Compaction { entry: usize, summary: Option<String> },
}

impl Item {
    /// The entry the item starts at, for its key and its time.
    pub fn entry(&self) -> usize {
        match self {
            Item::Entry { entry, .. } | Item::Shell { entry, .. } | Item::Compaction { entry, .. } => *entry,
            Item::ToolRun { calls, .. } => calls.first().map_or(0, |c| c.at.entry),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellOutput {
    pub stdout: String,
    pub stderr: String,
}

/// The tool calls among the entries given, and their results (gasho-web's `toolResultsOf`).
struct Calls<'a> {
    called: HashSet<&'a str>,
    results: HashMap<&'a str, At>,
    /// The calls nothing was written after.
    awaited: HashSet<&'a str>,
}

impl<'a> Calls<'a> {
    fn of(entries: &'a [TranscriptEntry]) -> Self {
        let mut calls = Calls {
            called: HashSet::new(),
            results: HashMap::new(),
            awaited: HashSet::new(),
        };
        for (e, entry) in entries.iter().enumerate() {
            let said = entry
                .blocks
                .iter()
                .any(|b| matches!(b, TranscriptBlock::Text { .. } | TranscriptBlock::Image));
            // Claude Code's notes (system entries) are written while a call waits too.
            if !entry.is_sidechain && entry.role != TranscriptRole::System && said {
                calls.awaited.clear();
            }
            for (b, block) in entry.blocks.iter().enumerate() {
                match block {
                    TranscriptBlock::ToolUse { id: Some(id), .. } => {
                        calls.called.insert(id);
                        calls.awaited.insert(id);
                    }
                    TranscriptBlock::ToolResult {
                        tool_use_id: Some(id), ..
                    } => _ = calls.results.insert(id, At { entry: e, block: b }),
                    _ => {}
                }
            }
        }
        calls
    }

    /// Whether the call a result is of is loaded: the result is shown in its fold.
    fn called(&self, id: Option<&str>) -> bool {
        id.is_some_and(|id| self.called.contains(id))
    }

    fn result(&self, id: Option<&str>) -> Option<At> {
        id.and_then(|id| self.results.get(id).copied())
    }

    fn call(&self, at: At, id: Option<&str>, entries: &[TranscriptEntry]) -> Call {
        let result = self.result(id);
        Call {
            at,
            result,
            is_error: result.is_some_and(|r| is_error(&entries[r.entry].blocks[r.block])),
            awaited: id.is_some_and(|id| self.awaited.contains(id)),
        }
    }
}

fn is_error(block: &TranscriptBlock) -> bool {
    matches!(block, TranscriptBlock::ToolResult { is_error: true, .. })
}

/// Every tool call among `entries`, in order, with its result.
pub fn calls(entries: &[TranscriptEntry]) -> Vec<Call> {
    let calls = Calls::of(entries);
    let mut all = Vec::new();
    for (e, entry) in entries.iter().enumerate() {
        for (b, block) in entry.blocks.iter().enumerate() {
            if let TranscriptBlock::ToolUse { id, .. } = block {
                all.push(calls.call(At { entry: e, block: b }, id.as_deref(), entries));
            }
        }
    }
    all
}

/// The items to show for `entries`, in order.
pub fn group(entries: &[TranscriptEntry]) -> Vec<Item> {
    let calls = Calls::of(entries);
    let mut grouper = Grouper::default();
    let mut e = 0;
    while e < entries.len() {
        let entry = &entries[e];
        // One that cannot be drawn says so in its place (it has no blocks, which would leave it out).
        if entry.unreadable {
            grouper.end_run();
            grouper.items.push(Item::Entry {
                entry: e,
                parts: Vec::new(),
            });
            e += 1;
            continue;
        }
        // Results shown in their calls' folds: the results between calls do not break their row.
        if entry.blocks.iter().all(
            |b| matches!(b, TranscriptBlock::ToolResult { tool_use_id, .. } if calls.called(tool_use_id.as_deref())),
        ) {
            e += 1;
            continue;
        }
        if let Some(kind) = entry.compaction.as_deref() {
            grouper.end_run();
            // The summary is recorded right after its mark.
            let next = entries
                .get(e + 1)
                .filter(|n| kind == "mark" && n.compaction.as_deref() == Some("summary"));
            let summary = if kind == "summary" { Some(entry) } else { next };
            grouper.items.push(Item::Compaction {
                entry: e,
                summary: summary.map(text_of),
            });
            e += if next.is_some() { 2 } else { 1 };
            continue;
        }
        if let Some(text) = user_text(entry) {
            let command = shell_command(text);
            let output = command.is_none().then(|| shell_output(text)).flatten();
            if command.is_some() || output.is_some() {
                grouper.end_run();
                // A command's output is recorded right after it.
                let its = command
                    .is_some()
                    .then(|| entries.get(e + 1).and_then(user_text).and_then(shell_output))
                    .flatten();
                let skip = its.is_some();
                grouper.items.push(Item::Shell {
                    entry: e,
                    command: command.map(str::to_owned),
                    output: output.or(its),
                });
                e += if skip { 2 } else { 1 };
                continue;
            }
        }
        if entry
            .blocks
            .iter()
            .all(|b| matches!(b, TranscriptBlock::ToolUse { sent: None, .. }))
        {
            for (b, block) in entry.blocks.iter().enumerate() {
                if let TranscriptBlock::ToolUse { id, .. } = block {
                    let call = calls.call(At { entry: e, block: b }, id.as_deref(), entries);
                    grouper.call(call, entry.is_sidechain);
                }
            }
        } else {
            grouper.end_run();
            grouper.items.push(Item::Entry {
                entry: e,
                parts: parts(e, entries, &calls),
            });
        }
        e += 1;
    }
    grouper.end_run();
    grouper.items
}

/// What entry `e` shows, block by block.
fn parts(e: usize, entries: &[TranscriptEntry], calls: &Calls<'_>) -> Vec<Part> {
    entries[e]
        .blocks
        .iter()
        .enumerate()
        .filter_map(|(b, block)| match block {
            TranscriptBlock::Text { .. } | TranscriptBlock::Image => Some(Part::Said(b)),
            TranscriptBlock::ToolUse { id, sent: Some(_), .. } => Some(Part::Sent {
                block: b,
                error: calls
                    .result(id.as_deref())
                    .filter(|r| is_error(&entries[r.entry].blocks[r.block])),
            }),
            TranscriptBlock::ToolUse { id, .. } => Some(Part::Call(calls.call(
                At { entry: e, block: b },
                id.as_deref(),
                entries,
            ))),
            TranscriptBlock::ToolResult { tool_use_id, .. } => {
                (!calls.called(tool_use_id.as_deref())).then_some(Part::Result(b))
            }
            TranscriptBlock::Unrecognized => None,
        })
        .collect()
}

#[derive(Default)]
struct Grouper {
    items: Vec<Item>,
    run: Vec<Call>,
    sidechain: bool,
}

impl Grouper {
    fn call(&mut self, call: Call, sidechain: bool) {
        if !self.run.is_empty() && self.sidechain != sidechain {
            self.end_run();
        }
        self.sidechain = sidechain;
        self.run.push(call);
    }

    /// The calls in a row, as one item: a call alone is its entry's, which holds nothing else.
    fn end_run(&mut self) {
        let calls = std::mem::take(&mut self.run);
        match calls.as_slice() {
            [] => {}
            [call] => self.items.push(Item::Entry {
                entry: call.at.entry,
                parts: vec![Part::Call(*call)],
            }),
            _ => self.items.push(Item::ToolRun {
                error_count: calls.iter().filter(|c| c.is_error).count(),
                calls,
                is_sidechain: self.sidechain,
            }),
        }
    }
}

/// The text of a user message that is nothing but text, as shell-mode records are.
fn user_text(entry: &TranscriptEntry) -> Option<&str> {
    match entry.blocks.as_ref() {
        [TranscriptBlock::Text { text, .. }] if entry.role == TranscriptRole::User && !entry.is_sidechain => Some(text),
        _ => None,
    }
}

fn text_of(entry: &TranscriptEntry) -> String {
    entry
        .blocks
        .iter()
        .filter_map(|b| match b {
            TranscriptBlock::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The command of a shell-mode input as Claude Code records it (`<bash-input>ls</bash-input>`).
pub fn shell_command(text: &str) -> Option<&str> {
    let rest = text.trim_start().strip_prefix("<bash-input>")?;
    let rest = rest.trim_end();
    Some(rest.strip_suffix("</bash-input>").unwrap_or(rest))
}

/// What a shell-mode command printed, as recorded (`<bash-stdout>…</bash-stdout><bash-stderr>…</bash-stderr>`). A part
/// cut short is kept as it is.
pub fn shell_output(text: &str) -> Option<ShellOutput> {
    let rest = text.trim().strip_prefix("<bash-stdout>")?;
    let Some((stdout, after)) = rest.split_once("</bash-stdout>") else {
        return Some(ShellOutput {
            stdout: rest.to_owned(),
            stderr: String::new(),
        });
    };
    let stderr = after.trim_start().strip_prefix("<bash-stderr>").unwrap_or("");
    let stderr = stderr.split_once("</bash-stderr>").map_or(stderr, |(s, _)| s);
    Some(ShellOutput {
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
    })
}

/// Whether an input is run in Claude Code's shell mode: it starts with "!".
pub fn is_shell_input(text: &str) -> bool {
    text.trim_start().starts_with('!')
}
