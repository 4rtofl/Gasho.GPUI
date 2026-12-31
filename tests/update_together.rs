// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「すべて更新」 of the 端末 screen in Gasho Canary (4rtofl/Gasho.GPUI#1060): the Gasho server, the working servers, the
//! Senjus and this app are counted, named and updated at once, and a run of them always ends.

#![cfg(feature = "canary")]

use std::time::{Duration, Instant};

use gasho_gpui::bulk_update::WAIT;
use gasho_gpui::devices_cards::{Summary, SummaryMark};
use gasho_gpui::state::{ClientToHub, LatestVersions, MachineInfo, Machines, SenjuInfo, result_lost};
use gasho_gpui::trial::update_together::{
    ANSWER_WAIT, AppStand, End, Kind, Run, SENJU_ANSWER_WAIT, Stand, Target, names, senju_targets, senju_update_to,
    summary, targets,
};
use serde_json::{Value, json};

const NEW: &str = "1.134.0";

fn machine(id: &str, name: &str, version: &str, update: Value) -> Value {
    json!({"id": id, "name": name, "connected": true, "daemonVersion": version, "update": update})
}

fn senju(id: &str, name: &str, version: &str, update: Option<Value>) -> Value {
    let mut senju = json!({"id": id, "name": name, "connected": true, "version": version});
    if let Some(update) = update {
        senju["update"] = update;
    }
    senju
}

fn can() -> Value {
    json!({"canUpdate": true})
}

/// The Gasho server 1.133.1, the working servers build and mac-studio 1.133.2, and the Senju 机の Windows 1.133.0,
/// all updatable, with 1.134.0 out for each: the prototype's.
fn all_older() -> Machines {
    let mut machines = Machines::default();
    machines.received = true;
    machines.server = serde_json::from_value(json!({"version": "1.133.1", "update": can()})).unwrap();
    let list: Vec<MachineInfo> = vec![
        serde_json::from_value(machine("build", "build", "1.133.2", can())).unwrap(),
        serde_json::from_value(machine("studio", "mac-studio", "1.133.2", can())).unwrap(),
    ];
    machines.list = list.into();
    machines.senju = Some(vec![
        serde_json::from_value(senju("desk", "机の Windows", "1.133.0", Some(can()))).unwrap(),
    ]);
    machines.latest = serde_json::from_value(json!({"daemon": NEW, "hub": NEW, "senju": NEW})).unwrap();
    machines
}

fn app() -> Option<(&'static str, &'static str)> {
    Some(("1.133.4", NEW))
}

fn daemon<'a>(machines: &'a mut Machines, id: &str) -> &'a mut MachineInfo {
    let at = machines.list.iter().position(|m| m.id == id).expect("listed");
    &mut machines.list[at]
}

fn desk(machines: &mut Machines) -> &mut SenjuInfo {
    &mut machines.senju.as_mut().expect("told")[0]
}

fn progress(step: &str) -> Value {
    json!({"canUpdate": true, "progress": {"version": NEW, "step": step, "at": 1.0}})
}

fn stands(run: &Run) -> Vec<Stand> {
    run.rows().map(|(_, stand)| stand.clone()).collect()
}

fn stand(run: &Run, kind: &Kind) -> Stand {
    (run.rows().find(|(target, _)| target.kind == *kind))
        .map(|(_, stand)| stand.clone())
        .expect("a target of the run")
}

fn label(run: &Run, kind: &Kind) -> String {
    match stand(run, kind) {
        Stand::Running { label, .. } => label,
        other => panic!("{kind:?} is under way, not {other:?}"),
    }
}

/// A run of everything, every command sent and answered that the update began.
fn started(machines: &Machines, now: Instant) -> Run {
    let mut run = Run::new(targets(machines, app()), machines, now);
    for (i, target) in run.to_send().into_iter().enumerate() {
        run.sent(&target.kind, format!("r{i}"), now);
        assert_eq!(run.answered(&format!("r{i}"), true, None), Some((target.kind, true)));
    }
    run
}

fn says(mark: SummaryMark, title: &str, sub: Option<&str>, update: bool, check: bool) -> Summary {
    Summary {
        mark,
        title: title.into(),
        sub: sub.map(str::to_owned),
        bar: None,
        update,
        check,
    }
}

// 通信の形: `latest.senju`, `SenjuInfo.update` and `senju.update`, as the parent issue has them.
#[test]
fn the_messages_of_a_senju_s_update_are_read_and_written_as_agreed() {
    let latest: LatestVersions = serde_json::from_value(json!({"daemon": "1.2.0", "senju": "1.3.0"})).unwrap();
    assert_eq!(latest.senju.as_deref(), Some("1.3.0"));
    let older: LatestVersions = serde_json::from_value(json!({"daemon": "1.2.0"})).unwrap();
    assert_eq!(older.senju, None);

    let told: SenjuInfo = serde_json::from_value(senju(
        "d1",
        "desk",
        "1.2.0",
        Some(json!({
            "canUpdate": false, "reason": "パッケージで入れたものは、Gasho から更新できません。",
            "progress": {"version": "1.3.0", "step": "install", "at": 5},
            "failed": {"version": "1.3.0", "error": "sha256", "at": 6},
            "rolledBack": {"from": "1.3.0", "to": "1.2.0", "at": 7}
        })),
    ))
    .unwrap();
    let update = told.update.expect("told");
    assert!(!update.can_update);
    assert_eq!(
        update.reason.as_deref(),
        Some("パッケージで入れたものは、Gasho から更新できません。")
    );
    assert_eq!(
        update.progress.map(|p| (p.version, p.step, p.at)),
        Some(("1.3.0".into(), "install".into(), 5.))
    );
    assert_eq!(
        update.failed.map(|f| (f.version, f.error, f.at)),
        Some(("1.3.0".into(), "sha256".into(), 6.))
    );
    assert_eq!(
        update.rolled_back.map(|r| (r.from, r.to, r.error, r.at)),
        Some(("1.3.0".into(), "1.2.0".into(), None, 7.))
    );
    let older: SenjuInfo = serde_json::from_value(senju("d1", "desk", "1.2.0", None)).unwrap();
    assert_eq!(older.update, None);

    let sent = ClientToHub::SenjuUpdate {
        request_id: "r1".into(),
        device: "d1".into(),
        version: "1.3.0".into(),
    };
    assert_eq!(
        serde_json::to_value(&sent).unwrap(),
        json!({"type": "senju.update", "requestId": "r1", "device": "d1", "version": "1.3.0"})
    );
}

// 完了の条件 1.
#[test]
fn the_sentence_names_and_counts_all_that_can_be_updated() {
    let machines = all_older();
    let all = targets(&machines, app());
    assert_eq!(
        all.iter()
            .map(|t| (t.kind.clone(), t.name.as_str()))
            .collect::<Vec<_>>(),
        [
            (Kind::Hub, "Gasho サーバー"),
            (Kind::Daemon("build".into()), "build"),
            (Kind::Daemon("studio".into()), "mac-studio"),
            (Kind::Senju("desk".into()), "机の Windows"),
            (Kind::App, "GPUI"),
        ],
        "in the order the dialog and the panel list them"
    );
    assert_eq!(
        all.iter()
            .map(|t| (t.from.as_deref(), t.to.as_str()))
            .collect::<Vec<_>>(),
        [
            (Some("1.133.1"), NEW),
            (Some("1.133.2"), NEW),
            (Some("1.133.2"), NEW),
            (Some("1.133.0"), NEW),
            (Some("1.133.4"), NEW),
        ]
    );
    assert_eq!(names(&all), "Gasho サーバー・working server 2 台・Senju 1 台・GPUI");

    // What the sentence says of the Gasho server and the working servers alone, as before.
    let base = says(
        SummaryMark::Up,
        "1.134.0 が出ています",
        Some("Gasho サーバー・working server 2 台を更新できます"),
        true,
        true,
    );
    assert_eq!(
        summary(base.clone(), &all, false),
        says(
            SummaryMark::Up,
            "1.134.0 が出ています",
            Some("Gasho サーバー・working server 2 台・Senju 1 台・GPUI を更新できます"),
            true,
            true
        )
    );
    // With no space before 「を」 after a name that does not end in Latin letters.
    assert_eq!(
        summary(base.clone(), &all[..4], false).sub.as_deref(),
        Some("Gasho サーバー・working server 2 台・Senju 1 台を更新できます")
    );
    // Some are updated by a command on their machine: the sentence goes on saying so, and still offers the rest.
    let by_command = says(
        SummaryMark::Up,
        "1.134.0 が出ています",
        Some("working server 1 台は、そのマシンでコマンドを実行して更新します"),
        true,
        true,
    );
    assert_eq!(summary(by_command.clone(), &all, true), by_command);
    // Nothing to update: as it was.
    let latest = says(SummaryMark::Latest, "すべて最新です", Some("1.134.0"), false, true);
    assert_eq!(summary(latest.clone(), &[], false), latest);
}

// 完了の条件 16 (what the sidebar's mark goes by) and the sentence of a Senju alone.
#[test]
fn a_senju_alone_with_a_newer_version_is_offered() {
    let mut machines = all_older();
    machines.latest = serde_json::from_value(json!({"daemon": "1.133.2", "hub": "1.133.1", "senju": NEW})).unwrap();
    let only = targets(&machines, None);
    assert_eq!(only.len(), 1);
    assert_eq!(only[0].kind, Kind::Senju("desk".into()));
    assert_eq!(senju_targets(&machines), only);
    let latest = says(
        SummaryMark::Latest,
        "すべて最新です",
        Some("1.133.1・たった今に調べました"),
        false,
        true,
    );
    assert_eq!(
        summary(latest, &only, false),
        says(
            SummaryMark::Up,
            "1.134.0 が出ています",
            Some("Senju 1 台を更新できます"),
            true,
            true
        )
    );
    // What went wrong elsewhere stays said, with 「すべて更新」 beside it.
    let warn = says(
        SummaryMark::Warn,
        "Codex にログインしていません",
        Some("build で Codex を使えません"),
        false,
        true,
    );
    let with_update = summary(warn.clone(), &only, false);
    assert_eq!(
        (with_update.title.as_str(), with_update.update),
        (warn.title.as_str(), true)
    );
    // While an update runs or the Gasho server cannot be reached, nothing is offered.
    for mark in [SummaryMark::Busy, SummaryMark::Off] {
        let base = says(mark, "…", None, false, false);
        assert_eq!(summary(base.clone(), &only, false), base);
    }
}

// 完了の条件 12・13.
#[test]
fn a_senju_is_offered_an_update_only_where_it_and_the_gasho_server_take_it() {
    let machines = all_older();
    let latest = machines.latest.clone();
    let offered = |senju: &SenjuInfo, latest: Option<&LatestVersions>| senju_update_to(senju, latest);
    let desk = machines.senju.as_ref().unwrap()[0].clone();
    assert_eq!(offered(&desk, latest.as_ref()).as_deref(), Some(NEW));

    // A gasho-senju that does not tell `update`.
    let mut older = desk.clone();
    older.update = None;
    assert_eq!(offered(&older, latest.as_ref()), None);
    // A Gasho server that does not tell `latest.senju`.
    let no_latest: LatestVersions = serde_json::from_value(json!({"daemon": NEW, "hub": NEW})).unwrap();
    assert_eq!(offered(&desk, Some(&no_latest)), None);
    assert_eq!(offered(&desk, None), None);
    // One that cannot be updated from Gasho, one not connected, one already updating, and one not older.
    let mut cannot = desk.clone();
    cannot.update = serde_json::from_value(json!({"canUpdate": false, "reason": "…"})).unwrap();
    assert_eq!(offered(&cannot, latest.as_ref()), None);
    let mut offline = desk.clone();
    offline.connected = false;
    assert_eq!(offered(&offline, latest.as_ref()), None);
    let mut updating = desk.clone();
    updating.update = serde_json::from_value(progress("install")).unwrap();
    assert_eq!(offered(&updating, latest.as_ref()), None);
    let mut same = desk.clone();
    same.version = Some(NEW.into());
    assert_eq!(offered(&same, latest.as_ref()), None);

    // Neither is counted by 「すべて更新」.
    let mut machines = all_older();
    desk_of(&mut machines).update = None;
    assert!(senju_targets(&machines).is_empty());
    assert_eq!(targets(&machines, None).len(), 3);
    let mut machines = all_older();
    machines.latest = Some(no_latest);
    assert!(senju_targets(&machines).is_empty());
    // One that went back by itself from that very version is left to its own card.
    let mut machines = all_older();
    desk_of(&mut machines).update =
        serde_json::from_value(json!({"canUpdate": true, "rolledBack": {"from": NEW, "to": "1.133.0", "at": 1.0}}))
            .unwrap();
    assert!(senju_targets(&machines).is_empty());
}

fn desk_of(machines: &mut Machines) -> &mut SenjuInfo {
    desk(machines)
}

// 完了の条件 3.
#[test]
fn every_command_is_to_be_sent_at_the_start_without_waiting_for_another() {
    let machines = all_older();
    let now = Instant::now();
    let run = Run::new(targets(&machines, app()), &machines, now);
    assert_eq!(
        run.to_send().into_iter().map(|t| t.kind).collect::<Vec<_>>(),
        [
            Kind::Hub,
            Kind::Daemon("build".into()),
            Kind::Daemon("studio".into()),
            Kind::Senju("desk".into()),
        ],
        "all but this app, which the screen downloads itself"
    );
    assert!(run.has_app());
    assert_eq!(run.finished(), (0, 5));
    assert_eq!(run.end(), None);

    // Sent, none is sent again, though none is answered or done yet.
    let mut run = run;
    for (i, target) in run.to_send().into_iter().enumerate() {
        run.sent(&target.kind, format!("r{i}"), now);
    }
    assert!(run.to_send().is_empty());
    assert_eq!(run.finished(), (0, 5));
}

// 完了の条件 4・6: each line's step, and this app waiting for the rest.
#[test]
fn each_target_is_followed_by_its_own_steps_and_the_app_waits_for_the_rest() {
    let mut machines = all_older();
    let now = Instant::now();
    let mut run = started(&machines, now);
    for label in stands(&run) {
        assert_eq!(
            label,
            Stand::Running {
                label: "更新を始めています".into(),
                done: 0.
            }
        );
    }

    machines.server = serde_json::from_value(json!({"version": "1.133.1", "update": progress("drain")})).unwrap();
    daemon(&mut machines, "build").update = serde_json::from_value(progress("check")).unwrap();
    daemon(&mut machines, "studio").update = serde_json::from_value(progress("wait")).unwrap();
    desk(&mut machines).update = serde_json::from_value(progress("install")).unwrap();
    run.observe(&machines, true, Some(&AppStand::Downloading(0.42)), now);
    assert_eq!(label(&run, &Kind::Hub), "処理中の命令が終わるのを待っています");
    assert_eq!(label(&run, &Kind::Daemon("build".into())), "起動できるか確かめています");
    assert_eq!(
        label(&run, &Kind::Daemon("studio".into())),
        "送るのを待っている入力を、送り終えるまで待っています"
    );
    assert_eq!(
        label(&run, &Kind::Senju("desk".into())),
        "新しいバージョンを取り込んでいます"
    );
    assert_eq!(label(&run, &Kind::App), "1.134.0 をダウンロードしています（42%）");
    let done = |run: &Run, kind: &Kind| match stand(run, kind) {
        Stand::Running { done, .. } => done,
        other => panic!("{other:?}"),
    };
    assert_eq!(done(&run, &Kind::Hub), 2. / 5.);
    assert_eq!(done(&run, &Kind::Daemon("build".into())), 1. / 5.);
    assert_eq!(done(&run, &Kind::Senju("desk".into())), 0.);

    // The Senju and build are done; this app is downloaded and checked, and waits.
    desk(&mut machines).update = serde_json::from_value(can()).unwrap();
    desk(&mut machines).version = Some(NEW.into());
    daemon(&mut machines, "build").update = serde_json::from_value(can()).unwrap();
    daemon(&mut machines, "build").daemon_version = Some(NEW.into());
    run.observe(&machines, true, Some(&AppStand::Checking), now);
    assert_eq!(label(&run, &Kind::App), "1.134.0 を確かめています…");
    run.observe(&machines, true, Some(&AppStand::Ready), now);
    assert_eq!(stand(&run, &Kind::Senju("desk".into())), Stand::Done);
    assert_eq!(stand(&run, &Kind::Daemon("build".into())), Stand::Done);
    assert_eq!(stand(&run, &Kind::App), Stand::Ready);
    assert_eq!(run.finished(), (3, 5), "this app counts once it is ready");
    assert_eq!(run.end(), None, "the Gasho server and mac-studio are still under way");

    // A new version on trial is still under way: one that stops goes back by itself.
    daemon(&mut machines, "studio").update = serde_json::from_value(progress("trial")).unwrap();
    daemon(&mut machines, "studio").daemon_version = Some(NEW.into());
    machines.server = serde_json::from_value(json!({"version": NEW, "update": progress("trial")})).unwrap();
    run.observe(&machines, true, Some(&AppStand::Ready), now);
    assert_eq!(label(&run, &Kind::Hub), "新しいバージョンを確かめています");
    assert_eq!(
        label(&run, &Kind::Daemon("studio".into())),
        "新しいバージョンを確かめています"
    );
    assert_eq!(run.end(), None);

    // Past their trials: all the rest are done, and this app is opened again last.
    daemon(&mut machines, "studio").update = serde_json::from_value(can()).unwrap();
    machines.server = serde_json::from_value(json!({"version": NEW, "update": can()})).unwrap();
    run.observe(&machines, true, Some(&AppStand::Ready), now);
    assert_eq!(run.finished(), (5, 5));
    assert_eq!(run.end(), Some(End::AppReady));
    assert!(run.gave_up().is_empty());
}

// 完了の条件 10: with this app not among them, a run of which all went well is done.
#[test]
fn a_run_without_the_app_is_done_once_all_are() {
    let mut machines = all_older();
    let now = Instant::now();
    let mut run = Run::new(targets(&machines, None), &machines, now);
    assert!(!run.has_app());
    for (i, target) in run.to_send().into_iter().enumerate() {
        run.sent(&target.kind, format!("r{i}"), now);
        run.answered(&format!("r{i}"), true, None);
    }
    machines.server = serde_json::from_value(json!({"version": NEW, "update": can()})).unwrap();
    for id in ["build", "studio"] {
        daemon(&mut machines, id).daemon_version = Some(NEW.into());
    }
    run.observe(&machines, true, None, now);
    assert_eq!(run.end(), None, "the Senju is still to be done");
    desk(&mut machines).version = Some(NEW.into());
    run.observe(&machines, true, None, now);
    assert_eq!(run.end(), Some(End::Done));
}

// 完了の条件 9.
#[test]
fn one_that_fails_does_not_stop_the_rest_and_the_run_ends_telling_why() {
    let mut machines = all_older();
    // A failure of an earlier update is not this run's.
    daemon(&mut machines, "build").update =
        serde_json::from_value(json!({"canUpdate": true, "failed": {"version": NEW, "error": "前の失敗", "at": 1.0}}))
            .unwrap();
    let now = Instant::now();
    let mut run = started(&machines, now);
    run.observe(&machines, true, Some(&AppStand::Downloading(0.)), now);
    assert!(matches!(
        stand(&run, &Kind::Daemon("build".into())),
        Stand::Running { .. }
    ));

    daemon(&mut machines, "studio").update = serde_json::from_value(json!({
        "canUpdate": true, "failed": {"version": NEW, "error": "起動を確かめられませんでした", "at": 9.0}
    }))
    .unwrap();
    run.observe(&machines, true, Some(&AppStand::Downloading(0.5)), now);
    assert_eq!(
        stand(&run, &Kind::Daemon("studio".into())),
        Stand::Failed("1.134.0 への更新に失敗しました（起動を確かめられませんでした）。何も変えていません。".into())
    );
    assert_eq!(run.end(), None, "the rest go on");

    // A Senju whose new version did not start went back by itself.
    desk(&mut machines).update =
        serde_json::from_value(json!({"canUpdate": true, "rolledBack": {"from": NEW, "to": "1.133.0", "at": 9.0}}))
            .unwrap();
    machines.server = serde_json::from_value(json!({"version": NEW, "update": can()})).unwrap();
    daemon(&mut machines, "build").update = serde_json::from_value(can()).unwrap();
    daemon(&mut machines, "build").daemon_version = Some(NEW.into());
    run.observe(&machines, true, Some(&AppStand::Ready), now);
    assert_eq!(
        stand(&run, &Kind::Senju("desk".into())),
        Stand::Failed("1.134.0 が起動しなかったので、1.133.0 に自動で戻しました。".into())
    );
    assert_eq!(stand(&run, &Kind::Hub), Stand::Done);
    assert_eq!(stand(&run, &Kind::Daemon("build".into())), Stand::Done);
    assert_eq!(
        run.end(),
        Some(End::Failed {
            count: 2,
            app_ready: true
        }),
        "this app is not opened again by itself"
    );
    assert!(run.gave_up().is_empty(), "their own cards say why, as before");

    // One whose update could not be started is told with what the Gasho server said, and its card says it later.
    let machines = all_older();
    let mut run = Run::new(targets(&machines, None), &machines, now);
    for (i, target) in run.to_send().into_iter().enumerate() {
        run.sent(&target.kind, format!("r{i}"), now);
    }
    assert_eq!(
        run.answered("r1", false, Some("ほかの更新が進んでいます。")),
        Some((Kind::Daemon("build".into()), false))
    );
    assert_eq!(run.answered("unknown", true, None), None);
    let why = "1.134.0 への更新を始められませんでした。ほかの更新が進んでいます。";
    assert_eq!(stand(&run, &Kind::Daemon("build".into())), Stand::Failed(why.into()));
    assert_eq!(run.gave_up(), [(Kind::Daemon("build".into()), why.to_owned())]);
    // This app's own failure, with no other left.
    let mut alone = Run::new(targets(&Machines::default(), app()), &Machines::default(), now);
    alone.observe(
        &Machines::default(),
        true,
        Some(&AppStand::Failed("ダウンロードが途中で切れました".into())),
        now,
    );
    assert_eq!(
        alone.end(),
        Some(End::Failed {
            count: 1,
            app_ready: false
        })
    );
}

// 完了の条件 14.
#[test]
fn the_run_goes_on_while_the_gasho_server_restarts_and_follows_the_rest_once_connected_again() {
    let mut machines = all_older();
    let now = Instant::now();
    let mut run = Run::new(targets(&machines, None), &machines, now);
    for (i, target) in run.to_send().into_iter().enumerate() {
        run.sent(&target.kind, format!("r{i}"), now);
    }
    // The Gasho server answered its own command and restarts before the others' answers come.
    assert!(run.answered("r0", true, None).is_some());
    machines.server = serde_json::from_value(json!({"version": "1.133.1", "update": progress("restart")})).unwrap();
    run.observe(&machines, true, None, now);
    run.connection_lost();
    let later = now + Duration::from_secs(60);
    run.observe(&machines, false, None, later);
    assert_eq!(run.end(), None, "nothing is given up while the connection is away");
    assert_eq!(label(&run, &Kind::Hub), "切り替えて、起動し直しています");
    assert_eq!(run.finished(), (0, 4));

    // Connected again: the Gasho server runs the new version, build is seen updating, the Senju is done already.
    machines.server = serde_json::from_value(json!({"version": NEW, "update": can()})).unwrap();
    daemon(&mut machines, "build").update = serde_json::from_value(progress("restart")).unwrap();
    desk(&mut machines).version = Some(NEW.into());
    run.observe(&machines, true, None, later);
    assert_eq!(stand(&run, &Kind::Hub), Stand::Done);
    assert_eq!(stand(&run, &Kind::Senju("desk".into())), Stand::Done);
    assert_eq!(
        label(&run, &Kind::Daemon("build".into())),
        "切り替えて、動かし直しています"
    );
    assert_eq!(run.finished(), (2, 4));

    // mac-studio shows no sign of its update: its answer was lost with the connection.
    run.observe(&machines, true, None, later + ANSWER_WAIT - Duration::from_secs(1));
    assert!(matches!(
        stand(&run, &Kind::Daemon("studio".into())),
        Stand::Running { .. }
    ));
    run.observe(&machines, true, None, later + ANSWER_WAIT);
    let why = format!("1.134.0 への更新を始められませんでした。{}", result_lost());
    assert_eq!(stand(&run, &Kind::Daemon("studio".into())), Stand::Failed(why.clone()));
    assert_eq!(run.gave_up(), [(Kind::Daemon("studio".into()), why)]);
    assert!(matches!(
        stand(&run, &Kind::Daemon("build".into())),
        Stand::Running { .. }
    ));
}

// 完了の条件 15.
#[test]
fn one_not_done_in_ten_minutes_is_given_up_so_that_the_run_ends() {
    let mut machines = all_older();
    let now = Instant::now();
    let mut run = started(&machines, now);
    machines.server = serde_json::from_value(json!({"version": NEW, "update": can()})).unwrap();
    for id in ["build", "studio"] {
        daemon(&mut machines, id).daemon_version = Some(NEW.into());
    }
    // The Senju stays at its restart.
    desk(&mut machines).update = serde_json::from_value(progress("restart")).unwrap();
    desk(&mut machines).connected = false;
    run.observe(
        &machines,
        true,
        Some(&AppStand::Ready),
        now + WAIT - Duration::from_secs(1),
    );
    assert_eq!(run.end(), None);
    assert_eq!(
        label(&run, &Kind::Senju("desk".into())),
        "切り替えて、動かし直しています"
    );
    run.observe(&machines, true, Some(&AppStand::Ready), now + WAIT);
    let why = "1.134.0 への更新が10分たっても終わらないので、待つのをやめました。";
    assert_eq!(stand(&run, &Kind::Senju("desk".into())), Stand::Failed(why.into()));
    assert_eq!(
        run.end(),
        Some(End::Failed {
            count: 1,
            app_ready: true
        })
    );
    assert_eq!(run.gave_up(), [(Kind::Senju("desk".into()), why.to_owned())]);

    // A command never answered, with no sign of its update, is given up sooner.
    let machines = all_older();
    let mut run = Run::new(targets(&machines, None), &machines, now);
    for (i, target) in run.to_send().into_iter().enumerate() {
        run.sent(&target.kind, format!("r{i}"), now);
    }
    run.observe(&machines, true, None, now + ANSWER_WAIT);
    // The Gasho server waits a minute for a gasho-senju to say it began: its answer is waited for longer.
    assert!(matches!(
        stand(&run, &Kind::Senju("desk".into())),
        Stand::Running { .. }
    ));
    assert_eq!(run.finished(), (3, 4));
    run.observe(&machines, true, None, now + SENJU_ANSWER_WAIT);
    assert_eq!(
        run.end(),
        Some(End::Failed {
            count: 4,
            app_ready: false
        })
    );
    assert_eq!(
        stand(&run, &Kind::Hub),
        Stand::Failed("1.134.0 への更新を始められませんでした。応答がありませんでした。".into())
    );
    // A target gone from the list meanwhile.
    let mut machines = all_older();
    let mut run = started(&machines, now);
    machines.list = Vec::<MachineInfo>::new().into();
    run.observe(&machines, true, None, now);
    assert_eq!(
        stand(&run, &Kind::Daemon("build".into())),
        Stand::Failed("登録が取り消されたので、更新できませんでした。".into())
    );
    let _: Vec<Target> = run.targets();
}
