// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of revision 2 in a window: how they are laid out, and what they show (4rtofl/Gasho.GPUI#851).

use std::time::Duration;

use gpui::{
    Bounds, Entity, Image, ImageFormat, Pixels, ScrollHandle, TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::super::plugin_tree_view::Placed;
use super::super::tab_stops::session_tests::redraw;
use super::super::tests::bmp;
use super::super::{MediaEntry, Root};
use super::PluginView;
use super::part_tests::{click, event, part, showing, shows, text};
use super::tests::{control, draws, in_bubble, kept_by, opened, place, place_wide, says, window, written};
use super::typing_tests::fails;

/// A tree of revision 2 of `nodes`, the last of them its root.
fn of(nodes: &[Value]) -> Value {
    json!({"nodes": nodes, "fill": false})
}

/// One that is as high as its place.
fn filling(nodes: &[Value]) -> Value {
    json!({"nodes": nodes, "fill": true})
}

/// A button that sends its key.
fn button(key: &str) -> Value {
    labelled(key, key)
}

/// [`button`], called `label`.
fn labelled(key: &str, label: &str) -> Value {
    let press = json!({"tag": "action", "val": key});
    part(
        key,
        "button",
        json!({"label": label, "press": press, "style": "secondary", "busy": false, "disabled": false}),
    )
}

fn stack(key: &str, align: &str, children: &[usize]) -> Value {
    part(
        key,
        "stack",
        json!({"direction": "column", "gap": "none", "align": align, "spread": false, "children": children}),
    )
}

fn lines(count: usize) -> String {
    (0..count).map(|n| format!("行 {n}")).collect::<Vec<_>>().join("\n")
}

/// The view of the plugin q beside the bubble, 300 px wide and 600 px high, that shows `shown`.
fn beside(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let view = opened(root, "q", cx);
    draws(root, &sent().unwrap(), shown, cx);
    place(root, &view, cx);
    place(root, &view, cx);
    view
}

fn changes(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) {
    shows(root, view, sent, shown, cx);
    place(root, view, cx);
    place(root, view, cx);
}

/// Whether the button `key` is drawn.
fn drawn(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> bool {
    label_at(view, key, cx).is_some()
}

/// Where the label of the button `key` is, if it is drawn.
fn label_at(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    let kept = kept_by(view, key, cx);
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    let name = format!("plugin-view-{instance}-button-{kept}-label");
    cx.debug_bounds(Box::leak(name.into_boxed_str()))
}

/// 4rtofl/Gasho.GPUI#851 (3): a split has its side beside its main part where there is room for both, and otherwise as
/// its `narrow` says.
#[gpui::test]
fn a_split_is_side_by_side_where_there_is_room(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let split = |main_width: u32, narrow: &str, first: bool| {
        let split = json!({"main": 0, "side": 1, "sideFirst": first, "sideWidth": 100, "mainWidth": main_width,
            "narrow": narrow});
        of(&[button("main"), button("side"), part("s", "split", split)])
    };
    let view = beside(&root, &sent, split(150, "side-above", false), cx);
    let at = |key: &str, cx: &mut VisualTestContext| control(&view, "button", key, cx).origin;
    assert_eq!(at("main", cx).x, px(900.));
    assert_eq!(at("side", cx), at("main", cx) + point(px(200.), px(0.)));

    changes(&root, &view, &sent, split(150, "side-above", true), cx);
    assert_eq!(at("main", cx), at("side", cx) + point(px(116.), px(0.)));

    // 350 px, of the 300 there are.
    changes(&root, &view, &sent, split(250, "side-above", false), cx);
    assert!(at("side", cx).y < at("main", cx).y);
    assert_eq!(at("side", cx).x, at("main", cx).x);
    changes(&root, &view, &sent, split(250, "side-below", true), cx);
    assert!(at("side", cx).y > at("main", cx).y);

    for (narrow, shown) in [("main-only", [true, false]), ("side-only", [false, true])] {
        changes(&root, &view, &sent, split(250, narrow, false), cx);
        assert_eq!([drawn(&view, "main", cx), drawn(&view, "side", cx)], shown, "{narrow}");
    }
}

/// 4rtofl/Gasho.GPUI#851 (3): a split that goes to the edges of its place has the room around its parts in their widths.
#[gpui::test]
fn a_split_at_the_edges_has_the_room_in_its_parts(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let split = json!({"main": 0, "side": 1, "sideFirst": false, "sideWidth": 100, "mainWidth": 200,
        "narrow": "side-below"});
    let tree = filling(&[button("main"), button("side"), part("s", "split", split)]);
    let view = opened(&root, "q", cx);
    view.update(cx, |view, _| {
        view.placed = Placed {
            high: true,
            edged: Some(16.),
        }
    });
    draws(&root, &sent().unwrap(), tree, cx);
    place(&root, &view, cx);
    place(&root, &view, cx);
    assert!(view.read_with(cx, |view, _| view.edges() && view.fills()));
    let (main, side) = (
        control(&view, "button", "main", cx),
        control(&view, "button", "side", cx),
    );
    assert_eq!(main.origin, point(px(916.), px(116.)));
    // The line between them is the side's.
    assert_eq!(side.origin, point(px(1117.), px(116.)));
}

/// 4rtofl/Gasho.GPUI#851 (3): a view that fills its place is as high as that, and what scrolls in it takes the height the
/// others leave; in a place of no height of its own it is as high as what it shows.
#[gpui::test]
fn a_view_that_fills_its_place_scrolls_in_itself(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let scroll = json!({"followEnd": false, "child": 1});
    let tree = filling(&[
        button("first"),
        text("t", &lines(100)),
        part("s", "scroll", scroll),
        button("last"),
        stack("all", "stretch", &[0, 2, 3]),
    ]);
    let view = beside(&root, &sent, tree.clone(), cx);
    assert!(!view.read_with(cx, |view, _| view.fills()));
    assert!(control(&view, "button", "last", cx).top() > px(700.));

    view.update(cx, |view, cx| {
        view.placed.high = true;
        cx.notify();
    });
    changes(&root, &view, &sent, tree, cx);
    assert_eq!(control(&view, "button", "first", cx).top(), px(100.));
    assert_eq!(control(&view, "button", "last", cx).bottom(), px(700.));
    let key = kept_by(&view, "s", cx);
    let scroll = view.read_with(cx, |view, _| view.kept.scroll_of(&key, 0));
    assert!(scroll.max_offset().y > px(0.));
}

/// 4rtofl/Gasho.GPUI#851 (3): one that follows its end shows that first, and stays at it as it grows, until it is
/// scrolled away from it.
#[gpui::test]
fn what_follows_its_end_stays_there_until_it_is_scrolled(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |count: usize| {
        let scroll = json!({"maxHeight": 100, "followEnd": true, "child": 0});
        of(&[text("t", &lines(count)), part("s", "scroll", scroll)])
    };
    let view = showing(&root, &sent, tree(30), cx);
    redraw(&root, cx);
    let key = kept_by(&view, "s", cx);
    let scroll = view.read_with(cx, |view, _| view.kept.scroll_of(&key, 0));
    let end = scroll.max_offset().y;
    assert!(end > px(100.));
    assert_eq!(scroll.offset().y, -end);
    shows(&root, &view, &sent, tree(40), cx);
    redraw(&root, cx);
    assert!(scroll.max_offset().y > end);
    assert_eq!(scroll.offset().y, -scroll.max_offset().y);
    scroll.set_offset(point(px(0.), px(-50.)));
    shows(&root, &view, &sent, tree(50), cx);
    redraw(&root, cx);
    assert_eq!(scroll.offset().y, px(-50.));
}

/// 4rtofl/Gasho.GPUI#851 (15): in a column at its start, what is a place for others is as wide as the column, and a badge
/// as its words.
#[gpui::test]
fn a_column_at_its_start_has_its_cards_as_wide_as_itself(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let press = |action: &str| json!({"tag": "action", "val": action});
    let card = json!({"tone": "neutral", "press": press("card"), "selected": true, "children": [0]});
    let badge = json!({"label": "b", "tone": "neutral", "press": press("badge")});
    for align in ["start", "end", "stretch"] {
        let tree = of(&[
            text("t", "中"),
            part("c", "card", card.clone()),
            part("b", "badge", badge.clone()),
            stack("all", align, &[1, 2]),
        ]);
        let view = beside(&root, &sent, tree, cx);
        assert_eq!(control(&view, "tile", "c", cx).size.width, px(300.), "{align}");
        assert!(control(&view, "badge", "b", cx).size.width < px(100.), "{align}");
        let instance = view.read_with(cx, |view, _| view.instance.clone());
        root.update(cx, |root, cx| root.close_plugin_view(&instance, cx));
        cx.run_until_parked();
        while sent().is_some() {}
    }
}

/// What is pressed in a card is pressed alone.
#[gpui::test]
fn a_button_in_a_card_is_pressed_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let card = json!({"tone": "accent", "press": {"tag": "action", "val": "card"}, "selected": false, "children": [0]});
    let tree = of(&[button("in"), part("c", "card", card)]);
    let view = showing(&root, &sent, tree.clone(), cx);
    let at = control(&view, "button", "in", cx);
    click(&root, at, cx);
    assert_eq!(event(&root, &sent, cx).0, "in");
    draws(&root, &sent().unwrap(), tree, cx);
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#851 (18): a dot is a filled one, half as large as the icon, in revision 2 alone.
#[gpui::test]
fn a_dot_is_filled_and_half_as_large(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let dot = part("i", "icon", json!({"name": "dot", "tone": "success"}));
    let view = showing(&root, &sent, of(std::slice::from_ref(&dot)), cx);
    let drawn = cx.debug_bounds("filled-dot").expect("it is drawn");
    assert_eq!(drawn.size, size(px(8.), px(8.)));
    shows(&root, &view, &sent, json!({"nodes": [dot]}), cx);
    assert!(cx.debug_bounds("filled-dot").is_none());
}

/// 4rtofl/Gasho.GPUI#851 (4): a code that shows its end has the lines before it over a button, and its lines set off are
/// told by their place in the whole of it.
#[test]
fn a_code_shows_its_last_lines_and_those_set_off() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let code = json!({"text": lines(9), "language": "text", "maxLines": 4, "fromEnd": true,
        "tones": [[8, "danger"], [6, "warning"], [0, "neutral"]]});
    let view = showing(&root, &sent, of(&[part("c", "code", code)]), cx);
    for n in 5..9 {
        assert!(written.drew(&format!("行 {n}")), "{n}");
    }
    assert!(!written.drew("行 4") && written.drew("前の 5 行を表示"));
    let toned = |name: &'static str, cx: &mut VisualTestContext| cx.debug_bounds(name);
    let (warned, failed) = (toned("code-line-1", cx).unwrap(), toned("code-line-3", cx).unwrap());
    assert!(warned.bottom() < failed.top());
    assert_eq!(warned.size, failed.size);
    let more = control(&view, "more", "c", cx);
    assert!(more.bottom() <= warned.top());
    click(&root, more, cx);
    assert!(written.drew("行 0") && written.drew("行 4"));
    assert!(toned("code-line-6", cx).is_some() && toned("code-line-8", cx).is_some());
    assert!(toned("code-line-0", cx).is_none() && toned("code-line-1", cx).is_none());
}

/// 4rtofl/Gasho.GPUI#851 (4): a badge is pressed, and its × takes it off.
#[gpui::test]
fn a_badge_is_pressed_and_taken_off(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let badge = json!({"label": "bug", "tone": "neutral", "color": "#d73a4a", "tooltip": "不具合",
        "press": {"tag": "action", "val": "label"}, "onRemove": "unlabel"});
    let tree = of(&[part("b", "badge", badge)]);
    let view = showing(&root, &sent, tree.clone(), cx);
    let (words, remove) = (control(&view, "badge", "b", cx), control(&view, "remove", "b", cx));
    assert!(words.right() <= remove.left());
    click(&root, words, cx);
    assert_eq!(event(&root, &sent, cx).0, "label");
    draws(&root, &sent().unwrap(), tree, cx);
    redraw(&root, cx);
    click(&root, remove, cx);
    assert_eq!(event(&root, &sent, cx), ("unlabel".into(), json!({"tag": "none"})));
}

const FACE: &str = "https://a.example/face.png";

/// The image at [`FACE`], 200 by 80, read already: the test asks the web for nothing.
fn face(view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        let face = Image::from_bytes(ImageFormat::Bmp, bmp(200, 80)).to_image_data(cx.svg_renderer());
        (view.kept.images.borrow_mut()).insert(FACE.into(), MediaEntry::Loaded(face.unwrap()));
    });
}

/// 4rtofl/Gasho.GPUI#851 (4): a round image is as high as it is wide, and one with a press is pressed.
#[gpui::test]
fn a_round_image_is_as_high_as_wide_and_is_pressed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let image = json!({"src": FACE, "alt": "顔", "maxWidth": 32, "round": true,
        "press": {"tag": "action", "val": "who"}});
    let view = in_bubble(&root, "p", cx);
    face(&view, cx);
    draws(&root, &sent().unwrap(), of(&[part("i", "image", image)]), cx);
    redraw(&root, cx);
    let at: Bounds<Pixels> = control(&view, "image", "i", cx);
    assert_eq!(at.size, size(px(32.), px(32.)));
    click(&root, at, cx);
    assert_eq!(event(&root, &sent, cx).0, "who");
}

/// 4rtofl/Gasho.GPUI#851 (16): the picture of a disclosure is a small one before its summary, and what is at its end shows
/// while it is closed too.
#[gpui::test]
fn a_disclosure_has_a_small_picture_before_its_summary(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let disclosure = |key: &str, more: Value| {
        let mut val = json!({"summary": "変わったところ", "open": false, "trailing": [], "children": []});
        for (name, value) in more.as_object().unwrap() {
            val[name] = value.clone();
        }
        part(key, "disclosure", val)
    };
    let view = in_bubble(&root, "p", cx);
    face(&view, cx);
    let tree = of(&[
        disclosure("words", json!({})),
        button("end"),
        disclosure("picture", json!({"image": FACE, "trailing": [1]})),
        stack("all", "stretch", &[0, 2]),
    ]);
    draws(&root, &sent().unwrap(), tree, cx);
    redraw(&root, cx);
    let [words, picture] = ["words", "picture"].map(|key| control(&view, "disclosure", key, cx));
    assert_eq!(picture.size.width, words.size.width + px(18.));
    let end = control(&view, "button", "end", cx);
    assert!(end.left() > picture.right());
    click(&root, end, cx);
    assert_eq!(event(&root, &sent, cx).0, "end");
}

/// 4rtofl/Gasho.GPUI#851 (20): what is at the right of the title of a section or of a disclosure goes to a line of its
/// own, from the left, only where it leaves the title less than its own width, up to 256 px.
#[gpui::test]
fn what_is_beside_a_title_leaves_it_its_width(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let titled = |title: &str| {
        let section = json!({"title": title, "trailing": [1], "children": []});
        let disclosure = json!({"summary": title, "open": false, "trailing": [3], "children": []});
        of(&[
            button("left"),
            button("s"),
            part("section", "section", section),
            button("d"),
            part("disclosure", "disclosure", disclosure),
            stack("all", "stretch", &[0, 2, 4]),
        ])
    };
    let long = "レビューを頼まれた Pull request と自分の Pull request";
    let bounds = |view: &Entity<PluginView>, cx: &mut VisualTestContext| {
        ["left", "s", "d"].map(|key| control(view, "button", key, cx))
    };
    let view = beside(&root, &sent, titled("短い"), cx);
    let [_, s, d] = bounds(&view, cx);
    let title = control(&view, "disclosure", "disclosure", cx);
    assert_eq!(s.right(), d.right());
    assert!(d.left() > title.right() && d.center().y == title.center().y);
    let end = s.right();

    changes(&root, &view, &sent, titled(long), cx);
    place_wide(&root, &view, 280., cx);
    place_wide(&root, &view, 280., cx);
    let [left, s, d] = bounds(&view, cx);
    let title = control(&view, "disclosure", "disclosure", cx);
    assert_eq!([s.left(), d.left()], [left.left(); 2]);
    assert!(s.top() > left.bottom() && d.top() >= title.bottom());
    assert!(title.size.width > px(256.) && title.right() <= end);

    // With room for that much, the title keeps to what is left.
    place_wide(&root, &view, 380., cx);
    place_wide(&root, &view, 380., cx);
    let [_, s, d] = bounds(&view, cx);
    let title = control(&view, "disclosure", "disclosure", cx);
    assert_eq!([s.right(), d.right()], [end; 2]);
    assert!(title.size.width > px(256.) && title.right() <= d.left());
    assert_eq!(d.center().y, title.center().y);
}

/// A row of `children`, beside each other.
fn line(key: &str, children: &[usize]) -> Value {
    part(
        key,
        "stack",
        json!({"direction": "row", "gap": "none", "align": "start", "spread": false, "children": children}),
    )
}

/// 4rtofl/Gasho.GPUI#851 (23): a row of parts that is beside others is as wide as what is in it, whatever holds it.
#[gpui::test]
fn a_row_beside_others_is_as_wide_as_what_is_in_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let two = [2, 3];
    let row = |meta: &[usize], trailing: &[usize]| json!({"title": "題", "wrap": false, "meta": meta, "trailing": trailing, "children": [], "selected": false});
    let holders = [
        ("row", row(&two, &[])),
        ("row", row(&[], &two)),
        ("section", json!({"title": "題", "trailing": two, "children": []})),
        (
            "disclosure",
            json!({"summary": "題", "open": false, "trailing": two, "children": []}),
        ),
        (
            "callout",
            json!({"tone": "accent", "body": "本文", "children": [], "actions": two}),
        ),
        ("empty", json!({"title": "題", "actions": two})),
        (
            "form",
            json!({"children": [], "submits": [], "trailing": two, "submitOn": "enter", "disabled": false,
                "busy": false, "reset": false}),
        ),
    ];
    let tree = |(tag, val): &(&str, Value)| {
        of(&[
            button("a"),
            button("b"),
            line("first", &[0]),
            line("second", &[1]),
            part("holder", tag, val.clone()),
        ])
    };
    let view = beside(&root, &sent, tree(&holders[0]), cx);
    for holder in &holders {
        changes(&root, &view, &sent, tree(holder), cx);
        let [a, b] = ["a", "b"].map(|key| control(&view, "button", key, cx));
        assert!(a.top() == b.top() && a.right() < b.left(), "{holder:?}: {a:?}, {b:?}");
        assert!(b.right() < a.left() + px(100.), "{holder:?}: {a:?}, {b:?}");
    }
}

/// 4rtofl/Gasho.GPUI#851 (24): a card in a row is as wide as what is in it, and at most as the row; one with a press and
/// one without.
#[gpui::test]
fn a_card_in_a_row_is_as_wide_as_what_is_in_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let press = json!({"tag": "action", "val": "card"});
    let tree = |says: &str| {
        let card = json!({"tone": "neutral", "press": press, "selected": false, "children": [0]});
        let plain = json!({"tone": "neutral", "selected": false, "children": [2]});
        of(&[
            text("t", says),
            part("c", "card", card),
            button("in"),
            part("plain", "card", plain),
            button("b"),
            line("all", &[1, 3, 4]),
        ])
    };
    let bounds = |view: &Entity<PluginView>, cx: &mut VisualTestContext| {
        let card = control(view, "tile", "c", cx);
        (card, ["in", "b"].map(|key| control(view, "button", key, cx)))
    };
    let view = beside(&root, &sent, tree("短い"), cx);
    let (card, [inner, after]) = bounds(&view, cx);
    let low = card.size.height;
    assert!(card.size.width < px(80.), "{card:?}");
    // The plain one is right after it, and has 12 px and a border around what is in it, as the other.
    let apart = |left: Pixels, right: Pixels| (right - left - px(13.)).abs() < px(1.);
    assert!(apart(card.right(), inner.left()) && apart(inner.right(), after.left()));

    changes(&root, &view, &sent, tree(&"長い文が続く。".repeat(12)), cx);
    let (card, [inner, _]) = bounds(&view, cx);
    assert_eq!((card.left(), card.size.width), (px(900.), px(300.)));
    assert!(
        card.size.height > low + px(20.),
        "it goes on in the next lines: {card:?}"
    );
    assert!(inner.top() > card.bottom());
}

/// A row 300 px wide of a button (`long`) whose label is longer than that, and one (`short`) whose label is not.
fn long_and_short() -> Value {
    of(&[
        labelled("long", &"長い文が続く。".repeat(12)),
        button("short"),
        line("all", &[0, 1]),
    ])
}

/// 4rtofl/Gasho.GPUI#1039 (1): a button whose label is longer than the row it is in ends where the row does, and its
/// label goes on in the next lines.
#[gpui::test]
fn a_long_label_goes_on_in_the_next_lines_of_its_button(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = beside(&root, &sent, long_and_short(), cx);
    let button = control(&view, "button", "long", cx);
    assert_eq!(button.left(), px(900.));
    assert!(button.right() <= px(1200.), "it goes out of its row: {button:?}");
    let [long, short] = ["long", "short"].map(|key| label_at(&view, key, cx).unwrap().size.height);
    assert!(long >= short * 2., "{long:?}, a line is {short:?}");
}

/// 4rtofl/Gasho.GPUI#1039 (2): a button whose label is shorter than the row is as wide as that, and one line high.
#[gpui::test]
fn a_short_label_beside_a_long_one_has_its_button_as_wide_as_itself(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = beside(&root, &sent, long_and_short(), cx);
    let button = control(&view, "button", "short", cx);
    let label = label_at(&view, "short", cx).unwrap();
    // 10 px and a border on each side of it.
    assert_eq!(button.size, size(label.size.width + px(22.), px(30.)));
    assert!(button.size.width < px(100.), "{button:?}");
}

/// 4rtofl/Gasho.GPUI#851 (11): how far a view is scrolled belongs to its root: another starts at its top, and the one before
/// comes back where it was.
#[gpui::test]
fn how_far_a_view_is_scrolled_belongs_to_its_root(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let long = |key: &str| of(&[text("t", &lines(100)), stack(key, "stretch", &[0])]);
    let view = beside(&root, &sent, long("list"), cx);
    let scroll = view.read_with(cx, |view, _| view.scroll.clone());
    assert!(scroll.max_offset().y > px(100.));
    scroll.set_offset(point(px(0.), px(-90.)));
    redraw(&root, cx);
    changes(&root, &view, &sent, long("detail"), cx);
    assert_eq!(scroll.offset().y, px(0.));
    changes(&root, &view, &sent, long("list"), cx);
    assert_eq!(scroll.offset().y, px(-90.));
}

/// The column `list` of 60 rows, each two buttons high (`a0` over `b0`), which are made as they come into view.
fn high_rows() -> Vec<Value> {
    let mut nodes = Vec::new();
    for i in 0..60 {
        nodes.push(button(&format!("a{i}")));
        nodes.push(button(&format!("b{i}")));
        nodes.push(stack(&format!("r{i}"), "stretch", &[3 * i, 3 * i + 1]));
    }
    let rows: Vec<usize> = (0..60).map(|i| 3 * i + 2).collect();
    nodes.push(stack("list", "stretch", &rows));
    nodes
}

/// The first of [`high_rows`] that starts in the place of the view, and where it does.
fn first_row(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> (usize, Pixels) {
    (0..60)
        .find_map(|i| {
            let at = label_at(view, &format!("a{i}"), cx)?.top();
            (at >= px(100.)).then_some((i, at))
        })
        .expect("a row is in view")
}

/// Scrolled to `to`, and drawn there: the view is told, as by the wheel, for what scrolls in it not to be drawn from the
/// cache where it was.
fn scrolls_to(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    scroll: &ScrollHandle,
    to: Pixels,
    cx: &mut VisualTestContext,
) {
    scroll.set_offset(point(px(0.), to));
    view.update(cx, |_, cx| cx.notify());
    place(root, view, cx);
    place(root, view, cx);
}

/// What takes the place of a list as one of its rows is pressed.
fn detail() -> Value {
    of(&[text("said", "くわしく"), stack("detail", "stretch", &[0])])
}

/// 4rtofl/Gasho.GPUI#851 (11): a long list, the rows of which are made as they come into view, comes back with the same row
/// at its top, however high they are.
#[gpui::test]
fn a_long_list_comes_back_with_the_same_row_at_its_top(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = beside(&root, &sent, of(&high_rows()), cx);
    let high = label_at(&view, "a1", cx).unwrap().top() - label_at(&view, "a0", cx).unwrap().top();
    assert!(high > px(50.), "higher than a row is taken to be: {high:?}");
    let scroll = view.read_with(cx, |view, _| view.scroll.clone());
    for to in [-200., -420.] {
        scrolls_to(&root, &view, &scroll, px(to), cx);
    }
    let left = (scroll.offset().y, first_row(&view, cx));
    assert!(left.1.0 > 0);
    changes(&root, &view, &sent, detail(), cx);
    assert_eq!(scroll.offset().y, px(0.));
    changes(&root, &view, &sent, of(&high_rows()), cx);
    assert_eq!((scroll.offset().y, first_row(&view, cx)), left);
}

/// 4rtofl/Gasho.GPUI#851 (11): so does one in a part of a split, which scrolls on its own.
#[gpui::test]
fn a_long_list_in_a_split_comes_back_with_the_same_row_at_its_top(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let list = || {
        let mut nodes = high_rows();
        let main = nodes.len() - 1;
        nodes.push(text("beside", "横"));
        nodes.push(part("side", "scroll", json!({"followEnd": false, "child": main + 1})));
        let split = json!({"main": main, "side": main + 2, "sideFirst": false, "sideWidth": 100, "mainWidth": 150,
            "narrow": "side-below"});
        nodes.push(part("s", "split", split));
        filling(&nodes)
    };
    let view = beside(&root, &sent, list(), cx);
    view.update(cx, |view, cx| {
        view.placed.high = true;
        cx.notify();
    });
    changes(&root, &view, &sent, list(), cx);
    let key = kept_by(&view, "s", cx);
    // The main part's.
    let scroll = view.read_with(cx, |view, _| view.kept.scroll_of(&key, 1));
    assert!(scroll.max_offset().y > px(1000.));
    for to in [-200., -420.] {
        scrolls_to(&root, &view, &scroll, px(to), cx);
    }
    let left = (scroll.offset().y, first_row(&view, cx));
    assert!(left.1.0 > 0);
    changes(&root, &view, &sent, detail(), cx);
    changes(&root, &view, &sent, list(), cx);
    assert_eq!((scroll.offset().y, first_row(&view, cx)), left);
}

/// 4rtofl/Gasho.GPUI#851 (11): a view with a split that has no room for its parts side by side, which are lower so, comes
/// back where it was.
#[gpui::test]
fn a_split_with_no_room_comes_back_where_it_was(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    // 285 px, of the 300 the view has, but not in a card.
    let split = json!({"main": 2, "side": 5, "sideFirst": false, "sideWidth": 100, "mainWidth": 185,
        "narrow": "side-below"});
    let card = json!({"tone": "neutral", "selected": false, "children": [6]});
    let shown = of(&[
        button("main"),
        text("long", &lines(100)),
        stack("mains", "stretch", &[0, 1]),
        button("side"),
        text("short", &lines(60)),
        stack("sides", "stretch", &[3, 4]),
        part("s", "split", split),
        part("c", "card", card),
        stack("list", "stretch", &[7]),
    ]);
    let view = beside(&root, &sent, shown.clone(), cx);
    let (main, side) = (
        control(&view, "button", "main", cx),
        control(&view, "button", "side", cx),
    );
    assert!(side.left() == main.left() && side.top() > main.bottom());
    let scroll = view.read_with(cx, |view, _| view.scroll.clone());
    let to = px(50.) - scroll.max_offset().y;
    scrolls_to(&root, &view, &scroll, to, cx);
    changes(&root, &view, &sent, detail(), cx);
    changes(&root, &view, &sent, shown, cx);
    assert_eq!(scroll.offset().y, to);
}

/// 4rtofl/Gasho.GPUI#851 (11): what holds a Markdown that takes long to read, shown lower as it is written meanwhile, comes
/// back where it was once that is read: a view, and a scroller in one.
#[gpui::test]
fn a_markdown_not_read_yet_comes_back_where_it_was(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = beside(&root, &sent, detail(), cx);
    view.read_with(cx, |view, _| view.kept.slow.set(true));
    let headings: Vec<String> = (0..60).map(|n| format!("# 見出し {n}")).collect();
    let markdown = part(
        "m",
        "markdown",
        json!({"text": headings.join("\n"), "images": [], "links": []}),
    );
    let within = json!({"maxHeight": 300, "followEnd": false, "child": 0});
    let whole = of(&[markdown.clone(), stack("list", "stretch", &[0])]);
    let inner = of(&[markdown, part("s", "scroll", within), stack("list", "stretch", &[1])]);
    for (shown, in_one) in [(whole, false), (inner, true)] {
        changes(&root, &view, &sent, shown.clone(), cx);
        let scroll = if in_one {
            let key = kept_by(&view, "s", cx);
            view.read_with(cx, |view, _| view.kept.scroll_of(&key, 0))
        } else {
            view.read_with(cx, |view, _| view.scroll.clone())
        };
        let to = px(10.) - scroll.max_offset().y;
        assert!(to < px(-1500.), "it is read: {to:?}");
        scrolls_to(&root, &view, &scroll, to, cx);
        changes(&root, &view, &sent, detail(), cx);
        changes(&root, &view, &sent, shown, cx);
        assert_eq!(scroll.offset().y, to, "in a scroller: {in_one}");
        changes(&root, &view, &sent, detail(), cx);
    }
}

/// 4rtofl/Gasho.GPUI#851 (11): one with an image comes back where it was once that has come, also where it was left again
/// before; and stays where the person scrolled it meanwhile.
#[gpui::test]
fn an_image_on_its_way_comes_back_where_it_was(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let image = json!({"src": FACE, "alt": "顔", "maxWidth": 200, "round": false});
    let shown = of(&[
        text("t", &lines(100)),
        part("i", "image", image),
        stack("list", "stretch", &[0, 1]),
    ]);
    let view = beside(&root, &sent, detail(), cx);
    // It is let go of as nothing shows it.
    let on_its_way = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            (view.kept.images.borrow_mut()).insert(FACE.into(), MediaEntry::Loading(0));
        });
    };
    let comes = |cx: &mut VisualTestContext| {
        face(&view, cx);
        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        place(&root, &view, cx);
    };
    face(&view, cx);
    changes(&root, &view, &sent, shown.clone(), cx);
    let scroll = view.read_with(cx, |view, _| view.scroll.clone());
    let to = -scroll.max_offset().y;
    scrolls_to(&root, &view, &scroll, to, cx);

    for left_again in [false, true] {
        changes(&root, &view, &sent, detail(), cx);
        on_its_way(cx);
        changes(&root, &view, &sent, shown.clone(), cx);
        assert!(scroll.offset().y > to, "it goes no further yet");
        if left_again {
            changes(&root, &view, &sent, detail(), cx);
            on_its_way(cx);
            changes(&root, &view, &sent, shown.clone(), cx);
        }
        comes(cx);
        assert_eq!(scroll.offset().y, to, "left again: {left_again}");
    }

    changes(&root, &view, &sent, detail(), cx);
    on_its_way(cx);
    changes(&root, &view, &sent, shown, cx);
    scrolls_to(&root, &view, &scroll, px(-300.), cx);
    comes(cx);
    assert_eq!(scroll.offset().y, px(-300.));
}

/// 4rtofl/Gasho.GPUI#851 (4): what a callout and an empty place hold is drawn under their words, and pressed there.
#[test]
fn a_callout_and_an_empty_place_hold_what_they_are_given() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let icon = json!({"name": "dot", "tone": "neutral"});
    let callout =
        json!({"tone": "warning", "title": "気をつけて", "body": "消えます", "children": [0], "actions": [1]});
    let empty = json!({"title": "まだありません", "body": "足してください", "icon": icon, "actions": [3]});
    let tree = of(&[
        text("t", "くわしく"),
        button("undo"),
        part("c", "callout", callout),
        button("add"),
        part("e", "empty", empty),
        stack("all", "stretch", &[2, 4]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    for said in ["気をつけて", "消えます", "くわしく", "まだありません", "足してください"] {
        assert!(written.drew(said), "{said}");
    }
    let dot = cx.debug_bounds("filled-dot").expect("the icon of the empty place");
    assert_eq!(dot.size.width, px(12.));
    let (undo, add) = (
        control(&view, "button", "undo", cx),
        control(&view, "button", "add", cx),
    );
    assert!(undo.bottom() < dot.top() && dot.bottom() < add.top());
    click(&root, add, cx);
    assert_eq!(event(&root, &sent, cx).0, "add");
}

/// 4rtofl/Gasho.GPUI#851 (4): the time left goes on by itself.
#[test]
fn the_time_left_goes_on_by_itself() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let at = gasho_gpui::usage::now_ms() as u64 + 90_000;
    let view = showing(
        &root,
        &sent,
        of(&[part("t", "time", json!({"at": at, "format": "remaining"}))]),
        cx,
    );
    // The clock is the machine's: a slow one is some seconds on.
    let drew = |last: u32| (last - 20..=last).any(|n| written.drew(&format!("{}:{:02}", n / 60, n % 60)));
    assert!(drew(90));
    written.clear();
    view.update(cx, |view, _| view.late = 60_000.);
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert!(drew(30));
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#851 (4): a task of a Markdown is checked where it is written, once until its part answers, and is
/// not where that fails.
#[test]
fn a_task_of_a_markdown_is_checked() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let markdown = |text: &str| {
        let markdown = json!({"text": text, "images": [], "links": [], "onTask": "task"});
        of(&[part("m", "markdown", markdown)])
    };
    let view = showing(&root, &sent, markdown("- [x] 済み\n- [ ] まだ"), cx);
    let now =
        |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.state.text(view.tree.as_ref().unwrap(), 0));
    let (first, second) = (cx.debug_bounds("task-2").unwrap(), cx.debug_bounds("task-15").unwrap());
    click(&root, second, cx);
    assert_eq!(now(cx), "- [x] 済み\n- [x] まだ");
    // Not one more meanwhile.
    click(&root, first, cx);
    assert_eq!(now(cx), "- [x] 済み\n- [x] まだ");
    let value = json!({"tag": "task", "val": {"index": 1, "checked": true}});
    assert_eq!(event(&root, &sent, cx), ("task".into(), value));
    draws(&root, &sent().unwrap(), markdown("- [x] 済み\n- [x] まだ"), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None);

    click(&root, first, cx);
    assert_eq!(now(cx), "- [ ] 済み\n- [x] まだ");
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["value"]["val"], json!({"index": 0, "checked": false}));
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"], "error": "書けません"}),
        cx,
    );
    redraw(&root, cx);
    assert_eq!(now(cx), "- [x] 済み\n- [x] まだ");
    assert!(written.drew("書けません"));
}

/// 4rtofl/Gasho.GPUI#851 (4): the links and the images of a Markdown that others are in the place of; a number alone is
/// no link.
#[test]
fn the_links_and_images_of_a_markdown_are_those_in_their_place() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let markdown = json!({
        "text": "[続き](https://a.example/17) と #18\n\n![図](https://a.example/private.png)",
        "images": [["https://a.example/private.png", FACE]],
        "links": [["https://a.example/17", {"tag": "action", "val": "item"}]],
    });
    let view = in_bubble(&root, "p", cx);
    face(&view, cx);
    draws(&root, &sent().unwrap(), of(&[part("m", "markdown", markdown)]), cx);
    redraw(&root, cx);
    assert!(written.drew("続き と #18"));
    assert!(cx.debug_bounds("reply-image:https://a.example/face.png").is_some());
    let picks = view.read_with(cx, |view, _| view.kept.picks.clone());
    let link = picks.place_in("続き と #18", "続".len()).expect("it is drawn");
    click(&root, Bounds::new(link, size(px(0.), px(0.))), cx);
    assert_eq!(event(&root, &sent, cx), ("item".into(), json!({"tag": "none"})));
    assert_eq!(cx.opened_url(), None);
}

/// 4rtofl/Gasho.GPUI#851 (12): why a press failed is said by the part pressed, until it is pressed again; what else is
/// pressed meanwhile goes on.
#[test]
fn why_a_press_failed_is_said_by_what_was_pressed() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = of(&[button("one"), button("two"), stack("all", "stretch", &[0, 1])]);
    let view = showing(&root, &sent, tree.clone(), cx);
    let (one, two) = (control(&view, "button", "one", cx), control(&view, "button", "two", cx));
    click(&root, one, cx);
    // The same one waits for its answer; another is told in its turn.
    click(&root, one, cx);
    click(&root, two, cx);
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["action"], "one");
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"], "error": "できません"}),
        cx,
    );
    assert_eq!(event(&root, &sent, cx).0, "two");
    draws(&root, &sent().unwrap(), tree, cx);
    redraw(&root, cx);
    assert_eq!(sent(), None);
    assert!(written.drew("できません"));
    // It is between the two.
    let moved = control(&view, "button", "two", cx);
    assert!(moved.top() > two.top());
    click(&root, one, cx);
    assert_eq!(control(&view, "button", "two", cx), two);
    assert_eq!(event(&root, &sent, cx).0, "one");
}

/// What the notices say, each with whether it is of an error.
fn notices(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<(String, bool)> {
    root.update(cx, |root, _| {
        root.live_mut().unwrap().plugin_views.notices.said_for_test()
    })
}

/// 4rtofl/Gasho.GPUI#1182: a press failed, and what was pressed goes with the next tree: a notice says why.
#[gpui::test]
fn why_a_press_failed_is_said_by_a_notice_as_what_was_pressed_goes(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let with = |keys: &[&str]| {
        let mut nodes: Vec<Value> = keys.iter().map(|key| button(key)).collect();
        nodes.push(stack("all", "stretch", &(0..keys.len()).collect::<Vec<_>>()));
        of(&nodes)
    };
    let view = showing(&root, &sent, with(&["one", "two"]), cx);
    let one = control(&view, "button", "one", cx);
    click(&root, one, cx);
    fails(&root, &sent().unwrap(), "できません", cx);
    // It says so itself while it is there, drawn again too.
    shows(&root, &view, &sent, with(&["one", "two"]), cx);
    assert_eq!(notices(&root, cx), []);
    let of_one = kept_by(&view, "one", cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.kept.failures.borrow().get(&of_one).map(String::as_str),
            Some("できません")
        );
    });

    shows(&root, &view, &sent, with(&["two"]), cx);
    let said = [("p：できません".to_owned(), true)];
    assert_eq!(notices(&root, cx), said);
    // Once.
    shows(&root, &view, &sent, with(&["two"]), cx);
    assert_eq!(notices(&root, cx), said);
}

/// 4rtofl/Gasho.GPUI#1182: what was pressed is gone before its press fails: a notice says why, and the view does not too.
#[gpui::test]
fn why_a_press_failed_is_said_by_a_notice_once_what_was_pressed_is_gone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, of(&[button("one")]), cx);
    let one = control(&view, "button", "one", cx);
    click(&root, one, cx);
    let wire = sent().unwrap();
    shows(&root, &view, &sent, of(&[button("two")]), cx);
    fails(&root, &wire, "できません", cx);
    let said = [("p：できません".to_owned(), true)];
    assert_eq!(notices(&root, cx), said);
    view.read_with(cx, |view, _| assert_eq!(view.trouble, None));
    shows(&root, &view, &sent, of(&[button("two")]), cx);
    assert_eq!(notices(&root, cx), said);
}

/// 4rtofl/Gasho.GPUI#1182: why a press failed was said by what was pressed, and the person went on: it is not said again
/// as that goes.
#[gpui::test]
fn why_a_press_failed_is_not_said_again_once_the_person_went_on(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let both = of(&[button("one"), button("two"), stack("all", "stretch", &[0, 1])]);
    let view = showing(&root, &sent, both, cx);
    let one = control(&view, "button", "one", cx);
    click(&root, one, cx);
    fails(&root, &sent().unwrap(), "できません", cx);
    let two = control(&view, "button", "two", cx);
    click(&root, two, cx);
    assert_eq!(event(&root, &sent, cx).0, "two");
    draws(&root, &sent().unwrap(), of(&[button("two")]), cx);
    redraw(&root, cx);
    assert_eq!(notices(&root, cx), []);
}
