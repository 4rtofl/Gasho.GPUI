// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the views are told of the app since plugin API 2.2 (4rtofl/Gasho.GPUI#861): the clock, whether the person can see
//! it, and what their plugin keeps on this device.

use std::path::{Path, PathBuf};

use gasho_gpui::config;
use gpui::WindowVisibility;

use super::*;

/// [`window`], of a gasho-hub that relays the plugin API 2 `api`, keeping its settings at `path`.
fn told<'a>(
    app: &'a mut TestAppContext,
    api: &str,
    path: &Path,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    let (root, cx, sent) = window(app);
    root.update(cx, |root, _| {
        root.path = Ok(path.to_owned());
        root.live_mut().unwrap().machines.server = Some(serde_json::from_value(json!({"wasmApi": api})).unwrap());
    });
    (root, cx, sent)
}

/// A file of settings of its own.
fn settings(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gasho-gpui-told-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("gpui.json");
    let config = serde_json::from_value(json!({"server": "http://127.0.0.1:7742"})).unwrap();
    config::save(&path, &config).unwrap();
    path
}

/// Answers the render `wire` asked for with a tree of the parts of plugin API 2.2.
pub(super) fn draws_2_2(root: &Entity<Root>, wire: &Value, cx: &mut VisualTestContext) {
    assert_eq!(wire["type"], "plugin.view.render", "{wire}");
    let message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 2,
        "tree": tree("画面", &[])});
    says(root, message, cx);
}

fn asks_later(root: &Entity<Root>, wire: &Value, actions: Value, cx: &mut VisualTestContext) {
    let message = json!({"type": "plugin.view.screen", "plugin": wire["plugin"], "machine": wire["machine"],
        "instance": wire["instance"], "actions": actions});
    says(root, message, cx);
}

fn app_of(wire: &Value) -> &Value {
    assert_eq!(wire["type"], "plugin.view.render", "{wire}");
    &wire["view"]["app"]
}

/// 4rtofl/Gasho.GPUI#861 (4, 10): only a gasho-hub of 2.2 or later is told; the message for an older one is as it was.
#[test]
fn the_clock_and_what_is_kept_are_told_to_a_gasho_hub_of_2_2_alone() {
    let path = settings("api");
    let kept = config::load(&path).unwrap().map(|mut config| {
        config.plugin_kept = [("p".to_owned(), [("tab".to_owned(), "b".to_owned())].into())].into();
        config
    });
    config::save(&path, &kept.unwrap()).unwrap();
    let old = {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = told(&mut app, "2.1", &path);
        opened(&root, "p", cx);
        sent().unwrap()
    };
    let mut names: Vec<_> = app_of(&old).as_object().unwrap().keys().cloned().collect();
    names.sort();
    assert_eq!(names, ["kind", "narrow", "revision", "settings"]);

    let mut app = TestAppContext::single();
    let (root, cx, sent) = told(&mut app, "2.10", &path);
    opened(&root, "p", cx);
    opened(&root, "q", cx);
    let (p, q) = (sent().unwrap(), sent().unwrap());
    let now = (gasho_gpui::usage::now_ms() / 1000.) as i64;
    let offset = gasho_gpui::local_time::offset_seconds(now) / 60;
    assert_eq!(app_of(&p)["utcOffset"], json!(offset));
    assert_eq!(app_of(&p)["kept"], json!({"tab": "b"}));
    assert_eq!(app_of(&p).get("visible"), None);
    assert_eq!(app_of(&q).get("kept"), None, "it is another plugin's");
}

/// 4rtofl/Gasho.GPUI#861 (4): a view is told which of its own fields this device has a draft of, the newest first, by a
/// gasho-hub of 2.2 alone.
#[test]
fn a_view_is_told_its_drafts_by_a_gasho_hub_of_2_2_alone() {
    for (api, drafts) in [("2.2", Some(json!(["b", "a"]))), ("2.1", None)] {
        let path = settings(&format!("drafts-{api}"));
        let mut app = TestAppContext::single();
        let (root, cx, sent) = told(&mut app, api, &path);
        let view = opened(&root, "p", cx);
        let first = sent().unwrap();
        assert_eq!(first["view"].get("drafts"), None, "it has none");
        draws_2_2(&root, &first, cx);
        let owner = view.read_with(cx, |view, _| view.owner());
        root.update(cx, |root, _| {
            let on_device = root.plugin_on_device();
            on_device.write_draft(&owner, "a", "一");
            on_device.write_draft(&owner, "b", "二");
        });
        invalidate(&root, &view, cx);
        assert_eq!(sent().unwrap()["view"].get("drafts"), drafts.as_ref(), "{api}");
        opened(&root, "q", cx);
        assert_eq!(sent().unwrap()["view"].get("drafts"), None, "it is another plugin's");
    }
}

/// 4rtofl/Gasho.GPUI#861 (4): out of sight for 10 seconds, the views are drawn again, and at once when it is seen again.
/// One of the first parts, which is told as it is opened alone, is not.
#[test]
fn the_views_are_told_that_the_window_is_not_seen() {
    let path = settings("seen");
    let mut app = TestAppContext::single();
    let (root, cx, sent) = told(&mut app, "2.2", &path);
    opened(&root, "p", cx);
    opened(&root, "q", cx);
    let (p, q) = (sent().unwrap(), sent().unwrap());
    draws_2_2(&root, &p, cx);
    draws(&root, &q, tree("q", &[]), cx);

    let wait = |seconds: u64, cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(seconds));
        cx.run_until_parked();
    };
    cx.simulate_visibility_change(WindowVisibility::Hidden);
    wait(9, cx);
    cx.simulate_visibility_change(WindowVisibility::Visible);
    wait(9, cx);
    assert_eq!(sent(), None, "seen again before that");

    cx.simulate_visibility_change(WindowVisibility::Hidden);
    wait(11, cx);
    let hidden = sent().expect("p is drawn again");
    assert_eq!(hidden["instance"], p["instance"]);
    assert_eq!(app_of(&hidden)["visible"], json!(false));
    draws_2_2(&root, &hidden, cx);
    cx.simulate_visibility_change(WindowVisibility::Visible);
    cx.run_until_parked();
    let seen = sent().expect("p is drawn again at once");
    assert_eq!(seen["instance"], p["instance"]);
    assert_eq!(app_of(&seen).get("visible"), None);
    assert_eq!(sent(), None, "q is not");
}

/// 4rtofl/Gasho.GPUI#861 (2): what a plugin keeps reaches its views open, and no other plugin's, and is there as the app
/// starts again.
#[test]
fn what_a_plugin_keeps_reaches_its_views_and_the_next_start() {
    let path = settings("kept");
    {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = told(&mut app, "2.2", &path);
        let view = opened(&root, "p", cx);
        let bubble = root.update(cx, |root, cx| {
            let item = item(root, "p");
            let open = ViewOpen {
                params: [("n".to_owned(), "1".to_owned())].into(),
                ..of_s1()
            };
            root.open_plugin_view(&item, open, cx).unwrap()
        });
        opened(&root, "q", cx);
        let wires = [sent().unwrap(), sent().unwrap(), sent().unwrap()];
        for wire in &wires {
            draws_2_2(&root, wire, cx);
        }
        let keep = json!([{"type": "keep", "name": "order", "value": "new"}, {"type": "keep", "name": "tab", "value": "b"},
            {"type": "keep", "name": "tab"}]);
        asks_later(&root, &wires[0], keep, cx);
        let mut told = vec![sent().unwrap(), sent().unwrap()];
        for wire in &told {
            assert_eq!(app_of(wire)["kept"], json!({"order": "new"}));
        }
        let mut instances: Vec<_> = told.drain(..).map(|wire| wire["instance"].clone()).collect();
        let mut views = [&view, &bubble]
            .map(|view| view.read_with(cx, |view, _| json!(view.instance)))
            .to_vec();
        instances.sort_by_key(Value::to_string);
        views.sort_by_key(Value::to_string);
        assert_eq!(instances, views);
        assert_eq!(sent(), None, "q is not told");
    }
    let mut app = TestAppContext::single();
    let (root, cx, sent) = told(&mut app, "2.2", &path);
    opened(&root, "p", cx);
    assert_eq!(app_of(&sent().unwrap())["kept"], json!({"order": "new"}));
}
