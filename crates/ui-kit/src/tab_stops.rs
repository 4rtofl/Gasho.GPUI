// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The controls the keys come to, as a browser's buttons and links are: each has a focus ([`Stop`]), kept by its id
//! ([`Stops`]), and Enter (and Space, for a button) presses the one they are at, which is ringed while the keys brought
//! them there. Which of them Tab goes round is the screen's to say (gasho-gpui's `tab_stops`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, FocusHandle, InteractiveElement, KeyDownEvent, Pixels, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use super::focus_ring::{FocusRingExt, Ringed};

/// Enter and Space, as a `button` takes them.
pub const BUTTON_KEYS: &[&str] = &["enter", "space"];
/// Enter, as a link takes it.
pub const LINK_KEYS: &[&str] = &["enter"];

/// A control the keys come to: its focus, and where it was drawn last ([`Stop::drawn`]), to bring it into view as they
/// do.
#[derive(Clone)]
pub struct Stop {
    pub focus: FocusHandle,
    layout: ScrollHandle,
    /// What scrolls it into view, the innermost first, of a control that is in none of the conversation's
    /// ([`Stops::stop_in`]).
    pub within: Vec<ScrollHandle>,
    /// What scrolls it into view sideways, in those ([`Stops::stop_across`]).
    pub across: Option<ScrollHandle>,
}

impl Stop {
    pub(crate) fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            layout: ScrollHandle::new(),
            within: Vec::new(),
            across: None,
        }
    }

    /// `control`, drawn where the stop keeps it: what a screen brings into view as Tab comes to it.
    pub fn drawn<E: StatefulInteractiveElement>(&self, control: E) -> E {
        control.track_scroll(&self.layout)
    }

    /// The scroll handle `drawn` follows the control with, for an egpui control that follows it itself.
    pub fn scroll(&self) -> &ScrollHandle {
        &self.layout
    }

    /// Where the control was drawn last.
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.layout.bounds()
    }

    /// A mark inside a control of egpui's, which has a focus of its own, that tells it is the one with the focus
    /// ([`Stops::marked_inside`]) where it is drawn (with [`Stop::drawn`]). It takes no room, so no click comes to it.
    pub fn mark(&self, id: SharedString) -> impl IntoElement + use<> {
        div()
            .id(id)
            .absolute()
            .size_0()
            .track_focus(&self.focus.clone().tab_stop(false))
    }

    /// `part`, drawn where the stop keeps it, around controls of egpui's, which have a focus of their own: the one with
    /// the focus is inside it ([`Stops::holding`]). Tab does not come to it.
    pub fn around<E: StatefulInteractiveElement>(&self, part: E) -> E {
        self.drawn(part).track_focus(&self.focus.clone().tab_stop(false))
    }

    /// What gives the keys to the control it is a child of, which takes the mouse itself: Tab comes to it, and one of
    /// `keys` going down does `act`. A press of the mouse on the control leaves the focus where it was, as the control
    /// takes none of its own. The control is ringed by its caller, with the stop's focus.
    pub fn holder<F: Fn(&mut Window, &mut App) + 'static>(
        &self,
        keys: &'static [&'static str],
        act: F,
    ) -> impl IntoElement + use<F> {
        self.drawn(div().id(&self.focus))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            // It takes no room, so no click comes to it.
            .child(on_keys(div().absolute().size_0().track_focus(&self.focus), keys, act))
    }

    /// `control`, drawn where the stop keeps it, as [`presses`] makes it.
    pub fn presses<E: StatefulInteractiveElement>(
        &self,
        control: E,
        keys: &'static [&'static str],
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> E {
        presses(self.drawn(control), &self.focus, keys, act)
    }

    /// `control`, a `button` doing `act`, ringed while the keys brought the focus to it. While it is `disabled`
    /// (`None`) the keys do not come to it, and it gives up the focus it had (the screen takes it).
    pub fn button<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
        &self,
        control: E,
        act: Option<impl Fn(&mut Window, &mut App) + 'static>,
    ) -> Ringed<E> {
        match act {
            Some(act) => self.presses(control, BUTTON_KEYS, act).focus_ring(Some(&self.focus)),
            None => control.focus_ring(None),
        }
    }
}

/// A `button` that takes the mouse itself, which the keys come to as well.
pub trait KeyedExt: ParentElement + Styled + IntoElement + 'static {
    /// The button doing `act` by the keys at `stop` too ([`Stop::holder`]), ringed while they brought the focus to it.
    fn keyed(self, stop: &Stop, act: impl Fn(&mut Window, &mut App) + 'static) -> Ringed<Self> {
        self.child(stop.holder(BUTTON_KEYS, act)).focus_ring(Some(&stop.focus))
    }

    /// As [`KeyedExt::keyed`], and, while it is disabled (`None`), the keys do not come to it, and it gives up the focus
    /// it had (the screen takes it).
    fn keyed_if(self, stop: &Stop, act: Option<impl Fn(&mut Window, &mut App) + 'static>) -> Ringed<Self> {
        match act {
            Some(act) => self.keyed(stop, act),
            None => self.focus_ring(None),
        }
    }
}

impl<E: ParentElement + Styled + IntoElement + 'static> KeyedExt for E {}

/// The focus of each control of a screen the keys come to, by its id, made as it is first drawn. A clone has the same
/// ones, for a part of the screen that draws itself.
#[derive(Clone, Default)]
pub struct Stops(Rc<RefCell<HashMap<SharedString, Stop>>>);

impl Stops {
    /// The focus of the control `id`.
    pub fn get(&self, id: impl Into<SharedString>, cx: &App) -> FocusHandle {
        self.stop(id, cx).focus
    }

    /// The control `id`.
    pub fn stop(&self, id: impl Into<SharedString>, cx: &App) -> Stop {
        self.0
            .borrow_mut()
            .entry(id.into())
            .or_insert_with(|| Stop::new(cx))
            .clone()
    }

    /// The control `id`, which `within` scrolls into view.
    pub fn stop_in(&self, id: impl Into<SharedString>, within: &ScrollHandle, cx: &App) -> Stop {
        self.stop_in_each(id, [within], cx)
    }

    /// The control `id`, which each of `within` scrolls into view, the innermost first.
    pub fn stop_in_each<const N: usize>(
        &self,
        id: impl Into<SharedString>,
        within: [&ScrollHandle; N],
        cx: &App,
    ) -> Stop {
        let mut stops = self.0.borrow_mut();
        let stop = stops.entry(id.into()).or_insert_with(|| Stop::new(cx));
        stop.within = within.map(ScrollHandle::clone).into();
        stop.clone()
    }

    /// The field `id`, which has a focus of its own, `focus`, is one of the controls, which `within` scrolls into view.
    /// Only what the Viewer of files draws has such a field, in Gasho Canary and not on the web.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn keep(
        &self,
        id: impl Into<SharedString>,
        focus: FocusHandle,
        within: Option<&ScrollHandle>,
        cx: &App,
    ) -> Stop {
        let mut stops = self.0.borrow_mut();
        let stop = stops.entry(id.into()).or_insert_with(|| Stop::new(cx));
        stop.focus = focus;
        stop.within = within.into_iter().cloned().collect();
        stop.clone()
    }

    /// The ids of the controls drawn so far.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn ids(&self) -> Vec<SharedString> {
        self.0.borrow().keys().cloned().collect()
    }

    /// Forgets the controls whose ids are `gone`: a text that is no more had them.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn forget(&self, gone: impl Fn(&str) -> bool) {
        self.0.borrow_mut().retain(|id, _| !gone(id));
    }

    /// The control `id`, which `across` scrolls into view sideways, and `within`, which that is in, up and down.
    pub fn stop_across(
        &self,
        id: impl Into<SharedString>,
        within: &ScrollHandle,
        across: &ScrollHandle,
        cx: &App,
    ) -> Stop {
        let mut stops = self.0.borrow_mut();
        let stop = stops.entry(id.into()).or_insert_with(|| Stop::new(cx));
        stop.within = vec![within.clone()];
        stop.across = Some(across.clone());
        stop.clone()
    }

    /// Has the controls whose ids start with `start`, those that scroll, at their start again.
    #[cfg(all(feature = "canary", not(target_family = "wasm")))]
    pub fn to_start(&self, start: &str) {
        let stops = self.0.borrow();
        for (_, stop) in stops.iter().filter(|(id, _)| id.starts_with(start)) {
            stop.layout.set_offset(gpui::Point::default());
        }
    }

    /// Whether one of the controls has the focus.
    pub fn focused(&self, window: &Window) -> bool {
        self.focused_stop(window).is_some()
    }

    /// The control whose [`Stop::mark`] is inside `focused`, an element of a control (not one around them all).
    pub fn marked_inside(&self, focused: &FocusHandle, window: &Window) -> Option<Stop> {
        self.0
            .borrow()
            .values()
            .find(|stop| stop.focus != *focused && focused.contains(&stop.focus, window))
            .cloned()
    }

    /// The part whose [`Stop::around`] holds `focused`, an element of a control inside it (not the part itself).
    pub fn holding(&self, focused: &FocusHandle, window: &Window) -> Option<Stop> {
        self.0
            .borrow()
            .values()
            .find(|stop| stop.focus != *focused && stop.focus.contains(focused, window))
            .cloned()
    }

    /// The control that has the focus.
    pub fn focused_stop(&self, window: &Window) -> Option<Stop> {
        self.0
            .borrow()
            .values()
            .find(|stop| stop.focus.is_focused(window))
            .cloned()
    }

    /// The id of the control that has the focus.
    pub fn focused_id(&self, window: &Window) -> Option<SharedString> {
        let stops = self.0.borrow();
        stops
            .iter()
            .find(|(_, stop)| stop.focus.is_focused(window))
            .map(|(id, _)| id.clone())
    }

    /// The id of a control that is `the_one`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn id_of(&self, the_one: impl Fn(&Stop) -> bool) -> Option<SharedString> {
        let stops = self.0.borrow();
        (stops.iter()).find(|(_, stop)| the_one(stop)).map(|(id, _)| id.clone())
    }
}

/// Scrolls each of `scrolls` in turn, the innermost first, as little as brings `bounds` into its view, as a browser
/// brings the control the focus comes to into view (`block: "nearest"`): to its top when it is above the view or taller
/// than it, to its bottom when it is under it.
pub fn reveal<'a>(mut bounds: Bounds<Pixels>, scrolls: impl IntoIterator<Item = &'a ScrollHandle>) {
    for scroll in scrolls {
        bounds.origin.y += reveal_above(bounds, scroll, px(0.));
    }
}

/// As [`reveal`], in `scroll` alone, whose last `covered` pixels something is drawn over: `bounds` is brought above
/// them (`scroll-padding-bottom`). How far it moved.
pub fn reveal_above(bounds: Bounds<Pixels>, scroll: &ScrollHandle, covered: Pixels) -> Pixels {
    let mut viewport = scroll.bounds();
    viewport.size.height = (viewport.size.height - covered).max(px(0.));
    let mut offset = scroll.offset();
    let delta = if bounds.top() < viewport.top() || bounds.size.height > viewport.size.height {
        viewport.top() - bounds.top()
    } else {
        (viewport.bottom() - bounds.bottom()).min(px(0.))
    };
    let y = (offset.y + delta).clamp(-scroll.max_offset().y, px(0.));
    let moved = y - offset.y;
    offset.y = y;
    scroll.set_offset(offset);
    moved
}

/// As [`reveal`], of what scrolls sideways (`inline: "nearest"`).
pub fn reveal_across(bounds: Bounds<Pixels>, scroll: &ScrollHandle) {
    let viewport = scroll.bounds();
    let mut offset = scroll.offset();
    let delta = if bounds.left() < viewport.left() || bounds.size.width > viewport.size.width {
        viewport.left() - bounds.left()
    } else {
        (viewport.right() - bounds.right()).min(px(0.))
    };
    offset.x = (offset.x + delta).clamp(-scroll.max_offset().x, px(0.));
    scroll.set_offset(offset);
}

/// The stop Tab goes to from the one at `at` (Shift+Tab: back), of those that are `usable` or not now: round the ends and
/// past those that are not; from none, the first one (Shift+Tab: the last). `None` when none can be used.
pub fn next_stop(usable: &[bool], at: Option<usize>, back: bool) -> Option<usize> {
    let len = usable.len();
    let from = at.unwrap_or(if back { 0 } else { len.checked_sub(1)? });
    (1..=len)
        .map(|step| if back { from + len - step } else { from + step } % len)
        .find(|&i| usable[i])
}

/// `control`, which the keys come to by `focus`, ringed while they brought it there, doing `act` (none while it is
/// disabled) when pressed or when one of `keys` is.
pub fn pressable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    let control = match act {
        Some(act) => presses(control, focus, keys, act),
        None => control.track_focus(focus),
    };
    control.focus_ring(Some(focus)).into_any_element()
}

/// [`pressable`], of a control that may hold others (a row with a button at its end): a key does its act with the focus
/// on it itself, and one that comes up from what it holds goes on.
pub fn pressable_itself<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: Option<impl Fn(&mut Window, &mut App) + 'static>,
) -> AnyElement {
    let Some(act) = act else {
        return pressable(control, focus, keys, None::<fn(&mut Window, &mut App)>);
    };
    let act = Rc::new(act);
    let (by_key, own) = (act.clone(), focus.clone());
    let control = control.on_key_down(move |event: &KeyDownEvent, window, cx| {
        if own.is_focused(window) && presses_with(event, keys) {
            by_key(window, cx);
            cx.stop_propagation();
        }
    });
    let by_mouse = move |window: &mut Window, cx: &mut App| act(window, cx);
    pressable(control, focus, &[], Some(by_mouse))
}

/// `control`, which the keys come to by `focus`, ringed while they brought it there, that acts by its own click: Enter
/// and Space give it the click GPUI gives the element with the focus as they are let go.
pub fn focusable<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    control: E,
    focus: &FocusHandle,
) -> AnyElement {
    control.track_focus(focus).focus_ring(Some(focus)).into_any_element()
}

/// `control`, which the keys come to by `focus`, doing `act` when pressed or when one of `keys` goes down, as a `button`
/// (or a link) does: ringed by its caller, which knows how. The click GPUI sends as Enter or Space is let go is left
/// alone, the key having acted as it went down.
pub fn presses<E: StatefulInteractiveElement>(
    control: E,
    focus: &FocusHandle,
    keys: &'static [&'static str],
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    let act = Rc::new(act);
    let by_key = act.clone();
    let control = control.track_focus(focus).on_click(move |event, window, cx| {
        if !event.is_keyboard() {
            act(window, cx);
        }
    });
    on_keys(control, keys, move |window, cx| by_key(window, cx))
}

/// `control`, doing `act` as one of `keys` goes down with the focus in it.
pub fn on_keys<E: InteractiveElement>(
    control: E,
    keys: &'static [&'static str],
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    control.on_key_down(move |event: &KeyDownEvent, window, cx| {
        if presses_with(event, keys) {
            act(window, cx);
            cx.stop_propagation();
        }
    })
}

/// Whether `event` is one of `keys` going down, by itself.
fn presses_with(event: &KeyDownEvent, keys: &[&str]) -> bool {
    !event.is_held && !event.keystroke.modifiers.modified() && keys.contains(&event.keystroke.key.as_str())
}

/// `holder` of a button of egpui's which `focus` has the keys of, doing `act` as Enter or Space goes down, as
/// [`pressable`] does: egpui's button would act as the key is let go, by the click GPUI sends then.
pub fn act_on_key_down<E: InteractiveElement>(
    holder: E,
    focus: &FocusHandle,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    let focus = focus.clone();
    holder.capture_key_down(move |event: &KeyDownEvent, window, cx| {
        let key = &event.keystroke;
        if !focus.is_focused(window) || key.modifiers.modified() || !BUTTON_KEYS.contains(&key.key.as_str()) {
            return;
        }
        if !event.is_held {
            act(window, cx);
        }
        // Kept from the button, which would click for it.
        cx.stop_propagation();
    })
}

#[cfg(all(test, target_os = "linux"))]
mod presses_tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        Context, FocusHandle, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, Window, div,
        prelude::*, px,
    };

    use super::{BUTTON_KEYS, LINK_KEYS, presses};

    /// A control made by [`presses`], counting how many times it acts.
    struct Pressed {
        focus: FocusHandle,
        keys: &'static [&'static str],
        times: Rc<Cell<usize>>,
    }

    impl Render for Pressed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let times = self.times.clone();
            let control = div().id("control").debug_selector(|| "control".into()).size(px(40.));
            div()
                .p_10()
                .child(presses(control, &self.focus, self.keys, move |_, _| {
                    times.set(times.get() + 1)
                }))
        }
    }

    fn press_and_let_go(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        cx.run_until_parked();
    }

    // A `button` acts once as Enter or Space goes down, and not again as gpui clicks it as the key is let go; a link
    // takes Enter alone. A click acts once. The controls of the settings and the conversation
    // (`pressable` and `Stop::presses`) are made so.
    #[gpui::test]
    fn a_control_acts_once_by_each_key_it_takes_and_once_by_a_click(app: &mut TestAppContext) {
        for (keys, by_space) in [(BUTTON_KEYS, 1), (LINK_KEYS, 0)] {
            let times = Rc::new(Cell::new(0));
            let (view, cx) = app.add_window_view(|_, cx| Pressed {
                focus: cx.focus_handle(),
                keys,
                times: times.clone(),
            });
            cx.run_until_parked();
            cx.update(|window, cx| {
                window.activate_window();
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
            });
            cx.run_until_parked();

            press_and_let_go(cx, "enter");
            assert_eq!(times.get(), 1, "Enter, {keys:?}");
            press_and_let_go(cx, "space");
            assert_eq!(times.get(), 1 + by_space, "Space, {keys:?}");
            let at = cx.debug_bounds("control").expect("drawn").center();
            cx.simulate_click(at, Modifiers::none());
            assert_eq!(times.get(), 2 + by_space, "a click, {keys:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::next_stop;

    #[test]
    fn tab_goes_round_the_ends_past_what_cannot_be_used() {
        let usable = [true, false, true, true, false];
        assert_eq!(next_stop(&usable, Some(0), false), Some(2));
        assert_eq!(next_stop(&usable, Some(3), false), Some(0));
        assert_eq!(next_stop(&usable, Some(0), true), Some(3));
        assert_eq!(next_stop(&usable, Some(2), true), Some(0));
        // From one that can no longer be used, on to the next that can.
        assert_eq!(next_stop(&usable, Some(1), false), Some(2));
        assert_eq!(next_stop(&usable, Some(4), true), Some(3));
        // With the focus outside, Tab goes to the first, Shift+Tab to the last.
        assert_eq!(next_stop(&usable, None, false), Some(0));
        assert_eq!(next_stop(&usable, None, true), Some(3));
        // Alone, it stays.
        assert_eq!(next_stop(&[true], Some(0), false), Some(0));
        assert_eq!(next_stop(&[false, false], None, false), None);
        assert_eq!(next_stop(&[], None, true), None);
    }
}
