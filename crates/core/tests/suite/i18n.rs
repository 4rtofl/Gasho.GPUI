// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::dashboard::compact;
use gasho_gpui_core::i18n::{
    ENGLISH, JAPANESE, Language, around, dates, decimal, dotted, grouped, listed, plain, resolve,
    use_language_on_this_thread,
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
        .join("../../locales")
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

#[test]
fn dates_are_written_as_the_language_writes_them() {
    assert_eq!(dates::month_day(12, 6), "12月6日");
    assert_eq!(dates::year_month(2026, 1), "2026年1月");
    assert_eq!(dates::year_month_day(2026, 12, 16), "2026年12月16日");
    assert_eq!(dates::year_month_day_weekday(2026, 12, 16, 3), "2026年12月16日(水)");
    assert_eq!(dates::month_day_in_figures(12, "06"), "12/06");
    use_language_on_this_thread(&ENGLISH);
    assert_eq!(dates::month_day(12, 6), "Dec 6");
    assert_eq!(dates::year_month(2026, 1), "Jan 2026");
    assert_eq!(dates::year_month_day(2026, 12, 16), "Dec 16, 2026");
    assert_eq!(dates::year_month_day_weekday(2026, 12, 16, 3), "Wed, Dec 16, 2026");
    assert_eq!(dates::year_month_day_in_figures(2026, 12, 6), "12/6/2026");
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

#[test]
fn numbers_are_grouped_and_given_decimals_as_the_language_writes_them() {
    static OWN: Language = Language::new(
        "tlh",
        "tlhIngan Hol",
        &[concat!(
            "number-group = .\nnumber-decimal = ,\nnumber-units = 3 k { \"mil\\u00A0M\" }\n",
            "number-in-units = { $number }{ \"\\u00A0\" }{ $unit }\nitems = { $count } items\n",
        )],
    );
    let items = |language: &'static Language| language.text_with("items", [("count", 1234.into())]);
    assert_eq!((grouped(1_234_567), decimal("1.5")), ("1,234,567".into(), "1.5".into()));
    assert_eq!((compact(9_999), compact(12_345)), ("9,999".into(), "1.2万".into()));
    // By the language of the text, whichever the screens are in.
    assert_eq!(items(&OWN), "1.234 items");
    use_language_on_this_thread(&OWN);
    assert_eq!((grouped(1_234_567), decimal("1.5")), ("1.234.567".into(), "1,5".into()));
    assert_eq!((compact(999), compact(12_345)), ("999".into(), "12,3\u{a0}k".into()));
    assert_eq!(compact(1_234_000_000), "1.234\u{a0}mil\u{a0}M");
    assert_eq!(
        JAPANESE.text_with("conversation-tool-result", [("count", 1234.into())]),
        "結果（1,234 文字）"
    );
}

/// Gasho Canary's thirty languages (4rtofl/Gasho.Epic#1291).
#[cfg(feature = "canary")]
mod thirty {
    use std::collections::BTreeSet;

    use gasho_gpui_core::attachment::format_bytes;
    use gasho_gpui_core::i18n::{CZECH, FRENCH, GERMAN, POLISH, ROMANIAN, RUSSIAN, SPANISH, UKRAINIAN};
    use gasho_gpui_core::trial::LANGUAGES;
    use gasho_gpui_core::usage::relative_time;

    use super::*;

    /// The ids of the texts in `files`, each with the names it fills in.
    fn texts(files: &str) -> Vec<(&str, BTreeSet<&str>)> {
        let mut texts: Vec<(&str, BTreeSet<&str>)> = Vec::new();
        for line in files.lines().filter(|line| !line.starts_with('#')) {
            if line.starts_with(|c: char| c.is_ascii_alphabetic())
                && let Some((id, _)) = line.split_once(" =")
            {
                texts.push((id, BTreeSet::new()));
            }
            let names = line.split('$').skip(1).map(|rest| {
                let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '-');
                &rest[..end.unwrap_or(rest.len())]
            });
            if let Some((_, own)) = texts.last_mut() {
                own.extend(names);
            }
        }
        texts
    }

    #[test]
    fn every_text_is_each_language_s_own_whatever_the_number_in_it() {
        let japanese = files("ja");
        let texts = texts(&japanese);
        assert!(texts.len() > 2000, "{}", texts.len());
        assert_eq!(LANGUAGES.len(), 30);
        for language in LANGUAGES {
            for (id, names) in &texts {
                assert!(language.has(id), "{id} is not in {language:?}");
                // A mistake in one stops here.
                let numbers: &[i32] = if names.is_empty() { &[1] } else { &[1, 2, 5] };
                for n in numbers {
                    language.text_with(id, names.iter().map(|name| (*name, (*n).into())));
                }
            }
        }
    }

    #[test]
    fn a_number_takes_the_form_it_has_in_each_language() {
        let tools = |language: &'static Language| {
            [1, 2, 5, 21, 22].map(|n: usize| language.text_with("conversation-tools", [("count", n.into())]))
        };
        assert_eq!(
            tools(&RUSSIAN),
            [
                "1 вызов инструмента",
                "2 вызова инструмента",
                "5 вызовов инструмента",
                "21 вызов инструмента",
                "22 вызова инструмента",
            ]
        );
        assert_eq!(
            tools(&POLISH),
            [
                "1 wywołanie narzędzia",
                "2 wywołania narzędzia",
                "5 wywołań narzędzia",
                "21 wywołań narzędzia",
                "22 wywołania narzędzia",
            ]
        );
        const DAY: f64 = 86_400_000.;
        let days = |language: &'static Language| {
            use_language_on_this_thread(language);
            [3., 5., 21.].map(|n| relative_time(0., n * DAY))
        };
        assert_eq!(days(&CZECH), ["před 3 dny", "před 5 dny", "před 21 dny"]);
        assert_eq!(days(&UKRAINIAN), ["3 дні тому", "5 днів тому", "21 день тому"]);
        assert_eq!(days(&ROMANIAN), ["acum 3 zile", "acum 5 zile", "acum 21 de zile"]);
    }

    #[test]
    fn dates_and_sizes_are_written_as_each_language_writes_them() {
        for (language, day, size) in [
            (&GERMAN, "6.12.", "1,5 KB"),
            (&FRENCH, "6/12", "1,5 Ko"),
            (&RUSSIAN, "6.12", "1,5 КБ"),
        ] {
            use_language_on_this_thread(language);
            assert_eq!(
                (dates::month_day_in_figures(12, "6"), format_bytes(1536)),
                (day.into(), size.into()),
                "{language:?}"
            );
        }
    }

    #[test]
    fn numbers_are_written_as_each_language_writes_them() {
        for (language, whole, half, large) in [
            (&GERMAN, "1.234.567", "1,5", "12,3\u{a0}Tsd."),
            (&SPANISH, "1.234.567", "1,5", "12,3\u{a0}mil"),
            (&FRENCH, "1\u{202f}234\u{202f}567", "1,5", "12,3\u{a0}k"),
            (&RUSSIAN, "1\u{a0}234\u{a0}567", "1,5", "12,3\u{a0}тыс."),
        ] {
            use_language_on_this_thread(language);
            assert_eq!(
                (grouped(1_234_567), decimal("1.5"), compact(12_345)),
                (whole.into(), half.into(), large.into()),
                "{language:?}"
            );
        }
    }

    #[test]
    fn the_os_s_language_is_found_by_its_script_or_by_where_it_is_spoken() {
        for (os, tag) in [
            ("zh", "zh-Hans"),
            ("zh-CN", "zh-Hans"),
            ("zh-SG", "zh-Hans"),
            ("zh-Hans-JP", "zh-Hans"),
            ("zh-Hans-HK", "zh-Hans"),
            ("zh-TW", "zh-Hant"),
            ("zh-HK", "zh-Hant"),
            ("zh-MO", "zh-Hant"),
            ("zh-Hant-JP", "zh-Hant"),
            ("pt", "pt-BR"),
            ("pt-BR", "pt-BR"),
            ("pt-PT", "pt-PT"),
            ("pt-AO", "pt-PT"),
            ("nb-NO", "nb"),
            ("nn-NO", "nb"),
            ("no", "nb"),
            ("de-AT", "de"),
            ("es-419", "es"),
            ("ko-KR", "ko"),
            ("ja-JP", "ja"),
            // Not among them: Arabic, and Filipino, which only begins as Finnish does.
            ("ar-EG", "en"),
            ("fil-PH", "en"),
        ] {
            assert_eq!(resolve(&LANGUAGES, None, Some(os)).tag, tag, "{os}");
        }
    }

    /// The writing `c` is of, but for the Latin letters: names are in them in every language.
    fn writing(c: char) -> Option<&'static str> {
        Some(match c {
            '\u{370}'..='\u{3ff}' | '\u{1f00}'..='\u{1fff}' => "Greek",
            '\u{400}'..='\u{52f}' => "Cyrillic",
            // Bengali ends its sentences with Devanagari's marks.
            '\u{964}' | '\u{965}' => return None,
            '\u{900}'..='\u{97f}' => "Devanagari",
            '\u{980}'..='\u{9ff}' => "Bengali",
            '\u{e00}'..='\u{e7f}' => "Thai",
            '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{ac00}'..='\u{d7af}' => "Hangul",
            '\u{3040}'..='\u{30ff}' => "kana",
            '\u{3400}'..='\u{9fff}' => "Han",
            '\u{3000}'..='\u{303f}' | '\u{ff01}'..='\u{ff60}' => "wide marks",
            _ => return None,
        })
    }

    #[test]
    fn no_text_has_the_letters_of_another_language() {
        for language in LANGUAGES {
            let own: &[&str] = match language.tag {
                "el" => &["Greek"],
                "ru" | "uk" => &["Cyrillic"],
                "hi" => &["Devanagari"],
                "bn" => &["Bengali"],
                "th" => &["Thai"],
                "ko" => &["Hangul"],
                "ja" => &["kana", "Han", "wide marks"],
                "zh-Hans" | "zh-Hant" => &["Han", "wide marks"],
                _ => &[],
            };
            let texts = files(language.tag);
            let lines = || texts.lines().filter(|line| !line.starts_with('#'));
            let others: Vec<&str> = lines()
                .filter(|line| line.chars().filter_map(writing).any(|writing| !own.contains(&writing)))
                .collect();
            assert!(others.is_empty(), "{language:?}: {others:#?}");
            for writing_of in own {
                assert!(
                    lines().any(|line| line.chars().any(|c| writing(c) == Some(writing_of))),
                    "{language:?} has no {writing_of}"
                );
            }
        }
    }
}
