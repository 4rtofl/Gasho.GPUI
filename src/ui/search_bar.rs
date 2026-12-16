// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's search box (`IOSSearchBar`, `components/ui/ios-search-bar.tsx`): egpui's, around Gasho's own field. Its
//! box lights while the field has the focus, and a clear button comes in once something is typed. Esc clears what was
//! typed, then leaves the box: the screen that holds the field does so, as it takes the window's keys.

use std::rc::Rc;

use egpui::motion::{Easing, Tween};
use egpui::{IOSSearchBar, IOSSearchBarColors};
use gpui::{App, Context, ElementId, Entity, Focusable, Window, div, prelude::*, relative, transparent_black};

use super::input::TextInput;
use super::theme::{FOREGROUND, MUTED_FG, RADIUS_LG, SURFACE, SURFACE_RAISED, border, border_hover};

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

    /// The 「Beta 機能」 screen's on a wide window: `rounded-lg px-2.5 h-[30px]`.
    pub(super) const LIST: Self = Self {
        height: 30.,
        radius: Some(RADIUS_LG),
        pad: 10.,
    };

    /// The plugins screen's grid of cards: `h-10`, round.
    pub(super) const PLUGINS: Self = Self {
        height: 40.,
        ..Self::ROUND
    };

    /// …and on a narrow one: `rounded-lg px-2.5 h-9`.
    pub(super) const LIST_NARROW: Self = Self {
        height: 36.,
        ..Self::LIST
    };
}

/// What the clear button does, as `Context::listener` gives it.
type OnClear = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// The search box of a field ([`search_bar`]).
#[derive(IntoElement)]
pub(super) struct SearchBar {
    id: &'static str,
    input: Entity<TextInput>,
    shape: BarShape,
    on_clear: OnClear,
}

/// The search box of `input` (made with [`TextInput::search`]), `on_clear` clearing it from its clear button and giving
/// it the focus.
pub(super) fn search_bar(
    id: &'static str,
    input: &Entity<TextInput>,
    on_clear: impl Fn(&(), &mut Window, &mut App) + 'static,
) -> SearchBar {
    shaped_search_bar(id, input, BarShape::ROUND, on_clear)
}

/// [`search_bar`] in `shape`.
pub(super) fn shaped_search_bar(
    id: &'static str,
    input: &Entity<TextInput>,
    shape: BarShape,
    on_clear: impl Fn(&(), &mut Window, &mut App) + 'static,
) -> SearchBar {
    SearchBar {
        id,
        input: input.clone(),
        shape,
        on_clear: Rc::new(on_clear),
    }
}

impl RenderOnce for SearchBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            input,
            shape,
            on_clear,
        } = self;
        // One for each field and shape: the box is told both as it is made.
        let key = ElementId::NamedInteger(format!("{id}-{}", shape.height).into(), input.entity_id().as_u64());
        let bar = window.use_keyed_state(key, cx, move |window, cx| bar(input, shape, on_clear, window, cx));
        div().debug_selector(|| "search-bar".into()).w_full().child(bar)
    }
}

fn bar(
    input: Entity<TextInput>,
    shape: BarShape,
    on_clear: OnClear,
    window: &mut Window,
    cx: &mut Context<IOSSearchBar>,
) -> IOSSearchBar {
    let focus = input.focus_handle(cx);
    let typed = input.clone();
    IOSSearchBar::new(window, cx)
        .field(
            &focus,
            move |cx| !typed.read(cx).text().is_empty(),
            move |_, _| input.clone(),
        )
        // The clear button takes no focus: `on_clear` gives it to the field.
        .clear_focusable(false)
        .on_clear(move |window, cx| on_clear(&(), window, cx))
        .collapsed_width(relative(1.))
        .expanded_width(relative(1.))
        .hint(false)
        .metrics(move |m| {
            m.height = shape.height;
            m.radius = shape.radius;
            m.padding_x = shape.pad;
            m.icon_margin = 8.;
            m.text_size = 14.;
            m.line_height = 20.;
            m.focus_shadow = false;
        })
        .colors(colors)
        .motion(|m| m.clear_scale = Tween::new(0.15, Easing::EASE_IN_OUT))
}

fn colors(c: &mut IOSSearchBarColors) {
    c.background = SURFACE().into();
    c.background_focused = SURFACE_RAISED().into();
    c.border = border().into();
    c.border_hover = border_hover().into();
    c.border_focused = border_hover().into();
    c.icon = MUTED_FG().into();
    c.icon_focused = FOREGROUND().into();
    c.field_outline = transparent_black();
    c.clear_icon = MUTED_FG().into();
    c.clear_icon_hover = FOREGROUND().into();
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, Modifiers, Pixels, Render, TestAppContext, VisualTestContext, point, px, size};

    use super::*;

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
            div().p_10().child(
                div()
                    .w(px(300.))
                    .child(shaped_search_bar("search", &self.input, self.shape, on_clear)),
            )
        }
    }

    fn field(shape: BarShape, app: &mut TestAppContext) -> (Entity<Field>, &mut VisualTestContext) {
        let (field, cx) = app.add_window_view(|_, cx| Field {
            input: cx.new(|cx| TextInput::new(false, "", "設定を探す", cx).search()),
            shape,
        });
        cx.run_until_parked();
        (field, cx)
    }

    fn bar_bounds(cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.debug_bounds("search-bar").expect("the box is drawn")
    }

    #[gpui::test]
    fn a_screen_s_shape_sets_the_box_s_height(app: &mut TestAppContext) {
        for (shape, height) in [(BarShape::ROUND, 36.), (BarShape::LIST, 30.), (BarShape::PLUGINS, 40.)] {
            let (_, cx) = field(shape, app);
            assert_eq!(bar_bounds(cx).size, size(px(300.), px(height)), "{shape:?}");
        }
    }

    #[gpui::test]
    fn its_clear_button_empties_the_field_and_leaves_it_the_focus(app: &mut TestAppContext) {
        let (field, cx) = field(BarShape::ROUND, app);
        field.update(cx, |field, cx| {
            field.input.update(cx, |input, cx| input.set_text("通知", cx));
            cx.notify();
        });
        cx.run_until_parked();
        // The button's 20px, inside the border and the box's padding.
        let bar = bar_bounds(cx);
        cx.simulate_click(
            point(bar.right() - px(1. + 12. + 10.), bar.center().y),
            Modifiers::none(),
        );
        cx.run_until_parked();
        assert_eq!(
            field.read_with(cx, |field, cx| field.input.read(cx).text().to_owned()),
            ""
        );
        let focus = field.read_with(cx, |field, cx| field.input.read(cx).focus_handle(cx));
        assert!(
            cx.update(|window, _| focus.is_focused(window)),
            "the focus is in the field"
        );
    }
}
