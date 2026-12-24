// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What opens in a view and closes again, and the keys that press its buttons, in a window (4rtofl/Gasho.GPUI#851's 5
//! and 6).

use gpui::{Entity, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::super::Root;
use super::super::tab_stops::session_tests::redraw;
use super::PluginView;
use super::part_tests::{click, event, part, showing, shows, text};
use super::tests::{bubble_open, control, draws, kept_by, opened, place, window, written};
use super::typing_tests::{asks, button, fails, field, focus, focused, of, row, typed, values, wait, with};

fn popover(key: &str, children: &[usize], more: Value) -> Value {
    let val = json!({"label": key, "style": "secondary", "disabled": false, "stayOpen": false, "children": children});
    part(key, "popover", with(val, more))
}

fn option(value: &str, more: Value) -> Value {
    with(
        json!({"value": value, "label": value, "checked": false, "disabled": false}),
        more,
    )
}

fn picker(options: &[Value], more: Value) -> Value {
    let val = json!({"label": "選ぶもの", "style": "secondary", "disabled": false, "options": options,
        "multiple": false, "onPick": "pick", "busy": false, "more": false});
    part("p", "picker", with(val, more))
}

fn dialog(key: &str, children: &[usize], actions: &[usize], more: Value) -> Value {
    let val = json!({"title": key, "wide": false, "children": children, "actions": actions});
    part(key, "dialog", with(val, more))
}

fn menu(key: &str, items: &[Value]) -> Value {
    let entries: Vec<Value> = items.iter().map(|item| json!({"tag": "item", "val": item})).collect();
    part(
        key,
        "menu",
        json!({"label": key, "style": "secondary", "disabled": false, "entries": entries}),
    )
}

fn item(action: &str, more: Value) -> Value {
    let press = json!({"tag": "action", "val": action});
    with(
        json!({"label": action, "press": press, "danger": false, "disabled": false}),
        more,
    )
}

fn shortcut(key: &str, hold: u32) -> Value {
    json!({"shortcut": {"key": key, "holdMs": hold}})
}

fn keys(root: &Entity<Root>, keys: &str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(keys);
    redraw(root, cx);
}

/// The key `key` goes down, and does not go up.
fn goes_down(root: &Entity<Root>, key: &'static str, again: bool, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: again,
        prefer_character_input: false,
    });
    redraw(root, cx);
}

fn goes_up(root: &Entity<Root>, key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    redraw(root, cx);
}

/// The popovers of `view` that are open.
fn popovers(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |view, _| view.kept.popovers.borrow().len())
}

fn picking(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| view.kept.pick.borrow().is_some())
}

/// The key of the view's control with the focus, as its stops name it.
fn at(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| {
        let id = view.read(cx).stops.focused_id(window);
        id.map_or_else(String::new, |id| id.to_string())
    })
}

/// No event but renders is sent.
fn nothing(sent: &impl Fn() -> Option<Value>) {
    while let Some(wire) = sent() {
        assert_eq!(wire["type"], "plugin.view.render", "{wire}");
    }
}

/// 4rtofl/Gasho.GPUI#851 (19): the button of a menu, a picker or a popover with a label has a mark at its right that says it
/// opens something; one with an icon alone has none.
#[gpui::test]
fn a_button_with_a_label_says_that_it_opens_something(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |more: Value| {
        let mut menu = menu("menu", &[item("do", json!({}))]);
        menu["part"]["val"] = with(menu["part"]["val"].clone(), more.clone());
        of(&[
            text("t", "中身"),
            popover("popover", &[0], more.clone()),
            menu,
            picker(&[option("a", json!({}))], more),
            row(&[1, 2, 3]),
        ])
    };
    let marked = |view: &Entity<PluginView>, cx: &mut VisualTestContext| {
        let instance = view.read_with(cx, |view, _| view.instance.clone());
        ["popover-popover", "menu-menu", "picker-p"].map(|opener| {
            let (what, key) = opener.split_once('-').unwrap();
            let kept = kept_by(view, key, cx);
            let name = format!("plugin-view-{instance}-{what}-{kept}-opens");
            cx.debug_bounds(Box::leak(name.into_boxed_str())).is_some()
        })
    };
    let view = showing(&root, &sent, tree(json!({"label": "作る"})), cx);
    assert_eq!(marked(&view, cx), [true; 3]);
    shows(&root, &view, &sent, tree(json!({"label": "", "icon": "ellipsis"})), cx);
    assert_eq!(marked(&view, cx), [false; 3]);
}

/// 4rtofl/Gasho.GPUI#851 (6): a popover opens beside its button and tells its part; it closes once what was pressed in it
/// was done, on Esc before the bubble it is in, and on a press beside it, and gives the keys back.
#[test]
fn a_popover_closes_once_what_is_in_it_was_done() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = || {
        of(&[
            text("t", "中身"),
            button("do", json!({})),
            button("copy", json!({"press": {"tag": "copy", "val": "#17"}})),
            popover("more", &[0, 1, 2], json!({"onOpen": "opened"})),
            row(&[3]),
        ])
    };
    let view = showing(&root, &sent, tree(), cx);
    assert!(!seen.drew("中身"));
    let opens = control(&view, "popover", "more", cx);
    click(&root, opens, cx);
    assert!(seen.drew("中身"));
    let (action, value) = event(&root, &sent, cx);
    assert_eq!((action.as_str(), value), ("opened", json!({"tag": "none"})));
    draws(&root, &sent().unwrap(), tree(), cx);
    redraw(&root, cx);
    assert!(at(&view, cx).starts_with("button-"), "the keys are in it");

    // It stays until what was pressed is answered, and where that fails.
    let act = control(&view, "button", "do", cx);
    click(&root, act, cx);
    let wire = sent().unwrap();
    assert_eq!(popovers(&view, cx), 1);
    fails(&root, &wire, "できません", cx);
    assert_eq!(popovers(&view, cx), 1);
    assert!(seen.drew("できません"));
    click(&root, act, cx);
    assert_eq!(event(&root, &sent, cx).0, "do");
    assert_eq!(popovers(&view, cx), 0);
    assert!(at(&view, cx).starts_with("popover-"), "what opened it has the keys");
    draws(&root, &sent().unwrap(), tree(), cx);

    // Copying is done at once.
    click(&root, opens, cx);
    event(&root, &sent, cx);
    draws(&root, &sent().unwrap(), tree(), cx);
    redraw(&root, cx);
    let copy = control(&view, "button", "copy", cx);
    click(&root, copy, cx);
    assert_eq!(popovers(&view, cx), 0);

    click(&root, opens, cx);
    keys(&root, "escape", cx);
    assert_eq!(popovers(&view, cx), 0);
    assert!(bubble_open(&root, cx));
    click(&root, opens, cx);
    click(&root, opens, cx);
    assert_eq!(popovers(&view, cx), 0, "its button closes it");
}

/// 4rtofl/Gasho.GPUI#851 (6): one opened in another closes alone, and one that says so stays open.
#[gpui::test]
fn a_popover_in_another_closes_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |stays: bool| {
        of(&[
            button("do", json!({})),
            popover("inner", &[0], json!({"stayOpen": stays})),
            popover("outer", &[1], json!({})),
            row(&[2]),
        ])
    };
    let view = showing(&root, &sent, tree(true), cx);
    let press = |what: &str, key: &str, cx: &mut VisualTestContext| {
        let at = control(&view, what, key, cx);
        click(&root, at, cx);
    };
    press("popover", "outer", cx);
    press("popover", "inner", cx);
    assert_eq!(popovers(&view, cx), 2);
    press("button", "do", cx);
    event(&root, &sent, cx);
    assert_eq!(popovers(&view, cx), 2);
    draws(&root, &sent().unwrap(), tree(false), cx);
    redraw(&root, cx);
    press("button", "do", cx);
    event(&root, &sent, cx);
    assert_eq!(popovers(&view, cx), 1);
    draws(&root, &sent().unwrap(), tree(false), cx);
    redraw(&root, cx);
    keys(&root, "escape", cx);
    assert_eq!(popovers(&view, cx), 0);
}

/// 4rtofl/Gasho.GPUI#851 (6): a card and a row that have a menu open it wherever they are pressed.
#[gpui::test]
fn a_card_opens_its_menu_wherever_it_is_pressed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[
        text("t", "札"),
        menu("m", &[item("one", json!({})), item("two", json!({}))]),
        part(
            "card",
            "card",
            json!({"tone": "neutral", "menu": 1, "selected": false, "children": [0]}),
        ),
        row(&[2]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let card = control(&view, "tile", "card", cx);
    click(&root, card, cx);
    keys(&root, "down enter", cx);
    assert_eq!(event(&root, &sent, cx).0, "two");
}

/// 4rtofl/Gasho.GPUI#851 (6): the arrows, Home and End go round the tabs; one whose child is not there yet shows that it
/// is waited for.
#[gpui::test]
fn the_arrows_go_round_the_tabs(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tab = |id: &str, child: Option<usize>| json!({"id": id, "label": id, "child": child});
    let tabs = json!({"tabs": [tab("a", Some(0)), tab("b", None), tab("c", Some(1))], "selected": "a",
        "onChange": "tab"});
    let tree = of(&[text("t", "一"), text("u", "三"), part("tabs", "tabs", tabs)]);
    let view = showing(&root, &sent, tree, cx);
    let shown = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            let tree = view.tree.as_ref().unwrap();
            view.state.tab(tree, tree.nodes.len() - 1).unwrap()
        })
    };
    let first = control(&view, "tab0", "tabs", cx);
    click(&root, first, cx);
    for (key, tab) in [
        ("right", "b"),
        ("right", "c"),
        ("right", "a"),
        ("left", "c"),
        ("home", "a"),
        ("end", "c"),
    ] {
        keys(&root, key, cx);
        assert_eq!(shown(cx), tab, "{key}");
        assert!(at(&view, cx).starts_with("tab"));
    }
}

/// 4rtofl/Gasho.GPUI#851 (6): one option is picked at once, by Enter too, and is as before when that fails.
#[test]
fn a_picker_of_one_picks_at_once() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let options = [
        option("りんご", json!({"hint": "赤い", "checked": true})),
        option("みかん", json!({})),
        option("ぶどう", json!({"disabled": true})),
    ];
    let view = showing(
        &root,
        &sent,
        of(&[picker(&options, json!({"onOpen": "opened"})), row(&[0])]),
        cx,
    );
    let opens = control(&view, "picker", "p", cx);
    click(&root, opens, cx);
    assert_eq!(event(&root, &sent, cx).0, "opened");
    nothing(&sent);
    assert!(seen.drew("りんご") && seen.drew("赤い") && seen.drew("ぶどう"));
    cx.simulate_input("みか");
    redraw(&root, cx);
    keys(&root, "enter", cx);
    assert!(!picking(&view, cx));
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["value"], json!({"tag": "text", "val": "みかん"}));
    let picked = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            let tree = view.tree.as_ref().unwrap();
            view.state.picked(tree, 0)
        })
    };
    assert_eq!(picked(cx), ["みかん"]);
    // Not opened while it waits.
    click(&root, opens, cx);
    assert!(!picking(&view, cx));
    fails(&root, &wire, "選べません", cx);
    assert_eq!(picked(cx), ["りんご"]);
    assert!(seen.drew("選べません"));
}

/// 4rtofl/Gasho.GPUI#851 (6): several are told as the list closes, if they are others than before: by a press beside it,
/// Esc or 「反映する」, and not by 「やめる」; what is made goes after them.
#[test]
fn a_picker_of_several_tells_them_as_it_closes() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let options = [option("a", json!({"checked": true})), option("b", json!({}))];
    let tree = of(&[
        picker(&options, json!({"multiple": true, "onCreate": "create"})),
        row(&[0]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let opens = control(&view, "picker", "p", cx);
    let checked = |values: &[&str]| json!({"tag": "texts", "val": values});
    click(&root, opens, cx);
    assert!(!seen.drew("反映する"));
    keys(&root, "escape", cx);
    assert_eq!((picking(&view, cx), sent()), (false, None), "none is another");

    click(&root, opens, cx);
    keys(&root, "down enter", cx);
    assert!(seen.drew("反映する") && seen.drew("やめる"));
    let leave = control(&view, "leave", "p", cx);
    click(&root, leave, cx);
    assert_eq!((picking(&view, cx), sent()), (false, None));

    click(&root, opens, cx);
    keys(&root, "down enter escape", cx);
    assert_eq!(event(&root, &sent, cx).1, checked(&["a", "b"]));
    nothing(&sent);
    assert!(bubble_open(&root, cx));

    // Made once its part has the others.
    click(&root, opens, cx);
    keys(&root, "enter", cx);
    cx.simulate_input("c");
    redraw(&root, cx);
    assert!(seen.drew("「c」を作る"));
    keys(&root, "enter", cx);
    let (action, value) = event(&root, &sent, cx);
    assert_eq!((action.as_str(), value), ("pick", checked(&["b"])));
    let made = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.event");
    let made = &made.expect("it is made")["event"];
    assert_eq!(
        (&made["action"], &made["value"]),
        (&json!("create"), &json!({"tag": "text", "val": "c"}))
    );
}

/// 4rtofl/Gasho.GPUI#851 (6): its part is told of what is looked for once the typing stops, and Enter picks none until
/// the options for that are there; why it failed is said there.
#[test]
fn enter_picks_none_until_what_was_looked_for_is_there() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = |options: &[Value]| of(&[picker(options, json!({"onSearch": "search", "more": true})), row(&[0])]);
    let view = showing(&root, &sent, tree(&[option("a", json!({}))]), cx);
    let opens = control(&view, "picker", "p", cx);
    click(&root, opens, cx);
    assert!(seen.drew("ほかにもあります。名前の続きを入力してください。"));
    cx.simulate_input("x");
    wait(&root, 100, cx);
    cx.simulate_input("y");
    assert_eq!(sent(), None);
    keys(&root, "enter", cx);
    wait(&root, 250, cx);
    let (action, value) = event(&root, &sent, cx);
    assert_eq!(
        (action.as_str(), value),
        ("search", json!({"tag": "text", "val": "xy"}))
    );
    keys(&root, "enter", cx);
    assert!(picking(&view, cx));
    draws(&root, &sent().unwrap(), tree(&[option("xyz", json!({}))]), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None);

    cx.simulate_input("z");
    wait(&root, 250, cx);
    let wire = sent().unwrap();
    fails(&root, &wire, "探せません", cx);
    assert!(seen.drew("探せません"));
    keys(&root, "enter", cx);
    assert_eq!(sent(), None);
    keys(&root, "backspace", cx);
    wait(&root, 250, cx);
    event(&root, &sent, cx);
    draws(&root, &sent().unwrap(), tree(&[option("xyz", json!({}))]), cx);
    redraw(&root, cx);
    keys(&root, "enter", cx);
    assert_eq!(event(&root, &sent, cx).1, json!({"tag": "text", "val": "xyz"}));
}

/// A dialog `key` with a field, a button that does something and one that cancels; over a button behind it.
fn with_dialog(key: &str, more: Value) -> Value {
    of(&[
        button("behind", shortcut("b", 0)),
        field("t", json!({})),
        button("do", with(shortcut("d", 0), json!({"style": "danger"}))),
        dialog(key, &[1], &[2], more),
        row(&[0, 3]),
    ])
}

/// 4rtofl/Gasho.GPUI#851 (6): a dialog takes no press and no key in its first half second; its field has the keys, never
/// a button that does something; Esc, its `×` and a press beside it ask its part to close it, once.
#[test]
fn a_dialog_takes_nothing_at_first_and_asks_to_close() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = with_dialog("聞く", json!({"onClose": "close"}));
    let view = showing(&root, &sent, tree.clone(), cx);
    assert!(seen.drew("聞く"));
    assert!(focused(&view, "t", cx));
    let act = control(&view, "button", "do", cx);
    click(&root, act, cx);
    keys(&root, "escape", cx);
    assert_eq!(sent(), None, "too early");
    wait(&root, 500, cx);
    click(&root, act, cx);
    assert_eq!(event(&root, &sent, cx).0, "do");
    draws(&root, &sent().unwrap(), tree.clone(), cx);
    redraw(&root, cx);

    keys(&root, "escape", cx);
    keys(&root, "escape", cx);
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["action"], "close");
    assert!(seen.drew("聞く") && bubble_open(&root, cx));
    fails(&root, &wire, "閉じられません", cx);
    assert!(seen.drew("閉じられません"));
    assert_eq!(sent(), None, "asked once");
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(event(&root, &sent, cx).0, "close");
    draws(&root, &sent().unwrap(), tree, cx);
    redraw(&root, cx);
    let close = control(&view, "close", "聞く", cx);
    click(&root, close, cx);
    assert_eq!(event(&root, &sent, cx).0, "close");
    seen.clear();
    draws(&root, &sent().unwrap(), of(&[text("t", "後ろ"), row(&[0])]), cx);
    redraw(&root, cx);
    assert!(!seen.drew("聞く") && bubble_open(&root, cx));
    assert!(!root.read_with(cx, |root, _| root.keys_owned()));
}

/// 4rtofl/Gasho.GPUI#851 (6): one with nothing to type in has the keys itself; Tab goes round in it.
#[gpui::test]
fn the_keys_stay_in_a_dialog(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[
        button("behind", json!({})),
        button("a", json!({"style": "primary"})),
        button("b", json!({})),
        dialog("聞く", &[], &[1, 2], json!({})),
        row(&[0, 3]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    wait(&root, 500, cx);
    assert_eq!(at(&view, cx), "");
    let inside =
        |cx: &mut VisualTestContext| cx.update(|window, cx| view.read(cx).dialog_focus.contains_focused(window, cx));
    assert!(inside(cx));
    keys(&root, "enter", cx);
    assert_eq!(sent(), None);
    let stops: Vec<String> = (0..3)
        .map(|_| {
            keys(&root, "tab", cx);
            assert!(inside(cx));
            at(&view, cx)
        })
        .collect();
    assert_eq!(stops[0], stops[2]);
    assert_ne!(stops[0], stops[1]);
}

/// 4rtofl/Gasho.GPUI#851 (6): the dialogs of two views show one after the other.
#[test]
fn dialogs_of_two_views_take_turns() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let p = showing(&root, &sent, with_dialog("一つめ", json!({})), cx);
    let q = opened(&root, "q", cx);
    draws(&root, &sent().unwrap(), with_dialog("二つめ", json!({})), cx);
    place(&root, &q, cx);
    place(&root, &q, cx);
    assert!(seen.drew("一つめ") && !seen.drew("二つめ"));
    shows(&root, &p, &sent, of(&[text("t", "済み"), row(&[0])]), cx);
    place(&root, &q, cx);
    assert!(seen.drew("二つめ"));
}

/// 4rtofl/Gasho.GPUI#851 (5): the key of a button presses it, but with ⌘, Ctrl or Alt, as the person types, while another
/// button has it too, or while a dialog that the button is not in is open.
#[gpui::test]
fn a_key_presses_its_button(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |more: Value| {
        of(&[
            button("a", shortcut("a", 0)),
            button("b", more),
            field("t", json!({})),
            row(&[0, 1, 2]),
        ])
    };
    let view = showing(&root, &sent, tree(json!({})), cx);
    let away = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        redraw(&root, cx);
    };
    away(cx);
    keys(&root, "ctrl-a alt-a", cx);
    assert_eq!(sent(), None);
    keys(&root, "a", cx);
    keys(&root, "a", cx);
    assert_eq!(event(&root, &sent, cx).0, "a");
    draws(&root, &sent().unwrap(), tree(json!({})), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None, "not twice before it is answered");

    focus(&root, &view, "t", cx);
    keys(&root, "a", cx);
    assert_eq!((typed(&view, "t", cx).as_str(), sent()), ("a", None));
    away(cx);
    // Two have it, one of which cannot even be pressed.
    let same = with(shortcut("A", 0), json!({"disabled": true}));
    shows(&root, &view, &sent, tree(same), cx);
    keys(&root, "a", cx);
    assert_eq!(sent(), None);

    shows(&root, &view, &sent, with_dialog("聞く", json!({})), cx);
    wait(&root, 500, cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).dialog_focus.clone();
        window.focus(&focus, cx);
    });
    redraw(&root, cx);
    keys(&root, "b", cx);
    assert_eq!(sent(), None, "behind the dialog");
    keys(&root, "d", cx);
    assert_eq!(event(&root, &sent, cx).0, "do");
}

/// 4rtofl/Gasho.GPUI#851 (5): a key to be held down presses its button once it was for that long, and not when it is let
/// go before, another goes down, the window is left, or the button is another by then.
#[gpui::test]
fn a_key_held_down_presses_its_button_in_time(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |label: &str| {
        of(&[
            button("a", with(shortcut("a", 800), json!({"label": label}))),
            row(&[0]),
        ])
    };
    let view = showing(&root, &sent, tree("消す"), cx);
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    redraw(&root, cx);
    let begins = |cx: &mut VisualTestContext| {
        goes_down(&root, "a", false, cx);
        assert!(view.read_with(cx, |view, _| view.holding.is_some()));
        wait(&root, 500, cx);
        goes_down(&root, "a", true, cx);
    };
    let ends = |cx: &mut VisualTestContext| {
        assert!(view.read_with(cx, |view, _| view.holding.is_none()));
        wait(&root, 1000, cx);
        nothing(&sent);
    };
    begins(cx);
    goes_up(&root, "a", cx);
    ends(cx);
    begins(cx);
    goes_down(&root, "x", false, cx);
    ends(cx);
    begins(cx);
    root.update(cx, |root, cx| root.plugin_keys_let_go(cx));
    ends(cx);
    begins(cx);
    shows(&root, &view, &sent, tree("本当に消す"), cx);
    ends(cx);
    begins(cx);
    wait(&root, 300, cx);
    assert_eq!(event(&root, &sent, cx).0, "a");
}

/// 4rtofl/Gasho.GPUI#851 (5, 6): what is pressed in a popover may ask first: the popover stays under the question, and
/// closes once what it asked about was done.
#[gpui::test]
fn a_question_asked_from_a_popover_is_over_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[
        button("do", json!({"confirm": {"text": "しますか？"}})),
        popover("more", &[0], json!({})),
        row(&[1]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let opens = control(&view, "popover", "more", cx);
    click(&root, opens, cx);
    let act = control(&view, "button", "do", cx);
    click(&root, act, cx);
    assert!(asks(&root, cx));
    wait(&root, 500, cx);
    root.update(cx, |root, cx| root.plugin_button_yes(cx));
    redraw(&root, cx);
    assert_eq!(popovers(&view, cx), 1);
    assert_eq!(event(&root, &sent, cx).0, "do");
    assert_eq!(popovers(&view, cx), 0);
}

/// 4rtofl/Gasho.GPUI#851 (6, 7): the field to be typed in at once has the keys as the popover it is in opens; its form,
/// sent, closes that.
#[gpui::test]
fn a_form_in_a_popover_closes_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let submit = json!({"label": "送る", "action": "send", "style": "primary", "disabled": false});
    let form = json!({"children": [0], "submits": [submit], "trailing": [], "submitOn": "enter", "disabled": false,
        "busy": false, "reset": false});
    let tree = of(&[
        field("t", json!({"autofocus": true})),
        part("f", "form", form),
        popover("more", &[1], json!({})),
        row(&[2]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    assert!(!focused(&view, "t", cx));
    let opens = control(&view, "popover", "more", cx);
    click(&root, opens, cx);
    assert!(focused(&view, "t", cx));
    cx.simulate_input("abc");
    keys(&root, "enter", cx);
    assert_eq!(event(&root, &sent, cx), ("send".into(), values(&[("t", "abc")])));
    assert_eq!(popovers(&view, cx), 0);
}
