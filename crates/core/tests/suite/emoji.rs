// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::emoji::{Query, complete, matches, query};

fn names(typed: &str) -> Vec<&'static str> {
    matches(typed).iter().map(|m| m.name).collect()
}

fn typed(from: usize, name: &str) -> Option<Query> {
    Some(Query {
        from,
        name: name.into(),
    })
}

#[test]
fn the_query_is_a_colon_at_the_start_or_after_a_space_and_two_characters_of_a_name() {
    assert_eq!(query(":sm"), typed(0, "sm"));
    assert_eq!(query("見て :tada"), typed("見て ".len(), "tada"));
    assert_eq!(query("line\n:+1"), typed(5, "+1"));
    assert_eq!(
        query("見て\u{3000}:Heart_Eyes"),
        typed("見て\u{3000}".len(), "Heart_Eyes")
    );
    assert_eq!(query("!echo :thumbs-up"), typed("!echo ".len(), "thumbs-up"));
    // Too short, or not a name being typed.
    assert_eq!(query(":s"), None);
    assert_eq!(query(":"), None);
    assert_eq!(query(":smile "), None);
    assert_eq!(query(":smile:"), None);
    // A time, a URL, and a ":" after another word or another ":" are not names.
    assert_eq!(query("12:30"), None);
    assert_eq!(query("https://example"), None);
    assert_eq!(query("見て:tada"), None);
    assert_eq!(query("::tada"), None);
    assert_eq!(query(""), None);
}

#[test]
fn names_that_start_with_it_come_before_parts_that_do_shorter_first() {
    let heart = names("heart");
    assert_eq!(
        heart[..6],
        [
            "heart",
            "hearts",
            "heartbeat",
            "heart_eyes",
            "heartpulse",
            "heart_hands"
        ]
    );
    assert!(heart.contains(&"blue_heart"));
    assert_eq!(
        names("eyes"),
        [
            "eyes",
            "roll_eyes",
            "heart_eyes",
            "heart_eyes_cat",
            "kissing_closed_eyes",
            "kissing_smiling_eyes",
            "face_with_spiral_eyes",
            "stuck_out_tongue_closed_eyes",
            "face_with_open_eyes_and_hand_over_mouth",
        ]
    );
    let eyes = matches("eyes");
    assert_eq!((eyes[0].emoji, eyes[0].at), ("👀", 0));
    assert_eq!((eyes[2].emoji, eyes[2].at), ("😍", "heart_".len()));
}

#[test]
fn each_emoji_comes_once_by_the_first_of_its_names_that_fits() {
    let found = matches("+1");
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].emoji, found[0].name), ("👍", "+1"));
    assert_eq!(names("thumbsup"), ["thumbsup"]);
}

#[test]
fn case_is_ignored_and_the_rows_are_fifty_at_most() {
    assert_eq!(matches("TADA")[0].emoji, "🎉");
    assert_eq!(names("sm")[..3], ["smile", "smirk", "smiley"]);
    assert_eq!(matches("fa").len(), 50);
    assert!(matches("zzzzz").is_empty());
}

#[test]
fn the_emoji_takes_the_place_of_the_colon_and_the_name_before_the_cursor() {
    assert_eq!(complete(":tad", 4, "🎉"), Some(("🎉".into(), "🎉".len())));
    assert_eq!(
        complete("見て :tad と送る", "見て :tad".len(), "🎉"),
        Some(("見て 🎉 と送る".into(), "見て 🎉".len()))
    );
    assert_eq!(complete("12:30", 5, "🎉"), None);
}
