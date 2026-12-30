// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::cell::RefCell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};
use std::time::Duration;

use gpui::{
    Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, TestAppContext,
    VisualTestContext, size,
};

use super::super::focus_ring::{self, drawn};
use super::super::modal::ModalHost;
use super::*;

/// What a confirmed dialog waits for, until the test answers it.
#[derive(Clone, Default)]
struct Answer(Rc<RefCell<Waiting>>);

#[derive(Default)]
struct Waiting {
    result: Option<Result<(), Failure>>,
    waker: Option<Waker>,
}

impl Answer {
    async fn answered(self) -> Result<(), Failure> {
        poll_fn(|cx| {
            let Waiting { result, waker } = &mut *self.0.borrow_mut();
            result.take().map_or_else(
                || {
                    *waker = Some(cx.waker().clone());
                    Poll::Pending
                },
                Poll::Ready,
            )
        })
        .await
    }

    fn answer(self, result: Result<(), Failure>) {
        let mut waiting = self.0.borrow_mut();
        waiting.result = Some(result);
        waiting.waker.take().expect("the dialog waits for it").wake();
    }
}

struct Screen {
    focus: FocusHandle,
    host: Entity<ModalHost>,
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        focus_ring::watch_input(div())
            .track_focus(&self.focus)
            .size_full()
            .child(self.host.clone())
    }
}

/// A window whose dialog asks whether to remove a session, and what each time it was confirmed waits for.
struct Asked<'a> {
    host: Entity<ModalHost>,
    dialog: Entity<AsyncConfirmDialog>,
    checkbox: Stop,
    started: Rc<RefCell<Vec<Answer>>>,
    cx: &'a mut VisualTestContext,
}

fn ask(app: &mut TestAppContext) -> Asked<'_> {
    ask_as(app, |dialog, _| dialog)
}

fn said(why: &'static str) -> Failure {
    SharedString::from(why).into()
}

/// [`ask`], of the dialog as `made` makes it.
fn ask_as(app: &mut TestAppContext, made: impl FnOnce(AsyncConfirmDialog, &App) -> AsyncConfirmDialog) -> Asked<'_> {
    let (screen, cx) = app.add_window_view(|_, cx| {
        let focus = cx.focus_handle();
        Screen {
            host: cx.new(|cx| ModalHost::new(focus.clone(), cx)),
            focus,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    let started = Rc::new(RefCell::new(Vec::new()));
    let checkbox = cx.update(|_, cx| Stop::new(cx));
    let dialog = cx.new(|cx| {
        let text = ConfirmText {
            title: "セッションを削除しますか？".into(),
            confirm: "削除する".into(),
            working: "削除しています…".into(),
        };
        let (started, drawn) = (started.clone(), checkbox.clone());
        let run = move |_: &mut Window, cx: &mut App| {
            let answer = Answer::default();
            started.borrow_mut().push(answer.clone());
            Confirmed::Started(cx.spawn(async move |_| answer.answered().await))
        };
        let dialog = AsyncConfirmDialog::new(text, run, cx)
            .danger()
            .body(move |_, _| {
                div()
                    .child("一覧から外します。".repeat(20))
                    .child(drawn.drawn(div().id("checkbox").size(px(16.)).track_focus(&drawn.focus)))
                    .into_any_element()
            })
            .controls([checkbox.clone()]);
        made(dialog, cx)
    });
    let host = screen.read_with(cx, |screen, _| screen.host.clone());
    cx.update(|window, cx| {
        window.activate_window();
        let focus = screen.read(cx).focus.clone();
        window.focus(&focus, cx);
        host.update(cx, |host, cx| host.open(dialog.clone(), window, cx));
    });
    let mut asked = Asked {
        host,
        dialog,
        checkbox,
        started,
        cx,
    };
    asked.settle();
    asked
}

impl Asked<'_> {
    fn settle(&mut self) {
        self.cx.run_until_parked();
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
    }

    /// `key` pressed and let go: GPUI clicks what has the focus as Enter and Space are let go.
    fn press(&mut self, key: &'static str) {
        self.cx.simulate_keystrokes(key);
        self.cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).expect("a key"),
        });
        self.settle();
    }

    fn click(&mut self, what: &'static str) {
        let at = self.cx.debug_bounds(what).expect("drawn").center();
        self.cx.simulate_click(at, Modifiers::none());
        self.settle();
    }

    fn answer(&mut self, result: Result<(), Failure>) {
        let answer = self.started.borrow_mut().pop().expect("it was started");
        answer.answer(result);
        self.settle();
    }

    fn started(&self) -> usize {
        self.started.borrow().len()
    }

    fn is_open(&self) -> bool {
        self.host.read_with(self.cx, |host, _| host.is_open())
    }

    fn busy(&self) -> bool {
        self.dialog.read_with(self.cx, |dialog, cx| dialog.busy(cx))
    }

    fn error(&self) -> Option<SharedString> {
        self.dialog.read_with(self.cx, |dialog, _| dialog.error().cloned())
    }

    fn at(&mut self) -> &'static str {
        let (cancel, confirm) = self.dialog.read_with(self.cx, |dialog, _| {
            (dialog.cancel.focus.clone(), dialog.confirm.focus.clone())
        });
        let checkbox = self.checkbox.focus.clone();
        self.cx.update(|window, _| {
            [("cancel", cancel), ("confirm", confirm), ("checkbox", checkbox)]
                .into_iter()
                .find(|(_, focus)| focus.is_focused(window))
                .map_or("none", |(name, _)| name)
        })
    }
}

#[gpui::test]
fn it_opens_on_its_cancel_where_enter_changes_nothing(app: &mut TestAppContext) {
    let mut asked = ask(app);
    assert_eq!(asked.at(), "cancel");
    asked.press("enter");
    assert!(!asked.is_open());
    assert_eq!(asked.started(), 0);
}

#[gpui::test]
fn tab_goes_from_what_its_body_has_to_its_buttons_ringed(app: &mut TestAppContext) {
    let mut asked = ask(app);
    asked.press("tab");
    assert_eq!(asked.at(), "confirm");
    let before = drawn::times();
    asked.cx.update(|window, _| window.refresh());
    asked.cx.run_until_parked();
    assert!(drawn::times() > before, "the keyboard brought the focus there");
    asked.press("tab");
    assert_eq!(asked.at(), "checkbox");
    asked.press("tab");
    assert_eq!(asked.at(), "cancel");
}

#[gpui::test]
fn confirmed_it_waits_and_closes_once_it_is_done(app: &mut TestAppContext) {
    let mut asked = ask(app);
    // A double click, before it is drawn again.
    let position = asked.cx.debug_bounds("confirm-run").expect("drawn").center();
    asked.cx.update(|window, cx| {
        for click_count in 1..=2 {
            let (button, modifiers) = (MouseButton::Left, Modifiers::none());
            let down = MouseDownEvent {
                button,
                position,
                modifiers,
                click_count,
                first_mouse: false,
            };
            let up = MouseUpEvent {
                button,
                position,
                modifiers,
                click_count,
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
        }
    });
    asked.settle();
    assert_eq!((asked.started(), asked.busy()), (1, true));

    asked.press("enter");
    asked.press("space");
    asked.click("confirm-run");
    assert_eq!(asked.started(), 1, "it is not started twice");
    asked.press("tab");
    assert_eq!(asked.at(), "confirm", "no button can be used");
    asked.press("escape");
    asked.click("confirm-cancel");
    assert!(asked.is_open(), "it stays to say how it went");

    asked.answer(Ok(()));
    assert!(!asked.is_open());
}

#[gpui::test]
fn it_says_why_it_failed_and_can_be_tried_again(app: &mut TestAppContext) {
    let mut asked = ask(app);
    asked.click("confirm-run");
    asked.answer(Err(said("つながっていません。")));
    assert!(asked.is_open());
    assert_eq!(asked.error().as_deref(), Some("つながっていません。"));
    assert!(asked.cx.debug_bounds("confirm-error").is_some(), "it is drawn");
    assert_eq!(asked.at(), "confirm", "the focus is where it was");

    asked.press("enter");
    assert_eq!((asked.started(), asked.busy(), asked.error()), (1, true, None));
    asked.answer(Err(said("まだつながっていません。")));
    asked.press("escape");
    assert!(!asked.is_open(), "it closes after a failure");
}

#[gpui::test]
fn what_it_says_wraps_inside_the_panel(app: &mut TestAppContext) {
    let asked = ask(app);
    let panel = asked.cx.debug_bounds("modal-panel").expect("the panel");
    let says = asked.cx.debug_bounds("confirm-says").expect("the body");
    assert_eq!(panel.size.width, px(448.));
    assert!(
        says.left() >= panel.left() && says.right() <= panel.right(),
        "{says:?} in {panel:?}"
    );
    assert!(says.size.height > px(40.), "on several lines: {says:?}");
}

#[gpui::test]
fn what_it_says_now_is_asked_as_it_is_drawn_and_it_is_not_confirmed_with_nothing_to_do(app: &mut TestAppContext) {
    let left = Rc::new(RefCell::new(2));
    let count = left.clone();
    let mut asked = ask_as(app, |dialog, _| {
        dialog.now(move |_| {
            let left = *count.borrow();
            ConfirmNow {
                text: ConfirmText {
                    title: format!("{left} 件を削除しますか？").into(),
                    confirm: "削".repeat(1 + 5 * left).into(),
                    working: "削除しています…".into(),
                },
                ready: left > 0,
            }
        })
    });
    let width = |asked: &mut Asked| asked.cx.debug_bounds("confirm-run").expect("drawn").size.width;
    let two = width(&mut asked);
    *left.borrow_mut() = 1;
    asked.settle();
    assert!(width(&mut asked) < two, "it says the label of now");
    asked.press("tab");
    assert_eq!(asked.at(), "confirm");

    *left.borrow_mut() = 0;
    asked.settle();
    asked.press("enter");
    asked.click("confirm-run");
    assert_eq!((asked.started(), asked.busy()), (0, false));
    asked.click("confirm-says");
    asked.press("tab");
    asked.press("tab");
    assert_ne!(asked.at(), "confirm", "Tab passes over it");
    asked.press("escape");
    assert!(!asked.is_open(), "it can be left");
}

/// A dialog whose every press comes to `came`.
fn coming_to(app: &mut TestAppContext, came: impl Fn() -> Confirmed + 'static) -> Asked<'_> {
    ask_as(app, |mut dialog, _| {
        dialog.run = Box::new(move |_, _| came());
        dialog
    })
}

#[gpui::test]
fn it_stays_as_it_is_when_nothing_was_begun(app: &mut TestAppContext) {
    let mut asked = coming_to(app, || Confirmed::NotStarted);
    asked.click("confirm-run");
    assert!(asked.is_open());
    assert_eq!((asked.busy(), asked.error()), (false, None));
}

#[gpui::test]
fn what_is_over_already_is_not_said_to_be_being_done(app: &mut TestAppContext) {
    let failure = Rc::new(RefCell::new(Err(said("つながっていません。"))));
    let came = failure.clone();
    let asked = coming_to(app, move || Confirmed::Started(Task::ready(came.borrow().clone())));
    let confirm = |asked: &mut Asked| {
        let dialog = asked.dialog.clone();
        asked.cx.update(|window, cx| {
            dialog.update(cx, |dialog, cx| {
                dialog.confirm(window, cx);
                assert!(!dialog.busy(cx));
            })
        });
    };
    let mut asked = asked;
    confirm(&mut asked);
    assert_eq!(asked.error().as_deref(), Some("つながっていません。"));
    *failure.borrow_mut() = Ok(());
    confirm(&mut asked);
    asked.settle();
    assert!(!asked.is_open());
}

#[gpui::test]
fn a_failure_its_body_tells_is_not_said_over_its_buttons(app: &mut TestAppContext) {
    let mut asked = ask(app);
    asked.click("confirm-run");
    asked.answer(Err(Failure::InBody));
    assert!(asked.is_open() && !asked.busy());
    assert_eq!(asked.error(), None);
    assert!(asked.cx.debug_bounds("confirm-error").is_none());
}

#[gpui::test]
fn asked_again_it_opens_saying_why_it_was_not_done(app: &mut TestAppContext) {
    let mut asked = ask_as(app, |dialog, _| dialog.failed(said("変更があります。")));
    assert_eq!(asked.error().as_deref(), Some("変更があります。"));
    asked.click("confirm-run");
    assert_eq!((asked.started(), asked.busy(), asked.error()), (1, true, None));
}

#[gpui::test]
fn a_press_that_began_before_it_could_be_confirmed_is_no_answer(app: &mut TestAppContext) {
    let shut = Duration::from_secs(3);
    // It has been open for a second as it is asked for ([`Asked::settle`]).
    let mut asked = ask_as(app, |dialog, cx| {
        dialog.shut_until(cx.background_executor().now() + shut)
    });
    let at = asked.cx.debug_bounds("confirm-run").expect("drawn").center();
    asked.cx.simulate_click(at, Modifiers::none());
    asked.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    asked.cx.executor().advance_clock(shut);
    asked.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    assert_eq!(asked.started(), 0);
    asked.click("confirm-run");
    assert_eq!(asked.started(), 1);
}

#[gpui::test]
fn no_key_confirms_it_while_it_is_shut_and_it_can_be_left(app: &mut TestAppContext) {
    let mut asked = ask_as(app, |dialog, cx| {
        dialog.shut_until(cx.background_executor().now() + Duration::from_secs(60))
    });
    asked.press("tab");
    asked.press("enter");
    assert_eq!((asked.at(), asked.started()), ("confirm", 0));
    asked.press("escape");
    assert!(!asked.is_open());
}

#[gpui::test]
fn it_is_as_wide_as_its_frame(app: &mut TestAppContext) {
    let asked = ask_as(app, |dialog, _| dialog.frame("several", px(512.)));
    let panel = asked.cx.debug_bounds("modal-panel").expect("the panel");
    assert_eq!(panel.size.width, px(512.));
}

#[gpui::test]
fn what_it_waits_for_goes_with_it(app: &mut TestAppContext) {
    let mut asked = ask(app);
    asked.click("confirm-run");
    let answer = asked.started.borrow_mut().pop().expect("it was started");
    let Asked { host, dialog, cx, .. } = asked;
    let waited = Rc::downgrade(&answer.0);
    drop(answer);
    assert!(waited.upgrade().is_some());
    drop(dialog);
    cx.update(|_, cx| host.update(cx, |host, cx| host.close_though_busy(cx)));
    cx.run_until_parked();
    assert!(waited.upgrade().is_none(), "nothing waits for it any more");
}

// The screen starts it itself, where it had to ask something first: it is begun once whoever starts it, and not where
// its button would not.
#[gpui::test]
fn confirmed_from_outside_it_is_begun_once_and_only_where_its_button_would(app: &mut TestAppContext) {
    let ready = Rc::new(std::cell::Cell::new(false));
    let can = ready.clone();
    let mut asked = ask_as(app, |dialog, cx| {
        let text = ConfirmText {
            title: "セッションを削除しますか？".into(),
            confirm: "削除する".into(),
            working: "削除しています…".into(),
        };
        dialog
            .now(move |_| ConfirmNow {
                text: text.clone(),
                ready: can.get(),
            })
            .shut_until(cx.background_executor().now() + Duration::from_secs(10))
    });
    let confirm = |asked: &mut Asked| {
        let dialog = asked.dialog.clone();
        (asked.cx).update(|window, cx| dialog.update(cx, |dialog, cx| dialog.confirm(window, cx)));
    };
    confirm(&mut asked);
    ready.set(true);
    confirm(&mut asked);
    assert_eq!(asked.started(), 0, "it is shut");
    asked.cx.executor().advance_clock(Duration::from_secs(10));
    ready.set(false);
    confirm(&mut asked);
    assert_eq!(asked.started(), 0, "there is nothing to do");
    ready.set(true);
    confirm(&mut asked);
    confirm(&mut asked);
    asked.click("confirm-run");
    assert_eq!((asked.started(), asked.busy()), (1, true));
    asked.answer(Ok(()));
    assert!(!asked.is_open());
}
