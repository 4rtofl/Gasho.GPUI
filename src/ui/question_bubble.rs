// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bubble 「✋質問」 under a session's tab, for 5 seconds, when the session comes to wait for an answer, as
//! gasho-web's `components/question-bubble.tsx` (the Beta feature tab-question-bubble, 4rtofl/Gasho.Epic#958); which
//! sessions owe one is [`QuestionBubbles`]. It is the tooltip of EasyUI's AvatarStack turned to come down from the tab:
//! its arrow points up at the tab's middle, and stays there when the bubble keeps within the window. It shows only once
//! the tab is in view and the window is seen: a tab scrolled out of the row of tabs, the worktree's tabs not shown, or
//! the window hidden, keep it owed until then. Drawn over the window, since the row of tabs cuts off what goes out of
//! it: it follows the tab as the row scrolls, and is not drawn while the tab's middle is out of the row.
//! As gasho-web makes the tabs anew for each session's page, the bubble showing goes at once as another session is
//! opened.
//!
//! gpui scales no div: the bubble is laid out at the size its scale gives it (its text, padding and corners), about the
//! arrow's tip, as egpui's AvatarStack lays out its tooltip.

use std::cell::Cell;
use std::f32::consts::SQRT_2;
use std::rc::Rc;
use std::time::{Duration, Instant};

use egpui::motion::{self, Transition};
use gasho_gpui::motion::{Spring, Tween, ease};
use gasho_gpui::question_bubbles::QuestionBubbles;
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Context, Div, Entity, FontWeight, PathBuilder, Pixels, Point, RenderOnce,
    SharedString, Task, WeakEntity, Window, WindowVisibility, canvas, deferred, div, point, prelude::*, px, rgba,
};

use super::anim;
use super::theme::{RADIUS_MD, TwShadow, rgb};
use super::{Root, Screen};

/// How long the bubble shows.
const SHOWN_FOR: Duration = Duration::from_secs(5);
/// How much of the tab must be in the row for it to be in view.
const IN_VIEW: f32 = 0.6;
/// The room the bubble keeps from the window's edges.
const MARGIN: f32 = 8.;
/// How far the arrow keeps from the bubble's ends.
const ARROW_INSET: f32 = 10.;
/// The bubble's border: its arrow is placed from inside it.
const BORDER: f32 = 1.;
/// The gap between the tab's bottom and the bubble's top (the arrow's tip is in it).
const GAP: f32 = 6.;
/// How fast the bubble catches up with its tab as the row scrolls: the share of the way left that it closes in a second
/// is 1 - e^-FOLLOW, the same whatever the frame rate.
const FOLLOW: f32 = 14.;
/// The longest step one frame takes, in seconds: after a frame that came late, it jumps less.
const MAX_STEP: f32 = 0.1;
/// How it comes and goes: `{ type: "spring", stiffness: 450, damping: 25 }`.
const SPRING: Spring = Spring::new(450., 25., 1.);
/// With less motion, it fades alone: `{ duration: 0.15 }`, by easeOut, as framer-motion has the browser fade it.
const FADE: Tween = Tween::new(150, ease::FRAMER_EASE_OUT);
/// `bg-[#121214]`.
const GROUND: u32 = 0x121214;
/// `border-white/10`.
const EDGE: u32 = 0xffffff1a;
/// Over all else, as gasho-web's `z-[110]`.
const PRIORITY: usize = super::window_controls::PRIORITY + 1;

/// Whether a tab shows its bubble, kept while its tabs are drawn, as gasho-web's QuestionBubble keeps it: the tabs
/// drawn anew (another session opened, as gasho-web makes them anew for each session's page, or none drawn for a frame)
/// show none, and one showing goes at once.
#[derive(Default)]
struct Showing {
    /// What ends it after [`SHOWN_FOR`], while it shows.
    ends: Option<Task<()>>,
}

impl Root {
    /// The tab of the session `session_id` of `machine` is in view, in a window that is seen: it shows its bubble
    /// (`showing`) for [`SHOWN_FOR`], if it owes it.
    fn question_bubble_in_view(
        &mut self,
        machine: &str,
        session_id: &str,
        showing: &Entity<Showing>,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if !live.question_bubbles.shown(machine, session_id) {
            return;
        }
        // Its tab is drawn again as it changes (`Window::use_keyed_state`).
        showing.update(cx, |showing, cx| {
            // One still showing goes on to its end, as gasho-web's.
            if showing.ends.is_none() {
                showing.ends = Some(cx.spawn(async move |showing, cx| {
                    cx.background_executor().timer(SHOWN_FOR).await;
                    showing
                        .update(cx, |showing, cx| {
                            showing.ends = None;
                            cx.notify();
                        })
                        .ok();
                }));
                cx.notify();
            }
        });
    }

    /// The window has come to be seen, or is no longer: a tab's bubble waits for it to be seen.
    pub(super) fn window_visibility_changed(
        &mut self,
        visibility: WindowVisibility,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if visibility.is_visible() {
            cx.notify();
        }
    }
}

/// Where a tab was laid out in the frame being drawn, and the part of the row of tabs that shows.
#[derive(Clone, Copy, Debug)]
struct Seen {
    tab: Bounds<Pixels>,
    row: Bounds<Pixels>,
}

/// What the tab of the session `session_id` of `machine` holds while the Beta feature is on, on the page of the session
/// `page`: what reads where the tab is, which has the tab show its bubble once it is in view while it owes it, and the
/// bubble.
pub(super) fn in_tab(
    bubbles: &QuestionBubbles,
    page: &str,
    machine: &str,
    session_id: &str,
    cx: &Context<Root>,
) -> TabBubble {
    TabBubble {
        root: cx.entity().downgrade(),
        owed: bubbles.owes(machine, session_id),
        machine: machine.to_owned(),
        session_id: session_id.to_owned(),
        page: page.to_owned(),
    }
}

/// [`in_tab`].
#[derive(IntoElement)]
pub(super) struct TabBubble {
    root: WeakEntity<Root>,
    owed: bool,
    machine: String,
    session_id: String,
    page: String,
}

impl RenderOnce for TabBubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            root,
            owed,
            machine,
            session_id,
            page,
        } = self;
        let key = |part: &str| SharedString::from(format!("question-bubble-{part}-{page}-{session_id}"));
        let showing = window.use_keyed_state(key("showing"), cx, |_, _| Showing::default());
        let shown = showing.read(cx).ends.is_some();
        let reduce = anim::motion_reduced(cx);
        let transition: Transition = if reduce {
            motion::Tween::from(FADE).into()
        } else {
            motion::Spring::from(SPRING).into()
        };
        let look = motion::presence(window, cx, key("presence"), shown, transition)
            .map(|progress| Look::at(progress, shown, reduce));
        let follow = look.map(|_| window.use_keyed_state(key("follow"), cx, |_, _| Follow::default()));
        let seen: Rc<Cell<Option<Seen>>> = Rc::default();
        let bubble = look.zip(follow).map(|(look, follow)| Bubble {
            selector: format!("question-bubble-{session_id}"),
            look,
            reduce,
            follow,
            seen: seen.clone(),
        });
        let read = canvas(
            move |tab, window, cx| {
                // The tab is cut to the part of the row that shows, which scrolls.
                let row = window.content_mask().bounds;
                seen.set(Some(Seen { tab, row }));
                if owed && window.is_visible() && in_view(tab, row) {
                    cx.defer(move |cx| {
                        root.update(cx, |root, cx| {
                            root.question_bubble_in_view(&machine, &session_id, &showing, cx);
                        })
                        .ok();
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full();
        div().absolute().inset_0().child(read).children(bubble)
    }
}

/// The bubble at `look`, under the tab `seen` tells of, where `follow` has it.
#[derive(IntoElement)]
struct Bubble {
    /// Its face's, for the tests.
    selector: String,
    look: Look,
    reduce: bool,
    follow: Entity<Follow>,
    seen: Rc<Cell<Option<Seen>>>,
}

impl RenderOnce for Bubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            selector,
            look,
            reduce,
            follow,
            seen,
        } = self;
        let place_face = move |window: &mut Window, cx: &mut App| -> Option<AnyElement> {
            let seen = seen.get()?;
            let target = point(seen.tab.center().x, seen.tab.bottom() + px(GAP));
            let now = cx.background_executor().now();
            let at = follow.update(cx, |follow, _| follow.toward(target, now, reduce));
            if at != target {
                window.request_animation_frame();
            }
            if target.x < seen.row.left() || target.x > seen.row.right() {
                return None;
            }
            let arrow = Rc::new(Cell::new(0.));
            let mut face = face(selector, look, arrow.clone()).into_any_element();
            let laid = face.layout_as_root(AvailableSpace::min_size(), window, cx);
            // gasho-web places it by its `offsetWidth`, which its scale leaves as it is.
            let width = f32::from(laid.width) / look.scale;
            let (left, tip) = place(f32::from(at.x), width, f32::from(window.viewport_size().width));
            arrow.set(tip * look.scale);
            // Scaled about the arrow's tip.
            let origin = point(px(left + tip * (1. - look.scale)), at.y + px(look.y));
            face.prepaint_at(origin, window, cx);
            Some(face)
        };
        deferred(
            canvas(
                move |_, window, cx| place_face(window, cx),
                |_, face, window, cx| {
                    if let Some(mut face) = face {
                        face.paint(window, cx);
                    }
                },
            )
            .absolute(),
        )
        .with_priority(PRIORITY)
    }
}

/// The bubble's face at `look` (`rounded-md border border-white/10 bg-[#121214] px-3 py-1.5 text-xs font-medium
/// text-white shadow-xl`), its text, padding and corners scaled; its arrow points up from `arrow` px off its left.
fn face(selector: String, look: Look, arrow: Rc<Cell<f32>>) -> Div {
    let k = look.scale;
    div()
        .debug_selector(move || selector)
        .relative()
        .flex_none()
        .whitespace_nowrap()
        .rounded(px(RADIUS_MD * k))
        .border_1()
        .border_color(rgba(EDGE))
        .bg(rgb(GROUND))
        .px(px(12. * k))
        .py(px(6. * k))
        .text_size(px(12. * k))
        .line_height(px(16. * k))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(0xffffff))
        .shadow(TwShadow::Xl.layers())
        .opacity(look.opacity)
        .child("✋質問")
        .child(arrow_up(k, arrow))
}

/// The arrow (`absolute -top-1 h-2 w-2 -translate-x-1/2 rotate-45 border-t border-l border-white/10 bg-[#121214]`): an
/// 8px square turned 45°, at `k` of its size, its middle `at` px off the bubble's left on its top inside the border, and
/// its two upper edges bordered: drawn over the bubble's border, it points up at the tab.
fn arrow_up(k: f32, at: Rc<Cell<f32>>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |inside, (), window, _| {
            let x = f32::from(inside.left()) - BORDER + at.get();
            let y = f32::from(inside.top());
            let half = 4. * SQRT_2 * k;
            let corner = |x: f32, y: f32| point(px(x), px(y));
            let mut fill = PathBuilder::fill();
            fill.move_to(corner(x, y - half));
            fill.line_to(corner(x + half, y));
            fill.line_to(corner(x, y + half));
            fill.line_to(corner(x - half, y));
            fill.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, rgb(GROUND));
            }
            // A border is drawn inside the edge: its middle is half its width in.
            let inset = BORDER / 2. * SQRT_2;
            let mut edge = PathBuilder::stroke(px(BORDER));
            edge.move_to(corner(x - half + inset, y));
            edge.line_to(corner(x, y - half + inset));
            edge.line_to(corner(x + half - inset, y));
            if let Ok(path) = edge.build() {
                window.paint_path(path, rgba(EDGE));
            }
        },
    )
    // Without its insets, it would be laid out under the text, where it would be in the bubble's flow.
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Where a bubble `width` wide goes across, under the point `x` of a window `window` wide: its left, within the window
/// [`MARGIN`] off its edges, and how far from it its arrow points, [`ARROW_INSET`] at least from its ends.
fn place(x: f32, width: f32, window: f32) -> (f32, f32) {
    let left = (x - width / 2.).min(window - MARGIN - width).max(MARGIN);
    let tip = (x - left).min(width - ARROW_INSET).max(ARROW_INSET);
    (left, tip)
}

/// Whether a tab laid out at `tab` is in view in the row of tabs, of which `row` shows: [`IN_VIEW`] of it at least, as
/// gasho-web's IntersectionObserver sees it.
fn in_view(tab: Bounds<Pixels>, row: Bounds<Pixels>) -> bool {
    let shown = |from: Pixels, to: Pixels, row_from: Pixels, row_to: Pixels| {
        (f32::from(to).min(f32::from(row_to)) - f32::from(from).max(f32::from(row_from))).max(0.)
    };
    let across = shown(tab.left(), tab.right(), row.left(), row.right());
    let down = shown(tab.top(), tab.bottom(), row.top(), row.bottom());
    let area = f32::from(tab.size.width) * f32::from(tab.size.height);
    area > 0. && across * down >= IN_VIEW * area
}

/// How the bubble looks on its way: its scale, how far below its place it is (above it below 0), and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    scale: f32,
    y: f32,
    opacity: f32,
}

impl Look {
    /// `progress` of the way from hidden (0) to shown (1), and past 1 where the spring takes it: coming while `shown`,
    /// else going. With less motion (`reduce`), it only fades.
    fn at(progress: f32, shown: bool, reduce: bool) -> Self {
        let opacity = progress.clamp(0., 1.);
        if reduce {
            return Self {
                scale: 1.,
                y: 0.,
                opacity,
            };
        }
        // `initial={{ y: -6, scale: 0.85 }}`, `exit={{ y: -4, scale: 0.9 }}`.
        let (scale, y) = if shown { (0.85, -6.) } else { (0.9, -4.) };
        Self {
            scale: motion::lerp(scale, 1., progress),
            y: motion::lerp(y, 0., progress),
            opacity,
        }
    }
}

/// Where the bubble is drawn as it follows its tab, from frame to frame.
#[derive(Debug, Default)]
struct Follow {
    at: Option<Point<Pixels>>,
    /// The time of the last frame while it was on its way: the frame after it came to rest is the first of a move.
    last: Option<Instant>,
}

impl Follow {
    /// Where the bubble is drawn at `now`, towards `target`, under the tab's middle: lerped there, or there at once
    /// with less motion (`reduce`).
    fn toward(&mut self, target: Point<Pixels>, now: Instant, reduce: bool) -> Point<Pixels> {
        let at = match self.at {
            Some(at) if !reduce => {
                let step = self.last.map_or(0., |last| {
                    now.saturating_duration_since(last).as_secs_f32().min(MAX_STEP)
                });
                let k = 1. - (-FOLLOW * step).exp();
                let moved = point(at.x + (target.x - at.x) * k, at.y + (target.y - at.y) * k);
                // At rest: no fraction of a pixel left over.
                let rests = (target.x - moved.x).abs() < px(0.1) && (target.y - moved.y).abs() < px(0.1);
                if rests { target } else { moved }
            }
            _ => target,
        };
        self.at = Some(at);
        self.last = (at != target).then_some(now);
        at
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui::{Bounds, point, px, size};

    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_bubble_keeps_8px_within_the_window_and_its_arrow_points_at_the_tab_s_middle_10px_at_least_from_its_ends() {
        // Room on both sides: centered under the tab's middle.
        assert_eq!(place(500., 60., 1200.), (470., 30.));
        // By the left edge: 8px off it, the arrow still under the tab's middle.
        assert_eq!(place(20., 60., 1200.), (8., 12.));
        // Nearer: the arrow keeps 10px from the bubble's end.
        assert_eq!(place(4., 60., 1200.), (8., 10.));
        // By the right edge, alike.
        assert_eq!(place(1180., 60., 1200.), (1132., 48.));
        assert_eq!(place(1199., 60., 1200.), (1132., 50.));
    }

    #[test]
    fn a_tab_is_in_view_with_60_percent_of_it_in_the_row() {
        let row = Bounds::new(point(px(100.), px(0.)), size(px(400.), px(37.)));
        let tab = |left: f32| Bounds::new(point(px(left), px(0.)), size(px(100.), px(36.)));
        assert!(in_view(tab(200.), row));
        assert!(in_view(tab(439.), row), "61% in, at the right end");
        assert!(!in_view(tab(442.), row), "58% in");
        assert!(in_view(tab(61.), row), "61% in, at the left end");
        assert!(!in_view(tab(58.), row));
        assert!(!in_view(tab(600.), row));
    }

    #[test]
    fn the_bubble_comes_down_from_85_percent_and_goes_up_to_90_or_only_fades_with_less_motion() {
        let coming = Look::at(0., true, false);
        assert!(
            near(coming.scale, 0.85) && near(coming.y, -6.) && near(coming.opacity, 0.),
            "{coming:?}"
        );
        let shown = Look::at(1., true, false);
        assert!(
            near(shown.scale, 1.) && near(shown.y, 0.) && near(shown.opacity, 1.),
            "{shown:?}"
        );
        // Past its place, where the spring takes it: larger and lower, as opaque as it gets.
        let past = Look::at(1.1, true, false);
        assert!(past.scale > 1. && past.y > 0. && near(past.opacity, 1.), "{past:?}");
        let going = Look::at(0., false, false);
        assert!(
            near(going.scale, 0.9) && near(going.y, -4.) && near(going.opacity, 0.),
            "{going:?}"
        );
        let half = Look::at(0.5, false, false);
        assert!(
            near(half.scale, 0.95) && near(half.y, -2.) && near(half.opacity, 0.5),
            "{half:?}"
        );
        for shown in [true, false] {
            let still = Look::at(0.5, shown, true);
            assert!(
                near(still.scale, 1.) && near(still.y, 0.) && near(still.opacity, 0.5),
                "{still:?}"
            );
        }
    }

    #[test]
    fn the_bubble_catches_up_with_its_tab_as_gasho_web_s_does_or_keeps_to_it_with_less_motion() {
        let start = Instant::now();
        let at = |millis: u64| start + Duration::from_millis(millis);
        let from = point(px(100.), px(43.));
        let to = point(px(200.), px(43.));
        let mut follow = Follow::default();
        assert_eq!(follow.toward(from, at(0), false), from, "where the tab is, at first");
        // The tab moved 100px: the frame it is seen in, the bubble is where it was; 50ms on, it has closed
        // 1 - e^(-14 × 0.05) of the way.
        assert_eq!(follow.toward(to, at(1000), false), from);
        let x = f32::from(follow.toward(to, at(1050), false).x);
        assert!(near(x, 100. + 100. * (1. - (-0.7f32).exp())), "{x}");
        // A frame that comes late is taken as 100ms.
        let late = f32::from(follow.toward(to, at(9000), false).x);
        assert!(near(late, x + (200. - x) * (1. - (-1.4f32).exp())), "{late}");
        // It comes to rest on the tab, with no fraction of a pixel left over.
        let rest = (1..=20)
            .map(|frame| follow.toward(to, at(9000 + frame * 50), false))
            .position(|now| now == to);
        assert!(rest.is_some(), "at rest within 20 frames");
        // With less motion, it keeps to the tab.
        let mut still = Follow::default();
        still.toward(from, at(0), true);
        assert_eq!(still.toward(to, at(16), true), to);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod in_window {
    use std::time::Duration;

    use gasho_gpui::state::TAB_QUESTION_BUBBLE;
    use gpui::{
        Bounds, Entity, Modifiers, Pixels, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
        WindowVisibility, point, px, size,
    };
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::session_tabs::{Unread, session_status_dot};
    use super::super::tests::root_for_test;
    use super::super::theme::{Ping, StatusDot};
    use super::super::{Root, Screen, anim, ws};
    use super::*;

    /// m1, connected, whose worktree /repo runs s1 to s`count` in the order they started, idle but `waiting`.
    fn machine(count: usize, waiting: Option<&str>) -> ws::Event {
        let sessions: Vec<Value> = (1..=count)
            .map(|i| {
                let id = format!("s{i}");
                let status = if waiting == Some(id.as_str()) {
                    "waiting"
                } else {
                    "idle"
                };
                json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": status, "startedAt": i})
            })
            .collect();
        let machine =
            json!({"type": "machine", "machine": {"id": "m1", "name": "box", "connected": true, "sessions": sessions}});
        ws::Event::Message(serde_json::from_value(machine).expect("a machine"))
    }

    /// gasho-hub tells `event`.
    fn tell(root: &Entity<Root>, cx: &mut VisualTestContext, event: ws::Event) {
        root.update(cx, |root, cx| root.ws_event(event, cx));
        draw(root, cx);
    }

    /// Drawn again, at the clock's time.
    fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// The clock moved on by `millis`, a frame drawn every 50ms.
    fn wait(root: &Entity<Root>, cx: &mut VisualTestContext, millis: u64) {
        for _ in 0..millis / 50 {
            cx.executor().advance_clock(Duration::from_millis(50));
            draw(root, cx);
        }
    }

    /// The Beta features, with tab-question-bubble `on` or not.
    fn beta(on: bool) -> Value {
        json!({"channel": "beta", "features": [{
            "id": TAB_QUESTION_BUBBLE, "name": "タブの吹き出し", "description": "", "epic": "4rtofl/Gasho.Epic#958",
            "status": "trial", "default": false, "on": on, "chosen": on, "enabled": on,
        }]})
    }

    /// A window `width` wide on s1 of m1, whose worktree /repo runs s1 to s`count`, all idle as gasho-hub first tells
    /// them, with the Beta feature `on` or not.
    fn window(app: &mut TestAppContext, count: usize, on: bool, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.beta = serde_json::from_value(beta(on)).expect("the Beta features");
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        tell(&root, cx, machine(count, None));
        (root, cx)
    }

    fn tab(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
        // gpui looks up only a `&'static str`.
        cx.debug_bounds(format!("tab-{id}").leak()).expect("the tab is drawn")
    }

    fn bubble(cx: &mut VisualTestContext, id: &str) -> Option<Bounds<Pixels>> {
        cx.debug_bounds(format!("question-bubble-{id}").leak())
    }

    /// Whether the bubble of `id` is drawn under the middle of its tab, `GAP` below it.
    fn under_its_tab(cx: &mut VisualTestContext, id: &str) -> bool {
        let (tab, face) = (tab(cx, id), bubble(cx, id).expect("the bubble is drawn"));
        (face.center().x - tab.center().x).abs() < px(0.5) && face.top() == tab.bottom() + px(GAP)
    }

    /// A mouse's wheel turned `lines` over the tabs: down scrolls them right.
    fn wheel(root: &Entity<Root>, cx: &mut VisualTestContext, lines: f32) {
        let row = cx.debug_bounds("tabs").expect("the tabs' row");
        cx.simulate_event(ScrollEvent {
            position: row.center(),
            delta: ScrollDelta::Lines(point(0., lines)),
            ..Default::default()
        });
        draw(root, cx);
    }

    // gasho-web's QuestionBubble: a session that comes to wait for an answer has 「✋質問」 under its tab's middle for
    // 5 seconds, once each time it comes to wait.
    #[test]
    fn a_session_that_comes_to_wait_shows_the_bubble_under_its_tab_for_5_seconds() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 3, true, 1200.);
        assert_eq!(bubble(cx, "s2"), None);
        tell(&root, cx, machine(3, Some("s2")));
        draw(&root, cx);
        assert!(bubble(cx, "s2").is_some(), "it shows");
        wait(&root, cx, 1000);
        assert!(under_its_tab(cx, "s2"));
        // `px-3 py-1.5 text-xs` in a border of 1px.
        assert_eq!(bubble(cx, "s2").map(|face| face.size.height), Some(px(30.)));
        wait(&root, cx, 3900);
        assert!(bubble(cx, "s2").is_some(), "4.9 seconds on");
        wait(&root, cx, 1000);
        assert_eq!(bubble(cx, "s2"), None, "gone after 5 seconds");
        // Still waiting: not again.
        tell(&root, cx, machine(3, Some("s2")));
        wait(&root, cx, 100);
        assert_eq!(bubble(cx, "s2"), None);
        // Answered, and waiting again: once more.
        tell(&root, cx, machine(3, None));
        tell(&root, cx, machine(3, Some("s2")));
        draw(&root, cx);
        assert!(bubble(cx, "s2").is_some());
    }

    // Off, only the session's dot tells, pinging in amber as before.
    #[test]
    fn with_the_beta_feature_off_only_the_dot_tells() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 3, false, 1200.);
        tell(&root, cx, machine(3, Some("s2")));
        wait(&root, cx, 500);
        assert_eq!(bubble(cx, "s2"), None);
        let dot = root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            let machine = &live.machines.list[0];
            let session = machine.sessions.iter().find(|s| s.session_id == "s2").expect("s2");
            session_status_dot(machine, session, &Unread::of(&live.machines))
        });
        assert!(
            matches!(
                dot,
                StatusDot::Dot {
                    ping: Ping::Pinging,
                    ..
                }
            ),
            "{dot:?}"
        );
    }

    // As gasho-web's waits for its IntersectionObserver: out of the row's view, the bubble waits for its tab to be
    // scrolled into it. It then follows the tab as the row scrolls, catching up with it (at once with less motion), and
    // is not drawn while the tab's middle is out of the row.
    #[test]
    fn the_bubble_waits_for_its_tab_to_come_into_the_row_s_view_and_follows_it_as_the_row_scrolls() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 12, true, 900.);
        let row = cx.debug_bounds("tabs").expect("the tabs' row");
        assert!(tab(cx, "s12").left() > row.right(), "out of view");
        tell(&root, cx, machine(12, Some("s12")));
        wait(&root, cx, 6000);
        assert_eq!(bubble(cx, "s12"), None, "owed while out of view");
        // Scrolled to the right end: in view.
        wheel(&root, cx, -1000.);
        draw(&root, cx);
        assert!(bubble(cx, "s12").is_some(), "it shows");
        wait(&root, cx, 1000);
        assert!(under_its_tab(cx, "s12"));
        // Scrolled back 48px: where it was, the frame the tab moves; then it catches up.
        let was = bubble(cx, "s12").expect("the bubble is drawn");
        wheel(&root, cx, 3.);
        assert_eq!(bubble(cx, "s12").map(|face| face.left()), Some(was.left()));
        wait(&root, cx, 1000);
        assert!(under_its_tab(cx, "s12"));
        // With less motion, it keeps to the tab.
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        wheel(&root, cx, 2.);
        assert!(under_its_tab(cx, "s12"));
        // Back to the left end: the tab's middle out of the row, the bubble is not drawn.
        wheel(&root, cx, 1000.);
        assert_eq!(bubble(cx, "s12"), None);
    }

    // gasho-web makes the tabs anew for each session's page: once another session is opened, the bubble showing goes at
    // once, and the new page's tab owes none, as the bubble was shown.
    #[test]
    fn a_bubble_showing_goes_at_once_once_another_session_is_opened() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 3, true, 1200.);
        tell(&root, cx, machine(3, Some("s2")));
        wait(&root, cx, 500);
        assert!(bubble(cx, "s2").is_some(), "it shows");
        let s3 = tab(cx, "s3");
        cx.simulate_click(point(s3.left() + px(16.), s3.center().y), Modifiers::none());
        draw(&root, cx);
        assert_eq!(bubble(cx, "s2"), None);
        wait(&root, cx, 1000);
        assert_eq!(bubble(cx, "s2"), None, "not again");
    }

    // As gasho-web's goes with its QuestionBubble once the Beta feature is off: at once, as the tabs are drawn again.
    #[test]
    fn a_bubble_showing_goes_at_once_once_the_beta_feature_is_off() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 3, true, 1200.);
        tell(&root, cx, machine(3, Some("s2")));
        wait(&root, cx, 500);
        assert!(bubble(cx, "s2").is_some(), "it shows");
        let off = json!({"type": "beta", "beta": beta(false)});
        tell(
            &root,
            cx,
            ws::Event::Message(serde_json::from_value(off).expect("the Beta features")),
        );
        assert_eq!(bubble(cx, "s2"), None);
    }

    // As gasho-web's waits for `document.visibilityState`: while the window is not seen, the bubble waits.
    #[test]
    fn the_bubble_waits_for_the_window_to_be_seen() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 3, true, 1200.);
        cx.simulate_visibility_change(WindowVisibility::Hidden);
        tell(&root, cx, machine(3, Some("s2")));
        wait(&root, cx, 6000);
        assert_eq!(bubble(cx, "s2"), None, "owed while the window is not seen");
        cx.simulate_visibility_change(WindowVisibility::Visible);
        cx.run_until_parked();
        assert!(bubble(cx, "s2").is_some(), "it shows");
    }
}
