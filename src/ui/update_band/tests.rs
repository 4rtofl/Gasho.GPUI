// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The band in a window: what it says, and that nothing is downloaded before its button is pressed, nor twice.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gasho_gpui::self_update::feed::Archive;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};

use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::{redraw, tab_to};
use super::super::tests::root_for_test;
use super::*;

const NEW: &str = "999.0.0";

/// A server that answers 404 to everything, and what it was asked for.
fn no_releases() -> (Feed, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let feed = Feed::at(&format!("http://{}", listener.local_addr().unwrap()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut lines = BufReader::new(&stream).lines().map_while(Result::ok);
            let first = lines.next().unwrap_or_default();
            lines.take_while(|line| !line.is_empty()).for_each(drop);
            seen.lock().unwrap().push(first);
            stream
                .write_all(b"HTTP/1.1 404 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                .ok();
        }
    });
    (feed, asked)
}

/// The app in a folder of its own.
fn place(name: &str) -> Place {
    let dir: PathBuf = std::env::temp_dir().join(format!("gasho-update-band-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("gasho-gpui"), "as it was").unwrap();
    Place::of(&dir.join("gasho-gpui"))
}

fn offer(how: Option<How>) -> Offer {
    Offer {
        version: Version::parse(NEW).unwrap(),
        how: how.unwrap_or(How::Replace(Archive {
            file: "a.zip".into(),
            sha256: "a".repeat(64),
            size: 1,
        })),
    }
}

fn window(app: &mut TestAppContext, updates: Updates) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.updates = updates;
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str) {
    let there = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(there.center(), Modifiers::none());
    redraw(root, cx);
}

fn state(root: &Entity<Root>, cx: &VisualTestContext) -> &'static str {
    root.read_with(cx, |root, _| root.update_state())
}

#[test]
fn the_band_tells_of_a_newer_version_and_nothing_is_downloaded_until_its_button_is_pressed() {
    let (feed, asked) = no_releases();
    let place = place("pressed");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = window(&mut app, Updates::new(Some(feed), Some(place.clone()), None));
    assert!(cx.debug_bounds("update").is_none());

    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    redraw(&root, cx);
    assert!(cx.debug_bounds("update-text").is_some());
    assert_eq!(state(&root, cx), "offered");
    assert!(asked.lock().unwrap().is_empty());
    assert!(!place.work().exists());

    // Pressed twice before it is drawn again: one update, whose failure is told, with this version as it was.
    root.update_in(cx, |root, window, cx| {
        root.start_update(window, cx);
        root.start_update(window, cx);
        assert_eq!(root.update_state(), "working");
    });
    redraw(&root, cx);
    assert_eq!(state(&root, cx), "failed");
    assert_eq!(*asked.lock().unwrap(), [format!("GET /{NEW}/a.zip HTTP/1.1")]);
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");

    // The same button tries again.
    click(&root, cx, "update-start");
    assert_eq!(asked.lock().unwrap().len(), 2);
    assert_eq!(state(&root, cx), "failed");
}

#[test]
fn a_version_whose_band_was_closed_is_not_told_of_again_but_the_next_is() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    redraw(&root, cx);
    click(&root, cx, "update-close");
    assert_eq!(state(&root, cx), "quiet");
    assert!(cx.debug_bounds("update").is_none());
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    assert_eq!(state(&root, cx), "quiet");
    let next = Offer {
        version: Version::parse("999.0.1").unwrap(),
        ..offer(None)
    };
    root.update(cx, |root, cx| root.update_found(next, cx));
    assert_eq!(state(&root, cx), "offered");
}

#[test]
fn an_app_that_cannot_replace_itself_has_the_release_to_open_and_says_how() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    root.update(cx, |root, cx| {
        root.update_found(offer(Some(How::ByHand(ByHand::Elsewhere))), cx);
    });
    redraw(&root, cx);
    assert!(cx.debug_bounds("update-start").is_none());
    click(&root, cx, "update-release");
    let version = Version::parse(NEW).unwrap();
    assert_eq!(cx.opened_url(), Some(feed::page(version)));
    assert!(by_hand_text(version, ByHand::Elsewhere).contains("入れたときと同じ方法"));
    assert!(by_hand_text(version, ByHand::Translocated).contains("アプリケーションフォルダに移して"));
}

#[test]
fn the_version_before_says_that_it_is_there_again() {
    let back = |was_put| Back {
        version: NEW.into(),
        was_put,
    };
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::new(None, None, Some(back(true))));
    assert_eq!(state(&root, cx), "back");
    assert!(cx.debug_bounds("update-release").is_some());
    // The version that did not start is not offered at once.
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    assert_eq!(state(&root, cx), "back");
    assert!(back_text(&back(true)).contains("起動しなかった"));
    assert!(back_text(&back(false)).contains("置き換えられなかった"));
}

#[test]
fn the_band_s_buttons_are_come_to_by_tab_and_pressed_by_enter() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    redraw(&root, cx);
    tab_to(&root, cx, "updates:update-close");
    cx.simulate_keystrokes("enter");
    assert_eq!(state(&root, cx), "quiet");
}

#[test]
fn what_is_written_and_not_sent_is_seen() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    assert!(!root.read_with(cx, |root, cx| root.something_written(cx)));
    root.update(cx, |root, cx| {
        root.inputs[INPUT].update(cx, |input, cx| input.set_text("書きかけ", cx));
    });
    assert!(root.read_with(cx, |root, cx| root.something_written(cx)));
}
