// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions an orchestrator hands work to with its tool `orchestration_delegate` (4rtofl/Gasho.Epic#1941): which of
//! them its conversation shows and what is said of each, those with a tab beside its own ([`tabs`]), those stopped from
//! here ([`Stops`]), what a call of the tool answered ([`tasks`]), and those a turn used ([`used`]).

use std::cmp::Ordering;
use std::collections::HashMap;

pub use gasho_gpui_protocol::orchestration::subtasks::*;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::state::{MachineInfo, Machines, SessionInfo, SessionStatus, TurnFailure, display_name, living_parent_id};
use crate::working;

/// What a subtask does, as its rows say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    /// It asks its person.
    Asking,
    Working,
    /// Stopped from here, its outcome not told yet: Claude Code's takes half a minute.
    Stopped,
    Ended(Outcome),
}

impl Doing {
    /// What the subtask `session` does, `stop` the stop of it sent from here.
    fn of(session: &SessionInfo, subtask: &Subtask, stop: Option<&Stop>) -> Self {
        match subtask.outcome {
            Some(outcome) => Self::Ended(outcome),
            None if stop.is_some_and(Stop::is_over) => Self::Stopped,
            None if asks(session) => Self::Asking,
            None => Self::Working,
        }
    }

    /// It is not over: the orchestrator's conversation lists it.
    fn at_work(self) -> bool {
        matches!(self, Self::Asking | Self::Working)
    }
}

/// What is shown of a subtask, in the rows of its orchestrator's conversation and at the head of its panel.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub session_id: String,
    /// The sessions that had the work, [`Subtask::first_session_id`] and those another took over from among them, by
    /// which what a call answered is told to be of it.
    sessions: Vec<String>,
    /// The orchestrator it is of now: another once it was handed over.
    orchestrator: Option<String>,
    pub agent: String,
    pub name: String,
    pub doing: Doing,
    pub failure: Option<TurnFailure>,
    /// The tool it uses now, with what it is used on.
    pub tool: Option<String>,
    /// Since when it is at it (ms since the epoch).
    pub since: Option<f64>,
    /// A stop of it is on its way.
    pub stopping: bool,
    /// Why it could not be stopped.
    pub error: Option<String>,
}

impl Row {
    /// It is not over: the orchestrator's conversation lists it.
    pub fn at_work(&self) -> bool {
        self.doing.at_work()
    }
}

/// The folder of the worktree `session` is in.
fn folder(session: &SessionInfo) -> &str {
    session.worktree.as_ref().map_or(&session.cwd, |w| &w.path)
}

/// The orchestrator the subtask `session` is beside, in the same worktree: none of one pinned, or whose orchestrator is
/// gone.
pub fn orchestrator_beside<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a SessionInfo> {
    let launched_by = (session.launched_by.as_ref()).filter(|_| session.subtask.is_some() && !session.pinned)?;
    (machine.sessions.iter()).find(|s| s.session_id == launched_by.session_id && folder(s) == folder(session))
}

/// Whether the tabs of a worktree have `session`: not a subtask beside its orchestrator, whose conversation shows it.
pub fn in_tabs(machine: &MachineInfo, session: &SessionInfo) -> bool {
    orchestrator_beside(machine, session).is_none()
}

/// How many subtasks have tabs beside their orchestrator's.
const TABS: usize = 3;

/// The subtasks beside the tab of their orchestrator, in the order its conversation lists them.
#[derive(Debug, Default)]
pub struct Tabs<'a> {
    /// Those with a tab of their own.
    pub shown: Vec<&'a SessionInfo>,
    /// The others, at work too, with what each does.
    pub more: Vec<(&'a SessionInfo, Doing)>,
}

/// The subtasks on `machine` with a place beside their orchestrator's tab, by the orchestrator's id, whichever worktree
/// they are in: those at work which are not pinned, and the one `open` over the whole window, which is always among those
/// with a tab. Each time the tabs are drawn: unlike [`rows`], it does not go over the hook events.
pub fn tabs<'a>(machine: &'a MachineInfo, stops: &Stops, open: Option<&str>) -> HashMap<&'a str, Tabs<'a>> {
    let is_open = |session: &SessionInfo| open == Some(session.session_id.as_str());
    let mut beside: HashMap<&str, Vec<(&SessionInfo, Doing)>> = HashMap::new();
    for session in &machine.sessions {
        let (Some(subtask), Some(by)) = (&session.subtask, &session.launched_by) else {
            continue;
        };
        let doing = Doing::of(session, subtask, stops.of(&machine.id, &session.session_id));
        let goes_on = subtask.replaced_by.is_none() && doing.at_work();
        let listed = session.managed && machine.lists(session);
        if !session.pinned && (is_open(session) || goes_on && listed) {
            let all = beside.entry(by.session_id.as_str()).or_default();
            all.push((session, doing));
        }
    }
    (beside.into_iter())
        .map(|(orchestrator, mut all)| {
            all.sort_by(|(a, _), (b, _)| listed_before(a, b));
            if let Some(at) = all.iter().position(|(session, _)| is_open(session))
                && at >= TABS
            {
                let open = all.remove(at);
                all.insert(TABS - 1, open);
            }
            let more = all.split_off(all.len().min(TABS));
            let shown = all.into_iter().map(|(session, _)| session).collect();
            (orchestrator, Tabs { shown, more })
        })
        .collect()
}

/// The order subtasks are listed in: the ones that ask first, then as they started.
fn listed_before(a: &SessionInfo, b: &SessionInfo) -> Ordering {
    let started = |s: &SessionInfo| s.started_at.unwrap_or(0.);
    (asks(b).cmp(&asks(a)))
        .then_with(|| started(a).total_cmp(&started(b)))
        .then_with(|| a.session_id.cmp(&b.session_id))
}

/// The subtasks on `machine`, but those another took over: the ones that ask first, then in the order they started.
pub fn rows(machine: &MachineInfo, machines: &Machines, stops: &Stops) -> Vec<Row> {
    let mut by_first: HashMap<&str, Vec<&String>> = HashMap::new();
    let mut sessions = Vec::new();
    for session in &machine.sessions {
        let parent = living_parent_id(machine, session);
        if session.subtask.is_none() && parent.is_none() {
            continue;
        }
        let failure = if machines.stopped_by_error(machine, session) {
            machines.failure_of(&machine.id, &session.session_id).cloned()
        } else {
            None
        };
        if let Some(subtask) = &session.subtask {
            by_first
                .entry(subtask.first_session_id.as_str())
                .or_default()
                .push(&session.session_id);
            if subtask.replaced_by.is_some() {
                continue;
            }
        } else if failure.is_none() {
            continue;
        }
        sessions.push((session, parent, failure));
    }
    sessions.sort_by(|(a, ..), (b, ..)| listed_before(a, b));
    (sessions.into_iter())
        .map(|(session, parent, failure)| {
            let stop = stops.of(&machine.id, &session.session_id);
            let work = working::shown(machine, session, &machines.events, &[]);
            let first = session
                .subtask
                .as_ref()
                .map_or(&session.session_id, |s| &s.first_session_id);
            let had = by_first.get(first.as_str()).into_iter().flatten().copied();
            Row {
                session_id: session.session_id.clone(),
                sessions: std::iter::once(first).chain(had).cloned().collect(),
                orchestrator: parent.map(str::to_owned),
                agent: session.agent().to_owned(),
                name: display_name(session),
                doing: match &session.subtask {
                    Some(subtask) if failure.is_none() => Doing::of(session, subtask, stop),
                    _ => Doing::Ended(Outcome::Failed),
                },
                failure,
                tool: work.and_then(|work| work.tool),
                since: session.work.as_ref().map(|work| work.started_at).or(session.started_at),
                stopping: stop.is_some_and(|stop| matches!(stop.is, Is::Sent { .. } | Is::Taken { idle: false })),
                error: stop.and_then(|stop| match &stop.is {
                    Is::Refused(error) => Some(error.clone()),
                    _ => None,
                }),
            }
        })
        .collect()
}

/// Those of `rows` the conversation of the orchestrator `session` lists.
pub fn at_work<'a>(rows: &'a [Row], session: &str) -> impl Iterator<Item = &'a Row> + use<'a> {
    let session = session.to_owned();
    rows.iter()
        .filter(move |row| row.at_work() && row.orchestrator.as_deref() == Some(session.as_str()))
}

pub fn failed<'a>(rows: &'a [Row], session: &str) -> impl Iterator<Item = &'a Row> + use<'a> {
    let session = session.to_owned();
    rows.iter()
        .filter(move |row| row.failure.is_some() && row.orchestrator.as_deref() == Some(session.as_str()))
}

fn asks(session: &SessionInfo) -> bool {
    session.status == SessionStatus::Waiting || !session.permission_requests.is_empty()
}

/// The stops of subtasks sent from here (`session.interrupt`), by their working servers and ids, until how each went is
/// told: gasho-daemon tells it of Claude Code's only half a minute after they stop.
#[derive(Debug, Default)]
pub struct Stops(HashMap<(String, String), Stop>);

#[derive(Debug)]
struct Stop {
    /// The work it was sent in, as `SessionWork.started_at` tells it.
    work: Option<f64>,
    is: Is,
}

#[derive(Debug)]
enum Is {
    Sent { request_id: String },
    Taken { idle: bool },
    Refused(String),
}

impl Stop {
    fn is_over(&self) -> bool {
        matches!(self.is, Is::Taken { idle: true })
    }
}

impl Stops {
    fn of(&self, machine: &str, session: &str) -> Option<&Stop> {
        self.0.get(&(machine.to_owned(), session.to_owned()))
    }

    /// Whether a stop of `session` can be sent: none is on its way.
    pub fn can_send(&self, machine: &str, session: &str) -> bool {
        (self.of(machine, session)).is_none_or(|stop| matches!(stop.is, Is::Refused(_)))
    }

    /// The stop `request_id` was sent to `session`, or why it could not be.
    pub fn sent(&mut self, machine: &str, session: &SessionInfo, request_id: Result<String, String>) {
        let stop = Stop {
            work: session.work.as_ref().map(|work| work.started_at),
            is: match request_id {
                Ok(request_id) => Is::Sent { request_id },
                Err(error) => Is::Refused(error),
            },
        };
        self.0.insert((machine.to_owned(), session.session_id.clone()), stop);
    }

    /// Takes the answer to `request_id`: `error`, why it was refused. Whether it was of one of these.
    pub fn answered(&mut self, request_id: &str, error: Option<String>) -> bool {
        let stop =
            (self.0.values_mut()).find(|stop| matches!(&stop.is, Is::Sent { request_id: sent } if sent == request_id));
        let Some(stop) = stop else {
            return false;
        };
        stop.is = match error {
            Some(error) => Is::Refused(error),
            None => Is::Taken { idle: false },
        };
        true
    }

    /// The connection was lost: what became of those on their way is not known.
    pub fn lost(&mut self, error: &str) {
        for stop in self.0.values_mut() {
            if matches!(stop.is, Is::Sent { .. }) {
                stop.is = Is::Refused(error.to_owned());
            }
        }
    }

    /// The sessions are as `machines` tells them now: forgets the stop of one whose outcome was told, that is gone, or
    /// that began to work again.
    pub fn follow(&mut self, machines: &[MachineInfo]) {
        self.0.retain(|(machine, session), stop| {
            let known = (machines.iter().find(|m| m.id == *machine))
                .and_then(|m| m.sessions.iter().find(|s| s.session_id == *session));
            let Some(session) = known else {
                return false;
            };
            if session.subtask.as_ref().is_none_or(|subtask| subtask.outcome.is_some()) {
                return false;
            }
            let work = session.work.as_ref().map(|work| work.started_at);
            let another = stop.work.is_some() && work.is_some() && work != stop.work;
            let works = session.status == SessionStatus::Busy || asks(session);
            if another || (works && stop.is_over()) {
                return false;
            }
            if let Is::Taken { idle } = &mut stop.is {
                *idle = !works;
            }
            true
        });
    }
}

/// Whether a call of the tool `tool`, of which its agent says `summary`, hands work to subtasks: of gasho-daemon's
/// `orchestration_delegate`.
pub fn is_delegate(tool: &str, summary: Option<&str>) -> bool {
    is_call_of("orchestration_delegate", tool, summary)
}

/// Whether a call of the tool `tool`, of which its agent says `summary`, takes the results of subtasks: of
/// gasho-daemon's `orchestration_collect`.
pub fn is_collect(tool: &str, summary: Option<&str>) -> bool {
    is_call_of("orchestration_collect", tool, summary)
}

/// Whether a call is of gasho-daemon's tool `name`, which each agent names in its own way: `mcp__gasho__…`,
/// `mcp_gasho_…`, and Antigravity at the end of what it says of the call, its `tool` being the one it calls those of
/// every MCP server with.
fn is_call_of(name: &str, tool: &str, summary: Option<&str>) -> bool {
    let named = summary.filter(|_| tool == "call_mcp_tool").unwrap_or(tool);
    (named.strip_suffix(name))
        .is_some_and(|before| before.chars().next_back().is_none_or(|c| !c.is_ascii_alphanumeric()))
}

/// A subtask as `orchestration_delegate` answered.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Task {
    pub name: String,
    #[serde(default)]
    pub agent: Option<String>,
    /// The session it was handed to: none when it could not be started, or was not yet.
    #[serde(default)]
    pub session: Option<String>,
    /// Why it could not be started.
    #[serde(default)]
    pub error: Option<String>,
}

impl Task {
    /// The one of `rows` it is now.
    pub fn row<'a>(&self, rows: &'a [Row]) -> Option<&'a Row> {
        let session = self.session.as_ref()?;
        rows.iter().find(|row| row.sessions.contains(session))
    }
}

/// The subtasks in `result`, what a call of `orchestration_delegate` answered; none in one that failed.
pub fn tasks(result: &str) -> Vec<Task> {
    listed(result, "\"tasks\"")
}

/// What the list `key` of `result`, a tool's answer, has. A gasho-daemon before 4rtofl/Gasho.Daemon#554 (of
/// `orchestration_collect`: 4rtofl/Gasho.Daemon#577) cuts a long one short: those before the cut are read, one by one.
fn listed<T: DeserializeOwned>(result: &str, key: &str) -> Vec<T> {
    let mut all = Vec::new();
    let list = (result.split_once(key)).and_then(|(_, after)| after.split_once('['));
    let Some((_, mut rest)) = list else {
        return all;
    };
    loop {
        let mut read = serde_json::Deserializer::from_str(rest).into_iter::<T>();
        let Some(Ok(one)) = read.next() else {
            return all;
        };
        rest = rest[read.byte_offset()..].trim_start().trim_start_matches(',');
        all.push(one);
    }
}

/// A subtask as `orchestration_collect` answered.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Collected {
    /// None when it was not started, or not yet.
    session: Option<String>,
    name: Option<String>,
    agent: Option<String>,
    status: String,
    error: Option<String>,
}

/// The subtasks in `result`, what a call of `orchestration_collect` answered; none in one that failed.
pub fn collected(result: &str) -> Vec<Collected> {
    listed(result, "\"subtasks\"")
}

/// A subtask a turn used: what a call answered of it, and the row it is now, if its session is there still.
#[derive(Debug, Clone, PartialEq)]
pub struct Used<'a> {
    task: Task,
    pub row: Option<&'a Row>,
}

impl Used<'_> {
    pub fn name(&self) -> &str {
        self.row.map_or(&self.task.name, |row| &row.name)
    }

    pub fn agent(&self) -> Option<&str> {
        self.row.map(|row| row.agent.as_str()).or(self.task.agent.as_deref())
    }

    /// Why it could not be started.
    pub fn error(&self) -> Option<&str> {
        self.task.error.as_deref()
    }

    /// Whether `other` is the same: one without its row is told by its name, as the session a call answered with may
    /// have been another's before it or after it.
    fn is(&self, other: &Self) -> bool {
        match (self.row, other.row) {
            (Some(row), Some(other)) => row.session_id == other.session_id,
            (None, Some(_)) if self.task.session.is_some() => false,
            (None, _) => self.error().is_none() && self.task.name == other.task.name,
            (Some(_), None) => false,
        }
    }
}

/// The subtasks a turn used, each once: those it handed out, as its calls of `orchestration_delegate` answered
/// (`handed_out`), and those whose results its calls of `orchestration_collect` answered with (`taken`), as they are now
/// among `rows`.
pub fn used<'a>(handed_out: &[&str], taken: &[&str], rows: &'a [Row]) -> Vec<Used<'a>> {
    used_from(
        handed_out.iter().flat_map(|result| tasks(result)),
        taken.iter().flat_map(|result| collected(result)),
        rows,
    )
}

/// Resolves already-parsed `orchestration_delegate` tasks and `orchestration_collect` entries against current `rows`.
pub fn used_from<'a>(
    handed_out: impl IntoIterator<Item = Task>,
    taken: impl IntoIterator<Item = Collected>,
    rows: &'a [Row],
) -> Vec<Used<'a>> {
    let now = |task: Task| Used {
        row: task.row(rows),
        task,
    };
    let mut all: Vec<Used<'a>> = handed_out.into_iter().map(now).collect();
    for one in taken {
        let over = matches!(one.status.as_str(), "done" | "failed");
        let one = now(Task {
            name: one.name.unwrap_or_default(),
            agent: one.agent,
            // Of one that has a session, it is how its turn ended.
            error: one.error.filter(|_| one.session.is_none()),
            session: one.session,
        });
        match all.iter_mut().find(|used| used.is(&one)) {
            // It was starting as it was handed out.
            Some(same) if same.task.session.is_none() => *same = one,
            Some(_) => {}
            None if over => all.push(one),
            None => {}
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn session(id: &str, more: Value) -> Value {
        let mut session = json!({
            "sessionId": id, "cwd": "/repo", "managed": true, "status": "busy", "name": id,
            "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": id}
        });
        let more = more.as_object().expect("fields").clone();
        session.as_object_mut().expect("a session").extend(more);
        session
    }

    fn orchestrator() -> Value {
        json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy"})
    }

    fn machines(sessions: Vec<Value>) -> Vec<MachineInfo> {
        serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": sessions}]))
            .expect("a machine")
    }

    fn listed(sessions: Vec<Value>, stops: &Stops) -> Vec<(String, Doing)> {
        let machines = machines(sessions);
        let rows = rows(&machines[0], &Machines::default(), stops);
        at_work(&rows, "s1")
            .map(|row| (row.session_id.clone(), row.doing))
            .collect()
    }

    #[test]
    fn a_subtask_is_in_no_tab_beside_its_orchestrator() {
        let tab = |more: Value| {
            let machines = machines(vec![orchestrator(), session("c1", more)]);
            in_tabs(&machines[0], &machines[0].sessions[1])
        };
        assert!(!tab(json!({})));
        for (more, why) in [
            (
                json!({"subtask": null}),
                "started otherwise, or by an older gasho-daemon",
            ),
            (json!({"pinned": true}), "pinned"),
            (
                json!({"launchedBy": {"sessionId": "gone", "cwd": "/repo"}}),
                "its orchestrator is gone",
            ),
            (json!({"launchedBy": null}), "of no orchestrator"),
            (json!({"cwd": "/repo-fix"}), "in a worktree of its own"),
        ] {
            assert!(tab(more), "{why}");
        }
    }

    #[test]
    fn the_sidebar_opens_a_worktree_at_a_session_its_tabs_have() {
        let mut orchestrator = orchestrator();
        orchestrator["lastActivityAt"] = json!(1);
        let machines = machines(vec![orchestrator, session("c1", json!({"lastActivityAt": 9}))]);
        let worktrees = crate::worktree::worktrees_with(&machines, &Default::default());
        assert_eq!(worktrees[0].session_to_open(None), Some("s1"));
        assert_eq!(worktrees[0].session_to_open(Some("c1")), Some("c1"), "it was open last");
    }

    #[test]
    fn failed_children_follow_the_parent_after_clear_even_without_subtask_metadata() {
        let mut parent = orchestrator();
        parent["sessionId"] = json!("new");
        parent["previousSessionIds"] = json!(["s1"]);
        let list = machines(vec![
            parent,
            session(
                "c1",
                json!({"status":"idle","subtask":{"firstSessionId":"c1","replacedBy":"c2"}}),
            ),
            session(
                "c2",
                json!({"status":"idle","subtask":{"firstSessionId":"c1","outcome":"failed"}}),
            ),
            session("c3", json!({"status":"idle","subtask":null})),
            session("c4", json!({"status":"idle","subtask":null})),
        ]);
        let mut live = Machines::default();
        for id in ["c1", "c2", "c3"] {
            live.apply(crate::state::HubToClient::Event {
                event: crate::state::MachineHookEvent {
                    machine: "m1".into(),
                    session_id: id.into(),
                    event: "StopFailure".into(),
                    summary: Some("timeout".into()),
                    ..Default::default()
                },
            });
        }
        live.mark_failure_seen("m1", "c2");
        let rows = rows(&list[0], &live, &Stops::default());
        assert_eq!(rows.len(), 2);
        assert_eq!(at_work(&rows, "new").count(), 0);
        assert_eq!(failed(&rows, "s1").count(), 0);
        assert_eq!(
            failed(&rows, "new").map(|r| r.session_id.as_str()).collect::<Vec<_>>(),
            ["c2", "c3"]
        );
        for row in rows {
            assert_eq!(row.doing, Doing::Ended(Outcome::Failed));
            assert_eq!(row.failure.unwrap().reason.as_deref(), Some("timeout"));
            assert_eq!(row.error, None);
        }
    }

    #[test]
    fn those_at_work_are_listed_the_ones_that_ask_first() {
        let done = json!({"status": "idle", "subtask": {"firstSessionId": "c4", "outcome": "done"}});
        let took_over = json!({"status": "idle", "subtask": {"firstSessionId": "c5", "replacedBy": "c6"}});
        let request = json!([{"id": "p1", "toolName": "Bash", "input": "{}"}]);
        let sessions = vec![
            orchestrator(),
            session("c3", json!({"startedAt": 3})),
            session("c1", json!({"startedAt": 1})),
            // Over, how it went not told yet.
            session("c2", json!({"startedAt": 2, "status": "idle"})),
            session("c4", done),
            session("c5", took_over),
            session("c6", json!({"startedAt": 6, "subtask": {"firstSessionId": "c5"}})),
            session("c7", json!({"startedAt": 7, "status": "waiting"})),
            session("c8", json!({"startedAt": 8, "permissionRequests": request})),
            session("c9", json!({"launchedBy": {"sessionId": "s2", "cwd": "/repo"}})),
        ];
        let listed = listed(sessions, &Stops::default());
        let expected = [
            ("c7", Doing::Asking),
            ("c8", Doing::Asking),
            ("c1", Doing::Working),
            ("c2", Doing::Working),
            ("c3", Doing::Working),
            ("c6", Doing::Working),
        ];
        assert_eq!(listed, expected.map(|(id, doing)| (id.to_owned(), doing)));
    }

    // 4rtofl/Gasho.GPUI#1209 の完了の条件 4・5・9.
    #[test]
    fn three_subtasks_have_tabs_beside_their_orchestrator_s_the_ones_that_ask_and_the_one_open_among_them() {
        let ended = json!({"status": "idle", "startedAt": 0, "subtask": {"firstSessionId": "c9", "outcome": "done"}});
        let took_over = json!({"status": "idle", "subtask": {"firstSessionId": "c8", "replacedBy": "c1"}});
        let mut sessions = vec![
            orchestrator(),
            session("c4", json!({"startedAt": 4, "cwd": "/repo-fix"})),
            session("c1", json!({"startedAt": 1})),
            session("c2", json!({"startedAt": 2})),
            session("c3", json!({"startedAt": 3})),
            session("c5", json!({"startedAt": 5, "status": "waiting"})),
            session("c6", json!({"startedAt": 6, "pinned": true})),
            session("c7", json!({"launchedBy": {"sessionId": "s2", "cwd": "/repo"}})),
            session("c8", took_over),
            session("c9", ended),
        ];
        let beside_s1 = |sessions: &[Value], stops: &Stops, open: Option<&str>| {
            let machines = machines(sessions.to_vec());
            let tabs = tabs(&machines[0], stops, open).remove("s1").unwrap_or_default();
            let id = |session: &SessionInfo| session.session_id.clone();
            let shown: Vec<String> = tabs.shown.into_iter().map(id).collect();
            let more: Vec<String> = tabs.more.into_iter().map(|(session, _)| id(session)).collect();
            (shown.join(" "), more.join(" "))
        };
        let none = Stops::default();
        for (open, shown, more) in [
            (None, "c5 c1 c2", "c3 c4"),
            (Some("s1"), "c5 c1 c2", "c3 c4"),
            (Some("c1"), "c5 c1 c2", "c3 c4"),
            (Some("c3"), "c5 c1 c3", "c2 c4"),
            (Some("c4"), "c5 c1 c4", "c2 c3"),
            (Some("c9"), "c5 c9 c1", "c2 c3 c4"),
            (Some("c8"), "c5 c8 c1", "c2 c3 c4"),
            (Some("c6"), "c5 c1 c2", "c3 c4"),
        ] {
            let expected = (shown.to_owned(), more.to_owned());
            assert_eq!(beside_s1(&sessions, &none, open), expected, "{open:?} open");
        }
        sessions.truncate(4);
        assert_eq!(beside_s1(&sessions, &none, None), ("c1 c2 c4".into(), String::new()));

        // Stopped from here, how it went not told yet.
        let mut stops = Stops::default();
        let list = machines(vec![session("c1", json!({"status": "idle"}))]);
        stops.sent("m1", &list[0].sessions[0], Ok("r1".into()));
        stops.answered("r1", None);
        stops.follow(&list);
        assert_eq!(beside_s1(&sessions, &stops, None), ("c2 c4".into(), String::new()));
        assert!(beside_s1(&sessions[..1], &none, None).0.is_empty());
    }

    #[test]
    fn one_stopped_from_here_leaves_the_list_as_it_stops_and_comes_back_as_it_works_again() {
        let at =
            |status: &str, work: Value| vec![orchestrator(), session("c1", json!({"status": status, "work": work}))];
        let busy = || at("busy", json!({"startedAt": 10}));
        let mut stops = Stops::default();
        let list = machines(busy());
        assert!(stops.can_send("m1", "c1"));
        stops.sent("m1", &list[0].sessions[1], Ok("r1".into()));
        assert!(!stops.can_send("m1", "c1"));
        assert!(!stops.answered("r2", None), "another's");
        assert!(stops.answered("r1", None));
        stops.follow(&list);
        assert!(
            rows(&list[0], &Machines::default(), &stops)[0].stopping,
            "taken, and still at work"
        );

        stops.follow(&machines(at("idle", Value::Null)));
        assert!(listed(at("idle", Value::Null), &stops).is_empty());
        stops.follow(&machines(at("busy", json!({"startedAt": 20}))));
        assert_eq!(listed(busy(), &stops), [("c1".to_owned(), Doing::Working)]);
        assert!(stops.can_send("m1", "c1"));
    }

    #[test]
    fn a_stop_is_forgotten_once_how_it_went_is_told_or_other_work_began() {
        let ended = json!({"status": "idle", "subtask": {"firstSessionId": "c1", "outcome": "failed"}});
        for after in [
            vec![orchestrator(), session("c1", ended)],
            vec![orchestrator()],
            vec![orchestrator(), session("c1", json!({"work": {"startedAt": 20}}))],
        ] {
            let mut stops = Stops::default();
            let list = machines(vec![orchestrator(), session("c1", json!({"work": {"startedAt": 10}}))]);
            stops.sent("m1", &list[0].sessions[1], Ok("r1".into()));
            stops.answered("r1", None);
            stops.follow(&machines(after.clone()));
            assert!(stops.can_send("m1", "c1"), "{after:?}");
        }
    }

    #[test]
    fn why_one_was_not_stopped_is_said_until_it_is_stopped_again() {
        let list = machines(vec![orchestrator(), session("c1", json!({}))]);
        let error = |stops: &Stops| rows(&list[0], &Machines::default(), stops)[0].error.clone();
        let mut stops = Stops::default();
        stops.sent("m1", &list[0].sessions[1], Ok("r1".into()));
        stops.answered("r1", Some("止められません".into()));
        stops.follow(&list);
        assert_eq!(error(&stops).as_deref(), Some("止められません"));
        assert!(stops.can_send("m1", "c1"));
        stops.sent("m1", &list[0].sessions[1], Ok("r2".into()));
        assert_eq!(error(&stops), None);
        stops.lost("切れました");
        assert_eq!(error(&stops).as_deref(), Some("切れました"));
    }

    #[test]
    fn the_tool_is_known_as_each_agent_names_it() {
        for tool in [
            "mcp__gasho__orchestration_delegate",
            "mcp_gasho_orchestration_delegate",
            "orchestration_delegate",
        ] {
            assert!(is_delegate(tool, None) && !is_collect(tool, None), "{tool}");
        }
        for tool in ["mcp__gasho__orchestration_collect", "mcp_gasho_orchestration_collect"] {
            assert!(is_collect(tool, None) && !is_delegate(tool, None), "{tool}");
        }
        for tool in ["mcp__gasho__orchestration_wait", "myorchestration_delegate", "Bash"] {
            assert!(!is_delegate(tool, None) && !is_collect(tool, None), "{tool}");
        }
        // Antigravity calls the tools of every MCP server with one of its own.
        for (summary, delegate, collect) in [
            (Some("MCP Tool orchestration_delegate"), true, false),
            (Some("orchestration_delegate"), true, false),
            (Some("MCP Tool orchestration_collect"), false, true),
            (Some("MCP Tool orchestration_roster"), false, false),
            (None, false, false),
        ] {
            let tool = "call_mcp_tool";
            let known = (is_delegate(tool, summary), is_collect(tool, summary));
            assert_eq!(known, (delegate, collect), "{summary:?}");
        }
        let said = Some("grep orchestration_delegate");
        assert!(!is_delegate("Bash", said), "what another tool is used on");
    }

    #[test]
    fn what_was_handed_out_is_read_up_to_where_the_answer_was_cut() {
        let answer = json!({"tasks": [
            {"name": "調べる [1]", "status": "started", "session": "c1", "agent": "claude", "model": "opus"},
            {"name": "撮る", "status": "failed", "error": "モデルが\"無い\""},
            {"name": "直す", "status": "starting"}
        ], "unread": 1})
        .to_string();
        let whole = tasks(&answer);
        let names: Vec<&str> = whole.iter().map(|task| task.name.as_str()).collect();
        assert_eq!(names, ["調べる [1]", "撮る", "直す"]);
        assert_eq!(whole[0].session.as_deref(), Some("c1"));
        assert_eq!(whole[1].error.as_deref(), Some("モデルが\"無い\""));
        assert_eq!((&whole[2].session, &whole[2].error), (&None, &None));

        let cut = answer.find("直す").expect("the third");
        assert_eq!(tasks(&format!("{}… (+40 chars)", &answer[..cut])), whole[..2]);
        for none in ["", "Error: no such model", r#"{"tasks":[]}"#, r#"{"tasks":["#] {
            assert!(tasks(none).is_empty(), "{none}");
        }
    }

    #[test]
    fn what_was_handed_out_is_the_session_that_goes_on_with_it() {
        let replaced = json!({"subtask": {"firstSessionId": "c1", "replacedBy": "c2"}});
        let goes_on = json!({"subtask": {"firstSessionId": "c1", "outcome": "done"}});
        let machines = machines(vec![orchestrator(), session("c1", replaced), session("c2", goes_on)]);
        let rows = rows(&machines[0], &Machines::default(), &Stops::default());
        let [task, gone] = ["c1", "c9"].map(|id| Task {
            name: "調べる".into(),
            agent: None,
            session: Some(id.into()),
            error: None,
        });
        let row = task.row(&rows).expect("its row");
        assert_eq!(
            (row.session_id.as_str(), row.doing),
            ("c2", Doing::Ended(Outcome::Done))
        );
        assert_eq!(gone.row(&rows), None);
    }

    /// The names of those a turn used, with the session of each that is there still, and why the others did not start.
    fn told<'a>(used: &'a [Used<'a>]) -> Vec<(&'a str, Option<&'a str>, Option<&'a str>)> {
        (used.iter())
            .map(|used| (used.name(), used.row.map(|row| row.session_id.as_str()), used.error()))
            .collect()
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 1・2・10.
    #[test]
    fn a_turn_used_what_it_handed_out_and_what_it_took_the_results_of() {
        let machines = machines(["c1", "c2", "c3", "c4"].map(|id| session(id, json!({}))).to_vec());
        let rows = rows(&machines[0], &Machines::default(), &Stops::default());
        let delegated = json!({"tasks": [{"name": "調べる", "status": "started", "session": "c1"}]}).to_string();
        let collected = json!({"subtasks": [
            {"session": "c2", "name": "c2", "agent": "codex", "model": "m", "status": "done", "reply": "\"済み\"], ["},
            {"session": "c3", "name": null, "agent": "claude", "model": null, "status": "working"},
            {"session": "c4", "name": "c4", "agent": "claude", "model": "m", "status": "failed", "error": "中断"}
        ], "note": "確認待ち"})
        .to_string();
        let whole = used(&[&delegated], &[&collected], &rows);
        let [c1, c2, c4] = ["c1", "c2", "c4"].map(|id| (id, Some(id), None));
        assert_eq!(told(&whole), [c1, c2, c4], "how c4 ended is no reason it did not start");

        let cut = collected.find("中断").expect("the last");
        let cut = format!("{}… (+40 chars)", &collected[..cut]);
        assert_eq!(told(&used(&[&delegated], &[&cut], &rows)), [c1, c2]);
        assert!(used(&[], &["Error: no such session"], &rows).is_empty());
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 3.
    #[test]
    fn a_turn_used_a_subtask_once_whichever_session_has_it() {
        let took_over =
            |id: &str, by: &str| session(id, json!({"subtask": {"firstSessionId": "c1", "replacedBy": by}}));
        let goes_on = session("c3", json!({"subtask": {"firstSessionId": "c1", "outcome": "done"}}));
        let here = machines(vec![took_over("c1", "c2"), took_over("c2", "c3"), goes_on]);
        let rows = rows(&here[0], &Machines::default(), &Stops::default());
        let delegated = |task: Value| json!({ "tasks": [task] }).to_string();
        let collected = |id: &str, status: &str| {
            json!({"subtasks": [{"session": id, "name": "調べる", "status": status}]}).to_string()
        };
        let started = delegated(json!({"name": "調べる", "status": "started", "session": "c1"}));
        let starting = delegated(json!({"name": "調べる", "status": "starting"}));
        let (c2, c3) = (collected("c2", "done"), collected("c3", "done"));
        let once = [("c3", Some("c3"), None)];
        for handed_out in [&started, &starting] {
            assert_eq!(told(&used(&[handed_out], &[&c2, &c3], &rows)), once, "{handed_out}");
        }
        assert_eq!(
            told(&used(&[], &[&c2, &c3], &rows)),
            once,
            "handed out in a turn before"
        );
        // It had no session yet as it was handed out.
        assert_eq!(told(&used(&[&starting], &[&collected("c3", "working")], &rows)), once);

        assert_eq!(
            told(&used(&[&started], &[&c2], &[])),
            [("調べる", None, None)],
            "all gone"
        );
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 8.
    #[test]
    fn why_a_subtask_did_not_start_is_told_as_it_is_handed_out_or_later() {
        let failed = |list: &str| json!({ list: [{"name": "撮る", "status": "failed", "error": "無い"}] }).to_string();
        let starting = json!({"tasks": [{"name": "撮る", "status": "starting"}]}).to_string();
        let expected = [("撮る", None, Some("無い"))];
        for (handed_out, taken) in [
            (vec![failed("tasks")], vec![]),
            (vec![starting], vec![failed("subtasks")]),
            (vec![], vec![failed("subtasks")]),
        ] {
            let [handed_out, taken] =
                [&handed_out, &taken].map(|all| all.iter().map(String::as_str).collect::<Vec<_>>());
            assert_eq!(told(&used(&handed_out, &taken, &[])), expected);
            assert_eq!(
                told(&used_from(
                    handed_out.iter().flat_map(|r| tasks(r)),
                    taken.iter().flat_map(|r| collected(r)),
                    &[],
                )),
                expected
            );
        }
    }

    #[test]
    fn rows_indexes_handover_chains_preserving_all_predecessor_sessions() {
        let chain_a = [
            session("a1", json!({"subtask": {"firstSessionId": "a1", "replacedBy": "a2"}})),
            session("a2", json!({"subtask": {"firstSessionId": "a1", "replacedBy": "a3"}})),
            session("a3", json!({"startedAt": 10, "subtask": {"firstSessionId": "a1"}})),
        ];
        let chain_b = [
            session("b1", json!({"subtask": {"firstSessionId": "b1", "replacedBy": "b2"}})),
            session(
                "b2",
                json!({"startedAt": 5, "subtask": {"firstSessionId": "b1", "outcome": "done"}}),
            ),
        ];
        let mut all = vec![orchestrator()];
        all.extend(chain_a);
        all.extend(chain_b);
        let list = machines(all);
        let rows = rows(&list[0], &Machines::default(), &Stops::default());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].session_id, "b2");
        assert_eq!(rows[0].sessions, ["b1", "b1", "b2"]);
        assert_eq!(rows[1].session_id, "a3");
        assert_eq!(rows[1].sessions, ["a1", "a1", "a2", "a3"]);
    }
}
