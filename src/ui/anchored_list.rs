// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The lists that open from the buttons of the message box (the models, the effort levels, the tools and the "＋" menu),
//! placed by their button as gasho-web places them: on the side with the room for them, within the window, and scrolled
//! where they do not fit.

use crate::ui::touch::ScrollsDown as _;
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, IntoElement, MouseDownEvent, Pixels, RenderOnce, ScrollHandle, Size,
    Window, canvas, div, point, prelude::*, px, relative, size,
};

use super::composer::picker_face;
use super::scrollbar::ScrollbarsExt as _;

/// How far a list is from its button.
const GAP: Pixels = px(8.);
const RADIUS: f32 = 16.;

/// Which side of its button a list opens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// gasho-web's `useAnchoredList` (`components/ui/prompt-input.tsx`): under the button where there are 300px for it,
    /// or more than over it, else over it; 120 to 360px high, and 8px from the window's edges.
    Roomier,
    /// A menu of Radix's with `side="top"` and `collisionPadding={12}` (`components/session-controls.tsx`): over the
    /// button where it fits, else under it. Where it fits on neither side, gasho-web's goes out of the window; here it
    /// is as high as the larger room and scrolls.
    Over,
}

/// Where a list goes by its button, once its height is known.
#[derive(Clone, Copy, Debug)]
struct Room {
    left: Pixels,
    width: Pixels,
    max_height: Pixels,
    /// How high a list may be over the button, and under it.
    over: Pixels,
    under: Pixels,
}

impl Side {
    /// The room for a list `width` wide by the button drawn at `button`, in a window `viewport` large.
    fn room(self, button: Bounds<Pixels>, viewport: Size<Pixels>, width: Pixels) -> Room {
        let edge = match self {
            Self::Roomier => px(8.),
            Self::Over => px(12.),
        };
        let over = button.top() - GAP - edge;
        let under = viewport.height - button.bottom() - GAP - edge;
        let width = width.min(viewport.width - edge * 2.);
        let room = Room {
            left: button.left().min(viewport.width - width - edge).max(edge),
            width,
            max_height: over.max(under).max(px(0.)),
            over,
            under,
        };
        match self {
            Self::Roomier => {
                let side = if self.opens_over(&room, px(0.)) { over } else { under };
                Room {
                    max_height: side.clamp(px(120.), px(360.)),
                    ..room
                }
            }
            Self::Over => room,
        }
    }

    /// Whether a list `height` high opens over its button.
    fn opens_over(self, room: &Room, height: Pixels) -> bool {
        match self {
            Self::Roomier => room.under < px(300.) && room.under <= room.over,
            Self::Over => height <= room.over,
        }
    }
}

/// How a list is drawn while it comes or goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub(super) opacity: f32,
    /// Its size, about its corner at the button.
    pub(super) scale: f32,
    /// How much nearer to the button it is than at rest.
    pub(super) nearer: f32,
}

impl Look {
    const AT_REST: Self = Self {
        opacity: 1.,
        scale: 1.,
        nearer: 0.,
    };
}

type OnOut = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// A list by the button that opened it: a child of an element the size of the button. Its rows are `w_full()`: where
/// they scroll, the bar takes its room from them.
#[derive(IntoElement)]
pub(super) struct AnchoredList {
    id: &'static str,
    side: Side,
    width: f32,
    scroll: ScrollHandle,
    rows: Vec<AnyElement>,
    look: Look,
    priority: usize,
    on_out: Option<OnOut>,
}

impl AnchoredList {
    /// `id` is its debug selector too. `width` is that of its face, its border inside it.
    pub(super) fn new(id: &'static str, side: Side, width: f32, scroll: &ScrollHandle, rows: Vec<AnyElement>) -> Self {
        Self {
            id,
            side,
            width,
            scroll: scroll.clone(),
            rows,
            look: Look::AT_REST,
            priority: 1,
            on_out: None,
        }
    }

    pub(super) fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Where it is drawn among what is deferred, rather than with the popovers (1).
    #[cfg(feature = "canary")]
    pub(super) fn priority(mut self, priority: usize) -> Self {
        self.priority = priority;
        self
    }

    pub(super) fn on_mouse_down_out(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_out = Some(Box::new(handler));
        self
    }

    /// The list in `room`, `over` its button if it is told which side it opens on.
    fn draw(self, room: &Room, over: bool) -> AnyElement {
        let id = self.id;
        let Look { opacity, scale, .. } = self.look;
        // gpui cannot scale what a div holds: its face is drawn short of its far edges by what the scale takes off.
        let short = relative(1. - scale);
        let face = picker_face()
            .absolute()
            .left_0()
            .right(short)
            .map(|face| {
                if over {
                    face.bottom_0().top(short)
                } else {
                    face.top_0().bottom(short)
                }
            })
            .rounded(px(RADIUS * scale));
        div()
            .id(id)
            .debug_selector(move || id.into())
            .w(room.width)
            .max_h(room.max_height)
            // Its face's border.
            .p(px(1.))
            .flex()
            .flex_col()
            .text_size(px(14.))
            .line_height(px(20.))
            .opacity(opacity)
            .occlude()
            .when_some(self.on_out, |list, out| list.on_mouse_down_out(out))
            .child(face)
            .child(
                div()
                    .id("rows")
                    .min_h_0()
                    .p(px(6.))
                    .scroll_down()
                    .track_scroll(&self.scroll)
                    .children(self.rows)
                    .scrollbars()
                    .handle(&self.scroll)
                    .inside_corners(RADIUS, RADIUS, 1.),
            )
            .into_any_element()
    }
}

impl RenderOnce for AnchoredList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        canvas(
            move |button, window, cx| {
                let (side, nearer, priority) = (self.side, px(self.look.nearer), self.priority);
                // In what is seen of the window, from whose corner its room is measured.
                let seen = super::touch::visible(window);
                let button = Bounds::new(button.origin - seen.origin, button.size);
                let room = side.room(button, seen.size, px(self.width));
                // Only the list that comes and goes minds the side its face is drawn from, which its height does not
                // decide (`Side::Roomier`).
                let mut list = self.draw(&room, side.opens_over(&room, px(0.)));
                let height = list
                    .layout_as_root(
                        size(AvailableSpace::Definite(room.width), AvailableSpace::MaxContent),
                        window,
                        cx,
                    )
                    .height;
                let top = if side.opens_over(&room, height) {
                    button.top() - GAP - height + nearer
                } else {
                    button.bottom() + GAP - nearer
                };
                window.defer_draw(list, point(room.left, top) + seen.origin, priority, None);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{Context, Div, Point, Render, TestAppContext, VisualTestContext};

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

    // 4rtofl/Gasho.Epic#1907.
    #[test]
    fn the_thumb_stays_inside_the_round_corners_of_the_list() {
        use super::super::scrollbar::out_at_ends;

        let mut app = TestAppContext::single();
        let (list, _, cx) = opened(&mut app, Side::Roomier, LARGE, point(px(100.), px(800.)), 320., 12);
        let out = out_at_ends(cx, "rows", list, RADIUS);
        assert!(out.iter().all(|out| *out < 0.01), "{out:?}px out of {list:?}");
    }
}
