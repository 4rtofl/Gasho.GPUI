// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's sessions in the categories of a plugin in a window (4rtofl/Gasho.GPUI#845), its hub part answered for by
//! the test.

use gasho_gpui::config::{self, ShownList};
use gasho_gpui::worktree::key;

use super::super::super::dialogs::{Menu, menu_actions};
use super::super::super::home::tile_sort_tests::config_file;
use super::super::super::sidebar::sorting::{SortList, heading_id};
use super::super::super::tooltip;
use super::super::super::trial::{plugin_list_ids, plugin_list_trouble};
use super::*;

/// The plugin rewind, whose hub part lists the sessions, and which hides the tabs of the sessions.
fn rewind() -> Value {
    json!({"id": "rewind", "enabled": true, "hash": "h1", "hub": {"state": "running"}, "manifest": {"id": "rewind",
        "name": "Session List Rewind", "version": "1.1.0", "api": "1.7", "wasm": {"api": "2.0", "hub": "hub.wasm",
            "contributes": {"sessionCategories": [{"id": "session-categories", "hideSessionTabs": true}]}}}})
}

/// gasho-hub has told of the sessions, s1 standing as `status`, as its snapshot does, which would tell the desktop's dock
/// too how many of them wait, over D-Bus.
fn has_sessions(root: &Entity<Root>, status: &str, cx: &mut VisualTestContext) {
    let session = |id: &str, last: f64, status: &str| {
        json!({"sessionId": id, "name": format!("名前 {id}"), "managed": true, "cwd": "/repo", "status": status,
            "lastActivityAt": last, "worktree": {"path": "/repo", "repo": "/repo", "branch": "main"}})
    };
    let sessions = [
        session("s1", 100., status),
        session("s2", 200., "idle"),
        session("s3", 300., "idle"),
    ];
    root.update(cx, |root, cx| {
        let machines = &mut root.live_mut().unwrap().machines;
        machines.list =
            serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": sessions}]))
                .unwrap();
        machines.received = true;
        cx.notify();
    });
}

/// gasho-hub tells of `plugins`.
fn has(root: &Entity<Root>, plugins: Value, cx: &mut VisualTestContext) {
    says(root, json!({"type": "plugins", "plugins": plugins}), cx);
}

/// A tree of a group of each of `groups` (its id, which is its title too, and its sessions).
fn groups(groups: &[(&str, &[&str])]) -> Value {
    let mut nodes = Vec::new();
    let mut rows = Vec::new();
    for (id, sessions) in groups {
        let children: Vec<usize> = (nodes.len()..nodes.len() + sessions.len()).collect();
        nodes.extend(
            (sessions.iter())
                .map(|session| node(json!({"tag": "session-item", "val": {"machine": "m1", "sessionId": session}}))),
        );
        nodes.push(node(
            json!({"tag": "group", "val": {"id": id, "title": id, "icon": null, "collapsed": false,
            "children": children, "onDrop": "put"}}),
        ));
        rows.push(nodes.len() - 1);
    }
    nodes.push(node(json!({"tag": "rows", "val": rows})));
    json!({"nodes": nodes})
}

/// The window on the session s1, connected to a gasho-hub that has told nothing yet.
fn waiting(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx) = session(app, false, json!([]), json!([]));
    let sent = root.update(cx, |root, cx| {
        root.path = Ok(config_file());
        connect_to(
            root,
            vec!["plugin.view.contributions", "plugin.view.event", "session.launch"],
            cx,
        )
    });
    redraw(&root, cx);
    (root, cx, sent)
}

/// It has told of the sessions and of the plugin, whose list `given` came.
fn listing<'a>(
    app: &'a mut TestAppContext,
    given: &[(&str, &[&str])],
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    let (root, cx, sent) = waiting(app);
    has_sessions(&root, "idle", cx);
    has(&root, json!([rewind()]), cx);
    answers(&root, &sent().expect("the list is asked for"), Ok(groups(given)), cx);
    (root, cx, sent)
}

/// Answers the contributions `wire` asked for.
fn answers(root: &Entity<Root>, wire: &Value, tree: Result<Value, &str>, cx: &mut VisualTestContext) {
    assert_eq!(
        (&wire["type"], &wire["plugin"], &wire["place"], wire.get("machine")),
        (
            &json!("plugin.view.contributions"),
            &json!("rewind"),
            &json!("session-categories"),
            None
        )
    );
    let mut message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 1});
    match tree {
        Ok(tree) => {
            if tree.get("fill").is_some() {
                message["revision"] = 2.into();
            }
            message["tree"] = tree;
        }
        Err(why) => message["error"] = why.into(),
    }
    says(root, message, cx);
    redraw(root, cx);
}

/// Where `id` is once the rows have slid to their places.
fn drawn_at(root: &Entity<Root>, id: String, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    redraw(root, cx);
    cx.executor().advance_clock(std::time::Duration::from_secs(1));
    redraw(root, cx);
    cx.debug_bounds(id.leak())
}

/// The row of the session `id` in the plugin's list.
fn row(root: &Entity<Root>, id: &str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    drawn_at(root, format!("session-row-{id}"), cx)
}

/// Whether the worktrees are listed, under the headings of their repositories.
fn worktrees(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    heading(root, &key("m1", "/repo"), cx).is_some()
}

fn heading(root: &Entity<Root>, id: &str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    drawn_at(root, format!("heading-{id}"), cx)
}

fn click(at: Bounds<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_click(at.center(), Modifiers::none());
}

fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Route {
    root.update(cx, |root, _| root.live_mut().unwrap().route.clone())
}

fn sidebar(root: &Entity<Root>, cx: &mut VisualTestContext) -> config::Sidebar {
    root.read_with(cx, |root, _| {
        config::load(root.path.as_ref().unwrap()).unwrap().unwrap().sidebar
    })
}

/// 4rtofl/Gasho.GPUI#845 (1): the plugin's headings and sessions are there while it is enabled, and the worktrees again
/// once it is not.
#[gpui::test]
fn a_plugin_s_categories_are_in_place_of_the_worktrees_while_it_is_enabled(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s2", "s1"]), ("b", &["s3"])]);
    assert!(!worktrees(&root, cx));
    let tops = [
        heading(&root, "a", cx),
        row(&root, "s2", cx),
        row(&root, "s1", cx),
        heading(&root, "b", cx),
        row(&root, "s3", cx),
    ];
    let tops: Vec<Pixels> = tops.iter().map(|at| at.expect("it is drawn").top()).collect();
    assert!(tops.is_sorted(), "{tops:?}");

    let mut off = rewind();
    off["enabled"] = false.into();
    has(&root, json!([off]), cx);
    assert!(worktrees(&root, cx));
    assert!(row(&root, "s2", cx).is_none() && heading(&root, "a", cx).is_none());
}

/// 4rtofl/Gasho.GPUI#845 (2): a row opens its session, its menu is the session's, and its dot follows the session.
#[gpui::test]
fn a_row_opens_its_session_and_tells_its_state(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s2", "s1"])]);
    click(row(&root, "s2", cx).unwrap(), cx);
    let s2 = Route::Session {
        machine: "m1".into(),
        session_id: "s2".into(),
    };
    assert_eq!(route(&root, cx), s2);

    let at = row(&root, "s1", cx).unwrap().center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, Modifiers::none());
    root.read_with(cx, |root, _| {
        assert!(matches!(&root.menu, Some(open)
            if matches!(&open.menu, Menu::Session { session_id, .. } if session_id == "s1")));
    });
    root.update(cx, |root, _| root.menu = None);

    assert!(drawn_at(&root, "session-waits-s1".into(), cx).is_none());
    has_sessions(&root, "waiting", cx);
    assert!(drawn_at(&root, "session-waits-s1".into(), cx).is_some());
    assert!(drawn_at(&root, "session-waits-s2".into(), cx).is_none());
}

/// 4rtofl/Gasho.GPUI#845 (2): the row of a session an error stopped says so, with the mark of an error for its dot, until
/// it is told something again; what waits for an answer says that.
#[gpui::test]
fn the_row_of_a_session_an_error_stopped_says_so(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s2", "s1"])]);
    let told = |session: &str, event: &str, cx: &mut VisualTestContext| {
        let event = json!({"machine": "m1", "sessionId": session, "event": event});
        says(&root, json!({"type": "event", "event": event}), cx);
    };
    let failed = |cx: &mut VisualTestContext| {
        ["s1", "s2"].map(|session| drawn_at(&root, format!("session-failed-{session}"), cx).is_some())
    };
    assert_eq!(failed(cx), [false, false]);
    told("s2", "StopFailure", cx);
    assert_eq!(failed(cx), [false, true]);
    told("s2", "UserPromptSubmit", cx);
    assert_eq!(failed(cx), [false, false]);

    told("s1", "StopFailure", cx);
    assert_eq!(failed(cx), [true, false]);
    has_sessions(&root, "waiting", cx);
    assert_eq!(failed(cx), [false, false]);
    assert!(drawn_at(&root, "session-waits-s1".into(), cx).is_some());
}

/// Ctrl+Alt+↓ goes through the sessions of the list, as they show.
#[gpui::test]
fn the_keys_go_through_the_sessions_of_the_list(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s2", "s1"]), ("b", &["s3"])]);
    let mut at = |step: isize| {
        root.update(cx, |root, cx| root.move_worktree(step, cx));
        match route(&root, cx) {
            Route::Session { session_id, .. } => session_id,
            _ => panic!("a session is open"),
        }
    };
    assert_eq!([at(1), at(1), at(-1), at(-1), at(-1)], ["s3", "s3", "s1", "s2", "s2"]);
}

/// 4rtofl/Gasho.GPUI#845 (3): a category folded shows the open session alone, and is folded as the app starts again.
#[gpui::test]
fn a_category_folded_stays_so(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s2", "s1"]), ("b", &["s3"])]);
    click(heading(&root, "a", cx).unwrap(), cx);
    assert!(row(&root, "s2", cx).is_none());
    assert!(row(&root, "s1", cx).is_some(), "the one open");
    let lists = sidebar(&root, cx).plugin_lists;
    assert_eq!(lists.lists["rewind"].folded, ["a"]);
    // As the app starts again: what the file has is what the sidebar has.
    root.update(cx, |root, cx| {
        root.sidebar_view.as_mut(cx).plugin_lists = Default::default();
        root.sidebar_view.as_mut(cx).plugin_lists = lists;
    });
    assert!(row(&root, "s2", cx).is_none() && row(&root, "s3", cx).is_some());
}

/// 4rtofl/Gasho.GPUI#845 (4): a row dropped under another heading is told to the part, shows there meanwhile, and then
/// where the part's tree has it.
#[gpui::test]
fn a_row_dropped_under_another_heading_goes_where_the_part_puts_it(app: &mut TestAppContext) {
    let (root, cx, sent) = listing(app, &[("a", &["s2", "s1"]), ("b", &["s3"])]);
    let drop_s2 = |cx: &mut VisualTestContext| {
        let (from, to) = (row(&root, "s2", cx).unwrap(), row(&root, "s3", cx).unwrap());
        let to = point(from.center().x, to.bottom());
        let (none, held) = (Modifiers::none(), Some(gpui::MouseButton::Left));
        cx.simulate_mouse_down(from.center(), gpui::MouseButton::Left, none);
        for _ in 0..2 {
            cx.simulate_mouse_move(to, held, none);
        }
        cx.simulate_mouse_up(to, gpui::MouseButton::Left, none);
        cx.run_until_parked();
    };
    let shown = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| plugin_list_ids(root, &SortList::Moving, cx).unwrap())
    };
    let of = |ids: &[&str]| -> Vec<String> {
        (ids.iter())
            .map(|id| match id.strip_prefix('#') {
                Some(heading) => heading_id(heading),
                None => key("m1", id),
            })
            .collect()
    };
    drop_s2(cx);
    let event = sent().expect("the drop is told");
    assert_eq!(event["type"], "plugin.view.event");
    assert_eq!(
        (&event["plugin"], &event["place"]),
        (&json!("rewind"), &json!("session-categories"))
    );
    assert!(
        event.get("instance").is_none() && event.get("machine").is_none(),
        "{event}"
    );
    assert_eq!(
        event["event"],
        json!({"action": "put", "value": {"tag": "drop",
            "val": {"tag": "session", "val": {"machine": "m1", "sessionId": "s2"}}}})
    );
    let moved = of(&["#a", "s1", "#b", "s3", "s2"]);
    assert_eq!(shown(cx), moved, "at once");

    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": event["requestId"]}),
        cx,
    );
    assert_eq!(shown(cx), moved, "until the part gives its tree");
    let again = sent().expect("the list is asked for again");
    answers(&root, &again, Ok(groups(&[("a", &["s1"]), ("b", &["s3", "s2"])])), cx);
    assert_eq!(shown(cx), moved);
    answers_again(&root, &sent, cx, &[("a", &["s1", "s2"]), ("b", &["s3"])]);

    // The part cannot: it goes back, and the sidebar says why.
    drop_s2(cx);
    let event = sent().expect("the drop is told");
    let refused = json!({"type": "plugin.view.result", "requestId": event["requestId"], "error": "動かせません"});
    says(&root, refused, cx);
    assert!(
        shown(cx).iter().position(|id| *id == key("m1", "s2")) < shown(cx).iter().position(|id| *id == of(&["#b"])[0])
    );
    root.read_with(cx, |root, cx| {
        let (why, _) = root.sidebar_view.read(cx).move_error.as_ref().unwrap();
        assert_eq!(why.as_ref(), "「名前 s2」を移せませんでした（動かせません）。");
    });
}

/// The part says its list changed: it is asked for, and gives `given`.
fn answers_again(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
    given: &[(&str, &[&str])],
) {
    says(root, json!({"type": "plugin.view.refresh", "plugin": "rewind"}), cx);
    answers(
        root,
        &sent().expect("the list is asked for again"),
        Ok(groups(given)),
        cx,
    );
}

/// The working server of the sessions can start one from now on, or no more.
fn starts_sessions(root: &Entity<Root>, can: bool, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let machines = &mut root.live_mut().unwrap().machines;
        let mut list = machines.list.to_vec();
        list[0].can_launch = can;
        machines.list = list.into();
        cx.notify();
    });
}

/// A group `id` of revision 2 that says 「薄い字」 after its title and 「/repo の説明」 under the pointer, and starts a session in
/// the worktree `path` of m1.
fn saying(id: &str, path: &str) -> Value {
    let val = json!({"id": id, "title": id, "subtitle": "薄い字", "tooltip": "/repo の説明", "collapsed": false,
        "children": [], "launch": {"machine": "m1", "path": path}});
    json!({"key": id, "part": {"tag": "group", "val": val}})
}

/// 4rtofl/Gasho.GPUI#852 (16): the heading of a group of revision 2 has what it says after its title and under the
/// pointer, and a 「＋」 that starts a session in the folder of its worktree, as those of the app's own; there is none for a
/// worktree that is not listed, nor while the working server cannot start a session.
#[gpui::test]
fn a_group_of_revision_2_has_what_the_app_s_own_headings_have(app: &mut TestAppContext) {
    let (root, cx, sent) = waiting(app);
    has_sessions(&root, "idle", cx);
    starts_sessions(&root, true, cx);
    has(&root, json!([rewind()]), cx);
    let rows = node(json!({"tag": "rows", "val": [0, 1]}));
    let tree = json!({"nodes": [saying("a", "/repo"), saying("b", "/gone"), rows], "fill": false});
    answers(&root, &sent().expect("the list is asked for"), Ok(tree), cx);

    let at = heading(&root, "a", cx).expect("its heading");
    let [title, subtitle] =
        ["title-a", "description-a"].map(|part| heading(&root, part, cx).unwrap_or_else(|| panic!("{part}")));
    assert!(subtitle.left() > title.right() && at.contains(&subtitle.center()));
    let (said, _) = tooltip::said_over(cx, "heading-a").expect("it says more under the pointer");
    assert_eq!(said, "/repo の説明");

    let plus = |id: &str, cx: &mut VisualTestContext| drawn_at(&root, format!("group-launch-{id}"), cx);
    assert!(plus("b", cx).is_none(), "of a worktree that is not listed");
    starts_sessions(&root, false, cx);
    assert!(plus("a", cx).is_none(), "where no session can be started");
    starts_sessions(&root, true, cx);
    click(plus("a", cx).expect("it starts a session"), cx);
    let wire = sent().expect("a session is started");
    assert_eq!(
        (&wire["type"], &wire["machine"], &wire["cwd"]),
        (&json!("session.launch"), &json!("m1"), &json!("/repo"))
    );
}

/// 4rtofl/Gasho.GPUI#852 (16): a group in the tree of a view has what it says, and no 「＋」.
#[test]
fn a_group_in_a_view_says_the_same_and_starts_nothing() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    has_sessions(&root, "idle", cx);
    starts_sessions(&root, true, cx);
    let view = in_bubble(&root, "p", cx);
    let tree = json!({"nodes": [saying("a", "/repo")], "fill": false});
    draws(&root, &sent().unwrap(), tree, cx);
    redraw(&root, cx);
    assert!(written.drew("薄い字"));
    let at = format!("plugin-group-{}", kept_by(&view, "a", cx));
    let (said, _) = tooltip::said_over(cx, at.leak()).expect("it says more under the pointer");
    assert_eq!(said, "/repo の説明");
    assert!(drawn_at(&root, "group-launch-a".into(), cx).is_none());
}

/// Alt+↑ puts a row over the one before it, as the app starts again too, until 「最後に使った順に戻す」.
#[gpui::test]
fn the_order_put_by_hand_stays_until_it_is_let_go(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s3", "s2", "s1"])]);
    let shown = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            plugin_list_ids(root, &SortList::Rows("a".into()), cx).unwrap()
        })
    };
    let of = |ids: [&str; 3]| ids.map(|id| key("m1", id));
    assert_eq!(shown(cx), of(["s3", "s2", "s1"]));
    assert!(drawn_at(&root, "order-reset".into(), cx).is_none());
    root.update(cx, |root, cx| {
        root.sidebar_view.as_mut(cx).focused = Some((SortList::Rows("a".into()), key("m1", "s1")));
        assert!(root.step_sorted(-1, cx));
    });
    assert_eq!(shown(cx), of(["s3", "s1", "s2"]));
    assert_eq!(
        sidebar(&root, cx).plugin_lists.lists["rewind"].sessions["a"],
        of(["s3", "s1", "s2"])
    );
    let reset = drawn_at(&root, "order-reset".into(), cx).expect("it can be let go");
    click(reset, cx);
    assert_eq!(shown(cx), of(["s3", "s2", "s1"]));
    assert!(sidebar(&root, cx).plugin_lists.lists.is_empty());
}

/// How many there are in the menu of the session `id`.
fn in_menu(root: &Entity<Root>, id: &str, cx: &VisualTestContext) -> usize {
    let menu = Menu::Session {
        machine: "m1".into(),
        session_id: id.into(),
    };
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => menu_actions(live, &menu).len(),
        _ => panic!("connected"),
    })
}

/// 4rtofl/Gasho.GPUI#845 (5): with `hideSessionTabs`, the other sessions have no tab over the session.
#[gpui::test]
fn the_other_sessions_have_no_tabs_while_the_list_hides_them(app: &mut TestAppContext) {
    let (root, cx, _) = listing(app, &[("a", &["s2", "s1"])]);
    for id in ["tab-s1", "tab-s2", "tabs-launch"] {
        assert!(drawn_at(&root, id.into(), cx).is_none(), "{id}");
    }
    assert!(drawn_at(&root, "tabs-history".into(), cx).is_some());
    // 「名前の変更…」, 「フォーク…」 and 「削除…」: there is no tab to pin.
    assert_eq!(in_menu(&root, "s1", cx), 3);
    let mut shows = rewind();
    shows["manifest"]["wasm"]["contributes"]["sessionCategories"][0]["hideSessionTabs"] = false.into();
    has(&root, json!([shows]), cx);
    for id in ["tab-s1", "tab-s2", "tabs-launch"] {
        assert!(drawn_at(&root, id.into(), cx).is_some(), "{id}");
    }
    assert_eq!(in_menu(&root, "s1", cx), 4);
}

/// 4rtofl/Gasho.GPUI#845 (6): a list that failed gives way to the worktrees, says so, and the plugin's page says why.
#[test]
fn a_list_that_failed_gives_way_to_the_worktrees_and_the_plugin_says_why() {
    let (written, mut app) = written();
    let (root, cx, sent) = waiting(&mut app);
    has_sessions(&root, "idle", cx);
    has(&root, json!([rewind()]), cx);
    answers(&root, &sent().unwrap(), Err("部分が落ちました"), cx);
    assert!(worktrees(&root, cx));
    assert!(
        written.drew("Session List Rewind の一覧を出せないので、worktree を並べています（理由はプラグインの画面に）。")
    );
    root.update(cx, |root, _| {
        let live = root.live_mut().unwrap();
        assert_eq!(
            plugin_list_trouble(live, "rewind").as_deref(),
            Some("サイドバーのセッションの一覧：部分が落ちました")
        );
    });
    // It can again.
    answers_again(&root, &sent, cx, &[("a", &["s2", "s1"])]);
    assert!(!worktrees(&root, cx) && row(&root, "s2", cx).is_some());
}

/// 4rtofl/Gasho.GPUI#845 (7): as the app starts, neither the worktrees nor the tabs show before the list shown last does.
#[gpui::test]
fn the_worktrees_do_not_show_before_the_list_shown_last(app: &mut TestAppContext) {
    let (root, cx, sent) = waiting(app);
    let last = ShownList {
        plugin: "rewind".into(),
        hide_tabs: true,
    };
    root.update(cx, |root, cx| {
        root.sidebar_view.as_mut(cx).plugin_lists.shown = Some(last.clone());
        root.keep_sidebar(cx);
    });
    // The part starts, and then runs.
    let mut starting = rewind();
    starting["hub"]["state"] = "stopped".into();
    has_sessions(&root, "idle", cx);
    has(&root, json!([starting]), cx);
    assert!(!worktrees(&root, cx) && drawn_at(&root, "tab-s2".into(), cx).is_none());
    has(&root, json!([rewind()]), cx);
    assert!(!worktrees(&root, cx) && drawn_at(&root, "tab-s2".into(), cx).is_none());
    answers(&root, &sent().unwrap(), Ok(groups(&[("a", &["s2", "s1"])])), cx);
    assert!(!worktrees(&root, cx) && row(&root, "s2", cx).is_some());
    assert_eq!(sidebar(&root, cx).plugin_lists.shown, Some(last));

    // Once the plugin is gone, it is waited for no more.
    has(&root, json!([]), cx);
    assert!(worktrees(&root, cx));
    assert_eq!(sidebar(&root, cx).plugin_lists.shown, None);
}

/// 4rtofl/Gasho.GPUI#852 (11): nor is the list asked for while the window is not seen: once, as it is seen again.
#[gpui::test]
fn the_list_is_not_asked_for_while_the_window_is_not_seen(app: &mut TestAppContext) {
    let (root, cx, sent) = listing(app, &[("今日", &["s1", "s2", "s3"])]);
    cx.simulate_visibility_change(gpui::WindowVisibility::Hidden);
    cx.executor().advance_clock(std::time::Duration::from_secs(11));
    cx.run_until_parked();
    let refresh = json!({"type": "plugin.view.refresh", "plugin": "rewind"});
    for _ in 0..3 {
        says(&root, refresh.clone(), cx);
    }
    assert_eq!(sent(), None);
    assert!(row(&root, "s1", cx).is_some());

    cx.simulate_visibility_change(gpui::WindowVisibility::Visible);
    cx.run_until_parked();
    let wire = sent().expect("the list is asked for");
    answers(&root, &wire, Ok(groups(&[("今日", &["s1", "s2", "s3"])])), cx);
    assert_eq!(sent(), None);
}

/// The sidebar lists the worktrees, saying that the list of the plugin cannot be shown; and `why`, for its detail.
fn gives_way(root: &Entity<Root>, written: &Written, why: &str, cx: &mut VisualTestContext) {
    assert!(worktrees(root, cx));
    assert!(
        written.drew("Session List Rewind の一覧を出せないので、worktree を並べています（理由はプラグインの画面に）。")
    );
    root.update(cx, |root, _| {
        let live = root.live_mut().unwrap();
        assert_eq!(
            plugin_list_trouble(live, "rewind"),
            Some(format!("サイドバーのセッションの一覧：{why}"))
        );
    });
}

/// 4rtofl/Gasho.GPUI#845 (6): a hub part that failed gives way to the worktrees at once, and the plugin's page says why.
#[test]
fn a_hub_part_that_failed_gives_way_to_the_worktrees() {
    let (written, mut app) = written();
    let (root, cx, sent) = waiting(&mut app);
    root.update(cx, |root, cx| {
        root.sidebar_view.as_mut(cx).plugin_lists.shown = Some(ShownList {
            plugin: "rewind".into(),
            hide_tabs: true,
        });
    });
    has_sessions(&root, "idle", cx);
    let mut failed = rewind();
    failed["hub"] = json!({"state": "failed", "error": "部分が落ちました"});
    has(&root, json!([failed]), cx);
    gives_way(&root, &written, "部分が落ちました", cx);
    assert!(drawn_at(&root, "tab-s2".into(), cx).is_some());
    assert_eq!(sent(), None, "it is not asked for");
    // It runs again.
    has(&root, json!([rewind()]), cx);
    answers(&root, &sent().unwrap(), Ok(groups(&[("a", &["s2", "s1"])])), cx);
    assert!(!worktrees(&root, cx) && row(&root, "s2", cx).is_some());
}

/// 4rtofl/Gasho.GPUI#845 (6), (7): a hub part that does not start is waited for, 15 seconds: the worktrees are listed
/// then, which is said, until it runs.
#[test]
fn a_hub_part_that_does_not_start_gives_way_to_the_worktrees() {
    let (written, mut app) = written();
    let (root, cx, sent) = waiting(&mut app);
    let last = ShownList {
        plugin: "rewind".into(),
        hide_tabs: true,
    };
    root.update(cx, |root, cx| {
        root.sidebar_view.as_mut(cx).plugin_lists.shown = Some(last.clone());
        root.keep_sidebar(cx);
    });
    has_sessions(&root, "idle", cx);
    let mut stopped = rewind();
    stopped["hub"]["state"] = "stopped".into();
    has(&root, json!([stopped]), cx);
    cx.executor().advance_clock(std::time::Duration::from_secs(10));
    assert!(!worktrees(&root, cx), "it may start yet");
    // Told of again meanwhile, it is not waited for anew.
    has(&root, json!([stopped]), cx);
    cx.executor().advance_clock(std::time::Duration::from_secs(5));
    gives_way(&root, &written, "まだ起動していません", cx);
    assert_eq!(sidebar(&root, cx).plugin_lists.shown, Some(last), "for the next start");
    // It runs.
    has(&root, json!([rewind()]), cx);
    answers(&root, &sent().unwrap(), Ok(groups(&[("a", &["s2", "s1"])])), cx);
    assert!(!worktrees(&root, cx) && row(&root, "s2", cx).is_some());
    // Stopped once more, it is waited for from then.
    has(&root, json!([stopped]), cx);
    assert!(!worktrees(&root, cx));
}
