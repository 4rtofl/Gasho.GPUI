// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `UndoToast` (`components/ui/undo-toast.tsx`, EasyUI's): a notice at the bottom of the window with
//! 「元に戻す」 and a bar that counts down. What was done is done by the caller once the count ends (`on_expire`, also
//! as × is pressed), or never where 「元に戻す」 is pressed (`on_undo`, after which the caller says so with
//! [`UndoToast::restore`]). The pointer on it, or the focus in it, stops the count, which goes on from where it stopped.
//!
//! It comes in from 16px below, at 96% and transparent, by springSnappy. gpui cannot scale a div: its face (its
//! background, border, corners and shadow) is drawn in from each side by the part of its size the scale takes off, and
//! what it holds keeps its size, as a dialog's ([`super::enter`]). The bar runs in a [`Motion`] of its own, which asks
//! frames for the toast alone.

use crate::ui::theme::rgb;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::motion::Spring;
use gpui::{
    Animation, App, Bounds, ContentMask, Context, Corners, Div, FocusHandle, FontWeight, Hsla, KeyDownEvent, Pixels,
    SharedString, Stateful, Subscription, Task, Window, canvas, deferred, div, point, prelude::*, px, quad, relative,
    transparent_black,
};

use super::anim::{HoverColors, HoverColorsExt, Motion, Timing, TransitionExt, mix_oklab};
use super::dialogs::MODAL_PRIORITY;
use super::focus_ring::FocusRingExt;
use super::icons::icon;
use super::theme::{
    BACKGROUND, EMERALD_400, FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_MD, RADIUS_XL, SURFACE, SURFACE_RAISED, TwText,
    alpha, border, border_hover, css_shadow,
};

/// What is done as 「元に戻す」 is pressed, or as the count ends.
pub(super) type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// How far above the bottom of the window it lies (`bottom-[1.25rem]`).
const BOTTOM: f32 = 20.;
/// How wide it is at most (`max-w-sm`).
const MAX_WIDTH: f32 = 384.;
/// How tall the bar is (`h-0.5`).
const BAR: f32 = 2.;
/// Where it comes in from: transparent, 16px below, at 96% (`initial={{ opacity: 0, y: 16, scale: 0.96 }}`).
const ENTER_FROM: [f32; 3] = [0., 16., 0.96];

/// A notice that what was done can be undone until its count ends.
pub(super) struct UndoToast {
    title: SharedString,
    restored_message: SharedString,
    /// 「元に戻す」 was pressed: it says `restored_message`, and counts no more.
    restored: bool,
    duration: Duration,
    /// What is left of the count as it last set off or stopped.
    left: Duration,
    /// When the count last set off, while it counts.
    since: Option<Instant>,
    hovered: bool,
    /// The focus is in it.
    focused: bool,
    /// Ends the count, while it counts.
    timer: Option<Task<()>>,
    /// How many times the count set off: the bar's motion runs anew each time.
    runs: usize,
    on_undo: Act,
    on_expire: Act,
    focus: FocusHandle,
    undo_focus: FocusHandle,
    close_focus: FocusHandle,
    _focus_in_out: [Subscription; 2],
}

impl UndoToast {
    /// A toast saying `title`, which counts down `duration` from now.
    pub(super) fn new(
        title: impl Into<SharedString>,
        restored_message: impl Into<SharedString>,
        duration: Duration,
        on_undo: Act,
        on_expire: Act,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let focus_in_out = [
            cx.on_focus_in(&focus, window, |this, window, cx| {
                this.focused = true;
                this.count(window, cx);
            }),
            cx.on_focus_out(&focus, window, |this, _, window, cx| {
                this.focused = false;
                this.count(window, cx);
            }),
        ];
        let mut toast = Self {
            title: title.into(),
            restored_message: restored_message.into(),
            restored: false,
            duration,
            left: duration,
            since: None,
            hovered: false,
            focused: false,
            timer: None,
            runs: 0,
            on_undo,
            on_expire,
            focus,
            undo_focus: cx.focus_handle().tab_stop(true),
            close_focus: cx.focus_handle().tab_stop(true),
            _focus_in_out: focus_in_out,
        };
        toast.count(window, cx);
        toast
    }

    /// It says that what was done is back, and counts no more (`restored`).
    pub(super) fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.restored = true;
        self.count(window, cx);
    }

    /// The count goes on while it is not restored, and neither the pointer nor the focus is on it; it stops otherwise.
    fn count(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let counts = !self.restored && !self.hovered && !self.focused;
        let now = cx.background_executor().now();
        match self.since {
            None if counts => {
                self.since = Some(now);
                self.runs += 1;
                let left = self.left;
                self.timer = Some(cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor().timer(left).await;
                    this.update_in(cx, |this, window, cx| (this.on_expire)(window, cx)).ok();
                }));
            }
            Some(since) if !counts => {
                self.left = self.left.saturating_sub(now.saturating_duration_since(since));
                self.since = None;
                self.timer = None;
            }
            _ => {}
        }
        cx.notify();
    }

    /// The part of the bar left as the count last set off or stopped.
    fn part_left(&self) -> f32 {
        self.left.as_secs_f32() / self.duration.as_secs_f32()
    }

    fn bar(&self) -> impl IntoElement + use<> {
        let part = self.part_left();
        // `animate(bar, 0, { duration: left, ease: "linear" })`.
        let bar = match self.since {
            Some(_) => Motion::new(("undo-toast-bar", self.runs), Animation::new(self.left), move |delta| {
                bar_at(part * (1. - delta)).into_any_element()
            })
            .into_any_element(),
            None => bar_at(part).into_any_element(),
        };
        div().absolute().inset_0().child(bar)
    }

    fn buttons(&self) -> impl IntoElement + use<> {
        // `inline-flex items-center gap-1 rounded-md border border-border bg-surface-raised px-2.5 py-1 text-xs
        // font-medium transition-colors hover:border-border-hover`.
        let undo = pressable(div().id("undo-toast-undo"), &self.undo_focus, self.on_undo.clone())
            .debug_selector(|| "undo-toast-undo".into())
            .flex()
            .items_center()
            .gap_1()
            .rounded(px(RADIUS_MD))
            .border_1()
            .bg(SURFACE_RAISED())
            .px(px(10.))
            .py_1()
            .tw_text_xs()
            .font_weight(FontWeight::MEDIUM)
            .child(icon("undo-2", 12., MUTED_FG()))
            .child("元に戻す")
            .hover_colors(HoverColors::default().border(border(), border_hover()))
            .focus_ring(Some(&self.undo_focus));
        // `rounded-md p-1 text-muted-foreground transition-colors hover:bg-surface-raised hover:text-foreground`.
        let close = pressable(div().id("undo-toast-close"), &self.close_focus, self.on_expire.clone())
            .debug_selector(|| "undo-toast-close".into())
            .rounded(px(RADIUS_MD))
            .p_1()
            .hover_along(|close, lit| {
                let bg = mix_oklab(alpha(SURFACE_RAISED(), 0).into(), SURFACE_RAISED().into(), lit);
                let color = mix_oklab(MUTED_FG().into(), FOREGROUND().into(), lit);
                close.bg(bg).child(icon("x", 14., color))
            })
            .focus_ring(Some(&self.close_focus));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .child(undo)
            .child(close)
    }
}

/// `button`, which Tab reaches by `focus`, done by a click and, with the focus, by Enter or Space.
fn pressable(button: Stateful<Div>, focus: &FocusHandle, act: Act) -> Stateful<Div> {
    let by_key = act.clone();
    button
        .track_focus(focus)
        .cursor_pointer()
        .on_click(move |_, window, cx| act(window, cx))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if !event.is_held
                && !event.keystroke.modifiers.modified()
                && matches!(event.keystroke.key.as_str(), "enter" | "space")
            {
                by_key(window, cx);
                cx.stop_propagation();
            }
        })
}

/// The bar, `part` of it left, at the bottom of the inside of the toast's border, cut to its round corners
/// (`overflow-hidden`): its track in `bg-background`, and what is left in `bg-emerald-400` from the left.
fn bar_at(part: f32) -> impl IntoElement {
    #[cfg(test)]
    tests::BAR.set(Some(part));
    canvas(
        |_, _, _| {},
        move |inside, (), window, _| paint_bar(inside, part, window),
    )
    .size_full()
}

/// Paints the bar at the bottom of `inside`, the inside of the toast's border: each part as the whole inside, round as
/// it is, cut to the part, as gpui cuts only to a rectangle.
fn paint_bar(inside: Bounds<Pixels>, part: f32, window: &mut Window) {
    let corners = Corners::all(px(RADIUS_XL - 1.));
    let track = Bounds::from_corners(point(inside.left(), inside.bottom() - px(BAR)), inside.bottom_right());
    let left = Bounds::from_corners(
        track.origin,
        point(track.left() + track.size.width * part, track.bottom()),
    );
    for (cut, color) in [(track, BACKGROUND()), (left, rgb(EMERALD_400))] {
        window.with_content_mask(Some(ContentMask { bounds: cut }), |window| {
            window.paint_quad(quad(
                inside,
                corners,
                rgb(color),
                px(0.),
                transparent_black(),
                Default::default(),
            ));
        });
    }
}

impl Render for UndoToast {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (restored, title) = (self.restored, self.title.clone());
        let message = if restored { self.restored_message.clone() } else { title };
        // `flex size-8 shrink-0 items-center justify-center rounded-lg border border-border bg-surface-raised`.
        let mark = div()
            .flex()
            .flex_none()
            .size_8()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .bg(SURFACE_RAISED())
            .child(if restored {
                icon("check", 16., FOREGROUND())
            } else {
                icon("trash-2", 16., MUTED_FG())
            });
        let row = div()
            .flex()
            .items_center()
            .gap_3()
            .child(mark)
            .child(
                div()
                    .debug_selector(|| "undo-toast-message".into())
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .tw_text_sm()
                    .child(message),
            )
            .when(!restored, |row| row.child(self.buttons()));
        // `relative w-full max-w-sm overflow-hidden rounded-xl border border-border bg-surface p-3.5
        // shadow-[0_12px_32px_rgba(0,0,0,0.6)]`, at its scale.
        let face = div()
            .absolute()
            .inset_0()
            .with_transition(
                "undo-toast-scale",
                1.,
                Timing::Spring(Spring::SNAPPY),
                |layer, scale| {
                    layer.child(
                        div()
                            .absolute()
                            .inset(relative((1. - scale) / 2.))
                            .rounded(px(RADIUS_XL))
                            .border_1()
                            .border_color(border())
                            .bg(SURFACE())
                            .shadow(vec![css_shadow(0., 12., 32., 0., Hsla::black().opacity(0.6))]),
                    )
                },
            )
            .entering([ENTER_FROM[2]], [Timing::Spring(Spring::SNAPPY)]);
        let body = div()
            .relative()
            .p(px(14.))
            // The face draws the border: this keeps its place.
            .border_1()
            .border_color(transparent_black())
            .text_color(FOREGROUND())
            .child(row)
            .when(!restored, |body| body.child(self.bar()));
        let toast = div()
            .id("undo-toast")
            .debug_selector(|| "undo-toast".into())
            .relative()
            .w_full()
            .max_w(px(MAX_WIDTH))
            .occlude()
            .track_focus(&self.focus)
            .on_hover(cx.listener(|this, hovered: &bool, window, cx| {
                this.hovered = *hovered;
                this.count(window, cx);
            }))
            .child(face)
            .child(body)
            .with_transitions(
                "undo-toast-enter",
                [1., 0.],
                [Timing::Spring(Spring::SNAPPY); 2],
                |toast, [opacity, y]| toast.opacity(opacity).top(px(y)),
            )
            .entering([ENTER_FROM[0], ENTER_FROM[1]], [Timing::Spring(Spring::SNAPPY); 2]);
        // `fixed inset-x-0 bottom-[1.25rem] flex justify-center px-4`.
        deferred(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(BOTTOM))
                .flex()
                .justify_center()
                .px_4()
                .child(toast),
        )
        .with_priority(MODAL_PRIORITY)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};

    use super::*;

    thread_local! {
        /// The part of the bar left, as it was drawn last.
        pub(super) static BAR: Cell<Option<f32>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// A window 800 by 600 with a toast counting 5s at its bottom, which keeps what the toast did.
    struct Screen {
        toast: Entity<UndoToast>,
        done: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Screen {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.toast.clone())
        }
    }

    fn screen(app: &mut TestAppContext) -> (Entity<Screen>, &mut VisualTestContext) {
        let (screen, cx) = app.add_window_view(|window, cx| {
            let done: Rc<RefCell<Vec<&'static str>>> = Rc::default();
            let act = |what: &'static str| -> Act {
                let done = done.clone();
                Rc::new(move |_, _| done.borrow_mut().push(what))
            };
            let toast = cx.new(|cx| {
                UndoToast::new(
                    "Hello を外しました",
                    "Hello を元に戻しました",
                    Duration::from_secs(5),
                    act("undo"),
                    act("expire"),
                    window,
                    cx,
                )
            });
            Screen { toast, done }
        });
        cx.simulate_resize(size(px(800.), px(600.)));
        cx.run_until_parked();
        (screen, cx)
    }

    fn after(millis: u32, screen: &Entity<Screen>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(MS * millis);
        let toast = screen.read_with(cx, |screen, _| screen.toast.clone());
        toast.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn done(screen: &Entity<Screen>, cx: &mut VisualTestContext) -> Vec<&'static str> {
        screen.read_with(cx, |screen, _| screen.done.borrow().clone())
    }

    fn bar() -> f32 {
        BAR.get().expect("drawn")
    }

    // `fixed inset-x-0 bottom-[1.25rem]`, `max-w-sm`, `size-8` beside the text, `p-3.5`.
    #[gpui::test]
    fn it_lies_20px_over_the_bottom_of_the_window_in_its_middle_384_wide(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        after(1000, &screen, cx);
        let toast = cx.debug_bounds("undo-toast").expect("drawn");
        assert_eq!(toast.size.width, px(384.));
        assert_eq!((toast.left(), toast.bottom()), (px(208.), px(600. - 20.)));
        assert_eq!(toast.size.height, px(1. + 14. + 32. + 14. + 1.));
        let undo = cx.debug_bounds("undo-toast-undo").expect("drawn");
        let close = cx.debug_bounds("undo-toast-close").expect("drawn");
        assert_eq!(close.right(), toast.right() - px(15.));
        assert_eq!(close.left() - undo.right(), px(6.));
        assert_eq!(close.size, size(px(22.), px(22.)));
    }

    // `initial={{ opacity: 0, y: 16, scale: 0.96 }}` by springSnappy.
    #[gpui::test]
    fn it_comes_in_from_16px_below_by_spring_snappy(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        let rest = 600. - 20. - 62.;
        let top = |cx: &mut VisualTestContext| f32::from(cx.debug_bounds("undo-toast").expect("drawn").top());
        assert!((top(cx) - (rest + 16.)).abs() < 0.5, "{}", top(cx));
        after(40, &screen, cx);
        let want = rest + Spring::SNAPPY.set_off(16., 0., 0.).value(0.04);
        assert!((top(cx) - want).abs() <= 1., "{} not {want}", top(cx));
        after(1000, &screen, cx);
        assert_eq!(top(cx), rest);
    }

    // `setTimeout(onExpire, left)` and the bar from 1 to 0 over it, linear.
    #[gpui::test]
    fn the_bar_counts_down_over_5s_and_then_it_expires(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        after(1000, &screen, cx);
        assert!((bar() - 0.8).abs() < 1e-3, "{}", bar());
        after(3999, &screen, cx);
        assert!(done(&screen, cx).is_empty());
        after(1, &screen, cx);
        assert_eq!(done(&screen, cx), ["expire"]);
    }

    // `onMouseEnter={() => setPaused(true)}`: the count stops, and goes on from there as the pointer leaves.
    #[gpui::test]
    fn the_pointer_on_it_stops_the_count_which_goes_on_from_where_it_stopped(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        after(2000, &screen, cx);
        let toast = cx.debug_bounds("undo-toast").expect("drawn");
        cx.simulate_mouse_move(toast.center(), None, Modifiers::none());
        after(10_000, &screen, cx);
        assert!(done(&screen, cx).is_empty());
        assert!((bar() - 0.6).abs() < 1e-3, "{}", bar());
        cx.simulate_mouse_move(point(px(10.), px(10.)), None, Modifiers::none());
        after(2999, &screen, cx);
        assert!(done(&screen, cx).is_empty());
        assert!((bar() - 0.6 * (1. - 2999. / 3000.)).abs() < 1e-3, "{}", bar());
        after(1, &screen, cx);
        assert_eq!(done(&screen, cx), ["expire"]);
    }

    #[gpui::test]
    fn the_focus_in_it_stops_the_count(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        let toast = screen.read_with(cx, |screen, _| screen.toast.clone());
        let focus = toast.read_with(cx, |toast, _| toast.undo_focus.clone());
        cx.update(|window, cx| {
            window.activate_window();
            focus.focus(window, cx);
        });
        cx.run_until_parked();
        after(10_000, &screen, cx);
        assert!(done(&screen, cx).is_empty());
        cx.simulate_keystrokes("enter");
        assert_eq!(done(&screen, cx), ["undo"], "Enter presses 「元に戻す」");
    }

    // 「元に戻す」: `onUndo`, then the caller's `restored`, which says so and counts no more; × expires it at once.
    #[gpui::test]
    fn undone_and_restored_it_says_so_and_counts_no_more(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        after(500, &screen, cx);
        let undo = cx.debug_bounds("undo-toast-undo").expect("drawn").center();
        cx.simulate_click(undo, Modifiers::none());
        assert_eq!(done(&screen, cx), ["undo"]);
        let toast = screen.read_with(cx, |screen, _| screen.toast.clone());
        cx.update(|window, cx| toast.update(cx, |toast, cx| toast.restore(window, cx)));
        BAR.set(None);
        after(10_000, &screen, cx);
        assert_eq!(done(&screen, cx), ["undo"]);
        assert_eq!(BAR.get(), None, "no bar");
        assert!(cx.debug_bounds("undo-toast-undo").is_none(), "no buttons");
    }

    #[gpui::test]
    fn the_close_button_expires_it_at_once(app: &mut TestAppContext) {
        let (screen, cx) = screen(app);
        after(500, &screen, cx);
        let close = cx.debug_bounds("undo-toast-close").expect("drawn").center();
        cx.simulate_click(close, Modifiers::none());
        assert_eq!(done(&screen, cx), ["expire"]);
    }
}
