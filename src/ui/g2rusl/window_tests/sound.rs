// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sounds of the cards (4rtofl/Gasho.GPUI#787), by a device of the tests: each test names the condition of the issue
//! it is for (完了の条件). What the waves are is tried in `crates/core/tests/suite/reply_visual_sound.rs`.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::state::Transcript;

use super::super::player::{TICK, plays, turned_on};
use super::*;
use crate::ui::SidePanel;
use crate::ui::sound_output::{DEVICE, Shared, Unplayed, lock};
use crate::ui::tests::hub_event;

/// A sound of half a second, whose card tells where it is, and which a square of its drawing turns on too.
const ONCE: &str = r#"state on = false
state high = 440
live at = sound()
<Card title="音">
  <Text>{`${round(at, 1)} 秒、${on ? "再生中" : "停止中"}`}</Text>
  <Slider bind={high} label="高さ" min={220} max={880} step={220} unit="Hz" />
  <Sound bind={on} label="鳴らす">
    <Note pitch={high} length={0.5} />
  </Sound>
  <Canvas width={400} height={60} label="押すと鳴る四角">
    <Rect x={170} y={10} w={60} h={40} bind={on} value={true} />
  </Canvas>
</Card>"#;

/// Two sounds in a card.
const TWO: &str = r#"state low = false
state high = false
<Card title="2 つ">
  <Sound bind={low} label="低い" loop><Note pitch={220} length={1} /></Sound>
  <Sound bind={high} label="高い" loop><Note pitch={880} length={1} /></Sound>
</Card>"#;

/// Two sounds in a card, and two clocks, each with what has it go on.
const TWO_OF_EACH: &str = r#"state low = false
state high = false
state left = false
state right = false
live one = clock(left ? 1 : 0)
live other = clock(right ? 1 : 0)
<Card title="2 つずつ">
  <Sound bind={low} label="低い" loop><Note pitch={220} length={1} /></Sound>
  <Sound bind={high} label="高い" loop><Note pitch={880} length={1} /></Sound>
  <Play bind={left} label="左" />
  <Play bind={right} label="右" />
  <Text>{`${round(one, 1)} と ${round(other, 1)}`}</Text>
</Card>"#;

/// A text that says its sound is on from the first.
const ON_AT_FIRST: &str = r#"state on = 1 == 1
<Card title="はじめから">
  <Sound bind={on} label="鳴らす" loop><Note pitch={440} length={1} /></Sound>
</Card>"#;

/// A sound that is on or off by the first value FIRST, of a card that goes back to its first values.
const RESETS: &str = r#"state on = FIRST
state high = 440
<Card title="戻す">
  <Text>{`${high} Hz、${on ? "再生中" : "停止中"}`}</Text>
  <Slider bind={high} label="高さ" min={220} max={880} step={220} unit="Hz" />
  <Sound bind={on} label="鳴らす" loop><Note pitch={high} length={1} /></Sound>
  <Reset>戻す</Reset>
</Card>"#;

const SENDS: &str = r#"state on = false
<Card title="送る">
  <Sound bind={on} label="鳴らす" loop><Note pitch={440} length={1} /></Sound>
  <Send text="進めてください。">送る</Send>
</Card>"#;

/// The frames a second of the device of the tests.
const RATE: u32 = 8000;

thread_local! {
    /// The sounds given to the device, each with what tells it to stop.
    static PLAYED: RefCell<Vec<(Shared, Arc<AtomicBool>)>> = const { RefCell::new(Vec::new()) };
}

fn device(source: Shared, stop: Arc<AtomicBool>) -> Result<(), Unplayed> {
    PLAYED.with_borrow_mut(|played| played.push((source, stop)));
    Ok(())
}

fn with_sound<'a>(app: &'a mut TestAppContext, source: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
    DEVICE.set(Some(device));
    PLAYED.take();
    window(app, source)
}

/// How often a device was opened.
fn opened() -> usize {
    PLAYED.with_borrow(Vec::len)
}

/// The device last opened is let go.
fn let_go() -> bool {
    PLAYED.with_borrow(|played| played.last().expect("a device").1.load(Ordering::Relaxed))
}

/// The window has the time to look at how far the sound is, and is drawn.
fn look(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(TICK);
        cx.run_until_parked();
    }
    settle(root, cx);
}

/// The frames the device asks for at a time, and those it holds as it does: 20ms and 80ms.
const PART: usize = RATE as usize / 50;
const HELD: usize = PART * 4;

/// What the device is given of the next `seconds`, holding `held` frames as it asks for more.
fn given(seconds: f32, held: usize) -> Vec<f32> {
    let mut out = vec![0.; (seconds * RATE as f32) as usize];
    let source = PLAYED.with_borrow(|played| played.last().expect("a device").0.clone());
    for part in out.chunks_mut(PART) {
        lock(&source).fill(part, 1, RATE, held);
    }
    out
}

/// What the device plays in `seconds`, as the window goes on.
fn hear(root: &Entity<Root>, cx: &mut VisualTestContext, seconds: f32) -> Vec<f32> {
    let out = given(seconds, HELD);
    look(root, cx);
    out
}

fn is_heard(out: &[f32]) -> bool {
    out.iter().any(|side| side.abs() > 0.01)
}

/// How often a second it goes up through 0.
fn pitch(out: &[f32]) -> f32 {
    let ups = out.windows(2).filter(|two| two[0] < 0. && two[1] >= 0.).count();
    ups as f32 * RATE as f32 / out.len() as f32
}

fn is_on(name: &str) -> bool {
    the_card().state_json()[name] == json!(true)
}

// 完了の条件 1
#[test]
fn a_card_with_a_sound_is_silent_until_it_is_pressed() {
    for source in [BEATS, SEQ, ONCE, ON_AT_FIRST] {
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, source);
        for _ in 0..5 {
            frame(cx, 100);
            look(&root, cx);
        }
        assert_eq!(opened(), 0, "{source}");
        assert!(turned_on(&the_card().tree()).is_empty(), "{source}");
    }
    // Nor by another value than its own.
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, ONCE);
    let slider = shown(cx, "g2-slider-high");
    cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
    look(&root, cx);
    assert!(words().contains("880"), "{}", words());
    assert_eq!(opened(), 0);

    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, ON_AT_FIRST);
    click(&root, cx, "g2-on");
    assert_eq!(opened(), 1, "one press plays it");
    assert!(is_heard(&hear(&root, cx, 0.2)));
}

// 完了の条件 1: going back to the first values turns no sound on, whatever the text says of it, and stops the one played.
#[test]
fn a_card_that_goes_back_to_its_first_values_is_silent() {
    fn raise(root: &Entity<Root>, cx: &mut VisualTestContext) {
        let slider = shown(cx, "g2-slider-high");
        cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
        look(root, cx);
    }
    let is_silent_at = |high: &str| {
        let words = words();
        assert!(words.contains(high) && words.contains("停止中"), "{words}");
        assert!(turned_on(&the_card().tree()).is_empty());
    };
    for first in ["false", "!false"] {
        let source = RESETS.replace("FIRST", first);
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, &source);
        raise(&root, cx);
        is_silent_at("880 Hz");
        click(&root, cx, "g2-reset");
        look(&root, cx);
        is_silent_at("440 Hz");
        // Nor as another value changes after that.
        raise(&root, cx);
        is_silent_at("880 Hz");
        assert_eq!(opened(), 0, "{first}");

        click(&root, cx, "g2-on");
        assert!(is_heard(&hear(&root, cx, 0.2)));
        click(&root, cx, "g2-reset");
        is_silent_at("440 Hz");
        let out = hear(&root, cx, 0.5);
        assert!(!is_heard(&out[RATE as usize / 20..]), "{first}");
        assert!(let_go());
        assert_eq!(opened(), 1);

        click(&root, cx, "g2-on");
        assert_eq!(opened(), 2, "one press plays it again");
        assert!(is_heard(&hear(&root, cx, 0.2)));
    }
}

// 完了の条件 2
#[test]
fn a_press_plays_and_the_next_one_stops() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, BEATS);
    click(&root, cx, "g2-playing");
    assert!(is_on("playing"));
    // Longer than the four seconds it is.
    for _ in 0..6 {
        assert!(is_heard(&hear(&root, cx, 1.)));
    }
    assert!(is_on("playing"), "it repeats");
    click(&root, cx, "g2-playing");
    assert!(!is_on("playing"));
    let out = hear(&root, cx, 0.5);
    assert!(!is_heard(&out[RATE as usize / 20..]));
    assert!(let_go(), "the device is let go once the last of it is heard");

    // With the keys, and again.
    tab_until(&root, cx, |at| at.ends_with("g2-playing"));
    press_and_let_go(&root, cx, "space");
    assert_eq!(opened(), 2);
    assert!(is_heard(&hear(&root, cx, 0.2)) && is_on("playing"));
    press_and_let_go(&root, cx, "enter");
    assert!(!is_on("playing"));
}

// 完了の条件 2: where the app is worked by touch, as on the page of the iPhone.
#[test]
fn a_tap_of_a_finger_plays_and_the_next_one_stops() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, BEATS);
    let button = shown(cx, "g2-playing").center();
    finger(&root, cx, button, Point::default(), TouchPhase::Ended);
    assert_eq!(opened(), 1);
    assert!(is_on("playing") && is_heard(&hear(&root, cx, 0.2)));
    let button = shown(cx, "g2-playing").center();
    finger(&root, cx, button, Point::default(), TouchPhase::Ended);
    assert!(!is_on("playing"));
    // A finger that moves over it does not press it.
    let button = shown(cx, "g2-playing").center();
    finger(&root, cx, button, point(px(0.), px(-60.)), TouchPhase::Ended);
    assert!(!is_on("playing"));
}

// 完了の条件 2
#[test]
fn a_sound_that_does_not_repeat_is_off_once_it_ended() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, ONCE);
    for _ in 0..2 {
        click(&root, cx, "g2-on");
        assert!(is_heard(&hear(&root, cx, 0.4)));
        frame(cx, 16);
        assert!(is_on("on") && words().contains("0.3 秒"), "{}", words());
        hear(&root, cx, 0.3);
        assert!(!is_on("on"));
        assert!(words().contains("0 秒"), "back at its start: {}", words());
        hear(&root, cx, 0.3);
        assert!(let_go());
    }
}

// 完了の条件 2: a device that is let go plays no more of what it holds, which is much for one far away (Bluetooth).
#[test]
fn a_device_is_let_go_once_it_played_all_it_was_given() {
    for held in [PART, HELD, RATE as usize / 2] {
        for pressed in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx) = with_sound(&mut app, ONCE);
            click(&root, cx, "g2-on");
            let mut out = given(0.2, held);
            if pressed {
                click(&root, cx, "g2-on");
                assert!(!is_on("on"));
            }
            while !let_go() {
                // The last of it was given `held` frames ago, or less.
                let last = out.iter().rposition(|side| side.abs() > 0.).expect("a sound");
                assert!(
                    is_on("on") || pressed || last + held < out.len(),
                    "{held}: off as it is heard"
                );
                assert!(out.len() < 3 * RATE as usize, "{held}, {pressed}: never let go");
                out.extend(given(0.02, held));
                look(&root, cx);
            }
            let last = out.iter().rposition(|side| side.abs() > 0.).expect("a sound");
            assert!(last + held < out.len(), "{held}, {pressed}: {last} of {}", out.len());
            if !pressed {
                assert!(last > RATE as usize * 49 / 100, "all of it: {last}");
            }
        }
    }
}

// The value of a sound may have another control, whose press is one for it as well.
#[test]
fn another_control_of_its_value_plays_it_and_stops_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, ONCE);
    click(&root, cx, "g2-press-on-0");
    assert!(is_heard(&hear(&root, cx, 0.2)));
    click(&root, cx, "g2-press-on-0");
    assert!(!is_heard(&hear(&root, cx, 0.2)[RATE as usize / 20..]));
}

// 完了の条件 5
#[test]
fn a_value_changed_as_it_plays_changes_it_and_it_goes_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, ONCE);
    click(&root, cx, "g2-on");
    let before = hear(&root, cx, 0.2);
    assert!((pitch(&before) - 440.).abs() < 15., "{}", pitch(&before));
    let slider = shown(cx, "g2-slider-high");
    cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
    look(&root, cx);
    let after = hear(&root, cx, 0.2);
    assert!(
        (pitch(&after[RATE as usize / 50..]) - 880.).abs() < 25.,
        "{}",
        pitch(&after)
    );
    assert!(after.chunks(RATE as usize / 50).all(is_heard), "with no gap");
    assert!(is_on("on"));
    assert_eq!(opened(), 1);
    // It ends when it would have: from where it was, not from its start.
    hear(&root, cx, 0.25);
    assert!(!is_on("on"));
}

// 完了の条件 5: a square pressed in the drawing is a note more, and the beat that is played is lit.
#[test]
fn a_rhythm_is_changed_as_it_plays_and_its_drawing_shows_the_beat() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, SEQ);
    let still = the_card().tree_json();
    click(&root, cx, "g2-playing");
    // The second beat of a quarter of a second each.
    hear(&root, cx, 0.45);
    frame(cx, 16);
    let second = the_card().tree_json();
    assert_ne!(second, still);
    hear(&root, cx, 0.25);
    frame(cx, 16);
    assert_ne!(the_card().tree_json(), second);
    let notes = |json: &str| json.matches("\"pitch\":").count();
    let before = notes(&second);
    click(&root, cx, "g2-press-cells-1");
    assert_eq!(notes(&the_card().tree_json()), before + 1);
    assert!(is_heard(&hear(&root, cx, 0.5)));
    assert!(is_on("playing"));
    assert_eq!(opened(), 1);
}

// 完了の条件 6
#[test]
fn a_sound_stops_as_another_card_plays_one() {
    let mut app = TestAppContext::single();
    DEVICE.set(Some(device));
    PLAYED.take();
    let (root, cx) = entries(&mut app, json!([asked(), reply("a1", ONCE), reply("a2", TWO)]));
    let of = |uuid: &str| {
        let mut cards = card::all().into_iter();
        cards.find(|card| card.key.uuid == uuid).expect("a card")
    };
    let on = |uuid: &str, name: &str| of(uuid).state_json()[name] == json!(true);
    click(&root, cx, "g2-on");
    hear(&root, cx, 0.1);
    assert!(on("a1", "on"));
    click(&root, cx, "g2-low");
    assert!(on("a2", "low") && !on("a1", "on"));
    let out = hear(&root, cx, 0.3);
    let heard = pitch(&out[RATE as usize / 20..]);
    assert!((heard - 220.).abs() < 10., "the second alone: {heard}");

    // And another of the same card.
    click(&root, cx, "g2-high");
    assert!(on("a2", "high") && !on("a2", "low"));
    let out = hear(&root, cx, 0.3);
    let heard = pitch(&out[RATE as usize / 20..]);
    assert!((heard - 880.).abs() < 10., "{heard}");
    assert_eq!(opened(), 1, "one device for all");
}

// What becomes of one sound of a card, or of what goes on in it, is not said of another.
#[test]
fn two_sounds_and_two_clocks_of_a_card_are_told_apart() {
    fn at_low(root: &Entity<Root>, cx: &mut VisualTestContext) {
        let card = the_card();
        assert!(is_on("low") && plays(&card.key, "low"));
        assert!(!is_on("high") && !plays(&card.key, "high"));
        let out = hear(root, cx, 0.3);
        let heard = pitch(&out[RATE as usize / 20..]);
        assert!((heard - 220.).abs() < 10., "{heard}");
    }
    let clocks = |left: bool, right: bool| assert_eq!((is_on("left"), is_on("right")), (left, right));
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, TWO_OF_EACH);
    click(&root, cx, "g2-low");
    at_low(&root, cx);

    // Stopped as it is not the one played.
    cx.update(|_, cx| the_card().play("high", false, cx));
    settle(&root, cx);
    at_low(&root, cx);

    // Pressed on one, and let go on the other, and out of the card.
    let (low, high) = (shown(cx, "g2-low").center(), shown(cx, "g2-high").center());
    for (from, to) in [(high, low), (low, high), (low, point(px(1.), px(1.)))] {
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(&root, cx);
        at_low(&root, cx);
    }

    // The buttons of what goes on, each its own, and no sound's.
    click(&root, cx, "g2-left");
    clocks(true, false);
    click(&root, cx, "g2-right");
    clocks(true, true);
    click(&root, cx, "g2-left");
    clocks(false, true);
    at_low(&root, cx);

    // One that is stopped does not have the one before go on again.
    click(&root, cx, "g2-high");
    assert!(is_on("high") && !is_on("low"));
    click(&root, cx, "g2-high");
    assert!(!is_on("high") && !is_on("low"));
    assert!(!is_heard(&hear(&root, cx, 0.5)[RATE as usize / 20..]));
    clocks(false, true);

    // Why one was not played is said of that one, and no more once the other is played.
    let unheard = || the_card().unheard().map(|(name, _)| name.to_string());
    DEVICE.set(Some(|_, _| Err(Unplayed::NoDevice)));
    for name in ["low", "high"] {
        click(&root, cx, if name == "low" { "g2-low" } else { "g2-high" });
        look(&root, cx);
        assert_eq!(unheard().as_deref(), Some(name));
        assert!(!is_on("low") && !is_on("high"));
    }
    DEVICE.set(Some(device));
    click(&root, cx, "g2-low");
    assert_eq!(unheard(), None);
    at_low(&root, cx);
}

// 完了の条件 6
#[test]
fn a_sound_stops_as_its_conversation_is_left() {
    let leaves: [fn(&mut Root, &mut gpui::Context<Root>); 2] = [
        |root, cx| root.open_session("m1", "s2", cx),
        |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.route = Route::Home;
            live.detail = None;
        },
    ];
    for leave in leaves {
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, BEATS);
        let card = the_card();
        click(&root, cx, "g2-playing");
        assert!(is_heard(&hear(&root, cx, 0.5)));
        root.update(cx, leave);
        look(&root, cx);
        let out = hear(&root, cx, 0.5);
        assert!(!is_heard(&out[RATE as usize / 20..]));
        assert!(let_go());
        assert_eq!(card.state_json()["playing"], json!(false), "off as it is come back to");
    }
}

// 完了の条件 6: on another page, nothing is seen that stops it.
#[test]
fn a_sound_stops_as_its_page_is_left() {
    fn plays_on(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            assert!(is_heard(&hear(root, cx, 0.3)) && is_on("low"));
        }
    }
    fn change(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Transcript)) {
        root.update(cx, |root, cx| {
            change(&mut root.detail_mut().expect("open").transcript_mut());
            cx.notify();
        });
        settle(root, cx);
    }
    fn is_stopped(root: &Entity<Root>, cx: &mut VisualTestContext) {
        look(root, cx);
        assert!(!is_on("low"));
        assert!(!is_heard(&hear(root, cx, 0.5)[RATE as usize / 20..]));
        assert!(let_go());
    }
    let mut app = TestAppContext::single();
    DEVICE.set(Some(device));
    PLAYED.take();
    let (root, cx) = paged(&mut app, TWO);
    // The pages turn at once: the button is where it was.
    cx.update(|_, cx| set_motion_reduced(cx, true));
    page(&root, cx, 0);
    click(&root, cx, "g2-low");
    plays_on(&root, cx);
    page(&root, cx, 1);
    is_stopped(&root, cx);

    // Off as it is come back to, and played by a press alone.
    page(&root, cx, 0);
    look(&root, cx);
    assert!(!is_on("low"));
    assert_eq!(opened(), 1);
    click(&root, cx, "g2-low");
    assert_eq!(opened(), 2);
    plays_on(&root, cx);

    // The page shown is the latest, which moves on as another turn comes.
    page(&root, cx, 1);
    is_stopped(&root, cx);
    let (mut turn, mut said) = (None, Vec::new());
    change(&root, cx, |transcript| {
        turn = transcript.turns.as_mut().expect("turns").pop();
        said = transcript.entries.split_off(2);
    });
    assert!(is_shown(cx, "g2-card"));
    click(&root, cx, "g2-low");
    plays_on(&root, cx);
    change(&root, cx, |transcript| {
        transcript.turns.as_mut().expect("turns").extend(turn);
        transcript.entries.extend(said);
    });
    assert!(!is_shown(cx, "g2-card"));
    is_stopped(&root, cx);
}

// 完了の条件 6: what is open over the whole window hides what stops it.
#[test]
fn a_sound_stops_as_a_file_or_an_image_is_opened_over_the_window() {
    let opens: [fn(&mut Root, &mut gpui::Context<Root>); 3] = [
        |root, cx| root.open_file_viewer("/repo/a.wav".into(), "a.wav".into(), None, cx),
        |root, cx| root.open_viewer(vec!["/repo/a.bmp".into()], 0, cx),
        |root, cx| root.open_attached_image("/repo/a.bmp".into(), "a.bmp".into(), cx),
    ];
    for open in opens {
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, BEATS);
        // Nothing is read of what is opened.
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list[0].connected = false;
        });
        settle(&root, cx);
        click(&root, cx, "g2-playing");
        assert!(is_heard(&hear(&root, cx, 0.5)) && is_on("playing"));
        root.update(cx, open);
        look(&root, cx);
        assert!(root.read_with(cx, |root, _| root.viewing()));
        assert!(!is_on("playing"));
        assert!(!is_heard(&hear(&root, cx, 0.5)[RATE as usize / 20..]));
        assert!(let_go());

        // Off as it is come back to, and played by a press alone.
        root.update(cx, |root, cx| root.close_viewer(cx));
        look(&root, cx);
        assert!(!is_on("playing"));
        assert_eq!(opened(), 1);
        click(&root, cx, "g2-playing");
        assert_eq!(opened(), 2);
        assert!(is_heard(&hear(&root, cx, 0.5)) && is_on("playing"));
    }
}

// 完了の条件 6: in a narrow window, a panel is in the conversation's place, and hides what stops it.
#[test]
fn a_sound_stops_as_a_panel_takes_the_place_of_its_conversation() {
    fn open_folder(root: &Entity<Root>, cx: &mut VisualTestContext) {
        let path = "/repo".to_owned();
        root.update(cx, |root, cx| root.open_panel(SidePanel::Folder { path }, cx));
        settle(root, cx);
    }
    // Opened in a narrow window, or beside the conversation in one that is narrowed.
    for narrowed in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = with_sound(&mut app, TWO);
        cx.update(|_, cx| set_motion_reduced(cx, true));
        wide(&root, cx, if narrowed { 1400. } else { 700. });
        click(&root, cx, "g2-low");
        assert!(is_heard(&hear(&root, cx, 0.3)) && is_on("low"));
        open_folder(&root, cx);
        if narrowed {
            for _ in 0..3 {
                assert!(is_heard(&hear(&root, cx, 0.3)) && is_on("low"), "beside it");
            }
            wide(&root, cx, 700.);
        }
        assert!(root.read_with(cx, |root, _| root.panel_alone()));
        look(&root, cx);
        assert!(!is_on("low"));
        assert!(!is_heard(&hear(&root, cx, 0.5)[RATE as usize / 20..]));
        assert!(let_go());

        // Off as the panel is closed, and played by a press alone.
        root.update(cx, |root, cx| root.close_panel(cx));
        look(&root, cx);
        assert!(!is_on("low"));
        assert_eq!(opened(), 1);
        click(&root, cx, "g2-low");
        assert_eq!(opened(), 2);
        assert!(is_heard(&hear(&root, cx, 0.3)) && is_on("low"));
    }
}

/// Opens the subtask `session` in the panel beside the conversation open, and has gasho-hub answer with its `entries`.
fn open_beside(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str, entries: &Value) {
    let session_id = session.to_owned();
    root.update(cx, |root, cx| root.open_panel(SidePanel::Subtask { session_id }, cx));
    settle(root, cx);
    let page = json!({
        "type": "transcript.page", "machine": "m1", "sessionId": session, "start": 0, "total": 4,
        "entries": entries, "turns": listed_turns()
    });
    root.update(cx, |root, cx| root.ws_event(hub_event(page), cx));
    settle(root, cx);
}

// 完了の条件 6: the card of a subtask, in the panel beside the conversation open. The panel shows its conversation whole,
// and not the page of the one open.
#[test]
fn a_sound_of_a_card_in_the_panel_goes_on_until_the_panel_shows_another_or_is_closed() {
    fn plays_on(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..3 {
            assert!(is_heard(&hear(root, cx, 0.3)) && is_on("low"));
        }
    }
    let leaves: [fn(&mut Root, &mut gpui::Context<Root>); 2] = [
        |root, cx| root.close_panel(cx),
        |root, cx| {
            let session_id = "c2".to_owned();
            root.open_panel(SidePanel::Subtask { session_id }, cx);
        },
    ];
    for leave in leaves {
        let mut app = TestAppContext::single();
        DEVICE.set(Some(device));
        PLAYED.take();
        let (root, cx) = entries(&mut app, two_turns(said("a1", "assistant", "分けます。")));
        cx.update(|_, cx| set_motion_reduced(cx, true));
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let subtask = |id: &str| {
                json!({
                    "sessionId": id, "agent": "claude", "cwd": "/repo", "managed": true, "status": "idle",
                    "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": id}
                })
            };
            live.machines.list = serde_json::from_value(json!([{
                "id": "m1", "name": "box", "connected": true, "sessions": [
                    {"sessionId": "s1", "agent": "claude", "cwd": "/repo", "managed": true, "status": "idle"},
                    subtask("c1"),
                    subtask("c2")
                ]
            }]))
            .expect("a machine");
            let mut transcript = live.detail.as_mut().expect("open").transcript_mut();
            transcript.turns = serde_json::from_value(listed_turns()).expect("turns");
        });
        let _next = hub(&root, cx, &["transcript.get"]);
        wide(&root, cx, 1600.);
        let talk = two_turns(reply("a1", TWO));
        open_beside(&root, cx, "c1", &talk);
        assert!(shown(cx, "subtask-panel").contains(&shown(cx, "g2-low").center()));
        click(&root, cx, "g2-low");
        assert_eq!(opened(), 1);
        plays_on(&root, cx);

        // Whichever page the conversation beside it is on.
        for page in [0, 1] {
            root.update(cx, |root, cx| root.go_page(page, cx));
            settle(&root, cx);
            plays_on(&root, cx);
        }
        // Nor does it stop as the window is narrowed, where the panel is in the place of that conversation.
        wide(&root, cx, 700.);
        assert!(root.read_with(cx, |root, _| root.panel_alone()));
        plays_on(&root, cx);
        wide(&root, cx, 1600.);

        root.update(cx, leave);
        look(&root, cx);
        assert!(!is_on("low"));
        assert!(!is_heard(&hear(&root, cx, 0.5)[RATE as usize / 20..]));
        assert!(let_go());

        // Off as it is come back to, and played by a press alone.
        open_beside(&root, cx, "c1", &talk);
        look(&root, cx);
        assert!(!is_on("low"));
        assert_eq!(opened(), 1);
        click(&root, cx, "g2-low");
        assert_eq!(opened(), 2);
        plays_on(&root, cx);
    }
}

// Scrolled out of sight, it is on the page still, and goes on.
#[test]
fn a_sound_goes_on_as_its_card_is_scrolled_out_of_sight() {
    let mut app = TestAppContext::single();
    DEVICE.set(Some(device));
    PLAYED.take();
    let (root, cx) = among_much(&mut app, TWO);
    bring(&root, cx, "g2-low", px(400.));
    click(&root, cx, "g2-low");
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("open").scroll;
        scroll.set_offset(point(px(0.), px(0.)));
    });
    settle(&root, cx);
    assert!(!the_card().is_seen());
    for _ in 0..3 {
        assert!(is_heard(&hear(&root, cx, 0.3)) && is_on("low"));
    }
    bring(&root, cx, "g2-low", px(400.));
    click(&root, cx, "g2-low");
    assert!(!is_on("low"));
}

// 完了の条件 6: a card a message was sent from is done with.
#[test]
fn a_sound_stops_as_its_card_is_sent_from() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, SENDS);
    let _next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    click(&root, cx, "g2-on");
    assert!(is_heard(&hear(&root, cx, 0.2)));
    click(&root, cx, "g2-send");
    assert!(the_card().is_sent());
    assert!(!is_heard(&hear(&root, cx, 0.3)[RATE as usize / 20..]));
    assert!(let_go());

    // The card given back, as its message was not sent, says that it is off, and a press plays it.
    answer(&root, cx, json!({"ok": false, "error": "忙しい"}));
    assert!(!the_card().is_sent() && !is_on("on"));
    assert_eq!(opened(), 1);
    click(&root, cx, "g2-on");
    assert_eq!(opened(), 2);
    assert!(is_on("on") && is_heard(&hear(&root, cx, 0.2)));
}

// 完了の条件 7
#[test]
fn a_sound_no_device_plays_says_why_and_the_app_goes_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = with_sound(&mut app, ONCE);
    DEVICE.set(Some(|_, _| Err(Unplayed::NoDevice)));
    click(&root, cx, "g2-on");
    look(&root, cx);
    assert!(is_shown(cx, "g2-unheard"));
    assert!(!is_on("on"));
    assert_eq!(the_card().unheard().expect("why").1, Unplayed::NoDevice);
    // Its other values go on.
    let slider = shown(cx, "g2-slider-high");
    cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
    settle(&root, cx);
    assert!(words().contains("880"), "{}", words());

    // Once there is one, it plays.
    DEVICE.set(Some(device));
    click(&root, cx, "g2-on");
    assert!(!is_shown(cx, "g2-unheard"));
    assert!(is_heard(&hear(&root, cx, 0.2)));

    // The device is taken away.
    PLAYED.with_borrow(|played| lock(&played[0].0).fail(Unplayed::Failed("外れました".into())));
    look(&root, cx);
    assert!(is_shown(cx, "g2-unheard") && !is_on("on"));
    assert!(let_go());
}
