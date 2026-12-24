// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The trees of plugins' views as this app reads and draws them (src/plugin_tree.rs): 4rtofl/Gasho.GPUI#631's
// completion conditions 3 (each part of revision 1 shows what it should) and 4 (a button sends its action and its
// node's key to `handle`), and 4rtofl/Gasho.GPUI#840's 3, 5, 7, 9 and 11, of what is read of a tree and kept of it.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui::plugin_tree::{
    BAD_TREE, Drawn, Dropped, FieldKind, PARTS, Part, SessionRef, TimeFormat, Tree, UNKNOWN_PART, ViewState,
    WorktreeRef, drawn, event, folded, folded_start, number_text, range_problem, time_changes, time_text as time_said,
};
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
    let asked = |id| t.confirm_of(id, None).map(|confirm| confirm.text.as_str());
    assert_eq!(asked(0), Some("本当に消しますか？"));
    for id in [1, 2, 3, 4, 5, 6] {
        assert_eq!(asked(id), None, "node {id}");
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

/// 4rtofl/Gasho.GPUI#841 (8): the place of a card carried to is told among the others of its column.
#[test]
fn a_card_carried_is_among_the_others_of_the_column_it_is_over() {
    let card = |key: &str| {
        keyed(
            "text",
            json!({"text": key, "style": "normal", "tone": "neutral", "maxLines": null, "selectable": false}),
            key,
        )
    };
    let columns = json!([{"id": "x", "title": "x", "cards": [0, 1]}, {"id": "y", "title": "y", "cards": [2]}]);
    let t = tree(vec![
        card("a"),
        card("b"),
        card("c"),
        keyed("board", json!({"columns": columns, "onMove": "move"}), "bd"),
    ]);
    assert_eq!((t.card_at(3, "b"), t.card_at(3, "z")), (Some((0, 1)), None));
    assert_eq!(t.cards_with(3, "a", (1, 1)), [vec![1], vec![2, 0]]);
    assert_eq!(t.cards_with(3, "a", (1, 9)), [vec![1], vec![2, 0]]);
    assert_eq!(t.cards_with(3, "a", (0, 1)), [vec![1, 0], vec![2]]);
    assert_eq!(t.cards_with(3, "z", (0, 0)), [vec![0, 1], vec![2]]);
}

/// 4rtofl/Gasho.GPUI#841 (9): what is dropped in a group is told by what it is.
#[test]
fn what_is_dropped_in_a_group_sends_the_drop() {
    let group = |on_drop: Value| {
        tree(vec![keyed(
            "group",
            json!({"id": "g1", "title": "g", "icon": null, "collapsed": false, "children": [], "onDrop": on_drop}),
            "g",
        )])
    };
    let session = Dropped::Session(SessionRef {
        machine: "m".into(),
        session_id: "s".into(),
    });
    let worktree = Dropped::Worktree(WorktreeRef {
        machine: "m".into(),
        path: "/w".into(),
    });
    let sent = |dropped: Value| Some(json!({"action": "put", "key": "g", "value": {"tag": "drop", "val": dropped}}));
    let t = group(json!("put"));
    assert_eq!(
        ViewState::drop_event(&t, 0, &session),
        sent(json!({"tag": "session", "val": {"machine": "m", "sessionId": "s"}}))
    );
    assert_eq!(
        ViewState::drop_event(&t, 0, &worktree),
        sent(json!({"tag": "worktree", "val": {"machine": "m", "path": "/w"}}))
    );
    assert_eq!(ViewState::drop_event(&group(Value::Null), 0, &session), None);
}

/// A view shows one conversation: that its first `transcript` or `message-input` names.
#[test]
fn a_view_shows_the_conversation_it_names_first() {
    let session = |id: &str| json!({"machine": "m", "sessionId": id});
    let input = |id: &str| node("message-input", json!({"session": session(id), "placeholder": null}));
    let t = tree(vec![
        node("transcript", session("2")),
        input("1"),
        node("transcript", session("1")),
        input("1"),
        column(&[1, 0, 2, 3]),
    ]);
    let talk = t.talk().unwrap();
    assert_eq!(talk.session.session_id, "1");
    assert_eq!((talk.transcript, talk.input), (Some(2), Some(1)));
    assert_eq!(tree(vec![text("なし")]).talk(), None);
}

/// 4rtofl/Gasho.GPUI#840 (11): a form sends its own fields, and not those of a form in it.
#[test]
fn a_form_sends_none_of_the_fields_of_a_form_in_it() {
    let field = |name: &str| {
        node(
            "field",
            json!({"name": name, "label": name, "kind": "text", "value": name, "placeholder": null, "onChange": null}),
        )
    };
    let form = |action: &str, children: &[usize]| {
        node(
            "form",
            json!({"action": action, "submitLabel": "送る", "children": children}),
        )
    };
    let t = tree(vec![
        field("inner"),
        form("in", &[0]),
        field("outer"),
        column(&[1, 2]),
        form("out", &[3]),
    ]);
    let state = ViewState::default();
    let names = |id| {
        let event = state.form_event(&t, id).unwrap();
        let fields = event["value"]["val"].as_array().unwrap().clone();
        (fields.iter())
            .map(|f| f[0].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(1), s(&["inner"]));
    assert_eq!(names(4), s(&["outer"]));
    assert_eq!((t.form_of(0), t.form_of(2)), (Some(1), Some(4)));
}

/// A tree of a tabs, a disclosure, a checkbox, a select and a field, each of the value given it.
fn of_values(tab: &str, open: bool, checked: bool, picked: &str, typed: &str) -> Tree {
    tree(vec![
        text("A の中"),
        text("B の中"),
        keyed(
            "tabs",
            json!({"tabs": [{"id": "a", "label": "A", "badge": null, "child": 0}, {"id": "b", "label": "B", "badge": null, "child": 1}], "selected": tab, "onChange": null}),
            "tabs",
        ),
        keyed(
            "disclosure",
            json!({"summary": "詳しく", "open": open, "children": []}),
            "open",
        ),
        keyed(
            "checkbox",
            json!({"name": "c", "label": "c", "checked": checked, "switch": false, "onChange": null}),
            "check",
        ),
        keyed(
            "select",
            json!({"name": "s", "label": "s", "options": [], "value": picked, "onChange": null}),
            "select",
        ),
        keyed(
            "field",
            json!({"name": "f", "label": "f", "kind": "text", "value": typed, "placeholder": null, "onChange": "typed"}),
            "field",
        ),
        column(&[2, 3, 4, 5, 6]),
    ])
}

/// 4rtofl/Gasho.GPUI#840 (9): what the person made of a tab, a disclosure, a checkbox stays while the plugin gives the
/// same value, and goes as it gives another.
#[test]
fn a_value_the_plugin_changes_takes_the_place_of_the_person_s() {
    let first = of_values("a", false, false, "ja", "");
    let mut state = ViewState::default();
    state.pick_tab(&first, 2, "b");
    state.toggle(&first, 3);
    state.toggle_check(&first, 4);
    state.pick(&first, 5, "en");
    state.type_text(&first, 6, "打った");
    let shown = |state: &ViewState, t: &Tree| {
        (
            state.tab(t, 2).unwrap(),
            state.is_open(t, 3),
            state.checked(t, 4),
            state.text(t, 5),
            state.text(t, 6),
        )
    };
    let made = ("b".to_owned(), true, true, "en".to_owned(), "打った".to_owned());
    let same = of_values("a", false, false, "ja", "");
    state.follow(&same);
    assert_eq!(shown(&state, &same), made);
    // Given what the person made of it, it is the plugin's from there on.
    let given = of_values("b", true, true, "en", "打った");
    state.follow(&given);
    assert_eq!(shown(&state, &given), made);
    let other = of_values("a", false, false, "fr", "消した");
    state.follow(&other);
    assert_eq!(
        shown(&state, &other),
        ("a".to_owned(), false, false, "fr".to_owned(), "消した".to_owned())
    );
}

/// 4rtofl/Gasho.GPUI#840 (7): a field's text given back as it was told stays as typed since; another takes its place.
#[test]
fn a_text_only_given_back_does_not_undo_what_was_typed_since() {
    let of = |text: &str| of_values("a", false, false, "", text);
    let (mut state, first) = (ViewState::default(), of(""));
    for typed in ["が", "がっ"] {
        state.type_text(&first, 6, typed);
        state.tell(&first, 6);
    }
    state.type_text(&first, 6, "がっしょう");
    let mut last = first;
    for given in ["が", "がっ"] {
        let next = of(given);
        state.follow(&next);
        assert_eq!(state.text(&next, 6), "がっしょう", "{given}");
        last = next;
    }
    let cleared = of("");
    state.follow(&cleared);
    assert_eq!(state.text(&cleared, 6), "");
}

/// A text the part gives after a press was answered is what it made of that, even one typed before; what was typed since
/// is still only given back.
#[test]
fn a_text_given_after_a_press_is_the_part_s_even_one_typed_before() {
    let of = |text: &str| of_values("a", false, false, "", text);
    let (mut state, first) = (ViewState::default(), of(""));
    for typed in ["ga", "gasho"] {
        state.type_text(&first, 6, typed);
        state.tell(&first, 6);
    }
    state.press_sent();
    state.type_text(&first, 6, "gasho 2");
    state.tell(&first, 6);
    state.type_text(&first, 6, "gasho 23");
    state.press_answered();
    let mut later = state.clone();
    let again = of("gasho 2");
    later.follow(&again);
    assert_eq!(later.text(&again, 6), "gasho 23");
    let picked = of("ga");
    state.follow(&picked);
    assert_eq!(state.text(&picked, 6), "ga");
}

/// 4rtofl/Gasho.GPUI#851 (12): of two presses on their way, the answer to the first makes the part's only what was typed
/// before that one.
#[test]
fn a_text_typed_between_two_presses_stays_as_the_first_is_answered() {
    let of = |text: &str| of_values("a", false, false, "", text);
    let (mut state, first) = (ViewState::default(), of(""));
    for typed in ["ga", "gasho"] {
        state.type_text(&first, 6, typed);
        state.tell(&first, 6);
        state.press_sent();
    }
    state.type_text(&first, 6, "gasho 2");
    state.press_answered();
    let given = |state: &ViewState, text: &str| {
        let (mut state, next) = (state.clone(), of(text));
        state.follow(&next);
        state.text(&next, 6)
    };
    assert_eq!(given(&state, "ga"), "ga", "what it made of the first");
    assert_eq!(given(&state, "gasho"), "gasho 2", "only given back");
    state.press_answered();
    assert_eq!(given(&state, "gasho"), "gasho");
    // One lost with the connection counts for none of those after it.
    state.press_sent();
    state.presses_lost();
    state.press_sent();
    state.type_text(&first, 6, "合掌");
    state.tell(&first, 6);
    state.type_text(&first, 6, "合掌 2");
    state.press_answered();
    assert_eq!(given(&state, "合掌"), "合掌 2");
}

/// 4rtofl/Gasho.GPUI#840 (5): 「1 分前」 says when it becomes 「2 分前」; a date never changes.
#[test]
fn a_time_from_now_says_when_it_changes() {
    let at = 1_797_206_825_000_u64;
    let said = |now: f64| time_said(at, TimeFormat::Relative, now, 0);
    let mut now = at as f64 + 60_000.;
    assert_eq!(said(now), "1 分前");
    now = time_changes(at, TimeFormat::Relative, now, 0).unwrap();
    assert_eq!((said(now - 1.).as_str(), said(now).as_str()), ("1 分前", "2 分前"));
    for format in [TimeFormat::Date, TimeFormat::DateTime, TimeFormat::TimeOfDay] {
        assert_eq!(time_changes(at, format, now, 0), None);
    }
}

/// 4rtofl/Gasho.GPUI#840 (3): the lines past `max-lines` are folded, and counted.
#[test]
fn code_folds_past_its_max_lines() {
    assert_eq!(folded("a\nb\nc\nd", Some(2)), Some(("a\nb", 2)));
    assert_eq!(folded("a\nb\nc", Some(3)), None);
    assert_eq!(folded("a\nb\n", Some(2)), None, "the end of the last line is no line");
    assert_eq!(folded("a\nb", None), None);
}

/// 4rtofl/Gasho.GPUI#851 (4): the last lines of a code that shows its end, and how many are before them.
#[test]
fn code_from_its_end_folds_what_is_before() {
    assert_eq!(folded_start("a\nb\nc\nd", Some(2)), Some(("c\nd", 2)));
    assert_eq!(folded_start("a\nb\nc\n", Some(1)), Some(("c", 2)));
    assert_eq!(folded_start("a\nb\n", Some(2)), None);
    assert_eq!(folded_start("a\nb", None), None);
}

/// 4rtofl/Gasho.GPUI#851 (4): the time left and the time gone by, second by second.
#[test]
fn the_time_left_and_gone_by_go_on_by_the_second() {
    let at = 1_797_206_825_000_u64;
    let now = at as f64 - 90_000.;
    let said = |format, now: f64| time_said(at, format, now, 0);
    for (later, left) in [
        (0., "1:30"),
        (1., "1:30"),
        (1_000., "1:29"),
        (90_000., "0:00"),
        (95_000., "0:00"),
    ] {
        assert_eq!(said(TimeFormat::Remaining, now + later), left, "{later}");
    }
    let next = time_changes(at, TimeFormat::Remaining, now, 0).unwrap();
    assert_ne!(said(TimeFormat::Remaining, next + 1.), "1:30");
    assert_eq!(time_changes(at, TimeFormat::Remaining, at as f64, 0), None);
    let at = at as f64;
    for (later, gone) in [(0., "0:00"), (999., "0:00"), (61_000., "1:01"), (3_600_000., "1:00:00")] {
        assert_eq!(said(TimeFormat::Elapsed, at + later), gone, "{later}");
    }
    assert_eq!(
        time_changes(at as u64, TimeFormat::Elapsed, at + 500., 0),
        Some(at + 1_000.)
    );
}

/// 4rtofl/Gasho.GPUI#851 (4): a task checked says so in its text at once, and is as before where its part does not take
/// it.
#[test]
fn a_task_checked_is_written_in_its_text() {
    let markdown = json!({"text": "- [x] 済み\n- [ ] まだ", "images": [], "links": [], "onTask": "task"});
    let t = Tree::read(&json!({"nodes": [keyed("markdown", markdown, "m")], "fill": false}), 2).unwrap();
    let mut state = ViewState::default();
    state.follow(&t);
    let event = state.check_task(&t, 0, (1, 15), true);
    let value = json!({"tag": "task", "val": {"index": 1, "checked": true}});
    assert_eq!(event, Some(json!({"action": "task", "key": "m", "value": value})));
    assert_eq!(state.text(&t, 0), "- [x] 済み\n- [x] まだ");
    assert_eq!(state.check_task(&t, 0, (1, 4), true), None, "no box is there");
    state.undo(t.state_key(0));
    assert_eq!(state.text(&t, 0), "- [x] 済み\n- [ ] まだ");
}

#[test]
fn a_field_of_numbers_takes_numbers_alone() {
    for (typed, taken) in [
        ("１２．５", "12.5"),
        ("-3a", "-3"),
        ("1-2.3.4", "12.34"),
        ("ー７", "-7"),
        ("", ""),
    ] {
        assert_eq!(number_text(typed), taken, "{typed}");
    }
}

/// Two nodes of one key, which a plugin is not to give, keep what they keep apart.
#[test]
fn nodes_of_one_key_are_kept_apart() {
    let field = |value: &str| {
        keyed(
            "field",
            json!({"name": "f", "label": "f", "kind": "text", "value": value, "placeholder": null, "onChange": null}),
            "same",
        )
    };
    let t = tree(vec![field("1"), field("2"), column(&[0, 1])]);
    assert_ne!(t.state_key(0), t.state_key(1));
    assert_eq!(t.node_of(t.state_key(1)), Some(1));
    assert_eq!(t.child_with(2, 1), Some(1));
    // As many as there are, told apart without looking at all of those before each.
    let nodes: Vec<Value> = (0..20_000).map(|_| keyed("divider", Value::Null, "same")).collect();
    let many = tree(nodes);
    assert_eq!(many.node_of(many.state_key(19_999)), Some(19_999));
}

/// A tree of revision 2 of `nodes`, the last of them its root.
fn newer(nodes: Vec<Value>) -> Tree {
    Tree::read(&json!({"nodes": nodes, "fill": false}), 2).unwrap()
}

fn a_field(key: &str, kind: &str, value: &str, more: Value) -> Value {
    let mut val = json!({"name": key, "label": key, "kind": kind, "value": value, "disabled": false,
        "autofocus": false, "keepDraft": true});
    for (name, more) in more.as_object().unwrap() {
        val[name] = more.clone();
    }
    keyed("field", val, key)
}

fn a_form(children: &[usize], submit_on: &str) -> Value {
    let submit = json!({"label": "送る", "action": "send", "style": "primary", "disabled": false});
    let form = json!({"children": children, "submits": [submit], "trailing": [], "submitOn": submit_on,
        "disabled": false, "busy": false, "reset": true});
    keyed("form", form, "form")
}

/// 4rtofl/Gasho.GPUI#851 (6): a number is sent within what its field takes, its ends too; no number is not looked at.
#[test]
fn a_number_outside_its_range_is_not_sent() {
    let says = |min, max, text: &str| range_problem(FieldKind::Number, min, max, text);
    let both = (Some(1.), Some(2.5));
    for text in ["1", "2.5", " 2 ", "", "-"] {
        assert_eq!(says(both.0, both.1, text), None, "{text}");
    }
    assert_eq!(
        says(both.0, both.1, "3").as_deref(),
        Some("1 から 2.5 までの数にしてください。")
    );
    assert_eq!(says(Some(1.), None, "0").as_deref(), Some("1 以上の数にしてください。"));
    assert_eq!(says(None, Some(5.), "6").as_deref(), Some("5 以下の数にしてください。"));
    assert_eq!(range_problem(FieldKind::Text, Some(1.), None, "0"), None);
}

/// 4rtofl/Gasho.GPUI#851 (6): what a form sent goes from its fields, and what was typed since stays.
#[test]
fn what_a_form_sent_goes_from_its_fields() {
    let t = newer(vec![
        a_field("a", "text", "", json!({})),
        a_field("b", "text", "前の値", json!({})),
        a_field("c", "text", "", json!({})),
        a_form(&[0, 1, 2], "enter"),
    ]);
    let mut state = ViewState::default();
    state.type_text(&t, 0, "送った文");
    state.type_text(&t, 1, "直した値");
    state.type_text(&t, 2, "あ");
    let sent = state.sends(&t, 3);
    let drafts: Vec<_> = sent.iter().filter_map(|one| one.draft.clone()).collect();
    assert_eq!(drafts[0], ("a".to_owned(), "送った文".to_owned()));
    assert_eq!(drafts.len(), 3);
    state.type_text(&t, 0, "送った文と続き");
    state.type_text(&t, 2, "い");
    state.reset(&t, &sent);
    assert_eq!([0, 1, 2].map(|id| state.text(&t, id)), ["と続き", "前の値", "い"]);
}

/// 4rtofl/Gasho.GPUI#851 (7): a value given for a field still being written in takes the place of the text once that is
/// done.
#[test]
fn a_value_waits_for_what_is_being_written() {
    let of = |value: &str| newer(vec![a_field("a", "text", value, json!({}))]);
    let (before, now) = (of(""), of("別の値"));
    let mut state = ViewState::default();
    state.type_text(&before, 0, "がっしょう");
    let key = before.state_key(0).to_owned();
    assert!(state.follow_but(&now, |at| at == key).is_empty());
    state.type_text(&now, 0, "合掌");
    assert_eq!(state.text(&now, 0), "合掌");
    assert!(state.settle(&now, &key));
    assert_eq!(state.text(&now, 0), "別の値");
    assert!(!state.settle(&now, &key));
    // One not held is replaced at once.
    let mut state = ViewState::default();
    state.type_text(&before, 0, "a");
    assert_eq!(state.follow_but(&now, |_| false), [key]);
}

/// 4rtofl/Gasho.GPUI#851 (6): which form Enter sends, and which fields a form has: not those of a dialog in it.
#[test]
fn enter_sends_the_form_a_field_is_in() {
    let dialog = json!({"title": "窓", "wide": false, "children": [1], "actions": []});
    let of = |on: &str| {
        newer(vec![
            a_field("a", "multiline", "", json!({})),
            a_field("b", "text", "", json!({})),
            node("dialog", dialog.clone()),
            a_form(&[0, 2], on),
        ])
    };
    for (on, plain, with_modifier) in [
        ("enter", Some(3), Some(3)),
        ("mod-enter", None, Some(3)),
        ("button", None, None),
    ] {
        let t = of(on);
        assert_eq!(t.sent_by_enter(0, false), plain, "{on}");
        assert_eq!(t.sent_by_enter(0, true), with_modifier, "{on}");
        assert_eq!(t.enter_breaks(0), plain.is_none(), "{on}");
        assert_eq!(t.sent_by_enter(1, true), None);
        assert_eq!(t.controls_of(3), [0]);
        assert_eq!(t.only_field(3), None);
    }
    assert_eq!(of("enter").draft_of(0), Some("a"));
}
