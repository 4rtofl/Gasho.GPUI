// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Reactions as they are drawn (4rtofl/Gasho.Epic#823): the sidebar's heading and stack in place of 「自動処理」,
//! the screen's two columns, the posts among the pages of a conversation, and the dialog that makes one. Off, or
//! with a gasho-daemon that keeps none, all is as it was.

use gasho_gpui::automation::AutomationRun;
use gasho_gpui::state::TranscriptTurn;
use gasho_gpui::usage::iso_time;
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, size};
use serde_json::json;

use super::super::dialogs::Dialog;
use super::super::sidebar::items;
use super::super::theme::SECONDARY;
use super::super::{Live, Root, Route, Screen, parts::window_for_test, tests::root_for_test};
use super::Pane;

/// When ci-fix last ran.
const T: f64 = 1_796_447_040_000.;
const HOUR: f64 = 3_600_000.;

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        panic!("expected connected screen");
    };
    live
}

/// A working server whose gasho-daemon keeps Reactions (`can`), with ci-fix (🩹, on, its conversation c1) and
/// epic-review (a draft, its conversation c2), and the Beta feature `reactions` turned `on`.
fn set_up(live: &mut Live, can: bool, on: bool) {
    live.machines.list = serde_json::from_value(json!([{
        "id": "m1", "name": "box", "connected": true, "canAutomations": true, "canReactions": can,
        "sessions": [
            {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true},
            {"sessionId": "c1", "cwd": "/repo", "status": "idle", "managed": true, "automationId": "a1"},
            {"sessionId": "c2", "cwd": "/repo", "status": "idle", "managed": true, "automationId": "a2"}
        ],
        "automations": [
            {"id": "a1", "name": "ci-fix", "emoji": "🩹", "enabled": true, "lastRunAt": T, "chatSessionId": "c1",
             "trigger": {"type": "schedule", "at": "09:00"}},
            {"id": "a2", "name": "epic-review", "draft": true, "enabled": false, "chatSessionId": "c2"}
        ]
    }]))
    .unwrap();
    live.machines.received = true;
    live.machines.beta = serde_json::from_value(json!({"channel": "beta", "features": [{
        "id": "reactions", "name": "Reactions", "description": "説明", "epic": "4rtofl/Gasho.Epic#823",
        "status": "trial", "default": false, "on": on, "chosen": true, "enabled": on
    }]}))
    .unwrap();
}

fn window(
    app: &mut TestAppContext,
    width: f32,
    can: bool,
    on: bool,
    route: Route,
) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        set_up(live(&mut root), can, on);
        root.go(route, cx);
        // As the machines come from gasho-hub: the Reactions seen for the first time are taken as read.
        root.sync_reactions(cx);
        root
    });
    cx.simulate_resize(size(gpui::px(width), gpui::px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn at(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

fn pages(root: &mut Root) -> Vec<&'static str> {
    items::items(live(root)).shown.iter().map(|item| item.page).collect()
}

fn turn(index: u64, at: f64) -> TranscriptTurn {
    TranscriptTurn {
        index,
        uuid: format!("u{index}"),
        ts: Some(iso_time(at)),
        prompt: format!("{index} の指示"),
        end_ts: None,
        answer: None,
        title: None,
    }
}

fn run(id: &str, at: f64, summary: Option<&str>) -> AutomationRun {
    serde_json::from_value(json!({
        "id": id, "automationId": "a1", "name": "ci-fix", "at": at, "sessionId": "r1",
        "event": {"kind": "manual", "at": at},
        "summary": summary, "finishedAt": summary.map(|_| at + 120_000.)
    }))
    .unwrap()
}

// The parent's 「Beta 機能」: on, the sidebar has the heading 「Reactions」 and its stack where 「自動処理」 was, which is
// in neither the pages nor the settings' order; off, or with a gasho-daemon that keeps none, it is as it was.
#[gpui::test]
fn while_on_the_sidebar_has_the_reactions_in_place_of_the_automations(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, true, Route::Home);
    assert!(at(cx, "reactions-heading").is_some());
    let first = at(cx, "avatar-stack-item-m1/a1").expect("the one that ran last is drawn");
    let second = at(cx, "avatar-stack-item-m1/a2").expect("the other is drawn");
    assert!(first.left() < second.left(), "the one that ran last on the left");
    assert!(at(cx, "reactions-none").is_none());
    root.update(cx, |root, _| {
        assert!(!pages(root).contains(&"automations"));
        let first = items::first(live(root));
        assert!(first.iter().all(|item| item.id != "automations"));
        // Moved in the settings while on, the order sent keeps 「自動処理」 where it was kept (gasho-hub's note).
        let present: Vec<&str> = first.iter().map(|item| item.id).collect();
        let kept: Vec<String> = ["home", "automations", "devices", "plugins"].map(String::from).to_vec();
        let order = gasho_gpui::sidebar_items::moved(&present, &kept, "plugins", 0).expect("moved");
        assert_eq!(&order[..4], ["plugins", "home", "automations", "devices"]);
    });

    for (can, on) in [(true, false), (false, true)] {
        root.update(cx, |root, _| set_up(live(root), can, on));
        redraw(&root, cx);
        assert!(at(cx, "reactions-heading").is_none(), "can {can}, on {on}");
        root.update(cx, |root, _| {
            assert!(pages(root).contains(&"automations"), "can {can}, on {on}")
        });
    }
}

// 4rtofl/Gasho.Epic#950: the ▸／▾ beside 「Reactions」 folds their stack and unfolds it; the heading still opens the
// Reactions screen.
#[gpui::test]
fn the_chevron_folds_the_stack_and_the_heading_opens_the_screen(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, true, Route::Home);
    let fold = at(cx, "reactions-fold").expect("the chevron is drawn");
    let title = at(cx, "reactions-title").expect("the heading is drawn");
    assert!(fold.left() >= title.right(), "on the heading's right");
    assert!(at(cx, "reactions-stack").is_some());

    cx.simulate_click(fold.center(), gpui::Modifiers::none());
    redraw(&root, cx);
    assert!(at(cx, "reactions-stack").is_none(), "folded");
    assert!(at(cx, "reactions-heading").is_some(), "its heading stays");
    root.update(cx, |root, _| {
        assert!(root.sidebar.reactions_folded);
        assert_eq!(live(root).route, Route::Home, "folding opens nothing");
    });

    let fold = at(cx, "reactions-fold").expect("the chevron is drawn");
    cx.simulate_click(fold.center(), gpui::Modifiers::none());
    redraw(&root, cx);
    assert!(at(cx, "reactions-stack").is_some(), "unfolded");

    let title = at(cx, "reactions-title").expect("the heading is drawn");
    cx.simulate_click(title.center(), gpui::Modifiers::none());
    redraw(&root, cx);
    root.update(cx, |root, _| assert_eq!(live(root).route, Route::Automations));
}

// Folded, the Reactions are the smile's row, with the blue dot while one has posts not read.
#[gpui::test]
fn folded_the_reactions_are_a_row_with_the_dot_of_posts_not_read(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, true, Route::Home);
    root.update(cx, |root, cx| {
        root.sidebar.collapsed = true;
        cx.notify();
    });
    redraw(&root, cx);
    assert!(at(cx, "nav-reactions").is_some());
    assert!(at(cx, "reactions-heading").is_none());
    assert!(
        at(cx, "nav-reactions-unread").is_none(),
        "seen for the first time: read"
    );
    root.update(cx, |root, cx| {
        let live = live(root);
        live.machines.list[0].automations.as_mut().unwrap()[0].last_run_at = Some(f64::MAX);
        cx.notify();
    });
    redraw(&root, cx);
    assert!(at(cx, "nav-reactions-unread").is_some(), "it ran since");
}

// 4rtofl/Gasho.GPUI#564: under the pointer, the circle of a Reaction rises and grows to 1.25 times, and drops back
// when the pointer leaves, without shaking: frame after frame it is as wide as it is high, its middle stays where it
// was across, and it rises by whole device pixels. The test's window has a scale factor of 2, and `painted_quads`
// gives device pixels.
#[gpui::test]
fn a_reactions_circle_keeps_its_middle_while_it_lifts_and_drops(app: &mut TestAppContext) {
    let (_, cx) = window(app, 1280., true, true, Route::Home);
    let slot = at(cx, "avatar-stack-item-m1/a1").expect("the circle of ci-fix");
    let (slot_x, slot_y) = (f32::from(slot.center().x) * 2., f32::from(slot.center().y) * 2.);
    let ground = gpui::Background::from(gpui::Hsla::from(SECONDARY()));
    // The round quad of the circles' color whose middle is nearest the slot's (the next circle's is 40 off or more).
    let circle = |cx: &mut VisualTestContext| {
        let quads = cx.update(|window, _| window.painted_quads());
        let middles = quads.iter().filter(|quad| quad.background == ground).map(|quad| {
            let b = quad.bounds;
            let middle = ((b.left().0 + b.right().0) / 2., (b.top().0 + b.bottom().0) / 2.);
            (b.size.width.0, b.size.height.0, middle)
        });
        let away = |(x, y): (f32, f32)| (x - slot_x).abs() + (y - slot_y).abs();
        middles
            .filter(|(width, _, _)| *width >= 60.)
            .min_by(|a, b| away(a.2).total_cmp(&away(b.2)))
            .expect("the circle is drawn")
    };
    let draw = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    };
    draw(cx);
    let (rest, _, (x, y)) = circle(cx);
    assert_eq!(rest, 72., "36 across");

    let frames = |cx: &mut VisualTestContext, count: usize| {
        let mut sizes = Vec::new();
        for _ in 0..count {
            cx.executor().advance_clock(std::time::Duration::from_millis(8));
            draw(cx);
            let (width, height, middle) = circle(cx);
            assert_eq!(width, height, "round");
            assert_eq!(middle.0, x, "its middle stays across: {sizes:?}");
            assert_eq!(
                (middle.1 - y).fract(),
                0.,
                "it rises by whole device pixels: {middle:?}"
            );
            sizes.push(width);
        }
        sizes
    };
    cx.simulate_mouse_move(slot.center(), None, gpui::Modifiers::none());
    let up = frames(cx, 40);
    assert!(up.iter().any(|size| *size > rest), "it grows: {up:?}");
    assert_eq!(*up.last().unwrap(), 90., "to 45 across: {up:?}");

    cx.simulate_mouse_move(
        gpui::point(gpui::px(900.), gpui::px(700.)),
        None,
        gpui::Modifiers::none(),
    );
    let down = frames(cx, 60);
    assert!(down.iter().any(|size| *size < 90.), "it shrinks: {down:?}");
    assert_eq!(circle(cx), (rest, rest, (x, y)), "back where it was");
}

// The prototype's two columns: the list (288 wide) with 「新しい Reaction」, 「記録」 and the groups, beside the
// conversation of the one that ran last, open on its session.
#[gpui::test]
fn the_screen_lists_the_reactions_beside_the_conversation_of_the_one_that_ran_last(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, true, Route::Automations);
    let list = at(cx, "reaction-list").expect("the list is drawn");
    assert_eq!(f32::from(list.size.width), 288.);
    for drawn in [
        "reaction-new",
        "reaction-runs",
        "reaction-group-有効",
        "reaction-group-作りかけ",
        "reaction-chat",
    ] {
        assert!(at(cx, drawn).is_some(), "{drawn}");
    }
    assert!(at(cx, "reaction-group-停止中").is_none(), "no group with none");
    assert!(at(cx, "reaction-chat").unwrap().left() >= list.right());
    root.update(cx, |root, _| {
        assert_eq!(root.detail_ref().map(|d| d.transcript.session_id.as_str()), Some("c1"));
        assert_eq!(
            root.reactions.last.as_deref(),
            Some("m1/a1"),
            "kept as the one opened last"
        );
    });

    let starts_under_its_heading = |cx: &mut VisualTestContext| {
        let heading = at(cx, "reaction-chat-heading").expect("its heading is drawn");
        let conversation = at(cx, "reaction-conversation").expect("its conversation is drawn");
        assert_eq!(conversation.top(), heading.bottom(), "nothing between them");
    };
    starts_under_its_heading(cx);

    root.update(cx, |root, cx| root.open_reaction("m1", "a2", cx));
    redraw(&root, cx);
    starts_under_its_heading(cx);
    root.update(cx, |root, _| {
        assert_eq!(root.detail_ref().map(|d| d.transcript.session_id.as_str()), Some("c2"));
        let live = live(root);
        assert!(live.pages().is_some_and(|p| p.reaction().is_some_and(|a| a.id == "a2")));
        assert_eq!(
            live.prompt_placeholder().as_ref(),
            "いつ何をするかを書く",
            "a draft not begun"
        );
    });

    root.update(cx, |root, cx| root.open_reaction_runs(cx));
    redraw(&root, cx);
    assert!(at(cx, "reaction-records").is_some());
    assert!(at(cx, "reaction-chat").is_none());
    root.update(cx, |root, _| {
        assert!(root.detail_ref().is_none(), "no conversation beside the records")
    });

    // As gasho-web's records: a row's name opens its Reaction's conversation; a removed one's is only named.
    root.update(cx, |root, _| {
        let records = &mut live(root).reaction_records;
        records.told("m1", run("p1", T, Some("## CI を直しました")));
        let mut gone = run("p2", T - HOUR, None);
        gone.automation_id = "removed".into();
        records.told("m1", gone);
        records.machines.get_mut("m1").expect("told").read = true;
    });
    redraw(&root, cx);
    assert!(
        at(cx, "automation-name-m1-p2").is_none(),
        "a removed Reaction's is not a link"
    );
    let name = at(cx, "automation-name-m1-p1").expect("its name is drawn");
    cx.simulate_click(name.center(), gpui::Modifiers::none());
    root.update(cx, |root, _| {
        assert_eq!(
            root.reactions.pane,
            Pane::Chat {
                machine: "m1".into(),
                id: "a1".into()
            }
        )
    });
}

// A conversation opened reads its posts up to its last run, where the working server's clock is ahead of this one's
// (gasho-web's `Math.max(Date.now(), lastRunAt)`); a working server with an older gasho-daemon is told of, its
// automations left out.
#[gpui::test]
fn the_list_tells_of_an_older_gasho_daemon_and_reading_follows_a_clock_ahead(app: &mut TestAppContext) {
    let ahead = gasho_gpui::usage::now_ms() + 24. * HOUR;
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let live = live(&mut root);
        set_up(live, true, true);
        live.machines.list[0].automations.as_mut().unwrap()[0].last_run_at = Some(ahead);
        let older: gasho_gpui::state::MachineInfo = serde_json::from_value(json!({
            "id": "m2", "name": "linux", "connected": true, "canAutomations": true,
            "automations": [{"id": "x1", "name": "朝のまとめ", "enabled": true}]
        }))
        .unwrap();
        live.machines.list.push(older);
        root.go(Route::Automations, cx);
        root
    });
    cx.simulate_resize(size(gpui::px(1280.), gpui::px(900.)));
    redraw(&root, cx);
    assert!(at(cx, "reactions-older").is_some());
    assert!(at(cx, "reaction-row-m2/x1").is_none());
    assert!(at(cx, "reaction-row-m1/a1").is_some());
    root.update(cx, |root, _| {
        assert_eq!(root.reactions.opened("m1/a1"), Some(ahead));
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        assert!(!root.reactions.is_unread(&super::listed(live)[0]));
    });
}

// Narrow, as Just Chat's: the list alone, then what is picked alone with the arrow back.
#[gpui::test]
fn on_a_narrow_window_the_list_and_the_conversation_take_the_width_in_turn(app: &mut TestAppContext) {
    let (root, cx) = window(app, 600., true, true, Route::Automations);
    assert!(at(cx, "reaction-list").is_some());
    assert!(at(cx, "reaction-chat").is_none());
    root.update(cx, |root, cx| root.open_reaction("m1", "a1", cx));
    redraw(&root, cx);
    assert!(at(cx, "reaction-list").is_none());
    assert!(at(cx, "reaction-chat").is_some());
    assert!(at(cx, "reactions-back").is_some());
    root.update(cx, |root, _| {
        assert_eq!(
            root.reactions.pane,
            Pane::Chat {
                machine: "m1".into(),
                id: "a1".into()
            }
        )
    });
}

// The parent's 「会話」: a run is a post, a page among the turns in the order of time (the turn before it ends where
// the next begins); while its session works, いまの様子; once done, the answer card with its summary.
#[gpui::test]
fn a_run_is_a_post_among_the_pages_of_its_conversation(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        live.detail.as_mut().expect("the conversation is open").transcript.turns =
            Some(vec![turn(0, T - HOUR), turn(4, T + HOUR)]);
        live.reaction_records.told("m1", run("p1", T, None));
        let pages = live.pages().unwrap();
        assert_eq!(pages.turns.len(), 3);
        assert!(pages.post(0).is_none() && pages.post(2).is_none());
        assert_eq!(pages.post(1).map(|r| r.id.as_str()), Some("p1"));
        assert_eq!(pages.turns[1].index, 4, "the turn before it ends where the next begins");
        assert_eq!(pages.post_place("p1"), Some(1));
    });
    root.update(cx, |root, cx| root.go_page(1, cx));
    redraw(&root, cx);
    assert!(at(cx, "post-page").is_some());
    assert!(at(cx, "post-working").is_some());
    assert!(at(cx, "post-answer").is_none());

    root.update(cx, |root, _| {
        live(root)
            .reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")))
    });
    redraw(&root, cx);
    assert!(at(cx, "post-working").is_none());
    assert!(at(cx, "post-answer").is_some());
    assert!(at(cx, "post-status").is_some());
    // Its session gone, it says so (gasho-web's 「終了したセッション」); there, 「セッションを開く」.
    assert!(at(cx, "post-ended").is_some());
    assert!(at(cx, "post-session").is_none());
    root.update(cx, |root, _| {
        let session = serde_json::from_value(json!({"sessionId": "r1", "cwd": "/repo", "status": "idle"})).unwrap();
        live(root).machines.list[0].sessions.push(session);
    });
    redraw(&root, cx);
    assert!(at(cx, "post-session").is_some());
    assert!(at(cx, "post-ended").is_none());

    // Off, the conversation shows no post, as the 「自動処理」 screen shows none.
    root.update(cx, |root, _| {
        let live = live(root);
        live.route = Route::Session {
            machine: "m1".into(),
            session_id: "c1".into(),
        };
        assert_eq!(live.pages().map(|p| p.turns.len()), Some(2));
    });
}

// The parent's Modal: the glyph, the name and the emoji, 「絵文字なし」 first; 「作成する」 once a name is written.
#[gpui::test]
fn the_dialog_makes_a_reaction_with_a_name_and_an_emoji(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, true, Route::Automations);
    root.update_in(cx, |root, window, cx| root.open_reaction_dialog(None, window, cx));
    redraw(&root, cx);
    for drawn in [
        "reaction-dialog",
        "reaction-dialog-glyph",
        "reaction-emoji-none",
        "reaction-emoji-22",
    ] {
        assert!(at(cx, drawn).is_some(), "{drawn}");
    }
    assert!(at(cx, "reaction-server").is_none(), "one working server: none to pick");
    root.update(cx, |root, _| {
        let Some(Dialog::Reaction(d)) = &live(root).dialog else {
            panic!("the dialog is open");
        };
        assert_eq!(
            (d.editing.as_deref(), d.machine.as_str(), d.emoji.as_deref()),
            (None, "m1", None)
        );
        assert!(!d.ready(""));
    });

    root.update(cx, |root, cx| root.close_modal(cx));
    root.update_in(cx, |root, window, cx| {
        root.open_reaction_dialog(Some(("m1".into(), "a1".into())), window, cx)
    });
    root.update(cx, |root, cx| {
        assert_eq!(root.inputs[super::super::REACTION_NAME].read(cx).text(), "ci-fix");
        let Some(Dialog::Reaction(d)) = &live(root).dialog else {
            panic!("the dialog is open");
        };
        assert_eq!((d.editing.as_deref(), d.emoji.as_deref()), (Some("a1"), Some("🩹")));
        assert!(!d.ready("ci-fix"), "nothing changed yet");
    });
}
