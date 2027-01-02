// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The easter egg over the whole window: it goes by [`Egg`], and tells [`Root`] of the clap and that it is gone.

use gasho_gpui::i18n;
use gpui::{
    Bounds, Context, FocusHandle, KeyDownEvent, KeyUpEvent, MouseButton, Pixels, Subscription, Task, WeakEntity,
    Window, black, div, img, prelude::*, px, white,
};

use super::clap::Clap;
use super::egg::{Egg, Holder, Phase, centre_size, edge_distance};
use crate::ui::anim::{HoverColorsExt, motion_reduced};
use crate::ui::icons::{gassho_hands, icon, setup_pictures};
use crate::ui::{Root, reading, tooltip};

/// How dark what is under it gets.
const DIMMED: f32 = 0.6;

pub(in crate::ui) struct Overlay {
    root: WeakEntity<Root>,
    egg: Egg,
    /// Where the 🙏 of the card is, which it comes from.
    from: Bounds<Pixels>,
    focus: FocusHandle,
    /// What had the focus before it.
    opener: Option<FocusHandle>,
    /// The key that holds the hands.
    key: Option<String>,
    /// Once it is read.
    clap: Option<Clap>,
    /// Waits for what time alone brings.
    next: Option<Task<()>>,
    _reads: Task<()>,
    _activation: Subscription,
}

impl Overlay {
    pub(super) fn new(
        root: WeakEntity<Root>,
        from: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let opener = window.focused(cx);
        window.focus(&focus, cx);
        let read = cx.background_executor().spawn(async { Clap::read() });
        let mut overlay = Self {
            root,
            egg: Egg::new(cx.background_executor().now(), motion_reduced(cx)),
            from,
            focus,
            opener,
            key: None,
            clap: None,
            next: None,
            _reads: cx.spawn(async move |this, cx| {
                let clap = read.await;
                this.update(cx, |this, _| this.clap = clap).ok();
            }),
            _activation: cx.observe_window_activation(window, |this, window, cx| {
                if !window.is_window_active() {
                    this.leave(window, cx);
                }
            }),
        };
        overlay.wait(window, cx);
        overlay
    }

    /// Draws it as it is now, and waits for what time alone brings next.
    fn wait(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        self.next = self.egg.next_change().map(|at| {
            let after = at.saturating_duration_since(cx.background_executor().now());
            let timer = cx.background_executor().timer(after);
            cx.spawn_in(window, async move |this, cx| {
                timer.await;
                this.update_in(cx, Self::tick).ok();
            })
        });
    }

    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let clapped = self.egg.tick(cx.background_executor().now());
        if clapped {
            let clap = self.clap.take();
            self.root.update(cx, |root, cx| root.gassho_clapped(clap, cx)).ok();
        }
        if self.egg.phase() == Phase::Gone {
            let opener = self.opener.take();
            let root = self.root.clone();
            root.update(cx, |root, cx| root.gassho_gone(opener, window, cx)).ok();
            return;
        }
        self.wait(window, cx);
    }

    fn press(&mut self, by: Holder, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let held = self.egg.press(by, cx.background_executor().now());
        if held {
            self.wait(window, cx);
        }
        held
    }

    fn release(&mut self, by: Holder, window: &mut Window, cx: &mut Context<Self>) {
        self.egg.release(by, cx.background_executor().now());
        self.wait(window, cx);
    }

    /// It closes, and switches nothing.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.egg.leave(cx.background_executor().now());
        self.key = None;
        self.wait(window, cx);
    }

    /// Every key is its own while it is open.
    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let key = event.keystroke.key.as_str();
        match key {
            "escape" => self.leave(window, cx),
            "space" | "enter" if !event.is_held && self.press(Holder::Key, window, cx) => {
                self.key = Some(key.to_owned());
            }
            _ => {}
        }
    }

    fn key_up(&mut self, event: &KeyUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.key.as_ref().is_some_and(|key| *key == event.keystroke.key) {
            self.key = None;
            self.release(Holder::Key, window, cx);
        }
    }
}

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let egg = &self.egg;
        if egg.moves(now) {
            window.request_animation_frame();
        }
        let view = window.viewport_size();
        let (width, height) = (f32::from(view.width), f32::from(view.height));
        let whole = centre_size(width, height);
        let flown = egg.flown(now);
        let on_way = |from: Pixels, to: f32| f32::from(from) + (to - f32::from(from)) * flown;
        let size = on_way(self.from.size.width, whole);
        let left = on_way(self.from.left(), (width - whole) / 2.);
        let top = on_way(self.from.top(), (height - whole) / 2.);
        let apart = egg.spread(now) * edge_distance(width, whole);
        let together = egg.spread(now) == 0. && egg.phase() != Phase::Holding;
        let [of_left, of_right] = egg.shake(now, whole);
        let hand = |picture: &'static str, apart: f32, [across, down]: [f32; 2]| {
            img(picture)
                .absolute()
                .left(px(left + apart + across))
                .top(px(top + down))
                .size(px(size))
        };
        let dim = egg.dim(now);
        let close = div()
            .id("gassho-close")
            .debug_selector(|| "gassho-close".into())
            .absolute()
            .top(px(12.))
            .right(px(12.))
            .size(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .opacity(dim)
            .cursor_pointer()
            .tooltip(tooltip::text(i18n::text("common-close-esc")))
            // Not a press of the 🙏.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx)))
            .child(icon("x", 20., white().opacity(0.7)))
            .hover_now(|b| b.bg(white().opacity(0.1)));
        div()
            .id("gassho")
            .debug_selector(|| "gassho".into())
            .track_focus(&self.focus)
            .absolute()
            .inset_0()
            .occlude()
            .opacity(egg.shown(now))
            .on_key_down(cx.listener(Self::key_down))
            .on_key_up(cx.listener(Self::key_up))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.press(Holder::Pointer, window, cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.release(Holder::Pointer, window, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.release(Holder::Pointer, window, cx)),
            )
            .child(div().absolute().inset_0().bg(black().opacity(DIMMED * dim)))
            // The left hand is on the left on the screens read from the right too.
            .child(
                div().absolute().inset_0().child(reading::left_to_right(
                    div()
                        .relative()
                        .size_full()
                        .child(hand(gassho_hands::LEFT, -apart, of_left))
                        .child(hand(gassho_hands::RIGHT, apart, of_right))
                        // Together, with no seam between them.
                        .when(together, |b| b.child(hand(setup_pictures::LOGO, 0., [0.; 2]))),
                )),
            )
            .child(close)
    }
}
