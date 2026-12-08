//! What the transcript shows, in order, as gasho-web's `lib/transcript-items.ts` puts it: Claude Code records each
//! tool call and each result as an entry of its own, so tool calls that come in a row (the results between them
//! included) are shown together, as one item. A shell-mode command and what it printed, and the two entries of a
//! compaction, are shown together too.

use std::collections::HashMap;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// The text and images of an entry (none, when it only marks an interruption).
    Message { entry: usize, blocks: Vec<usize> },
    /// A tool call alone.
    SingleTool(Call),
    /// Two or more tool calls in a row, oldest first.
    ToolRun {
        calls: Vec<Call>,
        /// How many of them ended in an error.
        error_count: usize,
        is_sidechain: bool,
    },
    /// The files Claude sent with SendUserFile, shown as they are.
    SentFiles(At),
    /// A result whose call is not loaded (on an older page), or that names none.
    OrphanResult(At),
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
            Item::Message { entry, .. } | Item::Shell { entry, .. } | Item::Compaction { entry, .. } => *entry,
            Item::SingleTool(call) => call.at.entry,
            Item::ToolRun { calls, .. } => calls.first().map_or(0, |c| c.at.entry),
            Item::SentFiles(at) | Item::OrphanResult(at) => at.entry,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellOutput {
    pub stdout: String,
    pub stderr: String,
}

/// The items to show for `entries`, in order.
pub fn group(entries: &[TranscriptEntry]) -> Vec<Item> {
    let mut results: HashMap<&str, At> = HashMap::new();
    let mut called = std::collections::HashSet::new();
    let mut sent = std::collections::HashSet::new();
    for (e, entry) in entries.iter().enumerate() {
        for (b, block) in entry.blocks.iter().enumerate() {
            match block {
                TranscriptBlock::ToolUse {
                    id: Some(id),
                    sent: Some(_),
                    ..
                } => _ = sent.insert(id.as_str()),
                TranscriptBlock::ToolUse { id: Some(id), .. } => _ = called.insert(id.as_str()),
                TranscriptBlock::ToolResult {
                    tool_use_id: Some(id), ..
                } => _ = results.insert(id.as_str(), At { entry: e, block: b }),
                _ => {}
            }
        }
    }
    let mut grouper = Grouper::default();
    let mut e = 0;
    while e < entries.len() {
        let entry = &entries[e];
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
        let mut message = Vec::new();
        for (b, block) in entry.blocks.iter().enumerate() {
            let at = At { entry: e, block: b };
            match block {
                TranscriptBlock::ToolUse { sent: Some(_), .. } => {
                    grouper.end_message(e, &mut message);
                    grouper.end_run();
                    grouper.items.push(Item::SentFiles(at));
                }
                TranscriptBlock::ToolUse { id, .. } => {
                    grouper.end_message(e, &mut message);
                    let result = id.as_deref().and_then(|id| results.get(id).copied());
                    let is_error = result.is_some_and(|r| {
                        matches!(
                            entries[r.entry].blocks[r.block],
                            TranscriptBlock::ToolResult { is_error: true, .. }
                        )
                    });
                    grouper.call(Call { at, result, is_error }, entry.is_sidechain);
                }
                // Shown in its call's fold; the results between calls do not break their row. Files sent show as
                // themselves: only the error of sending them stays to see.
                TranscriptBlock::ToolResult {
                    tool_use_id: Some(id),
                    is_error,
                    ..
                } if called.contains(id.as_str()) || (sent.contains(id.as_str()) && !is_error) => {}
                TranscriptBlock::ToolResult { .. } => {
                    grouper.end_message(e, &mut message);
                    grouper.end_run();
                    grouper.items.push(Item::OrphanResult(at));
                }
                TranscriptBlock::Text { .. } | TranscriptBlock::Image => {
                    grouper.end_run();
                    message.push(b);
                }
                TranscriptBlock::Unrecognized => {}
            }
        }
        if !message.is_empty() || entry.interrupted {
            grouper.end_run();
            grouper.items.push(Item::Message {
                entry: e,
                blocks: message,
            });
        }
        e += 1;
    }
    grouper.end_run();
    grouper.items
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

    fn end_run(&mut self) {
        let calls = std::mem::take(&mut self.run);
        match calls.len() {
            0 => {}
            1 => self.items.push(Item::SingleTool(calls[0])),
            _ => self.items.push(Item::ToolRun {
                error_count: calls.iter().filter(|c| c.is_error).count(),
                calls,
                is_sidechain: self.sidechain,
            }),
        }
    }

    /// The text of the entry before a call or files in it: an item of its own, before them.
    fn end_message(&mut self, entry: usize, message: &mut Vec<usize>) {
        if !message.is_empty() {
            self.end_run();
            self.items.push(Item::Message {
                entry,
                blocks: std::mem::take(message),
            });
        }
    }
}

/// The text of a user message that is nothing but text, as shell-mode records are.
fn user_text(entry: &TranscriptEntry) -> Option<&str> {
    match entry.blocks.as_slice() {
        [TranscriptBlock::Text { text }] if entry.role == TranscriptRole::User && !entry.is_sidechain => Some(text),
        _ => None,
    }
}

fn text_of(entry: &TranscriptEntry) -> String {
    entry
        .blocks
        .iter()
        .filter_map(|b| match b {
            TranscriptBlock::Text { text } => Some(text.as_str()),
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
