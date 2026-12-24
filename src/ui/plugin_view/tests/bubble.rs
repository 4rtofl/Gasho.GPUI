// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What closes the bubble over the text picked, and what does not (4rtofl/Gasho.GPUI#852's 17): a press out of it, in the
//! conversation or not, as gasho-web's `useAnswerSelection` has it.

use gpui::{MouseButton, MouseDownEvent, MouseUpEvent, Point};

use super::super::part_tests::part;
use super::super::typing_tests::asks;
use super::*;

/// Where what `selector` names is drawn.
#[track_caller]
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    (cx.debug_bounds(selector)).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Pressed at `at` for the `clicks`th time in a row, and let go.
fn press(root: &Entity<Root>, at: Point<Pixels>, clicks: usize, cx: &mut VisualTestContext) {
    let (button, modifiers) = (MouseButton::Left, Modifiers::none());
    cx.simulate_event(MouseDownEvent {
        button,
        position: at,
        modifiers,
        click_count: clicks,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        button,
        position: at,
        modifiers,
        click_count: clicks,
    });
    redraw(root, cx);
}

/// What the plugin p adds to the text picked, offered at `at`.
fn offered(root: &Entity<Root>, at: Point<Pixels>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let item = item(root, "p");
        root.show_menu(vec![item], of_s1(), at, cx);
    });
    redraw(root, cx);
}

/// Whether the menu or the view is open.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, _| {
        root.live_mut().unwrap().plugin_views.bubble.around().is_some()
    })
}

/// A place from which the bubble goes out of the conversation, over the sidebar: what is at its left is out of it.
fn over_the_sidebar(cx: &mut VisualTestContext) -> Point<Pixels> {
    point(bounds(cx, "conversation").left() - px(220.), px(500.))
}

/// The view in the bubble opened by its item there, showing `shown`.
fn hanging(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let at = over_the_sidebar(cx);
    offered(root, at, cx);
    let item = bounds(cx, "plugin-view-item-0").center();
    assert!(!bounds(cx, "conversation").contains(&item));
    press(root, item, 1, cx);
    let view = root.update(cx, |root, _| {
        let views = &root.live_mut().unwrap().plugin_views;
        let instance = views.bubble.view().expect("a press on the item opens its view");
        views.get(instance).unwrap().clone()
    });
    draws(root, &sent().unwrap(), shown, cx);
    redraw(root, cx);
    view
}

/// 4rtofl/Gasho.GPUI#852 (17): a press on the message box, the sidebar, the header or the footer closes the menu and the
/// view, as one in the conversation does.
#[gpui::test]
fn a_press_out_of_the_conversation_closes_the_bubble(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let conversation = bounds(cx, "conversation");
    let beside = |x: Pixels, y: Pixels| {
        let at = point(x, y);
        assert!(!conversation.contains(&at), "{at:?} is in {conversation:?}");
        at
    };
    let across = conversation.center().x;
    let places = [
        ("the conversation", point(across, conversation.top() + px(20.))),
        ("the message box", bounds(cx, "message-box").center()),
        (
            "the sidebar",
            beside(conversation.left() - px(20.), conversation.center().y),
        ),
        ("the header", beside(across, conversation.top() - px(6.))),
        ("the footer", bounds(cx, "session-footer").center()),
    ];
    for (place, at) in places {
        offered(&root, point(px(500.), px(200.)), cx);
        assert!(!bounds(cx, "plugin-view-menu").contains(&at) && open(&root, cx));
        press(&root, at, 1, cx);
        assert!(!open(&root, cx), "the menu closes by a press on {place}");
        assert_eq!(sent(), None);

        in_bubble(&root, "p", cx);
        draws(&root, &sent().unwrap(), tree("p", &[]), cx);
        redraw(&root, cx);
        assert!(!bounds(cx, "plugin-view").contains(&at));
        press(&root, at, 1, cx);
        assert!(!open(&root, cx), "the view closes by a press on {place}");
        assert_eq!(sent().unwrap()["type"], "plugin.view.close");
    }
}

/// 4rtofl/Gasho.GPUI#852 (17): a press in the bubble does not close it where it goes out of the conversation; nor do the
/// rest of the presses of a button in it, its view smaller by then.
#[gpui::test]
fn a_press_in_the_bubble_out_of_the_conversation_does_not_close_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let conversation = bounds(cx, "conversation");
    let view = hanging(&root, &sent, tree("p", &[button("押す", "go")]), cx);
    let go = control(&view, "button", "go", cx).center();
    assert!(!conversation.contains(&go), "{go:?} is in {conversation:?}");
    press(&root, go, 1, cx);
    let event = sent().unwrap();
    assert_eq!(event["event"]["action"], "go");
    let bubble = bounds(cx, "plugin-view");
    press(&root, bubble.origin + point(px(6.), px(6.)), 1, cx);
    assert!(open(&root, cx));

    let answer = json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": []});
    says(&root, answer, cx);
    draws(&root, &sent().unwrap(), tree("p", &[]), cx);
    redraw(&root, cx);
    let under = point(go.x, bubble.bottom() + px(20.));
    assert!(!bounds(cx, "plugin-view").contains(&under) && !conversation.contains(&under));
    press(&root, under, 2, cx);
    assert!(open(&root, cx));
    assert_eq!(sent(), None);
    press(&root, under, 1, cx);
    assert!(!open(&root, cx));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.GPUI#852 (17): what the view opened out of the bubble, a list or a question, is pressed without closing
/// it.
#[gpui::test]
fn what_the_view_opened_out_of_the_bubble_does_not_close_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let conversation = bounds(cx, "conversation");
    let options = ["a", "b", "c", "d"].map(|value| json!({"value": value, "label": value}));
    let select = part(
        "s",
        "select",
        json!({"name": "s", "label": "選ぶ", "options": options, "value": "a", "onChange": "picked"}),
    );
    let mut remove = button("消す", "remove");
    remove["part"]["val"]["confirm"] = json!("本当に消しますか？");
    let shown = tree("p", &[remove, select]);
    let view = hanging(&root, &sent, shown.clone(), cx);

    let at = control(&view, "select", "s", cx).center();
    press(&root, at, 1, cx);
    let choice = bounds(cx, "choice-3").center();
    assert!(!bounds(cx, "plugin-view").contains(&choice) && !conversation.contains(&choice));
    press(&root, choice, 1, cx);
    assert!(open(&root, cx));
    let event = sent().unwrap();
    assert_eq!(event["event"]["value"], json!({"tag": "text", "val": "d"}));
    let answer = json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": []});
    says(&root, answer, cx);
    draws(&root, &sent().unwrap(), shown, cx);
    redraw(&root, cx);

    let at = control(&view, "button", "remove", cx).center();
    press(&root, at, 1, cx);
    assert!(asks(&root, cx));
    press(&root, point(px(5.), px(5.)), 1, cx);
    assert!(!asks(&root, cx), "a press beside the question closes it alone");
    assert!(open(&root, cx));
    assert_eq!(sent(), None);
}
