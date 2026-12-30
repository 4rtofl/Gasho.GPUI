// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialogs that ask to confirm, as they are used in the window (4rtofl/Gasho.GPUI#1130): what is done in them by
//! the keys and the pointer, what they say while they wait and once it went wrong, and where the focus goes. Nothing
//! here tells what draws them.

use std::sync::{Arc, mpsc};
use std::time::Duration;

use gasho_gpui::state::result_lost;
use gasho_gpui::ws;
use gpui::{Entity, FocusHandle, Modifiers, Pixels, TestAppContext, VisualTestContext, point, size};
use serde_json::{Value, json};

use super::super::INPUT;
use super::super::connection_tests::{connected, hub};
use super::super::detail::layer_tests::Written;
use super::super::devices::{UpdateAsk, UpdateDialog};
use super::super::parts::{run_until, window_for_test};
use super::super::reconnect::tests::end;
use super::super::test_hub::{Reply, ws_hub};
use super::super::tests::{connect_for_test, hub_event, root_for_test};
use super::super::theme;
use super::*;

type Opens = fn(&mut Root, &mut Context<Root>);

/// A dialog that waits for gasho-hub's answer over `/ws/client`.
struct Asks {
    /// What its button sends.
    sends: &'static str,
    open: Opens,
    title: &'static str,
    run: &'static str,
    waiting: &'static str,
}

const ASKS: &[Asks] = &[
    Asks {
        sends: "repo.unregister",
        open: |root, cx| root.open_repo_unregister("m1", "/repo", "repo", cx),
        title: "リポジトリの登録を外しますか？",
        run: "登録を外す",
        waiting: "外しています…",
    },
    Asks {
        sends: "session.remove",
        open: |root, cx| root.ask_remove("m1", "s2", cx),
        title: "セッションを削除しますか？",
        run: "削除する",
        waiting: "削除しています…",
    },
    Asks {
        sends: "session.end",
        open: |root, cx| root.ask_end_outside("m1", "/repo-wt", cx),
        title: "この worktree の会話を Gasho に移しますか？",
        run: "終了する",
        waiting: "終了しています…",
    },
    // Back to an older version, which Gasho Canary asks in the dialog too.
    Asks {
        sends: "daemon.update",
        open: |root, cx| {
            let target = UpdateTarget {
                machine: Some("m1".into()),
                name: "box".into(),
                version: "1.0.0".into(),
                back: true,
            };
            root.open_dialog(
                Dialog::DeviceUpdate(UpdateDialog {
                    ask: UpdateAsk::One(target),
                    request: None,
                    error: None,
                }),
                cx,
            );
        },
        title: "「box」の gasho-daemon を 1.0.0 に戻しますか？",
        run: "戻す",
        waiting: "始めています…",
    },
    #[cfg(not(feature = "canary"))]
    Asks {
        sends: "worktree.remove",
        open: open_remove,
        title: "worktree を削除しますか？",
        run: "削除する",
        waiting: "削除しています…",
    },
    #[cfg(not(feature = "canary"))]
    Asks {
        sends: "worktree.remove",
        open: open_bulk,
        title: "1 件の worktree を削除しますか？",
        run: "1 件を削除する",
        waiting: "削除しています…（0/1）",
    },
];

fn open_remove(root: &mut Root, cx: &mut Context<Root>) {
    root.open_worktree_remove(&worktree::key("m1", "/repo-wt"), cx);
}

#[cfg(not(feature = "canary"))]
fn open_bulk(root: &mut Root, cx: &mut Context<Root>) {
    root.open_bulk_remove(&[worktree::key("m1", "/repo-wt")], cx);
}

/// A window's text system that keeps what is drawn.
fn app() -> (Arc<Written>, TestAppContext) {
    let written = Arc::new(Written::default());
    let app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
    (written, app)
}

/// The session s1 open with the focus in its message box, connected to a hub that hands over what it is sent of `kinds`.
/// box has the repository /repo with the worktree /repo-wt, in which the session o1 was started outside Gasho.
fn window<'a>(
    app: &'a mut TestAppContext,
    kinds: &'static [&'static str],
) -> (Entity<Root>, &'a mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(kinds);
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let live = root.live_mut().expect("the tests' window is connected");
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "0.99.0", "canRemoveWorktree": true, "canEnd": true,
                "repos": [{"path": "/repo", "worktrees": [{"path": "/repo-wt", "branch": "feat"}]}],
                "sessions": [
                    {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"},
                    {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle", "name": "二つ目"},
                    {"sessionId": "o1", "cwd": "/repo-wt", "managed": false, "status": "idle", "pid": 100,
                        "name": "端末", "worktree": {"path": "/repo-wt", "repo": "/repo", "branch": "feat"}}
                ]
            }))
            .expect("a machine"),
        ]
        .into();
        root
    });
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(1000.)));
    settle(&root, cx);
    let message = message_box(&root, cx);
    cx.update(|window, cx| window.focus(&message, cx));
    settle(&root, cx);
    (root, cx, next)
}

fn message_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> FocusHandle {
    root.read_with(cx, |root, cx| root.focus(INPUT, cx))
}

fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Drawn until what comes in has come in.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    draw(root, cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    draw(root, cx);
    draw(root, cx);
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, open: Opens) {
    root.update(cx, open);
    settle(root, cx);
    assert!(is_open(root, cx), "it opens");
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &'static str) {
    cx.simulate_keystrokes(keys);
    settle(root, cx);
}

fn is_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.dialog_open(cx))
}

fn waits(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(
        cx,
        |root, cx| matches!(&root.screen, Screen::Connected(live) if live.modal_busy(cx)),
    )
}

/// The hub's `answer` to `request`.
fn answers(root: &Entity<Root>, cx: &mut VisualTestContext, request: &Value, answer: Value) {
    let event = json!({
        "type": "command.result", "requestId": request["requestId"], "machine": "m1", "result": answer
    });
    root.update(cx, |root, cx| root.ws_event(hub_event(event), cx));
    settle(root, cx);
}

fn lose_the_connection(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        cx.notify();
    });
    settle(root, cx);
}

/// How dark each backdrop over the window is, of 0 to 1: one for each dialog and palette.
fn backdrops(cx: &mut VisualTestContext) -> Vec<f32> {
    let (width, scale, quads) = cx.update(|window, _| {
        let width = window.viewport_size().width;
        (width, window.scale_factor(), window.painted_quads())
    });
    quads
        .iter()
        .filter(|quad| Pixels::from(quad.bounds.size.width.0 / scale) >= width)
        .filter_map(|quad| quad.background.as_solid())
        .filter(|color| color.l == 0. && color.a > 0. && color.a < 0.9)
        .map(|color| color.a)
        .collect()
}

/// What is drawn of the window now. Its lines are laid out again in another size, as those drawn a frame ago are not.
fn drawn_now(written: &Written, root: &Entity<Root>, cx: &mut VisualTestContext) {
    let size = cx.update(|window, _| window.rem_size());
    let mut draw_in = |size: Pixels| {
        cx.update(|window, _| {
            window.set_rem_size(size);
            window.refresh();
        });
        draw(root, cx);
    };
    written.clear();
    draw_in(size + px(1.));
    draw_in(size);
}

fn drew(written: &Written, root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) -> bool {
    drawn_now(written, root, cx);
    written.says(text)
}

// 完了の条件 1: opened with the focus on its cancel, one Tab from what does it; it waits, saying so, with nothing
// closing it; the answer closes it and gives the focus back.
#[test]
fn each_is_done_by_the_keys_and_closes_once_answered() {
    for asks in ASKS {
        let (written, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        let message = message_box(&root, cx);
        open(&root, cx, asks.open);
        assert!(drew(&written, &root, cx, asks.title), "{}", asks.title);
        assert!(written.drew(asks.run), "{}", asks.run);
        assert!(!waits(&root, cx));
        assert_eq!(backdrops(cx).len(), 1, "{}", asks.title);

        press(&root, cx, "tab enter");
        let sent = next();
        assert_eq!(sent["type"], asks.sends);
        assert!(waits(&root, cx));
        assert!(drew(&written, &root, cx, asks.waiting), "{}", asks.waiting);
        assert!(!written.drew(asks.run));

        // Nothing closes it meanwhile, nor does it again.
        press(&root, cx, "escape");
        press(&root, cx, "enter");
        cx.simulate_click(point(px(2.), px(500.)), Modifiers::none());
        settle(&root, cx);
        assert!(is_open(&root, cx) && waits(&root, cx), "{}", asks.title);

        answers(&root, cx, &sent, json!({"ok": true, "ended": ["o1"]}));
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert_eq!(backdrops(cx).len(), 0);
        assert!(cx.update(|window, _| message.is_focused(window)), "{}", asks.title);
        leave(&root, cx);
    }
}

// 完了の条件 1: what gasho-hub says of a failure is in the dialog, which can be tried again by the same key, the
// failure said no more, and be closed.
#[test]
fn each_says_why_it_failed_and_is_tried_again() {
    for asks in ASKS {
        let (written, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        let message = message_box(&root, cx);
        open(&root, cx, asks.open);
        press(&root, cx, "tab enter");
        answers(&root, cx, &next(), json!({"ok": false, "error": "だめでした"}));
        assert!(is_open(&root, cx) && !waits(&root, cx), "{}", asks.title);
        assert!(drew(&written, &root, cx, "だめでした"), "{}", asks.title);
        assert!(written.drew(asks.run), "{}", asks.run);

        press(&root, cx, "enter");
        let again = next();
        assert_eq!(again["type"], asks.sends, "the focus stayed on its button");
        assert!(waits(&root, cx));
        // The row of a worktree says why until it is answered again.
        if !asks.title.contains("件") {
            assert!(!drew(&written, &root, cx, "だめでした"), "{}", asks.title);
        }
        answers(&root, cx, &again, json!({"ok": false, "error": "まただめでした"}));
        assert!(drew(&written, &root, cx, "まただめでした"), "{}", asks.title);

        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert!(cx.update(|window, _| message.is_focused(window)), "{}", asks.title);
        leave(&root, cx);
    }
}

// 完了の条件 2: the answer will not come: it says so, and closes.
#[test]
fn each_that_waits_as_the_connection_is_lost_says_so_and_can_be_closed() {
    for asks in ASKS {
        let (written, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        open(&root, cx, asks.open);
        press(&root, cx, "tab enter");
        let sent = next();
        assert!(waits(&root, cx));

        lose_the_connection(&root, cx);
        assert!(is_open(&root, cx) && !waits(&root, cx), "{}", asks.title);
        assert!(drew(&written, &root, cx, &result_lost()), "{}", asks.title);
        assert!(written.drew(asks.run), "{}", asks.run);

        // An answer that comes all the same is no longer its.
        answers(&root, cx, &sent, json!({"ok": true}));
        assert!(is_open(&root, cx), "{}", asks.title);
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", asks.title);
        leave(&root, cx);
    }
}

// With no connection to send it on, it says so at once.
#[test]
fn each_that_cannot_be_sent_says_so_and_stays() {
    for asks in ASKS {
        let (written, mut app) = app();
        let (root, cx, _next) = window(&mut app, ALL);
        leave(&root, cx);
        open(&root, cx, asks.open);
        press(&root, cx, "tab enter");
        assert!(is_open(&root, cx) && !waits(&root, cx), "{}", asks.title);
        assert!(drew(&written, &root, cx, &not_connected()), "{}", asks.title);
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", asks.title);
    }
}

// 完了の条件 1: Esc, a press beside it, and its cancel by the pointer or by Enter close it with nothing sent.
#[test]
fn each_is_left_with_nothing_done() {
    for asks in ASKS {
        let (_, mut app) = app();
        let (root, cx, _next) = window(&mut app, ALL);
        let message = message_box(&root, cx);
        for leaves in ["escape", "enter", "beside"] {
            open(&root, cx, asks.open);
            match leaves {
                "beside" => {
                    cx.simulate_click(point(px(2.), px(500.)), Modifiers::none());
                    settle(&root, cx);
                }
                key => press(&root, cx, key),
            }
            assert!(!is_open(&root, cx), "{leaves}: {}", asks.title);
            assert_eq!(backdrops(cx).len(), 0, "{leaves}: {}", asks.title);
            assert!(
                cx.update(|window, _| message.is_focused(window)),
                "{leaves}: {}",
                asks.title
            );
        }
        leave(&root, cx);
    }
}

// 完了の条件 3: Esc closes the palette alone, and the focus goes back by turns: to the dialog's cancel, then to the
// message box.
#[test]
fn esc_closes_the_palette_over_each_before_it() {
    for asks in ASKS {
        let (_, mut app) = app();
        let (root, cx, _next) = window(&mut app, ALL);
        let message = message_box(&root, cx);
        open(&root, cx, asks.open);
        cx.update(|window, cx| root.update(cx, |root, cx| root.toggle_palette(window, cx)));
        settle(&root, cx);
        assert_eq!(backdrops(cx).len(), 2, "{}", asks.title);

        press(&root, cx, "escape");
        assert!(!root.read_with(cx, |root, cx| root.palette_open(cx)), "{}", asks.title);
        assert!(is_open(&root, cx), "{}", asks.title);
        // On its cancel again: Enter leaves it.
        press(&root, cx, "enter");
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert!(cx.update(|window, _| message.is_focused(window)), "{}", asks.title);

        open(&root, cx, asks.open);
        cx.update(|window, cx| root.update(cx, |root, cx| root.toggle_palette(window, cx)));
        settle(&root, cx);
        press(&root, cx, "escape");
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert!(cx.update(|window, _| message.is_focused(window)), "{}", asks.title);
        leave(&root, cx);
    }
}

// 完了の条件 4: a dialog that confirms and one that does not give way to each other: one is drawn at a time, and the
// focus goes back to what had it before the first.
#[test]
fn a_dialog_that_confirms_and_another_are_never_open_together() {
    fn repos(root: &mut Root, cx: &mut Context<Root>) {
        root.open_dialog(Dialog::Repos(Repos::default()), cx);
    }
    for asks in ASKS {
        let (written, mut app) = app();
        let (root, cx, _next) = window(&mut app, ALL);
        let repos: Opens = repos;
        for (first, then, confirms) in [(asks.open, repos, false), (repos, asks.open, true)] {
            open(&root, cx, first);
            assert_eq!(backdrops(cx).len(), 1, "{}", asks.title);
            root.update(cx, then);
            for _ in 0..3 {
                draw(&root, cx);
                assert!(backdrops(cx).len() <= 1, "{}", asks.title);
            }
            settle(&root, cx);
            assert_eq!(backdrops(cx).len(), 1, "{}", asks.title);
            assert_eq!(drew(&written, &root, cx, asks.title), confirms, "{}", asks.title);
            press(&root, cx, "escape");
            assert!(!is_open(&root, cx), "{}", asks.title);
            assert_eq!(backdrops(cx).len(), 0, "{}", asks.title);
        }
        leave(&root, cx);
    }
}

// Signed out while it waits: it goes with the rest, and what answers it later finds nothing.
#[test]
fn each_goes_with_the_sign_out_though_it_waits() {
    for asks in ASKS {
        let (written, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        open(&root, cx, asks.open);
        press(&root, cx, "tab enter");
        next();
        assert!(waits(&root, cx));
        root.update(cx, |root, cx| {
            root.ws_event(ws::Event::Unauthorized, cx);
            cx.notify();
        });
        settle(&root, cx);
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert_eq!(backdrops(cx).len(), 0, "{}", asks.title);
        assert!(!drew(&written, &root, cx, asks.title), "{}", asks.title);
    }
}

// The one open gives way to another of its kind where it stands: neither comes in again.
#[test]
fn one_opened_over_another_of_its_kind_does_not_come_in_again() {
    let (_, mut app) = app();
    let (root, cx, _next) = window(&mut app, ALL);
    open(&root, cx, open_remove);
    let come_in = backdrops(cx);
    root.update(cx, open_remove);
    draw(&root, cx);
    assert_eq!(backdrops(cx), come_in);

    // Another kind does.
    root.update(cx, |root, cx| root.ask_remove("m1", "s2", cx));
    draw(&root, cx);
    assert_ne!(backdrops(cx), come_in);
    settle(&root, cx);
    assert_eq!(backdrops(cx), come_in);
    leave(&root, cx);
}

// In a window lower than the dialog, Tab brings the button it comes to into view (decided for 4rtofl/Gasho.GPUI#1130:
// the dialogs did not before).
#[test]
fn tab_brings_the_button_of_a_dialog_taller_than_the_window_into_view() {
    let (_, mut app) = app();
    let (root, cx, _next) = window(&mut app, ALL);
    cx.simulate_resize(size(px(1000.), px(240.)));
    open(&root, cx, open_remove);
    let in_view = |cx: &mut VisualTestContext| {
        let red = theme::to_hex(rgb(DANGER));
        let quads = cx.update(|window, _| window.painted_quads());
        quads.iter().any(|quad| {
            let button = (quad.background.as_solid()).is_some_and(|color| theme::to_hex(color.into()) == red);
            button && quad.bounds.intersect(&quad.content_mask.bounds) == quad.bounds
        })
    };
    assert!(!in_view(cx), "it is under the window's foot");
    press(&root, cx, "tab");
    assert!(in_view(cx));
    leave(&root, cx);
}

// Revoking a device goes over HTTP: the connection lost meanwhile changes nothing, and its answer still comes.
#[gpui::test]
fn revoking_a_device_waits_on_as_the_connection_is_lost(app: &mut TestAppContext) {
    let (asked_tx, asked) = mpsc::channel();
    let (reply, reply_rx) = mpsc::channel::<Reply>();
    let (root, cx, dir, _socket, _sockets) = connected(app, move |request| {
        if request.method == "GET" || !request.path.starts_with("/api/devices/") {
            return hub(request);
        }
        asked_tx.send(request.route()).ok();
        reply_rx.recv_timeout(Duration::from_secs(5)).expect("the test's reply")
    });
    root.update(cx, |root, cx| {
        let device = json!({"id": "d2", "kind": "browser", "name": "phone", "createdAt": 0, "lastSeenAt": null});
        let device = serde_json::from_value(device).expect("a device");
        assert!(root.open_device_revoke(&device, cx));
    });
    settle(&root, cx);
    press(&root, cx, "tab enter");
    assert!(waits(&root, cx));
    asked.recv_timeout(Duration::from_secs(5)).expect("it is asked for");

    lose_the_connection(&root, cx);
    assert!(is_open(&root, cx) && waits(&root, cx), "its answer still comes");
    press(&root, cx, "escape");
    assert!(is_open(&root, cx));
    reply.send(Reply::json(200, r#"{"ok":true}"#)).unwrap();
    run_until(cx, |cx| !is_open(&root, cx));
    settle(&root, cx);
    assert_eq!(backdrops(cx).len(), 0);
    end(&root, cx, dir);
}

/// What the app is sent of what the dialogs send.
const ALL: &[&str] = &[
    "repo.unregister",
    "session.remove",
    "session.end",
    "daemon.update",
    "worktree.remove",
];

/// Lets the connection go, for its thread to end before the test does.
fn leave(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let client = root.update(cx, |root, _| root.live_mut().and_then(|live| live.ws.take()));
    if let Some((client, _)) = client {
        client.stop();
    }
}
