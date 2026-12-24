// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `header` of a view's tree since plugin API 2.2 (4rtofl/Gasho.GPUI#852), as gasho-web's
//! `test/plugin-places.test.tsx`: it heads the panel, the page or the tile the view is in, or the view itself, with its
//! way back. The plugins' parts are answered for by the test.

use gasho_gpui::plugin::PluginAt;

use super::super::super::SidePanel;
use super::super::super::trail::Way;
use super::pages::{go, page, render, view_of, with};
use super::*;

const HEAD: &str = "plugin-head";
const BACK: &str = "plugin-head-back";
const WORDS: &str = "plugin-head-words";
const ACTIONS: &str = "plugin-head-actions";

/// The plugin kit for plugin API 2.2, whose daemon part, running on m1, has `contributes`.
pub(super) fn kit(contributes: Value) -> Value {
    let mut plugin = a_plugin("kit", on_m1());
    plugin["manifest"]["wasm"]["api"] = json!("2.2");
    plugin["manifest"]["wasm"]["contributes"] = contributes;
    plugin
}

fn panels() -> Value {
    kit(json!({"sessionPanel": [{"id": "list", "label": "PR"}, {"id": "item"}]}))
}

/// A button of revision 2, by the key `key`, whose press does `press`.
fn pressing(label: &str, key: &str, press: Value) -> Value {
    json!({"key": key, "part": {"tag": "button", "val": {"label": label, "style": "secondary", "press": press,
        "disabled": false, "busy": false}}})
}

pub(super) fn action(label: &str, key: &str) -> Value {
    pressing(label, key, json!({"tag": "action", "val": key}))
}

fn to_panel(id: &str) -> Value {
    json!({"tag": "panel", "val": {"id": id, "params": []}})
}

/// Answers the render `wire` asked for with a tree of `nodes` of revision 2 under `header`.
fn draws(root: &Entity<Root>, wire: &Value, header: Value, nodes: Value, cx: &mut VisualTestContext) {
    assert_eq!(wire["type"], "plugin.view.render", "{wire}");
    let tree = json!({"nodes": nodes, "header": header, "fill": false});
    let message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": 2, "tree": tree});
    says(root, message, cx);
    redraw(root, cx);
    redraw(root, cx);
}

pub(super) fn bounds(selector: &str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

pub(super) fn click(root: &Entity<Root>, at: Bounds<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(root, cx);
}

fn at_panel(id: &str) -> SidePanel {
    SidePanel::Plugin(PluginAt {
        plugin: "kit".into(),
        id: id.into(),
        params: [].into(),
    })
}

fn shows(root: &Entity<Root>, panel: &SidePanel, cx: &mut VisualTestContext) {
    root.read_with(cx, |root, _| assert_eq!(root.panel, *panel));
}

/// 4rtofl/Gasho.GPUI#852 (7): the header takes the place of the panel's label, and what is at its end is pressed as
/// anything in the view. Its way back goes back over what was gone through, where that is what was open just before.
#[test]
fn the_header_of_a_tree_heads_its_panel_and_leads_back() {
    let (written, mut app) = written();
    let (root, cx, sent) = with(&mut app, json!([panels()]));
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    let list = render(&sent);
    assert!(bounds(HEAD, cx).is_none() && bounds("panel-title", cx).is_some());
    let header = json!({"title": "Pull request", "subtitle": "4 件", "icon": {"name": "list", "tone": "neutral"},
        "actions": [0]});
    let open = pressing("#17", "open", json!({"tag": "open", "val": to_panel("item")}));
    draws(
        &root,
        &list,
        header,
        json!([action("読み直す", "reload"), open.clone()]),
        cx,
    );
    assert!(written.drew("Pull request") && written.drew("4 件") && written.drew("読み直す"));
    assert!(bounds("panel-title", cx).is_none() && bounds(BACK, cx).is_none());
    let (heading, head) = (bounds("panel-heading", cx).unwrap(), bounds(HEAD, cx).unwrap());
    assert!(
        heading.contains(&head.origin) && heading.contains(&head.center()),
        "{head:?} in {heading:?}"
    );

    let view = view_of(&root, &list, cx);
    let reload = control(&view, "button", "reload", cx);
    assert!(heading.contains(&reload.center()));
    click(&root, reload, cx);
    let event = sent().unwrap();
    assert_eq!(event["event"]["action"], "reload");
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": event["requestId"]}),
        cx,
    );
    let header = json!({"title": "Pull request", "actions": [0]});
    draws(
        &root,
        &render(&sent),
        header.clone(),
        json!([action("読み直す", "reload"), open]),
        cx,
    );

    // From the list to one of them, and back: over the history.
    let open = control(&view, "button", "open", cx);
    click(&root, open, cx);
    shows(&root, &at_panel("item"), cx);
    let of_item = json!({"title": "#17", "back": to_panel("list"), "actions": []});
    let text = json!([{"part": {"tag": "text", "val": {"text": "詳細", "style": "normal", "tone": "neutral",
        "selectable": false}}}]);
    draws(&root, &render(&sent), of_item.clone(), text.clone(), cx);
    let back = bounds(BACK, cx).expect("the way back is drawn");
    click(&root, back, cx);
    shows(&root, &at_panel("list"), cx);
    root.update(cx, |root, cx| root.travel(Way::Forward, cx));
    redraw(&root, cx);
    shows(&root, &at_panel("item"), cx);

    // Opened from somewhere else: the list opens, and what was open is behind it.
    root.update(cx, |root, cx| {
        root.close_panel(cx);
        root.go(Route::Home, cx);
        root.open_session("m1", "s1", cx);
        root.open_panel(at_panel("item"), cx);
    });
    redraw(&root, cx);
    draws(&root, &render_last(&sent), of_item, text, cx);
    let back = bounds(BACK, cx).unwrap();
    click(&root, back, cx);
    shows(&root, &at_panel("list"), cx);
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    redraw(&root, cx);
    shows(&root, &at_panel("item"), cx);
}

/// The render asked for last.
fn render_last(sent: &impl Fn() -> Option<Value>) -> Value {
    let asked = std::iter::from_fn(sent).filter(|wire| wire["type"] == "plugin.view.render");
    asked.last().expect("a view is asked for")
}

/// 4rtofl/Gasho.GPUI#852 (7): what is at the end of a panel's header goes under its title where that would have less than
/// 256px beside it.
#[gpui::test]
fn the_end_of_a_header_goes_under_a_title_with_no_room(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([panels()]));
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    let header = json!({"title": "とても長い題の Pull request ".repeat(8), "subtitle": "説明", "actions": [0, 1]});
    let nodes = json!([action("取り込む", "merge"), action("閉じる", "close")]);
    draws(&root, &render(&sent), header, nodes, cx);
    let mut beside = Vec::new();
    for width in [900., 600., 400., 340.] {
        root.update(cx, |root, cx| {
            root.panel_width = Some(width);
            cx.notify();
        });
        redraw(&root, cx);
        let (words, end) = (bounds(WORDS, cx).unwrap(), bounds(ACTIONS, cx).unwrap());
        let heading = bounds("panel-heading", cx).unwrap();
        assert!(
            end.right() <= heading.right() && words.right() <= heading.right(),
            "{width}: {end:?} in {heading:?}"
        );
        if end.top() < words.bottom() {
            assert!(
                words.size.width >= px(256.) && end.left() >= words.right(),
                "{width}: {words:?} {end:?}"
            );
            beside.push(true);
        } else {
            beside.push(false);
        }
    }
    assert!(beside[0], "beside it with room for both");
    assert_eq!(beside.last(), Some(&false), "under it without");
}

/// 4rtofl/Gasho.GPUI#852 (7): a header takes the place of a page's label; that of a page as wide as the screen reaches
/// from side to side over it. One with nothing under it is no failure.
#[test]
fn the_header_of_a_tree_heads_its_page() {
    let (written, mut app) = written();
    let pages =
        json!({"page": [{"id": "wide", "label": "広い", "layout": "full"}, {"id": "plain", "label": "ふつう"}]});
    let (root, cx, sent) = with(&mut app, json!([kit(pages)]));
    let header = json!({"title": "CI の記録", "subtitle": "きょう", "actions": [0]});
    go(&root, page("kit", "plain", &[]), cx);
    draws(
        &root,
        &render(&sent),
        header.clone(),
        json!([action("読み直す", "reload")]),
        cx,
    );
    assert!(written.drew("CI の記録") && written.drew("きょう"));
    assert!(bounds("plugin-page-title", cx).is_none());
    let (at, head) = (bounds("plugin-page", cx).unwrap(), bounds(HEAD, cx).unwrap());
    assert!(head.left() >= at.left() + px(24.) && head.top() >= at.top() + px(24.));

    go(&root, page("kit", "wide", &[]), cx);
    let wide = render(&sent);
    draws(&root, &wide, header, json!([action("読み直す", "reload")]), cx);
    let (at, bar) = (
        bounds("plugin-page", cx).unwrap(),
        bounds("plugin-page-bar", cx).unwrap(),
    );
    assert_eq!((bar.origin, bar.size.width), (at.origin, at.size.width));
    assert!(bounds("plugin-page-title", cx).is_none());
    let view = view_of(&root, &wide, cx);
    view.read_with(cx, |view, _| assert!(view.trouble.is_none() && view.tree.is_some()));
}

/// 4rtofl/Gasho.GPUI#852 (7): the header of a view in a place without one, the screen of a worktree, is over the view.
#[gpui::test]
fn the_header_of_a_worktree_s_screen_is_over_the_view(app: &mut TestAppContext) {
    let screens = kit(json!({"worktreeView": [{"id": "board", "label": "板"}]}));
    let (root, cx, sent) = with(app, json!([screens]));
    let at = bounds("tab-plugin-kit-board", cx).unwrap();
    click(&root, at, cx);
    let wire = render(&sent);
    let back = json!({"tag": "gasho", "val": "home"});
    let header = json!({"title": "板", "back": back, "actions": [0]});
    let nodes = json!([action("足す", "add"), action("なか", "inside")]);
    draws(&root, &wire, header, nodes, cx);
    let view = view_of(&root, &wire, cx);
    let (head, inside) = (bounds(HEAD, cx).unwrap(), control(&view, "button", "inside", cx));
    assert!(head.bottom() <= inside.top());
    let add = control(&view, "button", "add", cx);
    assert!(add.top() < inside.top());
    let back = bounds(BACK, cx).unwrap();
    click(&root, back, cx);
    root.update(cx, |root, _| assert!(root.live_mut().unwrap().route == Route::Home));
}
