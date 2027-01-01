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

use super::super::connection_tests::{connected, hub};
use super::super::detail::layer_tests::Written;
use super::super::devices::{UpdateAsk, UpdateDialog};
use super::super::parts::{drawn, run_until, window_for_test};
use super::super::plus_menu::PlusItem;
use super::super::reconnect::tests::end;
use super::super::test_hub::{Reply, ws_hub};
use super::super::tests::{connect_for_test, hub_event, root_for_test};
use super::super::theme;
use super::super::{INPUT, Popover};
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
                    busy: None,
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
    let message = message_box(&root, cx);
    cx.update(|window, cx| window.focus(&message, cx));
    settle_until(&root, cx, "message box focused", |root, cx| {
        let message = message_box(root, cx);
        cx.update(|window, _| message.is_focused(window))
    });
    (root, cx, next)
}

fn message_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> FocusHandle {
    root.read_with(cx, |root, cx| root.focus(INPUT, cx))
}

const MAX_SETTLE_FRAMES: usize = 8;

pub(super) fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Draws until `done` holds, advancing the virtual clock once if a single frame was not enough, and panics if the frame
/// cap is reached without observing completion.
pub(super) fn settle_until(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    what: &str,
    mut done: impl FnMut(&Entity<Root>, &mut VisualTestContext) -> bool,
) {
    draw(root, cx);
    if done(root, cx) {
        return;
    }
    cx.executor().advance_clock(Duration::from_secs(1));
    for _ in 1..MAX_SETTLE_FRAMES {
        draw(root, cx);
        if done(root, cx) {
            return;
        }
    }
    panic!("did not settle within {MAX_SETTLE_FRAMES} frames: {what}");
}

/// Draws once to start any enter/leave animation, advances the virtual clock past it, and draws the settled frame.
pub(super) fn settle_motion(root: &Entity<Root>, cx: &mut VisualTestContext) {
    draw(root, cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    draw(root, cx);
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, open: Opens) {
    root.update(cx, open);
    settle_motion(root, cx);
    assert!(is_open(root, cx), "it opens");
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &'static str) {
    cx.simulate_keystrokes(keys);
    settle_motion(root, cx);
}

fn press_key(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &'static str) {
    cx.simulate_keystrokes(keys);
    draw(root, cx);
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
    settle_motion(root, cx);
}

fn lose_the_connection(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        cx.notify();
    });
    settle_motion(root, cx);
}

/// How dark each backdrop over the window is, of 0 to 1: one for each dialog and palette.
pub(super) fn backdrops(cx: &mut VisualTestContext) -> Vec<f32> {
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
        press_key(&root, cx, "escape");
        press_key(&root, cx, "enter");
        cx.simulate_click(point(px(2.), px(500.)), Modifiers::none());
        draw(&root, cx);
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
                    settle_motion(&root, cx);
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
        settle_motion(&root, cx);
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
        settle_motion(&root, cx);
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
            draw(&root, cx);
            assert!(backdrops(cx).len() <= 1, "{}", asks.title);
            cx.executor().advance_clock(Duration::from_millis(75));
            draw(&root, cx);
            assert!(backdrops(cx).len() <= 1, "{}", asks.title);
            cx.executor().advance_clock(Duration::from_secs(1));
            draw(&root, cx);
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
        settle_motion(&root, cx);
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
    cx.executor().advance_clock(Duration::from_secs(1));
    draw(&root, cx);
    assert_eq!(backdrops(cx), come_in);
    leave(&root, cx);
}

// Whichever takes the place of whichever, in the frame it does one is drawn, never both and never none.
#[test]
fn one_that_takes_the_place_of_another_is_drawn_alone_from_the_first_frame() {
    let (written, mut app) = app();
    let (root, cx, _next) = window(&mut app, ALL);
    for (first, then) in ASKS.iter().zip(ASKS.iter().cycle().skip(1)) {
        open(&root, cx, first.open);
        written.clear();
        root.update(cx, then.open);
        cx.run_until_parked();
        assert!(written.drew(then.title), "{}", then.title);
        assert!(backdrops(cx).len() <= 1, "{} over {}", then.title, first.title);
        cx.executor().advance_clock(Duration::from_secs(1));
        draw(&root, cx);
        drawn_now(&written, &root, cx);
        // The whole line: a title may have another in it.
        assert!(!written.drew(first.title), "{}", first.title);
        assert_eq!(backdrops(cx).len(), 1, "{}", then.title);
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", then.title);
        assert_eq!(backdrops(cx).len(), 0, "{}", then.title);
    }
    leave(&root, cx);
}

// The focus comes back once, as it closes, however often it is drawn after that; and goes from the message box once.
#[test]
fn the_focus_goes_to_each_once_and_comes_back_once() {
    for asks in ASKS {
        let (_, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        let message = message_box(&root, cx);
        let moved = Rc::new(std::cell::Cell::new((0, 0)));
        let _heard = cx.update(|window, cx| {
            root.update(cx, |_, cx| {
                let (left, came) = (moved.clone(), moved.clone());
                [
                    cx.on_blur(&message, window, move |_, _, _| left.update(|(l, c)| (l + 1, c))),
                    cx.on_focus(&message, window, move |_, _, _| came.update(|(l, c)| (l, c + 1))),
                ]
            })
        });
        let draws = |cx: &mut VisualTestContext| (0..3).for_each(|_| draw(&root, cx));
        open(&root, cx, asks.open);
        draws(cx);
        assert_eq!(moved.get(), (1, 0), "{}", asks.title);
        press(&root, cx, "escape");
        draws(cx);
        assert_eq!(moved.get(), (1, 1), "{}", asks.title);

        open(&root, cx, asks.open);
        press(&root, cx, "tab enter");
        let request = next();
        draws(cx);
        assert_eq!(moved.get(), (2, 1), "{}", asks.title);
        answers(&root, cx, &request, json!({"ok": true}));
        assert!(!is_open(&root, cx), "{}", asks.title);
        draws(cx);
        assert_eq!(moved.get(), (2, 2), "{}", asks.title);
        leave(&root, cx);
    }
}

// Open or not, nothing is drawn by itself: the window drawn once more is drawn once.
#[test]
fn nothing_is_drawn_again_while_each_stays_as_it_is() {
    for asks in ASKS {
        let (_, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        let overlay = root.read_with(cx, |root, _| root.overlay.entity_id());
        let times = || (drawn::times(root.entity_id()), drawn::times(overlay));
        let stays = |what: &str, cx: &mut VisualTestContext| {
            let before = times();
            cx.run_until_parked();
            assert_eq!(times(), before, "{what}: {}", asks.title);
            draw(&root, cx);
            let (root_before, overlay_before) = before;
            let (root_now, overlay_now) = times();
            assert_eq!(root_now, root_before + 1, "{what}: {}", asks.title);
            assert!(overlay_now <= overlay_before + 1, "{what}: {}", asks.title);
        };
        stays("before", cx);
        open(&root, cx, asks.open);
        stays("open", cx);
        press(&root, cx, "tab enter");
        answers(&root, cx, &next(), json!({"ok": false, "error": "だめでした"}));
        stays("failed", cx);
        press(&root, cx, "escape");
        stays("closed", cx);
        leave(&root, cx);
    }
}

// What the one before waited for ends with it: the one opened as soon as it was answered neither closes nor says
// anything of it.
#[test]
fn one_opened_as_another_is_answered_is_left_as_it_is() {
    for (asks, then) in ASKS.iter().zip(ASKS.iter().cycle().skip(1)) {
        for ok in [true, false] {
            let (written, mut app) = app();
            let (root, cx, next) = window(&mut app, ALL);
            open(&root, cx, asks.open);
            press(&root, cx, "tab enter");
            let event = json!({
                "type": "command.result", "requestId": next()["requestId"], "machine": "m1",
                "result": {"ok": ok, "error": "だめでした"}
            });
            root.update(cx, |root, cx| {
                root.ws_event(hub_event(event), cx);
                (then.open)(root, cx);
            });
            settle_motion(&root, cx);
            assert!(is_open(&root, cx) && !waits(&root, cx), "{}", then.title);
            assert!(drew(&written, &root, cx, then.title), "{}", then.title);
            assert!(!written.drew("だめでした"), "{}", then.title);
            assert_eq!(backdrops(cx).len(), 1, "{}", then.title);
            press(&root, cx, "escape");
            assert!(!is_open(&root, cx), "{}", then.title);
            leave(&root, cx);
        }
    }
}

// In a window lower than the dialog, Tab brings the button it comes to into view (decided for 4rtofl/Gasho.GPUI#1130:
// the dialogs did not before).
#[test]
fn tab_brings_the_button_of_a_dialog_taller_than_the_window_into_view() {
    let (_, mut app) = app();
    let (root, cx, _next) = window(&mut app, ALL);
    cx.simulate_resize(size(px(1000.), px(240.)));
    open(&root, cx, open_remove);
    // Whether the red button, painted in parts for its round corners, is whole in the window.
    let in_view = |cx: &mut VisualTestContext| {
        let red = theme::to_hex(rgb(RED_600));
        let quads = cx.update(|window, _| window.painted_quads());
        let parts = quads
            .iter()
            .filter(|quad| (quad.background.as_solid()).is_some_and(|color| theme::to_hex(color.into()) == red));
        let shown = parts.map(|quad| (quad.bounds, quad.bounds.intersect(&quad.content_mask.bounds)));
        let shown = shown.reduce(|(whole, seen), (_, part)| (whole, seen.union(&part)));
        shown.is_some_and(|(whole, seen)| whole == seen)
    };
    assert!(!in_view(cx), "it is under the window's foot");
    press_key(&root, cx, "tab");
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
        assert!(root.open_device_revoke(&device, vec![], cx));
    });
    settle_motion(&root, cx);
    press(&root, cx, "tab enter");
    assert!(waits(&root, cx));
    asked.recv_timeout(Duration::from_secs(5)).expect("it is asked for");

    lose_the_connection(&root, cx);
    assert!(is_open(&root, cx) && waits(&root, cx), "its answer still comes");
    press_key(&root, cx, "escape");
    assert!(is_open(&root, cx));
    reply.send(Reply::json(200, r#"{"ok":true}"#)).unwrap();
    run_until(cx, |cx| !is_open(&root, cx));
    settle_until(&root, cx, "backdrop cleared", |_, cx| backdrops(cx).is_empty());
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
    "plugin.update",
];

/// Lets the connection go, for its thread to end before the test does.
fn leave(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let client = root.update(cx, |root, _| root.live_mut().and_then(|live| live.ws.take()));
    if let Some((client, _)) = client {
        client.stop();
    }
}

// Tab goes to nothing while the answer is awaited: all of it is disabled. It is then as before.
#[test]
fn tab_passes_over_all_of_each_while_it_waits() {
    for asks in ASKS {
        let (_, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        let stops = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.confirming_stops(cx));
        open(&root, cx, asks.open);
        let free = stops(cx);
        assert!(free.len() >= 2 && free.iter().all(|(_, usable)| *usable), "{free:?}");
        press(&root, cx, "tab enter");
        let request = next();
        assert!(stops(cx).iter().all(|(_, usable)| !usable), "{}", asks.title);
        answers(&root, cx, &request, json!({"ok": false, "error": "だめでした"}));
        assert_eq!(stops(cx), free, "{}", asks.title);
        leave(&root, cx);
    }
}

/// Those that wait for no answer: they close as they are confirmed, and what they do goes on without them.
const AT_ONCE: &[Asks] = &[
    Asks {
        sends: "plugin.update",
        open: |root, cx| {
            let machines = &mut root.live_mut().expect("connected").machines;
            machines.plugins =
                serde_json::from_value(json!([{"id": "a", "manifest": {"name": "a", "version": "1.0.0"}}]))
                    .expect("a plugin");
            machines.catalog = serde_json::from_value(
                json!({"repo": "r", "checkedAt": 1, "plugins": [{"id": "a", "version": "1.1.0", "api": "1.0"}]}),
            )
            .expect("a catalog");
            let targets = gasho_gpui::plugin::update_targets(&machines.plugins, machines.catalog.as_ref());
            root.go(Route::Plugins, cx);
            root.open_dialog(Dialog::Plugin(PluginConfirm::new(PluginAsk::UpdateAll(targets))), cx);
        },
        title: "1 個のプラグインを更新しますか？",
        run: "更新する",
        waiting: "",
    },
    #[cfg(feature = "canary")]
    Asks {
        sends: "worktree.remove",
        open: open_remove,
        title: "worktree を削除しますか？",
        run: "削除する",
        waiting: "",
    },
    #[cfg(feature = "canary")]
    Asks {
        sends: "worktree.remove",
        open: |root, cx| root.open_bulk_remove(&[worktree::key("m1", "/repo-wt")], cx),
        title: "1 件の worktree を削除しますか？",
        run: "1 件を削除する",
        waiting: "",
    },
];

// 完了の条件 1: these too are opened, left by Esc, and done by the keys once.
#[test]
fn each_that_waits_for_no_answer_closes_as_it_is_confirmed() {
    for asks in AT_ONCE {
        let (written, mut app) = app();
        let (root, cx, next) = window(&mut app, ALL);
        open(&root, cx, asks.open);
        assert!(drew(&written, &root, cx, asks.title), "{}", asks.title);
        assert!(written.drew(asks.run), "{}", asks.run);
        assert_eq!(backdrops(cx).len(), 1, "{}", asks.title);
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert_eq!(backdrops(cx).len(), 0, "{}", asks.title);

        // What is sent first is what this one sends: the one left sent nothing.
        open(&root, cx, asks.open);
        press(&root, cx, "tab enter");
        assert_eq!(next()["type"], asks.sends);
        assert!(!is_open(&root, cx), "{}", asks.title);
        assert_eq!(backdrops(cx).len(), 0, "{}", asks.title);
        leave(&root, cx);
    }
}

// An answer dropped with nothing told is a lost one: the dialog says so, and does not wait for ever.
#[test]
fn an_answer_nobody_tells_any_more_is_said_to_be_lost() {
    let (_, mut app) = app();
    let (root, cx, next) = window(&mut app, ALL);
    open(&root, cx, ASKS[0].open);
    press(&root, cx, "tab enter");
    next();
    root.update(cx, |root, cx| match &mut root.overlay.as_mut(cx).dialog {
        Some(Dialog::RepoUnregister(d)) => drop(d.busy.take().expect("it waits")),
        _ => panic!("another dialog"),
    });
    settle_until(&root, cx, "lost error shown", |root, cx| {
        root.read_with(cx, |root, cx| root.confirming_error(cx).is_some())
    });
    let told = root.read_with(cx, |root, cx| root.confirming_error(cx));
    assert_eq!(told, Some(result_lost().into()));
    press(&root, cx, "escape");
    assert!(!is_open(&root, cx));
    leave(&root, cx);
}

// One that opens in the very update another closes in is not taken for that one.
#[test]
fn one_opened_as_another_closes_stays_open() {
    let (written, mut app) = app();
    let (root, cx, _next) = window(&mut app, ALL);
    let (first, then) = (&ASKS[0], &ASKS[1]);
    open(&root, cx, first.open);
    let host = root.read_with(cx, |root, cx| {
        let hosted = root.overlay.read(cx).hosted.as_ref();
        hosted.expect("it asks to confirm").host.clone()
    });
    cx.update(|window, cx| {
        host.update(cx, |host, cx| host.close(window, cx));
        root.update(cx, then.open);
    });
    settle_motion(&root, cx);
    assert!(is_open(&root, cx));
    assert!(drew(&written, &root, cx, then.title));
    assert_eq!(backdrops(cx).len(), 1);
    leave(&root, cx);
}

// A list of the message box that is still open under a dialog has none of its keys.
#[test]
fn tab_goes_on_in_a_dialog_over_an_open_list_of_the_message_box() {
    let (_, mut app) = app();
    let (root, cx, next) = window(&mut app, ALL);
    let asks = &ASKS[0];
    root.update(cx, |root, _| {
        root.plus_for_test = vec![PlusItem {
            id: "later",
            label: "あとで送る".into(),
            icon: "plus",
            disabled: None,
            run: |_, _, _| {},
        }];
        root.popover = Some(Popover::Plus);
    });
    draw(&root, cx);
    open(&root, cx, asks.open);
    assert_eq!(
        root.read_with(cx, |root, _| root.popover),
        Some(Popover::Plus),
        "it is open under the dialog"
    );
    press(&root, cx, "tab enter");
    assert_eq!(next()["type"], asks.sends);
    leave(&root, cx);
}

#[test]
#[should_panic(expected = "impossible condition")]
fn settle_until_panics_when_condition_is_never_met() {
    let (_, mut app) = app();
    let (root, cx, _next) = window(&mut app, ALL);
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        settle_until(&root, cx, "impossible condition", |_, _| false);
    }));
    leave(&root, cx);
    if let Err(payload) = panic {
        std::panic::resume_unwind(payload);
    }
}
