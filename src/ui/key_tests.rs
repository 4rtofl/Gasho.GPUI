// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What takes a key pressed in the window, and what it leaves to the rest (4rtofl/Gasho.Epic#1890): the terminal, what is
//! open over the screen, the field typed in, the IME, the screens before the connection, and what is not seen.

use std::cell::Cell;
use std::rc::Rc;

use gasho_gpui::media_controller::Outcome;
use gasho_gpui::state::not_connected;
use gpui::{
    ClipboardItem, Context, Entity, EntityInputHandler, FocusHandle, Modifiers, MouseButton, MouseDownEvent,
    NavigationDirection, TestAppContext, VisualTestContext, point, px,
};
use serde_json::json;

use super::dialogs::{Dialog, Repos};
use super::focus_ring::focus_visible;
use super::input::{InputEvent, TextInput};
use super::tab_stops::session_tests::{at, redraw, session};
use super::trail::Place;
use super::{INPUT, PALETTE, Popover, Root, Route, Screen, SessionStatus, SidePanel};

/// The keys of the window's own: the sidebar, the palette, back, the removal and the worktree under the open one; and
/// Gasho Canary's, over the tabs, of the launch form and of the settings.
const SHORTCUTS: [&str; 9] = [
    "ctrl-b",
    "ctrl-k",
    "alt-left",
    "ctrl-alt-w",
    "ctrl-alt-down",
    "ctrl-tab",
    "ctrl-1",
    "ctrl-n",
    "ctrl-,",
];

/// A window on the session s1 of m1, come to from the home, its message box with the keys.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    root.update_in(cx, |root, window, cx| {
        root.passed(Some(Place::new(Route::Home, SidePanel::None)));
        // As `Root::new` listens to the fields.
        for index in [INPUT, PALETTE] {
            let field = root.field(index, cx).clone();
            cx.subscribe_in(&field, window, move |root, _, event, window, cx| {
                root.input_event(index, event, window, cx)
            })
            .detach();
        }
        window.focus(&root.focus(INPUT, cx), cx);
    });
    redraw(&root, cx);
    (root, cx)
}

/// What the window's keys change of it.
#[derive(Debug, PartialEq)]
struct Shown {
    route: Option<Route>,
    panel: SidePanel,
    folded: bool,
    palette: bool,
    modal: bool,
    viewing: bool,
    popover: bool,
}

fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Shown {
    root.read_with(cx, |root, cx| Shown {
        route: match &root.screen {
            Screen::Connected(live) => Some(live.route.clone()),
            _ => None,
        },
        panel: root.panel.clone(),
        folded: root.sidebar.collapsed,
        palette: root.palette_open(cx),
        modal: root.modal_open(cx),
        viewing: root.detail_ref().is_some_and(|detail| detail.viewing()),
        popover: root.popover.is_some(),
    })
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    redraw(root, cx);
}

fn message_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    root.read_with(cx, |root, cx| root.field(INPUT, cx).clone())
}

fn written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.value(INPUT, cx))
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

/// The open session at work, whose stop Esc in the message box asks for.
fn at_work(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list[0].sessions[0].status = SessionStatus::Busy;
    });
    redraw(root, cx);
}

/// Whether the stop of the work was asked for: with no gasho-hub, it says that it could not be.
fn stop_asked(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, _| {
        let error = root.detail_ref().and_then(|detail| detail.error.as_ref());
        error.is_some_and(|error| **error == *not_connected())
    })
}

/// An image of the conversation open over the window: one that is read, as an unread one is asked of gasho-hub.
fn open_image(root: &mut Root, cx: &mut Context<Root>) {
    let image = gpui::Image::from_bytes(gpui::ImageFormat::Bmp, super::tests::bmp(40, 30));
    let image = image.to_image_data(cx.svg_renderer()).expect("a picture");
    if let Some(detail) = root.detail_mut() {
        detail.media.put("/repo/a.bmp", Outcome::Loaded(image));
    }
    root.open_viewer(vec!["/repo/a.bmp".into()], 0, cx);
}

/// The button of the mouse that goes back, pressed.
fn mouse_back(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Navigate(NavigationDirection::Back),
        position: point(px(700.), px(300.)),
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    redraw(root, cx);
}

// Back is the window's before its other keys, and yet not while something is open over the screen, an image among them.
#[gpui::test]
fn back_goes_nowhere_under_what_is_open_over_the_screen(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    type Change = fn(&mut Root, &mut gpui::Window, &mut Context<Root>);
    // Whether it covers the window: a press beside the rest closes it before the button of the mouse goes back.
    let over: [(&str, bool, Change, Change); 6] = [
        (
            "an image",
            true,
            |root, _, cx| open_image(root, cx),
            |root, _, cx| root.close_viewer(cx),
        ),
        (
            "the palette",
            true,
            |root, window, cx| root.toggle_palette(window, cx),
            |root, _, cx| root.close_palette(cx),
        ),
        (
            "a dialog",
            true,
            |root, _, cx| root.open_dialog(Dialog::Repos(Repos::default()), cx),
            |root, _, cx| root.close_modal(cx),
        ),
        (
            "a popover",
            false,
            |root, _, cx| {
                root.popover = Some(Popover::Usage);
                cx.notify();
            },
            |root, _, cx| root.close_popover(cx),
        ),
        (
            "the sidebar's filter",
            false,
            |root, _, cx| root.toggle_filter(cx),
            |root, _, cx| root.toggle_filter(cx),
        ),
        (
            "the accounts",
            false,
            |root, _, cx| root.toggle_accounts(cx),
            |root, _, cx| root.close_accounts(cx),
        ),
    ];
    let here = shown(&root, cx).route;
    assert_ne!(here, Some(Route::Home));
    for (name, covers, open, close) in over {
        root.update_in(cx, open);
        redraw(&root, cx);
        press(&root, cx, "alt-left");
        assert_eq!(shown(&root, cx).route, here, "the keys, under {name}");
        if covers {
            mouse_back(&root, cx);
            assert_eq!(shown(&root, cx).route, here, "the mouse, under {name}");
        }
        root.update_in(cx, close);
        redraw(&root, cx);
    }

    press(&root, cx, "alt-left");
    assert_eq!(shown(&root, cx).route, Some(Route::Home), "with none open, by the keys");
    press(&root, cx, "alt-right");
    assert_eq!(shown(&root, cx).route, here);
    mouse_back(&root, cx);
    assert_eq!(shown(&root, cx).route, Some(Route::Home), "by the mouse");
}

// The field typed in: the keys that edit it do so, and are none of the window's; the window's change nothing in it.
#[gpui::test]
fn the_field_typed_in_keeps_the_keys_that_edit_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    let before = shown(&root, cx);
    cx.simulate_input("one two");
    let edits = [
        ("ctrl-left", "X", "one Xtwo"),
        ("ctrl-z", "", "one two"),
        ("ctrl-shift-z", "", "one Xtwo"),
        ("ctrl-z", "", "one two"),
        ("ctrl-y", "", "one Xtwo"),
        ("home", "<", "<one Xtwo"),
        ("end", ">", "<one Xtwo>"),
        ("left", "|", "<one Xtwo|>"),
        ("ctrl-a", "", "<one Xtwo|>"),
        ("ctrl-x", "", ""),
        ("ctrl-v", "", "<one Xtwo|>"),
        ("ctrl-backspace", "", "<one Xtwo"),
    ];
    for (key, typed, text) in edits {
        press(&root, cx, key);
        cx.simulate_input(typed);
        assert_eq!(written(&root, cx), text, "{key}");
        assert_eq!(shown(&root, cx), before, "{key}");
    }
    cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    press(&root, cx, "ctrl-a");
    press(&root, cx, "ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("<one Xtwo"));

    press(&root, cx, "ctrl-b");
    assert_ne!(shown(&root, cx).folded, before.folded, "the window's, from the field");
    press(&root, cx, "alt-left");
    assert_eq!(shown(&root, cx).route, Some(Route::Home));
    assert_eq!(written(&root, cx), "<one Xtwo", "neither writes anything");
}

// What the IME converts takes the keys first: Enter sends nothing, Esc neither stops the work nor closes what is open,
// and no key is the window's until it is done.
#[gpui::test]
fn what_is_being_converted_takes_the_keys_first(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    at_work(&root, cx);
    root.update(cx, |root, cx| {
        root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
    });
    redraw(&root, cx);
    let field = message_box(&root, cx);
    let sent = Rc::new(Cell::new(0));
    let _sending = cx.update(|_, cx| {
        let sent = sent.clone();
        cx.subscribe(&field, move |_, event, _| {
            if matches!(event, InputEvent::Submit) {
                sent.set(sent.get() + 1);
            }
        })
    });
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            window.focus(&gpui::Focusable::focus_handle(field, cx), cx);
            field.replace_and_mark_text_in_range(None, "へんかん", None, window, cx);
        })
    });
    redraw(&root, cx);
    let before = shown(&root, cx);
    // The field says Ctrl+Tab as Tab while it converts, which leaves it.
    let keys = SHORTCUTS.into_iter().filter(|&key| key != "ctrl-tab");
    for key in ["enter", "escape"].into_iter().chain(keys) {
        press(&root, cx, key);
        assert_eq!(shown(&root, cx), before, "{key} is the IME's");
        assert_eq!(sent.get(), 0, "{key} sends nothing");
        assert!(!stop_asked(&root, cx), "{key} stops nothing");
        assert_eq!(written(&root, cx), "へんかん", "{key}");
    }

    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    press(&root, cx, "escape");
    assert!(stop_asked(&root, cx), "once it is done, Esc stops the work");
    assert_eq!(shown(&root, cx), before, "and closes nothing");
    press(&root, cx, "enter");
    assert_eq!(sent.get(), 1);
}

// Before the connection, none of the keys of the connected window's does anything, then or once it is connected.
#[gpui::test]
fn before_the_connection_the_window_s_keys_do_nothing(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    let connected = shown(&root, cx);
    for name in ["Connecting", "Retry", "Pair"] {
        let live = root.update_in(cx, |root, window, cx| {
            let screen = match name {
                "Connecting" => Screen::Connecting,
                "Retry" => Screen::Retry,
                _ => Screen::Pair,
            };
            window.focus(&root.focus.clone(), cx);
            std::mem::replace(&mut root.screen, screen)
        });
        redraw(&root, cx);
        let before = shown(&root, cx);
        assert_eq!(before.route, None);
        for key in SHORTCUTS.into_iter().chain(["escape", "left", "1", "ctrl-c"]) {
            press(&root, cx, key);
            assert_eq!(shown(&root, cx), before, "{key} on {name}");
        }
        mouse_back(&root, cx);
        if name == "Connecting" {
            let focus = focused(cx);
            press(&root, cx, "tab");
            assert!(focused(cx) == focus, "nothing to go to");
        }
        root.update(cx, |root, _| root.screen = live);
        redraw(&root, cx);
        assert_eq!(shown(&root, cx), connected, "after {name}");
    }
}

/// Where Tab goes from here, pressed `times` times.
fn gone_by_tab(root: &Entity<Root>, cx: &mut VisualTestContext, times: usize) -> Vec<String> {
    let mut gone = Vec::new();
    for _ in 0..times {
        press(root, cx, "tab");
        gone.push(at(root, cx));
    }
    gone
}

// Tab comes to nothing that is not seen: under the palette or a dialog, in a panel closed, or on a screen left.
#[gpui::test]
fn tab_comes_to_nothing_out_of_sight(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    let behind = |at: &String| {
        ["sidebar:", "tabs:", "session:", "over:", "files:", "toolbar:"]
            .iter()
            .any(|screen| at.starts_with(screen))
            || *at == format!("input {INPUT}")
    };
    let on_screen = gone_by_tab(&root, cx, 30);
    assert!(on_screen.iter().any(|at| at.starts_with("sidebar:")), "{on_screen:?}");
    assert!(on_screen.iter().any(|at| at.starts_with("tabs:")), "{on_screen:?}");
    assert!(!on_screen.iter().any(|at| at.starts_with("files:")), "{on_screen:?}");

    root.update_in(cx, |root, window, cx| root.toggle_palette(window, cx));
    redraw(&root, cx);
    let gone = gone_by_tab(&root, cx, 5);
    assert!(!gone.iter().any(behind), "under the palette: {gone:?}");
    root.update(cx, |root, cx| root.close_palette(cx));

    root.update(cx, |root, cx| root.open_dialog(Dialog::Repos(Repos::default()), cx));
    redraw(&root, cx);
    let gone = gone_by_tab(&root, cx, 10);
    assert!(!gone.iter().any(behind), "under a dialog: {gone:?}");
    root.update(cx, |root, cx| root.close_modal(cx));
    redraw(&root, cx);

    let files = SidePanel::Folder { path: "/repo".into() };
    root.update(cx, |root, cx| root.open_panel(files, cx));
    redraw(&root, cx);
    let gone = gone_by_tab(&root, cx, 30);
    assert!(gone.iter().any(|at| at.starts_with("files:")), "open: {gone:?}");
    root.update(cx, |root, cx| root.close_panel(cx));
    redraw(&root, cx);
    let gone = gone_by_tab(&root, cx, 30);
    assert!(!gone.iter().any(|at| at.starts_with("files:")), "closed: {gone:?}");

    root.update(cx, |root, cx| root.go(Route::Home, cx));
    redraw(&root, cx);
    let gone = gone_by_tab(&root, cx, 30);
    let left = |at: &String| at.starts_with("session:") || at.starts_with("toolbar:") || at.starts_with("tabs:");
    assert!(!gone.iter().any(left), "on the home: {gone:?}");
}

// Esc closes one at a time what is open, from the top: the palette, the dialog, the image, the popover; and then stops
// the work.
#[gpui::test]
fn esc_closes_what_is_open_one_at_a_time_from_the_top(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    at_work(&root, cx);
    root.update_in(cx, |root, window, cx| {
        root.popover = Some(Popover::Usage);
        // A dialog opened closes the image: here it is opened over it.
        root.open_dialog(Dialog::Repos(Repos::default()), cx);
        open_image(root, cx);
        // As the palette opens, without closing the popover.
        root.toggle_palette(window, cx);
        root.popover = Some(Popover::Usage);
    });
    redraw(&root, cx);
    let open = |cx: &mut VisualTestContext| {
        let shown = shown(&root, cx);
        [shown.palette, shown.modal, shown.viewing, shown.popover]
    };
    assert_eq!(open(cx), [true; 4]);
    for left in 1..=4 {
        press(&root, cx, "escape");
        let expected = std::array::from_fn(|i| i >= left);
        assert_eq!(open(cx), expected, "after {left}");
        assert!(!stop_asked(&root, cx), "after {left}");
    }
    let field = message_box(&root, cx);
    cx.update(|window, cx| window.focus(&gpui::Focusable::focus_handle(field.read(cx), cx), cx));
    press(&root, cx, "escape");
    assert!(stop_asked(&root, cx));
}

// A shortcut is the keyboard's use, as any key: the focus it moves shows as the keyboard's.
#[gpui::test]
fn the_focus_a_shortcut_moves_shows_as_the_keyboard_s(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    cx.simulate_click(point(px(700.), px(300.)), Modifiers::none());
    let box_focus = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| window.focus(&box_focus, cx));
    assert!(!cx.update(|window, cx| focus_visible(&box_focus, window, cx)));
    press(&root, cx, "ctrl-k");
    let search = root.read_with(cx, |root, cx| root.focus(PALETTE, cx));
    assert!(cx.update(|window, cx| focus_visible(&search, window, cx)));
}
