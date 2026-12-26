// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::i18n::{ENGLISH, JAPANESE, Language, plain, resolve};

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
