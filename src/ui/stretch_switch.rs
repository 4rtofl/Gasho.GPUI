// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `StretchSwitch` (`components/ui/stretch-switch.tsx`, EasyUI's): a switch whose thumb stretches while it
//! is pressed, then springs to its place, in two sizes (a list's row and a detail's heading). The switch is the area
//! that takes a press, which the caller may make bigger than its track (`className`): the track keeps its size in its
//! middle, after what the caller puts in it (「On」・「Off」).
//!
//! ```ignore
//! stretch_switch("toggle", on, SwitchSize::Sm, enabled).w(px(52.)).self_stretch().on_click(…)
//! ```
//!
//! The thumb goes to its side by springSnappy (framer-motion's `animate(x, …)`), and stretches to 118% of its width and
//! 86% of its height while the switch is pressed, back once it is let go or the pointer leaves it, by springSnappy too.
//! The track's color changes over `transition-colors duration-200`; the thumb's changes at once. Disabled, the switch
//! is drawn at 40%. gpui scales no div: the thumb is laid out at its stretched size about its middle, which is the same
//! for a round box.
//!
//! gasho-web's is a `button`, which Tab reaches and Space or Enter turns; here the caller gives it the focus and the
//! keys, and rings it (`focus_ring`), as it does [`super::theme::switch`].

use crate::ui::theme::rgb;
use std::cell::Cell;
use std::rc::Rc;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Div, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior, Hsla,
    InspectorElementId, Interactivity, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Stateful, StyleRefinement, Window, div, prelude::*, px,
};

use super::anim::{Timing, TransitionExt, mix_oklab};
use super::theme::{NEUTRAL_400, NEUTRAL_700, PRIMARY, PRIMARY_FG, RADIUS_LG, css_shadow};

/// `bg-neutral-700`: the track while off.
fn track_off() -> gpui::Rgba {
    NEUTRAL_700()
}
/// How much wider the thumb is while pressed (`scaleX: 1.18`).
const STRETCH_X: f32 = 1.18;
/// How much shorter (`scaleY: 0.86`).
const STRETCH_Y: f32 = 0.86;

/// A switch's size (`SIZES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SwitchSize {
    /// A list's row: a track 28 by 16, a thumb 12 across, 2 in from its ends.
    Sm,
    /// A detail's heading: a track 40 by 24, a thumb 18 across, 3 in from its ends.
    Md,
}

/// A size's measures, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Measures {
    width: f32,
    height: f32,
    pad: f32,
    thumb: f32,
}

impl SwitchSize {
    const fn measures(self) -> Measures {
        match self {
            Self::Sm => Measures {
                width: 28.,
                height: 16.,
                pad: 2.,
                thumb: 12.,
            },
            Self::Md => Measures {
                width: 40.,
                height: 24.,
                pad: 3.,
                thumb: 18.,
            },
        }
    }
}

impl Measures {
    /// How far the thumb goes from off to on.
    fn travel(self) -> f32 {
        self.width - self.thumb - self.pad * 2.
    }
}

/// A switch, `on` or not, which a press can change while it is `enabled`: style it as the area that takes a press, and
/// give it what it does with `on_click`.
pub(super) fn stretch_switch(id: impl Into<ElementId>, on: bool, size: SwitchSize, enabled: bool) -> StretchSwitch {
    let id = id.into();
    // `flex shrink-0 cursor-pointer items-center justify-center gap-2.5 rounded-lg select-none`,
    // `disabled:cursor-not-allowed disabled:opacity-40`.
    let button = div()
        .id(id.clone())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(10.))
        .rounded(px(RADIUS_LG))
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.cursor_not_allowed().opacity(0.4));
    StretchSwitch {
        id,
        button: Some(button),
        on,
        size,
        enabled,
    }
}

/// A switch whose thumb stretches while it is pressed ([`stretch_switch`]).
pub(super) struct StretchSwitch {
    id: ElementId,
    button: Option<Stateful<Div>>,
    on: bool,
    size: SwitchSize,
    enabled: bool,
}

impl StretchSwitch {
    fn button(&mut self) -> &mut Stateful<Div> {
        self.button.as_mut().expect("a switch is built before it is laid out")
    }
}

impl Styled for StretchSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button().style()
    }
}

impl InteractiveElement for StretchSwitch {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.button().interactivity()
    }
}

impl StatefulInteractiveElement for StretchSwitch {}

impl ParentElement for StretchSwitch {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.button().extend(elements);
    }
}

/// The track, with the thumb on it: on or off, and stretched or not.
fn track(on: bool, size: SwitchSize, held: bool) -> impl IntoElement {
    let m = size.measures();
    // `transition-colors duration-200`.
    let color = Tween::TRANSITION.lasting(200);
    div()
        .debug_selector(|| "stretch-switch-track".into())
        .relative()
        .flex_none()
        .w(px(m.width))
        .h(px(m.height))
        .rounded_full()
        .child(div().size_full().with_transitions(
            "thumb",
            [
                if on { m.travel() } else { 0. },
                if held { STRETCH_X } else { 1. },
                if held { STRETCH_Y } else { 1. },
            ],
            [Timing::Spring(Spring::SNAPPY); 3],
            move |thumb, [x, wide, tall]| thumb.child(thumb_at(m, on, x, wide, tall)),
        ))
        .with_transition("track", if on { 1. } else { 0. }, color, move |track, along| {
            let bg = mix_oklab(track_off().into(), PRIMARY().into(), along);
            #[cfg(test)]
            tests::TRACK.set(Some(bg));
            track.bg(bg)
        })
}

/// The thumb `x` along the track from off, `wide` and `tall` of its size about its middle.
fn thumb_at(m: Measures, on: bool, x: f32, wide: f32, tall: f32) -> Div {
    let (width, height) = (m.thumb * wide, m.thumb * tall);
    // `bg-primary-foreground` on, `bg-neutral-400` off; `shadow-xs`.
    let color: Hsla = rgb(if on { PRIMARY_FG() } else { NEUTRAL_400() }).into();
    div()
        .debug_selector(|| "stretch-switch-thumb".into())
        .absolute()
        .left(px(m.pad + x - (width - m.thumb) / 2.))
        .top(px((m.height - height) / 2.))
        .w(px(width))
        .h(px(height))
        .rounded_full()
        .bg(color)
        .shadow(vec![css_shadow(0., 1., 2., 0., Hsla::black().opacity(0.05))])
}

impl Element for StretchSwitch {
    type RequestLayoutState = (AnyElement, Rc<Cell<bool>>);
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let id = id.expect("a switch has an id");
        let pressed = window.with_element_state(id, |pressed: Option<Rc<Cell<bool>>>, _| {
            let pressed = pressed.unwrap_or_default();
            (pressed.clone(), pressed)
        });
        let held = self.enabled && pressed.get();
        let button = self.button.take().expect("a switch is laid out once");
        let mut element = button.child(track(self.on, self.size, held)).into_any_element();
        (element.request_layout(window, cx), (element, pressed))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (element, _): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        element.prepaint(window, cx);
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (element, pressed): &mut Self::RequestLayoutState,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
        if !self.enabled {
            return;
        }
        let view = window.current_view();
        // Pressed from a press on it (`onPointerDown`) until it is let go (`onPointerUp`) or the pointer leaves it
        // (`onPointerLeave`).
        let (down, up, moved) = (pressed.clone(), pressed.clone(), pressed.clone());
        let (on_it, off_it) = (hitbox.clone(), hitbox.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left && on_it.is_hovered(window) {
                down.set(true);
                cx.notify(view);
            }
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left && up.get() {
                up.set(false);
                cx.notify(view);
            }
        });
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && moved.get() && !off_it.is_hovered(window) {
                moved.set(false);
                cx.notify(view);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gasho_gpui::motion::ease;
    use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext, point, size};

    use super::*;

    thread_local! {
        /// The track's color drawn last.
        pub(super) static TRACK: Cell<Option<Hsla>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// A switch of `size` at (40, 40), in an area 52 wide and as tall as the track, which a click turns.
    struct Row {
        on: bool,
        size: SwitchSize,
        enabled: bool,
    }

    impl Render for Row {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p_10().flex().items_start().child(
                stretch_switch("switch", self.on, self.size, self.enabled)
                    .debug_selector(|| "stretch-switch".into())
                    .w(px(52.))
                    .when(self.enabled, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.on = !this.on;
                            cx.notify();
                        }))
                    }),
            )
        }
    }

    fn row(
        app: &mut TestAppContext,
        on: bool,
        size: SwitchSize,
        enabled: bool,
    ) -> (Entity<Row>, &mut VisualTestContext) {
        let (row, cx) = app.add_window_view(|_, _| Row { on, size, enabled });
        redraw(&row, cx);
        (row, cx)
    }

    fn redraw(row: &Entity<Row>, cx: &mut VisualTestContext) {
        TRACK.set(None);
        row.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn after(millis: u32, row: &Entity<Row>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(MS * millis);
        redraw(row, cx);
    }

    fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    /// The thumb's bounds, from the track's top left.
    fn thumb(cx: &mut VisualTestContext) -> Bounds<Pixels> {
        let (track, thumb) = (bounds(cx, "stretch-switch-track"), bounds(cx, "stretch-switch-thumb"));
        Bounds::new(thumb.origin - track.origin, thumb.size)
    }

    fn at(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    /// Where springSnappy is, `millis` after it set off from rest at 0 for `to`.
    fn snappy(to: f32, millis: u32) -> f32 {
        Spring::SNAPPY.set_off(0., to, 0.).value(millis as f32 / 1000.)
    }

    // `sm: { width: 28, height: 16, pad: 2, thumb: 12 }`, `md: { width: 40, height: 24, pad: 3, thumb: 18 }`, the
    // track in the middle of the area that takes a press.
    #[gpui::test]
    fn each_size_has_its_track_and_its_thumb_at_its_side(app: &mut TestAppContext) {
        for (switch_size, on, track, thumb_at) in [
            (SwitchSize::Sm, false, (28., 16.), at(2., 2., 12., 12.)),
            (SwitchSize::Sm, true, (28., 16.), at(14., 2., 12., 12.)),
            (SwitchSize::Md, false, (40., 24.), at(3., 3., 18., 18.)),
            (SwitchSize::Md, true, (40., 24.), at(19., 3., 18., 18.)),
        ] {
            let (_, cx) = row(app, on, switch_size, true);
            let (area, laid) = (bounds(cx, "stretch-switch"), bounds(cx, "stretch-switch-track"));
            assert_eq!(laid.size, size(px(track.0), px(track.1)), "{switch_size:?}");
            assert_eq!((area.size.width, area.size.height), (px(52.), px(track.1)));
            assert_eq!(laid.center(), area.center(), "{switch_size:?}");
            assert_eq!(thumb(cx), thumb_at, "{switch_size:?} on: {on}");
        }
    }

    // `animate(x, checked ? travel : 0, springSnappy)`; the track by `transition-colors duration-200` from
    // `bg-neutral-700` to `bg-primary`; the thumb from `bg-neutral-400` to `bg-primary-foreground` at once.
    #[gpui::test]
    fn a_click_sends_the_thumb_across_by_spring_snappy_and_turns_the_track_over_200ms(app: &mut TestAppContext) {
        let (row, cx) = row(app, false, SwitchSize::Md, true);
        assert_eq!(TRACK.get(), Some(track_off().into()));
        let area = bounds(cx, "stretch-switch");
        cx.simulate_click(area.center(), Modifiers::none());
        redraw(&row, cx);
        assert!(row.read_with(cx, |row, _| row.on));
        after(60, &row, cx);
        // Its middle, from where it is off: a stretch would not move it.
        let x = f32::from(thumb(cx).center().x) - 12.;
        assert!((x - snappy(16., 60)).abs() <= 1., "{x}, not {}", snappy(16., 60));
        let mid = TRACK.get().expect("drawn");
        let want = mix_oklab(track_off().into(), PRIMARY().into(), ease::TAILWIND.at(60. / 200.));
        assert!((mid.l - want.l).abs() < 1e-3, "{mid:?}, not {want:?}");
        after(200, &row, cx);
        assert_eq!(TRACK.get(), Some(PRIMARY().into()));
        after(400, &row, cx);
        assert_eq!(thumb(cx), at(19., 3., 18., 18.));
    }

    // `animate={{ scaleX: pressed ? 1.18 : 1, scaleY: pressed ? 0.86 : 1 }}` by springSnappy, pressed from
    // `onPointerDown` until `onPointerUp` or `onPointerLeave`.
    #[gpui::test]
    fn pressed_the_thumb_stretches_about_its_middle_and_the_pointer_leaving_lets_it_go(app: &mut TestAppContext) {
        let (row, cx) = row(app, false, SwitchSize::Md, true);
        let area = bounds(cx, "stretch-switch");
        cx.simulate_mouse_move(area.center(), None, Modifiers::none());
        cx.simulate_mouse_down(area.center(), MouseButton::Left, Modifiers::none());
        redraw(&row, cx);
        after(60, &row, cx);
        // Laid out to the whole pixel.
        let wide = f32::from(thumb(cx).size.width);
        assert!((wide - 18. * (1. + snappy(0.18, 60))).abs() <= 1., "{wide}");
        after(600, &row, cx);
        // 18 × 1.18 and 18 × 0.86 about the middle of the thumb at 3 + 9, 3 + 9.
        let stretched = thumb(cx);
        for (got, want) in [
            (stretched.size.width, 21.24),
            (stretched.size.height, 15.48),
            (stretched.center().x, 12.),
            (stretched.center().y, 12.),
        ] {
            assert!((f32::from(got) - want).abs() <= 1., "{stretched:?}");
        }

        cx.simulate_mouse_move(point(px(400.), px(400.)), Some(MouseButton::Left), Modifiers::none());
        redraw(&row, cx);
        after(600, &row, cx);
        assert_eq!(thumb(cx), at(3., 3., 18., 18.), "back once the pointer leaves");
        cx.simulate_mouse_up(point(px(400.), px(400.)), MouseButton::Left, Modifiers::none());
        redraw(&row, cx);
        assert!(
            !row.read_with(cx, |row, _| row.on),
            "a press let go off it does not turn it"
        );
    }

    #[gpui::test]
    fn let_go_on_it_the_thumb_springs_back_to_its_size(app: &mut TestAppContext) {
        let (row, cx) = row(app, false, SwitchSize::Sm, true);
        let area = bounds(cx, "stretch-switch");
        cx.simulate_mouse_move(area.center(), None, Modifiers::none());
        cx.simulate_mouse_down(area.center(), MouseButton::Left, Modifiers::none());
        after(600, &row, cx);
        assert!(thumb(cx).size.width > px(12.));
        cx.simulate_mouse_up(area.center(), MouseButton::Left, Modifiers::none());
        redraw(&row, cx);
        after(600, &row, cx);
        assert_eq!(thumb(cx), at(14., 2., 12., 12.), "on, at its size");
    }

    #[gpui::test]
    fn disabled_a_press_neither_stretches_nor_turns_it(app: &mut TestAppContext) {
        let (row, cx) = row(app, true, SwitchSize::Sm, false);
        let area = bounds(cx, "stretch-switch");
        cx.simulate_mouse_move(area.center(), None, Modifiers::none());
        cx.simulate_mouse_down(area.center(), MouseButton::Left, Modifiers::none());
        after(600, &row, cx);
        assert_eq!(thumb(cx), at(14., 2., 12., 12.));
        cx.simulate_mouse_up(area.center(), MouseButton::Left, Modifiers::none());
        redraw(&row, cx);
        assert!(row.read_with(cx, |row, _| row.on));
    }
}
