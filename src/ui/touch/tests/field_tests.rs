// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 1 and 2 of the fields besides the message box (4rtofl/Gasho.GPUI#829): the registration's, whose form is
//! higher than what the keyboard leaves of the window, and those low in a page or a dialog, whichever they are.

use super::super::super::auth::SHUT_OUT;
use super::list_tests::{moved, without};
use super::*;

/// That the field typed in lies in what is seen of what it is in.
#[track_caller]
fn assert_typed_in_view(cx: &mut VisualTestContext) {
    let (field, seen) = cx.update(|window, cx| {
        let typed = super::super::typed_in(window, cx).expect("a field is typed in");
        (typed.bounds, typed.seen(window))
    });
    assert_within(field, seen);
}

/// The registration's form at its highest: it asks for the server, and says why it could not register.
fn refusing(app: &mut TestAppContext, touch: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = registering(app, touch, None);
    root.update(cx, |root, cx| {
        root.message = Some(SHUT_OUT.into());
        cx.notify();
    });
    settle(&root, cx);
    (root, cx)
}

#[track_caller]
fn assert_in_the_middle(card: Bounds<Pixels>, top: f32, foot: f32) {
    let off = card.center().y - px((top + foot) / 2.);
    assert!(off.abs() < px(1.), "{card:?} from {top} to {foot}");
}

// 完了の条件 1.
#[test]
fn the_registration_starts_at_the_top_of_what_the_keyboard_leaves_and_scrolls() {
    let mut app = TestAppContext::single();
    let (root, cx) = refusing(&mut app, true);
    assert_in_the_middle(laid(cx, "auth-card"), TOP, HEIGHT - FOOT);

    see(&root, cx, KEYBOARD);
    let card = laid(cx, "auth-card");
    assert!(
        card.size.height > px(KEYBOARD - TOP),
        "{card:?} is higher than what is seen"
    );
    assert_eq!(card.top(), px(TOP + 16.));
    let at = point(px(WIDTH / 2.), px(KEYBOARD - 40.));
    moved(cx, true, at, point(px(0.), px(-600.)));
    settle(&root, cx);
    assert!(laid(cx, "auth-card").bottom() <= px(KEYBOARD));

    see(&root, cx, HEIGHT - FOOT);
    assert_in_the_middle(laid(cx, "auth-card"), TOP, HEIGHT - FOOT);

    // The one of a server that does not answer, which is lower, stays in the middle.
    root.update(cx, |root, cx| {
        root.screen = Screen::Retry;
        cx.notify();
    });
    for foot in [HEIGHT - FOOT, KEYBOARD] {
        see(&root, cx, foot);
        assert_in_the_middle(laid(cx, "auth-card"), TOP, foot);
    }
}

// 完了の条件 10, of 1.
#[test]
fn the_registration_stays_in_the_middle_of_a_low_window_not_used_by_touch() {
    let mut app = TestAppContext::single();
    let (root, cx) = refusing(&mut app, false);
    for high in [HEIGHT, KEYBOARD - TOP] {
        cx.simulate_resize(size(px(WIDTH), px(high)));
        settle(&root, cx);
        assert_in_the_middle(laid(cx, "auth-card"), 0., high);
    }
}

// 完了の条件 2.
#[test]
fn each_field_of_the_registration_is_typed_in_over_the_keyboard() {
    for index in [None, Some(NAME), Some(URL)] {
        // And with less left than any keyboard leaves, for none of them to be seen as it is.
        for foot in [KEYBOARD, TOP + 200.] {
            let mut app = TestAppContext::single();
            let (root, cx) = refusing(&mut app, true);
            let at = match index {
                None => laid(cx, "register-code").center(),
                Some(index) => {
                    let field = root.read_with(cx, |root, _| root.inputs[index].clone());
                    let bounds = field.read_with(cx, |field, _| field.bounds());
                    bounds.expect("it is drawn").center()
                }
            };
            tap(cx, at);
            settle(&root, cx);
            see(&root, cx, foot);
            assert_typed_in_view(cx);

            // Scrolled away by the finger, it stays there.
            let card = laid(cx, "auth-card");
            moved(
                cx,
                true,
                point(px(WIDTH / 2.), px(TOP + 100.)),
                point(px(0.), px(-300.)),
            );
            settle(&root, cx);
            let away = laid(cx, "auth-card");
            assert!(away.top() < card.top(), "{away:?}, from {card:?}");
            settle(&root, cx);
            assert_eq!(laid(cx, "auth-card"), away);
        }
    }
}

// 完了の条件 2.
#[test]
fn a_setting_of_a_plugin_is_typed_in_over_the_keyboard() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 0);
    let settings: serde_json::Map<String, Value> = (10..30)
        .map(|i| {
            let setting = json!({"label": format!("設定 {i}"), "scope": "server", "type": "string", "default": format!("値 {i}")});
            (format!("s{i}"), setting)
        })
        .collect();
    let plugins = json!([{"id": "p", "enabled": true, "values": {},
        "manifest": {"name": "P", "version": "1.0.0", "settings": settings}}]);
    let scroll = root.update(cx, |root, cx| {
        root.go(Route::Settings, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.plugins = serde_json::from_value(plugins).expect("a plugin");
        root.settings.show_plugin("p");
        root.plugin_fields(cx);
        root.settings.scroll.clone()
    });
    settle(&root, cx);
    to_end(&root, cx, &scroll);
    let field = root.read_with(cx, |root, cx| {
        let last = root.additional_fields().find(|field| field.read(cx).text() == "値 29");
        last.cloned().expect("the last setting has its field")
    });
    assert_brought_over(&root, cx, &field, &scroll);
}

// 完了の条件 2: of a dialog's own field, and of egpui's to search the repositories offered.
#[test]
fn a_repository_is_searched_and_typed_over_the_keyboard_in_the_dialog_that_registers_it() {
    for searched in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 0);
        let folders = |from: usize, to: usize| {
            let folder = |i: usize| json!({"path": format!("/r/{i}"), "worktreeCount": 1});
            (from..to).map(folder).collect::<Vec<_>>()
        };
        let machine = json!([{"id": "m1", "name": "box", "connected": true,
            "repos": folders(0, 10), "folderRepos": folders(10, 40)}]);
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = serde_json::from_value(machine).expect("a machine");
                root.open_repos(window, cx);
            })
        });
        settle(&root, cx);
        if searched {
            cx.update(|window, cx| {
                let search = root.read(cx).dialog_focus.searches(cx).next().expect("a list").clone();
                window.focus(&search.focus_handle(cx), cx);
            });
        } else {
            let field = root.read_with(cx, |root, _| root.dialog_focus.repo_fields["m1"].clone());
            let at = field.read_with(cx, |field, _| field.bounds()).expect("it is drawn");
            assert!(at.top() > px(KEYBOARD), "{at:?} is where the keyboard comes");
            tap(cx, at.center());
        }
        settle(&root, cx);
        see(&root, cx, KEYBOARD);
        assert_typed_in_view(cx);
    }
}

// 完了の条件 2: of a field added later too. The app's own tells where it is by itself.
#[test]
fn every_field_of_egpui_tells_where_it_is_typed_in() {
    for field in ["OTPInput", "Combobox", "egpui::TextInput"] {
        let files = without(&format!("{field}::new("), "touch::typed");
        assert!(
            files.is_empty(),
            "`{field}` is to be drawn in `touch::typed()`: {files:?}"
        );
    }
}
