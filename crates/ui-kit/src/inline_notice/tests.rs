// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gpui::{Bounds, Context, Entity, FocusHandle, Modifiers, Render, TestAppContext, VisualTestContext, size};

use super::super::tab_stops::Stops;
use super::super::theme::BACKGROUND;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pressed {
    Action,
    Close,
}

type Notice = fn() -> InlineNotice;

/// A screen that shows one notice over its page until it is closed.
struct Screen {
    focus: FocusHandle,
    stops: Stops,
    /// Whether the keys come to the notice's buttons.
    keyed: bool,
    buttons: bool,
    notice: Option<Notice>,
    pressed: Vec<Pressed>,
}

impl Screen {
    fn on(pressed: Pressed, cx: &Context<Self>) -> impl Fn(&mut Window, &mut App) + 'static {
        let this = cx.weak_entity();
        move |_, cx| {
            this.update(cx, |this, cx| {
                this.pressed.push(pressed);
                if pressed == Pressed::Close {
                    this.notice = None;
                }
                cx.notify();
            })
            .expect("the screen is there while its notice is pressed");
        }
    }
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notice = self.notice.map(|notice| {
            let mut notice = notice();
            if self.buttons {
                notice = notice
                    .action("読み込み直す", Self::on(Pressed::Action, cx))
                    .on_close(Self::on(Pressed::Close, cx));
            }
            if self.keyed {
                notice = notice.keyed(&self.stops, cx);
            }
            notice
        });
        div()
            .size_full()
            .bg(BACKGROUND())
            .track_focus(&self.focus)
            .flex()
            .flex_col()
            .children(notice)
            .child(div().debug_selector(|| "page".into()).flex_1())
    }
}

/// A window, 800 by 600, whose screen says `notice`.
fn opened(app: &mut TestAppContext, notice: Notice, buttons: bool) -> (Entity<Screen>, &mut VisualTestContext) {
    let (screen, cx) = app.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Screen {
            focus,
            stops: Stops::default(),
            keyed: false,
            buttons,
            notice: Some(notice),
            pressed: Vec::new(),
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, _| window.activate_window());
    settle(cx);
    (screen, cx)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
}

fn pressed(screen: &Entity<Screen>, cx: &VisualTestContext) -> Vec<Pressed> {
    screen.read_with(cx, |screen, _| screen.pressed.clone())
}

const LONG: &str = "Gasho サーバー（gasho-hub）が、このアプリより古いバージョンです。うまく動かないところがあります。「端末」の画面から Gasho サーバーを上げてください。";

#[gpui::test]
fn a_band_is_as_wide_as_the_page_and_the_page_is_under_it(app: &mut TestAppContext) {
    let (_, cx) = opened(app, || InlineNotice::band("notice", "知らせ"), false);
    let (band, page) = (bounds(cx, "notice"), bounds(cx, "page"));
    assert_eq!((band.left(), band.right()), (px(0.), px(800.)));
    assert_eq!(page.top(), band.bottom());
    assert_eq!(bounds(cx, "notice-text").left(), px(16.));
    for none in ["notice-icon", "notice-action", "notice-close"] {
        assert_eq!(cx.debug_bounds(none), None, "{none}");
    }
}

#[gpui::test]
fn a_band_of_a_warning_has_its_icon_first_and_nears_the_edges_of_a_narrow_window(app: &mut TestAppContext) {
    let (screen, cx) = opened(app, || InlineNotice::band("notice", "知らせ").warning(), true);
    let icon = bounds(cx, "notice-icon");
    assert_eq!((icon.left(), icon.size.width), (px(16.), px(15.)));
    assert_eq!(bounds(cx, "notice-text").left(), icon.right() + px(12.));
    assert_eq!(bounds(cx, "notice-close").right(), px(800. - 16.));

    // The window's own buttons are at its right: the band ends before them.
    let show = |notice: Notice, cx: &mut VisualTestContext| {
        screen.update(cx, |screen, cx| {
            screen.notice = Some(notice);
            cx.notify();
        });
        settle(cx);
        (bounds(cx, "notice-icon").left(), bounds(cx, "notice-close").right())
    };
    let narrow = show(|| InlineNotice::band("notice", "知らせ").warning().narrow(true), cx);
    assert_eq!(narrow, (px(12.), px(800. - 12.)));
    let room = show(|| InlineNotice::band("notice", "知らせ").warning().room(px(100.)), cx);
    assert_eq!(room, (px(16.), px(800. - 100. - 16.)));
    // Those at its left are over it: the band begins past them, however narrow.
    let past = show(
        || {
            InlineNotice::band("notice", "知らせ")
                .warning()
                .narrow(true)
                .starts_at(px(76.))
        },
        cx,
    );
    assert_eq!(past, (px(76.), px(800. - 12.)));
}

#[gpui::test]
fn a_band_that_wraps_has_its_buttons_under_its_words_where_there_is_no_room_for_them(app: &mut TestAppContext) {
    let (screen, cx) = opened(app, || InlineNotice::band("notice", LONG).warning().wraps(), true);
    let parts = ["notice", "notice-icon", "notice-text", "notice-action", "notice-close"];
    let wide = parts.map(|part| bounds(cx, part));
    let show = |notice: Notice, cx: &mut VisualTestContext| {
        screen.update(cx, |screen, cx| {
            screen.notice = Some(notice);
            cx.notify();
        });
        settle(cx);
    };
    show(|| InlineNotice::band("notice", LONG).warning(), cx);
    assert_eq!(parts.map(|part| bounds(cx, part)), wide, "as any other, with room");

    cx.simulate_resize(size(px(110.), px(600.)));
    settle(cx);
    let beside = bounds(cx, "notice-action");
    assert!(
        beside.left() > bounds(cx, "notice-icon").right(),
        "it stays beside them"
    );
    show(|| InlineNotice::band("notice", LONG).warning().wraps(), cx);
    let (text, action) = (bounds(cx, "notice-text"), bounds(cx, "notice-action"));
    assert_eq!(action.top(), text.bottom() + px(4.));
    assert_eq!(action.left(), px(16.));
}

#[gpui::test]
fn its_button_and_its_cross_are_told_of(app: &mut TestAppContext) {
    let (screen, cx) = opened(app, || InlineNotice::band("notice", "知らせ").warning(), true);
    click(cx, "notice-action");
    assert_eq!(pressed(&screen, cx), [Pressed::Action]);
    assert!(cx.debug_bounds("notice").is_some(), "it stays until it is closed");
    click(cx, "notice-close");
    assert_eq!(pressed(&screen, cx), [Pressed::Action, Pressed::Close]);
    assert!(cx.debug_bounds("notice").is_none());
    assert_eq!(bounds(cx, "page").top(), px(0.));
}

#[gpui::test]
fn long_words_take_more_lines_and_leave_the_buttons_whole(app: &mut TestAppContext) {
    let (_, cx) = opened(app, || InlineNotice::band("notice", LONG).warning(), true);
    let one_line = bounds(cx, "notice-text").size.height;
    let button = bounds(cx, "notice-action").size;
    cx.simulate_resize(size(px(360.), px(600.)));
    settle(cx);
    assert!(bounds(cx, "notice-text").size.height > one_line);
    assert_eq!(bounds(cx, "notice-action").size, button);
    assert_eq!(bounds(cx, "notice-close").right(), px(360. - 16.));
}

#[gpui::test]
fn the_keys_come_to_its_buttons_where_the_screen_has_them_do(app: &mut TestAppContext) {
    let (screen, cx) = opened(app, || InlineNotice::band("notice", "知らせ"), true);
    let tab = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.focus_next(cx));
        settle(cx);
    };
    tab(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    assert_eq!(pressed(&screen, cx), [], "the pointer alone presses them");

    screen.update(cx, |screen, cx| {
        screen.keyed = true;
        cx.notify();
    });
    settle(cx);
    cx.update(|window, cx| {
        let focus = screen.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    tab(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    tab(cx);
    cx.simulate_keystrokes("space");
    settle(cx);
    assert_eq!(pressed(&screen, cx), [Pressed::Action, Pressed::Close]);
}

#[gpui::test]
fn a_box_is_as_high_as_its_words_with_room_around_them(app: &mut TestAppContext) {
    let (_, cx) = opened(
        app,
        || InlineNotice::boxed("notice", BoxTone::Warning, "名前を変えられませんでした"),
        false,
    );
    let (notice, text) = (bounds(cx, "notice"), bounds(cx, "notice-text"));
    assert_eq!(text.left() - notice.left(), px(12.));
    assert_eq!(text.top() - notice.top(), px(8.));
    assert_eq!(notice.bottom() - text.bottom(), px(8.));
    assert_eq!(text.size.height, px(20.), "`text-sm`");
}
