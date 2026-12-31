// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The terminal beside the conversation from its opening to its closing, with a gasho-hub that hears what is sent and
//! answers when the test says (4rtofl/Gasho.Epic#2030): whose an answer is once the panel was closed, opened again or
//! the connection lost. With a terminal in a plugin's view besides, in `plugin_view/tests/two_terminals.rs`.

use std::time::Duration;

use gasho_gpui::terminal::{Size, Status};
use gasho_gpui::ws;
use gpui::{Entity, EntityInputHandler, Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::builtin_plugins::TERMINAL_TEST;
use super::parts::window_for_test;
use super::sidebar::heading::tests::connect_to;
use super::tests::{hub_event, root_for_test};
use super::{Root, terminal};

const KINDS: [&str; 5] = [
    "terminal.open",
    "terminal.input",
    "terminal.resize",
    "terminal.close",
    "terminal.end",
];

/// How long an answer to `terminal.open` is waited for.
const NO_ANSWER: Duration = Duration::from_secs(20);

/// The working servers m1, whose sessions are s1 and s2, and m2, and the plugin that opens terminals.
fn snapshot() -> Value {
    let session = |id: &str| json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle"});
    json!({
        "type": "snapshot",
        "machines": [
            {"id": "m1", "name": "box", "connected": true, "canTerminal": true, "sessions": [session("s1"), session("s2")]},
            {"id": "m2", "name": "other", "connected": true, "canTerminal": true, "sessions": []}
        ],
        "server": {"pluginApi": "1.22"},
        "plugins": [{"id": TERMINAL_TEST.id(), "enabled": true, "manifest": {
            "id": TERMINAL_TEST.id(), "name": "端末", "version": "1.0.0", "api": TERMINAL_TEST.api(),
            "permissions": ["terminal"]}}]
    })
}

/// The session s1 on m1, not connected to a gasho-hub yet.
fn unconnected(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| super::anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    says(&root, snapshot(), cx);
    (root, cx)
}

/// The same with a gasho-hub, and what is sent to it of [`KINDS`].
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx) = unconnected(app);
    let sent = root.update(cx, |root, cx| connect_to(root, KINDS.to_vec(), cx));
    (root, cx, sent)
}

fn takes(root: &Entity<Root>, event: ws::Event, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.ws_event(event, cx));
    settle(root, cx);
}

fn says(root: &Entity<Root>, message: Value, cx: &mut VisualTestContext) {
    takes(root, hub_event(message), cx);
}

/// Drawn until the terminal is told the size it is drawn at.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn opens(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update_in(cx, |root, window, cx| root.open_terminal(TERMINAL_TEST, window, cx));
    settle(root, cx);
}

fn closes(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.close_panel(cx));
    settle(root, cx);
}

/// The next message sent, which is of `kind`.
#[track_caller]
fn next(sent: &impl Fn() -> Option<Value>, kind: &str) -> Value {
    let wire = sent().unwrap_or_else(|| panic!("{kind} is sent"));
    assert_eq!(wire["type"], kind, "{wire}");
    wire
}

/// gasho-hub opened what `request` asked for, as `terminal`.
fn opened(request: &Value, terminal: &str) -> Value {
    json!({"type": "terminal.opened", "requestId": request["requestId"], "machine": request["machine"],
        "terminal": terminal})
}

fn output(terminal: &str, data: &str) -> Value {
    json!({"type": "terminal.output", "terminal": terminal, "data": data})
}

fn panel(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<terminal::Panel> {
    root.read_with(cx, |root, cx| root.dock.read(cx).terminal.clone().expect("a terminal"))
}

/// What the terminal on the screen is: `read` of it.
fn of_it<T>(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    read: impl FnOnce(&gasho_gpui::terminal::Terminal) -> T,
) -> T {
    panel(root, cx).read_with(cx, |panel, cx| read(panel.own.get(cx).expect("on the screen")))
}

fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    of_it(root, cx, |terminal| terminal.screen().contents())
}

/// gasho-hub's ID of the terminal on the screen, once it is open.
fn open_as(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    of_it(root, cx, |terminal| terminal.id().map(str::to_owned))
}

/// Why it did not open.
fn failed(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    of_it(root, cx, |terminal| match &terminal.status {
        Status::Failed(why) => Some(why.clone()),
        _ => None,
    })
}

fn is_opening(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    of_it(root, cx, |terminal| matches!(terminal.status, Status::Opening { .. }))
}

/// 「開き直す」 pressed.
fn again(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let button = cx.debug_bounds("terminal-retry").expect("「開き直す」 is drawn");
    cx.simulate_click(button.center(), Modifiers::none());
    settle(root, cx);
}

// 完了の条件 1: the panel closed and opened again before the answer to the first.
#[gpui::test]
fn the_answer_to_a_terminal_closed_and_opened_again_is_closed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let first = next(&sent, "terminal.open");
    closes(&root, cx);
    opens(&root, cx);
    let second = next(&sent, "terminal.open");
    assert_ne!(first["requestId"], second["requestId"]);

    says(&root, opened(&first, "late"), cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "late");
    assert!(is_opening(&root, cx), "the one on the screen waits for its own answer");
    says(&root, output("late", "stale"), cx);
    says(&root, opened(&second, "t2"), cx);
    says(&root, output("t2", "$ now"), cx);
    assert_eq!(open_as(&root, cx).as_deref(), Some("t2"));
    assert_eq!(shown(&root, cx).trim_end(), "$ now");
    assert_eq!(sent(), None);
}

// 完了の条件 1: that answer comes after the second one's.
#[gpui::test]
fn the_answer_to_a_terminal_closed_leaves_the_one_open_now_as_it_is(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let first = next(&sent, "terminal.open");
    closes(&root, cx);
    opens(&root, cx);
    let second = next(&sent, "terminal.open");
    says(&root, opened(&second, "t2"), cx);
    says(&root, output("t2", "$ now"), cx);

    says(&root, opened(&first, "late"), cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "late");
    says(&root, output("late", "stale"), cx);
    says(&root, json!({"type": "terminal.exit", "terminal": "late"}), cx);
    assert_eq!(open_as(&root, cx).as_deref(), Some("t2"));
    assert_eq!(shown(&root, cx).trim_end(), "$ now");
    cx.simulate_input("l");
    let typed = next(&sent, "terminal.input");
    assert_eq!((&typed["terminal"], &typed["data"]), (&json!("t2"), &json!("l")));
}

#[gpui::test]
fn the_answer_to_a_terminal_no_longer_on_the_screen_is_closed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let request = next(&sent, "terminal.open");
    closes(&root, cx);
    assert_eq!(sent(), None, "gasho-hub gives its ID only as it answers");
    says(&root, opened(&request, "late"), cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "late");
}

#[gpui::test]
fn an_answer_from_another_working_server_is_closed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let mut request = next(&sent, "terminal.open");
    let own = opened(&request, "t1");
    request["machine"] = json!("m2");
    says(&root, opened(&request, "elsewhere"), cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "elsewhere");
    assert!(is_opening(&root, cx));
    says(&root, own, cx);
    assert_eq!(open_as(&root, cx).as_deref(), Some("t1"));
}

#[gpui::test]
fn a_terminal_is_asked_for_once_and_what_was_done_meanwhile_is_sent_as_it_opens(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let request = next(&sent, "terminal.open");
    let asked_at = of_it(&root, cx, |terminal| terminal.size());
    let numbers = |wire: &Value| [&wire["cols"], &wire["rows"]].map(|n| n.as_u64().expect("a number") as u16);
    let [cols, rows] = numbers(&request);
    assert_eq!(Size::new(cols, rows), asked_at, "at the size it is drawn at");
    assert_eq!(
        ["plugin", "machine", "sessionId"].map(|name| request[name].as_str().expect("a text")),
        [TERMINAL_TEST.id(), "m1", "s1"]
    );

    cx.simulate_input("ls");
    cx.simulate_resize(size(px(1400.), px(700.)));
    settle(&root, cx);
    assert_eq!(sent(), None);
    let now = of_it(&root, cx, |terminal| terminal.size());
    assert_ne!(now, asked_at);
    says(&root, opened(&request, "t1"), cx);
    let [cols, rows] = numbers(&next(&sent, "terminal.resize"));
    assert_eq!(Size::new(cols, rows), now);
    let typed = next(&sent, "terminal.input");
    assert_eq!((&typed["terminal"], &typed["data"]), (&json!("t1"), &json!("ls")));

    // The button that ends the shell came over it, and took a little of its height.
    let [cols, rows] = numbers(&next(&sent, "terminal.resize"));
    assert_eq!(Size::new(cols, rows), of_it(&root, cx, |terminal| terminal.size()));
    cx.simulate_resize(size(px(1400.), px(900.)));
    settle(&root, cx);
    let [cols, rows] = numbers(&next(&sent, "terminal.resize"));
    assert_eq!(Size::new(cols, rows), of_it(&root, cx, |terminal| terminal.size()));
    assert_eq!(sent(), None);
}

#[gpui::test]
fn without_an_answer_the_terminal_fails_and_the_one_that_comes_later_is_closed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let first = next(&sent, "terminal.open");
    cx.executor().advance_clock(NO_ANSWER - Duration::from_secs(1));
    settle(&root, cx);
    assert!(is_opening(&root, cx));
    cx.executor().advance_clock(Duration::from_secs(1));
    settle(&root, cx);
    assert_eq!(failed(&root, cx).as_deref(), Some("応答がありませんでした。"));

    again(&root, cx);
    let second = next(&sent, "terminal.open");
    assert_ne!(first["requestId"], second["requestId"]);
    says(&root, opened(&first, "late"), cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "late");
    says(&root, opened(&second, "t2"), cx);
    cx.executor().advance_clock(NO_ANSWER * 2);
    settle(&root, cx);
    assert_eq!(
        open_as(&root, cx).as_deref(),
        Some("t2"),
        "its time is over once it is answered"
    );
}

#[gpui::test]
fn a_terminal_refused_says_why_until_it_is_opened_again(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let request = next(&sent, "terminal.open");
    let refused = json!({"type": "terminal.opened", "requestId": request["requestId"], "machine": "m1",
        "error": "上限です"});
    says(&root, refused, cx);
    assert_eq!(failed(&root, cx).as_deref(), Some("上限です"));
    says(&root, snapshot(), cx);
    assert_eq!(sent(), None, "not by itself");
    again(&root, cx);
    let request = next(&sent, "terminal.open");
    says(&root, opened(&request, "t1"), cx);
    assert_eq!(open_as(&root, cx).as_deref(), Some("t1"));
}

#[gpui::test]
fn a_terminal_that_cannot_be_asked_for_says_why(app: &mut TestAppContext) {
    let (root, cx) = unconnected(app);
    opens(&root, cx);
    let why = gasho_gpui::state::not_connected().to_string();
    assert_eq!(failed(&root, cx), Some(why));
}

/// The connection to gasho-hub lost and made again: the terminal is opened again once the working servers are known,
/// with its screen as it was until the shell draws it again; what was being converted is gone.
#[gpui::test]
fn the_terminal_is_opened_again_on_the_next_connection(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    opens(&root, cx);
    let request = next(&sent, "terminal.open");
    says(&root, opened(&request, "t1"), cx);
    says(&root, output("t1", "$ before"), cx);
    let terminal = panel(&root, cx);
    terminal.update_in(cx, |panel, window, cx| {
        panel.replace_and_mark_text_in_range(None, "にほん", None, window, cx);
    });

    takes(
        &root,
        ws::Event::Reconnecting {
            error: "切れた".into()
        },
        cx,
    );
    let marked = terminal.update_in(cx, |panel, window, cx| panel.marked_text_range(window, cx));
    assert_eq!(marked, None);
    assert_eq!(shown(&root, cx).trim_end(), "$ before");
    cx.simulate_input("x");
    takes(&root, ws::Event::Connected, cx);
    assert_eq!(sent(), None, "the working servers are not known yet");

    says(&root, snapshot(), cx);
    let again = next(&sent, "terminal.open");
    assert_eq!(again["sessionId"], "s1");
    assert_ne!(again["requestId"], request["requestId"]);
    says(&root, output("t1", "stale"), cx);
    assert_eq!(shown(&root, cx).trim_end(), "$ before");
    says(&root, opened(&again, "t2"), cx);
    assert_eq!(sent(), None, "what was typed meanwhile is gone");
    let redrawn = json!({"type": "terminal.output", "terminal": "t2", "data": "$ after", "reset": true});
    says(&root, redrawn, cx);
    assert_eq!(shown(&root, cx).trim_end(), "$ after");
    assert_eq!(panel(&root, cx), terminal, "the same terminal goes on");
}

/// The panel closed, another opened in its place, or another session: the shell goes on without the terminal. 「シェルを
/// 終了」 ends it.
#[gpui::test]
fn the_terminal_is_closed_as_it_goes_and_its_button_ends_the_shell(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let open = |terminal: &str, cx: &mut VisualTestContext| {
        opens(&root, cx);
        let request = next(&sent, "terminal.open");
        says(&root, opened(&request, terminal), cx);
    };
    open("t1", cx);
    closes(&root, cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "t1");

    open("t2", cx);
    root.update(cx, |root, cx| root.open_graph(None, cx));
    assert_eq!(next(&sent, "terminal.close")["terminal"], "t2");

    open("t3", cx);
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    assert_eq!(next(&sent, "terminal.close")["terminal"], "t3");

    open("t4", cx);
    let button = cx.debug_bounds("terminal-end").expect("the button is drawn").center();
    cx.simulate_click(button, Modifiers::none());
    assert_eq!(next(&sent, "terminal.end")["terminal"], "t4");
    says(&root, json!({"type": "terminal.exit", "terminal": "t4", "code": 0}), cx);
    closes(&root, cx);
    assert_eq!(sent(), None, "nothing is left to close");
}
