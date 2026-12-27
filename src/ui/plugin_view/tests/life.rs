// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How a view goes on while it shows (4rtofl/Gasho.GPUI#861, 5 to 8): as what it is for changes, as its session goes on
//! under another id, while its working server is away, and with nothing in it.

use gasho_gpui::state::result_lost;
use gpui::{KeyUpEvent, Keystroke};

use super::super::super::trail::Way;
use super::super::part_tests::{self, part};
use super::super::typing_tests::{self, of, row, wait};
use super::pages::{go, kanban, page, render, two_machines, view_of, with};
use super::panels::{on_session, on_tab, placed, plugin_at, route, screen};
use super::told::draws_2_2;
use super::*;

/// The next event sent, past the rest.
pub(super) fn event(sent: &impl Fn() -> Option<Value>) -> Value {
    loop {
        let wire = sent().expect("an event is sent");
        if wire["type"] == "plugin.view.event" {
            return wire;
        }
    }
}

/// Everything sent that is not told yet: no render, no event and no view closed among them.
pub(super) fn quiet(sent: &impl Fn() -> Option<Value>) {
    while let Some(wire) = sent() {
        let kind = wire["type"].as_str().unwrap_or_default();
        assert!(!kind.starts_with("plugin.view."), "{wire}");
    }
}

pub(super) fn open_panel(root: &Entity<Root>, n: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.open_panel(
            super::super::super::SidePanel::Plugin(plugin_at("panel", &[("n", n)])),
            cx,
        );
    });
    redraw(root, cx);
}

/// logs, whose page its daemon part draws, on the working servers as `machines` says; m1 as `on_m1` has it.
fn logs(machines: &str, on_m1: Value) -> Value {
    json!({"id": "logs", "enabled": true, "daemon": {"m1": on_m1, "m2": {"state": "running", "wasm": true}},
        "manifest": {"id": "logs", "name": "ログ", "version": "1.0.0", "api": "1.21", "wasm": {"api": "2.2",
            "daemon": "daemon.wasm", "contributes": {"page": [{"id": "all", "label": "ログ", "machines": machines}]}}}})
}

/// 4rtofl/Gasho.GPUI#861 (5): a page is the same view with other params, scrolled as it was, also as it is gone back to.
/// One of the first parts, which is told of them as it is made alone, is another.
#[gpui::test]
fn a_page_with_other_params_is_the_same_view(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, page("kanban", "board", &[("n", "1")]), cx);
    let first = render(&sent);
    draws_2_2(&root, &first, cx);
    let view = view_of(&root, &first, cx);
    let scroll = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.scroll.clone());
    let before = scroll(cx);
    before.set_offset(point(px(0.), px(-30.)));

    go(&root, page("kanban", "board", &[("n", "2")]), cx);
    let second = sent().unwrap();
    assert_eq!(
        (&second["type"], &second["instance"]),
        (&json!("plugin.view.render"), &first["instance"])
    );
    assert_eq!(second["view"]["params"], json!({"n": "2"}));
    assert_eq!(scroll(cx).offset(), before.offset());
    assert!(
        view.read_with(cx, |view, _| view.tree.is_some()),
        "the tree before stays until then"
    );
    draws_2_2(&root, &second, cx);
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    redraw(&root, cx);
    let back = sent().unwrap();
    assert_eq!(
        (&back["type"], &back["instance"]),
        (&json!("plugin.view.render"), &first["instance"])
    );
    assert_eq!(back["view"]["params"], json!({"n": "1"}));

    draws(&root, &back, tree("はじめの組", &[]), cx);
    go(&root, page("kanban", "board", &[("n", "3")]), cx);
    assert_ne!(render(&sent)["instance"], first["instance"]);
}

/// 4rtofl/Gasho.GPUI#861 (5): so are the panel beside a session, and a plugin's screen of a worktree.
#[gpui::test]
fn a_panel_and_a_worktree_s_screen_with_other_params_are_the_same_views(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    open_panel(&root, "1", cx);
    let first = render(&sent);
    draws_2_2(&root, &first, cx);
    open_panel(&root, "2", cx);
    let second = sent().unwrap();
    assert_eq!(
        (&second["type"], &second["instance"]),
        (&json!("plugin.view.render"), &first["instance"])
    );
    assert_eq!(second["view"]["params"], json!({"n": "2"}));

    go(&root, on_tab("m1", "/repo", plugin_at("ci", &[("n", "1")])), cx);
    let first = render(&sent);
    draws_2_2(&root, &first, cx);
    go(&root, on_tab("m1", "/repo", plugin_at("ci", &[("n", "2")])), cx);
    let second = sent().unwrap();
    assert_eq!(
        (&second["type"], &second["instance"]),
        (&json!("plugin.view.render"), &first["instance"])
    );
    // Another worktree's is another.
    go(&root, on_tab("m1", "/other", plugin_at("ci", &[("n", "2")])), cx);
    assert_ne!(render(&sent)["instance"], first["instance"]);
}

/// 4rtofl/Gasho.GPUI#861 (6): the panel goes on as its session does under the id /clear gave it, with what is typed in it;
/// beside another session it is another view.
#[gpui::test]
fn the_panel_goes_on_as_its_session_is_cleared(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    open_panel(&root, "1", cx);
    let first = render(&sent);
    let shown = json!({"type": "plugin.view.tree", "requestId": first["requestId"], "revision": 2,
        "tree": tree("画面", &[field("note"), button("押す", "go")])});
    says(&root, shown.clone(), cx);
    redraw(&root, cx);
    let view = view_of(&root, &first, cx);
    let input = view.read_with(cx, |view, _| view.fields()[0].clone());
    cx.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
    cx.simulate_input("書きかけ");
    // What this device keeps of it goes with it too.
    let owner = view.read_with(cx, |view, _| view.owner());
    root.update(cx, |root, _| {
        root.live_mut().unwrap().machines.server = Some(serde_json::from_value(json!({"wasmApi": "2.2"})).unwrap());
        root.plugin_on_device().write_draft(&owner, "body", "下書き");
    });

    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[0];
        session.session_id = "s9".into();
        session.previous_session_ids = vec!["s1".into()];
        root.follow_cleared(cx);
    });
    redraw(&root, cx);
    assert_eq!(route(&root, cx), on_session("m1", "s9"));
    let again = loop {
        let wire = sent().expect("it is asked for again");
        assert_ne!(wire["type"], "plugin.view.close", "{wire}");
        if wire["type"] == "plugin.view.render" {
            break wire;
        }
    };
    assert_eq!(again["instance"], first["instance"]);
    assert_eq!(again["view"]["sessionId"], "s9");
    assert_eq!(again["view"]["drafts"], json!(["body"]));
    let now = view.read_with(cx, |view, _| view.owner());
    assert_ne!(now, owner);
    let kept = root.update(cx, |root, _| root.plugin_on_device().draft(&now, "body"));
    assert_eq!(kept.as_deref(), Some("下書き"));
    let mut answer = shown;
    answer["requestId"] = again["requestId"].clone();
    says(&root, answer, cx);
    let (same, text) = view.read_with(cx, |view, cx| {
        let now = view.fields()[0].clone();
        (now == input, now.read(cx).text().to_owned())
    });
    assert!(same);
    assert_eq!(text, "書きかけ");
    redraw(&root, cx);
    let button = control(&view, "button", "go", cx).center();
    cx.simulate_click(button, Modifiers::none());
    let pressed = event(&sent);
    assert_eq!(
        (&pressed["instance"], &pressed["sessionId"]),
        (&first["instance"], &json!("s9"))
    );

    go(&root, on_session("m1", "s2"), cx);
    open_panel(&root, "1", cx);
    assert_ne!(render(&sent)["instance"], first["instance"]);
}

/// 4rtofl/Gasho.GPUI#853 (9): as /clear gives its session another id, the panel is drawn again for that alone, never for
/// the one that is gone, and stays scrolled as it was.
#[gpui::test]
fn the_panel_is_not_drawn_for_the_id_its_session_had(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    open_panel(&root, "1", cx);
    let first = render(&sent);
    let rows: Vec<Value> = (0..80).map(|n| button("押す", &format!("go-{n}"))).collect();
    let mut shown = json!({"type": "plugin.view.tree", "requestId": first["requestId"], "revision": 2,
        "tree": tree("画面", &rows)});
    says(&root, shown.clone(), cx);
    redraw(&root, cx);
    let view = view_of(&root, &first, cx);
    let scroll = view.read_with(cx, |view, _| view.scroll.clone());
    scroll.set_offset(point(px(0.), px(-300.)));
    redraw(&root, cx);
    assert_eq!(scroll.offset().y, px(-300.), "it scrolls");

    // As the message of gasho-hub that tells of it is taken.
    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[0];
        session.session_id = "s9".into();
        session.previous_session_ids = vec!["s1".into()];
        root.follow_cleared(cx);
        root.plugin_views_changed(cx);
    });
    redraw(&root, cx);
    let again = render(&sent);
    assert_eq!(
        (&again["instance"], &again["view"]["sessionId"]),
        (&first["instance"], &json!("s9"))
    );
    shown["requestId"] = again["requestId"].clone();
    says(&root, shown, cx);
    redraw(&root, cx);
    quiet(&sent);
    assert_eq!(view.read_with(cx, |view, _| view.scroll.offset().y), px(-300.));
}

/// 4rtofl/Gasho.GPUI#861 (7): while the working server is away, the last tree and what was typed stay, marked offline, and
/// nothing is pressed; then the view goes on, and what the person changed meanwhile is told.
#[test]
fn a_view_stays_while_its_working_server_is_away() {
    let (written, mut app) = written();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    says(&root, json!({"type": "plugins", "plugins": [placed("p", on_m1())]}), cx);
    redraw(&root, cx);
    open_panel(&root, "1", cx);
    let first = render(&sent);
    let shown = |text: &str, wire: &Value| {
        json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 2,
            "tree": tree(text, &[field("note"), button("押す", "go")])})
    };
    says(&root, shown("前の木", &first), cx);
    redraw(&root, cx);
    let view = view_of(&root, &first, cx);

    written.clear();
    let plugins = |state: &str| json!({"type": "plugins", "plugins": [placed("p", json!({"m1": {"state": state}}))]});
    says(&root, plugins("offline"), cx);
    redraw(&root, cx);
    assert!(written.drew("working server がオフラインです。つながると、続きから使えます。"));
    let kept = view.read_with(cx, |view, _| format!("{:?}", view.tree));
    assert!(kept.contains("前の木"), "{kept}");
    let input = view.read_with(cx, |view, _| view.fields()[0].clone());
    cx.update(|window, cx| window.focus(&input.read(cx).focus_handle(cx), cx));
    cx.simulate_input("書きかけ");
    cx.simulate_keystrokes("tab");
    let button = control(&view, "button", "go", cx).center();
    cx.simulate_click(button, Modifiers::none());
    says(&root, plugins("old"), cx);
    says(&root, plugins("stopped"), cx);
    redraw(&root, cx);
    quiet(&sent);

    says(&root, json!({"type": "plugins", "plugins": [placed("p", on_m1())]}), cx);
    let again = sent().unwrap();
    assert_eq!(
        (&again["type"], &again["instance"]),
        (&json!("plugin.view.render"), &first["instance"])
    );
    quiet(&sent);
    written.clear();
    says(&root, shown("新しい木", &again), cx);
    redraw(&root, cx);
    assert!(
        written.drew("新しい木") && !written.drew("working server がオフラインです。つながると、続きから使えます。")
    );
    assert_eq!(input.read_with(cx, |input, _| input.text().to_owned()), "書きかけ");
    let told = event(&sent);
    assert_eq!(told["event"]["action"], "typed");
    assert_eq!(told["event"]["value"]["val"], "書きかけ");
}

/// 4rtofl/Gasho.GPUI#853 (6): over the tree left while its part does not run, the view says why: the working server is
/// away, or is there and starts it, or has a gasho-daemon too old for it.
#[test]
fn a_view_says_why_its_part_does_not_run() {
    let (written, mut app) = written();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    says(&root, json!({"type": "plugins", "plugins": [placed("p", on_m1())]}), cx);
    redraw(&root, cx);
    open_panel(&root, "1", cx);
    draws_2_2(&root, &render(&sent), cx);
    redraw(&root, cx);
    let offline = "working server がオフラインです。つながると、続きから使えます。";
    let starting = "起動しています…";
    let old = "この working server の gasho-daemon は古いので、このプラグインを動かせません。gasho-daemon を更新してください。";
    for (state, connected, api, said) in [
        // As it connects again: told of by no gasho-daemon yet, then started.
        ("offline", false, None, offline),
        ("old", true, None, starting),
        ("offline", false, None, offline),
        ("stopped", true, Some("1.31"), starting),
        // Updated to a version for a newer gasho-daemon.
        ("old", true, Some("1.31"), old),
        ("stopped", true, Some("1.31"), starting),
    ] {
        written.clear();
        root.update(cx, |root, cx| {
            let machines = &mut root.live_mut().unwrap().machines;
            machines.list[0].connected = connected;
            machines.list[0].plugin_api = api.map(str::to_owned);
            machines.plugins = serde_json::from_value(json!([placed("p", json!({"m1": {"state": state}}))])).unwrap();
            root.plugin_views_changed(cx);
        });
        redraw(&root, cx);
        for text in [offline, starting, old] {
            assert_eq!(
                written.drew(text),
                text == said,
                "{state}, {connected}, {api:?}: {text}"
            );
        }
    }
    quiet(&sent);
}

/// 4rtofl/Gasho.GPUI#861 (7): the keys of the buttons of a page, and its dialog, work as those of the bubble do; the
/// dialog, which nothing could close, and the keys give way while the working server is away.
#[test]
fn the_dialog_of_a_page_gives_way_while_its_working_server_is_away() {
    let (written, mut app) = written();
    let on = || json!({"state": "running", "wasm": true});
    let (root, cx, sent) = with(&mut app, json!([logs("pick", on())]));
    two_machines(&root, cx);
    let has = |on_m1: Value, cx: &mut VisualTestContext| {
        says(&root, json!({"type": "plugins", "plugins": [logs("pick", on_m1)]}), cx);
        redraw(&root, cx);
        redraw(&root, cx);
    };
    has(on(), cx);
    let key = |key: &str| typing_tests::button(key, json!({"shortcut": {"key": key, "holdMs": 0}}));
    let plain = of(&[key("a"), key("d"), row(&[0, 1])]);
    let dialog = json!({"title": "聞く", "wide": false, "children": [], "actions": [1], "onClose": "close"});
    let asks = of(&[key("a"), key("d"), part("ask", "dialog", dialog), row(&[0, 2])]);
    let owned = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.keys_owned(cx));

    // Let go too: one that comes again without that is held down, on Linux.
    let press = |key: &'static str, cx: &mut VisualTestContext| {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).unwrap();
        cx.simulate_event(KeyUpEvent { keystroke });
    };

    go(&root, page("logs", "all", &[]), cx);
    draws(&root, &render(&sent), plain, cx);
    redraw(&root, cx);
    press("a", cx);
    assert_eq!(part_tests::event(&root, &sent, cx).0, "a");
    draws(&root, &render(&sent), asks.clone(), cx);
    redraw(&root, cx);
    wait(&root, 500, cx);
    assert!(written.drew("聞く") && owned(cx));
    press("a", cx);
    quiet(&sent);
    press("d", cx);
    assert_eq!(part_tests::event(&root, &sent, cx).0, "d");
    draws(&root, &render(&sent), asks.clone(), cx);
    redraw(&root, cx);

    written.clear();
    has(json!({"state": "offline"}), cx);
    assert!(!written.drew("聞く") && !owned(cx));
    press("a", cx);
    press("d", cx);
    quiet(&sent);
    has(on(), cx);
    draws(&root, &render(&sent), asks, cx);
    redraw(&root, cx);
    assert!(written.drew("聞く") && owned(cx));
    go(&root, on_session("m1", "s1"), cx);
    assert!(!owned(cx), "it goes with its view");
}

/// 4rtofl/Gasho.GPUI#861 (7): the list of a picker does not show while the working server is away; what was looked for in
/// it is looked for again once it is back.
#[gpui::test]
fn what_is_looked_for_in_a_picker_is_again_once_the_part_is_back(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let has = |on_m1: Value, cx: &mut VisualTestContext| {
        says(&root, json!({"type": "plugins", "plugins": [placed("p", on_m1)]}), cx);
        redraw(&root, cx);
    };
    has(on_m1(), cx);
    let option = json!({"value": "x", "label": "x", "checked": false, "disabled": false});
    let picker = json!({"label": "選ぶもの", "style": "secondary", "disabled": false, "options": [option],
        "multiple": false, "onPick": "pick", "onSearch": "search", "busy": false, "more": false});
    let shown = of(&[part("p", "picker", picker), row(&[0])]);
    open_panel(&root, "1", cx);
    let first = render(&sent);
    draws(&root, &first, shown.clone(), cx);
    redraw(&root, cx);
    let view = view_of(&root, &first, cx);
    let opens = control(&view, "picker", "p", cx);
    part_tests::click(&root, opens, cx);
    cx.simulate_input("x");
    wait(&root, 250, cx);
    assert_eq!(event(&sent)["event"]["action"], "search");

    has(json!({"m1": {"state": "offline"}}), cx);
    part_tests::click(&root, opens, cx);
    quiet(&sent);
    has(on_m1(), cx);
    draws(&root, &render(&sent), shown, cx);
    redraw(&root, cx);
    let again = event(&sent);
    assert_eq!(again["event"]["value"], json!({"tag": "text", "val": "x"}));
}

/// 4rtofl/Gasho.GPUI#861 (12): a select or a box that tells its part of a change is not picked while the working server is
/// away, for nothing to be done long after; one that tells nothing is, and is sent with its form once it is back.
#[gpui::test]
fn what_tells_of_a_change_is_not_picked_while_the_working_server_is_away(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let has = |on_m1: Value, cx: &mut VisualTestContext| {
        says(&root, json!({"type": "plugins", "plugins": [placed("p", on_m1)]}), cx);
        redraw(&root, cx);
    };
    has(on_m1(), cx);
    let select = |name: &str, more: Value| {
        let options = ["x", "y"].map(|value| json!({"value": value, "label": value, "disabled": false}));
        let val = json!({"name": name, "label": name, "options": options, "value": "x", "disabled": false});
        part(name, "select", typing_tests::with(val, more))
    };
    let checkbox = |name: &str, more: Value| {
        let val = json!({"name": name, "label": name, "checked": false, "switch": false, "disabled": false});
        part(name, "checkbox", typing_tests::with(val, more))
    };
    let shown = of(&[
        select("own", json!({})),
        checkbox("mine", json!({})),
        typing_tests::form(2, &[typing_tests::submit("send", json!({}))], json!({})),
        select("lang", json!({"onChange": "lang"})),
        checkbox("on", json!({"onChange": "on"})),
        row(&[2, 3, 4]),
    ]);
    open_panel(&root, "1", cx);
    let first = render(&sent);
    draws(&root, &first, shown.clone(), cx);
    redraw(&root, cx);
    let view = view_of(&root, &first, cx);
    let press = |what: &str, key: &str, cx: &mut VisualTestContext| {
        let at = control(&view, what, key, cx);
        part_tests::click(&root, at, cx);
    };
    let lists = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.kept.open.borrow().is_some());

    // The list open as the working server goes goes with it, and neither the mouse nor the keys open it.
    press("select", "lang", cx);
    assert!(lists(cx));
    has(json!({"m1": {"state": "offline"}}), cx);
    assert!(!lists(cx));
    cx.simulate_keystrokes("enter down enter");
    press("select", "lang", cx);
    assert!(!lists(cx));
    press("checkbox", "on", cx);
    cx.simulate_keystrokes("space");
    press("checkbox", "mine", cx);
    press("select", "own", cx);
    assert!(lists(cx));
    cx.simulate_keystrokes("down enter");
    redraw(&root, cx);
    quiet(&sent);

    has(on_m1(), cx);
    draws(&root, &render(&sent), shown, cx);
    redraw(&root, cx);
    assert!(!lists(cx));
    quiet(&sent);
    // The next is sent once the one before is answered, after which the view is asked for again too.
    let answered = |cx: &mut VisualTestContext| {
        let wire = event(&sent);
        let message = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []});
        says(&root, message, cx);
        redraw(&root, cx);
        let told = &wire["event"];
        (told["action"].as_str().unwrap().to_owned(), told["value"].clone())
    };
    press("submit0", "f", cx);
    let form = json!([["own", {"tag": "text", "val": "y"}], ["mine", {"tag": "flag", "val": true}]]);
    assert_eq!(answered(cx), ("send".into(), json!({"tag": "form", "val": form})));
    press("checkbox", "on", cx);
    assert_eq!(answered(cx), ("on".into(), json!({"tag": "flag", "val": true})));
    press("select", "lang", cx);
    cx.simulate_keystrokes("down enter");
    assert_eq!(answered(cx), ("lang".into(), json!({"tag": "text", "val": "y"})));
}

/// The panel open on a view of a field, a box and a select, each of which tells its part of its changes, and a button.
fn changing(root: &Entity<Root>, sent: &impl Fn() -> Option<Value>, cx: &mut VisualTestContext) -> Entity<PluginView> {
    says(root, json!({"type": "plugins", "plugins": [placed("p", on_m1())]}), cx);
    redraw(root, cx);
    open_panel(root, "1", cx);
    let first = render(sent);
    draws(root, &first, changing_tree(), cx);
    redraw(root, cx);
    view_of(root, &first, cx)
}

fn changing_tree() -> Value {
    let options = ["x", "y", "z"].map(|value| json!({"value": value, "label": value, "disabled": false}));
    let select =
        json!({"name": "c", "label": "c", "options": options, "value": "x", "disabled": false, "onChange": "c"});
    let checkbox =
        json!({"name": "b", "label": "b", "checked": false, "switch": false, "disabled": false, "onChange": "b"});
    of(&[
        typing_tests::field("a", json!({"onChange": "a"})),
        part("b", "checkbox", checkbox),
        part("c", "select", select),
        typing_tests::button("go", json!({})),
        row(&[0, 1, 2, 3]),
    ])
}

/// The person types in the field a, checks the box b, or picks the option after the one picked in the select c.
fn change(root: &Entity<Root>, view: &Entity<PluginView>, what: &str, cx: &mut VisualTestContext) {
    let kind = match what {
        "a" => {
            typing_tests::focus(root, view, "a", cx);
            cx.simulate_input("あ");
            wait(root, 500, cx);
            return;
        }
        "b" => "checkbox",
        _ => "select",
    };
    let at = control(view, kind, what, cx);
    part_tests::click(root, at, cx);
    if what == "c" {
        cx.simulate_keystrokes("down enter");
        redraw(root, cx);
    }
}

/// The view, asked for again with nothing told before, is drawn; what is told then, each answered.
fn told_once_drawn(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
) -> Vec<(String, Value)> {
    let again = loop {
        let wire = sent().expect("it is asked for again");
        assert_ne!(wire["type"], "plugin.view.event", "{wire}");
        if wire["type"] == "plugin.view.render" {
            break wire;
        }
    };
    quiet(sent);
    draws(root, &again, changing_tree(), cx);
    redraw(root, cx);
    let mut told = Vec::new();
    while let Some(wire) = sent() {
        if wire["type"] != "plugin.view.event" {
            continue;
        }
        let answer = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []});
        says(root, answer, cx);
        let event = &wire["event"];
        told.push((
            event["action"].as_str().unwrap().to_owned(),
            event["value"]["val"].clone(),
        ));
    }
    told
}

/// 4rtofl/Gasho.GPUI#861 (7): what was changed in a field, a box or a select and has no answer as the working server goes,
/// or as the connection to gasho-hub ends, stays on the screen and is told again once the view is drawn again.
#[test]
fn a_change_with_no_answer_is_told_again_once_the_view_is_drawn_again() {
    for by_machine in [true, false] {
        for (what, value) in [("a", json!("あ")), ("b", json!(true)), ("c", json!("y"))] {
            let mut app = TestAppContext::single();
            let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
            let view = changing(&root, &sent, cx);
            change(&root, &view, what, cx);
            assert_eq!(event(&sent)["event"]["value"]["val"], value, "{what}");

            let machine = |state: Value, cx: &mut VisualTestContext| {
                says(&root, json!({"type": "plugins", "plugins": [placed("p", state)]}), cx);
            };
            let hub = |event: ws::Event, cx: &mut VisualTestContext| {
                root.update(cx, |root, cx| root.ws_event(event, cx));
            };
            if by_machine {
                machine(json!({"m1": {"state": "offline"}}), cx);
            } else {
                hub(ws::Event::Reconnecting { error: String::new() }, cx);
            }
            redraw(&root, cx);
            quiet(&sent);
            if by_machine {
                machine(on_m1(), cx);
            } else {
                hub(ws::Event::Connected, cx);
            }
            assert_eq!(
                told_once_drawn(&root, &sent, cx),
                [(what.to_owned(), value.clone())],
                "by the working server: {by_machine}"
            );
            let shown = view.read_with(cx, |view, _| {
                let tree = view.tree.as_ref().unwrap();
                let id = (tree.nodes.iter()).position(|node| node.key.as_deref() == Some(what));
                let id = id.expect("a node has the key");
                match what {
                    "b" => json!(view.state.checked(tree, id)),
                    _ => json!(view.state.text(tree, id)),
                }
            });
            assert_eq!(shown, value, "{what}");
        }
    }
}

/// 4rtofl/Gasho.GPUI#861 (7): what is changed while the connection to gasho-hub is lost is told once it is back and the
/// view is drawn again, as it is by then; what was pressed before is not done again.
#[gpui::test]
fn what_changes_while_the_connection_is_lost_is_told_once_it_is_back(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let view = changing(&root, &sent, cx);
    let go = control(&view, "button", "go", cx);
    part_tests::click(&root, go, cx);
    assert_eq!(event(&sent)["event"]["action"], "go");
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
    });
    redraw(&root, cx);
    for what in ["a", "b", "c", "c"] {
        change(&root, &view, what, cx);
    }
    quiet(&sent);
    let failed: Vec<_> = view.read_with(cx, |view, _| {
        let failures = view.kept.failures.borrow();
        (failures.iter()).map(|(of, why)| (of.clone(), why.clone())).collect()
    });
    assert_eq!(failed, [(kept_by(&view, "go", cx), result_lost().into_owned())]);

    root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx));
    assert_eq!(
        told_once_drawn(&root, &sent, cx),
        [("a", json!("あ")), ("b", json!(true)), ("c", json!("z"))].map(|(what, value)| (what.to_owned(), value))
    );
}

/// 4rtofl/Gasho.Epic#1677: a page whose part starts says so, says why once it failed, and shows as it runs, not opened
/// again.
#[test]
fn a_page_shows_as_its_part_comes_to_run() {
    let (written, mut app) = written();
    let plugin = |hub: Value| {
        let mut plugin = kanban();
        plugin["hub"] = hub;
        json!({"type": "plugins", "plugins": [plugin]})
    };
    let (root, cx, sent) = with(&mut app, json!([]));
    says(&root, plugin(json!({"state": "stopped"})), cx);
    written.clear();
    go(&root, page("kanban", "board", &[]), cx);
    quiet(&sent);
    assert!(written.drew("起動しています…"));
    written.clear();
    says(&root, plugin(json!({"state": "failed", "error": "落ちました"})), cx);
    redraw(&root, cx);
    assert!(written.drew("落ちました") && !written.drew("起動しています…"));
    quiet(&sent);
    says(&root, plugin(json!({"state": "running"})), cx);
    redraw(&root, cx);
    let wire = render(&sent);
    written.clear();
    draws(&root, &wire, tree("かんばんの中身", &[]), cx);
    redraw(&root, cx);
    assert!(written.drew("かんばんの中身") && !written.drew("落ちました"));
}

/// 4rtofl/Gasho.GPUI#861 (7): a page of one working server of several stays on it while it is away.
#[gpui::test]
fn a_page_stays_on_the_working_server_that_is_away(app: &mut TestAppContext) {
    let on = json!({"state": "running", "wasm": true});
    let (root, cx, sent) = with(app, json!([logs("pick", on)]));
    two_machines(&root, cx);
    go(&root, page("logs", "all", &[]), cx);
    let first = render(&sent);
    assert_eq!(first["machine"], "m1");
    draws_2_2(&root, &first, cx);
    says(
        &root,
        json!({"type": "plugins", "plugins": [logs("pick", json!({"state": "offline"}))]}),
        cx,
    );
    redraw(&root, cx);
    redraw(&root, cx);
    quiet(&sent);
    assert!(view_of(&root, &first, cx).read_with(cx, |view, _| view.tree.is_some()));
}

/// 4rtofl/Gasho.GPUI#861 (8): with nothing in its tree, a view leaves no room, nor the name of its working server over
/// it, and does not keep the tree before.
#[gpui::test]
fn a_view_with_an_empty_tree_leaves_nothing(app: &mut TestAppContext) {
    let on = json!({"state": "running", "wasm": true});
    let (root, cx, sent) = with(app, json!([logs("each", on)]));
    two_machines(&root, cx);
    go(&root, page("logs", "all", &[]), cx);
    let (on_box, on_rack) = (render(&sent), render(&sent));
    draws_2_2(&root, &on_box, cx);
    draws_2_2(&root, &on_rack, cx);
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-page-on-box").is_some());
    let view = view_of(&root, &on_box, cx);
    let refresh =
        json!({"type": "plugin.view.invalidate", "machine": "m1", "plugin": "logs", "instance": on_box["instance"]});
    says(&root, refresh.clone(), cx);
    let empty = |wire: &Value| json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 2, "tree": {"nodes": []}});
    says(&root, empty(&render(&sent)), cx);
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-page-on-box").is_none(), "its name goes too");
    assert!(cx.debug_bounds("plugin-page-on-rack").is_some());
    let shows = view.read_with(cx, |view, _| (view.shows(), view.trouble.clone()));
    assert_eq!(shows, (false, None));
    says(&root, refresh, cx);
    draws_2_2(&root, &render(&sent), cx);
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(
        cx.debug_bounds("plugin-page-on-box").is_some(),
        "there again with something in it"
    );
}

/// 4rtofl/Gasho.GPUI#861: the views are drawn again as the state of their session changes, and as the window becomes
/// narrow, but for one of the first parts.
#[gpui::test]
fn a_view_is_told_of_its_session_and_of_the_width(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let (new, old) = (opened(&root, "p", cx), opened(&root, "q", cx));
    let (p, q) = (sent().unwrap(), sent().unwrap());
    draws_2_2(&root, &p, cx);
    draws(&root, &q, tree("q", &[]), cx);
    root.update(cx, |root, cx| root.plugin_views_changed(cx));
    assert_eq!(sent(), None, "nothing changed");
    root.update(cx, |root, cx| {
        root.live_mut().unwrap().machines.list[0].sessions[0].title = Some("題".into());
        root.plugin_views_changed(cx);
    });
    let wire = sent().unwrap();
    assert_eq!(wire["instance"], new.read_with(cx, |view, _| json!(view.instance)));
    assert_eq!(sent(), None);
    draws_2_2(&root, &wire, cx);
    root.update(cx, |root, cx| {
        root.sidebar.narrow = !root.sidebar.narrow;
        root.follow_plugin_places(cx);
    });
    let wire = sent().unwrap();
    assert_eq!(wire["instance"], p["instance"]);
    assert_ne!(wire["view"]["app"]["narrow"], p["view"]["app"]["narrow"]);
    assert_eq!(sent(), None);
    assert!(old.read_with(cx, |view, _| view.tree.is_some()));
}
