//! Claude's replies as cards, a turn to a card (the Beta feature ai-response-cards, 4rtofl/Gasho.Epic#361), as gasho-web's
//! `lib/reply-turns.ts` puts them: what the conversation shows from one message the person sent to the next goes in one
//! card. Here: how the items of the conversation ([`crate::transcript_group`]) are put into turns, and what a card says
//! of its turn.

use std::ops::Range;

use crate::markdown::js_space;
use crate::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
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
    let message = !(e.unreadable || e.interrupted || e.queued || e.is_sidechain) && e.role == TranscriptRole::User;
    (message && !e.blocks.iter().all(|b| matches!(b, TranscriptBlock::ToolResult { .. }))).then_some(*entry)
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
    matches!(&entries[at.entry].blocks[at.block], TranscriptBlock::Text { text } if !text.trim_matches(js_space).is_empty())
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
/// conversation shows otherwise (a compaction's) included. `trailing`: the texts after the last call are steps too (a
/// page while Claude works, whose answer is not shown yet).
pub fn page_steps(entries: &[TranscriptEntry], trailing: bool) -> Vec<Step> {
    let calls = transcript_group::calls(entries);
    let units: Vec<Unit> = (0..entries.len())
        .map(|e| {
            unit_of_entry(e, entries, |b| {
                let at = calls.binary_search_by_key(&(e, b), |c| (c.at.entry, c.at.block));
                at.ok().map(|i| calls[i])
            })
        })
        .collect();
    steps_of(&units, entries, trailing)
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
            TranscriptBlock::Text { text } if !text.trim_matches(js_space).is_empty() => Some(text.as_str()),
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
            TranscriptBlock::Text { text } => Some(text.as_str()),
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
        TranscriptBlock::Text { text: t.to_owned() }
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
                        TranscriptBlock::Text { text } => text.clone(),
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
                    TranscriptBlock::Text { text } => text.clone(),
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
        assert_eq!(names(&page_steps(&entries, false), &entries), ["調べます。", "a"]);
        assert_eq!(
            names(&page_steps(&entries, true), &entries),
            ["調べます。", "a", "答えです。"]
        );
        // A call's state comes with it.
        let Step::Call(a) = page_steps(&entries, false)[1] else {
            panic!("a call")
        };
        assert_eq!(a.result, Some(At { entry: 2, block: 0 }));
        // A page reads entry by entry: an entry the conversation shows as a compaction counts too.
        let mut summary = said(Assistant, "要約");
        summary.compaction = Some("summary".to_owned());
        let entries = [summary, entry(Assistant, vec![call("b")])];
        assert_eq!(names(&page_steps(&entries, false), &entries), ["要約", "b"]);
        assert!(
            reply_steps(&group(&entries), &entries, false)
                .iter()
                .all(|s| matches!(s, Step::Call(_)))
        );
    }
}
