// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「モニタ」, by what 4rtofl/Gasho.GPUI#1259 asks of it, in its order: a test named `cN_…` is of its condition N.

use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::trial::monitor::Series;
use gpui::{
    Bounds, Entity, Modifiers, Pixels, TestAppContext, TestDispatcher, VisualTestContext, WindowVisibility, px, size,
};
use serde_json::{Value, json};

use crate::ui::anim::set_motion_reduced;
use crate::ui::detail::layer_tests::Written;
use crate::ui::parts::drawn as drawings;
use crate::ui::tab_stops::session_tests::{self, hub, session};
use crate::ui::tests::hub_event;
use crate::ui::{Root, Route, Screen, ws};

const WATCH: &[&str] = &["monitor.watch"];

/// A working server whose gasho-daemon can be watched.
fn machine(id: &str, name: &str) -> Value {
    let session = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true});
    json!({"id": id, "name": name, "connected": true, "canMonitor": true, "sessions": [session]})
}

/// The window on s1 of m1, in front, with the working servers `machines`.
fn window(app: &mut TestAppContext, machines: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    root.update(cx, |root, cx| {
        root.window_active = true;
        set_machines(root, machines);
        root.sync_forms(cx);
    });
    cx.update(|_, cx| set_motion_reduced(cx, true));
    cx.simulate_resize(size(px(1280.), px(900.)));
    settle(&root, cx);
    (root, cx)
}

fn set_machines(root: &mut Root, machines: Value) {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live.machines.list = serde_json::from_value(machines).expect("machines");
}

/// [`window`], writing down the words it draws.
fn written_window(written: &Arc<Written>) -> TestAppContext {
    TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone())
}

/// The window drawn until what opens is in its place.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        session_tests::redraw(root, cx);
    }
}

/// Writes down the words in the window now, and no others. Its lines are laid out again in another size, as those drawn a
/// frame ago are not, and so would not be written down.
fn write_down(written: &Written, root: &Entity<Root>, cx: &mut VisualTestContext) {
    let size = cx.update(|window, _| window.rem_size());
    written.clear();
    for size in [size + px(1.), size] {
        cx.update(|window, _| {
            window.set_rem_size(size);
            window.refresh();
        });
        session_tests::redraw(root, cx);
    }
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    drawn(cx, selector).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let center = at(cx, selector).center();
    cx.simulate_click(center, Modifiers::none());
    settle(root, cx);
}

/// 「モニタ」 opened from the screen.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.go(Route::Settings, cx));
    settle(root, cx);
    press(root, cx, "settings-category:モニタ");
}

/// All that gasho-daemon tells, read `seconds` after the first.
fn sample(seconds: f64, more: Value) -> Value {
    const GB: f64 = 1024. * 1024. * 1024.;
    let mut sample = json!({
        "at": seconds * 1000.,
        "cpu": {"usage": 12, "cores": [1, 2, 3, 4], "load1": 2.31},
        "memory": {"total": 32. * GB, "used": 17. * GB},
        "gpus": [{"id": "a", "name": "GeForce RTX 4090", "usage": 45, "memoryUsed": 3. * GB, "memoryTotal": 12. * GB}],
        "disks": [{"mount": "/", "total": 512. * GB, "used": 412. * GB}],
        "diskIo": {"readBytesPerSec": 1536, "writeBytesPerSec": 820},
        "net": {"rxBytesPerSec": 2048, "txBytesPerSec": 512}
    });
    let given = more.as_object().expect("fields").clone();
    sample.as_object_mut().expect("fields").extend(given);
    sample
}

/// gasho-hub's `machine.monitor` of `machine`, drawn: as it is sent, without `sample` where that is null.
fn tell(root: &Entity<Root>, cx: &mut VisualTestContext, machine: &str, sample: &Value) {
    let mut message = json!({"type": "machine.monitor", "machine": machine});
    if !sample.is_null() {
        message["sample"] = sample.clone();
    }
    root.update(cx, |root, cx| root.ws_event(hub_event(message), cx));
    cx.run_until_parked();
}

fn watching(machine: &str) -> Value {
    json!({"type": "monitor.watch", "machine": machine})
}

/// Nothing is watched.
fn watching_none() -> Value {
    json!({"type": "monitor.watch"})
}

#[test]
fn c1_the_values_of_the_machine_picked_come_and_go_on_changing() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let (root, cx) = window(&mut app, json!([machine("m1", "box"), machine("m2", "mac")]));
    let sent = hub(&root, cx, WATCH);
    open(&root, cx);
    assert_eq!(sent(), watching("m1"), "the first, until one is picked");
    press(&root, cx, "monitor-machine-field");
    press(&root, cx, "monitor-machine-option-1");
    assert_eq!(sent(), watching("m2"));

    tell(&root, cx, "m2", &sample(0., json!({})));
    for shown in [
        "12%",
        "4 コア・負荷 2.31",
        "53%",
        "17.0 / 32.0 GB",
        "GeForce RTX 4090",
        "45%",
        "3.0 / 12.0 GB",
        "412 / 512 GB",
        "最大 1.5 KB/秒",
        "最大 2.0 KB/秒",
        "読み込み 1.5 KB/秒",
        "書き込み 820 B/秒",
        "受信 2.0 KB/秒",
        "送信 512 B/秒",
        "2 秒ごとに更新",
    ] {
        assert!(written.drew(shown), "{shown}");
    }
    written.clear();
    tell(&root, cx, "m2", &sample(2., json!({"cpu": {"usage": 34}})));
    assert!(written.drew("34%"), "with nothing else drawing the window again");
    write_down(&written, &root, cx);
    assert!(!written.drew("12%"));

    // What comes late of the one watched before is not shown as the one's that is watched now.
    tell(&root, cx, "m1", &sample(4., json!({"cpu": {"usage": 99}})));
    write_down(&written, &root, cx);
    assert!(written.drew("34%") && !written.drew("99%"));
}

#[test]
fn c1_where_no_value_comes_any_more_it_says_so() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let (root, cx) = window(&mut app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    open(&root, cx);
    tell(&root, cx, "m1", &sample(0., json!({})));
    written.clear();
    cx.executor().advance_clock(Duration::from_secs(11));
    cx.run_until_parked();
    assert!(written.drew("更新が止まっています。"), "with no value to draw it again");
    write_down(&written, &root, cx);
    assert!(written.drew("12%"), "the last value stays");
    assert!(!written.drew("2 秒ごとに更新"));

    tell(&root, cx, "m1", &sample(13., json!({})));
    write_down(&written, &root, cx);
    assert!(written.drew("2 秒ごとに更新") && !written.drew("更新が止まっています。"));
    tell(&root, cx, "m1", &Value::Null);
    write_down(&written, &root, cx);
    assert!(written.drew("更新が止まっています。") && !written.drew("2 秒ごとに更新"));
}

#[gpui::test]
fn c2_the_values_that_came_are_drawn_as_lines(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    open(&root, cx);
    for i in 0..5 {
        tell(
            &root,
            cx,
            "m1",
            &sample(f64::from(i) * 2., json!({"cpu": {"usage": i}})),
        );
    }
    for graph in ["cpu", "memory", "gpu-0", "disk", "network"] {
        let bounds = at(cx, &format!("monitor-{graph}-graph"));
        assert!(bounds.size.width > px(200.), "{graph}: {bounds:?}");
        assert_eq!(bounds.size.height, px(56.), "{graph}");
    }
    let line = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            root.monitor.read(cx).histories["m1"].line(Series::Cpu)[0].len()
        })
    };
    assert_eq!(line(&root, cx), 5);

    // Closed and opened again, they are there still.
    root.update(cx, |root, cx| root.close_settings(cx));
    settle(&root, cx);
    open(&root, cx);
    tell(&root, cx, "m1", &sample(12., json!({})));
    assert_eq!(line(&root, cx), 6);
}

type Act = fn(&Entity<Root>, &mut VisualTestContext);

#[gpui::test]
fn c3_left_closed_or_not_seen_it_says_that_nothing_is_watched(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!([machine("m1", "box")]));
    let sent = hub(&root, cx, WATCH);
    open(&root, cx);
    assert_eq!(sent(), watching("m1"));
    let ways: [(&str, Act, Act); 5] = [
        (
            "another category",
            |root, cx| press(root, cx, "settings-category:通知"),
            |root, cx| press(root, cx, "settings-category:モニタ"),
        ),
        (
            "Esc",
            |root, cx| session_tests::press_and_let_go(root, cx, "escape"),
            open,
        ),
        (
            "the close button",
            |root, cx| press(root, cx, "settings-modal-close"),
            open,
        ),
        (
            "behind another window",
            |root, cx| root.update(cx, |root, cx| root.window_activation_changed(false, cx)),
            |root, cx| root.update(cx, |root, cx| root.window_activation_changed(true, cx)),
        ),
        (
            "not seen",
            |_, cx| cx.simulate_visibility_change(WindowVisibility::Hidden),
            |_, cx| cx.simulate_visibility_change(WindowVisibility::Visible),
        ),
    ];
    for (how, leave, back) in ways {
        leave(&root, cx);
        assert_eq!(sent(), watching_none(), "{how}");
        back(&root, cx);
        assert_eq!(sent(), watching("m1"), "{how}, and back");
    }
}

#[test]
fn c3_behind_another_window_the_last_values_stay_and_it_says_they_stopped() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let (root, cx) = window(&mut app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    open(&root, cx);
    tell(&root, cx, "m1", &sample(0., json!({})));
    root.update(cx, |root, cx| root.window_activation_changed(false, cx));
    settle(&root, cx);
    write_down(&written, &root, cx);
    assert!(written.drew("12%"));
    assert!(written.drew("ウィンドウが後ろにあるあいだは、更新を止めています。"));
    assert!(!written.drew("2 秒ごとに更新"));
}

#[gpui::test]
fn c4_connected_again_it_is_watched_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!([machine("m1", "box")]));
    let sent = hub(&root, cx, WATCH);
    open(&root, cx);
    assert_eq!(sent(), watching("m1"));
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
    });
    settle(&root, cx);
    root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx));
    assert_eq!(sent(), watching("m1"));

    // Closed while the connection was lost, it is not.
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
        root.close_settings(cx);
    });
    settle(&root, cx);
    root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx));
    settle(&root, cx);
    open(&root, cx);
    assert_eq!(sent(), watching("m1"));
    root.update(cx, |root, cx| root.close_settings(cx));
    settle(&root, cx);
    assert_eq!(sent(), watching_none(), "it was told once, as it was opened");
}

#[test]
fn c5_a_gpu_that_cannot_be_read_says_so_and_the_rest_is_shown() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let (root, cx) = window(&mut app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    open(&root, cx);
    let gpu = |more: Value| {
        let mut gpu = json!({"id": "a", "name": "Arc", "vendor": "intel"});
        gpu.as_object_mut()
            .expect("fields")
            .extend(more.as_object().expect("fields").clone());
        json!([gpu])
    };
    for (i, (gpus, said)) in [
        (Value::Null, "GPU の値を読めません"),
        (json!([]), "GPU はありません"),
        (
            gpu(json!({"unreadable": "driver"})),
            "nvidia-smi を使えないため、使用率を読めません",
        ),
        (
            gpu(json!({"unreadable": "permission", "clockMhz": 300, "clockMaxMhz": 1450})),
            "権限が無いため、使用率を読めません",
        ),
        (
            gpu(json!({"unreadable": "unsupported"})),
            "この GPU の使用率は読めません",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        tell(&root, cx, "m1", &sample(i as f64 * 2., json!({"gpus": gpus})));
        write_down(&written, &root, cx);
        assert!(written.drew(said), "{said}");
        for shown in ["12%", "53%", "412 / 512 GB", "受信 2.0 KB/秒"] {
            assert!(written.drew(shown), "{said}: {shown}");
        }
        assert_eq!(written.drew("300 / 1,450 MHz"), said.starts_with("権限"), "{said}");
    }
}

#[test]
fn c6_each_of_two_gpus_is_shown() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let (root, cx) = window(&mut app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    open(&root, cx);
    let gpus = json!([{"id": "a", "name": "RTX 4090", "usage": 91}, {"id": "b", "vendor": "amd", "usage": 7}]);
    tell(&root, cx, "m1", &sample(0., json!({"gpus": gpus})));
    for shown in ["RTX 4090", "91%", "AMD GPU", "7%"] {
        assert!(written.drew(shown), "{shown}");
    }
    let (first, second) = (at(cx, "monitor-gpu-0"), at(cx, "monitor-gpu-1"));
    assert!(!first.intersects(&second), "{first:?} {second:?}");
}

#[test]
fn c7_an_older_gasho_daemon_is_not_watched_and_it_says_to_update_it() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let mut old = machine("m1", "box");
    old.as_object_mut().expect("fields").remove("canMonitor");
    let (root, cx) = window(&mut app, json!([old]));
    let sent = hub(&root, cx, WATCH);
    open(&root, cx);
    assert!(written.drew("gasho-daemon と Gasho サーバーを更新すると見られます。"));
    // Another that can be watched does not take its place by itself.
    root.update(cx, |root, _| set_machines(root, json!([old, machine("m2", "mac")])));
    settle(&root, cx);
    write_down(&written, &root, cx);
    assert!(written.drew("gasho-daemon と Gasho サーバーを更新すると見られます。"));
    press(&root, cx, "monitor-machine-field");
    press(&root, cx, "monitor-machine-option-1");
    assert_eq!(sent(), watching("m2"), "the first told to gasho-hub");

    // Updated while it is shown, it is watched.
    press(&root, cx, "monitor-machine-field");
    press(&root, cx, "monitor-machine-option-0");
    assert_eq!(sent(), watching_none());
    root.update(cx, |root, _| set_machines(root, json!([machine("m1", "box")])));
    settle(&root, cx);
    assert_eq!(sent(), watching("m1"));
}

/// gasho-hub tells `canMonitor` of a working server connected only: one offline is not said to be older.
#[test]
fn c7_a_working_server_offline_is_said_to_be_offline_and_not_to_be_updated() {
    const OUTDATED: &str = "gasho-daemon と Gasho サーバーを更新すると見られます。";
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let mut offline = machine("m1", "box");
    offline["connected"] = json!(false);
    offline.as_object_mut().expect("fields").remove("canMonitor");
    let (root, cx) = window(&mut app, json!([offline]));
    let sent = hub(&root, cx, WATCH);
    open(&root, cx);
    assert!(written.drew("working server がオフラインです。"));
    assert!(!written.drew(OUTDATED), "before any value came");

    root.update(cx, |root, _| set_machines(root, json!([machine("m1", "box")])));
    settle(&root, cx);
    assert_eq!(sent(), watching("m1"), "the first told to gasho-hub");
    tell(&root, cx, "m1", &sample(0., json!({})));

    // It goes offline: that no value follows comes with it.
    tell(&root, cx, "m1", &Value::Null);
    root.update(cx, |root, _| set_machines(root, json!([offline])));
    settle(&root, cx);
    write_down(&written, &root, cx);
    assert!(written.drew("working server がオフラインです。最後に受け取った値を出しています。"));
    assert!(written.drew("12%"));
    assert!(!written.drew(OUTDATED), "over its last values");
    assert_eq!(sent(), watching_none());

    // Connected again, it is watched again.
    root.update(cx, |root, _| set_machines(root, json!([machine("m1", "box")])));
    settle(&root, cx);
    assert_eq!(sent(), watching("m1"));
}

/// gasho-hub tells that no value follows before it tells that the working server is gone.
#[test]
fn a_working_server_removed_leaves_its_place_to_another() {
    let written = Arc::new(Written::default());
    let mut app = written_window(&written);
    let (root, cx) = window(&mut app, json!([machine("m1", "box"), machine("m2", "mac")]));
    let sent = hub(&root, cx, WATCH);
    open(&root, cx);
    press(&root, cx, "monitor-machine-field");
    press(&root, cx, "monitor-machine-option-1");
    assert_eq!(sent(), watching("m1"));
    assert_eq!(sent(), watching("m2"));
    tell(&root, cx, "m2", &sample(0., json!({})));
    tell(&root, cx, "m2", &Value::Null);
    assert!(written.drew("更新が止まっています。"));

    root.update(cx, |root, cx| {
        root.ws_event(hub_event(json!({"type": "machine.removed", "id": "m2"})), cx);
    });
    settle(&root, cx);
    assert_eq!(sent(), watching("m1"));
    write_down(&written, &root, cx);
    assert!(!written.drew("12%"), "the values of the one removed");
}

#[gpui::test]
fn c8_a_value_draws_neither_the_window_s_state_nor_the_settings_nor_the_conversation(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    open(&root, cx);
    tell(&root, cx, "m1", &sample(0., json!({})));
    let (rest, monitor) = root.read_with(cx, |root, _| {
        let rest = [
            root.conversation_shown(),
            root.settings.entity_id(),
            root.sidebar_view.entity_id(),
            root.composer.entity_id(),
            root.tabs_view.entity_id(),
            root.dock.entity_id(),
        ];
        (rest, root.monitor.entity_id())
    });
    let rest: Vec<_> = rest.into_iter().chain([root.entity_id()]).collect();
    let times = |rest: &[gpui::EntityId]| -> Vec<usize> { rest.iter().map(|id| drawings::times(*id)).collect() };
    let (before, monitor_before) = (times(&rest), drawings::times(monitor));
    for i in 1..4 {
        tell(
            &root,
            cx,
            "m1",
            &sample(f64::from(i) * 2., json!({"cpu": {"usage": i}})),
        );
    }
    assert_eq!(times(&rest), before, "the rest of the window");
    assert_eq!(drawings::times(monitor), monitor_before + 3);

    // Once it is not shown, a value come late draws nothing.
    root.update(cx, |root, cx| root.close_settings(cx));
    settle(&root, cx);
    let (before, monitor_before) = (times(&rest), drawings::times(monitor));
    tell(&root, cx, "m1", &sample(8., json!({})));
    assert_eq!((times(&rest), drawings::times(monitor)), (before, monitor_before));
}

#[gpui::test]
fn c9_the_values_and_the_lines_lie_apart_in_a_wide_and_a_narrow_window(app: &mut TestAppContext) {
    let long = "A GPU with a name far longer than there is room for in a window 320 wide";
    let gpus = json!([
        {"id": "a", "name": long, "usage": 100, "memoryUsed": 1e12, "memoryTotal": 1e12},
        {"id": "b", "name": long, "vendor": "intel", "unreadable": "permission", "clockMhz": 1200, "clockMaxMhz": 2100}
    ]);
    let mount = "/a/folder/far/longer/than/there/is/room/for/in/a/narrow/window";
    let disks = json!([
        {"mount": "/", "total": 5e11, "used": 4e11}, {"mount": mount, "total": 2e13, "used": 1e13}
    ]);
    let (root, cx) = window(app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    for (width, columns) in [(1280., 2), (320., 1)] {
        cx.simulate_resize(size(px(width), px(900.)));
        settle(&root, cx);
        open(&root, cx);
        for i in 0..3 {
            let more = json!({"gpus": gpus, "disks": disks});
            tell(
                &root,
                cx,
                "m1",
                &sample(f64::from(width) * 10. + f64::from(i) * 2., more),
            );
        }
        let page = at(cx, "settings-modal-page");
        let tiles =
            ["cpu", "memory", "gpu-0", "gpu-1", "disk", "network"].map(|tile| at(cx, &format!("monitor-{tile}")));
        for (i, tile) in tiles.iter().enumerate() {
            assert!(
                tile.left() >= page.left() && tile.right() <= page.right(),
                "{width}: the tile {i} {tile:?} in {page:?}"
            );
            for other in &tiles[i + 1..] {
                assert!(!tile.intersects(other), "{width}: {tile:?} and {other:?}");
            }
        }
        assert_eq!(tiles[0].top() == tiles[1].top(), columns == 2, "{width}: side by side");
        for (tile, parts) in [
            ("cpu", &["title", "value", "note", "graph"][..]),
            ("memory", &["title", "value", "note", "graph"]),
            ("gpu-0", &["title", "value", "note", "graph"]),
            ("gpu-1", &["title", "note", "why"]),
            ("disk", &["title", "value", "0", "1", "speeds", "graph"]),
            ("network", &["title", "value", "speeds", "graph"]),
        ] {
            let frame = at(cx, &format!("monitor-{tile}"));
            let parts: Vec<_> = (parts.iter())
                .map(|part| (part, at(cx, &format!("monitor-{tile}-{part}"))))
                .collect();
            for (i, (part, bounds)) in parts.iter().enumerate() {
                assert!(
                    bounds.left() >= frame.left() && bounds.right() <= frame.right(),
                    "{width}: {part} {bounds:?} in the tile {tile} {frame:?}"
                );
                for (other, others) in &parts[i + 1..] {
                    assert!(!bounds.intersects(others), "{width}: {part} and {other} of {tile}");
                }
            }
        }
        root.update(cx, |root, cx| root.close_settings(cx));
        settle(&root, cx);
    }
}

#[gpui::test]
fn the_page_scrolls_by_itself_and_starts_at_its_top(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!([machine("m1", "box")]));
    let _sent = hub(&root, cx, WATCH);
    cx.simulate_resize(size(px(1280.), px(700.)));
    settle(&root, cx);
    open(&root, cx);
    let gpus: Vec<_> = (0..8).map(|i| json!({"id": i.to_string(), "usage": i})).collect();
    tell(&root, cx, "m1", &sample(0., json!({"gpus": gpus})));
    let (page, top) = (at(cx, "settings-modal-page"), at(cx, "monitor-cpu").top());
    cx.simulate_event(gpui::ScrollEvent {
        position: page.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-60.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(at(cx, "monitor-cpu").top(), top - px(60.));
    press(&root, cx, "settings-category:通知");
    press(&root, cx, "settings-category:モニタ");
    assert_eq!(at(cx, "monitor-cpu").top(), top);
}
