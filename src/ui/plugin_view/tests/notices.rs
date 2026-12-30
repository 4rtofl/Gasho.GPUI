// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How long the notices of the plugins and their toasts show, how many of them, and where, in a window
//! (4rtofl/Gasho.GPUI#1128).

use gasho_gpui::plugin_views::{Notice, NoticeButton, Tone};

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
