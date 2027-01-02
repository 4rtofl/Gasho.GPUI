// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window as on an iPhone (4rtofl/Gasho.GPUI#829): 402 by 874, its top 62 and its foot 34 out of what is seen, and
//! more of its foot once the keyboard is up.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::config::Config;
use gasho_gpui::state::{MachineMemory, SessionStatus};
use gasho_gpui::worktree;
use gpui::{
    Autocapitalize, Bounds, ClipboardItem, Context, Entity, EntityInputHandler, FocusHandle, Focusable, Modifiers,
    Pixels, Point, Render, ScrollHandle, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext, Window,
    div, point, prelude::*, px, size,
};
use serde_json::{Value, json};

use super::super::anchored_list::{AnchoredList, Side};
use super::super::anim::hover_seen;
use super::super::auth::{asks_server, code_input, server_field};
use super::super::dialogs::Menu;
use super::super::input::{InputEvent, TextInput};
use super::super::parts::{run_until, window_for_test};
use super::super::plus_menu::PlusItem;
use super::super::select::{OnPick, SelectOption, select};
use super::super::settings::{Category, SettingsField};
use super::super::test_hub::{Reply, Server, temp_dir};
use super::super::tests::root_for_test;
use super::super::{
    FOLDER_NAME, LaunchPlacement, Launcher, NAME, Popover, Root, Route, Screen, SidePanel, Tool, URL, WORKTREE_NAME,
};
use super::device::by_touch;
use super::{asked_for_test, set_for_test};

mod back_tests;
mod chart_tests;
mod field_tests;
mod list_tests;
mod notification_tests;
mod peek_tests;
mod session_tests;

const WIDTH: f32 = 402.;
const HEIGHT: f32 = 874.;
/// What the status bar takes, and the home indicator.
const TOP: f32 = 62.;
const FOOT: f32 = 34.;
/// Where the keyboard starts.
const KEYBOARD: f32 = 538.;

/// The window on s1 of m1, whose worktree /r1 runs s1 and s2, and /r2 s3; `touch`: used by touch. `turns` instructions
/// were sent in s1.
fn window(app: &mut TestAppContext, touch: bool, turns: usize) -> (Entity<Root>, &mut VisualTestContext) {
    let said = |i: usize| json!({"uuid": format!("e{i}"), "role": "user", "blocks": [{"type": "text", "text": format!("{i} 番目の指示")}]});
    window_saying(app, touch, (0..turns).map(said).collect())
}

/// The same, with `entries` as its conversation.
fn window_saying(app: &mut TestAppContext, touch: bool, entries: Vec<Value>) -> (Entity<Root>, &mut VisualTestContext) {
    set_for_test(touch);
    let session = |id: &str, path: &str, last: f64| {
        json!({
            "sessionId": id, "managed": true, "cwd": path, "status": "idle", "lastActivityAt": last, "startedAt": last,
            "worktree": {"path": path, "repo": path, "branch": id},
            "github": {"owner": "o", "name": path.trim_start_matches('/')},
        })
    };
    let machines = json!([{
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "canLaunch": true,
        "agents": {
            "claude": {"status": "available", "canLaunch": true},
            "codex": {"status": "available", "canLaunch": true}
        },
        "sessions": [session("s1", "/r1", 300.), session("s2", "/r1", 250.), session("s3", "/r2", 200.)]
    }]);
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.sidebar_view.as_mut(cx).grouping = worktree::grouping::Grouping::Repo;
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(machines).expect("a machine");
        live.follow_open_session();
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.entries = serde_json::from_value(json!(entries)).expect("entries");
        drop(transcript);
        root
    });
    root.update(cx, |root, cx| root.sync_forms(cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    see(&root, cx, HEIGHT - FOOT);
    (root, cx)
}

/// The window is seen from under the status bar down to `foot`.
fn see(root: &Entity<Root>, cx: &mut VisualTestContext, foot: f32) {
    let window = cx.update(|window, _| window.window_handle());
    let seen = Bounds::from_corners(point(px(0.), px(TOP)), point(px(WIDTH), px(foot)));
    cx.simulate_window_visual_viewport_change(window, seen);
    settle(root, cx);
}

/// Drawn again once what moves has come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }
}

fn laid(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let selector: &'static str = selector.to_owned().leak();
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// That `selector` lies in what is seen of the window, down to `foot`.
#[track_caller]
fn assert_seen(cx: &mut VisualTestContext, selector: &str, foot: f32) {
    let bounds = laid(cx, selector);
    assert!(
        bounds.top() >= px(TOP)
            && bounds.bottom() <= px(foot)
            && bounds.left() >= px(0.)
            && bounds.right() <= px(WIDTH),
        "{selector} at {bounds:?}, seen from {TOP} to {foot}"
    );
}

thread_local! {
    static TOUCHES: Cell<u64> = const { Cell::new(0) };
}

fn send(cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>) {
    if phase == TouchPhase::Started {
        TOUCHES.set(TOUCHES.get() + 1);
    }
    cx.simulate_event(TouchEvent {
        id: TouchId(TOUCHES.get()),
        phase,
        position,
        predicted_position: None,
        force: None,
    });
}

fn tap(cx: &mut VisualTestContext, at: Point<Pixels>) {
    send(cx, TouchPhase::Started, at);
    send(cx, TouchPhase::Ended, at);
}

/// The finger rests at `at` until it is taken for a long press, and is still down.
fn press_long(cx: &mut VisualTestContext, at: Point<Pixels>) {
    send(cx, TouchPhase::Started, at);
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
}

fn input(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    root.read_with(cx, |root, cx| root.message_box(cx))
}

/// Whether the platform has the keyboard up: the field with the focus takes text.
fn keyboard_up(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.focus_handle(cx).is_focused(window) && field.accepts_text_input(window, cx)
        })
    })
}

fn open_session(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => match &live.route {
            Route::Session { session_id, .. } => Some(session_id.clone()),
            _ => None,
        },
        _ => None,
    })
}

fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("the session is open").scroll;
        (scroll.offset().y, scroll.max_offset().y)
    })
}

// 4rtofl/Gasho.GPUI#902's 完了の条件 6.
#[test]
fn gasho_canary_is_used_by_touch_on_android_and_elsewhere_where_the_first_pointer_is_a_finger() {
    let canary = gasho_gpui::trial::TOUCH;
    assert!(by_touch(canary, true, || false), "Android, whatever else is asked");
    assert!(by_touch(canary, false, || true), "an iPhone's page");
    assert!(!by_touch(canary, false, || false), "a computer");
    assert!(!by_touch(false, true, || true), "Gasho has no trial feature");
}

// 完了の条件 1.
#[test]
fn the_bar_the_drawer_the_message_box_and_a_dialog_lie_in_what_is_seen_of_the_window() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let foot = HEIGHT - FOOT;
    for selector in ["top-bar", "composer-column", "send"] {
        assert_seen(cx, selector, foot);
    }
    assert_eq!(laid(cx, "top-bar").top(), px(TOP), "right under the status bar");

    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(&root, cx);
    for selector in ["sidebar-logo", "list-title", "sidebar-list"] {
        assert_seen(cx, selector, foot);
    }
    let drawer = laid(cx, "drawer");
    assert_eq!(
        (drawer.top(), drawer.bottom()),
        (px(0.), px(HEIGHT)),
        "its ground goes on to the window's edges"
    );
    root.update(cx, |root, cx| root.close_drawer(cx));
    settle(&root, cx);

    see(&root, cx, KEYBOARD);
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.open_worktree_name(&worktree::key("m1", "/r1"), window, cx)
        })
    });
    settle(&root, cx);
    // The button that saves is in the row of the one that cancels.
    for selector in ["worktree-name-place", "worktree-name-cancel"] {
        assert_seen(cx, selector, KEYBOARD);
    }
}

// 完了の条件 1 and 9: egpui's drawer follows the pointer from a press in it until it is let go, which a tap tells it
// before it listens.
#[test]
fn the_drawer_stays_in_its_place_as_what_it_holds_is_touched() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(&root, cx);
    let drawer = laid(cx, "drawer");
    assert_eq!(drawer.left(), px(0.));
    let at = laid(cx, "repo-filter").center();
    tap(cx, at);
    settle(&root, cx);
    assert!(cx.debug_bounds("repo-all").is_some(), "the filter's menu is open");
    assert_eq!(laid(cx, "drawer"), drawer);
}

// 完了の条件 2.
#[test]
fn the_message_box_rises_over_the_keyboard_and_goes_back_the_conversation_staying_at_its_end() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 60);
    root.update(cx, |root, _| root.detail_mut().expect("open").scroll_to_bottom());
    settle(&root, cx);
    let before = ["top-bar", "composer-column", "send"].map(|selector| laid(cx, selector));
    let (end, most) = scrolled(&root, cx);
    assert!(
        most > px(400.) && (end + most).abs() < px(1.),
        "at its end: {end} of {most}"
    );

    see(&root, cx, KEYBOARD);
    assert_seen(cx, "composer-column", KEYBOARD);
    assert_seen(cx, "send", KEYBOARD);
    let (at, most) = scrolled(&root, cx);
    assert!((at + most).abs() < px(1.), "still at its end: {at} of {most}");

    see(&root, cx, HEIGHT - FOOT);
    let after = ["top-bar", "composer-column", "send"].map(|selector| laid(cx, selector));
    assert_eq!(after, before);

    // Read further up, it stays where it is read.
    root.update(cx, |root, _| {
        let scroll = &root.detail_ref().expect("open").scroll;
        scroll.set_offset(point(px(0.), px(-200.)));
    });
    settle(&root, cx);
    see(&root, cx, KEYBOARD);
    assert_eq!(scrolled(&root, cx).0, px(-200.));
}

/// A button low in the window, and the list it opened.
struct Opened {
    scroll: ScrollHandle,
}

impl Render for Opened {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let rows = (0..20)
            .map(|_| div().flex_none().w_full().h(px(48.)).into_any_element())
            .collect();
        div().size_full().child(
            div()
                .absolute()
                .left(px(20.))
                .top(px(440.))
                .size(px(36.))
                .child(AnchoredList::new("list", Side::Roomier, 280., &self.scroll, rows)),
        )
    }
}

// 完了の条件 3.
#[test]
fn a_menu_and_a_popover_open_in_what_the_keyboard_leaves_of_the_window() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    see(&root, cx, KEYBOARD);
    for at in [point(px(380.), px(KEYBOARD - 10.)), point(px(380.), px(TOP - 40.))] {
        root.update(cx, |root, cx| {
            root.open_worktree_menu(&worktree::key("m1", "/r1"), at, cx)
        });
        settle(&root, cx);
        assert_seen(cx, "context-menu", KEYBOARD);
    }

    let mut app = TestAppContext::single();
    let (_, cx) = app.add_window_view(|_, _| Opened {
        scroll: ScrollHandle::new(),
    });
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    let window = cx.update(|window, _| window.window_handle());
    let seen = Bounds::from_corners(point(px(0.), px(TOP)), point(px(WIDTH), px(KEYBOARD)));
    cx.simulate_window_visual_viewport_change(window, seen);
    cx.run_until_parked();
    assert_seen(cx, "list", KEYBOARD);
    assert!(
        laid(cx, "list").bottom() <= px(440.),
        "over its button, where the room is"
    );
}

/// What `popover` is found by once drawn, and the one to try after it: one added to [`Popover`] is to be tried too.
fn drawn_as(popover: Popover) -> (&'static str, Option<Popover>) {
    match popover {
        Popover::History => ("history-popover", Some(Popover::Model)),
        Popover::Model => ("model-picker", Some(Popover::Effort)),
        Popover::Effort => ("effort-picker", Some(Popover::Tools)),
        Popover::Tools => ("tools-picker", Some(Popover::EffortSlider)),
        Popover::EffortSlider => ("effort-slider", Some(Popover::SentPrompts)),
        Popover::SentPrompts => ("sent-prompts-menu", Some(Popover::Usage)),
        Popover::Usage => ("usage-details", Some(Popover::Context)),
        Popover::Context => ("usage-details", Some(Popover::Memory)),
        Popover::Memory => ("usage-details", Some(Popover::Repos)),
        Popover::Repos => ("repos-popover", Some(Popover::Plus)),
        Popover::Plus => ("plus-menu", Some(Popover::PanelGroup)),
        Popover::PanelGroup => ("panel-group-menu", Some(Popover::HeaderMore)),
        // In the header as an island alone (4rtofl/Gasho.GPUI#1071).
        Popover::HeaderMore => ("dynamic-island", None),
    }
}

/// A plugin on m1 with `panels` panels in the group g, whose list is the one to open.
fn live_with_a_group(root: &mut Root, panels: usize) {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    let panel = |i: usize| json!({"id": format!("p{i}"), "label": format!("{i} 番目のパネル"), "group": "g"});
    let panels: Vec<Value> = (0..panels).map(panel).collect();
    live.machines.plugins = serde_json::from_value(json!([{
        "id": "kit", "enabled": true, "daemon": {"m1": {"state": "running", "wasm": true}},
        "manifest": {"id": "kit", "name": "kit", "version": "1.0.0", "api": "1.21", "wasm": {
            "api": "2.3", "daemon": "daemon.wasm",
            "contributes": {"sessionPanelGroups": [{"id": "g", "label": "まとまり"}], "sessionPanel": panels}
        }}
    }]))
    .expect("a plugin");
    live.plugin_views.header.group = Some("g".into());
}

/// The window of [`window`], the keyboard up, with `popover` open: as large as it gets, by what opens it as far to the
/// right as it is on an iPhone.
fn with_popover(app: &mut TestAppContext, touch: bool, popover: Popover) -> (Entity<Root>, &mut VisualTestContext) {
    const GB: f64 = 1024. * 1024. * 1024.;
    let limit = |percent: u32| json!({"percent": percent, "resetsAt": 4_102_444_800_000_f64});
    let named = |i: usize| json!({"name": format!("Model {i}"), "percent": i, "resetsAt": 4_102_444_800_000_f64});
    let repo = |i: usize| json!({"path": format!("/r1/{i}"), "branch": "main"});
    let past = |i: usize| json!({"sessionId": format!("c{i}"), "title": format!("{i} 番目の会話"), "cwd": "/r1"});
    let many = |one: &dyn Fn(usize) -> Value| (0..20).map(one).collect::<Vec<_>>();
    let mut session = json!({
        "sessionId": "s1", "managed": true, "cwd": "/r1", "status": "idle", "model": "Opus 5.5", "effort": "high",
        "worktree": {"path": "/r1", "repo": "/r1", "branch": "s1"},
        "context": {"used": 100_000, "size": 200_000, "percent": 50, "at": 0},
    });
    match popover {
        // A chat's, where the others are a session's.
        Popover::EffortSlider => session["profile"] = json!("chat"),
        Popover::Repos => session["repos"] = json!(many(&repo)),
        _ => {}
    }
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "canReadUsage": true,
        "features": ["model", "effort", "ultracode", "fast", "files"],
        "models": [
            {"id": "default", "name": "Sonnet 5.5"}, {"id": "opus", "name": "Opus 5.5"},
            {"id": "sonnet", "name": "Sonnet 5.5"}, {"id": "haiku", "name": "Haiku 4.5"}
        ],
        "sessions": [session],
    });
    let usage = json!({"usage": {
        "at": 0, "available": true, "fiveHour": limit(12), "sevenDay": limit(40), "models": many(&named)[..8],
    }});
    let past = json!(many(&past));

    let (root, cx) = window(app, touch, 60);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        let memory = MachineMemory {
            total: 32. * GB,
            used: 16. * GB,
        };
        live.machines.memory.insert("m1".into(), memory);
        let usage = serde_json::from_value(usage).expect("the usage");
        live.machines.usage.insert("m1".into(), usage);
        let detail = live.detail.as_mut().expect("the session is open");
        detail.history.list = Some(serde_json::from_value(past).expect("past conversations"));
        detail.scroll_to_bottom();
        let item = PlusItem {
            id: "item",
            label: "項目".into(),
            icon: "plus",
            disabled: None,
            run: |_, _, _| {},
        };
        root.plus_for_test = vec![item; 20];
        if matches!(popover, Popover::PanelGroup | Popover::HeaderMore) {
            live_with_a_group(root, 20);
        }
        if popover == Popover::HeaderMore {
            root.set_island_header(true, cx);
        }
        if matches!(popover, Popover::Repos | Popover::PanelGroup) && !root.header_open() {
            root.toggle_header(cx);
        }
    });
    see(&root, cx, KEYBOARD);
    root.update(cx, |root, _| root.popover = Some(popover));
    settle(&root, cx);
    (root, cx)
}

// 完了の条件 3: each of them, whichever is added.
#[test]
fn each_popover_opens_in_what_the_keyboard_leaves_of_the_window() {
    let all = std::iter::successors(Some(Popover::History), |popover| drawn_as(*popover).1);
    let out: Vec<String> = all
        .filter_map(|popover| {
            let mut app = TestAppContext::single();
            let (_, cx) = with_popover(&mut app, true, popover);
            let Some(at) = cx.debug_bounds(drawn_as(popover).0) else {
                return Some(format!("{popover:?} is not drawn"));
            };
            let seen = at.left() >= px(0.)
                && at.right() <= px(WIDTH)
                && at.top() >= px(TOP)
                && at.bottom() <= px(KEYBOARD)
                && at.size.height > px(0.);
            (!seen).then(|| format!("{popover:?} at {at:?}"))
        })
        .collect();
    assert!(out.is_empty(), "seen from {TOP} to {KEYBOARD}: {out:#?}");
}

/// The header over a session as an island, with the panels of [`live_with_a_group`].
fn with_island(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, true, 0);
    root.update(cx, |root, cx| {
        live_with_a_group(root, 3);
        root.set_island_header(true, cx);
    });
    settle(&root, cx);
    (root, cx)
}

/// 4rtofl/Gasho.GPUI#1071 (8): a finger opens the island by its 「＋」, which stays open wherever else is touched, and
/// opens every panel from it.
#[test]
fn a_finger_opens_the_island_and_every_panel_from_it() {
    for row in 0..3 {
        let mut app = TestAppContext::single();
        let (root, cx) = with_island(&mut app);
        let island = laid(cx, "dynamic-island");
        // Its 「＋」, 28px wide in the padding of its end.
        tap(cx, point(island.right() - px(23.), island.center().y));
        settle(&root, cx);
        assert_seen(cx, "island-close", HEIGHT);
        tap(cx, point(px(WIDTH / 2.), px(400.)));
        settle(&root, cx);
        assert!(cx.debug_bounds("island-close").is_some(), "open still");
        for part in ["island-more", "meta-group-g"] {
            let part = laid(cx, part).center();
            tap(cx, part);
            settle(&root, cx);
        }
        let row = format!("panel-group-kit-p{row}");
        assert_seen(cx, &row, HEIGHT);
        let at = laid(cx, &row);
        assert_eq!(at.size.height, px(44.), "as high as a finger");
        tap(cx, at.center());
        settle(&root, cx);
        root.read_with(cx, |root, _| {
            let SidePanel::Plugin(open) = &root.panel else {
                panic!("{row} opens no panel")
            };
            assert_eq!(format!("panel-group-{}-{}", open.plugin, open.id), row);
        });
    }
}

/// A field to pick one of 20 options, low in the window.
struct Picking {
    focus: FocusHandle,
}

impl Render for Picking {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        super::measure(window);
        let options = (0..20).map(|i| SelectOption::new(format!("{i}"))).collect();
        let pick: OnPick = Rc::new(|_, _, _| {});
        let field = select("s", self.focus.clone(), options, Some(0), Some(pick));
        div()
            .size_full()
            .child(div().absolute().left(px(20.)).top(px(440.)).w(px(360.)).child(field))
    }
}

/// The options of [`Picking`] opened by a touch, in a window seen down to `foot`: the field, and the list of them.
fn options_opened(touch: bool, foot: f32) -> (Bounds<Pixels>, Bounds<Pixels>) {
    set_for_test(touch);
    let mut app = TestAppContext::single();
    let (picking, cx) = app.add_window_view(|_, cx| Picking {
        focus: cx.focus_handle(),
    });
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    let window = cx.update(|window, _| window.window_handle());
    let field = laid(cx, "s-field");
    tap(cx, field.center());
    let seen = Bounds::from_corners(point(px(0.), px(TOP)), point(px(WIDTH), px(foot)));
    cx.simulate_window_visual_viewport_change(window, seen);
    picking.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    (field, laid(cx, "s-list"))
}

// 完了の条件 3.
#[test]
fn the_options_of_a_field_open_in_what_is_seen_of_the_window() {
    // The keyboard up, and a window too low for all the list is elsewhere.
    for foot in [KEYBOARD, TOP + 300.] {
        let (_, list) = options_opened(true, foot);
        assert!(
            list.top() >= px(TOP) && list.bottom() <= px(foot) && list.size.height >= px(200.),
            "{list:?}, seen from {TOP} to {foot}"
        );
    }
}

/// The emoji found for the end of a text, once it was written in the message box, the keyboard up.
fn emoji_found(cx: &mut VisualTestContext, root: &Entity<Root>, text: &str) -> Bounds<Pixels> {
    see(root, cx, KEYBOARD);
    let at = laid(cx, "message-input").center();
    tap(cx, at);
    let field = input(root, cx);
    field.update(cx, |field, cx| field.set_text_at(text, text.len(), cx));
    root.update(cx, |root, cx| root.sync_slash(cx));
    settle(root, cx);
    laid(cx, "emoji-list")
}

// 完了の条件 3: the box of a long text leaves less over it than the list takes.
#[test]
fn the_emoji_to_pick_for_a_long_text_open_in_what_is_seen_of_the_window() {
    let text = format!("{}:sm", "一行\n".repeat(30));
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    emoji_found(cx, &root, &text);
    assert_seen(cx, "emoji-list", KEYBOARD);
}

// 完了の条件 3: with the keyboard up, the list is as high as where the instruction being read is said.
#[test]
fn the_emoji_to_pick_open_over_the_instruction_being_read() {
    let lines: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
    let mut app = TestAppContext::single();
    // Read past it: it is said over the conversation.
    let entries = vec![
        json!({"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]}),
        json!({"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": lines.join("\n\n")}]}),
    ];
    let (root, cx) = window_saying(&mut app, true, entries);
    root.update(cx, |root, _| {
        root.detail_mut().expect("the session is open").scroll_to_bottom()
    });
    see(&root, cx, KEYBOARD);
    let popover = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.popover);
    let pill = laid(cx, "sent-prompts-pill").center();
    tap(cx, pill);
    assert_eq!(popover(cx), Some(Popover::SentPrompts), "it is there to touch");
    root.update(cx, |root, _| root.popover = None);
    settle(&root, cx);

    let list = emoji_found(cx, &root, ":sm");
    let pill = laid(cx, "sent-prompts-pill").center();
    assert!(list.contains(&pill), "{list:?} over {pill:?}");
    tap(cx, pill);
    settle(&root, cx);
    assert_eq!(popover(cx), None);
    let text = input(&root, cx).read_with(cx, |field, _| field.text().to_owned());
    assert_ne!(text, ":sm", "an emoji is picked");
}

/// The window on a session that asks `request` before anything was said in it.
fn window_asking(app: &mut TestAppContext, touch: bool, request: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, touch, 0);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let session = &mut live.machines.list[0].sessions[0];
        session.status = SessionStatus::Waiting;
        session.permission_requests = serde_json::from_value(json!([request])).expect("a request");
        root.sync_forms(cx);
    });
    settle(&root, cx);
    (root, cx)
}

/// Two questions, whose card is higher than what the keyboard leaves of the conversation.
fn questions() -> Value {
    let options = json!([{"label": "一つめ"}, {"label": "二つめ"}, {"label": "三つめ"}]);
    let question = |text: &str| json!({"question": text, "options": options});
    json!({
        "id": "p1", "toolName": "AskUserQuestion", "input": "{}",
        "questions": [question("どこに保存しますか？"), question("どの画面に効かせますか？")]
    })
}

/// What the list of the questions and the list of the cards scroll in.
fn question_scrolls(root: &Entity<Root>, cx: &mut VisualTestContext) -> [ScrollHandle; 2] {
    root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("the session is open");
        let controls = detail.forms[0].question.as_ref().expect("questions");
        [controls.scroll.clone(), detail.permission_scroll.clone()]
    })
}

/// What is seen of the questions of the card.
fn questions_seen(root: &Entity<Root>, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let [questions, cards] = question_scrolls(root, cx);
    questions.bounds().intersect(&cards.bounds())
}

/// `scroll` at its end.
fn to_end(root: &Entity<Root>, cx: &mut VisualTestContext, scroll: &ScrollHandle) {
    scroll.set_offset(point(px(0.), -scroll.max_offset().y));
    settle(root, cx);
}

/// That `inner` is neither cut at its top nor at its foot by `outer`.
#[track_caller]
fn assert_within(inner: Bounds<Pixels>, outer: Bounds<Pixels>) {
    assert!(
        inner.top() >= outer.top() && inner.bottom() <= outer.bottom(),
        "{inner:?} in {outer:?}"
    );
}

// 完了の条件 2: what is typed in is not left behind the keyboard, as it comes and as another field is touched then.
#[test]
fn the_answer_written_to_a_question_is_brought_over_the_keyboard() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_asking(&mut app, true, questions());
    let [list, _] = question_scrolls(&root, cx);
    to_end(&root, cx, &list);
    let second = laid(cx, "question-other-1").center();
    tap(cx, second);
    settle(&root, cx);
    let field = root.read_with(cx, |root, _| root.detail_ref().unwrap().forms[0].fields[1].clone());
    assert!(keyboard_up(&field, cx));

    see(&root, cx, KEYBOARD);
    let seen = questions_seen(&root, cx);
    assert!(seen.bottom() <= px(KEYBOARD), "{seen:?}");
    assert_within(laid(cx, "question-other-1"), seen);

    // The first's, cut at the top of the list, touched while the keyboard is up.
    let up = laid(cx, "question-other-0").top() - (seen.top() - px(14.));
    list.set_offset(list.offset() - point(px(0.), up));
    settle(&root, cx);
    let (first, seen) = (laid(cx, "question-other-0"), questions_seen(&root, cx));
    assert!(
        first.top() < seen.top() && first.bottom() < seen.bottom(),
        "{first:?} in {seen:?}"
    );
    tap(cx, point(first.center().x, first.bottom() - px(14.)));
    settle(&root, cx);
    let field = root.read_with(cx, |root, _| root.detail_ref().unwrap().forms[0].fields[0].clone());
    assert!(keyboard_up(&field, cx));
    assert_within(laid(cx, "question-other-0"), questions_seen(&root, cx));
}

// 完了の条件 10, of 2: elsewhere nothing scrolls by itself as the window gets lower.
#[test]
fn the_answer_written_stays_where_it_is_on_a_device_not_used_by_touch() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_asking(&mut app, false, questions());
    let scrolls = question_scrolls(&root, cx);
    to_end(&root, cx, &scrolls[0]);
    let second = laid(cx, "question-other-1").center();
    cx.simulate_click(second, gpui::Modifiers::none());
    settle(&root, cx);
    let offsets = || [scrolls[0].offset(), scrolls[1].offset()];
    let before = offsets();
    cx.simulate_resize(size(px(WIDTH), px(KEYBOARD - TOP)));
    settle(&root, cx);
    assert_eq!(offsets(), before);
    let (other, seen) = (laid(cx, "question-other-1"), questions_seen(&root, cx));
    assert!(other.bottom() > seen.bottom(), "{other:?} in {seen:?}");
}

/// `field` touched where the keyboard is to come is seen in `scroll` once it is up.
#[track_caller]
fn assert_brought_over(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    field: &Entity<TextInput>,
    scroll: &ScrollHandle,
) {
    let at = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.bounds()).expect("it is drawn");
    let low = at(cx);
    assert!(low.top() > px(KEYBOARD), "{low:?} is where the keyboard comes");
    tap(cx, low.center());
    settle(root, cx);
    assert!(keyboard_up(field, cx));
    see(root, cx, KEYBOARD);
    assert!(scroll.bounds().bottom() <= px(KEYBOARD));
    assert_within(at(cx), scroll.bounds());
}

// 完了の条件 2.
#[test]
fn what_is_to_change_of_a_plan_is_written_over_the_keyboard() {
    let steps: Vec<String> = (1..60).map(|i| format!("{i}. 手順 {i}")).collect();
    let plan = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": steps.join("\n")});
    let mut app = TestAppContext::single();
    let (root, cx) = window_asking(&mut app, true, plan);
    root.update_in(cx, |root, window, cx| root.open_revise("p1", window, cx));
    settle(&root, cx);
    let (field, scroll) = root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("the session is open");
        (detail.forms[0].fields[0].clone(), detail.permission_scroll.clone())
    });
    to_end(&root, cx, &scroll);
    assert_brought_over(&root, cx, &field, &scroll);
}

// 完了の条件 2.
#[test]
fn a_new_folder_is_named_over_the_keyboard_on_the_home() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let (field, scroll) = root.update(cx, |root, cx| {
        root.go(Route::Home, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let launcher = Launcher {
            // The new one is made in the one picked.
            folder: ("m1".into(), Some("/r1".into())),
            tool: Some(Tool::Folder),
            ..Launcher::new("m1", LaunchPlacement::Home)
        };
        live.open_launcher(launcher, "", cx);
        (root.field(FOLDER_NAME, cx).clone(), root.home.read(cx).scroll.clone())
    });
    settle(&root, cx);
    assert_brought_over(&root, cx, &field, &scroll);
}

// 完了の条件 2.
#[test]
fn a_heading_of_the_sidebar_is_named_over_the_keyboard_in_the_settings() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let (field, scroll) = root.update(cx, |root, cx| {
        root.go(Route::Settings, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let headings: Vec<Value> = (0..12)
            .map(|i| json!({"id": format!("h{i}"), "title": format!("見出し {i}")}))
            .collect();
        let server = json!({"version": "1.60.0", "headings": headings});
        live.machines.server = Some(serde_json::from_value(server).expect("a server"));
        root.change_settings(cx, |settings| settings.nav.show(Category::Sidebar));
        (
            root.settings.read(cx).fields[SettingsField::HeadingNew].clone(),
            root.settings_page(cx).scroll.clone(),
        )
    });
    settle(&root, cx);
    to_end(&root, cx, &scroll);
    assert_brought_over(&root, cx, &field, &scroll);
}

// 完了の条件 10, of 3: what is moved or made lower on a device used by touch is where it was elsewhere.
#[test]
fn what_opens_is_placed_as_before_on_a_device_not_used_by_touch() {
    let opened = |touch: bool, popover: Popover, by: &str| {
        let mut app = TestAppContext::single();
        let (_, cx) = with_popover(&mut app, touch, popover);
        (laid(cx, by), laid(cx, drawn_as(popover).0))
    };
    let (button, slider) = opened(false, Popover::EffortSlider, "pick-effort");
    assert_eq!((slider.left(), slider.bottom()), (button.left(), button.top() - px(8.)));
    assert!(slider.right() > px(WIDTH), "{slider:?}");

    let (button, repos) = opened(false, Popover::Repos, "meta-repos");
    assert_eq!((repos.left(), repos.top()), (button.left(), button.bottom() + px(6.)));

    let (footer, details) = opened(false, Popover::Usage, "session-footer");
    assert_eq!(details.bottom(), footer.top() - px(6.));
    let (footer, lower) = opened(true, Popover::Usage, "session-footer");
    assert_eq!(lower.bottom(), footer.top() - px(6.), "in its place, scrolled");
    assert!(details.size.height > lower.size.height, "{details:?}, {lower:?}");

    let (field, list) = options_opened(false, KEYBOARD);
    assert_eq!((list.left(), list.top()), (field.left(), field.bottom() + px(4.)));
    assert_eq!(list.size.height, px(320.));
}

#[test]
fn what_runs_out_of_the_seen_part_is_moved_in_by_its_margin() {
    let seen = Bounds::from_corners(point(px(0.), px(62.)), point(px(402.), px(538.)));
    let moved = |left: f32, top: f32, width: f32, height: f32| {
        let by = super::shift(
            Bounds::new(point(px(left), px(top)), size(px(width), px(height))),
            seen,
            px(8.),
        );
        (left + f32::from(by.x), top + f32::from(by.y))
    };
    assert_eq!(moved(50., 100., 200., 100.), (50., 100.), "in it, it stays");
    assert_eq!(moved(300., 500., 200., 100.), (194., 430.));
    assert_eq!(moved(-20., 10., 200., 100.), (8., 70.));
    assert_eq!(moved(10., 100., 200., 900.), (10., 70.), "too high, its top is seen");
}

// 完了の条件 4.
#[test]
fn a_long_press_on_a_row_a_heading_and_a_tab_opens_its_menu_and_presses_nothing_as_the_finger_lifts() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let opened = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            root.menu.as_ref().map(|open| match &open.menu {
                Menu::Worktree(key) | Menu::WorktreeInRepo { key, .. } => format!("row {key}"),
                Menu::Repo { path, .. } => format!("heading {path}"),
                Menu::Session { session_id, .. } => format!("tab {session_id}"),
                Menu::Launch(key) => format!("plus {key}"),
                Menu::TabLaunch(key) => format!("tabs' plus {key}"),
                _ => "another".to_owned(),
            })
        })
    };
    let hold = |root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str| {
        let at = laid(cx, selector).center();
        press_long(cx, at);
        let while_down = opened(root, cx);
        send(cx, TouchPhase::Ended, at);
        settle(root, cx);
        let after = opened(root, cx);
        assert_eq!(while_down, after, "{selector}: the menu stays as the finger lifts");
        root.update(cx, |root, cx| root.close_menu(cx));
        settle(root, cx);
        after
    };

    assert_eq!(hold(&root, cx, "tab-s2").as_deref(), Some("tab s2"));
    assert_eq!(open_session(&root, cx).as_deref(), Some("s1"), "the tab is not pressed");
    assert_eq!(
        hold(&root, cx, "tabs-launch"),
        Some(format!("tabs' plus {}", worktree::key("m1", "/r1")))
    );
    let launching = root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => live.tab_launching() || live.heading_launch.is_some(),
        _ => false,
    });
    assert!(!launching, "nothing is started");

    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(&root, cx);
    let row = worktree::key("m1", "/r2");
    assert_eq!(hold(&root, cx, &format!("worktree-{row}")), Some(format!("row {row}")));
    assert_eq!(open_session(&root, cx).as_deref(), Some("s1"), "the row is not pressed");
    assert!(
        root.read_with(cx, |root, _| root.sidebar.drawer),
        "nor the drawer closed"
    );
    assert_eq!(hold(&root, cx, "heading-m1\u{1f}/r2").as_deref(), Some("heading /r2"));
    laid(cx, &format!("worktree-{row}"));
    assert_eq!(
        hold(&root, cx, "group-launch-m1\u{1f}/r2"),
        Some(format!("plus {row}")),
        "of the 「＋」, not of the heading it is in"
    );

    // Touched and let go at once, each is pressed as before.
    let at = laid(cx, &format!("worktree-{row}")).center();
    tap(cx, at);
    settle(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("s3"));
}

// 完了の条件 5.
#[test]
fn a_long_press_on_a_field_pastes_copies_cuts_and_selects_all() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let field = input(&root, cx);
    let text = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.text().to_owned());
    let hold = |cx: &mut VisualTestContext| {
        let at = laid(cx, "message-input").center();
        press_long(cx, at);
        send(cx, TouchPhase::Ended, at);
        settle(&root, cx);
    };
    let pick = |cx: &mut VisualTestContext, item: &str| {
        let at = laid(cx, item).center();
        tap(cx, at);
        settle(&root, cx);
    };
    let kept = |cx: &mut VisualTestContext| cx.read_from_clipboard().and_then(|item| item.text());

    field.update(cx, |field, cx| field.set_text_at("前後", "前".len(), cx));
    cx.write_to_clipboard(ClipboardItem::new_string("中".into()));
    settle(&root, cx);
    hold(cx);
    assert_seen(cx, "input-menu", HEIGHT - FOOT);
    pick(cx, "input-menu-paste");
    assert_eq!(text(cx), "前中後", "where the cursor is");
    assert!(cx.debug_bounds("input-menu").is_none(), "the menu closes");

    hold(cx);
    pick(cx, "input-menu-select-all");
    pick(cx, "input-menu-copy");
    assert_eq!((kept(cx).as_deref(), text(cx).as_str()), (Some("前中後"), "前中後"));

    cx.write_to_clipboard(ClipboardItem::new_string("ほか".into()));
    hold(cx);
    pick(cx, "input-menu-select-all");
    pick(cx, "input-menu-cut");
    assert_eq!((kept(cx).as_deref(), text(cx).as_str()), (Some("前中後"), ""));
}

/// How many times the message box asked to be sent.
fn submits(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> Rc<Cell<usize>> {
    let sent = Rc::new(Cell::new(0));
    let count = sent.clone();
    cx.update(|_, cx| {
        cx.subscribe(field, move |_, event: &InputEvent, _| {
            if matches!(event, InputEvent::Submit) {
                count.set(count.get() + 1);
            }
        })
        .detach();
    });
    sent
}

// 完了の条件 6.
#[test]
fn the_return_key_breaks_the_line_and_ctrl_or_command_with_it_sends() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let field = input(&root, cx);
    let sent = submits(&field, cx);
    let at = laid(cx, "message-input").center();
    tap(cx, at);
    field.update(cx, |field, cx| field.set_text("一行目", cx));
    settle(&root, cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(sent.get(), 0);
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "一行目\n");
    cx.simulate_keystrokes("ctrl-enter");
    assert_eq!(sent.get(), 1);
    cx.simulate_keystrokes("cmd-enter");
    assert_eq!(sent.get(), 2);
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "一行目\n");
}

// 完了の条件 7.
#[test]
fn the_keyboard_comes_as_a_field_is_touched_and_not_as_a_screen_opens() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let field = input(&root, cx);
    assert!(!keyboard_up(&field, cx), "as the app opens");
    let at = laid(cx, "message-input").center();
    tap(cx, at);
    assert!(keyboard_up(&field, cx), "touched");

    let tab = laid(cx, "tab-s2").center();
    tap(cx, tab);
    settle(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("s2"));
    assert!(!keyboard_up(&field, cx), "on another screen");
    let at = laid(cx, "message-input").center();
    tap(cx, at);
    assert!(keyboard_up(&field, cx), "touched there");

    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.open_worktree_name(&worktree::key("m1", "/r1"), window, cx)
        })
    });
    settle(&root, cx);
    let name = root.read_with(cx, |root, cx| root.field(WORKTREE_NAME, cx).clone());
    assert!(
        cx.update(|window, cx| name.focus_handle(cx).is_focused(window)),
        "it takes the keys of a keyboard"
    );
    assert!(!keyboard_up(&name, cx), "a dialog opened");
}

// 完了の条件 7: the registration's code is a field of egpui's.
#[test]
fn the_registration_s_code_takes_the_keys_as_it_is_touched_and_its_fields_are_typed_as_they_are() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.signed_out_for_test();
            root.code = Some(code_input(window, cx));
        })
    });
    settle(&root, cx);
    let typing = |cx: &mut VisualTestContext| cx.update(|window, cx| root.read(cx).code_focused(window, cx));
    assert!(!typing(cx), "as the screen opens");
    let at = laid(cx, "register-code").center();
    tap(cx, at);
    settle(&root, cx);
    assert!(typing(cx), "touched");
    tap(cx, at);
    settle(&root, cx);
    assert!(typing(cx), "touched again between its boxes");

    let url = root.read_with(cx, |root, _| root.inputs[URL].clone());
    let how = cx.update(|window, cx| url.update(cx, |url, cx| url.text_input_configuration(window, cx)));
    assert_eq!((how.autocapitalize, how.autocorrect), (Autocapitalize::None, false));
}

// 完了の条件 7: a keyboard put away while a field keeps the focus, which the platform brings back by itself only for a
// touch on the text typed last. Of a field of egpui's added later, `every_field_of_egpui_…` asks for what asks here.
#[test]
fn each_touch_on_a_field_asks_for_the_keyboard() {
    for touch in [true, false] {
        let asks = |cx: &mut VisualTestContext, at: Point<Pixels>| {
            let before = asked_for_test();
            if touch {
                tap(cx, at);
            } else {
                cx.simulate_click(at, Modifiers::default());
            }
            cx.run_until_parked();
            asked_for_test() > before
        };
        {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, touch, 0);
            let message = laid(cx, "message-input").center();
            for time in ["first", "again"] {
                assert_eq!(asks(cx, message), touch, "the message box, {time}");
                settle(&root, cx);
            }
        }

        let mut app = TestAppContext::single();
        let (root, cx) = registering(&mut app, touch, None);
        let code = laid(cx, "register-code").center();
        let name = root.read_with(cx, |root, cx| {
            root.inputs[NAME].read(cx).bounds().expect("drawn").center()
        });
        for (field, at) in [
            ("code", code),
            ("code", code),
            ("name", name),
            ("name", name),
            ("code", code),
        ] {
            assert_eq!(asks(cx, at), touch, "the registration's {field}");
            settle(&root, cx);
        }
    }
}

/// The registration's form where the server `saved` is kept, or none is.
fn registering<'a>(
    app: &'a mut TestAppContext,
    touch: bool,
    saved: Option<&str>,
) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window(app, touch, 0);
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.signed_out_for_test();
            root.inputs[URL] = cx.new(|cx| server_field(saved, cx));
            root.show_server = asks_server(saved);
            root.code = Some(code_input(window, cx));
        })
    });
    settle(&root, cx);
    (root, cx)
}

/// What the server's field holds, and the sample shown while it holds nothing.
fn server(root: &Entity<Root>, cx: &mut VisualTestContext) -> (String, String) {
    root.read_with(cx, |root, cx| {
        let field = root.inputs[URL].read(cx);
        (field.text().to_owned(), field.placeholder().to_string())
    })
}

// 完了の条件 12.
#[test]
fn the_registration_asks_for_the_server_with_a_sample_where_none_is_kept() {
    const SAMPLE: &str = "http://100.64.0.1:7742";
    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, true, None);
    assert_eq!(server(&root, cx), (String::new(), SAMPLE.to_owned()));
    assert!(
        root.read_with(cx, |root, _| root.show_server),
        "the field shows, for the sample to"
    );
    // Without a server, there is nothing to register with.
    let ready = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.pair_ready(cx));
    root.update(cx, |root, cx| {
        root.inputs[NAME].update(cx, |name, cx| name.set_text("iPhone", cx));
        let code = root.code.clone().expect("the form has a code");
        code.update(cx, |code, cx| code.set_value("ABCDEF23", cx));
    });
    assert!(!ready(cx));
    root.update(cx, |root, cx| {
        root.inputs[URL].update(cx, |url, cx| url.set_text("http://hub:7742", cx))
    });
    assert!(ready(cx));

    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, true, Some("http://hub:7742"));
    assert_eq!(server(&root, cx).0, "http://hub:7742", "the one kept");
    assert!(!root.read_with(cx, |root, _| root.show_server));
}

// 完了の条件 12: the sample app of Gasho.iOS (4rtofl/Gasho.iOS#15) kept a config of no server where the app keeps its own.
#[test]
fn the_registration_asks_for_the_server_where_the_one_kept_is_empty() {
    let kept: Config = serde_json::from_str(r#"{"server": "", "sample": {"opened": 1}}"#).expect("it is read");
    assert_eq!(kept.device, None, "the registration opens");
    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, true, Some(&kept.server));
    assert_eq!(server(&root, cx), (String::new(), "http://100.64.0.1:7742".to_owned()));
    assert!(root.read_with(cx, |root, _| root.show_server), "the field shows");
}

// 完了の条件 10, of 12.
#[test]
fn the_registration_of_a_device_not_used_by_touch_starts_with_its_own_server() {
    const LOCAL: &str = "http://localhost:7742";
    let mut app = TestAppContext::single();
    let (root, cx) = registering(&mut app, false, None);
    assert_eq!(server(&root, cx), (LOCAL.to_owned(), LOCAL.to_owned()));
    assert!(!root.read_with(cx, |root, _| root.show_server), "folded, as before");
}

/// 「登録する」 pressed on a device used by `touch` or not, for a server that answers all with 403 and `body`: its URL,
/// what the form says, and what the server was asked.
fn refused(touch: bool, body: &'static str) -> (String, String, Vec<String>) {
    let server = Server::start(move |_| Reply::json(403, body));
    let dir = temp_dir("shut-out");
    let path = dir.join("gpui.json");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = registering(&mut app, touch, Some(&server.url));
    root.update(cx, |root, cx| {
        root.path = Ok(path.clone());
        root.set_value(NAME, "iPhone", cx);
        let code = root.code.clone().expect("the form has a code");
        code.update(cx, |code, cx| code.set_value("ABCDEF23", cx));
        root.pair(cx);
    });
    run_until(cx, |cx| root.read_with(cx, |root, _| root.task.is_none()));
    let (said, open) = root.read_with(cx, |root, _| (root.message.clone(), root.show_server));
    assert!(open, "the server's URL is one to check");
    assert!(!path.exists(), "nothing is kept");
    std::fs::remove_dir_all(dir).expect("the test's folder");
    let said = said.expect("it says why").to_string();
    (server.url.clone(), said, server.routes())
}

/// What the form says of a server that answers all with 403, on every device but where it is told otherwise.
fn no_server(url: &str) -> String {
    format!(
        "{url} は Gasho サーバーとして答えません（/api/health が 403 を返しました）。/.well-known/gasho-hub が 403 を返しました"
    )
}

// gasho-hub's answer to an address not in its GASHO_ALLOW_NETS, as an iPhone's in a VPN may be.
#[test]
fn the_registration_says_what_to_do_where_the_server_does_not_allow_the_network() {
    let (_, said, _) = refused(true, "forbidden");
    assert_eq!(
        said,
        "この端末のネットワークからの接続を、Gasho サーバーが許していません。サーバーの設定（GASHO_ALLOW_NETS）を確かめるか、https:// の URL を使ってください。"
    );
    let (url, said, _) = refused(true, "<html></html>");
    assert_eq!(said, no_server(&url), "another's 403");
}

// 完了の条件 10.
#[test]
fn the_registration_of_a_device_not_used_by_touch_says_and_asks_the_same_as_before_of_a_network_not_allowed() {
    let (url, said, asked) = refused(false, "forbidden");
    assert_eq!(said, no_server(&url));
    assert_eq!(asked, ["GET /api/health", "GET /.well-known/gasho-hub"]);
}

/// How far the conversation went as a finger moved 120px to the left over it.
fn swiped_across(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
    root.update(cx, |root, _| {
        let scroll = &root.detail_ref().expect("open").scroll;
        scroll.set_offset(point(px(0.), px(-300.)));
    });
    settle(root, cx);
    let from = scrolled(root, cx).0;
    let at = laid(cx, "conversation").center();
    send(cx, TouchPhase::Started, at);
    for x in [40., 80., 120.] {
        send(cx, TouchPhase::Moved, at - point(px(x), px(0.)));
    }
    send(cx, TouchPhase::Cancelled, at - point(px(120.), px(0.)));
    scrolled(root, cx).0 - from
}

// 完了の条件 8.
#[test]
fn a_finger_moved_across_a_list_does_not_scroll_it_down() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 60);
    assert_eq!(swiped_across(&root, cx), px(0.));
    // Down, it scrolls.
    let from = scrolled(&root, cx).0;
    let at = laid(cx, "conversation").center();
    send(cx, TouchPhase::Started, at);
    send(cx, TouchPhase::Moved, at - point(px(0.), px(60.)));
    send(cx, TouchPhase::Cancelled, at - point(px(0.), px(60.)));
    assert_eq!(scrolled(&root, cx).0, from - px(60.));
}

/// Opens the session `id` in its tab, without a touch.
fn show(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    root.update(cx, |root, cx| root.open_session("m1", id, cx));
    settle(root, cx);
}

/// Whether the tab s2 is lit as under the pointer, once it was touched and let go. The tab of the session open has the
/// same colors under the pointer and does not look for it, so s1 is opened again before it is told.
fn lit_after_a_tap(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    // The tabs are where they stay once each was opened.
    show(root, cx, "s2");
    show(root, cx, "s1");
    let tab = laid(cx, "tab-s2");
    tap(cx, tab.center());
    settle(root, cx);
    assert_eq!(open_session(root, cx).as_deref(), Some("s2"));
    show(root, cx, "s1");
    assert_eq!(laid(cx, "tab-s2"), tab);
    hover_seen::get("tab-s2").expect("the tab is laid out").0
}

// 完了の条件 9.
#[test]
fn what_was_touched_is_not_left_lit_nor_its_tooltip_shown() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    assert!(!lit_after_a_tap(&root, cx));
    assert!(cx.debug_bounds("tooltip").is_none());

    let at = laid(cx, "tab-s2").center();
    press_long(cx, at);
    send(cx, TouchPhase::Ended, at);
    root.update(cx, |root, cx| root.close_menu(cx));
    settle(&root, cx);
    assert_eq!(open_session(&root, cx).as_deref(), Some("s1"));
    assert!(
        !hover_seen::get("tab-s2").expect("the tab is laid out").0,
        "after a long press"
    );
    assert!(cx.debug_bounds("tooltip").is_none());
}

/// Whether the sidebar drew its ground under the pointer, once a repository's heading was touched and let go.
fn sidebar_lit_after_a_tap(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(root, cx);
    let at = laid(cx, "heading-m1\u{1f}/r2").center();
    tap(cx, at);
    settle(root, cx);
    cx.debug_bounds("sidebar-hover-list").is_some()
}

// 完了の条件 9, and 10: egpui's sidebar lights what was come over once it is drawn next, the finger gone by then.
#[test]
fn the_sidebar_is_not_left_lit_where_it_was_touched() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    assert!(!sidebar_lit_after_a_tap(&root, cx));
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, false, 0);
    assert!(sidebar_lit_after_a_tap(&root, cx), "as under a mouse");
}

// 完了の条件 10: the same window, 402 across, on a device not used by touch.
#[test]
fn a_narrow_window_not_used_by_touch_is_drawn_and_pressed_as_before() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, true, 60);
    let touched = laid(cx, "composer-column");
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, false, 60);
    let bar = laid(cx, "top-bar");
    let column = laid(cx, "composer-column");
    assert_eq!(bar.top(), px(0.), "at the window's top");
    assert_eq!(column.bottom(), touched.bottom() + px(FOOT), "down to its foot");
    see(&root, cx, KEYBOARD);
    assert_eq!((laid(cx, "top-bar"), laid(cx, "composer-column")), (bar, column));

    let field = input(&root, cx);
    assert!(
        keyboard_up(&field, cx),
        "the message box takes the keys as the session opens"
    );
    let sent = submits(&field, cx);
    field.update(cx, |field, cx| field.set_text("一行目", cx));
    settle(&root, cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(sent.get(), 1, "Enter sends");
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "一行目");

    assert_ne!(swiped_across(&root, cx), px(0.), "as gpui scrolls a list across");

    let at = laid(cx, "message-input").center();
    press_long(cx, at);
    send(cx, TouchPhase::Ended, at);
    assert!(cx.debug_bounds("input-menu").is_none());
    let at = laid(cx, "tab-s2").center();
    press_long(cx, at);
    send(cx, TouchPhase::Ended, at);
    settle(&root, cx);
    assert!(root.read_with(cx, |root, _| root.menu.is_none()));
    assert!(lit_after_a_tap(&root, cx), "lit under where the pointer is left");

    root.update(cx, |root, cx| {
        root.open_worktree_menu(&worktree::key("m1", "/r1"), point(px(300.), px(HEIGHT - 10.)), cx)
    });
    settle(&root, cx);
    assert_eq!(
        laid(cx, "context-menu").bottom(),
        px(HEIGHT - 8.),
        "by the window's edge"
    );
}
