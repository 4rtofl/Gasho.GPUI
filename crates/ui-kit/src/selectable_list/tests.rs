// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use gpui::{
    Bounds, Context, EntityInputHandler as _, KeyDownEvent, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent,
    Subscription, TestAppContext, VisualTestContext, point, size,
};

use super::super::anim::set_motion_reduced;
use super::super::input::InputEvent;
use super::super::theme::BACKGROUND;
use super::*;

const ROW: Pixels = px(30.);

/// A screen with a field and a button over a list, whose rows it narrows and picks from as an app's does. A heading is
/// over the first row and over the row 3.
struct Screen {
    focus: FocusHandle,
    field: Entity<TextInput>,
    button: FocusHandle,
    list: SelectableListHandle,
    rows: usize,
    highlighted: Option<usize>,
    /// Whether Enter picks the row highlighted, or is left to the field.
    picks: bool,
    picked: Vec<usize>,
    closed: bool,
    submitted: usize,
    /// The keys that came to the screen, past the list and the field.
    keys: Vec<String>,
    _submits: Subscription,
}

impl Screen {
    fn list_key(&mut self, key: ListKey, _: &mut Window, cx: &mut Context<Self>) -> bool {
        cx.notify();
        let last = self.rows - 1;
        match key {
            ListKey::Up => self.highlighted = Some(self.highlighted.unwrap_or(0).checked_sub(1).unwrap_or(last)),
            ListKey::Down => self.highlighted = Some(self.highlighted.map_or(0, |at| (at + 1) % self.rows)),
            ListKey::Enter | ListKey::Tab => match self.highlighted.filter(|_| self.picks) {
                Some(at) => self.picked.push(at),
                None => return false,
            },
            ListKey::Escape => self.closed = true,
        }
        true
    }
}

impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = |name: String| div().debug_selector(move || name).h(ROW);
        let mut list = SelectableListView::new("list", &self.list, self.highlighted)
            .on_point(cx.processor(|this, row, _, cx| {
                this.highlighted = Some(row);
                cx.notify();
            }))
            .on_pick(cx.processor(|this, row, _, _| this.picked.push(row)));
        for row in 0..self.rows {
            if row == 0 || row == 3 {
                list = list.plain(line(format!("heading-{row}")));
            }
            list = list.row(line(format!("row-{row}")));
        }
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .child(div().flex_none().h(px(40.)).child(self.field.clone()))
            .child(div().flex_none().h(px(20.)).track_focus(&self.button))
            .child(div().h(px(150.)).flex().flex_col().child(list));
        let body = self.list.keys(body, cx.processor(Self::list_key));
        div()
            .size_full()
            .bg(BACKGROUND())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, _| this.keys.push(event.keystroke.key.clone())))
            .child(body)
    }
}

/// A window with a [`Screen`] of 10 rows, the focus in its field.
fn opened(app: &mut TestAppContext) -> (Entity<Screen>, &mut VisualTestContext) {
    let (screen, cx) = app.add_window_view(|window, cx| {
        let field = cx.new(|cx| TextInput::new(false, "", "", cx));
        Screen {
            focus: cx.focus_handle(),
            button: cx.focus_handle(),
            list: SelectableListHandle::of_field(&field),
            rows: 10,
            highlighted: Some(0),
            picks: true,
            picked: Vec::new(),
            closed: false,
            submitted: 0,
            keys: Vec::new(),
            _submits: cx.subscribe_in(&field, window, |this: &mut Screen, _, event, _, _| {
                if matches!(event, InputEvent::Submit) {
                    this.submitted += 1;
                }
            }),
            field,
        }
    });
    cx.simulate_resize(size(px(400.), px(600.)));
    cx.update(|window, cx| {
        window.activate_window();
        let field = screen.read(cx).field.focus_handle(cx);
        window.focus(&field, cx);
    });
    settle(cx);
    (screen, cx)
}

/// Until the highlight has come to its row and is drawn there.
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.update(|window, _| window.refresh());
    }
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    settle(cx);
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

fn highlighted(screen: &Entity<Screen>, cx: &VisualTestContext) -> Option<usize> {
    screen.read_with(cx, |screen, _| screen.highlighted)
}

/// Whether the row `name` is whole in what is seen of the list.
fn in_view(cx: &mut VisualTestContext, name: &'static str) -> bool {
    let (list, row) = (bounds(cx, "list"), bounds(cx, name));
    row.top() >= list.top() && row.bottom() <= list.bottom()
}

fn field_focused(screen: &Entity<Screen>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| screen.read(cx).field.focus_handle(cx).is_focused(window))
}

fn move_to(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_mouse_move(at, None::<MouseButton>, Modifiers::none());
    settle(cx);
}

/// The wheel over the list, `by` px (up: under 0).
fn wheel(cx: &mut VisualTestContext, by: f32) {
    let position = bounds(cx, "list").center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
    settle(cx);
}

#[gpui::test]
fn the_arrows_bring_the_row_they_highlight_into_view(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    assert!(!in_view(cx, "row-9"), "the rows are longer than the list");
    press(cx, "up");
    assert_eq!(highlighted(&screen, cx), Some(9));
    assert!(in_view(cx, "row-9"));
    assert!(!in_view(cx, "row-0"));
    press(cx, "down");
    assert_eq!(highlighted(&screen, cx), Some(0));
    assert!(in_view(cx, "row-0"));
    press(cx, "down down down down down");
    assert!(in_view(cx, "row-5"));
    // A row in view scrolls nothing.
    let before = bounds(cx, "row-5");
    press(cx, "up");
    assert_eq!(bounds(cx, "row-5"), before);
}

#[gpui::test]
fn the_one_highlight_is_on_the_row_highlighted_past_the_headings(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    for (row, name) in [(0, "row-0"), (3, "row-3"), (9, "row-9")] {
        screen.update(cx, |screen, cx| {
            screen.highlighted = Some(row);
            cx.notify();
        });
        settle(cx);
        let (highlight, row) = (bounds(cx, "spotlight-search-highlight"), bounds(cx, name));
        assert!(
            (highlight.top() - row.top()).abs() < px(0.5),
            "{highlight:?} on {row:?}"
        );
        assert_eq!(highlight.size.height, ROW);
        assert_eq!(highlight.size.width, row.size.width, "a row is as wide as the list");
    }
}

#[gpui::test]
fn no_row_is_highlighted_until_one_is_chosen(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    screen.update(cx, |screen, cx| {
        screen.highlighted = None;
        cx.notify();
    });
    settle(cx);
    assert_eq!(cx.debug_bounds("spotlight-search-highlight"), None);
    press(cx, "down");
    assert!(cx.debug_bounds("spotlight-search-highlight").is_some());
}

#[gpui::test]
fn the_highlight_glides_and_is_there_at_once_with_less_motion(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    let go = |to: usize, cx: &mut VisualTestContext| {
        screen.update(cx, |screen, cx| {
            screen.highlighted = Some(to);
            cx.notify();
        });
        cx.run_until_parked();
        bounds(cx, "spotlight-search-highlight").top()
    };
    let row = bounds(cx, "row-2").top();
    assert!(go(2, cx) < row, "it is still on its way");
    settle(cx);
    cx.update(|_, cx| set_motion_reduced(cx, true));
    let row = bounds(cx, "row-0").top();
    assert_eq!(go(0, cx), row);
}

#[gpui::test]
fn the_pointer_highlights_the_row_it_moves_over_and_scrolls_nothing(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    // The last row seen is cut by the list's edge.
    wheel(cx, -20.);
    let list = bounds(cx, "list");
    let cut = bounds(cx, "row-3");
    assert!(
        cut.top() < list.bottom() && cut.bottom() > list.bottom(),
        "{cut:?} in {list:?}"
    );
    let on_it = point(cut.center().x, cut.top() + px(2.));
    cx.simulate_mouse_move(on_it, None::<MouseButton>, Modifiers::none());
    settle(cx);
    assert_eq!(highlighted(&screen, cx), Some(3));
    assert_eq!(bounds(cx, "row-3"), cut);

    // Over a heading it leaves the highlight.
    move_to(cx, "heading-0");
    assert_eq!(highlighted(&screen, cx), Some(3));
}

#[gpui::test]
fn a_press_picks_a_row_and_leaves_the_focus_in_the_field(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    let row = bounds(cx, "row-1").center();
    cx.simulate_click(row, Modifiers::none());
    settle(cx);
    assert_eq!(screen.read_with(cx, |screen, _| screen.picked.clone()), [1]);
    assert!(field_focused(&screen, cx));

    let heading = bounds(cx, "heading-0").center();
    cx.simulate_click(heading, Modifiers::none());
    settle(cx);
    assert_eq!(
        screen.read_with(cx, |screen, _| screen.picked.clone()),
        [1],
        "a heading is no row"
    );
    assert!(field_focused(&screen, cx));
}

#[gpui::test]
fn enter_and_tab_pick_and_escape_closes_before_the_field_and_the_screen(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    press(cx, "down enter down tab escape");
    screen.read_with(cx, |screen, _| {
        assert_eq!(screen.picked, [1, 2]);
        assert!(screen.closed);
        assert_eq!(screen.submitted, 0);
        assert!(screen.keys.is_empty(), "{:?}", screen.keys);
    });
}

#[gpui::test]
fn a_key_the_list_has_no_use_for_goes_on_to_the_field(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    screen.update(cx, |screen, _| screen.picks = false);
    press(cx, "enter");
    screen.read_with(cx, |screen, _| {
        assert!(screen.picked.is_empty());
        assert_eq!(screen.submitted, 1, "Enter sends what is written");
    });
}

#[gpui::test]
fn the_ime_keeps_the_keys_while_it_converts(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    let field = screen.read_with(cx, |screen, _| screen.field.clone());
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "にほん", None, window, cx)
        });
    });
    press(cx, "down enter tab escape");
    screen.read_with(cx, |screen, _| {
        assert_eq!(screen.highlighted, Some(0));
        assert!(screen.picked.is_empty() && !screen.closed);
    });

    cx.update(|window, cx| {
        field.update(cx, |field, cx| field.replace_text_in_range(None, "日本", window, cx));
    });
    press(cx, "down enter");
    screen.read_with(cx, |screen, _| {
        assert_eq!(screen.picked, [1], "converted, the keys are the list's")
    });
}

#[gpui::test]
fn keys_with_a_modifier_and_those_of_another_control_are_not_the_list_s(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    press(cx, "shift-down alt-up ctrl-enter shift-tab");
    let untouched = |screen: &Screen| screen.highlighted == Some(0) && screen.picked.is_empty() && !screen.closed;
    assert!(screen.read_with(cx, |screen, _| untouched(screen)));

    cx.update(|window, cx| {
        let button = screen.read(cx).button.clone();
        window.focus(&button, cx);
    });
    screen.update(cx, |screen, _| screen.keys.clear());
    press(cx, "down enter escape");
    screen.read_with(cx, |screen, _| {
        assert!(untouched(screen));
        assert_eq!(screen.keys, ["down", "enter", "escape"]);
    });
}

#[gpui::test]
fn a_list_with_no_field_takes_the_keys_with_its_own_focus(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    screen.update(cx, |screen, cx| {
        screen.list = SelectableListHandle::focusable(cx);
        cx.notify();
    });
    settle(cx);
    let highlighted_by_down = |cx: &mut VisualTestContext| {
        press(cx, "down");
        highlighted(&screen, cx)
    };
    assert_eq!(highlighted_by_down(cx), Some(0), "the field has the focus");
    cx.update(|window, cx| {
        let list = screen.read(cx).list.focus_handle(cx);
        window.focus(&list, cx);
    });
    assert_eq!(highlighted_by_down(cx), Some(1));
    // Pressed, it takes the focus back.
    cx.update(|window, cx| {
        let button = screen.read(cx).button.clone();
        window.focus(&button, cx);
    });
    let heading = bounds(cx, "heading-0").center();
    cx.simulate_click(heading, Modifiers::none());
    assert_eq!(highlighted_by_down(cx), Some(2));
}

#[gpui::test]
fn a_new_query_shows_the_list_from_its_top(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    press(cx, "up");
    assert!(!in_view(cx, "heading-0"));
    screen.update(cx, |screen, cx| {
        screen.highlighted = None;
        screen.list.scroll_to_top();
        cx.notify();
    });
    settle(cx);
    assert!(in_view(cx, "heading-0"));
}

#[gpui::test]
fn the_wheel_scrolls_it_and_a_new_drawing_leaves_it_there(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    // The keys' scroll is done with once it is drawn.
    press(cx, "down");
    wheel(cx, -1000.);
    assert!(in_view(cx, "row-9"));
    screen.update(cx, |_, cx| cx.notify());
    settle(cx);
    assert!(in_view(cx, "row-9"), "though the row highlighted is out of view");
}

#[gpui::test]
fn it_is_as_high_as_its_rows_up_to_the_room_it_is_in(app: &mut TestAppContext) {
    let (screen, cx) = opened(app);
    assert_eq!(bounds(cx, "list").size.height, px(150.));
    screen.update(cx, |screen, cx| {
        screen.rows = 2;
        cx.notify();
    });
    settle(cx);
    // Two rows and a heading, and the room around them.
    assert_eq!(bounds(cx, "list").size.height, ROW * 3. + px(12.));
}
