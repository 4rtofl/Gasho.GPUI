//! The conversation a turn at a time, for the session screen of the Beta feature session-paging (4rtofl/Gasho.Epic#312,
//! #402), as gasho-web's `lib/turns.ts` reads it. gasho-daemon lists the turns of the whole conversation
//! ([`TranscriptTurn`]): where each starts, its instruction, and its title once its work is done. The entries loaded
//! are cut where the turns start.

use std::ops::Range;

use crate::state::{SessionStatus, TitleState, TranscriptBlock, TranscriptEntry, TranscriptRole, TranscriptTurn};
use crate::usage::parse_iso;

/// What a turn's tick and page show. `Work`: the latest turn, while Claude works on it. `Wait`: the latest turn,
/// while Claude waits for the person's answer. `None`: one without a title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnState {
    Done,
    Ask,
    Progress,
    Work,
    Wait,
    None,
}

impl TurnState {
    pub fn color(self) -> u32 {
        match self {
            Self::Done => 0x56d364,
            Self::Ask | Self::Wait => 0x79b8ff,
            Self::Work | Self::Progress => 0xe3b341,
            Self::None => 0x8a8a93,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Done => "完了",
            Self::Ask | Self::Wait => "確認",
            Self::Work => "作業中",
            Self::Progress => "途中",
            Self::None => "",
        }
    }

    /// Claude is at work on it, or waits for the person: the latest turn only.
    pub fn live(self) -> bool {
        matches!(self, Self::Work | Self::Wait)
    }
}

/// A turn told on its own (`transcript.turn`) joins the list: one of the same instruction, or starting at the same
/// entry, is replaced.
pub fn with_turn(turns: &mut Vec<TranscriptTurn>, turn: TranscriptTurn) {
    turns.retain(|t| t.uuid != turn.uuid && t.index != turn.index);
    let at = turns.iter().position(|t| t.index > turn.index).unwrap_or(turns.len());
    turns.insert(at, turn);
}

pub fn turn_state(turn: &TranscriptTurn, latest: bool, status: SessionStatus) -> TurnState {
    match (latest, status) {
        (true, SessionStatus::Busy) => TurnState::Work,
        (true, SessionStatus::Waiting) => TurnState::Wait,
        _ => match turn.title.as_ref().map(|t| t.state) {
            Some(TitleState::Done) => TurnState::Done,
            Some(TitleState::Ask) => TurnState::Ask,
            Some(TitleState::Progress) => TurnState::Progress,
            Some(TitleState::Unknown) | None => TurnState::None,
        },
    }
}

/// What a turn is called in the ticks and the list: its title, else the first sentence of its reply, else its
/// instruction.
pub fn heading_of(turn: &TranscriptTurn) -> &str {
    turn.title
        .as_ref()
        .map(|t| t.text.as_str())
        .or(turn.answer.as_deref())
        .unwrap_or(&turn.prompt)
}

/// A pause of this long before a turn shows as a gap among the ticks, and as a line in the list.
pub const GAP_MS: f64 = 3_600_000.;

fn time_of(ts: Option<&str>) -> Option<f64> {
    ts.and_then(parse_iso)
}

/// How long the person paused before turn `i`, when it was an hour or more.
pub fn gap_before(turns: &[TranscriptTurn], i: usize) -> Option<f64> {
    let before = turns.get(i.checked_sub(1)?)?;
    let before = time_of(before.end_ts.as_deref().or(before.ts.as_deref()))?;
    let at = time_of(turns.get(i)?.ts.as_deref())?;
    Some(at - before).filter(|gap| *gap >= GAP_MS)
}

/// Minutes from a turn's instruction to its last entry (at least 1).
pub fn minutes_of(turn: &TranscriptTurn) -> Option<u64> {
    let from = time_of(turn.ts.as_deref())?;
    let to = time_of(turn.end_ts.as_deref())?;
    Some((((to - from) / 60_000.).round() as u64).max(1))
}

/// Where turn `i`'s entries are among those loaded (`start` is the index of the first, `len` how many there are);
/// `None` while some of them are not loaded. The latest turn has all the entries after its start.
pub fn turn_range(turns: &[TranscriptTurn], i: usize, start: u64, len: usize) -> Option<Range<usize>> {
    let turn = turns.get(i)?;
    let from = usize::try_from(turn.index.checked_sub(start)?).ok()?.min(len);
    let to = turns
        .get(i + 1)
        .and_then(|next| next.index.checked_sub(start))
        .map_or(len, |end| usize::try_from(end).map_or(len, |end| end.min(len)));
    Some(from..to.max(from))
}

fn texts(blocks: &[TranscriptBlock]) -> String {
    blocks
        .iter()
        .filter_map(|b| match b {
            TranscriptBlock::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

/// What a page shows of its turn's entries, by their index among them.
#[derive(Debug, Default, PartialEq)]
pub struct PageParts {
    /// The instruction: the person's message. None for a slash or shell command, whose page shows its entries as they
    /// are.
    pub prompt: Option<usize>,
    /// What the person sent during the work, which Claude took in.
    pub added: Vec<usize>,
    /// Where a Stop hook kept Claude from ending the turn and Claude went on, oldest first, each with Claude's last
    /// text before it.
    pub stops: Vec<Option<usize>>,
    /// Claude's last text (after the last stop): the answer the page shows whole.
    pub answer: Option<usize>,
    /// The rest, in order: what 「途中の発言を見る」 opens.
    pub steps: Vec<usize>,
    /// How many of the rest are Claude's texts, and how many tool calls Claude made.
    pub said: usize,
    pub tools: usize,
    /// The tool call made last (its entry and block), while the turn is at work.
    pub last_tool: Option<(usize, usize)>,
}

pub fn page_parts(entries: &[TranscriptEntry], uuid: &str) -> PageParts {
    let own = |e: &TranscriptEntry| !e.is_sidechain;
    let prompt = entries.iter().position(|e| e.uuid == uuid).filter(|&i| {
        let first = &entries[i];
        first.role == TranscriptRole::User
            && !first
                .blocks
                .iter()
                .any(|b| matches!(b, TranscriptBlock::Text { text } if text.trim_start().starts_with("<bash-")))
    });
    let added: Vec<usize> = (0..entries.len())
        .filter(|&i| own(&entries[i]) && entries[i].role == TranscriptRole::User && entries[i].queued)
        .collect();
    let mut stops = vec![];
    let mut answer = None;
    for (i, e) in entries.iter().enumerate() {
        if !own(e) {
            continue;
        }
        if e.stop_blocked {
            // Stops with no text of Claude's between are one.
            if answer.is_some() || stops.is_empty() {
                stops.push(answer);
            }
            answer = None;
        } else if e.role == TranscriptRole::Assistant && !texts(&e.blocks).is_empty() {
            answer = Some(i);
        }
    }
    let steps: Vec<usize> = (0..entries.len())
        .filter(|&i| Some(i) != prompt && Some(i) != answer && !added.contains(&i) && !stops.contains(&Some(i)))
        .collect();
    let mut parts = PageParts {
        prompt,
        added,
        stops,
        answer,
        ..PageParts::default()
    };
    for &i in &steps {
        let e = &entries[i];
        if e.role == TranscriptRole::Assistant && own(e) && !texts(&e.blocks).is_empty() {
            parts.said += 1;
        }
        for (b, block) in e.blocks.iter().enumerate() {
            if let TranscriptBlock::ToolUse { sent: None, .. } = block {
                parts.tools += 1;
                parts.last_tool = Some((i, b));
            }
        }
    }
    parts.steps = steps;
    parts
}

/// The text of an answer to show, without its first line when that is the mark its title was taken from
/// ("✅ 完了: 版を上げた"): the page shows it as the heading already.
pub fn without_mark_line(text: &str) -> &str {
    let rest = text.trim_start();
    let rest = rest.strip_prefix("**").unwrap_or(rest);
    if !rest.starts_with(['✅', '⏳', '❓']) {
        return text;
    }
    let after = rest.split_once('\n').map_or("", |(_, after)| after);
    // The blank lines after it go with it.
    match after.find(|c: char| !c.is_whitespace()) {
        Some(at) => after[..at].rfind('\n').map_or(after, |nl| &after[nl + 1..]),
        None => "",
    }
}

/// The turns of the list: those whose instruction or heading have the words, newest first.
pub fn listed(turns: &[TranscriptTurn], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    (0..turns.len())
        .rev()
        .filter(|&i| {
            q.is_empty()
                || turns[i].prompt.to_lowercase().contains(&q)
                || heading_of(&turns[i]).to_lowercase().contains(&q)
        })
        .collect()
}

/// At most this many ticks: the older ones are in the list.
pub const MAX_TICKS: usize = 100;

/// How wide a tick is drawn, for this many: the row is some 400 px, the ticks 16 px at most and 4 at least.
pub fn tick_width(count: usize) -> f32 {
    (400. / count.max(1) as f32).floor().clamp(4., 16.)
}

/// What the pill over the message box says while an earlier page is shown. `away`: the latest turn and its state when
/// the person left it.
pub fn pill_label(turns: &[TranscriptTurn], state: TurnState, away: Option<&(String, TurnState)>) -> String {
    let n = turns.len();
    match state {
        TurnState::Work => return format!("{n} 件目を作業中 · 見る"),
        TurnState::Wait => return format!("{n} 件目で確認を待っています · 見る"),
        _ => {}
    }
    // It ended since the person left it.
    let ended = away.is_some_and(|(uuid, was)| turns.last().is_none_or(|t| t.uuid != *uuid) || was.live());
    match (ended, state) {
        (true, TurnState::Ask) => format!("{n} 件目で確認 · 見る"),
        (true, _) => format!("{n} 件目が完了 · 見る"),
        _ => format!("最新（{n} 件目）に戻る"),
    }
}

/// A pause, in words: 「2 時間」, 「1 日」.
pub fn pause_text(ms: f64) -> String {
    let hours = (ms / GAP_MS).floor() as u64;
    if hours >= 24 {
        format!("{} 日", hours / 24)
    } else {
        format!("{hours} 時間")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::TurnTitle;

    fn turn(index: u64, uuid: &str, prompt: &str) -> TranscriptTurn {
        TranscriptTurn {
            index,
            uuid: uuid.into(),
            ts: None,
            prompt: prompt.into(),
            end_ts: None,
            answer: None,
            title: None,
        }
    }

    fn titled(mut t: TranscriptTurn, text: &str, state: TitleState) -> TranscriptTurn {
        t.title = Some(TurnTitle {
            text: text.into(),
            state,
            by: "haiku".into(),
        });
        t
    }

    fn entry(uuid: &str, role: TranscriptRole, blocks: Vec<TranscriptBlock>) -> TranscriptEntry {
        TranscriptEntry {
            uuid: uuid.into(),
            ts: None,
            role,
            blocks,
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
        }
    }

    fn text(uuid: &str, role: TranscriptRole, text: &str) -> TranscriptEntry {
        entry(uuid, role, vec![TranscriptBlock::Text { text: text.into() }])
    }

    fn tool(uuid: &str) -> TranscriptEntry {
        entry(
            uuid,
            TranscriptRole::Assistant,
            vec![TranscriptBlock::ToolUse {
                id: None,
                name: "Bash".into(),
                input: "{}".into(),
                summary: None,
                sent: None,
            }],
        )
    }

    #[test]
    fn a_turn_told_on_its_own_replaces_the_one_of_the_same_instruction_or_entry() {
        let mut turns = vec![turn(0, "a", "one"), turn(5, "b", "two")];
        with_turn(&mut turns, titled(turn(5, "b", "two"), "見出し", TitleState::Done));
        assert_eq!(turns.len(), 2);
        assert_eq!(heading_of(&turns[1]), "見出し");
        with_turn(&mut turns, turn(9, "c", "three"));
        with_turn(&mut turns, turn(3, "x", "between"));
        let order: Vec<&str> = turns.iter().map(|t| t.uuid.as_str()).collect();
        assert_eq!(order, ["a", "x", "b", "c"]);
        // The same entry with another uuid (the instruction read again) replaces it too.
        with_turn(&mut turns, turn(9, "c2", "three"));
        assert_eq!(turns.last().unwrap().uuid, "c2");
        assert_eq!(turns.len(), 4);
    }

    #[test]
    fn the_latest_turn_shows_the_work_and_the_others_their_titles() {
        let done = titled(turn(0, "a", "p"), "t", TitleState::Done);
        assert_eq!(turn_state(&done, true, SessionStatus::Busy), TurnState::Work);
        assert_eq!(turn_state(&done, true, SessionStatus::Waiting), TurnState::Wait);
        assert_eq!(turn_state(&done, false, SessionStatus::Busy), TurnState::Done);
        assert_eq!(
            turn_state(&turn(0, "a", "p"), true, SessionStatus::Idle),
            TurnState::None
        );
        let asks = titled(turn(0, "a", "p"), "t", TitleState::Ask);
        assert_eq!(turn_state(&asks, false, SessionStatus::Idle), TurnState::Ask);
    }

    #[test]
    fn a_turn_is_called_by_its_title_else_its_answer_else_its_instruction() {
        let mut t = turn(0, "a", "指示");
        assert_eq!(heading_of(&t), "指示");
        t.answer = Some("回答".into());
        assert_eq!(heading_of(&t), "回答");
        let t = titled(t, "見出し", TitleState::Done);
        assert_eq!(heading_of(&t), "見出し");
    }

    #[test]
    fn a_page_is_cut_from_the_entries_loaded_where_the_turns_start() {
        let turns = vec![turn(10, "a", "1"), turn(14, "b", "2"), turn(20, "c", "3")];
        // Entries 12.. are loaded: the first turn's are not all there.
        assert_eq!(turn_range(&turns, 0, 12, 10), None);
        assert_eq!(turn_range(&turns, 1, 12, 10), Some(2..8));
        // The latest has all the entries after its start.
        assert_eq!(turn_range(&turns, 2, 12, 10), Some(8..10));
        assert_eq!(turn_range(&turns, 3, 12, 10), None);
        // Appended entries not counted yet do not cut a page short.
        assert_eq!(turn_range(&turns, 2, 12, 15), Some(8..15));
    }

    #[test]
    fn a_page_shows_the_instruction_and_the_last_answer_and_counts_the_rest() {
        let mut added = text("q", TranscriptRole::User, "追加");
        added.queued = true;
        let entries = vec![
            text("p", TranscriptRole::User, "直して"),
            text("s1", TranscriptRole::Assistant, "見ます"),
            tool("t1"),
            added,
            tool("t2"),
            text("a", TranscriptRole::Assistant, "直しました"),
        ];
        let parts = page_parts(&entries, "p");
        assert_eq!(parts.prompt, Some(0));
        assert_eq!(parts.added, [3]);
        assert_eq!(parts.answer, Some(5));
        assert_eq!(parts.steps, [1, 2, 4]);
        assert_eq!((parts.said, parts.tools), (1, 2));
        assert_eq!(parts.last_tool, Some((4, 0)));
        assert!(parts.stops.is_empty());
    }

    #[test]
    fn a_shell_command_has_no_instruction_and_a_stop_hook_keeps_the_answer_before_it() {
        let entries = vec![text("p", TranscriptRole::User, "<bash-input>ls</bash-input>")];
        assert_eq!(page_parts(&entries, "p").prompt, None);

        let mut stop = entry("x", TranscriptRole::System, vec![]);
        stop.stop_blocked = true;
        let mut stop2 = stop.clone();
        stop2.uuid = "y".into();
        let entries = vec![
            text("p", TranscriptRole::User, "やって"),
            text("a1", TranscriptRole::Assistant, "終わりました"),
            stop,
            stop2,
            text("a2", TranscriptRole::Assistant, "本当に終わりました"),
        ];
        let parts = page_parts(&entries, "p");
        // Two stops with no text between are one.
        assert_eq!(parts.stops, [Some(1)]);
        assert_eq!(parts.answer, Some(4));
        assert_eq!(parts.steps, [2, 3]);
    }

    #[test]
    fn the_list_narrows_by_the_instruction_and_the_heading_newest_first() {
        let turns = vec![
            turn(0, "a", "Fix the Build"),
            titled(turn(3, "b", "テストを足す"), "試験の追加", TitleState::Done),
            turn(7, "c", "README を直す"),
        ];
        assert_eq!(listed(&turns, ""), [2, 1, 0]);
        assert_eq!(listed(&turns, "  build "), [0]);
        assert_eq!(listed(&turns, "試験"), [1]);
        assert_eq!(listed(&turns, "テスト"), [1]);
        assert_eq!(listed(&turns, "readme"), [2]);
        assert!(listed(&turns, "なし").is_empty());
    }

    #[test]
    fn a_pause_of_an_hour_shows_between_the_turns() {
        let mut a = turn(0, "a", "1");
        a.ts = Some("2026-12-11T09:00:00Z".into());
        a.end_ts = Some("2026-12-11T09:10:00Z".into());
        let mut b = turn(3, "b", "2");
        b.ts = Some("2026-12-11T10:10:00Z".into());
        let mut c = turn(5, "c", "3");
        c.ts = Some("2026-12-11T10:20:00Z".into());
        let turns = [a, b, c];
        assert_eq!(gap_before(&turns, 0), None);
        assert_eq!(gap_before(&turns, 1), Some(GAP_MS));
        assert_eq!(gap_before(&turns, 2), None);
        assert_eq!(minutes_of(&turns[0]), Some(10));
        assert_eq!(pause_text(GAP_MS * 25.), "1 日");
    }

    #[test]
    fn the_mark_line_the_title_came_from_is_left_out() {
        assert_eq!(without_mark_line("✅ 完了: 直した\n\n本文"), "本文");
        assert_eq!(without_mark_line("**⏳ 途中**\n続き"), "続き");
        assert_eq!(without_mark_line("本文\n✅"), "本文\n✅");
        assert_eq!(without_mark_line("❓ 確認"), "");
    }

    #[test]
    fn ticks_are_narrower_for_more_turns_and_the_pill_says_what_became_of_the_latest() {
        assert_eq!(tick_width(1), 16.);
        assert_eq!(tick_width(50), 8.);
        assert_eq!(tick_width(500), 4.);
        let turns = vec![turn(0, "a", "1"), turn(3, "b", "2")];
        assert_eq!(pill_label(&turns, TurnState::Work, None), "2 件目を作業中 · 見る");
        assert_eq!(pill_label(&turns, TurnState::Done, None), "最新（2 件目）に戻る");
        let away = ("b".to_owned(), TurnState::Work);
        assert_eq!(pill_label(&turns, TurnState::Done, Some(&away)), "2 件目が完了 · 見る");
        let away = ("a".to_owned(), TurnState::Done);
        assert_eq!(pill_label(&turns, TurnState::Ask, Some(&away)), "2 件目で確認 · 見る");
    }
}
