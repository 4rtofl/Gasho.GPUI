// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How long the notices of the plugins and their toasts show, how many of them, and where, in a window
//! (4rtofl/Gasho.GPUI#1128); and the focus on the controls of a notice (4rtofl/Gasho.GPUI#1146).

use gasho_gpui::plugin_views::{Notice, NoticeButton, Tone};
use gpui::{FocusHandle, MouseButton};

use super::super::super::builtin_plugins::TERMINAL_TEST;
use super::super::super::input::InputEvent;
use super::super::super::settings::SettingsField;
use super::super::super::{PALETTE, SESSION_NAME};
use super::super::embed_tests::embedding;
use super::asks::next_of;
use super::pages::{go, kanban, page, with};
use super::*;

const NOTICES: [&str; 5] = [
    "plugin-notice-1",
    "plugin-notice-2",
    "plugin-notice-3",
    "plugin-notice-4",
    "plugin-notice-5",
];
const TOASTS: [&str; 4] = ["plugin-toast-1", "plugin-toast-2", "plugin-toast-3", "plugin-toast-4"];

fn notice(tone: Tone) -> Notice {
    Notice {
        message: "知らせ".into(),
        tone,
        detail: None,
        button: None,
    }
}

fn with_button() -> Notice {
    let button = NoticeButton {
        label: "元に戻す".into(),
        action: "undo".into(),
    };
    Notice {
        button: Some(button),
        ..notice(Tone::Success)
    }
}

fn say(root: &Entity<Root>, notice: Notice, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.plugin_notice(notice, None, cx));
    redraw(root, cx);
}

fn toast(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.plugin_toast("保存しました".into(), cx));
    redraw(root, cx);
}

/// `tenths` of a second go by.
fn wait(root: &Entity<Root>, tenths: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(tenths * 100));
    cx.run_until_parked();
    redraw(root, cx);
}

/// Which of `names` show, by their numbers.
fn shown(names: &[&'static str], cx: &mut VisualTestContext) -> Vec<usize> {
    (1..)
        .zip(names)
        .filter_map(|(n, name)| cx.debug_bounds(name).map(|_| n))
        .collect()
}

fn bounds(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

fn point_away(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(5.), px(5.)), None, Modifiers::none());
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#1128 (1): a notice shows for 6 seconds, one with a button for 12, one of an error until it is
/// closed, and a toast for 5, each from when it came.
#[test]
fn each_goes_at_its_own_time() {
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app);
    say(&root, with_button(), cx);
    say(&root, notice(Tone::Error), cx);
    toast(&root, cx);
    wait(&root, 10, cx);
    say(&root, notice(Tone::Info), cx);
    wait(&root, 10, cx);
    toast(&root, cx);
    // 2 s after the first.
    for (tenths, notices, toasts) in [
        (29, &[1, 2, 3][..], &[1, 2][..]),
        (1, &[1, 2, 3], &[2]),
        (19, &[1, 2, 3], &[2]),
        (1, &[1, 2], &[]),
        (49, &[1, 2], &[]),
        (1, &[2], &[]),
        (6000, &[2], &[]),
    ] {
        wait(&root, tenths, cx);
        assert_eq!(shown(&NOTICES, cx), notices, "{tenths}");
        assert_eq!(shown(&TOASTS, cx), toasts, "{tenths}");
    }
}

/// 4rtofl/Gasho.GPUI#1128 (1): the newest four notices and the newest three toasts show, even as the oldest is one of
/// an error, or is pointed at.
#[test]
fn the_newest_four_notices_and_the_newest_three_toasts_show() {
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app);
    say(&root, notice(Tone::Error), cx);
    let at = bounds("plugin-notice-1", cx).center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    for _ in 0..3 {
        say(&root, notice(Tone::Info), cx);
        toast(&root, cx);
    }
    assert_eq!(shown(&NOTICES, cx), [1, 2, 3, 4]);
    assert_eq!(shown(&TOASTS, cx), [1, 2, 3]);
    say(&root, notice(Tone::Info), cx);
    toast(&root, cx);
    assert_eq!(shown(&NOTICES, cx), [2, 3, 4, 5]);
    assert_eq!(shown(&TOASTS, cx), [2, 3, 4]);
}

/// 4rtofl/Gasho.GPUI#1128 (1): one pointed at stays, and has its whole time again once it is left; a toast does not stay
/// for the pointer.
#[test]
fn one_pointed_at_stays_and_has_its_whole_time_again_once_left() {
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app);
    say(&root, notice(Tone::Info), cx);
    wait(&root, 50, cx);
    let at = bounds("plugin-notice-1", cx).center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    wait(&root, 300, cx);
    assert_eq!(shown(&NOTICES, cx), [1]);
    point_away(&root, cx);
    wait(&root, 59, cx);
    assert_eq!(shown(&NOTICES, cx), [1]);
    wait(&root, 1, cx);
    assert!(shown(&NOTICES, cx).is_empty());

    toast(&root, cx);
    let at = bounds("plugin-toast-1", cx).center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    wait(&root, 50, cx);
    assert!(shown(&TOASTS, cx).is_empty());
}

/// 4rtofl/Gasho.GPUI#1128 (1): one pressed on its words has the focus only until the screen, drawn again, takes the keys
/// back: it goes in its time.
#[test]
fn one_pressed_goes_in_its_time() {
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app);
    say(&root, notice(Tone::Info), cx);
    let at = bounds("plugin-notice-1", cx).center();
    cx.simulate_click(at, Modifiers::none());
    redraw(&root, cx);
    point_away(&root, cx);
    wait(&root, 59, cx);
    assert_eq!(shown(&NOTICES, cx), [1]);
    wait(&root, 1, cx);
    assert!(shown(&NOTICES, cx).is_empty());
}

/// 4rtofl/Gasho.GPUI#1128 (2): in a narrow window the notices are over the toasts, and come down as those go.
#[test]
fn in_a_narrow_window_the_notices_are_over_the_toasts() {
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app);
    cx.simulate_resize(size(px(500.), px(900.)));
    redraw(&root, cx);
    for _ in 0..2 {
        say(&root, notice(Tone::Error), cx);
    }
    for toasts in 0..=3 {
        if toasts > 0 {
            toast(&root, cx);
        }
        let [first, last] = ["plugin-notice-1", "plugin-notice-2"].map(|name| bounds(name, cx));
        assert_eq!(last.bottom(), px(900. - 12. - 50. * toasts as f32), "{toasts}");
        assert_eq!(first.bottom(), last.top() - px(8.));
        for card in [first, last] {
            assert_eq!(card.size.width, px(384.));
            assert_eq!(card.center().x, px(250.));
        }
        for name in &TOASTS[..toasts] {
            assert!(bounds(name, cx).top() >= last.bottom(), "{name} of {toasts}");
        }
    }
    wait(&root, 50, cx);
    assert_eq!(bounds("plugin-notice-2", cx).bottom(), px(900. - 12.));

    cx.simulate_resize(size(px(360.), px(900.)));
    redraw(&root, cx);
    let card = bounds("plugin-notice-2", cx);
    assert_eq!((card.left(), card.right()), (px(12.), px(360. - 12.)));
}

/// 4rtofl/Gasho.GPUI#1128 (5): in a wide window the notices are at its bottom right, and the toasts in its middle,
/// whichever else shows.
#[test]
fn in_a_wide_window_the_notices_are_at_its_right_and_the_toasts_in_its_middle() {
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app);
    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    for _ in 0..2 {
        say(&root, notice(Tone::Error), cx);
        toast(&root, cx);
    }
    let last = bounds("plugin-notice-2", cx);
    assert_eq!((last.right(), last.bottom()), (px(1400. - 16.), px(900. - 12.)));
    assert_eq!(last.size.width, px(384.));
    assert_eq!(bounds("plugin-notice-1", cx).bottom(), last.top() - px(8.));

    let last = bounds("plugin-toast-2", cx);
    assert_eq!(last.bottom(), px(900. - 16.));
    assert!((last.center().x - px(700.)).abs() <= px(0.5), "{last:?}");
    assert!(last.size.width < px(384.), "it is as wide as its words");
    assert_eq!(bounds("plugin-toast-1", cx).bottom(), last.top() - px(8.));
}

/// The screens a notice is told of over.
#[derive(Clone, Copy, Debug)]
enum Over {
    Conversation,
    Home,
    Plugin,
    Terminal,
    Settings,
    Narrow,
}

const SCREENS: [Over; 6] = [
    Over::Conversation,
    Over::Home,
    Over::Plugin,
    Over::Terminal,
    Over::Settings,
    Over::Narrow,
];

type Sent = Box<dyn Fn() -> Option<Value>>;

/// The window on `over`, with a view of the plugin p open besides, by its instance; and what is sent to gasho-hub.
fn on(over: Over, app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, Sent, String) {
    let (root, cx, sent): (_, _, Sent) = match over {
        Over::Terminal => {
            let (root, cx, sent) = embedding(app);
            (root, cx, Box::new(sent))
        }
        _ => {
            let (root, cx, sent) = with(app, json!([a_plugin("p", on_m1()), kanban()]));
            (root, cx, Box::new(sent))
        }
    };
    match over {
        Over::Conversation => {}
        Over::Home => go(&root, Route::Home, cx),
        Over::Plugin => go(&root, page("kanban", "board", &[]), cx),
        Over::Terminal => root.update_in(cx, |root, window, cx| {
            let test = json!({"id": TERMINAL_TEST.id(), "enabled": true, "manifest": {"id": TERMINAL_TEST.id(),
                "name": "端末", "version": "1.0.0", "api": TERMINAL_TEST.api(), "permissions": ["terminal"]}});
            let plugins = &mut root.live_mut().unwrap().machines.plugins;
            plugins.push(serde_json::from_value(test).unwrap());
            root.open_terminal(TERMINAL_TEST, window, cx);
        }),
        Over::Settings => go(&root, Route::Settings, cx),
        Over::Narrow => cx.simulate_resize(size(px(500.), px(900.))),
    }
    root.update(cx, |root, _| {
        // It renames and removes sessions.
        root.live_mut().unwrap().machines.list[0].daemon_version = Some("1.60.0".into());
    });
    let view = opened(&root, "p", cx);
    // What opens has come to its place.
    wait(&root, 10, cx);
    let instance = view.read_with(cx, |view, _| view.instance.clone());
    (root, cx, sent, instance)
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

/// The focus is on nothing: where the screen, drawn again, puts it.
fn at_rest(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.blur(cx));
    redraw(root, cx);
    let rest = focused(cx);
    assert!(rest.is_some(), "something has the keys");
    rest
}

/// The focus goes to `control` of a notice, which is not pressed: the button of the mouse is let go beside it.
fn focus(root: &Entity<Root>, control: &'static str, cx: &mut VisualTestContext) {
    let at = bounds(control, cx).center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(point(px(5.), px(5.)), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(point(px(5.), px(5.)), MouseButton::Left, Modifiers::none());
    redraw(root, cx);
}

fn say_of(root: &Entity<Root>, instance: &str, cx: &mut VisualTestContext) {
    let of = Some(instance.to_owned());
    root.update(cx, |root, cx| root.plugin_notice(with_button(), of, cx));
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#1146 (1, 2): the focus on the button or the × of a notice stays there as the screen is drawn again,
/// and the notice with it, until the focus leaves it: it goes at the end of the 12 seconds it has then.
fn stays_with_the_focus(over: Over) {
    for control in ["plugin-notice-1-action", "plugin-notice-1-close"] {
        let mut app = TestAppContext::single();
        let (root, cx, _sent, instance) = on(over, &mut app);
        let rest = at_rest(&root, cx);
        say_of(&root, &instance, cx);
        focus(&root, control, cx);
        let on_it = focused(cx);
        assert!(on_it.is_some() && on_it != rest, "{control} keeps the focus: {over:?}");
        for tenths in [119, 1, 120, 60] {
            wait(&root, tenths, cx);
            assert_eq!(focused(cx), on_it, "{control}, {over:?}");
            assert_eq!(shown(&NOTICES, cx), [1], "{control}, {over:?}");
        }
        assert_eq!(at_rest(&root, cx), rest, "{control}, {over:?}");
        wait(&root, 59, cx);
        assert_eq!(shown(&NOTICES, cx), [1], "{control}, {over:?}");
        wait(&root, 1, cx);
        assert!(shown(&NOTICES, cx).is_empty(), "{control}, {over:?}");
        assert_eq!(focused(cx), rest, "{control}, {over:?}");
    }
}

#[test]
fn a_notice_stays_with_the_focus_over_a_conversation() {
    stays_with_the_focus(Over::Conversation);
}

#[test]
fn a_notice_stays_with_the_focus_over_the_home() {
    stays_with_the_focus(Over::Home);
}

#[test]
fn a_notice_stays_with_the_focus_over_a_plugin_s_page() {
    stays_with_the_focus(Over::Plugin);
}

#[test]
fn a_notice_stays_with_the_focus_over_a_terminal() {
    stays_with_the_focus(Over::Terminal);
}

#[test]
fn a_notice_stays_with_the_focus_over_the_settings() {
    stays_with_the_focus(Over::Settings);
}

#[test]
fn a_notice_stays_with_the_focus_in_a_narrow_window() {
    stays_with_the_focus(Over::Narrow);
}

/// 4rtofl/Gasho.GPUI#1146 (3): the screen has the focus again as the notice that has it goes: as its × or its button is
/// pressed, or as newer ones leave no room for it.
#[test]
fn the_screen_has_the_focus_again_as_the_notice_goes() {
    for over in SCREENS {
        let mut app = TestAppContext::single();
        let (root, cx, sent, instance) = on(over, &mut app);
        let rest = at_rest(&root, cx);
        for (control, name) in [
            ("plugin-notice-1-close", "plugin-notice-1"),
            ("plugin-notice-2-action", "plugin-notice-2"),
        ] {
            say_of(&root, &instance, cx);
            focus(&root, control, cx);
            assert_ne!(focused(cx), rest, "{control} keeps the focus: {over:?}");
            cx.simulate_keystrokes("enter");
            redraw(&root, cx);
            assert!(cx.debug_bounds(name).is_none(), "{control} is pressed: {over:?}");
            assert_eq!(focused(cx), rest, "{control}, {over:?}");
        }
        assert_eq!(
            next_of(&sent, "plugin.view.event")["event"]["action"],
            "undo",
            "{over:?}"
        );

        // No view is open.
        root.update(cx, |root, cx| root.close_plugin_view(&instance, cx));
        say(&root, notice(Tone::Error), cx);
        focus(&root, "plugin-notice-3-close", cx);
        assert_ne!(focused(cx), rest, "{over:?}");
        for _ in 0..4 {
            root.update(cx, |root, cx| root.plugin_notice(notice(Tone::Error), None, cx));
        }
        // Nothing but the notices is drawn for them.
        cx.run_until_parked();
        assert!(cx.debug_bounds("plugin-notice-3").is_none(), "{over:?}");
        assert_eq!(focused(cx), rest, "newer ones came: {over:?}");
    }
}

/// 4rtofl/Gasho.GPUI#1146 (3): so it has as the button goes with the view it is of, and the notice stays.
#[test]
fn the_screen_has_the_focus_again_as_the_button_of_a_notice_goes_with_its_view() {
    for over in SCREENS {
        let mut app = TestAppContext::single();
        let (root, cx, _sent, instance) = on(over, &mut app);
        let rest = at_rest(&root, cx);
        say_of(&root, &instance, cx);
        focus(&root, "plugin-notice-1-action", cx);
        assert_ne!(focused(cx), rest, "{over:?}");
        root.update(cx, |root, cx| root.close_plugin_view(&instance, cx));
        cx.run_until_parked();
        assert_eq!(focused(cx), rest, "{over:?}");
        redraw(&root, cx);
        assert!(cx.debug_bounds("plugin-notice-1-action").is_none(), "{over:?}");
        assert_eq!(shown(&NOTICES, cx), [1], "{over:?}");
    }
}

/// 4rtofl/Gasho.GPUI#1146 (4): the command palette and a dialog take the focus from a notice as they open, and do not
/// leave it to one while they are open; the notice has it again as they close, as what had it before them does.
#[test]
fn the_palette_and_a_dialog_take_the_focus_from_a_notice() {
    let mut app = TestAppContext::single();
    let (root, cx, _sent, instance) = on(Over::Conversation, &mut app);
    say_of(&root, &instance, cx);
    for field in [PALETTE, SESSION_NAME] {
        focus(&root, "plugin-notice-1-close", cx);
        let on_it = focused(cx);
        root.update_in(cx, |root, window, cx| match field {
            PALETTE => root.toggle_palette(window, cx),
            _ => root.ask_rename("m1", "s1", window, cx),
        });
        redraw(&root, cx);
        assert_eq!(at(&root, cx), format!("input {field}"));
        cx.update(|window, cx| window.focus(on_it.as_ref().unwrap(), cx));
        redraw(&root, cx);
        assert_eq!(at(&root, cx), format!("input {field}"), "it is open over the screen");
        root.update(cx, |root, cx| match field {
            PALETTE => root.close_palette(cx),
            _ => root.close_modal(cx),
        });
        redraw(&root, cx);
        assert_eq!(focused(cx), on_it, "{field}");
    }
}

/// 4rtofl/Gasho.GPUI#1146 (4): the focus stays in a dialog that asks to confirm as notices come and go over it, and as
/// newer ones take the place of the one that had the focus before it; the screen has it once the dialog closes.
#[test]
fn a_dialog_that_asks_to_confirm_keeps_the_focus_as_notices_come_and_go() {
    let mut app = TestAppContext::single();
    let (root, cx, _sent, instance) = on(Over::Conversation, &mut app);
    let rest = at_rest(&root, cx);
    say_of(&root, &instance, cx);
    focus(&root, "plugin-notice-1-close", cx);
    root.update(cx, |root, cx| root.ask_remove("m1", "s1", cx));
    redraw(&root, cx);
    let in_dialog = |cx: &mut VisualTestContext| {
        let has = cx.update(|window, cx| root.read(cx).confirming_focused(window, cx));
        assert!(has, "the dialog has the focus");
        focused(cx)
    };
    let first = in_dialog(cx);
    for tenths in [119, 1] {
        wait(&root, tenths, cx);
        assert_eq!(in_dialog(cx), first, "{tenths}");
    }
    assert!(shown(&NOTICES, cx).is_empty(), "the focus is not in it");
    for n in 0..5 {
        say(&root, notice(Tone::Info), cx);
        assert_eq!(in_dialog(cx), first, "{n}");
    }
    wait(&root, 60, cx);
    assert_eq!(in_dialog(cx), first);
    assert_eq!(cx.debug_bounds("plugin-notice-6"), None);
    root.update(cx, |root, cx| root.close_modal(cx));
    redraw(&root, cx);
    assert_eq!(focused(cx), rest);
}

/// Tab (Shift+Tab, `back`) pressed wherever the focus is: in the settings' fields and the command palette's, as in the
/// message box ([`tab`]), it is the field's own, which the tests' window does not hear from them.
fn tab_anywhere(root: &Entity<Root>, cx: &mut VisualTestContext, back: bool) {
    let event = InputEvent::Tab { back };
    let took = cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            let setting =
                (SettingsField::ALL.into_iter()).find(|&field| root.settings_field_focus(field, cx).is_focused(window));
            if let Some(field) = setting {
                root.settings_field_event(field, &event, window, cx);
            } else if root.focus(PALETTE, cx).is_focused(window) {
                root.input_event(PALETTE, &event, window, cx);
            } else {
                return false;
            }
            true
        })
    });
    if took {
        redraw(root, cx);
    } else {
        tab(root, cx, back);
    }
}

#[test]
fn tab_and_shift_tab_reach_notices_on_every_screen_and_cycle_back() {
    for over in SCREENS {
        for back in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx, _sent, instance) = on(over, &mut app);
            say_of(&root, &instance, cx);
            let _ = at_rest(&root, cx);
            let mut hit_notice = false;
            let mut left_notice = false;
            let mut seen_controls = Vec::new();
            for _ in 0..120 {
                tab_anywhere(&root, cx, back);
                let on_notice = cx.update(|window, cx| root.read(cx).plugin_notice_focused(window, cx));
                if on_notice {
                    hit_notice = true;
                    let handle = focused(cx).expect("a control of the notice has focus");
                    if !seen_controls.contains(&handle) {
                        seen_controls.push(handle);
                    }
                } else if hit_notice {
                    left_notice = true;
                    break;
                }
            }
            assert!(hit_notice, "{over:?} (back: {back}): Tab must reach the plugin notice");
            assert!(
                seen_controls.len() >= 2,
                "{over:?} (back: {back}): must visit both action button and close button (visited {})",
                seen_controls.len()
            );
            assert!(
                left_notice,
                "{over:?} (back: {back}): Tab must leave the notice back to the screen"
            );
        }
    }

    // While a dialog or the command palette is open over the home or settings, Tab stays inside it and does not reach
    // the plugin notice (verified directly against the notice's own focus handles and the active overlay's focus).
    for over in [Over::Home, Over::Settings] {
        let mut app = TestAppContext::single();
        let (root, cx, _sent, instance) = on(over, &mut app);
        say_of(&root, &instance, cx);
        focus(&root, "plugin-notice-1-action", cx);
        let notice_action = focused(cx).expect("action handle");
        focus(&root, "plugin-notice-1-close", cx);
        let notice_close = focused(cx).expect("close handle");
        let _ = at_rest(&root, cx);

        root.update_in(cx, |root, window, cx| root.toggle_palette(window, cx));
        redraw(&root, cx);
        for _ in 0..15 {
            tab_anywhere(&root, cx, false);
            let now = focused(cx);
            assert_ne!(
                now.as_ref(),
                Some(&notice_action),
                "{over:?}: palette leaked to notice action"
            );
            assert_ne!(
                now.as_ref(),
                Some(&notice_close),
                "{over:?}: palette leaked to notice close"
            );
            assert_eq!(
                at(&root, cx),
                format!("input {PALETTE}"),
                "{over:?}: focus stays in palette"
            );
        }
        root.update(cx, |root, cx| root.close_palette(cx));
        redraw(&root, cx);
        root.update(cx, |root, cx| root.ask_remove("m1", "s1", cx));
        redraw(&root, cx);
        for _ in 0..15 {
            tab_anywhere(&root, cx, false);
            let now = focused(cx);
            assert_ne!(
                now.as_ref(),
                Some(&notice_action),
                "{over:?}: dialog leaked to notice action"
            );
            assert_ne!(
                now.as_ref(),
                Some(&notice_close),
                "{over:?}: dialog leaked to notice close"
            );
            assert!(
                cx.update(|window, cx| root.read(cx).confirming_focused(window, cx)),
                "{over:?}: focus stays in confirm dialog"
            );
        }
    }

    // On Home with both a top warning banner and a plugin notice shown together, both forward and reverse Tab visit
    // both regions on every full cycle.
    for back in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx, _sent, instance) = on(Over::Home, &mut app);
        root.update(cx, |root, cx| {
            root.notice = Some("ホームの上の案内".into());
            cx.notify();
        });
        redraw(&root, cx);
        say_of(&root, &instance, cx);
        let _ = at_rest(&root, cx);

        let mut order: Vec<&'static str> = Vec::new();
        let mut current: Option<&'static str> = None;
        for _ in 0..240 {
            tab_anywhere(&root, cx, back);
            let region = cx.update(|window, cx| {
                let root = root.read(cx);
                if root.banner_focused(window) {
                    Some("banner")
                } else if root.plugin_notice_focused(window, cx) {
                    Some("notice")
                } else {
                    None
                }
            });
            if region != current {
                if let Some(region) = region {
                    order.push(region);
                }
                current = region;
            }
            if order.len() >= 4 {
                break;
            }
        }
        assert!(
            order == ["banner", "notice", "banner", "notice"] || order == ["notice", "banner", "notice", "banner"],
            "Home (back: {back}) with banner + plugin notice must alternate between both across 2 cycles (order={order:?})"
        );
    }
}
