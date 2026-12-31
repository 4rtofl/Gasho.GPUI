// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tiles of plugins on the home in a window (4rtofl/Gasho.GPUI#844), their parts answered for by the test.

use gasho_gpui::config;

use super::super::super::home::{TileOrder, tile_sort_tests::config_file};
use super::super::typing_tests;
use super::*;

const TILE: &str = "git.repos";

/// The plugin git, whose tiles are `tiles`, drawn by its hub part.
fn git(tiles: Value) -> Value {
    json!({"id": "git", "enabled": true, "hub": {"state": "running"}, "manifest": {"id": "git", "name": "Git",
        "version": "1.0.0", "api": "1.21", "wasm": {"api": "2.2", "hub": "hub.wasm",
            "contributes": {"homeTile": tiles}}}})
}

/// The tile the most of the tests have, after the operations'.
fn repos() -> Value {
    git(json!([{"id": "repos", "label": "リポジトリ", "after": "operations"}]))
}

/// The window on the home, with `plugins`.
fn home(
    app: &mut TestAppContext,
    plugins: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx, sent) = window(app);
    root.update(cx, |root, cx| {
        root.path = Ok(config_file());
        root.go(Route::Home, cx);
    });
    has(&root, plugins, cx);
    (root, cx, sent)
}

/// gasho-hub tells of `plugins`.
fn has(root: &Entity<Root>, plugins: Value, cx: &mut VisualTestContext) {
    says(root, json!({"type": "plugins", "plugins": plugins}), cx);
    redraw(root, cx);
    redraw(root, cx);
}

fn ids(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<&'static str> {
    root.read_with(cx, |root, cx| root.home.read(cx).tiles.ids.clone())
}

/// The tiles in the order `saved`, as the app starts with it.
fn arrange(root: &Entity<Root>, saved: &[String], cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let tiles = TileOrder::new(saved, cx);
        root.change_home(cx, |home| home.tiles = tiles);
    });
}

fn place(root: &Entity<Root>, id: &str, cx: &mut VisualTestContext) -> Option<usize> {
    ids(root, cx).iter().position(|other| *other == id)
}

/// Where the tile `id` is laid out: it slides there from where it was.
fn tile(id: &str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(format!("home-slot-{id}").leak())
}

/// The tiles have slid to where they are laid out.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    redraw(root, cx);
    cx.executor().advance_clock(std::time::Duration::from_secs(1));
    redraw(root, cx);
}

fn render(sent: &impl Fn() -> Option<Value>) -> Value {
    loop {
        let wire = sent().expect("a view is asked for");
        if wire["type"] == "plugin.view.render" {
            return wire;
        }
    }
}

/// 4rtofl/Gasho.GPUI#844 (1), (2): a plugin's tile is after the one it names, and as large as it says; with neither, it
/// is a small one at the end.
#[test]
fn a_plugin_s_tile_is_where_and_as_large_as_its_manifest_says() {
    let (written, mut app) = written();
    let tiles = json!([{"id": "repos", "label": "リポジトリ", "after": "operations", "size": "medium", "tall": true},
        {"id": "plain"}, {"id": "new", "size": "of a newer Gasho"}]);
    let (root, cx, sent) = home(&mut app, json!([git(tiles)]));
    for (id, text) in [("repos", "三つの場所"), ("plain", "ふつう"), ("new", "新しい")] {
        let wire = render(&sent);
        assert_eq!(
            (&wire["view"]["slot"], &wire["view"]["id"]),
            (&json!("home-tile"), &json!(id))
        );
        draws(&root, &wire, tree(text, &[]), cx);
    }
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(written.drew("リポジトリ") && written.drew("三つの場所"));
    let order = ids(&root, cx);
    let operations = order.iter().position(|id| *id == "operations").unwrap();
    assert_eq!(order[operations + 1], TILE);
    assert_eq!(order[order.len() - 2..], ["git.plain", "git.new"]);

    let at = |id: &str, cx: &mut VisualTestContext| tile(id, cx).unwrap_or_else(|| panic!("{id} is drawn"));
    let (medium, small) = (at("operations", cx), at("memory", cx));
    let repos = at(TILE, cx);
    assert_eq!((repos.top(), repos.size.width), (medium.top(), medium.size.width));
    // Two rows high: down to the end of the row under it.
    assert!(small.top() > medium.bottom(), "{small:?} is under {medium:?}");
    assert!((repos.bottom() - small.bottom()).abs() < px(1.), "{repos:?}, {small:?}");
    for id in ["git.plain", "git.new"] {
        assert_eq!(at(id, cx).size.width, small.size.width, "{id}");
    }
}

/// 4rtofl/Gasho.GPUI#844 (3): moved by the keys, or dragged, a plugin's tile is there again as the app starts again.
#[gpui::test]
fn a_plugin_s_tile_stays_where_it_was_moved(app: &mut TestAppContext) {
    let (root, cx, sent) = home(app, json!([repos()]));
    draws(&root, &render(&sent), tree("場所", &[]), cx);
    root.update(cx, |root, cx| {
        root.home_tile_key(TILE, &gpui::Keystroke::parse("home").unwrap(), cx);
    });
    assert_eq!(place(&root, TILE, cx), Some(0));

    // By the pointer, from its handle over the right half of the next.
    settle(&root, cx);
    let (from, next) = (tile(TILE, cx).unwrap(), tile("busy", cx).unwrap());
    let (none, held) = (Modifiers::none(), Some(gpui::MouseButton::Left));
    let grab = point(from.center().x, from.top() + px(10.));
    let to = point(next.right() - px(10.), next.center().y);
    cx.simulate_mouse_down(grab, gpui::MouseButton::Left, none);
    cx.simulate_mouse_move(to, held, none);
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, none);
    assert_eq!(place(&root, TILE, cx), Some(1));

    let saved = root.read_with(cx, |root, _| {
        config::load(root.path.as_ref().unwrap())
            .unwrap()
            .unwrap()
            .home_tile_order
    });
    assert_eq!(saved.iter().position(|id| id == TILE), Some(1));
    arrange(&root, &saved, cx);
    redraw(&root, cx);
    assert_eq!(place(&root, TILE, cx), Some(1));
}

/// 4rtofl/Gasho.GPUI#844 (4): the ids the tile had before are read as its own.
#[gpui::test]
fn a_tile_saved_by_an_id_it_had_before_is_there(app: &mut TestAppContext) {
    let (root, cx, _) = home(app, json!([repos()]));
    for before in ["github", "github.repos"] {
        let saved = ["busy", before, "waiting"].map(str::to_owned);
        arrange(&root, &saved, cx);
        redraw(&root, cx);
        assert_eq!(place(&root, TILE, cx), Some(1), "{before}");
    }
}

/// 4rtofl/Gasho.GPUI#844 (5): a plugin taken out leaves its tile's place, and has it again as it is back, whatever was
/// moved meanwhile.
#[gpui::test]
fn a_tile_is_back_in_its_place_with_its_plugin(app: &mut TestAppContext) {
    let (root, cx, _) = home(app, json!([repos()]));
    let key = |id: &'static str, key: &'static str, cx: &mut VisualTestContext| {
        let key = gpui::Keystroke::parse(key).unwrap();
        root.update(cx, |root, cx| root.home_tile_key(id, &key, cx));
    };
    key(TILE, "home", cx);
    has(&root, json!([]), cx);
    assert_eq!(place(&root, TILE, cx), None);
    assert!(tile(TILE, cx).is_none());
    key("memory", "left", cx);
    has(&root, json!([repos()]), cx);
    assert_eq!(place(&root, TILE, cx), Some(0));
    let order = ids(&root, cx);
    assert_eq!(order[order.len() - 2..], ["memory", "machines"]);
}

/// 4rtofl/Gasho.GPUI#844 (8): with a tree that has nothing in it, a tile has neither frame nor room, and it comes as
/// something is in it.
#[gpui::test]
fn a_tile_with_nothing_in_it_is_not_there(app: &mut TestAppContext) {
    let (root, cx, sent) = home(app, json!([repos()]));
    let wire = render(&sent);
    draws(&root, &wire, json!({"nodes": []}), cx);
    redraw(&root, cx);
    assert!(tile(TILE, cx).is_none() && place(&root, TILE, cx).is_none());

    // Nor is it, while it is drawn again as the home is come back to.
    root.update(cx, |root, cx| root.go(Route::Devices, cx));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    redraw(&root, cx);
    assert!(tile(TILE, cx).is_none());
    draws(&root, &render(&sent), tree("一つの場所", &[]), cx);
    redraw(&root, cx);
    assert!(tile(TILE, cx).is_some());
}

/// 4rtofl/Gasho.GPUI#861: a tile with another root, or with none, leaves the home scrolled where it is, which is not the
/// tile's own.
#[gpui::test]
fn the_home_stays_where_it_is_as_the_root_of_a_tile_changes(app: &mut TestAppContext) {
    let (root, cx, sent) = home(app, json!([repos()]));
    // So low that the home scrolls without the tile too.
    cx.simulate_resize(size(px(1200.), px(400.)));
    let first = typing_tests::of(&[typing_tests::button("one", json!({}))]);
    draws(&root, &render(&sent), first, cx);
    settle(&root, cx);
    let instance = root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        live.plugin_views.all().next().unwrap().read(cx).instance.clone()
    });
    let scroll = root.read_with(cx, |root, cx| root.home.read(cx).scroll.clone());
    assert!(scroll.max_offset().y > px(40.));
    scroll.set_offset(point(px(0.), px(-40.)));
    for next in [
        typing_tests::of(&[typing_tests::button("two", json!({}))]),
        typing_tests::of(&[]),
    ] {
        let stale = json!({"type": "plugin.view.invalidate", "machine": null, "plugin": "git", "instance": instance});
        says(&root, stale, cx);
        draws(&root, &render(&sent), next, cx);
        settle(&root, cx);
        assert!(scroll.max_offset().y > px(40.));
        assert_eq!(scroll.offset().y, px(-40.));
    }
}

/// 4rtofl/Gasho.GPUI#861: the dialog of a tile, which is not drawn in the views' layer, is over the app as it comes in its
/// tree, and goes with that.
#[test]
fn the_dialog_of_a_tile_is_over_the_app() {
    use super::super::part_tests::{part, text};
    use super::super::typing_tests::{of, row};

    let (written, mut app) = written();
    let (root, cx, sent) = home(&mut app, json!([repos()]));
    let first = render(&sent);
    let plain = || of(&[text("t", "一覧"), row(&[0])]);
    draws(&root, &first, plain(), cx);
    redraw(&root, cx);
    let again = |tree: Value, cx: &mut VisualTestContext| {
        let message = json!({"type": "plugin.view.invalidate", "plugin": "git", "instance": first["instance"]});
        says(&root, message, cx);
        draws(&root, &render(&sent), tree, cx);
    };
    let owned = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.keys_owned(cx));
    let dialog = |title: &str| json!({"title": title, "wide": false, "children": [], "actions": []});
    again(
        of(&[text("t", "一覧"), part("ask", "dialog", dialog("聞く")), row(&[0, 1])]),
        cx,
    );
    assert!(written.drew("聞く") && owned(cx));
    again(
        of(&[
            text("t", "一覧"),
            part("ask", "dialog", dialog("もう一度聞く")),
            row(&[0, 1]),
        ]),
        cx,
    );
    assert!(written.drew("もう一度聞く"), "it follows the tree");
    again(plain(), cx);
    assert!(!owned(cx));
}

/// Tab goes from a tile's handle to what is in a plugin's, then to its own handle, and back.
#[gpui::test]
fn tab_goes_through_what_is_in_a_plugin_s_tile(app: &mut TestAppContext) {
    let (root, cx, sent) = home(app, json!([repos()]));
    let wire = render(&sent);
    draws(&root, &wire, tree("場所", &[button("開く", "open")]), cx);
    redraw(&root, cx);
    redraw(&root, cx);
    let on = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let root = root.read(cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let view = live
                .plugin_views
                .all()
                .next()
                .expect("the tile's view is open")
                .read(cx);
            if view.stops.focused(window) {
                return "in it";
            }
            let tiles = &root.home.read(cx).tiles.focus;
            let id = tiles.iter().find(|(_, focus)| focus.handle.is_focused(window));
            id.map_or("nowhere", |(id, _)| id)
        })
    };
    root.update_in(cx, |root, window, cx| {
        window.focus(&root.home.read(cx).tiles.focus["operations"].handle.clone(), cx);
    });
    for (key, to) in [
        ("tab", "in it"),
        ("tab", TILE),
        ("shift-tab", "in it"),
        ("shift-tab", "operations"),
    ] {
        cx.simulate_keystrokes(key);
        assert_eq!(on(cx), to, "{key}");
    }
}
