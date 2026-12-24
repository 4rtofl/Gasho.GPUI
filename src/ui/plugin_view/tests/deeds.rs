// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a plugin does by a session since plugin API 2.2, `end-terminal` and `send-input`, and the images its host gave a
//! tree (4rtofl/Gasho.GPUI#861, 1 and 9), in a window.

use gpui::{Image, ImageFormat};

use super::super::super::MediaEntry;
use super::super::super::tests::bmp;
use super::super::embed_tests::{embedding, next, with_terminal};
use super::super::part_tests::{column, of, part, showing};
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

/// 4rtofl/Gasho.GPUI#861 (9): an image the host of plugins gave shows as any other, and one that cannot be read says its
/// alt.
#[test]
fn an_image_the_host_gave_shows_or_says_its_alt() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let src = |digit: &str| format!("gasho-asset:m1/{}", digit.repeat(64));
    let image =
        |key: &str, src: String, alt: &str| part(key, "image", json!({"src": src, "alt": alt, "maxWidth": null}));
    let shown = of(&[
        image("a", src("a"), "読めた画像"),
        image("b", src("b"), "読めない画像"),
        column("r", [0, 1]),
    ]);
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
