// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views that this app draws with their plugin's app part (4rtofl/Gasho.GPUI#853), with no part to run here: what its
//! host says is said by the test, and each view starts from the tree its daemon part drew.

use super::super::app::Said;
use super::told::draws_2_2;
use super::*;

/// The view of p, drawn with the parts of `revision` by its app part from now on. That part cannot run in the test, so
/// the view says why as it is drawn again.
fn by_app_part<'a>(
    app: &'a mut TestAppContext,
    revision: u32,
) -> (Entity<Root>, Entity<PluginView>, &'a mut VisualTestContext) {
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
