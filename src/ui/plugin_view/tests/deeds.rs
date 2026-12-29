// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a plugin does by a session since plugin API 2.2, `end-terminal` and `send-input`, the images its host gave a
//! tree, and what fails once its view is closed (4rtofl/Gasho.GPUI#861, 1, 9 and 11), in a window.

use gasho_gpui::state::result_lost;
use gasho_gpui::ws;
use gpui::{Image, ImageFormat};

use super::super::super::MediaEntry;
use super::super::super::tests::bmp;
use super::super::embed_tests::{embedding, next, with_terminal};
use super::super::part_tests::{click, column, of, part, showing};
use super::super::typing_tests::{self, fails, focus, form, row, submit};
use super::*;

/// The part of `view` asks `actions` of the screen, by itself.
fn asks(root: &Entity<Root>, view: &Entity<PluginView>, actions: Value, cx: &mut VisualTestContext) {
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    let message = json!({"type": "plugin.view.screen", "plugin": "p", "machine": "m1", "instance": instance,
        "actions": actions});
    says(root, message, cx);
    redraw(root, cx);
}

/// What the notices say, the newest last, and whether each is of an error.
fn notices(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<(String, bool)> {
    root.update(cx, |root, _| {
        root.live_mut().unwrap().plugin_views.notices.said_for_test()
    })
}

/// 4rtofl/Gasho.GPUI#861 (1): the shell of the terminal a view of the plugin shows ends; with none, the person is told.
#[gpui::test]
fn a_plugin_ends_the_shell_of_its_terminal(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = with_terminal(&root, &sent, cx);
    let end = |id: &str| json!([{"type": "end-terminal", "machine": "m1", "sessionId": id}]);
    asks(&root, &view, end("s2"), cx);
    assert_eq!(next(&sent, "terminal.end")["terminal"], "t1");
    assert_eq!(notices(&root, cx), []);
    asks(&root, &view, end("s1"), cx);
    assert_eq!(sent(), None);
    let told = [("このセッションのターミナルは開いていません。".to_owned(), true)];
    assert_eq!(notices(&root, cx), told);
}

/// 4rtofl/Gasho.GPUI#861 (1): a message is sent to the session as the plugin's, and the person is told why it was not,
/// or what of it did not happen.
#[gpui::test]
fn a_plugin_sends_to_a_session(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, tree("画面", &[]), cx);
    let send = |id: &str| json!([{"type": "send-input", "machine": "m1", "sessionId": id, "text": "進めて"}]);
    let answer = |wire: &Value, result: Value| json!({"type": "command.result", "machine": "m1", "requestId": wire["requestId"], "result": result});
    asks(&root, &view, send("s2"), cx);
    let wire = next(&sent, "session.input");
    assert_eq!(
        (&wire["machine"], &wire["sessionId"], &wire["text"], &wire["via"]),
        (&json!("m1"), &json!("s2"), &json!("進めて"), &json!("p"))
    );
    says(&root, answer(&wire, json!({"ok": true})), cx);
    assert_eq!(notices(&root, cx), []);

    asks(&root, &view, send("s2"), cx);
    let wire = next(&sent, "session.input");
    says(
        &root,
        answer(&wire, json!({"ok": true, "warning": "モデルは変わりませんでした。"})),
        cx,
    );
    asks(&root, &view, send("s2"), cx);
    let wire = next(&sent, "session.input");
    says(
        &root,
        answer(&wire, json!({"ok": false, "error": "受け取れません"})),
        cx,
    );
    let told = [
        ("モデルは変わりませんでした。".to_owned(), false),
        ("受け取れません".to_owned(), true),
    ];
    assert_eq!(notices(&root, cx), told);

    // A plugin that may not send to sessions does not.
    root.update(cx, |root, _| {
        let wasm = root.live_mut().unwrap().machines.plugins[0]
            .manifest
            .wasm
            .as_mut()
            .unwrap();
        wasm.permissions.clear();
    });
    asks(&root, &view, send("s2"), cx);
    assert_eq!(sent(), None);
    let (why, error) = notices(&root, cx).pop().unwrap();
    assert!(error && why.contains("権限がありません"), "{why}");
}

/// 4rtofl/Gasho.GPUI#861 (19): one the connection ended before the answer of may have been sent: the person is not told
/// that it was not.
#[gpui::test]
fn a_message_of_a_plugin_s_with_no_answer_may_have_been_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, tree("画面", &[]), cx);
    let send = json!([{"type": "send-input", "machine": "m1", "sessionId": "s2", "text": "進めて"}]);
    asks(&root, &view, send, cx);
    next(&sent, "session.input");
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
    });
    redraw(&root, cx);
    let told = [(result_lost().into_owned(), true)];
    assert_eq!(notices(&root, cx), told);
    root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx));
    redraw(&root, cx);
    assert_eq!(notices(&root, cx), told, "told once");
}

/// 4rtofl/Gasho.GPUI#861 (9): an image the host of plugins gave shows as any other, and one that cannot be read says its
/// alt.
#[test]
fn an_image_the_host_gave_shows_or_says_its_alt() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let src = |digit: &str| format!("gasho-asset:m1/{}", digit.repeat(64));
    let image = |key: &str, src: String, alt: &str| part(key, "image", json!({"src": src, "alt": alt, "round": false}));
    let mut shown = of(&[
        image("a", src("a"), "読めた画像"),
        image("b", src("b"), "読めない画像"),
        column("r", [0, 1]),
    ]);
    shown["fill"] = json!(false);
    let view = in_bubble(&root, "p", cx);
    view.update(cx, |view, cx| {
        let read = Image::from_bytes(ImageFormat::Bmp, bmp(20, 10)).to_image_data(cx.svg_renderer());
        let mut images = view.kept.images.borrow_mut();
        images.insert(src("a"), MediaEntry::Loaded(read.unwrap()));
        images.insert(src("b"), MediaEntry::Failed);
    });
    let wire = sent().unwrap();
    let message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 2, "tree": shown});
    says(&root, message, cx);
    redraw(&root, cx);
    let selector: &'static str = Box::leak(format!("reply-image:{}", src("a")).into_boxed_str());
    assert!(cx.debug_bounds(selector).is_some());
    assert!(written.drew("読めない画像") && !written.drew("読めた画像"));
}

/// 4rtofl/Gasho.GPUI#861 (11): what was pressed, sent or picked in a view and fails once that is closed is told by a notice
/// with the name of the plugin, and the draft of the form stays; what only told of a change is not.
#[gpui::test]
fn what_fails_once_its_view_is_closed_is_told_by_a_notice(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let checkbox = json!({"name": "on", "label": "使う", "checked": false, "switch": false, "disabled": false,
        "onChange": "on"});
    let shown = typing_tests::of(&[
        typing_tests::field("a", json!({"onChange": "typed"})),
        typing_tests::field("b", json!({"keepDraft": true})),
        form(2, &[submit("send", json!({}))], json!({"reset": true})),
        typing_tests::button("go", json!({})),
        part("on", "checkbox", checkbox),
        row(&[2, 3, 4]),
    ]);
    // The events told until the view is closed, with those told as it is.
    let closed = |cx: &mut VisualTestContext| -> Vec<Value> {
        root.update(cx, |root, cx| root.close_bubble(cx));
        cx.run_until_parked();
        let mut wires: Vec<_> = std::iter::from_fn(&sent).collect();
        assert_eq!(wires.pop().unwrap()["type"], "plugin.view.close");
        wires
    };
    let press = |view: &Entity<PluginView>, what: &str, key: &str, cx: &mut VisualTestContext| {
        let at = control(view, what, key, cx);
        click(&root, at, cx);
    };

    // One on its way, and one that waits for its answer.
    let view = showing(&root, &sent, shown.clone(), cx);
    press(&view, "button", "go", cx);
    press(&view, "checkbox", "on", cx);
    let wires = closed(cx);
    assert_eq!(wires.len(), 2);
    assert!(notices(&root, cx).is_empty());
    fails(&root, &wires[0], "押せません", cx);
    fails(&root, &wires[1], "変えられません", cx);
    let mut told = vec![
        ("p：押せません".to_owned(), true),
        ("p：変えられません".to_owned(), true),
    ];
    assert_eq!(notices(&root, cx), told);

    // One picked, which is on its way itself.
    let view = showing(&root, &sent, shown.clone(), cx);
    press(&view, "checkbox", "on", cx);
    let wires = closed(cx);
    fails(&root, &wires[0], "まだ変えられません", cx);
    told.push(("p：まだ変えられません".to_owned(), true));
    assert_eq!(notices(&root, cx), told);

    let view = showing(&root, &sent, shown.clone(), cx);
    let owner = view.read_with(cx, |view, _| view.owner());
    focus(&root, &view, "b", cx);
    cx.simulate_input("書きかけ");
    cx.simulate_keystrokes("enter");
    let wires = closed(cx);
    assert_eq!(wires.last().unwrap()["event"]["action"], "send");
    fails(&root, wires.last().unwrap(), "送れません", cx);
    told.push(("p：送れません".to_owned(), true));
    assert_eq!(notices(&root, cx), told);
    let drafts = root.update(cx, |root, _| root.plugin_draft_keys(&owner));
    assert_eq!(drafts, ["b"]);

    // What was typed is told as the view closes; what is answered, or fails while the view is there, has no notice.
    let view = showing(&root, &sent, shown.clone(), cx);
    focus(&root, &view, "a", cx);
    cx.simulate_input("x");
    let wires = closed(cx);
    assert_eq!(wires[0]["event"]["action"], "typed");
    fails(&root, &wires[0], "読めません", cx);
    let view = showing(&root, &sent, shown, cx);
    press(&view, "button", "go", cx);
    let wire = sent().unwrap();
    fails(&root, &wire, "まだ押せません", cx);
    press(&view, "button", "go", cx);
    let wires = closed(cx);
    let done = json!({"type": "plugin.view.result", "requestId": wires[0]["requestId"], "screen": []});
    says(&root, done, cx);
    assert_eq!(notices(&root, cx), told);
}
