// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use gpui::{
    Bounds, Context, Entity, FocusHandle, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Render, Subscription, Task,
    TestAppContext, VisualTestContext, point, size,
};

use super::super::confirm::{AsyncConfirmDialog, ConfirmText, Confirmed};
use super::super::modal::ModalHost;
use super::super::theme::BACKGROUND;
use super::*;

/// How long a toast that goes by itself shows here.
const SHOWN: Duration = Duration::from_secs(6);

struct Shown {
    id: u32,
    toast: Toast,
    /// It goes by itself.
    goes: bool,
    gone: Option<Task<()>>,
}

/// A screen that shows toasts and has each go in time, as an app's does, over a button and a dialog.
struct Screen {
    focus: FocusHandle,
    toasts: ToastHandle<u32>,
    shown: Vec<Shown>,
    said: u32,
    narrow: bool,
    middle: bool,
    raised: Pixels,
    /// Whether the dialog is drawn after the toasts.
    dialog_last: bool,
    dialogs: Entity<ModalHost>,
    /// What the toasts told of, but for the pointer.
    told: Vec<ToastEvent<u32>>,
    /// How often what is under them all was pressed.
    under: usize,
    _redraw: Subscription,
}

impl Screen {
    fn say(&mut self, toast: Toast, goes: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.said += 1;
        let id = self.said;
        self.shown.push(Shown {
            id,
            toast,
            goes,
            gone: None,
        });
        self.count(id, window, cx);
        cx.notify();
    }

    /// Has the toast `id` go after its time, counted from now, unless it is held then.
    fn count(&mut self, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self.shown.iter_mut().find(|shown| shown.id == id && shown.goes) else {
            return;
        };
        shown.gone = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(SHOWN).await;
                let held = this.update_in(cx, |this, window, cx| {
                    let held = this.toasts.is_held(id, window, cx);
                    if !held {
                        this.shown.retain(|shown| shown.id != id);
                        cx.notify();
                    }
                    held
                });
                if !held.unwrap_or(false) {
                    break;
                }
            }
        }));
    }

    fn toast_event(&mut self, event: ToastEvent<u32>, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            ToastEvent::Action(id) | ToastEvent::Close(id) => {
                self.told.push(event);
                self.shown.retain(|shown| shown.id != id);
                cx.notify();
            }
            ToastEvent::Pointed(id) => {
                if let Some(shown) = self.shown.iter_mut().find(|shown| shown.id == id) {
                    shown.gone = None;
                }
            }
            ToastEvent::Left(id) => self.count(id, window, cx),
        }
    }
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut toasts = ToastHost::new("toast", &self.toasts, cx.processor(Self::toast_event))
            .narrow(self.narrow)
            .raised(self.raised);
        if self.middle {
            toasts = toasts.middle();
        }
        for shown in &self.shown {
            toasts = toasts.toast(shown.id, shown.toast.clone());
        }
        let under = div()
            .id("under")
            .size_full()
            .on_click(cx.listener(|this, _, _, _| this.under += 1));
        let (first, last) = if self.dialog_last {
            (None, Some(self.dialogs.clone()))
        } else {
            (Some(self.dialogs.clone()), None)
        };
        div()
            .size_full()
            .bg(BACKGROUND())
            .track_focus(&self.focus)
            .child(under)
            .children(first)
            .child(toasts)
            .children(last)
    }
}

/// A window, 1000 by 600, with a [`Screen`] that has the focus.
fn opened(app: &mut TestAppContext) -> (Entity<Screen>, &mut VisualTestContext) {
    let (screen, cx) = app.add_window_view(|window, cx| {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let dialogs = cx.new(|cx| ModalHost::new(focus.clone(), cx));
        Screen {
            focus,
            toasts: ToastHandle::default(),
            shown: Vec::new(),
            said: 0,
            narrow: false,
            middle: false,
            raised: px(0.),
            dialog_last: false,
            _redraw: cx.observe(&dialogs, |_, _, cx| cx.notify()),
            dialogs,
            told: Vec::new(),
            under: 0,
        }
    });
    cx.simulate_resize(size(px(1000.), px(600.)));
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

fn wait(cx: &mut VisualTestContext, seconds: u64) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    settle(cx);
}

/// Shows `toast`, which goes by itself.
fn say(screen: &Entity<Screen>, toast: Toast, cx: &mut VisualTestContext) {
    screen.update_in(cx, |screen, window, cx| screen.say(toast, true, window, cx));
    settle(cx);
}

/// Shows `toast` until it is closed.
fn say_for_good(screen: &Entity<Screen>, toast: Toast, cx: &mut VisualTestContext) {
    screen.update_in(cx, |screen, window, cx| screen.say(toast, false, window, cx));
    settle(cx);
}

fn done() -> Toast {
    Toast::new(Tone::Success, "できました")
}

fn failed() -> Toast {
    Toast::new(Tone::Error, "できませんでした")
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

fn shows(cx: &mut VisualTestContext, name: &'static str) -> bool {
    cx.debug_bounds(name).is_some()
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
}

fn point_at(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    settle(cx);
}

/// The key `name` pressed and let go: GPUI clicks what has the focus as Enter and Space come up.
fn key(cx: &mut VisualTestContext, name: &'static str) {
    let keystroke = Keystroke::parse(name).expect("a key");
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    settle(cx);
    cx.simulate_event(KeyUpEvent { keystroke });
    settle(cx);
}

fn tab(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
}

fn told(screen: &Entity<Screen>, cx: &VisualTestContext) -> Vec<ToastEvent<u32>> {
    screen.read_with(cx, |screen, _| screen.told.clone())
}

#[gpui::test]
fn they_show_one_under_the_other_at_the_bottom_right_the_newest_last(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    assert!(!shows(cx, "toast"), "nothing is drawn while there is none");
    for toast in [done(), failed()] {
        say(&screen, toast, cx);
    }
    let (first, second) = (bounds(cx, "toast-1"), bounds(cx, "toast-2"));
    assert_eq!(second.bottom(), px(600. - 12.));
    assert_eq!(first.bottom(), second.top() - px(8.));
    for card in [first, second] {
        assert_eq!((card.right(), card.size.width), (px(1000. - 16.), px(384.)));
    }
}

#[gpui::test]
fn in_a_narrow_window_they_are_as_wide_as_it_and_over_what_is_under_them(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    cx.simulate_resize(size(px(360.), px(600.)));
    screen.update(cx, |screen, _| {
        screen.narrow = true;
        screen.raised = px(50.);
    });
    say(&screen, done(), cx);
    let card = bounds(cx, "toast-1");
    assert_eq!((card.left(), card.right()), (px(12.), px(360. - 12.)));
    assert_eq!(card.bottom(), px(600. - 12. - 50.));
}

#[gpui::test]
fn lines_show_in_the_middle_with_nothing_to_press(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    screen.update(cx, |screen, _| screen.middle = true);
    say(&screen, Toast::line("コピーしました"), cx);
    let line = bounds(cx, "toast-1");
    assert!((line.center().x - px(500.)).abs() <= px(0.5), "{line:?}");
    assert!(line.size.width < px(384.), "it is as wide as its words");
    assert_eq!(line.bottom(), px(600. - 16.));
    assert!(!shows(cx, "toast-1-close"));

    // What is under it is pressed through it, and pointing at it does not keep it.
    click(cx, "toast-1");
    assert_eq!(screen.read_with(cx, |screen, _| screen.under), 1);
    wait(cx, 7);
    assert!(!shows(cx, "toast-1"));
}

#[gpui::test]
fn one_pointed_at_stays_and_counts_anew_once_it_is_left(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    say(&screen, done(), cx);
    say(&screen, done(), cx);
    wait(cx, 4);
    // The last, which stays where it is as the one over it goes.
    let at = bounds(cx, "toast-2").center();
    point_at(cx, at);
    wait(cx, 20);
    assert!(shows(cx, "toast-2"), "it is pointed at");
    assert!(!shows(cx, "toast-1"), "the other is not");
    let held =
        |cx: &mut VisualTestContext| screen.update_in(cx, |screen, window, cx| screen.toasts.is_held(2, window, cx));
    assert!(held(cx));

    point_at(cx, point(px(5.), px(5.)));
    assert!(!held(cx));
    wait(cx, 5);
    assert!(shows(cx, "toast-2"), "its time is counted from when it was left");
    wait(cx, 2);
    assert!(!shows(cx, "toast-2"));
}

#[gpui::test]
fn one_with_the_focus_stays_until_the_focus_leaves_it(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    say(&screen, done(), cx);
    tab(cx);
    wait(cx, 20);
    assert!(shows(cx, "toast-1"), "its × has the focus");
    cx.update(|window, cx| {
        let focus = screen.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    wait(cx, 7);
    assert!(!shows(cx, "toast-1"));
}

#[gpui::test]
fn its_cross_closes_it_alone(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    for _ in 0..3 {
        say_for_good(&screen, failed(), cx);
    }
    wait(cx, 60);
    click(cx, "toast-2-close");
    assert_eq!(told(&screen, cx), [ToastEvent::Close(2)]);
    assert!(shows(cx, "toast-1") && !shows(cx, "toast-2") && shows(cx, "toast-3"));
    assert_eq!(
        screen.read_with(cx, |screen, _| screen.under),
        0,
        "not what is under it"
    );
}

#[gpui::test]
fn its_button_is_told_of_once_and_is_there_only_while_it_can_be_pressed(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    say(&screen, done().action("元に戻す"), cx);
    say(&screen, done(), cx);
    assert!(shows(cx, "toast-1-action") && !shows(cx, "toast-2-action"));
    click(cx, "toast-1-action");
    assert_eq!(told(&screen, cx), [ToastEvent::Action(1)]);
    assert!(!shows(cx, "toast-1"));
}

#[gpui::test]
fn the_keys_press_its_button_and_its_cross_once(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    for (toast, tabs, pressed, event) in [
        (1, 1, "enter", ToastEvent::Action(1)),
        (2, 1, "space", ToastEvent::Action(2)),
        (3, 2, "enter", ToastEvent::Close(3)),
        (4, 2, "space", ToastEvent::Close(4)),
    ] {
        cx.update(|window, cx| {
            let focus = screen.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        say_for_good(&screen, done().action("元に戻す"), cx);
        for _ in 0..tabs {
            tab(cx);
        }
        key(cx, pressed);
        assert_eq!(told(&screen, cx), [event], "{pressed} on the toast {toast}");
        screen.update(cx, |screen, _| screen.told.clear());
    }
}

#[gpui::test]
fn those_left_keep_the_focus_as_another_goes(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    say(&screen, done(), cx);
    say_for_good(&screen, failed(), cx);
    tab(cx);
    tab(cx);
    wait(cx, 7);
    assert!(!shows(cx, "toast-1") && shows(cx, "toast-2"));
    key(cx, "enter");
    assert_eq!(told(&screen, cx), [ToastEvent::Close(2)]);
}

#[gpui::test]
fn a_long_detail_scrolls_in_it(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    say(&screen, failed().detail("くわしいこと\n".repeat(40)), cx);
    assert_eq!(bounds(cx, "toast-1-detail").size.height, px(128.));
    assert!(bounds(cx, "toast-1").size.height < px(200.));
}

fn confirm(screen: &Entity<Screen>, cx: &mut VisualTestContext) {
    let text = ConfirmText {
        title: "消しますか？".into(),
        confirm: "消す".into(),
        working: "消しています…".into(),
    };
    screen.update_in(cx, |screen, window, cx| {
        let dialog = cx.new(|cx| AsyncConfirmDialog::new(text, |_, _| Confirmed::Started(Task::ready(Ok(()))), cx));
        screen
            .dialogs
            .update(cx, |dialogs, cx| dialogs.open(dialog, window, cx));
    });
    wait(cx, 1);
}

#[gpui::test]
fn they_are_over_a_dialog_drawn_before_them_and_under_one_drawn_after(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    say_for_good(&screen, failed(), cx);
    let open = |cx: &mut VisualTestContext| screen.read_with(cx, |screen, cx| screen.dialogs.read(cx).is_open());
    confirm(&screen, cx);
    click(cx, "toast-1-close");
    assert_eq!(told(&screen, cx), [ToastEvent::Close(1)]);
    assert!(open(cx), "the dialog did not take the press");

    say_for_good(&screen, failed(), cx);
    screen.update(cx, |screen, cx| {
        screen.dialog_last = true;
        cx.notify();
    });
    settle(cx);
    click(cx, "toast-2-close");
    assert!(!open(cx), "the press was beside the dialog");
    assert!(shows(cx, "toast-2"));
}
