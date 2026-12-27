// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages, the panels beside them and the settings of plugins in a window (4rtofl/Gasho.GPUI#843), their parts
//! answered for by the test.

use std::collections::BTreeMap;

use gasho_gpui::plugin_views::PagePlace;

use super::super::super::dialogs::Dialog;
use super::super::super::sidebar::items;
use super::super::super::trail::Way;
use super::super::super::window_controls::{self, HEIGHT};
use super::super::super::{Command, Live};
use super::*;

const BOARD: &str = "plugin:kanban:board";

/// The plugin kanban, with the page board, the panel card and a view of its settings, drawn by its hub part.
pub(super) fn kanban() -> Value {
    json!({"id": "kanban", "enabled": true, "hub": {"state": "running"}, "manifest": {"id": "kanban",
        "name": "かんばん", "version": "1.0.0", "api": "1.21", "wasm": {"api": "2.0", "hub": "hub.wasm", "contributes": {
            "page": [{"id": "board", "label": "ボード", "icon": "house"}, {"id": "hidden-page"}],
            "pagePanel": [{"id": "card", "label": "カード"}],
            "settings": [{"id": "settings"}]}}}})
}

/// The plugin logs, whose page all its daemon part draws, on the working servers as `machines` says.
fn logs(machines: &str) -> Value {
    let on = json!({"state": "running", "wasm": true});
    json!({"id": "logs", "enabled": true, "daemon": {"m1": on, "m2": on}, "manifest": {"id": "logs", "name": "ログ",
        "version": "1.0.0", "api": "1.21", "wasm": {"api": "2.0", "daemon": "daemon.wasm", "contributes": {
            "page": [{"id": "all", "label": "ログ", "machines": machines}]}}}})
}

/// The window on the session s1, with `plugins`.
pub(super) fn with(
    app: &mut TestAppContext,
    plugins: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx, sent) = window(app);
    says(&root, json!({"type": "plugins", "plugins": plugins}), cx);
    redraw(&root, cx);
    (root, cx, sent)
}

fn live(root: &mut Root) -> &mut Live {
    root.live_mut().expect("the tests' window is connected")
}

fn params(of: &[(&str, &str)]) -> BTreeMap<String, String> {
    of.iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

pub(super) fn page(plugin: &str, page: &str, of: &[(&str, &str)]) -> Route {
    Route::Plugin(PagePlace {
        plugin: plugin.into(),
        page: page.into(),
        params: params(of),
        panel: None,
    })
}

pub(super) fn go(root: &Entity<Root>, route: Route, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.go(route, cx));
    redraw(root, cx);
}

/// The render asked for next, past the views told to close.
pub(super) fn render(sent: &impl Fn() -> Option<Value>) -> Value {
    loop {
        let wire = sent().expect("a view is asked for");
        if wire["type"] == "plugin.view.render" {
            return wire;
        }
    }
}

/// The view drawn by the render `wire`.
pub(super) fn view_of(root: &Entity<Root>, wire: &Value, cx: &mut VisualTestContext) -> Entity<PluginView> {
    let instance = wire["instance"].as_str().unwrap().to_owned();
    root.update(cx, |root, _| live(root).plugin_views.get(&instance).unwrap().clone())
}

/// Presses the button `action` of the view `wire` asked for, whose handler asks `screen` of the screen.
fn asks(
    root: &Entity<Root>,
    wire: &Value,
    screen: Value,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
) {
    draws(root, wire, tree("画面", &[button("押す", "go")]), cx);
    redraw(root, cx);
    let view = view_of(root, wire, cx);
    let at = control(&view, "button", "go", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    let event = loop {
        let wire = sent().expect("the button's event is sent");
        if wire["type"] == "plugin.view.event" {
            break wire;
        }
    };
    says(
        root,
        json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": screen}),
        cx,
    );
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#843 (1): a plugin with a page has an item in the sidebar, which opens the page with its tree. A
/// page with no label has none.
#[test]
fn a_plugin_s_page_opens_from_its_item_in_the_sidebar() {
    let (written, mut app) = written();
    let (root, cx, sent) = with(&mut app, json!([kanban()]));
    let ids = root.update(cx, |root, _| {
        items::first(live(root)).iter().map(|item| item.id).collect::<Vec<_>>()
    });
    assert_eq!(ids, ["home", BOARD, "devices", "plugins", "automations"]);
    let item = cx.debug_bounds("nav-plugin:kanban:board").expect("its item is drawn");
    cx.simulate_click(item.center(), Modifiers::none());
    redraw(&root, cx);
    let wire = render(&sent);
    assert_eq!(
        (&wire["plugin"], &wire["view"]["slot"], &wire["view"]["id"]),
        (&json!("kanban"), &json!("page"), &json!("board"))
    );
    draws(&root, &wire, tree("今日の札", &[]), cx);
    redraw(&root, cx);
    assert!(written.drew("今日の札"));
    let drawn = cx.debug_bounds("plugin-page").expect("the page is drawn");
    let view = cx.update(|_, cx| view_bounds(&root, cx));
    assert!(drawn.contains(&view.center()), "{view:?} in {drawn:?}");
}

/// Where the first view open was drawn.
fn view_bounds(root: &Entity<Root>, cx: &App) -> Bounds<Pixels> {
    let Screen::Connected(live) = &root.read(cx).screen else {
        panic!("expected connected screen");
    };
    let view = live.plugin_views.all().next().expect("a view is open").read(cx);
    view.scroll.bounds()
}

/// 4rtofl/Gasho.GPUI#843 (2): the item is where gasho-hub keeps it, by gasho-web's id, among the others, and in
/// 「その他のツール」 while it is hidden.
#[gpui::test]
fn a_plugin_s_item_is_in_the_order_gasho_hub_keeps(app: &mut TestAppContext) {
    let (root, cx, _) = with(app, json!([kanban()]));
    let shown = |kept: Value, cx: &mut VisualTestContext| {
        root.update(cx, |root, _| {
            live(root).machines.server = Some(serde_json::from_value(json!({"sidebarItems": kept})).unwrap());
            let items = items::items(live(root));
            let ids = |items: &[items::Item]| items.iter().map(|item| item.id).collect::<Vec<_>>();
            (ids(&items.shown), ids(&items.hidden))
        })
    };
    let order = ["devices", BOARD, "home", "plugins", "automations"];
    assert_eq!(
        shown(json!({"order": order, "hidden": []}), cx),
        (order.to_vec(), vec![])
    );
    assert_eq!(
        shown(json!({"order": order, "hidden": [BOARD]}), cx),
        (vec!["devices", "home", "plugins", "automations"], vec![BOARD])
    );
}

/// 4rtofl/Gasho.GPUI#843 (3): ⌘K lists the page, which opens it.
#[gpui::test]
fn the_palette_opens_a_plugin_s_page(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    root.update_in(cx, |root, window, cx| {
        root.toggle_palette(window, cx);
        let row = root.palette_rows(cx, |entries, rows| {
            rows.iter()
                .position(|row| entries[*row].command == Command::Go(page("kanban", "board", &[])))
        });
        root.run_palette_row(row.expect("the page is listed"), window, cx);
    });
    redraw(&root, cx);
    assert_eq!(render(&sent)["view"]["id"], "board");
}

/// 4rtofl/Gasho.GPUI#843 (4): `open-page` opens the page with its params, and back goes to the page before, with its
/// own.
#[gpui::test]
fn open_page_opens_a_page_with_its_params_and_back_goes_to_the_one_before(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, page("kanban", "board", &[("n", "1")]), cx);
    let first = render(&sent);
    assert_eq!(first["view"]["params"], json!({"n": "1"}));
    let open = json!([{"type": "open-page", "page": "board", "params": {"n": "2"}}]);
    asks(&root, &first, open, &sent, cx);
    let second = render(&sent);
    assert_eq!(second["view"]["params"], json!({"n": "2"}));
    assert_ne!(second["instance"], first["instance"]);
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    redraw(&root, cx);
    assert_eq!(render(&sent)["view"]["params"], json!({"n": "1"}));
    root.update(cx, |root, cx| root.travel(Way::Forward, cx));
    redraw(&root, cx);
    assert_eq!(render(&sent)["view"]["params"], json!({"n": "2"}));
}

/// 4rtofl/Gasho.GPUI#843 (5): `open-panel` asked for by a page opens the panel at its right; in a narrow window, the
/// panel alone, and closing it goes back to the page.
#[gpui::test]
fn a_page_s_panel_is_beside_it_or_alone_in_a_narrow_window(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, page("kanban", "board", &[]), cx);
    let open = |params: Value| json!([{"type": "open-panel", "panel": "card", "params": params}]);
    let board = render(&sent);
    asks(&root, &board, open(json!({"n": "1"})), &sent, cx);
    let card = loop {
        let wire = render(&sent);
        if wire["view"]["slot"] == "page-panel" {
            break wire;
        }
    };
    assert_eq!(
        (&card["view"]["id"], &card["view"]["params"]),
        (&json!("card"), &json!({"n": "1"}))
    );
    let (beside, panel) = (
        cx.debug_bounds("plugin-page").expect("the page stays"),
        cx.debug_bounds("plugin-page-panel").expect("its panel is drawn"),
    );
    assert_eq!(beside.right(), panel.left());
    assert_eq!(panel.right(), px(1400.));

    cx.simulate_resize(size(px(600.), px(900.)));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-page").is_none(), "the panel alone");
    let alone = cx.debug_bounds("plugin-page-panel").expect("its panel is drawn");
    assert_eq!((alone.left(), alone.right()), (px(0.), px(600.)));
    let back = cx.debug_bounds("top-bar-back").expect("the button back to the page");
    cx.simulate_click(back.center(), Modifiers::none());
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-page").is_some() && cx.debug_bounds("plugin-page-panel").is_none());

    // Esc closes it too, and its own `close-panel`; `replace-panel` leaves no place to go back to.
    cx.simulate_resize(size(px(1400.), px(900.)));
    let panel_now = |cx: &mut VisualTestContext| {
        root.update(cx, |root, _| match &live(root).route {
            Route::Plugin(place) => place.panel.clone().map(|panel| panel.params),
            route => panic!("not on the page: {route:?}"),
        })
    };
    let ask = |root: &Entity<Root>, screen: Value, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            let from = live(root).plugin_views.all().next().unwrap().read(cx).key.clone();
            root.do_on_screen(&from, screen.as_array().unwrap(), cx);
        });
        redraw(root, cx);
    };
    ask(&root, open(json!({"n": "2"})), cx);
    assert_eq!(panel_now(cx), Some(params(&[("n", "2")])));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert_eq!(panel_now(cx), None);
    ask(&root, open(json!({"n": "3"})), cx);
    ask(
        &root,
        json!([{"type": "replace-panel", "panel": "card", "params": {"n": "4"}}]),
        cx,
    );
    assert_eq!(panel_now(cx), Some(params(&[("n", "4")])));
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    assert_eq!(panel_now(cx), None);
    root.update(cx, |root, cx| root.travel(Way::Forward, cx));
    assert_eq!(panel_now(cx), Some(params(&[("n", "4")])));
    redraw(&root, cx);
    ask(&root, json!([{"type": "close-panel"}]), cx);
    assert_eq!(panel_now(cx), None);
}

/// 4rtofl/Gasho.GPUI#852 (7): another panel that a page, or its panel, asks for with `open-panel` takes the place of the
/// one open, as one that a press leads to does: back goes to the page alone, and then past it.
#[gpui::test]
fn another_panel_asked_for_beside_a_page_leaves_no_place_to_go_back_to(app: &mut TestAppContext) {
    let (root, cx, _) = with(app, json!([kanban()]));
    let before = root.update(cx, |root, _| live(root).route.clone());
    go(&root, page("kanban", "board", &[]), cx);
    let from = root.update(cx, |root, cx| {
        live(root).plugin_views.all().next().unwrap().read(cx).key.clone()
    });
    let panel_now = |cx: &mut VisualTestContext| {
        root.update(cx, |root, _| match &live(root).route {
            Route::Plugin(place) => place.panel.as_ref().map(|panel| panel.params.clone()),
            route => panic!("{route:?}"),
        })
    };
    for n in ["1", "2", "3"] {
        let open = json!({"type": "open-panel", "panel": "card", "params": {"n": n}});
        root.update(cx, |root, cx| root.do_on_screen(&from, &[open], cx));
        redraw(&root, cx);
        assert_eq!(panel_now(cx), Some(params(&[("n", n)])));
    }
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    assert_eq!(panel_now(cx), None);
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    assert_eq!(root.update(cx, |root, _| live(root).route.clone()), before);
}

/// 4rtofl/Gasho.GPUI#843 (5): in a narrow window, whose panel is in the page's place, the keys go to the panel that a
/// button of the page opened, and Esc goes back to the page.
#[gpui::test]
fn esc_closes_the_panel_a_button_of_the_page_opened_in_a_narrow_window(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    cx.simulate_resize(size(px(600.), px(900.)));
    go(&root, page("kanban", "board", &[]), cx);
    let board = render(&sent);
    let open = json!([{"type": "open-panel", "panel": "card", "params": {}}]);
    asks(&root, &board, open, &sent, cx);
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-page").is_none(), "the panel alone");
    let card = loop {
        let wire = render(&sent);
        if wire["view"]["slot"] == "page-panel" {
            break wire;
        }
    };
    let card = view_of(&root, &card, cx);
    assert!(cx.update(|window, cx| card.read(cx).focus.is_focused(window)));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-page").is_some() && cx.debug_bounds("plugin-page-panel").is_none());
}

/// 4rtofl/Gasho.GPUI#843 (6): the detail of a plugin with a view of its settings shows it, and what is typed in its
/// field reaches its part.
#[gpui::test]
fn a_plugin_s_detail_has_the_view_of_its_settings(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    root.update(cx, |root, cx| {
        root.go(Route::Plugins, cx);
        root.open_dialog(Dialog::PluginDetail("kanban".into()), cx);
    });
    redraw(&root, cx);
    let wire = render(&sent);
    assert_eq!(wire["view"]["slot"], "settings");
    draws(&root, &wire, tree("設定", &[field("name")]), cx);
    redraw(&root, cx);
    redraw(&root, cx);
    let view = view_of(&root, &wire, cx);
    let at = control(&view, "field", "name", cx);
    assert!(
        cx.debug_bounds("plugin-detail")
            .is_none_or(|detail| detail.contains(&at.center()))
    );
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(&root, cx);
    cx.simulate_input("abc");
    redraw(&root, cx);
    cx.simulate_keystrokes("enter");
    let event = sent().expect("what was typed is sent");
    assert_eq!(event["type"], "plugin.view.event");
    assert!(event["event"].to_string().contains("abc"), "{event}");

    // Esc closes the detail, and its view with it.
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!root.read_with(cx, |root, cx| root.modal_open(cx)));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.GPUI#843 (6): a button of the settings with a `confirm` asks over the plugin's detail, which stays open
/// under that with its view: a no goes back to it, with what is written there, and a yes does once what was asked about.
#[test]
fn a_button_of_the_settings_asks_over_the_plugin_s_detail() {
    let (written, mut app) = written();
    let (root, cx, sent) = with(&mut app, json!([kanban()]));
    root.update(cx, |root, cx| {
        root.go(Route::Plugins, cx);
        root.open_dialog(Dialog::PluginDetail("kanban".into()), cx);
    });
    redraw(&root, cx);
    let wire = render(&sent);
    let shown = json!({"key": "b1", "part": {"tag": "button", "val": {"label": "記録を消す", "style": "primary",
        "icon": null, "disabled": false, "action": "clear", "confirm": "本当に消しますか？"}}});
    draws(&root, &wire, tree("設定", &[field("name"), shown]), cx);
    redraw(&root, cx);
    redraw(&root, cx);
    let view = view_of(&root, &wire, cx);
    let at = control(&view, "field", "name", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(&root, cx);
    cx.simulate_input("書きかけ");
    let press = |cx: &mut VisualTestContext| {
        written.clear();
        let at = control(&view, "button", "b1", cx);
        cx.simulate_click(at.center(), Modifiers::none());
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(root.update(cx, |root, cx| matches!(
            live(root).dialog(cx),
            Some(Dialog::PluginButton(_))
        )));
        assert!(written.drew("本当に消しますか？"));
        assert!(
            cx.debug_bounds("plugin-settings-view").is_some(),
            "the detail is under it"
        );
        cx.executor().advance_clock(Duration::from_millis(500));
    };
    let in_detail = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        assert_eq!(
            view.read_with(cx, |view, cx| view.fields()[0].read(cx).text().to_owned()),
            "書きかけ"
        );
        let focus = root.read_with(cx, |root, cx| root.plugins_page(cx).grid.detail_focus.clone().unwrap());
        assert!(
            cx.update(|window, cx| focus.contains_focused(window, cx)),
            "the keys go on in it"
        );
        root.update(
            cx,
            |root, cx| matches!(live(root).dialog(cx), Some(Dialog::PluginDetail(id)) if id == "kanban"),
        )
    };
    // How many times what the button does was sent, each event answered.
    let cleared = |cx: &mut VisualTestContext| {
        let mut times = 0;
        while let Some(wire) = sent() {
            assert_ne!(wire["type"], "plugin.view.close");
            // Drawn again after each event.
            if wire["type"] != "plugin.view.event" {
                continue;
            }
            times += usize::from(wire["event"]["action"] == "clear");
            let result = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []});
            says(&root, result, cx);
        }
        times
    };

    press(cx);
    let no = cx
        .debug_bounds("plugin-button-cancel")
        .expect("the button that says no");
    cx.simulate_click(no.center(), Modifiers::none());
    assert!(in_detail(cx));
    assert_eq!(cleared(cx), 0);

    press(cx);
    cx.simulate_keystrokes("escape");
    assert!(in_detail(cx), "Esc says no");
    assert_eq!(cleared(cx), 0);

    press(cx);
    // From 「やめる」, which has the keys as it opens, to the button that says yes.
    cx.simulate_keystrokes("tab enter");
    assert!(in_detail(cx));
    assert_eq!(cleared(cx), 1);
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!root.read_with(cx, |root, cx| root.modal_open(cx)));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.GPUI#843 (7): the hub part draws its page with no working server connected.
#[gpui::test]
fn the_hub_part_s_page_shows_with_no_working_server(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    root.update(cx, |root, _| live(root).machines.list[0].connected = false);
    go(&root, page("kanban", "board", &[]), cx);
    let wire = render(&sent);
    assert_eq!((&wire["view"]["id"], wire.get("machine")), (&json!("board"), None));
}

/// Two working servers, box and rack, on which logs runs.
pub(super) fn two_machines(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| {
        live(root).machines.list = serde_json::from_value(json!([
            {"id": "m1", "name": "box", "connected": true, "sessions": []},
            {"id": "m2", "name": "rack", "connected": true, "sessions": []}]))
        .unwrap();
    });
}

/// 4rtofl/Gasho.GPUI#843 (8): the daemon part's page is of the working server picked, or has a view for each, as its
/// `machines` says.
#[gpui::test]
fn the_daemon_part_s_page_is_of_the_working_server_picked_or_of_each(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([logs("pick")]));
    two_machines(&root, cx);
    go(&root, page("logs", "all", &[]), cx);
    assert_eq!(render(&sent)["machine"], "m1");
    assert_eq!(sent(), None, "of one alone");
    let picker = cx.debug_bounds("plugin-machine-plugin-page-field").expect("the select");
    cx.simulate_click(picker.center(), Modifiers::none());
    redraw(&root, cx);
    let rack = cx.debug_bounds("plugin-machine-plugin-page-option-1").expect("rack");
    cx.simulate_click(rack.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(render(&sent)["machine"], "m2");

    says(&root, json!({"type": "plugins", "plugins": [logs("each")]}), cx);
    redraw(&root, cx);
    redraw(&root, cx);
    assert_eq!(render(&sent)["machine"], "m1", "asked for beside m2's, open already");
    assert!(cx.debug_bounds("plugin-machine-plugin-page-field").is_none());
    // By where they are laid out: what is written keeps no line of the frame before, as the select's were.
    let [on_box, on_rack] = ["plugin-page-on-box", "plugin-page-on-rack"]
        .map(|id| cx.debug_bounds(id).expect("each has its name over its view"));
    assert!(on_box.bottom() < on_rack.top(), "{on_box:?} over {on_rack:?}");
}

/// The daemon part of logs on the working server `machine` runs again, or no more: of one that is only away for a while,
/// the view stays (4rtofl/Gasho.GPUI#861).
fn runs(root: &Entity<Root>, machine: &str, is: bool, cx: &mut VisualTestContext) {
    let mut plugin = logs("pick");
    if !is {
        plugin["daemon"][machine] = json!({"state": "failed", "error": "部分が落ちました"});
    }
    says(root, json!({"type": "plugins", "plugins": [plugin]}), cx);
    redraw(root, cx);
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#843 (8): the working server picked stays the page's as the page is opened with other params, and as
/// its part runs again, when another is shown.
#[gpui::test]
fn the_working_server_picked_stays_the_page_s(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([logs("pick")]));
    two_machines(&root, cx);
    go(&root, page("logs", "all", &[]), cx);
    assert_eq!(render(&sent)["machine"], "m1");
    let picker = cx.debug_bounds("plugin-machine-plugin-page-field").expect("the select");
    cx.simulate_click(picker.center(), Modifiers::none());
    redraw(&root, cx);
    let rack = cx.debug_bounds("plugin-machine-plugin-page-option-1").expect("rack");
    cx.simulate_click(rack.center(), Modifiers::none());
    redraw(&root, cx);
    let on_rack = render(&sent);
    assert_eq!(on_rack["machine"], "m2");
    let open = json!([{"type": "open-page", "page": "all", "params": {"n": "2"}}]);
    asks(&root, &on_rack, open, &sent, cx);
    let opened = render(&sent);
    assert_eq!(
        (&opened["machine"], &opened["view"]["params"]),
        (&json!("m2"), &json!({"n": "2"}))
    );
    for _ in 0..2 {
        runs(&root, "m2", false, cx);
        assert_eq!(render(&sent)["machine"], "m1", "the one there is");
        runs(&root, "m2", true, cx);
        assert_eq!(render(&sent)["machine"], "m2", "the one picked");
    }
    // Another page is of the first again.
    go(&root, Route::Home, cx);
    go(&root, page("logs", "all", &[]), cx);
    assert_eq!(render(&sent)["machine"], "m1");
}

/// 4rtofl/Gasho.GPUI#843 (8): with none picked, the working server shown stays the page's as the one before comes back,
/// and as the page is opened with other params.
#[gpui::test]
fn the_working_server_shown_stays_the_page_s_with_none_picked(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([logs("pick")]));
    two_machines(&root, cx);
    go(&root, page("logs", "all", &[]), cx);
    assert_eq!(render(&sent)["machine"], "m1");
    runs(&root, "m1", false, cx);
    assert_eq!(render(&sent)["machine"], "m2");
    runs(&root, "m1", true, cx);
    let again = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.render");
    assert_eq!(again, None, "m2's stays");
    go(&root, page("logs", "all", &[("n", "2")]), cx);
    assert_eq!(render(&sent)["machine"], "m2");
}

/// 4rtofl/Gasho.GPUI#843 (9): while this app's own Chat is there, the page of the plugin just-chat has no item.
#[gpui::test]
fn just_chat_has_one_item(app: &mut TestAppContext) {
    let chat = |api: &str| {
        json!([{"id": "just-chat", "enabled": true, "hub": {"state": "running"}, "manifest": {"id": "just-chat",
            "name": "Just Chat", "version": "2.0.0", "api": api, "wasm": {"api": "2.0", "hub": "hub.wasm",
                "contributes": {"page": [{"id": "chat", "label": "Chat"}]}}}}])
    };
    let (root, cx, _) = with(app, chat(gasho_gpui::just_chat::JustChat::API));
    let chats = |cx: &mut VisualTestContext| {
        root.update(cx, |root, _| {
            let mut chats = items::first(live(root));
            chats.retain(|item| item.label == "Chat");
            chats.into_iter().map(|item| (item.id, item.open)).collect::<Vec<_>>()
        })
    };
    assert_eq!(chats(cx), [(items::CHAT, Command::Chat)]);
    // Of an API this app's own is not written for, its page is.
    says(&root, json!({"type": "plugins", "plugins": chat("1.0")}), cx);
    assert_eq!(chats(cx), [(items::CHAT, Command::Go(page("just-chat", "chat", &[])))]);
}

/// 4rtofl/Gasho.GPUI#843 (10): a plugin turned off closes its page open, and its item goes.
#[gpui::test]
fn a_plugin_turned_off_closes_its_page(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, page("kanban", "board", &[]), cx);
    let wire = render(&sent);
    let mut off = kanban();
    off["enabled"] = json!(false);
    says(&root, json!({"type": "plugins", "plugins": [off]}), cx);
    redraw(&root, cx);
    let (route, ids) = root.update(cx, |root, _| {
        let live = live(root);
        let ids: Vec<_> = items::first(live).iter().map(|item| item.id).collect();
        (live.route.clone(), ids)
    });
    assert_eq!(route, Route::Home);
    assert!(!ids.contains(&BOARD));
    assert!(root.update(cx, |root, _| live(root).plugin_views.all().next().is_none()));
    let _ = wire;
}

/// Tab goes through the sidebar and the controls of a plugin's page, and Enter presses its buttons.
#[gpui::test]
fn the_keys_alone_reach_a_page_s_buttons(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, page("kanban", "board", &[]), cx);
    let wire = render(&sent);
    draws(&root, &wire, tree("板", &[button("押す", "go")]), cx);
    redraw(&root, cx);
    let view = view_of(&root, &wire, cx);
    let reached = (0..40).any(|_| {
        cx.simulate_keystrokes("tab");
        redraw(&root, cx);
        cx.update(|window, cx| view.read(cx).stops.focused(window))
    });
    assert!(reached, "Tab comes to the button");
    cx.simulate_keystrokes("enter");
    assert_eq!(sent().unwrap()["event"]["action"], "go");
}

// 4rtofl/Gasho.Epic#1916: at the usual width, Windows drags the window by what is empty at the page's top, beside its
// title too, and not by what the plugin draws.
#[test]
fn on_windows_the_window_is_dragged_by_what_is_empty_at_the_page_s_top() {
    window_controls::show_for_test(true);
    let mut app = TestAppContext::single();
    let (root, cx, sent) = with(&mut app, json!([kanban()]));
    go(&root, page("kanban", "board", &[]), cx);
    draws(&root, &render(&sent), tree("今日の札", &[button("押す", "go")]), cx);
    redraw(&root, cx);
    let page = cx.debug_bounds("plugin-page").expect("the page is drawn");
    assert!(
        window_controls::told::at(cx, page.origin + point(px(8.), px(8.))),
        "around what it holds"
    );
    let title = cx.debug_bounds("plugin-page-title").expect("its title is drawn");
    let beside = point(title.left() + px(200.), px(HEIGHT - 4.));
    assert!(title.contains(&beside), "{title:?}");
    assert!(window_controls::told::at(cx, beside), "beside its title");
    let below = point(page.left() + px(8.), px(HEIGHT + 1.));
    assert!(!window_controls::told::at(cx, below));
    window_controls::told::sweep(cx, page.left(), page.right());
}
