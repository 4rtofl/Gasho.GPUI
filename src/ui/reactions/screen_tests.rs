// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Reactions as they are drawn (4rtofl/Gasho.Epic#823, the trial feature reactions, Gasho Canary's): the sidebar's
//! heading and stack in place of 「自動処理」, the screen's two columns, the posts among the pages of a conversation, and
//! the dialog that makes one. In Gasho, or with a gasho-daemon that keeps none, all is as it was.

// Gasho has few of these tests: the helpers of the others are not used there.
#![cfg_attr(not(feature = "canary"), allow(dead_code, unused_imports))]

use gasho_gpui::automation::AutomationRun;
use gasho_gpui::state::{TranscriptTurn, result_lost};
use gasho_gpui::usage::iso_time;
use gasho_gpui::ws;
use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px, size};
use serde_json::json;

use super::super::dialogs::Dialog;
use super::super::sidebar::heading::tests::{connect, connect_to};
use super::super::sidebar::items;
use super::super::theme::SECONDARY;
use super::super::{
    INPUT, Live, Root, Route, Screen,
    parts::window_for_test,
    tests::{hub_event, root_for_test},
    window_controls::{self, told},
};
use super::Pane;

/// When ci-fix last ran.
pub(super) const T: f64 = 1_796_447_040_000.;
pub(super) const HOUR: f64 = 3_600_000.;

pub(super) fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        panic!("expected connected screen");
    };
    live
}

/// A working server whose gasho-daemon keeps Reactions (`can`), with ci-fix (🩹, on, its conversation c1) and
/// epic-review (a draft, its conversation c2).
fn set_up(live: &mut Live, can: bool) {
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
}

/// A window `width` wide on `route`, with the working server of [`set_up`]. ci-fix's conversation was the one opened
/// last (gasho-web's `lastOpened`): the screen opens it while nothing is picked.
pub(in crate::ui) fn window(
    app: &mut TestAppContext,
    width: f32,
    can: bool,
    route: Route,
) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        set_up(live(&mut root), can);
        root.reactions.last = Some(super::key("m1", "a1"));
        root.go(route, cx);
        // As the machines come from gasho-hub: the Reactions seen for the first time are taken as read.
        root.sync_reactions(cx);
        root
    });
    cx.simulate_resize(size(gpui::px(width), gpui::px(900.)));
    redraw(&root, cx);
    (root, cx)
}

pub(super) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

pub(super) fn at(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

fn pages(root: &mut Root) -> Vec<&'static str> {
    items::items(live(root)).shown.iter().map(|item| item.page).collect()
}

pub(super) fn turn(index: u64, at: f64) -> TranscriptTurn {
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

pub(super) fn run(id: &str, at: f64, summary: Option<&str>) -> AutomationRun {
    serde_json::from_value(json!({
        "id": id, "automationId": "a1", "name": "ci-fix", "at": at, "sessionId": "r1",
        "event": {"kind": "manual", "at": at},
        "summary": summary, "finishedAt": summary.map(|_| at + 120_000.)
    }))
    .unwrap()
}

// The parent's: in Gasho Canary, the sidebar has the heading 「Reactions」 and its stack where 「自動処理」 was, which is
// in neither the pages nor the settings' order; with a gasho-daemon that keeps none, it is as it was.
#[cfg(feature = "canary")]
#[gpui::test]
fn while_on_the_sidebar_has_the_reactions_in_place_of_the_automations(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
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

    // A gasho-daemon that keeps none.
    root.update(cx, |root, _| set_up(live(root), false));
    redraw(&root, cx);
    assert!(at(cx, "reactions-heading").is_none());
    root.update(cx, |root, _| assert!(pages(root).contains(&"automations")));
}

// Gasho has no reactions: 「自動処理」 is among the sidebar's pages and the palette's, and no 「Reactions」.
#[cfg(not(feature = "canary"))]
#[gpui::test]
fn in_gasho_the_sidebar_and_the_palette_have_the_automations(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
    assert!(at(cx, "reactions-heading").is_none());
    root.update(cx, |root, _| assert!(pages(root).contains(&"automations")));
    let pages: Vec<String> = palette_pages(&root, cx).into_iter().map(|(label, _)| label).collect();
    assert!(!pages.iter().any(|p| p == "Reactions"));
    assert!(pages.iter().any(|p| p == "自動処理"));
}

// 4rtofl/Gasho.Epic#950: the ▸／▾ beside 「Reactions」 folds their stack and unfolds it; the heading still opens the
// Reactions screen.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_chevron_folds_the_stack_and_the_heading_opens_the_screen(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
    let fold = at(cx, "reactions-fold").expect("the chevron is drawn");
    let title = at(cx, "reactions-title").expect("the heading is drawn");
    assert!(fold.left() >= title.right(), "on the heading's right");
    assert!(at(cx, "reactions-stack").is_some());

    cx.simulate_click(fold.center(), gpui::Modifiers::none());
    redraw(&root, cx);
    assert!(at(cx, "reactions-stack").is_none(), "folded");
    assert!(at(cx, "reactions-heading").is_some(), "its heading stays");
    root.update(cx, |root, cx| {
        assert!(root.sidebar_view.read(cx).reactions_folded);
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

// gasho-web's `title` of it.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_chevron_says_whether_it_folds_or_unfolds(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
    for says in ["畳む", "開く"] {
        let said = super::super::tooltip::said_over(cx, "reactions-fold").map(|(text, _)| text);
        assert_eq!(said.as_deref(), Some(says));
        root.update(cx, |root, cx| root.toggle_fold_reactions(cx));
        redraw(&root, cx);
    }
}

// Folded, the Reactions are the smile's row, with the blue dot while one has posts not read.
#[cfg(feature = "canary")]
#[gpui::test]
fn folded_the_reactions_are_a_row_with_the_dot_of_posts_not_read(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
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
#[cfg(feature = "canary")]
#[gpui::test]
fn a_reactions_circle_keeps_its_middle_while_it_lifts_and_drops(app: &mut TestAppContext) {
    let (_, cx) = window(app, 1280., true, Route::Home);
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
// conversation of the one opened last, open on its session.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_screen_lists_the_reactions_beside_the_conversation_of_the_one_opened_last(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let list = at(cx, "reaction-list").expect("the list is drawn");
    assert_eq!(f32::from(list.size.width), 288.);
    for drawn in [
        "reaction-new",
        "reaction-runs",
        "reaction-group-Enabled",
        "reaction-group-Draft",
        "reaction-chat",
    ] {
        assert!(at(cx, drawn).is_some(), "{drawn}");
    }
    assert!(at(cx, "reaction-group-Paused").is_none(), "no group with none");
    assert!(at(cx, "reaction-chat").unwrap().left() >= list.right());
    root.update(cx, |root, _| {
        assert_eq!(
            root.detail_ref().map(|d| d.transcript().session_id.as_str()),
            Some("c1")
        );
        assert_eq!(
            root.reactions.last.as_deref(),
            Some("m1/a1"),
            "kept as the one opened last"
        );
        // gasho-web's `firstPlaceholder`, none for one defined: the box asks to go on, as on any latest page.
        let live = live(root);
        assert!(
            live.pages()
                .is_some_and(|p| p.turns.is_empty() && p.reaction().is_some_and(|a| a.id == "a1"))
        );
        assert_eq!(
            live.prompt_placeholder().as_ref(),
            "続けて指示する",
            "one defined, not begun either"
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
        assert_eq!(
            root.detail_ref().map(|d| d.transcript().session_id.as_str()),
            Some("c2")
        );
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
#[cfg(feature = "canary")]
#[gpui::test]
fn the_list_tells_of_an_older_gasho_daemon_and_reading_follows_a_clock_ahead(app: &mut TestAppContext) {
    let ahead = gasho_gpui::usage::now_ms() + 24. * HOUR;
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.reactions.last = Some(super::key("m1", "a1"));
        let live = live(&mut root);
        set_up(live, true);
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
#[cfg(feature = "canary")]
#[gpui::test]
fn on_a_narrow_window_the_list_and_the_conversation_take_the_width_in_turn(app: &mut TestAppContext) {
    let (root, cx) = window(app, 600., true, Route::Automations);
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

/// The Reaction whose row of the list is lit as the one open (gasho-web's `aria-current`), by its key.
fn lit(cx: &mut VisualTestContext) -> Option<&'static str> {
    let current = at(cx, "reaction-current")?;
    ["m1/a1", "m1/a2", "m1/a3", "m1/a4"]
        .into_iter()
        .find(|key| at(cx, &format!("reaction-row-{key}")).is_some_and(|row| row.contains(&current.center())))
}

/// The session of the conversation open.
fn open_session(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| {
        root.detail_ref().map(|d| d.transcript().session_id.clone())
    })
}

// The parent's 6 (gasho-web's `fallback`, `groups[0]?.items[0]`, from 4rtofl/Gasho.Web#274): with nothing picked and
// none opened before, the screen opens the first Reaction of its list, of 作りかけ, else of 有効, else of 停止中, each as
// the working servers list them, whichever ran last; from then on it is the one opened last. One opened before that is
// gone counts as none.
#[cfg(feature = "canary")]
#[gpui::test]
fn with_none_opened_before_the_screen_opens_the_first_of_its_list(app: &mut TestAppContext) {
    // `set_up`'s: ci-fix ran last, epic-review is a draft.
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        set_up(live(&mut root), true);
        root.go(Route::Automations, cx);
        root
    });
    cx.simulate_resize(size(gpui::px(1280.), gpui::px(900.)));
    redraw(&root, cx);
    redraw(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("c2"), "作りかけ first");
    assert_eq!(lit(cx), Some("m1/a2"));
    root.update(cx, |root, _| {
        assert_eq!(root.reactions.last.as_deref(), Some("m1/a2"), "the one opened last now")
    });

    // No draft: the first of 有効 as listed, not ci-fix, which ran after it, nor nightly, paused, which ran last.
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.reactions.last = Some(super::key("m1", "removed"));
        let live = live(&mut root);
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canAutomations": true, "canReactions": true,
            "sessions": [
                {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true},
                {"sessionId": "c1", "cwd": "/repo", "status": "idle", "managed": true, "automationId": "a1"},
                {"sessionId": "c3", "cwd": "/repo", "status": "idle", "managed": true, "automationId": "a3"},
                {"sessionId": "c4", "cwd": "/repo", "status": "idle", "managed": true, "automationId": "a4"}
            ],
            "automations": [
                {"id": "a4", "name": "nightly", "enabled": false, "lastRunAt": T + HOUR, "chatSessionId": "c4"},
                {"id": "a3", "name": "pr-watch", "enabled": true, "lastRunAt": T - HOUR, "chatSessionId": "c3"},
                {"id": "a1", "name": "ci-fix", "enabled": true, "lastRunAt": T, "chatSessionId": "c1"}
            ]
        }]))
        .unwrap();
        live.machines.received = true;
        root.go(Route::Automations, cx);
        root
    });
    cx.simulate_resize(size(gpui::px(1280.), gpui::px(900.)));
    redraw(&root, cx);
    redraw(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("c3"), "有効's first");
    assert_eq!(lit(cx), Some("m1/a3"));
}

// The parent's 4 (gasho-web's `fallback`, on a computer's screen alone: `desktop`, 768px and wider): in a narrower
// window, with nothing picked, the list opens no conversation and lights no row, the one opened before neither. Widened
// to 768px, the screen opens the one opened last beside the list, and lights it; narrowed again, the list alone, none
// lit.
#[cfg(feature = "canary")]
#[gpui::test]
fn in_a_narrow_window_nothing_picked_opens_nothing_and_lights_no_row(app: &mut TestAppContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        set_up(live(&mut root), true);
        root.reactions.last = Some(super::key("m1", "a1"));
        root.go(Route::Home, cx);
        root
    });
    cx.simulate_resize(size(gpui::px(720.), gpui::px(900.)));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.open_reactions(cx));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(at(cx, "reaction-list").is_some());
    assert!(at(cx, "reaction-chat").is_none());
    assert_eq!(lit(cx), None);
    assert_ne!(open_session(&root, cx).as_deref(), Some("c1"), "ci-fix's is not opened");

    cx.simulate_resize(size(gpui::px(768.), gpui::px(900.)));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(at(cx, "reaction-chat").is_some());
    assert_eq!(lit(cx), Some("m1/a1"));
    assert_eq!(open_session(&root, cx).as_deref(), Some("c1"));

    cx.simulate_resize(size(gpui::px(720.), gpui::px(900.)));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(at(cx, "reaction-list").is_some());
    assert!(at(cx, "reaction-chat").is_none());
    assert_eq!(lit(cx), None);
    assert_ne!(open_session(&root, cx).as_deref(), Some("c1"), "ci-fix's went");
}

// The parent's 2 for the records (gasho-web's `RunsPane`, `p-4 md:p-6`): 16px round them in a window narrower than
// 768px, 24px from there.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_records_are_16px_in_below_768px_and_24px_from_there(app: &mut TestAppContext) {
    for (width, padding) in [(720., 16.), (767., 16.), (768., 24.), (1280., 24.)] {
        let (root, cx) = window(app, width, true, Route::Automations);
        root.update(cx, |root, cx| root.open_reaction_runs(cx));
        redraw(&root, cx);
        redraw(&root, cx);
        let pane = at(cx, "reaction-records").expect("the records' pane");
        let records = at(cx, "records").expect("the records");
        let padding = gpui::px(padding);
        assert_eq!(
            (records.left() - pane.left(), records.top() - pane.top()),
            (padding, padding),
            "{width}"
        );
    }
}

// The parent's 「会話」: a run is a post, a page among the turns in the order of time (the turn before it ends where
// the next begins); while its session works, what it does (here, that it works, as its session is not listed yet); once
// done, the answer card with its summary.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_run_is_a_post_among_the_pages_of_its_conversation(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        live.detail
            .as_mut()
            .expect("the conversation is open")
            .transcript_mut()
            .turns = Some(vec![turn(0, T - HOUR), turn(4, T + HOUR)]);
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

// 4rtofl/Gasho.Epic#2135: 「セッションを開く」 of a run's post opens that run in the Reaction tab of its worktree, with no tab of
// its own, though another run started since.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_run_opened_from_its_post_is_the_one_the_reaction_tab_shows(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        for (id, at) in [("r1", T), ("r2", T + HOUR)] {
            let session = json!({"sessionId": id, "cwd": "/repo", "status": "idle", "managed": true,
                "reactionId": "a1", "startedAt": at});
            live.machines.list[0]
                .sessions
                .push(serde_json::from_value(session).unwrap());
        }
        let detail = live.detail.as_mut().expect("the conversation is open");
        detail.transcript_mut().turns = Some(vec![turn(0, T - HOUR), turn(4, T + HOUR)]);
        live.reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")));
    });
    root.update(cx, |root, cx| root.go_page(1, cx));
    redraw(&root, cx);
    let button = at(cx, "post-session").expect("「セッションを開く」");
    cx.simulate_click(button.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("r1"));
    assert!(at(cx, "tab-active-reaction").is_some() && at(cx, "reaction-runs").is_some());
    assert!(at(cx, "tab-r1").is_none() && at(cx, "tab-r2").is_none());
    assert!(at(cx, "tab-s1").is_some(), "the person's");

    // The Reactions screen has its conversation and the post as before.
    root.update(cx, |root, cx| root.open_reaction("m1", "a1", cx));
    redraw(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("c1"));
    assert!(at(cx, "reaction-chat").is_some() && at(cx, "reaction-switch").is_some());
}

// gasho-web's `RunPost`: the line of its event under its heading is `text-[15px]` at the conversation's `leading-[1.8]`,
// 27px high whatever the conversation's text size, then 24px (`mb-6`) to what its session does.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_post_s_event_is_a_line_of_15px_text_at_1_8(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        live.detail
            .as_mut()
            .expect("the conversation is open")
            .transcript_mut()
            .turns = Some(vec![turn(0, T - HOUR), turn(4, T + HOUR)]);
        live.reaction_records.told("m1", run("p1", T, None));
    });
    root.update(cx, |root, cx| root.go_page(1, cx));
    redraw(&root, cx);
    let event = at(cx, "post-event").expect("its event");
    assert_eq!(f32::from(event.size.height), 27.);
    let working = at(cx, "post-working").expect("what its session does");
    assert_eq!(working.top(), event.bottom() + gpui::px(24.));
}

// gasho-web's `ReactionsView`: 「この Reaction は見つかりません。…」 is a line at the top left of the right (`p-6`),
// across all of it, not a `Notice` in the middle of a 512px column.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_reaction_not_found_is_said_at_the_top_left_of_the_right(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, cx| root.open_reaction("m1", "gone", cx));
    redraw(&root, cx);
    let screen = at(cx, "reactions").expect("the screen");
    let list = at(cx, "reaction-list").expect("the list");
    let note = at(cx, "reactions-note").expect("見つかりません");
    assert_eq!((note.left(), note.top()), (list.right(), screen.top()));
    assert_eq!(note.right(), screen.right());
}

// The parent's Modal: the glyph, the name and the emoji, 「絵文字なし」 first; 「作成する」 once a name is written.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_dialog_makes_a_reaction_with_a_name_and_an_emoji(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update_in(cx, |root, window, cx| root.open_reaction_dialog(None, window, cx));
    redraw(&root, cx);
    for drawn in [
        "modal-panel",
        "reaction-dialog-glyph",
        "reaction-emoji-none",
        "reaction-emoji-22",
    ] {
        assert!(at(cx, drawn).is_some(), "{drawn}");
    }
    assert!(at(cx, "reaction-server").is_none(), "one working server: none to pick");
    root.update(cx, |root, cx| {
        let Some(Dialog::Reaction(d)) = live(root).dialog(cx) else {
            panic!("the dialog is open");
        };
        assert_eq!(
            (d.editing.as_deref(), d.machine.as_str(), d.emoji.as_deref()),
            (None, "m1", None)
        );
        assert!(!d.ready("", &[]));
    });

    root.update(cx, |root, cx| root.close_modal(cx));
    root.update_in(cx, |root, window, cx| {
        root.open_reaction_dialog(Some(("m1".into(), "a1".into())), window, cx)
    });
    root.update(cx, |root, cx| {
        assert_eq!(root.field(super::super::REACTION_NAME, cx).read(cx).text(), "ci-fix");
        let Some(Dialog::Reaction(d)) = live(root).dialog(cx) else {
            panic!("the dialog is open");
        };
        assert_eq!((d.editing.as_deref(), d.emoji.as_deref()), (Some("a1"), Some("🩹")));
        assert!(!d.ready("ci-fix", &[]), "nothing changed yet");
    });
}

/// Answers what was sent as `wire` as gasho-hub does.
pub(super) fn answer(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    wire: &serde_json::Value,
    result: serde_json::Value,
) {
    root.update(cx, |root, cx| {
        let event =
            json!({"type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result});
        root.ws_event(hub_event(event), cx);
    });
    redraw(root, cx);
}

/// m1's connection to gasho-hub, as gasho-hub tells it.
#[cfg(feature = "canary")]
fn told_connected(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool) {
    root.update(cx, |root, cx| {
        // As before the first snapshot: the count of what waits would go to the app icon, over a real session bus.
        live(root).machines.received = false;
        let event = json!({"type": "machine", "machine": {
            "id": "m1", "name": "box", "connected": connected, "canAutomations": true, "canReactions": true,
            "sessions": [{"sessionId": "c1", "cwd": "/repo", "status": "idle", "managed": true, "automationId": "a1"}],
            "automations": [
                {"id": "a1", "name": "ci-fix", "enabled": true, "lastRunAt": T, "chatSessionId": "c1",
                 "trigger": {"type": "schedule", "at": "09:00"}}
            ]
        }});
        root.ws_event(hub_event(event), cx);
        live(root).machines.received = true;
    });
    redraw(root, cx);
}

// gasho-web's `useAllRuns`: what ran while the working server alone was away was not told.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_records_of_a_working_server_are_read_again_once_it_is_back(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| {
        live(root).reaction_records = Default::default();
        connect(root, "automation.runs", cx)
    });
    told_connected(&root, cx, true);
    let wire = sent().expect("automation.runs");
    answer(
        &root,
        cx,
        &wire,
        json!({"ok": true, "automationRuns": [run_json("r1", T)]}),
    );
    let shown = |cx: &mut VisualTestContext| {
        root.update(cx, |root, _| {
            let posts = live(root).reaction_records.posts("m1", "a1");
            posts.iter().map(|r| r.id.clone()).collect::<Vec<_>>()
        })
    };
    assert_eq!(shown(cx), ["r1"]);
    told_connected(&root, cx, true);
    assert_eq!(sent(), None, "read once while it is connected");

    // Away while another screen shows, too.
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    told_connected(&root, cx, false);
    told_connected(&root, cx, true);
    assert_eq!(sent(), None, "not until they are shown");
    root.update(cx, |root, cx| root.go(Route::Automations, cx));
    let wire = sent().expect("read again");
    let read = json!({"ok": true, "automationRuns": [run_json("r2", T + HOUR), run_json("r1", T)]});
    answer(&root, cx, &wire, read);
    assert_eq!(shown(cx), ["r1", "r2"]);

    told_connected(&root, cx, false);
    assert_eq!(sent(), None, "not while it is away");
    told_connected(&root, cx, true);
    assert!(sent().is_some(), "read again on the screen");
}

// gasho-web's `RunsPane`: what was read shows until it is read again.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_records_read_before_a_working_server_was_away_show_as_they_are_read_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| {
        root.open_reaction_runs(cx);
        live(root).reaction_records = Default::default();
        connect(root, "automation.runs", cx)
    });
    told_connected(&root, cx, true);
    let height = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        let reading = at(cx, "records-reading").is_some();
        (!reading).then(|| at(cx, "records").expect("the records").size.height)
    };
    assert_eq!(height(cx), None, "read for the first time: nothing to show");
    let wire = sent().expect("automation.runs");
    let two = [run_json("r2", T + HOUR), run_json("r1", T)];
    answer(&root, cx, &wire, json!({"ok": true, "automationRuns": two}));
    let rows = height(cx).expect("the two read");

    told_connected(&root, cx, false);
    assert_eq!(height(cx), Some(rows), "away");
    told_connected(&root, cx, true);
    let wire = sent().expect("read again");
    assert_eq!(height(cx), Some(rows), "being read again");
    let three = [
        run_json("r3", T + 2. * HOUR),
        run_json("r2", T + HOUR),
        run_json("r1", T),
    ];
    answer(&root, cx, &wire, json!({"ok": true, "automationRuns": three}));
    assert!(height(cx).is_some_and(|h| h > rows), "with what ran meanwhile");
}

// 4rtofl/Gasho.Epic#1235 (8-12): the words of every other screen.
#[cfg(feature = "canary")]
#[gpui::test]
fn what_was_asked_on_a_connection_lost_says_that_its_result_is_not_known(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, cx| {
        let sent = connect(root, "automation.run", cx);
        root.run_reaction("m1", "a1", cx);
        sent().expect("automation.run");
        root.reactions_connection_lost();
        assert_eq!(root.reactions.error("m1/a1"), Some(&*result_lost()));
    });
}

#[cfg(feature = "canary")]
fn run_json(id: &str, at: f64) -> serde_json::Value {
    json!({"id": id, "automationId": "a1", "name": "ci-fix", "at": at, "event": {"kind": "manual", "at": at}})
}

// gasho-web's `Conversation`: 「{m.name} はオフラインです。…」 before all else, and the conversation back with its server.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_conversation_of_an_offline_working_server_says_so_in_its_place(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    assert!(at(cx, "composer-column").is_some(), "its conversation is open");
    root.update(cx, |root, cx| root.set_value(INPUT, "書きかけ", cx));
    told_connected(&root, cx, false);
    assert!(at(cx, "reaction-offline").is_some());
    assert!(at(cx, "composer-column").is_none());

    // One whose conversation was not open is not waited for either.
    root.update(cx, |root, cx| {
        root.leave_reaction_chat(cx);
        live(root).machines.list[0].automations.as_mut().unwrap()[0].chat_session_id = None;
        root.sync_reactions(cx);
    });
    redraw(&root, cx);
    assert!(at(cx, "reaction-offline").is_some());

    told_connected(&root, cx, true);
    assert!(at(cx, "reaction-offline").is_none());
    assert!(at(cx, "composer-column").is_some());
    root.update(cx, |root, cx| assert_eq!(root.value(INPUT, cx), "書きかけ"));
}

/// Sends `text` in the conversation open, on a connection lost before its result comes, then back. What was sent.
#[cfg(feature = "canary")]
fn send_on_a_connection_lost(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) -> serde_json::Value {
    let sent = root.update(cx, |root, cx| {
        let sent = connect(root, "session.input", cx);
        root.set_value(INPUT, text, cx);
        root.send_input(cx);
        sent
    });
    let wire = sent().expect("session.input");
    assert_eq!(wire["text"], text);
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        root.ws_event(ws::Event::Connected, cx);
        assert_eq!(root.value(INPUT, cx), "", "it left the box as it was sent");
    });
    redraw(root, cx);
    wire
}

#[cfg(feature = "canary")]
fn put_back(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| root.update(cx, |root, cx| root.put_back_unsent(window, cx)));
    redraw(root, cx);
    root.read_with(cx, |root, cx| root.value(INPUT, cx))
}

// 4rtofl/Gasho.Epic#1543: gasho-web's Reaction conversation has the session screen's `unsent`.
#[cfg(feature = "canary")]
#[gpui::test]
fn an_input_of_a_reaction_the_connection_was_lost_in_is_told_and_put_back(app: &mut TestAppContext) {
    for width in [1280., 600.] {
        let (root, cx) = window(app, width, true, Route::Automations);
        root.update(cx, |root, cx| root.open_reaction("m1", "a1", cx));
        redraw(&root, cx);
        assert!(at(cx, "composer-column").is_some(), "{width}: its conversation is open");
        assert!(at(cx, "bubble-unsent").is_none(), "{width}: nothing was sent");

        send_on_a_connection_lost(&root, cx, "直して");
        assert!(at(cx, "bubble-unsent").is_some(), "{width}: it may not have been sent");
        assert_eq!(put_back(&root, cx), "直して", "{width}");
        assert!(at(cx, "bubble-unsent").is_none(), "{width}: it is in the box");
    }
}

#[cfg(feature = "canary")]
#[gpui::test]
fn what_tells_of_an_input_of_a_reaction_goes_as_it_is_closed(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    send_on_a_connection_lost(&root, cx, "直して");
    assert!(at(cx, "bubble-unsent").is_some());
    root.update(cx, |root, cx| root.dismiss_unsent(cx));
    redraw(&root, cx);
    assert!(at(cx, "bubble-unsent").is_none());
    root.update(cx, |root, cx| assert_eq!(root.value(INPUT, cx), ""));
}

#[cfg(feature = "canary")]
#[gpui::test]
fn each_reaction_tells_of_its_own_input_and_puts_that_back(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let open = |cx: &mut VisualTestContext, id: &str| {
        root.update(cx, |root, cx| root.open_reaction("m1", id, cx));
        redraw(&root, cx);
    };
    send_on_a_connection_lost(&root, cx, "a1 へ");
    open(cx, "a2");
    assert_eq!(open_session(&root, cx).as_deref(), Some("c2"));
    assert!(at(cx, "bubble-unsent").is_none(), "that was sent to the other");
    send_on_a_connection_lost(&root, cx, "a2 へ");
    assert!(at(cx, "bubble-unsent").is_some());
    assert_eq!(put_back(&root, cx), "a2 へ");
    assert!(
        at(cx, "composer-bubble").is_none(),
        "nor that its conversation was being read"
    );

    open(cx, "a1");
    assert!(at(cx, "bubble-unsent").is_some(), "still there on the way back");
    assert_eq!(put_back(&root, cx), "a1 へ");
    assert!(at(cx, "bubble-unsent").is_none());
}

// 4rtofl/Gasho.Epic#1271: the conversation has no layer here, and the message box's view, which draws it, draws the
// frames of an image in it: one out of sight asks for none.
#[cfg(feature = "canary")]
#[gpui::test]
fn an_image_scrolled_out_of_sight_in_a_reaction_s_conversation_asks_for_no_frames(app: &mut TestAppContext) {
    use gasho_gpui::media_controller::Outcome;

    use super::super::{parts::drawn, tests::gif};

    let (root, cx) = window(app, 1280., true, Route::Automations);
    redraw(&root, cx);
    root.update(cx, |root, cx| {
        let image = gpui::Image::from_bytes(gpui::ImageFormat::Gif, gif(&[10, 10]));
        let image = image.to_image_data(cx.svg_renderer()).expect("a GIF");
        let detail = live(root).detail.as_mut().expect("its conversation is open");
        // Its turns asked for, and none told: the conversation shown whole.
        detail.set_idle();
        detail.transcript_mut().loaded = true;
        detail.transcript_mut().asked_turns = true;
        detail.transcript_mut().entries = serde_json::from_value(json!([
            {"uuid": "e0", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "f1", "name": "SendUserFile", "input": "{}",
                    "sent": {"files": [{"path": "/repo/a.gif", "kind": "image"}]}}
            ]},
            {"uuid": "e1", "role": "assistant", "blocks": [{"type": "text", "text": "一つの段落。\n\n".repeat(80)}]}
        ]))
        .unwrap();
        detail.transcript_mut().revision += 1;
        detail.media.put("/repo/a.gif", Outcome::Loaded(image));
    });
    // Come to its end, where it opens.
    redraw(&root, cx);
    redraw(&root, cx);
    let composer = root.read_with(cx, |root, _| root.composer.entity_id());
    // How often the message box's view is drawn in two seconds, ten rounds of the image's frames, `y` down its conversation.
    let drawn_in_2s = |cx: &mut VisualTestContext, y: f32| {
        root.update(cx, |root, _| {
            let detail = live(root).detail.as_ref().expect("its conversation is open");
            detail.scroll.set_offset(gpui::point(gpui::px(0.), gpui::px(-y)));
        });
        redraw(&root, cx);
        let pass = |cx: &mut VisualTestContext| {
            for _ in 0..20 {
                cx.executor().advance_clock(std::time::Duration::from_millis(100));
                cx.run_until_parked();
            }
        };
        // What it had asked for where it was.
        pass(cx);
        let before = drawn::times(composer);
        pass(cx);
        drawn::times(composer) - before
    };
    let played = drawn_in_2s(cx, 0.);
    assert!(played >= 20, "{played}");
    assert_eq!(drawn_in_2s(cx, 1500.), 0, "out of sight");
    assert!(drawn_in_2s(cx, 0.) >= 20, "in sight again");
}

/// The files `names` to attach, in a folder of their own.
#[cfg(feature = "canary")]
fn files_to_attach<const N: usize>(test: &str, names: [&str; N]) -> [std::path::PathBuf; N] {
    let dir = std::env::temp_dir().join(format!("gasho-gpui-{test}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    names.map(|name| {
        let path = dir.join(name);
        std::fs::write(&path, "hello").unwrap();
        path
    })
}

/// Drops `file` on the message box, then pastes a picture in it.
#[cfg(feature = "canary")]
fn drop_and_paste(root: &Entity<Root>, cx: &mut VisualTestContext, file: &std::path::Path) {
    root.update(cx, |root, cx| root.drop_paths(vec![file.to_owned()], cx));
    redraw(root, cx);
    root.update(cx, |root, cx| {
        root.paste_images(vec![gpui::Image::from_bytes(gpui::ImageFormat::Png, vec![1, 2, 3])], cx);
    });
    redraw(root, cx);
}

/// The files in the box of the conversation open.
#[cfg(feature = "canary")]
fn attached(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("a conversation is open");
        detail.attachments.names()
    })
}

// 4rtofl/Gasho.Epic#1543: gasho-web's Reaction conversation takes files as the session screen does.
#[cfg(feature = "canary")]
#[gpui::test]
fn files_attached_in_a_reaction_s_box_are_sent_and_put_back_with_its_text(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| live(root).machines.list[0].can_schedule_messages = true);
    let [chosen, dropped] = files_to_attach("reaction-files", ["chosen.txt", "dropped.txt"]);
    for selector in ["plus-menu-button", "plus-attach"] {
        redraw(&root, cx);
        let on = at(cx, selector).unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(on.center(), Modifiers::none());
    }
    assert!(cx.did_prompt_for_paths(), "the files are asked for");
    cx.simulate_path_prompt_response(|_| Some(vec![chosen.clone()]));
    redraw(&root, cx);
    drop_and_paste(&root, cx, &dropped);
    let names = ["chosen.txt", "dropped.txt", "image.png"];
    assert_eq!(attached(&root, cx), names);

    let wire = send_on_a_connection_lost(&root, cx, "見て");
    let sent = wire["files"].as_array().expect("its files");
    assert_eq!(
        sent.iter().map(|f| f["name"].as_str().unwrap()).collect::<Vec<_>>(),
        names
    );
    assert!(attached(&root, cx).is_empty(), "they left the box as they were sent");

    assert_eq!(put_back(&root, cx), "見て");
    assert_eq!(attached(&root, cx), names);
    assert!(at(cx, "bubble-unsent").is_none());
    std::fs::remove_dir_all(chosen.parent().unwrap()).ok();
}

#[cfg(feature = "canary")]
#[gpui::test]
fn a_reaction_s_box_takes_files_only_while_it_shows(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let [note] = files_to_attach("reaction-hidden", ["note.txt"]);
    let attach = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        root.update(cx, |root, cx| root.pick_attachments(cx));
        let asked = cx.did_prompt_for_paths();
        if asked {
            cx.simulate_path_prompt_response(|_| None);
        }
        drop_and_paste(&root, cx, &note);
        (at(cx, "composer-column").is_some(), asked)
    };
    root.update(cx, |root, cx| root.open_reaction_runs(cx));
    assert_eq!(attach(cx), (false, false), "the records");
    root.update(cx, |root, cx| root.open_reaction("m1", "a1", cx));
    redraw(&root, cx);
    assert!(attached(&root, cx).is_empty());

    cx.simulate_resize(size(gpui::px(600.), gpui::px(900.)));
    redraw(&root, cx);
    let back = at(cx, "reactions-back").expect("back to the list");
    cx.simulate_click(back.center(), Modifiers::none());
    assert_eq!(attach(cx), (false, false), "the list alone");
    root.update(cx, |root, cx| root.open_reaction("m1", "a1", cx));
    redraw(&root, cx);
    assert!(attached(&root, cx).is_empty());

    // Just made: its session is listed before it is, and the screen still says that it is being prepared.
    root.update(cx, |root, cx| {
        let session = json!({"sessionId": "c9", "cwd": "/repo", "status": "idle", "managed": true});
        (live(root).machines.list[0].sessions).push(serde_json::from_value(session).unwrap());
        root.reactions.chats.insert(super::key("m1", "a9"), "c9".into());
        root.open_reaction("m1", "a9", cx);
    });
    assert_eq!(attach(cx), (false, false), "being prepared");
    assert_eq!(open_session(&root, cx).as_deref(), Some("c9"));
    assert!(attached(&root, cx).is_empty());
    root.update(cx, |root, _| {
        let made = json!({"id": "a9", "name": "new", "draft": true, "enabled": false, "chatSessionId": "c9"});
        let automations = live(root).machines.list[0].automations.as_mut().unwrap();
        automations.push(serde_json::from_value(made).unwrap());
    });
    assert_eq!(attach(cx), (true, true), "once it shows");
    assert_eq!(attached(&root, cx), ["note.txt", "image.png"]);
    std::fs::remove_dir_all(note.parent().unwrap()).ok();
}

// The parent's 「`automation.chat` の失敗に「もう一度」を出す」 (gasho-web's `Conversation`): a conversation that could not
// be had says so in its place, with why and 「もう一度」, which asks for it again; the heading does not tell it.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_conversation_that_could_not_be_had_says_why_in_its_place_with_a_retry(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| connect(root, "automation.chat", cx));
    root.update(cx, |root, cx| {
        live(root).machines.list[0].automations.as_mut().unwrap()[0].chat_session_id = None;
        root.sync_reactions(cx);
    });
    let wire = sent().expect("automation.chat");
    assert_eq!((&wire["machine"], &wire["id"]), (&json!("m1"), &json!("a1")));
    redraw(&root, cx);
    assert!(at(cx, "reaction-chat-failed").is_none(), "while it is asked for");

    answer(&root, cx, &wire, json!({"ok": false, "error": "会話を作れません"}));
    assert!(at(cx, "reaction-chat-failed").is_some());
    assert!(at(cx, "reaction-chat-error").is_some());
    assert!(at(cx, "reaction-error").is_none(), "not under the heading");
    root.update(cx, |root, _| {
        assert_eq!(
            root.reactions.chat_failed.get("m1/a1").map(String::as_str),
            Some("会話を作れません")
        )
    });
    let retry = at(cx, "reaction-chat-retry").expect("「もう一度」");
    assert_eq!(f32::from(retry.size.height), 36., "`BUTTON_PRIMARY`, `h-9`");
    cx.simulate_click(retry.center(), Modifiers::none());
    let wire = sent().expect("asked for again");
    assert_eq!(&wire["id"], &json!("a1"));
    redraw(&root, cx);
    assert!(at(cx, "reaction-chat-failed").is_none(), "asked for again");

    // Failed with no word of why: gasho-web's 「会話を用意できませんでした。」 under the same line.
    answer(&root, cx, &wire, json!({"ok": false}));
    root.update(cx, |root, _| {
        assert_eq!(
            root.reactions.chat_failed.get("m1/a1").map(String::as_str),
            Some("会話を用意できませんでした。")
        )
    });
}

// The parent's 「Reaction 自身の `a.error` を見出しの下に出す」 (gasho-web's `error || a.error`): what gasho-daemon tells
// failed of it, under its heading, with a line under it.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_reaction_s_own_error_shows_under_its_heading(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    assert!(at(cx, "reaction-error").is_none());
    root.update(cx, |root, _| {
        live(root).machines.list[0].automations.as_mut().unwrap()[0].error = Some("GitHub を読めません".into())
    });
    redraw(&root, cx);
    let heading = at(cx, "reaction-chat-heading").expect("its heading");
    let error = at(cx, "reaction-error").expect("its error");
    assert_eq!(error.top(), heading.bottom());
    // `border-b py-1.5 text-xs`: a line of 16px between 6px above and below, and the line under it.
    assert_eq!(f32::from(error.size.height), 29.);
    let conversation = at(cx, "reaction-conversation").expect("its conversation");
    assert_eq!(conversation.top(), error.bottom());
}

// The parent's 「実行中（runningNow）は ▷ を押せなくしてスピナーにする」 (gasho-web's `runningNow` and `busy === "run"`):
// ▷ shows for one that is not a draft; while a post of it works, it cannot be pressed; while what it asked waits for
// its answer, it spins.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_run_button_cannot_be_pressed_while_a_post_works_and_spins_while_asked(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| live(root).reaction_records.told("m1", run("p1", T, None)));
    redraw(&root, cx);
    let play = at(cx, "reaction-run").expect("▷ of one not a draft");
    cx.simulate_click(play.center(), Modifiers::none());
    root.update(cx, |root, _| {
        assert_eq!(root.reactions.error("m1/a1"), None, "not pressed: nothing was sent")
    });

    root.update(cx, |root, _| {
        live(root)
            .reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")))
    });
    redraw(&root, cx);
    cx.simulate_click(play.center(), Modifiers::none());
    root.update(cx, |root, _| {
        assert!(
            root.reactions.error("m1/a1").is_some(),
            "pressed: with no gasho-hub, why it was not sent"
        )
    });

    root.update(cx, |root, _| {
        root.reactions.errors.clear();
        root.reactions
            .waiting
            .insert("q1".into(), super::Ask::Run { key: "m1/a1".into() });
    });
    redraw(&root, cx);
    assert!(at(cx, "reaction-run-spinner").is_some());

    root.update(cx, |root, cx| root.open_reaction("m1", "a2", cx));
    redraw(&root, cx);
    assert!(at(cx, "reaction-run").is_none(), "a draft has none");
}

// The parent's 「空の会話の案内を作りかけと定義済みで分ける」 (gasho-web's `empty`).
#[test]
fn an_empty_conversation_says_what_to_write_of_a_draft_and_what_can_be_changed_of_one_defined() {
    let reaction = |draft: bool| -> gasho_gpui::automation::Automation {
        serde_json::from_value(json!({"id": "a", "name": "n", "enabled": false, "draft": draft})).unwrap()
    };
    assert_eq!(
        super::screen::intro_text(&reaction(true)),
        "この会話で、いつ何をするかを決めます。たとえば「PR にレビューが付いたら、その worktree で指摘を直して」と書いてください。"
    );
    assert_eq!(
        super::screen::intro_text(&reaction(false)),
        "この会話で、出来事・条件・送る文を変えたり、止めたりできます。動いた結果は、ここに投稿されます。"
    );
}

// The parent's 「狭い窓で 0 件の案内を出す」 (gasho-web's `md:hidden` line): a narrow window has no column on the right to
// say there is no Reaction yet, so its list says so; a wide one says it on the right.
#[cfg(feature = "canary")]
#[gpui::test]
fn on_a_narrow_window_the_list_says_there_is_no_reaction_yet(app: &mut TestAppContext) {
    let (root, cx) = window(app, 600., true, Route::Automations);
    assert!(at(cx, "reactions-list-none").is_none(), "there are some");
    root.update(cx, |root, cx| {
        live(root).machines.list[0].automations = Some(Vec::new());
        root.sync_reactions(cx);
    });
    redraw(&root, cx);
    assert!(at(cx, "reaction-list").is_some());
    assert!(at(cx, "reactions-list-none").is_some());
    root.update(cx, |root, _| live(root).machines.received = false);
    redraw(&root, cx);
    assert!(at(cx, "reactions-list-none").is_none(), "not read yet");
    root.update(cx, |root, _| live(root).machines.received = true);
    cx.simulate_resize(size(gpui::px(1280.), gpui::px(900.)));
    redraw(&root, cx);
    assert!(at(cx, "reactions-list-none").is_none());
    assert!(at(cx, "reactions-none-yet").is_some());
}

// The parent's 「Reactions がオフのときの自動処理の画面で、作りかけもカードで出す」 (gasho-web's `AutomationCard`): a draft
// has its card, whose switch cannot be pressed; one not a draft has its card even with no folder or text to send yet.
#[cfg(not(feature = "canary"))]
#[gpui::test]
fn in_gasho_the_automations_screen_shows_a_draft_s_card_with_a_switch_that_cannot_be_pressed(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    assert!(at(cx, "automation-card-m1-a1").is_some());
    assert!(at(cx, "automation-card-m1-a2").is_some(), "the draft's");
    let errors = |root: &Entity<Root>, cx: &mut VisualTestContext, id: &str| {
        root.read_with(cx, |root, cx| {
            root.automations.read(cx).page.error("m1", id).map(str::to_owned)
        })
    };
    let draft = at(cx, "automation-switch-m1-a2").expect("the draft's switch");
    cx.simulate_click(draft.center(), Modifiers::none());
    assert_eq!(errors(&root, cx, "a2"), None, "not pressed: nothing was sent");
    let defined = at(cx, "automation-switch-m1-a1").expect("its switch");
    cx.simulate_click(defined.center(), Modifiers::none());
    assert!(
        errors(&root, cx, "a1").is_some(),
        "pressed: with no gasho-hub, why it was not sent"
    );
}

/// The palette's 「ページ」, as it lists them with nothing typed.
fn palette_pages(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<(String, &'static str)> {
    root.read_with(cx, |root, cx| {
        root.palette_rows(cx, |entries, rows| {
            (rows.iter().map(|i| &entries[*i]))
                .filter(|e| e.item.group == "ページ")
                .map(|e| (e.item.label.clone(), e.icon))
                .collect()
        })
    })
}

/// Picks the palette's row of `label`.
fn pick_in_palette(root: &Entity<Root>, cx: &mut VisualTestContext, label: &str) {
    root.update_in(cx, |root, window, cx| {
        let row = root
            .palette_rows(cx, |entries, rows| {
                rows.iter().position(|i| entries[*i].item.label == label)
            })
            .expect("listed");
        root.overlay.as_mut(cx).open_palette();
        root.run_palette_row(row, window, cx);
    });
    redraw(root, cx);
}

// The parent's 「コマンドパレットに「Reactions」と、狭い窓のときの「アカウント」を載せる」 (gasho-web's `paletteItems`):
// 「Reactions」 after the sidebar's pages while they show, before 「設定」, opening the one opened last; on a narrow
// window, 「アカウント」 after 「設定」, as its sidebar has it.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_palette_has_the_reactions_and_on_a_narrow_window_the_accounts(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
    let labels = |pages: Vec<(String, &'static str)>| pages.into_iter().map(|(label, _)| label).collect::<Vec<_>>();
    let pages = palette_pages(&root, cx);
    assert_eq!(
        labels(pages.clone()),
        ["ホーム", "端末", "プラグイン", "Reactions", "設定"]
    );
    assert!(pages.contains(&("Reactions".into(), "smile")));
    root.update(cx, |root, _| root.reactions.pane = Pane::Runs);
    pick_in_palette(&root, cx, "Reactions");
    root.update(cx, |root, _| {
        assert_eq!(live(root).route, Route::Automations);
        assert_eq!(root.reactions.pane, Pane::Latest);
    });

    cx.simulate_resize(size(gpui::px(600.), gpui::px(900.)));
    redraw(&root, cx);
    let pages = palette_pages(&root, cx);
    assert_eq!(
        labels(pages.clone()),
        ["ホーム", "端末", "プラグイン", "Reactions", "設定", "アカウント"]
    );
    assert!(pages.contains(&("アカウント".into(), "circle-user-round")));
    pick_in_palette(&root, cx, "アカウント");
    root.update(cx, |root, _| assert_eq!(live(root).route, Route::Accounts));
}

/// The page shown, among those of the conversation open.
fn page_shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.update(cx, |root, _| {
        let live = live(root);
        let total = live.pages().expect("its pages").turns.len();
        live.detail.as_ref().expect("open").paging.current(total)
    })
}

// The parent's 「`post:` のページの確認リンクの添字を Web と同じにする」 (gasho-web's `numberOf` and `onGo`): what a turn
// asked is answered by the next turn, past a post between them; that one's page links back to it.
#[cfg(feature = "canary")]
#[gpui::test]
fn what_a_turn_asked_links_to_the_next_turn_past_a_post_between_them(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        let mut asked = turn(0, T - HOUR);
        asked.title = Some(serde_json::from_value(json!({"text": "どちらにしますか", "state": "ask"})).unwrap());
        // Their entries read: the page of what asked has its card.
        let mut transcript = live.detail.as_mut().expect("the conversation is open").transcript_mut();
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(json!(
            (0..6)
                .map(|i| json!({"uuid": format!("u{i}"), "role": "user", "blocks": []}))
                .collect::<Vec<_>>()
        ))
        .unwrap();
        transcript.turns = Some(vec![asked, turn(4, T + HOUR)]);
        live.reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")));
    });
    root.update(cx, |root, cx| root.go_page(0, cx));
    redraw(&root, cx);
    let answer = at(cx, "page-answer").expect("the link to its answer");
    cx.simulate_click(answer.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(page_shown(&root, cx), 2, "the turn after the post");
    let asked = at(cx, "page-asked").expect("the link back to what it answers");
    cx.simulate_click(asked.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(page_shown(&root, cx), 0);
}

// The parent's 「`post:` のページのページ数を Web と同じにする」 (gasho-web's `liveTurnPage`): the message box tells the
// number of the page of the latest turn, not the number of the pages, while a post comes after it; on that turn's own
// page, no number.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_message_box_tells_the_page_of_the_latest_turn_past_the_posts_after_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        live.detail
            .as_mut()
            .expect("the conversation is open")
            .transcript_mut()
            .turns = Some(vec![turn(0, T - 2. * HOUR), turn(4, T - HOUR)]);
        live.reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")));
        let c1 = live.machines.list[0]
            .sessions
            .iter_mut()
            .find(|s| s.session_id == "c1")
            .unwrap();
        c1.status = gasho_gpui::state::SessionStatus::Busy;
    });
    root.update(cx, |root, cx| root.go_page(0, cx));
    root.update(cx, |root, _| {
        let live = live(root);
        assert_eq!(live.prompt_placeholder().as_ref(), "送ると 2 件目の作業に届きます");
        assert_eq!(live.composer_pages().unwrap().prefix, Some(2));
    });
    root.update(cx, |root, cx| root.go_page(1, cx));
    root.update(cx, |root, _| {
        assert_eq!(live(root).composer_pages().unwrap().prefix, None, "its own page")
    });
    root.update(cx, |root, cx| root.go_page(2, cx));
    root.update(cx, |root, _| {
        let live = live(root);
        assert_eq!(live.composer_pages().unwrap().prefix, Some(2), "the post after it");
        assert_eq!(
            live.prompt_placeholder().as_ref(),
            "割り込んで指示する",
            "on the latest page"
        );
    });
}

// gasho-web's Reaction conversation has the session screen's `Composer`, with its "＋" menu: 「メッセージを予約」 and
// 「アカウントを切り替え」 are chosen from it as on the session screen.
#[cfg(feature = "canary")]
#[gpui::test]
fn the_message_box_of_a_reaction_has_the_plus_menu_of_the_session_screen(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, _| {
        let live = live(root);
        let mut machine = live.machines.list[0].clone();
        machine.can_schedule_messages = true;
        machine.can_switch_account = true;
        machine.can_pick_account = true;
        machine.accounts = serde_json::from_value(json!({"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "work", "status": "available", "default": false}
        ]}}))
        .unwrap();
        live.machines.list = vec![machine].into();
    });
    let click = |cx: &mut VisualTestContext, selector: &str| {
        redraw(&root, cx);
        let on = at(cx, selector).unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(on.center(), Modifiers::none());
        redraw(&root, cx);
    };
    redraw(&root, cx);
    assert!(at(cx, "attach-files").is_none(), "＋ is in its place");
    click(cx, "plus-menu-button");
    click(cx, "plus-schedule");
    root.update(cx, |root, cx| {
        assert!(matches!(live(root).dialog(cx), Some(Dialog::Schedule(_))));
        live(root).drop_dialog(cx);
    });
    click(cx, "plus-menu-button");
    click(cx, "plus-switch-account");
    root.update(cx, |root, cx| {
        assert!(matches!(live(root).dialog(cx), Some(Dialog::SwitchAccount(d)) if d.session_id == "c1"));
    });
}

/// The session r1 a post of ci-fix is at work in, as its working server lists it, with `background` running.
fn at_work_in_r1(live: &mut Live, background: serde_json::Value) {
    let session =
        json!({"sessionId": "r1", "cwd": "/repo", "status": "busy", "managed": true, "background": background});
    live.machines.list[0]
        .sessions
        .push(serde_json::from_value(session).unwrap());
    live.detail
        .as_mut()
        .expect("the conversation is open")
        .transcript_mut()
        .turns = Some(vec![turn(0, T - HOUR)]);
    live.reaction_records.told("m1", run("p1", T, None));
}

/// The entries `from..to` of r1: the first the person's, the others Claude's, the second with a call of Bash.
fn r1_entries(from: u64, to: u64) -> Vec<serde_json::Value> {
    (from..to)
        .map(|i| match i {
            0 => json!({"uuid": "e0", "ts": iso_time(T), "role": "user", "blocks": [{"type": "text", "text": "CI を直して"}]}),
            1 => json!({"uuid": "e1", "ts": iso_time(T + 1_000.), "role": "assistant", "blocks": [
                {"type": "text", "text": "ログを読みます。"},
                {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"gh run view\"}"}
            ]}),
            i => json!({"uuid": format!("e{i}"), "ts": iso_time(T + i as f64 * 1_000.), "role": "assistant",
                "blocks": [{"type": "text", "text": format!("{i} 件目")}]}),
        })
        .collect()
}

/// The records, with two posts of ci-fix: p1, and p2 two hours after it. Its conversation c1 was not read yet, and a
/// gasho-hub is there to ask for it.
#[cfg(feature = "canary")]
fn records_with_two_posts(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, cx| {
        let _ = connect_to(root, vec![], cx);
        let records = &mut live(root).reaction_records;
        records.told("m1", run("p1", T, Some("CI を直しました。")));
        records.told("m1", run("p2", T + 2. * HOUR, Some("もう一度直しました。")));
        records.machines.get_mut("m1").expect("told").read = true;
        root.open_reaction_runs(cx);
    });
    redraw(&root, cx);
    (root, cx)
}

/// c1's turns come: one before p1, and one between the two posts.
#[cfg(feature = "canary")]
fn c1_turns_come(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let turn = |index: u64, at: f64| {
        json!({"index": index, "uuid": format!("u{index}"), "ts": iso_time(at),
            "prompt": "指示"})
    };
    let page = json!({"type": "transcript.page", "machine": "m1", "sessionId": "c1", "start": 0, "total": 0,
        "entries": [], "turns": [turn(0, T - HOUR), turn(4, T + HOUR)]});
    root.update(cx, |root, cx| {
        assert!(
            root.detail_ref().is_some_and(|d| d.awaited().is_some()),
            "c1 is asked for"
        );
        root.ws_event(hub_event(page), cx);
    });
    redraw(root, cx);
}

/// The run whose post is the page shown, with how many pages there are.
#[cfg(feature = "canary")]
fn post_shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Option<String>, usize) {
    root.update(cx, |root, _| {
        let live = live(root);
        let pages = live.pages().expect("its pages");
        let count = pages.turns.len();
        let at = live
            .detail
            .as_ref()
            .expect("a conversation is open")
            .paging
            .current(count);
        (pages.post(at).map(|run| run.id.clone()), count)
    })
}

// 4rtofl/Gasho.Epic#1234 (6-13), as gasho-web's `focusPost`: 「出来事」 of the records opens the page of its post, also
// where the conversation's turns come after it opens, among which the post has another place.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_record_s_event_opens_its_post_once_the_turns_are_read(app: &mut TestAppContext) {
    let (root, cx) = records_with_two_posts(app);
    root.update(cx, |root, cx| root.open_reaction_post("m1", "a1", "p1", cx));
    redraw(&root, cx);
    c1_turns_come(&root, cx);
    assert_eq!(post_shown(&root, cx), (Some("p1".to_owned()), 4));

    // Shown once: the pages are the user's to turn from there, whatever comes.
    root.update(cx, |root, cx| {
        root.go_page(3, cx);
        root.sync_reactions(cx);
    });
    redraw(&root, cx);
    assert_eq!(post_shown(&root, cx), (Some("p2".to_owned()), 4));
}

// 4rtofl/Gasho.Epic#1234 (6-13): gone to another page or conversation before the turns come, the user is not taken back
// to the post: the conversation shows its latest page, as it opens.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_record_s_event_takes_no_one_back_who_went_elsewhere_before_the_turns_came(app: &mut TestAppContext) {
    type Away = fn(&mut Root, &mut gpui::Context<Root>);
    let ways: [(&str, Away); 5] = [
        ("another page", |root, cx| {
            root.go_page(0, cx);
            root.go_page(1, cx);
        }),
        ("another Reaction", |root, cx| {
            root.open_reaction("m1", "a2", cx);
            root.open_reaction("m1", "a1", cx);
        }),
        ("the records", |root, cx| {
            root.open_reaction_runs(cx);
            root.open_reaction("m1", "a1", cx);
        }),
        ("the home", |root, cx| {
            root.go(Route::Home, cx);
            root.open_reactions(cx);
        }),
        ("another session", |root, cx| {
            root.open_session("m1", "s1", cx);
            root.open_reactions(cx);
        }),
    ];
    let (root, cx) = records_with_two_posts(app);
    for (way, away) in ways {
        root.update(cx, |root, cx| {
            root.open_reaction_runs(cx);
            // Not read in the way before: its turns are to come again.
            live(root).hidden = Default::default();
            root.open_reaction_post("m1", "a1", "p1", cx);
        });
        redraw(&root, cx);
        root.update(cx, away);
        redraw(&root, cx);
        c1_turns_come(&root, cx);
        assert_eq!(post_shown(&root, cx), (Some("p2".to_owned()), 4), "{way}");
    }
}

// 4rtofl/Gasho.Epic#1234 (6-13): nor is one who went back to the list of a narrow window, once it is wide again and
// opens the conversation by itself.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_record_s_event_is_forgotten_once_back_at_the_list_of_a_narrow_window(app: &mut TestAppContext) {
    let (root, cx) = records_with_two_posts(app);
    cx.simulate_resize(size(gpui::px(600.), gpui::px(900.)));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.open_reaction_post("m1", "a1", "p1", cx));
    redraw(&root, cx);
    let back = at(cx, "reactions-back").expect("the arrow back");
    cx.simulate_click(back.center(), Modifiers::none());
    redraw(&root, cx);
    assert!(at(cx, "reaction-chat").is_none(), "the list alone");
    cx.simulate_resize(size(gpui::px(1280.), gpui::px(900.)));
    redraw(&root, cx);
    c1_turns_come(&root, cx);
    assert_eq!(post_shown(&root, cx), (Some("p2".to_owned()), 4));
}

/// `transcript.page` of r1, with the entries `start..end` of `total`, and the turns when it is the latest page.
fn r1_page_json(start: u64, end: u64, total: u64, turns: Option<serde_json::Value>) -> serde_json::Value {
    let mut page = json!({"type": "transcript.page", "machine": "m1", "sessionId": "r1", "start": start, "total": total,
        "entries": r1_entries(start, end)});
    if let Some(turns) = turns {
        page["turns"] = turns;
    }
    page
}

fn r1_page(start: u64, end: u64, total: u64, turns: Option<serde_json::Value>) -> gasho_gpui::state::HubToClient {
    serde_json::from_value(r1_page_json(start, end, total, turns)).unwrap()
}

// The parent's 「作業中の投稿にライブの思考・活動を出す」 (gasho-web's `RunWorking`): the session a post is at work in is
// watched and read with the conversation open, apart from it; until it is read, the post says so; then it shows what the
// session does now as the latest page of a session does, and goes on with what comes of it. Once the post is done, its
// session is no longer watched nor kept.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_post_at_work_shows_what_its_session_does_as_it_goes(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| {
        connect_to(root, vec!["transcript.watch", "transcript.get"], cx)
    });
    root.update(cx, |root, _| {
        let live = live(root);
        at_work_in_r1(live, json!([]));
        live.sync_watch();
    });
    // Watched before it is read, so that nothing recorded in between is missed.
    let watch = sent().expect("told what is shown");
    assert_eq!(
        watch["sessions"],
        json!([{"machine": "m1", "sessionId": "c1"}, {"machine": "m1", "sessionId": "r1"}]),
        "the conversation open, and the session of the post"
    );
    let get = sent().expect("its conversation is asked for");
    assert_eq!(
        get,
        json!({"type": "transcript.get", "machine": "m1", "sessionId": "r1", "limit": 50, "turns": true})
    );

    root.update(cx, |root, cx| root.go_page(1, cx));
    redraw(&root, cx);
    assert!(at(cx, "post-page").is_some());
    assert!(
        at(cx, "post-reading").is_some(),
        "読み込み中… until its conversation is read"
    );
    assert!(at(cx, "working-turn").is_none());

    let turns = json!([{"index": 0, "uuid": "e0", "ts": iso_time(T), "prompt": "CI を直して"}]);
    root.update(cx, |root, cx| {
        root.ws_event(hub_event(r1_page_json(0, 2, 2, Some(turns))), cx)
    });
    redraw(&root, cx);
    assert!(at(cx, "post-reading").is_none());
    let card = at(cx, "post-at-work").expect("the card of its latest page");
    let working = at(cx, "working-turn").expect("what it does now");
    assert!(card.contains(&working.center()));
    root.update(cx, |root, _| {
        let live = live(root);
        let open = live.detail.as_ref().expect("the conversation is open").transcript();
        assert_eq!(
            (open.session_id.as_str(), open.entries.len()),
            ("c1", 0),
            "the conversation open is left alone"
        );
    });

    let append = json!({"type": "transcript.append", "machine": "m1", "sessionId": "r1", "entries": r1_entries(2, 4)});
    root.update(cx, |root, cx| root.ws_event(hub_event(append), cx));
    root.update(cx, |root, _| {
        let kept = live(root).at_work.transcript("m1", "r1").map(|t| t.entries.len());
        assert_eq!(kept, Some(4), "what came of it");
    });

    root.update(cx, |root, _| {
        let live = live(root);
        live.reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")));
        live.sync_watch();
        assert!(live.at_work.transcript("m1", "r1").is_none(), "no longer kept");
    });
    let watch = sent().expect("told again");
    assert_eq!(watch["sessions"], json!([{"machine": "m1", "sessionId": "c1"}]));
}

// gasho-web's `turnEntries` and `loadTranscript(…, from)`: a post's session is read from its latest page with its turns,
// and then before it, from where its latest turn began, as far as that page did not reach. What is of another session is
// left to the conversation open; a new connection reads them again, and one no longer at work is no longer kept.
#[test]
fn a_post_s_session_is_read_on_from_where_its_latest_turn_began() {
    let mut at_work = super::at_work::AtWork::default();
    let shown = [("m1".to_owned(), "r1".to_owned())];
    let asked = |messages: Vec<gasho_gpui::state::ClientToHub>| -> Vec<serde_json::Value> {
        messages.into_iter().map(|m| serde_json::to_value(m).unwrap()).collect()
    };
    let latest = json!({"type": "transcript.get", "machine": "m1", "sessionId": "r1", "limit": 50, "turns": true});
    assert_eq!(asked(at_work.keep(&shown)), vec![latest.clone()]);
    assert!(at_work.keep(&shown).is_empty(), "not asked again while it comes");

    let turns = json!([{"index": 4, "uuid": "e4", "ts": iso_time(T), "prompt": "CI を直して"}]);
    assert!(at_work.take(r1_page(10, 12, 12, Some(turns))));
    assert_eq!(
        asked(at_work.keep(&shown)),
        [json!({"type": "transcript.get", "machine": "m1", "sessionId": "r1", "before": 10, "limit": 6})]
    );
    assert!(at_work.keep(&shown).is_empty(), "not asked again while it comes");
    assert!(at_work.take(r1_page(4, 10, 12, None)));
    assert!(at_work.keep(&shown).is_empty(), "its latest turn is read whole");
    assert_eq!(
        at_work.transcript("m1", "r1").map(|t| (t.start, t.entries.len())),
        Some((4, 8))
    );

    let other: gasho_gpui::state::HubToClient = serde_json::from_value(json!({"type": "transcript.append",
        "machine": "m1", "sessionId": "c1", "entries": r1_entries(0, 1)}))
    .unwrap();
    assert!(!at_work.takes(&other), "the conversation open's");

    at_work.forget();
    assert_eq!(asked(at_work.keep(&shown)), [latest], "read again on a new connection");
    at_work.keep(&[]);
    assert!(at_work.transcript("m1", "r1").is_none(), "no longer at work");
}

// The card's 「止める」 stops the work the post's session runs in the background, and not the conversation open's.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_post_at_work_stops_the_work_its_own_session_runs_in_the_background(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| connect_to(root, vec!["session.stopTask"], cx));
    root.update(cx, |root, cx| {
        let live = live(root);
        at_work_in_r1(
            live,
            json!([{"id": "b1", "kind": "shell", "title": "npm test", "command": "npm test"}]),
        );
        live.sync_watch();
        let turns = json!([{"index": 0, "uuid": "e0", "ts": iso_time(T), "prompt": "CI を直して"}]);
        root.ws_event(hub_event(r1_page_json(0, 2, 2, Some(turns))), cx);
        root.go_page(1, cx);
    });
    redraw(&root, cx);
    let stop = at(cx, "background-list-stop").expect("its work in the background, with 止める");
    cx.simulate_click(stop.center(), Modifiers::none());
    let wire = sent().expect("session.stopTask");
    assert_eq!(
        (&wire["machine"], &wire["sessionId"], &wire["taskId"]),
        (&json!("m1"), &json!("r1"), &json!("b1"))
    );
}

// A Reaction's conversation is drawn before its message box, which keeps the mouse from it, and not after, as the
// session screen's (4rtofl/Gasho.Epic#1541): what lies under the box is not pressed, and in sight it is.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_link_of_a_reaction_s_conversation_is_opened_in_sight_and_not_under_the_message_box(app: &mut TestAppContext) {
    use gpui::{ScrollDelta, ScrollEvent, point, px};

    let (root, cx) = window(app, 1280., true, Route::Automations);
    let said = |uuid: &str, role: &str, text: &str| json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]});
    let reply = "一つの段落。\n\n".repeat(60) + "[手順の頁](https://a.example/steps)";
    root.update(cx, |root, _| {
        let detail = live(root).detail.as_mut().expect("the conversation is open");
        // Its turns asked for, and none told: the conversation shown whole.
        detail.set_idle();
        detail.transcript_mut().loaded = true;
        detail.transcript_mut().asked_turns = true;
        detail.transcript_mut().entries = serde_json::from_value(json!([
            said("u0", "user", "調べて"),
            said("a0", "assistant", &reply),
            said("u1", "user", "続けて"),
            said("a1", "assistant", "終わりました。"),
        ]))
        .unwrap();
    });
    redraw(&root, cx);
    redraw(&root, cx);
    let message_box = at(cx, "message-box").expect("the message box");
    let link = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            let picks = &root.detail_ref().expect("the conversation is open").text_picks;
            picks.place_in("手順の頁", "手順".len()).expect("the link is drawn")
        })
    };
    // Scrolled with the wheel until the link is `y` down the window, then pressed there.
    let press = |cx: &mut VisualTestContext, y: Pixels| {
        let from = link(cx);
        cx.simulate_event(ScrollEvent {
            position: message_box.origin + point(px(10.), px(-200.)),
            delta: ScrollDelta::Pixels(point(px(0.), y - from.y)),
            ..Default::default()
        });
        redraw(&root, cx);
        redraw(&root, cx);
        let to = link(cx);
        assert!((to.y - y).abs() <= px(1.), "at {to:?} from {from:?}, not {y:?} down");
        cx.simulate_mouse_move(to, None, Modifiers::none());
        cx.simulate_click(to, Modifiers::none());
        cx.run_until_parked();
        cx.opened_url()
    };
    assert_eq!(press(cx, message_box.top() + px(24.)), None, "under the box");
    assert_eq!(
        press(cx, message_box.top() - px(80.)).as_deref(),
        Some("https://a.example/steps")
    );
}

// 4rtofl/Gasho.Epic#1916: at the usual width, Windows drags the window by what is empty at the screen's top: around
// 「新しい Reaction」 and beside the title of what is open, and not by what is pressed there.
#[cfg(feature = "canary")]
#[gpui::test]
fn on_windows_the_window_is_dragged_by_what_is_empty_at_the_screen_s_top(app: &mut TestAppContext) {
    window_controls::show_for_test(true);
    let (root, cx) = window(app, 1400., true, Route::Automations);
    let new = at(cx, "reaction-new").expect("the list is drawn");
    assert!(!told::at(cx, new.center()), "it is pressed");
    assert!(told::at(cx, point(new.center().x, px(4.))), "over it");
    let toggle = at(cx, "reaction-switch").expect("the conversation's heading is drawn");
    assert!(!told::at(cx, toggle.center()), "it is pressed");
    let beside = point(toggle.left() - px(40.), toggle.center().y);
    assert!(told::at(cx, beside), "between the name and the buttons");
    let left = new.left() - px(8.);
    told::sweep(cx, left, px(1400.));

    root.update(cx, |root, cx| root.open_reaction_runs(cx));
    redraw(&root, cx);
    assert!(told::at(cx, beside), "the records");
    told::sweep(cx, left, px(1400.));
}
