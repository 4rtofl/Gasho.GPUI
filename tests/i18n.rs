// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::i18n::{ENGLISH, JAPANESE, Language, resolve};

/// A language with only one text of its own.
static ONE_TEXT: Language = Language::new("tlh", "tlhIngan Hol", &["settings-display = HaSta\n"]);

const BOTH: [&Language; 2] = [&ENGLISH, &JAPANESE];

#[test]
fn a_text_with_no_translation_is_in_english() {
    assert_eq!(ONE_TEXT.text("settings-display"), "HaSta");
    assert_eq!(ONE_TEXT.text("settings-this-device"), "This device only");
    assert_eq!(
        ONE_TEXT.text_with("settings-display-value", [("size", 14.into())]),
        "Conversation text 14px"
    );
}

#[test]
fn a_text_takes_the_form_its_number_has_in_the_language() {
    let tools =
        |language: &'static Language, count: usize| language.text_with("conversation-tools", [("count", count.into())]);
    assert_eq!(tools(&ENGLISH, 1), "1 tool call");
    assert_eq!(tools(&ENGLISH, 2), "2 tool calls");
    assert_eq!(tools(&JAPANESE, 1), "ツール 1 回");
    assert_eq!(tools(&JAPANESE, 1234), "ツール 1,234 回");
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
