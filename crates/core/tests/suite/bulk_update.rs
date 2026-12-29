// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::{Duration, Instant};

use gasho_gpui_core::bulk_update::{
    Outcome, UpdateAll, WAIT, all_note, all_title, changes_url, daemon_update_to, hub_outcome, items, targets,
    trial_label, update_outcome,
};
use gasho_gpui_core::state::{
    LatestVersions, MachineInfo, Machines, PermissionRequestInfo, ServerInfo, SessionInfo, UpdateFailure, UpdateInfo,
    UpdateProgress, UpdateRollback,
};

fn updatable() -> Option<UpdateInfo> {
    Some(UpdateInfo {
        can_update: true,
        ..UpdateInfo::default()
    })
}

fn machine(id: &str, version: &str) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: format!("{id}-name"),
        connected: true,
        daemon_version: Some(version.into()),
        update: updatable(),
        ..MachineInfo::default()
    }
}

fn latest(daemon: &str, hub: &str) -> LatestVersions {
    LatestVersions {
        daemon: Some(daemon.into()),
        hub: Some(hub.into()),
        ..LatestVersions::default()
    }
}

fn hub(version: &str) -> ServerInfo {
    ServerInfo {
        version: version.into(),
        update: updatable(),
        ..ServerInfo::default()
    }
}

fn machines(list: Vec<MachineInfo>, server: Option<ServerInfo>, latest: Option<LatestVersions>) -> Machines {
    let mut machines = Machines::default();
    machines.list = list.into();
    machines.server = server;
    machines.latest = latest;
    machines
}

#[test]
fn a_daemon_is_offered_the_latest_when_it_can_update_and_is_older() {
    let latest = latest("1.5.0", "1.4.0");
    let can = |m: &MachineInfo| daemon_update_to(m, Some(&latest));
    assert_eq!(can(&machine("m1", "1.4.9")).as_deref(), Some("1.5.0"));
    assert_eq!(can(&machine("m1", "1.5.0")), None);
    assert_eq!(can(&machine("m1", "1.10.0")), None);
    let mut unknown = machine("m1", "1.0.0");
    unknown.daemon_version = None;
    assert_eq!(can(&unknown).as_deref(), Some("1.5.0"));
    let mut offline = machine("m1", "1.0.0");
    offline.connected = false;
    assert_eq!(can(&offline), None);
    let mut cannot = machine("m1", "1.0.0");
    cannot.update = None;
    assert_eq!(can(&cannot), None);
    // A TypeScript gasho-daemon is installed again, not updated.
    assert_eq!(can(&machine("m1", "0.12.0")), None);
    let step = |step: &str| UpdateProgress {
        version: "1.5.0".into(),
        step: step.into(),
        at: 0.,
    };
    let mut busy = machine("m1", "1.0.0");
    busy.update.as_mut().unwrap().progress = Some(step("install"));
    assert_eq!(can(&busy), None);
    busy.update.as_mut().unwrap().progress = Some(step("trial"));
    assert_eq!(can(&busy).as_deref(), Some("1.5.0"));
}

#[test]
fn the_run_updates_the_daemons_that_can_and_then_the_hub() {
    let mut rolled_back = machine("m3", "1.0.0");
    rolled_back.update.as_mut().unwrap().rolled_back = Some(UpdateRollback {
        from: "1.5.0".into(),
        to: "1.0.0".into(),
        error: None,
        at: 1.,
    });
    let all = machines(
        vec![
            machine("m1", "1.0.0"),
            machine("m2", "1.5.0"),
            rolled_back,
            machine("m4", "1.2.0"),
        ],
        Some(hub("1.3.0")),
        Some(latest("1.5.0", "1.4.0")),
    );
    let list = targets(&all);
    let found: Vec<(Option<&str>, &str)> = list
        .iter()
        .map(|t| (t.machine.as_deref(), t.version.as_str()))
        .collect();
    assert_eq!(found, [(Some("m1"), "1.5.0"), (Some("m4"), "1.5.0"), (None, "1.4.0")]);
    // Nothing published, nothing to do.
    assert!(targets(&machines(vec![machine("m1", "1.0.0")], Some(hub("1.3.0")), None)).is_empty());
    // A hub that cannot update from Gasho is not in it.
    let mut stuck = hub("1.3.0");
    stuck.update = Some(UpdateInfo::default());
    let only_daemon = targets(&machines(
        vec![machine("m1", "1.0.0")],
        Some(stuck),
        Some(latest("1.5.0", "1.4.0")),
    ));
    assert_eq!(only_daemon.len(), 1);
}

fn request(id: &str) -> PermissionRequestInfo {
    serde_json::from_value(serde_json::json!({"id": id, "toolName": "Bash", "input": "{}"})).unwrap()
}

#[test]
fn the_dialog_names_each_update_and_what_waits_on_it() {
    let mut busy = machine("m1", "1.0.0");
    busy.sessions = vec![SessionInfo {
        session_id: "s1".into(),
        pending_inputs: 2,
        permission_requests: vec![
            request("p1"),
            // Read again from the session's screen after the restart.
            request("question:q1"),
        ],
        ..SessionInfo::default()
    }];
    let all = machines(vec![busy], Some(hub("1.3.0")), Some(latest("1.5.0", "1.4.0")));
    let list = items(&all, &targets(&all));
    assert_eq!(list.len(), 2);
    assert_eq!(
        (list[0].name.as_str(), list[0].from.as_deref(), list[0].to.as_str()),
        ("m1-name", Some("1.0.0"), "1.5.0")
    );
    assert_eq!((list[0].inputs, list[0].requests), (2, 1));
    assert_eq!(
        list[0].changes.as_deref(),
        Some("https://github.com/4rtofl/Gasho.Daemon/compare/daemon-v1.0.0...daemon-v1.5.0")
    );
    assert_eq!(
        (list[1].name.as_str(), list[1].from.as_deref(), list[1].to.as_str()),
        ("Gasho サーバー", Some("1.3.0"), "1.4.0")
    );
    assert_eq!(
        list[1].changes.as_deref(),
        Some("https://github.com/4rtofl/Gasho.Hub/compare/hub-v1.3.0...hub-v1.4.0")
    );
    // gasho-web's `ConfirmAll`: the version they are updated to is in the title where it is one.
    assert_eq!(
        all_note(),
        "上から順に更新します。セッションは止まりません。この画面を離れると、残りは更新しません。"
    );
    assert_eq!(all_title(&list), "2 つを更新しますか？", "to 1.5.0 and to 1.4.0");
    assert_eq!(all_title(&list[..1]), "1 つを 1.5.0 に更新しますか？");
}

#[test]
fn the_changes_of_a_typescript_version_to_a_rust_one_are_the_newer_ones_release() {
    assert_eq!(
        changes_url(false, "0.12.0", "1.2.0"),
        "https://github.com/4rtofl/Gasho.Daemon/releases/tag/daemon-v1.2.0"
    );
    assert_eq!(
        changes_url(true, "0.9.0", "0.10.0"),
        "https://github.com/4rtofl/Gasho.Legacy/compare/hub-v0.9.0...hub-v0.10.0"
    );
}

#[test]
fn a_trial_says_how_long_it_takes() {
    assert_eq!(
        trial_label(Some(120_000.)),
        "新しいバージョンを確かめています（2分ほど。起動できなければ、自動で前のバージョンに戻ります）"
    );
    assert_eq!(
        trial_label(Some(90_000.)),
        "新しいバージョンを確かめています（90秒ほど。起動できなければ、自動で前のバージョンに戻ります）"
    );
    assert_eq!(
        trial_label(None),
        "新しいバージョンを確かめています（起動できなければ、自動で前のバージョンに戻ります）"
    );
}

fn at(base: Instant, seconds: u64) -> Instant {
    base + Duration::from_secs(seconds)
}

/// The list with `id`'s machine changed.
fn with_machine(all: &Machines, id: &str, change: impl FnOnce(&mut MachineInfo)) -> Machines {
    let mut next = all.clone();
    change(next.list.iter_mut().find(|m| m.id == id).unwrap());
    next
}

#[test]
fn updates_one_after_another_waiting_for_each_and_the_hub_last() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0"), machine("m2", "1.0.0")],
        Some(hub("1.3.0")),
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    let first = run.begin_next(&start, t0).unwrap();
    assert_eq!(
        (first.machine.as_deref(), first.version.as_str()),
        (Some("m1"), "1.5.0")
    );
    // Only one at a time.
    assert!(run.begin_next(&start, t0).is_none());
    assert_eq!(run.progress(), Some((1, 3, "m1-name")));
    run.sent("r1".into());
    assert!(!run.answered("other", true, None));
    assert!(run.answered("r1", true, None));
    // Not seen to start, not on the new version: still running.
    run.observe(&start, true, at(t0, 5));
    assert!(run.begin_next(&start, at(t0, 5)).is_none());

    // It is on the new version.
    let done = with_machine(&start, "m1", |m| m.daemon_version = Some("1.5.0".into()));
    run.observe(&done, true, at(t0, 20));
    let second = run.begin_next(&done, at(t0, 20)).unwrap();
    assert_eq!(second.machine.as_deref(), Some("m2"));
    assert_eq!(run.progress().map(|p| p.0), Some(2));
    run.sent("r2".into());
    run.answered("r2", true, None);
    // m2's progress was seen and it is over: done, though the version is not what was asked.
    let working = with_machine(&done, "m2", |m| {
        m.update.as_mut().unwrap().progress = Some(UpdateProgress {
            version: "1.5.0".into(),
            step: "restart".into(),
            at: 1.,
        })
    });
    run.observe(&working, true, at(t0, 30));
    assert!(run.begin_next(&working, at(t0, 30)).is_none());
    let over = with_machine(&working, "m2", |m| m.update.as_mut().unwrap().progress = None);
    run.observe(&over, true, at(t0, 40));

    // Last, the hub: waited for until it runs the new version past its trial, over the connection it drops.
    let hub_target = run.begin_next(&over, at(t0, 40)).unwrap();
    assert_eq!((hub_target.machine, hub_target.version.as_str()), (None, "1.4.0"));
    run.sent("r3".into());
    assert!(!run.is_finished());
    run.answered("r3", true, None);
    assert!(run.waits_for_hub());
    run.observe(&over, false, at(t0, 45));
    assert!(!run.is_finished());
    let mut restarted = over.clone();
    restarted.server = Some(hub("1.4.0"));
    restarted.server.as_mut().unwrap().update.as_mut().unwrap().progress = Some(UpdateProgress {
        version: "1.4.0".into(),
        step: "trial".into(),
        at: 1.,
    });
    run.observe(&restarted, true, at(t0, 50));
    assert!(!run.is_finished());
    restarted.server = Some(hub("1.4.0"));
    run.observe(&restarted, true, at(t0, 110));
    assert!(run.is_finished());
    assert!(run.failures.is_empty());
    assert!(run.begin_next(&over, at(t0, 41)).is_none());
}

#[test]
fn a_failure_does_not_stop_the_rest() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0"), machine("m2", "1.0.0"), machine("m3", "1.0.0")],
        None,
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    // The command is refused.
    run.begin_next(&start, t0).unwrap();
    run.sent("r1".into());
    run.answered("r1", false, Some("busy"));
    assert_eq!(
        run.failures[&Some("m1".to_owned())],
        "1.5.0 への更新を始められませんでした。busy"
    );
    // The command cannot be sent.
    run.begin_next(&start, t0).unwrap();
    run.send_failed("gasho-hub に接続していません");
    assert!(run.failures[&Some("m2".to_owned())].contains("接続していません"));
    // It started and failed without changing anything: the row says why, and the run goes on.
    let target = run.begin_next(&start, t0).unwrap();
    assert_eq!(target.machine.as_deref(), Some("m3"));
    run.sent("r3".into());
    run.answered("r3", true, None);
    let failed = with_machine(&start, "m3", |m| {
        m.update.as_mut().unwrap().failed = Some(UpdateFailure {
            version: "1.5.0".into(),
            error: "no".into(),
            at: 9.,
        })
    });
    run.observe(&failed, true, at(t0, 3));
    assert!(run.is_finished());
    assert_eq!(run.failures.len(), 2);
}

#[test]
fn goes_on_after_ten_minutes_and_skips_what_changed_meanwhile() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0"), machine("m2", "1.0.0"), machine("m3", "1.0.0")],
        None,
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    run.begin_next(&start, t0).unwrap();
    run.sent("r1".into());
    run.answered("r1", true, None);
    run.observe(&start, true, t0 + WAIT - Duration::from_secs(1));
    assert!(run.begin_next(&start, t0 + WAIT).is_none());
    run.observe(&start, true, t0 + WAIT);
    assert!(run.failures[&Some("m1".to_owned())].contains("10分たっても"));

    // m2 was updated by its own row, and m3 was removed, while it waited.
    let mut now = start.clone();
    now.list.retain(|m| m.id != "m3");
    now.list.iter_mut().find(|m| m.id == "m2").unwrap().daemon_version = Some("1.5.0".into());
    assert!(run.begin_next(&now, t0 + WAIT).is_none());
    assert!(run.is_finished());
}

// gasho-web's `updateHub`: the Gasho server updated by its own row meanwhile is not updated again as its turn comes.
#[test]
fn the_hub_is_left_when_it_needs_no_update_as_its_turn_comes() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0")],
        Some(hub("1.3.0")),
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    run.begin_next(&start, t0).unwrap();
    run.sent("r1".into());
    run.answered("r1", true, None);
    let mut done = with_machine(&start, "m1", |m| m.daemon_version = Some("1.5.0".into()));
    done.server = Some(hub("1.4.0"));
    run.observe(&done, true, at(t0, 20));
    assert!(run.begin_next(&done, at(t0, 20)).is_none());
    assert!(run.is_finished());
    assert!(run.failures.is_empty());
}

// gasho-web's `endWaits`: a lost connection fails the command whose answer it waited for, as it may have run, and
// leaves the rest of the run, the update waited for included, to go on.
#[test]
fn a_lost_connection_ends_only_the_wait_for_an_answer() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0"), machine("m2", "1.0.0"), machine("m3", "1.0.0")],
        None,
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    run.begin_next(&start, t0).unwrap();
    run.sent("r1".into());
    run.connection_lost();
    assert_eq!(
        run.failures[&Some("m1".to_owned())],
        "1.5.0 への更新を始められませんでした。Gasho サーバーとの接続が切れたので、結果が分かりません。"
    );
    assert!(!run.answered("r1", true, None));

    let second = run.begin_next(&start, t0).unwrap();
    assert_eq!(second.machine.as_deref(), Some("m2"));
    run.sent("r2".into());
    run.answered("r2", true, None);
    run.connection_lost();
    assert_eq!(run.failures.len(), 1);
    assert_eq!(run.progress(), Some((2, 3, "m2-name")));
    let done = with_machine(&start, "m2", |m| m.daemon_version = Some("1.5.0".into()));
    run.observe(&done, true, at(t0, 30));
    let third = run.begin_next(&done, at(t0, 30)).unwrap();
    assert_eq!(third.machine.as_deref(), Some("m3"));
}

#[test]
fn leaving_the_screen_leaves_the_rest() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0"), machine("m2", "1.0.0")],
        None,
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    run.begin_next(&start, t0).unwrap();
    run.cancel();
    assert!(run.is_finished());
    assert!(run.begin_next(&start, t0).is_none());
}

// gasho-web's `useUpdateAll` keeps the failures in the screen, and they go with it.
#[test]
fn leaving_the_screen_forgets_what_failed() {
    let t0 = Instant::now();
    let start = machines(
        vec![machine("m1", "1.0.0"), machine("m2", "1.0.0")],
        None,
        Some(latest("1.5.0", "1.4.0")),
    );
    let mut run = UpdateAll::new(targets(&start));
    run.begin_next(&start, t0).unwrap();
    run.send_failed("つながっていません");
    assert_eq!(run.failures.len(), 1);
    run.cancel();
    assert!(run.failures.is_empty());
}

#[test]
fn tells_how_an_update_stands() {
    let latest_m = |f: &dyn Fn(&mut MachineInfo)| {
        let mut m = machine("m1", "1.0.0");
        f(&mut m);
        m
    };
    assert_eq!(update_outcome(None, "1.5.0", None, false), Outcome::Gone);
    assert_eq!(
        update_outcome(Some(&latest_m(&|_| {})), "1.5.0", None, false),
        Outcome::Running
    );
    assert_eq!(
        update_outcome(Some(&latest_m(&|_| {})), "1.5.0", None, true),
        Outcome::Done
    );
    assert_eq!(
        update_outcome(
            Some(&latest_m(&|m| m.daemon_version = Some("1.5.0".into()))),
            "1.5.0",
            None,
            false
        ),
        Outcome::Done
    );
    let offline = latest_m(&|m| m.connected = false);
    assert_eq!(update_outcome(Some(&offline), "1.5.0", None, true), Outcome::Running);
    let failed = |at: f64| {
        latest_m(&move |m| {
            m.update.as_mut().unwrap().failed = Some(UpdateFailure {
                version: "1.5.0".into(),
                error: String::new(),
                at,
            })
        })
    };
    // A failure shown before the update began is not this one's.
    assert_eq!(
        update_outcome(Some(&failed(7.)), "1.5.0", Some(7.), false),
        Outcome::Running
    );
    assert_eq!(
        update_outcome(Some(&failed(8.)), "1.5.0", Some(7.), false),
        Outcome::Failed
    );
    assert_eq!(update_outcome(Some(&failed(8.)), "1.5.0", None, false), Outcome::Failed);
    // Restarting is not over; the trial is.
    let step = |step: &str| {
        latest_m(&|m| {
            m.update.as_mut().unwrap().progress = Some(UpdateProgress {
                version: "1.5.0".into(),
                step: step.into(),
                at: 0.,
            })
        })
    };
    assert_eq!(
        update_outcome(Some(&step("restart")), "1.5.0", None, true),
        Outcome::Running
    );
    assert_eq!(update_outcome(Some(&step("trial")), "1.5.0", None, true), Outcome::Done);
}

#[test]
fn the_hub_update_has_failed_once_it_fails_or_goes_back_anew() {
    let mut server = hub("1.3.0");
    assert_eq!(
        hub_outcome(Some(&server), true, "1.4.0", (None, None)),
        Outcome::Running
    );
    assert_eq!(
        hub_outcome(Some(&server), false, "1.4.0", (None, None)),
        Outcome::Running
    );
    server.update.as_mut().unwrap().rolled_back = Some(UpdateRollback {
        from: "1.4.0".into(),
        to: "1.3.0".into(),
        error: None,
        at: 5.,
    });
    assert_eq!(
        hub_outcome(Some(&server), true, "1.4.0", (None, Some(5.))),
        Outcome::Running
    );
    assert_eq!(hub_outcome(Some(&server), true, "1.4.0", (None, None)), Outcome::Failed);
    server.update.as_mut().unwrap().rolled_back = None;
    server.update.as_mut().unwrap().failed = Some(UpdateFailure {
        version: "1.4.0".into(),
        error: "no".into(),
        at: 7.,
    });
    assert_eq!(hub_outcome(Some(&server), true, "1.4.0", (None, None)), Outcome::Failed);
}
