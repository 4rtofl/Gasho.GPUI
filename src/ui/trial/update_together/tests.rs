// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「すべて更新」 of the 端末 screen in Gasho Canary (4rtofl/Gasho.GPUI#1060): every command goes out at once, the
//! panel over the window follows each and takes every click and key, and a Senju is offered its update where it can
//! take one. What is counted and how a run ends is in `tests/update_together.rs`; this app among them is in
//! `src/ui/app_update/tests/together.rs`.

use gasho_gpui::devices_cards::SummaryMark;
use gasho_gpui::state::{MachineInfo, Machines};
use gasho_gpui::ws;
use gpui::{Modifiers, TestAppContext, VisualTestContext, size};
use serde_json::{Value, json};

use super::*;
use crate::ui::Route;
use crate::ui::devices::UpdateDialog;
use crate::ui::devices::cards::card_items;
use crate::ui::parts::window_for_test;
use crate::ui::sidebar::items;
use crate::ui::test_hub::ws_hub;
use crate::ui::tests::{connect_for_test, root_for_test};

const NEW: &str = "1.134.0";
const SENT: [&str; 3] = ["hub.update", "daemon.update", "senju.update"];

fn machines(root: &mut Root) -> &mut Machines {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected");
    };
    &mut live.machines
}

fn live(root: &Root) -> &Live {
    let Screen::Connected(live) = &root.screen else {
        unreachable!("the tests' window is connected");
    };
    live
}

/// The Gasho server 1.133.1, the working servers build and mac-studio 1.133.2 and the Senju 机の Windows 1.133.0,
/// all of which can be updated, with 1.134.0 out for each.
fn offer(root: &mut Root) {
    let machine = |id: &str, name: &str| json!({"id": id, "name": name, "connected": true, "daemonVersion": "1.133.2", "update": {"canUpdate": true}});
    let machines = machines(root);
    machines.received = true;
    machines.server = serde_json::from_value(json!({"version": "1.133.1", "update": {"canUpdate": true}})).unwrap();
    let list: Vec<MachineInfo> =
        serde_json::from_value(json!([machine("build", "build"), machine("studio", "mac-studio")])).unwrap();
    machines.list = list.into();
    machines.senju = Some(vec![
        serde_json::from_value(json!({
            "id": "desk", "name": "机の Windows", "connected": true, "version": "1.133.0", "update": {"canUpdate": true}
        }))
        .unwrap(),
    ]);
    machines.latest = serde_json::from_value(json!({"daemon": NEW, "hub": NEW, "senju": NEW})).unwrap();
}

/// The 端末 screen with [`offer`].
fn devices_root(cx: &mut Context<Root>) -> Root {
    let mut root = root_for_test("m1", "s1", cx);
    if let Screen::Connected(live) = &mut root.screen {
        live.route = Route::Devices;
        live.detail = None;
    }
    offer(&mut root);
    root
}

/// 「更新する」 of the dialog that asks `ask`.
fn run(root: &mut Root, ask: UpdateAsk, cx: &mut Context<Root>) {
    root.open_dialog(
        Dialog::DeviceUpdate(UpdateDialog {
            ask,
            request: None,
            error: None,
        }),
        cx,
    );
    root.run_device_update(cx);
}

fn everything(root: &Root) -> UpdateAsk {
    UpdateAsk::Together(TogetherAsk {
        targets: all_targets(live(root), &root.together),
    })
}

fn one(machine: Option<&str>, name: &str, version: &str, back: bool) -> UpdateAsk {
    UpdateAsk::One(UpdateTarget {
        machine: machine.map(str::to_owned),
        name: name.to_owned(),
        version: version.to_owned(),
        back,
    })
}

/// What the panel says: its phase, and where each target stands.
fn lock(root: &Root) -> (&'static str, Vec<(String, Stand)>) {
    root.update_lock_for_test().expect("the panel is over the window")
}

fn step_of(root: &Root, at: usize) -> String {
    match &lock(root).1[at].1 {
        Stand::Running { label, .. } => label.clone(),
        other => panic!("under way, not {other:?}"),
    }
}

fn started() -> CommandResult {
    CommandResult {
        ok: true,
        ..Default::default()
    }
}

fn refused() -> CommandResult {
    CommandResult {
        error: Some("処理中の命令があります".into()),
        ..Default::default()
    }
}

fn dialog_open(root: &Root, cx: &gpui::App) -> bool {
    live(root).dialog(cx).is_some()
}

fn progress(step: &str) -> Value {
    json!({"canUpdate": true, "progress": {"version": NEW, "step": step, "at": 1.0}})
}

fn quit(cx: &mut gpui::App) {
    cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
}

// 完了の条件 3・4・9・14.
#[test]
fn update_all_sends_every_command_at_once_and_follows_each_to_its_end() {
    let (url, next) = ws_hub(&SENT);
    gpui_platform::headless().run(move |cx| {
        let root = cx.new(devices_root);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            offer(root);
            let all = everything(root);
            run(root, all, cx);
            assert!(!dialog_open(root, cx), "the panel takes the dialog's place");
            let (phase, rows) = lock(root);
            assert_eq!(phase, "running");
            assert_eq!(
                rows.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
                ["Gasho サーバー", "build", "mac-studio", "机の Windows"]
            );

            // All four are sent before any is answered.
            let sent: Vec<Value> = (0..4).map(|_| next()).collect();
            assert_eq!(
                sent.iter().map(|m| m["type"].as_str().unwrap()).collect::<Vec<_>>(),
                ["hub.update", "daemon.update", "daemon.update", "senju.update"]
            );
            assert_eq!(sent[1]["machine"], "build");
            assert_eq!(sent[2]["machine"], "studio");
            assert_eq!(sent[3]["device"], "desk");
            assert!(sent.iter().all(|m| m["version"] == NEW), "{sent:?}");
            for message in &sent {
                root.devices_result(message["requestId"].as_str().unwrap(), &started(), cx);
            }

            // Each line tells its own step.
            machines(root).server =
                serde_json::from_value(json!({"version": "1.133.1", "update": progress("restart")})).unwrap();
            machines(root).list[0].update = serde_json::from_value(progress("check")).unwrap();
            machines(root).senju.as_mut().unwrap()[0].update = serde_json::from_value(progress("install")).unwrap();
            root.update_all_step(cx);
            assert_eq!(step_of(root, 0), "切り替えて、起動し直しています");
            assert_eq!(step_of(root, 1), "起動できるか確かめています");
            assert_eq!(step_of(root, 2), "更新を始めています");
            assert_eq!(step_of(root, 3), "新しいバージョンを取り込んでいます");

            // The Gasho server restarts: the panel stays, as it was.
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
            root.update_all_step(cx);
            assert_eq!(lock(root).0, "running");
            assert_eq!(step_of(root, 0), "切り替えて、起動し直しています");

            // Connected again: the rest is followed. mac-studio could not be updated; the others go on to their ends.
            root.ws_event(ws::Event::Connected, cx);
            offer(root);
            machines(root).server =
                serde_json::from_value(json!({"version": NEW, "update": {"canUpdate": true}})).unwrap();
            let list = &mut machines(root).list;
            list[0].update = serde_json::from_value(json!({"canUpdate": true})).unwrap();
            list[0].daemon_version = Some(NEW.into());
            list[1].update = serde_json::from_value(json!({
                "canUpdate": true, "failed": {"version": NEW, "error": "起動を確かめられませんでした", "at": 9.0}
            }))
            .unwrap();
            root.update_all_step(cx);
            assert_eq!(lock(root).0, "running", "the Senju is still under way");
            let desk = &mut machines(root).senju.as_mut().unwrap()[0];
            desk.update = serde_json::from_value(json!({"canUpdate": true})).unwrap();
            desk.version = Some(NEW.into());
            root.update_all_step(cx);
            let (phase, rows) = lock(root);
            assert_eq!(phase, "failed");
            assert_eq!(
                rows.into_iter().map(|(_, stand)| stand).collect::<Vec<_>>(),
                [
                    Stand::Done,
                    Stand::Done,
                    Stand::Failed(
                        "1.134.0 への更新に失敗しました（起動を確かめられませんでした）。何も変えていません。".into()
                    ),
                    Stand::Done,
                ]
            );

            // 「閉じる」: mac-studio's card says why by what the working server told, as before.
            root.press_update_lock(Press::Dismiss, cx);
            assert!(root.update_lock_for_test().is_none());
            assert_eq!(update_together_failure(&root.together, Some("studio")), None);
        });
        quit(cx);
    });
}

// 完了の条件 9・10・11.
#[test]
fn a_card_s_own_update_goes_under_the_panel_with_one_line() {
    let (url, next) = ws_hub(&SENT);
    gpui_platform::headless().run(move |cx| {
        let root = cx.new(devices_root);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            offer(root);
            // The dialog of one update says last that Gasho cannot be used meanwhile; going back does not.
            assert_eq!(
                update_lock_line(false).as_deref(),
                Some("終わるまで、Gasho は操作できません。")
            );
            assert_eq!(update_lock_line(true), None);

            // The Gasho server alone: one line, and the panel closes by itself once it is updated.
            run(root, one(None, "Gasho サーバー", NEW, false), cx);
            let sent = next();
            assert_eq!(
                (sent["type"].as_str(), sent["version"].as_str()),
                (Some("hub.update"), Some(NEW))
            );
            assert_eq!(lock(root).1.len(), 1);
            root.devices_result(sent["requestId"].as_str().unwrap(), &started(), cx);
            machines(root).server =
                serde_json::from_value(json!({"version": NEW, "update": {"canUpdate": true}})).unwrap();
            root.update_all_step(cx);
            assert_eq!(lock(root), ("done", vec![("Gasho サーバー".to_owned(), Stand::Done)]));
            std::thread::sleep(DONE_SHOWN + Duration::from_millis(100));
            root.update_all_step(cx);
            assert!(root.update_lock_for_test().is_none(), "closed by itself");

            // A working server whose update the Gasho server refuses: said in the panel, then in its card.
            run(root, one(Some("build"), "build", NEW, false), cx);
            let sent = next();
            assert_eq!(
                (sent["type"].as_str(), sent["machine"].as_str()),
                (Some("daemon.update"), Some("build"))
            );
            root.devices_result(sent["requestId"].as_str().unwrap(), &refused(), cx);
            let why = "1.134.0 への更新を始められませんでした。処理中の命令があります";
            assert_eq!(
                lock(root),
                ("failed", vec![("build".to_owned(), Stand::Failed(why.into()))])
            );
            root.press_update_lock(Press::Reopen, cx);
            assert_eq!(lock(root).0, "failed", "there is no 「開き直す」 without this app");
            root.press_update_lock(Press::Dismiss, cx);
            assert!(root.update_lock_for_test().is_none());
            assert_eq!(
                update_together_failure(&root.together, Some("build")).as_deref(),
                Some(why)
            );
            assert_eq!(update_together_failure(&root.together, None), None);

            // Going back to a version is asked and answered in the dialog, as before.
            run(root, one(None, "Gasho サーバー", "1.133.0", true), cx);
            assert!(root.update_lock_for_test().is_none());
            assert!(dialog_open(root, cx));
            assert_eq!(next()["version"], "1.133.0");
        });
        quit(cx);
    });
}

// 完了の条件 1・12・13・16.
#[test]
fn a_senju_is_offered_its_update_where_it_and_the_gasho_server_take_one() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(devices_root);
        root.update(cx, |root, _| {
            let badge = |root: &Root| {
                let devices = items::first(live(root)).into_iter().find(|item| item.page == "devices");
                devices.expect("端末 is in the sidebar").badge
            };
            let update_item = |root: &Root| {
                let items = card_items(live(root), Some("desk"), false);
                (items.first()).and_then(|item| match &item.action {
                    Some(MenuAction::DeviceUpdate(target)) => Some((item.label.clone(), target.clone())),
                    _ => None,
                })
            };
            let desk = |root: &Root| live(root).machines.senju.as_ref().unwrap()[0].clone();
            let said = |root: &Root| {
                let base = Summary {
                    mark: SummaryMark::Latest,
                    title: "すべて最新です".into(),
                    sub: None,
                    bar: None,
                    update: false,
                    check: true,
                };
                let (summary, count) = update_together_summary(live(root), &root.together, base, 0, false);
                (summary.title, summary.sub, summary.update, count)
            };

            // All four are counted.
            assert_eq!(said(root).3, 3 + 1);
            // Only the Senju has a newer version: the sidebar marks 端末, and the sentence offers it.
            machines(root).latest =
                serde_json::from_value(json!({"daemon": "1.133.2", "hub": "1.133.1", "senju": NEW})).unwrap();
            assert_eq!(badge(root).as_deref(), Some("更新"));
            assert_eq!(
                said(root),
                (
                    "1.134.0 が出ています".to_owned(),
                    Some("Senju 1 台を更新できます".to_owned()),
                    true,
                    1
                )
            );
            assert_eq!(senju_update_mark(live(root), &desk(root)), Some(Mark::To(NEW.into())));
            let (label, target) = update_item(root).expect("its 「…」 offers the update");
            assert_eq!(label, "1.134.0 に更新");
            assert_eq!(
                (target.machine.as_deref(), target.version.as_str()),
                (Some("desk"), NEW)
            );
            // Picked, it is asked of the Senju alone.
            match update_ask(root, target) {
                UpdateAsk::Together(ask) => {
                    assert_eq!(ask.targets.len(), 1);
                    assert_eq!(ask.targets[0].kind, Kind::Senju("desk".into()));
                }
                _ => panic!("a Senju's update is asked here"),
            }
            // A working server's is asked as before.
            let build = UpdateTarget {
                machine: Some("build".into()),
                name: "build".into(),
                version: NEW.into(),
                back: false,
            };
            assert!(matches!(update_ask(root, build), UpdateAsk::One(_)));

            // What it told of an update that failed is in its card.
            machines(root).senju.as_mut().unwrap()[0].update = serde_json::from_value(json!({
                "canUpdate": true, "failed": {"version": NEW, "error": "sha256 が合いません", "at": 3.0}
            }))
            .unwrap();
            let notes = senju_update_notes(live(root), &root.together, &desk(root));
            assert_eq!(
                notes.iter().map(|n| (n.tone, n.text.as_str())).collect::<Vec<_>>(),
                [(
                    Tone::Error,
                    "1.134.0 への更新に失敗しました（sha256 が合いません）。何も変えていません。"
                )]
            );

            // One that cannot be updated from Gasho says why, and offers nothing.
            machines(root).senju.as_mut().unwrap()[0].update =
                serde_json::from_value(json!({"canUpdate": false, "reason": "入れた場所に書けません。"})).unwrap();
            assert!(update_item(root).is_none());
            assert_eq!(senju_update_mark(live(root), &desk(root)), None);
            assert_eq!(badge(root), None);
            let notes = senju_update_notes(live(root), &root.together, &desk(root));
            assert_eq!(
                notes.iter().map(|n| (n.tone, n.text.as_str())).collect::<Vec<_>>(),
                [(Tone::Muted, "入れた場所に書けません。")]
            );

            // A gasho-senju that does not tell `update`: nothing of an update, and it is not counted.
            machines(root).senju.as_mut().unwrap()[0].update = None;
            assert!(update_item(root).is_none());
            assert_eq!(senju_update_mark(live(root), &desk(root)), None);
            assert!(senju_update_notes(live(root), &root.together, &desk(root)).is_empty());
            assert_eq!(badge(root), None);
            assert_eq!(said(root).3, 0);

            // A Gasho server that does not tell `latest.senju`: the same.
            offer(root);
            machines(root).latest = serde_json::from_value(json!({"daemon": "1.133.2", "hub": "1.133.1"})).unwrap();
            assert!(update_item(root).is_none());
            assert_eq!(senju_update_mark(live(root), &desk(root)), None);
            assert_eq!(badge(root), None);
            assert_eq!(said(root).3, 0);
        });
        quit(cx);
    });
}

// A Senju that went back from the very version out is not among those 「すべて更新」 updates, and its card still
// offers the update: picked there, it is the Senju that is updated (the review of 4rtofl/Gasho.GPUI#1062).
#[test]
fn a_senju_that_went_back_is_updated_again_from_its_card_as_a_senju() {
    let (url, next) = ws_hub(&SENT);
    gpui_platform::headless().run(move |cx| {
        let root = cx.new(devices_root);
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            offer(root);
            machines(root).senju.as_mut().unwrap()[0].update = serde_json::from_value(json!({
                "canUpdate": true, "rolledBack": {"from": NEW, "to": "1.133.0", "at": 3.0}
            }))
            .unwrap();
            let all = all_targets(live(root), &root.together);
            assert!(
                !all.iter().any(|target| matches!(target.kind, Kind::Senju(_))),
                "{all:?}"
            );

            let items = card_items(live(root), Some("desk"), false);
            let target = (items.first())
                .and_then(|item| match &item.action {
                    Some(MenuAction::DeviceUpdate(target)) => Some(target.clone()),
                    _ => None,
                })
                .expect("its 「…」 offers the update again");
            let ask = update_ask(root, target);
            match &ask {
                UpdateAsk::Together(ask) => {
                    assert_eq!(ask.targets.len(), 1);
                    assert_eq!(ask.targets[0].kind, Kind::Senju("desk".into()));
                    assert_eq!(ask.targets[0].from.as_deref(), Some("1.133.0"));
                    assert_eq!(ask.targets[0].to, NEW);
                }
                _ => panic!("a Senju's update is asked as a Senju's"),
            }
            run(root, ask, cx);
            let sent = next();
            assert_eq!(
                (sent["type"].as_str(), sent["device"].as_str(), sent["version"].as_str()),
                (Some("senju.update"), Some("desk"), Some(NEW))
            );
            assert_eq!(lock(root).1.len(), 1);

            // A working server of the same version is still asked as one.
            let build = UpdateTarget {
                machine: Some("build".into()),
                name: "build".into(),
                version: NEW.into(),
                back: false,
            };
            assert!(matches!(update_ask(root, build), UpdateAsk::One(_)));
        });
        quit(cx);
    });
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str) {
    let there = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(there.center(), Modifiers::none());
    redraw(root, cx);
}

fn drawn(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.debug_bounds(id).is_some()
}

// 完了の条件 2・4・5・18 (how the panel is laid out in a wide and a narrow window).
#[gpui::test]
fn the_panel_lists_each_target_and_takes_every_click_and_key(app: &mut TestAppContext) {
    let (url, next) = ws_hub(&SENT);
    let (root, cx) = window_for_test(app, devices_root);
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1000.), px(900.)));
    root.update(cx, |root, cx| {
        connect_for_test(root, &url, cx);
        offer(root);
    });
    redraw(&root, cx);

    // 「すべて更新（4）」 lists all four, with two sentences under them: this app is not among them.
    click(&root, cx, "devices-update-all");
    root.read_with(cx, |root, cx| match live(root).dialog(cx) {
        Some(Dialog::DeviceUpdate(UpdateDialog {
            ask: UpdateAsk::Together(ask),
            ..
        })) => assert_eq!(ask.targets.len(), 4),
        _ => panic!("the dialog asks of all at once"),
    });
    for part in [
        "update-all-name-0",
        "update-all-name-3",
        "update-together-line-0",
        "update-together-line-1",
    ] {
        assert!(drawn(cx, part), "{part}");
    }
    assert!(!drawn(cx, "update-together-line-2"), "nothing of this app");

    click(&root, cx, "device-update-run");
    let sent: Vec<Value> = (0..4).map(|_| next()).collect();
    for part in [
        "update-lock",
        "update-lock-title",
        "update-lock-sub",
        "update-lock-count",
        "update-lock-row-0",
        "update-lock-name-3",
        "update-lock-versions-3",
        "update-lock-bar-3",
        "update-lock-step-3",
    ] {
        assert!(drawn(cx, part), "{part}");
    }
    assert!(!drawn(cx, "device-update-run"));
    assert!(!drawn(cx, "update-lock-close"), "no button while they are updated");
    let panel = cx.debug_bounds("update-lock-panel").unwrap();
    assert_eq!(panel.size.width, px(PANEL_WIDTH));
    let veil = cx.debug_bounds("update-lock").unwrap();
    assert!(
        veil.size.width >= px(1000.) && veil.size.height >= px(900.),
        "{veil:?} is over the whole window"
    );

    // Neither a key nor a click reaches the screen under it, and Esc does not close it.
    let locked = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            root.update_lock_for_test().is_some()
                && !dialog_open(root, cx)
                && !root.palette_open(cx)
                && root.menu.is_none()
        })
    };
    for keys in [
        "escape",
        "enter",
        "tab",
        "ctrl-k",
        "cmd-k",
        "ctrl-shift-p",
        "cmd-shift-p",
        "ctrl-b",
        "cmd-b",
    ] {
        cx.simulate_keystrokes(keys);
        redraw(&root, cx);
        assert!(locked(cx), "{keys}");
    }
    assert!(cx.update(|window, cx| update_lock_focused(root.read(cx), window)));
    click(&root, cx, "devices-update-all");
    assert!(locked(cx), "a click under the panel");
    click(&root, cx, "devices-card-menu-hub");
    assert!(locked(cx), "a card's 「…」 under the panel");

    // In a narrow window the panel is as wide as the window leaves it.
    cx.simulate_resize(size(px(420.), px(800.)));
    redraw(&root, cx);
    let panel = cx.debug_bounds("update-lock-panel").unwrap();
    assert!(panel.size.width <= px(420. - 32.), "{panel:?}");
    assert!(panel.left() >= px(16.) && panel.right() <= px(420. - 16.), "{panel:?}");
    assert!(drawn(cx, "update-lock-step-3"));
    cx.simulate_resize(size(px(1000.), px(900.)));
    redraw(&root, cx);

    // None could be started: 「閉じる」 is the panel's only button, come to by Tab and pressed by Enter.
    root.update(cx, |root, cx| {
        for message in &sent {
            root.devices_result(message["requestId"].as_str().unwrap(), &refused(), cx);
        }
    });
    redraw(&root, cx);
    assert_eq!(root.read_with(cx, |root, _| lock(root).0), "failed");
    assert!(drawn(cx, "update-lock-close"));
    assert!(!drawn(cx, "update-lock-reopen"));
    assert!(!drawn(cx, "update-lock-count"));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(locked(cx));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(root.read_with(cx, |root, _| root.update_lock_for_test().is_none()));
    assert!(!drawn(cx, "update-lock"));

    // The screen takes clicks again.
    click(&root, cx, "devices-update-all");
    assert!(root.read_with(cx, |root, cx| dialog_open(root, cx)));
}
