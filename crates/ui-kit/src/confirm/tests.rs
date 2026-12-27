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
    result: Option<Result<(), SharedString>>,
    waker: Option<Waker>,
}

impl Answer {
    async fn answered(self) -> Result<(), SharedString> {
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

    fn answer(self, result: Result<(), SharedString>) {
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
            cx.spawn(async move |_| answer.answered().await)
        };
        AsyncConfirmDialog::new(text, run, cx)
            .danger()
            .body(move |_, _| {
                div()
                    .child("一覧から外します。".repeat(20))
                    .child(drawn.drawn(div().id("checkbox").size(px(16.)).track_focus(&drawn.focus)))
                    .into_any_element()
            })
            .controls([checkbox.clone()])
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

    fn answer(&mut self, result: Result<(), SharedString>) {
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
        self.dialog.read_with(self.cx, |dialog, _| dialog.busy())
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
    asked.answer(Err("つながっていません。".into()));
    assert!(asked.is_open());
    assert_eq!(asked.error().as_deref(), Some("つながっていません。"));
    assert!(asked.cx.debug_bounds("confirm-error").is_some(), "it is drawn");
    assert_eq!(asked.at(), "confirm", "the focus is where it was");

    asked.press("enter");
    assert_eq!((asked.started(), asked.busy(), asked.error()), (1, true, None));
    asked.answer(Err("まだつながっていません。".into()));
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
