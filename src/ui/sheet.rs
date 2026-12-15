// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `SheetContent` (`components/ui/sheet.tsx`, EasyUI's Sheet from the bottom): a panel that rises from the
//! bottom of the window over a backdrop, and is dragged down by its handle to close; let go short of that, it springs
//! back. It goes at once, as gasho-web's, which Radix unmounts as it closes.
//!
//! It rises from its own height below its place (`initial={{ y: "100%" }}`) by a spring of 380/38/0.9. Dragged, it
//! follows the pointer down by 60% of the way (`dragElastic={{ top: 0, bottom: 0.6 }}`), and not up; let go more than
//! 96px below where it was pressed, or going down faster than 500px a second, it closes (`onDismiss`), and otherwise
//! springs back up by the drag's own spring. A press on the backdrop closes it too; Esc is the caller's, as a dialog's
//! ([`super::dialogs::modal`]).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::motion::Spring;
use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Window, deferred, div,
    point, prelude::*, px, rgba,
};

use super::anim::{Course, Timing, TransitionExt};
use super::dialogs::{BACKDROP, MODAL_PRIORITY};
use super::enter;
use super::theme::{RADIUS_2XL, SURFACE, TwShadow, border, border_hover};

/// The sheet's spring (`{ type: "spring", stiffness: 380, damping: 38, mass: 0.9 }`).
const RISE: Spring = Spring::SHEET;
/// framer-motion's spring back to where a drag holds what stretches past it (`dragElastic`): `bounceStiffness: 200,
/// bounceDamping: 40` (motion-dom `VisualElementDragControls.startAnimation`).
const DRAG_BACK: Spring = Spring::new(200., 40., 1.);
/// How much of the way the pointer goes down the sheet follows (`dragElastic={{ top: 0, bottom: 0.6 }}`).
const ELASTIC: f32 = 0.6;
/// Let go further down than this from where it was pressed, it closes (`info.offset.y > 96`).
const CLOSE_DISTANCE: f32 = 96.;
/// Let go going down faster than this, a second, it closes (`info.velocity.y > 500`).
const CLOSE_SPEED: f32 = 500.;
/// How far the pointer goes before it drags (motion-dom's `PanSession` `distanceThreshold`).
const DRAG_THRESHOLD: f32 = 3.;
/// How far back framer-motion measures the pointer's speed from its last move (`getVelocity(history, 0.1)`).
const VELOCITY_SPAN: Duration = Duration::from_millis(100);
/// How wide it is at most (`max-w-lg`).
const MAX_WIDTH: f32 = 512.;
/// How tall it is at most, of the window (`max-h-[85dvh]`).
const MAX_HEIGHT: f32 = 0.85;

/// What closes the sheet, as it is dragged down or its backdrop pressed.
pub(super) type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;

/// The sheet `id` holding `body`, over the window, while it is drawn: `on_dismiss` closes it. Draw it where the
/// window's dialogs are drawn.
pub(super) fn sheet(id: &'static str, body: impl IntoElement, on_dismiss: Dismiss) -> AnyElement {
    let dismiss = on_dismiss.clone();
    // `fixed inset-x-0 bottom-0 mx-auto w-full`.
    let overlay = div()
        .id(SharedString::from(format!("{id}-overlay")))
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .flex_col()
        .justify_end()
        .items_center()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| dismiss(window, cx))
        .child(
            Pulled {
                id: SharedString::from(format!("{id}-pulled")).into(),
                panel: Some(panel(id, body.into_any_element())),
                on_dismiss,
            }
            .with_transition(SharedString::from(format!("{id}-rise")), 0., RISE, |pulled, down| {
                Pulled {
                    panel: pulled.panel.map(|panel| panel.down(down)),
                    ..pulled
                }
            })
            .entering([1.], [Timing::Spring(RISE)]),
        );
    deferred(enter::backdrop(
        SharedString::from(format!("{id}-backdrop")),
        overlay,
        rgba(BACKDROP),
    ))
    .with_priority(MODAL_PRIORITY)
    .into_any_element()
}

/// The sheet, `down` of its height below its place.
struct Panel {
    id: &'static str,
    body: AnyElement,
    down: f32,
}

fn panel(id: &'static str, body: AnyElement) -> Panel {
    Panel { id, body, down: 0. }
}

impl Panel {
    fn down(self, down: f32) -> Self {
        Self { down, ..self }
    }
}

/// Where the pointer pressed the handle, and how it has gone since.
struct Grab {
    from: Point<Pixels>,
    /// It went far enough to drag.
    dragging: bool,
    /// Where down the pointer was, and when: pressed, then at each move of the drag.
    trail: Vec<(Instant, f32)>,
}

impl Grab {
    fn new(at: Point<Pixels>, now: Instant) -> Self {
        Self {
            from: at,
            dragging: false,
            trail: vec![(now, f32::from(at.y))],
        }
    }

    /// How fast the pointer went down when it last moved, a second, as framer-motion measures it (`getVelocity`): from
    /// the last place back to the first more than 100ms before it, or to the press. A press held long before it moved
    /// is passed over for the first move.
    fn velocity(&self) -> f32 {
        let Some(&(last_at, last_y)) = self.trail.last() else {
            return 0.;
        };
        let mut back = self
            .trail
            .iter()
            .rposition(|&(at, _)| last_at.duration_since(at) > VELOCITY_SPAN)
            .unwrap_or(0);
        if back == 0 && self.trail.len() > 2 && last_at.duration_since(self.trail[0].0) > 2 * VELOCITY_SPAN {
            back = 1;
        }
        let (at, y) = self.trail[back];
        let secs = last_at.duration_since(at).as_secs_f32();
        if secs == 0. { 0. } else { (last_y - y) / secs }
    }
}

/// How far down the sheet is dragged, and the press dragging it.
#[derive(Default)]
struct Drag {
    /// Below its place, in pixels.
    pulled: Option<Course>,
    grab: Option<Grab>,
}

impl Drag {
    fn pulled(&self, now: Instant) -> f32 {
        self.pulled.as_ref().map_or(0., |pulled| pulled.value(now))
    }

    /// The pointer that pressed the handle is at `at`: whether that drags it.
    fn drag(&mut self, at: Point<Pixels>, now: Instant) -> bool {
        let Some(grab) = &mut self.grab else {
            return false;
        };
        let by = at - grab.from;
        grab.dragging |= f32::from(by.x).hypot(f32::from(by.y)) >= DRAG_THRESHOLD;
        if !grab.dragging {
            return false;
        }
        grab.trail.push((now, f32::from(at.y)));
        self.pulled = Some(Course::at(f32::from(by.y).max(0.) * ELASTIC));
        true
    }

    /// The pointer let go at `at`: whether that closes it. Where it does not, it springs back up.
    fn let_go(&mut self, at: Point<Pixels>, now: Instant) -> Option<bool> {
        let grab = self.grab.take().filter(|grab| grab.dragging)?;
        let close = f32::from(at.y - grab.from.y) > CLOSE_DISTANCE || grab.velocity() > CLOSE_SPEED;
        if !close && let Some(pulled) = &mut self.pulled {
            pulled.set(0., Timing::Spring(DRAG_BACK), now);
        }
        Some(close)
    }
}

/// The sheet, dragged down by its handle.
struct Pulled {
    id: ElementId,
    panel: Option<Panel>,
    on_dismiss: Dismiss,
}

/// What a frame of the sheet lays out: the sheet, how far down its spring and its drag have it, and its drag.
struct Laid {
    sheet: AnyElement,
    down: f32,
    pulled: f32,
    drag: Rc<RefCell<Drag>>,
}

impl Element for Pulled {
    type RequestLayoutState = Laid;
    type PrepaintState = ();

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
    ) -> (LayoutId, Laid) {
        let now = cx.background_executor().now();
        let drag = window.with_element_state(id.expect("a sheet has an id"), |drag: Option<Rc<RefCell<Drag>>>, _| {
            let drag = drag.unwrap_or_default();
            (drag.clone(), drag)
        });
        let pulled = drag.borrow().pulled(now);
        if drag.borrow().pulled.as_ref().is_some_and(|pulled| pulled.moving(now)) {
            window.request_animation_frame();
        }
        let Panel { id, body, down } = self.panel.take().expect("a sheet is laid out once");
        let grip = drag.clone();
        // `flex max-h-[85dvh] w-full max-w-lg flex-col overflow-hidden rounded-t-2xl border-x border-t border-border
        // bg-surface shadow-2xl`.
        let mut sheet = div()
            .id(id)
            .debug_selector(move || format!("{id}-sheet"))
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(MAX_WIDTH))
            .max_h(window.viewport_size().height * MAX_HEIGHT)
            .overflow_hidden()
            .rounded_t(px(RADIUS_2XL))
            .border_x_1()
            .border_t_1()
            .border_color(border())
            .bg(SURFACE())
            .shadow(TwShadow::Xl2.layers())
            // Not the backdrop under it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                // `flex h-7 shrink-0 cursor-grab items-center justify-center`, `h-1 w-9 rounded-full bg-border-hover`.
                div()
                    .id("handle")
                    .debug_selector(move || format!("{id}-handle"))
                    .flex()
                    .flex_none()
                    .h_7()
                    .items_center()
                    .justify_center()
                    .cursor_grab()
                    .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
                        grip.borrow_mut().grab = Some(Grab::new(event.position, cx.background_executor().now()));
                        cx.stop_propagation();
                    })
                    .child(div().h_1().w_9().rounded_full().bg(border_hover())),
            )
            .child(
                div()
                    .id("body")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(body),
            )
            .into_any_element();
        let laid = sheet.request_layout(window, cx);
        (
            laid,
            Laid {
                sheet,
                down,
                pulled,
                drag,
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Laid,
        window: &mut Window,
        cx: &mut App,
    ) {
        // `y`: of its own height, as it rises, and of the pixels it is dragged.
        let below = bounds.size.height * laid.down + px(laid.pulled);
        #[cfg(test)]
        tests::BELOW.set(Some(below));
        window.with_element_offset(point(px(0.), below), |window| laid.sheet.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        laid: &mut Laid,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        laid.sheet.paint(window, cx);
        let view = window.current_view();
        // Let go: closed, or springing back.
        let let_go = {
            let (drag, on_dismiss) = (laid.drag.clone(), self.on_dismiss.clone());
            move |at: Point<Pixels>, window: &mut Window, cx: &mut App| match drag
                .borrow_mut()
                .let_go(at, cx.background_executor().now())
            {
                Some(true) => on_dismiss(window, cx),
                Some(false) => cx.notify(view),
                None => {}
            }
        };
        let let_go = Rc::new(let_go);
        let (moved, gone) = (laid.drag.clone(), let_go.clone());
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            // Let go outside the window, where no release comes.
            if event.pressed_button != Some(MouseButton::Left) {
                gone(event.position, window, cx);
            } else if moved.borrow_mut().drag(event.position, cx.background_executor().now()) {
                cx.notify(view);
            }
        });
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                let_go(event.position, window, cx);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext, size};

    use super::*;

    thread_local! {
        /// How far below its place the sheet was drawn last.
        pub(super) static BELOW: Cell<Option<Pixels>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// A window 800 by 600 with a sheet open over it, until it is closed.
    struct Screen {
        open: bool,
    }

    impl Render for Screen {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let close: Dismiss = Rc::new({
                let this = cx.entity().downgrade();
                move |_, cx| {
                    this.update(cx, |this, cx| {
                        this.open = false;
                        cx.notify();
                    })
                    .ok();
                }
            });
            div().size_full().when(self.open, |b| {
                b.child(sheet("details", div().h(px(172.)).child("中身"), close))
            })
        }
    }

    fn window(app: &mut TestAppContext) -> (Entity<Screen>, &mut VisualTestContext) {
        let (view, cx) = app.add_window_view(|_, _| Screen { open: true });
        cx.simulate_resize(size(px(800.), px(600.)));
        redraw(&view, cx);
        (view, cx)
    }

    fn redraw(view: &Entity<Screen>, cx: &mut VisualTestContext) {
        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn after(millis: u32, view: &Entity<Screen>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(MS * millis);
        redraw(view, cx);
    }

    fn below() -> f32 {
        f32::from(BELOW.get().expect("drawn"))
    }

    fn open(view: &Entity<Screen>, cx: &mut VisualTestContext) -> bool {
        view.read_with(cx, |view, _| view.open)
    }

    // `fixed inset-x-0 bottom-0 mx-auto max-w-lg`, `border-x border-t`, a handle `h-7` over what it holds.
    #[gpui::test]
    fn it_lies_at_the_bottom_of_the_window_512_wide_in_its_middle_with_its_handle_over_what_it_holds(
        app: &mut TestAppContext,
    ) {
        let (view, cx) = window(app);
        after(2000, &view, cx);
        let sheet = cx.debug_bounds("details-sheet").expect("drawn");
        assert_eq!(
            sheet,
            Bounds::new(point(px(144.), px(600. - 201.)), size(px(512.), px(201.)))
        );
        let handle = cx.debug_bounds("details-handle").expect("drawn");
        assert_eq!(
            handle,
            Bounds::new(point(px(145.), px(600. - 200.)), size(px(510.), px(28.)))
        );
    }

    // `initial={{ y: "100%" }} animate={{ y: 0 }}` by `{ stiffness: 380, damping: 38, mass: 0.9 }`.
    #[gpui::test]
    fn it_rises_from_its_own_height_below_by_its_spring(app: &mut TestAppContext) {
        let (view, cx) = window(app);
        let tall = 201.;
        assert!((below() - tall).abs() < 0.5, "below the window at first: {}", below());
        after(80, &view, cx);
        let want = tall * (1. - RISE.set_off(0., 1., 0.).value(0.08));
        assert!((below() - want).abs() < 0.5, "{} not {want}", below());
        after(2000, &view, cx);
        assert_eq!(below(), 0.);
    }

    fn press_handle(view: &Entity<Screen>, cx: &mut VisualTestContext) -> gpui::Point<Pixels> {
        after(2000, view, cx);
        let at = cx.debug_bounds("details-handle").expect("drawn").center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        at
    }

    fn drag_to(at: gpui::Point<Pixels>, view: &Entity<Screen>, cx: &mut VisualTestContext) {
        cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        redraw(view, cx);
    }

    // `dragElastic={{ top: 0, bottom: 0.6 }}`, let go short of `info.offset.y > 96`: back by the drag's spring.
    #[gpui::test]
    fn dragged_down_by_its_handle_it_follows_by_60_percent_and_let_go_short_it_springs_back(app: &mut TestAppContext) {
        let (view, cx) = window(app);
        let at = press_handle(&view, cx);
        drag_to(at - point(px(0.), px(40.)), &view, cx);
        assert_eq!(below(), 0., "not up");
        cx.executor().advance_clock(MS * 300);
        drag_to(at + point(px(0.), px(50.)), &view, cx);
        assert!((below() - 30.).abs() < 1e-3, "{}", below());
        // Held still long enough for the pointer's speed to have gone.
        cx.executor().advance_clock(MS * 300);
        drag_to(at + point(px(0.), px(90.)), &view, cx);
        cx.executor().advance_clock(MS * 300);
        cx.simulate_mouse_up(at + point(px(0.), px(90.)), MouseButton::Left, Modifiers::none());
        redraw(&view, cx);
        assert!(open(&view, cx), "90px down does not close it");
        after(60, &view, cx);
        let want = DRAG_BACK.set_off(54., 0., 0.).value(0.06);
        assert!((below() - want).abs() < 0.5, "{} not {want}", below());
        after(2000, &view, cx);
        assert_eq!(below(), 0.);
    }

    // A release outside the window does not come: the next move without the button lets it go.
    #[gpui::test]
    fn let_go_outside_the_window_it_is_let_go_as_the_pointer_comes_back(app: &mut TestAppContext) {
        let (view, cx) = window(app);
        let at = press_handle(&view, cx);
        cx.executor().advance_clock(MS * 300);
        drag_to(at + point(px(0.), px(50.)), &view, cx);
        cx.executor().advance_clock(MS * 300);
        // Back over the window, lower than it was pressed, with the button up: it no longer follows.
        cx.simulate_mouse_move(at + point(px(0.), px(40.)), None, Modifiers::none());
        redraw(&view, cx);
        assert!(open(&view, cx));
        after(2000, &view, cx);
        assert_eq!(below(), 0., "back in its place");
    }

    #[gpui::test]
    fn let_go_more_than_96px_down_it_closes(app: &mut TestAppContext) {
        let (view, cx) = window(app);
        let at = press_handle(&view, cx);
        cx.executor().advance_clock(MS * 500);
        drag_to(at + point(px(0.), px(97.)), &view, cx);
        cx.executor().advance_clock(MS * 500);
        cx.simulate_mouse_up(at + point(px(0.), px(97.)), MouseButton::Left, Modifiers::none());
        redraw(&view, cx);
        assert!(!open(&view, cx));
    }

    // `info.velocity.y > 500`, as framer-motion measures it over the last 100ms.
    #[gpui::test]
    fn let_go_going_down_faster_than_500px_a_second_it_closes(app: &mut TestAppContext) {
        let (view, cx) = window(app);
        let at = press_handle(&view, cx);
        for step in 1..=4 {
            cx.executor().advance_clock(MS * 16);
            drag_to(at + point(px(0.), px(10. * step as f32)), &view, cx);
        }
        cx.simulate_mouse_up(at + point(px(0.), px(40.)), MouseButton::Left, Modifiers::none());
        redraw(&view, cx);
        assert!(!open(&view, cx), "40px in 64ms");
    }

    #[gpui::test]
    fn a_press_on_the_backdrop_closes_it_and_one_on_the_sheet_does_not(app: &mut TestAppContext) {
        let (view, cx) = window(app);
        after(2000, &view, cx);
        cx.simulate_click(point(px(400.), px(500.)), Modifiers::none());
        redraw(&view, cx);
        assert!(open(&view, cx));
        cx.simulate_click(point(px(400.), px(100.)), Modifiers::none());
        redraw(&view, cx);
        assert!(!open(&view, cx));
    }

    #[test]
    fn the_pointer_s_speed_is_from_its_last_place_back_to_the_first_more_than_100ms_before() {
        let start = Instant::now();
        let grab = |trail: Vec<(Instant, f32)>| Grab {
            from: point(px(0.), px(0.)),
            dragging: true,
            trail,
        };
        let moved = grab(vec![
            (start, 0.),
            (start + MS * 50, 100.),
            (start + MS * 150, 110.),
            (start + MS * 200, 120.),
        ]);
        // From (50ms, 100) to (200ms, 120): 20px in 150ms.
        assert!((moved.velocity() - 20. / 0.15).abs() < 1e-3, "{}", moved.velocity());
        // Pressed 1s before it moved: from the first move.
        let held = grab(vec![(start, 0.), (start + MS * 1000, 10.), (start + MS * 1050, 40.)]);
        assert!((held.velocity() - 30. / 0.05).abs() < 1e-3, "{}", held.velocity());
    }
}
