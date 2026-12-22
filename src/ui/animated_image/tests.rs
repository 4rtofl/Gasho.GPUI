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
use gpui::{Entity, Image, ImageFormat, Modifiers, RenderImage, TestAppContext, VisualTestContext, point, px, size};
use serde_json::json;

use super::super::anim::set_motion_reduced;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::{gif, root_for_test};
use super::super::{INPUT, MediaEntry, Root, Screen};
use super::Playback;

/// A WebP of 40 × 30 with three frames, shown for 100ms, 200ms and 300ms.
const WEBP: &str = "UklGRroAAABXRUJQVlA4WAoAAAACAAAAJwAAHQAAQU5JTQYAAAAAAAAAAABBTk1GKgAAAAAAAAAAACcAAB0AAGQAAAJWUDhMEQAAAC8nQAcAB1CUIhel/4GI6H8AAEFOTUYqAAAAAAAAAAAAJwAAHQAAyAAAAFZQOEwRAAAALydABwAHUNCilKf/gYjofwAAQU5NRioAAAAAAAAAAAAnAAAdAAAsAQAAVlA4TBEAAAAvJ0AHAAdQqMoUuf+BiOh/AAA=";
/// One of the same size with one frame, which does not move.
const STILL_WEBP: &str = "UklGRh4AAABXRUJQVlA4TBEAAAAvJ0AHAAdQlCIXpf+BiOh/AAA=";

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
fn window<'a>(
    app: &'a mut TestAppContext,
    reduced: bool,
    images: Vec<Sent>,
) -> (Entity<Root>, &'a mut VisualTestContext) {
    app.update(|cx| set_motion_reduced(cx, reduced));
    let files: Vec<_> = images
        .iter()
        .map(|(path, ..)| json!({"path": path, "kind": "image"}))
        .collect();
    let media: Vec<_> = images
        .into_iter()
        .map(|(path, format, bytes)| (path.to_owned(), MediaEntry::Loaded(decoded(format, bytes, app))))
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
        detail.transcript.entries = vec![
            serde_json::from_value(json!({
                "uuid": "a", "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": files}}
                ]
            }))
            .expect("an entry"),
        ];
        detail.transcript.revision += 1;
        detail.media.make_mut().extend(media);
    });
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.parts.conversation.update(cx, |_, cx| cx.notify());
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
        assert!(
            cx.debug_bounds("sent-play").is_none(),
            "{path}: it plays, with no button over it"
        );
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
        press(cx, "sent-play");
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
            let transcript = &mut root.detail_mut().expect("the session is open").transcript;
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
                [
                    root.parts.conversation.entity_id(),
                    root.parts.over_conversation.entity_id(),
                ]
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
        assert!(cx.debug_bounds("sent-slot").is_some(), "{path} is drawn");
        assert!(cx.debug_bounds("sent-play").is_none(), "{path}");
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
    cx.simulate_keystrokes("space");
    pass(cx, 200);
    assert!(says(cx, "3 / 3"), "Space plays it");
    cx.simulate_keystrokes("space");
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
    assert!(root.read_with(cx, |root, cx| root.inputs[INPUT].read(cx).text().is_empty()));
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

    root.update(cx, |root, cx| {
        root.open_file("pics/a.gif".into(), cx);
        let file = json!({
            "path": "pics/a.gif", "size": 1, "mtime": 0, "writable": true,
            "image": {"mime": "image/gif", "data": base64_encode(&super::super::tests::gif(&[10, 20, 30]))}
        });
        root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
    });
    cx.run_until_parked();
    redraw(&root, cx);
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
