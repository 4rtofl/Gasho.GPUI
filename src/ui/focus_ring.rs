// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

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

use std::time::Duration;

use gpui::{
    AbsoluteLength, AnyElement, App, BorderStyle, Bounds, Corners, CornersRefinement, Edges, Element, ElementId,
    FocusHandle, Global, GlobalElementId, Hsla, InspectorElementId, InteractiveElement, Interactivity, IntoElement,
    Keystroke, LayoutId, MouseDownEvent, PaintQuad, ParentElement, Pixels, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, point, px, quad, transparent_black,
};
use web_time::Instant;

use super::theme::alpha;
use super::theme::{RADIUS_SM, RING};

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

/// How many times the person did something in the window: pressed a key or a button of the pointer, changed what is in
/// a field (as an IME does, with no key told of), or dropped something. What would open by itself knows by it whether
/// they went on to something else.
#[derive(Default)]
pub(super) struct Acts(pub(super) usize);

impl Global for Acts {}

/// The person did something in the window ([`Acts`]).
pub(super) fn acted(cx: &mut App) {
    cx.default_global::<Acts>().0 += 1;
}

/// Whether a key held down comes again without being said to be (`is_held`), as under X11.
pub(super) const REPEATS_UNSAID: bool = cfg!(any(target_os = "linux", target_os = "freebsd"));
/// X11 says of a key held down that it was let go, and that it went down again, at the same time. gpui drops the first
/// where it reads both together; else the second comes well within this, sooner than a person presses a key twice.
pub(super) const GONE_AFTER: Duration = Duration::from_millis(30);
/// Sooner than this after it went down, X11 has no key come again. One let go of and down again by then was pressed
/// twice, though the window is told of both at once, as after a frame that took long to draw.
const REPEATS_FROM: Duration = Duration::from_millis(150);

/// The key pressed last in the window, until it is let go of, a button of the pointer is pressed or the keys go to
/// another window, and whether the window was last told of it as it was only kept down.
#[derive(Default)]
struct Down {
    key: Option<Keystroke>,
    /// When it was pressed.
    since: Option<Instant>,
    /// When it was said to be let go of, which it is unless it goes down again at once ([`GONE_AFTER`]).
    going: Option<Instant>,
    kept: bool,
    /// No button of the pointer was pressed after it, wherever in the window that was.
    last: bool,
}

impl Global for Down {}

/// Whether the key the window is being told of was pressed before, and is only kept down.
#[cfg(all(feature = "canary", not(target_family = "wasm")))]
pub(super) fn kept_down(cx: &App) -> bool {
    cx.try_global::<Down>().is_some_and(|down| down.kept)
}

/// The keys go to another window, which is told of the one down here as it is let go of.
pub(super) fn keys_gone(cx: &mut App) {
    cx.default_global::<Down>().key = None;
}

/// Whether a key was pressed in the window after any button of the pointer. [`by_keyboard`] does not tell: a layer that
/// occludes the window may leave the rings as they were before a press in it ([`watch_pointer`]).
pub(super) fn key_pressed_last(cx: &App) -> bool {
    cx.try_global::<Down>().is_some_and(|down| down.last)
}

/// A button of the pointer is pressed, wherever in the window that is. The rings are left to [`watch_pointer`].
pub(super) fn button_pressed(event: &MouseDownEvent, cx: &mut App) {
    let down = cx.default_global::<Down>();
    down.key = None;
    down.last = false;
    // The second press of a double click is still of what the first was.
    if event.click_count < 2 {
        acted(cx);
    }
}

/// `root`, keeping what is pressed in the window before anything in it handles it: the element the window draws
/// first, which all it holds is in. It does not hear the mouse over what keeps it from what is under it (`occlude`).
pub(super) fn watch_input<E: InteractiveElement>(root: E) -> E {
    watch_pointer(root)
        .capture_key_down(|event, _window, cx| {
            #[cfg(feature = "canary")]
            if !tabbed_to_focus(_window, cx) {
                cx.set_global(TabbedTo::default());
            }
            cx.set_global(LastInput::Keyboard);
            let (key, with_command) = (&event.keystroke, event.keystroke.modifiers.platform);
            let now = cx.background_executor().now();
            let down = cx.default_global::<Down>();
            let passed = |since: Instant| now.saturating_duration_since(since);
            let repeats = down.since.is_some_and(|since| passed(since) >= REPEATS_FROM);
            let gone = (down.going.take()).is_some_and(|going| !repeats || passed(going) >= GONE_AFTER);
            // `is_held` is never set on X11, nor of Esc on macOS, which sets it of a key pressed with ⌘.
            down.kept = event.is_held || (!with_command && !gone && down.key.as_ref() == Some(key));
            down.key = Some(key.clone());
            down.last = true;
            if !down.kept {
                down.since = Some(now);
                acted(cx);
            }
        })
        .capture_key_up(|event, _, cx| {
            let now = cx.background_executor().now();
            // Wayland's are said to be held down.
            let repeats_unsaid = REPEATS_UNSAID && cx.compositor_name() != "Wayland";
            let down = cx.default_global::<Down>();
            if down.key.as_ref().is_some_and(|key| key.key == event.keystroke.key) {
                if repeats_unsaid {
                    down.going = Some(now);
                } else {
                    down.key = None;
                }
            }
        })
        // macOS tells of no key let go of while ⌘ is down.
        .on_modifiers_changed(|event, _, cx| {
            if event.modifiers.platform {
                cx.default_global::<Down>().key = None;
            }
        })
        // egpui's components keep this for themselves, to draw their outlines.
        .capture_key_down(egpui::focus::note_key_down)
}

/// `layer`, keeping what the pointer presses in it, as [`watch_input`] does: a layer that occludes what is under it keeps
/// the presses in it from the element the window draws first.
pub(super) fn watch_pointer<E: InteractiveElement>(layer: E) -> E {
    layer.capture_any_mouse_down(|event, _, cx| {
        cx.set_global(LastInput::Pointer);
        #[cfg(feature = "canary")]
        cx.set_global(TabbedTo::default());
        egpui::focus::note_mouse_down(cx);
        button_pressed(event, cx);
    })
}

/// Tells egpui that a key has moved the focus where Gasho moved it (Tab), so that its components draw their outline
/// there.
pub(super) fn moved_by_key(window: &mut Window, cx: &mut App) {
    if let Some(focus) = window.focused(cx) {
        #[cfg(feature = "canary")]
        cx.set_global(TabbedTo(Some(focus.downgrade())));
        egpui::focus::focus_from_key(&focus, window, cx);
    }
}

/// Moves the focus to the button `handle`, and tells egpui that a key moved it there where the last thing pressed was a
/// key: egpui's buttons draw their ring only then, as this module's do.
pub(super) fn focus_by_last_input(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    if cx.try_global::<LastInput>() == Some(&LastInput::Keyboard) {
        egpui::focus::focus_from_key(handle, window, cx);
    } else {
        window.focus(handle, cx);
    }
}

/// Whether the focus that `focus` has came by the keyboard, as `:focus-visible` finds it of a button.
pub(super) fn focus_visible(focus: &FocusHandle, window: &Window, cx: &App) -> bool {
    focus.is_focused(window) && by_keyboard(cx)
}

/// What Tab brought the focus to last: none once the pointer is used where [`watch_pointer`] keeps it, which takes the
/// ring too, or a key with the focus elsewhere. [`focus_visible`] is also of what has the focus on its own, as the first
/// button of a viewer the keys opened.
#[cfg(feature = "canary")]
#[derive(Default)]
struct TabbedTo(Option<gpui::WeakFocusHandle>);

#[cfg(feature = "canary")]
impl Global for TabbedTo {}

/// Whether Tab brought the focus to what has it.
#[cfg(feature = "canary")]
pub(super) fn tabbed_to_focus(window: &Window, cx: &App) -> bool {
    let to = cx.try_global::<TabbedTo>().and_then(|to| to.0.as_ref());
    to.is_some_and(|to| window.focused(cx).is_some_and(|focus| *to == focus))
}

/// Whether the last thing pressed was a key.
pub(super) fn by_keyboard(cx: &App) -> bool {
    cx.try_global::<LastInput>() == Some(&LastInput::Keyboard)
}

/// The ring around a control within `bounds`, with corners of `radii`: its outer edge and its corners.
fn ring(bounds: Bounds<Pixels>, radii: Corners<Pixels>) -> (Bounds<Pixels>, Corners<Pixels>) {
    ring_out(bounds, radii, RING_WIDTH)
}

/// A ring whose outer edge is `out` outside a control within `bounds`, with corners of `radii`.
fn ring_out(bounds: Bounds<Pixels>, radii: Corners<Pixels>, out: f32) -> (Bounds<Pixels>, Corners<Pixels>) {
    let grow = |radius: Pixels| {
        if radius > px(0.) { radius + px(out) } else { radius }
    };
    let corners = Corners {
        top_left: grow(radii.top_left),
        top_right: grow(radii.top_right),
        bottom_right: grow(radii.bottom_right),
        bottom_left: grow(radii.bottom_left),
    };
    (bounds.dilate(px(out)), corners)
}

/// Chromium's ring for `outline: 1px auto` `offset` off a control, in gasho-web's base style's color
/// (`outline-ring/50`): the outline's color 2px wide from `offset - 1` out, over a white ring from `offset` to
/// `offset + 2` out. A checkbox is 2px off ([`CHECKBOX_OFFSET`]), a button 0. Each as drawn in turn: its outer edge,
/// its corners and its color, 2px wide inward.
fn browser_outline(
    bounds: Bounds<Pixels>,
    radii: Corners<Pixels>,
    color: Hsla,
    offset: f32,
) -> [(Bounds<Pixels>, Corners<Pixels>, Hsla); 2] {
    let at = |out: f32, color: Hsla| {
        let (edge, corners) = ring_out(bounds, radii, out);
        (edge, corners, color)
    };
    [at(offset + 2., gpui::white()), at(offset + 1., color)]
}

/// How far Chromium's ring is off a checkbox.
const CHECKBOX_OFFSET: f32 = 2.;

/// The ring around a link the keys brought the focus to, as drawn on `lines`: the box of its text on each line it is
/// on, in order. In gasho-web's card (`focus-visible:ring-2 focus-visible:ring-ring rounded-sm`), around the link as
/// one box cut where its lines break (`box-decoration-break: slice`): open at the end of a line it goes on from and at
/// the start of the line it goes on to. Elsewhere (`outline`), Chromium's ring for an `<a>` with no ring of its own,
/// right on its edge, around each line.
pub(super) fn link_ring(lines: &[Bounds<Pixels>], outline: bool) -> Vec<PaintQuad> {
    if outline {
        let color = alpha(RING(), 0x80).into();
        return (lines.iter())
            .flat_map(|line| browser_outline(*line, Corners::default(), color, 0.))
            .map(|(edge, corners, color)| {
                quad(
                    edge,
                    corners,
                    transparent_black(),
                    px(RING_WIDTH),
                    color,
                    BorderStyle::Solid,
                )
            })
            .collect();
    }
    let width = px(RING_WIDTH);
    let last = lines.len().saturating_sub(1);
    (lines.iter().enumerate())
        .map(|(i, line)| {
            let (starts, ends) = (i == 0, i == last);
            let side = |closed: bool| if closed { width } else { px(0.) };
            let corner = |closed: bool| if closed { px(RADIUS_SM + RING_WIDTH) } else { px(0.) };
            let edge = Bounds::from_corners(
                point(line.left() - side(starts), line.top() - width),
                point(line.right() + side(ends), line.bottom() + width),
            );
            let corners = Corners {
                top_left: corner(starts),
                top_right: corner(ends),
                bottom_right: corner(ends),
                bottom_left: corner(starts),
            };
            let sides = Edges {
                top: width,
                right: side(ends),
                bottom: width,
                left: side(starts),
            };
            quad(edge, corners, transparent_black(), sides, RING(), BorderStyle::Solid)
        })
        .collect()
}

/// Draws [`link_ring`].
pub(super) fn paint_link_ring(lines: &[Bounds<Pixels>], outline: bool, window: &mut Window) {
    let rings = link_ring(lines, outline);
    #[cfg(test)]
    if let Some(ring) = rings.last() {
        drawn::count(ring.border_color, outline);
    }
    for ring in rings {
        window.paint_quad(ring);
    }
}

/// A control with the ring around it while the keyboard brought it the focus ([`FocusRingExt::focus_ring`]).
pub(super) struct Ringed<E> {
    element: Option<E>,
    focus: Option<FocusHandle>,
    color: Hsla,
    /// Chromium's own ring ([`browser_outline`]) in place of gasho-web's, this far off the control.
    outline: Option<f32>,
    /// Inside the control's edge (`ring-inset`), not outside it.
    inset: bool,
    /// While the focus is anywhere in the element ([`Ringed::around`]), not on it alone.
    around: bool,
}

/// gasho-web's `focus-visible:ring-2 focus-visible:ring-ring/50`.
pub(super) trait FocusRingExt: Styled + IntoElement + Sized {
    /// The control with the ring around it while `focus` has the focus and the keyboard brought it there; with no
    /// `focus`, as it is.
    fn focus_ring(self, focus: Option<&FocusHandle>) -> Ringed<Self> {
        Ringed {
            element: Some(self),
            focus: focus.cloned(),
            color: alpha(RING(), 0x80).into(),
            outline: None,
            inset: false,
            around: false,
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

    /// Chromium's ring for the outline of a control the browser draws itself (a checkbox), in place of the ring.
    pub(super) fn browser_outline(mut self) -> Self {
        self.outline = Some(CHECKBOX_OFFSET);
        self
    }

    /// The ring inside the control's edge (`focus-visible:ring-inset`).
    pub(super) fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    /// The ring of a control of egpui's inside, whose focus is its own: while the focus is anywhere in the element.
    pub(super) fn around(mut self) -> Self {
        self.around = true;
        self
    }

    /// Chromium's ring for the outline of a `<button>` with no ring of its own (`outline: auto`, right on its edge),
    /// in place of the ring.
    pub(super) fn button_outline(mut self) -> Self {
        self.outline = Some(0.);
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
        if self.focus.as_ref().is_some_and(|focus| {
            focus_visible(focus, window, cx) || (self.around && by_keyboard(cx) && focus.contains_focused(window, cx))
        }) {
            let radii = Corners {
                top_left: radii.top_left.unwrap_or_default(),
                top_right: radii.top_right.unwrap_or_default(),
                bottom_right: radii.bottom_right.unwrap_or_default(),
                bottom_left: radii.bottom_left.unwrap_or_default(),
            }
            .to_pixels(window.rem_size())
            // Of a circle (`rounded_full`), as gpui draws the control itself: a quad with larger ones is not drawn.
            .clamp_radii_for_quad_size(bounds.size);
            #[cfg(test)]
            drawn::count(self.color, self.outline.is_some());
            let rings = if let Some(offset) = self.outline {
                browser_outline(bounds, radii, self.color, offset).to_vec()
            } else if self.inset {
                vec![(bounds, radii, self.color)]
            } else {
                let (outer, corners) = ring(bounds, radii);
                vec![(outer, corners, self.color)]
            };
            for (outer, corners, color) in rings {
                #[cfg(test)]
                drawn::rounded(corners);
                window.paint_quad(quad(
                    outer,
                    corners,
                    transparent_black(),
                    px(RING_WIDTH),
                    color,
                    BorderStyle::Solid,
                ));
            }
        }
    }
}

/// How many rings were drawn, and in what color and how round the last: the tests' measure of them.
#[cfg(test)]
pub(super) mod drawn {
    use std::cell::Cell;

    use gpui::{Corners, Hsla, Pixels};

    thread_local! {
        static TIMES: Cell<usize> = const { Cell::new(0) };
        static LAST: Cell<Option<Hsla>> = const { Cell::new(None) };
        static OUTLINE: Cell<bool> = const { Cell::new(false) };
        static CORNERS: Cell<Option<Corners<Pixels>>> = const { Cell::new(None) };
    }

    pub(super) fn count(color: Hsla, outline: bool) {
        OUTLINE.set(outline);
        TIMES.set(TIMES.get() + 1);
        LAST.set(Some(color));
    }

    pub(super) fn rounded(corners: Corners<Pixels>) {
        CORNERS.set(Some(corners));
    }

    pub(in crate::ui) fn last_corners() -> Option<Corners<Pixels>> {
        CORNERS.get()
    }

    pub(in crate::ui) fn times() -> usize {
        TIMES.get()
    }

    // Read by the home's tests, which run on Linux only.
    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn last() -> Option<Hsla> {
        LAST.get()
    }

    /// Whether the last was Chromium's ring of a checkbox.
    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn last_outline() -> bool {
        OUTLINE.get()
    }
}

#[cfg(test)]
mod tests {
    use gpui::prelude::FluentBuilder;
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

    // Chromium's ring round a focused checkbox of gasho-web, as read off its screen (2 pixels to a CSS pixel): from the
    // box out, 1px of the background, 1px of `ring/50` over it (#434343), 1px of it over white (#b9b9b9), 1px of white.
    #[test]
    fn a_checkbox_has_chromiums_ring_its_color_over_white() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(16.), px(16.)));
        let color = alpha(RING(), 0x80).into();
        let [white, ring] = browser_outline(bounds, Corners::all(px(4.)), color, CHECKBOX_OFFSET);
        assert_eq!(
            white,
            (
                Bounds::new(point(px(6.), px(16.)), size(px(24.), px(24.))),
                Corners::all(px(8.)),
                gpui::white()
            )
        );
        assert_eq!(
            ring,
            (
                Bounds::new(point(px(7.), px(17.)), size(px(22.), px(22.))),
                Corners::all(px(7.)),
                color
            )
        );
    }
    // Chromium's ring round a focused session card of gasho-web's home (a `<button>`), as read off its screen: from the
    // card's edge in, 1px of `ring/50` over the card (#424242); out, 1px of it over white (#b9b9b9), 1px of white.
    #[test]
    fn a_button_has_chromiums_ring_right_on_its_edge() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(100.), px(40.)));
        let color = alpha(RING(), 0x80).into();
        let [white, ring] = browser_outline(bounds, Corners::all(px(12.)), color, 0.);
        assert_eq!(white.0, Bounds::new(point(px(8.), px(18.)), size(px(104.), px(44.))));
        assert_eq!(white.1, Corners::all(px(14.)));
        assert_eq!(ring.0, Bounds::new(point(px(9.), px(19.)), size(px(102.), px(42.))));
        assert_eq!(ring.1, Corners::all(px(13.)));
    }

    // gasho-web's card's link, broken over two lines: its ring (`ring-2`, 2px out, round as `rounded-sm` and the ring)
    // goes round it as one box cut at the break, closed at its start on the first line and at its end on the last.
    #[test]
    fn a_link_broken_over_lines_is_ringed_as_one_box_cut_at_the_break() {
        let lines = [
            Bounds::from_corners(point(px(300.), px(10.)), point(px(400.), px(27.))),
            Bounds::from_corners(point(px(0.), px(34.)), point(px(50.), px(51.))),
        ];
        let rings = link_ring(&lines, false);
        let [first, last] = rings.as_slice() else {
            panic!("a ring on each line: {}", rings.len());
        };
        let (width, round) = (px(2.), px(8.));
        assert_eq!(
            first.bounds,
            Bounds::from_corners(point(px(298.), px(8.)), point(px(400.), px(29.)))
        );
        assert_eq!(
            first.border_widths,
            Edges {
                top: width,
                right: px(0.),
                bottom: width,
                left: width
            }
        );
        assert_eq!(
            (first.corner_radii.top_left, first.corner_radii.top_right),
            (round, px(0.))
        );
        assert_eq!(
            last.bounds,
            Bounds::from_corners(point(px(0.), px(32.)), point(px(52.), px(53.)))
        );
        assert_eq!(
            last.border_widths,
            Edges {
                top: width,
                right: width,
                bottom: width,
                left: px(0.)
            }
        );
        assert_eq!(
            (last.corner_radii.bottom_left, last.corner_radii.bottom_right),
            (px(0.), round)
        );
        assert_eq!(first.border_color, Hsla::from(RING()));

        let one = link_ring(&lines[..1], false);
        assert_eq!(one[0].border_widths, Edges::all(width), "closed all round on one line");
        assert_eq!(one[0].corner_radii, Corners::all(round));
    }

    // Chromium's ring for an `<a>` with no ring of its own: as a `<button>`'s, right on its edge, around each line.
    #[test]
    fn a_link_of_plain_text_has_chromiums_ring_around_each_line() {
        let lines = [
            Bounds::from_corners(point(px(300.), px(10.)), point(px(400.), px(27.))),
            Bounds::from_corners(point(px(0.), px(34.)), point(px(50.), px(51.))),
        ];
        let rings = link_ring(&lines, true);
        let color: Hsla = alpha(RING(), 0x80).into();
        let edges: Vec<_> = rings.iter().map(|ring| (ring.bounds, ring.border_color)).collect();
        assert_eq!(
            edges,
            [
                (lines[0].dilate(px(2.)), gpui::white()),
                (lines[0].dilate(px(1.)), color),
                (lines[1].dilate(px(2.)), gpui::white()),
                (lines[1].dilate(px(1.)), color),
            ]
        );
    }

    struct Button {
        focus: FocusHandle,
        radius: Pixels,
        /// Nothing under it is pressed with it, as under a dialog or a menu.
        over: bool,
    }

    impl Render for Button {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            watch_input(div()).size_full().p_10().child(
                div()
                    .id("button")
                    .debug_selector(|| "button".into())
                    .size_20()
                    .rounded(self.radius)
                    .track_focus(&self.focus)
                    .focus_ring(Some(&self.focus))
                    .when(self.over, |button| watch_pointer(button).occlude()),
            )
        }
    }

    #[test]
    fn the_ring_shows_where_the_keyboard_brought_the_focus_and_not_a_click() {
        rings_by_the_keyboard_alone(false);
    }

    #[test]
    fn a_click_in_what_is_over_the_rest_is_one_too() {
        rings_by_the_keyboard_alone(true);
    }

    fn rings_by_the_keyboard_alone(over: bool) {
        let mut app = TestAppContext::single();
        let (button, cx) = app.add_window_view(|_, cx| Button {
            focus: cx.focus_handle(),
            radius: px(10.),
            over,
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

    // `rounded_full` is a radius of 9999px, which gpui cuts to the control's own as it draws it: a ring with corners
    // larger than itself is not seen.
    #[test]
    fn the_ring_of_a_round_button_is_as_round_as_the_button_is_drawn() {
        let mut app = TestAppContext::single();
        let (button, cx) = app.add_window_view(|_, cx| Button {
            focus: cx.focus_handle(),
            radius: px(9999.),
            over: false,
        });
        cx.update(|window, cx| window.focus(&button.read(cx).focus.clone(), cx));
        // Heard only with the focus in the window.
        cx.simulate_keystrokes("tab");
        cx.update(|_, cx| cx.notify(button.entity_id()));
        let size = cx.debug_bounds("button").expect("drawn").size;
        assert_eq!(drawn::last_corners(), Some(Corners::all(size.height / 2. + px(2.))));
    }
}
