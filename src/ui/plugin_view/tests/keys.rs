// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of the views' buttons beside a conversation (4rtofl/Gasho.GPUI#853, 10): they press them once the message box
//! was left for the conversation, which has the focus still, and are typed in it else.

use gpui::{KeyUpEvent, Keystroke};

use super::super::typing_tests::{self, of, row, wait, with};
use super::life::open_panel;
use super::pages::render;
use super::panels::{placed, screen};
use super::*;

/// The key `key` goes down, and is let go for good after `ms`: it comes again meanwhile, as under X11.
fn holds(root: &Entity<Root>, key: &'static str, ms: u64, cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse(key).unwrap();
    for _ in 0..=ms / 250 {
        cx.simulate_keystrokes(key);
        wait(root, 250.min(ms), cx);
    }
    cx.simulate_event(KeyUpEvent { keystroke });
    wait(root, 30, cx);
}

/// The actions of the events sent, each answered, with `shown` again.
fn pressed(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: &Value,
    cx: &mut VisualTestContext,
) -> Vec<String> {
    let mut actions = Vec::new();
    while let Some(wire) = sent() {
        if wire["type"] == "plugin.view.event" {
            actions.push(wire["event"]["action"].as_str().unwrap().to_owned());
            let answer = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []});
            says(root, answer, cx);
        } else if wire["type"] == "plugin.view.render" {
            draws(root, &wire, shown.clone(), cx);
        }
        redraw(root, cx);
    }
    actions
}

/// The text of the message box, which is emptied.
fn message(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.update(cx, |root, cx| {
        root.inputs[INPUT].update(cx, |input, cx| {
            let text = input.text().to_owned();
            input.set_text("", cx);
            text
        })
    })
}

#[gpui::test]
fn the_keys_press_buttons_once_the_message_box_is_left(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    open_panel(&root, "1", cx);
    let shortcut = |key: &str, hold: u32, more: Value| {
        typing_tests::button(key, with(json!({"shortcut": {"key": key, "holdMs": hold}}), more))
    };
    let shown = of(&[
        shortcut("a", 0, json!({})),
        shortcut("1", 800, json!({})),
        shortcut("c", 0, json!({"disabled": true})),
        row(&[0, 1, 2]),
    ]);
    draws(&root, &render(&sent), shown.clone(), cx);
    redraw(&root, cx);
    let message_box = cx.debug_bounds("message-box").expect("the box is drawn");
    let above = point(message_box.center().x, message_box.top() - px(200.));
    let clicks = |at: gpui::Point<Pixels>, cx: &mut VisualTestContext| {
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_click(at, Modifiers::none());
        redraw(&root, cx);
    };

    // The session is only open, and then the box pressed.
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            window.focus(&root.focus(INPUT, cx), cx);
            // The tests' root is not told of what is typed, as `Root::new`'s is.
            let input = root.inputs[INPUT].clone();
            cx.subscribe_in(&input, window, |root, _, event, window, cx| {
                root.input_event(INPUT, event, window, cx)
            })
            .detach();
        });
    });
    redraw(&root, cx);
    holds(&root, "a", 0, cx);
    assert_eq!(message(&root, cx), "a", "the session is open");
    clicks(message_box.center(), cx);
    holds(&root, "a", 0, cx);
    assert_eq!(message(&root, cx), "a", "the box is pressed");
    assert!(pressed(&root, &sent, &shown, cx).is_empty());

    // The conversation is pressed: a key does what its button does, also one held down, and is not typed, nor as it is
    // held on after that.
    clicks(above, cx);
    holds(&root, "a", 500, cx);
    assert_eq!(pressed(&root, &sent, &shown, cx), ["a"]);
    clicks(above, cx);
    holds(&root, "1", 1500, cx);
    assert_eq!(pressed(&root, &sent, &shown, cx), ["1"]);
    assert_eq!(message(&root, cx), "");

    // What is not a button's, or that of one that cannot be pressed, is typed; and what comes after it.
    clicks(above, cx);
    holds(&root, "c", 0, cx);
    holds(&root, "a", 0, cx);
    assert_eq!(message(&root, cx), "ca");
    clicks(above, cx);
    holds(&root, "x", 0, cx);
    holds(&root, "a", 0, cx);
    assert_eq!(message(&root, cx), "xa");
    clicks(above, cx);
    holds(&root, "space", 0, cx);
    assert_eq!(message(&root, cx), " ");
    assert!(pressed(&root, &sent, &shown, cx).is_empty());
}
