// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What opens in a view and closes again, and the keys that press its buttons, in a window (4rtofl/Gasho.GPUI#851's 5
//! and 6).

use gasho_gpui::ws;
use gpui::{Entity, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::super::Root;
use super::super::dialogs::Dialog;
use super::super::focus_ring::drawn;
use super::super::tab_stops::session_tests::redraw;
use super::PluginView;
use super::part_tests::{click, event, part, showing, shows, text};
use super::tests::{bubble_open, control, draws, kept_by, opened, part_runs, place, settings_of, window, written};
use super::typing_tests::{asks, button, fails, field, focus, focused, of, row, typed, values, wait, with};

pub(super) fn popover(key: &str, children: &[usize], more: Value) -> Value {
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

pub(super) fn dialog(key: &str, children: &[usize], actions: &[usize], more: Value) -> Value {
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

pub(super) fn shortcut(key: &str, hold: u32) -> Value {
    json!({"shortcut": {"key": key, "holdMs": hold}})
}

/// The keys `keys`, each pressed and let go.
pub(super) fn keys(root: &Entity<Root>, keys: &'static str, cx: &mut VisualTestContext) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        goes_up(root, key, cx);
    }
}

/// The keys go to the control `what` of the node `key`.
fn go_to(root: &Entity<Root>, view: &Entity<PluginView>, what: &str, key: &str, cx: &mut VisualTestContext) {
    let stop = format!("{what}-{}", kept_by(view, key, cx));
    cx.update(|window, cx| {
        let stop = view.read(cx).stops.get(stop, cx);
        window.focus(&stop, cx);
    });
    redraw(root, cx);
}

/// The keys go to what is around all of `view`.
pub(super) fn go_around(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    redraw(root, cx);
}

/// Whether the dialog of `view` has the keys.
pub(super) fn in_dialog(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| view.read(cx).dialog_focus.contains_focused(window, cx))
}

/// The key `key` goes down, and does not go up.
pub(super) fn goes_down(root: &Entity<Root>, key: &'static str, again: bool, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: again,
        prefer_character_input: false,
    });
    redraw(root, cx);
}

/// The key `key` is let go for good: it does not go down again at once, as one held down does under X11.
fn goes_up(root: &Entity<Root>, key: &'static str, cx: &mut VisualTestContext) {
    says_up(key, cx);
    wait(root, 30, cx);
}

/// The system says that the key `key` was let go.
fn says_up(key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
}

/// The popovers of `view` that are open.
pub(super) fn popovers(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> usize {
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

/// The rings drawn with `view`, and with what is over it.
fn rings(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) -> usize {
    let before = drawn::times();
    view.update(cx, |_, cx| cx.notify());
    redraw(root, cx);
    drawn::times() - before
}

/// What the pointer presses in a view, in a popover or in a dialog has no ring though a key was pressed before it; where
/// the keys go from there has one.
#[gpui::test]
fn what_the_pointer_presses_in_a_view_or_over_it_has_no_ring(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let holding = |over: Option<Value>| {
        let shown: &[usize] = if over.is_some() { &[2] } else { &[0, 1] };
        let mut nodes = vec![button("a", json!({})), button("b", json!({}))];
        nodes.extend(over);
        nodes.push(row(shown));
        of(&nodes)
    };
    let view = showing(&root, &sent, holding(None), cx);
    for (what, tree) in [
        ("view", holding(None)),
        (
            "popover",
            holding(Some(popover("more", &[0, 1], json!({"stayOpen": true})))),
        ),
        ("dialog", holding(Some(dialog("聞く", &[], &[0, 1], json!({}))))),
    ] {
        shows(&root, &view, &sent, tree.clone(), cx);
        if what == "popover" {
            let opens = control(&view, "popover", "more", cx);
            click(&root, opens, cx);
        }
        wait(&root, 500, cx);
        keys(&root, "tab", cx);
        go_to(&root, &view, "button", "b", cx);
        let by_key = at(&view, cx);
        assert!(rings(&root, &view, cx) > 0, "{what}: a key was pressed last");

        let b = control(&view, "button", "b", cx);
        click(&root, b, cx);
        assert_eq!(event(&root, &sent, cx).0, "b", "{what}");
        draws(&root, &sent().unwrap(), tree, cx);
        redraw(&root, cx);
        assert_eq!(at(&view, cx), by_key, "{what}: it has the focus still");
        assert_eq!(rings(&root, &view, cx), 0, "{what}: pressed by the pointer");

        keys(&root, "shift-tab", cx);
        assert!(rings(&root, &view, cx) > 0, "{what}: a key again");
    }
}

/// What the pointer picks in a list that a key opened leaves no ring on what the list is of.
#[gpui::test]
fn what_the_pointer_picks_in_a_list_leaves_no_ring(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let select = json!({"name": "s", "label": "色", "options": [{"value": "赤", "label": "赤", "disabled": false}],
        "value": "", "disabled": false, "onChange": "color"});
    let tree = of(&[
        menu("m", &[item("one", json!({}))]),
        part("s", "select", select),
        row(&[0, 1]),
    ]);
    let view = showing(&root, &sent, tree.clone(), cx);
    for (what, key, action) in [("menu", "m", "one"), ("select", "s", "color")] {
        go_to(&root, &view, what, key, cx);
        keys(&root, "down", cx);
        assert!(rings(&root, &view, cx) > 0, "{what}: a key opened it");
        let choice = cx.debug_bounds("choice-0").expect("the list is drawn");
        click(&root, choice, cx);
        assert_eq!(event(&root, &sent, cx).0, action);
        draws(&root, &sent().unwrap(), tree.clone(), cx);
        redraw(&root, cx);
        assert!(at(&view, cx).starts_with(what), "{what} has the focus still");
        assert_eq!(rings(&root, &view, cx), 0, "{what}: picked by the pointer");
    }
}

/// 4rtofl/Gasho.Epic#1260: a dialog that comes over the Viewer says its tooltips, unlike what is under the Viewer.
#[test]
fn a_dialog_over_the_viewer_says_its_tooltips() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let view = opened(&root, "q", cx);
    let wire = sent().unwrap();
    root.update(cx, |root, cx| {
        // Too large to be read, which no gasho-hub is asked for.
        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
    });
    redraw(&root, cx);
    draws(&root, &wire, with_dialog("聞く", json!({"onClose": "close"})), cx);
    place(&root, &view, cx);
    place(&root, &view, cx);
    assert!(cx.debug_bounds("file-viewer").is_some() && seen.drew("聞く"));
    let close = control(&view, "close", "聞く", cx);
    cx.simulate_mouse_move(close.center(), None, Modifiers::none());
    wait(&root, 600, cx);
    assert!(seen.drew("閉じる（Esc）"));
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
    // X11 says of no key that it is held down (`is_held`): it comes again without having been let go.
    let begins = |cx: &mut VisualTestContext| {
        goes_up(&root, "a", cx);
        goes_down(&root, "a", false, cx);
        assert!(view.read_with(cx, |view, _| view.holding.is_some()));
        for held in [true, false] {
            wait(&root, 250, cx);
            goes_down(&root, "a", held, cx);
        }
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

/// 4rtofl/Gasho.GPUI#851 (5, 6): a key that comes again before it is let go is held down, also where the system does not
/// say so (X11): it presses its button once, and Enter and Esc held down do nothing more in a dialog or a picker.
#[gpui::test]
fn a_key_that_comes_again_is_held_down(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || of(&[button("a", shortcut("a", 0)), row(&[0])]);
    let view = showing(&root, &sent, tree(), cx);
    go_around(&root, &view, cx);
    let goes = |key: &'static str, cx: &mut VisualTestContext| goes_down(&root, key, false, cx);
    let pressed = |shown: Value, cx: &mut VisualTestContext| {
        let (action, _) = event(&root, &sent, cx);
        draws(&root, &sent().unwrap(), shown, cx);
        redraw(&root, cx);
        action
    };
    goes("a", cx);
    assert_eq!(pressed(tree(), cx), "a");
    goes("a", cx);
    nothing(&sent);
    goes_up(&root, "a", cx);
    goes("a", cx);
    assert_eq!(pressed(tree(), cx), "a");
    // Let go in another window.
    root.update(cx, |root, cx| root.plugin_keys_let_go(cx));
    goes("a", cx);
    assert_eq!(pressed(tree(), cx), "a");

    let asks = || with_dialog("聞く", json!({"onClose": "close"}));
    shows(&root, &view, &sent, asks(), cx);
    wait(&root, 500, cx);
    goes("escape", cx);
    assert_eq!(pressed(asks(), cx), "close");
    goes("escape", cx);
    nothing(&sent);
    // Held since before the button had the keys.
    goes("enter", cx);
    go_to(&root, &view, "button", "do", cx);
    goes("enter", cx);
    nothing(&sent);
    goes_up(&root, "enter", cx);
    goes("enter", cx);
    assert_eq!(pressed(asks(), cx), "do");

    goes_up(&root, "enter", cx);
    let several = picker(&[option("x", json!({}))], json!({"multiple": true}));
    shows(&root, &view, &sent, of(&[several, row(&[0])]), cx);
    let opens = control(&view, "picker", "p", cx);
    click(&root, opens, cx);
    let checked = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            let pick = view.kept.pick.borrow();
            pick.as_ref().unwrap().picking.is_checked("x")
        })
    };
    goes("enter", cx);
    assert!(checked(cx));
    goes("enter", cx);
    assert!(checked(cx), "once");
    goes_up(&root, "enter", cx);
    goes("enter", cx);
    assert!(!checked(cx));
}

/// 4rtofl/Gasho.GPUI#851 (5): X11 says of a key held down, over and over, that it was let go and went down again. gpui
/// drops what it reads together of that; what comes apart lets no key go.
#[gpui::test]
fn a_key_let_go_for_a_moment_is_held_down(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |hold: u32| of(&[button("a", shortcut("a", hold)), row(&[0])]);
    let view = showing(&root, &sent, tree(800), cx);
    go_around(&root, &view, cx);
    let holding = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.holding.is_some());
    let again = |cx: &mut VisualTestContext| {
        says_up("a", cx);
        wait(&root, 10, cx);
        goes_down(&root, "a", false, cx);
    };
    goes_down(&root, "a", false, cx);
    for _ in 0..4 {
        wait(&root, 180, cx);
        again(cx);
        assert!(holding(cx));
    }
    nothing(&sent);
    wait(&root, 60, cx);
    assert_eq!(event(&root, &sent, cx).0, "a");
    draws(&root, &sent().unwrap(), tree(800), cx);
    redraw(&root, cx);
    again(cx);
    assert!(!holding(cx), "once");
    goes_up(&root, "a", cx);

    // Let go just before its time, and said to be so just after.
    goes_down(&root, "a", false, cx);
    wait(&root, 780, cx);
    says_up("a", cx);
    wait(&root, 25, cx);
    nothing(&sent);
    wait(&root, 1000, cx);
    assert!(!holding(cx));
    nothing(&sent);

    // Another key is let go meanwhile.
    goes_down(&root, "a", false, cx);
    says_up("a", cx);
    goes_up(&root, "x", cx);
    assert!(!holding(cx));

    shows(&root, &view, &sent, tree(0), cx);
    goes_down(&root, "a", false, cx);
    assert_eq!(event(&root, &sent, cx).0, "a");
    draws(&root, &sent().unwrap(), tree(0), cx);
    redraw(&root, cx);
    again(cx);
    nothing(&sent);
}

/// 4rtofl/Gasho.GPUI#851 (6): the buttons under the list of a picker are pressed by Enter once they have the keys.
#[gpui::test]
fn enter_presses_the_buttons_of_a_picker(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let options = [option("a", json!({})), option("b", json!({}))];
    let tree = of(&[picker(&options, json!({"multiple": true})), row(&[0])]);
    let view = showing(&root, &sent, tree, cx);
    let opens = control(&view, "picker", "p", cx);
    for (button, told) in [("leave", None), ("apply", Some(json!({"tag": "texts", "val": ["a"]})))] {
        click(&root, opens, cx);
        keys(&root, "enter", cx);
        go_to(&root, &view, button, "p", cx);
        keys(&root, "down enter", cx);
        assert!(!picking(&view, cx), "{button}");
        match told {
            Some(told) => assert_eq!(event(&root, &sent, cx), ("pick".into(), told)),
            None => nothing(&sent),
        }
    }
}

/// What draws a view goes away, or is there again.
type Goes = dyn Fn(&Entity<Root>, bool, &mut VisualTestContext);

/// 4rtofl/Gasho.GPUI#851 (6): a dialog that nothing could close is not over the app: while the part that draws its view
/// does not run, and while the connection to gasho-hub is lost. It is again once the part draws the view with it.
#[test]
fn a_dialog_gives_way_while_nothing_could_close_it() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = || with_dialog("聞く", json!({"onClose": "close"}));
    let view = showing(&root, &sent, tree(), cx);
    let over = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        root.read_with(cx, |root, _| root.keys_owned())
    };
    let connected = |root: &Entity<Root>, on: bool, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            let event = if on {
                ws::Event::Connected
            } else {
                ws::Event::Reconnecting { error: String::new() }
            };
            root.ws_event(event, cx);
        });
        cx.run_until_parked();
    };
    let goes: [&Goes; 2] = [&part_runs, &connected];
    for go in goes {
        assert!(over(cx) && in_dialog(&view, cx));
        go(&root, false, cx);
        assert!(!over(cx) && !in_dialog(&view, cx));
        while sent().is_some() {}
        go(&root, true, cx);
        assert!(!over(cx), "not before its part draws it");
        let wire = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.render");
        seen.clear();
        draws(&root, &wire.expect("it is asked for again"), tree(), cx);
        assert!(over(cx) && seen.drew("聞く"));
    }
    wait(&root, 500, cx);
    keys(&root, "escape", cx);
    assert_eq!(event(&root, &sent, cx).0, "close");
}

/// 4rtofl/Gasho.GPUI#851 (6): a dialog that comes while the command palette is open does not take the keys from it: it
/// has them once that closes, and takes nothing in its first half second then. So it does where it was there before.
#[gpui::test]
fn a_dialog_has_the_keys_once_the_palette_closes(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, of(&[text("t", "まだ"), row(&[0])]), cx);
    let palette = |cx: &mut VisualTestContext| {
        root.update_in(cx, |root, window, cx| root.toggle_palette(window, cx));
        redraw(&root, cx);
    };
    palette(cx);
    shows(
        &root,
        &view,
        &sent,
        with_dialog("聞く", json!({"onClose": "close"})),
        cx,
    );
    assert!(!in_dialog(&view, cx));
    cx.simulate_input("x");
    assert_eq!(typed(&view, "t", cx), "");
    wait(&root, 500, cx);
    palette(cx);
    redraw(&root, cx);
    assert!(focused(&view, "t", cx));
    keys(&root, "escape", cx);
    assert_eq!(sent(), None, "too early");

    palette(cx);
    assert!(!in_dialog(&view, cx));
    palette(cx);
    redraw(&root, cx);
    assert!(in_dialog(&view, cx));
    wait(&root, 500, cx);
    keys(&root, "escape", cx);
    assert_eq!(event(&root, &sent, cx).0, "close");
}

/// 4rtofl/Gasho.GPUI#851 (6): neither a question of the agent's behind a dialog, nor a field that appears in another view,
/// takes the keys from it; the question has them once the dialog closes.
#[gpui::test]
fn nothing_behind_a_dialog_takes_the_keys(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    // It has nothing to type in.
    let tree = of(&[button("do", json!({})), dialog("聞く", &[], &[0], json!({})), row(&[1])]);
    let view = showing(&root, &sent, tree, cx);
    assert!(in_dialog(&view, cx));
    let other = opened(&root, "q", cx);
    let fields = of(&[field("t", json!({"autofocus": true})), row(&[0])]);
    draws(&root, &sent().unwrap(), fields, cx);
    place(&root, &other, cx);
    place(&root, &other, cx);
    assert!(in_dialog(&view, cx));

    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[0];
        session.status = serde_json::from_value(json!("waiting")).unwrap();
        session.permission_requests = serde_json::from_value(json!([{"id": "p1", "toolName": "AskUserQuestion",
            "input": "{}", "questions": [{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]}]))
        .unwrap();
        // On the pages of its turns, the question is over the message box.
        let transcript = &mut root.detail_mut().unwrap().transcript;
        transcript.turns = serde_json::from_value(json!([{"index": 0, "uuid": "u1", "prompt": "こんにちは"}])).unwrap();
        root.sync_forms(cx);
        cx.notify();
    });
    redraw(&root, cx);
    redraw(&root, cx);
    let first = root.read_with(cx, |root, _| {
        assert!(root.card_keyed("p1"));
        let question = root.form("p1").unwrap().question.as_ref().unwrap();
        question.choice(0, 0).handle.clone()
    });
    let answers = |cx: &mut VisualTestContext| cx.update(|window, _| first.is_focused(window));
    assert!(in_dialog(&view, cx) && !answers(cx));
    shows(&root, &view, &sent, of(&[text("t", "済み"), row(&[0])]), cx);
    redraw(&root, cx);
    assert!(answers(cx));
}

/// 4rtofl/Gasho.GPUI#851 (3, 5): what a split does not show for want of room is not there: neither for the keys, nor for
/// the field to be typed in at once.
#[gpui::test]
fn what_a_split_does_not_show_is_not_there(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    // Wider than the window.
    let split = |narrow: &str| {
        let split = json!({"main": 0, "side": 3, "sideFirst": false, "sideWidth": 100, "mainWidth": 2000,
            "narrow": narrow});
        of(&[
            button("main", shortcut("a", 0)),
            button("side", shortcut("a", 0)),
            field("t", json!({"autofocus": true})),
            row(&[1, 2]),
            part("s", "split", split),
        ])
    };
    let view = showing(&root, &sent, split("main-only"), cx);
    assert!(!focused(&view, "t", cx));
    for (shown, next) in [("main", "side-only"), ("side", "side-below")] {
        go_around(&root, &view, cx);
        keys(&root, "a", cx);
        assert_eq!(event(&root, &sent, cx).0, shown);
        draws(&root, &sent().unwrap(), split(next), cx);
        redraw(&root, cx);
    }
    // Both are there, one under the other.
    go_around(&root, &view, cx);
    keys(&root, "a", cx);
    nothing(&sent);
}

/// 4rtofl/Gasho.GPUI#851 (6, 7, 9): a field and a select in a card that has a menu are pressed alone.
#[gpui::test]
fn a_field_and_a_select_in_a_card_are_pressed_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let select = json!({"name": "s", "label": "色", "options": [{"value": "赤", "label": "赤", "disabled": false},
        {"value": "青", "label": "青", "disabled": false}], "value": "赤", "disabled": false, "onChange": "color"});
    let card = json!({"tone": "neutral", "menu": 0, "selected": false, "children": [1, 2]});
    let tree = of(&[
        menu("m", &[item("one", json!({}))]),
        field("t", json!({})),
        part("s", "select", select),
        part("card", "card", card),
        row(&[3]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    let open = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.kept.open.borrow().is_some());
    let at = control(&view, "field", "t", cx);
    click(&root, at, cx);
    assert!(focused(&view, "t", cx) && !open(cx));
    let at = control(&view, "select", "s", cx);
    click(&root, at, cx);
    assert!(open(cx));
    keys(&root, "down enter", cx);
    let (action, value) = event(&root, &sent, cx);
    assert_eq!((action.as_str(), value), ("color", json!({"tag": "text", "val": "青"})));
}

/// The detail of the plugin p, open with a view of its settings that shows `shown`.
fn in_detail(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let view = settings_of(root, "p", cx);
    draws(root, &sent().unwrap(), shown, cx);
    root.update(cx, |root, cx| root.open_dialog(Dialog::PluginDetail("p".into()), cx));
    redraw(root, cx);
    redraw(root, cx);
    view
}

fn detail_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, _| {
        matches!(root.live_mut().unwrap().dialog, Some(Dialog::PluginDetail(_)))
    })
}

/// 4rtofl/Gasho.GPUI#851 (6): what opens in the view of a plugin's settings, which is in the plugin's detail, closes alone:
/// on a press beside it, and on Esc, which closes the detail only after that. Tab goes round in it.
#[gpui::test]
fn what_opens_in_the_settings_closes_before_the_detail(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || {
        of(&[
            button("do", json!({})),
            button("undo", json!({})),
            popover("more", &[0, 1], json!({})),
            picker(&[option("a", json!({})), option("b", json!({}))], json!({})),
            button("other", json!({})),
            row(&[4, 2, 3]),
        ])
    };
    let view = in_detail(&root, &sent, tree(), cx);
    let open = |cx: &mut VisualTestContext| popovers(&view, cx) == 1 || picking(&view, cx);
    for (what, key) in [("popover", "more"), ("picker", "p")] {
        let opens = control(&view, what, key, cx);
        click(&root, opens, cx);
        assert!(open(cx), "{what}");
        let other = control(&view, "button", "other", cx);
        click(&root, other, cx);
        assert!(!open(cx) && detail_open(&root, cx), "a press beside {what}");
        assert_eq!(event(&root, &sent, cx).0, "other");
        draws(&root, &sent().unwrap(), tree(), cx);
        redraw(&root, cx);

        click(&root, opens, cx);
        assert!(open(cx));
        for _ in 0..3 {
            keys(&root, "tab", cx);
            let inside = cx.update(|window, cx| view.read(cx).window_in_focus(window, cx).is_some());
            assert!(inside, "Tab stays in {what}");
        }
        keys(&root, "escape", cx);
        assert!(!open(cx) && detail_open(&root, cx), "Esc in {what}");
    }
    keys(&root, "escape", cx);
    assert!(!detail_open(&root, cx));
}

/// 4rtofl/Gasho.GPUI#851 (6): the dialog of the view of a plugin's settings is over the plugin's detail and has the keys;
/// the detail stays as it closes, and has them again.
#[test]
fn a_dialog_of_the_settings_is_over_the_detail() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = with_dialog("聞く", json!({"onClose": "close"}));
    let view = in_detail(&root, &sent, tree.clone(), cx);
    assert!(seen.drew("聞く"));
    assert!(focused(&view, "t", cx));
    wait(&root, 500, cx);
    let act = control(&view, "button", "do", cx);
    click(&root, act, cx);
    assert_eq!(event(&root, &sent, cx).0, "do");
    draws(&root, &sent().unwrap(), tree, cx);
    redraw(&root, cx);

    keys(&root, "escape", cx);
    assert_eq!(event(&root, &sent, cx).0, "close");
    assert!(detail_open(&root, cx));
    draws(&root, &sent().unwrap(), of(&[text("t", "済み"), row(&[0])]), cx);
    redraw(&root, cx);
    assert!(!in_dialog(&view, cx) && detail_open(&root, cx));
    keys(&root, "escape", cx);
    assert!(!detail_open(&root, cx));
}

/// 4rtofl/Gasho.GPUI#851 (5): while the detail of a plugin is open, the keys press the buttons of its settings alone, also
/// where a view behind it has the same key.
#[gpui::test]
fn the_keys_press_the_buttons_of_the_settings_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let behind = opened(&root, "q", cx);
    let keyed = [
        button("a-behind", shortcut("a", 0)),
        button("b-behind", shortcut("b", 0)),
        row(&[0, 1]),
    ];
    draws(&root, &sent().unwrap(), of(&keyed), cx);
    let tree = || {
        of(&[
            button("a", shortcut("a", 0)),
            button("h", shortcut("h", 300)),
            row(&[0, 1]),
        ])
    };
    let view = in_detail(&root, &sent, tree(), cx);
    go_around(&root, &view, cx);
    // Its room is kept until the screen is drawn again, as a key comes.
    let with_behind = |cx: &mut VisualTestContext| place(&root, &behind, cx);
    with_behind(cx);
    keys(&root, "b", cx);
    assert_eq!(sent(), None);
    with_behind(cx);
    keys(&root, "a", cx);
    assert_eq!(event(&root, &sent, cx).0, "a");
    draws(&root, &sent().unwrap(), tree(), cx);
    redraw(&root, cx);
    goes_down(&root, "h", false, cx);
    assert_eq!(sent(), None);
    wait(&root, 300, cx);
    assert_eq!(event(&root, &sent, cx).0, "h");
}
