// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「言語」 pressed in a window of 設定 › 言語, on an OS in Japanese.

use std::borrow::Cow;
use std::path::PathBuf;

use gasho_gpui::config;
use gasho_gpui::i18n::{ENGLISH, JAPANESE, TOKI_PONA, in_use, use_language_on_this_thread};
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

const IN_TOKI_PONA: [&str; 7] = [
    "lukin",
    "sitelen toki 14px",
    "Gasho (nanpa wan)",
    "suli pi sitelen toki",
    "ni li suli pi sitelen toki lon tenpo pali, li suli pi sitelen lon ilo sin. sitelen pi poki sitelen en nena li ante ala. nasin ni li lon ilo ni taso.",
    "o alasa e nasin toki",
    "tenpo la mi ken ala luka e nena pi kama insa. o alasa e tan. o pona e ona",
];

/// 「言語」 in a window of its own, in Japanese, and the file its settings are kept in.
fn open_language(app: &mut TestAppContext) -> (Entity<Root>, PathBuf, &mut VisualTestContext) {
    use_language_on_this_thread(&JAPANESE);
    let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
    let path = config_path();
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    show(&root, cx, Category::Language);
    (root, path, cx)
}

/// The tags of the languages there are to pick, after `os` for the OS's.
fn tags() -> impl Iterator<Item = &'static str> {
    std::iter::once("os").chain(LANGUAGES.iter().map(|language| language.tag))
}

/// Presses the control `selector`: a language's in view in the list, which has room for some of them.
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let row = tags().position(|tag| selector.strip_prefix("language-") == Some(tag));
    if let Some(row) = row {
        root.update(cx, |root, _| root.language.list.scroll_to_item(row));
        redraw(root, cx);
    }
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
        let rows = categories(
            live,
            root.chat_text_size,
            &root.notify,
            root.ctrl_enter_send,
            trial::language_summary_of(root),
        );
        let row = (rows.iter())
            .find(|row| row.id == Category::Display)
            .expect("「表示」 is listed");
        let TranscriptBlock::Text { text: request, .. } =
            &root.settings_page(cx).sample().transcript().entries[0].blocks[0]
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

// 4rtofl/Gasho.GPUI#1218 (1, 7): 「言語」 sits under 「表示」 and above 「通知」, with the language picked (or
// 「OS の設定に合わせる」) on its second line, inside its row on both wide and narrow windows.
#[gpui::test]
fn language_is_listed_under_display_with_its_current_setting(app: &mut TestAppContext) {
    let (root, _, cx) = open_language(app);
    let check_order_and_value = |cx: &mut VisualTestContext, names: [&str; 3], value: &str, min_h: f32, max_x: f32| {
        let [display, lang, notify] = names.map(|name| at(cx, &format!("settings-category:{name}")));
        assert!(
            display.bottom() < lang.top() && lang.bottom() < notify.top(),
            "{names:?}: {display:?} < {lang:?} < {notify:?}"
        );
        assert!(lang.size.height >= px(min_h), "{lang:?}");
        assert!(lang.right() <= px(max_x), "{lang:?}");
        let second = at(cx, &format!("settings-category-value:{value}"));
        assert!(
            second.left() >= lang.left()
                && second.right() <= lang.right()
                && second.top() >= lang.top()
                && second.bottom() <= lang.bottom(),
            "{value}: {second:?} in {lang:?}"
        );
    };

    check_order_and_value(cx, ["表示", "言語", "通知"], "OS の設定に合わせる", 44., 1280.);

    press(&root, cx, "language-en");
    press(&root, cx, "language-use");
    check_order_and_value(cx, ["Display", "Language", "Notifications"], "English", 44., 1280.);

    // Narrow: the categories list fills the window, and 「言語」 keeps its order and second line without overflowing.
    cx.simulate_resize(size(px(480.), px(900.)));
    root.update(cx, |root, cx| root.settings_list(cx));
    redraw(&root, cx);
    check_order_and_value(cx, ["Display", "Language", "Notifications"], "English", 52., 480.);

    // Back to a wide window and back to following the OS.
    cx.simulate_resize(size(px(1280.), px(4000.)));
    show(&root, cx, Category::Language);
    press(&root, cx, "language-os");
    press(&root, cx, "language-use");
    check_order_and_value(cx, ["表示", "言語", "通知"], "OS の設定に合わせる", 44., 1280.);
}

// 4rtofl/Gasho.GPUI#1218 (2, 3): 「表示」 shows only theme, island and text size, and 「言語」 holds the language
// picker and activates its search field.
#[gpui::test]
fn display_shows_theme_island_and_text_size_without_language(app: &mut TestAppContext) {
    let (root, _, cx) = open_language(app);
    show(&root, cx, Category::Display);
    assert!(drawn(cx, "settings-card-theme"));
    assert!(drawn(cx, "settings-card-island-header"));
    assert!(drawn(cx, &format!("settings-card-{}", Section::Text as usize)));
    assert!(!drawn(cx, "settings-card-language"));
    assert!(!drawn(cx, "language-list"));
    assert!(root.read_with(cx, |root, cx| field(root, cx).is_none()));

    show(&root, cx, Category::Language);
    assert!(drawn(cx, "settings-card-language"));
    assert!(drawn(cx, "language-list"));
    assert!(drawn(cx, "language-looked"));
    assert!(drawn(cx, "language-use"));
    assert!(!drawn(cx, "settings-card-theme"));
    assert!(root.read_with(cx, |root, cx| field(root, cx).is_some()));
}

#[gpui::test]
fn the_display_settings_are_in_the_language_picked_once_the_button_is_pressed(app: &mut TestAppContext) {
    let (root, _, cx) = open_language(app);
    assert_eq!(said(&root, cx), IN_JAPANESE);
    let action = format!("settings-action-{}", Section::Text as usize);
    let width = |cx: &mut VisualTestContext| at(cx, &action).size.width;
    show(&root, cx, Category::Display);
    let japanese = width(cx);
    show(&root, cx, Category::Language);

    press(&root, cx, "language-en");
    press(&root, cx, "language-use");
    assert_eq!(said(&root, cx), IN_ENGLISH);
    assert!(drawn(cx, "settings-category:Display"));
    show(&root, cx, Category::Display);
    assert_ne!(width(cx), japanese, "drawn anew, 「（標準）」 as (default)");

    show(&root, cx, Category::Language);
    press(&root, cx, "language-ja");
    press(&root, cx, "language-use");
    assert_eq!(said(&root, cx), IN_JAPANESE);
    show(&root, cx, Category::Display);
    assert_eq!(width(cx), japanese);
}

// 4rtofl/Gasho.Epic#1311
#[gpui::test]
fn the_display_settings_are_in_toki_pona_once_it_is_picked(app: &mut TestAppContext) {
    let (root, path, cx) = open_language(app);
    press(&root, cx, "language-tok");
    press(&root, cx, "language-use");
    assert_eq!(in_use(), &TOKI_PONA);
    assert_eq!(said(&root, cx), IN_TOKI_PONA);
    let saved = config::load(&path).unwrap();
    assert_eq!(language_at_start(saved.as_ref(), Some("ja-JP")), &TOKI_PONA);
}

// 4rtofl/Gasho.Epic#1310.
#[gpui::test]
fn the_window_is_turned_as_a_language_read_from_the_right_is_picked_and_back(app: &mut TestAppContext) {
    let (root, _, cx) = open_language(app);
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
    let (root, path, cx) = open_language(app);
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
    let (root, _, cx) = open_language(app);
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
    let (root, path, cx) = open_language(app);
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

/// Those of [`tags`] in the list, from the top.
fn listed(cx: &mut VisualTestContext) -> Vec<&'static str> {
    let mut rows: Vec<_> = tags()
        .filter_map(|tag| Some((cx.debug_bounds(format!("language-{tag}").leak())?.top(), tag)))
        .collect();
    rows.sort_by(|(a, _), (b, _)| a.partial_cmp(b).expect("a place on the screen"));
    rows.into_iter().map(|(_, tag)| tag).collect()
}

#[gpui::test]
fn the_thirty_languages_are_listed_in_the_order_of_their_names(app: &mut TestAppContext) {
    let (_, _, cx) = open_language(app);
    assert_eq!(
        listed(cx),
        [
            "os", "id", "ms", "cs", "da", "de", "en", "es", "fr", "it", "hu", "nl", "nb", "pl", "pt-BR", "pt-PT", "ro",
            "fi", "sv", "vi", "tok", "tr", "el", "ru", "uk", "he", "ar", "hi", "bn", "th", "ko", "ja", "zh-Hans",
            "zh-Hant",
        ]
    );
}

#[gpui::test]
fn a_language_is_found_by_its_name_in_itself_in_japanese_and_in_english(app: &mut TestAppContext) {
    let (root, _, cx) = open_language(app);
    let search = |cx: &mut VisualTestContext, query: &str| {
        root.update(cx, |root, cx| {
            (root.language.search).update(cx, |input, cx| input.set_text(query, cx));
        });
        redraw(&root, cx);
        listed(cx)
    };
    for used in [&JAPANESE, &ENGLISH] {
        use_language_on_this_thread(used);
        for (query, found) in [
            ("英語", vec!["en"]),
            ("ドイツ", vec!["de"]),
            ("ｇｅｒｍａｎ", vec!["de"]),
            ("ポルトガル語", vec!["pt-BR", "pt-PT"]),
            ("Chinese", vec!["zh-Hans", "zh-Hant"]),
            ("tlhIngan Hol", vec![]),
        ] {
            assert_eq!(search(cx, query), found, "{query} in {used:?}");
            assert_eq!(drawn(cx, "language-none-found"), found.is_empty(), "{query}");
        }
        assert_eq!(search(cx, "").len(), LANGUAGES.len() + 1);
    }
    for language in LANGUAGES {
        for name in [
            Cow::from(language.name),
            language.name_in(&JAPANESE),
            language.name_in(&ENGLISH),
        ] {
            assert!(search(cx, &name).contains(&language.tag), "{name}");
        }
    }
}

#[gpui::test]
fn the_languages_are_looked_at_and_picked_by_the_keys(app: &mut TestAppContext) {
    let (root, _, cx) = open_language(app);
    assert!(root.read_with(cx, |root, cx| field(root, cx).is_some()));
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
    let [first, second, .., last] = LANGUAGES;
    // One control, as radios are, the arrows going round.
    assert_eq!(key(cx, "tab"), None);
    assert_eq!(focused_stop(&root, cx).as_deref(), Some("language-list"));
    assert_eq!(key(cx, "down"), Some(first));
    assert_eq!(key(cx, "down"), Some(second));
    assert_eq!(key(cx, "up"), Some(first));
    assert_eq!(key(cx, "up"), None);
    assert_eq!(key(cx, "up"), Some(last));
    assert_eq!(key(cx, "down"), None);
    assert_eq!(key(cx, "end"), Some(last));
    // The last is in view.
    let (list, row) = (at(cx, "language-list"), at(cx, &format!("language-{}", last.tag)));
    assert!(list.top() <= row.top() && row.bottom() <= list.bottom());
    assert_eq!(key(cx, "home"), None);
    assert_eq!(key(cx, "down"), Some(first));
    assert_eq!(in_use(), &JAPANESE);
    key(cx, "tab");
    assert_eq!(focused_stop(&root, cx).as_deref(), Some("language-use"));
    assert!(
        at(cx, "language-use").bottom() <= at(cx, "settings-modal").bottom(),
        "brought into view"
    );
    key(cx, "enter");
    assert_eq!(in_use(), first);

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
    let (root, path, cx) = open_language(app);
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
    let (root, _, cx) = open_language(app);
    let (list, sample) = (at(cx, "language-list"), at(cx, "language-looked"));
    assert_eq!(list.size.width, px(LIST));
    assert!(list.right() < sample.left());
    assert!(sample.right() <= at(cx, "settings-modal").right());
    cx.simulate_resize(size(px(480.), px(4000.)));
    redraw(&root, cx);
    let (list, sample) = (at(cx, "language-list"), at(cx, "language-looked"));
    assert!(list.bottom() < sample.top());
    assert_eq!(list.size.width, sample.size.width);
    assert!(sample.right() <= px(480.));
}
