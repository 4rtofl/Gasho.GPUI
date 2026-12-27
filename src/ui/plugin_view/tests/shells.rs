// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of the terminals in the plugins' views (4rtofl/Gasho.GPUI#853, 8): typed in as they come to a panel the
//! person opened, as the session goes on after /clear, and not once the person types elsewhere.

use super::super::super::builtin_plugins::TERMINAL_TEST;
use super::super::super::{SidePanel, touch};
use super::super::embed_tests::{self, next};
use super::super::part_tests::{self, part, showing};
use super::super::typing_tests;
use super::pages::view_of;
use super::panels::{on_session, placed, route, screen};
use super::questions::{asks_a_question, leaves_unanswered};
use super::*;

/// [`screen`] with the plugin p, which may open terminals; and what is sent of those too.
fn with_shells(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let mut plugin = placed("p", on_m1());
    plugin["manifest"]["wasm"]["permissions"] = json!(["terminal"]);
    let (root, cx, _) = screen(app, json!([plugin]));
    let sent = root.update(cx, |root, cx| {
        let machines = &mut root.live_mut().unwrap().machines;
        machines.list[0].can_terminal = true;
        machines.server = Some(serde_json::from_value(json!({"pluginApi": "2.0"})).unwrap());
        connect_to(root, embed_tests::KINDS.to_vec(), cx)
    });
    redraw(&root, cx);
    (root, cx, sent)
}

/// Opens the panel of p by its button over the session: the render asked for.
fn opens(root: &Entity<Root>, sent: &impl Fn() -> Option<Value>, cx: &mut VisualTestContext) -> Value {
    let button = cx.debug_bounds("meta-plugin-p-panel").expect("the button is drawn");
    part_tests::click(root, button, cx);
    next(sent, "plugin.view.render")
}

/// Answers the render `wire` with `parts` of the `revision`.
fn has(root: &Entity<Root>, wire: &Value, revision: u32, parts: &[Value], cx: &mut VisualTestContext) {
    let message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": revision,
        "tree": tree("画面", parts)});
    says(root, message, cx);
    redraw(root, cx);
}

/// A terminal of the session `id`, as the `revision` has it.
fn shell(revision: u32, id: &str) -> Value {
    let session = json!({"machine": "m1", "sessionId": id});
    let val = if revision == 1 {
        session
    } else {
        json!({"session": session})
    };
    part("t", "terminal", val)
}

/// The field `key`, to be typed in at once.
fn at_once(key: &str) -> Value {
    typing_tests::field(key, json!({"autofocus": true}))
}

/// The shell of the terminal drawn for the session `id` opens, as `terminal`.
fn shell_opens(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    (id, terminal): (&str, &str),
    cx: &mut VisualTestContext,
) {
    let open = next(sent, "terminal.open");
    assert_eq!(open["sessionId"], id);
    says(
        root,
        json!({"type": "terminal.opened", "requestId": open["requestId"], "machine": "m1", "terminal": terminal}),
        cx,
    );
    redraw(root, cx);
}

/// The terminal typed in next, and what.
fn typed(sent: &impl Fn() -> Option<Value>) -> (String, String) {
    let wire = next(sent, "terminal.input");
    let of = |name: &str| wire[name].as_str().unwrap().to_owned();
    (of("terminal"), of("data"))
}

fn in_terminal(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update_in(cx, |root, window, cx| root.terminal_focused(window, cx))
}

/// What is written to the session's agent.
fn message(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned())
}

fn to_message_box(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
    redraw(root, cx);
}

/// The session s1 goes on as s9 after /clear.
fn cleared(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[0];
        session.session_id = "s9".into();
        session.previous_session_ids = vec!["s1".into()];
        root.follow_cleared(cx);
    });
    redraw(root, cx);
    assert_eq!(route(root, cx), on_session("m1", "s9"));
}

/// The terminal of the panel opened by its button is typed in as it comes, not pressed, also after a tree without it.
#[gpui::test]
fn the_terminal_of_a_panel_opened_is_typed_in_as_it_comes(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, 2, &[], cx);
    assert!(!in_terminal(&root, cx));
    let view = view_of(&root, &first, cx);
    invalidate(&root, &view, cx);
    has(
        &root,
        &next(&sent, "plugin.view.render"),
        2,
        &[shell(2, "s1"), button("押す", "go")],
        cx,
    );
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    cx.simulate_input("l");
    assert_eq!(typed(&sent), ("t1".into(), "l".into()));
    assert_eq!(message(&root, cx), "");
}

/// A device used by touch has no keyboard up for that.
#[gpui::test]
fn no_keyboard_comes_up_for_a_terminal_not_touched(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    touch::set_for_test(true);
    has(&root, &first, 2, &[shell(2, "s1")], cx);
    let view = view_of(&root, &first, cx);
    let panel = view.read_with(cx, |view, _| {
        let shells = view.kept.shells.borrow();
        shells.values().next().expect("a terminal").panel.clone()
    });
    let takes = cx.update(|window, cx| panel.update(cx, |panel, cx| panel.accepts_text_input(window, cx)));
    let has_keys = in_terminal(&root, cx);
    touch::set_for_test(false);
    assert_eq!((has_keys, takes), (true, false));
}

/// What is typed in the terminal goes on to that of the id /clear gave the session, and never to the agent: with a view
/// that goes on, and with one of the first parts, which is made anew.
fn typed_on_as_cleared(app: &mut TestAppContext, revision: u32) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, revision, &[shell(revision, "s1")], cx);
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    cx.simulate_input("a");
    assert_eq!(typed(&sent), ("t1".into(), "a".into()));

    cleared(&root, cx);
    cx.simulate_input("b");
    let again = next(&sent, "plugin.view.render");
    assert_eq!(again["view"]["sessionId"], "s9");
    assert_eq!(again["instance"] == first["instance"], revision == 2);
    has(&root, &again, revision, &[shell(revision, "s9")], cx);
    shell_opens(&root, &sent, ("s9", "t2"), cx);
    cx.simulate_input("c");
    assert_eq!(typed(&sent), ("t2".into(), "c".into()));
    assert_eq!(message(&root, cx), "");
}

#[gpui::test]
fn the_terminal_is_typed_in_on_as_its_session_is_cleared(app: &mut TestAppContext) {
    typed_on_as_cleared(app, 2);
}

#[gpui::test]
fn so_is_that_of_a_view_of_the_first_parts(app: &mut TestAppContext) {
    typed_on_as_cleared(app, 1);
}

/// So it is with a tree without a terminal in between.
#[gpui::test]
fn the_terminal_is_typed_in_on_after_a_tree_without_it(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, 2, &[shell(2, "s1")], cx);
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    cleared(&root, cx);
    has(&root, &next(&sent, "plugin.view.render"), 2, &[], cx);
    cx.simulate_input("b");
    assert_eq!(message(&root, cx), "");
    let view = view_of(&root, &first, cx);
    invalidate(&root, &view, cx);
    has(&root, &next(&sent, "plugin.view.render"), 2, &[shell(2, "s9")], cx);
    shell_opens(&root, &sent, ("s9", "t2"), cx);
    cx.simulate_input("c");
    assert_eq!(typed(&sent), ("t2".into(), "c".into()));
}

/// Gone to the message box before the terminal came, before /clear, or with the panel to another session, the person
/// types on there.
#[gpui::test]
fn a_terminal_does_not_take_the_keys_from_the_message_box(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    to_message_box(&root, cx);
    has(&root, &first, 2, &[shell(2, "s1")], cx);
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    cx.simulate_input("x");
    assert_eq!((message(&root, cx).as_str(), in_terminal(&root, cx)), ("x", false));

    cleared(&root, cx);
    has(&root, &next(&sent, "plugin.view.render"), 2, &[shell(2, "s9")], cx);
    shell_opens(&root, &sent, ("s9", "t2"), cx);
    cx.simulate_input("y");
    assert_eq!((message(&root, cx).as_str(), in_terminal(&root, cx)), ("xy", false));

    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    let other = next(&sent, "plugin.view.render");
    assert_eq!(other["view"]["sessionId"], "s2");
    has(&root, &other, 2, &[shell(2, "s2")], cx);
    shell_opens(&root, &sent, ("s2", "t3"), cx);
    cx.simulate_input("z");
    assert_eq!((message(&root, cx).as_str(), in_terminal(&root, cx)), ("z", false));
}

/// Nor from another control of its view.
#[gpui::test]
fn a_terminal_does_not_take_the_keys_from_a_button(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, 2, &[button("押す", "go")], cx);
    let view = view_of(&root, &first, cx);
    let id = format!("button-{}", kept_by(&view, "go", cx));
    let focus = cx.update(|_, cx| view.read(cx).stops.get(id, cx));
    cx.update(|window, cx| window.focus(&focus, cx));
    redraw(&root, cx);
    invalidate(&root, &view, cx);
    has(
        &root,
        &next(&sent, "plugin.view.render"),
        2,
        &[button("押す", "go"), shell(2, "s1")],
        cx,
    );
    assert!(cx.update(|window, _| focus.is_focused(window)));
}

/// 4rtofl/Gasho.GPUI#853 (13): nor does a question of the agent's take the keys from the terminal: what is typed next,
/// Space and Enter too, goes to the shell, and does not answer.
#[gpui::test]
fn a_question_does_not_take_the_keys_from_a_terminal(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, 2, &[shell(2, "s1")], cx);
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    cx.simulate_input("l");
    assert_eq!(typed(&sent), ("t1".into(), "l".into()));

    asks_a_question(&root, cx);
    assert!(in_terminal(&root, cx));
    for (key, data) in [("s", "s"), ("space", " "), ("enter", "\r")] {
        cx.simulate_keystrokes(key);
        assert_eq!(typed(&sent), ("t1".into(), data.into()));
    }
    redraw(&root, cx);
    assert!(in_terminal(&root, cx));
    leaves_unanswered(&root, cx);
}

/// 4rtofl/Gasho.GPUI#853 (15): nor does a field to be typed in at once that appears take the keys from the terminal.
#[gpui::test]
fn a_field_that_appears_does_not_take_the_keys_from_a_terminal(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, 2, &[shell(2, "s1")], cx);
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    cx.simulate_input("a");
    assert_eq!(typed(&sent), ("t1".into(), "a".into()));

    let view = view_of(&root, &first, cx);
    invalidate(&root, &view, cx);
    let again = next(&sent, "plugin.view.render");
    has(&root, &again, 2, &[shell(2, "s1"), at_once("f")], cx);
    redraw(&root, cx);
    cx.simulate_input("b");
    assert_eq!(typed(&sent), ("t1".into(), "b".into()));
    assert_eq!(typing_tests::typed(&view, "f", cx), "");
}

/// So with the terminal of the app's own, beside the conversation.
#[gpui::test]
fn a_field_that_appears_does_not_take_the_keys_from_the_app_s_terminal(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, tree("画面", &[]), cx);
    root.update_in(cx, |root, window, cx| root.open_terminal(TERMINAL_TEST, window, cx));
    redraw(&root, cx);
    assert!(in_terminal(&root, cx));
    invalidate(&root, &view, cx);
    has(&root, &next(&sent, "plugin.view.render"), 2, &[at_once("f")], cx);
    redraw(&root, cx);
    assert!(in_terminal(&root, cx));
    assert!(!typing_tests::focused(&view, "f", cx));
}

/// One that comes with a terminal, neither typed in before, has the keys.
#[gpui::test]
fn a_field_that_comes_with_a_terminal_is_typed_in(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let first = opens(&root, &sent, cx);
    has(&root, &first, 2, &[shell(2, "s1"), at_once("f")], cx);
    redraw(&root, cx);
    let view = view_of(&root, &first, cx);
    assert!(typing_tests::focused(&view, "f", cx) && !in_terminal(&root, cx));
}

/// 4rtofl/Gasho.GPUI#853 (14): nor does a panel that a plugin opens.
#[gpui::test]
fn a_panel_a_plugin_opens_does_not_take_the_keys_from_a_terminal(app: &mut TestAppContext) {
    let (root, cx, sent) = with_shells(app);
    let mut plugin = placed("p", on_m1());
    plugin["manifest"]["wasm"]["permissions"] = json!(["terminal"]);
    plugin["manifest"]["wasm"]["contributes"]["answerSelection"] = json!([{"id": "v", "label": "p の画面"}]);
    root.update(cx, |root, _| {
        root.live_mut().unwrap().machines.plugins = serde_json::from_value(json!([plugin])).unwrap();
    });
    let view = in_bubble(&root, "p", cx);
    has(&root, &next(&sent, "plugin.view.render"), 2, &[shell(2, "s1")], cx);
    shell_opens(&root, &sent, ("s1", "t1"), cx);
    let host = cx.debug_bounds("terminal-host").expect("the terminal is drawn");
    part_tests::click(&root, host, cx);
    assert!(in_terminal(&root, cx));

    let key = view.read_with(cx, |view, _| view.key.clone());
    let open = json!({"type": "open-panel", "panel": "more", "params": {}});
    root.update(cx, |root, cx| root.do_on_screen(&key, &[open], cx));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(root.read_with(
        cx,
        |root, _| matches!(&root.panel, SidePanel::Plugin(at) if at.id == "more")
    ));
    cx.simulate_input("l");
    assert_eq!(typed(&sent), ("t1".into(), "l".into()));
}
