// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The trees of plugins' views as this app reads and draws them (src/plugin_tree.rs): 4rtofl/Gasho.GPUI#631's
// completion conditions 3 (each part of revision 1 shows what it should) and 4 (a button sends its action and its
// node's key to `handle`).

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui::plugin_tree::{BAD_TREE, Drawn, PARTS, Part, TimeFormat, Tree, UNKNOWN_PART, ViewState, drawn, event};
use serde_json::{Value, json};

fn node(tag: &str, val: Value) -> Value {
    json!({"part": {"tag": tag, "val": val}, "key": null})
}

fn keyed(tag: &str, val: Value, key: &str) -> Value {
    json!({"part": {"tag": tag, "val": val}, "key": key})
}

fn text(t: &str) -> Value {
    node(
        "text",
        json!({"text": t, "style": "normal", "tone": "neutral", "maxLines": null, "selectable": false}),
    )
}

fn column(children: &[usize]) -> Value {
    node(
        "stack",
        json!({"direction": "column", "gap": "small", "align": "stretch", "spread": false, "children": children}),
    )
}

fn tree(nodes: Vec<Value>) -> Tree {
    Tree::from_json(&json!({ "nodes": nodes })).unwrap()
}

fn time_text(at: u64, format: TimeFormat) -> String {
    format!("{at} {format:?}")
}

/// What the tree draws: each node's kind and texts, in order.
fn outline(t: &Tree, state: &ViewState) -> Vec<(&'static str, Vec<String>)> {
    drawn(t, state, &time_text)
        .into_iter()
        .map(|Drawn { kind, texts, .. }| (kind, texts))
        .collect()
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// 完了の条件 3：revision 1 のどの部品も、その node の木を描くと、決まった要素と文字が出る。
#[test]
fn each_part_of_revision_1_draws_its_elements_and_texts() {
    let session = json!({"machine": "m1", "sessionId": "s1"});
    let nodes = vec![
        // 0..
        text("本文"),
        node("markdown", json!("**太字**")),
        node(
            "code",
            json!({"text": "fn main() {}", "language": "rust", "maxLines": null}),
        ),
        node("diff", json!("-a\n+b")),
        node(
            "image",
            json!({"src": "data:image/png;base64,AA==", "alt": "図", "maxWidth": 120}),
        ),
        node("badge", json!({"label": "新", "tone": "accent", "icon": null})),
        node("icon", json!("book-open")),
        node("time", json!({"at": 1000, "format": "date"})),
        node("progress", json!({"label": "読み込み中", "value": 0.5})),
        node("divider", Value::Null),
        // 10..
        keyed(
            "button",
            json!({"label": "押す", "action": "press", "style": "primary", "icon": null, "disabled": false, "confirm": null}),
            "b1",
        ),
        node(
            "empty",
            json!({"title": "何もありません", "body": "まだです", "action": 10}),
        ),
        node(
            "callout",
            json!({"tone": "warning", "title": "注意", "body": "気をつけて", "actions": []}),
        ),
        node("link", json!({"label": "開く", "url": "https://example.com"})),
        node(
            "menu",
            json!({"label": "その他", "icon": null, "items": [{"label": "消す", "action": "remove", "icon": null, "danger": true, "disabled": false}]}),
        ),
        text("一つ目のタブ"),
        text("二つ目のタブ"),
        node(
            "tabs",
            json!({"tabs": [{"id": "a", "label": "A", "badge": "2", "child": 15}, {"id": "b", "label": "B", "badge": null, "child": 16}], "selected": "a", "onChange": null}),
        ),
        text("中身"),
        node(
            "disclosure",
            json!({"summary": "詳しく", "open": false, "children": [18]}),
        ),
        // 20..
        node(
            "field",
            json!({"name": "q", "label": "言葉", "kind": "search", "value": "", "placeholder": "入れる", "onChange": null}),
        ),
        node(
            "select",
            json!({"name": "lang", "label": "言語", "options": [{"value": "ja", "label": "日本語"}], "value": "ja", "onChange": null}),
        ),
        node(
            "checkbox",
            json!({"name": "all", "label": "すべて", "checked": true, "switch": false, "onChange": null}),
        ),
        node(
            "form",
            json!({"action": "search", "submitLabel": "調べる", "children": [20, 21, 22]}),
        ),
        node(
            "row",
            json!({"title": "行", "subtitle": "下の文", "icon": null, "trailing": [], "action": "open", "selected": false}),
        ),
        node("rows", json!([24])),
        text("セル"),
        node(
            "table",
            json!({"columns": [{"label": "名前", "numeric": false}], "rows": [[26]]}),
        ),
        keyed(
            "text",
            json!({"text": "カード", "style": "normal", "tone": "neutral", "maxLines": null, "selectable": false}),
            "c1",
        ),
        node(
            "board",
            json!({"columns": [{"id": "todo", "title": "やる", "cards": [28]}], "onMove": "move"}),
        ),
        // 30..
        node("terminal", session.clone()),
        node("transcript", session.clone()),
        node("message-input", json!({"session": session, "placeholder": "送る"})),
        node("session-item", json!({"machine": "m1", "sessionId": "s1"})),
        node("worktree-item", json!({"machine": "m1", "path": "/w"})),
        node(
            "group",
            json!({"id": "g", "title": "まとまり", "icon": null, "collapsed": false, "children": [33, 34], "onDrop": null}),
        ),
        node(
            "section",
            json!({"title": "見出し", "trailing": [], "children": [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 17, 19, 23, 25, 27, 29, 30, 31, 32, 35]}),
        ),
        node("scroll", json!({"maxHeight": 400, "child": 36})),
        column(&[37]),
    ];
    let t = tree(nodes);
    // Every part of revision 1 is read as itself, none as unknown.
    assert!(t.nodes.iter().all(|n| !matches!(n.part, Part::Unknown(_))));
    let got = outline(&t, &ViewState::default());
    let found: std::collections::HashSet<&str> = got.iter().map(|(k, _)| *k).collect();
    for part in PARTS {
        assert!(found.contains(part), "{part} is not drawn");
    }
    let texts =
        |kind: &str| -> Vec<Vec<String>> { got.iter().filter(|(k, _)| *k == kind).map(|(_, t)| t.clone()).collect() };
    assert_eq!(texts("section"), vec![s(&["見出し"])]);
    assert_eq!(texts("markdown"), vec![s(&["**太字**"])]);
    assert_eq!(texts("code"), vec![s(&["fn main() {}"])]);
    assert_eq!(texts("diff"), vec![s(&["-a\n+b"])]);
    assert_eq!(texts("image"), vec![s(&["図"])]);
    assert_eq!(texts("badge"), vec![s(&["新"])]);
    assert_eq!(texts("time"), vec![s(&["1000 Date"])]);
    assert_eq!(texts("progress"), vec![s(&["読み込み中"])]);
    assert_eq!(texts("empty"), vec![s(&["何もありません", "まだです"])]);
    assert_eq!(texts("button"), vec![s(&["押す"])]);
    assert_eq!(texts("callout"), vec![s(&["注意", "気をつけて"])]);
    assert_eq!(texts("link"), vec![s(&["開く"])]);
    assert_eq!(texts("menu"), vec![s(&["その他"])]);
    assert_eq!(texts("tabs"), vec![s(&["A 2", "B"])]);
    assert_eq!(texts("disclosure"), vec![s(&["詳しく"])]);
    assert_eq!(texts("form"), vec![s(&["調べる"])]);
    assert_eq!(texts("field"), vec![s(&["言葉"])]);
    assert_eq!(texts("select"), vec![s(&["言語"])]);
    assert_eq!(texts("checkbox"), vec![s(&["すべて"])]);
    assert_eq!(texts("row"), vec![s(&["行", "下の文"])]);
    assert_eq!(texts("table"), vec![s(&["名前"])]);
    assert_eq!(texts("board"), vec![s(&["やる"])]);
    assert_eq!(texts("group"), vec![s(&["まとまり"])]);
    // The tab shown is the tree's; a closed disclosure's nodes are not drawn.
    let all_texts: Vec<String> = got
        .iter()
        .filter(|(k, _)| *k == "text")
        .flat_map(|(_, t)| t.clone())
        .collect();
    assert!(all_texts.contains(&"一つ目のタブ".to_string()));
    assert!(!all_texts.contains(&"二つ目のタブ".to_string()));
    assert!(!all_texts.contains(&"中身".to_string()));
    assert!(all_texts.contains(&"セル".to_string()));
    assert!(all_texts.contains(&"カード".to_string()));
}

/// 完了の条件 3：タブ・開閉・打った文字は、GPUI の中で扱う（木を描き直しても残る）。
#[test]
fn tabs_disclosures_and_typed_text_are_kept_by_the_app() {
    let nodes = vec![
        text("A の中"),
        text("B の中"),
        keyed(
            "tabs",
            json!({"tabs": [{"id": "a", "label": "A", "badge": null, "child": 0}, {"id": "b", "label": "B", "badge": null, "child": 1}], "selected": "a", "onChange": "tab"}),
            "t",
        ),
        text("中身"),
        keyed(
            "disclosure",
            json!({"summary": "詳しく", "open": false, "children": [3]}),
            "d",
        ),
        keyed(
            "field",
            json!({"name": "q", "label": "言葉", "kind": "text", "value": "初め", "placeholder": null, "onChange": "typed"}),
            "f",
        ),
        column(&[2, 4, 5]),
    ];
    let t = tree(nodes.clone());
    let mut state = ViewState::default();
    let changed = state.pick_tab(&t, 2, "b");
    assert_eq!(
        changed,
        Some(json!({"action": "tab", "key": "t", "value": {"tag": "text", "val": "b"}}))
    );
    state.toggle(&t, 4);
    state.type_text(&t, 5, "打った");
    // The part draws its tree again: what the app keeps stays.
    let again = tree(nodes);
    let texts: Vec<String> = drawn(&again, &state, &time_text)
        .into_iter()
        .filter(|d| d.kind == "text")
        .flat_map(|d| d.texts)
        .collect();
    assert_eq!(texts, s(&["B の中", "中身"]));
    assert_eq!(state.text(&again, 5), "打った");
    assert_eq!(
        state.change_event(&again, 5),
        Some(json!({"action": "typed", "key": "f", "value": {"tag": "text", "val": "打った"}}))
    );
}

/// 完了の条件 3：知らない部品は「この部品は、この版の Gasho では出せません」と出す。
#[test]
fn an_unknown_part_says_it_cannot_be_shown() {
    let t = tree(vec![node("hologram", json!({"x": 1})), column(&[0])]);
    assert_eq!(t.nodes[0].part, Part::Unknown("hologram".into()));
    assert_eq!(
        outline(&t, &ViewState::default()),
        vec![("stack", vec![]), ("unknown", s(&[UNKNOWN_PART]))]
    );
    assert_eq!(UNKNOWN_PART, "この部品は、この版の Gasho では出せません");
}

#[test]
fn a_tree_whose_part_holds_a_later_node_or_one_twice_is_refused() {
    let ahead = json!({"nodes": [column(&[1]), text("a")]});
    assert_eq!(Tree::from_json(&ahead), Err(BAD_TREE.to_string()));
    let twice = json!({"nodes": [text("a"), column(&[0]), column(&[0, 1])]});
    assert_eq!(Tree::from_json(&twice), Err(BAD_TREE.to_string()));
    assert!(Tree::from_json(&json!({"x": 1})).is_err());
}

/// 完了の条件 4：ボタンを押すと、その action と node の key が ui-event で handle に届く形になる。
#[test]
fn a_button_pressed_sends_its_action_and_its_nodes_key() {
    let t = tree(vec![
        keyed(
            "button",
            json!({"label": "呼ぶ", "action": "call", "style": "primary", "icon": null, "disabled": false, "confirm": null}),
            "b1",
        ),
        node(
            "button",
            json!({"label": "止めた", "action": "never", "style": "secondary", "icon": null, "disabled": true, "confirm": null}),
        ),
        keyed(
            "menu",
            json!({"label": "", "icon": "more", "items": [{"label": "消す", "action": "remove", "icon": null, "danger": true, "disabled": false}]}),
            "m",
        ),
        keyed(
            "row",
            json!({"title": "行", "subtitle": null, "icon": null, "trailing": [], "action": "open", "selected": false}),
            "r",
        ),
        column(&[0, 1, 2, 3]),
    ]);
    let state = ViewState::default();
    assert_eq!(
        state.button_event(&t, 0, None),
        Some(json!({"action": "call", "key": "b1", "value": {"tag": "none"}}))
    );
    // A disabled button sends nothing.
    assert_eq!(state.button_event(&t, 1, None), None);
    assert_eq!(
        state.button_event(&t, 2, Some(0)),
        Some(json!({"action": "remove", "key": "m", "value": {"tag": "none"}}))
    );
    assert_eq!(
        state.button_event(&t, 3, None),
        Some(json!({"action": "open", "key": "r", "value": {"tag": "none"}}))
    );
    // A node without a key sends none.
    assert_eq!(
        event("x", None, json!({"tag": "none"})),
        json!({"action": "x", "value": {"tag": "none"}})
    );
}

/// ボタンの `confirm`（WIT の「Asks the person with this text before the action.」）：文のあるボタンは、押したあと、その文で
/// 確かめてから event を送る。文の無いもの、空のもの、押せないものは確かめない。
#[test]
fn a_button_with_confirm_says_what_to_ask_before_its_event_is_sent() {
    let button = |label: &str, confirm: Value, disabled: bool| json!({"label": label, "action": "remove", "style": "danger", "icon": null, "disabled": disabled, "confirm": confirm});
    let t = tree(vec![
        keyed("button", button("消す", json!("本当に消しますか？"), false), "b1"),
        keyed("button", button("消す", Value::Null, false), "b2"),
        keyed("button", button("消す", json!(""), false), "b3"),
        keyed("button", button("消す", json!("止めたボタン"), true), "b4"),
        text("ボタンでない"),
        column(&[0, 1, 2, 3, 4]),
    ]);
    assert_eq!(t.confirm_of(0), Some("本当に消しますか？"));
    for id in [1, 2, 3, 4, 5, 6] {
        assert_eq!(t.confirm_of(id), None, "node {id}");
    }
    // The event sent once the person says yes is the button's own.
    assert_eq!(
        ViewState::default().button_event(&t, 0, None),
        Some(json!({"action": "remove", "key": "b1", "value": {"tag": "none"}}))
    );
}

/// 完了の条件 4：フォームは、中の欄の値を名前で、型つきで送る。
#[test]
fn a_form_sends_its_fields_by_name() {
    let t = tree(vec![
        node(
            "field",
            json!({"name": "q", "label": "言葉", "kind": "text", "value": "初め", "placeholder": null, "onChange": null}),
        ),
        node(
            "checkbox",
            json!({"name": "all", "label": "すべて", "checked": false, "switch": true, "onChange": "all"}),
        ),
        node(
            "select",
            json!({"name": "lang", "label": "言語", "options": [{"value": "ja", "label": "日本語"}, {"value": "en", "label": "English"}], "value": "ja", "onChange": null}),
        ),
        keyed(
            "form",
            json!({"action": "search", "submitLabel": "調べる", "children": [0, 1, 2]}),
            "f",
        ),
    ]);
    let mut state = ViewState::default();
    state.type_text(&t, 0, "合掌");
    assert_eq!(
        state.toggle_check(&t, 1),
        Some(json!({"action": "all", "value": {"tag": "flag", "val": true}}))
    );
    assert_eq!(state.pick(&t, 2, "en"), None);
    assert_eq!(
        state.form_event(&t, 3),
        Some(json!({"action": "search", "key": "f", "value": {"tag": "form", "val": [
            ["q", {"tag": "text", "val": "合掌"}],
            ["all", {"tag": "flag", "val": true}],
            ["lang", {"tag": "text", "val": "en"}],
        ]}}))
    );
}

#[test]
fn a_card_moved_on_a_board_sends_the_move() {
    let t = tree(vec![
        keyed(
            "text",
            json!({"text": "カード", "style": "normal", "tone": "neutral", "maxLines": null, "selectable": false}),
            "c1",
        ),
        keyed(
            "board",
            json!({"columns": [{"id": "todo", "title": "やる", "cards": [0]}, {"id": "done", "title": "済み", "cards": []}], "onMove": "move"}),
            "bd",
        ),
    ]);
    assert_eq!(
        ViewState::move_event(&t, 1, "c1", "todo", "done", 0),
        Some(
            json!({"action": "move", "key": "bd", "value": {"tag": "move", "val": {"card": "c1", "fromColumn": "todo", "toColumn": "done", "index": 0}}})
        )
    );
}

/// 4rtofl/Gasho.GPUI#844 (8): a tree is empty with no part, or with none but those that only lay out others.
#[test]
fn a_tree_with_no_part_to_see_is_empty() {
    assert!(tree(vec![]).is_empty());
    assert!(tree(vec![column(&[])]).is_empty());
    assert!(tree(vec![column(&[]), column(&[0])]).is_empty());
    assert!(!tree(vec![text("a"), column(&[0])]).is_empty());
    // One this app does not know is told of where it is.
    assert!(!tree(vec![node("of a newer Gasho", json!({}))]).is_empty());
}
