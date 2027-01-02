// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions an orchestrator handed work to (4rtofl/Gasho.Epic#1941, 4rtofl/Gasho.GPUI#1046) in each app: in Gasho
//! Canary's, the orchestrator's conversation and a panel beside it show them, and its tabs leave them out; Gasho's
//! shows nothing of them.

use std::time::Duration;

use gasho_gpui::state::ClientToHub;
use gasho_gpui::usage::now_ms;
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::parts::window_for_test;
use super::super::session_tabs::Unread;
use super::super::sidebar::worktree_dot;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, hub_event, root_for_test};
use super::super::theme::StatusDot;
use super::super::{Root, Screen};

/// The orchestrator s1 of `agent`, at work, with `more` of its fields.
fn orchestrator(agent: &str, more: Value) -> Value {
    with(
        json!({
            "sessionId": "s1", "agent": agent, "name": "司令塔", "cwd": "/repo", "managed": true, "status": "busy",
            "startedAt": 1, "work": {"startedAt": now_ms() - 600_000.}
        }),
        more,
    )
}

/// The session `id` of `agent`, which the orchestrator s1 handed work to, at work for three minutes, with `more` of its
/// fields.
fn child(id: &str, agent: &str, more: Value) -> Value {
    with(
        json!({
            "sessionId": id, "agent": agent, "name": format!("{id} の作業"), "cwd": "/repo", "managed": true,
            "status": "busy", "startedAt": 2, "work": {"startedAt": now_ms() - 190_000.},
            "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": id}
        }),
        more,
    )
}

fn with(mut session: Value, more: Value) -> Value {
    let Value::Object(more) = more else {
        panic!("fields: {more}")
    };
    session.as_object_mut().expect("a session").extend(more);
    session
}

fn said(uuid: &str, role: &str, block: Value) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [block]})
}

fn text(uuid: &str, role: &str, text: &str) -> Value {
    said(uuid, role, json!({"type": "text", "text": text}))
}

/// The orchestrator's conversation: its person asks, and it hands out `tasks` as gasho-daemon answers it.
fn delegated(tasks: Value) -> Vec<Value> {
    vec![
        text("e0", "user", "3 つに分けて進めて"),
        said(
            "a0",
            "assistant",
            json!({"type": "tool_use", "id": "t1", "name": "mcp__gasho__orchestration_delegate", "input": "{}"}),
        ),
        said(
            "r0",
            "user",
            json!({"type": "tool_result", "toolUseId": "t1", "content": json!({"tasks": tasks}).to_string()}),
        ),
    ]
}

/// A turn of the orchestrator's, over: what its person asked (its entry's `uuid` is `id`), each tool of its
/// orchestration it called with what gasho-daemon answered, and its reply.
fn turn(id: &str, calls: &[(&str, String)]) -> Vec<Value> {
    let calls = calls.iter().enumerate().flat_map(|(n, (tool, answer))| {
        let call = format!("{id}-t{n}");
        let name = format!("mcp__gasho__orchestration_{tool}");
        [
            said(
                &format!("{call}-use"),
                "assistant",
                json!({"type": "tool_use", "id": call, "name": name, "input": "{}"}),
            ),
            said(
                &format!("{call}-result"),
                "user",
                json!({"type": "tool_result", "toolUseId": call, "content": answer}),
            ),
        ]
    });
    std::iter::once(text(id, "user", "分けて進めて"))
        .chain(calls)
        .chain([text(&format!("{id}-reply"), "assistant", "まとめました。")])
        .collect()
}

/// The orchestrator s1, its turn over.
fn rests() -> Value {
    orchestrator("claude", json!({"status": "idle", "work": null}))
}

/// The subtask `id`, its turn over with `outcome`.
fn ended(id: &str, outcome: &str) -> Value {
    let subtask = json!({"firstSessionId": id, "outcome": outcome});
    child(
        id,
        "claude",
        json!({"status": "idle", "work": null, "subtask": subtask}),
    )
}

/// What `orchestration_delegate` answers of the sessions it started.
fn started(ids: &[&str]) -> String {
    let started =
        |id: &&str| json!({"name": format!("{id} の作業"), "status": "started", "session": id, "agent": "claude"});
    json!({"tasks": ids.iter().map(started).collect::<Vec<_>>()}).to_string()
}

/// A window on the orchestrator s1 among `sessions` of the working server m1, its conversation of `entries` shown a turn
/// at a time.
fn window(
    app: &mut TestAppContext,
    sessions: Vec<Value>,
    entries: Vec<Value>,
) -> (Entity<Root>, &mut VisualTestContext) {
    let machine = machine(sessions);
    let turns: Vec<Value> = (entries.iter())
        .enumerate()
        .filter(|(_, entry)| entry["role"] == "user" && entry["blocks"][0]["type"] == "text")
        .map(|(index, entry)| json!({"index": index, "uuid": entry["uuid"], "prompt": entry["blocks"][0]["text"]}))
        .collect();
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        live.follow_open_session();
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.loaded = true;
        transcript.total = entries.len() as u64;
        transcript.entries = serde_json::from_value(Value::Array(entries)).expect("entries");
        transcript.turns = serde_json::from_value(Value::Array(turns)).expect("turns");
        drop(transcript);
        root
    });
    cx.update(|window, cx| {
        window.activate_window();
        set_motion_reduced(cx, true);
    });
    cx.simulate_resize(size(px(1600.), px(900.)));
    settle(&root, cx);
    (root, cx)
}

fn machine(sessions: Vec<Value>) -> Value {
    json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "canPinSessions": true,
        "features": ["background", "files"], "sessions": sessions
    })
}

/// Drawn again once what moves has come to rest: gpui keeps where a part it does not draw again was drawn.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }
}

fn place(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    place(cx, selector).is_some()
}

/// gasho-hub tells a notification of `kind` of the session c1, the kind its id too.
fn notified(root: &Entity<Root>, cx: &mut VisualTestContext, kind: &str) {
    let told = hub_event(json!({"type": "notification", "notification": {
        "id": kind, "machine": "m1", "sessionId": "c1", "at": now_ms(), "kind": kind, "title": kind
    }}));
    root.update(cx, |root, cx| root.ws_event(told, cx));
    settle(root, cx);
}

/// Whether the sidebar has a bell on the worktree at `path`, and how many notifications the home counts.
fn rings(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) -> (bool, usize) {
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        let worktree = (live.machines.list.worktrees().iter())
            .find(|w| w.path == path)
            .expect("the worktree");
        let dot = worktree_dot(worktree, &Unread::of(&live.machines));
        (dot == StatusDot::Bell, live.machines.unread())
    })
}

fn event(root: &Entity<Root>, cx: &mut VisualTestContext, event: Value) {
    root.update(cx, |root, cx| root.ws_event(hub_event(event), cx));
    settle(root, cx);
}

/// gasho-hub tells the working server's sessions as they are now.
fn told(root: &Entity<Root>, cx: &mut VisualTestContext, sessions: Vec<Value>) {
    event(root, cx, json!({"type": "machine", "machine": machine(sessions)}));
}

/// A window as [`window`] makes, on a hub that tells which of `kinds` it is sent.
fn on_hub<'a>(
    app: &'a mut TestAppContext,
    sessions: Vec<Value>,
    entries: Vec<Value>,
    kinds: &'static [&'static str],
) -> (Entity<Root>, &'a mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(kinds);
    let (root, cx) = window(app, sessions, entries);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    settle(&root, cx);
    (root, cx, next)
}

/// No more notifications are said to be read: what is asked for now is the next gasho-hub hears of.
fn no_more_read(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.send(&ClientToHub::LatestCheck).expect("sent");
    });
    assert_eq!(next(), json!({"type": "latest.check"}));
}

/// What a hub of these tests tells of: the notifications said to be read, and what [`no_more_read`] asks for.
const READS: &[&str] = &["notification.read", "latest.check"];

/// When c1 asked its person, by the clock of its gasho-daemon.
const ASKED_AT: f64 = 1_798_761_600_000.;

/// The orchestrator s1 and its subtask c1, which was c0 before /clear and was last active `ms` after [`ASKED_AT`], with
/// `more` of c1's fields.
fn with_child(ms: f64, more: Value) -> Vec<Value> {
    let active = json!({"previousSessionIds": ["c0"], "lastActivityAt": ASKED_AT + ms});
    let c1 = child("c1", "antigravity", with(active, more));
    vec![orchestrator("antigravity", json!({})), c1]
}

/// The fields of a session that waits for the answers to `requests`.
fn waits_for(requests: &[&str]) -> Value {
    let request = |id: &&str| json!({"id": id, "toolName": "Bash", "input": "{}"});
    json!({"status": "waiting", "permissionRequests": requests.iter().map(request).collect::<Vec<_>>()})
}

/// The notification `id`, of `kind`, told of the session `of` at [`ASKED_AT`].
fn notice(id: &str, of: &str, kind: &str) -> Value {
    json!({"id": id, "machine": "m1", "sessionId": of, "at": ASKED_AT, "kind": kind, "title": id})
}

fn tells_notice(id: &str, of: &str, kind: &str) -> Value {
    json!({"type": "notification", "notification": notice(id, of, kind)})
}

fn read(ids: &[&str]) -> Value {
    json!({"type": "notification.read", "ids": ids})
}

// 4rtofl/Gasho.GPUI#1220 の完了の条件 1・3.
#[test]
fn what_a_subtask_asked_is_read_once_it_is_answered_and_not_before_it_is_told_to_wait() {
    for (asks, of, why) in [
        (waits_for(&["p1"]), "c1", "a confirmation"),
        (json!({"status": "waiting"}), "c1", "in its terminal alone"),
        (waits_for(&["p1"]), "c0", "told before /clear"),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = on_hub(&mut app, with_child(-5_000., json!({})), delegated(json!([])), READS);
        // gasho-daemon tells the notification first, and a list made before c1 asked may come after it.
        event(&root, cx, tells_notice("asked", of, "permission"));
        no_more_read(&root, cx, &next);
        told(&root, cx, with_child(-1_000., json!({})));
        no_more_read(&root, cx, &next);
        told(&root, cx, with_child(0., asks));
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (true, 1), "{why}");

        // Answered, wherever that was: it goes on with the command it asked for, which tells nothing for long.
        told(&root, cx, with_child(0., json!({})));
        assert_eq!(next(), read(&["asked"]), "{why}");
        assert_eq!(rings(&root, cx, "/repo"), (false, 0), "{why}");
        // The sessions are told again before gasho-hub says it is read.
        told(&root, cx, with_child(1_000., json!({})));
        no_more_read(&root, cx, &next);
    }
}

// 4rtofl/Gasho.GPUI#1220 の完了の条件 1: told all at once, as after the app was held up.
#[test]
fn what_a_subtask_asked_is_read_though_it_was_answered_before_the_app_came_to_it() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = on_hub(&mut app, with_child(-5_000., json!({})), delegated(json!([])), READS);
    let list = |sessions| json!({"type": "machine", "machine": machine(sessions)});
    let together = [
        tells_notice("asked", "c1", "permission"),
        list(with_child(0., waits_for(&["p1"]))),
        list(with_child(0., json!({}))),
    ];
    root.update(cx, |root, cx| root.ws_events_for_test(together.map(hub_event), cx));
    settle(&root, cx);
    assert_eq!(next(), read(&["asked"]));
    assert_eq!(rings(&root, cx, "/repo"), (false, 0));
}

// 4rtofl/Gasho.GPUI#1220 の完了の条件 2.
#[test]
fn what_a_subtask_asked_stays_unread_while_one_of_them_waits_for_an_answer() {
    let mut app = TestAppContext::single();
    let both = with_child(0., waits_for(&["p1", "p2"]));
    let (root, cx, next) = on_hub(&mut app, both, delegated(json!([])), READS);
    for id in ["first", "second"] {
        event(&root, cx, tells_notice(id, "c1", "permission"));
    }
    // The first is answered, and the command it was for ends beside the other.
    for (ms, more) in [
        (0., waits_for(&["p2"])),
        (5_000., waits_for(&["p2"])),
        (6_000., with(waits_for(&["p2"]), json!({"status": "busy"}))),
        // Not known while gasho-daemon is without the agent's process.
        (6_000., json!({"status": "unknown"})),
    ] {
        told(&root, cx, with_child(ms, more));
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (true, 2));
    }
    told(&root, cx, with_child(7_000., json!({})));
    assert_eq!(next(), read(&["second", "first"]));
    assert_eq!(rings(&root, cx, "/repo"), (false, 0));
}

// 4rtofl/Gasho.GPUI#1220 の完了の条件 4, and 3 as the app connects between the two messages.
#[test]
fn what_a_subtask_was_answered_while_the_app_was_away_is_read_as_it_connects() {
    let before = || with_child(-5_000., json!({}));
    let snapshot = |ms, more| {
        let asked = notice("asked", "c1", "permission");
        json!({"type": "snapshot", "machines": [machine(with_child(ms, more))], "notifications": [asked]})
    };
    for more in [json!({}), json!({"status": "idle", "work": null})] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = on_hub(&mut app, before(), delegated(json!([])), READS);
        event(&root, cx, snapshot(5_000., more));
        assert_eq!(next(), read(&["asked"]));
        assert_eq!(rings(&root, cx, "/repo"), (false, 0));
    }

    let mut app = TestAppContext::single();
    let (root, cx, next) = on_hub(&mut app, before(), delegated(json!([])), READS);
    // It has done nothing since it asked: that it waits may be on its way.
    for (ms, more) in [(-1_000., json!({})), (0., json!({})), (0., waits_for(&["p1"]))] {
        event(&root, cx, snapshot(ms, more));
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (true, 1));
    }
    // It was seen to wait on the connection before.
    event(&root, cx, snapshot(0., json!({})));
    assert_eq!(next(), read(&["asked"]));
}

// 4rtofl/Gasho.GPUI#1220 の完了の条件 5.
#[test]
fn an_error_of_a_subtask_and_what_any_other_session_asked_stay_unread() {
    let mut app = TestAppContext::single();
    // s2 has no `launchedBy`.
    let sessions = |ms: f64, more: Value| {
        let s2 = with(
            json!({"launchedBy": null, "subtask": null, "lastActivityAt": ASKED_AT + ms}),
            more.clone(),
        );
        let mut all = with_child(ms, more);
        all.push(child("s2", "claude", s2));
        all
    };
    let (root, cx, next) = on_hub(&mut app, sessions(-5_000., json!({})), delegated(json!([])), READS);
    event(&root, cx, tells_notice("stopped", "c1", "error"));
    event(&root, cx, tells_notice("asked", "s2", "permission"));
    for (ms, more) in [(0., waits_for(&["p1"])), (0., json!({})), (5_000., json!({}))] {
        told(&root, cx, sessions(ms, more));
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (true, 2));
    }
}

#[test]
fn a_child_failure_is_left_to_the_parent_but_its_error_notification_still_rings() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, vec![rests(), ended("c1", "failed")], turn("t", &[]));
    root.update(cx, |root, cx| {
        root.ws_event(
            hub_event(json!({"type":"event","event":{
                "machine":"m1","sessionId":"c1","event":"StopFailure","at":1,"summary":"timeout"
            }})),
            cx,
        )
    });
    settle(&root, cx);
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        let entry = &live.machines.list.worktrees()[0];
        assert!(!live.machines.has_sidebar_failure_in(entry));
        assert_ne!(worktree_dot(entry, &Unread::of(&live.machines)), StatusDot::Failed);
    });
    notified(&root, cx, "error");
    assert_eq!(rings(&root, cx, "/repo"), (true, 1));
}

// 4rtofl/Gasho.GPUI#1126 の完了の条件 7.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_rings_the_bell_as_a_subtask_ends_its_turn() {
    for kind in ["done", "idle"] {
        let mut app = TestAppContext::single();
        let sessions = vec![
            orchestrator("claude", json!({})),
            child("c1", "claude", json!({"status": "idle", "work": null})),
        ];
        let (root, cx) = window(&mut app, sessions, delegated(json!([])));
        notified(&root, cx, kind);
        assert_eq!(rings(&root, cx, "/repo"), (true, 1), "{kind}");
    }
}

// 完了の条件 12.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_shows_a_subtask_as_any_session() {
    let tasks = json!([{"name": "調べる", "status": "started", "session": "c1", "agent": "claude"}]);
    let mut app = TestAppContext::single();
    let asks = json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]});
    let sessions = vec![orchestrator("claude", json!({})), child("c1", "claude", asks)];
    let (_, cx) = window(&mut app, sessions, delegated(tasks));
    assert!(drawn(cx, "tab-s1") && drawn(cx, "tab-c1"));
    for selector in [
        "background-list",
        "subtasks",
        "subtasks-over-box",
        "delegated",
        "subtask-c1",
    ] {
        assert!(!drawn(cx, selector), "{selector}");
    }
}

// 4rtofl/Gasho.GPUI#1209 の完了の条件 13.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_has_a_tab_with_its_name_for_each_subtask_at_work() {
    let mut app = TestAppContext::single();
    let ids = ["c1", "c2", "c3", "c4", "c5"];
    let sessions = std::iter::once(orchestrator("claude", json!({})))
        .chain(ids.map(|id| child(id, "claude", json!({}))))
        .collect();
    let (_, cx) = window(&mut app, sessions, delegated(json!([])));
    for id in ids {
        for part in ["label", "close"] {
            assert!(drawn(cx, &format!("tab-{part}-{id}")), "{id}'s {part}");
        }
    }
    assert!(!drawn(cx, "tab-more-s1"));
}

// 4rtofl/Gasho.GPUI#1132 の完了の条件 11.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_lists_no_subtasks_under_a_reply() {
    let mut app = TestAppContext::single();
    let entries = turn("e0", &[("delegate", started(&["c1"]))]);
    let (_, cx) = window(&mut app, vec![rests(), ended("c1", "done")], entries);
    assert!(drawn(cx, "reply-card"));
    for selector in ["used-subtasks", "used-subtask-0", "delegated"] {
        assert!(!drawn(cx, selector), "{selector}");
    }
}

#[cfg(feature = "canary")]
mod canary {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gasho_gpui::attachment::base64_encode;
    use gasho_gpui::state::SkillInfo;
    use gpui::Modifiers;

    use super::super::super::Route;
    use super::super::super::media_tests::{Shown, drawn_in, freed_since, ids, shown_in};
    use super::super::super::parts::painted_boxes;
    use super::super::super::tests::bmp;
    use super::*;

    fn at(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
        place(cx, selector).unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
        let center = at(cx, selector).center();
        cx.simulate_click(center, Modifiers::none());
        settle(root, cx);
    }

    /// The conversation of `session` as gasho-hub answers with it.
    fn page(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str, entries: Value) {
        let total = entries.as_array().map_or(0, Vec::len);
        event(
            root,
            cx,
            json!({"type": "transcript.page", "machine": "m1", "sessionId": session, "start": 0, "total": total,
                "entries": entries}),
        );
    }

    fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, sent: &Value, result: Value) {
        event(
            root,
            cx,
            json!({"type": "command.result", "requestId": sent["requestId"], "machine": "m1", "result": result}),
        );
    }

    fn open_session(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        root.read_with(cx, |root, _| match &root.screen {
            Screen::Connected(live) => match &live.route {
                Route::Session { session_id, .. } => session_id.clone(),
                _ => panic!("a session is open"),
            },
            _ => panic!("the tests' window is connected"),
        })
    }

    fn asked() -> Vec<Value> {
        delegated(json!([]))
    }

    /// The ground and the border painted on the box of `selector` with the pointer over it, as 0xRRGGBBAA: 0 without one.
    /// gpui paints a border on a ground it cannot be seen by, of the border's color at no opacity: that is none.
    fn under_pointer(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) -> (u32, u32) {
        let place = at(cx, selector);
        cx.simulate_mouse_move(place.center(), None, Modifiers::none());
        settle(root, cx);
        let near = |a: Pixels, b: Pixels| (a - b).abs() < px(1.);
        (painted_boxes(cx).iter())
            .filter(|b| near(b.bounds.left(), place.left()) && near(b.bounds.right(), place.right()))
            .filter(|b| near(b.bounds.top(), place.top()) && near(b.bounds.bottom(), place.bottom()))
            .fold((0, 0), |(ground, border), b| {
                let seen = if b.ground & 0xff == 0 { 0 } else { b.ground };
                (ground.max(seen), border.max(b.border))
            })
    }

    // 完了の条件 1・11.
    #[test]
    fn the_tabs_leave_out_the_subtasks_beside_their_orchestrator() {
        let mut app = TestAppContext::single();
        // Over: those at work show beside it (4rtofl/Gasho.Epic#2083).
        let elsewhere = json!({"cwd": "/repo-fix", "worktree": {"path": "/repo-fix", "repo": "/repo"}});
        let sessions = vec![
            orchestrator("claude", json!({})),
            ended("c1", "done"),
            child("c2", "claude", json!({"pinned": true})),
            child(
                "c3",
                "claude",
                json!({"launchedBy": {"sessionId": "gone", "cwd": "/repo"}}),
            ),
            // Started with `gasho-daemon session launch`, or by an older gasho-daemon.
            child("c4", "claude", json!({"subtask": null})),
            with(ended("c5", "done"), elsewhere),
        ];
        let (root, cx) = window(&mut app, sessions, asked());
        for id in ["s1", "c2", "c3", "c4"] {
            assert!(drawn(cx, &format!("tab-{id}")), "{id}");
        }
        assert!(!drawn(cx, "tab-label-c2"), "pinned: its status and agent alone");
        for id in ["c1", "c5"] {
            assert!(!drawn(cx, &format!("tab-{id}")), "{id}");
        }
        // The one of a worktree of its own has its tab there; one opened over the whole window has its tab meanwhile.
        for id in ["c5", "c1"] {
            root.update(cx, |root, cx| root.open_session("m1", id, cx));
            settle(&root, cx);
            assert!(drawn(cx, &format!("tab-{id}")), "{id}");
        }
        root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
        settle(&root, cx);
        assert!(!drawn(cx, "tab-c1"));
    }

    // 4rtofl/Gasho.Epic#2058 の再現の手順。4rtofl/Gasho.GPUI#1126 の完了の条件 1・2・3.
    #[test]
    fn a_subtask_in_no_tab_rings_no_bell_as_it_ends_its_turn_and_rings_it_as_it_needs_its_person() {
        for (kind, bell) in [("done", false), ("idle", false), ("permission", true), ("error", true)] {
            let mut app = TestAppContext::single();
            let sessions = |c1| vec![orchestrator("claude", json!({})), child("c1", "claude", c1)];
            let (root, cx) = window(&mut app, sessions(json!({})), asked());
            told(&root, cx, sessions(json!({"status": "idle", "work": null})));
            assert!(
                !drawn(cx, "tab-label-c1"),
                "{kind}: a mark beside its orchestrator's tab"
            );
            notified(&root, cx, kind);
            assert_eq!(rings(&root, cx, "/repo"), (bell, usize::from(bell)), "{kind}");
        }
    }

    // 4rtofl/Gasho.GPUI#1126 の完了の条件 4.
    #[test]
    fn a_session_with_a_tab_rings_the_bell_as_it_ends_its_turn() {
        let gone = json!({"launchedBy": {"sessionId": "gone", "cwd": "/repo"}});
        let elsewhere = json!({"cwd": "/repo-fix", "worktree": {"path": "/repo-fix", "repo": "/repo"}});
        for (more, path, why) in [
            (json!({"pinned": true}), "/repo", "pinned"),
            (gone, "/repo", "its orchestrator is gone"),
            (elsewhere, "/repo-fix", "in a worktree of its own"),
            (json!({"subtask": null}), "/repo", "no subtask"),
        ] {
            let mut app = TestAppContext::single();
            let sessions = vec![orchestrator("claude", json!({})), child("c1", "claude", more)];
            let (root, cx) = window(&mut app, sessions, asked());
            notified(&root, cx, "done");
            assert_eq!(rings(&root, cx, path), (true, 1), "{why}");
        }
    }

    // 4rtofl/Gasho.GPUI#1126 の完了の条件 5.
    #[test]
    fn that_a_subtask_in_no_tab_ended_its_turn_is_marked_read_once_and_stays_out_of_the_home_as_it_goes() {
        let mut app = TestAppContext::single();
        let kinds = &["notification.read", "latest.check"];
        let alone = || orchestrator("claude", json!({}));
        let sessions = || vec![alone(), child("c1", "claude", json!({"status": "idle", "work": null}))];
        let (root, cx, next) = on_hub(&mut app, sessions(), asked(), kinds);
        // Nobody looks at the window.
        root.update(cx, |root, cx| root.window_activation_changed(false, cx));
        for kind in ["done", "idle"] {
            notified(&root, cx, kind);
            let read = json!({"type": "notification.read", "ids": [kind]});
            assert_eq!(next(), read);
            // The sessions are told again before gasho-hub says it is read.
            told(&root, cx, sessions());
            no_more_read(&root, cx, &next);
            event(&root, cx, read);
        }
        for kind in ["permission", "error"] {
            notified(&root, cx, kind);
            no_more_read(&root, cx, &next);
        }
        told(&root, cx, vec![alone()]);
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (false, 2), "what it needed its person for");
    }

    // 4rtofl/Gasho.GPUI#1126 の完了の条件 5: the open session's are marked read as well.
    #[test]
    fn that_a_subtask_open_over_the_whole_window_ended_its_turn_is_marked_read_once() {
        let mut app = TestAppContext::single();
        let kinds = &["notification.read", "latest.check"];
        let sessions = vec![orchestrator("claude", json!({})), child("c1", "claude", json!({}))];
        let (root, cx, next) = on_hub(&mut app, sessions, asked(), kinds);
        root.update(cx, |root, cx| {
            root.open_session("m1", "c1", cx);
            root.window_activation_changed(true, cx);
        });
        notified(&root, cx, "done");
        assert_eq!(next(), json!({"type": "notification.read", "ids": ["done"]}));
        no_more_read(&root, cx, &next);
    }

    /// The window comes to the front, or another does.
    fn in_front(root: &Entity<Root>, cx: &mut VisualTestContext, active: bool) {
        if active {
            cx.update(|window, _| window.activate_window());
        } else {
            cx.deactivate_window();
        }
        root.update(cx, |root, cx| root.window_activation_changed(active, cx));
        settle(root, cx);
    }

    /// Opens the conversation of `session` in the panel beside that of the orchestrator s1, from wherever the screen is.
    fn open_beside(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str) {
        root.update(cx, |root, cx| root.open_beside_orchestrator("m1", "s1", session, cx));
        settle(root, cx);
        assert!(drawn(cx, "subtask-panel"), "{session}");
    }

    // 4rtofl/Gasho.Epic#2208 の再現の手順。4rtofl/Gasho.GPUI#1237 の完了の条件 1.
    #[test]
    fn that_an_error_stopped_a_subtask_is_read_as_it_opens_in_the_panel() {
        for from in ["s1", "s2"] {
            let mut app = TestAppContext::single();
            let sessions = |c1| {
                let s2 = child("s2", "claude", json!({"launchedBy": null, "subtask": null}));
                vec![rests(), with(c1, json!({"previousSessionIds": ["c0"]})), s2]
            };
            let at_work = sessions(child("c1", "claude", json!({})));
            let (root, cx, next) = on_hub(&mut app, at_work, turn("t", &[]), READS);
            in_front(&root, cx, true);
            told(&root, cx, sessions(ended("c1", "failed")));
            event(
                &root,
                cx,
                json!({"type": "event", "event": {
                    "machine": "m1", "sessionId": "c1", "event": "StopFailure", "at": ASKED_AT, "summary": "timeout"
                }}),
            );
            for (id, of) in [("before-clear", "c0"), ("stopped", "c1")] {
                event(&root, cx, tells_notice(id, of, "error"));
            }
            no_more_read(&root, cx, &next);
            assert_eq!(rings(&root, cx, "/repo"), (true, 2), "{from}");

            if from == "s1" {
                press(&root, cx, "failed-subtasks");
                press(&root, cx, "subtask-open-c1");
                assert!(drawn(cx, "subtask-panel"));
            } else {
                root.update(cx, |root, cx| root.open_session("m1", from, cx));
                settle(&root, cx);
                open_beside(&root, cx, "c1");
            }
            let both = read(&["stopped", "before-clear"]);
            assert_eq!(next(), both, "{from}");
            event(&root, cx, both);
            assert_eq!(rings(&root, cx, "/repo"), (false, 0), "{from}");
            no_more_read(&root, cx, &next);
        }
    }

    // 4rtofl/Gasho.GPUI#1237 の完了の条件 2.
    #[test]
    fn what_is_told_of_a_subtask_in_the_panel_is_read_as_it_comes() {
        let mut app = TestAppContext::single();
        // With a tab of its own, which has the bell ring for each kind.
        let sessions = with_child(0., json!({"pinned": true}));
        let (root, cx, next) = on_hub(&mut app, sessions, asked(), READS);
        in_front(&root, cx, true);
        open_beside(&root, cx, "c1");
        for (id, of, kind) in [
            ("stopped", "c1", "error"),
            ("ended", "c1", "done"),
            ("rests", "c1", "idle"),
            ("before-clear", "c0", "error"),
        ] {
            event(&root, cx, tells_notice(id, of, kind));
            assert_eq!(next(), read(&[id]));
            event(&root, cx, read(&[id]));
            assert_eq!(rings(&root, cx, "/repo"), (false, 0), "{id}");
        }
        no_more_read(&root, cx, &next);
    }

    // 4rtofl/Gasho.GPUI#1237 の完了の条件 3.
    #[test]
    fn nothing_told_of_a_subtask_in_the_panel_is_read_while_it_waits_for_an_answer() {
        for asks in [waits_for(&["p1"]), json!({"status": "waiting"})] {
            let mut app = TestAppContext::single();
            let (root, cx, next) = on_hub(&mut app, with_child(0., asks), asked(), READS);
            in_front(&root, cx, true);
            event(&root, cx, tells_notice("stopped", "c1", "error"));
            event(&root, cx, tells_notice("asked", "c1", "permission"));
            open_beside(&root, cx, "c1");
            no_more_read(&root, cx, &next);
            event(&root, cx, tells_notice("again", "c1", "error"));
            no_more_read(&root, cx, &next);
            assert_eq!(rings(&root, cx, "/repo"), (true, 3));

            told(&root, cx, with_child(0., json!({})));
            assert_eq!(next(), read(&["asked"]));
            assert_eq!(next(), read(&["again", "stopped"]), "nothing is left to answer");
        }
    }

    // 4rtofl/Gasho.GPUI#1237 の完了の条件 3: gasho-daemon tells the notification before it tells that the subtask waits.
    #[test]
    fn what_a_subtask_asks_is_not_read_in_the_panel_before_it_is_told_to_wait() {
        for opened_first in [true, false] {
            let mut app = TestAppContext::single();
            let (root, cx, next) = on_hub(&mut app, with_child(-5_000., json!({})), asked(), READS);
            in_front(&root, cx, true);
            if opened_first {
                open_beside(&root, cx, "c1");
            }
            event(&root, cx, tells_notice("asked", "c1", "permission"));
            if !opened_first {
                open_beside(&root, cx, "c1");
            }
            no_more_read(&root, cx, &next);
            for active in [false, true] {
                in_front(&root, cx, active);
            }
            no_more_read(&root, cx, &next);
            // A list made before it asked, then the one made after.
            for sessions in [with_child(-1_000., json!({})), with_child(0., waits_for(&["p1"]))] {
                told(&root, cx, sessions);
                no_more_read(&root, cx, &next);
                assert_eq!(rings(&root, cx, "/repo"), (true, 1), "opened first: {opened_first}");
            }
            told(&root, cx, with_child(0., json!({})));
            assert_eq!(next(), read(&["asked"]));
            no_more_read(&root, cx, &next);
        }
    }

    // 4rtofl/Gasho.GPUI#1237 の完了の条件 4, and 5 for what the desktop shows.
    #[test]
    fn what_is_told_of_a_subtask_in_the_panel_is_read_once_the_window_is_in_front() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = on_hub(&mut app, with_child(0., json!({})), asked(), READS);
        let shown = Rc::new(RefCell::new(Vec::new()));
        root.update(cx, |root, _| {
            root.notify.enabled = true;
            root.desktop = Box::new({
                let shown = shown.clone();
                move |notice, _| shown.borrow_mut().push(notice.id)
            });
        });
        in_front(&root, cx, false);
        event(&root, cx, tells_notice("before", "c1", "error"));
        open_beside(&root, cx, "c1");
        event(&root, cx, tells_notice("beside", "c1", "error"));
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (true, 2));
        assert_eq!(shown.take(), ["before", "beside"]);

        in_front(&root, cx, true);
        let both = read(&["beside", "before"]);
        assert_eq!(next(), both);
        event(&root, cx, both);
        assert_eq!(rings(&root, cx, "/repo"), (false, 0));
        event(&root, cx, tells_notice("seen", "c1", "error"));
        assert_eq!(next(), read(&["seen"]));
        assert!(shown.borrow().is_empty(), "the app is in front");
    }

    // 4rtofl/Gasho.GPUI#1237 の完了の条件 5.
    #[test]
    fn the_error_of_a_subtask_not_in_the_panel_stays_unread_and_the_open_sessions_is_read_as_it_comes() {
        let mut app = TestAppContext::single();
        let mut sessions = with_child(0., json!({}));
        sessions.push(child("c2", "claude", json!({})));
        let (root, cx, next) = on_hub(&mut app, sessions.clone(), asked(), READS);
        in_front(&root, cx, true);
        event(&root, cx, tells_notice("alone", "c1", "error"));
        no_more_read(&root, cx, &next);
        open_beside(&root, cx, "c2");
        event(&root, cx, tells_notice("beside-another", "c1", "error"));
        told(&root, cx, sessions);
        no_more_read(&root, cx, &next);
        event(&root, cx, tells_notice("own", "s1", "error"));
        assert_eq!(next(), read(&["own"]));
        event(&root, cx, read(&["own"]));

        press(&root, cx, "panel-close");
        assert!(!drawn(cx, "subtask-panel"));
        event(&root, cx, tells_notice("closed", "c2", "error"));
        no_more_read(&root, cx, &next);
        assert_eq!(rings(&root, cx, "/repo"), (true, 3));
    }

    #[test]
    fn a_failed_child_alone_can_be_opened_from_the_fold_without_a_stop_button() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![rests(), ended("c1", "failed")], turn("t", &[]));
        event(
            &root,
            cx,
            json!({"type":"event","event":{
                "machine":"m1","sessionId":"c1","event":"StopFailure","at":1,"summary":"timeout"
            }}),
        );
        assert!(!drawn(cx, "subtasks-over-box"));
        press(&root, cx, "failed-subtasks");
        assert!(drawn(cx, "subtask-failed-c1"));
        assert!(!drawn(cx, "subtask-stop-c1"));
        press(&root, cx, "subtask-open-c1");
        assert!(drawn(cx, "subtask-panel"));
        assert!(!drawn(cx, "subtask-panel-stop"));
    }

    // 完了の条件 2・3.
    #[test]
    fn the_subtasks_at_work_are_in_the_orchestrators_conversation() {
        for agent in ["claude", "codex", "antigravity"] {
            let mut app = TestAppContext::single();
            let elsewhere = json!({"cwd": "/repo-fix", "worktree": {"path": "/repo-fix", "repo": "/repo"}});
            let sessions = vec![
                orchestrator(agent, json!({})),
                child("c1", "codex", json!({})),
                child("c2", "antigravity", elsewhere),
            ];
            let (root, cx) = window(&mut app, sessions, asked());
            let list = at(cx, "background-list");
            assert!(list.contains(&at(cx, "subtasks").center()), "{agent}");
            for id in ["c1", "c2"] {
                let row = at(cx, &format!("subtask-{id}"));
                for part in ["agent", "name", "working", "elapsed", "open", "stop"] {
                    let part = at(cx, &format!("subtask-{part}-{id}"));
                    assert!(row.contains(&part.center()), "{agent} {id}: {part:?} in {row:?}");
                }
            }
            assert!(!drawn(cx, "background-list-stop"), "no shell runs");

            let background =
                json!({"background": [{"id": "b1", "kind": "shell", "title": "npm test", "startedAt": 1}]});
            let sessions = vec![orchestrator(agent, background), child("c1", "codex", json!({}))];
            told(&root, cx, sessions);
            let shell = at(cx, "background-list-stop");
            let subtasks = at(cx, "subtasks");
            assert!(
                shell.bottom() <= subtasks.top(),
                "{agent}: under a heading of their own"
            );
            assert!(!drawn(cx, "subtask-open-b1") && !drawn(cx, "subtask-c2"), "{agent}");
        }
    }

    // 完了の条件 4.
    #[test]
    fn a_subtask_done_is_in_the_line_of_where_it_was_handed_out() {
        let mut app = TestAppContext::single();
        let tasks = json!([
            {"name": "調べる", "status": "started", "session": "c1", "agent": "claude"},
            {"name": "直す", "status": "started", "session": "c2", "agent": "codex"},
            {"name": "撮る", "status": "failed", "error": "モデルが見つかりません"},
            {"name": "消えた", "status": "started", "session": "c9", "agent": "claude"}
        ]);
        let sessions = |c1: Value| {
            vec![
                orchestrator("claude", json!({})),
                child("c1", "claude", c1),
                child("c2", "codex", json!({})),
            ]
        };
        let (root, cx) = window(&mut app, sessions(json!({})), delegated(tasks));
        assert!(drawn(cx, "subtask-c1") && drawn(cx, "subtask-c2"));
        // Not over yet: gasho-daemon tells how it went a moment later.
        told(&root, cx, sessions(json!({"status": "idle", "work": null})));
        assert!(drawn(cx, "subtask-c1"));
        let done = json!({"status": "idle", "work": null, "subtask": {"firstSessionId": "c1", "outcome": "done"}});
        told(&root, cx, sessions(done));
        assert!(!drawn(cx, "subtask-c1") && drawn(cx, "subtask-c2"));

        assert!(!drawn(cx, "delegated-0"), "closed");
        press(&root, cx, "delegated");
        for row in 0..4 {
            assert!(drawn(cx, &format!("delegated-{row}")), "{row}");
        }
        assert!(drawn(cx, "delegated-done-0"));
        assert!(drawn(cx, "delegated-working-1"));
        assert!(drawn(cx, "delegated-error-2"));
        assert!(drawn(cx, "delegated-open-0") && drawn(cx, "delegated-open-1"));
        assert!(!drawn(cx, "delegated-open-2"), "it never started");
        assert!(!drawn(cx, "delegated-open-3"), "it is gone");
        let line = place(cx, "delegated").expect("the line");
        let open = place(cx, "delegated-open-0").expect("its button");
        assert!(
            open.right() + px(2.) <= line.right(),
            "the ring around it is not cut off"
        );
        press(&root, cx, "delegated-open-0");
        assert!(drawn(cx, "subtask-panel"));
        assert_eq!(open_session(&root, cx), "s1");
    }

    // 完了の条件 5・8.
    #[test]
    fn a_subtask_opens_beside_its_orchestrators_conversation() {
        let mut app = TestAppContext::single();
        let sessions = vec![
            orchestrator("claude", json!({})),
            child("c1", "claude", json!({})),
            child("c2", "codex", json!({"status": "idle", "startedAt": 3})),
        ];
        let kinds = &["transcript.watch", "transcript.get"];
        let (root, cx, next) = on_hub(&mut app, sessions, asked(), kinds);
        // What is asked for as the connection opens.
        let sent_of = |kind: &str, session: &str| {
            for _ in 0..20 {
                let sent = next();
                let of = match kind {
                    "transcript.watch" => sent["sessions"].to_string().contains(&format!("\"{session}\"")),
                    _ => sent["sessionId"] == session,
                };
                if sent["type"] == kind && of {
                    return sent;
                }
            }
            panic!("no {kind} of {session}")
        };
        press(&root, cx, "subtask-open-c1");
        let watched = sent_of("transcript.watch", "c1");
        assert!(watched["sessions"].to_string().contains("\"s1\""), "{watched}");
        sent_of("transcript.get", "c1");
        assert_eq!(open_session(&root, cx), "s1");
        assert!(drawn(cx, "background-list"), "the orchestrator's conversation stays");
        assert!(!drawn(cx, "working-said"));

        page(&root, cx, "c1", json!([text("u1", "user", "調べて")]));
        assert!(!drawn(cx, "working-said"));
        event(
            &root,
            cx,
            json!({"type": "transcript.append", "machine": "m1", "sessionId": "c1",
                "entries": [text("a1", "assistant", "読んでいます")]}),
        );
        let panel = at(cx, "subtask-panel");
        assert!(
            panel.contains(&at(cx, "working-said").center()),
            "it goes on in the panel"
        );

        // Another in its place.
        press(&root, cx, "subtask-open-c2");
        sent_of("transcript.get", "c2");
        assert!(!drawn(cx, "working-said"));
        page(
            &root,
            cx,
            "c2",
            json!([text("u2", "user", "直して"), text("a2", "assistant", "直しました")]),
        );
        assert!(panel.contains(&at(cx, "reply-card").center()));

        press(&root, cx, "subtask-panel-full");
        assert_eq!(open_session(&root, cx), "c2");
        assert!(!drawn(cx, "subtask-panel"));
    }

    // 4rtofl/Gasho.GPUI#1106: the same path in the two sessions on the screen.
    #[test]
    fn an_image_of_a_subtasks_reply_is_drawn_in_its_panel() {
        let mut app = TestAppContext::single();
        let sessions = vec![
            orchestrator("claude", json!({})),
            child("c2", "claude", json!({"status": "idle", "work": null})),
        ];
        let (root, cx, next) = on_hub(&mut app, sessions, asked(), &["file.get"]);
        press(&root, cx, "subtask-open-c2");
        root.update(cx, |root, cx| root.read_reply_image("docs/a.png", cx));
        assert_eq!(next()["sessionId"], "s1");
        page(
            &root,
            cx,
            "c2",
            json!([
                text("u2", "user", "撮って"),
                text("a2", "assistant", "![図](docs/a.png)")
            ]),
        );
        let sent = next();
        assert_eq!(
            (&sent["sessionId"], &sent["path"]),
            (&json!("c2"), &json!("docs/a.png"))
        );

        let image = json!({"mime": "image/bmp", "data": base64_encode(&bmp(40, 30))});
        let file = json!({"path": "docs/a.png", "size": 1, "mtime": 0, "writable": false, "image": image});
        for (session, shown) in [("s1", false), ("c2", true)] {
            let answer = json!({
                "type": "file", "machine": "m1", "sessionId": session, "path": "docs/a.png", "file": file
            });
            event(&root, cx, answer);
            assert_eq!(drawn(cx, "reply-image:docs/a.png"), shown, "{session}");
        }
        assert!(at(cx, "subtask-panel").contains(&at(cx, "reply-image:docs/a.png").center()));
    }

    // 4rtofl/Gasho.GPUI#1107: each conversation on the screen has its own pictures.
    #[test]
    fn a_subtask_put_away_frees_its_pictures_and_not_those_of_its_orchestrator() {
        const KEY: &str = "/repo/docs/a.png";
        let mut app = TestAppContext::single();
        let sessions = vec![
            orchestrator("claude", json!({})),
            child("c2", "claude", json!({"status": "idle", "work": null})),
        ];
        let (root, cx, _next) = on_hub(&mut app, sessions, asked(), &["file.get"]);
        let answer = |root: &Entity<Root>, cx: &mut VisualTestContext, session: &str| {
            let image = json!({"mime": "image/bmp", "data": base64_encode(&bmp(40, 30))});
            let file = json!({"path": "docs/a.png", "size": 1, "mtime": 0, "writable": false, "image": image});
            let answer = json!({
                "type": "file", "machine": "m1", "sessionId": session, "path": "docs/a.png", "file": file
            });
            event(root, cx, answer);
        };
        let read_beside = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            press(root, cx, "subtask-open-c2");
            let reply = text("a2", "assistant", "![図](docs/a.png)");
            page(root, cx, "c2", json!([text("u2", "user", "撮って"), reply]));
        };
        let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| -> Vec<Shown> {
            root.read_with(cx, |root, _| {
                root.details().map(|detail| shown_in(detail, KEY)).collect()
            })
        };

        root.update(cx, |root, cx| root.read_reply_image("docs/a.png", cx));
        read_beside(&root, cx);
        assert_eq!(shown(&root, cx), [Shown::Reading, Shown::Reading]);
        answer(&root, cx, "c2");
        assert_eq!(shown(&root, cx), [Shown::Reading, Shown::Drawn], "that was of c2");
        answer(&root, cx, "s1");
        assert_eq!(shown(&root, cx), [Shown::Drawn, Shown::Drawn]);
        let pictures: Vec<_> = root.read_with(cx, |root, _| {
            root.details().map(|detail| drawn_in(detail, KEY)).collect()
        });
        let beside = ids(&[&pictures[1]]);
        assert_eq!(freed_since(), []);

        root.update(cx, |root, cx| root.close_panel(cx));
        settle(&root, cx);
        assert_eq!(freed_since(), beside);
        assert_eq!(shown(&root, cx), [Shown::Drawn]);
        assert!(pictures[0].strong_count() > 0);

        // Put away while its image is read, and open again: the answer goes to the one open now.
        read_beside(&root, cx);
        root.update(cx, |root, cx| root.close_panel(cx));
        settle(&root, cx);
        read_beside(&root, cx);
        assert_eq!(shown(&root, cx), [Shown::Drawn, Shown::Reading]);
        answer(&root, cx, "c2");
        assert_eq!(shown(&root, cx), [Shown::Drawn, Shown::Drawn]);
        assert_eq!(freed_since(), []);
    }

    // 完了の条件 6.
    #[test]
    fn what_a_subtask_asks_is_answered_in_its_panel() {
        let mut app = TestAppContext::single();
        let ask = |request: Value| json!({"status": "waiting", "permissionRequests": [request]});
        let sessions = |request: Value| vec![orchestrator("claude", json!({})), child("c1", "claude", ask(request))];
        let bash = json!({"id": "p1", "toolName": "Bash", "input": "{\"command\":\"ls\"}"});
        let (root, cx, next) = on_hub(&mut app, sessions(bash), asked(), &["permission.answer"]);
        press(&root, cx, "subtask-open-c1");
        page(&root, cx, "c1", json!([text("u1", "user", "調べて")]));
        let panel = at(cx, "subtask-panel");
        assert!(panel.contains(&at(cx, "allow-0").center()));
        press(&root, cx, "allow-0");
        let sent = next();
        assert_eq!(
            (&sent["sessionId"], &sent["permissionId"], &sent["decision"]),
            (&json!("c1"), &json!("p1"), &json!("allow"))
        );
        answer(&root, cx, &sent, json!({"ok": true}));

        let question = json!({"id": "p2", "toolName": "AskUserQuestion", "input": "{}", "questions": [
            {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
        ]});
        told(&root, cx, sessions(question));
        press(&root, cx, "option-0-1");
        press(&root, cx, "answer-questions");
        let sent = next();
        assert_eq!(
            (&sent["sessionId"], &sent["permissionId"]),
            (&json!("c1"), &json!("p2"))
        );
        assert_eq!(sent["answers"], json!([{"picked": [1]}]));
    }

    // 完了の条件 7.
    #[test]
    fn a_subtask_is_stopped_alone() {
        let mut app = TestAppContext::single();
        let sessions = |c1: Value, c2: Value| {
            vec![
                orchestrator("claude", json!({})),
                child("c1", "claude", c1),
                child("c2", "codex", c2),
            ]
        };
        let (root, cx, next) = on_hub(
            &mut app,
            sessions(json!({}), json!({})),
            asked(),
            &["session.interrupt", "session.stopTask"],
        );
        press(&root, cx, "subtask-stop-c1");
        let sent = next();
        assert_eq!(
            (&sent["type"], &sent["sessionId"]),
            (&json!("session.interrupt"), &json!("c1"))
        );
        // Pressed again, it sends nothing more.
        press(&root, cx, "subtask-stop-c1");
        answer(&root, cx, &sent, json!({"ok": true}));
        assert!(drawn(cx, "subtask-c1"), "it is stopping");
        // Claude Code's tells how it went half a minute later: it is gone from the list as it stops.
        told(&root, cx, sessions(json!({"status": "idle", "work": null}), json!({})));
        assert!(!drawn(cx, "subtask-c1") && drawn(cx, "subtask-c2"));
        // It was told to go on.
        told(&root, cx, sessions(json!({}), json!({})));
        assert!(drawn(cx, "subtask-c1"));

        press(&root, cx, "subtask-open-c2");
        press(&root, cx, "subtask-panel-stop");
        let sent = next();
        assert_eq!(
            (&sent["type"], &sent["sessionId"]),
            (&json!("session.interrupt"), &json!("c2"))
        );
        answer(&root, cx, &sent, json!({"ok": false, "error": "止められませんでした"}));
        assert!(drawn(cx, "subtask-error-c2"));
    }

    // 4rtofl/Gasho.Epic#2075.
    #[test]
    fn the_stop_of_the_panel_is_as_red_under_the_pointer_as_the_row_s_while_it_can_be_pressed() {
        let mut app = TestAppContext::single();
        let sessions = || vec![orchestrator("claude", json!({})), child("c1", "claude", json!({}))];
        let (root, cx, _next) = on_hub(&mut app, sessions(), asked(), &["session.interrupt"]);
        press(&root, cx, "subtask-open-c1");
        let (ground, border) = under_pointer(&root, cx, "subtask-panel-full");
        assert_eq!(ground, 0, "the button beside it takes no ground");
        let (red, _) = under_pointer(&root, cx, "subtask-stop-c1");
        assert_ne!(red, 0, "the row's is red");
        let panel_s = under_pointer(&root, cx, "subtask-panel-stop");
        assert_eq!(panel_s, (red, border), "its border is lit as the other button's");

        let offline = with(machine(sessions()), json!({"connected": false}));
        event(&root, cx, json!({"type": "machine", "machine": offline}));
        assert_eq!(under_pointer(&root, cx, "subtask-panel-stop").0, 0, "not connected");
        told(&root, cx, sessions());
        assert_eq!(under_pointer(&root, cx, "subtask-panel-stop").0, red);
        press(&root, cx, "subtask-panel-stop");
        assert_eq!(under_pointer(&root, cx, "subtask-panel-stop").0, 0, "it is stopping");
    }

    // 完了の条件 9.
    #[test]
    fn a_subtask_that_asks_comes_first_and_over_the_message_box() {
        let mut app = TestAppContext::single();
        let asks =
            json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]});
        let sessions = |c2: Value| {
            vec![
                orchestrator("claude", json!({})),
                child("c1", "claude", json!({})),
                child("c2", "codex", c2),
            ]
        };
        let mut entries = vec![
            text("b0", "user", "前の依頼"),
            text("b1", "assistant", &"前の答え。\n\n".repeat(60)),
        ];
        entries.extend(asked());
        let (root, cx) = window(&mut app, sessions(asks), entries);
        assert!(at(cx, "subtask-c2").bottom() <= at(cx, "subtask-c1").top());
        assert!(drawn(cx, "subtask-asking-c2") && !drawn(cx, "subtask-asking-c1"));
        assert!(!drawn(cx, "subtasks-over-box"), "the latest turn is shown");

        // The turn before.
        root.update(cx, |root, cx| root.go_page(0, cx));
        settle(&root, cx);
        let over = at(cx, "subtasks-over-box");
        assert!(over.contains(&at(cx, "subtask-c1").center()));
        assert!(over.contains(&at(cx, "subtask-c2").center()));
        assert!(over.bottom() <= at(cx, "message-box").top());

        // The list hidden, the one that asks stays until it no longer does.
        root.update(cx, |root, cx| root.toggle_background(cx));
        settle(&root, cx);
        assert!(drawn(cx, "subtask-c2") && !drawn(cx, "subtask-c1"));
        told(&root, cx, sessions(json!({})));
        assert!(!drawn(cx, "subtasks-over-box") && !drawn(cx, "subtask-c2"));
    }

    // 完了の条件 10.
    #[test]
    fn a_subtask_another_took_over_is_the_row_of_the_one_that_goes_on() {
        let mut app = TestAppContext::single();
        let tasks = json!([{"name": "調べる", "status": "started", "session": "c1", "agent": "claude"}]);
        let replaced = json!({"status": "idle", "subtask": {"firstSessionId": "c1", "replacedBy": "c2"}});
        let sessions = vec![
            orchestrator("claude", json!({})),
            child("c1", "claude", replaced),
            child("c2", "codex", json!({"subtask": {"firstSessionId": "c1"}})),
        ];
        let (root, cx) = window(&mut app, sessions, delegated(tasks));
        assert!(drawn(cx, "subtask-c2") && !drawn(cx, "subtask-c1"));
        press(&root, cx, "delegated");
        assert!(drawn(cx, "delegated-working-0"));
        press(&root, cx, "delegated-open-0");
        let shown = root.read_with(cx, |root, _| format!("{:?}", root.panel));
        assert!(shown.contains("c2"), "{shown}");
    }

    // 完了の条件 13: nothing leaves the list where the window is narrow, the names are long and there are many.
    #[test]
    fn many_subtasks_of_long_names_stay_in_their_list() {
        let ids: Vec<String> = (0..12).map(|i| format!("c{i}")).collect();
        for width in [1600., 800., 400.] {
            let mut app = TestAppContext::single();
            let long = "とても長い名前の作業".repeat(12);
            let sessions = std::iter::once(orchestrator("claude", json!({})))
                .chain(ids.iter().map(|id| child(id, "claude", json!({"name": long}))))
                .collect();
            let (root, cx) = window(&mut app, sessions, asked());
            cx.simulate_resize(size(px(width), px(900.)));
            settle(&root, cx);
            let list = at(cx, "background-list");
            assert!(list.left() >= px(0.) && list.right() <= px(width), "{width}: {list:?}");
            for id in &ids {
                for part in ["name", "elapsed", "open", "stop"] {
                    let place = at(cx, &format!("subtask-{part}-{id}"));
                    assert!(
                        list.left() <= place.left() && place.right() <= list.right(),
                        "{width} {id}: {part} {place:?} in {list:?}"
                    );
                }
                let (name, stop) = (
                    at(cx, &format!("subtask-name-{id}")),
                    at(cx, &format!("subtask-stop-{id}")),
                );
                assert!(name.size.width >= px(60.), "{width} {id}: {name:?}");
                assert!(!name.intersects(&stop), "{width} {id}: {name:?} {stop:?}");
            }
        }
    }

    /// What `orchestration_collect` answers of `subtasks`: the session, the status and the reply of each.
    fn collected(subtasks: &[(&str, &str, &str)]) -> String {
        let told = |(id, status, reply): &(&str, &str, &str)| {
            json!({
                "session": id, "name": format!("{id} の作業"), "agent": "claude", "status": status, "reply": reply
            })
        };
        json!({"subtasks": subtasks.iter().map(told).collect::<Vec<_>>()}).to_string()
    }

    /// `turn`, in which the skill pdf was used.
    fn with_skill(mut turn: Vec<Value>) -> Vec<Value> {
        let skill = json!({"type": "tool_use", "name": "Skill", "input": "{\"skill\":\"pdf\"}"});
        turn.insert(1, said("skill", "assistant", skill));
        turn
    }

    fn knows_the_skill(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").skills = Some(vec![SkillInfo {
                name: "pdf".into(),
                description: None,
            }]);
        });
        settle(root, cx);
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 1.
    #[test]
    fn the_subtasks_a_turn_handed_out_are_listed_over_the_skills_it_used() {
        let mut app = TestAppContext::single();
        let entries = with_skill(turn("e0", &[("delegate", started(&["c1", "c2"]))]));
        let sessions = vec![rests(), ended("c1", "done"), ended("c2", "done")];
        let (root, cx) = window(&mut app, sessions, entries);
        knows_the_skill(&root, cx);
        let list = at(cx, "used-subtasks");
        assert!(at(cx, "reply-card").bottom() <= list.top());
        assert!(list.bottom() <= at(cx, "used-skill-0").top());
        for n in 0..2 {
            for part in ["agent", "name", "open"] {
                let place = at(cx, &format!("used-subtask-{part}-{n}"));
                assert!(list.contains(&place.center()), "{part} {n}: {place:?} in {list:?}");
            }
        }
        assert!(!drawn(cx, "used-subtask-2"));
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 1・2: Antigravity calls the tools of every MCP server with one of its own.
    #[test]
    fn the_subtasks_of_an_orchestrator_of_antigravity_are_listed() {
        for (tool, answer) in [
            ("delegate", started(&["c1"])),
            ("collect", collected(&[("c1", "done", "読みました")])),
        ] {
            let mut app = TestAppContext::single();
            let mut entries = turn("e0", &[(tool, answer)]);
            let call = &mut entries[1]["blocks"][0];
            call["name"] = json!("call_mcp_tool");
            call["summary"] = json!(format!("MCP Tool orchestration_{tool}"));
            let orchestrator = orchestrator("antigravity", json!({"status": "idle", "work": null}));
            let (_, cx) = window(&mut app, vec![orchestrator, ended("c1", "done")], entries);
            assert!(drawn(cx, "used-subtask-open-0"), "{tool}");
        }
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 2・10.
    #[test]
    fn a_turn_lists_the_subtasks_whose_results_it_took_and_not_those_still_at_work() {
        let whole = collected(&[
            ("c2", "working", ""),
            ("c1", "done", "読みました"),
            ("c3", "failed", ""),
        ]);
        // As a gasho-daemon before 4rtofl/Gasho.Daemon#577 cuts it.
        let long = "あ".repeat(1_500);
        let cut = collected(&[("c2", "working", ""), ("c1", "done", &long), ("c3", "failed", &long)]);
        let cut: String = cut.chars().take(2_000).chain("… (+1400 chars)".chars()).collect();
        for (answer, listed) in [(whole, 2), (cut, 1)] {
            let mut app = TestAppContext::single();
            let mut entries = turn("e0", &[("delegate", started(&["c1", "c2", "c3"]))]);
            entries.extend(turn("e1", &[("collect", answer)]));
            let sessions = vec![
                rests(),
                ended("c1", "done"),
                child("c2", "claude", json!({})),
                ended("c3", "failed"),
            ];
            let (_, cx) = window(&mut app, sessions, entries);
            for n in 0..3 {
                assert_eq!(
                    drawn(cx, &format!("used-subtask-open-{n}")),
                    n < listed,
                    "{n} of {listed}"
                );
            }
            assert!(!drawn(cx, "used-subtask-working-0"), "c1 comes first");
        }
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 3.
    #[test]
    fn a_subtask_handed_out_and_taken_back_in_a_turn_is_listed_once() {
        let mut app = TestAppContext::single();
        let calls = [
            ("delegate", started(&["c1"])),
            ("collect", collected(&[("c2", "done", "直しました")])),
        ];
        let replaced = json!({"status": "idle", "work": null, "subtask": {"firstSessionId": "c1", "replacedBy": "c2"}});
        let goes_on = json!({"status": "idle", "work": null, "subtask": {"firstSessionId": "c1", "outcome": "done"}});
        let sessions = vec![rests(), child("c1", "claude", replaced), child("c2", "codex", goes_on)];
        let (root, cx) = window(&mut app, sessions, turn("e0", &calls));
        assert!(drawn(cx, "used-subtask-0") && !drawn(cx, "used-subtask-1"));
        press(&root, cx, "used-subtask-open-0");
        let shown = root.read_with(cx, |root, _| format!("{:?}", root.panel));
        assert!(shown.contains("c2"), "{shown}");
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 4.
    #[test]
    fn a_subtask_listed_opens_beside_its_orchestrator_by_its_name_and_by_its_button() {
        for part in ["name", "open"] {
            let mut app = TestAppContext::single();
            let entries = turn("e0", &[("delegate", started(&["c1", "c2"]))]);
            let sessions = vec![rests(), ended("c1", "done"), ended("c2", "done")];
            let (root, cx) = window(&mut app, sessions, entries);
            assert!(!drawn(cx, "subtask-panel"));
            press(&root, cx, &format!("used-subtask-{part}-1"));
            assert!(drawn(cx, "subtask-panel"), "{part}");
            let shown = root.read_with(cx, |root, _| format!("{:?}", root.panel));
            assert!(shown.contains("c2"), "{part}: {shown}");
            assert_eq!(open_session(&root, cx), "s1", "{part}");
            assert!(
                drawn(cx, "used-subtasks"),
                "{part}: the orchestrator's conversation stays"
            );
        }
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 5.
    #[test]
    fn subtasks_are_listed_without_a_skill_and_nothing_is_without_a_subtask() {
        let mut app = TestAppContext::single();
        let entries = turn("e0", &[("delegate", started(&["c1"]))]);
        let (_, cx) = window(&mut app, vec![rests(), ended("c1", "done")], entries);
        assert!(drawn(cx, "used-subtask-0") && !drawn(cx, "used-skill-0"));

        let mut app = TestAppContext::single();
        let calls = [("collect", collected(&[("c1", "working", "")]))];
        let sessions = vec![rests(), child("c1", "claude", json!({}))];
        let (root, cx) = window(&mut app, sessions, with_skill(turn("e0", &calls)));
        knows_the_skill(&root, cx);
        assert!(!drawn(cx, "used-subtasks"));
        let gap = at(cx, "used-skill-0").top() - at(cx, "reply-card").bottom();
        assert!(gap < px(24.), "the skills are right under the card: {gap:?}");
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 6.
    #[test]
    fn the_line_of_those_handed_out_gives_way_to_the_list_as_the_turn_ends() {
        let mut app = TestAppContext::single();
        let sessions = |orchestrator: Value| vec![orchestrator, ended("c1", "done")];
        let entries = turn("e0", &[("delegate", started(&["c1"]))]);
        let (root, cx) = window(&mut app, sessions(orchestrator("claude", json!({}))), entries);
        let shows = |cx: &mut VisualTestContext| (drawn(cx, "delegated"), drawn(cx, "used-subtasks"));
        assert_eq!(shows(cx), (true, false), "at work");
        let waits = json!({"status": "idle", "work": null, "awaiting": {"for": "CI", "then": "直す", "at": 1}});
        told(&root, cx, sessions(orchestrator("claude", waits)));
        assert_eq!(shows(cx), (true, false), "it goes on by itself");
        told(&root, cx, sessions(rests()));
        assert_eq!(shows(cx), (false, true), "over");

        // The conversation shown whole tells of no skills under a reply either.
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").transcript_mut().turns = None;
        });
        settle(&root, cx);
        assert_eq!(shows(cx), (true, false), "shown whole");
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 7.
    #[test]
    fn how_a_subtask_goes_is_told_unless_it_is_done() {
        let mut app = TestAppContext::single();
        let sessions = |c5: Value| {
            vec![
                rests(),
                ended("c1", "done"),
                ended("c2", "failed"),
                child("c3", "claude", json!({"status": "waiting"})),
                child("c4", "claude", json!({})),
                child("c5", "claude", c5),
            ]
        };
        let entries = turn("e0", &[("delegate", started(&["c1", "c2", "c3", "c4", "c5"]))]);
        let (root, cx, next) = on_hub(&mut app, sessions(json!({})), entries, &["session.interrupt"]);
        press(&root, cx, "subtask-stop-c5");
        let sent = next();
        assert_eq!(sent["sessionId"], "c5");
        answer(&root, cx, &sent, json!({"ok": true}));
        told(&root, cx, sessions(json!({"status": "idle", "work": null})));
        let says = [None, Some("failed"), Some("asking"), Some("working"), Some("stopped")];
        for (n, said) in says.into_iter().enumerate() {
            for state in ["done", "failed", "asking", "working", "stopped"] {
                let selector = format!("used-subtask-{state}-{n}");
                assert_eq!(drawn(cx, &selector), said == Some(state), "{selector}");
            }
        }
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 8.
    #[test]
    fn a_subtask_never_started_says_why_and_one_gone_its_name_alone() {
        let mut app = TestAppContext::single();
        let tasks = json!({"tasks": [
            {"name": "撮る", "status": "failed", "error": "モデルが見つかりません"},
            {"name": "消えた", "status": "started", "session": "c9", "agent": "claude"}
        ]});
        let (root, cx) = window(&mut app, vec![rests()], turn("e0", &[("delegate", tasks.to_string())]));
        assert!(drawn(cx, "used-subtask-error-0") && !drawn(cx, "used-subtask-error-1"));
        for n in 0..2 {
            assert!(!drawn(cx, &format!("used-subtask-open-{n}")), "{n}");
            press(&root, cx, &format!("used-subtask-name-{n}"));
            assert!(!drawn(cx, "subtask-panel"), "{n}");
        }
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 9.
    #[test]
    fn past_eight_subtasks_the_others_show_as_they_are_asked_for() {
        for count in [8, 10] {
            let mut app = TestAppContext::single();
            let ids: Vec<String> = (0..count).map(|i| format!("c{i}")).collect();
            let sessions = std::iter::once(rests())
                .chain(ids.iter().map(|id| ended(id, "done")))
                .collect();
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            // gasho-daemon starts eight at most at a time.
            let calls: Vec<_> = ids.chunks(8).map(|ids| ("delegate", started(ids))).collect();
            let (root, cx) = window(&mut app, sessions, turn("e0", &calls));
            assert!(drawn(cx, "used-subtask-7") && !drawn(cx, "used-subtask-8"), "{count}");
            assert_eq!(drawn(cx, "used-subtasks-more"), count > 8, "{count}");
            if count > 8 {
                press(&root, cx, "used-subtasks-more");
                assert!(drawn(cx, "used-subtask-8") && drawn(cx, "used-subtask-9"));
            }
        }
    }

    // 4rtofl/Gasho.GPUI#1132 の完了の条件 12: its pictures are in the pull request; here, that nothing leaves the list.
    #[test]
    fn many_subtasks_of_long_names_stay_in_the_list_under_a_reply() {
        let ids: Vec<String> = (0..8).map(|i| format!("c{i}")).collect();
        for width in [1600., 800., 400.] {
            let mut app = TestAppContext::single();
            let long = "とても長い名前の作業".repeat(12);
            let sessions = std::iter::once(rests())
                .chain((ids.iter()).map(|id| with(ended(id, "failed"), json!({"name": long}))))
                .collect();
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            let why = "候補のモデルは、どれも利用枠の上限に達しています。".repeat(6);
            let refused = json!({"tasks": [{"name": long, "status": "failed", "error": why}]});
            let calls = [("delegate", started(&ids[1..])), ("delegate", refused.to_string())];
            let (root, cx) = window(&mut app, sessions, turn("e0", &calls));
            cx.simulate_resize(size(px(width), px(900.)));
            settle(&root, cx);
            let list = at(cx, "used-subtasks");
            assert!(list.left() >= px(0.) && list.right() <= px(width), "{width}: {list:?}");
            let inside = |place: Bounds<Pixels>| list.left() <= place.left() && place.right() <= list.right();
            for n in 0..7 {
                let [name, state, open] =
                    ["name", "failed", "open"].map(|part| at(cx, &format!("used-subtask-{part}-{n}")));
                assert!(
                    inside(name) && inside(state) && inside(open),
                    "{width} {n}: {name:?} {open:?}"
                );
                assert!(name.size.width >= px(60.), "{width} {n}: {name:?}");
                assert!(
                    name.right() <= state.left() && state.right() <= open.left(),
                    "{width} {n}"
                );
            }
            let why = at(cx, "used-subtask-error-7");
            assert!(inside(why), "{width}: {why:?} in {list:?}");
        }
    }
}
