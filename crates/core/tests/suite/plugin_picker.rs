// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What is looked for and picked in the list of a picker, which dialog of a tree shows, and the names of the keys that
// press buttons (crates/core/src/plugin_tree/picking.rs, shortcut.rs): 4rtofl/Gasho.GPUI#851's completion conditions 5 and 6.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui_core::plugin_tree::{Part, Picker, Picking, Pointed, Tree, ViewState, key_name, same_key};
use serde_json::{Value, json};

fn with(mut val: Value, more: Value) -> Value {
    for (name, value) in more.as_object().unwrap() {
        val[name] = value.clone();
    }
    val
}

fn option(value: &str, more: Value) -> Value {
    with(
        json!({"value": value, "label": value, "checked": false, "disabled": false}),
        more,
    )
}

fn picker(options: &[Value], more: Value) -> Picker {
    let val = json!({"label": "", "style": "secondary", "disabled": false, "options": options, "multiple": true,
        "onPick": "pick", "busy": false, "more": false});
    match Part::read(&json!({"tag": "picker", "val": with(val, more)}), 2) {
        Part::Picker(picker) => *picker,
        other => panic!("{other:?}"),
    }
}

fn picked(value: &str) -> Pointed {
    Pointed::Option(value.into())
}

/// What is checked stays while its option is not among those given, and counts as another only where it is.
#[test]
fn what_is_checked_stays_while_its_option_is_gone() {
    let first = picker(
        &[option("a", json!({"checked": true})), option("b", json!({}))],
        json!({}),
    );
    let mut picking = Picking::new(&first, vec!["a".into()]);
    assert!(!picking.is_changed());
    picking.toggle("b");
    assert_eq!(picking.checked(), ["a", "b"]);
    // Others are found: one of them checked already.
    let next = picker(
        &[option("c", json!({"checked": true})), option("d", json!({}))],
        json!({}),
    );
    picking.follow(&next, true);
    assert_eq!(picking.checked(), ["a", "b", "c"]);
    picking.toggle("b");
    assert!(!picking.is_changed());
    picking.toggle("a");
    assert!(picking.is_changed());
    assert_eq!(picking.checked(), ["c"]);
}

/// The options are looked through here unless the part does, by their names and hints, in either case and width; the keys
/// go round those that can be picked.
#[test]
fn the_keys_go_round_what_is_found() {
    let of = picker(
        &[
            option("Alpha", json!({})),
            option("beta", json!({"hint": "alphabet"})),
            option("gone", json!({"label": "ALPHA 2", "disabled": true})),
            option("other", json!({})),
        ],
        json!({}),
    );
    let mut picking = Picking::new(&of, Vec::new());
    assert_eq!(picking.pointed(&of), Some(picked("Alpha")));
    assert!(picking.look_for("ａｌｐｈａ"));
    assert!(!picking.look_for("ａｌｐｈａ"));
    let found: Vec<_> = picking.found(&of).iter().map(|option| option.value.as_str()).collect();
    assert_eq!(found, ["Alpha", "beta", "gone"]);
    picking.step(&of, false);
    assert_eq!(picking.pointed(&of), Some(picked("beta")));
    picking.step(&of, false);
    assert_eq!(picking.pointed(&of), Some(picked("Alpha")));
    picking.step(&of, true);
    assert_eq!(picking.pointed(&of), Some(picked("beta")));
    picking.look_for("none");
    assert_eq!(picking.pointed(&of), None);
}

/// Where the part looks, nothing is settled until its options for what is typed now are there; what none is called can be
/// made then.
#[test]
fn nothing_is_settled_until_the_options_are_there() {
    let of = picker(&[option("a", json!({}))], json!({"onSearch": "s", "onCreate": "c"}));
    let mut picking = Picking::new(&of, Vec::new());
    assert!(picking.settled(&of));
    picking.look_for("new");
    assert!(!picking.settled(&of));
    assert_eq!(picking.creates(&of), None);
    picking.took("new".into());
    assert!(!picking.settled(&of));
    // A tree asked for before that is not the one with them.
    picking.follow(&of, false);
    assert!(!picking.settled(&of));
    picking.follow(&of, true);
    assert!(picking.settled(&of));
    assert_eq!(picking.creates(&of), Some("new"));
    let busy = picker(&[], json!({"onSearch": "s", "busy": true}));
    assert!(!picking.settled(&busy));
    let same = picker(
        &[option("x", json!({"label": "NEW"}))],
        json!({"onSearch": "s", "onCreate": "c"}),
    );
    assert_eq!(picking.creates(&same), None);
}

/// Of the dialogs in a tree the last shows, wherever it is; and what is in it does, whether what holds it is open or not.
#[test]
fn the_last_dialog_shows() {
    let dialog = |children: Value| json!({"part": {"tag": "dialog", "val": {"title": "", "wide": false, "children": children, "actions": []}}});
    let closed = json!({"part": {"tag": "popover", "val": {"label": "", "style": "ghost", "disabled": false,
        "stayOpen": false, "children": [2]}}});
    let stack = json!({"part": {"tag": "stack", "val": {"direction": "column", "gap": "none", "align": "stretch",
        "spread": false, "children": [1, 3]}}});
    let line = json!({"part": {"tag": "divider"}});
    let nodes = [line, dialog(json!([])), dialog(json!([0])), closed, stack];
    let tree = Tree::read(&json!({"nodes": nodes, "fill": false}), 2).unwrap();
    assert_eq!(tree.dialog(), Some(2));
    assert_eq!(tree.window_of(0), Some(2));
    let state = ViewState::default();
    assert!(tree.shows(0, &state, &|at, _| at == 2));
    assert!(!tree.shows(0, &state, &|_, _| false));
    assert!(!tree.shows(2, &state, &|_, _| false));
}

/// What is on the side of a split that is not drawn does not show.
#[test]
fn a_split_shows_the_sides_it_is_said_to() {
    let line = || json!({"part": {"tag": "divider"}});
    let split = json!({"part": {"tag": "split", "val": {"main": 0, "side": 1, "sideFirst": false,
        "narrow": "main-only"}}});
    let tree = Tree::read(&json!({"nodes": [line(), line(), split], "fill": false}), 2).unwrap();
    let state = ViewState::default();
    let main = |at: usize, child: usize| at == 2 && child == 0;
    assert!(tree.shows(0, &state, &main) && !tree.shows(1, &state, &main));
    assert!(tree.shows(1, &state, &|_, _| true) && tree.shows(2, &state, &main));
}

/// gpui's keys by the names a plugin gives them; letters in either case.
#[test]
fn a_key_is_the_one_a_plugin_names() {
    for (key, types, name) in [
        ("a", Some("a"), "a"),
        ("/", Some("?"), "?"),
        ("space", Some(" "), " "),
        ("enter", None, "Enter"),
        ("left", None, "ArrowLeft"),
        ("f2", None, "F2"),
    ] {
        assert_eq!(key_name(key, types), name);
    }
    assert!(same_key("a", "A") && same_key("Enter", "Enter"));
    assert!(!same_key("a", "b") && !same_key("Enter", "enter"));
}
