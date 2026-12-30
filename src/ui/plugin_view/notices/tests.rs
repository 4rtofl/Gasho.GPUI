// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the focus in a notice does as the times come (4rtofl/Gasho.GPUI#1128). Each focuses one, has the times come
//! before the window is drawn, and has the focus leave it then.

use gpui::{Entity, TestAppContext, VisualContext as _, VisualTestContext};

use super::super::super::tab_stops::session_tests::redraw;
use super::super::tests::window;
use super::*;

const TENTH: Duration = Duration::from_millis(100);

/// Two notices, the second 3 s after the first, 5.9 s after which `focused` of them has the focus as the time comes,
/// 6 s after the first came.
fn as_the_time_comes(
    app: &mut TestAppContext,
    focused: usize,
) -> (Entity<Root>, &mut VisualTestContext, [NoticeId; 2]) {
    let (root, cx, _) = window(app);
    let start = cx.executor().now();
    for wait in [30, 29] {
        root.update(cx, |root, cx| root.plugin_notice_of("知らせ".into(), Tone::Info, cx));
        redraw(&root, cx);
        pass(&root, wait, cx);
    }
    let ids: [NoticeId; 2] = shown(&root, cx).try_into().expect("both show");
    let handle = cx.window_handle();
    cx.cx.update(|cx| {
        let focused = handle.update(cx, |_, window, cx| {
            let held = notices(&root, cx).held.clone();
            window.blur(cx);
            (0..200).any(|_| {
                window.focus_next(cx);
                held.is_held(ids[focused], window, cx)
            })
        });
        assert!(focused.unwrap(), "Tab comes to its ×");
        root.update(cx, |root, cx| root.end_plugin_notices(start + 60 * TENTH, cx));
        handle.update(cx, |_, window, cx| window.blur(cx)).unwrap();
    });
    redraw(&root, cx);
    (root, cx, ids)
}

fn notices<'a>(root: &Entity<Root>, cx: &'a gpui::App) -> &'a Notices {
    let views = root.read(cx).plugin_views();
    &views.expect("the screen is connected").notices
}

fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<NoticeId> {
    cx.update(|_, cx| notices(root, cx).cards.iter().map(|(id, _)| id).collect())
}

/// `tenths` of a second go by.
fn pass(root: &Entity<Root>, tenths: u32, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(tenths * TENTH);
    cx.run_until_parked();
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#1128 (1).
#[test]
fn one_with_the_focus_as_its_time_comes_has_its_whole_time_again() {
    let mut app = TestAppContext::single();
    let (root, cx, [first, second]) = as_the_time_comes(&mut app, 0);
    assert_eq!(shown(&root, cx), [first, second]);
    // To 9 s, the second's own time, and to 12 s.
    pass(&root, 30, cx);
    assert_eq!(shown(&root, cx), [first, second]);
    pass(&root, 1, cx);
    assert_eq!(shown(&root, cx), [first]);
    pass(&root, 29, cx);
    assert_eq!(shown(&root, cx), [first]);
    pass(&root, 1, cx);
    assert!(shown(&root, cx).is_empty());
}

/// 4rtofl/Gasho.GPUI#1128 (1).
#[test]
fn the_focus_puts_off_no_time_that_has_not_come() {
    let mut app = TestAppContext::single();
    let (root, cx, [_, second]) = as_the_time_comes(&mut app, 1);
    assert_eq!(shown(&root, cx), [second]);
    pass(&root, 30, cx);
    assert_eq!(shown(&root, cx), [second]);
    pass(&root, 1, cx);
    assert!(shown(&root, cx).is_empty());
}
