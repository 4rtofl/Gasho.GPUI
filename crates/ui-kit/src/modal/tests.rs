// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use gpui::{EntityInputHandler as _, Modifiers, TestAppContext, VisualTestContext, point, size};

use super::super::theme::BACKGROUND;
use super::*;

/// A dialog with a field, a control that cannot be used and two that can, `tall` high.
struct Form {
    field: Entity<TextInput>,
    controls: [Stop; 3],
    busy: bool,
    named: Option<SharedString>,
    tall: f32,
    /// It has something of its own open.
    inner: bool,
    /// The focus of a field that is not the crate's, last of its stops, and whether its IME converts.
    other: Option<(FocusHandle, bool)>,
}

impl EventEmitter<DismissEvent> for Form {}

impl Form {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            field: cx.new(|cx| TextInput::new(false, "", "", cx)),
            controls: std::array::from_fn(|_| Stop::new(cx)),
            busy: false,
            named: None,
            tall: 100.,
            inner: false,
            other: None,
        }
    }
}

impl Modal for Form {
    fn stops(&self, _: &App) -> Vec<ModalStop> {
        let [disabled, first, last] = &self.controls;
        let mut stops = vec![
            ModalStop::field(&self.field),
            ModalStop::control(disabled).usable_if(false),
            ModalStop::control(first),
            ModalStop::control_at(&last.focus, last.scroll()),
        ];
        let other = self.other.clone();
        stops.extend(other.map(|(focus, composing)| ModalStop::other_field(focus, composing)));
        stops
    }

    fn opens_on(&self, cx: &App) -> FocusHandle {
        self.field.focus_handle(cx)
    }

    fn busy(&self, _: &App) -> bool {
        self.busy
    }

    fn close_inner(&mut self, _: &mut Context<Self>) -> bool {
        std::mem::take(&mut self.inner)
    }

    fn named(&self) -> Option<SharedString> {
        self.named.clone()
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [disabled, first, last] = &self.controls;
        let control = |id: &'static str, stop: &Stop| {
            stop.drawn(div().id(id).debug_selector(move || id.into()).h(px(20.)))
                .track_focus(&stop.focus)
        };
        div()
            .flex()
            .flex_col()
            .child(self.field.clone())
            .child(control("disabled", disabled))
            .child(control("first", first))
            .child(div().flex_none().h(px(self.tall)))
            .child(control("last", last))
            .children((self.other.as_ref()).map(|(focus, _)| div().size(px(20.)).track_focus(focus)))
    }
}

/// A screen with a button that may go, and the keys that come to it.
struct Screen {
    focus: FocusHandle,
    button: FocusHandle,
    button_shown: bool,
    keys: Vec<String>,
    host: Entity<ModalHost>,
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        focus_ring::watch_input(div())
            .track_focus(&self.focus)
            .size_full()
            .bg(BACKGROUND())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, _| this.keys.push(event.keystroke.key.clone())))
            .when(self.button_shown, |b| {
                b.child(div().size(px(20.)).track_focus(&self.button))
            })
            .child(self.host.clone())
    }
}

/// A window with a [`Form`] opened from the screen's button.
fn opened(app: &mut TestAppContext) -> (Entity<Screen>, Entity<Form>, &mut VisualTestContext) {
    let (screen, cx) = app.add_window_view(|_, cx| {
        let focus = cx.focus_handle();
        Screen {
            button: cx.focus_handle(),
            button_shown: true,
            keys: Vec::new(),
            host: cx.new(|cx| ModalHost::new(focus.clone(), cx)),
            focus,
        }
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| {
        window.activate_window();
        let button = screen.read(cx).button.clone();
        window.focus(&button, cx);
    });
    cx.run_until_parked();
    let form = open(&screen, cx);
    (screen, form, cx)
}

fn open(screen: &Entity<Screen>, cx: &mut VisualTestContext) -> Entity<Form> {
    let host = screen.read_with(cx, |screen, _| screen.host.clone());
    let form = cx.new(Form::new);
    cx.update(|window, cx| host.update(cx, |host, cx| host.open(form.clone(), window, cx)));
    settle(cx);
    form
}

/// Until the dialog has come in and is drawn where it stays.
fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn is_open(screen: &Entity<Screen>, cx: &VisualTestContext) -> bool {
    screen.read_with(cx, |screen, cx| screen.host.read(cx).is_open())
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

/// What has the focus of `form`: 0 its field, 1 to 3 its controls.
fn at(form: &Entity<Form>, cx: &mut VisualTestContext) -> Option<usize> {
    let focused = focused(cx)?;
    form.read_with(cx, |form, cx| {
        let field = form.field.focus_handle(cx);
        std::iter::once(&field)
            .chain(form.controls.iter().map(|stop| &stop.focus))
            .position(|focus| *focus == focused)
    })
}

#[gpui::test]
fn tab_goes_round_the_dialog_past_what_cannot_be_used_and_never_out_of_it(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    assert_eq!(at(&form, cx), Some(0), "it opens on what it says");
    for next in [2, 3, 0] {
        cx.simulate_keystrokes("tab");
        assert_eq!(at(&form, cx), Some(next));
    }
    for next in [3, 2, 0] {
        cx.simulate_keystrokes("shift-tab");
        assert_eq!(at(&form, cx), Some(next));
    }
    assert!(
        screen.read_with(cx, |screen, _| screen.keys.is_empty()),
        "none comes to the screen"
    );
}

#[gpui::test]
fn tab_brings_what_it_comes_to_into_view(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    form.update(cx, |form, cx| {
        form.tall = 2000.;
        cx.notify();
    });
    settle(cx);
    let panel = cx.debug_bounds("modal-panel").expect("the panel");
    assert!(panel.bottom() <= px(600. - 16.), "it stays in the window: {panel:?}");
    assert!(cx.debug_bounds("last").expect("the last").top() > panel.bottom());
    let scrolled = |cx: &VisualTestContext| {
        screen.read_with(cx, |screen, cx| {
            screen.host.read(cx).scroll().expect("it is open").offset().y
        })
    };
    assert_eq!(scrolled(cx), px(0.));
    cx.simulate_keystrokes("shift-tab");
    settle(cx);
    assert_eq!(at(&form, cx), Some(3));
    assert!(scrolled(cx) < px(0.), "the screen can tell");
    let last = cx.debug_bounds("last").expect("the last");
    assert!(last.bottom() <= panel.bottom(), "{last:?} in {panel:?}");
}

#[gpui::test]
fn escape_closes_it_and_the_focus_goes_back_to_its_opener(app: &mut TestAppContext) {
    let (screen, _, cx) = opened(app);
    cx.simulate_keystrokes("tab escape");
    cx.run_until_parked();
    assert!(!is_open(&screen, cx));
    let button = screen.read_with(cx, |screen, _| screen.button.clone());
    assert_eq!(focused(cx), Some(button));
    assert!(
        screen.read_with(cx, |screen, _| screen.keys.is_empty()),
        "the screen does nothing for that Esc"
    );
    cx.simulate_keystrokes("escape");
    assert_eq!(
        screen.read_with(cx, |screen, _| screen.keys.clone()),
        ["escape"],
        "the next is the screen's"
    );
}

#[gpui::test]
fn the_ime_keeps_escape_and_tab_while_it_converts(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    let field = form.read_with(cx, |form, _| form.field.clone());
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "にほん", None, window, cx)
        });
    });
    cx.simulate_keystrokes("escape");
    assert!(is_open(&screen, cx), "Esc is the IME's");
    let host = screen.read_with(cx, |screen, _| screen.host.clone());
    let composing = |cx: &mut VisualTestContext| cx.update(|window, cx| host.read(cx).composing(window, cx));
    assert!(composing(cx), "the screen can tell");
    cx.simulate_keystrokes("tab");
    assert_eq!(at(&form, cx), Some(0), "and Tab");
    cx.simulate_keystrokes("enter");
    assert!(is_open(&screen, cx), "and Enter");

    cx.update(|window, cx| {
        field.update(cx, |field, cx| field.replace_text_in_range(None, "日本", window, cx));
    });
    assert!(!composing(cx));
    cx.simulate_keystrokes("tab");
    assert_eq!(at(&form, cx), Some(2), "converted, Tab goes on");
    cx.simulate_keystrokes("escape");
    assert!(!is_open(&screen, cx));
}

#[gpui::test]
fn a_press_beside_it_closes_it_and_one_in_it_does_not(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    let panel = cx.debug_bounds("modal-panel").expect("the panel");
    cx.simulate_click(panel.origin + point(px(4.), px(4.)), Modifiers::none());
    assert!(is_open(&screen, cx));
    assert_eq!(at(&form, cx), Some(0), "the focus stays where it was");
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    cx.run_until_parked();
    assert!(!is_open(&screen, cx));
}

#[gpui::test]
fn tab_pressed_outside_comes_into_it_and_moves_nothing_in_it(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    let (outside, host) = screen.read_with(cx, |screen, _| (screen.button.clone(), screen.host.clone()));
    let told = |back: bool, cx: &mut VisualTestContext| {
        cx.update(|window, cx| host.update(cx, |host, cx| host.tab_from_outside(back, window, cx)));
        at(&form, cx)
    };
    for (back, comes_to) in [(false, 0), (true, 3)] {
        cx.update(|window, cx| window.focus(&outside, cx));
        assert_eq!(told(back, cx), Some(comes_to));
        assert_eq!(told(back, cx), Some(comes_to), "it is in it now");
    }
}

#[gpui::test]
fn what_is_open_in_it_closes_before_it(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    let opens = |cx: &mut VisualTestContext| form.update(cx, |form, _| form.inner = true);
    opens(cx);
    cx.simulate_keystrokes("escape");
    assert!(is_open(&screen, cx), "Esc closed what is in it");
    opens(cx);
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    cx.run_until_parked();
    assert!(is_open(&screen, cx), "so did a press beside it");
    assert!(screen.read_with(cx, |screen, _| screen.keys.is_empty()));

    opens(cx);
    form.update(cx, |_, cx| cx.emit(DismissEvent));
    cx.run_until_parked();
    assert!(!is_open(&screen, cx), "its own cancel closes it");
}

#[gpui::test]
fn a_field_that_is_not_the_crate_s_is_a_stop_whose_ime_keeps_escape_and_tab(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    let other = cx.update(|_, cx| cx.focus_handle());
    let converts = |composing: bool, cx: &mut VisualTestContext| {
        form.update(cx, |form, cx| {
            form.other = Some((other.clone(), composing));
            cx.notify();
        });
        settle(cx);
    };
    converts(true, cx);
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(focused(cx), Some(other.clone()));
    cx.simulate_keystrokes("tab escape");
    assert_eq!(focused(cx), Some(other.clone()));
    assert!(is_open(&screen, cx));
    converts(false, cx);
    cx.simulate_keystrokes("tab");
    assert_eq!(at(&form, cx), Some(0));
    cx.simulate_keystrokes("shift-tab escape");
    assert!(!is_open(&screen, cx));
}

#[gpui::test]
fn it_stays_open_while_it_waits_for_an_answer(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    form.update(cx, |form, _| form.busy = true);
    cx.simulate_keystrokes("escape");
    cx.simulate_click(point(px(5.), px(5.)), Modifiers::none());
    cx.run_until_parked();
    assert!(is_open(&screen, cx));
    assert!(screen.read_with(cx, |screen, _| screen.keys.is_empty()));

    form.update(cx, |form, cx| {
        form.busy = false;
        cx.emit(DismissEvent);
    });
    cx.run_until_parked();
    assert!(!is_open(&screen, cx), "it closes as it asks to");
}

#[gpui::test]
fn the_focus_goes_to_the_screen_where_the_opener_has_gone(app: &mut TestAppContext) {
    let (screen, _, cx) = opened(app);
    screen.update(cx, |screen, cx| {
        screen.button_shown = false;
        cx.notify();
    });
    settle(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let focus = screen.read_with(cx, |screen, _| screen.focus.clone());
    assert_eq!(focused(cx), Some(focus));
}

#[gpui::test]
fn one_opened_over_another_gives_the_focus_back_to_the_first_opener(app: &mut TestAppContext) {
    let (screen, first, cx) = opened(app);
    let second = open(&screen, cx);
    assert_eq!(at(&second, cx), Some(0));
    first.update(cx, |_, cx| cx.emit(DismissEvent));
    cx.run_until_parked();
    assert!(is_open(&screen, cx), "the first no longer closes anything");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let button = screen.read_with(cx, |screen, _| screen.button.clone());
    assert_eq!(focused(cx), Some(button));
}

#[gpui::test]
fn one_opened_from_a_menu_gives_the_focus_back_to_what_opened_the_menu(app: &mut TestAppContext) {
    let (screen, _, cx) = opened(app);
    cx.simulate_keystrokes("escape");
    let (host, button) = screen.read_with(cx, |screen, _| (screen.host.clone(), screen.button.clone()));
    let form = cx.new(Form::new);
    cx.update(|window, cx| {
        // The menu's row, which goes as the dialog opens.
        let row = cx.focus_handle();
        window.focus(&row, cx);
        host.update(cx, |host, cx| host.open_from(form, Some(button.clone()), window, cx));
    });
    settle(cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(focused(cx), Some(button));
}

#[gpui::test]
fn the_keys_still_come_to_it_once_what_had_the_focus_in_it_lets_it_go(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    cx.update(|window, cx| window.blur(cx));
    settle(cx);
    cx.simulate_keystrokes("tab");
    assert_eq!(at(&form, cx), Some(0), "Tab comes to its first");
    cx.update(|window, cx| window.blur(cx));
    settle(cx);
    cx.simulate_keystrokes("escape");
    assert!(!is_open(&screen, cx));
}

#[gpui::test]
fn keys_it_has_no_use_for_go_on_to_the_screen(app: &mut TestAppContext) {
    let (screen, _, cx) = opened(app);
    cx.simulate_keystrokes("tab ctrl-k");
    assert_eq!(screen.read_with(cx, |screen, _| screen.keys.clone()), ["k"]);
}

#[gpui::test]
fn it_is_closed_though_it_waits_with_the_focus_left_to_the_caller(app: &mut TestAppContext) {
    let (screen, form, cx) = opened(app);
    form.update(cx, |form, _| form.busy = true);
    let (host, button) = screen.read_with(cx, |screen, _| (screen.host.clone(), screen.button.clone()));
    let had = focused(cx);
    let opener = host.update(cx, |host, cx| host.close_though_busy(cx));
    assert_eq!(opener, Some(button));
    assert_eq!(focused(cx), had, "it gives the focus to nothing");
    assert!(!is_open(&screen, cx));
    assert_eq!(host.update(cx, |host, cx| host.close_though_busy(cx)), None);
}

#[gpui::test]
fn it_tells_whether_it_has_the_focus(app: &mut TestAppContext) {
    let (screen, _, cx) = opened(app);
    let (host, focus) = screen.read_with(cx, |screen, _| (screen.host.clone(), screen.focus.clone()));
    let has = |cx: &mut VisualTestContext| cx.update(|window, cx| host.read(cx).has_focus(window, cx));
    assert!(has(cx), "in its field");
    cx.simulate_keystrokes("tab");
    assert!(has(cx), "on its control");
    cx.update(|window, cx| window.blur(cx));
    settle(cx);
    assert!(has(cx), "as a whole");
    cx.update(|window, cx| window.focus(&focus, cx));
    assert!(!has(cx), "on the screen");
}

/// How much of its darkness the window under the dialog has.
fn dimmed(cx: &mut VisualTestContext) -> f32 {
    let quads = cx.update(|window, _| window.painted_quads());
    let dark = quads.iter().filter_map(|quad| quad.background.as_solid());
    dark.filter(|color| color.l == 0. && color.a < 0.9)
        .map(|color| color.a)
        .fold(0., f32::max)
}

#[gpui::test]
fn one_opened_over_another_comes_in_unless_it_is_named_the_same(app: &mut TestAppContext) {
    let (screen, _, cx) = opened(app);
    let full = dimmed(cx);
    assert!(full > 0.);
    let host = screen.read_with(cx, |screen, _| screen.host.clone());
    let open_named = |name: Option<&'static str>, cx: &mut VisualTestContext| {
        let form = cx.new(|cx| Form {
            named: name.map(Into::into),
            ..Form::new(cx)
        });
        cx.update(|window, cx| host.update(cx, |host, cx| host.open(form, window, cx)));
        cx.run_until_parked();
    };
    for (name, comes_in) in [
        (Some("a"), true),
        (Some("a"), false),
        (Some("b"), true),
        (None, true),
        (None, true),
    ] {
        open_named(name, cx);
        assert_eq!(dimmed(cx) < full, comes_in, "{name:?}");
        settle(cx);
        assert_eq!(dimmed(cx), full);
    }
}
