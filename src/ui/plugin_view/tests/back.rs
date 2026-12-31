// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the person did in a view as its part goes and comes back (4rtofl/Gasho.GPUI#861, 7 and 13 to 15): what has no
//! answer to come says so, nothing is pressed meanwhile, and the part is told all it does not know once it is back.

use gasho_gpui::plugin_tree::{Pointed, Tree};
use gasho_gpui::state::result_lost;

use super::super::super::SidePanel;
use super::super::super::plugin_tree_view::Act;
use super::super::part_tests::{self, part};
use super::super::typing_tests::{self, of, row, typed, wait};
use super::asks::next_of;
use super::life::{event, open_panel, quiet};
use super::pages::{go, kanban, page, render, view_of, with};
use super::panels::{on_session, placed, route, screen};
use super::*;

/// What goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Goes {
    /// The connection to gasho-hub.
    Hub,
    /// The working server of the view's part.
    Machine,
}

/// The plugin p, whose part stands as `daemon` on the working servers.
fn has(root: &Entity<Root>, daemon: Value, cx: &mut VisualTestContext) {
    says(root, json!({"type": "plugins", "plugins": [placed("p", daemon)]}), cx);
    redraw(root, cx);
}

fn away() -> Value {
    json!({"m1": {"state": "offline"}})
}

fn leaves(root: &Entity<Root>, what: Goes, cx: &mut VisualTestContext) {
    match what {
        Goes::Hub => root.update(cx, |root, cx| {
            root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
        }),
        Goes::Machine => has(root, away(), cx),
    }
    redraw(root, cx);
}

fn returns(root: &Entity<Root>, what: Goes, cx: &mut VisualTestContext) {
    match what {
        Goes::Hub => root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx)),
        Goes::Machine => has(root, on_m1(), cx),
    }
    redraw(root, cx);
}

/// The panel of p beside s1, which shows `shown`.
fn showing(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    has(root, on_m1(), cx);
    open_panel(root, "1", cx);
    let first = render(sent);
    draws(root, &first, shown, cx);
    redraw(root, cx);
    view_of(root, &first, cx)
}

/// The place of the node `key` in the tree shown.
fn node_at(tree: &Tree, key: &str) -> usize {
    (tree.nodes.iter())
        .position(|node| node.key.as_deref() == Some(key))
        .expect("a node has the key")
}

/// The person does `acts` to the node `key`.
fn does(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    key: &str,
    acts: impl Fn(usize) -> Vec<Act>,
    cx: &mut VisualTestContext,
) {
    view.update(cx, |view, cx| {
        let tree = view.tree.clone().expect("it shows a tree");
        for act in acts(node_at(&tree, key)) {
            view.act(&tree, act, cx);
        }
    });
    cx.run_until_parked();
    redraw(root, cx);
}

/// Why what was done to the node `key` last failed, as it says itself.
fn failure(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> Option<String> {
    let of = kept_by(view, key, cx);
    view.read_with(cx, |view, _| view.kept.failures.borrow().get(&of).cloned())
}

/// All that is sent is answered, each render with `shown`: the events, as their action and their value.
fn settled(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: &Value,
    cx: &mut VisualTestContext,
) -> Vec<(String, Value)> {
    let mut told = Vec::new();
    while let Some(wire) = sent() {
        if wire["type"] == "plugin.view.render" {
            draws(root, &wire, shown.clone(), cx);
        } else if wire["type"] == "plugin.view.event" {
            let answer = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []});
            says(root, answer, cx);
            let event = &wire["event"];
            told.push((
                event["action"].as_str().unwrap().to_owned(),
                event["value"]["val"].clone(),
            ));
        }
        redraw(root, cx);
    }
    told
}

/// 4rtofl/Gasho.GPUI#861 (7): a picker, a task and a button whose press has no answer as the connection ends each say
/// that what came of it is not known, and the picker and the task are as before it: what was picked can be again.
#[test]
fn a_press_with_no_answer_to_come_says_so_and_is_undone() {
    let option = |value: &str| json!({"value": value, "label": value, "checked": false, "disabled": false});
    let picker = json!({"label": "選ぶもの", "style": "secondary", "disabled": false,
        "options": [option("x"), option("y")], "multiple": true, "onPick": "picked", "busy": false, "more": false});
    let markdown = json!({"text": "- [ ] まだ", "images": [], "links": [], "onTask": "task"});
    let shown = of(&[
        part("p", "picker", picker),
        part("m", "markdown", markdown),
        typing_tests::button("go", json!({})),
        row(&[0, 1, 2]),
    ]);
    for (goes, why) in [
        (Goes::Hub, &*result_lost()),
        (
            Goes::Machine,
            "working server との接続が切れたので、結果が分かりません。",
        ),
    ] {
        for (key, action) in [("p", "picked"), ("m", "task"), ("go", "go")] {
            let (written, mut app) = written();
            let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
            let view = showing(&root, &sent, shown.clone(), cx);
            let press = |cx: &mut VisualTestContext| match key {
                "p" => {
                    let option = |id| vec![Act::TogglePicker(id), Act::PickOption(Pointed::Option("x".into()))];
                    does(&root, &view, key, option, cx);
                    does(&root, &view, key, |_| vec![Act::ClosePicker(true)], cx);
                }
                "m" => {
                    let at = cx.debug_bounds("task-2").expect("its box is drawn");
                    part_tests::click(&root, at, cx);
                }
                _ => {
                    let at = control(&view, "button", key, cx);
                    part_tests::click(&root, at, cx);
                }
            };
            let made = |cx: &mut VisualTestContext| {
                view.read_with(cx, |view, _| {
                    let tree = view.tree.as_ref().unwrap();
                    (view.state.picked(tree, 0), view.state.text(tree, 1))
                })
            };
            let before = made(cx);
            press(cx);
            assert_eq!(event(&sent)["event"]["action"], action);
            assert_eq!(made(cx) == before, key == "go", "{key}");

            written.clear();
            leaves(&root, goes, cx);
            assert_eq!(made(cx), before, "{key}, {goes:?}");
            assert_eq!(failure(&view, key, cx).as_deref(), Some(why), "{key}");
            assert!(written.drew(why), "{key}, {goes:?}");

            returns(&root, goes, cx);
            let again = settled(&root, &sent, &shown, cx);
            assert!(again.is_empty(), "it is not done again: {again:?}");
            press(cx);
            assert_eq!(event(&sent)["event"]["action"], action, "it can be done again");
            assert_eq!(failure(&view, key, cx), None);
        }
    }
}

/// 4rtofl/Gasho.GPUI#861 (7): what waited for the answer to another press was not sent, and says that.
#[gpui::test]
fn a_press_that_waited_says_it_was_not_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let shown = of(&[
        typing_tests::button("a", json!({})),
        typing_tests::button("b", json!({})),
        row(&[0, 1]),
    ]);
    let view = showing(&root, &sent, shown.clone(), cx);
    for (goes, why) in [
        (Goes::Hub, "Gasho サーバーとの接続が切れたので、送れませんでした。"),
        (Goes::Machine, "working server との接続が切れたので、送れませんでした。"),
    ] {
        for key in ["a", "b"] {
            let at = control(&view, "button", key, cx);
            part_tests::click(&root, at, cx);
        }
        assert_eq!(event(&sent)["event"]["action"], "a");
        quiet(&sent);
        leaves(&root, goes, cx);
        assert_eq!(failure(&view, "b", cx).as_deref(), Some(why));
        assert!(failure(&view, "a", cx).is_some_and(|why| why.contains("結果が分かりません")));
        returns(&root, goes, cx);
        assert!(settled(&root, &sent, &shown, cx).is_empty());
    }
}

/// 4rtofl/Gasho.GPUI#861 (3): where the person was is where they pressed, not where they are once that is sent.
#[gpui::test]
fn what_waited_to_be_sent_comes_from_where_it_was_pressed(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let shown = of(&[
        typing_tests::button("a", json!({})),
        typing_tests::button("b", json!({})),
        row(&[0, 1]),
    ]);
    let view = showing(&root, &sent, shown, cx);
    for key in ["a", "b"] {
        let at = control(&view, "button", key, cx);
        part_tests::click(&root, at, cx);
    }
    assert_eq!(event(&sent)["event"]["action"], "a");
    quiet(&sent);
    root.update(cx, |root, cx| root.go(Route::Plugins, cx));
    redraw(&root, cx);
    let waited = event(&sent);
    assert_eq!(waited["event"]["action"], "b", "sent as the view closes");
    let open = json!([{"type": "open-session", "machine": "m1", "sessionId": "s2"}]);
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": waited["requestId"], "screen": open}),
        cx,
    );
    redraw(&root, cx);
    assert_eq!(route(&root, cx), Route::Plugins);
}

/// 4rtofl/Gasho.GPUI#861 (3): what the plugin itself opened meanwhile is no place the person went to.
#[gpui::test]
fn what_waited_goes_with_what_the_plugin_opened(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let shown = of(&[
        typing_tests::button("a", json!({})),
        typing_tests::button("b", json!({})),
        row(&[0, 1]),
    ]);
    let view = showing(&root, &sent, shown, cx);
    for key in ["a", "b"] {
        let at = control(&view, "button", key, cx);
        part_tests::click(&root, at, cx);
    }
    let answers = |wire: &Value, session: &str, cx: &mut VisualTestContext| {
        let open = json!([{"type": "open-session", "machine": "m1", "sessionId": session}]);
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": open}),
            cx,
        );
        redraw(&root, cx);
    };
    answers(&event(&sent), "s2", cx);
    assert_eq!(route(&root, cx), on_session("m1", "s2"));
    answers(&event(&sent), "s3", cx);
    assert_eq!(route(&root, cx), on_session("m1", "s3"));
}

/// 4rtofl/Gasho.GPUI#861 (14): while none of its parts runs, the last tree and what was typed stay under why, and nothing
/// is pressed or picked; then the view goes on.
#[test]
fn nothing_is_pressed_while_the_part_does_not_run() {
    let options = ["x", "y"].map(|value| json!({"value": value, "label": value, "disabled": false}));
    let select =
        json!({"name": "c", "label": "c", "value": "x", "disabled": false, "onChange": "c", "options": options});
    let checkbox = json!({"name": "b", "label": "b", "checked": false, "switch": false, "disabled": false,
        "onChange": "b"});
    let shown = of(&[
        typing_tests::field("note", json!({"onChange": "typed"})),
        part("c", "select", select),
        part("b", "checkbox", checkbox),
        typing_tests::button("go", json!({})),
        row(&[0, 1, 2, 3]),
    ]);
    let on_hub = |hub: Value| {
        let mut plugin = kanban();
        plugin["hub"] = hub;
        json!({"type": "plugins", "plugins": [plugin]})
    };
    let failed = || json!({"state": "failed", "error": "落ちました"});
    let on_daemon = |daemon: Value| json!({"type": "plugins", "plugins": [placed("p", daemon)]});
    for (runs, stops, why) in [
        (on_hub(json!({"state": "running"})), on_hub(failed()), "落ちました"),
        (
            on_hub(json!({"state": "running"})),
            on_hub(json!({"state": "stopped"})),
            "起動しています…",
        ),
        (on_daemon(on_m1()), on_daemon(json!({"m1": failed()})), "落ちました"),
    ] {
        let (written, mut app) = written();
        let by_hub = runs["plugins"][0]["id"] == "kanban";
        let (root, cx, sent) = with(&mut app, json!([]));
        says(&root, runs.clone(), cx);
        redraw(&root, cx);
        if by_hub {
            go(&root, page("kanban", "board", &[]), cx);
        } else {
            open_panel(&root, "1", cx);
        }
        let first = render(&sent);
        draws(&root, &first, shown.clone(), cx);
        redraw(&root, cx);
        let view = view_of(&root, &first, cx);
        typing_tests::focus(&root, &view, "note", cx);
        cx.simulate_input("書きかけ");
        wait(&root, 500, cx);
        settled(&root, &sent, &shown, cx);
        // Text that stays as it was is not written down again: where it is drawn tells that it is.
        let line: &'static str = Box::leak(format!("{}-why", first["instance"].as_str().unwrap()).into_boxed_str());
        let before = control(&view, "button", "go", cx);
        assert!(cx.debug_bounds(line).is_none(), "{why}");

        written.clear();
        says(&root, stops, cx);
        redraw(&root, cx);
        assert!(written.says(why), "{why}, by the hub part: {by_hub}");
        let over = cx.debug_bounds(line).expect("it says why");
        let under = control(&view, "button", "go", cx);
        assert!(
            under.top() > before.top() && under.top() >= over.bottom(),
            "its tree stays under why"
        );
        for (what, key) in [("select", "c"), ("checkbox", "b"), ("button", "go")] {
            let at = control(&view, what, key, cx);
            part_tests::click(&root, at, cx);
        }
        let (listed, checked) = view.read_with(cx, |view, _| {
            let tree = view.tree.as_ref().unwrap();
            let checked = view.state.checked(tree, node_at(tree, "b"));
            (view.kept.open.borrow().is_some(), checked)
        });
        assert!(!listed && !checked, "{why}");
        assert_eq!(typed(&view, "note", cx), "書きかけ");
        quiet(&sent);

        says(&root, runs, cx);
        redraw(&root, cx);
        let told = settled(&root, &sent, &shown, cx);
        assert_eq!(told, [("typed".to_owned(), json!("書きかけ"))]);
        assert!(cx.debug_bounds(line).is_none(), "{why}");
        let at = control(&view, "button", "go", cx);
        assert_eq!(at, before, "{why}");
        part_tests::click(&root, at, cx);
        assert_eq!(event(&sent)["event"]["action"], "go");
    }
}

/// 4rtofl/Gasho.GPUI#861 (1, 7): the button of a notice whose view cannot be told anything now leaves the notice where it
/// is, and says why, once; it does its action once the view is back.
#[test]
fn a_notice_stays_while_its_view_cannot_be_told() {
    for goes in [Goes::Hub, Goes::Machine] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let shown = of(&[typing_tests::button("go", json!({})), row(&[0])]);
        let view = showing(&root, &sent, shown.clone(), cx);
        let at = control(&view, "button", "go", cx);
        part_tests::click(&root, at, cx);
        let wire = next_of(&sent, "plugin.view.event");
        let notify = json!([{"type": "notify", "message": "消しました", "tone": "success",
            "action": {"label": "元に戻す", "action": "undo"}}]);
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": notify}),
            cx,
        );
        redraw(&root, cx);
        settled(&root, &sent, &shown, cx);

        leaves(&root, goes, cx);
        for _ in 0..2 {
            let at = cx.debug_bounds("plugin-notice-1-button").expect("its button is drawn");
            part_tests::click(&root, at, cx);
        }
        quiet(&sent);
        let why = match goes {
            Goes::Hub => "p：Gasho サーバーにつながっていません。",
            Goes::Machine => "p：working server がオフラインです。つながると、続きから使えます。",
        };
        let said = root.update(cx, |root, _| {
            root.live_mut().unwrap().plugin_views.notices.said_for_test()
        });
        assert_eq!(said, [("消しました".to_owned(), false), (why.to_owned(), true)]);

        returns(&root, goes, cx);
        settled(&root, &sent, &shown, cx);
        let at = cx.debug_bounds("plugin-notice-1-button").expect("it is still there");
        part_tests::click(&root, at, cx);
        assert_eq!(event(&sent)["event"]["action"], "undo", "{goes:?}");
        redraw(&root, cx);
        assert!(cx.debug_bounds("plugin-notice-1").is_none());
    }
}

/// The plugin p, on m1, with the files `hash`.
fn files(hash: &str) -> Value {
    let mut plugin = placed("p", on_m1());
    plugin["hash"] = json!(hash);
    json!({"type": "plugins", "plugins": [plugin]})
}

/// gasho-hub says that the part of `view` no longer has it.
fn anew(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    let message =
        json!({"type": "plugin.view.invalidate", "machine": "m1", "plugin": "p", "instance": instance, "anew": true});
    says(root, message, cx);
}

/// The render asked for, with which nothing else of the views is sent.
fn render_alone(sent: &impl Fn() -> Option<Value>) -> Value {
    let wire = sent().expect("it is asked for again");
    assert_eq!(wire["type"], "plugin.view.render", "{wire}");
    quiet(sent);
    wire
}

/// The parts the person can change, which tell the view's part so; as `given` gives them, or as it is told.
fn told_tree(given: bool) -> Value {
    let option = |value: &str| json!({"value": value, "label": value, "disabled": false});
    let tab = |id: &str| json!({"id": id, "label": id});
    let pick = |a: &str, b: &str| if given { a.to_owned() } else { b.to_owned() };
    of(&[
        part(
            "t",
            "tabs",
            json!({"tabs": [tab("x"), tab("y")], "selected": pick("x", "y"), "onChange": "tab"}),
        ),
        part(
            "d",
            "disclosure",
            json!({"summary": "d", "trailing": [], "open": !given, "onToggle": "open", "children": []}),
        ),
        typing_tests::field(
            "f",
            json!({"value": pick("", "あ"), "onChange": "typed", "onEdit": "writes"}),
        ),
        part(
            "c",
            "select",
            json!({"name": "c", "label": "c", "options": [option("x"), option("y")], "value": pick("x", "y"),
                "disabled": false, "onChange": "picked"}),
        ),
        part(
            "b",
            "checkbox",
            json!({"name": "b", "label": "b", "checked": !given, "switch": false, "disabled": false,
                "onChange": "checked"}),
        ),
        // One that tells nothing of itself.
        typing_tests::field("own", json!({})),
        row(&[0, 1, 2, 3, 4, 5]),
    ])
}

/// 4rtofl/Gasho.GPUI#861 (13): once its part is back, as its working server or the connection is, as it runs again, or as
/// the plugin has other files, the view's part, which has a new view, is told all that the person made of it that it does
/// not give, told before or not; once, and nothing that it gives.
#[test]
fn all_that_the_part_does_not_give_is_told_again_once_it_is_back() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum By {
        Goes(Goes),
        Fails,
        Files,
    }
    for by in [By::Goes(Goes::Machine), By::Goes(Goes::Hub), By::Fails, By::Files] {
        for knows in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
            let first = told_tree(true);
            let view = showing(&root, &sent, first.clone(), cx);
            says(&root, files("h1"), cx);
            settled(&root, &sent, &first, cx);
            does(&root, &view, "t", |id| vec![Act::PickTab(id, "y".into())], cx);
            does(&root, &view, "d", |id| vec![Act::Toggle(id)], cx);
            does(&root, &view, "c", |id| vec![Act::Pick(id, "y".into())], cx);
            does(&root, &view, "b", |id| vec![Act::Check(id)], cx);
            typing_tests::focus(&root, &view, "own", cx);
            cx.simulate_input("い");
            typing_tests::focus(&root, &view, "f", cx);
            cx.simulate_input("あ");
            wait(&root, 500, cx);
            let all = [
                ("tab", json!("y")),
                ("open", json!(true)),
                ("writes", json!(true)),
                ("typed", json!("あ")),
                ("picked", json!("y")),
                ("checked", json!(true)),
            ]
            .map(|(action, value)| (action.to_owned(), value));
            let mut told = settled(&root, &sent, &first, cx);
            told.sort_by_key(|event| all.iter().position(|one| one == event));
            assert_eq!(told, all, "{by:?}");

            match by {
                By::Goes(goes) => {
                    leaves(&root, goes, cx);
                    returns(&root, goes, cx);
                }
                By::Fails => {
                    has(&root, json!({"m1": {"state": "failed", "error": "落ちました"}}), cx);
                    has(&root, on_m1(), cx);
                }
                By::Files => says(&root, files("h2"), cx),
            }
            let again = settled(&root, &sent, &told_tree(!knows), cx);
            if knows {
                assert!(again.is_empty(), "{by:?}: {again:?}");
            } else {
                assert_eq!(again, all, "{by:?}");
            }
            assert_eq!(typed(&view, "f", cx), "あ");
            assert_eq!(typed(&view, "own", cx), "い");
        }
    }
}

/// 4rtofl/Gasho.GPUI#861 (16): the part of before still draws the view as the plugin has other files, until the new one
/// runs: that is told what the person made of the view once it has drawn it, whatever the one before was told.
#[gpui::test]
fn the_new_version_is_told_once_it_draws_the_view(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let shown = told_tree(true);
    let view = showing(&root, &sent, shown.clone(), cx);
    says(&root, files("h1"), cx);
    settled(&root, &sent, &shown, cx);
    does(&root, &view, "t", |id| vec![Act::PickTab(id, "y".into())], cx);
    does(&root, &view, "b", |id| vec![Act::Check(id)], cx);
    let made = [("tab".to_owned(), json!("y")), ("checked".to_owned(), json!(true))];
    assert_eq!(settled(&root, &sent, &shown, cx), made);

    says(&root, files("h2"), cx);
    let by_the_one_before = render_alone(&sent);
    draws(&root, &by_the_one_before, shown.clone(), cx);
    settled(&root, &sent, &shown, cx);

    anew(&root, &view, cx);
    let by_the_new_one = render_alone(&sent);
    draws(&root, &by_the_new_one, shown.clone(), cx);
    assert_eq!(settled(&root, &sent, &shown, cx), made);
    // Drawn again as its part asks by itself, it is told nothing.
    invalidate(&root, &view, cx);
    assert!(settled(&root, &sent, &shown, cx).is_empty());
}

/// 4rtofl/Gasho.GPUI#861 (16): the answer to a render asked for before the part was made anew is of the one before, or of
/// one with no such view yet: nothing is told with that, but with the tree asked for after it.
#[gpui::test]
fn the_answer_on_its_way_as_the_part_is_made_anew_is_not_the_new_one_s(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let shown = told_tree(true);
    let view = showing(&root, &sent, shown.clone(), cx);
    settled(&root, &sent, &shown, cx);
    does(&root, &view, "t", |id| vec![Act::PickTab(id, "y".into())], cx);
    let made = [("tab".to_owned(), json!("y"))];
    assert_eq!(settled(&root, &sent, &shown, cx), made);

    invalidate(&root, &view, cx);
    let on_its_way = render_alone(&sent);
    anew(&root, &view, cx);
    quiet(&sent);
    draws(&root, &on_its_way, shown.clone(), cx);
    let by_the_new_one = render_alone(&sent);
    draws(&root, &by_the_new_one, shown.clone(), cx);
    assert_eq!(settled(&root, &sent, &shown, cx), made);
}

/// 4rtofl/Gasho.GPUI#861 (7, 14): a yes to a question whose part went meanwhile does nothing, also where that would only
/// copy or open something, and what was pressed says why; it does so once the part is back.
#[test]
fn a_yes_after_the_part_went_says_it_was_not_sent() {
    let asks = |press: Value| json!({"press": press, "confirm": {"text": "しますか？"}});
    let shown = of(&[
        typing_tests::button("go", asks(json!({"tag": "action", "val": "go"}))),
        typing_tests::button("copy", asks(json!({"tag": "copy", "val": "写し"}))),
        typing_tests::button(
            "web",
            asks(json!({"tag": "open", "val": {"tag": "url", "val": "https://example.com/"}})),
        ),
        typing_tests::field("t", json!({})),
        part(
            "f",
            "form",
            json!({"children": [3], "submits": [typing_tests::submit("send", json!({"confirm": {"text": "送りますか？"}}))],
                "trailing": [], "submitOn": "enter", "disabled": false, "busy": false, "reset": false}),
        ),
        row(&[0, 1, 2, 4]),
    ]);
    let failed = || json!({"m1": {"state": "failed", "error": "落ちました", "wasm": true}});
    for offline in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let view = showing(&root, &sent, shown.clone(), cx);
        let says_yes = |key: &str, goes: bool, cx: &mut VisualTestContext| {
            let act = |id| {
                if key == "f" {
                    Act::Submit(id, 0)
                } else {
                    Act::Press(id, None)
                }
            };
            does(&root, &view, key, |id| vec![act(id)], cx);
            assert!(typing_tests::asks(&root, cx), "{key}");
            wait(&root, 500, cx);
            if goes {
                has(&root, if offline { away() } else { failed() }, cx);
            }
            root.update(cx, |root, cx| root.plugin_button_yes(cx));
            cx.run_until_parked();
            redraw(&root, cx);
            assert!(!typing_tests::asks(&root, cx), "{key}");
        };
        for key in ["go", "copy", "web", "f"] {
            says_yes(key, true, cx);
            let why = failure(&view, key, cx).expect("it says why");
            if offline {
                assert_eq!(why, "送れませんでした。working server がオフラインです。", "{key}");
            } else {
                assert!(
                    why.starts_with("送れませんでした。") && why.contains("落ちました"),
                    "{key}: {why}"
                );
            }
            quiet(&sent);
            has(&root, on_m1(), cx);
            assert!(settled(&root, &sent, &shown, cx).is_empty(), "{key} is not done later");
        }
        assert!(cx.read_from_clipboard().is_none() && cx.opened_url().is_none());

        says_yes("go", false, cx);
        assert_eq!(event(&sent)["event"]["action"], "go");
        assert_eq!(failure(&view, "go", cx), None);
    }
}

/// 4rtofl/Gasho.GPUI#853 (6): so it does with a working server that is there: it starts the part, or its gasho-daemon is
/// too old for it.
#[gpui::test]
fn a_yes_says_that_the_part_starts_or_that_the_gasho_daemon_is_old(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    root.update(cx, |root, _| {
        root.live_mut().unwrap().machines.list[0].plugin_api = Some("1.31".into());
    });
    let asks = json!({"press": {"tag": "action", "val": "go"}, "confirm": {"text": "しますか？"}});
    let shown = of(&[typing_tests::button("go", asks), row(&[0])]);
    let view = showing(&root, &sent, shown.clone(), cx);
    for (state, why) in [
        ("stopped", plugin_views::starting()),
        ("old", plugin_views::old_daemon()),
    ] {
        does(&root, &view, "go", |id| vec![Act::Press(id, None)], cx);
        assert!(typing_tests::asks(&root, cx), "{state}");
        wait(&root, 500, cx);
        has(&root, json!({"m1": {"state": state}}), cx);
        root.update(cx, |root, cx| root.plugin_button_yes(cx));
        cx.run_until_parked();
        assert_eq!(failure(&view, "go", cx), Some(format!("送れませんでした。{why}")));
        quiet(&sent);
        has(&root, on_m1(), cx);
        assert!(settled(&root, &sent, &shown, cx).is_empty(), "{state}");
    }
}

/// 4rtofl/Gasho.GPUI#861 (7, 11): what was done with the button of a notice, or in a view closed since, and has no answer
/// as the connection to gasho-hub ends is told by a notice, once for each plugin; what was answered, or only told of a
/// change, is not.
#[test]
fn what_has_no_view_to_say_it_is_told_lost_by_a_notice() {
    let shown = of(&[
        typing_tests::button("go", json!({})),
        typing_tests::field("t", json!({"onChange": "typed"})),
        row(&[0, 1]),
    ]);
    for (case, lost) in [
        ("notice", true),
        ("notice and closed", true),
        ("closed", true),
        ("answered", false),
        ("typed", false),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let view = showing(&root, &sent, shown.clone(), cx);
        let press = |cx: &mut VisualTestContext| {
            let at = control(&view, "button", "go", cx);
            part_tests::click(&root, at, cx);
        };
        let notices = |cx: &mut VisualTestContext| {
            root.update(cx, |root, _| {
                root.live_mut().unwrap().plugin_views.notices.said_for_test()
            })
        };
        if case.starts_with("notice") {
            press(cx);
            let wire = next_of(&sent, "plugin.view.event");
            let notify = json!([{"type": "notify", "message": "消しました", "tone": "success",
                "action": {"label": "元に戻す", "action": "undo"}}]);
            let answer = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": notify});
            says(&root, answer, cx);
            redraw(&root, cx);
            settled(&root, &sent, &shown, cx);
            let at = cx.debug_bounds("plugin-notice-1-button").expect("its button is drawn");
            part_tests::click(&root, at, cx);
            assert_eq!(event(&sent)["event"]["action"], "undo");
        }
        if case == "typed" {
            typing_tests::focus(&root, &view, "t", cx);
            cx.simulate_input("x");
        } else if case != "notice" {
            press(cx);
        }
        if case != "notice" {
            root.update(cx, |root, cx| root.close_panel(cx));
            redraw(&root, cx);
        }
        if case == "answered" {
            settled(&root, &sent, &shown, cx);
        }
        assert!(notices(cx).is_empty(), "{case}");

        leaves(&root, Goes::Hub, cx);
        let told = if lost {
            vec![(format!("p：{}", result_lost()), true)]
        } else {
            Vec::new()
        };
        assert_eq!(notices(cx), told, "{case}");
        returns(&root, Goes::Hub, cx);
        assert_eq!(notices(cx), told, "{case}: not again as it is back");
    }
}

/// 4rtofl/Gasho.GPUI#861 (13): a view closed while its working server is away is told closed, for gasho-hub to keep none
/// of it.
#[gpui::test]
fn a_view_closed_while_its_working_server_is_away_is_told_closed(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let view = showing(
        &root,
        &sent,
        of(&[typing_tests::button("go", json!({})), row(&[0])]),
        cx,
    );
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    leaves(&root, Goes::Machine, cx);
    quiet(&sent);
    root.update(cx, |root, cx| root.close_panel(cx));
    redraw(&root, cx);
    let close = next_of(&sent, "plugin.view.close");
    assert_eq!(
        (&close["plugin"], &close["machine"], &close["instance"]),
        (&json!("p"), &json!("m1"), &json!(instance))
    );
    quiet(&sent);
}

/// 4rtofl/Gasho.GPUI#861 (15): the bubble closes as a panel takes the place of the conversation in a narrow window; it
/// stays with the conversation beside one.
#[test]
fn the_bubble_closes_as_a_panel_takes_the_conversation_s_place() {
    for (width, stays) in [(1400., true), (500., false)] {
        let mut app = TestAppContext::single();
        let (root, cx, _) = window(&mut app);
        cx.simulate_resize(gpui::size(px(width), px(900.)));
        redraw(&root, cx);
        in_bubble(&root, "p", cx);
        redraw(&root, cx);
        assert!(bubble_open(&root, cx), "{width}");
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Graph { repo: None }, cx);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        assert_eq!(bubble_open(&root, cx), stays, "{width}");
    }
}
