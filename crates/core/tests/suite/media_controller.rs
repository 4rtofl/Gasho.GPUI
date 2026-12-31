// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pictures are `&str`s here, where the screen's are what it draws.

use gasho_gpui_core::media_controller::{Conversation, Media, MediaController, Outcome, Read};
use gasho_gpui_core::reply_image::{ReplyImage, reply_image};

type Controller = MediaController<&'static str>;

fn conversation(session_id: &str) -> Conversation {
    Conversation {
        machine: "m1".into(),
        session_id: session_id.into(),
    }
}

/// A controller with the conversation of s1 open.
fn opened() -> Controller {
    let mut controller = Controller::default();
    assert!(controller.open(conversation("s1")).is_empty());
    controller
}

/// An image Claude sent, read through gasho-hub's `/media/`.
fn sent(path: &str) -> ReplyImage {
    ReplyImage::Local {
        abs: path.into(),
        rel: None,
    }
}

/// An image of a reply, in the session's folder /repo or on the web.
fn replied(src: &str) -> ReplyImage {
    reply_image(src, Some("/repo")).expect("an image")
}

fn ask(controller: &mut Controller, image: ReplyImage) -> Read {
    controller.want(image).expect("it was not asked for yet")
}

fn loaded(picture: &'static str) -> Media<&'static str> {
    Media::Done(Outcome::Loaded(picture))
}

#[test]
fn an_image_is_read_once_however_often_and_however_it_is_wanted() {
    let mut controller = opened();
    let read = ask(&mut controller, replied("./docs/a.png"));
    assert_eq!(read.image(), &replied("docs/a.png"));
    assert_eq!(read.conversation(), &conversation("s1"));
    assert_eq!(controller.want(replied("docs/a.png")), None);
    assert_eq!(controller.want(sent("/repo/docs/a.png")), None, "the same file");
    assert_eq!(
        controller.media("/repo/docs/a.png"),
        Some(&Media::Reading(read.clone()))
    );

    assert!(controller.finish(&read, Outcome::Loaded("a")));
    assert_eq!(controller.media("/repo/docs/a.png"), Some(&loaded("a")));
    assert_eq!(controller.want(replied("docs/a.png")), None);
}

#[test]
fn answers_go_each_to_its_image_in_any_order() {
    let mut controller = opened();
    let file = ask(&mut controller, replied("a.png"));
    let web = ask(&mut controller, replied("https://example.com/b.png"));
    let media = ask(&mut controller, sent("/tmp/c.ico"));

    assert!(controller.finish(&media, Outcome::Unsupported("image/x-icon".into())));
    assert!(controller.finish(&web, Outcome::Loaded("b")));
    assert_eq!(controller.media("/repo/a.png"), Some(&Media::Reading(file.clone())));
    assert!(controller.finish(&file, Outcome::Loaded("a")));

    assert_eq!(controller.media("/repo/a.png"), Some(&loaded("a")));
    assert_eq!(controller.media("https://example.com/b.png"), Some(&loaded("b")));
    let unsupported = Media::Done(Outcome::Unsupported("image/x-icon".into()));
    assert_eq!(controller.media("/tmp/c.ico"), Some(&unsupported));
}

// The dock closing, or the page being opened again, is nothing to the controller: only another conversation is.
#[test]
fn an_answer_is_taken_and_kept_for_as_long_as_its_conversation_is_open() {
    let mut controller = opened();
    let first = ask(&mut controller, replied("a.png"));
    let second = ask(&mut controller, replied("b.png"));
    controller.finish(&first, Outcome::Loaded("a"));

    assert!(controller.open(conversation("s1")).is_empty(), "it is open already");
    assert_eq!(controller.media("/repo/a.png"), Some(&loaded("a")));
    assert!(controller.finish(&second, Outcome::Loaded("b")));
    assert_eq!(controller.media("/repo/b.png"), Some(&loaded("b")));
}

#[test]
fn another_conversation_gives_back_the_pictures_and_takes_no_answer_of_the_one_before() {
    let mut controller = opened();
    for (path, picture) in [("/a.png", "a"), ("/b.png", "b")] {
        let read = ask(&mut controller, sent(path));
        controller.finish(&read, Outcome::Loaded(picture));
    }
    let late = ask(&mut controller, sent("/c.png"));

    // As /clear does too, which gives the session a new ID.
    assert_eq!(controller.open(conversation("s2")), ["a", "b"]);
    assert_eq!(controller.media("/a.png"), None);
    let read = ask(&mut controller, sent("/c.png"));
    assert_eq!(read.conversation(), &conversation("s2"));
    assert!(!controller.finish(&late, Outcome::Loaded("of s1")));
    assert_eq!(controller.media("/c.png"), Some(&Media::Reading(read.clone())));
    assert!(controller.finish(&read, Outcome::Loaded("of s2")));
    assert!(!controller.finish(&late, Outcome::Failed));
    assert_eq!(controller.media("/c.png"), Some(&loaded("of s2")));
}

#[test]
fn a_conversation_closed_and_opened_again_takes_no_answer_from_before() {
    let mut controller = opened();
    let read = ask(&mut controller, sent("/a.png"));
    controller.finish(&read, Outcome::Loaded("a"));
    let late = ask(&mut controller, sent("/b.png"));

    assert_eq!(controller.close(), ["a"]);
    assert_eq!(
        controller.want(sent("/a.png")),
        None,
        "there is no conversation to read it of"
    );
    assert!(!controller.finish(&late, Outcome::Loaded("late")));

    assert!(controller.open(conversation("s1")).is_empty());
    assert_eq!(controller.media("/b.png"), None);
    let again = ask(&mut controller, sent("/b.png"));
    assert_ne!(again, late);
    assert!(!controller.finish(&late, Outcome::Loaded("late")));
    assert_eq!(controller.media("/b.png"), Some(&Media::Reading(again)));
}

#[test]
fn an_image_sent_again_is_read_again_and_the_answer_to_the_read_before_is_dropped() {
    let mut controller = opened();
    let first = ask(&mut controller, sent("/a.png"));
    assert_eq!(controller.sent_again("/a.png"), None, "no picture yet");
    let second = ask(&mut controller, sent("/a.png"));
    assert!(controller.finish(&second, Outcome::Loaded("new")));
    assert!(!controller.finish(&first, Outcome::Loaded("old")), "it comes last");
    assert_eq!(controller.media("/a.png"), Some(&loaded("new")));

    assert_eq!(controller.sent_again("/a.png"), Some("new"));
    assert_eq!(controller.media("/a.png"), None);
    assert_eq!(controller.sent_again("/never.png"), None);
}

#[test]
fn an_image_that_failed_is_read_again_only_once_connected_again() {
    let mut controller = opened();
    for (image, outcome) in [
        (sent("/failed.png"), Outcome::Failed),
        (sent("/loaded.png"), Outcome::Loaded("a")),
        (sent("/a.ico"), Outcome::Unsupported("image/x-icon".into())),
    ] {
        let read = ask(&mut controller, image);
        controller.finish(&read, outcome);
    }
    assert_eq!(controller.want(sent("/failed.png")), None, "not at each drawing");

    controller.connected_again();
    assert!(controller.want(sent("/failed.png")).is_some());
    assert_eq!(controller.want(sent("/loaded.png")), None);
    assert_eq!(controller.want(sent("/a.ico")), None);
}

#[test]
fn a_file_asked_for_over_the_lost_connection_is_asked_for_again_and_its_late_answer_dropped() {
    let mut controller = opened();
    let file = ask(&mut controller, replied("a.png"));
    let media = ask(&mut controller, sent("/tmp/b.png"));
    let web = ask(&mut controller, replied("https://example.com/c.png"));

    controller.connected_again();
    let again = ask(&mut controller, replied("a.png"));
    assert!(
        !controller.finish(&file, Outcome::Failed),
        "gasho-hub's error to the one lost"
    );
    assert_eq!(controller.media("/repo/a.png"), Some(&Media::Reading(again.clone())));
    assert!(controller.finish(&again, Outcome::Loaded("a")));

    // Those over HTTP do not go with the connection.
    assert_eq!(controller.want(sent("/tmp/b.png")), None);
    assert!(controller.finish(&media, Outcome::Loaded("b")));
    assert!(controller.finish(&web, Outcome::Loaded("c")));
}

#[test]
fn an_image_the_user_opens_is_read_again_if_it_failed() {
    let mut controller = opened();
    let first = controller.want_opened(sent("/a.png")).expect("not read yet");
    assert_eq!(controller.want_opened(sent("/a.png")), None, "it is being read");
    controller.finish(&first, Outcome::Failed);

    let second = controller.want_opened(sent("/a.png")).expect("it failed");
    assert!(!controller.finish(&first, Outcome::Loaded("late")));
    assert!(controller.finish(&second, Outcome::Loaded("a")));
    assert_eq!(controller.want_opened(sent("/a.png")), None, "it is there");
}

#[test]
fn a_read_is_finished_once() {
    let mut controller = opened();
    let read = ask(&mut controller, sent("/a.png"));
    assert!(controller.finish(&read, Outcome::Loaded("a")));
    assert!(!controller.finish(&read, Outcome::Failed));
    assert_eq!(controller.media("/a.png"), Some(&loaded("a")));
}

// 4rtofl/Gasho.GPUI#1107: Gasho Canary shows a session beside the open one, each conversation with its own images.
#[test]
fn an_answer_to_another_controller_is_not_taken_for_the_image_at_the_same_path() {
    let mut open = opened();
    let mut beside = Controller::default();
    assert!(beside.open(conversation("s2")).is_empty());
    let of_open = ask(&mut open, sent("/a.png"));
    let of_beside = ask(&mut beside, sent("/a.png"));

    assert!(!beside.finish(&of_open, Outcome::Loaded("of s1")));
    assert!(!open.finish(&of_beside, Outcome::Failed));
    assert_eq!(beside.media("/a.png"), Some(&Media::Reading(of_beside.clone())));
    assert!(beside.finish(&of_beside, Outcome::Loaded("of s2")));
    assert!(open.finish(&of_open, Outcome::Loaded("of s1")));
    assert_eq!(open.media("/a.png"), Some(&loaded("of s1")));
    assert_eq!(beside.media("/a.png"), Some(&loaded("of s2")));
}

#[test]
fn a_controller_made_anew_takes_no_answer_of_the_one_before() {
    let late = ask(&mut opened(), sent("/a.png"));
    let mut controller = opened();
    let read = ask(&mut controller, sent("/a.png"));
    assert_eq!(read.conversation(), late.conversation());

    assert!(!controller.finish(&late, Outcome::Loaded("late")));
    assert_eq!(controller.media("/a.png"), Some(&Media::Reading(read.clone())));
    assert!(controller.finish(&read, Outcome::Loaded("a")));
}
