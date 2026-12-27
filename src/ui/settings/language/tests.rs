// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「言語」 pressed in a window of 設定 › 表示, on an OS in Japanese.

use std::path::PathBuf;

use gasho_gpui::config;
use gasho_gpui::i18n::{ARABIC, ENGLISH, HEBREW, JAPANESE, in_use, use_language_on_this_thread};
use gasho_gpui::state::TranscriptBlock;
use gpui::{Entity, Focusable, LayoutDirection, Modifiers, SharedString, TestAppContext, VisualTestContext, size};
use serde_json::json;

use super::super::super::theme::builtin::BuiltinTheme;
use super::super::super::{Screen, language_at_start};
use super::super::nav::categories;
use super::super::screen_tests::{at, config_path, focused_stop, machine, redraw, screen, scroll_to, show};
use super::super::{Category, Section};
use super::*;

const IN_JAPANESE: [&str; 7] = [
    "表示",
    "会話の文字 14px",
    "Gasho（標準）",
    "会話の文字の大きさ",
    "セッション画面の会話と、プラグインの画面で読む文字の大きさです。入力欄やボタンの文字は変わりません。この端末だけの設定です。",
    "言語を探す",
    "ログインのボタンが押せないことがある。原因を調べて直して",
];
const IN_ENGLISH: [&str; 7] = [
    "Display",
    "Conversation text 14px",
    "Gasho (default)",
    "Conversation text size",
    "The text of the conversation on the session screen, and the text you read on plugin screens. The message box and buttons stay the same. This setting is for this device only.",
    "Search languages",
    "The login button sometimes can’t be pressed. Find out why and fix it",
];

/// 「表示」 in a window of its own, in Japanese, and the file its settings are kept in.
fn display(app: &mut TestAppContext) -> (Entity<Root>, PathBuf, &mut VisualTestContext) {
    use_language_on_this_thread(&JAPANESE);
    let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
    let path = config_path();
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    show(&root, cx, Category::Display);
    (root, path, cx)
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    scroll_to(root, cx, selector);
    let control = at(cx, selector);
    cx.simulate_click(control.center(), Modifiers::none());
    redraw(root, cx);
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> bool {
    cx.debug_bounds(selector.to_owned().leak()).is_some()
}

/// What 「表示」 says: in the list of the settings, of a theme, over its card of the text's size and in the 「i」 there, in
/// the field of the languages, and first in the sample of a conversation.
fn said(root: &Entity<Root>, cx: &mut VisualTestContext) -> [String; 7] {
    root.read_with(cx, |root, cx| {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let rows = categories(live, root.chat_text_size, &root.notify, root.ctrl_enter_send);
        let row = (rows.iter())
            .find(|row| row.id == Category::Display)
            .expect("「表示」 is listed");
        let TranscriptBlock::Text { text: request } = &root.settings_page(cx).sample().transcript.entries[0].blocks[0]
        else {
            panic!("the sample begins with what a person asks");
        };
        [
            row.name.to_string(),
            row.value.clone(),
            BuiltinTheme::Gasho.name().to_string(),
            Section::Text.heading().1.to_string(),
            Section::Text.says().unwrap_or_default().to_string(),
            root.language.search.read(cx).placeholder().to_string(),
            request.clone(),
        ]
    })
}

#[gpui::test]
fn the_display_settings_are_in_the_language_picked_once_the_button_is_pressed(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    assert_eq!(said(&root, cx), IN_JAPANESE);
    let action = format!("settings-action-{}", Section::Text as usize);
    let width = |cx: &mut VisualTestContext| at(cx, &action).size.width;
    let japanese = width(cx);

    press(&root, cx, "language-en");
    press(&root, cx, "language-use");
    assert_eq!(said(&root, cx), IN_ENGLISH);
    assert_ne!(width(cx), japanese, "drawn anew, 「（標準）」 as (default)");

    press(&root, cx, "language-ja");
    press(&root, cx, "language-use");
    assert_eq!(said(&root, cx), IN_JAPANESE);
    assert_eq!(width(cx), japanese);
}

// 4rtofl/Gasho.Epic#1310.
#[gpui::test]
fn the_window_is_turned_as_a_language_read_from_the_right_is_picked_and_back(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    let turned = |cx: &mut VisualTestContext| {
        let (list, looked) = (at(cx, "language-list"), at(cx, "language-looked"));
        let turned = cx.update(|window, _| window.layout_direction()) == LayoutDirection::RightToLeft;
        assert_eq!(looked.right() < list.left(), turned, "{looked:?} {list:?}");
        turned
    };
    assert!(!turned(cx));
    for (picked, from_right) in [("ar", true), ("he", true), ("en", false), ("ar", true), ("ja", false)] {
        press(&root, cx, &format!("language-{picked}"));
        press(&root, cx, "language-use");
        assert_eq!(turned(cx), from_right, "{picked}");
    }
}

#[gpui::test]
fn a_language_looked_at_changes_the_sample_alone(app: &mut TestAppContext) {
    let (root, path, cx) = display(app);
    assert!(drawn(cx, "language-sample-ja"), "the OS's, which is followed");
    press(&root, cx, "language-en");
    assert!(drawn(cx, "language-sample-en") && !drawn(cx, "language-sample-ja"));
    assert_eq!(said(&root, cx), IN_JAPANESE);
    assert_eq!(in_use(), &JAPANESE);
    assert_eq!(config::load(&path).unwrap().unwrap().language, None);
    // The mark stays by the one set.
    assert!(drawn(cx, "language-os-set") && !drawn(cx, "language-en-set"));
}

// 4rtofl/Gasho.Epic#1310: before it is picked too.
#[gpui::test]
fn the_sample_starts_from_the_side_its_language_is_read_from(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    let sides = [("ar", true), ("ja", false), ("he", true), ("en", false)];
    for screens in ["ja", "ar"] {
        press(&root, cx, &format!("language-{screens}"));
        press(&root, cx, "language-use");
        for (looked, from_right) in sides {
            press(&root, cx, &format!("language-{looked}"));
            let sample = at(cx, &format!("language-sample-{looked}"));
            let on_right = |at: gpui::Bounds<gpui::Pixels>| at.center().x > sample.center().x;
            let (sidebar, send) = (at(cx, "language-sample-sidebar"), at(cx, "language-sample-send"));
            assert_eq!(
                (on_right(sidebar), on_right(send)),
                (from_right, !from_right),
                "{looked}, on screens in {screens}"
            );
        }
    }
}

#[gpui::test]
fn the_next_run_opens_in_the_language_picked(app: &mut TestAppContext) {
    let (root, path, cx) = display(app);
    press(&root, cx, "language-en");
    press(&root, cx, "language-use");
    assert!(drawn(cx, "language-en-set") && !drawn(cx, "language-os-set"));
    let saved = config::load(&path).unwrap();
    assert_eq!(saved.as_ref().and_then(|c| c.language.as_deref()), Some("en"));
    assert_eq!(language_at_start(saved.as_ref(), Some("ja-JP")), &ENGLISH);
    let next = root.update(cx, |_, cx| Picker::new(saved.as_ref(), Some("ja-JP".into()), cx));
    assert_eq!((next.picked, next.looked), (Some(&ENGLISH), Some(&ENGLISH)));

    // The OS's is followed again.
    press(&root, cx, "language-os");
    press(&root, cx, "language-use");
    assert_eq!(in_use(), &JAPANESE);
    assert_eq!(config::load(&path).unwrap().unwrap().language, None);
}

#[gpui::test]
fn a_language_is_found_by_its_name_in_itself_in_japanese_and_in_english(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    let search = |cx: &mut VisualTestContext, query: &str| {
        root.update(cx, |root, cx| {
            (root.language.search).update(cx, |input, cx| input.set_text(query, cx));
        });
        redraw(&root, cx);
        ["os", "en", "ja"].map(|row| drawn(cx, &format!("language-{row}")))
    };
    for language in [&JAPANESE, &ENGLISH] {
        use_language_on_this_thread(language);
        for (query, found) in [
            ("English", [false, true, false]),
            ("英語", [false, true, false]),
            ("日本語", [false, false, true]),
            ("Japanese", [false, false, true]),
            ("ｊａｐａｎ", [false, false, true]),
            ("tlhIngan Hol", [false, false, false]),
            ("", [true, true, true]),
        ] {
            assert_eq!(search(cx, query), found, "{query} in {language:?}");
            assert_eq!(drawn(cx, "language-none-found"), found == [false; 3], "{query}");
        }
    }
}

#[gpui::test]
fn the_languages_are_looked_at_and_picked_by_the_keys(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    let in_search = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| root.read(cx).language.search.focus_handle(cx).is_focused(window))
    };
    cx.update(|window, cx| {
        let search = root.read(cx).language.search.focus_handle(cx);
        window.focus(&search, cx);
    });
    redraw(&root, cx);
    assert!(in_search(cx), "the field keeps the keys");
    let key = |cx: &mut VisualTestContext, key: &str| {
        cx.simulate_keystrokes(key);
        redraw(&root, cx);
        root.read_with(cx, |root, _| root.language.looked)
    };
    // One control, as radios are, the arrows going round.
    assert_eq!(key(cx, "tab"), None);
    assert_eq!(focused_stop(&root, cx).as_deref(), Some("language-list"));
    for language in [&ENGLISH, &HEBREW, &ARABIC, &JAPANESE] {
        assert_eq!(key(cx, "down"), Some(language));
    }
    assert_eq!(key(cx, "down"), None);
    assert_eq!(key(cx, "up"), Some(&JAPANESE));
    assert_eq!(key(cx, "home"), None);
    assert_eq!(key(cx, "end"), Some(&JAPANESE));
    assert_eq!(key(cx, "up"), Some(&ARABIC));
    assert_eq!(key(cx, "home"), None);
    assert_eq!(key(cx, "down"), Some(&ENGLISH));
    assert_eq!(in_use(), &JAPANESE);
    key(cx, "tab");
    assert_eq!(focused_stop(&root, cx).as_deref(), Some("language-use"));
    assert!(
        at(cx, "language-use").bottom() <= at(cx, "settings-modal").bottom(),
        "brought into view"
    );
    key(cx, "enter");
    assert_eq!(in_use(), &ENGLISH);

    // Enter in the field looks at the first found; Esc empties it, then leaves it.
    cx.update(|window, cx| {
        let search = root.read(cx).language.search.clone();
        search.update(cx, |input, cx| input.set_text("Japanese", cx));
        window.focus(&search.focus_handle(cx), cx);
    });
    redraw(&root, cx);
    assert_eq!(key(cx, "enter"), Some(&JAPANESE));
    key(cx, "escape");
    assert_eq!(
        root.read_with(cx, |root, cx| root.language.search.read(cx).text().to_owned()),
        ""
    );
    assert!(in_search(cx));
    key(cx, "escape");
    assert!(!in_search(cx));
}

#[gpui::test]
fn the_card_tells_why_the_language_could_not_be_kept(app: &mut TestAppContext) {
    let (root, path, cx) = display(app);
    let error = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.language.error.clone());
    root.update(cx, |root, _| root.path = Err("no home directory".into()));
    press(&root, cx, "language-en");
    press(&root, cx, "language-use");
    assert_eq!(
        error(cx).as_ref().map(SharedString::as_str),
        Some("Couldn’t save the language. no home directory")
    );
    assert!(drawn(cx, "settings-notes"));
    // Used all the same, for this run.
    assert_eq!(in_use(), &ENGLISH);
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    press(&root, cx, "language-ja");
    press(&root, cx, "language-use");
    assert_eq!(error(cx), None);
}

#[gpui::test]
fn the_sample_is_beside_the_languages_and_under_them_on_a_narrow_window(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    let (list, sample) = (at(cx, "language-list"), at(cx, "language-looked"));
    assert_eq!(list.size.width, px(LIST));
    assert!(list.right() < sample.left());
    cx.simulate_resize(size(px(480.), px(4000.)));
    redraw(&root, cx);
    let (list, sample) = (at(cx, "language-list"), at(cx, "language-looked"));
    assert!(list.bottom() < sample.top());
    assert_eq!(list.size.width, sample.size.width);
}
