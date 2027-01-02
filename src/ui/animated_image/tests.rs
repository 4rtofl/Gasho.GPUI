// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 1〜6 of 4rtofl/Gasho.GPUI#694, in the window (7, what Gasho shows, is in `trial/tests.rs`): a GIF and a
//! WebP of three frames, each shown for a time of its own, that Claude sent in the conversation, in the viewer, in the
//! image the user sent, and in the panel.

use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::attachment::base64_encode;
use gasho_gpui::file_text::decode_base64;
use gasho_gpui::media_controller::{Media, Outcome};
use gpui::{
    Entity, Image, ImageFormat, Modifiers, RenderImage, TestAppContext, VisualTestContext, point, px, rgba, size,
};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::builtin_plugins::TERMINAL_TEST;
use super::super::focus_ring;
use super::super::parts::{drawn, window_for_test};
use super::super::tab_stops::session_tests::{at, press_and_let_go, tab, tab_to, tab_until};
use super::super::tests::{gif, root_for_test};
use super::super::theme::RADIUS_COMPOSER;
use super::super::{INPUT, Root, Route, Screen};
use super::Playback;

/// A WebP of 40 × 30 with three frames, shown for 100ms, 200ms and 300ms.
const WEBP: &str = "UklGRroAAABXRUJQVlA4WAoAAAACAAAAJwAAHQAAQU5JTQYAAAAAAAAAAABBTk1GKgAAAAAAAAAAACcAAB0AAGQAAAJWUDhMEQAAAC8nQAcAB1CUIhel/4GI6H8AAEFOTUYqAAAAAAAAAAAAJwAAHQAAyAAAAFZQOEwRAAAALydABwAHUNCilKf/gYjofwAAQU5NRioAAAAAAAAAAAAnAAAdAAAsAQAAVlA4TBEAAAAvJ0AHAAdQqMoUuf+BiOh/AAA=";
/// One of the same size with one frame, which does not move.
const STILL_WEBP: &str = "UklGRh4AAABXRUJQVlA4TBEAAAAvJ0AHAAdQlCIXpf+BiOh/AAA=";
/// A GIF of 4 × 3 in red, blue, green and see-through, its first pixels red and blue. Its first frame is whole, and the
/// three after it are of a part of it, each after another way of clearing the one before.
const COLORS: &str = "R0lGODlhBAADAIEAAP8AAAAA/wD/AAAAACH5BAUKAAMALAAAAAAEAAMAAAIIRCgwIkKBWQEAIfkECRQAAwAsAQABAAIAAgAAAgPUGBQAIfkEDB4AAwAsAAAAAAIAAQAAAgJMCgAh+QQEAAADACwDAAIAAQABAAACAlQBADs=";

type Sent = (&'static str, ImageFormat, Vec<u8>);

/// The images each test is tried with: their frames are shown for 100ms, 200ms and 300ms.
fn moving() -> [Sent; 2] {
    [
        ("/repo/a.gif", ImageFormat::Gif, gif(&[10, 20, 30])),
        (
            "/repo/a.webp",
            ImageFormat::Webp,
            decode_base64(WEBP).expect("the WebP's bytes"),
        ),
    ]
}

fn decoded(format: ImageFormat, bytes: Vec<u8>, cx: &mut TestAppContext) -> Arc<RenderImage> {
    cx.update(|cx| {
        Image::from_bytes(format, bytes)
            .to_image_data(cx.svg_renderer())
            .expect("an image")
    })
}

/// A window on the session s1 of m1, connected, in which Claude sent `images`, all read. `reduced`: the OS asks for less
/// motion.
fn window(app: &mut TestAppContext, reduced: bool, images: Vec<Sent>) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| set_motion_reduced(cx, reduced));
    let files: Vec<_> = images
        .iter()
        .map(|(path, ..)| json!({"path": path, "kind": "image"}))
        .collect();
    let media: Vec<_> = images
        .into_iter()
        .map(|(path, format, bytes)| (path, decoded(format, bytes, app)))
        .collect();
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.simulate_resize(size(px(1400.), px(900.)));
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "features": ["files"],
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
            }))
            .expect("a machine"),
        ]
        .into();
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().entries = vec![
            serde_json::from_value(json!({
                "uuid": "a", "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": files}}
                ]
            }))
            .expect("an entry"),
        ];
        detail.transcript_mut().revision += 1;
        for (path, image) in media {
            detail.media.put(path, Outcome::Loaded(image));
        }
    });
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.redraw_conversation(cx);
        cx.notify();
    });
    cx.run_until_parked();
}

fn pass(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

/// The frame of the image `path` drawn last in the conversation.
fn frame(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) -> usize {
    root.read_with(cx, |root, _| {
        root.detail_ref()
            .expect("the session is open")
            .playbacks
            .of(path)
            .frame()
    })
}

fn press(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

/// The button over the image in the conversation, by what it does; none where it has none.
fn button_over(cx: &mut VisualTestContext) -> Option<&'static str> {
    ["sent-play", "sent-pause"]
        .into_iter()
        .find(|&button| cx.debug_bounds(button).is_some())
}

/// The image `path` as it was read.
fn image(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) -> Arc<RenderImage> {
    root.read_with(cx, |root, _| {
        match root.detail_ref().and_then(|detail| detail.media.get(path)) {
            Some(Media::Done(Outcome::Loaded(image))) => image.clone(),
            _ => panic!("{path} is read"),
        }
    })
}

/// Which frames of `image` were drawn so far: gpui keeps those it drew.
fn frames_drawn(cx: &mut VisualTestContext, image: &RenderImage) -> Vec<usize> {
    cx.update(|window, _| {
        (0..image.frame_count())
            .filter(|&frame| window.has_image_frame_atlas_entry(image.id, frame))
            .collect()
    })
}

/// The GIF of three frames as the panel is given it, in `file.get`'s answer.
fn panel_file(bytes: &[u8]) -> Value {
    json!({
        "path": "pics/a.gif", "size": 1, "mtime": 0, "writable": true,
        "image": {"mime": "image/gif", "data": base64_encode(bytes)}
    })
}

/// The file of [`panel_file`] open in the panel, `bytes` read just now.
fn read_in_panel(root: &Entity<Root>, cx: &mut VisualTestContext, bytes: &[u8]) {
    root.update(cx, |root, cx| {
        root.open_file("pics/a.gif".into(), cx);
        let file = serde_json::from_value(panel_file(bytes)).expect("a file");
        root.panel_file_received(file, cx);
    });
    cx.run_until_parked();
    redraw(root, cx);
}

/// Whether what has the focus is ringed, as the keys brought the focus to it.
fn ringed(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    let before = focus_ring::drawn::times();
    redraw(root, cx);
    focus_ring::drawn::times() > before
}

/// Whether the buttons under the image say `said`, as 「3 / 24」.
fn says(cx: &mut VisualTestContext, said: &str) -> bool {
    cx.debug_bounds(format!("frame {said}").leak()).is_some()
}

/// The image the viewer shows, of those sent.
fn viewed(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
    root.read_with(cx, |root, _| {
        root.detail_ref()
            .and_then(|detail| detail.viewer.as_ref())
            .map(|viewer| viewer.index)
    })
}

fn open_viewer(root: &Entity<Root>, cx: &mut VisualTestContext, paths: &[&str]) {
    let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
    root.update(cx, |root, cx| root.open_viewer(paths, 0, cx));
    // Drawn again once it has measured its stage.
    redraw(root, cx);
    redraw(root, cx);
}

// 完了の条件 1 and 6.
#[test]
fn an_image_claude_sent_goes_on_to_its_next_frame_after_each_one_s_own_time() {
    for sent in moving() {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, vec![sent]);
        assert_eq!(frame(&root, cx, path), 0, "{path}");
        assert_eq!(button_over(cx), None, "{path}: it plays, with no button over it");
        for (ms, want) in [(99, 0), (1, 1), (199, 1), (1, 2), (299, 2), (1, 0), (100, 1)] {
            pass(cx, ms);
            assert_eq!(frame(&root, cx, path), want, "{path}, {ms}ms on");
        }
    }
}

// 完了の条件 2 and 6.
#[test]
fn the_viewer_stops_an_image_at_its_frame_and_goes_a_frame_at_a_time() {
    for sent in moving() {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, vec![sent]);
        open_viewer(&root, cx, &[path]);
        assert!(says(cx, "1 / 3"), "{path}");
        pass(cx, 100);
        assert!(says(cx, "2 / 3"), "{path}: it plays");

        press(cx, "frame-toggle");
        pass(cx, 1000);
        assert!(says(cx, "2 / 3"), "{path}: stopped");
        for (button, said) in [
            ("frame-next", "3 / 3"),
            ("frame-next", "1 / 3"),
            ("frame-previous", "3 / 3"),
            ("frame-previous", "2 / 3"),
        ] {
            press(cx, button);
            assert!(says(cx, said), "{path}: {button} to {said}");
            pass(cx, 1000);
            assert!(says(cx, said), "{path}: it stays at {said}");
        }

        press(cx, "frame-toggle");
        pass(cx, 199);
        assert!(says(cx, "2 / 3"), "{path}: played again from its frame");
        pass(cx, 1);
        assert!(says(cx, "3 / 3"), "{path}");
        assert_eq!(
            viewed(&root, cx),
            Some(0),
            "{path}: the buttons do not close the viewer"
        );
    }
}

// 完了の条件 2, as it is written: 「3 / 24」.
#[test]
fn the_viewer_says_which_of_all_its_frames_an_image_is_at() {
    let mut app = TestAppContext::single();
    let sent = ("/repo/long.gif", ImageFormat::Gif, gif(&[10; 24]));
    let (root, cx) = window(&mut app, false, vec![sent]);
    open_viewer(&root, cx, &["/repo/long.gif"]);
    pass(cx, 100);
    press(cx, "frame-toggle");
    press(cx, "frame-next");
    assert!(says(cx, "3 / 24"));
}

// 完了の条件 3 and 6.
#[test]
fn where_the_os_asks_for_less_motion_an_image_stands_still_until_it_is_played() {
    for sent in moving() {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, vec![sent]);
        pass(cx, 1000);
        assert_eq!(frame(&root, cx, path), 0, "{path}: it stands still");
        press(cx, "sent-play");
        assert_eq!(viewed(&root, cx), None, "{path}: the button does not open the image");
        for (ms, want) in [(99, 0), (1, 1), (200, 2)] {
            pass(cx, ms);
            assert_eq!(frame(&root, cx, path), want, "{path}, {ms}ms after it is played");
        }
        press(cx, "sent-pause");
        pass(cx, 1000);
        assert_eq!(frame(&root, cx, path), 2, "{path}: stopped at its frame");

        open_viewer(&root, cx, &[path]);
        pass(cx, 1000);
        assert!(says(cx, "1 / 3"), "{path}: still in the viewer too");
        press(cx, "frame-toggle");
        pass(cx, 100);
        assert!(says(cx, "2 / 3"), "{path}: played there");
    }
}

// 完了の条件 4 and 6.
#[test]
fn an_image_scrolled_out_of_sight_asks_for_no_frames() {
    for sent in moving() {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, vec![sent]);
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.entries.extend((0..80).map(|i| {
                serde_json::from_value(json!({
                    "uuid": format!("t{i}"), "role": "user",
                    "blocks": [{"type": "text", "text": format!("{i} 行目")}]
                }))
                .expect("an entry")
            }));
            transcript.revision += 1;
        });
        let scroll_to = |root: &Entity<Root>, cx: &mut VisualTestContext, y: f32| {
            root.update(cx, |root, _| {
                let detail = root.detail_ref().expect("the session is open");
                detail.scroll.set_offset(point(px(0.), px(y)));
            });
            redraw(root, cx);
            // What it had asked for while it was in sight.
            pass(cx, 1000);
        };
        // How often the conversation and the layer over it are drawn in three seconds, five rounds of the image's frames.
        let drawn_in_3s = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            let views = root.read_with(cx, |root, _| {
                [root.conversation_shown(), root.parts.over_conversation.entity_id()]
            });
            let before = views.map(drawn::times);
            for _ in 0..30 {
                pass(cx, 100);
            }
            let after = views.map(drawn::times);
            [after[0] - before[0], after[1] - before[1]]
        };

        scroll_to(&root, cx, 0.);
        let [conversation, layer] = drawn_in_3s(&root, cx);
        assert_eq!(
            conversation, 0,
            "{path}: the conversation is not drawn again for a frame"
        );
        assert!(layer >= 15, "{path}: {layer}");
        scroll_to(&root, cx, -1500.);
        assert_eq!(drawn_in_3s(&root, cx), [0, 0], "{path}: out of sight");
        scroll_to(&root, cx, 0.);
        assert!(drawn_in_3s(&root, cx)[1] >= 15, "{path}: in sight again");
    }
}

// 完了の条件 5.
#[test]
fn an_image_of_one_frame_has_no_buttons() {
    let still = [
        ("/repo/still.gif", ImageFormat::Gif, gif(&[0])),
        (
            "/repo/still.webp",
            ImageFormat::Webp,
            decode_base64(STILL_WEBP).expect("the WebP's bytes"),
        ),
    ];
    for sent in still {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, vec![sent]);
        let shown = image(&root, cx, path);
        assert_eq!(frames_drawn(cx, &shown), [0], "{path} is drawn");
        assert_eq!(button_over(cx), None, "{path}");
        open_viewer(&root, cx, &[path]);
        assert!(cx.debug_bounds("viewer-picture").is_some(), "{path} is drawn");
        for button in ["frame-previous", "frame-toggle", "frame-next"] {
            assert!(cx.debug_bounds(button).is_none(), "{path}: {button}");
        }
    }
}

// Space, 「,」 and 「.」 are the frames', and ← → stay the images'.
#[test]
fn the_viewer_s_keys_play_an_image_and_the_arrows_go_to_the_others() {
    let mut app = TestAppContext::single();
    let [gif, webp] = moving();
    let paths = [gif.0, webp.0];
    let (root, cx) = window(&mut app, true, vec![gif, webp]);
    // Opened by the pointer, the picture in the conversation has the focus, and Space of its own.
    press(cx, "sent-slot");
    redraw(&root, cx);
    let opened = viewed(&root, cx).expect("the picture pressed is open");
    for (key, said) in [(".", "2 / 3"), (".", "3 / 3"), (",", "2 / 3"), ("ctrl-.", "2 / 3")] {
        cx.simulate_keystrokes(key);
        assert!(says(cx, said), "{key} to {said}");
    }
    press_and_let_go(&root, cx, "space");
    pass(cx, 200);
    assert!(says(cx, "3 / 3"), "Space plays it");
    press_and_let_go(&root, cx, "space");
    pass(cx, 1000);
    assert!(says(cx, "3 / 3"), "Space stops it");
    assert_eq!(viewed(&root, cx), Some(opened));

    cx.simulate_keystrokes("right");
    redraw(&root, cx);
    assert_eq!(viewed(&root, cx), Some(1 - opened));
    assert!(says(cx, "1 / 3"), "the other image is at its first frame");
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert_eq!(viewed(&root, cx), None);

    // With the keys in the message box, what is typed under the viewer is not written there.
    cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
    open_viewer(&root, cx, &paths);
    cx.simulate_keystrokes(".");
    assert!(says(cx, "2 / 3"));
    assert!(root.read_with(cx, |root, cx| root.field(INPUT, cx).read(cx).text().is_empty()));
}

// X11 does not say of a key that goes down again and again that it is held down.
#[test]
fn space_held_down_plays_an_image_once() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    open_viewer(&root, cx, &[path]);
    cx.simulate_keystrokes("space space space");
    press_and_let_go(&root, cx, "space");
    pass(cx, 100);
    assert!(says(cx, "2 / 3"), "played");
    press_and_let_go(&root, cx, "space");
    pass(cx, 1000);
    assert!(says(cx, "2 / 3"), "let go and pressed again, it stops it");
}

#[test]
fn an_image_the_user_sent_and_one_in_the_panel_are_played_alike() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, false, vec![gif]);
    let played = |cx: &mut VisualTestContext| {
        assert!(says(cx, "1 / 3"));
        pass(cx, 100);
        assert!(says(cx, "2 / 3"), "it plays");
        press(cx, "frame-toggle");
        pass(cx, 1000);
        assert!(says(cx, "2 / 3"), "stopped");
        // The keys are the image's, once its button is pressed.
        cx.simulate_keystrokes(".");
        assert!(says(cx, "3 / 3"));
        cx.simulate_keystrokes("space");
        pass(cx, 300);
        assert!(says(cx, "1 / 3"), "played again");
    };

    root.update(cx, |root, cx| root.open_attached_image(path.into(), "a.gif".into(), cx));
    redraw(&root, cx);
    redraw(&root, cx);
    played(cx);
    root.update(cx, |root, cx| root.close_viewer(cx));
    redraw(&root, cx);
    assert!(cx.debug_bounds("frame-toggle").is_none());

    read_in_panel(&root, cx, &super::super::tests::gif(&[10, 20, 30]));
    played(cx);
}

// As browsers show them: a frame of no time (or of 10ms at most) for 100ms.
#[test]
fn a_frame_of_no_time_is_shown_for_a_tenth_of_a_second() {
    let mut app = TestAppContext::single();
    let image = decoded(ImageFormat::Gif, gif(&[0, 1, 2]), &mut app);
    let playback = Playback::default();
    let start = app.executor().now();
    for (ms, want) in [(0, 0), (99, 0), (100, 1), (199, 1), (200, 2), (219, 2), (220, 0)] {
        let now = start + Duration::from_millis(ms);
        assert_eq!(playback.advance(&image, now, false), want, "{ms}ms");
    }
    // Seen again after ten thousand rounds, where it would have been.
    let later = start + Duration::from_millis(220 * 10_000 + 150);
    assert_eq!(playback.advance(&image, later, false), 1);
}

// 完了の条件 1, 2 and 6: the frame it is at is the one drawn, in the conversation and in the viewer.
#[test]
fn the_frame_an_image_is_at_is_the_one_drawn() {
    for sent in moving() {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, vec![sent.clone()]);
        let playing = image(&root, cx, path);
        assert_eq!(frames_drawn(cx, &playing), [0], "{path}");
        pass(cx, 100);
        assert_eq!(frames_drawn(cx, &playing), [0, 1], "{path}");
        pass(cx, 200);
        assert_eq!(frames_drawn(cx, &playing), [0, 1, 2], "{path}");

        // Still in the conversation, the frames are the viewer's.
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, vec![sent]);
        open_viewer(&root, cx, &[path]);
        let viewed = image(&root, cx, path);
        assert_eq!(frames_drawn(cx, &viewed), [0], "{path}");
        cx.simulate_keystrokes(",");
        assert_eq!(frames_drawn(cx, &viewed), [0, 2], "{path}");
    }
}

// The buttons under an image are the window's others: Tab comes to them, and Enter or Space presses the one it is at.
#[test]
fn the_keys_come_to_the_buttons_under_an_image_and_press_them() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    cx.update(|window, _| window.activate_window());

    let pressed = |root: &Entity<Root>, cx: &mut VisualTestContext, of: &str| {
        assert!(says(cx, "1 / 3"), "{of}");
        tab_to(root, cx, &format!("{of}:frame-next"));
        assert!(ringed(root, cx), "{of}");
        press_and_let_go(root, cx, "enter");
        assert!(says(cx, "2 / 3"), "{of}: Enter");
        press_and_let_go(root, cx, "space");
        assert!(says(cx, "3 / 3"), "{of}: Space");
        // Its own keys, wherever the focus is among its buttons.
        cx.simulate_keystrokes(",");
        assert!(says(cx, "2 / 3"), "{of}: 「,」");
        tab(root, cx, true);
        assert_eq!(at(root, cx), format!("{of}:frame-toggle"));
        press_and_let_go(root, cx, "space");
        pass(cx, 200);
        assert!(says(cx, "3 / 3"), "{of}: played");
        press_and_let_go(root, cx, "enter");
        pass(cx, 1000);
        assert!(says(cx, "3 / 3"), "{of}: stopped");
        tab(root, cx, true);
        assert_eq!(at(root, cx), format!("{of}:frame-previous"));
        press_and_let_go(root, cx, "space");
        assert!(says(cx, "2 / 3"), "{of}");
    };

    open_viewer(&root, cx, &[path]);
    pressed(&root, cx, "viewer");
    // The keys brought to another button, Space is that one's.
    tab_to(&root, cx, "viewer:close");
    press_and_let_go(&root, cx, "space");
    redraw(&root, cx);
    assert_eq!(viewed(&root, cx), None);

    root.update(cx, |root, cx| root.open_attached_image(path.into(), "a.gif".into(), cx));
    redraw(&root, cx);
    redraw(&root, cx);
    pressed(&root, cx, "viewer");
    root.update(cx, |root, cx| root.close_viewer(cx));
    redraw(&root, cx);

    read_in_panel(&root, cx, &super::super::tests::gif(&[10, 20, 30]));
    pressed(&root, cx, "files");
}

// 4rtofl/Gasho.Epic#1847: an image open over the window occludes it, and the element the window draws first hears nothing
// of what is pressed there.
#[test]
fn a_button_under_an_image_pressed_with_the_pointer_leaves_no_ring() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    cx.update(|window, _| window.activate_window());

    let pressed = |root: &Entity<Root>, cx: &mut VisualTestContext, of: &str| {
        tab_to(root, cx, &format!("{of}:frame-next"));
        assert!(ringed(root, cx), "{of}: Tab brought the focus there");
        press(cx, "frame-toggle");
        assert!(!ringed(root, cx), "{of}: another pressed with the pointer");
    };

    open_viewer(&root, cx, &[path]);
    pressed(&root, cx, "viewer");
    root.update(cx, |root, cx| root.close_viewer(cx));
    redraw(&root, cx);

    root.update(cx, |root, cx| root.open_attached_image(path.into(), "a.gif".into(), cx));
    redraw(&root, cx);
    redraw(&root, cx);
    pressed(&root, cx, "viewer");
    root.update(cx, |root, cx| root.close_viewer(cx));
    redraw(&root, cx);

    read_in_panel(&root, cx, &super::super::tests::gif(&[10, 20, 30]));
    pressed(&root, cx, "files");
}

// Opened by the pointer, the viewer gives its first button the focus with no ring: Space plays the image all the same,
// after another of its keys too.
#[test]
fn space_plays_an_image_opened_by_the_pointer_and_presses_no_button() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    cx.update(|window, _| window.activate_window());
    root.update(cx, |root, cx| root.open_attached_image(path.into(), "a.gif".into(), cx));
    redraw(&root, cx);
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "viewer:close");
    cx.simulate_keystrokes(".");
    assert!(says(cx, "2 / 3"));
    press_and_let_go(&root, cx, "space");
    assert!(
        root.read_with(cx, |root, _| root.detail_ref().is_some_and(|detail| detail.viewing())),
        "still open"
    );
    pass(cx, 200);
    assert!(says(cx, "3 / 3"), "played");
    press_and_let_go(&root, cx, "space");

    // The pointer used again, it is so wherever the keys had brought the focus.
    tab_to(&root, cx, "viewer:frame-next");
    press_and_let_go(&root, cx, "space");
    assert!(says(cx, "1 / 3"), "the button the keys came to");
    // Pressed again at once, a key is one held down.
    pass(cx, 100);
    press(cx, "frame-toggle");
    press_and_let_go(&root, cx, "space");
    pass(cx, 1000);
    assert!(says(cx, "1 / 3"), "stopped, and not gone on by the button");
}

// The image pressed leaves the ring of the button Tab came to, and Space is that button's, as Enter is.
#[test]
fn space_presses_the_button_that_has_the_ring_once_the_image_was_pressed() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    cx.update(|window, _| window.activate_window());
    open_viewer(&root, cx, &[path]);
    tab_to(&root, cx, "viewer:close");
    press(cx, "viewer-picture");
    assert!(ringed(&root, cx));
    press_and_let_go(&root, cx, "space");
    redraw(&root, cx);
    assert_eq!(viewed(&root, cx), None);
}

// Opened by the keys, it is so too: the focus comes to its first button on its own, and Space is that one's once Tab has
// come to it.
#[test]
fn space_plays_an_image_opened_by_the_keys_until_tab_comes_to_a_button() {
    const PATH: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-a.gif";
    let mut app = TestAppContext::single();
    let sent = (PATH, ImageFormat::Gif, gif(&[10, 20, 30]));
    let (root, cx) = window(&mut app, true, vec![sent]);
    cx.update(|window, _| window.activate_window());
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().entries = vec![
            serde_json::from_value(json!({
                "uuid": "u", "role": "user", "blocks": [{"type": "text", "text": format!("見て\n@{PATH}")}]
            }))
            .expect("an entry"),
        ];
        detail.transcript_mut().revision += 1;
    });
    redraw(&root, cx);
    let picture = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
    for time in ["at first", "after Tab had come to 「閉じる」"] {
        assert_eq!(at(&root, cx), picture, "{time}");
        press_and_let_go(&root, cx, "enter");
        redraw(&root, cx);
        redraw(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close", "{time}");
        assert!(says(cx, "1 / 3"), "{time}");
        press_and_let_go(&root, cx, "space");
        pass(cx, 100);
        assert!(says(cx, "2 / 3"), "{time}: played");
        tab_to(&root, cx, "viewer:close");
        press_and_let_go(&root, cx, "space");
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.detail_ref().is_some_and(|detail| !detail.viewing())));
    }
}

// The keys do nothing to an image the viewer went on from, while the next one is read.
#[test]
fn an_image_the_viewer_went_on_from_is_not_moved_by_the_keys() {
    const READING: &str = "/repo/b.png";
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        // Asked for, and no answer to it: it is being read.
        let _ = detail.media.want_opened(READING);
    });
    open_viewer(&root, cx, &[path, READING]);
    assert!(says(cx, "1 / 3"));
    cx.simulate_keystrokes("right");
    redraw(&root, cx);
    assert_eq!(viewed(&root, cx), Some(1));
    cx.simulate_keystrokes(".");
    cx.simulate_keystrokes("left");
    redraw(&root, cx);
    assert_eq!(viewed(&root, cx), Some(0));
    assert!(says(cx, "1 / 3"));
}

// The arrows go nowhere from an image alone, which stays where it was stopped.
#[test]
fn the_arrows_leave_an_image_alone_where_it_was_stopped() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    open_viewer(&root, cx, &[path]);
    cx.simulate_keystrokes(".");
    cx.simulate_keystrokes("right");
    redraw(&root, cx);
    assert!(says(cx, "2 / 3"));
}

// The button over an image in the conversation, where the OS asks for less motion, is one of its controls.
#[test]
fn the_keys_come_to_the_button_that_plays_an_image_in_the_conversation() {
    for sent in moving() {
        let path = sent.0;
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, vec![sent]);
        cx.update(|window, _| window.activate_window());
        tab_until(&root, cx, |at| at.starts_with("session:play-"));
        assert!(ringed(&root, cx), "{path}");
        for (key, plays) in [("space", true), ("enter", false), ("enter", true)] {
            let before = frame(&root, cx, path);
            press_and_let_go(&root, cx, key);
            assert_eq!(viewed(&root, cx), None, "{path}: {key} does not open the image");
            pass(cx, 300);
            assert_eq!(frame(&root, cx, path) != before, plays, "{path}: {key}");
        }
    }
}

// An image stopped stays so as the OS asks for less motion no more, and can still be played.
#[test]
fn an_image_stopped_in_the_conversation_keeps_its_button() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    press(cx, "sent-play");
    pass(cx, 100);
    press(cx, "sent-pause");
    assert_eq!(frame(&root, cx, path), 1);
    cx.update(|_, cx| {
        set_motion_reduced(cx, false);
        cx.refresh_windows();
    });
    redraw(&root, cx);
    pass(cx, 1000);
    assert_eq!(frame(&root, cx, path), 1, "still stopped");
    press(cx, "sent-play");
    pass(cx, 200);
    assert_eq!(frame(&root, cx, path), 2, "played again");
}

// Sent again under the same path, an image starts anew: it stands still, and its button says that it plays it.
#[test]
fn an_image_played_and_sent_again_stands_still_under_a_button_that_plays_it() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    press(cx, "sent-play");
    pass(cx, 100);
    assert_eq!((frame(&root, cx, path), button_over(cx)), (1, Some("sent-pause")));
    let again = decoded(ImageFormat::Gif, super::super::tests::gif(&[10, 20, 30, 40]), cx);
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        detail.media.put(path, Outcome::Loaded(again));
    });
    redraw(&root, cx);
    assert_eq!((frame(&root, cx, path), button_over(cx)), (0, Some("sent-play")));
    press(cx, "sent-play");
    pass(cx, 100);
    assert_eq!(frame(&root, cx, path), 1, "played");
}

// Read again as it is (the panel's 再読み込み, or connected again), an image of the panel stays at the frame it was
// stopped at; written meanwhile, it is another.
#[test]
fn an_image_of_the_panel_read_again_stays_where_it_was_stopped() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, false, Vec::new());
    let bytes = gif(&[10, 20, 30]);
    read_in_panel(&root, cx, &bytes);
    press(cx, "frame-toggle");
    press(cx, "frame-next");
    assert!(says(cx, "2 / 3"));
    read_in_panel(&root, cx, &bytes);
    assert!(says(cx, "2 / 3"), "the same image");
    pass(cx, 1000);
    assert!(says(cx, "2 / 3"), "still stopped");
    read_in_panel(&root, cx, &gif(&[10, 20, 30, 40]));
    assert!(says(cx, "1 / 4"), "another");
}

// Written meanwhile, it is not shown until it is worked out, nor are its buttons: the keys go on being the image's
// where one of them had the focus.
#[test]
fn an_image_of_the_panel_written_meanwhile_keeps_the_keys_from_its_button() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, Vec::new());
    cx.update(|window, _| window.activate_window());
    read_in_panel(&root, cx, &gif(&[10, 20, 30]));
    tab_to(&root, cx, "files:frame-next");
    root.update(cx, |root, cx| {
        let file = serde_json::from_value(panel_file(&gif(&[10, 20, 30, 40]))).expect("a file");
        root.panel_file_received(file, cx);
        cx.notify();
    });
    cx.run_until_parked();
    redraw(&root, cx);
    assert!(says(cx, "1 / 4"));
    cx.simulate_keystrokes(".");
    assert!(says(cx, "2 / 4"));
}

// Gone on from, it keeps no keys from the plugins' buttons: what takes its place may be no image that can be shown.
#[test]
fn an_image_the_panel_went_on_from_takes_no_keys() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, Vec::new());
    read_in_panel(&root, cx, &gif(&[10, 20, 30]));
    let moves = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.dock.read(cx).files.playback.moves());
    assert!(moves(cx));
    root.update(cx, |root, cx| root.open_file("pics/b.png".into(), cx));
    redraw(&root, cx);
    assert!(!moves(cx));
}

// Each frame draws the panel again: the squares behind the image are one quad, not one each. gpui leaves out the first
// square of such a quad: it is one square to the left of the box, which cuts it, for the box's first to be painted.
#[test]
fn the_squares_behind_an_image_of_the_panel_are_painted_at_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, false, Vec::new());
    read_in_panel(&root, cx, &gif(&[10, 20, 30]));
    assert!(says(cx, "1 / 3"));
    let squares: Vec<_> = cx.update(|window, _| {
        let scale = window.scale_factor();
        let ground = gpui::checkerboard(rgba(0xffffff0d), 8. * scale);
        (window.painted_quads().into_iter())
            .filter(|quad| quad.background == ground)
            .map(|quad| quad.bounds.map(|at| px(at.0 / scale)))
            .collect()
    });
    let [squares] = squares[..] else { panic!("{squares:?}") };
    // Within its border of 1px.
    let picture = cx.debug_bounds("panel-picture").expect("the image's box");
    for (side, apart) in [
        ("left", squares.left() + px(8.) - picture.left()),
        ("top", squares.top() - picture.top()),
        ("right", picture.right() - squares.right()),
        ("bottom", picture.bottom() - squares.bottom()),
    ] {
        assert!(apart >= px(0.) && apart <= px(2.), "{side}: {squares:?} in {picture:?}");
    }
}

// The room for an image is the same before its buttons are drawn under it as after: the first frame shown is no larger
// than the ones that follow.
#[test]
fn an_image_the_viewer_goes_to_has_the_room_its_buttons_leave_from_the_first() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let still = (
        "/repo/still.webp",
        ImageFormat::Webp,
        decode_base64(STILL_WEBP).expect("the WebP's bytes"),
    );
    let paths = [still.0, gif.0];
    let (root, cx) = window(&mut app, true, vec![still, gif]);
    let room = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            let viewer = root.detail_ref().and_then(|detail| detail.viewer.as_ref());
            viewer.expect("the viewer is open").stage.expect("it is measured")
        })
    };
    open_viewer(&root, cx, &paths);
    assert!(cx.debug_bounds("frame-toggle").is_none());
    let before = room(cx);
    cx.simulate_keystrokes("right");
    redraw(&root, cx);
    assert!(says(cx, "1 / 3"));
    assert_eq!(room(cx), before);
}

/// The conversation of [`window`], with 60 paragraphs before the images sent and after them; or, where `paged`, in one
/// page, whose answer they are, before the images alone.
fn between_texts(root: &Entity<Root>, cx: &mut VisualTestContext, paged: bool) {
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        let said = |uuid: &str| {
            let text = "一つの段落。\n\n".repeat(60);
            serde_json::from_value(json!({
                "uuid": uuid, "role": "assistant", "blocks": [{"type": "text", "text": text}]
            }))
            .expect("an entry")
        };
        transcript.entries.insert(0, said("before"));
        if !paged {
            transcript.entries.push(said("after"));
        }
        let asked = json!({"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": "撮って"}]});
        (transcript.entries).insert(0, serde_json::from_value(asked).expect("an entry"));
        if paged {
            let turns = json!([{"index": 0, "uuid": "u", "prompt": "撮って", "endTs": "2026-12-13T03:10:00Z"}]);
            transcript.turns = serde_json::from_value(turns).expect("turns");
        }
        transcript.revision += 1;
    });
    redraw(root, cx);
}

/// Scrolls the conversation for `selector`, drawn in it, to be `y` down the window at its top.
fn bring(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str, y: gpui::Pixels) {
    for _ in 0..3 {
        let top = cx.debug_bounds(selector).expect("it is drawn").top();
        root.update(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            let paged = detail.transcript().turns.is_some();
            let scroll = if paged { &detail.paging.scroll } else { &detail.scroll };
            let offset = scroll.offset();
            scroll.set_offset(point(offset.x, offset.y + y - top));
        });
        redraw(root, cx);
    }
    let top = cx.debug_bounds(selector).expect("it is drawn").top();
    assert!((top - y).abs() <= px(1.), "{top:?}, not {y:?}");
}

// The conversation goes on under the message box, which takes what is pressed over it.
#[test]
fn the_button_over_an_image_is_not_pressed_through_the_message_box() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    between_texts(&root, cx, false);
    let message_box = cx.debug_bounds("message-box").expect("the box is drawn");
    // Out of sight, the image is not drawn, nor its button.
    bring(&root, cx, "sent-slot", px(300.));
    bring(&root, cx, "sent-play", message_box.center().y - px(super::BUTTON / 2.));
    let button = cx
        .debug_bounds("sent-play")
        .expect("the button is under the box")
        .center();
    assert!(message_box.contains(&button), "{button:?}");
    cx.simulate_click(button, Modifiers::none());
    pass(cx, 1000);
    assert_eq!(frame(&root, cx, path), 0, "it is not played");
    assert_eq!(viewed(&root, cx), None, "nor opened");
}

// Pressed, the button takes the keys from the terminal, as the conversation around it does.
#[test]
fn the_button_over_an_image_pressed_takes_the_keys_from_the_terminal() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, true, vec![gif]);
    cx.update(|window, _| window.activate_window());
    root.update_in(cx, |root, window, cx| root.open_terminal(TERMINAL_TEST, window, cx));
    redraw(&root, cx);
    redraw(&root, cx);
    let in_terminal = |cx: &mut VisualTestContext| cx.update(|window, cx| root.read(cx).terminal_focused(window, cx));
    assert!(in_terminal(cx));
    press(cx, "sent-play");
    assert!(!in_terminal(cx));
    pass(cx, 100);
    assert_eq!(frame(&root, cx, path), 1, "played");
}

// A page goes on under the message box's top corners, and what is drawn over it does too.
#[test]
fn an_image_on_a_page_is_drawn_down_to_the_message_box_s_corners() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let (root, cx) = window(&mut app, false, vec![gif]);
    between_texts(&root, cx, true);
    let drew = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).drew())
    };
    let box_top = cx.debug_bounds("message-box").expect("the box is drawn").top();
    bring(&root, cx, "sent-slot", box_top + px(RADIUS_COMPOSER / 2.));
    assert_eq!(drew(&root, cx), 1, "beside its corners");
    bring(&root, cx, "sent-slot", box_top + px(RADIUS_COMPOSER + 8.));
    assert_eq!(drew(&root, cx), 0, "all behind it");
}

// What the conversation shows is let go of once another screen takes its place.
#[test]
fn an_image_played_is_not_kept_once_the_conversation_is_left() {
    let mut app = TestAppContext::single();
    let [gif, _] = moving();
    let path = gif.0;
    let (root, cx) = window(&mut app, false, vec![gif]);
    let shown = Arc::downgrade(&image(&root, cx, path));
    assert!(shown.upgrade().is_some());
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(shown.upgrade().is_none());
}

// A GIF is read apart from gpui, for one gone wrong: a whole one comes out as gpui reads it.
#[test]
fn a_whole_gif_is_read_as_gpui_reads_it() {
    let mut app = TestAppContext::single();
    let bytes = decode_base64(COLORS).expect("the GIF's bytes");
    let by_gpui = decoded(ImageFormat::Gif, bytes.clone(), &mut app);
    let read = super::super::media::read_gif(bytes).expect("a GIF");
    assert_eq!((read.frame_count(), by_gpui.frame_count()), (4, 4));
    for frame in 0..4 {
        assert_eq!(read.size(frame), by_gpui.size(frame), "{frame}");
        assert_eq!(read.as_bytes(frame), by_gpui.as_bytes(frame), "{frame}");
        assert_eq!(read.delay(frame), by_gpui.delay(frame), "{frame}");
    }
    // Red and blue, in the order gpui draws them from: BGRA.
    let first = read.as_bytes(0).expect("its pixels");
    assert_eq!(first[..8], [0, 0, 0xff, 0xff, 0xff, 0, 0, 0xff]);
}

// gpui reads on for ever in a GIF that does not say where it ends, or that goes wrong between two frames or in one.
#[test]
fn a_gif_cut_short_or_gone_wrong_shows_the_frames_whole_in_it() {
    let app = TestAppContext::single();
    let whole = gif(&[10, 20, 30]);
    let frame = (whole.len() - 1 - 19) / 3;
    let at = |frames: usize| 19 + frames * frame;
    let with = |place: usize, byte: u8| {
        let mut bytes = whole.clone();
        bytes[place] = byte;
        bytes
    };
    let mut vast = whole.clone();
    vast[6..10].fill(0xff);
    let mut flat = whole.clone();
    flat[6..10].fill(0);
    // Its second frame's codes start and end, with no pixel between them.
    let missing = [&whole[..at(1) + 18], &[2, 1, 0x2c, 0], &whole[at(2)..]].concat();
    for (bytes, frames, how) in [
        (whole.clone(), Some(3), "whole"),
        (whole[..at(3)].to_vec(), Some(3), "with no end"),
        (whole[..at(3) - 3].to_vec(), Some(2), "cut in its last frame"),
        (with(at(3), 0x99), Some(3), "with something else in its end's place"),
        (with(at(1) + 1, 0x99), Some(1), "with an extension of no known kind"),
        (with(at(2) + 18, 0), Some(2), "with a frame whose codes have no size"),
        (with(at(1) + 20, 0x3c), Some(1), "with a frame of a code there is not"),
        (missing, Some(2), "with no pixel in its second frame"),
        (vast, None, "of more than the memory there is"),
        (flat, None, "of no size"),
        (whole[..at(0) + 4].to_vec(), None, "cut in its first frame"),
        (whole[..at(0)].to_vec(), None, "of no frame"),
        (whole[..8].to_vec(), None, "cut in its head"),
    ] {
        let came = app.update(|cx| super::super::media::decoded("a.gif", "image/gif", bytes, cx.svg_renderer()));
        let read = match came {
            Outcome::Loaded(image) => Some(image.frame_count()),
            _ => None,
        };
        assert_eq!(read, frames, "{how}");
    }
}
