//! The conversation a turn at a time, for the session screen of the Beta feature session-paging (4rtofl/Gasho.Epic#312,
//! #402), as gasho-web's `lib/turns.ts` reads it. gasho-daemon lists the turns of the whole conversation
//! ([`TranscriptTurn`]): where each starts, its instruction, and its title once its work is done. The entries loaded
//! are cut where the turns start. The skills used in a turn are found in its entries, for their tags (the Beta
//! feature skill-tags, 4rtofl/Gasho.Epic#322, #405).

use std::borrow::Cow;
use std::ops::Range;

use crate::state::{
    SessionStatus, SkillInfo, TitleState, TranscriptBlock, TranscriptEntry, TranscriptRole, TranscriptTurn,
};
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

/// `typed`: the turn began with a skill typed after "/" ([`typed_skill`]), whose note is its instruction.
pub fn page_parts(entries: &[TranscriptEntry], uuid: &str, typed: bool) -> PageParts {
    let own = |e: &TranscriptEntry| !e.is_sidechain;
    let prompt = entries.iter().position(|e| e.uuid == uuid).filter(|&i| {
        let first = &entries[i];
        let message = first.role == TranscriptRole::User
            && !first
                .blocks
                .iter()
                .any(|b| matches!(b, TranscriptBlock::Text { text } if text.trim_start().starts_with("<bash-")));
        message || typed && first.role == TranscriptRole::System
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

/// The tool Claude Code runs a skill with: its input is `{ skill, args }`, its result "Launching skill: <name>".
pub const SKILL_TOOL: &str = "Skill";

/// The skill and its arguments in the input of a call of [`SKILL_TOOL`]. An input longer than gasho-daemon's limit is
/// cut and no longer parses: the name is read from what is left.
pub fn skill_call(input: &str) -> Option<(String, String)> {
    if let Ok(call) = serde_json::from_str::<serde_json::Value>(input) {
        let skill = call.get("skill")?.as_str().filter(|s| !s.is_empty())?;
        let args = call.get("args").and_then(|a| a.as_str()).unwrap_or("").trim();
        return Some((skill.to_owned(), args.to_owned()));
    }
    let mut rest = input;
    while let Some(at) = rest.find("\"skill\"") {
        rest = &rest[at + "\"skill\"".len()..];
        let Some(value) = rest.trim_start().strip_prefix(':').map(str::trim_start) else {
            continue;
        };
        let Some(value) = value.strip_prefix('"') else {
            continue;
        };
        let name = &value[..value.find(['"', '\\']).unwrap_or(value.len())];
        if !name.is_empty() && value[name.len()..].starts_with('"') {
            return Some((name.to_owned(), String::new()));
        }
    }
    None
}

/// What a call of [`SKILL_TOOL`] says on its line, in place of its input: "pr-draft --repo Gasho.Web". None for
/// another tool.
pub fn skill_line(name: &str, input: &str) -> Option<String> {
    let (skill, args) = skill_call(input).filter(|_| name == SKILL_TOOL)?;
    Some(if args.is_empty() {
        skill
    } else {
        format!("{skill} {args}")
    })
}

/// What the result of a call of [`SKILL_TOOL`] says ("Launching skill: pr-draft"), in words: "pr-draft を始めました"
/// (`skillResultText`); any other result as it is.
pub fn skill_result_text(content: &str) -> Cow<'_, str> {
    let launched = content
        .trim_start_matches(crate::markdown::js_space)
        .strip_prefix("Launching skill:")
        .map(|rest| rest.trim_matches(crate::markdown::js_space))
        .filter(|name| !name.is_empty());
    match launched {
        Some(name) => format!("{name} を始めました").into(),
        None => content.into(),
    }
}

/// The skill called `name` among the session's. A plugin's skill is listed with its plugin's name before it
/// ("gasho:launch-gasho-session"): a name without it is the one listed skill that ends so, if only one does. A name
/// not listed (a command of Claude Code's own, "/model") is none.
pub fn find_skill<'a>(skills: &'a [SkillInfo], name: &str) -> Option<&'a SkillInfo> {
    if let Some(listed) = skills.iter().find(|k| k.name == name) {
        return Some(listed);
    }
    if name.contains(':') {
        return None;
    }
    let suffix = format!(":{name}");
    let mut found = skills.iter().filter(|k| k.name.ends_with(&suffix));
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// Who used a skill: the person, typing it after "/", or Claude, running it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillBy {
    Person,
    Claude,
}

/// A skill used in a turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillUse<'a> {
    pub skill: &'a SkillInfo,
    pub args: String,
    pub by: SkillBy,
}

/// The skill a note of a typed slash command ("/impl-review 245") ran, with its arguments; none for one not listed.
pub fn typed_skill<'a>(entry: &TranscriptEntry, skills: &'a [SkillInfo]) -> Option<SkillUse<'a>> {
    let [TranscriptBlock::Text { text }] = entry.blocks.as_ref() else {
        return None;
    };
    if entry.role != TranscriptRole::System {
        return None;
    }
    let typed = text.trim().strip_prefix('/')?;
    let (name, args) = typed.split_once(char::is_whitespace).unwrap_or((typed, ""));
    if name.is_empty() {
        return None;
    }
    Some(SkillUse {
        skill: find_skill(skills, name)?,
        args: args.trim().to_owned(),
        by: SkillBy::Person,
    })
}

/// The skills used in a turn's entries, in order: typed after "/" by the person, or run by Claude.
pub fn skill_uses<'a>(entries: &[TranscriptEntry], skills: &'a [SkillInfo]) -> Vec<SkillUse<'a>> {
    let mut uses = vec![];
    for e in entries.iter().filter(|e| !e.is_sidechain) {
        if let Some(typed) = typed_skill(e, skills) {
            uses.push(typed);
            continue;
        }
        for block in &e.blocks {
            if let TranscriptBlock::ToolUse {
                name,
                input,
                sent: None,
                ..
            } = block
                && name == SKILL_TOOL
                && let Some((skill, args)) = skill_call(input)
                && let Some(skill) = find_skill(skills, &skill)
            {
                uses.push(SkillUse {
                    skill,
                    args,
                    by: SkillBy::Claude,
                });
            }
        }
    }
    uses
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

/// The commands that, sent to a stopped session, begin no turn of their own (gasho-web's `NO_TURN`).
const NO_TURN: [&str; 5] = ["/model", "/effort", "/rename", "/name", "/clear"];

/// Whether a message sent to a stopped session begins a turn of its own.
pub fn begins_turn(text: &str) -> bool {
    !NO_TURN.contains(&text.split_whitespace().next().unwrap_or(""))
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

    // gasho-web's `beginsTurn`: a command that only changes the session begins no page of its own.
    #[test]
    fn a_message_begins_a_turn_but_a_command_that_only_changes_the_session() {
        for text in [
            "直して",
            "  /model opus",
            "/effort high",
            "/rename 名前",
            "/name x",
            "/clear",
        ] {
            assert_eq!(begins_turn(text), !text.trim().starts_with('/'), "{text}");
        }
        assert!(begins_turn("/review"));
        assert!(begins_turn("/models"));
        assert!(begins_turn("!ls"));
        assert!(begins_turn(""));
    }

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
            blocks: blocks.into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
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
        let parts = page_parts(&entries, "p", false);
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
        assert_eq!(page_parts(&entries, "p", false).prompt, None);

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
        let parts = page_parts(&entries, "p", false);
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

    fn skill(name: &str) -> SkillInfo {
        SkillInfo {
            name: name.into(),
            description: None,
        }
    }

    fn call(uuid: &str, name: &str, input: &str) -> TranscriptEntry {
        entry(
            uuid,
            TranscriptRole::Assistant,
            vec![TranscriptBlock::ToolUse {
                id: None,
                name: name.into(),
                input: input.into(),
                summary: None,
                sent: None,
            }],
        )
    }

    fn names<'a>(uses: &'a [SkillUse<'a>]) -> Vec<(&'a str, &'a str, SkillBy)> {
        uses.iter()
            .map(|u| (u.skill.name.as_str(), u.args.as_str(), u.by))
            .collect()
    }

    #[test]
    fn a_skill_call_is_read_from_its_input_even_when_cut() {
        assert_eq!(
            skill_call(r#"{"skill":"pr-draft","args":" --repo Gasho.Web "}"#),
            Some(("pr-draft".into(), "--repo Gasho.Web".into()))
        );
        assert_eq!(skill_call(r#"{"skill":"pdf"}"#), Some(("pdf".into(), String::new())));
        assert_eq!(skill_call(r#"{"skill":"","args":"x"}"#), None);
        assert_eq!(skill_call(r#"{"command":"ls"}"#), None);
        // Cut by gasho-daemon's limit: the name is read from what is left.
        assert_eq!(
            skill_call(r#"{"skill" : "gasho:launch-gasho-session","args":"とても長い"#),
            Some(("gasho:launch-gasho-session".into(), String::new()))
        );
        assert_eq!(skill_call(r#"{"skill":"pr-dra"#), None);
        assert_eq!(
            skill_line(SKILL_TOOL, r#"{"skill":"pr-draft","args":"--repo Gasho.Web"}"#).as_deref(),
            Some("pr-draft --repo Gasho.Web")
        );
        assert_eq!(skill_line(SKILL_TOOL, r#"{"skill":"pdf"}"#).as_deref(), Some("pdf"));
        assert_eq!(skill_line("Bash", r#"{"skill":"pdf"}"#), None);
    }

    #[test]
    fn a_skill_is_found_by_its_name_or_by_the_one_plugin_skill_that_ends_so() {
        let skills = [
            skill("impl-review"),
            skill("gasho:launch-gasho-session"),
            skill("a:pdf"),
            skill("b:pdf"),
        ];
        assert_eq!(find_skill(&skills, "impl-review").unwrap().name, "impl-review");
        assert_eq!(
            find_skill(&skills, "launch-gasho-session").unwrap().name,
            "gasho:launch-gasho-session"
        );
        assert_eq!(
            find_skill(&skills, "gasho:launch-gasho-session").unwrap().name,
            "gasho:launch-gasho-session"
        );
        // Two plugins have it: which one is not known.
        assert_eq!(find_skill(&skills, "pdf"), None);
        assert_eq!(find_skill(&skills, "other:impl-review"), None);
        assert_eq!(find_skill(&skills, "model"), None);
    }

    #[test]
    fn the_skills_used_in_a_turn_are_those_typed_and_those_claude_ran_in_order() {
        let skills = [skill("impl-review"), skill("gasho:launch-gasho-session"), skill("pdf")];
        let mut sidechain = call("x", SKILL_TOOL, r#"{"skill":"pdf"}"#);
        sidechain.is_sidechain = true;
        let entries = vec![
            text("p", TranscriptRole::System, "/impl-review  245 "),
            call("c1", SKILL_TOOL, r#"{"skill":"launch-gasho-session","args":"--cwd ."}"#),
            tool("t1"),
            sidechain,
            // Not one of the session's skills, nor a skill's call.
            call("c2", SKILL_TOOL, r#"{"skill":"unknown"}"#),
            call("c3", "Bash", r#"{"skill":"pdf"}"#),
            call("c4", SKILL_TOOL, r#"{"skill":"pdf"}"#),
            text("a", TranscriptRole::Assistant, "終わりました"),
        ];
        assert_eq!(
            names(&skill_uses(&entries, &skills)),
            [
                ("impl-review", "245", SkillBy::Person),
                ("gasho:launch-gasho-session", "--cwd .", SkillBy::Claude),
                ("pdf", "", SkillBy::Claude),
            ]
        );
        // A turn that used none.
        assert!(skill_uses(&entries[2..3], &skills).is_empty());
        assert!(skill_uses(&entries, &[]).is_empty());
    }

    #[test]
    fn a_typed_skill_is_the_page_s_instruction_and_a_command_not_listed_is_not() {
        let skills = [skill("impl-review")];
        let typed = text("p", TranscriptRole::System, "/impl-review");
        assert_eq!(
            names(&[typed_skill(&typed, &skills).unwrap()]),
            [("impl-review", "", SkillBy::Person)]
        );
        assert_eq!(
            typed_skill(&text("p", TranscriptRole::System, "/model opus"), &skills),
            None
        );
        assert_eq!(
            typed_skill(&text("p", TranscriptRole::User, "/impl-review"), &skills),
            None
        );
        assert_eq!(
            typed_skill(&text("p", TranscriptRole::System, "impl-review"), &skills),
            None
        );
        assert_eq!(
            typed_skill(&text("p", TranscriptRole::System, "/ impl-review"), &skills),
            None
        );

        let entries = vec![typed, text("a", TranscriptRole::Assistant, "見ました")];
        // Without the skills read, a slash command shows its entries as they are.
        assert_eq!(page_parts(&entries, "p", false).prompt, None);
        assert_eq!(page_parts(&entries, "p", true).prompt, Some(0));
    }

    #[test]
    fn a_skill_s_result_says_in_words_that_it_began() {
        assert_eq!(skill_result_text("Launching skill: pr-draft"), "pr-draft を始めました");
        assert_eq!(
            skill_result_text("  Launching skill:   pr draft \n"),
            "pr draft を始めました"
        );
        assert_eq!(skill_result_text("Launching skill:  "), "Launching skill:  ");
        assert_eq!(skill_result_text("done"), "done");
    }
}
