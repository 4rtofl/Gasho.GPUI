// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of revision 2 that are typed and picked in, in a window (4rtofl/Gasho.GPUI#851).

use std::time::Duration;

use gpui::{Entity, EntityInputHandler, Focusable, Modifiers, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::super::Root;
use super::super::dialogs::Dialog;
use super::super::tab_stops::session_tests::redraw;
use super::PluginView;
use super::part_tests::{click, event, part, showing, shows};
use super::tests::{control, draws, in_bubble, opened, place, says, window, written};

/// A tree of revision 2 of `nodes`, the last of them its root.
pub(super) fn of(nodes: &[Value]) -> Value {
    json!({"nodes": nodes, "fill": false})
}

/// `val` with `more` in it too.
pub(super) fn with(mut val: Value, more: Value) -> Value {
    for (name, value) in more.as_object().unwrap() {
        val[name] = value.clone();
    }
    val
}

pub(super) fn field(key: &str, more: Value) -> Value {
    let val = json!({"name": key, "label": key, "kind": "text", "value": "", "disabled": false, "autofocus": false,
        "keepDraft": false});
    part(key, "field", with(val, more))
}

pub(super) fn submit(action: &str, more: Value) -> Value {
    with(
        json!({"label": action, "action": action, "style": "primary", "disabled": false}),
        more,
    )
}

/// The form `f` of the first `children` nodes.
pub(super) fn form(children: usize, submits: &[Value], more: Value) -> Value {
    let children: Vec<usize> = (0..children).collect();
    let val = json!({"children": children, "submits": submits, "trailing": [], "submitOn": "enter", "disabled": false,
        "busy": false, "reset": false});
    part("f", "form", with(val, more))
}

pub(super) fn button(key: &str, more: Value) -> Value {
    let val = json!({"label": key, "press": {"tag": "action", "val": key}, "style": "secondary", "busy": false,
        "disabled": false});
    part(key, "button", with(val, more))
}

pub(super) fn row(children: &[usize]) -> Value {
    part(
        "all",
        "stack",
        json!({"direction": "row", "gap": "small", "align": "start", "spread": false, "children": children}),
    )
}

/// What is written in the field `key`.
pub(super) fn typed(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| view.field_for_test(key).read(cx).text().to_owned())
}

/// The keys go to the field `key`.
pub(super) fn focus(root: &Entity<Root>, view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let focus = view.read(cx).field_for_test(key).read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    });
    redraw(root, cx);
}

pub(super) fn focused(view: &Entity<PluginView>, key: &str, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let focus = view.read(cx).field_for_test(key).read(cx).focus_handle(cx);
        focus.is_focused(window)
    })
}

/// What a form sends of its fields.
pub(super) fn values(of: &[(&str, &str)]) -> Value {
    let fields: Vec<Value> = (of.iter())
        .map(|(name, text)| json!([name, {"tag": "text", "val": text}]))
        .collect();
    json!({"tag": "form", "val": fields})
}

pub(super) fn wait(root: &Entity<Root>, ms: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(root, cx);
}

/// The event `wire` failed with `why`.
pub(super) fn fails(root: &Entity<Root>, wire: &Value, why: &str, cx: &mut VisualTestContext) {
    assert_eq!(wire["type"], "plugin.view.event", "{wire}");
    says(
        root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"], "error": why}),
        cx,
    );
    redraw(root, cx);
}

pub(super) fn asks(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| {
        matches!(root.live_mut().unwrap().dialog(cx), Some(Dialog::PluginButton(_)))
    })
}

/// 4rtofl/Gasho.GPUI#851 (17): the buttons of a form of one field of one line are beside its frame, as high as it, and
/// under it where the frame would be narrower than 160 px; those of another form are under what it holds.
#[gpui::test]
fn the_buttons_of_a_form_of_one_field_are_beside_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = opened(&root, "q", cx);
    let tree = |label: &str, kind: &str| {
        of(&[
            field("t", json!({"kind": kind, "hint": "短く"})),
            form(1, &[submit("send", json!({"label": label}))], json!({})),
        ])
    };
    draws(&root, &sent().unwrap(), tree("送る", "text"), cx);
    let placed = |cx: &mut VisualTestContext| {
        place(&root, &view, cx);
        place(&root, &view, cx);
        (control(&view, "field", "t", cx), control(&view, "submit0", "f", cx))
    };
    let (frame, send) = placed(cx);
    assert_eq!((frame.size.height, send.size.height), (px(34.), px(34.)));
    assert_eq!(frame.top(), send.top());
    assert_eq!((frame.left(), send.right()), (px(900.), px(1200.)));
    assert_eq!(send.left(), frame.right() + px(6.));

    shows(
        &root,
        &view,
        &sent,
        tree("とても長い名前のボタンで送ってください", "text"),
        cx,
    );
    let (frame, send) = placed(cx);
    assert_eq!(send.top(), frame.bottom() + px(6.));
    assert_eq!((frame.size.width, frame.size.height), (px(300.), px(34.)));

    shows(&root, &view, &sent, tree("送る", "multiline"), cx);
    let (frame, send) = placed(cx);
    assert!(send.top() > frame.bottom());
    assert_eq!(send.size.height, px(30.));
}

/// 4rtofl/Gasho.GPUI#851 (6): Enter sends a form as its `submit-on` says, from a field of lines too, and otherwise
/// breaks the line there.
#[gpui::test]
fn enter_sends_a_form_as_it_says(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |on: &str| {
        of(&[
            field("t", json!({"kind": "multiline"})),
            form(1, &[submit("send", json!({}))], json!({"submitOn": on, "reset": true})),
        ])
    };
    let view = showing(&root, &sent, tree("enter"), cx);
    focus(&root, &view, "t", cx);
    cx.simulate_keystrokes("a shift-enter b enter");
    assert_eq!(event(&root, &sent, cx), ("send".into(), values(&[("t", "a\nb")])));
    // What was sent goes from it.
    assert_eq!(typed(&view, "t", cx), "");

    draws(&root, &sent().unwrap(), tree("mod-enter"), cx);
    cx.simulate_keystrokes("a enter b");
    assert_eq!(typed(&view, "t", cx), "a\nb");
    assert_eq!(sent(), None);
    cx.simulate_keystrokes("ctrl-enter");
    assert_eq!(event(&root, &sent, cx), ("send".into(), values(&[("t", "a\nb")])));

    draws(&root, &sent().unwrap(), tree("button"), cx);
    cx.simulate_keystrokes("a enter ctrl-enter");
    assert_eq!(sent(), None);
    click(&root, control(&view, "submit0", "f", cx), cx);
    assert_eq!(event(&root, &sent, cx).0, "send");
}

/// 4rtofl/Gasho.GPUI#851 (7): a field of several lines is as high as what is written in it, up to a part of the window.
#[gpui::test]
fn a_field_of_several_lines_grows(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[field("t", json!({"kind": "multiline"})), row(&[0])]);
    let view = showing(&root, &sent, tree, cx);
    focus(&root, &view, "t", cx);
    let writes = |lines: usize, cx: &mut VisualTestContext| {
        view.update(cx, |view, cx| {
            let text = vec!["行"; lines].join("\n");
            view.field_for_test("t")
                .update(cx, |input, cx| input.set_text(&text, cx));
            cx.notify();
        });
        redraw(&root, cx);
        redraw(&root, cx);
        control(&view, "field", "t", cx).size.height
    };
    let least = writes(1, cx);
    let (ten, twelve) = (writes(10, cx), writes(12, cx));
    assert!(least < ten && ten < twelve, "{least:?} {ten:?} {twelve:?}");
    // 0.6 of the window's 900 px, with the frame around it.
    let most = writes(200, cx);
    assert!(most > twelve && most < px(580.), "{most:?}");
    assert_eq!(writes(400, cx), most);
    assert_eq!(writes(1, cx), least);
}

/// 4rtofl/Gasho.GPUI#851 (7): a field is typed in wherever its frame is pressed, also under what is written in it; one
/// that cannot be typed in is not.
#[gpui::test]
fn a_field_is_typed_in_wherever_it_is_pressed(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let fields = [
        field("t", json!({"kind": "multiline", "value": "ab"})),
        field("off", json!({"kind": "multiline", "disabled": true})),
        row(&[0, 1]),
    ];
    let view = showing(&root, &sent, of(&fields), cx);
    let under = |key: &str, cx: &mut VisualTestContext| {
        let frame = control(&view, "field", key, cx);
        cx.simulate_click(frame.bottom_right() - point(px(6.), px(6.)), Modifiers::none());
        redraw(&root, cx);
    };
    under("off", cx);
    assert!(!focused(&view, "off", cx));
    under("t", cx);
    assert!(focused(&view, "t", cx));
    let at = view.read_with(cx, |view, cx| view.field_for_test("t").read(cx).cursor());
    assert_eq!(at, 2, "after what is written there");
}

/// 4rtofl/Gasho.GPUI#851 (6): what a field waits to tell is told before its form is sent; what was typed after that
/// stays, and so does all of it where the form does not say that it goes.
#[gpui::test]
fn what_is_typed_while_a_form_is_sent_stays(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |reset: bool| {
        of(&[
            field("t", json!({"onChange": "typed", "onEdit": "writes"})),
            form(1, &[submit("send", json!({}))], json!({"reset": reset})),
        ])
    };
    let view = showing(&root, &sent, tree(true), cx);
    focus(&root, &view, "t", cx);
    cx.simulate_keystrokes("a b enter");
    let flag = |on: bool| json!({"tag": "flag", "val": on});
    assert_eq!(event(&root, &sent, cx), ("writes".into(), flag(true)));
    draws(&root, &sent().unwrap(), tree(true), cx);
    assert_eq!(
        event(&root, &sent, cx),
        ("typed".into(), json!({"tag": "text", "val": "ab"}))
    );
    draws(&root, &sent().unwrap(), tree(true), cx);
    cx.simulate_keystrokes("c d");
    assert_eq!(event(&root, &sent, cx), ("send".into(), values(&[("t", "ab")])));
    assert_eq!(typed(&view, "t", cx), "cd");
    draws(&root, &sent().unwrap(), tree(false), cx);
    wait(&root, 600, cx);
    let mut told = Vec::new();
    while let Some(wire) = sent() {
        if wire["type"] == "plugin.view.render" {
            draws(&root, &wire, tree(false), cx);
            continue;
        }
        told.push(wire["event"]["action"].clone());
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []}),
            cx,
        );
    }
    assert_eq!(told, ["typed"]);
    cx.simulate_keystrokes("enter");
    assert_eq!(event(&root, &sent, cx), ("send".into(), values(&[("t", "cd")])));
    assert_eq!(typed(&view, "t", cx), "cd");
}

/// 4rtofl/Gasho.GPUI#851 (6): a form that could not be sent keeps what was typed, and says why; a number outside what its
/// field takes is not sent, which the field says until it is typed in.
#[test]
fn a_form_says_why_it_was_not_sent() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = of(&[
        field("n", json!({"kind": "number", "min": 1, "max": 5, "hint": "1 から"})),
        form(1, &[submit("send", json!({}))], json!({"reset": true})),
    ]);
    let view = showing(&root, &sent, tree, cx);
    assert!(seen.drew("1 から"));
    focus(&root, &view, "n", cx);
    cx.simulate_keystrokes("7 enter");
    redraw(&root, cx);
    assert_eq!(sent(), None);
    assert!(seen.drew("1 から 5 までの数にしてください。"));
    seen.clear();
    cx.simulate_keystrokes("backspace 4");
    redraw(&root, cx);
    assert!(seen.drew("1 から") && !seen.drew("1 から 5 までの数にしてください。"));
    cx.simulate_keystrokes("enter");
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["value"], values(&[("n", "4")]));
    fails(&root, &wire, "送れません", cx);
    assert!(seen.drew("送れません"));
    assert_eq!(typed(&view, "n", cx), "4");
}

/// 4rtofl/Gasho.GPUI#851 (7): what is typed or pasted in a field ends at its `max-length`, and one that is disabled takes
/// nothing; one to be typed in at once has the keys as it appears, and not later.
#[gpui::test]
fn a_field_takes_what_its_part_says(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |more: Value| {
        of(&[
            field("a", json!({"maxLength": 3, "autofocus": true})),
            field("b", more),
            row(&[0, 1]),
        ])
    };
    let view = showing(&root, &sent, tree(json!({"disabled": true, "value": "そのまま"})), cx);
    assert!(focused(&view, "a", cx));
    cx.simulate_input("あいうえお");
    assert_eq!(typed(&view, "a", cx), "あいう");
    focus(&root, &view, "b", cx);
    cx.simulate_input("x");
    assert_eq!(typed(&view, "b", cx), "そのまま");
    shows(&root, &view, &sent, tree(json!({"value": "そのまま"})), cx);
    assert!(!focused(&view, "a", cx));
    focus(&root, &view, "b", cx);
    cx.simulate_input("x");
    assert_eq!(typed(&view, "b", cx), "そのままx");
}

/// 4rtofl/Gasho.GPUI#851 (7): a value given while the IME converts takes the place of what is typed once that is done.
#[gpui::test]
fn a_value_given_while_a_text_is_converted_waits_for_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |value: &str| of(&[field("t", json!({"value": value}))]);
    let view = showing(&root, &sent, tree(""), cx);
    focus(&root, &view, "t", cx);
    let input = view.read_with(cx, |view, _| view.field_for_test("t"));
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, "がっしょう", None, window, cx);
        });
    });
    shows(&root, &view, &sent, tree("別の値"), cx);
    assert_eq!(typed(&view, "t", cx), "がっしょう");
    cx.update(|window, cx| {
        input.update(cx, |input, cx| input.replace_text_in_range(None, "合掌", window, cx));
    });
    redraw(&root, cx);
    assert_eq!(typed(&view, "t", cx), "別の値");
}

/// What the IME converts in the field `t` is `text` now.
fn converts(root: &Entity<Root>, view: &Entity<PluginView>, text: &str, cx: &mut VisualTestContext) {
    let input = view.read_with(cx, |view, _| view.field_for_test("t"));
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_and_mark_text_in_range(None, text, None, window, cx);
        });
    });
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#851 (7, 8): what a form sent goes from its field while the IME converts what was typed after it: once
/// that is done or given up, and not before; what goes on being converted is all that is kept and sent next.
#[gpui::test]
fn what_was_sent_goes_once_the_ime_is_done(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || {
        of(&[
            field("t", json!({"keepDraft": true, "onChange": "typed"})),
            form(1, &[submit("send", json!({}))], json!({"reset": true})),
        ])
    };
    let typed_is = |text: &str| ("typed".to_owned(), json!({"tag": "text", "val": text}));
    let sends = |view: &Entity<PluginView>, text: &str, cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("enter");
        assert_eq!(event(&root, &sent, cx), typed_is(text));
        draws(&root, &sent().unwrap(), tree(), cx);
        // The answer comes in the middle of the next word.
        converts(&root, view, "つづ", cx);
        assert_eq!(event(&root, &sent, cx), ("send".into(), values(&[("t", text)])));
        draws(&root, &sent().unwrap(), tree(), cx);
        assert_eq!(
            typed(view, "t", cx),
            format!("{text}つづ"),
            "nothing goes from under it"
        );
        converts(&root, view, "つづき", cx);
        assert_eq!(typed(view, "t", cx), format!("{text}つづき"));
    };
    let cursor = |view: &Entity<PluginView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, cx| view.field_for_test("t").read(cx).cursor())
    };
    let view = showing(&root, &sent, tree(), cx);
    let owner = view.read_with(cx, |view, _| view.owner());
    let keys = |cx: &mut VisualTestContext| root.update(cx, |root, _| root.plugin_draft_keys(&owner));
    let input = view.read_with(cx, |view, _| view.field_for_test("t"));
    focus(&root, &view, "t", cx);

    // It is given up.
    cx.simulate_input("一つめ");
    sends(&view, "一つめ", cx);
    assert_eq!(keys(cx), ["t"]);
    converts(&root, &view, "", cx);
    assert_eq!(typed(&view, "t", cx), "");
    assert!(keys(cx).is_empty());
    wait(&root, 600, cx);
    assert_eq!(sent(), None, "its part has what it gave");

    // It is taken as it is, which the field does not say.
    cx.simulate_input("二つめ");
    sends(&view, "二つめ", cx);
    cx.update(|window, cx| input.update(cx, |input, cx| input.unmark_text(window, cx)));
    redraw(&root, cx);
    assert_eq!(typed(&view, "t", cx), "つづき");
    assert_eq!(cursor(&view, cx), "つづき".len());

    // It is converted.
    sends(&view, "つづき", cx);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| input.replace_text_in_range(None, "続き", window, cx));
    });
    redraw(&root, cx);
    assert_eq!(typed(&view, "t", cx), "続き");
    assert_eq!(cursor(&view, cx), "続き".len());
    cx.simulate_input("。");
    wait(&root, 600, cx);
    assert_eq!(event(&root, &sent, cx), typed_is("続き。"));
    draws(&root, &sent().unwrap(), tree(), cx);

    // What waits as a draft is what is left alone.
    root.update(cx, |root, cx| root.close_bubble(cx));
    cx.run_until_parked();
    while sent().is_some() {}
    let view = showing(&root, &sent, tree(), cx);
    assert_eq!(typed(&view, "t", cx), "続き。");
}

/// 4rtofl/Gasho.GPUI#851 (7, 8): a view closed in the middle of that tells and keeps what was typed after what was sent.
#[gpui::test]
fn a_view_closed_as_the_ime_converts_keeps_what_was_not_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || {
        of(&[
            field("t", json!({"keepDraft": true, "onChange": "typed"})),
            form(1, &[submit("send", json!({}))], json!({"reset": true})),
        ])
    };
    let view = showing(&root, &sent, tree(), cx);
    focus(&root, &view, "t", cx);
    cx.simulate_input("一つめ");
    cx.simulate_keystrokes("enter");
    assert_eq!(event(&root, &sent, cx).0, "typed");
    draws(&root, &sent().unwrap(), tree(), cx);
    converts(&root, &view, "つづ", cx);
    assert_eq!(event(&root, &sent, cx).0, "send");
    draws(&root, &sent().unwrap(), tree(), cx);
    converts(&root, &view, "つづき", cx);
    root.update(cx, |root, cx| root.close_bubble(cx));
    cx.run_until_parked();
    let wires: Vec<Value> = std::iter::from_fn(&sent).collect();
    let told: Vec<&Value> = wires
        .iter()
        .filter(|wire| wire["type"] == "plugin.view.event")
        .collect();
    assert_eq!(told.len(), 1, "{wires:?}");
    assert_eq!(told[0]["event"]["value"], json!({"tag": "text", "val": "つづき"}));
    let view = showing(&root, &sent, tree(), cx);
    assert_eq!(typed(&view, "t", cx), "つづき");
}

/// 4rtofl/Gasho.GPUI#851 (8): a draft comes back as the view opens again, goes once another value is given for its field,
/// and once its form was sent; also where that is answered after the view closed.
#[gpui::test]
fn a_draft_comes_back_until_it_is_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |value: &str| {
        of(&[
            field("t", json!({"keepDraft": true, "value": value})),
            form(1, &[submit("send", json!({}))], json!({"reset": true})),
        ])
    };
    let open = |value: &str, cx: &mut VisualTestContext| {
        let view = showing(&root, &sent, tree(value), cx);
        focus(&root, &view, "t", cx);
        view
    };
    let close = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.close_bubble(cx));
        cx.run_until_parked();
        let mut last = None;
        while let Some(wire) = sent() {
            last = Some(wire);
        }
        assert_eq!(last.unwrap()["type"], "plugin.view.close");
    };
    let view = open("", cx);
    cx.simulate_input("abc");
    close(cx);
    let owner = view.read_with(cx, |view, _| view.owner());
    let keys = |cx: &mut VisualTestContext| root.update(cx, |root, _| root.plugin_draft_keys(&owner));
    assert_eq!(keys(cx), ["t"]);

    let view = open("", cx);
    assert_eq!(typed(&view, "t", cx), "abc");
    shows(&root, &view, &sent, tree("別の値"), cx);
    assert_eq!(typed(&view, "t", cx), "別の値");
    assert!(keys(cx).is_empty());
    cx.simulate_input("x");
    assert_eq!(keys(cx), ["t"]);
    cx.simulate_keystrokes("enter");
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["value"], values(&[("t", "別の値x")]));
    cx.simulate_input("y");
    close(cx);
    // Answered once the view is gone.
    says(
        &root,
        json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []}),
        cx,
    );
    assert_eq!(keys(cx), ["t"]);
    let view = open("", cx);
    assert_eq!(typed(&view, "t", cx), "y");
    cx.simulate_keystrokes("enter");
    assert_eq!(event(&root, &sent, cx).1, values(&[("t", "y")]));
    assert!(keys(cx).is_empty());
    assert_eq!(typed(&view, "t", cx), "");
}

/// 4rtofl/Gasho.GPUI#851 (8): all that was typed and pressed is told as the view closes, in its order and before its part
/// is told of that, also while the answer to something is waited for; a draft sent so goes with its answer.
#[gpui::test]
fn all_that_waits_is_told_as_the_view_closes(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = || {
        of(&[
            field("a", json!({"onChange": "typed-a"})),
            field("b", json!({"onChange": "typed-b", "keepDraft": true})),
            form(2, &[submit("send", json!({}))], json!({"reset": true})),
            button("go", json!({})),
            row(&[2, 3]),
        ])
    };
    let close = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.close_bubble(cx));
        cx.run_until_parked();
        std::iter::from_fn(&sent).collect::<Vec<_>>()
    };
    let told = |wires: &[Value]| -> Vec<String> {
        let last = wires.last().unwrap();
        assert_eq!(last["type"], "plugin.view.close");
        (wires[..wires.len() - 1].iter())
            .map(|wire| wire["event"]["action"].as_str().unwrap().to_owned())
            .collect()
    };
    let view = showing(&root, &sent, tree(), cx);
    focus(&root, &view, "a", cx);
    cx.simulate_input("1");
    focus(&root, &view, "b", cx);
    cx.simulate_input("2");
    assert_eq!(told(&close(cx)), ["typed-a", "typed-b"]);

    let owner = view.read_with(cx, |view, _| view.owner());
    let keys = |cx: &mut VisualTestContext| root.update(cx, |root, _| root.plugin_draft_keys(&owner));
    let view = showing(&root, &sent, tree(), cx);
    assert_eq!(typed(&view, "b", cx), "2");
    let go = control(&view, "button", "go", cx);
    click(&root, go, cx);
    let first = sent().unwrap();
    assert_eq!(first["event"]["action"], "go");
    focus(&root, &view, "b", cx);
    cx.simulate_input("3");
    cx.simulate_keystrokes("enter");
    assert_eq!(sent(), None, "one at a time");
    let wires = close(cx);
    assert_eq!(told(&wires).last().unwrap(), "send");
    let send = &wires[wires.len() - 2];
    assert_eq!(send["event"]["value"], values(&[("a", ""), ("b", "23")]));
    assert_eq!(keys(cx), ["b"]);
    for wire in [&first, send] {
        let answer = json!({"type": "plugin.view.result", "requestId": wire["requestId"], "screen": []});
        says(&root, answer, cx);
    }
    assert!(keys(cx).is_empty());
}

/// 4rtofl/Gasho.GPUI#851 (6): a select says that there is one to pick, shows its groups and why one cannot be, and waits
/// for its part to have taken what was picked; that comes back when it fails.
#[test]
fn a_select_waits_for_its_part() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let option = |value: &str, more: Value| with(json!({"value": value, "label": value, "disabled": false}), more);
    let tree = |value: &str| {
        let options = [
            option("速い", json!({"group": "Claude", "hint": "短い答え"})),
            option("深い", json!({"group": "Claude"})),
            option(
                "ほか",
                json!({"group": "Codex", "disabled": true, "hint": "使えません"}),
            ),
        ];
        let select = json!({"name": "m", "label": "モデル", "options": options, "value": value, "hint": "次から使います",
            "disabled": false, "onChange": "model"});
        of(&[part("m", "select", select), row(&[0])])
    };
    let view = showing(&root, &sent, tree(""), cx);
    assert!(seen.drew("選んでください") && seen.drew("次から使います"));
    assert!(!seen.drew("モデル"), "its name is not shown in a row");
    let at = control(&view, "select", "m", cx);
    click(&root, at, cx);
    for says in ["Claude", "Codex", "短い答え", "使えません"] {
        assert!(seen.drew(says), "{says}");
    }
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(seen.drew("速い（短い答え）"));
    let wire = sent().unwrap();
    assert_eq!(wire["event"]["value"], json!({"tag": "text", "val": "速い"}));
    // Another is not picked meanwhile.
    cx.simulate_keystrokes("enter down enter");
    assert_eq!(sent(), None);
    seen.clear();
    fails(&root, &wire, "変えられません", cx);
    assert!(seen.drew("選んでください") && seen.drew("変えられません"));
    cx.simulate_keystrokes("enter down enter");
    assert_eq!(event(&root, &sent, cx).1, json!({"tag": "text", "val": "深い"}));
}

/// 4rtofl/Gasho.GPUI#851 (6): a box is checked once at a time, and one that is disabled is not.
#[gpui::test]
fn a_checkbox_waits_for_its_part(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = |disabled: bool| {
        let checkbox = json!({"name": "on", "label": "使う", "checked": false, "switch": false, "hint": "あとで変えられます",
            "disabled": disabled, "onChange": "on"});
        of(&[part("on", "checkbox", checkbox)])
    };
    let view = showing(&root, &sent, tree(false), cx);
    let at = control(&view, "checkbox", "on", cx);
    click(&root, at, cx);
    click(&root, at, cx);
    assert_eq!(event(&root, &sent, cx).1, json!({"tag": "flag", "val": true}));
    draws(&root, &sent().unwrap(), tree(true), cx);
    redraw(&root, cx);
    assert_eq!(sent(), None);
    click(&root, at, cx);
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#851 (5): a question asks with its detail and the words of its button, takes no yes in its first half
/// second, and goes once what it is about is gone; the form it is of is sent as it is then.
#[test]
fn a_question_is_about_what_is_there() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let confirm = json!({"text": "閉じますか？", "detail": "コメントも送ります。", "button": "送って閉じる"});
    let tree = |more: Value| {
        of(&[
            field("t", json!({})),
            button("remove", with(json!({"confirm": confirm}), more)),
            form(
                1,
                &[submit("close", json!({"confirm": confirm}))],
                json!({"trailing": [1]}),
            ),
        ])
    };
    let view = showing(&root, &sent, tree(json!({})), cx);
    let yes = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.plugin_button_yes(cx));
        cx.run_until_parked();
    };
    let remove = control(&view, "button", "remove", cx);
    click(&root, remove, cx);
    assert!(asks(&root, cx));
    for says in ["閉じますか？", "コメントも送ります。", "送って閉じる", "やめる"] {
        assert!(seen.drew(says), "{says}");
    }
    // Drawn again with the same button it stays; with another it goes.
    shows(&root, &view, &sent, tree(json!({"style": "danger"})), cx);
    assert!(asks(&root, cx));
    let other = json!({"press": {"tag": "action", "val": "other"}});
    shows(&root, &view, &sent, tree(other), cx);
    assert!(!asks(&root, cx));

    focus(&root, &view, "t", cx);
    cx.simulate_keystrokes("a enter");
    assert!(asks(&root, cx));
    yes(cx);
    assert!(asks(&root, cx), "too early");
    assert_eq!(sent(), None);
    wait(&root, 500, cx);
    yes(cx);
    assert_eq!(event(&root, &sent, cx), ("close".into(), values(&[("t", "a")])));
}

/// 4rtofl/Gasho.GPUI#851 (13, 15): the buttons of revision 2 beside each other are as high as one with a border; one with
/// nothing but an icon this app has not says what it is; one that is busy, or leads nowhere, is not pressed.
#[test]
fn a_button_says_what_it_is() {
    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let tree = of(&[
        button("a", json!({"style": "ghost", "badge": "3"})),
        button(
            "b",
            json!({"label": "", "icon": "no-such-icon", "tooltip": "お気に入り"}),
        ),
        button("c", json!({"busy": true})),
        button("d", json!({"press": {"tag": "copy", "val": "#17"}, "pressed": true})),
        row(&[0, 1, 2, 3]),
    ]);
    let view = showing(&root, &sent, tree, cx);
    assert!(seen.drew("3") && seen.drew("お気に入り"));
    for key in ["a", "b", "d"] {
        assert_eq!(control(&view, "button", key, cx).size.height, px(30.), "{key}");
    }
    click(&root, control(&view, "button", "d", cx), cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("#17"));
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#851 (12): what was pressed shows that it waits for its answer once it has for 300 ms.
#[gpui::test]
fn a_press_that_waits_for_long_shows_it(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let view = in_bubble(&root, "p", cx);
    draws(&root, &sent().unwrap(), of(&[button("a", json!({}))]), cx);
    redraw(&root, cx);
    click(&root, control(&view, "button", "a", cx), cx);
    let slow = |cx: &mut VisualTestContext| view.read_with(cx, |view, _| !view.slow.is_empty());
    assert!(!slow(cx));
    wait(&root, 300, cx);
    assert!(slow(cx));
    event(&root, &sent, cx);
    assert!(!slow(cx));
}
