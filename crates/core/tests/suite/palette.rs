// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::palette::{PaletteItem, fold, matches, shown, step};

fn item(group: &str, label: &str, description: &str) -> PaletteItem {
    PaletteItem {
        group: group.into(),
        label: label.into(),
        description: description.into(),
    }
}

fn items() -> Vec<PaletteItem> {
    vec![
        item("ページ", "ホーム", ""),
        item(
            "worktree",
            "feat/31-web-parity",
            "Gasho.GPUI · /home/me/Projects/Gasho.GPUI",
        ),
        item("操作", "新しいセッション…", ""),
        item("worktree", "main", "Gasho.Epic"),
        item("セッション", "ビルド実行中セッション", "Gasho.Epic · main"),
        item("操作", "ログアウト", ""),
    ]
}

fn labels(query: &str) -> Vec<String> {
    let items = items();
    shown(&items, query)
        .into_iter()
        .map(|i| items[i].label.clone())
        .collect()
}

#[test]
fn an_empty_query_shows_everything_with_the_rows_of_a_group_together() {
    assert_eq!(
        labels(""),
        [
            "ホーム",
            "feat/31-web-parity",
            "main",
            "新しいセッション…",
            "ログアウト",
            "ビルド実行中セッション"
        ]
    );
    assert_eq!(labels("   ").len(), 6);
}

#[test]
fn case_does_not_matter_and_spaces_around_are_ignored() {
    assert_eq!(labels("  GASHO.gpui  "), ["feat/31-web-parity"]);
    assert_eq!(labels("Main"), ["main", "ビルド実行中セッション"]);
}

#[test]
fn every_word_must_match_somewhere_in_the_label_the_line_under_it_or_the_group() {
    assert_eq!(labels("epic main"), ["main", "ビルド実行中セッション"]);
    assert_eq!(labels("epic セッション"), ["ビルド実行中セッション"]);
    assert_eq!(labels("worktree epic"), ["main"]);
    assert!(labels("epic parity").is_empty());
}

#[test]
fn japanese_and_paths_are_found() {
    assert_eq!(labels("ホーム"), ["ホーム"]);
    assert_eq!(labels("/home/me/projects"), ["feat/31-web-parity"]);
    assert_eq!(labels("ログ"), ["ログアウト"]);
}

#[test]
fn full_width_letters_and_spaces_typed_with_an_input_method_match() {
    assert_eq!(fold("ＧＡＳＨＯ\u{3000}Ｅｐｉｃ"), "gasho epic");
    assert_eq!(labels("ｅｐｉｃ\u{3000}ｍａｉｎ"), ["main", "ビルド実行中セッション"]);
}

#[test]
fn nothing_matching_shows_nothing() {
    assert!(labels("存在しない").is_empty());
    assert!(!matches(&item("g", "a", "b"), "c"));
}

#[test]
fn the_highlight_goes_round_at_the_ends() {
    assert_eq!(step(0, 3, 1), 1);
    assert_eq!(step(2, 3, 1), 0);
    assert_eq!(step(0, 3, -1), 2);
    assert_eq!(step(0, 0, 1), 0);
}

#[test]
fn the_first_matching_row_determines_the_order_of_the_groups_for_each_search() {
    let items = [
        item("a", "skip", ""),
        item("b", "pick", ""),
        item("a", "pick", ""),
        item("b", "pick", ""),
    ];
    let index = gasho_gpui_core::palette::PaletteIndex::new(&items);
    assert_eq!(index.shown(""), [0, 2, 1, 3]);
    assert_eq!(index.shown("ＰｉＣｋ"), [1, 3, 2]);
    assert_eq!(index.shown("skip"), [0]);
}

// gasho-web's `fold` (`normalize("NFKC")`).
#[test]
fn half_width_kana_circled_digits_and_marks_apart_match_the_letters_they_stand_for() {
    assert_eq!(fold("ｶﾞｲﾄﾞ"), "ガイド");
    let found = |label: &str, query: &str| matches(&item("操作", label, ""), query);
    assert!(found("プラグインのガイド", "ｶﾞ"));
    assert!(found("①設定を開く", "1"));
    // As macOS writes the names of files: カ and its mark apart.
    let apart = "\u{30ab}\u{3099}";
    assert!(found(&format!("{apart}イド.md"), "ガイド"));
    assert!(found("ガイド.md", apart));
    assert!(!found("カイド", "ガイド"));
}
