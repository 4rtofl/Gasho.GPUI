// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What starts work, pulled to its end to send: egpui's DragToConfirm in the colors of a card, as egpui's own are those
//! of the dark or the light theme alone. The handle let go before 85% of its way goes back; Enter, Space and → send too.
//! A finger pulls it as the mouse does, by the handle alone ([`super::touch`]).

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use egpui::motion::{Easing, Tween};
use g2rusl::tree::NodeId;
use gasho_gpui::i18n;
use gpui::{
    App, Bounds, Context, DispatchPhase, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, SharedString, TouchDragEvent, TouchPhase, Window, canvas, div, prelude::*,
    px, relative, rgba,
};

use super::card::Card;
use super::parts::{Palette, Way};
use super::send::{self, DONE};
use super::touch::{stay, touched};
use crate::ui::anim::{Course, mix_oklab, motion_reduced};
use crate::ui::focus_ring::FocusRingExt;
use crate::ui::icons::icon;
use crate::ui::theme::{css_shadow, rgb};

/// The widest it is, its height, its handle, and the room around that.
pub(super) const WIDEST: f32 = 384.;
const HIGH: f32 = 56.;
const HANDLE: f32 = 44.;
const ROOM: f32 = 6.;
/// How far along it is let go to send.
const ENOUGH: f32 = 0.85;
/// How the handle goes to an end once it is let go.
const LET_GO: Tween = Tween::new(0.45, Easing::CubicBezier(0.3, 1.2, 0.5, 1.));
/// The check on the green.
const ON_DONE: u32 = 0x0a0a0a;

/// What is pulled to send, kept as long as its card is.
pub(super) struct Pulled {
    track: Entity<Track>,
    /// The button it is now, and what it sends: the words shown now.
    sends: Rc<RefCell<(NodeId, Arc<str>)>>,
}

impl Pulled {
    /// Has the handle go back where it is still held, once what is being drawn is.
    pub(super) fn let_go(&self, cx: &mut App) {
        let track = self.track.clone();
        cx.defer(move |cx| track.update(cx, |track, cx| track.let_go(false, cx)));
    }

    /// Its message was not sent: the handle goes back to its start.
    pub(super) fn go_back(&self, cx: &mut App) {
        self.track.update(cx, |track, cx| {
            track.drag = None;
            track.is.sent = false;
            track.go(false, cx);
            cx.notify();
        });
    }
}

/// It, as a card is drawn with it. `act` sends the words of the button it is given.
#[derive(IntoElement)]
pub(super) struct Pull<F: Fn(&Card, NodeId, &Arc<str>, &mut App) + 'static> {
    pub(super) card: Rc<Card>,
    pub(super) id: SharedString,
    pub(super) label: SharedString,
    pub(super) sends: (NodeId, Arc<str>),
    pub(super) sent: bool,
    pub(super) enabled: bool,
    pub(super) colors: Palette,
    pub(super) way: Way,
    pub(super) act: F,
}

impl<F: Fn(&Card, NodeId, &Arc<str>, &mut App) + 'static> RenderOnce for Pull<F> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let is = Is {
            label: i18n::text_with("g2rusl-pull", [("label", self.label.to_string().into())]).into(),
            text: self.sends.1.clone(),
            sent: self.sent,
            enabled: self.enabled,
            colors: self.colors,
            way: self.way,
        };
        let kept = (self.card.pulled.borrow().get(&self.id)).map(|pulled| (pulled.track.clone(), pulled.sends.clone()));
        if let Some((track, sends)) = kept {
            sends.replace(self.sends);
            track.update(cx, |track, cx| track.set(is, cx));
            return track;
        }
        let sends = Rc::new(RefCell::new(self.sends));
        let (card, now, act) = (Rc::downgrade(&self.card), sends.clone(), Rc::new(self.act));
        let send = move |cx: &mut App| {
            let (card, (node, text), act) = (card.clone(), now.borrow().clone(), act.clone());
            // Once the track is done with what it was pulled by: this changes it.
            cx.defer(move |cx| {
                if let Some(card) = card.upgrade() {
                    act(&card, node, &text, cx);
                }
            });
        };
        let track = cx.new(|cx| Track {
            at: Course::at(if is.sent { 1. } else { 0. }),
            is,
            send: Rc::new(send),
            focus: cx.focus_handle(),
            bounds: Bounds::default(),
            here: Weak::new(),
            drag: None,
        });
        let pulled = Pulled {
            track: track.clone(),
            sends,
        };
        self.card.pulled.borrow_mut().insert(self.id, pulled);
        track
    }
}

/// How it is drawn.
struct Is {
    label: SharedString,
    /// What it sends.
    text: Arc<str>,
    sent: bool,
    enabled: bool,
    colors: Palette,
    way: Way,
}

/// The handle held, with the mouse or a finger: where that took it, and how far along both were.
#[derive(Clone, Copy)]
struct Drag {
    finger: bool,
    from: Pixels,
    began: f32,
    along: f32,
}

struct Track {
    is: Is,
    send: Rc<dyn Fn(&mut App)>,
    focus: FocusHandle,
    bounds: Bounds<Pixels>,
    /// Kept by the window while it is drawn ([`stay`]).
    here: Weak<()>,
    drag: Option<Drag>,
    /// How far along the handle is while it is not held, from 0 to 1.
    at: Course,
}

impl Track {
    fn set(&mut self, is: Is, cx: &mut Context<Self>) {
        // What it was taken to send is no longer what it would.
        if is.text != self.is.text {
            self.let_go(false, cx);
        }
        if is.sent != self.is.sent {
            self.go(is.sent, cx);
        }
        self.is = is;
    }

    /// It is drawn in `bounds`, `here` as long as it is in each frame. What held it is not known to hold it still where
    /// it was not drawn meanwhile.
    fn drawn(&mut self, bounds: Bounds<Pixels>, here: &Rc<()>, cx: &mut Context<Self>) {
        self.bounds = bounds;
        if std::ptr::eq(self.here.as_ptr(), Rc::as_ptr(here)) {
            return;
        }
        self.here = Rc::downgrade(here);
        if self.drag.is_some() {
            self.let_go(false, cx);
            // A frame that is being drawn is not drawn again for what changes in it.
            let track = cx.entity_id();
            cx.defer(move |cx| cx.notify(track));
        }
    }

    /// Whether it can be pulled now.
    fn open(&self) -> bool {
        self.is.enabled && !self.is.sent
    }

    /// How far the handle goes.
    fn way(&self) -> f32 {
        (f32::from(self.bounds.size.width) - HIGH).max(1.)
    }

    /// Has the handle go to its end, or back to its start.
    fn go(&mut self, to_end: bool, cx: &App) {
        let to = if to_end { 1. } else { 0. };
        if motion_reduced(cx) {
            self.at = Course::at(to);
        } else {
            self.at.set(to, LET_GO, cx.background_executor().now());
        }
    }

    fn take(&mut self, from: Pixels, finger: bool, cx: &mut Context<Self>) {
        let along = self.at.value(cx.background_executor().now());
        self.drag = Some(Drag {
            finger,
            from,
            began: along,
            along,
        });
        cx.notify();
    }

    /// What a finger does: whether it has the handle.
    fn touch(&mut self, event: &TouchDragEvent, cx: &mut Context<Self>) -> bool {
        if event.phase == TouchPhase::Started {
            let takes = self.open() && self.drag.is_none();
            if takes {
                self.take(event.position.x, true, cx);
            }
            return takes;
        }
        if self.drag.is_none_or(|drag| !drag.finger) {
            return false;
        }
        match event.phase {
            TouchPhase::Started | TouchPhase::Moved => self.pull(event.position.x, cx),
            TouchPhase::Ended => {
                self.pull(event.position.x, cx);
                self.let_go(true, cx);
            }
            TouchPhase::Cancelled => self.let_go(false, cx),
        }
        true
    }

    fn pull(&mut self, to: Pixels, cx: &mut Context<Self>) {
        let way = self.way();
        if let Some(drag) = &mut self.drag {
            drag.along = (drag.began + f32::from(to - drag.from) / way).clamp(0., 1.);
            cx.notify();
        }
    }

    /// The handle let go: far enough, it sends, unless it was not the person who let it go there (not `sends`).
    fn let_go(&mut self, sends: bool, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        self.at = Course::at(drag.along);
        let sends = sends && drag.along >= ENOUGH && self.open();
        self.go(sends, cx);
        if sends {
            (self.send)(cx);
        }
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.modified() || !matches!(self.is.way.key(&keystroke.key), "enter" | "space" | "right") {
            return;
        }
        cx.stop_propagation();
        if self.open() && self.drag.is_none() {
            self.go(true, cx);
            (self.send)(cx);
            cx.notify();
        }
    }
}

/// What moves the handle while the mouse holds it, wherever in the window that is.
fn follow(cx: &Context<Track>) -> impl IntoElement + use<> {
    let (moving, letting_go) = (cx.weak_entity(), cx.weak_entity());
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    let moved = moving.update(cx, |track, cx| {
                        if event.pressed_button == Some(MouseButton::Left) {
                            track.pull(event.position.x, cx);
                        } else {
                            // Let go where the window did not hear of it: how far along that was is not known.
                            track.let_go(false, cx);
                        }
                    });
                    moved.ok();
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    letting_go.update(cx, |track, cx| track.let_go(true, cx)).ok();
                }
            });
        },
    )
    .absolute()
}

impl Render for Track {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = cx.background_executor().now();
        let along = self.drag.map_or_else(|| self.at.value(now), |drag| drag.along);
        if self.drag.is_none() && self.at.moving(now) {
            window.request_animation_frame();
        }
        let (colors, sent, open, held) = (self.is.colors, self.is.sent, self.open(), self.drag.is_some());
        let by_mouse = self.drag.is_some_and(|drag| !drag.finger);
        let fingers = cx.weak_entity();
        let green = rgb(DONE).into();
        let (ground, edge) = if sent {
            (
                mix_oklab(colors.ground, green, 0.15),
                mix_oklab(colors.ground, green, 0.3),
            )
        } else {
            (colors.fill, colors.line)
        };
        let left = along * self.way();
        // At rest at its end, which is known before the track was ever measured.
        let ended = sent && !held && !self.at.moving(now);
        let measured = cx.weak_entity();
        let measure = canvas(
            move |bounds, window, cx| {
                let here = stay("here", window);
                measured.update(cx, |track, cx| track.drawn(bounds, &here, cx)).ok();
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let label = div()
            .absolute()
            .top_0()
            .bottom_0()
            .flex()
            .items_center()
            .justify_center()
            .text_center()
            .text_size(px(14.))
            .line_height(relative(1.3));
        let label = if sent {
            label
                .left(px(16.))
                .right(px(HANDLE + 16.))
                .font_weight(FontWeight::BOLD)
                .text_color(colors.tone(g2rusl::tree::Tone::Success))
                .child(send::sent())
        } else {
            label
                .left(px(HANDLE + 16. + along * 14.))
                .right(px(16. - along * 14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(colors.soft)
                .opacity((1. - along / 0.55).clamp(0., 1.))
                .child(div().min_w_0().child(self.is.label.clone()))
        };
        let (face, mark) = if sent {
            (green, icon("check", 18., rgb(ON_DONE)))
        } else {
            (colors.ink, self.is.way.icon("chevron-right", 18., colors.ground))
        };
        // A little larger while it is held.
        let grown = if held { HANDLE * 0.02 } else { 0. };
        let handle = div()
            .id("handle")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(face)
            .shadow(vec![css_shadow(0., 2., 8., 0., rgba(0x00000066))])
            .child(mark)
            .child(touched("finger", move |event, _, cx| {
                fingers.update(cx, |track, cx| track.touch(event, cx)).unwrap_or(false)
            }))
            .track_focus(&self.focus.clone().tab_stop(self.is.enabled))
            .on_key_down(cx.listener(|track, event, _, cx| track.key(event, cx)))
            .when(open, |handle| {
                let handle = if held {
                    handle.cursor_grabbing()
                } else {
                    handle.cursor_grab()
                };
                handle.on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|track, event: &MouseDownEvent, _, cx| {
                        track.take(event.position.x, false, cx);
                        cx.stop_propagation();
                    }),
                )
            })
            .focus_ring(Some(&self.focus))
            .ring_color(colors.accent);
        div()
            .relative()
            .w_full()
            .h(px(HIGH))
            .rounded_full()
            .overflow_hidden()
            .bg(ground)
            .border_1()
            .border_color(edge)
            .when(!self.is.enabled, |track| track.opacity(0.4))
            .child(measure)
            .when(!sent, |track| {
                let pulled = div().absolute().left(px(-1.)).top(px(-1.)).h(px(HIGH));
                track.child(pulled.w(px(left + HIGH)).rounded_full().bg(colors.lit))
            })
            .child(label)
            .child(
                div()
                    .absolute()
                    // The edge is in the room around the handle.
                    .map(|handle| match ended {
                        true => handle.right(px(ROOM - 1.)),
                        false => handle.left(px(left + ROOM - 1. - grown)),
                    })
                    .top(px(ROOM - 1. - grown))
                    .size(px(HANDLE + 2. * grown))
                    .child(handle),
            )
            .when(by_mouse, |track| track.child(follow(cx)))
    }
}
