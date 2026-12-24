// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a view in a window, pressed and typed in (4rtofl/Gasho.GPUI#840).

use std::time::Duration;

use gpui::{
    Bounds, Entity, Focusable, Image, ImageFormat, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::super::tab_stops::session_tests::redraw;
use super::super::tests::bmp;
use super::super::{MediaEntry, Root};
use super::PluginView;
use super::tests::{
    bubble_open, button, control, draws, in_bubble, invalidate, kept_by, opened, place, says, window, written,
};

/// The part `tag` of `val`, kept by `key`.
pub(super) fn part(key: &str, tag: &str, val: Value) -> Value {
    json!({"key": key, "part": {"tag": tag, "val": val}})
}

pub(super) fn text(key: &str, text: &str) -> Value {
    part(
        key,
        "text",
        json!({"text": text, "style": "normal", "tone": "neutral", "maxLines": null, "selectable": false}),
    )
}

/// A tree of `nodes`, the last of them its root.
pub(super) fn of(nodes: &[Value]) -> Value {
    json!({"nodes": nodes})
}

pub(super) fn column(key: &str, children: impl IntoIterator<Item = usize>) -> Value {
    let children: Vec<usize> = children.into_iter().collect();
    part(
        key,
        "stack",
        json!({"direction": "column", "gap": "none", "align": "stretch", "spread": false, "children": children}),
    )
}

/// The bubble open on a view of the plugin p that shows `shown`.
pub(super) fn showing(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let view = in_bubble(root, "p", cx);
    draws(root, &sent().unwrap(), shown, cx);
    redraw(root, cx);
    view
}

/// Its part draws the view again: `shown`.
pub(super) fn shows(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) {
    invalidate(root, view, cx);
    draws(root, &sent().unwrap(), shown, cx);
    redraw(root, cx);
}

/// The event sent, answered: its action and its value.
pub(super) fn event(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
) -> (String, Value) {
    let wire = sent().expect("an event is sent");
    assert_eq!(wire["type"], "plugin.view.event", "{wire}");
    says(
        root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []}),
        cx,
    );
    redraw(root, cx);
    (
        wire["event"]["action"].as_str().unwrap().to_owned(),
        wire["event"]["value"].clone(),
    )
}

pub(super) fn click(root: &Entity<Root>, at: Bounds<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#840 (1): the Markdown of a view is drawn as an agent's reply is, and its code copied, also where no
/// session is open.
#[test]
fn a_view_s_markdown_is_drawn_as_a_reply_is_with_no_session_open() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let markdown =
        "# 見出し\n\n- 一つめ\n- [続き](https://a.example/next)\n\n|列|\n|---|\n|セル|\n\n```rust\nfn main() {}\n```";
    let view = showing(&root, &sent, of(&[part("m", "markdown", json!(markdown))]), cx);
    for piece in ["見出し", "一つめ", "続き", "列", "セル", "fn main() {}"] {
        assert!(written.drew(piece), "{piece}");
    }
    assert!(!written.drew("# 見出し") && !written.drew("```rust"));
    let copy = cx
        .debug_bounds("code-copy")
        .expect("its code has the button that copies it");
    click(&root, copy, cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("fn main() {}"));
    // Its text is picked out with the mouse, as a reply's.
    let picks = view.read_with(cx, |view, _| view.kept.picks.clone());
    let at = |text: &str, byte: usize| picks.place_in(text, byte).unwrap_or_else(|| panic!("{text} is drawn"));
    let (from, to) = (at("見出し", 0), at("見出し", "見出し".len()));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert_eq!(
        root.read_with(cx, |root, cx| root.picked_text(cx)).as_deref(),
        Some("見出し")
    );

    // Beside a screen of no session, as a page is: the bubble goes with its session.
    root.update(cx, |root, cx| {
        root.live_mut().unwrap().detail = None;
        cx.notify();
    });
    cx.run_until_parked();
    while sent().is_some() {}
    let page = opened(&root, "q", cx);
    let markdown = "# ページ\n\n- 項目\n\n```rust\nlet a = 1;\n```";
    draws(
        &root,
        &sent().unwrap(),
        of(&[part("m", "markdown", json!(markdown))]),
        cx,
    );
    place(&root, &page, cx);
    for piece in ["ページ", "項目", "let a = 1;"] {
        assert!(written.drew(piece), "{piece}");
    }
    assert!(!written.drew("# ページ") && !written.drew("```rust"));
}

/// A Markdown that takes long to read is shown as it is written meanwhile, and so is one given in its place.
#[test]
fn a_markdown_not_read_yet_is_shown_as_it_is_written() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let view = in_bubble(&root, "p", cx);
    view.read_with(cx, |view, _| view.kept.slow.set(true));
    draws(
        &root,
        &sent().unwrap(),
        of(&[part("m", "markdown", json!("# 見出し"))]),
        cx,
    );
    assert!(written.drew("# 見出し") && written.drew("見出し"));
    let next = of(&[part("m", "markdown", json!("## 次の見出し"))]);
    shows(&root, &view, &sent, next, cx);
    assert!(written.drew("## 次の見出し") && written.drew("次の見出し"));
}

/// 4rtofl/Gasho.GPUI#840 (2): an image is as large as it is, within its `max-width`; one that cannot be read says its
/// `alt`.
#[test]
fn an_image_is_as_large_as_it_is_and_one_not_read_says_its_alt() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let image = |key: &str, src: &str, max: Value| {
        part(
            key,
            "image",
            json!({"src": src, "alt": format!("{key} の絵"), "maxWidth": max}),
        )
    };
    const LARGE: &str = "https://a.example/large.png";
    let shown = of(&[
        image("large", LARGE, json!(100)),
        image("gone", "https://a.example/gone.png", Value::Null),
        image("other", "http://a.example/plain.png", Value::Null),
        column("all", 0..3),
    ]);
    let view = in_bubble(&root, "p", cx);
    // Read already: the test asks the web for nothing.
    view.update(cx, |view, cx| {
        let large = Image::from_bytes(ImageFormat::Bmp, bmp(200, 80)).to_image_data(cx.svg_renderer());
        let mut images = view.kept.images.borrow_mut();
        images.insert(LARGE.into(), MediaEntry::Loaded(large.unwrap()));
        images.insert("https://a.example/gone.png".into(), MediaEntry::Failed);
    });
    draws(&root, &sent().unwrap(), shown, cx);
    redraw(&root, cx);
    let drawn = cx
        .debug_bounds("reply-image:https://a.example/large.png")
        .expect("it is drawn");
    assert_eq!(drawn.size, size(px(100.), px(40.)));
    assert!(written.drew("gone の絵") && written.drew("other の絵") && !written.drew("large の絵"));
}

/// An image smaller than its `max-width` takes no more room than it is wide, for what is beside it.
#[gpui::test]
fn a_small_image_takes_the_room_it_is_wide(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    const SMALL: &str = "https://a.example/small.png";
    let view = in_bubble(&root, "p", cx);
    view.update(cx, |view, cx| {
        let small = Image::from_bytes(ImageFormat::Bmp, bmp(20, 10)).to_image_data(cx.svg_renderer());
        (view.kept.images.borrow_mut()).insert(SMALL.into(), MediaEntry::Loaded(small.unwrap()));
    });
    for max in [json!(60), Value::Null] {
        let image = part("i", "image", json!({"src": SMALL, "alt": "", "maxWidth": max}));
        let row = json!({"direction": "row", "gap": "small", "align": "center", "spread": false, "children": [0, 1]});
        let tree = of(&[image, text("t", "となり"), part("r", "stack", row)]);
        if max.is_null() {
            shows(&root, &view, &sent, tree, cx);
        } else {
            draws(&root, &sent().unwrap(), tree, cx);
            redraw(&root, cx);
        }
        let room = cx
            .debug_bounds("reply-picture:https://a.example/small.png")
            .expect("it is drawn");
        assert_eq!(room.size, size(px(20.), px(10.)));
    }
}

/// 4rtofl/Gasho.GPUI#840 (3): the lines of a code past its `max-lines` are folded until the button is pressed.
#[test]
fn the_rest_of_a_code_is_shown_as_its_button_is_pressed() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let code = json!({"text": "行1\n行2\n行3\n行4", "language": "text", "maxLines": 2});
    let view = showing(&root, &sent, of(&[part("c", "code", code)]), cx);
    assert!(written.drew("行2") && !written.drew("行3") && written.drew("残り 2 行を表示"));
    let more = control(&view, "more", "c", cx);
    written.clear();
    click(&root, more, cx);
    assert!(written.drew("行3") && written.drew("行4"));
    assert_eq!(sent(), None, "nothing of it is the part's");
}

/// 4rtofl/Gasho.GPUI#840 (4): a diff shows its files, and the numbers of its lines.
#[test]
fn a_diff_shows_its_files_and_the_numbers_of_its_lines() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let diff = "--- a/src/a.rs\n+++ b/src/a.rs\n@@ -41,2 +41,2 @@\n 前\n-古い\n+新しい\n";
    showing(&root, &sent, of(&[part("d", "diff", json!(diff))]), cx);
    for piece in ["src/a.rs", "+1", "−1", "41", "42", "古い", "新しい"] {
        assert!(written.drew(piece), "{piece}");
    }
    assert!(!written.drew("+++ b/src/a.rs") && !written.drew("--- a/src/a.rs"));
}

/// 4rtofl/Gasho.GPUI#840 (5): a time goes on by itself, its part asked for nothing.
#[test]
fn a_time_goes_on_by_itself() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let at = gasho_gpui::usage::now_ms() as u64 - 60_000;
    let view = showing(
        &root,
        &sent,
        of(&[part("t", "time", json!({"at": at, "format": "relative"}))]),
        cx,
    );
    assert!(written.drew("1 分前"));
    written.clear();
    view.update(cx, |view, _| view.late = 31_000.);
    cx.executor().advance_clock(Duration::from_secs(31));
    cx.run_until_parked();
    assert!(written.drew("2 分前") && !written.drew("1 分前"));
    assert_eq!(sent(), None);
}

fn field_of(value: &str) -> Value {
    part(
        "f",
        "field",
        json!({"name": "f", "label": "f", "kind": "text", "value": value, "placeholder": null, "onChange": "typed"}),
    )
}

/// 4rtofl/Gasho.GPUI#840 (7): `on-change` comes once, half a second after the typing stops, and the field says what the
/// part gives it then.
#[gpui::test]
fn on_change_comes_once_the_typing_stops_and_a_new_value_is_the_field_s(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, of(&[field_of("")]), cx);
    let at = control(&view, "field", "f", cx);
    click(&root, at, cx);
    for key in ["a", "b", "c"] {
        cx.simulate_input(key);
        cx.executor().advance_clock(Duration::from_millis(400));
        cx.run_until_parked();
        assert_eq!(sent(), None, "still typing");
    }
    cx.executor().advance_clock(Duration::from_millis(101));
    cx.run_until_parked();
    assert_eq!(
        event(&root, &sent, cx),
        ("typed".into(), json!({"tag": "text", "val": "abc"}))
    );
    // The answer has the view drawn again.
    let typed = |cx: &mut VisualTestContext| view.read_with(cx, |view, cx| view.fields()[0].read(cx).text().to_owned());
    draws(&root, &sent().unwrap(), of(&[field_of("ABC")]), cx);
    redraw(&root, cx);
    assert_eq!(typed(cx), "ABC");
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(sent(), None, "once");
}

/// A field of one line is as high as a select beside it.
#[gpui::test]
fn a_field_is_as_high_as_a_select(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(
        &root,
        &sent,
        of(&[field_of(""), a_select("a"), column("all", 0..2)]),
        cx,
    );
    let (field, select) = (control(&view, "field", "f", cx), control(&view, "select", "s", cx));
    assert_eq!(field.size, select.size);
}

/// As in gasho-web, a button, a menu and a link in a column (or alone in what holds it) are as wide as their words, and
/// begin where the column does; a field and a select are as wide as the column.
#[gpui::test]
fn a_button_in_a_column_is_as_wide_as_its_words(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let link = part("l", "link", json!({"label": "開く", "url": "https://a.example/"}));
    let tab = json!({"id": "t", "label": "t", "badge": null, "child": 5});
    let nodes = [
        button("保存", "b"),
        a_menu(),
        link,
        field_of(""),
        a_select("a"),
        button("保存", "in-a-tab"),
        part("t", "tabs", json!({"tabs": [tab], "selected": "t", "onChange": null})),
        column("all", [0, 1, 2, 3, 4, 6]),
    ];
    let view = showing(&root, &sent, of(&nodes), cx);
    let field = control(&view, "field", "f", cx);
    assert_eq!(control(&view, "select", "s", cx).size, field.size);
    for (what, key) in [("button", "b"), ("menu", "m"), ("link", "l"), ("button", "in-a-tab")] {
        let at = control(&view, what, key, cx);
        assert_eq!(at.left(), field.left(), "{key}");
        assert!(
            at.size.width > px(0.) && at.size.width < field.size.width / 2.,
            "{key}: {at:?} beside {field:?}"
        );
    }
}

/// Columns side by side begin at the same height, however long each is.
#[gpui::test]
fn what_is_in_a_row_begins_at_its_top_when_it_stretches(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let row = |align: &str| {
        let row = json!({"direction": "row", "gap": "medium", "align": align, "spread": false, "children": [3, 4]});
        let nodes = [
            button("a", "a"),
            button("b", "b"),
            button("c", "c"),
            column("one", [0]),
            column("two", [1, 2]),
            part("row", "stack", row),
        ];
        of(&nodes)
    };
    let view = showing(&root, &sent, row("stretch"), cx);
    let (a, b) = (control(&view, "button", "a", cx), control(&view, "button", "b", cx));
    assert_eq!(a.top(), b.top());
    assert_eq!(b.left(), a.right() + px(8.), "each is as wide as what is in it");
    shows(&root, &view, &sent, row("center"), cx);
    let (a, b) = (control(&view, "button", "a", cx), control(&view, "button", "b", cx));
    assert!(a.top() > b.top(), "in the middle: {a:?}, {b:?}");
}

fn a_select(value: &str) -> Value {
    let options =
        json!([{"value": "ja", "label": "日本語"}, {"value": "en", "label": "英語"}, {"value": "fr", "label": "仏語"}]);
    part(
        "s",
        "select",
        json!({"name": "s", "label": "言葉", "options": options, "value": value, "onChange": "lang"}),
    )
}

fn a_menu() -> Value {
    let item = |label: &str, disabled: bool| json!({"label": label, "action": label, "icon": null, "danger": false, "disabled": disabled});
    part(
        "m",
        "menu",
        json!({"label": "その他", "icon": null, "items": [item("one", false), item("two", true), item("three", false)]}),
    )
}

/// 4rtofl/Gasho.GPUI#840 (8): a select and a menu open as they are pressed, the arrows and Enter pick, and Esc closes the
/// list and not the view.
#[gpui::test]
fn a_select_and_a_menu_open_and_are_picked_from_with_the_keys(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let shown = of(&[a_select("ja"), a_menu(), column("all", 0..2)]);
    let view = showing(&root, &sent, shown.clone(), cx);
    let open = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.kept.open.borrow().is_some());
    let keys = |keys: &str, cx: &mut VisualTestContext| {
        cx.simulate_keystrokes(keys);
        redraw(&root, cx);
    };
    for (what, key) in [("select", "s"), ("menu", "m")] {
        let at = control(&view, what, key, cx);
        click(&root, at, cx);
        assert!(open(cx), "{what} opens");
        // Drawn again under it, it stays open.
        shows(&root, &view, &sent, shown.clone(), cx);
        assert!(open(cx), "{what} stays open");
        keys("escape", cx);
        assert!(!open(cx) && bubble_open(&root, cx), "Esc closes the list alone");
        assert_eq!(sent(), None);
        keys("enter down enter", cx);
        assert!(!open(cx), "{what} is picked from");
        let (action, value) = event(&root, &sent, cx);
        match what {
            "select" => assert_eq!((action.as_str(), value), ("lang", json!({"tag": "text", "val": "en"}))),
            // Past the one that is disabled.
            _ => assert_eq!((action.as_str(), value), ("three", json!({"tag": "none"}))),
        }
        draws(&root, &sent().unwrap(), shown.clone(), cx);
        redraw(&root, cx);
        // A press on what opened it closes it, and one on a choice picks that.
        click(&root, at, cx);
        click(&root, at, cx);
        assert!(!open(cx), "pressed again, it closes");
    }
    let at = control(&view, "select", "s", cx);
    click(&root, at, cx);
    let choice = cx.debug_bounds("choice-2").expect("the list is drawn");
    click(&root, choice, cx);
    assert_eq!(event(&root, &sent, cx).1, json!({"tag": "text", "val": "fr"}));
}

/// 4rtofl/Gasho.GPUI#840 (10): the button at the end of a row is pressed alone; the row, by itself.
#[gpui::test]
fn the_button_at_the_end_of_a_row_is_pressed_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let row =
        json!({"title": "行", "subtitle": null, "icon": null, "trailing": [0], "action": "row", "selected": false});
    let shown = of(&[button("消す", "remove"), part("r", "row", row)]);
    let view = showing(&root, &sent, shown.clone(), cx);
    let at = control(&view, "button", "remove", cx);
    click(&root, at, cx);
    assert_eq!(event(&root, &sent, cx).0, "remove");
    draws(&root, &sent().unwrap(), shown, cx);
    redraw(&root, cx);
    assert_eq!(sent(), None, "the row is not pressed with it");
    let at = control(&view, "row", "r", cx);
    cx.simulate_click(point(at.left() + px(12.), at.center().y), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(event(&root, &sent, cx).0, "row");
}

/// `count` rows in a scroller, after `before` lines of text over them.
fn in_a_scroller(before: usize, count: usize) -> Value {
    let mut nodes: Vec<Value> = (0..before).map(|i| text(&format!("t{i}"), "前")).collect();
    nodes.extend((0..count).map(|i| {
        part(
            &format!("r{i}"),
            "row",
            json!({"title": format!("行 {i}"), "subtitle": null, "icon": null, "trailing": [], "action": "go", "selected": false}),
        )
    }));
    nodes.push(part(
        "rows",
        "rows",
        json!((before..before + count).collect::<Vec<_>>()),
    ));
    nodes.push(part("s", "scroll", json!({"maxHeight": 200, "child": before + count})));
    nodes.push(column("all", (0..before).chain([before + count + 1])));
    of(&nodes)
}

/// 4rtofl/Gasho.GPUI#840 (12): how far a part is scrolled stays as parts come before it.
#[gpui::test]
fn how_far_a_part_is_scrolled_stays_as_parts_come_before_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, in_a_scroller(0, 30), cx);
    let kept = kept_by(&view, "s", cx);
    let scrolled = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.kept.scroll_of(&kept, 0).offset().y);
    let position = view.read_with(cx, |view, _| view.kept.scroll_of(&kept, 0).bounds().center());
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-150.))),
        ..Default::default()
    });
    redraw(&root, cx);
    assert_eq!(scrolled(cx), px(-150.));
    shows(&root, &view, &sent, in_a_scroller(3, 30), cx);
    assert_eq!(scrolled(cx), px(-150.));
}

/// 4rtofl/Gasho.GPUI#840 (13): of 3,000 rows, only those in view and a little around them are made at once.
#[gpui::test]
fn of_many_rows_only_those_in_view_are_made(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, in_a_scroller(0, 3000), cx);
    let kept = kept_by(&view, "s", cx);
    let scroll = view.read_with(cx, |view, _| view.kept.scroll_of(&kept, 0));
    // 200px in view, 200px on either side of them, the first and the last: the rows are at least 20px high.
    let most = 600 / 20 + 4;
    let made = |cx: &mut VisualTestContext| {
        view.update(cx, |view, cx| {
            view.kept.made.set(0);
            cx.notify();
        });
        cx.run_until_parked();
        view.read_with(cx, |view, _| view.kept.made.get())
    };
    let first = made(cx);
    assert!((1..=most).contains(&first), "{first} rows made");
    let all = scroll.max_offset().y;
    assert!(all > px(3000. * 20.), "they are as high as they are together: {all:?}");
    scroll.set_offset(point(px(0.), -all / 2.));
    let halfway = made(cx);
    assert!((1..=most).contains(&halfway), "{halfway} rows made");
}

/// A field of `kind`, with nothing in it.
fn a_field(key: &str, kind: &str, on_change: Value) -> Value {
    part(
        key,
        "field",
        json!({"name": key, "label": key, "kind": kind, "value": "", "placeholder": null, "onChange": on_change}),
    )
}

fn typed(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| view.fields()[0].read(cx).text().to_owned())
}

/// The keys go to the view's field.
fn focus_field(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let focus = view.read(cx).fields()[0].read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    });
    redraw(root, cx);
}

/// Enter in a field of lines goes on to the next line, as in a `<textarea>`; Ctrl+Enter sends its form.
#[gpui::test]
fn enter_in_a_field_of_lines_does_not_send_its_form(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let form = json!({"action": "send", "submitLabel": "送る", "children": [0]});
    let shown = of(&[a_field("f", "multiline", Value::Null), part("form", "form", form)]);
    let view = showing(&root, &sent, shown, cx);
    focus_field(&root, &view, cx);
    cx.simulate_keystrokes("a enter b");
    assert_eq!(typed(&view, cx), "a\nb");
    assert_eq!(sent(), None);
    cx.simulate_keystrokes("ctrl-enter");
    assert_eq!(
        event(&root, &sent, cx),
        (
            "send".into(),
            json!({"tag": "form", "val": [["f", {"tag": "text", "val": "a\nb"}]]})
        )
    );
}

/// A form that cannot be sent yet does not take the text of its field for told.
#[gpui::test]
fn a_text_not_sent_with_its_form_is_told_by_its_on_change(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let form = json!({"action": "send", "submitLabel": "送る", "children": [0]});
    let shown = of(&[
        a_field("f", "text", json!("typed")),
        part("form", "form", form),
        button("押す", "go"),
        column("all", 1..3),
    ]);
    let view = showing(&root, &sent, shown, cx);
    let at = control(&view, "button", "go", cx);
    click(&root, at, cx);
    let first = sent().expect("the button is pressed");
    focus_field(&root, &view, cx);
    cx.simulate_keystrokes("a enter");
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.run_until_parked();
    assert_eq!(sent(), None, "one at a time");
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": first["requestId"], "screen": []}),
        cx,
    );
    assert_eq!(sent().unwrap()["type"], "plugin.view.render");
    assert_eq!(
        event(&root, &sent, cx),
        ("typed".into(), json!({"tag": "text", "val": "a"}))
    );
}

/// A text of more lines than its `max-lines` ends in 「…」, also where its lines are its own.
#[test]
fn a_text_past_its_max_lines_is_cut_short() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let lines = |key: &str, max: u32| {
        part(
            key,
            "text",
            json!({"text": "行1\n行2\n行3", "style": "normal", "tone": "neutral", "maxLines": max, "selectable": false}),
        )
    };
    showing(
        &root,
        &sent,
        of(&[lines("a", 1), lines("b", 2), column("all", 0..2)]),
        cx,
    );
    assert!(written.drew("行1…") && written.drew("行2…"));
}

/// The keys of what is at the end of a row are its own: Space on a link presses no row, and is typed in a field.
#[gpui::test]
fn a_key_of_what_a_row_holds_does_not_press_the_row(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let row =
        json!({"title": "行", "subtitle": null, "icon": null, "trailing": [0, 1], "action": "row", "selected": false});
    let shown = of(&[
        part("l", "link", json!({"label": "開く", "url": "https://a.example/"})),
        a_field("f", "text", Value::Null),
        part("r", "row", row),
    ]);
    let view = showing(&root, &sent, shown, cx);
    let focus = |what: &str, key: &str, cx: &mut VisualTestContext| {
        let stop = format!("{what}-{}", kept_by(&view, key, cx));
        cx.update(|window, cx| {
            let focus = view.read(cx).stops.stop(stop, cx).focus.clone();
            window.focus(&focus, cx);
        });
        redraw(&root, cx);
    };
    focus("link", "l", cx);
    cx.simulate_keystrokes("space");
    assert_eq!(sent(), None);
    focus_field(&root, &view, cx);
    cx.simulate_keystrokes("a space b");
    assert_eq!(typed(&view, cx), "a b");
    assert_eq!(sent(), None);
    focus("row", "r", cx);
    cx.simulate_keystrokes("space");
    assert_eq!(event(&root, &sent, cx).0, "row");
}

/// The tab shown, pressed, is no change.
#[gpui::test]
fn the_tab_shown_is_not_picked_again(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tab = |id: &str, child: usize| json!({"id": id, "label": id, "badge": null, "child": child});
    let tabs = json!({"tabs": [tab("a", 0), tab("b", 1)], "selected": "a", "onChange": "tab"});
    let shown = of(&[text("x", "A の中"), text("y", "B の中"), part("t", "tabs", tabs)]);
    let view = showing(&root, &sent, shown.clone(), cx);
    let (a, b) = (control(&view, "tab0", "t", cx), control(&view, "tab1", "t", cx));
    click(&root, a, cx);
    assert_eq!(sent(), None);
    click(&root, b, cx);
    assert_eq!(
        event(&root, &sent, cx),
        ("tab".into(), json!({"tag": "text", "val": "b"}))
    );
    draws(&root, &sent().unwrap(), shown, cx);
    redraw(&root, cx);
    click(&root, b, cx);
    assert_eq!(sent(), None);
}

/// A digit of full width typed within a number is made plain where it is.
#[gpui::test]
fn the_cursor_stays_in_a_number_as_a_digit_of_full_width_is_typed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(&root, &sent, of(&[a_field("f", "number", Value::Null)]), cx);
    focus_field(&root, &view, cx);
    cx.simulate_input("125");
    cx.simulate_keystrokes("left");
    cx.simulate_input("３");
    cx.simulate_input("4");
    assert_eq!(typed(&view, cx), "12345");
}

/// Shift+Tab goes back from a list open and closes it, as Tab goes on.
#[gpui::test]
fn a_list_open_is_closed_as_the_keys_go_back_from_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = showing(
        &root,
        &sent,
        of(&[button("前", "go"), a_select("ja"), column("all", 0..2)]),
        cx,
    );
    let at = control(&view, "select", "s", cx);
    click(&root, at, cx);
    let open = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.kept.open.borrow().is_some());
    assert!(open(cx));
    cx.simulate_keystrokes("shift-tab");
    assert!(!open(cx));
}
