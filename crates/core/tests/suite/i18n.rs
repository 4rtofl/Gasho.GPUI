// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeMap;

use gasho_gpui_core::i18n::{
    ARABIC, ENGLISH, HEBREW, JAPANESE, Language, around, dates, dotted, from_to, in_a_row, listed, plain,
    reads_right_to_left, resolve, use_language_on_this_thread,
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

/// The texts of a language by their ids, as its files write them.
fn written(tag: &str) -> BTreeMap<String, String> {
    let mut texts: Vec<(String, String)> = Vec::new();
    for line in files(tag).lines().filter(|line| !line.starts_with('#')) {
        if let Some((id, text)) = line.split_once(" =").filter(|(id, _)| !id.starts_with(' ')) {
            texts.push((id.to_owned(), text.to_owned()));
        } else if let Some((_, text)) = texts.last_mut() {
            text.push_str(line);
        }
    }
    texts.into_iter().collect()
}

// That each text is there at all: scripts/check-translations.ts.
#[test]
fn what_japanese_words_say_is_said_in_arabic_and_in_hebrew_by_words_of_theirs() {
    // The units large numbers are cut short with are K, M, B and T in both, dates only put days, months and years side
    // by side, and the yuan has its sign.
    let shared = [
        "number-units",
        "time-month-day",
        "time-year-month",
        "time-year-month-day",
        "visuals-yuan",
    ];
    let japanese = written("ja");
    for (tag, letters) in [("ar", '\u{0600}'..='\u{06ff}'), ("he", '\u{0590}'..='\u{05ff}')] {
        let texts = written(tag);
        let in_others: Vec<&String> = japanese
            .iter()
            .filter(|(id, text)| {
                text.contains(|c: char| c.is_alphabetic() && is_japanese(c)) && !shared.contains(&id.as_str())
            })
            .filter(|(id, _)| !texts[*id].contains(|c: char| letters.contains(&c)))
            .map(|(id, _)| id)
            .collect();
        assert!(in_others.is_empty(), "{tag}: {in_others:#?}");
    }
}

// A line is laid out from the side its first letter is read from: one that starts with a name in English would have its
// words the wrong way round, but for a mark before it.
#[test]
fn no_arabic_nor_hebrew_text_starts_from_the_left() {
    let from_right = |c: char| matches!(c, '\u{0590}'..='\u{08ff}');
    for tag in ["ar", "he"] {
        let texts = files(tag);
        let mut wrong = Vec::new();
        // The line that chooses among the texts of a number has none itself.
        let lines = texts
            .lines()
            .filter(|line| !line.starts_with('#') && !line.ends_with("->"));
        for line in lines {
            let text = line.trim_start();
            let start = [" = ", "] "]
                .iter()
                .filter_map(|end| Some(text.find(end)? + end.len()))
                .min();
            let text = &text[start.unwrap_or(0)..];
            // What is filled in is marked off, and so passed over.
            let mut first = None;
            let mut rest = text;
            while first.is_none() && !rest.is_empty() {
                if let Some(filled) = rest.strip_prefix("{ $") {
                    rest = filled.split_once('}').map_or("", |(_, rest)| rest);
                } else if rest.starts_with("{ \"\\u2066") {
                    rest = rest.split_once("\\u2069\" }").map_or("", |(_, rest)| rest);
                } else if rest.starts_with("{ \"\\u200F") {
                    first = Some(true);
                } else {
                    let c = rest.chars().next().unwrap();
                    first = c.is_alphabetic().then(|| from_right(c));
                    rest = &rest[c.len_utf8()..];
                }
            }
            // With no letter of its own, a text that is filled in starts from the left too, whatever is filled in.
            let wrong_side = match first {
                Some(first) => !first && text.contains(from_right),
                None => text.contains("{ $"),
            };
            if wrong_side {
                wrong.push(line);
            }
        }
        assert!(wrong.is_empty(), "{tag}: {wrong:#?}");
    }
}

#[test]
fn arabic_and_hebrew_are_read_from_right_to_left() {
    for (language, from_right) in [(&ARABIC, true), (&HEBREW, true), (&ENGLISH, false), (&JAPANESE, false)] {
        use_language_on_this_thread(language);
        assert_eq!(reads_right_to_left(), from_right, "{language:?}");
    }
}

#[test]
fn what_is_filled_in_is_marked_off_in_a_language_read_from_right_to_left_alone() {
    const RUN: [&str; 1] = ["run = On { $where }, run { $command }.\n"];
    static FROM_RIGHT: Language = Language::new("he", "", &RUN);
    static FROM_LEFT: Language = Language::new("tlh", "", &RUN);
    let run = |language: &'static Language| language.text_with("run", [("where", "a".into()), ("command", "b".into())]);
    assert_eq!(run(&FROM_LEFT), "On a, run b.");
    assert_eq!(run(&FROM_RIGHT), "On \u{2068}a\u{2069}, run \u{2068}b\u{2069}.");
    // What is drawn there by itself is marked off by that: half a pair would be left on each side of it.
    use_language_on_this_thread(&FROM_RIGHT);
    assert_eq!(
        around("run", "command", [("where", "a".into())]),
        ("On \u{2068}a\u{2069}, run ".to_owned(), ".".to_owned())
    );
}

// The Arabic and Hebrew texts mark off by themselves what is read from left to right with a sign at its end, or between
// what is filled in.
#[test]
fn a_mark_written_in_a_text_is_not_marked_off_itself() {
    static OWN: Language = Language::new(
        "ar",
        "",
        &[
            r#"at = { "\u2066" }{ $hour }:{ $minute }{ "\u2069" }, { "\u2066/rename\u2069" }
"#,
        ],
    );
    assert_eq!(
        OWN.text_with("at", [("hour", "17".into()), ("minute", "05".into())]),
        "\u{2066}\u{2068}17\u{2069}:\u{2068}05\u{2069}\u{2069}, \u{2066}/rename\u{2069}"
    );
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
}

#[test]
fn a_list_is_put_together_as_the_language_does() {
    assert_eq!(listed(["a", "b"]), "a、b");
    assert_eq!(dotted(["a", "b", "c"]), "a・b・c");
    use_language_on_this_thread(&ENGLISH);
    assert_eq!(listed(["a", "b"]), "a, b");
    assert_eq!(dotted(["a", "b", "c"]), "a · b · c");
    // Names in English one after the other from the right, each still from the left.
    use_language_on_this_thread(&ARABIC);
    assert_eq!(listed(["a", "b"]), "\u{200f}\u{2068}a\u{2069}، \u{2068}b\u{2069}");
    assert_eq!(listed(["a"]), "a");
    assert_eq!(listed::<&str>([]), "");
}

#[test]
fn what_is_in_a_row_has_the_same_dot_in_every_language() {
    for language in [&JAPANESE, &ENGLISH] {
        use_language_on_this_thread(language);
        assert_eq!(in_a_row(["a", "b"]), "a · b");
        assert_eq!(in_a_row(["", "b"]), " · b");
    }
    use_language_on_this_thread(&ARABIC);
    assert_eq!(in_a_row(["a", "b"]), "\u{200f}\u{2068}a\u{2069} · \u{2068}b\u{2069}");
    assert_eq!(in_a_row(["", "b"]), "\u{200f} · \u{2068}b\u{2069}");
}

#[test]
fn the_arrow_to_what_something_becomes_goes_as_the_line_is_read() {
    assert_eq!(from_to(Some("1.2"), "1.3"), "1.2 → 1.3");
    assert_eq!(from_to(None, "1.3"), "→ 1.3");
    use_language_on_this_thread(&HEBREW);
    assert_eq!(
        from_to(Some("1.2"), "1.3"),
        "\u{200f}\u{2068}1.2\u{2069} ← \u{2068}1.3\u{2069}"
    );
    assert_eq!(from_to(None, "1.3"), "\u{200f}← \u{2068}1.3\u{2069}");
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
