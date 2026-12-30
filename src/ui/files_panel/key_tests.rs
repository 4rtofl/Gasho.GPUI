// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A folder's list by the keys, as gasho-web's, whose rows and the folders over them are links: Tab comes to them, and
//! Enter opens the one it is at.

use gasho_gpui::state::HubToClient;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::tab_stops::session_tests::{
    at, press_and_let_go, redraw, round_from_the_box, session, settle, tab, tab_to,
};
use super::super::{Root, SidePanel};

/// The window of [`session`] on s1, the folder `path` open beside it, which lists `entries`.
fn window<'a>(app: &'a mut TestAppContext, path: &str, entries: Value) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    root.update(cx, |root, cx| root.open_folder(path.into(), cx));
    list(&root, cx, path, entries);
    (root, cx)
}

/// The folder `path` was read: it lists `entries`.
fn list(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, entries: Value) {
    let read: HubToClient = serde_json::from_value(json!({
        "type": "dir", "machine": "m1", "sessionId": "s1", "path": path,
        "dir": {"path": path, "entries": entries, "truncated": false}
    }))
    .unwrap();
    root.update(cx, |root, cx| root.panel_message(read, cx));
    settle(root, cx);
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext) -> (bool, String) {
    root.read_with(cx, |root, _| match &root.panel {
        SidePanel::Folder { path } => (true, path.clone()),
        SidePanel::File { path } => (false, path.clone()),
        _ => panic!("neither a folder nor a file is open"),
    })
}

fn in_the_panel(gone: &[String]) -> Vec<&str> {
    gone.iter().filter_map(|at| at.strip_prefix("files:")).collect()
}

fn entries() -> Value {
    json!([
        {"name": "ui", "kind": "dir"}, {"name": "a.rs", "kind": "file", "size": 1},
        {"name": "away", "kind": "file", "outside": true}, {"name": "b.rs", "kind": "file", "size": 1}
    ])
}

#[gpui::test]
fn tab_goes_through_the_folders_over_a_list_and_its_rows(app: &mut TestAppContext) {
    let (root, cx) = window(app, "src/app", entries());
    let gone = round_from_the_box(&root, cx, false);
    // Not the folder shown, nor what cannot be opened: they are no links.
    let expected = [
        "files-crumb/",
        "files-crumb/src",
        "file-tree-entry/src/app/ui",
        "file-tree-entry/src/app/a.rs",
        "file-tree-entry/src/app/b.rs",
    ];
    assert_eq!(in_the_panel(&gone), expected, "{gone:?}");
}

#[gpui::test]
fn enter_opens_the_file_or_the_folder_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = window(app, "src", entries());
    // With the focus on none of them, the keys open none; Space presses no link.
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx), (true, "src".into()));
    tab_to(&root, cx, "files:file-tree-entry/src/a.rs");
    press_and_let_go(&root, cx, "space");
    assert_eq!(open(&root, cx), (true, "src".into()));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx), (false, "src/a.rs".into()));

    // The row went with its list: the keys go on in the panel.
    settle(&root, cx);
    assert_eq!(at(&root, cx), "the panel's");
    tab_to(&root, cx, "files:files-crumb/src");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx), (true, "src".into()));

    list(&root, cx, "src", entries());
    tab_to(&root, cx, "files:file-tree-entry/src/ui");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx), (true, "src/ui".into()));
    tab_to(&root, cx, "files:files-crumb/");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx), (true, String::new()));
}

// The rows out of view are not made, but those Tab goes on to are: it goes through all of a long list, each brought into
// view, and round from what is before it to its last.
#[gpui::test]
fn tab_goes_through_a_list_longer_than_the_panel(app: &mut TestAppContext) {
    let names: Vec<String> = (0..60).map(|i| format!("{i:02}.rs")).collect();
    let entries: Vec<Value> = (names.iter())
        .map(|name| json!({"name": name, "kind": "file", "size": 1}))
        .collect();
    let (root, cx) = window(app, "src", json!(entries));
    cx.simulate_resize(size(px(1400.), px(500.)));
    settle(&root, cx);
    let view = cx.debug_bounds("panel-content").expect("what scrolls");
    let row = |name: &str| format!("files:file-tree-entry/src/{name}");
    let in_view = |cx: &mut VisualTestContext, name: &str| {
        let selector = format!("file-facts/src/{name}").leak();
        let facts = cx.debug_bounds(selector).expect("the row is drawn");
        assert!(
            facts.top() >= view.top() && facts.bottom() <= view.bottom(),
            "{name}: {facts:?} in {view:?}"
        );
    };
    tab_to(&root, cx, &row(&names[0]));
    for name in &names[1..] {
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), row(name));
        redraw(&root, cx);
        in_view(cx, name);
    }
    for name in names[..59].iter().rev() {
        tab(&root, cx, true);
        assert_eq!(at(&root, cx), row(name));
    }
    redraw(&root, cx);
    in_view(cx, &names[0]);

    // On past the last, then back to it with the list at its top.
    tab_to(&root, cx, &row(&names[59]));
    tab(&root, cx, false);
    let after = at(&root, cx);
    assert!(!after.starts_with("files:file-tree-entry"), "{after}");
    root.update(cx, |root, cx| {
        root.dock.read(cx).files.scroll.set_offset(gpui::point(px(0.), px(0.)))
    });
    settle(&root, cx);
    tab(&root, cx, true);
    assert_eq!(at(&root, cx), row(&names[59]));
}
