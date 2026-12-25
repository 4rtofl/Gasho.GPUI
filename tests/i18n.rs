// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::i18n::{
    ENGLISH, JAPANESE, Language, TOKI_PONA, around, dates, dotted, listed, plain, resolve, use_language_on_this_thread,
};

/// A language with only one text of its own.
static ONE_TEXT: Language = Language::new("tlh", "tlhIngan Hol", &["settings-display = HaSta\n"]);

const BOTH: [&Language; 2] = [&ENGLISH, &JAPANESE];

#[test]
fn a_text_with_no_translation_is_in_english() {
    assert_eq!(ONE_TEXT.text("settings-display"), "HaSta");
    assert_eq!(ONE_TEXT.text("settings-text-size"), "Conversation text size");
    assert_eq!(
        ONE_TEXT.text_with("settings-display-value", [("size", 14.into())]),
        "Conversation text 14px"
    );
}

#[test]
fn a_text_takes_the_form_its_number_has_in_the_language() {
    let tools =
        |language: &'static Language, count: usize| language.text_with("conversation-tools", [("count", plain(count))]);
    assert_eq!(tools(&ENGLISH, 1), "1 tool call");
    assert_eq!(tools(&ENGLISH, 2), "2 tool calls");
    assert_eq!(tools(&JAPANESE, 1), "ツール 1 回");
    assert_eq!(tools(&JAPANESE, 1234), "ツール 1234 回");
}

#[test]
fn the_language_picked_is_used_whatever_the_os_s_is() {
    for os in [Some("en-US"), Some("ja-JP"), Some("fr-FR"), None] {
        assert_eq!(resolve(&BOTH, Some("ja"), os).tag, "ja", "{os:?}");
        assert_eq!(resolve(&BOTH, Some("en"), os).tag, "en", "{os:?}");
    }
}

#[test]
fn until_one_is_picked_the_os_s_language_is_used() {
    for (os, tag) in [
        ("ja-JP", "ja"),
        ("ja", "ja"),
        ("JA-jp", "ja"),
        ("en-US", "en"),
        ("en-GB", "en"),
    ] {
        assert_eq!(resolve(&BOTH, None, Some(os)).tag, tag, "{os}");
    }
    // One this app does not have, such as a newer one's, is as none picked.
    assert_eq!(resolve(&BOTH, Some("tlh"), Some("ja-JP")).tag, "ja");
}

#[test]
fn english_is_used_where_the_os_s_language_is_not_among_them() {
    for os in [Some("fr-FR"), Some("C"), Some("jam"), Some(""), None] {
        assert_eq!(resolve(&BOTH, None, os).tag, "en", "{os:?}");
    }
}

// 4rtofl/Gasho.Epic#1286 moved these from the screens to locales/ja.
#[test]
fn the_display_settings_say_in_japanese_what_they_said() {
    for (id, said) in [
        ("settings-display", "表示"),
        ("settings-theme", "テーマ"),
        (
            "settings-theme-description",
            "画面全体の配色です。選ぶまでは、有効にしているテーマのプラグインの配色になります。この端末だけの設定です。",
        ),
        ("settings-theme-gasho", "Gasho（標準）"),
        ("settings-text-size", "会話の文字の大きさ"),
        (
            "settings-text-size-description",
            "セッション画面の会話の文字です。入力欄の文字は変わりません。この端末だけの設定です。",
        ),
        ("settings-text-size-standard", "（標準）"),
        ("settings-text-size-reset", "標準に戻す"),
        ("settings-text-size-smaller", "小さくする"),
        ("settings-text-size-larger", "大きくする"),
        ("settings-text-size-sample", "見本"),
        ("settings-file-missing", "設定ファイルが見つかりません。"),
        (
            "settings-sample-request",
            "ログインのボタンが押せないことがある。原因を調べて直して",
        ),
        (
            "settings-sample-cause",
            "原因は、ボタンを押せなくする条件でした。メールアドレスの前後に**空白**が入っていると、形式が正しくないと判定されていました。",
        ),
        (
            "settings-sample-trimmed",
            "前後の空白を除いてから判定するように直しました",
        ),
        ("settings-sample-tested", "`LoginForm` のテストを1件足しました"),
        ("conversation-tool-input", "入力"),
        ("conversation-copy", "コピー"),
        ("conversation-copied", "コピーしました"),
    ] {
        assert_eq!(JAPANESE.text(id), said, "{id}");
    }
    for (id, args, said) in [
        ("settings-display-value", ("size", 14.into()), "会話の文字 14px"),
        ("conversation-tools", ("count", plain(1234)), "ツール 1234 回"),
        ("conversation-tool-result", ("count", 1234.into()), "結果（1,234 文字）"),
        ("conversation-tool-error", ("count", 0.into()), "エラー（0 文字）"),
        (
            "settings-theme-not-saved",
            ("error", "書けません".into()),
            "テーマを保存できませんでした。書けません",
        ),
        ("settings-about", ("title", "テーマ".into()), "テーマの説明"),
        (
            "settings-text-size-not-saved",
            ("error", "書けません".into()),
            "文字の大きさを保存できませんでした。書けません",
        ),
    ] {
        assert_eq!(JAPANESE.text_with(id, [args]), said, "{id}");
    }
}

/// The files of a language, put together.
fn files(tag: &str) -> String {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("locales")
        .join(tag);
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.retain(|file| file.extension().is_some_and(|extension| extension == "ftl"));
    files.sort();
    files
        .iter()
        .map(|file| std::fs::read_to_string(file).unwrap())
        .collect()
}

/// Kana, kanji, and the marks and wide letters written with them.
fn is_japanese(c: char) -> bool {
    matches!(c, '\u{3000}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ff01}'..='\u{ff9f}')
}

// The source holds no Japanese a screen shows either: scripts/check-translations.ts.
#[test]
fn no_english_text_has_japanese_in_it() {
    let texts = files("en");
    let japanese: Vec<&str> = texts
        .lines()
        .filter(|line| !line.starts_with('#') && line.contains(is_japanese))
        .collect();
    assert!(japanese.is_empty(), "{japanese:#?}");
    assert!(files("ja").contains(is_japanese));
}

// Not `mute` (many), as toki pona has it: 4rtofl/Gasho.Epic#1311.
#[test]
fn toki_pona_says_numbers_in_digits() {
    let texts = files("tok");
    let counting = texts.lines().filter_map(|line| {
        let (id, text) = line.split_once(" = ")?;
        (!id.starts_with('#') && text.contains("{ $count }") && text.matches('$').count() == 1).then_some(id)
    });
    let mut counted = 0;
    for id in counting {
        for (count, said) in [(1, "1"), (12, "12"), (1234, "1,234")] {
            let text = TOKI_PONA.text_with(id, [("count", count.into())]);
            assert!(text.contains(said), "{id}: {text}");
        }
        counted += 1;
    }
    assert!(counted > 50, "{counted}");
}

#[test]
fn dates_are_written_as_the_language_writes_them() {
    assert_eq!(dates::month_day(12, 6), "12月6日");
    assert_eq!(dates::year_month(2026, 1), "2026年1月");
    assert_eq!(dates::year_month_day(2026, 12, 16), "2026年12月16日");
    assert_eq!(dates::year_month_day_weekday(2026, 12, 16, 3), "2026年12月16日(水)");
    use_language_on_this_thread(&ENGLISH);
    assert_eq!(dates::month_day(12, 6), "Dec 6");
    assert_eq!(dates::year_month(2026, 1), "Jan 2026");
    assert_eq!(dates::year_month_day(2026, 12, 16), "Dec 16, 2026");
    assert_eq!(dates::year_month_day_weekday(2026, 12, 16, 3), "Wed, Dec 16, 2026");
    use_language_on_this_thread(&TOKI_PONA);
    assert_eq!(dates::month_day(12, 6), "mun 12 suno 6");
    assert_eq!(dates::year_month(2026, 1), "sike 2026 mun 1");
    assert_eq!(dates::year_month_day(2026, 12, 16), "sike 2026 mun 12 suno 16");
    assert_eq!(
        dates::year_month_day_weekday(2026, 12, 16, 3),
        "sike 2026 mun 12 suno 16 (telo)"
    );
}

#[test]
fn a_list_is_put_together_as_the_language_does() {
    assert_eq!(listed(["a", "b"]), "a、b");
    assert_eq!(dotted(["a", "b", "c"]), "a・b・c");
    use_language_on_this_thread(&ENGLISH);
    assert_eq!(listed(["a", "b"]), "a, b");
    assert_eq!(dotted(["a", "b", "c"]), "a · b · c");
}

#[test]
fn a_text_is_told_around_what_is_drawn_in_it() {
    static OWN: Language = Language::new("tlh", "tlhIngan Hol", &["run = On { $where }, run { $command }.\n"]);
    use_language_on_this_thread(&OWN);
    assert_eq!(
        around("run", "command", [("where", "it".into())]),
        ("On it, run ".to_owned(), ".".to_owned())
    );
    assert_eq!(around("run", "where", [("command", "x".into())]).0, "On ");
}

#[test]
fn a_number_is_written_without_its_digits_grouped_where_it_is_told_so() {
    static OWN: Language = Language::new(
        "tlh",
        "tlhIngan Hol",
        &["items = { $count ->\n    [one] { $count } item\n   *[other] { $count } items\n}\n"],
    );
    let items = |count| OWN.text_with("items", [("count", count)]);
    assert_eq!(items(1234.into()), "1,234 items");
    assert_eq!(items(plain(1234)), "1234 items");
    assert_eq!(items(plain(1)), "1 item");
}
