// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A card on screens of other colors than Gasho's own, and on those read from right to left.

use gasho_gpui::i18n::{self, ARABIC};

use super::*;
use crate::ui::theme::{self, BACKGROUND, builtin::BuiltinTheme};

/// A card with what is moved along a line, in the language of its `title`.
fn worked(title: &str) -> String {
    r##"state many = 3
state page = 2
state look = "a"
state pick = "none"
<Card title="TITLE">
  <Canvas width={400} height={100} label="TITLE">
    <Rect x={40} y={20} w={100} h={60} fill="c1" bind={pick} value="left" />
    <Rect x={260} y={20} w={100} h={60} fill="c2" bind={pick} value="right" />
  </Canvas>
  <Slider bind={many} label="TITLE" min={1} max={5} step={1} />
  <Step bind={page} label="TITLE" min={1} max={5} />
  <Segment bind={look} label="TITLE"><Option value="a" /><Option value="b" /></Segment>
  <Text>{`${pick} ${page} ${look}`}</Text>
  <Send text={`${many}: TITLE`} starts>TITLE</Send>
</Card>"##
        .replace("TITLE", title)
}

/// A card's title, and whether its words are read from left to right.
const TITLES: [(&str, bool); 2] = [("Start", true), ("البدء", false)];

/// `by` to the right, or to the left in a card read from the right.
fn ahead(by: Pixels, from_left: bool) -> Point<Pixels> {
    point(if from_left { by } else { -by }, px(0.))
}

#[test]
fn a_card_goes_the_way_its_words_are_read_and_its_picture_from_left_to_right() {
    i18n::use_language_on_this_thread(&ARABIC);
    for (title, from_left) in TITLES {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &worked(title));
        for width in [500., 1400.] {
            wide(&root, cx, width);
            let (back, next) = (shown(cx, "g2-page-back"), shown(cx, "g2-page-next"));
            assert_eq!(back.right() <= next.left(), from_left, "{title}: {back:?} {next:?}");
            let (left, right) = (shown(cx, "g2-press-pick-0"), shown(cx, "g2-press-pick-1"));
            assert!(left.right() < right.left(), "{title}: {left:?} {right:?}");
        }
        // What Gasho says under it goes as the screen does.
        let (words, copy) = (shown(cx, "g2-show-words"), shown(cx, "g2-copy"));
        assert!(copy.right() <= words.left(), "{title}: {copy:?} {words:?}");
    }
}

#[test]
fn a_card_is_worked_the_way_it_goes_on_screens_read_from_right_to_left() {
    i18n::use_language_on_this_thread(&ARABIC);
    for (title, from_left) in TITLES {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &worked(title));
        let next = hub(&root, cx, &["session.input"]);
        settle(&root, cx);
        let state = |name: &str| the_card().state_json()[name].clone();
        let (forward, back) = if from_left {
            ("right", "left")
        } else {
            ("left", "right")
        };

        for (press, value) in [("g2-press-pick-1", "right"), ("g2-press-pick-0", "left")] {
            click(&root, cx, press);
            assert_eq!(state("pick"), json!(value), "{title}");
        }

        let slider = shown(cx, "g2-slider-many");
        let half = ahead(slider.size.width / 2., from_left);
        finger(&root, cx, slider.center(), half, TouchPhase::Ended);
        assert_eq!(state("many"), json!(5), "{title}: with a finger");
        tab_until(&root, cx, |at| at.ends_with("g2-many"));
        cx.simulate_keystrokes(back);
        settle(&root, cx);
        assert_eq!(state("many"), json!(4), "{title}: {back}");
        cx.simulate_keystrokes(forward);
        settle(&root, cx);
        assert_eq!(state("many"), json!(5), "{title}: {forward}");
        let first = slider.center() - ahead(slider.size.width / 2. - px(1.), from_left);
        cx.simulate_click(first, Modifiers::none());
        settle(&root, cx);
        assert_eq!(state("many"), json!(1), "{title}: with the mouse");

        tab_until(&root, cx, |at| at.ends_with("g2-look-0"));
        cx.simulate_keystrokes(forward);
        settle(&root, cx);
        assert_eq!(state("look"), json!("b"), "{title}: {forward}");

        let track = shown(cx, "g2-pull");
        let start = if from_left { track.left() } else { track.right() };
        let from = point(start, track.center().y) + ahead(px(28.), from_left);
        let way = ahead((track.size.width - px(56.)) * 0.97, from_left);
        finger(&root, cx, from, way, TouchPhase::Cancelled);
        assert!(!the_card().is_sent(), "{title}");
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(from + way, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(from + way, MouseButton::Left, Modifiers::none());
        settle(&root, cx);
        assert!(the_card().is_sent(), "{title}: pulled");
        assert_eq!(next()["text"], format!("1: {title}"));
    }
}

#[test]
fn the_key_that_pulls_goes_the_way_the_card_does() {
    i18n::use_language_on_this_thread(&ARABIC);
    for (title, from_left) in TITLES {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &worked(title));
        let _hub = hub(&root, cx, &["session.input"]);
        settle(&root, cx);
        let (forward, back) = if from_left {
            ("right", "left")
        } else {
            ("left", "right")
        };
        tab_until(&root, cx, |at| at.ends_with("g2-send"));
        press_and_let_go(&root, cx, back);
        assert!(!the_card().is_sent(), "{title}: {back}");
        press_and_let_go(&root, cx, forward);
        assert!(the_card().is_sent(), "{title}: {forward}");
    }
}

// The places of the text are the conversation's, which goes the other way than the card.
#[test]
fn a_drag_from_a_card_picks_no_text_on_screens_read_from_right_to_left() {
    i18n::use_language_on_this_thread(&ARABIC);
    for control in ["g2-slider-many", "g2-page-next", "g2-press-pick-0", "g2-pull"] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &worked("Start"));
        wide(&root, cx, 1400.);
        assert!(picked_from(&root, cx, "g2-title", 1).is_some(), "the text is picked");
        assert_eq!(picked_from(&root, cx, control, 1), None, "{control}");
    }
}

/// `color` as it is on the screen: on the way there and back, one with a hue may be a little off.
fn hex(color: gpui::Hsla) -> [u8; 4] {
    let color = gpui::Rgba::from(color);
    [color.r, color.g, color.b, color.a].map(|part| (part * 255.).round() as u8)
}

/// Whether the card is on the ground `color`.
fn is_on(cx: &mut VisualTestContext, color: gpui::Hsla) -> bool {
    let card = shown(cx, "g2-card");
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    quads.iter().any(|quad| {
        let long = quad.bounds.size.width.0 / scale;
        quad.background
            .as_solid()
            .is_some_and(|ground| hex(ground) == hex(color))
            && (long - f32::from(card.size.width)).abs() < 4.
    })
}

#[test]
fn a_card_with_no_picture_is_on_the_ground_of_the_screen_and_one_with_a_picture_on_its_theme_s() {
    const NAMED: &str = r#"<Card title="紙" theme="paper">
  <Canvas width={400} height={100} label="紙"><Rect x={40} y={20} w={100} h={60} fill="c1" /></Canvas>
</Card>"#;
    // g2rusl gives a theme to the cards with something drawn or played alone.
    const WORDS: &str = r#"<Card title="紙" theme="paper"><Text>紙の色</Text></Card>"#;
    let ink = gpui::Hsla::from(gpui::rgb(0x0a0a0a));
    let paper = gpui::Hsla::from(gpui::rgb(0xf7f5f0));
    for theme in [BuiltinTheme::Light, BuiltinTheme::TokyoNight] {
        for (source, own) in [(CHOOSE, None), (WORDS, None), (GEAR, Some(ink)), (NAMED, Some(paper))] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, source);
            cx.update(|_, cx| theme::draw_with(&theme.values(), cx));
            settle(&root, cx);
            let ground = own.unwrap_or_else(|| BACKGROUND().into());
            assert!(is_on(cx, ground), "{theme:?}: {source}");
        }
    }
}
