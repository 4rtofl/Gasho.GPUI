// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::state::{
    AgentDefaultField, AgentStateLine, AntigravityAbsence, AskedOption, AskedQuestion, CODEX, ClientToHub,
    CommandResult, FEATURES, HiddenTranscripts, HubToClient, KEEP_HIDDEN, MAX_EVENTS, MAX_NOTIFICATIONS,
    MachineAgents as _, MachineHookEvent, MachineInfo, Machines, OTHER_AGENTS, PastConversation, PermissionDecision,
    PermissionRequestInfo, PlanMode, QuestionAnswer, SentFile, SentFileKind, SentFiles, SentImage as _,
    SessionAwaiting, SessionInfo, SessionProfile, SessionStatus, SkillInfo, TitleState, TokenDay, Transcript,
    TranscriptBlock, TranscriptEntry, TranscriptRole, TranscriptTurn, WaitingInput, Watching, WorktreeChanges,
    agent_of, agent_speaker, display_name,
};
#[cfg(feature = "canary")]
use gasho_gpui_core::state::{agent_login_command, agent_name};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::time::{Duration, Instant};

fn read(json: &str) -> HubToClient {
    serde_json::from_str(json).unwrap()
}

fn machine(id: &str, name: &str) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: name.into(),
        connected: true,
        ..MachineInfo::default()
    }
}

fn session(cwd: &str) -> SessionInfo {
    SessionInfo {
        session_id: "s1".into(),
        cwd: cwd.into(),
        status: SessionStatus::Idle,
        ..SessionInfo::default()
    }
}

/// A snapshot of these machines and nothing else.
fn snapshot(machines: Vec<MachineInfo>) -> HubToClient {
    HubToClient::Snapshot {
        machines,
        heartbeat: false,
        notifications: vec![],
        events: vec![],
        operations: vec![],
        memory: HashMap::new(),
        usage: HashMap::new(),
        sent_at: None,
        server: None,
        latest: None,
        plugins: vec![],
        catalog: None,
        senju: None,
    }
}

#[test]
fn reads_a_snapshot_as_gasho_hub_sends_it() {
    let message = read(
        r#"{"type":"snapshot","machines":[{"id":"m1","name":"desk","connected":true,"lastSeen":1700000000000,
        "daemonVersion":"0.9.0","sessions":[{"sessionId":"s1","cwd":"/home/a/web","status":"waiting",
        "waitingFor":"permission","gitBranch":"main","rcMode":"none","prLinks":[],"lastActivityAt":1700000000000,
        "agent":"codex","title":"Fix the build"}]}],"notifications":[],"events":[],"heartbeat":true}"#,
    );
    let HubToClient::Snapshot {
        machines, heartbeat, ..
    } = message
    else {
        panic!("{message:?}");
    };
    assert!(heartbeat);
    assert_eq!(
        machines[0].sessions[0],
        SessionInfo {
            session_id: "s1".into(),
            agent: Some("codex".into()),
            pid: None,
            cwd: "/home/a/web".into(),
            name: None,
            title: Some("Fix the build".into()),
            status: SessionStatus::Waiting,
            waiting_for: Some("permission".into()),
            git_branch: Some("main".into()),
            last_activity_at: Some(1_700_000_000_000.0),
            ..SessionInfo::default()
        }
    );
}

#[test]
fn reads_an_empty_snapshot_from_an_older_hub_without_heartbeat() {
    assert_eq!(read(r#"{"type":"snapshot","machines":[]}"#), snapshot(vec![]));
}

#[test]
fn reads_a_machine_without_sessions_and_a_session_without_optional_fields() {
    let HubToClient::Machine { machine } =
        read(r#"{"type":"machine","machine":{"id":"m1","name":"desk","connected":false}}"#)
    else {
        panic!()
    };
    assert!(machine.sessions.is_empty() && !machine.connected);
    let session: SessionInfo = serde_json::from_str(r#"{"sessionId":"s1","cwd":"/a"}"#).unwrap();
    assert_eq!(session.status, SessionStatus::Unknown);
    assert_eq!(session.agent, None);
}

#[test]
fn reads_the_inputs_waiting_and_whether_they_can_be_taken_back() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "canCancelInput": true,
        "sessions": [
            {"sessionId": "s1", "cwd": "/a", "pendingInputs": 2, "queuedInputs": [
                {"id": "q1", "text": "次も", "next": true},
                {"id": "q2", "text": "", "files": ["a.png"], "next": false}
            ]},
            {"sessionId": "s2", "cwd": "/b", "pendingInputs": 1}
        ]
    }))
    .unwrap();
    assert!(machine.can_cancel_input);
    assert_eq!(
        machine.sessions[0].queued_inputs,
        Some(vec![
            WaitingInput {
                id: "q1".into(),
                text: "次も".into(),
                files: vec![],
                next: true,
            },
            WaitingInput {
                id: "q2".into(),
                text: String::new(),
                files: vec!["a.png".into()],
                next: false,
            },
        ])
    );
    // A gasho-daemon that does not list them.
    assert_eq!(machine.sessions[1].queued_inputs, None);
    let older: MachineInfo = serde_json::from_value(json!({"id": "m1", "name": "desk", "connected": true})).unwrap();
    assert!(!older.can_cancel_input);

    assert_eq!(
        serde_json::to_value(ClientToHub::SessionCancelInput {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            input_id: "q1".into(),
        })
        .unwrap(),
        json!({"type": "session.cancelInput", "requestId": "r1", "machine": "m1", "sessionId": "s1", "inputId": "q1"})
    );
}

#[test]
fn reads_machine_removed_and_pong() {
    assert_eq!(
        read(r#"{"type":"machine.removed","id":"m1"}"#),
        HubToClient::MachineRemoved { id: "m1".into() }
    );
    assert_eq!(read(r#"{"type":"pong"}"#), HubToClient::Pong);
}

#[test]
fn an_unknown_type_is_unrecognized() {
    assert_eq!(
        read(r#"{"type":"future.message","anything":[1,2]}"#),
        HubToClient::Unrecognized
    );
    assert_eq!(
        read(r#"{"type":"plugin.future","plugins":[]}"#),
        HubToClient::Unrecognized
    );
}

#[test]
fn every_status_is_read_and_an_unknown_one_is_unknown() {
    for (json, status) in [
        ("busy", SessionStatus::Busy),
        ("waiting", SessionStatus::Waiting),
        ("idle", SessionStatus::Idle),
        ("unknown", SessionStatus::Unknown),
        ("future_state", SessionStatus::Unknown),
    ] {
        let read: SessionStatus = serde_json::from_str(&format!("\"{json}\"")).unwrap();
        assert_eq!(read, status, "{json}");
    }
}

#[test]
fn a_snapshot_replaces_the_machines_and_the_last_of_an_id_wins() {
    let mut machines = Machines::default();
    assert!(!machines.received);
    machines.apply(HubToClient::Machine {
        machine: Box::new(machine("old", "old")),
    });
    machines.apply(snapshot(vec![
        machine("m1", "first"),
        machine("m2", "b"),
        machine("m1", "second"),
    ]));
    assert!(machines.received);
    assert_eq!(machines.list, vec![machine("m1", "second"), machine("m2", "b")]);

    machines.apply(snapshot(vec![]));
    assert!(machines.list.is_empty() && machines.received);
}

#[test]
fn a_machine_registered_or_renamed_takes_its_place_by_name() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine("m1", "a"), machine("m2", "c")]));
    // Registered: whatever its case, among the others.
    machines.apply(HubToClient::Machine {
        machine: Box::new(machine("m3", "B")),
    });
    assert_eq!(
        machines.list,
        vec![machine("m1", "a"), machine("m3", "B"), machine("m2", "c")]
    );
    // Renamed.
    machines.apply(HubToClient::Machine {
        machine: Box::new(machine("m1", "renamed")),
    });
    assert_eq!(
        machines.list,
        vec![machine("m3", "B"), machine("m2", "c"), machine("m1", "renamed")]
    );
}

fn session_of(id: &str, cwd: &str) -> SessionInfo {
    SessionInfo {
        session_id: id.into(),
        cwd: cwd.into(),
        status: SessionStatus::Idle,
        ..SessionInfo::default()
    }
}

/// A machine that already has the sessions `ids` and the list's number `seq`, as a snapshot tells it.
fn machine_with(id: &str, seq: Option<u64>, sessions: &[(&str, &str)]) -> MachineInfo {
    MachineInfo {
        sessions: sessions.iter().map(|(id, cwd)| session_of(id, cwd)).collect(),
        sessions_seq: seq,
        ..machine(id, id)
    }
}

fn sessions_message(machine: &str, seq: u64, ids: &[&str], changed: &[(&str, &str)]) -> HubToClient {
    HubToClient::MachineSessions {
        machine: machine.into(),
        seq,
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        sessions: changed.iter().map(|(id, cwd)| session_of(id, cwd)).collect(),
    }
}

fn session_ids(machines: &Machines, id: &str) -> Vec<String> {
    let m = machines.list.iter().find(|m| m.id == id).unwrap();
    m.sessions
        .iter()
        .map(|s| format!("{}:{}", s.session_id, s.cwd))
        .collect()
}

#[test]
fn reads_machine_sessions_and_the_sessions_seq() {
    let message = read(
        r#"{"type":"machine.sessions","machine":"m1","seq":5,"ids":["b","a"],
        "sessions":[{"sessionId":"a","cwd":"/a","status":"busy","aFutureField":1}],"also":"unknown"}"#,
    );
    let mut expected = sessions_message("m1", 5, &["b", "a"], &[("a", "/a")]);
    if let HubToClient::MachineSessions { sessions, .. } = &mut expected {
        sessions[0].status = SessionStatus::Busy;
    }
    assert_eq!(message, expected);
    let snapshot = read(
        r#"{"type":"snapshot","machines":[{"id":"m1","name":"desk","connected":true,"sessionsSeq":3,"sessions":[]},
        {"id":"m2","name":"old","connected":true}],"sentAt":[1,2.5]}"#,
    );
    let HubToClient::Snapshot { machines, sent_at, .. } = snapshot else {
        panic!();
    };
    assert_eq!((machines[0].sessions_seq, machines[1].sessions_seq), (Some(3), None));
    assert_eq!(sent_at, Some(vec![1., 2.5]));
    // Missing or null fields of one it does not know of yet.
    let bare = read(r#"{"type":"machine.sessions","machine":"m1","seq":1,"ids":null}"#);
    assert_eq!(bare, sessions_message("m1", 1, &[], &[]));
}

#[test]
fn machine_sessions_changes_only_the_sessions_it_names_in_the_order_it_gives() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with(
        "m1",
        Some(4),
        &[("a", "/a"), ("b", "/b"), ("c", "/c")],
    )]));
    // b is gone, d is new and comes first, c changed, a stays as it is.
    machines.apply(sessions_message(
        "m1",
        5,
        &["d", "a", "c"],
        &[("d", "/d"), ("c", "/c2")],
    ));
    assert_eq!(session_ids(&machines, "m1"), ["d:/d", "a:/a", "c:/c2"]);
    assert_eq!(machines.list[0].sessions_seq, Some(5));
    assert!(machines.take_stale().is_empty());
    // The rest of the machine is not touched.
    assert_eq!(machines.list[0].name, "m1");
}

#[test]
fn machine_sessions_of_another_machine_leave_the_others_as_they_are() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![
        machine_with("m1", Some(1), &[("a", "/a")]),
        machine_with("m2", Some(7), &[("x", "/x")]),
    ]));
    let before = machines.list[1].clone();
    machines.apply(sessions_message("m1", 2, &["a", "b"], &[("b", "/b")]));
    assert_eq!(machines.list[1], before);
    assert_eq!(session_ids(&machines, "m1"), ["a:/a", "b:/b"]);
}

#[test]
fn machine_sessions_already_taken_or_older_are_skipped_without_asking_again() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with("m1", Some(4), &[("a", "/a")])]));
    // The machine asked for again came first: this one is already in it.
    for seq in [3, 4] {
        machines.apply(sessions_message("m1", seq, &["a", "z"], &[("z", "/z")]));
    }
    assert_eq!(session_ids(&machines, "m1"), ["a:/a"]);
    assert_eq!(machines.list[0].sessions_seq, Some(4));
    assert!(machines.take_stale().is_empty());
}

#[test]
fn a_missed_machine_sessions_asks_for_the_machine_once_until_it_comes() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with("m1", Some(4), &[("a", "/a")])]));
    // seq 6 after 4: 5 was missed. Nothing changes, and gasho-hub is asked for the machine.
    machines.apply(sessions_message("m1", 6, &["a", "b"], &[("b", "/b")]));
    assert_eq!(session_ids(&machines, "m1"), ["a:/a"]);
    assert_eq!(machines.take_stale(), ["m1"]);
    // Asked already: not again for the ones that follow, before its answer.
    machines.apply(sessions_message("m1", 7, &["a", "b"], &[]));
    assert!(machines.take_stale().is_empty());
    // Its answer: the list as of seq 7, and the next one applies.
    machines.apply(HubToClient::Machine {
        machine: Box::new(machine_with("m1", Some(7), &[("a", "/a"), ("b", "/b")])),
    });
    machines.apply(sessions_message("m1", 8, &["b"], &[]));
    assert_eq!(session_ids(&machines, "m1"), ["b:/b"]);
    // Missed again: asked again, as the answer came.
    machines.apply(sessions_message("m1", 10, &["b"], &[]));
    assert_eq!(machines.take_stale(), ["m1"]);
}

#[test]
fn machine_sessions_for_an_unknown_machine_or_a_session_it_does_not_have_asks_for_the_machine() {
    let mut machines = Machines::default();
    machines.apply(sessions_message("ghost", 1, &["a"], &[("a", "/a")]));
    assert_eq!(machines.take_stale(), ["ghost"]);
    assert!(machines.list.is_empty());

    machines.apply(snapshot(vec![
        machine_with("m1", Some(1), &[("a", "/a")]),
        // From an older gasho-hub: no number, so the next one cannot follow it.
        machine_with("old", None, &[("a", "/a")]),
    ]));
    // `ids` names a session that is neither on hand nor sent.
    machines.apply(sessions_message("m1", 2, &["a", "lost"], &[]));
    assert_eq!(session_ids(&machines, "m1"), ["a:/a"]);
    machines.apply(sessions_message("old", 1, &["a"], &[]));
    assert_eq!(machines.take_stale(), ["m1", "old"]);
}

#[test]
fn a_snapshot_lets_a_machine_be_asked_for_again() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with("m1", Some(1), &[])]));
    machines.apply(sessions_message("m1", 3, &[], &[]));
    assert_eq!(machines.take_stale(), ["m1"]);
    // gasho-hub was connected again: its snapshot answers it for all.
    machines.apply(snapshot(vec![machine_with("m1", Some(0), &[])]));
    machines.apply(sessions_message("m1", 2, &[], &[]));
    assert_eq!(machines.take_stale(), ["m1"]);
}

#[test]
fn the_times_of_the_instructions_come_from_the_snapshot_and_grow_with_each_one_sent() {
    let sent = |at: f64| HubToClient::Event {
        event: MachineHookEvent {
            event: "Gasho:session.input".into(),
            at,
            ..MachineHookEvent::default()
        },
    };
    let mut machines = Machines::default();
    // An older gasho-hub tells none: they are counted from the operations.
    machines.apply(snapshot(vec![]));
    assert_eq!(machines.sent, None);
    machines.apply(sent(5.));
    assert_eq!(machines.sent, None);
    assert_eq!(machines.operations.len(), 1);

    let mut with_times = snapshot(vec![]);
    if let HubToClient::Snapshot { sent_at, .. } = &mut with_times {
        *sent_at = Some(vec![1., 2.]);
    }
    machines.apply(with_times);
    machines.apply(sent(3.));
    machines.apply(HubToClient::Event {
        event: MachineHookEvent {
            event: "Gasho:session.rename".into(),
            at: 4.,
            ..MachineHookEvent::default()
        },
    });
    assert_eq!(machines.sent, Some(vec![1., 2., 3.]));
    // A new snapshot starts from what it tells.
    machines.apply(snapshot(vec![]));
    assert_eq!(machines.sent, None);
}

#[test]
fn machine_removed_takes_the_machine_off_and_an_unknown_id_changes_nothing() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine("m1", "a"), machine("m2", "b")]));
    machines.apply(HubToClient::MachineRemoved { id: "m1".into() });
    assert_eq!(machines.list, vec![machine("m2", "b")]);
    let before = machines.clone();
    machines.apply(HubToClient::MachineRemoved { id: "none".into() });
    machines.apply(HubToClient::Pong);
    machines.apply(HubToClient::Unrecognized);
    assert_eq!(machines, before);
}

// gasho-web's `sessionLabel`: the name given to a session Gasho started; the title of the others, whose name comes after.
#[test]
fn a_session_gasho_started_is_named_by_its_name_and_the_others_by_their_title() {
    let mut s = session("/home/a/web");
    s.name = Some("mine".into());
    s.title = Some("Fix the build".into());
    assert_eq!(display_name(&s), "Fix the build");
    s.managed = true;
    assert_eq!(display_name(&s), "mine");
    s.name = Some("  ".into());
    assert_eq!(display_name(&s), "Fix the build");
    s.title = Some(String::new());
    assert_eq!(display_name(&s), "web");
    s.managed = false;
    s.name = Some("mine".into());
    assert_eq!(display_name(&s), "mine");
}

#[test]
fn the_folder_is_read_from_unix_and_windows_paths() {
    for (cwd, name) in [
        ("/home/a/web", "web"),
        ("/home/a/web/", "web"),
        ("C:\\Users\\a\\api", "api"),
        ("C:\\Users\\a\\api\\", "api"),
        ("relative", "relative"),
    ] {
        assert_eq!(display_name(&session(cwd)), name, "{cwd}");
    }
}

#[test]
fn a_session_with_no_folder_name_falls_back_to_its_cwd_or_id() {
    assert_eq!(display_name(&session("/")), "/");
    let mut s = session("");
    assert_eq!(display_name(&s), "s1");
    s.session_id = "0f3b9c1e-77aa-4c55-8d10-2f6d1c0b9e4a".into();
    assert_eq!(display_name(&s), "0f3b9c1e", "the head of it");
}

fn sent(message: &ClientToHub) -> Value {
    serde_json::to_value(message).unwrap()
}

#[test]
fn writes_update_and_default_commands() {
    for (command, expected) in [
        (ClientToHub::LatestCheck, json!({"type":"latest.check"})),
        (
            ClientToHub::HubUpdate {
                request_id: "r".into(),
                version: "1.2.0".into(),
            },
            json!({"type":"hub.update","requestId":"r","version":"1.2.0"}),
        ),
        (
            ClientToHub::DaemonUpdate {
                request_id: "r".into(),
                machine: "m1".into(),
                version: "1.3.0".into(),
            },
            json!({"type":"daemon.update","requestId":"r","machine":"m1","version":"1.3.0"}),
        ),
        (
            ClientToHub::DefaultAgentSet {
                request_id: "r".into(),
                agent: "claude".into(),
            },
            json!({"type":"defaultAgent.set","requestId":"r","agent":"claude"}),
        ),
        (
            ClientToHub::DefaultEffortSet {
                request_id: "r".into(),
                effort: Some("xhigh".into()),
            },
            json!({"type":"defaultEffort.set","requestId":"r","effort":"xhigh"}),
        ),
        (
            ClientToHub::DefaultEffortSet {
                request_id: "r".into(),
                effort: None,
            },
            json!({"type":"defaultEffort.set","requestId":"r"}),
        ),
        (
            ClientToHub::DefaultModelSet {
                request_id: "r".into(),
                model: Some("opus".into()),
            },
            json!({"type":"defaultModel.set","requestId":"r","model":"opus"}),
        ),
        (
            ClientToHub::DefaultModelSet {
                request_id: "r".into(),
                model: None,
            },
            json!({"type":"defaultModel.set","requestId":"r"}),
        ),
        (
            ClientToHub::AgentDefaultSet {
                request_id: "r".into(),
                agent: CODEX.into(),
                field: AgentDefaultField::Model,
                value: Some("gpt-test".into()),
            },
            json!({"type":"agentDefault.set","requestId":"r","agent":"codex","field":"model","value":"gpt-test"}),
        ),
        (
            ClientToHub::AgentDefaultSet {
                request_id: "r".into(),
                agent: CODEX.into(),
                field: AgentDefaultField::Effort,
                value: None,
            },
            json!({"type":"agentDefault.set","requestId":"r","agent":"codex","field":"effort"}),
        ),
    ] {
        assert_eq!(sent(&command), expected);
    }
}

#[test]
fn reads_the_worktree_headings_and_writes_their_commands_as_gasho_hub_has_them() {
    let mut machines = Machines::default();
    machines.apply(read(
        r#"{"type":"snapshot","machines":[{"id":"m1","name":"desk","connected":true}],"server":{"version":"older"}}"#,
    ));
    // An older gasho-hub keeps no headings, nor where a worktree was put.
    assert_eq!(machines.server.as_ref().unwrap().headings, None);
    assert!(machines.list[0].worktree_headings.is_empty());

    machines.apply(read(
        r#"{"type":"server","server":{"headings":[{"id":"in-progress","title":"進行中"},{"id":"h2","title":"レビュー待ち"}]}}"#,
    ));
    machines.apply(read(
        r#"{"type":"machine","machine":{"id":"m1","name":"desk","connected":true,"worktreeHeadings":{"/r/app":"h2"}}}"#,
    ));
    let headings = machines.server.as_ref().unwrap().headings.as_deref().unwrap();
    assert_eq!(
        headings
            .iter()
            .map(|h| (h.id.as_str(), h.title.as_str()))
            .collect::<Vec<_>>(),
        [("in-progress", "進行中"), ("h2", "レビュー待ち")]
    );
    assert_eq!(machines.list[0].worktree_headings["/r/app"], "h2");
    machines.apply(read(r#"{"type":"server","server":{"headings":[]}}"#));
    assert_eq!(machines.server.as_ref().unwrap().headings.as_deref(), Some(&[][..]));

    for (command, expected) in [
        (
            ClientToHub::HeadingAdd {
                request_id: "r1".into(),
                title: "進行中".into(),
            },
            json!({"type":"heading.add","requestId":"r1","title":"進行中"}),
        ),
        (
            ClientToHub::HeadingRename {
                request_id: "r2".into(),
                id: "h1".into(),
                title: "待ち".into(),
            },
            json!({"type":"heading.rename","requestId":"r2","id":"h1","title":"待ち"}),
        ),
        (
            ClientToHub::HeadingMove {
                request_id: "r3".into(),
                id: "h1".into(),
                delta: -1,
            },
            json!({"type":"heading.move","requestId":"r3","id":"h1","delta":-1}),
        ),
        (
            ClientToHub::HeadingMove {
                request_id: "r3".into(),
                id: "h1".into(),
                delta: 1,
            },
            json!({"type":"heading.move","requestId":"r3","id":"h1","delta":1}),
        ),
        (
            ClientToHub::HeadingRemove {
                request_id: "r4".into(),
                id: "h1".into(),
            },
            json!({"type":"heading.remove","requestId":"r4","id":"h1"}),
        ),
        (
            ClientToHub::WorktreePlace {
                request_id: "r5".into(),
                machine: "m1".into(),
                path: "/r/app".into(),
                heading: Some("h2".into()),
            },
            json!({"type":"worktree.place","requestId":"r5","machine":"m1","path":"/r/app","heading":"h2"}),
        ),
        // Without a heading, it is put under none (「その他」).
        (
            ClientToHub::WorktreePlace {
                request_id: "r6".into(),
                machine: "m1".into(),
                path: "/r/app".into(),
                heading: None,
            },
            json!({"type":"worktree.place","requestId":"r6","machine":"m1","path":"/r/app"}),
        ),
    ] {
        assert_eq!(sent(&command), expected);
    }
}

#[test]
fn reads_codex_defaults_from_snapshot_and_server_updates() {
    let mut machines = Machines::default();
    machines.apply(read(
        r#"{"type":"snapshot","machines":[],"server":{"version":"older"}}"#,
    ));
    assert!(machines.server.as_ref().unwrap().agent_defaults.is_none());

    machines.apply(read(r#"{"type":"server","server":{"agentDefaults":{}}}"#));
    assert!(
        machines
            .server
            .as_ref()
            .unwrap()
            .agent_defaults
            .as_ref()
            .unwrap()
            .is_empty()
    );

    for message in [
        r#"{"type":"snapshot","machines":[],"server":{"agentDefaults":{"codex":{"model":"gpt-test","effort":"ultra"}}}}"#,
        r#"{"type":"server","server":{"agentDefaults":{"codex":{"model":"gpt-test","effort":"ultra"}}}}"#,
    ] {
        machines.apply(read(message));
        let saved = &machines.server.as_ref().unwrap().agent_defaults.as_ref().unwrap()[CODEX];
        assert_eq!(saved.model.as_deref(), Some("gpt-test"));
        assert_eq!(saved.effort.as_deref(), Some("ultra"));
    }
}

#[test]
fn retains_server_default_and_update_information() {
    let mut machines = Machines::default();
    machines.apply(read(
        r#"{"type":"snapshot","machines":[{"id":"m1","name":"desk","connected":true,"claudeSubscriptionType":"pro",
        "daemonVersion":"1.1.0","update":{"canUpdate":true,"installed":["1.0.0","1.1.0"],"previous":"1.0.0",
        "progress":{"version":"1.2.0","step":"wait","at":100},"trialMs":30000}}],
        "server":{"version":"1.0.0","update":{"canUpdate":false,"reason":"手動で更新",
        "command":"gasho-hub service install"}}}"#,
    ));
    let server = machines.server.as_ref().unwrap();
    let update = server.update.as_ref().unwrap();
    assert!(!update.can_update);
    assert_eq!(update.command.as_deref(), Some("gasho-hub service install"));
    let machine = &machines.list[0];
    assert_eq!(machine.claude_subscription_type.as_deref(), Some("pro"));
    let update = machine.update.as_ref().unwrap();
    assert!(update.can_update);
    assert_eq!(update.installed, ["1.0.0", "1.1.0"]);
    assert_eq!(update.previous.as_deref(), Some("1.0.0"));
    assert_eq!(update.trial_ms, Some(30_000.0));
    let progress = update.progress.as_ref().unwrap();
    assert_eq!(
        (progress.version.as_str(), progress.step.as_str(), progress.at),
        ("1.2.0", "wait", 100.0)
    );

    machines.apply(read(
        r#"{"type":"server","server":{"version":"1.2.0","defaultAgent":"codex","defaultEffort":"xhigh",
        "defaultModel":"opus","update":{"canUpdate":true,"failed":{"version":"1.3.0","error":"failed","at":1000},
        "rolledBack":{"from":"1.2.1","to":"1.2.0","at":2000}}}}"#,
    ));
    let server = machines.server.as_ref().unwrap();
    assert_eq!(server.default_agent.as_deref(), Some("codex"));
    assert_eq!(server.default_effort.as_deref(), Some("xhigh"));
    assert_eq!(server.default_model.as_deref(), Some("opus"));
    let update = server.update.as_ref().unwrap();
    assert_eq!(update.failed.as_ref().unwrap().error, "failed");
    assert_eq!(update.rolled_back.as_ref().unwrap().to, "1.2.0");
}

#[test]
fn transcript_get_leaves_before_out_unless_given() {
    let mut get = ClientToHub::TranscriptGet {
        machine: "m1".into(),
        session_id: "s1".into(),
        before: None,
        limit: 50,
        turns: false,
    };
    assert_eq!(
        sent(&get),
        json!({"type":"transcript.get","machine":"m1","sessionId":"s1","limit":50})
    );
    if let ClientToHub::TranscriptGet { before, .. } = &mut get {
        *before = Some(120);
    }
    assert_eq!(
        sent(&get),
        json!({"type":"transcript.get","machine":"m1","sessionId":"s1","before":120,"limit":50})
    );
    if let ClientToHub::TranscriptGet { before, turns, .. } = &mut get {
        *before = None;
        *turns = true;
    }
    assert_eq!(
        sent(&get),
        json!({"type":"transcript.get","machine":"m1","sessionId":"s1","limit":50,"turns":true})
    );
}

#[test]
fn an_entry_of_another_shape_is_kept_in_its_place_marked_and_the_others_are_read() {
    let message = read(
        r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","start":0,"total":5,
        "entries":[
          {"uuid":"u1","role":"user","blocks":[{"type":"text","text":"直して"}]},
          {"uuid":"x1","ts":"2026-12-11T09:00:00Z","role":"assistant","blocks":[{"type":"text","text":3}]},
          {"uuid":"x2","role":"assistant"},
          "not an entry",
          {"uuid":"a1","role":"assistant","blocks":[{"type":"text","text":"直しました"}]}]}"#,
    );
    let HubToClient::TranscriptPage { entries, .. } = message else {
        panic!("{message:?}");
    };
    let kept: Vec<_> = entries
        .iter()
        .map(|e| (e.uuid.as_str(), e.ts.as_deref(), e.unreadable, e.blocks.len()))
        .collect();
    assert_eq!(
        kept,
        [
            ("u1", None, false, 1),
            ("x1", Some("2026-12-11T09:00:00Z"), true, 0),
            ("x2", None, true, 0),
            ("", None, true, 0),
            ("a1", None, false, 1),
        ]
    );
    assert!(entries[1..4].iter().all(|e| e.role == TranscriptRole::System));
    // Appended ones too; entries that are not a list are none.
    let HubToClient::TranscriptAppend { entries, .. } =
        read(r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[{"uuid":"y","blocks":null}]}"#)
    else {
        panic!();
    };
    assert!(entries[0].unreadable);
    let HubToClient::TranscriptAppend { entries, .. } =
        read(r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":{"uuid":"z"}}"#)
    else {
        panic!();
    };
    assert!(entries.is_empty());
}

#[test]
fn reads_the_turns_of_a_page_and_those_told_on_their_own() {
    let message = read(
        r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","start":0,"total":3,
        "entries":[
          {"uuid":"u1","role":"user","blocks":[{"type":"text","text":"直して"}]},
          {"uuid":"u2","role":"user","blocks":[{"type":"text","text":"追加"}],"queued":true},
          {"uuid":"u3","role":"system","blocks":[],"stopBlocked":true}],
        "turns":[{"index":0,"uuid":"u1","ts":"2026-12-11T09:00:00Z","prompt":"直して","endTs":"2026-12-11T09:05:00Z",
          "answer":"直しました。","title":{"text":"版を直した","state":"done","by":"haiku"}}]}"#,
    );
    let HubToClient::TranscriptPage { entries, turns, .. } = message else {
        panic!("{message:?}");
    };
    assert!(!entries[0].queued && entries[1].queued && entries[2].stop_blocked);
    let turns = turns.unwrap();
    assert_eq!(turns[0].end_ts.as_deref(), Some("2026-12-11T09:05:00Z"));
    let title = turns[0].title.as_ref().unwrap();
    assert_eq!(
        (title.text.as_str(), title.state, title.by.as_str()),
        ("版を直した", TitleState::Done, "haiku")
    );
    // A page without them (another agent's, a feature off) has none.
    let HubToClient::TranscriptPage { turns, .. } =
        read(r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","entries":[]}"#)
    else {
        panic!();
    };
    assert!(turns.is_none());

    let mut transcript = Transcript::new("m1", "s1");
    let turn = read(
        r#"{"type":"transcript.turn","machine":"m1","sessionId":"s1",
        "turn":{"index":4,"uuid":"u5","prompt":"次","title":{"text":"?","state":"later","by":"mark"}}}"#,
    );
    let HubToClient::TranscriptTurn { turn, .. } = turn else {
        panic!("{turn:?}");
    };
    assert_eq!(turn.title.as_ref().unwrap().state, TitleState::Unknown);
    // Told before the first page with the turns: it comes with that page.
    assert!(!transcript.apply_turn("m1", "s1", turn.clone()));
    transcript.turns = Some(turns_of(&[(0, "u1")]));
    assert!(!transcript.apply_turn("m1", "other", turn.clone()));
    assert!(transcript.apply_turn("m1", "s1", turn.clone()));
    assert_eq!(transcript.turns.as_ref().unwrap().len(), 2);
}

fn turns_of(list: &[(u64, &str)]) -> Vec<TranscriptTurn> {
    list.iter()
        .map(|(index, uuid)| TranscriptTurn {
            index: *index,
            uuid: (*uuid).into(),
            ts: None,
            prompt: String::new(),
            end_ts: None,
            answer: None,
            title: None,
        })
        .collect()
}

#[test]
fn session_input_and_permission_answer_are_written_as_gasho_hub_reads_them() {
    assert_eq!(
        sent(&ClientToHub::SessionInput {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            text: "hello".into(),
            model: None,
            effort: None,
            ultracode: None,
            fast: None,
            plan: None,
            goal: None,
            orchestration: None,
            simplify: None,
            gassho_mode: None,
            agent_model: None,
            agent_effort: None,
            files: None,
            via: None,
        }),
        json!({"type":"session.input","requestId":"r1","machine":"m1","sessionId":"s1","text":"hello"})
    );
    for (decision, json) in [
        (PermissionDecision::Allow, "allow"),
        (PermissionDecision::Always, "always"),
        (PermissionDecision::Deny, "deny"),
    ] {
        assert_eq!(
            sent(&ClientToHub::PermissionAnswer {
                request_id: "r2".into(),
                machine: "m1".into(),
                session_id: "s1".into(),
                permission_id: "p1".into(),
                decision,
                answers: None,
                mode: None,
                message: None,
            }),
            json!({"type":"permission.answer","requestId":"r2","machine":"m1","sessionId":"s1",
                "permissionId":"p1","decision":json})
        );
    }
}

fn entry(uuid: &str, text: &str) -> TranscriptEntry {
    TranscriptEntry {
        uuid: uuid.into(),
        ts: None,
        role: TranscriptRole::User,
        blocks: vec![TranscriptBlock::Text {
            text: text.into(),
            cards: Vec::new(),
        }]
        .into(),
        interrupted: false,
        is_sidechain: false,
        compaction: None,
        queued: false,
        stop_blocked: false,
        unreadable: false,
    }
}

/// An entry recorded at `ts`.
fn entry_at(uuid: &str, ts: &str) -> TranscriptEntry {
    TranscriptEntry {
        ts: Some(ts.into()),
        ..entry(uuid, uuid)
    }
}

fn uuids(transcript: &Transcript) -> Vec<&str> {
    transcript.entries.iter().map(|e| e.uuid.as_str()).collect()
}

#[test]
fn reads_a_transcript_page_with_every_block() {
    let message = read(
        r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","requestId":"x","start":10,"total":12,
        "entries":[
          {"uuid":"u1","ts":"2026-01-01T00:00:00Z","role":"user","blocks":[{"type":"text","text":"hi"}],"isSidechain":false},
          {"uuid":"u2","role":"assistant","blocks":[
            {"type":"tool_use","id":"t1","name":"Bash","input":"{}","summary":"ls","sent":{"files":[]}},
            {"type":"tool_result","toolUseId":"t1","content":"no such file","isError":true},
            {"type":"image"},
            {"type":"thinking","thinking":"..."}],"interrupted":true}]}"#,
    );
    let HubToClient::TranscriptPage {
        machine,
        session_id,
        entries,
        start,
        total,
        error,
        ..
    } = message
    else {
        panic!("{message:?}");
    };
    assert_eq!(
        (machine.as_str(), session_id.as_str(), start, total, error),
        ("m1", "s1", 10, 12, None)
    );
    assert_eq!(entries[0], {
        let mut e = entry("u1", "hi");
        e.ts = Some("2026-01-01T00:00:00Z".into());
        e
    });
    assert_eq!(entries[1].role, TranscriptRole::Assistant);
    assert!(entries[1].interrupted);
    assert_eq!(
        entries[1].blocks.as_ref(),
        vec![
            TranscriptBlock::ToolUse {
                id: Some("t1".into()),
                name: "Bash".into(),
                input: "{}".into(),
                summary: Some("ls".into()),
                sent: Some(Box::new(SentFiles {
                    files: vec![],
                    caption: None,
                    attach: false,
                })),
            },
            TranscriptBlock::ToolResult {
                tool_use_id: Some("t1".into()),
                content: "no such file".into(),
                is_error: true,
            },
            TranscriptBlock::Image,
            TranscriptBlock::Unrecognized,
        ]
    );
}

#[test]
fn reads_a_transcript_page_with_an_error() {
    assert_eq!(
        read(r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","error":"no transcript"}"#),
        HubToClient::TranscriptPage {
            machine: "m1".into(),
            session_id: "s1".into(),
            entries: vec![],
            start: 0,
            total: 0,
            error: Some("no transcript".into()),
            turns: None,
        }
    );
}

#[test]
fn an_unknown_role_is_unknown_and_reads_the_rest() {
    let HubToClient::TranscriptAppend { entries, .. } = read(
        r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[
        {"uuid":"u1","role":"tool","blocks":[{"type":"text","text":"x"}]},{"uuid":"u2"}]}"#,
    ) else {
        panic!()
    };
    assert_eq!(entries[0].role, TranscriptRole::Unknown);
    assert_eq!(
        entries[0].blocks.as_ref(),
        vec![TranscriptBlock::Text {
            text: "x".into(),
            cards: Vec::new()
        }]
    );
    // One without its blocks cannot be drawn (gasho-web's `readableEntries`).
    assert!(entries[1].unreadable && entries[1].blocks.is_empty());
}

#[test]
fn reads_command_results() {
    assert_eq!(
        read(r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":true,"queued":true}}"#),
        HubToClient::CommandResult {
            request_id: "r1".into(),
            machine: "m1".into(),
            result: CommandResult {
                ok: true,
                error: None,
                queued: true,
                ..CommandResult::default()
            },
        }
    );
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r2","machine":"m1","result":{"ok":false,"error":"not managed","warning":"w"}}"#,
    ) else {
        panic!()
    };
    assert_eq!(
        result,
        CommandResult {
            ok: false,
            error: Some("not managed".into()),
            warning: Some("w".into()),
            ..CommandResult::default()
        }
    );
}

#[test]
fn reads_managed_and_permission_requests_of_a_session() {
    let session: SessionInfo = serde_json::from_str(
        r#"{"sessionId":"s1","cwd":"/a","managed":true,"permissionRequests":[
        {"id":"p1","toolName":"Bash","input":"{\"command\":\"npm test\"}","summary":"npm test","at":1700000000000,
         "always":"Bash(npm test:*)","caption":"x"},
        {"id":"p2","toolName":"Edit","input":"{}"}]}"#,
    )
    .unwrap();
    assert!(session.managed);
    assert_eq!(
        session.permission_requests,
        vec![
            PermissionRequestInfo {
                id: "p1".into(),
                tool_name: "Bash".into(),
                input: r#"{"command":"npm test"}"#.into(),
                summary: Some("npm test".into()),
                at: Some(1_700_000_000_000.0),
                always: Some("Bash(npm test:*)".into()),
                questions: None,
                plan: None,
                answer_as_message: false,
                unanswerable: None,
                screen: None,
                browser: None,
            },
            PermissionRequestInfo {
                id: "p2".into(),
                tool_name: "Edit".into(),
                input: "{}".into(),
                summary: None,
                at: None,
                always: None,
                questions: None,
                plan: None,
                answer_as_message: false,
                unanswerable: None,
                screen: None,
                browser: None,
            },
        ]
    );
    let empty: SessionInfo = serde_json::from_str(r#"{"sessionId":"s1","cwd":"/a","permissionRequests":[]}"#).unwrap();
    let absent: SessionInfo = serde_json::from_str(r#"{"sessionId":"s1","cwd":"/a"}"#).unwrap();
    for session in [empty, absent] {
        assert!(!session.managed && session.permission_requests.is_empty());
    }
}

#[test]
fn the_first_page_replaces_the_entries_without_duplicates() {
    let mut t = Transcript::new("m1", "s1");
    assert!(t.apply_page(
        "m1",
        "s1",
        vec![entry("a", "1"), entry("b", "2"), entry("a", "again")],
        40,
        42,
        None,
        false
    ));
    assert_eq!(uuids(&t), ["a", "b"]);
    assert_eq!((t.start, t.total, t.loaded), (40, 42, true));
    assert_eq!(t.entries[0], entry("a", "1"));
}

#[test]
fn a_latest_page_far_past_the_entries_shown_takes_their_place() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page(
        "m1",
        "s1",
        vec![
            entry_at("a", "2026-01-02T03:00:00Z"),
            entry_at("b", "2026-01-02T03:01:00Z"),
        ],
        40,
        42,
        None,
        false,
    );
    // They do not reach it, and were recorded before its last entry: they go.
    t.apply_page(
        "m1",
        "s1",
        vec![entry_at("c", "2026-01-02T04:00:00Z")],
        50,
        51,
        None,
        false,
    );
    assert_eq!(uuids(&t), ["c"]);
    assert_eq!((t.start, t.total), (50, 51));
}

// gasho-web's `takePage`: the latest page read again (as the session is opened again, or the connection comes back)
// holds the entries as they were when it was read; those told meanwhile, recorded since its last one, stay below it.
#[test]
fn the_latest_page_read_again_keeps_what_came_while_it_was_read() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page(
        "m1",
        "s1",
        vec![entry_at("a", "2026-01-02T03:00:00Z")],
        0,
        1,
        None,
        false,
    );
    t.apply_append(
        "m1",
        "s1",
        vec![
            entry_at("b", "2026-01-02T03:01:00Z"),
            entry_at("c", "2026-01-02T03:02:00Z"),
        ],
    );
    // Read before c was recorded.
    t.apply_page(
        "m1",
        "s1",
        vec![
            entry_at("a", "2026-01-02T03:00:00Z"),
            entry_at("b", "2026-01-02T03:01:00Z"),
        ],
        0,
        2,
        None,
        false,
    );
    assert_eq!(uuids(&t), ["a", "b", "c"]);
    assert_eq!((t.start, t.total), (0, 3));

    // An empty page, a brand-new session's: what was told is newer than it.
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", Vec::new(), 0, 0, None, false);
    t.apply_append("m1", "s1", vec![entry_at("a", "2026-01-02T03:00:00Z")]);
    t.apply_page("m1", "s1", Vec::new(), 0, 0, None, false);
    assert_eq!(uuids(&t), ["a"]);
    assert_eq!((t.start, t.total), (0, 1));
}

#[test]
fn the_latest_page_read_again_keeps_the_older_pages_above_it_when_they_reach_it() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", vec![entry("c", "3"), entry("d", "4")], 2, 4, None, false);
    t.apply_page("m1", "s1", vec![entry("a", "1"), entry("b", "2")], 0, 4, None, true);
    // Two entries were added while it was away: the latest page overlaps the last one read.
    t.apply_page(
        "m1",
        "s1",
        vec![entry("d", "4"), entry("e", "5"), entry("f", "6")],
        3,
        6,
        None,
        false,
    );
    assert_eq!(uuids(&t), ["a", "b", "c", "d", "e", "f"]);
    assert_eq!((t.start, t.total), (0, 6));
    // Right after the last one read.
    t.apply_page("m1", "s1", vec![entry("g", "7")], 6, 7, None, false);
    assert_eq!(uuids(&t), ["a", "b", "c", "d", "e", "f", "g"]);
    assert_eq!((t.start, t.total), (0, 7));
    // Not reaching it (more than a page was added): the older ones are not put above a gap, nor below it, as they
    // were recorded before it.
    t.apply_page(
        "m1",
        "s1",
        vec![entry_at("z", "9999-01-01T00:00:00Z")],
        25,
        26,
        None,
        false,
    );
    assert_eq!(uuids(&t), ["z"]);
    assert_eq!((t.start, t.total), (25, 26));
}

#[test]
fn a_transcript_kept_for_a_minute_comes_back_whole_and_is_forgotten_after_it() {
    let t0 = Instant::now();
    let loaded = |id: &str| {
        let mut t = Transcript::new("m1", id);
        t.apply_page("m1", id, vec![entry("a", "1")], 0, 1, None, false);
        t
    };
    let mut hidden = HiddenTranscripts::default();
    hidden.hide(loaded("s1"), t0);
    hidden.hide(loaded("s2"), t0);
    // One no page came for holds nothing.
    hidden.hide(Transcript::new("m1", "s3"), t0);
    assert_eq!(hidden.len(), 2);

    // Shown again within a minute: it is kept, and taken out.
    let back = hidden
        .show("m1", "s1", t0 + KEEP_HIDDEN - Duration::from_secs(1))
        .unwrap();
    assert_eq!(uuids(&back), ["a"]);
    assert_eq!(hidden.len(), 1);
    assert!(hidden.show("m1", "s1", t0).is_none());

    // The other one is not shown again: gone with the minute.
    assert!(!hidden.expire(t0 + KEEP_HIDDEN - Duration::from_millis(1)));
    assert_eq!(hidden.len(), 1);
    assert!(hidden.expire(t0 + KEEP_HIDDEN));
    assert!(hidden.is_empty());
    assert!(hidden.show("m1", "s2", t0 + KEEP_HIDDEN).is_none());
}

#[test]
fn a_session_shown_after_the_minute_is_read_anew() {
    let t0 = Instant::now();
    let mut kept = Transcript::new("m1", "s1");
    kept.apply_page("m1", "s1", vec![entry("a", "1")], 0, 1, None, false);
    let mut hidden = HiddenTranscripts::default();
    hidden.hide(kept, t0);
    assert!(hidden.show("m1", "s1", t0 + KEEP_HIDDEN).is_none());
}

#[test]
fn a_hidden_transcript_is_replaced_by_the_same_session_hidden_again() {
    let t0 = Instant::now();
    let loaded = |text: &str| {
        let mut t = Transcript::new("m1", "s1");
        t.apply_page("m1", "s1", vec![entry(text, text)], 0, 1, None, false);
        t
    };
    let mut hidden = HiddenTranscripts::default();
    hidden.hide(loaded("old"), t0);
    hidden.hide(loaded("new"), t0 + Duration::from_secs(30));
    assert_eq!(hidden.len(), 1);
    // Kept for a minute from the last time it was hidden.
    let back = hidden.show("m1", "s1", t0 + Duration::from_secs(80)).unwrap();
    assert_eq!(uuids(&back), ["new"]);
}

// The open conversation, and the sessions the posts of a Reaction's conversation are at work in (gasho-web's
// `showTranscript` of `RunWorking`), told together.
#[test]
fn gasho_hub_is_told_the_conversations_shown_only_when_they_change_and_again_on_each_connection() {
    let mut watching = Watching::default();
    let watch = |sessions: serde_json::Value| json!({"type":"transcript.watch","sessions":sessions});
    let sent = |m: Option<ClientToHub>| m.map(|m| serde_json::to_value(m).unwrap());
    // Told first even when none is open: gasho-hub sends all of them to a page that never said.
    assert_eq!(sent(watching.tell(&[])), Some(watch(json!([]))));
    assert_eq!(sent(watching.tell(&[])), None);
    assert_eq!(
        sent(watching.tell(&[("m1", "s1")])),
        Some(watch(json!([{"machine":"m1","sessionId":"s1"}])))
    );
    assert_eq!(sent(watching.tell(&[("m1", "s1")])), None);
    assert_eq!(
        sent(watching.tell(&[("m1", "s2")])),
        Some(watch(json!([{"machine":"m1","sessionId":"s2"}])))
    );
    assert_eq!(
        sent(watching.tell(&[("m1", "s2"), ("m1", "r1")])),
        Some(watch(
            json!([{"machine":"m1","sessionId":"s2"},{"machine":"m1","sessionId":"r1"}])
        ))
    );
    assert_eq!(sent(watching.tell(&[("m1", "s2"), ("m1", "r1")])), None);
    assert_eq!(
        sent(watching.tell(&[("m1", "s2")])),
        Some(watch(json!([{"machine":"m1","sessionId":"s2"}])))
    );
    assert_eq!(sent(watching.tell(&[])), Some(watch(json!([]))));
    // A new connection: gasho-hub knows nothing of it.
    watching.tell(&[("m1", "s2")]);
    watching.forget();
    assert_eq!(
        sent(watching.tell(&[("m1", "s2")])),
        Some(watch(json!([{"machine":"m1","sessionId":"s2"}])))
    );
}

#[test]
fn says_the_features_it_takes_and_asks_for_a_machine_again() {
    // Gasho has no card that asks whether to trust a folder (4rtofl/Gasho.GPUI#1221), so that no subtask waits for it.
    let features = if cfg!(feature = "canary") {
        json!(["machine.sessions", "session.trustFolder"])
    } else {
        json!(["machine.sessions"])
    };
    assert_eq!(
        serde_json::to_value(ClientToHub::Features {
            features: FEATURES.to_vec(),
        })
        .unwrap(),
        json!({"type": "features", "features": features})
    );
    assert_eq!(
        serde_json::to_value(ClientToHub::MachineGet { machine: "m1".into() }).unwrap(),
        json!({"type":"machine.get","machine":"m1"})
    );
}

#[test]
fn entries_appended_before_the_first_page_stay_after_it() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_append("m1", "s1", vec![entry("b", "2"), entry("new", "x")]);
    t.apply_page("m1", "s1", vec![entry("a", "1"), entry("b", "2")], 0, 2, None, false);
    assert_eq!(uuids(&t), ["a", "b", "new"]);
    assert_eq!((t.start, t.total), (0, 3));
    // Shown from then on: appended again, it is not added twice.
    assert!(t.shows("new"));
    t.apply_append("m1", "s1", vec![entry("new", "x")]);
    assert_eq!(uuids(&t), ["a", "b", "new"]);
}

#[test]
fn the_entries_shown_are_known_by_their_uuids_through_pages_and_appends() {
    // Each recorded a minute after the one before: an entry no page holds any more was recorded before its last.
    let mut t = Transcript::new("m1", "s1");
    t.apply_page(
        "m1",
        "s1",
        vec![
            entry_at("c", "2026-01-02T03:02:00Z"),
            entry_at("d", "2026-01-02T03:03:00Z"),
        ],
        2,
        4,
        None,
        false,
    );
    t.apply_page(
        "m1",
        "s1",
        vec![
            entry_at("a", "2026-01-02T03:00:00Z"),
            entry_at("b", "2026-01-02T03:01:00Z"),
        ],
        0,
        4,
        None,
        true,
    );
    assert!(["a", "b", "c", "d"].iter().all(|uuid| t.shows(uuid)));
    assert!(!t.shows("e"));
    // The latest page read again keeps the older ones that reach it.
    t.apply_page(
        "m1",
        "s1",
        vec![
            entry_at("c", "2026-01-02T03:02:00Z"),
            entry_at("e", "2026-01-02T03:04:00Z"),
        ],
        2,
        5,
        None,
        false,
    );
    assert_eq!(uuids(&t), ["a", "b", "c", "e"]);
    assert!(["a", "b", "c", "e"].iter().all(|uuid| t.shows(uuid)));
    assert!(!t.shows("d"));
    // One that does not: those it leaves out are no longer shown, and come again when appended.
    t.apply_page(
        "m1",
        "s1",
        vec![entry_at("x", "2026-01-02T03:09:00Z")],
        9,
        10,
        None,
        false,
    );
    assert!(t.shows("x") && !t.shows("a") && !t.shows("e"));
    t.apply_append(
        "m1",
        "s1",
        vec![
            entry_at("e", "2026-01-02T03:04:00Z"),
            entry_at("x", "2026-01-02T03:09:00Z"),
            entry("", "10"),
        ],
    );
    assert_eq!(uuids(&t), ["x", "e", ""]);
    // One without a uuid is never taken for one shown.
    assert!(t.shows("e") && !t.shows(""));
}

#[test]
fn entries_without_a_uuid_are_never_taken_for_duplicates() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page(
        "m1",
        "s1",
        vec![entry("", "1"), entry("", "2"), entry("c", "3")],
        2,
        5,
        None,
        false,
    );
    assert_eq!(t.entries.len(), 3);
    t.apply_page("m1", "s1", vec![entry("", "0"), entry("c", "3")], 0, 5, None, true);
    assert_eq!(uuids(&t), ["", "", "", "c"]);
    t.apply_append("m1", "s1", vec![entry("", "4"), entry("", "5")]);
    assert_eq!(t.entries.len(), 6);
    assert_eq!(t.entries[5], entry("", "5"));
    assert_eq!(t.total, 7);
}

#[test]
fn the_revision_goes_up_with_each_page_taken_and_each_entry_added() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", vec![entry("b", "2")], 1, 2, None, false);
    let taken = t.revision;
    assert!(taken > 0);

    // A page that failed, entries seen already, those of another session: the entries stay as they were.
    t.apply_page("m1", "s1", vec![], 0, 2, Some("timeout"), true);
    t.apply_append("m1", "s1", vec![entry("b", "2")]);
    t.apply_append("m1", "s2", vec![entry("x", "9")]);
    t.apply_page("m1", "s2", vec![entry("x", "9")], 0, 1, None, false);
    assert_eq!(t.revision, taken);

    t.apply_append("m1", "s1", vec![entry("b", "2"), entry("c", "3")]);
    assert_eq!(t.revision, taken + 1);
    t.apply_page("m1", "s1", vec![entry("a", "1")], 0, 3, None, true);
    assert_eq!(t.revision, taken + 2);
    // The latest page read again, as long as it was: a text in it may have grown.
    t.apply_page(
        "m1",
        "s1",
        vec![entry("b", "2"), entry("c", "3 and more")],
        1,
        3,
        None,
        false,
    );
    assert_eq!(uuids(&t), ["a", "b", "c"]);
    assert_eq!(t.revision, taken + 3);
}

#[test]
fn reads_the_questions_of_a_permission_request() {
    let request: PermissionRequestInfo = serde_json::from_str(
        r#"{"id":"p1","toolName":"AskUserQuestion","input":"{}","questions":[{"question":"Which?","options":[]}]}"#,
    )
    .unwrap();
    let questions = request.questions.unwrap();
    assert_eq!(
        (questions[0].question.as_str(), questions[0].options.len()),
        ("Which?", 0)
    );
}

#[test]
fn reads_the_reason_and_terminal_fields_of_read_only_questions() {
    let session: SessionInfo = serde_json::from_value(json!({
        "sessionId": "s1",
        "cwd": "/repo",
        "terminal": "gasho-repo-1234",
        "bridgeSessionId": "session_01abc",
        "permissionRequests": [
            {"id": "expired", "toolName": "AskUserQuestion", "input": "{}", "unanswerable": "expired"},
            {"id": "undelivered", "toolName": "AskUserQuestion", "input": "", "unanswerable": "undelivered",
             "summary": "どの方式にしますか？"},
            {"id": "new", "toolName": "AskUserQuestion", "input": "{}", "unanswerable": "future-reason"},
            {"id": "older", "toolName": "AskUserQuestion", "input": "{}"},
            {"id": "empty", "toolName": "AskUserQuestion", "input": "{}", "unanswerable": ""},
        ]
    }))
    .unwrap();
    assert_eq!(session.terminal.as_deref(), Some("gasho-repo-1234"));
    assert_eq!(session.bridge_session_id.as_deref(), Some("session_01abc"));
    assert_eq!(
        session
            .permission_requests
            .iter()
            .map(PermissionRequestInfo::unanswerable_reason)
            .collect::<Vec<_>>(),
        [Some("expired"), Some("undelivered"), Some("future-reason"), None, None]
    );
    let undelivered = &session.permission_requests[1];
    assert_eq!(undelivered.summary.as_deref(), Some("どの方式にしますか？"));
    assert!(undelivered.questions.is_none());
}

#[test]
fn an_older_page_goes_before_without_duplicates() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", vec![entry("c", "3"), entry("d", "4")], 2, 4, None, false);
    t.apply_page(
        "m1",
        "s1",
        vec![entry("a", "1"), entry("b", "2"), entry("b", "2"), entry("c", "3")],
        0,
        4,
        None,
        true,
    );
    assert_eq!(uuids(&t), ["a", "b", "c", "d"]);
    assert_eq!((t.start, t.total), (0, 4));
}

#[test]
fn appended_entries_go_at_the_end_once() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", vec![entry("a", "1"), entry("b", "2")], 8, 10, None, false);
    assert!(t.apply_append("m1", "s1", vec![entry("b", "2"), entry("c", "3"), entry("c", "3")]));
    assert_eq!(uuids(&t), ["a", "b", "c"]);
    assert_eq!(t.total, 11);
}

#[test]
fn pages_and_appends_of_another_machine_or_session_are_ignored() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", vec![entry("a", "1")], 0, 1, None, false);
    let before = t.clone();
    assert!(!t.apply_page("m2", "s1", vec![entry("x", "x")], 0, 1, None, false));
    assert!(!t.apply_page("m1", "s2", vec![entry("x", "x")], 0, 1, None, false));
    assert!(!t.apply_append("m2", "s1", vec![entry("x", "x")]));
    assert!(!t.apply_append("m1", "s2", vec![entry("x", "x")]));
    assert_eq!(t, before);
}

#[test]
fn a_page_with_an_error_keeps_the_entries() {
    let mut t = Transcript::new("m1", "s1");
    t.apply_page("m1", "s1", vec![entry("a", "1"), entry("b", "2")], 5, 7, None, false);
    assert!(t.apply_page("m1", "s1", vec![], 0, 0, Some("gone"), true));
    assert_eq!(uuids(&t), ["a", "b"]);
    assert_eq!((t.start, t.total), (5, 7));
    assert_eq!(t.error.as_deref(), Some("gone"));
    t.apply_page("m1", "s1", vec![entry("a", "1")], 0, 7, None, true);
    assert_eq!(t.error, None);
}

#[test]
fn finds_a_session_by_machine_and_id() {
    let mut machines = Machines::default();
    let mut m = machine("m1", "desk");
    m.sessions.push(session("/a"));
    machines.apply(snapshot(vec![m]));
    assert!(machines.session("m1", "s1").is_some());
    assert!(machines.session("m1", "s2").is_none());
    assert!(machines.session("m2", "s1").is_none());
}

#[test]
fn reads_what_a_machine_can_launch_and_resume() {
    let full: MachineInfo = serde_json::from_str(
        r#"{"id":"m1","name":"desk","connected":true,"canLaunch":true,"folders":["/a","/b"],"canResume":true,
        "canEnd":true,"folderRepos":[]}"#,
    )
    .unwrap();
    assert!(full.can_launch && full.can_resume);
    assert_eq!(full.folders, vec!["/a", "/b"]);
    let absent: MachineInfo = serde_json::from_str(r#"{"id":"m1","name":"desk","connected":true}"#).unwrap();
    let null: MachineInfo = serde_json::from_str(
        r#"{"id":"m1","name":"desk","connected":true,"canLaunch":null,"folders":null,"canResume":null}"#,
    )
    .unwrap();
    for read in [absent, null] {
        assert_eq!(read, machine("m1", "desk"));
    }
}

#[test]
fn reads_the_profile_of_a_session_and_the_profiles_of_a_machine() {
    let machine: MachineInfo = serde_json::from_str(
        r#"{"id":"m1","name":"desk","connected":true,"profiles":["chat"],"sessions":[
        {"sessionId":"s1","cwd":"/chats/a","profile":"chat"},{"sessionId":"s2","cwd":"/a"}]}"#,
    )
    .unwrap();
    assert_eq!(machine.profiles, vec![SessionProfile::Chat]);
    assert_eq!(machine.sessions[0].profile, Some(SessionProfile::Chat));
    assert_eq!(machine.sessions[1].profile, None);
}

#[test]
fn a_profile_it_does_not_know_does_not_drop_the_machine_or_its_sessions() {
    let machine: MachineInfo = serde_json::from_str(
        r#"{"id":"m1","name":"desk","connected":true,"profiles":["chat","review"],"sessions":[
        {"sessionId":"s1","cwd":"/a","profile":"review"}]}"#,
    )
    .unwrap();
    assert_eq!(machine.profiles, vec![SessionProfile::Chat, SessionProfile::Unknown]);
    assert_eq!(machine.sessions[0].profile, Some(SessionProfile::Unknown));
}

#[test]
fn a_machine_without_profiles_starts_none() {
    for json in [
        r#"{"id":"m1","name":"desk","connected":true}"#,
        r#"{"id":"m1","name":"desk","connected":true,"profiles":null}"#,
    ] {
        let machine: MachineInfo = serde_json::from_str(json).unwrap();
        assert!(machine.profiles.is_empty());
    }
}

#[test]
fn a_launch_carries_its_profile_only_when_it_has_one() {
    let launch = |profile| ClientToHub::SessionLaunch {
        account: None,
        request_id: "r1".into(),
        machine: "m1".into(),
        cwd: "/chats/a".into(),
        name: None,
        agent: None,
        trust: Some(true),
        model: None,
        effort: None,
        profile,
        tables: false,
        browser: false,
        g2rusl: false,
        orchestration: false,
        gassho_mode: None,
    };
    assert_eq!(
        sent(&launch(Some(SessionProfile::Chat))),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/chats/a","trust":true,"profile":"chat"})
    );
    assert_eq!(
        sent(&launch(None)),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/chats/a","trust":true})
    );
}

#[test]
fn writes_a_plugin_request_and_reads_its_response() {
    assert_eq!(
        sent(&ClientToHub::PluginRequest {
            request_id: "r1".into(),
            plugin: "just-chat".into(),
            machine: "m1".into(),
            session_id: None,
            method: "list".into(),
            params: None,
            summary: None,
        }),
        json!({"type":"plugin.request","requestId":"r1","plugin":"just-chat","machine":"m1","method":"list"})
    );
    assert_eq!(
        sent(&ClientToHub::PluginRequest {
            request_id: "r2".into(),
            plugin: "just-chat".into(),
            machine: "m1".into(),
            session_id: Some("s1".into()),
            method: "rename".into(),
            params: Some(json!({"id":"c1","title":"旅行"})),
            summary: Some("チャットの名前を変える".into()),
        }),
        json!({"type":"plugin.request","requestId":"r2","plugin":"just-chat","machine":"m1","sessionId":"s1",
            "method":"rename","params":{"id":"c1","title":"旅行"},"summary":"チャットの名前を変える"})
    );
    assert_eq!(
        read(r#"{"type":"plugin.response","requestId":"r1","result":{"chats":[]}}"#),
        HubToClient::PluginResponse {
            request_id: "r1".into(),
            result: Some(json!({"chats":[]})),
            error: None,
        }
    );
    assert_eq!(
        read(r#"{"type":"plugin.response","requestId":"r2","error":"no such chat"}"#),
        HubToClient::PluginResponse {
            request_id: "r2".into(),
            result: None,
            error: Some("no such chat".into()),
        }
    );
}

#[test]
fn reads_questions_plans_and_answers_as_a_message() {
    let request: PermissionRequestInfo = serde_json::from_str(
        r#"{"id":"p1","toolName":"AskUserQuestion","input":"{}","answerAsMessage":true,"questions":[
        {"question":"Which auth?","header":"Auth","multiSelect":true,"options":[
          {"label":"OAuth","description":"Sign in with a provider","preview":"GET /login"},
          {"label":"Password"}]},
        {"question":"Ship?","options":null}]}"#,
    )
    .unwrap();
    assert!(request.answer_as_message);
    assert_eq!(request.plan, None);
    assert_eq!(
        request.questions,
        Some(vec![
            AskedQuestion {
                question: "Which auth?".into(),
                header: Some("Auth".into()),
                options: vec![
                    AskedOption {
                        label: "OAuth".into(),
                        description: Some("Sign in with a provider".into()),
                        preview: Some("GET /login".into()),
                    },
                    AskedOption {
                        label: "Password".into(),
                        description: None,
                        preview: None,
                    },
                ],
                multi_select: true,
            },
            AskedQuestion {
                question: "Ship?".into(),
                header: None,
                options: vec![],
                multi_select: false,
            },
        ])
    );

    let plan: PermissionRequestInfo = serde_json::from_str(
        r##"{"id":"p2","toolName":"ExitPlanMode","input":"{}","plan":"# Plan\n1. Do it","questions":null,
        "answerAsMessage":null}"##,
    )
    .unwrap();
    assert_eq!(plan.plan.as_deref(), Some("# Plan\n1. Do it"));
    assert_eq!(plan.questions, None);
    assert!(!plan.answer_as_message);
}

#[test]
fn reads_the_results_of_launch_and_history() {
    let HubToClient::CommandResult { result, .. } =
        read(r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":true,"sessionId":"s9"}}"#)
    else {
        panic!()
    };
    assert_eq!(
        result,
        CommandResult {
            ok: true,
            session_id: Some("s9".into()),
            ..CommandResult::default()
        }
    );
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r2","machine":"m1","result":{"ok":false,"error":"trust",
        "needsTrust":true,"trustWarnings":["allows Bash(rm:*)"]}}"#,
    ) else {
        panic!()
    };
    assert!(result.needs_trust);
    assert_eq!(result.trust_warnings, vec!["allows Bash(rm:*)"]);
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r3","machine":"m1","result":{"ok":true,"history":[
        {"sessionId":"c1","title":"Fix login","cwd":"/a","lastActivityAt":1700000000000},
        {"sessionId":"c2","agent":"codex","cwd":"/a/b","lastActivityAt":1690000000000.5}]}}"#,
    ) else {
        panic!()
    };
    assert_eq!(
        result.history,
        Some(vec![
            PastConversation {
                session_id: "c1".into(),
                agent: None,
                title: Some("Fix login".into()),
                cwd: "/a".into(),
                last_activity_at: 1_700_000_000_000.0,
            },
            PastConversation {
                session_id: "c2".into(),
                agent: Some("codex".into()),
                title: None,
                cwd: "/a/b".into(),
                last_activity_at: 1_690_000_000_000.5,
            },
        ])
    );
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r4","machine":"m1","result":{"ok":true,"needsTrust":null,
        "trustWarnings":null,"history":null}}"#,
    ) else {
        panic!()
    };
    assert_eq!(
        result,
        CommandResult {
            ok: true,
            ..CommandResult::default()
        }
    );
}

#[test]
fn session_commands_are_written_as_the_protocol_has_them() {
    let launch = |name: Option<&str>, trust: Option<bool>| ClientToHub::SessionLaunch {
        account: None,
        request_id: "r1".into(),
        machine: "m1".into(),
        cwd: "/a".into(),
        name: name.map(Into::into),
        agent: None,
        trust,
        model: None,
        effort: None,
        profile: None,
        tables: false,
        browser: false,
        g2rusl: false,
        orchestration: false,
        gassho_mode: None,
    };
    assert_eq!(
        sent(&launch(None, None)),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a"})
    );
    assert_eq!(
        sent(&launch(Some("web"), Some(true))),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a","name":"web","trust":true})
    );
    assert_eq!(
        sent(&ClientToHub::SessionInterrupt {
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        }),
        json!({"type":"session.interrupt","requestId":"r2","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionRename {
            request_id: "r3".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            name: "new".into(),
        }),
        json!({"type":"session.rename","requestId":"r3","machine":"m1","sessionId":"s1","name":"new"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionRemove {
            request_id: "r4".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        }),
        json!({"type":"session.remove","requestId":"r4","machine":"m1","sessionId":"s1"})
    );
    let history = |subfolders| ClientToHub::SessionHistory {
        request_id: "r5".into(),
        machine: "m1".into(),
        cwd: "/a".into(),
        subfolders,
    };
    assert_eq!(
        sent(&history(None)),
        json!({"type":"session.history","requestId":"r5","machine":"m1","cwd":"/a"})
    );
    assert_eq!(
        sent(&history(Some(true))),
        json!({"type":"session.history","requestId":"r5","machine":"m1","cwd":"/a","subfolders":true})
    );
    assert_eq!(
        sent(&ClientToHub::SessionResume {
            account: None,
            request_id: "r6".into(),
            machine: "m1".into(),
            session_id: "c1".into(),
        }),
        json!({"type":"session.resume","requestId":"r6","machine":"m1","sessionId":"c1"})
    );
}

// The trial feature session-tab-pin (4rtofl/Gasho.Epic#800, Gasho Canary's): gasho-daemon keeps which tabs are pinned,
// for every screen, and tells which sessions a Reaction started, whose menu does not pin them.
#[test]
fn a_session_s_tab_is_pinned_and_unpinned_with_session_pin() {
    for pinned in [true, false] {
        assert_eq!(
            sent(&ClientToHub::SessionPin {
                request_id: "r1".into(),
                machine: "m1".into(),
                session_id: "s1".into(),
                pinned,
            }),
            json!({"type":"session.pin","requestId":"r1","machine":"m1","sessionId":"s1","pinned":pinned})
        );
    }
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "box", "connected": true, "canPinSessions": true,
        "sessions": [
            {"sessionId": "s1", "cwd": "/a", "pinned": true},
            {"sessionId": "s2", "cwd": "/a", "reactionId": "a1"},
            {"sessionId": "s3", "cwd": "/a", "pinned": null, "reactionId": ""}
        ]
    }))
    .unwrap();
    assert!(machine.can_pin_sessions);
    let told: Vec<(bool, Option<&str>)> = machine
        .sessions
        .iter()
        .map(|s| (s.pinned, s.reaction_id.as_deref()))
        .collect();
    assert_eq!(told, [(true, None), (false, Some("a1")), (false, None)]);
    let older: MachineInfo = serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).unwrap();
    assert!(!older.can_pin_sessions);
}

#[test]
fn permission_answer_carries_answers_a_mode_or_a_message() {
    let answer = |decision, answers, mode, message| ClientToHub::PermissionAnswer {
        request_id: "r1".into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        permission_id: "p1".into(),
        decision,
        answers,
        mode,
        message,
    };
    let base = json!({"type":"permission.answer","requestId":"r1","machine":"m1","sessionId":"s1","permissionId":"p1"});
    let with = |extra: Value| {
        let mut all = base.clone();
        all.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        all
    };
    assert_eq!(
        sent(&answer(
            PermissionDecision::Allow,
            Some(vec![
                QuestionAnswer {
                    picked: vec![0, 2],
                    text: None,
                },
                QuestionAnswer {
                    picked: vec![],
                    text: Some("other".into()),
                },
            ]),
            None,
            None,
        )),
        with(json!({"decision":"allow","answers":[{"picked":[0,2]},{"picked":[],"text":"other"}]}))
    );
    assert_eq!(
        sent(&answer(PermissionDecision::Allow, None, Some(PlanMode::Auto), None)),
        with(json!({"decision":"allow","mode":"auto"}))
    );
    assert_eq!(
        sent(&answer(PermissionDecision::Allow, None, Some(PlanMode::Default), None)),
        with(json!({"decision":"allow","mode":"default"}))
    );
    assert_eq!(
        sent(&answer(
            PermissionDecision::Deny,
            None,
            None,
            Some("split step 2".into())
        )),
        with(json!({"decision":"deny","message":"split step 2"}))
    );
    assert_eq!(
        sent(&answer(PermissionDecision::Deny, None, None, None)),
        with(json!({"decision":"deny"}))
    );
}

#[test]
fn reads_the_warning_of_a_result_and_a_blank_or_null_one_as_none() {
    let result = |json: &str| match read(&format!(
        r#"{{"type":"command.result","requestId":"r1","machine":"m1","result":{json}}}"#
    )) {
        HubToClient::CommandResult { result, .. } => result,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        result(r#"{"ok":true,"sessionId":"s1","warning":"the model could not be switched"}"#),
        CommandResult {
            ok: true,
            session_id: Some("s1".into()),
            warning: Some("the model could not be switched".into()),
            ..CommandResult::default()
        }
    );
    for none in [
        r#"{"ok":true}"#,
        r#"{"ok":true,"warning":null}"#,
        r#"{"ok":true,"warning":"  "}"#,
    ] {
        assert_eq!(result(none).warning, None, "{none}");
    }
}

fn tool_use(json: &str) -> TranscriptBlock {
    serde_json::from_str(json).unwrap()
}

fn sent_of(block: TranscriptBlock) -> Option<SentFiles> {
    match block {
        TranscriptBlock::ToolUse { sent, .. } => sent.map(|files| *files),
        other => panic!("{other:?}"),
    }
}

#[test]
fn reads_the_files_a_send_user_file_call_sent() {
    let sent = sent_of(tool_use(
        r#"{"type":"tool_use","id":"t1","name":"SendUserFile","input":"{}","sent":{
          "files":[{"path":"/a/shot.png","kind":"image"},{"path":"/a/demo.mp4","kind":"video"},
                   {"path":"/a/notes.txt","kind":"file"},{"path":"/a/x.bin","kind":"hologram"},{"path":"rel"}],
          "caption":"見てください","attach":true}}"#,
    ));
    assert_eq!(
        sent,
        Some(SentFiles {
            files: vec![
                SentFile {
                    path: "/a/shot.png".into(),
                    kind: SentFileKind::Image
                },
                SentFile {
                    path: "/a/demo.mp4".into(),
                    kind: SentFileKind::Video
                },
                SentFile {
                    path: "/a/notes.txt".into(),
                    kind: SentFileKind::File
                },
                // A kind a newer gasho-daemon gives, and none, are files.
                SentFile {
                    path: "/a/x.bin".into(),
                    kind: SentFileKind::File
                },
                SentFile {
                    path: "rel".into(),
                    kind: SentFileKind::File
                },
            ],
            caption: Some("見てください".into()),
            attach: true,
        })
    );
}

#[test]
fn reads_sent_files_without_caption_and_attach() {
    let sent = sent_of(tool_use(
        r#"{"type":"tool_use","name":"SendUserFile","sent":{"files":[{"path":"/a.png","kind":"image"}]}}"#,
    ))
    .unwrap();
    assert_eq!((sent.caption, sent.attach, sent.files.len()), (None, false, 1));
    let empty = sent_of(tool_use(r#"{"type":"tool_use","name":"SendUserFile","sent":{}}"#)).unwrap();
    assert!(empty.files.is_empty());
}

// 4rtofl/Gasho.GPUI#695 (完了の条件 1 and 8): gasho-daemon lists an ICO, a TIFF and a HEIC as files, which only Gasho
// Canary shows as images.
#[test]
fn a_file_claude_sent_is_an_image_by_its_kind_or_in_gasho_canary_by_its_extension() {
    let image = |path: &str, kind| {
        SentFile {
            path: path.into(),
            kind,
        }
        .is_image()
    };
    assert!(image("/a/shot.png", SentFileKind::Image));
    assert!(!image("/a/demo.mp4", SentFileKind::Video));
    for path in ["/a/b.ICO", "/a/c.tif", "/a/d.TIFF", "/a/e.heic", "/a/f.HEIF"] {
        assert_eq!(image(path, SentFileKind::File), cfg!(feature = "canary"), "{path}");
    }
    assert!(!image("/a/notes.txt", SentFileKind::File));
    assert!(!image("/a/d.tiff/notes", SentFileKind::File));
}

// An older gasho-daemon does not say, and a call that sent nothing may say null.
#[test]
fn reads_a_tool_use_without_sent_or_with_null() {
    for json in [
        r#"{"type":"tool_use","id":"t1","name":"Bash","input":"{}","summary":"ls"}"#,
        r#"{"type":"tool_use","id":"t1","name":"Bash","input":"{}","summary":"ls","sent":null}"#,
    ] {
        assert_eq!(
            tool_use(json),
            TranscriptBlock::ToolUse {
                id: Some("t1".into()),
                name: "Bash".into(),
                input: "{}".into(),
                summary: Some("ls".into()),
                sent: None,
            },
            "{json}"
        );
    }
}

#[test]
fn reads_every_field_gasho_web_sends_of_a_session() {
    let session: SessionInfo = serde_json::from_value(json!({
        "sessionId": "s1", "cwd": "/r/app/src", "status": "idle", "rcMode": "none",
        "worktree": {"path": "/r/app", "repo": "/r/app", "branch": "main"},
        "github": {"owner": "4rtofl", "name": "Gasho.GPUI", "url": "https://github.com/4rtofl/Gasho.GPUI"},
        "prLinks": [{"number": 30, "url": "https://github.com/4rtofl/Gasho.GPUI/pull/30", "repository": "4rtofl/Gasho.GPUI"}],
        "model": "Opus 5.5", "effort": "high", "ultracode": true, "fast": true, "plan": true, "orchestration": true,
        "simplify": true, "costUSD": 0.42,
        "tokens": {"input": 1, "output": 2, "cacheWrite": 3, "cacheRead": 4},
        "context": {"used": 64000, "size": 200000, "percent": 32, "at": 1700000000000.0},
        "limits": {"fiveHour": {"percent": 28, "resetsAt": 1700000100000.0}, "at": 1700000000000.0},
        "background": [{"id": "b1", "kind": "shell", "title": "npm test", "command": "npm test", "startedAt": 5}],
        "awaiting": {"for": "CI の終わり", "then": "結果を伝える", "at": 1700000000000.0},
        "hibernation": "hibernated", "resumeError": "no claude",
        "launchedBy": {"sessionId": "p1", "cwd": "/r/app"},
        "previousSessionIds": ["s0"]
    }))
    .unwrap();
    let worktree = session.worktree.as_ref().unwrap();
    assert_eq!(
        (
            worktree.path.as_str(),
            worktree.repo.as_str(),
            worktree.branch.as_deref()
        ),
        ("/r/app", "/r/app", Some("main"))
    );
    assert_eq!(session.github.as_ref().unwrap().name, "Gasho.GPUI");
    assert_eq!(session.pr_links[0].number, 30);
    assert_eq!(session.pr_links[0].repository, "4rtofl/Gasho.GPUI");
    assert_eq!(session.model.as_deref(), Some("Opus 5.5"));
    assert_eq!(session.effort.as_deref(), Some("high"));
    assert!(session.ultracode);
    assert!(session.fast);
    assert!(session.plan);
    assert!(session.orchestration);
    assert!(session.simplify);
    assert_eq!(session.cost_usd, Some(0.42));
    let tokens = session.tokens.as_ref().unwrap();
    assert_eq!(
        (tokens.input, tokens.output, tokens.cache_write, tokens.cache_read),
        (1, 2, 3, 4)
    );
    let context = session.context.as_ref().unwrap();
    assert_eq!((context.used, context.size, context.percent), (64000, 200000, 32.));
    let limits = session.limits.as_ref().unwrap();
    assert_eq!(limits.five_hour.as_ref().unwrap().percent, 28.);
    assert!(limits.seven_day.is_none());
    assert_eq!(session.background[0].command.as_deref(), Some("npm test"));
    assert_eq!(
        session.awaiting,
        Some(SessionAwaiting {
            waits_for: "CI の終わり".into(),
            then: "結果を伝える".into(),
            at: 1700000000000.0,
        })
    );
    assert_eq!(session.hibernation.as_deref(), Some("hibernated"));
    assert_eq!(session.resume_error.as_deref(), Some("no claude"));
    assert_eq!(session.launched_by.as_ref().unwrap().cwd, "/r/app");
    assert_eq!(session.previous_session_ids, ["s0"]);
}

#[test]
fn a_session_from_an_older_daemon_omits_or_nulls_the_new_fields() {
    let absent: SessionInfo = serde_json::from_str(r#"{"sessionId":"s1","cwd":"/a"}"#).unwrap();
    let null: SessionInfo = serde_json::from_value(json!({
        "sessionId": "s1", "cwd": "/a", "worktree": null, "github": null, "prLinks": null, "model": null,
        "effort": null, "ultracode": null, "fast": null, "plan": null, "orchestration": null, "simplify": null,
        "costUSD": null, "tokens": null, "context": null, "limits": null,
        "background": null, "awaiting": null, "hibernation": null, "resumeError": null, "launchedBy": null,
        "previousSessionIds": null
    }))
    .unwrap();
    for session in [absent, null] {
        assert_eq!(
            session,
            SessionInfo {
                session_id: "s1".into(),
                cwd: "/a".into(),
                ..SessionInfo::default()
            }
        );
    }
}

#[test]
fn reads_every_field_gasho_web_sends_of_a_machine_and_tolerates_an_older_hub() {
    let full: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "lastSeen": 1700000000000.0, "daemonVersion": "0.9.0",
        "repos": [{"path": "/r/app", "github": {"owner": "o", "name": "app", "url": ""},
                   "worktrees": [{"path": "/r/app", "branch": "main"}, {"path": "/r/app-wt"}], "error": null}],
        "worktreeNames": {"/r/app": "本体"},
        "models": [{"id": "opus", "name": "Opus 5.5"}],
        "features": ["model", "effort", "files"],
        "canEnd": true, "canRemoveWorktree": true, "canListSkills": true, "canReadUsage": true
    }))
    .unwrap();
    assert_eq!(full.daemon_version.as_deref(), Some("0.9.0"));
    assert_eq!(full.last_seen, Some(1_700_000_000_000.0));
    let repos = full.repos.as_deref().expect("its repositories");
    assert_eq!(repos[0].worktrees[1].branch, None);
    assert_eq!(repos[0].github.as_ref().unwrap().name, "app");
    assert_eq!(full.worktree_names["/r/app"], "本体");
    assert_eq!(full.models[0].name, "Opus 5.5");
    assert_eq!(full.features, ["model", "effort", "files"]);
    assert!(full.can_end && full.can_remove_worktree && full.can_list_skills && full.can_read_usage);

    let null: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true, "lastSeen": null, "daemonVersion": null, "repos": null,
        "worktreeNames": null, "models": null, "features": null, "canEnd": null, "canRemoveWorktree": null,
        "canListSkills": null, "canReadUsage": null
    }))
    .unwrap();
    let absent: MachineInfo = serde_json::from_str(r#"{"id":"m1","name":"desk","connected":true}"#).unwrap();
    assert_eq!(null, machine("m1", "desk"));
    assert_eq!(absent, machine("m1", "desk"));
    // gasho-web's `repos === undefined`: an older gasho-daemon tells no repositories, which is not none registered.
    assert_eq!(absent.repos, None);
    let none: MachineInfo =
        serde_json::from_value(json!({"id": "m1", "name": "desk", "connected": true, "repos": []})).unwrap();
    assert_eq!(none.repos, Some(vec![]));
}

#[test]
fn reads_what_a_snapshot_tells_besides_the_machines() {
    let message = read(
        r#"{"type":"snapshot","machines":[],"heartbeat":true,
        "notifications":[{"id":"n1","machine":"m1","sessionId":"s1","at":5,"kind":"done","title":"終わりました","read":false}],
        "events":[{"machine":"m1","sessionId":"s1","event":"Stop","at":4,"cwd":"/a","automatic":true}],
        "operations":[{"machine":"m1","sessionId":"s1","event":"Gasho:launch","at":3}],
        "memory":{"m1":{"total":32000000000,"used":17000000000}},
        "usage":{"m1":{"usage":{"at":1,"available":true,"fiveHour":{"percent":28},"models":[{"name":"Fable","percent":3,"resetsAt":9}]},"reading":false}},
        "server":{"version":"1.4.0","update":{"canUpdate":false},"defaultAgent":"claude"},
        "latest":{"daemon":"0.9.1","hub":"1.4.1","checking":false}}"#,
    );
    let HubToClient::Snapshot {
        heartbeat,
        notifications,
        events,
        operations,
        memory,
        usage,
        server,
        latest,
        ..
    } = &message
    else {
        panic!("{message:?}");
    };
    assert!(heartbeat);
    assert_eq!(notifications[0].title, "終わりました");
    assert!(!notifications[0].read);
    assert!(events[0].automatic);
    assert_eq!(events[0].cwd.as_deref(), Some("/a"));
    assert_eq!(operations[0].event, "Gasho:launch");
    assert_eq!(memory["m1"].used, 17e9);
    let plan = usage["m1"].usage.as_ref().unwrap();
    assert_eq!(plan.five_hour.as_ref().unwrap().resets_at, None);
    assert_eq!(plan.models[0].name, "Fable");
    let server = server.as_ref().unwrap();
    assert_eq!(server.version, "1.4.0");
    assert_eq!(server.default_agent.as_deref(), Some("claude"));
    assert_eq!(latest.as_ref().unwrap().hub.as_deref(), Some("1.4.1"));

    let mut machines = Machines::default();
    machines.apply(message);
    assert_eq!(machines.unread(), 1);
    assert_eq!(machines.memory["m1"].total, 32e9);
    assert!(machines.usage.contains_key("m1"));
    assert_eq!(machines.server.as_ref().unwrap().version, "1.4.0");

    let nulls = read(
        r#"{"type":"snapshot","machines":[],"notifications":null,"events":null,"operations":null,"memory":null,
        "usage":null,"server":null,"latest":null}"#,
    );
    assert_eq!(nulls, snapshot(vec![]));
}

#[test]
fn reads_the_failure_of_gasho_hub_to_write_its_database_and_an_older_hub_without_it() {
    let message = read(
        r#"{"type":"snapshot","machines":[],"server":{"version":"1.13.0","dbWriteFailed":{"since":1000,"at":2000,
        "error":"disk I/O error","aFutureField":true}}}"#,
    );
    let mut machines = Machines::default();
    machines.apply(message);
    let failed = machines.server.as_ref().unwrap().db_write_failed.as_ref().unwrap();
    assert_eq!(
        (failed.since, failed.at, failed.error.as_str()),
        (1000., 2000., "disk I/O error")
    );
    // It writes again: the server message no longer tells it.
    machines.apply(read(r#"{"type":"server","server":{"version":"1.13.0"}}"#));
    assert_eq!(machines.server.as_ref().unwrap().db_write_failed, None);
    // Fields missing in it: still read.
    machines.apply(read(
        r#"{"type":"server","server":{"version":"1.13.0","dbWriteFailed":{}}}"#,
    ));
    assert!(machines.server.as_ref().unwrap().db_write_failed.is_some());
}

#[test]
fn reads_the_messages_that_change_what_a_snapshot_told() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine("m1", "desk")]));
    for json in [
        r#"{"type":"machine.memory","machine":"m1","memory":{"total":8,"used":2}}"#,
        r#"{"type":"machine.usage","machine":"m1","usage":{"error":"no login"}}"#,
        r#"{"type":"notification","notification":{"id":"n1","machine":"m1","sessionId":"s1","at":1,"kind":"permission","title":"a","read":false}}"#,
        r#"{"type":"notification","notification":{"id":"n2","machine":"m1","sessionId":"s1","at":2,"kind":"done","title":"b","read":false}}"#,
        r#"{"type":"server","server":{"version":"2.0.0"}}"#,
        r#"{"type":"latest","latest":{"hub":"2.0.1"}}"#,
        r#"{"type":"event","event":{"machine":"m1","sessionId":"s1","event":"Stop","at":3}}"#,
    ] {
        machines.apply(read(json));
    }
    assert_eq!(machines.memory["m1"].used, 2.);
    assert_eq!(machines.usage["m1"].error.as_deref(), Some("no login"));
    assert_eq!(machines.unread(), 2);
    assert_eq!(machines.server.as_ref().unwrap().version, "2.0.0");
    assert_eq!(machines.latest.as_ref().unwrap().hub.as_deref(), Some("2.0.1"));

    machines.apply(read(r#"{"type":"notification.read","ids":["n1","unknown"]}"#));
    assert_eq!(machines.unread(), 1);
    // The same id again replaces it in place: it is neither listed twice nor moved to the top. (gasho-web puts what is
    // told on top without looking at the id, and would list it twice; gasho-hub gives each one an id of its own.)
    machines.apply(read(
        r#"{"type":"notification","notification":{"id":"n1","machine":"m1","sessionId":"s1","kind":"permission","title":"a2","read":true}}"#,
    ));
    let titles: Vec<&str> = machines.notifications.iter().map(|n| n.title.as_str()).collect();
    assert_eq!(titles, ["b", "a2"]);
    assert_eq!(machines.unread(), 1);

    machines.apply(read(r#"{"type":"machine.memory","machine":"m1"}"#));
    assert!(!machines.memory.contains_key("m1"));
    machines.apply(read(r#"{"type":"machine.usage","machine":"m1","usage":null}"#));
    assert!(!machines.usage.contains_key("m1"));

    machines.apply(read(
        r#"{"type":"machine.memory","machine":"m1","memory":{"total":8,"used":2}}"#,
    ));
    machines.apply(HubToClient::MachineRemoved { id: "m1".into() });
    assert!(machines.memory.is_empty() && machines.list.is_empty());
}

// 4rtofl/Gasho.Epic#1234 (4-1), as gasho-web's store: what is told comes on top of those the snapshot told, newest
// first, so that the home's stack shows it.
#[test]
fn a_notification_told_comes_before_those_there() {
    let mut machines = Machines::default();
    machines.apply(read(
        r#"{"type":"snapshot","machines":[],"notifications":[
            {"id":"n2","machine":"m1","sessionId":"s1","at":2,"kind":"done","title":"b","read":false},
            {"id":"n1","machine":"m1","sessionId":"s1","at":1,"kind":"done","title":"a","read":false}]}"#,
    ));
    for json in [
        r#"{"type":"notification","notification":{"id":"n3","machine":"m1","sessionId":"s1","at":3,"kind":"permission","title":"c","read":false}}"#,
        r#"{"type":"notification","notification":{"id":"n4","machine":"m1","sessionId":"s1","at":4,"kind":"done","title":"d","read":false}}"#,
    ] {
        machines.apply(read(json));
    }
    let listed: Vec<&str> = machines.home_notifications().map(|n| n.id.as_str()).collect();
    assert_eq!(listed, ["n4", "n3", "n2", "n1"]);
}

#[test]
fn keeps_the_notifications_of_the_latest_times() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![]));
    let told = |id: usize, at: f64| HubToClient::Notification {
        notification: gasho_gpui_core::state::GashoNotification {
            id: format!("n{id}"),
            at,
            ..Default::default()
        },
    };
    machines.apply(told(0, 5.));
    for id in 1..MAX_NOTIFICATIONS {
        machines.apply(told(id, 10. + id as f64));
    }
    assert_eq!(machines.notifications.len(), MAX_NOTIFICATIONS);
    // Told late, older than all those kept: it is the one that goes. Not as gasho-web's `slice(0, 200)`, which keeps
    // the ones told last. Both forget the same one, unless one with an older time comes late like this.
    machines.apply(told(MAX_NOTIFICATIONS, 1.));
    assert_eq!(machines.notifications.len(), MAX_NOTIFICATIONS);
    assert!(
        machines
            .notifications
            .iter()
            .all(|n| n.id != format!("n{MAX_NOTIFICATIONS}"))
    );
    machines.apply(told(MAX_NOTIFICATIONS + 1, 1000.));
    assert_eq!(machines.notifications.len(), MAX_NOTIFICATIONS);
    assert!(machines.notifications.iter().all(|n| n.id != "n0"));
    // One told again is not one more.
    machines.apply(told(1, 2000.));
    assert_eq!(machines.notifications.len(), MAX_NOTIFICATIONS);
    assert!(machines.notifications.iter().any(|n| n.id == "n1" && n.at == 2000.));
}

#[test]
fn gives_back_the_messages_not_of_the_machines() {
    let mut machines = Machines::default();
    for json in [
        r#"{"type":"snapshot","machines":[]}"#,
        r#"{"type":"machine","machine":{"id":"m1","name":"desk","connected":true}}"#,
    ] {
        assert_eq!(machines.apply(read(json)), None, "{json}");
    }
    for json in [
        r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[]}"#,
        r#"{"type":"command.result","machine":"m1","requestId":"r1","result":{"ok":true}}"#,
        r#"{"type":"pong"}"#,
    ] {
        let message = read(json);
        assert_eq!(machines.apply(message.clone()), Some(message), "{json}");
    }
}

#[test]
fn the_commands_of_the_session_screen_are_written_as_gasho_hub_reads_them() {
    assert_eq!(
        sent(&ClientToHub::SessionInput {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            text: "hi".into(),
            model: Some("opus".into()),
            effort: Some("xhigh".into()),
            ultracode: Some(true),
            fast: Some(false),
            plan: Some(true),
            goal: Some(true),
            orchestration: Some(false),
            simplify: Some(true),
            gassho_mode: Some(true),
            agent_model: None,
            agent_effort: None,
            files: Some(vec![gasho_gpui_core::state::InputFile {
                name: "a.txt".into(),
                data: "aGk=".into(),
            }]),
            via: Some("just-chat".into()),
        }),
        json!({"type":"session.input","requestId":"r1","machine":"m1","sessionId":"s1","text":"hi","model":"opus",
            "effort":"xhigh","ultracode":true,"fast":false,"plan":true,"goal":true,"orchestration":false,"simplify":true,"gasshoMode":true,"files":[{"name":"a.txt","data":"aGk="}],"via":"just-chat"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionFork {
            account: None,
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            name: None,
        }),
        json!({"type":"session.fork","requestId":"r2","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionFork {
            account: None,
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            name: Some("copy".into()),
        }),
        json!({"type":"session.fork","requestId":"r2","machine":"m1","sessionId":"s1","name":"copy"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionStopTask {
            request_id: "r3".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            task_id: Some("t1".into()),
        }),
        json!({"type":"session.stopTask","requestId":"r3","machine":"m1","sessionId":"s1","taskId":"t1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionStopTask {
            request_id: "r3".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            task_id: None,
        }),
        json!({"type":"session.stopTask","requestId":"r3","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionSkills {
            request_id: "r4".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        }),
        json!({"type":"session.skills","requestId":"r4","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionWake {
            request_id: "r5".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        }),
        json!({"type":"session.wake","requestId":"r5","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        sent(&ClientToHub::UsageGet {
            machine: "m1".into(),
            max_age_ms: 60_000,
            agent: None,
            account: None,
        }),
        json!({"type":"usage.get","machine":"m1","maxAgeMs":60000})
    );
    assert_eq!(
        sent(&ClientToHub::UsageGet {
            machine: "m1".into(),
            max_age_ms: 60_000,
            agent: Some("codex"),
            account: Some("a1".into()),
        }),
        json!({"type":"usage.get","machine":"m1","maxAgeMs":60000,"agent":"codex","account":"a1"})
    );
}

#[test]
fn reads_the_skills_of_a_command_result() {
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":true,
        "skills":[{"name":"impl-review","description":"Review"},{"name":"anthropic-skills:pdf"}]}}"#,
    ) else {
        panic!()
    };
    assert_eq!(
        result.skills,
        Some(vec![
            SkillInfo {
                name: "impl-review".into(),
                description: Some("Review".into()),
            },
            SkillInfo {
                name: "anthropic-skills:pdf".into(),
                description: None,
            },
        ])
    );
    let HubToClient::CommandResult { result, .. } =
        read(r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":true}}"#)
    else {
        panic!()
    };
    assert_eq!(result.skills, None);
}

#[test]
fn reads_sidechain_and_compaction_entries() {
    let HubToClient::TranscriptAppend { entries, .. } = read(
        r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[
          {"uuid":"u1","role":"assistant","blocks":[],"isSidechain":true},
          {"uuid":"u2","role":"system","blocks":[],"compaction":"mark"},
          {"uuid":"u3","role":"user","blocks":[{"type":"text","text":"sum"}],"compaction":"summary","isSidechain":null},
          {"uuid":"u4","role":"user","blocks":[]}]}"#,
    ) else {
        panic!()
    };
    let read: Vec<(bool, Option<&str>)> = entries
        .iter()
        .map(|e| (e.is_sidechain, e.compaction.as_deref()))
        .collect();
    assert_eq!(
        read,
        [
            (true, None),
            (false, Some("mark")),
            (false, Some("summary")),
            (false, None)
        ]
    );
}

#[test]
fn the_commands_of_the_dialogs_are_written_as_the_protocol_has_them() {
    let written = |command: ClientToHub| serde_json::to_value(command).unwrap();
    assert_eq!(
        written(ClientToHub::FolderCreate {
            request_id: "r1".into(),
            machine: "m1".into(),
            parent: "/home/a".into(),
            name: "work".into(),
        }),
        json!({"type":"folder.create","requestId":"r1","machine":"m1","parent":"/home/a","name":"work"})
    );
    assert_eq!(
        written(ClientToHub::RepoClone {
            request_id: "r2".into(),
            machine: "m1".into(),
            parent: "/home/a".into(),
            repo: "owner/web".into(),
            name: None,
        }),
        json!({"type":"repo.clone","requestId":"r2","machine":"m1","parent":"/home/a","repo":"owner/web"})
    );
    assert_eq!(
        written(ClientToHub::RepoClone {
            request_id: "r2".into(),
            machine: "m1".into(),
            parent: "/home/a".into(),
            repo: "owner/web".into(),
            name: Some("site".into()),
        })["name"],
        json!("site")
    );
    assert_eq!(
        written(ClientToHub::RepoRegister {
            request_id: "r3".into(),
            machine: "m1".into(),
            path: "/home/a/web".into(),
        }),
        json!({"type":"repo.register","requestId":"r3","machine":"m1","path":"/home/a/web"})
    );
    assert_eq!(
        written(ClientToHub::RepoUnregister {
            request_id: "r4".into(),
            machine: "m1".into(),
            path: "/home/a/web".into(),
        }),
        json!({"type":"repo.unregister","requestId":"r4","machine":"m1","path":"/home/a/web"})
    );
    // Without a name, the name is taken away.
    assert_eq!(
        written(ClientToHub::WorktreeName {
            request_id: "r5".into(),
            machine: "m1".into(),
            path: "/home/a/web-x".into(),
            name: None,
        }),
        json!({"type":"worktree.name","requestId":"r5","machine":"m1","path":"/home/a/web-x"})
    );
    assert_eq!(
        written(ClientToHub::WorktreeRemove {
            request_id: "r6".into(),
            machine: "m1".into(),
            path: "/home/a/web-x".into(),
            branch: None,
            force: None,
            pushed: None,
        }),
        json!({"type":"worktree.remove","requestId":"r6","machine":"m1","path":"/home/a/web-x"})
    );
    assert_eq!(
        written(ClientToHub::WorktreeRemove {
            request_id: "r7".into(),
            machine: "m1".into(),
            path: "/home/a/web-x".into(),
            branch: Some("feat/x".into()),
            force: Some(true),
            pushed: Some(vec!["abc".into()]),
        }),
        json!({"type":"worktree.remove","requestId":"r7","machine":"m1","path":"/home/a/web-x","branch":"feat/x",
            "force":true,"pushed":["abc"]})
    );
    assert_eq!(
        written(ClientToHub::SessionEnd {
            request_id: "r8".into(),
            machine: "m1".into(),
            session_ids: vec!["s1".into(), "s2".into()],
        }),
        json!({"type":"session.end","requestId":"r8","machine":"m1","sessionIds":["s1","s2"]})
    );
    assert_eq!(
        written(ClientToHub::NotificationRead { ids: vec!["n1".into()] }),
        json!({"type":"notification.read","ids":["n1"]})
    );
    assert_eq!(written(ClientToHub::TokenDaysGet), json!({"type":"token.days.get"}));
}

#[test]
fn reads_the_results_of_folders_worktrees_and_ended_sessions() {
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":false,"error":"changes",
        "ended":["s1"],"changes":{"uncommitted":2,"unpushed":1}}}"#,
    ) else {
        panic!()
    };
    assert_eq!(result.ended, vec!["s1"]);
    assert_eq!(
        result.changes,
        Some(WorktreeChanges {
            uncommitted: 2,
            unpushed: 1,
        })
    );
    let HubToClient::CommandResult { result, .. } = read(
        r#"{"type":"command.result","requestId":"r2","machine":"m1","result":{"ok":true,"path":"/home/a/web",
        "ended":null}}"#,
    ) else {
        panic!()
    };
    assert_eq!(result.path.as_deref(), Some("/home/a/web"));
    assert!(result.ended.is_empty() && result.changes.is_none());
    assert_eq!(
        read(r#"{"type":"server.result","requestId":"r3","result":{"ok":true}}"#),
        HubToClient::ServerResult {
            request_id: "r3".into(),
            result: CommandResult {
                ok: true,
                ..CommandResult::default()
            },
        }
    );
}

#[test]
fn keeps_the_token_days_and_puts_the_changed_ones_in() {
    let mut machines = Machines::default();
    // The changed days alone are not the year: they wait for it.
    machines.apply(read(
        r#"{"type":"token.days.update","machine":"m1","days":[["2026-12-08",5]]}"#,
    ));
    assert_eq!(machines.token_days, None);
    machines.apply(read(
        r#"{"type":"token.days","days":{"m1":[["2026-12-07",10],["2026-12-08",20]]},"reported":false}"#,
    ));
    assert!(!machines.token_days_reported);
    machines.apply(read(
        r#"{"type":"token.days.update","machine":"m1","days":[["2026-12-09",7],["2026-12-08",25]]}"#,
    ));
    machines.apply(read(
        r#"{"type":"token.days.update","machine":"m2","days":[["2026-12-01",3]]}"#,
    ));
    let days = machines.token_days.as_ref().unwrap();
    assert_eq!(
        days["m1"],
        vec![
            TokenDay("2026-12-07".into(), 10),
            TokenDay("2026-12-08".into(), 25),
            TokenDay("2026-12-09".into(), 7),
        ]
    );
    assert_eq!(days["m2"], vec![TokenDay("2026-12-01".into(), 3)]);
    assert!(machines.token_days_reported);
    // A day before those kept goes before them.
    machines.apply(read(
        r#"{"type":"token.days.update","machine":"m1","days":[["2026-12-06",2]]}"#,
    ));
    assert_eq!(
        machines.token_days.as_ref().unwrap()["m1"][..2],
        [TokenDay("2026-12-06".into(), 2), TokenDay("2026-12-07".into(), 10)]
    );
    machines.apply(read(r#"{"type":"machine.removed","id":"m2"}"#));
    assert!(!machines.token_days.as_ref().unwrap().contains_key("m2"));
    // The year told again says anew whether a working server has told its days.
    machines.apply(read(r#"{"type":"token.days","days":{},"reported":false}"#));
    assert!(!machines.token_days_reported);
    machines.apply(read(r#"{"type":"token.days","days":{},"reported":true}"#));
    assert!(machines.token_days_reported);
}

#[test]
fn keeps_the_operations_of_the_snapshot_and_the_events_named_gasho() {
    let mut machines = Machines::default();
    machines.apply(read(
        r#"{"type":"snapshot","machines":[],"operations":[{"machine":"m1","sessionId":"s1",
        "event":"Gasho:session.input","at":1}]}"#,
    ));
    machines.apply(read(
        r#"{"type":"event","event":{"machine":"m1","sessionId":"s1","event":"Stop","at":2}}"#,
    ));
    machines.apply(read(
        r#"{"type":"event","event":{"machine":"m1","sessionId":"s1","event":"Gasho:session.rename","at":3}}"#,
    ));
    let events: Vec<&str> = machines.operations.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(events, ["Gasho:session.input", "Gasho:session.rename"]);
    // An older gasho-hub tells them among its events.
    machines.apply(read(
        r#"{"type":"snapshot","machines":[],"events":[{"machine":"m1","sessionId":"s1","event":"Stop","at":1},
        {"machine":"m1","sessionId":"","event":"Gasho:folder.create","at":2}]}"#,
    ));
    let events: Vec<&str> = machines.operations.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(events, ["Gasho:folder.create"]);
}

#[test]
fn a_snapshot_keeps_the_latest_events_and_takes_the_operations_from_all_it_tells() {
    let event = |name: &str, at: usize| json!({"machine":"m1","sessionId":"s1","event":name,"at":at});
    // An older gasho-hub: an operation among more events than are kept, before the ones kept.
    let events: Vec<Value> = std::iter::once(event("Gasho:session.input", 0))
        .chain((1..=MAX_EVENTS).map(|at| event("Stop", at)))
        .collect();
    let mut machines = Machines::default();
    machines.apply(serde_json::from_value(json!({"type":"snapshot","machines":[],"events":events})).unwrap());
    let times: Vec<f64> = machines.events.iter().map(|e| e.at).collect();
    assert_eq!(times, (1..=MAX_EVENTS).map(|at| at as f64).collect::<Vec<_>>());
    let operations: Vec<&str> = machines.operations.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(operations, ["Gasho:session.input"]);
}

#[test]
fn reads_the_tokens_of_each_hour() {
    let HubToClient::Machine { machine } = read(
        r#"{"type":"machine","machine":{"id":"m1","name":"desk","connected":true,"sessions":[{"sessionId":"s1",
        "cwd":"/a","tokenHours":[[1700000000000,{"input":1,"output":2,"cacheWrite":3,"cacheRead":4}]]}]}}"#,
    ) else {
        panic!()
    };
    let (hour, usage) = &machine.sessions[0].token_hours[0];
    assert_eq!(*hour, 1_700_000_000_000.0);
    assert_eq!(
        (usage.input, usage.output, usage.cache_write, usage.cache_read),
        (1, 2, 3, 4)
    );
}

#[test]
fn writes_dock_requests_with_protocol_field_names() {
    let requests = [
        (
            ClientToHub::GitGraphGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                repo: None,
            },
            json!({"type":"git.graph.get","machine":"m1","sessionId":"s1"}),
        ),
        (
            ClientToHub::GitGraphGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                repo: Some("nested/repo".into()),
            },
            json!({"type":"git.graph.get","machine":"m1","sessionId":"s1","repo":"nested/repo"}),
        ),
        (
            ClientToHub::DirGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "".into(),
            },
            json!({"type":"dir.get","machine":"m1","sessionId":"s1","path":""}),
        ),
        (
            ClientToHub::FileGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "src/main.rs".into(),
                encoding: None,
            },
            json!({"type":"file.get","machine":"m1","sessionId":"s1","path":"src/main.rs"}),
        ),
        (
            ClientToHub::FileGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "a.csv".into(),
                encoding: Some("Shift_JIS".into()),
            },
            json!({"type":"file.get","machine":"m1","sessionId":"s1","path":"a.csv","encoding":"Shift_JIS"}),
        ),
        (
            ClientToHub::FileWrite {
                request_id: "r1".into(),
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "src/main.rs".into(),
                content: "hello\r\n".into(),
                base_hash: Some("old".into()),
                create: None,
            },
            json!({"type":"file.write","requestId":"r1","machine":"m1","sessionId":"s1","path":"src/main.rs",
                "content":"hello\r\n","baseHash":"old"}),
        ),
        (
            ClientToHub::FileWrite {
                request_id: "r2".into(),
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "README.md".into(),
                content: "".into(),
                base_hash: None,
                create: Some(true),
            },
            json!({"type":"file.write","requestId":"r2","machine":"m1","sessionId":"s1","path":"README.md",
                "content":"","create":true}),
        ),
    ];
    for (request, expected) in requests {
        assert_eq!(serde_json::to_value(request).unwrap(), expected);
    }
}

#[test]
fn reads_dock_data_and_optional_fields() {
    let HubToClient::GitGraph {
        repo,
        graph: Some(graph),
        error: None,
        ..
    } = read(
        r#"{"type":"git.graph","machine":"m1","sessionId":"s1","repo":"app","graph":{
          "root":"/work/app","headHash":"abcd","branches":[{"name":"main","remote":false,"hash":"abcd",
          "upstream":"origin/main","ahead":2,"behind":1,"upstreamGone":true},{"name":"origin/main","remote":true,"hash":"efgh"}],
          "commits":[{"hash":"abcd","parents":["efgh"],"subject":"change","author":"A","at":1000,
          "refs":[{"name":"main","kind":"local"}]}],"truncated":true,"changes":{"staged":1,"unstaged":2,"untracked":3},
          "github":{"owner":"org","name":"app","url":"https://github.com/org/app"}}}"#,
    )
    else {
        panic!("expected graph");
    };
    assert_eq!(repo.as_deref(), Some("app"));
    assert!(graph.head.is_none());
    assert_eq!(graph.head_hash.as_deref(), Some("abcd"));
    assert!(graph.truncated);
    assert_eq!(graph.changes.unwrap().untracked, 3);
    assert_eq!(graph.github.unwrap().name, "app");
    assert!(graph.branches[0].upstream_gone);
    assert_eq!(graph.branches[0].ahead, Some(2));
    assert!(!graph.branches[1].upstream_gone);
    assert_eq!(graph.commits[0].refs[0].kind, "local");

    let HubToClient::Dir { dir: Some(dir), .. } = read(
        r#"{"type":"dir","machine":"m1","sessionId":"s1","path":"","dir":{"path":"","truncated":false,
        "entries":[{"name":"src","kind":"dir"},{"name":"README.md","kind":"file","size":12,"mtime":1000,"link":true,"outside":true}]}}"#,
    ) else {
        panic!("expected directory");
    };
    assert_eq!(dir.entries[0].size, None);
    assert!(!dir.entries[0].link);
    assert_eq!(dir.entries[1].size, Some(12));
    assert!(dir.entries[1].link && dir.entries[1].outside);

    let HubToClient::File { file: Some(image), .. } = read(
        r#"{"type":"file","machine":"m1","sessionId":"s1","path":"photo.png","file":{"path":"photo.png","mtime":1000,
        "size":12,"image":{"mime":"image/png","data":"aW1hZ2U="},"writable":false}}"#,
    ) else {
        panic!("expected file");
    };
    assert_eq!(image.image.unwrap().mime, "image/png");
    assert!(!image.writable && !image.binary && !image.too_large);

    assert!(matches!(
        read(r#"{"type":"file","machine":"m1","sessionId":"s1","path":"gone","error":"missing"}"#),
        HubToClient::File { file: None, error: Some(error), .. } if error == "missing"
    ));
    let session: SessionInfo =
        serde_json::from_str(r#"{"sessionId":"s1","cwd":"/work","repos":[{"path":"app","branch":"main"}]}"#).unwrap();
    assert_eq!(session.repos[0].path, "app");
    assert_eq!(session.repos[0].branch.as_deref(), Some("main"));
}

#[test]
fn reads_write_stamps_and_conflicts_alongside_older_success_replies() {
    let written: CommandResult =
        serde_json::from_value(json!({"ok":true,"written":{"hash":"new","size":6,"mtime":1001}})).unwrap();
    let stamp = written.written.unwrap();
    assert_eq!((stamp.hash.as_str(), stamp.size, stamp.mtime), ("new", 6, 1001.));
    assert!(!written.conflict);
    let conflict: CommandResult = serde_json::from_value(json!({"ok":false,"conflict":true})).unwrap();
    assert!(conflict.conflict && conflict.written.is_none());
    let legacy: CommandResult = serde_json::from_value(json!({"ok":true})).unwrap();
    assert!(!legacy.conflict && legacy.written.is_none());
}

fn machine_with_agents(agents: Value) -> MachineInfo {
    serde_json::from_value(json!({"id":"m1","name":"desk","connected":true,"agents":agents})).unwrap()
}

#[test]
fn a_session_without_an_agent_is_claude_codes() {
    let mut s = session("/a");
    assert_eq!(s.agent(), "claude");
    s.agent = Some("codex".into());
    assert_eq!(s.agent(), "codex");
    assert_eq!(agent_of(Some("")), "claude");
    assert_eq!(agent_speaker("claude"), "Claude");
    assert_eq!(agent_speaker("codex"), "Codex");
}

#[test]
fn what_a_session_can_do_follows_its_agents_operations() {
    let machine = machine_with_agents(json!({
        "claude": {"status":"available","canLaunch":true,"operations":["model","effort","ultracode","fast","files","fork","background","skills","shell"]},
        "codex": {"status":"available","canLaunch":true,"operations":["files","fork"]},
    }));
    assert!(machine.can_do("claude", "ultracode"));
    assert!(machine.can_do("claude", "fast") && !machine.can_do("codex", "fast"));
    assert!(machine.can_do("codex", "fork") && machine.can_do("codex", "files"));
    assert!(!machine.can_do("codex", "shell") && !machine.can_do("codex", "skills"));
    assert!(!machine.can_do("codex", "model"));
}

#[test]
fn a_gasho_daemon_that_lists_no_operations_runs_only_claude_code() {
    for machine in [
        machine_with_agents(Value::Null),
        machine_with_agents(json!({"codex": {"status":"available","canLaunch":true}})),
    ] {
        assert!(machine.can_do("claude", "shell") && machine.can_do("claude", "fork"));
        assert!(!machine.can_do("codex", "files") && !machine.can_do("codex", "fork"));
    }
}

#[test]
fn an_agent_is_offered_when_installed_and_launchable_and_usable_when_logged_in() {
    let machine = machine_with_agents(json!({
        "codex": {"status":"loginRequired","canLaunch":true},
        "other": {"status":"available"},
    }));
    assert!(machine.offers("claude") && machine.usable("claude"));
    assert!(machine.offers("codex") && !machine.usable("codex"));
    assert!(!machine.offers("other") && !machine.usable("other"));
    assert!(!machine_with_agents(Value::Null).offers("codex"));
}

#[test]
fn sessions_show_their_agent_once_codex_can_be_used_somewhere() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with_agents(Value::Null)]));
    assert!(!machines.shows_agents());
    machines.apply(snapshot(vec![machine_with_agents(
        json!({"codex": {"status":"loginRequired","canLaunch":true}}),
    )]));
    assert!(!machines.shows_agents());
    machines.apply(snapshot(vec![machine_with_agents(
        json!({"codex": {"status":"available","canLaunch":true}}),
    )]));
    assert!(machines.shows_agents());
}

#[test]
fn sessions_show_their_agent_once_antigravity_can_be_used_somewhere() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with_agents(
        json!({"antigravity": {"status":"loginRequired","canLaunch":true}}),
    )]));
    assert!(!machines.shows_agents());
    machines.apply(snapshot(vec![machine_with_agents(
        json!({"antigravity": {"status":"available","canLaunch":true}}),
    )]));
    assert!(machines.shows_agents());
    let mut s = session("/a");
    s.agent = Some("antigravity".into());
    assert_eq!(s.agent(), "antigravity");
    assert_eq!(agent_speaker("antigravity"), "Antigravity");
}

// Qwen Code (4rtofl/Gasho.Epic#793): Gasho does not show it (4rtofl/Gasho.Epic#826), though gasho-daemon tells of it.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_shows_no_qwen_code() {
    assert_eq!(OTHER_AGENTS, ["codex", "antigravity"]);
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with_agents(
        json!({"qwen": {"status":"available","canLaunch":true}}),
    )]));
    assert!(!machines.shows_agents());
    let machine = daemon_with_agents(
        "1.24.0",
        json!({"qwen": {"status":"loginRequired","canLaunch":true,"version":"0.18.0"}}),
    );
    assert!(!machine.offers("qwen"));
    assert!(
        !machine
            .agent_states(None)
            .iter()
            .any(|l| l.agent.starts_with("Qwen Code")),
        "{:?}",
        machine.agent_states(None)
    );
}

// Qwen Code (4rtofl/Gasho.Epic#793), Gasho Canary's (qwen-code): offered after Antigravity, and named as gasho-web's
// `lib/agents.ts` does.
#[cfg(feature = "canary")]
#[test]
fn qwen_code_is_offered_and_named_as_gasho_web_does() {
    assert_eq!(OTHER_AGENTS, ["codex", "antigravity", "qwen"]);
    assert_eq!(
        (agent_name("qwen"), agent_speaker("qwen"), agent_login_command("qwen")),
        ("Qwen Code", "Qwen", Some("qwen"))
    );
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with_agents(
        json!({"qwen": {"status":"available","canLaunch":true}}),
    )]));
    assert!(machines.shows_agents());
    let mut s = session("/a");
    s.agent = Some("qwen".into());
    assert_eq!(s.agent(), "qwen");
    let machine = daemon_with_agents(
        "1.24.0",
        json!({"qwen": {"status":"loginRequired","canLaunch":true,"version":"0.18.0"}}),
    );
    assert_eq!(
        machine.agent_states(None),
        vec![line("Qwen Code 0.18.0", "ログインしていません", Some("qwen"))]
    );
}

fn daemon_with_agents(daemon: &str, agents: Value) -> MachineInfo {
    serde_json::from_value(json!({"id":"m1","name":"desk","connected":true,"daemonVersion":daemon,"agents":agents}))
        .unwrap()
}

fn line(agent: &str, state: &str, login: Option<&'static str>) -> AgentStateLine {
    AgentStateLine {
        agent: agent.into(),
        state: state.into(),
        login,
    }
}

#[test]
fn the_devices_screen_says_whether_each_agent_can_be_used_and_how_to_log_in() {
    let machine = daemon_with_agents(
        "1.24.0",
        json!({
            "claude": {"status":"available","canLaunch":true,"version":"2.1.0"},
            "codex": {"status":"unknown","canLaunch":true},
            "antigravity": {"status":"loginRequired","canLaunch":true,"version":"1.0.3"},
            "gemini": {"status":"available","canLaunch":true},
        }),
    );
    assert_eq!(
        machine.agent_states(Some("1.28.0")),
        vec![
            line("Claude Code 2.1.0", "使えます", None),
            line("Codex", "状態を確かめられませんでした", None),
            line("Antigravity 1.0.3", "ログインしていません", Some("agy acp --login")),
        ]
    );
    let available = daemon_with_agents(
        "1.24.0",
        json!({"antigravity": {"status":"available","canLaunch":true}}),
    );
    assert_eq!(
        available.agent_states(Some("1.28.0")),
        vec![line("Antigravity", "使えます", None)]
    );
    let codex = daemon_with_agents("1.24.0", json!({"codex": {"status":"loginRequired","canLaunch":true}}));
    assert_eq!(codex.agent_states(None)[0].login, Some("codex login"));
}

#[test]
fn a_working_server_without_antigravity_says_why() {
    let none = daemon_with_agents("1.23.2", json!({"claude": {"status":"available","canLaunch":true}}));
    assert_eq!(none.antigravity_absence(Some("1.27.2")), Some(AntigravityAbsence::Agy));
    assert_eq!(
        none.agent_states(Some("1.27.2"))[1],
        line(
            "Antigravity",
            "agy が見つかりません（PATH に置くか、GASHO_AGY_BIN で指します）",
            None
        )
    );
    // The Gasho server is too old to relay Antigravity: whether agy is there cannot be told.
    assert_eq!(none.antigravity_absence(Some("1.27.1")), Some(AntigravityAbsence::Hub));
    assert_eq!(
        none.agent_states(Some("1.27.1"))[1],
        line("Antigravity", "Gasho サーバーを 1.27.2 以降に更新すると使えます", None)
    );
    // A gasho-daemon that does not know Antigravity, a Gasho server not known yet, and one with Antigravity say nothing.
    let older = daemon_with_agents("1.23.1", Value::Null);
    assert_eq!(older.antigravity_absence(Some("1.28.0")), None);
    assert_eq!(none.antigravity_absence(None), None);
    assert_eq!(none.antigravity_absence(Some("")), None);
    let with = daemon_with_agents("1.24.0", json!({"antigravity": {"status":"available"}}));
    assert_eq!(with.antigravity_absence(Some("1.28.0")), None);
}

#[test]
fn an_offline_working_server_says_nothing_of_its_agents() {
    let mut machine = daemon_with_agents(
        "1.24.0",
        json!({"antigravity": {"status":"available","canLaunch":true}}),
    );
    machine.connected = false;
    assert!(machine.agent_states(Some("1.28.0")).is_empty());
}

#[test]
fn reads_the_plan_limits_codex_told_of_a_session() {
    let session: SessionInfo = serde_json::from_value(json!({
        "sessionId":"s1","cwd":"/a","agent":"codex",
        "context":{"used":64000,"size":258400,"percent":24,"at":1700000000000.0},
        "codexLimits":{"primary":{"percent":12.5,"minutes":300,"resetsAt":1700000100000.0},
                       "secondary":{"percent":40},"plan":"plus","at":1700000000000.0}
    }))
    .unwrap();
    let limits = session.codex_limits.unwrap();
    let primary = limits.primary.unwrap();
    assert_eq!((primary.percent, primary.minutes), (12.5, Some(300.)));
    assert_eq!(primary.resets_at, Some(1_700_000_100_000.));
    assert_eq!(limits.secondary.unwrap().minutes, None);
    assert_eq!(limits.plan.as_deref(), Some("plus"));
    assert_eq!(session.context.unwrap().percent, 24.);
    let none: SessionInfo = serde_json::from_value(json!({"sessionId":"s1","cwd":"/a","codexLimits":null})).unwrap();
    assert!(none.codex_limits.is_none());
}

fn notification(id: &str, session_id: &str, read: bool) -> gasho_gpui_core::state::GashoNotification {
    gasho_gpui_core::state::GashoNotification {
        id: id.into(),
        machine: "m1".into(),
        session_id: session_id.into(),
        read,
        ..Default::default()
    }
}

fn with_chat() -> Machines {
    let mut desk = machine("m1", "desk");
    desk.sessions = vec![
        SessionInfo {
            session_id: "chat".into(),
            profile: Some(SessionProfile::Chat),
            ..session("/chats/a")
        },
        session_of("plain", "/work"),
    ];
    let mut machines = Machines::default();
    let mut message = snapshot(vec![desk]);
    if let HubToClient::Snapshot { notifications, .. } = &mut message {
        *notifications = vec![
            notification("n-chat", "chat", false),
            notification("n-plain", "plain", false),
            notification("n-gone", "ended", false),
        ];
    }
    machines.apply(message);
    machines
}

#[test]
fn a_session_with_a_profile_is_not_listed() {
    assert!(
        !SessionInfo {
            profile: Some(SessionProfile::Chat),
            ..session("/a")
        }
        .is_listed()
    );
    assert!(
        !SessionInfo {
            profile: Some(SessionProfile::Unknown),
            ..session("/a")
        }
        .is_listed()
    );
    assert!(session("/a").is_listed());
    // A Reaction's conversation has its screen (4rtofl/Gasho.Epic#823).
    let chat: SessionInfo =
        serde_json::from_value(json!({"sessionId": "s", "cwd": "/a", "automationId": "a1"})).unwrap();
    assert_eq!(chat.automation_id.as_deref(), Some("a1"));
    assert!(!chat.is_listed());
}

// gasho-daemon may tell a Reaction's conversation by the Reaction's chatSessionId before the session has its
// automationId (just after automation.create): no list shows it, nor keeps its folder as a worktree.
#[test]
fn a_reactions_conversation_is_not_listed_before_it_has_its_automation_id() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m", "name": "box", "connected": true,
        "sessions": [
            {"sessionId": "c", "cwd": "/chat", "status": "idle", "managed": true},
            {"sessionId": "s", "cwd": "/repo", "status": "idle", "managed": true}
        ],
        "automations": [{"id": "a", "name": "ci-fix", "enabled": false, "draft": true, "chatSessionId": "c"}]
    }))
    .unwrap();
    let (chat, other) = (&machine.sessions[0], &machine.sessions[1]);
    assert!(chat.is_listed(), "by itself it looks like any session");
    assert!(!machine.lists(chat));
    assert!(machine.lists(other));
    let listed = gasho_gpui_core::worktree::worktrees_with(std::slice::from_ref(&machine), &Default::default());
    let paths: Vec<&str> = listed.iter().map(|w| w.path.as_str()).collect();
    assert_eq!(paths, ["/repo"]);
}

#[test]
fn the_reactions_commands_are_sent_as_gasho_daemon_reads_them() {
    let sent = |message: ClientToHub| serde_json::to_value(&message).unwrap();
    assert_eq!(
        sent(ClientToHub::AutomationCreate {
            request_id: "r".into(),
            machine: "m".into(),
            name: "ci-fix".into(),
            emoji: None,
        }),
        json!({"type": "automation.create", "requestId": "r", "machine": "m", "name": "ci-fix"})
    );
    // An emoji absent stays as it is; null takes it off.
    assert_eq!(
        sent(ClientToHub::AutomationEdit {
            request_id: "r".into(),
            machine: "m".into(),
            id: "a".into(),
            name: Some("n".into()),
            emoji: None,
        }),
        json!({"type": "automation.edit", "requestId": "r", "machine": "m", "id": "a", "name": "n"})
    );
    assert_eq!(
        sent(ClientToHub::AutomationEdit {
            request_id: "r".into(),
            machine: "m".into(),
            id: "a".into(),
            name: None,
            emoji: Some(None),
        }),
        json!({"type": "automation.edit", "requestId": "r", "machine": "m", "id": "a", "emoji": null})
    );
    for (message, kind) in [
        (
            ClientToHub::AutomationRemove {
                request_id: "r".into(),
                machine: "m".into(),
                id: "a".into(),
            },
            "automation.remove",
        ),
        (
            ClientToHub::AutomationRun {
                request_id: "r".into(),
                machine: "m".into(),
                id: "a".into(),
            },
            "automation.run",
        ),
        (
            ClientToHub::AutomationChat {
                request_id: "r".into(),
                machine: "m".into(),
                id: "a".into(),
            },
            "automation.chat",
        ),
    ] {
        assert_eq!(
            sent(message),
            json!({"type": kind, "requestId": "r", "machine": "m", "id": "a"})
        );
    }
    assert_eq!(
        sent(ClientToHub::AutomationRuns {
            request_id: "r".into(),
            machine: "m".into(),
            id: Some("a".into()),
            limit: 500,
        }),
        json!({"type": "automation.runs", "requestId": "r", "machine": "m", "id": "a", "limit": 500})
    );
}

#[test]
fn a_run_told_as_it_comes_and_the_id_of_a_reaction_made_are_read() {
    let HubToClient::AutomationRun { machine, run } = read(
        r#"{"type":"automationRun","machine":"m","run":{"id":"r","automationId":"a","name":"n","at":1,
            "event":{"kind":"manual","at":1},"sessionId":"s","summary":"終わりました","finishedAt":2}}"#,
    ) else {
        panic!("not a run");
    };
    assert_eq!(machine, "m");
    assert_eq!(run.automation_id, "a");
    assert_eq!(run.finished_at, Some(2.));
    let result: CommandResult =
        serde_json::from_value(json!({"ok": true, "automationId": "a", "sessionId": "s"})).unwrap();
    assert_eq!(result.automation_id.as_deref(), Some("a"));
    assert_eq!(result.session_id.as_deref(), Some("s"));
    let machine: MachineInfo =
        serde_json::from_value(json!({"id": "m", "name": "m", "connected": true, "canReactions": true})).unwrap();
    assert!(machine.can_reactions);
}

#[test]
fn notifications_of_a_session_with_a_profile_are_left_out_and_the_others_kept() {
    let machines = with_chat();
    let ids: Vec<_> = machines.listed_notifications().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["n-plain", "n-gone"]);
    assert!(!machines.notification_is_listed(&notification("x", "chat", false)));
    assert!(machines.notification_is_listed(&notification("x", "plain", false)));
}

#[test]
fn the_home_lists_the_notifications_of_the_sessions_gasho_started_and_of_those_it_does_not_know() {
    // gasho-web's `notificationShown`: a session started elsewhere than Gasho is left out, a chat Gasho started is
    // not, and one not known (ended, or of a working server no longer registered) is kept.
    let mut desk = machine("m1", "desk");
    desk.sessions = vec![
        SessionInfo {
            session_id: "chat".into(),
            profile: Some(SessionProfile::Chat),
            managed: true,
            ..session("/chats/a")
        },
        session_of("outside", "/work"),
        SessionInfo {
            managed: true,
            ..session_of("started", "/work")
        },
    ];
    let mut machines = Machines::default();
    let mut message = snapshot(vec![desk]);
    if let HubToClient::Snapshot { notifications, .. } = &mut message {
        *notifications = vec![
            notification("n-chat", "chat", false),
            notification("n-outside", "outside", false),
            notification("n-started", "started", false),
            notification("n-gone", "ended", false),
            gasho_gpui_core::state::GashoNotification {
                machine: "m9".into(),
                ..notification("n-unregistered", "s9", false)
            },
            notification("n-read", "started", true),
        ];
    }
    machines.apply(message);
    let home: Vec<_> = machines.home_notifications().map(|n| n.id.as_str()).collect();
    assert_eq!(home, ["n-chat", "n-started", "n-gone", "n-unregistered", "n-read"]);
    assert_eq!(machines.unread(), 4);
}

#[test]
fn the_home_lists_only_the_kinds_gasho_hub_tells_and_follows_a_change_from_another_client() {
    let mut machines = Machines::default();
    let mut message = snapshot(vec![machine("m1", "desk")]);
    if let HubToClient::Snapshot {
        notifications, server, ..
    } = &mut message
    {
        *notifications = ["done", "permission", "idle", "error"]
            .map(|kind| gasho_gpui_core::state::GashoNotification {
                kind: kind.into(),
                ..notification(kind, "s1", false)
            })
            .into();
        *server = Some(Box::new(serde_json::from_value(json!({"version": "older"})).unwrap()));
    }
    machines.apply(message);
    let home = |machines: &Machines| machines.home_notifications().map(|n| n.id.clone()).collect::<Vec<_>>();
    // An older gasho-hub tells no kinds: the home shows them all.
    assert_eq!(machines.server.as_ref().unwrap().home_notification_kinds, None);
    assert_eq!(home(&machines), ["done", "permission", "idle", "error"]);
    assert_eq!(machines.unread(), 4);

    // Another client changed them: every client gets the server again.
    machines.apply(read(
        r#"{"type":"server","server":{"homeNotificationKinds":["permission","error"]}}"#,
    ));
    assert_eq!(home(&machines), ["permission", "error"]);
    assert_eq!(machines.unread(), 2);
    // The others are kept, for the desktop notifications and to be read.
    assert_eq!(machines.notifications.len(), 4);

    machines.apply(read(r#"{"type":"server","server":{"homeNotificationKinds":[]}}"#));
    assert!(home(&machines).is_empty());
    assert_eq!(machines.unread(), 0);

    assert_eq!(
        serde_json::to_value(ClientToHub::HomeNotificationKindsSet {
            request_id: "r1".into(),
            kinds: vec!["permission".into(), "idle".into()],
        })
        .unwrap(),
        json!({"type":"homeNotificationKinds.set","requestId":"r1","kinds":["permission","idle"]})
    );
}

/// The orchestrator s1 in /repo and c1, which was c0 before /clear and which it handed work to there, with `more` of
/// c1's fields; and a notification of each kind not read yet, of the session `of`.
fn with_subtask(more: Value, of: &str) -> Machines {
    let mut subtask = json!({
        "sessionId": "c1", "previousSessionIds": ["c0"], "cwd": "/repo", "managed": true, "status": "idle",
        "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": "c0"}
    });
    (subtask.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
    let notifications = ["done", "idle", "permission", "error"]
        .map(|kind| json!({"id": kind, "machine": "m1", "sessionId": of, "kind": kind, "title": kind}));
    let mut machines = Machines::default();
    machines.apply(read(
        &json!({
            "type": "snapshot",
            "machines": [{"id": "m1", "name": "box", "connected": true, "sessions": [
                {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy"}, subtask
            ]}],
            "notifications": notifications
        })
        .to_string(),
    ));
    machines
}

/// The kinds of the notifications the home lists and counts.
fn told_at_home(machines: &Machines) -> Vec<&str> {
    let listed: Vec<&str> = gasho_gpui_core::home_ui_state::unread_notifications(machines)
        .map(|n| n.kind.as_str())
        .collect();
    assert_eq!(machines.unread(), listed.len());
    listed
}

// 4rtofl/Gasho.GPUI#1126 の完了の条件 2・3.
#[cfg(feature = "canary")]
#[test]
fn the_home_leaves_out_that_a_subtask_in_no_tab_ended_its_turn_and_lists_what_it_needs_its_person_for() {
    for of in ["c1", "c0"] {
        assert_eq!(
            told_at_home(&with_subtask(json!({}), of)),
            ["permission", "error"],
            "{of}"
        );
    }
}

// 4rtofl/Gasho.GPUI#1126 の完了の条件 4.
#[test]
fn the_home_lists_what_a_session_with_a_tab_tells_whatever_its_kind() {
    for (more, of, why) in [
        (json!({"pinned": true}), "c1", "pinned"),
        (
            json!({"launchedBy": {"sessionId": "gone", "cwd": "/repo"}}),
            "c1",
            "its orchestrator is gone",
        ),
        (json!({"cwd": "/repo-fix"}), "c1", "in a worktree of its own"),
        (json!({"subtask": null}), "c1", "no subtask"),
        (json!({}), "s1", "the orchestrator itself"),
    ] {
        let machines = with_subtask(more, of);
        assert_eq!(
            told_at_home(&machines),
            ["done", "idle", "permission", "error"],
            "{why}"
        );
    }
}

// 4rtofl/Gasho.GPUI#1126 の完了の条件 7: Gasho has a tab for each session.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_lists_what_a_subtask_tells_as_that_of_any_session() {
    let machines = with_subtask(json!({}), "c1");
    assert_eq!(told_at_home(&machines), ["done", "idle", "permission", "error"]);
}

#[test]
fn counts_the_sessions_with_a_profile_that_wait_for_an_answer() {
    let mut machines = with_chat();
    assert_eq!(machines.waiting_profile_sessions(), 0);
    let mut desk = machine("m1", "desk");
    desk.sessions = vec![
        SessionInfo {
            session_id: "chat".into(),
            profile: Some(SessionProfile::Chat),
            status: SessionStatus::Waiting,
            ..session("/chats/a")
        },
        SessionInfo {
            status: SessionStatus::Waiting,
            ..session_of("plain", "/work")
        },
    ];
    machines.apply(HubToClient::Machine {
        machine: Box::new(desk.clone()),
    });
    assert_eq!(machines.waiting_profile_sessions(), 1);
    desk.connected = false;
    machines.apply(HubToClient::Machine {
        machine: Box::new(desk),
    });
    assert_eq!(machines.waiting_profile_sessions(), 0);
}

#[test]
fn account_commands_are_written_as_gasho_hub_reads_them() {
    let logout = |force| ClientToHub::AccountLogout {
        request_id: "r4".into(),
        machine: "m1".into(),
        agent: "claude",
        account: "a1".into(),
        force,
    };
    for (command, expected) in [
        (
            ClientToHub::AccountLoginStart {
                request_id: "r1".into(),
                machine: "m1".into(),
                agent: "codex",
            },
            json!({"type":"account.login.start","requestId":"r1","machine":"m1","agent":"codex"}),
        ),
        (
            ClientToHub::AccountLoginCode {
                request_id: "r2".into(),
                machine: "m1".into(),
                login_id: "l1".into(),
                code: "abc#def".into(),
            },
            json!({"type":"account.login.code","requestId":"r2","machine":"m1","loginId":"l1","code":"abc#def"}),
        ),
        (
            ClientToHub::AccountLoginCancel {
                request_id: "r3".into(),
                machine: "m1".into(),
                login_id: "l1".into(),
            },
            json!({"type":"account.login.cancel","requestId":"r3","machine":"m1","loginId":"l1"}),
        ),
        (
            logout(None),
            json!({"type":"account.logout","requestId":"r4","machine":"m1","agent":"claude","account":"a1"}),
        ),
        (
            logout(Some(true)),
            json!({"type":"account.logout","requestId":"r4","machine":"m1","agent":"claude","account":"a1","force":true}),
        ),
        (
            ClientToHub::AccountDefaultSet {
                request_id: "r5".into(),
                machine: "m1".into(),
                agent: "claude",
                account: "home".into(),
            },
            json!({"type":"account.default.set","requestId":"r5","machine":"m1","agent":"claude","account":"home"}),
        ),
    ] {
        assert_eq!(sent(&command), expected);
    }
}

#[test]
fn launch_fork_and_resume_carry_the_account_only_when_one_is_picked() {
    let account = Some("a1".to_owned());
    assert_eq!(
        sent(&ClientToHub::SessionLaunch {
            request_id: "r1".into(),
            machine: "m1".into(),
            cwd: "/a".into(),
            name: None,
            agent: None,
            trust: None,
            model: None,
            effort: None,
            profile: None,
            account: account.clone(),
            tables: false,
            browser: false,
            g2rusl: false,
            orchestration: false,
            gassho_mode: None,
        }),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a","account":"a1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionFork {
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            name: None,
            account: account.clone(),
        }),
        json!({"type":"session.fork","requestId":"r2","machine":"m1","sessionId":"s1","account":"a1"})
    );
    assert_eq!(
        sent(&ClientToHub::SessionResume {
            request_id: "r3".into(),
            machine: "m1".into(),
            session_id: "c1".into(),
            account,
        }),
        json!({"type":"session.resume","requestId":"r3","machine":"m1","sessionId":"c1","account":"a1"})
    );
}

#[test]
fn reads_the_accounts_of_a_machine_and_of_its_sessions() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true,
        "canManageAccounts": true, "canPickAccount": true, "canPickCodexAccount": true,
        "accounts": {
            "claude": {
                "accounts": [
                    {"id": "home", "status": "available", "email": "home@example.com", "plan": "max", "default": true},
                    {"id": "a1", "status": "available", "email": "work@example.com", "default": false},
                ],
                "login": {"loginId": "l1", "url": "https://example.com/login", "needsCode": true},
            },
        },
        "sessions": [
            {"sessionId": "s1", "cwd": "/a", "account": "a1"},
            {"sessionId": "s2", "cwd": "/a", "account": "home"},
            {"sessionId": "s3", "cwd": "/a"},
            {"sessionId": "s4", "cwd": "/a", "account": "gone"},
            {"sessionId": "s5", "cwd": "/a", "agent": "codex", "account": "a1"},
        ],
    }))
    .unwrap();
    assert!(machine.can_manage_accounts && machine.can_pick_account && machine.can_pick_codex_account);
    let claude = machine.agent_accounts("claude").unwrap();
    assert_eq!(claude.accounts[1].email.as_deref(), Some("work@example.com"));
    assert!(claude.accounts[0].is_default);
    assert!(claude.login.as_ref().unwrap().needs_code);
    assert_eq!(machine.sessions[0].account.as_deref(), Some("a1"));
    // Only a session of an account other than its agent's default names it.
    let accounts: Vec<_> = machine
        .sessions
        .iter()
        .map(|s| machine.session_account(s).and_then(|a| a.email.as_deref()))
        .collect();
    assert_eq!(accounts, [Some("work@example.com"), None, None, None, None]);

    let older: MachineInfo =
        serde_json::from_value(json!({"id": "m1", "name": "desk", "connected": true, "canPickAccount": null})).unwrap();
    assert!(!older.can_manage_accounts && !older.can_pick_account && !older.can_pick_codex_account);
    assert!(!older.can_pick("claude"));
}

#[test]
fn reads_antigravity_s_accounts_and_the_api_connections() {
    let machine: MachineInfo = serde_json::from_value(json!({
        "id": "m1", "name": "desk", "connected": true,
        "canManageAccounts": true, "canManageAntigravityAccounts": true, "canPickAntigravityAccount": true,
        "canAddApiAccount": true,
        "accounts": {
            "claude": {"accounts": [
                {"id": "home", "status": "available", "email": "home@example.com", "default": true},
                {"id": "q1", "status": "available", "default": false, "api": {"name": "ローカルの Qwen", "model": "qwen3"}},
            ]},
            "antigravity": {
                "accounts": [{"id": "home", "status": "available", "email": "you@gmail.com", "plan": "Google AI Pro", "default": true}],
                "login": {"loginId": "l1", "url": "https://accounts.google.com/o/oauth2/auth", "needsCode": true},
            },
        },
    }))
    .unwrap();
    assert!(machine.can_manage_antigravity_accounts && machine.can_add_api_account);
    assert!(machine.can_pick("antigravity"));
    let antigravity = machine.agent_accounts("antigravity").unwrap();
    assert_eq!(antigravity.accounts[0].email.as_deref(), Some("you@gmail.com"));
    assert!(antigravity.login.as_ref().unwrap().needs_code);
    let api = machine.agent_accounts("claude").unwrap().accounts[1]
        .api
        .clone()
        .unwrap();
    assert_eq!((api.name.as_str(), api.model.as_str()), ("ローカルの Qwen", "qwen3"));

    let older: MachineInfo = serde_json::from_value(json!({"id": "m1", "name": "desk", "connected": true})).unwrap();
    assert!(!older.can_manage_antigravity_accounts && !older.can_add_api_account && !older.can_pick("antigravity"));
    assert!(older.agent_accounts("antigravity").is_none());

    let HubToClient::CommandResult { result, .. } = serde_json::from_value(json!({
        "type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": true, "account": "q2"},
    }))
    .unwrap() else {
        panic!()
    };
    assert_eq!(result.account.as_deref(), Some("q2"));
}

#[test]
fn reads_the_results_of_the_account_commands() {
    let result = |json: Value| {
        let HubToClient::CommandResult { result, .. } = serde_json::from_value(
            json!({"type": "command.result", "requestId": "r1", "machine": "m1", "result": json}),
        )
        .unwrap() else {
            panic!()
        };
        result
    };
    let started = result(json!({"ok": true, "login": {
        "loginId": "l1", "url": "https://example.com/device", "userCode": "ABCD", "needsCode": false,
    }}));
    assert_eq!(started.login.unwrap().user_code.as_deref(), Some("ABCD"));
    assert_eq!(result(json!({"ok": true, "stoppedTurns": 2})).stopped_turns, Some(2));
    let refused = result(json!({"ok": false, "error": "in use", "inUse": ["s1", "s2"]}));
    assert_eq!(refused.in_use, ["s1", "s2"]);
    assert!(result(json!({"ok": true, "inUse": null})).in_use.is_empty());
}

#[test]
fn keeps_the_usage_of_each_account_apart() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![
        serde_json::from_value(json!({
            "id": "m1", "name": "desk", "connected": true, "canReadAccountUsage": true,
            "accounts": {
                "claude": {"accounts": [
                    {"id": "home", "status": "available", "default": true},
                    {"id": "a1", "status": "available", "default": false},
                ]},
                "codex": {"accounts": [{"id": "home", "status": "available", "default": true}]},
            },
        }))
        .unwrap(),
    ]));
    assert!(machines.list[0].can_read_account_usage);
    let five_hour = |known: Option<&gasho_gpui_core::state::MachineUsage>| {
        known
            .and_then(|k| k.usage.as_ref()?.five_hour.as_ref())
            .map(|w| w.percent)
    };
    // The old shape, without agent and account: the default Claude Code account's.
    machines.apply(read(
        r#"{"type":"machine.usage","machine":"m1","usage":{"usage":{"at":1,"available":true,"fiveHour":{"percent":10}}}}"#,
    ));
    assert_eq!(five_hour(machines.usage_of("m1", "claude", None)), Some(10.));
    assert_eq!(five_hour(machines.usage_of("m1", "claude", Some("home"))), Some(10.));
    assert_eq!(five_hour(machines.usage_of("m1", "claude", Some("a1"))), None);
    assert!(machines.usage_of("m1", "codex", None).is_none());

    machines.apply(read(
        r#"{"type":"machine.usage","machine":"m1","agent":"claude","account":"a1",
        "usage":{"usage":{"at":2,"account":"a1","available":true,"fiveHour":{"percent":70}}}}"#,
    ));
    machines.apply(read(
        r#"{"type":"machine.usage","machine":"m1","agent":"codex","account":"home",
        "usage":{"codex":{"primary":{"percent":30,"minutes":300},"at":3}}}"#,
    ));
    assert_eq!(five_hour(machines.usage_of("m1", "claude", Some("a1"))), Some(70.));
    assert_eq!(five_hour(machines.usage_of("m1", "claude", Some("home"))), Some(10.));
    let codex = machines.usage_of("m1", "codex", Some("home")).unwrap();
    assert_eq!(codex.codex.as_ref().unwrap().primary.as_ref().unwrap().percent, 30.);

    // Read with another account than the one now the default: not the default's.
    machines.apply(read(
        r#"{"type":"machine.usage","machine":"m1","usage":{"usage":{"at":4,"account":"a1","available":true}}}"#,
    ));
    assert!(machines.usage_of("m1", "claude", Some("home")).is_none());

    machines.apply(read(
        r#"{"type":"machine.usage","machine":"m1","agent":"claude","account":"a1","usage":null}"#,
    ));
    assert!(machines.usage_of("m1", "claude", Some("a1")).is_none());
    machines.apply(read(r#"{"type":"machine.removed","id":"m1"}"#));
    assert!(machines.account_usage.is_empty());

    // A snapshot forgets them too, as gasho-web does: it tells none.
    machines.apply(snapshot(vec![machine("m1", "desk")]));
    machines.apply(read(
        r#"{"type":"machine.usage","machine":"m1","agent":"codex","account":"home","usage":{"codex":{"at":5}}}"#,
    ));
    assert!(machines.usage_of("m1", "codex", Some("home")).is_some());
    machines.apply(snapshot(vec![machine("m1", "desk")]));
    assert!(machines.account_usage.is_empty());
}

#[test]
fn the_machines_list_has_a_new_version_whenever_it_may_have_changed() {
    let paths =
        |machines: &Machines| -> Vec<String> { machines.list.worktrees().iter().map(|w| w.path.clone()).collect() };
    let mut machines = Machines::default();
    let empty = machines.list.version();
    machines.apply(snapshot(vec![MachineInfo {
        sessions: vec![SessionInfo {
            managed: true,
            ..session("/a")
        }],
        ..machine("m1", "desk")
    }]));
    let taken = machines.list.version();
    assert_ne!(taken, empty);
    assert_eq!(paths(&machines), ["/a"]);

    // Read, copied, or told what is not of the list: the same version, and the worktrees made once.
    assert_eq!(machines.list.len(), 1);
    assert_eq!(machines.list.clone().version(), taken);
    machines.apply(read(r#"{"type":"notification.read","ids":[]}"#));
    assert_eq!(machines.list.version(), taken);
    assert!(std::ptr::eq(machines.list.worktrees(), machines.list.worktrees()));

    // Told of the machine's sessions, or changed in place: a new version, and the worktrees as they are now.
    machines.apply(read(
        r#"{"type":"machine","machine":{"id":"m1","name":"desk","connected":true,"sessions":[
        {"sessionId":"s1","cwd":"/a","managed":true,"status":"idle"},
        {"sessionId":"s2","cwd":"/b","managed":true,"status":"idle"}]}}"#,
    ));
    let told = machines.list.version();
    assert_ne!(told, taken);
    assert_eq!(paths(&machines), ["/a", "/b"]);
    machines.list[0].connected = false;
    assert_ne!(machines.list.version(), told);
    assert!(machines.list.worktrees().iter().all(|w| !w.connected));

    machines.list = vec![machine("m2", "laptop")].into();
    assert!(paths(&machines).is_empty());
}

#[test]
fn single_session_change_reuses_the_ordered_list() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with("m", Some(1), &[("a", "/a"), ("b", "/b")])]));
    let list = machines.list[0].sessions.as_ptr();
    machines.apply(sessions_message("m", 2, &["a", "b"], &[("b", "/new")]));
    assert_eq!(machines.list[0].sessions.as_ptr(), list);
    assert_eq!(session_ids(&machines, "m"), ["a:/a", "b:/new"]);
    machines.apply(sessions_message("m", 3, &["a", "b"], &[]));
    assert_eq!(machines.list[0].sessions_seq, Some(3));
    assert!(machines.take_stale().is_empty());
}

#[test]
fn batches_reuse_the_session_list_and_changes_win_over_old_positions() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![machine_with(
        "m",
        Some(1),
        &[("a", "/a"), ("b", "/b"), ("c", "/c")],
    )]));
    let initial = machines.list[0].sessions.as_ptr();
    machines.apply(sessions_message(
        "m",
        2,
        &["a", "b", "c"],
        &[("b", "/b2"), ("a", "/a2"), ("b", "/ignored")],
    ));
    assert_eq!(session_ids(&machines, "m"), ["a:/a2", "b:/b2", "c:/c"]);
    assert_eq!(machines.list[0].sessions.as_ptr(), initial);
    machines.apply(sessions_message("m", 3, &["c", "a", "b"], &[]));
    assert_eq!(session_ids(&machines, "m"), ["c:/c", "a:/a2", "b:/b2"]);
    assert_eq!(machines.list[0].sessions.as_ptr(), initial);
    machines.apply(sessions_message(
        "m",
        4,
        &["d", "b", "c", "c", "a"],
        &[("d", "/d"), ("c", "/c2")],
    ));
    assert_eq!(session_ids(&machines, "m"), ["d:/d", "b:/b2", "c:/c2", "a:/a2"]);
    machines.apply(sessions_message("m", 5, &["a", "d"], &[("b", "/b3")]));
    assert_eq!(session_ids(&machines, "m"), ["a:/a2", "d:/d"]);
    machines.apply(sessions_message("m", 6, &["d", "a", "missing"], &[("d", "/d2")]));
    assert_eq!(session_ids(&machines, "m"), ["a:/a2", "d:/d"]);
    assert_eq!(machines.list[0].sessions_seq, Some(5));
    assert_eq!(machines.take_stale(), ["m"]);
}

// 4rtofl/Gasho.Epic#768: the order of the sidebar's items, the same for every client, and the change of it.
#[test]
fn reads_the_sidebar_s_items_and_sends_their_change() {
    let server: gasho_gpui_core::state::ServerInfo = serde_json::from_value(json!({
        "sidebarItems": {"order": ["devices", "plugin:just-chat:chat"], "hidden": ["plugin:just-chat:chat"]}
    }))
    .unwrap();
    let items = server.sidebar_items.unwrap();
    assert_eq!(items.order, ["devices", "plugin:just-chat:chat"]);
    assert_eq!(items.hidden, ["plugin:just-chat:chat"]);
    // An older gasho-hub keeps none.
    let older: gasho_gpui_core::state::ServerInfo = serde_json::from_value(json!({"version": "older"})).unwrap();
    assert_eq!(older.sidebar_items, None);
    // Back to the first order: empty both.
    assert_eq!(
        serde_json::to_value(ClientToHub::SidebarItemsSet {
            request_id: "r1".into(),
            order: vec![],
            hidden: vec![],
        })
        .unwrap(),
        json!({"type":"sidebarItems.set","requestId":"r1","order":[],"hidden":[]})
    );
}

// 4rtofl/Gasho.Daemon#410: the texts of the cards a reply places with a ticket come with its text.
#[test]
fn reads_the_cards_of_a_text() {
    let HubToClient::TranscriptAppend { entries, .. } = read(
        r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[
        {"uuid":"u1","role":"assistant","blocks":[
            {"type":"text","text":"[g2:6tqf2d]","cards":[{"ticket":"6tqf2d","source":"<Card />","words":"題"}]},
            {"type":"text","text":"x"},
            {"type":"text","text":"y","cards":null}
        ]}]}"#,
    ) else {
        panic!()
    };
    let cards = |at: usize| match &entries[0].blocks[at] {
        TranscriptBlock::Text { cards, .. } => cards.clone(),
        other => panic!("{other:?}"),
    };
    let card = &cards(0)[0];
    assert_eq!(
        (card.ticket.as_str(), &*card.source, card.words.as_str()),
        ("6tqf2d", "<Card />", "題")
    );
    // An older gasho-daemon sends none.
    assert!(cards(1).is_empty() && cards(2).is_empty());
}

// 4rtofl/Gasho.Daemon#410: how far a pull request's CI is.
#[test]
fn reads_the_checks_of_a_pull_request() {
    let item = |checks: Value| -> gasho_gpui_core::state::GitHubRefItem {
        let mut item = json!({"kind": "pr", "title": "t", "state": "open", "createdAt": "2026-12-20T00:00:00Z"});
        if !checks.is_null() {
            item["checks"] = checks;
        }
        serde_json::from_value(item).unwrap()
    };
    let checks = item(json!({"state": "failure", "done": 9, "total": 14}))
        .checks
        .unwrap();
    assert_eq!((checks.state.as_str(), checks.done, checks.total), ("failure", 9, 14));
    // An older gasho-daemon's, an issue's, and one with no CI.
    assert_eq!(item(Value::Null).checks, None);
}

fn hook(session_id: &str, event: &str, at: f64) -> MachineHookEvent {
    MachineHookEvent {
        machine: "m1".into(),
        session_id: session_id.into(),
        event: event.into(),
        at,
        ..Default::default()
    }
}

/// Whether an error stopped the session s1 of m1.
fn stopped(machines: &Machines) -> bool {
    let (machine, session) = machines.session("m1", "s1").expect("listed");
    machines.stopped_by_error(machine, session)
}

fn with_status(status: SessionStatus) -> MachineInfo {
    let mut desk = machine("m1", "desk");
    desk.sessions = vec![SessionInfo {
        status,
        ..session("/work")
    }];
    desk
}

// 4rtofl/Gasho.Epic#1753: gasho-daemon tells such a session as idle; its hooks tell that its turn failed.
#[test]
fn an_error_stops_a_session_until_its_next_turn() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![with_status(SessionStatus::Idle)]));
    assert!(!stopped(&machines));
    for (event, want) in [
        ("StopFailure", true),
        // What says nothing of a turn leaves it.
        ("Notification", true),
        ("Gasho:session.rename", true),
        ("UserPromptSubmit", false),
        ("StopFailure", true),
        ("Stop", false),
    ] {
        machines.apply(HubToClient::Event {
            event: hook("s1", event, 1.),
        });
        assert_eq!(stopped(&machines), want, "after {event}");
    }
    machines.apply(HubToClient::Event {
        event: hook("other", "StopFailure", 2.),
    });
    assert!(!stopped(&machines), "another session's");
}

#[test]
fn an_error_is_told_only_of_a_session_at_rest_on_a_working_server_connected() {
    let mut machines = Machines::default();
    machines.apply(snapshot(vec![with_status(SessionStatus::Idle)]));
    machines.apply(HubToClient::Event {
        event: hook("s1", "StopFailure", 1.),
    });
    assert!(stopped(&machines));
    for status in [SessionStatus::Busy, SessionStatus::Waiting, SessionStatus::Unknown] {
        machines.list[0].sessions[0].status = status;
        assert!(!stopped(&machines), "{status:?}");
    }
    machines.list[0].sessions[0].status = SessionStatus::Idle;
    machines.list[0].sessions[0].hibernation = Some("resuming".into());
    assert!(!stopped(&machines), "coming back");
    machines.list[0].sessions[0].hibernation = None;
    machines.list[0].connected = false;
    assert!(!stopped(&machines), "offline");
}

#[test]
fn a_snapshot_tells_an_error_by_the_latest_of_its_events_and_notifications() {
    let kind = |id: &str, kind: &str, at: f64| gasho_gpui_core::state::GashoNotification {
        kind: kind.into(),
        at,
        ..notification(id, "s1", true)
    };
    let error = || kind("n1", "error", 10.);
    for (told, events, want) in [
        // The event is not among the latest any more, the notification is; read or not.
        (vec![error()], vec![], true),
        (vec![error()], vec![hook("s1", "UserPromptSubmit", 11.)], false),
        // Newest first, as gasho-hub lists them.
        (vec![kind("n2", "done", 12.), error()], vec![], false),
        (vec![kind("n2", "idle", 12.), error()], vec![], true),
        (
            vec![],
            vec![hook("s1", "UserPromptSubmit", 9.), hook("s1", "StopFailure", 10.)],
            true,
        ),
        (vec![], vec![], false),
    ] {
        let mut machines = Machines::default();
        // What an earlier connection told is worked out again.
        machines.apply(HubToClient::Event {
            event: hook("s1", "StopFailure", 1.),
        });
        let mut message = snapshot(vec![with_status(SessionStatus::Idle)]);
        let HubToClient::Snapshot {
            notifications,
            events: hooks,
            ..
        } = &mut message
        else {
            unreachable!()
        };
        *notifications = told.clone();
        *hooks = events.clone();
        machines.apply(message);
        assert_eq!(stopped(&machines), want, "{told:?} {events:?}");
    }
}

#[test]
fn a_failure_borrows_only_its_own_notifications_reason() {
    use gasho_gpui_core::state::GashoNotification;
    let mut machines = Machines::default();
    let error = |at| GashoNotification {
        at,
        kind: "error".into(),
        body: Some("  disk full\n".into()),
        ..notification("n1", "s1", false)
    };
    let snapshot_at = |at| {
        let mut message = snapshot(vec![with_status(SessionStatus::Idle)]);
        let HubToClient::Snapshot {
            notifications, events, ..
        } = &mut message
        else {
            unreachable!()
        };
        notifications.push(error(2.));
        events.push(hook("s1", "StopFailure", at));
        message
    };
    machines.apply(snapshot_at(2.));
    assert_eq!(
        machines.failure_of("m1", "s1").unwrap().reason.as_deref(),
        Some("disk full")
    );
    assert!(machines.mark_failure_seen("m1", "s1"));
    machines.apply(snapshot_at(2.));
    assert!(machines.is_failure_seen("m1", "s1", 2.));
    machines.apply(snapshot_at(3.));
    assert!(machines.seen_failures().is_empty());
    assert_eq!(machines.failure_of("m1", "s1").unwrap().reason, None);
    machines.apply(HubToClient::Event {
        event: MachineHookEvent {
            summary: Some("  \n".into()),
            ..hook("s1", "StopFailure", 4.)
        },
    });
    assert!(machines.mark_failure_seen("m1", "s1"));
    machines.apply(HubToClient::Notification {
        notification: error(3.),
    });
    assert_eq!(machines.failure_of("m1", "s1").unwrap().reason, None);
    machines.apply(HubToClient::Notification {
        notification: error(4.),
    });
    assert_eq!(
        machines.failure_of("m1", "s1").unwrap().reason.as_deref(),
        Some("disk full")
    );
    assert!(machines.is_failure_seen("m1", "s1", 4.));
    machines.apply(HubToClient::Event {
        event: MachineHookEvent {
            summary: Some("  timeout ".into()),
            ..hook("s1", "StopFailure", f64::NAN)
        },
    });
    machines.apply(HubToClient::Notification {
        notification: error(0.),
    });
    let failure = machines.failure_of("m1", "s1").unwrap();
    assert_eq!((failure.at, failure.reason.as_deref()), (0., Some("timeout")));
    machines.apply(HubToClient::Notification {
        notification: error(5.),
    });
    machines.apply(HubToClient::Event {
        event: hook("s1", "StopFailure", 5.),
    });
    assert_eq!(
        machines.failure_of("m1", "s1").unwrap().reason.as_deref(),
        Some("disk full")
    );
    assert!(machines.mark_failure_seen("m1", "s1"));
    machines.apply(HubToClient::MachineRemoved { id: "m1".into() });
    assert!(machines.failures().is_empty() && machines.seen_failures().is_empty());
}

#[test]
fn only_unseen_failures_without_a_living_parent_are_listed_newest_first() {
    use gasho_gpui_core::state::living_parent_id;
    let mut desk: MachineInfo = serde_json::from_value(json!({
        "id":"m1","name":"desk","connected":true,"sessions":[
            {"sessionId":"s1","managed":true,"status":"idle","cwd":"/work","previousSessionIds":["old"]},
            {"sessionId":"s2","managed":true,"status":"idle","cwd":"/work","launchedBy":{"sessionId":"old","cwd":"/work"}},
            {"sessionId":"s3","managed":true,"status":"idle","cwd":"/work","launchedBy":{"sessionId":"s3","cwd":"/work"}}
        ]
    })).unwrap();
    assert_eq!(living_parent_id(&desk, &desk.sessions[0]), None);
    assert_eq!(living_parent_id(&desk, &desk.sessions[1]), Some("s1"));
    assert_eq!(living_parent_id(&desk, &desk.sessions[2]), None);
    let mut machines = Machines::default();
    machines.list = vec![desk.clone()].into();
    let listed = |m: &Machines| {
        m.sidebar_failures_in(&m.list.worktrees()[0])
            .into_iter()
            .map(|f| f.session_id)
            .collect::<Vec<_>>()
    };
    for (id, at) in [("s1", 1.), ("s2", 4.), ("s3", 2.)] {
        machines.apply(HubToClient::Event {
            event: hook(id, "StopFailure", at),
        });
    }
    assert_eq!(listed(&machines), ["s3", "s1"]);
    assert!(machines.mark_failure_seen("m1", "s3"));
    assert!(!machines.mark_failure_seen("m1", "s3"));
    assert_eq!(listed(&machines), ["s1"]);
    assert!(machines.mark_failure_seen("m1", "s1"));
    assert!(stopped(&machines));
    assert!(listed(&machines).is_empty());
    machines.apply(HubToClient::Event {
        event: hook("s1", "UserPromptSubmit", 3.),
    });
    assert!(!stopped(&machines));
    machines.apply(HubToClient::Event {
        event: hook("s1", "StopFailure", 5.),
    });
    assert_eq!(listed(&machines), ["s1"]);
    desk.sessions.remove(0);
    assert_eq!(living_parent_id(&desk, &desk.sessions[0]), None);
    machines.list = vec![desk].into();
    assert_eq!(listed(&machines), ["s2"]);
    machines.apply(HubToClient::Event {
        event: hook("s3", "StopFailure", 4.),
    });
    assert_eq!(listed(&machines), ["s2", "s3"]);
}
