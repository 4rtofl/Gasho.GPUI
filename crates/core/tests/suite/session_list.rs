// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The sidebar's sessions in the categories of a plugin (crates/core/src/session_list.rs): 4rtofl/Gasho.GPUI#845. gasho-web's
// `test/session-list.test.ts` and `test/hub-lists.test.ts` for what they have in common.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use std::collections::{HashMap, HashSet};

use gasho_gpui_core::config::{PluginList, ShownList};
use gasho_gpui_core::plugin::PluginInfo;
use gasho_gpui_core::plugin_tree::Tree;
use gasho_gpui_core::session_list::{
    Category, Mode, OTHER, Said, arrange, categories, mode, moved, source, starting, trouble,
};
use gasho_gpui_core::state::MachineInfo;
use gasho_gpui_core::worktree::{grouping::Held, key, worktrees};
use serde_json::{Value, json};

fn item(session: &str) -> Value {
    json!({"key": null, "part": {"tag": "session-item", "val": {"machine": "m1", "sessionId": session}}})
}

/// A tree as Session List Rewind's: a group of each of `groups` (its id, its title and its sessions), in rows.
fn tree(groups: &[(&str, &str, &[&str])], on_drop: Option<&str>) -> Tree {
    let mut nodes = Vec::new();
    let mut rows = Vec::new();
    for (id, title, sessions) in groups {
        let children: Vec<usize> = (nodes.len()..nodes.len() + sessions.len()).collect();
        nodes.extend(sessions.iter().map(|session| item(session)));
        nodes.push(
            json!({"key": format!("k-{id}"), "part": {"tag": "group", "val": {"id": id, "title": title,
            "icon": null, "collapsed": false, "children": children, "onDrop": on_drop}}}),
        );
        rows.push(nodes.len() - 1);
    }
    nodes.push(json!({"key": null, "part": {"tag": "rows", "val": rows}}));
    Tree::from_json(&json!({"nodes": nodes})).unwrap()
}

/// The working server m1, with s1 and s2 in /repo (the branch main), s3 in /repo-wt (the branch feat) and s4 in /tmp/x:
/// s4 was used last, and then s3.
fn machines() -> Vec<MachineInfo> {
    let session = |id: &str, cwd: &str, last: f64, worktree: Value| {
        json!({"sessionId": id, "cwd": cwd, "status": "idle", "managed": true, "lastActivityAt": last,
            "worktree": worktree})
    };
    let of = |path: &str, branch: &str| json!({"path": path, "repo": "/repo", "branch": branch});
    serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": [
        session("s1", "/repo", 1., of("/repo", "main")),
        session("s2", "/repo", 2., of("/repo", "main")),
        session("s3", "/repo-wt", 3., of("/repo-wt", "feat")),
        session("s4", "/tmp/x", 4., Value::Null),
    ]}]))
    .unwrap()
}

fn listed(tree: &Tree) -> Vec<Category> {
    categories(tree, &worktrees(&machines()), &HashMap::new())
}

/// The ids of the categories with those of their sessions.
fn ids(categories: &[Category]) -> Vec<(&str, Vec<&str>)> {
    categories
        .iter()
        .map(|c| {
            let sessions = c.sessions.iter().map(|s| s.session.session_id.as_str());
            (c.id.as_str(), sessions.collect())
        })
        .collect()
}

/// 4rtofl/Gasho.GPUI#845 (1), (8): the groups of the tree in its order, each with its sessions, and those in none in
/// 「その他」, the one used last first.
#[test]
fn the_categories_are_the_groups_of_the_tree_and_the_sessions_left_out() {
    let got = listed(&tree(&[("a", "Gasho", &["s2", "s1"]), ("b", "登録だけ", &[])], None));
    assert_eq!(
        ids(&got),
        [("a", vec!["s2", "s1"]), ("b", vec![]), (OTHER, vec!["s4", "s3"])]
    );
    assert_eq!(got[2].title, "その他");
    assert!(got.iter().all(|c| c.on_drop.is_none()));
    // All of them in one: nothing is left out.
    let got = listed(&tree(&[("a", "Gasho", &["s1", "s2", "s3", "s4"])], None));
    assert_eq!(ids(&got), [("a", vec!["s1", "s2", "s3", "s4"])]);
}

/// Under a session, the name of its worktree, only in a category whose sessions are in more than one.
#[test]
fn a_session_tells_its_worktree_where_its_category_has_several() {
    let got = listed(&tree(
        &[("a", "Gasho", &["s1", "s3", "s4"]), ("b", "一つ", &["s2"])],
        None,
    ));
    let lines: Vec<Option<&str>> = got[0].sessions.iter().map(|s| s.description.as_deref()).collect();
    assert_eq!(lines, [Some("main"), Some("feat"), Some("x")]);
    assert_eq!(got[1].sessions[0].description, None);
}

/// A category with no title, with the id of one before, a session gone and one that a category before has are left out.
#[test]
fn what_a_tree_says_wrong_is_left_out() {
    let long = "あ".repeat(100);
    let groups: &[(&str, &str, &[&str])] = &[
        ("a", " 二\n行 ", &["s1", "gone"]),
        ("a", "同じ id", &["s2"]),
        ("", "id が無い", &["s2"]),
        ("c", " ", &["s2"]),
        (OTHER, "その他を名乗る", &["s2"]),
        ("d", &long, &["s1", "s3"]),
    ];
    let got = listed(&tree(groups, None));
    assert_eq!(
        ids(&got),
        [("a", vec!["s1"]), ("d", vec!["s3"]), (OTHER, vec!["s4", "s2"])]
    );
    assert_eq!((got[0].title.as_str(), got[1].title.chars().count()), ("二 行", 80));
}

/// 4rtofl/Gasho.GPUI#853 (9): a session the tree has by the id it had before /clear is in the same place under its new
/// one, not in 「その他」, and once where the tree has both.
#[test]
fn a_session_stays_in_its_category_under_a_new_id() {
    let mut machines = machines();
    machines[0].sessions[1].session_id = "s9".into();
    machines[0].sessions[1].previous_session_ids = vec!["s0".into(), "s2".into()];
    let of =
        |groups: &[(&str, &str, &[&str])]| categories(&tree(groups, None), &worktrees(&machines), &moved(&machines));
    let got = of(&[("a", "Gasho", &["s1", "s2", "s3"]), ("b", "登録だけ", &["s4", "s9"])]);
    assert_eq!(ids(&got), [("a", vec!["s1", "s9", "s3"]), ("b", vec!["s4"])]);
    assert_eq!(got[0].sessions[1].key, key("m1", "s9"));
    assert_eq!(got[0].sessions[1].description.as_deref(), Some("main"));
}

/// 4rtofl/Gasho.GPUI#852 (16): what a group says after its title and under the pointer, each on one line and cut as
/// gasho-web's `normalizeCategories` does, and the worktree its 「＋」 starts a session in: none for one not listed.
#[test]
fn a_category_has_what_its_group_says_and_where_it_starts_a_session() {
    let of = |more: Value| {
        let mut val = json!({"id": "a", "title": "Gasho", "collapsed": false, "children": []});
        val.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let nodes = json!([{"part": {"tag": "group", "val": val}}]);
        let tree = Tree::read(&json!({"nodes": nodes, "fill": false}), 2).unwrap();
        listed(&tree).swap_remove(0)
    };
    let long = "あ".repeat(400);
    let got =
        of(json!({"subtitle": " box\n2 ", "tooltip": "/repo\n説明", "launch": {"machine": "m1", "path": "/repo"}}));
    assert_eq!(
        (got.subtitle.as_deref(), got.tooltip.as_deref(), got.launch),
        (Some("box 2"), Some("/repo 説明"), Some(key("m1", "/repo")))
    );
    let got = of(json!({"subtitle": long, "tooltip": long, "launch": {"machine": "m1", "path": "/gone"}}));
    let chars = |text: Option<String>| text.map(|text| text.chars().count());
    assert_eq!(
        (chars(got.subtitle), chars(got.tooltip), got.launch),
        (Some(80), Some(300), None)
    );
    let got = of(json!({"subtitle": " ", "tooltip": ""}));
    assert_eq!((got.subtitle, got.tooltip, got.launch), (None, None, None));
}

/// 4rtofl/Gasho.GPUI#845 (3): the order dragged into, over the plugin's or the one held; what came since is first, and
/// a session with a new id since /clear is where it was.
#[test]
fn the_order_dragged_into_is_over_the_plugin_s() {
    let given = || listed(&tree(&[("a", "A", &["s1", "s2", "s3"]), ("b", "B", &["s4"])], None));
    let row = |id: &str| key("m1", id);
    let mut prefs = PluginList::default();
    let none = HashMap::new();
    let held = [
        Held {
            id: "b".into(),
            keys: vec![row("s4")],
        },
        Held {
            id: "a".into(),
            keys: vec![row("s3"), row("s2"), row("s1")],
        },
    ];
    let shown = arrange(given(), &prefs, Some(&held), &none);
    assert_eq!(ids(&shown), [("b", vec!["s4"]), ("a", vec!["s3", "s2", "s1"])]);

    prefs.categories = vec!["b".into(), "a".into()];
    prefs.sessions = [("a".to_owned(), vec![row("s2"), row("old")])].into();
    let was = HashMap::from([(row("old"), row("s1"))]);
    let shown = arrange(given(), &prefs, None, &was);
    assert_eq!(ids(&shown), [("b", vec!["s4"]), ("a", vec!["s3", "s2", "s1"])]);

    let mut machines = machines();
    machines[0].sessions[0].previous_session_ids = vec!["old".into(), "s2".into()];
    // The id of one listed is that one's.
    assert_eq!(moved(&machines), was);
}

/// The plugin `id`, named `name`, whose hub part stands as `hub`.
fn plugin(id: &str, name: &str, hub: Value) -> PluginInfo {
    serde_json::from_value(
        json!({"id": id, "enabled": true, "hash": "h1", "hub": hub, "manifest": {"id": id,
        "name": name, "version": "1.0.0", "api": "1.7", "wasm": {"api": "2.0", "hub": "hub.wasm",
            "contributes": {"sessionCategories": [{"id": "session-categories", "hideSessionTabs": true}]}}}}),
    )
    .unwrap()
}

fn running() -> Value {
    json!({"state": "running"})
}

/// 4rtofl/Gasho.GPUI#845 (1): the first of the plugins, by name, whose hub part runs.
#[test]
fn the_list_is_the_first_plugin_s_whose_hub_part_runs() {
    let id = |plugins: &[PluginInfo]| source(plugins).map(|(info, _)| info.id.clone());
    let failed = json!({"state": "failed", "error": "落ちました"});
    let mut plugins = vec![
        plugin("z", "A", failed),
        plugin("y", "C", running()),
        plugin("x", "B", running()),
    ];
    assert_eq!(id(&plugins).as_deref(), Some("x"));
    plugins[2].enabled = false;
    assert_eq!(id(&plugins).as_deref(), Some("y"));
    plugins[1].manifest.wasm.as_mut().unwrap().contributes.clear();
    assert_eq!(id(&plugins), None);
}

/// 4rtofl/Gasho.GPUI#845 (5), (6), (7): what the sidebar shows, by what is known.
#[test]
fn the_list_of_the_plugin_shown_last_is_waited_for() {
    let last = ShownList {
        plugin: "x".into(),
        hide_tabs: true,
    };
    let mode = |received, plugins: &[PluginInfo], said: Option<&Said>, shown: Option<&ShownList>| {
        mode(received, plugins, said, shown, &HashSet::new())
    };
    let pending = Mode::Pending { hide_tabs: true };
    let gasho = |failed: Option<&str>, forget| Mode::Gasho {
        failed: failed.map(str::to_owned),
        forget,
    };
    // Before gasho-hub told of the plugins: only once it was shown here.
    assert_eq!(mode(false, &[], None, None), gasho(None, false));
    assert_eq!(mode(false, &[], None, Some(&last)), pending);
    // It is gone, disabled, or has no list any more; its part is starting.
    assert_eq!(mode(true, &[], None, Some(&last)), gasho(None, true));
    let mut disabled = plugin("x", "X", running());
    disabled.enabled = false;
    assert_eq!(mode(true, &[disabled], None, Some(&last)), gasho(None, true));
    let starting = [plugin("x", "X", json!({"state": "stopped"}))];
    assert_eq!(mode(true, &starting, None, Some(&last)), pending);
    assert_eq!(mode(true, &starting, None, None), gasho(None, false));

    // Its part runs: waited for until it answers, once for each version of it.
    let plugins = [plugin("x", "X", running())];
    assert_eq!(mode(true, &plugins, None, None), pending);
    let said = |hash: &str, tree| Said {
        plugin: "x".into(),
        hash: Some(hash.into()),
        tree,
    };
    let listed = Mode::Plugin {
        plugin: "x".into(),
        hide_tabs: true,
    };
    assert_eq!(
        mode(true, &plugins, Some(&said("h1", Ok(tree(&[], None)))), None),
        listed
    );
    assert_eq!(
        mode(true, &plugins, Some(&said("h0", Ok(tree(&[], None)))), None),
        pending
    );
    assert_eq!(
        mode(true, &plugins, Some(&said("h1", Err("落ちました".into()))), Some(&last)),
        gasho(Some("X"), true)
    );
}

/// 4rtofl/Gasho.GPUI#845 (6), (7): a hub part that failed is not waited for, and one that does not start is no more once
/// it is late: the worktrees are listed, and why is said.
#[test]
fn a_hub_part_that_does_not_run_is_said() {
    let last = ShownList {
        plugin: "x".into(),
        hide_tabs: true,
    };
    let gasho = |failed: &str, forget| Mode::Gasho {
        failed: Some(failed.into()),
        forget,
    };
    let why = |plugins: &[PluginInfo], late: &HashSet<String>, id: &str| trouble(plugins, None, late, id);
    let (none, late) = (HashSet::new(), HashSet::from(["x".to_owned()]));
    let failed = plugin("x", "X", json!({"state": "failed", "error": "落ちました"}));
    let stopped = plugin("x", "X", json!({"state": "stopped"}));
    let of = [failed.clone()];
    for shown in [Some(&last), None] {
        assert_eq!(mode(true, &of, None, shown, &none), gasho("X", true));
    }
    assert_eq!(why(&of, &none, "x").as_deref(), Some("落ちました"));
    assert_eq!(why(&of, &none, "y"), None);
    assert_eq!(
        why(&[plugin("x", "X", json!({"state": "failed"}))], &none, "x").as_deref(),
        Some("失敗")
    );

    let of = [stopped.clone()];
    assert_eq!(
        mode(true, &of, None, Some(&last), &none),
        Mode::Pending { hide_tabs: true }
    );
    assert_eq!(why(&of, &none, "x"), None, "it may start yet");
    for shown in [Some(&last), None] {
        // Not forgotten: the next start of the app waits for it again.
        assert_eq!(mode(true, &of, None, shown, &late), gasho("X", false));
    }
    assert_eq!(why(&of, &late, "x").as_deref(), Some("まだ起動していません"));
    assert_eq!(starting(&of), late);
    assert_eq!(starting(std::slice::from_ref(&failed)), none);

    // The one shown last is waited for first; and the list of another that runs shows.
    let other = |hub| plugin("a", "A", hub);
    let of = [other(json!({"state": "failed"})), stopped.clone()];
    assert_eq!(
        mode(true, &of, None, Some(&last), &none),
        Mode::Pending { hide_tabs: true }
    );
    assert_eq!(mode(true, &of, None, Some(&last), &late), gasho("A", true));
    let of = [other(running()), failed.clone()];
    assert_eq!(
        mode(true, &of, None, Some(&last), &none),
        Mode::Pending { hide_tabs: true }
    );
    assert_eq!(why(&of, &none, "x"), None);
    // One turned off says nothing.
    let mut off = failed;
    off.enabled = false;
    let forgotten = Mode::Gasho {
        failed: None,
        forget: true,
    };
    assert_eq!(
        mode(true, std::slice::from_ref(&off), None, Some(&last), &none),
        forgotten
    );
    assert_eq!(why(&[off], &none, "x"), None);
}

/// 4rtofl/Gasho.GPUI#845 (4): what is told of a session dropped in a group.
#[test]
fn a_session_dropped_in_a_group_is_told_with_its_action() {
    let got = listed(&tree(&[("a", "A", &["s1"]), ("b", "B", &[])], Some("put")));
    let event = got[1].on_drop.as_ref().unwrap().event(&got[0].sessions[0].session);
    assert_eq!(
        event,
        json!({"action": "put", "key": "k-b",
            "value": {"tag": "drop", "val": {"tag": "session", "val": {"machine": "m1", "sessionId": "s1"}}}})
    );
    // 「その他」, Gasho's own, takes none.
    assert!(got[2].on_drop.is_none());
}

/// The categories folded are kept, and the orders go without them.
#[test]
fn the_order_goes_and_the_folded_categories_stay() {
    let mut prefs = PluginList {
        categories: vec!["a".into()],
        sessions: [("a".to_owned(), vec![key("m1", "s1")])].into(),
        folded: Vec::new(),
    };
    prefs.toggle("a");
    prefs.toggle("b");
    prefs.toggle("a");
    assert!(prefs.has_order());
    prefs.forget_order();
    assert!(!prefs.has_order());
    assert_eq!(prefs.folded, ["b"]);
}
