// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `header` of a view's tree since plugin API 2.2 (4rtofl/Gasho.GPUI#852), as gasho-web's
//! `test/plugin-places.test.tsx`: it heads the panel, the page or the tile the view is in, or the view itself, with its
//! way back. The plugins' parts are answered for by the test.

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_tree::Target;
use gasho_gpui::plugin_views::{PagePanel, PagePlace};

use super::super::super::trail::Way;
use super::super::super::window_controls::{self, told};
use super::super::super::{SidePanel, sidebar};
use super::pages::{go, page, render, view_of, with};
use super::panels::on_session;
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
pub(super) fn pressing(label: &str, key: &str, press: Value) -> Value {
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

/// The panel `issues` with `of`: the list with nothing said, one of it with its number.
fn issues(of: &[(&str, &str)]) -> Value {
    json!({"tag": "panel", "val": {"id": "issues", "params": of}})
}

fn at_issues(of: &[(&str, &str)]) -> SidePanel {
    SidePanel::Plugin(PluginAt {
        plugin: "kit".into(),
        id: "issues".into(),
        params: of.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
    })
}

/// Answers each render asked for of the panel `issues` with a way back to `back`, and a button `to` that opens `opens`.
fn draws_issues(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    back: Value,
    opens: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let header = json!({"title": "Issue", "back": back, "actions": []});
    let nodes = json!([pressing("ほか", "to", json!({"tag": "open", "val": opens}))]);
    let mut view = None;
    while let Some(wire) = sent() {
        let instance = wire["instance"].as_str().unwrap_or_default();
        // One asked for before may be closed by now.
        let open = root.update(cx, |root, _| {
            root.live_mut().unwrap().plugin_views.get(instance).is_some()
        });
        if open && wire["type"] == "plugin.view.render" && wire["view"]["id"] == "issues" {
            draws(root, &wire, header.clone(), nodes.clone(), cx);
            view = Some(view_of(root, &wire, cx));
        }
    }
    view.expect("the panel is asked for")
}

fn goes_back(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let back = bounds(BACK, cx).expect("the way back is drawn");
    click(root, back, cx);
}

fn travels(root: &Entity<Root>, way: Way, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.travel(way, cx));
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#852 (7): the way back of one of a list, whose panel is the list's own with other arguments, never
/// closes the panel: it opens the list, where that is not what was open just before, and goes back to it where it is. A
/// button to the list does not close it either: it takes the place of the one open.
#[gpui::test]
fn the_way_back_to_the_same_panel_with_fewer_arguments_leads_to_it(app: &mut TestAppContext) {
    let kit = kit(json!({"sessionPanel": [{"id": "issues", "label": "Issue"}]}));
    let (root, cx, sent) = with(app, json!([kit]));
    let opens = |of: &[(&str, &str)], cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.open_panel(at_issues(of), cx));
        redraw(&root, cx);
    };

    // One opened by itself.
    opens(&[("number", "12")], cx);
    draws_issues(&root, &sent, issues(&[]), issues(&[]), cx);
    goes_back(&root, cx);
    shows(&root, &at_issues(&[]), cx);
    travels(&root, Way::Back, cx);
    shows(&root, &at_issues(&[("number", "12")]), cx);

    // From the list, which said less than the way back does.
    let (list, one) = ([("repo", "a")], [("repo", "a"), ("number", "12")]);
    opens(&[], cx);
    opens(&one, cx);
    draws_issues(&root, &sent, issues(&list), issues(&list), cx);
    goes_back(&root, cx);
    shows(&root, &at_issues(&list), cx);

    // From the list to one of it, and back: over the history.
    let view = draws_issues(&root, &sent, issues(&[]), issues(&one), cx);
    let to = control(&view, "button", "to", cx);
    click(&root, to, cx);
    shows(&root, &at_issues(&one), cx);
    draws_issues(&root, &sent, issues(&list), issues(&list), cx);
    goes_back(&root, cx);
    shows(&root, &at_issues(&list), cx);
    travels(&root, Way::Forward, cx);
    shows(&root, &at_issues(&one), cx);

    // A button to the list, in one of it: with no step to go back to that one.
    opens(&[("number", "7")], cx);
    let view = draws_issues(&root, &sent, issues(&[]), issues(&[]), cx);
    let to = control(&view, "button", "to", cx);
    click(&root, to, cx);
    shows(&root, &at_issues(&[]), cx);
    travels(&root, Way::Back, cx);
    shows(&root, &at_issues(&one), cx);

    // Pressed in the session's header, another takes the place of the one open.
    let header = ViewKey {
        slot: "session-header".into(),
        ..view.read_with(cx, |view, _| view.key.clone())
    };
    let seven = Target::Panel {
        id: "issues".into(),
        params: vec![("number".into(), "7".into())],
    };
    root.update(cx, |root, cx| root.go_to_target(&header, &seven, cx));
    redraw(&root, cx);
    shows(&root, &at_issues(&[("number", "7")]), cx);
    travels(&root, Way::Back, cx);
    shows(&root, &at_issues(&list), cx);
}

/// 4rtofl/Gasho.GPUI#852 (7): beside a page, the way back opens the panel too, and never closes it. A button to the panel
/// open closes it, and one to another takes its place, with no step to go back.
#[gpui::test]
fn beside_a_page_the_way_back_opens_the_panel_and_a_button_to_it_closes_it(app: &mut TestAppContext) {
    let kit = kit(json!({"page": [{"id": "board", "label": "板"}], "pagePanel": [{"id": "issues", "label": "Issue"}]}));
    let (root, cx, sent) = with(app, json!([kit]));
    let beside = |of: Option<&[(&str, &str)]>| {
        let mut route = page("kit", "board", &[]);
        if let Route::Plugin(place) = &mut route {
            place.panel = of.map(|of| PagePanel {
                id: "issues".into(),
                params: of.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(),
            });
        }
        route
    };
    let is_at = |of: Option<&[(&str, &str)]>, cx: &mut VisualTestContext| {
        root.update(cx, |root, _| assert_eq!(root.live_mut().unwrap().route, beside(of)));
    };
    go(&root, page("kit", "board", &[]), cx);
    let header = json!({"title": "板", "actions": []});
    draws(&root, &render(&sent), header, json!([action("足す", "add")]), cx);

    // One opened by itself.
    let one = [("number", "12")];
    go(&root, beside(Some(&one)), cx);
    draws_issues(&root, &sent, issues(&[]), issues(&[]), cx);
    goes_back(&root, cx);
    is_at(Some(&[]), cx);
    travels(&root, Way::Back, cx);
    is_at(Some(&one), cx);

    // A button to another: that one takes the place of the one open.
    let other = [("number", "7")];
    let view = draws_issues(&root, &sent, issues(&[]), issues(&other), cx);
    let to = control(&view, "button", "to", cx);
    click(&root, to, cx);
    is_at(Some(&other), cx);
    travels(&root, Way::Back, cx);
    is_at(None, cx);

    // One to what is open, whatever more it says, closes it.
    go(&root, beside(Some(&one)), cx);
    let view = draws_issues(&root, &sent, issues(&[]), issues(&[]), cx);
    let to = control(&view, "button", "to", cx);
    click(&root, to, cx);
    is_at(None, cx);
    travels(&root, Way::Back, cx);
    is_at(Some(&one), cx);
}

/// The render asked for last.
pub(super) fn render_last(sent: &impl Fn() -> Option<Value>) -> Value {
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

/// 4rtofl/Gasho.GPUI#852 (12): beside a title that has its own width, it stays there however narrow the panel and the page
/// are.
#[gpui::test]
fn the_end_of_a_header_stays_beside_a_short_title(app: &mut TestAppContext) {
    let both = json!({"page": [{"id": "wide", "label": "広い", "layout": "full"}, {"id": "plain", "label": "ふつう"}],
        "sessionPanel": [{"id": "list", "label": "会議"}]});
    let (root, cx, sent) = with(app, json!([kit(both)]));
    let header = json!({"title": "会議", "subtitle": "きょう", "actions": [0]});
    // Beside it, even the narrowest panel has less than 256px left for the title.
    let nodes = json!([action("新しい会議を始める", "add")]);
    let beside = |at: &str, cx: &mut VisualTestContext| {
        let (words, end) = (bounds(WORDS, cx).unwrap(), bounds(ACTIONS, cx).unwrap());
        assert!(
            end.top() < words.bottom() && end.left() >= words.right(),
            "{at}: {words:?} {end:?}"
        );
        words.size.width
    };
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    root.update(cx, |root, _| root.panel_width = Some(300.));
    draws(&root, &render(&sent), header.clone(), nodes.clone(), cx);
    assert!(beside("list", cx) < px(256.));

    cx.simulate_resize(size(px(320.), px(700.)));
    for id in ["wide", "plain"] {
        go(&root, page("kit", id, &[]), cx);
        draws(&root, &render_last(&sent), header.clone(), nodes.clone(), cx);
        assert!(beside(id, cx) < px(256.));
    }
}

/// 4rtofl/Gasho.GPUI#852 (14): the title and the buttons of a panel beside the session have their top where the × has it;
/// in the top bar of a narrow window, their middle is the bar's.
#[gpui::test]
fn the_header_of_a_panel_beside_the_session_has_its_top_where_the_close_button_has_it(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([panels()]));
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    let header = json!({"title": "PR", "subtitle": "main へ", "actions": [0]});
    draws(&root, &render(&sent), header, json!([action("足す", "add")]), cx);
    let (words, end) = (bounds(WORDS, cx).unwrap(), bounds(ACTIONS, cx).unwrap());
    let close = bounds("panel-close", cx).unwrap();
    assert!(words.size.height > end.size.height + px(4.), "{words:?} {end:?}");
    assert_eq!([words.top(), end.top()], [close.top(); 2]);

    cx.simulate_resize(size(px(390.), px(800.)));
    redraw(&root, cx);
    redraw(&root, cx);
    let bar = bounds("top-bar-panel", cx).unwrap();
    for part in [WORDS, ACTIONS] {
        let part = bounds(part, cx).unwrap();
        assert!(
            (part.center().y - bar.center().y).abs() <= px(1.),
            "{part:?} in {bar:?}"
        );
    }
}

/// 4rtofl/Gasho.GPUI#852 (7): the top bar of a narrow window is as high over a plugin's panel as over the rest, with a
/// header of one line too; and higher where what is at the end of the header goes under its title.
#[gpui::test]
fn the_top_bar_is_higher_only_where_the_header_of_a_panel_goes_on(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([panels()]));
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    cx.simulate_resize(size(px(390.), px(800.)));
    let high = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(bounds("top-bar-panel", cx).is_some());
        bounds("top-bar", cx).unwrap().size.height
    };
    let bar = px(sidebar::TOP_BAR);
    assert_eq!(high(cx), bar, "its label");
    let wire = render_last(&sent);
    let header = json!({"title": "PR", "subtitle": "main へ", "actions": [0]});
    draws(&root, &wire, header, json!([action("足す", "add")]), cx);
    assert_eq!(high(cx), bar, "a header of one line");
    let view = view_of(&root, &wire, cx);
    invalidate(&root, &view, cx);
    let header = json!({"title": "とても長い題の Pull request ".repeat(8), "actions": [0, 1]});
    let nodes = json!([action("取り込む", "merge"), action("閉じる", "close")]);
    draws(&root, &render_last(&sent), header, nodes, cx);
    let high = high(cx);
    assert!(high > bar, "{high:?}");
}

/// 4rtofl/Gasho.GPUI#852 (15): a title and what is said under it go on in the next lines over a page and the screen of a
/// worktree, with the buttons at their top; over a page as wide as the screen and a panel, each is cut in its line.
#[gpui::test]
fn the_title_of_a_header_goes_on_in_the_next_lines_but_in_a_bar_and_a_panel(app: &mut TestAppContext) {
    let places = kit(json!({
        "page": [{"id": "wide", "label": "広い", "layout": "full"}, {"id": "plain", "label": "ふつう"}],
        "worktreeView": [{"id": "board", "label": "板"}],
        "sessionPanel": [{"id": "list", "label": "PR"}],
    }));
    let (root, cx, sent) = with(app, json!([places]));
    let long = "とても長い題の Pull request ".repeat(12);
    // How high a short one is, and where a long one and what is at its end are.
    let heads = |cx: &mut VisualTestContext| {
        let mut draw = |said: &str| {
            let header = json!({"title": said, "subtitle": said, "actions": [0]});
            let wire = render_last(&sent);
            draws(&root, &wire, header, json!([action("足す", "add")]), cx);
            let at = (bounds(WORDS, cx).unwrap(), bounds(ACTIONS, cx).unwrap());
            let view = view_of(&root, &wire, cx);
            invalidate(&root, &view, cx);
            at
        };
        let (short, _) = draw("題");
        let (words, end) = draw(&long);
        (short.size.height, words, end)
    };

    for id in ["board", "plain"] {
        if id == "board" {
            let at = bounds("tab-plugin-kit-board", cx).unwrap();
            click(&root, at, cx);
        } else {
            go(&root, page("kit", id, &[]), cx);
        }
        let (line, words, end) = heads(cx);
        assert!(words.size.height >= line * 2., "{id}: {line:?} {words:?}");
        assert_eq!(end.top(), words.top(), "{id}");
        assert!(end.left() >= words.right(), "{id}: {words:?} {end:?}");
    }

    go(&root, page("kit", "wide", &[]), cx);
    let (line, words, _) = heads(cx);
    assert_eq!(words.size.height, line, "over a page as wide as the screen");
    root.update(cx, |root, cx| root.go(on_session("m1", "s1"), cx));
    redraw(&root, cx);
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    let (line, words, _) = heads(cx);
    assert_eq!(words.size.height, line, "over a panel");
}

/// Heads the view asked for last with `title` over `subtitle`: how high `part` is drawn. The view is asked for again.
fn high_with(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    part: &str,
    (title, subtitle): (&str, &str),
    cx: &mut VisualTestContext,
) -> Pixels {
    let wire = render_last(sent);
    let header = json!({"title": title, "subtitle": subtitle, "actions": []});
    draws(root, &wire, header, json!([action("足す", "add")]), cx);
    let high = there(part, cx).size.height;
    let view = view_of(root, &wire, cx);
    invalidate(root, &view, cx);
    high
}

/// 4rtofl/Gasho.GPUI#1139 (1): a title of many lines, as a meeting's whole agenda, is in one line in the bar over a page
/// as wide as the screen, with a space for its line breaks: the bar is as high as with a title of one line.
#[test]
fn a_title_of_many_lines_is_one_line_in_the_bar_over_a_page() {
    let (written, mut app) = written();
    let pages = json!({"page": [{"id": "wide", "label": "広い", "layout": "full"}]});
    let (root, cx, sent) = with(&mut app, json!([kit(pages)]));
    go(&root, page("kit", "wide", &[]), cx);
    let mut bar = |title: &str| high_with(&root, &sent, "plugin-page-bar", (title, "きょう"), cx);
    let line = bar("来期の計画");
    assert_eq!(bar("# 来期の計画\n\n- 予算\r\n- 人\n"), line);
    assert!(written.drew("# 来期の計画 - 予算 - 人"));
    let agenda = format!("# 来期の計画\n\n{}", "- 予算を決める\n".repeat(40));
    assert_eq!(bar(&agenda), line, "of more than goes in the line");
}

/// 4rtofl/Gasho.GPUI#1139 (2): what is said under a title is one line too, line breaks or not, wherever a header is cut
/// in its line. Over a page, where it goes on in the next lines, its line breaks stay.
#[gpui::test]
fn line_breaks_make_a_header_no_higher_where_it_is_cut_in_its_line(app: &mut TestAppContext) {
    let places = kit(json!({
        "page": [{"id": "wide", "label": "広い", "layout": "full"}, {"id": "plain", "label": "ふつう"}],
        "sessionPanel": [{"id": "list", "label": "PR"}],
    }));
    let (root, cx, sent) = with(app, json!([places]));
    // With no line break, with some in the title, and with some under it.
    let heads = |cx: &mut VisualTestContext| {
        [
            ("計画", "きょう"),
            ("計画\n予算", "きょう"),
            ("計画", "きょう\r\n\nあす"),
        ]
        .map(|said| high_with(&root, &sent, WORDS, said, cx))
    };

    go(&root, page("kit", "plain", &[]), cx);
    let [line, title, subtitle] = heads(cx);
    assert!(title > line && subtitle > line, "{line:?} {title:?} {subtitle:?}");

    go(&root, page("kit", "wide", &[]), cx);
    let [line, title, subtitle] = heads(cx);
    assert_eq!([title, subtitle], [line; 2], "over a page as wide as the screen");

    root.update(cx, |root, cx| root.go(on_session("m1", "s1"), cx));
    redraw(&root, cx);
    let at = bounds("meta-plugin-kit-list", cx).unwrap();
    click(&root, at, cx);
    let [line, title, subtitle] = heads(cx);
    assert_eq!([title, subtitle], [line; 2], "over a panel");

    cx.simulate_resize(size(px(390.), px(800.)));
    redraw(&root, cx);
    assert!(bounds("top-bar-panel", cx).is_some());
    let [line, title, subtitle] = heads(cx);
    assert_eq!([title, subtitle], [line; 2], "in the top bar of a narrow window");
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

/// The window `width` wide, drawn as on Windows or not, on the page `id` of a plugin, headed by a header with a button for
/// each of `buttons`: its view, and what is sent to gasho-hub.
fn headed_page<'a>(
    app: &'a mut TestAppContext,
    windows: bool,
    width: f32,
    id: &str,
    buttons: &[String],
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    Entity<PluginView>,
    impl Fn() -> Option<Value> + use<>,
) {
    window_controls::show_for_test(windows);
    let pages = json!({
        "page": [{"id": "wide", "label": "広い", "layout": "full"}, {"id": "plain", "label": "ふつう"}],
        "pagePanel": [{"id": "card", "label": "カード"}],
    });
    let (root, cx, sent) = with(app, json!([kit(pages)]));
    cx.simulate_resize(size(px(width), px(900.)));
    go(&root, page("kit", id, &[]), cx);
    let wire = render(&sent);
    let actions: Vec<usize> = (0..buttons.len()).collect();
    let nodes: Vec<Value> = buttons.iter().map(|key| action("表示するリポジトリ", key)).collect();
    let header = json!({"title": "カンバン", "actions": actions});
    draws(&root, &wire, header, json!(nodes), cx);
    let view = view_of(&root, &wire, cx);
    (root, cx, view, sent)
}

fn keys(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("b{i}")).collect()
}

/// Opens the panel beside the page `id`.
fn open_card(root: &Entity<Root>, id: &str, cx: &mut VisualTestContext) {
    let card = PagePlace {
        plugin: "kit".into(),
        page: id.into(),
        params: [].into(),
        panel: Some(PagePanel {
            id: "card".into(),
            params: [].into(),
        }),
    };
    go(root, Route::Plugin(card), cx);
    redraw(root, cx);
}

fn there(selector: &str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    bounds(selector, cx).unwrap_or_else(|| panic!("{selector} is drawn"))
}

/// Whether the panel beside the page lies over it.
fn lies_over(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, _| root.dock_in(0., root.room()).overlay)
}

/// 4rtofl/Gasho.GPUI#1047 (10): the buttons of the bar over a page as wide as the window lay under the window's own. They
/// end before those, and go on in the next line where there are too many.
#[test]
fn on_windows_the_buttons_of_a_page_s_bar_end_before_the_window_s_buttons() {
    for (n, lines) in [(2, 1), (12, 2)] {
        let mut app = TestAppContext::single();
        let (_root, cx, view, _) = headed_page(&mut app, true, 1400., "wide", &keys(n));
        let (bar, controls) = (there("plugin-page-bar", cx), there("window-controls", cx));
        assert_eq!((bar.top(), bar.right()), (px(0.), px(1400.)));
        let mut tops: Vec<Pixels> = Vec::new();
        for key in keys(n) {
            let button = control(&view, "button", &key, cx);
            assert!(button.right() <= controls.left(), "{key}: {button:?}");
            assert!(bar.contains(&button.center()), "{key}: {button:?} in {bar:?}");
            if !tops.contains(&button.top()) {
                tops.push(button.top());
            }
        }
        assert!(tops.len() >= lines, "{n} buttons in {tops:?}");
        // What the page holds starts under it.
        assert_eq!(there("plugin-page", cx).top(), bar.bottom());
    }
}

/// 4rtofl/Gasho.GPUI#1047 (11): the panel beside such a page is under its bar, which goes on over it.
#[test]
fn on_windows_the_panel_beside_a_page_is_under_the_page_s_bar() {
    let mut app = TestAppContext::single();
    let (root, cx, view, sent) = headed_page(&mut app, true, 1400., "wide", &keys(2));
    let (bar, head) = (there("plugin-page-bar", cx), there(HEAD, cx));
    let button = control(&view, "button", "b1", cx);
    open_card(&root, "wide", cx);
    assert!(!lies_over(&root, cx));
    assert_eq!(there("plugin-page-bar", cx), bar, "as with no panel");
    assert_eq!(there(HEAD, cx), head, "as with no panel");
    assert_eq!(control(&view, "button", "b1", cx), button, "as with no panel");
    assert_eq!(bar.right(), px(1400.));
    assert_eq!(head.right(), there("window-controls", cx).left() - px(16.));
    let (at, panel) = (there("plugin-page", cx), there("plugin-page-panel", cx));
    assert_eq!((at.top(), panel.top()), (bar.bottom(), bar.bottom()));
    assert_eq!((at.right(), panel.right()), (panel.left(), px(1400.)));
    assert_eq!(panel.bottom(), px(900.));
    let (heading, close) = (there("panel-heading", cx), there("panel-close", cx));
    assert_eq!(
        heading.right() - close.right(),
        px(12.),
        "no room for the window's buttons"
    );

    // The window is dragged by what is empty in the bar, over the panel too, and by none of its buttons.
    let words = there(WORDS, cx);
    for x in [words.right() - px(20.), at.left() + px(4.)] {
        assert!(told::at(cx, point(x, px(20.))), "{x:?}");
    }
    let above = point(panel.left() + px(4.), px(4.));
    assert!(told::at(cx, above), "over the panel");
    assert!(!told::at(cx, button.center()));
    assert!(!told::at(cx, close.center()));
    told::sweep(cx, at.left(), px(1400.));

    click(&root, close, cx);
    assert!(bounds("plugin-page-panel", cx).is_none());
    assert_eq!(there("plugin-page-bar", cx), bar);

    // A button of the bar over the panel is pressed as before.
    open_card(&root, "wide", cx);
    assert!(button.left() > panel.left());
    click(&root, button, cx);
    let event = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.event");
    assert_eq!(event.expect("the press is sent")["event"]["action"], "b1");
}

/// 4rtofl/Gasho.GPUI#1047 (12): so is the panel where it lies over the page.
#[test]
fn on_windows_the_panel_over_a_page_is_under_the_page_s_bar() {
    let mut app = TestAppContext::single();
    let (root, cx, ..) = headed_page(&mut app, true, 900., "wide", &keys(2));
    let bar = there("plugin-page-bar", cx);
    open_card(&root, "wide", cx);
    assert!(lies_over(&root, cx));
    assert_eq!(there("plugin-page-bar", cx), bar);
    let (at, panel) = (there("plugin-page", cx), there("plugin-page-panel", cx));
    assert_eq!((at.top(), panel.top()), (bar.bottom(), bar.bottom()));
    assert_eq!((at.right(), panel.right()), (px(900.), px(900.)));
    assert_eq!(panel.bottom(), px(900.));
}

/// 4rtofl/Gasho.GPUI#1047 (13): elsewhere the bar is as wide as the page, and the panel begins beside it, at the window's
/// top.
#[test]
fn without_windows_a_page_s_bar_is_the_page_s_and_the_panel_begins_beside_it() {
    for (width, over) in [(1400., false), (900., true)] {
        let mut app = TestAppContext::single();
        let (root, cx, ..) = headed_page(&mut app, false, width, "wide", &keys(2));
        let (bar, head) = (there("plugin-page-bar", cx), there(HEAD, cx));
        assert_eq!(bar.origin, there("plugin-page", cx).origin);
        assert_eq!((bar.right(), head.right()), (px(width), px(width - 16.)));
        open_card(&root, "wide", cx);
        assert_eq!(lies_over(&root, cx), over);
        let (at, panel) = (there("plugin-page", cx), there("plugin-page-panel", cx));
        let bar = there("plugin-page-bar", cx);
        assert_eq!((bar.origin, bar.right()), (at.origin, at.right()));
        assert_eq!((panel.top(), panel.right()), (px(0.), px(width)));
        assert_eq!(at.right(), if over { px(width) } else { panel.left() });
        let (heading, close) = (there("panel-heading", cx), there("panel-close", cx));
        assert_eq!(heading.right() - close.right(), px(12.));
    }
}

/// 4rtofl/Gasho.GPUI#1047: a page with no bar over it has its panel at the window's top, whose heading ends before the
/// window's buttons, as before.
#[test]
fn on_windows_the_panel_beside_a_page_with_no_bar_is_laid_out_as_before() {
    let mut app = TestAppContext::single();
    let (root, cx, ..) = headed_page(&mut app, true, 1400., "plain", &keys(2));
    open_card(&root, "plain", cx);
    assert!(bounds("plugin-page-bar", cx).is_none());
    assert_eq!(there("plugin-page", cx).top(), px(0.));
    assert_eq!(there("plugin-page-panel", cx).top(), px(0.));
    let close = there("panel-close", cx);
    assert_eq!(close.right(), there("window-controls", cx).left() - px(12.));
}

/// 4rtofl/Gasho.GPUI#1047: in a narrow window the bar is the page's, under the window's top bar, on Windows too.
#[test]
fn on_windows_a_narrow_window_s_page_and_its_bar_are_laid_out_as_elsewhere() {
    let laid = |windows: bool| {
        let mut app = TestAppContext::single();
        let (_root, cx, ..) = headed_page(&mut app, windows, 600., "wide", &keys(2));
        ["plugin-page", "plugin-page-bar", HEAD].map(|id| there(id, cx))
    };
    assert_eq!(laid(true), laid(false));
}
