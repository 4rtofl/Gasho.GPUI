// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views as high as their places, and the split that has the margins of a page of the layout "full" itself
//! (4rtofl/Gasho.GPUI#852), as gasho-web's `test/plugin-places.test.tsx`. The plugins' parts are answered for by the test.

use super::heads::{action, bounds, click, kit, render_last};
use super::pages::{go, page, render, view_of, with};
use super::*;

const WIDE: f32 = 24.;
const NARROW: f32 = 16.;

/// Answers the render `wire` asked for with `tree`, laid out until its places know how high it is.
fn gives(root: &Entity<Root>, wire: &Value, tree: Value, cx: &mut VisualTestContext) -> Entity<PluginView> {
    draws(root, wire, tree, cx);
    for _ in 0..3 {
        redraw(root, cx);
    }
    view_of(root, wire, cx)
}

/// A long text that scrolls between two buttons, as high as its place.
fn log() -> Value {
    let lines = (0..100).map(|n| format!("行 {n}")).collect::<Vec<_>>().join("\n");
    json!({"fill": true, "nodes": [
        action("はじめ", "first"),
        {"key": "t", "part": {"tag": "text", "val": {"text": lines, "style": "normal", "tone": "neutral"}}},
        {"key": "s", "part": {"tag": "scroll", "val": {"followEnd": false, "child": 1}}},
        action("おわり", "last"),
        {"key": "all", "part": {"tag": "stack", "val": {"direction": "column", "gap": "none", "align": "stretch",
            "spread": false, "children": [0, 2, 3]}}}]})
}

/// A button beside another, at the root of its tree, or one over the other where there is not `main` px for the first.
fn split(main: u32, fill: bool) -> Value {
    json!({"fill": fill, "nodes": [action("主", "main"), action("脇", "side"), {"key": "s", "part": {"tag": "split",
        "val": {"main": 0, "side": 1, "sideFirst": false, "sideWidth": 288, "mainWidth": main,
            "narrow": "side-below"}}}]})
}

fn pages(more: Value) -> Value {
    let mut wide = json!({"id": "wide", "label": "広い", "layout": "full"});
    wide.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    json!([kit(json!({"page": [wide, {"id": "plain", "label": "ふつう"}]}))])
}

/// Where the first and the last button of [`log`] end, and how far what is between them scrolls.
fn ends(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> (Pixels, Pixels, Pixels) {
    let key = kept_by(view, "s", cx);
    let scrolls = view.read_with(cx, |view, _| view.kept.scroll_of(&key, 0).max_offset().y);
    let (first, last) = (
        control(view, "button", "first", cx),
        control(view, "button", "last", cx),
    );
    (first.top(), last.bottom(), scrolls)
}

/// 4rtofl/Gasho.GPUI#852 (5): a page whose view fills its place is as high as the screen, inside its margins, and
/// scrolls in itself, with the layout "full" and without.
#[gpui::test]
fn a_page_is_as_high_as_the_screen_where_its_view_fills_it(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, pages(json!({})));
    go(&root, page("kit", "wide", &[]), cx);
    let view = gives(&root, &render(&sent), log(), cx);
    let at = bounds("plugin-page", cx).unwrap();
    let (top, bottom, scrolls) = ends(&view, cx);
    assert_eq!((top, bottom), (at.top() + px(WIDE), at.bottom() - px(WIDE)));
    assert!(scrolls > px(0.));

    go(&root, page("kit", "plain", &[]), cx);
    let view = gives(&root, &render(&sent), log(), cx);
    let title = bounds("plugin-page-title", cx).unwrap();
    let (top, bottom, scrolls) = ends(&view, cx);
    assert!(top > title.bottom());
    assert_eq!(bottom, at.bottom() - px(WIDE));
    assert!(scrolls > px(0.));
}

/// 4rtofl/Gasho.GPUI#852 (5): so are the panel beside a session and the screen of a worktree, whose header stays over
/// what scrolls.
#[gpui::test]
fn a_panel_and_a_worktree_s_screen_are_as_high_as_their_places(app: &mut TestAppContext) {
    let both =
        json!({"sessionPanel": [{"id": "log", "label": "記録"}], "worktreeView": [{"id": "log", "label": "記録"}]});
    let (root, cx, sent) = with(app, json!([kit(both)]));
    for opener in ["meta-plugin-kit-log", "tab-plugin-kit-log"] {
        let at = bounds(opener, cx).unwrap();
        click(&root, at, cx);
        let mut tree = log();
        tree["header"] = json!({"title": "記録", "actions": []});
        let view = gives(&root, &render(&sent), tree, cx);
        let place = view.read_with(cx, |view, _| view.room.get().unwrap().bounds);
        let (top, bottom, scrolls) = ends(&view, cx);
        assert_eq!(bottom, place.bottom() - px(16.), "{opener}");
        assert!(top >= place.top() + px(16.) && scrolls > px(0.), "{opener}");
        let head = bounds("plugin-head", cx).unwrap();
        assert!(head.bottom() <= top, "{opener}: {head:?} over {top:?}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (5): a split that is all of a page of the layout "full" has the margins in each of its parts,
/// with a line between them as high as the page; with no room for them side by side, the page's own margins are around it.
#[gpui::test]
fn a_split_has_the_margins_of_a_full_page_in_its_parts(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, pages(json!({})));
    let open = |id: &str, tree: Value, cx: &mut VisualTestContext| {
        go(&root, Route::Home, cx);
        go(&root, page("kit", id, &[]), cx);
        // The one open is drawn again as the window becomes narrow, before this one is.
        let view = gives(&root, &render_last(&sent), tree, cx);
        let [main, side] = ["main", "side"].map(|key| control(&view, "button", key, cx));
        (view, bounds("plugin-page", cx).unwrap(), main, side)
    };
    for fill in [false, true] {
        let (view, at, main, side) = open("wide", split(352, fill), cx);
        assert_eq!(main.origin, at.origin + point(px(16.), px(16.)), "{fill}");
        // Its width has its margins in it, and the line.
        assert_eq!(
            side.origin,
            point(at.right() - px(288. - 17.), at.top() + px(16.)),
            "{fill}"
        );
        let instance = view.read_with(cx, |view, _| view.instance.clone());
        assert_eq!(bounds(&instance, cx).unwrap().size, at.size, "{fill}");
    }

    let (_, at, main, side) = open("wide", split(3000, false), cx);
    assert_eq!(main.origin, at.origin + point(px(WIDE), px(WIDE)));
    assert!(side.top() > main.bottom());
    assert_eq!(side.left(), main.left());

    // One in the middle of the screen has the margins of any page.
    let (view, _, main, _) = open("plain", split(352, false), cx);
    assert!(!view.read_with(cx, |view, _| view.edges()));
    assert!(main.top() > bounds("plugin-page-title", cx).unwrap().bottom());

    cx.simulate_resize(size(px(600.), px(900.)));
    let (_, at, main, _) = open("wide", split(3000, false), cx);
    assert_eq!(main.origin, at.origin + point(px(NARROW), px(NARROW)));
}

/// 4rtofl/Gasho.GPUI#852 (5): the views of each working server stay inside the page's margins, as high as they are.
#[gpui::test]
fn the_views_of_each_working_server_have_the_margins_of_the_page(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, pages(json!({"machines": "each"})));
    go(&root, page("kit", "wide", &[]), cx);
    let view = gives(&root, &render(&sent), split(352, true), cx);
    assert!(!view.read_with(cx, |view, _| view.edges() || view.fills()));
    let at = bounds("plugin-page", cx).unwrap();
    assert_eq!(control(&view, "button", "main", cx).left(), at.left() + px(WIDE));
}
