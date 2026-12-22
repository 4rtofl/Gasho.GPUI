// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The lists that open from the buttons of the message box (the models, the effort levels, the tools and the "＋" menu),
//! placed by their button as gasho-web places them: on the side with the room for them, within the window, and scrolled
//! where they do not fit.

use gpui::{AnyElement, App, IntoElement, MouseDownEvent, RenderOnce, ScrollHandle, Window, deferred, prelude::*, px};

use super::composer::picker_face;

/// Which side of its button a list opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Roomier,
    Over,
}

/// A list by the button that opened it: a child of an element the size of the button.
#[derive(IntoElement)]
pub(super) struct AnchoredList {
    id: &'static str,
    width: f32,
    rows: Vec<AnyElement>,
    on_out: Option<Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>>,
}

impl AnchoredList {
    pub(super) fn new(id: &'static str, _: Side, width: f32, _: &ScrollHandle, rows: Vec<AnyElement>) -> Self {
        Self {
            id,
            width,
            rows,
            on_out: None,
        }
    }

    pub(super) fn on_mouse_down_out(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_out = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for AnchoredList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let id = self.id;
        deferred(
            picker_face()
                .id(id)
                .debug_selector(move || id.into())
                .absolute()
                .bottom_full()
                .left_0()
                .mb_2()
                .w(px(self.width))
                .p(px(6.))
                .flex()
                .flex_col()
                .occlude()
                .when_some(self.on_out, |b, out| b.on_mouse_down_out(out))
                .children(self.rows),
        )
        .with_priority(1)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{
        Bounds, Context, Div, Pixels, Point, Render, Size, TestAppContext, VisualTestContext, div, point, size,
    };

    use super::*;

    /// A button 36px high at a place of the window, and its list, of `rows` rows 48px high.
    struct Holder {
        side: Side,
        button: Point<Pixels>,
        width: f32,
        rows: usize,
        scroll: ScrollHandle,
    }

    impl Render for Holder {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = |i: usize| -> Div {
                div()
                    .debug_selector(move || format!("row-{i}"))
                    .flex_none()
                    .w_full()
                    .h(px(48.))
            };
            let rows = (0..self.rows).map(|i| row(i).into_any_element()).collect();
            div().size_full().child(
                div()
                    .debug_selector(|| "button".into())
                    .absolute()
                    .left(self.button.x)
                    .top(self.button.y)
                    .w(px(80.))
                    .h(px(36.))
                    .child(AnchoredList::new("list", self.side, self.width, &self.scroll, rows)),
            )
        }
    }

    /// The list of `rows` rows opened on `side` of a button at `button`, in a window `viewport` large.
    fn opened(
        app: &mut TestAppContext,
        side: Side,
        viewport: Size<Pixels>,
        button: Point<Pixels>,
        width: f32,
        rows: usize,
    ) -> (Bounds<Pixels>, ScrollHandle, &mut VisualTestContext) {
        let scroll = ScrollHandle::new();
        let (holder, cx) = app.add_window_view({
            let scroll = scroll.clone();
            move |_, _| Holder {
                side,
                button,
                width,
                rows,
                scroll,
            }
        });
        cx.simulate_resize(viewport);
        // Drawn again, its bar has its room.
        for _ in 0..2 {
            holder.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        let list = cx.debug_bounds("list").expect("the list is drawn");
        (list, scroll, cx)
    }

    const LARGE: Size<Pixels> = size(px(1200.), px(900.));

    // gasho-web's `useAnchoredList`: `up = !(below >= 300 || below > above)`, `below` and `above` 16px short of the
    // window's edges; 8px from the button.
    #[test]
    fn a_list_opens_where_the_room_is_as_gasho_web_s_model_list_does() {
        let at = |y: f32, height: f32| {
            let mut app = TestAppContext::single();
            let button = point(px(100.), px(y));
            let (list, ..) = opened(&mut app, Side::Roomier, size(px(1200.), px(height)), button, 320., 3);
            assert_eq!((list.left(), list.size.width), (px(100.), px(320.)));
            if list.top() > button.y {
                assert_eq!(list.top(), px(y + 36. + 8.), "8px under the button at {y}");
                "under"
            } else {
                assert_eq!(list.bottom(), px(y - 8.), "8px over the button at {y}");
                "over"
            }
        };
        assert_eq!(at(100., 900.), "under");
        // 300px under it, though there is more over it.
        assert_eq!(at(548., 900.), "under");
        assert_eq!(at(549., 900.), "over");
        assert_eq!(at(800., 900.), "over");
        // Less than 300px on both sides: where there is more.
        assert_eq!(at(180., 480.), "under");
        assert_eq!(at(240., 480.), "over");
    }

    // `Math.max(120, Math.min(360, …))` and `Math.min(Math.max(margin, r.left), …)`.
    #[test]
    fn a_long_list_is_120_to_360_px_high_and_8_px_from_the_window_s_edges() {
        let mut app = TestAppContext::single();
        let (list, ..) = opened(&mut app, Side::Roomier, LARGE, point(px(1150.), px(800.)), 320., 12);
        assert_eq!(list.size.height, px(360.));
        assert_eq!((list.right(), list.bottom()), (px(1192.), px(792.)));

        let mut app = TestAppContext::single();
        let (list, ..) = opened(
            &mut app,
            Side::Roomier,
            size(px(300.), px(400.)),
            point(px(2.), px(300.)),
            320.,
            12,
        );
        assert_eq!((list.left(), list.right()), (px(8.), px(292.)));
        assert_eq!((list.top(), list.bottom()), (px(8.), px(292.)));

        let mut app = TestAppContext::single();
        let (list, ..) = opened(
            &mut app,
            Side::Roomier,
            size(px(1200.), px(200.)),
            point(px(100.), px(80.)),
            320.,
            12,
        );
        assert_eq!(list.size.height, px(120.));
    }

    // Radix's menus over their button (`side="top" sideOffset={8} collisionPadding={12}`), which flip under it.
    #[test]
    fn a_menu_opens_over_its_button_and_under_it_only_where_it_does_not_fit_over_it() {
        let at = |height: f32, y: f32| {
            let mut app = TestAppContext::single();
            let button = point(px(100.), px(y));
            opened(&mut app, Side::Over, size(px(1200.), px(height)), button, 258., 4).0
        };
        // Over it though there is more room under it.
        assert_eq!(at(900., 300.).bottom(), px(292.));
        assert_eq!(at(900., 100.).top(), px(144.));
        // On neither side: where there is more, kept 12px from the window's edge.
        let list = at(300., 170.);
        assert_eq!((list.top(), list.bottom()), (px(12.), px(162.)));
        let list = at(300., 80.);
        assert_eq!((list.top(), list.bottom()), (px(124.), px(288.)));
    }

    #[test]
    fn the_rows_that_do_not_fit_are_scrolled_to() {
        let mut app = TestAppContext::single();
        let (list, scroll, cx) = opened(&mut app, Side::Roomier, LARGE, point(px(100.), px(800.)), 320., 12);
        let last = cx.debug_bounds("row-11").expect("the last row is laid out");
        assert!(last.top() > list.bottom(), "{last:?} is out of {list:?}");
        // The rows give their bar its 6px.
        assert_eq!(last.right(), list.right() - px(1. + 6. + 6.));
        scroll.scroll_to_item(11);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let last = cx.debug_bounds("row-11").expect("the last row is drawn");
        assert!(last.bottom() <= list.bottom(), "{last:?} in {list:?}");
    }
}
