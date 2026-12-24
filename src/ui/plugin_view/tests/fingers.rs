// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins' views on a device used by touch (4rtofl/Gasho.GPUI#852's 13), as the app's other screens are there
//! (`touch/tests.rs`): what scrolls, what opens over them, and what is typed in them, over the keyboard.

use std::time::Duration;

use gasho_gpui::plugin::PluginAt;
use gpui::{Point, TouchEvent, TouchId, TouchPhase};

use super::super::super::SidePanel;
use super::super::super::plugin_tree_view::window_stop;
use super::super::super::touch::{set_for_test, typed_in};
use super::super::part_tests::{column, part, text};
use super::super::typing_tests::{self, of};
use super::heads::kit;
use super::pages::{go, page, render, view_of, with};
use super::*;

const WIDTH: f32 = 402.;
const HEIGHT: f32 = 874.;
/// What the status bar takes, and the home indicator.
const TOP: f32 = 62.;
const FOOT: f32 = 34.;
/// Where the keyboard starts.
const KEYBOARD: f32 = 538.;

/// The window of a phone, with the plugin kit on it.
fn phone(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    set_for_test(true);
    let kit = kit(json!({"page": [{"id": "log", "label": "記録"}], "sessionPanel": [{"id": "log", "label": "記録"}]}));
    let (root, cx, sent) = with(app, json!([kit]));
    cx.simulate_resize(size(px(WIDTH), px(HEIGHT)));
    see(&root, HEIGHT - FOOT, cx);
    (root, cx, sent)
}

/// The window is seen from under the status bar down to `foot`.
fn see(root: &Entity<Root>, foot: f32, cx: &mut VisualTestContext) {
    let window = cx.update(|window, _| window.window_handle());
    let seen = Bounds::from_corners(point(px(0.), px(TOP)), point(px(WIDTH), px(foot)));
    cx.simulate_window_visual_viewport_change(window, seen);
    settle(root, cx);
}

/// Drawn again once what moves has come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(root, cx);
    }
}

/// The two places a view has to itself.
#[derive(Clone, Copy, Debug)]
enum Place {
    Page,
    Panel,
}

/// The view of the place, which shows `tree`.
fn open(
    root: &Entity<Root>,
    place: Place,
    tree: Value,
    sent: &impl Fn() -> Option<Value>,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    match place {
        Place::Page => go(root, page("kit", "log", &[]), cx),
        Place::Panel => {
            let at = PluginAt {
                plugin: "kit".into(),
                id: "log".into(),
                params: [].into(),
            };
            root.update(cx, |root, cx| root.open_panel(SidePanel::Plugin(at), cx));
            redraw(root, cx);
        }
    }
    let wire = render(sent);
    draws(root, &wire, tree, cx);
    settle(root, cx);
    view_of(root, &wire, cx)
}

fn long(key: &str) -> Value {
    let lines: Vec<String> = (0..80).map(|n| format!("行 {n}")).collect();
    text(key, &lines.join("\n"))
}

fn field(key: &str) -> Value {
    typing_tests::field(key, json!({}))
}

fn touches(phase: TouchPhase, position: Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_event(TouchEvent {
        id: TouchId(1),
        phase,
        position,
        predicted_position: None,
        force: None,
    });
}

fn tap(root: &Entity<Root>, at: Bounds<Pixels>, cx: &mut VisualTestContext) {
    touches(TouchPhase::Started, at.center(), cx);
    touches(TouchPhase::Ended, at.center(), cx);
    settle(root, cx);
}

/// A finger moved by `x` and `y` from `at`.
fn moved(root: &Entity<Root>, at: Point<Pixels>, (x, y): (f32, f32), cx: &mut VisualTestContext) {
    touches(TouchPhase::Started, at, cx);
    for part in [1. / 3., 2. / 3., 1.] {
        touches(TouchPhase::Moved, at + point(px(x), px(y)) * part, cx);
    }
    touches(TouchPhase::Cancelled, at + point(px(x), px(y)), cx);
    settle(root, cx);
}

/// The end of `view` is scrolled to.
fn to_end(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    view.read_with(cx, |view, _| view.scroll.scroll_to_bottom());
    settle(root, cx);
}

/// That what `selector` names lies in what is seen of the window, down to `foot`.
#[track_caller]
fn assert_seen(selector: &str, foot: f32, cx: &mut VisualTestContext) {
    let at = cx.debug_bounds(selector.to_owned().leak());
    let at = at.unwrap_or_else(|| panic!("{selector} is drawn"));
    assert!(
        at.top() >= px(TOP) && at.bottom() <= px(foot) && at.left() >= px(0.) && at.right() <= px(WIDTH),
        "{selector} at {at:?}, seen from {TOP} to {foot}"
    );
}

/// That the field typed in lies in what is seen of what it is in, over the keyboard.
#[track_caller]
fn assert_typed_in_view(place: &str, cx: &mut VisualTestContext) {
    let (field, seen) = cx.update(|window, cx| {
        let typed = typed_in(window, cx).unwrap_or_else(|| panic!("{place}: a field is typed in"));
        (typed.bounds, typed.seen(window))
    });
    assert!(
        field.top() >= seen.top() && field.bottom() <= seen.bottom() && field.bottom() <= px(KEYBOARD),
        "{place}: {field:?} in {seen:?}"
    );
}

/// 4rtofl/Gasho.GPUI#852 (13): a finger moved across scrolls what is wide in a view, and not the view down; moved up, from
/// there too, it scrolls the view.
#[test]
fn a_finger_moved_across_a_view_does_not_scroll_it_down() {
    for place in [Place::Page, Place::Panel] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = phone(&mut app);
        let diff = format!("--- a/a\n+++ b/a\n@@ -1 +1 @@\n-前\n+{}\n", "長い行 ".repeat(100));
        let tree = of(&[part("d", "diff", json!(diff)), long("t"), column("c", [0, 1])]);
        let view = open(&root, place, tree, &sent, cx);
        let kept = kept_by(&view, "d", cx);
        let (down, wide) = view.read_with(cx, |view, _| (view.scroll.clone(), view.kept.scroll_of(&kept, 0)));
        assert!(down.max_offset().y > px(400.), "{place:?}: {:?}", down.max_offset());

        let line = wide.bounds().center();
        moved(&root, line, (-120., -20.), cx);
        assert!(wide.offset().x < px(-60.), "{place:?}: {:?}", wide.offset());
        assert_eq!(down.offset().y, px(0.), "{place:?}");
        let under = point(line.x, px(KEYBOARD));
        moved(&root, under, (-120., -20.), cx);
        assert_eq!(down.offset().y, px(0.), "{place:?}");

        for from in [line, under] {
            let before = down.offset().y;
            moved(&root, from, (0., -60.), cx);
            assert!(down.offset().y < before, "{place:?}: from {from:?}");
        }
    }
}

/// 4rtofl/Gasho.GPUI#852 (13): the windows, the lists and the dialogs of a view lie in what is seen of the window, over the
/// keyboard too.
#[test]
fn what_a_view_opens_lies_in_what_is_seen_of_the_window() {
    let entries: Vec<Value> = (0..40)
        .map(|n| {
            let press = json!({"tag": "action", "val": "do"});
            json!({"tag": "item", "val": {"label": format!("項目 {n}"), "press": press, "danger": false,
                "disabled": false}})
        })
        .collect();
    let options: Vec<Value> = (0..40)
        .map(|n| json!({"value": n.to_string(), "label": format!("候補 {n}"), "checked": false, "disabled": false}))
        .collect();
    let opened = json!({"label": "開く", "style": "secondary", "disabled": false});
    let nodes = [
        long("t"),
        long("inside"),
        part(
            "popover",
            "popover",
            typing_tests::with(opened.clone(), json!({"stayOpen": false, "children": [1]})),
        ),
        part(
            "menu",
            "menu",
            typing_tests::with(opened.clone(), json!({"entries": entries})),
        ),
        part(
            "picker",
            "picker",
            typing_tests::with(
                opened,
                json!({"options": options, "multiple": false, "onPick": "pick", "busy": false, "more": false}),
            ),
        ),
        column("c", [0, 2, 3, 4]),
    ];
    for place in [Place::Page, Place::Panel] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = phone(&mut app);
        let view = open(&root, place, of(&nodes), &sent, cx);
        for what in ["popover", "menu", "picker"] {
            see(&root, HEIGHT - FOOT, cx);
            to_end(&root, &view, cx);
            let opener = control(&view, what, what, cx);
            tap(&root, opener, cx);
            let kept = kept_by(&view, what, cx);
            let window = match what {
                "menu" => format!("menu-list-{kept}"),
                _ => window_stop(&kept),
            };
            for foot in [HEIGHT - FOOT, KEYBOARD] {
                see(&root, foot, cx);
                assert_seen(&window, foot, cx);
            }
            cx.simulate_keystrokes("escape");
            settle(&root, cx);
            assert!(cx.debug_bounds(window.leak()).is_none(), "{place:?}: {what} is closed");
        }
    }

    for wide in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = phone(&mut app);
        let dialog = json!({"title": "作る", "wide": wide, "children": [0], "actions": [1]});
        let tree = of(&[
            long("t"),
            typing_tests::button("do", json!({})),
            part("d", "dialog", dialog),
            column("c", [2]),
        ]);
        open(&root, Place::Page, tree, &sent, cx);
        for foot in [HEIGHT - FOOT, KEYBOARD] {
            see(&root, foot, cx);
            assert_seen("plugin-dialog", foot, cx);
        }
    }
}

/// 4rtofl/Gasho.GPUI#852 (13): the field typed in, low in a view or in its dialog, is not behind the keyboard.
#[test]
fn a_field_of_a_view_is_typed_in_over_the_keyboard() {
    for place in [Place::Page, Place::Panel] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = phone(&mut app);
        let view = open(
            &root,
            place,
            of(&[long("t"), field("note"), column("c", [0, 1])]),
            &sent,
            cx,
        );
        to_end(&root, &view, cx);
        let at = control(&view, "field", "note", cx);
        assert!(at.top() > px(KEYBOARD), "{place:?}: {at:?} is low");
        tap(&root, at, cx);
        see(&root, KEYBOARD, cx);
        assert_typed_in_view(&format!("{place:?}"), cx);
    }

    let mut app = TestAppContext::single();
    let (root, cx, sent) = phone(&mut app);
    let dialog = json!({"title": "作る", "wide": false, "children": [0, 1], "actions": []});
    // All of it is seen without the keyboard, and not over that.
    let nodes = [
        text("t", &["行"; 20].join("\n")),
        field("note"),
        part("d", "dialog", dialog),
        column("c", [2]),
    ];
    let view = open(&root, Place::Page, of(&nodes), &sent, cx);
    let at = control(&view, "field", "note", cx);
    assert!(at.top() > px(KEYBOARD), "the dialog: {at:?} is low");
    tap(&root, at, cx);
    see(&root, KEYBOARD, cx);
    assert_typed_in_view("the dialog", cx);
}
