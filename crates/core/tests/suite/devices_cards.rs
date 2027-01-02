// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::collections::HashMap;
use std::time::Instant;

use gasho_gpui_core::bulk_update::{UpdateAll, targets};
use gasho_gpui_core::devices_cards::*;
use gasho_gpui_core::state::{
    AgentInfo, DbWriteFailure, LatestVersions, MachineInfo, Machines, ServerInfo, UpdateFailure, UpdateInfo,
    UpdateProgress, UpdateRollback,
};

const NOW: f64 = 1_800_000_000_000.;
const MINUTE: f64 = 60_000.;

fn updatable() -> Option<UpdateInfo> {
    Some(UpdateInfo {
        can_update: true,
        ..UpdateInfo::default()
    })
}

fn machine(id: &str, version: &str) -> MachineInfo {
    MachineInfo {
        id: id.into(),
        name: id.into(),
        connected: true,
        daemon_version: Some(version.into()),
        update: updatable(),
        ..MachineInfo::default()
    }
}

fn update(m: &mut MachineInfo) -> &mut UpdateInfo {
    m.update.as_mut().unwrap()
}

fn hub(version: &str) -> ServerInfo {
    ServerInfo {
        version: version.into(),
        update: updatable(),
        ..ServerInfo::default()
    }
}

fn latest(daemon: &str, hub: &str) -> LatestVersions {
    LatestVersions {
        daemon: Some(daemon.into()),
        hub: Some(hub.into()),
        ..LatestVersions::default()
    }
}

fn progress(version: &str, step: &str, at: f64) -> Option<UpdateProgress> {
    Some(UpdateProgress {
        version: version.into(),
        step: step.into(),
        at,
    })
}

/// What the screen knows of a part: the latest versions, and nothing of 「すべて更新」.
fn knowing(latest: Option<&LatestVersions>) -> PartOf<'_> {
    PartOf {
        latest,
        to: None,
        started: None,
        failure: None,
    }
}

/// `text` as the app built says it: 「端末」 of Gasho Canary calls the Gasho server 「中継サーバー」 and a working server
/// 「マシン」 (4rtofl/Gasho.GPUI#1268), and Gasho's is as it was.
fn called(text: &str) -> String {
    if cfg!(feature = "canary") {
        (text.replace("この Gasho サーバー", "この中継サーバー"))
            .replace("Gasho サーバー", "中継サーバー")
            .replace("working server の", "マシンの")
            .replace("working server", "マシン")
    } else {
        text.to_owned()
    }
}

fn hub_card() -> Part {
    Part {
        name: called("Gasho サーバー"),
        ..Part::default()
    }
}

fn machine_card(id: &str) -> Part {
    Part {
        machine: Some(id.into()),
        name: id.into(),
        ..Part::default()
    }
}

fn updating(version: &str, label: &'static str, done: f64) -> Option<Updating> {
    Some(Updating {
        version: version.into(),
        label: label.into(),
        done,
    })
}

/// The sentence of connected parts, with nothing else to tell.
fn of(parts: &[Part]) -> SummaryOf<'_> {
    SummaryOf {
        parts,
        run: None,
        connected: true,
        latest: None,
        logins: &[],
        db_failing: false,
        version: None,
        app: None,
    }
}

fn with_latest<'a>(latest: &'a LatestVersions, parts: &'a [Part]) -> SummaryOf<'a> {
    SummaryOf {
        latest: Some(latest),
        ..of(parts)
    }
}

/// The sentence while 「すべて更新」 updates the `index`th of `total`.
fn running<'a>(
    parts: &'a [Part],
    machine: Option<&'a str>,
    name: &'a str,
    index: usize,
    total: usize,
) -> SummaryOf<'a> {
    SummaryOf {
        run: Some(Run {
            machine,
            name,
            index,
            total,
        }),
        ..of(parts)
    }
}

fn at_now(o: &SummaryOf) -> Summary {
    summarize(o, &At(NOW))
}

fn said(mark: SummaryMark, title: &str, sub: Option<&str>, update: bool, check: bool) -> Summary {
    Summary {
        mark,
        title: called(title),
        sub: sub.map(called),
        bar: None,
        update,
        check,
    }
}

#[test]
fn the_sentence_tells_of_the_run_first_with_how_far_it_is() {
    let parts = [
        Part {
            updating: updating("1.5.0", "切り替えて、動かし直しています", 0.5),
            ..machine_card("m1")
        },
        Part {
            trial: true,
            ..hub_card()
        },
        Part {
            lost: true,
            ..machine_card("m2")
        },
    ];
    assert_eq!(
        at_now(&running(&parts, Some("m1"), "m1", 2, 3)),
        Summary {
            bar: Some(0.5),
            ..said(
                SummaryMark::Busy,
                "更新しています（2/3）",
                Some("m1：切り替えて、動かし直しています"),
                false,
                false
            )
        }
    );
    // On trial, it is as good as done.
    let trial = at_now(&running(&parts, None, &called("Gasho サーバー"), 1, 2));
    assert_eq!(
        trial.sub,
        Some(called("Gasho サーバー：新しいバージョンを確かめています"))
    );
    assert_eq!(trial.bar, Some(0.45));
    // One not started yet is named alone.
    let next = at_now(&running(&parts, Some("m3"), "m3", 3, 4));
    assert_eq!((next.sub.as_deref(), next.bar), (Some("m3"), Some(0.5)));
}

// This app is no part 「すべて更新」 updates: the sentence tells of it once no other part is to be updated.
#[test]
fn this_app_alone_is_told_of_without_the_update_of_all() {
    let latest = latest("1.4.0", "1.4.0");
    let newer = Part {
        name: "GPUI".into(),
        to: Some("1.128.3".into()),
        ..Part::default()
    };
    let parts = [hub_card(), machine_card("m1")];
    let of_app = |parts: &[Part], app: &Part| {
        at_now(&SummaryOf {
            app: Some(app),
            ..with_latest(&latest, parts)
        })
    };
    assert_eq!(
        of_app(&parts, &newer),
        said(
            SummaryMark::Up,
            "1.128.3 が出ています",
            Some("GPUI を更新できます"),
            false,
            true
        )
    );
    let offered = [Part {
        to: Some("1.5.0".into()),
        ..hub_card()
    }];
    assert_eq!(
        of_app(&offered, &newer),
        said(
            SummaryMark::Up,
            "1.5.0 が出ています",
            Some("Gasho サーバーを更新できます"),
            true,
            true
        )
    );
    let back = Part {
        name: "GPUI".into(),
        not_updated: Some(NotUpdated {
            version: Some("1.128.3".into()),
            how: Missed::RolledBack,
        }),
        ..Part::default()
    };
    assert_eq!(
        of_app(&parts, &back),
        said(
            SummaryMark::Warn,
            "1.128.3 にできなかったものがあります",
            Some("1 つは前のバージョンのままです"),
            false,
            true
        )
    );
}

#[test]
fn then_a_part_lost_after_its_restart_then_an_update_then_being_offline() {
    let busy = Part {
        updating: updating("1.5.0", "新しいバージョンを取り込んでいます", 0.25),
        ..machine_card("m1")
    };
    let lost = Part {
        lost: true,
        ..hub_card()
    };
    let parts = [busy.clone(), lost];
    assert_eq!(
        at_now(&SummaryOf {
            connected: false,
            ..of(&parts)
        }),
        said(
            SummaryMark::Warn,
            "Gasho サーバーにつながりません",
            Some("起動し直してから2分以上たちました"),
            false,
            false
        )
    );
    let lost_machine = [Part {
        lost: true,
        ..machine_card("build1")
    }];
    let s = at_now(&of(&lost_machine));
    assert_eq!(
        (s.title.as_str(), s.sub.as_deref()),
        ("build1 につながりません", Some("動かし直してから2分以上たちました"))
    );

    let parts = [busy];
    assert_eq!(
        at_now(&SummaryOf {
            connected: false,
            ..of(&parts)
        }),
        Summary {
            bar: Some(0.25),
            ..said(
                SummaryMark::Busy,
                "1.5.0 に更新しています",
                Some("m1：新しいバージョンを取り込んでいます"),
                false,
                false
            )
        }
    );
    let parts = [machine_card("m1")];
    assert_eq!(
        at_now(&SummaryOf {
            connected: false,
            ..of(&parts)
        }),
        said(
            SummaryMark::Off,
            "Gasho サーバーにつながっていません",
            Some("つながり直すと、今の状態を出します"),
            false,
            false
        )
    );
}

#[test]
fn then_what_could_not_be_updated_a_login_a_failing_database_and_the_lookup() {
    let offered = Part {
        to: Some("1.10.0".into()),
        ..machine_card("m2")
    };
    let parts = [
        Part {
            not_updated: Some(NotUpdated {
                version: Some("1.9.0".into()),
                how: Missed::Failed,
            }),
            ..machine_card("m1")
        },
        Part {
            not_updated: Some(NotUpdated {
                version: Some("1.10.0".into()),
                how: Missed::Run,
            }),
            ..hub_card()
        },
        offered.clone(),
    ];
    let logins = [LoginProblem {
        agent: "codex",
        machine: "build1".into(),
    }];
    let checking = LatestVersions {
        checking: true,
        ..latest("1.10.0", "1.10.0")
    };
    let o = SummaryOf {
        latest: Some(&checking),
        logins: &logins,
        db_failing: true,
        ..of(&parts)
    };
    assert_eq!(
        at_now(&o),
        said(
            SummaryMark::Warn,
            "1.10.0 にできなかったものがあります",
            Some("2 つは前のバージョンのままです"),
            true,
            true
        )
    );
    let unknown = [Part {
        not_updated: Some(NotUpdated {
            version: None,
            how: Missed::Run,
        }),
        ..hub_card()
    }];
    assert_eq!(at_now(&of(&unknown)).title, "更新できなかったものがあります");

    let parts = [offered];
    let o = SummaryOf { parts: &parts, ..o };
    assert_eq!(
        at_now(&o),
        said(
            SummaryMark::Warn,
            "Codex にログインしていません",
            Some("build1 で Codex を使えません"),
            true,
            true
        )
    );
    let o = SummaryOf { logins: &[], ..o };
    assert_eq!(
        at_now(&o),
        said(
            SummaryMark::Warn,
            "Gasho サーバーがデータベースに書き込めていません",
            Some("そのあいだのイベント・通知・操作の記録は残りません"),
            true,
            true
        )
    );
    let o = SummaryOf { db_failing: false, ..o };
    assert_eq!(
        at_now(&o),
        said(SummaryMark::Busy, "最新のバージョンを調べています", None, false, true)
    );
}

#[test]
fn then_the_updates_named_together_those_by_a_command_and_those_updated() {
    let l = latest("1.5.0", "1.4.0");
    let parts = vec![
        Part {
            to: Some("1.4.0".into()),
            ..hub_card()
        },
        Part {
            to: Some("1.5.0".into()),
            ..machine_card("m1")
        },
        Part {
            to: Some("1.5.0".into()),
            ..machine_card("m2")
        },
    ];
    assert_eq!(names_of(&parts), called("Gasho サーバー・working server 2 台"));
    assert_eq!(
        at_now(&with_latest(&l, &parts)),
        said(
            SummaryMark::Up,
            "1.5.0 が出ています",
            Some("Gasho サーバー・working server 2 台を更新できます"),
            true,
            true
        )
    );
    // Those to update by a command on their machine are told in their place.
    let mut with_manual = parts.clone();
    with_manual.push(Part {
        manual: Some("1.6.0".into()),
        ..machine_card("m3")
    });
    let s = at_now(&with_latest(&l, &with_manual));
    assert_eq!(
        (s.title.as_str(), s.sub),
        (
            "1.5.0 が出ています",
            Some(called(
                "working server 1 台は、そのマシンでコマンドを実行して更新します"
            ))
        )
    );

    let manual = [Part {
        manual: Some("1.4.0".into()),
        ..hub_card()
    }];
    assert_eq!(
        at_now(&with_latest(&l, &manual)),
        said(
            SummaryMark::Up,
            "1.4.0 が出ています",
            Some("Gasho サーバーは、そのマシンでコマンドを実行して更新します"),
            false,
            true
        )
    );
    let updated = [
        Part {
            updated: Some("1.5.0".into()),
            ..machine_card("m1")
        },
        Part {
            updated: Some("1.4.0".into()),
            ..hub_card()
        },
    ];
    assert_eq!(
        at_now(&with_latest(&l, &updated)),
        said(
            SummaryMark::Done,
            "1.5.0 に更新しました",
            Some("Gasho サーバー・working server 1 台"),
            false,
            true
        )
    );
}

#[test]
fn else_it_says_whether_all_are_the_latest_as_last_looked_up() {
    let parts = [machine_card("m1"), hub_card()];
    let s = |latest: Option<&LatestVersions>| {
        at_now(&SummaryOf {
            latest,
            version: Some("1.4.0"),
            ..of(&parts)
        })
    };
    assert_eq!(
        s(None),
        said(
            SummaryMark::Latest,
            "この Gasho サーバーは、最新のバージョンを調べていません",
            None,
            false,
            false
        )
    );
    let error = LatestVersions {
        error: Some("GitHub に届きません".into()),
        ..latest("1.5.0", "1.4.0")
    };
    assert_eq!(
        s(Some(&error)),
        said(
            SummaryMark::Warn,
            "最新のバージョンを調べられませんでした",
            Some("GitHub に届きません"),
            false,
            true
        )
    );
    let unknown = LatestVersions {
        hub_error: Some("npm に届きません".into()),
        ..LatestVersions::default()
    };
    assert_eq!(
        s(Some(&unknown)),
        said(
            SummaryMark::Latest,
            "最新のバージョンは、まだわかりません",
            Some("npm に届きません"),
            false,
            true
        )
    );
    let checked = LatestVersions {
        checked_at: Some(NOW - 5. * MINUTE),
        ..latest("1.5.0", "1.4.0")
    };
    assert_eq!(
        s(Some(&checked)),
        said(
            SummaryMark::Latest,
            "すべて最新です",
            Some("1.4.0・5 分前に調べました"),
            false,
            true
        )
    );
    let hub_error = LatestVersions {
        hub_error: Some("npm に届きません".into()),
        ..checked
    };
    assert_eq!(s(Some(&hub_error)).sub.as_deref(), Some("npm に届きません"));
}

#[test]
fn a_cards_mark_is_its_update_then_its_wait_then_what_failed_then_its_version() {
    let mut part = Part {
        updating: updating("1.5.0", "新しいバージョンを取り込んでいます", 0.),
        not_updated: Some(NotUpdated {
            version: Some("1.5.0".into()),
            how: Missed::Failed,
        }),
        to: Some("1.6.0".into()),
        updated: Some("1.5.0".into()),
        ..machine_card("m1")
    };
    assert_eq!(mark_of(&part, true), Some(Mark::Busy));
    part.updating = None;
    part.lost = true;
    assert_eq!(mark_of(&part, true), Some(Mark::Busy));
    part.lost = false;
    assert_eq!(mark_of(&part, true), Some(Mark::Waiting));
    assert_eq!(mark_of(&part, false), Some(Mark::Failed));
    part.not_updated = Some(NotUpdated {
        version: None,
        how: Missed::Run,
    });
    assert_eq!(mark_of(&part, false), Some(Mark::Failed));
    part.not_updated = Some(NotUpdated {
        version: Some("1.5.0".into()),
        how: Missed::RolledBack,
    });
    assert_eq!(mark_of(&part, false), Some(Mark::Warn));
    part.not_updated = None;
    assert_eq!(mark_of(&part, false), Some(Mark::To("1.6.0".into())));
    part.to = None;
    assert_eq!(mark_of(&part, false), Some(Mark::Done));
    part.updated = None;
    assert_eq!(mark_of(&part, false), None);
}

#[test]
fn a_working_server_on_trial_is_updated_and_one_restarting_is_lost_only_past_two_minutes() {
    let l = latest("1.5.0", "1.4.0");
    let t = At(NOW);
    let mut m = machine("m1", "1.5.0");
    update(&mut m).progress = progress("1.5.0", "trial", NOW);
    assert_eq!(
        machine_part(&m, &knowing(Some(&l)), &t),
        Part {
            trial: true,
            updated: Some("1.5.0".into()),
            ..machine_card("m1")
        }
    );
    // Under way while it answers, at its step; not told as updated until it is over.
    update(&mut m).progress = progress("1.5.0", "check", NOW);
    let started = PartOf {
        started: Some("1.5.0"),
        ..knowing(Some(&l))
    };
    assert_eq!(
        machine_part(&m, &started, &t),
        Part {
            updating: updating("1.5.0", "起動できるか確かめています", 0.2),
            ..machine_card("m1")
        }
    );
    update(&mut m).progress = progress("1.5.0", "verify", NOW);
    assert_eq!(
        machine_part(&m, &started, &t).updating,
        updating("1.5.0", "処理中です", 0.)
    );

    // Restarting, it does not answer: lost once more than two minutes have gone.
    m.connected = false;
    update(&mut m).progress = progress("1.5.0", "restart", NOW - RESTART_SLOW_MS);
    let part = machine_part(&m, &knowing(Some(&l)), &t);
    assert_eq!(
        (part.updating, part.lost),
        (updating("1.5.0", "切り替えて、動かし直しています", 0.6), false)
    );
    update(&mut m).progress = progress("1.5.0", "restart", NOW - RESTART_SLOW_MS - 1.);
    assert!(machine_part(&m, &knowing(Some(&l)), &t).lost);
    // Offline at another step, nothing is told of it.
    update(&mut m).progress = progress("1.5.0", "install", NOW);
    assert_eq!(machine_part(&m, &knowing(Some(&l)), &t), machine_card("m1"));
}

#[test]
fn a_working_server_not_updated_says_how_and_one_updated_by_this_app_says_to_what() {
    let l = latest("1.5.0", "1.4.0");
    let t = At(NOW);
    let not_updated = |m: &MachineInfo, o: &PartOf| machine_part(m, o, &t).not_updated;
    let mut m = machine("m1", "1.4.0");
    let gave_up = PartOf {
        to: Some("1.5.0".into()),
        failure: Some("1.5.0 への更新が10分たっても終わらないので、待たずに次に進みました。"),
        ..knowing(Some(&l))
    };
    assert_eq!(
        not_updated(&m, &gave_up),
        Some(NotUpdated {
            version: Some("1.5.0".into()),
            how: Missed::Run
        })
    );
    // 「すべて更新」 gave up on it, but it runs what this app updated it to after all.
    let done_later = PartOf {
        started: Some("1.4.0"),
        failure: gave_up.failure,
        ..knowing(Some(&l))
    };
    assert_eq!(not_updated(&m, &done_later), None);

    update(&mut m).failed = Some(UpdateFailure {
        version: "1.5.0".into(),
        error: "boom".into(),
        at: NOW,
    });
    update(&mut m).rolled_back = Some(UpdateRollback {
        from: "1.4.5".into(),
        to: "1.4.0".into(),
        error: None,
        at: NOW,
    });
    assert_eq!(
        not_updated(&m, &knowing(Some(&l))),
        Some(NotUpdated {
            version: Some("1.5.0".into()),
            how: Missed::Failed
        })
    );
    update(&mut m).failed.as_mut().unwrap().version = "1.3.0".into();
    assert_eq!(
        not_updated(&m, &knowing(Some(&l))),
        Some(NotUpdated {
            version: Some("1.4.5".into()),
            how: Missed::RolledBack
        })
    );
    m.daemon_version = Some("1.4.5".into());
    assert_eq!(not_updated(&m, &knowing(Some(&l))), None);

    let updated = |m: &MachineInfo| {
        let o = PartOf {
            started: Some("1.5.0"),
            ..knowing(Some(&l))
        };
        machine_part(m, &o, &t).updated
    };
    assert_eq!(updated(&machine("m1", "1.5.0")).as_deref(), Some("1.5.0"));
    assert_eq!(updated(&machine("m1", "1.4.0")), None);
}

#[test]
fn a_working_server_gasho_cannot_update_is_offered_the_latest_by_a_command() {
    let l = latest("1.5.0", "1.4.0");
    let manual = |m: &MachineInfo| machine_part(m, &knowing(Some(&l)), &At(NOW)).manual;
    let unknown = MachineInfo {
        update: None,
        ..machine("m1", "1.4.0")
    };
    assert_eq!(manual(&unknown).as_deref(), Some("1.5.0"));
    let cannot = MachineInfo {
        update: Some(UpdateInfo::default()),
        ..machine("m1", "1.4.0")
    };
    assert_eq!(manual(&cannot).as_deref(), Some("1.5.0"));
    // A TypeScript gasho-daemon is installed again.
    assert_eq!(manual(&machine("m1", "0.12.0")).as_deref(), Some("1.5.0"));
    assert_eq!(manual(&machine("m1", "1.4.0")), None);
    let latest_already = MachineInfo {
        update: None,
        ..machine("m1", "1.5.0")
    };
    assert_eq!(manual(&latest_already), None);
}

#[test]
fn the_gasho_server_is_told_as_a_working_server_with_its_own_steps() {
    let l = latest("1.5.0", "1.4.0");
    let t = At(NOW);
    let o = knowing(Some(&l));
    let mut server = hub("1.3.0");
    server.update.as_mut().unwrap().progress = progress("1.4.0", "check", NOW);
    assert_eq!(
        hub_part(Some(&server), true, &o, &t),
        Part {
            updating: updating("1.4.0", "起動できるか、データベースを開けるかを確かめています", 0.2),
            ..hub_card()
        }
    );
    server.update.as_mut().unwrap().progress = progress("1.4.0", "restart", NOW - 3. * MINUTE);
    let part = hub_part(Some(&server), false, &o, &t);
    assert!(part.lost);
    assert_eq!(
        part.updating.map(|u| u.label).as_deref(),
        Some("切り替えて、起動し直しています")
    );

    let mut server = hub("1.4.0");
    server.update.as_mut().unwrap().progress = progress("1.4.0", "trial", NOW);
    assert_eq!(
        hub_part(Some(&server), true, &o, &t),
        Part {
            trial: true,
            updated: Some("1.4.0".into()),
            ..hub_card()
        }
    );
    let cannot = ServerInfo {
        update: Some(UpdateInfo::default()),
        ..hub("1.3.0")
    };
    assert_eq!(hub_part(Some(&cannot), true, &o, &t).manual.as_deref(), Some("1.4.0"));
    let untold = ServerInfo {
        update: None,
        ..hub("1.3.0")
    };
    assert_eq!(hub_part(Some(&untold), true, &o, &t), hub_card());
}

// gasho-web's `hubTo`: while the Gasho server cannot be reached, its card tells no version 「すべて更新」 would take
// it to.
#[test]
fn the_gasho_servers_card_tells_no_version_to_go_to_while_it_cannot_be_reached() {
    let l = latest("1.5.0", "1.4.0");
    let o = PartOf {
        to: Some("1.4.0".into()),
        ..knowing(Some(&l))
    };
    let server = hub("1.3.0");
    assert_eq!(hub_part(Some(&server), true, &o, &At(NOW)).to.as_deref(), Some("1.4.0"));
    assert_eq!(hub_part(Some(&server), false, &o, &At(NOW)).to, None);
}

#[test]
fn the_gasho_servers_card_says_since_when_it_cannot_write_its_database() {
    let t = At(NOW);
    let server = ServerInfo {
        db_write_failed: Some(DbWriteFailure {
            since: NOW - 90. * MINUTE,
            at: NOW - 2. * MINUTE,
            error: "disk I/O error".into(),
        }),
        ..hub("1.4.0")
    };
    assert_eq!(
        hub_notes(Some(&server), true, false, None, &t),
        [CardNote {
            tone: Tone::Error,
            text: called(
                "データベース（hub.db）に書き込めていません（1時間30分前から。最後の失敗は2 分前）。画面の更新と操作は続きますが、そのあいだのイベント・通知・操作の記録は残りません。Gasho サーバーのマシンのディスクの空きと、hub.db に書き込めるかを確かめてください。"
            ),
            detail: Some("disk I/O error".into()),
            command: None,
        }]
    );
    // Not connected to it, only that it does not answer.
    let notes = hub_notes(Some(&server), false, true, None, &t);
    assert_eq!(
        notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
        [called(
            "起動し直してから2分以上たっても、つながりません。Gasho サーバーのマシンでログを見てください。"
        )]
    );
    assert_eq!(
        hub_notes(None, true, false, None, &t)[0].command.as_deref(),
        Some(HUB_INSTALL)
    );
}

#[test]
fn a_typescript_daemon_is_told_to_be_installed_again_and_a_failure_when_and_why() {
    let l = latest("1.5.0", "1.4.0");
    let t = At(NOW);
    assert_eq!(
        machine_notes(&machine("m1", "0.12.0"), Some(&l), false, None, &t),
        [CardNote {
            tone: Tone::Muted,
            text: "このバージョンは Gasho から 1.5.0 に更新できません。一度このコマンドで更新すると、次から Gasho で更新できます。"
                .into(),
            detail: None,
            command: Some(DAEMON_INSTALL.into()),
        }]
    );
    let untold = MachineInfo {
        update: None,
        ..machine("m1", "1.0.0")
    };
    assert_eq!(
        machine_notes(&untold, Some(&l), false, None, &t)[0].text,
        "このバージョンは Gasho から更新できません。一度このコマンドで更新すると、次から Gasho で更新できます。"
    );

    let mut m = machine("m1", "1.4.0");
    update(&mut m).rolled_back = Some(UpdateRollback {
        from: "1.5.0".into(),
        to: "1.4.0".into(),
        error: Some("exit status 1".into()),
        at: NOW - 3. * MINUTE,
    });
    update(&mut m).failed = Some(UpdateFailure {
        version: "1.5.0".into(),
        error: String::new(),
        at: NOW - 3. * MINUTE,
    });
    let gave_up = "1.5.0 への更新を始められませんでした。";
    let note = |tone, text: &str, detail: Option<&str>| CardNote {
        tone,
        text: text.into(),
        detail: detail.map(str::to_owned),
        command: None,
    };
    assert_eq!(
        machine_notes(&m, Some(&l), false, Some(gave_up), &t),
        [
            note(
                Tone::Warn,
                "1.5.0 が起動しなかったので、1.4.0 に自動で戻しました（3 分前）。",
                Some("exit status 1")
            ),
            note(
                Tone::Error,
                "1.5.0 への更新に失敗しました（3 分前）。何も変えていません。",
                None
            ),
            note(Tone::Error, gave_up, None),
        ]
    );
}

fn agent(status: &str, version: Option<&str>) -> AgentInfo {
    AgentInfo {
        status: status.into(),
        version: version.map(str::to_owned),
        ..AgentInfo::default()
    }
}

#[test]
fn an_agents_line_says_its_problem_and_the_command_to_log_in() {
    let mut m = machine("m1", "1.30.0");
    m.agents = HashMap::from([
        ("claude".to_owned(), agent("loginRequired", Some("2.1.0"))),
        ("codex".to_owned(), agent("available", Some("0.169.0"))),
    ]);
    assert_eq!(
        agent_lines(&m, Some("1.30.0")),
        [
            AgentLine {
                agent: "claude",
                name: "Claude Code",
                version: Some("2.1.0".into()),
                state: AgentState::Problem,
                note: Some("ログインしていません".into()),
                command: Some("claude auth login"),
            },
            AgentLine {
                agent: "codex",
                name: "Codex",
                version: Some("0.169.0".into()),
                state: AgentState::Problem,
                note: Some("Gasho で確かめた 0.170.0 より古い版".into()),
                command: None,
            },
            AgentLine {
                agent: "antigravity",
                name: "Antigravity",
                version: None,
                state: AgentState::Absent,
                note: Some("agy が見つかりません（PATH に置くか、GASHO_AGY_BIN で指します）".into()),
                command: None,
            },
        ]
    );
    // Codex as Gasho was checked with; a Gasho server too old to relay Antigravity.
    m.agents.insert("codex".to_owned(), agent("available", Some("0.170.0")));
    let lines = agent_lines(&m, Some("1.27.1"));
    assert_eq!((lines[1].state, lines[1].note.as_deref()), (AgentState::Ok, None));
    assert_eq!(
        lines[2].note,
        Some(called("Gasho サーバーを 1.27.2 以降に更新すると使えます"))
    );
    m.connected = false;
    assert!(agent_lines(&m, Some("1.30.0")).is_empty());
}

#[test]
fn the_logins_missing_are_those_of_connected_working_servers_in_the_agents_order() {
    let mut build1 = machine("build1", "1.30.0");
    build1.agents = HashMap::from([
        ("codex".to_owned(), agent("loginRequired", None)),
        ("claude".to_owned(), agent("loginRequired", None)),
        ("antigravity".to_owned(), agent("available", None)),
    ]);
    let mut build2 = MachineInfo {
        connected: false,
        ..machine("build2", "1.30.0")
    };
    build2.agents = HashMap::from([("claude".to_owned(), agent("loginRequired", None))]);
    assert_eq!(
        login_problems(&[build1, build2]),
        [
            LoginProblem {
                agent: "claude",
                machine: "build1".into()
            },
            LoginProblem {
                agent: "codex",
                machine: "build1".into()
            },
        ]
    );
}

#[test]
fn a_working_server_is_paired_by_a_command_with_the_gasho_servers_origin() {
    assert_eq!(
        pair_command("https://gasho.example.com", "K7Q2"),
        "curl -fsSL https://gasho.4rtofl.org/daemon/install.sh | sh -s -- --server https://gasho.example.com --code K7Q2"
    );
}

#[test]
fn the_run_tells_the_one_it_updates_and_those_still_to_come() {
    let mut machines = Machines::default();
    machines.list = vec![machine("m1", "1.0.0"), machine("m2", "1.0.0")].into();
    machines.server = Some(hub("1.3.0"));
    machines.latest = Some(latest("1.5.0", "1.4.0"));
    let mut run = UpdateAll::new(targets(&machines));
    assert_eq!(run.running(), None);
    assert!(run.waits(Some("m1")) && run.waits(Some("m2")) && run.waits(None));
    run.begin_next(&machines, Instant::now()).unwrap();
    assert_eq!(run.running().and_then(|t| t.machine.as_deref()), Some("m1"));
    assert!(!run.waits(Some("m1")));
    assert!(run.waits(Some("m2")) && run.waits(None));
    assert!(!run.waits(Some("m3")));
    run.cancel();
    assert_eq!(run.running(), None);
    assert!(!run.waits(Some("m2")));
}

// 4rtofl/Gasho.GPUI#1268: 「端末」 of Gasho Canary says 「中継サーバー」 and 「マシン」. The texts the two apps both show are as
// they were: Gasho Canary's are its own.
#[cfg(feature = "canary")]
#[test]
fn devices_of_gasho_canary_name_neither_the_gasho_server_nor_a_working_server() {
    use gasho_gpui_core::i18n::{ENGLISH, JAPANESE, plain, text_with, use_language_on_this_thread};
    use gasho_gpui_core::trial::devices_text;

    // With all that any of them fills in.
    let text = |id: &str| {
        let words = ["version", "elapsed", "ago"].map(|name| (name, "1".into()));
        text_with(id, words.into_iter().chain([("count", plain(2))]))
    };
    for id in [
        "common-gasho-server",
        "devices-agy-needs-hub",
        "devices-db-failed",
        "devices-db-failing",
        "devices-does-not-check",
        "devices-lost-hub",
        "devices-lost-hub-note",
        "devices-lost-machine-note",
        "devices-machine-count",
        "devices-machine-restart",
        "devices-offline",
        "devices-revert-hub-title",
        "devices-update-hub-title",
    ] {
        for (language, [hub, daemon]) in [
            (&JAPANESE, ["Gasho サーバー", "working server"]),
            (&ENGLISH, ["Gasho server", "working server"]),
        ] {
            use_language_on_this_thread(language);
            let (shared, own) = (text(id), text(devices_text(id)));
            assert!(shared.contains(hub) || shared.contains(daemon), "{id}: {shared}");
            assert!(!own.contains(hub) && !own.contains(daemon), "{id}: {own}");
        }
    }
    // Any other is the one both show.
    assert_eq!(devices_text("devices-all-latest"), "devices-all-latest");
}
