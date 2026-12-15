// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The work shown at the end of a conversation, using the same sources as gasho-web's Pondering.

pub mod phrase;

use crate::state::{
    MachineHookEvent, MachineInfo, SessionInfo, SessionStatus, TranscriptBlock, TranscriptEntry, TranscriptRole,
};
use crate::usage::parse_iso;
use phrase::Phrase;

#[derive(Debug, PartialEq)]
pub struct Working {
    pub started_at: Option<f64>,
    pub tokens: Option<u64>,
    pub tool: Option<String>,
    /// What it is called: the same for the whole work, on every screen.
    pub phrase: Phrase,
}

const SAME_MESSAGE_MS: f64 = 10_000.;

pub fn shown(
    machine: &MachineInfo,
    session: &SessionInfo,
    hooks: &[MachineHookEvent],
    entries: &[TranscriptEntry],
) -> Option<Working> {
    // Any agent's, as gasho-web's `Pondering`: waiting for an answer, it is still the same work.
    if !machine.connected || session.status != SessionStatus::Busy {
        return None;
    }

    let own = hooks
        .iter()
        .filter(|e| e.machine == machine.id && e.session_id == session.session_id);
    let mut prompt = None::<f64>;
    let mut ended = None::<f64>;
    let mut running: Vec<&MachineHookEvent> = Vec::new();
    for hook in own.clone() {
        match hook.event.as_str() {
            "UserPromptSubmit" => {
                prompt = Some(prompt.map_or(hook.at, |at| at.max(hook.at)));
                running.clear();
            }
            "Stop" | "StopFailure" | "SessionEnd" => {
                ended = Some(ended.map_or(hook.at, |at| at.max(hook.at)));
                running.clear();
            }
            "PreToolUse" if hook.tool_name.as_deref().is_some_and(|name| !name.is_empty()) => running.push(hook),
            "PostToolUse" | "PostToolUseFailure" => {
                if let Some(i) = running
                    .iter()
                    .position(|r| r.tool_name == hook.tool_name && r.summary == hook.summary)
                {
                    running.remove(i);
                }
            }
            _ => {}
        }
    }

    let work = session.work.as_ref();
    let started_at = work.map(|work| work.started_at).or_else(|| {
        let said = entries
            .iter()
            .rev()
            .find(|e| {
                e.role == TranscriptRole::User
                    && !e.is_sidechain
                    && !e.interrupted
                    && e.compaction.is_none()
                    && e.blocks
                        .iter()
                        .any(|b| !matches!(b, TranscriptBlock::ToolResult { .. }))
            })
            .and_then(|e| parse_iso(e.ts.as_deref()?));
        // Keep the hook's time when the transcript catches up with the same message.
        prompt
            .filter(|at| said.is_none_or(|at_in_transcript| at_in_transcript - at < SAME_MESSAGE_MS))
            .or(said)
            .filter(|at| ended.is_none_or(|end| *at > end))
            .or_else(|| {
                let end = ended?;
                own.clone()
                    .find(|e| {
                        e.at > end
                            && matches!(
                                e.event.as_str(),
                                "PreToolUse" | "PostToolUse" | "PostToolUseFailure" | "PermissionRequest"
                            )
                    })
                    .map(|e| e.at)
            })
    });
    let tokens = work
        .and_then(|work| work.output_tokens)
        .zip(session.tokens.as_ref())
        .and_then(|(start, tokens)| tokens.output.checked_sub(start))
        .filter(|&n| n > 0);
    let tool = running.last().and_then(|hook| {
        let name = hook.tool_name.as_deref()?;
        let name = name
            .strip_prefix("mcp__")
            .map_or_else(|| name.to_owned(), |name| name.replace("__", " · "));
        let summary = hook
            .summary
            .as_deref()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        Some(if summary.is_empty() {
            name
        } else {
            format!("{name}({summary})")
        })
    });
    // gasho-web picks the word from the start the Gasho server keeps alone: the start read from the hooks moves while
    // the conversation catches up.
    let start = work.map_or_else(String::new, |work| work.started_at.to_string());
    Some(Working {
        started_at,
        tokens,
        tool,
        phrase: Phrase::pick(&format!("{}/{start}", session.session_id)),
    })
}

impl Working {
    pub fn meta(&self, now: f64) -> Option<String> {
        let elapsed = self.started_at.map(|start| {
            let s = ((now - start) / 1000.) as u64;
            match s {
                0..60 => format!("{s}s"),
                60..3600 => format!("{}m {}s", s / 60, s % 60),
                _ => format!("{}h {}m {}s", s / 3600, s / 60 % 60, s % 60),
            }
        });
        let tokens = self.tokens.map(|n| {
            let count = match n {
                0..1000 => n.to_string(),
                1000..10_000 => format!("{}k", (n / 100) as f64 / 10.),
                10_000..1_000_000 => format!("{}k", n / 1000),
                _ => format!("{}M", (n / 100_000) as f64 / 10.),
            };
            format!("↓ {count} tokens")
        });
        match (elapsed, tokens) {
            (Some(time), Some(tokens)) => Some(format!("{time} · {tokens}")),
            (Some(meta), None) | (None, Some(meta)) => Some(meta),
            (None, None) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{HubToClient, Machines};
    use serde_json::json;

    fn apply(machines: &mut Machines, message: serde_json::Value) {
        machines.apply(serde_json::from_value::<HubToClient>(message).unwrap());
    }

    fn open_work(machines: &Machines, entries: &[TranscriptEntry]) -> Option<Working> {
        let (machine, session) = machines.session("pc", "s").unwrap();
        shown(machine, session, &machines.events, entries)
    }

    #[test]
    fn shows_elapsed_tokens_and_the_latest_running_tool_until_idle() {
        let mut machines = Machines::default();
        apply(
            &mut machines,
            json!({
                "type": "snapshot",
                "machines": [{"id": "pc", "name": "PC", "connected": true, "sessionsSeq": 1, "sessions": [{
                    "sessionId": "s", "cwd": "/repo", "status": "busy", "work": {"startedAt": 1000, "outputTokens": 500},
                    "tokens": {"output": 1790}
                }]}],
                "events": [
                    {"machine": "pc", "sessionId": "s", "event": "PreToolUse", "toolName": "Bash", "summary": " cargo   test ", "at": 2000},
                    {"machine": "other", "sessionId": "s", "event": "PreToolUse", "toolName": "Edit", "at": 2100},
                    {"machine": "pc", "sessionId": "other", "event": "PreToolUse", "toolName": "Read", "at": 2200}
                ]
            }),
        );
        let work = open_work(&machines, &[]).unwrap();
        assert_eq!(work.tool.as_deref(), Some("Bash(cargo test)"));
        assert_eq!(work.meta(500.).as_deref(), Some("0s · ↓ 1.2k tokens"));
        assert_eq!(work.meta(65_000.).as_deref(), Some("1m 4s · ↓ 1.2k tokens"));
        assert_eq!(work.meta(66_000.).as_deref(), Some("1m 5s · ↓ 1.2k tokens"));

        for (event, name, summary, expected) in [
            ("PreToolUse", "mcp__docs__lookup", "query", Some("docs · lookup(query)")),
            (
                "PostToolUseFailure",
                "mcp__docs__lookup",
                "query",
                Some("Bash(cargo test)"),
            ),
            ("PostToolUse", "Bash", " cargo   test ", None),
        ] {
            apply(
                &mut machines,
                json!({"type": "event", "event": {
                    "machine": "pc", "sessionId": "s", "event": event, "toolName": name, "summary": summary, "at": 3000
                }}),
            );
            assert_eq!(open_work(&machines, &[]).unwrap().tool.as_deref(), expected);
        }

        apply(
            &mut machines,
            json!({
                "type": "machine.sessions", "machine": "pc", "seq": 2, "ids": ["s"],
                "sessions": [{"sessionId": "s", "cwd": "/repo", "status": "waiting", "work": {"startedAt": 1000}}]
            }),
        );
        assert_eq!(open_work(&machines, &[]), None);
        apply(
            &mut machines,
            json!({
                "type": "machine.sessions", "machine": "pc", "seq": 3, "ids": ["s"],
                "sessions": [{"sessionId": "s", "cwd": "/repo", "status": "busy", "work": {"startedAt": 1000}}]
            }),
        );
        assert_eq!(
            open_work(&machines, &[]).unwrap().meta(67_000.).as_deref(),
            Some("1m 6s")
        );
        apply(
            &mut machines,
            json!({
                "type": "machine.sessions", "machine": "pc", "seq": 4, "ids": ["s"],
                "sessions": [{"sessionId": "s", "cwd": "/repo", "status": "idle"}]
            }),
        );
        assert_eq!(open_work(&machines, &[]), None);
    }

    #[test]
    fn falls_back_to_the_prompt_or_background_work_with_an_older_hub() {
        let mut machines = Machines::default();
        apply(
            &mut machines,
            json!({
                "type": "snapshot",
                "machines": [{"id": "pc", "name": "PC", "connected": true, "sessions": [
                    {"sessionId": "s", "cwd": "/repo", "status": "busy", "tokens": {"output": 900}}
                ]}]
            }),
        );
        let entries: Vec<TranscriptEntry> = serde_json::from_value(json!([
            {"uuid": "1", "role": "user", "ts": "2026-12-10T00:00:00Z", "blocks": [{"type": "text", "text": "Run a tool"}]},
            {"uuid": "2", "role": "user", "ts": "2026-12-10T00:00:01Z", "blocks": [{"type": "tool_result"}]}
        ])).unwrap();
        let at = parse_iso("2026-12-10T00:00:00Z").unwrap();
        let work = open_work(&machines, &entries).unwrap();
        assert_eq!(work.started_at, Some(at));
        assert_eq!(work.tokens, None);
        for (event, delta, start) in [
            ("UserPromptSubmit", -300., Some(at - 300.)),
            ("Stop", 2000., None),
            ("Notification", 3000., None),
            ("PreToolUse", 4000., Some(at + 4000.)),
        ] {
            apply(
                &mut machines,
                json!({"type": "event", "event": {
                    "machine": "pc", "sessionId": "s", "event": event, "at": at + delta
                }}),
            );
            let work = open_work(&machines, &entries).unwrap();
            assert_eq!(work.started_at, start);
            assert_eq!(
                work.phrase,
                Phrase::pick("s/"),
                "the hooks' start leaves the word as it is"
            );
        }
    }

    #[test]
    fn the_word_is_picked_from_the_session_and_the_start_the_gasho_server_keeps() {
        let mut machines = Machines::default();
        let snapshot = |start: u64| {
            json!({
                "type": "snapshot",
                "machines": [{"id": "pc", "name": "PC", "connected": true, "sessions": [
                    {"sessionId": "s", "cwd": "/repo", "status": "busy", "work": {"startedAt": start}}
                ]}],
                "events": [{"machine": "pc", "sessionId": "s", "event": "UserPromptSubmit", "at": start + 230}]
            })
        };
        apply(&mut machines, snapshot(1_731_580_000_000));
        let first = open_work(&machines, &[]).unwrap().phrase;
        assert_eq!(first, Phrase::pick("s/1731580000000"));
        apply(&mut machines, snapshot(1_731_580_000_000));
        assert_eq!(open_work(&machines, &[]).unwrap().phrase, first);
        apply(&mut machines, snapshot(1_731_580_037_123));
        assert_eq!(
            open_work(&machines, &[]).unwrap().phrase,
            Phrase::pick("s/1731580037123")
        );
    }

    #[test]
    fn shows_the_work_of_any_agent_busy_on_a_machine_connected() {
        let mut machine = MachineInfo::default();
        let mut session = SessionInfo {
            status: SessionStatus::Busy,
            ..SessionInfo::default()
        };
        assert_eq!(shown(&machine, &session, &[], &[]), None);
        machine.connected = true;
        assert_eq!(shown(&machine, &session, &[], &[]).unwrap().meta(5000.), None);
        session.agent = Some("codex".into());
        assert!(shown(&machine, &session, &[], &[]).is_some());
        session.status = SessionStatus::Waiting;
        assert_eq!(shown(&machine, &session, &[], &[]), None);
    }
}
