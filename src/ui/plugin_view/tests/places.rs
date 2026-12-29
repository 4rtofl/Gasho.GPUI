// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The places of plugin API 2.2 in a window (4rtofl/Gasho.GPUI#852), as gasho-web's `test/plugin-places.test.tsx`: the
//! header over a session, the tabs a plugin lists for a worktree, and the buttons of the panels. The plugins' parts are
//! answered for by the test.

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_views::PagePlace;
use gpui::WindowVisibility;

use super::super::super::SidePanel;
use super::*;

/// The plugin `id` for plugin API 2.2, whose daemon part, running on m1, has `contributes`.
fn kit(id: &str, contributes: Value) -> Value {
    let mut plugin = a_plugin(id, on_m1());
    plugin["manifest"]["wasm"]["api"] = json!("2.2");
    plugin["manifest"]["wasm"]["contributes"] = contributes;
    plugin
}

fn header_kit() -> Value {
    kit("kit", json!({"sessionHeader": [{"id": "session-header"}]}))
}

/// The working server m1, with the sessions s1 in /repo, of which `more`, and s2 in /other.
fn m1(more: Value) -> Value {
    let mut s1 = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true, "startedAt": 1});
    s1.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    json!({"id": "m1", "name": "box", "connected": true, "daemonVersion": "1.0.0", "sessions": [
        s1, {"sessionId": "s2", "cwd": "/other", "status": "idle", "managed": true, "startedAt": 2}]})
}

/// [`window`] on the session s1 of [`m1`], with `plugins`.
fn screen(
    app: &mut TestAppContext,
    more: Value,
    plugins: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx, sent) = window(app);
    tells(&root, m1(more), cx);
    has(&root, plugins, cx);
    (root, cx, sent)
}

/// gasho-hub tells of the working server `machine`, as before its first snapshot: after it, the app icon's badge follows the
/// sessions, over a D-Bus connection whose thread the scheduler of the tests does not allow.
fn tells(root: &Entity<Root>, machine: Value, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.live_mut().unwrap().machines.received = false;
        root.ws_event(hub_event(json!({"type": "machine", "machine": machine})), cx);
        root.live_mut().unwrap().machines.received = true;
    });
    cx.run_until_parked();
}

/// gasho-hub tells of `plugins`.
fn has(root: &Entity<Root>, plugins: Value, cx: &mut VisualTestContext) {
    says(root, json!({"type": "plugins", "plugins": plugins}), cx);
    redraw(root, cx);
}

fn refresh(root: &Entity<Root>, cx: &mut VisualTestContext) {
    says(
        root,
        json!({"type": "plugin.view.refresh", "plugin": "kit", "machine": "m1"}),
        cx,
    );
}

/// The place asked for next, which is `place`.
fn read(sent: &impl Fn() -> Option<Value>, place: &str) -> Value {
    let wire = sent().expect("a place is asked for");
    assert_eq!(
        (&wire["type"], &wire["place"]),
        (&json!("plugin.view.contributions"), &json!(place)),
        "{wire}"
    );
    wire
}

/// Answers what `wire` asked for with `tree`.
fn gives(root: &Entity<Root>, wire: &Value, tree: Value, cx: &mut VisualTestContext) {
    let message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 1, "tree": tree});
    says(root, message, cx);
    redraw(root, cx);
}

fn bounds(selector: &str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

fn click(root: &Entity<Root>, selector: &str, cx: &mut VisualTestContext) {
    let at = bounds(selector, cx).unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(root, cx);
}

/// What the plugin kit added to the place `slot`, as it is held.
fn added(root: &Entity<Root>, slot: &str, cx: &mut VisualTestContext) -> Entity<PluginView> {
    root.update(cx, |root, cx| {
        let views = &root.live_mut().unwrap().plugin_views;
        let view = views.all().find(|view| view.read(cx).key.slot == slot);
        view.expect("it is asked for").clone()
    })
}

fn one(button: Value) -> Value {
    json!({"nodes": [button]})
}

/// 4rtofl/Gasho.GPUI#852 (1): a plugin's buttons are in the header over the session, their events tell the place, and
/// they are read again as the plugin says so.
#[test]
fn what_a_plugin_adds_to_the_header_is_pressed_and_read_again() {
    let (written, mut app) = written();
    let (root, cx, sent) = screen(&mut app, json!({}), json!([header_kit()]));
    let wire = read(&sent, "session-header");
    assert_eq!(
        (&wire["plugin"], &wire["machine"], &wire["sessionId"]),
        (&json!("kit"), &json!("m1"), &json!("s1"))
    );
    assert_eq!(wire["app"]["kind"], "gpui");
    assert!(wire.get("worktree").is_none() && wire.get("instance").is_none());
    assert!(bounds("meta-plugin-kit", cx).is_none(), "nothing until it is there");
    gives(&root, &wire, one(button("取り込む", "pull")), cx);
    assert!(written.drew("取り込む"));
    let (repo, header) = (bounds("meta-repo", cx).unwrap(), bounds("meta-plugin-kit", cx).unwrap());
    assert!(header.left() > repo.right(), "after the rest of the header");
    let bar = bounds("session-header", cx).unwrap();
    assert!(
        header.size.width < bar.size.width / 2.,
        "as wide as its button: {header:?}"
    );

    let view = added(&root, "session-header", cx);
    let at = control(&view, "button", "pull", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    let event = sent().unwrap();
    assert_eq!(
        (&event["type"], &event["place"], &event["sessionId"], &event["machine"]),
        (
            &json!("plugin.view.event"),
            &json!("session-header"),
            &json!("s1"),
            &json!("m1")
        )
    );
    assert_eq!(event["event"]["action"], "pull");
    assert!(event.get("instance").is_none());
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": event["requestId"]}),
        cx,
    );
    assert_eq!(sent(), None);

    refresh(&root, cx);
    written.clear();
    gives(
        &root,
        &read(&sent, "session-header"),
        one(button("取り込んだ", "pull")),
        cx,
    );
    assert!(written.drew("取り込んだ") && !written.drew("取り込む"));
    // An empty tree has no room, and says nothing.
    refresh(&root, cx);
    gives(&root, &read(&sent, "session-header"), json!({"nodes": []}), cx);
    assert!(bounds("meta-plugin-kit", cx).is_none());
}

/// 4rtofl/Gasho.GPUI#852 (1): it is asked for the session on the screen alone, again as its state changes and not as it
/// was only used; and stays while the working server is away.
///
/// 4rtofl/Gasho.GPUI#853 (12): it does not say that the working server is away, as the conversation does.
#[test]
fn the_header_is_read_again_as_the_session_s_state_changes() {
    let (written, mut app) = written();
    let (root, cx, sent) = screen(&mut app, json!({}), json!([header_kit()]));
    gives(&root, &read(&sent, "session-header"), one(button("前", "a")), cx);
    tells(&root, m1(json!({"lastActivityAt": 5})), cx);
    assert_eq!(sent(), None);
    tells(&root, m1(json!({"status": "busy", "lastActivityAt": 6})), cx);
    gives(&root, &read(&sent, "session-header"), one(button("後", "a")), cx);

    let mut away = m1(json!({"status": "busy"}));
    away["connected"] = json!(false);
    tells(&root, away, cx);
    let mut offline = header_kit();
    offline["daemon"] = json!({"m1": {"state": "offline"}});
    written.clear();
    has(&root, json!([offline]), cx);
    assert!(bounds("meta-plugin-kit", cx).is_some());
    for said in [
        "working server がオフラインです。",
        "working server がオフラインです。つながると、続きから使えます。",
    ] {
        assert!(!written.drew(said), "{said}");
    }
    tells(&root, m1(json!({"status": "busy"})), cx);
    has(&root, json!([header_kit()]), cx);
    gives(&root, &read(&sent, "session-header"), one(button("また", "a")), cx);

    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    assert!(
        bounds("meta-plugin-kit", cx).is_none(),
        "the other session's is not here"
    );
    let wire = read(&sent, "session-header");
    assert_eq!(wire["sessionId"], "s2");
    gives(&root, &wire, one(button("s2 の", "a")), cx);
    assert!(bounds("meta-plugin-kit", cx).is_some());
    // As it cannot be read, there is nothing, nor why.
    refresh(&root, cx);
    let wire = read(&sent, "session-header");
    let failed = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "error": "だめでした"});
    says(&root, failed, cx);
    redraw(&root, cx);
    assert!(bounds("meta-plugin-kit", cx).is_none());
    has(&root, json!([]), cx);
    root.update(cx, |root, _| {
        assert_eq!(root.live_mut().unwrap().plugin_views.all().count(), 0);
    });
}

fn worktree_tab(label: &str, tab: &str) -> Value {
    json!({"part": {"tag": "worktree-tab", "val": {"view": "board", "params": [["tab", tab]], "label": label,
        "badge": "3"}}})
}

/// 4rtofl/Gasho.GPUI#852 (2): the tabs a plugin lists for a worktree open its view, are marked while it is open, and go
/// as it leaves them out.
#[test]
fn the_tabs_a_plugin_lists_for_a_worktree_open_its_view_and_are_marked() {
    let (written, mut app) = written();
    let tabs_kit = kit(
        "kit",
        json!({"worktreeTabs": [{"id": "worktree-tabs"}], "worktreeView": [{"id": "board"}]}),
    );
    let (root, cx, sent) = screen(&mut app, json!({}), json!([tabs_kit]));
    let wire = read(&sent, "worktree-tabs");
    assert_eq!((&wire["machine"], &wire["worktree"]), (&json!("m1"), &json!("/repo")));
    assert!(wire.get("sessionId").is_none());
    let both = json!({"nodes": [worktree_tab("カンバン", "a"), worktree_tab("一覧", "b")]});
    gives(&root, &wire, both, cx);
    assert!(written.drew("カンバン") && written.drew("一覧") && written.drew("3"));
    let (a, b) = ("tab-plugin-kit-board-tab=a", "tab-plugin-kit-board-tab=b");
    assert!(bounds(a, cx).unwrap().left() > bounds("tab-s1", cx).unwrap().right());
    let marked = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| match &root.screen {
            Screen::Connected(live) => super::super::panels::tabs_of(live).and_then(|(.., open)| open.cloned()),
            _ => None,
        })
    };
    assert_eq!(marked(&root, cx), None);

    click(&root, a, cx);
    let open = PluginAt {
        plugin: "kit".into(),
        id: "board".into(),
        params: [("tab".to_owned(), "a".to_owned())].into(),
    };
    assert_eq!(marked(&root, cx), Some(open));
    let view = sent().unwrap();
    assert_eq!(
        (&view["type"], &view["view"]["id"], &view["view"]["params"]),
        (&json!("plugin.view.render"), &json!("board"), &json!({"tab": "a"}))
    );
    draws(&root, &view, tree("板", &[]), cx);
    // The same worktree's: they are not asked for again.
    assert_eq!(sent(), None);
    assert!(bounds(a, cx).is_some() && bounds(b, cx).is_some());

    refresh(&root, cx);
    // The view is drawn again too.
    let asked = [sent().unwrap(), sent().unwrap()];
    let again = asked.iter().find(|wire| wire["place"] == "worktree-tabs").unwrap();
    gives(&root, again, json!({"nodes": [worktree_tab("一覧", "b")]}), cx);
    assert!(bounds(a, cx).is_none() && bounds(b, cx).is_some());
}

/// 4rtofl/Gasho.GPUI#852 (11): while the window is not seen, what the plugins add is not asked for, whatever they say, and
/// stays as it was; seen again, it is asked for once.
#[gpui::test]
fn what_a_plugin_adds_is_not_asked_for_while_the_window_is_not_seen(app: &mut TestAppContext) {
    let both = json!({"sessionHeader": [{"id": "session-header"}], "worktreeTabs": [{"id": "worktree-tabs"}],
        "worktreeView": [{"id": "board"}]});
    let (root, cx, sent) = screen(app, json!({}), json!([kit("kit", both)]));
    let answered = |label: &str, cx: &mut VisualTestContext| {
        // In either order.
        let asked = [sent().unwrap(), sent().unwrap()];
        for (place, given) in [
            ("session-header", button(label, "a")),
            ("worktree-tabs", worktree_tab(label, "a")),
        ] {
            let wire = asked.iter().find(|wire| wire["place"] == place).expect(place);
            assert_eq!(wire["type"], "plugin.view.contributions");
            gives(&root, wire, one(given), cx);
        }
        assert_eq!(sent(), None);
    };
    answered("前", cx);
    cx.simulate_visibility_change(WindowVisibility::Hidden);
    cx.executor().advance_clock(Duration::from_secs(11));
    cx.run_until_parked();
    for _ in 0..3 {
        refresh(&root, cx);
    }
    tells(&root, m1(json!({"status": "busy"})), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None);
    assert!(bounds("meta-plugin-kit", cx).is_some() && bounds("tab-plugin-kit-board-tab=a", cx).is_some());

    cx.simulate_visibility_change(WindowVisibility::Visible);
    cx.run_until_parked();
    answered("後", cx);
    refresh(&root, cx);
    answered("また", cx);
}

/// 4rtofl/Gasho.GPUI#852 (5): a page with the layout "full" is as wide as the screen, inside the margins of any page, and
/// has not its label over it, which shows while the view has nothing in it.
#[gpui::test]
fn a_full_page_is_as_wide_as_the_screen_inside_its_margins(app: &mut TestAppContext) {
    let pages =
        json!({"page": [{"id": "wide", "label": "広い", "layout": "full"}, {"id": "plain", "label": "ふつう"}]});
    let (root, cx, sent) = screen(app, json!({}), json!([kit("kit", pages)]));
    let open = |id: &str, tree: Value, cx: &mut VisualTestContext| {
        let place = PagePlace {
            plugin: "kit".into(),
            page: id.into(),
            ..PagePlace::default()
        };
        // Opened anew, though it is the one open.
        for route in [Route::Home, Route::Plugin(place)] {
            root.update(cx, |root, cx| root.go(route, cx));
            redraw(&root, cx);
        }
        let wire = loop {
            let wire = sent().expect("the page is asked for");
            if wire["type"] == "plugin.view.render" {
                break wire;
            }
        };
        draws(&root, &wire, tree, cx);
        redraw(&root, cx);
        (bounds("plugin-page", cx).unwrap(), bounds("plugin-page-title", cx))
    };
    // Where the button that is all of the view is.
    let of_view = |cx: &mut VisualTestContext| {
        let view = root.update(cx, |root, _| {
            root.live_mut().unwrap().plugin_views.all().next().unwrap().clone()
        });
        control(&view, "button", "a", cx)
    };
    cx.simulate_resize(size(px(2000.), px(900.)));
    let (page, title) = open("wide", one(button("いっぱい", "a")), cx);
    assert_eq!(of_view(cx).origin, page.origin + point(px(24.), px(24.)));
    assert_eq!(title, None);
    let (page, title) = open("plain", one(button("ふつうの", "a")), cx);
    let view = of_view(cx);
    assert!(
        view.left() > page.left() + px(100.),
        "in the middle: {view:?} in {page:?}"
    );
    assert!(view.top() > title.unwrap().bottom());
    cx.simulate_resize(size(px(600.), px(900.)));
    let (page, _) = open("wide", one(button("せまい", "a")), cx);
    assert_eq!(of_view(cx).origin, page.origin + point(px(16.), px(16.)));
    let (_, title) = open("wide", json!({"nodes": []}), cx);
    assert!(title.is_some());
}

const GITHUB: &str = "https://github.com/4rtofl/demo";

fn github() -> Value {
    json!({"owner": "4rtofl", "repo": "demo", "name": "demo", "url": GITHUB})
}

fn panels_kit() -> Value {
    kit(
        "kit",
        json!({"sessionPanel": [
            {"id": "late", "label": "あと", "order": 900},
            {"id": "list", "label": "PR", "order": 100, "title": "Pull request の一覧", "when": "github",
                "opens": "item"},
            {"id": "item"},
            {"id": "plain", "label": "なか"},
        ]}),
    )
}

/// The buttons and the items over the session that are drawn, of `ids`, from left to right.
fn over(ids: &[&str], cx: &mut VisualTestContext) -> Vec<String> {
    let mut there: Vec<_> = (ids.iter())
        .filter_map(|id| Some((bounds(id, cx)?, (*id).to_owned())))
        .collect();
    // In the order they are read: those of a line are in the middle of it, whatever their heights.
    there.sort_by(|(a, _), (b, _)| {
        let (a, b) = (a.center(), b.center());
        let apart = f32::from(a.y - b.y);
        if apart.abs() > 8. {
            apart.total_cmp(&0.)
        } else {
            f32::from(a.x).total_cmp(&f32::from(b.x))
        }
    });
    there.into_iter().map(|(_, id)| id).collect()
}

/// 4rtofl/Gasho.GPUI#852 (3): the buttons of the panels are among Gasho's own by their order; one for GitHub is over a
/// session of a repository there alone, and one is lit while the panel it opens is.
#[gpui::test]
fn the_buttons_of_the_panels_go_by_their_order_and_their_when(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({"github": github()}), json!([panels_kit()]));
    let ids = [
        "meta-plugin-kit-late",
        "meta-files",
        "meta-plugin-kit-plain",
        "meta-repo",
        "meta-plugin-kit-list",
        "meta-plugin-kit-item",
    ];
    assert_eq!(
        over(&ids, cx),
        [
            "meta-repo",
            "meta-plugin-kit-list",
            "meta-files",
            "meta-plugin-kit-plain",
            "meta-plugin-kit-late"
        ]
    );
    tells(&root, m1(json!({})), cx);
    redraw(&root, cx);
    assert_eq!(
        over(&ids, cx),
        [
            "meta-repo",
            "meta-files",
            "meta-plugin-kit-plain",
            "meta-plugin-kit-late"
        ]
    );
    // A folder that holds a repository on GitHub counts as one.
    let repos = json!([{"path": "app", "github": github()}, {"path": "lib"}]);
    tells(&root, m1(json!({"repos": repos})), cx);
    redraw(&root, cx);
    assert!(bounds("meta-plugin-kit-list", cx).is_some());
}

/// 4rtofl/Gasho.GPUI#852 (3): the button whose `opens` is the panel open is lit; pressed, it goes to its own.
#[gpui::test]
fn the_button_of_a_panel_that_opens_another_is_lit_while_that_is_open(app: &mut TestAppContext) {
    let (root, cx, _) = screen(app, json!({"github": github()}), json!([panels_kit()]));
    let at = |id: &str| PluginAt {
        plugin: "kit".into(),
        id: id.into(),
        params: Default::default(),
    };
    let lit = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                panic!()
            };
            let (machine, session) = live.open_session().unwrap();
            super::super::panels::lit(live, machine, session, &root.panel)
        })
    };
    assert!(lit(cx).is_empty());
    root.update(cx, |root, cx| root.open_panel(SidePanel::Plugin(at("item")), cx));
    redraw(&root, cx);
    assert_eq!(lit(cx), ["list"]);
    click(&root, "meta-plugin-kit-list", cx);
    assert_eq!(
        root.read_with(cx, |root, _| root.panel.clone()),
        SidePanel::Plugin(at("list"))
    );
    assert_eq!(lit(cx), ["list"]);
}

/// 4rtofl/Gasho.GPUI#852 (4): the button of a panel for some agents is over their sessions alone, one of no agent being
/// Claude Code's; the panel opens beside any.
#[gpui::test]
fn the_buttons_of_the_panels_for_an_agent_are_over_its_sessions_alone(app: &mut TestAppContext) {
    let agents = |api: &str| {
        let mut plugin = kit(
            "kit",
            json!({"sessionPanel": [
                {"id": "a", "label": "A", "agents": ["claude"]},
                {"id": "b", "label": "B", "agents": ["codex"]},
                {"id": "c", "label": "C", "agents": ["claude", "antigravity"], "when": "github"},
                {"id": "d", "label": "D", "agents": "codex"},
                {"id": "e", "label": "E", "agents": ["codex", 5]},
                {"id": "f", "label": "F"},
            ]}),
        );
        plugin["manifest"]["wasm"]["api"] = json!(api);
        json!([plugin])
    };
    let (root, cx, sent) = screen(app, json!({}), agents("2.2"));
    let ids = ["a", "b", "c", "d", "e", "f"].map(|id| format!("meta-plugin-kit-{id}"));
    let shown = |cx: &mut VisualTestContext| -> String {
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        (over(&ids, cx).iter()).filter_map(|id| id.chars().last()).collect()
    };
    for (more, expected) in [
        (json!({}), "adef"),
        (json!({"agent": "claude", "github": github()}), "acdef"),
        (json!({"agent": "codex", "github": github()}), "bdef"),
        (json!({"agent": "antigravity", "github": github()}), "cdef"),
    ] {
        tells(&root, m1(more.clone()), cx);
        redraw(&root, cx);
        assert_eq!(shown(cx), expected, "{more}");
    }

    tells(&root, m1(json!({})), cx);
    let b = PluginAt {
        plugin: "kit".into(),
        id: "b".into(),
        params: Default::default(),
    };
    root.update(cx, |root, cx| root.open_panel(SidePanel::Plugin(b.clone()), cx));
    redraw(&root, cx);
    assert_eq!(sent().unwrap()["view"]["id"], "b");
    assert_eq!(root.read_with(cx, |root, _| root.panel.clone()), SidePanel::Plugin(b));
    // Before 2.2, there are no such buttons: they are over any session.
    has(&root, agents("2.1"), cx);
    assert_eq!(shown(cx), "abcdef");
}

/// 4rtofl/Gasho.GPUI#852 (4): a panel goes on beside another session where its button is over that one too: not to one of
/// another agent or of no repository on GitHub, nor to one that is not told of yet. Before 2.2 it does as before.
#[gpui::test]
fn a_panel_goes_on_beside_the_sessions_its_button_is_over(app: &mut TestAppContext) {
    let panels = |api: &str| {
        let mut plugin = kit(
            "kit",
            json!({"sessionPanel": [{"id": "claude", "label": "A", "agents": ["claude"]},
                {"id": "github", "label": "B", "when": "github"}, {"id": "any", "label": "C"}]}),
        );
        plugin["manifest"]["wasm"]["api"] = json!(api);
        json!([plugin])
    };
    let (root, cx, _) = screen(app, json!({"github": github()}), panels("2.2"));
    let sessions = |s2: Value| {
        let mut machine = m1(json!({"github": github()}));
        machine["sessions"][1]
            .as_object_mut()
            .unwrap()
            .extend(s2.as_object().unwrap().clone());
        machine
    };
    let goes_on = |id: &str, to: &str, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
        redraw(&root, cx);
        let panel = SidePanel::Plugin(PluginAt {
            plugin: "kit".into(),
            id: id.into(),
            params: Default::default(),
        });
        root.update(cx, |root, cx| {
            root.open_panel(panel.clone(), cx);
            root.open_session("m1", to, cx);
        });
        redraw(&root, cx);
        root.read_with(cx, |root, _| root.panel == panel)
    };
    for (s2, on) in [
        (json!({"agent": "codex"}), [false, false, true]),
        (json!({"agent": "claude"}), [true, false, true]),
        (json!({"agent": "codex", "github": github()}), [false, true, true]),
    ] {
        tells(&root, sessions(s2.clone()), cx);
        assert_eq!(["claude", "github", "any"].map(|id| goes_on(id, "s2", cx)), on, "{s2}");
    }
    assert!(!goes_on("any", "s9", cx), "started just now");

    has(&root, panels("2.1"), cx);
    tells(&root, sessions(json!({"agent": "codex"})), cx);
    assert_eq!(["claude", "github", "any"].map(|id| goes_on(id, "s2", cx)), [true; 3]);
}

/// 4rtofl/Gasho.GPUI#852 (8): the buttons of a plugin for a plugin API before 2.2 are at the end of the header, and it
/// adds nothing to it.
#[gpui::test]
fn the_buttons_of_a_plugin_before_2_2_stay_at_the_end_of_the_header(app: &mut TestAppContext) {
    let mut old = kit(
        "old",
        json!({"sessionPanel": [{"id": "a", "label": "なか", "order": 100, "when": "github", "title": "x"}],
            "sessionHeader": [{"id": "session-header"}]}),
    );
    old["manifest"]["wasm"]["api"] = json!("2.1");
    let new = kit(
        "new",
        json!({"sessionPanel": [{"id": "b", "label": "あと", "order": 1200}]}),
    );
    let (_, cx, sent) = screen(app, json!({}), json!([old, new]));
    let ids = ["meta-plugin-old-a", "meta-files", "meta-plugin-new-b"];
    assert_eq!(over(&ids, cx), ["meta-files", "meta-plugin-new-b", "meta-plugin-old-a"]);
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#1069 (7): the buttons of the panels of a group (plugin API 2.3) are on their own over a session, in
/// the order they are in without it.
#[gpui::test]
fn the_buttons_of_a_group_are_on_their_own_in_the_header(app: &mut TestAppContext) {
    let plugins = |grouped: bool| {
        let of = |id: &str, mut panels: Value| {
            let mut contributes = json!({});
            if grouped {
                for panel in panels.as_array_mut().unwrap() {
                    panel["group"] = json!("github");
                }
                contributes["sessionPanelGroups"] = json!([{"id": "github", "label": "GitHub", "order": 1}]);
            }
            contributes["sessionPanel"] = panels;
            let mut plugin = kit(id, contributes);
            plugin["manifest"]["wasm"]["api"] = json!("2.3");
            plugin
        };
        json!([
            of(
                "github",
                json!([{"id": "actions", "label": "Actions", "order": 900}, {"id": "projects", "label": "Projects"}])
            ),
            of(
                "git",
                json!([{"id": "issues", "label": "Issues", "order": 100}, {"id": "pulls", "label": "PR"}])
            ),
        ])
    };
    let ids = [
        "meta-files",
        "meta-plugin-github-actions",
        "meta-plugin-github-projects",
        "meta-plugin-git-issues",
        "meta-plugin-git-pulls",
    ];
    let (root, cx, _) = screen(app, json!({}), plugins(false));
    let before = over(&ids, cx);
    assert_eq!(
        before,
        [
            "meta-plugin-git-issues",
            "meta-files",
            "meta-plugin-git-pulls",
            "meta-plugin-github-projects",
            "meta-plugin-github-actions"
        ]
    );
    has(&root, plugins(true), cx);
    assert_eq!(over(&ids, cx), before);
}
