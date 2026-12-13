//! The ring gasho-web draws around a control the focus came to by the keyboard (`focus-visible:ring-2
//! focus-visible:ring-ring/50`): 2px wide, outside the control's border and round with its corners, in `--ring`
//! (#737373) at 50%. gpui's `focus` style shows whenever the control has the focus, and a click gives it the focus:
//! this one shows only where the last key or button pressed before the focus came was a key, as Chromium's
//! `:focus-visible` does for a button.
//!
//! ```ignore
//! div().id("save").track_focus(&handle).rounded(px(RADIUS_LG)).focus_ring(&handle)
//! ```
//!
//! The window learns which was pressed last from [`watch_input`], on the element its window draws first.

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, Corners, CornersRefinement, Element, ElementId, FocusHandle, Global,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, ParentElement,
    Pixels, StatefulInteractiveElement, StyleRefinement, Styled, Window, px, quad, transparent_black,
};

use super::theme::alpha;

/// gasho-web's `--ring` (oklch 0.556, as neutral-500), which the ring is at 50% of (`ring-ring/50`).
const RING: u32 = 0x737373;
/// How wide the ring is, outside the border (`ring-2`).
const RING_WIDTH: f32 = 2.;

/// What was pressed last: a key, or a button of the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum LastInput {
    #[default]
    Pointer,
    Keyboard,
}

impl Global for LastInput {}

/// `root`, keeping what is pressed in the window before anything in it handles it: the element the window draws
/// first, which all it holds is in.
pub(super) fn watch_input<E: InteractiveElement>(root: E) -> E {
    root.capture_any_mouse_down(|_, _, cx| cx.set_global(LastInput::Pointer))
        .capture_key_down(|_, _, cx| cx.set_global(LastInput::Keyboard))
}

/// Whether the focus that `focus` has came by the keyboard, as `:focus-visible` finds it of a button.
fn focus_visible(focus: &FocusHandle, window: &Window, cx: &App) -> bool {
    focus.is_focused(window) && cx.try_global::<LastInput>() == Some(&LastInput::Keyboard)
}

/// The ring around a control within `bounds`, with corners of `radii`: its outer edge and its corners.
fn ring(bounds: Bounds<Pixels>, radii: Corners<Pixels>) -> (Bounds<Pixels>, Corners<Pixels>) {
    let grow = |radius: Pixels| {
        if radius > px(0.) {
            radius + px(RING_WIDTH)
        } else {
            radius
        }
    };
    let corners = Corners {
        top_left: grow(radii.top_left),
        top_right: grow(radii.top_right),
        bottom_right: grow(radii.bottom_right),
        bottom_left: grow(radii.bottom_left),
    };
    (bounds.dilate(px(RING_WIDTH)), corners)
}

/// A control with the ring around it while the keyboard brought it the focus ([`FocusRingExt::focus_ring`]).
pub(super) struct Ringed<E> {
    element: Option<E>,
    focus: Option<FocusHandle>,
    color: Hsla,
}

/// gasho-web's `focus-visible:ring-2 focus-visible:ring-ring/50`.
pub(super) trait FocusRingExt: Styled + IntoElement + Sized {
    /// The control with the ring around it while `focus` has the focus and the keyboard brought it there; with no
    /// `focus`, as it is.
    fn focus_ring(self, focus: Option<&FocusHandle>) -> Ringed<Self> {
        Ringed {
            element: Some(self),
            focus: focus.cloned(),
            color: alpha(RING, 0x80).into(),
        }
    }
}

impl<E: Styled + IntoElement> FocusRingExt for E {}

impl<E> Ringed<E> {
    /// The ring in `color`, of a control that is not gasho-web's `ring-ring/50`.
    pub(super) fn ring_color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    fn element(&mut self) -> &mut E {
        self.element
            .as_mut()
            .expect("an element is built before it is laid out")
    }
}

impl<E: Styled> Styled for Ringed<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.element().style()
    }
}

impl<E: InteractiveElement> InteractiveElement for Ringed<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element().interactivity()
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for Ringed<E> {}

impl<E: ParentElement> ParentElement for Ringed<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element().extend(elements);
    }
}

impl<E: Styled + IntoElement + 'static> Element for Ringed<E> {
    type RequestLayoutState = (AnyElement, CornersRefinement<AbsoluteLength>);
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut element = self.element.take().expect("an element is laid out once");
        let radii = element.style().corner_radii.clone();
        let mut element = element.into_any_element();
        (element.request_layout(window, cx), (element, radii))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (element, _): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (element, radii): &mut Self::RequestLayoutState,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
        if self
            .focus
            .as_ref()
            .is_some_and(|focus| focus_visible(focus, window, cx))
        {
            let radii = Corners {
                top_left: radii.top_left.unwrap_or_default(),
                top_right: radii.top_right.unwrap_or_default(),
                bottom_right: radii.bottom_right.unwrap_or_default(),
                bottom_left: radii.bottom_left.unwrap_or_default(),
            }
            .to_pixels(window.rem_size());
            let (outer, corners) = ring(bounds, radii);
            #[cfg(test)]
            drawn::count(self.color);
            window.paint_quad(quad(
                outer,
                corners,
                transparent_black(),
                px(RING_WIDTH),
                self.color,
                gpui::BorderStyle::Solid,
            ));
        }
    }
}

/// How many rings were drawn, and in what color the last: the tests' measure of them.
#[cfg(test)]
pub(super) mod drawn {
    use std::cell::Cell;

    use gpui::Hsla;

    thread_local! {
        static TIMES: Cell<usize> = const { Cell::new(0) };
        static LAST: Cell<Option<Hsla>> = const { Cell::new(None) };
    }

    pub(super) fn count(color: Hsla) {
        TIMES.set(TIMES.get() + 1);
        LAST.set(Some(color));
    }

    pub(super) fn times() -> usize {
        TIMES.get()
    }

    // Read by the home's tests, which run on Linux only.
    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn last() -> Option<Hsla> {
        LAST.get()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, FocusHandle, Modifiers, Render, TestAppContext, div, point, size};

    use super::*;

    #[test]
    fn the_ring_is_2px_outside_the_border_round_with_its_corners_in_ring_at_half() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(80.), px(36.)));
        let (outer, corners) = ring(bounds, Corners::all(px(10.)));
        assert_eq!(outer, Bounds::new(point(px(8.), px(18.)), size(px(84.), px(40.))));
        assert_eq!(corners, Corners::all(px(12.)));
        // A square control keeps square corners, as a box-shadow's spread does.
        assert_eq!(ring(bounds, Corners::all(px(0.))).1, Corners::all(px(0.)));
    }

    struct Button {
        focus: FocusHandle,
    }

    impl Render for Button {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            watch_input(div()).size_full().p_10().child(
                div()
                    .id("button")
                    .debug_selector(|| "button".into())
                    .size_20()
                    .rounded(px(10.))
                    .track_focus(&self.focus)
                    .focus_ring(Some(&self.focus)),
            )
        }
    }

    #[test]
    fn the_ring_shows_where_the_keyboard_brought_the_focus_and_not_a_click() {
        let mut app = TestAppContext::single();
        let (button, cx) = app.add_window_view(|_, cx| Button {
            focus: cx.focus_handle(),
        });
        let rings = |cx: &mut gpui::VisualTestContext| {
            let before = drawn::times();
            cx.update(|_, cx| cx.notify(button.entity_id()));
            drawn::times() - before
        };
        assert_eq!(rings(cx), 0, "without the focus");

        let at = cx.debug_bounds("button").expect("drawn").center();
        cx.simulate_click(at, Modifiers::none());
        assert!(
            cx.update(|window, cx| button.read(cx).focus.is_focused(window)),
            "a click gives it the focus"
        );
        assert_eq!(rings(cx), 0, "clicked");

        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| window.focus(&button.read(cx).focus.clone(), cx));
        assert_eq!(rings(cx), 1, "by the keyboard");

        cx.simulate_click(at, Modifiers::none());
        assert_eq!(rings(cx), 0, "clicked again");
    }
}
