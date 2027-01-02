// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A field to pick one of a few options, as a browser's `<select>` is: it shows the option picked, and opens the list of
//! them under it when pressed, or with Enter, Space or Alt+↓. Closed, ↑/↓ pick the option before or after the one picked,
//! and Home and End the first and the last; open, they move the highlight, which the list scrolls to, Enter or Space
//! picks it, and Esc or a press outside closes the list, as do the keys going elsewhere and the field scrolled out of
//! view. An option that is not enabled is shown but not picked. gasho-web's settings draw it as `FIELD`
//! (`views/settings.tsx`); the list is drawn here, where a browser has the OS draw it. Where it does not fit under the
//! field, it is moved up into the window, over the field.

use crate::ui::theme::{HIGHLIGHT, has_selected_bg, input_focus_border, row_hover_bg, selected_bg, selected_fg};
use crate::ui::touch::ScrollsDown as _;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Entity, FocusHandle, KeyDownEvent, MouseButton, ScrollHandle, SharedString, Window, canvas,
    deferred, div, prelude::*, px,
};

use super::dialogs::MENU_PRIORITY;
use super::icons::icon;
use super::theme::{BACKGROUND, FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_MD, TwShadow, TwText, border, border_hover};
use super::{ScrollFocus, touch};

/// What is done with the option picked, by its index.
pub(super) type OnPick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// What is drawn before the name of an option, in the field and in the list.
type Mark = Rc<dyn Fn() -> AnyElement>;

/// An option of a [`Select`]: its name, and whether it can be picked.
pub(super) struct SelectOption {
    pub(super) label: SharedString,
    pub(super) enabled: bool,
    mark: Option<Mark>,
}

impl SelectOption {
    pub(super) fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            enabled: true,
            mark: None,
        }
    }

    /// With `mark` before its name.
    pub(super) fn marked(mut self, mark: impl Fn() -> AnyElement + 'static) -> Self {
        self.mark = Some(Rc::new(mark));
        self
    }

    /// Shown, but not picked (`<option disabled>`).
    pub(super) fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

/// The field: `selected` of `options` shown in it, the keys coming to it by `focus`, and `pick` picking another (none
/// while it cannot be changed, `disabled:opacity-60`).
#[derive(IntoElement)]
pub(super) struct Select {
    /// Its element's id, and what its parts are found by in a test (`{id}-field`, `{id}-list`, `{id}-option-{i}`).
    id: SharedString,
    focus: FocusHandle,
    options: Vec<SelectOption>,
    selected: Option<usize>,
    pick: Option<OnPick>,
    /// Drawn 28 high in the small text, as gasho-web's `h-7 rounded-md px-1.5 text-xs` field of a popover.
    small: bool,
    /// Follows where the field is drawn, for a dialog to bring it into view.
    drawn: Option<ScrollHandle>,
}

/// Whether its list is open, the option the list highlights, and how far it is scrolled.
#[derive(Default)]
struct Open {
    open: bool,
    highlight: usize,
    /// The field was in view since the list was opened.
    seen: bool,
    /// The field was last pressed with the list open, which the press closed: let go, it does not open it again.
    shut: bool,
    scroll: ScrollHandle,
}

impl Select {
    pub(super) fn new(
        id: impl Into<SharedString>,
        focus: FocusHandle,
        options: Vec<SelectOption>,
        selected: Option<usize>,
        pick: Option<OnPick>,
    ) -> Self {
        Self {
            id: id.into(),
            focus,
            options,
            selected,
            pick,
            small: false,
            drawn: None,
        }
    }

    /// See [`Select::small`].
    pub(super) fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

/// The enabled option `delta` from `from` (−1 before it, 1 after it), or the first or last one past the ends: none
/// where there is no enabled one that way.
pub(super) fn step(enabled: &[bool], from: Option<usize>, delta: isize) -> Option<usize> {
    let mut at = from.map_or(if delta > 0 { -1 } else { enabled.len() as isize }, |at| at as isize);
    loop {
        at += delta;
        let index = usize::try_from(at).ok().filter(|&i| i < enabled.len())?;
        if enabled[index] {
            return Some(index);
        }
    }
}

/// The first enabled option (Home), or the last (End).
pub(super) fn end(enabled: &[bool], last: bool) -> Option<usize> {
    if last {
        step(enabled, None, -1)
    } else {
        step(enabled, None, 1)
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Open::default());
        let Open { open, highlight, .. } = *state.read(cx);
        let focused = self.focus.is_focused(window);
        // It closes as the keys go elsewhere, over which it would stay, or as none can be picked, and does not open again
        // by itself.
        if open && !(focused && self.pick.is_some()) {
            state.update(cx, |state, _| state.open = false);
        }
        let Open { open, .. } = *state.read(cx);
        let enabled: Rc<[bool]> = self.options.iter().map(|option| option.enabled).collect();
        let selected = self.selected;
        let shown = selected.and_then(|i| self.options.get(i));
        let label = shown.map(|option| option.label.clone()).unwrap_or_default();
        let mark = shown.and_then(|option| option.mark.as_ref()).map(|mark| mark());
        let id = self.id.clone();
        let opening = {
            let state = state.clone();
            let enabled = enabled.clone();
            move |cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = true;
                    state.seen = false;
                    state.highlight = selected
                        .filter(|&i| enabled[i])
                        .or_else(|| end(&enabled, false))
                        .unwrap_or(0);
                    state.scroll = ScrollHandle::new();
                    state.scroll.scroll_to_item(state.highlight);
                    cx.notify();
                })
            }
        };
        let closing = {
            let state = state.clone();
            move |cx: &mut App| {
                state.update(cx, |state, cx| {
                    state.open = false;
                    cx.notify();
                })
            }
        };
        let field = div()
            .id("field")
            .debug_selector({
                let id = id.clone();
                move || format!("{id}-field")
            })
            .track_focus(&self.focus)
            .when_some(self.drawn.as_ref(), |field, drawn| field.track_scroll(drawn))
            .w_full()
            .flex()
            .items_center()
            .gap_2()
            .border_1()
            .border_color(if focused || open {
                input_focus_border(border_hover())
            } else {
                border()
            })
            .bg(BACKGROUND())
            .text_color(FOREGROUND())
            .map(|field| {
                if self.small {
                    field.h(px(28.)).rounded(px(RADIUS_MD)).px(px(6.)).tw_text_xs()
                } else {
                    field.rounded(px(RADIUS_LG)).px_3().py_2().tw_text_sm()
                }
            })
            .children(mark)
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(icon("chevron-down", if self.small { 14. } else { 16. }, MUTED_FG()))
            .map(|field| match self.pick.clone() {
                None => field.opacity(0.6),
                Some(pick) => {
                    let opening = opening.clone();
                    let focus = self.focus.clone();
                    let (pressed, let_go) = (state.clone(), state.clone());
                    let keys = {
                        let (state, enabled, pick) = (state.clone(), enabled.clone(), pick.clone());
                        let (opening, closing) = (opening.clone(), closing.clone());
                        move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                            let key = event.keystroke.key.as_str();
                            let m = event.keystroke.modifiers;
                            // Shift+Tab leaves it as Tab does.
                            if m.control || m.platform || (m.shift && key != "tab") {
                                return;
                            }
                            let Open { open, highlight, .. } = *state.read(cx);
                            let moved = match key {
                                "up" if !m.alt => step(&enabled, if open { Some(highlight) } else { selected }, -1),
                                "down" if m.alt && !open => {
                                    opening(cx);
                                    cx.stop_propagation();
                                    return;
                                }
                                "down" => {
                                    let from = if open { Some(highlight) } else { selected };
                                    step(&enabled, from, 1)
                                }
                                "home" => end(&enabled, false),
                                "end" => end(&enabled, true),
                                "enter" | "space" if !event.is_held => {
                                    if open {
                                        closing(cx);
                                        if Some(highlight) != selected && enabled.get(highlight) == Some(&true) {
                                            pick(highlight, window, cx);
                                        }
                                    } else {
                                        opening(cx);
                                    }
                                    cx.stop_propagation();
                                    return;
                                }
                                "escape" if open => {
                                    closing(cx);
                                    cx.stop_propagation();
                                    return;
                                }
                                "tab" if open => {
                                    closing(cx);
                                    return;
                                }
                                _ => return,
                            };
                            cx.stop_propagation();
                            let Some(to) = moved else { return };
                            if open {
                                state.update(cx, |state, cx| {
                                    state.highlight = to;
                                    state.scroll.scroll_to_item(to);
                                    cx.notify();
                                });
                            } else if Some(to) != selected {
                                pick(to, window, cx);
                            }
                        }
                    };
                    field
                        .cursor_pointer()
                        // The list, open as it was last drawn, is closed by now, as by any press outside it.
                        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                            pressed.update(cx, |state, _| state.shut = open)
                        })
                        .on_click(move |event, window, cx| {
                            // Enter and Space did theirs as they were pressed: let go, they would close the list again.
                            if !event.is_keyboard() {
                                window.focus(&focus, cx);
                                if !let_go.read(cx).shut {
                                    opening(cx);
                                }
                            }
                        })
                        .on_key_down(keys)
                }
            });
        let list = open.then(|| {
            let pick = self.pick.clone().expect("open only while it can be picked");
            let options = self.options.into_iter().enumerate().map(|(i, option)| {
                let row = div()
                    .id(("option", i))
                    .debug_selector({
                        let id = id.clone();
                        move || format!("{id}-option-{i}")
                    })
                    .px_3()
                    .py(px(6.))
                    .rounded(px(6.))
                    .map(|row| {
                        if !option.enabled {
                            row.text_color(MUTED_FG())
                        } else if selected == Some(i) {
                            row.when(i == highlight || has_selected_bg(), |row| {
                                row.bg(selected_bg(HIGHLIGHT()))
                            })
                            .text_color(selected_fg(FOREGROUND()))
                        } else {
                            row.text_color(FOREGROUND())
                                .when(i == highlight, |row| row.bg(row_hover_bg(HIGHLIGHT())))
                        }
                    })
                    .map(|row| match option.mark {
                        Some(mark) => (row.flex().items_center().gap_2())
                            .child(mark())
                            .child(div().flex_1().min_w_0().truncate().child(option.label)),
                        None => row.child(option.label),
                    });
                if !option.enabled {
                    return row;
                }
                let (state, closing, pick) = (state.clone(), closing.clone(), pick.clone());
                row.cursor_pointer()
                    .on_mouse_move(move |_, _, cx| {
                        if state.read(cx).highlight != i {
                            state.update(cx, |state, cx| {
                                state.highlight = i;
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |_, window, cx| {
                        closing(cx);
                        if Some(i) != selected {
                            pick(i, window, cx);
                        }
                    })
            });
            deferred(
                touch::fit(
                    div()
                        .id("list")
                        .debug_selector({
                            let id = id.clone();
                            move || format!("{id}-list")
                        })
                        .occlude()
                        .absolute()
                        .top_full()
                        .left_0()
                        .w_full()
                        .mt_1()
                        .max_h(touch::at_most(320., 16.))
                        .scroll_down()
                        .track_scroll(&state.read(cx).scroll)
                        .p_1()
                        .flex()
                        .flex_col()
                        .rounded(px(RADIUS_LG))
                        .border_1()
                        .border_color(border())
                        .bg(BACKGROUND())
                        .shadow(TwShadow::Lg.layers())
                        .tw_text_sm()
                        .on_mouse_down_out({
                            let closing = closing.clone();
                            move |_, _, cx| closing(cx)
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .children(options),
                    8.,
                )
                .anywhere(),
            )
            .with_priority(MENU_PRIORITY)
        });
        div()
            .id(self.id)
            .relative()
            .w_full()
            .child(field)
            .when(open, |select| select.child(closed_out_of_view(state)))
            .children(list)
    }
}

/// Closes the list once its field, which this is drawn over, is scrolled out of view: drawn over all the rest, the list
/// would come over what does not scroll. Opened by a key with the field out of view already, it stays open.
fn closed_out_of_view(state: Entity<Open>) -> impl IntoElement {
    canvas(
        move |field, window, cx| {
            if window.content_mask().bounds.intersects(&field) {
                state.update(cx, |state, _| state.seen = true);
            } else if state.read(cx).seen {
                window.defer(cx, move |_, cx| {
                    state.update(cx, |state, cx| {
                        state.open = false;
                        cx.notify();
                    })
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// [`Select`] as an element of a list of children.
pub(super) fn select(
    id: impl Into<SharedString>,
    focus: FocusHandle,
    options: Vec<SelectOption>,
    selected: Option<usize>,
    pick: Option<OnPick>,
) -> AnyElement {
    Select::new(id, focus, options, selected, pick).into_any_element()
}

/// [`select`] in a dialog, or in the launch form, which brings it into view as Tab comes to it.
pub(super) fn select_in_dialog(
    id: impl Into<SharedString>,
    focus: ScrollFocus,
    options: Vec<SelectOption>,
    selected: Option<usize>,
    pick: Option<OnPick>,
) -> AnyElement {
    let mut select = Select::new(id, focus.handle, options, selected, pick);
    select.drawn = Some(focus.layout);
    select.into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{
        Bounds, Context, Entity, Modifiers, Pixels, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point,
        size,
    };

    use super::*;

    /// A field of a, b (not enabled), c and d, a picked at first; what is picked is kept, and becomes the one shown.
    struct Field {
        focus: FocusHandle,
        selected: Option<usize>,
        picked: Vec<usize>,
        /// How far down the window it is.
        top: Pixels,
        /// How many options there are after d.
        more: usize,
    }

    impl Render for Field {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity().downgrade();
            let pick: OnPick = Rc::new(move |i, _, cx| {
                this.update(cx, |field, cx| {
                    field.picked.push(i);
                    field.selected = Some(i);
                    cx.notify();
                })
                .ok();
            });
            let mut options = vec![
                SelectOption::new("a"),
                SelectOption::new("b").disabled(),
                SelectOption::new("c"),
                SelectOption::new("d"),
            ];
            options.extend((0..self.more).map(|i| SelectOption::new(format!("{i}"))));
            div()
                .id("page")
                .size_full()
                .scroll_down()
                .p_4()
                .pt(self.top)
                .child(select("s", self.focus.clone(), options, self.selected, Some(pick)))
                .child(div().h(px(5000.)))
        }
    }

    fn field(app: &mut TestAppContext) -> (Entity<Field>, &mut VisualTestContext) {
        let (field, cx) = app.add_window_view(|_, cx| Field {
            focus: cx.focus_handle(),
            selected: Some(0),
            picked: Vec::new(),
            top: px(16.),
            more: 0,
        });
        cx.update(|window, cx| window.focus(&field.read(cx).focus.clone(), cx));
        cx.run_until_parked();
        (field, cx)
    }

    /// `selector` pressed with the mouse.
    fn click(field: &Entity<Field>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// The smallest window the app has (`window_min_size`), with the field `top` down it and `more` options after d, its
    /// list opened by a press: the field, and the list.
    fn opened_at(
        field: &Entity<Field>,
        cx: &mut VisualTestContext,
        top: f32,
        more: usize,
    ) -> (Bounds<Pixels>, Bounds<Pixels>) {
        cx.simulate_resize(size(px(720.), px(480.)));
        field.update(cx, |field, cx| {
            (field.top, field.more) = (px(top), more);
            cx.notify();
        });
        cx.run_until_parked();
        click(field, cx, "s-field");
        (cx.debug_bounds("s-field").unwrap(), cx.debug_bounds("s-list").unwrap())
    }

    /// That the option `i` is in what the list shows, whole.
    #[track_caller]
    fn assert_seen(cx: &mut VisualTestContext, i: usize) {
        let list = cx.debug_bounds("s-list").expect("the list is open");
        let option = cx
            .debug_bounds(format!("s-option-{i}").leak())
            .unwrap_or_else(|| panic!("option {i} is not drawn"));
        assert!(
            option.top() >= list.top() && option.bottom() <= list.bottom(),
            "option {i} at {option:?}, in {list:?}"
        );
    }

    /// `keys` pressed and let go one after another, as GPUI clicks what has the focus as Enter and Space are let go.
    fn press(field: &Entity<Field>, cx: &mut VisualTestContext, keys: &'static str) -> (Vec<usize>, bool) {
        for key in keys.split(' ') {
            cx.simulate_keystrokes(key);
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
            field.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let picked = field.read_with(cx, |field, _| field.picked.clone());
        (picked, cx.debug_bounds("s-list").is_some())
    }

    // A browser's `<select>`: closed, ↑/↓ and Home/End pick at once, past the option not enabled; Space, Enter and
    // Alt+↓ open the list at the one picked, where ↑/↓ move the highlight and Enter or Space picks it; Esc and Tab
    // close it as it was.
    #[gpui::test]
    fn the_keys_pick_at_once_or_through_the_list(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        for (keys, want) in [
            ("down", (vec![2], false)),
            ("up", (vec![2, 0], false)),
            ("end", (vec![2, 0, 3], false)),
            ("home", (vec![2, 0, 3, 0], false)),
            ("up", (vec![2, 0, 3, 0], false)),
            ("space", (vec![2, 0, 3, 0], true)),
            ("down down down", (vec![2, 0, 3, 0], true)),
            ("enter", (vec![2, 0, 3, 0, 3], false)),
            ("alt-down up", (vec![2, 0, 3, 0, 3], true)),
            ("escape", (vec![2, 0, 3, 0, 3], false)),
            ("enter up up", (vec![2, 0, 3, 0, 3], true)),
            ("space", (vec![2, 0, 3, 0, 3, 0], false)),
            ("enter down", (vec![2, 0, 3, 0, 3, 0], true)),
            ("tab", (vec![2, 0, 3, 0, 3, 0], false)),
            ("enter", (vec![2, 0, 3, 0, 3, 0], true)),
            ("shift-tab", (vec![2, 0, 3, 0, 3, 0], false)),
        ] {
            assert_eq!(press(&field, cx, keys), want, "{keys}");
        }
    }

    // Pressed, the field opens its list under it; an option not enabled is not picked, and a press outside closes it.
    #[gpui::test]
    fn a_press_opens_the_list_under_it_and_picks_an_option_in_it(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        click(&field, cx, "s-field");
        let (shown, list) = (cx.debug_bounds("s-field").unwrap(), cx.debug_bounds("s-list").unwrap());
        assert!(
            list.top() > shown.bottom() && list.left() == shown.left(),
            "{list:?} under {shown:?}"
        );
        click(&field, cx, "s-option-1");
        assert!(cx.debug_bounds("s-list").is_some(), "kept open");
        click(&field, cx, "s-option-2");
        assert_eq!(field.read_with(cx, |field, _| field.picked.clone()), [2]);
        assert!(cx.debug_bounds("s-list").is_none());
        click(&field, cx, "s-field");
        cx.simulate_click(gpui::point(px(1.), px(1.)), Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("s-list").is_none(), "closed by a press outside");
        for open in [true, false, true] {
            click(&field, cx, "s-field");
            assert_eq!(cx.debug_bounds("s-list").is_some(), open, "pressed again");
        }
    }

    // It would stay over what takes the keys, as a dialog that a key opens, and does not open again as they come back.
    #[gpui::test]
    fn the_list_closes_as_the_focus_goes_elsewhere(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        assert!(press(&field, cx, "enter").1);
        let own = field.read_with(cx, |field, _| field.focus.clone());
        let other = cx.update(|_, cx| cx.focus_handle());
        for focus in [other, own] {
            cx.update(|window, cx| window.focus(&focus, cx));
            cx.run_until_parked();
            assert!(cx.debug_bounds("s-list").is_none());
        }
    }

    // The list goes with its field as the page is scrolled, but not on over what does not scroll.
    #[gpui::test]
    fn the_list_closes_once_its_field_is_scrolled_out_of_view(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        press(&field, cx, "enter");
        for (down, open) in [(20., true), (200., false)] {
            cx.simulate_event(gpui::ScrollEvent {
                // Beside the list, which keeps the wheel over it.
                position: gpui::point(px(1.), px(1.)),
                delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-down))),
                ..Default::default()
            });
            cx.run_until_parked();
            assert_eq!(cx.debug_bounds("s-list").is_some(), open, "{down} down");
        }
        // The keys, which it keeps, still open it there, as they do where nothing brings it into view.
        assert!(press(&field, cx, "enter").1);
        assert_eq!(press(&field, cx, "down enter"), (vec![2], false));
    }

    // 4rtofl/Gasho.GPUI#952, 完了の条件 1. At 300 the list does not fit over the field either.
    #[gpui::test]
    fn the_list_is_whole_in_the_window_where_it_does_not_fit_under_the_field(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        for top in [140., 300., 440.] {
            let (shown, list) = opened_at(&field, cx, top, 20);
            assert_eq!(
                (list.left(), list.size.width),
                (shown.left(), shown.size.width),
                "{top}"
            );
            assert_eq!((list.bottom(), list.size.height), (px(480. - 8.), px(320.)), "{top}");
            press(&field, cx, "escape");
        }
    }

    // 完了の条件 2: the last option, which the list scrolls to, is picked by the mouse and by the keys.
    #[gpui::test]
    fn the_last_option_is_picked_where_the_list_does_not_fit_under_the_field(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        let (_, list) = opened_at(&field, cx, 440., 20);
        cx.simulate_event(ScrollEvent {
            position: list.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-2000.))),
            ..Default::default()
        });
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let last = cx.debug_bounds("s-option-23").expect("the last option");
        assert!(
            last.top() >= list.top() && last.bottom() <= list.bottom() && last.bottom() <= px(480.),
            "{last:?} in {list:?}"
        );
        click(&field, cx, "s-option-23");
        assert_eq!(press(&field, cx, "home"), (vec![23, 0], false));

        let (_, list) = opened_at(&field, cx, 440., 20);
        assert!(list.bottom() <= px(480.), "{list:?}");
        assert_eq!(press(&field, cx, "end enter"), (vec![23, 0, 23], false));
    }

    // Moved over the field, the list comes under the pointer: the press that opened it picks nothing there.
    #[gpui::test]
    fn the_press_that_opens_the_list_over_the_field_picks_nothing(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        opened_at(&field, cx, 440., 20);
        press(&field, cx, "escape");
        let at = cx.debug_bounds("s-field").unwrap().center();
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let list = cx.debug_bounds("s-list").expect("the list is open");
        assert!(list.contains(&at), "{list:?} over {at:?}");
        assert!(field.read_with(cx, |field, _| field.picked.is_empty()));
    }

    // 完了の条件 3: a list that fits under the field is right under it, however low the field is.
    #[gpui::test]
    fn the_list_is_right_under_the_field_where_it_fits_there(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        for (top, more) in [(16., 20), (110., 20), (290., 0)] {
            let (shown, list) = opened_at(&field, cx, top, more);
            assert_eq!(
                (list.left(), list.top(), list.size.width),
                (shown.left(), shown.bottom() + px(4.), shown.size.width),
                "{top}"
            );
            press(&field, cx, "escape");
        }
    }

    // 4rtofl/Gasho.GPUI#958, 完了の条件 1.
    #[gpui::test]
    fn the_keys_bring_the_option_they_highlight_into_what_the_list_shows(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        opened_at(&field, cx, 16., 20);
        press(&field, cx, "end");
        assert_seen(cx, 23);
        press(&field, cx, "home");
        assert_seen(cx, 0);
        // The option 1 is not enabled.
        for i in 2..24 {
            press(&field, cx, "down");
            assert_seen(cx, i);
        }
        for i in (2..23).rev() {
            press(&field, cx, "up");
            assert_seen(cx, i);
        }
        assert_eq!(press(&field, cx, "enter"), (vec![2], false));
    }

    // 完了の条件 2.
    #[gpui::test]
    fn the_list_opens_with_the_option_picked_in_what_it_shows(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        let (_, list) = opened_at(&field, cx, 16., 20);
        let first = cx.debug_bounds("s-option-0").unwrap();
        assert_eq!(
            first.top(),
            list.top() + px(5.),
            "at its top, under the border and the padding"
        );
        assert_eq!(press(&field, cx, "escape end"), (vec![23], false));
        press(&field, cx, "enter");
        assert_seen(cx, 23);
        // Moved into the window too.
        press(&field, cx, "escape");
        opened_at(&field, cx, 440., 20);
        assert_seen(cx, 23);
    }

    // 完了の条件 3: nor is one that the list shows a part of brought in as the pointer comes over it.
    #[gpui::test]
    fn the_pointer_over_an_option_highlights_it_and_leaves_the_list_in_place(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        let (_, list) = opened_at(&field, cx, 16., 20);
        let option = cx.debug_bounds("s-option-9").unwrap();
        assert!(
            option.top() < list.bottom() && option.bottom() > list.bottom(),
            "{option:?}"
        );
        let at = point(option.center().x, option.top() + px(4.));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("s-option-9").unwrap(), option);
        assert_eq!(press(&field, cx, "enter"), (vec![9], false));
    }
}
