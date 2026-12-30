// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The message box as a view of its own (4rtofl/Gasho.Epic#1890): what is typed, attached and picked in it draws
//! neither the rest of the window's state nor the conversation again. What the IME converts, what takes the keys first,
//! what is kept of it as sessions are changed, and where the conversation ends are as they were when it was the
//! window's own.

use std::time::Duration;

use gasho_gpui::attachment::IncomingFile;
use gasho_gpui::{attachment::AttachmentQueue, ws};
use gpui::{
    Bounds, Context, Entity, EntityInputHandler, Focusable, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, Window, px, size,
};
use serde_json::{Value, json};

use super::super::input::TextInput;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::root_for_test;
use super::super::{INPUT, Popover, Root, Screen, anim};

/// The session s1 open on m1, idle, with what `session` says of it besides, and s2; the conversation as a whole, or its
/// turns a page at a time (`paged`). The box has the keys.
fn window(app: &mut TestAppContext, session: Value, paged: bool) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let mut s1 = json!({
        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "agent": "claude", "features": ["files"],
        "model": "Opus 5.5", "effort": "high"
    });
    s1.as_object_mut()
        .expect("an object")
        .extend(session.as_object().expect("an object").clone());
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "canListSkills": true,
            "features": ["files", "skills", "model", "effort"],
            "models": [{"id": "opus", "name": "Opus 5.5"}, {"id": "sonnet", "name": "Sonnet 5.5"}],
            "sessions": [s1, {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle", "agent": "claude"}]
        }]))
        .expect("a working server");
        live.follow_open_session();
        let detail = live.detail.as_mut().expect("the session is open");
        detail.skills = serde_json::from_value(json!([
            {"name": "review", "description": "差分を読む"}, {"name": "release", "description": "版を出す"}
        ]))
        .expect("skills");
        detail.transcript.entries = serde_json::from_value(json!([
            {"uuid": "u0", "role": "user", "blocks": [{"type": "text", "text": "調べて"}]},
            {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": "段落。\n\n".repeat(60)}]}
        ]))
        .expect("entries");
        if paged {
            detail.transcript.turns =
                serde_json::from_value(json!([{"index": 0, "uuid": "u0", "prompt": "調べて"}])).expect("turns");
        }
        root
    });
    // As `Root::new` listens to the box.
    root.update_in(cx, |root, window, cx| {
        let input = root.field(INPUT, cx).clone();
        cx.subscribe_in(&input, window, |root, _, event, window, cx| {
            root.input_event(INPUT, event, window, cx)
        })
        .detach();
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1280.), px(900.)));
    let field = message(&root, cx);
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    settle(&root, cx);
    // gpui draws the whole window again as the keyboard is used after the mouse.
    cx.simulate_keystrokes("f1");
    settle(&root, cx);
    (root, cx)
}

/// Drawn until what is measured as it is drawn is known, and what moves has come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn message(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    root.read_with(cx, |root, cx| root.field(INPUT, cx).clone())
}

fn text(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    message(root, cx).read_with(cx, |field, _| field.text().to_owned())
}

fn act(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>)) {
    root.update_in(cx, f);
    cx.run_until_parked();
}

/// What is attached in the box.
fn attached(root: &Entity<Root>, cx: &mut VisualTestContext) -> AttachmentQueue {
    root.read_with(cx, |root, _| {
        root.detail_ref().map(|d| d.attachments.clone()).unwrap_or_default()
    })
}

/// The row chosen of the "/" list, that of the ":" list, and that lit of the open list of the toolbar.
fn chosen(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Option<usize>, usize, Option<usize>) {
    root.read_with(cx, |root, cx| {
        let detail = root.detail_ref().expect("the session is open");
        (detail.slash_active, detail.emoji_active, root.lit_list_row(cx))
    })
}

fn attach(root: &mut Root, name: &str, cx: &mut Context<Root>) {
    let file = IncomingFile {
        name: name.into(),
        mime: None,
        dedup: None,
        bytes: b"a".to_vec(),
    };
    root.finish_attach("m1", "s1", vec![(file, None)], Vec::new(), cx);
}

/// `text` was sent to s1 before.
fn remember(root: &mut Root, text: &str, cx: &mut Context<Root>) {
    root.update_composer(cx, |composer| composer.remember(("m1".into(), "s1".into()), text));
}

#[track_caller]
fn at(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn"))
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

/// How many times the window's state and the conversation were drawn again as `act` was done.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.parts.conversation.entity_id());
    let times = || (drawn::times(root.entity_id()), drawn::times(conversation));
    let before = times();
    act(cx);
    cx.run_until_parked();
    let after = times();
    (after.0 - before.0, after.1 - before.1)
}

/// Where the conversation is laid out.
fn conversation(root: &Entity<Root>, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    root.read_with(cx, |root, _| root.parts.conversation_place())
        .expect("the conversation is laid out")
        .bounds
}

// 完了の条件 1: 入力欄に打つだけでは、会話の本文も、画面全体の状態も描き直されない.
#[gpui::test]
fn what_is_typed_draws_the_box_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    assert_eq!(
        drawn_by(&root, cx, |cx| cx.simulate_input("h")),
        (0, 0),
        "the first letter"
    );
    assert_eq!(
        drawn_by(&root, cx, |cx| cx.simulate_input("ello")),
        (0, 0),
        "more of them"
    );
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_keystrokes("backspace")), (0, 0));
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_keystrokes("left")), (0, 0));
    assert_eq!(text(&root, cx), "hell");
}

// 完了の条件 1.
#[gpui::test]
fn what_is_typed_under_the_pages_draws_the_box_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), true);
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("hello")), (0, 0));
    assert_eq!(text(&root, cx), "hello");
}

// 完了の条件 1: 変換中の文字も同じ. 完了の条件 2: 変換中の Enter と Esc は IME のもので、送らず、一覧も閉じない.
#[gpui::test]
fn what_the_ime_converts_draws_the_box_alone_and_keeps_enter_and_esc(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    let field = message(&root, cx);
    let convert = |to: &str, cx: &mut VisualTestContext| {
        let (field, to) = (field.clone(), to.to_owned());
        cx.update(|window, cx| {
            field.update(cx, |field, cx| {
                field.replace_and_mark_text_in_range(None, &to, None, window, cx)
            })
        });
    };
    assert_eq!(drawn_by(&root, cx, |cx| convert("に", cx)), (0, 0));
    assert_eq!(drawn_by(&root, cx, |cx| convert("にほん", cx)), (0, 0));
    act(&root, cx, |root, window, cx| {
        root.toggle_list(Popover::Model, false, window, cx)
    });
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    act(&root, cx, |root, _, cx| root.close_popover(cx));
    cx.simulate_keystrokes("enter");
    cx.simulate_keystrokes("escape");
    act(&root, cx, |root, _, cx| root.send_input(cx));
    assert_eq!(text(&root, cx), "にほん", "neither sent nor changed");
    assert!(field.read_with(cx, |field, _| field.is_composing()));
    assert!(root.read_with(cx, |root, _| root.pending_inputs.is_empty()));
}

// 完了の条件 1.
#[gpui::test]
fn the_lists_of_the_box_are_gone_through_without_the_window_s_state_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    assert_eq!(
        drawn_by(&root, cx, |cx| cx.simulate_input("/re")),
        (0, 0),
        "the / list comes"
    );
    at(cx, "slash-description-0");
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_keystrokes("down down")), (0, 0));
    assert_eq!(chosen(&root, cx).0, Some(1));
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_keystrokes("escape")), (0, 0));
    assert!(cx.debug_bounds("slash-description-0").is_none(), "Esc puts it away");
    assert_eq!(text(&root, cx), "/re");

    act(&root, cx, |root, _, cx| root.set_value(INPUT, "", cx));
    settle(&root, cx);
    assert_eq!(
        drawn_by(&root, cx, |cx| cx.simulate_input(":rock")),
        (0, 0),
        "the : list comes"
    );
    assert!(root.read_with(cx, |root, cx| root.emoji_matches(cx).is_some()));
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_keystrokes("down")), (0, 0));
    assert_eq!(chosen(&root, cx).1, 1);
    assert_eq!(
        drawn_by(&root, cx, |cx| cx.simulate_keystrokes("enter")),
        (0, 0),
        "one is put"
    );
    assert!(!text(&root, cx).starts_with(':'));
}

// 完了の条件 1.
#[gpui::test]
fn the_model_list_is_gone_through_without_the_window_s_state_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    act(&root, cx, |root, window, cx| {
        root.toggle_list(Popover::Model, true, window, cx)
    });
    settle(&root, cx);
    let before = chosen(&root, cx).2;
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_keystrokes("down")), (0, 0));
    assert_ne!(chosen(&root, cx).2, before);
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    assert_eq!(root.read_with(cx, |root, _| root.popover), None);
}

// 完了の条件 1. 添付の行が出て高さが変わるときは、会話が場所を空けるので 1 回描き直される.
#[gpui::test]
fn files_beside_others_are_attached_and_taken_off_without_the_window_s_state_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    act(&root, cx, |root, _, cx| attach(root, "a.txt", cx));
    settle(&root, cx);
    let times = drawn_by(&root, cx, |cx| act(&root, cx, |root, _, cx| attach(root, "b.txt", cx)));
    assert_eq!(times, (0, 0), "attached");
    let id = attached(&root, cx).ids()[1];
    let times = drawn_by(&root, cx, |cx| {
        act(&root, cx, |root, _, cx| root.remove_attachment(id, cx))
    });
    assert_eq!(times, (0, 0), "taken off");
    assert_eq!(attached(&root, cx).names(), ["a.txt"]);
}

// 完了の条件 1.
#[gpui::test]
fn what_is_drawn_beside_the_box_leaves_it_as_it_was_drawn(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    let (message_box, beside) = root.read_with(cx, |root, _| {
        (
            root.composer.entity_id(),
            [
                root.parts.conversation.entity_id(),
                root.dock.entity_id(),
                root.sidebar_view.entity_id(),
            ],
        )
    });
    let (before, conversation) = (drawn::times(message_box), drawn::times(beside[0]));
    for view in beside {
        cx.update(|_, cx| cx.notify(view));
        cx.run_until_parked();
    }
    assert!(drawn::times(beside[0]) > conversation);
    assert_eq!(drawn::times(message_box), before);
}

// 完了の条件 6: 入力欄の高さが変わっても、会話のページはいつもその上の角の下で終わる.
#[gpui::test]
fn the_pages_end_at_the_box_as_it_grows_and_shrinks(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), true);
    let under = |cx: &mut VisualTestContext| {
        let page = conversation(&root, cx);
        let column = at(cx, "composer-column");
        (page.bottom() - column.top(), column.top())
    };
    let (rest, low) = under(cx);
    assert!(rest >= px(0.), "it goes on under the box: {rest:?}");
    act(&root, cx, |root, _, cx| {
        root.set_value(INPUT, "一\n二\n三\n四\n五\n六\n七\n八", cx)
    });
    assert_eq!(under(cx).0, rest, "in the frame the box grows in");
    settle(&root, cx);
    let (grown, high) = under(cx);
    assert_eq!(grown, rest, "and once it has grown");
    assert!(high < low - px(40.), "it grew: {low:?} {high:?}");
    act(&root, cx, |root, _, cx| root.set_value(INPUT, "", cx));
    assert_eq!(under(cx).0, rest);
    settle(&root, cx);
    assert_eq!(under(cx), (rest, low));
}

// 完了の条件 6: 会話の全体を見せるときは、会話は入力欄の下まで続き、高さが変わると場所を空ける.
#[gpui::test]
fn the_whole_conversation_goes_on_behind_the_box_and_makes_room_for_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    let whole = conversation(&root, cx);
    let kept = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            root.detail_ref().expect("the session is open").composer_height
        })
    };
    let low = kept(cx);
    assert!(whole.bottom() >= at(cx, "message-box").bottom());
    act(&root, cx, |root, _, cx| {
        root.set_value(INPUT, "一\n二\n三\n四\n五\n六\n七\n八", cx)
    });
    settle(&root, cx);
    assert!(kept(cx) > low + px(40.));
    assert_eq!(conversation(&root, cx), whole);
}

// 完了の条件 2: 一覧が開いているあいだの ↑↓ は一覧のもので、履歴を呼び出さない. 閉じると、履歴のものになる.
#[gpui::test]
fn the_arrows_are_the_list_s_while_it_shows_and_the_history_s_after(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    act(&root, cx, |root, _, cx| remember(root, "前の指示", cx));
    cx.simulate_input("/re");
    cx.simulate_keystrokes("up");
    assert_eq!(text(&root, cx), "/re", "the list took it");
    act(&root, cx, |root, _, cx| root.set_value(INPUT, "", cx));
    cx.simulate_keystrokes("up");
    assert_eq!(text(&root, cx), "前の指示");
}

// 完了の条件 6: 書きかけと添付は、セッションを移ると残り、戻ると戻る.
#[gpui::test]
fn what_is_written_and_attached_stays_with_its_session(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    act(&root, cx, |root, _, cx| {
        attach(root, "a.txt", cx);
        root.set_value(INPUT, "s1 の書きかけ", cx);
        root.open_session("m1", "s2", cx);
    });
    assert_eq!((text(&root, cx).as_str(), attached(&root, cx).len()), ("", 0));
    cx.simulate_input("s2");
    act(&root, cx, |root, _, cx| root.open_session("m1", "s1", cx));
    assert_eq!(
        (text(&root, cx).as_str(), attached(&root, cx).len()),
        ("s1 の書きかけ", 1)
    );
    act(&root, cx, |root, _, cx| root.open_session("m1", "s2", cx));
    assert_eq!((text(&root, cx).as_str(), attached(&root, cx).len()), ("s2", 0));
}

// 完了の条件 6: 接続が切れても書きかけと添付はそのまま残り、ログアウトで消える.
#[gpui::test]
fn a_lost_connection_leaves_what_is_written_and_a_sign_out_forgets_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), false);
    act(&root, cx, |root, _, cx| {
        attach(root, "a.txt", cx);
        root.set_value(INPUT, "書きかけ", cx);
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    assert_eq!((text(&root, cx).as_str(), attached(&root, cx).len()), ("書きかけ", 1));
    at(cx, "message-box");
    act(&root, cx, |root, _, cx| {
        root.ws_event(ws::Event::Unauthorized, cx);
        root.forget_written(cx);
    });
    assert!(cx.debug_bounds("message-box").is_none(), "the pairing screen has none");
    act(&root, cx, |root, _, cx| {
        root.screen = root_for_test("m1", "s1", cx).screen;
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.detail = None;
        root.open_session("m1", "s1", cx);
    });
    assert_eq!((text(&root, cx).as_str(), attached(&root, cx).len()), ("", 0));
}

// 完了の条件 6: 狭い窓で一覧のシートが開いているあいだ、その下の入力欄は押せない.
#[gpui::test]
fn the_box_takes_no_press_under_the_sheet_of_the_turns(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}), true);
    cx.simulate_resize(size(px(600.), px(900.)));
    settle(&root, cx);
    act(&root, cx, |root, _, cx| root.set_value(INPUT, "まだ送らない", cx));
    let model = at(cx, "pick-model").center();
    let toggle = at(cx, "turn-list-toggle").center();
    cx.simulate_click(toggle, Modifiers::none());
    settle(&root, cx);
    assert!(at(cx, "turn-sheet-backdrop").contains(&model));
    move_to(cx, model);
    cx.simulate_mouse_down(model, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(model, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(root.read_with(cx, |root, _| root.popover), None);
    assert_eq!(text(&root, cx), "まだ送らない");
}
