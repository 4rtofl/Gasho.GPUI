// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views that this app draws with their plugin's app part (4rtofl/Gasho.GPUI#853), with no part to run here: what its
//! host says is said by the test, and each view starts from the tree its daemon part drew.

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
