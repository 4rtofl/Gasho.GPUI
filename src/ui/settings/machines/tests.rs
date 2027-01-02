// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「端末」 of the settings, by what 4rtofl/Gasho.GPUI#1260 asks of it: a test named `cN_…` is of its condition N. Which
//! parts are one machine is in `crates/core/tests/suite/machines.rs`, and adding one over SSH in the setup's own tests.

use gasho_gpui::state::Machines;
use gasho_gpui::trial::update_together::Kind;
use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::*;
use crate::ui::anim::set_motion_reduced;
use crate::ui::dialogs::Dialog;
use crate::ui::parts::window_for_test;
use crate::ui::sidebar::heading::tests::connect_to;
use crate::ui::sidebar::items;
use crate::ui::tests::{hub_event, root_for_test};
use crate::ui::{App, Route};

mod gassho;

const MARK: &str = "0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210";
const NEW: &str = "1.134.0";
const SENT: [&str; 4] = ["hub.update", "daemon.update", "senju.update", "setup.get"];

fn daemon(id: &str, name: &str, mark: Option<&str>) -> Value {
    json!({
        "id": id, "name": name, "connected": true, "daemonVersion": "1.133.2", "update": {"canUpdate": true},
        "canSetUpTools": true, "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}],
        "agents": {"claude": {"status": "loginRequired"}},
        "host": mark.map(|mark| json!({"mark": mark, "os": "linux", "osName": "Ubuntu"})),
    })
}

fn senju(id: &str, name: &str, mark: Option<&str>) -> Value {
    json!({
        "id": id, "name": name, "connected": true, "version": "1.133.0", "platform": "wayland",
        "update": {"canUpdate": true}, "host": mark.map(|mark| json!({"mark": mark, "os": "linux"})),
    })
}

/// The Gasho server, a gasho-daemon and a gasho-senju on the machine m1, and another gasho-daemon on m2.
fn two() -> Value {
    json!({
        "list": [daemon("m1", "build", Some(MARK)), daemon("m2", "studio", Some(OTHER))],
        "senju": [senju("s1", "build", Some(MARK))],
        "host": {"mark": MARK, "os": "linux"},
    })
}

/// The same of older ones, which do not say what machine they are on.
fn older() -> Value {
    json!({"list": [daemon("m1", "build", None)], "senju": [senju("s1", "desk", None)], "host": null})
}

fn live(root: &mut Root) -> &mut crate::ui::Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected");
    };
    live
}

/// The Gasho server tells `told`, with `latest` out for each.
fn tells(machines: &mut Machines, told: &Value, latest: &str) {
    machines.received = true;
    let list: Vec<MachineInfo> = serde_json::from_value(told["list"].clone()).unwrap();
    machines.list = list.into();
    machines.senju = serde_json::from_value(told["senju"].clone()).unwrap();
    let server = json!({"version": "1.133.1", "update": {"canUpdate": true}, "host": told["host"]});
    machines.server = serde_json::from_value(server).unwrap();
    let out = json!({"daemon": latest, "hub": latest, "senju": latest, "checkedAt": 1.0});
    machines.latest = serde_json::from_value(out).unwrap();
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        root.update(cx, |root, cx| {
            App::notify(cx, root.settings.entity_id());
            cx.notify();
        });
        cx.run_until_parked();
    }
}

/// The window with the settings open, and what is sent to the Gasho server.
fn opened<'a>(
    app: &'a mut TestAppContext,
    told: &Value,
    latest: &str,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.simulate_resize(size(px(1200.), px(1600.)));
    let sent = root.update(cx, |root, cx| {
        let sent = connect_to(root, SENT.to_vec(), cx);
        tells(&mut live(root).machines, told, latest);
        root.go(Route::Settings, cx);
        sent
    });
    redraw(&root, cx);
    (root, cx, sent)
}

fn drawn(cx: &mut VisualTestContext, id: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(id.to_owned().leak())
}

#[track_caller]
fn at(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
    drawn(cx, id).unwrap_or_else(|| panic!("{id} is not drawn"))
}

#[track_caller]
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    let center = at(cx, id).center();
    cx.simulate_click(center, Modifiers::none());
    redraw(root, cx);
}

/// What the dialog open asks to update.
fn asked(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<Kind> {
    root.read_with(cx, |root, cx| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        match live.dialog(cx) {
            Some(Dialog::DeviceUpdate(d)) => match &d.ask {
                UpdateAsk::Together(ask) => ask.targets.iter().map(|t| t.kind.clone()).collect(),
                _ => panic!("another way to ask"),
            },
            _ => panic!("nothing is asked"),
        }
    })
}

/// The commands sent, by what each is for.
fn commands(sent: impl Fn() -> Option<Value>) -> Vec<(String, Value)> {
    let mut all: Vec<_> = std::iter::from_fn(sent)
        .filter(|wire| wire["type"] != "setup.get")
        .map(|wire| {
            let of = [&wire["machine"], &wire["device"]].into_iter().find(|of| !of.is_null());
            (
                wire["type"].as_str().unwrap().to_owned(),
                of.cloned().unwrap_or_default(),
            )
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_string().cmp(&b.1.to_string())));
    all
}

fn category(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Category> {
    root.read_with(cx, |root, cx| root.settings_page(cx).category())
}

#[gpui::test]
fn c1_a_machine_with_a_daemon_and_a_senju_is_one_row(app: &mut TestAppContext) {
    let (_root, cx, _sent) = opened(app, &two(), NEW);
    assert!(drawn(cx, "machine-row-m1").is_some());
    assert!(drawn(cx, "machine-row-m2").is_some());
    assert!(
        drawn(cx, "machine-row-s1").is_none(),
        "Senju is in the row of its machine"
    );
    assert!(drawn(cx, "machine-row-hub").is_none(), "and so is the Gasho server");
}

#[gpui::test]
fn c2_a_machine_s_page_tells_the_versions_and_the_logins(app: &mut TestAppContext) {
    let (root, cx, sent) = opened(app, &two(), NEW);
    press(&root, cx, "machine-row-m1");
    assert!(drawn(cx, "machines-list").is_none(), "in the place of the list");
    for part in [
        "machine-page",
        "machine-version-hub",
        "machine-version-daemon",
        "machine-version-senju",
        "machine-screen",
    ] {
        assert!(drawn(cx, part).is_some(), "{part}");
    }
    // Its tools are asked for as it opens, and no other machine's.
    let get = sent().expect("setup.get is sent");
    assert_eq!((&get["type"], &get["machine"]), (&json!("setup.get"), &json!("m1")));
    let tools = json!([
        {"id": "claude", "installed": true, "version": "2.1.0", "login": "available", "canLogin": true},
        {"id": "codex", "installed": true, "version": "0.60.0", "login": "loginRequired", "canLogin": true},
        {"id": "git", "installed": false}
    ]);
    let answer = json!({"type": "command.result", "requestId": get["requestId"], "machine": "m1",
        "result": {"ok": true, "setupTools": tools}});
    root.update(cx, |root, cx| root.ws_event(hub_event(answer), cx));
    redraw(&root, cx);
    assert!(drawn(cx, "software-stands-claude").is_some(), "logged in to");
    assert!(drawn(cx, "software-act-codex").is_some(), "to log in to");
    assert!(drawn(cx, "software-act-git").is_some(), "to install");
    for product in ["claude", "codex"] {
        assert!(at(cx, &format!("software-version-{product}")).size.height > px(0.));
    }

    press(&root, cx, "machines-to-list");
    assert!(drawn(cx, "machines-list").is_some() && drawn(cx, "machine-page").is_none());
    // One without a Senju has nothing of the screen.
    press(&root, cx, "machine-row-m2");
    assert!(drawn(cx, "machine-version-daemon").is_some());
    assert!(drawn(cx, "machine-version-senju").is_none() && drawn(cx, "machine-screen").is_none());
}

#[gpui::test]
fn c3_the_update_of_a_machine_is_of_what_is_on_it_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = opened(app, &two(), NEW);
    press(&root, cx, "machine-update-m2");
    assert!(
        drawn(cx, "machine-page").is_none(),
        "the button in the row is not the row"
    );
    assert_eq!(asked(&root, cx), [Kind::Daemon("m2".into())]);
    press(&root, cx, "confirm-run");
    assert_eq!(commands(sent), [("daemon.update".to_owned(), json!("m2"))]);
}

#[gpui::test]
fn c3_all_that_is_on_the_machine_is_updated_at_once(app: &mut TestAppContext) {
    let (root, cx, sent) = opened(app, &two(), NEW);
    press(&root, cx, "machine-update-m1");
    assert!(drawn(cx, "update-all-name-0").is_some());
    assert!(drawn(cx, "update-all-name-1").is_none(), "one line to a machine");
    press(&root, cx, "confirm-run");
    assert_eq!(
        commands(sent),
        [
            ("daemon.update".to_owned(), json!("m1")),
            ("hub.update".to_owned(), Value::Null),
            ("senju.update".to_owned(), json!("s1")),
        ]
    );
}

#[gpui::test]
fn c4_the_settings_open_at_the_machines_while_an_update_is_out(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    assert_eq!(category(&root, cx), Some(Category::Devices));
    assert!(drawn(cx, "settings-update-badge").is_some());
    assert!(drawn(cx, "machines-can-update").is_some());

    // All are up to date: the first category.
    root.update(cx, |root, cx| {
        root.close_settings(cx);
        let latest = json!({"daemon": "1.133.2", "hub": "1.133.1", "senju": "1.133.0", "checkedAt": 1.0});
        live(root).machines.latest = serde_json::from_value(latest).unwrap();
        root.go(Route::Settings, cx);
    });
    redraw(&root, cx);
    assert_ne!(category(&root, cx), Some(Category::Devices));
    assert!(drawn(cx, "machines-list").is_none());
    assert!(drawn(cx, "settings-update-badge").is_none());
}

#[gpui::test]
fn c5_a_phone_does_not_add_a_machine(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    assert!(drawn(cx, "machines-add").is_some());
    touch::set_for_test(true);
    redraw(&root, cx);
    let (add, device) = (drawn(cx, "machines-add"), drawn(cx, "machines-add-device"));
    touch::set_for_test(false);
    assert!(add.is_none());
    assert!(device.is_some(), "a device is added from any");
}

#[gpui::test]
fn c6_the_sidebar_has_no_devices_and_the_settings_no_versions(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    root.update(cx, |root, _| {
        let pages: Vec<_> = items::first(live(root)).into_iter().map(|item| item.page).collect();
        assert!(!pages.contains(&"devices"), "{pages:?}");
        assert!(trial::settings_badge(live(root)).is_some(), "「設定」 has its mark");
    });
    assert!(drawn(cx, "nav-devices").is_none() && drawn(cx, "nav-settings").is_some());
    assert!(drawn(cx, "settings-category:端末").is_some());
    assert!(drawn(cx, "settings-category:バージョン").is_none());
}

#[gpui::test]
fn c7_the_list_tells_nothing_of_logins_and_sessions(app: &mut TestAppContext) {
    // m1 runs the Gasho server and a session, and is not logged in to Claude Code.
    let (root, cx, _sent) = opened(app, &two(), NEW);
    // All are up to date, so that a login is what there is to tell.
    root.update(cx, |root, _| {
        let latest = json!({"daemon": "1.133.2", "hub": "1.133.1", "senju": "1.133.0", "checkedAt": 1.0});
        live(root).machines.latest = serde_json::from_value(latest).unwrap();
    });
    redraw(&root, cx);
    root.read_with(cx, |root, cx| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        let devices = &root.devices.read(cx).page;
        let said = |logins| {
            let clock = Clock::new(now_ms());
            let standing = cards::standing(live, devices, &root.together, None, logins, &clock);
            (standing.summary.title, standing.summary.sub)
        };
        let tells = |(title, sub): (String, Option<String>)| format!("{title}{}", sub.unwrap_or_default());
        // What the 端末 screen of Gasho says of it, and this list does not.
        assert_ne!(said(true), said(false));
        assert!(!tells(said(false)).contains("Claude"), "{:?}", said(false));
    });
    // A row is the system, the name over how it stands, the marks of what is on it, and its button.
    let row = at(cx, "machine-row-m1");
    assert_eq!(row.size.height, px(64.), "one line under the name");
    let (name, state) = (at(cx, "machine-name-m1"), at(cx, "machine-state-m1"));
    assert!(name.bottom() <= state.top() && state.bottom() <= row.bottom());
}

#[gpui::test]
fn c8_older_ones_have_rows_of_their_own_and_are_updated(app: &mut TestAppContext) {
    let (root, cx, sent) = opened(app, &older(), NEW);
    for row in ["m1", "s1", "hub"] {
        assert!(drawn(cx, &format!("machine-row-{row}")).is_some(), "{row}");
        assert!(drawn(cx, &format!("machine-update-{row}")).is_some(), "{row}");
    }
    press(&root, cx, "machine-update-s1");
    assert_eq!(asked(&root, cx), [Kind::Senju("s1".into())]);
    press(&root, cx, "confirm-run");
    assert_eq!(commands(sent), [("senju.update".to_owned(), json!("s1"))]);
}

#[gpui::test]
fn c9_update_all_updates_everything_at_once(app: &mut TestAppContext) {
    let (root, cx, sent) = opened(app, &two(), NEW);
    press(&root, cx, "machines-update-all");
    assert_eq!(asked(&root, cx).len(), 4);
    assert!(drawn(cx, "update-all-name-1").is_some() && drawn(cx, "update-all-name-2").is_none());
    press(&root, cx, "confirm-run");
    assert_eq!(
        commands(sent),
        [
            ("daemon.update".to_owned(), json!("m1")),
            ("daemon.update".to_owned(), json!("m2")),
            ("hub.update".to_owned(), Value::Null),
            ("senju.update".to_owned(), json!("s1")),
        ]
    );
    assert!(drawn(cx, "update-lock-panel").is_some());
}

#[gpui::test]
fn c10_nothing_is_over_another_in_a_window_320_wide(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    cx.simulate_resize(size(px(320.), px(1600.)));
    redraw(&root, cx);
    let inside = |cx: &mut VisualTestContext, id: &str| {
        let bounds = at(cx, id);
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(320.),
            "{id}: {bounds:?}"
        );
        bounds
    };
    for row in ["m1", "m2"] {
        let (name, state) = (
            inside(cx, &format!("machine-name-{row}")),
            inside(cx, &format!("machine-state-{row}")),
        );
        let update = inside(cx, &format!("machine-update-{row}"));
        assert!(name.right() <= update.left() && state.right() <= update.left());
        assert!(name.bottom() <= state.top());
    }
    let (said, all) = (inside(cx, "machines-can-update"), inside(cx, "machines-update-all"));
    assert!(said.bottom() <= all.top() || said.right() <= all.left());
    inside(cx, "machines-add");
    inside(cx, "machines-add-device");

    press(&root, cx, "machine-row-m1");
    for part in [
        "machine-update",
        "machine-version-hub",
        "machine-version-senju",
        "machine-policy-0",
        "software-claude",
        "software-qwen",
    ] {
        inside(cx, part);
    }
    let (first, second) = (at(cx, "software-claude"), at(cx, "software-codex"));
    assert!(first.right() <= second.left() || first.bottom() <= second.top());
}

// What the keys do: a row opens its machine, and the button in it is its own.
#[gpui::test]
fn the_keys_open_a_machine_and_its_button_is_its_own(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    let focus = |root: &Entity<Root>, cx: &mut VisualTestContext, stop: &str| {
        let handle = root.read_with(cx, |root, cx| root.settings_page(cx).stops.get(stop.to_owned(), cx));
        cx.update(|window, cx| {
            window.activate_window();
            window.focus(&handle, cx);
        });
        redraw(root, cx);
    };
    focus(&root, cx, "machine-update-m1");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(asked(&root, cx).len(), 3);
    root.update(cx, |root, cx| root.close_modal(cx));
    redraw(&root, cx);
    assert!(drawn(cx, "machine-page").is_none());
    focus(&root, cx, "machine-row-m1");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(drawn(cx, "machine-page").is_some());
}

// 「登録を取り消す」 of a machine takes its Senju's registration back too.
#[gpui::test]
fn what_is_beside_a_gasho_daemon_is_known(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    root.read_with(cx, |root, cx| {
        assert_eq!(root.registered_beside("m1", cx), ["s1"]);
        assert!(root.registered_beside("m2", cx).is_empty());
    });
}

#[gpui::test]
fn c11_a_row_stands_as_the_prototype_has_it(app: &mut TestAppContext) {
    let mut told = two();
    told["list"][1]["connected"] = json!(false);
    told["list"][1]["agents"] = json!({"claude": {"status": "available", "version": "2.1.380"}});
    told["list"][0]["agents"] = json!({});
    let (root, cx, _sent) = opened(app, &told, NEW);
    for row in ["m1", "m2"] {
        let (name, state) = (
            at(cx, &format!("machine-name-{row}")),
            at(cx, &format!("machine-state-{row}")),
        );
        assert!(name.bottom() <= state.top(), "how it stands is under its name");
        let dot = at(cx, &format!("machine-dot-{row}"));
        assert_eq!(name.left(), dot.left(), "and from where the name is");
    }
    assert!(
        drawn(cx, "machine-mark-Claude Code").is_some(),
        "what an offline machine had is told still"
    );
    press(&root, cx, "machine-row-m2");
    let (version, dot) = (at(cx, "software-version-claude"), at(cx, "machine-page-dot-m2"));
    assert!(version.size.width > px(0.) && dot.left() < at(cx, "machine-page").center().x);
    assert!(drawn(cx, "software-stands-claude").is_some());
}

#[gpui::test]
fn the_dialog_to_add_a_machine_is_in_the_middle_of_the_window(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    press(&root, cx, "machines-add");
    redraw(&root, cx);
    let (panel, add) = (at(cx, "modal-panel"), at(cx, "setup-add"));
    assert!(panel.size.height > px(200.), "{panel:?}");
    assert!((panel.center().y - px(800.)).abs() < px(2.), "{panel:?}");
    assert!(add.bottom() <= panel.bottom(), "{add:?} in {panel:?}");
}

#[gpui::test]
fn the_menu_of_this_app_stays_at_the_right_of_its_name(app: &mut TestAppContext) {
    let (root, cx, _sent) = opened(app, &two(), NEW);
    let names = [
        "手元の Mac",
        "とても長い名前を付けた手元の Mac の端末です",
        "a-very-long-name-of-a-device-without-any-space-in-it",
    ];
    for (width, name) in [320., 600.]
        .into_iter()
        .flat_map(|width| names.map(|name| (width, name)))
    {
        cx.simulate_resize(size(px(width), px(1600.)));
        let this = json!([{"id": "dev", "kind": "browser", "name": name, "createdAt": 1.0, "current": true}]);
        root.update(cx, |root, cx| {
            (root.devices).update(cx, |devices, _| {
                devices.page.rows = serde_json::from_value(this).unwrap()
            });
        });
        redraw(&root, cx);
        let (card, menu) = (at(cx, "machines-app"), at(cx, "machine-menu-app"));
        let (named, checked) = (at(cx, "machines-app-name"), at(cx, "machines-checked"));
        let all = format!("{width} {name}: {card:?} {menu:?} {named:?} {checked:?}");
        assert!(
            card.right() - menu.right() <= px(16.),
            "at the right of the card: {all}"
        );
        assert!(menu.bottom() <= checked.bottom(), "and in no row of its own: {all}");
        assert!(named.right() <= menu.left(), "the name ends before it: {all}");
        assert!(named.bottom() <= at(cx, "machines-app-version").top(), "{all}");
    }
}

/// 4rtofl/Gasho.GPUI#1268: the Gasho server is 「中継サーバー」 here and a working server 「マシン」, while an update runs, once
/// the connection is lost, and in the dialog that asks.
#[test]
fn the_screen_says_neither_gasho_server_nor_working_server() {
    use crate::ui::detail::layer_tests::Written;

    let written = std::sync::Arc::new(Written::default());
    let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
    let (root, cx, _) = opened(&mut app, &two(), NEW);
    // The rest of the window is not of this screen, and says 「Gasho サーバー」 as before.
    let plain = |written: &Written| {
        for earlier in [
            "Gasho サーバー：",
            "Gasho サーバーにつながると出します",
            "Gasho サーバー・",
            "working server はまだありません",
            "working server 2 台",
        ] {
            assert!(!written.says(earlier), "{earlier}: {:?}", written.lines());
        }
    };
    plain(&written);

    // Its update at its restart, as the sentence at the top tells it.
    root.update(cx, |root, _| {
        let progress = json!({"version": NEW, "step": "restart", "at": now_ms()});
        let server = json!({"version": "1.133.1", "update": {"canUpdate": true, "progress": progress}});
        live(root).machines.server = serde_json::from_value(server).unwrap();
    });
    redraw(&root, cx);
    assert!(written.says("中継サーバー：切り替えて"), "{:?}", written.lines());
    plain(&written);

    // The connection lost.
    root.update(cx, |root, _| {
        live(root).machines.server = None;
        live(root).link = Link::Reconnecting;
    });
    redraw(&root, cx);
    assert!(
        written.says("中継サーバーにつながっていません"),
        "{:?}",
        written.lines()
    );
    plain(&written);

    // No machine yet.
    root.update(cx, |root, _| {
        live(root).link = Link::Online;
        live(root).machines.list = vec![].into();
        live(root).machines.senju = serde_json::from_value(json!([])).unwrap();
    });
    redraw(&root, cx);
    assert!(written.says("マシンはまだありません"), "{:?}", written.lines());
    plain(&written);
}
