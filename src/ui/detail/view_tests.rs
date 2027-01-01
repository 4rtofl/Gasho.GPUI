// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conversation, its pages and the tabs over it as views of their own (4rtofl/Gasho.Epic#1890): what is done
//! elsewhere in the window does not draw the conversation again, and what is done in one of the three draws neither the
//! window's state nor the others. Where the conversation is read as entries come before and after it, and where Tab
//! goes, are as they were when the three were the window's own.

use std::time::Duration;

use gpui::{
    Bounds, Context, Entity, EntityId, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, Window, point, px, size,
};
use serde_json::{Value, json};

use super::super::parts::{drawn, window_for_test};
use super::super::tab_stops::session_tests::{at as focused, round_from_the_box, tab};
use super::super::tests::{hub_event, root_for_test};
use super::super::{Detail, INPUT, PAGE_QUERY, Popover, Root, Route, Screen, anim};

/// The session s1 open on m1, idle, beside eleven others of its worktree: the conversation as a whole, or its three
/// turns a page at a time (`paged`), the last used a skill and ran a command.
fn window(app: &mut TestAppContext, paged: bool) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let sessions: Vec<Value> = (1..=12)
            .map(|i| {
                json!({"sessionId": format!("s{i}"), "cwd": "/repo", "managed": true, "status": "idle",
                    "agent": "claude", "startedAt": i})
            })
            .collect();
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canListSkills": true, "features": ["files", "skills"],
            "sessions": sessions
        }]))
        .expect("a working server");
        live.follow_open_session();
        let detail = live.detail.as_mut().expect("the session is open");
        detail.skills = serde_json::from_value(json!([{"name": "pdf", "description": "PDF を読む"}])).expect("skills");
        detail.transcript_mut().entries = serde_json::from_value(json!([
            {"uuid": "u0", "role": "user", "blocks": [{"type": "text", "text": "調べて"}]},
            {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": "段落。\n\n".repeat(60)}]},
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "直しました。"}]},
            {"uuid": "u2", "role": "user", "blocks": [{"type": "text", "text": "PDF にして"}]},
            {"uuid": "a2", "role": "assistant", "blocks": [
                {"type": "text", "text": "先に読みます。"},
                {"type": "tool_use", "id": "t0", "name": "Bash", "input": "{\"command\": \"ls\"}"},
                {"type": "tool_use", "id": "t1", "name": "Skill", "input": "{\"skill\": \"pdf\"}"}
            ]},
            {"uuid": "r2", "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": "t0", "text": "ok"},
                {"type": "tool_result", "toolUseId": "t1", "text": "ok"}
            ]},
            {"uuid": "a3", "role": "assistant", "blocks": [{"type": "text", "text": "しました。\n\n```sh\nls\n```"}]}
        ]))
        .expect("entries");
        if paged {
            detail.transcript_mut().turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "u0", "prompt": "調べて", "ts": "2026-12-13T03:00:00Z", "endTs": "2026-12-13T03:01:00Z"},
                {"index": 2, "uuid": "u1", "prompt": "直して", "ts": "2026-12-13T03:02:00Z", "endTs": "2026-12-13T03:03:00Z"},
                {"index": 4, "uuid": "u2", "prompt": "PDF にして", "ts": "2026-12-13T03:04:00Z", "endTs": "2026-12-13T03:05:00Z"}
            ]))
            .expect("turns");
        }
        root
    });
    // As `Root::new` listens to the fields.
    root.update_in(cx, |root, window, cx| {
        for index in [INPUT, PAGE_QUERY] {
            let field = root.field(index, cx).clone();
            cx.subscribe_in(&field, window, move |root, _, event, window, cx| {
                root.input_event(index, event, window, cx)
            })
            .detach();
        }
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1280.), px(900.)));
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

fn act(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>)) {
    root.update_in(cx, f);
    cx.run_until_parked();
}

fn detail<T>(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Detail) -> T) -> T {
    root.update(cx, |root, _| f(root.detail_mut().expect("the session is open")))
}

#[track_caller]
fn at(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
    cx.debug_bounds(id.to_owned().leak())
        .unwrap_or_else(|| panic!("{id} is not drawn"))
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

/// The view of the conversation shown.
fn conversation(root: &Entity<Root>, cx: &mut VisualTestContext) -> EntityId {
    root.read_with(cx, |root, _| root.conversation_shown())
}

/// How many times the window's state and the conversation were drawn as things were done, where it is not as many as
/// it is to be: all of them told together.
struct Times {
    root: Entity<Root>,
    wrong: Vec<String>,
}

impl Times {
    fn of(root: &Entity<Root>) -> Self {
        let root = root.clone();
        Self {
            root,
            wrong: Vec::new(),
        }
    }

    /// `act`, named `what`, is to draw the window's state and the conversation `times`.
    fn are(
        &mut self,
        times: (usize, usize),
        what: &str,
        cx: &mut VisualTestContext,
        act: impl FnOnce(&mut VisualTestContext),
    ) {
        let conversation = conversation(&self.root, cx);
        let root = self.root.entity_id();
        let drawn = || (drawn::times(root), drawn::times(conversation));
        let before = drawn();
        act(cx);
        cx.run_until_parked();
        let after = drawn();
        let got = (after.0 - before.0, after.1 - before.1);
        if got != times {
            self.wrong.push(format!("{what}: {got:?}, not {times:?}"));
        }
    }

    #[track_caller]
    fn told(self) {
        assert!(self.wrong.is_empty(), "\n{}", self.wrong.join("\n"));
    }
}

/// What is done elsewhere in the window leaves the conversation as it was drawn.
fn elsewhere(app: &mut TestAppContext, paged: bool) {
    type Act = fn(&mut Root, &mut Window, &mut Context<Root>);
    let (root, cx) = window(app, paged);
    let acts: [(&str, Act); 7] = [
        ("the palette opens", |root, window, cx| root.toggle_palette(window, cx)),
        ("the palette closes", |root, _, cx| root.close_palette(cx)),
        ("a list of the box opens", |root, window, cx| {
            root.toggle_list(Popover::Model, false, window, cx)
        }),
        ("it closes", |root, _, cx| root.close_popover(cx)),
        ("the past conversations open", |root, _, cx| {
            root.toggle_popover(Popover::History, cx)
        }),
        ("they close", |root, _, cx| root.close_popover(cx)),
        ("the window's state is drawn", |_, _, cx| cx.notify()),
    ];
    let mut wrong = Vec::new();
    for (what, f) in acts {
        let was = drawn::times(conversation(&root, cx));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let refreshed = drawn::times(conversation(&root, cx)) - was;
        // The focus moved: gpui draws the whole window for that alone.
        let focus = cx.update(|window, cx| window.focused(cx));
        let was = drawn::times(conversation(&root, cx));
        act(&root, cx, f);
        let moved = cx.update(|window, cx| window.focused(cx)) != focus;
        let times = drawn::times(conversation(&root, cx)) - was;
        if times > usize::from(moved) || refreshed > 0 {
            wrong.push(format!("{what}: {times}, the focus moved: {moved}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

// 完了の条件 1: 無関係な操作では、会話の本文は描き直されない.
#[gpui::test]
fn what_is_done_elsewhere_leaves_the_conversation_as_it_was_drawn(app: &mut TestAppContext) {
    elsewhere(app, false);
}

// 完了の条件 1.
#[gpui::test]
fn what_is_done_elsewhere_leaves_the_page_as_it_was_drawn(app: &mut TestAppContext) {
    elsewhere(app, true);
}

// 完了の条件 1: 会話の中の操作は、画面全体の状態を描き直さない.
#[gpui::test]
fn what_is_done_in_the_conversation_draws_it_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, false);
    let mut times = Times::of(&root);
    for what in ["a fold opens", "it closes"] {
        times.are((0, 1), what, cx, |cx| {
            act(&root, cx, |root, _, cx| root.toggle_fold("fold", cx))
        });
    }
    let hold = Duration::from_secs(2);
    times.are((0, 1), "a code block is copied", cx, |cx| {
        act(&root, cx, |root, _, cx| root.copy_code("code", "ls", hold, cx))
    });
    assert_eq!(detail(&root, cx, |d| d.copied.clone()).as_deref(), Some("code"));
    times.are((0, 1), "its button no longer says so", cx, |cx| {
        cx.executor().advance_clock(hold)
    });
    assert_eq!(detail(&root, cx, |d| d.copied.clone()), None);
    times.told();
}

// 完了の条件 1.
#[gpui::test]
fn what_is_done_in_the_pages_draws_neither_the_window_s_state_nor_the_page_but_where_it_changes(
    app: &mut TestAppContext,
) {
    let (root, cx) = window(app, true);
    let mut times = Times::of(&root);
    times.are((0, 1), "the page before", cx, |cx| {
        act(&root, cx, |root, _, cx| root.go_page(1, cx))
    });
    assert_eq!(detail(&root, cx, |d| d.paging.current(3)), 1);
    at(cx, "page-latest");
    settle(&root, cx);
    times.are((0, 1), "the latest page", cx, |cx| {
        act(&root, cx, |root, _, cx| root.go_page(usize::MAX, cx))
    });
    assert!(cx.debug_bounds("page-latest").is_none());
    settle(&root, cx);
    // The mouse is used after the keyboard, which the whole window is drawn again for.
    move_to(cx, point(px(700.), px(300.)));
    settle(&root, cx);
    let tick = at(cx, "tick-0").center();
    times.are((0, 0), "the pointer over a tick", cx, |cx| move_to(cx, tick));
    at(cx, "tick-preview");
    times.are((0, 0), "the pointer off the ticks", cx, |cx| {
        move_to(cx, point(px(700.), px(300.)))
    });
    assert!(cx.debug_bounds("tick-preview").is_none());

    let toggle = at(cx, "turn-list-toggle").center();
    cx.simulate_click(toggle, Modifiers::none());
    // As in `window`: the keyboard is used after the mouse.
    cx.simulate_keystrokes("f1");
    settle(&root, cx);
    // Of every turn: fewer rows would leave the page more room.
    times.are((0, 0), "what narrows the list is typed", cx, |cx| {
        cx.simulate_input("て")
    });
    let query = root.read_with(cx, |root, cx| root.value(PAGE_QUERY, cx));
    assert_eq!(query, "て");
    times.told();
}

// 完了の条件 6: ページは、描く元のどれが変わっても描き直される.
#[gpui::test]
fn the_page_is_drawn_again_as_what_it_shows_changes(app: &mut TestAppContext) {
    let (root, cx) = window(app, true);
    let mut wrong = Vec::new();
    let mut tell = |what: &str, message: Value, cx: &mut VisualTestContext| {
        let before = drawn::times(conversation(&root, cx));
        act(&root, cx, |root, _, cx| root.ws_event(hub_event(message), cx));
        if drawn::times(conversation(&root, cx)) == before {
            wrong.push(what.to_owned());
        }
    };
    tell(
        "the turn's title",
        json!({"type": "transcript.turn", "machine": "m1", "sessionId": "s1", "turn": {
            "index": 4, "uuid": "u2", "prompt": "PDF にして", "ts": "2026-12-13T03:04:00Z",
            "endTs": "2026-12-13T03:05:00Z", "title": {"text": "PDF にした", "state": "done", "by": "haiku"}
        }}),
        cx,
    );
    tell(
        "an answer given from Gasho",
        json!({"type": "event", "event": {"machine": "m1", "sessionId": "s1", "event": "Gasho:permission.answer",
            "summary": "[allow] Bash ls", "at": 1_797_131_070_000_f64}}),
        cx,
    );
    tell(
        "an entry",
        json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": [
            {"uuid": "a4", "role": "assistant", "blocks": [{"type": "text", "text": "続き"}]}
        ]}),
        cx,
    );
    assert!(wrong.is_empty(), "{wrong:?}");
    let before = drawn::times(conversation(&root, cx));
    act(&root, cx, |root, _, cx| {
        root.detail_mut().expect("the session is open").skills = Some(Vec::new());
        cx.notify();
    });
    assert!(drawn::times(conversation(&root, cx)) > before, "the skills read");
    let before = drawn::times(conversation(&root, cx));
    act(&root, cx, |root, _, cx| {
        root.chat_text_size += 2;
        cx.notify();
    });
    assert!(drawn::times(conversation(&root, cx)) > before, "the size of its text");
}

// 完了の条件 1: タブの上の操作は、画面全体の状態も会話も描き直さない.
#[gpui::test]
fn what_is_done_on_the_tabs_draws_them_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, false);
    cx.simulate_resize(size(px(900.), px(900.)));
    settle(&root, cx);
    let mut times = Times::of(&root);
    let row = at(cx, "tabs");
    move_to(cx, point(px(600.), px(400.)));
    times.are((0, 0), "the pointer over a tab", cx, |cx| {
        let tab = at(cx, "tab-s2").center();
        move_to(cx, tab)
    });
    let before = at(cx, "tab-s2").left();
    times.are((0, 0), "the wheel", cx, |cx| {
        cx.simulate_event(ScrollEvent {
            position: row.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-30.))),
            ..Default::default()
        })
    });
    assert_eq!(at(cx, "tab-s2").left(), before - px(30.));

    let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
    let from = at(cx, "tab-s3").center();
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.run_until_parked();
    times.are((0, 0), "a tab is dragged", cx, |cx| {
        cx.simulate_mouse_move(from + point(px(8.), px(0.)), held, none);
        cx.simulate_mouse_move(from + point(px(30.), px(0.)), held, none);
    });
    assert!(at(cx, "tab-s3").center().x > from.x + px(8.), "it follows the pointer");
    times.are((0, 0), "it is put back", cx, |cx| {
        act(&root, cx, |root, _, cx| assert!(root.cancel_tab_drag(cx)))
    });
    cx.simulate_mouse_up(from, MouseButton::Left, none);
    times.told();
}

// 完了の条件 6: 末尾で読んでいる会話は、窓の幅や入力欄の高さが変わっても末尾のまま.
#[gpui::test]
fn the_conversation_read_at_its_end_stays_there_as_the_window_and_the_box_change(app: &mut TestAppContext) {
    let (root, cx) = window(app, false);
    act(&root, cx, |root, window, cx| {
        root.scroll_to_latest(cx);
        window.focus(&root.focus(INPUT, cx), cx);
    });
    settle(&root, cx);
    let at_its_end = |after: &str, cx: &mut VisualTestContext| {
        settle(&root, cx);
        let (offset, max) = scrolled(&root, cx);
        assert_eq!(offset, -max, "{after}");
        max
    };
    let wide = at_its_end("sent there", cx);
    cx.simulate_resize(size(px(600.), px(900.)));
    let narrow = at_its_end("the window is narrowed", cx);
    assert_ne!(narrow, wide);
    cx.simulate_resize(size(px(1280.), px(900.)));
    assert_eq!(at_its_end("and widened", cx), wide);
    for _ in 0..5 {
        cx.simulate_keystrokes("shift-enter");
    }
    assert!(at_its_end("the message box is higher", cx) > wide);
}

// 完了の条件 6: Tab は、サイドバー、上の帯、タブ、ヘッダー、会話の順のまま.
#[gpui::test]
fn tab_goes_by_the_bar_over_the_page_to_the_tabs_the_header_and_the_conversation(app: &mut TestAppContext) {
    let (root, cx) = window(app, false);
    let parts = |gone: &[String]| -> Vec<String> {
        let mut parts: Vec<String> = (gone.iter())
            .map(|at| match at.split_once(':') {
                Some(("tabs", id)) if id.starts_with("tab-") => "tabs:tab".to_owned(),
                Some(("tabs", id)) => format!("tabs:{id}"),
                Some((part, _)) => part.to_owned(),
                None => at.clone(),
            })
            .collect();
        parts.dedup();
        parts
    };
    let mut wide = parts(&round_from_the_box(&root, cx, false));
    // The last control of the conversation, brought out from under the message box, leaves it by its end: whether the
    // button to the latest is there is up to what is under that control. Its place is seen from the start below.
    if wide.last().is_some_and(|part| part == "over") {
        wide.pop();
    }
    detail(&root, cx, |d| d.scroll.set_offset(point(px(0.), px(0.))));
    settle(&root, cx);
    tab(&root, cx, true);
    assert_eq!(focused(&root, cx), "over:to-latest");
    tab(&root, cx, true);
    let before = focused(&root, cx);
    assert!(before.starts_with("session:"), "{before}");
    cx.simulate_resize(size(px(600.), px(900.)));
    // From its end, where the button to the latest is no stop: how near it the round above left it differs by the build.
    act(&root, cx, |root, _, cx| root.scroll_to_latest(cx));
    settle(&root, cx);
    let narrow = parts(&round_from_the_box(&root, cx, false));
    let expected = [
        "toolbar",
        "sidebar",
        "tabs:tab",
        "tabs:tabs-header",
        // The header's own, in Gasho Canary alone.
        #[cfg(feature = "canary")]
        "tabs:header-browser",
        "session",
    ];
    assert_eq!(wide, expected);
    assert_eq!(
        narrow,
        [
            "toolbar",
            "sidebar",
            "tabs:top-bar-header",
            "tabs:tab",
            "over",
            "session"
        ]
    );
}

/// How far the conversation is scrolled, and how far it can be.
fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    detail(root, cx, |d| (d.scroll.offset().y, d.scroll.max_offset().y))
}

fn line(i: usize) -> Value {
    json!({"uuid": format!("o{i}"), "role": "assistant", "blocks": [{"type": "text", "text": format!("前の会話 {i}")}]})
}

// 完了の条件 6: 前の会話が足されても、読んでいる行は動かない（prepend_anchor）.
#[gpui::test]
fn the_conversation_stays_where_it_is_read_as_older_entries_come(app: &mut TestAppContext) {
    let (root, cx) = window(app, false);
    detail(&root, cx, |d| {
        d.transcript_mut().start = 20;
        d.transcript_mut().total = 28;
        d.set_awaited(super::super::Page::Older);
        d.scroll.set_offset(point(px(0.), px(-300.)));
    });
    settle(&root, cx);
    let (offset, max) = scrolled(&root, cx);
    assert_eq!(offset, px(-300.));
    let older: Vec<Value> = (0..20).map(line).collect();
    act(&root, cx, |root, _, cx| {
        root.ws_event(
            hub_event(
                json!({"type": "transcript.page", "machine": "m1", "sessionId": "s1", "entries": older,
                "start": 0, "total": 28, "before": 20}),
            ),
            cx,
        )
    });
    settle(&root, cx);
    let (now, now_max) = scrolled(&root, cx);
    assert!(now_max > max + px(100.), "they came: {max:?} {now_max:?}");
    let moved = (offset - now) - (now_max - max);
    assert!(moved.abs() < px(1.), "it moved by {moved:?}");
}

// 完了の条件 6: 末尾を読んでいれば、書き足されるあいだ末尾に付いていき、上を読んでいれば動かない.
#[gpui::test]
fn the_conversation_follows_its_end_as_entries_are_added_only_while_it_is_read_there(app: &mut TestAppContext) {
    let (root, cx) = window(app, false);
    detail(&root, cx, |d| d.scroll_to_bottom());
    settle(&root, cx);
    let (offset, max) = scrolled(&root, cx);
    assert_eq!(offset, -max, "at its end");
    let add = |i: usize, cx: &mut VisualTestContext| {
        act(&root, cx, |root, _, cx| {
            root.ws_event(
                hub_event(
                    json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": [
                        {"uuid": format!("n{i}"), "role": "assistant",
                            "blocks": [{"type": "text", "text": "続き。\n\n".repeat(5)}]}
                    ]}),
                ),
                cx,
            )
        });
        settle(&root, cx);
    };
    add(0, cx);
    let (offset, longer) = scrolled(&root, cx);
    assert!(longer > max);
    assert_eq!(offset, -longer, "it follows");
    detail(&root, cx, |d| d.scroll.set_offset(point(px(0.), px(-100.))));
    settle(&root, cx);
    add(1, cx);
    let (offset, longest) = scrolled(&root, cx);
    assert!(longest > longer);
    assert_eq!(offset, px(-100.), "read above, it stays");
}

// 完了の条件 6: セッションを移ると、その会話とタブが出て、戻ると元の会話に戻る.
#[gpui::test]
fn another_session_shows_its_own_conversation_and_tab(app: &mut TestAppContext) {
    let (root, cx) = window(app, true);
    at(cx, "session-page");
    act(&root, cx, |root, _, cx| root.open_session("m1", "s2", cx));
    settle(&root, cx);
    assert!(cx.debug_bounds("page-body").is_some());
    assert!(cx.debug_bounds("page-prompt").is_none(), "s2's is not read yet");
    at(cx, "tab-s2");
    act(&root, cx, |root, _, cx| {
        root.go(
            Route::Worktree {
                machine: "m1".into(),
                path: "/repo".into(),
            },
            cx,
        )
    });
    settle(&root, cx);
    at(cx, "tab-bar");
    assert!(
        cx.debug_bounds("tab-s2").is_none(),
        "the worktree's page has no tabs of its sessions"
    );
    act(&root, cx, |root, _, cx| root.go(Route::Home, cx));
    settle(&root, cx);
    assert!(cx.debug_bounds("tab-bar").is_none());
    assert!(cx.debug_bounds("session-page").is_none());
}
