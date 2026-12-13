//! gasho-web's search box (`IOSSearchBar`, `components/ui/ios-search-bar.tsx`): a round box whose border lights while
//! it has the focus, with a magnifier that lights with it, and a clear button that comes in once something is typed.
//! Esc clears what was typed, then leaves the box: the screen that holds the field does so, as it takes the window's
//! keys.

use std::rc::Rc;

use gasho_gpui::motion::{Tween, ease};
use gpui::{App, ClickEvent, ElementId, Entity, Focusable, Transformation, Window, div, prelude::*, px, relative, rgb};

use super::anim::{FocusAlong, HoverColorsExt, Timing, TransitionExt, Way, focus_along, mix_oklab, presence};
use super::icons::icon;
use super::input::TextInput;
use super::theme::{FOREGROUND, MUTED_FG, RADIUS_LG, SURFACE, SURFACE_HOVER, SURFACE_RAISED, border, border_hover};

/// The box's shape: its height, its corners and the room inside its ends, which a screen may set (`className`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct BarShape {
    height: f32,
    /// Its corners' radius; none for round ends (`rounded-full`).
    radius: Option<f32>,
    pad: f32,
}

impl BarShape {
    /// Its own: `h-9 rounded-full px-3`.
    pub(super) const ROUND: Self = Self {
        height: 36.,
        radius: None,
        pad: 12.,
    };

    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "4rtofl/Gasho.GPUI#384 の Beta 機能の画面が使う")
    )]
    /// The 「Beta 機能」 screen's on a wide window: `rounded-lg px-2.5 h-[30px]`.
    pub(super) const LIST: Self = Self {
        height: 30.,
        radius: Some(RADIUS_LG),
        pad: 10.,
    };

    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "4rtofl/Gasho.GPUI#384 の Beta 機能の画面が使う")
    )]
    /// …and on a narrow one: `rounded-lg px-2.5 h-9`.
    pub(super) const LIST_NARROW: Self = Self {
        height: 36.,
        ..Self::LIST
    };
}

/// The search box of `input` (made with [`TextInput::search`]), `on_clear` clearing it from its clear button and giving
/// it the focus.
pub(super) fn search_bar(
    id: impl Into<ElementId>,
    input: &Entity<TextInput>,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> FocusAlong {
    shaped_search_bar(id, input, BarShape::ROUND, on_clear, cx)
}

/// [`search_bar`] in `shape`.
pub(super) fn shaped_search_bar(
    id: impl Into<ElementId>,
    input: &Entity<TextInput>,
    shape: BarShape,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> FocusAlong {
    let typed = !input.read(cx).text().is_empty();
    let focus = input.read(cx).focus_handle(cx);
    let input = input.clone();
    let on_clear = Rc::new(on_clear);
    // `transition-colors duration-200`: the border and the background, on focus and under the pointer.
    focus_along(id, focus, Tween::TRANSITION.lasting(200), move |focused, lit| {
        div()
            .id("bar")
            .debug_selector(|| "search-bar".into())
            .flex()
            .h(px(shape.height))
            .w_full()
            .items_center()
            .map(|bar| match shape.radius {
                Some(radius) => bar.rounded(px(radius)),
                None => bar.rounded_full(),
            })
            .border_1()
            .px(px(shape.pad))
            .hover_along(move |bar, hovered| {
                let rest = mix_oklab(border().into(), border_hover().into(), hovered);
                let (border, bg) = (
                    mix_oklab(rest, border_hover().into(), lit),
                    mix_oklab(rgb(SURFACE).into(), rgb(SURFACE_RAISED).into(), lit),
                );
                #[cfg(test)]
                tests::BAR.set(Some(tests::Bar {
                    lit,
                    hovered,
                    border,
                    bg,
                }));
                bar.border_color(border)
                    .bg(bg)
                    .child(
                        div()
                            .debug_selector(|| "search-magnifier".into())
                            .mr_2()
                            .flex_none()
                            .with_transition(
                                "magnifier",
                                if focused { 1. } else { 0. },
                                Tween::TRANSITION,
                                |magnifier, lit| {
                                    let color = mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), lit);
                                    #[cfg(test)]
                                    tests::MAGNIFIER.set(Some((lit, color)));
                                    magnifier.child(icon("search", 16., color))
                                },
                            ),
                    )
                    .child(
                        div()
                            .debug_selector(|| "search-field".into())
                            .flex_1()
                            .min_w_0()
                            .child(input),
                    )
                    .child(clear(typed, on_clear))
            })
            .lasting(200)
            .into_any_element()
    })
}

/// What the clear button does as it is clicked.
type OnClear = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The clear button, shown while something is typed: in with its opacity and from 80% of its size over 0.15s, and out
/// the same way (framer-motion's `{ duration: 0.15 }`, by its curves for opacity and for scale).
fn clear(typed: bool, on_clear: OnClear) -> impl IntoElement + use<> {
    let way = |from: f32, ease| {
        let timing = Timing::Tween(Tween::new(150, ease));
        Way {
            from,
            to: 1.,
            gone: from,
            enter: timing,
            exit: timing,
        }
    };
    let ways = [way(0., ease::FRAMER_EASE_OUT), way(0.8, ease::FRAMER_EASE_IN_OUT)];
    presence("clear", typed.then_some(()), ways, move |_, [opacity, scale]| {
        #[cfg(test)]
        tests::CLEAR.set(Some((opacity, scale)));
        let on_clear = on_clear.clone();
        div()
            .id("clear")
            .debug_selector(|| "search-clear".into())
            .relative()
            .flex_none()
            .ml(px(6.))
            .size_5()
            .opacity(opacity)
            .cursor_pointer()
            .on_click(move |event, window, cx| on_clear(event, window, cx))
            .hover_along(move |button, hovered| {
                let off = (1. - scale) / 2.;
                button
                    .child(
                        div()
                            .debug_selector(|| "search-clear-face".into())
                            .absolute()
                            .inset(relative(off))
                            .rounded_full()
                            .bg(mix_oklab(
                                rgb(SURFACE_RAISED).into(),
                                rgb(SURFACE_HOVER).into(),
                                hovered,
                            )),
                    )
                    .child(
                        div().absolute().inset_0().flex().items_center().justify_center().child(
                            icon(
                                "x",
                                12.,
                                mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), hovered),
                            )
                            .with_transformation(Transformation::scale(gpui::size(scale, scale))),
                        ),
                    )
            })
            .into_any_element()
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use gasho_gpui::motion::CubicBezier;
    use gpui::{Bounds, Context, Hsla, Modifiers, Pixels, Render, TestAppContext, VisualTestContext};

    use super::*;

    /// The box as drawn last: how far its colors are along to those with the focus and to those under the pointer,
    /// and its border and background.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Bar {
        pub(super) lit: f32,
        pub(super) hovered: f32,
        pub(super) border: Hsla,
        pub(super) bg: Hsla,
    }

    thread_local! {
        pub(super) static BAR: Cell<Option<Bar>> = const { Cell::new(None) };
        /// The magnifier drawn last: how far it is along to its color with the focus, and its color.
        pub(super) static MAGNIFIER: Cell<Option<(f32, Hsla)>> = const { Cell::new(None) };
        /// The clear button drawn last: its opacity and scale.
        pub(super) static CLEAR: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    struct Field {
        input: Entity<TextInput>,
        shape: BarShape,
    }

    impl Render for Field {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let on_clear = cx.listener(|this, _, window, cx| {
                this.input.update(cx, |input, cx| input.set_text("", cx));
                window.focus(&this.input.read(cx).focus_handle(cx), cx);
            });
            div().p_10().child(div().w(px(300.)).child(shaped_search_bar(
                "search",
                &self.input,
                self.shape,
                on_clear,
                cx,
            )))
        }
    }

    fn field(app: &mut TestAppContext) -> (Entity<Field>, &mut VisualTestContext) {
        shaped_field(app, BarShape::ROUND)
    }

    fn shaped_field(app: &mut TestAppContext, shape: BarShape) -> (Entity<Field>, &mut VisualTestContext) {
        let (field, cx) = app.add_window_view(|_, cx| Field {
            input: cx.new(|cx| TextInput::new(false, "", "設定を探す", cx).search()),
            shape,
        });
        redraw(&field, cx);
        (field, cx)
    }

    fn redraw(field: &Entity<Field>, cx: &mut VisualTestContext) {
        BAR.set(None);
        MAGNIFIER.set(None);
        CLEAR.set(None);
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    fn typed(field: &Entity<Field>, text: &str, cx: &mut VisualTestContext) {
        field.update(cx, |field, cx| {
            field.input.update(cx, |input, cx| input.set_text(text, cx))
        });
        redraw(field, cx);
    }

    fn color(hex: u32) -> Hsla {
        rgb(hex).into()
    }

    /// Moves the window's clock on by `millis`, and draws the field again.
    fn after(millis: u64, field: &Entity<Field>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(MS * millis as u32);
        redraw(field, cx);
    }

    /// Asserts that `along` is where a move by `ease` over `millis` is `elapsed` ms after it set off.
    fn on_its_way(along: f32, elapsed: u64, ease: CubicBezier, millis: u64) {
        let want = ease.at(elapsed as f32 / millis as f32);
        assert!((along - want).abs() < 1e-4, "{along}, not {want}, {elapsed}ms in");
        assert!(0. < along && along < 1., "{along}: not partway");
    }

    // `relative flex h-9 w-full items-center rounded-full border px-3`, a `mr-2 size-4` magnifier, a `text-sm` field
    // and a `ml-1.5 size-5` clear button.
    #[gpui::test]
    fn the_box_holds_the_magnifier_the_field_and_the_clear_button_in_its_room(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        let bar = bounds(cx, "search-bar");
        assert_eq!(bar.size, gpui::size(px(300.), px(36.)));
        let magnifier = bounds(cx, "search-magnifier");
        assert_eq!(magnifier.size, gpui::size(px(16.), px(16.)));
        assert_eq!(magnifier.origin, bar.origin + gpui::point(px(13.), px(10.)));
        let text = bounds(cx, "search-field");
        assert_eq!((text.left() - magnifier.right(), text.size.height), (px(8.), px(20.)));
        assert_eq!(text.right(), bar.right() - px(13.));
        assert_eq!(CLEAR.get(), None, "no clear button with nothing typed");
        typed(&field, "通知", cx);
        after(150, &field, cx);
        let (text, clear) = (bounds(cx, "search-field"), bounds(cx, "search-clear"));
        assert_eq!(clear.size, gpui::size(px(20.), px(20.)));
        assert_eq!(
            (clear.left() - text.right(), bar.right() - clear.right()),
            (px(6.), px(13.))
        );
        assert_eq!(bounds(cx, "search-clear-face"), clear);
    }

    // The 「Beta 機能」 screen's `rounded-lg px-2.5`, `h-[30px]` on a wide window and `h-9` on a narrow one.
    #[gpui::test]
    fn a_screen_s_shape_sets_the_box_s_height_and_the_room_inside_its_ends(app: &mut TestAppContext) {
        for (shape, height) in [(BarShape::LIST, 30.), (BarShape::LIST_NARROW, 36.)] {
            let (_, cx) = shaped_field(app, shape);
            let (bar, magnifier) = (bounds(cx, "search-bar"), bounds(cx, "search-magnifier"));
            assert_eq!(bar.size, gpui::size(px(300.), px(height)));
            assert_eq!(magnifier.left() - bar.left(), px(1. + 10.), "{shape:?}");
            assert_eq!(magnifier.center().y, bar.center().y, "{shape:?}");
            assert_eq!(bar.right() - bounds(cx, "search-field").right(), px(11.), "{shape:?}");
        }
        assert_eq!(BarShape::LIST.radius, Some(RADIUS_LG), "rounded-lg");
        assert_eq!(BarShape::ROUND.radius, None, "rounded-full");
    }

    // `transition-colors duration-200` from `border-border bg-surface` to `border-border-hover bg-surface-raised`, the
    // magnifier by `transition-colors` from `text-muted-foreground` to `text-foreground`.
    #[gpui::test]
    fn the_box_lights_over_200ms_as_it_takes_the_focus_and_its_magnifier_over_150ms(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        let bar = BAR.get().expect("drawn");
        assert_eq!((bar.border, bar.bg), (border().into(), color(SURFACE)));
        assert_eq!(MAGNIFIER.get().expect("drawn").1, color(MUTED_FG));
        let handle = field.read_with(cx, |field, cx| field.input.read(cx).focus_handle(cx));
        for (focused, ends) in [
            (true, (border_hover().into(), color(SURFACE_RAISED), color(FOREGROUND))),
            (false, (border().into(), color(SURFACE), color(MUTED_FG))),
        ] {
            cx.update(|window, cx| {
                if focused {
                    window.focus(&handle, cx)
                } else {
                    window.blur(cx)
                }
            });
            redraw(&field, cx);
            after(70, &field, cx);
            let (bar, magnifier) = (BAR.get().expect("drawn"), MAGNIFIER.get().expect("drawn"));
            let toward = |along: f32| if focused { along } else { 1. - along };
            on_its_way(toward(bar.lit), 70, ease::TAILWIND, 200);
            on_its_way(toward(magnifier.0), 70, ease::TAILWIND, 150);
            after(130, &field, cx);
            let (bar, magnifier) = (BAR.get().expect("drawn"), MAGNIFIER.get().expect("drawn"));
            assert_eq!((bar.border, bar.bg, magnifier.1), ends, "focused: {focused}");
        }
    }

    // `hover:border-border-hover` while it has not the focus, over the same `transition-colors duration-200`.
    #[gpui::test]
    fn under_the_pointer_its_border_lights_over_200ms(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        let over = bounds(cx, "search-bar").center();
        cx.simulate_mouse_move(over, None, Modifiers::none());
        redraw(&field, cx);
        after(70, &field, cx);
        let bar = BAR.get().expect("drawn");
        on_its_way(bar.hovered, 70, ease::TAILWIND, 200);
        after(130, &field, cx);
        let bar = BAR.get().expect("drawn");
        assert_eq!((bar.border, bar.bg), (border_hover().into(), color(SURFACE)));
    }

    // framer-motion's `{ opacity: 0, scale: 0.8 }` to `{ opacity: 1, scale: 1 }` and back over `{ duration: 0.15 }`.
    #[gpui::test]
    fn the_clear_button_comes_in_as_something_is_typed_and_clears_it_and_goes(app: &mut TestAppContext) {
        let (field, cx) = field(app);
        typed(&field, "通知", cx);
        assert_eq!(CLEAR.get(), Some((0., 0.8)), "as it sets off");
        after(60, &field, cx);
        let (opacity, scale) = CLEAR.get().expect("drawn");
        on_its_way(opacity, 60, ease::FRAMER_EASE_OUT, 150);
        on_its_way((scale - 0.8) / 0.2, 60, ease::FRAMER_EASE_IN_OUT, 150);
        let face = bounds(cx, "search-clear-face");
        // Laid out to the whole pixel.
        assert!(
            (f32::from(face.size.width) - 20. * scale).abs() <= 1.,
            "{face:?} at {scale}"
        );
        after(90, &field, cx);
        assert_eq!(CLEAR.get(), Some((1., 1.)));

        let clear = bounds(cx, "search-clear").center();
        cx.simulate_click(clear, Modifiers::none());
        redraw(&field, cx);
        assert_eq!(
            field.read_with(cx, |field, cx| field.input.read(cx).text().to_owned()),
            ""
        );
        let handle = field.read_with(cx, |field, cx| field.input.read(cx).focus_handle(cx));
        assert!(
            cx.update(|window, _| handle.is_focused(window)),
            "the focus is back in the field"
        );
        after(60, &field, cx);
        let (opacity, scale) = CLEAR.get().expect("it goes as it came");
        on_its_way(1. - opacity, 60, ease::FRAMER_EASE_OUT, 150);
        on_its_way((1. - scale) / 0.2, 60, ease::FRAMER_EASE_IN_OUT, 150);
        after(90, &field, cx);
        redraw(&field, cx);
        assert_eq!(CLEAR.get(), None);
    }
}
