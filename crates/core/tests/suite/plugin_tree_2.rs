// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The trees of revision 2 as this app reads them, and those of revision 1 in its shape (crates/core/src/plugin_tree.rs):
// 4rtofl/Gasho.GPUI#851's 1, 2, 11 and 13, of what is read of a tree and kept of it. The WIT and the trees are copies of
// Gasho.Plugins' wit/parts-2.wit and of Gasho.Web's apps/web/test/fixtures; fixtures/parts-1/upgraded.json is what
// Gasho.Web's upgradeTree makes of trees.json.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use std::collections::HashMap;

use gasho_gpui_core::plugin_tree::{BAD_TREE, ICONS, Icon, PARTS_2, Part, Target, Tone, Tree, ViewState};
use serde_json::{Map, Value, json};

const WIT: &str = include_str!("fixtures/parts-2.wit");

/// A type of the WIT that has a name: its fields or cases, each with its type (none, of a case that has none).
enum Named {
    Record(Vec<(String, String)>),
    Variant(Vec<(String, Option<String>)>),
    Enum(Vec<String>),
}

/// `body` cut at its commas that are in no `<…>` nor `(…)`.
fn cut(body: &str) -> Vec<String> {
    let (mut all, mut last, mut depth) = (Vec::new(), String::new(), 0);
    for c in body.chars() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            all.push(std::mem::take(&mut last));
        } else {
            last.push(c);
        }
    }
    all.push(last);
    (all.iter().map(|item| item.trim().to_owned()))
        .filter(|item| !item.is_empty())
        .collect()
}

fn types() -> HashMap<String, Named> {
    let plain: Vec<&str> = (WIT.lines())
        .map(|line| line.split("//").next().unwrap_or_default().trim())
        .collect();
    let plain = plain.join(" ");
    let mut found = HashMap::new();
    for kind in ["record", "variant", "enum"] {
        for (at, _) in plain.match_indices(&format!(" {kind} ")) {
            let rest = &plain[at + kind.len() + 2..];
            let (name, rest) = rest.split_once('{').unwrap();
            let items = cut(rest.split_once('}').unwrap().0);
            let named = match kind {
                "record" => Named::Record(
                    (items.iter())
                        .map(|item| item.split_once(':').unwrap())
                        .map(|(name, of)| (name.trim().to_owned(), of.trim().to_owned()))
                        .collect(),
                ),
                "variant" => Named::Variant(
                    (items.iter())
                        .map(|item| match item.split_once('(') {
                            Some((name, of)) => (name.to_owned(), Some(of.strip_suffix(')').unwrap().to_owned())),
                            None => (item.clone(), None),
                        })
                        .collect(),
                ),
                _ => Named::Enum(items),
            };
            found.insert(name.trim().to_owned(), named);
        }
    }
    found
}

fn camel(name: &str) -> String {
    let mut words = name.split('-');
    let first = words.next().unwrap_or_default().to_owned();
    words.fold(first, |all, word| all + &word[..1].to_uppercase() + &word[1..])
}

fn names(types: &HashMap<String, Named>, name: &str) -> Vec<String> {
    match &types[name] {
        Named::Record(fields) => fields.iter().map(|(name, _)| name.clone()).collect(),
        Named::Variant(cases) => cases.iter().map(|(name, _)| name.clone()).collect(),
        Named::Enum(cases) => cases.clone(),
    }
}

/// Values of the type `of`, no two of which say the same: a plain one first, then one that differs in each thing it can
/// say. None: an option's that is left out.
fn samples(types: &HashMap<String, Named>, of: &str) -> Vec<Option<Value>> {
    let inside = |outer: &str| (of.strip_prefix(outer)).and_then(|rest| rest.strip_suffix('>'));
    let given = |of: &str| -> Vec<Value> { samples(types, of).into_iter().flatten().collect() };
    if let Some(of) = inside("option<") {
        return std::iter::once(None).chain(samples(types, of)).collect();
    }
    if let Some(of) = inside("list<") {
        return std::iter::once(json!([]))
            .chain(given(of).into_iter().map(|value| json!([value])))
            .map(Some)
            .collect();
    }
    if let Some(of) = inside("tuple<") {
        let parts: Vec<Vec<Value>> = cut(of).iter().map(|of| given(of)).collect();
        let plain: Vec<Value> = parts.iter().map(|values| values[0].clone()).collect();
        let mut all = vec![Some(json!(plain))];
        for (at, values) in parts.iter().enumerate() {
            for value in &values[1..] {
                let mut other = plain.clone();
                other[at] = value.clone();
                all.push(Some(json!(other)));
            }
        }
        return all;
    }
    let plain = match of {
        "string" => vec![json!(""), json!("x")],
        "bool" => vec![json!(false), json!(true)],
        "u32" | "node-id" | "timestamp" => vec![json!(0), json!(1)],
        "f32" | "f64" => vec![json!(0.0), json!(0.5)],
        named => match &types[named] {
            Named::Enum(cases) => cases.iter().map(|case| json!(case)).collect(),
            Named::Variant(cases) => (cases.iter())
                .flat_map(|(case, of)| match of {
                    Some(of) => (given(of).into_iter())
                        .map(|val| json!({"tag": case, "val": val}))
                        .collect::<Vec<_>>(),
                    None => vec![json!({"tag": case})],
                })
                .collect(),
            Named::Record(fields) => {
                let fields: Vec<(String, Vec<Option<Value>>)> = (fields.iter())
                    .map(|(name, of)| (camel(name), samples(types, of)))
                    .collect();
                let mut plain = Map::new();
                for (name, values) in &fields {
                    if let Some(value) = &values[0] {
                        plain.insert(name.clone(), value.clone());
                    }
                }
                let mut all = vec![Value::Object(plain.clone())];
                for (name, values) in &fields {
                    for value in values[1..].iter().flatten() {
                        let mut other = plain.clone();
                        other.insert(name.clone(), value.clone());
                        all.push(Value::Object(other));
                    }
                }
                all
            }
        },
    };
    plain.into_iter().map(Some).collect()
}

/// 4rtofl/Gasho.GPUI#851 (2): this app draws every part of the WIT, and reads each of their fields: two values that differ
/// in one alone are read as different parts.
#[test]
fn every_part_of_the_wit_is_read_with_each_of_its_fields() {
    let types = types();
    assert_eq!(names(&types, "part"), PARTS_2);
    let Named::Variant(parts) = &types["part"] else {
        panic!("part is a variant");
    };
    for (tag, of) in parts {
        let values = match of {
            Some(of) => (samples(&types, of).into_iter().flatten())
                .map(|val| json!({"tag": tag, "val": val}))
                .collect::<Vec<_>>(),
            None => vec![json!({"tag": tag})],
        };
        let mut read: HashMap<String, Value> = HashMap::new();
        for value in values {
            let part = Part::read(&value, 2);
            assert!(!matches!(part, Part::Unknown(_)), "{value}");
            if let Some(other) = read.insert(format!("{part:?}"), value.clone()) {
                panic!("read as the same: {other} and {value}");
            }
        }
    }
}

/// So is the header of a tree; and the rest of a tree has nothing this app does not look at.
#[test]
fn the_header_of_a_tree_is_read_with_each_of_its_fields() {
    let types = types();
    let mut read: HashMap<String, Value> = HashMap::new();
    for header in samples(&types, "view-header").into_iter().flatten() {
        let node = json!({"part": {"tag": "divider"}, "hints": []});
        let tree = Tree::read(&json!({"nodes": [node, node], "header": header, "fill": false}), 2).unwrap();
        if let Some(other) = read.insert(format!("{:?}", tree.header.unwrap()), header.clone()) {
            panic!("read as the same: {other} and {header}");
        }
    }
    assert_eq!(names(&types, "tree"), ["nodes", "header", "fill"]);
    // 2.2 names no hint.
    assert_eq!(names(&types, "node"), ["part", "key", "hints"]);
    let told = ["none", "text", "flag", "texts", "task", "form", "move", "drop"];
    assert_eq!(names(&types, "event-value"), told);
}

/// 4rtofl/Gasho.GPUI#851 (13): the names of the icons are those the WIT lists, the marks of the agents and the other names
/// (that each is drawn is `every_icon_a_plugin_may_name_is_drawn` of src/ui/plugin_tree_view.rs).
#[test]
fn every_icon_the_wit_lists_has_a_name_here() {
    // Git may check it out with the line ends of Windows.
    let wit = WIT.replace("\r\n", "\n");
    let about = wit.split_once("/// One of Gasho's icons, by its name:").unwrap().1;
    let about = about.split_once("record icon {").unwrap().0;
    let (quoted, list) = about.split_once("///\n").unwrap();
    let mut listed: Vec<&str> = quoted.split('"').skip(1).step_by(2).collect();
    listed.extend(list.split_whitespace().filter(|word| *word != "///"));
    for some in ["claude", "qwen", "warning", "trash-2", "archive", "zap", "user-round"] {
        assert!(listed.contains(&some), "{some} is listed");
    }
    let missing: Vec<_> = listed.iter().filter(|name| !ICONS.contains(name)).collect();
    assert!(listed.len() > 120 && missing.is_empty(), "{missing:?}");
}

fn part(tag: &str, val: Value) -> Value {
    json!({"part": {"tag": tag, "val": val}, "hints": []})
}

fn keyed(key: &str, tag: &str, val: Value) -> Value {
    json!({"part": {"tag": tag, "val": val}, "key": key, "hints": []})
}

fn column(children: &[usize]) -> Value {
    json!({"direction": "column", "gap": "small", "align": "stretch", "spread": false, "children": children})
}

fn tree(nodes: &[Value]) -> Tree {
    Tree::read(&json!({"nodes": nodes, "fill": false}), 2).unwrap()
}

/// 4rtofl/Gasho.GPUI#851 (1): each sample of revision 1 is read into the very parts that revision 2 says the same with,
/// which one code draws: with nothing of what revision 2 adds.
#[test]
fn a_tree_of_revision_1_is_read_as_one_of_revision_2_that_says_the_same() {
    let before: Map<String, Value> = serde_json::from_str(include_str!("fixtures/parts-1/trees.json")).unwrap();
    let after: Map<String, Value> = serde_json::from_str(include_str!("fixtures/parts-1/upgraded.json")).unwrap();
    assert_eq!(before.len(), after.len());
    for (name, tree) in &before {
        let (first, second) = (Tree::from_json(tree).unwrap(), Tree::read(&after[name], 2).unwrap());
        assert_eq!((first.revision, &first.header, first.fill), (1, &None, false), "{name}");
        for (one, two) in first.nodes.iter().zip(&second.nodes) {
            match (&one.part, &two.part) {
                (Part::Unknown(one), Part::Unknown(two)) => assert_eq!(one, two.trim(), "{name}"),
                (one, two) => assert_eq!(one, two, "{name}"),
            }
            assert_eq!(one.key, two.key, "{name}");
        }
    }
    // A part that revision 1 has not is not drawn from a tree of it.
    let card = json!({"nodes": [part("card", json!({"tone": "neutral", "selected": false, "children": []}))]});
    assert_eq!(
        Tree::from_json(&card).unwrap().nodes[0].part,
        Part::Unknown("card".into())
    );
    assert!(matches!(Tree::read(&card, 2).unwrap().nodes[0].part, Part::Card { .. }));
}

/// 4rtofl/Gasho.GPUI#852 (16): what revision 2 adds to a group is not read of one of revision 1.
#[test]
fn a_group_of_revision_1_has_nothing_of_what_revision_2_adds() {
    let group = |more: Value| {
        let mut val = json!({"id": "g", "title": "まとまり", "collapsed": false, "children": []});
        val.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        json!({"nodes": [part("group", val)]})
    };
    let more = group(json!({"subtitle": "box", "tooltip": "/repo", "launch": {"machine": "m1", "path": "/repo"}}));
    let plain = group(json!({}));
    let of = |tree: &Value, revision: u32| Tree::read(tree, revision).unwrap().nodes.remove(0).part;
    assert_eq!(of(&more, 1), of(&plain, 1));
    assert_ne!(of(&more, 2), of(&plain, 2));
}

/// 4rtofl/Gasho.GPUI#851 (2): the samples of every part of revision 2 are read whole.
#[test]
fn the_samples_of_revision_2_are_read() {
    let samples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/suite/fixtures/parts-2");
    let mut found = std::collections::HashSet::new();
    for file in std::fs::read_dir(samples).unwrap() {
        let path = file.unwrap().path();
        let sample: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let tree = Tree::read(&sample, 2).unwrap_or_else(|why| panic!("{}: {why}", path.display()));
        for node in &tree.nodes {
            assert!(!matches!(node.part, Part::Unknown(_)), "{}: {node:?}", path.display());
        }
        found.extend((sample["nodes"].as_array().unwrap().iter()).map(|node| node["part"]["tag"].to_string()));
    }
    let missing: Vec<_> = PARTS_2
        .iter()
        .filter(|part| !found.contains(&json!(part).to_string()))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// The header's nodes are held by it alone; a tree whose last node is one of them has nothing below.
#[test]
fn a_tree_of_a_header_alone_has_no_root() {
    let text = |text: &str| {
        part(
            "text",
            json!({"text": text, "style": "normal", "tone": "neutral", "selectable": false}),
        )
    };
    let with = |actions: Value| {
        let back = json!({"tag": "page", "val": {"id": "list", "params": [["n", "17"]]}});
        let icon = json!({"name": "git-merge", "tone": "merged", "label": "マージ済み"});
        json!({"nodes": [text("a"), text("b")], "fill": true,
            "header": {"title": "題", "icon": icon, "back": back, "actions": actions}})
    };
    let alone = Tree::read(&with(json!([0, 1])), 2).unwrap();
    assert_eq!((alone.root(), alone.tops()), (None, vec![0, 1]));
    let header = alone.header.unwrap();
    assert_eq!(
        header.icon,
        Some(Icon {
            name: "git-merge".into(),
            tone: Tone::Merged,
            label: Some("マージ済み".into())
        })
    );
    let page = Target::Page {
        id: "list".into(),
        params: vec![("n".into(), "17".into())],
    };
    assert_eq!(header.back, Some(page));
    let both = Tree::read(&with(json!([0])), 2).unwrap();
    assert_eq!((both.root(), both.tops(), both.fill), (Some(1), vec![0, 1], true));
    for actions in [json!([0, 0]), json!([2])] {
        assert_eq!(Tree::read(&with(actions), 2), Err(BAD_TREE.to_string()));
    }
    let nothing = Tree::read(&json!({"nodes": [], "fill": false}), 2).unwrap();
    assert!(nothing.root().is_none() && nothing.header.is_none() && nothing.nodes.is_empty());
}

#[test]
fn a_tree_deeper_than_revision_2_has_them_is_refused() {
    let deep = |depth: usize| {
        let nodes: Vec<Value> = (0..depth)
            .map(|at| part("stack", column(&at.checked_sub(1).into_iter().collect::<Vec<_>>())))
            .collect();
        Tree::read(&json!({"nodes": nodes, "fill": false}), 2)
    };
    assert!(deep(64).is_ok());
    assert_eq!(deep(65), Err(BAD_TREE.to_string()));
}

/// 4rtofl/Gasho.GPUI#851 (3): in a view as high as its place, what takes the height the others leave is what WIT says:
/// through column stacks, splits and tabs up to the root alone.
#[test]
fn what_takes_the_height_that_is_left() {
    let scroll = |child: usize| part("scroll", json!({"followEnd": false, "child": child}));
    let nodes = [
        part("divider", Value::Null),
        scroll(0),
        part("divider", Value::Null),
        scroll(2),
        part("section", json!({"title": "見出し", "trailing": [], "children": [3]})),
        part("stack", column(&[1, 4])),
        part("divider", Value::Null),
        part(
            "split",
            json!({"main": 5, "side": 6, "sideFirst": false, "narrow": "side-below"}),
        ),
    ];
    let tall = |fill: bool| {
        let tree = Tree::read(&json!({"nodes": nodes, "fill": fill}), 2).unwrap();
        (0..nodes.len()).filter(|&id| tree.is_tall(id)).collect::<Vec<_>>()
    };
    assert_eq!(tall(true), [1, 5, 7], "not the one in the section");
    assert_eq!(tall(false), [0; 0]);
}

fn field(key: &str, value: &str) -> Value {
    keyed(
        key,
        "field",
        json!({"name": key, "label": key, "kind": "text", "value": value, "disabled": false, "autofocus": false,
            "keepDraft": false}),
    )
}

fn disclosure(key: &str, open: bool, children: &[usize]) -> Value {
    keyed(
        key,
        "disclosure",
        json!({"summary": key, "trailing": [], "open": open, "onToggle": "toggled", "children": children}),
    )
}

/// The node of `tree` with the key `key`.
fn at(tree: &Tree, key: &str) -> usize {
    (tree.nodes.iter())
        .position(|node| node.key.as_deref() == Some(key))
        .unwrap()
}

/// 4rtofl/Gasho.GPUI#851 (11): what the person made of a node with a key stays with it as nodes come before it or it goes
/// into another one without a key; the same key under another node with a key is another's.
#[test]
fn a_node_with_a_key_keeps_its_state_among_those_of_the_nearest_one_with_a_key_around_it() {
    let one = tree(&[field("f", ""), keyed("a", "stack", column(&[0]))]);
    let mut state = ViewState::default();
    state.type_text(&one, 0, "打った");
    let moved = tree(&[
        part("divider", Value::Null),
        field("f", ""),
        part("stack", column(&[1])),
        keyed("a", "stack", column(&[0, 2])),
    ]);
    state.follow(&moved);
    assert_eq!(state.text(&moved, 1), "打った");
    let other = tree(&[field("f", ""), keyed("b", "stack", column(&[0]))]);
    let mut there = state.clone();
    there.follow(&other);
    assert_eq!(there.text(&other, 0), "");
    let both = tree(&[
        field("f", ""),
        keyed("b", "stack", column(&[0])),
        field("f", ""),
        keyed("a", "stack", column(&[2])),
        part("stack", column(&[1, 3])),
    ]);
    state.follow(&both);
    assert_eq!(
        (state.text(&both, 0), state.text(&both, 2)),
        (String::new(), "打った".into())
    );
}

/// So do two of long keys, whose names are cut short.
#[test]
fn nodes_of_long_keys_are_kept_apart() {
    let long = "長".repeat(2000);
    let (one, two) = (format!("{long}1"), format!("{long}2"));
    let of = |first: &str, second: &str| tree(&[field(first, ""), field(second, ""), part("stack", column(&[0, 1]))]);
    let t = of(&one, &two);
    assert!(t.state_key(0).len() < 200 && t.state_key(0) != t.state_key(1));
    let again = of(&two, &one);
    assert_eq!(
        (t.state_key(0), t.state_key(1)),
        (again.state_key(1), again.state_key(0))
    );
}

/// 4rtofl/Gasho.GPUI#851 (11): what was typed in a node goes with it; how the person looked at one comes back with it.
#[test]
fn what_was_typed_goes_with_its_node_and_what_was_opened_comes_back() {
    let shown = tree(&[
        field("f", ""),
        disclosure("d", false, &[0]),
        part("stack", column(&[1])),
    ]);
    let mut state = ViewState::default();
    state.type_text(&shown, 0, "打った");
    let told = state.toggle(&shown, 1);
    let event = json!({"action": "toggled", "key": "d", "value": {"tag": "flag", "val": true}});
    assert_eq!(told, Some(event));
    let gone = tree(&[part("stack", column(&[]))]);
    state.follow(&gone);
    state.follow(&shown);
    assert!(state.is_open(&shown, at(&shown, "d")));
    assert_eq!(state.text(&shown, at(&shown, "f")), "");
}

/// 4rtofl/Gasho.GPUI#851 (6): what a tabs or a disclosure was told of and only gives back undoes nothing the person did
/// since; another value takes its place.
#[test]
fn a_tab_only_given_back_does_not_undo_the_one_picked_since() {
    let tabs = |selected: &str| {
        let tab = |id: &str| json!({"id": id, "label": id});
        let val = json!({"tabs": [tab("a"), tab("b"), tab("c")], "selected": selected, "onChange": "tab"});
        tree(&[keyed("t", "tabs", val)])
    };
    let first = tabs("a");
    let mut state = ViewState::default();
    let shown = |state: &ViewState, tree: &Tree| state.tab(tree, 0).unwrap();
    state.pick_tab(&first, 0, "b");
    state.pick_tab(&first, 0, "c");
    let back = tabs("b");
    state.follow(&back);
    assert_eq!(shown(&state, &back), "c");
    state.follow(&first);
    assert_eq!(shown(&state, &first), "a", "given another than the last");
}

/// 4rtofl/Gasho.GPUI#861 (13): a part that is back, which knows nothing of the view, is told of what differs from what it
/// gives, told before or not; of nothing else.
#[test]
fn a_part_that_is_back_is_told_what_differs_from_what_it_gives() {
    let shown = |typed: &str, open: bool| {
        let mut field = field("f", typed);
        field["part"]["val"]["onChange"] = json!("typed");
        tree(&[field, disclosure("d", open, &[]), part("stack", column(&[0, 1]))])
    };
    let first = shown("", false);
    let mut state = ViewState::default();
    assert_eq!(state.tell_again(&first, 0), None);
    assert_eq!(state.tell_again(&first, 1), None);
    state.type_text(&first, 0, "あ");
    state.tell(&first, 0);
    state.toggle(&first, 1);
    let typed = json!({"action": "typed", "key": "f", "value": {"tag": "text", "val": "あ"}});
    let opened = json!({"action": "toggled", "key": "d", "value": {"tag": "flag", "val": true}});
    for _ in 0..2 {
        state.follow(&first);
        assert_eq!(state.tell_again(&first, 0), Some(typed.clone()));
        assert_eq!(state.tell_again(&first, 1), Some(opened.clone()));
        assert_eq!(state.tell_again(&first, 2), None);
    }
    let knows = shown("あ", true);
    state.follow(&knows);
    assert_eq!(state.tell_again(&knows, 0), None);
    assert_eq!(state.tell_again(&knows, 1), None);
}
