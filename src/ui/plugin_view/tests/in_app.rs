// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views that this app draws with their plugin's app part (4rtofl/Gasho.GPUI#853), with no part to run here: what its
//! host says is said by the test, and each view starts from the tree its daemon part drew.

use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use gasho_gpui::app_part::{AppParts, PartStatus};

use super::super::super::plugin_tree_view::Act;
use super::super::app::Said;
use super::super::part_tests::part;
use super::super::typing_tests::{of, row};
use super::asks::next_of;
use super::life::quiet;
use super::told::draws_2_2;
use super::*;

/// The view of p, drawn with the parts of `revision` by its app part from now on. That part cannot run in the test, so
/// the view says why as it is drawn again.
fn by_app_part(app: &mut TestAppContext, revision: u32) -> (Entity<Root>, Entity<PluginView>, &mut VisualTestContext) {
    let (root, cx, sent) = window(app);
    let dir = std::env::temp_dir().join(format!("gasho-gpui-in-app-{revision}-{}", std::process::id()));
    root.update(cx, |root, _| {
        root.path = Ok(dir.join("gpui.json"));
        root.live_mut().unwrap().machines.server = Some(serde_json::from_value(json!({"wasmApi": "2.2"})).unwrap());
    });
    let view = opened(&root, "p", cx);
    let wire = sent().unwrap();
    if revision == 2 {
        draws_2_2(&root, &wire, cx);
    } else {
        draws(&root, &wire, tree("画面", &[]), cx);
    }
    view.update(cx, |view, _| {
        view.parts = plugin_views::ViewParts::new(vec![Source::App]);
        assert!(view.trouble.is_none() && view.tree.is_some());
    });
    (root, view, cx)
}

/// The app part of `plugin` asks, by itself, to keep "new" under "order", in the view `instance`.
fn keeps(root: &Entity<Root>, plugin: &str, instance: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let actions = vec![json!({"type": "keep", "name": "order", "value": "new"})];
        root.app_part_said(
            Said::Ask {
                plugin: plugin.into(),
                instance: instance.into(),
                actions,
            },
            cx,
        );
    });
    cx.run_until_parked();
}

fn kept(root: &Entity<Root>, plugin: &str, cx: &mut VisualTestContext) -> Option<String> {
    root.update(cx, |root, _| {
        let now = root.plugin_told(plugin).unwrap();
        now.kept.get("order").cloned()
    })
}

/// 4rtofl/Gasho.GPUI#853 (2): a view of the parts of 2.2 is told what changes while it is open, and goes on; one of 2.0
/// is told as it is made alone, as those that gasho-daemon runs.
#[test]
fn a_view_of_the_app_part_is_told_what_changes_as_a_daemon_part_s_is() {
    for (revision, told) in [(2, true), (1, false)] {
        let mut app = TestAppContext::single();
        let (root, view, cx) = by_app_part(&mut app, revision);
        view.read_with(cx, |view, _| {
            assert_eq!((view.told_later(), view.goes_on()), (told, told), "{revision}");
        });
        root.update(cx, |root, cx| root.tell_plugin_views("p", None, cx));
        cx.run_until_parked();
        let drawn = view.read_with(cx, |view, _| view.trouble.is_some());
        assert_eq!(drawn, told, "{revision}");
    }
}

/// 4rtofl/Gasho.GPUI#853 (3): what a view asks by itself is done as what a daemon part's asks is, and its plugin's views
/// are told what it keeps. Not what another plugin asks in its name.
#[test]
fn what_an_app_part_asks_by_itself_is_done_for_its_own_view() {
    let mut app = TestAppContext::single();
    let (root, view, cx) = by_app_part(&mut app, 2);
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    keeps(&root, "q", &instance, cx);
    keeps(&root, "p", "none", cx);
    assert_eq!((kept(&root, "p", cx), kept(&root, "q", cx)), (None, None));
    keeps(&root, "p", &instance, cx);
    assert_eq!(kept(&root, "p", cx).as_deref(), Some("new"));
    assert!(
        view.read_with(cx, |view, _| view.trouble.is_some()),
        "it is drawn again"
    );
}

/// 4rtofl/Gasho.GPUI#853 (1): as the app part ends while it handles what was pressed, the button says why and all the
/// views of that part are drawn again, which starts it; not when the handler alone fails.
#[test]
fn the_views_of_an_app_part_that_ended_are_drawn_again() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = window(&mut app);
    let views = ["1", "2"].map(|n| {
        let view = root.update(cx, |root, cx| {
            let item = item(root, "p");
            let mut open = of_s1();
            open.params.insert("n".into(), n.into());
            root.open_plugin_view(&item, open, cx).unwrap()
        });
        cx.run_until_parked();
        draws(&root, &sent().unwrap(), tree("画面", &[button("押す", "go")]), cx);
        view.update(cx, |view, _| {
            view.parts = plugin_views::ViewParts::new(vec![Source::App]);
        });
        view
    });
    let instance = views[0].read_with(cx, |view, _| view.instance.clone());
    let go = kept_by(&views[0], "go", cx);
    // What came of the press of the button, whose part did not run in the test.
    let answered = |ended: bool, cx: &mut VisualTestContext| {
        let n = views[0].update(cx, |view, _| {
            assert!(view.events.press(&go, json!({"action": "go"})));
            view.events.next_to_send().unwrap().0
        });
        root.update(cx, |root, cx| {
            root.app_part_event_said("p", &instance, n, Err("落ちました".into()), ended, cx);
        });
        cx.run_until_parked();
        let said = views[0].read_with(cx, |view, _| view.kept.failures.borrow().get(&go).cloned());
        assert_eq!(said.as_deref(), Some("落ちました"));
        // No part can run in the test: a view says so as it is drawn again.
        views
            .each_ref()
            .map(|view| view.read_with(cx, |view, _| view.trouble.is_some()))
    };
    assert_eq!(answered(false, cx), [false; 2]);
    assert_eq!(answered(true, cx), [true; 2]);
}

/// 4rtofl/Gasho.GPUI#853 (1): a part that ended knows nothing of its views as it starts again: once it has drawn one, it
/// is told what the person made of it, told before or not.
#[test]
fn an_app_part_that_ended_is_told_again_what_the_person_made_of_its_view() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = window(&mut app);
    let view = opened(&root, "p", cx);
    let checkbox = json!({"name": "b", "label": "b", "checked": false, "switch": false, "disabled": false,
        "onChange": "checked"});
    let shown = of(&[part("b", "checkbox", checkbox), row(&[0])]);
    draws(&root, &sent().unwrap(), shown.clone(), cx);
    let (instance, drawn_by) = view.read_with(cx, |view, _| (view.instance.clone(), view.parts.clone()));
    let checked = |cx: &mut VisualTestContext| {
        let wire = next_of(&sent, "plugin.view.event");
        assert_eq!(wire["event"]["action"], "checked");
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []}),
            cx,
        );
        draws(&root, &next_of(&sent, "plugin.view.render"), shown.clone(), cx);
    };
    view.update(cx, |view, cx| {
        let tree = view.tree.clone().unwrap();
        view.act(&tree, Act::Check(0), cx);
    });
    cx.run_until_parked();
    checked(cx);

    let n = view.update(cx, |view, _| {
        view.parts = plugin_views::ViewParts::new(vec![Source::App]);
        assert!(view.events.press("go", json!({"action": "go"})));
        view.events.next_to_send().unwrap().0
    });
    root.update(cx, |root, cx| {
        root.app_part_event_said("p", &instance, n, Err("落ちました".into()), true, cx);
    });
    cx.run_until_parked();
    // No app part can run in the test: the one that drew it first does so as the one started again.
    view.update(cx, |view, _| view.parts = drawn_by);
    root.update(cx, |root, cx| root.draw_plugin_view(&instance, cx));
    draws(&root, &next_of(&sent, "plugin.view.render"), shown.clone(), cx);
    checked(cx);
    quiet(&sent);
}

/// The plugin p, whose views its app part alone draws, with the component of the SHA-256 all `digit`.
fn alone(digit: &str) -> Value {
    let mut plugin = a_plugin("p", on_m1());
    plugin["components"] = json!([{"part": "app", "sha256": digit.repeat(64), "size": 1}]);
    let wasm = &mut plugin["manifest"]["wasm"];
    wasm["app"] = json!("app.wasm");
    wasm["contributes"]["answerSelection"][0]["parts"] = json!(["app"]);
    plugin
}

/// The app part of [`alone`], which ends each time it starts, once the test has it do so.
struct Falling {
    parts: Arc<AppParts>,
    fall: mpsc::Sender<()>,
}

impl Falling {
    fn new(root: &Entity<Root>, cx: &mut VisualTestContext) -> Self {
        let (fall, falls) = mpsc::channel();
        let falls = Mutex::new(falls);
        let parts = root.update(cx, |root, _| {
            root.live_mut().unwrap().machines.plugins = serde_json::from_value(json!([alone("a")])).unwrap();
            let dir = std::env::temp_dir().join(format!("gasho-gpui-falling-{}", std::process::id()));
            root.app_parts_for_test(
                &dir,
                Arc::new(move |_, _| {
                    falls.lock().unwrap().recv().ok();
                    Err("落ちました".into())
                }),
            )
        });
        Self { parts, fall }
    }

    fn starts(&self) -> bool {
        self.parts.status("p") == Some(PartStatus::Starting)
    }

    /// It ends, and `view` says why.
    #[track_caller]
    fn falls(&self, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
        assert!(self.starts());
        self.fall.send(()).unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            cx.run_until_parked();
            let said = view.read_with(cx, |view, _| view.trouble.clone().filter(|_| !view.waits_for_tree()));
            if !self.starts() && said.is_some() {
                assert_eq!(said.as_deref(), Some("落ちました"));
                return;
            }
            assert!(Instant::now() < until, "it did not end, or it starts again");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

/// A working server tells that the session s1, which the views are for, is called `name` now.
fn tells(root: &Entity<Root>, name: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.live_mut().unwrap().machines.list[0].sessions[0].name = Some(name.to_owned());
        root.plugin_views_changed(cx);
    });
    cx.run_until_parked();
}

/// 4rtofl/Gasho.GPUI#853 (16): an app part that ends each time it draws is not started again by each of what the working
/// servers tell: by one a minute. It starts at once as a view of it is opened, and in another version.
#[test]
fn an_app_part_that_keeps_ending_is_started_again_once_a_minute() {
    let mut app = TestAppContext::single();
    // It ends on its own thread.
    app.executor().allow_parking();
    let (root, cx, _) = window(&mut app);
    let part = Falling::new(&root, cx);
    let view = opened(&root, "p", cx);
    // Told while it starts, the view is not drawn once more by a part that ended.
    tells(&root, "0", cx);
    part.falls(&view, cx);

    tells(&root, "1", cx);
    part.falls(&view, cx);
    for (seconds, name) in [(0, "2"), (59, "3")] {
        cx.executor().advance_clock(Duration::from_secs(seconds));
        tells(&root, name, cx);
        assert!(!part.starts(), "{name}");
        assert!(!view.read_with(cx, |view, _| view.waits_for_tree()), "{name}");
    }
    cx.executor().advance_clock(Duration::from_secs(1));
    tells(&root, "4", cx);
    part.falls(&view, cx);

    root.update(cx, |root, cx| {
        let instance = view.read(cx).instance.clone();
        root.close_plugin_view(&instance, cx);
    });
    let view = opened(&root, "p", cx);
    part.falls(&view, cx);
    tells(&root, "5", cx);
    assert!(!part.starts());

    root.update(cx, |root, cx| {
        root.live_mut().unwrap().machines.plugins = serde_json::from_value(json!([alone("b")])).unwrap();
        root.plugin_views_changed(cx);
    });
    cx.run_until_parked();
    part.falls(&view, cx);
    tells(&root, "6", cx);
    assert!(!part.starts());
}
