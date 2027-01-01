// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use super::{CommandResult, History};

// gasho-web's `SessionHistory`: what the server says of why the list or a resume failed, as it says it; else its
// own words.
#[test]
fn the_history_says_why_as_the_server_says_it_else_gasho_web_s_words() {
    for (resuming, error, said) in [
        (false, Some("読めません"), "読めません"),
        (false, None, "過去の会話を読み込めませんでした。"),
        (true, Some("開けません"), "開けません"),
        (true, None, "会話を開き直せませんでした。"),
    ] {
        let mut history = History::default();
        if resuming {
            history.resuming = Some(("r".into(), "c".into()));
        } else {
            history.reading = Some("r".into());
        }
        let failed = CommandResult {
            error: error.map(str::to_owned),
            ..CommandResult::default()
        };
        assert_eq!(history.result("r", &failed), None);
        assert_eq!(history.error.as_deref(), Some(said), "resuming: {resuming}");
    }
}
