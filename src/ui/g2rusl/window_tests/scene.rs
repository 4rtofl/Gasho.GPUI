// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The solids of the cards in the window (4rtofl/Gasho.GPUI#788): each test names the condition of the issue it is for
//! (完了の条件). What they are made into and how they are drawn is tried in
//! `crates/core/tests/suite/reply_visual_scene.rs`, and how finely in `reply_visual_pace.rs` beside it.

use gasho_gpui::i18n::{self, ARABIC};
use gasho_gpui::reply_visual::model::draw::View;
use gpui::{ScrollDelta, ScrollEvent};

use super::super::parts::Way;
use super::super::scene::{Rest, Stage, in_shape, inside, up_to_rest};
use super::*;
use crate::ui::touch::set_for_test;

const PLANE: &str = include_str!("../../../../tests/fixtures/g2rusl/plane.g2");
const VALLEY: &str = include_str!("../../../../tests/fixtures/g2rusl/valley.g2");

/// Two balls that are pressed, the one in front of the other, and a value that is how high they are.
const BALLS: &str = r#"state on = "none"
state up = 0
<Card title="玉">
  <Scene width={400} height={300} size={10} yaw={0} pitch={0} label="手前と奥の玉">
    <Sphere x={0} y={up} z={-3} r={2.5} bind={on} value="far" />
    <Sphere x={0} y={up} z={2} r={1} bind={on} value="near" />
    <Mark x={-4} y={3} z={0} bind={on} value="mark">印</Mark>
  </Scene>
  <Slider bind={up} label="高さ" min={0} max={2} step={1} />
  <Text>{`今は ${on}`}</Text>
  <Send text={`${on} で進めてください。`}>送る</Send>
</Card>"#;

/// As many balls as a text may have, each as large as the picture.
const MANY: &str = r#"state up = 0
<Card title="たくさん">
  <Scene width={400} height={300} size={10} label="重なる玉">
    <Each of={range(0, 200)} as="i">
      <Sphere x={i / 100} y={up} z={0} r={5} opacity={0.5} />
      <Sphere x={0} y={i / 100} z={0} r={5} />
      <Box x={0} y={0} z={i / 100} w={8} h={8} d={8} />
      <Tube x1={-5} y1={0} z1={0} x2={5} y2={i / 100} z2={0} r={3} />
    </Each>
  </Scene>
  <Slider bind={up} label="高さ" min={0} max={2} step={1} />
</Card>"#;

/// Reads the one scene of the one card: of the places it was drawn at, as in the conversation and on a page of it, the one
/// it is at now.
fn stage<T>(read: impl FnOnce(&Stage) -> T) -> T {
    let card = the_card();
    let stages = card.scenes.borrow();
    let mut at: Vec<_> = stages.values().collect();
    if at.len() > 1 {
        at.retain(|stage| stage.is_placed());
    }
    assert_eq!(at.len(), 1, "one scene");
    read(at[0])
}

/// The way the picture that is there looks at its scene.
fn seen() -> View {
    stage(Stage::seen).expect("a picture").0
}

/// Goes on until the picture is the fine one of what is to be seen.
fn until_still(cx: &mut VisualTestContext) {
    for _ in 0..200 {
        frame(cx, 16);
        if stage(Stage::is_settled) {
            // The one after what moved, and the fine one after that.
            for _ in 0..12 {
                frame(cx, 16);
            }
            if stage(Stage::is_settled) {
                return;
            }
        }
    }
    panic!("it does not come to rest");
}

fn drag(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, by: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        cx.simulate_mouse_move(from + by * (step as f32 / 4.), MouseButton::Left, Modifiers::none());
    }
}

fn let_go(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

// 完了の条件 1: every example is drawn, beside the rest and over it.
#[test]
fn the_solids_of_a_card_are_drawn() {
    for source in [HELIX, PLANE, VALLEY, BALLS] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, source);
        for width in [1400., 500.] {
            wide(&root, cx, width);
            for _ in 0..3 {
                frame(cx, 16);
            }
            let scene = shown(cx, "g2-scene-0");
            assert!(scene.size.width > px(100.) && scene.size.height > px(60.), "{scene:?}");
            assert!(stage(Stage::has_picture), "{width}: {source}");
        }
        assert_eq!(the_card().trouble(), None);
    }
}

// 完了の条件 1: a card is laid out by a width it does not have, until it is known: a picture for that is not stretched.
#[test]
fn a_picture_for_another_room_keeps_its_shape() {
    let room = Bounds::new(point(px(10.), px(20.)), size(px(300.), px(200.)));
    let place = |wide, high| in_shape(room, [wide, high]);
    assert_eq!(place(900., 600.), room);
    // As wide as the room, for what is in it to be as large, and in the middle.
    let low = place(1200., 75.);
    assert_eq!(low.size, size(px(300.), px(18.75)));
    assert_eq!(low.center(), room.center());
    let high = place(160., 200.);
    assert_eq!(high.size, size(px(300.), px(375.)));
    assert_eq!(high.center(), room.center());
}

// 完了の条件 7: gpui keeps the pictures side by side, and one drawn larger than it is has the next one's at its edge.
#[test]
fn a_picture_is_shown_without_its_outermost_pixels() {
    let place = Bounds::new(point(px(10.), px(20.)), size(px(300.), px(200.)));
    let shown = inside(place, [75., 50.]);
    assert_eq!(shown, Bounds::new(point(px(14.), px(24.)), size(px(292.), px(192.))));
}

// 完了の条件 2
#[test]
fn a_drag_turns_the_solids_and_they_stay_as_they_were_let_go() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, BALLS);
    until_still(cx);
    assert!(near(seen().yaw, 0.) && near(seen().pitch, 0.));
    let from = shown(cx, "g2-scene-0").center();
    let by = point(px(60.), px(20.));
    drag(cx, from, by);
    frame(cx, 16);
    frame(cx, 16);
    assert!(
        seen().yaw > 0.1 && seen().pitch > 0.05,
        "as it is dragged: {:?}",
        seen()
    );
    let_go(cx, from + by);
    until_still(cx);
    let turned = seen();
    assert!(near(turned.yaw, 0.6) && near(turned.pitch, 0.2), "{turned:?}");
    // The pointer moved on turns them no more, and nothing was pressed.
    cx.simulate_mouse_move(from, None, Modifiers::none());
    until_still(cx);
    assert_eq!(seen(), turned);
    assert!(words().contains("今は none"), "{}", words());
    // And it goes on from there, no further than from right over them.
    drag(cx, from, point(px(-60.), px(400.)));
    let_go(cx, from);
    until_still(cx);
    assert!(near(seen().yaw, 0.) && near(seen().pitch, std::f32::consts::FRAC_PI_2));
}

// 完了の条件 2: with the arrows, while it has the focus.
#[test]
fn the_arrow_keys_turn_the_solids() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    until_still(cx);
    cx.simulate_keystrokes("right");
    until_still(cx);
    assert!(near(seen().yaw, 0.), "without the focus");
    tab_until(&root, cx, |at| at.ends_with("g2-scene-0"));
    cx.simulate_keystrokes("right right up");
    until_still(cx);
    let degrees = |radians: f32| radians.to_degrees().round();
    assert_eq!((degrees(seen().yaw), degrees(seen().pitch)), (20., -10.));
    cx.simulate_keystrokes("left down shift-left");
    until_still(cx);
    assert_eq!((degrees(seen().yaw), degrees(seen().pitch)), (10., 0.));
}

// 完了の条件 2: those a clock turns are held as they are taken, and go on from where they are let go.
#[test]
fn solids_that_turn_are_held_still() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, HELIX);
    let go_on = |cx: &mut VisualTestContext| {
        for _ in 0..4 {
            frame(cx, 50);
        }
        seen().yaw
    };
    let before = go_on(cx);
    let moved = go_on(cx);
    assert!(moved > before, "{before} to {moved}");
    let at = shown(cx, "g2-scene-0").center();
    let by = point(px(50.), px(0.));
    drag(cx, at, by);
    let held = go_on(cx);
    assert!(held > moved + 0.4, "{moved} to {held}");
    assert!(near(go_on(cx), held));
    let_go(cx, at + by);
    let after = go_on(cx);
    assert!(after > held && after < held + 0.3, "{held} to {after}");
}

// 完了の条件 2: those held as the page is turned are let go, by the mouse or by a finger: nothing here hears of where that
// was. They stay as they were turned, also where their picture was let go of since, and a clock turns them again as the
// page is shown again.
#[test]
fn solids_held_as_the_page_is_turned_are_let_go() {
    let mut app = TestAppContext::single();
    let (root, cx) = paged(&mut app, HELIX);
    assert!(is_shown(cx, "g2-card"), "it is read");
    let go_on = |cx: &mut VisualTestContext| {
        for _ in 0..4 {
            frame(cx, 50);
        }
        seen().yaw
    };
    let touch = |cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>| {
        cx.simulate_event(TouchEvent {
            id: TouchId(3),
            phase,
            position,
            predicted_position: None,
            force: None,
        });
    };
    for (by_finger, long) in [(false, false), (true, false), (false, true), (true, true)] {
        let before = go_on(cx);
        let at = shown(cx, "g2-scene-0").center();
        let by = point(px(50.), px(0.));
        if by_finger {
            touch(cx, TouchPhase::Started, at);
            for step in 1..=4 {
                touch(cx, TouchPhase::Moved, at + by * (step as f32 / 4.));
            }
        } else {
            drag(cx, at, by);
        }
        let held = go_on(cx);
        assert!(held > before + 0.4, "a finger: {by_finger}: {before} to {held}");
        assert!(near(go_on(cx), held), "a finger: {by_finger}: held still");

        page(&root, cx, 1);
        if by_finger {
            touch(cx, TouchPhase::Ended, at + by);
        } else {
            let_go(cx, at + by);
        }
        if long {
            cx.executor().advance_clock(Duration::from_secs(5));
            cx.run_until_parked();
            assert!(!the_card().scenes.borrow().values().any(Stage::has_picture));
        }
        page(&root, cx, 0);
        let back = go_on(cx);
        let after = go_on(cx);
        assert!(
            back > held - 0.01 && back < held + 0.3,
            "a finger: {by_finger}, long: {long}: {held} to {back}"
        );
        assert!(
            after > back,
            "a finger: {by_finger}, long: {long}: they turn again: {back} to {after}"
        );
    }
}

// 完了の条件 2: nor are those held that went from a card that stays, let go meanwhile, as they come back.
#[test]
fn solids_that_go_while_they_are_held_come_back_let_go() {
    const GOES: &str = r#"state show = "出す"
live t = clock(1)
<Card title="消える立体">
  <Segment bind={show} label="表示"><Option value="出す" /><Option value="隠す" /></Segment>
  <If test={show == "出す"}>
    <Scene width={400} height={300} size={10} yaw={t * 24} pitch={0} label="回る箱">
      <Box x={0} y={0} z={0} w={4} h={4} d={4} />
    </Scene>
  </If>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, GOES);
    assert!(is_shown(cx, "g2-card"), "it is read");
    let go_on = |cx: &mut VisualTestContext| {
        for _ in 0..4 {
            frame(cx, 50);
        }
        seen().yaw
    };
    let touch = |cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>| {
        cx.simulate_event(TouchEvent {
            id: TouchId(4),
            phase,
            position,
            predicted_position: None,
            force: None,
        });
    };
    let by = point(px(50.), px(0.));
    for by_finger in [false, true] {
        go_on(cx);
        let at = shown(cx, "g2-scene-0").center();
        if by_finger {
            touch(cx, TouchPhase::Started, at);
            for step in 1..=4 {
                touch(cx, TouchPhase::Moved, at + by * (step as f32 / 4.));
            }
        } else {
            drag(cx, at, by);
        }
        let held = go_on(cx);
        assert!(near(go_on(cx), held), "a finger: {by_finger}: held still");

        set(&root, cx, "show", "隠す");
        frame(cx, 16);
        assert!(!is_shown(cx, "g2-scene-0"), "a finger: {by_finger}");
        if by_finger {
            touch(cx, TouchPhase::Ended, at + by);
        } else {
            let_go(cx, at + by);
        }
        set(&root, cx, "show", "出す");
        let back = go_on(cx);
        let after = go_on(cx);
        assert!(
            back > held - 0.01 && back < held + 0.3,
            "a finger: {by_finger}: as they were turned: {held} to {back}"
        );
        assert!(
            after > back,
            "a finger: {by_finger}: they turn again: {back} to {after}"
        );
    }
}

// 完了の条件 3: they go to where a value sets them, in more than one frame.
#[test]
fn a_slider_moves_the_solids() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    until_still(cx);
    let before = shown(cx, "g2-press-on-1");
    let slider = shown(cx, "g2-slider-up");
    cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
    frame(cx, 16);
    assert!(stage(Stage::is_moving), "on their way");
    until_still(cx);
    settle(&root, cx);
    assert!(words().contains("高さ：2"), "{}", words());
    let after = shown(cx, "g2-press-on-1");
    assert!(
        after.center().y < before.center().y - px(20.),
        "{before:?} to {after:?}"
    );
}

// 完了の条件 4
#[test]
fn the_nearest_solid_under_the_pointer_is_pressed() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    until_still(cx);
    let scene = shown(cx, "g2-scene-0");
    let one = scene.size.width / 10.;
    let press = |cx: &mut VisualTestContext, x: f32, y: f32| {
        let at = scene.center() + point(one * x, one * -y);
        cx.simulate_click(at, Modifiers::none());
        settle(&root, cx);
        until_still(cx);
        words()
    };
    assert!(press(cx, 0., 0.).contains("今は near"));
    assert!(press(cx, 0., 1.8).contains("今は far"), "beside the near one");
    assert!(press(cx, 3.5, 0.).contains("今は far"), "beside both");
    assert!(press(cx, -4., 3.).contains("今は mark"));

    // From the back, the far one is the nearest.
    drag(cx, scene.center(), point(px(314.), px(0.)));
    let_go(cx, scene.center());
    until_still(cx);
    assert!(press(cx, 0., 0.).contains("今は far"), "{}", words());

    // With the keys, each in the order of the text.
    tab_until(&root, cx, |at| at.ends_with("g2-press-on-1"));
    press_and_let_go(&root, cx, "enter");
    assert!(words().contains("今は near"), "{}", words());
}

// 完了の条件 5: neither a drag nor a clock draws the conversation again, and it is scrolled over them.
#[test]
fn the_conversation_goes_on_as_the_solids_turn() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, HELIX);
    cx.simulate_resize(size(px(1400.), px(600.)));
    settle(&root, cx);
    for _ in 0..30 {
        frame(cx, 16);
    }
    let from = shown(cx, "g2-scene-0").intersect(&shown(cx, "g2-card")).center();
    let (conversation, layer) = drawn_times(&root, cx);
    for _ in 0..5 {
        frame(cx, 16);
    }
    let clocked = drawn_times(&root, cx);
    assert_eq!(clocked.0, conversation, "the conversation");
    assert!(clocked.1 > layer);

    let scroll = root.read_with(cx, |root, _| root.detail_ref().expect("open").scroll.clone());
    let visible = scroll.bounds();
    let at = point(from.x, visible.center().y);
    let before = scroll.offset().y;
    for up in [120., -120.] {
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(up))),
            ..ScrollEvent::default()
        });
        settle(&root, cx);
        if scroll.offset().y != before {
            return;
        }
    }
    panic!("the wheel over them does not scroll the conversation");
}

// 完了の条件 2 and 5, by touch: a finger that goes across turns them, and one that goes up or down scrolls the
// conversation, which a card as wide as the screen would hold otherwise. Neither does both.
#[test]
fn a_finger_across_turns_the_solids_and_one_down_scrolls_the_conversation() {
    let mut app = TestAppContext::single();
    let (root, cx) = among_much(&mut app, BALLS);
    bring(&root, cx, "g2-scene-0", px(400.));
    until_still(cx);
    let (scene, before) = (shown(cx, "g2-scene-0"), offset(&root, cx));
    let (at, one) = (scene.center(), scene.size.width / 10.);
    // Tapped, what is under the finger is pressed. First: gpui takes a finger put down while it goes on with a swipe
    // for one that stops it, not for a tap.
    finger(
        &root,
        cx,
        at + point(one * -4., one * -3.),
        Point::default(),
        TouchPhase::Ended,
    );
    assert!(words().contains("今は mark"), "{}", words());

    finger(&root, cx, at, point(px(60.), px(25.)), TouchPhase::Ended);
    until_still(cx);
    let turned = seen();
    assert!(near(turned.yaw, 0.6) && near(turned.pitch, 0.), "{turned:?}");
    assert_eq!(offset(&root, cx), before, "the conversation stays");
    assert!(words().contains("今は mark"), "nothing is pressed: {}", words());

    finger(&root, cx, at, point(px(25.), px(-60.)), TouchPhase::Ended);
    until_still(cx);
    assert_eq!(seen(), turned, "they stay");
    assert!(offset(&root, cx) < before, "the conversation is scrolled");
}

// 完了の条件 2, 4 and 5 on a device used by touch, which opens a menu where a finger rests, and leaves nothing lit where
// it was (4rtofl/Gasho.Epic#1662): over the solids it opens none, and a finger that rested presses or turns them, as one
// that did not.
#[test]
fn a_finger_that_rested_on_the_solids_presses_or_turns_them_as_any_other() {
    let mut app = TestAppContext::single();
    set_for_test(true);
    let (root, cx) = among_much(&mut app, BALLS);
    wide(&root, cx, 402.);
    bring(&root, cx, "g2-scene-0", px(400.));
    until_still(cx);
    let (scene, before) = (shown(cx, "g2-scene-0"), offset(&root, cx));
    let (at, one) = (scene.center(), scene.size.width / 10.);
    let touch = |cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>| {
        cx.simulate_event(TouchEvent {
            id: TouchId(2),
            phase,
            position,
            predicted_position: None,
            force: None,
        });
    };
    let rest = |cx: &mut VisualTestContext, position: Point<Pixels>| {
        touch(cx, TouchPhase::Started, position);
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
    };

    let mark = at + point(one * -4., one * -3.);
    rest(cx, mark);
    assert!(words().contains("今は none"), "not before it is lifted: {}", words());
    touch(cx, TouchPhase::Ended, mark);
    settle(&root, cx);
    until_still(cx);
    assert!(words().contains("今は mark"), "{}", words());

    rest(cx, at);
    for step in 1..=4 {
        touch(cx, TouchPhase::Moved, at + point(px(15. * step as f32), px(0.)));
    }
    until_still(cx);
    assert!(near(seen().yaw, 0.6), "as it goes: {:?}", seen());
    touch(cx, TouchPhase::Ended, at + point(px(60.), px(0.)));
    until_still(cx);
    let turned = seen();
    assert!(near(turned.yaw, 0.6) && near(turned.pitch, 0.), "{turned:?}");
    assert_eq!(offset(&root, cx), before, "the conversation stays");
    assert!(words().contains("今は mark"), "nothing is pressed: {}", words());

    finger(&root, cx, at, point(px(10.), px(-60.)), TouchPhase::Ended);
    until_still(cx);
    assert_eq!(seen(), turned, "they stay");
    assert!(offset(&root, cx) < before, "the conversation is scrolled");
}

// Nor does the wheel or a trackpad turn them, and under the message box a finger is not theirs.
#[test]
fn only_a_finger_on_the_solids_turns_them() {
    let mut app = TestAppContext::single();
    let (root, cx) = among_much(&mut app, BALLS);
    bring(&root, cx, "g2-scene-0", px(400.));
    until_still(cx);
    let before = seen();
    let position = shown(cx, "g2-scene-0").center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(40.), px(0.))),
        ..ScrollEvent::default()
    });
    until_still(cx);
    assert_eq!(seen(), before, "by the wheel");

    let over = shown(cx, "message-box");
    bring(&root, cx, "g2-scene-0", over.center().y);
    let at = shown(cx, "g2-scene-0").intersect(&over).center();
    finger(&root, cx, at, point(px(60.), px(0.)), TouchPhase::Ended);
    until_still(cx);
    assert_eq!(seen(), before, "under the message box");
}

// What a scene has out of its frame is not drawn over what is around it, as with a drawing: neither its solids where
// what is beside it is close, nor the words of a mark, nor the ring around what the keys are at.
#[test]
fn solids_are_cut_at_their_frame() {
    const OUT: &str = r#"state on = "none"
<Card title="はみ出す">
  <Stack gap="none">
    <Text>すぐ上の文</Text>
    <Scene width={400} height={200} size={10} yaw={0} pitch={0} label="枠の外まで">
      <Sphere x={3} y={2} z={0} r={6} bind={on} value="ball" />
      <Mark x={0} y={0} z={0}>印</Mark>
    </Scene>
    <Text>すぐ下の文</Text>
  </Stack>
  <Text>{`選んだもの：${on}`}</Text>
</Card>"#;
    /// What is seen of each box painted whose size and border are as `is` says, all in pixels.
    fn painted(cx: &mut VisualTestContext, is: impl Fn(gpui::Size<Pixels>, Pixels) -> bool) -> Vec<Bounds<Pixels>> {
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
        (quads.into_iter())
            .filter(|quad| {
                is(
                    quad.bounds.size.map(|at| px(at.0 / scale)),
                    px(quad.border_widths.top.0 / scale),
                )
            })
            .map(|quad| {
                quad.bounds
                    .intersect(&quad.content_mask.bounds)
                    .map(|at| px(at.0 / scale))
            })
            .filter(|part| !part.is_empty())
            .collect()
    }
    let within = |part: &Bounds<Pixels>, frame: Bounds<Pixels>| {
        part.left() >= frame.left()
            && part.right() <= frame.right()
            && part.top() >= frame.top()
            && part.bottom() <= frame.bottom()
    };
    for width in [500., 1400.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &OUT.replace('印', &"印".repeat(150)));
        assert!(is_shown(cx, "g2-card"), "it is read");
        wide(&root, cx, width);
        until_still(cx);
        let frame = shown(cx, "g2-scene-0");
        let scale = cx.update(|window, _| window.scale_factor());
        let [_, high] = stage(Stage::seen).expect("a picture").2;
        assert!(
            (high - f32::from(frame.size.height) * scale).abs() <= 1.,
            "{width}: the picture is as high as {frame:?}: {high}"
        );

        let words = painted(cx, |size, _| {
            size.width > px(1500.) && (size.height - px(20.)).abs() < px(1.)
        });
        assert!(!words.is_empty(), "{width}: the words of the mark are drawn");
        for part in &words {
            assert!(within(part, frame.dilate(px(1.))), "{width}: {part:?} in {frame:?}");
        }

        let ring = |_: gpui::Size<Pixels>, border: Pixels| (border - px(2.)).abs() < px(0.1);
        let before = painted(cx, ring);
        tab_until(&root, cx, |at| at.ends_with("g2-press-on-0"));
        let rings: Vec<_> = (painted(cx, ring).into_iter())
            .filter(|ring| !before.contains(ring))
            .collect();
        assert!(!rings.is_empty(), "{width}: the ring is drawn");
        for part in &rings {
            // It is around what it is of.
            assert!(within(part, frame.dilate(px(3.))), "{width}: {part:?} in {frame:?}");
        }
    }
}

// 完了の条件 5: a drag from them picks no text, however often it is clicked.
#[test]
fn a_drag_from_the_solids_picks_no_text() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    cx.simulate_resize(size(px(1400.), px(2000.)));
    settle(&root, cx);
    until_still(cx);
    for clicks in [1, 2] {
        assert_eq!(picked_from(&root, cx, "g2-scene-0", clicks), None, "{clicks}");
        settle(&root, cx);
    }
}

// 完了の条件 6
#[test]
fn a_card_of_as_many_solids_as_there_may_be_is_worked() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, MANY);
    for _ in 0..3 {
        frame(cx, 16);
    }
    assert!(stage(Stage::has_picture));
    let slider = shown(cx, "g2-slider-up");
    cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
    settle(&root, cx);
    assert!(words().contains("高さ：2"), "{}", words());
    let at = shown(cx, "g2-scene-0").center();
    drag(cx, at, point(px(40.), px(0.)));
    let_go(cx, at);
    for _ in 0..5 {
        frame(cx, 16);
    }
    assert!(seen().yaw > 0.1);
}

// 完了の条件 7: the picture has the pixels of the screen, on the screen's own.
#[test]
fn a_still_picture_has_the_pixels_of_the_screen() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, BALLS);
    until_still(cx);
    let scale = cx.update(|window, _| window.scale_factor());
    let (view, step, [width, height]) = stage(Stage::seen).expect("a picture");
    assert!(step <= 1, "none is left out: {step}");
    let scene = shown(cx, "g2-scene-0");
    assert!((width * view.zoom - f32::from(scene.size.width) * scale).abs() < 0.1);
    assert!(height >= f32::from(scene.size.height) * scale && height.fract() == 0. && width.fract() == 0.);
}

// 「やること」: they stand where the OS asks for less motion, and can be turned all the same.
#[test]
fn solids_stand_still_where_the_os_asks_for_less_motion() {
    let mut app = TestAppContext::single();
    app.update(|cx| set_motion_reduced(cx, true));
    let (_, cx) = window(&mut app, HELIX);
    until_still(cx);
    let before = seen();
    for _ in 0..4 {
        frame(cx, 50);
    }
    assert_eq!(seen(), before);
    let at = shown(cx, "g2-scene-0").center();
    drag(cx, at, point(px(40.), px(0.)));
    let_go(cx, at + point(px(40.), px(0.)));
    until_still(cx);
    assert!(near(seen().yaw, before.yaw + 0.4));
}

// 「やること」: a card a message was sent from is done with.
#[test]
fn the_solids_of_a_card_sent_from_are_not_worked() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    let _next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    until_still(cx);
    click(&root, cx, "g2-send");
    assert!(the_card().is_sent());
    until_still(cx);
    let before = seen();
    let at = shown(cx, "g2-scene-0").center();
    cx.simulate_click(at, Modifiers::none());
    drag(cx, at, point(px(40.), px(0.)));
    let_go(cx, at);
    until_still(cx);
    assert_eq!(seen(), before);
    assert!(words().contains("今は none"), "{}", words());
}

// 「やること」: sent from with the keys as the mouse holds them, they stay as they were turned, held no more.
#[test]
fn solids_held_as_the_card_is_sent_from_stay_as_they_were_turned() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    let _next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    until_still(cx);
    let (at, by) = (shown(cx, "g2-scene-0").center(), point(px(60.), px(20.)));
    drag(cx, at, by);
    until_still(cx);
    let held = seen();
    assert!(near(held.yaw, 0.6) && near(held.pitch, 0.2), "{held:?}");

    tab_until(&root, cx, |at| at.ends_with("g2-send"));
    press_and_let_go(&root, cx, "enter");
    assert!(the_card().is_sent());
    for step in ["sent", "moved on", "let go"] {
        match step {
            "moved on" => cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none()),
            "let go" => let_go(cx, at),
            _ => {}
        }
        until_still(cx);
        let now = seen();
        assert!(
            near(now.yaw, held.yaw) && near(now.pitch, held.pitch),
            "{step}: {held:?} to {now:?}"
        );
    }
}

// What is done to a scene is not done to another of its card, nor to a drawing that is pressed: a drag turns the one it
// began on, wherever it goes, and what is pressed is where the button went down and was let go.
#[test]
fn the_scenes_and_the_drawings_of_a_card_are_worked_apart() {
    const THREE: &str = r#"state on = "none"
<Card title="三つ">
  <Scene width={400} height={200} size={10} yaw={0} pitch={0} label="上の玉">
    <Sphere x={0} y={0} z={0} r={2} bind={on} value="upper" />
  </Scene>
  <Scene width={400} height={200} size={10} yaw={0} pitch={0} label="下の玉">
    <Sphere x={0} y={0} z={0} r={2} bind={on} value="lower" />
  </Scene>
  <Canvas width={400} height={100} label="押せる絵">
    <Circle x={200} y={50} r={30} fill="accent" bind={on} value="drawn" />
  </Canvas>
  <Text>{`今は ${on}`}</Text>
</Card>"#;
    fn yaws() -> [f32; 2] {
        [0, 1].map(|order| {
            let card = the_card();
            let stages = card.scenes.borrow();
            let (_, stage) = stages.iter().find(|(key, _)| key.1 == order).expect("a scene");
            stage.seen().expect("a picture").0.yaw
        })
    }
    fn go_on(cx: &mut VisualTestContext) {
        for _ in 0..40 {
            frame(cx, 16);
        }
    }
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, THREE);
    assert!(is_shown(cx, "g2-card"), "it is read");
    cx.simulate_resize(size(px(700.), px(2000.)));
    settle(&root, cx);
    go_on(cx);
    let places = [
        (shown(cx, "g2-scene-0").center(), "upper"),
        (shown(cx, "g2-scene-1").center(), "lower"),
        (shown(cx, "g2-press-on-0-again-2").center(), "drawn"),
    ];
    let is = |value: &str| words().contains(&format!("今は {value}"));

    // Each is pressed, in either order.
    for (at, value) in places.iter().chain(places.iter().rev()) {
        cx.simulate_click(*at, Modifiers::none());
        settle(&root, cx);
        assert!(is(value), "{value}: {}", words());
    }
    assert_eq!(yaws(), [0., 0.]);
    cx.simulate_click(places[0].0, Modifiers::none());
    settle(&root, cx);

    // From one to another, nothing is pressed, and only the one it began on is turned.
    let mut turned = [0., 0.];
    for (i, (from, _)) in places.iter().enumerate() {
        for (to, _) in places
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, place)| place)
        {
            let by = point(px(30.), to.y - from.y);
            drag(cx, *from, by);
            let_go(cx, *from + by);
            go_on(cx);
            if let Some(yaw) = turned.get_mut(i) {
                *yaw += 0.3;
            }
            let now = yaws();
            assert!(
                near(now[0], turned[0]) && near(now[1], turned[1]),
                "{turned:?}: {now:?}"
            );
            assert!(is("upper"), "{}", words());
        }
    }
    // Nor is one held or pressed since: the next press is its own.
    cx.simulate_mouse_move(places[1].0, None, Modifiers::none());
    go_on(cx);
    let now = yaws();
    assert!(
        near(now[0], turned[0]) && near(now[1], turned[1]),
        "{turned:?}: {now:?}"
    );
    cx.simulate_click(places[2].0, Modifiers::none());
    settle(&root, cx);
    assert!(is("drawn"), "{}", words());
}

// A picture is let go of with its conversation: gpui keeps those it was not told of.
#[test]
fn a_picture_is_let_go_of_as_its_conversation_is_left() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, BALLS);
    until_still(cx);
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert!(stage(Stage::has_picture), "while it is open");
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.route = Route::Home;
        live.detail = None;
        cx.notify();
    });
    settle(&root, cx);
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert!(!stage(Stage::has_picture));
}

// 完了の条件 5: in the panel beside the conversation open, the solids of a subtask's card turn and stay held as long as the
// panel shows it, and stop once it shows another or is closed: their picture is let go of.
#[test]
fn solids_in_the_panel_go_on_until_the_panel_shows_another_or_is_closed() {
    let leaves: [fn(&mut Root, &mut gpui::Context<Root>); 2] = [
        |root, cx| root.close_panel(cx),
        |root, cx| {
            let session_id = "c2".to_owned();
            root.open_panel(SidePanel::Subtask { session_id }, cx);
        },
    ];
    let go_on = |cx: &mut VisualTestContext, frames: usize| {
        for _ in 0..frames {
            frame(cx, 50);
        }
        seen().yaw
    };
    let wait = |cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_secs(5));
        cx.run_until_parked();
    };
    for leave in leaves {
        let mut app = TestAppContext::single();
        let (root, cx) = with_subtasks(&mut app);
        let _next = hub(&root, cx, &["transcript.get"]);
        wide(&root, cx, 1600.);
        open_beside(&root, cx, "c1", &two_turns(reply("a1", HELIX)));
        let at = shown(cx, "g2-scene-0").center();
        assert!(shown(cx, "subtask-panel").contains(&at));
        let before = go_on(cx, 4);
        assert!(go_on(cx, 4) > before, "they turn");
        // With no frame that would have it drawn again.
        wait(cx);
        assert!(stage(Stage::has_picture), "while the panel shows it");

        let by = point(px(50.), px(0.));
        drag(cx, at, by);
        let held = go_on(cx, 4);
        assert!(near(go_on(cx, 100), held), "held for long");
        let_go(cx, at + by);
        let after = go_on(cx, 4);
        assert!(after > held && after < held + 0.3, "{held} to {after}");

        root.update(cx, leave);
        settle(&root, cx);
        let stopped = clock("t");
        for _ in 0..4 {
            frame(cx, 50);
        }
        assert_eq!(clock("t"), stopped);
        wait(cx);
        assert!(!stage(Stage::has_picture));

        open_beside(&root, cx, "c1", &two_turns(reply("a1", HELIX)));
        let back = go_on(cx, 4);
        assert!(go_on(cx, 4) > back, "they turn again");
    }
}

// 完了の条件 5: nor do they go on where the panel is scrolled past them.
#[test]
fn solids_scrolled_out_of_sight_in_the_panel_stand() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_subtasks(&mut app);
    let _next = hub(&root, cx, &["transcript.get"]);
    wide(&root, cx, 1600.);
    let much = "一つの段落。\n\n".repeat(120);
    let talk = json!([
        asked(),
        reply("a1", HELIX),
        said("u2", "user", "続けて"),
        said("a2", "assistant", &much)
    ]);
    open_beside(&root, cx, "c1", &talk);
    let scroll_to = |cx: &mut VisualTestContext, down: Pixels| {
        root.read_with(cx, |root, _| {
            let beside = root.details().nth(1).expect("the panel's conversation");
            beside.scroll.set_offset(point(px(0.), -down));
        });
        settle(&root, cx);
    };
    let goes = |cx: &mut VisualTestContext| {
        let before = clock("t");
        for _ in 0..4 {
            frame(cx, 50);
        }
        clock("t") > before
    };
    scroll_to(cx, px(0.));
    assert!(goes(cx), "in sight");
    scroll_to(cx, px(2500.));
    assert!(!goes(cx), "scrolled away");
    scroll_to(cx, px(0.));
    assert!(goes(cx), "scrolled back to");
}

/// Two balls beside each other, in a card of the language of its `title`.
fn left_and_right(title: &str) -> String {
    r#"state on = "none"
<Card title="TITLE">
  <Scene width={400} height={300} size={10} yaw={0} pitch={0} label="TITLE">
    <Sphere x={-3} y={0} z={0} r={1} bind={on} value="left" />
    <Sphere x={3} y={0} z={0} r={1} bind={on} value="right" />
  </Scene>
  <Text>{`(${on})`}</Text>
</Card>"#
        .replace("TITLE", title)
}

// The solids are from left to right for every reader, and go with the pointer, the finger and the keys: whichever way the
// screen and the card go. In a card that goes as the screen, the rest of it is at the left of them.
#[test]
fn solids_are_from_left_to_right_and_turn_with_the_hand_on_screens_read_from_right_to_left() {
    i18n::use_language_on_this_thread(&ARABIC);
    for (title, way) in [("Start", Way::FromLeft), ("البدء", Way::Screen)] {
        for width in [500., 1400.] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &left_and_right(title));
            wide(&root, cx, width);
            until_still(cx);
            let of = format!("{title}, {width}");
            let (left, right) = (shown(cx, "g2-press-on-0"), shown(cx, "g2-press-on-1"));
            assert!(left.right() < right.left(), "{of}: {left:?} {right:?}");
            for (at, value) in [(left, "(left)"), (right, "(right)")] {
                cx.simulate_click(at.center(), Modifiers::none());
                settle(&root, cx);
                assert!(words().contains(value), "{of}: {}", words());
            }

            let (scene, by) = (shown(cx, "g2-scene-0"), point(px(40.), px(0.)));
            drag(cx, scene.center(), by);
            let_go(cx, scene.center() + by);
            until_still(cx);
            assert!(near(seen().yaw, 0.4), "{of}: with the mouse: {:?}", seen());
            finger(&root, cx, scene.center(), by, TouchPhase::Ended);
            until_still(cx);
            assert!(near(seen().yaw, 0.8), "{of}: with a finger: {:?}", seen());
            tab_until(&root, cx, |at| at.ends_with("g2-scene-0"));
            cx.simulate_keystrokes("right");
            until_still(cx);
            assert!(near(seen().yaw, 0.8 + 0.1745), "{of}: with the keys: {:?}", seen());

            if width > 1000. {
                let rest = shown(cx, "g2-rest");
                let side = if rest.right() <= scene.left() {
                    Rest::Left
                } else {
                    assert!(rest.left() >= scene.right(), "{of}: {rest:?} beside {scene:?}");
                    Rest::Right
                };
                assert_eq!(Rest::of(true, way), Some(side), "{of}");
            }
        }
    }
    assert_eq!(Rest::of(false, Way::Screen), None);
}

// Out of their frame, they are drawn up to the edges of the card, but not over the rest of it.
#[test]
fn solids_beside_the_rest_of_a_card_are_not_drawn_over_it() {
    let frame = Bounds::new(point(px(100.), px(20.)), size(px(300.), px(200.)));
    let drawn = frame.dilate(px(20.));
    let sides = |rest| {
        let drawn = up_to_rest(drawn, frame, rest);
        assert_eq!((drawn.top(), drawn.bottom()), (px(0.), px(240.)));
        (drawn.left(), drawn.right())
    };
    assert_eq!(sides(None), (px(80.), px(420.)));
    assert_eq!(sides(Some(Rest::Right)), (px(80.), px(400.)));
    assert_eq!(sides(Some(Rest::Left)), (px(100.), px(420.)));
}

// The places of the text are the conversation's, which goes the other way than the solids.
#[test]
fn a_drag_from_the_solids_picks_no_text_on_screens_read_from_right_to_left() {
    i18n::use_language_on_this_thread(&ARABIC);
    for title in ["Start", "البدء"] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &left_and_right(title));
        cx.simulate_resize(size(px(1400.), px(2000.)));
        settle(&root, cx);
        until_still(cx);
        assert_eq!(picked_from(&root, cx, "g2-scene-0", 1), None, "{title}");
    }
}
