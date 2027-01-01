// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「ヘッダーを Dynamic Island にする」 pressed in a window of 設定 › 表示 (4rtofl/Gasho.GPUI#1071).

use std::path::PathBuf;

use gasho_gpui::config;
use gasho_gpui::i18n::{ENGLISH, JAPANESE, use_language_on_this_thread};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use serde_json::json;

use super::super::super::Screen;
use super::super::nav::{categories, search};
use super::super::screen_tests::{at, config_path, machine, redraw, screen, scroll_to, show};
use super::super::{Category, Section};
use super::*;

/// 「表示」 in a window of its own, and the file its settings are kept in.
fn display(app: &mut TestAppContext) -> (Entity<Root>, PathBuf, &mut VisualTestContext) {
    let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
    let path = config_path();
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    show(&root, cx, Category::Display);
    (root, path, cx)
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext) {
    scroll_to(root, cx, KEY);
    let switch = at(cx, KEY).center();
    cx.simulate_click(switch, Modifiers::none());
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#1071 (2): off at first, it is kept on this device as it is switched, and read as the app opens.
#[gpui::test]
fn the_switch_is_off_at_first_and_kept_as_it_is_switched(app: &mut TestAppContext) {
    let (root, path, cx) = display(app);
    let kept = || {
        let saved = config::load(&path).unwrap();
        (saved.as_ref().is_some_and(|c| c.island_header), chosen(saved.as_ref()))
    };
    let on = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.island.on);
    assert!(!on(cx));
    assert!(!chosen(None), "nothing kept yet");
    press(&root, cx);
    assert!(on(cx));
    assert_eq!(kept(), (true, true));
    press(&root, cx);
    assert!(!on(cx));
    assert_eq!(kept(), (false, false));
}

/// It is between the theme and the language's cards and the size of the text, and is found by its name.
#[gpui::test]
fn the_card_is_over_the_size_of_the_text_and_found_by_its_name(app: &mut TestAppContext) {
    let (root, _, cx) = display(app);
    let card = at(cx, "settings-card-island-header");
    let text = format!("settings-card-{}", Section::Text as usize);
    assert!(card.bottom() <= at(cx, text.leak()).top());
    assert!(at(cx, "settings-card-theme").bottom() <= card.top());
    let rows = root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        categories(
            live,
            root.chat_text_size,
            &root.notify,
            root.ctrl_enter_send,
            super::super::super::trial::language_summary_of(root),
        )
    });
    for word in ["ヘッダー", "Dynamic Island"] {
        let found = search(&rows, word);
        assert!(found.iter().any(|row| row.id == Category::Display), "{word}");
    }
}

/// 4rtofl/Gasho.GPUI#1071 (10).
#[test]
fn what_is_said_of_it_ends_with_where_it_is_kept() {
    for (language, kept) in [
        (&JAPANESE, "この端末だけの設定です。"),
        (&ENGLISH, "This setting is for this device only."),
    ] {
        use_language_on_this_thread(language);
        let says = i18n::text("settings-island-header-description");
        assert!(says.ends_with(kept), "{says}");
        assert_eq!(says.matches(kept).count(), 1, "{says}");
    }
    use_language_on_this_thread(&JAPANESE);
}

#[gpui::test]
fn a_switch_that_could_not_be_kept_shows_and_says_why(app: &mut TestAppContext) {
    let (root, path, cx) = display(app);
    root.update(cx, |root, _| {
        root.path = Err("設定ファイルの場所が分かりません。".into())
    });
    press(&root, cx);
    root.read_with(cx, |root, _| {
        assert!(root.island.on);
        assert_eq!(
            root.island.error.as_deref(),
            Some("ヘッダーの設定を保存できませんでした。設定ファイルの場所が分かりません。")
        );
    });
    assert!(cx.debug_bounds("settings-notes").is_some());
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    press(&root, cx);
    assert!(root.read_with(cx, |root, _| root.island.error.is_none()));
}
