// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::prompt_history::{MAX_HISTORY, PromptHistory};

#[test]
fn empty_history_returns_none_for_up_and_down() {
    let mut h = PromptHistory::default();
    assert!(h.is_empty());
    assert!(!h.is_browsing());
    assert!(h.entries().is_empty());
    assert!(h.recall_up("current").is_none());
    assert!(h.recall_down().is_none());
}

#[test]
fn push_trims_ignores_empty_deduplicates_and_caps() {
    let mut h = PromptHistory::default();
    h.push("");
    h.push("   \t\n  ");
    assert!(h.is_empty());

    h.push("  aaa  ");
    h.push("bbb");
    h.push("ccc");
    assert_eq!(h.entries(), &["ccc", "bbb", "aaa"]);

    // Pushing an existing entry moves it to the front.
    h.push("  aaa ");
    assert_eq!(h.entries(), &["aaa", "ccc", "bbb"]);

    // Cap at MAX_HISTORY (30), keeping the most recent entries.
    for i in 0..50 {
        h.push(&format!("entry-{i}"));
    }
    assert_eq!(h.entries().len(), MAX_HISTORY);
    assert_eq!(h.entries()[0], "entry-49");
    assert_eq!(h.entries()[MAX_HISTORY - 1], "entry-20");
}

#[test]
fn recall_up_and_down_step_through_history_and_restore_draft() {
    let mut h = PromptHistory::default();
    h.push("oldest");
    h.push("middle");
    h.push("newest");

    assert!(!h.is_browsing());

    // First Up saves the unsent draft and returns the newest entry.
    assert_eq!(h.recall_up("my draft"), Some("newest"));
    assert!(h.is_browsing());
    assert_eq!(h.recall_up("newest"), Some("middle"));
    assert_eq!(h.recall_up("middle"), Some("oldest"));

    // Already at oldest with the same text: no-op.
    assert_eq!(h.recall_up("oldest"), None);

    // Step back down to newest, then restore the unsent draft.
    assert_eq!(h.recall_down(), Some("middle"));
    assert_eq!(h.recall_down(), Some("newest"));
    assert_eq!(h.recall_down(), Some("my draft"));
    assert!(!h.is_browsing());

    // Further Down while not browsing returns None.
    assert_eq!(h.recall_down(), None);
}

#[test]
fn on_edit_exits_browsing_while_async_push_preserves_active_browse() {
    let mut h = PromptHistory::default();
    h.push("first");
    h.push("second");

    assert_eq!(h.recall_up("draft1"), Some("second"));
    assert_eq!(h.recall_up("second"), Some("first"));
    assert!(h.is_browsing());

    // Direct user edit exits browsing; next Up saves the edited text as the new draft.
    h.on_edit();
    assert!(!h.is_browsing());
    assert_eq!(h.recall_up("edited draft"), Some("second"));
    assert_eq!(h.recall_down(), Some("edited draft"));

    // Starting a browse while an earlier send is in flight: when that send completes and pushes,
    // cursor shifts to keep viewing the same entry and the saved unsent draft is preserved.
    assert_eq!(h.recall_up("new unsent"), Some("second"));
    h.push("third");
    assert!(h.is_browsing());
    assert_eq!(h.entries(), &["third", "second", "first"]);
    // Moving Down steps from "second" (now index 1) to "third" (index 0), then restores "new unsent".
    assert_eq!(h.recall_down(), Some("third"));
    assert_eq!(h.recall_down(), Some("new unsent"));
    assert!(!h.is_browsing());
}

#[test]
fn multiline_prompts_preserved_verbatim() {
    let mut h = PromptHistory::default();
    let multi = "line1\n  indented\nline3";
    h.push(multi);
    assert_eq!(h.entries()[0], multi);
    assert_eq!(h.recall_up(""), Some(multi));
}

#[test]
fn async_push_evicting_oldest_viewed_entry_still_restores_unsent_draft() {
    let mut h = PromptHistory::default();
    for i in 1..=MAX_HISTORY {
        h.push(&format!("m{i:02}"));
    }
    assert_eq!(h.entries().len(), MAX_HISTORY);

    // Step all the way to the oldest entry ("m01") while holding an unsent draft.
    let mut cur = "keep-this-draft".to_owned();
    for _ in 0..MAX_HISTORY {
        cur = h.recall_up(&cur).unwrap().to_owned();
    }
    assert_eq!(cur, "m01");

    // In-flight send succeeds and evicts "m01" past MAX_HISTORY.
    h.push("m31");
    assert!(h.is_browsing());
    assert_eq!(h.recall_up(&cur), None);

    // Stepping Down walks back through all 30 retained entries and restores the saved unsent draft.
    assert_eq!(h.recall_down(), Some("m02"));
    for i in 3..=MAX_HISTORY + 1 {
        assert_eq!(h.recall_down(), Some(format!("m{i:02}").as_str()));
    }
    assert_eq!(h.recall_down(), Some("keep-this-draft"));
    assert!(!h.is_browsing());

    // Pressing Up while a send is still in flight saves the in-flight text as `unsent`;
    // once that send succeeds and pushes, `unsent` is cleared so Down does not restore the already-sent text.
    assert_eq!(h.recall_up("in-flight text"), Some("m31"));
    h.push("in-flight text");
    assert!(h.is_browsing());
    assert_eq!(h.recall_down(), Some("in-flight text"));
    assert_eq!(h.recall_down(), Some(""));
    assert!(!h.is_browsing());
}
