use gasho_gpui::state::{HubToClient, MachineInfo, Machines, SessionInfo, SessionStatus, display_name};

fn read(json: &str) -> HubToClient {
    serde_json::from_str(json).unwrap()
}

fn machine(id: &str, name: &str) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: name.into(),
        connected: true,
        sessions: vec![],
    }
}

fn session(cwd: &str) -> SessionInfo {
    SessionInfo {
        session_id: "s1".into(),
        agent: None,
        cwd: cwd.into(),
        name: None,
        title: None,
        status: SessionStatus::Idle,
        waiting_for: None,
        git_branch: None,
        last_activity_at: None,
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
    let HubToClient::Snapshot { machines, heartbeat } = message else {
        panic!("{message:?}");
    };
    assert!(heartbeat);
    assert_eq!(
        machines[0].sessions[0],
        SessionInfo {
            session_id: "s1".into(),
            agent: Some("codex".into()),
            cwd: "/home/a/web".into(),
            name: None,
            title: Some("Fix the build".into()),
            status: SessionStatus::Waiting,
            waiting_for: Some("permission".into()),
            git_branch: Some("main".into()),
            last_activity_at: Some(1_700_000_000_000.0),
        }
    );
}

#[test]
fn reads_an_empty_snapshot_from_an_older_hub_without_heartbeat() {
    assert_eq!(
        read(r#"{"type":"snapshot","machines":[]}"#),
        HubToClient::Snapshot {
            machines: vec![],
            heartbeat: false
        }
    );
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
        read(r#"{"type":"machine.usage","machine":"m1"}"#),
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
    machines.apply(&HubToClient::Machine {
        machine: machine("old", "old"),
    });
    machines.apply(&HubToClient::Snapshot {
        machines: vec![machine("m1", "first"), machine("m2", "b"), machine("m1", "second")],
        heartbeat: false,
    });
    assert!(machines.received);
    assert_eq!(machines.list, vec![machine("m1", "second"), machine("m2", "b")]);

    machines.apply(&HubToClient::Snapshot {
        machines: vec![],
        heartbeat: false,
    });
    assert!(machines.list.is_empty() && machines.received);
}

#[test]
fn a_machine_replaces_the_one_with_its_id_in_place_or_comes_last() {
    let mut machines = Machines::default();
    machines.apply(&HubToClient::Snapshot {
        machines: vec![machine("m1", "a"), machine("m2", "b")],
        heartbeat: false,
    });
    machines.apply(&HubToClient::Machine {
        machine: machine("m1", "renamed"),
    });
    machines.apply(&HubToClient::Machine {
        machine: machine("m3", "c"),
    });
    assert_eq!(
        machines.list,
        vec![machine("m1", "renamed"), machine("m2", "b"), machine("m3", "c")]
    );
}

#[test]
fn machine_removed_takes_the_machine_off_and_an_unknown_id_changes_nothing() {
    let mut machines = Machines::default();
    machines.apply(&HubToClient::Snapshot {
        machines: vec![machine("m1", "a"), machine("m2", "b")],
        heartbeat: false,
    });
    machines.apply(&HubToClient::MachineRemoved { id: "m1".into() });
    assert_eq!(machines.list, vec![machine("m2", "b")]);
    let before = machines.clone();
    machines.apply(&HubToClient::MachineRemoved { id: "none".into() });
    machines.apply(&HubToClient::Pong);
    machines.apply(&HubToClient::Unrecognized);
    assert_eq!(machines, before);
}

#[test]
fn a_session_is_named_by_name_then_title_then_its_folder() {
    let mut s = session("/home/a/web");
    s.name = Some("mine".into());
    s.title = Some("Fix the build".into());
    assert_eq!(display_name(&s), "mine");
    s.name = Some("  ".into());
    assert_eq!(display_name(&s), "Fix the build");
    s.title = Some(String::new());
    assert_eq!(display_name(&s), "web");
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
    assert_eq!(display_name(&session("")), "s1");
}
