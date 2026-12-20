// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bubble 「✋質問」 under a session's tab, for 5 seconds, when the session comes to wait for an answer, as
//! gasho-web's `components/question-bubble.tsx` (the Beta feature tab-question-bubble, 4rtofl/Gasho.Epic#958).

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
            .map(|frame| follow.toward(to, at(9000 + frame * 16), false))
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
        Bounds, Entity, Pixels, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, WindowVisibility, point,
        px, size,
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

    /// A window `width` wide on s1 of m1, whose worktree /repo runs s1 to s`count`, all idle as gasho-hub first tells
    /// them, with the Beta feature `on` or not.
    fn window(app: &mut TestAppContext, count: usize, on: bool, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.beta = serde_json::from_value(json!({"channel": "beta", "features": [{
                "id": TAB_QUESTION_BUBBLE, "name": "タブの吹き出し", "description": "", "epic": "4rtofl/Gasho.Epic#958",
                "status": "trial", "default": false, "on": on, "chosen": on, "enabled": on,
            }]}))
            .expect("the Beta features");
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
