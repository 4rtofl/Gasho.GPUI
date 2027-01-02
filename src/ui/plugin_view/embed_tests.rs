// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a view holds of the app's own (terminals, conversations, the rows of sessions and worktrees), and the parts
//! things are dragged to (4rtofl/Gasho.GPUI#841).

use std::cell::Cell;
use std::rc::Rc;

use gasho_gpui::state::ServerInfo;
use gasho_gpui::ws;
use gpui::{
    Bounds, ClipboardItem, Entity, EntityInputHandler, Focusable, Modifiers, MouseButton, Pixels, Point,
    TestAppContext, VisualTestContext, point, px,
};
use serde_json::{Value, json};

use super::super::detail::layer_tests::Written;
use super::super::sidebar::heading::tests::connect_to;
use super::super::tab_stops::session_tests::redraw;
use super::super::{Root, Route, terminal, trial};
use super::PluginView;
use super::part_tests::{click, column, event, of, part, showing, shows, text};
use super::tests::{bubble_open, control, draws, kept_by, opened, place_wide, says, window, written};

pub(super) const KINDS: [&str; 10] = [
    "plugin.view.render",
    "plugin.view.event",
    "terminal.open",
    "terminal.input",
    "terminal.close",
    "terminal.end",
    "transcript.watch",
    "transcript.get",
    "session.input",
    "session.interrupt",
];

/// A window on the session s1 of the working server m1, which has the session s2 in a worktree besides, with the plugin
/// p, which may open terminals and send to sessions; and what is sent to gasho-hub of [`KINDS`].
pub(super) fn embedding(
    app: &mut TestAppContext,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx, _) = window(app);
    let sent = root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        let machine = &mut live.machines.list[0];
        machine.can_terminal = true;
        machine.sessions[0].status = serde_json::from_value(json!("idle")).unwrap();
        machine.sessions.push(
            serde_json::from_value(
                json!({"sessionId": "s2", "cwd": "/app-wt", "status": "waiting", "managed": true,
                "name": "ログインを直す", "agent": "codex",
                "worktree": {"path": "/app-wt", "repo": "/app", "branch": "fix/login"}}),
            )
            .unwrap(),
        );
        live.machines.plugins = serde_json::from_value(json!([{"id": "p", "enabled": true,
            "daemon": {"m1": {"state": "running", "wasm": true}},
            "manifest": {"id": "p", "name": "p", "version": "1.0.0", "api": "1.21",
                "wasm": {"api": "2.0", "daemon": "daemon.wasm", "permissions": ["terminal", "session.input"],
                    "contributes": {"answerSelection": [{"id": "v", "label": "p の画面"}]}}}}]))
        .unwrap();
        live.machines.server = Some(ServerInfo {
            plugin_api: Some("2.0".into()),
            ..serde_json::from_value(json!({})).unwrap()
        });
        let sent = connect_to(root, KINDS.to_vec(), cx);
        // The session open is watched from the first.
        root.live_mut().unwrap().sync_watch();
        sent
    });
    redraw(&root, cx);
    while sent().is_some() {}
    (root, cx, sent)
}

/// The next message of `kind` sent.
pub(super) fn next(sent: &impl Fn() -> Option<Value>, kind: &str) -> Value {
    loop {
        let wire = sent().unwrap_or_else(|| panic!("{kind} is sent"));
        if wire["type"] == kind {
            return wire;
        }
    }
}

fn session_ref(id: &str) -> Value {
    json!({"machine": "m1", "sessionId": id})
}

pub(super) fn on_session(key: &str, tag: &str, id: &str) -> Value {
    part(key, tag, session_ref(id))
}

pub(super) fn message_input(key: &str, id: &str) -> Value {
    part(
        key,
        "message-input",
        json!({"session": session_ref(id), "placeholder": "続けて頼む"}),
    )
}

fn terminal_of(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<terminal::Panel> {
    root.read_with(cx, |root, _| {
        trial::plugin_terminals(root).next().expect("a terminal").0.clone()
    })
}

/// The bubble on a view with a terminal of s2, whose shell is open.
pub(super) fn with_terminal(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let view = showing(root, sent, of(&[on_session("t", "terminal", "s2")]), cx);
    let open = next(sent, "terminal.open");
    assert_eq!(
        (&open["plugin"], &open["machine"], &open["sessionId"]),
        (&json!("p"), &json!("m1"), &json!("s2"))
    );
    says(
        root,
        json!({"type": "terminal.opened", "requestId": open["requestId"], "machine": "m1", "terminal": "t1"}),
        cx,
    );
    view
}

/// 4rtofl/Gasho.GPUI#841 (1): a view's terminal shows what the shell its plugin opened prints, and what is typed in it,
/// by an IME too, goes to the shell.
#[gpui::test]
fn a_view_s_terminal_shows_its_shell_and_takes_what_is_typed(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = with_terminal(&root, &sent, cx);
    says(
        &root,
        json!({"type": "terminal.output", "terminal": "t1", "data": "$ hello"}),
        cx,
    );
    let panel = terminal_of(&root, cx);
    let shown = panel.read_with(cx, |panel, cx| panel.shown(cx));
    assert!(shown.contains("$ hello"), "{shown}");

    let host = cx.debug_bounds("terminal-host").expect("it is drawn");
    click(&root, host, cx);
    assert!(root.update_in(cx, |root, window, cx| root.terminal_focused(window, cx)));
    cx.simulate_input("l");
    let typed = next(&sent, "terminal.input");
    assert_eq!((&typed["terminal"], &typed["data"]), (&json!("t1"), &json!("l")));
    cx.update(|window, cx| {
        panel.update(cx, |panel, cx| {
            panel.replace_and_mark_text_in_range(None, "にほん", None, window, cx);
            panel.replace_text_in_range(None, "日本", window, cx);
        });
    });
    assert_eq!(next(&sent, "terminal.input")["data"], "日本");
    let own = root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned());
    assert_eq!(own, "", "the message box has none of it");

    // The same terminal goes on as its view is drawn again, and is left once the view has none.
    shows(&root, &view, &sent, of(&[on_session("t", "terminal", "s2")]), cx);
    assert_eq!(terminal_of(&root, cx), panel);
    shows(&root, &view, &sent, of(&[text("x", "なし")]), cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "t1");
}

/// 4rtofl/Gasho.GPUI#1290's 完了の条件 4: as the terminal beside the conversation; the bubble its view is in stays.
#[gpui::test]
fn a_view_s_terminal_has_the_menu_too(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    with_terminal(&root, &sent, cx);
    let wrote = json!({"type": "terminal.output", "terminal": "t1", "data": "hello world"});
    says(&root, wrote, cx);
    let panel = terminal_of(&root, cx);
    let host = cx.debug_bounds("terminal-host").expect("it is drawn");
    // Near the right edge, for the menu to go out of the bubble.
    let at = point(host.right() - px(40.), host.top() + px(40.));
    let opens = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        redraw(&root, cx);
        assert!(cx.debug_bounds("context-menu").is_some());
        assert!(!root.update_in(cx, |root, window, cx| root.terminal_focused(window, cx)));
    };
    let closed = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.menu.is_none()));
        assert!(bubble_open(&root, cx));
        assert!(root.update_in(cx, |root, window, cx| root.terminal_focused(window, cx)));
    };
    panel.update(cx, |panel, cx| {
        panel.own.change(cx, |terminal| terminal.select(0, 0, 2));
    });

    opens(cx);
    let copy = cx.debug_bounds("menu-terminal-copy").expect("it is drawn").center();
    cx.simulate_click(copy, Modifiers::none());
    closed(cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("hello"));
    assert!(panel.read_with(cx, |panel, cx| panel.has_selection(cx)));

    opens(cx);
    cx.simulate_keystrokes("escape");
    closed(cx);

    cx.write_to_clipboard(ClipboardItem::new_string("x\ny".into()));
    opens(cx);
    cx.simulate_keystrokes("down down enter");
    closed(cx);
    let pasted = next(&sent, "terminal.input");
    assert_eq!((&pasted["terminal"], &pasted["data"]), (&json!("t1"), &json!("x\ry")));
}

/// 4rtofl/Gasho.GPUI#841 (2): the end of its shell is said.
#[test]
fn a_view_s_terminal_says_its_shell_ended() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    with_terminal(&root, &sent, cx);
    says(&root, json!({"type": "terminal.exit", "terminal": "t1", "code": 0}), cx);
    redraw(&root, cx);
    assert!(written.drew("シェルが終了しました（終了コード 0）。"));
}

pub(super) fn said(uuid: &str, role: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

pub(super) fn page(session: &str, entries: &[Value], start: usize, total: usize) -> Value {
    json!({"type": "transcript.page", "machine": "m1", "sessionId": session, "entries": entries, "start": start,
        "total": total})
}

/// 4rtofl/Gasho.GPUI#841 (3): a view's transcript shows the conversation of its session, and what is said since; its
/// older pages are read as the person scrolls up to them.
#[test]
fn a_view_s_transcript_shows_its_session_s_conversation_as_it_grows() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    showing(&root, &sent, of(&[on_session("c", "transcript", "s2")]), cx);
    let watch = next(&sent, "transcript.watch");
    let watched: Vec<_> = (watch["sessions"].as_array().unwrap().iter())
        .map(|session| session["sessionId"].as_str().unwrap().to_owned())
        .collect();
    assert!(watched.contains(&"s2".to_owned()), "{watched:?}");
    let get = next(&sent, "transcript.get");
    assert_eq!((&get["sessionId"], &get["before"]), (&json!("s2"), &Value::Null));
    let entries = [said("u", "user", "直して"), said("a", "assistant", "直しました")];
    says(&root, page("s2", &entries, 7, 9), cx);
    redraw(&root, cx);
    assert!(written.drew("直して") && written.drew("直しました"));

    // All of it fits: the page before it is read at once.
    let get = next(&sent, "transcript.get");
    assert_eq!((&get["sessionId"], &get["before"]), (&json!("s2"), &json!(7)));
    says(&root, page("s2", &[said("o", "user", "前の頼み")], 0, 9), cx);
    redraw(&root, cx);
    assert!(written.drew("前の頼み"));

    written.clear();
    says(
        &root,
        json!({"type": "transcript.append", "machine": "m1", "sessionId": "s2",
            "entries": [said("b", "assistant", "試しました")]}),
        cx,
    );
    redraw(&root, cx);
    assert!(written.drew("試しました"));
}

/// What was read of a conversation stays read as its part draws the view again: it is not shown as it is written.
#[test]
fn a_conversation_drawn_again_is_not_read_again() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let tree = of(&[on_session("c", "transcript", "s2")]);
    let view = showing(&root, &sent, tree.clone(), cx);
    next(&sent, "transcript.get");
    says(&root, page("s2", &[said("a", "assistant", "# 結果")], 0, 1), cx);
    redraw(&root, cx);
    assert!(written.drew("結果"));
    while sent().is_some() {}
    view.read_with(cx, |view, _| view.kept.slow.set(true));
    shows(&root, &view, &sent, tree, cx);
    assert!(!written.drew("# 結果"));
}

fn typed(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| view.fields()[0].read(cx).text().to_owned())
}

/// 4rtofl/Gasho.GPUI#841 (4): what is sent from a view's message box goes to its session, and the box is empty; it comes
/// back with why when it could not be sent.
#[test]
fn a_view_s_message_box_sends_to_its_session() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    // 4rtofl/Gasho.Epic#998: the app does not end over what is written and not sent.
    let unsent = |cx: &mut VisualTestContext| view.read_with(cx, |view, cx| view.written(cx));
    assert!(!unsent(cx));
    cx.simulate_input("進めて");
    assert!(unsent(cx));
    cx.simulate_keystrokes("enter");
    let wire = next(&sent, "session.input");
    assert_eq!(
        (&wire["machine"], &wire["sessionId"], &wire["text"], &wire["via"]),
        (&json!("m1"), &json!("s2"), &json!("進めて"), &json!("p"))
    );
    assert_eq!(typed(&view, cx), "");
    assert!(!unsent(cx), "sent");
    says(&root, answer(&wire, json!({"ok": true})), cx);
    assert_eq!(typed(&view, cx), "");

    cx.simulate_input("もう一つ");
    cx.simulate_keystrokes("enter");
    let wire = next(&sent, "session.input");
    says(
        &root,
        answer(&wire, json!({"ok": false, "error": "受け取れません"})),
        cx,
    );
    redraw(&root, cx);
    assert_eq!(typed(&view, cx), "もう一つ");
    assert!(unsent(cx), "it came back");
    assert!(written.drew("受け取れません"));
}

/// 4rtofl/Gasho.GPUI#841 (4), as 4rtofl/Gasho.Epic#1561 has it of a session's own box: one the connection ended before
/// the answer of may have been sent. It is said so, and neither comes back to the box by itself nor is sent again.
#[gpui::test]
fn a_message_with_no_answer_is_said_to_be_sent_or_not(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    cx.simulate_input("進めて");
    cx.simulate_keystrokes("enter");
    next(&sent, "session.input");
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
    });
    redraw(&root, cx);
    assert_eq!(typed(&view, cx), "");
    assert!(cx.debug_bounds("plugin-view-bubble").is_some());
    root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx));
    redraw(&root, cx);
    assert_eq!(typed(&view, cx), "");
    let again = std::iter::from_fn(&sent).find(|wire| wire["type"] == "session.input");
    assert_eq!(again, None);
}

/// The view goes to the message box of the session `id`.
fn goes_to(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    sent: &impl Fn() -> Option<Value>,
    id: &str,
    cx: &mut VisualTestContext,
) {
    while sent().is_some() {}
    shows(root, view, sent, of(&[message_input("i", id)]), cx);
}

/// `text` is sent from its message box: what gasho-hub is sent.
fn sends(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    sent: &impl Fn() -> Option<Value>,
    text: &str,
    cx: &mut VisualTestContext,
) -> Value {
    let at = control(view, "field", "i", cx);
    click(root, at, cx);
    cx.simulate_input(text);
    cx.simulate_keystrokes("enter");
    let wire = next(sent, "session.input");
    assert_eq!(wire["text"], text);
    wire
}

/// What was sent as `wire` is answered with `result`.
fn answers(root: &Entity<Root>, wire: &Value, result: Value, cx: &mut VisualTestContext) {
    let message = json!({"type": "command.result", "machine": "m1", "requestId": wire["requestId"], "result": result});
    says(root, message, cx);
    redraw(root, cx);
}

fn refused() -> Value {
    json!({"ok": false, "error": "受け取れません"})
}

/// The messages sent in the conversation it shows, and whether each was taken; and what it says came of them.
fn talk(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> (Vec<(String, bool)>, Option<String>) {
    view.read_with(cx, |view, _| view.kept.talk.borrow().as_ref().unwrap().sent_for_test())
}

fn waiting(text: &str) -> Vec<(String, bool)> {
    vec![(text.to_owned(), false)]
}

/// 4rtofl/Gasho.GPUI#841 (4): a message refused once the view shows another session is none of that one's: it waits in
/// its own box, and a notice says why.
#[test]
fn a_message_refused_once_another_session_is_shown_waits_in_its_own_box() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    let first = sends(&root, &view, &sent, "一", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    let second = sends(&root, &view, &sent, "二", cx);
    assert_eq!(
        (&first["sessionId"], &second["sessionId"]),
        (&json!("s2"), &json!("s1"))
    );
    answers(&root, &first, refused(), cx);
    assert_eq!(talk(&view, cx), (waiting("二"), None));
    assert_eq!(typed(&view, cx), "");
    assert!(written.drew("p：受け取れません"));
    // What waits is kept for all the views together.
    let unsent =
        |cx: &mut VisualTestContext| root.update(cx, |root, cx| root.live_mut().unwrap().plugin_views.written(cx));
    assert!(unsent(cx));

    goes_to(&root, &view, &sent, "s2", cx);
    assert_eq!(typed(&view, cx), "一");
    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(next(&sent, "session.input")["text"], "一");
    assert!(!unsent(cx), "sent");
}

/// 4rtofl/Gasho.GPUI#841 (4): one refused once its session is shown again is back in the box, unless something else is
/// being written there; what was sent since goes on.
#[test]
fn a_message_refused_once_its_session_is_shown_again_is_back_in_the_box() {
    for writing in ["", "書きかけ"] {
        let (written, mut app) = written();
        let (root, cx, sent) = embedding(&mut app);
        let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
        let first = sends(&root, &view, &sent, "一", cx);
        goes_to(&root, &view, &sent, "s1", cx);
        goes_to(&root, &view, &sent, "s2", cx);
        sends(&root, &view, &sent, "二", cx);
        cx.simulate_input(writing);
        answers(&root, &first, refused(), cx);
        let (goes_on, said) = talk(&view, cx);
        assert_eq!(goes_on, waiting("二"));
        let noticed = written.drew("p：受け取れません");
        if writing.is_empty() {
            assert_eq!(typed(&view, cx), "一");
            assert_eq!((said.as_deref(), noticed), (Some("受け取れません"), false));
        } else {
            assert_eq!(typed(&view, cx), writing);
            assert_eq!((said, noticed), (None, true));
        }
    }
}

/// 4rtofl/Gasho.GPUI#841 (4): one taken once the view shows another session is not taken for that one's.
#[gpui::test]
fn a_message_taken_once_another_session_is_shown_is_not_that_one_s(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    let first = sends(&root, &view, &sent, "一", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    let second = sends(&root, &view, &sent, "二", cx);
    answers(&root, &first, json!({"ok": true, "warning": "気をつけて"}), cx);
    assert_eq!(talk(&view, cx), (waiting("二"), None));
    answers(&root, &second, json!({"ok": true}), cx);
    assert_eq!(talk(&view, cx), (vec![("二".into(), true)], None));
}

/// 4rtofl/Gasho.GPUI#841 (4): neither is said under the message box of another session: that one could not be stopped,
/// nor that the connection ended before the answer to what was sent to it.
#[test]
fn what_came_of_a_session_is_not_said_of_the_one_shown_since() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    view.update(cx, |view, cx| view.interrupt(cx));
    let stop = next(&sent, "session.interrupt");
    goes_to(&root, &view, &sent, "s1", cx);
    answers(&root, &stop, json!({"ok": false}), cx);
    assert_eq!(talk(&view, cx), (Vec::new(), None));

    goes_to(&root, &view, &sent, "s2", cx);
    sends(&root, &view, &sent, "一", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
    });
    redraw(&root, cx);
    assert_eq!(talk(&view, cx), (Vec::new(), None));
    assert!(!written.drew("止められませんでした。"));
    assert!(cx.debug_bounds("plugin-view-bubble").is_none());
}

/// 4rtofl/Gasho.GPUI#841 (4): a message refused where its box is no longer shown is not dropped without a word: it is in
/// the box once that is back, and a view closed meanwhile has a notice say why.
#[test]
fn a_message_refused_with_its_box_gone_is_told_of() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    let first = sends(&root, &view, &sent, "一", cx);
    while sent().is_some() {}
    shows(&root, &view, &sent, of(&[on_session("c", "transcript", "s2")]), cx);
    answers(&root, &first, refused(), cx);
    assert!(written.drew("p：受け取れません"));
    goes_to(&root, &view, &sent, "s2", cx);
    assert_eq!(typed(&view, cx), "一");

    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    cx.simulate_keystrokes("enter");
    let again = next(&sent, "session.input");
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!bubble_open(&root, cx));
    answers(&root, &again, json!({"ok": false, "error": "もうありません"}), cx);
    assert!(written.drew("p：もうありません"));
}

/// The session s2 goes on as s9 (`/clear`).
fn clears(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[1];
        session.session_id = "s9".into();
        session.previous_session_ids = vec!["s2".into()];
        root.follow_cleared(cx);
    });
    cx.run_until_parked();
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#861 (6): what is being written in the message box goes on as its session does under the id /clear
/// gave it, before its part draws the view for that and once it has; and is sent to it.
#[gpui::test]
fn what_is_written_in_a_message_box_goes_on_as_its_session_is_cleared(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, of(&[message_input("i", "s2")]), cx);
    let input = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.kept.talk.borrow().as_ref().unwrap().input.clone())
    };
    let before = input(cx);
    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    cx.simulate_input("書きかけ");
    clears(&root, cx);
    assert_eq!(typed(&view, cx), "書きかけ");
    assert!(
        cx.debug_bounds("plugin-view-send").is_some(),
        "the box stays, though its part names the session by the old id"
    );
    // One it drew before it knew, then.
    for id in ["s2", "s9"] {
        goes_to(&root, &view, &sent, id, cx);
        assert_eq!(typed(&view, cx), "書きかけ", "{id}");
        assert!(input(cx) == before, "{id}");
    }
    cx.simulate_keystrokes("enter");
    let wire = next(&sent, "session.input");
    assert_eq!((&wire["sessionId"], &wire["text"]), (&json!("s9"), &json!("書きかけ")));
}

/// 4rtofl/Gasho.GPUI#861 (6): so does a message on its way: refused, it is back in the box; taken, its part is told.
#[test]
fn a_message_on_its_way_goes_on_as_its_session_is_cleared() {
    for taken in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let input = |id: &str| {
            let val = json!({"session": session_ref(id), "autofocus": false, "pickers": false, "onSent": "said"});
            of_2(&[part("i", "message-input", val)])
        };
        let view = showing(&root, &sent, input("s2"), cx);
        let first = sends(&root, &view, &sent, "一", cx);
        clears(&root, cx);
        while sent().is_some() {}
        shows(&root, &view, &sent, input("s9"), cx);
        assert_eq!(talk(&view, cx), (waiting("一"), None));
        if taken {
            says(&root, answer(&first, json!({"ok": true})), cx);
            assert_eq!(next_event(&sent).0, "said");
        } else {
            answers(&root, &first, refused(), cx);
            assert_eq!(talk(&view, cx), (Vec::new(), Some("受け取れません".into())));
            assert_eq!(typed(&view, cx), "一");
        }
    }
}

/// 4rtofl/Gasho.GPUI#841 (5): the conversation of a view, and what is being written in its message box, are apart from
/// those of the session's own screen, open on the same session.
#[test]
fn a_view_s_conversation_is_apart_from_the_open_session_s() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let read = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            let transcript = root.detail_ref().unwrap().transcript();
            (
                transcript.entries.len(),
                root.message_box(cx).read(cx).text().to_owned(),
            )
        })
    };
    let (own, _) = read(&root, cx);
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("書きかけ", cx));
    });
    let nodes = [
        on_session("c", "transcript", "s1"),
        message_input("i", "s1"),
        column("all", 0..2),
    ];
    let view = showing(&root, &sent, of(&nodes), cx);
    next(&sent, "transcript.get");
    let entries: Vec<_> = (0..5)
        .map(|n| said(&format!("v{n}"), "assistant", "読み直し"))
        .collect();
    says(&root, page("s1", &entries, 0, 5), cx);
    redraw(&root, cx);
    assert!(written.drew("読み直し"));
    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    cx.simulate_input("別の頼み");
    assert_eq!(typed(&view, cx), "別の頼み");
    assert_eq!(read(&root, cx), (own, "書きかけ".into()));
    // What the session says since is in both.
    says(
        &root,
        json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [said("n", "assistant", "両方に出る")]}),
        cx,
    );
    assert_eq!(read(&root, cx).0, own + 1);
}

/// One conversation is all a view shows: a second one says why it is not shown.
#[test]
fn a_second_conversation_in_a_view_says_why_it_is_not_shown() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let nodes = [
        on_session("a", "transcript", "s2"),
        on_session("b", "transcript", "s1"),
        message_input("i", "s1"),
        column("all", 0..3),
    ];
    let view = showing(&root, &sent, of(&nodes), cx);
    assert!(written.drew("1 つの画面に出せる会話は 1 つだけです。"));
    assert_eq!(view.read_with(cx, |view, _| view.fields().len()), 0);
    assert_eq!(next(&sent, "transcript.get")["sessionId"], "s2");
}

fn open_session(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.update(cx, |root, _| match &root.live_mut().unwrap().route {
        Route::Session { session_id, .. } => Some(session_id.clone()),
        _ => None,
    })
}

/// 4rtofl/Gasho.GPUI#841 (6): a session's row shows its name, its state and its agent, and opens it when pressed.
#[test]
fn a_session_s_row_shows_it_and_opens_it() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, of(&[on_session("s", "session-item", "s2")]), cx);
    for piece in ["ログインを直す", "確認待ち", "Codex"] {
        assert!(written.drew(piece), "{piece}");
    }
    assert_eq!(open_session(&root, cx).as_deref(), Some("s1"));
    let at = control(&view, "session", "s", cx);
    click(&root, at, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("s2"));
}

/// 4rtofl/Gasho.GPUI#841 (6): the row of a session an error stopped says so as soon as that is told, as the app's own do. A
/// view with no such row is not drawn again for it.
#[gpui::test]
fn the_row_of_a_session_an_error_stopped_says_so(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    root.update(cx, |root, _| {
        let sessions = &mut root.live_mut().unwrap().machines.list[0].sessions;
        sessions[1].status = serde_json::from_value(json!("idle")).unwrap();
    });
    let view = showing(&root, &sent, of(&[on_session("s", "session-item", "s2")]), cx);
    let drawn_again = Rc::new(Cell::new(0));
    let count = drawn_again.clone();
    cx.update(|_, cx| cx.observe(&view, move |_, _| count.set(count.get() + 1)).detach());
    let fails = |cx: &mut VisualTestContext| {
        drawn_again.set(0);
        let failure = json!({"machine": "m1", "sessionId": "s2", "event": "StopFailure"});
        says(&root, json!({"type": "event", "event": failure}), cx);
        redraw(&root, cx);
        drawn_again.get()
    };
    assert!(cx.debug_bounds("status-failed").is_none());
    assert!(fails(cx) > 0);
    assert!(cx.debug_bounds("status-failed").is_some());

    shows(&root, &view, &sent, of(&[text("t", "行の無い画面")]), cx);
    assert_eq!(fails(cx), 0);
}

fn worktree_item(key: &str, path: &str) -> Value {
    part(key, "worktree-item", json!({"machine": "m1", "path": path}))
}

/// 4rtofl/Gasho.GPUI#841 (7): a worktree's row shows its branch and its repository, and opens it when pressed.
#[test]
fn a_worktree_s_row_shows_it_and_opens_it() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, of(&[worktree_item("w", "/app-wt")]), cx);
    assert!(written.drew("fix/login") && written.drew("app"));
    let at = control(&view, "worktree", "w", cx);
    click(&root, at, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("s2"));
}

/// A board of the columns 「やる」, with the cards a and b, and 「済み」, with the card c.
fn a_board() -> Value {
    let columns =
        json!([{"id": "todo", "title": "やる", "cards": [0, 1]}, {"id": "done", "title": "済み", "cards": [2]}]);
    of(&[
        text("a", "カード a"),
        text("b", "カード b"),
        text("c", "カード c"),
        part("bd", "board", json!({"columns": columns, "onMove": "moved"})),
    ])
}

/// [`a_board`] with the card d too, at the end of 「済み」.
fn a_board_of_more() -> Value {
    let columns =
        json!([{"id": "todo", "title": "やる", "cards": [0, 1]}, {"id": "done", "title": "済み", "cards": [2, 3]}]);
    of(&[
        text("a", "カード a"),
        text("b", "カード b"),
        text("c", "カード c"),
        text("d", "カード d"),
        part("bd", "board", json!({"columns": columns, "onMove": "moved"})),
    ])
}

/// [`a_board`] without the cards a and b.
fn a_board_of_less() -> Value {
    let columns = json!([{"id": "todo", "title": "やる", "cards": []}, {"id": "done", "title": "済み", "cards": [0]}]);
    of(&[
        text("c", "カード c"),
        part("bd", "board", json!({"columns": columns, "onMove": "moved"})),
    ])
}

/// Drags from `from` to `to`, a little at first, and lets go there.
fn drag(root: &Entity<Root>, from: Point<Pixels>, to: Point<Pixels>, cx: &mut VisualTestContext) {
    drag_over(from, to, cx);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    redraw(root, cx);
}

/// [`drag`], not let go of yet.
fn drag_over(from: Point<Pixels>, to: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for at in [from + point(px(4.), px(4.)), to, to + point(px(1.), px(0.)), to] {
        cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        cx.run_until_parked();
    }
}

fn moved(card: &str, from: &str, to: &str, index: u32) -> (String, Value) {
    let val = json!({"card": card, "fromColumn": from, "toColumn": to, "index": index});
    ("moved".into(), json!({"tag": "move", "val": val}))
}

fn card(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    control(view, "card", key, cx)
}

/// 4rtofl/Gasho.GPUI#841 (8): a card dragged to a place of another column sends the move once, and is back where it was
/// when its part changes nothing.
#[gpui::test]
fn a_card_dragged_to_another_column_sends_its_move_once(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, a_board(), cx);
    let (a, c) = (card(&view, "a", cx), card(&view, "c", cx));
    assert!(c.left() > a.right(), "beside each other: {a:?}, {c:?}");
    // Under the card c, of which the bubble shows the left end.
    drag(&root, a.center(), point(c.left() + px(12.), c.bottom() - px(2.)), cx);
    assert!(
        card(&view, "a", cx).top() > card(&view, "c", cx).top(),
        "it stays there meanwhile"
    );
    assert_eq!(event(&root, &sent, cx), moved("a", "todo", "done", 1));
    draws(&root, &next(&sent, "plugin.view.render"), a_board(), cx);
    redraw(&root, cx);
    assert_eq!(card(&view, "a", cx), a);
    assert_eq!(sent(), None, "once");

    // Let go of where it was, or over no column, it goes nowhere.
    drag(&root, a.center(), a.center() + point(px(0.), px(3.)), cx);
    drag(&root, a.center(), point(px(5.), px(5.)), cx);
    assert_eq!(sent(), None);
    assert_eq!(card(&view, "a", cx), a);
}

/// 4rtofl/Gasho.GPUI#841 (8): the same by the keys: Space lifts a card, the arrows carry it, Enter puts it down, and Esc
/// has it back without closing the view.
#[gpui::test]
fn a_card_is_carried_to_another_column_by_the_keys(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, a_board(), cx);
    let focus = |cx: &mut VisualTestContext| {
        let stop = format!("card-{}", kept_by(&view, "b", cx));
        cx.update(|window, cx| {
            let stop = view.read(cx).stops.get(&stop, cx);
            window.focus(&stop, cx);
        });
        redraw(&root, cx);
    };
    let beside = |other: &str, cx: &mut VisualTestContext| card(&view, "b", cx).left() == card(&view, other, cx).left();
    assert!(beside("a", cx) && !beside("c", cx));
    focus(cx);
    for key in ["space", "right"] {
        cx.simulate_keystrokes(key);
        redraw(&root, cx);
    }
    assert!(beside("c", cx));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(bubble_open(&root, cx), "Esc only puts the card back");
    assert!(beside("a", cx));
    assert_eq!(sent(), None);

    focus(cx);
    for key in ["space", "right", "up", "enter"] {
        cx.simulate_keystrokes(key);
        redraw(&root, cx);
    }
    assert_eq!(event(&root, &sent, cx), moved("b", "todo", "done", 0));
}

/// 4rtofl/Gasho.GPUI#841 (8): a card dragged stays where it is carried as its part draws the board again, and is not
/// moved once it is gone.
#[gpui::test]
fn a_card_dragged_goes_on_as_the_board_is_drawn_again(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, a_board(), cx);
    let (a, c) = (card(&view, "a", cx), card(&view, "c", cx));
    let to = point(c.left() + px(12.), c.bottom() - px(2.));
    drag_over(a.center(), to, cx);
    for tree in [a_board(), a_board_of_more()] {
        shows(&root, &view, &sent, tree, cx);
        assert_eq!(card(&view, "a", cx).left(), c.left(), "it is still over the column");
    }
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(event(&root, &sent, cx), moved("a", "todo", "done", 1));
    draws(&root, &next(&sent, "plugin.view.render"), a_board(), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None, "once");

    drag_over(a.center(), to, cx);
    shows(&root, &view, &sent, a_board_of_less(), cx);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    redraw(&root, cx);
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#841 (8): the same of a card lifted by the keys.
#[gpui::test]
fn a_card_lifted_goes_on_as_the_board_is_drawn_again(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, a_board(), cx);
    let lift = |cx: &mut VisualTestContext| {
        let stop = format!("card-{}", kept_by(&view, "b", cx));
        cx.update(|window, cx| {
            let stop = view.read(cx).stops.get(&stop, cx);
            window.focus(&stop, cx);
        });
        redraw(&root, cx);
        for key in ["space", "right"] {
            cx.simulate_keystrokes(key);
            redraw(&root, cx);
        }
    };
    lift(cx);
    for tree in [a_board(), a_board_of_more()] {
        shows(&root, &view, &sent, tree, cx);
        // The board is scrolled to that column.
        let c = card(&view, "c", cx);
        assert_eq!(card(&view, "b", cx).left(), c.left(), "it is still over the column");
    }
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(event(&root, &sent, cx), moved("b", "todo", "done", 1));
    draws(&root, &next(&sent, "plugin.view.render"), a_board(), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None, "once");

    lift(cx);
    shows(&root, &view, &sent, a_board_of_less(), cx);
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#841 (9): what is let go of in a group is told to its part.
#[gpui::test]
fn a_row_dropped_in_a_group_sends_the_drop(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let nodes = [
        on_session("s", "session-item", "s2"),
        worktree_item("w", "/app-wt"),
        text("x", "中"),
        part(
            "g",
            "group",
            json!({"id": "g1", "title": "まとまり", "icon": null, "collapsed": false, "children": [2], "onDrop": "dropped"}),
        ),
        column("all", [0, 1, 3]),
    ];
    let view = showing(&root, &sent, of(&nodes), cx);
    let group = control(&view, "group", "g", cx);
    let session = control(&view, "session", "s", cx);
    drag(&root, session.center(), group.center(), cx);
    assert_eq!(
        event(&root, &sent, cx),
        (
            "dropped".into(),
            json!({"tag": "drop", "val": {"tag": "session", "val": {"machine": "m1", "sessionId": "s2"}}})
        )
    );
    assert_eq!(
        open_session(&root, cx).as_deref(),
        Some("s1"),
        "a row dragged is not pressed"
    );
    draws(&root, &next(&sent, "plugin.view.render"), of(&nodes), cx);
    redraw(&root, cx);
    let worktree = control(&view, "worktree", "w", cx);
    drag(&root, worktree.center(), group.center(), cx);
    assert_eq!(
        event(&root, &sent, cx).1,
        json!({"tag": "drop", "val": {"tag": "worktree", "val": {"machine": "m1", "path": "/app-wt"}}})
    );
}

/// 4rtofl/Gasho.GPUI#841 (10): a session there is none of is said not to be found, by each part of a session.
#[test]
fn a_session_there_is_none_of_is_said_not_to_be_found() {
    let gone = "このセッション（s9）は見つかりません。終了したか、working server の gasho-daemon が接続していません。";
    let says_so = |node: Value, words: &str| {
        let (written, mut app): (std::sync::Arc<Written>, _) = written();
        let (root, cx, sent) = embedding(&mut app);
        let tag = node["part"]["tag"].clone();
        showing(&root, &sent, of(&[node]), cx);
        assert!(written.drew(words), "{tag}");
    };
    says_so(on_session("c", "transcript", "s9"), gone);
    says_so(message_input("i", "s9"), gone);
    says_so(on_session("s", "session-item", "s9"), gone);
    says_so(
        on_session("t", "terminal", "s9"),
        "このセッションは working server にありません。",
    );
    says_so(
        worktree_item("w", "/none"),
        "このワークツリー（/none）は見つかりません。",
    );
}

/// A tree of `nodes`, of revision 2.
fn of_2(nodes: &[Value]) -> Value {
    json!({"nodes": nodes, "fill": false})
}

/// The message box `key` of the session s2, of revision 2, with `more`.
fn message_input_2(key: &str, more: Value) -> Value {
    let mut val = json!({"session": session_ref("s2"), "pickers": false, "autofocus": false});
    for (name, value) in more.as_object().unwrap() {
        val[name] = value.clone();
    }
    part(key, "message-input", val)
}

/// 4rtofl/Gasho.GPUI#851 (22): where there is more room, the rows of a conversation and the message box are 768 px wide, in
/// the middle.
#[gpui::test]
fn a_conversation_and_its_message_box_are_in_a_column(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = opened(&root, "p", cx);
    let nodes = [
        on_session("c", "transcript", "s2"),
        message_input_2("i", json!({})),
        column("all", 0..2),
    ];
    draws(&root, &next(&sent, "plugin.view.render"), of_2(&nodes), cx);
    let get = next(&sent, "transcript.get");
    assert_eq!(get["sessionId"], "s2");
    says(&root, page("s2", &[said("a", "assistant", "直しました")], 0, 1), cx);
    // The view is at the right of the window, which is 1200 px wide: how wide it is, and what is in it.
    for (width, wide) in [(1000., 768.), (400., 400.)] {
        place_wide(&root, &view, width, cx);
        place_wide(&root, &view, width, cx);
        let left = px(1200. - width + (width - wide) / 2.);
        let box_ = control(&view, "field", "i", cx);
        assert_eq!((box_.left(), box_.size.width), (left, px(wide)));
        let row = cx.debug_bounds("talk-row-0").expect("the row is drawn");
        if wide < width {
            assert_eq!((row.left(), row.size.width), (left, px(wide)));
        } else {
            assert!(row.left() > left && row.right() < px(1200.));
        }
    }
}

/// 4rtofl/Gasho.GPUI#853 (12): that the working server of its session is offline, the conversation of a view says, read or
/// not, in the words of the session's screen; its message box says it where there is no conversation beside it.
#[test]
fn a_view_says_once_that_the_working_server_of_its_session_is_offline() {
    let by_conversation = "working server「rack」がオフラインです。つながったら、続きを読み込みます。";
    let by_box = "working server がオフラインです。";
    let on_rack = json!({"machine": "m2", "sessionId": "s3"});
    let transcript = part("c", "transcript", on_rack.clone());
    let input = part(
        "i",
        "message-input",
        json!({"session": on_rack, "pickers": false, "autofocus": false}),
    );
    let both = [transcript, input.clone(), column("all", 0..2)];
    for (nodes, read, says_it) in [
        (&both[..], true, by_conversation),
        (&both[..], false, by_conversation),
        (&[input][..], false, by_box),
    ] {
        let (written, mut app) = written();
        let (root, cx, sent) = embedding(&mut app);
        root.update(cx, |root, _| {
            let rack = json!({"id": "m2", "name": "rack", "connected": true, "sessions": [
                {"sessionId": "s3", "cwd": "/rack", "status": "idle", "managed": true}]});
            let machines = &mut root.live_mut().unwrap().machines;
            machines.list.push(serde_json::from_value(rack).unwrap());
        });
        showing(&root, &sent, of_2(nodes), cx);
        if read {
            assert_eq!(next(&sent, "transcript.get")["machine"], "m2");
            let page = json!({"type": "transcript.page", "machine": "m2", "sessionId": "s3", "start": 3, "total": 4,
                "entries": [said("a", "assistant", "直しました")]});
            says(&root, page, cx);
            redraw(&root, cx);
            assert!(written.drew("直しました"));
        }
        for connected in [false, true] {
            written.clear();
            root.update(cx, |root, cx| {
                root.live_mut().unwrap().machines.list[1].connected = connected;
                root.plugin_views_changed(cx);
            });
            redraw(&root, cx);
            for words in [by_conversation, by_box] {
                assert_eq!(
                    written.drew(words),
                    !connected && words == says_it,
                    "connected: {connected}, read: {read}: {words}"
                );
            }
            // What was read is laid out no more. Its row stays: with the one that says it is offline under it, or with the
            // one of what is not read over it.
            let rows = ["talk-row-0", "talk-row-1", "talk-row-2"].map(|row| cx.debug_bounds(row).is_some());
            assert_eq!(rows, [nodes.len() > 1, read, false], "connected: {connected}");
        }
    }
}

/// The next event sent: its action, its node's key and its value.
fn next_event(sent: &impl Fn() -> Option<Value>) -> (String, String, Value) {
    let wire = next(sent, "plugin.view.event");
    let of = |name: &str| wire["event"][name].as_str().unwrap().to_owned();
    (of("action"), of("key"), wire["event"]["value"].clone())
}

fn answer(wire: &Value, result: Value) -> Value {
    json!({"type": "command.result", "machine": "m1", "requestId": wire["requestId"], "result": result})
}

/// 4rtofl/Gasho.GPUI#851 (10): the end of the shell of a terminal is told to its part, but not that of the connection.
#[test]
fn the_end_of_a_shell_is_told() {
    let told = |exit: Value| {
        let (_, mut app) = written();
        let (root, cx, sent) = embedding(&mut app);
        let val = json!({"session": session_ref("s2"), "onExit": "ended"});
        showing(&root, &sent, of_2(&[part("t", "terminal", val)]), cx);
        let open = next(&sent, "terminal.open");
        says(
            &root,
            json!({"type": "terminal.opened", "requestId": open["requestId"], "machine": "m1", "terminal": "t1"}),
            cx,
        );
        says(&root, exit, cx);
        redraw(&root, cx);
        let events = std::iter::from_fn(&sent).filter(|wire| wire["type"] == "plugin.view.event");
        events.map(|wire| wire["event"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(
        told(json!({"type": "terminal.exit", "terminal": "t1", "code": 0})),
        [json!({"action": "ended", "key": "t", "value": {"tag": "none"}})]
    );
    let lost = "working server との接続が切れました。";
    assert!(told(json!({"type": "terminal.exit", "terminal": "t1", "error": lost})).is_empty());
}

/// 4rtofl/Gasho.GPUI#851 (10): a message its session took is told to the part, and none it did not.
#[gpui::test]
fn a_message_sent_is_told(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let tree = of_2(&[message_input_2("i", json!({"onSent": "said"}))]);
    let view = showing(&root, &sent, tree, cx);
    let at = control(&view, "field", "i", cx);
    click(&root, at, cx);
    cx.simulate_input("進めて");
    cx.simulate_keystrokes("enter");
    let wire = next(&sent, "session.input");
    says(&root, answer(&wire, json!({"ok": false, "error": "だめ"})), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None);
    cx.simulate_keystrokes("enter");
    let wire = next(&sent, "session.input");
    assert_eq!(sent(), None, "not before it was taken");
    says(&root, answer(&wire, json!({"ok": true})), cx);
    assert_eq!(next_event(&sent), ("said".into(), "i".into(), json!({"tag": "none"})));
}

/// 4rtofl/Gasho.GPUI#851 (10): one taken once the view shows another conversation is not told to the part: neither of
/// another session, nor of the same one again.
#[gpui::test]
fn a_message_taken_once_another_conversation_is_shown_is_not_told(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let of_s2 = || of_2(&[message_input_2("i", json!({"onSent": "said"}))]);
    let view = showing(&root, &sent, of_s2(), cx);
    let taken = |wire: &Value| answer(wire, json!({"ok": true}));
    let first = sends(&root, &view, &sent, "一", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    says(&root, taken(&first), cx);
    assert_eq!(sent(), None);

    shows(&root, &view, &sent, of_s2(), cx);
    let first = sends(&root, &view, &sent, "二", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    shows(&root, &view, &sent, of_s2(), cx);
    let second = sends(&root, &view, &sent, "三", cx);
    says(&root, taken(&first), cx);
    assert_eq!(sent(), None);
    says(&root, taken(&second), cx);
    assert_eq!(next_event(&sent), ("said".into(), "i".into(), json!({"tag": "none"})));
}

/// 4rtofl/Gasho.GPUI#851 (10): the messages taken while the part is told of one before are told of once, when that is
/// answered or failed; not once the view shows another conversation.
#[gpui::test]
fn messages_taken_while_the_part_is_told_are_told_once_after(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let tree = || of_2(&[message_input_2("i", json!({"onSent": "said"}))]);
    let view = showing(&root, &sent, tree(), cx);
    let taken = |text: &str, cx: &mut VisualTestContext| {
        let wire = sends(&root, &view, &sent, text, cx);
        says(&root, answer(&wire, json!({"ok": true})), cx);
    };
    let told = || {
        let wire = sent().expect("its part is told");
        assert_eq!(wire["type"], "plugin.view.event", "{wire}");
        assert_eq!(
            wire["event"],
            json!({"action": "said", "key": "i", "value": {"tag": "none"}})
        );
        wire
    };
    let ends = |wire: &Value, result: Value, cx: &mut VisualTestContext| {
        let mut message = json!({"type": "plugin.view.result", "requestId": wire["requestId"]});
        for (name, value) in result.as_object().unwrap() {
            message[name] = value.clone();
        }
        says(&root, message, cx);
        // It is drawn again where that was handled.
        if result.get("screen").is_some() {
            draws(&root, &sent().unwrap(), tree(), cx);
        }
        redraw(&root, cx);
    };
    taken("一", cx);
    let first = told();
    taken("二", cx);
    assert_eq!(sent(), None, "one at a time");
    taken("三", cx);
    assert_eq!(sent(), None);
    ends(&first, json!({"error": "落ちました"}), cx);
    let second = told();
    assert_eq!(sent(), None, "once for both");
    taken("四", cx);
    ends(&second, json!({"screen": []}), cx);
    let third = told();
    ends(&third, json!({"screen": []}), cx);
    assert_eq!(sent(), None);

    taken("五", cx);
    let last = told();
    taken("六", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    ends(&last, json!({"error": "落ちました"}), cx);
    assert_eq!(sent(), None, "of another conversation");
}

/// 4rtofl/Gasho.GPUI#851 (10): a message box with `autofocus` is typed in as it appears, unless another field is.
#[gpui::test]
fn a_message_box_is_typed_in_as_it_appears(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let input = || message_input_2("i", json!({"autofocus": true}));
    let view = showing(&root, &sent, of_2(&[input()]), cx);
    redraw(&root, cx);
    cx.simulate_input("続けて");
    assert_eq!(typed(&view, cx), "続けて");
    root.read_with(cx, |root, cx| assert_eq!(root.message_box(cx).read(cx).text(), ""));

    // One that appears while the person types elsewhere leaves them there.
    shows(&root, &view, &sent, of_2(&[text("x", "なし")]), cx);
    root.update_in(cx, |root, window, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("書きかけ", cx));
        let own = root.message_box(cx).read(cx).focus_handle(cx);
        window.focus(&own, cx);
    });
    redraw(&root, cx);
    shows(&root, &view, &sent, of_2(&[input()]), cx);
    redraw(&root, cx);
    let own = root.update_in(cx, |root, window, cx| {
        root.message_box(cx).read(cx).focus_handle(cx).is_focused(window)
    });
    assert!(own);
}

/// The working server switches the model and the effort level of its sessions, and s2 is one of Claude Code's.
fn that_switches(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| {
        let machine = &mut root.live_mut().unwrap().machines.list[0];
        machine.features = vec!["model".into(), "effort".into()];
        machine.models = serde_json::from_value(json!([{"id": "opus", "name": "Opus 5.5"},
            {"id": "sonnet", "name": "Sonnet 5.5"}]))
        .unwrap();
        let session = machine.sessions.iter_mut().find(|s| s.session_id == "s2").unwrap();
        session.agent = None;
        session.model = Some("Opus 5.5".into());
        session.effort = Some("high".into());
    });
}

/// 4rtofl/Gasho.GPUI#851 (10): the model and the effort level picked by the buttons of a message box are said under it,
/// and switched to with the next message; what could not be switched is picked no more.
#[test]
fn a_message_box_picks_the_model_and_the_effort_level() {
    let (seen, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    that_switches(&root, cx);
    let view = showing(
        &root,
        &sent,
        of_2(&[message_input_2("i", json!({"pickers": true}))]),
        cx,
    );
    assert!(seen.drew("Opus 5.5") && seen.drew("High"));
    let pick = |what: &str, row: &'static str, cx: &mut VisualTestContext| {
        let button = control(&view, what, "i", cx);
        assert!(button.size.height >= px(30.));
        click(&root, button, cx);
        let row = cx.debug_bounds(row).expect("its list is open");
        click(&root, row, cx);
    };
    pick("model", "choice-1", cx);
    pick("effort", "choice-0", cx);
    assert!(seen.drew("送るときに Sonnet 5.5・Low に切り替えます"));
    let send = |cx: &mut VisualTestContext| {
        let at = control(&view, "field", "i", cx);
        click(&root, at, cx);
        cx.simulate_input("進めて");
        cx.simulate_keystrokes("enter");
        let wire = next(&sent, "session.input");
        (wire["model"].clone(), wire["effort"].clone(), wire)
    };
    let (model, effort, wire) = send(cx);
    assert_eq!((model, effort), (json!("sonnet"), json!("low")));
    says(&root, answer(&wire, json!({"ok": true, "unapplied": ["effort"]})), cx);
    redraw(&root, cx);
    let (model, effort, _) = send(cx);
    assert_eq!((model, effort), (json!("sonnet"), Value::Null));
}

/// The default of the working server of [`that_switches`] is Sonnet 5.5, as Claude Code's list says it where there is one
/// (`catalog`), or /model alone; and s2 uses `model`.
fn defaults_to_sonnet(root: &Entity<Root>, model: &str, catalog: bool, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| {
        let machine = &mut root.live_mut().unwrap().machines.list[0];
        let default = json!({"id": "default", "name": "Sonnet 5.5"});
        machine.models.push(serde_json::from_value(default).unwrap());
        machine.models_at = Some(gasho_gpui::usage::now_ms());
        let levels = json!(["low", "medium", "high"]);
        let listed = json!([
            {"value": "default", "resolvedModel": "claude-sonnet-5-5", "displayName": "Default (recommended)",
             "effortLevels": levels},
            {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5", "effortLevels": levels},
            {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5",
             "effortLevels": levels},
        ]);
        machine.model_catalog = catalog.then(|| serde_json::from_value(listed).unwrap());
    });
    uses(root, model, cx);
}

/// The session s2 uses `model` from now on, by Claude Code's name for it.
fn uses(root: &Entity<Root>, model: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let machine = &mut root.live_mut().unwrap().machines.list[0];
        let session = machine.sessions.iter_mut().find(|s| s.session_id == "s2").unwrap();
        session.model = Some(model.into());
        cx.notify();
    });
}

/// 4rtofl/Gasho.GPUI#851 (28): the lists of a message box say what those of the app's own do (4rtofl/Gasho.Epic#1444):
/// the model the default stands for has the badge of that, with no line of the default besides, and each line is its name
/// alone, that of what the session uses now too.
#[test]
fn the_lists_of_a_message_box_are_names_with_the_badge_of_the_default() {
    for model in ["Opus 5.5", "Sonnet 5.5 (default)"] {
        for catalog in [false, true] {
            let (seen, mut app) = written();
            let (root, cx, sent) = embedding(&mut app);
            that_switches(&root, cx);
            defaults_to_sonnet(&root, model, catalog, cx);
            let shown = of_2(&[message_input_2("i", json!({"pickers": true}))]);
            let view = showing(&root, &sent, shown, cx);
            let of = format!("{model}, by Claude Code's list: {catalog}");

            seen.clear();
            let button = control(&view, "model", "i", cx);
            click(&root, button, cx);
            let row = |row: &'static str, cx: &mut VisualTestContext| {
                let at = cx.debug_bounds(row).expect("its list is open");
                assert_eq!(at.size.height, px(32.), "{of}: {row}");
                at
            };
            row("choice-0", cx);
            let sonnet = row("choice-1", cx);
            assert!(cx.debug_bounds("choice-2").is_none(), "{of}");
            let badge = cx.debug_bounds("choice-default-1").expect("the badge on Sonnet");
            assert!(badge.left() > sonnet.left() && badge.right() < sonnet.right(), "{of}");
            assert!(badge.top() >= sonnet.top() && badge.bottom() <= sonnet.bottom(), "{of}");
            assert!(cx.debug_bounds("choice-default-0").is_none(), "{of}");
            assert!(seen.drew("既定"), "{of}");

            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
            assert!(cx.debug_bounds("choice-0").is_none(), "{of}");
            let button = control(&view, "effort", "i", cx);
            click(&root, button, cx);
            for level in ["choice-0", "choice-1", "choice-2"] {
                row(level, cx);
            }
        }
    }
}

/// 4rtofl/Gasho.GPUI#851 (28): from a session on its default, the model that stands for is not switched to, though it was
/// picked while the session used another; from another, that model itself is sent.
#[test]
fn a_message_box_does_not_switch_a_session_on_its_default_to_the_model_of_that() {
    for (model, to) in [("Sonnet 5.5 (default)", Value::Null), ("Opus 5.5", json!("sonnet"))] {
        for catalog in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx, sent) = embedding(&mut app);
            that_switches(&root, cx);
            defaults_to_sonnet(&root, "Opus 5.5", catalog, cx);
            let shown = of_2(&[message_input_2("i", json!({"pickers": true}))]);
            let view = showing(&root, &sent, shown, cx);
            let button = control(&view, "model", "i", cx);
            click(&root, button, cx);
            let sonnet = cx.debug_bounds("choice-1").expect("its list is open");
            click(&root, sonnet, cx);

            uses(&root, model, cx);
            redraw(&root, cx);
            let field = control(&view, "field", "i", cx);
            click(&root, field, cx);
            cx.simulate_input("進めて");
            cx.simulate_keystrokes("enter");
            let wire = next(&sent, "session.input");
            assert_eq!(wire["model"], to, "{model}, by Claude Code's list: {catalog}");
        }
    }
}

/// What is picked in a view's message box is what the session's own screen has picked, open or not.
#[gpui::test]
fn what_is_picked_belongs_to_the_session(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    that_switches(&root, cx);
    let view = showing(
        &root,
        &sent,
        of_2(&[message_input_2("i", json!({"pickers": true}))]),
        cx,
    );
    let button = control(&view, "model", "i", cx);
    click(&root, button, cx);
    let row = cx.debug_bounds("choice-1").expect("its list is open");
    click(&root, row, cx);
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    let picked = root.read_with(cx, |root, _| root.detail_ref().unwrap().picks.model.clone());
    assert_eq!(picked.as_deref(), Some("sonnet"));
}

/// What may not have been sent from a view's message box (4rtofl/Gasho.GPUI#861).
mod unsent;

/// The bubble over a view's message box (4rtofl/Gasho.GPUI#861).
mod said;

/// What is being written in a view's message box as the view closes (4rtofl/Gasho.GPUI#861).
mod writing;
