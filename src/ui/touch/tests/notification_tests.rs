// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The home's notifications under a finger (4rtofl/Gasho.GPUI#872, 完了の条件 3): moved down or up from a card, it
//! scrolls the page; moved across, it drags the card.

use super::*;

const CARD: &str = "notification-n1";

/// The home with two notifications, their cards in the middle of the window. Where a finger goes down on them.
fn home(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, Point<Pixels>) {
    let (root, cx) = window(app, true, 0);
    root.update(cx, |root, cx| {
        root.go(Route::Home, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let said =
            |id: &str| json!({"id": id, "machine": "m1", "sessionId": "s1", "at": 0, "kind": "done", "title": id});
        live.machines.notifications = serde_json::from_value(json!([said("n1"), said("n2")])).expect("notifications");
    });
    settle(&root, cx);
    let middle = laid(cx, CARD).center().y + offset(&root, cx) * -1.;
    root.update(cx, |root, cx| {
        let up = (px(HEIGHT / 2.) - middle).min(px(-100.));
        root.home.read(cx).scroll.set_offset(point(px(0.), up));
    });
    settle(&root, cx);
    let at = laid(cx, CARD).center();
    assert!(at.y > px(TOP) && at.y < px(HEIGHT - FOOT), "{at:?} is seen");
    (root, cx, at)
}

fn offset(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
    root.read_with(cx, |root, cx| root.home.read(cx).scroll.offset().y)
}

/// A finger goes down at `at` and moves by `by`, and stays down.
fn hold(root: &Entity<Root>, cx: &mut VisualTestContext, at: Point<Pixels>, by: Point<Pixels>) {
    send(cx, TouchPhase::Started, at);
    for part in [0.25, 0.5, 1.] {
        send(cx, TouchPhase::Moved, at + by * part);
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

#[test]
fn a_finger_moved_up_or_down_from_a_notification_scrolls_the_home() {
    for by in [-60., 60.] {
        let mut app = TestAppContext::single();
        let (root, cx, at) = home(&mut app);
        let (from, left) = (offset(&root, cx), laid(cx, CARD).left());
        // A little to the right too, as a finger goes.
        hold(&root, cx, at, point(px(12.), px(by)));
        assert_eq!(offset(&root, cx), from + px(by));
        assert_eq!(laid(cx, CARD).left(), left, "the card goes with the page alone");
        send(cx, TouchPhase::Cancelled, at + point(px(12.), px(by)));
    }
}

#[test]
fn a_finger_moved_across_a_notification_drags_it_and_leaves_the_home_where_it_is() {
    let mut app = TestAppContext::single();
    let (root, cx, at) = home(&mut app);
    let (from, card, behind) = (offset(&root, cx), laid(cx, CARD), laid(cx, "notification-n2"));
    hold(&root, cx, at, point(px(40.), px(8.)));
    let dragged = laid(cx, CARD);
    assert_eq!(dragged.left(), card.left() + px(40.));
    assert_eq!(dragged.top(), card.top());
    assert_eq!(
        laid(cx, "notification-n2").left(),
        behind.left(),
        "the card behind it stays"
    );
    assert_eq!(offset(&root, cx), from);
    send(cx, TouchPhase::Cancelled, at + point(px(40.), px(8.)));
}
